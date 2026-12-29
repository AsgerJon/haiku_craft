//! Spec 4.4.11 (L1722-L1737): expected rows 18.
//!
//! Kinds: Torch (light 14, `Torch`), WallTorch (light 14, `WallTorch`,
//! `PropertySpec::HORIZONTAL_FACING`, no item), Lantern (light 15,
//! `PropertySpec::LANTERN`, 3.5 / 3.5 (L1716)); SoulTorch, SoulWallTorch,
//! and SoulLantern (light 10 (L1730)); CopperTorch and CopperWallTorch
//! (light 14 (L1726)); `CopperLantern(s)` for the 4 `CopperStage`s (light
//! 15 (L1725)); Glowstone, SeaLantern, and the three Froglights (light
//! 15 (L1725), hardness APPROX), and the Redstone Lamp (`PropertySpec::LIT`,
//! light 15 while lit, R233). RedstoneTorch and RedstoneWallTorch
//! (`PropertySpec::REDSTONE_TORCH` and `REDSTONE_WALL_TORCH`, light 7 while
//! lit, on by default, L1731 and L2180, R303). Jack o'Lantern lives in
//! plants_and_crops.rs, Fire in technical_and_fluids.rs; Soul Fire has no
//! row (R81).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CopperStage, FortuneRule, ItemKind,
  PropertySpec, RenderLayer, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The light-emitting blocks of Spec 4.4.11 that have a variant.
