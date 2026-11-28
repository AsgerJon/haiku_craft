//! ChatLine: one chat line in the chat window (Spec 12.7.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::GLYPH_ADVANCE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a line stays fully opaque after it arrives (R109).
///
/// The spec gives no value for the fade (L5663); see R109.
const OPAQUE_TICKS: u32 = 180;

/// Ticks over which a line fades to invisible (R109).
///
/// The spec gives no value for the fade (L5663); see R109.
const FADE_TICKS: u32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One line of chat history and the ticks since it arrived.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatLine {
  /// The text as received, before wrapping.
  text: String,
  /// Whether this is a system message, marked by a gray bar (L5666).
  system: bool,
  /// Ticks since the line arrived.
  age_ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ChatLine {
  /// A line that has just arrived.
  pub fn new(text: String, system: bool) -> ChatLine {
    ChatLine {
      text,
      system,
      age_ticks: 0,
    }
  }

  /// Whether this is a system message.
  pub fn is_system(&self) -> bool {
    self.system
  }

  /// Ticks since the line arrived.
  pub fn age_ticks(&self) -> u32 {
    self.age_ticks
  }

  /// The opacity from 0.0 (hidden) to 1.0 (opaque).
  ///
  /// The line stays opaque for OPAQUE_TICKS, then fades over
  /// FADE_TICKS (L5663).
  pub fn alpha(&self) -> f32 {
    let age = self.age_ticks();
    if age < OPAQUE_TICKS {
      return 1.0;
    }
    let faded = age - OPAQUE_TICKS;
    if faded >= FADE_TICKS {
      return 0.0;
    }
    1.0 - faded as f32 / FADE_TICKS as f32
  }

  /// The text broken into rows that fit `width` canvas units.
  ///
  /// Each glyph advances GLYPH_ADVANCE units at scale 1, and a break
  /// may fall between any two characters (L5663). An empty line
  /// gives one empty row.
  ///
  /// # Panics
  ///
  /// When `width` is narrower than one glyph.
  pub fn wrap(&self, width: i32) -> Vec<String> {
    assert!(
      width >= GLYPH_ADVANCE,
      "chat width {width} is narrower than one glyph"
    );
    let per_row = usize::try_from(width / GLYPH_ADVANCE)
      .expect("a positive row width fits usize");
    let chars: Vec<char> = self.text.chars().collect();
    if chars.is_empty() {
      return vec![String::new()];
    }
    chars
      .chunks(per_row)
      .map(|row: &[char]| row.iter().collect::<String>())
      .collect()
  }

  /// Ages the line by one tick.
  pub(crate) fn tick(&mut self) {
    self.age_ticks = self.age_ticks.saturating_add(1);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_7_2_wrap_breaks_at_the_width() {
    let line = ChatLine::new("New World".to_string(), false);
    assert_eq!(line.wrap(30), vec!["New W".to_string(), "orld".to_string()]);
    assert_eq!(line.wrap(54), vec!["New World".to_string()]);
  }

  #[test]
  fn spec_12_7_2_empty_line_is_one_empty_row() {
    let line = ChatLine::new(String::new(), true);
    assert_eq!(line.wrap(60), vec![String::new()]);
    assert!(line.is_system());
  }

  #[test]
  #[should_panic(expected = "narrower than one glyph")]
  fn spec_12_7_2_wrap_rejects_a_width_below_one_glyph() {
    let line = ChatLine::new("a".to_string(), false);
    let _rows = line.wrap(GLYPH_ADVANCE - 1);
  }

  #[test]
  fn spec_12_7_2_line_is_opaque_then_fades_out() {
    let mut line = ChatLine::new("hi".to_string(), false);
    assert_eq!(line.alpha(), 1.0);
    line.age_ticks = OPAQUE_TICKS;
    assert_eq!(line.alpha(), 1.0);
    line.age_ticks = OPAQUE_TICKS + FADE_TICKS / 2;
    assert_eq!(line.alpha(), 0.5);
    line.age_ticks = OPAQUE_TICKS + FADE_TICKS;
    assert_eq!(line.alpha(), 0.0);
  }

  #[test]
  fn spec_12_7_2_tick_counts_age_and_saturates() {
    let mut line = ChatLine::new("hi".to_string(), false);
    line.tick();
    line.tick();
    assert_eq!(line.age_ticks(), 2);
    line.age_ticks = u32::MAX;
    line.tick();
    assert_eq!(line.age_ticks(), u32::MAX);
  }
}
