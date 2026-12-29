//! ExperienceOrb: an experience orb (Spec 8.10.2, 9.7.3).
//!
//! The store splits a quantity with `split`, merges orbs that touch
//! with `merges_with` and `merge`, and calls `blast` on an explosion
//! hit. `tick` returns true when the orb is collected, expires, or is
//! destroyed. What an orb that is collected gives, and what it mends, is
//! in `Player::collect_orb` (R676). The pull toward a player is our own
//! rate (APPROX, R94).
//!
//! The box of an orb is smaller than the smallest gap between two blocks
//! (`ORB_SIZE`; R677). The room that it takes among the other things, and
//! from which a player collects it, is as large as it was before
//! (`REACH_SIZE`), but it does not go through blocks (`is_open`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{Aabb, BlockPos, Rng, Vec3};
use haiku_player::{Body, BodyParams, Player};
use haiku_world::{BlockHit, World};

use crate::item_entity::{
  ground_scale, is_tangible, kind_at, step_fall, AIR_DRAG, HAZARD_DAMAGE,
};
use crate::orb_step::OrbStep;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Health of an orb; fire, lava, and explosions remove it (L4085).
pub(crate) const HEALTH: f32 = 5.0;

/// Gravity per tick, in blocks per tick squared (L3820).
pub(crate) const GRAVITY: f64 = 0.03;

/// Ticks after which an orb disappears (L3820).
pub(crate) const LIFETIME_TICKS: u32 = 6_000;

/// Distance within which orbs merge, in blocks (L3820).
pub(crate) const MERGE_RADIUS: f64 = 0.5;

/// Orb groups scanned per area in one pass (L4083).
pub(crate) const GROUP_LIMIT: usize = 40;

/// Ticks between two orb scans of an area (L4083).
pub(crate) const SCAN_INTERVAL: u64 = 20;

/// Distance within which an orb drifts toward a player, in blocks
/// (L3820).
pub(crate) const ATTRACT_RADIUS: f64 = 8.0;

/// Acceleration toward a player inside `ATTRACT_RADIUS`, in blocks per
/// tick squared (APPROX, R94).
pub(crate) const ATTRACT_PULL: f64 = 0.02;

/// Value of each orb size, largest first (L3820, L4082).
pub(crate) const LADDER: [u32; 11] =
  [2_477, 1_237, 617, 307, 149, 73, 37, 17, 7, 3, 1];

/// Width and height of the box that blocks stop, in blocks.
///
/// A DELIBERATE DIFFERENCE FROM JAVA, which the owner asked for: do not
/// "correct" it back to half a block (his second playtest report of 28
/// December 2026, 2; R677). An orb has to pass the smallest gap that two
/// blocks can leave. All shapes are drawn in whole sixteenths of a block
/// (`block_shapes.rs`), so no gap is smaller than one sixteenth, and there
/// are gaps of that size: an Enchanting Table is 12 sixteenths high, and
/// the underside of a closed trapdoor in the upper half of the cell beside
/// it is at 13. Farmland, 15 high, leaves as much under the block over it.
/// This is half of that gap, so an orb goes through without a fit to the
/// last digit, and it is a power of two, so its faces come out exact.
const ORB_SIZE: f64 = 1.0 / 32.0;

/// Eye height of the orb, in blocks: the middle of its box (R97, R677).
const ORB_EYE: f64 = 0.5 * ORB_SIZE;

/// Width and height of the room of an orb, in blocks (R97): the size that
/// its box had until R677. A player collects the orb when he touches it.
const REACH_SIZE: f64 = 0.5;

/// How far a drawn orb climbs over what stands in its way, in blocks
/// (APPROX, our own, R677). Its pull is weaker than its weight, so without
/// this it would lie at the foot of a gap whose lower edge is raised, such
/// as one over a slab. A gap through which one strikes a creature is no
/// higher than the creature, and most of them are 2 blocks high at most.
const CLIMB_REACH: f64 = 2.0;

/// How far an orb climbs in a tick, in blocks (APPROX, our own, R677).
const CLIMB_STEP: f64 = 0.1;

