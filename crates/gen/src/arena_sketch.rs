//! ArenaSketch: the floor plan of one arena interior, drawn in the
//! arena's own coordinates and checked before it is built (design 9.3,
//! R541).
//!
//! The sketch is 21 cells long (`a`, from one gate to the other) and 15
//! wide (`b`). The gates stand in the middle of the two short ends, at
//! `b` 6 to 8. Every sketch keeps four things free, and `finish` refuses
//! one that does not:
//!
//! * the ring of the outermost cells, where the walls' pilasters stand;
//! * the lane, `b` 7 from end to end: a flat dry walk from gate to gate,
//!   which the route of the stronghold (design 8.3, T4) needs;
//! * the clear zone of each gate, 4 cells deep and 7 wide;
//! * a dry kerb round every liquid, so that a source cannot flow.
//!
//! A creature cannot jump: a full block stops it, and a step of one cell
//! up needs a ramp it meets from its low side. The player may jump one
//! cell. `finish` proves, for both walks and from both gates, that every
//! defender place can be reached.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::VecDeque;

use crate::point_kind::ARENA_PLACE_SLOTS;
use crate::sketch_cell::SketchCell;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells along the long side, gate to gate (design 8.2: 21).
pub(crate) const LONG: i32 = 21;

/// The cells across (design 8.2: 15).
pub(crate) const WIDE: i32 = 15;

/// The `b` of the lane and of the gates' middle.
pub(crate) const LANE: i32 = 7;

/// The `b` range of a gate's clear zone, inclusive.
const ZONE_B: (i32, i32) = (4, 10);

/// The cells of the clear zone along `a`, counted from each end.
const ZONE_DEPTH: i32 = 3;

/// Mirrors a drawn piece along `a`.
pub(crate) const MIRROR_A: u8 = 1;

/// Mirrors a drawn piece across `b`.
pub(crate) const MIRROR_B: u8 = 2;

/// Mirrors a drawn piece both ways.
pub(crate) const MIRROR_AB: u8 = 3;

