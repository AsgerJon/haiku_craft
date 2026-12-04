//! Coral plants, fans, and wall fans, live and dead (Spec 4.4.14 (L1753),
//! 4.1.9 (L1512), 4.6.3 (L1862), 4.4.14 (L2266)): expected rows 30.
//!
//! Kinds: for each of the five `CoralKind`s (L1753), a live and a dead
//! `CoralPlant`, `CoralFan`, and `CoralWallFan` (R376). The five live and
//! five dead coral blocks are in `decorative_and_misc.rs` (R208). Live
//! coral dies without water beside it: crates/world/src/coral.rs (R376).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::blocks::block_row::BlockRow;
use crate::{
  BlockKind, BlockLoot, BlockModel, CoralKind, ItemKind, PropertySpec,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Shared live coral template (L1753, L1512, L1862; R376): hardness 0 and
/// resistance 0 (L1753, "live: 0 hardness"), no tool, and waterlogged
/// (L1512 lists coral). Washed away (L1862 names corals and coral fans).
/// APPROX: no light, no fire odds, and no fluid source (none is named).
const CORAL_LIVE: BlockRow = BlockRow {
  hardness: 0.0,
  resistance: 0.0,
  properties: PropertySpec::WATERLOGGED,
  ..BlockRow::PLANT
};

/// Shared dead coral template (L1753; R376): hardness 0 and resistance 0.
/// The dead forms name no mining tool, so no pickaxe is needed to drop.
/// CSV (textures/minecraft_mining_data.csv): tool none.
const CORAL_DEAD: BlockRow = BlockRow {
  mineable: None,
  requires_tool: false,
  ..CORAL_LIVE
};

/// The live and dead coral plants, fans, and wall fans of the five types
/// (L1753; R376), in plant, fan, wall fan order, each live then dead. The
/// names and display names are APPROX (L1753 names only the types).
pub(crate) const CORAL_ROWS: &[BlockRow] = &[
  // [L1753][L1512][L1862] Tube Coral plant, live (R376).
  live_plant(
    BlockKind::CoralPlant(CoralKind::Tube),
    "tube_coral",
    "Tube Coral",
  ),
  // [L1753][L1512][L1862] Brain Coral plant, live (R376).
  live_plant(
    BlockKind::CoralPlant(CoralKind::Brain),
    "brain_coral",
    "Brain Coral",
  ),
  // [L1753][L1512][L1862] Bubble Coral plant, live (R376).
  live_plant(
    BlockKind::CoralPlant(CoralKind::Bubble),
    "bubble_coral",
    "Bubble Coral",
  ),
  // [L1753][L1512][L1862] Fire Coral plant, live (R376).
  live_plant(
    BlockKind::CoralPlant(CoralKind::Fire),
    "fire_coral",
    "Fire Coral",
  ),
  // [L1753][L1512][L1862] Horn Coral plant, live (R376).
  live_plant(
    BlockKind::CoralPlant(CoralKind::Horn),
    "horn_coral",
    "Horn Coral",
  ),
  // [L1753][L1586] Dead Tube Coral plant (R376).
  // CSV (textures/minecraft_mining_data.csv): tool none, no pickaxe.
  dead_plant(
    BlockKind::DeadCoralPlant(CoralKind::Tube),
    "dead_tube_coral",
    "Dead Tube Coral",
  ),
  // [L1753][L1586] Dead Brain Coral plant (R376).
  dead_plant(
    BlockKind::DeadCoralPlant(CoralKind::Brain),
    "dead_brain_coral",
    "Dead Brain Coral",
  ),
  // [L1753][L1586] Dead Bubble Coral plant (R376).
  dead_plant(
    BlockKind::DeadCoralPlant(CoralKind::Bubble),
    "dead_bubble_coral",
    "Dead Bubble Coral",
  ),
  // [L1753][L1586] Dead Fire Coral plant (R376).
  dead_plant(
    BlockKind::DeadCoralPlant(CoralKind::Fire),
    "dead_fire_coral",
    "Dead Fire Coral",
  ),
  // [L1753][L1586] Dead Horn Coral plant (R376).
  dead_plant(
    BlockKind::DeadCoralPlant(CoralKind::Horn),
    "dead_horn_coral",
    "Dead Horn Coral",
  ),
  // [L1753][L1862] Tube Coral Fan, live (R376).
  live_fan(
    BlockKind::CoralFan(CoralKind::Tube),
    "tube_coral_fan",
    "Tube Coral Fan",
  ),
  // [L1753][L1862] Brain Coral Fan, live (R376).
  live_fan(
    BlockKind::CoralFan(CoralKind::Brain),
    "brain_coral_fan",
    "Brain Coral Fan",
  ),
  // [L1753][L1862] Bubble Coral Fan, live (R376).
  live_fan(
    BlockKind::CoralFan(CoralKind::Bubble),
    "bubble_coral_fan",
    "Bubble Coral Fan",
  ),
  // [L1753][L1862] Fire Coral Fan, live (R376).
  live_fan(
    BlockKind::CoralFan(CoralKind::Fire),
    "fire_coral_fan",
    "Fire Coral Fan",
  ),
  // [L1753][L1862] Horn Coral Fan, live (R376).
  live_fan(
    BlockKind::CoralFan(CoralKind::Horn),
    "horn_coral_fan",
    "Horn Coral Fan",
  ),
  // [L1753] Dead Tube Coral Fan (R376).
  // CSV (textures/minecraft_mining_data.csv): tool none, no pickaxe.
  dead_fan(
    BlockKind::DeadCoralFan(CoralKind::Tube),
    "dead_tube_coral_fan",
    "Dead Tube Coral Fan",
  ),
  // [L1753] Dead Brain Coral Fan (R376).
  dead_fan(
    BlockKind::DeadCoralFan(CoralKind::Brain),
    "dead_brain_coral_fan",
    "Dead Brain Coral Fan",
  ),
  // [L1753] Dead Bubble Coral Fan (R376).
  dead_fan(
    BlockKind::DeadCoralFan(CoralKind::Bubble),
    "dead_bubble_coral_fan",
    "Dead Bubble Coral Fan",
  ),
  // [L1753] Dead Fire Coral Fan (R376).
  dead_fan(
    BlockKind::DeadCoralFan(CoralKind::Fire),
    "dead_fire_coral_fan",
    "Dead Fire Coral Fan",
  ),
  // [L1753] Dead Horn Coral Fan (R376).
  dead_fan(
    BlockKind::DeadCoralFan(CoralKind::Horn),
    "dead_horn_coral_fan",
    "Dead Horn Coral Fan",
  ),
  // [L1753][L1862] Tube Coral Wall Fan, live: drops the Tube Coral Fan
  // (R376; the drop and the wall-fan name are APPROX).
  live_wall_fan(
    BlockKind::CoralWallFan(CoralKind::Tube),
    "tube_coral_wall_fan",
    "Tube Coral Wall Fan",
    BlockKind::CoralFan(CoralKind::Tube),
  ),
  // [L1753][L1862] Brain Coral Wall Fan, live (R376).
  live_wall_fan(
    BlockKind::CoralWallFan(CoralKind::Brain),
    "brain_coral_wall_fan",
    "Brain Coral Wall Fan",
    BlockKind::CoralFan(CoralKind::Brain),
  ),
  // [L1753][L1862] Bubble Coral Wall Fan, live (R376).
  live_wall_fan(
    BlockKind::CoralWallFan(CoralKind::Bubble),
    "bubble_coral_wall_fan",
    "Bubble Coral Wall Fan",
    BlockKind::CoralFan(CoralKind::Bubble),
  ),
  // [L1753][L1862] Fire Coral Wall Fan, live (R376).
  live_wall_fan(
    BlockKind::CoralWallFan(CoralKind::Fire),
    "fire_coral_wall_fan",
    "Fire Coral Wall Fan",
    BlockKind::CoralFan(CoralKind::Fire),
  ),
  // [L1753][L1862] Horn Coral Wall Fan, live (R376).
  live_wall_fan(
    BlockKind::CoralWallFan(CoralKind::Horn),
    "horn_coral_wall_fan",
    "Horn Coral Wall Fan",
    BlockKind::CoralFan(CoralKind::Horn),
  ),
  // [L1753] Dead Tube Coral Wall Fan: drops the Dead Tube Coral Fan
  // (R376). CSV (textures/minecraft_mining_data.csv): tool none.
  dead_wall_fan(
    BlockKind::DeadCoralWallFan(CoralKind::Tube),
    "dead_tube_coral_wall_fan",
    "Dead Tube Coral Wall Fan",
    BlockKind::DeadCoralFan(CoralKind::Tube),
  ),
  // [L1753] Dead Brain Coral Wall Fan (R376).
  dead_wall_fan(
    BlockKind::DeadCoralWallFan(CoralKind::Brain),
    "dead_brain_coral_wall_fan",
    "Dead Brain Coral Wall Fan",
    BlockKind::DeadCoralFan(CoralKind::Brain),
  ),
  // [L1753] Dead Bubble Coral Wall Fan (R376).
  dead_wall_fan(
    BlockKind::DeadCoralWallFan(CoralKind::Bubble),
    "dead_bubble_coral_wall_fan",
    "Dead Bubble Coral Wall Fan",
    BlockKind::DeadCoralFan(CoralKind::Bubble),
  ),
  // [L1753] Dead Fire Coral Wall Fan (R376).
  dead_wall_fan(
    BlockKind::DeadCoralWallFan(CoralKind::Fire),
    "dead_fire_coral_wall_fan",
    "Dead Fire Coral Wall Fan",
    BlockKind::DeadCoralFan(CoralKind::Fire),
  ),
  // [L1753] Dead Horn Coral Wall Fan (R376).
  dead_wall_fan(
    BlockKind::DeadCoralWallFan(CoralKind::Horn),
    "dead_horn_coral_wall_fan",
    "Dead Horn Coral Wall Fan",
    BlockKind::DeadCoralFan(CoralKind::Horn),
  ),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A live coral plant of one type (L1753; R376). It drops itself (APPROX:
/// L1753 names no drop for a live plant). Its shape is APPROX (R376).
const fn live_plant(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralPlant,
    ..CORAL_LIVE
  }
}

/// A dead coral plant of one type (L1753; R376). It needs no tool to
/// drop, and no water (L1753 gives only the live form a water rule).
/// CSV (textures/minecraft_mining_data.csv): tool none.
const fn dead_plant(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralPlant,
    ..CORAL_DEAD
  }
}

/// A live coral fan on a solid top of one type (L1753; R376). It drops
/// itself (APPROX: no drop named). Its shape is APPROX (R376).
const fn live_fan(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralFan,
    ..CORAL_LIVE
  }
}

