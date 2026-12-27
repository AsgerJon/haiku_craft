//! Alarm: what frightens a villager, how long it runs, and how long it
//! hides after a bell (villager document, 13.1, 13.2 and 16.8; R576, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a villager counts as being hurt after a blow (APPROX: the
/// value of the animals, R100).
const HURT_TICKS: u32 = 100;

/// Ticks between two choices of a way to run (villager document, 16.8 and
/// 16.11, taken over for the plain rules).
const CHOICE_PACE: u64 = 20;

/// How far the danger moves before a villager that runs from it chooses a
/// new way, in blocks (APPROX).
const MOVED: f64 = 4.0;

/// Ticks for which a villager hides after a bell rang: 15 seconds (villager
/// document, 13.2, marked (V) there).
const HIDE_TICKS: u32 = 300;

/// Ticks between two calls for an iron golem in one panic (villager
/// document, 13.3).
const CALL_PACE: u32 = 100;

/// Ticks between two warnings of a villager that goes on seeing a threat
/// (APPROX; villager document, 16.8, Warning others; R577).
const WARN_PACE: u32 = 20;

/// Ticks for which a warned villager runs, which the next warning renews
/// (APPROX; R577).
const WARNED_TICKS: u32 = 40;

/// Ticks without a threat until a villager trusts the calm and comes out of
/// the shelter to which it has run (villager document, 16.8; R577).
const WARY_TICKS: u32 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fright of a villager. The default is a calm one. It is part of the
/// `VillagerDay`, so it is not saved: a loaded villager looks around and is
/// frightened again, and has forgotten a bell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Alarm {
  /// The feet of the nearest creature that it fears and sees, at its last
  /// look.
  threat: Option<Vec3>,
  /// Where the last blow came from, when that is known. A fall comes from
  /// nowhere.
  blow_from: Option<Vec3>,
  /// The ticks left in which it still counts as being hurt.
  hurt_ticks: u32,
  /// From when it may choose a way to run again.
  choose_from: u64,
  /// Where the danger was at its last choice.
  fled_from: Option<Vec3>,
  /// The ticks that its panic has lasted, 0 while it does not panic.
  panic_ticks: u32,
  /// The ticks left in which it hides from what a bell rang for.
  hide_ticks: u32,
  /// Where the threat was of which another villager has warned it (R577).
  warned_of: Option<Vec3>,
  /// The ticks left in which it runs because of that warning (R577).
  warned_ticks: u32,
  /// The ticks for which it has seen a threat without a break (R577).
  sight_ticks: u32,
  /// The ticks left until it trusts the calm (R577).
  wary_ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Alarm {
  /// Notes what a look around has found: the feet of the nearest creature
  /// that it fears, or `None`.
  pub(crate) fn see(&mut self, threat: Option<Vec3>) {
    self.threat = threat;
    if threat.is_some() {
      self.wary_ticks = WARY_TICKS;
    }
  }

  /// Notes that another villager has warned it of a threat at `threat`
  /// (villager document, 16.8, Warning others; R577).
  pub(crate) fn warn(&mut self, threat: Vec3) {
    self.warned_of = Some(threat);
    self.warned_ticks = WARNED_TICKS;
    self.wary_ticks = WARY_TICKS;
  }

  /// Whether a warning tells it anything new: it sees no threat itself, and
  /// nobody has warned it a moment ago (R577).
  pub(crate) fn needs_warning(&self) -> bool {
    self.threat.is_none() && self.warned_ticks <= WARN_PACE
  }

  /// The threat of which it warns the others in the tick that `tick`
  /// counted last: at first sight, and then every 20 ticks (villager
  /// document, 16.8, Warning others; R577).
  pub(crate) fn warns_of(&self) -> Option<Vec3> {
    let speaks = self.sight_ticks % WARN_PACE == 1;
    self.threat.filter(|_| speaks)
  }

  /// Whether it runs only since another one has warned it. Such a one does
  /// "not count toward the three panicking villagers" (villager document,
  /// 16.8; R577).
  pub(crate) fn is_only_warned(&self) -> bool {
    self.warned_ticks > 0 && !self.is_frightened()
  }

  /// Whether it does not trust the calm yet: it has seen a threat in the
  /// last 200 ticks, or was warned of one (villager document, 16.8; R577).
  pub(crate) fn is_wary(&self) -> bool {
    self.wary_ticks > 0
  }

  /// Notes that something hurt it, from the point `from` when that is known.
  pub(crate) fn hurt(&mut self, from: Option<Vec3>) {
    self.blow_from = from;
    self.hurt_ticks = HURT_TICKS;
  }

  /// Whether something has frightened it itself: it sees what it fears, or
  /// was hurt a moment ago (villager document, 13.1).
  fn is_frightened(&self) -> bool {
    self.threat.is_some() || self.hurt_ticks > 0
  }

  /// Whether it panics: it is frightened itself, or was warned a moment ago
  /// (villager document, 13.1 and 16.8; R577).
  pub(crate) fn is_panicking(&self) -> bool {
    self.is_frightened() || self.warned_ticks > 0
  }

  /// Notes that a bell rang (villager document, 13.2). One that hides
  /// already hides for the whole time again.
  pub(crate) fn ring(&mut self) {
    self.hide_ticks = HIDE_TICKS;
  }

  /// Whether it hides because a bell rang. A panic comes first, and the
  /// time to hide runs on meanwhile (APPROX).
  pub(crate) fn is_hiding(&self) -> bool {
    self.hide_ticks > 0 && !self.is_panicking()
  }

  /// Counts one tick, and tells whether it panics in it.
  pub(crate) fn tick(&mut self) -> bool {
    let panics = self.is_panicking();
    self.panic_ticks = if self.is_frightened() {
      self.panic_ticks.saturating_add(1)
    } else {
      0
    };
    self.hurt_ticks = self.hurt_ticks.saturating_sub(1);
    self.hide_ticks = self.hide_ticks.saturating_sub(1);
    self.warned_ticks = self.warned_ticks.saturating_sub(1);
    if self.threat.is_some() {
      self.sight_ticks = self.sight_ticks.saturating_add(1);
    } else {
      self.sight_ticks = 0;
      self.wary_ticks = self.wary_ticks.saturating_sub(1);
    }
    panics
  }

  /// Whether it calls for an iron golem in the tick that `tick` counted
  /// last: "every 100 ticks while it panics" (villager document, 13.3), and
  /// not when it was only warned (16.8; R577). APPROX: the first call comes
  /// after 100 ticks of panic.
  pub(crate) fn calls_golem(&self) -> bool {
    self.panic_ticks > 0 && self.panic_ticks.is_multiple_of(CALL_PACE)
  }

  /// The point that it runs from: what it sees, or else where the blow came
  /// from, or what it was only warned of (R577). `None` when only something
  /// without a place has hurt it.
  pub(crate) fn flees_from(&self) -> Option<Vec3> {
    if self.is_only_warned() {
      return self.warned_of;
    }
    self.threat.or(self.blow_from)
  }

  /// Whether it chooses a way to run at the time `now`: at most every 20
  /// ticks, when it runs `nowhere` yet, and when the danger has moved. That
  /// counts as a choice.
  pub(crate) fn chooses(&mut self, now: u64, nowhere: bool) -> bool {
    let danger = self.flees_from();
    let moved = match (danger, self.fled_from) {
      (Some(here), Some(there)) => (here - there).length() >= MOVED,
      (here, there) => here.is_some() != there.is_some(),
    };
    if now < self.choose_from || !(nowhere || moved) {
      return false;
    }
    self.choose_from = now + CHOICE_PACE;
    self.fled_from = danger;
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
  fn r576_a_blow_frightens_for_100_ticks_and_a_threat_while_it_is_seen() {
    let mut alarm = Alarm::default();
    assert!(!alarm.tick(), "calm");
    let there = Vec3::new(3.0, 64.0, 3.0);
    alarm.hurt(Some(there));
    assert_eq!(alarm.flees_from(), Some(there));
    for tick in 0..HURT_TICKS {
      assert!(alarm.tick(), "calm after {tick} ticks");
    }
    assert!(!alarm.is_panicking() && !alarm.tick());
    let threat = Vec3::new(9.0, 64.0, 9.0);
    alarm.see(Some(threat));
    for _ in 0..500 {
      assert!(alarm.tick(), "it still sees it");
    }
    assert_eq!(alarm.flees_from(), Some(threat), "not the older blow");
    alarm.see(None);
    assert!(!alarm.tick());
  }

  #[test]
  fn r576_a_way_is_chosen_every_20_ticks_at_most() {
    let mut alarm = Alarm::default();
    let at = |x: f64| Some(Vec3::new(x, 64.0, 0.0));
    alarm.see(at(0.0));
    assert!(alarm.chooses(100, true), "it runs nowhere yet");
    assert!(!alarm.chooses(119, true) && alarm.chooses(120, true));
    assert!(!alarm.chooses(140, false), "its way is still good");
    alarm.see(at(3.9));
    assert!(!alarm.chooses(141, false));
    alarm.see(at(4.0));
    assert!(alarm.chooses(142, false), "the danger has moved");
    assert!(!alarm.chooses(200, false));
    // A blow from nowhere, after it lost sight of the threat.
    alarm.see(None);
    alarm.hurt(None);
    assert!(alarm.chooses(201, false));
    assert!(!alarm.chooses(300, false));
  }

  #[test]
  fn r576_a_bell_has_it_hide_for_300_ticks_and_a_panic_comes_first() {
    // Villager document 13.2.
    let mut alarm = Alarm::default();
    assert!(!alarm.is_hiding());
    alarm.ring();
    for tick in 1..HIDE_TICKS {
      assert!(!alarm.tick());
      assert!(alarm.is_hiding(), "it came out in tick {tick}");
    }
    assert!(!alarm.tick());
    assert!(!alarm.is_hiding(), "the last tick is over");
    alarm.ring();
    alarm.see(Some(Vec3::ZERO));
    assert!(alarm.tick() && !alarm.is_hiding(), "it runs");
    alarm.see(None);
    assert!(!alarm.tick() && alarm.is_hiding(), "then it hides");
  }

  #[test]
  fn r576_a_panic_calls_a_golem_every_100_ticks() {
    // Villager document 13.3.
    let mut alarm = Alarm::default();
    assert!(!alarm.tick() && !alarm.calls_golem(), "calm");
    alarm.see(Some(Vec3::ZERO));
    let mut calls = Vec::new();
    for tick in 1..=250 {
      alarm.tick();
      if alarm.calls_golem() {
        calls.push(tick);
      }
    }
    assert_eq!(calls, [100, 200]);
    alarm.see(None);
    alarm.tick();
    assert!(!alarm.calls_golem(), "it is over");
    alarm.see(Some(Vec3::ZERO));
    for _ in 0..99 {
      alarm.tick();
      assert!(!alarm.calls_golem(), "a new panic counts anew");
    }
  }

  #[test]
  fn r577_a_villager_warns_at_first_sight_and_every_20_ticks() {
    // Villager document 16.8, Warning others.
    let mut alarm = Alarm::default();
    let threat = Vec3::new(9.0, 64.0, 9.0);
    alarm.tick();
    assert_eq!(alarm.warns_of(), None);
    alarm.see(Some(threat));
    let mut warnings = Vec::new();
    for tick in 1..=45 {
      alarm.tick();
      if alarm.warns_of() == Some(threat) {
        warnings.push(tick);
      }
    }
    assert_eq!(warnings, [1, 21, 41]);
    assert!(!alarm.needs_warning(), "it sees the threat itself");
  }

  #[test]
  fn r577_a_warned_villager_runs_and_calls_no_golem() {
    // Villager document 16.8: "They do not count toward the three panicking
    // villagers of 13.3".
    let mut alarm = Alarm::default();
    let threat = Vec3::new(9.0, 64.0, 9.0);
    assert!(alarm.needs_warning());
    for _ in 0..10 {
      alarm.warn(threat);
      assert!(!alarm.needs_warning());
      for _ in 0..WARN_PACE {
        assert!(alarm.tick() && !alarm.calls_golem());
      }
      assert!(alarm.needs_warning(), "the next one is due");
    }
    assert!(alarm.is_only_warned());
    assert_eq!(alarm.flees_from(), Some(threat));
    for _ in WARN_PACE..WARNED_TICKS {
      assert!(alarm.tick());
    }
    assert!(!alarm.tick() && !alarm.is_only_warned(), "it is over");
    // A blow is a fright of its own.
    alarm.warn(threat);
    let there = Vec3::new(3.0, 64.0, 3.0);
    alarm.hurt(Some(there));
    assert!(!alarm.is_only_warned());
    assert_eq!(alarm.flees_from(), Some(there));
  }

  #[test]
  fn r577_the_calm_is_trusted_after_200_ticks() {
    // Villager document 16.8: "until it has seen no threat for 200 ticks".
    let mut alarm = Alarm::default();
    assert!(!alarm.is_wary());
    alarm.see(Some(Vec3::ZERO));
    for _ in 0..300 {
      alarm.tick();
      assert!(alarm.is_wary(), "it sees it all the time");
    }
    alarm.see(None);
    for tick in 1..WARY_TICKS {
      assert!(!alarm.tick(), "it does not run any more");
      assert!(alarm.is_wary(), "it trusts the calm in tick {tick}");
    }
    alarm.tick();
    assert!(!alarm.is_wary());
  }
}