/// The fewest places a sketch gives its arena.
const MIN_PLACES: usize = 6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The floor plan of one arena interior (R541).
#[derive(Clone, Debug)]
pub(crate) struct ArenaSketch {
  /// The cells, `a` fastest.
  cells: Vec<SketchCell>,
  /// The defender places as `(a, b, dy)`: `dy` is 0 for a place on the
  /// floor or in water, 1 for a place on top of a one-cell ledge.
  places: Vec<(i32, i32, u8)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArenaSketch {
  /// An empty sketch: open floor everywhere, no places.
  pub(crate) fn new() -> ArenaSketch {
    ArenaSketch {
      cells: vec![SketchCell::Free; (LONG * WIDE) as usize],
      places: Vec::new(),
    }
  }

  /// The table index of `(a, b)`.
  ///
  /// # Panics
  ///
  /// When the cell lies outside the sketch.
  fn index(a: i32, b: i32) -> usize {
    assert!(
      (0..LONG).contains(&a) && (0..WIDE).contains(&b),
      "the sketch has no cell ({a}, {b})"
    );
    (b * LONG + a) as usize
  }

  /// The cell at `(a, b)`.
  pub(crate) fn cell(&self, a: i32, b: i32) -> SketchCell {
    self.cells[ArenaSketch::index(a, b)]
  }

  /// The defender places as `(a, b, dy)`.
  pub(crate) fn places(&self) -> &[(i32, i32, u8)] {
    &self.places
  }

  /// The images of the cell `(a, b)` under the mirrors `sym`, with
  /// whether `a` and `b` were flipped.
  fn images(a: i32, b: i32, sym: u8) -> Vec<(i32, i32, bool, bool)> {
    let mut out = vec![(a, b, false, false)];
    if sym & MIRROR_A != 0 {
      out.push((LONG - 1 - a, b, true, false));
    }
    if sym & MIRROR_B != 0 {
      let n = out.len();
      for i in 0..n {
        let (x, y, fa, _) = out[i];
        out.push((x, WIDE - 1 - y, fa, true));
      }
    }
    out
  }

  /// Puts `cell` at `(a, b)` and at its mirror images. A ramp's way
  /// down is flipped with the mirror that flips its axis.
  pub(crate) fn put(
    &mut self,
    (a, b): (i32, i32),
    cell: SketchCell,
    sym: u8,
  ) {
    for (x, y, fa, fb) in ArenaSketch::images(a, b, sym) {
      let placed = match cell {
        SketchCell::Ramp { da, db } => SketchCell::Ramp {
          da: if fa { -da } else { da },
          db: if fb { -db } else { db },
        },
        other => other,
      };
      let at = ArenaSketch::index(x, y);
      self.cells[at] = placed;
    }
  }

  /// Fills the rectangle `a0..=a1` by `b0..=b1` with `cell`, and its
  /// mirror images.
  pub(crate) fn fill(
    &mut self,
    (a0, a1): (i32, i32),
    (b0, b1): (i32, i32),
    cell: SketchCell,
    sym: u8,
  ) {
    for a in a0..=a1 {
      for b in b0..=b1 {
        self.put((a, b), cell, sym);
      }
    }
  }

  /// A solid block `h` high over the rectangle.
  pub(crate) fn solid(
    &mut self,
    a: (i32, i32),
    b: (i32, i32),
    (h, tone): (u8, u8),
    sym: u8,
  ) {
    self.fill(a, b, SketchCell::Solid { h, tone }, sym);
  }

  /// A basin: a kerb of tone 0 round the rectangle, 1 high, and
  /// `liquid` inside it.
  pub(crate) fn basin(
    &mut self,
    (a0, a1): (i32, i32),
    (b0, b1): (i32, i32),
    liquid: SketchCell,
    sym: u8,
  ) {
    assert!(liquid.is_liquid(), "a basin holds a liquid");
    self.solid((a0, a1), (b0, b1), (1, 0), sym);
    self.fill((a0 + 1, a1 - 1), (b0 + 1, b1 - 1), liquid, sym);
  }

  /// A hollow box of walls, `h` high, with one cell of its ring left
  /// open.
  pub(crate) fn hollow(
    &mut self,
    (a0, a1): (i32, i32),
    (b0, b1): (i32, i32),
    (h, tone): (u8, u8),
    open: (i32, i32),
    sym: u8,
  ) {
    for a in a0..=a1 {
      for b in b0..=b1 {
        let ring = a == a0 || a == a1 || b == b0 || b == b1;
        if ring && (a, b) != open {
          self.put((a, b), SketchCell::Solid { h, tone }, sym);
        }
      }
    }
  }

  /// A ramp at `(a, b)` whose low side lies `(da, db)` away.
  pub(crate) fn ramp(
    &mut self,
    at: (i32, i32),
    (da, db): (i8, i8),
    sym: u8,
  ) {
    self.put(at, SketchCell::Ramp { da, db }, sym);
  }

  /// A crossing of a one-cell kerb: two ramps back to back, one on the
  /// kerb cell `(a, kerb)` with its low side away from the basin, and
  /// one on the basin cell `(a, basin)` beside it with its low side
  /// toward the basin, so that a creature goes over either way.
  pub(crate) fn crossing(
    &mut self,
    a: i32,
    (kerb, basin): (i32, i32),
    sym: u8,
  ) {
    let out: i8 = if kerb > basin { 1 } else { -1 };
    self.ramp((a, kerb), (0, out), sym);
    self.ramp((a, basin), (0, -out), sym);
  }

  /// A defender place at `(a, b)` and at its mirror images.
  pub(crate) fn place(&mut self, (a, b): (i32, i32), dy: u8, sym: u8) {
    for (x, y, _, _) in ArenaSketch::images(a, b, sym) {
      if !self.places.contains(&(x, y, dy)) {
        self.places.push((x, y, dy));
      }
    }
  }

  /// Whether `(a, b)` lies in the clear zone of a gate.
  fn in_zone(a: i32, b: i32) -> bool {
    (a <= ZONE_DEPTH || a >= LONG - 1 - ZONE_DEPTH)
      && (ZONE_B.0..=ZONE_B.1).contains(&b)
  }

  /// The level on which a body stands in `(a, b)`: 0 on the floor or in
  /// water, 1 on a ledge or a ramp, `None` where it cannot stand.
  fn level(&self, a: i32, b: i32) -> Option<u8> {
    match self.cell(a, b) {
      SketchCell::Free | SketchCell::Water => Some(0),
      SketchCell::Solid { h: 1, .. } | SketchCell::Ramp { .. } => Some(1),
      SketchCell::Solid { .. } | SketchCell::Lava => None,
    }
  }

  /// The cells a walker reaches from `from`: a creature that cannot jump
  /// (`jump` false) climbs one cell only by a ramp met from its low
  /// side; the player (`jump` true) also hops onto a ledge. Any step down
  /// is free. Returns a table over the sketch.
  pub(crate) fn reach(&self, from: (i32, i32), jump: bool) -> Vec<bool> {
    let mut seen = vec![false; self.cells.len()];
    seen[ArenaSketch::index(from.0, from.1)] = true;
    let mut queue = VecDeque::from([from]);
    while let Some((a, b)) = queue.pop_front() {
      let here = self.level(a, b).expect("a walker stands on a cell");
      for (da, db) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        let (x, y) = (a + da, b + db);
        if !(0..LONG).contains(&x) || !(0..WIDE).contains(&y) {
          continue;
        }
        let Some(there) = self.level(x, y) else {
          continue;
        };
        let climbs = there > here;
        let ok = !climbs
          || match self.cell(x, y) {
            SketchCell::Ramp { da: ra, db: rb } => {
              jump || (x + i32::from(ra), y + i32::from(rb)) == (a, b)
            }
            _ => jump,
          };
        let at = ArenaSketch::index(x, y);
        if ok && !seen[at] {
          seen[at] = true;
          queue.push_back((x, y));
        }
      }
    }
    seen
  }

