//! Cactus and fire (R202).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far fire lies off the block that it clings to, in blocks: next to
/// nothing, but so far that the two do not flicker (own tunable, R658).
const FIRE_GAP: f32 = 1.0 / 32.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MeshBuilder<'_> {
  /// Meshes the cactus or fire at `cell` (R202).
  ///
  /// A cactus is the inset box of its shape table, so its faces are culled
  /// like any other box: its bottom is hidden by a full cube beneath it,
  /// its sides show the side tile, and its top shows the top tile. Fire
  /// that stands on something is two crossed planes (Spec 13.2.1), and fire
  /// that only clings to something lies flat against it (R658).
  ///
  /// # Panics
  ///
  /// When the block is neither a cactus nor fire, which the dispatch in
  /// `cell` never sends here.
  pub(super) fn cactus_fire(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let model = self.content.blocks.def(info.block).model;
    match model {
      BlockModel::Cactus => {
        let front = self.front_of(state);
        self.shaped(cell, info, front);
      }
      BlockModel::Fire => {
        let faces = self.fire_clings_to(cell);
        if faces.is_empty() {
          self.cross(cell, info);
          return;
        }
        let texture =
          TextureId::for_face(info.block, Direction::North, None);
        let sheets: Vec<[[f32; 3]; 4]> =
          faces.into_iter().map(fire_sheet).collect();
        self.planes(cell, info, texture, &sheets, WHITE);
      }
      other => panic!("{other:?} is not a cactus or fire model"),
    }
  }

  /// The sides on which the fire at `cell` has a block that burns, when
  /// nothing under it carries it (the playtest of 28 December 2026, 4;
  /// R658). It is carried by a block with a whole top and by one that burns,
  /// as `fire_can_survive` of the world has it. None when it is carried.
  fn fire_clings_to(&self, cell: [usize; 3]) -> Vec<Direction> {
    let blocks = &self.content.blocks;
    let beside = |side: Direction| {
      *blocks.info(self.state_at(offset_cell(cell, offset_of(side))))
    };
    let burns = |side: Direction| {
      beside(side).flags.contains(StateFlags::FLAMMABLE)
    };
    let below = blocks.shape(beside(Direction::Down).collision);
    let whole = [0.0, 1.0, 0.0, 1.0];
    let carried =
      covers_area(whole, &flush_areas(below, Direction::Down));
    if carried || burns(Direction::Down) {
      return Vec::new();
    }
    Direction::HORIZONTAL
      .into_iter()
      .chain([Direction::Up])
      .filter(|side| burns(*side))
      .collect()
  }
}

