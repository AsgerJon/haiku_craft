//! Water and lava flow, mixing, and lava fire (Spec 5.2); free
//! functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{fire_spread, World};
use haiku_content::{
  BlockKind, BlockStateId, FluidKind, FluidState, PropertyKey, StateFlags,
};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Water tick delay in ticks (Spec 5.2.2 (L1871)).
pub(crate) const WATER_DELAY: u32 = 5;

/// Lava tick delay in the Overworld in ticks (Spec 5.2.2 (L1871)).
pub(crate) const LAVA_DELAY: u32 = 30;

/// Lava tick delay in the Nether in ticks, its "fast lava" (Spec 5.2.2
/// (L1871, L1876), R249).
const FAST_LAVA_DELAY: u32 = 10;

/// Amount Nether lava loses per block, as water (Spec 5.2.2 (L1872),
/// R249).
const FAST_LAVA_DROP: u8 = 1;

/// Distance Nether lava searches for a drop, as water (Spec 5.2.2
/// (L1874), R249).
const FAST_LAVA_SLOPE: u32 = 4;

/// Amount water loses per block of horizontal travel (Spec 5.2.2
/// (L1872)).
const WATER_DROP: u8 = 1;

/// Amount Overworld lava loses per block (Spec 5.2.2 (L1872)).
const LAVA_DROP: u8 = 2;

/// Distance water searches for a downhill drop (Spec 5.2.2 (L1874)).
const WATER_SLOPE: u32 = 4;

/// Distance Overworld lava searches for a drop (Spec 5.2.2 (L1874)).
const LAVA_SLOPE: u32 = 2;

/// Rising lava waits this many times longer (Spec 5.2.2 (L1878)).
const LAVA_SLOWDOWN: u32 = 4;

/// Rising lava slows down unless a roll below this hits 0, a 3 in 4
/// chance (Spec 5.2.2 (L1878)).
const LAVA_SLOWDOWN_ROLL: u32 = 4;

/// Horizontal source neighbours that make a flowing cell a source
/// (Spec 5.2.3 (L1884)).
const SOURCES_TO_CONVERT: usize = 2;

/// Horizontal source neighbours that let a source over a drop also
/// spread sideways (Spec 5.2.3 (L1886)).
const SOURCES_TO_WIDEN: usize = 3;

/// The amount of a full cell (Spec 5.2.1 (L1857)).
const FULL: u8 = 8;

/// Most lava fire attempts upward, drawn 0 to 2 (Spec 5.2.5 (L1907)).
const LAVA_FIRE_ATTEMPTS: u32 = 3;

/// Cells sampled around lava when no upward attempt is drawn (Spec
/// 5.2.5 (L1907); the count is APPROX).
const LAVA_FIRE_SAMPLES: u32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The tick delay of a fluid; `fast` is the dimension's fast lava (the
/// Nether, Spec 5.2.2 (L1876)).
pub(crate) fn delay(kind: FluidKind, fast: bool) -> u32 {
  match kind {
    FluidKind::Water => WATER_DELAY,
    FluidKind::Lava if fast => FAST_LAVA_DELAY,
    FluidKind::Lava => LAVA_DELAY,
  }
}

/// The amount a fluid loses per block of sideways travel.
fn drop_off(kind: FluidKind, fast: bool) -> u8 {
  match kind {
    FluidKind::Water => WATER_DROP,
    FluidKind::Lava if fast => FAST_LAVA_DROP,
    FluidKind::Lava => LAVA_DROP,
  }
}

/// How far a fluid looks for a drop.
fn slope(kind: FluidKind, fast: bool) -> u32 {
  match kind {
    FluidKind::Water => WATER_SLOPE,
    FluidKind::Lava if fast => FAST_LAVA_SLOPE,
    FluidKind::Lava => LAVA_SLOPE,
  }
}

/// Schedules the fluid update of the cell holding `s`.
pub(crate) fn schedule(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let kind = w
    .content()
    .blocks
    .info(s)
    .fluid
    .expect("schedule a fluid cell")
    .kind;
  let fast = w.dimension.ultrawarm;
  w.schedule_state(pos, s, delay(kind, fast));
}

