//! Potion doses on a creature (potion spec, Effect application; creature
//! spec 3.5; R548).
//!
//! A creature takes a dose by the same merge rule as the player
//! (`ActiveEffects::add`). What each effect does to a creature:
//!
//! - Instant Health heals 4 points per doubling of its level, times the
//!   strength of the dose. It harms the undead instead.
//! - Instant Damage deals 6 points of magic damage per doubling of its
//!   level, times the strength. It heals the undead instead.
//! - Regeneration heals a point at its interval, up to full health.
//!   Poison deals a point of magic damage at its interval and never takes
//!   the last point of health. The undead take neither, and a dose of
//!   either is not kept on them.
//! - Speed and Slowness change the walking pace, and the flight of a vex,
//!   by 20 and 15 percent a level. They do not move the body of a dead
//!   creature.
//! - Jump Boost raises the safe fall distance by a block a level. The
//!   creatures here have no jump that it could raise.
//! - Strength and Weakness add 3 and take 4 points a level from a blow by
//!   hand, which never falls below 0. A skeleton's arrow and a creeper's
//!   blast are not changed.
//! - Resistance takes 20 percent a level off the damage it lets through
//!   (`Mob::hurt`, as before R548).
//! - Fire Resistance refuses the damage of the fire category: fire,
//!   burning, lava and the hot floor. The creature still shows as burning.
//! - Invisibility hides the creature's body from the renderer. It does
//!   not change what the creature does.
//!
//! Absorption, Hunger, Nausea, Night Vision, Water Breathing, Slow
//! Falling, Luck, Wind Charged, Weaving, Oozing and Infested are kept and
//! timed on a creature and do nothing to it: creatures have no
//! absorption, hunger, view or breath.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Dose, PotionEffect, StatusEffect};
use haiku_player::EffectInstance;

use super::Mob;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Health that Poison never takes a creature below (Spec 10.9.2, L4931).
pub(super) const POISON_FLOOR: f32 = 1.0;

/// Health that Instant Health heals at amplifier 0 (Spec 10.9.2, L4919).
const INSTANT_HEALTH_BASE: f32 = 4.0;

/// Magic damage that Instant Damage deals at amplifier 0 (Spec 10.9.2,
/// L4920).
const INSTANT_DAMAGE_BASE: f32 = 6.0;

