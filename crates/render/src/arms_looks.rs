//! ArmsLooks: the pictures of banners and of shields with arms, those of a
//! resource pack or our own (R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BannerPattern;

use crate::arms_set::ArmsSet;
use crate::own_arms::{own_cloth, own_plate, own_plate_under, own_sheet};
use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width in units that every sheet of a banner or a shield has.
pub(crate) const ARMS_SHEET: u32 = 64;

/// The net of the cloth of a banner in its sheet, from its corner: two
/// sides of 20 by 40 units and the edges of one (read off the picture).
pub(crate) const CLOTH_NET: (u32, u32) = (42, 41);

/// The net of the plate of a shield in its sheet, from its corner: two
/// sides of 12 by 22 units and the edges of one (read off the picture).
pub(crate) const PLATE_NET: (u32, u32) = (26, 23);

/// The rows of the banner sheet that its parts need: the pole and the bar
/// end there.
const SHEET_ROWS: u32 = 46;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sheet of the banner with its pole and its bar, and the pictures that
/// its cloth and the plate of a shield are composed of.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmsLooks {
  /// The sheet of the banner, for the wood.
  pub(crate) sheet: PackImage,
  /// The pictures of the cloth.
  pub(crate) cloth: ArmsSet,
  /// The pictures of the plate.
  pub(crate) plate: ArmsSet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for ArmsLooks {
  /// Our own pictures, as without a resource pack.
  fn default() -> ArmsLooks {
    ArmsLooks::of(None, None, |_, _| None)
  }
}

impl ArmsLooks {
  /// The looks of the banner sheet `sheet` and of `plate`, the sheet of the
  /// shield that bears arms. `layer` gives the sheet of the field for None,
  /// or that of a pattern, on the plate when it is told so.
  ///
  /// A picture that is missing or in another layout is our own, in the
  /// fineness of the others.
  pub(crate) fn of(
    sheet: Option<PackImage>,
    plate: Option<PackImage>,
    layer: impl Fn(bool, Option<BannerPattern>) -> Option<PackImage>,
  ) -> ArmsLooks {
    let whole = (ARMS_SHEET, SHEET_ROWS);
    let sheet = sheet
      .filter(|sheet| holds(sheet, whole))
      .unwrap_or_else(own_sheet);
    let fine = sheet.width() / ARMS_SHEET;
    let under = cut(&sheet, CLOTH_NET, fine).expect("the sheet holds it");
    let cloth = ArmsSet::new(under, fine, |pattern| {
      layer(false, pattern)
        .and_then(|picture| cut(&picture, CLOTH_NET, fine))
        .unwrap_or_else(|| scaled(&own_cloth(pattern), fine))
    });
    let plate = plate.filter(|sheet| holds(sheet, PLATE_NET));
    let fine = plate.as_ref().map_or(1, |p| p.width() / ARMS_SHEET);
    let under = plate
      .and_then(|sheet| cut(&sheet, PLATE_NET, fine))
      .unwrap_or_else(own_plate_under);
    let plate = ArmsSet::new(under, fine, |pattern| {
      layer(true, pattern)
        .and_then(|picture| cut(&picture, PLATE_NET, fine))
        .unwrap_or_else(|| scaled(&own_plate(pattern), fine))
    });
    ArmsLooks {
      sheet,
      cloth,
      plate,
    }
  }
}

/// Whether `picture` is a whole number of times as wide as a sheet and holds
/// the net `net` from its corner.
fn holds(picture: &PackImage, net: (u32, u32)) -> bool {
  let fine = picture.width() / ARMS_SHEET;
  fine > 0
    && picture.width().is_multiple_of(ARMS_SHEET)
    && picture.height() >= net.1 * fine
}

/// The net `net` of the sheet `picture` with `fine` texels to a unit,
/// whatever the picture has, or None when it does not hold the net.
fn cut(
  picture: &PackImage,
  net: (u32, u32),
  fine: u32,
) -> Option<PackImage> {
  if !holds(picture, net) {
    return None;
  }
  let has = picture.width() / ARMS_SHEET;
  let (width, height) = (net.0 * fine, net.1 * fine);
  let texels = (0..width * height)
    .map(|i| {
      let (x, y) = (i % width, i / width);
      picture.texel(x * has / fine, y * has / fine)
    })
    .collect();
  Some(PackImage::new(width, height, texels))
}

/// Our own `picture` of one texel to a unit with `fine` of them.
fn scaled(picture: &PackImage, fine: u32) -> PackImage {
  let (width, height) = (picture.width() * fine, picture.height() * fine);
  let texels = (0..width * height)
    .map(|i| picture.texel(i % width / fine, i / width / fine))
    .collect();
  PackImage::new(width, height, texels)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BannerArms, DyeColor};

  use crate::texture_atlas::dye;

  /// A picture of `width` by `height` texels of `argb`.
  fn plain(width: u32, height: u32, argb: u32) -> PackImage {
    PackImage::new(width, height, vec![argb; (width * height) as usize])
  }

  #[test]
  fn r652_without_a_pack_every_picture_is_our_own() {
    let looks = ArmsLooks::default();
    assert_eq!(looks.cloth.size(), CLOTH_NET);
    assert_eq!(looks.plate.size(), PLATE_NET);
    assert_eq!((looks.cloth.fine(), looks.plate.fine()), (1, 1));
    // The middle of the front of a blue banner is blue.
    let blue = looks.cloth.compose(&BannerArms::plain(DyeColor::Blue));
    let middle = blue[20 * 42 + 10];
    assert_eq!(middle, 0xFF00_0000 | dye(DyeColor::Blue));
  }

  #[test]
  fn r652_the_pictures_of_a_pack_are_cut_to_the_fineness_of_its_sheet() {
    // A sheet with two texels to a unit, a field with one, and a pattern
    // that is no sheet at all.
    let looks = ArmsLooks::of(
      Some(plain(128, 128, 0xFF_FF_FF_FF)),
      Some(plain(64, 64, 0xFF_80_80_80)),
      |on_plate, pattern| match (on_plate, pattern) {
        (false, None) => Some(plain(64, 64, 0xFF_FF_FF_FF)),
        (false, Some(_)) => Some(plain(16, 16, 0xFF_FF_FF_FF)),
        (true, _) => None,
      },
    );
    assert_eq!(looks.cloth.size(), (84, 82));
    assert_eq!(looks.plate.size(), (26, 23));
    let red = looks.cloth.compose(&BannerArms::plain(DyeColor::Red));
    assert_eq!(red[0], 0xFF00_0000 | dye(DyeColor::Red));
  }

  #[test]
  fn r652_a_sheet_of_another_layout_is_not_taken() {
    let odd = plain(100, 100, 0xFF_00_00_00);
    let low = plain(64, 40, 0xFF_00_00_00);
    for sheet in [odd, low] {
      let looks = ArmsLooks::of(Some(sheet), None, |_, _| None);
      assert_eq!(looks, ArmsLooks::default());
    }
  }
}
