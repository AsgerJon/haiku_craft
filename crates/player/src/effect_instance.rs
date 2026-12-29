//! EffectInstance: one status effect on a target (Spec 10.9.1, 6.8.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::mem;

use haiku_content::{FoodEffect, StatusEffect};
use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Cycle length of the `elapsed` counter, 600 ticks (own value, R91).
///
/// A multiple of every period of Spec 10.9.2 (50, 25, 12, 6, 3 and 1, and
/// for Wither 40, 20, 10, 5, 2 and 1), so wrapping the counter keeps each
/// periodic effect on its phase. It was 300 before Wither came (R596), and
/// a saved counter is below either.
pub(crate) const PHASE_PERIOD: u32 = 600;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One status effect on a target, with its strength and timing.
///
/// The amplifier is stored from 0; the level shown is amplifier plus 1
/// (Spec 10.9.1). `duration` is the ticks left, or None when infinite.
/// A weaker instance kept under a stronger one sits in `hidden` and
/// resumes when the stronger one ends.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectInstance {
  /// The effect.
  pub effect: StatusEffect,
  /// The amplifier, from 0 (Spec 10.9.1).
  pub amplifier: u8,
  /// Ticks left, or None for an infinite effect (Spec 10.9.1).
  pub duration: Option<u32>,
  /// Whether the effect is ambient, from beacons and conduits.
  pub ambient: bool,
  /// Whether the effect shows particles.
  pub show_particles: bool,
  /// Whether the effect shows its icon.
  pub show_icon: bool,
  /// The weaker or shorter instance this one hides, if any.
  pub hidden: Option<Box<EffectInstance>>,
  /// Ticks since the instance started, modulo 600.
  ///
  /// APPROX: our own phase counter for the periodic actions of Spec
  /// 10.9.2, which give the intervals but no counter. Wrapping at 600
  /// keeps every phase, since 600 is a multiple of each interval.
  pub elapsed: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EffectInstance {
  /// The instance a food grants when its chance roll succeeds (6.8.4).
  ///
  /// The effect is not ambient, and its particles and icon show. The
  /// roll always draws one value from `rng`, so the stream advances
  /// the same way for every food. Returns None when the roll fails.
  ///
  /// # Panics
  ///
  /// When the food's chance is outside 0 to 1, or NaN.
  pub(crate) fn from_food(
    fx: &FoodEffect,
    rng: &mut Rng,
  ) -> Option<EffectInstance> {
    if !rng.chance(f64::from(fx.chance)) {
      return None;
    }
    Some(EffectInstance {
      effect: fx.effect,
      amplifier: fx.amplifier,
      duration: Some(fx.ticks),
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed: 0,
    })
  }

  /// A visible effect that lasts `ticks` ticks, as a potion, a splash, a
  /// cloud or a tipped arrow gives it (potion spec, Forms; R547). It is
  /// not ambient, and its particles and icon show.
  pub fn timed(
    effect: StatusEffect,
    amplifier: u8,
    ticks: u32,
  ) -> EffectInstance {
    EffectInstance {
      effect,
      amplifier,
      duration: Some(ticks),
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed: 0,
    }
  }

  /// Whether this instance has more ticks left than `other` (Spec
  /// 10.9.1). An infinite instance outlasts any finite one.
  pub(crate) fn outlasts(&self, other: &EffectInstance) -> bool {
    match (self.duration, other.duration) {
      (None, Some(_)) => true,
      (Some(a), Some(b)) => a > b,
      _ => false,
    }
  }

  /// Merges a new instance of the same effect into this one (10.9.1).
  ///
  /// APPROX (V): that a weaker instance with more time left waits, and then
  /// continues for whatever is left of its own time, is not confirmed for a
  /// player (suspicious stew document, 7.1 and 11.1; R596).
  ///
  /// Returns true when the active instance started or strengthened,
  /// which is when an effect with an on-start rule applies it.
  pub(crate) fn absorb(&mut self, new: EffectInstance) -> bool {
    if new.amplifier > self.amplifier {
      let shorter = self.outlasts(&new);
      let old = mem::replace(self, new);
      if shorter {
        self.hidden = Some(Box::new(old));
      } else {
        self.hidden = old.hidden;
      }
      return true;
    }
    if new.amplifier == self.amplifier {
      if new.outlasts(self) {
        self.duration = new.duration;
        self.ambient = new.ambient;
        self.show_particles = new.show_particles;
        self.show_icon = new.show_icon;
      }
      return false;
    }
    if new.outlasts(self) {
      match self.hidden.as_mut() {
        Some(hidden) => {
          hidden.absorb(new);
        }
        None => self.hidden = Some(Box::new(new)),
      }
    }
    false
  }

  /// Advances this instance and every hidden one by one tick.
  pub(crate) fn age(&mut self) {
    self.elapsed = (self.elapsed + 1) % PHASE_PERIOD;
    self.duration = self.duration.map(|d| d.saturating_sub(1));
    if let Some(hidden) = self.hidden.as_mut() {
      hidden.age();
    }
  }

  /// Whether the countdown has reached 0. Of the effects that
  /// `ActiveEffects::shown` lists, these are the ones that have ended.
  pub fn is_spent(&self) -> bool {
    self.duration == Some(0)
  }

  /// Whether the effect has an icon: one whose particles are hidden has
  /// none (SS 8; R597).
  pub(crate) fn shows_icon(&self) -> bool {
    self.show_icon && self.show_particles
  }

  /// The instance that takes over once this one has run out.
  ///
  /// Walks the hidden chain and skips any hidden instance that has
  /// already run out. Returns None when nothing is left.
  pub(crate) fn successor(mut self) -> Option<EffectInstance> {
    let mut hidden = self.hidden.take();
    while let Some(boxed) = hidden {
      let mut candidate = *boxed;
      if !candidate.is_spent() {
        return Some(candidate);
      }
      hidden = candidate.hidden.take();
    }
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_6_8_4_certain_food_effect_always_applies() {
    let fx = FoodEffect {
      effect: StatusEffect::Poison,
      amplifier: 1,
      ticks: 100,
      chance: 1.0,
    };
    let mut rng = Rng::new(7);
    let e = EffectInstance::from_food(&fx, &mut rng)
      .expect("chance 1.0 always applies");
    assert_eq!(e.effect, StatusEffect::Poison);
    assert_eq!(e.amplifier, 1);
    assert_eq!(e.duration, Some(100));
    assert!(!e.ambient);
    assert!(e.show_particles && e.show_icon);
  }

  #[test]
  fn spec_6_8_4_impossible_food_effect_never_applies() {
    let fx = FoodEffect {
      effect: StatusEffect::Hunger,
      amplifier: 0,
      ticks: 600,
      chance: 0.0,
    };
    let mut rng = Rng::new(7);
    for _ in 0..100 {
      assert!(EffectInstance::from_food(&fx, &mut rng).is_none());
    }
  }
}
