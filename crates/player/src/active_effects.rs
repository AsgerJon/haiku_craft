//! ActiveEffects: the status effects on one target (Spec 10.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;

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
pub(crate) const ABSORPTION_PER_LEVEL: f32 = 4.0;

/// Speed: the movement speed fraction each level adds (Spec 10.9.2).
const SPEED_STEP: f64 = 0.2;

/// Slowness: the movement speed fraction each level takes (Spec 10.9.2).
const SLOWNESS_STEP: f64 = 0.15;

/// Strength: the attack damage each level adds (Spec 10.9.2).
const STRENGTH_STEP: f64 = 3.0;

/// Weakness: the attack damage each level takes (Spec 10.9.2).
const WEAKNESS_STEP: f64 = 4.0;

/// Jump Boost: the jump power each level adds, in blocks per tick
/// (Spec 10.9.2).
const JUMP_POWER_STEP: f64 = 0.1;

/// Jump Boost: the safe fall distance each level adds, in blocks
/// (Spec 10.9.2).
const SAFE_FALL_STEP: f64 = 1.0;

/// Haste: the attack speed fraction each level adds (the owner's second
/// playtest report of 28 December 2026, 3; L4915; R678). What it adds to
/// the mining speed is in `MiningState::tick_rate`.
const HASTE_ATTACK_STEP: f64 = 0.1;

