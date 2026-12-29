//! Spec 4.4.5 (L1642-L1671), 6.1.2 (L2366), 4.6.2 (L1788), 4.1.5
//! (L1496): expected rows 52.
//!
//! Kinds: for each of the 13 `WoodType`s, a standing `WoodSign` and a
//! `WoodWallSign` (L1667), and a ceiling `WoodHangingSign` and a
//! `WoodWallHangingSign` (L1667). Bamboo, Crimson, and Warped take the same
//! four forms (L1650, L1788). The wall forms have no item of their own and
//! drop the item of their standing or ceiling form (L1475; R374).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability, ItemKind,
  PropertySpec, RenderLayer, StateFlags, ToolKind, WoodType,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Stack size of a standing or hanging sign item (L2366).
const SIGN_STACK: u8 = 16;

/// Shared sign rule (L1667, L1779, L1496): 1 / 1 hardness and resistance,
/// mined with an axe (L1779, L2433), and ignited by lava like its wood
/// (L1496). APPROX: the spec names no flags for signs, so the row sets no
/// solid, conductor, or washed-away flag (L1862). The one flag says that it
/// has a block entity, which holds its text, so that the world tells when a
/// sign is gone and the next one in its cell begins without the text and
/// the glow of the last (R668). The Cutout layer is
/// APPROX, as the picture has cut-out parts (R374). Opacity 0 is APPROX, as
/// a sign's board is not a cube.
const SIGN_WOOD: BlockRow = BlockRow {
  hardness: 1.0,
  resistance: 1.0,
  mineable: Some(ToolKind::Axe),
  ignited_by_lava: true,
  collision: CollisionRule::Empty,
  opacity: 0,
  flags: StateFlags::HAS_BLOCK_ENTITY,
  render_layer: RenderLayer::Cutout,
  ..BlockRow::SOLID
};

/// Standing sign template (R374, L1667): a board on a post, with the
/// `SIGN` schema (rotation and water), and the item stacked to 16 (L2366).
/// Its collision is none (L1667), and its outline is the post and board.
const SIGN_STANDING: BlockRow = BlockRow {
  model: BlockModel::StandingSign,
  properties: PropertySpec::SIGN,
  item_stack: Some(SIGN_STACK),
  ..SIGN_WOOD
};

/// Wall sign template (R374, L1667): a board against the wall behind its
/// facing, with the `WALL_SIGN` schema. It has no item of its own (R374).
const SIGN_WALL: BlockRow = BlockRow {
  model: BlockModel::WallSign,
  properties: PropertySpec::WALL_SIGN,
  item_stack: None,
  ..SIGN_WOOD
};

/// Ceiling hanging sign template (R374, L1667): a board hung from the
/// ceiling, with the `HANGING_SIGN` schema (attached and water), and the
/// item stacked to 16 (L2366).
const SIGN_HANGING: BlockRow = BlockRow {
  model: BlockModel::HangingSign,
  properties: PropertySpec::HANGING_SIGN,
  item_stack: Some(SIGN_STACK),
  ..SIGN_WOOD
};

/// Wall hanging sign template (R374, L1667): a board against the wall, with
/// the `WALL_SIGN` schema. It has no item of its own (R374).
const SIGN_WALL_HANGING: BlockRow = BlockRow {
  model: BlockModel::WallHangingSign,
  properties: PropertySpec::WALL_SIGN,
  item_stack: None,
  ..SIGN_WOOD
};

