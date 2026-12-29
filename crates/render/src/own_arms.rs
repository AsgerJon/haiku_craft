//! The banner, the plate of the shield and the 42 patterns drawn by code,
//! for a game without a resource pack (own art, R652).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BannerPattern;

use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the cloth in units, and of the grid of a pattern.
const WIDE: i32 = 20;

/// The height of the cloth in units, and of the grid of a pattern.
const HIGH: i32 = 40;

/// The side of the banner sheet.
const SHEET_SIDE: u32 = 64;

/// The two whites of the cloth.
const CLOTH: [u32; 2] = [0xFF_F0_F0_F0, 0xFF_E6_E6_E6];

/// The wood of the pole and of the bar, and the grain in it.
const WOOD: [u32; 2] = [0xFF_7A_5A_34, 0xFF_64_48_28];

/// The iron round the plate of the shield, and the boards at its back.
const PLATE: [u32; 2] = [0xFF_84_88_92, 0xFF_8A_66_3A];

/// The side of the picture of a charge.
const CHARGE: i32 = 12;

/// A flower of eight petals.
const FLOWER: [u16; 12] = [
  0b0000_0110_0000, 0b0110_1111_0110, 0b0111_1111_1110, 0b0011_0000_1100,
  0b0110_0110_0110, 0b1110_1111_0111, 0b1110_1111_0111, 0b0110_0110_0110,
  0b0011_0000_1100, 0b0111_1111_1110, 0b0110_1111_0110, 0b0000_0110_0000,
];

/// The face of a creature with a drawn mouth.
const CREEPER: [u16; 12] = [
  0b0000_0000_0000, 0b0111_0000_1110, 0b0111_0000_1110, 0b0111_0000_1110,
  0b0000_1111_0000, 0b0000_1111_0000, 0b0011_1111_1100, 0b0011_1111_1100,
  0b0011_1111_1100, 0b0011_0000_1100, 0b0011_0000_1100, 0b0000_0000_0000,
];

/// A skull over two bones.
const SKULL: [u16; 12] = [
  0b0001_1111_1000, 0b0011_1111_1100, 0b0010_0110_0100, 0b0011_1111_1100,
  0b0001_1011_1000, 0b0001_0101_1000, 0b1100_0000_0011, 0b1111_0000_1111,
  0b0001_1111_1000, 0b0001_1111_1000, 0b1111_0000_1111, 0b1100_0000_0011,
];

/// A thing: a ring that does not close.
const THING: [u16; 12] = [
  0b0000_0000_0110, 0b0001_1110_1100, 0b0111_1111_1000, 0b0110_0001_1100,
  0b1100_0000_1110, 0b1100_0000_0110, 0b1100_0000_0110, 0b1100_0000_0000,
  0b1110_0000_0110, 0b0111_0000_1110, 0b0011_1111_1100, 0b0000_1111_0000,
];

/// A ball with its land.
const GLOBE: [u16; 12] = [
  0b0000_1111_0000, 0b0011_0001_1100, 0b0110_0011_1110, 0b0111_0001_1010,
  0b1111_1000_0011, 0b1011_1100_0001, 0b1001_1000_1101, 0b1001_0001_1111,
  0b0100_0000_1110, 0b0110_0000_0110, 0b0011_1000_1100, 0b0000_1111_0000,
];

/// The snout of a pig.
const SNOUT: [u16; 12] = [
  0b0000_0000_0000, 0b0000_0000_0000, 0b0111_1111_1110, 0b1111_1111_1111,
  0b1100_0000_0011, 0b1101_1001_1011, 0b1101_1001_1011, 0b1100_0000_0011,
  0b1111_1111_1111, 0b0111_1111_1110, 0b0000_0000_0000, 0b0000_0000_0000,
];

/// A stream that winds inward.
const FLOW: [u16; 12] = [
  0b0111_1111_1110, 0b1111_1111_1111, 0b1100_0000_0011, 0b1100_1111_1011,
  0b1100_1111_1011, 0b1100_1100_1011, 0b1100_1101_1011, 0b1100_0001_1011,
  0b1111_1111_0011, 0b0111_1111_0011, 0b0000_0000_1111, 0b0000_0000_1110,
];

