//! The generated ground must roll like hills, not jump like spikes. These
//! checks measure the surface of whole chunks, so they fail when the noise
//! frequencies or amplitudes go wrong (R145).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content};
use haiku_core::ChunkPos;
use haiku_gen::Generator;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of the measured patch, in chunks.
const SIDE: i32 = 4;

/// The height step, in blocks, that counts as a steep jump.
const STEEP_STEP: i32 = 4;

/// The largest mean height change per block the surface may have, from the
/// measured 0.4 to 0.5 of the fixed noise, with headroom (R145).
const MAX_MEAN_STEP: f64 = 1.0;

/// The largest share of steps that may be steep, from the measured 0.3 to
/// 0.5 percent of the fixed noise, with headroom (R145).
const MAX_STEEP_SHARE: f64 = 0.02;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The top solid or fluid block height of every column of a patch.
fn surface_heights(seed: i64) -> Vec<i32> {
  let content = Content::get();
  let gen = Generator::new(seed, content);
  let air = content.blocks.default_state(BlockKind::Air);
  let width = (SIDE * 16) as usize;
  let mut heights = vec![0_i32; width * width];
  for cz in 0..SIDE {
    for cx in 0..SIDE {
      let chunk = gen.generate_terrain(ChunkPos::new(cx, cz));
      for lz in 0..16_i32 {
        for lx in 0..16_i32 {
          let mut top = -64;
          for y in (-64..=319).rev() {
            if chunk.block(lx as u8, y, lz as u8) != air {
              top = y;
              break;
            }
          }
          let x = (cx * 16 + lx) as usize;
          let z = (cz * 16 + lz) as usize;
          heights[z * width + x] = top;
        }
      }
    }
  }
  heights
}

/// The mean height change between neighbouring columns, and the share of
/// those changes that are steep.
fn roughness(heights: &[i32]) -> (f64, f64) {
  let width = (SIDE * 16) as usize;
  let mut total = 0_i64;
  let mut steep = 0_usize;
  let mut count = 0_usize;
  for z in 0..width {
    for x in 0..width - 1 {
      let step = (heights[z * width + x + 1] - heights[z * width + x]).abs();
      total += i64::from(step);
      if step >= STEEP_STEP {
        steep += 1;
      }
      count += 1;
    }
  }
  (total as f64 / count as f64, steep as f64 / count as f64)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn spec_2_3_terrain_rolls_like_hills_for_seed_2() {
  let (mean, steep) = roughness(&surface_heights(2));
  assert!(mean < MAX_MEAN_STEP, "mean step {mean:.2} blocks");
  assert!(steep < MAX_STEEP_SHARE, "steep share {steep:.3}");
}

#[test]
fn spec_2_3_terrain_rolls_like_hills_for_seed_3() {
  let (mean, steep) = roughness(&surface_heights(3));
  assert!(mean < MAX_MEAN_STEP, "mean step {mean:.2} blocks");
  assert!(steep < MAX_STEEP_SHARE, "steep share {steep:.3}");
}

/// The spawn stands on dry ground with air at its feet and above it, so the
/// player never starts inside the terrain (R146).
#[test]
fn spawn_stands_on_dry_ground_for_several_seeds() {
  let content = Content::get();
  let air = content.blocks.default_state(BlockKind::Air);
  for seed in [2_i64, 3, 4, 5, 6] {
    let gen = Generator::new(seed, content);
    let spawn = gen.find_spawn();
    let chunk = gen.generate_terrain(ChunkPos::new(
      spawn.x.div_euclid(16),
      spawn.z.div_euclid(16),
    ));
    let (lx, lz) =
      (spawn.x.rem_euclid(16) as u8, spawn.z.rem_euclid(16) as u8);
    assert_eq!(
      chunk.block(lx, spawn.y, lz),
      air,
      "seed {seed}: feet in ground"
    );
    assert_eq!(
      chunk.block(lx, spawn.y + 1, lz),
      air,
      "seed {seed}: head in ground"
    );
    let below = chunk.block(lx, spawn.y - 1, lz);
    assert_ne!(below, air, "seed {seed}: no ground under the spawn");
    assert_ne!(
      content.blocks.kind_of(below),
      BlockKind::Water,
      "seed {seed}: spawn over water"
    );
  }
}
