//! PotionBase: the base kinds of potion (Spec 10.11, 7.6.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The base kind of a potion, before its tier (Spec 10.11, 7.6.2).
///
/// Water, Mundane, Thick, and Awkward are bases too, since bottles carry
/// them. Luck exists only as an item and has no brewing recipe (L2969).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PotionBase {
  /// Water: no effects (Spec 10.10).
  Water,
  /// Mundane: no effects (Spec 10.11).
  Mundane,
  /// Thick: no effects (Spec 10.11).
  Thick,
  /// Awkward: no effects, the start of most chains (Spec 7.6.2).
  Awkward,
  /// Night Vision (Spec 10.11).
  NightVision,
  /// Invisibility (Spec 10.11).
  Invisibility,
  /// Leaping, or Jump Boost (Spec 10.11).
  Leaping,
  /// Fire Resistance (Spec 10.11).
  FireResistance,
  /// Swiftness, or Speed (Spec 10.11).
  Swiftness,
  /// Slowness (Spec 10.11).
  Slowness,
  /// Turtle Master: Slowness and Resistance together (Spec 10.11).
  TurtleMaster,
  /// Water Breathing (Spec 10.11).
  WaterBreathing,
  /// Healing: an instant heal (Spec 10.11).
  Healing,
  /// Harming: an instant magic hit (Spec 10.11).
  Harming,
  /// Poison (Spec 10.11).
  Poison,
  /// Regeneration (Spec 10.11).
  Regeneration,
  /// Strength (Spec 10.11).
  Strength,
  /// Weakness (Spec 10.11).
  Weakness,
  /// Slow Falling (Spec 10.11).
  SlowFalling,
  /// Luck: an item only, with no brewing recipe (Spec 7.6.2, 10.11).
  Luck,
  /// Wind Charged (Spec 10.11).
  WindCharged,
  /// Weaving (Spec 10.11).
  Weaving,
  /// Oozing (Spec 10.11).
  Oozing,
  /// Infested (Spec 10.11).
  Infested,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionBase {
  /// Every base, in declaration order.
  pub const ALL: [PotionBase; 24] = [
    PotionBase::Water,
    PotionBase::Mundane,
    PotionBase::Thick,
    PotionBase::Awkward,
    PotionBase::NightVision,
    PotionBase::Invisibility,
    PotionBase::Leaping,
    PotionBase::FireResistance,
    PotionBase::Swiftness,
    PotionBase::Slowness,
    PotionBase::TurtleMaster,
    PotionBase::WaterBreathing,
    PotionBase::Healing,
    PotionBase::Harming,
    PotionBase::Poison,
    PotionBase::Regeneration,
    PotionBase::Strength,
    PotionBase::Weakness,
    PotionBase::SlowFalling,
    PotionBase::Luck,
    PotionBase::WindCharged,
    PotionBase::Weaving,
    PotionBase::Oozing,
    PotionBase::Infested,
  ];

  /// The registry id of this base without any tier prefix, as the potion
  /// spec's table writes it, such as `night_vision` (potion spec, Potion
  /// table; R547).
  pub fn registry_name(self) -> &'static str {
    match self {
      PotionBase::Water => "water",
      PotionBase::Mundane => "mundane",
      PotionBase::Thick => "thick",
      PotionBase::Awkward => "awkward",
      PotionBase::NightVision => "night_vision",
      PotionBase::Invisibility => "invisibility",
      PotionBase::Leaping => "leaping",
      PotionBase::FireResistance => "fire_resistance",
      PotionBase::Swiftness => "swiftness",
      PotionBase::Slowness => "slowness",
      PotionBase::TurtleMaster => "turtle_master",
      PotionBase::WaterBreathing => "water_breathing",
      PotionBase::Healing => "healing",
      PotionBase::Harming => "harming",
      PotionBase::Poison => "poison",
      PotionBase::Regeneration => "regeneration",
      PotionBase::Strength => "strength",
      PotionBase::Weakness => "weakness",
      PotionBase::SlowFalling => "slow_falling",
      PotionBase::Luck => "luck",
      PotionBase::WindCharged => "wind_charged",
      PotionBase::Weaving => "weaving",
      PotionBase::Oozing => "oozing",
      PotionBase::Infested => "infested",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
