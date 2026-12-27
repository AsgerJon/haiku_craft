//! Trim looks: the grey pictures of the armour trims and the colours that
//! the trim materials give them (elytra spec, "Armor trims"; R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ArmorMaterial, ArmorPiece, TrimMaterial, TrimPattern};
use haiku_core::Rgb;

use crate::dye_look::luma;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of the trim pictures of worn armour in a pack.
const WORN_FOLDER: &str = "assets/minecraft/textures/trims/entity";

/// The brightness of the lightest grey in the trim pictures of the packs,
/// read off them: they are drawn in eight greys, from 0 up in steps of 32.
const LIGHTEST_GREY: u32 = 0xE0;

/// The share, of 255, of the colour of a material that the darkest grey
/// of a trim shows, so that the outline of a trim is a dark shade of its
/// material and not black (APPROX, own value).
const DARKEST_SHADE: u32 = 0x38;

/// How much of its colour a trim keeps on armour of its own material, so
/// that it can still be seen (L2628 and L6158: a darker palette; APPROX,
/// own value).
const SAME_MATERIAL_SHARE: f32 = 0.6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The sheet file of `pattern` as worn on `piece`, from the root of a pack
/// (elytra spec, "Armor trims", Worn model). The leggings have a folder of
/// their own, as armour has.
pub(crate) fn trim_file(piece: ArmorPiece, pattern: TrimPattern) -> String {
  let folder = match piece {
    ArmorPiece::Leggings => "humanoid_leggings",
    _ => "humanoid",
  };
  format!("{WORN_FOLDER}/{folder}/{}.png", pattern.name())
}

/// The greys of a trim picture as the shades of a ramp: from
/// `DARKEST_SHADE` for black to white for `LIGHTEST_GREY` and above, each
/// with its own alpha (R566). The colour of a material multiplied into
/// them gives the ramp of that material.
pub(crate) fn trim_shades(texels: &[u32]) -> Vec<u32> {
  texels
    .iter()
    .map(|&texel| {
      let grey = luma(texel).min(LIGHTEST_GREY);
      let rise = (255 - DARKEST_SHADE) * grey / LIGHTEST_GREY;
      let shade = DARKEST_SHADE + rise;
      (texel & 0xFF00_0000) | (shade << 16) | (shade << 8) | shade
    })
    .collect()
}

/// The colour of the lightest shade of a trim of `material` (APPROX: an
/// own table, near the names' colours of L2620. The packs hold no palette
/// of the materials, and the spec gives none).
fn lightest_shade(material: TrimMaterial) -> Rgb {
  match material {
    TrimMaterial::Amethyst => Rgb::from_hex(0xC6_8F_F0),
    TrimMaterial::Copper => Rgb::from_hex(0xE7_8A_66),
    TrimMaterial::Diamond => Rgb::from_hex(0x8F_F5_E4),
    TrimMaterial::Emerald => Rgb::from_hex(0x35_DB_62),
    TrimMaterial::Gold => Rgb::from_hex(0xFC_D8_4F),
    TrimMaterial::Iron => Rgb::from_hex(0xF2_F2_F2),
    TrimMaterial::Lapis => Rgb::from_hex(0x4C_80_C8),
    TrimMaterial::Netherite => Rgb::from_hex(0x7A_6E_70),
    TrimMaterial::Quartz => Rgb::from_hex(0xF4_EA_DE),
    TrimMaterial::Redstone => Rgb::from_hex(0xD8_2A_14),
    TrimMaterial::Resin => Rgb::from_hex(0xFF_94_36),
  }
}

/// Whether a trim of `trim` lies on armour of its own material, which
/// gives it the darker shades (L6158).
fn is_same_material(trim: TrimMaterial, armour: ArmorMaterial) -> bool {
  matches!(
    (trim, armour),
    (TrimMaterial::Copper, ArmorMaterial::Copper)
      | (TrimMaterial::Diamond, ArmorMaterial::Diamond)
      | (TrimMaterial::Gold, ArmorMaterial::Golden)
      | (TrimMaterial::Iron, ArmorMaterial::Iron)
      | (TrimMaterial::Netherite, ArmorMaterial::Netherite)
  )
}

/// The colour that the shades of a trim of `trim` are multiplied by on
/// armour of `armour` (R566).
pub(crate) fn trim_tint(trim: TrimMaterial, armour: ArmorMaterial) -> Rgb {
  let color = lightest_shade(trim);
  if is_same_material(trim, armour) {
    color.scale(SAME_MATERIAL_SHARE)
  } else {
    color
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;

  #[test]
  fn r566_the_leggings_have_a_folder_of_their_own() {
    let root = "assets/minecraft/textures/trims/entity";
    assert_eq!(
      trim_file(ArmorPiece::Leggings, TrimPattern::Coast),
      format!("{root}/humanoid_leggings/coast.png")
    );
    for piece in
      [ArmorPiece::Helmet, ArmorPiece::Chestplate, ArmorPiece::Boots]
    {
      let file = trim_file(piece, TrimPattern::Coast);
      assert_eq!(file, format!("{root}/humanoid/coast.png"));
    }
  }

  #[test]
  fn r566_the_eight_greys_of_a_trim_give_eight_rising_shades() {
    let greys: Vec<u32> =
      (0..8).map(|k| 0xFF00_0000 | (k * 0x20_20_20)).collect();
    let shades: Vec<u32> =
      trim_shades(&greys).iter().map(|t| t & 0xFF).collect();
    assert_eq!(shades[0], DARKEST_SHADE, "the outline is not black");
    assert_eq!(shades[7], 0xFF, "the lightest grey is white");
    assert!(shades.windows(2).all(|w| w[0] < w[1]), "{shades:?}");
    // A picture in lighter greys is white there, and a hole stays one.
    assert_eq!(trim_shades(&[0xFF_FF_FF_FF]), vec![0xFF_FF_FF_FF]);
    assert_eq!(trim_shades(&[0x00_00_00_00])[0] >> 24, 0);
  }

  #[test]
  fn r566_each_material_has_a_colour_of_its_own() {
    let colours: HashSet<Rgb> =
      TrimMaterial::ALL.into_iter().map(lightest_shade).collect();
    assert_eq!(colours.len(), TrimMaterial::ALL.len());
  }

  #[test]
  fn r566_a_trim_is_darker_on_armour_of_its_own_material() {
    let own = [
      (TrimMaterial::Copper, ArmorMaterial::Copper),
      (TrimMaterial::Diamond, ArmorMaterial::Diamond),
      (TrimMaterial::Gold, ArmorMaterial::Golden),
      (TrimMaterial::Iron, ArmorMaterial::Iron),
      (TrimMaterial::Netherite, ArmorMaterial::Netherite),
    ];
    for (trim, armour) in own {
      let plain = trim_tint(trim, ArmorMaterial::Leather);
      assert_eq!(plain, lightest_shade(trim), "{trim:?} on leather");
      let dark = trim_tint(trim, armour);
      assert!(luma(dark.to_u32()) < luma(plain.to_u32()), "{trim:?}");
    }
    let quartz = trim_tint(TrimMaterial::Quartz, ArmorMaterial::Iron);
    assert_eq!(quartz, lightest_shade(TrimMaterial::Quartz));
  }
}
