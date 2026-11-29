//! Item stacks, inventories, containers, click rules, crafting,
//! smelting, durability, and armor helpers. No world dependency.
//!
//! Contract: docs/architecture.md section 3.5; crates/items/README.md
//! lists the spec sections, our own rules, and the deferred items.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod armor_stats;
mod block_entities;
mod block_entity;
mod click_action;
mod click_result;
mod container;
mod craft_match;
mod crafting_grid;
mod equipment_slot;
mod furnace;
mod furnace_tick;
mod hand;
mod item_stack;
mod loot_entry;
mod loot_table;
mod loot_tables;
mod menu;
mod menu_click;
mod menu_kind;
mod player_inventory;
mod slot_ref;
mod stonecut_state;

pub use armor_stats::ArmorStats;
pub use block_entities::BlockEntities;
pub use block_entity::BlockEntity;
pub use click_action::ClickAction;
pub use click_result::ClickResult;
pub use container::Container;
pub use craft_match::CraftMatch;
pub use crafting_grid::CraftingGrid;
pub use equipment_slot::EquipmentSlot;
pub use furnace::Furnace;
pub use furnace_tick::FurnaceTick;
pub use hand::Hand;
pub use item_stack::ItemStack;
pub use loot_entry::LootEntry;
pub use loot_table::LootTable;
pub use loot_tables::IGLOO_CHEST;
pub use menu::Menu;
pub use menu_kind::MenuKind;
pub use player_inventory::PlayerInventory;
pub use slot_ref::SlotRef;
pub use stonecut_state::StonecutState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