pub(crate) const LIGHTING: &[BlockRow] = &[
  // [L1726] Torch: light 14; washed away by fluids (L1862).
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Torch,
    name: "torch",
    display_name: "Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1726] Wall Torch: light 14; the Torch item places it, no item.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer; it drops
  // the Torch item.
  BlockRow {
    kind: BlockKind::WallTorch,
    name: "wall_torch",
    display_name: "Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Torch),
      min: 1,
      max: 1,
    },
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1716][L1725] Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::Lantern,
    name: "lantern",
    display_name: "Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1730] Soul Torch: light 10; washed away by fluids (L1862).
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::SoulTorch,
    name: "soul_torch",
    display_name: "Soul Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 10,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1730] Soul Wall Torch: light 10; the Soul Torch item places
  // item places it. APPROX: hardness 0, resistance 0, opacity 0,
  // Cutout layer; it drops its torch item.
  BlockRow {
    kind: BlockKind::SoulWallTorch,
    name: "soul_wall_torch",
    display_name: "Soul Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::SoulTorch),
      min: 1,
      max: 1,
    },
    light: 10,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1716][L1730] Soul Lantern 3.5 / 3.5, any tool; light 10.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::SoulLantern,
    name: "soul_lantern",
    display_name: "Soul Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::LANTERN,
    light: 10,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1718][L1726] Copper Torch: light 14; it does not weather.
  // APPROX: hardness 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperTorch,
    name: "copper_torch",
    display_name: "Copper Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1718][L1726] Copper Wall Torch: light 14; the Copper Torch
  // item places it. APPROX: hardness 0, resistance 0, opacity 0,
  // Cutout layer; it drops its torch item.
  BlockRow {
    kind: BlockKind::CopperWallTorch,
    name: "copper_wall_torch",
    display_name: "Copper Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::HORIZONTAL_FACING,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::CopperTorch),
      min: 1,
      max: 1,
    },
    light: 14,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Unaffected),
    name: "copper_lantern",
    display_name: "Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::COPPER_LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Exposed Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Exposed),
    name: "exposed_copper_lantern",
    display_name: "Exposed Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::COPPER_LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Weathered Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Weathered),
    name: "weathered_copper_lantern",
    display_name: "Weathered Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::COPPER_LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1718][L1725] Oxidized Copper Lantern 3.5 / 3.5, any tool; light 15.
  // APPROX name (stage word added).
  // APPROX: opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::CopperLantern(CopperStage::Oxidized),
    name: "oxidized_copper_lantern",
    display_name: "Oxidized Copper Lantern",
    hardness: 3.5,
    resistance: 3.5,
    model: BlockModel::Lantern,
    properties: PropertySpec::COPPER_LANTERN,
    light: 15,
    opacity: 0,
    flags: StateFlags::NONE,
    render_layer: RenderLayer::Cutout,
    // CSV (textures/minecraft_mining_data.csv): tool pickaxe.
    mineable: Some(ToolKind::Pickaxe),
    // CSV (textures/minecraft_mining_data.csv): min_tier any.
    requires_tool: true,
    ..BlockRow::SOLID
  },
  // [L1725] Glowstone: light 15. APPROX: hardness 0.3 and resistance
  // 0.3 (no value given), any tool. It drops 2 to 4 dust, and Fortune
  // raises the chance of more without ever passing 4, the dust it is made
  // of (the owner's second report of 28 December, issue 4; R674).
  BlockRow {
    kind: BlockKind::Glowstone,
    name: "glowstone",
    display_name: "Glowstone",
    hardness: 0.3,
    resistance: 0.3,
    light: 15,
    loot: BlockLoot::Item {
      item: ItemKind::GlowstoneDust,
      min: 2,
      max: 4,
    },
    fortune: FortuneRule::Adds { most: Some(4) },
    ..BlockRow::SOLID
  },
  // [L1725] Sea Lantern: light 15. APPROX: hardness 0.3 and resistance
  // 0.3 (no value given), any tool. It breaks into Prismarine Crystals, as
  // Glowstone does into dust, and only Silk Touch lifts it whole (the
  // owner's report names it, R675). APPROX: 2 to 3 crystals, a figure of
  // our own: about half of the 5 it is made of (L2841).
  BlockRow {
    kind: BlockKind::SeaLantern,
    name: "sea_lantern",
    display_name: "Sea Lantern",
    hardness: 0.3,
    resistance: 0.3,
    light: 15,
    loot: BlockLoot::Item {
      item: ItemKind::PrismarineCrystals,
      min: 2,
      max: 3,
    },
    ..BlockRow::SOLID
  },
  // [L1725] Ochre Froglight: light 15. APPROX: hardness 0.3 and
  // resistance 0.3 (no value given), any tool, drops itself. The pack
  // has no bottom file, so the bottom draws the procedural tile.
  BlockRow {
    kind: BlockKind::OchreFroglight,
    name: "ochre_froglight",
    display_name: "Ochre Froglight",
    hardness: 0.3,
    resistance: 0.3,
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1725] Verdant Froglight: light 15. APPROX: hardness 0.3 and
  // resistance 0.3 (no value given), any tool, drops itself. The pack
  // has no bottom file, so the bottom draws the procedural tile.
  BlockRow {
    kind: BlockKind::VerdantFroglight,
    name: "verdant_froglight",
    display_name: "Verdant Froglight",
    hardness: 0.3,
    resistance: 0.3,
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1725] Pearlescent Froglight: light 15. APPROX: hardness 0.3 and
  // resistance 0.3 (no value given), any tool, drops itself. The pack
  // has no bottom file, so the bottom draws the procedural tile.
  BlockRow {
    kind: BlockKind::PearlescentFroglight,
    name: "pearlescent_froglight",
    display_name: "Pearlescent Froglight",
    hardness: 0.3,
    resistance: 0.3,
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1725][L1737][L2161] Redstone Lamp: light 15 while lit, 0 unlit (the
  // `Lit` state, as the lit redstone ores of L1638). APPROX: hardness 0.3
  // and resistance 0.3 (no value given), any tool, drops itself (no drop
  // rule given), as the other light blocks of L1725. Its redstone switching
  // (L2161) is built in `consumers.rs` (R305): on at once, off 4 ticks after
  // its power is lost. Its lit texture is drawn on every face.
  BlockRow {
    kind: BlockKind::RedstoneLamp,
    name: "redstone_lamp",
    display_name: "Redstone Lamp",
    hardness: 0.3,
    resistance: 0.3,
    properties: PropertySpec::LIT,
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1731][L2180] Redstone Torch: light 7 while lit (Lit 0 gives no light,
  // as the lamp). On by default; its power and burnout are in the world
  // (R303). APPROX: hardness 0, resistance 0, opacity 0, Cutout layer. It is
  // washed away by fluids (L1862).
  BlockRow {
    kind: BlockKind::RedstoneTorch,
    name: "redstone_torch",
    display_name: "Redstone Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Torch,
    properties: PropertySpec::REDSTONE_TORCH,
    light: 7,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    ..BlockRow::SOLID
  },
  // [L1731][L2183] Redstone Wall Torch: light 7 while lit; the Redstone
  // Torch item places it, and it drops that item (R303). APPROX: hardness
  // 0, resistance 0, opacity 0, Cutout layer.
  BlockRow {
    kind: BlockKind::RedstoneWallTorch,
    name: "redstone_wall_torch",
    display_name: "Redstone Wall Torch",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::WallTorch,
    properties: PropertySpec::REDSTONE_WALL_TORCH,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::RedstoneTorch),
      min: 1,
      max: 1,
    },
    light: 7,
    opacity: 0,
    flags: StateFlags::WASHABLE,
    render_layer: RenderLayer::Cutout,
    item_stack: None,
    ..BlockRow::SOLID
  },
  // [L1725][L1759][L1780] Shroomlight 1 / 1, hoe (L1780); light 15.
  // NOT IMPLEMENTED: slow sliding (L3804), a separate mechanic.
  BlockRow {
    kind: BlockKind::Shroomlight,
    name: "shroomlight",
    display_name: "Shroomlight",
    hardness: 1.0,
    resistance: 1.0,
    mineable: Some(ToolKind::Hoe),
    light: 15,
    ..BlockRow::SOLID
  },
  // [L1726][L1564] End Rod: light 14 (L1726), six facings through the
  // lightning rod's ROD property, a slim rod (L1564). Hardness and
  // resistance 0 are APPROX (the spec gives none); no tool is required.
  BlockRow {
    kind: BlockKind::EndRod,
    name: "end_rod",
    display_name: "End Rod",
    hardness: 0.0,
    resistance: 0.0,
    model: BlockModel::Rod,
    properties: PropertySpec::ROD,
    light: 14,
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
  use crate::{BlockKind, BlockLoot, Content, ItemKind, PropertyKey};

  #[test]
  fn r233_redstone_lamp_gives_light_15_only_while_lit() {
    let content = Content::get();
    let off = content.blocks.default_state(BlockKind::RedstoneLamp);
    assert_eq!(content.blocks.value(off, PropertyKey::Lit), Some(0));
    assert_eq!(content.blocks.info(off).emission, 0);
    let on = content.blocks.with_value(off, PropertyKey::Lit, 1);
    assert_eq!(content.blocks.info(on).emission, 15);
  }

  #[test]
  fn r303_a_redstone_torch_is_lit_by_default_and_gives_7_while_lit() {
    let content = Content::get();
    for kind in [BlockKind::RedstoneTorch, BlockKind::RedstoneWallTorch] {
      let lit = content.blocks.default_state(kind);
      assert_eq!(content.blocks.value(lit, PropertyKey::Lit), Some(1));
      assert_eq!(content.blocks.info(lit).emission, 7, "{kind:?} lit");
      let unlit = content.blocks.with_value(lit, PropertyKey::Lit, 0);
      assert_eq!(content.blocks.info(unlit).emission, 0, "{kind:?} unlit");
    }
  }

  #[test]
  fn r303_a_redstone_wall_torch_drops_the_redstone_torch_item() {
    let content = Content::get();
    let def = content
      .blocks
      .def(content.blocks.id(BlockKind::RedstoneWallTorch));
    let want = BlockLoot::Item {
      item: ItemKind::Block(BlockKind::RedstoneTorch),
      min: 1,
      max: 1,
    };
    assert_eq!(def.loot, want);
    assert!(def.item_stack.is_none(), "the torch item places it");
  }
}