/// Less than this is no way and no overlap, in blocks: more than the
/// rounding of a sweep, and far less than the box (own value, R677).
const ROUNDING: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An experience orb carrying `value` points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExperienceOrb {
  /// Experience points the orb grants when collected (L4082).
  pub value: u32,
  /// Health, lowered by fire and lava (L4085).
  pub health: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ExperienceOrb {
  /// A new orb of `value` points with full health.
  ///
  /// # Panics
  ///
  /// When `value` is zero: an orb must carry a point.
  pub fn new(value: u32) -> ExperienceOrb {
    assert!(value > 0, "an experience orb carries at least one point");
    ExperienceOrb {
      value,
      health: HEALTH,
    }
  }

  /// The body parameters of an orb (L4085, R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: ORB_SIZE,
      height: ORB_SIZE,
      eye_height: ORB_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: false,
      fire_immune: false,
    }
  }

  /// Splits `points` into orb values (L3820, L4082).
  ///
  /// Repeatedly takes the largest `LADDER` value that fits in what is
  /// left. The parts sum to `points`; zero gives no parts.
  pub fn split(points: u32) -> Vec<u32> {
    let mut rest = points;
    let mut parts = Vec::new();
    for &step in LADDER.iter() {
      while rest >= step {
        parts.push(step);
        rest -= step;
      }
    }
    parts
  }

  /// The icon size index of the orb: the count of ladder steps the
  /// value reaches, less one (L3820).
  ///
  /// Index 0 is the smallest icon; a value of zero also gives 0.
  pub fn icon_tier(&self) -> usize {
    LADDER
      .iter()
      .filter(|&&t| t <= self.value)
      .count()
      .saturating_sub(1)
  }

  /// Whether two orb bodies have centres within `MERGE_RADIUS` (L3820)
  /// and nothing between them (R677): the small boxes of two orbs can be
  /// that close on the two sides of a closed door, and neither may come
  /// through it.
  pub(crate) fn merges_with(w: &World, mine: &Body, theirs: &Body) -> bool {
    let (here, there) = (mine.aabb(), theirs.aabb());
    let way = there.center() - here.center();
    way.length_sq() <= MERGE_RADIUS * MERGE_RADIUS
      && (slides(w, here, way) || slides(w, there, way * -1.0))
  }

  /// The room of an orb with the body `body` (`REACH_SIZE`), which stands
  /// on the same place as its box.
  fn room(body: &Body) -> Aabb {
    Aabb::of_body(body.pos, REACH_SIZE, REACH_SIZE)
  }

  /// The box with which the orb of `body` presses a plate and touches a
  /// string (R302, R311): as high as its room, so that one which rolls
  /// along under a string still trips it, and as narrow as its box, so
  /// that it reaches through no wall (R677).
  pub(crate) fn weight(body: &Body) -> Aabb {
    Aabb::of_body(body.pos, ORB_SIZE, REACH_SIZE)
  }

  /// The feet of an orb that comes out where something has met the block of
  /// `hit`: with its box before that face, and not half in the block. A box
  /// that is in a block is not stopped by it (R677).
  pub(crate) fn feet_before(hit: &BlockHit) -> Vec3 {
    let (x, y, z) = hit.face.offset();
    let half = 0.5 * ORB_SIZE;
    let down = if y < 0 { ORB_SIZE } else { 0.0 };
    hit.point + Vec3::new(f64::from(x) * half, -down, f64::from(z) * half)
  }

  /// Whether the player whose box is `his` touches the orb of `body`: he is
  /// in its room, and no block is between him and it (R677).
  fn is_touched(body: &Body, w: &World, his: &Aabb) -> bool {
    if !ExperienceOrb::room(body).intersects(his) {
      return false;
    }
    let own = body.aabb();
    let way = way_to(&own, his);
    way == Vec3::ZERO || is_open(w, own, way)
  }

  /// Adds the value of `other` to this orb.
  ///
  /// The store removes `other` afterwards and marks the chunks dirty
  /// (R70).
  ///
  /// # Panics
  ///
  /// When the summed value passes `u32::MAX`.
  pub(crate) fn merge(&mut self, other: &ExperienceOrb) {
    self.value = self
      .value
      .checked_add(other.value)
      .expect("merged orb value fits in u32");
  }

  /// Applies an explosion hit and returns true: blasts destroy orbs
  /// (L4085).
  pub(crate) fn blast(&mut self) -> bool {
    self.health = 0.0;
    true
  }

  /// Takes one tick of the orb and tells whether it stays, was taken or is
  /// gone (R732).
  ///
  /// Order: lifetime, hazards, drift toward and collection by the
  /// player, then motion. A collection gives the orb's points to the
  /// player, whose gear with Mending has the first claim on them (R676),
  /// and removes the orb. A spectator neither draws nor collects it
  /// (L4177; R572).
  ///
  /// The room of the orb counts for the drift, the collection and fire, as
  /// before R677. Its box counts for blocks and fluids, so lava behind a
  /// wall does not reach it. A cactus takes none: L4085 does not name it,
  /// and the small box comes so close to one that its middle is in the
  /// cell, which is wider than the cactus.
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    age: u32,
    w: &World,
    player: &mut Player,
    rng: &mut Rng,
  ) -> OrbStep {
    if age >= LIFETIME_TICKS {
      return OrbStep::Gone;
    }
    body.update_fluids(w);
    let here = ExperienceOrb::room(body).center();
    let cell = BlockPos::containing(here);
    let burns = kind_at(w, cell) == Some(BlockKind::Fire);
    if body.in_lava || burns {
      self.health -= HAZARD_DAMAGE;
      if self.health <= 0.0 {
        return OrbStep::Gone;
      }
    }
    if is_tangible(player) {
      let his = player.body.aabb();
      let to = his.center() - here;
      let dist = to.length();
      let drawn = dist > 0.0 && dist <= ATTRACT_RADIUS;
      if drawn {
        body.velocity = body.velocity + to.normalized() * ATTRACT_PULL;
      }
      if ExperienceOrb::is_touched(body, w, &his) {
        player.collect_orb(self.value, rng);
        return OrbStep::Taken;
      }
      if drawn && climb(body, w, his.max.y) {
        return OrbStep::Stays;
      }
    }
    let ground = if body.on_ground {
      ground_scale(w, body)
    } else {
      Vec3::new(1.0, 1.0, 1.0)
    };
    step_fall(body, w, GRAVITY, AIR_DRAG, ground);
    OrbStep::Stays
  }
}

