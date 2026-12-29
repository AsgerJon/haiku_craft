//! Spec 4.4.14 (L1749-L1755): expected rows 12.
//!
//! Kinds: Bookshelf (3 Books (L1751), 30 / 20), Target (0.5, hoe, 15 / 20,
//! R233, and its Power state from R366), HayBale (`Column`,
//! `PropertySpec::AXIS`, 60 / 20, fall factor 0.2), HoneycombBlock,
//! Ladder (`PropertySpec::LADDER`, `CLIMBABLE`), Scaffolding (0 hardness,
//! `CLIMBABLE`, `WASHABLE`, 60 / 60, R230), Cobweb
//! (`BlockLoot::ShearsOr`, requires a sword or shears (L1751)), Tnt
//! (15 / 100), Sponge and WetSponge (0.6, hoe; water absorption and
//! drying are mechanics that are not implemented, L2310),
//! DriedKelpBlock (0.5 / 2.5, hoe), BoneBlock (2 / 2, `Column`,
//! `PropertySpec::AXIS`), CreakingHeart (10 / 10, axe, R227), MossBlock
//! (0.1, hoe, L1780), Spawner (5 / 5, pickaxe, no drop, R229), and
//! Observer (3 / 3, six facings, no tool named, R234). R239 adds the
//! Chiseled Bookshelf (1.5 / 1.5, axe, six slot flags), the Cake (bites
//! 0 to 6), and the Flower Pot (instant break, a small box). R240 adds the
//! Dragon Egg (light 1, a plain cube, falls when unsupported).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability, HarvestTier,
  ItemKind, PropertySpec, RenderLayer, SilkRule, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The decorative, structural, and miscellaneous blocks of Spec 4.4.14.
