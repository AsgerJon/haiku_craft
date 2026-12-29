//! The Garden, the tower in the south east of the stage: eight sides, open
//! to the wind, with beds of End Stone and trees of chorus
//! (docs/dragon_design.md, 5 and 19; R643).
//!
//! Some went up to plant. It has no walls: posts carry each floor, and a low
//! parapet runs round it, with a gap that is a way out. It is the port of
//! `garden` of the program, as row R643 of docs/architecture.md amends it:
//! its slanting sides stand over each other on all storeys, so that there is
//! room at every stair and a post at every corner; the four leaves under the
//! crown grow out of the tower; and on every storey stands what those who
//! planted have left there. The figures are our own (APPROX, R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::ShipStock;

use crate::stage_cells::{floor_of, from_side, mix, StageCells, STOREYS};
use crate::stage_role::StageRole;
use crate::tower_stone::TowerStone;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks from the middle to the four straight sides of each storey: it
/// swells a little in the middle (APPROX, R643).
const SIDES: [i32; 12] = [11, 11, 11, 11, 11, 12, 12, 12, 11, 11, 11, 11];

/// Where the four slanting sides lie, on every storey alike: the blocks east
/// or west and those north or south add up to this (APPROX, R643).
const SLANT: i32 = 17;

/// The blocks from the middle at which the beds begin (APPROX, R643).
const BEDS_FROM: i32 = 8;

/// In so many beds of 100 grows a tree, and in so many of 100 a tree or a
/// flower (APPROX, R643).
const PLANTED: [i32; 2] = [55, 80];

/// What stands on each storey before the bed that neither a stair nor the
/// gap is at, in turn: a table for two, pots and barrels, wood, a long
/// table. The signs are those of `StageRole::of_sign` (APPROX, R643).
const TENDED: [&str; 4] = ["..hth..", "pp...bb", ".b.qqq.", "p.hTh.p"];

/// The same on the last storey before the crown: the rule of the house, with
/// a chair on each side (docs/dragon_design.md, 9.2).
const RULE: &str = "..heh..";

/// The four leaves of stone under the crown: the layer in which they begin,
/// and how far out they reach in each layer from there (APPROX, R643).
const LEAF: (i32, [i32; 12]) =
  (84, [9, 9, 9, 9, 9, 10, 10, 10, 11, 11, 12, 12]);

/// The first of the two sides on which a stair of the crown stands. The
/// planks stick out over the two others.
const CROWN_SIDE: i32 = 2;