/// Whether the box `own` goes the whole of `way` without a block that stops
/// it: up or down first, and then to the sides, as a body moves.
fn slides(w: &World, own: Aabb, way: Vec3) -> bool {
  let met = w.move_aabb(own, way, 0.0);
  !(met.hit_x || met.hit_y || met.hit_z)
}

/// Whether the box `own` of an orb can come to where `way` leads, either
/// straight or in the opposite order of the axes, as around a ledge.
///
/// The end of the way has to be free itself. No sweep stops a box that is
/// in a block already, so the way back from there would tell nothing.
fn is_open(w: &World, own: Aabb, way: Vec3) -> bool {
  let there = own.offset(way);
  let core = there.inflate(-ROUNDING, -ROUNDING, -ROUNDING);
  slides(w, own, way)
    || (w.collisions(core).is_empty() && slides(w, there, way * -1.0))
}

/// The way that brings the box `own` of an orb to the box `his` of a
/// player: beside it, and up to his feet when the orb lies lower, as on a
/// path beside the block that he stands on.
fn way_to(own: &Aabb, his: &Aabb) -> Vec3 {
  let aside = |low: f64, high: f64, his_low: f64, his_high: f64| -> f64 {
    if high < his_low {
      his_low - high
    } else if low > his_high {
      his_high - low
    } else {
      0.0
    }
  };
  Vec3::new(
    aside(own.min.x, own.max.x, his.min.x, his.max.x),
    (his.min.y - own.min.y).max(0.0),
    aside(own.min.z, own.max.z, his.min.z, his.max.z),
  )
}

