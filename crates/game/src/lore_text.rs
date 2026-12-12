//! LoreText: the five fragments of lore of the stronghold reward rooms
//! (design 12, R536).
//!
//! The text is original. Each fragment fits one sign: four lines of at
//! most 15 characters on the front and four on the back. The five
//! together tell why the place exists and what waits beyond the portal.
//! A site with fewer than five levels holds only the fragments of the
//! levels it builds, so each fragment can be read alone.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::{SignSide, SignText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fragments, front lines then back lines, for levels 1 to 5.
const FRAGMENTS: [[[&str; 4]; 2]; 5] = [
  // 1, the Night: why the place exists.
  [
    ["Long ago the", "dark crept up", "a hole in the", "world."],
    ["We, the Wardens", "sealed it and", "built this keep", "to hold it."],
  ],
  // 2, the Depths: what the Wardens learned.
  [
    ["Under the keep", "the stone is", "hollow. Things", "nest in pools."],
    ["We learned how", "they hunt, and", "wrote it down", "on these walls."],
  ],
  // 3, the Raid: how the keep was held.
  [
    ["Raiders came", "for our vaults.", "We barred the", "halls and held."],
    ["Our champions", "stood in each", "gap until the", "last one fled."],
  ],
  // 4, the Deep: the water and its guard.
  [
    ["Then water rose", "from below and", "would not go.", "We set a guard"],
    ["in it, old and", "cold, to watch", "the long way", "down."],
  ],
  // 5, the Fire: what waits beyond the portal.
  [
    ["Last, the fire.", "The red portal", "opens on the", "Nether's roof."],
    ["A gate waits", "there: the End.", "A dragon lies.", "Bring 12 eyes."],
  ],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The lore texts, as functions of the level (R536). Nothing is stored.
#[derive(Clone, Copy, Debug)]
pub struct LoreText;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LoreText {
  /// The fragment of `level` as the lines of the front and then of the
  /// back of its sign.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn lines(level: u8) -> [[&'static str; 4]; 2] {
    assert!(
      (1..=5).contains(&level),
      "a stronghold level is 1 to 5, got {level}"
    );
    FRAGMENTS[usize::from(level - 1)]
  }

  /// The sign text of the fragment of `level`.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5, or a line is too wide for a sign, which
  /// `r536_every_line_of_every_fragment_fits_a_sign` rules out.
  pub fn sign_text(level: u8) -> SignText {
    let [front, back] = LoreText::lines(level);
    let mut text = SignText::default();
    for (side, lines) in [(SignSide::Front, front), (SignSide::Back, back)] {
      for (i, line) in lines.iter().enumerate() {
        text.set_line(side, i, line);
      }
    }
    text
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r536_every_line_of_every_fragment_fits_a_sign() {
    for level in 1..=5 {
      let [front, back] = LoreText::lines(level);
      for line in front.iter().chain(back.iter()) {
        assert!(SignText::fits(line), "level {level}: {line:?}");
        assert!(!line.is_empty(), "level {level} has a blank line");
      }
    }
  }

  #[test]
  fn r536_the_sign_text_holds_the_fragment_on_both_sides() {
    for level in 1..=5 {
      let text = LoreText::sign_text(level);
      let [front, back] = LoreText::lines(level);
      for i in 0..4 {
        assert_eq!(text.line(SignSide::Front, i), front[i]);
        assert_eq!(text.line(SignSide::Back, i), back[i]);
      }
    }
  }

  #[test]
  fn r536_the_fragments_differ_and_the_last_names_the_end() {
    let all: Vec<_> = (1..=5).map(LoreText::lines).collect();
    for (i, a) in all.iter().enumerate() {
      for b in &all[i + 1..] {
        assert_ne!(a, b);
      }
    }
    let last = LoreText::lines(5);
    assert!(last[1].iter().any(|l| l.contains("End")));
    assert!(last[1].iter().any(|l| l.contains("12 eyes")));
  }

  #[test]
  #[should_panic(expected = "1 to 5")]
  fn r536_a_fragment_outside_one_to_five_is_refused() {
    let _ = LoreText::lines(0);
  }
}
