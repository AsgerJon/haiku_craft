//! The Nether's decoration: glowstone, ores, magma, fire, and the fungus
//! forests (Spec 2.13 (L910), R249).
//!
//! The spec names the features (lava and fire springs, glowstone, magma,
//! quartz ore, gold ore, ancient debris, soul fire, fungi, vines) but no
//! counts or shapes, so every number here is our own (APPROX, R249).
//! Quartz ore, soul fire, springs, and vines have no blocks or no fluid
//! placement yet and are not placed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, BlockKind, BlockStateId, RockKind, WoodType};
use haiku_core::{BlockPos, Direction, Rng, CHUNK_WIDTH};
use haiku_world::ChunkRegion;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of a chunk's Nether decoration stream (architecture 4.9, own
/// value R249).
const NETHER_FEATURE_SALT: u64 = 10_900;

/// Glowstone blob attempts per chunk (APPROX, R249).
const GLOWSTONE_ATTEMPTS: u32 = 10;

/// Cells a glowstone blob tries to grow (APPROX, R249).
const GLOWSTONE_TRIES: u32 = 150;

/// Nether gold ore veins per chunk and their size (APPROX, R249).
const GOLD_VEINS: (u32, u32) = (10, 10);

/// Ancient debris veins per chunk and their size (APPROX, R249).
const DEBRIS_VEINS: (u32, u32) = (1, 2);

/// Magma veins per chunk and their size, near the lava sea (APPROX,
/// R249).
const MAGMA_VEINS: (u32, u32) = (4, 12);

/// Fire attempts per Nether Wastes chunk (APPROX, R249).
const FIRE_ATTEMPTS: u32 = 3;

/// Huge fungus attempts per forest chunk (APPROX, R249).
const FUNGUS_ATTEMPTS: u32 = 5;

/// Ground cover attempts per forest chunk (APPROX, R249).
const COVER_ATTEMPTS: u32 = 48;

/// The shortest and tallest huge fungus stem (APPROX, R249).
const STEM_HEIGHT: (i32, i32) = (4, 11);

/// The chance a cap block of a huge fungus is a Shroomlight (APPROX,
/// R249).
const SHROOMLIGHT_CHANCE: f64 = 0.06;

/// The highest layer a feature starts on: below the bedrock roof.
const FEATURE_TOP: i32 = 120;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Places the Nether features into the centre chunk of `region`.
///
/// Every feature starts inside the centre chunk and grows at most a few
/// blocks out of it, so writes stay inside the region.
pub(crate) fn decorate_nether(region: &mut ChunkRegion, seed: i64) {
  let centre = region.center();
  let mut rng = Rng::for_chunk(seed, NETHER_FEATURE_SALT, centre);
  let (x0, z0) = (centre.min_block_x(), centre.min_block_z());
  for _ in 0..GLOWSTONE_ATTEMPTS {
    let start = random_cell(&mut rng, x0, z0, 4, FEATURE_TOP);
    if let Some(at) = ceiling_above(region, start) {
      glowstone(region, at, &mut rng);
    }
  }
  let netherrack = BlockKind::Rock(RockKind::Netherrack);
  let gold = BlockKind::NetherGoldOre;
  veins(
    region,
    &mut rng,
    (x0, z0),
    (gold, netherrack),
    GOLD_VEINS,
    (10, 117),
  );
  let debris = BlockKind::AncientDebris;
  veins(
    region,
    &mut rng,
    (x0, z0),
    (debris, netherrack),
    DEBRIS_VEINS,
    (8, 22),
  );
  let magma = BlockKind::MagmaBlock;
  veins(
    region,
    &mut rng,
    (x0, z0),
    (magma, netherrack),
    MAGMA_VEINS,
    (27, 36),
  );
  let middle = BlockPos::new(x0 + 8, 64, z0 + 8);
  match region.biome(middle) {
    Biome::NetherWastes => fires(region, &mut rng, x0, z0),
    Biome::CrimsonForest => forest(region, &mut rng, x0, z0, false),
    Biome::WarpedForest => forest(region, &mut rng, x0, z0, true),
    _ => {}
  }
}

/// A uniform cell of the chunk at (`x0`, `z0`) between layers `low` and
/// `high`.
fn random_cell(
  rng: &mut Rng,
  x0: i32,
  z0: i32,
  low: i32,
  high: i32,
) -> BlockPos {
  BlockPos::new(
    x0 + rng.range_i32(0, CHUNK_WIDTH - 1),
    rng.range_i32(low, high),
    z0 + rng.range_i32(0, CHUNK_WIDTH - 1),
  )
}

