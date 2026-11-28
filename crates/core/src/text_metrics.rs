//! Text metrics of the built-in bitmap font, shared by render and
//! game: glyph advance and text width in canvas units (Spec 12.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Horizontal advance of one glyph at scale 1, in canvas units.
///
/// Architecture section 8: the built-in 5 by 7 ASCII bitmap font has
/// advance 6, one glyph plus one column of spacing (APPROX; the spec
/// gives no font metrics).
pub const GLYPH_ADVANCE: i32 = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The width of `text` in canvas units at scale 1.
///
/// Every character advances `GLYPH_ADVANCE`, including characters
/// without a glyph, which draw as a box (architecture section 8).
///
/// # Panics
///
/// When the width exceeds `i32`.
pub fn text_width(text: &str) -> i32 {
  let glyphs = i32::try_from(text.chars().count())
    .expect("text has more characters than i32 holds");
  glyphs
    .checked_mul(GLYPH_ADVANCE)
    .expect("text width exceeds i32")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_8_3_each_glyph_advances_6_units() {
    assert_eq!(GLYPH_ADVANCE, 6);
    assert_eq!(text_width(""), 0);
    assert_eq!(text_width("a"), 6);
    assert_eq!(text_width("New World"), 54);
  }

  #[test]
  fn spec_12_8_3_unknown_glyphs_count_once_each() {
    assert_eq!(text_width("\u{e9}t\u{e9}"), 18);
    assert_eq!(text_width("\u{65e5}\u{672c}"), 12);
  }
}
