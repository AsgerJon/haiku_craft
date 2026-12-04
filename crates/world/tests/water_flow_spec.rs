//! Water flow checks against the water flow document
//! (`textures/Cleanroom specification water flow.md`, sections 4 to 7
//! and the scenarios of section 12). Written against the public API of
//! haiku_world, haiku_content and haiku_core only.
//!
//! Tick 0 is the moment the water is placed. Each call of `run` with 1
//! is one game tick, so `run(&mut w, 5)` after a placement reaches tick
//! 5. Every test collects its mismatches and panics with all of them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, Content, RockKind};
use haiku_core::{BlockPos, ChunkPos, DimensionType, Rng};
use haiku_world::{Chunk, SetBlockFlags, World};
use std::collections::BTreeMap;
use std::fmt::Debug;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of every test world (any value; the flow uses no randomness
/// on water).
const SEED: u64 = 0x0f10;

/// A cell as (x, y, z).
type Cell = (i32, i32, i32);

/// The water at a cell: amount and whether it falls. A source is (8,
/// false), falling water (8, true).
type Water = (u8, bool);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records a mismatch unless `got` equals `want`.
fn check<T>(fails: &mut Vec<String>, what: &str, got: T, want: T)
where
  T: PartialEq + Debug,
{
  if got != want {
    fails.push(format!("{what}: want {want:?}, got {got:?}"));
  }
}

/// Panics with every recorded mismatch, if there are any.
fn report(id: &str, fails: &[String]) {
  if !fails.is_empty() {
    panic!("{id}: {}", fails.join(" ; "));
  }
}

/// The nine chunks around the origin; all of them are ticked.
fn nine() -> Vec<ChunkPos> {
  let mut out = Vec::new();
  for x in -1..=1 {
    for z in -1..=1 {
      out.push(ChunkPos::new(x, z));
    }
  }
  out
}

/// An Overworld of nine finished chunks with random ticks off, so that
/// only water acts.
fn world() -> World {
  let heights = DimensionType::OVERWORLD.heights;
  let chunks = nine();
  let mut w = World::new(SEED as i64, Rng::new(SEED), Content::get());
  for &pos in &chunks {
    w.insert_chunk(Chunk::new(pos, heights));
  }
  for &pos in &chunks {
    w.finish_chunk(pos);
  }
  w.rules.random_tick_speed = 0;
  w
}

/// The default state of stone.
fn stone() -> BlockStateId {
  Content::get()
    .blocks
    .default_state(BlockKind::Rock(RockKind::Stone))
}

/// The default state of a water source.
fn water() -> BlockStateId {
  Content::get().blocks.default_state(BlockKind::Water)
}

/// Writes `s` into the box `lo..=hi` with no follow-up work: scenery.
fn fill(w: &mut World, lo: Cell, hi: Cell, s: BlockStateId) {
  for x in lo.0..=hi.0 {
    for y in lo.1..=hi.1 {
      for z in lo.2..=hi.2 {
        let p = BlockPos::new(x, y, z);
        w.set_block(p, s, SetBlockFlags::RAW).expect("a loaded cell");
      }
    }
  }
}

/// Writes `s` at one cell with the neighbour work, as a placement does.
fn set(w: &mut World, c: Cell, s: BlockStateId) {
  let p = BlockPos::new(c.0, c.1, c.2);
  w.set_block(p, s, SetBlockFlags::DEFAULT).expect("a loaded cell");
}

/// Two layers of stone, at y 62 and 63, over the box of x and z given.
fn floor(w: &mut World, x: (i32, i32), z: (i32, i32)) {
  fill(w, (x.0, 62, z.0), (x.1, 63, z.1), stone());
}

/// Runs `ticks` game ticks of scheduled updates.
fn run(w: &mut World, ticks: u32) {
  let chunks = nine();
  for _ in 0..ticks {
    w.tick_clock();
    w.tick_blocks(&chunks, &[]);
  }
}

/// The water of every cell in the box `lo..=hi`.
fn water_map(w: &World, lo: Cell, hi: Cell) -> BTreeMap<Cell, Water> {
  let mut out = BTreeMap::new();
  for x in lo.0..=hi.0 {
    for y in lo.1..=hi.1 {
      for z in lo.2..=hi.2 {
        let p = BlockPos::new(x, y, z);
        if let Some(f) = w.fluid(p) {
          out.insert((x, y, z), (f.amount, f.falling));
        }
      }
    }
  }
  out
}

/// The amount of the water at `c`, None where there is none.
fn amount(w: &World, c: Cell) -> Option<u8> {
  w.fluid(BlockPos::new(c.0, c.1, c.2)).map(|f| f.amount)
}

/// Whether `c` holds a source.
fn is_source(w: &World, c: Cell) -> bool {
  w.fluid(BlockPos::new(c.0, c.1, c.2))
    .is_some_and(|f| f.is_source())
}

/// Records a mismatch between the wanted and the actual water map.
fn check_map(
  fails: &mut Vec<String>,
  what: &str,
  got: &BTreeMap<Cell, Water>,
  want: &[(Cell, Water)],
) {
  let want: BTreeMap<Cell, Water> = want.iter().copied().collect();
  check(fails, what, got, &want);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

/// T1: one source on a large floor. The ring at step distance d appears at
/// tick 5d and nowhere before it, the amount at d is 8 - d, and the result
/// is a diamond of 113 cells.
#[test]
fn wf_t01_source_on_a_floor_spreads_in_a_diamond_of_113() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  set(&mut w, (0, 64, 0), water());
  let mut first: BTreeMap<(i32, i32), u64> = BTreeMap::new();
  for t in 1..=40_u64 {
    run(&mut w, 1);
    for x in -8..=8 {
      for z in -8..=8 {
        if w.fluid(BlockPos::new(x, 64, z)).is_some() {
          first.entry((x, z)).or_insert(t);
        }
      }
    }
  }
  check(&mut f, "source at the centre", is_source(&w, (0, 64, 0)), true);
  let mut count = 0_u32;
  for x in -8_i32..=8 {
    for z in -8_i32..=8 {
      let d = x.abs() + z.abs();
      let got = amount(&w, (x, 64, z));
      if got.is_some() {
        count += 1;
      }
      if d == 0 {
        continue;
      }
      let when = first.get(&(x, z)).copied();
      let tick = if d <= 7 { Some(5 * d as u64) } else { None };
      check(&mut f, &format!("first tick at ({x},{z})"), when, tick);
      let want = if d <= 7 { Some((8 - d) as u8) } else { None };
      check(&mut f, &format!("amount at ({x},{z})"), got, want);
    }
  }
  check(&mut f, "water cells at tick 40", count, 113);
  report("wf_t01", &f);
}

/// T2: a settled flow loses its source. From tick 6 on no amount rises,
/// and all the water goes.
///
/// Ruling (2026-12-02): section 6.4 of the water spec governs. Five ticks
/// after the source is removed, the emptied source cell refills with
/// flowing water of amount 6 on an open floor. From then on no amount
/// increases anywhere. All the water must still vanish, and no isolated
/// cell may remain.
#[test]
fn wf_t02_removed_source_recedes_to_nothing() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  let src: Cell = (0, 64, 0);
  set(&mut w, src, water());
  run(&mut w, 40);
  set(&mut w, src, BlockStateId::AIR);
  let lo = (-10, 64, -10);
  let hi = (10, 64, 10);
  let mut prev = water_map(&w, lo, hi);
  let mut gone = false;
  for t in 1..=1500_u32 {
    run(&mut w, 1);
    let now = water_map(&w, lo, hi);
    for (cell, got) in &now {
      match prev.get(cell) {
        Some(before) if t >= 6 && got.0 > before.0 => f.push(format!(
          "tick {t}: {cell:?} rose from {before:?} to {got:?}"
        )),
        Some(_) => {}
        None if t == 5 && *cell == src => {}
        None => f.push(format!(
          "tick {t}: {cell:?} is {got:?} from dry"
        )),
      }
    }
    if t == 5 {
      check(
        &mut f,
        "removed source cell at tick 5",
        now.get(&src).copied(),
        Some((6, false)),
      );
    }
    prev = now;
    if prev.is_empty() {
      gone = true;
      break;
    }
  }
  check(&mut f, "all water gone", gone, true);
  report("wf_t02", &f);
}

