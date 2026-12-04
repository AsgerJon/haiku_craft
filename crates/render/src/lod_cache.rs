//! LodCache: the meshes of every level of detail of each section, and the
//! level each section draws (R365).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::{ChunkPos, SectionPos};

use crate::lod::Lod;
use crate::section_mesh::SectionMesh;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cached meshes, one per section and level, and the drawn level of
/// each section with the second its fade began (R365).
///
/// A cached mesh stays until its chunk is forgotten. It is current when
/// its revision is the section's revision, so a changed section rebuilds
/// only the levels that are asked for. A section switching its level
/// changes what it draws, and leaves the other levels' meshes alone.
#[derive(Debug, Default)]
pub struct LodCache {
  meshes: HashMap<(SectionPos, Lod), SectionMesh>,
  shown: HashMap<SectionPos, (Lod, f64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LodCache {
  /// Stores `mesh` as the mesh of its section and level, replacing any
  /// older mesh of that level.
  pub fn store(&mut self, mesh: SectionMesh) {
    self.meshes.insert((mesh.pos(), mesh.lod()), mesh);
  }

  /// Whether section `pos` has a cached mesh of `lod` built from
  /// `revision`, so no rebuild is needed.
  pub fn is_current(
    &self,
    pos: SectionPos,
    lod: Lod,
    revision: u32,
  ) -> bool {
    self
      .meshes
      .get(&(pos, lod))
      .is_some_and(|mesh| mesh.revision() == revision)
  }

  /// The cached mesh of section `pos` at `lod`, whatever its revision.
  #[cfg(test)]
  pub fn get(&self, pos: SectionPos, lod: Lod) -> Option<&SectionMesh> {
    self.meshes.get(&(pos, lod))
  }

  /// Whether section `pos` draws `lod` at the moment.
  pub fn shows(&self, pos: SectionPos, lod: Lod) -> bool {
    self.shown.get(&pos).is_some_and(|&(level, _)| level == lod)
  }

  /// Makes `lod` the level section `pos` draws, from `now` on the first
  /// time. Returns whether the drawn level changed.
  ///
  /// # Panics
  ///
  /// When no mesh of `lod` is cached for `pos`, since a section draws
  /// only a mesh it holds.
  pub fn show(&mut self, pos: SectionPos, lod: Lod, now: f64) -> bool {
    assert!(
      self.meshes.contains_key(&(pos, lod)),
      "section {pos:?} has no cached mesh at {lod:?}"
    );
    match self.shown.get_mut(&pos) {
      Some((level, _)) if *level == lod => false,
      Some((level, _)) => {
        *level = lod;
        true
      }
      None => {
        self.shown.insert(pos, (lod, now));
        true
      }
    }
  }

  /// The mesh section `pos` draws and the second its fade began, if it
  /// draws one.
  pub fn shown(&self, pos: SectionPos) -> Option<(&SectionMesh, f64)> {
    let &(lod, first) = self.shown.get(&pos)?;
    let mesh = self
      .meshes
      .get(&(pos, lod))
      .expect("a drawn level has a cached mesh");
    Some((mesh, first))
  }

  /// The mesh each section draws, one per section that draws one.
  pub fn shown_meshes(&self) -> impl Iterator<Item = &SectionMesh> + '_ {
    self.shown.iter().map(|(pos, &(lod, _))| {
      self
        .meshes
        .get(&(*pos, lod))
        .expect("a drawn level has a cached mesh")
    })
  }

  /// The number of meshes cached, of every section and level (stage 13).
  pub fn held(&self) -> usize {
    self.meshes.len()
  }

  /// Drops every mesh and drawn level of the sections of chunk `chunk`.
  pub fn forget_chunk(&mut self, chunk: ChunkPos) {
    self.meshes.retain(|(pos, _), _| pos.chunk() != chunk);
    self.shown.retain(|pos, _| pos.chunk() != chunk);
  }

  /// Drops every mesh and drawn level, when a new world opens (R139).
  pub fn clear(&mut self) {
    self.meshes.clear();
    self.shown.clear();
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::vertex::Vertex;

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
    }
  }

