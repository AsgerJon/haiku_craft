//! Arrow: a flying or stuck arrow (Spec 8.10.6, 10.6.1, 6.6.2).
//!
//! `tick` flies the arrow. It returns the entity the arrow struck this
//! tick; the store then hurts that entity with `impact_damage`, and
//! removes the arrow. A stuck arrow stays in its block and `tick` only
//! counts it. The store removes a stuck arrow once `expired` is true,
//! and removes it when `try_pickup` returns true.
//!
//! The arrow point is the centre of its box. Enchantments are absent:
//! Power, Punch, Piercing, and Flame do not change damage, pierce, or
//! fire (enchanting is out of v1, R98). Tipped arrows (potions) and the
//! Breeze deflection are absent too, since neither is in v1 (R98).
//! Spec 6.6.2 says arrows vanish 1200 ticks after spawning, while 8.10.6
//! says 1200 ticks after landing; we follow 8.10.6 (R99).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams, GameMode, Player};
use haiku_world::{FluidMode, World};

use crate::item_entity::kind_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity per tick, in blocks per tick squared (L3838).
const GRAVITY: f64 = 0.05;

/// Drag per tick in air (L3838).
const AIR_DRAG: f64 = 0.99;

/// Drag per tick in water (L3838, L4757).
const WATER_DRAG: f64 = 0.6;

/// Ticks a stuck arrow stays after it lands (L3838).
pub const STUCK_LIFE: u32 = 1_200;

/// Base damage per unit of speed (L2604).
pub const BASE_DAMAGE: f64 = 2.0;

/// Ticks a creature stays alight after a flaming arrow hits (L4755).
pub const FLAME_TICKS: i32 = 100;

/// Width and height of the arrow box, in blocks (R97).
const ARROW_SIZE: f64 = 0.5;