/// T3: a channel one cell wide, a source at its closed end. Seven cells
/// hold 7 down to 1, and the eighth stays dry.
#[test]
fn wf_t03_channel_runs_seven_cells_and_the_eighth_stays_dry() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-2, 10), (-2, 2));
  fill(&mut w, (-1, 64, 1), (10, 64, 1), stone());
  fill(&mut w, (-1, 64, -1), (10, 64, -1), stone());
  set(&mut w, (-1, 64, 0), stone());
  set(&mut w, (0, 64, 0), water());
  run(&mut w, 60);
  for x in 1..=7 {
    let got = amount(&w, (x, 64, 0));
    check(&mut f, &format!("amount at x={x}"), got, Some(8 - x as u8));
  }
  for x in 8..=10 {
    check(&mut f, &format!("dry at x={x}"), amount(&w, (x, 64, 0)), None);
  }
  report("wf_t03", &f);
}

/// T4: a source on a floor with the floor cell 3 steps east missing. Water
/// goes east only: 7, 6, 5 over the gap, then falling water below.
#[test]
fn wf_t04_gap_three_steps_east_sends_water_east_only() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  set(&mut w, (3, 63, 0), BlockStateId::AIR);
  set(&mut w, (0, 64, 0), water());
  run(&mut w, 60);
  let got = water_map(&w, (-8, 59, -8), (8, 66, 8));
  check_map(
    &mut f,
    "water after 60 ticks",
    &got,
    &[
      ((0, 64, 0), (8, false)),
      ((1, 64, 0), (7, false)),
      ((2, 64, 0), (6, false)),
      ((3, 64, 0), (5, false)),
      ((3, 63, 0), (8, true)),
    ],
  );
  report("wf_t04", &f);
}

