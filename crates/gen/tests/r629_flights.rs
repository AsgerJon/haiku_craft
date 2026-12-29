//! The space at the ends of every flight of a stronghold and of its
//! sanctuary, measured on the plan (R629).
//!
//! The owner's words: "you gotta have space at the end of the stairs. Not
//! just have the last stair and then a wall." The rule that follows, for
//! the head and the foot of each lane of each flight (APPROX):
//!
//! 1. at least 5 free cells straight ahead, counted from the step on;
//! 2. where one can walk past the end from the side, at least 3 cells;
//! 3. nothing stands in that space, which the count shows, since it ends at
//!    the first cell that a body cannot stand in;
//! 4. four free cells over each step;
//! 5. beside a step a wall or a rail, where a fall to the side would hurt.
//!
//! What has less than 5 is listed in `exception`, each with its reason, and
//! an exception that the plan does not need any more fails the test.
//!
//! The ramps of the arenas are no flights: each is one step up to a ledge
//! of one block, which a player also hops onto. The test asks only that a
//! ramp leads onto its ledge.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet};

use haiku_core::{BlockPos, Direction};
use haiku_gen::{
  CellBox, PlanPart, StrongholdPlan, StrongholdRole, StrongholdSite,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The free cells ahead of the end of a flight.
const AHEAD: i32 = 5;

/// The free cells of a passage beside the end of a flight.
const BESIDE: i32 = 3;

/// The free cells over a step.
const OVER: i32 = 4;

/// The deepest fall in cells that hurts nobody.
const SAFE_FALL: i32 = 3;

/// Where a count of free cells ends.
const FAR: i32 = 8;

/// Plaza levels that give five, four and three levels (design 8.5).
const HEIGHTS: [i32; 3] = [70, 32, 20];

/// The seeds that between them draw all 45 interiors of the arenas.
const DRAWS: i64 = 40;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The role type, shortened.
type R = StrongholdRole;

/// One lane of a flight: a run of stairs, each one cell ahead of the one
/// before and one lower.
struct Lane {
  /// The way down.
  facing: Direction,
  /// The top stair.
  top: BlockPos,
  /// The bottom stair.
  bottom: BlockPos,
}

/// One end of a flight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum End {
  /// Before the top step.
  Head,
  /// Behind the bottom step.
  Foot,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lane {
  /// The number of steps.
  fn steps(&self) -> i32 {
    self.top.y - self.bottom.y + 1
  }

  /// The `u` or `v` of the top step on the line of the flight, for a plan
  /// with its axis at (0, 0).
  fn along(&self) -> i32 {
    match self.facing {
      Direction::East | Direction::West => self.top.x,
      _ => self.top.z,
    }
  }

  /// The first foot cell off the flight at `end`, and the way on from it.
  fn off(&self, end: End) -> (BlockPos, Direction) {
    match end {
      End::Head => {
        let way = self.facing.opposite();
        (self.top.offset(way).add(0, 1, 0), way)
      }
      End::Foot => (self.bottom.offset(self.facing), self.facing),
    }
  }

  /// The cells of the stairs, from the top one down.
  fn stairs(&self) -> Vec<BlockPos> {
    let (dx, _, dz) = self.facing.offset();
    (0..self.steps())
      .map(|k| self.top.add(dx * k, -k, dz * k))
      .collect()
  }
}

/// The plan of the stronghold, or with `nether` of the sanctuary, of a site
/// with its axis at (0, 0) and its plaza at `g`.
fn plan_at(seed: i64, g: i32, nether: bool) -> StrongholdPlan {
  let site = StrongholdSite::new(seed, 5, (0, 0), g);
  if nether {
    StrongholdPlan::sanctuary(&site)
  } else {
    StrongholdPlan::stronghold(&site)
  }
}

/// The lanes of every flight of `plan`, those of the arenas with `arenas`
/// and all others without. What stands on the plaza of a stronghold, the
/// tower, is left to the tests of R627.
fn lanes(plan: &StrongholdPlan, arenas: bool) -> Vec<Lane> {
  let rooms: Vec<CellBox> = plan
    .boxes()
    .iter()
    .filter(|b| b.part.is_arena())
    .map(|b| b.area)
    .collect();
  let mut out = Vec::new();
  for top in plan.bounds().cells() {
    if !plan.is_sanctuary() && top.y >= plan.site().g {
      break;
    }
    let Some(R::Stair { facing }) = plan.role_at(top) else {
      continue;
    };
    let same = |p: BlockPos| plan.role_at(p) == Some(R::Stair { facing });
    if same(top.offset(facing.opposite()).add(0, 1, 0)) {
      continue;
    }
    if rooms.iter().any(|b| b.contains(top)) != arenas {
      continue;
    }
    let mut bottom = top;
    while same(bottom.offset(facing).add(0, -1, 0)) {
      bottom = bottom.offset(facing).add(0, -1, 0);
    }
    out.push(Lane {
      facing,
      top,
      bottom,
    });
  }
  out
}

/// Whether a body can be in the cell `p`: air, a gate or a ward that is
/// open, or a sign on a wall, which stops nobody (R668).
fn free(plan: &StrongholdPlan, p: BlockPos) -> bool {
  matches!(
    plan.role_at(p),
    Some(R::Air | R::Gate { .. } | R::Ward { .. } | R::Lore { .. })
  )
}

/// Whether a body stands in `p`: two free cells on a floor. Under a
/// sanctuary lies the bedrock roof of the Nether. A groove in the wall of
/// the Well stair is no place to stand in.
fn stands(plan: &StrongholdPlan, p: BlockPos) -> bool {
  let under = p.add(0, -1, 0);
  let roof = plan.is_sanctuary() && under.y < plan.bounds().lo[1];
  let floor = roof || plan.role_at(under).is_some_and(R::is_floor);
  let groove = plan
    .boxes_of(PlanPart::Niche)
    .any(|b| b.area.contains(p));
  floor && free(plan, p) && free(plan, p.add(0, 1, 0)) && !groove
}

/// The cells in which a body stands from `from` on in the direction `way`,
/// `FAR` at most.
fn run(plan: &StrongholdPlan, from: BlockPos, way: Direction) -> i32 {
  let (dx, _, dz) = way.offset();
  (0..FAR)
    .take_while(|k| stands(plan, from.add(dx * k, 0, dz * k)))
    .count() as i32
}

/// How deep a body falls that leaves the step `step` toward `side`, or 0
/// when something stands beside the step.
fn fall_beside(
  plan: &StrongholdPlan,
  step: BlockPos,
  side: Direction,
) -> i32 {
  let off = step.offset(side).add(0, 1, 0);
  if !free(plan, off) {
    return 0;
  }
  (1..)
    .take_while(|k: &i32| free(plan, off.add(0, -k, 0)))
    .count() as i32
}

/// The flights that have less than `AHEAD` cells at `end`, by their way
/// down, the `u` or `v` of their top step and their number of steps: how
/// many they have, and why the plan leaves it so.
fn exception(lane: &Lane, end: End) -> Option<(i32, &'static str)> {
  match (end, lane.facing, lane.along(), lane.steps()) {
    (End::Head, Direction::North, -15, 3) => {
      Some((3, "back left: straight on through the west arena's gate"))
    }
    (End::Head, Direction::East, 15, 3) => {
      Some((3, "back right: straight on through the north arena's gate"))
    }
    (End::Foot, Direction::West, 17, 3) => {
      Some((3, "reward room: straight on through the next hall's door"))
    }
    (End::Head, Direction::West, 11, 11) => {
      Some((3, "tunnel: it begins in the door of the reward room"))
    }
    (End::Foot, Direction::West, -2, 4) => {
      Some((4, "Well stair, first turn: a step more would lie in the door"))
    }
    (End::Foot, Direction::West, -3, 3) => {
      Some((4, "Well stair, south: a step more would stand in a sight line"))
    }
    (End::Head, Direction::West, 5, 11) => {
      Some((4, "last flight: it begins in a corner of the Well stair"))
    }
    _ => None,
  }
}

/// Measures every flight of `plan` by the rule and returns the exceptions
/// that it met, with the least and the most cells ahead.
///
/// # Panics
///
/// When a flight breaks the rule.
fn measure(plan: &StrongholdPlan) -> HashMap<&'static str, (i32, i32)> {
  let mut met: HashMap<&'static str, (i32, i32)> = HashMap::new();
  for lane in lanes(plan, false) {
    let name = format!(
      "the flight {:?} to {:?}, down {:?}",
      lane.top, lane.bottom, lane.facing
    );
    for step in lane.stairs() {
      let over = (1..=OVER).all(|k| free(plan, step.add(0, k, 0)));
      assert!(over, "{name}: something hangs over the step {step:?}");
    }
    for end in [End::Head, End::Foot] {
      let (off, way) = lane.off(end);
      let ahead = run(plan, off, way);
      match exception(&lane, end) {
        None => assert!(ahead >= AHEAD, "{name}: {ahead} cells at {end:?}"),
        Some((least, why)) => {
          assert!(ahead >= least, "{name}: {ahead} cells, {why}");
          let seen = met.entry(why).or_insert((ahead, ahead));
          *seen = (seen.0.min(ahead), seen.1.max(ahead));
        }
      }
      // Beside the end, as far as one can walk along it.
      let (dx, _, dz) = way.offset();
      for side in [-1, 1] {
        for k in 1..=BESIDE {
          let at = off.add(dz * side * k, 0, dx * side * k);
          if !stands(plan, at) {
            break;
          }
          let deep = run(plan, at, way);
          assert!(deep >= BESIDE, "{name}: {deep} cells beside {end:?}");
        }
      }
    }
  }
  met
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r629_every_flight_of_a_stronghold_has_space_at_both_ends() {
  for g in HEIGHTS {
    let plan = plan_at(7, g, false);
    let met = measure(&plan);
    // All seven exceptions are met, and each has the fewest cells that it
    // is excused for, in some lane: one that is not needed goes.
    assert_eq!(met.len(), 7, "g {g}: {met:?}");
    for (why, (least, most)) in &met {
      let through = why.contains("straight on");
      let short = through || why.starts_with("tunnel");
      assert_eq!(*least, if short { 3 } else { 4 }, "{why}");
      // A landing of 3 cells leads on through its door or gate.
      assert!(!through || *most > 3, "{why}: {most} cells at most");
    }
  }
}

#[test]
fn r629_every_flight_of_the_sanctuary_has_space_at_both_ends() {
  let plan = plan_at(7, 70, true);
  let met = measure(&plan);
  assert!(met.is_empty(), "the sanctuary needs no exception: {met:?}");
  // It is entered on foot from every side, and so is the End's dais.
  let mut sides: HashMap<(i32, Direction), usize> = HashMap::new();
  for lane in lanes(&plan, false) {
    *sides.entry((lane.steps(), lane.facing)).or_insert(0) += 1;
  }
  for facing in Direction::HORIZONTAL {
    assert!(sides[&(2, facing)] >= 22, "the plinth, {facing:?}");
    assert_eq!(sides[&(1, facing)], 9, "the dais, {facing:?}");
  }
}

#[test]
fn r629_beside_no_step_lies_a_fall_that_hurts() {
  for (g, nether) in [(70, false), (32, false), (20, false), (70, true)] {
    let plan = plan_at(7, g, nether);
    for lane in lanes(&plan, false) {
      let right = lane.facing.rotate_cw();
      for step in lane.stairs() {
        for side in [right, right.opposite()] {
          let fall = fall_beside(&plan, step, side);
          assert!(fall <= SAFE_FALL, "{fall} cells {side:?} of {step:?}");
        }
      }
    }
  }
  // The last flight crosses the deep hall in the open: its rails stand
  // from the ceiling down to the last step from which a fall would hurt,
  // two cells high, and end there.
  let plan = plan_at(7, 70, false);
  let d = plan.site().deep_floor();
  for v in [5, 10] {
    let at = |u: i32, y: i32| plan.role_at(BlockPos::new(u, y, v));
    for (u, y) in [(3, d + 12), (2, d + 11), (-2, d + 8), (-2, d + 7)] {
      assert_eq!(at(u, y), Some(R::Grate), "the rail at {u},{y},{v}");
    }
    assert_eq!(at(-3, d + 6), Some(R::Air), "no rail at the foot");
  }
}

#[test]
fn r629_no_step_of_a_room_is_closed_and_all_have_the_width_of_the_room() {
  // The steps go from pier to pier: 13 of the 15 cells of a room, in each
  // of the four rooms of a level, and the hall has two halves of 4 on
  // three sides.
  let plan = plan_at(7, 70, false);
  let all = lanes(&plan, false);
  let rooms = [
    (Direction::North, 19, "front left"),
    (Direction::North, -15, "back left"),
    (Direction::East, 15, "back right"),
    (Direction::West, 17, "the reward room"),
  ];
  for (facing, along, name) in rooms {
    let n = all
      .iter()
      .filter(|l| (l.facing, l.along(), l.steps()) == (facing, along, 3))
      .count();
    assert_eq!(n, 13 * usize::from(plan.site().levels), "{name}");
  }
  let d = plan.site().deep_floor();
  let dais = all.iter().filter(|l| l.bottom.y == d).count();
  assert_eq!(dais, 3 * 8, "the flights of the hall");
}

#[test]
fn r629_one_walks_level_from_the_camp_to_the_shrine() {
  // Beside the middle, from the terrace under the last flight to the cell
  // before the shrine, the feet stay at the height of the camp.
  let plan = plan_at(7, 70, false);
  let feet = plan.site().deep_floor() + 3;
  for v in 3..=14 {
    let at = BlockPos::new(1, feet, v);
    assert!(stands(&plan, at), "no way at {at:?}");
  }
}

#[test]
fn r629_a_ramp_of_an_arena_leads_onto_its_ledge() {
  let mut drawn: HashSet<(u8, u8, u8)> = HashSet::new();
  let mut ramps = 0;
  for seed in 0..DRAWS {
    let plan = plan_at(seed * 7 + 1, 70, false);
    let fresh = (1..=5_u8)
      .flat_map(|n| (0..3_u8).map(move |a| (n, a)))
      .filter(|&(n, a)| drawn.insert((n, a, plan.arena_variant(n, a))))
      .count();
    if fresh == 0 {
      continue;
    }
    for lane in lanes(&plan, true) {
      ramps += 1;
      assert_eq!(lane.steps(), 1, "a ramp is one step: {:?}", lane.top);
      let (off, _) = lane.off(End::Head);
      let ledge = plan.role_at(off.add(0, -1, 0));
      assert!(
        matches!(ledge, Some(R::Dress { .. } | R::Stair { .. })),
        "the ramp {:?} leads onto {ledge:?}",
        lane.top
      );
      assert!(stands(&plan, off), "no room on the ledge at {off:?}");
      let over = (1..=OVER).all(|k| free(&plan, lane.top.add(0, k, 0)));
      assert!(over, "something hangs over the ramp {:?}", lane.top);
    }
  }
  assert_eq!(drawn.len(), 45, "every interior is drawn");
  assert!(ramps > 100, "{ramps} ramps");
}
