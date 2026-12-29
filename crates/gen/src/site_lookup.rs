//! SiteLookup: what is known at once of the stronghold near a place
//! (R611).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::stronghold_site::StrongholdSite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The answer of `Generator::stronghold_site_within`, which never fits a
/// site to the land that the caller could wait for (R611).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SiteLookup {
  /// No site can lie within the reach that was asked for.
  Nothing,
  /// A site may lie within reach, but one that has to be compared is not
  /// fitted yet. Whoever asks has it fitted on another thread.
  Unfitted,
  /// The nearest site. It may still lie a little beyond the reach.
  Nearest(StrongholdSite),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
