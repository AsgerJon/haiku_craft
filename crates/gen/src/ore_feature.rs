//! OreFeature: one row of the ore table (Spec 2.8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::{Biome, BlockKind, BlockStateId, OreKind, RockKind};
use haiku_core::{BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::feature::Feature;
use crate::height_distribution::HeightDistribution;
use crate::ore_host::OreHost;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Length of the blob walk per block of blob size (own tunable, R90).
///
/// The walk is our own equivalent of a blob: the exact walk of the
/// original game is not copied, so the blob shape is APPROX.
const BLOB_LENGTH_PER_SIZE: f64 = 0.25;

/// Largest random offset of a blob block from the walk, in blocks (own
/// tunable, R90).
const BLOB_JITTER: f64 = 1.5;

/// Largest vertical lean of the blob walk, as a ratio (own tunable,
/// R90).
const BLOB_TILT: f64 = 0.5;

/// The ore table of the v1 overworld, in the order of Spec 2.8.2.
///
/// Each row cites its line of the spec table (L720 to L747). The rows
/// absent from v1 are listed with their reasons after the table. The
/// salts 10 000 to 10 025 belong to these rows alone (architecture 4.9).
const OVERWORLD_ORES: [OreFeature; 26] = [
  // Dirt (L720)
  OreFeature {
    block: BlockKind::Dirt,
    per_chunk: 7,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 0, hi: 160 },
    size: 33,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_000,
  },
  // Gravel (L721)
  OreFeature {
    block: BlockKind::Gravel,
    per_chunk: 14,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: 319 },
    size: 33,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_001,
  },
  // Granite, upper (L722)
  OreFeature {
    block: BlockKind::Rock(RockKind::Granite),
    per_chunk: 1,
    one_in: 6,
    height: HeightDistribution::Uniform { lo: 64, hi: 128 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_002,
  },
  // Granite, lower (L723)
  OreFeature {
    block: BlockKind::Rock(RockKind::Granite),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 0, hi: 60 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_003,
  },
  // Diorite, upper (L724)
  OreFeature {
    block: BlockKind::Rock(RockKind::Diorite),
    per_chunk: 1,
    one_in: 6,
    height: HeightDistribution::Uniform { lo: 64, hi: 128 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_004,
  },
  // Diorite, lower (L725)
  OreFeature {
    block: BlockKind::Rock(RockKind::Diorite),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 0, hi: 60 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_005,
  },
  // Andesite, upper (L726)
  OreFeature {
    block: BlockKind::Rock(RockKind::Andesite),
    per_chunk: 1,
    one_in: 6,
    height: HeightDistribution::Uniform { lo: 64, hi: 128 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_006,
  },
  // Andesite, lower (L727)
  OreFeature {
    block: BlockKind::Rock(RockKind::Andesite),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 0, hi: 60 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_007,
  },
  // Tuff (L728)
  OreFeature {
    block: BlockKind::Rock(RockKind::Tuff),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: 0 },
    size: 64,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_008,
  },
  // Coal, upper (L729)
  OreFeature {
    block: BlockKind::Ore(OreKind::Coal),
    per_chunk: 30,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 136, hi: 319 },
    size: 17,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_009,
  },
  // Coal, lower (L730)
  OreFeature {
    block: BlockKind::Ore(OreKind::Coal),
    per_chunk: 20,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: 0, hi: 192 },
    size: 17,
    discard_exposed: 0.5,
    biome: None,
    salt: 10_010,
  },
  // Iron, upper (L731)
  OreFeature {
    block: BlockKind::Ore(OreKind::Iron),
    per_chunk: 90,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: 80, hi: 384 },
    size: 9,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_011,
  },
  // Iron, middle (L732)
  OreFeature {
    block: BlockKind::Ore(OreKind::Iron),
    per_chunk: 10,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -24, hi: 56 },
    size: 9,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_012,
  },
  // Iron, small (L733)
  OreFeature {
    block: BlockKind::Ore(OreKind::Iron),
    per_chunk: 10,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: 72 },
    size: 4,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_013,
  },
  // Gold (L734)
  OreFeature {
    block: BlockKind::Ore(OreKind::Gold),
    per_chunk: 4,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -64, hi: 32 },
    size: 9,
    discard_exposed: 0.5,
    biome: None,
    salt: 10_014,
  },
  // Gold, lower: "0 or 1" per chunk is one blob in two chunks (L735)
  OreFeature {
    block: BlockKind::Ore(OreKind::Gold),
    per_chunk: 1,
    one_in: 2,
    height: HeightDistribution::Uniform { lo: -64, hi: -48 },
    size: 9,
    discard_exposed: 0.5,
    biome: None,
    salt: 10_015,
  },
  // Redstone (L737)
  OreFeature {
    block: BlockKind::Ore(OreKind::Redstone),
    per_chunk: 4,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: -49 },
    size: 8,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_016,
  },
  // Redstone, lower (L738)
  OreFeature {
    block: BlockKind::Ore(OreKind::Redstone),
    per_chunk: 8,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -96, hi: -32 },
    size: 8,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_017,
  },
  // Diamond, small (L739)
  OreFeature {
    block: BlockKind::Ore(OreKind::Diamond),
    per_chunk: 7,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -144, hi: 16 },
    size: 4,
    discard_exposed: 0.5,
    biome: None,
    salt: 10_018,
  },
  // Diamond, medium (L740)
  OreFeature {
    block: BlockKind::Ore(OreKind::Diamond),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: -4 },
    size: 8,
    discard_exposed: 0.5,
    biome: None,
    salt: 10_019,
  },
  // Diamond, large (L741)
  OreFeature {
    block: BlockKind::Ore(OreKind::Diamond),
    per_chunk: 1,
    one_in: 9,
    height: HeightDistribution::Triangular { lo: -144, hi: 16 },
    size: 12,
    discard_exposed: 0.7,
    biome: None,
    salt: 10_020,
  },
  // Diamond, buried (L742)
  OreFeature {
    block: BlockKind::Ore(OreKind::Diamond),
    per_chunk: 4,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -144, hi: 16 },
    size: 8,
    discard_exposed: 1.0,
    biome: None,
    salt: 10_021,
  },
  // Lapis (L743)
  OreFeature {
    block: BlockKind::Ore(OreKind::Lapis),
    per_chunk: 2,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -32, hi: 32 },
    size: 7,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_022,
  },
  // Lapis, buried (L744)
  OreFeature {
    block: BlockKind::Ore(OreKind::Lapis),
    per_chunk: 4,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: 64 },
    size: 7,
    discard_exposed: 1.0,
    biome: None,
    salt: 10_023,
  },
  // Copper, small (L745)
  OreFeature {
    block: BlockKind::Ore(OreKind::Copper),
    per_chunk: 16,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -16, hi: 112 },
    size: 10,
    discard_exposed: 0.0,
    biome: None,
    salt: 10_024,
  },
  // Emerald, in the mountain biomes; Windswept Hills is the only one in
  // v1 (L747)
  OreFeature {
    block: BlockKind::Ore(OreKind::Emerald),
    per_chunk: 100,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -16, hi: 480 },
    size: 3,
    discard_exposed: 0.0,
    biome: Some(Biome::WindsweptHills),
    salt: 10_025,
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of the overworld ore table (Spec 2.8.2).
///
/// A row places `per_chunk` blobs in a chunk that is picked one time in
/// `one_in`. Each blob starts at a random column of the chunk, at a
/// height drawn from `height`, and grows to `size` blocks of the host
/// rock. An exposed block is skipped with the chance `discard_exposed`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct OreFeature {
  /// The block written: `BlockKind::Ore` for an ore, which takes its
  /// deepslate variant where needed, or the block itself for a filler.
  block: BlockKind,
  /// Blobs attempted in a chunk that is picked.
  per_chunk: u32,
  /// A chunk is picked in one of this many chunks (1 picks every chunk).
  one_in: u32,
  /// The range of heights the blob starts at.
  height: HeightDistribution,
  /// Blocks in one blob (the blob size of the table).
  size: u32,
  /// Chance that a block touching air is skipped (air-exposure discard).
  discard_exposed: f64,
  /// The only biome where the row places, or any biome when `None`.
  biome: Option<Biome>,
  /// Rng salt of this row (architecture 4.9).
  salt: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OreFeature {
  /// The v1 overworld ore rows, in the order of Spec 2.8.2.
  ///
  /// Rows absent from v1 are not listed: Gold in Badlands (L736), Copper
  /// in Dripstone Caves (L746), Clay in Lush Caves (L749) are for biomes
  /// outside v1, and Infested Stone (L748) is DEFER (architecture R29).
  pub(crate) fn overworld() -> &'static [OreFeature] {
    &OVERWORLD_ORES
  }

  /// Writes one blob that starts at `start` and grows along a random walk.
  ///
  /// Every candidate block is tested by `try_place`. The walk draws its
  /// direction and offsets from `rng`, so a blob is fixed by its start.
  fn place_blob(
    &self,
    region: &mut ChunkRegion,
    rng: &mut Rng,
    start: BlockPos,
  ) {
    let theta = rng.next_f64() * TAU;
    let lean = (rng.next_f64() * 2.0 - 1.0) * BLOB_TILT;
    let direction = [theta.cos(), lean, theta.sin()];
    let size = f64::from(self.size);
    let length = size * BLOB_LENGTH_PER_SIZE;
    for i in 0..self.size {
      let t = f64::from(i) / size - 0.5;
      let mut step = [0_i32; 3];
      for (axis, d) in direction.iter().enumerate() {
        let jitter = (rng.next_f64() * 2.0 - 1.0) * BLOB_JITTER;
        step[axis] = (d * t * length + jitter).round() as i32;
      }
      let pos = start.add(step[0], step[1], step[2]);
      self.try_place(region, rng, pos);
    }
  }

  /// Replaces the block at `pos` when it is a base rock and passes the
  /// air-exposure discard.
  ///
  /// The discard chance is drawn for every candidate, so the stream
  /// advances the same way whatever the region holds.
  fn try_place(
    &self,
    region: &mut ChunkRegion,
    rng: &mut Rng,
    pos: BlockPos,
  ) {
    let discard = rng.chance(self.discard_exposed);
    if !region.contains(pos) {
      return;
    }
    let content = region.content();
    let state = region.block(pos);
    let Some(host) = OreHost::of(content.blocks.kind_of(state)) else {
      return;
    };
    if discard && touches_air(region, pos) {
      return;
    }
    let target = match self.block {
      BlockKind::Ore(kind) => host.ore_block(kind, pos.y),
      other => other,
    };
    region.set_block(pos, content.blocks.default_state(target));
  }
}

