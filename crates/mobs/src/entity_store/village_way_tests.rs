//! The R577 checks that let villagers find their ways by the rules of the
//! switch "Smarter villagers": the acceptance tests S2, S3, S5, S7, S9, S11,
//! S14 and S15 of the villager document (16.12), and the rules for beds and
//! job sites of 16.7.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  Activity, BlockKind, Content, Half, Job, PlaceKind, Profession,
  PropertyKey, RockKind, WoodType,
};
use haiku_core::{BlockPos, EntityId, Rng, Vec3};
use haiku_items::{PlayerInventory, TradeList, TradeTerms};
use haiku_player::Player;
use haiku_world::{WeatherKind, World};

use super::smart_village_tests::{dig, give, hang_door, house};
use super::village_day::tests::{
  feet, live, mob, put, put_bed, scene, set, settler, state, wall_in, BED,
};
use super::village_talk::tests::own;
use super::EntityStore;
use crate::errand::Errand;
use crate::goal::Goal;
use crate::stand::feet_cell;
use crate::villager::commute::Commute;
use crate::villager::tests::cleric_trades;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The block the tests build with.
const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Builds a wall two stones high over the columns from `low` to `high`,
/// each a pair of x and z.
fn wall(w: &mut World, low: (i32, i32), high: (i32, i32)) {
  for x in low.0..=high.0 {
    for z in low.1..=high.1 {
      for y in [64, 65] {
        put(w, BlockPos::new(x, y, z), STONE);
      }
    }
  }
}

/// Has the villager `id` stand where it is in the wander period.
fn stand(store: &mut EntityStore, id: EntityId) {
  let day = &mut own(store, id).day;
  day.activity = Some(Activity::Wander);
  day.idle_until = u64::MAX;
}

/// Whether the boxes of the creatures `one` and `two` meet.
fn collide(store: &EntityStore, one: EntityId, two: EntityId) -> bool {
  let area = |id: EntityId| {
    let body = &store.get(id).expect("in the store").body;
    body.aabb()
  };
  area(one).intersects(&area(two))
}

/// Runs up to `n` ticks, until `done` says that it is enough. Returns
/// whether it did.
fn live_on_until(
  (store, world, player): (&mut EntityStore, &mut World, &mut Player),
  n: u32,
  mut done: impl FnMut(&EntityStore) -> bool,
) -> bool {
  let mut rng = Rng::new(5);
  (0..n).any(|_| {
    live(store, world, player, &mut rng, 1);
    done(store)
  })
}

/// Two clerics, the bed of each beside the job site of the other one, that
/// believe that they walk `cells` cells between the two. Returns them and
/// the head halves of their beds.
fn far_sleepers(
  store: &mut EntityStore,
  world: &mut World,
  cells: usize,
) -> ([EntityId; 2], [BlockPos; 2]) {
  let sites = [0, 20].map(|x| BlockPos::new(x, 64, 4));
  let beds = [20, 0].map(|x| BlockPos::new(x, 64, 8));
  let ids = [0, 1].map(|i: usize| {
    let (site, bed) = (sites[i], beds[i]);
    put(world, site, BlockKind::BrewingStand);
    put_bed(world, bed);
    let id = settler(store, world, 6.5 + 2.0 * i as f64, 14.5);
    give(store, id, PlaceKind::Bed, bed);
    give(store, id, PlaceKind::JobSite(Profession::Cleric), site);
    let villager = own(store, id);
    villager.set_trades(cleric_trades());
    villager.day.commute = Some(Commute { bed, site, cells });
    id
  });
  (ids, beds)
}

/// Sells the first offer of `list` until it is locked.
fn sell_out(mut list: TradeList, terms: &TradeTerms) -> TradeList {
  let c = Content::get();
  while !list.offers()[0].sold_out() {
    let mut inv = PlayerInventory::new();
    for stack in list.offers()[0].payment(terms, c) {
      assert!(inv.insert(stack, c).is_none(), "the payment fits");
    }
    list
      .trade(0, terms, &mut inv, c, &mut Rng::new(1))
      .expect("the price is held");
  }
  list
}