/// One fluid update (Spec 5.2.3): recompute a flowing cell, then flow
/// down or spread sideways.
pub(crate) fn fluid_tick(w: &mut World, pos: BlockPos) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  let Some(fluid) = w.content().blocks.info(s).fluid else {
    return;
  };
  if w.kind_of(s) == BlockKind::Lava && lava_meets_water(w, pos) {
    return;
  }
  let mut current = fluid;
  if is_fluid_block(w, s) && !fluid.is_source() {
    match incoming(w, pos, fluid.kind) {
      None => {
        w.put(pos, BlockStateId::AIR);
        return;
      }
      Some(f) if f != fluid => {
        let rising = f.height() > fluid.height();
        if fluid.kind == FluidKind::Lava
          && rising
          && w.rng().below(LAVA_SLOWDOWN_ROLL) != 0
        {
          let wait = delay(FluidKind::Lava, w.dimension.ultrawarm);
          w.schedule_state(pos, s, wait * LAVA_SLOWDOWN);
          return;
        }
        let new = fluid_block(w, f);
        w.put(pos, new);
        current = f;
      }
      Some(_) => {}
    }
  }
  spread(w, pos, current);
}

/// What a flowing cell becomes from its neighbours (Spec 5.2.3 step
/// 1); `None` when nothing feeds it.
fn incoming(
  w: &World,
  pos: BlockPos,
  kind: FluidKind,
) -> Option<FluidState> {
  let mut sources = 0;
  let mut best = 0_u8;
  for d in Direction::HORIZONTAL {
    if let Some(f) = w.fluid(pos.offset(d)) {
      if f.kind != kind {
        continue;
      }
      if f.is_source() {
        sources += 1;
      }
      best = best.max(f.amount);
    }
  }
  if sources >= SOURCES_TO_CONVERT && conversion_on(w, kind) {
    let below = pos.offset(Direction::Down);
    let solid = w
      .info_at(below)
      .is_some_and(|i| i.flags.contains(StateFlags::MOTION_BLOCKING));
    let source_below = w
      .fluid(below)
      .is_some_and(|f| f.kind == kind && f.is_source());
    if solid || source_below {
      return Some(FluidState::source(kind));
    }
  }
  if w
    .fluid(pos.offset(Direction::Up))
    .is_some_and(|f| f.kind == kind)
  {
    return Some(FluidState {
      kind,
      amount: FULL,
      falling: true,
    });
  }
  let amount = best.saturating_sub(drop_off(kind, w.dimension.ultrawarm));
  (amount > 0).then_some(FluidState {
    kind,
    amount,
    falling: false,
  })
}

/// Whether the source conversion rule of `kind` is on (Spec 5.1).
fn conversion_on(w: &World, kind: FluidKind) -> bool {
  match kind {
    FluidKind::Water => w.rules.water_source_conversion,
    FluidKind::Lava => w.rules.lava_source_conversion,
  }
}

/// Flow down first, sideways when the cell below cannot take the fluid
/// or a source has three source neighbours (Spec 5.2.3 steps 3 to 5).
fn spread(w: &mut World, pos: BlockPos, f: FluidState) {
  let below = pos.offset(Direction::Down);
  if hole(w, below, f.kind) {
    if enterable(w, below, f.kind) {
      let falling = FluidState {
        kind: f.kind,
        amount: FULL,
        falling: true,
      };
      flow_into(w, below, falling, Direction::Down);
    }
    let around = Direction::HORIZONTAL
      .iter()
      .filter(|&&d| {
        w.fluid(pos.offset(d))
          .is_some_and(|n| n.kind == f.kind && n.is_source())
      })
      .count();
    if !(f.is_source() && around >= SOURCES_TO_WIDEN) {
      return;
    }
  }
  let amount = if f.falling { FULL } else { f.amount };
  let next = amount.saturating_sub(drop_off(f.kind, w.dimension.ultrawarm));
  if next == 0 {
    return;
  }
  let flowing = FluidState {
    kind: f.kind,
    amount: next,
    falling: false,
  };
  for d in downhill(w, pos, f.kind) {
    flow_into(w, pos.offset(d), flowing, d);
  }
}

/// Whether fluid falls into `p`: it is open or already holds the same
/// fluid (Spec 5.2.3 step 3).
fn hole(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  enterable(w, p, kind) || w.fluid(p).is_some_and(|f| f.kind == kind)
}

/// Whether fluid of `kind` may move into `p`: air, a washable or
/// replaceable block, a weaker flowing cell of the same fluid, or the
/// other fluid (which mixes). Waterlogged blocks and walls refuse.
fn enterable(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  if !w.is_loaded(p) {
    return false;
  }
  let s = w.block(p).expect("loaded");
  let info = w.content().blocks.info(s);
  match info.fluid {
    Some(f) if is_fluid_block(w, s) => f.kind != kind || !f.is_source(),
    Some(_) => false,
    None => info.flags.intersects(
      StateFlags::AIR
        .union(StateFlags::REPLACEABLE)
        .union(StateFlags::WASHABLE),
    ),
  }
}

