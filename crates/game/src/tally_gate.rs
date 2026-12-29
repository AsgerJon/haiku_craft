//! TallyGate: a gate before a challenge room as the session has it, where it
//! stands and who calls it (docs/challenge_gates_design.md, 7; R697).
//!
//! It is read from the plan once, and knows neither the world nor how it
//! moves. A level has six of them on its one way: into an arena and out of
//! it, three times. Between two arenas lies a room, the corner rooms and at
//! the end the reward room, so every gate has its arena on one side and such
//! a room on the other, which the design calls the room before it, also for
//! a gate by which one leaves the arena.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{
  tally_cells, tally_of, Aabb, BlockPos, Direction, Vec3, TALLY_LEVEL,
  TALLY_NEAR,
};
use haiku_gen::{CellBox, PlanBox, PlanPart, StrongholdPlan};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the leaves of the gates 1 and 2 reach out of the opening as they
/// swing, in blocks from the face of the wall (APPROX, R697). The door of
/// gate 1 is 94 texels wide and turns 2.5 behind the middle of the wall, so
/// its edge comes 2.36 blocks out; a leaf of gate 2 has 48 texels, turns 3
/// behind it and comes 0.91 out.
const LEAVES_REACH: [f64; 2] = [2.4, 1.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One gate before a challenge room, or behind it (R697).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TallyGate {
  /// Site, level and arena, as a fight has them (`Fight::key`).
  pub(crate) key: (u32, u8, u8),
  /// Whether it is the way out of its arena.
  pub(crate) is_exit: bool,
  /// The middle cell of its lowest row.
  pub(crate) foot: BlockPos,
  /// The side of its arena.
  pub(crate) arena: Direction,
  /// The room of its arena.
  pub(crate) fought: CellBox,
  /// The room before it.
  pub(crate) before: CellBox,
  /// The other opening of the room before it, by which one comes when one
  /// does not come through the gate itself: a door, or a gate of the arena
  /// before or behind.
  pub(crate) way: CellBox,
  /// The room behind `way` when that is a door, which never shuts: a hall,
  /// or the stair down from the last level.
  pub(crate) porch: Option<CellBox>,
  /// Its blocks by the number of the cell, while it is shut and while it is
  /// open.
  blocks: [[BlockStateId; 12]; 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyGate {
  /// The gates of `plan`, in its order: by level, by arena, and first the
  /// way in and then the way out, with their blocks from `content`. None in
  /// a sanctuary.
  ///
  /// # Panics
  ///
  /// When a gate of the plan has not an arena on one side and a room with
  /// one more opening on the other, which every plan gives it.
  pub(crate) fn all_of(
    plan: &StrongholdPlan,
    content: &Content,
  ) -> Vec<TallyGate> {
    let gates = plan.boxes_of(PlanPart::Gate);
    gates
      .map(|gate| TallyGate::read(plan, gate, content))
      .collect()
  }

  /// The gate in the opening `gate` of `plan` (see `all_of`).
  fn read(
    plan: &StrongholdPlan,
    gate: &PlanBox,
    content: &Content,
  ) -> TallyGate {
    let boxes = plan.boxes().iter();
    let level: Vec<&PlanBox> =
      boxes.filter(|b| b.level == gate.level).collect();
    let area = gate.area;
    let (arena, fought) = Direction::HORIZONTAL
      .into_iter()
      .find_map(|side| {
        let face = beyond(&area, side);
        let room = level
          .iter()
          .find(|b| is_arena_room(b.part) && b.area.intersects(&face))?;
        Some((side, room.area))
      })
      .unwrap_or_else(|| panic!("no arena beside {gate:?}"));
    let face = beyond(&area, arena.opposite());
    let before = level
      .iter()
      .find(|b| {
        matches!(b.part, PlanPart::CornerStair | PlanPart::Reward)
          && b.area.intersects(&face)
      })
      .unwrap_or_else(|| panic!("no room before {gate:?}"));
    let way = level
      .iter()
      .find(|b| {
        matches!(b.part, PlanPart::Door | PlanPart::Gate)
          && b.area != area
          && leads_into(&b.area, &before.area)
      })
      .unwrap_or_else(|| panic!("no way to {gate:?}"));
    let porch = plan
      .boxes()
      .iter()
      .filter(|_| way.part == PlanPart::Door)
      .find(|b| {
        matches!(b.part, PlanPart::Staging | PlanPart::Tunnel)
          && leads_into(&way.area, &b.area)
      })
      .map(|b| b.area);
    let [x, _, z] = [0, 1, 2].map(|a| (area.lo[a] + area.hi[a]) / 2);
    TallyGate {
      key: (plan.site().index, gate.level, gate.slot),
      // The way leads down: a room begins as high as the gate by which one
      // comes out of an arena into it, and ends at the next one, lower.
      is_exit: before.feet == area.lo[1],
      foot: BlockPos::new(x, area.lo[1], z),
      arena,
      fought,
      before: before.area,
      way: way.area,
      porch,
      blocks: [false, true]
        .map(|open| blocks_of(content, (gate.level, arena), open)),
    }
  }

  /// Its level, 1 to 5: the number of its marks.
  pub(crate) fn level(&self) -> u8 {
    self.key.1
  }

  /// Its twelve cells, in the order of `PropertyKey::TallyCell`.
  pub(crate) fn cells(&self) -> [BlockPos; 12] {
    tally_cells(self.foot, self.arena)
  }

  /// The blocks of its twelve cells, in the order of `cells`, while it is
  /// `open` or shut.
  pub(crate) fn blocks(&self, open: bool) -> [BlockStateId; 12] {
    self.blocks[usize::from(open)]
  }

  /// The box of its opening, the twelve cells.
  pub(crate) fn room(&self) -> Aabb {
    let cells = self.cells();
    // They go up and towards the larger coordinate.
    Aabb::new(corner(cells[0]), corner(cells[11].add(1, 1, 1)))
  }

  /// Whether the body `body` is near enough to call the gate, on whichever
  /// side: within `TALLY_NEAR` blocks of the opening, straight over the
  /// floor, and within `TALLY_LEVEL` blocks of it in height.
  ///
  /// The box of the opening blown up on both axes, which is the rule of a
  /// wing gate, would call the gates of the corner rooms as soon as he comes
  /// in, and their tune would never be heard to its end.
  pub(crate) fn is_called_by(&self, body: &Aabb) -> bool {
    let room = self.room();
    let east = gap((room.min.x, room.max.x), (body.min.x, body.max.x));
    let south = gap((room.min.z, room.max.z), (body.min.z, body.max.z));
    let up = gap((room.min.y, room.max.y), (body.min.y, body.max.y));
    east.hypot(south) < tally_of(TALLY_NEAR, self.level())
      && up <= TALLY_LEVEL
  }

  /// Whether the body `body` is in the room before the gate, or in the
  /// opening that leads there: from then on the gate is awake.
  pub(crate) fn is_before(&self, body: &Aabb) -> bool {
    [self.before, self.way]
      .iter()
      .any(|cells| solid(cells).intersects(body))
  }

  /// The room through which the leaves of the gates 1 and 2 swing, out of
  /// the arena always: from the middle of the wall to where they reach, as
  /// wide as the opening. `None` for a gate whose leaves stay in the wall.
  pub(crate) fn arc(&self) -> Option<Aabb> {
    let place = usize::from(self.level()) - 1;
    let reach = LEAVES_REACH.get(place)?;
    let (x, _, z) = self.arena.opposite().offset();
    let out = Vec3::new(f64::from(x), 0.0, f64::from(z));
    // Half a block out of its place the opening reaches from the middle of
    // the wall to half a block before its face.
    let first = self.room().offset(out * 0.5);
    Some(first.expand_towards(out * (reach - 0.5)))
  }
}

/// The blocks of a gate of `level` that has its arena on the side `arena`,
/// by the number of the cell, while it is `open` or shut.
fn blocks_of(
  content: &Content,
  (level, arena): (u8, Direction),
  open: bool,
) -> [BlockStateId; 12] {
  let blocks = &content.blocks;
  let side = Direction::HORIZONTAL
    .into_iter()
    .position(|side| side == arena)
    .expect("an arena lies on one of four sides");
  let side = u8::try_from(side).expect("four sides fit u8");
  let gate = [
    (PropertyKey::HorizontalFacing, side),
    (PropertyKey::Marks, level),
    (PropertyKey::Open, u8::from(open)),
  ]
  .into_iter()
  .fold(
    blocks.default_state(BlockKind::TallyGate),
    |state, (key, v)| blocks.with_value(state, key, v),
  );
  std::array::from_fn(|number| {
    let number = u8::try_from(number).expect("twelve cells fit u8");
    blocks.with_value(gate, PropertyKey::TallyCell, number)
  })
}

/// Whether `part` is the room of an arena. The gates, which
/// `PlanPart::is_arena` counts too, are none.
fn is_arena_room(part: PlanPart) -> bool {
  part.is_arena() && part != PlanPart::Gate
}

/// The cells beside `opening` on its side `side`.
fn beyond(opening: &CellBox, side: Direction) -> CellBox {
  let (x, y, z) = side.offset();
  opening.shift(x, y, z)
}

/// Whether one comes through `opening` straight into `room`.
fn leads_into(opening: &CellBox, room: &CellBox) -> bool {
  Direction::HORIZONTAL
    .into_iter()
    .any(|side| beyond(opening, side).intersects(room))
}

/// The low corner of the cell `at`.
fn corner(at: BlockPos) -> Vec3 {
  Vec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z))
}

/// The box that the cells of `cells` fill.
fn solid(cells: &CellBox) -> Aabb {
  let at = |[x, y, z]: [i32; 3]| corner(BlockPos::new(x, y, z));
  Aabb::new(at(cells.lo), at(cells.hi.map(|c| c + 1)))
}

/// How far the spans `a` and `b` of one axis lie apart, 0 when they meet.
fn gap(a: (f64, f64), b: (f64, f64)) -> f64 {
  (a.0 - b.1).max(b.0 - a.1).max(0.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_gen::StrongholdSite;

  use super::*;
  use crate::tally_motion::TallyMotion;
  use crate::tally_news::TallyNews;
  use crate::tally_told::TallyTold;

  /// The heights of the ground that leave room for 5, 4 and 3 levels.
  const GROUNDS: [i32; 3] = [70, 32, 20];

  /// The ways to the three gates by which one comes into an arena, in the
  /// cells of the plan: down the middle, and the shortest one, along the
  /// walls (docs/challenge_gates_design.md, 5). Each with the place of its
  /// gate among the six of a level.
  const WAYS: [(usize, &[(f64, f64)]); 6] = [
    (0, &[(-9.5, 23.5), (-13.5, 21.5), (-17.5, 16.5), (-17.5, 10.0)]),
    (0, &[(-9.5, 22.4), (-12.4, 22.3), (-16.4, 15.0), (-16.4, 10.0)]),
    (2, &[(-17.5, -9.0), (-17.0, -12.5), (-13.0, -18.0), (-10.0, -18.5)]),
    (2, &[(-16.4, -9.0), (-16.4, -11.4), (-12.4, -17.4), (-10.0, -17.4)]),
    (4, &[(9.0, -18.5), (13.0, -18.0), (18.5, -13.0), (18.8, -10.0)]),
    // The foot of a pier stands at u 17, v -12, one block high.
    (
      4,
      &[
        (9.0, -17.4),
        (11.4, -17.4),
        (17.9, -12.35),
        (18.32, -12.0),
        (18.32, -10.0),
      ],
    ),
  ];

  /// The stronghold on ground of the height `ground`, with its axis at
  /// (0, 0), so that x and z are the u and v of the plan.
  fn plan(ground: i32) -> StrongholdPlan {
    let site = StrongholdSite::new(7, 3, (0, 0), ground);
    StrongholdPlan::stronghold(&site)
  }

  /// The gates of the stronghold with five levels.
  fn gates() -> Vec<TallyGate> {
    TallyGate::all_of(&plan(GROUNDS[0]), Content::get())
  }

  /// The box of a player with his feet at `feet`.
  fn body(feet: Vec3) -> Aabb {
    Aabb::of_body(feet, 0.6, 1.8)
  }

  /// The point `out` blocks before the middle of the wall in which `gate`
  /// is, on the side of the room before it, `beside` its middle, and `up`
  /// over its floor.
  fn at(gate: &TallyGate, out: f64, beside: f64, up: f64) -> Vec3 {
    let way = |side: Direction| {
      let (x, y, z) = side.offset();
      Vec3::new(f64::from(x), f64::from(y), f64::from(z))
    };
    corner(gate.foot)
      + Vec3::new(0.5, up, 0.5)
      + way(gate.arena.opposite()) * out
      + way(gate.arena.rotate_cw()) * beside
  }

  /// The points of a walk along `way`, `speed` blocks in each tick.
  fn walk(way: &[(f64, f64)], speed: f64) -> Vec<(f64, f64)> {
    let mut at = way[0];
    let mut points = vec![at];
    for &(x, z) in &way[1..] {
      loop {
        let (east, south) = (x - at.0, z - at.1);
        let far = east.hypot(south);
        if far <= speed {
          break;
        }
        at = (at.0 + east / far * speed, at.1 + south / far * speed);
        points.push(at);
      }
      at = (x, z);
      points.push(at);
    }
    points
  }

  #[test]
  fn r697_a_level_has_six_gates_on_its_one_way() {
    for ground in GROUNDS {
      let plan = plan(ground);
      let gates = TallyGate::all_of(&plan, Content::get());
      assert_eq!(gates.len(), 6 * usize::from(plan.site().levels));
      let openings = plan.boxes_of(PlanPart::Gate);
      for (gate, opening) in gates.iter().zip(openings) {
        let cells: Vec<BlockPos> = opening.area.cells().collect();
        assert_eq!(gate.cells().to_vec(), cells, "{gate:?}");
      }
      let halls = plan.boxes_of(PlanPart::Staging);
      for (hall, six) in halls.zip(gates.chunks(6)) {
        let f = hall.feet;
        let want = [
          (0, false, (-18, f - 3, 11), Direction::North),
          (0, true, (-18, f - 3, -11), Direction::South),
          (1, false, (-11, f - 6, -19), Direction::East),
          (1, true, (11, f - 6, -19), Direction::West),
          (2, false, (19, f - 9, -11), Direction::South),
          (2, true, (19, f - 9, 11), Direction::North),
        ];
        for (gate, (arena, is_exit, foot, side)) in six.iter().zip(want) {
          assert_eq!(gate.key, (3, hall.level, arena));
          assert_eq!(gate.is_exit, is_exit, "{gate:?}");
          let (x, y, z) = foot;
          assert_eq!(gate.foot, BlockPos::new(x, y, z));
          assert_eq!(gate.arena, side, "{gate:?}");
        }
        // One comes out of an arena into the room before the next one.
        for (out, next) in [(1, 2), (3, 4)] {
          let (out, next) = (six[out], six[next]);
          assert_eq!(out.before, next.before);
          assert!(next.way.contains(out.foot), "{next:?}");
          assert!(out.way.contains(next.foot), "{out:?}");
          assert_eq!((out.porch, next.porch), (None, None));
        }
        assert_eq!(six[0].porch, Some(hall.area), "by the door of the hall");
        assert!(six[5].porch.is_some(), "the reward room has a door too");
      }
    }
    let site = StrongholdSite::new(7, 3, (0, 0), GROUNDS[0]);
    let sanctuary = StrongholdPlan::sanctuary(&site);
    assert!(TallyGate::all_of(&sanctuary, Content::get()).is_empty());
  }

  #[test]
  fn r697_a_cell_of_a_gate_says_its_side_its_number_and_its_marks() {
    let blocks = &Content::get().blocks;
    for gate in gates() {
      for open in [false, true] {
        for (number, state) in (0..12).zip(gate.blocks(open)) {
          assert_eq!(blocks.kind_of(state), BlockKind::TallyGate);
          let value = |key: PropertyKey| blocks.value(state, key);
          assert_eq!(value(PropertyKey::TallyCell), Some(number));
          assert_eq!(value(PropertyKey::Marks), Some(gate.level()));
          assert_eq!(value(PropertyKey::Open), Some(u8::from(open)));
          let side = value(PropertyKey::HorizontalFacing).expect("a side");
          assert_eq!(Direction::HORIZONTAL[usize::from(side)], gate.arena);
        }
      }
    }
  }

  #[test]
  fn r697_a_gate_is_called_from_its_distance_straight_and_aslant() {
    for gate in gates() {
      let name = format!("{gate:?}");
      let near = tally_of(TALLY_NEAR, gate.level());
      let calls = |out: f64, beside: f64, up: f64| {
        gate.is_called_by(&body(at(&gate, out, beside, up)))
      };
      // From the face of the wall to the nearest edge of his body, and from
      // the side of the opening.
      let (face, post) = (0.5 + 0.3, 1.5 + 0.3);
      for side in [-1.0, 1.0] {
        assert!(calls(side * (face + near - 0.05), 0.0, 0.0), "{name}");
        assert!(!calls(side * (face + near + 0.5), 0.0, 0.0), "{name}");
        // Aslant it is as far, and not the corner of a square.
        let half = |far: f64| far / 2.0_f64.sqrt();
        let (in_reach, out_of_it) = (half(near - 0.05), half(near + 0.5));
        assert!(calls(side * (face + in_reach), post + in_reach, 0.0));
        assert!(!calls(side * (face + out_of_it), post + out_of_it, 0.0));
        // In a jump, on a step over it or under it, and no farther.
        for up in [1.25, 4.9, -2.7] {
          assert!(calls(side * 2.0, 0.0, up), "{name} {up}");
        }
        for up in [5.2, -3.0, 12.0, -12.0] {
          assert!(!calls(side * 2.0, 0.0, up), "{name} {up}");
        }
      }
    }
  }

  #[test]
  fn r697_a_gate_wakes_for_one_in_its_room_or_in_the_way_to_it() {
    let gate = gates()[0];
    let f = f64::from(gate.foot.y) + 3.0;
    let sees = |x: f64, up: f64, z: f64| {
      gate.is_before(&body(Vec3::new(x, f + up, z)))
    };
    assert!(!sees(-9.5, 0.0, 23.5), "in the hall");
    assert!(sees(-9.8, 0.0, 23.5), "with an arm in the door");
    assert!(sees(-20.0, 0.0, 22.0), "in the room");
    assert!(sees(-18.0, -3.0, 14.0), "before the gate");
    assert!(!sees(-18.0, -3.0, 0.0), "in the arena");
    assert!(!sees(-20.0, -12.0, 22.0), "on the level below");
  }

  #[test]
  fn r697_the_leaves_of_the_first_two_gates_swing_out_of_the_arena() {
    let gates = gates();
    for gate in &gates {
      let Some(arc) = gate.arc() else {
        assert!(gate.level() > 2, "{gate:?}");
        continue;
      };
      let reach = if gate.level() == 1 { 2.4 } else { 1.0 };
      let in_arc = |out: f64| arc.contains(at(gate, out, 0.0, 1.0));
      assert!(in_arc(0.1) && in_arc(0.5 + reach - 0.05), "{gate:?}");
      assert!(!in_arc(-0.1) && !in_arc(0.5 + reach + 0.05), "{gate:?}");
      // Who comes on foot has not come to it when the gate is called.
      let near = tally_of(TALLY_NEAR, gate.level());
      assert!(near > reach, "{gate:?}");
    }
    assert_eq!(gates.iter().filter(|g| g.arc().is_some()).count(), 12);
  }

  #[test]
  fn r697_who_comes_hears_the_tune_to_its_end_and_finds_the_gate_open() {
    let gates = gates();
    // At a walk, a sprint, and in sprint jumps.
    for speed in [0.216, 0.281, 0.356] {
      for (place, way) in WAYS {
        for six in gates.chunks(6) {
          let gate = six[place];
          let level = gate.level();
          let name = format!("gate {level}, {speed} a tick, {way:?}");
          let mut motion = TallyMotion::resting(level, false);
          let (mut notes, mut parted) = (0, false);
          let floor = f64::from(gate.way.lo[1]);
          // The gate moves first in a tick, and then he does.
          let him = walk(way, speed)
            .into_iter()
            .map(|(x, z)| body(Vec3::new(x, floor, z)))
            .find(|him| {
              if him.intersects(&gate.room()) {
                return true;
              }
              let called = gate.is_called_by(him);
              let news = TallyNews {
                told: if called {
                  TallyTold::Called
                } else {
                  TallyTold::Quiet
                },
                seen: gate.is_before(him),
                counts: true,
                jumps: gate.arc().is_some_and(|arc| arc.intersects(him)),
                over: None,
              };
              let heard = motion.step(news);
              if !parted && motion.is_closed() {
                notes += u8::from(!heard.is_empty());
              } else if !parted {
                parted = true;
                assert_eq!(notes, level, "{name}: the whole tune");
                assert!(!news.jumps, "{name}: no leaf touches him");
              }
              false
            });
          assert!(him.is_some(), "{name}: he gets there");
          assert!(motion.is_free(), "{name}: the way is free by then");
        }
      }
    }
  }
}