/// The standing and wall signs and the hanging signs of every wood (L1650,
/// L1667; R374), in `WoodType::ALL` order, the four forms of each wood
/// together.
pub(crate) const SIGN_ROWS: &[BlockRow] = &[

  // [L1650] Oak: the four sign forms (R374).
  // [L1650][L1667] Oak Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Oak),
    name: "oak_sign",
    display_name: "Oak Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Oak Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Oak),
    name: "oak_wall_sign",
    display_name: "Oak Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Oak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Oak Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Oak),
    name: "oak_hanging_sign",
    display_name: "Oak Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Oak Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Oak),
    name: "oak_wall_hanging_sign",
    display_name: "Oak Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Oak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Spruce: the four sign forms (R374).
  // [L1650][L1667] Spruce Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Spruce),
    name: "spruce_sign",
    display_name: "Spruce Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Spruce Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Spruce),
    name: "spruce_wall_sign",
    display_name: "Spruce Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Spruce)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Spruce Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Spruce),
    name: "spruce_hanging_sign",
    display_name: "Spruce Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Spruce Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Spruce),
    name: "spruce_wall_hanging_sign",
    display_name: "Spruce Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Spruce)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Birch: the four sign forms (R374).
  // [L1650][L1667] Birch Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Birch),
    name: "birch_sign",
    display_name: "Birch Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Birch Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Birch),
    name: "birch_wall_sign",
    display_name: "Birch Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Birch)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Birch Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Birch),
    name: "birch_hanging_sign",
    display_name: "Birch Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Birch Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Birch),
    name: "birch_wall_hanging_sign",
    display_name: "Birch Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Birch)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Jungle: the four sign forms (R374).
  // [L1650][L1667] Jungle Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Jungle),
    name: "jungle_sign",
    display_name: "Jungle Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Jungle Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Jungle),
    name: "jungle_wall_sign",
    display_name: "Jungle Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Jungle)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Jungle Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Jungle),
    name: "jungle_hanging_sign",
    display_name: "Jungle Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Jungle Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Jungle),
    name: "jungle_wall_hanging_sign",
    display_name: "Jungle Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Jungle)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Acacia: the four sign forms (R374).
  // [L1650][L1667] Acacia Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Acacia),
    name: "acacia_sign",
    display_name: "Acacia Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Acacia Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Acacia),
    name: "acacia_wall_sign",
    display_name: "Acacia Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Acacia)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Acacia Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Acacia),
    name: "acacia_hanging_sign",
    display_name: "Acacia Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Acacia Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Acacia),
    name: "acacia_wall_hanging_sign",
    display_name: "Acacia Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Acacia)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Cherry: the four sign forms (R374).
  // [L1650][L1667] Cherry Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Cherry),
    name: "cherry_sign",
    display_name: "Cherry Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Cherry Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Cherry),
    name: "cherry_wall_sign",
    display_name: "Cherry Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Cherry)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Cherry Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Cherry),
    name: "cherry_hanging_sign",
    display_name: "Cherry Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Cherry Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Cherry),
    name: "cherry_wall_hanging_sign",
    display_name: "Cherry Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Cherry)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Dark Oak: the four sign forms (R374).
  // [L1650][L1667] Dark Oak Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::DarkOak),
    name: "dark_oak_sign",
    display_name: "Dark Oak Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Dark Oak Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::DarkOak),
    name: "dark_oak_wall_sign",
    display_name: "Dark Oak Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::DarkOak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Dark Oak Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::DarkOak),
    name: "dark_oak_hanging_sign",
    display_name: "Dark Oak Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Dark Oak Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::DarkOak),
    name: "dark_oak_wall_hanging_sign",
    display_name: "Dark Oak Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::DarkOak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Pale Oak: the four sign forms (R374).
  // [L1650][L1667] Pale Oak Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::PaleOak),
    name: "pale_oak_sign",
    display_name: "Pale Oak Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Pale Oak Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::PaleOak),
    name: "pale_oak_wall_sign",
    display_name: "Pale Oak Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::PaleOak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Pale Oak Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::PaleOak),
    name: "pale_oak_hanging_sign",
    display_name: "Pale Oak Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Pale Oak Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::PaleOak),
    name: "pale_oak_wall_hanging_sign",
    display_name: "Pale Oak Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::PaleOak)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Mangrove: the four sign forms (R374).
  // [L1650][L1667] Mangrove Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Mangrove),
    name: "mangrove_sign",
    display_name: "Mangrove Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Mangrove Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Mangrove),
    name: "mangrove_wall_sign",
    display_name: "Mangrove Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Mangrove)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Mangrove Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Mangrove),
    name: "mangrove_hanging_sign",
    display_name: "Mangrove Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Mangrove Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Mangrove),
    name: "mangrove_wall_hanging_sign",
    display_name: "Mangrove Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Mangrove)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Poplar: the four sign forms (R374).
  // [L1650][L1667] Poplar Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Poplar),
    name: "poplar_sign",
    display_name: "Poplar Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Poplar Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Poplar),
    name: "poplar_wall_sign",
    display_name: "Poplar Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Poplar)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Poplar Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Poplar),
    name: "poplar_hanging_sign",
    display_name: "Poplar Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Poplar Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Poplar),
    name: "poplar_wall_hanging_sign",
    display_name: "Poplar Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Poplar)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Bamboo: the four sign forms (R374).
  // [L1650][L1667] Bamboo Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Bamboo),
    name: "bamboo_sign",
    display_name: "Bamboo Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_STANDING
  },
  // [L1650][L1667] Bamboo Wall Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Bamboo),
    name: "bamboo_wall_sign",
    display_name: "Bamboo Wall Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Bamboo)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Bamboo Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Bamboo),
    name: "bamboo_hanging_sign",
    display_name: "Bamboo Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    ..SIGN_HANGING
  },
  // [L1650][L1667] Bamboo Wall Hanging Sign 1 / 1 (R374).
  // Flammable like its planks (APPROX: L1667 says fires apply).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Bamboo),
    name: "bamboo_wall_hanging_sign",
    display_name: "Bamboo Wall Hanging Sign",
    flammability: Some(Flammability::PLANKS),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Bamboo)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Crimson: the four sign forms (R374).
  // [L1650][L1667] Crimson Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Crimson),
    name: "crimson_sign",
    display_name: "Crimson Sign",
    ignited_by_lava: false,
    ..SIGN_STANDING
  },
  // [L1650][L1667] Crimson Wall Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Crimson),
    name: "crimson_wall_sign",
    display_name: "Crimson Wall Sign",
    ignited_by_lava: false,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Crimson)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Crimson Hanging Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Crimson),
    name: "crimson_hanging_sign",
    display_name: "Crimson Hanging Sign",
    ignited_by_lava: false,
    ..SIGN_HANGING
  },
  // [L1650][L1667] Crimson Wall Hanging Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Crimson),
    name: "crimson_wall_hanging_sign",
    display_name: "Crimson Wall Hanging Sign",
    ignited_by_lava: false,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Crimson)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
  },
  // [L1650] Warped: the four sign forms (R374).
  // [L1650][L1667] Warped Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodSign(WoodType::Warped),
    name: "warped_sign",
    display_name: "Warped Sign",
    ignited_by_lava: false,
    ..SIGN_STANDING
  },
  // [L1650][L1667] Warped Wall Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodWallSign(WoodType::Warped),
    name: "warped_wall_sign",
    display_name: "Warped Wall Sign",
    ignited_by_lava: false,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodSign(WoodType::Warped)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL
  },
  // [L1650][L1667] Warped Hanging Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodHangingSign(WoodType::Warped),
    name: "warped_hanging_sign",
    display_name: "Warped Hanging Sign",
    ignited_by_lava: false,
    ..SIGN_HANGING
  },
  // [L1650][L1667] Warped Wall Hanging Sign 1 / 1 (R374).
  // Not flammable (L1496, L1651), and not ignited by lava (APPROX).
  BlockRow {
    kind: BlockKind::WoodWallHangingSign(WoodType::Warped),
    name: "warped_wall_hanging_sign",
    display_name: "Warped Wall Hanging Sign",
    ignited_by_lava: false,
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Warped)),
      min: 1,
      max: 1,
    },
    ..SIGN_WALL_HANGING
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
  use crate::{
    BlockKind, BlockLoot, BlockModel, CollisionRule, Flammability,
    ItemKind, PropertySpec, WoodType,
  };

  use super::SIGN_ROWS;

  #[test]
  fn r374_every_wood_has_one_row_per_sign_form() {
    for wood in WoodType::ALL {
      let forms = [
        (BlockKind::WoodSign(wood), BlockModel::StandingSign),
        (BlockKind::WoodWallSign(wood), BlockModel::WallSign),
        (BlockKind::WoodHangingSign(wood), BlockModel::HangingSign),
        (
          BlockKind::WoodWallHangingSign(wood),
          BlockModel::WallHangingSign,
        ),
      ];
      for (kind, model) in forms {
        let rows: Vec<_> =
          SIGN_ROWS.iter().filter(|r| r.kind == kind).collect();
        assert_eq!(rows.len(), 1, "{kind:?} has one row");
        assert_eq!(rows[0].model, model, "L1667");
        let (hard, res) = (rows[0].hardness, rows[0].resistance);
        assert_eq!((hard, res), (1.0, 1.0), "L1667");
      }
    }
    assert_eq!(SIGN_ROWS.len(), 52, "13 woods, 4 forms (L1788)");
  }

  #[test]
  fn r374_the_standing_and_wall_signs_read_their_schemas() {
    let standing = SIGN_ROWS
      .iter()
      .find(|r| r.kind == BlockKind::WoodSign(WoodType::Oak))
      .expect("oak sign");
    assert_eq!(standing.properties, PropertySpec::SIGN, "L1667");
    let wall = SIGN_ROWS
      .iter()
      .find(|r| r.kind == BlockKind::WoodWallSign(WoodType::Oak))
      .expect("oak wall sign");
    assert_eq!(wall.properties, PropertySpec::WALL_SIGN, "L1667");
  }

  #[test]
  fn r374_no_sign_has_collision_and_each_row_validates() {
    for row in SIGN_ROWS {
      row.validate();
      assert_eq!(row.collision, CollisionRule::Empty, "L1667");
    }
  }

  #[test]
  fn r374_standing_and_hanging_items_stack_to_16() {
    for row in SIGN_ROWS {
      let standing = matches!(
        row.kind,
        BlockKind::WoodSign(_) | BlockKind::WoodHangingSign(_)
      );
      let want = if standing { Some(16) } else { None };
      assert_eq!(row.item_stack, want, "{:?} (L2366)", row.kind);
    }
  }

  #[test]
  fn r374_a_wall_form_drops_the_item_of_its_standing_form() {
    let wall = SIGN_ROWS
      .iter()
      .find(|r| r.kind == BlockKind::WoodWallSign(WoodType::Birch))
      .expect("birch wall sign");
    assert_eq!(
      wall.loot,
      BlockLoot::Item {
        item: ItemKind::Block(BlockKind::WoodSign(WoodType::Birch)),
        min: 1,
        max: 1,
      },
      "L1475 (R374)"
    );
    let hung = SIGN_ROWS
      .iter()
      .find(|r| r.kind == BlockKind::WoodWallHangingSign(WoodType::Birch))
      .expect("birch wall hanging sign");
    assert_eq!(
      hung.loot,
      BlockLoot::Item {
        item: ItemKind::Block(BlockKind::WoodHangingSign(WoodType::Birch)),
        min: 1,
        max: 1,
      },
      "L1475 (R374)"
    );
  }

  #[test]
  fn r374_the_tree_and_bamboo_signs_burn_and_the_fungus_signs_do_not() {
    for row in SIGN_ROWS {
      let fungus = matches!(
        row.kind,
        BlockKind::WoodSign(WoodType::Crimson | WoodType::Warped)
          | BlockKind::WoodWallSign(WoodType::Crimson | WoodType::Warped)
          | BlockKind::WoodHangingSign(WoodType::Crimson | WoodType::Warped)
          | BlockKind::WoodWallHangingSign(
            WoodType::Crimson | WoodType::Warped
          )
      );
      if fungus {
        assert_eq!(row.flammability, None, "L1651");
        assert!(!row.ignited_by_lava, "L1496 (APPROX)");
      } else {
        assert_eq!(row.flammability, Some(Flammability::PLANKS), "L1482");
        assert!(row.ignited_by_lava, "L1496");
      }
    }
  }
}