/// T4b: as T4, with the missing floor cell 5 steps east. Water still
/// appears only to the east, at tick 5 on the first cell alone. The
/// flow then runs to the gap and falls into it.
#[test]
fn wf_t04b_gap_five_steps_east_sends_water_east_only() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  set(&mut w, (5, 63, 0), BlockStateId::AIR);
  set(&mut w, (0, 64, 0), water());
  run(&mut w, 5);
  let early = water_map(&w, (-8, 59, -8), (8, 66, 8));
  check_map(
    &mut f,
    "water at tick 5",
    &early,
    &[((0, 64, 0), (8, false)), ((1, 64, 0), (7, false))],
  );
  run(&mut w, 75);
  let got = water_map(&w, (-8, 59, -8), (8, 66, 8));
  check_map(
    &mut f,
    "water after 80 ticks",
    &got,
    &[
      ((0, 64, 0), (8, false)),
      ((1, 64, 0), (7, false)),
      ((2, 64, 0), (6, false)),
      ((3, 64, 0), (5, false)),
      ((4, 64, 0), (4, false)),
      ((5, 64, 0), (3, false)),
      ((5, 63, 0), (8, true)),
    ],
  );
  report("wf_t04b", &f);
}

/// T5: as T4, with the missing floor cell 6 steps east. The gap lies
/// outside the search, so at tick 5 water appears on all four sides.
#[test]
fn wf_t05_gap_six_steps_east_spreads_on_all_four_sides() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  set(&mut w, (6, 63, 0), BlockStateId::AIR);
  set(&mut w, (0, 64, 0), water());
  run(&mut w, 5);
  let got = water_map(&w, (-8, 59, -8), (8, 66, 8));
  check_map(
    &mut f,
    "water at tick 5",
    &got,
    &[
      ((0, 64, 0), (8, false)),
      ((1, 64, 0), (7, false)),
      ((-1, 64, 0), (7, false)),
      ((0, 64, 1), (7, false)),
      ((0, 64, -1), (7, false)),
    ],
  );
  report("wf_t05", &f);
}

