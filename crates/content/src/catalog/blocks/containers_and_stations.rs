//! Spec 4.4.12, 4.4.13 (L1739-L1747): expected rows 19.
//!
//! Kinds: Chest (`Chest`, `PropertySpec::CHEST`), CraftingTable, Furnace,
//! BlastFurnace, Smoker (`PropertySpec::FURNACE`, lit light 13 (L1727)),
//! Stonecutter (a cube with no facing; the spec gives neither), the
//! Composter (`PropertySpec::COMPOSTER`, level 0 to 8, R231), the
//! Trial Spawner and Vault (cubes of hardness 50 with no drop, R229), and
//! the Bee Nest and Beehive (`PropertySpec::HONEY_NEST`, honey level 0 to
//! 5, axe, R232). R233 adds the Note Block and Jukebox (axe cubes), the
//! Smithing, Fletching, and Loom (`PropertySpec::HORIZONTAL_FACING`), the
//! Cartography Table (a cube with no facing), and the Grindstone (a
//! pickaxe cube). Chests and the furnace family set `HAS_BLOCK_ENTITY`.
//! R234 adds the Dispenser and the Dropper (six-way facing, pickaxe cubes
//! of hardness 3.5, `HAS_BLOCK_ENTITY`, and no recipe). R237 adds the
//! Shulker Box and its 16 dyed forms (`SHULKER_BOX`: hardness and resistance
//! 2 / 2, items held, six facings). R240 adds the Respawn Anchor
//! (`PropertySpec::RESPAWN_ANCHOR`, diamond tier, charges 0 to 4, light by
//! charge). R242 adds the Trapped Chest (the Chest's values and shape) and
//! the four Copper Chests (`COPPER_CHEST`, pickaxe on the stone tier).
//! R244 adds the Crafter (six-way facing, a stone tier pickaxe cube of
//! hardness 1.5 and resistance 3.5, no recipe) and the Enchanting Table (a
//! pickaxe block of 5 / 1200, 12 high, light 7; its recipe is in
//! building_recipes.rs).
//! R245 adds the Cauldron (a pickaxe block of 2 / 2 with an APPROX box of
//! walls and a floor, no block entity) and the Brewing Stand (a pickaxe
//! block of 0.5 with light 1, an APPROX base and rod, a block entity). The
//! Cauldron's recipe is in building_recipes.rs; the Brewing Stand has none.
//! R246 adds the Hopper (a pickaxe block of 3 / 4.8 with an APPROX funnel
//! and the `HopperFacing` key, no recipe) and the Lectern (an axe block of
//! 2.5 with an APPROX base, post, and rest, horizontal facing, and the
//! 30 / 20 flammability; its recipe is in building_recipes.rs).
//! R253 adds the Campfire and the Soul Campfire (an axe block with a lit
//! flag, light 15 and 10 while lit, and an APPROX low box, no block entity)
//! and the Decorated Pot (a 0 / 0 block that drops itself, with an APPROX
//! box and no block entity). Their recipes are in building_recipes.rs.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CopperStage, DyeColor, Flammability,
  HarvestTier, ItemKind, PropertySpec, RenderLayer, SilkRule, StateFlags,
  ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared rule (L1716)(L1727)(L1742): a furnace-type block needs a
/// pickaxe for its drop (L1716 marks "(pickaxe)" against the "(any
/// tool)" entries), is lit with light 13, and holds a block entity.
const FURNACE_TYPE: BlockRow = BlockRow {
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  light: 13,
  properties: PropertySpec::FURNACE,
  flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
  ..BlockRow::SOLID
};

/// Shared rule of the Shulker Box and its 16 dyed forms (R237).
///
/// The spec gives hardness and resistance 2 / 2 (L1712, L1741), and says the
/// box copies its stored items when broken (L1712, 4.4.12), so they ride on
/// its item (R247). Pickaxe is the
/// effective tool (L2432), and the spec names no drop gate, so
/// `requires_tool` is false (APPROX). Its facing is the way its lid opens,
/// one of six, default up (R681, `PropertySpec::SHULKER_BOX`).
/// Stacks to 1 (L2367). It holds items, so it has a block entity (L1741).
/// APPROX: the SOLID flags, as the spec names no spawn or redstone rule.
/// APPROX: opacity 0 and the Cutout layer, so a lifted lid does not leave
/// the faces of its neighbours hidden; the spec gives neither. APPROX: light
/// 0 and no flammability, as the spec gives neither. APPROX: the open
/// state defaults to false, as the spec gives no default open state.
///
/// Gaps (R237): custom names (L1742) and dyeing a dyed box (L2862).
const SHULKER_BOX: BlockRow = BlockRow {
  hardness: 2.0,
  resistance: 2.0,
  mineable: Some(ToolKind::Pickaxe),
  model: BlockModel::ShulkerBox,
  properties: PropertySpec::SHULKER_BOX,
  opacity: 0,
  render_layer: RenderLayer::Cutout,
  flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
  item_stack: Some(1),
  ..BlockRow::SOLID
};

/// Shared rule of the Copper Chest in each of its four stages (R242).
///
/// The spec gives hardness 3 and resistance 6 with the pickaxe (L1718,
/// L1741), on the stone tier (L1457). It "shares chest behavior" (L1718),
/// so its model, properties, container, and pairing are the Chest's
/// (APPROX). APPROX: opacity 0, as the Chest; no flammability and light 0
/// (the spec names neither); the default stack size (it names none for
/// chests). APPROX: it pairs only with a Copper Chest of its own stage.
/// APPROX: the SOLID and HAS_BLOCK_ENTITY flags, as the spec states none.
///
/// Gaps (R242): the recipe (the spec gives none); the custom name (L1742);
/// the open, close, and locked sounds (L6276). The waxed forms are the
/// `Waxed` flag of `COPPER_CHEST` (R421), not separate kinds.
/// Weathering is built in random_ticks.rs (R242).
const COPPER_CHEST: BlockRow = BlockRow {
  hardness: 3.0,
  resistance: 6.0,
  mineable: Some(ToolKind::Pickaxe),
  requires_tool: true,
  harvest_tier: HarvestTier::Stone,
  model: BlockModel::Chest,
  properties: PropertySpec::COPPER_CHEST,
  opacity: 0,
  flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
  ..BlockRow::SOLID
};

