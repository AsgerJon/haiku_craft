//! The stronghold's sites and plan, checked by program (R529, design
//! section 15: T3, T4, T5, T6, T11, T13).
//!
//! The plan is a pure function of a site, so most checks build plans from
//! sites made by `StrongholdSite::new` at several heights, and a second
//! group draws real sites from the generators of 20 seeds.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet, VecDeque};

use haiku_content::Content;
use haiku_core::{Axis, BlockPos, ChunkPos, Direction};
use haiku_gen::{
  CellBox, Generator, PlanBox, PlanPart, PointKind, StrongholdPlan,
  StrongholdRole, StrongholdSite,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Plaza levels that give five, four and three levels (design 8.5).
const HEIGHTS: [i32; 3] = [70, 32, 20];

/// The seeds of the world-level checks.
const SEEDS: std::ops::RangeInclusive<i64> = 1..=20;

/// Samples per cell of the checker's line of sight. The plan opens its
/// lines with four times as many, so this checker sees a subset of the
/// cells the plan made see-through.
const RAY_SAMPLES: i32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which closeable cells a walker may pass.
#[derive(Clone, Copy)]
struct Open {
  /// Whether gates are open.
  gates: bool,
  /// Whether wards are open.
  wards: bool,
}

/// The role type, shortened.
type R = StrongholdRole;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A synthetic site at `g`.
fn site_at(seed: i64, axis: (i32, i32), g: i32) -> StrongholdSite {
  StrongholdSite::new(seed, 3, axis, g)
}

/// The plans the checks run on: five, four and three levels, at several
/// places, including negative coordinates, then the plans of real sites
/// that the generators of a few seeds fit to their land, so that T3, T4,
/// T5, T6 and T11 run on those too.
fn plans() -> Vec<StrongholdPlan> {
  let spots = [(100, -200), (-37, 51), (0, 0)];
  let mut out: Vec<StrongholdPlan> = HEIGHTS
    .iter()
    .zip(spots)
    .map(|(&g, axis)| {
      StrongholdPlan::stronghold(&site_at(7 + i64::from(g), axis, g))
    })
    .collect();
  let content = Content::get();
  for (seed, x, z) in [(11, 2500, 2500), (12, -4000, 1000), (13, 0, 0)] {
    let gen = Generator::new(seed, content);
    let site = gen.stronghold_site_nearest(x, z);
    out.push(StrongholdPlan::clone(&gen.stronghold_plan(&site)));
  }
  out
}

/// The role of `p`, which must lie in the plan.
fn role(plan: &StrongholdPlan, p: BlockPos) -> R {
  plan
    .role_at(p)
    .unwrap_or_else(|| panic!("the plan has no say at {p:?}"))
}

/// The cell at local `(u, y, v)` of `plan`.
fn at(plan: &StrongholdPlan, u: i32, y: i32, v: i32) -> BlockPos {
  let (ax, az) = plan.site().axis;
  BlockPos::new(ax + u, y, az + v)
}

/// The boxes of `part` and `level`, in plan order.
fn boxes(plan: &StrongholdPlan, part: PlanPart, level: u8) -> Vec<PlanBox> {
  plan
    .boxes_of(part)
    .filter(|b| b.level == level)
    .copied()
    .collect()
}

/// The level numbers the plan has, top first.
fn numbers(plan: &StrongholdPlan) -> Vec<u8> {
  let first = plan.site().first_number();
  (0..plan.site().levels).map(|i| first + i).collect()
}

/// The staging floor of level `number`.
fn floor_of(plan: &StrongholdPlan, number: u8) -> i32 {
  let site = plan.site();
  site.first_floor() - 12 * i32::from(number - site.first_number())
}

/// Whether `r` holds a body at a cell of an open room.
fn is_open(r: R) -> bool {
  !r.is_solid()
}

/// The runs of open cells of the column `(x, z)` inside `b`, as
/// `(lowest y, length)`.
fn column_runs(plan: &StrongholdPlan, b: &CellBox, x: i32, z: i32)
  -> Vec<(i32, i32)>
{
  // R541: a ramp of an arena interior is a step of one cell on the floor
  // of the box; it is cover, like a ledge. The steps of the corner rooms
  // are no part of the free height, and stay out of it.
  let arena = plan.boxes().iter().any(|a| {
    a.area == *b
      && matches!(
        a.part,
        PlanPart::FirstRank | PlanPart::SecondRank | PlanPart::Champion
      )
  });
  let mut runs: Vec<(i32, i32)> = Vec::new();
  let mut last_open = false;
  for y in b.lo[1]..=b.hi[1] {
    let r = role(plan, BlockPos::new(x, y, z));
    // A bed, a chest or a brazier stands in the free height.
    // R544: a central lamp that stands in the top block of a piece of
    // cover is cover too; a lamp in a floor lies under the room's box.
    let free = is_open(r)
      || furniture(r)
      || (arena && matches!(r, R::Stair { .. } | R::Lamp));
    if free && !last_open {
      runs.push((y, 1));
    } else if free {
      runs.last_mut().expect("a run is open").1 += 1;
    }
    last_open = free;
  }
  runs
}

/// Whether `r` is an object that stands on a room floor.
///
/// R541: the cover of an arena, the pilasters of a wall and the steps of
/// a ceiling (`Dress` and `Relief`) and the unlit braziers stand in the
/// free height of the room as a bed does. The sizes of table 8.2 are the
/// room's box, free but for what stands in it; they are not reduced by
/// the cover (design 9.3) and the relief (design 14.2) the room carries.
fn furniture(r: R) -> bool {
  matches!(
    r,
    R::BedHead { .. }
      | R::BedFoot { .. }
      | R::ProvisionChest { .. }
      | R::Vault { .. }
      | R::Lore { .. }
      | R::Brazier { .. }
      | R::BrazierUnlit { .. }
      | R::Dress { .. }
      | R::Relief { .. }
  )
}

/// Checks that room `b` has a free height of `b.clear` over every cell of
/// its footprint, measured from the plan's cells, and returns the lowest
/// and highest floor level (the lowest free cell of a column).
fn measure_room(plan: &StrongholdPlan, b: &PlanBox) -> (i32, i32) {
  let (mut low, mut high) = (i32::MAX, i32::MIN);
  for x in b.area.lo[0]..=b.area.hi[0] {
    for z in b.area.lo[2]..=b.area.hi[2] {
      let runs = column_runs(plan, &b.area, x, z);
      assert_eq!(
        runs.len(),
        1,
        "{:?} level {}: column ({x}, {z}) has runs {runs:?}",
        b.part,
        b.level
      );
      let (floor, len) = runs[0];
      assert_eq!(
        len, b.clear,
        "{:?} level {}: column ({x}, {z}) is {len} high",
        b.part, b.level
      );
      low = low.min(floor);
      high = high.max(floor);
    }
  }
  (low, high)
}

/// Whether a walker passes the cell `p`.
fn passable(plan: &StrongholdPlan, p: BlockPos, open: Open) -> bool {
  match plan.role_at(p) {
    Some(R::Air) => true,
    Some(R::Gate { .. }) => open.gates,
    Some(R::Ward { .. }) => open.wards,
    _ => false,
  }
}

/// Whether a stair stands at `p`.
fn is_stair(plan: &StrongholdPlan, p: BlockPos) -> bool {
  matches!(plan.role_at(p), Some(R::Stair { .. }))
}

/// Whether feet at `p` stand on a floor with room for a body.
fn standable(plan: &StrongholdPlan, p: BlockPos, open: Open) -> bool {
  passable(plan, p, open)
    && passable(plan, p.add(0, 1, 0), open)
    && plan
      .role_at(p.add(0, -1, 0))
      .is_some_and(|r| r.is_floor())
}

/// The cells a walker with feet at `p` can step to. A change of level is
/// one cell, and a stair is part of it.
fn steps(
  plan: &StrongholdPlan,
  p: BlockPos,
  open: Open,
  up: bool,
) -> Vec<BlockPos> {
  let mut out = Vec::new();
  for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
    let q = p.add(dx, 0, dz);
    if standable(plan, q, open) {
      out.push(q);
    }
    let down = q.add(0, -1, 0);
    if passable(plan, q.add(0, 1, 0), open)
      && standable(plan, down, open)
      && (is_stair(plan, p.add(0, -1, 0))
        || is_stair(plan, down.add(0, -1, 0)))
    {
      out.push(down);
    }
    let above = q.add(0, 1, 0);
    if up
      && passable(plan, p.add(0, 2, 0), open)
      && standable(plan, above, open)
      && (is_stair(plan, p.add(0, -1, 0))
        || is_stair(plan, above.add(0, -1, 0)))
    {
      out.push(above);
    }
  }
  out
}

/// Every cell reachable from `start`, with the cell each was reached
/// from, staying where `keep` says.
fn reach(
  plan: &StrongholdPlan,
  start: BlockPos,
  open: Open,
  up: bool,
  keep: &dyn Fn(BlockPos) -> bool,
) -> HashMap<BlockPos, BlockPos> {
  assert!(standable(plan, start, open), "start {start:?} is not standable");
  let mut from = HashMap::new();
  from.insert(start, start);
  let mut queue = VecDeque::from([start]);
  while let Some(p) = queue.pop_front() {
    for q in steps(plan, p, open, up) {
      if keep(q) && !from.contains_key(&q) {
        from.insert(q, p);
        queue.push_back(q);
      }
    }
  }
  from
}

/// The path from `start` to `to`, start first.
fn path_to(
  from: &HashMap<BlockPos, BlockPos>,
  to: BlockPos,
) -> Vec<BlockPos> {
  let mut path = vec![to];
  let mut at = to;
  while from[&at] != at {
    at = from[&at];
    path.push(at);
  }
  path.reverse();
  path
}

/// The cell in front of the door, on the plaza.
fn plaza_start(plan: &StrongholdPlan) -> BlockPos {
  plan.door().add(0, 0, 2)
}

/// The cell of the camp the walks aim for: just inside the camp door.
fn camp_cell(plan: &StrongholdPlan) -> BlockPos {
  let d = plan.site().deep_floor();
  at(plan, -1, d + 3, 14)
}

