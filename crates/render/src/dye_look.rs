//! Dye looks: the colour of undyed leather, and pictures made light and
//! grey so that a dye shows as its own colour (elytra spec, "Leather armor
//! dyeing" and "Addition: dyeable elytra"; R565).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::pack_image::PackImage;
use crate::potion_look::tint_texel;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour that leather armour has undyed: the tint of its light base
/// picture (elytra spec, "Leather armor dyeing": -6265536 is #A06540).
pub(crate) const LEATHER_RGB: Rgb = Rgb::from_hex(0xA0_65_40);

/// The parts of a thousand that red, green and blue have in the brightness
/// of a texel (APPROX: the usual weights of the eye; the spec only asks
/// for a light greyscale picture).
const LUMA_PARTS: [u32; 3] = [299, 587, 114];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The brightness of the texel `argb`, from 0 to 255, without its alpha.
pub(crate) fn luma(argb: u32) -> u32 {
  let [red, green, blue] = LUMA_PARTS;
  let sum = ((argb >> 16) & 0xFF) * red
    + ((argb >> 8) & 0xFF) * green
    + (argb & 0xFF) * blue;
  (sum + 500) / 1000
}

/// `texels` in grey, so light that the brightest one shown is white, each
/// with its own alpha (R565). A dye multiplied into them then comes out as
/// its own colour at the brightest texel. Texels that are clear, and a
/// picture that is black all over, stay as they are.
pub(crate) fn pale_texels(texels: &[u32]) -> Vec<u32> {
  let shown = texels.iter().filter(|texel| **texel >> 24 != 0);
  let peak = shown.fold(0_u32, |peak, &texel| peak.max(luma(texel)));
  if peak == 0 {
    return texels.to_vec();
  }
  texels
    .iter()
    .map(|&texel| {
      if texel >> 24 == 0 {
        return texel;
      }
      let grey = (luma(texel) * 255 + peak / 2) / peak;
      (texel & 0xFF00_0000) | (grey << 16) | (grey << 8) | grey
    })
    .collect()
}

/// `picture` with its texels as `pale_texels` makes them (R565).
pub(crate) fn pale(picture: &PackImage) -> PackImage {
  let texels = pale_texels(picture.texels());
  PackImage::new(picture.width(), picture.height(), texels)
}

/// `texels` with each colour channel multiplied by that of `color` (R565).
pub(crate) fn tinted_texels(texels: &[u32], color: Rgb) -> Vec<u32> {
  texels.iter().map(|&texel| tint_texel(texel, color)).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r565_leather_has_the_colour_of_the_spec() {
    // The spec writes the default tint as a signed number of 32 bits.
    let argb = (-6_265_536_i32) as u32;
    assert_eq!(argb & 0x00FF_FFFF, LEATHER_RGB.to_u32());
  }

  #[test]
  fn r565_the_brightness_of_a_grey_texel_is_its_level() {
    for level in [0, 0x35, 0x80, 0xFF] {
      assert_eq!(luma(0xFF00_0000 | (level * 0x01_01_01)), level);
    }
    assert!(luma(0xFF_00_FF_00) > luma(0xFF_FF_00_00), "green over red");
    assert!(luma(0xFF_FF_00_00) > luma(0xFF_00_00_FF), "red over blue");
  }

  #[test]
  fn r565_a_pale_picture_is_grey_with_white_at_its_brightest() {
    // The colours of the wings in the pack: slate, dark to light, and a
    // clear texel whose hidden white is not the brightest one shown.
    let wing = [0xFF_46_51_5D, 0xFF_7F_8F_9F, 0x00_FF_FF_FF];
    let pale = pale_texels(&wing);
    assert_eq!(pale[1], 0xFF_FF_FF_FF, "the brightest texel is white");
    assert_eq!(pale[2], 0x00_FF_FF_FF, "a clear texel stays clear");
    let level = pale[0] & 0xFF;
    assert_eq!(pale[0], 0xFF00_0000 | (level * 0x01_01_01), "grey");
    // 79 of 140 parts of the brightness.
    assert!((143..=145).contains(&level), "level {level}");
    // The dye comes out as its own colour at the brightest texel.
    let dye = Rgb::from_hex(0xB0_2E_26);
    assert_eq!(tinted_texels(&pale, dye)[1], 0xFF_B0_2E_26);
  }

  #[test]
  fn r565_a_black_picture_and_a_clear_one_stay_as_they_are() {
    let black = [0xFF_00_00_00, 0x00_12_34_56];
    assert_eq!(pale_texels(&black), black.to_vec());
    let picture = PackImage::new(2, 1, black.to_vec());
    assert_eq!(pale(&picture), picture);
  }
}