/// A cellar under the floor of the field, with a room of 7 by 7 cells three
/// high whose floor's top is at y 56, and a ladder from there up to the
/// surface at the column (8, 8).
fn cellar(w: &mut World) {
  for x in 4..=12 {
    for z in 4..=12 {
      let inside = (5..=11).contains(&x) && (5..=11).contains(&z);
      for y in 55..=61 {
        let air = inside && (56..=58).contains(&y);
        let kind = if air { BlockKind::Air } else { STONE };
        put(w, BlockPos::new(x, y, z), kind);
      }
    }
  }
  for y in 56..=63 {
    // It hangs at the south side of its cells.
    put(w, BlockPos::new(8, y, 9), STONE);
    put(w, BlockPos::new(8, y, 8), BlockKind::Ladder);
  }
}

/// A stair block at `at` that rises to the side `facing`.
fn put_stair(w: &mut World, at: BlockPos, facing: u8) {
  let blocks = &Content::get().blocks;
  let mut stair = blocks.default_state(BlockKind::WoodStairs(WoodType::Oak));
  for (key, value) in [
    (PropertyKey::HorizontalFacing, facing),
    (PropertyKey::Half, Half::Bottom.index()),
  ] {
    stair = blocks.with_value(stair, key, value);
  }
  set(w, at, stair);
}

/// A house with three floors over the columns from (6, 5) to (13, 11), a
/// door in its west wall, two flights of stairs, and a bed on the third
/// floor. Returns the head half of the bed.
fn tower(w: &mut World) -> BlockPos {
  house(w, (6, 5), (13, 11));
  for x in 6..=13 {
    for z in 5..=11 {
      let side = x == 6 || x == 13 || z == 5 || z == 11;
      for y in 66..=73 {
        let first = y == 66 && !((7..=9).contains(&x) && z == 6);
        let second = y == 69 && !((9..=11).contains(&x) && z == 10);
        let solid = side || first || second || y == 73;
        let kind = if solid { STONE } else { BlockKind::Air };
        put(w, BlockPos::new(x, y, z), kind);
      }
    }
  }
  hang_door(w, BlockPos::new(6, 64, 8), 1, 0);
  for i in 0..3 {
    put_stair(w, BlockPos::new(8 + i, 64 + i, 6), 1);
    put_stair(w, BlockPos::new(10 - i, 67 + i, 10), 3);
  }
  let bed = BlockPos::new(9, 70, 7);
  put_bed(w, bed);
  bed
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r577_test_s2_a_villager_drops_only_into_a_pit_with_a_way_out() {
  // Three cells deep and right across the field. Steps lead out of it to
  // the bell, and to the bed as well, or not.
  for way_back in [true, false] {
    let (mut world, mut player, mut store) = scene(9_100);
    for z in -32..48 {
      for x in 6..=8 {
        dig(&mut world, x, z, 3);
      }
    }
    let mut steps = vec![(8, 61, 12), (8, 61, 13), (8, 62, 13)];
    if way_back {
      steps.extend([(6, 61, -6), (6, 61, -7), (6, 62, -7)]);
    }
    for (x, y, z) in steps {
      put(&mut world, BlockPos::new(x, y, z), STONE);
    }
    let bell = BlockPos::new(14, 64, 8);
    put(&mut world, bell, BlockKind::Bell);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 2.5, 8.5);
    give(&mut store, id, PlaceKind::Bell, bell);
    give(&mut store, id, PlaceKind::Bed, BED);
    let health = mob(&mut store, id).health;
    let mut low = false;
    let there = live_on_until(
      (&mut store, &mut world, &mut player),
      700,
      |store| {
        let at = feet(store, id);
        low = low || at.y < 62.0;
        at.y > 63.5 && (at - bell.center()).length() < 4.6
      },
    );
    assert_eq!((low, there), (way_back, way_back), "way back {way_back}");
    if way_back {
      world.clock.set(12_100);
      let sleeps = live_on_until(
        (&mut store, &mut world, &mut player),
        900,
        |store| state(store, id).is_asleep(),
      );
      assert!(sleeps, "it is at {:?}", feet(&store, id));
    }
    assert_eq!(mob(&mut store, id).health, health, "no drop hurts it");
  }
}