/// Eye height of the arrow, in blocks (R97).
const ARROW_EYE: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An arrow shot by a player or a creature.
///
/// `pickup` is true when a player may collect the arrow after it lands.
/// `burning` is set by a flaming shot or by passing through fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Arrow {
  /// The entity that shot the arrow, if it still counts.
  pub owner: Option<EntityId>,
  /// Whether the owner is the player.
  pub owner_is_player: bool,
  /// Whether the arrow is a critical hit (L4754).
  pub critical: bool,
  /// The block the arrow is stuck in, once it lands (L3838).
  pub stuck: Option<BlockPos>,
  /// Ticks since the arrow stuck (L3838).
  pub stuck_ticks: u32,
  /// Whether a player may pick the arrow up after it lands.
  pub pickup: bool,
  /// Whether the arrow sets its victim alight (L4755).
  pub burning: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Arrow {
  /// A flying arrow with the given origin and flags.
  pub fn new(
    owner: Option<EntityId>,
    owner_is_player: bool,
    critical: bool,
    pickup: bool,
    burning: bool,
  ) -> Arrow {
    Arrow {
      owner,
      owner_is_player,
      critical,
      stuck: None,
      stuck_ticks: 0,
      pickup,
      burning,
    }
  }

  /// The body parameters of an arrow (L3838, R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: ARROW_SIZE,
      height: ARROW_SIZE,
      eye_height: ARROW_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: false,
    }
  }

  /// The damage of a hit at the arrow's current speed (L2604, L4753).
  ///
  /// It is the speed in blocks per tick times 2, rounded up. A critical
  /// arrow adds a whole number from 0 up to, but not including,
  /// `damage / 2 + 2` (L4754).
  pub fn impact_damage(&self, body: &Body, rng: &mut Rng) -> f32 {
    let base = (body.velocity.length() * BASE_DAMAGE).ceil();
    let total = if self.critical {
      let spread = ((base / 2.0) + 2.0).ceil() as u32;
      base + f64::from(rng.below(spread))
    } else {
      base
    };
    total as f32
  }

  /// Whether a stuck arrow has outlived its life and must be removed
  /// (L3838).
  pub fn expired(&self) -> bool {
    self.stuck.is_some() && self.stuck_ticks > STUCK_LIFE
  }

  /// Flies the arrow by one tick and returns the entity it struck.
  ///
  /// `targets` lists the boxes of entities that can be hit, with their
  /// ids. The owner is never hit. A struck entity returns `Some` and the
  /// arrow must then be removed by the store after the hit. A block hit
  /// sticks the arrow and returns `None`. Otherwise the arrow moves,
  /// drags (L3838, L4757), and falls (L3838).
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
    targets: &[(EntityId, Aabb)],
  ) -> Option<EntityId> {
    if self.stuck.is_some() {
      self.stuck_ticks += 1;
      return None;
    }
    body.update_fluids(w);
    let from = body.aabb().center();
    let velocity = body.velocity;
    let to = from + velocity;
    let len = velocity.length();
    let cell = BlockPos::containing(from);
    if matches!(kind_at(w, cell), Some(BlockKind::Fire)) {
      self.burning = true;
    }
    let block = w.raycast(from, to, FluidMode::Ignore);
    let block_dist = block.as_ref().map(|hit| (hit.point - from).length());
    let mut struck: Option<(f64, EntityId)> = None;
    for &(id, aabb) in targets {
      if self.owner == Some(id) {
        continue;
      }
      if let Some((t, _)) = aabb.ray(from, to) {
        let d = t * len;
        if struck.is_none_or(|(best, _)| d < best) {
          struck = Some((d, id));
        }
      }
    }
    if let Some((d, id)) = struck {
      if block_dist.is_none_or(|b| d <= b) {
        return Some(id);
      }
    }
    if let Some(hit) = block {
      body.pos = body.pos + (hit.point - from);
      body.velocity = Vec3::ZERO;
      self.stuck = Some(hit.pos);
      self.stuck_ticks = 0;
      return None;
    }
    body.prev_pos = body.pos;
    body.pos = body.pos + velocity;
    let drag = if body.in_water { WATER_DRAG } else { AIR_DRAG };
    let v = velocity * drag;
    body.velocity = Vec3::new(v.x, v.y - GRAVITY, v.z);
    orient(body);
    None
  }

  /// Gives the arrow to a player who touches it, and returns true when
  /// the arrow is then removed.
  ///
  /// Only a stuck arrow with `pickup` set can be taken. A creative
  /// player takes it without gaining an arrow. Otherwise the arrow item
  /// goes to the inventory, and the arrow stays when none fits.
  pub(crate) fn try_pickup(
    &self,
    body: &Body,
    player: &mut Player,
    c: &Content,
  ) -> bool {
    if !self.pickup || self.stuck.is_none() || player.dead {
      return false;
    }
    if !body.aabb().intersects(&player.body.aabb()) {
      return false;
    }
    if matches!(player.game_mode, GameMode::Creative) {
      return true;
    }
    let stack = ItemStack::of(ItemKind::Arrow, 1, c);
    player.inventory.insert(stack, c).is_none()
  }
}

/// Points the body along its velocity (rendering only).
///
/// The angles follow `Vec3::from_angles`, so a body facing its velocity
/// reads back the same direction.
fn orient(body: &mut Body) {
  let v = body.velocity;
  let horizontal = v.horizontal_length();
  body.yaw = (-v.x).atan2(v.z).to_degrees() as f32;
  body.pitch = (-v.y).atan2(horizontal).to_degrees() as f32;
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{Rng, Vec3};
  use haiku_player::Body;

  use super::Arrow;

  fn moving(speed: f64) -> Body {
    let mut body = Body::new(Vec3::ZERO, Arrow::body_params());
    body.velocity = Vec3::new(speed, 0.0, 0.0);
    body
  }

  #[test]
  fn plain_hit_is_speed_times_two_rounded_up() {
    let arrow = Arrow::new(None, false, false, false, false);
    let mut rng = Rng::new(3);
    let dmg = arrow.impact_damage(&moving(3.0), &mut rng);
    assert_eq!(dmg, 6.0);
  }

  #[test]
  fn critical_hit_adds_less_than_the_spread() {
    let arrow = Arrow::new(None, false, true, false, false);
    let mut rng = Rng::new(9);
    for _ in 0..200 {
      let dmg = arrow.impact_damage(&moving(3.0), &mut rng);
      assert!((6.0..11.0).contains(&dmg));
    }
  }

  #[test]
  fn stuck_arrow_expires_after_its_life() {
    let mut arrow = Arrow::new(None, false, false, false, false);
    arrow.stuck = Some(haiku_core::BlockPos::new(0, 0, 0));
    arrow.stuck_ticks = 1_201;
    assert!(arrow.expired());
    arrow.stuck_ticks = 1_200;
    assert!(!arrow.expired());
  }
}