/// The first air cell at or above `start` whose cell above is
/// Netherrack: the underside of a cave roof, or None below the top.
fn ceiling_above(region: &ChunkRegion, start: BlockPos) -> Option<BlockPos> {
  let rack = BlockKind::Rock(RockKind::Netherrack);
  (start.y..FEATURE_TOP)
    .map(|y| BlockPos::new(start.x, y, start.z))
    .find(|&p| {
      region.block(p) == BlockStateId::AIR
        && kind(region, p.offset(Direction::Up)) == rack
    })
}

/// The kind of the block at `pos`.
fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
  region.content().blocks.kind_of(region.block(pos))
}

/// Writes the default state of `k` at `pos`.
fn put(region: &mut ChunkRegion, pos: BlockPos, k: BlockKind) {
  let s = region.content().blocks.default_state(k);
  region.set_block(pos, s);
}

/// A glowstone blob hanging from the cave roof: it starts in an air cell
/// under Netherrack and grows into air cells that touch exactly one
/// glowstone block, so it hangs in branches (APPROX, R249).
fn glowstone(region: &mut ChunkRegion, at: BlockPos, rng: &mut Rng) {
  if region.block(at) != BlockStateId::AIR {
    return;
  }
  if kind(region, at.offset(Direction::Up))
    != BlockKind::Rock(RockKind::Netherrack)
  {
    return;
  }
  put(region, at, BlockKind::Glowstone);
  for _ in 0..GLOWSTONE_TRIES {
    let p = BlockPos::new(
      at.x + rng.range_i32(-3, 3),
      at.y - rng.range_i32(0, 6),
      at.z + rng.range_i32(-3, 3),
    );
    if !region.contains(p) || region.block(p) != BlockStateId::AIR {
      continue;
    }
    let touching = Direction::ALL
      .into_iter()
      .filter(|&d| {
        let n = p.offset(d);
        region.contains(n) && kind(region, n) == BlockKind::Glowstone
      })
      .count();
    if touching == 1 {
      put(region, p, BlockKind::Glowstone);
    }
  }
}

/// `count` veins of `size` cells of `ore`, each a random walk from a cell
/// between layers `span`, replacing only `host` (APPROX, R249).
fn veins(
  region: &mut ChunkRegion,
  rng: &mut Rng,
  (x0, z0): (i32, i32),
  (ore, host): (BlockKind, BlockKind),
  (count, size): (u32, u32),
  (low, high): (i32, i32),
) {
  for _ in 0..count {
    let mut p = random_cell(rng, x0, z0, low, high);
    for _ in 0..size {
      if region.contains(p) && kind(region, p) == host {
        put(region, p, ore);
      }
      let d = Direction::ALL[rng.below(6) as usize];
      p = p.offset(d);
    }
  }
}

/// The highest floor of column (`x`, `z`) below the roof whose block is
/// `ground` and whose cell above is air, or None.
fn floor(
  region: &ChunkRegion,
  x: i32,
  z: i32,
  ground: &[BlockKind],
) -> Option<BlockPos> {
  for y in (1..FEATURE_TOP).rev() {
    let p = BlockPos::new(x, y, z);
    let above = p.offset(Direction::Up);
    if region.block(above) == BlockStateId::AIR
      && ground.contains(&kind(region, p))
    {
      return Some(p);
    }
  }
  None
}

/// Fire on Netherrack floors of the Nether Wastes, which never burns out
/// there (infiniburn, L101). APPROX, R249.
fn fires(region: &mut ChunkRegion, rng: &mut Rng, x0: i32, z0: i32) {
  let ground = [BlockKind::Rock(RockKind::Netherrack)];
  for _ in 0..FIRE_ATTEMPTS {
    let x = x0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    let z = z0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    if let Some(p) = floor(region, x, z, &ground) {
      if rng.chance(0.5) {
        put(region, p.offset(Direction::Up), BlockKind::Fire);
      }
    }
  }
}

