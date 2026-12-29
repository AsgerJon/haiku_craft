//! TallyTiles: the pictures of the gates before the challenge rooms, cut
//! into tiles for the texture sheet (docs/challenge_gates_design.md, 10;
//! R696).
//!
//! A part is cut from its left top corner on. Each piece gives a tile for
//! its dull picture, and one more for each look in which something of it
//! shines, clear where nothing does. They come after all other tiles, as a
//! block has too few roles for them, and the painted tile is the last.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::TALLY_LEVELS;

use crate::tally_art::tally_art;
use crate::tally_ink::TallyInk;
use crate::tally_look::TallyLook;
use crate::tally_paint::tally_paint;
use crate::tally_part::TallyPart;
use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many tiles the gates have in the texture sheet: 273 dull ones, 371
/// that shine and the painted one (`TallyTiles::make` holds to it).
pub(crate) const TALLY_TILES: usize = 645;

/// The number of the painted tile among them (`tally_paint.rs`).
pub(crate) const PAINT_TILE: u32 = TALLY_TILES as u32 - 1;

/// The side of a tile in texels.
const SIDE: usize = TILE_SIDE as usize;

/// The layers of a piece, in the order of `Layers`.
const LAYERS: [Option<TallyLook>; 4] = [
  None,
  Some(TallyLook::Rest),
  Some(TallyLook::Calm),
  Some(TallyLook::Wave),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The numbers of the tiles of one piece of a part: that of its dull picture
/// and those of its looks, each None where the tile would be clear.
pub(crate) type Layers = [Option<u32>; 4];

/// All tiles of the five gates.
#[derive(Debug)]
pub(crate) struct TallyTiles {
  /// The texels of each tile, 0xAARRGGBB, in the order of their numbers.
  pub(crate) pictures: Vec<Vec<u32>>,
  /// For each gate and each of its parts the tiles of the pieces, row by
  /// row.
  pub(crate) numbers: Vec<Vec<Vec<Layers>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyTiles {
  /// Cuts the art of all five gates into tiles.
  ///
  /// # Panics
  ///
  /// When they are not `TALLY_TILES`, which is when the art was changed.
  pub(crate) fn make() -> TallyTiles {
    let mut pictures: Vec<Vec<u32>> = Vec::with_capacity(TALLY_TILES);
    let mut numbers: Vec<Vec<Vec<Layers>>> = Vec::new();
    for level in (1_u8..).take(TALLY_LEVELS) {
      let art = tally_art(level);
      let mut parts = Vec::with_capacity(art.parts.len());
      for part in &art.parts {
        parts.push(cut_up(part, &art.inks, &mut pictures));
      }
      numbers.push(parts);
    }
    pictures.push(tally_paint());
    assert_eq!(
      pictures.len(),
      TALLY_TILES,
      "TALLY_TILES has to be the number of tiles that the art gives"
    );
    TallyTiles { pictures, numbers }
  }
}

/// Cuts `part` into tiles, adds them to `pictures`, and gives the numbers of
/// each piece, row by row.
fn cut_up(
  part: &TallyPart,
  inks: &[TallyInk],
  pictures: &mut Vec<Vec<u32>>,
) -> Vec<Layers> {
  let mut out = Vec::new();
  for top in (0..part.high).step_by(SIDE) {
    for left in (0..part.wide).step_by(SIDE) {
      let mut layers: Layers = [None; 4];
      for (number, look) in layers.iter_mut().zip(LAYERS) {
        let picture = piece(part, inks, (left, top), look);
        if picture.iter().any(|&texel| texel != 0) {
          *number = Some(pictures.len() as u32);
          pictures.push(picture);
        }
      }
      out.push(layers);
    }
  }
  out
}

/// The tile of `part` whose left top texel is at `from` in its picture, on
/// the layer `look`.
fn piece(
  part: &TallyPart,
  inks: &[TallyInk],
  from: (usize, usize),
  look: Option<TallyLook>,
) -> Vec<u32> {
  let texel = |at: usize| {
    let column = (from.0 + at % SIDE) as i32;
    let row = (from.1 + at / SIDE) as i32;
    part.ink(column, row).map_or(0, |ink| inks[ink].texel(look))
  };
  (0..SIDE * SIDE).map(texel).collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_the_tiles_of_the_gates_are_counted() {
    let tiles = TallyTiles::make();
    let pieces = || tiles.numbers.iter().flatten().flatten();
    let dull = pieces().filter(|layers| layers[0].is_some()).count();
    let shine = pieces().flat_map(|layers| &layers[1..]);
    let shine = shine.filter(|number| number.is_some()).count();
    assert_eq!((dull, shine), (273, 371), "as in section 10 of the design");
    assert_eq!(dull + shine + 1, TALLY_TILES);
    // Each number is there once, in its order, and the painted one is last.
    let numbers: Vec<u32> = pieces().flatten().flatten().copied().collect();
    assert!(numbers.iter().copied().eq(0..PAINT_TILE));
  }

  #[test]
  fn r696_what_shines_lies_over_the_very_texels_of_its_picture() {
    let tiles = TallyTiles::make();
    for layers in tiles.numbers.iter().flatten().flatten() {
      let Some(dull) = layers[0] else {
        assert_eq!(layers, &[None; 4], "nothing shines where nothing is");
        continue;
      };
      let dull = &tiles.pictures[dull as usize];
      for &number in layers[1..].iter().flatten() {
        let shine = &tiles.pictures[number as usize];
        let holds = |(over, under): (&u32, &u32)| *over == 0 || *under != 0;
        assert!(shine.iter().zip(dull).all(holds), "tile {number}");
        let whole = |texel: &u32| [0, 0xFF].contains(&(texel >> 24));
        assert!(shine.iter().all(whole), "no veil in tile {number}");
      }
    }
  }
}
