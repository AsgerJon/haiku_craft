//! Where a villager must not stay, and how it gets away from there: deep
//! water, and the cells to pass through (villager document, 16.3; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, EntityId};
use haiku_player::Body;
use haiku_world::World;

use super::EntityStore;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::nav_view::NavView;
use crate::stand::Stand;
use crate::villager::Villager;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks between two looks of a standing villager at the cell where it
/// stands (APPROX).
const LOOK_PACE: u64 = 20;

/// Ticks for which a villager that found no way to a better cell leaves it
/// at that (APPROX).
pub(super) const FOOTING_TICKS: u64 = 200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Sends a villager that has come into deep water to the nearest bank it
  /// can climb, whatever it was about (villager document, 16.3). One that
  /// swims since its way leads through the water goes on. Does nothing with
  /// the switch "Smarter villagers" off.
  pub(super) fn swim_ashore(
    &self,
    villager: &mut Villager,
    body: &Body,
    w: &World,
  ) {
    let day = &mut villager.day;
    let adrift = self.desk.is_careful()
      && body.in_water
      && !day.walk.swims()
      && w.game_time >= day.footing_from;
    let cell = BlockPos::containing(body.pos);
    if adrift && NavView::new(w).is_deep(cell) {
      day.walk.head_for(Some(Errand::to(Goal::Bank)));
    }
  }

  /// Sends the villager `id` out of a no-stop cell to the nearest ordinary
  /// one, when it stands there without an errand and without anything to do
  /// (villager document, 16.3). Does nothing with the switch "Smarter
  /// villagers" off.
  pub(super) fn step_aside(
    &self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    w: &World,
  ) {
    let now = w.game_time;
    let day = &mut villager.day;
    let looks = self.desk.is_careful()
      && day.walk.state() == WalkState::Standing
      && day.hops == 0
      && now >= day.busy_until.max(day.footing_from)
      && (now + u64::from(id.0)).is_multiple_of(LOOK_PACE);
    if !looks {
      return;
    }
    let view = NavView::new(w);
    let stand = Stand::of_body(&view, body)
      .or_else(|| Stand::hanging(&view, body));
    if stand.is_some_and(|stand| stand.is_no_stop(&view)) {
      day.walk.head_for(Some(Errand::aside()));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
