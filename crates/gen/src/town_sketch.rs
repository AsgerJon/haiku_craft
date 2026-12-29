//! TownSketch: the town round the harbour while it is drawn, cell by cell
//! from the middle of the island (docs/dragon_design.md, 9 and 19; R642).
//!
//! x grows to the east, z to the south, and y is the layer in the world:
//! every harbour lies at the same height. The functions here are those of
//! the program of the design; what they draw is in `town_plan.rs`,
//! `town_light.rs` and `town_quays.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_core::Axis;

use crate::harbour::Harbour;
use crate::town_role::TownRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The top layer of the island and of the moles: `G` of the program.
pub(crate) const GROUND: i32 = Harbour::TOP;

/// How far the middle of each mole lies from that of the island, on both
/// axes (APPROX, R642).
pub(crate) const MOLE: i32 = 79;

/// The blocks from the middle of a mole to its sides, and to its corners,
/// which are cut off, counted along both axes (APPROX, R642).
const MOLE_REACH: (i32, i32) = (22, 36);

/// The layers of the island at its edge and at most, as `HarbourPlan` has
/// them, and those of a mole at its edge.
const LAYERS: (i32, i32, i32) = (3, 24, 9);

/// How many of 100 cells of a way still have their pavement (APPROX, R642).
const WORN: u32 = 86;

/// The basis and the prime of the draw (FNV-1a, 32 bit).
const DRAW: (u32, u32) = (2_166_136_261, 16_777_619);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of the town that were drawn so far. What is drawn later takes
/// the place of what was there.
#[derive(Debug, Default)]
pub(crate) struct TownSketch {
  /// The cells that were written, without the rock under them.
  cells: HashMap<[i32; 3], TownRole>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A fixed draw from 0 to 99 for the column (`x`, `z`), for what shall look
/// like chance: `mix` of the program.
pub(crate) fn mix(x: i32, z: i32) -> u32 {
  let mut hash = DRAW.0;
  for part in [x, z] {
    let low = part as u32 & 0xffff;
    hash = (hash ^ low).wrapping_mul(DRAW.1);
    hash ^= hash >> 13;
  }
  (hash >> 7) % 100
}

/// Whether the top layer of the island is End Stone Bricks in this column
/// today (`HarbourPlan`): on the rim, on the square and on the four paths.
fn is_paved(x: i32, z: i32) -> bool {
  let rim = x.abs().max(z.abs()) == Harbour::HALF;
  let square = (-12..=14).contains(&x) && (-11..=13).contains(&z);
  rim || square || x.abs() <= 1 || z.abs() <= 1
}

/// How far the column (`x`, `z`) lies inside the edge of the mole that holds
/// it, 0 on the edge; `None` beside all four.
fn mole_depth(x: i32, z: i32) -> Option<i32> {
  let (a, b) = ((x.abs() - MOLE).abs(), (z.abs() - MOLE).abs());
  let (side, corner) = MOLE_REACH;
  let depth = (side - a).min(side - b).min(corner - a - b);
  (depth >= 0).then_some(depth)
}

/// The lowest layer of the island in the column (`x`, `z`), `None` beside
/// it.
fn island_foot(x: i32, z: i32) -> Option<i32> {
  let depth = Harbour::HALF - x.abs().max(z.abs());
  let layers = (LAYERS.0 + depth / 2).min(LAYERS.1);
  (depth >= 0).then_some(GROUND + 1 - layers)
}

/// The layers of the rock of a mole in the column (`x`, `z`), from its
/// lowest to its highest: under the island it reaches up to the island, and
/// else to the ground. `None` where there is none.
pub(crate) fn mole_layers(x: i32, z: i32) -> Option<(i32, i32)> {
  let depth = mole_depth(x, z)?;
  let foot = GROUND + 1 - LAYERS.2 - depth / 2;
  let top = island_foot(x, z).map_or(GROUND, |island| island - 1);
  (foot <= top).then_some((foot, top))
}

/// The rock of island and moles before anything is built on it:
/// `harbour_rock` of the program.
pub(crate) fn town_rock([x, y, z]: [i32; 3]) -> Option<TownRole> {
  if y > GROUND {
    return None;
  }
  if island_foot(x, z).is_some_and(|foot| y >= foot) {
    let bricks = y == GROUND && is_paved(x, z);
    let stone = TownRole::EndStone;
    return Some(if bricks { TownRole::Bricks } else { stone });
  }
  let (foot, top) = mole_layers(x, z)?;
  if y < foot || y > top {
    return None;
  }
  let rim = y == GROUND && mole_depth(x, z) == Some(0);
  Some(if rim { TownRole::Bricks } else { TownRole::EndStone })
}

/// The step of a flight that climbs along the side `s` of a tower: along the
/// north side to the east, along the east side to the south, and so on.
pub(crate) fn step_of(s: i32) -> TownRole {
  match s.rem_euclid(4) {
    0 => TownRole::UpE,
    1 => TownRole::UpS,
    2 => TownRole::UpW,
    _ => TownRole::UpN,
  }
}

/// The column of a tower that lies `t` blocks along the climb of its side
/// `s` and `r` blocks out from its middle: `side` of the program.
pub(crate) fn side(s: i32, t: i32, r: i32) -> (i32, i32) {
  match s.rem_euclid(4) {
    0 => (t, -r),
    1 => (r, t),
    2 => (-t, r),
    _ => (-r, -t),
  }
}

impl TownSketch {
  /// What the cell holds: what was drawn there, or else the rock.
  pub(crate) fn at(&self, cell: [i32; 3]) -> Option<TownRole> {
    self.cells.get(&cell).copied().or_else(|| town_rock(cell))
  }

