//! SignText: the four lines on each side of a sign (Spec 4.4.5 (L1667),
//! 12.6.2 (L5638 to L5640); R424).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ContentCodec, DecodeContext};
use haiku_core::{
  text_width, BinReader, BinWriter, CodecError, GLYPH_ADVANCE,
};

use crate::SignSide;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lines on each side of a sign (Spec 12.6.2, L5638).
pub const SIGN_LINES: usize = 4;

/// Rendered width one line may hold, in canvas units (Spec 12.6.2,
/// L5639). Text is measured with `haiku_core::text_width`.
pub const SIGN_LINE_UNITS: i32 = 90;

/// Most bytes one line takes on disk: at most `SIGN_LINE_UNITS` over
/// `GLYPH_ADVANCE` glyphs, each up to 4 UTF-8 bytes (R424).
const LINE_BYTES: usize = 4 * (SIGN_LINE_UNITS / GLYPH_ADVANCE) as usize;

/// Field name for a line that is too wide, in a decoding error (R424).
const LINE_FIELD: &str = "sign line";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The text of a sign: four lines on the front and four on the back
/// (Spec 4.4.5, L1667; 12.6.2, L5638 to L5640; R424).
///
/// A line never gets wider than `SIGN_LINE_UNITS`: `set_line` refuses it
/// with a panic, and `push_char` refuses the one character that would
/// pass the limit. An empty line is the default.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignText {
  front: [String; SIGN_LINES],
  back: [String; SIGN_LINES],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SignText {
  /// Whether `text` fits on one line: its width is at most
  /// `SIGN_LINE_UNITS` (L5639).
  pub fn fits(text: &str) -> bool {
    text_width(text) <= SIGN_LINE_UNITS
  }

  /// The four lines of `side`, from the top line down.
  pub fn lines(&self, side: SignSide) -> &[String; SIGN_LINES] {
    match side {
      SignSide::Front => &self.front,
      SignSide::Back => &self.back,
    }
  }

  /// The line `index` of `side`, from 0 at the top to 3 at the bottom.
  ///
  /// # Panics
  ///
  /// When `index` is `SIGN_LINES` or more (L5638).
  pub fn line(&self, side: SignSide, index: usize) -> &str {
    assert!(index < SIGN_LINES, "a sign has {SIGN_LINES} lines (L5638)");
    &self.lines(side)[index]
  }

  /// Sets line `index` of `side` to `text`.
  ///
  /// # Panics
  ///
  /// When `index` is `SIGN_LINES` or more (L5638), or when `text` is
  /// wider than `SIGN_LINE_UNITS` (L5639).
  pub fn set_line(&mut self, side: SignSide, index: usize, text: &str) {
    assert!(index < SIGN_LINES, "a sign has {SIGN_LINES} lines (L5638)");
    assert!(
      Self::fits(text),
      "a sign line is {SIGN_LINE_UNITS} units wide at most (L5639)"
    );
    self.lines_mut(side)[index] = text.to_string();
  }

  /// Appends `c` to line `index` of `side`. Returns false, and changes
  /// nothing, when the line would then be wider than `SIGN_LINE_UNITS`
  /// (L5639), so the typing stops at the limit.
  ///
  /// # Panics
  ///
  /// When `index` is `SIGN_LINES` or more (L5638).
  pub fn push_char(
    &mut self,
    side: SignSide,
    index: usize,
    c: char,
  ) -> bool {
    assert!(index < SIGN_LINES, "a sign has {SIGN_LINES} lines (L5638)");
    let mut next = self.lines(side)[index].clone();
    next.push(c);
    if !Self::fits(&next) {
      return false;
    }
    self.lines_mut(side)[index] = next;
    true
  }

  /// Removes the last character of line `index` of `side`. Returns false
  /// when the line is already empty.
  ///
  /// # Panics
  ///
  /// When `index` is `SIGN_LINES` or more (L5638).
  pub fn pop_char(&mut self, side: SignSide, index: usize) -> bool {
    assert!(index < SIGN_LINES, "a sign has {SIGN_LINES} lines (L5638)");
    self.lines_mut(side)[index].pop().is_some()
  }

  /// The four lines of `side`, for writing.
  fn lines_mut(&mut self, side: SignSide) -> &mut [String; SIGN_LINES] {
    match side {
      SignSide::Front => &mut self.front,
      SignSide::Back => &mut self.back,
    }
  }
}

