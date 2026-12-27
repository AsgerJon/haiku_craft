//! The standing of the player with one villager: how its opinions are
//! raised, fade, pass on, and add up to the reputation (villager document,
//! 9.1 and 9.2; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::TICKS_PER_DAY;

use super::opinion::Opinion;
use super::opinion_kind::OpinionKind;
use super::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Villager {
  /// What it thinks of the player (villager document, 9.1; R575).
  pub fn opinion(&self) -> Opinion {
    self.opinion
  }

  /// The reputation of the player with it, from -700 to 150, which moves
  /// the prices of its trades (9.1, 10.3; R575).
  pub fn reputation(&self) -> i32 {
    self.opinion.reputation()
  }

  /// Raises its opinion of `kind` by `points` at the game time `now`.
  ///
  /// APPROX: the document counts the daily loss "once per 24,000 ticks" and
  /// names no hour. The days of a villager are counted from its first
  /// opinion on, and from the next one after it has forgotten everything.
  pub(crate) fn judge(&mut self, kind: OpinionKind, points: u32, now: u64) {
    if self.opinion.is_blank() {
      self.faded_at = now;
    }
    self.opinion.raise(kind, points);
  }

  /// Notes that the player has cured it at the game time `now` (9.1; R575).
  /// A second cure adds nothing lasting, since the counter of the lasting
  /// gratitude is full. It fills up a gratitude that has faded.
  pub fn thank(&mut self, now: u64) {
    for kind in [OpinionKind::LastingGratitude, OpinionKind::Gratitude] {
      self.judge(kind, u32::from(kind.gain()), now);
    }
  }

  /// Takes in the opinion `word` of another villager at the game time `now`
  /// (9.2; R575). Returns whether its own opinion changed. Of two that talk,
  /// each hears what the other thought before.
  pub fn hear(&mut self, word: Opinion, now: u64) -> bool {
    let before = self.opinion;
    self.opinion.hear(word);
    if before.is_blank() {
      self.faded_at = now;
    }
    self.opinion != before
  }

  /// Takes the loss of every full day off its opinions that has passed until
  /// the game time `now` (9.1). Returns whether anything changed.
  ///
  /// APPROX: the days in which its chunk was not loaded count too, so a
  /// grudge does not wait for the player.
  pub(crate) fn fade(&mut self, now: u64) -> bool {
    let days = now.saturating_sub(self.faded_at) / TICKS_PER_DAY;
    if days == 0 || self.opinion.is_blank() {
      return false;
    }
    self.faded_at += days * TICKS_PER_DAY;
    self.opinion.fade(days);
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r575_one_cure_gives_125_and_a_second_adds_nothing_lasting() {
    // Villager document 9.1, and tests 11 to 13 of section 14.2.
    let mut villager = Villager::unsettled();
    villager.thank(500);
    assert_eq!(villager.reputation(), 125);
    villager.thank(600);
    assert_eq!(villager.reputation(), 125);
    assert!(!villager.fade(500 + TICKS_PER_DAY - 1));
    assert!(villager.fade(500 + 5 * TICKS_PER_DAY));
    assert_eq!(villager.reputation(), 120);
    villager.thank(500 + 5 * TICKS_PER_DAY);
    assert_eq!(villager.reputation(), 125, "the gratitude is full again");
    assert!(villager.fade(500 + 40 * TICKS_PER_DAY));
    assert_eq!(villager.reputation(), 100, "what lasts");
  }

  #[test]
  fn r575_the_days_of_a_villager_begin_with_its_first_opinion() {
    let mut villager = Villager::unsettled();
    let late = 90 * TICKS_PER_DAY + 70;
    assert!(!villager.fade(late), "it has no opinion yet");
    villager.judge(OpinionKind::Anger, 25, late);
    assert_eq!(villager.reputation(), -25);
    assert!(!villager.fade(late + TICKS_PER_DAY - 1));
    assert_eq!(villager.reputation(), -25);
    assert!(villager.fade(late + TICKS_PER_DAY));
    assert_eq!(villager.reputation(), -5);
    // A part of a day is not lost: the next loss comes a day later.
    assert!(!villager.fade(late + 2 * TICKS_PER_DAY - 1));
    assert!(villager.fade(late + 2 * TICKS_PER_DAY));
    assert_eq!(villager.reputation(), 0);
    assert!(villager.opinion().is_blank());
  }

  #[test]
  fn r575_an_opinion_passes_on_from_one_villager_to_another() {
    // Villager document 9.2: anger loses 20 on the way, and a business of
    // 20 is gone.
    let (mut one, mut two) = (Villager::unsettled(), Villager::unsettled());
    one.judge(OpinionKind::Anger, 25, 100);
    two.judge(OpinionKind::Business, 20, 100);
    let words = (one.opinion(), two.opinion());
    assert!(!one.hear(words.1, 900));
    assert!(two.hear(words.0, 900));
    assert_eq!(one.reputation(), -25);
    assert_eq!(two.reputation(), 20 - 5);
    assert_eq!(two.faded_at, 100, "its days were counted already");
    let mut third = Villager::unsettled();
    assert!(third.hear(words.0, 900));
    assert_eq!(third.faded_at, 900);
  }
}