/// The strength of an instant effect that arrives as a timed dose, which
/// is how a tipped arrow delivers one: it acts once in full (potion spec,
/// Effect application).
const FULL_STRENGTH: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// Gives the creature one dose of a potion effect, as a splash potion,
  /// a lingering cloud or a tipped arrow delivers it (R548). `undead` is
  /// the undead flag of the creature's roster row.
  ///
  /// A timed dose joins the creature's effects by the merge rule of the
  /// potion spec. An instant dose acts once at its strength, and so does
  /// a timed dose of an instant effect, at full strength. Healing is
  /// applied here, up to full health. The result is the magic damage the
  /// dose deals, 0 for none: the store deals it through its `hurt`, so
  /// that a kill drops its loot and its credit is kept.
  ///
  /// The undead take Instant Health as harm and Instant Damage as
  /// healing, and are immune to Poison and Regeneration, which are not
  /// kept on them (creature spec 3.5). A dead creature takes nothing.
  ///
  /// APPROX: the documents say that the two instant effects are turned
  /// around for the undead and give no amount, so each keeps its own
  /// points: Instant Health I deals 4 to a zombie, and Instant Damage I
  /// heals it by 6.
  pub(crate) fn take_dose(&mut self, dose: Dose, undead: bool) -> f32 {
    if self.health <= 0.0 {
      return 0.0;
    }
    match dose {
      Dose::Timed {
        effect,
        amplifier,
        ticks,
      } => {
        if effect.is_instant() {
          return self.take_instant(effect, amplifier, FULL_STRENGTH, undead);
        }
        if !(undead && spares_undead(effect)) {
          self.effects.add(EffectInstance::timed(effect, amplifier, ticks));
        }
        0.0
      }
      Dose::Instant {
        effect,
        amplifier,
        strength,
      } => self.take_instant(effect, amplifier, strength, undead),
    }
  }

  /// Whether none of `effects` can affect the creature, `undead` being
  /// the undead flag of its roster row: the undead are immune to Poison
  /// and Regeneration (creature spec 3.5). A cloud skips such a creature
  /// and is not used up by it (L5015; R548).
  pub(crate) fn is_proof(
    &self,
    effects: &[PotionEffect],
    undead: bool,
  ) -> bool {
    undead && effects.iter().all(|fx| spares_undead(fx.effect))
  }

  /// Whether Fire Resistance shields the creature from the damage of the
  /// fire category (Spec 10.9.2; R548).
  pub(super) fn resists_fire(&self) -> bool {
    self.effects.get(StatusEffect::FireResistance).is_some()
  }

  /// Applies an instant effect once at `strength`, from 0 to 1: the
  /// points are `floor(strength x amount + 0.5)`, with the amount 4 per
  /// doubling of the level for Instant Health and 6 for Instant Damage
  /// (Spec 10.9.2, 10.12.1). Healing is applied, and the damage is
  /// returned for the store to deal.
  ///
  /// # Panics
  ///
  /// When `effect` is not an instant effect.
  fn take_instant(
    &mut self,
    effect: StatusEffect,
    amplifier: u8,
    strength: f64,
    undead: bool,
  ) -> f32 {
    let (base, heals) = match effect {
      StatusEffect::InstantHealth => (INSTANT_HEALTH_BASE, !undead),
      StatusEffect::InstantDamage => (INSTANT_DAMAGE_BASE, undead),
      other => panic!("{other:?} is not an instant effect"),
    };
    let amount = base * 2_f32.powi(i32::from(amplifier));
    let points = (strength * f64::from(amount) + 0.5).floor() as f32;
    if heals {
      self.health = (self.health + points).min(self.max_health);
      0.0
    } else {
      points
    }
  }
}

