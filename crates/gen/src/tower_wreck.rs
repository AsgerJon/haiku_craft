//! What is left of a tower of the stage after the blast of its crystal, and
//! after the blows of the dragon (docs/dragon_design.md, 7.3 and 19; R643).
//!
//! It is the port of `turned_top` and `wreck` of the program. A broken crown
//! of walls stands after the blast, 25 to 40 layers high and hollowed out
//! from the obsidian floor; after her six blows its stumps are 4 to 13 high.
//! Only strong blocks stand, and only what is still held from below. Round
//! it lies rubble, in which nobody is shut in: row R643 of
//! docs/architecture.md amends the program there. The figures are our own
//! (APPROX, R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::stage_cells::{mix, StageCells, FLOOR};
use crate::stage_role::StageRole;
use crate::tower_site::RUBBLE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Where the broken edge of each tower begins its waves, so that no two
/// ruins are alike (APPROX, R643).
const PHASES: [f64; 4] = [0.4, 1.6, 2.9, 4.1];

/// No stone of a ruin stands higher: over it lies what falls as one piece
/// (docs/dragon_design.md, 7.3).
const HIGHEST: f64 = 40.0;

/// How far the blast hollows the ruin out, across and up from the obsidian
/// floor, in blocks (APPROX, R643).
const HOLLOW: [f64; 2] = [8.0, 12.0];

/// The tower that is built of the dark stone, the Fork: its rubble is dark.
const DARK_TOWER: usize = 1;

/// Nearer to the middle of a ruin than this, in blocks, no column of the
/// ground is bare (APPROX, R643).
const HEAPED: f64 = 17.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How high the column (`u`, `v`) of the tower `tower` still stands after
/// the blast (`step` 1) and after her blows (`step` 2).
///
/// # Panics
///
/// When the stage has no such tower.
fn broken_top(tower: usize, u: i32, v: i32, step: i32) -> f64 {
  let a = f64::from(v).atan2(f64::from(u));
  let phase = PHASES[tower];
  let rough = f64::from(mix(&[u, v, 77]) % 5);
  if step == 1 {
    let slow = 9.0 * (2.0 * a + phase).sin();
    let fast = 5.0 * (5.0 * a + 2.0 * phase).sin();
    (25.0 + slow + fast + rough).min(HIGHEST)
  } else {
    6.0 + 4.0 * (3.0 * a + phase).sin() + rough
  }
}

/// Whether a block of this role stands through a blast: steps and all that
/// fills its cell, but for glass, books, wood that was stacked, and tables.
fn is_strong(role: StageRole) -> bool {
  match role {
    StageRole::Up(_) | StageRole::UpDark(_) => true,
    StageRole::Bale
    | StageRole::Barrel
    | StageRole::Brittle
    | StageRole::Crate
    | StageRole::Glass
    | StageRole::Shelf
    | StageRole::Violet => false,
    other => other.is_cube(),
  }
}

/// Whether the cell `[u, h, v]` lies in the round room that the blast makes
/// over the obsidian floor.
fn is_hollow([u, h, v]: [i32; 3]) -> bool {
  let [across, up] = HOLLOW;
  let level = f64::from(u * u + v * v) / (across * across);
  let high = f64::from(h - FLOOR) / up;
  level + high * high < 1.0
}

/// The cells of `whole`, the plan of the tower `tower` before it is turned,
/// that still stand after the blast (`step` 1) and after all six blows
/// (`step` 2), and the rubble round it. The plinth stands in both.
///
/// # Panics
///
/// When the stage has no such tower.
pub(crate) fn wreck(
  whole: &StageCells,
  tower: usize,
  step: i32,
) -> StageCells {
  let mut strong = StageCells::default();
  for (cell, role) in whole.iter() {
    let [u, h, v] = cell;
    if role == StageRole::Air || f64::from(h) > HIGHEST {
      continue;
    }
    let stands = h <= FLOOR
      || is_strong(role)
        && !is_hollow(cell)
        && f64::from(h) <= broken_top(tower, u, v, step);
    if stands {
      // The blast burns the floor on which the crystal lay.
      let is_burnt = role == StageRole::Obsidian
        && h == FLOOR
        && mix(&[u, v, step]) < 25 * step;
      let role = if is_burnt { StageRole::Crying } else { role };
      strong.put(u, h, v, role);
    }
  }
  let mut left = held_from_below(&strong);
  rubble(&mut left, tower, step);
  left
}

/// The cells of `strong` that hang together with its plinth, side by side.
fn held_from_below(strong: &StageCells) -> StageCells {
  let mut held = StageCells::default();
  let mut line = Vec::new();
  for (cell, role) in strong.iter() {
    let [u, h, v] = cell;
    if h <= FLOOR {
      held.put(u, h, v, role);
      line.push(cell);
    }
  }
  while let Some([u, h, v]) = line.pop() {
    for [u, h, v] in [
      [u + 1, h, v],
      [u - 1, h, v],
      [u, h + 1, v],
      [u, h - 1, v],
      [u, h, v + 1],
      [u, h, v - 1],
    ] {
      if held.at(u, h, v).is_some() {
        continue;
      }
      if let Some(role) = strong.at(u, h, v) {
        held.put(u, h, v, role);
        line.push([u, h, v]);
      }
    }
  }
  held
}

