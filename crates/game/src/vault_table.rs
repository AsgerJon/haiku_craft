//! VaultTable: what the vault of each level of a stronghold pays (design
//! 12, 9.2, 14.4; R536).
//!
//! This is the one table file of the rewards. Every list here is APPROX:
//! the design fixes only the count and tier of the items per level, and
//! that a level's list is themed ("The Deep pays in things of the sea,
//! the Fire in things of the fire"), so which items stand in which list
//! is chosen here, to be changed freely by the owner.
//!
//! The tiers are relative to this game (design 12, `RewardTier`): the
//! game has no armor of netherite, no elytra and no trident, so good is
//! enchanted diamond gear, rare is netherite tools and diamond armor with
//! Mending at the top levels, and unique is the Totem of Undying, which
//! no recipe, loot table, trade or creature gives yet.
//!
//! A level draws its items from its lists with a stream seeded by the
//! world seed, the site and the level, so the same world pays the same
//! (design 14.4). No reward holds an eye of ender (design 12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, Content, Enchantment, ItemKind, ToolKind,
  ToolMaterial,
};
use haiku_core::{mix64, Rng};
use haiku_items::ItemStack;

use crate::reward_tier::RewardTier;

use Enchantment as E;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of levels a stronghold can have (design 8.5).
pub const REWARD_LEVELS: u8 = 5;

/// How many items of each tier the vault of each level pays, good then
/// rare then unique, index 0 for level 1 (design 12, table).
const COUNTS: [(u8, u8, u8); 5] =
  [(3, 0, 0), (4, 0, 0), (3, 1, 0), (2, 2, 0), (0, 3, 1)];

/// A salt that keeps the reward streams apart from other uses of the
/// world seed (R536).
const SALT: u64 = 0x7661_756c_745f_3533;

const D_SWORD: ItemKind =
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond);
const D_AXE: ItemKind = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond);
const D_PICK: ItemKind =
  ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
const D_SHOVEL: ItemKind =
  ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond);
const D_HELMET: ItemKind =
  ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond);
const D_CHEST: ItemKind =
  ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Diamond);
const D_LEGS: ItemKind =
  ItemKind::Armor(ArmorPiece::Leggings, ArmorMaterial::Diamond);
const D_BOOTS: ItemKind =
  ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond);
const N_SWORD: ItemKind =
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Netherite);
const N_AXE: ItemKind =
  ItemKind::Tool(ToolKind::Axe, ToolMaterial::Netherite);
const N_PICK: ItemKind =
  ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Netherite);

