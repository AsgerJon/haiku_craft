//! Item stacks, inventories, containers, click rules, crafting,
//! smelting, durability, and armor helpers. No world dependency.
//!
//! Contract: docs/architecture.md section 3.5; crates/items/README.md
//! lists the spec sections, our own rules, and the deferred items.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

mod anvil_plan;
mod anvil_state;
mod armor_stats;
mod block_entities;
mod block_entity;
mod book_recipe;
mod brewing_stand;
mod break_drops;
mod cart_plan;
mod click_action;
mod click_result;
mod compass_reading;
mod compass_target;
mod container;
mod craft_match;
mod crafting_grid;
mod enchant_state;
mod enchant_table;
mod equipment_slot;
mod figure_fault;
mod furnace;
mod furnace_tick;
mod grind_plan;
mod hand;
mod hopper;
mod hopper_face;
mod item_stack;
mod kit_table;
mod loot_entry;
mod loot_pool;
mod loot_table;
mod loot_tables;
mod menu;
mod menu_click;
mod menu_kind;
mod offer_plan;
mod offer_state;
mod pair_state;
mod pedestal;
mod pedestal_figure;
mod pedestal_kind;
mod player_inventory;
mod recipe_book_page;
mod recipe_book_state;
mod recipe_filter;
mod recipe_station;
mod sign_side;
mod sign_text;
mod slot_ref;
mod smith_state;
mod spawner_entity;
mod stonecut_state;
mod trade_done;
mod trade_error;
mod trade_list;
mod village_loot_tables;
mod stack_arms;
mod stack_look;

// The chest of an End ship (R567).
mod end_city_loot_tables;
mod book_draw;
// The loom and the books of an End ship (R601).
mod book_id;
mod book_text;
mod lectern;
mod loom_step;
mod weave_state;
mod wing_loom;
mod restock_clock;
mod restock_step;
mod shown_price;
mod stew_draw;
mod trade_draw;
mod trade_terms;
mod trade_visit;

