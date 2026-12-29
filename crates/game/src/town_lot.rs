//! The lots of the town at the harbour, looked at in the blocks of a world:
//! whether the town stands in a chunk already, whether a lot holds anything
//! of a player's, and what is to be written into a chunk
//! (docs/dragon_design.md, 9.1 and 11.5; R642).
//!
//! OLD WORLDS. New land has the town from the generator. In land that was
//! saved before, a lot with anything of a player's in it or in the ground
//! under it stays empty for good, and in the others only air and End Stone
//! give way. So no block of his is ever written over, and none shut in.
//!
//! These functions read a world and change nothing, so they are tested
//! without a session. What is done with the answers is in
//! `session/town.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_content::{BlockKind, BlockStateId, Content, RockKind};
use haiku_core::{BlockPos, ChunkPos, ChunkRect, EndGate, PosMap, PosSet};
use haiku_gen::{CellBox, HarbourPlan, HarbourTown};
use haiku_world::{ShipStock, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lot of the ways and the lanterns, which go cell by cell.
pub(crate) const WAYS: usize = HarbourTown::LOTS - 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cell to be written, with its block, and with what a container in it
/// holds at first.
pub(crate) type Stone = (BlockPos, BlockStateId, Option<ShipStock>);

/// The two plans of the harbour of a world: that of before, and the town.
pub(crate) type Plans = (HarbourPlan, HarbourTown);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The chunks that hold the columns of `area`.
pub(crate) fn chunks_of(area: &CellBox) -> ChunkRect {
  ChunkRect {
    lo: BlockPos::new(area.lo[0], 0, area.lo[2]).chunk(),
    hi: BlockPos::new(area.hi[0], 0, area.hi[2]).chunk(),
  }
}

/// The lots with a box that reaches into `chunk`.
pub(crate) fn lots_in(town: &HarbourTown, chunk: ChunkPos) -> Vec<usize> {
  (0..HarbourTown::LOTS)
    .filter(|&lot| {
      let area = town.lot(lot);
      area.is_some_and(|area| chunks_of(&area).contains(chunk))
    })
    .collect()
}

/// The kind of the block at `at`.
///
/// # Panics
///
/// When its chunk is not loaded.
fn kind_at(world: &World, at: BlockPos) -> BlockKind {
  let state = world.block(at).expect("the chunk is loaded");
  world.content().blocks.kind_of(state)
}

/// The cells of the two gates in their first places, where the plan of the
/// town has them. In old land they do not come with the lots: each gate
/// looks for a place of its own, and is there before the rest
/// (`Session::place_gates`).
fn gate_cells(town: &HarbourTown, c: &Content) -> PosSet<BlockPos> {
  [EndGate::Home, EndGate::Old]
    .into_iter()
    .flat_map(|gate| town.gate(gate, 0, c))
    .map(|(at, _)| at)
    .collect()
}

/// Whether the loaded chunk `chunk` has its part of the town already, as new
/// land has it from the generator: half of the cells or more in which town
/// and harbour of before differ are as the town has them. One in which they
/// do not differ has it too.
///
/// The gates are left out: one that stands in old land says nothing of the
/// ways beside it, which would never come if it did.
///
/// It is asked once for each chunk, as soon as it is there, so a player has
/// not taken half of it away by then.
///
/// # Panics
///
/// When the chunk is not loaded.
pub(crate) fn stands(
  world: &World,
  (harbour, town): &Plans,
  chunk: ChunkPos,
) -> bool {
  let c = world.content();
  let before: PosMap<BlockPos, BlockStateId> = harbour
    .cells_in(chunk, c)
    .into_iter()
    .map(|(at, state, _)| (at, state))
    .collect();
  let gates = gate_cells(town, c);
  let (mut all, mut there) = (0, 0);
  for (at, state, _) in town.cells_in(chunk, c) {
    let same = before.get(&at) == Some(&state);
    if same || state == BlockStateId::AIR || gates.contains(&at) {
      continue;
    }
    all += 1;
    let kind = c.blocks.kind_of(state);
    there += i32::from(kind_at(world, at) == kind);
  }
  2 * there >= all
}

/// Whether the part of `area` in the loaded chunk `chunk` holds nothing of a
/// player's: every cell is air, or a block of the kind that the harbour of
/// before or the town has there. So End Stone of his that lies where neither
/// has any is his work too.
///
/// It looks through the ground under `area` as well, down to the lowest
/// stone of the island, so that neither a house nor a gate becomes a lid
/// over his cellar. A bare hole is air, and no work of his.
///
/// It compares kinds and no states: a rail joins anew, a barrel stands open.
///
/// # Panics
///
/// When the chunk is not loaded.
pub(crate) fn is_free(
  world: &World,
  (harbour, town): &Plans,
  area: &CellBox,
  chunk: ChunkPos,
) -> bool {
  let c = world.content();
  let heights = world.dimension.heights;
  let last = chunk.block(15, heights.max_y(), 15);
  let first = chunk.block(0, heights.min_y, 0);
  let column = CellBox::new(
    [first.x, first.y, first.z],
    [last.x, last.y, last.z],
  );
  let mut deep = *area;
  deep.lo[1] = deep.lo[1].min(harbour.area().lo[1]);
  let Some(part) = deep.clip(&column) else {
    return true;
  };
  let planned: HashSet<(BlockPos, BlockKind)> = harbour
    .cells_in(chunk, c)
    .into_iter()
    .chain(town.cells_in(chunk, c))
    .filter(|(at, _, _)| part.contains(*at))
    .map(|(at, state, _)| (at, c.blocks.kind_of(state)))
    .collect();
  part.cells().all(|at| {
    let kind = kind_at(world, at);
    kind == BlockKind::Air || planned.contains(&(at, kind))
  })
}

/// What is to be written into the loaded chunk `chunk`, layer by layer from
/// below, when the lots of the bits `open` may stand: every cell of such a
/// lot in which there is air or End Stone, and of the ways what has room.
/// The gates are not among them, which have a place of their own.
///
/// A way lies on End Stone only, not over a hole that somebody has dug, and
/// a lantern stands where its post finds a floor and two cells of air.
///
/// # Panics
///
/// When the chunk is not loaded.
pub(crate) fn stones_for(
  world: &World,
  town: &HarbourTown,
  open: u32,
  chunk: ChunkPos,
) -> Vec<Stone> {
  let c = world.content();
  let stone = BlockKind::Rock(RockKind::EndStone);
  let gates = gate_cells(town, c);
  let ground = town.cloth().y - 1;
  let is_air = |at: BlockPos| kind_at(world, at) == BlockKind::Air;
  let mut cells = town.cells_in(chunk, c);
  cells.retain(|&(at, state, _)| {
    let now = kind_at(world, at);
    if gates.contains(&at) || world.block(at) == Some(state) {
      return false;
    }
    let lot = town.lot_of(at);
    if lot != WAYS {
      let gives_way = now == BlockKind::Air || now == stone;
      return open & (1 << lot) != 0 && gives_way;
    }
    if at.y == ground {
      return now == stone;
    }
    // A post and its lantern: both of its cells, over a floor.
    let foot = BlockPos::new(at.x, ground, at.z);
    !is_air(foot) && is_air(foot.add(0, 1, 0)) && is_air(foot.add(0, 2, 0))
  });
  cells
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{DimensionHeights, DimensionId, Rng};
  use haiku_gen::Generator;
  use haiku_world::{Chunk, SetBlockFlags};

  use super::*;

  /// The seed of the worlds of the tests.
  const SEED: i64 = 7;

  /// Every lot that has a box may stand.
  const ALL_OPEN: u32 = (1 << WAYS) - 1;

  /// The generator of the End.
  fn end_generator() -> Generator {
    Generator::for_dimension(DimensionId::End, SEED, Content::get())
  }

  /// The two plans of its harbour.
  fn plans_of(g: &Generator) -> Plans {
    (g.harbour_plan(), g.harbour_town())
  }

  /// An End without chunks.
  fn empty_end() -> World {
    World::new_in(
      DimensionId::End.dimension_type(),
      SEED,
      Rng::new(1),
      Content::get(),
    )
  }

  /// The land of the whole town as it was saved before there was one: the
  /// harbour of before, and nothing else.
  fn old_land(plans: &Plans) -> World {
    let c = Content::get();
    let mut world = empty_end();
    for pos in plans.1.chunks().positions() {
      let mut chunk = Chunk::new(pos, DimensionHeights::END);
      for (at, state, _) in plans.0.cells_in(pos, c) {
        let lx = (at.x - pos.min_block_x()) as u8;
        let lz = (at.z - pos.min_block_z()) as u8;
        chunk.set_raw(lx, at.y, lz, state, c);
      }
      world.insert_chunk(chunk);
    }
    world
  }

  /// Writes a block of `kind`.
  fn put(world: &mut World, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the land is loaded");
  }

  /// Whether the whole lot holds nothing of a player's.
  fn is_lot_free(world: &World, plans: &Plans, lot: usize) -> bool {
    let area = plans.1.lot(lot).expect("a lot with a box");
    let mut chunks = chunks_of(&area).positions();
    chunks.all(|pos| is_free(world, plans, &area, pos))
  }

  #[test]
  fn r642_new_land_has_its_town_and_old_land_has_not() {
    let c = Content::get();
    let g = end_generator();
    let plans = plans_of(&g);
    let old = old_land(&plans);
    let gates = gate_cells(&plans.1, c);
    let mut new = empty_end();
    let mut lacking = 0;
    for pos in plans.1.chunks().positions() {
      new.insert_chunk(g.generate_terrain(pos));
      assert!(stands(&new, &plans, pos), "{pos:?} of new land");
      let differs = plans
        .1
        .cells_in(pos, c)
        .into_iter()
        .filter(|(_, state, _)| *state != BlockStateId::AIR)
        .filter(|(at, _, _)| !gates.contains(at))
        .any(|(at, state, _)| old.block(at) != Some(state));
      assert_eq!(stands(&old, &plans, pos), !differs, "{pos:?}");
      lacking += i32::from(differs);
    }
    assert!(lacking > 80, "only {lacking} chunks have a part of the town");
    // Also when he has been at it for a while.
    let bell = plans.1.bell();
    put(&mut new, bell, BlockKind::Air);
    assert!(stands(&new, &plans, bell.chunk()));
  }

  #[test]
  fn r642_a_block_of_his_shuts_its_lot_and_no_other() {
    let g = end_generator();
    let plans = plans_of(&g);
    let mut world = old_land(&plans);
    for lot in 0..WAYS {
      assert!(is_lot_free(&world, &plans, lot), "lot {lot} of old land");
    }
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    for lot in 0..WAYS {
      let area = plans.1.lot(lot).expect("a lot with a box");
      for [x, y, z] in [area.lo, area.hi] {
        let at = BlockPos::new(x, y, z);
        let before = world.block(at).expect("the land is loaded");
        put(&mut world, at, stone);
        assert!(!is_lot_free(&world, &plans, lot), "{at:?} in lot {lot}");
        let next = (lot + 1) % WAYS;
        assert!(is_lot_free(&world, &plans, next), "lot {next}");
        world
          .set_block(at, before, SetBlockFlags::RAW)
          .expect("the land is loaded");
      }
    }
    // End Stone is his where neither plan has any: he builds with it.
    let cloth = plans.1.cloth();
    put(&mut world, cloth, BlockKind::Rock(RockKind::EndStone));
    assert!(!is_lot_free(&world, &plans, 4));
    // A hole in the ground is nothing of his.
    put(&mut world, cloth, BlockKind::Air);
    put(&mut world, cloth.add(0, -1, 0), BlockKind::Air);
    assert!(is_lot_free(&world, &plans, 4));
    // What he keeps down there is: no house becomes a lid over it. A bare
    // cellar has nothing in it.
    let cellar = cloth.add(3, -5, 0);
    put(&mut world, cellar, BlockKind::Air);
    assert!(is_lot_free(&world, &plans, 4));
    put(&mut world, cellar, BlockKind::Chest);
    assert!(!is_lot_free(&world, &plans, 4), "a chest under the cloth");
    assert!(is_lot_free(&world, &plans, 5), "and beside the office");
    put(&mut world, cellar, BlockKind::Air);
    // A block that the town has in this very place is not his either.
    put(&mut world, plans.1.bell(), BlockKind::Bell);
    assert!(is_lot_free(&world, &plans, 15));
  }

  #[test]
  fn r642_the_whole_town_goes_into_old_land_but_for_the_gates() {
    let c = Content::get();
    let g = end_generator();
    let plans = plans_of(&g);
    let mut world = old_land(&plans);
    let chunks: Vec<ChunkPos> = plans.1.chunks().positions().collect();
    for &pos in &chunks {
      for (at, state, _) in stones_for(&world, &plans.1, ALL_OPEN, pos) {
        world
          .set_block(at, state, SetBlockFlags::RAW)
          .expect("the land is loaded");
      }
    }
    let gates = gate_cells(&plans.1, c);
    for &pos in &chunks {
      for (at, state, _) in plans.1.cells_in(pos, c) {
        let there = world.block(at) == Some(state);
        assert_eq!(there, !gates.contains(&at), "{at:?}");
      }
      let more = stones_for(&world, &plans.1, ALL_OPEN, pos);
      assert!(more.is_empty(), "{pos:?} is done: {more:?}");
      assert!(stands(&world, &plans, pos), "{pos:?}");
    }
  }

  #[test]
  fn r642_a_gate_that_is_there_first_does_not_pass_for_the_town() {
    let c = Content::get();
    let g = end_generator();
    let plans = plans_of(&g);
    let town = plans.1;
    let mut world = old_land(&plans);
    let chunks: Vec<ChunkPos> = town.chunks().positions().collect();
    let done = |world: &World| -> Vec<bool> {
      chunks.iter().map(|&pos| stands(world, &plans, pos)).collect()
    };
    let before = done(&world);
    for gate in [EndGate::Home, EndGate::Old] {
      for (at, state) in town.gate(gate, 0, c) {
        world
          .set_block(at, state, SetBlockFlags::RAW)
          .expect("the land is loaded");
      }
    }
    assert_eq!(done(&world), before);
    // The way from one gate to the other still comes: five of these six
    // columns have their brick.
    let (arrival, _) = town.arrival(0);
    let mut way = 0;
    for x in 8..=13 {
      let at = arrival.add(x, -1, -7);
      assert!(!stands(&world, &plans, at.chunk()), "{at:?}");
      let stones = stones_for(&world, &town, 0, at.chunk());
      way += stones.iter().filter(|(cell, _, _)| *cell == at).count();
    }
    assert_eq!(way, 5);
  }

  #[test]
  fn r642_nothing_gives_way_but_air_and_end_stone() {
    let c = Content::get();
    let g = end_generator();
    let plans = plans_of(&g);
    let town = plans.1;
    let mut world = old_land(&plans);
    let stones = |world: &World, open: u32, at: BlockPos| -> Vec<BlockPos> {
      let list = stones_for(world, &town, open, at.chunk());
      list.into_iter().map(|(at, _, _)| at).collect()
    };
    // A shut lot gets nothing.
    let log = town.log();
    assert!(stones(&world, ALL_OPEN, log).contains(&log));
    let office = town.lot(5).expect("the office");
    let shut = stones(&world, ALL_OPEN & !(1 << 5), log);
    assert!(!shut.iter().any(|at| office.contains(*at)));
    // In an open one his stone stays where it is.
    put(&mut world, log, BlockKind::Rock(RockKind::Cobblestone));
    assert!(!stones(&world, ALL_OPEN, log).contains(&log));
    // A way does not close a hole, and a lantern wants its whole room.
    let ground = town.cloth().y - 1;
    let gates = town.gate(EndGate::Home, 0, c);
    let chunks = town.chunks();
    let ways: Vec<Stone> = chunks
      .positions()
      .flat_map(|pos| town.cells_in(pos, c))
      .filter(|(at, _, _)| town.lot_of(*at) == WAYS)
      .filter(|(at, _, _)| gates.iter().all(|(gate, _)| gate != at))
      .collect();
    let find = |wanted: &dyn Fn(BlockPos, BlockKind) -> bool| -> BlockPos {
      let mut cells = ways.iter();
      cells
        .find(|(at, state, _)| wanted(*at, c.blocks.kind_of(*state)))
        .map(|(at, _, _)| *at)
        .expect("the town has such a cell")
    };
    let brick = find(&|at, _| at.y == ground);
    assert!(stones(&world, 0, brick).contains(&brick));
    put(&mut world, brick, BlockKind::Air);
    assert!(!stones(&world, 0, brick).contains(&brick));
    let lantern = find(&|_, kind| kind == BlockKind::Lantern);
    let post = lantern.add(0, -1, 0);
    let list = stones(&world, 0, post);
    assert!(list.contains(&post) && list.contains(&lantern));
    put(&mut world, lantern, BlockKind::Torch);
    let list = stones(&world, 0, post);
    assert!(!list.contains(&post) && !list.contains(&lantern));
  }
}
