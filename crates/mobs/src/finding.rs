//! Finding: what one search for a way brought (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::reach::Reach;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The outcome of a `RouteSearch`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Finding {
  /// The way, or that there is none.
  pub(crate) reach: Reach,
  /// The number of cells it looked at.
  pub(crate) looked: usize,
  /// Whether it kept out of deep water that lay beside its way, so that
  /// another search, which swims, may find a different answer.
  pub(crate) skirted: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
