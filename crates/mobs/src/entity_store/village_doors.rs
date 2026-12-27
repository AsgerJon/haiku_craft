//! How the doors that villagers move are put back (villager document, 16.4;
//! R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, BlockPos, EntityId, Vec3};
use haiku_player::Player;

use super::villagers::living_villager;
use super::EntityStore;
use crate::door_watch::DoorWatch;
use crate::entity::Entity;
use crate::item_entity::is_tangible;
use crate::mob_tick_context::MobTickContext;
use crate::villager::Villager;
use crate::walk::{open_value, same_door};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks after the villager has left the doorway for which its door stays as
/// it is, when nobody follows (APPROX). The document wants it closed within
/// 10.
const LINGER: u64 = 2;

/// Ticks for which it stays so for another villager (villager document,
/// 16.4).
const FOLLOW_TICKS: u64 = 40;

/// How far from the door that one can be, in blocks (own value). It has the
/// door in its next two steps.
const FOLLOW_RANGE: f64 = 4.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Takes over the doors that the villager `id` has just moved, so that
  /// they are put back whatever becomes of it.
  pub(super) fn watch_doors(
    &mut self,
    id: EntityId,
    villager: &mut Villager,
  ) {
    for (door, value) in villager.day.walk.take_doors() {
      let known =
        self.doors.iter_mut().find(|one| same_door(one.door, door));
      match known {
        Some(watch) => {
          watch.opener = id;
          watch.left = None;
        }
        None => self.doors.push(DoorWatch {
          door,
          was: 1 - value,
          opener: id,
          left: None,
        }),
      }
    }
  }

  /// One look in a tick at the doors that villagers have moved: "Whoever
  /// opens a door closes it within 10 ticks after leaving the doorway. It
  /// waits up to 40 ticks if another villager is about to follow" (villager
  /// document, 16.4). A door that stands as it did before, or that is gone,
  /// is forgotten, and none closes on somebody in the doorway.
  ///
  /// APPROX: a door that stood sideways and had to be closed is opened
  /// again.
  pub(super) fn mind_doors(&mut self, ctx: &mut MobTickContext<'_>) {
    let now = ctx.world.game_time;
    let mut doors = std::mem::take(&mut self.doors);
    doors.retain_mut(|watch| {
      let value = open_value(ctx.world, watch.door);
      if value.is_none_or(|value| value == watch.was) {
        return false;
      }
      if self.needs_door(watch, now)
        || !self.is_clear(watch.door, ctx.player)
      {
        return true;
      }
      let moved = ctx.world.use_switch(watch.door);
      assert!(moved, "the door still stands there");
      false
    });
    self.doors = doors;
  }

  /// Whether nobody stands in the doorway with a half of its door at
  /// `door`, so that the door can swing.
  pub(super) fn is_clear(&self, door: BlockPos, player: &Player) -> bool {
    let doorway = doorway(door);
    let user = player.body.aabb();
    let blocked = is_tangible(player) && user.intersects(&doorway);
    !blocked && self.boxes_in(doorway).is_empty()
  }

  /// Whether the door of `watch` has to stay as it is at the time `now`: for
  /// the villager that moved it, which is not through yet, or for one that
  /// follows it.
  fn needs_door(&self, watch: &mut DoorWatch, now: u64) -> bool {
    let doorway = doorway(watch.door);
    let opener = self.entities.get(&watch.opener);
    let stays = opener.is_some_and(|entity| {
      entity.body.aabb().intersects(&doorway)
        || comes_through(entity, watch.door)
    });
    if stays {
      watch.left = None;
      return true;
    }
    let since = *watch.left.get_or_insert(now);
    let waited = now.saturating_sub(since);
    waited < LINGER || (waited < FOLLOW_TICKS && self.is_followed(watch))
  }

  /// Whether another villager than its opener is about to go through the
  /// door of `watch`.
  fn is_followed(&self, watch: &DoorWatch) -> bool {
    let middle = watch.door.center();
    self
      .census
      .villagers
      .iter()
      .filter(|seen| seen.id != watch.opener)
      .filter(|seen| (seen.feet - middle).length() <= FOLLOW_RANGE)
      .filter_map(|seen| self.entities.get(&seen.id))
      .any(|entity| comes_through(entity, watch.door))
  }
}

