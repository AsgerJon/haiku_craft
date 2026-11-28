//! ActiveEffects: the status effects on one target (Spec 10.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;

use crate::effect_instance::EffectInstance;
use crate::effect_pulse::EffectPulse;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Resistance: the points out of 25 that each level removes (L4924).
const RESIST_STEP: f32 = 5.0;

/// Resistance: the full damage, in the points that Resistance counts
/// against (L4924, 10.2.3).
const RESIST_TOTAL: f32 = 25.0;

/// Absorption: the absorption points each level allows (L4934).
const ABSORPTION_PER_LEVEL: f32 = 4.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The status effects on one target, one active instance per effect.
///
/// Mobs and the player each hold one (Spec 10.9.1). Only the seven v1
/// effects of `StatusEffect` can appear.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveEffects {
  /// One active instance per effect, in the order they started.
  slots: Vec<EffectInstance>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ActiveEffects {
  /// An empty set of effects.
  pub fn new() -> ActiveEffects {
    ActiveEffects { slots: Vec::new() }
  }

  /// Applies an instance, merging it with the active one of its effect
  /// (Spec 10.9.1).
  ///
  /// Returns true when the effect started or grew stronger: a new
  /// effect, or a higher amplifier. An effect with an on-start rule
  /// (Absorption) applies it on true.
  pub fn add(&mut self, e: EffectInstance) -> bool {
    match self.index_of(e.effect) {
      Some(i) => self.slots[i].absorb(e),
      None => {
        self.slots.push(e);
        true
      }
    }
  }

  /// The active instance of `e`, if the target has one.
  pub fn get(&self, e: StatusEffect) -> Option<&EffectInstance> {
    self.slots.iter().find(|s| s.effect == e)
  }

  /// Removes `e` and any instance hidden under it.
  ///
  /// Returns true when the target had the effect.
  pub fn remove(&mut self, e: StatusEffect) -> bool {
    match self.index_of(e) {
      Some(i) => {
        self.slots.remove(i);
        true
      }
      None => false,
    }
  }

  /// Removes every effect, as milk and the Totem of Undying do.
  pub fn clear(&mut self) {
    self.slots.clear();
  }

  /// Advances every effect by one tick and returns the totals.
  ///
  /// An instance that runs out hands over to its hidden successor. A
  /// `undead` target ignores Regeneration and Poison (Spec 10.9.1).
  pub fn tick(&mut self, undead: bool) -> EffectPulse {
    let mut pulse = EffectPulse::default();
    let mut kept = Vec::with_capacity(self.slots.len());
    for mut slot in self.slots.drain(..) {
      slot.age();
      pulse.accumulate(&slot, undead);
      if slot.is_spent() {
        kept.extend(slot.successor());
      } else {
        kept.push(slot);
      }
    }
    self.slots = kept;
    pulse
  }

  /// The factor Resistance leaves of incoming damage (Spec 10.2.3).
  ///
  /// It is 1.0 without Resistance. At amplifier N it is (25 minus 5
  /// times N plus 1) divided by 25, and never below 0.
  pub fn resistance_factor(&self) -> f32 {
    match self.get(StatusEffect::Resistance) {
      None => 1.0,
      Some(r) => {
        let level = f32::from(r.amplifier) + 1.0;
        (RESIST_TOTAL - RESIST_STEP * level).max(0.0) / RESIST_TOTAL
      }
    }
  }

  /// The absorption that Absorption allows: 4 per level (Spec 10.9.2).
  ///
  /// It is 0 without Absorption. The caller raises absorption to this
  /// when the effect starts, and clamps absorption to it each tick.
  pub(crate) fn absorption_limit(&self) -> f32 {
    match self.get(StatusEffect::Absorption) {
      None => 0.0,
      Some(a) => ABSORPTION_PER_LEVEL * (f32::from(a.amplifier) + 1.0),
    }
  }

  /// Every active instance, in the order they started.
  pub fn all(&self) -> Vec<&EffectInstance> {
    self.slots.iter().collect()
  }

  /// The position of the active instance of `e`, if any.
  fn index_of(&self, e: StatusEffect) -> Option<usize> {
    self.slots.iter().position(|s| s.effect == e)
  }
}

