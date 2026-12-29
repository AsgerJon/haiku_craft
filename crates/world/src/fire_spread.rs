//! Ordinary fire: its life cycle, burning, and spread (Spec 5.5); free
//! functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::solid_face;
use crate::nether_portal;
use crate::{BlockHit, SetBlockFlags, World, WorldEvent};
use haiku_content::{
  BlockKind, BlockStateId, BlockTag, PropertyKey, StateFlags,
};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Base delay of the fire update in ticks (Spec 5.5.2 (L2017)).
const BASE_DELAY: u32 = 30;

/// Random extra delay, drawn below this: 0 to 9 ticks (Spec 5.5.2
/// (L2017)).
const DELAY_ROLL: u32 = 10;

/// The oldest fire (Spec 5.5.2 (L2017)).
const MAX_AGE: u8 = 15;

/// Rain puts out fire with chance 0.2 plus 0.03 per age (Spec 1.5.5
/// (L256), 5.5.2 step 4 (L2024)).
const RAIN_BASE: f64 = 0.2;

/// Rain extinguish chance per age step (Spec 1.5.5 (L256)).
const RAIN_PER_AGE: f64 = 0.03;

/// Ageing draws below 3 and halves: 0, 0, or 1 (Spec 5.5.2 step 5
/// (L2025)).
const AGE_ROLL: u32 = 3;

/// Old fire dies with chance 1 in 4 (Spec 5.5.2 step 6 (L2028)).
const OLD_FIRE_ROLL: u32 = 4;

/// Fire without fuel dies above this age (Spec 5.5.2 step 6 (L2027)).
const BARE_AGE_LIMIT: u8 = 3;

/// Burn chance denominator for horizontal neighbours (Spec 5.5.2 step
/// 7 (L2029)).
const SIDE_BURN: u32 = 300;

/// Burn chance denominator above and below (Spec 5.5.2 step 7
/// (L2029)).
const VERTICAL_BURN: u32 = 250;

/// A burnt neighbour turns to fire when a roll below age + 10 is below
/// 5 (Spec 5.5.2 step 7 (L2029)).
const CATCH_ROLL_BASE: u32 = 10;

/// A burnt neighbour catches when its roll, drawn below age plus
/// `CATCH_ROLL_BASE`, is below this and no rain falls there (Spec 5.5.2
/// step 7 (L2029)).
const CATCH_BELOW: u32 = 5;

/// New fire is the age plus a roll below 5, divided by 4 (Spec 5.5.2
/// (L2029-L2030)).
const CHILD_AGE_ROLL: u32 = 5;

/// The new fire's age is the age plus the roll below `CHILD_AGE_ROLL`
/// divided by this, rounded down, capped at 15 (Spec 5.5.2 step 7
/// (L2029)).
const CHILD_AGE_DIVISOR: u32 = 4;

/// Spread value: ignite odds plus 40 (Spec 5.5.2 step 8 (L2030)).
const SPREAD_BONUS: u32 = 40;

/// Spread value: plus 7 per difficulty level (Spec 5.5.2 step 8 (L2030)).
const SPREAD_PER_DIFFICULTY: u32 = 7;

/// Spread value: divided by age plus 30 (Spec 5.5.2 step 8 (L2030)).
const SPREAD_AGE_BASE: u32 = 30;

/// Spread roll: below 100, plus 100 per block above the first (Spec
/// 5.5.2 step 8 (L2030)).
const SPREAD_ROLL: u32 = 100;

/// Spread reaches 1 block down (Spec 5.5.2 step 8 (L2030)).
const SPREAD_DOWN: i32 = -1;

/// Spread reaches 4 blocks up (Spec 5.5.2 step 8 (L2030)).
const SPREAD_UP: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Schedules the next fire update in 30 to 39 ticks (Spec 5.5.2).
pub(crate) fn schedule(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let delay = BASE_DELAY + w.rng().below(DELAY_ROLL);
  w.schedule_state(pos, s, delay);
}

