//! EffectPulse: what the active effects did in one tick (Spec 10.9.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;

use crate::effect_instance::EffectInstance;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Regeneration interval at amplifier 0, halving per level (L4923).
const REGEN_INTERVAL: u32 = 50;

/// Poison interval at amplifier 0, halving per level (L4931).
const POISON_INTERVAL: u32 = 25;

/// Exhaustion per tick for each level of Hunger (L4930).
const HUNGER_EXHAUSTION: f32 = 0.005;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The effects' totals for one tick, applied by the caller.
///
/// `magic_damage` comes from Poison only, and the caller must keep the
/// player at 1 health or more when it applies it (Spec 10.9.2). `heal`
/// from Regeneration is capped by the caller at full health.
/// `exhaustion` comes from Hunger and is for players only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectPulse {
  /// Health points restored this tick by Regeneration.
  pub heal: f32,
  /// Magic damage points dealt this tick by Poison.
  pub magic_damage: f32,
  /// Exhaustion added this tick by Hunger.
  pub exhaustion: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EffectPulse {
  /// Adds what the active instance `e` does this tick.
  ///
  /// `e.elapsed` must already count this tick. Undead targets ignore
  /// Regeneration and Poison (Spec 10.9.1).
  pub(crate) fn accumulate(&mut self, e: &EffectInstance, undead: bool) {
    match e.effect {
      StatusEffect::Regeneration => {
        if !undead && acts_on(e, interval(REGEN_INTERVAL, e.amplifier)) {
          self.heal += 1.0;
        }
      }
      StatusEffect::Poison => {
        if !undead && acts_on(e, interval(POISON_INTERVAL, e.amplifier)) {
          self.magic_damage += 1.0;
        }
      }
      StatusEffect::Hunger => {
        let level = f32::from(e.amplifier) + 1.0;
        self.exhaustion += HUNGER_EXHAUSTION * level;
      }
      StatusEffect::Absorption
      | StatusEffect::Resistance
      | StatusEffect::FireResistance
      | StatusEffect::Nausea
      | StatusEffect::Speed
      | StatusEffect::Slowness
      | StatusEffect::Strength
      | StatusEffect::Weakness
      | StatusEffect::JumpBoost
      | StatusEffect::NightVision
      | StatusEffect::Invisibility
      | StatusEffect::InstantHealth
      | StatusEffect::InstantDamage
      // The seven effects of R547 are carried and timed only: they have
      // no behaviour of their own yet.
      | StatusEffect::WaterBreathing
      | StatusEffect::SlowFalling
      | StatusEffect::Luck
      | StatusEffect::WindCharged
      | StatusEffect::Weaving
      | StatusEffect::Oozing
      | StatusEffect::Infested
      // The villagers ask for it (R575).
      | StatusEffect::HeroOfTheVillage => {}
    }
  }
}

/// The tick interval of a periodic effect at `amplifier` (Spec 10.9.2).
///
/// `base` halves with each level and never drops below 1, so high
/// amplifiers act every tick.
fn interval(base: u32, amplifier: u8) -> u32 {
  let shift = u32::from(amplifier).min(u32::BITS - 1);
  (base >> shift).max(1)
}

/// Whether a periodic effect acts this tick, given its phase counter.
fn acts_on(e: &EffectInstance, period: u32) -> bool {
  e.elapsed.is_multiple_of(period)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// An instance of `effect` at `amplifier`, `elapsed` ticks in.
  fn at(
    effect: StatusEffect,
    amplifier: u8,
    elapsed: u32,
  ) -> EffectInstance {
    EffectInstance {
      effect,
      amplifier,
      duration: Some(1000),
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed,
    }
  }

  #[test]
  fn spec_10_9_2_regeneration_heals_every_50_ticks_at_level_1() {
    let mut p = EffectPulse::default();
    p.accumulate(&at(StatusEffect::Regeneration, 0, 49), false);
    assert_eq!(p.heal, 0.0);
    p.accumulate(&at(StatusEffect::Regeneration, 0, 50), false);
    assert_eq!(p.heal, 1.0);
  }

  #[test]
  fn spec_10_9_2_regeneration_interval_halves_per_amplifier() {
    let mut p = EffectPulse::default();
    p.accumulate(&at(StatusEffect::Regeneration, 1, 25), false);
    assert_eq!(p.heal, 1.0);
    p.accumulate(&at(StatusEffect::Regeneration, 6, 1), false);
    assert_eq!(p.heal, 2.0);
  }

  #[test]
  fn spec_10_9_2_undead_ignore_regeneration_and_poison() {
    let mut p = EffectPulse::default();
    p.accumulate(&at(StatusEffect::Regeneration, 0, 50), true);
    p.accumulate(&at(StatusEffect::Poison, 0, 25), true);
    assert_eq!(p, EffectPulse::default());
  }

  #[test]
  fn spec_10_9_2_poison_hits_every_25_ticks_at_level_1() {
    let mut p = EffectPulse::default();
    p.accumulate(&at(StatusEffect::Poison, 0, 24), false);
    assert_eq!(p.magic_damage, 0.0);
    p.accumulate(&at(StatusEffect::Poison, 0, 25), false);
    assert_eq!(p.magic_damage, 1.0);
  }

  #[test]
  fn spec_10_9_2_hunger_drains_0_005_per_level_every_tick() {
    let mut p = EffectPulse::default();
    p.accumulate(&at(StatusEffect::Hunger, 1, 1), false);
    assert!((p.exhaustion - 0.01).abs() < 1e-7);
  }
}