impl ContentCodec for SignText {
  /// The front lines, then the back lines, each a length-prefixed string
  /// (R424).
  fn encode(&self, w: &mut BinWriter, _content: &Content) {
    for side in [SignSide::Front, SignSide::Back] {
      for line in self.lines(side) {
        w.str(line);
      }
    }
  }

  /// Reads the eight lines in the order `encode` wrote them. A line wider
  /// than `SIGN_LINE_UNITS` is refused, since no screen could have typed
  /// it (R424).
  fn decode(
    r: &mut BinReader<'_>,
    _ctx: &mut DecodeContext,
  ) -> Result<SignText, CodecError> {
    let mut text = SignText::default();
    for side in [SignSide::Front, SignSide::Back] {
      for slot in text.lines_mut(side).iter_mut() {
        let line = r.str(LINE_BYTES)?;
        if !SignText::fits(line) {
          return Err(CodecError::InvalidValue {
            what: LINE_FIELD,
            value: line.chars().count() as u64,
          });
        }
        *slot = line.to_string();
      }
    }
    Ok(text)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn round_trip(text: &SignText) -> SignText {
    let c = Content::get();
    let mut w = BinWriter::new();
    text.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let out = SignText::decode(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    out
  }

  #[test]
  fn r424_a_sign_stores_four_lines_on_each_side() {
    let mut text = SignText::default();
    for (i, word) in ["one", "two", "three", "four"].iter().enumerate() {
      text.set_line(SignSide::Front, i, word);
      text.set_line(SignSide::Back, i, &word.to_uppercase());
    }
    assert_eq!(text.line(SignSide::Front, 2), "three");
    assert_eq!(text.line(SignSide::Back, 3), "FOUR");
    assert_eq!(text.lines(SignSide::Front).len(), 4, "L5638");
  }

  #[test]
  fn r424_the_default_sign_has_eight_empty_lines() {
    let text = SignText::default();
    for side in [SignSide::Front, SignSide::Back] {
      for i in 0..SIGN_LINES {
        assert_eq!(text.line(side, i), "");
      }
    }
  }

  #[test]
  fn r424_a_line_holds_fifteen_glyphs_and_no_more() {
    assert_eq!(SIGN_LINE_UNITS, 90, "L5639");
    assert!(SignText::fits(&"x".repeat(15)), "15 glyphs are 90 units");
    assert!(!SignText::fits(&"x".repeat(16)), "16 glyphs are 96 units");
    let mut text = SignText::default();
    for _ in 0..15 {
      assert!(text.push_char(SignSide::Front, 0, 'x'));
    }
    assert!(!text.push_char(SignSide::Front, 0, 'x'), "refused at 90");
    assert_eq!(text.line(SignSide::Front, 0).chars().count(), 15);
  }

  #[test]
  fn r424_backspace_removes_the_last_glyph() {
    let mut text = SignText::default();
    text.set_line(SignSide::Back, 1, "ab");
    assert!(text.pop_char(SignSide::Back, 1));
    assert_eq!(text.line(SignSide::Back, 1), "a");
    assert!(text.pop_char(SignSide::Back, 1));
    assert!(!text.pop_char(SignSide::Back, 1), "an empty line");
  }

  #[test]
  fn r424_the_front_and_the_back_are_separate() {
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, "front");
    assert_eq!(text.line(SignSide::Back, 0), "");
    assert!(text.pop_char(SignSide::Front, 0));
    assert_eq!(text.line(SignSide::Front, 0), "fron");
  }

  #[test]
  #[should_panic(expected = "a sign line is 90 units wide")]
  fn r424_set_line_refuses_a_line_wider_than_90_units() {
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, &"x".repeat(16));
  }

  #[test]
  #[should_panic(expected = "a sign has 4 lines")]
  fn r424_there_is_no_fifth_line() {
    let text = SignText::default();
    assert_eq!(text.line(SignSide::Front, SIGN_LINES), "");
  }

  #[test]
  fn r424_text_round_trips_through_its_codec() {
    let mut text = SignText::default();
    text.set_line(SignSide::Front, 0, "Spawn");
    text.set_line(SignSide::Front, 3, "north 12");
    text.set_line(SignSide::Back, 1, "\u{65e5}\u{672c}");
    assert_eq!(round_trip(&text), text);
  }

  #[test]
  fn r424_decoding_refuses_a_line_wider_than_90_units() {
    let c = Content::get();
    let mut w = BinWriter::new();
    w.str(&"x".repeat(16));
    for _ in 1..(2 * SIGN_LINES) {
      w.str("");
    }
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    assert_eq!(
      SignText::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: LINE_FIELD,
        value: 16,
      })
    );
  }
}
