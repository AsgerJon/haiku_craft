//! Lattice: rooms joined by corridors on a small grid, grown from a seed
//! (R355). Mineshafts (Spec 3.13, L1354) and strongholds (Spec 3.12,
//! L1344) plan their pieces on it.
//!
//! The grid has 5 by 5 room sites, `PITCH` blocks apart. A room is 5 by 5
//! blocks and the gap between two rooms is 3 blocks, so a corridor
//! joins them. APPROX: the spec names the pieces and their weights but
//! not a grid, so the grid is ours, and the growth is a random tree of
//! rooms, not the spec's random walk of pieces (gap: stairs are not
//! built, and the depth of a stronghold is not counted in pieces).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Room sites along each side of the grid (R355).
pub(crate) const SIDE: usize = 5;

/// The index of the centre site, which every plan starts from (R355).
pub(crate) const CENTRE: usize = 2;

/// Blocks between the centres of two neighbouring sites (R355).
///
/// APPROX: the pitch is ours. A room of 5 blocks and a corridor of 3 or
/// of 5 blocks fit in it.
pub(crate) const PITCH: i32 = 8;

/// The block x or z of the centre of site 0 (R355).
///
/// Site `i` has its centre at `FIRST_CENTRE + PITCH * i`, so the outer
/// sites keep 3 blocks of wall to the footprint's edge.
pub(crate) const FIRST_CENTRE: i32 = 5;

/// The most attempts a growth makes before it stops (R355).
///
/// Growth stops early when no site is left that a room may join, so this
/// bound only guards against a loop that finds no site.
const TRIES: u32 = 4_000;

/// The steps from a site to its east, west, south and north neighbours.
const STEPS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A plan of rooms and the corridors that join them (R355).
///
/// Sites are indexed by `[i][j]`, where `i` runs along x and `j` along z.
/// Every open site is joined to exactly one earlier site, so the links
/// form a tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lattice {
  /// Whether each site holds a room.
  open: [[bool; SIDE]; SIDE],
  /// The number of corridors from the centre to each room.
  depth: [[u8; SIDE]; SIDE],
  /// Whether a corridor joins site `[i][j]` to `[i + 1][j]`.
  east: [[bool; SIDE]; SIDE],
  /// Whether a corridor joins site `[i][j]` to `[i][j + 1]`.
  south: [[bool; SIDE]; SIDE],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Lattice {
  /// A plan of `rooms` rooms, grown from `rng` (R355).
  ///
  /// The plan starts with the centre site. Each step picks a room at
  /// random and joins one of its free neighbours with a corridor, while
  /// the new room would be no deeper than `max_depth` corridors from the
  /// centre.
  ///
  /// # Panics
  ///
  /// When `rooms` is 0 or more than the grid holds.
  pub(crate) fn grow(rng: &mut Rng, rooms: u32, max_depth: u8) -> Lattice {
    let sites = u32::try_from(SIDE * SIDE).expect("the grid fits u32");
    assert!(
      (1..=sites).contains(&rooms),
      "a plan holds 1 to {sites} rooms"
    );
    let mut lattice = Lattice {
      open: [[false; SIDE]; SIDE],
      depth: [[0; SIDE]; SIDE],
      east: [[false; SIDE]; SIDE],
      south: [[false; SIDE]; SIDE],
    };
    lattice.open[CENTRE][CENTRE] = true;
    let mut count = 1;
    let mut tries = 0;
    while count < rooms && tries < TRIES {
      tries += 1;
      let open = lattice.rooms();
      let len = u32::try_from(open.len()).expect("the rooms fit u32");
      let (i, j) = open[rng.below(len) as usize];
      let (di, dj) = STEPS[rng.below(4) as usize];
      let Some((ni, nj)) = neighbour(i, j, di, dj) else {
        continue;
      };
      if lattice.open[ni][nj] || lattice.depth[i][j] >= max_depth {
        continue;
      }
      lattice.open[ni][nj] = true;
      lattice.depth[ni][nj] = lattice.depth[i][j] + 1;
      lattice.join(i, j, ni, nj);
      count += 1;
    }
    lattice
  }

  /// The centre of site `i`, `j` on the x and z axes, in blocks from the
  /// footprint's corner (R355).
  pub(crate) fn centre(i: usize, j: usize) -> (i32, i32) {
    let at = |k: usize| FIRST_CENTRE + PITCH * k as i32;
    (at(i), at(j))
  }

  /// The sites that hold a room, in order of `i`, then `j` (R355).
  pub(crate) fn rooms(&self) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for (i, row) in self.open.iter().enumerate() {
      for (j, &open) in row.iter().enumerate() {
        if open {
          out.push((i, j));
        }
      }
    }
    out
  }

  /// The corridors of the plan, each as `(i, j, east)`: the corridor from
  /// site `[i][j]` to its east neighbour when `east`, else to its south
  /// neighbour (R355).
  pub(crate) fn corridors(&self) -> Vec<(usize, usize, bool)> {
    let mut out = Vec::new();
    for i in 0..SIDE {
      for j in 0..SIDE {
        if self.east_link(i, j) {
          out.push((i, j, true));
        }
        if self.south_link(i, j) {
          out.push((i, j, false));
        }
      }
    }
    out
  }

  /// The number of corridors from the centre to the room at `[i][j]`.
  /// Only the tests read it since R531 retired the old stronghold.
  #[cfg(test)]
  pub(crate) fn depth(&self, i: usize, j: usize) -> u8 {
    self.depth[i][j]
  }

  /// Whether a corridor leaves `[i][j]` to the east.
  pub(crate) fn east_link(&self, i: usize, j: usize) -> bool {
    i + 1 < SIDE && self.east[i][j]
  }

  /// Whether a corridor leaves `[i][j]` to the south.
  pub(crate) fn south_link(&self, i: usize, j: usize) -> bool {
    j + 1 < SIDE && self.south[i][j]
  }

  /// The corridors that join the room at `[i][j]`, as its east, west,
  /// south and north sides, in that order.
  pub(crate) fn linked_sides(&self, i: usize, j: usize) -> [bool; 4] {
    [
      self.east_link(i, j),
      i > 0 && self.east_link(i - 1, j),
      self.south_link(i, j),
      j > 0 && self.south_link(i, j - 1),
    ]
  }

  /// The number of corridors that join the room at `[i][j]`.
  pub(crate) fn degree(&self, i: usize, j: usize) -> usize {
    self.linked_sides(i, j).iter().filter(|&&s| s).count()
  }

  /// Joins the sites `[i][j]` and `[ni][nj]`, which are neighbours.
  fn join(&mut self, i: usize, j: usize, ni: usize, nj: usize) {
    if ni > i {
      self.east[i][j] = true;
    } else if ni < i {
      self.east[ni][nj] = true;
    } else if nj > j {
      self.south[i][j] = true;
    } else {
      self.south[ni][nj] = true;
    }
  }
}

