//! PackFont: the glyphs of the font sheet of a resource pack, each drawn
//! into the advance of the built-in font (Spec 12.8.3, R569).
//!
//! The width of a text stays `haiku_core::text_width`, the one measure
//! that drawing and layout share: every character advances
//! `GLYPH_ADVANCE`. The layout of the screens and the chat, and the rule
//! for how much a sign line holds, live in crates that cannot see the
//! pack, and a sign line that fits must fit under every pack. So a pack
//! glyph takes the place of the built-in one inside the same advance.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::bitmap_font::GLYPH_COLUMNS;
use crate::pack_glyph::{PackGlyph, CELL_UNITS};
use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells along each side of a font sheet, 16: the sheet is a grid of
/// 16 by 16 glyphs, and the glyph of a character code lies at column
/// `code % 16` of row `code / 16` (R569).
const GRID: u32 = 16;

/// The first character code that the sheet is read for, the space.
const FIRST_CODE: u32 = 32;

/// The last character code that the sheet is read for, the tilde.
/// APPROX: the cells past it follow no code table that a document gives,
/// so those characters keep the box of the built-in font (R569).
const LAST_CODE: u32 = 126;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The font of a resource pack: its sheet and the width of each glyph of
/// printable ASCII (R569).
///
/// The width of a glyph runs from the left edge of its cell to its
/// rightmost column with a texel that is not clear. A glyph of up to
/// `GLYPH_COLUMNS` canvas units is drawn at its own size, in the middle
/// of the columns as the narrow built-in glyphs are. A wider one is
/// pressed into the columns (APPROX: no document gives the widths of the
/// glyphs, so the advance stays the built-in one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PackFont {
  /// The sheet of 16 by 16 cells.
  image: PackImage,
  /// The width and the height of one cell in texels.
  cell: (u32, u32),
  /// The width of each glyph in texels, from the space to the tilde. A
  /// cell with no texel that is not clear has width 0.
  spans: Vec<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PackFont {
  /// The font of the sheet `image`, or None when its sides are not
  /// whole multiples of 16 texels, so that it is no grid of 16 by 16
  /// cells.
  pub(crate) fn of(image: &PackImage) -> Option<PackFont> {
    let (width, height) = (image.width(), image.height());
    if !width.is_multiple_of(GRID) || !height.is_multiple_of(GRID) {
      return None;
    }
    let cell = (width / GRID, height / GRID);
    let spans = (FIRST_CODE..=LAST_CODE)
      .map(|code| span_of(image, cell, code))
      .collect();
    Some(PackFont {
      image: image.clone(),
      cell,
      spans,
    })
  }

  /// The glyph of `ch`, placed for drawing, or None when the font has
  /// none: a character outside printable ASCII, or one whose cell is
  /// clear. Such a character keeps its built-in glyph. The space is the
  /// one glyph that may be clear.
  pub(crate) fn glyph(&self, ch: char) -> Option<PackGlyph> {
    let code = u32::from(ch);
    if !(FIRST_CODE..=LAST_CODE).contains(&code) {
      return None;
    }
    let span = self.spans[(code - FIRST_CODE) as usize];
    if span == 0 && ch != ' ' {
      return None;
    }
    let columns = GLYPH_COLUMNS as u32;
    let natural = (span * CELL_UNITS).div_ceil(self.cell.0);
    let (units, texels, over) = if natural <= columns {
      (natural, self.cell.0, CELL_UNITS)
    } else {
      (columns, span, columns)
    };
    Some(PackGlyph {
      cell: ((code % GRID) * self.cell.0, (code / GRID) * self.cell.1),
      texels,
      over,
      inset: (columns - units) / 2,
      units,
      high: self.cell.1,
    })
  }

  /// The texel of the sheet at column `x` and row `y`, as 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is outside the sheet.
  pub(crate) fn texel(&self, x: u32, y: u32) -> u32 {
    self.image.texel(x, y)
  }
}

