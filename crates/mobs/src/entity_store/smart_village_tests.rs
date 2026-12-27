//! The R577 checks that let villagers live by the rules of the switch
//! "Smarter villagers": the acceptance tests S1, S4, S6, S8, S10, S13 and
//! S16 of the villager document (16.12), and the cells of 16.3 in which
//! nobody stands still.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Activity, BlockKind, Content, Half, Job, PlaceKind, Profession,
  PropertyKey, RockKind, WoodType,
};
use haiku_core::{BlockPos, EntityId, Rng, Vec3};
use haiku_player::Player;
use haiku_world::World;

use super::village_day::tests::{
  feet, live, put, put_bed, scene, set, settler, state, BED,
};
use super::village_talk::tests::own;
use super::EntityStore;
use crate::goal::Goal;
use crate::nav_view::NavView;
use crate::stand::{feet_cell, Stand};
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The block the tests build with.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

/// The ticks of a day.
const DAY: u32 = 24_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Digs a hole into the floor of the field at the column (`x`, `z`), `deep`
/// cells deep, with a floor of its own.
pub(super) fn dig(w: &mut World, x: i32, z: i32, deep: i32) {
  for y in 64 - deep..64 {
    put(w, BlockPos::new(x, y, z), BlockKind::Air);
  }
  put(w, BlockPos::new(x, 63 - deep, z), STONE);
}

/// Builds a house of stone over the columns from (`low.0`, `low.1`) to
/// (`high.0`, `high.1`), its walls included: two cells of room under a roof.
pub(super) fn house(w: &mut World, low: (i32, i32), high: (i32, i32)) {
  for x in low.0..=high.0 {
    for z in low.1..=high.1 {
      put(w, BlockPos::new(x, 66, z), STONE);
      if x == low.0 || x == high.0 || z == low.1 || z == high.1 {
        for y in [64, 65] {
          put(w, BlockPos::new(x, y, z), STONE);
        }
      }
    }
  }
}

/// Sets an oak door with its lower half at `at`, which faces `facing`, has
/// its hinge on the left, and is `open` when that is 1.
pub(super) fn hang_door(w: &mut World, at: BlockPos, facing: u8, open: u8) {
  let blocks = &Content::get().blocks;
  let mut door =
    blocks.default_state(BlockKind::WoodDoor(WoodType::Oak));
  for (key, value) in [
    (PropertyKey::HorizontalFacing, facing),
    (PropertyKey::Hinge, 0),
    (PropertyKey::Open, open),
  ] {
    door = blocks.with_value(door, key, value);
  }
  for (cell, half) in [(at, 0), (at.add(0, 1, 0), 1)] {
    let key = PropertyKey::DoubleBlockHalf;
    set(w, cell, blocks.with_value(door, key, half));
  }
}

/// The value of `PropertyKey::Open` of the door at `at`.
pub(super) fn is_open(w: &World, at: BlockPos) -> u8 {
  let s = w.block(at).expect("loaded");
  let open = w.content().blocks.value(s, PropertyKey::Open);
  open.expect("a door is open or closed")
}

/// Lets `id` hold the place of `kind` at `at`, as if it had claimed it.
pub(super) fn give(
  store: &mut EntityStore,
  id: EntityId,
  kind: PlaceKind,
  at: BlockPos,
) {
  assert!(store.claims.take(at, kind.room(), id));
  let places = &mut own(store, id).places;
  match kind {
    PlaceKind::Bed => places.bed = Some(at),
    PlaceKind::Bell => places.bell = Some(at),
    PlaceKind::JobSite(_) => places.site = Some(at),
  }
}

/// Whether the villager `id` stands where it may stand still.
fn stands_well(store: &EntityStore, w: &World, id: EntityId) -> bool {
  let view = NavView::new(w);
  let body = &store.get(id).expect("in the store").body;
  let stand = Stand::of_body(&view, body).expect("it stands on a floor");
  !stand.is_no_stop(&view)
}

/// Whether the villager `id` is on its way.
fn is_walking(store: &EntityStore, id: EntityId) -> bool {
  state(store, id).day.walk.state() == WalkState::Walking
}

