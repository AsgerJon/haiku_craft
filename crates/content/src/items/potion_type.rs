//! PotionType: a base potion with its tier (Spec 10.11, 7.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{PotionBase, PotionEffect, PotionTier, StatusEffect};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tiers of a base that has only the plain form (Luck, the three
/// effect-less bases, and the four with no long or strong form).
const ONE_TIER: &[PotionTier] = &[PotionTier::Normal];

/// The tiers of a base with a long form and no strong form (Spec 10.11).
const LONG_TIER: &[PotionTier] = &[PotionTier::Normal, PotionTier::Long];

/// The tiers of a base with a strong form and no long form (Healing and
/// Harming, Spec 10.11).
const STRONG_TIER: &[PotionTier] = &[PotionTier::Normal, PotionTier::Strong];

/// The tiers of a base with all three forms (Spec 10.11).
const ALL_TIERS: &[PotionTier] = &[
  PotionTier::Normal,
  PotionTier::Long,
  PotionTier::Strong,
];

/// The potion types of Spec 10.11, Luck among them.
const TYPE_COUNT: usize = 46;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One potion type: a base and a tier (Spec 10.11). Only the 46 pairs
/// that Spec 10.11 names exist; `exists` tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PotionType {
  /// The base kind.
  pub base: PotionBase,
  /// The tier of the base.
  pub tier: PotionTier,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionType {
  /// The type of `base` at `tier`. It may name no potion; see `exists`.
  pub const fn new(base: PotionBase, tier: PotionTier) -> PotionType {
    PotionType { base, tier }
  }

  /// The tiers `base` has, in order (Spec 10.11).
  fn tiers(base: PotionBase) -> &'static [PotionTier] {
    match base {
      PotionBase::Water
      | PotionBase::Mundane
      | PotionBase::Thick
      | PotionBase::Awkward
      | PotionBase::Luck
      | PotionBase::WindCharged
      | PotionBase::Weaving
      | PotionBase::Oozing
      | PotionBase::Infested => ONE_TIER,
      PotionBase::NightVision
      | PotionBase::Invisibility
      | PotionBase::FireResistance
      | PotionBase::WaterBreathing
      | PotionBase::Weakness
      | PotionBase::SlowFalling => LONG_TIER,
      PotionBase::Healing | PotionBase::Harming => STRONG_TIER,
      PotionBase::Leaping
      | PotionBase::Swiftness
      | PotionBase::Slowness
      | PotionBase::TurtleMaster
      | PotionBase::Poison
      | PotionBase::Regeneration
      | PotionBase::Strength => ALL_TIERS,
    }
  }

  /// Whether this pair is one of the 46 potion types of Spec 10.11.
  pub fn exists(self) -> bool {
    PotionType::tiers(self.base).contains(&self.tier)
  }

  /// Every potion type, base by base, in the order of `PotionBase::ALL`.
  pub fn all() -> Vec<PotionType> {
    let mut out = Vec::with_capacity(TYPE_COUNT);
    for base in PotionBase::ALL {
      for &tier in PotionType::tiers(base) {
        out.push(PotionType { base, tier });
      }
    }
    out
  }

  /// The disk code of this type: its base's index times 3 plus its
  /// tier's index (APPROX: our own code, R402).
  ///
  /// # Panics
  ///
  /// When the pair is not one of the 46 potion types.
  pub fn code(self) -> u8 {
    assert!(self.exists(), "{self:?} is not a potion type");
    let base = PotionBase::ALL
      .iter()
      .position(|b| *b == self.base)
      .expect("every base is listed");
    let tier = PotionTier::ALL
      .iter()
      .position(|t| *t == self.tier)
      .expect("every tier is listed");
    (base * PotionTier::ALL.len() + tier) as u8
  }

  /// The potion type of a disk code from `code`, or None when the code
  /// names no potion type.
  pub fn from_code(code: u8) -> Option<PotionType> {
    let tiers = PotionTier::ALL.len();
    let base = *PotionBase::ALL.get(usize::from(code) / tiers)?;
    let tier = *PotionTier::ALL.get(usize::from(code) % tiers)?;
    let potion = PotionType { base, tier };
    potion.exists().then_some(potion)
  }

  /// The timed duration of this potion's effect, in ticks (Spec 10.11,
  /// 7.6.3), or None when the potion has no timed effect. Healing and
  /// Harming are instant (`is_instant`), and the effect-less potions
  /// have none.
  ///
  pub fn duration_ticks(self) -> Option<u32> {
    let row: [Option<u32>; 3] = match self.base {
      PotionBase::Water
      | PotionBase::Mundane
      | PotionBase::Thick
      | PotionBase::Awkward
      | PotionBase::Healing
      | PotionBase::Harming => [None, None, None],
      PotionBase::Luck => [Some(6000), None, None],
      PotionBase::Slowness => [Some(1800), Some(4800), Some(400)],
      PotionBase::TurtleMaster => [Some(400), Some(800), Some(400)],
      PotionBase::Poison => [Some(900), Some(1800), Some(432)],
      PotionBase::Regeneration => [Some(900), Some(1800), Some(450)],
      PotionBase::Weakness | PotionBase::SlowFalling => {
        [Some(1800), Some(4800), None]
      }
      PotionBase::WindCharged
      | PotionBase::Weaving
      | PotionBase::Oozing
      | PotionBase::Infested => [Some(3600), None, None],
      PotionBase::NightVision
      | PotionBase::Invisibility
      | PotionBase::FireResistance
      | PotionBase::WaterBreathing => [Some(3600), Some(9600), None],
      PotionBase::Leaping | PotionBase::Swiftness | PotionBase::Strength => {
        [Some(3600), Some(9600), Some(1800)]
      }
    };
    row[self.tier_index()]
  }

  /// Whether this potion acts at once (Healing and Harming, Spec 10.11).
  pub fn is_instant(self) -> bool {
    matches!(self.base, PotionBase::Healing | PotionBase::Harming)
  }

  /// The built status effect of this potion and its amplifier (Spec
  /// 10.11), or None when the effect is not built or the potion has
  /// several effects.
  ///
  /// Built: Fire Resistance, Regeneration, and Poison. The strong
  /// Regeneration and Poison are level II, amplifier 1. Turtle Master
  /// (Slowness and Resistance), Night Vision, Swiftness, and the other
  /// effects of Spec 10.9.2 are gaps, so they give None.
  pub fn status(self) -> Option<(StatusEffect, u8)> {
    let level = u8::from(self.tier == PotionTier::Strong);
    match self.base {
      PotionBase::FireResistance => Some((StatusEffect::FireResistance, 0)),
      PotionBase::Regeneration => Some((StatusEffect::Regeneration, level)),
      PotionBase::Poison => Some((StatusEffect::Poison, level)),
      _ => None,
    }
  }

  /// The effects a drunk potion of this type grants, with amplifiers and
  /// durations (Spec 10.10, 10.11). A strong form is one level up.
  ///
  /// APPROX: the table gives no level for the plain and long forms of
  /// Slowness, so they are level I, as are the other bases without a
  /// stated level. The bases with no effect built in v1 (Water, Mundane,
  /// Thick, Awkward, Water Breathing, Luck, Slow Falling, Wind Charged,
  /// Weaving, Oozing, Infested) give no effect.
  ///
  /// # Panics
  ///
  /// When a timed potion has no duration, which the table rules out.
  pub fn effects(self) -> Vec<PotionEffect> {
    let strong = self.tier == PotionTier::Strong;
    let level = u8::from(strong);
    let timed = |effect: StatusEffect, amplifier: u8| PotionEffect {
      effect,
      amplifier,
      ticks: self
        .duration_ticks()
        .expect("a timed potion has a duration"),
    };
    let instant = |effect: StatusEffect, amplifier: u8| PotionEffect {
      effect,
      amplifier,
      ticks: 0,
    };
    match self.base {
      PotionBase::NightVision => vec![timed(StatusEffect::NightVision, 0)],
      PotionBase::Invisibility => {
        vec![timed(StatusEffect::Invisibility, 0)]
      }
      PotionBase::Leaping => vec![timed(StatusEffect::JumpBoost, level)],
      PotionBase::Swiftness => vec![timed(StatusEffect::Speed, level)],
      PotionBase::Slowness => {
        let amplifier = if strong { 3 } else { 0 };
        vec![timed(StatusEffect::Slowness, amplifier)]
      }
      PotionBase::TurtleMaster => {
        // Slowness IV and Resistance III, or Slowness VI and Resistance
        // IV for the strong form (Spec 10.11).
        let (slow, resist) = if strong { (5, 3) } else { (3, 2) };
        vec![
          timed(StatusEffect::Slowness, slow),
          timed(StatusEffect::Resistance, resist),
        ]
      }
      PotionBase::Strength => vec![timed(StatusEffect::Strength, level)],
      PotionBase::Weakness => vec![timed(StatusEffect::Weakness, 0)],
      PotionBase::Healing => {
        vec![instant(StatusEffect::InstantHealth, level)]
      }
      PotionBase::Harming => {
        vec![instant(StatusEffect::InstantDamage, level)]
      }
      PotionBase::FireResistance => {
        vec![timed(StatusEffect::FireResistance, 0)]
      }
      PotionBase::Regeneration => {
        vec![timed(StatusEffect::Regeneration, level)]
      }
      PotionBase::Poison => vec![timed(StatusEffect::Poison, level)],
      PotionBase::Water
      | PotionBase::Mundane
      | PotionBase::Thick
      | PotionBase::Awkward
      | PotionBase::WaterBreathing
      | PotionBase::Luck
      | PotionBase::SlowFalling
      | PotionBase::WindCharged
      | PotionBase::Weaving
      | PotionBase::Oozing
      | PotionBase::Infested => Vec::new(),
    }
  }

  /// The index of this potion's tier, 0 for plain, 1 for long, 2 for
  /// strong.
  fn tier_index(self) -> usize {
    PotionTier::ALL
      .iter()
      .position(|t| *t == self.tier)
      .expect("every tier is listed")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn at(base: PotionBase, tier: PotionTier) -> PotionType {
    PotionType::new(base, tier)
  }

  #[test]
  fn r402_there_are_46_potion_types_and_they_round_trip_by_code() {
    let all = PotionType::all();
    assert_eq!(all.len(), 46, "Spec 10.11 names 46 types with Luck");
    for p in &all {
      assert!(p.exists());
      assert_eq!(PotionType::from_code(p.code()), Some(*p));
    }
    assert_eq!(PotionType::from_code(72), None, "past the last base");
  }

  #[test]
  fn r402_a_missing_tier_is_not_a_potion_type() {
    let no_strong_weakness = at(PotionBase::Weakness, PotionTier::Strong);
    assert!(!no_strong_weakness.exists(), "Weakness has no strong form");
    let long_healing = at(PotionBase::Healing, PotionTier::Long);
    assert!(!long_healing.exists(), "Healing has no long form");
  }

  #[test]
  fn r402_a_potion_has_its_duration_from_the_spec() {
    let night = at(PotionBase::NightVision, PotionTier::Normal);
    assert_eq!(night.duration_ticks(), Some(3600), "3:00 (Spec 10.11)");
    let long_night = at(PotionBase::NightVision, PotionTier::Long);
    assert_eq!(long_night.duration_ticks(), Some(9600), "8:00");
    let strong_strength = at(PotionBase::Strength, PotionTier::Strong);
    assert_eq!(strong_strength.duration_ticks(), Some(1800), "1:30");
    let poison = at(PotionBase::Poison, PotionTier::Strong);
    assert_eq!(poison.duration_ticks(), Some(432), "0:21.6");
    let regen = at(PotionBase::Regeneration, PotionTier::Normal);
    assert_eq!(regen.duration_ticks(), Some(900), "0:45");
    let slow = at(PotionBase::Slowness, PotionTier::Strong);
    assert_eq!(slow.duration_ticks(), Some(400), "0:20");
    let luck = at(PotionBase::Luck, PotionTier::Normal);
    assert_eq!(luck.duration_ticks(), Some(6000), "5:00");
  }

  #[test]
  fn r402_instant_and_effect_less_potions_have_no_timed_duration() {
    let heal = at(PotionBase::Healing, PotionTier::Strong);
    assert!(heal.is_instant());
    assert_eq!(heal.duration_ticks(), None);
    let water = at(PotionBase::Water, PotionTier::Normal);
    assert!(!water.is_instant());
    assert_eq!(water.duration_ticks(), None, "Water has no effect");
  }

  #[test]
  fn r402_only_fire_resistance_regeneration_and_poison_are_built() {
    let fire = at(PotionBase::FireResistance, PotionTier::Long);
    assert_eq!(fire.status(), Some((StatusEffect::FireResistance, 0)));
    let strong_regen = at(PotionBase::Regeneration, PotionTier::Strong);
    assert_eq!(strong_regen.status(), Some((StatusEffect::Regeneration, 1)));
    let poison = at(PotionBase::Poison, PotionTier::Normal);
    assert_eq!(poison.status(), Some((StatusEffect::Poison, 0)));
    let night = at(PotionBase::NightVision, PotionTier::Normal);
    assert_eq!(night.status(), None, "Night Vision is a gap");
  }

  #[test]
  fn spec_10_11_drunk_potion_effects_carry_level_and_duration() {
    let slow = at(PotionBase::Slowness, PotionTier::Strong);
    let want = vec![PotionEffect {
      effect: StatusEffect::Slowness,
      amplifier: 3,
      ticks: 400,
    }];
    assert_eq!(slow.effects(), want, "Slowness IV for 0:20");
    let turtle = at(PotionBase::TurtleMaster, PotionTier::Long);
    let turtle_effects = turtle.effects();
    assert_eq!(turtle_effects.len(), 2, "Slowness and Resistance");
    assert_eq!(turtle_effects[0].ticks, 800, "0:40");
    assert_eq!(turtle_effects[1].amplifier, 2, "Resistance III");
    let heal = at(PotionBase::Healing, PotionTier::Strong);
    let heal_effects = heal.effects();
    assert_eq!(heal_effects[0].effect, StatusEffect::InstantHealth);
    assert_eq!(heal_effects[0].amplifier, 1, "Instant Health II");
    assert_eq!(heal_effects[0].ticks, 0, "instant");
    let water = at(PotionBase::Water, PotionTier::Normal);
    assert!(water.effects().is_empty(), "Water has no effect");
  }
}
