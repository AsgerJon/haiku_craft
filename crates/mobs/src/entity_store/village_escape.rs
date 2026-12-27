//! How a villager gets away from what it fears by the rules of the switch
//! "Smarter villagers" (villager document, 16.8, Fleeing; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;
use haiku_player::Body;

use super::village_flight::{dash, LAST_STAND};
use super::EntityStore;
use crate::mob_tick_context::MobTickContext;
use crate::nav_view::NavView;
use crate::stand::Stand;
use crate::stride::Stride;
use crate::villager::Villager;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// One tick of a villager that flees from a danger whose place it knows,
  /// or that waits in a shelter until the danger is over. Returns what its
  /// body does.
  ///
  /// It runs to the best refuge from all threats that it sees
  /// (`RouteSearch::find_refuge`) and "reconsiders every 20 ticks" (16.8).
  /// Those searches come before all others in the line, and the way that it
  /// is on stays until there is a new one (16.11). Without any way it takes
  /// the step that leads farthest from the danger (option 4). When it has
  /// reached the farthest cell and the danger is within 3 cells it does so
  /// too, and drops into a pit rather than stay (16.2, rule 6).
  ///
  /// In a shelter it stays until it has seen no threat for 200 ticks
  /// (`Villager::waits_out`). It does not go on fleeing when it is calm and
  /// was on its way to anything else.
  pub(super) fn escape(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Stride {
    let now = ctx.world.game_time;
    let day = &mut villager.day;
    // Where it was indoors it is not safe any more.
    day.haven = None;
    if !day.walk.is_flight() {
      day.rest(now);
    }
    let scared = day.alarm.is_panicking();
    let danger = day.alarm.flees_from();
    let looks = scared
      && day.walk.may_flee(now)
      && has_footing(body, ctx)
      && self.desk.admit(id, true, now);
    let mut threats = Vec::new();
    if looks {
      threats = self.threats_to(body, ctx.world);
      if threats.is_empty() {
        // It saw it a moment ago, was struck from there, or was warned.
        threats.extend(danger);
      }
    }
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    let walk = &mut villager.day.walk;
    if !threats.is_empty() {
      walk.run_to_refuge(id, body, &threats, &mut scene);
    }
    let mut stride = Stride::default();
    if walk.state() == WalkState::Walking {
      stride = walk.step(id, body, &mut scene);
    }
    let close =
      danger.is_some_and(|at| (at - body.pos).length() <= LAST_STAND);
    let settled = match walk.state() {
      WalkState::Walking => true,
      WalkState::Arrived => !(scared && close) || walk.flees_in(),
      WalkState::Standing | WalkState::Waiting | WalkState::Unreachable => {
        false
      }
    };
    if !settled && scared {
      let rules = self.desk.rules(body.params.height);
      stride = dash(danger, body, ctx.world, rules);
    } else if !settled {
      villager.day.rest(now);
    }
    Stride {
      hurried: true,
      ..stride
    }
  }
}

/// Whether a search for a way can begin where `body` is: on a floor, in the
/// water, or on a ladder. Otherwise a turn would be spent for nothing.
fn has_footing(body: &Body, ctx: &MobTickContext<'_>) -> bool {
  let view = NavView::new(ctx.world);
  body.on_ground || body.in_water || Stand::hanging(&view, body).is_some()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
