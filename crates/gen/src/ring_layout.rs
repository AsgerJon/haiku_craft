//! RingLayout: the concentric rings that hold Strongholds (Spec 3.1.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{ChunkPos, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the phase drawn for each ring (R351, own value).
const RING_SALT: u64 = 70_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Candidates laid out in rings around the world origin (Spec 3.1.2,
/// L970).
///
/// The first ring sits at `distance` chunks from the origin, and each
/// further ring sits one `distance` further out. APPROX: the spec gives
/// the total (128), the ring distance (32) and the spread (3) at L995 and
/// in 3.12, but not the rule that fills the rings. Here ring `r` holds
/// `spread * (r + 1)` candidates. R355 builds the Stronghold on this
/// layout and keeps the rule, since the spec gives no count per ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RingLayout {
  /// Candidates in all rings together (Spec 3.1.2, L970).
  total: u32,
  /// Chunks between the origin and the first ring (Spec 3.1.2, L970).
  distance: i32,
  /// Candidates in the first ring, which grows by this per ring (L970).
  spread: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RingLayout {
  /// A layout of `total` candidates on rings `distance` chunks apart.
  ///
  /// # Panics
  ///
  /// When any of the three values is not positive.
  pub(crate) const fn new(
    total: u32,
    distance: i32,
    spread: u32,
  ) -> RingLayout {
    assert!(total > 0, "a ring layout needs candidates");
    assert!(distance > 0, "the ring distance must be positive");
    assert!(spread > 0, "the ring spread must be positive");
    RingLayout {
      total,
      distance,
      spread,
    }
  }

  /// The candidate chunks of all rings for `world_seed`, ring by ring.
  ///
  /// Each ring's candidates are evenly spaced around the circle, with a
  /// phase drawn per ring from the seed. The last ring may hold fewer
  /// than its share, so that exactly `total` points come out.
  pub(crate) fn points(&self, world_seed: i64) -> Vec<ChunkPos> {
    let total =
      usize::try_from(self.total).expect("a ring total fits in usize");
    let mut out = Vec::with_capacity(total);
    let mut ring: u32 = 0;
    while out.len() < total {
      let count = self.spread * (ring + 1);
      let index = i32::try_from(ring).expect("the ring index fits i32");
      let radius = f64::from(self.distance * (index + 1));
      let mut rng =
        Rng::for_chunk(world_seed, RING_SALT, ChunkPos::new(index, 0));
      let phase = rng.next_f64();
      let left = u32::try_from(total - out.len())
        .expect("the points left fit in u32");
      let take = count.min(left);
      for i in 0..take {
        let angle = TAU * (f64::from(i) + phase) / f64::from(count);
        let x = (radius * angle.cos()).round();
        let z = (radius * angle.sin()).round();
        out.push(ChunkPos::new(x as i32, z as i32));
      }
      ring += 1;
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::RingLayout;
  use haiku_core::ChunkPos;

  /// The layout of Strongholds: 128 candidates, distance 32, spread 3.
  fn strongholds() -> RingLayout {
    RingLayout::new(128, 32, 3)
  }

  /// The distance of `pos` from the origin, in chunks.
  fn radius(pos: ChunkPos) -> f64 {
    f64::from(pos.x).hypot(f64::from(pos.z))
  }

  #[test]
  fn r351_rings_hold_the_total_count() {
    assert_eq!(strongholds().points(7).len(), 128);
  }

  #[test]
  fn r351_the_first_ring_sits_at_the_ring_distance() {
    let points = strongholds().points(7);
    for pos in &points[..3] {
      let r = radius(*pos);
      assert!((r - 32.0).abs() <= 1.0, "first ring point {pos:?} at {r}");
    }
  }

  #[test]
  fn r351_later_rings_sit_further_out() {
    let points = strongholds().points(7);
    let first = radius(points[0]);
    let last = radius(points[points.len() - 1]);
    assert!(last > first, "the last ring {last} is not past {first}");
  }

  #[test]
  fn r351_rings_are_deterministic_per_seed() {
    assert_eq!(strongholds().points(7), strongholds().points(7));
    assert_ne!(strongholds().points(7), strongholds().points(8));
  }

  #[test]
  #[should_panic(expected = "the ring distance must be positive")]
  fn r351_a_zero_distance_is_refused() {
    RingLayout::new(128, 0, 3);
  }
}