  /// Draws one cell.
  pub(crate) fn put(&mut self, cell: [i32; 3], role: TownRole) {
    self.cells.insert(cell, role);
  }

  /// The cells that were drawn.
  pub(crate) fn into_cells(self) -> HashMap<[i32; 3], TownRole> {
    self.cells
  }

  /// Whether a body has room in the cell and in the one over it.
  pub(crate) fn is_roomy(&self, [x, y, z]: [i32; 3]) -> bool {
    [y, y + 1]
      .into_iter()
      .all(|y| self.at([x, y, z]).is_none_or(TownRole::is_open))
  }

  /// A worn pavement over the columns `x0` to `x1` and `z0` to `z1`. It lies
  /// on bare End Stone only.
  pub(crate) fn wear_way(&mut self, [x0, x1, z0, z1]: [i32; 4]) {
    for x in x0..=x1 {
      for z in z0..=z1 {
        self.pave(x, z, mix(x, z));
      }
    }
  }

  /// Lays a brick on the ground of the column (`x`, `z`) when that is bare
  /// End Stone and the `draw` leaves it one.
  pub(crate) fn pave(&mut self, x: i32, z: i32, draw: u32) {
    let bare = self.at([x, GROUND, z]) == Some(TownRole::EndStone);
    if bare && draw < WORN {
      self.put([x, GROUND, z], TownRole::Bricks);
    }
  }

  /// Sets the storey `rows`, whose first sign stands for the column `x0`,
  /// `z0` and whose floor is the layer `y0`. The walls are `high` cells high
  /// and made of `wall`, the floor of `floor`: `draw` of the program.
  ///
  /// The numbers of a stair grow to the east.
  pub(crate) fn draw(
    &mut self,
    [x0, y0, z0]: [i32; 3],
    rows: &[&str],
    (wall, high): (TownRole, i32),
    floor: TownRole,
  ) {
    for (z, row) in (z0..).zip(rows) {
      for (x, sign) in (x0..).zip(row.chars()) {
        match sign {
          'o' => self.put([x, y0, z], TownRole::Air),
          '/' => {}
          _ => self.put([x, y0, z], floor),
        }
        for h in 1..=high {
          let role = wall_of(sign, h, (wall, high));
          self.put([x, y0 + h, z], role.unwrap_or(TownRole::Air));
        }
        if let Some(step) = sign.to_digit(10) {
          let y = y0 + step as i32;
          self.put([x, y, z], TownRole::UpE);
          if step > 1 {
            self.put([x, y - 1, z], wall);
          }
        } else {
          self.sign([x, y0 + 1, z], sign);
        }
      }
    }
  }

  /// Sets what the sign of a drawing puts on the floor under `foot`: `SIGN`
  /// of the program. Every other sign leaves the cell as it is.
  pub(crate) fn sign(&mut self, [x, y, z]: [i32; 3], sign: char) {
    let column: &[TownRole] = match sign {
      'T' => &[TownRole::Table],
      't' => &[TownRole::Table, TownRole::Candle],
      'h' => &[TownRole::Chair],
      'U' => &[TownRole::Pillow],
      'u' => &[TownRole::Blanket],
      'B' => &[TownRole::Shelf, TownRole::Shelf, TownRole::Shelf],
      'c' => &[TownRole::Chest],
      'b' => &[TownRole::Barrel],
      'p' => &[TownRole::Pot],
      'q' => &[TownRole::Crate],
      'Q' => &[TownRole::Crate, TownRole::Crate],
      'y' => &[TownRole::Bale],
      'e' => &[TownRole::Lectern],
      'k' => &[TownRole::Stove],
      '~' => &[TownRole::Carpet],
      'z' => &[TownRole::Rug],
      '*' => &[TownRole::Rod],
      'n' => &[TownRole::Chain, TownRole::Chain, TownRole::Chain],
      'L' => &[TownRole::Loom],
      'J' => &[TownRole::Log],
      '-' => &[TownRole::Rail],
      _ => &[],
    };
    for (y, &role) in (y..).zip(column) {
      self.put([x, y, z], role);
    }
  }

