//! The R577 checks that let villagers go indoors, flee and mind the player
//! by the rules of the switch "Smarter villagers": the acceptance test S12
//! of the villager document (16.12), and the rules of 16.8 and 16.9, each
//! with the switch on and off.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, ItemKind, Job, MobKind, PlaceKind, Profession,
  RockKind,
};
use haiku_core::{BlockPos, Rng, Vec3};
use haiku_items::{Hand, ItemStack};
use haiku_world::{WeatherKind, World};

use super::alarms::tests::{beast, NIGHT};
use super::smart_village_tests::{give, hang_door, house, is_open};
use super::village_day::tests::{
  feet, live, mob, put, put_bed, scene, settler, state, BED,
};
use super::village_talk::tests::{own, stander};
use crate::errand::Errand;
use crate::stand::feet_cell;
use crate::stand::tests::villager_body;
use crate::villager::tests::cleric_trades;
use crate::villager::Villager;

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

/// Builds a closed house of 7 by 7 cells inside, with a door in its west
/// wall in the column (6, 8), and a lone roof that is nearer to the
/// villagers of the tests, which come from the west.
fn shelter(w: &mut World) {
  house(w, (6, 4), (14, 12));
  hang_door(w, BlockPos::new(6, 64, 8), 1, 0);
  put(w, BlockPos::new(2, 66, 6), STONE);
}