impl Default for ActiveEffects {
  /// An empty set of effects, as `ActiveEffects::new`.
  fn default() -> ActiveEffects {
    ActiveEffects::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Tolerance for float comparisons in these tests. Our own value,
  /// R91.
  const EPS: f32 = 1e-6;

  /// An instance of `effect` at `amplifier` for `duration` ticks.
  fn inst(
    effect: StatusEffect,
    amplifier: u8,
    duration: Option<u32>,
  ) -> EffectInstance {
    EffectInstance {
      effect,
      amplifier,
      duration,
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed: 0,
    }
  }

  #[test]
  fn spec_10_9_1_one_instance_per_effect() {
    let mut a = ActiveEffects::new();
    assert!(a.add(inst(StatusEffect::Regeneration, 0, Some(10))));
    assert!(!a.add(inst(StatusEffect::Regeneration, 0, Some(5))));
    assert_eq!(a.all().len(), 1);
  }

  #[test]
  fn spec_10_9_1_higher_amplifier_hides_the_shorter_old_one() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Resistance, 0, Some(100)));
    assert!(a.add(inst(StatusEffect::Resistance, 1, Some(10))));
    let top = a.get(StatusEffect::Resistance).expect("active");
    assert_eq!(top.amplifier, 1);
    for _ in 0..10 {
      a.tick(false);
    }
    let back = a.get(StatusEffect::Resistance).expect("hidden returns");
    assert_eq!((back.amplifier, back.duration), (0, Some(90)));
  }

  #[test]
  fn spec_10_9_1_higher_amplifier_longer_drops_the_old_one() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Resistance, 0, Some(10)));
    a.add(inst(StatusEffect::Resistance, 1, Some(100)));
    for _ in 0..10 {
      a.tick(false);
    }
    let top = a.get(StatusEffect::Resistance).expect("active");
    assert_eq!((top.amplifier, top.duration), (1, Some(90)));
    for _ in 0..90 {
      a.tick(false);
    }
    assert!(a.get(StatusEffect::Resistance).is_none());
  }

  #[test]
  fn spec_10_9_1_equal_amplifier_longer_refreshes_the_duration() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Poison, 0, Some(10)));
    assert!(!a.add(inst(StatusEffect::Poison, 0, Some(30))));
    let e = a.get(StatusEffect::Poison).expect("active");
    assert_eq!(e.duration, Some(30));
    a.add(inst(StatusEffect::Poison, 0, Some(5)));
    let e = a.get(StatusEffect::Poison).expect("active");
    assert_eq!(e.duration, Some(30));
  }

  #[test]
  fn spec_10_9_1_lower_amplifier_longer_waits_hidden_then_resumes() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Resistance, 1, Some(10)));
    assert!(!a.add(inst(StatusEffect::Resistance, 0, Some(50))));
    let top = a.get(StatusEffect::Resistance).expect("active");
    assert_eq!(top.amplifier, 1);
    for _ in 0..10 {
      a.tick(false);
    }
    let back = a.get(StatusEffect::Resistance).expect("hidden returns");
    assert_eq!((back.amplifier, back.duration), (0, Some(40)));
  }

  #[test]
  fn spec_10_9_1_lower_amplifier_shorter_is_dropped() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Resistance, 1, Some(50)));
    a.add(inst(StatusEffect::Resistance, 0, Some(10)));
    for _ in 0..50 {
      a.tick(false);
    }
    assert!(a.get(StatusEffect::Resistance).is_none());
  }

  #[test]
  fn spec_10_9_1_effect_counts_down_and_ends() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Nausea, 0, Some(2)));
    a.tick(false);
    let e = a.get(StatusEffect::Nausea).expect("active");
    assert_eq!(e.duration, Some(1));
    a.tick(false);
    assert!(a.get(StatusEffect::Nausea).is_none());
  }

  #[test]
  fn spec_10_9_1_infinite_effect_never_ends() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Nausea, 0, None));
    for _ in 0..1000 {
      a.tick(false);
    }
    let e = a.get(StatusEffect::Nausea).expect("still active");
    assert_eq!(e.duration, None);
  }

  #[test]
  fn spec_10_9_2_regeneration_heals_over_600_ticks() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Regeneration, 0, None));
    let mut total = 0.0;
    for _ in 0..600 {
      total += a.tick(false).heal;
    }
    assert_eq!(total, 12.0);
  }

  #[test]
  fn spec_10_9_2_undead_take_no_regeneration() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Regeneration, 0, Some(100)));
    let mut total = 0.0;
    for _ in 0..100 {
      total += a.tick(true).heal;
    }
    assert_eq!(total, 0.0);
  }

  #[test]
  fn spec_10_2_3_resistance_removes_20_percent_per_level() {
    let mut a = ActiveEffects::new();
    assert_eq!(a.resistance_factor(), 1.0);
    a.add(inst(StatusEffect::Resistance, 0, Some(10)));
    assert!((a.resistance_factor() - 0.8).abs() < EPS);
    a.add(inst(StatusEffect::Resistance, 1, Some(10)));
    assert!((a.resistance_factor() - 0.6).abs() < EPS);
    a.add(inst(StatusEffect::Resistance, 4, Some(10)));
    assert_eq!(a.resistance_factor(), 0.0);
  }

  #[test]
  fn spec_10_9_2_absorption_allows_4_per_level() {
    let mut a = ActiveEffects::new();
    assert_eq!(a.absorption_limit(), 0.0);
    assert!(a.add(inst(StatusEffect::Absorption, 0, Some(100))));
    assert_eq!(a.absorption_limit(), 4.0);
    assert!(a.add(inst(StatusEffect::Absorption, 3, Some(100))));
    assert_eq!(a.absorption_limit(), 16.0);
  }

  #[test]
  fn spec_10_9_2_hunger_exhausts_0_005_per_level_each_tick() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Hunger, 2, Some(600)));
    let pulse = a.tick(false);
    assert!((pulse.exhaustion - 0.015).abs() < EPS);
  }

  #[test]
  fn spec_10_9_1_clear_and_remove() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Hunger, 0, Some(10)));
    a.add(inst(StatusEffect::Poison, 0, Some(10)));
    assert!(a.remove(StatusEffect::Hunger));
    assert!(!a.remove(StatusEffect::Hunger));
    a.clear();
    assert!(a.all().is_empty());
  }
}