/// The room or passage box that holds `p`, if any, as its index.
fn room_index(plan: &StrongholdPlan, p: BlockPos) -> Option<usize> {
  plan.boxes().iter().position(|b| {
    matches!(
      b.part,
      PlanPart::Staging
        | PlanPart::FirstRank
        | PlanPart::SecondRank
        | PlanPart::Champion
        | PlanPart::CornerStair
        | PlanPart::Reward
        | PlanPart::Tunnel
        | PlanPart::DeepHall
    ) && b.area.contains(p)
  })
}

/// The open cells a walker with the given doors can reach from inside
/// `b`, both ways on stairs.
fn confined(plan: &StrongholdPlan, b: &PlanBox, open: Open) -> usize {
  let start = b
    .area
    .cells()
    .find(|&p| standable(plan, p, open) && p.y == b.feet)
    .expect("a standing cell in the room");
  let from = reach(plan, start, open, true, &|_| true);
  from
    .keys()
    .filter(|p| !b.area.contains(**p))
    .count()
}

/// The doors, gates and wards that touch the open cells of `b`.
fn doors_of(plan: &StrongholdPlan, b: &PlanBox) -> Vec<PlanBox> {
  plan
    .boxes()
    .iter()
    .filter(|d| {
      matches!(d.part, PlanPart::Door | PlanPart::Gate | PlanPart::Ward)
    })
    .filter(|d| {
      d.area.cells().any(|c| {
        Direction::ALL.iter().any(|&dir| {
          let n = c.offset(dir);
          b.area.contains(n)
            && !d.area.contains(n)
            && plan.role_at(n).is_some_and(|r| !r.is_solid())
        })
      })
    })
    .copied()
    .collect()
}

/// The cells of every door, gate and ward.
fn door_cells(plan: &StrongholdPlan) -> HashSet<BlockPos> {
  plan
    .boxes()
    .iter()
    .filter(|b| {
      matches!(b.part, PlanPart::Door | PlanPart::Gate | PlanPart::Ward)
    })
    .flat_map(|b| b.area.cells())
    .collect()
}

/// The connected parts of the open cells of the plan, with every door,
/// gate and ward cell taken as a wall.
fn components(plan: &StrongholdPlan) -> HashMap<BlockPos, u32> {
  let doors = door_cells(plan);
  let mut label: HashMap<BlockPos, u32> = HashMap::new();
  let mut next = 0_u32;
  for start in plan.bounds().cells() {
    let open = |p: BlockPos| {
      plan.role_at(p).is_some_and(|r| !r.is_solid()) && !doors.contains(&p)
    };
    if !open(start) || label.contains_key(&start) {
      continue;
    }
    label.insert(start, next);
    let mut queue = VecDeque::from([start]);
    while let Some(p) = queue.pop_front() {
      for dir in Direction::ALL {
        let q = p.offset(dir);
        if open(q) && !label.contains_key(&q) {
          label.insert(q, next);
          queue.push_back(q);
        }
      }
    }
    next += 1;
  }
  label
}

/// The cells a line from `a` to `b` passes, found by sampling at the
/// checker's rate, without `a` and `b`.
fn line(a: BlockPos, b: BlockPos) -> Vec<BlockPos> {
  let from = [a.x, a.y, a.z].map(|c| f64::from(c) + 0.5);
  let to = [b.x, b.y, b.z].map(|c| f64::from(c) + 0.5);
  let length = (0..3)
    .map(|i| (to[i] - from[i]).powi(2))
    .sum::<f64>()
    .sqrt();
  let cells = length.ceil().max(1.0) as i32;
  let steps = cells * RAY_SAMPLES;
  let mut out = Vec::new();
  for k in 0..=steps {
    let t = f64::from(k) / f64::from(steps);
    let p = [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * t);
    let c = BlockPos::new(
      p[0].floor() as i32,
      p[1].floor() as i32,
      p[2].floor() as i32,
    );
    if c != a && c != b && !out.contains(&c) {
      out.push(c);
    }
  }
  out
}

/// The sanctuary plans the checks run on.
fn sanctuaries() -> Vec<StrongholdPlan> {
  [(100, -200), (-37, 51), (0, 0), (-1, -1), (8, 7)]
    .iter()
    .map(|&axis| {
      StrongholdPlan::sanctuary(&site_at(3, axis, 70))
    })
    .collect()
}

/// The cell at local `(u, y, v)` of a sanctuary plan.
fn at_sanctuary(plan: &StrongholdPlan, u: i32, y: i32, v: i32) -> BlockPos {
  let (sx, sz) = plan.site().sanctuary_axis();
  BlockPos::new(sx + u, y, sz + v)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// ---- T6: sizes ----------------------------------------------------------

#[test]
fn r529_t6_staging_halls_and_arenas_have_the_table_sizes() {
  for plan in plans() {
    for n in numbers(&plan) {
      let f = floor_of(&plan, n);
      // (part, size x y z, floor of the feet)
      let table = [
        (PlanPart::Staging, [21, 7, 15], f),
        (PlanPart::FirstRank, [15, 9, 21], f - 3),
        (PlanPart::SecondRank, [21, 9, 15], f - 6),
        (PlanPart::Champion, [15, 9, 21], f - 9),
      ];
      for (part, size, feet) in table {
        let found = boxes(&plan, part, n);
        assert_eq!(found.len(), 1, "{part:?} of level {n}");
        let b = found[0];
        assert_eq!(b.area.size(), size, "{part:?} of level {n}");
        assert_eq!(b.feet, feet, "{part:?} of level {n}");
        assert_eq!(measure_room(&plan, &b), (feet, feet));
      }
    }
  }
}

#[test]
fn r529_t6_corner_rooms_and_reward_rooms_step_down_3() {
  for plan in plans() {
    for n in numbers(&plan) {
      let f = floor_of(&plan, n);
      let corners = boxes(&plan, PlanPart::CornerStair, n);
      assert_eq!(corners.len(), 3, "three corner rooms on level {n}");
      for (b, high) in corners.iter().zip([f, f - 3, f - 6]) {
        assert_eq!(b.area.size()[0], 15);
        assert_eq!(b.area.size()[2], 15);
        assert_eq!(b.feet, high);
        let (low, top) = measure_room(&plan, b);
        assert_eq!((top, low), (high, high - 3), "corner room of {n}");
      }
      let reward = boxes(&plan, PlanPart::Reward, n);
      assert_eq!(reward.len(), 1);
      assert_eq!(reward[0].feet, f - 9);
      assert_eq!(reward[0].area.size()[0], 15);
      assert_eq!(reward[0].area.size()[2], 15);
      // R629: the steps end at a landing in the room, before the door of
      // the next hall, so the room falls by 3 as the corner rooms do.
      // Before, the bottom stair stood in the cell before that door.
      let (low, top) = measure_room(&plan, &reward[0]);
      assert_eq!((top, low), (f - 9, f - 12));
    }
  }
}

#[test]
fn r529_t6_the_corner_rooms_stand_where_the_route_needs_them() {
  // Front left, back left, back right, then the reward room front right.
  let plan = &plans()[0];
  let (ax, az) = plan.site().axis;
  let n = 1;
  let c = boxes(plan, PlanPart::CornerStair, n);
  let corner = |b: &PlanBox| (b.area.lo[0] - ax, b.area.lo[2] - az);
  assert_eq!(corner(&c[0]), (-26, 12));
  assert_eq!(corner(&c[1]), (-26, -26));
  assert_eq!(corner(&c[2]), (12, -26));
  let r = boxes(plan, PlanPart::Reward, n)[0];
  assert_eq!(corner(&r), (12, 12));
  let hall = boxes(plan, PlanPart::Staging, n)[0];
  assert_eq!(hall.area.lo[2] - az, 12, "the hall is at the front");
}

#[test]
fn r529_t6_the_deep_hall_the_camp_and_the_dais() {
  for plan in plans() {
    let d = plan.site().deep_floor();
    let hall = plan.boxes_of(PlanPart::DeepHall).next().expect("hall");
    assert_eq!(hall.area.size(), [33, 13, 33]);
    assert_eq!(hall.feet, d);
    // Free to the ceiling over every cell of the floor of the hall; the
    // camp, the dais and the ledge of the last flight stand in it.
    for x in hall.area.lo[0]..=hall.area.hi[0] {
      for z in hall.area.lo[2]..=hall.area.hi[2] {
        let ceiling = BlockPos::new(x, d + 13, z);
        let (u, v) = (x - plan.site().axis.0, z - plan.site().axis.1);
        let alcove = (-5..=5).contains(&u) && (6..=9).contains(&v);
        // R629: beside the last flight stand rails, two of them up to the
        // ceiling.
        let rail = (-2..=3).contains(&u) && (v == 5 || v == 10);
        if !alcove && !rail {
          let runs = column_runs(&plan, &hall.area, x, z);
          let (from, len) = *runs.last().expect("an open run");
          assert_eq!(from + len - 1, d + 12, "column ({x}, {z}): {runs:?}");
        }
        assert!(
          role(&plan, ceiling).is_solid() || alcove,
          "an open ceiling at {ceiling:?}"
        );
      }
    }
    let last = floor_of(&plan, 5);
    assert_eq!(d, last - 26, "26 below the last staging hall");
    let camp = plan.boxes_of(PlanPart::Camp).next().expect("camp");
    assert_eq!(camp.area.size()[0], 33);
    assert_eq!(camp.area.size()[2], 9);
    assert_eq!(camp.feet, d + 3);
    for x in camp.area.lo[0]..=camp.area.hi[0] {
      for z in camp.area.lo[2]..=camp.area.hi[2] {
        let under = role(&plan, BlockPos::new(x, d + 2, z));
        assert!(under.is_solid(), "terrace cell under ({x}, {z})");
      }
    }
    let front = hall.area.hi[2];
    assert_eq!(camp.area.hi[2], front, "the camp lies at the front wall");
    let dais = plan.boxes_of(PlanPart::Dais).next().expect("dais");
    assert_eq!(dais.area.size(), [9, 3, 9]);
    assert_eq!(dais.area.lo[1], d);
    for p in dais.area.cells() {
      assert!(role(&plan, p).is_solid());
    }
    // R629: an apron of the dais's height reaches 8 cells from the axis,
    // and to the camp at the front. R544: a flight of three stairs leads
    // from its edge on the other three sides, one for each cell of rise,
    // by the owner's rule: the top stair in the layer of the apron's top
    // blocks (d + 2), the bottom one on the hall's floor (d). The rings 9,
    // 10 and 11 from the axis hold them, on both sides of the middle.
    for u in -8..=8 {
      for v in -8..=7 {
        let top = role(&plan, at(&plan, u, d + 2, v));
        let stair = matches!(top, R::Stair { .. });
        let flat = top == R::PortalFrame || (top.is_floor() && !stair);
        assert!(flat, "the apron at {u},{v}: {top:?}");
      }
    }
    for (ring, y) in [(9, d + 2), (10, d + 1), (11, d)] {
      for lane in [-4, -1, 1, 4] {
        for (du, dv) in [(lane, -ring), (ring, lane), (-ring, lane)] {
          let step = role(&plan, at(&plan, du, y, dv));
          assert!(matches!(step, R::Stair { .. }), "step {du},{y},{dv}");
        }
      }
    }
  }
}

#[test]
fn r529_t6_the_deep_hall_has_the_largest_floor_underground() {
  for plan in plans() {
    let hall = plan.boxes_of(PlanPart::DeepHall).next().expect("hall");
    let area = |b: &PlanBox| b.area.size()[0] * b.area.size()[2];
    for b in plan.boxes() {
      let room = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
          | PlanPart::Camp
          | PlanPart::Tunnel
      );
      if room {
        assert!(area(b) < area(hall), "{:?} is not smaller", b.part);
      }
    }
  }
}

