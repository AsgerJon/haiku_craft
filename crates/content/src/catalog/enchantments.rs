//! Spec 7.7 (L2999-L3043) and 10.8 (L4817-L4881): 43 rows.
//!
//! One `EnchantmentDef` per `Enchantment`, in the 7.7 table order.
//! The 7.7 and 10.8 values agree for every row; a comment names
//! the lines used. Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  CostRange, EnchantTarget, Enchantment, EnchantmentDef,
  ExclusivityGroup,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The 43 enchantment rows (Spec 7.7, 10.8).
pub(crate) const ENCHANTMENTS: &[EnchantmentDef] = &[
  // [L3001][L4817] Protection: anvil 1, weight 10, max level 4. Min 1 + 11
  // per level above the first; max 12 + 11 per level above the first.
  // Applies to armour [L4817]. Exclusivity group Armor protection [L4803].
  // In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Protection,
    display_name: "Protection",
    anvil_cost: 1,
    weight: 10,
    max_level: 4,
    min_cost: CostRange::new(1, 11),
    max_cost: CostRange::new(12, 11),
    targets: &[EnchantTarget::Armor],
    group: Some(ExclusivityGroup::ArmorProtection),
    treasure: false,
    curse: false,
  },
  // [L3002][L4818] Fire Protection: anvil 2, weight 5, max level 4. Min 10 +
  // 8 per level above the first; max 18 + 8 per level above the first.
  // Applies to armour [L4818]. Exclusivity group Armor protection [L4803].
  // In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::FireProtection,
    display_name: "Fire Protection",
    anvil_cost: 2,
    weight: 5,
    max_level: 4,
    min_cost: CostRange::new(10, 8),
    max_cost: CostRange::new(18, 8),
    targets: &[EnchantTarget::Armor],
    group: Some(ExclusivityGroup::ArmorProtection),
    treasure: false,
    curse: false,
  },
  // [L3003][L4821] Feather Falling: anvil 2, weight 5, max level 4. Min 5 +
  // 6 per level above the first; max 11 + 6 per level above the first.
  // Applies to boots [L4821]. No exclusivity group. In the table set
  // [L3088].
  EnchantmentDef {
    enchantment: Enchantment::FeatherFalling,
    display_name: "Feather Falling",
    anvil_cost: 2,
    weight: 5,
    max_level: 4,
    min_cost: CostRange::new(5, 6),
    max_cost: CostRange::new(11, 6),
    targets: &[EnchantTarget::Boots],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3004][L4819] Blast Protection: anvil 4, weight 2, max level 4. Min 5 +
  // 8 per level above the first; max 13 + 8 per level above the first.
  // Applies to armour [L4819]. Exclusivity group Armor protection [L4803].
  // In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::BlastProtection,
    display_name: "Blast Protection",
    anvil_cost: 4,
    weight: 2,
    max_level: 4,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(13, 8),
    targets: &[EnchantTarget::Armor],
    group: Some(ExclusivityGroup::ArmorProtection),
    treasure: false,
    curse: false,
  },
  // [L3005][L4820] Projectile Protection: anvil 2, weight 5, max level 4.
  // Min 3 + 6 per level above the first; max 9 + 6 per level above the
  // first. Applies to armour [L4820]. Exclusivity group Armor protection
  // [L4803]. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::ProjectileProtection,
    display_name: "Projectile Protection",
    anvil_cost: 2,
    weight: 5,
    max_level: 4,
    min_cost: CostRange::new(3, 6),
    max_cost: CostRange::new(9, 6),
    targets: &[EnchantTarget::Armor],
    group: Some(ExclusivityGroup::ArmorProtection),
    treasure: false,
    curse: false,
  },
  // [L3006][L4822] Respiration: anvil 4, weight 2, max level 3. Min 10 + 10
  // per level above the first; max 40 + 10 per level above the first.
  // Applies to helmets [L4822]. No exclusivity group. In the table set
  // [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Respiration,
    display_name: "Respiration",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(10, 10),
    max_cost: CostRange::new(40, 10),
    targets: &[EnchantTarget::Helmet],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3007][L4823] Aqua Affinity: anvil 4, weight 2, max level 1. Min 1; max
  // 41. Applies to helmets [L4823]. No exclusivity group. In the table set
  // [L3088].
  EnchantmentDef {
    enchantment: Enchantment::AquaAffinity,
    display_name: "Aqua Affinity",
    anvil_cost: 4,
    weight: 2,
    max_level: 1,
    min_cost: CostRange::new(1, 0),
    max_cost: CostRange::new(41, 0),
    targets: &[EnchantTarget::Helmet],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3008][L4824] Thorns: anvil 8, weight 1, max level 3. Min 10 + 20 per
  // level above the first; max 60 + 20 per level above the first. Applies to
  // armour [L4824]. No exclusivity group. In the table set [L3088].
  // Chestplates are the primary item set (L4824); the primary set is not
  // held (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Thorns,
    display_name: "Thorns",
    anvil_cost: 8,
    weight: 1,
    max_level: 3,
    min_cost: CostRange::new(10, 20),
    max_cost: CostRange::new(60, 20),
    targets: &[EnchantTarget::Armor],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3009][L4825] Depth Strider: anvil 4, weight 2, max level 3. Min 10 +
  // 10 per level above the first; max 25 + 10 per level above the first.
  // Applies to boots [L4825]. Exclusivity group Boots [L4804]. In the table
  // set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::DepthStrider,
    display_name: "Depth Strider",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(10, 10),
    max_cost: CostRange::new(25, 10),
    targets: &[EnchantTarget::Boots],
    group: Some(ExclusivityGroup::Boots),
    treasure: false,
    curse: false,
  },
  // [L3010][L4826] Frost Walker: anvil 4, weight 2, max level 2. Min 10 + 10
  // per level above the first; max 25 + 10 per level above the first.
  // Applies to boots [L4826]. Exclusivity group Boots [L4804]. Treasure, so
  // never offered by the table [L3091].
  EnchantmentDef {
    enchantment: Enchantment::FrostWalker,
    display_name: "Frost Walker",
    anvil_cost: 4,
    weight: 2,
    max_level: 2,
    min_cost: CostRange::new(10, 10),
    max_cost: CostRange::new(25, 10),
    targets: &[EnchantTarget::Boots],
    group: Some(ExclusivityGroup::Boots),
    treasure: true,
    curse: false,
  },
  // [L3011][L4827] Soul Speed: anvil 8, weight 1, max level 3. Min 10 + 10
  // per level above the first; max 25 + 10 per level above the first.
  // Applies to boots [L4827]. No exclusivity group. Treasure, so never
  // offered by the table [L3091].
  EnchantmentDef {
    enchantment: Enchantment::SoulSpeed,
    display_name: "Soul Speed",
    anvil_cost: 8,
    weight: 1,
    max_level: 3,
    min_cost: CostRange::new(10, 10),
    max_cost: CostRange::new(25, 10),
    targets: &[EnchantTarget::Boots],
    group: None,
    treasure: true,
    curse: false,
  },
  // [L3012][L4828] Swift Sneak: anvil 8, weight 1, max level 3. Min 25 + 25
  // per level above the first; max 75 + 25 per level above the first.
  // Applies to leggings [L4828]. No exclusivity group. Treasure, so never
  // offered by the table [L3091].
  EnchantmentDef {
    enchantment: Enchantment::SwiftSneak,
    display_name: "Swift Sneak",
    anvil_cost: 8,
    weight: 1,
    max_level: 3,
    min_cost: CostRange::new(25, 25),
    max_cost: CostRange::new(75, 25),
    targets: &[EnchantTarget::Leggings],
    group: None,
    treasure: true,
    curse: false,
  },
  // [L3013][L4839] Sharpness: anvil 1, weight 10, max level 5. Min 1 + 11
  // per level above the first; max 21 + 11 per level above the first.
  // Applies to swords, spears, axes [L4839]. Exclusivity group Damage
  // [L4807]. In the table set [L3088]. Matches no v1 item yet: Spear (gap,
  // R330).
  EnchantmentDef {
    enchantment: Enchantment::Sharpness,
    display_name: "Sharpness",
    anvil_cost: 1,
    weight: 10,
    max_level: 5,
    min_cost: CostRange::new(1, 11),
    max_cost: CostRange::new(21, 11),
    targets: &[
      EnchantTarget::Sword,
      EnchantTarget::Spear,
      EnchantTarget::Axe,
    ],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3014][L4840] Smite: anvil 2, weight 5, max level 5. Min 5 + 8 per
  // level above the first; max 25 + 8 per level above the first. Applies to
  // swords, spears, axes, maces [L4840]. Exclusivity group Damage [L4807].
  // In the table set [L3088]. Matches no v1 item yet: Spear, Mace (gap,
  // R330).
  EnchantmentDef {
    enchantment: Enchantment::Smite,
    display_name: "Smite",
    anvil_cost: 2,
    weight: 5,
    max_level: 5,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(25, 8),
    targets: &[
      EnchantTarget::Sword,
      EnchantTarget::Spear,
      EnchantTarget::Axe,
      EnchantTarget::Mace,
    ],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3015][L4841] Bane of Arthropods: anvil 2, weight 5, max level 5. Min 5
  // + 8 per level above the first; max 25 + 8 per level above the first.
  // Applies to swords, spears, axes, maces [L4841]. Exclusivity group Damage
  // [L4807]. In the table set [L3088]. Matches no v1 item yet: Spear, Mace
  // (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::BaneOfArthropods,
    display_name: "Bane of Arthropods",
    anvil_cost: 2,
    weight: 5,
    max_level: 5,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(25, 8),
    targets: &[
      EnchantTarget::Sword,
      EnchantTarget::Spear,
      EnchantTarget::Axe,
      EnchantTarget::Mace,
    ],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3016][L4846] Knockback: anvil 2, weight 5, max level 2. Min 5 + 20 per
  // level above the first; max 55 + 20 per level above the first. Applies to
  // swords, spears [L4846]. No exclusivity group. In the table set [L3088].
  // Matches no v1 item yet: Spear (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Knockback,
    display_name: "Knockback",
    anvil_cost: 2,
    weight: 5,
    max_level: 2,
    min_cost: CostRange::new(5, 20),
    max_cost: CostRange::new(55, 20),
    targets: &[EnchantTarget::Sword, EnchantTarget::Spear],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3017][L4847] Fire Aspect: anvil 4, weight 2, max level 2. Min 10 + 20
  // per level above the first; max 60 + 20 per level above the first.
  // Applies to swords, spears, maces [L4847]. No exclusivity group. In the
  // table set [L3088]. Matches no v1 item yet: Spear, Mace (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::FireAspect,
    display_name: "Fire Aspect",
    anvil_cost: 4,
    weight: 2,
    max_level: 2,
    min_cost: CostRange::new(10, 20),
    max_cost: CostRange::new(60, 20),
    targets: &[
      EnchantTarget::Sword,
      EnchantTarget::Spear,
      EnchantTarget::Mace,
    ],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3018][L4848] Looting: anvil 4, weight 2, max level 3. Min 15 + 9 per
  // level above the first; max 65 + 9 per level above the first. Applies to
  // swords, spears [L4848]. No exclusivity group. In the table set [L3088].
  // Matches no v1 item yet: Spear (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Looting,
    display_name: "Looting",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[EnchantTarget::Sword, EnchantTarget::Spear],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3019][L4849] Sweeping Edge: anvil 4, weight 2, max level 3. Min 5 + 9
  // per level above the first; max 20 + 9 per level above the first. Applies
  // to swords [L4849]. No exclusivity group. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::SweepingEdge,
    display_name: "Sweeping Edge",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(5, 9),
    max_cost: CostRange::new(20, 9),
    targets: &[EnchantTarget::Sword],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3020][L4851] Efficiency: anvil 1, weight 10, max level 5. Min 1 + 10
  // per level above the first; max 51 + 10 per level above the first.
  // Applies to axes, pickaxes, shovels, hoes, shears [L4851]. No exclusivity
  // group. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Efficiency,
    display_name: "Efficiency",
    anvil_cost: 1,
    weight: 10,
    max_level: 5,
    min_cost: CostRange::new(1, 10),
    max_cost: CostRange::new(51, 10),
    targets: &[
      EnchantTarget::Axe,
      EnchantTarget::Pickaxe,
      EnchantTarget::Shovel,
      EnchantTarget::Hoe,
      EnchantTarget::Shears,
    ],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3021][L4852] Silk Touch: anvil 8, weight 1, max level 1. Min 15; max
  // 65. Applies to axes, pickaxes, shovels, hoes [L4852]. Exclusivity group
  // Mining [L4808]. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::SilkTouch,
    display_name: "Silk Touch",
    anvil_cost: 8,
    weight: 1,
    max_level: 1,
    min_cost: CostRange::new(15, 0),
    max_cost: CostRange::new(65, 0),
    targets: &[
      EnchantTarget::Axe,
      EnchantTarget::Pickaxe,
      EnchantTarget::Shovel,
      EnchantTarget::Hoe,
    ],
    group: Some(ExclusivityGroup::Mining),
    treasure: false,
    curse: false,
  },
  // [L3022][L4877] Unbreaking: anvil 2, weight 5, max level 3. Min 5 + 8 per
  // level above the first; max 55 + 8 per level above the first. Applies to
  // items with durability [L4877]. No exclusivity group. In the table set
  // [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Unbreaking,
    display_name: "Unbreaking",
    anvil_cost: 2,
    weight: 5,
    max_level: 3,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(55, 8),
    targets: &[EnchantTarget::Durability],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3023][L4853] Fortune: anvil 4, weight 2, max level 3. Min 15 + 9 per
  // level above the first; max 65 + 9 per level above the first. Applies to
  // axes, pickaxes, shovels, hoes [L4853]. Exclusivity group Mining [L4808].
  // In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Fortune,
    display_name: "Fortune",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[
      EnchantTarget::Axe,
      EnchantTarget::Pickaxe,
      EnchantTarget::Shovel,
      EnchantTarget::Hoe,
    ],
    group: Some(ExclusivityGroup::Mining),
    treasure: false,
    curse: false,
  },
  // [L3024][L4854] Power: anvil 1, weight 10, max level 5. Min 1 + 10 per
  // level above the first; max 16 + 10 per level above the first. Applies to
  // bows [L4854]. No exclusivity group. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Power,
    display_name: "Power",
    anvil_cost: 1,
    weight: 10,
    max_level: 5,
    min_cost: CostRange::new(1, 10),
    max_cost: CostRange::new(16, 10),
    targets: &[EnchantTarget::Bow],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3025][L4855] Punch: anvil 4, weight 2, max level 2. Min 12 + 20 per
  // level above the first; max 37 + 20 per level above the first. Applies to
  // bows [L4855]. No exclusivity group. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Punch,
    display_name: "Punch",
    anvil_cost: 4,
    weight: 2,
    max_level: 2,
    min_cost: CostRange::new(12, 20),
    max_cost: CostRange::new(37, 20),
    targets: &[EnchantTarget::Bow],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3026][L4856] Flame: anvil 4, weight 2, max level 1. Min 20; max 50.
  // Applies to bows [L4856]. No exclusivity group. In the table set [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Flame,
    display_name: "Flame",
    anvil_cost: 4,
    weight: 2,
    max_level: 1,
    min_cost: CostRange::new(20, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Bow],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3027][L4857] Infinity: anvil 8, weight 1, max level 1. Min 20; max 50.
  // Applies to bows [L4857]. Exclusivity group Bow [L4805]. In the table set
  // [L3088].
  EnchantmentDef {
    enchantment: Enchantment::Infinity,
    display_name: "Infinity",
    anvil_cost: 8,
    weight: 1,
    max_level: 1,
    min_cost: CostRange::new(20, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Bow],
    group: Some(ExclusivityGroup::Bow),
    treasure: false,
    curse: false,
  },
  // [L3028][L4880] Luck of the Sea: anvil 4, weight 2, max level 3. Min 15 +
  // 9 per level above the first; max 65 + 9 per level above the first.
  // Applies to fishing rods [L4880]. No exclusivity group. In the table set
  // [L3088]. Matches no v1 item yet: Fishing Rod (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::LuckOfTheSea,
    display_name: "Luck of the Sea",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[EnchantTarget::FishingRod],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3029][L4881] Lure: anvil 4, weight 2, max level 3. Min 15 + 9 per
  // level above the first; max 65 + 9 per level above the first. Applies to
  // fishing rods [L4881]. No exclusivity group. In the table set [L3088].
  // Matches no v1 item yet: Fishing Rod (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Lure,
    display_name: "Lure",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[EnchantTarget::FishingRod],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3030][L4861] Loyalty: anvil 2, weight 5, max level 3. Min 12 + 7 per
  // level above the first; max 50 flat. Applies to tridents [L4861].
  // Exclusivity group Trident [L4809]. In the table set [L3088]. Matches no
  // v1 item yet: Trident (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Loyalty,
    display_name: "Loyalty",
    anvil_cost: 2,
    weight: 5,
    max_level: 3,
    min_cost: CostRange::new(12, 7),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Trident],
    group: Some(ExclusivityGroup::Trident),
    treasure: false,
    curse: false,
  },
  // [L3031][L4842] Impaling: anvil 4, weight 2, max level 5. Min 1 + 8 per
  // level above the first; max 21 + 8 per level above the first. Applies to
  // tridents [L4842]. Exclusivity group Damage [L4807]. In the table set
  // [L3088]. Matches no v1 item yet: Trident (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Impaling,
    display_name: "Impaling",
    anvil_cost: 4,
    weight: 2,
    max_level: 5,
    min_cost: CostRange::new(1, 8),
    max_cost: CostRange::new(21, 8),
    targets: &[EnchantTarget::Trident],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3032][L4862] Riptide: anvil 4, weight 2, max level 3. Min 17 + 7 per
  // level above the first; max 50 flat. Applies to tridents [L4862].
  // Exclusivity group Trident [L4809]. In the table set [L3088]. Matches no
  // v1 item yet: Trident (gap, R330). Excludes Loyalty and Channeling; those
  // two combine (L4809, garbled).
  EnchantmentDef {
    enchantment: Enchantment::Riptide,
    display_name: "Riptide",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(17, 7),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Trident],
    group: Some(ExclusivityGroup::Trident),
    treasure: false,
    curse: false,
  },
  // [L3033][L4863] Channeling: anvil 8, weight 1, max level 1. Min 25; max
  // 50. Applies to tridents [L4863]. Exclusivity group Trident [L4809]. In
  // the table set [L3088]. Matches no v1 item yet: Trident (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Channeling,
    display_name: "Channeling",
    anvil_cost: 8,
    weight: 1,
    max_level: 1,
    min_cost: CostRange::new(25, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Trident],
    group: Some(ExclusivityGroup::Trident),
    treasure: false,
    curse: false,
  },
  // [L3034][L4858] Multishot: anvil 4, weight 2, max level 1. Min 20; max
  // 50. Applies to crossbows [L4858]. Exclusivity group Crossbow [L4806]. In
  // the table set [L3088]. Matches no v1 item yet: Crossbow (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Multishot,
    display_name: "Multishot",
    anvil_cost: 4,
    weight: 2,
    max_level: 1,
    min_cost: CostRange::new(20, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Crossbow],
    group: Some(ExclusivityGroup::Crossbow),
    treasure: false,
    curse: false,
  },
  // [L3035][L4860] Quick Charge: anvil 2, weight 5, max level 3. Min 12 + 20
  // per level above the first; max 50 flat. Applies to crossbows [L4860]. No
  // exclusivity group. In the table set [L3088]. Matches no v1 item yet:
  // Crossbow (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::QuickCharge,
    display_name: "Quick Charge",
    anvil_cost: 2,
    weight: 5,
    max_level: 3,
    min_cost: CostRange::new(12, 20),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Crossbow],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3036][L4859] Piercing: anvil 1, weight 10, max level 4. Min 1 + 10 per
  // level above the first; max 50 flat. Applies to crossbows [L4859].
  // Exclusivity group Crossbow [L4806]. In the table set [L3088]. Matches no
  // v1 item yet: Crossbow (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Piercing,
    display_name: "Piercing",
    anvil_cost: 1,
    weight: 10,
    max_level: 4,
    min_cost: CostRange::new(1, 10),
    max_cost: CostRange::new(50, 0),
    targets: &[EnchantTarget::Crossbow],
    group: Some(ExclusivityGroup::Crossbow),
    treasure: false,
    curse: false,
  },
  // [L3037][L4843] Density: anvil 2, weight 5, max level 5. Min 5 + 8 per
  // level above the first; max 25 + 8 per level above the first. Applies to
  // maces [L4843]. Exclusivity group Damage [L4807]. In the table set
  // [L3088]. Matches no v1 item yet: Mace (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Density,
    display_name: "Density",
    anvil_cost: 2,
    weight: 5,
    max_level: 5,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(25, 8),
    targets: &[EnchantTarget::Mace],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3038][L4844] Breach: anvil 4, weight 2, max level 4. Min 15 + 9 per
  // level above the first; max 65 + 9 per level above the first. Applies to
  // maces [L4844]. Exclusivity group Damage [L4807]. In the table set
  // [L3088]. Matches no v1 item yet: Mace (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Breach,
    display_name: "Breach",
    anvil_cost: 4,
    weight: 2,
    max_level: 4,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[EnchantTarget::Mace],
    group: Some(ExclusivityGroup::Damage),
    treasure: false,
    curse: false,
  },
  // [L3039][L4845] Wind Burst: anvil 4, weight 2, max level 3. Min 15 + 9
  // per level above the first; max 65 + 9 per level above the first. Applies
  // to maces [L4845]. No exclusivity group. Treasure, so never offered by
  // the table [L3091]. Matches no v1 item yet: Mace (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::WindBurst,
    display_name: "Wind Burst",
    anvil_cost: 4,
    weight: 2,
    max_level: 3,
    min_cost: CostRange::new(15, 9),
    max_cost: CostRange::new(65, 9),
    targets: &[EnchantTarget::Mace],
    group: None,
    treasure: true,
    curse: false,
  },
  // [L3040][L4850] Lunge: anvil 2, weight 5, max level 3. Min 5 + 8 per
  // level above the first; max 25 + 8 per level above the first. Applies to
  // spears [L4850]. No exclusivity group. In the table set [L3088]. Matches
  // no v1 item yet: Spear (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::Lunge,
    display_name: "Lunge",
    anvil_cost: 2,
    weight: 5,
    max_level: 3,
    min_cost: CostRange::new(5, 8),
    max_cost: CostRange::new(25, 8),
    targets: &[EnchantTarget::Spear],
    group: None,
    treasure: false,
    curse: false,
  },
  // [L3041][L4878] Mending: anvil 4, weight 2, max level 1. Min 25; max 75
  // (flat). Garbled line: 7.7 prints "25 + 25" and "75 + 25" (L3041), but
  // a single-level enchantment has only its base value (L3045), and 10.8.4
  // (L4878) prints 25 and 75, so the step is 0. Applies to items with
  // durability [L4878]. Exclusivity group Bow [L4805]. Treasure, so never
  // offered by the table [L3091].
  EnchantmentDef {
    enchantment: Enchantment::Mending,
    display_name: "Mending",
    anvil_cost: 4,
    weight: 2,
    max_level: 1,
    min_cost: CostRange::new(25, 0),
    max_cost: CostRange::new(75, 0),
    targets: &[EnchantTarget::Durability],
    group: Some(ExclusivityGroup::Bow),
    treasure: true,
    curse: false,
  },
  // [L3042][L4829] Curse of Binding: anvil 8, weight 1, max level 1. Min 25;
  // max 50. Applies to armour, elytra, skulls and Carved Pumpkin [L4829]. No
  // exclusivity group. Treasure, so never offered by the table [L3091]. A
  // curse [L4799]. The Elytra take it since R558; skulls and the Carved
  // Pumpkin do not yet (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::CurseOfBinding,
    display_name: "Curse of Binding",
    anvil_cost: 8,
    weight: 1,
    max_level: 1,
    min_cost: CostRange::new(25, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[
      EnchantTarget::Armor,
      EnchantTarget::Elytra,
      EnchantTarget::SkullOrPumpkin,
    ],
    group: None,
    treasure: true,
    curse: true,
  },
  // [L3043][L4879] Curse of Vanishing: anvil 8, weight 1, max level 1. Min
  // 25; max 50. Applies to items with durability, compasses, skulls and
  // Carved Pumpkin [L4879]. No exclusivity group. Treasure, so never offered
  // by the table [L3091]. A curse [L4799]. Matches no v1 item yet: Compass,
  // skulls and Carved Pumpkin (gap, R330).
  EnchantmentDef {
    enchantment: Enchantment::CurseOfVanishing,
    display_name: "Curse of Vanishing",
    anvil_cost: 8,
    weight: 1,
    max_level: 1,
    min_cost: CostRange::new(25, 0),
    max_cost: CostRange::new(50, 0),
    targets: &[
      EnchantTarget::Durability,
      EnchantTarget::Compass,
      EnchantTarget::SkullOrPumpkin,
    ],
    group: None,
    treasure: true,
    curse: true,
  },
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