pub(crate) const DECORATIVE_AND_MISC: &[BlockRow] = &[
  // [L1586][L1730][L1459][L2421] Crying Obsidian 50 / 1200, diamond tier.
  // Light 10 (L1730). Piston immovability (L2265) is built (R309): the
  // piston rules read `BlockKind::is_piston_immovable` (`piston.rs`).
  BlockRow {
    kind: BlockKind::CryingObsidian,
    name: "crying_obsidian",
    display_name: "Crying Obsidian",
    hardness: 50.0,
    resistance: 1200.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    harvest_tier: HarvestTier::Diamond,
    light: 10,
    ..BlockRow::SOLID
  },
  // [L1586][L1753] Dead Tube Coral Block 1.5 / 6, pickaxe (L1753).
  BlockRow {
    kind: BlockKind::DeadTubeCoralBlock,
    name: "dead_tube_coral_block",
    display_name: "Dead Tube Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1586][L1753] Dead Brain Coral Block 1.5 / 6, pickaxe (L1753).
  BlockRow {
    kind: BlockKind::DeadBrainCoralBlock,
    name: "dead_brain_coral_block",
    display_name: "Dead Brain Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1586][L1753] Dead Bubble Coral Block 1.5 / 6, pickaxe (L1753).
  BlockRow {
    kind: BlockKind::DeadBubbleCoralBlock,
    name: "dead_bubble_coral_block",
    display_name: "Dead Bubble Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1586][L1753] Dead Fire Coral Block 1.5 / 6, pickaxe (L1753).
  BlockRow {
    kind: BlockKind::DeadFireCoralBlock,
    name: "dead_fire_coral_block",
    display_name: "Dead Fire Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1586][L1753] Dead Horn Coral Block 1.5 / 6, pickaxe (L1753).
  BlockRow {
    kind: BlockKind::DeadHornCoralBlock,
    name: "dead_horn_coral_block",
    display_name: "Dead Horn Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1753][L1593] Live Tube Coral Block 1.5 / 6, pickaxe (L1753). Without
  // Silk Touch it drops the Dead Tube Coral Block, with it itself (L1593;
  // R675). Death without water: R376 (coral.rs; APPROX delay).
  BlockRow {
    kind: BlockKind::TubeCoralBlock,
    name: "tube_coral_block",
    display_name: "Tube Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DeadTubeCoralBlock),
      min: 1,
      max: 1,
    },
    ..BlockRow::SOLID
  },
  // [L1753][L1593] Live Brain Coral Block 1.5 / 6, pickaxe (L1753). Without
  // Silk Touch it drops the Dead Brain Coral Block, with it itself (L1593;
  // R675). Death without water: R376 (coral.rs; APPROX delay).
  BlockRow {
    kind: BlockKind::BrainCoralBlock,
    name: "brain_coral_block",
    display_name: "Brain Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DeadBrainCoralBlock),
      min: 1,
      max: 1,
    },
    ..BlockRow::SOLID
  },
  // [L1753][L1593] Live Bubble Coral Block 1.5 / 6, pickaxe (L1753). Without
  // Silk Touch it drops the Dead Bubble Coral Block, with it itself (L1593;
  // R675). Death without water: R376 (coral.rs; APPROX delay).
  BlockRow {
    kind: BlockKind::BubbleCoralBlock,
    name: "bubble_coral_block",
    display_name: "Bubble Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DeadBubbleCoralBlock),
      min: 1,
      max: 1,
    },
    ..BlockRow::SOLID
  },
  // [L1753][L1593] Live Fire Coral Block 1.5 / 6, pickaxe (L1753). Without
  // Silk Touch it drops the Dead Fire Coral Block, with it itself (L1593;
  // R675). Death without water: R376 (coral.rs; APPROX delay).
  BlockRow {
    kind: BlockKind::FireCoralBlock,
    name: "fire_coral_block",
    display_name: "Fire Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DeadFireCoralBlock),
      min: 1,
      max: 1,
    },
    ..BlockRow::SOLID
  },
  // [L1753][L1593] Live Horn Coral Block 1.5 / 6, pickaxe (L1753). Without
  // Silk Touch it drops the Dead Horn Coral Block, with it itself (L1593;
  // R675). Death without water: R376 (coral.rs; APPROX delay).
  BlockRow {
    kind: BlockKind::HornCoralBlock,
    name: "horn_coral_block",
    display_name: "Horn Coral Block",
    hardness: 1.5,
    resistance: 6.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::DeadHornCoralBlock),
      min: 1,
      max: 1,
    },
    ..BlockRow::SOLID
  },
  // [L1751][L1489] Bookshelf 1.5 / 1.5; drops 3 Books, itself with Silk
  // Touch; axe speeds.
  BlockRow {
    kind: BlockKind::Bookshelf,
    name: "bookshelf",
    display_name: "Bookshelf",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Axe),
    loot: BlockLoot::Item {
      item: ItemKind::Book,
      min: 3,
      max: 3,
    },
    flammability: Some(Flammability::BOOKSHELF),
    ..BlockRow::SOLID
  },
  // [L1741][L1751][L1779][L1518] Chiseled Bookshelf 1.5 / 1.5, axe (L1779).
  // Six slot flags (L1518, `PropertySpec::CHISELED_BOOKSHELF`, R239).
  // APPROX: requires_tool is false and the block drops itself (L1465), as
  // the spec names no drop gate or drop for it. APPROX: the solid flags of a
  // full cube (solid, spawnable, conducts redstone), as the spec names none;
  // light 0, as it names no light; no facing, as it names none. Its four
  // sides show the empty picture, or the occupied one (`ROLE_FILLED_SIDE`)
  // when a slot is filled, and its bottom the pack's side picture (R239).
  // Not flammable: L2050 says unlisted blocks do not burn, and L1489 names
  // only the Bookshelf. Gaps: the menu and item storage (L1741), with no
  // block entity yet; the redstone reading of a comparator (L2153); the
  // insert and take sounds (L6295).
  BlockRow {
    kind: BlockKind::ChiseledBookshelf,
    name: "chiseled_bookshelf",
    display_name: "Chiseled Bookshelf",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::CHISELED_BOOKSHELF,
    ..BlockRow::SOLID
  },
  // [L1751][L1780][L2435] Target 0.5, hoe. APPROX: resistance 0.5 (only the
  // hardness is stated). Flammable 15 / 20 (L1490, L2044). APPROX: a drop of
  // itself, as the spec gives none. Its output is the Power state, 0 to
  // 15, set by a projectile hit (5.8.6; R366, the hit rules are in
  // crates/world/src/target.rs). Light 0, as the spec gives none.
  BlockRow {
    kind: BlockKind::Target,
    name: "target",
    display_name: "Target",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Hoe),
    properties: PropertySpec::TARGET,
    flammability: Some(Flammability::TARGET),
    ..BlockRow::SOLID
  },
  // [L1751][L1780][L1940] Hay Bale 0.5; hoe speeds; fall factor 0.2.
  // APPROX: resistance 0.5 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::HayBale,
    name: "hay_bale",
    display_name: "Hay Bale",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    fall_damage_factor: 0.2,
    flammability: Some(Flammability::CARPET),
    ..BlockRow::SOLID
  },
  // [L1751] Honeycomb Block 0.6. APPROX: resistance 0.6 (only the
  // hardness is stated); no tool is named, so no tool is required.
  BlockRow {
    kind: BlockKind::HoneycombBlock,
    name: "honeycomb_block",
    display_name: "Honeycomb Block",
    hardness: 0.6,
    resistance: 0.6,
    ..BlockRow::SOLID
  },
  // [L1751][L1779][L1788] Ladder 0.4; axe speeds; climbable.
  // APPROX: resistance 0.4, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Ladder,
    name: "ladder",
    display_name: "Ladder",
    hardness: 0.4,
    resistance: 0.4,
    mineable: Some(ToolKind::Axe),
    model: BlockModel::Ladder,
    properties: PropertySpec::LADDER,
    flags: StateFlags::CLIMBABLE,
    opacity: 0,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L1494][L1862] Scaffolding 0 hardness; no tool is named, so
  // none is required. Climbable (CLIMBABLE), washed away by flowing water
  // (WASHABLE), and 60 / 60 flammable (L1494).
  // APPROX: resistance 0 (the spec gives none), opacity 0, Cutout, and
  // the plate-only collision of the block model (R230).
  // APPROX: no tool is named, so `mineable` is unset (R236). APPROX: light
  // 0, as the spec names no light for it. APPROX: the flags are CLIMBABLE
  // and WASHABLE only, with no SOLID flag, as L1751 and L1862 name only
  // climbable and washed away.
  // NOT IMPLEMENTED: the fall when unsupported over 7 blocks (L2005) and
  // the distance and bottom states (L1520), since no stability is kept.
  BlockRow {
    kind: BlockKind::Scaffolding,
    name: "scaffolding",
    display_name: "Scaffolding",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Scaffolding,
    properties: PropertySpec::WATERLOGGED,
    flammability: Some(Flammability::SCAFFOLDING),
    flags: StateFlags::CLIMBABLE.union(StateFlags::WASHABLE),
    opacity: 0,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L1862] Cobweb 4 / 4; shears give the Cobweb, a sword gives
  // String, and the Cobweb with Silk Touch; no drop without a sword or
  // shears.
  // APPROX: no collision (entities move through it), opacity 0, Cutout.
  BlockRow {
    kind: BlockKind::Cobweb,
    name: "cobweb",
    display_name: "Cobweb",
    hardness: 4.0,
    resistance: 4.0,
    requires_tool: true,
    loot: BlockLoot::ShearsOr {
      sheared: ItemKind::Block(BlockKind::Cobweb),
      sheared_count: 1,
      otherwise: ItemKind::String,
      chance: 1.0,
      min: 1,
      max: 1,
    },
    silk: SilkRule::Itself,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    // CSV: min_tier never, so no pickaxe tier. Tier None lets a sword
    // or shears mine it; the CSV gives both 0.4 s.
    harvest_tier: HarvestTier::None,
    ..BlockRow::SOLID
  },
  // [L1491] TNT, flammability 15 / 100.
  // APPROX: hardness 0 and resistance 0 (the spec gives no numbers).
  BlockRow {
    kind: BlockKind::Tnt,
    name: "tnt",
    display_name: "TNT",
    hardness: 0.0,
    resistance: 0.0,
    flammability: Some(Flammability::TNT),
    ..BlockRow::SOLID
  },
  // [L1751][L1780][L2310] Sponge 0.6; hoe speeds (L1780).
  // APPROX: resistance 0.6 (only the hardness is stated).
  // NOT IMPLEMENTED: water absorption (L2310, a mechanic); the block
  // never turns into a Wet Sponge.
  BlockRow {
    kind: BlockKind::Sponge,
    name: "sponge",
    display_name: "Sponge",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Hoe),
    ..BlockRow::SOLID
  },
  // [L1751][L1780][L2310] Wet Sponge 0.6; hoe speeds (L1780).
  // APPROX: resistance 0.6 (only the hardness is stated).
  // NOT IMPLEMENTED: drying into a Sponge (L2310, a mechanic), and the
  // furnace row that gives Sponge (L2935), which is outside this task.
  BlockRow {
    kind: BlockKind::WetSponge,
    name: "wet_sponge",
    display_name: "Wet Sponge",
    hardness: 0.6,
    resistance: 0.6,
    mineable: Some(ToolKind::Hoe),
    ..BlockRow::SOLID
  },
  // [L1751][L1780] Dried Kelp Block 0.5 / 2.5; hoe speeds (L1780). It
  // catches fire at 30 / 60, as leaves do (L1487, L2040; R572).
  // Its furnace burn of 4001 ticks (L2909) is a row of fuels.rs (R400).
  // Textures use the pack stem dried_kelp (see BLOCK_FILE_ALIASES).
  BlockRow {
    kind: BlockKind::DriedKelpBlock,
    name: "dried_kelp_block",
    display_name: "Dried Kelp Block",
    hardness: 0.5,
    resistance: 2.5,
    mineable: Some(ToolKind::Hoe),
    flammability: Some(Flammability::LEAVES),
    ..BlockRow::SOLID
  },
  // [L1751][L1586] Bone Block 2 / 2, an axis block like a log.
  // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
  BlockRow {
    kind: BlockKind::BoneBlock,
    name: "bone_block",
    display_name: "Bone Block",
    hardness: 2.0,
    resistance: 2.0,
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1751][L1541][L1779] Creaking Heart 10 / 10, an axis block (L1541),
  // mineable by axe (L1779). No correct tool is named for its drop, so
  // requires_tool stays false. It drops Resin Clump (L1751), and the block
  // itself with Silk Touch (R675). APPROX: the count of 1, as the spec
  // gives no count. Light 0, as L1724 lists no light for it.
  // Dormant form only: uprooted and awake are gaps (R227). APPROX: the
  // `axis` property and the Column model; L1541 gives the three states
  // (uprooted, dormant, awake) and no axis (R236).
  BlockRow {
    kind: BlockKind::CreakingHeart,
    name: "creaking_heart",
    display_name: "Creaking Heart",
    hardness: 10.0,
    resistance: 10.0,
    mineable: Some(ToolKind::Axe),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::ResinClump),
      min: 1,
      max: 1,
    },
    model: BlockModel::Column,
    properties: PropertySpec::AXIS,
    ..BlockRow::SOLID
  },
  // [L1752][L1780] Moss Block 0.1, hoe (L1780), drops itself. APPROX:
  // resistance 0.1 (only the hardness is stated).
  BlockRow {
    kind: BlockKind::MossBlock,
    name: "moss_block",
    display_name: "Moss Block",
    hardness: 0.1,
    resistance: 0.1,
    mineable: Some(ToolKind::Hoe),
    ..BlockRow::SOLID
  },
  // [L1493][L1780][L2048] Pale Moss Block: hoe (L1780), flammable 5 / 100
  // (L2048), drops itself. APPROX: hardness and resistance 0.1, as the
  // Moss Block (the spec gives no value for it).
  BlockRow {
    kind: BlockKind::PaleMossBlock,
    name: "pale_moss_block",
    display_name: "Pale Moss Block",
    hardness: 0.1,
    resistance: 0.1,
    mineable: Some(ToolKind::Hoe),
    flammability: Some(Flammability { ignite: 5, burn: 100 }),
    ..BlockRow::SOLID
  },
  // [L1558][L1780] Moss Carpet, a 1 pixel carpet (L1558), hoe (L1780),
  // drops itself, not flammable (L2052). APPROX: hardness and resistance
  // 0.1 (the spec gives no value). Its side connections are not built.
  BlockRow {
    kind: BlockKind::MossCarpet,
    name: "moss_carpet",
    display_name: "Moss Carpet",
    hardness: 0.1,
    resistance: 0.1,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    ..BlockRow::SOLID
  },
  // [L1493][L1780][L2048] Pale Moss Carpet: hoe (L1780), flammable 5 / 100
  // (L2048), drops itself. APPROX: hardness and resistance 0.1, as the
  // Moss Carpet (the spec gives no value). Its side connections are not
  // built (R222).
  BlockRow {
    kind: BlockKind::PaleMossCarpet,
    name: "pale_moss_carpet",
    display_name: "Pale Moss Carpet",
    hardness: 0.1,
    resistance: 0.1,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::Carpet,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    flammability: Some(Flammability { ignite: 5, burn: 100 }),
    ..BlockRow::SOLID
  },
  // [L1752][L1780] Sculk 0.2, hoe (L1780). It drops nothing but 1
  // experience, and itself without experience under Silk Touch (the owner's
  // second report of 28 December, issue 4; R675). APPROX: resistance 0.2
  // (the spec gives only the hardness). It spreads by a catalyst (`sculk.rs`
  // of haiku_world, R679).
  BlockRow {
    kind: BlockKind::Sculk,
    name: "sculk",
    display_name: "Sculk",
    hardness: 0.2,
    resistance: 0.2,
    mineable: Some(ToolKind::Hoe),
    loot: BlockLoot::Nothing,
    xp: Some((1, 1)),
    ..BlockRow::SOLID
  },
  // [L1734][L1752][L1780] Sculk Catalyst 3 / 3, light 6 (L1734). The hoe
  // speeds mining and is not a drop gate, so no tool is required (APPROX
  // reading of L1780). It drops nothing but 5 experience, and itself with
  // Silk Touch, as the Sculk (R675). It turns the experience of what dies
  // near it into sculk (`sculk.rs` of haiku_world, R679). Its light is 6 in
  // bloom too, as L1734 names one figure: the bloom is a picture that glows.
  // APPROX: the Cube model and the SOLID flags, as the spec gives neither
  // (R236).
  BlockRow {
    kind: BlockKind::SculkCatalyst,
    name: "sculk_catalyst",
    display_name: "Sculk Catalyst",
    hardness: 3.0,
    resistance: 3.0,
    mineable: Some(ToolKind::Hoe),
    properties: PropertySpec::SCULK_CATALYST,
    light: 6,
    loot: BlockLoot::Nothing,
    xp: Some((5, 5)),
    ..BlockRow::SOLID
  },
  // [L1752][L1780] Sculk Shrieker 3 / 3, hoe (L1780). It drops nothing but
  // 5 experience, and itself with Silk Touch, as the Sculk (R675). Its
  // shriek and the Warden it summons are not built (R228). APPROX: the Cube
  // model and the SOLID flags, as the spec gives neither (R236).
  BlockRow {
    kind: BlockKind::SculkShrieker,
    name: "sculk_shrieker",
    display_name: "Sculk Shrieker",
    hardness: 3.0,
    resistance: 3.0,
    mineable: Some(ToolKind::Hoe),
    loot: BlockLoot::Nothing,
    xp: Some((5, 5)),
    ..BlockRow::SOLID
  },
  // [L1752][L1780] Sculk Sensor 1.5, hoe (L1780). Resistance 1.5 is APPROX
  // (the spec gives only the hardness). It drops nothing but 5 experience,
  // and itself with Silk Touch, as the Sculk (R675). Light 0 is
  // the inactive form, the only one the registry holds. APPROX: light 1
  // when active (L1752) is a gap, as no active state is built (R236). The
  // SculkSensor model, the NONE flags, and the low outline are APPROX (R228,
  // R236). It is not opaque. Waterlogging and the vibration listening
  // (5.8.8) are not built (R228).
  BlockRow {
    kind: BlockKind::SculkSensor,
    name: "sculk_sensor",
    display_name: "Sculk Sensor",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::SculkSensor,
    opacity: 0,
    flags: StateFlags::NONE,
    loot: BlockLoot::Nothing,
    xp: Some((5, 5)),
    ..BlockRow::SOLID
  },
  // [L1752][L1780] Calibrated Sculk Sensor 1.5, hoe (L1780). The same
  // gaps as the Sculk Sensor (R228): resistance 1.5 is APPROX, and it stays
  // inactive. It drops nothing but 5 experience, and itself with Silk Touch,
  // as that one (R675). Its 16 block range is not built.
  // APPROX: the SculkSensor model, the NONE flags, and light 0, as the spec
  // gives no model, flags, or light for the calibrated sensor (R236).
  BlockRow {
    kind: BlockKind::CalibratedSculkSensor,
    name: "calibrated_sculk_sensor",
    display_name: "Calibrated Sculk Sensor",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Hoe),
    model: BlockModel::SculkSensor,
    opacity: 0,
    flags: StateFlags::NONE,
    loot: BlockLoot::Nothing,
    xp: Some((5, 5)),
    ..BlockRow::SOLID
  },
  // [L1759][L1780] Nether Wart Block 1 / 1, hoe (L1780), drops itself.
  // The hoe speeds mining and is not a drop gate. NOT IMPLEMENTED: slow
  // sliding (L3804), a separate mechanic.
  BlockRow {
    kind: BlockKind::NetherWartBlock,
    name: "nether_wart_block",
    display_name: "Nether Wart Block",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Hoe),
    ..BlockRow::SOLID
  },
  // [L1759][L1780] Warped Wart Block 1 / 1, hoe (L1780), drops itself.
  // The hoe speeds mining and is not a drop gate. The spec names no
  // recipe or other mechanic for it.
  BlockRow {
    kind: BlockKind::WarpedWartBlock,
    name: "warped_wart_block",
    display_name: "Warped Wart Block",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Hoe),
    ..BlockRow::SOLID
  },
  // [L1588] Resin Block 0 / 0, no tool, drops itself. Its craft from
  // nine Resin Clumps (L2843) is not built: the clump is a placed growth.
  BlockRow {
    kind: BlockKind::ResinBlock,
    name: "resin_block",
    display_name: "Resin Block",
    hardness: 0.0,
    resistance: 0.0,
    ..BlockRow::SOLID
  },
  // [L1716][L1747] Lodestone 3.5 / 3.5, pickaxe required (L1716). Immovable
  // to pistons (L1716, R309). NOT IMPLEMENTED: compass tracking, as there
  // is no compass item.
  BlockRow {
    kind: BlockKind::Lodestone,
    name: "lodestone",
    display_name: "Lodestone",
    hardness: 3.5,
    resistance: 3.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1725][L1735][L1504][L1982] Dragon Egg: light 1 (L1735). It falls when
  // unsupported through the built fall rule, as sand does (L1504, L1982),
  // by its FALLS flag. APPROX: hardness 3 and resistance 9, as the spec
  // gives no value. APPROX: no tool named, so any tool or the hand breaks
  // it (L1443). APPROX: it drops itself, as the spec gives no drop rule.
  // APPROX: a plain opaque cube, as the egg shape is not built (R240). NOT
  // BUILT: teleporting on click and hatching. The spec gives no click rule
  // for the egg; L3774 places it only at the first kill. Its Epic tooltip
  // colour (L2375) is not set, as every block item is Common
  // (item_registry.rs). Pushing it away (L2266) is not built.
  BlockRow {
    kind: BlockKind::DragonEgg,
    name: "dragon_egg",
    display_name: "Dragon Egg",
    hardness: 3.0,
    resistance: 9.0,
    flags: StateFlags::SOLID.union(StateFlags::FALLS),
    light: 1,
    ..BlockRow::SOLID
  },
  // [L1751] Spawner 5 / 5, pickaxe, drops nothing, with Silk Touch neither,
  // and releases 15 to 43 experience (L1751), with Silk Touch none (L4852).
  // The spec gives no model or transparency, so it is a plain cube (APPROX,
  // opacity 15).
  // APPROX: light 0, as the spec gives no light for it (R236).
  BlockRow {
    kind: BlockKind::Spawner,
    name: "spawner",
    display_name: "Spawner",
    hardness: 5.0,
    resistance: 5.0,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    xp: Some((15, 43)),
    // R540: the block keeps a block entity (kind, range, clock) when a
    // spawner works, so the world reports its loss and a piston leaves it.
    flags: StateFlags::SOLID.union(StateFlags::HAS_BLOCK_ENTITY),
    ..BlockRow::SOLID
  },
  // [L1751] Observer 3 / 3. The CSV (min_tier any, hand 15.0) gives
  // requires_tool true, not as for the Scaffolding (R230, R236).
  // CSV (textures/minecraft_mining_data.csv): tool pickaxe. Its six
  // facings and its powered state are `PropertySpec::OBSERVER`, the facing
  // default north (APPROX, R234). Its 2 tick pulse from the back (L2194) is
  // built in `observer.rs` (R305), and it watches the cell in front of it
  // through the world's writes. No recipe: L2847 names it with none.
  BlockRow {
    kind: BlockKind::Observer,
    name: "observer",
    display_name: "Observer",
    hardness: 3.0,
    resistance: 3.0,
    properties: PropertySpec::OBSERVER,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1751][L2134][L2847] Lever (R301): hardness 0.5 (L1751). No tool is
  // named (L2432, L2433), so any tool or none breaks it (L1444). Power 15
  // while on (L2134). Mounted on a floor, wall, or ceiling (L1529), with
  // `PropertySpec::SWITCH` and the lever shape (L1564). APPROX: resistance
  // 0.5 (L1751 gives hardness only); no collision (L1564 names none);
  // opacity 0, as it is not a cube; the Cutout layer, as its picture is
  // cut out; no flags, since L1862 names buttons and not levers. Its
  // picture is the pack's lever file. It drops itself (L1465). Its
  // recipe is a stick over a cobblestone (L2847), with 1 yielded
  // (APPROX). Gaps: the handle does not tilt for its state; the wind
  // charge and explosion toggles (no projectiles or explosions here);
  // the sound and particles (L6277).
  BlockRow {
    kind: BlockKind::Lever,
    name: "lever",
    display_name: "Lever",
    hardness: 0.5,
    resistance: 0.5,
    model: BlockModel::Lever,
    properties: PropertySpec::SWITCH,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1663][L2432][L2135] Stone Button (R301): hardness 0.5 (L1663), and a
  // pickaxe block (L2432). Power 15 while pressed for 20 ticks (L2135),
  // pressed by a use. Arrows do not press it (L2135). APPROX: resistance
  // 0.5 (L1663 gives hardness only); no tier and no tool for the drop (none
  // is named, L1457), so `requires_tool` is false; no collision (L1564 names
  // the shape only); opacity 0; washed away by fluids (L1862 names buttons);
  // the Cutout layer. It drops itself (L1465). Its picture is none in the
  // pack, so it takes a built-in colour (R301). Its recipe is one stone
  // (APPROX, L2847 names the button with no ingredient).
  BlockRow {
    kind: BlockKind::StoneButton,
    name: "stone_button",
    display_name: "Stone Button",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Button,
    properties: PropertySpec::SWITCH,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L2432][L2135][L2345] Polished Blackstone Button (R301): as the Stone
  // Button. Its 20 tick hold is inferred from its stone type (L2345), and
  // its picture is none in the pack (APPROX colour). Its recipe is one
  // polished blackstone (APPROX, L2847 names the button with no ingredient).
  BlockRow {
    kind: BlockKind::PolishedBlackstoneButton,
    name: "polished_blackstone_button",
    display_name: "Polished Blackstone Button",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Button,
    properties: PropertySpec::SWITCH,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1665][L2137][L2432] Stone Pressure Plate (R302): hardness 0.5
  // (L1665), and a pickaxe block (L2432). Power 15 while a living creature
  // is on it, held 20 ticks after the last one leaves (L2137); mobs and
  // players only (L1665). APPROX: resistance 0.5 (L1665 gives hardness
  // only); no tool named for the drop (L1457), so `requires_tool` is false,
  // as the Stone Button; washed away by fluids as a flimsy block (L1862,
  // L2266); the Cutout layer. It drops itself (L1665). Its picture is none
  // in the pack, so it takes a built-in colour (R302). Its recipe is 2
  // stone (L2847), with 1 yielded (APPROX).
  BlockRow {
    kind: BlockKind::StonePressurePlate,
    name: "stone_pressure_plate",
    display_name: "Stone Pressure Plate",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::PressurePlate,
    properties: PropertySpec::PRESSURE_PLATE,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L2432][L2137] Polished Blackstone Pressure Plate (R302): as the
  // Stone Pressure Plate, from the stone family of L2137. Its picture is
  // none in the pack (APPROX colour). Its recipe is 2 polished blackstone
  // (APPROX, as the Stone Pressure Plate, with 1 yielded).
  BlockRow {
    kind: BlockKind::PolishedBlackstonePressurePlate,
    name: "polished_blackstone_pressure_plate",
    display_name: "Polished Blackstone Pressure Plate",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::PressurePlate,
    properties: PropertySpec::PRESSURE_PLATE,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1665][L2139][L2847] Light Weighted Pressure Plate (R302), the gold
  // plate: hardness 0.5 (L1665). Power is the entity count, capped at 15
  // (L2139), held 10 ticks (L2139). APPROX: resistance 0.5 (L1665 gives
  // hardness only); the pickaxe (L2432 names only the stone plates, so the
  // weighted plates are ours); no collision (L1565); washed away as a
  // flimsy block (L1862, L2266); the Cutout layer; it drops itself (L1665).
  // Its picture is none in the pack (APPROX colour). Its recipe is 2 gold
  // ingots (L2847), with 1 yielded (APPROX).
  BlockRow {
    kind: BlockKind::LightWeightedPressurePlate,
    name: "light_weighted_pressure_plate",
    display_name: "Light Weighted Pressure Plate",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::WeightedPressurePlate,
    properties: PropertySpec::WEIGHTED_PRESSURE_PLATE,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1665][L2140][L2847] Heavy Weighted Pressure Plate (R302), the iron
  // plate: as the Light Weighted Pressure Plate, with the count capped at
  // 150 and scaled to 15 (L2140). Its recipe is 2 iron ingots (L2847), with
  // 1 yielded (APPROX). Its picture is none in the pack (APPROX colour).
  BlockRow {
    kind: BlockKind::HeavyWeightedPressurePlate,
    name: "heavy_weighted_pressure_plate",
    display_name: "Heavy Weighted Pressure Plate",
    hardness: 0.5,
    resistance: 0.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::WeightedPressurePlate,
    properties: PropertySpec::WEIGHTED_PRESSURE_PLATE,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1564][L1520][L2853] Cake: bites 0 to 6 (`PropertySpec::CAKE`, default
  // 0, the whole cake). Its box is 14 wide and 8 high at full (L1564), and
  // it shrinks per bite (`BlockModel::Cake`, R239). APPROX: hardness and
  // resistance 0.5, the values the Candle Cake has (L1709), as the spec
  // gives the plain Cake none. APPROX: no tool and no mineable tag, as none
  // is named. It drops itself (L1465), and stacks to 1 (L2367). APPROX: no
  // light (none is listed, L1722 to L1737), no spawn or redstone flags, and
  // opacity 0 as a partial model (as the Chest does). Its flammability is
  // none, since L2050 says unlisted blocks do not burn. Its cut face shows
  // the inside picture after a bite (R239). APPROX: it stands on a solid top
  // as candles do, since the spec names no support rule (`support_ok`).
  // Gaps: eating and the slices counter (L4527), the push rule (L2266), and
  // the comparator reading (L2153).
  BlockRow {
    kind: BlockKind::Cake,
    name: "cake",
    display_name: "Cake",
    hardness: 0.5,
    resistance: 0.5,
    model: BlockModel::Cake,
    properties: PropertySpec::CAKE,
    opacity: 0,
    flags: StateFlags::NONE,
    item_stack: Some(1),
    ..BlockRow::SOLID
  },
  // [L1741][L1754][L1862] Flower Pot: instant break, so hardness 0 (L1741,
  // L1754). APPROX: resistance 0, as the spec gives none. APPROX: no tool
  // and no mineable tag, and requires_tool is false, as none is named. It
  // drops itself (L1465); its potted kinds are R377. Its model
  // is a small box (`BlockModel::FlowerPot`, APPROX, R239). APPROX: no spawn
  // or redstone flags, but it is washed away by flowing fluid (`WASHABLE`,
  // L1862). Opacity 0 as a partial model. APPROX: light 0, as the light
  // list (L1724 to L1736) does not name the flower pot. No flammability,
  // as the spec names none (L2050 covers flammability only). It stacks to
  // 64 (L2364). APPROX: it stands on a solid top as candles do, since the
  // spec names no support rule (`support_ok`). Potting a plant is built
  // (R377, the merge rule in `block_updates.rs`); the 38 potted kinds
  // stand for the spec's 41 (L1754), see `potted_plants.rs`.
  BlockRow {
    kind: BlockKind::FlowerPot,
    name: "flower_pot",
    display_name: "Flower Pot",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::FlowerPot,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    ..BlockRow::SOLID
  },
  // [L1751][L2294][L1565][L1782][L2432] Rail (R310): hardness and resistance
  // 0.7 (L1751). It curves and slopes, with its shape (`RailShape`,
  // L1534). A pickaxe block (L1782, L2432). APPROX: no tool is needed for
  // the drop, as the stone plates (L1457); it drops itself (no drop rule
  // is named), and it is not flammable (no flammability is named). No
  // collision (L1565); light 0 and opacity 0. Washed away by fluids
  // (L1862, L2299). Its pictures are `rail` and `rail_corner` (R310). Its
  // recipe is 6 iron and a stick (L2848), so it gives 16 (R310).
  BlockRow {
    kind: BlockKind::Rail,
    name: "rail",
    display_name: "Rail",
    hardness: 0.7,
    resistance: 0.7,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Rail,
    properties: PropertySpec::RAIL,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L2295][L2167][L1782][L2432] Powered Rail (R310): as the Rail,
  // with the powered flag (`PropertySpec::POWERED_RAIL`). It boosts a cart
  // while powered (L2295); the cart effect is a gap, as no cart exists.
  // Powered by a signal, or by a powered rail within 8 rails in a line
  // (L2295, R310). Its picture is `powered_rail`, and its `_on` file is the
  // powered picture (R310). Its recipe is 6 gold, a stick, and redstone
  // (L2848), so it gives 6.
  BlockRow {
    kind: BlockKind::PoweredRail,
    name: "powered_rail",
    display_name: "Powered Rail",
    hardness: 0.7,
    resistance: 0.7,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Rail,
    properties: PropertySpec::POWERED_RAIL,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L2296][L2150][L1782][L2432] Detector Rail (R310): as the Rail,
  // with the powered flag. It outputs 15 while a cart is on it (L2296,
  // L2150). GAP: no cart exists, so the flag is never set, and the 20 tick
  // recheck (L2296) and the cart's comparator reading are not built. Its
  // picture is `detector_rail`, and its `_on` file is the powered picture.
  // Its recipe is 6 iron, a stone pressure plate, and redstone (L2848).
  BlockRow {
    kind: BlockKind::DetectorRail,
    name: "detector_rail",
    display_name: "Detector Rail",
    hardness: 0.7,
    resistance: 0.7,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Rail,
    properties: PropertySpec::POWERED_RAIL,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1751][L2297][L2167][L1782][L2432] Activator Rail (R310): as the
  // Powered Rail, powered the same way (L2297). GAP: it activates carts that
  // pass over it (ejects riders, primes TNT carts, enables hopper carts,
  // triggers command and spawner carts), and no cart exists. Its picture is
  // `activator_rail`, and its `_on` file is the powered picture. Its recipe
  // is 6 iron, 2 sticks, and a redstone torch (L2848).
  BlockRow {
    kind: BlockKind::ActivatorRail,
    name: "activator_rail",
    display_name: "Activator Rail",
    hardness: 0.7,
    resistance: 0.7,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::Rail,
    properties: PropertySpec::POWERED_RAIL,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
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
    DECORATIVE_AND_MISC
      .iter()
      .find(|r| r.kind == kind)
      .expect("the table has a row for the kind")
  }

  #[test]
  fn r240_dragon_egg_is_a_light_1_cube_that_falls_and_needs_no_tool() {
    let egg = row(BlockKind::DragonEgg);
    assert_eq!(egg.light, 1, "L1735");
    assert_eq!(egg.model, BlockModel::Cube);
    assert_eq!(egg.loot, BlockLoot::Itself);
    assert_eq!(egg.mineable, None);
    assert!(!egg.requires_tool);
    assert!(egg.flags.contains(StateFlags::FALLS), "L1504, L1982");
  }

  #[test]
  fn r239_chiseled_bookshelf_is_an_axe_cube_with_six_slots() {
    let shelf = row(BlockKind::ChiseledBookshelf);
    assert_eq!((shelf.hardness, shelf.resistance), (1.5, 1.5));
    assert_eq!(shelf.mineable, Some(ToolKind::Axe));
    assert_eq!(shelf.model, BlockModel::Cube);
    assert_eq!(shelf.properties.len(), 6);
    assert_eq!(shelf.loot, BlockLoot::Itself);
    assert_eq!(shelf.flammability, None, "not listed as burning");
  }

  #[test]
  fn r310_the_four_rails_are_flat_washable_pickaxe_rows() {
    for kind in [
      BlockKind::Rail,
      BlockKind::PoweredRail,
      BlockKind::DetectorRail,
      BlockKind::ActivatorRail,
    ] {
      let rail = row(kind);
      assert_eq!((rail.hardness, rail.resistance), (0.7, 0.7), "L1751");
      assert_eq!(rail.mineable, Some(ToolKind::Pickaxe), "L1782, L2432");
      assert!(!rail.requires_tool, "APPROX: no tool named for the drop");
      assert_eq!(rail.model, BlockModel::Rail);
      assert_eq!(rail.collision, CollisionRule::Empty, "L1565");
      assert_eq!(rail.opacity, 0);
      assert_eq!(rail.loot, BlockLoot::Itself, "APPROX");
      assert!(rail.flags.contains(StateFlags::WASHABLE), "L1862, L2299");
      assert_eq!(rail.flammability, None, "not listed as burning");
    }
    assert_eq!(row(BlockKind::Rail).properties.len(), 1, "the shape");
    assert_eq!(row(BlockKind::PoweredRail).properties.len(), 2);
    assert_eq!(row(BlockKind::DetectorRail).properties.len(), 2);
    assert_eq!(row(BlockKind::ActivatorRail).properties.len(), 2);
  }

  #[test]
  fn r239_cake_and_flower_pot_have_their_spec_hardness_and_no_fire_odds() {
    let cake = row(BlockKind::Cake);
    assert_eq!((cake.hardness, cake.resistance), (0.5, 0.5));
    assert_eq!(cake.model, BlockModel::Cake);
    assert_eq!(cake.item_stack, Some(1), "stacks to 1 (L2367)");
    assert_eq!(cake.flammability, None);
    let pot = row(BlockKind::FlowerPot);
    assert_eq!(pot.hardness, 0.0, "instant break (L1741)");
    assert_eq!(pot.model, BlockModel::FlowerPot);
    assert!(pot.flags.contains(StateFlags::WASHABLE), "L1862");
    assert_eq!(pot.flammability, None);
  }

  #[test]
  fn r234_observer_is_a_cube_of_hardness_3_mined_by_a_pickaxe() {
    let r = row(BlockKind::Observer);
    assert_eq!((r.hardness, r.resistance), (3.0, 3.0));
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe (was none).
    assert_eq!(r.mineable, Some(ToolKind::Pickaxe), "CSV: tool pickaxe");
    assert!(r.requires_tool, "CSV: min_tier any, hand 15.0");
    assert_eq!(r.model, BlockModel::Cube);
  }

  #[test]
  fn r305_observer_holds_facing_and_powered_and_is_a_cube() {
    let r = row(BlockKind::Observer);
    assert_eq!(r.properties, PropertySpec::OBSERVER);
    assert_eq!(r.model, BlockModel::Cube, "a full cube (L2124 carries)");
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Observer);
    let info = content.blocks.info(state);
    assert!(
      info.flags.contains(StateFlags::FULL_CUBE),
      "FULL_CUBE is derived from the collision, not set by the row"
    );
  }

  #[test]
  fn r229_spawner_is_a_pickaxe_cube_that_drops_nothing_and_gives_xp() {
    let spawner = row(BlockKind::Spawner);
    assert_eq!((spawner.hardness, spawner.resistance), (5.0, 5.0));
    assert_eq!(spawner.mineable, Some(ToolKind::Pickaxe));
    assert_eq!(spawner.loot, BlockLoot::Nothing);
    assert_eq!(spawner.model, BlockModel::Cube);
    assert_eq!(spawner.xp, Some((15, 43)));
    assert!(
      spawner.flags.contains(StateFlags::HAS_BLOCK_ENTITY),
      "R540: a working spawner has a block entity"
    );
  }

  #[test]
  fn r233_target_is_a_hoe_cube_of_hardness_half_that_burns_15_over_20() {
    let target = row(BlockKind::Target);
    assert_eq!((target.hardness, target.resistance), (0.5, 0.5));
    assert_eq!(target.mineable, Some(ToolKind::Hoe));
    assert_eq!(target.flammability, Some(Flammability::TARGET));
    assert_eq!(target.model, BlockModel::Cube);
  }

  #[test]
  fn r366_target_holds_a_power_level_from_0_to_15_off_by_default() {
    let c = Content::get();
    let off = c.blocks.default_state(BlockKind::Target);
    assert_eq!(c.blocks.value(off, PropertyKey::Power), Some(0));
    let lit = c.blocks.with_value(off, PropertyKey::Power, 15);
    assert_eq!(c.blocks.value(lit, PropertyKey::Power), Some(15));
    assert_eq!(c.blocks.kind_of(lit), BlockKind::Target);
  }
}