#[test]
fn r529_t6_the_well_the_stair_and_the_perimeter() {
  for plan in plans() {
    let site = *plan.site();
    let (g, d) = (site.g, site.deep_floor());
    let well = plan.boxes_of(PlanPart::Well).next().expect("well");
    assert_eq!(well.area.size()[0], 11);
    assert_eq!(well.area.size()[2], 11);
    assert_eq!(well.area.lo[1], d + 13, "from the deep hall's ceiling");
    assert!(well.area.hi[1] > g, "up to the Gatehouse");
    // Closed to the body by grate sides.
    for k in -5..=5 {
      for (u, v) in [(k, 5), (k, -5), (5, k), (-5, k)] {
        for y in (d + 13)..=(g + 1) {
          assert_eq!(role(&plan, at(&plan, u, y, v)), R::Grate);
        }
      }
    }
    // The stair ring is 4 wide: tower inside 19, Well 11. Measured from
    // the cells, along four lines three cells off the axes (the doorway
    // is on the south axis), at the plaza's level: the Well's grate side,
    // then four open cells, then the tower's wall. R627: on the east side
    // the first flight of the tower's stair fills the four.
    let tower = plan.boxes_of(PlanPart::Gatehouse).next().expect("tower");
    assert_eq!(tower.area.size()[0], 19);
    for (du, dv) in [(1_i32, 0_i32), (-1, 0), (0, 1), (0, -1)] {
      let cell = |k: i32| {
        at(&plan, du * k + 3 * dv.abs(), g, dv * k + 3 * du.abs())
      };
      assert_eq!(role(&plan, cell(5)), R::Grate, "the Well's side");
      let way = |k: i32| {
        let r = role(&plan, cell(k));
        !r.is_solid() || matches!(r, R::Stair { .. } | R::Trim { .. })
      };
      let open = (6..=11).take_while(|&k| way(k));
      assert_eq!(open.count(), 4, "the ring along ({du}, {dv})");
      assert!(role(&plan, cell(10)).is_solid(), "the tower's wall");
    }
    // Perimeter: 3 layers of unbreakable material, 59 by 59.
    let mass = site.underground_box();
    assert_eq!(mass.size()[0], 59);
    assert_eq!(mass.size()[2], 59);
    let (ax, az) = site.axis;
    for p in mass.cells() {
      let (u, v) = (p.x - ax, p.z - az);
      let side = 29 - u.abs().max(v.abs());
      let down = p.y - mass.lo[1];
      let up = mass.hi[1] - p.y;
      let layer = side.min(down).min(up);
      if layer > 2 {
        continue;
      }
      let gap = u.abs().max(v.abs()) <= 10 && up <= 2;
      if gap {
        continue;
      }
      let r = role(&plan, p);
      assert!(r.is_unbreakable(), "layer {layer} at {p:?} is {r:?}");
      if layer <= 1 {
        assert_eq!(r, R::Bedrock, "outer layers are bedrock at {p:?}");
      }
    }
  }
}

#[test]
fn r529_t6_the_levels_fall_16_then_12_and_the_hall_is_90_down() {
  let plan = &plans()[0];
  let site = plan.site();
  assert_eq!(site.levels, 5);
  assert_eq!(floor_of(plan, 1), site.g - 16);
  for n in 1..5 {
    assert_eq!(floor_of(plan, n) - floor_of(plan, n + 1), 12);
  }
  assert_eq!(site.g - site.deep_floor(), 90);
}

#[test]
fn r529_t6_the_gatehouse_and_the_plaza() {
  for plan in plans() {
    let g = plan.site().g;
    // The wall is closed at 21 by 21 but for one doorway of 3 by 4. R627: it
    // is thicker than one cell now. Where the innermost cell is open, for a
    // niche, the next one is not; a window is shut by grates and lamps.
    for y in g..(g + 24) {
      for k in -10..=10 {
        for (u, v) in [(k, 10), (k, -10), (10, k), (-10, k)] {
          let r = role(&plan, at(&plan, u, y, v));
          let doorway = v == 10 && u.abs() <= 1 && y < g + 4;
          if doorway {
            assert_eq!(r, R::Air, "doorway at {u},{y},{v}");
          } else if r == R::Air {
            let out = |c: i32| c + i32::from(c.abs() == 10) * c.signum();
            let behind = role(&plan, at(&plan, out(u), y, out(v)));
            let shut = matches!(behind, R::Brick | R::Lamp);
            assert!(shut, "a gap in the tower wall at {u},{y},{v}");
          } else {
            let wall = matches!(r, R::Brick | R::Lamp | R::Grate);
            assert!(wall, "tower wall at {u},{y},{v} is {r:?}");
          }
        }
      }
    }
    // R627: the crown with its fires stands in the top layers of the world,
    // and the middle of the tower is open at the old crown row as before.
    let top = plan.tower().expect("a tower").bounds().hi[1];
    assert_eq!((top, role(&plan, at(&plan, 0, top, 0))), (319, R::Fire));
    assert_eq!(role(&plan, at(&plan, 0, g + 24, 0)), R::Air);
    // The plaza is 53 by 53 paving and the sign, nothing else. R627: the
    // foot of the tower reaches to 15 cells from the axis, and its corners,
    // 12 cells and more from the middle of a side, to 17, so that no mark is
    // covered. From 12 rows up a string course reaches to 16.
    let mut accent = 0;
    for u in -26..=26 {
      for v in -26..=26 {
        let r = role(&plan, at(&plan, u, g - 1, v));
        let tower = u.abs() <= 10 && v.abs() <= 10;
        if tower {
          continue;
        }
        assert!(matches!(r, R::Paving | R::Accent), "plaza {u},{v}: {r:?}");
        if r == R::Accent {
          accent += 1;
        }
        for y in g..=(g + 24) {
          let foot = if u.abs().min(v.abs()) >= 12 {
            17
          } else if y < g + 12 {
            15
          } else {
            16
          };
          if u.abs().max(v.abs()) > foot {
            assert_eq!(role(&plan, at(&plan, u, y, v)), R::Air);
          }
        }
      }
    }
    assert_eq!(accent, 12 * 25, "twelve marks of 5 by 5");
    // The door.
    let door = plan.door();
    let (ax, az) = plan.site().axis;
    assert_eq!(door, BlockPos::new(ax, g, az + 10));
  }
}

#[test]
fn r529_the_sign_is_the_figure_of_the_ritual_at_large_scale() {
  let plan = &plans()[0];
  let g = plan.site().g;
  // 5 by 5 with 3 marks a side and empty corners, scaled by 9: marks at
  // 18 from the middle, empty at (18, 18).
  let mark = |u: i32, v: i32| role(plan, at(plan, u, g - 1, v)) == R::Accent;
  for a in [-9, 0, 9] {
    for edge in [-18, 18] {
      assert!(mark(edge, a) && mark(a, edge), "mark at {edge},{a}");
    }
  }
  for corner in [(18, 18), (18, -18), (-18, 18), (-18, -18)] {
    assert!(!mark(corner.0, corner.1), "corner {corner:?} is empty");
  }
  for inner in [(9, 0), (0, 9), (9, 9), (0, 0)] {
    assert!(!mark(inner.0, inner.1), "inner {inner:?} is empty");
  }
  // Every mark lies between the tower's wall (10) and the plaza's edge
  // (26). The foot of the tower stands clear of them (R627).
  for u in -26..=26 {
    for v in -26..=26 {
      if mark(u, v) {
        let far = u.abs().max(v.abs());
        assert!((11..=26).contains(&far), "mark outside its band");
      }
    }
  }
}

// ---- The fill list and the table agree -----------------------------------

#[test]
fn r529_role_at_agrees_with_the_ordered_fills() {
  for plan in plans() {
    // The whole table, cell by cell, against the ordered fills replayed
    // in the test (a later fill wins).
    let b = plan.bounds();
    let size = b.size().map(|n| usize::try_from(n).expect("size"));
    let index = |p: BlockPos| {
      let at = |c: i32, a: usize| usize::try_from(c - b.lo[a]).expect("in");
      (at(p.y, 1) * size[2] + at(p.z, 2)) * size[0] + at(p.x, 0)
    };
    let mut replay: Vec<Option<R>> = vec![None; size[0] * size[1] * size[2]];
    for f in plan.fills() {
      let [lo, hi] = [f.area.lo, f.area.hi].map(|c| {
        BlockPos::new(c[0], c[1], c[2])
      });
      assert!(b.contains(lo) && b.contains(hi), "a fill leaves the plan");
      for p in f.area.cells() {
        replay[index(p)] = Some(f.role);
      }
    }
    for p in b.cells() {
      assert!(replay[index(p)].is_some(), "no fill reaches {p:?}");
      assert_eq!(plan.role_at(p), replay[index(p)], "at {p:?}");
    }
    // The oracle read straight from the list agrees on a sample.
    let mut state: u64 = 0x1234_5678_9ABC_DEF1;
    let mut next = |m: i32| {
      state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
      i32::try_from((state >> 33) % u64::try_from(m).expect("m")).expect("i")
    };
    for _ in 0..3000 {
      let s = b.size();
      let p = BlockPos::new(
        b.lo[0] + next(s[0]),
        b.lo[1] + next(s[1]),
        b.lo[2] + next(s[2]),
      );
      assert_eq!(plan.role_at(p), plan.role_from_fills(p), "at {p:?}");
    }
    // Outside the plan's box neither the table nor the fills have a say.
    for out in [
      BlockPos::new(b.lo[0] - 1, b.lo[1], b.lo[2]),
      BlockPos::new(b.hi[0] + 1, b.hi[1], b.hi[2]),
      BlockPos::new(b.lo[0], b.lo[1] - 1, b.lo[2]),
      BlockPos::new(b.hi[0], b.hi[1] + 1, b.hi[2] + 5),
    ] {
      assert_eq!(plan.role_at(out), None);
      assert_eq!(plan.role_from_fills(out), None);
    }
    // Every cell the named points stand on agrees as well.
    for pt in plan.points() {
      assert_eq!(plan.role_at(pt.pos), plan.role_from_fills(pt.pos));
    }
  }
}

