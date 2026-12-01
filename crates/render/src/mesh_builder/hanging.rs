//! Thin and hanging blocks: ladders, lanterns, chains, and rods (R202).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshBuilder<'_> {
  /// Meshes the ladder, lantern, chain, or rod at `cell` (R202).
  ///
  /// Each is the boxes of its shape table, culled like any other box
  /// (Spec 13.2.1). A ladder takes its front from its facing, and a
  /// chain or rod takes its end and side tiles from its axis.
  ///
  /// # Panics
  ///
  /// When the block is not one of the four models, which the dispatch
  /// in `cell` never sends here, or when a chain or rod lacks its axis
  /// or facing.
  pub(super) fn hanging(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let content = self.content;
    let axis = match content.blocks.def(info.block).model {
      BlockModel::Ladder | BlockModel::Lantern => None,
      BlockModel::Chain => Some(self.column_axis(state)),
      BlockModel::Rod => Some(self.rod_axis(state)),
      other => panic!("{other:?} is not a hanging model"),
    };
    let front = self.front_of(state);
    let boxes = content.blocks.shape(info.outline).iter().map(cell_box);
    self.boxed(cell, info, axis, front, boxes);
  }

  /// The axis a lightning rod runs along, from its six-way `Facing`.
  ///
  /// # Panics
  ///
  /// When the state has no `Facing` value, or the value is 6 or more.
  fn rod_axis(&self, state: BlockStateId) -> Axis {
    let raw = self
      .content
      .blocks
      .value(state, PropertyKey::Facing)
      .expect("a lightning rod declares its facing");
    Direction::from_index(usize::from(raw)).axis()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use crate::texture_id::Front;
  use haiku_content::{Biome, CopperStage};
  use haiku_core::SectionPos;

  /// A snapshot of section (0, 0, 0) with open sky and the given cells
  /// set (snapshot coordinates).
  fn snapshot_with(cells: &[([usize; 3], BlockStateId)]) -> SectionSnapshot {
    let count = SIDE * SIDE * SIDE;
    let mut states = vec![BlockStateId::AIR; count];
    for (c, state) in cells {
      states[(c[1] * SIDE + c[2]) * SIDE + c[0]] = *state;
    }
    SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      1,
      states,
      vec![0; count],
      vec![15; count],
      vec![Biome::Plains; SIDE * SIDE],
    )
  }

  /// The mesh of a snapshot with `cells` set, built without smoothing.
  fn mesh_of(cells: &[([usize; 3], BlockStateId)]) -> SectionMesh {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let snap = snapshot_with(cells);
    MeshBuilder::new(content, &atlas, &snap, false).build()
  }

  /// The default state of `kind` with property `key` set to `value`.
  fn state_with(
    kind: BlockKind,
    key: PropertyKey,
    value: u8,
  ) -> BlockStateId {
    let content = Content::get();
    let base = content.blocks.default_state(kind);
    content.blocks.with_value(base, key, value)
  }

  /// The vertices of `mesh` in the render layer that `state` is drawn in.
  fn layer_of(mesh: &SectionMesh, state: BlockStateId) -> &[Vertex] {
    let layer = Content::get().blocks.info(state).render_layer;
    mesh.layer(layer)
  }

  /// The lowest y coordinate among `verts`.
  fn lowest(verts: &[Vertex]) -> f32 {
    verts
      .iter()
      .map(|v| v.position[1])
      .fold(f32::INFINITY, f32::min)
  }

  /// Asserts that `verts` lie in the thin rod of cell 9 that runs along
  /// `axis`: full length along `axis`, and 6 to 10 sixteenths across it.
  /// Cell 9 starts at mesh coordinate 8 on every axis.
  fn assert_thin_along(verts: &[Vertex], axis: usize) {
    let thin = 6.0 / 16.0 - 1e-6..=10.0 / 16.0 + 1e-6;
    for v in verts {
      for (k, coord) in v.position.iter().enumerate() {
        let p = coord - 8.0;
        if k == axis {
          assert!((0.0 - 1e-6..=1.0 + 1e-6).contains(&p), "axis {k}: {p}");
        } else {
          assert!(thin.contains(&p), "across axis {k}: {p}");
        }
      }
    }
  }

  /// A ladder alone draws its plate, with its front tile on the face it
  /// faces, and the plate hangs on the wall opposite that face.
  #[test]
  fn hanging_ladder_alone_draws_a_thin_plate_with_its_front_outward() {
    let content = Content::get();
    let ladder =
      state_with(BlockKind::Ladder, PropertyKey::HorizontalFacing, 0);
    let mesh = mesh_of(&[([9, 9, 9], ladder)]);
    let drawn = layer_of(&mesh, ladder);
    assert_eq!(drawn.len(), 6 * 6, "a plate is a box of six faces");
    // Facing north, the wall is on the south side, so the plate spans z
    // from 13 to 16 sixteenths of cell 9.
    for v in drawn {
      let z = v.position[2] - 8.0;
      assert!((13.0 / 16.0 - 1e-6..=1.0 + 1e-6).contains(&z), "z {z}");
    }
    let block = content.blocks.id(BlockKind::Ladder);
    let front = Front {
      direction: Direction::North,
      lit: false,
    };
    let tile =
      TextureId::for_oriented(block, Direction::North, None, Some(front));
    let fronts = drawn
      .iter()
      .filter(|v| v.tile == tile.index() as u32)
      .count();
    assert_eq!(fronts, 6, "one face shows the front tile");
  }

  /// A standing lantern alone draws its body and its lid, 12 faces.
  #[test]
  fn hanging_lantern_alone_draws_its_body_and_lid() {
    let lantern = Content::get().blocks.default_state(BlockKind::Lantern);
    let mesh = mesh_of(&[([9, 9, 9], lantern)]);
    assert_eq!(layer_of(&mesh, lantern).len(), 2 * 6 * 6);
  }

  /// A hanging lantern sits one sixteenth higher than a standing one.
  #[test]
  fn hanging_lantern_hangs_one_sixteenth_above_a_standing_one() {
    let standing = Content::get().blocks.default_state(BlockKind::Lantern);
    let hanging = state_with(BlockKind::Lantern, PropertyKey::Hanging, 1);
    let low = mesh_of(&[([9, 9, 9], standing)]);
    let high = mesh_of(&[([9, 9, 9], hanging)]);
    let base = lowest(layer_of(&low, standing));
    let lifted = lowest(layer_of(&high, hanging));
    assert!((base - 8.0).abs() < 1e-6, "standing base at {base}");
    let want = 8.0 + 1.0 / 16.0;
    assert!((lifted - want).abs() < 1e-6, "hanging base at {lifted}");
  }

  /// A chain along X draws six faces of a rod that runs the whole cell.
  #[test]
  fn hanging_chain_along_x_is_a_thin_rod_across_the_cell() {
    let chain = state_with(BlockKind::IronChain, PropertyKey::Axis, 0);
    let mesh = mesh_of(&[([9, 9, 9], chain)]);
    let drawn = layer_of(&mesh, chain);
    assert_eq!(drawn.len(), 6 * 6, "a rod is a box of six faces");
    assert_thin_along(drawn, 0);
  }

  /// A lightning rod facing west draws a rod along X, thin in y and z.
  #[test]
  fn hanging_rod_facing_west_is_a_thin_rod_along_x() {
    // Direction::West is index 4, the stored Facing value.
    let rod = state_with(
      BlockKind::LightningRod(CopperStage::Unaffected),
      PropertyKey::Facing,
      4,
    );
    let mesh = mesh_of(&[([9, 9, 9], rod)]);
    let drawn = layer_of(&mesh, rod);
    assert_eq!(drawn.len(), 6 * 6, "a rod is a box of six faces");
    assert_thin_along(drawn, 0);
  }

  /// A lightning rod with its default facing stands upright along Y.
  #[test]
  fn hanging_rod_by_default_stands_upright() {
    let rod = Content::get()
      .blocks
      .default_state(BlockKind::LightningRod(CopperStage::Unaffected));
    let mesh = mesh_of(&[([9, 9, 9], rod)]);
    assert_thin_along(layer_of(&mesh, rod), 1);
  }
}
