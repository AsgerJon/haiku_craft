//! FightTable: the waves of the five levels of a stronghold, in one place
//! (the owner's playtest report of 28 December 2026, issue 18; R670).
//!
//! A level, which the owner calls a story, has three waves, and each of its
//! three arenas holds one: the first rank arena the first wave, the second
//! rank arena the second, and the champion arena the third. So a wave is met
//! when all of the one before are dead, since the gates of an arena stay
//! closed until then, and the way down opens behind the last.
//!
//! | Level | Mobs | Waves |
//! | --- | --- | --- |
//! | 1 | zombies | 1, 2, 3 |
//! | 2 | skeletons | 1, 2, 3 |
//! | 3 | wither skeletons | 1, 2, 3 |
//! | 4 | zombies in iron with iron axes | 1, 2, 3 |
//! | 5 | zombies, skeletons, wither skeletons in netherite | 3, 3, 3 |
//!
//! On level 5 every piece of armour has Protection I, the zombies carry
//! netherite axes, the skeletons their bows and the wither skeletons their
//! stone swords. All that any of them wears or carries has the Curse of
//! Vanishing (`EntityStore::summon_defender`). Their health is that of their
//! kind. Until R670 the waves were drawn within a budget of strength that
//! grew with the level, creepers and champions among them.
//!
//! An arena may hold several waves, which then come one after the other in
//! it: to move waves from one arena to another, edit `LEVELS`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, ItemKind, MobKind, ToolKind, ToolMaterial,
};
use haiku_content::ArmorMaterial::{Iron, Netherite};
use haiku_items::EquipmentSlot;

use crate::defender_unit::DefenderUnit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

const BOW: (EquipmentSlot, ItemKind) =
  (EquipmentSlot::Mainhand, ItemKind::Bow);
const SWORD_STONE: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
);
const AXE_IRON: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron),
);
const AXE_NETHERITE: (EquipmentSlot, ItemKind) = (
  EquipmentSlot::Mainhand,
  ItemKind::Tool(ToolKind::Axe, ToolMaterial::Netherite),
);

/// Level 1: a zombie with nothing.
const ZOMBIE: DefenderUnit = unit(MobKind::Zombie, &[], 0);

/// Level 2: a skeleton with its bow.
const SKELETON: DefenderUnit = unit(MobKind::Skeleton, &[BOW], 0);

/// Level 3: a wither skeleton with its stone sword.
const WITHER_SKELETON: DefenderUnit =
  unit(MobKind::WitherSkeleton, &[SWORD_STONE], 0);

/// Level 4: a zombie in iron with an iron axe.
const IRON_ZOMBIE: DefenderUnit = unit(
  MobKind::Zombie,
  &[AXE_IRON, helmet(Iron), chest(Iron), legs(Iron), boots(Iron)],
  0,
);

/// Level 5, first wave: a zombie in netherite with a netherite axe.
const NETHERITE_ZOMBIE: DefenderUnit = unit(
  MobKind::Zombie,
  &[
    AXE_NETHERITE,
    helmet(Netherite),
    chest(Netherite),
    legs(Netherite),
    boots(Netherite),
  ],
  1,
);

/// Level 5, second wave: a skeleton in netherite with its bow.
const NETHERITE_SKELETON: DefenderUnit = unit(
  MobKind::Skeleton,
  &[
    BOW,
    helmet(Netherite),
    chest(Netherite),
    legs(Netherite),
    boots(Netherite),
  ],
  1,
);

/// Level 5, last wave: a wither skeleton in netherite with its stone sword.
const NETHERITE_WITHER_SKELETON: DefenderUnit = unit(
  MobKind::WitherSkeleton,
  &[
    SWORD_STONE,
    helmet(Netherite),
    chest(Netherite),
    legs(Netherite),
    boots(Netherite),
  ],
  1,
);

/// The waves of each arena of each level, level 1 first.
const LEVELS: [[Waves; 3]; 5] = [
  [&[&[ZOMBIE; 1]], &[&[ZOMBIE; 2]], &[&[ZOMBIE; 3]]],
  [&[&[SKELETON; 1]], &[&[SKELETON; 2]], &[&[SKELETON; 3]]],
  [
    &[&[WITHER_SKELETON; 1]],
    &[&[WITHER_SKELETON; 2]],
    &[&[WITHER_SKELETON; 3]],
  ],
  [
    &[&[IRON_ZOMBIE; 1]],
    &[&[IRON_ZOMBIE; 2]],
    &[&[IRON_ZOMBIE; 3]],
  ],
  [
    &[&[NETHERITE_ZOMBIE; 3]],
    &[&[NETHERITE_SKELETON; 3]],
    &[&[NETHERITE_WITHER_SKELETON; 3]],
  ],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The waves of one arena in the order in which they come, each the list of
/// the creatures that come together (R670).
pub type Waves = &'static [&'static [DefenderUnit]];

/// The table of the fights (R670). Nothing but reads.
#[derive(Clone, Copy, Debug)]
pub struct FightTable;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A helmet of `m`.
const fn helmet(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (EquipmentSlot::Head, ItemKind::Armor(ArmorPiece::Helmet, m))
}

/// A chestplate of `m`.
const fn chest(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (
    EquipmentSlot::Chest,
    ItemKind::Armor(ArmorPiece::Chestplate, m),
  )
}