/// A crimson or warped forest: huge fungi, then roots, fungi, and
/// sprouts on the nylium (APPROX, R249).
fn forest(
  region: &mut ChunkRegion,
  rng: &mut Rng,
  x0: i32,
  z0: i32,
  warped: bool,
) {
  let nylium = if warped {
    BlockKind::WarpedNylium
  } else {
    BlockKind::CrimsonNylium
  };
  for _ in 0..FUNGUS_ATTEMPTS {
    // The cap reaches 3 blocks out, so stems keep 3 blocks from the edge.
    let x = x0 + rng.range_i32(3, CHUNK_WIDTH - 4);
    let z = z0 + rng.range_i32(3, CHUNK_WIDTH - 4);
    if let Some(p) = floor(region, x, z, &[nylium]) {
      huge_fungus(region, rng, p.offset(Direction::Up), warped);
    }
  }
  let cover: &[(BlockKind, u32)] = if warped {
    &[
      (BlockKind::WarpedRoots, 6),
      (BlockKind::NetherSprouts, 3),
      (BlockKind::WarpedFungus, 1),
    ]
  } else {
    &[
      (BlockKind::CrimsonRoots, 6),
      (BlockKind::CrimsonFungus, 2),
      (BlockKind::WarpedFungus, 1),
    ]
  };
  let total: u32 = cover.iter().map(|&(_, w)| w).sum();
  for _ in 0..COVER_ATTEMPTS {
    let x = x0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    let z = z0 + rng.range_i32(0, CHUNK_WIDTH - 1);
    let Some(p) = floor(region, x, z, &[nylium]) else {
      continue;
    };
    let mut roll = rng.below(total);
    for &(k, w) in cover {
      if roll < w {
        put(region, p.offset(Direction::Up), k);
        break;
      }
      roll -= w;
    }
  }
}

/// A huge fungus from `base`: a stem, a wart cap three layers deep around
/// its top, and Shroomlights in the cap (APPROX, R249). It grows only
/// where its stem finds air.
fn huge_fungus(
  region: &mut ChunkRegion,
  rng: &mut Rng,
  base: BlockPos,
  warped: bool,
) {
  let height = rng.range_i32(STEM_HEIGHT.0, STEM_HEIGHT.1);
  let clear = (0..height + 1).all(|dy| {
    let p = BlockPos::new(base.x, base.y + dy, base.z);
    region.contains(p) && region.block(p) == BlockStateId::AIR
  });
  if !clear {
    return;
  }
  let (wood, wart) = if warped {
    (WoodType::Warped, BlockKind::WarpedWartBlock)
  } else {
    (WoodType::Crimson, BlockKind::NetherWartBlock)
  };
  let top = base.y + height;
  for layer in 0..3 {
    let y = top - layer;
    let radius: i32 = if layer == 0 { 1 } else { 2 };
    for dx in -radius..=radius {
      for dz in -radius..=radius {
        let corner = dx.abs() == radius && dz.abs() == radius;
        if corner && layer > 0 && rng.chance(0.5) {
          continue;
        }
        let p = BlockPos::new(base.x + dx, y, base.z + dz);
        if !region.contains(p) || region.block(p) != BlockStateId::AIR {
          continue;
        }
        let k = if rng.chance(SHROOMLIGHT_CHANCE) {
          BlockKind::Shroomlight
        } else {
          wart
        };
        put(region, p, k);
      }
    }
  }
  for dy in 0..height {
    let p = BlockPos::new(base.x, base.y + dy, base.z);
    put(region, p, BlockKind::Log(wood));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nether_terrain::NetherTerrain;
  use haiku_content::Content;
  use haiku_core::{ChunkPos, DimensionType, Rng};
  use haiku_world::World;

  /// The region of nine generated Nether chunks around `centre`.
  fn region(centre: ChunkPos) -> ChunkRegion {
    let c = Content::get();
    let terrain = NetherTerrain::new(99);
    let mut world = World::new_in(DimensionType::NETHER, 99, Rng::new(1), c);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        world.insert_chunk(terrain.generate(pos, c));
      }
    }
    world.take_region(centre).expect("nine chunks")
  }

  #[test]
  fn r249_decoration_places_glowstone_somewhere_in_a_few_chunks() {
    let mut glow = 0;
    for i in 0..4 {
      let centre = ChunkPos::new(i * 3, 0);
      let mut r = region(centre);
      decorate_nether(&mut r, 99);
      for lx in 0..16 {
        for lz in 0..16 {
          for y in 1..127 {
            let p = BlockPos::new(
              centre.min_block_x() + lx,
              y,
              centre.min_block_z() + lz,
            );
            if kind(&r, p) == BlockKind::Glowstone {
              glow += 1;
            }
          }
        }
      }
    }
    assert!(glow > 0, "no glowstone in four chunks");
  }

  #[test]
  fn r249_a_huge_fungus_stands_on_its_base_with_a_cap() {
    let mut r = region(ChunkPos::new(0, 0));
    let base = BlockPos::new(8, 140, 8);
    let mut rng = Rng::new(5);
    huge_fungus(&mut r, &mut rng, base, false);
    assert_eq!(kind(&r, base), BlockKind::Log(WoodType::Crimson));
    let caps = (140..160)
      .filter(|&y| {
        let k = kind(&r, BlockPos::new(9, y, 8));
        k == BlockKind::NetherWartBlock || k == BlockKind::Shroomlight
      })
      .count();
    assert!(caps > 0, "no cap beside the stem");
  }
}
