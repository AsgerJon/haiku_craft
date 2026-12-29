//! The island of the stage without its towers: its shore with the two bays,
//! its hills, its rock, and all that stands on it (docs/dragon_design.md, 5
//! and 19; R643).
//!
//! It is the port of `shore`, `crest`, `belly` and `dress_stage` of the
//! program in section 19 of the design, as row R643 of docs/architecture.md
//! amends it: the ways and the pillars beside them go over a hill and do not
//! end at it. Columns are counted from the middle of the stage, `x` to the
//! east and `z` to the south. The figures are our own (APPROX, R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::stage_cells::{mix, StageCells};
use crate::stage_role::StageRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top layer of the island (APPROX, R643).
pub(crate) const TOP: i32 = 199;

/// The mean blocks from the middle to the edge (APPROX, R643).
const RIM: f64 = 136.0;

/// The hills: the column of the middle, the blocks from there to the foot,
/// and the height (APPROX, R643).
const HILLS: [(i32, i32, i32, i32); 8] = [
  (112, 6, 26, 9),
  (-110, -8, 27, 10),
  (4, -112, 29, 12),
  (-112, 62, 18, 6),
  (112, 62, 18, 7),
  (22, -30, 9, 3),
  (-31, 20, 10, 3),
  (30, 34, 8, 2),
];

/// The bays that are bitten out of the south shore, left and right of one
/// who arrives: the column of the middle, and the radius (APPROX, R643).
const BAYS: [(f64, f64, f64); 2] =
  [(-52.0, 116.0, 28.0), (52.0, 116.0, 28.0)];

/// The ends of the paved ways, which all begin in the middle: before the
/// doors of the Archive, the Fork, the Garden and the Stack, and at the
/// stump on which one arrives (APPROX, R643).
const WAYS: [(i32, i32); 5] =
  [(-64, -45), (64, -45), (64, 45), (-64, 47), (0, 118)];

/// The middle column of the stump on which one arrives (APPROX, R643).
pub(crate) const STUMP: (i32, i32) = (0, 118);

/// Half the width of the stump without its middle row, and its height
/// (APPROX, R643).
pub(crate) const STUMP_SIZE: (i32, i32) = (4, 8);

/// The middle columns of the three gates behind the arrival: home, to the
/// platform of old, to the harbour (APPROX, R643).
pub(crate) const GATES: [(i32, i32); 3] = [(0, 129), (12, 127), (-12, 127)];