/// Has the villager `id` stand where it is in the wander period, with no
/// errand of its own.
fn hold(store: &mut EntityStore, id: EntityId) {
  let day = &mut own(store, id).day;
  day.activity = Some(Activity::Wander);
  day.idle_until = u64::MAX;
}

/// Runs `n` ticks and checks after each of them that none of `ids` is below
/// the floor of the field.
fn live_on_the_field(
  (store, world, player): (&mut EntityStore, &mut World, &mut Player),
  ids: &[EntityId],
  n: u32,
) {
  let mut rng = Rng::new(5);
  for tick in 0..n {
    live(store, world, player, &mut rng, 1);
    for &id in ids {
      let at = feet(store, id);
      assert!(at.y > 63.5, "{id:?} fell to {at:?} in tick {tick}");
    }
  }
}

/// Test S1 for `n` ticks from the morning on: twenty pits one cell wide and
/// three deep, and ten villagers between them.
fn between_the_pits(n: u32) {
  let (mut world, mut player, mut store) = scene(100);
  for i in 0..5 {
    for j in 0..4 {
      dig(&mut world, 6 * i, 6 * j, 3);
    }
  }
  let ids: Vec<EntityId> = (0..10)
    .map(|k| {
      let x = 3.5 + 6.0 * f64::from(k % 5);
      let z = 3.5 + 6.0 * f64::from(k / 5);
      settler(&mut store, &world, x, z)
    })
    .collect();
  live_on_the_field((&mut store, &mut world, &mut player), &ids, n);
}

/// Test S10 for `n` ticks from the time of the gathering on: a bell three
/// cells from a chasm, and twenty villagers.
fn beside_the_cliff(n: u32) {
  let (mut world, mut player, mut store) = scene(9_000);
  for x in 12..=14 {
    for z in -32..48 {
      dig(&mut world, x, z, 10);
    }
  }
  put(&mut world, BlockPos::new(9, 64, 8), BlockKind::Bell);
  let ids: Vec<EntityId> = (0..20)
    .map(|k| {
      let x = 1.5 + 2.0 * f64::from(k % 5);
      let z = 1.5 + 3.0 * f64::from(k / 5);
      settler(&mut store, &world, x, z)
    })
    .collect();
  live_on_the_field((&mut store, &mut world, &mut player), &ids, n);
  // Each has a cell of its own within 8 cells (16.6), and may have made a
  // step or two to the side for another one.
  let near = ids.iter().filter(|&&id| {
    let away = feet(&store, id) - BlockPos::new(9, 64, 8).center();
    away.length() < 10.5
  });
  assert!(n >= DAY || near.count() == 20, "they gather at the bell");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r577_test_s1_nobody_walks_into_a_pit() {
  between_the_pits(4_000);
}

#[test]
#[ignore = "five days take minutes"]
fn r577_test_s1_nobody_walks_into_a_pit_in_five_days() {
  between_the_pits(5 * DAY);
}

#[test]
fn r577_test_s10_nobody_falls_from_the_cliff_beside_the_bell() {
  beside_the_cliff(1_900);
}

#[test]
#[ignore = "five days take minutes"]
fn r577_test_s10_nobody_falls_from_the_cliff_in_five_days() {
  beside_the_cliff(5 * DAY);
}

#[test]
fn r577_test_s4_a_villager_walks_around_an_open_trapdoor() {
  // A corridor three cells wide, with the shaft on the straight way.
  let (mut world, mut player, mut store) = scene(9_100);
  let mut rng = Rng::new(5);
  for x in 1..=14 {
    for y in [64, 65] {
      put(&mut world, BlockPos::new(x, y, 6), STONE);
      put(&mut world, BlockPos::new(x, y, 10), STONE);
    }
  }
  dig(&mut world, 7, 8, 3);
  let blocks = &Content::get().blocks;
  let mut lid =
    blocks.default_state(BlockKind::WoodTrapdoor(WoodType::Oak));
  for (key, value) in
    [(PropertyKey::Half, Half::Top.index()), (PropertyKey::Open, 1)]
  {
    lid = blocks.with_value(lid, key, value);
  }
  set(&mut world, BlockPos::new(7, 63, 8), lid);
  let bell = BlockPos::new(12, 64, 8);
  put(&mut world, bell, BlockKind::Bell);
  let id = settler(&mut store, &world, 3.5, 8.5);
  give(&mut store, id, PlaceKind::Bell, bell);
  let mut nearest = f64::INFINITY;
  for _ in 0..200 {
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let at = feet(&store, id);
    let cell = feet_cell(at);
    assert_ne!((cell.x, cell.z), (7, 8), "it is over the shaft: {at:?}");
    nearest = nearest.min((at - bell.center()).length());
  }
  assert!(nearest < 4.5, "{nearest} blocks from the bell");
}

#[test]
fn r577_test_s6_a_bed_behind_the_outer_wall_is_reached_by_the_door() {
  // The bed is behind the west wall, before which the villager stands. The
  // door is in the east wall.
  let (mut world, mut player, mut store) = scene(12_100);
  let mut rng = Rng::new(5);
  house(&mut world, (6, 5), (12, 11));
  let door = BlockPos::new(12, 64, 8);
  hang_door(&mut world, door, 1, 0);
  let bed = BlockPos::new(7, 64, 8);
  put_bed(&mut world, bed);
  let id = settler(&mut store, &world, 2.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, bed);
  let mut waits = 0;
  for _ in 0..500 {
    let before = feet(&store, id);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let at = feet(&store, id);
    let cell = feet_cell(at);
    let outside = cell.x == 5 && (5..=11).contains(&cell.z);
    let still = (at - before).length() < 0.01;
    waits = if outside && still { waits + 1 } else { 0 };
    assert!(waits < 40, "it waits at the wall, at {at:?}");
  }
  assert!(state(&store, id).is_asleep(), "at {:?}", feet(&store, id));
  assert_eq!(is_open(&world, door), 0, "it closed the door");
}

#[test]
fn r577_test_s8_a_door_that_is_placed_sideways_is_passed() {
  // Closed it stands along the way, and open across it. Its first state is
  // the one that it has in the end.
  for open in [0, 1] {
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    house(&mut world, (6, 5), (12, 11));
    let door = BlockPos::new(6, 64, 8);
    hang_door(&mut world, door, 0, open);
    let lectern = BlockPos::new(10, 64, 8);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 2.5, 8.5);
    let librarian = Job::Profession(Profession::Librarian);
    let mut moved = false;
    let mut done = false;
    for _ in 0..400 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let as_found = is_open(&world, door) == open;
      moved = moved || !as_found;
      done = state(&store, id).job() == librarian && as_found;
      if done {
        break;
      }
    }
    assert!(done, "open {open}: it is at {:?}", feet(&store, id));
    assert_eq!(moved, open == 1, "it moves the door only if it must");
  }
}