impl Feature for OreFeature {
  /// Picks the chunk, then places `per_chunk` blobs at random columns.
  fn place(&self, region: &mut ChunkRegion, seed: i64) {
    let center = region.center();
    let mut rng = Rng::for_chunk(seed, self.salt, center);
    if self.one_in > 1 && rng.below(self.one_in) != 0 {
      return;
    }
    for _ in 0..self.per_chunk {
      let x = center.min_block_x() + rng.range_i32(0, CHUNK_WIDTH - 1);
      let z = center.min_block_z() + rng.range_i32(0, CHUNK_WIDTH - 1);
      let y = self.height.sample(&mut rng);
      let start = BlockPos::new(x, y, z);
      if self.biome.is_some_and(|b| region.biome(start) != b) {
        continue;
      }
      self.place_blob(region, &mut rng, start);
    }
  }
}

/// Whether a face neighbour of `pos` inside the region is air.
///
/// A neighbour outside the region is not counted as air.
fn touches_air(region: &ChunkRegion, pos: BlockPos) -> bool {
  Direction::ALL.into_iter().any(|d| {
    let n = pos.offset(d);
    region.contains(n) && region.block(n) == BlockStateId::AIR
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::OreFeature;
  use crate::feature::Feature;
  use haiku_content::{BlockKind, Content, OreKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};

  /// A region of stone from Y -64 to 100 around the origin chunk.
  fn stone_region(seed: i64) -> ChunkRegion {
    let content = Content::get();
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    let mut world = World::new(seed, Rng::new(seed as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=100 {
              chunk.set_raw(lx, y, lz, stone, content);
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

  /// The number of blocks of `kind` in the region's 48 by 48 columns.
  fn count_blocks(region: &ChunkRegion, kind: BlockKind) -> u32 {
    let content = region.content();
    let mut count = 0;
    for y in -64..=100 {
      for z in -16..32 {
        for x in -16..32 {
          let pos = BlockPos::new(x, y, z);
          if content.blocks.kind_of(region.block(pos)) == kind {
            count += 1;
          }
        }
      }
    }
    count
  }

  #[test]
  fn every_row_is_well_formed() {
    for row in OreFeature::overworld() {
      assert!(row.one_in >= 1, "one_in must be at least 1");
      assert!(row.size >= 1, "a blob holds at least one block");
      assert!((0.0..=1.0).contains(&row.discard_exposed));
    }
  }

  #[test]
  fn iron_stays_in_stone_and_is_deterministic() {
    let iron = OreFeature::overworld()[12];
    let mut first = stone_region(3);
    let mut second = stone_region(3);
    iron.place(&mut first, 3);
    iron.place(&mut second, 3);
    let placed = count_blocks(&first, BlockKind::Ore(OreKind::Iron));
    assert!(placed > 0, "iron should appear in a stone region");
    let again = count_blocks(&second, BlockKind::Ore(OreKind::Iron));
    assert_eq!(placed, again);
  }

  #[test]
  fn emerald_needs_windswept_hills() {
    let emerald = OreFeature::overworld()[25];
    let mut region = stone_region(5);
    emerald.place(&mut region, 5);
    let placed = count_blocks(&region, BlockKind::Ore(OreKind::Emerald));
    assert_eq!(placed, 0, "the default biome is not a mountain biome");
  }
}