#[test]
fn r577_test_s3_a_villager_in_a_pit_shows_the_sign_until_a_block_helps() {
  // The pit is 2 by 1 cells and two deep: one block frees nobody from a pit
  // of three.
  let (mut world, mut player, mut store) = scene(13_000);
  let mut rng = Rng::new(5);
  put_bed(&mut world, BED);
  let id = settler(&mut store, &world, 6.5, 9.5);
  give(&mut store, id, PlaceKind::Bed, BED);
  live(&mut store, &mut world, &mut player, &mut rng, 200);
  assert!(state(&store, id).is_asleep());
  for x in [8, 9] {
    dig(&mut world, x, 8, 2);
  }
  let entity = store.get_mut(id).expect("in the store");
  entity.body.pos = Vec3::new(8.5, 62.0, 8.5);
  let shown = live_on_until(
    (&mut store, &mut world, &mut player),
    300,
    |store| state(store, id).is_stranded(),
  );
  assert!(shown, "it shows the sign");
  live(&mut store, &mut world, &mut player, &mut rng, 200);
  assert!(state(&store, id).is_stranded(), "it goes on");
  assert_eq!(state(&store, id).places().bed, Some(BED), "still its own");
  let at = feet(&store, id);
  assert!(at.y < 62.1, "nothing lets it out: {at:?}");
  // A block on the floor beside it is a step.
  let x = if feet_cell(at).x == 8 { 9 } else { 8 };
  put(&mut world, BlockPos::new(x, 62, 8), STONE);
  let home = live_on_until(
    (&mut store, &mut world, &mut player),
    400,
    |store| state(store, id).is_asleep(),
  );
  assert!(home, "it is at {:?}", feet(&store, id));
  assert!(!state(&store, id).is_stranded(), "the sign ends");
}

#[test]
fn r577_test_s5_a_villager_sleeps_on_the_third_floor_every_night() {
  let (mut world, mut player, mut store) = scene(12_050);
  let mut rng = Rng::new(5);
  let bed = tower(&mut world);
  let id = settler(&mut store, &world, 2.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, bed);
  for night in 0..3 {
    let sleeps = live_on_until(
      (&mut store, &mut world, &mut player),
      900,
      |store| state(store, id).is_asleep(),
    );
    let at = feet(&store, id);
    assert!(sleeps, "night {night}: it is at {at:?}");
    assert!((at.y - 70.5625).abs() < 1e-9, "on the third floor");
    // The next morning, in which it walks about, and the next evening.
    world.clock.set(24_000 * (night + 1) + 100);
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert!(!state(&store, id).is_asleep());
    world.clock.set(24_000 * (night + 1) + 12_050);
  }
}

#[test]
fn r577_test_s7_a_villager_walks_around_a_sleeper_to_its_bed() {
  // Three beds in a row, with a free lane beside them. The straight way
  // leads over the beds.
  let (mut world, mut player, mut store) = scene(12_100);
  let mut rng = Rng::new(5);
  wall(&mut world, (3, 7), (12, 7));
  wall(&mut world, (3, 11), (12, 11));
  let beds = [4, 7, 10].map(|x| BlockPos::new(x, 64, 8));
  for bed in beds {
    put_bed(&mut world, bed);
  }
  let sleeper = settler(&mut store, &world, 7.5, 9.5);
  give(&mut store, sleeper, PlaceKind::Bed, beds[1]);
  live(&mut store, &mut world, &mut player, &mut rng, 60);
  assert!(state(&store, sleeper).is_asleep());
  let id = settler(&mut store, &world, 0.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, beds[2]);
  let sleeps = live_on_until(
    (&mut store, &mut world, &mut player),
    400,
    |store| {
      assert!(!collide(store, id, sleeper), "at {:?}", feet(store, id));
      state(store, id).is_asleep()
    },
  );
  assert!(sleeps, "it is at {:?}", feet(&store, id));
  assert!(state(&store, sleeper).is_asleep(), "it was not woken");
}