  /// A roof over the columns `x0` to `x1` and `z0` to `z1` that begins at
  /// the layer `y0` and rises by one for every two rows, with its ridge
  /// `along` an axis. Its two gables are filled with bricks.
  pub(crate) fn roof(
    &mut self,
    [x0, x1, z0, z1]: [i32; 4],
    y0: i32,
    along: Axis,
  ) {
    for x in x0..=x1 {
      for z in z0..=z1 {
        let (row, end) = if along == Axis::X {
          ((z - z0).min(z1 - z), x == x0 || x == x1)
        } else {
          ((x - x0).min(x1 - x), z == z0 || z == z1)
        };
        let top = y0 + row / 2;
        let under = if end { TownRole::Bricks } else { TownRole::Air };
        for y in y0..top {
          self.put([x, y, z], under);
        }
        self.put([x, top, z], TownRole::Roof);
      }
    }
  }
}

/// What the wall sign `sign` is `h` layers over the floor of a storey whose
/// walls are `high` high and made of `wall`; `None` for every other sign.
fn wall_of(
  sign: char,
  h: i32,
  (wall, high): (TownRole, i32),
) -> Option<TownRole> {
  match sign {
    '#' => Some(wall),
    'W' if h == 1 || h == high => Some(wall),
    'W' => Some(TownRole::Glass),
    'D' if h > 3 => Some(wall),
    'O' if h == high => Some(TownRole::BeamX),
    _ => None,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r642_the_draw_is_that_of_the_program() {
    // Worked out by the program of the design.
    for (x, z, drawn) in [
      (0, 0, 86),
      (-56, 58, 10),
      (2, 18, 41),
      (-42, 57, 25),
      (40, -40, 60),
    ] {
      assert_eq!(mix(x, z), drawn, "{x} {z}");
    }
  }

  #[test]
  fn r642_the_moles_hang_together_with_the_island() {
    // The middle of a mole, its edge, a corner that is cut off, and the
    // void before it.
    assert_eq!(mole_layers(79, -79), Some((53, 72)));
    assert_eq!(mole_layers(-101, 79), Some((64, 72)));
    assert_eq!(mole_layers(101, 101), None);
    assert_eq!(mole_layers(102, 79), None);
    // Under the corner of the island the mole goes on, up to its rock.
    assert_eq!(mole_layers(62, 62), Some((63, 68)));
    for y in 63..=72 {
      let rock = town_rock([62, y, 62]);
      assert_eq!(rock, Some(TownRole::EndStone), "layer {y}");
    }
    assert_eq!(town_rock([62, 62, 62]), None);
    // The rim of a mole is paved, and that of the island.
    assert_eq!(town_rock([101, 72, 79]), Some(TownRole::Bricks));
    assert_eq!(town_rock([64, 72, 20]), Some(TownRole::Bricks));
    assert_eq!(town_rock([90, 72, 79]), Some(TownRole::EndStone));
    assert_eq!(town_rock([90, 73, 79]), None);
  }

  #[test]
  fn r642_a_stair_of_a_drawing_climbs_to_the_floor_over_it() {
    let mut town = TownSketch::default();
    let made = (TownRole::Purpur, 4);
    let floor = TownRole::Log;
    town.draw([200, 10, 0], &["#.12345.D"], made, floor);
    for (step, x) in (1..=5).zip(202..) {
      assert_eq!(town.at([x, 10 + step, 0]), Some(TownRole::UpE));
      assert_eq!(town.at([x, 10, 0]), Some(floor));
    }
    assert_eq!(town.at([206, 14, 0]), Some(TownRole::Purpur), "under 5");
    assert_eq!(town.at([200, 14, 0]), Some(TownRole::Purpur), "the wall");
    assert_eq!(town.at([208, 13, 0]), Some(TownRole::Air), "a doorway");
    assert_eq!(town.at([208, 14, 0]), Some(TownRole::Purpur));
    assert!(town.is_roomy([201, 11, 0]));
    assert!(!town.is_roomy([202, 11, 0]));
  }
}
