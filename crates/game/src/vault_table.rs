//! VaultTable: what the vault of a stronghold pays (design 12, 9.2, 14.4;
//! R536, R669).
//!
//! There is one vault, behind the last wave of the last level, and it pays
//! the one reward of the challenge: three rare items and the Totem of
//! Undying. The levels above it paid too until R669, three items each on
//! the first and four on the others; the owner took those rewards away,
//! since they upset the balance, and kept this one as it was.
//!
//! This is the one table file of the reward. The lists are APPROX: the
//! design fixes only the count and the tier of the items and that they are
//! things of the fire, so which items stand in the lists is chosen here, to
//! be changed freely by the owner.
//!
//! The tiers are relative to this game (design 12, `RewardTier`): rare is
//! netherite tools and diamond armor with Mending at the top levels, and
//! unique is the Totem of Undying, which no recipe, loot table, trade or
//! creature gives.
//!
//! The items are drawn with a stream seeded by the world seed and the site,
//! so the same world pays the same (design 14.4). None is an eye of ender
//! (design 12).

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

/// The level whose vault pays: the last one, which every stronghold has
/// (design 8.5; R669). It is a part of the seed of the draw.
const LAST_LEVEL: u64 = 5;

/// A salt that keeps the reward streams apart from other uses of the
/// world seed (R536).
const SALT: u64 = 0x7661_756c_745f_3533;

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

/// What the rare items are drawn from: things of the fire, the theme of the
/// last level.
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

/// What the unique item is drawn from. The Totem of Undying has no source
/// anywhere else in the game: no recipe, loot table, trade or creature gives
/// it (R536).
const FIRE_UNIQUE: &[Entry] = &[Entry::of(ItemKind::TotemOfUndying, &[])];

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

