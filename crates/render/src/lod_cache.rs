//! LodCache: the meshes of every level of detail of one section, the
//! level the section draws (R365), and the mesh jobs under way for it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::lod::{Lod, LEVELS};
use crate::mesh_place::MeshPlace;
use crate::mesh_range::MeshRange;
use crate::section_mesh::SectionMesh;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the renderer keeps of one section that holds blocks: the cached
/// mesh of each level, the drawn level with the second its fade began
/// (R365), and where its next mesh stands (R583).
///
/// A cached mesh stays until its chunk is forgotten or the section holds
/// only air. It is current when its revision is the section's revision,
/// so a changed section rebuilds only the levels that are asked for. A
/// section switching its level changes what it draws, and leaves the
/// other levels' meshes alone. A section of air has no `LodCache`.
#[derive(Debug)]
pub(crate) struct LodCache {
  /// The mesh of each level, by `Lod::index`.
  meshes: [Option<Box<SectionMesh>>; LEVELS],
  /// The faces of each mesh on the GPU, by `Lod::index`. None on the CPU
  /// path and for a mesh with no face. The levels that are not drawn stay
  /// there too, so that a change of level uploads nothing (R583).
  ranges: [Option<MeshRange>; LEVELS],
  /// The revision of the job in flight for each level, by `Lod::index`.
  flights: [Option<u32>; LEVELS],
  /// The level the section draws, or None before its first mesh.
  shown: Option<Lod>,
  /// The second the fade of the section began, or None before that.
  first: Option<f64>,
  /// The section's revision when its chunk was last looked at.
  pub(crate) revision: u32,
  /// Whether the section waits in the list of the stale sections.
  pub(crate) queued: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LodCache {
  /// The cache of a section with no mesh. `first` is the second its fade
  /// began when it was seen before, as air, and None when it fades in
  /// with its first mesh.
  pub(crate) fn new(first: Option<f64>) -> LodCache {
    LodCache {
      meshes: [None, None, None],
      ranges: [None, None, None],
      flights: [None; LEVELS],
      shown: None,
      first,
      revision: 0,
      queued: false,
    }
  }

  /// Stores `mesh` as the mesh of its level, replacing any older mesh of
  /// that level. `range` holds its faces on the GPU. Returns whether the
  /// level had none, so that one mesh more is held.
  pub(crate) fn store(
    &mut self,
    mesh: SectionMesh,
    range: Option<MeshRange>,
  ) -> bool {
    let level = mesh.lod().index();
    self.ranges[level] = range;
    self.meshes[level].replace(Box::new(mesh)).is_none()
  }

  /// Whether the cached mesh of `lod` was built from `revision`, so no
  /// rebuild is needed.
  pub(crate) fn is_current(&self, lod: Lod, revision: u32) -> bool {
    self.meshes[lod.index()]
      .as_ref()
      .is_some_and(|mesh| mesh.revision() == revision)
  }

  /// The cached mesh of `lod`, whatever its revision.
  #[cfg(test)]
  pub(crate) fn get(&self, lod: Lod) -> Option<&SectionMesh> {
    self.meshes[lod.index()].as_deref()
  }

  /// Whether the section draws `lod` at the moment.
  pub(crate) fn shows(&self, lod: Lod) -> bool {
    self.shown == Some(lod)
  }

  /// Makes `lod` the level the section draws. Its fade begins at `now`
  /// when it never began before. Returns whether the drawn level changed.
  ///
  /// # Panics
  ///
  /// When no mesh of `lod` is cached, since a section draws only a mesh
  /// it holds.
  pub(crate) fn show(&mut self, lod: Lod, now: f64) -> bool {
    assert!(
      self.meshes[lod.index()].is_some(),
      "the section has no cached mesh at {lod:?}"
    );
    if self.first.is_none() {
      self.first = Some(now);
    }
    self.shown.replace(lod) != Some(lod)
  }

  /// The mesh the section draws and the second its fade began, if it
  /// draws one.
  pub(crate) fn shown(&self) -> Option<(&SectionMesh, f64)> {
    let lod = self.shown?;
    let mesh = self.meshes[lod.index()]
      .as_deref()
      .expect("a drawn level has a cached mesh");
    let first = self.first.expect("the fade of a drawn section began");
    Some((mesh, first))
  }

  /// Where the faces that the section draws lie on the GPU, if they do.
  pub(crate) fn shown_place(&self) -> Option<MeshPlace> {
    let lod = self.shown?;
    self.ranges[lod.index()].as_ref().map(MeshRange::place)
  }

  /// Gives every cached mesh to `upload`, which puts its faces on the GPU
  /// and returns the hold on them.
  pub(crate) fn upload_meshes(
    &mut self,
    upload: &mut impl FnMut(&mut SectionMesh) -> Option<MeshRange>,
  ) {
    for (mesh, range) in self.meshes.iter_mut().zip(&mut self.ranges) {
      if let Some(mesh) = mesh.as_deref_mut() {
        *range = upload(mesh);
      }
    }
  }

  /// The number of meshes cached, of every level (stage 13).
  pub(crate) fn held(&self) -> usize {
    self.meshes.iter().flatten().count()
  }

  /// The revision of the job in flight for `lod`, if one is.
  pub(crate) fn flying(&self, lod: Lod) -> Option<u32> {
    self.flights[lod.index()]
  }

  /// The number of levels with a job in flight.
  pub(crate) fn flights(&self) -> usize {
    self.flights.iter().flatten().count()
  }

  /// Notes a job for `lod` at `revision`, in place of an older one that
  /// is still in flight, whose mesh is then dropped when it arrives.
  /// Returns whether no job was in flight for the level.
  pub(crate) fn launch(&mut self, lod: Lod, revision: u32) -> bool {
    self.flights[lod.index()].replace(revision).is_none()
  }

  /// Ends the job for `lod` at `revision`. Returns false, and changes
  /// nothing, when no such job is waited for.
  pub(crate) fn land(&mut self, lod: Lod, revision: u32) -> bool {
    let flight = &mut self.flights[lod.index()];
    if *flight != Some(revision) {
      return false;
    }
    *flight = None;
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::mesh_range::{ReturnedPlaces, RETURNED_MESSAGE};
  use crate::vertex::Vertex;
  use haiku_core::SectionPos;

  /// A vertex at the origin with full light and no tint.
  fn corner() -> Vertex {
    Vertex {
      position: [0.0; 3],
      uv: [0.0; 2],
      tile: 0,
      block_light: 0.0,
      sky_light: 15.0,
      shade: 1.0,
      tint: [1.0; 3],
      looks: None,
    }
  }

  /// A mesh at `lod` and `revision` with `triangles` triangles.
  fn mesh(lod: Lod, revision: u32, triangles: usize) -> SectionMesh {
    SectionMesh::new(
      SectionPos { x: 0, y: 0, z: 0 },
      revision,
      lod,
      vec![corner(); 3 * triangles],
      vec![],
      vec![],
      vec![],
    )
  }

  #[test]
  fn r365_a_section_switching_lod_changes_only_the_far_mesh() {
    let near = mesh(Lod::Near, 1, 4);
    let far = mesh(Lod::Far, 1, 1);
    let mut cache = LodCache::new(None);
    assert!(cache.shown().is_none(), "nothing is drawn yet");
    assert!(cache.store(near.clone(), None));
    assert!(cache.store(far.clone(), None));
    assert!(cache.show(Lod::Near, 0.0));
    let (drawn, first) = cache.shown().expect("the section is shown");
    assert_eq!(drawn, &near);
    assert_eq!(first, 0.0);
    assert!(cache.show(Lod::Far, 5.0));
    let (drawn, first) = cache.shown().expect("the section is shown");
    assert_eq!(drawn, &far);
    assert_eq!(first, 0.0, "the fade does not restart on a level change");
    assert_eq!(cache.get(Lod::Near), Some(&near));
    assert!(cache.shows(Lod::Far) && !cache.shows(Lod::Near));
    assert!(!cache.show(Lod::Far, 6.0), "the level did not change");
    assert_eq!(cache.held(), 2);
  }

  #[test]
  fn r365_a_changed_section_rebuilds_its_levels() {
    let mut cache = LodCache::new(None);
    assert!(cache.store(mesh(Lod::Mid, 1, 2), None));
    assert!(cache.is_current(Lod::Mid, 1));
    assert!(!cache.is_current(Lod::Mid, 2));
    assert!(!cache.is_current(Lod::Near, 1));
    let newer = mesh(Lod::Mid, 2, 2);
    assert!(!cache.store(newer, None), "it takes the old place");
    assert!(cache.is_current(Lod::Mid, 2));
    assert_eq!(cache.held(), 1);
  }

  #[test]
  fn r365_a_stale_mesh_is_still_drawn_until_replaced() {
    let mut cache = LodCache::new(None);
    cache.store(mesh(Lod::Near, 1, 3), None);
    cache.show(Lod::Near, 0.0);
    assert!(!cache.is_current(Lod::Near, 2));
    let (drawn, _) = cache.shown().expect("the section is shown");
    assert_eq!(drawn.revision(), 1);
  }

  #[test]
  fn r583_a_section_that_was_air_does_not_fade_in() {
    let mut cache = LodCache::new(Some(2.0));
    cache.store(mesh(Lod::Near, 1, 3), None);
    cache.show(Lod::Near, 90.0);
    let (_, first) = cache.shown().expect("the section is shown");
    assert_eq!(first, 2.0);
  }

  #[test]
  fn r583_only_the_last_job_of_a_level_lands() {
    let mut cache = LodCache::new(None);
    assert!(cache.launch(Lod::Near, 4), "the first job of the level");
    assert!(cache.launch(Lod::Mid, 4), "a level of its own");
    assert_eq!(cache.flights(), 2);
    assert!(!cache.launch(Lod::Near, 5), "it takes the older one's place");
    assert_eq!(cache.flying(Lod::Near), Some(5));
    assert_eq!(cache.flights(), 2);
    assert!(!cache.land(Lod::Near, 4), "the older job was overtaken");
    assert!(cache.land(Lod::Near, 5));
    assert!(!cache.land(Lod::Near, 5), "it lands once");
    assert_eq!(cache.flying(Lod::Near), None);
    assert_eq!(cache.flights(), 1);
  }

  #[test]
  fn r583_a_level_keeps_its_place_on_the_gpu_until_its_mesh_goes() {
    let returned = ReturnedPlaces::default();
    let count = || returned.lock().expect(RETURNED_MESSAGE).len();
    let range = |first: u32| {
      let place = MeshPlace {
        page: 0,
        first,
        units: 1,
        faces: [2, 0, 0],
        order: None,
      };
      Some(MeshRange::new(place, &returned))
    };
    let mut cache = LodCache::new(None);
    assert_eq!(cache.shown_place(), None);
    cache.store(mesh(Lod::Near, 1, 4), range(10));
    cache.store(mesh(Lod::Mid, 1, 4), range(20));
    cache.show(Lod::Near, 0.0);
    assert_eq!(cache.shown_place().map(|place| place.first), Some(10));
    cache.show(Lod::Mid, 1.0);
    assert_eq!(cache.shown_place().map(|place| place.first), Some(20));
    assert_eq!(count(), 0, "the near level waits for the eye's return");
    cache.store(mesh(Lod::Mid, 2, 4), range(30));
    assert_eq!(cache.shown_place().map(|place| place.first), Some(30));
    assert_eq!(count(), 1, "the older mesh of the level went");
    drop(cache);
    assert_eq!(count(), 3);
  }

  #[test]
  fn r583_the_gpu_takes_over_every_level() {
    let returned = ReturnedPlaces::default();
    let mut cache = LodCache::new(None);
    cache.store(mesh(Lod::Near, 1, 4), None);
    cache.store(mesh(Lod::Far, 1, 2), None);
    cache.show(Lod::Far, 0.0);
    assert_eq!(cache.shown_place(), None, "the CPU path has no places");
    cache.upload_meshes(&mut |mesh: &mut SectionMesh| {
      let place = MeshPlace {
        page: 0,
        first: 0,
        units: 1,
        faces: mesh.pack().counts(),
        order: None,
      };
      Some(MeshRange::new(place, &returned))
    });
    let place = cache.shown_place().expect("the far level is there");
    assert_eq!(place.faces, [1, 0, 0]);
    cache.show(Lod::Near, 1.0);
    let place = cache.shown_place().expect("the near level is there");
    assert_eq!(place.faces, [2, 0, 0]);
  }

  #[test]
  #[should_panic(expected = "has no cached mesh")]
  fn r365_a_section_cannot_show_a_level_it_lacks() {
    LodCache::new(None).show(Lod::Far, 0.0);
  }
}
