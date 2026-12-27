//! Route: the way of a walker, column by column (R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::aim::Aim;
use crate::nav_view::NavView;
use crate::stand::Stand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Half a cell: how far from the middle of a cell, along the way it goes
/// on, a body may be to pass on.
const HALF_CELL: f64 = 0.5;

/// How far a body may be from the line on which it goes on. A body 0.6 wide
/// has this much room on both sides in its cell.
const TURN: f64 = 0.2;

/// How far it may be from that line when a panel narrows the way.
const NARROW: f64 = 0.08;

/// How far the line of a way is shifted from the middle of the cells by a
/// panel at its side, such as an open door 3 pixels thick. A body 0.6 wide
/// then has the same room on both sides.
const PANEL_SHIFT: f64 = 3.0 / 32.0;

/// How far over the bottom of its cell a body holds on to a rung, in blocks
/// (own value; R577). A hair below it the ladder of the lowest rung would be
/// out of its reach.
const HANG: f64 = 0.1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A chain of stands, each a step from the one before it, and how far the
/// walker is. The first is where it stood when the route was found.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Route {
  /// The stands, from the start to the goal.
  stands: Vec<Stand>,
  /// The index of the stand the walker heads for.
  next: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Route {
  /// The route along `stands`, whose first is the start.
  pub(crate) fn along(stands: Vec<Stand>) -> Route {
    Route { stands, next: 0 }
  }

  /// The number of cells from the start to the end, which is the length of
  /// a route (villager document, 16.1; R577).
  ///
  /// # Panics
  ///
  /// When it is the empty route of a walk that has none.
  pub(crate) fn length(&self) -> usize {
    let cells = self.stands.len();
    cells.checked_sub(1).expect("a route has a start")
  }

  /// The number of steps after the one under way (R577).
  pub(crate) fn left(&self) -> usize {
    self.stands.len().saturating_sub(self.next + 1)
  }

  /// Whether it begins at the place `from` (R577).
  pub(crate) fn begins_at(&self, from: Stand) -> bool {
    self.stands.first() == Some(&from)
  }

  /// The place where it ends, `None` for a walk that has no route (R577).
  pub(crate) fn end(&self) -> Option<Stand> {
    self.stands.last().copied()
  }

  /// The next `most` places on the way, from the one that the walker heads
  /// for now (R577).
  pub(crate) fn ahead(&self, most: usize) -> &[Stand] {
    let from = self.next.min(self.stands.len());
    let to = (from + most).min(self.stands.len());
    &self.stands[from..to]
  }

  /// All of its steps, each from one place to the next (R577).
  pub(crate) fn steps(&self) -> impl Iterator<Item = (Stand, Stand)> + '_ {
    self.stands.windows(2).map(|pair| (pair[0], pair[1]))
  }

  /// The step under way: the stand it leaves and the one it goes to. `None`
  /// before the first step and after the last.
  pub(crate) fn step(&self) -> Option<(Stand, Stand)> {
    let from = self.next.checked_sub(1)?;
    Some((*self.stands.get(from)?, *self.stands.get(self.next)?))
  }

  /// Goes on to the next stand.
  pub(crate) fn advance(&mut self) {
    self.next += 1;
  }

  /// Where the body heads now, or `None` at the end of the route.
  ///
  /// It comes to the middle of each column, on the line that the step after
  /// it follows. On a straight way it passes on as soon as it enters the
  /// column, so it does not slow down. On a ladder it keeps clear of the
  /// panel, and a little over the foot of the rung (R577).
  pub(crate) fn aim(&self, view: &NavView<'_>) -> Option<Aim> {
    let to = *self.stands.get(self.next)?;
    let before = self.next.checked_sub(1).map(|i| self.stands[i]);
    let after = self.stands.get(self.next + 1).copied();
    let upright = [before, after]
      .into_iter()
      .flatten()
      .any(|other| in_one_column(other, to));
    if to.clings || upright {
      let block = view.block(to.cell);
      let shift = |low: usize, high: usize| {
        away_from(block.blocks_side(low), block.blocks_side(high))
      };
      let lift = if to.clings { HANG } else { 0.0 };
      return Some(Aim {
        at: to.feet() + Vec3::new(shift(3, 1), lift, shift(0, 2)),
        slack: (TURN, TURN),
        clings: to.clings,
      });
    }
    let mut at = to.feet();
    let mut slack = (TURN, TURN);
    if let Some((from, _)) = self.step() {
      let shift = lane(view, from, to);
      if runs_along_x(from, to) {
        at.z += shift;
      } else {
        at.x += shift;
      }
    }
    if let Some(&after) = self.stands.get(self.next + 1) {
      let shift = lane(view, to, after);
      let side = if shift == 0.0 { TURN } else { NARROW };
      let middle = to.feet();
      if runs_along_x(to, after) {
        at.z = middle.z + shift;
        slack = (HALF_CELL, side);
      } else {
        at.x = middle.x + shift;
        slack = (side, HALF_CELL);
      }
    }
    Some(Aim {
      at,
      slack,
      clings: false,
    })
  }
}

/// Whether `a` and `b` lie over each other, as two rungs do (R577).
pub(crate) fn in_one_column(a: Stand, b: Stand) -> bool {
  (a.cell.x, a.cell.z) == (b.cell.x, b.cell.z)
}

/// Whether the step from `a` to `b` goes east or west.
fn runs_along_x(a: Stand, b: Stand) -> bool {
  a.cell.x != b.cell.x
}

