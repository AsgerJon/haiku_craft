//! Spec 4.4.16, 5.2.1, 5.5.1 (L1761-L1763)(L1853-L1863)(L2009-L2017):
//! expected rows 8.
//!
//! Kinds: Air (first row, no properties, `Invisible`, no item), Water and
//! Lava (`Fluid` model, `PropertySpec::FLUID`, resistance 100 (L1861), no
//! item), Fire (`Fire` model, `PropertySpec::AGE_15`, no item), Bedrock
//! (-1 / 3,600,000, not `SPAWNABLE_ON` (L1763)), and End Portal Frame (a
//! `Cube` with the eye property, APPROX unbreakable, R229), the Nether
//! Portal (`NetherPortal` model, `PropertySpec::NETHER_PORTAL`, R249), and
//! the End Portal (`EndPortal` model, no properties, R392). Soul
//! Fire
//! (L2012) has no row: only DEFER content places it (R81). Air must stay
//! the first row of this table, and this table the first one
//! `Content::build` registers.
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, FluidKind, ItemKind,
  PropertySpec, RenderLayer, SilkRule, StateFlags, TintKind, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The technical, unbreakable, and fluid blocks of Spec 4.4.16, 5.2, 5.5.
pub(crate) const TECHNICAL_AND_FLUIDS: &[BlockRow] = &[
  // [L1763][L1792] Air: invisible, replaceable, no drop, no item.
  // APPROX: hardness 0, resistance 0, opacity 0 (not stated).
  BlockRow {
    kind: BlockKind::Air,
    name: "air",
    display_name: "Air",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Invisible,
    loot: BlockLoot::Nothing,
    opacity: 0,
    flags: StateFlags::REPLACEABLE,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1855][L1860][L1861] Water, source and flowing; resistance 100.
  // APPROX: hardness 100, opacity 1. Biome-tinted (L620).
  BlockRow {
    kind: BlockKind::Water,
    name: "water",
    display_name: "Water",
    hardness: 100.0,
    resistance: 100.0,
    model: BlockModel::Fluid,
    properties: PropertySpec::FLUID,
    loot: BlockLoot::Nothing,
    opacity: 1,
    flags: StateFlags::REPLACEABLE,
    fluid: Some(FluidKind::Water),
    render_layer: RenderLayer::Translucent,
    tint: TintKind::Water,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1855][L1860][L1861][L1725] Lava, source and flowing; light 15.
  // APPROX: hardness 100, opacity 1, Solid layer (not translucent).
  BlockRow {
    kind: BlockKind::Lava,
    name: "lava",
    display_name: "Lava",
    hardness: 100.0,
    resistance: 100.0,
    model: BlockModel::Fluid,
    properties: PropertySpec::FLUID,
    loot: BlockLoot::Nothing,
    light: 15,
    opacity: 1,
    flags: StateFlags::REPLACEABLE,
    fluid: Some(FluidKind::Lava),
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L2011][L2013][L2017][L1725][L1862] Fire: age 0 to 15, light 15.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Fire,
    name: "fire",
    display_name: "Fire",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Fire,
    properties: PropertySpec::AGE_15,
    loot: BlockLoot::Nothing,
    light: 15,
    opacity: 0,
    flags: StateFlags::REPLACEABLE.union(StateFlags::WASHABLE),
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1763] Barrier: hardness -1, resistance 3600000.8, invisible, no
  // drop. Mobs cannot pass it, which the full collision gives. The
  // Light block of the same line is not built.
  BlockRow {
    kind: BlockKind::Barrier,
    name: "barrier",
    display_name: "Barrier",
    hardness: -1.0,
    resistance: 3600000.8,
    model: BlockModel::Invisible,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    opacity: 0,
    ..BlockRow::SOLID
  },
  // [L1763] The unbreakable bottom-layer block: hardness -1, resistance
  // 3600000; mobs cannot spawn on it, so SPAWNABLE_ON is not set.
  // APPROX: display name (the spec never names it); SOLID drop and item.
  BlockRow {
    kind: BlockKind::Bedrock,
    name: "bedrock",
    display_name: "Bedrock",
    hardness: -1.0,
    resistance: 3600000.0,
    flags: StateFlags::REDSTONE_CONDUCTOR,
    ..BlockRow::SOLID
  },
  // [L1763][L1518][L1735] End Portal Frame. The spec gives no hardness,
  // resistance, or drop for it, and lists it only in the wither-immune
  // group (L1763). APPROX: hardness -1 and resistance 3,600,000, as the
  // End Portal (L1763), so it drops nothing in survival (APPROX). APPROX:
  // a full cube with opacity 15; its plate and rim are not built. Light 1
  // (L1735). The eye (L1518) is kept, and its filled top is drawn when it
  // is in (R229). APPROX: the eye starts empty (false); the spec gives no
  // default for it (L1518, R236). Eye placement and the ring's activation
  // are built (R392): the eye goes in from `interaction.rs`, and the ring
  // lights through `haiku_world`'s end_portal module.
  BlockRow {
    kind: BlockKind::EndPortalFrame,
    name: "end_portal_frame",
    display_name: "End Portal Frame",
    hardness: -1.0,
    resistance: 3600000.0,
    loot: BlockLoot::Nothing,
    silk: SilkRule::NoDifference,
    properties: PropertySpec::END_PORTAL_FRAME,
    model: BlockModel::EndPortalFrame,
    light: 1,
    opacity: 0,
    flags: StateFlags::SOLID,
    ..BlockRow::SOLID
  },
  // [L136][L143][L144][L166][L1729][L1803][L2265] Nether Portal: the
  // surface a lit Obsidian frame fills, along x or z, light 11, in the
  // portals tag, immovable, passable (End Portal blocks are not solid;
  // the Nether Portal is read the same way, APPROX). It breaks when its
  // frame does (R249). Hardness -1 and resistance -1 (L1763; R572); a blast
  // reads the -1 as 0 (haiku_world's explosion_plan.rs). APPROX: no drop, no
  // item, opacity 0, translucent layer.
  BlockRow {
    kind: BlockKind::NetherPortal,
    name: "nether_portal",
    display_name: "Nether Portal",
    hardness: -1.0,
    resistance: -1.0,
    model: BlockModel::NetherPortal,
    properties: PropertySpec::NETHER_PORTAL,
    loot: BlockLoot::Nothing,
    light: 11,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Translucent,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1763][L1725][L2265][L166] End Portal: the opening a ring of End Portal
  // Frames fills with Eyes of Ender (Spec 1.3.6, R392). Hardness -1 and
  // resistance 3,600,000 (L1763), light 15 (L1725), immovable (L2265), and
  // passable (L166). APPROX: the spec gives no shape, so the visual is a
  // flat surface with no collision, and opacity 0 is read as for the Nether
  // Portal. Nothing is seen through it, so it is in the solid layer, where
  // the shader draws its starfield (L6225; R662). APPROX: no drop, no item,
  // and the surface does not break with its frame (the spec gives neither).
  BlockRow {
    kind: BlockKind::EndPortal,
    name: "end_portal",
    display_name: "End Portal",
    hardness: -1.0,
    resistance: 3600000.0,
    model: BlockModel::EndPortal,
    loot: BlockLoot::Nothing,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L2121][L2125][L1565][L1533] Redstone Wire (R300): a flat dot with no
  // collision and a small outline box. APPROX: hardness and resistance 0
  // (L1751 names the dust with no value), no tool, and opacity 0 (the dust
  // is not a cube). APPROX: light 0 and flags NONE (the spec names the dust
  // for pushing, L2266, which is a gap, and gives no other flag). The
  // Cutout layer, as the dust picture is cut out (APPROX). The drop is one
  // Redstone Dust (APPROX: L1630 names the item, not the dust's drop). No
  // block item: the dust item does not place the wire (gap, R300).
  BlockRow {
    kind: BlockKind::RedstoneWire,
    name: "redstone_wire",
    display_name: "Redstone Wire",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::RedstoneWire,
    properties: PropertySpec::REDSTONE_WIRE,
    collision: CollisionRule::Empty,
    loot: BlockLoot::Item {
      item: ItemKind::Redstone,
      min: 1,
      max: 1,
    },
    opacity: 0,
    light: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L2143][L2196][L1751][L1862] Repeater (R304): a flat diode with no
  // collision (APPROX: the spec names no diode shape). Delay 1 to 4 (L2198),
  // powered (`PropertySpec::REPEATER`). The spec gives no hardness for it
  // (L1751 lists it with no value), so hardness and resistance are 0
  // (APPROX).
  // Washed away as a flimsy block (L2266 names it, L1862 says "similar
  // flimsy blocks"; APPROX). Light 0 (APPROX: the spec gives no light). It
  // drops itself (APPROX: no drop rule), and it needs no tool (APPROX).
  BlockRow {
    kind: BlockKind::Repeater,
    name: "repeater",
    display_name: "Repeater",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Diode,
    properties: PropertySpec::REPEATER,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L2144][L2185][L1751][L1862] Comparator (R304): a flat diode, as the
  // Repeater, with the compare and subtract modes and its output power
  // (`PropertySpec::COMPARATOR`). The same APPROX values as the Repeater:
  // hardness and resistance 0, light 0, washed away, drops itself.
  BlockRow {
    kind: BlockKind::Comparator,
    name: "comparator",
    display_name: "Comparator",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Diode,
    properties: PropertySpec::COMPARATOR,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L2146][L2202][L1779][L2433][L1751] Daylight Detector (R306): a full
  // cube, as no shape is given (APPROX), mined with an axe (L1779, L2433)
  // and no tool required, as the Chest. APPROX: resistance 0.5, the
  // Target's value (L1751 gives no value for it). APPROX: light
  // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
  // 0 and opacity opaque (the spec gives neither), and a drop of itself
  // (no drop rule is given). Not flammable (L2036 names no detector). Its
  // output is read by redstone.rs and daylight.rs (R306), and its pictures
  // are the pack's top, side, and inverted top (texture_pack.rs).
  BlockRow {
    kind: BlockKind::DaylightDetector,
    name: "daylight_detector",
    display_name: "Daylight Detector",
    // CSV (textures/minecraft_mining_data.csv): hardness 0.2.
    hardness: 0.2,
    resistance: 0.5,
    mineable: Some(ToolKind::Axe),
    properties: PropertySpec::DAYLIGHT_DETECTOR,
    ..BlockRow::SOLID
  },
  // [L2252][L1782][L1444] Piston (R309): a full cube with six facings and
  // an extended state (`PropertySpec::PISTON`, L2256). APPROX: hardness and
  // resistance 1.5 (L1782 names the pickaxe and gives no value). Mined with
  // a pickaxe (L1782), which its drop needs (L1444). Its pictures are the
  // pack's top, side, and bottom files, by face (texture_pack.rs). No
  // recipe: the spec names none. GAPS (R309): the Moving Piston cell during
  // the 2 tick motion (L2258), the entity push and its 0.01 offset (L2258),
  // and the sounds (L2259, L6277). The move waits 2 ticks (L2258), then
  // happens at once (APPROX).
  BlockRow {
    kind: BlockKind::Piston,
    name: "piston",
    display_name: "Piston",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::Piston,
    properties: PropertySpec::PISTON,
    ..BlockRow::SOLID
  },
  // [L2256][L1782][L1444] Sticky Piston (R309): as the Piston, and it pulls
  // the block in front of its head back when it retracts (L2256). APPROX:
  // hardness and resistance 1.5, as the Piston. No recipe: the spec gives
  // none for either piston. Its front picture is the sticky top file, and
  // its other faces are the piston's (texture_pack.rs). GAPS: as the Piston.
  BlockRow {
    kind: BlockKind::StickyPiston,
    name: "sticky_piston",
    display_name: "Sticky Piston",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Pickaxe),
    requires_tool: true,
    model: BlockModel::Piston,
    properties: PropertySpec::PISTON,
    ..BlockRow::SOLID
  },
  // [L2265][L2258][L1535] Piston Head (R309): the arm of an extended piston,
  // a plate and a pole (`BlockModel::PistonHead`, APPROX: L2265 names it,
  // but gives no shape). Its type is `PistonType`, default or sticky
  // (L1535), and the sticky plate takes the sticky picture. APPROX: hardness
  // and resistance 1.5, no tool needed, and no drop. It is not an item (the
  // spec gives no way to get one), so it has no item stack. It is not a
  // cube, so it lets light through and carries no power (APPROX). GAPS
  // (R309): the falling block bounce on a head (L1992, crates/mobs) and the
  // head's break sound (L6277).
  BlockRow {
    kind: BlockKind::PistonHead,
    name: "piston_head",
    display_name: "Piston Head",
    hardness: 1.5,
    resistance: 1.5,
    mineable: Some(ToolKind::Pickaxe),
    model: BlockModel::PistonHead,
    properties: PropertySpec::PISTON_HEAD,
    opacity: 0,
    loot: BlockLoot::Nothing,
    flags: StateFlags::NONE,
    item_stack: None,
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L2216][L2217][L1751][L1565] Tripwire (R311): a thin string with no
  // collision, on the line between two Tripwire Hooks. APPROX: hardness and
  // resistance 0 (L1751 names the wire with no value), no tool, and opacity
  // 0 (it is not a cube). APPROX: light 0 and flags NONE. The Cutout layer,
  // as its picture is cut out (APPROX). The drop is one String (APPROX: the
  // spec names no drop). No block item: the string is placed by use between
  // two hooks (gap, R311; `World::link_tripwire` is the engine). Shears
  // disarm it rather than break it (L2217, R311). Gaps: the pack's alpha
  // bias for the string (tripwire.png.mcmeta) is not applied, and a broken
  // hook leaves its strings in place, inert (the spec names no rule).
  BlockRow {
    kind: BlockKind::Tripwire,
    name: "tripwire",
    display_name: "Tripwire",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Tripwire,
    properties: PropertySpec::TRIPWIRE,
    collision: CollisionRule::Empty,
    loot: BlockLoot::Item {
      item: ItemKind::String,
      min: 1,
      max: 1,
    },
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L2218][L1751][L1565][L1465] Tripwire Hook (R311): a small box on its
  // face, with no collision (APPROX). APPROX: hardness and resistance 0
  // (L1751 names the hook with no value), no tool, and opacity 0. It drops
  // itself (L1465). Its recipe is in `building_recipes.rs` (APPROX shape).
  // Its picture is the pack's tripwire_hook file, in the Cutout layer
  // (APPROX: the spec names no layer). Gap: the hook has no picture for its
  // powered state.
  BlockRow {
    kind: BlockKind::TripwireHook,
    name: "tripwire_hook",
    display_name: "Tripwire Hook",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::TripwireHook,
    properties: PropertySpec::TRIPWIRE_HOOK,
    collision: CollisionRule::Empty,
    opacity: 0,
    flags: StateFlags::NONE,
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
  use crate::{BlockModel, Content, PropertyKey};

  /// The row of `kind` in this table.
  fn row(kind: BlockKind) -> &'static BlockRow {
    TECHNICAL_AND_FLUIDS
      .iter()
      .find(|r| r.kind == kind)
      .expect("the table has a row for the kind")
  }

  #[test]
  fn r229_end_portal_frame_is_unbreakable_and_not_a_whole_cube() {
    let frame = row(BlockKind::EndPortalFrame);
    assert_eq!((frame.hardness, frame.resistance), (-1.0, 3600000.0));
    assert_eq!(frame.model, BlockModel::EndPortalFrame);
    assert_eq!(frame.loot, BlockLoot::Nothing);
    assert_eq!((frame.light, frame.opacity), (1, 0));
    assert!(!frame.flags.contains(StateFlags::FULL_CUBE), "R662");
  }

  #[test]
  fn r392_an_end_portal_is_unbreakable_light_15_and_passable() {
    let portal = row(BlockKind::EndPortal);
    assert_eq!((portal.hardness, portal.resistance), (-1.0, 3600000.0));
    assert_eq!(portal.model, BlockModel::EndPortal);
    assert_eq!(portal.loot, BlockLoot::Nothing);
    assert_eq!(portal.light, 15, "L1725");
    assert!(!portal.flags.contains(StateFlags::FULL_CUBE), "L166");
  }

  #[test]
  fn r311_the_tripwire_string_drops_string_and_has_no_item() {
    let wire = row(BlockKind::Tripwire);
    assert_eq!((wire.hardness, wire.resistance), (0.0, 0.0), "APPROX");
    assert_eq!(wire.model, BlockModel::Tripwire);
    assert_eq!(wire.collision, CollisionRule::Empty, "L1565");
    assert_eq!(wire.item_stack, None, "placed by use (gap)");
    assert_eq!(
      wire.loot,
      BlockLoot::Item {
        item: ItemKind::String,
        min: 1,
        max: 1,
      }
    );
  }

  #[test]
  fn r311_the_tripwire_hook_is_a_block_item_with_no_collision() {
    let hook = row(BlockKind::TripwireHook);
    assert_eq!(hook.model, BlockModel::TripwireHook);
    assert_eq!(hook.collision, CollisionRule::Empty, "L1565");
    assert_eq!(hook.loot, BlockLoot::Itself, "L1465");
    assert!(hook.item_stack.is_some(), "the hook is an item");
    assert_eq!(hook.render_layer, RenderLayer::Cutout);
  }

  #[test]
  fn r300_redstone_wire_is_a_flat_dust_with_no_collision_or_item() {
    let wire = row(BlockKind::RedstoneWire);
    assert_eq!((wire.hardness, wire.resistance), (0.0, 0.0), "APPROX");
    assert_eq!(wire.model, BlockModel::RedstoneWire);
    assert_eq!(wire.collision, CollisionRule::Empty, "L1565");
    assert_eq!(wire.opacity, 0);
    assert_eq!(wire.render_layer, RenderLayer::Cutout);
    assert_eq!(wire.item_stack, None, "the dust item does not place it");
    assert_eq!(
      wire.loot,
      BlockLoot::Item {
        item: ItemKind::Redstone,
        min: 1,
        max: 1,
      }
    );
  }

  #[test]
  fn r300_redstone_wire_starts_at_power_0_with_no_connections() {
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::RedstoneWire);
    assert_eq!(content.blocks.value(state, PropertyKey::Power), Some(0));
    for key in [
      PropertyKey::WireNorth,
      PropertyKey::WireEast,
      PropertyKey::WireSouth,
      PropertyKey::WireWest,
    ] {
      assert_eq!(content.blocks.value(state, key), Some(0), "{key:?}");
    }
  }

  #[test]
  fn r229_end_portal_frame_starts_with_an_empty_eye() {
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::EndPortalFrame);
    assert_eq!(content.blocks.value(state, PropertyKey::Eye), Some(0));
    assert_eq!(content.blocks.info(state).emission, 1);
  }

  #[test]
  fn r304_a_repeater_and_a_comparator_are_flat_diodes_with_no_collision() {
    for kind in [BlockKind::Repeater, BlockKind::Comparator] {
      let diode = row(kind);
      assert_eq!(diode.model, BlockModel::Diode, "{kind:?}");
      assert_eq!(diode.collision, CollisionRule::Empty, "{kind:?}");
      assert_eq!(diode.opacity, 0, "{kind:?}");
      assert_eq!(diode.light, 0, "{kind:?} (APPROX)");
      assert_eq!(diode.render_layer, RenderLayer::Cutout, "{kind:?}");
      assert_eq!(diode.item_stack, Some(64), "{kind:?} drops itself");
      assert_eq!(diode.loot, BlockLoot::Itself, "{kind:?}");
    }
  }

  #[test]
  fn r304_a_repeater_starts_on_setting_1_and_a_comparator_at_compare() {
    let content = Content::get();
    let rep = content.blocks.default_state(BlockKind::Repeater);
    assert_eq!(content.blocks.value(rep, PropertyKey::Delay), Some(1));
    assert_eq!(content.blocks.value(rep, PropertyKey::Powered), Some(0));
    let cmp = content.blocks.default_state(BlockKind::Comparator);
    let mode = PropertyKey::ComparatorMode;
    assert_eq!(content.blocks.value(cmp, mode), Some(0));
    assert_eq!(content.blocks.value(cmp, PropertyKey::Power), Some(0));
  }

  #[test]
  fn r306_a_daylight_detector_is_an_axe_cube_that_starts_uninverted() {
    let content = Content::get();
    let det = row(BlockKind::DaylightDetector);
    assert_eq!(det.model, BlockModel::Cube, "APPROX: no shape (R306)");
    assert_eq!(det.mineable, Some(ToolKind::Axe), "L1779, L2433");
    assert!(!det.requires_tool, "no tool required (as the Chest)");
    assert_eq!(det.flammability, None, "not in the L2036 table");
    assert_eq!(det.loot, BlockLoot::Itself, "APPROX: drops itself");
    let state = content.blocks.default_state(BlockKind::DaylightDetector);
    assert_eq!(content.blocks.value(state, PropertyKey::Power), Some(0));
    let inv = PropertyKey::Inverted;
    assert_eq!(content.blocks.value(state, inv), Some(0));
  }

  #[test]
  fn r309_a_piston_is_a_pickaxe_cube_that_starts_retracted_and_north() {
    let content = Content::get();
    let piston = row(BlockKind::Piston);
    assert_eq!(piston.model, BlockModel::Piston);
    assert_eq!(piston.mineable, Some(ToolKind::Pickaxe), "L1782");
    assert!(piston.requires_tool, "L1444");
    assert_eq!(piston.hardness, 1.5, "APPROX (R309)");
    let state = content.blocks.default_state(BlockKind::Piston);
    let ext = PropertyKey::Extended;
    assert_eq!(content.blocks.value(state, ext), Some(0));
    let facing = content.blocks.value(state, PropertyKey::Facing);
    assert_eq!(facing, Some(2), "north (APPROX, R234)");
    let flags = content.blocks.info(state).flags;
    assert!(flags.contains(StateFlags::FULL_CUBE));
  }

  #[test]
  fn r309_a_sticky_piston_is_a_piston_row_of_its_own() {
    let content = Content::get();
    let sticky = row(BlockKind::StickyPiston);
    assert_eq!(sticky.model, BlockModel::Piston);
    assert_eq!(sticky.name, "sticky_piston");
    assert_eq!(sticky.properties, PropertySpec::PISTON);
    let state = content.blocks.default_state(BlockKind::StickyPiston);
    assert_eq!(content.blocks.value(state, PropertyKey::Extended), Some(0));
  }

  #[test]
  fn r309_a_piston_head_has_no_item_and_drops_nothing() {
    let content = Content::get();
    let head = row(BlockKind::PistonHead);
    assert_eq!(head.item_stack, None, "the spec gives no way to get one");
    assert_eq!(head.loot, BlockLoot::Nothing);
    assert_eq!(head.model, BlockModel::PistonHead);
    assert_eq!(head.opacity, 0, "not a cube, so it lets light through");
    let state = content.blocks.default_state(BlockKind::PistonHead);
    let ty = PropertyKey::PistonType;
    assert_eq!(content.blocks.value(state, ty), Some(0), "default type");
    let flags = content.blocks.info(state).flags;
    assert!(!flags.contains(StateFlags::FULL_CUBE));
  }
}
