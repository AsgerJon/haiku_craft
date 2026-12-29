//! The form of the hull of the great End ship: how wide she is at every
//! column and layer (docs/end_ship_design.md, 19, "the form of the hull";
//! R600).
//!
//! A port of the program of the design. The functions keep its names, so
//! the two can be laid side by side. The whole form is our own (APPROX,
//! R600). The bow points east: `x` runs from the stern to the bow, `y` up
//! from the keel and `z` from port to starboard.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The length of the ship in columns: `LEN` of the program.
pub(crate) const LEN: i32 = 160;

/// The middle row of the ship: `MID` of the program.
pub(crate) const MID: i32 = 16;

/// The number of rows across the ship.
pub(crate) const ROWS: i32 = 33;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The half width of a room or a deck at column `x`; below 0 where it does
/// not reach.
pub(crate) type Half = fn(i32) -> i32;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The half width of the main deck.
pub(crate) fn hw(x: i32) -> i32 {
  if !(0..LEN).contains(&x) {
    return -1;
  }
  if x < 14 {
    return 9 + x / 2;
  }
  if x <= 104 {
    return 16;
  }
  let along = f64::from(x - 104) / 57.0;
  // The program rounds a half to the even number. No column comes nearer
  // than 0.003 to a half, so the last digit of the power does not matter.
  (16.0 * (1.0 - along.powf(1.6))).round_ties_even() as i32
}

/// The half width of the hull at layer `y`, from the keel to the deck.
pub(crate) fn half(x: i32, y: i32) -> i32 {
  let within = |lo: i32, hi: i32, width: i32| -> i32 {
    if (lo..=hi).contains(&x) {
      width
    } else {
      -1
    }
  };
  if y == 20 {
    return hw(x);
  }
  if (14..20).contains(&y) {
    return within(2, 155, hw(x) - 1);
  }
  if (11..14).contains(&y) {
    return within(4, 151, hw(x) - 2);
  }
  if (8..11).contains(&y) {
    return within(6, 147, hw(x) - 3);
  }
  let k = 7 - y;
  within(8 + k, 144 - 3 * k, hw(x) - 4 - k)
}

/// The half width of the bridge.
pub(crate) fn top5(x: i32) -> i32 {
  if (129..=135).contains(&x) {
    return 16;
  }
  if (124..=146).contains(&x) {
    return (hw(x) + 2).min(13);
  }
  -1
}

/// The half width of deck 1, `H1` of the program.
pub(crate) fn h1(x: i32) -> i32 {
  half(x, 8)
}

/// The half width of deck 2, `H2` of the program.
pub(crate) fn h2(x: i32) -> i32 {
  half(x, 14)
}

/// The half width of the forward castle, `H4` of the program.
pub(crate) fn h4(x: i32) -> i32 {
  if (100..=146).contains(&x) {
    hw(x)
  } else {
    -1
  }
}

/// The half width of the stern castle, `HS` of the program.
pub(crate) fn hs(x: i32) -> i32 {
  if (0..=22).contains(&x) {
    hw(x)
  } else {
    -1
  }
}

/// Whether the column (`x`, `z`) lies inside the form `h`.
pub(crate) fn inside(h: Half, x: i32, z: i32) -> bool {
  h(x) >= 0 && (z - MID).abs() <= h(x)
}

/// Whether the column (`x`, `z`) lies on the edge of the form `h`: inside,
/// with a neighbour outside.
pub(crate) fn rim(h: Half, x: i32, z: i32) -> bool {
  inside(h, x, z)
    && [(x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)]
      .into_iter()
      .any(|(a, b)| !inside(h, a, b))
}

/// The rows of the hull's skin at column `x` and layer `y`, port and
/// starboard.
pub(crate) fn skin(x: i32, y: i32) -> (i32, i32) {
  (MID - half(x, y), MID + half(x, y))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The half widths of the deck as the drawing of deck 3 shows them, from
  /// the stern to the bow: each width with the number of its columns.
  const DRAWN: [(i32, usize); 24] = [
    (9, 2),
    (10, 2),
    (11, 2),
    (12, 2),
    (13, 2),
    (14, 2),
    (15, 2),
    (16, 97),
    (15, 6),
    (14, 5),
    (13, 5),
    (12, 3),
    (11, 4),
    (10, 3),
    (9, 3),
    (8, 3),
    (7, 3),
    (6, 2),
    (5, 3),
    (4, 2),
    (3, 3),
    (2, 2),
    (1, 2),
    (-1, 1),
  ];

  #[test]
  fn r600_the_deck_has_the_width_of_the_drawing_in_all_160_columns() {
    let drawn: Vec<i32> = DRAWN
      .iter()
      .flat_map(|&(width, columns)| std::iter::repeat_n(width, columns))
      .collect();
    let ported: Vec<i32> = (0..=LEN).map(hw).collect();
    assert_eq!(ported, drawn);
    assert_eq!(hw(-1), -1, "nothing behind the stern");
  }

  #[test]
  fn r600_no_column_lies_near_enough_to_a_half_to_round_two_ways() {
    for x in 105..LEN {
      let along = f64::from(x - 104) / 57.0;
      let width = 16.0 * (1.0 - along.powf(1.6));
      let past = (width.fract() - 0.5).abs();
      assert!(past > 0.003, "column {x}: {width}");
    }
  }

  #[test]
  fn r600_the_hull_narrows_from_layer_to_layer_toward_the_keel() {
    assert_eq!(half(60, 20), 16);
    assert_eq!(half(60, 19), 15);
    assert_eq!(half(60, 13), 14);
    assert_eq!(half(60, 10), 13);
    assert_eq!(half(60, 7), 12);
    assert_eq!(half(60, 0), 5);
    assert_eq!(skin(60, 11), (2, 30));
    // The keel runs from column 15 to 123.
    assert_eq!((half(14, 0), half(15, 0)), (-1, 5));
    assert_eq!((half(123, 0), half(124, 0)), (2, -1));
  }
}