/// Whether the feet `at` are inside that house.
fn is_inside(at: Vec3) -> bool {
  let cell = feet_cell(at);
  (7..=13).contains(&cell.x) && (5..=11).contains(&cell.z)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn r577_a_villager_is_in_bed_when_the_rest_period_begins() {
  // Villager document 16.8. Its bed is 34 cells away, so it sets out some
  // 370 ticks before tick 12,000.
  for careful in [true, false] {
    let (mut world, mut player, mut store) = scene(11_500);
    let mut rng = Rng::new(5);
    world.rules.smarter_villagers = careful;
    put_bed(&mut world, BED);
    let id = stander(&mut store, &world, 33.5);
    give(&mut store, id, PlaceKind::Bed, BED);
    let start = feet(&store, id);
    live(&mut store, &mut world, &mut player, &mut rng, 100);
    let gone = (feet(&store, id) - start).length();
    assert!(gone < 0.01, "it is too early, and it went {gone} blocks");
    live(&mut store, &mut world, &mut player, &mut rng, 399);
    assert_eq!(world.clock.day_time(), 11_999);
    let asleep = state(&store, id).is_asleep();
    assert_eq!(asleep, careful, "it is at {:?}", feet(&store, id));
    live(&mut store, &mut world, &mut player, &mut rng, 10);
    assert_eq!(state(&store, id).is_asleep(), careful, "it sleeps on");
  }
}

#[test]
fn r577_a_villager_without_a_bed_spends_the_night_in_a_shelter() {
  // Villager document 16.7 and 16.8. In the evening it has no bed. One that
  // is set outside at night does not lure it out.
  let (mut world, mut player, mut store) = scene(12_100);
  let mut rng = Rng::new(5);
  shelter(&mut world);
  let id = settler(&mut store, &world, 2.5, 8.5);
  live(&mut store, &mut world, &mut player, &mut rng, 250);
  let at = feet(&store, id);
  assert!(is_inside(at), "it is at {at:?}");
  let door = BlockPos::new(6, 64, 8);
  assert_eq!(is_open(&world, door), 0, "it closed the door");
  assert!(state(&store, id).day.haven.is_some());
  put_bed(&mut world, BlockPos::new(0, 64, 12));
  live(&mut store, &mut world, &mut player, &mut rng, 2_000);
  assert_eq!(feet_cell(feet(&store, id)), feet_cell(at), "it stays there");
  assert_eq!(state(&store, id).places().bed, None);
  // In the morning it does.
  world.clock.set(24_100);
  live(&mut store, &mut world, &mut player, &mut rng, 100);
  let villager = state(&store, id);
  assert_eq!(villager.day.haven, None);
  assert!(villager.places().bed.is_some());
}

#[test]
fn r577_a_hall_of_more_than_512_cells_is_no_shelter() {
  // Villager document 16.1, Shelter: "checked over at most 512 cells".
  for (side, safe) in [(22, true), (23, false)] {
    let (mut world, _, mut store) = scene(100);
    house(&mut world, (0, 0), (side + 1, side + 1));
    store.desk.open(1, true);
    let body = villager_body(Vec3::new(5.5, 64.0, 5.5));
    let mut villager = Villager::unsettled();
    let since = store.haven_here(&villager, &body, &world);
    assert_eq!(since.is_some(), safe, "{side} by {side} cells");
    // In its own house it is free to go to bed.
    let bed = BlockPos::new(1, 64, 1);
    put_bed(&mut world, bed);
    villager.places.bed = Some(bed);
    assert_eq!(store.haven_here(&villager, &body, &world), None);
    villager.places.bed = Some(BlockPos::new(30, 64, 30));
    let since = store.haven_here(&villager, &body, &world);
    assert_eq!(since.is_some(), safe);
    store.desk.open(2, false);
    assert_eq!(store.haven_here(&villager, &body, &world), None);
  }
}

#[test]
fn r577_a_thunderstorm_keeps_a_villager_indoors() {
  // Villager document 16.8. The lectern stands in the rain.
  let lectern = BlockPos::new(2, 64, 14);
  let librarian = Job::Profession(Profession::Librarian);
  for careful in [true, false] {
    let (mut world, mut player, mut store) = scene(2_500);
    let mut rng = Rng::new(5);
    world.rules.smarter_villagers = careful;
    world.weather.set(WeatherKind::Thunder, Some(10_000), &mut rng);
    shelter(&mut world);
    put(&mut world, lectern, BlockKind::Lectern);
    let id = settler(&mut store, &world, 2.5, 8.5);
    live(&mut store, &mut world, &mut player, &mut rng, 250);
    let works = state(&store, id).job() == librarian;
    assert_eq!(works, !careful, "the switch is {careful}");
    if !careful {
      continue;
    }
    for _ in 0..1_000 {
      let at = feet(&store, id);
      assert!(is_inside(at), "it left for {at:?}");
      live(&mut store, &mut world, &mut player, &mut rng, 1);
    }
    world.weather.set(WeatherKind::Clear, Some(10_000), &mut rng);
    live(&mut store, &mut world, &mut player, &mut rng, 250);
    let villager = state(&store, id);
    assert_eq!((villager.day.storm, villager.day.haven), (false, None));
    assert_eq!(villager.job(), librarian, "it goes on with its day");
  }
}

#[test]
fn r577_a_thunderstorm_drives_a_villager_from_a_bed_in_the_open() {
  // Villager document 16.8: "every villager goes to a shelter and stays
  // there". APPROX: without a roof anywhere it goes back to its bed.
  for roofed in [true, false] {
    let (mut world, mut player, mut store) = scene(12_100);
    let mut rng = Rng::new(5);
    if roofed {
      shelter(&mut world);
    }
    put_bed(&mut world, BED);
    let id = settler(&mut store, &world, 2.5, 8.5);
    give(&mut store, id, PlaceKind::Bed, BED);
    live(&mut store, &mut world, &mut player, &mut rng, 200);
    assert!(state(&store, id).is_asleep(), "it went to bed");
    world.weather.set(WeatherKind::Thunder, Some(10_000), &mut rng);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!state(&store, id).is_asleep(), "it gets up");
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    let at = feet(&store, id);
    assert_eq!(is_inside(at), roofed, "it is at {at:?}");
    let villager = state(&store, id);
    assert_eq!(villager.is_asleep(), !roofed);
    assert_eq!(villager.day.haven.is_some(), roofed);
    assert_eq!(villager.places().bed, Some(BED), "it keeps the bed");
  }
}

#[test]
fn r577_without_a_roof_a_villager_works_on_in_a_thunderstorm() {
  let (mut world, mut player, mut store) = scene(2_500);
  let mut rng = Rng::new(5);
  world.weather.set(WeatherKind::Thunder, Some(10_000), &mut rng);
  put(&mut world, BlockPos::new(2, 64, 14), BlockKind::Lectern);
  let id = settler(&mut store, &world, 2.5, 8.5);
  live(&mut store, &mut world, &mut player, &mut rng, 250);
  let villager = state(&store, id);
  assert!(villager.day.storm && villager.day.haven.is_none());
  let librarian = Job::Profession(Profession::Librarian);
  assert_eq!(villager.job(), librarian);
}

