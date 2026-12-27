//! How a villager hides in a house when a bell rings (villager document,
//! 13.2; R576).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;
use haiku_player::Body;

use super::village_day::home_errand;
use super::EntityStore;
use crate::goal::Goal;
use crate::mob_tick_context::MobTickContext;
use crate::stride::Stride;
use crate::villager::Villager;
use crate::walk_scene::WalkScene;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks it stands where it has arrived before it thinks again of where to
/// hide: longer than one bell keeps it there (APPROX).
const STAY: u64 = 600;

/// Ticks for which it waits when it has made way for another one, until it
/// goes on (APPROX; R577).
const MAKE_WAY: u64 = 40;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// One tick of a villager that hides since a bell rang: it stops what it
  /// did and walks into a house, "preferably their own" (villager document,
  /// 13.2). Returns what its body does. The timetable is read anew when the
  /// time is over.
  ///
  /// APPROX: its own house is where its bed stands, and it waits beside the
  /// bed without lying down. Without a bed that it can reach it waits under
  /// the nearest roof, and without a roof where it is. It walks and does not
  /// run, since the document speaks of running only in a panic. With the
  /// switch "Smarter villagers" on it looks for a closed house before it
  /// takes a mere roof (16.1; R577).
  pub(super) fn hide(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
    body: &Body,
    ctx: &mut MobTickContext<'_>,
  ) -> Stride {
    let now = ctx.world.game_time;
    let day = &mut villager.day;
    if day.activity.take().is_some() || day.walk.is_flight() {
      day.hops = 0;
      day.facing = None;
      day.rest(now);
    }
    if self.riders.contains_key(&id) {
      // It sits in a boat (R568) and goes nowhere by itself.
      day.rest(now);
      return Stride::default();
    }
    match day.walk.state() {
      WalkState::Arrived => {
        if let Some(at) = day.walk.goal().and_then(Goal::place) {
          day.settle(at);
        }
        let aside = day.walk.goal() == Some(Goal::Aside);
        day.rest(now + if aside { MAKE_WAY } else { STAY });
      }
      WalkState::Unreachable => self.give_in(id, villager, now),
      WalkState::Standing if now >= day.idle_until => {
        let careful = self.desk.is_careful();
        let errand = home_errand(villager, ctx.world, careful);
        villager.day.walk.head_for(Some(errand));
      }
      WalkState::Standing | WalkState::Waiting | WalkState::Walking => {}
    }
    let mut scene = WalkScene {
      world: &mut *ctx.world,
      desk: &mut self.desk,
      crowd: &mut self.crowd,
      doors: &self.doors,
      census: &self.census,
    };
    villager.day.walk.step(id, body, &mut scene)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{
    feet, live, put, put_bed, scene, settler, state, BED,
  };
  use crate::entity_store::village_talk::tests::own;
  use crate::stand::feet_cell;
  use haiku_content::{Activity, BlockKind, PlaceKind, RockKind};
  use haiku_core::{BlockPos, Rng};

  /// The cell of the bell of the tests.
  const BELL: BlockPos = BlockPos::new(8, 64, 0);

  #[test]
  fn r576_a_bell_sends_a_villager_under_a_roof_for_300_ticks() {
    // Villager document 13.2, in the wander period of the morning.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    for x in 10..=13 {
      for z in 8..=11 {
        let at = BlockPos::new(x, 67, z);
        put(&mut world, at, BlockKind::Rock(RockKind::Stone));
      }
    }
    let id = settler(&mut store, &world, 4.5, 4.5);
    store.ring(BELL, &mut world);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    let cell = feet_cell(feet(&store, id));
    let roof = (10..=13).contains(&cell.x) && (8..=11).contains(&cell.z);
    assert!(roof, "it is at {cell:?}");
    live(&mut store, &mut world, &mut player, &mut rng, 99);
    assert!(state(&store, id).is_hiding(), "299 ticks");
    assert_eq!(feet_cell(feet(&store, id)), cell, "it waits there");
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let villager = state(&store, id);
    assert!(!villager.is_hiding());
    assert_eq!(villager.day.activity, Some(Activity::Wander), "it goes on");
  }

  #[test]
  fn r576_a_villager_hides_beside_its_own_bed_and_stays_awake() {
    // Villager document 13.2: "preferably their own". The roof is nearer.
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let stone = BlockKind::Rock(RockKind::Stone);
    put(&mut world, BlockPos::new(8, 67, 6), stone);
    let id = settler(&mut store, &world, 8.5, 8.5);
    assert!(store.claims.take(BED, PlaceKind::Bed.room(), id));
    own(&mut store, id).places.bed = Some(BED);
    store.ring(BELL, &mut world);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    let cell = feet_cell(feet(&store, id));
    // The halves of the bed are at (3, 12) and (4, 12).
    let gap = (cell.x - 3).abs().min((cell.x - 4).abs());
    assert_eq!(gap + (cell.z - 12).abs(), 1, "it is at {cell:?}");
    live(&mut store, &mut world, &mut player, &mut rng, 90);
    assert_eq!(feet_cell(feet(&store, id)), cell);
    assert!(!state(&store, id).is_asleep());
    // Another ring keeps it there.
    store.ring(BELL, &mut world);
    live(&mut store, &mut world, &mut player, &mut rng, 299);
    assert!(state(&store, id).is_hiding());
    assert_eq!(feet_cell(feet(&store, id)), cell);
  }

  #[test]
  fn r576_a_bell_is_heard_within_48_cells() {
    // Villager document 13.2, with our own distance.
    let (mut world, _, mut store) = scene(100);
    let bell = BlockPos::new(8, 64, -4);
    let near = settler(&mut store, &world, 8.5, 44.4);
    let far = settler(&mut store, &world, 8.5, 45.0);
    store.ring(bell, &mut world);
    assert!(state(&store, near).is_hiding(), "47.9 cells");
    assert!(!state(&store, far).is_hiding(), "48.5 cells");
  }
}