#[test]
fn r529_a_plan_is_a_function_of_its_site() {
  let site = site_at(9, (5, 5), 70);
  let a = StrongholdPlan::stronghold(&site);
  let b = StrongholdPlan::stronghold(&site);
  assert_eq!(a.fills(), b.fills());
  assert_eq!(a.boxes(), b.boxes());
  assert_eq!(a.points(), b.points());
  assert_eq!(a.sight_cells(), b.sight_cells());
  let s1 = StrongholdPlan::sanctuary(&site);
  let s2 = StrongholdPlan::sanctuary(&site);
  assert_eq!(s1.fills(), s2.fills());
}

#[test]
fn r529_a_plan_moves_with_its_axis_and_nothing_else() {
  let a = StrongholdPlan::stronghold(&site_at(9, (0, 0), 70));
  let b = StrongholdPlan::stronghold(&site_at(9, (64, -48), 70));
  assert_eq!(a.fills().len(), b.fills().len());
  for (fa, fb) in a.fills().iter().zip(b.fills()) {
    assert_eq!(fa.role, fb.role);
    assert_eq!(fa.area.shift(64, 0, -48), fb.area);
  }
}

// ---- T3: completeness ----------------------------------------------------

#[test]
fn r529_t3_every_part_exists_for_every_level() {
  for plan in plans() {
    for n in numbers(&plan) {
      let count = |part| boxes(&plan, part, n).len();
      assert_eq!(count(PlanPart::Staging), 1);
      assert_eq!(count(PlanPart::FirstRank), 1);
      assert_eq!(count(PlanPart::SecondRank), 1);
      assert_eq!(count(PlanPart::Champion), 1);
      assert_eq!(count(PlanPart::CornerStair), 3);
      assert_eq!(count(PlanPart::Reward), 1);
      assert_eq!(count(PlanPart::Window), 4, "a window for each");
      assert_eq!(count(PlanPart::Gate), 6, "two gates to each arena");
      let level = |kind| {
        plan
          .points_of(kind)
          .filter(|p| p.level == n)
          .count()
      };
      // R669: one vault, on the last level. R668: two signs with the lore.
      assert_eq!(level(PointKind::Vault), usize::from(n == 5));
      assert_eq!(level(PointKind::Lore), 2);
      assert_eq!(level(PointKind::Former), if n == 5 { 1 } else { 2 });
      assert_eq!(level(PointKind::WindowEye), 4);
      // As many braziers as the level number.
      assert_eq!(level(PointKind::Brazier), usize::from(n));
    }
    let well_doors = plan
      .boxes()
      .iter()
      .filter(|b| b.part == PlanPart::Door && b.slot == 0 && b.level > 0)
      .count();
    assert_eq!(well_doors, numbers(&plan).len());
    assert_eq!(plan.boxes_of(PlanPart::Tunnel).count(), 1);
    assert_eq!(plan.boxes_of(PlanPart::DeepHall).count(), 1);
    assert_eq!(plan.boxes_of(PlanPart::Shrine).count(), 1);
    assert_eq!(plan.points_of(PointKind::Fire).count(), 4);
  }
}

#[test]
fn r668_the_lore_hangs_before_him_who_comes_from_the_last_wave() {
  for plan in plans() {
    for n in numbers(&plan) {
      let room = boxes(&plan, PlanPart::Reward, n)[0];
      let arena = boxes(&plan, PlanPart::Champion, n)[0];
      // He comes through the gate between the two, to the south.
      let gate = boxes(&plan, PlanPart::Gate, n)
        .into_iter()
        .find(|g| g.slot == 2 && g.area.lo[2] > arena.area.hi[2])
        .expect("the gate to the reward room");
      let mid = (gate.area.lo[0] + gate.area.hi[0]) / 2;
      let mut signs: Vec<_> = plan
        .points_of(PointKind::Lore)
        .filter(|p| p.level == n)
        .collect();
      signs.sort_by_key(|p| p.slot);
      let rows: Vec<i32> =
        signs.iter().map(|p| p.pos.y - room.feet).collect();
      assert_eq!(rows, [2, 1], "level {n}: over the feet, the first above");
      for sign in signs {
        assert_eq!(role(&plan, sign.pos), R::Lore { level: n });
        assert_eq!(sign.pos.x, mid, "level {n}: in the line of the gate");
        assert_eq!(sign.pos.z, room.area.hi[2], "against the south wall");
        // An unbreakable wall behind it, and nothing before it up to the
        // gate, so that he sees it from the first step on.
        let wall = role(&plan, sign.pos.add(0, 0, 1));
        assert!(wall.is_unbreakable(), "level {n}: {wall:?}");
        for z in gate.area.hi[2] + 1..sign.pos.z {
          let at = BlockPos::new(mid, sign.pos.y, z);
          assert_eq!(role(&plan, at), R::Air, "level {n} at {at:?}");
        }
        for side in [-1, 1] {
          let beside = role(&plan, sign.pos.add(side, 0, 0));
          assert_eq!(beside, R::Air, "level {n}: the bay is open");
        }
      }
    }
  }
}

#[test]
fn r669_the_upper_reward_rooms_are_empty() {
  for plan in plans() {
    for former in plan.points_of(PointKind::Former) {
      assert_eq!(role(&plan, former.pos), R::Air, "{former:?}");
    }
    let vaults: Vec<u8> =
      plan.points_of(PointKind::Vault).map(|p| p.level).collect();
    assert_eq!(vaults, [5]);
    let written = plan
      .bounds()
      .cells()
      .filter(|p| matches!(plan.role_at(*p), Some(R::Vault { .. })))
      .count();
    assert_eq!(written, 1);
  }
}

#[test]
fn r529_t3_six_places_have_beds_and_two_chests_each() {
  let plan = &plans()[0];
  for place in 0..6_u8 {
    let beds: Vec<_> = plan
      .points_of(PointKind::BedHead)
      .filter(|p| p.level == place)
      .collect();
    assert!(beds.len() >= 4, "place {place} has {} beds", beds.len());
    for b in &beds {
      let foot = plan
        .points_of(PointKind::BedFoot)
        .find(|f| f.level == place && f.slot == b.slot)
        .expect("a bed has a foot");
      assert_eq!(foot.pos.y, b.pos.y);
      assert_eq!(
        (foot.pos.x - b.pos.x).abs() + (foot.pos.z - b.pos.z).abs(),
        1
      );
      assert!(matches!(role(plan, b.pos), R::BedHead { .. }));
      assert!(matches!(role(plan, foot.pos), R::BedFoot { .. }));
    }
    let chests = plan
      .points_of(PointKind::ProvisionChest)
      .filter(|p| p.level == place)
      .count();
    assert!(chests >= 2, "place {place} has {chests} chests");
  }
  let places: HashSet<u8> =
    plan.points_of(PointKind::BedHead).map(|p| p.level).collect();
  assert_eq!(places.len(), 6, "six places with beds");
}

#[test]
fn r529_t3_wards_stand_at_every_landing_after_the_first() {
  for plan in plans() {
    let nums = numbers(&plan);
    let wards: Vec<PlanBox> =
      plan.boxes_of(PlanPart::Ward).copied().collect();
    assert_eq!(wards.len(), nums.len(), "levels 2.. and the last flight");
    for w in &wards {
      for p in w.area.cells() {
        assert!(matches!(role(&plan, p), R::Ward { .. }));
      }
    }
    // Ward `credit` is the champion above: landing k needs credit k - 1.
    let credits: Vec<u8> = wards.iter().map(|w| w.slot).collect();
    let mut expected: Vec<u8> = nums.iter().skip(1).map(|n| n - 1).collect();
    expected.push(*nums.last().expect("levels"));
    assert_eq!(credits, expected);
  }
}

#[test]
fn r529_t3_the_shrine_holds_an_upright_nether_portal() {
  for plan in plans() {
    let frames: Vec<_> = plan
      .points_of(PointKind::PortalFrame)
      .filter(|p| p.level == 0)
      .collect();
    let cells: Vec<_> = plan
      .points_of(PointKind::PortalCell)
      .filter(|p| p.level == 0)
      .collect();
    assert_eq!(frames.len(), 12);
    assert_eq!(cells.len(), 9);
    for p in &cells {
      assert_eq!(role(&plan, p.pos), R::Portal { axis: Axis::X });
    }
    // The frame closes the portal on all four sides.
    let d = plan.site().deep_floor();
    for p in &cells {
      for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let n = BlockPos::new(p.pos.x + dx, p.pos.y + dy, p.pos.z);
        let r = role(&plan, n);
        assert!(
          matches!(r, R::Portal { .. } | R::PortalFrame),
          "neighbour of a portal cell is {r:?}"
        );
      }
      assert!(p.pos.y >= d + 3);
    }
    // The shrine is closed: its walls and roof surround its inside.
    let shrine = plan.boxes_of(PlanPart::Shrine).next().expect("shrine");
    let walls = shrine
      .area
      .cells()
      .filter(|&p| role(&plan, p) == R::ShrineWall)
      .count();
    assert!(walls > 60, "the shrine has {walls} wall cells");
    let arrive = plan
      .points_of(PointKind::DeepArrival)
      .next()
      .expect("an arrival point")
      .pos;
    assert_eq!(role(&plan, arrive), R::Air);
    assert!(shrine.area.contains(arrive));
  }
}

