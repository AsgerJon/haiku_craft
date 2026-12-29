//! SignText: the four lines on each side of a sign (Spec 4.4.5 (L1667),
//! 12.6.2 (L5638 to L5640); R424), whether they glow (R668), their colour
//! and the wax that locks them (R686).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ContentCodec, DecodeContext, DyeColor};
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

/// Field name for a glow byte that names no side, or an unknown one, in a
/// decoding error (R668).
const GLOW_FIELD: &str = "sign glow";

/// Field name for the byte of a dye or of the wax that says nothing known,
/// in a decoding error (R686).
const FINISH_FIELD: &str = "sign finish";

/// The bytes of the finish of a sign: the sides that glow, the dye of the
/// front, that of the back, and the wax (R686).
pub(crate) const FINISH_BYTES: usize = 4;

/// The bit of the glow byte for the front (R668).
const GLOW_FRONT: u8 = 1;

/// The bit of the glow byte for the back (R668).
const GLOW_BACK: u8 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The text of a sign: four lines on the front and four on the back
/// (Spec 4.4.5, L1667; 12.6.2, L5638 to L5640; R424).
///
/// A line never gets wider than `SIGN_LINE_UNITS`: `set_line` refuses it
/// with a panic, and `push_char` refuses the one character that would
/// pass the limit. An empty line is the default.
///
/// The text of a side glows once a Glow Ink Sac was used on it, until an
/// Ink Sac is: it is drawn at full brightness with an outline (L1667,
/// L5728; the owner, R668). A dye gives it a colour, which is black at
/// first, and wax locks the whole sign: nobody writes, dyes or inks it any
/// more (L1667, L5728; the owner, R686).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SignText {
  front: [String; SIGN_LINES],
  back: [String; SIGN_LINES],
  front_glows: bool,
  back_glows: bool,
  /// The dye of the front, or None for the black of an undyed text.
  front_dye: Option<DyeColor>,
  /// The dye of the back, or None for the black of an undyed text.
  back_dye: Option<DyeColor>,
  /// Whether the sign is locked with wax.
  waxed: bool,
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

  /// Whether `side` has a line with something on it (R668).
  pub fn is_written(&self, side: SignSide) -> bool {
    self.lines(side).iter().any(|line| !line.trim().is_empty())
  }

  /// Whether the text of `side` glows (R668).
  pub fn glows(&self, side: SignSide) -> bool {
    match side {
      SignSide::Front => self.front_glows,
      SignSide::Back => self.back_glows,
    }
  }

  /// Makes the text of `side` glow, or not. Returns whether that changed
  /// the sign (R668).
  pub fn set_glow(&mut self, side: SignSide, glows: bool) -> bool {
    let kept = match side {
      SignSide::Front => &mut self.front_glows,
      SignSide::Back => &mut self.back_glows,
    };
    std::mem::replace(kept, glows) != glows
  }

  /// The colour of the text of `side`: black, or the last dye that was used
  /// on it (R686).
  pub fn dye(&self, side: SignSide) -> DyeColor {
    let dye = match side {
      SignSide::Front => self.front_dye,
      SignSide::Back => self.back_dye,
    };
    dye.unwrap_or(DyeColor::Black)
  }

  /// Gives the text of `side` the colour `dye`. Returns whether that changed
  /// the sign (R686).
  pub fn set_dye(&mut self, side: SignSide, dye: DyeColor) -> bool {
    let kept = match side {
      SignSide::Front => &mut self.front_dye,
      SignSide::Back => &mut self.back_dye,
    };
    // Black is how a text begins, so a sign dyed black is as good as new.
    let new = (dye != DyeColor::Black).then_some(dye);
    std::mem::replace(kept, new) != new
  }

  /// Whether the sign is locked with wax (R686).
  pub fn is_waxed(&self) -> bool {
    self.waxed
  }

  /// Locks the sign with wax, for good. Returns whether that changed it
  /// (R686).
  pub fn wax(&mut self) -> bool {
    !std::mem::replace(&mut self.waxed, true)
  }

  /// What a dyed or waxed sign has at the end of its record, or None for a
  /// sign with neither, whose record is as it was before R686: the sides
  /// that glow, which may be none here, the two dyes by their places in
  /// `DyeColor::ALL`, and 1 for the wax.
  pub(crate) fn finish(&self) -> Option<[u8; FINISH_BYTES]> {
    let plain = self.front_dye.is_none() && self.back_dye.is_none();
    if plain && !self.waxed {
      return None;
    }
    let [front, back] =
      [SignSide::Front, SignSide::Back].map(|side| dye_code(self.dye(side)));
    Some([self.glow_byte(), front, back, u8::from(self.waxed)])
  }

  /// The same text with the finish of `bytes`, as `finish` gives it (R686).
  ///
  /// # Errors
  ///
  /// `InvalidValue` for a byte that names no side, no dye or no wax.
  pub(crate) fn with_finish(
    mut self,
    bytes: [u8; FINISH_BYTES],
  ) -> Result<SignText, CodecError> {
    let [glow, front, back, wax] = bytes;
    if glow != 0 {
      self = self.with_glow_byte(glow)?;
    }
    for (side, code) in [(SignSide::Front, front), (SignSide::Back, back)] {
      let dye = DyeColor::ALL.get(usize::from(code)).copied();
      self.set_dye(side, dye.ok_or(unknown_finish(code))?);
    }
    self.waxed = match wax {
      0 => false,
      1 => true,
      _ => return Err(unknown_finish(wax)),
    };
    Ok(self)
  }

  /// The sides that glow as the byte that a glowing sign has at the end of
  /// its record: 1 for the front plus 2 for the back, and 0 for a sign that
  /// does not glow, which has no such byte (R668).
  pub(crate) fn glow_byte(&self) -> u8 {
    let front = if self.front_glows { GLOW_FRONT } else { 0 };
    let back = if self.back_glows { GLOW_BACK } else { 0 };
    front | back
  }

  /// The same text with the sides glowing that `byte` names (R668).
  ///
  /// # Errors
  ///
  /// `InvalidValue` for a byte that names no side or an unknown one.
  pub(crate) fn with_glow_byte(
    mut self,
    byte: u8,
  ) -> Result<SignText, CodecError> {
    if byte == 0 || byte & !(GLOW_FRONT | GLOW_BACK) != 0 {
      return Err(CodecError::InvalidValue {
        what: GLOW_FIELD,
        value: u64::from(byte),
      });
    }
    self.front_glows = byte & GLOW_FRONT != 0;
    self.back_glows = byte & GLOW_BACK != 0;
    Ok(self)
  }

  /// The four lines of `side`, for writing.
  fn lines_mut(&mut self, side: SignSide) -> &mut [String; SIGN_LINES] {
    match side {
      SignSide::Front => &mut self.front,
      SignSide::Back => &mut self.back,
    }
  }
}

