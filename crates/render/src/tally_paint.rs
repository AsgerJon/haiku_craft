//! The painted tile of the gates before the challenge rooms: the colours of
//! all that is no part of the art but is drawn by numbers, which are the
//! chain of gate 1, the bubbles of gate 4 and the light in the cut of gate 5
//! (docs/challenge_gates_design.md, 4; R696). It is the last tile of the
//! gates in the sheet (`tally_tiles.rs`).
//!
//! Each colour covers whole squares of four texels, so the smaller sheets
//! that far faces are read from hold it unmixed (`gpu_atlas.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A link of the chain: a ring of 3 by 5 texels with a hole, each painted
/// four wide. As all spots here it is left, top, right and bottom in the
/// tile.
pub(crate) const LINK_SPOT: [f32; 4] = [0.0, 0.0, 12.0, 20.0];

/// The plane in the cut, from its edge on the side of the arena to the other
/// one: awake, and while a fight runs.
pub(crate) const CUT_SPOTS: [[f32; 4]; 2] =
  [[12.0, 0.0, 32.0, 4.0], [12.0, 4.0, 32.0, 8.0]];

/// The colour of its edges and of the strips before it, awake and while a
/// fight runs.
pub(crate) const RIM_SPOTS: [[f32; 4]; 2] =
  [[13.0, 1.0, 19.0, 3.0], [13.0, 5.0, 19.0, 7.0]];

/// A bubble, awake and while a fight runs.
pub(crate) const BUBBLE_SPOTS: [[f32; 4]; 2] =
  [[13.0, 9.0, 15.0, 11.0], [17.0, 9.0, 19.0, 11.0]];

/// The sheet of light in the cut, from one rim to the other.
pub(crate) const SHEET_SPOT: [f32; 4] = [20.0, 8.0, 32.0, 24.0];

/// The two colours of the iron of the chain (own art, R696).
const IRON: [u32; 2] = [0x96_8E_84, 0x5C_50_46];

/// The colour at the edges of the cut and the one in its middle, awake and
/// while a fight runs (own art, R696).
const CUT_INKS: [[u32; 2]; 2] =
  [[0xFF_FC_E8, 0xFF_CE_60], [0xFF_96_5A, 0xE8_3C_1A]];

/// The colour of a bubble, awake and while a fight runs (own art, R696).
const BUBBLE_INKS: [u32; 2] = [0xF4_FF_FF, 0xFF_AA_78];

/// The colours of the sheet of light, at its rims and in its middle (own
/// art, R696).
const SHEET_INKS: [Rgb; 2] =
  [Rgb::from_hex(0xFF_D6_78), Rgb::from_hex(0xFF_FF_FF)];

/// The rows from a rim of the sheet of light to its middle.
const SHEET_HALF: f32 = 8.0;

/// The alpha of a texel that is there.
const OPAQUE: u32 = 0xFF00_0000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The texels of the painted tile, 0xAARRGGBB, row by row.
pub(crate) fn tally_paint() -> Vec<u32> {
  (0..TILE_SIDE * TILE_SIDE)
    .map(|at| match paint_at(at % TILE_SIDE, at / TILE_SIDE) {
      Some(rgb) => OPAQUE | rgb,
      None => 0,
    })
    .collect()
}

/// The colour at `x` and `y` of the painted tile, or None where it is clear.
fn paint_at(x: u32, y: u32) -> Option<u32> {
  match (x, y) {
    (0..=11, 0..=19) => match (x / 4, y / 4) {
      (1, 1..=3) => None,
      (2, _) | (_, 4) => Some(IRON[1]),
      _ => Some(IRON[0]),
    },
    (12..=31, 0..=7) => {
      let [rim, middle] = CUT_INKS[(y / 4) as usize];
      // Five bands lie side by side, two texels of the gate each.
      Some(if (x - 12) / 4 == 2 { middle } else { rim })
    }
    (12..=19, 8..=11) => Some(BUBBLE_INKS[((x - 12) / 4) as usize]),
    (20..=31, 8..=23) => {
      let off = (y as f32 - 8.0 + 0.5 - SHEET_HALF).abs();
      let [rim, middle] = SHEET_INKS;
      Some(rim.lerp(middle, 1.0 - off / SHEET_HALF).to_u32())
    }
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The colours of the texels of `spot`, each once.
  fn colours_in(spot: [f32; 4]) -> Vec<u32> {
    let tile = tally_paint();
    let [left, top, right, bottom] = spot.map(|side| side as usize);
    let mut out: Vec<u32> = (top..bottom)
      .flat_map(|y| (left..right).map(move |x| (x, y)))
      .map(|(x, y)| tile[y * TILE_SIDE as usize + x])
      .collect();
    out.sort_unstable();
    out.dedup();
    out
  }

  #[test]
  fn r696_every_spot_of_the_painted_tile_has_its_colours() {
    let solid = |rgb: u32| vec![OPAQUE | rgb];
    for way in 0..2 {
      assert_eq!(colours_in(RIM_SPOTS[way]), solid(CUT_INKS[way][0]));
      assert_eq!(colours_in(BUBBLE_SPOTS[way]), solid(BUBBLE_INKS[way]));
      assert_eq!(colours_in(CUT_SPOTS[way]).len(), 2, "rim and middle");
    }
    assert_eq!(colours_in(LINK_SPOT).len(), 3, "two irons and a hole");
    let sheet = colours_in(SHEET_SPOT);
    assert_eq!(sheet.len(), 8, "the same from both rims");
    assert!(sheet.iter().all(|texel| texel >> 24 == 0xFF));
  }

  #[test]
  fn r696_a_square_of_four_of_the_painted_tile_has_one_colour() {
    // But for the sheet of light, which is a ramp, and its colours may mix.
    let tile = tally_paint();
    let side = TILE_SIDE as usize;
    for (at, texel) in tile.iter().enumerate() {
      let (x, y) = (at % side, at / side);
      if x >= 20 && (8..24).contains(&y) {
        continue;
      }
      let first = tile[y / 4 * 4 * side + x / 4 * 4];
      assert_eq!(*texel, first, "{x}, {y}");
    }
  }
}
