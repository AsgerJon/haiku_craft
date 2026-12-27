//! Draft: a way that is found and not yet judged (villager document, 16.2;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::goal::Goal;
use crate::route::Route;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A route whose drops have not all been looked at, since no turn was left
/// for that. The villager waits, and goes on with the next one in its next
/// turn (villager document, 16.11).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Draft {
  /// The goals of the search that found it.
  pub(crate) goals: Vec<Goal>,
  /// The index of the one to which it leads.
  pub(crate) which: usize,
  /// The way.
  pub(crate) route: Route,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
