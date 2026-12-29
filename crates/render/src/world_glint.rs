//! WorldGlint: the shimmer over enchanted items and worn armour in the
//! world, as the processor's way of drawing adds it (L6220, L6221, R590).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::glint_art::{GlintArt, GLINT_SIDE};
use crate::glint_scroll::{GlintScroll, GLINT_UNITS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The texels of the picture over a 16th of a block of a model.
pub(crate) const UNIT_GLINT: f32 = (GLINT_SIDE / GLINT_UNITS) as f32;

/// The texels of the picture over the width of a tile, which is 16 units,
/// so an item has the same share of the picture as its icon (R590).
pub(crate) const TILE_GLINT: f32 = 16.0 * UNIT_GLINT;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The shimmer in the world at one moment (R590).
///
/// The light lies on the surface: its place follows from the texture
/// coordinates and not from the screen. It is added to the lit colour of
/// the surface itself, in the same draw, so no second face could flicker
/// with the first, and before the fog, which then takes both. The shaders
/// terrain.wgsl and skin.wgsl take the same steps.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WorldGlint<'a> {
  /// The light of the pictures.
  art: &'a GlintArt,
  /// What is added to a place to find it in the picture
  /// (`GlintScroll::in_world`).
  shift: [f32; 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> WorldGlint<'a> {
  /// The shimmer of `art` at `seconds`, the moment of a frame.
  pub(crate) fn at(art: &'a GlintArt, seconds: f64) -> WorldGlint<'a> {
    WorldGlint {
      art,
      shift: GlintScroll::in_world(seconds),
    }
  }

  /// The colour of a point of an item under the shimmer: `shown` is its lit
  /// colour, and `uv` its place on its tile, from 0 to 1.
  pub(crate) fn over_tile(&self, shown: Rgb, uv: [f32; 2]) -> Rgb {
    let [x, y] = self.texel(uv.map(|at| at.clamp(0.0, 1.0) * TILE_GLINT));
    lit(shown, self.art.light(x, y))
  }

  /// The colour of a texel of worn armour under the shimmer: `shown` is its
  /// lit colour, `texel` its column and row on its face, and `fine` the
  /// texels of the face to a 16th of a block. The whole texel takes the
  /// light of its middle.
  pub(crate) fn over_texel(
    &self,
    shown: Rgb,
    texel: (u32, u32),
    fine: u32,
  ) -> Rgb {
    let middle = [texel.0, texel.1]
      .map(|at| (at as f32 + 0.5) / fine as f32 * UNIT_GLINT);
    let [x, y] = self.texel(middle);
    lit(shown, self.art.armour_light(x, y))
  }

  /// The column and the row in the picture of the place `at`, which is in
  /// texels of the picture from the corner of the face.
  fn texel(&self, at: [f32; 2]) -> [u32; 2] {
    let along =
      |at: f32, shift: f32| (at + shift).floor() as u32 % GLINT_SIDE;
    [along(at[0], self.shift[0]), along(at[1], self.shift[1])]
  }
}

/// The colour `shown` with the light `light` (0x00RRGGBB) added to it, each
/// channel up to 255.
fn lit(shown: Rgb, light: u32) -> Rgb {
  let light = Rgb::from_hex(light);
  Rgb {
    r: shown.r.saturating_add(light.r),
    g: shown.g.saturating_add(light.g),
    b: shown.b.saturating_add(light.b),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::pack_image::PackImage;

  /// A shimmer that is dark in the left half of its picture and white in
  /// the right half, over items, and the other way round over armour.
  fn halves() -> GlintArt {
    let (black, white) = (0xFF00_0000, 0xFFFF_FFFF);
    let items = PackImage::new(2, 1, vec![black, white]);
    let armour = PackImage::new(2, 1, vec![white, black]);
    GlintArt::of(&items).with_armour(&armour)
  }

  #[test]
  fn r590_the_light_is_added_and_stops_at_the_full_value() {
    let shown = Rgb::from_hex(0x10_F0_00);
    assert_eq!(lit(shown, 0x20_20_20), Rgb::from_hex(0x30_FF_20));
    assert_eq!(lit(shown, 0), shown);
  }

  #[test]
  fn r590_an_item_shows_a_quarter_of_the_picture_that_moves_to_the_right() {
    let art = halves();
    let dark = Rgb::from_hex(0);
    let seen = |seconds: f64, u: f32| {
      WorldGlint::at(&art, seconds).over_tile(dark, [u, 0.5]) != dark
    };
    // At the start the item lies over the first 64 of the 256 texels.
    assert!([0.0, 0.5, 1.0].iter().all(|&u| !seen(0.0, u)));
    // The white half follows from the left: after one second the picture
    // has gone 32 texels, the half of the item.
    assert!(seen(1.0, 0.0) && seen(1.0, 0.49));
    assert!(!seen(1.0, 0.51) && !seen(1.0, 1.0));
    assert!([0.0, 0.5, 0.99].iter().all(|&u| seen(2.0, u)));
  }

  #[test]
  fn r590_armour_takes_its_own_picture_by_the_size_of_its_texels() {
    let art = halves();
    let dark = Rgb::from_hex(0);
    let glint = WorldGlint::at(&art, 0.0);
    // 32 units are the white half. A fine picture has two texels to one.
    for (texel, fine, white) in [
      (31, 1, true),
      (32, 1, false),
      (63, 2, true),
      (64, 2, false),
    ] {
      let shown = glint.over_texel(dark, (texel, 0), fine);
      assert_eq!(shown != dark, white, "texel {texel} of {fine}");
    }
  }
}
