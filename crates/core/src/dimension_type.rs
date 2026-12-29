//! DimensionType: the rules of the Overworld, the Nether, and the End
//! (Spec 1.2.1 to 1.2.3), and of the dream (R616).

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
  /// The height of the cloud layer. The spec gives 192.33 for the
  /// Overworld (L87), and the owner's newer word is 192 (R587).
  pub cloud_height: f64,
  /// The highest block light at which monsters may spawn.
  pub monster_block_light_limit: u8,
  /// The top of the uniform 0 to N draw that local brightness must
  /// not exceed for a monster to spawn, or the fixed threshold when
  /// `monster_light_fixed` is set. The Overworld's and the End's top is
  /// 0 by the R362 ruling (APPROX; the spec gives 7 in the Overworld and
  /// a fixed 15 in the End, Spec 1.7.2 (L300)).
  pub monster_light_max: u8,
  /// Whether `monster_light_max` is a fixed threshold instead of the top
  /// of a draw (the Nether's fixed 7, Spec 1.2.2 (L102)).
  pub monster_light_fixed: bool,
  /// Horizontal blocks of the Overworld that one block here stands for:
  /// 1 in the Overworld, 8 in the Nether (Spec 1.2.2 (L96), 1.3.5).
  pub coordinate_scale: f64,
  /// Whether water evaporates when placed and lava flows fast (the
  /// Nether, Spec 1.2.2 (L100)).
  pub ultrawarm: bool,
  /// Whether the day clock leaves the light and the sky alone (Spec
  /// 1.2.2 (L94): time is fixed in the Nether).
  pub fixed_time: bool,
  /// Whether the sky is the End's fixed starry void: black sky, purple
  /// fog, no sun, moon, clouds, or day cycle (Spec 1.8.3 [L324], 13.1.5
  /// [L6030], R394).
  pub end_sky: bool,
  /// The share of its gravity with which a thing falls here: 1 where the
  /// spec's figures hold, less in the End (R626). `pull` applies it.
  pub gravity_share: f64,
  /// Whether a fall hurts here, the player and creatures alike (R626).
  pub falls_hurt: bool,
  /// Whether it is the dream: nothing hurts there, the clock stands still,
  /// and it has a sky of its own (R616).
  pub dream: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DimensionType {
  /// The Overworld.
  ///
  /// Spec 1.2.1 [L84-L87]: layers -64 to 319, sea level 63, sky,
  /// skylight, weather, no ceiling, ambient light 0. The clouds are at
  /// 192, by the owner's word, and not at 192.33 as there (R587).
  /// Spec 1.7.2 [L299-L300]: monsters need block light 0, and local
  /// brightness at most a uniform draw from 0 to 7. R362 (user ruling
  /// R360 item 3): the draw top is 0 (APPROX, the ruling), so a monster
  /// spawns only where its light level is 0.
  pub const OVERWORLD: DimensionType = DimensionType {
    heights: DimensionHeights::OVERWORLD,
    sea_level: 63,
    has_skylight: true,
    has_ceiling: false,
    has_weather: true,
    ambient_light: 0.0,
    cloud_height: 192.0,
    monster_block_light_limit: 0,
    monster_light_max: 0,
    monster_light_fixed: false,
    coordinate_scale: 1.0,
    ultrawarm: false,
    fixed_time: false,
    end_sky: false,
    gravity_share: 1.0,
    falls_hurt: true,
    dream: false,
  };

  /// The Nether.
  ///
  /// Spec 1.2.2 [L93-L102]: layers 0 to 255 with logical height 128, a
  /// ceiling, no skylight, no weather, fixed time, coordinate scale 8,
  /// lava sea at layer 32, ambient light 0.1, water evaporates, and
  /// monsters spawn at light 7 or lower with block light ignored (a limit
  /// of 15). It has no clouds; `cloud_height` is 0 and never read.
  pub const NETHER: DimensionType = DimensionType {
    heights: DimensionHeights::NETHER,
    sea_level: 32,
    has_skylight: false,
    has_ceiling: true,
    has_weather: false,
    ambient_light: 0.1,
    cloud_height: 0.0,
    monster_block_light_limit: 15,
    monster_light_max: 7,
    monster_light_fixed: true,
    coordinate_scale: 8.0,
    ultrawarm: true,
    fixed_time: true,
    end_sky: false,
    gravity_share: 1.0,
    falls_hurt: true,
    dream: false,
  };

  /// The End.
  ///
  /// Spec 1.2.3 [L104-L111] and the table of 1.1.2 [L67]: layers from 0 on,
  /// of which the spec has 256 and R640 has 320 (APPROX), no ceiling,
  /// skylight without weather, fixed time, coordinate scale
  /// 1, ambient light 0.25, sea level 0, and monsters with block light
  /// limit 0. The monster top is 0 by the R362 ruling, extended to the
  /// End by the R390 track note (APPROX; the spec gives a fixed 15 here,
  /// Spec 1.7.2 (L300) and 8.2.3 (L3337)). Endermen are exempt from
  /// that rule in the End; the exemption is not part of this type.
  pub const END: DimensionType = DimensionType {
    // Layers 0 to 319 (APPROX, R640; 0 to 255 by Spec 1.1.2 [L67]).
    heights: DimensionHeights::END,
    // Sea level 0 (Spec 1.2.3 [L109]).
    sea_level: 0,
    // Skylight, but no weather (Spec 1.2.3 [L105]).
    has_skylight: true,
    // No ceiling (Spec 1.2.3 [L105]).
    has_ceiling: false,
    // No weather, though it has skylight (Spec 1.2.3 [L105], 1.5.1
    // [L226]).
    has_weather: false,
    // Ambient light 0.25 (Spec 1.2.3 [L106], 13.1.3 [L6010]).
    ambient_light: 0.25,
    // APPROX: the spec gives no cloud layer for the End (1.8.3 [L324]).
    // The Nether uses 0 the same way; the code never reads it.
    cloud_height: 0.0,
    // Block light limit 0 (Spec 1.2.3 [L111], 1.7.2 [L299]).
    monster_block_light_limit: 0,
    // APPROX: the R362 ruling, 0 in place of the spec's fixed 15
    // (Spec 1.7.2 [L300]). Endermen are exempt in the End (R390).
    monster_light_max: 0,
    // The draw top is 0, not a fixed threshold (R362, APPROX).
    monster_light_fixed: false,
    // Coordinate scale 1 (Spec 1.2.3 [L107]).
    coordinate_scale: 1.0,
    // APPROX: the spec gives fast lava and evaporating water for the
    // Nether only (1.2.2 [L100]), so the End is taken as not ultrawarm.
    ultrawarm: false,
    // Fixed time, no day-night cycle (Spec 1.2.3 [L105], 1.4.5 [L220]).
    fixed_time: true,
    // The End's sky is a fixed starry void (Spec 1.8.3 [L324], 13.1.5
    // [L6030]), so the renderer draws it without the clock (R394).
    end_sky: true,
    // APPROX: the owner's "slightly reduced gravity" (R626). This is the
    // one figure to tune, and nothing else holds it. A jump rises 1.495
    // blocks by it, against 1.252 at a share of 1. Fences, walls and the
    // rails of the End ship are 1.5 high: under a share of 0.797 a jump
    // clears them all, and `FLOOR_REACH` of the voyage has to grow too.
    gravity_share: 0.8,
    // The owner: "no fall damage in the end dimension" (R626).
    falls_hurt: false,
    dream: false,
  };

  /// The Aether, the dream over the clouds (docs/aether_design.md, 6.1).
  ///
  /// It is no place of the spec, so every figure is our own (APPROX, R616):
  /// layers 0 to 255, skylight without weather, the clouds of the Overworld
  /// (R587), and a clock that stands still. No monster appears by itself
  /// there, whatever the three figures say. It pulls like the Overworld,
  /// and a fall hurts nobody.
  pub const AETHER: DimensionType = DimensionType {
    heights: DimensionHeights::AETHER,
    sea_level: 0,
    has_skylight: true,
    has_ceiling: false,
    has_weather: false,
    ambient_light: 0.0,
    cloud_height: 192.0,
    monster_block_light_limit: 0,
    monster_light_max: 0,
    monster_light_fixed: false,
    coordinate_scale: 1.0,
    ultrawarm: false,
    fixed_time: true,
    end_sky: false,
    gravity_share: 1.0,
    falls_hurt: false,
    dream: true,
  };

  /// What this dimension leaves of `gravity`, the pull per tick of a thing
  /// by its own rules, in blocks per tick squared (R626).
  ///
  /// Whatever moves a body asks for it with the world that the body is in.
  /// The body keeps its own figure, so a change of dimension and a save
  /// need no care. With a share of 1 it is `gravity` to the bit.
  pub fn pull(&self, gravity: f64) -> f64 {
    gravity * self.gravity_share
  }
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
  fn r587_the_overworld_cloud_layer_is_at_192() {
    assert_eq!(DimensionType::OVERWORLD.cloud_height, 192.0);
  }

  #[test]
  fn spec_1_7_2_overworld_monsters_need_block_light_0() {
    assert_eq!(DimensionType::OVERWORLD.monster_block_light_limit, 0);
  }

  #[test]
  fn r362_overworld_monster_draw_top_is_0_by_ruling_not_spec_7() {
    // The spec's draw is 0 to 7 (L300). The user ruled on R360 item 3
    // that hostile mobs spawn only at light 0, so the top is 0 (R362).
    let d = DimensionType::OVERWORLD;
    assert_eq!(d.monster_light_max, 0);
    assert!(!d.monster_light_fixed);
  }

  #[test]
  fn spec_1_2_2_nether_is_0_to_255_with_a_ceiling_and_scale_8() {
    let d = DimensionType::NETHER;
    assert_eq!(d.heights, DimensionHeights::NETHER);
    assert_eq!(d.sea_level, 32);
    assert!(d.has_ceiling && !d.has_skylight && !d.has_weather);
    assert_eq!(d.coordinate_scale, 8.0);
    assert_eq!(d.ambient_light, 0.1);
    assert!(d.ultrawarm && d.fixed_time);
  }

  #[test]
  fn spec_1_2_2_nether_monsters_ignore_block_light_and_need_7() {
    let d = DimensionType::NETHER;
    assert_eq!(d.monster_block_light_limit, 15);
    assert_eq!(d.monster_light_max, 7);
    assert!(d.monster_light_fixed);
  }

  #[test]
  fn derive_class_is_not_copy_since_it_exceeds_32_bytes() {
    assert!(std::mem::size_of::<DimensionType>() > 32);
  }

  #[test]
  fn r640_end_height_is_320_from_layer_0_to_319() {
    // Spec 1.1.2 [L67] and the ruling R390 have 256 layers. The stage of
    // the dragon needs 64 more on top (R640).
    let h = DimensionType::END.heights;
    assert_eq!(h, DimensionHeights::END);
    assert_eq!(h.height, 320);
    assert_eq!(h.min_y, 0);
    assert_eq!(h.max_y(), 319);
    assert_eq!(h.logical_height, 320);
  }

  #[test]
  fn r390_end_sky_and_light_match_spec_1_2_3() {
    let d = DimensionType::END;
    assert!(d.has_skylight);
    assert!(!d.has_ceiling);
    assert!(!d.has_weather);
    assert!(d.fixed_time);
    assert!(!d.ultrawarm);
    assert_eq!(d.ambient_light, 0.25);
    assert_eq!(d.coordinate_scale, 1.0);
    assert_eq!(d.sea_level, 0);
  }

  #[test]
  fn r390_end_monsters_need_block_light_0_and_draw_top_0_by_ruling() {
    // The spec gives a fixed 15 in the End (L300); the R362 ruling sets
    // the top to 0 (APPROX), and endermen are exempt in the End (R390).
    let d = DimensionType::END;
    assert_eq!(d.monster_block_light_limit, 0);
    assert_eq!(d.monster_light_max, 0);
    assert!(!d.monster_light_fixed);
  }

  #[test]
  fn r390_overworld_and_nether_values_are_unchanged() {
    // The literal values both types held before the End was added, but
    // for the clouds, which R587 moved from 192.33 to 192.
    let overworld = DimensionType {
      heights: DimensionHeights::OVERWORLD,
      sea_level: 63,
      has_skylight: true,
      has_ceiling: false,
      has_weather: true,
      ambient_light: 0.0,
      cloud_height: 192.0,
      monster_block_light_limit: 0,
      monster_light_max: 0,
      monster_light_fixed: false,
      coordinate_scale: 1.0,
      ultrawarm: false,
      fixed_time: false,
      end_sky: false,
      gravity_share: 1.0,
      falls_hurt: true,
      dream: false,
    };
    let nether = DimensionType {
      heights: DimensionHeights::NETHER,
      sea_level: 32,
      has_skylight: false,
      has_ceiling: true,
      has_weather: false,
      ambient_light: 0.1,
      cloud_height: 0.0,
      monster_block_light_limit: 15,
      monster_light_max: 7,
      monster_light_fixed: true,
      coordinate_scale: 8.0,
      ultrawarm: true,
      fixed_time: true,
      end_sky: false,
      gravity_share: 1.0,
      falls_hurt: true,
      dream: false,
    };
    assert_eq!(DimensionType::OVERWORLD, overworld);
    assert_eq!(DimensionType::NETHER, nether);
  }

  #[test]
  fn r390_end_is_neither_the_overworld_nor_the_nether() {
    assert_ne!(DimensionType::END, DimensionType::OVERWORLD);
    assert_ne!(DimensionType::END, DimensionType::NETHER);
  }

  #[test]
  fn r394_only_the_end_has_the_end_sky() {
    // The End's sky is the fixed starry void (Spec 1.8.3 [L324]); the
    // Overworld has the day sky and the Nether has no sky at all.
    let end = DimensionType::END;
    let overworld = DimensionType::OVERWORLD;
    let nether = DimensionType::NETHER;
    assert!(end.end_sky);
    assert!(!overworld.end_sky);
    assert!(!nether.end_sky);
  }

  #[test]
  fn r394_the_end_sky_has_fixed_time_and_no_weather() {
    // No day cycle (Spec 1.2.3 [L105], 1.4.5 [L220]) and no weather in
    // the End, so the sky never reads a clock or rain (R394).
    let d = DimensionType::END;
    assert!(d.end_sky && d.fixed_time && !d.has_weather);
  }

  #[test]
  fn r626_the_end_alone_pulls_less_and_hurts_nobody_who_falls() {
    let end = DimensionType::END;
    assert_eq!((end.gravity_share, end.falls_hurt), (0.8, false));
    assert!((end.pull(0.08) - 0.064).abs() < 1e-15);
    // Elsewhere every figure of the spec is what it was, to the bit.
    for d in [DimensionType::OVERWORLD, DimensionType::NETHER] {
      assert!(d.falls_hurt);
      for gravity in [0.0, 0.01, 0.03, 0.04, 0.05, 0.07, 0.08] {
        let pull: f64 = d.pull(gravity);
        assert_eq!(pull.to_bits(), f64::to_bits(gravity));
      }
    }
  }

  #[test]
  fn r616_only_the_aether_is_the_dream_and_it_is_calm() {
    let d = DimensionType::AETHER;
    assert!(d.dream);
    assert_eq!(d.heights, DimensionHeights::AETHER);
    assert_eq!((d.cloud_height, d.ambient_light), (192.0, 0.0));
    assert!(d.has_skylight && !d.has_ceiling && !d.has_weather);
    assert!(d.fixed_time && !d.end_sky && !d.ultrawarm);
    assert_eq!((d.coordinate_scale, d.sea_level), (1.0, 0));
    assert_eq!((d.monster_block_light_limit, d.monster_light_max), (0, 0));
    assert_eq!((d.gravity_share, d.falls_hurt), (1.0, false));
    for other in [
      DimensionType::OVERWORLD,
      DimensionType::NETHER,
      DimensionType::END,
    ] {
      assert!(!other.dream);
    }
  }
}
