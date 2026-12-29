//! Carver: cuts caves and ravines out of the centre chunk (Spec 2.9.2).
//!
//! Each chunk looks for starts in every chunk within `SOURCE_RADIUS` of
//! it [L778], so a tunnel that begins elsewhere still cuts this chunk. The
//! carver writes only into the centre chunk, and the result depends only
//! on the seed, the centre position and the blocks of the centre chunk.
//!
//! Carved blocks: stone (the overworld base stone tag, Spec 2.8), dirt,
//! grass block, mycelium and gravel. Gap: the spec does not list the
//! carvable blocks, so sand, sandstone, clay, snow, ice and the other
//! dirt-like blocks are left solid (APPROX, R368). Bedrock is never carved
//! [L426].
//!
//! Carved space takes the fluid that the aquifers give an empty block at
//! that position (Spec 2.4): air, water, or lava below Y -54 [L499]. A
//! position the aquifers wall off stays solid (APPROX: the spec's "no
//! carve into an aquifer boundary" is read this way, inferred).
//!
//! A carved block is kept solid when the block above it is water, so a
//! tunnel does not drain a lake or the ocean (Spec 2.9.2, L782, APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, BlockTag, Content, FluidKind,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::carver_kind::CarverKind;
use crate::ellipsoid::Ellipsoid;
use crate::tunnel::Tunnel;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks in each direction that a carver searches for starts [L778].
///
/// The spec says "a radius of 8 chunks around it".
const SOURCE_RADIUS: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One classic carver, applied to the centre chunk of a region.
///
/// `Carver::carve` is the carver's whole effect on a chunk. It runs after
/// the terrain and the surface rules, before the feature steps (Spec 2.12,
/// L895).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Carver {
  /// Which of the three carvers this is.
  kind: CarverKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Carver {
  /// The carver of `kind`.
  pub(crate) fn new(kind: CarverKind) -> Carver {
    Carver { kind }
  }

  /// Carves this carver's tunnels into the centre chunk of `region`.
  ///
  /// `fluid` gives the aquifer answer for a block position of the centre
  /// chunk (see the module notes): `None` is a wall that stays solid,
  /// `Some(None)` is air, and `Some(Some(f))` is the fluid `f`.
  ///
  /// # Panics
  ///
  /// When `fluid` is called for a column outside the centre chunk, which
  /// this carver never does.
  pub(crate) fn carve(
    &self,
    region: &mut ChunkRegion,
    seed: i64,
    fluid: &dyn Fn(BlockPos) -> Option<Option<FluidKind>>,
  ) {
    let centre = region.center();
    for dz in -SOURCE_RADIUS..=SOURCE_RADIUS {
      for dx in -SOURCE_RADIUS..=SOURCE_RADIUS {
        let source = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut rng = Rng::for_chunk(seed, self.kind.salt(), source);
        if !rng.chance(self.kind.chance()) {
          continue;
        }
        for _ in 0..self.kind.starts(&mut rng) {
          let start = start_point(&mut rng, source, self.kind);
          let tunnel = match self.kind {
            CarverKind::Ravine => Tunnel::ravine(&mut rng, start),
            CarverKind::Cave | CarverKind::ExtraUndergroundCave => {
              Tunnel::cave(&mut rng, start)
            }
          };
          for shape in tunnel.shapes() {
            carve_ellipsoid(region, shape, fluid);
          }
        }
      }
    }
  }
}

/// A start point in the source chunk, at the centre of a block.
///
/// The column is uniform in the chunk, and the height is uniform over the
/// carver's start range [L779 to L781].
fn start_point(
  rng: &mut Rng,
  source: ChunkPos,
  kind: CarverKind,
) -> [f64; 3] {
  let (lo, hi) = kind.start_range();
  let width = CHUNK_WIDTH as u32;
  let x = source.min_block_x() + rng.below(width) as i32;
  let z = source.min_block_z() + rng.below(width) as i32;
  let y = rng.range_i32(lo, hi);
  [f64::from(x) + 0.5, f64::from(y) + 0.5, f64::from(z) + 0.5]
}

/// Carves the blocks of `shape` that lie in the centre chunk.
///
/// The box of the shape is clipped to the centre chunk's columns and to
/// the overworld height range, so nothing outside the centre is written.
fn carve_ellipsoid(
  region: &mut ChunkRegion,
  shape: &Ellipsoid,
  fluid: &dyn Fn(BlockPos) -> Option<Option<FluidKind>>,
) {
  let centre = region.center();
  let (lo, hi) = shape.bounds();
  let heights = DimensionHeights::OVERWORLD;
  let x_max = centre.min_block_x() + CHUNK_WIDTH - 1;
  let z_max = centre.min_block_z() + CHUNK_WIDTH - 1;
  let x0 = lo[0].max(centre.min_block_x());
  let x1 = hi[0].min(x_max);
  let z0 = lo[2].max(centre.min_block_z());
  let z1 = hi[2].min(z_max);
  let y0 = lo[1].max(heights.min_y);
  let y1 = hi[1].min(heights.max_y());
  for y in y0..=y1 {
    for z in z0..=z1 {
      for x in x0..=x1 {
        if shape.contains(x, y, z) {
          carve_cell(region, BlockPos::new(x, y, z), fluid);
        }
      }
    }
  }
}

