//! Exclusion: a set may not place near another set (Spec 3.1.2, L974).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;

use crate::placement::Placement;
use crate::set_kind::SetKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A forbidden distance from the candidates of another set (Spec 3.1.2,
/// L974).
///
/// A candidate is refused when a candidate of `other` lies within
/// `chunks` of it, measured as the larger of the two axis distances.
/// APPROX: the spec gives the distance (10 chunks, L992) and not the
/// metric, so the square metric is ours. The test is on placement
/// candidates, without the biome gate of `other`, since no structure of
/// that set is built in this unit (R351).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Exclusion {
  /// The set whose candidates are kept at a distance (Spec 3.1.2, L974).
  other: SetKind,
  /// The distance kept, in chunks (Spec 3.1.2, L974).
  chunks: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Exclusion {
  /// An exclusion of `chunks` around the candidates of `other`.
  ///
  /// # Panics
  ///
  /// When `chunks` is negative.
  pub(crate) const fn new(other: SetKind, chunks: i32) -> Exclusion {
    assert!(chunks >= 0, "an exclusion distance is not negative");
    Exclusion { other, chunks }
  }

  /// Whether a candidate at `at` is refused for `world_seed`.
  ///
  /// The candidates of the other set are read from its placement: each
  /// region that could hold a candidate within reach is searched.
  pub(crate) fn excludes(&self, world_seed: i64, at: ChunkPos) -> bool {
    let reach = self.chunks;
    match self.other.placement() {
      Placement::Spread(set) => {
        let low = set.region_of(ChunkPos::new(at.x - reach, at.z - reach));
        let high = set.region_of(ChunkPos::new(at.x + reach, at.z + reach));
        (low.z..=high.z).any(|rz| {
          (low.x..=high.x).any(|rx| {
            let region = ChunkPos::new(rx, rz);
            let other = set.candidate(world_seed, region);
            square_distance(other, at) <= reach
          })
        })
      }
      Placement::Rings(layout) => layout
        .points(world_seed)
        .into_iter()
        .any(|other| square_distance(other, at) <= reach),
    }
  }
}

/// The larger of the x and z distances between `a` and `b`, in chunks.
fn square_distance(a: ChunkPos, b: ChunkPos) -> i32 {
  (a.x - b.x).abs().max((a.z - b.z).abs())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{square_distance, Exclusion};
  use crate::placement::Placement;
  use crate::set_kind::SetKind;
  use crate::structure_set::StructureSet;
  use haiku_core::ChunkPos;

  /// The Pillager Outposts rule: ten chunks from a Village.
  fn pillager_rule() -> Exclusion {
    Exclusion::new(SetKind::Villages, 10)
  }

  /// The spread rule of Villages, which are placed by spacing.
  ///
  /// # Panics
  ///
  /// Never: Villages are a spread set (Spec 3.1.2, L999).
  fn village_spread() -> StructureSet {
    match SetKind::Villages.placement() {
      Placement::Spread(set) => set,
      Placement::Rings(_) => panic!("villages are a spread set"),
    }
  }

  /// Whether some Village candidate lies within `reach` of `at`.
  ///
  /// Searches a window of regions wide enough for the rule's reach.
  fn brute_force(seed: i64, at: ChunkPos, reach: i32) -> bool {
    let set = village_spread();
    (-3..=3).any(|rz| {
      (-3..=3).any(|rx| {
        let c = set.candidate(seed, ChunkPos::new(rx, rz));
        square_distance(c, at) <= reach
      })
    })
  }

  #[test]
  fn r351_a_village_candidate_itself_is_excluded() {
    let seed = 11;
    let village = village_spread().candidate(seed, ChunkPos::new(0, 0));
    assert!(pillager_rule().excludes(seed, village));
  }

  #[test]
  fn r351_the_rule_reaches_exactly_ten_chunks() {
    let seed = 11;
    let village = village_spread().candidate(seed, ChunkPos::new(0, 0));
    let ten = ChunkPos::new(village.x + 10, village.z);
    assert!(
      pillager_rule().excludes(seed, ten),
      "ten chunks is kept off"
    );
  }

  #[test]
  fn r351_exclusion_matches_a_brute_force_search() {
    let seed = 11;
    for z in (-20..=20).step_by(3) {
      for x in (-20..=20).step_by(3) {
        let at = ChunkPos::new(x, z);
        let want = brute_force(seed, at, 10);
        assert_eq!(pillager_rule().excludes(seed, at), want, "at {at:?}");
      }
    }
  }
}
