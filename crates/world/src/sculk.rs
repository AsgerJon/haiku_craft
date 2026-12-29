//! The sculk catalyst and what grows from it (the second playtest report of
//! the owner, 28 December 2026, issue 5; R679, R680); free functions serving
//! `World`.
//!
//! A creature or the player dies within 8 blocks of a catalyst: the nearest
//! one blooms, and the experience of the dead goes into the ground where it
//! fell (`feed`). From there a growth (`SculkGrowth`) goes from block to
//! block, turns those that give way into sculk, one for each point, lays
//! veins on the faces beside them, and now and then has a sensor or a
//! shrieker come up. Where there is sculk already it passes over it and goes
//! on at its edge.
//!
//! WHERE NOTHING GROWS. On planks, stone bricks, hoppers and whatever else
//! does not give way, and in a place that belongs to the game, the catalyst
//! blooms all the same, no orbs fall, and the experience is lost: the report
//! has the orbs away whatever the floor is (APPROX for the loss). So is what
//! a growth has left when it finds nothing more within its reach.
//!
//! WHAT IT COSTS. A death asks the index of the catalysts and looks at a few
//! dozen blocks at the most. A growth looks at 18 blocks and their sides in
//! every second tick, and at more of them only while it has much to spend.
//! What dies where a growth is on its way feeds that one, so a farm in which
//! a hundred creatures die at once has one growth and not a hundred.
//!
//! No document gives the odds, the pace and the reach, so every figure here
//! but the 8 blocks and the one point is our own (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::{solid_face, vein_key};
use crate::sculk_growth::SculkGrowth;
use crate::{ChunkStatus, SculkBloom, SetBlockFlags, World, WorldEvent};
use haiku_content::{
  BlockKind, BlockStateId, PropertyKey, RockKind, StateFlags,
};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the middle of a catalyst something may die for it to bloom,
/// in blocks (the report, issue 5: "within 8 blocks"). APPROX: that it is
/// measured from the middle, and to the feet of the dead.
pub(crate) const CATALYST_RANGE: f64 = 8.0;

/// The ticks for which a catalyst shows its bloom, half a second, and the
/// least between two that are heard and send out souls (APPROX, R679: the
/// report says "briefly").
const BLOOM_TICKS: u32 = 10;

/// How far under the dead the ground may lie, in blocks (APPROX, R679): as
/// far as a catalyst reaches.
const LOOK_DOWN: i32 = 8;

/// A death this near to where a growth began feeds that growth, in blocks
/// (APPROX, R679).
const JOIN_RANGE: i64 = 4;

/// How far a growth goes from where it began, in blocks (APPROX, R679). So
/// a farm that runs for hours makes a patch and not a land of sculk.
const REACH: i64 = 16;

/// The ticks from one step of a growth to the next (APPROX, R679): one sees
/// it creep, and the 5 points of a zombie are in the ground within a second.
const GROW_PERIOD: u64 = 2;

/// For each of so many points a growth takes one more step at a time, or
/// those of a hundred deaths would take minutes (APPROX, R679).
const POINTS_PER_STEP: u32 = 50;

/// The blocks of sculk that a growth passes over in one step at the most
/// (APPROX, R679).
const WALK_AT_ONCE: u32 = 4;

/// The blocks of sculk that a growth passes over in a row before it is given
/// up: more than twice its reach (APPROX, R679).
const WALK_MOST: u32 = 40;

/// How many times in a row a growth finds its land gone before it is given
/// up, ten seconds (APPROX, R679). A chunk may be out for its neighbour to
/// be decorated and come back.
const WAIT_MOST: u32 = 100;

/// The odds that a free face beside a new block of sculk gets a vein. Most
/// faces lie beside more than one (APPROX, R680).
const VEIN_ODDS: f64 = 0.35;

/// The odds that a sensor comes up on a new block of sculk, 1 in 20 ("now
/// and then"; APPROX, R680).
const SENSOR_ODDS: f64 = 0.05;

/// The odds that a shrieker does, 1 in 100 ("more rarely"; APPROX, R680).
const SHRIEKER_ODDS: f64 = 0.01;

/// No sensor and no shrieker comes up with another one this near, in blocks
/// to each side (APPROX, R680), or the floor of a farm would be full.
const APART: i32 = 4;

/// The same in height (APPROX, R680).
const APART_HIGH: i32 = 2;

