//! Dose: what one potion effect becomes when a form delivers it (potion
//! spec, Forms and Effect application; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{PotionEffect, PotionForm, StatusEffect};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The splash potion's reach: the squared distance below which a living
/// entity is affected, 16 for the 4 blocks of the spec's formula
/// `p = 1 - sqrt(d^2) / 4` (potion spec, Forms, Splash potion).
const SPLASH_REACH_SQ: f64 = 16.0;

/// The distance at which the proximity falls to 0, in blocks (potion
/// spec, Forms, Splash potion).
const SPLASH_REACH: f64 = 4.0;

/// A splash effect whose duration is this many ticks or fewer is not
/// applied (potion spec, Forms, Splash potion).
const SPLASH_MIN_TICKS: u32 = 20;

/// The strength an instant effect has when drunk (potion spec, Effect
/// application).
const DRUNK_STRENGTH: f64 = 1.0;

/// The strength an instant effect has from one use of a cloud (potion
/// spec, Forms, Lingering potion).
const CLOUD_STRENGTH: f64 = 0.5;

/// The duration an instant effect gets from a tipped arrow, in ticks
/// (potion spec, Effect application: "an ordinary 1-tick effect").
const ARROW_INSTANT_TICKS: u32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One effect as a form delivers it to one target (potion spec, Forms).
///
/// The delivery code (drinking in haiku_player; the thrown potion, the
/// cloud and the arrow in haiku_mobs, R548) builds these with `drunk`,
/// `splash`, `cloud` and `arrow`, and the target applies them: a `Timed`
/// dose joins its effects by the merge rule of "Effect application", an
/// `Instant` dose acts once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Dose {
  /// An effect that lasts: it joins the target's effects for `ticks`.
  Timed {
    /// The effect.
    effect: StatusEffect,
    /// The amplifier, from 0.
    amplifier: u8,
    /// The scaled duration in ticks, at least 1.
    ticks: u32,
  },
  /// An instant effect that acts once at `strength`, 1 for a full one.
  Instant {
    /// The effect (Instant Health or Instant Damage).
    effect: StatusEffect,
    /// The amplifier, from 0.
    amplifier: u8,
    /// The strength, from 0 to 1: 1 drunk, the proximity for a splash,
    /// 0.5 from a cloud.
    strength: f64,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Dose {
  /// The scaled duration of `ticks` at `scale`: `max(floor(ticks x
  /// scale), 1)` (potion spec, Forms).
  pub fn scaled_ticks(ticks: u32, scale: f64) -> u32 {
    let scaled = (f64::from(ticks) * scale).floor();
    (scaled as u32).max(1)
  }

  /// The same for a duration that may be infinite: an infinite duration
  /// (None) stays infinite (potion spec, Forms).
  pub fn scaled_duration(
    duration: Option<u32>,
    scale: f64,
  ) -> Option<u32> {
    duration.map(|ticks| Dose::scaled_ticks(ticks, scale))
  }

  /// The proximity p of a target whose box is `distance_sq` (the squared
  /// distance between the potion's box and the target's box) away, which
  /// is `p = 1 - sqrt(d^2) / 4`, or None at 16 and beyond, where the
  /// target is out of reach (potion spec, Forms, Splash potion). A direct
  /// hit has p of 1.
  pub fn splash_proximity(distance_sq: f64) -> Option<f64> {
    assert!(distance_sq >= 0.0, "a squared distance is not negative");
    if distance_sq >= SPLASH_REACH_SQ {
      return None;
    }
    Some(1.0 - distance_sq.sqrt() / SPLASH_REACH)
  }

  /// The duration of a timed effect of `ticks` at proximity `p` and form
  /// scale `scale`: `t = floor(p x ticks x scale + 0.5)`, or None when
  /// `t` is 20 or less, which is not applied (potion spec, Forms,
  /// Splash potion).
  pub fn splash_ticks(p: f64, ticks: u32, scale: f64) -> Option<u32> {
    let t = (p * f64::from(ticks) * scale + 0.5).floor();
    let t = t as u32;
    (t > SPLASH_MIN_TICKS).then_some(t)
  }

  /// The dose of `fx` when drunk: a timed effect at its full duration
  /// (scale 1), an instant one at strength 1 (potion spec, Forms and
  /// Effect application).
  pub fn drunk(fx: &PotionEffect) -> Dose {
    if fx.is_instant() {
      return Dose::Instant {
        effect: fx.effect,
        amplifier: fx.amplifier,
        strength: DRUNK_STRENGTH,
      };
    }
    Dose::Timed {
      effect: fx.effect,
      amplifier: fx.amplifier,
      ticks: Dose::scaled_ticks(
        fx.ticks,
        PotionForm::Ordinary.duration_scale(),
      ),
    }
  }

  /// The dose of `fx` for a target `distance_sq` away from a shattered
  /// splash potion, or None when the target is out of reach or the timed
  /// effect is too short to apply (potion spec, Forms, Splash potion).
  /// An instant effect applies once with strength p.
  pub fn splash(fx: &PotionEffect, distance_sq: f64) -> Option<Dose> {
    let p = Dose::splash_proximity(distance_sq)?;
    if fx.is_instant() {
      return Some(Dose::Instant {
        effect: fx.effect,
        amplifier: fx.amplifier,
        strength: p,
      });
    }
    let ticks =
      Dose::splash_ticks(p, fx.ticks, PotionForm::Splash.duration_scale())?;
    Some(Dose::Timed {
      effect: fx.effect,
      amplifier: fx.amplifier,
      ticks,
    })
  }

  /// The dose of `fx` for one use of a lingering cloud: timed effects at
  /// scale 0.25, instant ones at strength 0.5 (potion spec, Forms,
  /// Lingering potion).
  pub fn cloud(fx: &PotionEffect) -> Dose {
    if fx.is_instant() {
      return Dose::Instant {
        effect: fx.effect,
        amplifier: fx.amplifier,
        strength: CLOUD_STRENGTH,
      };
    }
    Dose::Timed {
      effect: fx.effect,
      amplifier: fx.amplifier,
      ticks: Dose::scaled_ticks(
        fx.ticks,
        PotionForm::Lingering.duration_scale(),
      ),
    }
  }

  /// The dose of `fx` for a tipped arrow that hurts a living entity:
  /// timed effects at scale 0.125, and an instant effect as an ordinary
  /// 1-tick effect, which also acts once (potion spec, Forms and Effect
  /// application).
  pub fn arrow(fx: &PotionEffect) -> Dose {
    if fx.is_instant() {
      return Dose::Timed {
        effect: fx.effect,
        amplifier: fx.amplifier,
        ticks: ARROW_INSTANT_TICKS,
      };
    }
    Dose::Timed {
      effect: fx.effect,
      amplifier: fx.amplifier,
      ticks: Dose::scaled_ticks(
        fx.ticks,
        PotionForm::TippedArrow.duration_scale(),
      ),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{PotionBase, PotionTier, PotionType};

  fn effect_of(base: PotionBase, tier: PotionTier) -> PotionEffect {
    PotionType::new(base, tier).effects()[0]
  }

  #[test]
  fn r547_a_scaled_duration_is_floored_and_never_below_one() {
    assert_eq!(Dose::scaled_ticks(3600, 0.25), 900, "3:00 gives 0:45");
    assert_eq!(Dose::scaled_ticks(3600, 0.125), 450, "3:00 gives 0:22.5");
    assert_eq!(Dose::scaled_ticks(432, 0.125), 54);
    assert_eq!(Dose::scaled_ticks(7, 0.125), 1, "floor 0 rises to 1");
    assert_eq!(Dose::scaled_ticks(1, 0.25), 1);
    assert_eq!(Dose::scaled_duration(None, 0.125), None, "stays infinite");
    assert_eq!(Dose::scaled_duration(Some(80), 0.25), Some(20));
  }

  #[test]
  fn r547_the_splash_proximity_is_one_minus_distance_over_four() {
    assert_eq!(Dose::splash_proximity(0.0), Some(1.0), "a direct hit");
    assert_eq!(Dose::splash_proximity(4.0), Some(0.5), "2 blocks away");
    let almost = Dose::splash_proximity(15.99).expect("within reach");
    assert!(almost > 0.0 && almost < 0.01);
    assert_eq!(Dose::splash_proximity(16.0), None, "4 blocks is out");
    assert_eq!(Dose::splash_proximity(100.0), None);
  }

  #[test]
  fn r547_a_splash_duration_rounds_and_drops_at_twenty_ticks() {
    assert_eq!(Dose::splash_ticks(1.0, 3600, 1.0), Some(3600));
    assert_eq!(Dose::splash_ticks(0.5, 3600, 1.0), Some(1800));
    // 0.5 x 47 + 0.5 = 24.0 gives 24, and 0.5 x 3 + 0.5 = 2 is cut.
    assert_eq!(Dose::splash_ticks(0.5, 47, 1.0), Some(24));
    // floor(0.5 x 41 + 0.5) = 21 applies; floor(0.5 x 40 + 0.5) = 20
    // does not.
    assert_eq!(Dose::splash_ticks(0.5, 41, 1.0), Some(21));
    assert_eq!(Dose::splash_ticks(0.5, 40, 1.0), None);
    assert_eq!(Dose::splash_ticks(0.01, 3600, 1.0), Some(36));
    assert_eq!(Dose::splash_ticks(0.005, 3600, 1.0), None, "18 ticks");
  }

  #[test]
  fn r547_each_form_makes_its_dose_of_a_timed_effect() {
    let night = effect_of(PotionBase::NightVision, PotionTier::Normal);
    let timed = |ticks: u32| Dose::Timed {
      effect: StatusEffect::NightVision,
      amplifier: 0,
      ticks,
    };
    assert_eq!(Dose::drunk(&night), timed(3600));
    assert_eq!(Dose::splash(&night, 0.0), Some(timed(3600)));
    assert_eq!(Dose::splash(&night, 4.0), Some(timed(1800)));
    assert_eq!(Dose::splash(&night, 16.0), None);
    assert_eq!(Dose::cloud(&night), timed(900), "0:45 a use");
    assert_eq!(Dose::arrow(&night), timed(450), "0:22.5");
  }

  #[test]
  fn r547_each_form_makes_its_dose_of_an_instant_effect() {
    let heal = effect_of(PotionBase::Healing, PotionTier::Strong);
    let instant = |strength: f64| Dose::Instant {
      effect: StatusEffect::InstantHealth,
      amplifier: 1,
      strength,
    };
    assert_eq!(Dose::drunk(&heal), instant(1.0));
    assert_eq!(Dose::splash(&heal, 0.0), Some(instant(1.0)));
    assert_eq!(Dose::splash(&heal, 4.0), Some(instant(0.5)));
    assert_eq!(Dose::cloud(&heal), instant(0.5));
    assert_eq!(
      Dose::arrow(&heal),
      Dose::Timed {
        effect: StatusEffect::InstantHealth,
        amplifier: 1,
        ticks: 1,
      },
      "an arrow adds it as an ordinary 1-tick effect"
    );
  }
}
