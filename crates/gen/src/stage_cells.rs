//! StageCells: the cells of a tower of the stage as they are drawn, and the
//! parts that all four towers share (docs/dragon_design.md, 5 and 19; R643).
//!
//! It is the port of the helpers of the program in section 19 of the design,
//! as row R643 of docs/architecture.md amends it: landings of five by five
//! on the crown, four free cells over each step, and a door as wide as its
//! stair. A cell of a tower is `(u, h, v)`: `u` east and `v` south of
//! its middle before the tower is turned, `h` layers over the ground. What
//! is put later takes the place of what was there, so the order of the calls
//! is a part of the plan.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use haiku_core::Direction;

use crate::stage_role::StageRole;
use crate::tower_stone::TowerStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The storeys under the open gallery (APPROX, R643).
pub(crate) const STOREYS: i32 = 12;

/// The layers from floor to floor (APPROX, R643).
pub(crate) const HIGH: i32 = 8;

/// The layer of the obsidian floor and of the hall (APPROX, R643).
pub(crate) const FLOOR: i32 = 4;

/// The layer of the glass (APPROX, R643).
pub(crate) const CROWN: i32 = 116;

/// The four sides of a tower, in the order in which a stair goes round it:
/// the way it climbs there. Outward is a quarter turn back.
const CLIMBS: [Direction; 4] = [
  Direction::East,
  Direction::South,
  Direction::West,
  Direction::North,
];

/// The steps of a flight, one for each layer of a storey.
const STEPS: i32 = HIGH;

/// The free cells over each step (the owner's stairs, R643).
const HEADROOM: i32 = 4;

/// The lanes of the two flights of the crown.
const CROWN_LANES: RangeInclusive<i32> = 5..=6;