  /// Checks the sketch against the rules of its module and returns it.
  ///
  /// # Panics
  ///
  /// When a rule is broken, with the cell and the rule named.
  pub(crate) fn finish(self) -> ArenaSketch {
    for a in 0..LONG {
      for b in 0..WIDE {
        let free = self.cell(a, b) == SketchCell::Free;
        let ring = a == 0 || a == LONG - 1 || b == 0 || b == WIDE - 1;
        assert!(!ring || free, "the ring is not free at ({a}, {b})");
        assert!(
          b != LANE || free,
          "the lane is blocked at ({a}, {b}): {:?}",
          self.cell(a, b)
        );
        assert!(
          !ArenaSketch::in_zone(a, b) || free,
          "a gate's clear zone is blocked at ({a}, {b})"
        );
        let cell = self.cell(a, b);
        if cell.is_liquid() {
          for (da, db) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = self.cell(a + da, b + db);
            assert!(
              next == cell
                || matches!(
                  next,
                  SketchCell::Solid { .. } | SketchCell::Ramp { .. }
                ),
              "{cell:?} at ({a}, {b}) would flow into {next:?}"
            );
          }
        }
      }
    }
    let most = usize::from(ARENA_PLACE_SLOTS);
    assert!(
      (MIN_PLACES..=most).contains(&self.places.len()),
      "an arena sketch has {} places",
      self.places.len()
    );
    for &(a, b, dy) in &self.places {
      let ok = matches!(
        (self.cell(a, b), dy),
        (SketchCell::Free | SketchCell::Water, 0)
          | (SketchCell::Solid { h: 1, .. }, 1)
      );
      assert!(ok, "no place can stand at ({a}, {b}, {dy})");
      assert!(
        !ArenaSketch::in_zone(a, b),
        "a place lies in a gate's zone at ({a}, {b})"
      );
    }
    for entry in [(0, LANE), (LONG - 1, LANE)] {
      for jump in [false, true] {
        let seen = self.reach(entry, jump);
        for &(a, b, _) in &self.places {
          assert!(
            seen[ArenaSketch::index(a, b)],
            "place ({a}, {b}) is out of reach from {entry:?}, jump {jump}"
          );
        }
      }
    }
    self
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{ArenaSketch, LANE, LONG, MIRROR_AB};
  use crate::sketch_cell::SketchCell;

  /// A sketch with a few places on open floor.
  fn open() -> ArenaSketch {
    let mut s = ArenaSketch::new();
    s.place((8, 3), 0, MIRROR_AB);
    s.place((10, 5), 0, MIRROR_AB);
    s
  }

  #[test]
  fn r541_an_open_sketch_is_whole() {
    let s = open().finish();
    assert_eq!(s.places().len(), 6);
  }

  #[test]
  #[should_panic(expected = "the lane is blocked")]
  fn r541_a_block_on_the_lane_is_refused() {
    let mut s = open();
    s.solid((9, 9), (7, 7), (2, 0), 0);
    s.finish();
  }

  #[test]
  #[should_panic(expected = "clear zone")]
  fn r541_a_block_in_a_gates_zone_is_refused() {
    let mut s = open();
    s.solid((2, 2), (5, 5), (2, 0), 0);
    s.finish();
  }

  #[test]
  #[should_panic(expected = "would flow")]
  fn r541_a_liquid_beside_open_floor_is_refused() {
    let mut s = open();
    s.put((10, 2), SketchCell::Water, 0);
    s.finish();
  }

  #[test]
  #[should_panic(expected = "out of reach")]
  fn r541_a_ledge_with_no_ramp_is_out_of_reach_of_a_creature() {
    let mut s = open();
    s.solid((6, 7), (1, 2), (1, 0), 0);
    s.place((7, 2), 1, 0);
    s.finish();
  }

  #[test]
  fn r541_a_ramp_lets_a_creature_climb_and_a_player_hop() {
    let mut s = open();
    s.solid((6, 7), (1, 2), (1, 0), 0);
    s.place((7, 2), 1, 0);
    // Without a ramp the creature's walk fails, the player's succeeds.
    let seen = s.reach((0, LANE), true);
    assert!(seen[ArenaSketch::index(7, 2)]);
    let seen = s.reach((0, LANE), false);
    assert!(!seen[ArenaSketch::index(7, 2)]);
    s.ramp((5, 2), (-1, 0), 0);
    let s = s.finish();
    assert!(s.reach((LONG - 1, LANE), false)[ArenaSketch::index(7, 2)]);
  }

  #[test]
  fn r541_a_mirror_flips_the_way_down_of_a_ramp() {
    let mut s = ArenaSketch::new();
    s.ramp((5, 2), (-1, 0), MIRROR_AB);
    assert_eq!(s.cell(15, 2), SketchCell::Ramp { da: 1, db: 0 });
    assert_eq!(s.cell(5, 12), SketchCell::Ramp { da: -1, db: 0 });
    assert_eq!(s.cell(15, 12), SketchCell::Ramp { da: 1, db: 0 });
  }
}
