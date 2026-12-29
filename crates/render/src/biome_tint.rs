//! biome_tint: the colour that a biome gives to its grass, its leaves and
//! its water (Spec 13.1.7), for the meshes and for the maps of the dream
//! (docs/aether_design.md, 10.3; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, Content, GrassModifier, TintKind};
use haiku_core::{mix64, Rgb};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// No tint: white multiplies nothing (Spec 13.1.7).
pub(crate) const WHITE: Rgb = Rgb::from_hex(0xFFFFFF);

/// Grass colour at cold and dry climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_COLD_DRY: u32 = 0x8DB36A;

/// Grass colour at hot and dry climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_HOT_DRY: u32 = 0xBFB755;

/// Grass colour at cold and wet climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_COLD_WET: u32 = 0x6AB060;

/// Grass colour at hot and wet climate, 0x00RRGGBB (Spec 13.1.7, R21).
const GRASS_HOT_WET: u32 = 0x4BA83A;

/// Foliage colour at cold and dry climate (Spec 13.1.7, R21).
const FOLIAGE_COLD_DRY: u32 = 0x7CA56E;

/// Foliage colour at hot and dry climate (Spec 13.1.7, R21).
const FOLIAGE_HOT_DRY: u32 = 0xAEA42A;

/// Foliage colour at cold and wet climate (Spec 13.1.7, R21).
const FOLIAGE_COLD_WET: u32 = 0x4FA14B;

/// Foliage colour at hot and wet climate (Spec 13.1.7, R21).
const FOLIAGE_HOT_WET: u32 = 0x3CA23A;

/// The grey-green swamp tone that varies across a swamp (Spec 13.1.7
/// (L6050), R21).
const SWAMP_GRASS_TONE: u32 = 0x4C6B3A;

/// How far the swamp tone reaches into the grass colour (Spec 13.1.7,
/// R21).
const SWAMP_GRASS_MIX: f32 = 0.35;

/// The seed mixed into column noise (own value, R127).
const COLUMN_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The biome colour of a tint kind at world column (`wx`, `wz`).
pub(crate) fn biome_tint(
  content: &Content,
  kind: TintKind,
  biome: Biome,
  wx: i32,
  wz: i32,
) -> Rgb {
  let def = content.biome(biome);
  match kind {
    TintKind::None => WHITE,
    TintKind::Grass => {
      let base = match def.grass_color {
        Some(colour) => colour,
        None => gradient(
          (GRASS_COLD_DRY, GRASS_HOT_DRY),
          (GRASS_COLD_WET, GRASS_HOT_WET),
          def.temperature,
          def.downfall,
        ),
      };
      match def.grass_modifier {
        GrassModifier::None => base,
        GrassModifier::Swamp => base.lerp(
          Rgb::from_hex(SWAMP_GRASS_TONE),
          SWAMP_GRASS_MIX * column_noise(wx, wz),
        ),
      }
    }
    TintKind::Foliage => match def.foliage_color {
      Some(colour) => colour,
      None => gradient(
        (FOLIAGE_COLD_DRY, FOLIAGE_HOT_DRY),
        (FOLIAGE_COLD_WET, FOLIAGE_HOT_WET),
        def.temperature,
        def.downfall,
      ),
    },
    TintKind::Water => def.water_color,
    TintKind::Fixed(colour) => colour,
  }
}

/// A colour from a climate map (Spec 13.1.7).
///
/// `dry` and `wet` are the (cold, hot) corners of the dry and wet rows.
/// Temperature picks the column; downfall, scaled by temperature, picks
/// the row. Both are clamped to 0 to 1 (APPROX, R21).
fn gradient(
  dry: (u32, u32),
  wet: (u32, u32),
  temperature: f32,
  downfall: f32,
) -> Rgb {
  let t = temperature.clamp(0.0, 1.0);
  let h = downfall.clamp(0.0, 1.0) * t;
  let dry_row = Rgb::from_hex(dry.0).lerp(Rgb::from_hex(dry.1), t);
  let wet_row = Rgb::from_hex(wet.0).lerp(Rgb::from_hex(wet.1), t);
  dry_row.lerp(wet_row, h)
}

/// A deterministic value in [0, 1] for world column (`wx`, `wz`).
fn column_noise(wx: i32, wz: i32) -> f32 {
  let key = (u64::from(wx as u32) << 32) | u64::from(wz as u32);
  let hash = mix64(key ^ COLUMN_SEED);
  (hash >> 40) as f32 / (1_u64 << 24) as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r619_the_tints_are_those_from_before_the_move() {
    let c = Content::get();
    let tint = |kind, biome| biome_tint(c, kind, biome, -37, 118).to_u32();
    assert_eq!(tint(TintKind::Grass, Biome::Plains), 0x95B252);
    assert_eq!(tint(TintKind::Foliage, Biome::Plains), 0x84A33A);
    assert_eq!(tint(TintKind::Water, Biome::Plains), 0x3F76D8);
    // Hot and dry is a corner of both climate maps.
    assert_eq!(tint(TintKind::Grass, Biome::Badlands), GRASS_HOT_DRY);
    assert_eq!(tint(TintKind::Foliage, Biome::Badlands), FOLIAGE_HOT_DRY);
    // A biome with colours of its own, and a kind with none and with one.
    assert_eq!(tint(TintKind::Foliage, Biome::Swamp), 0x6A7039);
    assert_eq!(tint(TintKind::None, Biome::Swamp), 0xFFFFFF);
    let fixed = TintKind::Fixed(Rgb::from_hex(0x123456));
    assert_eq!(tint(fixed, Biome::Swamp), 0x123456);
  }

  #[test]
  fn r619_the_grass_of_a_swamp_changes_from_column_to_column() {
    let c = Content::get();
    let grass = |wx| biome_tint(c, TintKind::Grass, Biome::Swamp, wx, 4);
    assert_eq!(grass(9), grass(9), "one column has one colour");
    assert!((0..16).any(|wx| grass(wx) != grass(16)), "a flat swamp");
  }
}