#[test]
fn r577_test_s12_a_villager_runs_to_the_house_behind_it() {
  // The zombie stands between the villager and its own house. The doors are
  // in the walls that face each other.
  let (mut world, mut player, mut store) = scene(NIGHT);
  let mut rng = Rng::new(5);
  house(&mut world, (18, 5), (24, 11));
  hang_door(&mut world, BlockPos::new(18, 64, 8), 1, 0);
  let bed = BlockPos::new(21, 64, 8);
  put_bed(&mut world, bed);
  house(&mut world, (-6, 5), (0, 11));
  let door = BlockPos::new(0, 64, 8);
  hang_door(&mut world, door, 3, 0);
  let id = stander(&mut store, &world, 8.5);
  give(&mut store, id, PlaceKind::Bed, bed);
  let zombie = beast(&mut store, &world, MobKind::Zombie, 14.5, 8.5);
  mob(&mut store, zombie).reeling = 250;
  let danger = feet(&store, zombie);
  for tick in 0..160 {
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let gap = (feet(&store, id) - danger).length();
    assert!(gap > 5.0, "{gap} blocks from the zombie in tick {tick}");
  }
  let at = feet(&store, id);
  let cell = feet_cell(at);
  let inside = (-5..=-1).contains(&cell.x) && (6..=10).contains(&cell.z);
  assert!(inside, "it is at {at:?}");
  assert_eq!(is_open(&world, door), 0, "it closed the door behind it");
  let villager = state(&store, id);
  assert!(!villager.is_panicking() && villager.is_hiding(), "it waits");
  live(&mut store, &mut world, &mut player, &mut rng, 80);
  // "Between tick 12,000 and the next morning it does not leave its
  // shelter", also for its own bed.
  let villager = state(&store, id);
  assert!(!villager.is_hiding(), "200 ticks are over");
  assert!(villager.day.haven.is_some());
}

#[test]
fn r577_a_villager_that_sees_a_threat_warns_those_that_see_it() {
  // Villager document 16.8, Warning others. The zombie is 6 cells from the
  // first villager and 12 from the second one, beyond its sight.
  for (careful, wall, warned) in
    [(true, false, true), (true, true, false), (false, false, false)]
  {
    let (mut world, mut player, mut store) = scene(NIGHT);
    let mut rng = Rng::new(5);
    world.rules.smarter_villagers = careful;
    if wall {
      for z in 7..=9 {
        for y in [64, 65] {
          put(&mut world, BlockPos::new(5, y, z), STONE);
        }
      }
    }
    let first = stander(&mut store, &world, 8.5);
    let other = stander(&mut store, &world, 2.5);
    let zombie = beast(&mut store, &world, MobKind::Zombie, 14.5, 8.5);
    mob(&mut store, zombie).reeling = 250;
    live(&mut store, &mut world, &mut player, &mut rng, 11);
    let one = state(&store, first).day.alarm;
    assert!(one.is_panicking() && !one.is_only_warned());
    let two = state(&store, other).day.alarm;
    let marks = (two.is_panicking(), two.is_only_warned());
    assert_eq!(marks, (warned, warned), "wall {wall}, switch {careful}");
    if warned {
      live(&mut store, &mut world, &mut player, &mut rng, 30);
      let x = feet(&store, other).x;
      assert!(x < 1.0, "it runs too, and is at {x}");
    }
  }
}

#[test]
fn r577_a_villager_faces_a_player_who_holds_what_it_wants() {
  // Villager document 16.9: "for up to 200 ticks". It is on its way to the
  // south, and the player looks at it from the north.
  let c = Content::get();
  let asked = cleric_trades().offers()[0].wants().clone();
  let sold = ItemStack::of(ItemKind::Redstone, 1, c);
  for (careful, held, stops) in [
    (true, &asked, true),
    (true, &sold, false),
    (false, &asked, false),
  ] {
    let (mut world, mut player, mut store) = scene(100);
    let mut rng = Rng::new(5);
    world.rules.smarter_villagers = careful;
    let id = stander(&mut store, &world, 8.5);
    let villager = own(&mut store, id);
    villager.set_trades(cleric_trades());
    let away = Errand::stroll(BlockPos::new(8, 64, 17));
    villager.day.walk.head_for(Some(away));
    player.body.pos = Vec3::new(8.5, 64.0, 5.5);
    (player.body.yaw, player.body.pitch) = (0.0, 0.0);
    *player.inventory.hand_mut(Hand::Main) = Some(held.clone());
    let start = feet(&store, id);
    live(&mut store, &mut world, &mut player, &mut rng, 150);
    let gone = (feet(&store, id) - start).length();
    assert_eq!(gone < 0.1, stops, "it went {gone} blocks");
    if stops {
      let yaw = store.get(id).expect("in the store").body.yaw;
      assert!((yaw.abs() - 180.0).abs() < 5.0, "it looks north: {yaw}");
      live(&mut store, &mut world, &mut player, &mut rng, 100);
      let gone = (feet(&store, id) - start).length();
      assert!(gone > 2.0, "it goes on, {gone} blocks so far");
    }
  }
}