/// The width in texels of the glyph of `code` in the sheet `image` of
/// cells of `cell` texels: one more than its rightmost column with a
/// texel that is not clear, or 0 when the whole cell is clear.
fn span_of(image: &PackImage, cell: (u32, u32), code: u32) -> u32 {
  let (left, top) = ((code % GRID) * cell.0, (code / GRID) * cell.1);
  let solid = |x: u32| {
    (0..cell.1).any(|y| image.texel(left + x, top + y) >> 24 != 0)
  };
  (0..cell.0).rev().find(|&x| solid(x)).map_or(0, |x| x + 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// An opaque white texel.
  const INK: u32 = 0xFF_FF_FF_FF;

  /// A font sheet with cells of `cell` texels, in which the cell of each
  /// character of `glyphs` is solid over its first `(columns, rows)`
  /// texels.
  fn sheet(cell: u32, glyphs: &[(char, u32, u32)]) -> PackImage {
    let side = cell * GRID;
    let mut texels = vec![0_u32; (side * side) as usize];
    for &(ch, columns, rows) in glyphs {
      let code = u32::from(ch);
      let (left, top) = ((code % GRID) * cell, (code / GRID) * cell);
      for y in top..top + rows {
        for x in left..left + columns {
          texels[(y * side + x) as usize] = INK;
        }
      }
    }
    PackImage::new(side, side, texels)
  }

  #[test]
  fn r569_the_width_of_a_glyph_ends_at_its_rightmost_solid_column() {
    // Faithful's cells: 16 texels for 8 units. A capital is 10 texels
    // wide, an i is 2, an l is 4.
    let image = sheet(16, &[('A', 10, 14), ('i', 2, 14), ('l', 4, 14)]);
    let font = PackFont::of(&image).expect("a grid of 16 by 16 cells");
    let a = font.glyph('A').expect("the sheet has an A");
    assert_eq!((a.units, a.inset), (5, 0));
    assert_eq!(a.cell, (16, 64), "column 1 of row 4");
    assert_eq!((a.texels, a.over, a.high), (16, CELL_UNITS, 16));
    let i = font.glyph('i').expect("the sheet has an i");
    assert_eq!((i.units, i.inset), (1, 2), "one column, in the middle");
    let l = font.glyph('l').expect("the sheet has an l");
    assert_eq!((l.units, l.inset), (2, 1));
  }

  #[test]
  fn r569_a_glyph_wider_than_the_columns_is_pressed_into_them() {
    // Faithful's at sign is 12 texels wide, 6 units.
    let image = sheet(16, &[('@', 12, 16)]);
    let font = PackFont::of(&image).expect("a grid of 16 by 16 cells");
    let at = font.glyph('@').expect("the sheet has an at sign");
    assert_eq!((at.units, at.inset), (5, 0));
    assert_eq!((at.texels, at.over), (12, 5));
    // The last pixel of the box still lies inside the glyph.
    assert_eq!(at.column(4, 1), at.cell.0 + 10);
  }

  #[test]
  fn r569_a_width_between_two_units_takes_the_larger() {
    // Faithful's 1 ends at texel 9 of 16: four and a half units.
    let image = sheet(16, &[('1', 9, 14)]);
    let font = PackFont::of(&image).expect("a grid of 16 by 16 cells");
    let one = font.glyph('1').expect("the sheet has a 1");
    assert_eq!((one.units, one.inset), (5, 0));
  }

  #[test]
  fn r569_a_clear_cell_and_a_code_past_the_tilde_have_no_glyph() {
    let image = sheet(8, &[('A', 5, 7), ('\u{e9}', 5, 7)]);
    let font = PackFont::of(&image).expect("a grid of 16 by 16 cells");
    assert!(font.glyph('A').is_some());
    assert!(font.glyph('B').is_none(), "the cell of B is clear");
    assert!(font.glyph('\u{e9}').is_none(), "233 is past the tilde");
    assert!(font.glyph('\u{65e5}').is_none());
    let space = font.glyph(' ').expect("the space is a glyph");
    assert_eq!(space.units, 0, "a clear space draws nothing");
  }

  #[test]
  fn r569_a_sheet_that_is_no_grid_of_16_cells_is_no_font() {
    let odd = PackImage::new(100, 128, vec![0; 100 * 128]);
    assert!(PackFont::of(&odd).is_none());
    let tall = PackImage::new(128, 256, vec![0; 128 * 256]);
    let font = PackFont::of(&tall).expect("cells of 8 by 16 texels");
    assert_eq!(font.cell, (8, 16));
  }

  #[test]
  fn r569_a_font_reads_the_texels_of_its_sheet() {
    let image = sheet(8, &[('A', 5, 7)]);
    let font = PackFont::of(&image).expect("a grid of 16 by 16 cells");
    // A is code 65: column 1 of row 4, so its cell starts at (8, 32).
    assert_eq!(font.texel(8, 32), INK);
    assert_eq!(font.texel(13, 32), 0);
    assert_eq!(font.texel(8, 39), 0, "the eighth row of the cell");
  }
}
