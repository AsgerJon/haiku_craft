//! PotionType: a base potion with its tier (Spec 10.11, 7.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::{
  CustomPotion, PotionBase, PotionEffect, PotionTier, StatusEffect,
};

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
  /// The fixed colour of a potion with no visible effect (potion spec,
  /// Effect application, Colour; R547). APPROX: the spec gives the rule
  /// and no value, so this is a water blue of our own choice.
  pub const BASE_COLOR: Rgb = Rgb::from_hex(0x3F76E4);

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

  /// The effects of this potion type, with amplifiers and durations in
  /// ticks: the potion spec's Potion table, drinkable durations (R547).
  /// A strong form is one level up. The four base potions (Water,
  /// Mundane, Thick, Awkward) have none.
  ///
  /// The spec gives no level for the plain and long forms of the other
  /// bases, so they are level I (amplifier 0). Turtle Master is Slowness
  /// IV and Resistance III, or Slowness VI and Resistance IV when strong.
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
        let (slow, resist) = if strong { (5, 3) } else { (3, 2) };
        vec![
          timed(StatusEffect::Slowness, slow),
          timed(StatusEffect::Resistance, resist),
        ]
      }
      PotionBase::WaterBreathing => {
        vec![timed(StatusEffect::WaterBreathing, 0)]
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
      PotionBase::SlowFalling => vec![timed(StatusEffect::SlowFalling, 0)],
      PotionBase::Luck => vec![timed(StatusEffect::Luck, 0)],
      PotionBase::WindCharged => {
        vec![timed(StatusEffect::WindCharged, 0)]
      }
      PotionBase::Weaving => vec![timed(StatusEffect::Weaving, 0)],
      PotionBase::Oozing => vec![timed(StatusEffect::Oozing, 0)],
      PotionBase::Infested => vec![timed(StatusEffect::Infested, 0)],
      PotionBase::Water
      | PotionBase::Mundane
      | PotionBase::Thick
      | PotionBase::Awkward => Vec::new(),
    }
  }

  /// The registry id of this type, as the potion spec's table writes it:
  /// the base's name with `long_` or `strong_` in front, such as
  /// `strong_turtle_master` (R547).
  ///
  /// # Panics
  ///
  /// When the pair is not one of the 46 potion types.
  pub fn registry_id(self) -> String {
    assert!(self.exists(), "{self:?} is not a potion type");
    let prefix = match self.tier {
      PotionTier::Normal => "",
      PotionTier::Long => "long_",
      PotionTier::Strong => "strong_",
    };
    format!("{prefix}{}", self.base.registry_name())
  }

  /// The potion type whose registry id is `id`, or None for an id no
  /// type has (R547).
  pub fn from_registry_id(id: &str) -> Option<PotionType> {
    PotionType::all()
      .into_iter()
      .find(|potion| potion.registry_id() == id)
  }

  /// The colour of this potion's liquid (potion spec, Effect application,
  /// Colour; R547). A custom colour on `custom` wins. Otherwise it is the
  /// average of the colours of the visible effects of the type and of the
  /// custom effects, each weighted by its level (amplifier plus 1), each
  /// channel rounded to the nearest value. With no visible effect it is
  /// `PotionType::BASE_COLOR`.
  ///
  /// Every effect of a potion is visible: the spec names no hidden one.
  /// The effect colours are the table of `StatusEffect::color`.
  pub fn color(self, custom: Option<&CustomPotion>) -> Rgb {
    if let Some(color) = custom.and_then(|c| c.color) {
      return color;
    }
    let extra = custom.map_or(&[][..], |c| c.effects.as_slice());
    let mut sum = [0_u64; 3];
    let mut weights = 0_u64;
    for fx in self.effects().iter().chain(extra) {
      let weight = u64::from(fx.amplifier) + 1;
      let color = fx.effect.color();
      sum[0] += u64::from(color.r) * weight;
      sum[1] += u64::from(color.g) * weight;
      sum[2] += u64::from(color.b) * weight;
      weights += weight;
    }
    if weights == 0 {
      return PotionType::BASE_COLOR;
    }
    let mean = |total: u64| ((total + weights / 2) / weights) as u8;
    Rgb {
      r: mean(sum[0]),
      g: mean(sum[1]),
      b: mean(sum[2]),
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

  /// One row of the potion spec's Potion table: the registry id, its
  /// effects as (effect, amplifier) pairs and the duration in ticks, or
  /// None for an instant potion.
  type Row = (&'static str, &'static [(StatusEffect, u8)], Option<u32>);

  /// The potion spec's Potion table, 42 effect potions, row by row.
  const SPEC_TABLE: [Row; 42] = [
    ("night_vision", &[(StatusEffect::NightVision, 0)], Some(3600)),
    ("long_night_vision", &[(StatusEffect::NightVision, 0)], Some(9600)),
    ("invisibility", &[(StatusEffect::Invisibility, 0)], Some(3600)),
    ("long_invisibility", &[(StatusEffect::Invisibility, 0)], Some(9600)),
    ("leaping", &[(StatusEffect::JumpBoost, 0)], Some(3600)),
    ("long_leaping", &[(StatusEffect::JumpBoost, 0)], Some(9600)),
    ("strong_leaping", &[(StatusEffect::JumpBoost, 1)], Some(1800)),
    ("fire_resistance", &[(StatusEffect::FireResistance, 0)], Some(3600)),
    (
      "long_fire_resistance",
      &[(StatusEffect::FireResistance, 0)],
      Some(9600),
    ),
    ("swiftness", &[(StatusEffect::Speed, 0)], Some(3600)),
    ("long_swiftness", &[(StatusEffect::Speed, 0)], Some(9600)),
    ("strong_swiftness", &[(StatusEffect::Speed, 1)], Some(1800)),
    ("slowness", &[(StatusEffect::Slowness, 0)], Some(1800)),
    ("long_slowness", &[(StatusEffect::Slowness, 0)], Some(4800)),
    ("strong_slowness", &[(StatusEffect::Slowness, 3)], Some(400)),
    (
      "turtle_master",
      &[(StatusEffect::Slowness, 3), (StatusEffect::Resistance, 2)],
      Some(400),
    ),
    (
      "long_turtle_master",
      &[(StatusEffect::Slowness, 3), (StatusEffect::Resistance, 2)],
      Some(800),
    ),
    (
      "strong_turtle_master",
      &[(StatusEffect::Slowness, 5), (StatusEffect::Resistance, 3)],
      Some(400),
    ),
    (
      "water_breathing",
      &[(StatusEffect::WaterBreathing, 0)],
      Some(3600),
    ),
    (
      "long_water_breathing",
      &[(StatusEffect::WaterBreathing, 0)],
      Some(9600),
    ),
    ("healing", &[(StatusEffect::InstantHealth, 0)], None),
    ("strong_healing", &[(StatusEffect::InstantHealth, 1)], None),
    ("harming", &[(StatusEffect::InstantDamage, 0)], None),
    ("strong_harming", &[(StatusEffect::InstantDamage, 1)], None),
    ("poison", &[(StatusEffect::Poison, 0)], Some(900)),
    ("long_poison", &[(StatusEffect::Poison, 0)], Some(1800)),
    ("strong_poison", &[(StatusEffect::Poison, 1)], Some(432)),
    ("regeneration", &[(StatusEffect::Regeneration, 0)], Some(900)),
    (
      "long_regeneration",
      &[(StatusEffect::Regeneration, 0)],
      Some(1800),
    ),
    (
      "strong_regeneration",
      &[(StatusEffect::Regeneration, 1)],
      Some(450),
    ),
    ("strength", &[(StatusEffect::Strength, 0)], Some(3600)),
    ("long_strength", &[(StatusEffect::Strength, 0)], Some(9600)),
    ("strong_strength", &[(StatusEffect::Strength, 1)], Some(1800)),
    ("weakness", &[(StatusEffect::Weakness, 0)], Some(1800)),
    ("long_weakness", &[(StatusEffect::Weakness, 0)], Some(4800)),
    ("luck", &[(StatusEffect::Luck, 0)], Some(6000)),
    ("slow_falling", &[(StatusEffect::SlowFalling, 0)], Some(1800)),
    (
      "long_slow_falling",
      &[(StatusEffect::SlowFalling, 0)],
      Some(4800),
    ),
    ("wind_charged", &[(StatusEffect::WindCharged, 0)], Some(3600)),
    ("weaving", &[(StatusEffect::Weaving, 0)], Some(3600)),
    ("oozing", &[(StatusEffect::Oozing, 0)], Some(3600)),
    ("infested", &[(StatusEffect::Infested, 0)], Some(3600)),
  ];

  #[test]
  fn r547_the_whole_potion_table_matches_the_spec_row_by_row() {
    for (id, effects, ticks) in SPEC_TABLE {
      let potion = PotionType::from_registry_id(id)
        .unwrap_or_else(|| panic!("{id} is a potion type"));
      assert_eq!(potion.registry_id(), id);
      let got = potion.effects();
      assert_eq!(got.len(), effects.len(), "{id}: effect count");
      for (fx, (effect, amplifier)) in got.iter().zip(effects) {
        assert_eq!(fx.effect, *effect, "{id}: effect");
        assert_eq!(fx.amplifier, *amplifier, "{id}: amplifier");
        match ticks {
          Some(t) => assert_eq!(fx.ticks, t, "{id}: duration"),
          None => {
            assert!(fx.is_instant(), "{id}: instant");
            assert_eq!(fx.ticks, 0, "{id}: no timed duration");
            assert_eq!(fx.registered_ticks(), 1, "{id}: registered 1");
          }
        }
      }
    }
  }

  #[test]
  fn r547_the_table_and_the_four_bases_make_the_46_types() {
    let listed: Vec<String> =
      SPEC_TABLE.iter().map(|(id, ..)| (*id).to_string()).collect();
    let bases = ["water", "mundane", "thick", "awkward"];
    let mut all: Vec<String> =
      PotionType::all().iter().map(|p| p.registry_id()).collect();
    assert_eq!(all.len(), 46, "4 without effect and 42 with");
    for base in bases {
      let potion = PotionType::from_registry_id(base).expect("a base");
      assert!(potion.effects().is_empty(), "{base} has no effect");
      all.retain(|id| id != base);
    }
    let mut want = listed;
    want.sort();
    all.sort();
    assert_eq!(all, want, "the 42 effect types are the table's");
    assert_eq!(PotionType::from_registry_id("decay"), None);
  }

  #[test]
  fn r547_a_type_keeps_its_disk_code_so_old_saves_keep_their_meaning() {
    // The code is base index times 3 plus tier index (R402). The first
    // seven bases did not move, so a few codes pin the meaning.
    let night = at(PotionBase::NightVision, PotionTier::Long);
    assert_eq!(night.code(), 4 * 3 + 1);
    let poison = at(PotionBase::Poison, PotionTier::Strong);
    assert_eq!(poison.code(), 14 * 3 + 2);
    let infested = at(PotionBase::Infested, PotionTier::Normal);
    assert_eq!(infested.code(), 23 * 3);
  }

  #[test]
  fn r547_the_colour_is_the_level_weighted_mean_of_its_effects() {
    // One effect: its own colour.
    let night = at(PotionBase::NightVision, PotionTier::Normal);
    assert_eq!(night.color(None), StatusEffect::NightVision.color());
    // Strong Slowness has one effect, so its colour is Slowness'.
    let slow = at(PotionBase::Slowness, PotionTier::Strong);
    assert_eq!(slow.color(None), StatusEffect::Slowness.color());
    // Turtle Master: Slowness IV (weight 4) and Resistance III (3).
    let turtle = at(PotionBase::TurtleMaster, PotionTier::Normal);
    let a = StatusEffect::Slowness.color();
    let b = StatusEffect::Resistance.color();
    let want = |x: u8, y: u8| {
      ((u32::from(x) * 4 + u32::from(y) * 3 + 3) / 7) as u8
    };
    let got = turtle.color(None);
    assert_eq!(got.r, want(a.r, b.r));
    assert_eq!(got.g, want(a.g, b.g));
    assert_eq!(got.b, want(a.b, b.b));
  }

  #[test]
  fn r547_no_visible_effect_takes_the_base_colour() {
    for base in [
      PotionBase::Water,
      PotionBase::Mundane,
      PotionBase::Thick,
      PotionBase::Awkward,
    ] {
      let potion = at(base, PotionTier::Normal);
      assert_eq!(potion.color(None), PotionType::BASE_COLOR, "{base:?}");
    }
  }

  #[test]
  fn r547_a_custom_colour_wins_and_custom_effects_mix_in() {
    let water = at(PotionBase::Water, PotionTier::Normal);
    let red = Rgb::from_hex(0xFF0000);
    let custom = CustomPotion {
      color: Some(red),
      effects: Vec::new(),
    };
    assert_eq!(water.color(Some(&custom)), red, "the custom colour wins");
    let with_effect = CustomPotion {
      color: None,
      effects: vec![PotionEffect {
        effect: StatusEffect::Luck,
        amplifier: 0,
        ticks: 100,
      }],
    };
    assert_eq!(
      water.color(Some(&with_effect)),
      StatusEffect::Luck.color(),
      "a custom effect is visible, so the base colour is not used"
    );
  }
}
