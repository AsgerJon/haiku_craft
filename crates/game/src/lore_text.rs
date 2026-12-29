//! LoreText: the five fragments of lore of the stronghold reward rooms
//! (design 12, R536).
//!
//! The text is original. Each fragment fits two signs that hang on a wall
//! one over the other, with four lines of at most 15 characters each (R668:
//! until then it stood on the front and the back of one sign). The five
//! together tell why the place exists and what waits beyond the portal.
//! A site with fewer than five levels holds only the fragments of the
//! levels it builds, so each fragment can be read alone.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::DyeColor;
use haiku_items::{SignSide, SignText};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The signs that a fragment takes (R668).
pub(crate) const LORE_SIGNS: u8 = 2;

/// The colour of the fragments (the owner: "Give it cyan colour"; R686).
const LORE_DYE: DyeColor = DyeColor::Cyan;

/// The second line of level 3 before R669, when every level had a vault with
/// a reward of its own. The signs of older land still have it.
const FORMER_LINE: &str = "for our vaults.";

/// The fragments, the upper sign and then the lower, for levels 1 to 5.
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
    ["Raiders came", "for our vault.", "We barred the", "halls and held."],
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
  /// The fragment of `level` as the lines of its upper and then of its lower
  /// sign.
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

  /// The text of the sign `part` of the fragment of `level`, 0 the upper one
  /// and 1 the lower. It glows, so that it is read in the dark (the owner;
  /// R668), in cyan, and wax keeps it as it is (the owner; R686).
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5, `part` is not 0 or 1, or a line is too wide
  /// for a sign, which `r536_every_line_of_every_fragment_fits_a_sign` rules
  /// out.
  pub fn sign_text(level: u8, part: u8) -> SignText {
    assert!(part < LORE_SIGNS, "a fragment has two signs, not {part}");
    let mut text = SignText::default();
    let lines = LoreText::lines(level)[usize::from(part)];
    for (i, line) in lines.iter().enumerate() {
      text.set_line(SignSide::Front, i, line);
    }
    text.set_glow(SignSide::Front, true);
    text.set_dye(SignSide::Front, LORE_DYE);
    text.wax();
    text
  }

  /// Whether `text` is the sign `part` of the fragment of `level` as it was
  /// written before R686: the same lines, and no wax on it. A sign on which
  /// a player has written is none.
  ///
  /// # Panics
  ///
  /// As `sign_text`.
  pub fn is_unwaxed_sign(level: u8, part: u8, text: &SignText) -> bool {
    let ours = LoreText::sign_text(level, part);
    let sides = [SignSide::Front, SignSide::Back];
    !text.is_waxed()
      && sides.iter().all(|&side| text.lines(side) == ours.lines(side))
  }

  /// Whether `text` is the fragment of `level` as the one sign of before
  /// R668 had it, on its front and its back, and no player has changed it.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn is_former_sign(level: u8, text: &SignText) -> bool {
    let halves = LoreText::lines(level);
    let sides = [SignSide::Front, SignSide::Back];
    sides.into_iter().zip(halves).all(|(side, lines)| {
      text.lines(side).iter().zip(lines).all(|(line, ours)| {
        line == ours || (level == 3 && line == FORMER_LINE)
      })
    })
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
  fn r668_two_signs_hold_the_fragment_on_their_fronts_and_glow() {
    for level in 1..=5 {
      let halves = LoreText::lines(level);
      for (part, lines) in (0..LORE_SIGNS).zip(halves) {
        let text = LoreText::sign_text(level, part);
        for (i, line) in lines.iter().enumerate() {
          assert_eq!(text.line(SignSide::Front, i), *line);
        }
        assert!(text.glows(SignSide::Front));
        assert!(!text.is_written(SignSide::Back), "a wall hides it");
      }
    }
  }

  #[test]
  fn r686_the_signs_are_cyan_and_waxed_and_those_of_before_are_known() {
    for level in 1..=5 {
      for part in 0..LORE_SIGNS {
        let now = LoreText::sign_text(level, part);
        assert_eq!(now.dye(SignSide::Front), DyeColor::Cyan);
        assert!(now.is_waxed());
        assert!(!LoreText::is_unwaxed_sign(level, part, &now));
        let mut old = SignText::default();
        for (i, line) in now.lines(SignSide::Front).iter().enumerate() {
          old.set_line(SignSide::Front, i, line);
        }
        old.set_glow(SignSide::Front, true);
        assert!(LoreText::is_unwaxed_sign(level, part, &old));
        old.pop_char(SignSide::Front, 0);
        assert!(!LoreText::is_unwaxed_sign(level, part, &old), "changed");
      }
    }
  }

  #[test]
  fn r668_the_sign_of_before_is_known_until_a_player_writes_on_it() {
    for level in 1..=5 {
      let mut old = SignText::default();
      let sides = [SignSide::Front, SignSide::Back];
      for (side, lines) in sides.into_iter().zip(LoreText::lines(level)) {
        for (i, line) in lines.iter().enumerate() {
          old.set_line(side, i, line);
        }
      }
      if level == 3 {
        old.set_line(SignSide::Front, 1, "for our vaults.");
      }
      assert!(LoreText::is_former_sign(level, &old), "level {level}");
      let other = level % 5 + 1;
      assert!(!LoreText::is_former_sign(other, &old), "level {level}");
      old.set_line(SignSide::Back, 3, "mine");
      assert!(!LoreText::is_former_sign(level, &old), "level {level}");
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