/// The corners of the fire that lies against the face of the block on the
/// side `side`, in the order of `CROSS_UV`, with its foot down. Under a
/// ceiling its foot is in the south.
fn fire_sheet(side: Direction) -> [[f32; 3]; 4] {
  let (near, far) = (FIRE_GAP, 1.0 - FIRE_GAP);
  match side {
    Direction::North => {
      let [a, b] = [0.0, 1.0].map(|y| [[0.0, y, near], [1.0, y, near]]);
      [a[0], a[1], b[1], b[0]]
    }
    Direction::South => {
      [[0.0, 0.0, far], [1.0, 0.0, far], [1.0, 1.0, far], [0.0, 1.0, far]]
    }
    Direction::West => {
      let [a, b] = [0.0, 1.0].map(|y| [[near, y, 0.0], [near, y, 1.0]]);
      [a[0], a[1], b[1], b[0]]
    }
    Direction::East => {
      [[far, 0.0, 0.0], [far, 0.0, 1.0], [far, 1.0, 1.0], [far, 1.0, 0.0]]
    }
    Direction::Up => {
      [[0.0, far, 1.0], [1.0, far, 1.0], [1.0, far, 0.0], [0.0, far, 0.0]]
    }
    Direction::Down => panic!("fire stands on what is under it"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use haiku_content::{Biome, RockKind};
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

  /// The default state of `kind`.
  fn default_of(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  /// The state of `kind` at age `age`, from its default.
  fn aged(kind: BlockKind, age: u8) -> BlockStateId {
    let content = Content::get();
    let base = content.blocks.default_state(kind);
    content.blocks.with_value(base, PropertyKey::Age, age)
  }

  /// A cactus alone draws its six faces in its own render layer.
  #[test]
  fn cactus_fire_cactus_alone_draws_its_six_faces() {
    let content = Content::get();
    let cactus = default_of(BlockKind::Cactus);
    let mesh = mesh_of(&[([9, 9, 9], cactus)]);
    let layer = content.blocks.info(cactus).render_layer;
    assert!(!mesh.layer(layer).is_empty());
    assert_eq!(mesh.layer(layer).len(), 6 * 6);
  }

  /// A cactus on a full cube hides its bottom face, so the cactus draws
  /// five faces beside the six faces of the stone.
  #[test]
  fn cactus_fire_cactus_on_stone_hides_its_bottom_face() {
    let content = Content::get();
    let cactus = default_of(BlockKind::Cactus);
    let stone = default_of(BlockKind::Rock(RockKind::Stone));
    let mesh = mesh_of(&[([9, 9, 9], cactus), ([9, 8, 9], stone)]);
    let layer = content.blocks.info(cactus).render_layer;
    assert_eq!(mesh.layer(layer).len(), (6 + 5) * 6);
  }

  /// A cactus alone has one top face on the top tile, one bottom face on
  /// the bottom tile, and four sides on the side tile.
  #[test]
  fn cactus_fire_cactus_top_uses_the_top_tile_and_sides_the_side_tile() {
    let content = Content::get();
    let cactus = default_of(BlockKind::Cactus);
    let block = content.blocks.info(cactus).block;
    let top = TextureId::for_face(block, Direction::Up, None).index();
    let bottom = TextureId::for_face(block, Direction::Down, None).index();
    let side = TextureId::for_face(block, Direction::North, None).index();
    let mesh = mesh_of(&[([9, 9, 9], cactus)]);
    let layer = content.blocks.info(cactus).render_layer;
    let solid = mesh.layer(layer);
    let count =
      |tile: usize| solid.iter().filter(|v| v.tile == tile as u32).count();
    assert_eq!(count(top), 6, "one top face");
    assert_eq!(count(bottom), 6, "one bottom face");
    assert_eq!(count(side), 4 * 6, "four side faces");
    for v in solid.iter().filter(|v| v.tile == top as u32) {
      assert!((v.position[1] - 9.0).abs() < 1e-6, "{:?}", v.position);
    }
  }

  /// A cactus is inset one sixteenth from each side of its cell, so no
  /// vertex lies on the cell's edge in x or z.
  #[test]
  fn cactus_fire_cactus_is_inset_one_sixteenth_from_each_side() {
    let content = Content::get();
    let cactus = default_of(BlockKind::Cactus);
    let mesh = mesh_of(&[([9, 9, 9], cactus)]);
    let layer = content.blocks.info(cactus).render_layer;
    let solid = mesh.layer(layer);
    for axis in [0, 2] {
      let low = solid
        .iter()
        .map(|v| v.position[axis])
        .fold(f32::INFINITY, f32::min);
      let high = solid
        .iter()
        .map(|v| v.position[axis])
        .fold(f32::NEG_INFINITY, f32::max);
      // Cell 9 starts at mesh coordinate 8 on every axis.
      assert!(
        (low - (8.0 + 1.0 / 16.0)).abs() < 1e-6,
        "axis {axis}: {low}"
      );
      assert!(
        (high - (8.0 + 15.0 / 16.0)).abs() < 1e-6,
        "axis {axis}: {high}"
      );
    }
  }

  /// Fire beside a log and with nothing under it lies flat against the log,
  /// and under one flat against its underside (R658).
  #[test]
  fn r658_fire_that_only_clings_lies_against_what_burns() {
    let fire = default_of(BlockKind::Fire);
    let log = default_of(BlockKind::Log(haiku_content::WoodType::Oak));
    let stone = default_of(BlockKind::Rock(RockKind::Stone));
    // The log, the axis across the sheet, and its place in the section.
    for (at, axis, place) in [
      ([9, 9, 8], 2, 8.0 + FIRE_GAP),
      ([9, 9, 10], 2, 9.0 - FIRE_GAP),
      ([8, 9, 9], 0, 8.0 + FIRE_GAP),
      ([10, 9, 9], 0, 9.0 - FIRE_GAP),
      ([9, 10, 9], 1, 9.0 - FIRE_GAP),
    ] {
      let mesh = mesh_of(&[([9, 9, 9], fire), (at, log)]);
      let cutout = mesh.layer(RenderLayer::Cutout);
      assert_eq!(cutout.len(), 2 * 6, "one sheet, seen from both sides");
      for v in cutout {
        let off = (v.position[axis] - place).abs();
        assert!(off < 1e-6, "{at:?}: {:?}", v.position);
      }
      // On a floor it stands upright, whatever burns beside it.
      for floor in [stone, log] {
        let cells = [([9, 9, 9], fire), (at, log), ([9, 8, 9], floor)];
        let cutout = mesh_of(&cells);
        assert_eq!(cutout.layer(RenderLayer::Cutout).len(), 2 * 2 * 6);
      }
    }
    // Between two logs it is on both, and stone alone does not carry it.
    let logs = [([9, 9, 9], fire), ([9, 9, 8], log), ([8, 9, 9], log)];
    assert_eq!(mesh_of(&logs).layer(RenderLayer::Cutout).len(), 4 * 6);
  }

  /// Fire alone draws two crossed planes in the cutout layer, all on its
  /// north tile.
  #[test]
  fn cactus_fire_fire_alone_draws_two_crossed_planes_in_the_cutout_layer() {
    let content = Content::get();
    let fire = default_of(BlockKind::Fire);
    let mesh = mesh_of(&[([9, 9, 9], fire)]);
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 2 * 2 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
    let block = content.blocks.info(fire).block;
    let tile = TextureId::for_face(block, Direction::North, None).index();
    assert!(cutout.iter().all(|v| v.tile == tile as u32));
  }

  /// Fire draws the same static tile at every age, since it is not
  /// animated.
  #[test]
  fn cactus_fire_fire_is_static_at_every_age() {
    let young = mesh_of(&[([9, 9, 9], aged(BlockKind::Fire, 0))]);
    let old = mesh_of(&[([9, 9, 9], aged(BlockKind::Fire, 15))]);
    assert_eq!(
      young.layer(RenderLayer::Cutout),
      old.layer(RenderLayer::Cutout)
    );
  }
}