/// T6: a source in mid-air far above a floor. At tick 5 falling water is
/// below it and nothing is beside it. At tick 10 flowing water of 7 is on
/// its four sides.
#[test]
fn wf_t06_source_in_mid_air_falls_then_spreads_from_the_top() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-10, 10), (-10, 10));
  set(&mut w, (0, 80, 0), water());
  run(&mut w, 5);
  let got = water_map(&w, (-3, 79, -3), (3, 82, 3));
  check_map(
    &mut f,
    "water at tick 5",
    &got,
    &[((0, 80, 0), (8, false)), ((0, 79, 0), (8, true))],
  );
  run(&mut w, 5);
  let got = water_map(&w, (-3, 80, -3), (3, 80, 3));
  check_map(
    &mut f,
    "layer y=80 at tick 10",
    &got,
    &[
      ((0, 80, 0), (8, false)),
      ((1, 80, 0), (7, false)),
      ((-1, 80, 0), (7, false)),
      ((0, 80, 1), (7, false)),
      ((0, 80, -1), (7, false)),
    ],
  );
  report("wf_t06", &f);
}

/// T7: a channel on top of a cliff, the source 3 cells from the edge. The
/// water runs to the edge, one flowing cell hangs past it, a column of
/// falling water runs down, and the base spreads 7 cells from 7 to 1.
#[test]
fn wf_t07_channel_over_a_cliff_falls_and_spreads_at_the_base() {
  let mut f = Vec::new();
  let mut w = world();
  fill(&mut w, (-2, 56, -12), (3, 63, 12), stone());
  fill(&mut w, (4, 55, -12), (24, 55, 12), stone());
  fill(&mut w, (-1, 64, 1), (3, 64, 1), stone());
  fill(&mut w, (-1, 64, -1), (3, 64, -1), stone());
  set(&mut w, (-1, 64, 0), stone());
  set(&mut w, (0, 64, 0), water());
  run(&mut w, 200);
  let top = water_map(&w, (0, 64, 0), (4, 64, 0));
  check_map(
    &mut f,
    "channel and the cell past the edge",
    &top,
    &[
      ((0, 64, 0), (8, false)),
      ((1, 64, 0), (7, false)),
      ((2, 64, 0), (6, false)),
      ((3, 64, 0), (5, false)),
      ((4, 64, 0), (4, false)),
    ],
  );
  for y in 56..=63 {
    check(
      &mut f,
      &format!("falling column at y={y}"),
      w.fluid(BlockPos::new(4, y, 0)).map(|s| (s.amount, s.falling)),
      Some((8, true)),
    );
  }
  for k in 0..=6 {
    check(
      &mut f,
      &format!("base amount {k} steps out"),
      amount(&w, (5 + k, 56, 0)),
      Some(7 - k as u8),
    );
  }
  check(&mut f, "dry past the base spread", amount(&w, (12, 56, 0)), None);
  report("wf_t07", &f);
}

/// A basin one cell deep, 2 by 2, with its walls and floor.
fn basin(w: &mut World) {
  fill(w, (-1, 62, -1), (2, 63, 2), stone());
  for x in -1..=2 {
    for z in -1..=2 {
      if x == -1 || x == 2 || z == -1 || z == 2 {
        set(w, (x, 64, z), stone());
      }
    }
  }
}

