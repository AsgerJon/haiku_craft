//! The tall tower of the Gatehouse as a function of the cell (R627, design
//! 7.1, 14.2 and the tests T5 and T10): its top, its outline, its joints,
//! its stair, the open middle and the sight from the crown to the fire.
//!
//! The walk of a body, the light and the writer are proven on blocks in
//! `src/tower_proof.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashSet, VecDeque};

use haiku_core::{BlockPos, DimensionHeights, Direction};
use haiku_gen::{
  GatehouseTower, PlanPart, PointKind, StrongholdPlan, StrongholdRole,
  StrongholdSite,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The plaza levels of the checks: two common ones, a mountain, and the
/// highest one that the fit of a site allows, 24 under the top layer.
const HEIGHTS: [i32; 4] = [64, 100, 200, 295];

/// The most cells a wall may stay flat (design 14.2, T10).
const FLAT_MAX: i32 = 8;

/// The ring of the inner face of the wall.
const WALL: i32 = 10;

/// The cells of a side of the stair between its corners.
const SIDE: i32 = 11;

/// The height of a standing player's eye over his feet.
const EYE: f64 = 1.62;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The role type, shortened.
type R = StrongholdRole;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A site at `g` with its axis at the origin, so that world and local
/// coordinates are the same.
fn site(g: i32) -> StrongholdSite {
  StrongholdSite::new(3, 0, (0, 0), g)
}

/// The role of the cell `(u, y, v)`, air where the tower has no say.
fn role(t: &GatehouseTower, u: i32, y: i32, v: i32) -> R {
  t.role_at(BlockPos::new(u, y, v)).unwrap_or(R::Air)
}

/// The cell in ring `n` of the side `d`, `t` cells from its middle.
fn on_side(d: Direction, n: i32, t: i32) -> (i32, i32) {
  let (dx, _, dz) = d.offset();
  (dx * n + dz * t, dz * n + dx * t)
}

/// Whether light or the eye passes the cell or comes from it: a grate or a
/// lamp in a wall breaks its face as a window does.
fn is_window(r: R) -> bool {
  matches!(r, R::Grate | R::Lamp)
}

/// The place of a cell on the side of flight `i`: `p` cells along the climb
/// from the corner before it, in ring `lane`.
fn on_flight(i: i32, lane: i32, p: i32) -> (i32, i32) {
  let t = 5 - p;
  match i % 4 {
    0 => (lane, t),
    1 => (t, -lane),
    2 => (-lane, -t),
    _ => (-t, lane),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r627_the_highest_fire_burns_in_the_top_layer_at_every_height() {
  let top = DimensionHeights::OVERWORLD.max_y();
  for g in 9..=295 {
    let t = GatehouseTower::of(&site(g));
    let b = t.bounds();
    assert_eq!((b.lo[1], b.hi[1]), (g, top), "g {g}");
    assert_eq!(role(&t, 0, top, 0), R::Fire, "g {g}");
    // The body on the deck has at least 15 rows over its feet, and no site
    // gives it more than 21.
    let feet = t.deck() + 1;
    assert!((15..=21).contains(&(top - feet)), "g {g}: feet at {feet}");
  }
}

#[test]
fn r627_the_tower_stands_on_a_foot_steps_in_and_wears_a_wider_crown() {
  // How far the tower reaches from its axis in a layer: the outline that is
  // seen from afar.
  let reach = |t: &GatehouseTower, y: i32| {
    (0..=18)
      .rev()
      .find(|&n| (-n..=n).any(|k| role(t, n, y, k) != R::Air))
      .expect("no layer is empty")
  };
  for g in [64, 100, 200] {
    let t = GatehouseTower::of(&site(g));
    let deck = t.deck();
    let (foot, shaft) = (reach(&t, g), reach(&t, deck - 12));
    let crown = reach(&t, deck);
    assert_eq!((foot, shaft, crown), (17, 12, 17), "g {g}");
    // Going up, the tower never grows but for the string courses.
    let mut least = foot;
    for y in g..deck - 8 {
      let here = reach(&t, y);
      assert!(here <= least + 1, "g {g}: reach {here} at y {y}");
      least = least.min(here);
    }
    assert_eq!(least, 12);
  }
}

#[test]
fn r627_the_corners_of_the_foot_fall_back_in_three_steps() {
  // How far a corner reaches along its diagonal, and that it covers no mark
  // of the plaza: they lie 16 to 20 cells from the axis and up to 11 from
  // the middle of a side.
  for g in [64, 100, 200] {
    let t = GatehouseTower::of(&site(g));
    let corner = |y: i32| {
      let mut out = (0..=18).rev();
      out.find(|&n| role(&t, n, y, n) != R::Air).expect("a corner")
    };
    let steps = [0, 8, 32].map(|h| corner(g + h));
    assert_eq!((steps[0], steps[1]), (17, 16), "g {g}");
    assert!(steps[2] <= 15, "g {g}: {steps:?}");
    for d in Direction::HORIZONTAL {
      for (n, k) in (16..=18).flat_map(|n| (-11..=11).map(move |k| (n, k)))
      {
        let (u, v) = on_side(d, n, k);
        for y in g..g + 12 {
          assert_eq!(role(&t, u, y, v), R::Air, "g {g}: {u}, {y}, {v}");
        }
      }
    }
  }
}

#[test]
fn r627_the_corners_show_at_night() {
  // On the outer face of every arm a lamp is seen from outside in each bay,
  // and in the lowest, which takes up what is left of the rows: no more than
  // 24 rows from one to the next, up to the corbels.
  for g in [64, 100, 200] {
    let t = GatehouseTower::of(&site(g));
    for d in Direction::HORIZONTAL {
      for side in [-1, 1] {
        let lit = |y: &i32| {
          (9..=10).any(|k| {
            let met = (WALL..=18).rev().find_map(|n| {
              let (u, v) = on_side(d, n, side * k);
              let r = role(&t, u, *y, v);
              (r != R::Air).then_some(r)
            });
            met == Some(R::Lamp)
          })
        };
        let rows: Vec<i32> = (g..t.deck() - 8).filter(lit).collect();
        let (first, last) = (rows[0], rows[rows.len() - 1]);
        assert!(first < g + 8 && last > t.deck() - 24, "g {g}: {rows:?}");
        let near = rows.windows(2).all(|w| w[1] - w[0] <= 24);
        assert!(near, "g {g} {d:?}: {rows:?}");
      }
    }
  }
}

#[test]
fn r627_no_wall_is_flat_for_9_cells_from_the_plaza_to_the_top() {
  for g in HEIGHTS {
    let t = GatehouseTower::of(&site(g));
    let mut longest = 0;
    for y in g..=t.bounds().hi[1] {
      for d in Direction::HORIZONTAL {
        // Outside: the first cell met from afar, column by column.
        let mut last = None;
        let mut run = 0;
        for k in -18..=18 {
          let met = (WALL..=18).rev().find_map(|n| {
            let (u, v) = on_side(d, n, k);
            let r = role(&t, u, y, v);
            (r != R::Air).then_some((n, is_window(r)))
          });
          run = if met.is_none() {
            0
          } else if met == last {
            run + 1
          } else {
            1
          };
          last = met;
          longest = longest.max(run);
          assert!(run <= FLAT_MAX, "g {g}: {run} at y {y} {d:?} {k}");
        }
        // Inside, under the deck.
        let mut flat = 0;
        for k in -9..=9 {
          let (u, v) = on_side(d, WALL - 1, k);
          let (bu, bv) = on_side(d, WALL, k);
          let behind = role(&t, bu, y, bv);
          let face = y < t.deck()
            && role(&t, u, y, v) == R::Air
            && behind != R::Air
            && !is_window(behind);
          flat = if face { flat + 1 } else { 0 };
          assert!(flat <= FLAT_MAX, "g {g}: inside at y {y} {d:?} {k}");
        }
      }
    }
    assert!(longest >= 5, "the measure sees no wall at all: {longest}");
  }
}

#[test]
fn r627_every_cell_of_the_tower_is_joined_to_the_plaza() {
  for g in HEIGHTS {
    let t = GatehouseTower::of(&site(g));
    let solid: HashSet<BlockPos> = t
      .bounds()
      .cells()
      .filter(|&p| t.role_at(p) != Some(R::Air))
      .collect();
    let mut seen: HashSet<BlockPos> = HashSet::new();
    let mut queue: VecDeque<BlockPos> = VecDeque::new();
    for &p in &solid {
      if p.y == g {
        seen.insert(p);
        queue.push_back(p);
      }
    }
    while let Some(p) = queue.pop_front() {
      for d in Direction::ALL {
        let q = p.offset(d);
        if solid.contains(&q) && seen.insert(q) {
          queue.push_back(q);
        }
      }
    }
    let loose = solid.iter().find(|p| !seen.contains(p));
    assert_eq!(loose, None, "g {g}: a cell floats");
    // And no fire hangs in the air: each stands on a block.
    for p in solid.iter().filter(|&&p| t.role_at(p) == Some(R::Fire)) {
      let under = t.role_at(p.add(0, -1, 0));
      assert!(under.is_some_and(R::is_floor), "g {g}: {under:?} at {p:?}");
    }
  }
}

#[test]
fn r627_every_flight_has_free_cells_at_both_ends_and_over_every_stair() {
  // The rule of a flight (R544): a - b stairs, the bottom one on the lower
  // floor and the top one in the layer of the upper floor, three free cells
  // before the first and behind the last, four free cells over each. And the
  // parapet is two blocks over each stair: who comes down stands half a
  // block over it, and would step up on one of one block.
  for g in HEIGHTS {
    let t = GatehouseTower::of(&site(g));
    let plan = StrongholdPlan::stronghold(&site(g));
    let at = |i: i32, lane: i32, p: i32, y: i32| {
      let (u, v) = on_flight(i, lane, p);
      plan.role_at(BlockPos::new(u, y, v)).unwrap_or(R::Air)
    };
    for i in 0..t.flights() {
      let (low, high) = (t.feet_of(i), t.feet_of(i + 1));
      let flat = SIDE - (high - low);
      for lane in 6..=9 {
        let name = format!("g {g} flight {i} lane {lane}");
        for p in flat..SIDE {
          let y = low + p - flat;
          let stair = matches!(at(i, lane, p, y), R::Stair { .. });
          assert!(stair, "{name}: no stair at {p}");
          for up in 1..=4 {
            let over = at(i, lane, p, y + up);
            assert_eq!(over, R::Air, "{name}: {up} over stair {p}");
          }
          // The top stair of the last flight lies in the open deck, and no
          // stair is over it.
          let rail = at(i, 5, p, y + 2);
          let last = y == t.deck();
          assert!(last || rail != R::Air, "{name}: a low rail at {p}");
        }
        if flat > 0 {
          let rail = at(i, 5, flat - 1, low + 1);
          assert_ne!(rail, R::Air, "{name}: a low rail before the stairs");
        }
        let ends = [(flat - 3, flat, low), (SIDE, SIDE + 3, high)];
        for (from, to, feet) in ends {
          for p in from..to {
            let floor = at(i, lane, p, feet - 1);
            let even = floor.is_floor()
              && !matches!(floor, R::Stair { .. } | R::Trim { .. });
            assert!(even, "{name}: {floor:?} under {p}");
            for up in 0..3 {
              let here = at(i, lane, p, feet + up);
              assert_eq!(here, R::Air, "{name}: at {p}, {up} up");
            }
          }
        }
      }
    }
  }
}

#[test]
fn r627_the_climb_takes_about_a_minute() {
  // The way in the middle of the stair, at the pace of a walk (4.317 cells
  // a second) and of a run (5.612).
  let t = GatehouseTower::of(&site(64));
  let way = f64::from(t.flights() * 15);
  let (walk, run) = (way / 4.317, way / 5.612);
  assert!((40.0..=80.0).contains(&walk), "a walk of {walk} seconds");
  assert!((40.0..=80.0).contains(&run), "a run of {run} seconds");
}

#[test]
fn r627_the_middle_is_open_and_the_crown_sees_the_fire_of_the_deep_hall() {
  for g in HEIGHTS {
    let plan = StrongholdPlan::stronghold(&site(g));
    let deck = plan.tower().expect("a stronghold has its tower").deck();
    // A shaft of 5 by 5 is free from under the lantern to the first grate,
    // and 9 by 9 under the deck.
    for y in g..deck + 8 {
      let half = if y < deck { 4 } else { 2 };
      for u in -half..=half {
        for v in -half..=half {
          let r = plan.role_at(BlockPos::new(u, y, v));
          assert_eq!(r, Some(R::Air), "g {g}: at {u}, {y}, {v}");
        }
      }
    }
    // The four balconies: a floor of grate, and the eye of a player who
    // stands on it has a free line to the fire on its side.
    for (slot, (u, v)) in
      [(0, 4), (-4, 0), (0, -4), (4, 0)].into_iter().enumerate()
    {
      let feet = BlockPos::new(u, deck + 1, v);
      assert_eq!(plan.role_at(feet.add(0, -1, 0)), Some(R::Grate));
      let fire = plan
        .points_of(PointKind::Fire)
        .find(|p| usize::from(p.slot) == slot)
        .expect("a fire on every side")
        .pos;
      let eye = [
        f64::from(u) + 0.5,
        f64::from(feet.y) + EYE,
        f64::from(v) + 0.5,
      ];
      let end = [fire.x, fire.y, fire.z].map(|c| f64::from(c) + 0.5);
      let steps = (feet.y - fire.y + 2) * 32;
      for k in 0..steps {
        let part = f64::from(k) / f64::from(steps);
        let [x, y, z] =
          [0, 1, 2].map(|i| eye[i] + (end[i] - eye[i]) * part);
        let c = BlockPos::new(
          x.floor() as i32,
          y.floor() as i32,
          z.floor() as i32,
        );
        let r = plan.role_at(c).expect("the line stays in the plan");
        assert!(r.is_see_through(), "g {g} slot {slot}: {r:?} at {c:?}");
      }
    }
  }
}

#[test]
fn r627_the_windows_are_a_column_of_lamps_on_every_side() {
  for g in [64, 100, 200] {
    let t = GatehouseTower::of(&site(g));
    for d in Direction::HORIZONTAL {
      // A lamp in the middle of the wall that is seen from outside: nothing
      // stands before it.
      let lit = |y: i32| {
        let (u, v) = on_side(d, WALL, 0);
        role(&t, u, y, v) == R::Lamp
          && (WALL + 1..=18).all(|n| {
            let (u, v) = on_side(d, n, 0);
            role(&t, u, y, v) == R::Air
          })
      };
      let rows: Vec<i32> = (g..t.deck()).filter(|&y| lit(y)).collect();
      let first = rows.first().copied().expect("a window");
      assert!(first < g + 30, "g {g} {d:?}: the first at {first}");
      // From there up no more than nine rows are dark together.
      for w in rows.windows(2) {
        assert!(w[1] - w[0] <= 10, "g {g} {d:?}: dark from {}", w[0]);
      }
      assert!(rows.len() * 2 > (t.deck() - first) as usize, "{d:?}");
    }
  }
}

#[test]
fn r627_the_plan_answers_for_the_tower_over_its_table() {
  for g in HEIGHTS {
    let plan = StrongholdPlan::stronghold(&site(g));
    let t = *plan.tower().expect("a tower");
    let b = plan.bounds();
    assert_eq!(b, site(g).bounds(), "the table is not higher than before");
    assert_eq!(b.hi[1], g + 24);
    let mut over = 0;
    for p in t.bounds().cells() {
      assert_eq!(plan.role_at(p), t.role_at(p), "g {g}: {p:?}");
      assert!(plan.holds(p));
      over += i32::from(!b.contains(p));
    }
    assert_eq!(over == 0, plan.tower_over().is_none());
    assert_eq!(over == 0, g == 295, "only the highest lies in the table");
    let beside = BlockPos::new(20, 312, 0);
    assert_eq!(plan.holds(beside), b.contains(beside));
    // The parts over the table are named, and safe.
    let parts: Vec<_> = plan.boxes_of(PlanPart::Tower).collect();
    assert_eq!(parts.len(), 2);
    assert!(parts.iter().all(|p| p.part.is_safe()));
    let feet = BlockPos::new(12, t.deck() + 1, 0);
    assert!(parts[1].area.contains(feet) && parts[1].feet == feet.y);
  }
  let below = StrongholdPlan::sanctuary(&site(64));
  assert!(below.tower().is_none() && below.tower_over().is_none());
}