/// Level 1, the Night (zombies, skeletons, spiders, creepers): good.
const NIGHT_GOOD: &[Entry] = &[
  Entry::of(D_SWORD, &[(E::Smite, 3), (E::Unbreaking, 2)]),
  Entry::of(D_AXE, &[(E::BaneOfArthropods, 3), (E::Unbreaking, 2)]),
  Entry::of(D_HELMET, &[(E::BlastProtection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_CHEST, &[(E::Protection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_LEGS, &[(E::ProjectileProtection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_BOOTS, &[(E::Protection, 3), (E::FeatherFalling, 3)]),
];

/// Level 2, the Depths (cave spiders, silverfish, slimes, witches): good.
const DEPTHS_GOOD: &[Entry] = &[
  Entry::of(D_PICK, &[(E::Efficiency, 3), (E::Fortune, 2)]),
  Entry::of(D_SHOVEL, &[(E::Efficiency, 3), (E::Unbreaking, 2)]),
  Entry::of(D_AXE, &[(E::Efficiency, 3), (E::Unbreaking, 2)]),
  Entry::of(D_SWORD, &[(E::BaneOfArthropods, 3), (E::Looting, 2)]),
  Entry::of(D_HELMET, &[(E::Protection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_LEGS, &[(E::Protection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_BOOTS, &[(E::FeatherFalling, 3), (E::Protection, 3)]),
];

/// Level 3, the Raid (pillagers, vindicators): good.
const RAID_GOOD: &[Entry] = &[
  Entry::of(D_AXE, &[(E::Sharpness, 3), (E::Unbreaking, 2)]),
  Entry::of(D_SWORD, &[(E::Sharpness, 3), (E::SweepingEdge, 2)]),
  Entry::of(D_HELMET, &[(E::ProjectileProtection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_CHEST, &[(E::ProjectileProtection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_LEGS, &[(E::BlastProtection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_BOOTS, &[(E::Protection, 3), (E::Unbreaking, 2)]),
];

/// Level 3, the Raid: rare.
const RAID_RARE: &[Entry] = &[
  Entry::of(
    N_AXE,
    &[(E::Sharpness, 4), (E::Efficiency, 4), (E::Unbreaking, 3)],
  ),
  Entry::of(
    N_SWORD,
    &[(E::Sharpness, 4), (E::Looting, 3), (E::Unbreaking, 3)],
  ),
  Entry::of(
    D_CHEST,
    &[(E::Protection, 4), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
];

/// Level 4, the Deep (drowned, guardians): good, things of the sea.
const DEEP_GOOD: &[Entry] = &[
  Entry::of(
    D_HELMET,
    &[(E::Respiration, 2), (E::AquaAffinity, 1), (E::Protection, 3)],
  ),
  Entry::of(
    D_BOOTS,
    &[(E::DepthStrider, 2), (E::FeatherFalling, 3), (E::Protection, 3)],
  ),
  Entry::of(D_PICK, &[(E::Efficiency, 3), (E::Unbreaking, 2)]),
  Entry::of(D_LEGS, &[(E::Protection, 3), (E::Unbreaking, 2)]),
  Entry::of(D_SWORD, &[(E::Sharpness, 3), (E::Unbreaking, 2)]),
];

/// Level 4, the Deep: rare, things of the sea.
const DEEP_RARE: &[Entry] = &[
  Entry::of(
    D_HELMET,
    &[
      (E::Respiration, 3),
      (E::AquaAffinity, 1),
      (E::Protection, 4),
      (E::Mending, 1),
    ],
  ),
  Entry::of(
    D_BOOTS,
    &[
      (E::DepthStrider, 3),
      (E::FeatherFalling, 4),
      (E::Protection, 4),
      (E::Mending, 1),
    ],
  ),
  Entry::of(
    N_PICK,
    &[(E::Efficiency, 5), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
  Entry::of(
    D_LEGS,
    &[(E::Protection, 4), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
];

/// Level 5, the Fire (blazes, wither skeletons, piglin brutes): rare,
/// things of the fire.
const FIRE_RARE: &[Entry] = &[
  Entry::of(
    D_CHEST,
    &[(E::FireProtection, 4), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
  Entry::of(
    D_HELMET,
    &[(E::FireProtection, 4), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
  Entry::of(
    D_LEGS,
    &[(E::FireProtection, 4), (E::Unbreaking, 3), (E::Mending, 1)],
  ),
  Entry::of(
    D_BOOTS,
    &[(E::FireProtection, 4), (E::SoulSpeed, 3), (E::Mending, 1)],
  ),
  Entry::of(
    N_SWORD,
    &[(E::Sharpness, 5), (E::FireAspect, 2), (E::Unbreaking, 3)],
  ),
  Entry::of(
    N_AXE,
    &[(E::Sharpness, 5), (E::Efficiency, 5), (E::Unbreaking, 3)],
  ),
];

/// Level 5: unique. The Totem of Undying has no source anywhere else in
/// the game: no recipe, loot table, trade or creature gives it (R536).
const FIRE_UNIQUE: &[Entry] = &[Entry::of(ItemKind::TotemOfUndying, &[])];

/// The lists with no entries, for the tiers a level does not pay.
const NONE: &[Entry] = &[];

/// The good list of each level, index 0 for level 1.
const GOOD: [&[Entry]; 5] =
  [NIGHT_GOOD, DEPTHS_GOOD, RAID_GOOD, DEEP_GOOD, NONE];

/// The rare list of each level, index 0 for level 1.
const RARE: [&[Entry]; 5] = [NONE, NONE, RAID_RARE, DEEP_RARE, FIRE_RARE];

/// The unique list of each level, index 0 for level 1.
const UNIQUE: [&[Entry]; 5] = [NONE, NONE, NONE, NONE, FIRE_UNIQUE];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One item of a list: the item and the enchantments it carries (R536).
#[derive(Clone, Copy, Debug)]
struct Entry {
  /// The item.
  kind: ItemKind,
  /// The enchantments with their levels.
  enchants: &'static [(Enchantment, u8)],
}

/// The reward lists of the vaults, as functions of the level (design 12;
/// R536). Nothing is stored: the lists are constants of this file.
#[derive(Clone, Copy, Debug)]
pub struct VaultTable;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Entry {
  /// An entry of a list.
  const fn of(
    kind: ItemKind,
    enchants: &'static [(Enchantment, u8)],
  ) -> Entry {
    Entry { kind, enchants }
  }

  /// The stack of the entry.
  ///
  /// # Panics
  ///
  /// When an enchantment does not fit the item, or a level is out of its
  /// range, which `r536_every_entry_of_every_list_builds` rules out.
  fn stack(&self, c: &Content) -> ItemStack {
    let stack = ItemStack::of(self.kind, 1, c);
    if self.enchants.is_empty() {
      return stack;
    }
    stack.with_enchants(self.enchants.to_vec(), c)
  }
}

impl VaultTable {
  /// How many items of `tier` the vault of `level` pays (design 12).
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn count(level: u8, tier: RewardTier) -> usize {
    let (good, rare, unique) = COUNTS[Self::index(level)];
    usize::from(match tier {
      RewardTier::Good => good,
      RewardTier::Rare => rare,
      RewardTier::Unique => unique,
    })
  }

  /// The index of `level` in the tables.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  fn index(level: u8) -> usize {
    assert!(
      (1..=REWARD_LEVELS).contains(&level),
      "a stronghold level is 1 to 5, got {level}"
    );
    usize::from(level - 1)
  }

  /// The entries of `tier` on the list of `level`.
  fn list(level: u8, tier: RewardTier) -> &'static [Entry] {
    let i = Self::index(level);
    match tier {
      RewardTier::Good => GOOD[i],
      RewardTier::Rare => RARE[i],
      RewardTier::Unique => UNIQUE[i],
    }
  }

  /// Every item the vault of `level` may pay in `tier`, the whole list
  /// that the draw picks from.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn candidates(
    level: u8,
    tier: RewardTier,
    c: &Content,
  ) -> Vec<ItemStack> {
    Self::list(level, tier).iter().map(|e| e.stack(c)).collect()
  }

  /// What the vault of `level` of the stronghold `site` of the world
  /// `seed` pays, tier by tier, lowest first (design 12, 14.4).
  ///
  /// The same arguments give the same items. Each tier draws without
  /// repeat from its list with a stream of its own.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5, or a list is shorter than the count the
  /// design gives for its tier.
  pub fn rewards(
    seed: i64,
    site: u32,
    level: u8,
    c: &Content,
  ) -> Vec<(RewardTier, ItemStack)> {
    let mut out = Vec::new();
    for tier in RewardTier::ALL {
      let want = Self::count(level, tier);
      let list = Self::list(level, tier);
      assert!(
        list.len() >= want,
        "level {level} {tier:?} needs {want} of {} items",
        list.len()
      );
      let mut rng = Self::stream(seed, site, level, tier);
      let mut left: Vec<usize> = (0..list.len()).collect();
      for _ in 0..want {
        let n = u32::try_from(left.len()).expect("a short list");
        let pick = left.remove(rng.below(n) as usize);
        out.push((tier, list[pick].stack(c)));
      }
    }
    out
  }

  /// The stream of one tier of one vault.
  fn stream(seed: i64, site: u32, level: u8, tier: RewardTier) -> Rng {
    let tier = tier as u64;
    let h = mix64(seed as u64 ^ SALT);
    let h = mix64(h ^ u64::from(site));
    let h = mix64(h ^ (u64::from(level) << 8 | tier));
    Rng::new(h)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn c() -> &'static Content {
    Content::get()
  }

  fn of_tier(
    paid: &[(RewardTier, ItemStack)],
    tier: RewardTier,
  ) -> Vec<&ItemStack> {
    paid.iter().filter(|(t, _)| *t == tier).map(|(_, s)| s).collect()
  }

  #[test]
  fn r536_every_entry_of_every_list_builds() {
    // Building checks each enchantment against its item, its level range
    // and its conflicts, and panics when one is wrong.
    for level in 1..=REWARD_LEVELS {
      for tier in RewardTier::ALL {
        let list = VaultTable::candidates(level, tier, c());
        let want = VaultTable::count(level, tier);
        assert!(list.len() >= want, "level {level} {tier:?}");
        if want == 0 {
          assert!(list.is_empty(), "level {level} {tier:?} pays none");
        }
        for stack in &list {
          assert_eq!(stack.count, 1);
        }
      }
    }
  }

  #[test]
  fn r536_the_counts_are_the_table_of_the_design() {
    use RewardTier::{Good, Rare, Unique};
    let table = [
      (1, 3, 0, 0),
      (2, 4, 0, 0),
      (3, 3, 1, 0),
      (4, 2, 2, 0),
      (5, 0, 3, 1),
    ];
    for (level, good, rare, unique) in table {
      assert_eq!(VaultTable::count(level, Good), good, "level {level}");
      assert_eq!(VaultTable::count(level, Rare), rare, "level {level}");
      assert_eq!(VaultTable::count(level, Unique), unique, "level {level}");
      let paid = VaultTable::rewards(7, 3, level, c());
      assert_eq!(paid.len(), good + rare + unique, "level {level}");
      assert_eq!(of_tier(&paid, Good).len(), good);
      assert_eq!(of_tier(&paid, Rare).len(), rare);
      assert_eq!(of_tier(&paid, Unique).len(), unique);
    }
  }

  #[test]
  fn r536_a_good_item_is_enchanted_diamond_gear_of_middling_level() {
    for level in 1..=REWARD_LEVELS {
      for stack in VaultTable::candidates(level, RewardTier::Good, c()) {
        let kind = stack.def(c()).kind;
        assert!(
          matches!(
            kind,
            ItemKind::Tool(_, ToolMaterial::Diamond)
              | ItemKind::Armor(_, ArmorMaterial::Diamond)
          ),
          "{kind:?}"
        );
        assert!(!stack.enchants.is_empty(), "{kind:?} is enchanted");
        for &(e, n) in &stack.enchants {
          assert!(n <= 3, "{kind:?}: {e:?} {n} is no middling level");
          assert_ne!(e, Enchantment::Mending, "{kind:?}");
        }
      }
    }
  }

  #[test]
  fn r536_a_rare_item_is_netherite_or_armor_with_mending() {
    for level in 1..=REWARD_LEVELS {
      for stack in VaultTable::candidates(level, RewardTier::Rare, c()) {
        let kind = stack.def(c()).kind;
        let netherite =
          matches!(kind, ItemKind::Tool(_, ToolMaterial::Netherite));
        let mended =
          matches!(kind, ItemKind::Armor(_, ArmorMaterial::Diamond))
            && stack.level_of(Enchantment::Mending) == 1;
        assert!(netherite || mended, "{kind:?}");
        let top = stack
          .enchants
          .iter()
          .any(|&(e, n)| n >= 4 || n == e.max_level());
        assert!(top, "{kind:?} carries a top level");
      }
    }
  }

  #[test]
  fn r536_the_unique_item_is_the_totem_of_undying() {
    let list = VaultTable::candidates(5, RewardTier::Unique, c());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].def(c()).kind, ItemKind::TotemOfUndying);
    for level in 1..5 {
      let list = VaultTable::candidates(level, RewardTier::Unique, c());
      assert!(list.is_empty());
    }
  }

  #[test]
  fn r536_no_reward_holds_an_eye_of_ender() {
    for seed in 0..300_i64 {
      for site in [0_u32, 17, 127] {
        for level in 1..=REWARD_LEVELS {
          for (_, s) in VaultTable::rewards(seed, site, level, c()) {
            assert_ne!(s.def(c()).kind, ItemKind::EyeOfEnder);
          }
        }
      }
    }
    for level in 1..=REWARD_LEVELS {
      for tier in RewardTier::ALL {
        for s in VaultTable::candidates(level, tier, c()) {
          assert_ne!(s.def(c()).kind, ItemKind::EyeOfEnder);
        }
      }
    }
  }

  #[test]
  fn r536_the_same_world_pays_the_same() {
    for level in 1..=REWARD_LEVELS {
      let a = VaultTable::rewards(99, 5, level, c());
      let b = VaultTable::rewards(99, 5, level, c());
      assert_eq!(a, b, "level {level}");
    }
  }

  #[test]
  fn r536_other_worlds_and_sites_pay_other_items_sometimes() {
    // A level with a long list varies over seeds and sites.
    let first = VaultTable::rewards(1, 0, 2, c());
    let by_seed =
      (0..40_i64).any(|s| VaultTable::rewards(s, 0, 2, c()) != first);
    assert!(by_seed, "seeds draw different items");
    let by_site =
      (0..40_u32).any(|s| VaultTable::rewards(1, s, 2, c()) != first);
    assert!(by_site, "sites draw different items");
  }

  #[test]
  fn r536_a_vault_never_pays_the_same_item_twice() {
    for seed in 0..60_i64 {
      for level in 1..=REWARD_LEVELS {
        let paid = VaultTable::rewards(seed, 1, level, c());
        for (i, (_, a)) in paid.iter().enumerate() {
          for (_, b) in &paid[i + 1..] {
            assert_ne!(a, b, "seed {seed} level {level}");
          }
        }
      }
    }
  }

  #[test]
  fn r536_each_level_is_themed() {
    // The Deep pays in things of the sea, the Fire in things of the fire
    // (design 12).
    let sea = [
      Enchantment::Respiration,
      Enchantment::AquaAffinity,
      Enchantment::DepthStrider,
    ];
    let deep: Vec<ItemStack> = [RewardTier::Good, RewardTier::Rare]
      .into_iter()
      .flat_map(|t| VaultTable::candidates(4, t, c()))
      .collect();
    let wet = |s: &ItemStack| sea.iter().any(|e| s.level_of(*e) > 0);
    assert!(deep.iter().filter(|s| wet(s)).count() >= 3);
    let fire = VaultTable::candidates(5, RewardTier::Rare, c());
    let hot = |s: &ItemStack| {
      s.level_of(Enchantment::FireProtection) > 0
        || s.level_of(Enchantment::FireAspect) > 0
        || s.level_of(Enchantment::SoulSpeed) > 0
    };
    assert!(fire.iter().filter(|s| hot(s)).count() >= 4);
  }

  #[test]
  #[should_panic(expected = "1 to 5")]
  fn r536_a_level_outside_one_to_five_is_refused() {
    let _ = VaultTable::rewards(1, 1, 6, c());
  }
}