/// The steps to the 18 blocks that share a face or an edge with a block, so
/// that a growth climbs a step in the ground. Structural table.
const ROUND: [(i32, i32, i32); 18] = [
  (1, 0, 0),
  (-1, 0, 0),
  (0, 1, 0),
  (0, -1, 0),
  (0, 0, 1),
  (0, 0, -1),
  (1, 1, 0),
  (1, -1, 0),
  (-1, 1, 0),
  (-1, -1, 0),
  (1, 0, 1),
  (1, 0, -1),
  (-1, 0, 1),
  (-1, 0, -1),
  (0, 1, 1),
  (0, 1, -1),
  (0, -1, 1),
  (0, -1, -1),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether sculk takes the place of a block of `kind`.
///
/// The report names Stone, Deepslate, Dirt, Grass Blocks, Sand, Gravel,
/// Netherrack and End Stone. The others are of their families in the game
/// description: the base rocks (L750, L3360), the dirt and the grass blocks
/// (L1606, L1788), the red sand (L1609), and the nylium, which is netherrack
/// with a cover (L1582, L1593). APPROX: the list of Java is in none of the
/// documents (L1804 has only its name), so what else is on it is left out.
/// Farmland, paths, suspicious sand and all that somebody has made stay.
fn gives_way(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Rock(
      RockKind::Stone
        | RockKind::Granite
        | RockKind::Diorite
        | RockKind::Andesite
        | RockKind::Tuff
        | RockKind::Deepslate
        | RockKind::Netherrack
        | RockKind::EndStone
    ) | BlockKind::Dirt
      | BlockKind::CoarseDirt
      | BlockKind::RootedDirt
      | BlockKind::GrassBlock
      | BlockKind::Podzol
      | BlockKind::Mycelium
      | BlockKind::Sand
      | BlockKind::RedSand
      | BlockKind::Gravel
      | BlockKind::CrimsonNylium
      | BlockKind::WarpedNylium
  )
}

/// Whether a growth passes over a block of `kind`: the whole blocks of the
/// sculk family.
fn carries(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Sculk | BlockKind::SculkCatalyst | BlockKind::SculkShrieker
  )
}

/// Answers a death at `feet` near the catalyst at `catalyst`: it blooms, and
/// `points` of experience go into the ground there.
pub(crate) fn feed(
  w: &mut World,
  catalyst: BlockPos,
  feet: Vec3,
  points: u32,
) {
  bloom(w, catalyst);
  if points == 0 {
    return;
  }
  let Some(start) = start_of(w, feet) else {
    return;
  };
  let growths = &mut w.sculk_mut().growths;
  let near = growths.iter().position(|growth| {
    growth.heart.distance_sq(start) <= JOIN_RANGE * JOIN_RANGE
  });
  match near {
    Some(place) => growths[place].feed(points),
    None => growths.push(SculkGrowth::new(start, points)),
  }
}

/// Lights the catalyst at `at` up for `BLOOM_TICKS` from now on. One that
/// blooms already goes on with it and says nothing, so that a farm is no
/// drum.
///
/// Its chunk may be out for the decoration of its neighbour. Then nobody
/// sees its light, and the rest is as ever.
fn bloom(w: &mut World, at: BlockPos) {
  if let Some(state) = w.block(at) {
    let open = w.with(state, PropertyKey::Bloom, 1);
    w.set_block(at, open, SetBlockFlags::RAW)
      .expect("a catalyst stands in a loaded chunk");
    let block = w.content().blocks.block_of(open);
    w.cancel_tick(at, block);
    w.schedule_tick(at, block, BLOOM_TICKS);
  }
  let now = w.game_time;
  let blooms = &mut w.sculk_mut().blooms;
  let lately = blooms.iter().any(|bloom| {
    bloom.at == at && bloom.age(now) < u64::from(BLOOM_TICKS)
  });
  if !lately {
    blooms.push(SculkBloom { at, since: now });
    w.emit(WorldEvent::SculkBloomed { pos: at });
  }
}

/// Sees to it that the bloom of the catalyst in the state `s` at `at` ends,
/// however it came there: by a piston, or by a command. One whose end is due
/// already keeps its time.
pub(crate) fn schedule_end(w: &mut World, at: BlockPos, s: BlockStateId) {
  if w.value(s, PropertyKey::Bloom) == 1 {
    w.schedule_state(at, s, BLOOM_TICKS);
  }
}

/// The scheduled tick of the catalyst at `at`: its bloom is over.
pub(crate) fn end_bloom(w: &mut World, at: BlockPos) {
  let state = w.block(at).expect("a due tick has its block");
  let shut = w.with(state, PropertyKey::Bloom, 0);
  w.set_block(at, shut, SetBlockFlags::RAW)
    .expect("a due tick has a loaded chunk");
}

