//! The ground of the dream: the lawn with its path and its pool, the
//! islets, and the lumps of wool that lead to two of them
//! (docs/aether_design.md, 3.1 and 3.2; R616).
//!
//! It is a function of the column alone, so any chunk can be made without
//! another one. All of its measures are our own (APPROX, R616). `AetherPlan`
//! sets the house and everything else on it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, DyeColor, PropertyKey, RockKind,
};
use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};

use crate::aether_plan::AetherPlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The northernmost row of the lawn (APPROX, R616).
const LAWN_FROM: i32 = -18;

/// The first and the last x of each row of the lawn, from `LAWN_FROM` south
/// (APPROX, R616).
const LAWN_ROWS: [(i32, i32); 39] = [
  // z -18 on.
  (-2, 9),
  (-4, 11),
  (-6, 12),
  (-7, 12),
  (-8, 13),
  (-8, 13),
  (-9, 14),
  (-10, 14),
  // z -10 on.
  (-11, 15),
  (-11, 17),
  (-12, 18),
  (-13, 19),
  (-13, 20),
  (-13, 20),
  (-13, 21),
  (-13, 21),
  // z -2 on.
  (-13, 22),
  (-15, 22),
  (-15, 23),
  (-15, 23),
  (-15, 24),
  (-15, 24),
  (-15, 24),
  (-15, 24),
  // z 6 on.
  (-13, 23),
  (-13, 23),
  (-13, 22),
  (-13, 21),
  (-13, 20),
  (-13, 19),
  (-13, 18),
  (-13, 17),
  // z 14 on.
  (-12, 17),
  (-12, 16),
  (-12, 15),
  (-11, 14),
  (-9, 12),
  (-6, 9),
  (-3, 5),
];

/// The first and the last x of the path in its bend in the north, from
/// `LAWN_FROM` south to z -9 (APPROX, R616).
const BEND: [(i32, i32); 10] = [
  (9, 9),
  (10, 11),
  (10, 11),
  (10, 11),
  (11, 12),
  (11, 12),
  (11, 12),
  (12, 13),
  (12, 13),
  (12, 13),
];

/// The column at which the pool runs over the edge, and its first and last
/// row (APPROX, R616).
const SPILL: (i32, i32, i32) = (-15, 1, 3);

/// The lowest layer of the water that falls from it, under the top of the
/// clouds (APPROX, R616).
const SPILL_FOOT: i32 = 192;

/// The `Level` of water that runs on beside a source, and of water that
/// falls.
const LEVELS: (u8, u8) = (1, 8);

/// The rock under all of the green ground (APPROX, R616).
const ROCK: BlockKind = BlockKind::Rock(RockKind::Calcite);

/// The islets: the middle as x and z, the radius, the top layer, and what
/// lies on top (APPROX, R616). The first two lie on the walk in the north.
const ISLETS: [((i32, i32), f64, i32, BlockKind); 7] = [
  ((14, -31), 5.4, 210, BlockKind::GrassBlock),
  ((14, -50), 4.6, 208, BlockKind::Rock(RockKind::EndStone)),
  ((-92, 0), 5.0, 211, BlockKind::GrassBlock),
  ((-58, 44), 7.0, 208, BlockKind::GrassBlock),
  ((62, -34), 6.0, 215, ROCK),
  ((48, 54), 4.0, 206, BlockKind::GrassBlock),
  ((-34, -62), 5.0, 213, BlockKind::GrassBlock),
];

/// The lumps of wool: the middle as x and z, the radius, and the height of
/// the feet of one who stands on it (APPROX, R616). Where two of them meet
/// the earlier one stays.
const LUMPS: [((i32, i32), f64, f64); 8] = [
  ((9, -20), 1.5, 212.5),
  ((10, -23), 2.5, 212.0),
  ((13, -25), 1.5, 211.5),
  ((7, -34), 2.0, 210.5),
  ((6, -37), 2.5, 210.0),
  ((7, -41), 1.5, 209.5),
  ((9, -43), 2.5, 209.5),
  ((12, -46), 2.0, 209.0),
];

