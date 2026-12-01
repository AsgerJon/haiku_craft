//! OreFeature: one row of the ore table (Spec 2.8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, BlockStateId, OreKind, RockKind};
use haiku_core::{BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

use crate::feature::Feature;
use crate::height_distribution::HeightDistribution;
use crate::ore_host::OreHost;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The mountain biomes of the emerald and infested stone rows (L750).
///
/// The spec names Meadow, Cherry Grove, Grove, Snowy Slopes, Frozen
/// Peaks, Jagged Peaks, Stony Peaks, and the three Windswept biomes
/// (L639: Windswept Hills, Windswept Gravelly Hills, Windswept Forest).
const MOUNTAIN_BIOMES: &[Biome] = &[
  Biome::Meadow,
  Biome::CherryGrove,
  Biome::Grove,
  Biome::SnowySlopes,
  Biome::FrozenPeaks,
  Biome::JaggedPeaks,
  Biome::StonyPeaks,
  Biome::WindsweptHills,
  Biome::WindsweptGravellyHills,
  Biome::WindsweptForest,
];

/// The biomes of the extra gold row (L648, L736).
///
/// L648 names Badlands and Eroded Badlands. Wooded Badlands is "as
/// Badlands" (L649), which is read to take the extra gold too (APPROX).
const BADLANDS_BIOMES: &[Biome] = &[
  Biome::Badlands,
  Biome::ErodedBadlands,
  Biome::WoodedBadlands,
];

/// The ore table of the v1 overworld, in the order of Spec 2.8.2.
///
/// Each row cites its line of the spec table (L720 to L749). The salts
/// 10 000 to 10 027 belong to these rows alone (architecture 4.9). Copper
/// in Dripstone Caves (L746) and Clay in Lush Caves (L749) are not rows:
/// neither biome is in the `Biome` enum, so they are gaps (R370).
const OVERWORLD_ORES: [OreFeature; 28] = [
  // Dirt (L720)
  OreFeature {
    block: BlockKind::Dirt,
    per_chunk: 7,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 0, hi: 160 },
    size: 33,
    discard_exposed: 0.0,
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
    salt: 10_014,
  },
  // Gold, lower (L735). APPROX: L735 gives "0 or 1" with no odds, so the
  // row is one blob in two chunks, a uniform choice.
  OreFeature {
    block: BlockKind::Ore(OreKind::Gold),
    per_chunk: 1,
    one_in: 2,
    height: HeightDistribution::Uniform { lo: -64, hi: -48 },
    size: 9,
    discard_exposed: 0.5,
    biomes: &[],
    salt: 10_015,
  },
  // Gold, badlands extra (L736, L648): 50 per chunk from Y 32 to 256
  OreFeature {
    block: BlockKind::Ore(OreKind::Gold),
    per_chunk: 50,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: 32, hi: 256 },
    size: 9,
    discard_exposed: 0.0,
    biomes: BADLANDS_BIOMES,
    salt: 10_026,
  },
  // Redstone (L737)
  OreFeature {
    block: BlockKind::Ore(OreKind::Redstone),
    per_chunk: 4,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: -49 },
    size: 8,
    discard_exposed: 0.0,
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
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
    biomes: &[],
    salt: 10_024,
  },
  // Emerald, mountain biomes (L747, L750)
  OreFeature {
    block: BlockKind::Ore(OreKind::Emerald),
    per_chunk: 100,
    one_in: 1,
    height: HeightDistribution::Triangular { lo: -16, hi: 480 },
    size: 3,
    discard_exposed: 0.0,
    biomes: MOUNTAIN_BIOMES,
    salt: 10_025,
  },
  // Infested Stone, mountain biomes (L748, L750). Built at R370; R29 had
  // it as DEFER. The block marks the row, and the host picks the
  // infested variant (`OreHost::infested_block`).
  OreFeature {
    block: BlockKind::Rock(RockKind::InfestedStone),
    per_chunk: 14,
    one_in: 1,
    height: HeightDistribution::Uniform { lo: -64, hi: 63 },
    size: 9,
    discard_exposed: 0.0,
    biomes: MOUNTAIN_BIOMES,
    salt: 10_027,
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
  /// deepslate variant where needed; `BlockKind::Rock(InfestedStone)`
  /// for infested stone, which takes its deepslate variant the same way;
  /// or the block itself for a filler.
  block: BlockKind,
  /// Blobs attempted in a chunk that is picked.
  per_chunk: u32,
  /// A chunk is picked in one of this many chunks (1 picks every chunk).
  one_in: u32,
  /// The range of heights. A blob starts in it and grows only inside it
  /// (APPROX, R370: the table gives the height, not the blob extent).
  height: HeightDistribution,
  /// Blocks in one blob (the blob size of the table).
  size: u32,
  /// Chance that a block touching air is skipped (air-exposure discard).
  discard_exposed: f64,
  /// The biomes where the row places, or any biome when empty.
  biomes: &'static [Biome],
  /// Rng salt of this row (architecture 4.9).
  salt: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OreFeature {
  /// The v1 overworld ore rows, in the order of Spec 2.8.2.
  ///
  /// Two rows are not listed, and are gaps (R370): Copper in Dripstone
  /// Caves (L746) and Clay in Lush Caves (L749), since v1 has neither
  /// biome.
  pub(crate) fn overworld() -> &'static [OreFeature] {
    &OVERWORLD_ORES
  }

  /// Writes one blob that starts at `start` and grows one block at a time.
  ///
  /// Each new block is a face neighbour of a block already in the blob,
  /// so the blob is one connected cluster (APPROX, R370: the shape of
  /// the blob is ours). The blob attempts `size` blocks. It never grows
  /// out of the row's height range (APPROX, R370). `start` lies in the
  /// range, since `height` draws it there. Every candidate block is
  /// tested by `try_place`.
  fn place_blob(
    &self,
    region: &mut ChunkRegion,
    rng: &mut Rng,
    start: BlockPos,
  ) {
    let (lo, hi) = self.height.bounds();
    let size = self.size as usize;
    let mut cells = Vec::with_capacity(size);
    cells.push(start);
    self.try_place(region, rng, start);
    while cells.len() < size {
      let grown = cells[rng.below(cells.len() as u32) as usize];
      let step = Direction::ALL[rng.below(6) as usize];
      let next = grown.offset(step);
      if next.y < lo || next.y > hi || cells.contains(&next) {
        continue;
      }
      cells.push(next);
      self.try_place(region, rng, next);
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
      BlockKind::Rock(RockKind::InfestedStone) => {
        host.infested_block(pos.y)
      }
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
      if !self.biomes.is_empty()
        && !self.biomes.contains(&region.biome(start))
      {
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
  use super::{OreFeature, MOUNTAIN_BIOMES};
  use crate::feature::Feature;
  use crate::height_distribution::HeightDistribution;
  use haiku_content::{Biome, BlockKind, Content, OreKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, Direction, DimensionHeights, Rng};
  use haiku_world::{Chunk, ChunkRegion, World};
  use std::collections::HashSet;

  /// A region of stone from Y -64 to 100 around the origin chunk, whose
  /// centre chunk is Plains.
  fn stone_region(seed: i64) -> ChunkRegion {
    stone_region_in(seed, Biome::Plains)
  }

  /// A region of stone from Y -64 to 100, whose centre chunk is `biome`.
  fn stone_region_in(seed: i64, biome: Biome) -> ChunkRegion {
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
        if dx == 0 && dz == 0 {
          for cz in 0..4_u8 {
            for cx in 0..4_u8 {
              chunk.set_biome(cx, cz, biome);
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

  /// The positions of the region's 48 by 48 columns, Y -64 to 100, whose
  /// block is not stone.
  fn changed(region: &ChunkRegion) -> Vec<BlockPos> {
    let stone = region
      .content()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let mut found = Vec::new();
    for y in -64..=100 {
      for z in -16..32 {
        for x in -16..32 {
          let pos = BlockPos::new(x, y, z);
          if region.block(pos) != stone {
            found.push(pos);
          }
        }
      }
    }
    found
  }

  /// Each changed position with the kind of its block.
  fn kinds(region: &ChunkRegion) -> Vec<(BlockPos, BlockKind)> {
    changed(region)
      .into_iter()
      .map(|pos| (pos, region.content().blocks.kind_of(region.block(pos))))
      .collect()
  }

  /// Whether `cells` form one cluster under face steps.
  fn one_cluster(cells: &[BlockPos]) -> bool {
    let Some(first) = cells.first() else {
      return false;
    };
    let all: HashSet<BlockPos> = cells.iter().copied().collect();
    let mut seen = HashSet::new();
    seen.insert(*first);
    let mut open = vec![*first];
    while let Some(pos) = open.pop() {
      for d in Direction::ALL {
        let next = pos.offset(d);
        if all.contains(&next) && seen.insert(next) {
          open.push(next);
        }
      }
    }
    seen.len() == all.len()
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
  fn r370_emerald_needs_a_mountain_biome() {
    let emerald = OreFeature::overworld()[26];
    let mut region = stone_region(5);
    emerald.place(&mut region, 5);
    let placed = count_blocks(&region, BlockKind::Ore(OreKind::Emerald));
    assert_eq!(placed, 0, "the default biome is not a mountain biome");
  }

  #[test]
  fn r370_emerald_places_in_a_mountain_biome() {
    let emerald = OreFeature::overworld()[26];
    let mut region = stone_region_in(5, Biome::Meadow);
    emerald.place(&mut region, 5);
    let placed = count_blocks(&region, BlockKind::Ore(OreKind::Emerald));
    assert!(placed > 0, "no emerald in a Meadow centre chunk");
  }

  #[test]
  fn r370_badlands_gold_needs_badlands() {
    let gold = OreFeature::overworld()[16];
    let mut plains = stone_region(5);
    gold.place(&mut plains, 5);
    let found = count_blocks(&plains, BlockKind::Ore(OreKind::Gold));
    assert_eq!(found, 0, "the extra gold needs a badlands biome");
    let mut badlands = stone_region_in(5, Biome::Badlands);
    gold.place(&mut badlands, 5);
    let found = count_blocks(&badlands, BlockKind::Ore(OreKind::Gold));
    assert!(found > 0, "no extra gold in a Badlands centre chunk");
  }

  #[test]
  fn r370_infested_stone_places_infested_blocks() {
    let infested = OreFeature::overworld()[27];
    let mut region = stone_region_in(7, Biome::Meadow);
    infested.place(&mut region, 7);
    let stone = BlockKind::Rock(RockKind::InfestedStone);
    assert!(count_blocks(&region, stone) > 0, "no infested stone");
  }

  #[test]
  fn r370_the_table_has_28_rows() {
    // 26 rows of the first table, then the extra gold (L736) and the
    // infested stone (L748) rows.
    assert_eq!(OreFeature::overworld().len(), 28);
  }

  #[test]
  fn r370_the_extra_gold_row_is_the_spec_row() {
    let gold = OreFeature::overworld()[16];
    assert_eq!(gold.block, BlockKind::Ore(OreKind::Gold));
    assert_eq!(gold.per_chunk, 50);
    assert_eq!(gold.one_in, 1);
    let range = HeightDistribution::Uniform { lo: 32, hi: 256 };
    assert_eq!(gold.height, range);
    assert_eq!(gold.size, 9);
    let badlands = [
      Biome::Badlands,
      Biome::ErodedBadlands,
      Biome::WoodedBadlands,
    ];
    assert_eq!(gold.biomes, &badlands[..]);
  }

  #[test]
  fn r370_emerald_and_infested_use_the_mountain_list() {
    let emerald = OreFeature::overworld()[26];
    let infested = OreFeature::overworld()[27];
    assert_eq!(emerald.biomes, MOUNTAIN_BIOMES);
    assert_eq!(infested.biomes, MOUNTAIN_BIOMES);
    assert_eq!(MOUNTAIN_BIOMES.len(), 10, "L750 names ten biomes");
  }

  #[test]
  fn r370_each_vein_stays_in_its_height_range() {
    for row in OreFeature::overworld() {
      let (lo, hi) = row.height.bounds();
      let (floor, top) = (lo.max(-64), hi.min(100));
      if floor > top {
        continue;
      }
      let mut region = stone_region(9);
      let mut rng = Rng::new(9);
      let start = BlockPos::new(8, (floor + top) / 2, 8);
      row.place_blob(&mut region, &mut rng, start);
      let cells = changed(&region);
      assert!(!cells.is_empty(), "{:?} placed nothing", row.block);
      for pos in cells {
        assert!(
          (lo..=hi).contains(&pos.y),
          "{:?} at {pos:?} is outside {lo}..={hi}",
          row.block
        );
      }
    }
  }

  #[test]
  fn r370_a_vein_is_one_connected_cluster() {
    for seed in 1..=4_u64 {
      for index in [3_usize, 12] {
        let row = OreFeature::overworld()[index];
        let mut region = stone_region(5);
        let start = BlockPos::new(8, 20, 8);
        row.place_blob(&mut region, &mut Rng::new(seed), start);
        let cells = changed(&region);
        assert_eq!(cells.len(), row.size as usize, "row {index}");
        assert!(one_cluster(&cells), "row {index}, seed {seed}");
      }
    }
  }

  #[test]
  fn r370_the_same_seed_gives_the_same_veins() {
    let mut first = stone_region(21);
    let mut second = stone_region(21);
    for row in OreFeature::overworld() {
      row.place(&mut first, 21);
      row.place(&mut second, 21);
    }
    assert!(!changed(&first).is_empty(), "no vein was placed");
    assert_eq!(kinds(&first), kinds(&second));
  }

  #[test]
  fn r370_another_seed_gives_other_veins() {
    let mut first = stone_region(21);
    let mut second = stone_region(22);
    for row in OreFeature::overworld() {
      row.place(&mut first, 21);
      row.place(&mut second, 22);
    }
    assert_ne!(kinds(&first), kinds(&second));
  }
}