/// The place of `dye` in `DyeColor::ALL`, which is its code on disk (R686).
fn dye_code(dye: DyeColor) -> u8 {
  let place = DyeColor::ALL.iter().position(|d| *d == dye);
  let place = place.expect("every dye is listed in ALL");
  u8::try_from(place).expect("16 dyes fit a u8")
}

/// The error for a byte of a finish that says nothing known (R686).
fn unknown_finish(byte: u8) -> CodecError {
  CodecError::InvalidValue {
    what: FINISH_FIELD,
    value: u64::from(byte),
  }
}

impl ContentCodec for SignText {
  /// The front lines, then the back lines, each a length-prefixed string
  /// (R424). What glows is written by the block entity, behind them (R668).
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
  fn r668_each_side_glows_by_itself_and_only_a_change_is_told() {
    let mut text = SignText::default();
    text.set_line(SignSide::Back, 2, "north");
    assert!(text.is_written(SignSide::Back));
    assert!(!text.is_written(SignSide::Front), "an empty side");
    text.set_line(SignSide::Front, 0, "  ");
    assert!(!text.is_written(SignSide::Front), "blanks show nothing");
    assert!(text.set_glow(SignSide::Back, true));
    assert!(!text.set_glow(SignSide::Back, true), "it glows already");
    assert!(text.glows(SignSide::Back) && !text.glows(SignSide::Front));
    assert_eq!(text.glow_byte(), 2);
    assert!(text.set_glow(SignSide::Back, false));
    assert_eq!(text.glow_byte(), 0);
  }

  #[test]
  fn r668_the_glow_byte_names_the_sides_and_no_other_is_taken() {
    for byte in 1..=3 {
      let text = SignText::default().with_glow_byte(byte).expect("a side");
      assert_eq!(text.glow_byte(), byte);
    }
    for byte in [0, 4, 255] {
      assert!(SignText::default().with_glow_byte(byte).is_err(), "{byte}");
    }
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