/// Whether fire may spread at `pos`: within the fire spread radius of
/// a player, anywhere with radius -1, and nowhere with 0 (Spec 5.1 (L1833);
/// the playtest of 28 December 2026, 6; R659). Fire elsewhere is frozen: it
/// burns nothing and does not go out.
pub(crate) fn fire_may_spread(
  w: &World,
  pos: BlockPos,
  players: &[Vec3],
) -> bool {
  let r = w.rules.fire_spread_radius;
  if r <= 0 {
    return r < 0;
  }
  let r = f64::from(r);
  let c = pos.center();
  players.iter().any(|&p| (p - c).length_sq() <= r * r)
}

/// Fire stays on a solid top face or beside a flammable block (Spec
/// 5.5.2 step 2 (L2022)).
pub(crate) fn fire_can_survive(w: &World, pos: BlockPos) -> bool {
  solid_face(w, pos.offset(Direction::Down), Direction::Up)
    || any_flammable_around(w, pos)
}

/// Places fire of `age` at a loaded `pos`. Fire that spreads into the
/// opening of a complete Obsidian frame lights it (Spec 1.3.3 (L143)). A
/// warded cell is not set alight (R602).
pub(crate) fn place_fire(w: &mut World, pos: BlockPos, age: u8) {
  if w.is_warded(pos) {
    return;
  }
  let fire = w.state_of(BlockKind::Fire);
  let s = w.with(fire, PropertyKey::Age, age.min(MAX_AGE));
  w.put(pos, s);
  nether_portal::light(w, pos);
}

/// Lights the cell in front of the hit face when the hit block is
/// flammable, as a Fire Charge does (L2011; R367). The cell must be air
/// inside the height range (L70, R572), must let fire stand
/// (`can_survive`) and must not be warded (R602). The fire then follows
/// the ordinary spread. Returns `false` when no fire is placed.
pub(crate) fn ignite_front(w: &mut World, hit: BlockHit) -> bool {
  if !flammable(w, hit.pos) {
    return false;
  }
  let front = hit.pos.offset(hit.face);
  if !w.is_free_air(front) {
    return false;
  }
  let fire = w.content().blocks.default_state(BlockKind::Fire);
  if !w.can_survive(fire, front) || w.is_warded(front) {
    return false;
  }
  w.set_block(front, fire, SetBlockFlags::DEFAULT)
    .expect("a loaded front cell accepts fire");
  true
}

/// One fire update (Spec 5.5.2 steps 1 to 8).
pub(crate) fn fire_tick(w: &mut World, pos: BlockPos, players: &[Vec3]) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  schedule(w, pos, s);
  if !fire_may_spread(w, pos, players) {
    return;
  }
  if !fire_can_survive(w, pos) {
    w.put(pos, BlockStateId::AIR);
    return;
  }
  let below = pos.offset(Direction::Down);
  let infinite = w.block(below).is_some_and(|b| {
    let c = w.content();
    c.tags.block_has(BlockTag::Infiniburn, c.blocks.block_of(b))
  });
  let age = w.value(s, PropertyKey::Age);
  // Rain puts out young fire (5.5.2 step 4, 5.5.5 [L2065]).
  let chance = RAIN_BASE + RAIN_PER_AGE * f64::from(age);
  if age == 0 && raining_near(w, pos) && w.rng().chance(chance) {
    w.put(pos, BlockStateId::AIR);
    return;
  }
  let step = (w.rng().below(AGE_ROLL) / 2) as u8;
  let age = (age + step).min(MAX_AGE);
  if step > 0 {
    let aged = w.with(s, PropertyKey::Age, age);
    w.put(pos, aged);
  }
  if !infinite {
    // A fire that survives here goes on to steps 7 and 8 (L2019, L2027):
    // step 8 may light a cell beside fuel that this fire does not touch
    // (R572).
    if !any_flammable_around(w, pos)
      && (!solid_face(w, below, Direction::Up) || age > BARE_AGE_LIMIT)
    {
      w.put(pos, BlockStateId::AIR);
      return;
    }
    let below_burns = flammable(w, below);
    if age == MAX_AGE && w.rng().below(OLD_FIRE_ROLL) == 0 && !below_burns {
      w.put(pos, BlockStateId::AIR);
      return;
    }
  }
  for d in Direction::ALL {
    let denominator = if d.axis() == haiku_core::Axis::Y {
      VERTICAL_BURN
    } else {
      SIDE_BURN
    };
    try_burn(w, pos.offset(d), denominator, age);
  }
  spread(w, pos, age);
}

