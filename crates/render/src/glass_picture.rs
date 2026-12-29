//! GlassPicture: which of the 47 pictures a face of joined glass shows
//! (R615).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of pictures that joined glass has: one for every way in which
/// the frame can go round a face.
pub(crate) const GLASS_PICTURES: usize = 47;

/// The cells round a face that its picture depends on.
pub(crate) const NEIGHBOURS: usize = 8;

/// The top side of a picture, as the viewer sees it, has the frame.
const T: u8 = 1;

/// The bottom side has the frame.
const B: u8 = 1 << 1;

/// The left side has the frame.
const L: u8 = 1 << 2;

/// The right side has the frame.
const R: u8 = 1 << 3;

/// The top left corner has a dot: the frame of the glass beside and above
/// it meets there.
const TL: u8 = 1 << 4;

/// The top right corner has a dot.
const TR: u8 = 1 << 5;

/// The bottom left corner has a dot.
const BL: u8 = 1 << 6;

/// The bottom right corner has a dot.
const BR: u8 = 1 << 7;

/// The sides, in the order in which `GlassPicture` takes and gives them.
const SIDES: [u8; 4] = [T, B, L, R];

/// The corners, in the order in which `GlassPicture` takes and gives them,
/// each with the two sides beside it.
const CORNERS: [(u8, u8); 4] =
  [(TL, T | L), (TR, T | R), (BL, B | L), (BR, B | R)];

/// What each picture shows, by the number of its file in a resource pack
/// (`<number>.png`). Read off the 47 files of each of the 18 kinds of glass
/// of the Faithful pack, which all agree.
const SHOWN: [u8; GLASS_PICTURES] = [
  T | B | L | R,     // 0
  T | B | L,         // 1
  T | B,             // 2
  T | B | R,         // 3
  T | L | BR,        // 4
  T | R | BL,        // 5
  L | TR | BR,       // 6
  T | BL | BR,       // 7
  TL | BL | BR,      // 8
  TL | TR | BL,      // 9
  TR | BR,           // 10
  BL | BR,           // 11
  T | L | R,         // 12
  T | L,             // 13
  T,                 // 14
  T | R,             // 15
  B | L | TR,        // 16
  B | R | TL,        // 17
  B | TL | TR,       // 18
  R | TL | BL,       // 19
  TR | BL | BR,      // 20
  TL | TR | BR,      // 21
  TL | TR,           // 22
  TL | BL,           // 23
  L | R,             // 24
  L,                 // 25
  0,                 // 26
  R,                 // 27
  L | TR,            // 28
  T | BR,            // 29
  L | BR,            // 30
  T | BL,            // 31
  BR,                // 32
  BL,                // 33
  TL | BR,           // 34
  TR | BL,           // 35
  B | L | R,         // 36
  B | L,             // 37
  B,                 // 38
  B | R,             // 39
  B | TL,            // 40
  R | BL,            // 41
  B | TR,            // 42
  R | TL,            // 43
  TR,                // 44
  TL,                // 45
  TL | TR | BL | BR, // 46
];

/// Stands in `NUMBERS` for what no picture shows.
const NO_PICTURE: u8 = u8::MAX;

/// The number of the picture that shows the parts of the index, the inverse
/// of `SHOWN`.
const NUMBERS: [u8; 256] = {
  let mut numbers = [NO_PICTURE; 256];
  let mut number = 0;
  while number < GLASS_PICTURES {
    numbers[SHOWN[number] as usize] = number as u8;
    number += 1;
  }
  numbers
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The parts of the frame that a face of glass shows: the sides at which its
/// window ends, and a dot in each corner whose two sides are open while the
/// glass across the corner is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlassPicture(u8);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GlassPicture {
  /// The picture of a face whose window goes on, or not, in the eight cells
  /// round it, as the viewer sees them: above, below, left, right, and then
  /// above left, above right, below left, below right.
  pub(crate) fn of(joined: [bool; NEIGHBOURS]) -> GlassPicture {
    let mut shown = 0;
    for (side, on) in SIDES.into_iter().zip(joined) {
      if !on {
        shown |= side;
      }
    }
    let across = joined.into_iter().skip(SIDES.len());
    for ((corner, beside), on) in CORNERS.into_iter().zip(across) {
      if !on && shown & beside == 0 {
        shown |= corner;
      }
    }
    GlassPicture(shown)
  }

  /// The picture with the number `number`.
  ///
  /// # Panics
  ///
  /// When `number` is `GLASS_PICTURES` or more.
  pub(crate) fn numbered(number: usize) -> GlassPicture {
    GlassPicture(SHOWN[number])
  }

  /// The number of this picture, from 0 to `GLASS_PICTURES - 1`.
  ///
  /// # Panics
  ///
  /// When no picture shows these parts, which `of` never gives.
  pub(crate) fn number(self) -> usize {
    let number = NUMBERS[usize::from(self.0)];
    assert!(number != NO_PICTURE, "{self:?} is no picture of glass");
    usize::from(number)
  }

  /// Whether the frame shows at the top, the bottom, the left and the right.
  pub(crate) fn framed(self) -> [bool; 4] {
    SIDES.map(|side| self.0 & side != 0)
  }

  /// Whether a dot shows in the top left, the top right, the bottom left and
  /// the bottom right corner.
  pub(crate) fn dotted(self) -> [bool; 4] {
    CORNERS.map(|(corner, _)| self.0 & corner != 0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::BTreeSet;

  /// The eight answers that the bits of `n` stand for.
  fn answers(n: usize) -> [bool; NEIGHBOURS] {
    std::array::from_fn(|place| n & (1 << place) != 0)
  }

  #[test]
  fn r615_the_table_has_every_case_once() {
    let listed: BTreeSet<u8> = SHOWN.into_iter().collect();
    assert_eq!(listed.len(), GLASS_PICTURES, "no picture is there twice");
    let cases: BTreeSet<u8> =
      (0..256).map(|n| GlassPicture::of(answers(n)).0).collect();
    assert_eq!(cases, listed, "each case has its picture");
    for number in 0..GLASS_PICTURES {
      assert_eq!(GlassPicture::numbered(number).number(), number);
    }
  }

  #[test]
  fn r615_a_picture_has_the_frame_where_the_window_ends() {
    let number = |joined: [u8; NEIGHBOURS]| {
      GlassPicture::of(joined.map(|on| on == 1)).number()
    };
    assert_eq!(number([0; NEIGHBOURS]), 0, "a lone block");
    assert_eq!(number([1; NEIGHBOURS]), 26, "the middle of a window");
    // Glass to the right and below, and none across the corner between.
    assert_eq!(number([0, 1, 0, 1, 0, 0, 0, 0]), 4);
    assert_eq!(number([0, 1, 0, 1, 0, 0, 0, 1]), 13);
    // The glass across a corner counts for nothing beside a framed side.
    assert_eq!(number([0, 1, 0, 1, 1, 1, 1, 1]), 13);
    assert_eq!(number([1, 1, 1, 1, 0, 0, 0, 0]), 46);
    assert_eq!(number([1, 1, 1, 1, 0, 1, 1, 1]), 45);
  }

  #[test]
  fn r615_a_picture_names_its_sides_and_its_dots() {
    let picture = GlassPicture::numbered(16);
    assert_eq!(picture.framed(), [false, true, true, false]);
    assert_eq!(picture.dotted(), [false, true, false, false]);
  }
}