/// The block at which the sculk of a death at `feet` begins: the ground
/// under it, when that gives way or is sculk, or else the nearest such block
/// beside that ground. `None` over planks, and in the air.
fn start_of(w: &World, feet: Vec3) -> Option<BlockPos> {
  let cell = BlockPos::containing(feet);
  let stops = StateFlags::MOTION_BLOCKING;
  let ground = (0..=LOOK_DOWN)
    .map(|down| cell.add(0, -down, 0))
    .find(|at| w.info_at(*at).is_some_and(|i| i.flags.contains(stops)))?;
  let takes = |at: &BlockPos| {
    w.kind_at(*at).is_some_and(carries) || takes_sculk(w, *at)
  };
  if takes(&ground) {
    return Some(ground);
  }
  ROUND
    .iter()
    .map(|&(dx, dy, dz)| ground.add(dx, dy, dz))
    .filter(takes)
    .min_by_key(|at| (at.distance_sq(ground), -at.y, at.x, at.z))
}

/// Whether the block at `at` turns into sculk when a growth comes to it: it
/// gives way, one of its sides is free, so that nothing grows inside of the
/// ground, and it lies in finished land that is nobody's.
fn takes_sculk(w: &World, at: BlockPos) -> bool {
  w.kind_at(at).is_some_and(gives_way)
    && is_finished_land(w, at)
    && Direction::ALL.iter().any(|&d| is_free(w, at.offset(d)))
    && !is_kept(w, at)
}

/// Whether the cell `at` is loaded and leaves a side of its neighbour free.
fn is_free(w: &World, at: BlockPos) -> bool {
  let cube = StateFlags::FULL_CUBE;
  w.info_at(at).is_some_and(|i| !i.flags.contains(cube))
}

/// Whether `at` lies between the top and the bottom of a loaded chunk whose
/// land is finished. Decoration would write over what grows in another one.
fn is_finished_land(w: &World, at: BlockPos) -> bool {
  let chunk = w.chunk(at.chunk());
  w.dimension.heights.contains_y(at.y)
    && chunk.is_some_and(|chunk| chunk.status == ChunkStatus::Full)
}

/// Whether `at` belongs to the game: it lies in a ward (R602), or in a box
/// that the session has barred. It walks both lists, so it is asked last.
fn is_kept(w: &World, at: BlockPos) -> bool {
  w.is_warded(at) || w.sculk().bars(at)
}

/// Whether the cell `at` has room for what grows there: finished land that
/// is nobody's, with air or a vein in it.
fn has_room(w: &World, at: BlockPos) -> bool {
  let state = w.block(at);
  let bare = state == Some(BlockStateId::AIR)
    || state.is_some_and(|s| w.kind_of(s) == BlockKind::SculkVein);
  bare && is_finished_land(w, at) && !is_kept(w, at)
}

/// One tick of the sculk of the world: forgets the blooms that are over, and
/// in every `GROW_PERIOD`-th tick moves all growths on.
///
/// A growth does not ask whether its chunk ticks. It is over within seconds
/// also when the player has gone on, as long as its land is loaded.
pub(crate) fn tick(w: &mut World) {
  let now = w.game_time;
  let life = w.sculk_mut();
  life.due.clear();
  life.blooms.retain(|bloom| bloom.age(now) < SculkBloom::TICKS);
  if life.growths.is_empty() || !now.is_multiple_of(GROW_PERIOD) {
    return;
  }
  let mut growths = std::mem::take(&mut life.growths);
  growths.retain_mut(|growth| grow(w, growth));
  w.sculk_mut().growths = growths;
}

/// Lets every growth come to its end now, for a world that is left.
pub(crate) fn settle(w: &mut World) {
  let growths = std::mem::take(&mut w.sculk_mut().growths);
  for mut growth in growths {
    while is_finished_land(w, growth.at) && step(w, &mut growth) {}
  }
}

/// Moves `growth` on by a step, and by one more for each `POINTS_PER_STEP`
/// that it has. Returns whether it goes on.
fn grow(w: &mut World, growth: &mut SculkGrowth) -> bool {
  if !is_finished_land(w, growth.at) {
    growth.waited += 1;
    return growth.waited < WAIT_MOST;
  }
  growth.waited = 0;
  let before = growth.points;
  let steps = 1 + before / POINTS_PER_STEP;
  let goes_on = (0..steps).all(|_| step(w, growth));
  if growth.points < before {
    w.emit(WorldEvent::SculkSpread { pos: growth.at });
  }
  goes_on
}

