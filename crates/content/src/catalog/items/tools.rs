//! Spec 6.2, 6.3 (L2398-L2539): expected rows 37.
//!
//! Kinds: `Tool(k, m)` for the 5 `ToolKind`s by the 7 `ToolMaterial`s (each
//! with its `ToolDef` (L2473-L2502), `max_damage` the material durability,
//! `max_stack` 1), Shears (238 (L2446)), Flint and Steel (64 (L2451)).
//! Netherite rows are data only (R6 pattern).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::items::item_row::ItemRow;
use crate::{ItemKind, ItemUse, ToolDef, ToolKind, ToolMaterial};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tools, swords, shears, and flint and steel (Spec 6.2, 6.3).
pub(crate) const TOOLS: &[ItemRow] = &[
  // [L2500][L2503] Wooden Pickaxe: APPROX name, +1.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood),
    name: "wooden_pickaxe",
    display_name: "Wooden Pickaxe",
    max_stack: 1,
    max_damage: 59,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Wood,
      attack_damage: 1.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2500][L2503] Stone Pickaxe: +2.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone),
    name: "stone_pickaxe",
    display_name: "Stone Pickaxe",
    max_stack: 1,
    max_damage: 131,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Stone,
      attack_damage: 2.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2500][L2503] Copper Pickaxe: APPROX name, +2.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Copper),
    name: "copper_pickaxe",
    display_name: "Copper Pickaxe",
    max_stack: 1,
    max_damage: 190,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Copper,
      attack_damage: 2.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2500][L2503] Iron Pickaxe: +3.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
    name: "iron_pickaxe",
    display_name: "Iron Pickaxe",
    max_stack: 1,
    max_damage: 250,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Iron,
      attack_damage: 3.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2500][L2503] Golden Pickaxe: +1.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Gold),
    name: "golden_pickaxe",
    display_name: "Golden Pickaxe",
    max_stack: 1,
    max_damage: 32,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Gold,
      attack_damage: 1.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2500][L2503] Diamond Pickaxe: +4.0 damage, -2.8 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond),
    name: "diamond_pickaxe",
    display_name: "Diamond Pickaxe",
    max_stack: 1,
    max_damage: 1561,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Diamond,
      attack_damage: 4.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2381][L2500][L2503] Netherite Pickaxe: fire immune, APPROX name.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Netherite),
    name: "netherite_pickaxe",
    display_name: "Netherite Pickaxe",
    max_stack: 1,
    max_damage: 2031,
    fire_resistant: true,
    tool: Some(ToolDef {
      kind: ToolKind::Pickaxe,
      material: ToolMaterial::Netherite,
      attack_damage: 5.0,
      attack_speed: -2.8,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2491][L2488] Wooden Axe: +6.0 damage, -3.2 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Wood),
    name: "wooden_axe",
    display_name: "Wooden Axe",
    max_stack: 1,
    max_damage: 59,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Wood,
      attack_damage: 6.0,
      attack_speed: -3.2,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2492][L2488] Stone Axe: +8.0 damage, -3.2 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone),
    name: "stone_axe",
    display_name: "Stone Axe",
    max_stack: 1,
    max_damage: 131,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Stone,
      attack_damage: 8.0,
      attack_speed: -3.2,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2493][L2488] Copper Axe: +8.0 damage, -3.2 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Copper),
    name: "copper_axe",
    display_name: "Copper Axe",
    max_stack: 1,
    max_damage: 190,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Copper,
      attack_damage: 8.0,
      attack_speed: -3.2,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2494][L2488] Iron Axe: +8.0 damage, -3.1 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron),
    name: "iron_axe",
    display_name: "Iron Axe",
    max_stack: 1,
    max_damage: 250,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Iron,
      attack_damage: 8.0,
      attack_speed: -3.1,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2495][L2488] Golden Axe: +6.0 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Gold),
    name: "golden_axe",
    display_name: "Golden Axe",
    max_stack: 1,
    max_damage: 32,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Gold,
      attack_damage: 6.0,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2496][L2488] Diamond Axe: +8.0 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Diamond),
    name: "diamond_axe",
    display_name: "Diamond Axe",
    max_stack: 1,
    max_damage: 1561,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Diamond,
      attack_damage: 8.0,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2381][L2497] Netherite Axe: fire immune, +9.0 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Axe, ToolMaterial::Netherite),
    name: "netherite_axe",
    display_name: "Netherite Axe",
    max_stack: 1,
    max_damage: 2031,
    fire_resistant: true,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Axe,
      material: ToolMaterial::Netherite,
      attack_damage: 9.0,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Wooden Shovel: APPROX name, +1.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Wood),
    name: "wooden_shovel",
    display_name: "Wooden Shovel",
    max_stack: 1,
    max_damage: 59,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Wood,
      attack_damage: 1.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Stone Shovel: APPROX name, +2.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Stone),
    name: "stone_shovel",
    display_name: "Stone Shovel",
    max_stack: 1,
    max_damage: 131,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Stone,
      attack_damage: 2.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Copper Shovel: APPROX name, +2.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Copper),
    name: "copper_shovel",
    display_name: "Copper Shovel",
    max_stack: 1,
    max_damage: 190,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Copper,
      attack_damage: 2.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Iron Shovel: +3.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron),
    name: "iron_shovel",
    display_name: "Iron Shovel",
    max_stack: 1,
    max_damage: 250,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Iron,
      attack_damage: 3.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Golden Shovel: APPROX name, +1.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Gold),
    name: "golden_shovel",
    display_name: "Golden Shovel",
    max_stack: 1,
    max_damage: 32,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Gold,
      attack_damage: 1.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2501][L2503] Diamond Shovel: +4.5 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Diamond),
    name: "diamond_shovel",
    display_name: "Diamond Shovel",
    max_stack: 1,
    max_damage: 1561,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Diamond,
      attack_damage: 4.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2381][L2501][L2503] Netherite Shovel: fire immune, APPROX name.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Netherite),
    name: "netherite_shovel",
    display_name: "Netherite Shovel",
    max_stack: 1,
    max_damage: 2031,
    fire_resistant: true,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Shovel,
      material: ToolMaterial::Netherite,
      attack_damage: 5.5,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Wooden Hoe: +0.0 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood),
    name: "wooden_hoe",
    display_name: "Wooden Hoe",
    max_stack: 1,
    max_damage: 59,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Wood,
      attack_damage: 0.0,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Stone Hoe: APPROX name, +0.0 damage, -2.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Stone),
    name: "stone_hoe",
    display_name: "Stone Hoe",
    max_stack: 1,
    max_damage: 131,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Stone,
      attack_damage: 0.0,
      attack_speed: -2.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Copper Hoe: APPROX name, +0.0 damage, -2.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Copper),
    name: "copper_hoe",
    display_name: "Copper Hoe",
    max_stack: 1,
    max_damage: 190,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Copper,
      attack_damage: 0.0,
      attack_speed: -2.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Iron Hoe: APPROX name, +0.0 damage, -1.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Iron),
    name: "iron_hoe",
    display_name: "Iron Hoe",
    max_stack: 1,
    max_damage: 250,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Iron,
      attack_damage: 0.0,
      attack_speed: -1.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Golden Hoe: APPROX name, +0.0 damage, -3.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Gold),
    name: "golden_hoe",
    display_name: "Golden Hoe",
    max_stack: 1,
    max_damage: 32,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Gold,
      attack_damage: 0.0,
      attack_speed: -3.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2502][L2503] Diamond Hoe: +0.0 damage, 0.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Diamond),
    name: "diamond_hoe",
    display_name: "Diamond Hoe",
    max_stack: 1,
    max_damage: 1561,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Diamond,
      attack_damage: 0.0,
      attack_speed: 0.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2381][L2502] Netherite Hoe: fire immune, +0.0 damage, 0.0 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Netherite),
    name: "netherite_hoe",
    display_name: "Netherite Hoe",
    max_stack: 1,
    max_damage: 2031,
    fire_resistant: true,
    use_kind: ItemUse::ToolAction,
    tool: Some(ToolDef {
      kind: ToolKind::Hoe,
      material: ToolMaterial::Netherite,
      attack_damage: 0.0,
      attack_speed: 0.0,
      wear_per_block: 1,
      wear_per_attack: 2,
    }),
    ..ItemRow::BASE
  },
  // [L2477][L2474] Wooden Sword: +3.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood),
    name: "wooden_sword",
    display_name: "Wooden Sword",
    max_stack: 1,
    max_damage: 59,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Wood,
      attack_damage: 3.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2478][L2474] Stone Sword: +4.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
    name: "stone_sword",
    display_name: "Stone Sword",
    max_stack: 1,
    max_damage: 131,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Stone,
      attack_damage: 4.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2479][L2474] Copper Sword: +4.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Copper),
    name: "copper_sword",
    display_name: "Copper Sword",
    max_stack: 1,
    max_damage: 190,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Copper,
      attack_damage: 4.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2480][L2474] Iron Sword: +5.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
    name: "iron_sword",
    display_name: "Iron Sword",
    max_stack: 1,
    max_damage: 250,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Iron,
      attack_damage: 5.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2481][L2474] Golden Sword: +3.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Gold),
    name: "golden_sword",
    display_name: "Golden Sword",
    max_stack: 1,
    max_damage: 32,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Gold,
      attack_damage: 3.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2482][L2474] Diamond Sword: +6.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond),
    name: "diamond_sword",
    display_name: "Diamond Sword",
    max_stack: 1,
    max_damage: 1561,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Diamond,
      attack_damage: 6.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2381][L2483] Netherite Sword: fire immune, +7.0 damage, -2.4 speed.
  ItemRow {
    kind: ItemKind::Tool(ToolKind::Sword, ToolMaterial::Netherite),
    name: "netherite_sword",
    display_name: "Netherite Sword",
    max_stack: 1,
    max_damage: 2031,
    fire_resistant: true,
    tool: Some(ToolDef {
      kind: ToolKind::Sword,
      material: ToolMaterial::Netherite,
      attack_damage: 7.0,
      attack_speed: -2.4,
      wear_per_block: 2,
      wear_per_attack: 1,
    }),
    ..ItemRow::BASE
  },
  // [L2445-L2446] Shears: durability 238, stack 1.
  ItemRow {
    kind: ItemKind::Shears,
    name: "shears",
    display_name: "Shears",
    max_stack: 1,
    max_damage: 238,
    use_kind: ItemUse::ToolAction,
    ..ItemRow::BASE
  },
  // [L2451] Flint and Steel: durability 64, ignites.
  ItemRow {
    kind: ItemKind::FlintAndSteel,
    name: "flint_and_steel",
    display_name: "Flint and Steel",
    max_stack: 1,
    max_damage: 64,
    use_kind: ItemUse::Ignite,
    ..ItemRow::BASE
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