/// The directions to spread in: those with the shortest path to a
/// drop within the slope distance, else every open one (Spec 5.2.3
/// step 5).
fn downhill(w: &World, pos: BlockPos, kind: FluidKind) -> Vec<Direction> {
  let mut best = u32::MAX;
  let mut dirs = Vec::new();
  let mut open = Vec::new();
  for d in Direction::HORIZONTAL {
    let n = pos.offset(d);
    if !enterable(w, n, kind) {
      continue;
    }
    open.push(d);
    let reach = slope(kind, w.dimension.ultrawarm);
    let dist = drop_distance(w, n, d, 0, reach, kind);
    if dist < best {
      best = dist;
      dirs.clear();
    }
    if dist == best && dist != u32::MAX {
      dirs.push(d);
    }
  }
  if dirs.is_empty() {
    open
  } else {
    dirs
  }
}

/// Steps from `p` (reached moving `from`) to the nearest drop, or
/// `u32::MAX` beyond `max` steps.
fn drop_distance(
  w: &World,
  p: BlockPos,
  from: Direction,
  depth: u32,
  max: u32,
  kind: FluidKind,
) -> u32 {
  if hole(w, p.offset(Direction::Down), kind) {
    return depth;
  }
  if depth + 1 >= max {
    return u32::MAX;
  }
  let mut best = u32::MAX;
  for d in Direction::HORIZONTAL {
    if d == from.opposite() {
      continue;
    }
    let n = p.offset(d);
    if enterable(w, n, kind) {
      best = best.min(drop_distance(w, n, d, depth + 1, max, kind));
    }
  }
  best
}

/// Moves fluid `f` into `p` from direction `dir` (Spec 5.2.1, 5.2.4).
fn flow_into(w: &mut World, p: BlockPos, f: FluidState, dir: Direction) {
  if !enterable(w, p, f.kind) {
    return;
  }
  let s = w.block(p).expect("enterable cells are loaded");
  if let Some(existing) = w.content().blocks.info(s).fluid {
    if existing.kind != f.kind {
      if f.kind == FluidKind::Lava && dir == Direction::Down {
        // Lava flowing down into water makes stone (Spec 5.2.4 [L1899]).
        let stone =
          w.state_of(BlockKind::Rock(haiku_content::RockKind::Stone));
        w.put(p, stone);
      } else if f.kind == FluidKind::Water {
        lava_meets_water(w, p);
      }
      return;
    }
    let stronger =
      (f.falling && !existing.falling) || f.amount > existing.amount;
    if !stronger {
      return;
    }
  } else if s != BlockStateId::AIR {
    // Flowing fluid washes weak blocks away (Spec 5.2.1 [L1862]).
    w.drop_items_of(p, s);
  }
  let new = fluid_block(w, f);
  w.put(p, new);
}

/// Lava touched by water on any side but below becomes obsidian (a
/// source) or cobblestone (Spec 5.2.4 (L1897-L1898)); true when it
/// changed.
pub(crate) fn lava_meets_water(w: &mut World, pos: BlockPos) -> bool {
  let Some(lava) = w.fluid(pos) else {
    return false;
  };
  if lava.kind != FluidKind::Lava {
    return false;
  }
  let touched = [
    Direction::Up,
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
  ]
  .iter()
  .any(|&d| {
    w.fluid(pos.offset(d))
      .is_some_and(|f| f.kind == FluidKind::Water)
  });
  if !touched {
    return false;
  }
  let result = if lava.is_source() {
    BlockKind::Obsidian
  } else {
    BlockKind::Rock(haiku_content::RockKind::Cobblestone)
  };
  let s = w.state_of(result);
  w.put(pos, s);
  true
}

/// The fluid block state that stores `f`.
fn fluid_block(w: &World, f: FluidState) -> BlockStateId {
  let kind = match f.kind {
    FluidKind::Water => BlockKind::Water,
    FluidKind::Lava => BlockKind::Lava,
  };
  w.with(w.state_of(kind), PropertyKey::Level, f.level())
}

/// Whether `s` is a Water or Lava block (not a waterlogged block).
fn is_fluid_block(w: &World, s: BlockStateId) -> bool {
  matches!(w.kind_of(s), BlockKind::Water | BlockKind::Lava)
}

