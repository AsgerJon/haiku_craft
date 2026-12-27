//! Job: whether a villager has a profession, and which (villager document,
//! sections 3 and 6).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Profession;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The job of one villager (villager document, 6.1; Spec 7.11.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Job {
  /// No profession, but it can take one (L3104).
  Unemployed,
  /// A profession, taken at its job site (L3104, L3106).
  Profession(Profession),
  /// A nitwit, which can never take a profession (villager document,
  /// section 3; R574). Nothing makes one yet: the document does not say
  /// where they come from.
  Nitwit,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Job {
  /// The profession of this job, if it is one (R574).
  pub fn profession(self) -> Option<Profession> {
    match self {
      Job::Profession(profession) => Some(profession),
      Job::Unemployed | Job::Nitwit => None,
    }
  }

  /// Whether an adult with this job may claim a job site of `site`
  /// (villager document, 5.1, 5.2 and 6.2; R574). An unemployed one takes
  /// any, one with a profession only a site of its own, and a nitwit none.
  /// Children never take one, which the caller checks.
  pub fn may_take(self, site: Profession) -> bool {
    match self {
      Job::Unemployed => true,
      Job::Profession(own) => own == site,
      Job::Nitwit => false,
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
  fn r574_a_job_takes_the_sites_it_may() {
    // Villager document 5.2: an employed villager looks only for sites of
    // its own profession. 6.2: nitwits never gain a profession.
    let librarian = Job::Profession(Profession::Librarian);
    for site in Profession::ALL {
      assert!(Job::Unemployed.may_take(site), "{site:?}");
      assert!(!Job::Nitwit.may_take(site), "{site:?}");
      let own = site == Profession::Librarian;
      assert_eq!(librarian.may_take(site), own, "{site:?}");
    }
    assert_eq!(librarian.profession(), Some(Profession::Librarian));
    assert_eq!(Job::Unemployed.profession(), None);
    assert_eq!(Job::Nitwit.profession(), None);
  }
}