/// Carries the body of an orb that is drawn against a block a part of the
/// way up to the lowest edge over which it can go on, and over that edge
/// when it is there. Returns whether it did, in place of the motion of this
/// tick (R677).
///
/// `head` is the height of the top of the player's head. An orb climbs no
/// higher than that and no further than `CLIMB_REACH`, and only where the
/// way up is free, so it goes through nothing. An orb that nothing holds up
/// moves as it always did. The way down to a gap needs no help: an orb
/// that is drawn against a wall falls along it, and goes in where it can.
fn climb(body: &mut Body, w: &World, head: f64) -> bool {
  let own = body.aabb();
  let ahead = Vec3::new(body.velocity.x, 0.0, body.velocity.z);
  let level = w.move_aabb(own, ahead, 0.0);
  let reach = CLIMB_REACH.min(head - own.min.y);
  if !(level.hit_x || level.hit_z) || reach <= ROUNDING {
    return false;
  }
  let beside = own.expand_towards(Vec3::new(ahead.x, reach, ahead.z));
  let mut edges: Vec<f64> = w
    .collisions(beside)
    .iter()
    .map(|part| part.max.y - own.min.y)
    .filter(|up| *up > ROUNDING && *up <= reach)
    .collect();
  edges.sort_by(f64::total_cmp);
  edges.dedup();
  let so_far = level.motion.horizontal_length() + ROUNDING;
  for up in edges {
    let rise = Vec3::new(0.0, up, 0.0);
    if !slides(w, own, rise) {
      return false;
    }
    let over = w.move_aabb(own.offset(rise), ahead, 0.0);
    if over.motion.horizontal_length() <= so_far {
      continue;
    }
    body.prev_pos = body.pos;
    body.on_ground = up <= CLIMB_STEP;
    if body.on_ground {
      body.pos = body.pos + rise + over.motion;
      body.velocity = over.motion;
    } else {
      body.pos = body.pos + Vec3::new(0.0, CLIMB_STEP, 0.0);
      body.velocity = Vec3::ZERO;
    }
    return true;
  }
  false
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    BlockStateId, Content, Enchantment, Half, ItemKind, PropertyKey,
    RockKind, ToolKind, ToolMaterial, WoodType,
  };
  use haiku_core::Direction;
  use haiku_items::{Hand, ItemStack};
  use haiku_player::GameMode;
  use haiku_world::SetBlockFlags;
  use std::collections::BTreeSet;

  /// A block of `kind` with `values`, for a cell of `room` (R677).
  fn state(kind: BlockKind, values: &[(PropertyKey, u8)]) -> BlockStateId {
    let blocks = &Content::get().blocks;
    let mut state = blocks.default_state(kind);
    for &(key, value) in values {
      state = blocks.with_value(state, key, value);
    }
    state
  }

  /// A stone room from y 64 to 69 that a wall of stone 2 thick, at x 8 and
  /// 9, cuts in two, with the blocks of `cells` in it (R677).
  fn room(cells: &[((i32, i32, i32), BlockStateId)]) -> World {
    let rock = BlockKind::Rock(RockKind::Stone);
    let mut world = crate::natural_spawner::tests::sealed_world(rock);
    let stone = state(rock, &[]);
    let mut all = Vec::new();
    for x in [8, 9] {
      for y in 64..70 {
        all.extend((0..16).map(|z| ((x, y, z), stone)));
      }
    }
    all.extend_from_slice(cells);
    for ((x, y, z), state) in all {
      world
        .set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
        .expect("the room is loaded");
    }
    world
  }

  /// Lets an orb of 7 points go at `at` with the velocity `speed`, near a
  /// player who stands at `feet`, for up to `ticks` ticks. Returns whether
  /// he got it, and where it was in the end (R677).
  fn draw(
    world: &World,
    (at, speed): (Vec3, Vec3),
    feet: Vec3,
    ticks: u32,
  ) -> (bool, Vec3) {
    let mut player = Player::new(feet, GameMode::Survival, Content::get());
    let mut rng = Rng::new(1);
    let mut orb = ExperienceOrb::new(7);
    let mut body = Body::new(at, ExperienceOrb::body_params());
    body.velocity = speed;
    for age in 0..ticks {
      let end = orb.tick(&mut body, age, world, &mut player, &mut rng);
      if end == OrbStep::Taken {
        assert_eq!(player.experience.total, 7, "all of it");
        return (true, body.pos);
      }
    }
    assert_eq!(player.experience.total, 0, "nothing without the orb");
    (false, body.pos)
  }

  /// An Iron Trapdoor that is closed in the upper half of its cell (R677).
  fn lid() -> BlockStateId {
    let top = Half::Top.index();
    state(BlockKind::IronTrapdoor, &[(PropertyKey::Half, top)])
  }

  #[test]
  fn r677_an_orb_is_smaller_than_the_smallest_gap_of_all_shapes() {
    // What begins on one block and what ends on another leave a gap of the
    // way between them, wherever in the grid of the cells the two are.
    let blocks = &Content::get().blocks;
    let mut smallest = 16_i64;
    for axis in 0..3 {
      let of = |v: Vec3| [v.x, v.y, v.z][axis] * 16.0;
      let (mut begins, mut ends) = (BTreeSet::new(), BTreeSet::new());
      for index in 0..blocks.state_count() {
        let number = u16::try_from(index).expect("a state has 16 bits");
        let block = BlockStateId(number);
        for part in blocks.shape(blocks.info(block).collision) {
          let (low, high) = (of(part.min), of(part.max));
          assert!(
            low.fract() == 0.0 && high.fract() == 0.0,
            "{} is not drawn in sixteenths",
            blocks.describe(block)
          );
          begins.insert(low as i64);
          ends.insert(high as i64);
        }
      }
      for begin in &begins {
        for end in &ends {
          let gap = (*begin - *end).rem_euclid(16);
          if gap > 0 {
            smallest = smallest.min(gap);
          }
        }
      }
    }
    assert_eq!(smallest, 1, "a gap of one sixteenth can be built");
    assert!(ORB_SIZE < smallest as f64 / 16.0);
  }

  #[test]
  fn r677_an_orb_comes_through_the_gap_of_the_owner_and_the_smallest() {
    let gate = (8, 64, 8);
    let behind = (9, 64, 8);
    let slab = state(BlockKind::WoodSlab(WoodType::Oak), &[]);
    let table = state(BlockKind::EnchantingTable, &[]);
    let field = state(BlockKind::Farmland, &[]);
    let gaps = [
      // His gap: a block high, less a slab, less an iron trapdoor.
      ("5 sixteenths", [(gate, slab), (behind, lid())]),
      ("1 sixteenth", [(gate, table), (behind, lid())]),
      ("over a field", [(gate, field), (behind, BlockStateId::AIR)]),
      // The same from the side of the trapdoor.
      ("the other way", [(gate, lid()), (behind, table)]),
    ];
    let feet = Vec3::new(11.0, 64.0, 8.5);
    for (name, cells) in gaps {
      let world = room(&cells);
      // From the floor of the other side, and from the air at the wall.
      for at in [Vec3::new(5.5, 64.0, 8.5), Vec3::new(7.9, 68.0, 8.5)] {
        let (taken, end) = draw(&world, (at, Vec3::ZERO), feet, 600);
        assert!(taken, "{name}: from {at:?} it came to {end:?}");
      }
    }
  }

  #[test]
  fn r677_a_cactus_takes_no_orb_that_is_drawn_over_it() {
    // L4085 names fire, lava and explosions. A cactus is narrower than its
    // cell, so the middle of the small box is in that cell as it climbs to
    // the gap of one sixteenth over it.
    let cactus = state(BlockKind::Cactus, &[]);
    let world =
      room(&[((8, 64, 8), cactus), ((9, 64, 8), BlockStateId::AIR)]);
    let start = (Vec3::new(5.5, 64.0, 8.5), Vec3::ZERO);
    let feet = Vec3::new(11.0, 64.0, 8.5);
    let (taken, end) = draw(&world, start, feet, 600);
    assert!(taken, "it came to {end:?}");
  }

  #[test]
  fn r677_a_closed_wall_and_a_closed_floor_stop_an_orb_at_any_speed() {
    // The gate is shut by two trapdoors that stand upright in it, 3
    // sixteenths thick, and the player is right behind them.
    let upright = state(
      BlockKind::IronTrapdoor,
      &[(PropertyKey::HorizontalFacing, 3), (PropertyKey::Open, 1)],
    );
    let shut = room(&[
      ((8, 64, 8), upright),
      ((8, 65, 8), upright),
      ((9, 64, 8), BlockStateId::AIR),
      ((9, 65, 8), BlockStateId::AIR),
    ]);
    // A lid in the floor over a hole, with him under it.
    let lidded =
      room(&[((4, 63, 8), lid()), ((4, 62, 8), BlockStateId::AIR)]);
    for speed in [0.0, 0.5, 5.0, 50.0] {
      let along = (Vec3::new(5.5, 64.0, 8.5), Vec3::new(speed, 0.0, 0.0));
      for x in [8.5, 8.53, 9.0] {
        let feet = Vec3::new(x, 64.0, 8.5);
        let (taken, end) = draw(&shut, along, feet, 150);
        assert!(!taken && end.x < 8.0, "at {speed}: {end:?}");
      }
      let down = (Vec3::new(4.5, 67.0, 8.5), Vec3::new(0.0, -speed, 0.0));
      let feet = Vec3::new(4.5, 61.9, 8.5);
      let (taken, end) = draw(&lidded, down, feet, 150);
      assert!(!taken && end.y > 63.999, "at {speed}: {end:?}");
      // And up against a lid that he stands on.
      let up = (Vec3::new(4.5, 63.7, 8.5), Vec3::new(0.0, speed, 0.0));
      let on_it = room(&[((4, 63, 8), lid())]);
      let feet = Vec3::new(4.5, 64.0, 8.5);
      let (taken, end) = draw(&on_it, up, feet, 150);
      assert!(!taken && end.y < 63.8125, "at {speed}: {end:?}");
    }
  }

  #[test]
  fn r677_a_player_reaches_an_orb_from_as_far_as_before() {
    // The room of the orb was its box: a quarter of a block to each side.
    let world = room(&[]);
    let feet = Vec3::new(4.5, 64.0, 8.5);
    let side = 4.5 - 0.3;
    for (gap, taken) in [(0.24, true), (0.26, false)] {
      let at = Vec3::new(side - gap, 64.0, 8.5);
      let got = draw(&world, (at, Vec3::ZERO), feet, 1).0;
      assert_eq!(got, taken, "{gap} from his side");
    }
    // One that lies up to half a block under his feet, beside the edge of
    // what he stands on.
    for (under, taken) in [(0.4, true), (0.6, false)] {
      let above = feet + Vec3::new(0.0, under, 0.0);
      let at = Vec3::new(side - 0.1, 64.0, 8.5);
      let got = draw(&world, (at, Vec3::ZERO), above, 1).0;
      assert_eq!(got, taken, "{under} under his feet");
    }
    // It presses a plate and touches a string with its old height.
    let body = Body::new(feet, ExperienceOrb::body_params());
    let weight = ExperienceOrb::weight(&body);
    assert_eq!(weight.max.y - weight.min.y, 0.5);
    assert_eq!(weight.max.x, body.aabb().max.x);
  }

  #[test]
  fn r677_orbs_merge_as_before_but_not_through_a_wall() {
    let upright = state(
      BlockKind::IronTrapdoor,
      &[(PropertyKey::HorizontalFacing, 3), (PropertyKey::Open, 1)],
    );
    let world = room(&[((8, 64, 8), upright)]);
    let merge = |x: f64, other: f64| {
      let orb = |x: f64| {
        let at = Vec3::new(x, 64.0, 8.5);
        Body::new(at, ExperienceOrb::body_params())
      };
      ExperienceOrb::merges_with(&world, &orb(x), &orb(other))
    };
    assert!(merge(5.0, 5.45) && merge(5.45, 5.0), "side by side");
    assert!(!merge(5.0, 5.55), "too far");
    assert!(!merge(7.9, 8.3) && !merge(8.3, 7.9), "a panel is between");
  }

  #[test]
  fn r677_an_orb_out_of_a_bottle_begins_before_the_block_it_hit() {
    let pos = BlockPos::new(3, 70, 3);
    let low = Vec3::new(3.0, 70.0, 3.0);
    let block = Aabb::new(low, low + Vec3::new(1.0, 1.0, 1.0));
    for face in Direction::ALL {
      let (x, y, z) = face.offset();
      let out = Vec3::new(f64::from(x), f64::from(y), f64::from(z)) * 0.5;
      let point = pos.center() + out;
      let hit = BlockHit { pos, face, point };
      let feet = ExperienceOrb::feet_before(&hit);
      let own = Aabb::of_body(feet, ORB_SIZE, ORB_SIZE);
      assert!(!own.intersects(&block), "{face:?}: it is in the block");
      let grown = own.inflate(ROUNDING, ROUNDING, ROUNDING);
      assert!(grown.intersects(&block), "{face:?}: it is off the block");
    }
  }

  #[test]
  fn r676_an_orb_that_is_collected_mends_what_is_in_the_hand() {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mending = vec![(Enchantment::Mending, 1)];
    let mut stack =
      ItemStack::of(sword, 1, content).with_enchants(mending, content);
    stack.damage = 20;
    *player.inventory.hand_mut(Hand::Main) = Some(stack);
    // 7 points give 14 back, and 3 of the next 7 the other 6.
    for (damage, total) in [(6, 0), (0, 4)] {
      let mut body = Body::new(Vec3::ZERO, ExperienceOrb::body_params());
      let mut orb = ExperienceOrb::new(7);
      let mut rng = Rng::new(1);
      let end = orb.tick(&mut body, 0, &world, &mut player, &mut rng);
      assert_eq!(end, OrbStep::Taken);
      let held = player.inventory.hand(Hand::Main).expect("the sword");
      assert_eq!((held.damage, player.experience.total), (damage, total));
    }
  }

  #[test]
  fn r380_a_collected_orb_gives_its_points_and_is_removed() {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(0.0, 0.0, 0.0), GameMode::Survival, content);
    let mut body = Body::new(player.body.pos, ExperienceOrb::body_params());
    let mut orb = ExperienceOrb::new(7);
    let mut rng = Rng::new(1);
    let end = orb.tick(&mut body, 0, &world, &mut player, &mut rng);
    assert_eq!(end, OrbStep::Taken, "an orb on the player is collected");
    assert_eq!(player.experience.total, 7, "the points went to the player");
  }

  #[test]
  fn r572_a_spectator_neither_draws_nor_collects_an_orb() {
    // L4177: a spectator "cannot interact with blocks or items".
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(0.0, 0.0, 0.0), GameMode::Spectator, content);
    let mut body = Body::new(player.body.pos, ExperienceOrb::body_params());
    let mut orb = ExperienceOrb::new(7);
    let mut rng = Rng::new(1);
    let end = orb.tick(&mut body, 0, &world, &mut player, &mut rng);
    assert_eq!(end, OrbStep::Stays);
    assert_eq!(player.experience.total, 0);
    // One 4 blocks off is not drawn to the side.
    let off = Vec3::new(4.0, 0.0, 0.0);
    let mut far = Body::new(off, ExperienceOrb::body_params());
    let end = orb.tick(&mut far, 0, &world, &mut player, &mut rng);
    assert_eq!(end, OrbStep::Stays);
    assert_eq!(far.velocity.x, 0.0, "no pull");
  }

  #[test]
  fn split_sums_to_the_points() {
    let parts = ExperienceOrb::split(5_000);
    assert_eq!(parts.iter().sum::<u32>(), 5_000);
    assert_eq!(parts[0], 2_477);
    assert_eq!(parts[1], 2_477);
  }

  #[test]
  fn split_of_zero_is_empty() {
    assert!(ExperienceOrb::split(0).is_empty());
  }

  #[test]
  fn split_takes_the_largest_fitting_steps() {
    assert_eq!(ExperienceOrb::split(10), vec![7, 3]);
    assert_eq!(ExperienceOrb::split(1), vec![1]);
  }
}