/// Whether the undead are immune to `effect` (creature spec 3.5: Poison
/// and Regeneration).
fn spares_undead(effect: StatusEffect) -> bool {
  matches!(effect, StatusEffect::Poison | StatusEffect::Regeneration)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    Content, DamageSource, DamageType, MobAttack, MobKind, PotionBase,
    PotionTier, PotionType,
  };
  use haiku_core::Rng;

  use super::*;

  /// A fresh creature of `kind`. A zombie is made an adult, so that its
  /// figures are the roster's.
  fn creature(kind: MobKind) -> Mob {
    let mut mob = Mob::new(kind, Content::get(), &mut Rng::new(548));
    mob.growth = 0;
    mob
  }

  /// The first effect of the potion type `base` at `tier`.
  fn effect_of(
    base: PotionBase,
    tier: PotionTier,
  ) -> haiku_content::PotionEffect {
    PotionType::new(base, tier).effects()[0]
  }

  /// An instant dose of `effect` at level I and `strength`.
  fn instant(effect: StatusEffect, strength: f64) -> Dose {
    Dose::Instant {
      effect,
      amplifier: 0,
      strength,
    }
  }

  /// An Instant Health dose at level I and `strength`.
  fn heal(strength: f64) -> Dose {
    instant(StatusEffect::InstantHealth, strength)
  }

  /// An Instant Damage dose at level I and `strength`.
  fn harm(strength: f64) -> Dose {
    instant(StatusEffect::InstantDamage, strength)
  }

  /// A timed dose of `effect` at `amplifier` for `ticks`.
  fn timed(effect: StatusEffect, amplifier: u8, ticks: u32) -> Dose {
    Dose::Timed {
      effect,
      amplifier,
      ticks,
    }
  }

  #[test]
  fn r548_instant_health_heals_the_living_up_to_full_health() {
    let mut pig = creature(MobKind::Pig);
    let full = pig.max_health();
    pig.health = 3.0;
    let dealt = pig.take_dose(heal(1.0), false);
    assert_eq!(dealt, 0.0);
    assert_eq!(pig.health, 7.0, "level I heals 4");
    pig.take_dose(heal(0.5), false);
    assert_eq!(pig.health, 9.0, "half strength heals 2");
    let strong = Dose::Instant {
      effect: StatusEffect::InstantHealth,
      amplifier: 1,
      strength: 1.0,
    };
    pig.take_dose(strong, false);
    assert_eq!(pig.health, full, "level II heals 8, capped at full");
  }

  #[test]
  fn r548_instant_damage_is_returned_as_magic_harm_for_the_living() {
    let mut pig = creature(MobKind::Pig);
    let before = pig.health;
    let full = pig.take_dose(harm(1.0), false);
    assert_eq!(full, 6.0, "level I deals 6");
    assert_eq!(pig.health, before, "the store deals it, not the dose");
    let half = pig.take_dose(harm(0.5), false);
    assert_eq!(half, 3.0);
    // floor(0.3 x 6 + 0.5) is 2.
    let weak = pig.take_dose(harm(0.3), false);
    assert_eq!(weak, 2.0);
  }

  #[test]
  fn r548_the_instant_effects_are_turned_around_for_the_undead() {
    let content = Content::get();
    assert!(content.mob(MobKind::Zombie).undead, "creature spec 3.5");
    let mut zombie = creature(MobKind::Zombie);
    zombie.health = 10.0;
    let dealt = zombie.take_dose(heal(1.0), true);
    assert_eq!(dealt, 4.0, "healing harms the undead by its own points");
    assert_eq!(zombie.health, 10.0);
    let none = zombie.take_dose(harm(1.0), true);
    assert_eq!(none, 0.0);
    assert_eq!(zombie.health, 16.0, "harming heals the undead by 6");
  }

  #[test]
  fn r548_a_tipped_arrows_instant_effect_acts_once_in_full() {
    let heal = effect_of(PotionBase::Healing, PotionTier::Strong);
    let dose = Dose::arrow(&heal);
    let mut cow = creature(MobKind::Cow);
    cow.health = 1.0;
    assert_eq!(cow.take_dose(dose, false), 0.0);
    assert_eq!(cow.health, 9.0, "Instant Health II heals 8 at strength 1");
    assert!(cow.effects.all().is_empty(), "nothing is kept");
  }

  #[test]
  fn r548_a_timed_dose_joins_the_effects_by_the_merge_rule() {
    let mut cow = creature(MobKind::Cow);
    cow.take_dose(timed(StatusEffect::Speed, 0, 400), false);
    cow.take_dose(timed(StatusEffect::Speed, 0, 900), false);
    let speed = cow.effects.get(StatusEffect::Speed).expect("kept");
    assert_eq!((speed.amplifier, speed.duration), (0, Some(900)));
    // A stronger and shorter dose takes over and hides the longer one.
    cow.take_dose(timed(StatusEffect::Speed, 1, 100), false);
    let speed = cow.effects.get(StatusEffect::Speed).expect("kept");
    assert_eq!((speed.amplifier, speed.duration), (1, Some(100)));
    assert!(speed.hidden.is_some(), "the longer one waits underneath");
  }

  #[test]
  fn r548_the_undead_keep_no_poison_and_no_regeneration() {
    let mut zombie = creature(MobKind::Zombie);
    zombie.take_dose(timed(StatusEffect::Poison, 0, 900), true);
    zombie.take_dose(timed(StatusEffect::Regeneration, 0, 900), true);
    zombie.take_dose(timed(StatusEffect::Slowness, 0, 900), true);
    assert!(zombie.effects.get(StatusEffect::Poison).is_none());
    assert!(zombie.effects.get(StatusEffect::Regeneration).is_none());
    assert!(zombie.effects.get(StatusEffect::Slowness).is_some());
    let mut pig = creature(MobKind::Pig);
    pig.take_dose(timed(StatusEffect::Poison, 0, 900), false);
    assert!(pig.effects.get(StatusEffect::Poison).is_some());
  }

  #[test]
  fn r548_jump_boost_raises_the_safe_fall_of_a_creature() {
    let content = Content::get();
    let mut pig = creature(MobKind::Pig);
    pig.land(5.0, None, true, content);
    assert_eq!(pig.take_harm(), vec![(DamageType::Fall, 2.0)]);
    // Level II makes 5 blocks safe instead of 3.
    pig.take_dose(timed(StatusEffect::JumpBoost, 1, 1800), false);
    pig.land(5.0, None, true, content);
    assert!(pig.take_harm().is_empty(), "5 blocks are safe");
    pig.land(6.0, None, true, content);
    assert_eq!(pig.take_harm(), vec![(DamageType::Fall, 1.0)]);
  }

  #[test]
  fn r548_a_dead_creature_takes_no_dose() {
    let mut pig = creature(MobKind::Pig);
    pig.health = 0.0;
    let dealt = pig.take_dose(harm(1.0), false);
    assert_eq!(dealt, 0.0);
    pig.take_dose(heal(1.0), false);
    pig.take_dose(timed(StatusEffect::Speed, 0, 100), false);
    assert_eq!(pig.health, 0.0);
    assert!(pig.effects.all().is_empty());
  }

  #[test]
  fn r548_poison_never_takes_the_last_point_of_a_creature() {
    let mut pig = creature(MobKind::Pig);
    pig.health = 3.0;
    pig.take_dose(timed(StatusEffect::Poison, 0, 900), false);
    let mut taken = 0.0;
    for _ in 0..900 {
      pig.tick_effects(false);
      for (kind, points) in pig.take_harm() {
        assert_eq!(kind, DamageType::Magic);
        // The store deals the queued harm; here it is taken at once.
        pig.health -= points;
        taken += points;
      }
    }
    assert_eq!(taken, 2.0, "two points, and the last one is left");
    assert_eq!(pig.health, 1.0);
  }

  #[test]
  fn r548_strength_and_weakness_change_a_blow_by_hand() {
    let content = Content::get();
    let def = content.mob(MobKind::Zombie);
    let MobAttack::Melee { damage } = def.attack else {
      panic!("a zombie strikes by hand");
    };
    let mut zombie = creature(MobKind::Zombie);
    zombie.clear_equipment();
    assert_eq!(zombie.blow_damage(def, content), damage);
    zombie.take_dose(timed(StatusEffect::Strength, 1, 100), true);
    assert_eq!(zombie.blow_damage(def, content), damage + 6.0);
    zombie.effects.clear();
    zombie.take_dose(timed(StatusEffect::Weakness, 0, 100), true);
    assert_eq!(zombie.blow_damage(def, content), 0.0, "3 less 4 is 0");
  }

  #[test]
  fn r548_fire_resistance_refuses_fire_and_lets_other_harm_through() {
    let content = Content::get();
    let mut pig = creature(MobKind::Pig);
    assert!(!pig.resists_fire());
    pig.take_dose(timed(StatusEffect::FireResistance, 0, 3600), false);
    assert!(pig.resists_fire());
    let before = pig.health;
    for kind in [DamageType::OnFire, DamageType::InFire, DamageType::Lava] {
      let burn = pig.hurt(&DamageSource::new(kind), 4.0, content);
      assert!(burn.is_none(), "{kind:?} is refused");
    }
    assert_eq!(pig.health, before);
    let fall = pig.hurt(&DamageSource::new(DamageType::Fall), 2.0, content);
    assert!(fall.is_some_and(|out| out.dealt == 2.0));
  }
}