#[test]
fn r577_test_s9_two_that_meet_in_a_corridor_get_past_each_other() {
  // The corridor is one cell wide and ten long, and the only way through a
  // wall. The bed of each is beyond the other end.
  let (mut world, mut player, mut store) = scene(12_100);
  wall(&mut world, (2, 7), (11, 7));
  wall(&mut world, (2, 9), (11, 9));
  wall(&mut world, (6, -32), (6, 7));
  wall(&mut world, (6, 9), (6, 47));
  let east = BlockPos::new(15, 64, 8);
  let west = BlockPos::new(-5, 64, 8);
  for bed in [east, west] {
    put_bed(&mut world, bed);
  }
  let one = settler(&mut store, &world, -0.5, 8.5);
  give(&mut store, one, PlaceKind::Bed, east);
  let two = settler(&mut store, &world, 13.5, 8.5);
  give(&mut store, two, PlaceKind::Bed, west);
  let mut made_way = false;
  let done = live_on_until(
    (&mut store, &mut world, &mut player),
    400,
    |store| {
      assert!(!collide(store, one, two), "at {:?}", feet(store, one));
      let folk = [one, two].map(|id| state(store, id));
      made_way = made_way || folk.iter().any(|v| v.day.yields.is_some());
      folk.iter().all(|villager| villager.is_asleep())
    },
  );
  let at = [one, two].map(|id| feet(&store, id));
  assert!(done, "they are at {at:?}");
  assert!(made_way, "one of them backed up");
}

#[test]
fn r577_a_standing_villager_steps_out_of_the_only_way() {
  // Villager document 16.6.
  let (mut world, mut player, mut store) = scene(100);
  wall(&mut world, (2, 7), (11, 7));
  wall(&mut world, (2, 9), (11, 9));
  wall(&mut world, (6, -32), (6, 7));
  wall(&mut world, (6, 9), (6, 47));
  let id = settler(&mut store, &world, -1.5, 8.5);
  let idler = settler(&mut store, &world, 6.5, 8.5);
  for one in [id, idler] {
    stand(&mut store, one);
  }
  let end = BlockPos::new(14, 64, 8);
  let errand = Errand::to(Goal::Cell(end));
  own(&mut store, id).day.walk.head_for(Some(errand));
  let there = live_on_until(
    (&mut store, &mut world, &mut player),
    400,
    |store| {
      assert!(!collide(store, id, idler), "at {:?}", feet(store, id));
      feet_cell(feet(store, id)) == end
    },
  );
  assert!(there, "it is at {:?}", feet(&store, id));
}

#[test]
fn r577_test_s11_the_villager_near_a_new_lectern_becomes_the_librarian() {
  let (mut world, mut player, mut store) = scene(100);
  let mut rng = Rng::new(5);
  let far = settler(&mut store, &world, 18.5, 8.5);
  let near = settler(&mut store, &world, 6.5, 8.5);
  for id in [far, near] {
    stand(&mut store, id);
  }
  live(&mut store, &mut world, &mut player, &mut rng, 5);
  let lectern = BlockPos::new(8, 64, 8);
  put(&mut world, lectern, BlockKind::Lectern);
  store.note_block_placed(lectern, &world);
  live(&mut store, &mut world, &mut player, &mut rng, 100);
  let librarian = Job::Profession(Profession::Librarian);
  assert_eq!(state(&store, near).job(), librarian);
  assert_eq!(state(&store, far).job(), Job::Unemployed);
}

#[test]
fn r577_the_first_claim_lasts_100_ticks_and_the_nearest_has_it() {
  // Villager document 16.7, "The player's choice counts". The bed is told by
  // its foot half, where the player sets it.
  let (mut world, mut player, mut store) = scene(100);
  let mut rng = Rng::new(5);
  let [far, second, first] = [14.5, 6.5, 5.5].map(|x| {
    let id = settler(&mut store, &world, x, 8.5);
    stand(&mut store, id);
    id
  });
  live(&mut store, &mut world, &mut player, &mut rng, 1);
  let bed = BlockPos::new(3, 64, 8);
  put_bed(&mut world, bed);
  store.note_block_placed(bed.add(1, 0, 0), &world);
  let now = world.game_time;
  let may = |store: &EntityStore, now: u64| {
    [first, second, far].map(|id| store.may_claim(id, bed, now))
  };
  assert_eq!(may(&store, now), [true, false, false]);
  assert_eq!(may(&store, now + 99), [true, false, false]);
  assert_eq!(may(&store, now + 100), [true, true, true]);
  own(&mut store, first).day.shun(bed, now, 1_200);
  assert_eq!(may(&store, now)[1..], [true, false], "the next one");
  own(&mut store, second).places.bed = Some(BED);
  assert!(may(&store, now)[2], "nobody near can use it");
  // A bell and any other block are free for all.
  let bell = BlockPos::new(8, 64, 8);
  put(&mut world, bell, BlockKind::Bell);
  store.note_block_placed(bell, &world);
  assert!(store.may_claim(far, bell, now));
}

