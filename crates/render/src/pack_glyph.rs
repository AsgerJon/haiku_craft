//! PackGlyph: where one glyph of a pack font lies in its sheet, and the
//! box of the built-in advance that it is drawn into (Spec 12.8.3, R569).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The canvas units that one cell of a font sheet stands for, across and
/// down, 8. APPROX: no document gives the size of a cell. Faithful's
/// cells are 16 texels at its 2 texels to a unit, and its capitals are 7
/// units high in them, as the built-in glyphs are, with one more row
/// under the line for the tails of g, j, p, q and y (R569).
pub(crate) const CELL_UNITS: u32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One glyph of a pack font, placed for drawing (R569).
///
/// The box of the glyph is `units` canvas units wide and `CELL_UNITS`
/// high at text scale 1. It starts `inset` units right of the start of
/// the glyph's advance, at the top of the line. Across, `over` canvas
/// units show `texels` texels of the sheet; down, `CELL_UNITS` units
/// show `high` texels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PackGlyph {
  /// The left column and the top row of the glyph's cell in the sheet,
  /// in texels.
  pub(crate) cell: (u32, u32),
  /// The texels across the sheet that `over` canvas units show.
  pub(crate) texels: u32,
  /// The canvas units that show `texels` texels across the sheet.
  pub(crate) over: u32,
  /// The canvas units from the start of the advance to the box.
  pub(crate) inset: u32,
  /// The width of the box in canvas units.
  pub(crate) units: u32,
  /// The height of a cell of the sheet in texels.
  pub(crate) high: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PackGlyph {
  /// The column of the sheet that pixel `pixel` of the box shows, from
  /// its left, with `zoom` pixels to a canvas unit of the glyph. A pixel
  /// takes the texel under its centre.
  pub(crate) fn column(&self, pixel: u32, zoom: u32) -> u32 {
    let at = u64::from(2 * pixel + 1) * u64::from(self.texels);
    let span = 2 * u64::from(self.over) * u64::from(zoom);
    self.cell.0 + (at / span) as u32
  }

  /// The row of the sheet that pixel `pixel` of the box shows, from its
  /// top, with `zoom` pixels to a canvas unit of the glyph.
  pub(crate) fn row(&self, pixel: u32, zoom: u32) -> u32 {
    let at = u64::from(2 * pixel + 1) * u64::from(self.high);
    let span = 2 * u64::from(CELL_UNITS) * u64::from(zoom);
    self.cell.1 + (at / span) as u32
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A glyph of five units in a cell of 16 texels at (32, 64): Faithful's
  /// capital letters.
  fn capital() -> PackGlyph {
    PackGlyph {
      cell: (32, 64),
      texels: 16,
      over: CELL_UNITS,
      inset: 0,
      units: 5,
      high: 16,
    }
  }

  #[test]
  fn r569_at_two_pixels_to_a_unit_each_texel_of_the_cell_is_one_pixel() {
    let glyph = capital();
    let columns: Vec<u32> = (0..10).map(|p| glyph.column(p, 2)).collect();
    assert_eq!(columns, (32..42).collect::<Vec<u32>>());
    let rows: Vec<u32> = (0..16).map(|p| glyph.row(p, 2)).collect();
    assert_eq!(rows, (64..80).collect::<Vec<u32>>());
  }

  #[test]
  fn r569_at_one_pixel_to_a_unit_a_pixel_takes_the_second_texel() {
    let glyph = capital();
    assert_eq!(glyph.column(0, 1), 33);
    assert_eq!(glyph.column(4, 1), 41);
    assert_eq!(glyph.row(0, 1), 65);
    assert_eq!(glyph.row(7, 1), 79);
  }

  #[test]
  fn r569_a_wide_glyph_is_pressed_into_the_five_columns() {
    // Six texels of a sheet with one texel to a unit, over five units.
    let glyph = PackGlyph {
      cell: (0, 0),
      texels: 6,
      over: 5,
      inset: 0,
      units: 5,
      high: 8,
    };
    let columns: Vec<u32> = (0..5).map(|p| glyph.column(p, 1)).collect();
    assert_eq!(columns, vec![0, 1, 3, 4, 5]);
  }
}