/// T8: a 2 by 2 basin with sources in two opposite corners. The other
/// two cells are sources by tick 10. Removing any one source puts it
/// back 5 ticks later.
#[test]
fn wf_t08_basin_corner_sources_make_the_other_two_sources() {
  let mut f = Vec::new();
  let corners = [(0, 64, 0), (1, 64, 1), (1, 64, 0), (0, 64, 1)];
  let mut w = world();
  basin(&mut w);
  set(&mut w, (0, 64, 0), water());
  set(&mut w, (1, 64, 1), water());
  run(&mut w, 10);
  for c in corners {
    let got = is_source(&w, c);
    check(&mut f, &format!("source at {c:?} by tick 10"), got, true);
  }
  for c in corners {
    let mut w = world();
    basin(&mut w);
    set(&mut w, (0, 64, 0), water());
    set(&mut w, (1, 64, 1), water());
    run(&mut w, 10);
    set(&mut w, c, BlockStateId::AIR);
    run(&mut w, 4);
    let gone = amount(&w, c);
    check(&mut f, &format!("{c:?} empty 4 ticks after"), gone, None);
    run(&mut w, 1);
    let back = is_source(&w, c);
    check(&mut f, &format!("{c:?} back 5 ticks after"), back, true);
  }
  report("wf_t08", &f);
}

/// T9: a trench one by three and one deep, a source at each end. The
/// middle cell becomes a source.
#[test]
fn wf_t09_trench_middle_cell_becomes_a_source() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-1, 3), (-1, 1));
  fill(&mut w, (0, 64, -1), (2, 64, -1), stone());
  fill(&mut w, (0, 64, 1), (2, 64, 1), stone());
  set(&mut w, (-1, 64, 0), stone());
  set(&mut w, (3, 64, 0), stone());
  set(&mut w, (0, 64, 0), water());
  set(&mut w, (2, 64, 0), water());
  run(&mut w, 10);
  check(&mut f, "middle cell is a source", is_source(&w, (1, 64, 0)), true);
  report("wf_t09", &f);
}

/// T10: as T8, with source creation switched off. The other two cells
/// hold flowing water of 7 and never become sources.
#[test]
fn wf_t10_basin_without_source_creation_keeps_flowing_water() {
  let mut f = Vec::new();
  let mut w = world();
  w.rules.water_source_conversion = false;
  basin(&mut w);
  set(&mut w, (0, 64, 0), water());
  set(&mut w, (1, 64, 1), water());
  run(&mut w, 20);
  for c in [(1, 64, 0), (0, 64, 1)] {
    check(&mut f, &format!("amount at {c:?}"), amount(&w, c), Some(7));
    check(&mut f, &format!("source at {c:?}"), is_source(&w, c), false);
  }
  for t in 0..100 {
    run(&mut w, 1);
    for c in [(1, 64, 0), (0, 64, 1)] {
      if is_source(&w, c) {
        f.push(format!("{c:?} became a source {t} ticks later"));
      }
    }
  }
  report("wf_t10", &f);
}

/// T11: two sources with one cell between them, and that cell stands over
/// air. The middle cell holds flowing water and does not become a source,
/// and water falls from it.
#[test]
fn wf_t11_middle_cell_over_air_is_not_a_source() {
  let mut f = Vec::new();
  let mut w = world();
  floor(&mut w, (-1, 3), (-1, 1));
  fill(&mut w, (1, 63, 0), (1, 63, 0), BlockStateId::AIR);
  fill(&mut w, (0, 64, -1), (2, 64, -1), stone());
  fill(&mut w, (0, 64, 1), (2, 64, 1), stone());
  set(&mut w, (-1, 64, 0), stone());
  set(&mut w, (3, 64, 0), stone());
  set(&mut w, (0, 64, 0), water());
  set(&mut w, (2, 64, 0), water());
  for t in 1..=40 {
    run(&mut w, 1);
    if is_source(&w, (1, 64, 0)) {
      f.push(format!("middle cell is a source at tick {t}"));
    }
  }
  check(
    &mut f,
    "middle cell",
    w.fluid(BlockPos::new(1, 64, 0)).map(|s| (s.amount, s.falling)),
    Some((7, false)),
  );
  check(
    &mut f,
    "falling water below the middle cell",
    w.fluid(BlockPos::new(1, 63, 0)).map(|s| (s.amount, s.falling)),
    Some((8, true)),
  );
  report("wf_t11", &f);
}
