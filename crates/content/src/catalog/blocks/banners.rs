//! Banners (Spec 4.4.5 (L1650), 4.4.9 (L1710), 6.10.1 (L2737 to
//! L2742), 6.1.2 (L2366), 4.1.5 (L1487, L1496)): expected rows 32.
//!
//! Kinds: for each of the 16 `DyeColor`s, a standing `Banner(c)` and a
//! `WallBanner(c)` (L1788, L1710). The standing form is the banner item:
//! it stacks to 16 (L2366). The wall form has no item of its own and drops
//! the standing one (L1475; R375). The layers of a placed banner are its
//! block entity, and a banner without a layer has none (R652).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CollisionRule, DyeColor, Flammability,
  ItemKind, PropertySpec, RenderLayer, StateFlags, ToolKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Stack size of a standing banner item (L2366).
const BANNER_STACK: u8 = 16;

/// Shared banner rule (L1710, L1779, L1496): 1 / 1 hardness and resistance
/// (L1710), mined with an axe (L1779, L2433), and ignited by lava (L1496).
/// APPROX: L1496 names wool and "similar" blocks, and a banner is wool-made
/// (L2835), so lava ignition is ours. APPROX: the spec names no collision,
/// so the row has none, as the sign's does (`CollisionRule::Empty`). APPROX:
/// the Cutout layer and opacity 0, as the board is not a cube (R375). L1862
/// names no banner for washing, and L1512 names no banner for waterlogging,
/// so the banner takes no water. The one flag says that it may have a block
/// entity, which holds its layers, so that the world tells when one is gone
/// (R652).
const BANNER_SHARED: BlockRow = BlockRow {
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

/// Standing banner template (R375, L1520, L1710): a board on a post, with
/// the `BANNER` schema (rotation 0 to 15, L1520), and the item stacked to
/// 16 (L2366). Every banner row takes the wool pair of flammability (APPROX:
/// L1710 says flammable with no pair, and L1487 gives wool 30 / 60).
const BANNER_STANDING: BlockRow = BlockRow {
  model: BlockModel::StandingBanner,
  properties: PropertySpec::BANNER,
  item_stack: Some(BANNER_STACK),
  ..BANNER_SHARED
};

/// Wall banner template (R375, L1710): a board against the wall behind its
/// facing, with the `WALL_BANNER` schema. It has no item of its own (R375).
const BANNER_WALL: BlockRow = BlockRow {
  model: BlockModel::WallBanner,
  properties: PropertySpec::WALL_BANNER,
  item_stack: None,
  ..BANNER_SHARED
};

/// The standing and wall banners of the 16 dye colours (L1710, L2737;
/// R375), in `DyeColor::ALL` order, the two forms of each colour together.
pub(crate) const BANNER_ROWS: &[BlockRow] = &[

  // [L1710][L1520] White Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::White),
    name: "white_banner",
    display_name: "White Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] White Wall Banner: drops the White Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::White),
    name: "white_wall_banner",
    display_name: "White Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::White)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Orange Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Orange),
    name: "orange_banner",
    display_name: "Orange Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Orange Wall Banner: drops the Orange Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Orange),
    name: "orange_wall_banner",
    display_name: "Orange Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Orange)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Magenta Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Magenta),
    name: "magenta_banner",
    display_name: "Magenta Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Magenta Wall Banner: drops the Magenta Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Magenta),
    name: "magenta_wall_banner",
    display_name: "Magenta Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Magenta)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Light Blue Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::LightBlue),
    name: "light_blue_banner",
    display_name: "Light Blue Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Light Blue Wall Banner: drops the Light Blue Banner.
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::LightBlue),
    name: "light_blue_wall_banner",
    display_name: "Light Blue Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::LightBlue)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Yellow Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Yellow),
    name: "yellow_banner",
    display_name: "Yellow Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Yellow Wall Banner: drops the Yellow Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Yellow),
    name: "yellow_wall_banner",
    display_name: "Yellow Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Yellow)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Lime Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Lime),
    name: "lime_banner",
    display_name: "Lime Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Lime Wall Banner: drops the Lime Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Lime),
    name: "lime_wall_banner",
    display_name: "Lime Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Lime)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Pink Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Pink),
    name: "pink_banner",
    display_name: "Pink Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Pink Wall Banner: drops the Pink Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Pink),
    name: "pink_wall_banner",
    display_name: "Pink Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Pink)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Gray Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Gray),
    name: "gray_banner",
    display_name: "Gray Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Gray Wall Banner: drops the Gray Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Gray),
    name: "gray_wall_banner",
    display_name: "Gray Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Gray)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Light Gray Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::LightGray),
    name: "light_gray_banner",
    display_name: "Light Gray Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Light Gray Wall Banner: drops the Light Gray Banner.
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::LightGray),
    name: "light_gray_wall_banner",
    display_name: "Light Gray Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::LightGray)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Cyan Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Cyan),
    name: "cyan_banner",
    display_name: "Cyan Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Cyan Wall Banner: drops the Cyan Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Cyan),
    name: "cyan_wall_banner",
    display_name: "Cyan Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Cyan)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Purple Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Purple),
    name: "purple_banner",
    display_name: "Purple Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Purple Wall Banner: drops the Purple Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Purple),
    name: "purple_wall_banner",
    display_name: "Purple Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Purple)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Blue Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Blue),
    name: "blue_banner",
    display_name: "Blue Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Blue Wall Banner: drops the Blue Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Blue),
    name: "blue_wall_banner",
    display_name: "Blue Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Blue)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Brown Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Brown),
    name: "brown_banner",
    display_name: "Brown Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Brown Wall Banner: drops the Brown Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Brown),
    name: "brown_wall_banner",
    display_name: "Brown Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Brown)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Green Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Green),
    name: "green_banner",
    display_name: "Green Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Green Wall Banner: drops the Green Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Green),
    name: "green_wall_banner",
    display_name: "Green Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Green)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Red Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Red),
    name: "red_banner",
    display_name: "Red Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Red Wall Banner: drops the Red Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Red),
    name: "red_wall_banner",
    display_name: "Red Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Red)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
  },
  // [L1710][L1520] Black Banner, standing (R375).
  BlockRow {
    kind: BlockKind::Banner(DyeColor::Black),
    name: "black_banner",
    display_name: "Black Banner",
    flammability: Some(Flammability::LEAVES),
    ..BANNER_STANDING
  },
  // [L1710][L1475] Black Wall Banner: drops the Black Banner (R375).
  BlockRow {
    kind: BlockKind::WallBanner(DyeColor::Black),
    name: "black_wall_banner",
    display_name: "Black Wall Banner",
    flammability: Some(Flammability::LEAVES),
    loot: BlockLoot::Item {
      item: ItemKind::Block(BlockKind::Banner(DyeColor::Black)),
      min: 1,
      max: 1,
    },
    ..BANNER_WALL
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
    BlockKind, BlockLoot, BlockModel, CollisionRule, DyeColor, Flammability,
    ItemKind, PropertySpec,
  };

  use super::BANNER_ROWS;

  #[test]
  fn r375_every_colour_has_one_standing_and_one_wall_row() {
    for color in DyeColor::ALL {
      let forms = [
        (BlockKind::Banner(color), BlockModel::StandingBanner),
        (BlockKind::WallBanner(color), BlockModel::WallBanner),
      ];
      for (kind, model) in forms {
        let rows: Vec<_> =
          BANNER_ROWS.iter().filter(|r| r.kind == kind).collect();
        assert_eq!(rows.len(), 1, "{kind:?} has one row");
        assert_eq!(rows[0].model, model, "L1710");
        let (hard, res) = (rows[0].hardness, rows[0].resistance);
        assert_eq!((hard, res), (1.0, 1.0), "L1710");
      }
    }
    assert_eq!(BANNER_ROWS.len(), 32, "16 colours, 2 forms (L1788)");
  }

  #[test]
  fn r375_each_colour_has_one_banner_item() {
    // Only the standing form has an item (R375), so the 16 items are the
    // 16 standing banners, one per colour (L2366, L2737).
    let items: Vec<BlockKind> = BANNER_ROWS
      .iter()
      .filter(|r| r.item_stack.is_some())
      .map(|r| r.kind)
      .collect();
    assert_eq!(items.len(), 16, "one item per colour");
    for color in DyeColor::ALL {
      let want = BlockKind::Banner(color);
      let found = items.iter().filter(|k| **k == want).count();
      assert_eq!(found, 1, "{color:?}");
    }
    for row in BANNER_ROWS {
      let standing = matches!(row.kind, BlockKind::Banner(_));
      assert_eq!(row.item_stack.is_some(), standing, "R375");
      if standing {
        assert_eq!(row.item_stack, Some(16), "L2366");
      }
    }
  }

  #[test]
  fn r375_a_wall_banner_drops_the_banner_of_its_colour() {
    for color in DyeColor::ALL {
      let wall = BANNER_ROWS
        .iter()
        .find(|r| r.kind == BlockKind::WallBanner(color))
        .expect("wall banner");
      assert_eq!(
        wall.loot,
        BlockLoot::Item {
          item: ItemKind::Block(BlockKind::Banner(color)),
          min: 1,
          max: 1,
        },
        "L1475 (R375)"
      );
    }
  }

  #[test]
  fn r375_no_banner_has_collision_and_each_row_validates() {
    for row in BANNER_ROWS {
      row.validate();
      assert_eq!(row.collision, CollisionRule::Empty, "APPROX (R375)");
    }
  }

  #[test]
  fn r375_the_banners_read_their_schemas_and_burn_like_wool() {
    for row in BANNER_ROWS {
      let want = match row.kind {
        BlockKind::Banner(_) => PropertySpec::BANNER,
        _ => PropertySpec::WALL_BANNER,
      };
      assert_eq!(row.properties, want, "L1520, L1710");
      assert_eq!(row.flammability, Some(Flammability::LEAVES), "L1487");
      assert!(row.ignited_by_lava, "L1496 (APPROX)");
    }
  }
}
