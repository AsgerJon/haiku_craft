//! ExperienceOrb: an experience orb (Spec 8.10.2, 9.7.3).
//!
//! The store splits a quantity with `split`, merges orbs that touch
//! with `merges_with` and `merge`, and calls `blast` on an explosion
//! hit. `tick` returns true when the orb is collected, expires, or is
//! destroyed. Mending repair is absent: enchanting is out of v1 (R98).
//! The pull toward a player is our own rate (APPROX, R94).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_player::{Body, BodyParams, Player};
use haiku_world::World;

use crate::item_entity::{
  ground_scale, hazard_at, is_tangible, step_fall, AIR_DRAG, HAZARD_DAMAGE,
};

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

/// Width and height of the orb box, in blocks (R97).
const ORB_SIZE: f64 = 0.5;

/// Eye height of the orb, in blocks (R97).
const ORB_EYE: f64 = 0.25;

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

  /// Whether two orb bodies have centres within `MERGE_RADIUS` (L3820).
  pub(crate) fn merges_with(mine: &Body, theirs: &Body) -> bool {
    let d = mine.aabb().center() - theirs.aabb().center();
    d.length_sq() <= MERGE_RADIUS * MERGE_RADIUS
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

  /// Takes one tick of the orb and returns true when it is removed.
  ///
  /// Order: lifetime, hazards, drift toward and collection by the
  /// player, then motion. A collection adds the orb's points to the
  /// player's experience and removes the orb. A spectator neither draws
  /// nor collects it (L4177; R572).
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    age: u32,
    w: &World,
    player: &mut Player,
  ) -> bool {
    if age >= LIFETIME_TICKS {
      return true;
    }
    body.update_fluids(w);
    if hazard_at(w, body) {
      self.health -= HAZARD_DAMAGE;
      if self.health <= 0.0 {
        return true;
      }
    }
    if is_tangible(player) {
      let here = body.aabb().center();
      let target = player.body.aabb().center();
      let to = target - here;
      let dist = to.length();
      if dist > 0.0 && dist <= ATTRACT_RADIUS {
        body.velocity = body.velocity + to.normalized() * ATTRACT_PULL;
      }
      if body.aabb().intersects(&player.body.aabb()) {
        player.experience.add_points(self.value);
        return true;
      }
    }
    let ground = if body.on_ground {
      ground_scale(w, body)
    } else {
      Vec3::new(1.0, 1.0, 1.0)
    };
    step_fall(body, w, GRAVITY, AIR_DRAG, ground);
    false
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::Content;
  use haiku_core::Rng;
  use haiku_player::GameMode;

  #[test]
  fn r380_a_collected_orb_gives_its_points_and_is_removed() {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(0.0, 0.0, 0.0), GameMode::Survival, content);
    let mut body = Body::new(player.body.pos, ExperienceOrb::body_params());
    let mut orb = ExperienceOrb::new(7);
    let removed = orb.tick(&mut body, 0, &world, &mut player);
    assert!(removed, "an orb on the player is collected");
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
    assert!(!orb.tick(&mut body, 0, &world, &mut player), "it stays");
    assert_eq!(player.experience.total, 0);
    // One 4 blocks off is not drawn to the side.
    let off = Vec3::new(4.0, 0.0, 0.0);
    let mut far = Body::new(off, ExperienceOrb::body_params());
    assert!(!orb.tick(&mut far, 0, &world, &mut player));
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
