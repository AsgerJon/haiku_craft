//! Spec checks for haiku_core: spec lines 53 to 92 of the cleanroom
//! game description (coordinates, world limits, chunks, and the
//! Overworld height range).
//!
//! Each test is named spec_<section>_<what>. Expected values are the
//! spec numbers. Actual values come only from the public API.
//!
//! Not covered, because no public item exposes the rule: line 57
//! entity limit (+/-20,000,000) and world border numbers (59,999,968
//! and 29,999,984); lines 74 and 76 default of 3 random ticks per
//! section (used here only as a spec constant); line 77 respawn radius
//! 10; line 85 coordinate scale 1; line 87 cloud opacity 80 percent;
//! line 91 cave sound search extent 8 and tick delay 6,000.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, DimensionType, SectionPos, Vec3,
  CHUNK_WIDTH, HORIZONTAL_LIMIT, SECTION_SIZE, SECTION_VOLUME,
  TICKS_PER_DAY, TICKS_PER_MINUTE,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Random ticks per section per game tick (spec line 76 default).
const SPEC_RANDOM_TICKS: u64 = 3;

/// Tolerance for float comparisons.
const EPS: f64 = 1e-9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Assert that `actual` is within `tol` of `expected`.
fn assert_close(actual: f64, expected: f64, tol: f64, line: u32) {
  let diff = (actual - expected).abs();
  assert!(
    diff <= tol,
    "spec line {}: expected {}, actual {} (tol {})",
    line,
    expected,
    actual,
    tol
  );
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

/// Spec 1.1.1 line 57: horizontal positions are limited to 30,000,000.
#[test]
fn spec_1_1_1_horizontal_limit_30m() {
  assert_eq!(HORIZONTAL_LIMIT, 30_000_000, "spec line 57");
}

/// Spec 1.1.1 line 57: the playable square is 60,000,000 blocks across.
#[test]
fn spec_1_1_1_playable_square_60m() {
  let across = 2 * i64::from(HORIZONTAL_LIMIT);
  assert_eq!(across, 60_000_000, "spec line 57");
}

/// Spec 1.1.1 line 58: the block at (x, y, z) fills the cube x to x+1.
#[test]
fn spec_1_1_1_block_cube_x_to_x_plus_1() {
  let low = BlockPos::containing(Vec3::new(2.0, 2.0, 2.0));
  assert_eq!(low, BlockPos::new(2, 2, 2), "spec line 58: lower face");
  let inside = BlockPos::containing(Vec3::new(2.999, 2.999, 2.999));
  assert_eq!(inside, BlockPos::new(2, 2, 2), "spec line 58: interior");
  let high = BlockPos::containing(Vec3::new(3.0, 2.0, 2.0));
  assert_eq!(high, BlockPos::new(3, 2, 2), "spec line 58: upper face");
  let below = BlockPos::containing(Vec3::new(-0.001, 0.0, 0.0));
  assert_eq!(below, BlockPos::new(-1, 0, 0), "spec line 58: below 0");
}

/// Spec 1.1.1 line 58: a block centre sits half a block past its corner.
#[test]
fn spec_1_1_1_block_center_half_offset() {
  let c = BlockPos::new(3, -4, 5).center();
  assert_close(c.x, 3.5, EPS, 58);
  assert_close(c.y, -3.5, EPS, 58);
  assert_close(c.z, 5.5, EPS, 58);
}

/// Spec 1.1.2 line 61: every height is a multiple of 16.
#[test]
fn spec_1_1_2_heights_multiple_of_16() {
  let all = [
    DimensionHeights::OVERWORLD,
    DimensionHeights::NETHER,
    DimensionHeights::END,
  ];
  for dim in all.iter() {
    assert_eq!(dim.min_y % 16, 0, "spec line 61: min_y {}", dim.min_y);
    assert_eq!(dim.height % 16, 0, "spec line 61: height {}", dim.height);
    assert_eq!(
      dim.logical_height % 16,
      0,
      "spec line 61: logical {}",
      dim.logical_height
    );
  }
}

/// Spec 1.1.2 line 65: the Overworld spans layers -64 to 319.
#[test]
fn spec_1_1_2_overworld_row() {
  let dim = DimensionHeights::OVERWORLD;
  assert_eq!(dim.min_y, -64, "spec line 65: lowest layer");
  assert_eq!(dim.height, 384, "spec line 65: total height");
  assert_eq!(dim.max_y(), 319, "spec line 65: highest layer");
  assert_eq!(dim.logical_height, 384, "spec line 65: logical height");
}

/// Spec 1.1.2 line 66: the Nether spans layers 0 to 255.
#[test]
fn spec_1_1_2_nether_row() {
  let dim = DimensionHeights::NETHER;
  assert_eq!(dim.min_y, 0, "spec line 66: lowest layer");
  assert_eq!(dim.height, 256, "spec line 66: total height");
  assert_eq!(dim.max_y(), 255, "spec line 66: highest layer");
  assert_eq!(dim.logical_height, 128, "spec line 66: logical height");
}

/// Spec 1.1.2 line 67: the End spans layers 0 to 255. R640 has 64 more on
/// top of them (docs/dragon_design.md, 4), so 0 to 319.
#[test]
fn spec_1_1_2_end_row() {
  let dim = DimensionHeights::END;
  assert_eq!(dim.min_y, 0, "spec line 67: lowest layer");
  assert_eq!(dim.height, 256 + 64, "spec line 67 and R640: height");
  assert_eq!(dim.max_y(), 255 + 64, "spec line 67 and R640: highest");
  assert_eq!(dim.logical_height, 256 + 64, "spec line 67 and R640");
}

/// Spec 1.1.2 line 69: Nether portal travel stops at layer 127.
#[test]
fn spec_1_1_2_nether_logical_top_127() {
  let dim = DimensionHeights::NETHER;
  let top_travel = dim.min_y + dim.logical_height - 1;
  assert_eq!(top_travel, 127, "spec line 69: top travel layer");
  assert!(dim.contains_y(128), "spec line 69: layer 128 buildable");
  assert!(dim.contains_y(255), "spec line 69: layer 255 buildable");
}

/// Spec 1.1.2 line 70: no blocks below the lowest or above the highest.
#[test]
fn spec_1_1_2_no_blocks_outside_range() {
  let all = [
    DimensionHeights::OVERWORLD,
    DimensionHeights::NETHER,
    DimensionHeights::END,
  ];
  for dim in all.iter() {
    let low = dim.min_y;
    let high = dim.max_y();
    assert!(dim.contains_y(low), "spec line 70: lowest layer {}", low);
    assert!(dim.contains_y(high), "spec line 70: highest {}", high);
    assert!(!dim.contains_y(low - 1), "spec line 70: below {}", low - 1);
    assert!(
      !dim.contains_y(high + 1),
      "spec line 70: above {}",
      high + 1
    );
  }
}

/// Spec 1.1.3 line 73: a chunk is 16 by 16 blocks.
#[test]
fn spec_1_1_3_chunk_is_16_by_16() {
  assert_eq!(CHUNK_WIDTH, 16, "spec line 73");
  let chunk = ChunkPos::new(1, -1);
  assert_eq!(chunk.min_block_x(), 16, "spec line 73: min x");
  assert_eq!(chunk.min_block_z(), -16, "spec line 73: min z");
  let corner = chunk.block(15, 70, 15);
  assert_eq!(corner, BlockPos::new(31, 70, -1), "spec line 73: corner");
  let last = BlockPos::new(15, 0, 15).chunk();
  assert_eq!(last, ChunkPos::new(0, 0), "spec line 73: chunk of 15");
  let next = BlockPos::new(16, 0, 0).chunk();
  assert_eq!(next, ChunkPos::new(1, 0), "spec line 73: chunk of 16");
  let neg = BlockPos::new(-1, 0, -16).chunk();
  assert_eq!(neg, ChunkPos::new(-1, -1), "spec line 73: negative");
}

/// Spec 1.1.3 line 74: a section is 16 by 16 by 16, 4,096 blocks.
#[test]
fn spec_1_1_3_section_is_16_cubed_4096() {
  assert_eq!(SECTION_SIZE, 16, "spec line 74");
  assert_eq!(SECTION_VOLUME, 4_096, "spec line 74");
  let cube = (SECTION_SIZE as usize).pow(3);
  assert_eq!(cube, SECTION_VOLUME, "spec line 74: 16 cubed");
  let mut seen = vec![false; SECTION_VOLUME];
  for y in 0..SECTION_SIZE {
    for z in 0..SECTION_SIZE {
      for x in 0..SECTION_SIZE {
        let index = BlockPos::new(x, y, z).local_index();
        assert!(index < SECTION_VOLUME, "spec line 74: index {}", index);
        assert!(!seen[index], "spec line 74: repeat {}", index);
        seen[index] = true;
      }
    }
  }
  assert!(seen.iter().all(|&s| s), "spec line 74: unused index");
  let origin = SectionPos { x: -1, y: -4, z: 2 }.min_block();
  assert_eq!(origin, BlockPos::new(-16, -64, 32), "spec line 74");
}

/// Spec 1.1.3 line 74: 24 sections per Overworld chunk, 16 otherwise. The
/// End has four more since R640.
#[test]
fn spec_1_1_3_sections_per_chunk() {
  let overworld = DimensionHeights::OVERWORLD.section_count();
  assert_eq!(overworld, 24, "spec line 74: Overworld");
  let nether = DimensionHeights::NETHER.section_count();
  assert_eq!(nether, 16, "spec line 74: Nether");
  let end = DimensionHeights::END.section_count();
  assert_eq!(end, 16 + 4, "spec line 74 and R640: End");
}

/// Spec 1.1.3 line 74: Overworld sections run from y -4 to 19.
#[test]
fn spec_1_1_3_section_y_range() {
  let overworld = DimensionHeights::OVERWORLD;
  assert_eq!(overworld.min_section(), -4, "spec line 74: lowest section");
  let bottom = BlockPos::new(0, -64, 0).section();
  assert_eq!(bottom.y, -4, "spec line 74: y -64");
  let edge = BlockPos::new(0, -49, 0).section();
  assert_eq!(edge.y, -4, "spec line 74: y -49");
  let next = BlockPos::new(0, -48, 0).section();
  assert_eq!(next.y, -3, "spec line 74: y -48");
  let top = BlockPos::new(0, 319, 0).section();
  assert_eq!(top.y, 19, "spec line 74: y 319");
  let nether = DimensionHeights::NETHER;
  assert_eq!(nether.min_section(), 0, "spec line 74: Nether lowest");
  let nether_top = BlockPos::new(0, 255, 0).section();
  assert_eq!(nether_top.y, 15, "spec line 74: Nether y 255");
}

/// Spec 1.1.3 line 76: about one random tick per block every 1,365 ticks.
#[test]
fn spec_1_1_3_random_tick_mean_interval_1365() {
  let per_tick = SPEC_RANDOM_TICKS as f64 / SECTION_VOLUME as f64;
  assert_close(1.0 / per_tick, 1_365.0, 0.5, 76);
}

/// Spec 1.1.3 line 76: roughly 17.6 random ticks per block per day.
#[test]
fn spec_1_1_3_random_tick_17_6_per_day() {
  let per_tick = SPEC_RANDOM_TICKS as f64 / SECTION_VOLUME as f64;
  let per_day = TICKS_PER_DAY as f64 * per_tick;
  assert_close(per_day, 17.6, 0.05, 76);
}

/// Spec 1.2.1 line 84: the Overworld height range is -64 to 319.
#[test]
fn spec_1_2_1_overworld_height_range() {
  let heights = DimensionType::OVERWORLD.heights;
  assert_eq!(heights.min_y, -64, "spec line 84: lowest layer");
  assert_eq!(heights.max_y(), 319, "spec line 84: highest layer");
}

/// Spec 1.2.1 line 84: Overworld sea level is layer 63.
#[test]
fn spec_1_2_1_overworld_sea_level_63() {
  let sea = DimensionType::OVERWORLD.sea_level;
  assert_eq!(sea, 63, "spec line 84: sea level");
}

/// Spec 1.2.1 line 86: Overworld ambient light baseline is 0.
#[test]
fn spec_1_2_1_overworld_ambient_light_0() {
  let light = DimensionType::OVERWORLD.ambient_light;
  assert_eq!(light, 0.0, "spec line 86: ambient light");
}

/// Spec 1.2.1 line 87 puts the Overworld cloud layer at height 192.33. The
/// owner's word of 27 December 2026 is newer and wins: 192 (R587).
#[test]
fn r587_the_overworld_cloud_height_is_192() {
  let cloud = DimensionType::OVERWORLD.cloud_height;
  assert_close(cloud, 192.0, EPS, 87);
}

/// Spec 1.2.1 line 91: 12,000 to 24,000 ticks is 10 to 20 minutes.
#[test]
fn spec_1_2_1_music_delay_10_to_20_minutes() {
  assert_eq!(TICKS_PER_MINUTE * 10, 12_000, "spec line 91: 10 minutes");
  assert_eq!(TICKS_PER_MINUTE * 20, 24_000, "spec line 91: 20 minutes");
}
