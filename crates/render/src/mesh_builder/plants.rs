//! Plant-like blocks: crops, stems, cocoa, vines, lily pads (R202), and
//! the water-life blocks of sea pickles, turtle eggs, and frogspawn (R238).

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
  /// Meshes the plant-like block at `cell` (R202).
  ///
  /// A crop is two crossed planes (Spec 13.2.1). A stem, cocoa pod, vine,
  /// sculk vein (R680), lily pad, sea pickle, turtle egg, or frogspawn is
  /// the boxes of its shape table, so its faces are culled like any other
  /// box, and a vine face against a solid block is hidden.
  ///
  /// # Panics
  ///
  /// When the block is not one of the nine plant models, which the
  /// dispatch in `cell` never sends here.
  pub(super) fn plant(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let model = self.content.blocks.def(info.block).model;
    match model {
      BlockModel::Crop => self.crop(cell, state, info),
      BlockModel::Stem
      | BlockModel::Cocoa
      | BlockModel::Vine
      | BlockModel::Multiface
      | BlockModel::LilyPad
      | BlockModel::SeaPickle
      | BlockModel::TurtleEgg
      | BlockModel::Frogspawn => {
        let front = self.front_of(state);
        self.shaped(cell, info, front);
      }
      other => panic!("{other:?} is not a plant model"),
    }
  }

  /// Meshes the crop at `cell` with the tile of its growth stage (R468).
  ///
  /// The crop is drawn as two crossed planes, as before, in the tile of
  /// its age (L1689), so each stage shows its own picture.
  ///
  /// # Panics
  ///
  /// When the block is not a crop, or its state has no age.
  fn crop(
    &mut self,
    cell: [usize; 3],
    state: BlockStateId,
    info: StateInfo,
  ) {
    let kind = match self.content.blocks.def(info.block).kind {
      BlockKind::Crop(kind) => kind,
      other => panic!("{other:?} is not a crop"),
    };
    let age = self
      .content
      .blocks
      .value(state, PropertyKey::Age)
      .expect("a crop has an age");
    let texture = self.atlas.crop_stage_tile(kind, age);
    self.cross_with(cell, info, texture);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::section_snapshot::SIDE;
  use haiku_content::{Biome, RockKind, WoodType};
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

  /// The highest y coordinate among `verts`, or negative infinity when
  /// there are none.
  fn top_of(verts: &[Vertex]) -> f32 {
    verts
      .iter()
      .map(|v| v.position[1])
      .fold(f32::NEG_INFINITY, f32::max)
  }

  /// A plant with the age `age` of the block `kind`, from its default.
  fn aged(kind: BlockKind, age: u8) -> BlockStateId {
    let content = Content::get();
    let base = content.blocks.default_state(kind);
    content.blocks.with_value(base, PropertyKey::Age, age)
  }

  /// A wheat crop alone is two crossed planes in the cutout layer.
  #[test]
  fn plant_wheat_draws_two_crossed_planes_in_the_cutout_layer() {
    let content = Content::get();
    let wheat = content
      .blocks
      .default_state(BlockKind::Crop(haiku_content::CropKind::Wheat));
    let mesh = mesh_of(&[([9, 9, 9], wheat)]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * 2 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  /// A pumpkin stem alone draws the six faces of its box.
  #[test]
  fn plant_pumpkin_stem_alone_draws_its_six_faces() {
    let content = Content::get();
    let stem = content.blocks.default_state(BlockKind::PumpkinStem);
    let mesh = mesh_of(&[([9, 9, 9], stem)]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  /// A melon stem rises from 2 sixteenths at age 0 to a full block.
  #[test]
  fn plant_stem_grows_from_two_sixteenths_to_a_full_block() {
    let young = aged(BlockKind::MelonStem, 0);
    let ripe = aged(BlockKind::MelonStem, 7);
    let low = mesh_of(&[([9, 9, 9], young)]);
    let high = mesh_of(&[([9, 9, 9], ripe)]);
    // The cell's base is at height 8 in mesh coordinates. Age 0 is
    // 2 sixteenths high, and age 7 fills the whole block.
    let young_top = top_of(low.layer(RenderLayer::Cutout));
    let ripe_top = top_of(high.layer(RenderLayer::Cutout));
    assert!((young_top - (8.0 + 2.0 / 16.0)).abs() < 1e-6, "{young_top}");
    assert!((ripe_top - 9.0).abs() < 1e-6, "{ripe_top}");
  }

  /// A cocoa pod with no log beside it draws all six faces.
  #[test]
  fn plant_cocoa_alone_draws_its_six_faces() {
    let content = Content::get();
    let cocoa = content.blocks.default_state(BlockKind::Cocoa);
    let mesh = mesh_of(&[([9, 9, 9], cocoa)]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 6 * 6);
  }

  /// A cocoa pod against a log hides the face that touches the log.
  #[test]
  fn plant_cocoa_on_a_jungle_log_hides_the_face_on_the_log() {
    let content = Content::get();
    let cocoa = content.blocks.default_state(BlockKind::Cocoa);
    // Facing north by default, so the log is the cell to the north.
    let log = content
      .blocks
      .default_state(BlockKind::Log(WoodType::Jungle));
    let mesh = mesh_of(&[([9, 9, 9], cocoa), ([9, 9, 8], log)]);
    let cutout = mesh.layer(RenderLayer::Cutout);
    // The pod has five faces left: the one touching the log is hidden.
    assert_eq!(cutout.len(), 5 * 6);
  }

  /// A vine panel against stone hides the face that lies on the stone.
  #[test]
  fn plant_vine_against_stone_hides_the_face_on_the_stone() {
    let content = Content::get();
    let vine = content.blocks.with_value(
      content.blocks.default_state(BlockKind::Vine),
      PropertyKey::North,
      1,
    );
    let stone = content
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let mesh = mesh_of(&[([9, 9, 9], vine), ([9, 9, 8], stone)]);
    // The panel on the north side has five faces left: its north face
    // lies on the stone and is hidden.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 5 * 6);
  }

  /// A sculk vein on the floor and on a wall draws both of its panels, and
  /// hides the face of each that lies on its block (R680).
  #[test]
  fn r680_a_sculk_vein_draws_a_panel_on_the_floor_too() {
    let blocks = &Content::get().blocks;
    let vein = blocks.default_state(BlockKind::SculkVein);
    let vein = blocks.with_value(vein, PropertyKey::Down, 1);
    let stone = blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let floor = ([9, 8, 9], stone);
    let mesh = mesh_of(&[([9, 9, 9], vein), floor]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 5 * 6);
    let top = top_of(mesh.layer(RenderLayer::Cutout));
    assert!((top - (8.0 + 1.0 / 16.0)).abs() < 1e-6, "{top}");
    let both = blocks.with_value(vein, PropertyKey::North, 1);
    let mesh = mesh_of(&[([9, 9, 9], both), floor, ([9, 9, 8], stone)]);
    // An edge of each of them lies on the stone of the other one.
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 2 * 4 * 6);
  }

  /// A vine that covers no face has no panels to draw.
  #[test]
  fn plant_vine_with_no_faces_draws_nothing() {
    let content = Content::get();
    let vine = content.blocks.default_state(BlockKind::Vine);
    let mesh = mesh_of(&[([9, 9, 9], vine)]);
    let drawn: usize = [
      RenderLayer::Solid,
      RenderLayer::Cutout,
      RenderLayer::Translucent,
    ]
    .iter()
    .map(|layer| mesh.layer(*layer).len())
    .sum();
    assert_eq!(drawn, 0, "a vine on no face has no panels");
  }

  /// A chorus plant alone draws the six faces of its central post, in the
  /// cutout layer (R252).
  #[test]
  fn r252_a_chorus_post_alone_draws_its_six_faces() {
    let content = Content::get();
    let post = content.blocks.default_state(BlockKind::ChorusPlant);
    let mesh = mesh_of(&[([9, 9, 9], post)]);
    assert_eq!(mesh.layer(RenderLayer::Cutout).len(), 6 * 6);
    assert!(mesh.layer(RenderLayer::Solid).is_empty());
  }

  /// A wheat crop draws the tile of its age at every stage, so each stage
  /// shows its own picture (R468, L1689).
  #[test]
  fn issue_crop_textures_a_wheat_crop_draws_the_tile_of_its_age() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let kind = haiku_content::CropKind::Wheat;
    for age in 0..=kind.max_age() {
      let state = aged(BlockKind::Crop(kind), age);
      let snap = snapshot_with(&[([9, 9, 9], state)]);
      let mesh = MeshBuilder::new(content, &atlas, &snap, false).build();
      let cutout = mesh.layer(RenderLayer::Cutout);
      let want = atlas.crop_stage_tile(kind, age).index() as u32;
      assert!(!cutout.is_empty(), "age {age} draws its planes");
      assert!(cutout.iter().all(|v| v.tile == want), "age {age}");
    }
  }

  /// A lily pad is a flat pad whose top stands one sixteenth up.
  #[test]
  fn plant_lily_pad_draws_a_flat_pad_one_sixteenth_high() {
    let content = Content::get();
    let pad = content.blocks.default_state(BlockKind::LilyPad);
    let mesh = mesh_of(&[([9, 9, 9], pad)]);
    let cutout = mesh.layer(RenderLayer::Cutout);
    assert_eq!(cutout.len(), 6 * 6);
    let top = top_of(cutout);
    assert!((top - (8.0 + 1.0 / 16.0)).abs() < 1e-6, "pad top at {top}");
  }
}