/// A wind that narrows to its foot.
const GUSTER: [u16; 12] = [
  0b0001_1111_1000, 0b0001_0110_1000, 0b0001_1111_1000, 0b0000_0000_0000,
  0b1111_1111_1111, 0b1111_1111_1111, 0b0000_0000_0000, 0b0011_1111_1100,
  0b0011_1111_1100, 0b0000_0000_0000, 0b0000_1111_0000, 0b0000_0110_0000,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The banner sheet: the white cloth at its left, the pole and the bar,
/// where a pack's `banner_base.png` has them.
pub(crate) fn own_sheet() -> PackImage {
  let texels = (0..SHEET_SIDE * SHEET_SIDE)
    .map(|i| {
      let (x, y) = (i % SHEET_SIDE, i / SHEET_SIDE);
      let grain = |along: u32| WOOD[usize::from(along % 5 == 2)];
      match (x, y) {
        (0..=41, 0..=40) => CLOTH[usize::from((x + y) % 2 == 1)],
        (44..=51, 0..=43) => grain(y),
        (0..=43, 42..=45) => grain(x),
        _ => 0,
      }
    })
    .collect();
  PackImage::new(SHEET_SIDE, SHEET_SIDE, texels)
}

/// The cloth with `pattern` on it, or the whole of it for None, as the net
/// of the cloth in the sheet, a unit to a texel: white where the pattern is
/// and clear elsewhere. The back shows it as seen through the cloth.
pub(crate) fn own_cloth(pattern: Option<BannerPattern>) -> PackImage {
  let (width, height) = (2 * (WIDE + 1), HIGH + 1);
  let texels = (0..width * height)
    .map(|i| {
      let (x, y) = (i % width, i / width);
      // The place on the front of each column of the net: the left edge,
      // the front, the right edge, and the back from its other side.
      let column = match x {
        0 => 0,
        1..=WIDE => x - 1,
        21 => WIDE - 1,
        _ => width - 1 - x,
      };
      let (column, row) = match (y, x) {
        // The upper edge over the front, and the lower one beside it.
        (0, 1..=WIDE) => (x - 1, 0),
        (0, 21..=WIDE_LOW) => (x - 21, HIGH - 1),
        (0, _) => return 0,
        _ => (column, y - 1),
      };
      white(cover(pattern, column, row))
    })
    .collect();
  PackImage::new(width as u32, height as u32, texels)
}

/// The net of the plate of the shield with `pattern` on it, or its whole
/// field for None: on the front within the iron, clear elsewhere.
pub(crate) fn own_plate(pattern: Option<BannerPattern>) -> PackImage {
  plate_net(|x, y| {
    if (2..12).contains(&x) && (2..22).contains(&y) {
      // A unit of the plate is two of the cloth.
      white(cover(pattern, 2 * (x - 2), 2 * (y - 2)))
    } else {
      0
    }
  })
}

/// The net of the plate of a shield that bears arms, without them: iron
/// round a white field, and boards at its back.
pub(crate) fn own_plate_under() -> PackImage {
  plate_net(|x, y| {
    let [iron, boards] = PLATE;
    if y == 0 && !(1..25).contains(&x) {
      0
    } else if (2..12).contains(&x) && (2..22).contains(&y) {
      CLOTH[0]
    } else if (15..25).contains(&x) && (2..22).contains(&y) {
      boards
    } else {
      iron
    }
  })
}

/// A picture of 26 by 23 texels, the net of the plate, by its column and
/// row.
fn plate_net(texel: impl Fn(i32, i32) -> u32) -> PackImage {
  let texels = (0..26 * 23).map(|i| texel(i % 26, i / 26)).collect();
  PackImage::new(26, 23, texels)
}

/// The last column of the lower edge in the net of the cloth.
const WIDE_LOW: i32 = 2 * WIDE;

/// White with the alpha `cover`.
fn white(cover: u8) -> u32 {
  if cover == 0 {
    0
  } else {
    (u32::from(cover) << 24) | 0xFF_FF_FF
  }
}

/// How much of the cell at column `x` and row `y` of a cloth of 20 by 40
/// `pattern` covers, from 0 to 255; None is the field, which covers all.
fn cover(pattern: Option<BannerPattern>, x: i32, y: i32) -> u8 {
  let Some(pattern) = pattern else {
    return u8::MAX;
  };
  if let Some(charge) = charge(pattern) {
    let (cx, cy) = (x - (WIDE - CHARGE) / 2, y - (HIGH - CHARGE) / 2);
    if !(0..CHARGE).contains(&cx) || !(0..CHARGE).contains(&cy) {
      return 0;
    }
    let row = charge[cy as usize];
    let bit = (row >> (CHARGE - 1 - cx)) & 1;
    return if bit == 1 { u8::MAX } else { 0 };
  }
  // Counted from the other side and from below.
  let (rx, ry) = (WIDE - 1 - x, HIGH - 1 - y);
  // Twice the distance from the middle.
  let (mx, my) = ((2 * x - WIDE + 1).abs(), (2 * y - HIGH + 1).abs());
  // How far a cell lies right of the line that falls to the right, and of
  // the one that falls to the left, doubled.
  let (falls, climbs) = (2 * x - y + 1, 2 * rx - y + 1);
  // How far a tooth of the two indented edges reaches.
  let tooth = 6 - 2 * (x % 7 - 3).abs();
  let rim = x.min(rx).min(y).min(ry);
  let shown = match pattern {
    BannerPattern::BaseDexterCanton => x < 10 && ry < 14,
    BannerPattern::BaseSinisterCanton => rx < 10 && ry < 14,
    BannerPattern::ChiefDexterCanton => x < 10 && y < 14,
    BannerPattern::ChiefSinisterCanton => rx < 10 && y < 14,
    BannerPattern::Base => ry < 14,
    BannerPattern::Chief => y < 14,
    BannerPattern::PaleDexter => x < 7,
    BannerPattern::PaleSinister => rx < 7,
    BannerPattern::Pale => mx < 6,
    BannerPattern::Fess => my < 6,
    BannerPattern::Bend => falls.abs() < 6,
    BannerPattern::BendSinister => climbs.abs() < 6,
    BannerPattern::Paly => x % 4 < 2,
    BannerPattern::Saltire => falls.abs() < 5 || climbs.abs() < 5,
    BannerPattern::Cross => mx < 4 || my < 4,
    BannerPattern::Chevron => ry < 20 && mx < 20 - ry,
    BannerPattern::InvertedChevron => y < 20 && mx < 20 - y,
    BannerPattern::BaseIndented => ry < tooth,
    BannerPattern::ChiefIndented => y < tooth,
    BannerPattern::PerBendSinister => climbs > 0,
    BannerPattern::PerBendSinisterInverted => climbs <= 0,
    BannerPattern::PerBendInverted => falls <= 0,
    BannerPattern::PerBend => falls > 0,
    BannerPattern::Roundel => mx * mx + my * my < 150,
    BannerPattern::Lozenge => 2 * mx + my < 26,
    BannerPattern::PerPale => x < 10,
    BannerPattern::PerFess => y < 20,
    BannerPattern::PerPaleInverted => x >= 10,
    BannerPattern::PerFessInverted => y >= 20,
    BannerPattern::Bordure => rim < 2,
    BannerPattern::BordureIndented => {
      let along = if rim == x.min(rx) { y } else { x };
      let corner = x.min(rx) < 4 && y.min(ry) < 4;
      corner || rim < 2 + 2 * (along / 3 % 2)
    }
    BannerPattern::FieldMasoned => {
      y % 4 != 3 && (x + 4 * (y / 4 % 2)) % 8 != 7
    }
    BannerPattern::Gradient => return ramp(ry),
    BannerPattern::BaseGradient => return ramp(y),
    BannerPattern::FlowerCharge
    | BannerPattern::CreeperCharge
    | BannerPattern::SkullCharge
    | BannerPattern::Thing
    | BannerPattern::Globe
    | BannerPattern::Snout
    | BannerPattern::Flow
    | BannerPattern::Guster => false,
  };
  if shown {
    u8::MAX
  } else {
    0
  }
}

/// The alpha of a gradient in its row `row`, counted from the clear end.
fn ramp(row: i32) -> u8 {
  u8::try_from(row * 255 / (HIGH - 1)).expect("a row lies on the cloth")
}

/// The picture of a pattern that is one charge in the middle of the field,
/// the leftmost column in the highest of the twelve bits; None for a
/// pattern that is drawn by its lines.
fn charge(pattern: BannerPattern) -> Option<&'static [u16; 12]> {
  match pattern {
    BannerPattern::FlowerCharge => Some(&FLOWER),
    BannerPattern::CreeperCharge => Some(&CREEPER),
    BannerPattern::SkullCharge => Some(&SKULL),
    BannerPattern::Thing => Some(&THING),
    BannerPattern::Globe => Some(&GLOBE),
    BannerPattern::Snout => Some(&SNOUT),
    BannerPattern::Flow => Some(&FLOW),
    BannerPattern::Guster => Some(&GUSTER),
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The cells of the cloth that `pattern` covers, by column and row.
  fn cells(pattern: BannerPattern) -> Vec<(i32, i32)> {
    (0..WIDE * HIGH)
      .map(|i| (i % WIDE, i / WIDE))
      .filter(|&(x, y)| cover(Some(pattern), x, y) > 0)
      .collect()
  }

  #[test]
  fn r652_every_pattern_shows_something_of_its_own_and_not_all() {
    let all: Vec<Vec<(i32, i32)>> =
      BannerPattern::ALL.into_iter().map(cells).collect();
    for (i, one) in all.iter().enumerate() {
      let pattern = BannerPattern::ALL[i];
      assert!(one.len() > 20, "{pattern:?} is {} cells", one.len());
      assert!(one.len() < 800, "{pattern:?} hides the field");
      let same = all.iter().filter(|other| *other == one).count();
      assert_eq!(same, 1, "{pattern:?} looks like another");
    }
  }

  #[test]
  fn r652_the_halves_fill_the_cloth_with_their_inverted_ones() {
    let pairs = [
      (BannerPattern::PerPale, BannerPattern::PerPaleInverted),
      (BannerPattern::PerFess, BannerPattern::PerFessInverted),
      (BannerPattern::PerBend, BannerPattern::PerBendInverted),
      (
        BannerPattern::PerBendSinister,
        BannerPattern::PerBendSinisterInverted,
      ),
    ];
    for (one, other) in pairs {
      assert_eq!(cells(one).len() + cells(other).len(), 800, "{one:?}");
      let top = cells(one).iter().filter(|(_, y)| *y < 20).count();
      let low = cells(one).iter().filter(|(_, y)| *y >= 20).count();
      assert!(top >= low, "{one:?} is the upper half, if either");
    }
  }

  #[test]
  fn r652_dexter_is_left_and_the_back_is_the_front_seen_from_behind() {
    let cloth = own_cloth(Some(BannerPattern::PaleDexter));
    assert_eq!((cloth.width(), cloth.height()), (42, 41));
    let solid = |x: u32| cloth.texel(x, 20) >> 24 == 0xFF;
    assert!(solid(1) && solid(0), "the front and its left edge");
    assert!(!solid(20) && !solid(21));
    assert!(solid(41) && !solid(22), "the back is turned round");
    let field = own_cloth(None);
    assert_eq!(field.texel(41, 0), 0, "a free corner of the net");
    assert_eq!(field.texel(40, 0) >> 24, 0xFF, "the lower edge");
  }

  #[test]
  fn r652_the_arms_of_a_plate_stay_within_its_iron() {
    let field = own_plate(None);
    let under = own_plate_under();
    assert_eq!((field.width(), field.height()), (26, 23));
    assert_eq!((under.width(), under.height()), (26, 23));
    for (x, y, shown) in
      [(1, 5, false), (2, 2, true), (11, 21, true), (12, 9, false)]
    {
      assert_eq!(field.texel(x, y) != 0, shown, "{x}, {y}");
    }
    assert_eq!(under.texel(1, 5), PLATE[0], "iron");
    assert_eq!(under.texel(20, 10), PLATE[1], "boards");
  }
}