/// The flow direction at `pos` from the surface heights of its
/// neighbours; a fluid cell under the same fluid adds a full downward
/// push (Spec 5.2.7 (L1924)). Zero for a still or empty cell.
pub(crate) fn flow_vector(w: &World, pos: BlockPos) -> Vec3 {
  let Some(f) = w.fluid(pos) else {
    return Vec3::ZERO;
  };
  let own = f64::from(f.height());
  let mut flow = Vec3::ZERO;
  for d in Direction::HORIZONTAL {
    let n = pos.offset(d);
    let (dx, _, dz) = d.offset();
    let dir = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
    let diff = match w.fluid(n) {
      Some(o) if o.kind == f.kind => own - f64::from(o.height()),
      Some(_) => continue,
      None => {
        let open = w
          .info_at(n)
          .is_some_and(|i| !i.flags.contains(StateFlags::MOTION_BLOCKING));
        if !open {
          continue;
        }
        match w.fluid(n.offset(Direction::Down)) {
          Some(o) if o.kind == f.kind => own - f64::from(o.height()) + 1.0,
          _ => continue,
        }
      }
    };
    flow = flow + dir * diff;
  }
  if w
    .fluid(pos.offset(Direction::Up))
    .is_some_and(|o| o.kind == f.kind)
  {
    flow = flow + Vec3::new(0.0, -1.0, 0.0);
  }
  if flow.length_sq() == 0.0 {
    Vec3::ZERO
  } else {
    flow.normalized()
  }
}

/// Lava setting fire to its surroundings on a random tick (Spec 5.2.5
/// (L1907)).
pub(crate) fn lava_random_tick(
  w: &mut World,
  pos: BlockPos,
  players: &[Vec3],
) {
  if !fire_spread::fire_may_spread(w, pos, players) {
    return;
  }
  let attempts = w.rng().below(LAVA_FIRE_ATTEMPTS);
  if attempts > 0 {
    let mut p = pos;
    for _ in 0..attempts {
      let dx = w.rng().range_i32(-1, 1);
      let dz = w.rng().range_i32(-1, 1);
      p = p.add(dx, 1, dz);
      if !w.is_loaded(p) {
        return;
      }
      let s = w.block(p).expect("loaded");
      if s == BlockStateId::AIR {
        if Direction::ALL.iter().any(|&d| lava_ignites(w, p.offset(d))) {
          fire_spread::place_fire(w, p, 0);
          return;
        }
      } else if w
        .content()
        .blocks
        .info(s)
        .flags
        .contains(StateFlags::MOTION_BLOCKING)
      {
        return;
      }
    }
  } else {
    for _ in 0..LAVA_FIRE_SAMPLES {
      let dx = w.rng().range_i32(-1, 1);
      let dz = w.rng().range_i32(-1, 1);
      let p = pos.add(dx, 0, dz);
      if !w.is_loaded(p) || !w.is_loaded(p.offset(Direction::Up)) {
        return;
      }
      if w.block(p.offset(Direction::Up)) == Some(BlockStateId::AIR)
        && lava_ignites(w, p)
      {
        fire_spread::place_fire(w, p.offset(Direction::Up), 0);
      }
    }
  }
}