/// One step of `growth`: it turns a block beside it into sculk for one
/// point, or passes over sculk toward the edge of the patch. Returns false
/// when its points are spent, or when it finds nothing more.
fn step(w: &mut World, growth: &mut SculkGrowth) -> bool {
  for _ in 0..WALK_AT_ONCE {
    let (fresh, known) = if takes_sculk(w, growth.at) {
      (vec![growth.at], Vec::new())
    } else {
      grounds_round(w, growth)
    };
    if let Some(at) = pick(w, &fresh, growth.heart, false) {
      growth.at = at;
      growth.walked = 0;
      growth.points -= 1;
      turn(w, at);
      if growth.points > 0 && crown(w, at) {
        growth.points -= 1;
      }
      return growth.points > 0;
    }
    let Some(at) = pick(w, &known, growth.heart, true) else {
      return false;
    };
    growth.at = at;
    growth.walked += 1;
    if growth.walked >= WALK_MOST {
      return false;
    }
  }
  true
}

/// The blocks round `growth` within its reach: those that turn into sculk,
/// and those that it passes over.
fn grounds_round(
  w: &World,
  growth: &SculkGrowth,
) -> (Vec<BlockPos>, Vec<BlockPos>) {
  let (mut fresh, mut known) = (Vec::new(), Vec::new());
  for (dx, dy, dz) in ROUND {
    let at = growth.at.add(dx, dy, dz);
    if at.distance_sq(growth.heart) > REACH * REACH {
      continue;
    }
    if w.kind_at(at).is_some_and(carries) {
      known.push(at);
    } else if takes_sculk(w, at) {
      fresh.push(at);
    }
  }
  (fresh, known)
}

/// One of `cells` by chance: of two that are drawn it is the one nearer to
/// `heart`, so that a patch grows round, or with `outward` the farther one,
/// so that a growth finds the edge. `None` when there is none.
fn pick(
  w: &mut World,
  cells: &[BlockPos],
  heart: BlockPos,
  outward: bool,
) -> Option<BlockPos> {
  let count = u32::try_from(cells.len()).expect("at most 18 cells");
  if count == 0 {
    return None;
  }
  let one = cells[w.rng().below(count) as usize];
  let other = cells[w.rng().below(count) as usize];
  let farther = other.distance_sq(heart) > one.distance_sq(heart);
  Some(if farther == outward { other } else { one })
}

/// Turns the block at `at` into sculk. What stood on it and cannot stand on
/// sculk falls off, as from any block that is changed. The veins that lay on
/// it are gone, and new ones come up round it.
fn turn(w: &mut World, at: BlockPos) {
  let sculk = w.state_of(BlockKind::Sculk);
  w.put(at, sculk);
  take_up_veins(w, at);
  lay_veins(w, at);
}

/// Takes the veins off the sides of the block at `at` (R680). They drop
/// nothing: the sculk has them now.
fn take_up_veins(w: &mut World, at: BlockPos) {
  for side in Direction::ALL {
    let cell = at.offset(side);
    let Some(state) = w.block(cell) else {
      continue;
    };
    let key = vein_key(side.opposite());
    if w.kind_of(state) != BlockKind::SculkVein || w.value(state, key) == 0 {
      continue;
    }
    let less = w.with(state, key, 0);
    let is_bare =
      Direction::ALL.iter().all(|&d| w.value(less, vein_key(d)) == 0);
    w.put(cell, if is_bare { BlockStateId::AIR } else { less });
  }
}

/// Lays veins round the new sculk at `at` (R680): on the blocks beside it
/// where its own free side goes on, and in the corners where a block stands
/// up from that side.
fn lay_veins(w: &mut World, at: BlockPos) {
  for out in Direction::ALL {
    let over = at.offset(out);
    if !is_free(w, over) {
      continue;
    }
    for side in Direction::ALL {
      if side.axis() != out.axis() {
        lay_vein(w, over.offset(side), out.opposite());
        lay_vein(w, over, side);
      }
    }
  }
}

/// Lays a vein in the cell `cell` on the block toward `side`, with the
/// chance `VEIN_ODDS`, when there is room and that block has a whole side
/// which is not sculk (R680). A vein that lies in the cell already gets one
/// more face.
fn lay_vein(w: &mut World, cell: BlockPos, side: Direction) {
  let behind = cell.offset(side);
  let holds = w.kind_at(behind).is_some_and(|kind| !carries(kind))
    && solid_face(w, behind, side.opposite());
  if !holds || !has_room(w, cell) || !w.rng().chance(VEIN_ODDS) {
    return;
  }
  let state = w.block(cell).expect("a cell with room is loaded");
  let vein = if state == BlockStateId::AIR {
    w.state_of(BlockKind::SculkVein)
  } else {
    state
  };
  let more = w.with(vein, vein_key(side), 1);
  if more != state {
    w.put(cell, more);
  }
}