#[test]
fn r577_test_s14_a_villager_in_a_cell_works_and_shows_no_sign() {
  // A trading hall: a cell of 1 by 1 with its lectern in front.
  let (mut world, mut player, mut store) = scene(1_900);
  let mut rng = Rng::new(5);
  let cell = BlockPos::new(8, 64, 8);
  wall(&mut world, (7, 7), (9, 9));
  for y in [64, 65] {
    put(&mut world, BlockPos::new(8, y, 8), BlockKind::Air);
  }
  let lectern = BlockPos::new(9, 64, 8);
  put(&mut world, lectern, BlockKind::Lectern);
  let id = settler(&mut store, &world, 8.5, 8.5);
  let restocked = |store: &EntityStore| {
    let list = state(store, id).trades().expect("it has a job");
    list.offers().iter().all(|offer| offer.uses() == 0)
  };
  live(&mut store, &mut world, &mut player, &mut rng, 200);
  let librarian = Job::Profession(Profession::Librarian);
  assert_eq!(state(&store, id).job(), librarian);
  let home = state(&store, id).land().expect("it is settled");
  let terms = TradeTerms::new(home, world.rules.trade_switches());
  // Two restocks are left on the first day, 2,400 ticks apart.
  for _ in 0..2 {
    let list = state(&store, id).trades().cloned().expect("a job");
    let list = sell_out(list, &terms);
    let now = world.game_time;
    assert!(store.end_trade(id, list, 2, now));
    assert!(!restocked(&store));
    for _ in 0..5_000 {
      live(&mut store, &mut world, &mut player, &mut rng, 1);
      let villager = state(&store, id);
      assert!(!villager.is_stranded());
      assert_eq!(feet_cell(feet(&store, id)), cell);
    }
    assert!(restocked(&store));
  }
  assert_eq!(state(&store, id).places().site, Some(lectern));
}

#[test]
fn r577_test_s15_nobody_climbs_out_of_a_cellar_with_all_its_places() {
  // From the work of the day to the night.
  let (mut world, mut player, mut store) = scene(1_500);
  let mut rng = Rng::new(5);
  cellar(&mut world);
  for (x, y, z) in [(6, 56, 6), (10, 56, 6)] {
    put_bed(&mut world, BlockPos::new(x, y, z));
  }
  for z in [8, 10] {
    put(&mut world, BlockPos::new(11, 56, z), BlockKind::Lectern);
  }
  let bell = BlockPos::new(5, 56, 10);
  put(&mut world, bell, BlockKind::Bell);
  let ids = [6.5, 9.5].map(|x| {
    let id = settler(&mut store, &world, x, 7.5);
    let entity = store.get_mut(id).expect("in the store");
    entity.body.pos.y = 56.0;
    id
  });
  for _ in 0..12_000 {
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    for id in ids {
      let at = feet(&store, id);
      assert!(at.y < 60.0, "{id:?} climbs out, at {at:?}");
    }
  }
  for id in ids {
    let villager = state(&store, id);
    let held = villager.places();
    assert!(held.bed.is_some() && held.site.is_some());
    assert_eq!(held.bell, Some(bell));
    assert!(villager.is_asleep());
  }
}

