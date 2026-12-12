//! SectionMesh: the triangles of one section, grouped by render layer
//! (Spec 13.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RenderLayer;
use haiku_core::{BlockPos, SectionPos};

use crate::lod::Lod;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Vertices per triangle (structural, R123).
const CORNERS: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The mesh of one section: three lists of triangles, one per layer.
///
/// Vertices are not indexed: every three consecutive entries of a layer
/// form one triangle. Positions are in section-local block units, from 0
/// to 16 on each axis, so the origin is `pos().min_block()`. A section
/// whose faces are all hidden has an empty mesh and is not drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct SectionMesh {
  pos: SectionPos,
  revision: u32,
  /// The level of detail the mesh was built at (R365).
  lod: Lod,
  solid: Vec<Vertex>,
  cutout: Vec<Vertex>,
  translucent: Vec<Vertex>,
  /// The chests and shulker boxes of the section, whose lids are drawn
  /// apart from the mesh (R223, R237).
  chests: Vec<BlockPos>,
  /// The signs of the section, whose text is drawn on their front faces
  /// apart from the mesh (R439). Empty until `with_signs` sets them.
  signs: Vec<BlockPos>,
  /// The pedestals and keystone pedestals of the section, whose items are
  /// drawn apart from the mesh (R537). Empty until `with_pedestals` sets
  /// them.
  pedestals: Vec<BlockPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SectionMesh {
  /// Groups finished vertices of section `pos` by layer, built at `lod`.
  ///
  /// # Panics
  ///
  /// When a layer does not hold whole triangles.
  pub fn new(
    pos: SectionPos,
    revision: u32,
    lod: Lod,
    solid: Vec<Vertex>,
    cutout: Vec<Vertex>,
    translucent: Vec<Vertex>,
    chests: Vec<BlockPos>,
  ) -> SectionMesh {
    for (name, layer) in [
      ("solid", &solid),
      ("cutout", &cutout),
      ("translucent", &translucent),
    ] {
      assert!(
        layer.len().is_multiple_of(CORNERS),
        "{name} layer has {} vertices, not whole triangles",
        layer.len()
      );
    }
    SectionMesh {
      pos,
      revision,
      lod,
      solid,
      cutout,
      translucent,
      chests,
      signs: Vec::new(),
      pedestals: Vec::new(),
    }
  }

  /// Sets the signs of this mesh, by block position (R439).
  pub fn with_signs(mut self, signs: Vec<BlockPos>) -> SectionMesh {
    self.signs = signs;
    self
  }

  /// Sets the pedestals of this mesh, by block position (R537).
  pub fn with_pedestals(mut self, pedestals: Vec<BlockPos>) -> SectionMesh {
    self.pedestals = pedestals;
    self
  }

  /// The level of detail this mesh was built at (R365).
  pub fn lod(&self) -> Lod {
    self.lod
  }

  /// The chests and shulker boxes in this section, by block position
  /// (R223, R237).
  pub fn chests(&self) -> &[BlockPos] {
    &self.chests
  }

  /// The signs in this section, by block position (R439).
  pub fn signs(&self) -> &[BlockPos] {
    &self.signs
  }

  /// The pedestals in this section, by block position (R537).
  pub fn pedestals(&self) -> &[BlockPos] {
    &self.pedestals
  }

  /// The section this mesh belongs to.
  pub fn pos(&self) -> SectionPos {
    self.pos
  }

  /// The revision of the snapshot this mesh was built from.
  pub fn revision(&self) -> u32 {
    self.revision
  }

  /// The triangles of `layer`, three vertices each.
  pub fn layer(&self, layer: RenderLayer) -> &[Vertex] {
    match layer {
      RenderLayer::Solid => &self.solid,
      RenderLayer::Cutout => &self.cutout,
      RenderLayer::Translucent => &self.translucent,
    }
  }

  /// The number of triangles in all three layers together.
  pub fn triangle_count(&self) -> usize {
    (self.solid.len() + self.cutout.len() + self.translucent.len()) / CORNERS
  }

  /// Whether no layer holds a triangle.
  pub fn is_empty(&self) -> bool {
    self.solid.is_empty()
      && self.cutout.is_empty()
      && self.translucent.is_empty()
      && self.chests.is_empty()
      && self.signs.is_empty()
      && self.pedestals.is_empty()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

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

  #[test]
  fn empty_mesh_has_no_triangles() {
    let pos = SectionPos { x: 1, y: 0, z: -1 };
    let mesh =
      SectionMesh::new(pos, 3, Lod::Near, vec![], vec![], vec![], vec![]);
    assert!(mesh.is_empty());
    assert_eq!(mesh.triangle_count(), 0);
    assert_eq!(mesh.revision(), 3);
  }

  #[test]
  fn layers_are_kept_apart() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    let solid = vec![corner(); 6];
    let mesh = SectionMesh::new(
      pos,
      0,
      Lod::Near,
      solid,
      vec![],
      vec![corner(); 3],
      vec![],
    );
    assert_eq!(mesh.layer(RenderLayer::Solid).len(), 6);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 0);
    assert_eq!(mesh.layer(RenderLayer::Translucent).len(), 3);
    assert_eq!(mesh.triangle_count(), 3);
    assert!(!mesh.is_empty());
  }

  #[test]
  #[should_panic(expected = "not whole triangles")]
  fn partial_triangle_panics() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    SectionMesh::new(
      pos,
      0,
      Lod::Near,
      vec![corner(); 4],
      vec![],
      vec![],
      vec![],
    );
  }

  #[test]
  fn r365_a_mesh_keeps_the_level_it_was_built_at() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    let far =
      SectionMesh::new(pos, 2, Lod::Far, vec![], vec![], vec![], vec![]);
    assert_eq!(far.lod(), Lod::Far);
    assert_eq!(far.revision(), 2);
  }
}