/// Carves one block of the centre chunk, if it is carvable and allowed.
///
/// A block that is not carvable, or that has water directly above it, or
/// that the aquifers wall off, is left as it is.
fn carve_cell(
  region: &mut ChunkRegion,
  pos: BlockPos,
  fluid: &dyn Fn(BlockPos) -> Option<Option<FluidKind>>,
) {
  let content = region.content();
  if !is_carvable(content, region.block(pos)) {
    return;
  }
  let above = pos.add(0, 1, 0);
  if region.contains(above) {
    let above_kind = content.blocks.kind_of(region.block(above));
    if above_kind == BlockKind::Water {
      return;
    }
  }
  let kind = match fluid(pos) {
    None => return,
    Some(None) => BlockKind::Air,
    Some(Some(FluidKind::Water)) => BlockKind::Water,
    Some(Some(FluidKind::Lava)) => BlockKind::Lava,
  };
  region.set_block(pos, content.blocks.default_state(kind));
}

/// Whether a carver may cut the block `state` (Spec 2.9.2, APPROX).
///
/// Overworld base stone (the tag of Spec 2.8, which covers stone, granite,
/// diorite, andesite, tuff and deepslate), dirt, grass block, mycelium (the
/// floor of the Mushroom Fields, which was grass before R596) and gravel.
fn is_carvable(content: &Content, state: BlockStateId) -> bool {
  let kind = content.blocks.kind_of(state);
  let dirt_like = matches!(
    kind,
    BlockKind::Dirt
      | BlockKind::GrassBlock
      | BlockKind::Mycelium
      | BlockKind::Gravel
  );
  let base_id = content.blocks.block_of(state);
  dirt_like || content.tags.block_has(BlockTag::BaseStoneOverworld, base_id)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{carve_cell, carve_ellipsoid, Carver};
  use crate::carver_kind::CarverKind;
  use crate::ellipsoid::Ellipsoid;
  use haiku_content::{BlockKind, BlockStateId, Content, FluidKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// The top of the stone in the test regions (Y 60, with air above).
  const STONE_TOP: i32 = 60;

  /// A region whose nine chunks hold stone from Y -64 to Y 60.
  ///
  /// `bedrock` puts the unbreakable layer at Y -64. `water` puts a layer
  /// of water at Y 61 over the centre chunk.
  fn stone_region(bedrock: bool, water: bool) -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let bed = content.blocks.default_state(BlockKind::Bedrock);
    let wet = content.blocks.default_state(BlockKind::Water);
    let mut world = World::new(1, Rng::new(1), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=STONE_TOP {
              let state = if bedrock && y == -64 { bed } else { stone };
              chunk.set_raw(lx, y, lz, state, content);
            }
            if water && dx == 0 && dz == 0 {
              chunk.set_raw(lx, STONE_TOP + 1, lz, wet, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(ChunkPos::new(0, 0))
      .expect("the nine chunks were inserted")
  }

  /// The fluid answer of an aquifer-free world: air everywhere.
  fn air(_: BlockPos) -> Option<Option<FluidKind>> {
    Some(None)
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// The number of centre-chunk blocks of `wanted` in Y `lo` to `hi`.
  fn count(
    region: &ChunkRegion,
    wanted: BlockKind,
    lo: i32,
    hi: i32,
  ) -> usize {
    let mut n = 0;
    for y in lo..=hi {
      for z in 0..16 {
        for x in 0..16 {
          if kind(region, BlockPos::new(x, y, z)) == wanted {
            n += 1;
          }
        }
      }
    }
    n
  }

  /// Every state of the centre chunk, from the lowest to the highest Y.
  fn centre_states(region: &ChunkRegion) -> Vec<BlockStateId> {
    let heights = DimensionHeights::OVERWORLD;
    let mut out = Vec::new();
    for y in heights.min_y..=heights.max_y() {
      for z in 0..16 {
        for x in 0..16 {
          out.push(region.block(BlockPos::new(x, y, z)));
        }
      }
    }
    out
  }

  #[test]
  fn r368_a_cave_opens_stone_below_the_surface() {
    let carved = (1..=8_i64).any(|seed| {
      let mut region = stone_region(false, false);
      Carver::new(CarverKind::Cave).carve(&mut region, seed, &air);
      count(&region, BlockKind::Air, -64, STONE_TOP) > 0
    });
    assert!(carved, "no seed of 1 to 8 opened a cave in stone");
  }

  #[test]
  fn r368_the_ravine_cuts_stone_too() {
    let carved = (1..=8_i64).any(|seed| {
      let mut region = stone_region(false, false);
      Carver::new(CarverKind::Ravine).carve(&mut region, seed, &air);
      count(&region, BlockKind::Air, -64, STONE_TOP) > 0
    });
    assert!(carved, "no seed of 1 to 8 cut a ravine into stone");
  }

  #[test]
  fn r368_bedrock_survives_every_carver() {
    for seed in 1..=8_i64 {
      let mut region = stone_region(true, false);
      for kind in CarverKind::ALL {
        Carver::new(kind).carve(&mut region, seed, &air);
      }
      let bedrock = count(&region, BlockKind::Bedrock, -64, -64);
      assert_eq!(bedrock, 256, "seed {seed} carved bedrock away");
    }
  }

  #[test]
  fn r368_the_same_seed_gives_the_same_carve() {
    let mut first = stone_region(true, false);
    let mut second = stone_region(true, false);
    Carver::new(CarverKind::Cave).carve(&mut first, 3, &air);
    Carver::new(CarverKind::Cave).carve(&mut second, 3, &air);
    assert_eq!(centre_states(&first), centre_states(&second));
  }

  #[test]
  fn r368_water_above_keeps_the_stone_under_it() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let pos = BlockPos::new(4, STONE_TOP, 9);
    let mut dry = stone_region(false, false);
    carve_cell(&mut dry, pos, &air);
    assert_eq!(kind(&dry, pos), BlockKind::Air, "a dry top was not cut");
    let mut wet = stone_region(false, true);
    carve_cell(&mut wet, pos, &air);
    assert_eq!(kind(&wet, pos), stone, "the water above was drained");
  }

  #[test]
  fn r368_carved_space_below_minus_54_is_lava() {
    let lava = |at: BlockPos| -> Option<Option<FluidKind>> {
      if at.y < -54 {
        Some(Some(FluidKind::Lava))
      } else {
        Some(None)
      }
    };
    let mut region = stone_region(false, false);
    let low = BlockPos::new(4, -55, 9);
    let high = BlockPos::new(4, -53, 9);
    carve_cell(&mut region, low, &lava);
    carve_cell(&mut region, high, &lava);
    assert_eq!(kind(&region, low), BlockKind::Lava, "no lava below -54");
    assert_eq!(kind(&region, high), BlockKind::Air, "air became lava");
  }

  #[test]
  fn r368_an_aquifer_wall_stays_solid() {
    let walled = |_: BlockPos| -> Option<Option<FluidKind>> { None };
    let stone = BlockKind::Rock(RockKind::Stone);
    let pos = BlockPos::new(4, 20, 9);
    let mut region = stone_region(false, false);
    carve_cell(&mut region, pos, &walled);
    assert_eq!(kind(&region, pos), stone, "a wall was carved");
  }

  #[test]
  fn r368_an_ellipsoid_carves_its_inside_blocks() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let centre = [8.5, 30.5, 8.5];
    let shape = Ellipsoid::new(centre, 3.0, 3.0, f64::NEG_INFINITY);
    let mut region = stone_region(false, false);
    carve_ellipsoid(&mut region, &shape, &air);
    assert_eq!(kind(&region, BlockPos::new(8, 30, 8)), BlockKind::Air);
    assert_eq!(kind(&region, BlockPos::new(8, 40, 8)), stone);
  }

  #[test]
  fn r368_an_ellipsoid_past_the_edge_writes_only_the_centre() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let centre = [15.5, 30.5, 8.5];
    let shape = Ellipsoid::new(centre, 4.0, 4.0, f64::NEG_INFINITY);
    let mut region = stone_region(false, false);
    carve_ellipsoid(&mut region, &shape, &air);
    assert_eq!(kind(&region, BlockPos::new(18, 30, 8)), stone);
    assert_eq!(kind(&region, BlockPos::new(14, 30, 8)), BlockKind::Air);
  }

  #[test]
  fn r368_the_carver_writes_only_the_centre_chunk() {
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut region = stone_region(false, false);
    Carver::new(CarverKind::Cave).carve(&mut region, 2, &air);
    for z in -16..32 {
      for x in -16..32 {
        if (0..16).contains(&x) && (0..16).contains(&z) {
          continue;
        }
        let at = BlockPos::new(x, 0, z);
        assert_eq!(kind(&region, at), stone, "{at:?} changed");
      }
    }
  }
}
