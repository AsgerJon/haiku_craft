//! The look of the stronghold, checked by program (R541, design 9.2,
//! 9.3, 14.1, 14.2 and tests T5, T6, T10 of section 15).
//!
//! How T6's sizes and these additions agree: table 8.2 gives the walkable
//! inside of each room, and the plan names it as the room's box. The
//! cover of an arena, the pilasters of a wall and the steps of a ceiling
//! stand inside that box, as a bed does, and they are `Dress` and
//! `Relief` cells that the size test counts as furniture (see the helper
//! `furniture` of `r529_stronghold.rs`). The box, its floor and its free
//! height are those of the table; what stands in them is the interior.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet, VecDeque};

use haiku_content::Content;
use haiku_core::{BlockPos, Direction};
use haiku_gen::{
  crown_cells, CellBox, Generator, PlanBox, PlanPart, PointKind,
  StrongholdPlan, StrongholdRole, StrongholdSite, ARENA_PLACE_SLOTS,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Plaza levels that give five, four and three levels (design 8.5).
const HEIGHTS: [i32; 3] = [70, 32, 20];

/// The most cells a wall may stay flat (design 14.2, T10).
const FLAT_MAX: i32 = 8;

/// The height of a standing player's eye over his feet.
const EYE: f64 = 1.62;

/// The seeds of the variant draws.
const DRAWS: i64 = 40;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The role type, shortened.
type R = StrongholdRole;

/// A walker: whether it hops one cell up, or only climbs ramps.
#[derive(Clone, Copy)]
struct Walker {
  /// Whether the walker jumps (the player) or not (a creature).
  jump: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The plans the checks run on: five, four and three levels, then the
/// plans of real sites.
fn plans() -> Vec<StrongholdPlan> {
  let spots = [(100, -200), (-37, 51), (0, 0)];
  let mut out: Vec<StrongholdPlan> = HEIGHTS
    .iter()
    .zip(spots)
    .map(|(&g, axis)| {
      let site = StrongholdSite::new(7 + i64::from(g), 3, axis, g);
      StrongholdPlan::stronghold(&site)
    })
    .collect();
  let content = Content::get();
  for (seed, x, z) in [(11, 2500, 2500), (12, -4000, 1000)] {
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

/// The cell at local `(u, y, v)`.
fn at(plan: &StrongholdPlan, u: i32, y: i32, v: i32) -> BlockPos {
  let (ax, az) = plan.site().axis;
  BlockPos::new(ax + u, y, az + v)
}

/// The cell on a wall's line: `n` along `axis`, `t` along the wall.
fn wall_cell(axis: usize, n: i32, t: i32, y: i32) -> BlockPos {
  let mut c = [0; 3];
  c[axis] = n;
  c[2 - axis] = t;
  c[1] = y;
  BlockPos::new(c[0], c[1], c[2])
}

/// Whether `r` is a wall for the eye and the body: solid, not a grate.
fn is_wall(r: Option<R>) -> bool {
  r.is_some_and(|r| r.is_solid() && !r.is_see_through())
}

/// The longest flat run of the faces of the room `b`, with where it is.
fn longest_flat(plan: &StrongholdPlan, b: &PlanBox) -> (i32, String) {
  longest_flat_but(plan, b, &HashSet::new())
}

/// As `longest_flat`, where the cells `broken` before a wall break its face
/// too: something stands there that is no cell of the plan.
fn longest_flat_but(
  plan: &StrongholdPlan,
  b: &PlanBox,
  broken: &HashSet<BlockPos>,
) -> (i32, String) {
  let mut best = (0, String::new());
  for (axis, out) in [(0_usize, -1), (0, 1), (2, -1), (2, 1)] {
    let edge = if out < 0 { b.area.lo[axis] } else { b.area.hi[axis] };
    for y in b.area.lo[1]..=b.area.hi[1] {
      let mut run = 0;
      for t in b.area.lo[2 - axis]..=b.area.hi[2 - axis] {
        let inside = wall_cell(axis, edge, t, y);
        let behind = wall_cell(axis, edge + out, t, y);
        // A ward is a gate across the stair: it breaks a face as a door.
        let open = !role(plan, inside).is_solid()
          && !role(plan, inside).is_closeable()
          && !broken.contains(&inside);
        let face = open && is_wall(plan.role_at(behind));
        run = if face { run + 1 } else { 0 };
        if run > best.0 {
          best = (
            run,
            format!(
              "{:?} L{} side {axis},{out} y {y} t {t}",
              b.part, b.level
            ),
          );
        }
      }
    }
  }
  best
}

/// The longest flat run on the outside of the tower of the Gatehouse, in
/// the rows of the plan's table. R627: the wall has a foot, arms, strips and
/// recesses, so each column counts by the first cell that one meets from
/// afar, by its distance from the axis and by whether it is a window.
fn longest_flat_outside(plan: &StrongholdPlan) -> (i32, String) {
  let g = plan.site().g;
  let (ax, az) = plan.site().axis;
  let mut best = (0, String::new());
  for (axis, out) in [(0_usize, -1), (0, 1), (2, -1), (2, 1)] {
    let c = if axis == 0 { ax } else { az };
    let along = if axis == 0 { az } else { ax };
    for y in g..g + 24 {
      let mut run = 0;
      let mut last = None;
      for t in -18..=18 {
        let met = (10..=18).rev().find_map(|n| {
          let r = role(plan, wall_cell(axis, c + n * out, along + t, y));
          let window = matches!(r, R::Lamp | R::Grate);
          (r != R::Air).then_some((n, window))
        });
        run = match met {
          None => 0,
          Some(_) if met == last => run + 1,
          Some(_) => 1,
        };
        last = met;
        if run > best.0 {
          best = (run, format!("tower side {axis},{out} y {y} t {t}"));
        }
      }
    }
  }
  best
}

/// Whether a body can be in the cell `p`: air, gate (open) or water.
fn free(plan: &StrongholdPlan, p: BlockPos) -> bool {
  matches!(plan.role_at(p), Some(R::Air | R::Gate { .. } | R::Water))
}

/// Whether feet at `p` stand on a floor with room for a body.
fn standable(plan: &StrongholdPlan, p: BlockPos) -> bool {
  free(plan, p)
    && free(plan, p.add(0, 1, 0))
    && plan
      .role_at(p.add(0, -1, 0))
      .is_some_and(|r| r.is_floor())
}

/// The cells a walker with feet at `p` steps to: level, one down, or one
/// up (a creature only onto a ramp it meets from its low side).
fn moves(plan: &StrongholdPlan, p: BlockPos, w: Walker) -> Vec<BlockPos> {
  let mut out = Vec::new();
  for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
    let q = p.add(dx, 0, dz);
    if standable(plan, q) {
      out.push(q);
    }
    let down = q.add(0, -1, 0);
    if free(plan, q) && free(plan, q.add(0, 1, 0)) && standable(plan, down)
    {
      out.push(down);
    }
    let above = q.add(0, 1, 0);
    if free(plan, p.add(0, 2, 0)) && standable(plan, above) {
      let ok = match role(plan, q) {
        R::Stair { facing } => w.jump || q.offset(facing) == p,
        _ => w.jump,
      };
      if ok {
        out.push(above);
      }
    }
  }
  out
}

/// Every cell reached from `start` inside `keep`.
fn reach(
  plan: &StrongholdPlan,
  start: BlockPos,
  w: Walker,
  keep: &dyn Fn(BlockPos) -> bool,
) -> HashSet<BlockPos> {
  assert!(standable(plan, start), "{start:?} is not standable");
  let mut seen = HashSet::from([start]);
  let mut queue = VecDeque::from([start]);
  while let Some(p) = queue.pop_front() {
    for q in moves(plan, p, w) {
      if keep(q) && seen.insert(q) {
        queue.push_back(q);
      }
    }
  }
  seen
}

/// The box of one arena room.
fn arena_box(plan: &StrongholdPlan, level: u8, arena: u8) -> PlanBox {
  let part = [PlanPart::FirstRank, PlanPart::SecondRank, PlanPart::Champion]
    [usize::from(arena)];
  *plan
    .boxes_of(part)
    .find(|b| b.level == level)
    .expect("every built level has its arenas")
}

/// The levels of a plan, top first.
fn levels(plan: &StrongholdPlan) -> Vec<u8> {
  let first = plan.site().first_number();
  (0..plan.site().levels).map(|i| first + i).collect()
}

/// The cell the eye of a player standing at `feet` is in, as a point.
fn eye_of(feet: BlockPos) -> [f64; 3] {
  [
    f64::from(feet.x) + 0.5,
    f64::from(feet.y) + EYE,
    f64::from(feet.z) + 0.5,
  ]
}

/// Every cell that the segment from `from` to the middle of `to` passes
/// through, with a stretch of its own length in it (an exact traversal of
/// the grid), the cell of the eye included and the target left out.
fn traverse(from: [f64; 3], to: BlockPos) -> Vec<BlockPos> {
  let end = [to.x, to.y, to.z].map(|c| f64::from(c) + 0.5);
  let d = [0, 1, 2].map(|i| end[i] - from[i]);
  let mut cell = from.map(|c| c.floor() as i32);
  let target = [to.x, to.y, to.z];
  let step = d.map(|c| if c > 0.0 { 1 } else { -1 });
  let mut t_max = [0.0_f64; 3];
  let mut t_delta = [f64::INFINITY; 3];
  for i in 0..3 {
    if d[i] != 0.0 {
      t_delta[i] = (1.0 / d[i]).abs();
      let edge = if step[i] > 0 {
        f64::from(cell[i]) + 1.0
      } else {
        f64::from(cell[i])
      };
      t_max[i] = ((edge - from[i]) / d[i]).abs();
    } else {
      t_max[i] = f64::INFINITY;
    }
  }
  let mut out = vec![BlockPos::new(cell[0], cell[1], cell[2])];
  let mut guard = 0;
  while cell != target {
    let i = (0..3)
      .min_by(|&a, &b| t_max[a].total_cmp(&t_max[b]))
      .expect("three axes");
    assert!(t_max[i] <= 1.0 + 1e-9, "the line passed its target");
    cell[i] += step[i];
    t_max[i] += t_delta[i];
    out.push(BlockPos::new(cell[0], cell[1], cell[2]));
    guard += 1;
    assert!(guard < 1000, "the traversal does not end");
  }
  out.pop();
  out
}

/// The cells of the line from `from` to the middle of `to`, found by
/// sampling `per_cell` points for each cell of its length.
fn sampled(from: [f64; 3], to: BlockPos, per_cell: i32) -> Vec<BlockPos> {
  let end = [to.x, to.y, to.z].map(|c| f64::from(c) + 0.5);
  let length = (0..3)
    .map(|i| (end[i] - from[i]).powi(2))
    .sum::<f64>()
    .sqrt();
  let steps = length.ceil() as i32 * per_cell;
  let mut out: Vec<BlockPos> = Vec::new();
  for k in 0..steps {
    let t = f64::from(k) / f64::from(steps);
    let p = [0, 1, 2].map(|i| from[i] + (end[i] - from[i]) * t);
    let c = BlockPos::new(
      p[0].floor() as i32,
      p[1].floor() as i32,
      p[2].floor() as i32,
    );
    if c != to && !out.contains(&c) {
      out.push(c);
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// ---- T10: relief ------------------------------------------------------

#[test]
fn r541_t10_no_wall_of_a_room_a_stair_or_the_tower_is_flat_for_9_cells() {
  let mut longest = 0;
  for plan in plans() {
    for b in plan.boxes() {
      let scope = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::CornerStair
          | PlanPart::Reward
          | PlanPart::DeepHall
          | PlanPart::Tunnel
          | PlanPart::FinalFlight
          | PlanPart::WellStair
          | PlanPart::Gatehouse
      );
      if !scope {
        continue;
      }
      let (run, whence) = longest_flat(&plan, b);
      assert!(run <= FLAT_MAX, "a flat wall of {run} cells: {whence}");
      longest = longest.max(run);
    }
    let (run, whence) = longest_flat_outside(&plan);
    assert!(run <= FLAT_MAX, "a flat tower of {run} cells: {whence}");
    longest = longest.max(run);
  }
  assert!(longest >= 3, "the measure sees no wall at all: {longest}");
}

#[test]
fn r541_t10_the_sanctuary_has_no_flat_wall_either() {
  for axis in [(100, -200), (-37, 51), (8, 7)] {
    let site = StrongholdSite::new(3, 1, axis, 70);
    let plan = StrongholdPlan::sanctuary(&site);
    let b = *plan.boxes_of(PlanPart::Sanctuary).next().expect("inside");
    let (run, whence) = longest_flat(&plan, &b);
    assert!(run <= FLAT_MAX, "a flat wall of {run} cells: {whence}");
  }
}

#[test]
fn r541_t10_every_wall_of_an_arena_or_a_hall_breaks_at_least_every_4() {
  // The walls of the rooms with the long faces (design 14.2: "at least
  // every 4 cells"): a break is a pilaster, a door or a window. R698: over
  // a gate of an arena the crown of its frame is the break, where a corbel
  // hung before. Without it 8 plain cells lie there between two pilasters.
  for plan in plans() {
    let crowns: HashSet<BlockPos> =
      crown_cells(&plan).into_iter().collect();
    for b in plan.boxes() {
      let scope = matches!(
        b.part,
        PlanPart::Staging
          | PlanPart::FirstRank
          | PlanPart::SecondRank
          | PlanPart::Champion
          | PlanPart::DeepHall
      );
      if scope {
        let (run, whence) = longest_flat_but(&plan, b, &crowns);
        assert!(run <= 6, "{run} flat cells in a main room: {whence}");
      }
    }
  }
}

#[test]
fn r541_t10_the_ceilings_of_arenas_and_the_deep_hall_step() {
  let depth = |plan: &StrongholdPlan, b: &PlanBox, x: i32, z: i32| {
    let mut d = 0;
    let mut y = b.area.hi[1];
    while y >= b.area.lo[1] && role(plan, BlockPos::new(x, y, z)).is_solid()
    {
      d += 1;
      y -= 1;
    }
    d
  };
  for plan in plans() {
    let mut rooms: Vec<PlanBox> = plan
      .boxes()
      .iter()
      .filter(|b| {
        matches!(
          b.part,
          PlanPart::FirstRank
            | PlanPart::SecondRank
            | PlanPart::Champion
            | PlanPart::DeepHall
        )
      })
      .copied()
      .collect();
    rooms.sort_by_key(|b| (b.level, b.feet));
    assert_eq!(rooms.len(), 3 * usize::from(plan.site().levels) + 1);
    for b in &rooms {
      let mut count = [0_usize; 3];
      for x in b.area.lo[0]..=b.area.hi[0] {
        for z in b.area.lo[2]..=b.area.hi[2] {
          let d = depth(&plan, b, x, z);
          if d < 3 {
            count[d] += 1;
          }
        }
      }
      let name = format!("{:?} of level {}", b.part, b.level);
      assert!(count[0] > 50, "{name}: no open middle, {count:?}");
      assert!(count[1] > 20, "{name}: no inner step, {count:?}");
      assert!(count[2] > 20, "{name}: no outer step, {count:?}");
    }
  }
}

#[test]
fn r541_t10_the_ceiling_of_the_sanctuary_steps() {
  for axis in [(100, -200), (-37, 51), (8, 7)] {
    let site = StrongholdSite::new(3, 1, axis, 70);
    let plan = StrongholdPlan::sanctuary(&site);
    let b = *plan.boxes_of(PlanPart::Sanctuary).next().expect("inside");
    let mut count = [0_usize; 3];
    for x in b.area.lo[0]..=b.area.hi[0] {
      for z in b.area.lo[2]..=b.area.hi[2] {
        let mut d = 0;
        let mut y = b.area.hi[1];
        while y >= b.area.lo[1]
          && role(&plan, BlockPos::new(x, y, z)).is_solid()
        {
          d += 1;
          y -= 1;
        }
        if d < 3 {
          count[d] += 1;
        }
      }
    }
    assert!(count[0] > 400 && count[1] > 50 && count[2] > 50, "{count:?}");
  }
}

#[test]
fn r541_t10_the_walls_of_the_well_stair_are_grooved_in_pieces() {
  for plan in plans() {
    let niches: Vec<PlanBox> = plan
      .boxes_of(PlanPart::Niche)
      .copied()
      .collect();
    assert!(niches.len() >= 8 * usize::from(plan.site().levels));
    for n in &niches {
      assert_eq!(n.area.size()[0].min(n.area.size()[2]), 1, "{n:?}");
      assert!(n.area.size()[1] >= 2);
      for p in n.area.cells() {
        assert_eq!(role(&plan, p), R::Air);
        // A piece has the channel at its side, and nothing else open.
        let open: Vec<Direction> = Direction::ALL
          .into_iter()
          .filter(|d| !role(&plan, p.offset(*d)).is_solid())
          .filter(|d| !n.area.contains(p.offset(*d)))
          .collect();
        assert_eq!(open.len(), 1, "a groove at {p:?} opens {open:?}");
      }
      // Below and above a piece stands masonry: no piece spans a floor.
      for dy in [-1, 1] {
        let (lo, hi) = (n.area.lo, n.area.hi);
        let end = if dy < 0 {
          BlockPos::new(lo[0], lo[1] - 1, lo[2])
        } else {
          BlockPos::new(hi[0], hi[1] + 1, hi[2])
        };
        assert!(role(&plan, end).is_unbreakable(), "{n:?} {dy}");
      }
    }
  }
}

// ---- T5: depth in sight -----------------------------------------------

#[test]
fn r541_t5_a_standing_player_at_each_window_and_the_parapet_sees_fire()
{
  for plan in plans() {
    let n = usize::from(plan.site().levels);
    let places: Vec<_> = plan.points_of(PointKind::ViewPlace).collect();
    assert_eq!(places.len(), 1 + 4 * n, "a place for each window");
    let fires: Vec<BlockPos> = {
      let mut f: Vec<_> = plan.points_of(PointKind::Fire).collect();
      f.sort_by_key(|p| p.slot);
      f.iter().map(|p| p.pos).collect()
    };
    let g = plan.site().g;
    let start = plan.door().add(0, 0, 2);
    let walks = [Walker { jump: false }, Walker { jump: true }];
    let reached: Vec<HashSet<BlockPos>> = walks
      .iter()
      .map(|&w| reach(&plan, start, w, &|p| plan.bounds().contains(p)))
      .collect();
    for p in places {
      let name = format!("level {} slot {}", p.level, p.slot);
      assert!(standable(&plan, p.pos), "{name}: nobody stands at {p:?}");
      // On the route, on foot, creature and player alike.
      for set in &reached {
        assert!(set.contains(&p.pos), "{name}: {:?} is not reached", p.pos);
      }
      let fire = fires[usize::from(p.slot)];
      let eye = eye_of(p.pos);
      for c in traverse(eye, fire) {
        let r = role(&plan, c);
        assert!(r.is_see_through(), "{name}: the line meets {r:?} at {c:?}");
      }
      for per_cell in [16, 32, 64] {
        for c in sampled(eye, fire, per_cell) {
          let r = role(&plan, c);
          assert!(r.is_see_through(), "{name}: ray {per_cell}: {r:?} {c:?}");
        }
      }
      if p.level == 0 {
        assert_eq!(p.pos, at(&plan, 0, g, 6), "the parapet");
      }
    }
  }
}

#[test]
fn r541_t5_each_room_has_its_one_place_to_stand_before_its_window()
{
  // Where the player must stand: the hall at the middle of its north
  // wall, on the side of the window; each arena at the middle of the
  // long wall that faces the Well. The line goes down from there, steeply,
  // through the floor and the wall under the window, which are grate.
  let plan = &plans()[0];
  for n in levels(plan) {
    let f = plan.site().first_floor() - 12 * i32::from(n - 1);
    let expect = [
      (0, at(plan, 0, f, 12)),
      (1, at(plan, -12, f - 3, 0)),
      (2, at(plan, 0, f - 6, -12)),
      (3, at(plan, 12, f - 9, 0)),
    ];
    for (slot, feet) in expect {
      let p = plan
        .points_of(PointKind::ViewPlace)
        .find(|p| p.level == n && p.slot == slot)
        .expect("a place for each window");
      assert_eq!(p.pos, feet, "level {n} slot {slot}");
      let floor = role(plan, feet.add(0, -1, 0));
      assert!(floor.is_floor(), "level {n} slot {slot}: {floor:?}");
    }
  }
}

// ---- Themes and interiors ---------------------------------------------

/// The cells of `b` that hold `want`.
fn count_in(
  plan: &StrongholdPlan,
  b: &PlanBox,
  want: &dyn Fn(R) -> bool,
) -> usize {
  b.area.cells().filter(|&p| want(role(plan, p))).count()
}

#[test]
fn r541_each_level_is_dressed_in_the_materials_of_its_theme() {
  for plan in plans() {
    for n in levels(&plan) {
      for arena in 0..3 {
        let b = arena_box(&plan, n, arena);
        let dress = |r: R| matches!(r, R::Dress { .. });
        let own = |r: R| matches!(r, R::Dress { theme, .. } if theme == n);
        assert!(count_in(&plan, &b, &dress) > 80, "level {n} arena {arena}");
        assert_eq!(
          count_in(&plan, &b, &dress),
          count_in(&plan, &b, &own),
          "level {n} arena {arena} holds the dress of another theme"
        );
        let water = count_in(&plan, &b, &|r| r == R::Water);
        let lava = count_in(&plan, &b, &|r| r == R::Lava);
        match n {
          4 => assert!(water > 20 && lava == 0, "level 4: {water} {lava}"),
          5 => assert!(lava > 6 && water == 0, "level 5: {water} {lava}"),
          _ => assert!(water + lava == 0, "level {n}: {water} {lava}"),
        }
        // The frame stays masonry: the walls and the floor are no dress.
        let (lo, hi) = (b.area.lo, b.area.hi);
        let below = BlockPos::new((lo[0] + hi[0]) / 2, lo[1] - 1, lo[2]);
        let floor = role(&plan, below);
        assert!(floor.is_unbreakable(), "the floor is no frame: {floor:?}");
      }
    }
  }
}

#[test]
fn r541_the_three_variants_of_every_arena_draw_three_interiors() {
  // Across the draws of 40 worlds, each arena of each level shows all
  // three variants, and one variant is one interior: the cells of the
  // arena are the same whenever the variant is the same.
  let mut seen: HashMap<(u8, u8, u8), Vec<R>> = HashMap::new();
  let mut variants: HashMap<(u8, u8), HashSet<u8>> = HashMap::new();
  for seed in 0..DRAWS {
    let site = StrongholdSite::new(seed * 7 + 1, 5, (0, 0), 70);
    let plan = StrongholdPlan::stronghold(&site);
    for n in 1..=5_u8 {
      for arena in 0..3_u8 {
        let v = plan.arena_variant(n, arena);
        variants.entry((n, arena)).or_default().insert(v);
        let b = arena_box(&plan, n, arena);
        let cells: Vec<R> = b
          .area
          .cells()
          .map(|p| role(&plan, p))
          .filter(|r| {
            matches!(
              r,
              R::Dress { .. } | R::Water | R::Lava | R::Stair { .. }
            )
          })
          .collect();
        let was = seen.entry((n, arena, v)).or_insert_with(|| cells.clone());
        assert_eq!(*was, cells, "level {n} arena {arena} variant {v}");
      }
    }
  }
  for n in 1..=5_u8 {
    for arena in 0..3_u8 {
      assert_eq!(variants[&(n, arena)].len(), 3, "level {n} arena {arena}");
      let a = &seen[&(n, arena, 0)];
      let b = &seen[&(n, arena, 1)];
      let c = &seen[&(n, arena, 2)];
      assert!(a != b && b != c && a != c, "level {n} arena {arena}");
    }
  }
}

/// The plans of `DRAWS` synthetic five-level sites, whose arena variants
/// are drawn from the seed, and the plans of `plans()`.
fn drawn_plans() -> Vec<StrongholdPlan> {
  let mut out = plans();
  for seed in 0..DRAWS {
    let site = StrongholdSite::new(seed * 7 + 1, 5, (0, 0), 70);
    out.push(StrongholdPlan::stronghold(&site));
  }
  out
}

#[test]
fn r541_the_places_of_defenders_are_reached_on_foot_from_every_gate() {
  // Every level, arena and variant: from each of the two gates, a player
  // (who hops one cell) and a creature (who climbs only ramps) reach every
  // place, and each place has room for the tallest defender over it.
  let mut covered: HashSet<(u8, u8, u8)> = HashSet::new();
  for plan in drawn_plans() {
    for n in levels(&plan) {
      for arena in 0..3_u8 {
        covered.insert((n, arena, plan.arena_variant(n, arena)));
        let b = arena_box(&plan, n, arena);
        let places = plan.defender_places(n, arena);
        assert!(places.len() >= 6, "L{n} arena {arena}: {}", places.len());
        assert!(places.len() <= usize::from(ARENA_PLACE_SLOTS));
        let gates: Vec<PlanBox> = plan
          .boxes_of(PlanPart::Gate)
          .filter(|g| g.level == n && g.slot == arena)
          .copied()
          .collect();
        assert_eq!(gates.len(), 2, "two gates to each arena");
        for gate in &gates {
          let c = gate.area.cells().next().expect("a gate cell");
          let entry = Direction::HORIZONTAL
            .iter()
            .map(|&d| c.offset(d))
            .find(|n| b.area.contains(*n))
            .expect("a gate opens into its arena");
          for jump in [false, true] {
            let seen = reach(
              &plan,
              BlockPos::new(entry.x, b.feet, entry.z),
              Walker { jump },
              &|p| b.area.contains(p),
            );
            for &p in &places {
              assert!(
                seen.contains(&p),
                "L{n} arena {arena}: {p:?} not reached, jump {jump}"
              );
              for k in 1..=3 {
                assert!(free(&plan, p.add(0, k, 0)), "a low place {p:?}");
              }
            }
          }
        }
      }
    }
  }
  assert_eq!(covered.len(), 45, "every level, arena and variant drawn");
}

#[test]
fn r541_every_gate_keeps_a_clear_zone_and_the_lane_stays_open() {
  for plan in plans() {
    for gate in plan.boxes_of(PlanPart::Gate) {
      let b = arena_box(&plan, gate.level, gate.slot);
      let c = gate.area.cells().next().expect("a gate cell");
      // Three cells deep into the arena and two cells to each side of
      // the gate's three, the clear zone of the sketch.
      let normal = if gate.area.size()[0] == 1 { 0 } else { 2 };
      let mut lo = gate.area.lo;
      let mut hi = gate.area.hi;
      lo[2 - normal] -= 2;
      hi[2 - normal] += 2;
      lo[normal] -= 3;
      hi[normal] += 3;
      let zone = CellBox::new(lo, hi);
      let zone = zone.clip(&b.area).expect("the zone is in the arena");
      for p in zone.cells() {
        if p.y < b.feet || p.y > b.feet + 3 {
          continue;
        }
        let r = role(&plan, p);
        // The pilasters stand where the wall's own face is, outside the
        // zone; the zone itself is open floor.
        assert!(
          r == R::Air || matches!(r, R::Gate { .. }),
          "L{} arena {}: {r:?} in the zone of a gate at {p:?} ({c:?})",
          gate.level,
          gate.slot
        );
      }
    }
  }
}

#[test]
fn r541_liquids_are_contained_by_their_shape() {
  for plan in plans() {
    let mut found = 0;
    for p in plan.bounds().cells() {
      let r = role(&plan, p);
      if !matches!(r, R::Water | R::Lava) {
        continue;
      }
      found += 1;
      let floor = role(&plan, p.add(0, -1, 0));
      assert!(floor.is_unbreakable(), "a liquid on {floor:?} at {p:?}");
      for d in Direction::HORIZONTAL {
        let n = role(&plan, p.offset(d));
        assert!(
          n == r || n.is_solid(),
          "{r:?} at {p:?} would flow into {n:?}"
        );
      }
      // No liquid touches a gate, a door, a window or a way out.
      let arena = plan.boxes().iter().any(|b| {
        b.area.contains(p)
          && matches!(
            b.part,
            PlanPart::FirstRank | PlanPart::SecondRank | PlanPart::Champion
          )
      });
      assert!(arena, "a liquid outside the arenas at {p:?}");
    }
    assert!(found > 0 || plan.site().first_number() > 4);
  }
}

// ---- Braziers and the accent ------------------------------------------

#[test]
fn r541_each_hall_shows_its_level_in_lit_braziers_out_of_five() {
  for plan in plans() {
    for n in levels(&plan) {
      let hall = plan
        .boxes_of(PlanPart::Staging)
        .find(|b| b.level == n)
        .expect("a hall");
      let mut lit = Vec::new();
      let mut out = Vec::new();
      for p in hall.area.cells() {
        match role(&plan, p) {
          R::Brazier { number } => lit.push((number, p)),
          R::BrazierUnlit { number } => out.push((number, p)),
          _ => {}
        }
      }
      assert_eq!(lit.len(), usize::from(n), "level {n}");
      assert_eq!(out.len(), usize::from(5 - n), "level {n}");
      // Side by side, beside the door, numbered 1 to 5 from the door.
      let mut all: Vec<(u8, BlockPos)> = [lit, out].concat();
      all.sort_by_key(|(number, _)| *number);
      let numbers: Vec<u8> = all.iter().map(|(k, _)| *k).collect();
      assert_eq!(numbers, vec![1, 2, 3, 4, 5]);
      for w in all.windows(2) {
        assert_eq!(w[1].1.x - w[0].1.x, 1, "in place, in a row");
        assert_eq!(w[1].1.z, w[0].1.z);
      }
      let points = plan
        .points_of(PointKind::BrazierUnlit)
        .filter(|p| p.level == n)
        .count();
      assert_eq!(points, usize::from(5 - n));
    }
  }
}

#[test]
fn r541_the_accent_rims_the_windows_the_dais_and_the_shrine() {
  for plan in plans() {
    let site = *plan.site();
    let d = site.deep_floor();
    // Every window: the ring of cells round its grate, on the room face,
    // is accent where it was plain wall; the face behind it is not.
    for w in plan.boxes_of(PlanPart::Window) {
      let axis = if w.area.size()[0] == 2 { 0 } else { 2 };
      let (ax, az) = site.axis;
      let mid = if axis == 0 { ax } else { az };
      let plane = if (w.area.lo[axis] - mid).abs()
        > (w.area.hi[axis] - mid).abs()
      {
        w.area.lo[axis]
      } else {
        w.area.hi[axis]
      };
      let other = w.area.lo[axis] + w.area.hi[axis] - plane;
      let side = 2 - axis;
      let mut rim = 0;
      for t in w.area.lo[side] - 1..=w.area.hi[side] + 1 {
        for y in w.area.lo[1] - 1..=w.area.hi[1] + 1 {
          let inner = (w.area.lo[side]..=w.area.hi[side]).contains(&t)
            && (w.area.lo[1]..=w.area.hi[1]).contains(&y);
          if inner {
            continue;
          }
          if role(&plan, wall_cell(axis, plane, t, y)) == R::Accent {
            rim += 1;
            let behind = role(&plan, wall_cell(axis, other, t, y));
            assert!(behind.is_unbreakable(), "a rim cell opens: {behind:?}");
          }
        }
      }
      assert!(rim >= 8, "window {w:?} has only {rim} rim cells");
    }
    // The dais of the deep hall: the ring of its top. The shrine: posts.
    for (u, v) in [(4, 0), (-4, 3), (0, 4), (-4, -4)] {
      assert_eq!(role(&plan, at(&plan, u, d + 2, v)), R::Accent);
    }
    assert!(!matches!(role(&plan, at(&plan, 0, d + 2, 0)), R::Accent));
    for (u, v) in [(3, 2), (-3, 2), (3, -2), (-3, -2)] {
      for y in d + 3..=d + 7 {
        assert_eq!(role(&plan, at(&plan, u, y, v)), R::Accent);
      }
    }
  }
}

#[test]
fn r541_breaking_every_breakable_cell_still_leaves_every_room_shut() {
  // The dress and the accent are ordinary blocks. A player who breaks all
  // of them in the underground must open no way from one room to another
  // or to the outside (T11): the parts of open space stay as they were.
  for plan in plans() {
    let site = *plan.site();
    let mass = site.underground_box();
    let parts = |breakable: bool| -> usize {
      let open = |p: BlockPos| {
        mass.contains(p)
          && plan.role_at(p).is_some_and(|r| {
            !r.is_solid()
              || (breakable && matches!(r, R::Dress { .. } | R::Accent))
          })
      };
      let doors: HashSet<BlockPos> = plan
        .boxes()
        .iter()
        .filter(|b| {
          matches!(b.part, PlanPart::Door | PlanPart::Gate | PlanPart::Ward)
        })
        .flat_map(|b| b.area.cells())
        .collect();
      let mut seen: HashSet<BlockPos> = HashSet::new();
      let mut count = 0;
      for s in mass.cells() {
        if !open(s) || doors.contains(&s) || seen.contains(&s) {
          continue;
        }
        count += 1;
        seen.insert(s);
        let mut queue = VecDeque::from([s]);
        while let Some(p) = queue.pop_front() {
          for d in Direction::ALL {
            let q = p.offset(d);
            if open(q) && !doors.contains(&q) && seen.insert(q) {
              queue.push_back(q);
            }
          }
        }
      }
      count
    };
    assert_eq!(parts(false), parts(true), "breaking opens a way");
    // And no breakable cell lies in the three layers of the perimeter.
    for p in mass.cells() {
      if matches!(role(&plan, p), R::Dress { .. } | R::Accent) {
        let layer = (p.x - mass.lo[0])
          .min(mass.hi[0] - p.x)
          .min(p.z - mass.lo[2])
          .min(mass.hi[2] - p.z)
          .min(p.y - mass.lo[1])
          .min(mass.hi[1] - p.y);
        assert!(layer >= 3, "a breakable cell in the perimeter at {p:?}");
      }
    }
  }
}

#[test]
fn r541_the_plan_is_the_same_for_the_same_site() {
  let site = StrongholdSite::new(5, 2, (64, -64), 70);
  let a = StrongholdPlan::stronghold(&site);
  let b = StrongholdPlan::stronghold(&site);
  let cells: HashMap<BlockPos, R> =
    a.bounds().cells().map(|p| (p, role(&a, p))).collect();
  for p in b.bounds().cells() {
    assert_eq!(cells[&p], role(&b, p), "{p:?}");
  }
  assert_eq!(a.points().len(), b.points().len());
}