/// The columns of the lumps that are one block higher, x and z, all of them
/// beside the way (APPROX, R616).
const PUFFS: [(i32, i32); 7] = [
  (8, -24),
  (9, -25),
  (4, -38),
  (4, -37),
  (5, -39),
  (7, -43),
  (7, -44),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The blocks of one column, each with its layer.
type Column = Vec<(i32, BlockStateId)>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether column (`x`, `z`) is a part of the lawn, its path and its pool
/// included.
pub(crate) fn on_lawn(x: i32, z: i32) -> bool {
  in_row(&LAWN_ROWS, x, z)
}

/// Whether column (`x`, `z`) is a part of the path: from the porch to the
/// stairs, from there round the house, and up to the walk in the north.
pub(crate) fn on_path(x: i32, z: i32) -> bool {
  let to_the_stairs = (-1..=1).contains(&x) && (10..=20).contains(&z);
  let to_the_east = (2..=13).contains(&x) && (10..=11).contains(&z);
  let to_the_north = (12..=13).contains(&x) && (-8..=9).contains(&z);
  to_the_stairs || to_the_east || to_the_north || in_row(&BEND, x, z)
}

/// The ground in `chunk`: every column of the lawn, of the islets and of
/// the lumps of wool.
pub(crate) fn ground_in(
  chunk: ChunkPos,
  c: &Content,
) -> Vec<(BlockPos, BlockStateId)> {
  let mut out = Vec::new();
  for z in chunk.min_block_z()..chunk.min_block_z() + CHUNK_WIDTH {
    for x in chunk.min_block_x()..chunk.min_block_x() + CHUNK_WIDTH {
      let cells = column(x, z, c).into_iter();
      out.extend(cells.map(|(y, state)| (BlockPos::new(x, y, z), state)));
    }
  }
  out
}

/// Whether `rows`, which begin at `LAWN_FROM`, hold column (`x`, `z`).
fn in_row(rows: &[(i32, i32)], x: i32, z: i32) -> bool {
  let row = usize::try_from(z - LAWN_FROM)
    .ok()
    .and_then(|row| rows.get(row));
  row.is_some_and(|&(first, last)| (first..=last).contains(&x))
}

/// The ground of column (`x`, `z`), empty over the open clouds. What stands
/// first in the list of the design stays: the lawn, the islets, and then
/// the lumps in their order.
fn column(x: i32, z: i32, c: &Content) -> Column {
  if on_lawn(x, z) {
    lawn_column(x, z, c)
  } else if let Some(islet) = islet_column(x, z, c) {
    islet
  } else {
    lump_column(x, z, c)
  }
}

/// The square of the distance of column (`x`, `z`) from `middle`.
fn away_sq(middle: (i32, i32), x: i32, z: i32) -> f64 {
  let (dx, dz) = (x - middle.0, z - middle.1);
  f64::from(dx * dx + dz * dz)
}

/// A column of the lawn: grass, path or water on top, and at the edge in
/// the west the water that falls into the clouds.
fn lawn_column(x: i32, z: i32, c: &Content) -> Column {
  let top = AetherPlan::LAWN;
  let water = |level: u8| {
    let source = c.blocks.default_state(BlockKind::Water);
    c.blocks.with_value(source, PropertyKey::Level, level)
  };
  let (edge, first, last) = SPILL;
  if x == edge && (first..=last).contains(&z) {
    let level = |y: i32| if y == top { LEVELS.0 } else { LEVELS.1 };
    return (SPILL_FOOT..=top).map(|y| (y, water(level(y)))).collect();
  }
  let skin = if on_path(x, z) {
    BlockKind::DirtPath
  } else {
    BlockKind::GrassBlock
  };
  let mut out = earth(top, lawn_layers(x, z), skin, c);
  if AetherPlan.pool().contains(BlockPos::new(x, top, z)) {
    // The water stands on calcite.
    out[0] = (top, water(0));
    out[1] = (top - 1, c.blocks.default_state(ROCK));
  }
  out
}

/// The layers of the lawn at column (`x`, `z`): from 3 at a few columns of
/// its edge to 20 in the middle, whose lowest one is always in the clouds
/// (APPROX, R616).
fn lawn_layers(x: i32, z: i32) -> i32 {
  let east = f64::from(x - 4) / 21.0;
  let south = f64::from(z - 1) / 20.5;
  let inside = (1.0 - east * east - south * south).max(0.0);
  3 + (17.0 * inside.sqrt()).floor() as i32
}

/// The column of the islet over (`x`, `z`), or `None` beside all of them.
fn islet_column(x: i32, z: i32, c: &Content) -> Option<Column> {
  let near = ISLETS.iter().find(|(middle, radius, _, _)| {
    away_sq(*middle, x, z) <= radius * radius
  });
  let &(middle, radius, top, skin) = near?;
  let deep = (radius * radius - away_sq(middle, x, z)).sqrt();
  let layers = 1 + (1.3 * deep).floor() as i32;
  Some(earth(top, layers, skin, c))
}

/// The column of the first lump of wool over (`x`, `z`): one block of wool,
/// a second under it near the middle, and a slab on it where the feet stand
/// at half a block. A puff is the same, one block higher.
fn lump_column(x: i32, z: i32, c: &Content) -> Column {
  let near = LUMPS.iter().find(|(middle, radius, _)| {
    away_sq(*middle, x, z) <= radius * radius
  });
  let Some(&(middle, radius, feet)) = near else {
    return Vec::new();
  };
  let wool = c.blocks.default_state(BlockKind::Wool(DyeColor::White));
  let slab = c.blocks.default_state(BlockKind::WoolSlab(DyeColor::White));
  let lowest = feet.floor() as i32 - 1;
  let top = lowest + i32::from(PUFFS.contains(&(x, z)));
  let mut out: Column = (lowest..=top).map(|y| (y, wool)).collect();
  if feet.fract() > 0.0 {
    out.push((top + 1, slab));
  }
  let inner = radius - 1.0;
  if away_sq(middle, x, z) <= inner * inner {
    out.push((lowest - 1, wool));
  }
  out
}

/// `layers` layers of ground from `top` down with `skin` on top. Under grass
/// and path lie two layers of dirt and then calcite; rock is the same all
/// the way down.
fn earth(top: i32, layers: i32, skin: BlockKind, c: &Content) -> Column {
  let bare = matches!(skin, BlockKind::Rock(_));
  let kind = |down: i32| match down {
    0 => skin,
    _ if bare => skin,
    1 | 2 => BlockKind::Dirt,
    _ => ROCK,
  };
  (0..layers)
    .map(|down| (top - down, c.blocks.default_state(kind(down))))
    .collect()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The kinds of the ground of column (`x`, `z`) from the top down, with
  /// their layers.
  fn kinds(x: i32, z: i32) -> Vec<(i32, BlockKind)> {
    let c = Content::get();
    let mut cells = column(x, z, c);
    cells.sort_unstable_by_key(|(y, _)| -y);
    cells
      .into_iter()
      .map(|(y, state)| (y, c.blocks.kind_of(state)))
      .collect()
  }

  #[test]
  fn r616_the_lawn_is_grass_on_dirt_on_calcite_down_into_the_clouds() {
    let middle = kinds(4, 1);
    assert_eq!(middle.len(), 20);
    assert_eq!(middle[0], (212, BlockKind::GrassBlock));
    assert_eq!(middle[1], (211, BlockKind::Dirt));
    assert_eq!(middle[2], (210, BlockKind::Dirt));
    assert_eq!(middle[3], (209, ROCK));
    assert_eq!(middle[19], (193, ROCK), "the lowest layer of all");
    // The first column of the row z 19 is one of the few with 3 layers.
    let thin = [
      (212, BlockKind::GrassBlock),
      (211, BlockKind::Dirt),
      (210, BlockKind::Dirt),
    ];
    assert_eq!(kinds(-6, 19), thin, "where the lawn is thinnest");
    assert_eq!(kinds(-3, 20).len(), 5, "the first column of its last row");
    assert_eq!(kinds(0, 15)[0], (212, BlockKind::DirtPath));
    assert!(kinds(-4, 20).is_empty(), "the clouds begin");
  }

  #[test]
  fn r616_the_pool_stands_on_calcite_and_runs_over_in_the_west() {
    let c = Content::get();
    let pool = kinds(-12, 2);
    assert_eq!(pool[0], (212, BlockKind::Water));
    assert_eq!(pool[1], (211, ROCK));
    let fall = column(-15, 2, c);
    assert_eq!(fall.len(), 21, "from 212 down to 192");
    for (y, state) in fall {
      let level = c.blocks.value(state, PropertyKey::Level);
      let want = if y == 212 { 1 } else { 8 };
      assert_eq!(level, Some(want), "layer {y}");
      let fluid = c.blocks.info(state).fluid.expect("it is water");
      assert_eq!(fluid.falling, y < 212, "layer {y}");
    }
    // The two ends of the edge are grass.
    for z in [0, 4] {
      assert_eq!(kinds(-15, z)[0], (212, BlockKind::GrassBlock));
    }
  }

  #[test]
  fn r616_a_half_height_of_wool_is_a_slab_on_wool() {
    let wool = BlockKind::Wool(DyeColor::White);
    let slab = BlockKind::WoolSlab(DyeColor::White);
    let half = kinds(9, -20);
    assert_eq!(half, [(212, slab), (211, wool), (210, wool)]);
    assert_eq!(kinds(10, -21), [(212, slab), (211, wool)], "at its rim");
    let whole = kinds(10, -23);
    assert_eq!(whole, [(211, wool), (210, wool)]);
    // Two puffs: one block higher, on a whole lump and on a half one.
    assert_eq!(kinds(9, -25), [(212, wool), (211, wool)]);
    let on_half = [(210, slab), (209, wool), (208, wool)];
    assert_eq!(kinds(7, -43), on_half);
    // What was there before stays: grass, and the earlier lump.
    assert_eq!(kinds(13, -26)[0], (210, BlockKind::GrassBlock));
    assert_eq!(kinds(9, -21)[0], (212, slab));
  }

  #[test]
  fn r616_an_islet_is_deepest_in_its_middle() {
    let stone = BlockKind::Rock(RockKind::EndStone);
    let yellow = kinds(14, -50);
    assert_eq!(yellow.len(), 6);
    assert!(yellow.iter().all(|&(_, kind)| kind == stone));
    assert_eq!(yellow[5].0, 203);
    let door = kinds(14, -31);
    assert_eq!(door.len(), 8);
    assert_eq!((door[0].0, door[7].0), (210, 203));
    assert_eq!(kinds(-58, 44)[9], (199, ROCK), "the deepest of all");
    assert_eq!(kinds(62, -34)[0], (215, ROCK), "a bare one");
    assert_eq!(kinds(48, 58), [(206, BlockKind::GrassBlock)], "a rim");
  }
}