/// The containers and crafting stations of Spec 4.4.12 and 4.4.13.
pub(crate) const CONTAINERS_AND_STATIONS: &[BlockRow] = &[
  // [L1741] Chest 2.5 / 2.5, axe speeds; keeps its name (L1742).
  // APPROX: opacity 0 (a non-full model, as the README gives slabs).
  BlockRow {
    kind: BlockKind::Chest,
    name: "chest",
    display_name: "Chest",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Chest,
    properties: PropertySpec::CHEST,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1741] Trapped Chest 2.5 / 2.5, axe speeds (L1741, L2433), "same" as
  // the Chest. Its shape and 27 slots are the Chest's (L1563, L1741).
  // APPROX: requires_tool false, as the Chest; opacity 0 and the SOLID and
  // HAS_BLOCK_ENTITY flags, as the Chest; no flammability and light 0 (the
  // spec names neither); the default stack size (it names none for chests);
  // it drops itself with its contents (APPROX, L1741 "same"). APPROX: it
  // pairs only with another Trapped Chest (R242).
  // Gaps (R242): the power while open, up to 15 by viewers (L1741, L2154,
  // L2343), is not built; the spec gives no recipe (L2833 names the Chest
  // only); the custom name (L1742); the chest sounds (L6276). Its fuel is
  // 300 ticks (L2915), set in catalog/recipes/fuels.rs (R242).
  BlockRow {
    kind: BlockKind::TrappedChest,
    name: "trapped_chest",
    display_name: "Trapped Chest",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Chest,
    properties: PropertySpec::CHEST,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1741][L1767] Barrel 2.5 / 2.5, axe speeds (L1779). Its facing has six
  // directions and it opens while its screen is open (R223). A full opaque
  // cube. APPROX: the open state changes only the texture of its facing
  // side, not the shape of the lid.
  BlockRow {
    kind: BlockKind::Barrel,
    name: "barrel",
    display_name: "Barrel",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::BARREL,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1712][L1741][L2432] Shulker Box 2 / 2, undyed. Its six facings and
  // the open state are `SHULKER_BOX` (R237). APPROX: it drops itself, as
  // the spec names no other drop. APPROX: the open state defaults to
  // false, as the spec gives no default open state.
  BlockRow {
    kind: BlockKind::ShulkerBox,
    name: "shulker_box",
    display_name: "Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] White Shulker Box, dyed white (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::White),
    name: "white_shulker_box",
    display_name: "White Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Orange Shulker Box, dyed orange (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Orange),
    name: "orange_shulker_box",
    display_name: "Orange Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Magenta Shulker Box, dyed magenta (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Magenta),
    name: "magenta_shulker_box",
    display_name: "Magenta Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Light Blue Shulker Box, dyed light blue (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::LightBlue),
    name: "light_blue_shulker_box",
    display_name: "Light Blue Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Yellow Shulker Box, dyed yellow (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Yellow),
    name: "yellow_shulker_box",
    display_name: "Yellow Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Lime Shulker Box, dyed lime (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Lime),
    name: "lime_shulker_box",
    display_name: "Lime Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Pink Shulker Box, dyed pink (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Pink),
    name: "pink_shulker_box",
    display_name: "Pink Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Gray Shulker Box, dyed gray (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Gray),
    name: "gray_shulker_box",
    display_name: "Gray Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Light Gray Shulker Box, dyed light gray (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::LightGray),
    name: "light_gray_shulker_box",
    display_name: "Light Gray Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Cyan Shulker Box, dyed cyan (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Cyan),
    name: "cyan_shulker_box",
    display_name: "Cyan Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Purple Shulker Box, dyed purple (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Purple),
    name: "purple_shulker_box",
    display_name: "Purple Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Blue Shulker Box, dyed blue (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Blue),
    name: "blue_shulker_box",
    display_name: "Blue Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Brown Shulker Box, dyed brown (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Brown),
    name: "brown_shulker_box",
    display_name: "Brown Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Green Shulker Box, dyed green (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Green),
    name: "green_shulker_box",
    display_name: "Green Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Red Shulker Box, dyed red (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Red),
    name: "red_shulker_box",
    display_name: "Red Shulker Box",
    ..SHULKER_BOX
  },
  // [L1712][L2862] Black Shulker Box, dyed black (L2862).
  // APPROX: every value is the SHULKER_BOX rule's (R237), and the open
  // state defaults to false (the spec gives no default open state).
  BlockRow {
    kind: BlockKind::DyedShulkerBox(DyeColor::Black),
    name: "black_shulker_box",
    display_name: "Black Shulker Box",
    ..SHULKER_BOX
  },
  // [L1741][L1718][L1457] Copper Chest, unaffected stage: 3 / 6 with the
  // pickaxe on the stone tier. Its values are `COPPER_CHEST` (R242). Its
  // SOLID and HAS_BLOCK_ENTITY flags are APPROX (the spec states none).
  BlockRow {
    kind: BlockKind::CopperChest(CopperStage::Unaffected),
    name: "copper_chest",
    display_name: "Copper Chest",
    ..COPPER_CHEST
  },
  // [L1718] Exposed Copper Chest, the second stage (L1718). APPROX name
  // (stage word added). Values as `COPPER_CHEST` (R242). Its SOLID and
  // HAS_BLOCK_ENTITY flags are APPROX (the spec states none).
  BlockRow {
    kind: BlockKind::CopperChest(CopperStage::Exposed),
    name: "exposed_copper_chest",
    display_name: "Exposed Copper Chest",
    ..COPPER_CHEST
  },
  // [L1718] Weathered Copper Chest, the third stage (L1718). APPROX
  // name (stage word added). Values as `COPPER_CHEST` (R242). Its SOLID and
  // HAS_BLOCK_ENTITY flags are APPROX (the spec states none).
  BlockRow {
    kind: BlockKind::CopperChest(CopperStage::Weathered),
    name: "weathered_copper_chest",
    display_name: "Weathered Copper Chest",
    ..COPPER_CHEST
  },
  // [L1718][L1207] Oxidized Copper Chest, the last stage. The name is the
  // spec's own (L1207). Values as `COPPER_CHEST` (R242). Its SOLID and
  // HAS_BLOCK_ENTITY flags are APPROX (the spec states none).
  BlockRow {
    kind: BlockKind::CopperChest(CopperStage::Oxidized),
    name: "oxidized_copper_chest",
    display_name: "Oxidized Copper Chest",
    ..COPPER_CHEST
  },
  // [L1747] Crafting Table 2.5 / 2.5, axe speeds.
  BlockRow {
    kind: BlockKind::CraftingTable,
    name: "crafting_table",
    display_name: "Crafting Table",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1747][L1716] Furnace 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::Furnace,
    name: "furnace",
    display_name: "Furnace",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747][L1716] Blast Furnace 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::BlastFurnace,
    name: "blast_furnace",
    display_name: "Blast Furnace",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747][L1716] Smoker 3.5; lit light 13 (L1727).
  // APPROX: resistance 3.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::Smoker,
    name: "smoker",
    display_name: "Smoker",
    hardness: 3.5,
    resistance: 3.5,
    ..FURNACE_TYPE
  },
  // [L1747] Stonecutter 3.5 (pickaxe); keeps its name.
  // APPROX: resistance 3.5 (only the hardness is stated).
  // APPROX: a full cube with no facing (the spec gives no model or
  // facing; L6054 only says its saw shows in a tinted face).
  BlockRow {
    kind: BlockKind::Stonecutter,
    name: "stonecutter",
    display_name: "Stonecutter",
    hardness: 3.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1741][L1747] Composter 0.6, axe (L2433). Its level 0 to 8 is the
  // fill (L1520, L1741). Flammable 5 / 20 (L1485, L2038). APPROX:
  // resistance 0.6 (only the hardness is stated). APPROX: a drop of itself,
  // as the spec gives none. APPROX: opacity 0, as the chest, since its four
  // walls are not an opaque cube (README). Its walls are drawn by
  // `BlockModel::Composter`. A farmer fills and empties it (R575), and the
  // player cannot (a gap, R231).
  // APPROX: requires_tool is false, as the axe is effective and the spec
  // states no gate (R236). APPROX: the SOLID flag, as the spec names none
  // (R236).
  BlockRow {
    kind: BlockKind::Composter,
    name: "composter",
    display_name: "Composter",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Composter,
    properties: PropertySpec::COMPOSTER,
    opacity: 0,
    flammability: Some(Flammability::PLANKS),
    ..BlockRow::SOLID
  },
  // [L1741][L1751] Trial Spawner 50 / 50, no drop (L1741). APPROX: pickaxe,
  // as the spec names no tool. Light 4 is its waiting-for-players light
  // (L1735); its states are not built, so it stays waiting. Waves, rewards,
  // and the ominous form are not built (R229). A cube, drawn with its
  // inactive files (R229). APPROX: the Cube model and the SOLID flags, as
  // the spec gives neither (R236).
  BlockRow {
    kind: BlockKind::TrialSpawner,
    name: "trial_spawner",
    display_name: "Trial Spawner",
    hardness: 50.0,
    resistance: 50.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    light: 4,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    ..BlockRow::SOLID
  },
  // [L1741][L1751] Vault 50 / 50, no drop (L1741). APPROX: pickaxe, as the
  // Trial Spawner. APPROX: light 0, as the spec gives the vault's light only
  // by state (L1736) and no number. The vault has no facing (the spec gives
  // none), so it is a plain cube, drawn with its off files (R229). Its
  // states, key, and rewards are not built (R229). APPROX: the Cube model
  // and the SOLID flags, as the spec gives neither (R236).
  BlockRow {
    kind: BlockKind::Vault,
    name: "vault",
    display_name: "Vault",
    hardness: 50.0,
    resistance: 50.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    ..BlockRow::SOLID
  },
  // [L1741][L1779][L2433] Bee Nest 0.3, axe. APPROX: resistance 0.3 (only
  // the hardness is stated). Flammable 30 / 20 [L1489][L2041]. Its honey
  // level 0 to 5 [L1520][L1741] is kept; bees, honey extraction, and the
  // honey drop are not built (R232). APPROX: a drop of itself, as the
  // spec gives no plain-break drop. APPROX: a full opaque cube with a
  // facing north by default (the spec gives no opacity or facing). Its
  // front is `bee_nest_front`, and its honey front shows at honey level 5
  // (APPROX, R232). Light 0, as the spec gives none. APPROX: requires_tool
  // is false, as the axe is effective and the spec states no gate (R236).
  BlockRow {
    kind: BlockKind::BeeNest,
    name: "bee_nest",
    display_name: "Bee Nest",
    hardness: 0.3,
    resistance: 0.3,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::HONEY_NEST,
    flammability: Some(Flammability::BEE_NEST),
    ..BlockRow::SOLID
  },
  // [L1741][L1779][L2433] Beehive 0.6, axe. APPROX: resistance 0.6 (only
  // the hardness is stated). Flammable 5 / 20 [L1485][L2038]. Its honey
  // level 0 to 5 [L1520][L1741] is kept; bees, honey extraction, and the
  // honey drop are not built (R232). APPROX: a drop of itself, as the
  // spec gives no plain-break drop. APPROX: a full opaque cube with a
  // facing north by default (the spec gives no opacity or facing). Its
  // front is `beehive_front`, its ends are `beehive_end`, and its honey
  // front shows at honey level 5 (APPROX, R232). Light 0, as the spec
  // gives none. APPROX: requires_tool is false, as the axe is effective
  // and the spec states no gate (R236).
  BlockRow {
    kind: BlockKind::Beehive,
    name: "beehive",
    display_name: "Beehive",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::HONEY_NEST,
    flammability: Some(Flammability::PLANKS),
    ..BlockRow::SOLID
  },
  // [L1747][L2433] Note Block 0.8, axe. APPROX: resistance 0.8 (only the
  // hardness is stated). APPROX: a drop of itself, as the spec gives none.
  // Its pitch (0 to 24) and powered state are `PropertySpec::NOTE_BLOCK`
  // (L2163, R305); it plays its note once on a rising signal (R305). Its
  // instrument (L2163) and its sound are gaps (R305). Light 0 and no facing,
  // as the spec gives none (L2163 names neither).
  BlockRow {
    kind: BlockKind::NoteBlock,
    name: "note_block",
    display_name: "Note Block",
    hardness: 0.8,
    resistance: 0.8,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::NOTE_BLOCK,
    ..BlockRow::SOLID
  },
  // [L1741][L1779][L2433] Jukebox, axe. Hardness 2 and resistance 6
  // (L1741, "2 / 6 axe"; R572 closes the gap that R462 left).
  // APPROX: a drop of itself (the disc drop is not built). Light 0
  // and no facing, as the spec gives none. Its disc playing and its
  // comparator reading (L2153) are not built (R233).
  BlockRow {
    kind: BlockKind::Jukebox,
    name: "jukebox",
    display_name: "Jukebox",
    hardness: 2.0,
    resistance: 6.0,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1747][L2433] Smithing Table 2.5, axe. APPROX: resistance 2.5 (the
  // line gives one value for the four tables). APPROX: a facing with
  // default north, as the pack has `smithing_table_front` (R233). Its
  // upgrade screen is not built (R233).
  BlockRow {
    kind: BlockKind::SmithingTable,
    name: "smithing_table",
    display_name: "Smithing Table",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::HORIZONTAL_FACING,
    ..BlockRow::SOLID
  },
  // [L1747][L2433] Fletching Table 2.5, axe. APPROX: resistance 2.5 (as the
  // Smithing Table). APPROX: a facing with default north, as the pack has
  // `fletching_table_front` (R233). Its trading screen is not built.
  BlockRow {
    kind: BlockKind::FletchingTable,
    name: "fletching_table",
    display_name: "Fletching Table",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::HORIZONTAL_FACING,
    ..BlockRow::SOLID
  },
  // [L1747][L2433] Cartography Table 2.5, axe. APPROX: resistance 2.5 (as
  // the Smithing Table). No facing, as the spec names none and the pack has
  // no `cartography_table_front`; its map screen is not built (R233).
  BlockRow {
    kind: BlockKind::CartographyTable,
    name: "cartography_table",
    display_name: "Cartography Table",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    ..BlockRow::SOLID
  },
  // [L1747][L2433] Loom 2.5, axe. APPROX: resistance 2.5 (as the Smithing
  // Table). APPROX: a facing with default north, as the pack has
  // `loom_front` (R233). Its banner screen is not built (R233).
  BlockRow {
    kind: BlockKind::Loom,
    name: "loom",
    display_name: "Loom",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::HORIZONTAL_FACING,
    ..BlockRow::SOLID
  },
  // [L1747] Grindstone 2 / 6, pickaxe, as the Stonecutter's pickaxe form
  // (requires_tool is APPROX, as for the Stonecutter). No facing, as the
  // spec names none and the pack has no `grindstone_front`. GAP: the
  // attach face (floor, wall, or ceiling, L1529) is not built, so the
  // state holds no attach face (R236). GAP: the immovable flag (L1476,
  // L2265) has no StateFlags bit, so it is not recorded; the piston rules
  // read the kind instead (R233, R236, R309).
  // Its repair and disenchant screen is not built (R233).
  BlockRow {
    kind: BlockKind::Grindstone,
    name: "grindstone",
    display_name: "Grindstone",
    hardness: 2.0,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1459][L1747][L2421] Respawn Anchor, pickaxe of the diamond tier
  // (L1459, L2421). APPROX: the pickaxe, as the spec names the diamond tier
  // and no tool kind (L2432 does not list it). APPROX: hardness 50 and
  // resistance 1200, as the spec gives no value for it; they copy the
  // Obsidian class (L1586). Charges 0 to 4 (L1520) are
  // `PropertySpec::RESPAWN_ANCHOR`, default 0 (APPROX). Its light is 15
  // times charge divided by 4 (L1725), set by the registry. APPROX: a plain
  // opaque cube with no drop rule, so it drops itself. Its look is the
  // uncharged one (top_off and side0), as the charged looks are not drawn.
  // Charging with glowstone (L4156), the spawn point (L4150 to L4156) and
  // the explosion outside the Nether (L2083) are built in R539 (the player
  // crate, respawn_anchor.rs). NOT BUILT: the redstone reading (L2175).
  // The immovable flag (L1476, L2265) is read by kind (R309), as
  // `StateFlags` has no bit for it. R240.
  BlockRow {
    kind: BlockKind::RespawnAnchor,
    name: "respawn_anchor",
    display_name: "Respawn Anchor",
    hardness: 50.0,
    resistance: 1200.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    harvest_tier: HarvestTier::Diamond,
    properties: PropertySpec::RESPAWN_ANCHOR,
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1716][L1733][L1564][L2432] Enchanting Table 5 / 1200, pickaxe
  // (L1716, L2432), light 7 (L1733), 12 high (L1564). No tier: L2424 gives
  // no tier to a pickaxe block that is in no tier list. APPROX:
  // requires_tool is true, as L1716 gives the pickaxe mark and no explicit
  // drop gate.
  // APPROX: a box 16 by 12 by 16 (`BlockModel::EnchantingTable`), as L1564
  // gives only the height (R244). APPROX: opacity 0, as the Anvil (a
  // non-full model). APPROX: the SOLID flags and a block entity, since it
  // keeps a custom name (L1742), which is block data (L2265). APPROX: no
  // facing, as the spec gives none. APPROX: a drop of itself by the plain
  // rule (L1465). Its recipe is in building_recipes.rs (L2853). Its menu
  // opens with the bookshelf power (L1747, R334), and its offers are built
  // (L3069, L5525, R333). GAP (R244): the book model (L6110), the
  // enchanting clue font (L6181; the menu draws plain text, R334), the
  // enchant particles (L6199), and the custom name kept on drop (L1742).
  BlockRow {
    kind: BlockKind::EnchantingTable,
    name: "enchanting_table",
    display_name: "Enchanting Table",
    hardness: 5.0,
    resistance: 1200.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::EnchantingTable,
    opacity: 0,
    light: 7,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1716][L1741][L1742] Dispenser 3.5, pickaxe (L1716, L2432). APPROX:
  // resistance 3.5 (only the hardness is stated). Its six facings and its
  // triggered state (L2272, L2274) are `PropertySpec::TRIGGERED_SIX_WAY`,
  // default north and triggered off (APPROX, R234, R307). It holds block
  // data, so it has a block entity of 9 slots (L2265, R307). It keeps its
  // name and drops itself (L1742). Built (R307): its power trigger (L2273),
  // the 4 tick action (L2274), the random non-empty slot and the click on
  // an empty one (L2275), and the plain drop, which takes the dropper's
  // rule (L2277, the spec's "drops it like a dropper"). It sets a shulker
  // box down as a block (L2277, R681). GAPS (R307): the special behaviours
  // of the other items (L2277), so every other item takes the plain drop;
  // the sounds, including the click (L6276); the triggered picture, as the
  // pack has none. Its comparator reading (L2153) is built in R364. No
  // recipe: L2847 names it with none.
  BlockRow {
    kind: BlockKind::Dispenser,
    name: "dispenser",
    display_name: "Dispenser",
    hardness: 3.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    properties: PropertySpec::TRIGGERED_SIX_WAY,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1716][L1741][L1742] Dropper 3.5, pickaxe (L1716, L2432). APPROX:
  // resistance 3.5 (only the hardness is stated). Its six facings and its
  // triggered state (L2272, L2274) are `PropertySpec::TRIGGERED_SIX_WAY`,
  // default north and triggered off (APPROX, R234, R307). It holds block
  // data, so it has a block entity of 9 slots (L2265, R307). It keeps its
  // name and drops itself (L1742). Built (R307): its power trigger (L2273),
  // the 4 tick action (L2274), the random non-empty slot and the click on
  // an empty one (L2275), and the ejection of one item into the container
  // in front or out as an item entity (L2276). A hopper in front takes it
  // into its store (R308). GAPS (R307): a furnace in front (its input and
  // fuel choice is not built, so the item is thrown out), the sounds,
  // including the click (L6276). Its comparator reading (L2153) is built in
  // R364. No recipe: L2847 names it with none.
  BlockRow {
    kind: BlockKind::Dropper,
    name: "dropper",
    display_name: "Dropper",
    hardness: 3.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    properties: PropertySpec::TRIGGERED_SIX_WAY,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1741][L1457][L2423] Crafter 1.5 / 3.5 (L1741).
  // CSV (textures/minecraft_mining_data.csv): min_tier any, so the harvest
  // tier is None. APPROX: requires_tool is true, as
  // the tier rule of 4.1.2 applies to the blocks that need a tool, and the
  // spec names no explicit mark. The mineable tool is the pickaxe (CSV).
  // Its six facings are
  // `PropertySpec::TRIGGERED_SIX_WAY`, default north (APPROX, R234). Its
  // triggered state is APPROX (R307): L2274 names it for the Dispenser and
  // Dropper only, so the Crafter takes the same key, off by default.
  // APPROX: a plain full cube, with the
  // default opacity and the Cube model, as the spec gives no shape for it.
  // APPROX: light 0, as the spec lists no light for it (L1725 to L1737).
  // APPROX: the SOLID flags and a block entity, since it holds its 3 by 3
  // grid of items (L5523) and a block with block data cannot be pushed
  // (L2265). APPROX: a drop of itself by the plain rule (L1465), and no
  // flammability, as none is named. Its front is the pack's north file
  // (`crafter_north`, R244). No recipe: L2847 names the Crafter with none.
  // Its 3 by 3 grid is a block entity of 9 slots (L5523, R307). Built
  // (R307): the signal trigger and its 4 tick check (L2170, L2241), the
  // crafting from the grid (L2241), and the ejection of the result from
  // its front like a dropper (L2241). Its reading from the filled slots
  // (L2153, L2241) is built in R364. GAPS (R307): the 6 tick crafting
  // animation (L2241), the disabled slots and the screen's result slot and
  // indicator (L5523), the crafting and triggered pictures (the pack has
  // them, and
  // they are not drawn), the sounds (L6276), and the immovable flag
  // (L2265), as StateFlags has no bit for it.
  BlockRow {
    kind: BlockKind::Crafter,
    name: "crafter",
    display_name: "Crafter",
    hardness: 1.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    harvest_tier: HarvestTier::None,
    properties: PropertySpec::TRIGGERED_SIX_WAY,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1741][L1716][L2432][L2282] Hopper 3 / 4.8, pickaxe (L2432). Both
  // values are stated (L1716, L1741). APPROX: requires_tool is true, as the
  // pickaxe is named and L1716 gives no "any tool" mark for it. APPROX: no
  // harvest tier, as L1457 to L1461 name no tier for it. APPROX: opacity 0,
  // as a non-full model, and the funnel shape of `BlockModel::Hopper`
  // (R246), as the spec gives only "slim custom shapes" (L1564). Its facing
  // is `PropertySpec::HOPPER`, down or to a side (L2282), and down is the
  // default (APPROX, R246). APPROX: the SOLID flags, as the spec names
  // neither. APPROX: a block entity, since it holds five items (L5522), and
  // the flag is not named. APPROX: light 0, as no light is listed (L1725 to
  // L1737). APPROX: no waterlogged state, as L1512 lists no hopper. APPROX:
  // no flammability (L2050), a drop of itself (L1465), and the default stack
  // size, as the spec names none. No recipe is built: L2847 names a Hopper
  // recipe with no shape (R246). Built (R308): the item transfer (L2284)
  // and its 8 tick wait (L2283), in the game crate's `hopper.rs`; the
  // disabled state under power (L2282), read from the power at the cell
  // each tick, not stored; the five-slot menu, titled "Item Hopper"
  // (L5522), with its store in `BlockEntity::Hopper` (tag 5). APPROX
  // (R308): the first filled slot gives the item moved, and the pickup of
  // an item waits out its pickup delay (L3816). GAPS: the not-blocking tag
  // of Beehives and Bee Nests (L2284), which the catalog does not have,
  // so no block above stops the pickup; a furnace in front or above takes
  // and gives nothing (its slots are not built); its comparator reading
  // (L2153) is built in R364; the custom name kept on drop (L1742);
  // the push reaction of a block with block data (L2265); the Hopper
  // Minecart (L2285); the recipe; and the sound type (L6295, not named
  // for it).
  BlockRow {
    kind: BlockKind::Hopper,
    name: "hopper",
    display_name: "Hopper",
    hardness: 3.0,
    resistance: 4.8,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::Hopper,
    properties: PropertySpec::HOPPER,
    opacity: 0,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1716][L1741][L2432] Cauldron 2 / 2, pickaxe (L1716, L2432). APPROX:
  // requires_tool is true, as the pickaxe is named and L1716 gives no "any
  // tool" mark for it. APPROX: the walls and floor of
  // `BlockModel::Cauldron` (R245), as the spec gives only "slim custom
  // shapes" (L1564). APPROX: opacity 0, as the Composter, a non-full model.
  // APPROX: light 0, as the spec lists none (L1725 to L1737). APPROX: the
  // SOLID flags (spawnable and redstone conduction), as the spec names
  // neither. APPROX: no block entity, as L1742 lists no cauldron among the
  // blocks that keep a name, and it holds no items. APPROX: a drop of itself
  // by the plain rule (L1465), as L1741 gives the empty Cauldron as the drop
  // of the filled forms. Its recipe is in building_recipes.rs (L2853).
  // GAP (R245): the level 1 to 3 (L1520), the water, lava, and powder snow
  // forms, filling and buckets (L1741, L1767, L1916), and the cauldron tag
  // counts (L1788).
  BlockRow {
    kind: BlockKind::Cauldron,
    name: "cauldron",
    display_name: "Cauldron",
    hardness: 2.0,
    resistance: 2.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::Cauldron,
    opacity: 0,
    ..BlockRow::SOLID
  },
  // [L1741][L1735][L1564][L2432] Brewing Stand 0.5, pickaxe (L1741, L2432).
  // APPROX: resistance 0.5 (only the hardness is stated). APPROX:
  // requires_tool is true, as the pickaxe is named and L1716 gives no "any
  // tool" mark for it. Light 1 (L1735). Its base 14 wide and 2 high, and
  // its rod 2 wide and 14 high (`BlockModel::BrewingStand`, L1564); the
  // centring is APPROX (R245). APPROX: opacity 0, as a non-full model.
  // APPROX: the SOLID flags, as the spec names neither. It keeps its custom
  // name (L1742) and holds items (L5524), so it has a block entity; that is
  // APPROX, as the spec does not name the flag. APPROX: no facing, as the
  // spec gives none. APPROX: a drop of itself by the plain rule (L1465).
  // No recipe: L2853 needs a blaze rod, an item since R257, and the recipe
  // is still a gap (R245, R257).
  // GAP (R245): the three bottle states (L1518) and the bubble animation
  // (L5524). The brewing (7.6), the fuel, the menu, and the stand's
  // drops are built in R402. The custom name kept on drop (L1742) is a
  // gap.
  BlockRow {
    kind: BlockKind::BrewingStand,
    name: "brewing_stand",
    display_name: "Brewing Stand",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::BrewingStand,
    opacity: 0,
    light: 1,
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1741][L2433][L1489][L2041] Lectern 2.5, axe (L2433). The hardness is
  // stated (L1741), and the flammability 30 / 20 (L1489, L2041). APPROX:
  // resistance 2.5 (only the hardness is stated). APPROX: requires_tool is
  // false, as the axe is named with no gate, as for the Chiseled Bookshelf
  // (R239). APPROX: no harvest tier, as L1457 to L1461 name no tier for it.
  // Its facing is `PropertySpec::HORIZONTAL_FACING`, default north (APPROX,
  // R246: the spec names no lectern facing). Its shape is the same for every
  // facing (`BlockModel::Lectern`, APPROX, R246), so the facing shows only
  // on the front picture. APPROX: opacity 0, as a non-full model, and the
  // SOLID flags, as the spec names neither. APPROX: light 0, as no light is
  // listed (L1725 to L1737). APPROX: no block entity, as the book it holds
  // is not built. APPROX: a drop of itself by the plain rule (L1465). Its
  // recipe is in building_recipes.rs (L2833), with a yield of 1 (APPROX).
  // GAP (R246): the book and its page states (L5533, L2172), the redstone
  // pulse on turning (L2172), the book viewer (L5533), and the push
  // reaction of a block with block data (L2265).
  BlockRow {
    kind: BlockKind::Lectern,
    name: "lectern",
    display_name: "Lectern",
    hardness: 2.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Axe),
    flammability: Some(Flammability::LECTERN),
    model: BlockModel::Lectern,
    properties: PropertySpec::HORIZONTAL_FACING,
    opacity: 0,
    ..BlockRow::SOLID
  },
  // [L1741][L1779][L2433][L1725] Campfire 2 / 2 (L1741), the axe (L1779,
  // L2433). Light 15 while lit (L1725), by the Lit key. Drops 2 Charcoal,
  // itself with Silk Touch (L1741). APPROX: the lit default
  // (`PropertySpec::CAMPFIRE`, R253), as
  // the spec gives none. APPROX: requires_tool false, as L1741 gives no tool
  // gate and the axe is the effective tool. APPROX: opacity 0 and the SOLID
  // flags, as the spec names neither; the low box of `BlockModel::Campfire`
  // (R253, L1564 gives no campfire shape). APPROX: no flammability (L2050
  // does not list it), no block entity (cooking is not built), and no
  // waterlogged state (L1512 does not list it). The default stack size of
  // 64 (L2364).
  // Gaps (R253): lighting and extinguishing (the shovel, L2442, and flint
  // and steel, L2277), cooking (L2895, L2942), fuel, the signal fire flag
  // (L1518), the contact damage of 1 per contact (L2060, L2325; no block
  // contact damage path is built), and the animated fire picture (L6130).
  BlockRow {
    kind: BlockKind::Campfire,
    name: "campfire",
    display_name: "Campfire",
    hardness: 2.0,
    resistance: 2.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Campfire,
    properties: PropertySpec::CAMPFIRE,
    opacity: 0,
    light: 15,
    loot: BlockLoot::Item {
      item: ItemKind::Charcoal,
      min: 2,
      max: 2,
    },
    ..BlockRow::SOLID
  },
  // [L1730][L1779][L2433][L2060][L2325] Soul Campfire: light 10 while lit
  // (L1730), the axe (L1779, L2433), and contact damage 2 (L2060, L2325),
  // which is a gap (no block contact damage path is built). APPROX: hardness
  // and resistance 2 / 2 as the Campfire, since L1741 names only the
  // Campfire; the drop of 2 Charcoal, as the Campfire (APPROX); and the
  // lit default, the model, and the flags as the Campfire (APPROX, R253).
  // Its lit log picture is the only soul log file, so its unlit form shows
  // it too (APPROX, texture_pack.rs). Gaps: as the Campfire.
  BlockRow {
    kind: BlockKind::SoulCampfire,
    name: "soul_campfire",
    display_name: "Soul Campfire",
    hardness: 2.0,
    resistance: 2.0,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Campfire,
    properties: PropertySpec::CAMPFIRE,
    opacity: 0,
    light: 10,
    loot: BlockLoot::Item {
      item: ItemKind::Charcoal,
      min: 2,
      max: 2,
    },
    ..BlockRow::SOLID
  },
  // [L1741][L2758] Decorated Pot 0 / 0 (L1741): instant to break, and it
  // drops itself (L1741), but a tool cracks it, so that it falls to its 4
  // bricks (L2758, L2853; R675). Silk Touch prevents that (L4852).
  // APPROX: requires_tool false, as the spec names no tool
  // gate, and no mineable tag, as no list in L1779 to L1782 names it.
  // APPROX: opacity 0 as a non-full model, and the SOLID flags, as the spec
  // names neither. APPROX: no block entity, since its contents are not
  // built, and no flammability (L2050 does not list it) and light 0 (L1725
  // to L1737 name none). APPROX: the box of `BlockModel::DecoratedPot`
  // (R253); the spec gives no pot shape, and no facing (none is named).
  // Gaps (R253):
  // the four decorated faces of bricks and sherds (6.10.2, L2870) and the
  // sherds among its parts, the trident and the mace that crack it too
  // (6.10.2; the game has neither), the shatter and insert sounds (L6276),
  // and the pot's contents (6.10.2).
  BlockRow {
    kind: BlockKind::DecoratedPot,
    name: "decorated_pot",
    display_name: "Decorated Pot",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::DecoratedPot,
    opacity: 0,
    loot: BlockLoot::ToolOr {
      tools: &ToolKind::ALL,
      item: ItemKind::Brick,
      count: 4,
      otherwise: ItemKind::Block(BlockKind::DecoratedPot),
      otherwise_count: 1,
    },
    ..BlockRow::SOLID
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

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{Content, PropertyKey};

  /// The row of `kind` in this table.
  fn row(kind: BlockKind) -> &'static BlockRow {
    CONTAINERS_AND_STATIONS
      .iter()
      .find(|r| r.kind == kind)
      .expect("the table has a row for the kind")
  }

  #[test]
  fn r240_respawn_anchor_is_a_diamond_tier_pickaxe_block_of_50_and_1200() {
    let r = row(BlockKind::RespawnAnchor);
    assert_eq!((r.hardness, r.resistance), (50.0, 1200.0));
    assert_eq!(r.harvest_tier, HarvestTier::Diamond, "L1459, L2421");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe));
    assert!(r.requires_tool);
    assert_eq!(r.properties.len(), 1);
    assert_eq!(r.loot, BlockLoot::Itself);
  }

  #[test]
  fn r240_respawn_anchor_gives_light_15_times_charge_over_4() {
    let content = Content::get();
    let base = content.blocks.default_state(BlockKind::RespawnAnchor);
    let mut got = Vec::new();
    for charge in 0..=4 {
      let s = content
        .blocks
        .with_value(base, PropertyKey::Charges, charge);
      got.push(content.blocks.info(s).emission);
    }
    assert_eq!(got, vec![0, 3, 7, 11, 15], "L1725");
    assert_eq!(content.blocks.value(base, PropertyKey::Charges), Some(0));
  }

  #[test]
  fn r229_trial_spawner_and_vault_are_pickaxe_cubes_with_no_drop() {
    for kind in [BlockKind::TrialSpawner, BlockKind::Vault] {
      let r = row(kind);
      assert_eq!((r.hardness, r.resistance), (50.0, 50.0), "{kind:?}");
      assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "{kind:?}");
      assert_eq!(r.loot, BlockLoot::Nothing, "{kind:?}");
      assert_eq!(r.model, BlockModel::Cube, "{kind:?}");
    }
  }

  #[test]
  fn r231_composter_is_an_axe_block_that_burns_5_over_20() {
    let r = row(BlockKind::Composter);
    assert_eq!((r.hardness, r.resistance), (0.6, 0.6));
    assert_eq!(r.mineable, Some(ToolKind::Axe));
    assert_eq!(r.model, BlockModel::Composter);
    assert_eq!(r.flammability, Some(Flammability::PLANKS));
  }

  #[test]
  fn r231_composter_level_runs_from_0_to_8_and_starts_at_0() {
    use crate::PropertyKey;
    let content = Content::get();
    let empty = content.blocks.default_state(BlockKind::Composter);
    assert_eq!(content.blocks.value(empty, PropertyKey::Level), Some(0));
    let full = content.blocks.with_value(empty, PropertyKey::Level, 8);
    assert_eq!(content.blocks.value(full, PropertyKey::Level), Some(8));
    assert_eq!(PropertySpec::COMPOSTER[0].count(), 9);
  }

  #[test]
  fn r229_trial_spawner_waits_with_light_4_and_vault_has_light_0() {
    let content = Content::get();
    let spawner = content.blocks.default_state(BlockKind::TrialSpawner);
    assert_eq!(content.blocks.info(spawner).emission, 4);
    let vault = content.blocks.default_state(BlockKind::Vault);
    assert_eq!(content.blocks.info(vault).emission, 0);
  }

  #[test]
  fn r232_bee_nest_and_beehive_are_axe_cubes_that_burn() {
    let nest = row(BlockKind::BeeNest);
    assert_eq!((nest.hardness, nest.resistance), (0.3, 0.3));
    assert_eq!(nest.mineable, Some(ToolKind::Axe));
    assert_eq!(nest.flammability, Some(Flammability::BEE_NEST));
    let hive = row(BlockKind::Beehive);
    assert_eq!((hive.hardness, hive.resistance), (0.6, 0.6));
    assert_eq!(hive.mineable, Some(ToolKind::Axe));
    assert_eq!(hive.flammability, Some(Flammability::PLANKS));
    for kind in [BlockKind::BeeNest, BlockKind::Beehive] {
      assert_eq!(row(kind).model, BlockModel::Cube, "{kind:?}");
    }
  }

  #[test]
  fn r232_honey_level_runs_from_0_to_5_and_starts_at_0() {
    use crate::PropertyKey;
    let content = Content::get();
    for kind in [BlockKind::BeeNest, BlockKind::Beehive] {
      let empty = content.blocks.default_state(kind);
      let level = PropertyKey::HoneyLevel;
      assert_eq!(content.blocks.value(empty, level), Some(0), "{kind:?}");
      let full = content.blocks.with_value(empty, level, 5);
      assert_eq!(content.blocks.value(full, level), Some(5), "{kind:?}");
      let north = PropertyKey::HorizontalFacing;
      assert_eq!(content.blocks.value(empty, north), Some(0), "{kind:?}");
    }
  }

  #[test]
  fn r233_note_block_and_axe_stations_are_axe_cubes() {
    for kind in [
      BlockKind::NoteBlock,
      BlockKind::Jukebox,
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::CartographyTable,
      BlockKind::Loom,
    ] {
      let r = row(kind);
      assert_eq!(r.mineable, Some(ToolKind::Axe), "{kind:?}");
      assert_eq!(r.model, BlockModel::Cube, "{kind:?}");
    }
    let note = row(BlockKind::NoteBlock);
    assert_eq!((note.hardness, note.resistance), (0.8, 0.8));
    let table = row(BlockKind::SmithingTable);
    assert_eq!((table.hardness, table.resistance), (2.5, 2.5));
  }

  #[test]
  fn r305_note_block_holds_pitch_and_powered() {
    let r = row(BlockKind::NoteBlock);
    assert_eq!(r.properties, PropertySpec::NOTE_BLOCK);
    assert_eq!(r.model, BlockModel::Cube);
    assert_eq!(r.light, 0, "no light is named (L2163)");
  }

  #[test]
  fn r233_grindstone_is_a_pickaxe_cube_of_hardness_2_and_resistance_6() {
    let r = row(BlockKind::Grindstone);
    assert_eq!((r.hardness, r.resistance), (2.0, 6.0));
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe));
    assert!(r.requires_tool, "the Grindstone needs its pickaxe");
    assert_eq!(r.model, BlockModel::Cube);
  }

  #[test]
  fn r234_dispenser_and_dropper_are_pickaxe_cubes_of_hardness_3_5() {
    for kind in [BlockKind::Dispenser, BlockKind::Dropper] {
      let r = row(kind);
      assert_eq!((r.hardness, r.resistance), (3.5, 3.5), "{kind:?}");
      assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "{kind:?}");
      assert!(r.requires_tool, "{kind:?} needs its pickaxe");
      assert_eq!(r.loot, BlockLoot::Itself, "{kind:?}");
      assert_eq!(r.model, BlockModel::Cube, "{kind:?}");
    }
  }

  #[test]
  fn r234_dispenser_and_dropper_face_six_ways_and_start_north() {
    use crate::PropertyKey;
    let content = Content::get();
    let facing = PropertyKey::Facing;
    for kind in [BlockKind::Dispenser, BlockKind::Dropper] {
      let state = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(state, facing), Some(2), "{kind:?}");
      for raw in 0u8..6 {
        let turned = content.blocks.with_value(state, facing, raw);
        assert_eq!(content.blocks.value(turned, facing), Some(raw));
      }
      let flags = content.blocks.info(state).flags;
      assert!(flags.contains(StateFlags::HAS_BLOCK_ENTITY), "{kind:?}");
    }
  }

  #[test]
  fn r233_faced_stations_default_north_and_the_rest_have_no_facing() {
    use crate::PropertyKey;
    let content = Content::get();
    let facing = PropertyKey::HorizontalFacing;
    for kind in [
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::Loom,
    ] {
      let state = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(state, facing), Some(0), "{kind:?}");
    }
    for kind in [
      BlockKind::CartographyTable,
      BlockKind::Grindstone,
      BlockKind::NoteBlock,
      BlockKind::Jukebox,
    ] {
      let state = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(state, facing), None, "{kind:?}");
    }
  }

  #[test]
  fn r237_a_shulker_box_is_2_by_2_faces_up_and_stacks_to_1() {
    use crate::PropertyKey;
    let content = Content::get();
    let plain = row(BlockKind::ShulkerBox);
    assert_eq!((plain.hardness, plain.resistance), (2.0, 2.0));
    assert_eq!(plain.mineable, Some(ToolKind::Pickaxe));
    assert_eq!(plain.item_stack, Some(1));
    assert_eq!(plain.loot, BlockLoot::Itself);
    let state = content.blocks.default_state(BlockKind::ShulkerBox);
    assert_eq!(content.blocks.value(state, PropertyKey::Facing), Some(1));
    assert_eq!(content.blocks.value(state, PropertyKey::Open), Some(0));
    for color in DyeColor::ALL {
      let dyed = row(BlockKind::DyedShulkerBox(color));
      assert_eq!((dyed.hardness, dyed.resistance), (2.0, 2.0), "{color:?}");
      assert_eq!(dyed.item_stack, Some(1), "{color:?}");
      assert_eq!(dyed.model, BlockModel::ShulkerBox, "{color:?}");
    }
  }

  #[test]
  fn r237_a_shulker_box_takes_all_six_facings_and_holds_a_block_entity() {
    use crate::PropertyKey;
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::ShulkerBox);
    for raw in 0u8..6 {
      let turned =
        content.blocks.with_value(state, PropertyKey::Facing, raw);
      let read = content.blocks.value(turned, PropertyKey::Facing);
      assert_eq!(read, Some(raw));
    }
    let flags = content.blocks.info(state).flags;
    assert!(flags.contains(StateFlags::HAS_BLOCK_ENTITY));
    assert_eq!(content.blocks.info(state).emission, 0, "no light");
  }

  #[test]
  fn r307_dispenser_dropper_and_crafter_start_untriggered_and_hold_it() {
    use crate::PropertyKey;
    let content = Content::get();
    for kind in [
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Crafter,
    ] {
      let state = content.blocks.default_state(kind);
      let key = PropertyKey::Triggered;
      assert_eq!(content.blocks.value(state, key), Some(0), "{kind:?}");
      let on = content.blocks.with_value(state, key, 1);
      assert_eq!(content.blocks.value(on, key), Some(1), "{kind:?}");
      assert_eq!(content.blocks.kind_of(on), kind, "{kind:?}");
      let facing = content.blocks.value(on, PropertyKey::Facing);
      assert_eq!(facing, Some(2), "{kind:?} keeps its north facing");
    }
  }

  #[test]
  fn r244_the_crafter_is_a_stone_tier_pickaxe_cube_of_1_5_and_3_5() {
    let r = row(BlockKind::Crafter);
    assert_eq!((r.hardness, r.resistance), (1.5, 3.5), "L1741");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe));
    assert!(r.requires_tool, "L1457, L2423");
    assert_eq!(r.harvest_tier, HarvestTier::None, "CSV: min_tier any");
    assert_eq!(r.model, BlockModel::Cube);
    assert_eq!(r.loot, BlockLoot::Itself);
  }

  #[test]
  fn r244_the_crafter_faces_six_ways_starts_north_and_gives_no_light() {
    use crate::PropertyKey;
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Crafter);
    let facing = PropertyKey::Facing;
    assert_eq!(content.blocks.value(state, facing), Some(2));
    for raw in 0u8..6 {
      let turned = content.blocks.with_value(state, facing, raw);
      assert_eq!(content.blocks.value(turned, facing), Some(raw));
    }
    let info = content.blocks.info(state);
    assert_eq!(info.emission, 0, "APPROX: no light is listed");
    assert!(info.flags.contains(StateFlags::HAS_BLOCK_ENTITY));
  }

  #[test]
  fn r244_the_enchanting_table_is_a_pickaxe_block_of_5_and_1200() {
    use crate::PropertyKey;
    let r = row(BlockKind::EnchantingTable);
    assert_eq!((r.hardness, r.resistance), (5.0, 1200.0), "L1716");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "L2432");
    assert!(r.requires_tool, "APPROX, L1716");
    assert_eq!(r.harvest_tier, HarvestTier::None, "L2424");
    assert_eq!(r.model, BlockModel::EnchantingTable);
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::EnchantingTable);
    let info = content.blocks.info(state);
    assert_eq!(info.emission, 7, "L1733");
    assert!(!info.flags.contains(StateFlags::FULL_CUBE), "12 high");
    let facing = PropertyKey::HorizontalFacing;
    assert_eq!(content.blocks.value(state, facing), None, "no facing");
  }

  #[test]
  fn r245_a_cauldron_is_a_pickaxe_block_of_2_and_2_with_no_block_entity() {
    let r = row(BlockKind::Cauldron);
    assert_eq!((r.hardness, r.resistance), (2.0, 2.0), "L1716, L1741");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "L2432");
    assert!(r.requires_tool, "APPROX, L1716");
    assert_eq!(r.model, BlockModel::Cauldron);
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Cauldron);
    let info = content.blocks.info(state);
    assert_eq!(info.emission, 0, "APPROX: no light is listed");
    assert!(!info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "APPROX");
    assert!(!info.flags.contains(StateFlags::FULL_CUBE), "an open box");
  }

  #[test]
  fn r245_a_brewing_stand_is_a_pickaxe_block_of_0_5_with_light_1() {
    let r = row(BlockKind::BrewingStand);
    assert_eq!(r.hardness, 0.5, "L1741");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "L2432");
    assert_eq!(r.model, BlockModel::BrewingStand, "L1564");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::BrewingStand);
    let info = content.blocks.info(state);
    assert_eq!(info.emission, 1, "L1735");
    assert!(info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "L1742");
    let facing = PropertyKey::HorizontalFacing;
    assert_eq!(content.blocks.value(state, facing), None, "no facing");
  }

  #[test]
  fn r246_a_hopper_is_a_pickaxe_block_of_3_and_4_8_facing_down() {
    let r = row(BlockKind::Hopper);
    assert_eq!((r.hardness, r.resistance), (3.0, 4.8), "L1716, L1741");
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "L2432");
    assert_eq!(r.model, BlockModel::Hopper, "L1564");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Hopper);
    let info = content.blocks.info(state);
    assert!(info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "5 slots");
    let facing = PropertyKey::HopperFacing;
    assert_eq!(content.blocks.value(state, facing), Some(0), "APPROX: down");
    assert_eq!(content.blocks.value(state, PropertyKey::Facing), None);
  }

  #[test]
  fn r246_a_lectern_is_an_axe_block_of_2_5_facing_north() {
    let r = row(BlockKind::Lectern);
    assert_eq!(r.hardness, 2.5, "L1741");
    assert_eq!(r.mineable, Some(ToolKind::Axe), "L2433");
    assert_eq!(r.model, BlockModel::Lectern, "APPROX, R246");
    assert_eq!(r.flammability, Some(Flammability::LECTERN), "L1489");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Lectern);
    let facing = PropertyKey::HorizontalFacing;
    assert_eq!(content.blocks.value(state, facing), Some(0), "APPROX");
    let info = content.blocks.info(state);
    assert!(!info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "no book");
  }

  #[test]
  fn r253_a_campfire_is_an_axe_block_of_2_and_2_lit_at_15() {
    let r = row(BlockKind::Campfire);
    assert_eq!((r.hardness, r.resistance), (2.0, 2.0), "L1741");
    assert_eq!(r.mineable, Some(ToolKind::Axe), "L1779, L2433");
    assert_eq!(r.model, BlockModel::Campfire, "APPROX, R253");
    let charcoal = BlockLoot::Item {
      item: ItemKind::Charcoal,
      min: 2,
      max: 2,
    };
    assert_eq!(r.loot, charcoal, "L1741: 2 Charcoal");
    let content = Content::get();
    let lit = content.blocks.default_state(BlockKind::Campfire);
    assert_eq!(content.blocks.info(lit).emission, 15, "L1725");
    let unlit = content.blocks.with_value(lit, PropertyKey::Lit, 0);
    assert_eq!(content.blocks.info(unlit).emission, 0, "unlit gives none");
    let info = content.blocks.info(lit);
    assert!(!info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "APPROX");
  }

  #[test]
  fn r253_a_soul_campfire_is_lit_at_10_and_drops_what_the_campfire_drops() {
    let r = row(BlockKind::SoulCampfire);
    assert_eq!(r.loot, row(BlockKind::Campfire).loot, "APPROX, R253");
    assert_eq!(r.mineable, Some(ToolKind::Axe), "L1779, L2433");
    let content = Content::get();
    let lit = content.blocks.default_state(BlockKind::SoulCampfire);
    assert_eq!(content.blocks.info(lit).emission, 10, "L1730");
  }

  #[test]
  fn r253_a_decorated_pot_is_a_0_and_0_block_that_a_tool_cracks() {
    let r = row(BlockKind::DecoratedPot);
    assert_eq!((r.hardness, r.resistance), (0.0, 0.0), "L1741");
    let loot = BlockLoot::ToolOr {
      tools: &ToolKind::ALL,
      item: ItemKind::Brick,
      count: 4,
      otherwise: ItemKind::Block(BlockKind::DecoratedPot),
      otherwise_count: 1,
    };
    assert_eq!(r.loot, loot, "itself (L1741), bricks to a tool (L2758)");
    assert_eq!(r.model, BlockModel::DecoratedPot, "APPROX, R253");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::DecoratedPot);
    let info = content.blocks.info(state);
    assert!(!info.flags.contains(StateFlags::HAS_BLOCK_ENTITY), "APPROX");
    assert!(!info.flags.contains(StateFlags::FULL_CUBE), "a box");
  }
}