#[test]
fn r577_test_s15_a_villager_climbs_down_to_its_bed_and_up_again() {
  // Villager document 16.4: "only to reach a claimed place".
  let (mut world, mut player, mut store) = scene(12_100);
  cellar(&mut world);
  let low = BlockPos::new(6, 56, 6);
  put_bed(&mut world, low);
  let id = settler(&mut store, &world, 2.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, low);
  let health = mob(&mut store, id).health;
  let sleeps = live_on_until(
    (&mut store, &mut world, &mut player),
    500,
    |store| state(store, id).is_asleep(),
  );
  let at = feet(&store, id);
  assert!(sleeps && at.y < 57.0, "it is at {at:?}");
  // The bell is up in the field.
  let bell = BlockPos::new(2, 64, 2);
  put(&mut world, bell, BlockKind::Bell);
  give(&mut store, id, PlaceKind::Bell, bell);
  world.clock.set(24_000 + 9_100);
  let up = live_on_until(
    (&mut store, &mut world, &mut player),
    500,
    |store| (feet(store, id) - bell.center()).length() < 4.6,
  );
  assert!(up, "it is at {:?}", feet(&store, id));
  assert_eq!(mob(&mut store, id).health, health, "no fall hurts it");
}

#[test]
fn r577_a_storm_sends_nobody_up_the_ladder_of_a_cellar() {
  // Villager document 16.4: "only to reach a claimed place, to flee, or to
  // leave a trap". The nearest shelter is a house up in the field.
  let (mut world, mut player, mut store) = scene(2_500);
  let mut rng = Rng::new(5);
  world.weather.set(WeatherKind::Thunder, Some(10_000), &mut rng);
  cellar(&mut world);
  house(&mut world, (14, 5), (20, 11));
  hang_door(&mut world, BlockPos::new(14, 64, 8), 1, 0);
  let id = settler(&mut store, &world, 6.5, 7.5);
  let entity = store.get_mut(id).expect("in the store");
  entity.body.pos.y = 56.0;
  for _ in 0..300 {
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let at = feet(&store, id);
    assert!(at.y < 60.0, "it climbs out, at {at:?}");
  }
  let day = &state(&store, id).day;
  assert!(day.storm && day.haven.is_none(), "it waits under a roof");
}

#[test]
fn r577_the_sign_ends_when_the_switch_goes_off() {
  // Villager document 2: section 16 applies while its switch is on.
  for careful in [true, false] {
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 8.5, 8.5);
    give(&mut store, id, PlaceKind::Bed, BED);
    own(&mut store, id).sign_since = Some(world.game_time);
    world.rules.smarter_villagers = careful;
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert_eq!(state(&store, id).is_stranded(), careful);
  }
}

#[test]
fn r577_the_nearest_job_site_is_the_nearest_to_walk_to() {
  // Villager document 16.7. The first lectern is 6 cells away behind a long
  // wall, the second one 10 cells in the open.
  let (mut world, mut player, mut store) = scene(2_500);
  let mut rng = Rng::new(5);
  wall(&mut world, (6, 0), (6, 16));
  let behind = BlockPos::new(8, 64, 8);
  let open = BlockPos::new(2, 64, 18);
  for at in [behind, open] {
    put(&mut world, at, BlockKind::Lectern);
  }
  let id = settler(&mut store, &world, 2.5, 8.5);
  live(&mut store, &mut world, &mut player, &mut rng, 10);
  let wanted = state(&store, id).places().wanted.map(|site| site.at);
  assert_eq!(wanted, Some(open));
}

#[test]
fn r577_a_claim_ends_when_the_way_to_the_job_site_is_lost() {
  // Villager document 16.7: "instead of after 1,200 ticks".
  let (mut world, mut player, mut store) = scene(2_500);
  let mut rng = Rng::new(5);
  let lectern = BlockPos::new(12, 64, 8);
  put(&mut world, lectern, BlockKind::Lectern);
  let id = settler(&mut store, &world, 2.5, 8.5);
  live(&mut store, &mut world, &mut player, &mut rng, 10);
  assert!(state(&store, id).places().wanted.is_some());
  wall_in(&mut world, lectern);
  live(&mut store, &mut world, &mut player, &mut rng, 200);
  assert_eq!(state(&store, id).places().wanted, None);
  let place = PlaceKind::JobSite(Profession::Librarian);
  assert!(store.has_room_at(lectern, place), "it is free for others");
}

