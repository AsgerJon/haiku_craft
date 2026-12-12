//! FightTable: the numbers and rosters of the five levels' fights, in
//! one place (stronghold design 9.1, 9.2, 11.2; R534).
//!
//! Everything here is APPROX and meant to be replaced. The design sorts
//! the host game's hostile creatures into five themes; this game has
//! four hostile kinds (zombie, skeleton, creeper, wither skeleton), so
//! until more exist the five levels use these four, told apart by
//! numbers and gear:
//!
//! - Level 1 (The Night): zombie, skeleton and creeper; the champion is
//!   a zombie captain in iron.
//! - Level 2 (The Depths): zombies in leather or with a stone sword, a
//!   skeleton, a stronger creeper; a captain in three iron pieces.
//! - Level 3 (The Raid): the wither skeleton from here on, and chain
//!   mail; a wither skeleton captain.
//! - Level 4 (The Deep): iron armour and more health; a zombie warlord
//!   in diamond.
//! - Level 5 (The Fire): diamond and iron wither skeletons; a pack of
//!   three wither skeletons.
//!
//! To change a level, edit its two lists here. To change the weight of
//! the levels, edit the four constants. The tests of the budgets read
//! the table, so they follow.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, ItemKind, MobKind, ToolKind, ToolMaterial,
};
use haiku_content::ArmorMaterial::{Chainmail, Diamond, Iron, Leather};
use haiku_items::EquipmentSlot;

use crate::defender_unit::DefenderUnit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The base strength of level 1, the unit of its budgets (design 11.2:
/// "what a player in kit 1 beats with care"). APPROX: about five plain
/// zombies. See `FightStrength` for the scale.
pub const BASE_OF_LEVEL_1: f32 = 30.0;

/// How many times the base of a level exceeds the one above it (design
/// 11.2 asks for at least 1.5). APPROX: 1.6, so that rounding never
/// takes it below 1.5.
pub const LEVEL_GROWTH: f32 = 1.6;

/// The budget of each arena in units of the level's base: first rank,
/// second rank, champion (design 11.2).
pub const ARENA_BUDGET: [f32; 3] = [1.0, 1.5, 2.5];

/// The waves of each arena (design 9.1, 11.2): the first rank has 2, the
/// second rank 3, the champion arena the champion and one escort wave.
pub const WAVES: [usize; 3] = [2, 3, 2];

/// The share of the budget each wave of an ordinary arena may spend, by
/// arena; what a wave leaves unspent passes to the next. APPROX: the
/// design gives no split.
pub const WAVE_SHARE: [&[f32]; 2] = [&[0.45, 0.55], &[0.25, 0.35, 0.40]];

/// The most creatures in one wave. APPROX: a wave stops filling here,
/// and the rest of its budget passes on.
pub const MAX_WAVE_UNITS: usize = 12;

const SWORD_STONE: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
);
const SWORD_IRON: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
);
const SWORD_DIAMOND: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond),
);
const BOW: (EquipmentSlot, ItemKind) =
  (EquipmentSlot::Mainhand, ItemKind::Bow);

/// A helmet of `material`.
const fn helmet(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (EquipmentSlot::Head, ItemKind::Armor(ArmorPiece::Helmet, m))
}

/// A chestplate of `material`.
const fn chest(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (
    EquipmentSlot::Chest,
    ItemKind::Armor(ArmorPiece::Chestplate, m),
  )
}

/// Leggings of `material`.
const fn legs(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (
    EquipmentSlot::Legs,
    ItemKind::Armor(ArmorPiece::Leggings, m),
  )
}

/// A unit of `kind` with `health` and `gear`.
const fn unit(
  kind: MobKind,
  health: Option<f32>,
  gear: &'static [(EquipmentSlot, ItemKind)],
) -> DefenderUnit {
  DefenderUnit { kind, health, gear }
}

