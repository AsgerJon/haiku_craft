//! What stands in the open at the harbour: cranes, the ship that nobody
//! finished, the stones, the low quay with its boats, the bell, the orchard
//! and the gates (docs/dragon_design.md, 9 and 19; R642). All of it is our
//! own (APPROX, R642).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use crate::town_role::TownRole;
use crate::town_sketch::{mix, town_rock, TownSketch, GROUND, MOLE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The three cranes: the foot of the post, and how far to the south the jib
/// reaches.
const CRANES: [([i32; 2], i32); 3] =
  [([-42, 60], 5), ([31, 60], 5), ([68, -62], 6)];

/// The stern of the keel of the unfinished ship, and her ribs' columns.
const KEEL: ([i32; 2], i32) = ([64, -80], 34);

/// The most that a rib reaches to each side, and the power by which the hull
/// narrows to its ends and to its keel.
const BEAM: (f64, f64) = (6.0, 0.6);

/// The bales that lie in the yard.
const BALES: [[i32; 2]; 4] = [[74, -68], [75, -68], [75, -69], [80, -67]];

/// The twelve stones on the north west mole, in the order of their candles.
/// The last one waits.
const STONES: [[i32; 2]; 12] = [
  [-90, -73],
  [-92, -77],
  [-92, -81],
  [-90, -86],
  [-87, -89],
  [-83, -91],
  [-79, -92],
  [-75, -91],
  [-71, -89],
  [-68, -86],
  [-66, -81],
  [-66, -77],
];

/// The candle of the twelfth stone.
pub(crate) const TWELFTH: [i32; 3] = [-66, GROUND + 3, -77];

/// The bell.
pub(crate) const BELL: [i32; 3] = [5, GROUND + 3, 61];

/// The places of the gate that leads home, tried in this order.
pub(crate) const GATES: [[i32; 2]; 3] = [[20, -44], [-20, -44], [40, -20]];

/// Those of the gate to the old island.
pub(crate) const OLD_GATES: [[i32; 2]; 3] =
  [[36, -44], [-36, -44], [54, -30]];

/// The square of the greatest distance of a cell of the court of the gate
/// from its middle: 7.3 blocks.
const COURT: i32 = 54;

/// The lamps on the ground of each mole, from its middle.
const MOLE_LAMPS: [[i32; 2]; 8] = [
  [-20, 0],
  [20, 0],
  [0, -20],
  [0, 20],
  [-13, -13],
  [13, 13],
  [-13, 13],
  [13, -13],
];

/// The lanterns on their posts. The one beside the path to the west stood in
/// its middle in the program of the design.
const LANTERNS: [[i32; 2]; 25] = [
  [-52, 60],
  [-22, 60],
  [18, 60],
  [46, 60],
  [-30, 36],
  [30, 34],
  [62, 34],
  [38, 20],
  [62, 20],
  [-30, -24],
  [-45, -24],
  [-58, -24],
  [28, -48],
  [56, -48],
  [-60, 60],
  [58, 58],
  [58, -58],
  [-58, -58],
  [-40, -2],
  [40, 2],
  [12, 30],
  [-12, 28],
  [80, -76],
  [-81, -76],
  [-48, 40],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cell of the town with what it is.
type Drawn = ([i32; 3], TownRole);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The three cranes.
pub(crate) fn cranes(town: &mut TownSketch) {
  for (foot, reach) in CRANES {
    crane(town, foot, reach);
  }
}

/// A crane: a post, a jib over the edge of the quay, its counterweight, a
/// chain, and four crates that hang on it.
fn crane(town: &mut TownSketch, [x, z]: [i32; 2], reach: i32) {
  let top = GROUND + 15;
  for y in GROUND + 1..top {
    town.put([x, y, z], TownRole::Pillar);
  }
  for i in -5..=reach {
    town.put([x, top, z + i], TownRole::BeamZ);
  }
  town.put([x, top + 1, z], TownRole::Rod);
  for i in 1..=4 {
    town.put([x, top - i, z + i], TownRole::Log);
  }
  for y in top - 2..top {
    town.put([x, y, z - 5], TownRole::Obsidian);
  }
  for y in GROUND + 6..top {
    town.put([x, y, z + reach], TownRole::Chain);
  }
  for y in GROUND + 4..=GROUND + 5 {
    for a in 0..=1 {
      for b in 0..=1 {
        town.put([x + a, y, z + reach + b], TownRole::Crate);
      }
    }
  }
  town.put([x - 1, GROUND + 1, z], TownRole::Crate);
  town.put([x + 1, GROUND + 1, z], TownRole::Crate);
}

/// How far the rib in column `i` of the unfinished ship reaches to each
/// side, `up` layers over the ground.
fn rib(i: i32, up: i32) -> i32 {
  let (beam, power) = BEAM;
  let along = f64::from(i + 3) / f64::from(KEEL.1 + 5);
  let wide = beam * (PI * along).sin().powf(power);
  let high = (f64::from(up) / 5.0).powf(power).min(1.0);
  (wide * high).round_ties_even() as i32
}

/// The small ship in the yard that nobody finished: a keel, a rib every four
/// blocks, a stem, a stern that is planked, and four beams of her deck.
pub(crate) fn skeleton(town: &mut TownSketch) {
  let ([x0, z], long) = KEEL;
  for i in 0..long {
    let x = x0 + i;
    town.put([x, GROUND + 1, z], TownRole::Log);
    let ribbed = i % 4 == 0;
    let planked = i < 11;
    for up in 1..=8 {
      let away = rib(i, up);
      if ribbed || planked && up < 7 {
        let role = if ribbed { TownRole::Log } else { TownRole::Plank };
        town.put([x, GROUND + up, z - away], role);
        town.put([x, GROUND + up, z + away], role);
      }
      if planked && up == 1 {
        for c in 1 - away..away {
          town.put([x, GROUND + 1, z + c], TownRole::Plank);
        }
      }
    }
  }
  for up in 1..=10 {
    town.put([x0 + long - 1, GROUND + up, z], TownRole::Log);
  }
  for x in (x0 + 12..x0 + long).step_by(4) {
    for c in -1..=1 {
      town.put([x, GROUND + 9, z + c], TownRole::BeamZ);
    }
  }
  for [x, z] in BALES {
    town.put([x, GROUND + 1, z], TownRole::Bale);
  }
}

/// The twelve stones with eleven candles that burn, and the three chairs
/// before them.
pub(crate) fn stones(town: &mut TownSketch) {
  for [x, z] in STONES {
    town.put([x, GROUND + 1, z], TownRole::Purpur);
    town.put([x, GROUND + 2, z], TownRole::Purpur);
    town.put([x, GROUND + 3, z], TownRole::Candle);
  }
  town.put(TWELFTH, TownRole::CandleDead);
  for x in -78..=-76 {
    town.put([x, GROUND + 1, -76], TownRole::Chair);
  }
}

/// The gate that leads home, round the column (`x0`, `z0`): the exit of the
/// End (`EndExit`) in a court of bricks, its portal in the floor (R673).
pub(crate) fn gate_home([x0, z0]: [i32; 2]) -> Vec<Drawn> {
  let mut out = Vec::new();
  for x in -7..=7_i32 {
    for z in -7..=7_i32 {
      let away = x.abs().max(z.abs());
      if x * x + z * z <= COURT {
        let role = match away {
          0 | 1 => TownRole::Portal,
          2 => TownRole::Bedrock,
          _ => TownRole::Bricks,
        };
        out.push(([x0 + x, GROUND, z0 + z], role));
      }
      if x.abs() == 2 && z.abs() == 2 {
        for up in 1..=4 {
          let post = [x0 + x, GROUND + up, z0 + z];
          out.push((post, TownRole::Bedrock));
        }
      }
    }
  }
  out
}

/// The gate to the old island, round the column (`x0`, `z0`): nine cells in
/// a floor of five by five (R673).
pub(crate) fn gate_old([x0, z0]: [i32; 2]) -> Vec<Drawn> {
  let mut out = Vec::new();
  for x in -2..=2_i32 {
    for z in -2..=2_i32 {
      let inside = x.abs().max(z.abs()) < 2;
      let role = if inside { TownRole::Portal } else { TownRole::Obsidian };
      out.push(([x0 + x, GROUND, z0 + z], role));
    }
  }
  out
}

/// The bell between its two posts.
pub(crate) fn bell(town: &mut TownSketch) {
  let [x0, y, z] = BELL;
  for x in [x0 - 1, x0 + 1] {
    for y in GROUND + 1..=y {
      town.put([x, y, z], TownRole::Pillar);
    }
  }
  for x in x0 - 1..=x0 + 1 {
    town.put([x, y + 1, z], TownRole::BeamX);
  }
  town.put(BELL, TownRole::Bell);
}

/// The orchard on both sides of the path to the west, gone wild.
pub(crate) fn orchard(town: &mut TownSketch) {
  for x in (-58..-33).step_by(6) {
    for z in [-14, -9, -4, 5, 10, 15] {
      let n = mix(x, z);
      let high = 3 + (n % 3) as i32;
      town.put([x, GROUND, z], TownRole::EndStone);
      town.put([x + 1, GROUND, z], TownRole::EndStone);
      if n < 75 {
        for up in 1..high {
          town.put([x, GROUND + up, z], TownRole::Chorus);
        }
        town.put([x, GROUND + high, z], TownRole::Flower);
      }
      if n % 5 == 0 {
        town.put([x + 1, GROUND + 1, z], TownRole::Flower);
      }
    }
  }
}

/// The low quay on the south east mole, six layers down, with the stair to
/// it, two boats, and a third place that is empty.
pub(crate) fn low_quay(town: &mut TownSketch) {
  let floor = GROUND - 6;
  for x in 86..=101 {
    for z in 70..=86 {
      if town_rock([x, GROUND, z]).is_some() {
        for y in floor + 1..=GROUND {
          town.put([x, y, z], TownRole::Air);
        }
        town.put([x, floor, z], TownRole::Bricks);
      }
    }
  }
  for i in 0..6 {
    let (x, step) = (85 + i, GROUND - i);
    for z in 76..=80 {
      for y in floor..step {
        town.put([x, y, z], TownRole::Bricks);
      }
      town.put([x, step, z], TownRole::UpW);
      for y in step + 1..=GROUND + 3 {
        town.put([x, y, z], TownRole::Air);
      }
    }
  }
  for z in 70..=86 {
    let berth = [73, 78, 83].contains(&z);
    if !berth && town_rock([101, GROUND, z]).is_some() {
      town.put([101, floor + 1, z], TownRole::Rail);
    }
  }
  for z in [71, 75, 81, 85] {
    town.put([100, floor + 1, z], TownRole::Purpur);
    town.put([100, floor + 2, z], TownRole::Rod);
  }
  for z in [73, 83] {
    boat(town, floor, z);
  }
  town.put([102, floor, 78], TownRole::Plank);
  town.put([102, floor - 1, 78], TownRole::Chain);
  town.put([102, floor - 2, 78], TownRole::Chain);
}

/// A boat of nine by five in the row `z` at the low quay, whose floor is the
/// layer `floor`, with the plank to her.
fn boat(town: &mut TownSketch, floor: i32, z: i32) {
  for i in 0..9 {
    let half = if (2..=6).contains(&i) { 2 } else { 1 };
    for c in -half..=half {
      town.put([103 + i, floor, z + c], TownRole::Plank);
      if c == -half || c == half {
        town.put([103 + i, floor + 1, z + c], TownRole::Log);
      }
    }
  }
  town.put([102, floor, z], TownRole::Plank);
}

/// The lamps: End Rods on the moles, where there is room for them, and the
/// lanterns on their posts.
pub(crate) fn lamps(town: &mut TownSketch) {
  let moles = [(-MOLE, MOLE), (MOLE, MOLE), (MOLE, -MOLE), (-MOLE, -MOLE)];
  for (x0, z0) in moles {
    for [a, b] in MOLE_LAMPS {
      let (x, z) = (x0 + a, z0 + b);
      let stands = town.at([x, GROUND, z]).is_some_and(TownRole::is_full);
      if stands && town.is_roomy([x, GROUND + 1, z]) {
        town.put([x, GROUND + 1, z], TownRole::Purpur);
        town.put([x, GROUND + 2, z], TownRole::Rod);
      }
    }
  }
  for [x, z] in LANTERNS {
    if town.is_roomy([x, GROUND + 1, z]) {
      town.put([x, GROUND + 1, z], TownRole::Rail);
      town.put([x, GROUND + 2, z], TownRole::Lantern);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