/// Has a sensor, or more rarely a shrieker, come up on the new sculk at `at`
/// by chance (R680), and returns whether one does. The session puts it
/// there, since the world does not know who stands in its way.
fn crown(w: &mut World, at: BlockPos) -> bool {
  let roll = w.rng().next_f64();
  let kind = if roll < SHRIEKER_ODDS {
    BlockKind::SculkShrieker
  } else if roll < SHRIEKER_ODDS + SENSOR_ODDS {
    BlockKind::SculkSensor
  } else {
    return false;
  };
  let pos = at.offset(Direction::Up);
  if !has_room(w, pos) || is_crowned_near(w, pos) {
    return false;
  }
  w.sculk_mut().due.push(pos);
  w.emit(WorldEvent::SculkTopGrows { pos, kind });
  true
}

/// Whether a sensor or a shrieker stands within `APART` blocks of `at`, or
/// is due there.
fn is_crowned_near(w: &World, at: BlockPos) -> bool {
  let is_top = |kind: BlockKind| {
    matches!(
      kind,
      BlockKind::SculkSensor
        | BlockKind::CalibratedSculkSensor
        | BlockKind::SculkShrieker
    )
  };
  let is_due = w.sculk().due.iter().any(|due| {
    (due.x - at.x).abs() <= APART
      && (due.y - at.y).abs() <= APART_HIGH
      && (due.z - at.z).abs() <= APART
  });
  is_due
    || (-APART_HIGH..=APART_HIGH).any(|dy| {
      (-APART..=APART).any(|dz| {
        (-APART..=APART)
          .any(|dx| w.kind_at(at.add(dx, dy, dz)).is_some_and(is_top))
      })
    })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use haiku_content::{DyeColor, WoodType};

  /// The block of the floor on which the creatures of the tests die.
  const SPOT: BlockPos = BlockPos::new(0, SURFACE, 0);

  /// Where the catalyst of the tests stands: 5 blocks from there.
  const CATALYST: BlockPos = BlockPos::new(5, SURFACE + 1, 0);

  /// The feet of one who stands on `floor`.
  fn on(floor: BlockPos) -> Vec3 {
    floor.center() + Vec3::new(0.0, 0.5, 0.0)
  }

  /// The flat grassland with the catalyst on it, where nothing else grows.
  fn grassland() -> World {
    let mut w = flat_world();
    w.rules.random_tick_speed = 0;
    put_kind(&mut w, CATALYST, BlockKind::SculkCatalyst);
    w.drain_events();
    w
  }

  /// Something with `points` of experience dies on `floor`.
  fn die(w: &mut World, floor: BlockPos, points: u32) {
    let at = w.catalyst_near(on(floor)).expect("a catalyst is near");
    w.feed_catalyst(at, on(floor), points);
  }

  /// `ticks` ticks of the blocks, in which the sensors and the shriekers
  /// come up as the session has them. Returns the cells of these.
  fn run(w: &mut World, ticks: u32) -> Vec<BlockPos> {
    let chunks = w.chunk_positions();
    let mut tops = Vec::new();
    for _ in 0..ticks {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
      for event in w.drain_events() {
        if let WorldEvent::SculkTopGrows { pos, kind } = event {
          put_kind(w, pos, kind);
          tops.push(pos);
        }
      }
    }
    tops
  }

  /// The cells round the spot that hold `kind`.
  fn cells_of(w: &World, kind: BlockKind) -> Vec<BlockPos> {
    let mut out = Vec::new();
    for y in SURFACE - 4..=SURFACE + 4 {
      for z in -20..=20 {
        for x in -20..=20 {
          let at = BlockPos::new(x, y, z);
          if w.kind_at(at) == Some(kind) {
            out.push(at);
          }
        }
      }
    }
    out
  }

  /// Lays `kind` in the floor, `reach` blocks to each side of the spot.
  fn pave(w: &mut World, reach: i32, kind: BlockKind) {
    let state = w.state_of(kind);
    for z in -reach..=reach {
      for x in -reach..=reach {
        w.put(SPOT.add(x, 0, z), state);
      }
    }
    w.drain_events();
  }

  #[test]
  fn r679_each_point_of_experience_makes_one_block_of_sculk() {
    for points in [1, 5, 20] {
      let mut w = grassland();
      die(&mut w, SPOT, points);
      let tops = run(&mut w, 300).len();
      let grown = cells_of(&w, BlockKind::Sculk);
      assert_eq!(grown.len() + tops, points as usize, "{points}");
      assert!(grown.contains(&SPOT), "from the spot of the death on");
      assert!(w.sculk().growths.is_empty(), "and then it is over");
    }
  }

  #[test]
  fn r679_a_growth_takes_its_time_and_a_large_one_is_faster() {
    let mut w = grassland();
    die(&mut w, SPOT, 5);
    run(&mut w, 2);
    assert_eq!(cells_of(&w, BlockKind::Sculk).len(), 1, "one step");
    let mut w = grassland();
    die(&mut w, SPOT, 200);
    run(&mut w, 2);
    assert_eq!(cells_of(&w, BlockKind::Sculk).len(), 5, "five steps");
  }

  #[test]
  fn r679_nothing_grows_on_planks_and_the_catalyst_blooms() {
    let mut w = grassland();
    pave(&mut w, 3, BlockKind::Planks(WoodType::Oak));
    die(&mut w, SPOT, 50);
    let bloomed = WorldEvent::SculkBloomed { pos: CATALYST };
    assert_eq!(w.drain_events(), [bloomed]);
    assert!(w.sculk().growths.is_empty());
    run(&mut w, 100);
    assert!(cells_of(&w, BlockKind::Sculk).is_empty());
    assert!(cells_of(&w, BlockKind::SculkVein).is_empty());
  }

  #[test]
  fn r679_beside_planks_it_begins_at_the_nearest_ground() {
    let mut w = grassland();
    put_kind(&mut w, SPOT, BlockKind::Planks(WoodType::Oak));
    die(&mut w, SPOT, 1);
    run(&mut w, 2);
    let grown = cells_of(&w, BlockKind::Sculk);
    assert_eq!(grown.len(), 1);
    assert_eq!(grown[0].distance_sq(SPOT), 1, "{grown:?}");
    let planks = w.state_of(BlockKind::Planks(WoodType::Oak));
    assert_eq!(w.block(SPOT), Some(planks));
  }

  #[test]
  fn r679_what_dies_in_the_air_feeds_the_ground_under_it() {
    let mut w = grassland();
    let high = on(SPOT) + Vec3::new(0.0, 4.0, 0.0);
    let at = w.catalyst_near(high).expect("6.2 blocks away");
    w.feed_catalyst(at, high, 1);
    run(&mut w, 2);
    assert_eq!(cells_of(&w, BlockKind::Sculk), [SPOT]);
  }

  #[test]
  fn r679_over_sculk_it_goes_on_at_the_edge() {
    let mut w = grassland();
    pave(&mut w, 5, BlockKind::Sculk);
    for _ in 0..4 {
      die(&mut w, SPOT, 5);
      run(&mut w, 100);
    }
    let whole = cells_of(&w, BlockKind::Sculk).len();
    assert!(whole > 11 * 11, "it has found the edge: {whole}");
    assert!(whole <= 11 * 11 + 20, "{whole}");
  }

  #[test]
  fn r679_a_patch_ends_at_its_reach_and_the_rest_is_lost() {
    let mut w = grassland();
    die(&mut w, SPOT, 5_000);
    run(&mut w, 400);
    assert!(w.sculk().growths.is_empty(), "it does not run for ever");
    let grown = cells_of(&w, BlockKind::Sculk);
    assert!(grown.len() > 200, "a wide patch: {}", grown.len());
    let far = grown.iter().map(|at| at.distance_sq(SPOT)).max();
    assert!(far.expect("a patch") <= REACH * REACH);
  }

  #[test]
  fn r679_a_hundred_deaths_at_once_are_one_growth_and_one_bloom() {
    let mut w = grassland();
    for number in 0..100 {
      die(&mut w, SPOT.add(number % 3, 0, 0), 5);
    }
    assert_eq!(w.sculk().growths.len(), 1);
    assert_eq!(w.sculk().growths[0].points, 500);
    assert_eq!(w.blooms().len(), 1);
    assert_eq!(w.drain_events().len(), 1, "one sound");
  }

  #[test]
  fn r679_a_bloom_begins_with_the_death_and_ends_by_itself() {
    let mut w = grassland();
    let open = |w: &World| {
      let state = w.block(CATALYST).expect("loaded");
      w.value(state, PropertyKey::Bloom) == 1
    };
    assert!(!open(&w));
    // A creature without experience wakes it too.
    die(&mut w, SPOT, 0);
    assert!(open(&w));
    assert!(w.sculk().growths.is_empty());
    run(&mut w, BLOOM_TICKS - 1);
    assert!(open(&w));
    run(&mut w, 1);
    assert!(!open(&w));
    assert_eq!(w.blooms().len(), 1, "its souls still rise");
    run(&mut w, 30);
    assert!(w.blooms().is_empty());
    // One that was set down in its bloom, as by a piston, ends it as well.
    let state = w.with(
      w.state_of(BlockKind::SculkCatalyst),
      PropertyKey::Bloom,
      1,
    );
    w.put(CATALYST, state);
    assert!(open(&w));
    run(&mut w, BLOOM_TICKS);
    assert!(!open(&w));
  }

  #[test]
  fn r679_nothing_grows_in_a_ward_nor_in_a_place_of_the_game() {
    let mut w = grassland();
    let (low, high) = (SURFACE - 5, SURFACE + 5);
    let warded =
      (BlockPos::new(2, low, -20), BlockPos::new(20, high, 20));
    let barred =
      (BlockPos::new(-20, low, 2), BlockPos::new(20, high, 20));
    w.set_wards(vec![warded]);
    w.bar_sculk(vec![barred]);
    die(&mut w, SPOT, 200);
    run(&mut w, 600);
    let mut grown = cells_of(&w, BlockKind::Sculk);
    assert!(grown.len() > 50, "beside them it grows: {}", grown.len());
    grown.extend(cells_of(&w, BlockKind::SculkVein));
    grown.extend(cells_of(&w, BlockKind::SculkSensor));
    for at in grown {
      assert!(at.x < 2 && at.z < 2, "{at:?}");
    }
  }

  #[test]
  fn r679_it_stops_at_the_land_that_is_not_loaded() {
    let mut w = grassland();
    let edge = BlockPos::new(-32, SURFACE, 0);
    let beside = BlockPos::new(-30, SURFACE + 1, 0);
    put_kind(&mut w, beside, BlockKind::SculkCatalyst);
    assert_eq!(w.block(edge.add(-1, 0, 0)), None);
    die(&mut w, edge, 60);
    run(&mut w, 400);
    assert_eq!(w.kind_at(edge), Some(BlockKind::Sculk));
    assert!(w.sculk().growths.is_empty());
    // A growth whose land goes away waits a while and is given up.
    die(&mut w, edge, 60);
    let home = edge.chunk();
    w.take_scheduled(home);
    assert!(w.remove_chunk(home).is_some());
    run(&mut w, 100);
    assert_eq!(w.sculk().growths.len(), 1, "it may come back");
    run(&mut w, 200);
    assert!(w.sculk().growths.is_empty());
  }

  #[test]
  fn r679_only_the_natural_ground_gives_way() {
    for kind in [
      BlockKind::Rock(RockKind::Stone),
      BlockKind::Rock(RockKind::Deepslate),
      BlockKind::Dirt,
      BlockKind::GrassBlock,
      BlockKind::Sand,
      BlockKind::Gravel,
      BlockKind::Rock(RockKind::Netherrack),
      BlockKind::Rock(RockKind::EndStone),
    ] {
      assert!(gives_way(kind), "{kind:?} is named by the report");
    }
    for kind in [
      BlockKind::Rock(RockKind::Cobblestone),
      BlockKind::Rock(RockKind::StoneBricks),
      BlockKind::Planks(WoodType::Oak),
      BlockKind::Farmland,
      BlockKind::DirtPath,
      BlockKind::SuspiciousSand,
      BlockKind::Chest,
      BlockKind::Bed(DyeColor::Red),
      BlockKind::Bedrock,
      BlockKind::Sculk,
      BlockKind::Air,
    ] {
      assert!(!gives_way(kind), "{kind:?}");
    }
  }

  #[test]
  fn r679_what_is_built_on_the_ground_stays_and_the_ground_is_not_hollow() {
    let mut w = grassland();
    let chest = SPOT.add(1, 1, 0);
    let torch = SPOT.add(0, 1, 1);
    put_kind(&mut w, chest, BlockKind::Chest);
    put_kind(&mut w, torch, BlockKind::Torch);
    die(&mut w, SPOT, 120);
    run(&mut w, 400);
    assert_eq!(w.kind_at(chest), Some(BlockKind::Chest));
    assert_eq!(w.kind_at(torch), Some(BlockKind::Torch));
    for at in cells_of(&w, BlockKind::Sculk) {
      assert_eq!(at.y, SURFACE, "nothing grows under the ground: {at:?}");
    }
  }

  #[test]
  fn r679_whoever_leaves_the_world_finds_all_of_it_grown() {
    let mut w = grassland();
    die(&mut w, SPOT, 90);
    let events = w.settle_sculk();
    assert!(w.sculk().growths.is_empty());
    let tops = events
      .iter()
      .filter(|e| matches!(e, WorldEvent::SculkTopGrows { .. }))
      .count();
    let bloomed = WorldEvent::SculkBloomed { pos: CATALYST };
    assert_eq!(w.drain_events(), [bloomed], "the others stay as they are");
    assert_eq!(cells_of(&w, BlockKind::Sculk).len() + tops, 90);
  }

  #[test]
  fn r679_the_nearest_catalyst_alone_answers_and_one_that_is_gone_never() {
    let mut w = grassland();
    let near = SPOT.add(-2, 1, 0);
    put_kind(&mut w, near, BlockKind::SculkCatalyst);
    assert_eq!(w.catalyst_near(on(SPOT)), Some(near));
    die(&mut w, SPOT, 0);
    let events = w.drain_events();
    assert_eq!(events, [WorldEvent::SculkBloomed { pos: near }]);
    put_kind(&mut w, near, BlockKind::Air);
    assert_eq!(w.catalyst_near(on(SPOT)), Some(CATALYST));
    assert_eq!(w.catalyst_near(on(SPOT.add(-4, 0, 0))), None, "9 blocks");
    w.take_scheduled(CATALYST.chunk());
    assert!(w.remove_chunk(CATALYST.chunk()).is_some());
    assert_eq!(w.catalyst_near(on(SPOT)), None, "its chunk has left");
  }

  /// The faces of all veins round the spot that lie on a floor, and those
  /// that lie on a wall. Each has a whole block behind it that is no sculk.
  fn faces_of(w: &World) -> (u32, u32) {
    let (mut floor, mut wall) = (0, 0);
    for cell in cells_of(w, BlockKind::SculkVein) {
      let state = w.block(cell).expect("loaded");
      let mut faces = 0;
      for side in Direction::ALL {
        if w.value(state, vein_key(side)) == 0 {
          continue;
        }
        faces += 1;
        let behind = cell.offset(side);
        let kind = w.kind_at(behind).expect("loaded");
        assert!(!carries(kind), "{cell:?} lies on {kind:?}");
        assert!(solid_face(w, behind, side.opposite()), "{cell:?}");
        floor += u32::from(side == Direction::Down);
        wall += u32::from(side.offset().1 == 0);
      }
      assert!(faces > 0, "{cell:?} has no face");
    }
    (floor, wall)
  }

  #[test]
  fn r680_veins_lie_on_the_blocks_round_the_sculk_and_not_on_it() {
    let mut w = grassland();
    die(&mut w, SPOT, 60);
    run(&mut w, 300);
    let (floor, wall) = faces_of(&w);
    assert!(floor > 0, "on the grass round the patch");
    assert_eq!(wall, 0, "there is no wall here");
    // In a yard with a wall of 2 blocks round it.
    let mut w = grassland();
    let bricks = BlockKind::Rock(RockKind::StoneBricks);
    for x in -4..=4_i32 {
      for z in -4..=4_i32 {
        if x.abs().max(z.abs()) == 4 {
          put_kind(&mut w, SPOT.add(x, 1, z), bricks);
          put_kind(&mut w, SPOT.add(x, 2, z), bricks);
        }
      }
    }
    die(&mut w, SPOT, 60);
    run(&mut w, 300);
    let (_, wall) = faces_of(&w);
    assert!(wall > 0, "on the wall too");
    for at in cells_of(&w, BlockKind::Sculk) {
      let away = at.x.abs().max(at.z.abs());
      assert!(away < 4, "nothing grows under a wall: {at:?}");
    }
  }

  #[test]
  fn r680_sensors_and_shriekers_come_now_and_then_and_apart() {
    let mut w = grassland();
    die(&mut w, SPOT, 700);
    let tops = run(&mut w, 800);
    assert!(!tops.is_empty(), "700 blocks and no sensor");
    for (number, at) in tops.iter().enumerate() {
      let under = at.offset(Direction::Down);
      assert_eq!(w.kind_at(under), Some(BlockKind::Sculk), "{at:?}");
      for other in &tops[number + 1..] {
        let away = (at.x - other.x).abs().max((at.z - other.z).abs());
        assert!(away > APART, "{at:?} and {other:?}");
      }
    }
  }
}
