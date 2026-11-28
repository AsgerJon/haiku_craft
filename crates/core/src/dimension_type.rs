//! DimensionType: Overworld environment (Spec 1.2.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::DimensionHeights;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rules and sky of a dimension (Spec 1.2.1, light 1.7.2).
///
/// Derives `Clone, Debug, PartialEq` without `Copy`: it is larger than
/// 32 bytes (architecture section 3.0).
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionType {
  /// The height limits (Spec 1.1.2).
  pub heights: DimensionHeights,
  /// The layer of the sea surface.
  pub sea_level: i32,
  /// Whether the sky lights the dimension.
  pub has_skylight: bool,
  /// Whether a bedrock ceiling closes the dimension.
  pub has_ceiling: bool,
  /// Whether rain, snow, and thunder happen.
  pub has_weather: bool,
  /// Free illumination in darkness, 0 for none.
  pub ambient_light: f32,
  /// The height of the cloud layer.
  pub cloud_height: f64,
  /// The highest block light at which monsters may spawn.
  pub monster_block_light_limit: u8,
  /// The top of the uniform 0 to N draw that local brightness must
  /// not exceed for a monster to spawn.
  pub monster_light_max: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DimensionType {
  /// The Overworld.
  ///
  /// Spec 1.2.1 [L84-L87]: layers -64 to 319, sea level 63, sky,
  /// skylight, weather, no ceiling, ambient light 0, clouds at 192.33.
  /// Spec 1.7.2 [L299-L300]: monsters need block light 0, and local
  /// brightness at most a uniform draw from 0 to 7.
  pub const OVERWORLD: DimensionType = DimensionType {
    heights: DimensionHeights::OVERWORLD,
    sea_level: 63,
    has_skylight: true,
    has_ceiling: false,
    has_weather: true,
    ambient_light: 0.0,
    cloud_height: 192.33,
    monster_block_light_limit: 0,
    monster_light_max: 7,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_2_1_overworld_height_range_minus_64_to_319() {
    let h = DimensionType::OVERWORLD.heights;
    assert_eq!(h, DimensionHeights::OVERWORLD);
    assert_eq!(h.min_y, -64);
    assert_eq!(h.max_y(), 319);
  }

  #[test]
  fn spec_1_2_1_overworld_sea_level_is_63() {
    assert_eq!(DimensionType::OVERWORLD.sea_level, 63);
  }

  #[test]
  fn spec_1_2_1_overworld_has_sky_and_weather_and_no_ceiling() {
    let d = DimensionType::OVERWORLD;
    assert!(d.has_skylight);
    assert!(d.has_weather);
    assert!(!d.has_ceiling);
  }

  #[test]
  fn spec_1_2_1_overworld_ambient_light_is_0() {
    assert_eq!(DimensionType::OVERWORLD.ambient_light, 0.0);
  }

  #[test]
  fn spec_1_2_1_overworld_cloud_layer_at_192_33() {
    assert_eq!(DimensionType::OVERWORLD.cloud_height, 192.33);
  }

  #[test]
  fn spec_1_7_2_overworld_monsters_need_block_light_0() {
    assert_eq!(DimensionType::OVERWORLD.monster_block_light_limit, 0);
  }

  #[test]
  fn spec_1_7_2_overworld_spawn_light_draw_is_0_to_7() {
    assert_eq!(DimensionType::OVERWORLD.monster_light_max, 7);
  }

  #[test]
  fn derive_class_is_not_copy_since_it_exceeds_32_bytes() {
    assert!(std::mem::size_of::<DimensionType>() > 32);
  }
}