/// How far the line of the step from `a` to `b` is shifted from the middle
/// of the cells, toward the larger x or z, by the panels at its sides.
fn lane(view: &NavView<'_>, a: Stand, b: Stand) -> f64 {
  // North and south of a way along x, west and east of one along z.
  let (low, high) = if runs_along_x(a, b) { (0, 2) } else { (3, 1) };
  let blocks = [view.block(a.cell), view.block(b.cell)];
  let low = blocks.iter().any(|block| block.blocks_side(low));
  let high = blocks.iter().any(|block| block.blocks_side(high));
  away_from(low, high)
}

/// The shift from the middle of a cell by a panel at its `low` side, its
/// `high` side, or none.
fn away_from(low: bool, high: bool) -> f64 {
  match (low, high) {
    (true, false) => PANEL_SHIFT,
    (false, true) => -PANEL_SHIFT,
    _ => 0.0,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nav_block::PX;
  use crate::stand::tests::{put_state, room};
  use haiku_content::{BlockKind, Content, PropertyKey};

  /// The route over the stone floor of the test room through `columns`.
  fn over(columns: &[(i32, i32)]) -> Route {
    let floor = 64 * PX;
    let stands = columns.iter().map(|&(x, z)| Stand::ground(x, floor, z));
    Route::along(stands.collect())
  }

  #[test]
  fn r574_a_walker_passes_on_in_a_row_and_stops_at_a_corner() {
    let w = room();
    let view = NavView::new(&w);
    let mut route = over(&[(2, 2), (3, 2), (4, 2), (4, 3)]);
    assert_eq!(route.step(), None, "it begins in its own column");
    let first = route.aim(&view).expect("the start");
    assert_eq!(first.at, Vec3::new(2.5, 64.0, 2.5));
    assert_eq!(first.slack, (HALF_CELL, TURN), "the way leads east");
    route.advance();
    let row = route.aim(&view).expect("the second column");
    assert_eq!(row.slack, (HALF_CELL, TURN), "and on in the same line");
    route.advance();
    let corner = route.aim(&view).expect("the corner");
    assert_eq!(corner.at, Vec3::new(4.5, 64.0, 2.5));
    assert_eq!(corner.slack, (TURN, HALF_CELL), "it has to turn here");
    route.advance();
    assert_eq!(route.length(), 3, "however far it has come");
    let end = route.aim(&view).expect("the goal");
    assert_eq!(end.slack, (TURN, TURN));
    assert!(route.step().is_some());
    route.advance();
    assert_eq!(route.aim(&view), None);
    assert_eq!(route.step(), None);
  }

  #[test]
  fn r577_a_way_up_a_ladder_keeps_clear_of_its_panel() {
    // The ladder hangs at the south side of its cells. The way goes up two
    // rungs and off to the west.
    let mut w = room();
    let blocks = &Content::get().blocks;
    let ladder = blocks.with_value(
      blocks.default_state(BlockKind::Ladder),
      PropertyKey::HorizontalFacing,
      0,
    );
    for y in [64, 65] {
      put_state(&mut w, (4, y, 2), ladder);
    }
    let view = NavView::new(&w);
    let rung = |y: i32| {
      let cell = haiku_core::BlockPos::new(4, y, 2);
      Stand::rung(&view, cell).expect("a ladder")
    };
    let floor = Stand::ground(3, 66 * PX, 2);
    let stands = vec![rung(64), rung(65), floor];
    let mut route = Route::along(stands.clone());
    assert!(route.begins_at(stands[0]) && !route.begins_at(floor));
    assert_eq!((route.end(), route.left()), (Some(floor), 2));
    let foot = route.aim(&view).expect("the foot");
    assert_eq!(foot.at, Vec3::new(4.5, 64.0, 2.5 - PANEL_SHIFT));
    assert_eq!((foot.slack, foot.clings), ((TURN, TURN), false));
    route.advance();
    let up = route.aim(&view).expect("the rung");
    assert_eq!(up.at, Vec3::new(4.5, 65.0 + HANG, 2.5 - PANEL_SHIFT));
    assert!(up.clings);
    assert_eq!(route.ahead(8), &stands[1..]);
    route.advance();
    let off = route.aim(&view).expect("the floor");
    assert_eq!(off.at, Vec3::new(3.5, 66.0, 2.5 - PANEL_SHIFT));
    assert!(!off.clings);
    assert_eq!((route.left(), route.ahead(1)), (0, &stands[2..]));
    assert_eq!(route.steps().count(), 2);
    route.advance();
    assert!(route.ahead(8).is_empty());
    assert_eq!((route.left(), Route::default().end()), (0, None));
  }

  #[test]
  fn r574_a_panel_beside_the_way_shifts_its_line() {
    // A ladder that faces north hangs at the south side of its cell.
    let mut w = room();
    let blocks = &Content::get().blocks;
    let ladder = blocks.with_value(
      blocks.default_state(BlockKind::Ladder),
      PropertyKey::HorizontalFacing,
      0,
    );
    put_state(&mut w, (4, 64, 2), ladder);
    let view = NavView::new(&w);
    let mut route = over(&[(2, 2), (3, 2), (4, 2), (5, 2), (6, 2)]);
    let line = |route: &Route| {
      let aim = route.aim(&view).expect("on the way");
      (aim.at.z, aim.slack.1)
    };
    assert_eq!(line(&route), (2.5, TURN));
    route.advance();
    let shifted = (2.5 - PANEL_SHIFT, NARROW);
    assert_eq!(line(&route), shifted, "in line before it comes to it");
    route.advance();
    assert_eq!(line(&route), shifted);
    route.advance();
    assert_eq!(line(&route), (2.5, TURN), "and back after it");
  }
}