/// The barrels with arrows, in the layer over the ground: at the foot of the
/// stump and at the ring round the middle (APPROX, R643).
pub(crate) const BARRELS: [(i32, i32); 2] = [(5, 113), (3, 17)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How much further than `RIM` the edge lies in the direction of a column:
/// three sines, 9 blocks at the most, so it is the same in every world.
fn wobble(x: f64, z: f64) -> f64 {
  let a = z.atan2(x);
  4.0 * (3.0 * a + 1.0).sin()
    + 3.0 * (7.0 * a + 2.0).sin()
    + 2.0 * (17.0 * a).sin()
}

/// The blocks from a place to the edge of the island, the edge of a bay
/// too; below 0 beside the island.
pub(crate) fn shore(x: f64, z: f64) -> f64 {
  let rim = RIM + wobble(x, z) - x.hypot(z);
  BAYS.iter().fold(rim, |near, &(east, south, wide)| {
    near.min((x - east).hypot(z - south) - wide)
  })
}

/// The highest layer of a column of the island, or `None` beside it.
pub(crate) fn crest(x: i32, z: i32) -> Option<i32> {
  if shore(f64::from(x), f64::from(z)) < 0.0 {
    return None;
  }
  let hills = HILLS.iter().map(|&(east, south, wide, high)| {
    let away = (x - east).pow(2) + (z - south).pow(2);
    let share = f64::from(away) / f64::from(wide * wide);
    whole(f64::from(high) * (1.0 - share))
  });
  Some(TOP + hills.fold(0, i32::max))
}

/// The lowest layer of a column of the island: a lens, with roots of stone
/// under it.
pub(crate) fn belly(x: i32, z: i32) -> i32 {
  let (x, z) = (f64::from(x), f64::from(z));
  let r = x.hypot(z) / (RIM + wobble(x, z));
  let along = (x / 9.0 + 2.0 * (z / 23.0).sin()).sin();
  let across = (z / 8.0 + (x / 17.0).sin()).sin();
  let root = (along * across).max(0.0);
  let inner = 1.0 - r * r;
  whole(f64::from(TOP - 3) - 26.0 * inner - 12.0 * root * inner)
}

/// The blocks from a column to the way that leads from the middle to `end`.
fn off_the_way(x: i32, z: i32, end: (i32, i32)) -> f64 {
  let (dx, dz) = end;
  let along = f64::from(x * dx + z * dz) / f64::from(dx * dx + dz * dz);
  let t = along.clamp(0.0, 1.0);
  let (x, z) = (f64::from(x), f64::from(z));
  (x - t * f64::from(dx)).hypot(z - t * f64::from(dz))
}

/// The nearest whole number, the even one of two (Python's `round`).
fn whole(value: f64) -> i32 {
  value.round_ties_even() as i32
}

/// All that stands on the island and is paved on it, but for the towers:
/// `h` counts from the top layer. The portal cells of all three gates are
/// among it.
pub(crate) fn dress() -> StageCells {
  let mut cells = StageCells::default();
  pave(&mut cells);
  ring(&mut cells);
  for (n, end) in (0..).zip(WAYS) {
    line_way(&mut cells, n, end);
  }
  // Behind the arrival lies the exit that leads home, as `end_exit.rs` has
  // it, and in the middle one that has gone out: crying obsidian lies on it.
  gateway(&mut cells, (0, 0), StageRole::Crying);
  gateway(&mut cells, GATES[0], StageRole::Portal);
  stump(&mut cells);
  arch(&mut cells);
  gate(&mut cells, GATES[1], StageRole::Obsidian);
  gate(&mut cells, GATES[2], StageRole::ClothMark);
  for (x, z) in BARRELS {
    cells.put(x, 1, z, StageRole::Barrel);
  }
  cells
}

/// The round place in the middle, and the ways, from which some stones are
/// missing. They lie in the highest layer of the rock, over a hill too.
fn pave(cells: &mut StageCells) {
  for x in -80..=80_i32 {
    for z in -80..=125_i32 {
      let Some(high) = crest(x, z) else {
        continue;
      };
      let h = high - TOP;
      let r = f64::from(x).hypot(f64::from(z));
      let on_way = || {
        WAYS.iter().any(|&end| off_the_way(x, z, end) <= 2.4)
          && mix(&[x, z]) < 88
      };
      if r <= 12.5 {
        let pale = r > 11.0 || (x + z).rem_euclid(2) == 1;
        let stone = if pale {
          StageRole::Bricks
        } else {
          StageRole::Purpur
        };
        cells.put(x, h, z, stone);
      } else if on_way() {
        cells.put(x, h, z, StageRole::Bricks);
      }
    }
  }
}

/// The broken ring of eight pillars round the middle.
fn ring(cells: &mut StageCells) {
  for i in 0..8 {
    let a = (22.5 + 45.0 * f64::from(i)).to_radians();
    let (x, z) = (whole(17.0 * a.cos()), whole(17.0 * a.sin()));
    let high = 2 + mix(&[i, 5]) % 7;
    cells.fill(x..=x, 1..=high, z..=z, StageRole::Pillar);
  }
}

/// The pairs of broken pillars beside way `n` to `end`, every 11 blocks:
/// cover from her fire. Every other one bears an End Rod. Each column stands
/// on its own ground, so none is buried in a hill.
///
/// # Panics
///
/// When a pillar stands beside the island, which no way does.
fn line_way(cells: &mut StageCells, n: i32, end: (i32, i32)) {
  let (dx, dz) = (f64::from(end.0), f64::from(end.1));
  let far = dx.hypot(dz);
  let (east, south) = (dx / far, dz / far);
  let marks = (26..far as i32 - 6).step_by(11);
  let ground = |x: i32, z: i32| {
    crest(x, z).expect("the ways lie on the island") - TOP
  };
  for (i, t) in (0..).zip(marks) {
    let t = f64::from(t);
    for s in [-1, 1] {
      let aside = 5.0 * f64::from(s);
      let x = whole(east * t - south * aside);
      let z = whole(south * t + east * aside);
      let square = [(0, 0), (0, 1), (1, 0), (1, 1)];
      let is_taken = square.iter().any(|(p, q)| {
        let (x, z) = (x + p, z + q);
        cells.at(x, ground(x, z) + 1, z).is_some()
      });
      if is_taken {
        continue;
      }
      let high = 2 + mix(&[n, i, s]) % 6;
      let left = |p: i32, q: i32| {
        high - if high > 3 { mix(&[p, q, i, n]) % 3 } else { 0 }
      };
      for (p, q) in square {
        let (x, z) = (x + p, z + q);
        let foot = ground(x, z);
        let hs = foot + 1..=foot + left(p, q);
        cells.fill(x..=x, hs, z..=z, StageRole::Pillar);
      }
      if (i + i32::from(s > 0)) % 2 == 0 {
        let h = ground(x, z) + left(0, 0) + 1;
        cells.put(x, h, z, StageRole::Rod);
      }
    }
  }
}

/// An exit of the End round the column `middle`, with nine cells of `inner`:
/// in the floor when they are those of a portal (R673), and else on it.
fn gateway(
  cells: &mut StageCells,
  middle: (i32, i32),
  inner: StageRole,
) {
  let (a, b) = middle;
  for x in -2..=2_i32 {
    for z in -2..=2_i32 {
      let corner = x.abs() == 2 && z.abs() == 2;
      let top = if corner { 4 } else { 0 };
      let (u, v) = (a + x, b + z);
      cells.fill(u..=u, 0..=top, v..=v, StageRole::Bedrock);
      if x.abs().max(z.abs()) < 2 {
        let layer = i32::from(inner != StageRole::Portal);
        cells.put(u, layer, v, inner);
      }
    }
  }
}

/// The stump of a pier on which one arrives. There is no stair: the first
/// step is a drop of eight blocks, which costs nothing here.
fn stump(cells: &mut StageCells) {
  let (half, high) = STUMP_SIZE;
  for x in -half..=half {
    for z in -half..=half {
      let corner = x.abs() == half && z.abs() == half;
      let stone = if corner {
        StageRole::Pillar
      } else {
        StageRole::Bricks
      };
      let (u, v) = (STUMP.0 + x, STUMP.1 + z);
      cells.fill(u..=u, 1..=high - 1, v..=v, stone);
      cells.put(u, high, v, StageRole::Obsidian);
      if corner {
        cells.put(u, high + 1, v, StageRole::Rod);
      }
    }
  }
}

/// What is left of an arch behind him.
fn arch(cells: &mut StageCells) {
  for (x, high) in [(-7, 17), (7, 13)] {
    cells.fill(x..=x + 1, 1..=high, 124..=125, StageRole::Pillar);
  }
  cells.fill(-5..=0, 17..=17, 124..=124, StageRole::BeamX);
}

/// Nine cells of End Portal round the column `middle`, in a floor of five by
/// five (R673). While the gate is not open the rock of the island is there.
fn gate(cells: &mut StageCells, middle: (i32, i32), floor: StageRole) {
  let (x, z) = middle;
  cells.fill(x - 2..=x + 2, 0..=0, z - 2..=z + 2, floor);
  cells.fill(x - 1..=x + 1, 0..=0, z - 1..=z + 1, StageRole::Portal);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stage_proof::{port_hash, roles_of};

  #[test]
  fn r643_the_shore_the_hills_and_the_belly_are_those_of_the_program() {
    // Worked out by the program: the shore, the highest and the lowest
    // layer. (-52, 88) lies on the edge of a bay, and belongs to the island.
    for (x, z, edge, layers) in [
      (0, 0, 99.121_989, Some((199, 170))),
      (112, 6, 31.168_154, Some((208, 184))),
      (-52, 88, 0.0, Some((199, 181))),
      (-52, 87, 1.0, Some((199, 181))),
      (24, 116, 0.0, Some((199, 192))),
      (0, 118, 19.087_231, Some((199, 189))),
      (0, 131, 6.087_231, Some((199, 193))),
      (-110, -8, 18.292_693, Some((209, 188))),
      (4, -112, 22.190_502, Some((211, 188))),
      (136, 0, 6.093_776, Some((200, 193))),
      (22, -30, 98.356_918, Some((202, 172))),
      (-137, 20, -5.841_174, None),
      (100, -90, -2.081_197, None),
    ] {
      let to_edge = shore(f64::from(x), f64::from(z));
      assert!((to_edge - edge).abs() < 1e-5, "{x} {z}: {to_edge}");
      let found = crest(x, z).map(|high| (high, belly(x, z)));
      assert_eq!(found, layers, "{x} {z}");
    }
  }

  #[test]
  fn r643_the_island_has_the_rock_of_the_program() {
    let (mut columns, mut blocks, mut lowest) = (0, 0, i32::MAX);
    for x in -146..=146 {
      for z in -146..=146 {
        if let Some(high) = crest(x, z) {
          let low = belly(x, z);
          columns += 1;
          blocks += high - low + 1;
          lowest = lowest.min(low);
          let away = f64::from(x).hypot(f64::from(z));
          assert!(away <= 145.0, "{x} {z} lies {away} from the middle");
        }
      }
    }
    assert_eq!((columns, blocks, lowest), (55_009, 1_073_288, 158));
  }

  #[test]
  fn r643_what_stands_on_the_island_is_that_of_the_program() {
    let cells = dress();
    assert_eq!(
      roles_of(&cells),
      "barrel 2 beam_x 6 bedrock 73 bricks 2466 cloth_mark 16 crying 9 \
       obsidian 97 pillar 1109 portal 27 purpur 172 rod 32"
    );
    // With the gates in the floor (section 22 of the design, R673).
    assert_eq!(port_hash(&cells, TOP), "05095dae2a070c1f");
  }

  #[test]
  fn r643_no_way_ends_before_its_door_and_none_lies_under_a_hill() {
    let cells = dress();
    for (n, end) in (0..).zip(WAYS) {
      let far = f64::from(end.0).hypot(f64::from(end.1));
      // From the round place on, next to each column of the middle line,
      // lies a stone of the way in the highest layer of the rock.
      for t in 13..far as i32 {
        let along = f64::from(t) / far;
        let x = whole(f64::from(end.0) * along);
        let z = whole(f64::from(end.1) * along);
        let is_paved = (-1..=1).any(|a| {
          (-1..=1).any(|b| {
            crest(x + a, z + b).is_some_and(|high| {
              cells.at(x + a, high - TOP, z + b).is_some()
            })
          })
        });
        assert!(is_paved, "way {n} is broken off at {x} {z}");
      }
    }
    // Nothing that stands on the island is buried in it.
    for ([x, h, z], role) in cells.iter() {
      let high = crest(x, z).expect("it stands on the island");
      assert!(h >= high - TOP, "{role:?} at {x} {h} {z} lies in the rock");
    }
  }

  #[test]
  fn r643_no_rod_of_the_island_hangs_in_the_air() {
    let cells = dress();
    for ([x, h, z], role) in cells.iter() {
      if role == StageRole::Rod {
        assert!(cells.at(x, h - 1, z).is_some(), "{x} {h} {z}");
      }
    }
  }
}