/// The creatures of the ordinary arenas, by level 1 to 5 (index 0 to 4).
const POOLS: [&[DefenderUnit]; 5] = [
  &[
    unit(MobKind::Zombie, None, &[]),
    unit(MobKind::Skeleton, None, &[BOW]),
    unit(MobKind::Creeper, None, &[]),
  ],
  &[
    unit(MobKind::Zombie, None, &[helmet(Leather), chest(Leather)]),
    unit(MobKind::Zombie, None, &[SWORD_STONE]),
    unit(MobKind::Skeleton, None, &[BOW, helmet(Leather)]),
    unit(MobKind::Creeper, Some(30.0), &[]),
  ],
  &[
    unit(MobKind::WitherSkeleton, None, &[SWORD_STONE]),
    unit(
      MobKind::Zombie,
      None,
      &[helmet(Chainmail), chest(Chainmail), SWORD_IRON],
    ),
    unit(
      MobKind::Skeleton,
      None,
      &[BOW, helmet(Chainmail), chest(Chainmail), legs(Chainmail)],
    ),
    unit(MobKind::Creeper, Some(40.0), &[]),
  ],
  &[
    unit(
      MobKind::WitherSkeleton,
      Some(30.0),
      &[helmet(Iron), chest(Iron), SWORD_STONE],
    ),
    unit(
      MobKind::Zombie,
      None,
      &[helmet(Iron), chest(Iron), legs(Iron), SWORD_IRON],
    ),
    unit(MobKind::Skeleton, None, &[BOW, helmet(Iron), chest(Iron)]),
    unit(MobKind::Creeper, Some(40.0), &[]),
  ],
  &[
    unit(MobKind::WitherSkeleton, None, &[SWORD_STONE]),
    unit(
      MobKind::WitherSkeleton,
      Some(30.0),
      &[helmet(Iron), chest(Iron), legs(Iron), SWORD_IRON],
    ),
    unit(
      MobKind::Zombie,
      None,
      &[helmet(Diamond), chest(Diamond), SWORD_IRON],
    ),
    unit(
      MobKind::Skeleton,
      None,
      &[BOW, helmet(Diamond), chest(Diamond)],
    ),
    unit(MobKind::Creeper, Some(50.0), &[]),
  ],
];