/// Whether lava can set the block at `p` alight (Spec 4.1.5 (L1496)).
fn lava_ignites(w: &World, p: BlockPos) -> bool {
  let Some(s) = w.block(p) else {
    return false;
  };
  let blocks = &w.content().blocks;
  let def = blocks.def(blocks.block_of(s));
  def.ignited_by_lava
    && !blocks.info(s).flags.contains(StateFlags::WATERLOGGED)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind, SURFACE};
  use crate::World;
  use haiku_content::RockKind;

  /// Runs `n` game ticks of scheduled block updates.
  fn run(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    w.rules.random_tick_speed = 0;
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  fn at(x: i32, z: i32) -> BlockPos {
    BlockPos::new(x, SURFACE + 1, z)
  }

  fn amount(w: &World, p: BlockPos) -> Option<u8> {
    w.fluid(p).map(|f| f.amount)
  }

  #[test]
  fn spec_5_2_2_tick_delays() {
    assert_eq!(delay(FluidKind::Water, false), 5);
    assert_eq!(delay(FluidKind::Lava, false), 30);
    assert_eq!(delay(FluidKind::Water, true), 5);
    assert_eq!(delay(FluidKind::Lava, true), 10);
  }

  #[test]
  fn spec_5_2_2_water_reaches_7_blocks() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5 * 10);
    for i in 1..=7 {
      assert_eq!(amount(&w, at(i, 0)), Some(8 - i as u8), "block {i}");
    }
    assert_eq!(amount(&w, at(8, 0)), None);
    assert_eq!(amount(&w, at(4, 3)), Some(1));
  }

  #[test]
  fn spec_5_2_2_lava_reaches_3_blocks() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    run(&mut w, 30 * 30);
    assert_eq!(amount(&w, at(1, 0)), Some(6));
    assert_eq!(amount(&w, at(2, 0)), Some(4));
    assert_eq!(amount(&w, at(3, 0)), Some(2));
    assert_eq!(amount(&w, at(4, 0)), None);
  }

  #[test]
  fn spec_5_2_3_removed_source_dries_up() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 50);
    put_kind(&mut w, at(0, 0), BlockKind::Air);
    run(&mut w, 200);
    for i in 0..=7 {
      assert_eq!(amount(&w, at(i, 0)), None, "block {i}");
    }
  }

  #[test]
  fn spec_5_2_3_two_sources_make_a_third() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    put_kind(&mut w, at(2, 0), BlockKind::Water);
    run(&mut w, 30);
    assert!(w.fluid(at(1, 0)).is_some_and(|f| f.is_source()));
  }

  #[test]
  fn spec_5_2_3_lava_does_not_convert_by_default() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    put_kind(&mut w, at(2, 0), BlockKind::Lava);
    run(&mut w, 300);
    assert!(w.fluid(at(1, 0)).is_some_and(|f| !f.is_source()));
  }

  #[test]
  fn spec_5_2_3_water_prefers_the_way_down() {
    let mut w = flat_world();
    put_kind(&mut w, at(2, 0).offset(Direction::Down), BlockKind::Air);
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(amount(&w, at(1, 0)), Some(7));
    assert_eq!(amount(&w, at(-1, 0)), None);
    assert_eq!(amount(&w, at(0, 1)), None);
  }

  #[test]
  fn spec_5_2_4_water_on_lava_makes_obsidian_and_cobblestone() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    put_kind(&mut w, at(1, 0), BlockKind::Water);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Obsidian));
    let mut w = flat_world();
    let lava = w.state_of(BlockKind::Lava);
    let flowing = w.with(lava, PropertyKey::Level, 2);
    w.set_block(at(0, 0), flowing, crate::SetBlockFlags::DEFAULT)
      .expect("loaded");
    put_kind(&mut w, at(0, 1), BlockKind::Water);
    assert_eq!(
      w.kind_at(at(0, 0)),
      Some(BlockKind::Rock(RockKind::Cobblestone))
    );
  }

  #[test]
  fn spec_5_2_4_lava_falling_into_water_makes_stone() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    put_kind(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Lava);
    run(&mut w, 31);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Rock(RockKind::Stone)));
  }

  #[test]
  fn spec_5_2_1_flowing_water_washes_plants_away() {
    let mut w = flat_world();
    put_kind(&mut w, at(1, 0), BlockKind::ShortGrass);
    w.drain_events();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(w.kind_at(at(1, 0)), Some(BlockKind::Water));
  }

  #[test]
  fn spec_5_2_7_flow_points_downstream() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 50);
    let v = w.fluid_flow(at(3, 0));
    assert!(v.x > 0.5, "{v:?}");
    assert_eq!(w.fluid_flow(at(20, 20)), Vec3::ZERO);
  }

  #[test]
  fn spec_5_2_5_lava_fire_attempts_are_0_to_2() {
    assert_eq!(LAVA_FIRE_ATTEMPTS - 1, 2);
  }

  #[test]
  fn spec_5_2_2_drop_off_and_slope_distances() {
    assert_eq!(drop_off(FluidKind::Water, false), 1);
    assert_eq!(drop_off(FluidKind::Lava, false), 2);
    assert_eq!(slope(FluidKind::Water, false), 4);
    assert_eq!(slope(FluidKind::Lava, false), 2);
    // The Nether's fast lava travels as water does (L1872, L1874).
    assert_eq!(drop_off(FluidKind::Lava, true), 1);
    assert_eq!(slope(FluidKind::Lava, true), 4);
  }

  #[test]
  fn spec_5_2_2_rising_lava_waits_4_times_with_chance_3_in_4() {
    assert_eq!(LAVA_SLOWDOWN, 4);
    assert_eq!(LAVA_SLOWDOWN_ROLL - 1, 3);
  }

  #[test]
  fn spec_5_2_3_conversion_needs_2_sources_widening_3() {
    assert_eq!(SOURCES_TO_CONVERT, 2);
    assert_eq!(SOURCES_TO_WIDEN, 3);
  }
}
