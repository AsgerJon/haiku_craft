//! ArmsSet: the pictures that arms are composed of, for the cloth of a
//! banner or for the plate of a shield (R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BannerArms, BannerPattern, DyeColor};
use haiku_core::Rgb;

use crate::pack_image::PackImage;
use crate::potion_look::tint_texel;
use crate::texture_atlas::dye;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The pictures of a set: the field, then every pattern by its code.
const PICTURES: usize = 1 + BannerPattern::ALL.len();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What lies under the arms, and the greyscale pictures that the dyes
/// colour: that of the field, and one for each pattern. All have one size.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArmsSet {
  /// The texels to a unit of the net.
  fine: u32,
  /// The net without any arms.
  under: PackImage,
  /// The field, then the patterns by their code.
  layers: Vec<PackImage>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArmsSet {
  /// The set of `under` with `fine` texels to a unit. `layer` gives the
  /// picture of the field for None, and of each pattern.
  ///
  /// # Panics
  ///
  /// When a layer has another size than `under`.
  pub(crate) fn new(
    under: PackImage,
    fine: u32,
    layer: impl Fn(Option<BannerPattern>) -> PackImage,
  ) -> ArmsSet {
    let patterns = BannerPattern::ALL.into_iter().map(Some);
    let layers: Vec<PackImage> =
      std::iter::once(None).chain(patterns).map(layer).collect();
    let size = (under.width(), under.height());
    for layer in &layers {
      assert_eq!((layer.width(), layer.height()), size, "one size for all");
    }
    assert_eq!(layers.len(), PICTURES, "the field and each pattern");
    ArmsSet {
      fine,
      under,
      layers,
    }
  }

  /// The texels to a unit of the net.
  pub(crate) fn fine(&self) -> u32 {
    self.fine
  }

  /// The width and the height of a composed picture in texels.
  pub(crate) fn size(&self) -> (u32, u32) {
    (self.under.width(), self.under.height())
  }

  /// The one picture of `arms`: the field in its colour over what lies under
  /// it, and each layer in its dye over all before it, by its alpha, since
  /// some of the patterns fade out.
  pub(crate) fn compose(&self, arms: &BannerArms) -> Vec<u32> {
    let mut out = self.under.texels().to_vec();
    lay(&mut out, &self.layers[0], colour(arms.field));
    for layer in arms.layers() {
      let picture = &self.layers[1 + usize::from(layer.pattern.code())];
      lay(&mut out, picture, colour(layer.dye));
    }
    out
  }
}

/// The colour that `dye_color` has on cloth: that of the dyed blocks, which
/// the plain banners have had since R556.
fn colour(dye_color: DyeColor) -> Rgb {
  Rgb::from_hex(dye(dye_color))
}

/// Lays `picture`, multiplied by `colour`, over `under` by its alpha.
fn lay(under: &mut [u32], picture: &PackImage, colour: Rgb) {
  for (at, &texel) in under.iter_mut().zip(picture.texels()) {
    if texel >> 24 != 0 {
      *at = over(*at, tint_texel(texel, colour));
    }
  }
}

/// The texel `top` over the texel `under`. Over a clear one it stays as it
/// is; over another one the alpha is that of `under`, so the cloth keeps its
/// outline.
fn over(under: u32, top: u32) -> u32 {
  if under >> 24 == 0 {
    return top;
  }
  let alpha = top >> 24;
  let mix = |shift: u32| {
    let (a, b) = ((under >> shift) & 0xFF, (top >> shift) & 0xFF);
    ((a * (255 - alpha) + b * alpha + 127) / 255) << shift
  };
  (under & 0xFF00_0000) | mix(16) | mix(8) | mix(0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::BannerLayer;

  /// A set of one texel, white cloth under a white field, where the pattern
  /// with the code `n` has the alpha 6 times `n`.
  fn set() -> ArmsSet {
    let one = |argb: u32| PackImage::new(1, 1, vec![argb]);
    ArmsSet::new(one(0xFF_FF_FF_FF), 1, |pattern| match pattern {
      None => one(0xFF_FF_FF_FF),
      Some(p) => one(((u32::from(p.code()) * 6) << 24) | 0xFF_FF_FF),
    })
  }

  /// A layer of the pattern with the code `code` in `dye`.
  fn layer(code: u8, dye: DyeColor) -> BannerLayer {
    let pattern = BannerPattern::from_code(code).expect("a pattern");
    BannerLayer { pattern, dye }
  }

  #[test]
  fn r652_a_plain_field_is_the_cloth_in_its_colour() {
    let red = BannerArms::plain(DyeColor::Red);
    let want = 0xFF00_0000 | dye(DyeColor::Red);
    assert_eq!(set().compose(&red), vec![want]);
  }

  #[test]
  fn r652_layers_lie_over_each_other_by_their_alpha_and_their_order() {
    let field = BannerArms::plain(DyeColor::White);
    let black = layer(20, DyeColor::Black);
    let faint = layer(1, DyeColor::Red);
    let one = set().compose(&field.with_layer(black).with_layer(faint));
    let other = set().compose(&field.with_layer(faint).with_layer(black));
    assert_ne!(one, other, "the order counts");
    // The alpha of the first is 120 of 255, of the second 6.
    let blend = |a: u32, b: u32, alpha: u32| {
      (a * (255 - alpha) + b * alpha + 127) / 255
    };
    let red_of = |d: DyeColor| dye(d) >> 16;
    let after_black =
      blend(red_of(DyeColor::White), red_of(DyeColor::Black), 120);
    let want = blend(after_black, red_of(DyeColor::Red), 6);
    assert_eq!((one[0] >> 16) & 0xFF, want);
    assert_eq!(one[0] >> 24, 0xFF, "the cloth stays solid");
  }

  #[test]
  fn r652_a_layer_keeps_its_colour_over_a_clear_texel() {
    assert_eq!(over(0x00_12_34_56, 0x80_FF_00_00), 0x80_FF_00_00);
    assert_eq!(over(0xFF_00_00_00, 0x00_FF_FF_FF), 0xFF_00_00_00);
    assert_eq!(over(0xFF_00_00_00, 0xFF_01_02_03), 0xFF_01_02_03);
  }

  #[test]
  #[should_panic(expected = "one size for all")]
  fn r652_a_layer_of_another_size_is_refused() {
    let one = PackImage::new(1, 1, vec![0]);
    ArmsSet::new(one, 1, |_| PackImage::new(2, 1, vec![0, 0]));
  }
}
