//! WalkScene: what a walk reads and uses beside its own villager (R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_world::World;

use crate::census::Census;
use crate::crowd::Crowd;
use crate::door_watch::DoorWatch;
use crate::search_desk::SearchDesk;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The surroundings of a `Walk` in one tick. The store lends them for one
/// call.
pub(crate) struct WalkScene<'a> {
  /// The world, in which it opens doors.
  pub(crate) world: &'a mut World,
  /// The turns to look for a way, and the rules of the tick.
  pub(crate) desk: &'a mut SearchDesk,
  /// Who stands where.
  pub(crate) crowd: &'a mut Crowd,
  /// The doors that villagers have opened and that close again (villager
  /// document, 16.4).
  pub(crate) doors: &'a [DoorWatch],
  /// The creatures that frighten it, and the iron golems (villager document,
  /// 16.8).
  pub(crate) census: &'a Census,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
