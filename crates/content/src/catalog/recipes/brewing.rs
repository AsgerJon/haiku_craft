//! The brewing recipes of Spec 7.6.2: the 63 modifier rows. Each row
//! applies to ordinary, splash, and lingering bottles alike; Gunpowder
//! and Dragon Breath are rules of `BrewingBook::brew`, not rows here.
//!
//! Each row is `input`, `reagent`, `output`, and cites the spec line that
//! lists it. Water is the start of every chain.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::PotionBase::{
  Awkward, FireResistance, Harming, Healing, Infested, Invisibility, Leaping,
  Mundane, NightVision, Oozing, Poison, Regeneration, SlowFalling, Slowness,
  Strength, Swiftness, Thick, TurtleMaster, Water, Weakness, WaterBreathing,
  WindCharged, Weaving,
};
use crate::recipes::brewing_row::BrewingRow;
use crate::{
  ArmorMaterial, ArmorPiece, BlockKind, FoodKind, ItemKind, PotionBase,
  PotionTier, PotionType, RockKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A plain (base) potion type of `base`.
const fn plain(base: PotionBase) -> PotionType {
  PotionType::new(base, PotionTier::Normal)
}

/// The long potion type of `base` (Redstone form).
const fn long(base: PotionBase) -> PotionType {
  PotionType::new(base, PotionTier::Long)
}

/// The strong potion type of `base` (Glowstone form).
const fn strong(base: PotionBase) -> PotionType {
  PotionType::new(base, PotionTier::Strong)
}

/// Every brewing modifier row (Spec 7.6.2).
pub(crate) const BREWING: &[BrewingRow] = &[
  // [L2963] Water chain: Nether Wart gives Awkward.
  BrewingRow::new(plain(Water), ItemKind::NetherWart, plain(Awkward)),
  // [L2963] Water chain: Glowstone Dust gives Thick.
  BrewingRow::new(plain(Water), ItemKind::GlowstoneDust, plain(Thick)),
  // [L2963] Water chain: these reagents give Mundane.
  BrewingRow::new(plain(Water), ItemKind::Redstone, plain(Mundane)),
  BrewingRow::new(plain(Water), ItemKind::Sugar, plain(Mundane)),
  BrewingRow::new(plain(Water), ItemKind::BlazePowder, plain(Mundane)),
  BrewingRow::new(plain(Water), ItemKind::BreezeRod, plain(Mundane)),
  BrewingRow::new(
    plain(Water),
    ItemKind::Block(BlockKind::Cobweb),
    plain(Mundane),
  ),
  BrewingRow::new(plain(Water), ItemKind::GhastTear, plain(Mundane)),
  BrewingRow::new(
    plain(Water),
    ItemKind::GlisteringMelonSlice,
    plain(Mundane),
  ),
  BrewingRow::new(plain(Water), ItemKind::MagmaCream, plain(Mundane)),
  BrewingRow::new(plain(Water), ItemKind::RabbitFoot, plain(Mundane)),
  BrewingRow::new(
    plain(Water),
    ItemKind::Block(BlockKind::SlimeBlock),
    plain(Mundane),
  ),
  BrewingRow::new(
    plain(Water),
    ItemKind::Food(FoodKind::SpiderEye),
    plain(Mundane),
  ),
  BrewingRow::new(
    plain(Water),
    ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    plain(Mundane),
  ),
  // [L2963] Water chain: Fermented Spider Eye gives Weakness.
  BrewingRow::new(
    plain(Water),
    ItemKind::FermentedSpiderEye,
    plain(Weakness),
  ),
  // [L2964] Awkward chain: Golden Carrot gives Night Vision.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Food(FoodKind::GoldenCarrot),
    plain(NightVision),
  ),
  // [L2964] Awkward chain: Magma Cream gives Fire Resistance.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::MagmaCream,
    plain(FireResistance),
  ),
  // [L2964] Awkward chain: Sugar gives Swiftness.
  BrewingRow::new(plain(Awkward), ItemKind::Sugar, plain(Swiftness)),
  // [L2964] Awkward chain: Rabbit Foot gives Leaping.
  BrewingRow::new(plain(Awkward), ItemKind::RabbitFoot, plain(Leaping)),
  // [L2964] Awkward chain: Spider Eye gives Poison.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Food(FoodKind::SpiderEye),
    plain(Poison),
  ),
  // [L2964] Awkward chain: Pufferfish gives Water Breathing.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Food(FoodKind::Pufferfish),
    plain(WaterBreathing),
  ),
  // [L2964] Awkward chain: Glistering Melon Slice gives Healing.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::GlisteringMelonSlice,
    plain(Healing),
  ),
  // [L2964] Awkward chain: Ghast Tear gives Regeneration.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::GhastTear,
    plain(Regeneration),
  ),
  // [L2964] Awkward chain: Blaze Powder gives Strength.
  BrewingRow::new(plain(Awkward), ItemKind::BlazePowder, plain(Strength)),
  // [L2964] Awkward chain: Phantom Membrane gives Slow Falling.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::PhantomMembrane,
    plain(SlowFalling),
  ),
  // [L2964] Awkward chain: Turtle Helmet gives Turtle Master.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::TurtleShell),
    plain(TurtleMaster),
  ),
  // [L2964] Awkward chain: Breeze Rod gives Wind Charged.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::BreezeRod,
    plain(WindCharged),
  ),
  // [L2964] Awkward chain: Cobweb gives Weaving.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Block(BlockKind::Cobweb),
    plain(Weaving),
  ),
  // [L2964] Awkward chain: Slime Block gives Oozing.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Block(BlockKind::SlimeBlock),
    plain(Oozing),
  ),
  // [L2964] Awkward chain: Stone gives Infested.
  BrewingRow::new(
    plain(Awkward),
    ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
    plain(Infested),
  ),
  // [L2965] Redstone extends each base to its long form (13 rows).
  BrewingRow::new(
    plain(NightVision),
    ItemKind::Redstone,
    long(NightVision),
  ),
  BrewingRow::new(
    plain(FireResistance),
    ItemKind::Redstone,
    long(FireResistance),
  ),
  BrewingRow::new(plain(Swiftness), ItemKind::Redstone, long(Swiftness)),
  BrewingRow::new(plain(Leaping), ItemKind::Redstone, long(Leaping)),
  BrewingRow::new(plain(Poison), ItemKind::Redstone, long(Poison)),
  BrewingRow::new(
    plain(WaterBreathing),
    ItemKind::Redstone,
    long(WaterBreathing),
  ),
  BrewingRow::new(
    plain(Regeneration),
    ItemKind::Redstone,
    long(Regeneration),
  ),
  BrewingRow::new(plain(Strength), ItemKind::Redstone, long(Strength)),
  BrewingRow::new(
    plain(SlowFalling),
    ItemKind::Redstone,
    long(SlowFalling),
  ),
  BrewingRow::new(plain(Weakness), ItemKind::Redstone, long(Weakness)),
  BrewingRow::new(
    plain(TurtleMaster),
    ItemKind::Redstone,
    long(TurtleMaster),
  ),
  BrewingRow::new(
    plain(Invisibility),
    ItemKind::Redstone,
    long(Invisibility),
  ),
  BrewingRow::new(plain(Slowness), ItemKind::Redstone, long(Slowness)),
  // [L2966] Glowstone Dust strengthens each base to its strong form (9).
  BrewingRow::new(
    plain(Swiftness),
    ItemKind::GlowstoneDust,
    strong(Swiftness),
  ),
  BrewingRow::new(plain(Leaping), ItemKind::GlowstoneDust, strong(Leaping)),
  BrewingRow::new(plain(Poison), ItemKind::GlowstoneDust, strong(Poison)),
  BrewingRow::new(plain(Healing), ItemKind::GlowstoneDust, strong(Healing)),
  BrewingRow::new(plain(Harming), ItemKind::GlowstoneDust, strong(Harming)),
  BrewingRow::new(
    plain(Regeneration),
    ItemKind::GlowstoneDust,
    strong(Regeneration),
  ),
  BrewingRow::new(
    plain(Strength),
    ItemKind::GlowstoneDust,
    strong(Strength),
  ),
  BrewingRow::new(
    plain(Slowness),
    ItemKind::GlowstoneDust,
    strong(Slowness),
  ),
  BrewingRow::new(
    plain(TurtleMaster),
    ItemKind::GlowstoneDust,
    strong(TurtleMaster),
  ),
  // [L2967] Fermented Spider Eye corrupts (11 rows).
  BrewingRow::new(
    plain(NightVision),
    ItemKind::FermentedSpiderEye,
    plain(Invisibility),
  ),
  BrewingRow::new(
    long(NightVision),
    ItemKind::FermentedSpiderEye,
    long(Invisibility),
  ),
  BrewingRow::new(
    plain(Healing),
    ItemKind::FermentedSpiderEye,
    plain(Harming),
  ),
  BrewingRow::new(
    strong(Healing),
    ItemKind::FermentedSpiderEye,
    strong(Harming),
  ),
  BrewingRow::new(
    plain(Poison),
    ItemKind::FermentedSpiderEye,
    plain(Harming),
  ),
  BrewingRow::new(
    long(Poison),
    ItemKind::FermentedSpiderEye,
    plain(Harming),
  ),
  BrewingRow::new(
    strong(Poison),
    ItemKind::FermentedSpiderEye,
    strong(Harming),
  ),
  BrewingRow::new(
    plain(Leaping),
    ItemKind::FermentedSpiderEye,
    plain(Slowness),
  ),
  BrewingRow::new(
    long(Leaping),
    ItemKind::FermentedSpiderEye,
    long(Slowness),
  ),
  BrewingRow::new(
    plain(Swiftness),
    ItemKind::FermentedSpiderEye,
    plain(Slowness),
  ),
  BrewingRow::new(
    long(Swiftness),
    ItemKind::FermentedSpiderEye,
    long(Slowness),
  ),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
