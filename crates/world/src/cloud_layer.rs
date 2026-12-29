//! CloudLayer: what the rules of the world and the picture share about the
//! clouds (docs/sky_design.md, 5; R587, R710).
//!
//! The world asks where it rains, and the renderer draws the clouds that
//! rain. Both count the cells of one map that repeats, which one wind moves
//! by the game time, and rain leans in both by the same slope. So these
//! figures stand here once, and rain never falls beside its picture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of a cell of the map of the clouds in blocks (APPROX, R587).
pub const CLOUD_CELL_BLOCKS: f64 = 4.0;

/// The cells along a side of the map, a power of two, after which the sky
/// repeats (APPROX, R587).
pub const CLOUD_MAP_CELLS: usize = 1_024;

/// The blocks that the wind moves the map east and south in one tick: 0.05
/// in all, one block a second (APPROX, R587).
pub const CLOUD_WIND: (f64, f64) = (0.048, 0.014);

/// The way of that wind, east and south, one long, which follows from it.
/// Falling rain leans this way (R710).
pub const CLOUD_WIND_WAY: (f64, f64) = (0.96, 0.28);

/// What sets the clouds of a world apart from everything else that its seed
/// decides (own value, R587).
pub const CLOUD_SALT: u64 = 0x434C_4F55_4453_3837;

/// The waves of the wide noise along a side of the map, 512 blocks each: the
/// first noise that is drawn for a world. The clouds lie in groups by it,
/// and the showers grow out of the groups (APPROX, R587, R710).
pub const CLOUD_WIDE_WAVES: usize = 8;

/// The most of the land that counts as under rain clouds, where 1 is all of
/// it (APPROX, R710; docs/sky_design.md, 3.1).
pub const MOST_COVER: f64 = 1.5;

/// How deep in a shower a place has to be for rain to fall there, as a share
/// of the map (APPROX, R710; docs/sky_design.md, 7.1).
pub const FALL_FROM: f64 = 0.02;

/// How deep in a shower the rain is at its hardest: the first value, and the
/// second times the share of the land under rain clouds, of which no more
/// than all counts (APPROX, R710; docs/sky_design.md, 7.1).
pub const FALL_FULL: (f64, f64) = (0.10, 0.35);

/// The height from which on nothing falls. Rain clouds are thicker than
/// that, and one is over the rain there (APPROX, R710; docs/sky_design.md,
/// 5.4).
pub const FALL_TOP: i32 = 216;

/// The blocks that rain is carried along the wind for each block it falls
/// (APPROX, R710; docs/sky_design.md, 7.1).
pub const LEAN: f64 = 0.28;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_rain_leans_along_the_wind() {
    let (east, south) = CLOUD_WIND;
    let speed = east.hypot(south);
    assert!((speed - 0.05).abs() < 1e-12, "a block a second");
    assert!((CLOUD_WIND_WAY.0 - east / speed).abs() < 1e-12);
    assert!((CLOUD_WIND_WAY.1 - south / speed).abs() < 1e-12);
  }

  #[test]
  fn r710_the_map_repeats_after_a_power_of_two() {
    assert!(CLOUD_MAP_CELLS.is_power_of_two());
    assert_eq!(CLOUD_MAP_CELLS as f64 * CLOUD_CELL_BLOCKS, 4_096.0);
  }
}