// ---- T4: one way down ----------------------------------------------------

#[test]
fn r529_t4_the_route_runs_room_by_room_and_never_rises() {
  for plan in plans() {
    let closed_wards = Open {
      gates: true,
      wards: false,
    };
    let start = plaza_start(&plan);
    let from = reach(&plan, start, closed_wards, false, &|_| true);
    let camp = camp_cell(&plan);
    assert!(from.contains_key(&camp), "the camp is reachable");
    let path = path_to(&from, camp);
    // The feet never rise, and every change is a step on a stair.
    for w in path.windows(2) {
      assert!(w[1].y <= w[0].y, "the feet rise at {:?}", w[1]);
      if w[1].y != w[0].y {
        assert!(
          is_stair(&plan, w[0].add(0, -1, 0))
            || is_stair(&plan, w[1].add(0, -1, 0)),
          "a step off a stair at {:?}",
          w[1]
        );
      }
    }
    // The rooms in the order of the route.
    let mut seen: Vec<(PlanPart, u8)> = Vec::new();
    let mut last = None;
    for p in &path {
      if let Some(idx) = room_index(&plan, *p) {
        if Some(idx) != last {
          let b = plan.boxes()[idx];
          seen.push((b.part, b.level));
        }
        last = Some(idx);
      }
    }
    let mut expected: Vec<(PlanPart, u8)> = Vec::new();
    for n in numbers(&plan) {
      expected.extend([
        (PlanPart::Staging, n),
        (PlanPart::CornerStair, n),
        (PlanPart::FirstRank, n),
        (PlanPart::CornerStair, n),
        (PlanPart::SecondRank, n),
        (PlanPart::CornerStair, n),
        (PlanPart::Champion, n),
        (PlanPart::Reward, n),
      ]);
    }
    expected.push((PlanPart::Tunnel, 0));
    expected.push((PlanPart::DeepHall, 0));
    assert_eq!(seen, expected);
  }
}

#[test]
fn r529_t4_open_wards_give_the_well_stair_as_a_second_way_down() {
  for plan in plans() {
    let all = Open {
      gates: true,
      wards: true,
    };
    let from = reach(&plan, plaza_start(&plan), all, false, &|_| true);
    let camp = camp_cell(&plan);
    let path = path_to(&from, camp);
    // It never enters a room on the way: only the stair and the hall.
    let rooms = path
      .iter()
      .filter_map(|p| room_index(&plan, *p))
      .map(|i| plan.boxes()[i].part)
      .filter(|&part| part != PlanPart::DeepHall)
      .count();
    assert_eq!(rooms, 0, "the Well stair passes no room");
    for w in path.windows(2) {
      assert!(w[1].y <= w[0].y);
    }
    // And it is much shorter than the route.
    let closed = Open {
      gates: true,
      wards: false,
    };
    let route =
      reach(&plan, plaza_start(&plan), closed, false, &|_| true);
    assert!(path.len() < path_to(&route, camp).len());
  }
}

#[test]
fn r529_t4_with_wards_closed_the_well_stair_reaches_only_landing_1() {
  for plan in plans() {
    let closed = Open {
      gates: true,
      wards: false,
    };
    let (g, d) = (plan.site().g, plan.site().deep_floor());
    let in_shaft = |p: BlockPos| {
      let (ax, az) = plan.site().axis;
      (p.x - ax).abs() <= 10 && (p.z - az).abs() <= 10 && p.y >= d + 3
    };
    let from = reach(&plan, plan.door(), closed, true, &in_shaft);
    let nums = numbers(&plan);
    for (i, &n) in nums.iter().enumerate() {
      let f = floor_of(&plan, n);
      let landing = at(&plan, 3, f, 9);
      assert_eq!(
        from.contains_key(&landing),
        i == 0,
        "landing of level {n} reached: {}",
        from.contains_key(&landing)
      );
    }
    let camp_side = at(&plan, -8, d + 3, 8);
    assert!(!from.contains_key(&camp_side), "the camp is not reached");
    assert!(from.contains_key(&at(&plan, 0, g, 9)));
    // With the wards open the same walk reaches every landing and the
    // camp end of the last flight.
    let open = Open {
      gates: true,
      wards: true,
    };
    let all = reach(&plan, plan.door(), open, true, &in_shaft);
    for &n in &nums {
      assert!(all.contains_key(&at(&plan, 3, floor_of(&plan, n), 9)));
    }
    assert!(all.contains_key(&at(&plan, -8, d + 3, 8)));
  }
}

/// Every cell a player who can place blocks anywhere, and so stand in
/// any open cell next to one he stands in, reaches from `start`, staying
/// where `keep` says. Wards and gates are passable as `open` says.
fn flood(
  plan: &StrongholdPlan,
  start: BlockPos,
  open: Open,
  keep: &dyn Fn(BlockPos) -> bool,
) -> HashSet<BlockPos> {
  assert!(passable(plan, start, open), "start {start:?} is not open");
  let mut seen = HashSet::from([start]);
  let mut queue = VecDeque::from([start]);
  while let Some(p) = queue.pop_front() {
    for dir in Direction::ALL {
      let q = p.offset(dir);
      if keep(q) && passable(plan, q, open) && seen.insert(q) {
        queue.push_back(q);
      }
    }
  }
  seen
}

#[test]
fn r529_t12_a_closed_ward_cannot_be_climbed_over_with_blocks() {
  for plan in plans() {
    // Every ward is a whole plane of its channel: the cell over its top
    // and the cell under its bottom are solid, so it cannot be passed on
    // a stack of blocks or under a pit.
    for w in plan.boxes_of(PlanPart::Ward) {
      for x in w.area.lo[0]..=w.area.hi[0] {
        for z in w.area.lo[2]..=w.area.hi[2] {
          let over = BlockPos::new(x, w.area.hi[1] + 1, z);
          let under = BlockPos::new(x, w.area.lo[1] - 1, z);
          assert!(role(&plan, over).is_solid(), "open over {over:?}");
          assert!(role(&plan, under).is_solid(), "open under a ward");
        }
      }
    }
    // A level ward is 11 high: up to the floor of the turn above.
    let tall = plan
      .boxes_of(PlanPart::Ward)
      .filter(|w| w.area.size()[1] == 11)
      .count();
    assert_eq!(tall, numbers(&plan).len() - 1);
    // The flood: a player with blocks, wards closed, in the shaft only,
    // reaches the first landing and nothing below it.
    let closed = Open {
      gates: true,
      wards: false,
    };
    let (g, d) = (plan.site().g, plan.site().deep_floor());
    let (ax, az) = plan.site().axis;
    let keep = |p: BlockPos| {
      (p.x - ax).abs() <= 10
        && (p.z - az).abs() <= 10
        && p.y >= d + 3
        && p.y <= g + 30
    };
    let seen = flood(&plan, plan.door(), closed, &keep);
    let lowest = seen.iter().map(|p| p.y).min().expect("a cell");
    let first = floor_of(&plan, numbers(&plan)[0]);
    assert!(seen.contains(&at(&plan, 3, first, 9)), "landing 1");
    // The ring's first full turn is open, down to the corner before the
    // ward of level 2, and the flood goes no lower.
    assert_eq!(lowest, first - 12, "the flood reached {lowest}");
    for &n in numbers(&plan).iter().skip(1) {
      let landing = at(&plan, 3, floor_of(&plan, n), 9);
      assert!(!seen.contains(&landing), "landing {n} was reached");
    }
    let hall = plan.boxes_of(PlanPart::DeepHall).next().expect("hall");
    assert!(seen.iter().all(|p| !hall.area.contains(*p)));
    // With the wards open the same flood reaches the camp end.
    let open = Open {
      gates: true,
      wards: true,
    };
    let all = flood(&plan, plan.door(), open, &keep);
    assert!(all.iter().any(|p| hall.area.contains(*p)));
  }
}

#[test]
fn r529_t4_with_the_gates_closed_no_arena_can_be_left() {
  let closed = Open {
    gates: false,
    wards: false,
  };
  let plan = &plans()[0];
  for part in [PlanPart::FirstRank, PlanPart::SecondRank, PlanPart::Champion]
  {
    for b in plan.boxes_of(part) {
      assert_eq!(confined(plan, b, closed), 0, "{part:?} {}", b.level);
    }
  }
  // With the gates open the first rank arena leads on.
  let open = Open {
    gates: true,
    wards: false,
  };
  let b = plan.boxes_of(PlanPart::FirstRank).next().expect("arena");
  assert!(confined(plan, b, open) > 0);
}

#[test]
fn r529_t4_every_room_has_one_way_in_and_one_way_on() {
  for plan in plans() {
    let first = plan.site().first_number();
    for b in plan.boxes() {
      let room = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
      );
      if !room {
        continue;
      }
      let mut doors = doors_of(&plan, b);
      // The door to the Well stair is not counted (T4).
      doors.retain(|d| !(d.part == PlanPart::Door && d.slot == 0));
      let expect = if b.part == PlanPart::Staging && b.level == first {
        1
      } else {
        2
      };
      assert_eq!(
        doors.len(),
        expect,
        "{:?} of level {} has {} doors",
        b.part,
        b.level,
        doors.len()
      );
    }
  }
}

// ---- T11: sealed ---------------------------------------------------------

