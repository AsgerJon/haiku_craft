//! Frontier: the places that a search has found, and those that it has still
//! to look at (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use haiku_core::BlockPos;

use crate::route::Route;
use crate::route_step::RouteStep;
use crate::stand::Stand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The growing edge of a search over places. It hands them out in the order
/// of the cost so far plus the least cost that is left. Equal ones are
/// settled by what is left and by the order in which they were found, so a
/// search goes the same way in every run.
pub(crate) struct Frontier {
  /// Each found place with the index of the one before it, and its cost.
  found: Vec<(Stand, Option<usize>, u32)>,
  /// The index of the cheapest place in each cell.
  best: HashMap<BlockPos, usize>,
  /// Those to look at: the cost of a whole way through each, the part of it
  /// that is left, and the index.
  open: BinaryHeap<Reverse<(u32, u32, usize)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Frontier {
  /// The edge of a search that begins at `from`, from where at least the
  /// cost `left` is to go. The start has the index 0.
  pub(crate) fn begin(from: Stand, left: u32) -> Frontier {
    Frontier {
      found: vec![(from, None, 0)],
      best: HashMap::from([(from.cell, 0)]),
      open: BinaryHeap::from([Reverse((left, left, 0))]),
    }
  }

  /// The next place to look at and its index, `None` when every one was
  /// looked at. One to which a cheaper way was found later is passed over.
  pub(crate) fn take_next(&mut self) -> Option<(usize, Stand)> {
    loop {
      let Reverse((_, _, index)) = self.open.pop()?;
      let (stand, _, _) = self.found[index];
      if self.best.get(&stand.cell) == Some(&index) {
        return Some((index, stand));
      }
    }
  }

  /// Notes the place to which `step` leads out of the one with the index
  /// `from`, when no way as cheap is known to it. `least` tells the cost
  /// that is left from a cell at least.
  pub(crate) fn grow(
    &mut self,
    from: usize,
    step: &RouteStep,
    least: impl Fn(BlockPos) -> u32,
  ) {
    let cost = self.found[from].2 + step.cost;
    let cell = step.to.cell;
    let known = self.best.get(&cell).map(|&old| self.found[old].2);
    if known.is_some_and(|old| old <= cost) {
      return;
    }
    let next = self.found.len();
    self.found.push((step.to, Some(from), cost));
    self.best.insert(cell, next);
    let left = least(cell);
    self.open.push(Reverse((cost + left, left, next)));
  }

  /// The way from the start to the place with the index `end`.
  pub(crate) fn route(&self, end: usize) -> Route {
    let mut stands = Vec::new();
    let mut at = Some(end);
    while let Some(index) = at {
      let (stand, before, _) = self.found[index];
      stands.push(stand);
      at = before;
    }
    stands.reverse();
    Route::along(stands)
  }

  /// Every cell that it has found, in no order.
  pub(crate) fn into_cells(self) -> Vec<BlockPos> {
    self.best.into_keys().collect()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::nav_block::PX;

  /// A step with the cost `cost` to the floor cell (`x`, 64, 0).
  fn step(x: i32, cost: u32) -> RouteStep {
    RouteStep {
      to: Stand::ground(x, 64 * PX, 0),
      cost,
      door: None,
      one_way: false,
    }
  }

  #[test]
  fn r577_the_cheapest_place_comes_first_and_each_of_them_once() {
    let mut frontier = Frontier::begin(step(0, 0).to, 0);
    let (start, _) = frontier.take_next().expect("the start");
    frontier.grow(start, &step(1, 30), |_| 0);
    frontier.grow(start, &step(2, 10), |_| 0);
    frontier.grow(start, &step(3, 10), |_| 0);
    let mut cells = Vec::new();
    while let Some((index, stand)) = frontier.take_next() {
      cells.push(stand.cell.x);
      if stand.cell.x == 2 {
        // A cheaper way to the first one, and one that is no better.
        frontier.grow(index, &step(1, 10), |_| 0);
        frontier.grow(index, &step(3, 10), |_| 0);
      }
    }
    assert_eq!(cells, [2, 3, 1]);
    let end = frontier.best[&BlockPos::new(1, 64, 0)];
    assert_eq!(frontier.route(end).length(), 2, "over the second one");
    assert_eq!(frontier.into_cells().len(), 4);
  }
}