/// Lays the rubble of the tower `tower` on the ground round what is left of
/// it, thicker near the walls, and more of it after her blows.
///
/// Nobody is shut in between its stones: near the walls lie one or two on
/// every column, further out none or one, so the way outward never climbs
/// more than one block, which is what a jump reaches.
fn rubble(left: &mut StageCells, tower: usize, step: i32) {
  for u in -RUBBLE..=RUBBLE {
    for v in -RUBBLE..=RUBBLE {
      let r = f64::from(u).hypot(f64::from(v));
      if r > f64::from(RUBBLE) || left.at(u, FLOOR, v).is_some() {
        continue;
      }
      let share = f64::from(62 + 12 * step) - 2.0 * r;
      let more = i32::from(f64::from(mix(&[u, v, 9])) < share);
      let high = if r < HEAPED {
        1 + more
      } else {
        more * (1 - mix(&[u, v, 3]) % 2)
      };
      for h in 1..=high {
        let draw = mix(&[u, h, v]);
        let stone = match (tower == DARK_TOWER, draw % 2, draw % 3) {
          (true, 0, _) => StageRole::Dark,
          (true, _, _) => StageRole::EndStone,
          (false, _, 0) => StageRole::Purpur,
          (false, _, 1) => StageRole::Bricks,
          (false, _, _) => StageRole::EndStone,
        };
        left.put(u, h, v, stone);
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
  use crate::stage_proof::port_hash;
  use crate::tower_archive::archive;
  use crate::tower_fork::fork;
  use crate::tower_garden::garden;
  use crate::tower_stack::stack;

  /// The four towers, in the order of their numbers.
  fn towers() -> [StageCells; 4] {
    [archive(), fork(), garden(), stack()]
  }

  #[test]
  fn r643_the_ruins_are_those_of_the_program() {
    let hashes = [
      ["1ead217bb57f57f5", "96d12161dfa693e4"],
      ["6a9b62b78484b527", "4d41242c1e785c3c"],
      ["ac74e28e10128621", "d7473a5b0a36f6ed"],
      ["0ee6a09b556a2d29", "db8f177421062156"],
    ];
    for (tower, whole) in towers().iter().enumerate() {
      for (step, want) in (1..).zip(hashes[tower]) {
        let left = wreck(whole, tower, step);
        assert_eq!(port_hash(&left, 0), want, "tower {tower}, step {step}");
      }
    }
  }

  #[test]
  fn r643_no_stone_of_a_ruin_stands_in_what_falls_as_one_piece() {
    // Worked out by the program: the highest layer after the blast and
    // after her blows, and the number of blocks.
    let want = [
      [(40, 6_933), (13, 4_216)],
      [(39, 6_681), (13, 4_122)],
      [(40, 5_390), (12, 3_888)],
      [(40, 5_552), (13, 3_402)],
    ];
    for (tower, whole) in towers().iter().enumerate() {
      let found = [1, 2].map(|step| {
        let left = wreck(whole, tower, step);
        let highest = left.iter().map(|([_, h, _], _)| h).max();
        (highest.expect("a ruin has a stone"), left.iter().count())
      });
      assert_eq!(found, want[tower], "tower {tower}");
      // All that stands higher lies in the four chunks of the tower, whose
      // middle is their corner: it is what falls, and it is not nothing.
      let above = whole.iter().filter(|([_, h, _], _)| *h > 40);
      let far = above.map(|([u, _, v], _)| u.abs().max(v.abs())).max();
      assert!(far.is_some_and(|far| far <= 15), "{tower}: {far:?}");
    }
  }

  #[test]
  fn r643_nothing_of_a_whole_tower_hangs_in_the_air() {
    for (tower, whole) in towers().iter().enumerate() {
      let mut blocks = StageCells::default();
      for ([u, h, v], role) in whole.iter() {
        if role != StageRole::Air {
          blocks.put(u, h, v, role);
        }
      }
      let held = held_from_below(&blocks);
      let loose = blocks
        .iter()
        .map(|(cell, _)| cell)
        .find(|&[u, h, v]| held.at(u, h, v).is_none());
      assert_eq!(loose, None, "the tower {tower}");
    }
  }

  #[test]
  fn r643_nobody_is_shut_in_between_the_stones_of_a_ruin() {
    for (tower, whole) in towers().iter().enumerate() {
      let ruins = [1, 2].map(|step| wreck(whole, tower, step));
      // How many stones lie one on the other in a column, from the ground
      // up to the floor of the plinth.
      let stones = |left: &StageCells, u: i32, v: i32| {
        (1..=FLOOR)
          .take_while(|&h| left.at(u, h, v).is_some())
          .count()
      };
      for u in -RUBBLE..=RUBBLE {
        for v in -RUBBLE..=RUBBLE {
          if ruins[0].at(u, FLOOR, v).is_some() {
            continue;
          }
          let out = if u.abs() > v.abs() {
            (u + u.signum(), v)
          } else {
            (u, v + v.signum())
          };
          // The next column may lie in another sixth, which she has struck
          // or not, so each look is held against each.
          for here in &ruins {
            for there in &ruins {
              let (low, high) =
                (stones(here, u, v), stones(there, out.0, out.1));
              assert!(
                high <= low + 1,
                "{tower}: from {low} at {u} {v} to {high} at {out:?}"
              );
            }
          }
        }
      }
    }
  }

  #[test]
  fn r643_the_crystal_lands_in_a_hollow_and_burns_its_floor() {
    for (tower, whole) in towers().iter().enumerate() {
      let left = wreck(whole, tower, 1);
      for (u, v) in [(0, 0), (2, -2), (-5, 0), (0, 5)] {
        for h in FLOOR + 1..=FLOOR + 6 {
          assert_eq!(left.at(u, h, v), None, "{tower}: {u} {h} {v}");
        }
      }
      let crying = |cells: &StageCells| {
        let burnt = |role: &StageRole| *role == StageRole::Crying;
        cells.iter().filter(|(_, role)| burnt(role)).count()
      };
      let more = wreck(whole, tower, 2);
      assert_eq!(crying(whole), 0);
      assert!(crying(&left) > 0 && crying(&more) > crying(&left));
    }
  }
}