/// How long the icon of an effect that has run out stays, in ticks: 5
/// seconds (SS 9; R597).
const LINGER_TICKS: u32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The status effects on one target, one active instance per effect.
///
/// Mobs and the player each hold one (Spec 10.9.1). Instant effects
/// (Instant Health and Instant Damage) act once and are never kept
/// here, so only the timed effects of `StatusEffect` appear.
///
/// An effect that has run out is no effect any more, but its icon lingers
/// for a while (SS 9; R597). What lingers is kept beside the effects, where
/// `shown` alone reads it, and it is not saved.
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveEffects {
  /// One active instance per effect, in the order they started.
  slots: Vec<EffectInstance>,
  /// The instances that have run out and whose icons linger, the first to
  /// end first, each with the ticks its icon has left. None of them is of
  /// an effect in `slots`.
  ended: Vec<(EffectInstance, u32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ActiveEffects {
  /// An empty set of effects.
  pub fn new() -> ActiveEffects {
    ActiveEffects {
      slots: Vec::new(),
      ended: Vec::new(),
    }
  }

  /// Applies an instance, merging it with the active one of its effect
  /// (Spec 10.9.1).
  ///
  /// Returns true when the effect started or grew stronger: a new
  /// effect, or a higher amplifier. An effect with an on-start rule
  /// (Absorption) applies it on true. The lingering icon of the effect
  /// goes, since the effect has its own again (SS 9.3; R597).
  pub fn add(&mut self, e: EffectInstance) -> bool {
    self.ended.retain(|(old, _)| old.effect != e.effect);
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

  /// Removes `e` and any instance hidden under it. An effect that is
  /// removed has not run out, so no icon lingers (SS 9.3; R597).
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
  ///
  /// APPROX: an icon that lingers already stays for its time, since its
  /// effect has run out before and nothing is left of it to remove (SS 9.3
  /// names the effects that are removed; R597). A death takes the icons
  /// too: `Player::respawn` starts with new effects.
  pub fn clear(&mut self) {
    self.slots.clear();
  }

  /// Advances every effect by one tick and returns the totals.
  ///
  /// An instance that runs out hands over to its hidden successor. A
  /// `undead` target ignores Regeneration and Poison (Spec 10.9.1). The
  /// icon of an effect that runs out with no successor lingers from this
  /// tick on, when it had one (SS 9.3; R597).
  pub fn tick(&mut self, undead: bool) -> EffectPulse {
    for (_, left) in &mut self.ended {
      *left -= 1;
    }
    self.ended.retain(|(_, left)| *left > 0);
    let mut pulse = EffectPulse::default();
    let mut kept = Vec::with_capacity(self.slots.len());
    for mut slot in self.slots.drain(..) {
      slot.age();
      pulse.accumulate(&slot, undead);
      if !slot.is_spent() {
        kept.push(slot);
        continue;
      }
      let last = slot.clone();
      match slot.successor() {
        Some(next) => kept.push(next),
        None if last.shows_icon() => self.ended.push((last, LINGER_TICKS)),
        None => {}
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

  /// The movement speed factor of Speed and Slowness (Spec 10.9.2).
  ///
  /// It is 1.0 with neither effect. Speed adds 20 percent and Slowness
  /// takes 15 percent per level. APPROX: the two add as movement
  /// modifiers, and the factor stops at 0 (at level 7 of Slowness the
  /// spec says the speed would reach zero or below).
  pub fn movement_factor(&self) -> f64 {
    let speed = SPEED_STEP * self.level(StatusEffect::Speed);
    let slow = SLOWNESS_STEP * self.level(StatusEffect::Slowness);
    (1.0 + speed - slow).max(0.0)
  }

  /// The attack damage that Strength adds and Weakness takes away, per
  /// level: +3 and -4 (Spec 10.9.2, 10.3.1).
  pub fn attack_bonus(&self) -> f32 {
    let strength = STRENGTH_STEP * self.level(StatusEffect::Strength);
    let weakness = WEAKNESS_STEP * self.level(StatusEffect::Weakness);
    (strength - weakness) as f32
  }

  /// The level of Haste, which the mining speed goes by, or 0 without it
  /// (L4915; R678). Conduit Power, which would count here when it is the
  /// higher of the two, is not in the catalog.
  pub(crate) fn haste(&self) -> u32 {
    self
      .get(StatusEffect::Haste)
      .map_or(0, |e| u32::from(e.amplifier) + 1)
  }

  /// The factor of Haste on the attack speed: 10 percent more for each
  /// level, and 1.0 without it (L4915, L4698; R678).
  pub(crate) fn attack_speed_factor(&self) -> f32 {
    (1.0 + HASTE_ATTACK_STEP * self.level(StatusEffect::Haste)) as f32
  }

  /// The jump power that Jump Boost adds, in blocks per tick (Spec
  /// 10.9.2).
  pub fn jump_power_bonus(&self) -> f64 {
    JUMP_POWER_STEP * self.level(StatusEffect::JumpBoost)
  }

  /// The safe fall distance that Jump Boost adds, in blocks (Spec
  /// 10.9.2, 9.5).
  pub fn safe_fall_bonus(&self) -> f64 {
    SAFE_FALL_STEP * self.level(StatusEffect::JumpBoost)
  }

  /// Every active instance, in the order they started.
  pub fn all(&self) -> Vec<&EffectInstance> {
    self.slots.iter().collect()
  }

  /// The effects that have an icon, in the order of the icons from the
  /// right edge of the screen to the left (SS 8, 9.2; R597): the active
  /// ones, that with the longest time left first and a permanent one as
  /// the longest, then with `lingering` those that have run out, the last
  /// to end first. `EffectInstance::is_spent` tells the two apart. APPROX:
  /// the document has not confirmed the direction of the order (V).
  ///
  /// Of two active ones with the same time left, the later one stands
  /// further to the right (APPROX), as it does when both have run out. So
  /// no icon changes its place when it ends.
  pub(crate) fn shown(&self, lingering: bool) -> Vec<&EffectInstance> {
    let mut shown: Vec<&EffectInstance> =
      self.slots.iter().rev().filter(|e| e.shows_icon()).collect();
    shown.sort_by_key(|e| Reverse(e.duration.unwrap_or(u32::MAX)));
    if lingering {
      shown.extend(self.ended.iter().rev().map(|(e, _)| e));
    }
    shown
  }

  /// The level of the active instance of `e`, which is its amplifier
  /// plus 1, or 0 when the target lacks the effect (Spec 10.9.1).
  fn level(&self, e: StatusEffect) -> f64 {
    self.get(e).map_or(0.0, |a| f64::from(a.amplifier) + 1.0)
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

  #[test]
  fn spec_10_9_2_speed_adds_20_percent_movement_per_level() {
    let mut a = ActiveEffects::new();
    assert_eq!(a.movement_factor(), 1.0, "no effect, no change");
    a.add(inst(StatusEffect::Speed, 0, Some(10)));
    assert!((a.movement_factor() - 1.2).abs() < 1e-9, "level 1");
    a.add(inst(StatusEffect::Speed, 1, Some(10)));
    assert!((a.movement_factor() - 1.4).abs() < 1e-9, "level 2");
  }

  #[test]
  fn spec_10_9_2_slowness_takes_15_percent_per_level_to_zero() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Slowness, 0, Some(10)));
    assert!((a.movement_factor() - 0.85).abs() < 1e-9, "level 1");
    a.clear();
    a.add(inst(StatusEffect::Slowness, 6, Some(10)));
    assert_eq!(a.movement_factor(), 0.0, "level 7 stops the walk");
  }

  #[test]
  fn spec_10_9_2_strength_adds_3_attack_damage_per_level() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Strength, 0, Some(10)));
    assert_eq!(a.attack_bonus(), 3.0, "level 1");
    a.add(inst(StatusEffect::Strength, 1, Some(10)));
    assert_eq!(a.attack_bonus(), 6.0, "level 2");
  }

  #[test]
  fn spec_10_9_2_weakness_takes_4_attack_damage_per_level() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Weakness, 0, Some(10)));
    assert_eq!(a.attack_bonus(), -4.0, "level 1");
    a.add(inst(StatusEffect::Strength, 0, Some(10)));
    assert_eq!(a.attack_bonus(), -1.0, "Strength I and Weakness I");
  }

  #[test]
  fn r678_haste_gives_its_level_and_a_tenth_of_attack_speed_for_each() {
    let mut a = ActiveEffects::new();
    assert_eq!((a.haste(), a.attack_speed_factor()), (0, 1.0));
    let cases = [(0, 1, 1.1), (1, 2, 1.2), (4, 5, 1.5), (255, 256, 26.6)];
    for (amplifier, level, factor) in cases {
      a.add(inst(StatusEffect::Haste, amplifier, Some(10)));
      assert_eq!(a.haste(), level);
      assert!((a.attack_speed_factor() - factor).abs() < 1e-5, "{level}");
    }
    // It ends as any effect does, and milk takes it.
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Haste, 1, Some(2)));
    a.tick(false);
    assert_eq!(a.haste(), 2);
    a.tick(false);
    assert_eq!((a.haste(), a.attack_speed_factor()), (0, 1.0));
    a.add(inst(StatusEffect::Haste, 1, None));
    a.clear();
    assert_eq!(a.haste(), 0);
  }

  #[test]
  fn spec_10_9_2_jump_boost_adds_power_and_safe_fall_per_level() {
    let mut a = ActiveEffects::new();
    assert_eq!(a.jump_power_bonus(), 0.0, "no effect, no change");
    a.add(inst(StatusEffect::JumpBoost, 1, Some(10)));
    assert!((a.jump_power_bonus() - 0.2).abs() < 1e-9, "power, level 2");
    assert!((a.safe_fall_bonus() - 2.0).abs() < 1e-9, "fall, level 2");
  }

  /// One case of the potion spec's merge table: the active effect, the
  /// incoming one, and the active effect and hidden effect left, each as
  /// (amplifier, ticks).
  type Merge = (
    (u8, u32),
    (u8, u32),
    (u8, u32),
    Option<(u8, u32)>,
  );

  /// The cases of the spec's table "Effect application", one or more for
  /// each of its five rows, and the merge into a hidden effect.
  const MERGES: [Merge; 10] = [
    // Higher level, and the current would have outlasted it: the current
    // is kept as the hidden effect.
    ((0, 100), (1, 50), (1, 50), Some((0, 100))),
    // Higher level and longer: the incoming replaces the current.
    ((0, 50), (1, 100), (1, 100), None),
    // Higher level and equal duration: the current does not outlast it.
    ((0, 50), (1, 50), (1, 50), None),
    // Same level, longer: the duration is extended.
    ((1, 50), (1, 80), (1, 80), None),
    // Same level, shorter: no change.
    ((1, 50), (1, 20), (1, 50), None),
    // Same level, equal: no change.
    ((1, 50), (1, 50), (1, 50), None),
    // Lower level, longer: it is kept as the hidden effect.
    ((1, 50), (0, 100), (1, 50), Some((0, 100))),
    // Lower level, shorter: no change.
    ((1, 50), (0, 20), (1, 50), None),
    // Lower level, equal: no change (it does not outlast).
    ((1, 50), (0, 50), (1, 50), None),
    // Lower level, longer than the active one and the same as the hidden
    // one, level 0 for 100 against level 0 for 60: it extends the hidden.
    ((2, 50), (0, 100), (2, 50), Some((0, 100))),
  ];

  #[test]
  fn r547_the_five_merge_cases_of_the_potion_spec_by_table() {
    for (current, incoming, want, hidden) in MERGES {
      let mut a = ActiveEffects::new();
      a.add(inst(StatusEffect::Strength, current.0, Some(current.1)));
      if (current, incoming) == ((2, 50), (0, 100)) {
        a.add(inst(StatusEffect::Strength, 0, Some(60)));
      }
      a.add(inst(StatusEffect::Strength, incoming.0, Some(incoming.1)));
      let top = a.get(StatusEffect::Strength).expect("active");
      let case = format!("{current:?} then {incoming:?}");
      let got = (top.amplifier, top.duration);
      assert_eq!(got, (want.0, Some(want.1)), "{case}");
      let under = top.hidden.as_deref();
      let seen = under.map(|h| (h.amplifier, h.duration.expect("timed")));
      assert_eq!(seen, hidden, "{case}: hidden");
    }
  }

  #[test]
  fn r547_the_hidden_effect_returns_with_the_time_it_has_left() {
    let mut a = ActiveEffects::new();
    a.add(inst(StatusEffect::Speed, 0, Some(100)));
    a.add(inst(StatusEffect::Speed, 1, Some(40)));
    for _ in 0..40 {
      a.tick(false);
    }
    let back = a.get(StatusEffect::Speed).expect("the hidden one returns");
    assert_eq!((back.amplifier, back.duration), (0, Some(60)));
    assert!(back.hidden.is_none());
    for _ in 0..60 {
      a.tick(false);
    }
    assert!(a.get(StatusEffect::Speed).is_none(), "and then it ends");
  }

  #[test]
  fn r547_a_dose_of_the_new_effects_is_carried_and_timed() {
    let mut a = ActiveEffects::new();
    for e in [
      StatusEffect::WaterBreathing,
      StatusEffect::SlowFalling,
      StatusEffect::Luck,
      StatusEffect::WindCharged,
      StatusEffect::Weaving,
      StatusEffect::Oozing,
      StatusEffect::Infested,
    ] {
      a.add(EffectInstance::timed(e, 0, 3));
    }
    assert_eq!(a.all().len(), 7);
    for _ in 0..3 {
      a.tick(false);
    }
    assert!(a.all().is_empty(), "each ran out after its 3 ticks");
  }

  /// The effects that show, from the right edge, each with whether it has
  /// run out (R597).
  fn icons(a: &ActiveEffects) -> Vec<(StatusEffect, bool)> {
    let shown = a.shown(true);
    shown.iter().map(|e| (e.effect, e.is_spent())).collect()
  }

  /// Runs `ticks` ticks (R597).
  fn run(a: &mut ActiveEffects, ticks: u32) {
    for _ in 0..ticks {
      a.tick(false);
    }
  }

  /// Night Vision (R597).
  const NIGHT: StatusEffect = StatusEffect::NightVision;

  /// Jump Boost (R597).
  const JUMP: StatusEffect = StatusEffect::JumpBoost;

  #[test]
  fn r597_l1_l2_l10_an_icon_lingers_for_100_ticks_after_its_effect() {
    // L2 has Saturation for 7 ticks, for which Jump Boost stands here: an
    // effect that is over between two pictures lingers all the same.
    for ticks in [100, 7, 1] {
      let mut a = ActiveEffects::new();
      a.add(EffectInstance::timed(NIGHT, 0, ticks));
      for _ in 0..ticks {
        assert_eq!(icons(&a), [(NIGHT, false)]);
        assert_eq!(a.shown(false).len(), 1);
        a.tick(false);
      }
      for _ in 0..100 {
        assert_eq!(icons(&a), [(NIGHT, true)]);
        // It is a picture and no effect.
        assert!(a.get(NIGHT).is_none(), "the dark returns");
        assert!(a.all().is_empty());
        // L10: with the switch off it is gone with its effect.
        assert!(a.shown(false).is_empty());
        a.tick(false);
      }
      assert!(icons(&a).is_empty(), "{ticks}");
    }
  }

  #[test]
  fn r597_l3_an_effect_that_is_removed_leaves_no_icon() {
    let both = || {
      let mut a = ActiveEffects::new();
      a.add(EffectInstance::timed(StatusEffect::Weakness, 0, 140));
      a.add(EffectInstance::timed(NIGHT, 0, 40));
      run(&mut a, 39);
      a
    };
    // Milk, a totem and the command for all effects.
    let mut milk = both();
    milk.clear();
    assert!(icons(&milk).is_empty());
    // Honey and the command for one effect, a tick before its end.
    let mut honey = both();
    assert!(honey.remove(NIGHT));
    assert_eq!(icons(&honey), [(StatusEffect::Weakness, false)]);
    // What has run out before is not removed any more.
    let mut late = both();
    late.tick(false);
    late.clear();
    assert_eq!(icons(&late), [(NIGHT, true)]);
    assert!(!late.remove(NIGHT), "no such effect");
  }

  #[test]
  fn r597_l4_an_effect_that_comes_back_has_its_normal_icon_again() {
    let mut a = ActiveEffects::new();
    let poppy = || EffectInstance::timed(NIGHT, 0, 100);
    a.add(poppy());
    run(&mut a, 100 + 40);
    assert_eq!(icons(&a), [(NIGHT, true)]);
    a.add(poppy());
    assert_eq!(icons(&a), [(NIGHT, false)], "one icon, and not in red");
    run(&mut a, 100);
    for _ in 0..100 {
      assert_eq!(icons(&a), [(NIGHT, true)], "a whole new time in red");
      a.tick(false);
    }
    assert!(icons(&a).is_empty());
    // Removed while it runs again, it leaves nothing of the first time.
    a.add(poppy());
    run(&mut a, 100);
    a.add(poppy());
    a.remove(NIGHT);
    assert!(icons(&a).is_empty());
  }

  #[test]
  fn r597_l5_a_weaker_effect_underneath_keeps_the_icon_normal() {
    // Test 10 of the document: level II for 2 seconds, then level I for
    // the 3 seconds that are left of its 5.
    let mut a = ActiveEffects::new();
    a.add(EffectInstance::timed(JUMP, 1, 40));
    a.add(EffectInstance::timed(JUMP, 0, 100));
    for tick in 0..100 {
      assert_eq!(icons(&a), [(JUMP, false)], "after {tick} ticks");
      let level = if tick < 40 { 1 } else { 0 };
      assert_eq!(a.shown(true)[0].amplifier, level, "after {tick} ticks");
      a.tick(false);
    }
    for _ in 0..100 {
      assert_eq!(icons(&a), [(JUMP, true)]);
      a.tick(false);
    }
    assert!(icons(&a).is_empty());
  }

  #[test]
  fn r597_the_last_to_end_stands_furthest_to_the_right() {
    let (speed, luck) = (StatusEffect::Speed, StatusEffect::Luck);
    let mut a = ActiveEffects::new();
    a.add(inst(luck, 0, None));
    for (effect, ticks) in [(speed, 60), (NIGHT, 500), (JUMP, 30)] {
      a.add(EffectInstance::timed(effect, 0, ticks));
    }
    // The permanent one is the longest. No icon moves when one turns red.
    let order = |a: &ActiveEffects| -> Vec<StatusEffect> {
      a.shown(true).iter().map(|e| e.effect).collect()
    };
    for _ in 0..100 {
      assert_eq!(order(&a), [luck, NIGHT, speed, JUMP]);
      a.tick(false);
    }
    let spent = [(luck, false), (NIGHT, false), (speed, true), (JUMP, true)];
    assert_eq!(icons(&a), spent);
    // Two that end in one tick do not change places either.
    let mut a = ActiveEffects::new();
    a.add(EffectInstance::timed(speed, 0, 5));
    a.add(EffectInstance::timed(JUMP, 0, 5));
    assert_eq!(order(&a), [JUMP, speed]);
    run(&mut a, 5);
    assert_eq!(icons(&a), [(JUMP, true), (speed, true)]);
  }

  #[test]
  fn r597_an_effect_with_hidden_particles_has_no_icon_at_any_time() {
    let hidden = |show_icon: bool| EffectInstance {
      show_particles: false,
      show_icon,
      ..EffectInstance::timed(NIGHT, 0, 5)
    };
    for show_icon in [false, true] {
      let mut a = ActiveEffects::new();
      a.add(hidden(show_icon));
      assert!(icons(&a).is_empty(), "while it runs");
      run(&mut a, 5);
      assert!(icons(&a).is_empty(), "and afterwards");
    }
  }
}