#[test]
fn r529_t11_rooms_connect_only_through_doors_gates_and_wards() {
  for plan in plans() {
    let label = components(&plan);
    let count = label.values().copied().max().map_or(0, |m| m + 1);
    let levels = u32::from(plan.site().levels);
    // 8 rooms a level, the Well between its gratings (one part for each
    // level), the channel of the Well stair, which the wards cut into one
    // part for each level (the first with the outside), the tunnel, the
    // deep hall and the inside of the shrine.
    assert_eq!(count, 10 * levels + 3, "parts of open space");
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (i, b) in plan.boxes().iter().enumerate() {
      let room = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
          | PlanPart::Tunnel
          | PlanPart::DeepHall
      );
      if !room {
        continue;
      }
      // The closed shrine stands in the deep hall and is its own space.
      let shrine = plan.boxes_of(PlanPart::Shrine).next().expect("shrine");
      let ids: HashSet<u32> = b
        .area
        .cells()
        .filter(|&p| {
          b.part != PlanPart::DeepHall || !shrine.area.contains(p)
        })
        .filter_map(|p| label.get(&p).copied())
        .collect();
      assert_eq!(ids.len(), 1, "{:?} of level {} is split", b.part, b.level);
      let id = *ids.iter().next().expect("one id");
      assert!(
        owner.insert(id, i).is_none(),
        "two rooms share one open space"
      );
    }
    // A door joins two different spaces, a gate too; a ward at least one.
    for b in plan.boxes() {
      let kind = b.part;
      if !matches!(kind, PlanPart::Door | PlanPart::Gate | PlanPart::Ward) {
        continue;
      }
      if kind == PlanPart::Door && b.level == 0 && b.slot == 0 {
        continue;
      }
      let mut ids = HashSet::new();
      for c in b.area.cells() {
        for dir in Direction::ALL {
          if let Some(id) = label.get(&c.offset(dir)) {
            ids.insert(*id);
          }
        }
      }
      if kind == PlanPart::Ward {
        assert!(!ids.is_empty());
      } else {
        assert_eq!(
          ids.len(),
          2,
          "{kind:?} of level {} joins {ids:?}",
          b.level
        );
      }
    }
  }
}

#[test]
fn r529_t11_nothing_open_touches_the_outside_but_the_well_mouth() {
  for plan in plans() {
    let site = *plan.site();
    let mass = site.underground_box();
    let (ax, az) = site.axis;
    for p in mass.cells() {
      let r = role(&plan, p);
      if r.is_solid() {
        continue;
      }
      for dir in Direction::ALL {
        let n = p.offset(dir);
        if mass.contains(n) {
          continue;
        }
        let (u, v) = (p.x - ax, p.z - az);
        assert!(
          u.abs() <= 9 && v.abs() <= 9 && n.y == mass.hi[1] + 1,
          "open cell {p:?} ({r:?}) touches the outside at {n:?}"
        );
      }
    }
    // Every open cell inside is in a named box, safe or an arena.
    let named: Vec<&PlanBox> = plan.boxes().iter().collect();
    for p in mass.cells() {
      let r = role(&plan, p);
      if r.is_solid() {
        continue;
      }
      // Safe and arena boxes tile the open cells: every open cell lies in
      // at least one of them, and never in one of each class (a doorway
      // is safe, a gate is part of its arena).
      let (mut safe, mut arena) = (false, false);
      for b in named.iter().filter(|b| b.area.contains(p)) {
        safe |= b.part.is_safe();
        arena |= b.part.is_arena();
      }
      assert!(safe || arena, "open cell {p:?} ({r:?}) is in no named box");
      assert!(!(safe && arena), "open cell {p:?} ({r:?}) is both");
    }
  }
}

#[test]
fn r529_t11_the_masonry_is_unbreakable_and_darkens_with_depth() {
  for plan in plans() {
    let site = *plan.site();
    let mut darkest_at: HashMap<i32, u8> = HashMap::new();
    for p in site.underground_box().cells() {
      if let R::Warded { dark } = role(&plan, p) {
        let e = darkest_at.entry(p.y).or_insert(dark);
        assert_eq!(*e, dark, "one share per height, at {p:?}");
      }
    }
    // From the top down the share never falls, and the deep hall has all
    // of it.
    let mut ys: Vec<i32> = darkest_at.keys().copied().collect();
    ys.sort_unstable();
    for w in ys.windows(2) {
      assert!(darkest_at[&w[0]] >= darkest_at[&w[1]]);
    }
    assert_eq!(darkest_at[&site.deep_floor()], 100);
    assert_eq!(darkest_at[&(site.g - 4)], 0);
    let shares: HashSet<u8> = darkest_at.values().copied().collect();
    assert!(shares.len() >= usize::from(site.levels) + 2);
  }
}

// ---- T5: depth in sight --------------------------------------------------

/// T5 is a centre-line test: it casts one line from the eye cell of each
/// window (on the room side of the wall, in the middle of the 3 by 3
/// window) and from the parapet vantage to the fire cell of its side, and
/// needs every cell on the line to be see-through. It does not show that
/// the whole 3 by 3 window or the view of a standing player is clear (a
/// player's own floor in front of the window is solid; only the slit and
/// the grate floor cells that the plan opened give him the view).
#[test]
fn r529_t5_every_window_and_the_parapet_see_the_fire() {
  for plan in plans() {
    let fires: Vec<BlockPos> = {
      let mut f: Vec<_> = plan.points_of(PointKind::Fire).collect();
      f.sort_by_key(|p| p.slot);
      f.iter().map(|p| p.pos).collect()
    };
    assert_eq!(fires.len(), 4);
    for f in &fires {
      assert_eq!(role(&plan, *f), R::Fire);
    }
    let mut eyes: Vec<(BlockPos, BlockPos, String)> = Vec::new();
    let parapet = plan
      .points_of(PointKind::ParapetEye)
      .next()
      .expect("a parapet vantage")
      .pos;
    eyes.push((parapet, fires[0], "parapet".to_string()));
    for e in plan.points_of(PointKind::WindowEye) {
      eyes.push((
        e.pos,
        fires[usize::from(e.slot)],
        format!("window {} of level {}", e.slot, e.level),
      ));
    }
    assert_eq!(eyes.len(), 1 + 4 * usize::from(plan.site().levels));
    for (eye, fire, name) in eyes {
      for c in line(eye, fire) {
        let r = role(&plan, c);
        assert!(
          r.is_see_through(),
          "{name}: the line to the fire meets {r:?} at {c:?}"
        );
      }
    }
    assert!(!plan.sight_cells().is_empty());
    for c in plan.sight_cells() {
      assert_eq!(role(&plan, *c), R::Grate);
    }
  }
}

#[test]
fn r529_t5_a_window_is_a_grate_in_its_wall_and_the_fire_is_lower() {
  let plan = &plans()[0];
  for w in plan.boxes_of(PlanPart::Window) {
    for p in w.area.cells() {
      assert_eq!(role(plan, p), R::Grate);
    }
  }
  // The fire grows nearer with every level: the windows are lower.
  let fire = plan
    .points_of(PointKind::Fire)
    .find(|p| p.slot == 0)
    .expect("fire")
    .pos;
  let mut last = i32::MAX;
  for n in 1..=5_u8 {
    let eye = plan
      .points_of(PointKind::WindowEye)
      .find(|p| p.level == n && p.slot == 0)
      .expect("eye")
      .pos;
    let height = eye.y - fire.y;
    assert!(height > 0 && height < last);
    last = height;
  }
}

// ---- The levels rule (8.5) -----------------------------------------------

#[test]
fn r529_the_number_of_levels_is_the_largest_that_fits() {
  let cases = [(70, 5), (33, 5), (32, 4), (21, 4), (20, 3), (9, 3)];
  for (g, levels) in cases {
    let site = site_at(1, (0, 0), g);
    assert_eq!(site.levels, levels, "g {g}");
    let plan = StrongholdPlan::stronghold(&site);
    let built = plan.boxes_of(PlanPart::Staging).count();
    assert_eq!(built, usize::from(levels));
    // The levels left out are the upper ones: the last is always 5.
    let top: Vec<u8> =
      plan.boxes_of(PlanPart::Staging).map(|b| b.level).collect();
    assert_eq!(*top.last().expect("levels"), 5);
    assert_eq!(top[0], 6 - levels);
    // The lowest cell stays above the bottom of the world (-64).
    assert!(plan.bounds().lo[1] >= -64, "g {g}");
  }
}

#[test]
#[should_panic(expected = "no room for three levels")]
fn r529_a_site_too_low_for_three_levels_is_refused() {
  site_at(1, (0, 0), 8);
}

// ---- The sanctuary -------------------------------------------------------

#[test]
fn r529_the_sanctuary_stands_on_the_roof_at_the_axis_over_eight() {
  for axis in [(100, -200), (-37, 51), (0, 0), (-1, -1), (8, 7)] {
    let site = site_at(3, axis, 70);
    let plan = StrongholdPlan::sanctuary(&site);
    assert!(plan.is_sanctuary());
    let expect = (axis.0.div_euclid(8), axis.1.div_euclid(8));
    assert_eq!(site.sanctuary_axis(), expect);
    // Its End portal opening is centred on the sanctuary axis.
    let centre: Vec<BlockPos> =
      plan.points_of(PointKind::EndOpening).map(|p| p.pos).collect();
    assert_eq!(centre.len(), 9);
    let mid = |f: fn(&BlockPos) -> i32| {
      let v: Vec<i32> = centre.iter().map(f).collect();
      (v.iter().min().copied().unwrap() + v.iter().max().copied().unwrap())
        / 2
    };
    assert_eq!((mid(|p| p.x), mid(|p| p.z)), expect);
    // The lowest layer is 128, on the bedrock roof at 127.
    assert_eq!(plan.bounds().lo[1], 128);
    assert!(plan.bounds().hi[1] <= 255);
  }
}