/// The space in which a door swings, whose lower or upper half is at `door`.
/// The doorway is two cells high, so it reaches a cell above and below.
fn doorway(door: BlockPos) -> Aabb {
  Aabb::of_body(door.center(), 1.0, 1.0)
    .offset(Vec3::new(0.0, -0.5, 0.0))
    .inflate(0.0, 1.0, 0.0)
}

/// Whether the living villager `entity` goes through the door with a half at
/// `door` in one of its next two steps.
fn comes_through(entity: &Entity, door: BlockPos) -> bool {
  living_villager(entity)
    .is_some_and(|villager| villager.day.walk.leads_through(door))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::smart_village_tests::{
    give, hang_door, house, is_open,
  };
  use crate::entity_store::village_day::tests::{
    feet, live, put_bed, scene, settler, state,
  };
  use haiku_content::PlaceKind;
  use haiku_core::Rng;
  use haiku_world::World;

  /// The door of the tests, in the west wall of a house.
  const DOOR: BlockPos = BlockPos::new(6, 64, 8);

  /// A house at night with a closed door in its west wall and `n` beds, and
  /// a villager for each bed that comes in a row from the west.
  fn homecomers(n: i32) -> (World, Player, EntityStore, Vec<EntityId>) {
    let (mut world, player, mut store) = scene(12_100);
    house(&mut world, (6, 4), (14, 12));
    hang_door(&mut world, DOOR, 1, 0);
    let ids = (0..n)
      .map(|i| {
        let bed = BlockPos::new(11, 64, 6 + 2 * i);
        put_bed(&mut world, bed);
        let x = 3.5 - 1.5 * f64::from(i);
        let id = settler(&mut store, &world, x, 8.5);
        give(&mut store, id, PlaceKind::Bed, bed);
        id
      })
      .collect();
    (world, player, store, ids)
  }

  /// Whether the box of `id` is in the doorway.
  fn in_doorway(store: &EntityStore, id: EntityId) -> bool {
    let body = &store.get(id).expect("in the store").body;
    body.aabb().intersects(&doorway(DOOR))
  }

  #[test]
  fn r577_a_door_is_closed_within_10_ticks_of_leaving_the_doorway() {
    // Villager document 16.4.
    let (mut world, mut player, mut store, ids) = homecomers(1);
    let mut rng = Rng::new(5);
    let (mut came, mut left, mut closed) = (None, None, None);
    for tick in 0..300 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let inside = in_doorway(&store, ids[0]);
      if inside {
        came = came.or(Some(tick));
        assert_eq!(is_open(&world, DOOR), 1, "it is in the doorway");
      } else if came.is_some() {
        left = left.or(Some(tick));
      }
      if left.is_some() && is_open(&world, DOOR) == 0 {
        closed = closed.or(Some(tick));
      }
    }
    let left = left.expect("it went through");
    let closed = closed.expect("the door is closed");
    assert!((1..=10).contains(&(closed - left)), "{left} to {closed}");
    assert!(state(&store, ids[0]).is_asleep());
    assert!(store.doors.is_empty(), "nobody watches it any more");
  }

  #[test]
  fn r577_a_door_waits_for_the_villager_that_follows() {
    // Villager document 16.4. The second one comes a block and a half behind
    // the first. The door moves twice in all.
    let (mut world, mut player, mut store, ids) = homecomers(2);
    let mut rng = Rng::new(5);
    let (mut moves, mut was) = (0, 0);
    for _ in 0..400 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let now = is_open(&world, DOOR);
      moves += u32::from(now != was);
      was = now;
    }
    for id in ids {
      let at = feet(&store, id);
      assert!(state(&store, id).is_asleep(), "{id:?} is at {at:?}");
    }
    assert_eq!((moves, was), (2, 0), "opened once and closed once");
  }

  #[test]
  fn r577_the_door_of_a_villager_that_is_gone_is_closed() {
    let (mut world, mut player, mut store, ids) = homecomers(1);
    let mut rng = Rng::new(5);
    for _ in 0..200 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      if in_doorway(&store, ids[0]) {
        break;
      }
    }
    assert_eq!(is_open(&world, DOOR), 1);
    store.remove(ids[0]);
    live(&mut store, &mut world, &mut player, &mut rng, 5);
    assert_eq!(is_open(&world, DOOR), 0);
  }
}