/// The reward lists of the vault (design 12; R536, R669). Nothing is
/// stored: the lists are constants of this file.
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
  /// How many items of `tier` the vault pays (design 12).
  pub fn count(tier: RewardTier) -> usize {
    match tier {
      RewardTier::Rare => 3,
      RewardTier::Unique => 1,
    }
  }

  /// The entries that the items of `tier` are drawn from.
  fn list(tier: RewardTier) -> &'static [Entry] {
    match tier {
      RewardTier::Rare => FIRE_RARE,
      RewardTier::Unique => FIRE_UNIQUE,
    }
  }

  /// Every item the vault may pay in `tier`, the whole list that the draw
  /// picks from.
  pub fn candidates(tier: RewardTier, c: &Content) -> Vec<ItemStack> {
    Self::list(tier).iter().map(|e| e.stack(c)).collect()
  }

  /// What the vault of the stronghold `site` of the world `seed` pays, tier
  /// by tier, lowest first (design 12, 14.4).
  ///
  /// The same arguments give the same items. Each tier draws without
  /// repeat from its list with a stream of its own.
  ///
  /// # Panics
  ///
  /// When a list is shorter than the count of its tier, which no list of
  /// this file is.
  pub fn rewards(
    seed: i64,
    site: u32,
    c: &Content,
  ) -> Vec<(RewardTier, ItemStack)> {
    let mut out = Vec::new();
    for tier in RewardTier::ALL {
      let want = Self::count(tier);
      let list = Self::list(tier);
      assert!(
        list.len() >= want,
        "{tier:?} needs {want} of {} items",
        list.len()
      );
      let mut rng = Self::stream(seed, site, tier);
      let mut left: Vec<usize> = (0..list.len()).collect();
      for _ in 0..want {
        let n = u32::try_from(left.len()).expect("a short list");
        let pick = left.remove(rng.below(n) as usize);
        out.push((tier, list[pick].stack(c)));
      }
    }
    out
  }

  /// The stream of one tier of one vault: the one it had while every level
  /// paid, so that a world pays what it would have paid (R669).
  fn stream(seed: i64, site: u32, tier: RewardTier) -> Rng {
    let h = mix64(seed as u64 ^ SALT);
    let h = mix64(h ^ u64::from(site));
    let h = mix64(h ^ (LAST_LEVEL << 8 | u64::from(tier.code())));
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

  #[test]
  fn r536_every_entry_of_every_list_builds() {
    // Building checks each enchantment against its item, its level range
    // and its conflicts, and panics when one is wrong.
    for tier in RewardTier::ALL {
      let list = VaultTable::candidates(tier, c());
      assert!(list.len() >= VaultTable::count(tier), "{tier:?}");
      assert!(list.iter().all(|stack| stack.count == 1), "{tier:?}");
    }
  }

  #[test]
  fn r669_the_one_reward_is_three_rare_items_and_the_totem() {
    let paid = VaultTable::rewards(7, 3, c());
    let tiers: Vec<RewardTier> = paid.iter().map(|(t, _)| *t).collect();
    let (rare, unique) = (RewardTier::Rare, RewardTier::Unique);
    assert_eq!(tiers, [rare, rare, rare, unique]);
    let last = paid[3].1.def(c()).kind;
    assert_eq!(last, ItemKind::TotemOfUndying);
    assert!(paid.iter().all(|(_, s)| !s.vanishes_on_death()), "to keep");
  }

  #[test]
  fn r536_a_rare_item_is_netherite_or_armor_with_mending() {
    for stack in VaultTable::candidates(RewardTier::Rare, c()) {
      let kind = stack.def(c()).kind;
      let netherite =
        matches!(kind, ItemKind::Tool(_, ToolMaterial::Netherite));
      let mended = matches!(kind, ItemKind::Armor(_, ArmorMaterial::Diamond))
        && stack.level_of(Enchantment::Mending) == 1;
      assert!(netherite || mended, "{kind:?}");
      let top = stack
        .enchants
        .iter()
        .any(|&(e, n)| n >= 4 || n == e.max_level());
      assert!(top, "{kind:?} carries a top level");
    }
  }

  #[test]
  fn r536_the_unique_item_is_the_totem_of_undying() {
    let list = VaultTable::candidates(RewardTier::Unique, c());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].def(c()).kind, ItemKind::TotemOfUndying);
  }

  #[test]
  fn r536_no_reward_holds_an_eye_of_ender() {
    for tier in RewardTier::ALL {
      for s in VaultTable::candidates(tier, c()) {
        assert_ne!(s.def(c()).kind, ItemKind::EyeOfEnder);
      }
    }
  }

  #[test]
  fn r536_the_same_world_pays_the_same() {
    let paid = VaultTable::rewards(99, 5, c());
    assert_eq!(paid, VaultTable::rewards(99, 5, c()));
  }

  #[test]
  fn r536_other_worlds_and_sites_pay_other_items_sometimes() {
    let first = VaultTable::rewards(1, 0, c());
    let by_seed =
      (0..40_i64).any(|s| VaultTable::rewards(s, 0, c()) != first);
    assert!(by_seed, "seeds draw different items");
    let by_site =
      (0..40_u32).any(|s| VaultTable::rewards(1, s, c()) != first);
    assert!(by_site, "sites draw different items");
  }

  #[test]
  fn r536_a_vault_never_pays_the_same_item_twice() {
    for seed in 0..60_i64 {
      let paid = VaultTable::rewards(seed, 1, c());
      for (i, (_, a)) in paid.iter().enumerate() {
        for (_, b) in &paid[i + 1..] {
          assert_ne!(a, b, "seed {seed}");
        }
      }
    }
  }

  #[test]
  fn r536_the_reward_is_of_the_fire() {
    let fire = VaultTable::candidates(RewardTier::Rare, c());
    let hot = |s: &ItemStack| {
      s.level_of(Enchantment::FireProtection) > 0
        || s.level_of(Enchantment::FireAspect) > 0
        || s.level_of(Enchantment::SoulSpeed) > 0
    };
    assert!(fire.iter().filter(|s| hot(s)).count() >= 4);
  }
}