#[test]
fn r529_the_sanctuary_has_a_raised_floor_of_33_by_33_on_columns() {
  for plan in sanctuaries() {
    let b = plan.boxes_of(PlanPart::Sanctuary).next().expect("inside");
    assert_eq!(b.area.size()[0], 33);
    assert_eq!(b.area.size()[2], 33);
    // Measured: the floor layer is solid on 33 by 33 cells (R544: the
    // upper stair of each side lies in this layer one ring out, at 17).
    let y = b.feet - 1;
    let (sx, sz) = plan.site().sanctuary_axis();
    let solid: Vec<BlockPos> = plan
      .bounds()
      .cells()
      .filter(|p| p.y == y)
      .filter(|p| (p.x - sx).abs() <= 16 && (p.z - sz).abs() <= 16)
      .filter(|p| role(&plan, *p) != R::Air)
      .collect();
    assert_eq!(solid.len(), 33 * 33);
    let lo_x = solid.iter().map(|p| p.x).min().expect("cells");
    let hi_x = solid.iter().map(|p| p.x).max().expect("cells");
    assert_eq!(hi_x - lo_x + 1, 33);
    // A roof on columns, open on all four sides: the sides of the inside
    // are free of walls.
    let roof = at_sanctuary(&plan, 0, b.feet + b.clear, 0);
    assert!(role(&plan, roof).is_solid(), "a roof over the middle");
    for k in -16..=16 {
      for (u, v) in [(k, 17), (k, -17), (17, k), (-17, k)] {
        for h in 0..b.clear {
          let r = role(&plan, at_sanctuary(&plan, u, b.feet + h, v));
          assert!(!r.is_solid() || h == 0 - 1, "a wall at {u},{v}");
        }
      }
      for (u, v) in [(k, 16), (k, -16), (16, k), (-16, k)] {
        let grid = [-16, -8, 8, 16];
        let column = grid.contains(&u) && grid.contains(&v);
        let mid = at_sanctuary(&plan, u, b.feet + 3, v);
        let free = !role(&plan, mid).is_solid();
        assert_eq!(free, !column, "edge cell {u},{v}");
      }
    }
    // Entered on foot from any side (R544, the rule of a flight): the
    // plinth's top blocks are at feet - 1, the roof's under feet - 2, so
    // two stairs stand at feet - 1 (ring 17) and feet - 2 (ring 18). At
    // the front they lie 3 cells further out, before the forecourt (R629).
    for (u, v, out) in [(0, 1, 3), (0, -1, 0), (1, 0, 0), (-1, 0, 0)] {
      for (ring, y) in [(17 + out, b.feet - 1), (18 + out, b.feet - 2)] {
        let r = role(&plan, at_sanctuary(&plan, u * ring, y, v * ring));
        assert!(matches!(r, R::Stair { .. }), "a step at {u},{v}");
      }
    }
  }
}

#[test]
fn r529_the_sanctuary_end_portal_has_twelve_empty_frames() {
  for plan in sanctuaries() {
    let frames: Vec<BlockPos> =
      plan.points_of(PointKind::EndFrame).map(|p| p.pos).collect();
    assert_eq!(frames.len(), 12);
    let (sx, sz) = plan.site().sanctuary_axis();
    let mut per_side = HashMap::new();
    for f in &frames {
      assert_eq!(role(&plan, *f), R::EndFrame, "no eye is set");
      let (u, v) = (f.x - sx, f.z - sz);
      assert_eq!(u.abs().max(v.abs()), 2);
      // The corners are empty.
      assert!(u.abs() != 2 || v.abs() != 2, "no frame in a corner");
      let side = if u.abs() == 2 {
        (u.signum(), 0)
      } else {
        (0, v.signum())
      };
      *per_side.entry(side).or_insert(0) += 1;
    }
    assert_eq!(per_side.len(), 4);
    assert!(per_side.values().all(|&n| n == 3), "three to a side");
    let y = frames[0].y;
    assert!(frames.iter().all(|f| f.y == y));
    // A 3 by 3 opening, and lava in a pit under it.
    for u in -1..=1 {
      for v in -1..=1 {
        let open = BlockPos::new(sx + u, y, sz + v);
        assert_eq!(role(&plan, open), R::EndOpening);
        assert_eq!(role(&plan, open.add(0, -1, 0)), R::Lava);
        assert_eq!(role(&plan, open.add(0, -2, 0)), R::Lava);
      }
    }
    // Behind a rim: the cells round the pit are solid.
    for k in -2..=2 {
      for (u, v) in [(k, 2), (k, -2), (2, k), (-2, k)] {
        let rim = BlockPos::new(sx + u, y - 1, sz + v);
        assert!(role(&plan, rim).is_solid(), "rim at {u},{v}");
      }
    }
  }
}

#[test]
fn r529_the_sanctuary_has_the_arrival_portal_the_anchors_and_chests() {
  for plan in sanctuaries() {
    let anchors: Vec<_> = plan.points_of(PointKind::Anchor).collect();
    assert_eq!(anchors.len(), 4);
    for a in &anchors {
      assert_eq!(role(&plan, a.pos), R::Anchor);
    }
    let chests: Vec<_> = plan.points_of(PointKind::ProvisionChest).collect();
    assert_eq!(chests.len(), 2);
    for c in &chests {
      assert_eq!(role(&plan, c.pos), R::ProvisionChest { place: 6 });
    }
    let frame = plan
      .points_of(PointKind::PortalFrame)
      .filter(|p| p.level == 1)
      .count();
    let cells: Vec<BlockPos> = plan
      .points_of(PointKind::PortalCell)
      .filter(|p| p.level == 1)
      .map(|p| p.pos)
      .collect();
    assert_eq!(frame, 12);
    assert_eq!(cells.len(), 9);
    let arrive = plan
      .points_of(PointKind::SanctuaryArrival)
      .next()
      .expect("an arrival")
      .pos;
    // At the front (south) with a straight aisle to the centre.
    let (sx, sz) = plan.site().sanctuary_axis();
    assert_eq!(arrive.x, sx);
    assert!(arrive.z > sz + 8);
    // It ends at the step of the apron round the dais, which lies 8 cells
    // from the axis (R629; before, the aisle was free from 6 on).
    for u in -1..=1 {
      let end = role(&plan, BlockPos::new(sx + u, arrive.y, sz + 8));
      assert!(matches!(end, R::Stair { .. }), "the aisle ends at {end:?}");
    }
    for v in 9..=(arrive.z - sz) {
      for u in -1..=1 {
        let floor = BlockPos::new(sx + u, arrive.y - 1, sz + v);
        assert!(role(&plan, floor).is_solid(), "aisle at {u},{v}");
        let head = BlockPos::new(sx + u, arrive.y, sz + v);
        assert_eq!(role(&plan, head), R::Air);
      }
    }
    // Beside the portal: the staging area is on the same row.
    for a in &anchors {
      assert_eq!(a.pos.z, cells[0].z);
    }
    // The staging area is safe, and so is the inside.
    assert!(plan.safe_boxes().len() >= 2);
  }
}

#[test]
fn r529_the_sanctuary_spawner_ring_is_eight_enclosed_spawners() {
  for plan in sanctuaries() {
    let (sx, sz) = plan.site().sanctuary_axis();
    let mut spawners: Vec<BlockPos> =
      plan.points_of(PointKind::Spawner).map(|p| p.pos).collect();
    assert_eq!(spawners.len(), 8);
    spawners.sort_by_key(|p| p.x * 1000 + p.z);
    let mut cardinal = 0;
    for s in &spawners {
      assert_eq!(role(&plan, *s), R::Spawner);
      let (u, v) = (s.x - sx, s.z - sz);
      let r = f64::from(u).hypot(f64::from(v));
      assert!((r - 40.0).abs() < 1.0, "spawner at {r} cells");
      if u == 0 || v == 0 {
        cardinal += 1;
        // 24 cells out from the building's edge, 16 from the axis.
        assert_eq!(u.abs().max(v.abs()) - 16, 24);
      }
      // Fully enclosed in unbreakable material, 3 by 3 by 3.
      for dx in -1..=1 {
        for dy in -1..=1 {
          for dz in -1..=1 {
            if (dx, dy, dz) != (0, 0, 0) {
              let r = role(&plan, s.add(dx, dy, dz));
              assert_eq!(r, R::Bedrock, "shell at {dx},{dy},{dz}");
            }
          }
        }
      }
      assert_eq!(s.y, 129, "on the roof");
    }
    assert_eq!(cardinal, 4);
    // A walker crossing the ring is within 16 cells of a spawner: every
    // gap between neighbours is at most 32 cells.
    let mut by_angle = spawners.clone();
    by_angle.sort_by(|a, b| {
      let ang = |p: &BlockPos| {
        f64::from(p.z - sz).atan2(f64::from(p.x - sx))
      };
      ang(a).partial_cmp(&ang(b)).expect("finite")
    });
    for i in 0..8 {
      let (a, b) = (by_angle[i], by_angle[(i + 1) % 8]);
      let d = f64::from(a.x - b.x).hypot(f64::from(a.z - b.z));
      assert!(d <= 32.0, "neighbours {d} apart");
    }
    // The sanctuary inside is safe.
    assert!(plan
      .safe_boxes()
      .iter()
      .any(|b| b.size()[0] == 33 && b.size()[2] == 33));
  }
}

// ---- Real sites from the generator ---------------------------------------

#[test]
fn r529_t13_the_same_seed_gives_the_same_sites_and_plans() {
  let content = Content::get();
  for seed in SEEDS {
    let a = Generator::new(seed, content);
    let b = Generator::new(seed, content);
    for (x, z) in [(0, 0), (3000, -2000)] {
      let sa = a.stronghold_site_nearest(x, z);
      let sb = b.stronghold_site_nearest(x, z);
      assert_eq!(sa, sb, "seed {seed}");
      assert_eq!(a.sanctuary_site_nearest(x / 8, z / 8).index, {
        b.sanctuary_site_nearest(x / 8, z / 8).index
      });
      let pa = a.stronghold_plan(&sa);
      let pb = b.stronghold_plan(&sb);
      assert_eq!(pa.fills(), pb.fills());
      assert_eq!(pa.points(), pb.points());
      let ka = a.sanctuary_plan(&sa);
      let kb = b.sanctuary_plan(&sb);
      assert_eq!(ka.fills(), kb.fills());
    }
  }
}

#[test]
fn r529_sites_stand_on_fit_ground_in_their_rings() {
  let content = Content::get();
  let mut seen = HashSet::new();
  for seed in SEEDS {
    let gen = Generator::new(seed, content);
    for (x, z) in [(0, 0), (2500, 2500), (-4000, 1000), (9000, -9000)] {
      let site = gen.stronghold_site_nearest(x, z);
      seen.insert((seed, site.index));
      let (rx, rz) = site.ring_point;
      let r = f64::from(rx).hypot(f64::from(rz));
      let inner = 1280.0 + 3072.0 * site.ring() as f64;
      assert!(
        (inner - 2.0..=inner + 1538.0).contains(&r),
        "seed {seed} site {}: radius {r}",
        site.index
      );
      let moved =
        f64::from(site.axis.0 - rx).hypot(f64::from(site.axis.1 - rz));
      assert!(moved <= 96.0, "moved {moved}");
      if site.on_piers {
        assert_eq!(site.axis, site.ring_point);
        assert_eq!(site.g, 66, "three above the sea surface");
        assert!(site.ground_low <= 63, "piers stand in water");
      } else {
        assert!(site.g > 64, "dry land: g {}", site.g);
        assert!(site.ground_low > 63, "every sample is dry");
      }
      assert_eq!(site.levels, 5);
      assert_eq!(site.seed, seed);
      assert!((0..128).contains(&site.index));
      // The plan stands on the site.
      let plan = gen.stronghold_plan(&site);
      assert_eq!(plan.site(), &site);
      assert_eq!(plan.door(), site.door());
      let (lo, hi) = (plan.bounds().lo, plan.bounds().hi);
      assert!(site.bounds().contains(BlockPos::new(hi[0], hi[1], hi[2])));
      assert!(site.bounds().contains(BlockPos::new(lo[0], lo[1], lo[2])));
    }
  }
  assert!(seen.len() >= 40, "many different sites, got {}", seen.len());
}