#[test]
fn r577_a_villager_that_cannot_reach_its_bed_takes_another_one() {
  // Villager document 16.7, "No bed in reach at night".
  let (mut world, mut player, mut store) = scene(12_100);
  let closed = BlockPos::new(12, 64, 12);
  put_bed(&mut world, closed);
  wall_in(&mut world, closed);
  wall_in(&mut world, closed.add(1, 0, 0));
  put_bed(&mut world, BED);
  let id = settler(&mut store, &world, 8.5, 8.5);
  give(&mut store, id, PlaceKind::Bed, closed);
  let sleeps = live_on_until(
    (&mut store, &mut world, &mut player),
    400,
    |store| state(store, id).is_asleep(),
  );
  assert!(sleeps, "it is at {:?}", feet(&store, id));
  assert_eq!(state(&store, id).places().bed, Some(BED));
  assert!(store.has_room_at(closed, PlaceKind::Bed), "it gave that up");
}

#[test]
fn r577_a_locked_offer_ends_a_stroll_at_work() {
  // Villager document 16.7, "Restocking first".
  let (mut world, mut player, mut store) = scene(2_500);
  let mut rng = Rng::new(5);
  let site = BlockPos::new(12, 64, 8);
  put(&mut world, site, BlockKind::BrewingStand);
  let id = settler(&mut store, &world, 4.5, 8.5);
  give(
    &mut store,
    id,
    PlaceKind::JobSite(Profession::Cleric),
    site,
  );
  live(&mut store, &mut world, &mut player, &mut rng, 1);
  let home = state(&store, id).land().expect("it is settled");
  let terms = TradeTerms::new(home, world.rules.trade_switches());
  let villager = own(&mut store, id);
  villager.places.site = Some(site);
  villager.set_trades(sell_out(cleric_trades(), &terms));
  let stroll = Errand::stroll(BlockPos::new(-12, 64, 8));
  villager.day.walk.head_for(Some(stroll));
  live(&mut store, &mut world, &mut player, &mut rng, 25);
  let goal = state(&store, id).day.walk.goal();
  assert_eq!(goal, Some(Goal::AtSite(site)));
  live(&mut store, &mut world, &mut player, &mut rng, 200);
  let list = state(&store, id).trades().expect("a cleric trades");
  assert!(list.offers().iter().all(|offer| offer.uses() == 0));
}

#[test]
fn r577_two_villagers_swap_beds_when_both_walks_become_shorter() {
  // Villager document 16.7: "by at least 8 cells in total". Each bed is
  // beside the job site of the other one. The walks are given as 20 cells
  // each, and as 8, where a swap would save nothing.
  for (cells, swaps) in [(20, true), (8, false)] {
    let (mut world, mut player, mut store) = scene(11_000);
    let mut rng = Rng::new(5);
    let (ids, beds) = far_sleepers(&mut store, &mut world, cells);
    live(&mut store, &mut world, &mut player, &mut rng, 2);
    let held = ids.map(|id| state(&store, id).places().bed);
    let want = if swaps { [beds[1], beds[0]] } else { beds };
    assert_eq!(held, want.map(Some), "{cells} cells");
    for (id, bed) in ids.into_iter().zip(want) {
      assert!(store.claims.holds(bed, id));
      let walk = state(&store, id).day.commute.expect("it is known");
      assert_eq!((walk.bed, walk.cells < 8), (bed, swaps));
    }
  }
}

#[test]
fn r577_nobody_swaps_a_bed_that_another_one_holds_by_now() {
  // The player broke the bed of the first villager and set it again, and a
  // third one has claimed it before the first one noticed.
  let (mut world, mut player, mut store) = scene(11_000);
  let mut rng = Rng::new(5);
  let (ids, beds) = far_sleepers(&mut store, &mut world, 20);
  let third = settler(&mut store, &world, 12.5, 14.5);
  store.claims.release(beds[0], ids[0]);
  give(&mut store, third, PlaceKind::Bed, beds[0]);
  live(&mut store, &mut world, &mut player, &mut rng, 2);
  assert_eq!(state(&store, third).places().bed, Some(beds[0]));
  assert!(store.claims.holds(beds[0], third));
  assert_eq!(state(&store, ids[1]).places().bed, Some(beds[1]));
  assert!(store.claims.holds(beds[1], ids[1]));
}