pub use anvil_plan::{AnvilPlan, TOO_EXPENSIVE};
pub use anvil_state::AnvilState;
pub use armor_stats::ArmorStats;
pub use block_entities::BlockEntities;
pub use block_entity::BlockEntity;
pub use book_recipe::BookRecipe;
pub use brewing_stand::{
  BrewingStand, BREW_SPEED, BREW_TICKS, FUEL_USES_PER_POWDER,
};
pub use hopper_face::HopperFace;
pub use break_drops::drops_with_contents;
pub use click_action::ClickAction;
pub use cart_plan::{plan_cartography, CartPlan};
pub use click_result::ClickResult;
pub use compass_reading::{CompassReading, ARRIVED_CELLS};
pub use compass_target::CompassTarget;
pub use container::Container;
pub use craft_match::CraftMatch;
pub use crafting_grid::CraftingGrid;
pub use enchant_state::EnchantState;
pub use enchant_table::{
  can_buy, counts_as_shelf, enchant_at, is_clear_middle, middle_cell,
  modified_level, offer_levels, plan_offer, ring_cells, shelf_power,
  MAX_SHELF_POWER, OFFER_SLOTS,
};
pub use equipment_slot::EquipmentSlot;
pub use figure_fault::FigureFault;
pub use furnace::Furnace;
pub use furnace_tick::FurnaceTick;
pub use grind_plan::{grind_xp, plan_grindstone, GrindPlan};
pub use hand::Hand;
pub use hopper::Hopper;
pub use item_stack::ItemStack;
pub use kit_table::{kit, kit_of_place, KIT_COUNT, KIT_MAX_STACKS};
pub use loot_entry::LootEntry;
pub use loot_pool::LootPool;
pub use loot_table::LootTable;
pub use loot_tables::{
  ABANDONED_CAMP_BARREL, ABANDONED_CAMP_CHEST, ABANDONED_CAMP_SECRET_CHEST,
  ANCIENT_CITY_CHEST, ANCIENT_CITY_ICE_BOX_CHEST, BASTION_BRIDGE_CHEST,
  BASTION_HOGLIN_STABLE_CHEST, BASTION_OTHER_CHEST, BASTION_TREASURE_CHEST,
  BURIED_TREASURE_CHEST, DESERT_PYRAMID_CHEST, DESERT_WELL_SAND,
  IGLOO_CHEST, JUNGLE_TEMPLE_CHEST, MINESHAFT_CHEST, MONSTER_ROOM_CHEST,
  NETHER_BRIDGE_CHEST, OCEAN_RUIN_BIG_CHEST, OCEAN_RUIN_SMALL_CHEST,
  PILLAGER_OUTPOST_CHEST,
  RUINED_PORTAL_CHEST, SHIPWRECK_MAP_CHEST, SHIPWRECK_SUPPLY_CHEST,
  SHIPWRECK_TREASURE_CHEST, STRONGHOLD_CORRIDOR_CHEST,
  STRONGHOLD_CROSSING_CHEST, STRONGHOLD_LIBRARY_CHEST,
  TRIAL_CHAMBER_CHAMBER_DISPENSER, TRIAL_CHAMBER_CORRIDOR_CHEST,
  TRIAL_CHAMBER_CORRIDOR_DISPENSER, TRIAL_CHAMBER_ENTRANCE_CHEST,
  TRIAL_CHAMBER_INTERSECTION_BARREL, TRIAL_CHAMBER_INTERSECTION_CHEST,
  TRIAL_CHAMBER_SUPPLY_CHEST, WOODLAND_MANSION_CHEST,
};
pub use village_loot_tables::{
  VILLAGE_ARMORER_CHEST, VILLAGE_BUTCHER_CHEST, VILLAGE_CARTOGRAPHER_CHEST,
  VILLAGE_DESERT_HOUSE_CHEST, VILLAGE_FISHER_CHEST, VILLAGE_FLETCHER_CHEST,
  VILLAGE_MASON_CHEST, VILLAGE_PLAINS_HOUSE_CHEST,
  VILLAGE_SAVANNA_HOUSE_CHEST, VILLAGE_SHEPHERD_CHEST,
  VILLAGE_SNOWY_HOUSE_CHEST, VILLAGE_TAIGA_HOUSE_CHEST,
  VILLAGE_TANNERY_CHEST, VILLAGE_TEMPLE_CHEST, VILLAGE_TOOLSMITH_CHEST,
  VILLAGE_WEAPONSMITH_CHEST,
};
pub use menu::Menu;
pub use menu_kind::MenuKind;
pub use offer_plan::OfferPlan;
pub use offer_state::OfferState;
pub use pair_state::PairState;
pub use pedestal::{Pedestal, RITUAL_TICKS};
pub use pedestal_figure::{
  check_figure, keystone_candidates, figure_cells, FIGURE_OFFSETS,
};
pub use pedestal_kind::PedestalKind;
pub use player_inventory::PlayerInventory;
pub use recipe_book_page::RecipeBookPage;
pub use recipe_book_state::RecipeBookState;
pub use recipe_filter::RecipeFilter;
pub use recipe_station::RecipeStation;
pub use sign_side::SignSide;
pub use sign_text::{SignText, SIGN_LINES, SIGN_LINE_UNITS};
pub use slot_ref::SlotRef;
pub use smith_state::SmithState;
pub use spawner_entity::{
  SpawnerEntity, ACTIVATION_RANGE, FIRST_DELAY, MAX_DELAY, MIN_DELAY,
  NEARBY_CAP, NEARBY_RANGE, SPAWN_COUNT, SPAWN_RANGE,
};
pub use stonecut_state::StonecutState;
pub use trade_done::TradeDone;
pub use trade_error::TradeError;
pub use trade_list::{
  career_level, level_name, TradeList, RISE_DELAY_TICKS,
};
pub use book_draw::BookDraw;
// The loom and the books of an End ship (R601).
pub use book_id::BookId;
pub use book_text::BookText;
pub use lectern::Lectern;
pub use loom_step::LoomStep;
pub use weave_state::{WeaveState, WEAVE_COLUMNS, WEAVE_ROWS};
pub use wing_loom::{WingLoom, FRUIT_PER_PAIR, LOOM_TICKS};
pub use restock_clock::RestockClock;
pub use restock_step::RestockStep;
pub use shown_price::shown_price;
pub use stew_draw::StewDraw;
pub use trade_draw::{draw_offers, MASTER_LIBRARIAN_PICKS, PICKS};
pub use trade_terms::TradeTerms;
pub use trade_visit::{TradeVisit, BUSINESS_PER_TRADE};

// The chest of an End ship (R567).
pub use end_city_loot_tables::{END_SHIP_CHEST, SHIP_CHART_CHEST};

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