/// Step 7: burns the block at `n` away or into fire; TNT is primed. A
/// warded block stays as it is (R602).
fn try_burn(w: &mut World, n: BlockPos, denominator: u32, age: u8) {
  if !w.is_loaded(n) {
    return;
  }
  let odds = burn_odds(w, n);
  if w.rng().below(denominator) >= u32::from(odds) || w.is_warded(n) {
    return;
  }
  let s = w.block(n).expect("loaded");
  if w.kind_of(s) == BlockKind::Tnt {
    if w.rules.tnt_explodes {
      w.put(n, BlockStateId::AIR);
      w.emit(WorldEvent::TntPrimed { pos: n });
    }
    return;
  }
  let roll = w.rng().below(u32::from(age) + CATCH_ROLL_BASE);
  if roll < CATCH_BELOW && !w.is_raining_at(n) {
    let child = child_age(w, age);
    place_fire(w, n, child);
  } else {
    let rest = w.remains_of(s);
    w.put(n, rest);
  }
}

/// Step 8: fire jumps into empty cells near flammable blocks.
fn spread(w: &mut World, pos: BlockPos, age: u8) {
  let difficulty = u32::from(w.difficulty.id());
  for dy in SPREAD_DOWN..=SPREAD_UP {
    for dz in -1..=1 {
      for dx in -1..=1 {
        if dx == 0 && dy == 0 && dz == 0 {
          continue;
        }
        let c = pos.add(dx, dy, dz);
        if w.block(c) != Some(BlockStateId::AIR) || !w.is_loaded(c) {
          continue;
        }
        let ignite = Direction::ALL
          .iter()
          .map(|&d| ignite_odds(w, c.offset(d)))
          .max()
          .expect("six neighbours");
        if ignite == 0 {
          continue;
        }
        let value = (u32::from(ignite)
          + SPREAD_BONUS
          + SPREAD_PER_DIFFICULTY * difficulty)
          / (u32::from(age) + SPREAD_AGE_BASE);
        let k = SPREAD_ROLL + SPREAD_ROLL * (dy.max(1) - 1) as u32;
        if value > 0 && w.rng().below(k) <= value && !w.is_raining_at(c) {
          let child = child_age(w, age);
          place_fire(w, c, child);
        }
      }
    }
  }
}

/// The age of fire born from fire of `age` (Spec 5.5.2 (L2029)).
fn child_age(w: &mut World, age: u8) -> u8 {
  let extra = w.rng().below(CHILD_AGE_ROLL) / CHILD_AGE_DIVISOR;
  (age + extra as u8).min(MAX_AGE)
}

/// Rain falls on `pos` or a horizontal neighbour (Spec 5.5.2 step 4).
fn raining_near(w: &World, pos: BlockPos) -> bool {
  w.is_raining_at(pos)
    || Direction::HORIZONTAL
      .iter()
      .any(|&d| w.is_raining_at(pos.offset(d)))
}

/// Whether the block at `p` counts as flammable (Spec 5.5.3 (L2034)).
fn flammable(w: &World, p: BlockPos) -> bool {
  w.info_at(p)
    .is_some_and(|i| i.flags.contains(StateFlags::FLAMMABLE))
}

/// Whether any of the six neighbours of `pos` is flammable.
fn any_flammable_around(w: &World, pos: BlockPos) -> bool {
  Direction::ALL.iter().any(|&d| flammable(w, pos.offset(d)))
}

/// The ignite odds of the block at `p`, 0 when it does not burn.
fn ignite_odds(w: &World, p: BlockPos) -> u8 {
  odds(w, p).0
}

/// The burn odds of the block at `p`, 0 when it does not burn.
fn burn_odds(w: &World, p: BlockPos) -> u8 {
  odds(w, p).1
}