/// The champions, by level: the first wave of the champion arena.
const CHAMPIONS: [&[DefenderUnit]; 5] = [
  &[unit(
    MobKind::Zombie,
    Some(30.0),
    &[helmet(Iron), chest(Iron), SWORD_IRON],
  )],
  &[unit(
    MobKind::Zombie,
    Some(40.0),
    &[helmet(Iron), chest(Iron), legs(Iron), SWORD_IRON],
  )],
  &[unit(
    MobKind::WitherSkeleton,
    Some(50.0),
    &[helmet(Iron), chest(Iron), legs(Iron), SWORD_IRON],
  )],
  &[unit(
    MobKind::Zombie,
    Some(60.0),
    &[helmet(Diamond), chest(Diamond), legs(Diamond), SWORD_DIAMOND],
  )],
  &[
    unit(
      MobKind::WitherSkeleton,
      Some(40.0),
      &[helmet(Diamond), chest(Diamond), legs(Diamond), SWORD_IRON],
    ),
    unit(
      MobKind::WitherSkeleton,
      Some(40.0),
      &[helmet(Diamond), chest(Diamond), legs(Diamond), SWORD_IRON],
    ),
    unit(
      MobKind::WitherSkeleton,
      Some(40.0),
      &[helmet(Diamond), chest(Diamond), legs(Diamond), SWORD_IRON],
    ),
  ],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The table of the fights (R534). Nothing but reads.
#[derive(Clone, Copy, Debug)]
pub struct FightTable;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FightTable {
  /// The base strength of `level` (1 to 5): `BASE_OF_LEVEL_1` times
  /// `LEVEL_GROWTH` for each level below the first (design 11.2).
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn base(level: u8) -> f32 {
    assert!((1..=5).contains(&level), "a level is 1 to 5, got {level}");
    BASE_OF_LEVEL_1 * LEVEL_GROWTH.powi(i32::from(level) - 1)
  }

  /// The budget of the arena `arena` (0 first rank, 1 second rank, 2
  /// champion) of `level`: its share of the level's base (design 11.2).
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5 or `arena` is not 0 to 2.
  pub fn budget(level: u8, arena: u8) -> f32 {
    assert!(arena < 3, "an arena is 0 to 2, got {arena}");
    FightTable::base(level) * ARENA_BUDGET[usize::from(arena)]
  }

  /// The creatures of the ordinary arenas of `level`, and the escort of
  /// its champion.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn pool(level: u8) -> &'static [DefenderUnit] {
    assert!((1..=5).contains(&level), "a level is 1 to 5, got {level}");
    POOLS[usize::from(level) - 1]
  }

  /// The champion of `level`, the first wave of its champion arena: one
  /// creature, or a pack at level 5.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn champion(level: u8) -> &'static [DefenderUnit] {
    assert!((1..=5).contains(&level), "a level is 1 to 5, got {level}");
    CHAMPIONS[usize::from(level) - 1]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;

  use super::*;
  use crate::fight_strength::FightStrength;

  #[test]
  fn r534_the_budgets_follow_table_11_2_and_each_base_grows_by_half() {
    for level in 1..=5_u8 {
      let base = FightTable::base(level);
      assert_eq!(FightTable::budget(level, 0), base);
      assert_eq!(FightTable::budget(level, 1), 1.5 * base);
      assert_eq!(FightTable::budget(level, 2), 2.5 * base);
      if level > 1 {
        let above = FightTable::base(level - 1);
        assert!(base >= 1.5 * above, "level {level}: {base} vs {above}");
      }
    }
    assert_eq!(WAVES, [2, 3, 2]);
    assert_eq!(WAVE_SHARE[0].len(), WAVES[0]);
    assert_eq!(WAVE_SHARE[1].len(), WAVES[1]);
    for shares in WAVE_SHARE {
      assert!((shares.iter().sum::<f32>() - 1.0).abs() < 1e-6);
    }
  }

  #[test]
  fn r534_every_pool_and_champion_fits_its_budgets() {
    let c = Content::get();
    for level in 1..=5_u8 {
      let strengths: Vec<f32> = FightTable::pool(level)
        .iter()
        .map(|u| FightStrength::of(u, c))
        .collect();
      let smallest = strengths.iter().copied().fold(f32::MAX, f32::min);
      let champion = FightStrength::of_all(FightTable::champion(level), c);
      let budget = FightTable::budget(level, 2);
      println!(
        "r534 level {level}: pool {strengths:.1?} champion {champion:.1} \
of {budget:.1}"
      );
      // The smallest creature fits the smallest wave of the ordinary
      // arenas, so that no wave is empty.
      let smallest_wave = FightTable::budget(level, 0) * WAVE_SHARE[0][0];
      assert!(smallest <= smallest_wave, "level {level}");
      let smallest_wave = FightTable::budget(level, 1) * WAVE_SHARE[1][0];
      assert!(smallest <= smallest_wave, "level {level}");
      // The champion leaves room for an escort of at least two.
      assert!(
        champion + 2.0 * smallest <= budget,
        "level {level}: {champion} of {budget}"
      );
      // A champion is stronger than any creature of the pool.
      assert!(strengths.iter().all(|s| champion >= *s));
    }
  }

  #[test]
  fn r534_the_levels_are_told_apart_by_numbers_and_gear() {
    let c = Content::get();
    let mean = |level: u8| {
      let pool = FightTable::pool(level);
      FightStrength::of_all(pool, c) / pool.len() as f32
    };
    // A creature of a deeper level is stronger on average, but by less
    // than the base grows, so deeper levels field more of them.
    for level in 2..=5_u8 {
      assert!(mean(level) > mean(level - 1), "level {level}");
    }
    assert!(
      FightTable::pool(1)
        .iter()
        .all(|u| u.kind != MobKind::WitherSkeleton),
      "no wither skeleton before level 3"
    );
    assert!(
      FightTable::pool(2)
        .iter()
        .all(|u| u.kind != MobKind::WitherSkeleton),
      "no wither skeleton before level 3"
    );
    assert!(FightTable::pool(3)
      .iter()
      .any(|u| u.kind == MobKind::WitherSkeleton));
    assert_eq!(FightTable::champion(1)[0].kind, MobKind::Zombie);
    assert_eq!(FightTable::champion(5).len(), 3);
    assert!(FightTable::champion(5)
      .iter()
      .all(|u| u.kind == MobKind::WitherSkeleton));
  }
}
