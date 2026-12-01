//! Job: the profession a villager holds, from the job sites near it
//! (Spec 7.11.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BlockKind, Profession};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest distance from a villager to a job site that counts, in
/// blocks.
///
/// APPROX: the spec gives no search radius. It says only that a villager
/// without a job claims an unclaimed workstation (L3104), so 48 blocks is
/// our own value.
pub const JOB_SITE_RANGE: f64 = 48.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The job of one villager (Spec 7.11.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Job {
  /// No workstation in range, so no profession (L3104).
  Unemployed,
  /// A profession, taken from its workstation (L3104, L3106).
  Profession(Profession),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Job {
  /// The job a villager takes from the job sites in `sites`.
  ///
  /// Each site is a block and its distance from the villager. A site
  /// farther than `JOB_SITE_RANGE` does not count, and a block that is no
  /// workstation gives nothing. The nearest workstation in range gives
  /// the profession, and on a tie the site listed first wins.
  ///
  /// APPROX: the nearest site wins. The spec says a villager claims an
  /// unclaimed workstation (L3104) but not which one when several are
  /// free, and claims by other villagers are not built.
  ///
  /// # Panics
  ///
  /// When a distance is negative or not a number.
  pub fn from_sites(sites: &[(BlockKind, f64)]) -> Job {
    let mut best: Option<(Profession, f64)> = None;
    for &(block, dist) in sites {
      assert!(dist >= 0.0, "a job site distance is not a length: {dist}");
      if dist > JOB_SITE_RANGE {
        continue;
      }
      let Some(profession) = Profession::for_job_site(block) else {
        continue;
      };
      let nearer = match best {
        Some((_, best_dist)) => dist < best_dist,
        None => true,
      };
      if nearer {
        best = Some((profession, dist));
      }
    }
    match best {
      Some((profession, _)) => Job::Profession(profession),
      None => Job::Unemployed,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r430_a_villager_with_no_job_site_is_unemployed() {
    assert_eq!(Job::from_sites(&[]), Job::Unemployed);
    let plain = [(BlockKind::Chest, 2.0)];
    assert_eq!(Job::from_sites(&plain), Job::Unemployed);
  }

  #[test]
  fn r430_a_villager_of_each_profession_takes_its_job_site() {
    for p in Profession::ALL {
      let site = [(p.job_site(), 4.0)];
      assert_eq!(Job::from_sites(&site), Job::Profession(p), "{p:?}");
    }
  }

  #[test]
  fn r430_a_job_site_beyond_the_range_does_not_count() {
    let far = [(BlockKind::Lectern, JOB_SITE_RANGE + 1.0)];
    assert_eq!(Job::from_sites(&far), Job::Unemployed);
    let edge = [(BlockKind::Lectern, JOB_SITE_RANGE)];
    let librarian = Job::Profession(Profession::Librarian);
    assert_eq!(Job::from_sites(&edge), librarian);
  }

  #[test]
  fn r430_the_nearest_job_site_gives_the_profession() {
    let sites = [
      (BlockKind::Lectern, 20.0),
      (BlockKind::Grindstone, 5.0),
      (BlockKind::Stonecutter, 5.0),
    ];
    let weaponsmith = Job::Profession(Profession::Weaponsmith);
    assert_eq!(Job::from_sites(&sites), weaponsmith);
  }

  #[test]
  #[should_panic(expected = "not a length")]
  fn r430_a_nan_distance_panics() {
    Job::from_sites(&[(BlockKind::Lectern, f64::NAN)]);
  }
}
