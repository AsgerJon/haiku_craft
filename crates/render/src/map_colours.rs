//! MapColours: the mean colour of each block, and what a column of land
//! looks like with it on a map of the dream (docs/aether_design.md, 10.3;
//! R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Biome, BlockId, BlockKind, BlockStateId, Content, FluidKind,
};
use haiku_core::{Direction, Rgb};
use haiku_world::LandTop;

use crate::biome_tint::{biome_tint, WHITE};
use crate::renderer::scale_channels;
use crate::texture_atlas::{TextureAtlas, TILE_SIDE};
use crate::texture_id::TextureId;
use crate::texture_pack_image::average;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How much of the ground a plant, a rail or a torch hides at least (APPROX,
/// R619). A flower fills a tenth of its picture, and at a tenth of its
/// colour a meadow would be plain grass.
const LEAST_COVER: f32 = 0.35;

/// How much water hides of its floor: at no depth, for each block of depth,
/// and at most (APPROX, R619). So a shallow ford shows its sand, and in the
/// deep a trace of the floor is left.
const WATER: (f32, f32, f32) = (0.50, 0.07, 0.92);

/// The light on rock that is cut open: on its top and on its side (APPROX,
/// R619). It is dark, so that the cavern of the point stands out.
const ROCK: (f32, f32) = (0.42, 0.30);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The mean colours of the blocks of one texture sheet (R619).
///
/// A block is looked at when a map first shows it, some 2,000 texels, and
/// then kept: a map meets a few dozen kinds of blocks again and again. The
/// sheet of a renderer keeps its pictures as long as the renderer lives, but
/// for those that move, such as water. The mean of such a one is that of the
/// frame that was shown when a map first asked for it.
#[derive(Clone, Debug)]
pub(crate) struct MapColours {
  /// The catalog, for the blocks and the biomes.
  content: &'static Content,
  /// The mean of the picture of each block from above and of that of its
  /// side, by block id, as 0xAARRGGBB, once a map has asked for them. The
  /// alpha says how much of its cell the picture fills.
  means: Vec<Option<[u32; 2]>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MapColours {
  /// No means yet.
  pub(crate) fn new(content: &'static Content) -> MapColours {
    MapColours {
      content,
      means: vec![None; content.blocks.len()],
    }
  }

  /// The colour of `land` from above and that of its side, in the light of
  /// a plain. `at` is its column in the world, by which the grass of a swamp
  /// changes. `atlas` is the same sheet in every call.
  ///
  /// The side is that of the ground, so a slope with grass on it shows
  /// earth. Leaves are their own ground.
  pub(crate) fn land(
    &mut self,
    atlas: &TextureAtlas,
    land: &LandTop,
    at: (i32, i32),
  ) -> (Rgb, Rgb) {
    let place = (land.biome, at);
    let (ground, _) = self.seen(atlas, land.ground, Direction::Up, place);
    let (side, _) = self.seen(atlas, land.ground, Direction::North, place);
    if land.rock {
      return (ground.scale(ROCK.0), side.scale(ROCK.1));
    }
    let top = match self.fluid_of(land) {
      Some(FluidKind::Lava) => {
        let lava = self.content.blocks.default_state(BlockKind::Lava);
        self.seen(atlas, lava, Direction::Up, place).0
      }
      Some(FluidKind::Water) => {
        // The top may be a plant that stands in the water.
        let water = self.content.blocks.default_state(BlockKind::Water);
        let (water, _) = self.seen(atlas, water, Direction::Up, place);
        let (first, each, most) = WATER;
        let hidden = (first + each * f32::from(land.depth)).min(most);
        ground.lerp(water, hidden)
      }
      None if land.top == land.ground => ground,
      None => {
        let (top, cover) = self.seen(atlas, land.top, Direction::Up, place);
        // A picture with nothing in it has no colour either.
        if cover == 0.0 {
          ground
        } else {
          ground.lerp(top, cover.max(LEAST_COVER))
        }
      }
    };
    (top, side)
  }

  /// The fluid that `land` lies under, or `None` where it is dry. A slab
  /// that holds water and stops a body is dry land.
  pub(crate) fn fluid_of(&self, land: &LandTop) -> Option<FluidKind> {
    let held = self.content.blocks.info(land.top).fluid?;
    (land.depth > 0).then_some(held.kind)
  }

  /// The mean colour of the side of the block `kind`, which no biome tints,
  /// such as a rock.
  pub(crate) fn side_of(
    &mut self,
    atlas: &TextureAtlas,
    kind: BlockKind,
  ) -> Rgb {
    let block = self.content.blocks.id(kind);
    let [_, side] = self.means(atlas, block);
    Rgb::from_hex(side & 0x00FF_FFFF)
  }

  /// The mean colour of the block of `state` seen on a face pointing `face`,
  /// which is up or north, with the tint that the world gives it there, and
  /// the share of the cell that its picture fills. `place` is its biome and
  /// its column in the world.
  fn seen(
    &mut self,
    atlas: &TextureAtlas,
    state: BlockStateId,
    face: Direction,
    place: (Biome, (i32, i32)),
  ) -> (Rgb, f32) {
    let info = self.content.blocks.info(state);
    let [above, side] = self.means(atlas, info.block);
    let mean = if face == Direction::Up { above } else { side };
    let tile = TextureId::for_face(info.block, face, None);
    let tint = if atlas.is_tinted(tile) {
      let (biome, (wx, wz)) = place;
      biome_tint(self.content, info.tint, biome, wx, wz)
    } else {
      WHITE
    };
    let factor = [tint.r, tint.g, tint.b].map(|c| f32::from(c) / 255.0);
    let colour = Rgb::from_hex(mean & 0x00FF_FFFF);
    (scale_channels(colour, factor), (mean >> 24) as f32 / 255.0)
  }

  /// The means of `block` from above and of its side (`means`), worked out
  /// when it is asked for first.
  fn means(&mut self, atlas: &TextureAtlas, block: BlockId) -> [u32; 2] {
    *self.means[block.index()].get_or_insert_with(|| {
      [Direction::Up, Direction::North].map(|face| {
        let tile = TextureId::for_face(block, face, None);
        let texels = (0..TILE_SIDE * TILE_SIDE)
          .map(|i| atlas.texel(tile, i % TILE_SIDE, i / TILE_SIDE));
        average(texels)
      })
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::mesh_builder::MeshBuilder;
  use crate::section_snapshot::{SectionSnapshot, SIDE};
  use haiku_content::{LeafType, RenderLayer, RockKind, TintKind};
  use haiku_core::SectionPos;

  /// The column in the world of the land of the tests: the cell (9, 9, 9)
  /// of the snapshot of section (0, 0, 0).
  const AT: (i32, i32) = (8, 8);

  /// Land with `top` on `ground` and so much fluid, in `biome`.
  fn land(
    top: BlockKind,
    ground: BlockKind,
    depth: u8,
    biome: Biome,
  ) -> LandTop {
    let blocks = &Content::get().blocks;
    LandTop {
      top: blocks.default_state(top),
      ground: blocks.default_state(ground),
      y: 70,
      depth,
      biome,
      rock: false,
    }
  }

  /// The colours of `land` with the built-in sheet, and the sheet.
  fn colours() -> (MapColours, TextureAtlas) {
    let c = Content::get();
    (MapColours::new(c), TextureAtlas::build(c))
  }

  /// The mean of the tile that `kind` shows on `face`, without a tint.
  fn plain(atlas: &TextureAtlas, kind: BlockKind, face: Direction) -> u32 {
    let block = Content::get().blocks.id(kind);
    let tile = TextureId::for_face(block, face, None);
    let texels = (0..TILE_SIDE)
      .flat_map(|y| (0..TILE_SIDE).map(move |x| (x, y)))
      .map(|(x, y)| atlas.texel(tile, x, y));
    average(texels)
  }

  /// The tint that the mesh of the world gives the top of a block of `kind`
  /// that stands alone at `AT` in `biome`.
  fn tint_in_world(
    atlas: &TextureAtlas,
    kind: BlockKind,
    biome: Biome,
  ) -> [f32; 3] {
    let c = Content::get();
    let count = SIDE * SIDE * SIDE;
    let mut states = vec![BlockStateId::AIR; count];
    states[(9 * SIDE + 9) * SIDE + 9] = c.blocks.default_state(kind);
    let snapshot = SectionSnapshot::from_parts(
      SectionPos { x: 0, y: 0, z: 0 },
      1,
      states,
      vec![0; count],
      vec![15; count],
      vec![biome; SIDE * SIDE],
    );
    let mesh = MeshBuilder::new(c, atlas, &snapshot, false).build();
    let tile = TextureId::for_face(c.blocks.id(kind), Direction::Up, None);
    [RenderLayer::Solid, RenderLayer::Cutout, RenderLayer::Translucent]
      .into_iter()
      .flat_map(|layer| mesh.layer(layer))
      .find(|vertex| vertex.tile as usize == tile.index())
      .expect("the top of the block is drawn")
      .tint
  }

  #[test]
  fn r619_the_tint_of_a_map_is_that_of_the_world() {
    let (mut colours, atlas) = colours();
    let c = Content::get();
    let grass = BlockKind::GrassBlock;
    for biome in [Biome::Plains, Biome::Swamp, Biome::Badlands] {
      let tint = tint_in_world(&atlas, grass, biome);
      let mean = plain(&atlas, grass, Direction::Up) & 0x00FF_FFFF;
      let top = colours.land(&atlas, &land(grass, grass, 0, biome), AT).0;
      let lit = scale_channels(Rgb::from_hex(mean), tint);
      assert_eq!(top, lit, "{biome:?}");
    }
    // The side of the same block shows earth, which no biome tints.
    let plains = land(grass, grass, 0, Biome::Plains);
    let side = plain(&atlas, grass, Direction::North) & 0x00FF_FFFF;
    assert_eq!(colours.land(&atlas, &plains, AT).1.to_u32(), side);
    let info = c.blocks.info(plains.top);
    assert_eq!(info.tint, TintKind::Grass, "the block itself has a tint");
  }

  #[test]
  fn r619_a_plant_lets_the_ground_show_and_snow_hides_it() {
    let (mut colours, atlas) = colours();
    let grass = BlockKind::GrassBlock;
    let meadow = land(grass, grass, 0, Biome::Plains);
    let ground = colours.land(&atlas, &meadow, AT).0;
    let snowed = land(BlockKind::SnowLayer, grass, 0, Biome::Plains);
    let snow = plain(&atlas, BlockKind::SnowLayer, Direction::Up);
    assert_eq!(snow >> 24, 0xFF, "the picture of snow has no hole");
    let seen = colours.land(&atlas, &snowed, AT).0;
    assert_eq!(seen.to_u32(), snow & 0x00FF_FFFF);
    // A mushroom fills two fifths of its picture, and hides that much.
    let mushroom = land(BlockKind::RedMushroom, grass, 0, Biome::Plains);
    let mean = plain(&atlas, BlockKind::RedMushroom, Direction::Up);
    let cover = (mean >> 24) as f32 / 255.0;
    assert!((0.35..0.5).contains(&cover), "{cover}");
    let red = Rgb::from_hex(mean & 0x00FF_FFFF);
    let seen = colours.land(&atlas, &mushroom, AT).0;
    assert_eq!(seen, ground.lerp(red, cover));
    // The side stays that of the ground.
    let sides = [meadow, snowed, mushroom];
    let sides = sides.map(|l| colours.land(&atlas, &l, AT).1);
    assert!(sides.iter().all(|&side| side == sides[0]), "{sides:?}");
  }

  #[test]
  fn r619_a_thin_thing_is_seen_and_an_empty_picture_is_not() {
    let (mut colours, atlas) = colours();
    let grass = BlockKind::GrassBlock;
    let meadow = land(grass, grass, 0, Biome::Plains);
    let ground = colours.land(&atlas, &meadow, AT).0;
    let railed = land(BlockKind::Rail, grass, 0, Biome::Plains);
    let rail = Content::get().blocks.id(BlockKind::Rail).index();
    // A picture that fills a sixteenth of its cell, and one that is clear.
    colours.means[rail] = Some([0x10FF_0000, 0]);
    let seen = colours.land(&atlas, &railed, AT).0;
    assert_eq!(seen, ground.lerp(Rgb::from_hex(0xFF0000), LEAST_COVER));
    colours.means[rail] = Some([0, 0]);
    assert_eq!(colours.land(&atlas, &railed, AT).0, ground);
  }

  #[test]
  fn r619_deep_water_hides_its_floor_and_a_ford_does_not() {
    let (mut colours, atlas) = colours();
    let (sand, water) = (BlockKind::Sand, BlockKind::Water);
    let mut lake = |depth: u8, top: BlockKind| {
      colours.land(&atlas, &land(top, sand, depth, Biome::Plains), AT)
    };
    let away = |a: Rgb, b: Rgb| {
      let far = |a: u8, b: u8| i32::from(a.abs_diff(b));
      far(a.r, b.r) + far(a.g, b.g) + far(a.b, b.b)
    };
    let dry = lake(0, sand).0;
    let depths = [1, 3, 6, 40, 255].map(|depth| lake(depth, water).0);
    for pair in depths.windows(2).take(2) {
      assert!(away(pair[0], dry) < away(pair[1], dry), "{pair:?}");
    }
    assert_eq!(depths[2], depths[3], "from 6 blocks on it is the same");
    assert_eq!(depths[3], depths[4]);
    // Kelp that stands in it is water too.
    assert_eq!(lake(3, BlockKind::Kelp).0, depths[1]);
    assert_eq!(lake(3, water).1, lake(0, sand).1, "the side is sand");
  }

  #[test]
  fn r619_lava_is_its_own_colour_and_rock_is_dark() {
    let (mut colours, atlas) = colours();
    let rack = BlockKind::Rock(RockKind::Netherrack);
    let lava = land(BlockKind::Lava, rack, 9, Biome::Plains);
    assert_eq!(colours.fluid_of(&lava), Some(FluidKind::Lava));
    let mean = plain(&atlas, BlockKind::Lava, Direction::Up);
    let (top, side) = colours.land(&atlas, &lava, AT);
    assert_eq!(top.to_u32(), mean & 0x00FF_FFFF);
    assert_eq!(side, colours.side_of(&atlas, rack));
    let open = land(rack, rack, 0, Biome::Plains);
    let rock = LandTop { rock: true, ..open };
    assert_eq!(colours.fluid_of(&open), None);
    let (floor, wall) = colours.land(&atlas, &open, AT);
    let cut = colours.land(&atlas, &rock, AT);
    assert_eq!(cut, (floor.scale(0.42), wall.scale(0.30)));
  }

  #[test]
  fn r619_the_holes_of_a_picture_do_not_darken_it() {
    let (mut colours, atlas) = colours();
    let leaves = BlockKind::Leaves(LeafType::Cherry);
    let mean = plain(&atlas, leaves, Direction::Up);
    assert!(mean >> 24 < 0xFF, "leaves have holes");
    let tree = land(leaves, leaves, 0, Biome::Plains);
    let (top, side) = colours.land(&atlas, &tree, AT);
    assert_eq!(top.to_u32(), mean & 0x00FF_FFFF);
    // The built-in cherry leaves are E7A9C0 on every side.
    for colour in [top, side] {
      assert!(colour.r > 0xD0 && colour.g > 0x90, "{colour:?}");
    }
  }
}