/// Where the landings of the crown lie along the climb and outward: five by
/// five, so that every lane has five cells before the next thing.
const LANDING: [RangeInclusive<i32>; 2] = [5..=9, 4..=8];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of a tower or of a part of the island, each with its role.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StageCells {
  /// The roles, by layer, then from north to south, then from west to east.
  cells: BTreeMap<(i32, i32, i32), StageRole>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The floor layer of storey `storey`; 12 is the open gallery.
pub(crate) fn floor_of(storey: i32) -> i32 {
  FLOOR + HIGH * storey
}

/// The column `t` along the climb of side `side` and `r` outward from the
/// middle. The sides go on in both directions, so 5 is side 1.
pub(crate) fn side(side: i32, t: i32, r: i32) -> (i32, i32) {
  let (a, _, b) = CLIMBS[side.rem_euclid(4) as usize].offset();
  // Outward is the climb turned a quarter back.
  (t * a + r * b, t * b - r * a)
}

/// Where the column (`u`, `v`) lies as seen from side `side`: how far along
/// its climb and how far outward. It undoes `side`.
pub(crate) fn from_side(side: i32, u: i32, v: i32) -> (i32, i32) {
  let (a, _, b) = CLIMBS[side.rem_euclid(4) as usize].offset();
  (u * a + v * b, u * b - v * a)
}

/// The column (`u`, `v`) after `quarters` turns clockwise, seen from above.
pub(crate) fn turn(u: i32, v: i32, quarters: i32) -> (i32, i32) {
  (0..quarters.rem_euclid(4)).fold((u, v), |(u, v), _| (-v, u))
}

/// A fixed draw from 0 to 99 out of `numbers`, for what shall look like
/// chance: 16 bits of each number go into a hash of 32 (APPROX, R643).
pub(crate) fn mix(numbers: &[i32]) -> i32 {
  let hash = numbers.iter().fold(2_166_136_261_u32, |hash, &number| {
    let low = number as u32 & 0xffff;
    let hash = (hash ^ low).wrapping_mul(16_777_619);
    hash ^ (hash >> 13)
  });
  ((hash >> 7) % 100) as i32
}

impl StageCells {
  /// Puts `role` into the cell (`u`, `h`, `v`).
  pub(crate) fn put(&mut self, u: i32, h: i32, v: i32, role: StageRole) {
    self.cells.insert((h, v, u), role);
  }

  /// The role of the cell (`u`, `h`, `v`); `None` where nothing was put.
  pub(crate) fn at(&self, u: i32, h: i32, v: i32) -> Option<StageRole> {
    self.cells.get(&(h, v, u)).copied()
  }

  /// All cells as `[u, h, v]`, from the lowest layer up.
  pub(crate) fn iter(
    &self,
  ) -> impl DoubleEndedIterator<Item = ([i32; 3], StageRole)> + '_ {
    self.cells.iter().map(|(&(h, v, u), &role)| ([u, h, v], role))
  }

  /// Puts `role` into every cell of a box.
  pub(crate) fn fill(
    &mut self,
    us: RangeInclusive<i32>,
    hs: RangeInclusive<i32>,
    vs: RangeInclusive<i32>,
    role: StageRole,
  ) {
    for u in us {
      for h in hs.clone() {
        for v in vs.clone() {
          self.put(u, h, v, role);
        }
      }
    }
  }

  /// Puts `role` into the cell of side `s` that lies `t` along its climb and
  /// `r` outward, in the layer `h`.
  pub(crate) fn sput(
    &mut self,
    s: i32,
    t: i32,
    h: i32,
    r: i32,
    role: StageRole,
  ) {
    let (u, v) = side(s, t, r);
    self.put(u, h, v, role);
  }

  /// These cells turned by `quarters` clockwise, the steps with them.
  pub(crate) fn turned(&self, quarters: i32) -> StageCells {
    let mut out = StageCells::default();
    for ([u, h, v], role) in self.iter() {
      let (u, v) = turn(u, v, quarters);
      out.put(u, h, v, role.turned(quarters));
    }
    out
  }

  /// A flight of 8 steps on side `s`, from the floor layer `h` to the next,
  /// in the lanes `lane` outward, its first step at `t0` along the climb.
  /// The room over it is cut free, also out of the floor above.
  pub(crate) fn flight(
    &mut self,
    s: i32,
    h: i32,
    lane: RangeInclusive<i32>,
    t0: i32,
    stone: &TowerStone,
  ) {
    let step = stone.step(CLIMBS[s.rem_euclid(4) as usize]);
    for i in 0..STEPS {
      let (t, at) = (t0 + i, h + i + 1);
      for r in lane.clone() {
        for over in 1..=HEADROOM {
          self.sput(s, t, at + over, r, StageRole::Air);
        }
        self.sput(s, t, at, r, step);
        if i > 0 {
          self.sput(s, t, at - 1, r, stone.cap);
        }
      }
    }
  }

  /// The plinth under a house that reaches from `west` to `east` and `r` to
  /// the north and the south, with its floor and the grand stair in the
  /// south. The hall over it is cut free up to the layer 8.
  pub(crate) fn base(
    &mut self,
    west: i32,
    east: i32,
    r: i32,
    stone: &TowerStone,
  ) {
    let (us, vs) = (west - 3..=east + 3, -r - 3..=r + 3);
    self.fill(us.clone(), 1..=3, vs.clone(), stone.wall);
    self.fill(us.clone(), FLOOR..=FLOOR, vs.clone(), stone.cap);
    self.fill(us, 5..=8, vs, StageRole::Air);
    for i in 0..4 {
      for u in -3..=3 {
        self.fill(u..=u, 1..=4 - i, r + 4 + i..=r + 4 + i, stone.wall);
        let step = stone.step(Direction::North);
        self.put(u, 4 - i, r + 4 + i, step);
      }
    }
    for u in [-4, 4] {
      self.fill(u..=u, 1..=4, r + 4..=r + 7, stone.cap);
      self.put(u, 5, r + 7, StageRole::Rod);
    }
  }

  /// The door over the grand stair, in the row `v`: as wide as the stair,
  /// so that each of its lanes goes on, and framed.
  pub(crate) fn doorway(
    &mut self,
    v: i32,
    lintel: StageRole,
    post: StageRole,
  ) {
    for u in [-4, 4] {
      self.fill(u..=u, 5..=9, v..=v, post);
    }
    self.fill(-4..=4, 10..=10, v..=v, lintel);
    self.fill(-3..=3, 5..=9, v..=v, StageRole::Air);
  }

  /// The floor on which the crystal lands.
  pub(crate) fn pit(&mut self) {
    self.fill(-3..=3, 0..=FLOOR, -3..=3, StageRole::Obsidian);
  }

  /// The well on storey `storey`: four posts with a lamp in each, and over
  /// the hall a rail round it, with a gap on side `gap`.
  pub(crate) fn shaft(&mut self, storey: i32, gap: i32) {
    let f = floor_of(storey);
    for u in [-3, 3] {
      for v in [-3, 3] {
        self.fill(u..=u, f + 1..=f + 7, v..=v, StageRole::Pillar);
        self.put(u, f + 4, v, StageRole::Lamp);
      }
    }
    if storey == 0 {
      return;
    }
    for s in 0..4 {
      for t in -2..=2_i32 {
        if s != gap.rem_euclid(4) || t.abs() > 1 {
          self.sput(s, t, f + 1, 3, StageRole::Rail);
        }
      }
    }
  }

  /// The gallery, `half` to the east and to the south without its rail, and
  /// on it the open lantern with the glass. Two flights lead up to the rim
  /// on the sides `s` and `s` + 1; planks stick out over the void on the
  /// sides `planks`, three wide and three long, with no rail.
  pub(crate) fn crown(
    &mut self,
    half: [i32; 2],
    s: i32,
    planks: [i32; 2],
    stone: &TowerStone,
  ) {
    let f = floor_of(STOREYS);
    let [iu, iv] = half;
    for u in -iu - 1..=iu + 1 {
      for v in -iv - 1..=iv + 1 {
        if u.abs().max(v.abs()) >= 3 {
          self.put(u, f, v, stone.cap);
        }
        if u.abs() > iu || v.abs() > iv {
          self.put(u, f + 1, v, stone.rail);
        }
      }
    }
    for u in [-3, 3] {
      for v in [-3, 3] {
        self.fill(u..=u, f + 1..=CROWN - 1, v..=v, stone.post);
        self.put(u, f + 4, v, StageRole::Lamp);
        self.put(u, f + 12, v, StageRole::Lamp);
      }
    }
    for u in -3..=3_i32 {
      for v in -3..=3_i32 {
        if u.abs().max(v.abs()) == 3 {
          self.put(u, f + 8, v, stone.cap);
          self.put(u, CROWN, v, stone.cap);
        }
      }
    }
    self.fill(-2..=2, CROWN..=CROWN, -2..=2, StageRole::Brittle);
    // The two sides of the rim that look at the island are clear.
    for clear in [s + 2, s + 3] {
      for t in -2..=2 {
        self.sput(clear, t, CROWN, 3, StageRole::Glass);
      }
    }
    self.flight(s, f, CROWN_LANES, -3, stone);
    self.flight(s + 1, f + 8, CROWN_LANES, -3, stone);
    for (at, h) in [(s, f + 8), (s + 1, CROWN)] {
      let [along, outward] = LANDING;
      let (last_t, last_r) = (*along.end(), *outward.end());
      for t in along {
        for r in outward.clone() {
          self.sput(at, t, h, r, stone.cap);
        }
      }
      // The post of the landing stands in the parapet, in nobody's way.
      let (u, v) = side(at, last_t, last_r);
      self.fill(u..=u, f + 1..=h - 1, v..=v, stone.post);
    }
    for t in -4..=4 {
      self.sput(s + 1, t, CROWN, 4, stone.cap);
    }
    for p in planks {
      let e = 1 + if p % 2 == 0 { iv } else { iu };
      for t in -1..=1 {
        self.sput(p, t, f + 1, e, StageRole::Air);
        for r in e..=e + 3 {
          self.sput(p, t, f, r, stone.cap);
        }
      }
    }
  }

  /// A ledge before a doorway of storey `storey` on side `s`, whose wall
  /// lies `r` outward: five wide between its rails, and open to the front.
  pub(crate) fn balcony(
    &mut self,
    s: i32,
    storey: i32,
    r: i32,
    stone: &TowerStone,
  ) {
    let f = floor_of(storey);
    for t in -3..=3_i32 {
      for q in r + 1..=r + 3 {
        self.sput(s, t, f, q, stone.cap);
        if t.abs() == 3 {
          self.sput(s, t, f + 1, q, stone.rail);
        }
      }
      if t.abs() <= 2 {
        self.sput(s, t, f - 1, r + 1, stone.cap);
      }
    }
    for t in -1..=1 {
      for h in f + 1..=f + 4 {
        self.sput(s, t, h, r, StageRole::Air);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r643_the_draws_are_those_of_the_program() {
    // Worked out by the program: its numbers go in with 16 bits each, so
    // 65,536 counts as 0 and a number below 0 wraps.
    assert_eq!(mix(&[0]), 38);
    assert_eq!(mix(&[-1, 5]), 35);
    assert_eq!(mix(&[3, -7, 77]), 92);
    assert_eq!(mix(&[65_536, 1]), 97);
    assert_eq!(mix(&[0, 1]), 97);
    assert_eq!(mix(&[12, 40]), 48);
  }

  #[test]
  fn r643_the_sides_go_round_a_tower_clockwise() {
    // Along the climb, then outward: north, east, south, west.
    assert_eq!(side(0, 2, 9), (2, -9));
    assert_eq!(side(1, 2, 9), (9, 2));
    assert_eq!(side(2, 2, 9), (-2, 9));
    assert_eq!(side(3, 2, 9), (-9, -2));
    assert_eq!(side(7, 2, 9), side(3, 2, 9), "round and round");
    for s in 0..4 {
      let (u, v) = side(s, 2, 9);
      assert_eq!(turn(u, v, 1), side(s + 1, 2, 9), "a quarter turn");
      assert_eq!(from_side(s, u, v), (2, 9), "and back");
    }
    assert_eq!(from_side(-1, -9, -2), (2, 9), "the side before the first");
  }

  #[test]
  fn r643_a_later_cell_takes_the_place_of_an_earlier_one() {
    let mut cells = StageCells::default();
    cells.fill(0..=1, 0..=1, 0..=1, StageRole::Bricks);
    cells.put(1, 0, 0, StageRole::Glass);
    assert_eq!(cells.at(1, 0, 0), Some(StageRole::Glass));
    assert_eq!(cells.at(2, 0, 0), None);
    let order: Vec<[i32; 3]> = cells.iter().map(|(cell, _)| cell).collect();
    assert_eq!(order.len(), 8);
    assert_eq!(order[..3], [[0, 0, 0], [1, 0, 0], [0, 0, 1]]);
    assert_eq!(order[7], [1, 1, 1]);
    let turned = cells.turned(1);
    assert_eq!(turned.at(0, 0, 1), Some(StageRole::Glass));
  }

  #[test]
  fn r643_a_flight_climbs_one_storey_with_four_cells_over_each_step() {
    let mut cells = StageCells::default();
    // The floor above, which the flight opens.
    cells.fill(-9..=9, 12..=12, -9..=9, StageRole::Bricks);
    cells.flight(0, 4, 5..=7, -4, &TowerStone::PALE);
    let step = StageRole::Up(Direction::East);
    for i in 0..8 {
      assert_eq!(cells.at(i - 4, 5 + i, -5), Some(step), "step {i}");
      for over in 1..=4 {
        let role = cells.at(i - 4, 5 + i + over, -7);
        let free = role.is_none_or(StageRole::is_open);
        assert!(free, "{over} over step {i}: {role:?}");
      }
    }
    // The last step lies in the floor to which it leads.
    assert_eq!(cells.at(3, 12, -6), Some(step));
    assert_eq!(cells.at(4, 12, -6), Some(StageRole::Bricks));
    assert_eq!(cells.at(-1, 12, -6), Some(StageRole::Air), "open");
    assert_eq!(cells.at(-2, 12, -6), Some(StageRole::Bricks));
  }
}