/// What its containers hold at first: the rule of the house on its lectern
/// (docs/dragon_design.md, 9.2).
pub(crate) const STOCKS: &[([i32; 3], ShipStock)] =
  &[([0, 93, -7], ShipStock::HouseRule)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The blocks from the middle to the straight sides of `storey`. The gallery
/// lies on the roof of the last storey and is as wide.
fn side_of(storey: i32) -> i32 {
  SIDES[storey.min(STOREYS - 1) as usize]
}

/// Whether the column (`u`, `v`) lies in the eight sides that are `r` from
/// the middle and slant at `slant`.
fn in_eight(u: i32, v: i32, r: i32, slant: i32) -> bool {
  u.abs().max(v.abs()) <= r && u.abs() + v.abs() <= slant
}

/// Whether one walks in the column (`u`, `v`) of `storey`: before the foot
/// of its flight, behind the head of the one from below, or to the gap in
/// the parapet. Nothing is planted there.
fn is_way(u: i32, v: i32, storey: i32) -> bool {
  let (before, r) = from_side(storey, u, v);
  if (4..=7).contains(&r) && (-11..=-5).contains(&before) {
    return true;
  }
  let (behind, r) = from_side(storey - 1, u, v);
  if (4..=7).contains(&r) && (4..=11).contains(&behind) {
    return true;
  }
  let (beside, r) = from_side(storey + 2, u, v);
  (8..=12).contains(&r) && beside.abs() <= 1
}

/// The cells of the Garden.
pub(crate) fn garden() -> StageCells {
  let stone = &TowerStone::PALE;
  let mut cells = StageCells::default();
  cells.base(-11, 11, 11, stone);
  for storey in 0..=STOREYS {
    floor(&mut cells, storey);
    if storey < STOREYS {
      lights_and_gap(&mut cells, storey);
      cells.shaft(storey, storey + 1);
    }
  }
  for storey in 0..STOREYS {
    tend(&mut cells, storey);
  }
  cells.crown([8, 8], CROWN_SIDE, [0, 1], stone);
  for storey in 0..STOREYS {
    // The last flight lies one row further in: it ends under the gallery.
    let lane = if storey < STOREYS - 1 { 5..=7 } else { 4..=6 };
    cells.flight(storey, floor_of(storey), lane, -4, stone);
  }
  cells.pit();
  cells.fill(-3..=3, 5..=10, 11..=11, StageRole::Air);
  leaves(&mut cells);
  // The roof of the last storey reaches further than the gallery, and the
  // planks reach over it.
  for s in [0, 1] {
    for t in -1..=1 {
      for r in [13, 14] {
        cells.sput(s, t, floor_of(STOREYS), r, StageRole::Purpur);
      }
    }
  }
  cells
}

/// The floor of a storey, with its beds and what grows in them, and the
/// parapet with the posts that carry the next floor. Where the storey below
/// is wider its roof is a ledge.
fn floor(cells: &mut StageCells, storey: i32) {
  let (f, r) = (floor_of(storey), side_of(storey));
  let below = if storey == 0 { r } else { side_of(storey - 1) };
  for u in -12..=12_i32 {
    for v in -12..=12_i32 {
      let away = u.abs().max(v.abs());
      let in_the_well = away < 3 && storey > 0;
      if in_the_well || !in_eight(u, v, r.max(below), SLANT) {
        continue;
      }
      let inner = in_eight(u, v, r - 1, SLANT - 1);
      // In the hall the south side is the way in.
      let is_bed = inner
        && away >= BEDS_FROM
        && storey < STOREYS
        && !(storey == 0 && v > 5)
        && !is_way(u, v, storey);
      let ground = if is_bed {
        StageRole::EndStone
      } else if inner {
        StageRole::Bricks
      } else {
        StageRole::Purpur
      };
      cells.put(u, f, v, ground);
      if storey == STOREYS {
        continue;
      }
      cells.fill(u..=u, f + 1..=f + 7, v..=v, StageRole::Air);
      if is_bed {
        plant(cells, storey, u, v);
      } else if !inner && in_eight(u, v, r, SLANT) {
        parapet(cells, storey, u, v);
      }
    }
  }
}

/// What grows in the bed at (`u`, `v`): a tree of two to four cells with a
/// flower on it, a flower alone, or nothing. The odd rows stay free, so that
/// nobody is shut in between two trees.
fn plant(cells: &mut StageCells, storey: i32, u: i32, v: i32) {
  if u % 2 != 0 || v % 2 != 0 {
    return;
  }
  let f = floor_of(storey);
  let draw = mix(&[u, v, storey]);
  let [trees, flowers] = PLANTED;
  if draw < trees {
    let high = 2 + draw % 3;
    cells.fill(u..=u, f + 1..=f + high, v..=v, StageRole::Chorus);
    cells.put(u, f + high + 1, v, StageRole::Flower);
  } else if draw < flowers {
    cells.put(u, f + 1, v, StageRole::Flower);
  }
}

/// The edge of a storey at (`u`, `v`): a post at each corner, at both sides
/// of each gap and in the middle of the slanting sides, and between them a
/// low rail and the beam under the next floor.
fn parapet(cells: &mut StageCells, storey: i32, u: i32, v: i32) {
  let (f, r) = (floor_of(storey), side_of(storey));
  let is_post = if u.abs().max(v.abs()) == r {
    let t = if u.abs() == r { v.abs() } else { u.abs() };
    t == 2 || t == SLANT - r
  } else {
    (u.abs() - v.abs()).abs() == 1
  };
  if is_post {
    cells.fill(u..=u, f + 1..=f + 7, v..=v, StageRole::Pillar);
  } else {
    cells.put(u, f + 1, v, StageRole::Rail);
    cells.put(u, f + 7, v, StageRole::Purpur);
  }
}

/// The lamps in the floor of a storey, and the gap in its parapet.
fn lights_and_gap(cells: &mut StageCells, storey: i32) {
  let (f, r) = (floor_of(storey), side_of(storey));
  for a in [-1, 1] {
    for (u, v) in [(4 * a, 4), (4 * a, -4), (0, 9 * a), (9 * a, 0)] {
      cells.put(u, f, v, StageRole::Froglight);
    }
  }
  for t in -1..=1 {
    for h in f + 1..=f + 6 {
      cells.sput(storey + 2, t, h, r, StageRole::Air);
    }
  }
}

/// What those who planted have left on a storey, in a row before the bed
/// that is opposite to the head of its stair.
fn tend(cells: &mut StageCells, storey: i32) {
  let row = if storey == STOREYS - 1 {
    RULE
  } else {
    TENDED[(storey % 4) as usize]
  };
  for (t, sign) in (-3..).zip(row.chars()) {
    for (up, &role) in (1..).zip(StageRole::of_sign(sign)) {
      cells.sput(storey + 1, t, floor_of(storey) + up, 7, role);
    }
  }
}

/// The four leaves of stone that grow out of the slanting sides and bend
/// outward under the crown, each with a rod on its tip.
fn leaves(cells: &mut StageCells) {
  let (first, reach) = LEAF;
  let tip = reach[reach.len() - 1];
  for a in [-1, 1] {
    for b in [-1, 1] {
      for (h, c) in (first..).zip(reach) {
        for u in c - 1..=c {
          for v in c - 1..=c {
            if u + v > SLANT {
              cells.put(a * u, h, b * v, StageRole::Purpur);
            }
          }
        }
      }
      let top = first + reach.len() as i32;
      cells.put(a * tip, top, b * tip, StageRole::Rod);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stage_cells::side;
  use crate::stage_proof::{port_hash, roles_of};

  #[test]
  fn r643_the_garden_is_that_of_the_program() {
    let cells = garden();
    assert_eq!(
      roles_of(&cells),
      "barrel 9 bricks 5054 brittle 25 candle 3 chair 12 chorus 981 \
       crate 9 end_stone 1769 flower 472 froglight 96 glass 10 lamp 56 \
       lectern 1 obsidian 245 pillar 2362 pot 10 purpur 2706 rail 741 \
       rod 6 table 5 up_e 72 up_n 116 up_s 72 up_w 88"
    );
    assert_eq!(port_hash(&cells, 0), "aea46bdaf8127068");
  }

  #[test]
  fn r643_the_rule_of_the_house_lies_on_the_last_storey_of_the_garden() {
    let cells = garden();
    let [([u, h, v], stock)] = STOCKS else {
      panic!("the Garden holds one stock");
    };
    assert_eq!(*stock, ShipStock::HouseRule);
    assert_eq!(*h, floor_of(11) + 1);
    assert_eq!(cells.at(*u, *h, *v), Some(StageRole::Lectern));
  }

  #[test]
  fn r643_all_that_grows_in_the_garden_stands_on_end_stone() {
    let cells = garden();
    for ([u, h, v], role) in cells.iter() {
      if !matches!(role, StageRole::Chorus | StageRole::Flower) {
        continue;
      }
      let below = cells.at(u, h - 1, v);
      let holds =
        matches!(below, Some(StageRole::Chorus | StageRole::EndStone));
      assert!(holds, "{role:?} at {u} {h} {v} stands on {below:?}");
    }
  }

  #[test]
  fn r643_every_corner_of_the_garden_has_a_post_and_every_gap_is_open() {
    let cells = garden();
    for storey in 0..STOREYS {
      let (f, r) = (floor_of(storey), side_of(storey));
      for a in [-1, 1] {
        for b in [-1, 1] {
          let along = SLANT - r;
          for (u, v) in [(a * r, b * along), (b * along, a * r)] {
            for h in f + 1..=f + 7 {
              let role = cells.at(u, h, v);
              assert_eq!(role, Some(StageRole::Pillar), "{u} {h} {v}");
            }
          }
        }
      }
      for t in -1..=1 {
        for h in f + 1..=f + 6 {
          let (u, v) = side(storey + 2, t, r);
          assert_eq!(cells.at(u, h, v), Some(StageRole::Air), "{storey}");
        }
      }
    }
  }
}