/// The site next to `[i][j]` in the step `di`, `dj`, or `None` when it
/// lies outside the grid.
fn neighbour(
  i: usize,
  j: usize,
  di: i32,
  dj: i32,
) -> Option<(usize, usize)> {
  let ni = i32::try_from(i).ok()? + di;
  let nj = i32::try_from(j).ok()? + dj;
  let side = i32::try_from(SIDE).ok()?;
  if (0..side).contains(&ni) && (0..side).contains(&nj) {
    Some((usize::try_from(ni).ok()?, usize::try_from(nj).ok()?))
  } else {
    None
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{Lattice, CENTRE, PITCH, SIDE};
  use haiku_core::Rng;

  /// A plan of `rooms` rooms for `seed`, with no depth limit.
  fn plan(seed: u64, rooms: u32) -> Lattice {
    Lattice::grow(&mut Rng::new(seed), rooms, u8::MAX)
  }

  #[test]
  fn r355_the_centre_room_is_open_at_depth_zero() {
    let lattice = plan(3, 1);
    assert_eq!(lattice.rooms().len(), 1, "only the centre is open");
    assert_eq!(lattice.depth(CENTRE, CENTRE), 0);
    assert_eq!(lattice.rooms(), vec![(CENTRE, CENTRE)]);
    assert!(lattice.corridors().is_empty());
  }

  #[test]
  fn r355_a_plan_holds_the_count_of_rooms() {
    for seed in 1..=30 {
      let lattice = plan(seed, 12);
      assert_eq!(lattice.rooms().len(), 12, "seed {seed}");
    }
  }

  #[test]
  fn r355_the_corridors_join_the_rooms_into_a_tree() {
    for seed in 1..=30 {
      let lattice = plan(seed, 14);
      let rooms = lattice.rooms().len();
      assert_eq!(lattice.corridors().len(), rooms - 1, "seed {seed}");
      let links: usize = lattice
        .rooms()
        .iter()
        .map(|&(i, j)| lattice.degree(i, j))
        .sum();
      assert_eq!(links, 2 * (rooms - 1), "seed {seed}");
    }
  }

  #[test]
  fn r355_growth_stops_at_the_depth_limit() {
    let lattice = Lattice::grow(&mut Rng::new(9), 25, 3);
    for (i, j) in lattice.rooms() {
      assert!(lattice.depth(i, j) <= 3, "room {i}, {j} is too deep");
    }
  }

  #[test]
  fn r355_the_same_seed_grows_the_same_plan() {
    assert_eq!(plan(7, 13), plan(7, 13));
    assert_ne!(plan(7, 13), plan(8, 13));
  }

  #[test]
  fn r355_every_room_is_joined_to_its_parent_only() {
    let lattice = plan(11, 16);
    for (i, j) in lattice.rooms() {
      if (i, j) == (CENTRE, CENTRE) {
        continue;
      }
      let parent = lattice.linked_sides(i, j).iter().any(|&s| s);
      assert!(parent, "room {i}, {j} has no corridor");
    }
  }

  #[test]
  fn r355_a_room_centre_sits_on_the_pitch() {
    assert_eq!(Lattice::centre(0, 0), (5, 5));
    assert_eq!(Lattice::centre(4, 4), (5 + 4 * PITCH, 5 + 4 * PITCH));
    assert_eq!(SIDE, 5);
  }

  #[test]
  #[should_panic(expected = "a plan holds 1 to 25 rooms")]
  fn r355_a_plan_of_no_rooms_is_refused() {
    plan(1, 0);
  }
}