#[test]
fn r577_test_s13_a_villager_goes_around_a_raised_field() {
  // Villager document 16.3: "Walked on, never jumped or dropped onto." The
  // field across the way to the bell lies a cell higher, or level.
  for (y, crosses) in [(64, false), (63, true)] {
    let (mut world, mut player, mut store) = scene(9_100);
    let mut rng = Rng::new(5);
    for x in 6..=8 {
      for z in 2..=14 {
        put(&mut world, BlockPos::new(x, y, z), BlockKind::Farmland);
      }
    }
    let bell = BlockPos::new(14, 64, 8);
    put(&mut world, bell, BlockKind::Bell);
    let id = settler(&mut store, &world, 2.5, 8.5);
    give(&mut store, id, PlaceKind::Bell, bell);
    let (mut nearest, mut on_field) = (f64::INFINITY, false);
    for _ in 0..300 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let at = feet(&store, id);
      let cell = feet_cell(at);
      let over = (6..=8).contains(&cell.x) && (2..=14).contains(&cell.z);
      on_field = on_field || over;
      nearest = nearest.min((at - bell.center()).length());
    }
    assert!(nearest < 4.5, "{nearest} blocks from the bell");
    assert_eq!(on_field, crosses, "the field at y {y}");
  }
}

#[test]
fn r577_test_s16_a_villager_in_a_river_swims_ashore_and_goes_home() {
  // The river is five cells wide and three deep. One bank is level with the
  // water, the near one is two cells higher.
  let (mut world, mut player, mut store) = scene(13_000);
  let mut rng = Rng::new(5);
  for z in -32..48 {
    for x in 6..=10 {
      for y in 61..=63 {
        put(&mut world, BlockPos::new(x, y, z), BlockKind::Water);
      }
      put(&mut world, BlockPos::new(x, 60, z), STONE);
    }
    for (x, y) in [(5, 61), (11, 61), (11, 64), (11, 65)] {
      put(&mut world, BlockPos::new(x, y, z), STONE);
    }
  }
  put_bed(&mut world, BED);
  let id = settler(&mut store, &world, 2.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, BED);
  let entity = store.get_mut(id).expect("in the store");
  entity.body.pos = Vec3::new(9.5, 63.2, 8.5);
  entity.body.on_ground = false;
  live(&mut store, &mut world, &mut player, &mut rng, 5);
  let goal = state(&store, id).day.walk.goal();
  assert_eq!(goal, Some(Goal::Bank), "whatever it was about");
  live(&mut store, &mut world, &mut player, &mut rng, 395);
  let at = feet(&store, id);
  assert!(at.x < 6.0, "it is still in the river at {at:?}");
  assert!(state(&store, id).is_asleep(), "at home, at {at:?}");
}