  /// A mesh of `pos` at `lod` and `revision` with `triangles` triangles.
  fn mesh(
    pos: SectionPos,
    lod: Lod,
    revision: u32,
    triangles: usize,
  ) -> SectionMesh {
    SectionMesh::new(
      pos,
      revision,
      lod,
      vec![corner(); 3 * triangles],
      vec![],
      vec![],
      vec![],
    )
  }

  fn at(x: i32, z: i32) -> SectionPos {
    SectionPos { x, y: 0, z }
  }

  #[test]
  fn r365_a_section_switching_lod_changes_only_the_far_mesh() {
    let pos = at(0, 0);
    let near = mesh(pos, Lod::Near, 1, 4);
    let far = mesh(pos, Lod::Far, 1, 1);
    let mut cache = LodCache::default();
    cache.store(near.clone());
    cache.store(far.clone());
    assert!(cache.show(pos, Lod::Near, 0.0));
    let (drawn, first) = cache.shown(pos).expect("the section is shown");
    assert_eq!(drawn, &near);
    assert_eq!(first, 0.0);
    assert!(cache.show(pos, Lod::Far, 5.0));
    let (drawn, first) = cache.shown(pos).expect("the section is shown");
    assert_eq!(drawn, &far);
    assert_eq!(first, 0.0, "the fade does not restart on a level change");
    assert_eq!(cache.get(pos, Lod::Near), Some(&near));
    assert!(!cache.show(pos, Lod::Far, 6.0), "the level did not change");
  }

  #[test]
  fn r365_a_changed_section_rebuilds_its_levels() {
    let pos = at(1, 2);
    let mut cache = LodCache::default();
    cache.store(mesh(pos, Lod::Mid, 1, 2));
    assert!(cache.is_current(pos, Lod::Mid, 1));
    assert!(!cache.is_current(pos, Lod::Mid, 2));
    assert!(!cache.is_current(pos, Lod::Near, 1));
    cache.store(mesh(pos, Lod::Mid, 2, 2));
    assert!(cache.is_current(pos, Lod::Mid, 2));
  }

  #[test]
  fn r365_a_stale_mesh_is_still_drawn_until_replaced() {
    let pos = at(0, 1);
    let mut cache = LodCache::default();
    cache.store(mesh(pos, Lod::Near, 1, 3));
    cache.show(pos, Lod::Near, 0.0);
    assert!(!cache.is_current(pos, Lod::Near, 2));
    let (drawn, _) = cache.shown(pos).expect("the section is shown");
    assert_eq!(drawn.revision(), 1);
  }

  #[test]
  fn r365_forgetting_a_chunk_drops_every_level_of_its_sections() {
    let kept = at(40, 0);
    let gone = at(0, 0);
    let mut cache = LodCache::default();
    cache.store(mesh(gone, Lod::Near, 1, 1));
    cache.store(mesh(gone, Lod::Far, 1, 1));
    cache.store(mesh(kept, Lod::Mid, 1, 1));
    cache.show(gone, Lod::Far, 0.0);
    cache.show(kept, Lod::Mid, 0.0);
    cache.forget_chunk(ChunkPos::new(0, 0));
    assert!(cache.get(gone, Lod::Near).is_none());
    assert!(cache.get(gone, Lod::Far).is_none());
    assert!(cache.shown(gone).is_none());
    assert!(cache.get(kept, Lod::Mid).is_some());
    assert_eq!(cache.shown_meshes().count(), 1);
  }

  #[test]
  #[should_panic(expected = "has no cached mesh")]
  fn r365_a_section_cannot_show_a_level_it_lacks() {
    let mut cache = LodCache::default();
    cache.show(at(0, 0), Lod::Far, 0.0);
  }
}