/// Leggings of `m`.
const fn legs(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (
    EquipmentSlot::Legs,
    ItemKind::Armor(ArmorPiece::Leggings, m),
  )
}

/// Boots of `m`.
const fn boots(m: ArmorMaterial) -> (EquipmentSlot, ItemKind) {
  (EquipmentSlot::Feet, ItemKind::Armor(ArmorPiece::Boots, m))
}

/// A unit of `kind` with `gear`, whose armour has Protection `protection`.
const fn unit(
  kind: MobKind,
  gear: &'static [(EquipmentSlot, ItemKind)],
  protection: u8,
) -> DefenderUnit {
  DefenderUnit {
    kind,
    gear,
    protection,
  }
}

impl FightTable {
  /// The waves of the arena `arena` (0 first rank, 1 second rank, 2
  /// champion) of `level`.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5 or `arena` is not 0 to 2.
  pub fn waves(level: u8, arena: u8) -> Waves {
    assert!((1..=5).contains(&level), "a level is 1 to 5, got {level}");
    assert!(arena < 3, "an arena is 0 to 2, got {arena}");
    LEVELS[usize::from(level) - 1][usize::from(arena)]
  }

  /// The number of waves of `level`, in all of its arenas.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5.
  pub fn wave_count(level: u8) -> usize {
    (0..3).map(|arena| FightTable::waves(level, arena).len()).sum()
  }

  /// The number that the wave `index` of `arena` has among the waves of
  /// `level`, from 1 on.
  ///
  /// # Panics
  ///
  /// As `waves`.
  pub fn wave_number(level: u8, arena: u8, index: usize) -> usize {
    let before: usize =
      (0..arena).map(|a| FightTable::waves(level, a).len()).sum();
    before + index + 1
  }

  /// What the chat calls the wave `index` of `arena`: "Level 2, wave 1 of
  /// 3".
  ///
  /// # Panics
  ///
  /// As `waves`.
  pub fn title(level: u8, arena: u8, index: usize) -> String {
    let number = FightTable::wave_number(level, arena, index);
    let count = FightTable::wave_count(level);
    format!("Level {level}, wave {number} of {count}")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The waves of `level` in the order in which the player meets them.
  fn waves_of(level: u8) -> Vec<&'static [DefenderUnit]> {
    (0..3)
      .flat_map(|arena| FightTable::waves(level, arena).iter().copied())
      .collect()
  }

  /// The one kind of the creatures of `wave`.
  fn kind_of(wave: &[DefenderUnit]) -> MobKind {
    assert!(wave.iter().all(|u| u.kind == wave[0].kind), "one kind");
    wave[0].kind
  }

  /// What a unit wears and carries, but for its armour's enchantment.
  fn gear_of(wave: &[DefenderUnit]) -> Vec<ItemKind> {
    wave[0].gear.iter().map(|(_, item)| *item).collect()
  }

  #[test]
  fn r670_the_waves_are_those_of_the_owners_table() {
    let (zombie, bow) = (MobKind::Zombie, MobKind::Skeleton);
    let wither = MobKind::WitherSkeleton;
    let table: [(u8, [(MobKind, usize); 3]); 5] = [
      (1, [(zombie, 1), (zombie, 2), (zombie, 3)]),
      (2, [(bow, 1), (bow, 2), (bow, 3)]),
      (3, [(wither, 1), (wither, 2), (wither, 3)]),
      (4, [(zombie, 1), (zombie, 2), (zombie, 3)]),
      (5, [(zombie, 3), (bow, 3), (wither, 3)]),
    ];
    for (level, want) in table {
      let waves = waves_of(level);
      let got: Vec<(MobKind, usize)> =
        waves.iter().map(|w| (kind_of(w), w.len())).collect();
      assert_eq!(got, want, "level {level}");
      assert_eq!(FightTable::wave_count(level), 3);
      for arena in 0..3 {
        let number = FightTable::wave_number(level, arena, 0);
        assert_eq!(number, usize::from(arena) + 1, "level {level}");
      }
    }
  }

  #[test]
  fn r670_the_gear_is_that_of_the_owners_table() {
    let suit = |m: ArmorMaterial| {
      ArmorPiece::ALL.map(|piece| ItemKind::Armor(piece, m)).to_vec()
    };
    let with = |held: ItemKind, m: ArmorMaterial| {
      let mut all = vec![held];
      all.extend(suit(m));
      all
    };
    let axe = |m: ToolMaterial| ItemKind::Tool(ToolKind::Axe, m);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone);
    let netherite = ArmorMaterial::Netherite;
    let last = waves_of(5);
    let armed = with(axe(ToolMaterial::Netherite), netherite);
    assert_eq!(gear_of(last[0]), armed);
    assert_eq!(gear_of(last[1]), with(ItemKind::Bow, netherite));
    assert_eq!(gear_of(last[2]), with(sword, netherite));
    for wave in waves_of(4) {
      let iron = with(axe(ToolMaterial::Iron), ArmorMaterial::Iron);
      assert_eq!(gear_of(wave), iron);
    }
    assert!(gear_of(waves_of(1)[0]).is_empty());
    assert_eq!(gear_of(waves_of(2)[0]), [ItemKind::Bow]);
    assert_eq!(gear_of(waves_of(3)[0]), [sword]);
    for level in 1..=5 {
      for unit in waves_of(level).concat() {
        assert_eq!(unit.protection, u8::from(level == 5), "level {level}");
      }
    }
  }
}