/// (ignite, burn) of the block at `p`; waterlogged blocks have none
/// (Spec 5.5.3 (L2034)).
fn odds(w: &World, p: BlockPos) -> (u8, u8) {
  if !flammable(w, p) {
    return (0, 0);
  }
  let s = w.block(p).expect("flammable cells are loaded");
  let blocks = &w.content().blocks;
  match blocks.def(blocks.block_of(s)).flammability {
    Some(f) => (f.ignite, f.burn),
    None => (0, 0),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind, SURFACE};
  use crate::{SetBlockFlags, WeatherKind};
  use haiku_content::WoodType;
  use haiku_core::Rng;

  fn run(w: &mut World, n: u32, players: &[Vec3]) {
    let chunks = all_chunks(w);
    w.rules.random_tick_speed = 0;
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, players);
    }
  }

  fn at(x: i32, z: i32) -> BlockPos {
    BlockPos::new(x, SURFACE + 1, z)
  }

  #[test]
  fn spec_5_5_2_fire_ticks_every_30_to_39() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Fire);
    let t = w.scheduled_in(at(0, 0).chunk());
    assert_eq!(t.len(), 1);
    assert!((30..=39).contains(&t[0].due), "{}", t[0].due);
  }

  #[test]
  fn spec_5_5_2_spread_value_formula() {
    // Planks ignite 5: (5 + 40 + 7 x 2) / (0 + 30) = 1 on Normal.
    let v = (5 + SPREAD_BONUS + SPREAD_PER_DIFFICULTY * 2) / SPREAD_AGE_BASE;
    assert_eq!(v, 1);
    // Leaves ignite 30 at age 15 on Hard: (30 + 40 + 21) / 45 = 2.
    let v = (30 + SPREAD_BONUS + SPREAD_PER_DIFFICULTY * 3) / (15 + 30);
    assert_eq!(v, 2);
  }

  #[test]
  fn spec_5_5_2_burn_denominators_and_rolls() {
    assert_eq!((SIDE_BURN, VERTICAL_BURN), (300, 250));
    assert_eq!((CATCH_ROLL_BASE, CATCH_BELOW), (10, 5));
    assert_eq!(SPREAD_ROLL, 100);
    assert_eq!((SPREAD_DOWN, SPREAD_UP), (-1, 4));
  }

  #[test]
  fn spec_5_5_2_ageing_and_burn_out_rolls() {
    assert_eq!((BASE_DELAY, DELAY_ROLL - 1), (30, 9));
    assert_eq!(MAX_AGE, 15);
    assert_eq!(OLD_FIRE_ROLL, 4);
    assert_eq!(BARE_AGE_LIMIT, 3);
    // Ageing by 0, 0, or 1: the roll below 3 halved.
    let steps: Vec<u32> = (0..AGE_ROLL).map(|r| r / 2).collect();
    assert_eq!(steps, vec![0, 0, 1]);
    // Child fire: age plus a roll below 5 divided by 4 adds 0 or 1.
    let extra: Vec<u32> =
      (0..CHILD_AGE_ROLL).map(|r| r / CHILD_AGE_DIVISOR).collect();
    assert_eq!(extra, vec![0, 0, 0, 0, 1]);
  }

  #[test]
  fn spec_5_5_2_bare_fire_on_stone_burns_out() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Fire);
    run(&mut w, 2_000, &[at(0, 0).center()]);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Air));
  }

  #[test]
  fn spec_5_5_5_fire_waits_without_a_player_in_range() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Fire);
    run(&mut w, 2_000, &[Vec3::new(500.0, 64.0, 0.0)]);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Fire));
  }

  #[test]
  fn spec_5_5_2_fire_spreads_through_planks() {
    let mut w = flat_world();
    for x in 0..6 {
      put_kind(&mut w, at(x, 0), BlockKind::Planks(WoodType::Oak));
    }
    put_kind(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Fire);
    run(&mut w, 6_000, &[at(0, 0).center()]);
    let burnt = (0..6)
      .filter(|&x| {
        w.kind_at(at(x, 0)) != Some(BlockKind::Planks(WoodType::Oak))
      })
      .count();
    assert!(burnt >= 2, "only {burnt} planks burnt");
  }

  #[test]
  fn spec_5_5_2_burning_tnt_is_primed() {
    let mut w = flat_world();
    let p = at(0, 0);
    put_kind(&mut w, p, BlockKind::Tnt);
    w.drain_events();
    // TNT burns 100 of 250 from below: plenty of chances in 2,000 ticks.
    put_kind(&mut w, p.offset(Direction::Up), BlockKind::Fire);
    run(&mut w, 2_000, &[p.center()]);
    assert!(w.drain_events().contains(&WorldEvent::TntPrimed { pos: p }));
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
  }

  /// Fires of age 0 on grass beside planks put out by one update, of
  /// `tries`.
  fn put_out(w: &mut World, tries: u32) -> u32 {
    let fire = at(0, 0);
    let fuel = at(1, 0);
    let mut out = 0;
    let planks = w.state_of(BlockKind::Planks(WoodType::Oak));
    let young = w.state_of(BlockKind::Fire);
    for _ in 0..tries {
      w.set_block(fuel, planks, SetBlockFlags::NEIGHBORS)
        .expect("loaded");
      w.set_block(fire, young, SetBlockFlags::NEIGHBORS)
        .expect("loaded");
      fire_tick(w, fire, &[fire.center()]);
      if w.kind_at(fire) != Some(BlockKind::Fire) {
        out += 1;
      }
    }
    out
  }

  #[test]
  fn spec_5_5_2_rain_puts_out_young_fire_at_0_2() {
    let mut w = flat_world();
    assert_eq!(put_out(&mut w, 200), 0);
    let mut rng = Rng::new(9);
    w.weather.set(WeatherKind::Rain, Some(100_000), &mut rng);
    let out = put_out(&mut w, 400);
    // 0.2 of 400 is 80; allow a wide band.
    assert!((50..=110).contains(&out), "{out} of 400 put out");
  }

  #[test]
  fn spec_5_1_unlimited_radius_is_minus_1() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = -1;
    assert!(fire_may_spread(&w, at(0, 0), &[]));
    w.rules.fire_spread_radius = 128;
    assert!(!fire_may_spread(&w, at(0, 0), &[]));
    let near = Vec3::new(100.0, 64.0, 0.0);
    assert!(fire_may_spread(&w, at(0, 0), &[near]));
  }

  #[test]
  fn r659_radius_0_stops_fire_also_where_the_player_stands() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    let here = at(0, 0).center();
    assert!(!fire_may_spread(&w, at(0, 0), &[here]));
  }

  #[test]
  fn r659_far_fire_is_frozen_until_a_player_comes_back() {
    // On bare stone a fire soon goes out, but not while nobody is near.
    let mut w = flat_world();
    let pos = at(0, 0);
    place_fire(&mut w, pos, 0);
    let fire = w.block(pos).expect("loaded");
    let far = Vec3::new(500.0, 64.0, 0.0);
    for _ in 0..200 {
      fire_tick(&mut w, pos, &[far]);
    }
    assert_eq!(w.block(pos), Some(fire), "not even older");
    let near = Vec3::new(10.0, 64.0, 0.0);
    for _ in 0..200 {
      if w.block(pos) == Some(BlockStateId::AIR) {
        return;
      }
      fire_tick(&mut w, pos, &[near]);
    }
    panic!("it goes on once somebody is near");
  }

  /// A hit on the east face of the block at `block`.
  fn east_hit(block: BlockPos) -> BlockHit {
    BlockHit {
      pos: block,
      face: Direction::East,
      point: block.center(),
    }
  }

  #[test]
  fn r367_a_fire_charge_lights_the_cell_in_front_of_planks() {
    let mut w = flat_world();
    let planks = BlockPos::new(0, 64, 0);
    put_kind(&mut w, planks, BlockKind::Planks(WoodType::Oak));
    assert!(ignite_front(&mut w, east_hit(planks)));
    let front = BlockPos::new(1, 64, 0);
    assert_eq!(w.kind_at(front), Some(BlockKind::Fire));
  }

  #[test]
  fn r367_a_fire_charge_on_stone_lights_nothing() {
    let mut w = flat_world();
    let stone = BlockPos::new(0, 64, 0);
    put_kind(&mut w, stone, BlockKind::Rock(haiku_content::RockKind::Stone));
    let lit = ignite_front(&mut w, east_hit(stone));
    assert!(!lit, "stone is not flammable");
    assert_eq!(w.kind_at(BlockPos::new(1, 64, 0)), Some(BlockKind::Air));
  }

  #[test]
  fn r367_a_fire_charge_needs_air_in_front() {
    let mut w = flat_world();
    let planks = BlockPos::new(0, 64, 0);
    put_kind(&mut w, planks, BlockKind::Planks(WoodType::Oak));
    let front = BlockPos::new(1, 64, 0);
    put_kind(&mut w, front, BlockKind::Rock(haiku_content::RockKind::Stone));
    assert!(!ignite_front(&mut w, east_hit(planks)), "the front is solid");
    assert_eq!(
      w.kind_at(front),
      Some(BlockKind::Rock(haiku_content::RockKind::Stone))
    );
  }

  #[test]
  fn r572_a_fire_charge_lights_nothing_outside_the_layers() {
    let mut w = flat_world();
    let h = w.dimension.heights;
    let sides = [(h.max_y(), Direction::Up), (h.min_y, Direction::Down)];
    for (y, face) in sides {
      let planks = BlockPos::new(0, y, 0);
      put_kind(&mut w, planks, BlockKind::Planks(WoodType::Oak));
      let hit = BlockHit {
        pos: planks,
        face,
        point: planks.center(),
      };
      assert!(!ignite_front(&mut w, hit), "{face:?} of layer {y}");
    }
  }

  #[test]
  fn r572_a_bare_fire_lights_a_cell_beside_planks_it_does_not_touch() {
    let mut w = flat_world();
    let (fire, between) = (at(0, 0), at(1, 0));
    put_kind(&mut w, at(2, 0), BlockKind::Planks(WoodType::Oak));
    assert!(!any_flammable_around(&w, fire), "no fuel beside the fire");
    let young = w.state_of(BlockKind::Fire);
    // The value of the cell is 1, so 2 rolls of 100 light it (L2030).
    let mut tries = 0;
    while w.kind_at(between) != Some(BlockKind::Fire) {
      tries += 1;
      assert!(tries <= 5_000, "the fire never jumped");
      w.set_block(fire, young, SetBlockFlags::NEIGHBORS)
        .expect("loaded");
      fire_tick(&mut w, fire, &[fire.center()]);
    }
  }

  #[test]
  fn r602_fire_enters_no_ward_and_burns_nothing_that_stands_there() {
    let mut w = flat_world();
    let (empty, planks, tnt) = (at(0, 0), at(1, 0), at(2, 0));
    put_kind(&mut w, planks, BlockKind::Planks(WoodType::Oak));
    put_kind(&mut w, tnt, BlockKind::Tnt);
    let burn = |w: &mut World| {
      for cell in [planks, tnt] {
        try_burn(w, cell, VERTICAL_BURN, MAX_AGE);
      }
    };
    let hit = BlockHit {
      pos: planks,
      face: Direction::West,
      point: planks.center(),
    };
    w.set_wards(vec![(empty, tnt)]);
    place_fire(&mut w, empty, 0);
    assert!(!ignite_front(&mut w, hit), "a Fire Charge");
    for _ in 0..5_000 {
      burn(&mut w);
    }
    assert_eq!(w.kind_at(empty), Some(BlockKind::Air));
    assert_eq!(w.kind_at(planks), Some(BlockKind::Planks(WoodType::Oak)));
    assert_eq!(w.kind_at(tnt), Some(BlockKind::Tnt));
    assert!(!w.drain_events().contains(&WorldEvent::TntPrimed { pos: tnt }));
    // On free ground the same burns both.
    w.set_wards(Vec::new());
    assert!(ignite_front(&mut w, hit));
    for _ in 0..5_000 {
      burn(&mut w);
    }
    assert_ne!(w.kind_at(planks), Some(BlockKind::Planks(WoodType::Oak)));
    assert!(w.drain_events().contains(&WorldEvent::TntPrimed { pos: tnt }));
  }
}
