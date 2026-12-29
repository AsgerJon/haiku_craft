//! SectionMesh: the triangles of one section, grouped by render layer
//! (Spec 13.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RenderLayer;
use haiku_core::{BlockPos, SectionPos};

use crate::lod::Lod;
use crate::packed_faces::PackedFaces;
use crate::vertex::Vertex;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Vertices per triangle (structural, R123).
const CORNERS: usize = 3;

/// The render layers of a section (structural, R583).
pub(crate) const LAYERS: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The mesh of one section: three lists of triangles, one per layer.
///
/// Vertices are not indexed: every three consecutive entries of a layer
/// form one triangle. Positions are in section-local block units, from 0
/// to 16 on each axis, so the origin is `pos().min_block()`. A section
/// whose faces are all hidden has an empty mesh and is not drawn.
///
/// Only the CPU path draws from the vertices. On the GPU path `pack` takes
/// them away on the mesh thread, and what stays is what the frame asks
/// for: the counts, and the blocks that are drawn apart (R583).
#[derive(Clone, Debug, PartialEq)]
pub struct SectionMesh {
  pos: SectionPos,
  revision: u32,
  /// The level of detail the mesh was built at (R365).
  lod: Lod,
  solid: Vec<Vertex>,
  cutout: Vec<Vertex>,
  translucent: Vec<Vertex>,
  /// The triangles of each layer, by `layer_index`, also when the
  /// vertices are gone.
  triangles: [usize; LAYERS],
  /// Whether `pack` took the vertices away.
  packed: bool,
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
  /// The wing mounts of the section, whose great wings are drawn apart from
  /// the mesh (R600), and the middle cells of its wing gates, which are
  /// drawn apart too (R632). Empty until `with_mounts` sets them.
  mounts: Vec<BlockPos>,
  /// The banners of the section, which are drawn apart from the mesh
  /// (R652). Empty until `with_banners` sets them.
  banners: Vec<BlockPos>,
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
    let triangles =
      [&solid, &cutout, &translucent].map(|layer| layer.len() / CORNERS);
    SectionMesh {
      pos,
      revision,
      lod,
      solid,
      cutout,
      translucent,
      triangles,
      packed: false,
      chests,
      signs: Vec::new(),
      pedestals: Vec::new(),
      mounts: Vec::new(),
      banners: Vec::new(),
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

  /// Sets the wing mounts and the wing gates of this mesh, by block position
  /// (R600, R632).
  pub fn with_mounts(mut self, mounts: Vec<BlockPos>) -> SectionMesh {
    self.mounts = mounts;
    self
  }

  /// Sets the banners of this mesh, by block position (R652).
  pub fn with_banners(mut self, banners: Vec<BlockPos>) -> SectionMesh {
    self.banners = banners;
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

  /// The wing mounts and the middle cells of the wing gates in this section,
  /// by block position (R600, R632). Both reach out of it.
  pub fn mounts(&self) -> &[BlockPos] {
    &self.mounts
  }

  /// The banners in this section, by block position (R652).
  pub fn banners(&self) -> &[BlockPos] {
    &self.banners
  }

  /// Whether something that is drawn with the section reaches out of it: the
  /// great wings and the wing gates (R600, R632), and the banners, which are
  /// two blocks high (R652).
  pub fn reaches_out(&self) -> bool {
    !self.mounts.is_empty() || !self.banners.is_empty()
  }

  /// The section this mesh belongs to.
  pub fn pos(&self) -> SectionPos {
    self.pos
  }

  /// The revision of the snapshot this mesh was built from.
  pub fn revision(&self) -> u32 {
    self.revision
  }

  /// Packs the faces for the GPU and lets the vertices go (R583).
  ///
  /// # Panics
  ///
  /// When the vertices are gone already, or as `PackedFaces::of`.
  pub(crate) fn pack(&mut self) -> PackedFaces {
    assert!(!self.packed, "a section mesh is packed once");
    self.packed = true;
    let layers: [&[Vertex]; LAYERS] =
      [&self.solid, &self.cutout, &self.translucent];
    let faces = PackedFaces::of(layers, self.lod);
    self.solid = Vec::new();
    self.cutout = Vec::new();
    self.translucent = Vec::new();
    faces
  }

  /// The triangles of `layer`, three vertices each.
  ///
  /// # Panics
  ///
  /// When `pack` took the vertices away: the mesh is drawn on the GPU.
  pub fn layer(&self, layer: RenderLayer) -> &[Vertex] {
    assert!(!self.packed, "the vertices of a packed mesh are on the GPU");
    match layer {
      RenderLayer::Solid => &self.solid,
      RenderLayer::Cutout => &self.cutout,
      RenderLayer::Translucent => &self.translucent,
    }
  }

  /// The number of triangles in all three layers together.
  pub fn triangle_count(&self) -> usize {
    self.triangles.iter().sum()
  }

  /// Whether `layer` holds a triangle.
  pub(crate) fn has_layer(&self, layer: RenderLayer) -> bool {
    self.triangles[layer_index(layer)] > 0
  }

  /// Whether the section has chests, signs, pedestals, wing mounts, wing
  /// gates, or banners, which are drawn apart from the mesh (R583, R600,
  /// R632, R652).
  pub fn has_extras(&self) -> bool {
    !self.chests.is_empty()
      || !self.signs.is_empty()
      || !self.pedestals.is_empty()
      || !self.mounts.is_empty()
      || !self.banners.is_empty()
  }

  /// Whether no layer holds a triangle and nothing is drawn apart from the
  /// mesh.
  pub fn is_empty(&self) -> bool {
    self.triangle_count() == 0 && !self.has_extras()
  }
}

/// The place of `layer` in a list of all `LAYERS`, in the order of the
/// draws (R583).
pub(crate) fn layer_index(layer: RenderLayer) -> usize {
  match layer {
    RenderLayer::Solid => 0,
    RenderLayer::Cutout => 1,
    RenderLayer::Translucent => 2,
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
      looks: None,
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
  fn r583_a_packed_mesh_keeps_what_the_frame_asks_for() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    let sign = BlockPos::new(1, 2, 3);
    let mut mesh = SectionMesh::new(
      pos,
      7,
      Lod::Mid,
      vec![corner(); 12],
      vec![],
      vec![corner(); 6],
      vec![],
    )
    .with_signs(vec![sign]);
    let faces = mesh.pack();
    assert_eq!(faces.counts(), [2, 0, 1]);
    assert_eq!(mesh.triangle_count(), 6);
    let layers = [
      RenderLayer::Solid,
      RenderLayer::Cutout,
      RenderLayer::Translucent,
    ];
    let filled = layers.map(|layer| mesh.has_layer(layer));
    assert_eq!(filled, [true, false, true]);
    assert_eq!(layers.map(layer_index), [0, 1, 2]);
    assert!(!mesh.is_empty());
    assert_eq!(mesh.signs(), [sign]);
    assert_eq!((mesh.revision(), mesh.lod()), (7, Lod::Mid));
    assert_eq!(mesh.solid.capacity(), 0, "the vertices are gone");
  }

  #[test]
  fn r600_a_wing_mount_is_drawn_apart_on_both_paths() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    let hook = BlockPos::new(4, 5, 6);
    let mesh =
      SectionMesh::new(pos, 1, Lod::Near, vec![], vec![], vec![], vec![]);
    assert!(mesh.mounts().is_empty() && !mesh.has_extras());
    let mut mesh = mesh.with_mounts(vec![hook]);
    assert!(mesh.has_extras() && !mesh.is_empty());
    assert_eq!(mesh.mounts(), [hook]);
    // On the GPU path the vertices go, and the mount stays.
    mesh.pack();
    assert!(mesh.has_extras());
    assert_eq!(mesh.mounts(), [hook]);
  }

  #[test]
  #[should_panic(expected = "on the GPU")]
  fn r583_a_packed_mesh_has_no_vertices_to_draw() {
    let pos = SectionPos { x: 0, y: 0, z: 0 };
    let mut mesh = SectionMesh::new(
      pos,
      0,
      Lod::Near,
      vec![corner(); 6],
      vec![],
      vec![],
      vec![],
    );
    mesh.pack();
    mesh.layer(RenderLayer::Solid);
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