/// A dead coral fan of one type (L1753; R376). It needs no tool to drop.
/// CSV (textures/minecraft_mining_data.csv): tool none.
const fn dead_fan(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralFan,
    ..CORAL_DEAD
  }
}

/// A live coral wall fan of one type (L1753; R376). It has no item of its
/// own (APPROX: the spec names none, as for the wall banner, R375) and drops
/// `drop`, the Coral Fan of its type. Its facing is APPROX (R376).
const fn live_wall_fan(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
  drop: BlockKind,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralWallFan,
    properties: PropertySpec::CORAL_WALL_FAN,
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(drop),
      min: 1,
      max: 1,
    },
    ..CORAL_LIVE
  }
}

/// A dead coral wall fan of one type (L1753; R376). It drops `drop`, the
/// Dead Coral Fan of its type, with no tool needed.
/// CSV (textures/minecraft_mining_data.csv): tool none.
const fn dead_wall_fan(
  kind: BlockKind,
  name: &'static str,
  display_name: &'static str,
  drop: BlockKind,
) -> BlockRow {
  BlockRow {
    kind,
    name,
    display_name,
    model: BlockModel::CoralWallFan,
    properties: PropertySpec::CORAL_WALL_FAN,
    item_stack: None,
    loot: BlockLoot::Item {
      item: ItemKind::Block(drop),
      min: 1,
      max: 1,
    },
    ..CORAL_DEAD
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use crate::blocks::block_row::BlockRow;
  use crate::{
    BlockKind, BlockLoot, BlockModel, CoralKind, ItemKind, PropertySpec,
  };

  use super::CORAL_ROWS;

  /// The row of `kind`, which must be listed exactly once.
  fn row_of(kind: BlockKind) -> &'static BlockRow {
    let rows: Vec<&BlockRow> =
      CORAL_ROWS.iter().filter(|r| r.kind == kind).collect();
    assert_eq!(rows.len(), 1, "{kind:?} has one row");
    rows[0]
  }

  #[test]
  fn r376_each_coral_form_has_one_row_per_type() {
    assert_eq!(CORAL_ROWS.len(), 30, "6 forms of 5 types (L1753)");
    let forms: [fn(CoralKind) -> BlockKind; 6] = [
      BlockKind::CoralPlant,
      BlockKind::DeadCoralPlant,
      BlockKind::CoralFan,
      BlockKind::DeadCoralFan,
      BlockKind::CoralWallFan,
      BlockKind::DeadCoralWallFan,
    ];
    for form in forms {
      for kind in CoralKind::ALL {
        row_of(form(kind));
      }
    }
  }

  #[test]
  fn r376_each_row_validates() {
    for row in CORAL_ROWS {
      row.validate();
      assert!(row.hardness >= 0.0, "L1753 (R376)");
    }
  }

  #[test]
  fn r376_live_coral_plants_and_fans_need_no_tool() {
    for kind in CoralKind::ALL {
      for k in [
        BlockKind::CoralPlant(kind),
        BlockKind::CoralFan(kind),
        BlockKind::CoralWallFan(kind),
      ] {
        let row = row_of(k);
        assert_eq!(row.hardness, 0.0, "L1753: live 0 hardness");
        assert!(!row.requires_tool, "L1753: no tool named for live");
        assert_eq!(row.mineable, None, "L1753 (R376)");
      }
    }
  }

  #[test]
  fn r376_dead_coral_needs_no_tool_to_drop() {
    for kind in CoralKind::ALL {
      for k in [
        BlockKind::DeadCoralPlant(kind),
        BlockKind::DeadCoralFan(kind),
        BlockKind::DeadCoralWallFan(kind),
      ] {
        let row = row_of(k);
        assert_eq!(row.hardness, 0.0, "L1753: dead 0 hardness");
        assert!(!row.requires_tool, "CSV: tool none, no drop gate");
        assert_eq!(row.mineable, None, "CSV: tool none");
      }
    }
  }

  #[test]
  fn r376_wall_fans_have_no_item_and_drop_their_fan() {
    for kind in CoralKind::ALL {
      let live = row_of(BlockKind::CoralWallFan(kind));
      assert_eq!(live.item_stack, None, "R375 pattern (APPROX)");
      assert_eq!(
        live.loot,
        BlockLoot::Item {
          item: ItemKind::Block(BlockKind::CoralFan(kind)),
          min: 1,
          max: 1,
        },
        "L1753 (R376)"
      );
      let dead = row_of(BlockKind::DeadCoralWallFan(kind));
      assert_eq!(dead.item_stack, None, "R375 pattern (APPROX)");
      assert_eq!(
        dead.loot,
        BlockLoot::Item {
          item: ItemKind::Block(BlockKind::DeadCoralFan(kind)),
          min: 1,
          max: 1,
        },
        "L1753 (R376)"
      );
    }
  }

  #[test]
  fn r376_plants_and_fans_read_water_and_wash_away() {
    for row in CORAL_ROWS {
      let wall = matches!(
        row.kind,
        BlockKind::CoralWallFan(_) | BlockKind::DeadCoralWallFan(_)
      );
      let want = if wall {
        PropertySpec::CORAL_WALL_FAN
      } else {
        PropertySpec::WATERLOGGED
      };
      assert_eq!(row.properties, want, "L1512 (R376)");
      assert!(
        row.flags.contains(crate::StateFlags::WASHABLE),
        "L1862 names corals and coral fans"
      );
      assert_eq!(row.light, 0, "APPROX: no light named (R376)");
    }
  }

  #[test]
  fn r376_each_live_row_has_the_dead_form_of_its_kind() {
    for kind in CoralKind::ALL {
      for (live, dead) in [
        (BlockKind::CoralPlant(kind), BlockKind::DeadCoralPlant(kind)),
        (BlockKind::CoralFan(kind), BlockKind::DeadCoralFan(kind)),
        (
          BlockKind::CoralWallFan(kind),
          BlockKind::DeadCoralWallFan(kind),
        ),
      ] {
        assert_eq!(live.dead_coral(), Some(dead), "L1753 (R376)");
        let model = row_of(live).model;
        let coral_model = matches!(
          model,
          BlockModel::CoralPlant
            | BlockModel::CoralFan
            | BlockModel::CoralWallFan
        );
        assert!(coral_model, "R376: a coral model");
        row_of(dead);
      }
    }
  }
}