#[test]
fn r529_the_chunk_query_does_not_depend_on_which_chunk_asked() {
  let content = Content::get();
  for seed in SEEDS {
    let gen = Generator::new(seed, content);
    let site = gen.stronghold_site_nearest(1500, 0);
    let b = site.bounds();
    // Every chunk the plan's box meets lists the site; chunks beyond the
    // box do not.
    let chunks = [
      ChunkPos::new(b.lo[0].div_euclid(16), b.lo[2].div_euclid(16)),
      ChunkPos::new(b.hi[0].div_euclid(16), b.hi[2].div_euclid(16)),
      ChunkPos::new(site.axis.0.div_euclid(16), site.axis.1.div_euclid(16)),
    ];
    for c in chunks {
      let met = gen.stronghold_sites_meeting(c);
      assert!(met.contains(&site), "seed {seed} chunk {c:?}");
      // The same answer from a second generator, asked in another order.
      let other = Generator::new(seed, content);
      assert_eq!(other.stronghold_sites_meeting(c), met);
    }
    let beyond = ChunkPos::new(b.hi[0].div_euclid(16) + 1, site.axis.1 / 16);
    assert!(!gen.stronghold_sites_meeting(beyond).contains(&site));
    let near_ring = gen.stronghold_sites_meeting(ChunkPos::new(0, 0));
    assert!(near_ring.is_empty(), "no site at the origin");
  }
}

#[test]
fn r529_the_compass_finds_the_nearest_door() {
  let content = Content::get();
  for seed in SEEDS {
    let gen = Generator::new(seed, content);
    let site = gen.stronghold_site_nearest(-1800, 900);
    let door = site.door();
    // From 1,000 cells away the nearest is still this one, and from its
    // own door it is this one.
    assert_eq!(gen.stronghold_site_nearest(door.x, door.z), site);
    assert_eq!(
      gen.stronghold_site_nearest(door.x + 300, door.z - 300),
      site
    );
  }
}

#[test]
fn r529_sanctuaries_stand_at_the_axis_over_eight() {
  let content = Content::get();
  for seed in SEEDS {
    let gen = Generator::new(seed, content);
    let site = gen.stronghold_site_nearest(2000, 2000);
    let (sx, sz) = site.sanctuary_axis();
    assert_eq!(sx, site.axis.0.div_euclid(8));
    assert_eq!(sz, site.axis.1.div_euclid(8));
    let found = gen.sanctuary_site_nearest(sx, sz);
    assert_eq!(found, site);
    let chunk = ChunkPos::new(sx.div_euclid(16), sz.div_euclid(16));
    assert!(gen.sanctuaries_meeting(chunk).contains(&site));
    let plan = gen.sanctuary_plan(&site);
    assert!(plan.is_sanctuary());
    assert!(plan.bounds().contains(BlockPos::new(sx, 130, sz)));
  }
}

// ---- Piers, levelling and the variants -----------------------------------

#[test]
fn r529_a_plaza_over_water_has_a_boat_landing_on_piers() {
  let site = StrongholdSite {
    seed: 1,
    index: 5,
    ring_point: (300, -300),
    axis: (300, -300),
    g: 66,
    on_piers: true,
    levels: 5,
    ground_low: 30,
    ground_high: 40,
  };
  let plan = StrongholdPlan::stronghold(&site);
  let jetty = at(&plan, 0, 65, 30);
  assert_eq!(role(&plan, jetty), R::Paving);
  assert_eq!(plan.bounds(), site.bounds(), "the table holds the landing");
  assert!(plan.bounds().contains(jetty));
  assert!(jetty.z > site.axis.1 + 29, "south of the mass");
  // Posts stand on the sea floor and carry the landing.
  for v in [30, 33, 36] {
    for u in [-2, 2] {
      for y in 30..=64 {
        assert_eq!(role(&plan, at(&plan, u, y, v)), R::Pier);
      }
    }
  }
  assert_eq!(plan.role_at(at(&plan, 0, 65, 60)), None);
  assert_eq!(plan.role_at(at(&plan, 0, 65, 38)), None);
  // The plaza itself is whole, G three above the sea surface (63).
  assert_eq!(role(&plan, at(&plan, 20, 65, -20)), R::Paving);
  assert_eq!(plan.door().y, 66);
  // The landing is at the front: south, beside the door's side.
  assert!(jetty.z > plan.door().z);
}

#[test]
fn r529_the_boxes_to_cut_and_fill_follow_the_ground() {
  let mut site = site_at(2, (0, 0), 70);
  site.ground_low = 64;
  site.ground_high = 72;
  let plan = StrongholdPlan::stronghold(&site);
  let clear = plan.boxes_of(PlanPart::PlazaClear).next().expect("clear");
  assert_eq!(clear.area.size()[0], 53);
  assert_eq!(clear.area.lo[1], 70);
  assert!(clear.area.hi[1] >= 72 + 24, "above the highest ground");
  // Nothing is left to fill: the paving lies on the top bedrock layer of
  // the mass, which is wider than the plaza on every side.
  for (u, v) in [(15, 0), (26, 26), (-26, 26), (26, -26), (-26, -26)] {
    assert_eq!(role(&plan, at(&plan, u, 68, v)), R::Bedrock);
    assert_eq!(role(&plan, at(&plan, u, 69, v)), R::Paving);
  }
  let plaza = plan.boxes_of(PlanPart::Plaza).next().expect("plaza");
  assert_eq!(plaza.area.size(), [53, 1, 53]);
}

#[test]
fn r529_arena_variants_come_from_the_seed_and_the_site() {
  let a = StrongholdPlan::stronghold(&site_at(5, (0, 0), 70));
  let b = StrongholdPlan::stronghold(&site_at(5, (900, 900), 90));
  let c = StrongholdPlan::stronghold(&site_at(6, (0, 0), 70));
  let mut differs = false;
  for level in 1..=5 {
    for arena in 0..3 {
      let v = a.arena_variant(level, arena);
      assert!(v < 3);
      assert_eq!(v, b.arena_variant(level, arena));
      differs |= v != c.arena_variant(level, arena);
    }
  }
  assert!(differs, "another world draws other variants");
}

#[test]
fn r529_the_last_grating_closes_the_deep_hall_under_the_well() {
  for plan in plans() {
    let d = plan.site().deep_floor();
    for u in -5..=5 {
      for v in -5..=5 {
        assert_eq!(role(&plan, at(&plan, u, d + 13, v)), R::Grate);
      }
    }
    // One grating across the Well at the floor of every level.
    for n in numbers(&plan) {
      let f = floor_of(&plan, n);
      for u in -4..=4 {
        for v in -4..=4 {
          assert_eq!(role(&plan, at(&plan, u, f, v)), R::Grate);
        }
      }
    }
  }
}

// ---- The Well stair ------------------------------------------------------

#[test]
fn r529_the_well_stair_is_4_wide_in_straight_flights_with_landings() {
  for plan in plans() {
    let site = *plan.site();
    let levels = i32::from(site.levels);
    let (ax, az) = site.axis;
    let in_ring = |p: &BlockPos| {
      let m = (p.x - ax).abs().max((p.z - az).abs());
      (6..=9).contains(&m)
    };
    // 64 steps in the first turn of 4 a side, 48 in each later turn of
    // 3 a side, 44 in the last flight: 4 wide throughout. The apron of the
    // dais has 24 steps of its own in the ring's footprint (R629: one of
    // its three rings of steps, the 9th, lies in it, 8 wide on each of 3
    // sides). The last step of the last flight stands on the camp
    // terrace, over its blocks (R544: it no longer lies in the terrace's
    // layer, so no cell of it is taken). The stair of the tower goes up
    // from the plaza in the same ring and is not counted here (R627).
    let stairs: Vec<BlockPos> = plan
      .bounds()
      .cells()
      .filter(|p| p.y < site.g && in_ring(p) && is_stair(&plan, *p))
      .collect();
    let expected = 64 + 48 * levels + 44 + 24;
    assert_eq!(stairs.len() as i32, expected);
    // Every flight is straight: ahead of a step lies the next step one
    // lower in the same direction, or the floor it comes down to.
    for p in &stairs {
      let Some(R::Stair { facing }) = plan.role_at(*p) else {
        panic!("a step");
      };
      let ahead = p.offset(facing);
      let level = role(&plan, ahead);
      let lower = role(&plan, ahead.add(0, -1, 0));
      let straight = matches!(lower, R::Stair { facing: f } if f == facing)
        || lower.is_floor()
        || (level.is_floor() && !matches!(level, R::Stair { .. }));
      assert!(straight, "the flight at {p:?} turns: {level:?} {lower:?}");
    }
    // The landing of every level is flat for 8 cells of its south side.
    for n in numbers(&plan) {
      let f = floor_of(&plan, n);
      for u in -2..=5 {
        for v in 6..=9 {
          let floor = role(&plan, at(&plan, u, f - 1, v));
          assert!(floor.is_floor() && !matches!(floor, R::Stair { .. }));
        }
      }
    }
    // The Well stair descends 16 from the plaza to the first landing.
    let first = site.first_floor();
    assert_eq!(site.g - first, 16);
    // R544: its top stair lies in the plaza's layer (g - 1) and the
    // k-th one at g - k; the 4th stands on the landing's floor.
    assert!(is_stair(&plan, at(&plan, -3, site.g - 2, 7)));
    assert!(is_stair(&plan, at(&plan, -2, site.g - 1, 7)));
    assert!(is_stair(&plan, at(&plan, -5, site.g - 4, 7)));
  }
}
