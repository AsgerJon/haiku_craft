//! ChatLine: one chat line in the chat window (Spec 12.7.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::GLYPH_ADVANCE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a line stays fully opaque after it arrives: 5 seconds.
///
/// APPROX: the spec gives no value for the fade (L5663), and the issue
/// chat_fade asks for the chat to fade after about 5 seconds, so this
/// is 100 ticks at 20 per second. It was 9 seconds (R109).
const OPAQUE_TICKS: u32 = 100;

/// Ticks over which a line fades to invisible: 1 second.
///
/// APPROX: as OPAQUE_TICKS, the spec gives no value (L5663). The fade
/// was 20 ticks before the issue chat_fade (R109).
const FADE_TICKS: u32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One line of chat history and the ticks since it arrived.
#[derive(Clone, Debug, PartialEq)]
pub struct ChatLine {
  /// The time of day at which the line came, as `[14:07]` (R592).
  stamp: String,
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
  /// A line that has just arrived, at the time of day `stamp`.
  pub fn new(stamp: String, text: String, system: bool) -> ChatLine {
    ChatLine {
      stamp,
      text,
      system,
      age_ticks: 0,
    }
  }

  /// The time of day at which the line came. It never changes.
  pub fn stamp(&self) -> &str {
    &self.stamp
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

  /// The line `text` that came at 14:07.
  fn line_of(text: &str, system: bool) -> ChatLine {
    ChatLine::new("[14:07]".to_string(), text.to_string(), system)
  }

  #[test]
  fn spec_12_7_2_wrap_breaks_at_the_width() {
    let line = line_of("New World", false);
    assert_eq!(line.wrap(30), vec!["New W".to_string(), "orld".to_string()]);
    assert_eq!(line.wrap(54), vec!["New World".to_string()]);
  }

  #[test]
  fn spec_12_7_2_empty_line_is_one_empty_row() {
    let line = line_of("", true);
    assert_eq!(line.wrap(60), vec![String::new()]);
    assert!(line.is_system());
  }

  #[test]
  #[should_panic(expected = "narrower than one glyph")]
  fn spec_12_7_2_wrap_rejects_a_width_below_one_glyph() {
    let line = line_of("a", false);
    let _rows = line.wrap(GLYPH_ADVANCE - 1);
  }

  #[test]
  fn spec_12_7_2_line_is_opaque_then_fades_out() {
    let mut line = line_of("hi", false);
    assert_eq!(line.alpha(), 1.0);
    line.age_ticks = OPAQUE_TICKS;
    assert_eq!(line.alpha(), 1.0);
    line.age_ticks = OPAQUE_TICKS + FADE_TICKS / 2;
    assert_eq!(line.alpha(), 0.5);
    line.age_ticks = OPAQUE_TICKS + FADE_TICKS;
    assert_eq!(line.alpha(), 0.0);
  }

  #[test]
  fn issue_chat_fade_a_line_starts_to_fade_after_five_seconds() {
    // Five seconds is 100 ticks at 20 ticks per second (issue chat_fade).
    let mut line = line_of("hi", false);
    line.age_ticks = 99;
    assert_eq!(line.alpha(), 1.0, "still opaque at 4.95 seconds");
    line.age_ticks = 100 + FADE_TICKS / 2;
    assert_eq!(line.alpha(), 0.5, "half faded half a second later");
  }

  #[test]
  fn spec_12_7_2_tick_counts_age_and_saturates() {
    let mut line = line_of("hi", false);
    line.tick();
    line.tick();
    assert_eq!(line.age_ticks(), 2);
    line.age_ticks = u32::MAX;
    line.tick();
    assert_eq!(line.age_ticks(), u32::MAX);
    assert_eq!(line.stamp(), "[14:07]", "its time does not change");
  }
}