#[test]
fn r577_a_villager_without_a_goal_leaves_a_no_stop_cell() {
  // Villager document 16.3. The first one stands on a rail, the second on a
  // bed, and the third in a closed cell with a rail, where nothing is
  // better.
  let (mut world, mut player, mut store) = scene(100);
  let mut rng = Rng::new(5);
  put(&mut world, BlockPos::new(8, 64, 8), BlockKind::Rail);
  put_bed(&mut world, BED);
  let cell = BlockPos::new(20, 64, 20);
  put(&mut world, cell, BlockKind::Rail);
  for (dx, dz) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
    for dy in [0, 1] {
      put(&mut world, cell.add(dx, dy, dz), STONE);
    }
  }
  let ids = [(8.5, 8.5), (20.5, 20.5)]
    .map(|(x, z)| settler(&mut store, &world, x, z));
  let sleeper = settler(&mut store, &world, 3.5, 10.5);
  let entity = store.get_mut(sleeper).expect("in the store");
  entity.body.pos = Vec3::new(3.5, 64.5625, 12.5);
  let all = [ids[0], ids[1], sleeper];
  for id in all {
    hold(&mut store, id);
  }
  live(&mut store, &mut world, &mut player, &mut rng, 60);
  let well = all.map(|id| stands_well(&store, &world, id));
  assert_eq!(well, [true, false, true]);
  let at = feet(&store, ids[0]);
  assert!((at - Vec3::new(8.5, 64.0, 8.5)).length() < 2.0, "a few steps");
}

#[test]
fn r577_a_villager_at_work_may_stand_in_a_no_stop_cell() {
  // Villager document 16.3: "A villager without a goal must not stand still
  // in any of these."
  let (mut world, mut player, mut store) = scene(100);
  let mut rng = Rng::new(5);
  put(&mut world, BlockPos::new(8, 64, 8), BlockKind::Rail);
  let id = settler(&mut store, &world, 8.5, 8.5);
  hold(&mut store, id);
  own(&mut store, id).day.stay(100);
  live(&mut store, &mut world, &mut player, &mut rng, 60);
  assert_eq!(feet_cell(feet(&store, id)), BlockPos::new(8, 64, 8));
  live(&mut store, &mut world, &mut player, &mut rng, 100);
  assert!(stands_well(&store, &world, id) || is_walking(&store, id));
}

#[test]
fn r577_with_the_switch_off_the_careful_rules_do_not_hold() {
  // Villager document 2. A villager on a rail stays there until the switch
  // is on.
  let (mut world, mut player, mut store) = scene(100);
  let mut rng = Rng::new(5);
  world.rules.smarter_villagers = false;
  put(&mut world, BlockPos::new(8, 64, 8), BlockKind::Rail);
  let id = settler(&mut store, &world, 8.5, 8.5);
  hold(&mut store, id);
  live(&mut store, &mut world, &mut player, &mut rng, 60);
  assert!(!store.desk.is_careful());
  assert!(!stands_well(&store, &world, id));
  world.rules.smarter_villagers = true;
  live(&mut store, &mut world, &mut player, &mut rng, 60);
  assert!(store.desk.is_careful() && stands_well(&store, &world, id));
}
