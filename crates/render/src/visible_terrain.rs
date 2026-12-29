//! VisibleTerrain: the sections a frame draws, in the order of the draws.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Ordering;

use haiku_content::RenderLayer;
use haiku_core::Vec3;

use crate::renderer::section_middle;
use crate::section_mesh::SectionMesh;
use crate::visible_section::VisibleSection;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a frame sees of the terrain (R22, R583). It is filled anew in
/// every frame by `TerrainGrid::add_visible`, once for each layer (R603),
/// and keeps its memory.
#[derive(Debug, Default)]
pub(crate) struct VisibleTerrain {
  /// The sections in view: those of the land front to back, and then those
  /// of each End ship front to back (R603). This is the order of the opaque
  /// and the cutout layer.
  pub(crate) sections: Vec<VisibleSection>,
  /// The places in `sections` of those with a translucent layer, back to
  /// front: the order of the translucent layer.
  pub(crate) translucent: Vec<usize>,
  /// The places in `sections` of those with chests, signs, pedestals, or
  /// wing mounts and gates, which are drawn apart from the mesh.
  pub(crate) extras: Vec<usize>,
  /// The triangles of all sections in view.
  pub(crate) triangles: u32,
  /// The sections with something to draw that the view leaves out (stage
  /// 13).
  pub(crate) culled: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VisibleTerrain {
  /// Forgets the last frame.
  pub(crate) fn clear(&mut self) {
    self.sections.clear();
    self.translucent.clear();
    self.extras.clear();
    self.triangles = 0;
    self.culled = 0;
  }

  /// Adds `section`, which draws `mesh`, behind those added before.
  pub(crate) fn push(
    &mut self,
    section: VisibleSection,
    mesh: &SectionMesh,
  ) {
    let place = self.sections.len();
    if mesh.has_layer(RenderLayer::Translucent) {
      self.translucent.push(place);
    }
    if mesh.has_extras() {
      self.extras.push(place);
    }
    self.triangles += mesh.triangle_count() as u32;
    self.sections.push(section);
  }

  /// Puts the translucent layers in the order of the distance of their
  /// sections from `eye`, the farthest first, since a blended face must
  /// come after everything behind it. The sections of all layers are sorted
  /// together, so the glass of a ship is blended after the land behind it
  /// (R603).
  pub(crate) fn sort_translucent(&mut self, eye: Vec3) {
    let sections = &self.sections;
    self
      .translucent
      .sort_by(|&a, &b| farther_first(&sections[a], &sections[b], eye));
  }
}

/// Orders two sections by the distance of their centres from `eye`, as
/// they are seen, the farther one first. At the same distance the lower
/// layer comes first (R603), and in one layer their positions decide.
///
/// The end of a pier lies in the land and in the docks at once, so there
/// the order of the layers has the same one win in every frame.
fn farther_first(
  a: &VisibleSection,
  b: &VisibleSection,
  eye: Vec3,
) -> Ordering {
  let gap =
    |s: &VisibleSection| (section_middle(s.corner) - eye).length_sq();
  let place = |s: &VisibleSection| (s.pos.x, s.pos.z, s.pos.y);
  gap(b)
    .total_cmp(&gap(a))
    .then_with(|| a.layer.cmp(&b.layer))
    .then_with(|| place(b).cmp(&place(a)))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::lod::Lod;
  use crate::renderer::section_origin;
  use crate::vertex::Vertex;
  use haiku_core::{BlockPos, SectionPos};

  /// A mesh at section `x` with `solid` and `translucent` triangles.
  fn mesh(x: i32, solid: usize, translucent: usize) -> SectionMesh {
    let corner = Vertex {
      position: [0.0; 3],
      uv: [0.0; 2],
      tile: 0,
      block_light: 0.0,
      sky_light: 15.0,
      shade: 1.0,
      tint: [1.0; 3],
      looks: None,
    };
    SectionMesh::new(
      SectionPos { x, y: 0, z: 0 },
      1,
      Lod::Near,
      vec![corner; 3 * solid],
      vec![],
      vec![corner; 3 * translucent],
      vec![],
    )
  }

  /// Adds `mesh` to `seen`, fully faded in, as a section of the land.
  fn add(seen: &mut VisibleTerrain, mesh: &SectionMesh) {
    add_of(seen, mesh, 0, Vec3::ZERO);
  }

  /// Adds `mesh` to `seen`, fully faded in, as a section of the layer
  /// `layer` whose shift is `shift` (R603).
  fn add_of(
    seen: &mut VisibleTerrain,
    mesh: &SectionMesh,
    layer: u8,
    shift: Vec3,
  ) {
    let section = VisibleSection {
      id: 0,
      layer,
      pos: mesh.pos(),
      corner: section_origin(mesh.pos()) + shift,
      fade: 1.0,
      place: None,
    };
    seen.push(section, mesh);
  }

  #[test]
  fn r583_the_layers_and_the_extras_are_sorted_out_once() {
    let mut seen = VisibleTerrain::default();
    add(&mut seen, &mesh(0, 2, 0));
    add(&mut seen, &mesh(1, 1, 3));
    let sign = BlockPos::new(40, 1, 1);
    add(&mut seen, &mesh(2, 0, 0).with_signs(vec![sign]));
    add(&mut seen, &mesh(-1, 0, 1));
    assert_eq!(seen.sections.len(), 4);
    assert_eq!(seen.translucent, vec![1, 3]);
    assert_eq!(seen.extras, vec![2]);
    assert_eq!(seen.triangles, 2 + 4 + 1);
    seen.culled = 5;
    seen.clear();
    assert!(seen.sections.is_empty() && seen.translucent.is_empty());
    assert!(seen.extras.is_empty());
    assert_eq!((seen.triangles, seen.culled), (0, 0));
  }

  #[test]
  fn r583_the_translucent_layers_go_from_the_back_to_the_front() {
    let mut seen = VisibleTerrain::default();
    for x in [0, 1, -1, 2, -2] {
      add(&mut seen, &mesh(x, 1, 1));
    }
    // Seen from x 12, the centres at 8, 24, -8, 40 and -24 are 4, 12, 20,
    // 28 and 36 blocks away.
    seen.sort_translucent(Vec3::new(12.0, 8.0, 8.0));
    assert_eq!(seen.translucent, vec![4, 3, 2, 1, 0]);
    // From the middle of section 0 the sections beside it are as far as
    // each other, and the one with the larger x is drawn first.
    seen.sort_translucent(Vec3::new(8.0, 8.0, 8.0));
    assert_eq!(seen.translucent, vec![3, 4, 1, 2, 0]);
  }

  #[test]
  fn r603_the_layers_are_sorted_together_by_where_they_are_seen() {
    let mut seen = VisibleTerrain::default();
    // The land at 0 and 2, and a ship whose sections 5, 6 and 7 are seen
    // four sections nearer, at 1, 2 and 3.
    let shift = Vec3::new(-64.0, 0.0, 0.0);
    for x in [0, 2] {
      add(&mut seen, &mesh(x, 1, 1));
    }
    for x in [5, 6, 7] {
      add_of(&mut seen, &mesh(x, 1, 1), 1, shift);
    }
    // From x 0 the centres are 8 and 40, and 24, 40 and 56 blocks away.
    // Of the two at the same place the land comes first, though the
    // positions alone would put the ship first.
    seen.sort_translucent(Vec3::new(0.0, 8.0, 8.0));
    assert_eq!(seen.translucent, vec![4, 1, 3, 2, 0]);
    // So it does from the other side.
    seen.sort_translucent(Vec3::new(80.0, 8.0, 8.0));
    assert_eq!(seen.translucent, vec![0, 2, 1, 3, 4]);
    // The layers of a frame are drawn in the order in which they came.
    let layers: Vec<u8> = seen.sections.iter().map(|s| s.layer).collect();
    assert_eq!(layers, vec![0, 0, 1, 1, 1]);
  }
}
