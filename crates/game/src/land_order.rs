//! LandOrder: which land is made first (lag stage 24, R584).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{ChunkPos, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The steps in which the heading counts one block a tick, so that the
/// order is made of whole numbers. APPROX: our own; a walk is 14 steps and
/// a glide at 33 blocks a second 105.
const HEADING_STEPS: f64 = 64.0;

/// The most steps that a heading has along an axis, far above any speed in
/// the game. It keeps the products of `rank` small.
const HEADING_LIMIT: f64 = 1.0e6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The order in which chunks are asked for, decorated and finished: the
/// nearest first, and of those that are equally near the ones that the
/// player moves toward (R584).
///
/// The distance is that of `ChunkPos::chebyshev`, from the nearest place
/// where somebody waits for land. While the player flies, the land ahead
/// comes nearer with every chunk he passes and that behind him falls back,
/// so nearest first already keeps the workers on the land ahead. The
/// heading decides within a ring, where it puts the side ahead first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LandOrder {
  /// The chunks where somebody waits: the player's first, while a respawn
  /// waits those that it leads to, and the docks of the End ships in range
  /// (R605).
  places: Vec<ChunkPos>,
  /// The speed of the player along x and z, in `HEADING_STEPS`.
  heading: (i64, i64),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandOrder {
  /// The order around `places`, the first of which is the chunk of a
  /// player who moves by `velocity` a tick.
  ///
  /// # Panics
  ///
  /// When `places` is empty.
  pub(crate) fn new(places: Vec<ChunkPos>, velocity: Vec3) -> LandOrder {
    assert!(!places.is_empty(), "land is made for somebody");
    let steps = |speed: f64| {
      let steps = speed * HEADING_STEPS;
      steps.clamp(-HEADING_LIMIT, HEADING_LIMIT) as i64
    };
    LandOrder {
      places,
      heading: (steps(velocity.x), steps(velocity.z)),
    }
  }

  /// The distance of `pos` from the nearest place, in chunks.
  pub(crate) fn distance(&self, pos: ChunkPos) -> i32 {
    self
      .places
      .iter()
      .map(|place| place.chebyshev(pos))
      .min()
      .expect("an order has a place")
  }

  /// The chunks within `reach` of any of the places, in no order.
  pub(crate) fn squares(&self, reach: i32) -> Vec<ChunkPos> {
    let places = self.places.iter();
    places.flat_map(|place| square(*place, reach)).collect()
  }

  /// The chunks of `positions` in this order, each once.
  pub(crate) fn sorted(
    &self,
    positions: impl IntoIterator<Item = ChunkPos>,
  ) -> Vec<ChunkPos> {
    let mut out: Vec<ChunkPos> = positions.into_iter().collect();
    out.sort_unstable_by_key(|pos| self.rank(*pos));
    out.dedup();
    out
  }

  /// The key that `sorted` sorts by: the distance, how far `pos` lies
  /// against the heading, x and z. No two chunks have the same.
  fn rank(&self, pos: ChunkPos) -> (i32, i64, i32, i32) {
    let from = self.places[0];
    let dx = i64::from(pos.x) - i64::from(from.x);
    let dz = i64::from(pos.z) - i64::from(from.z);
    let ahead = dx * self.heading.0 + dz * self.heading.1;
    (self.distance(pos), -ahead, pos.x, pos.z)
  }
}

/// The chunks within `reach` of `centre`, by x and then by z, as
/// `World::chunk_positions` lists them.
pub(crate) fn square(
  centre: ChunkPos,
  reach: i32,
) -> impl Iterator<Item = ChunkPos> {
  (-reach..=reach).flat_map(move |dx| {
    (-reach..=reach)
      .map(move |dz| ChunkPos::new(centre.x + dx, centre.z + dz))
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The chunk at (`x`, `z`).
  fn at(x: i32, z: i32) -> ChunkPos {
    ChunkPos::new(x, z)
  }

  #[test]
  fn r584_a_player_who_stands_still_gets_the_nearest_by_x_and_z() {
    let order = LandOrder::new(vec![at(10, -3)], Vec3::ZERO);
    let near = at(10, -3);
    let asked =
      vec![at(13, -3), at(9, -2), at(10, -5), at(8, -3), at(11, -4), near];
    let want =
      vec![near, at(9, -2), at(11, -4), at(8, -3), at(10, -5), at(13, -3)];
    assert_eq!(order.sorted(asked), want);
    assert_eq!(order.distance(at(13, -3)), 3);
  }

  #[test]
  fn r584_of_equally_near_land_that_ahead_comes_first() {
    // He flies east and a little south, at 33 blocks a second.
    let order = LandOrder::new(vec![at(0, 0)], Vec3::new(1.65, -0.1, 0.2));
    let asked = [at(-3, 0), at(0, -3), at(0, 3), at(3, -2), at(3, 2)];
    let want = vec![at(3, 2), at(3, -2), at(0, 3), at(0, -3), at(-3, 0)];
    assert_eq!(order.sorted(asked), want);
    // What is nearer still goes first, though he leaves it behind.
    let behind = at(-2, 0);
    assert_eq!(order.sorted([at(3, 0), behind]), vec![behind, at(3, 0)]);
  }

  #[test]
  fn r584_a_square_lists_its_chunks_by_x_and_then_z() {
    let near: Vec<ChunkPos> = square(at(5, -1), 1).collect();
    assert_eq!(near.len(), 9);
    assert_eq!(near[..4], [at(4, -2), at(4, -1), at(4, 0), at(5, -2)]);
    assert_eq!(square(at(5, -1), 0).collect::<Vec<_>>(), vec![at(5, -1)]);
  }

  #[test]
  fn r584_the_land_of_a_respawn_counts_as_near_as_that_of_the_player() {
    let order = LandOrder::new(vec![at(62, 0), at(0, 0)], Vec3::ZERO);
    assert_eq!(order.distance(at(1, 0)), 1);
    let asked = [at(60, 0), at(1, 0), at(0, 0), at(1, 0)];
    let want = vec![at(0, 0), at(1, 0), at(60, 0)];
    assert_eq!(order.sorted(asked), want, "each once");
    assert_eq!(order.squares(1).len(), 18);
  }
}
