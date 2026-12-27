//! LightningBolt: a short-lived strike (Spec 1.5.6, 8.10.7).
//!
//! The store creates a bolt when the world reports a lightning
//! candidate and picks the target with the store's own scan. The bolt is
//! not saved. The store applies the entity effects at once, using
//! `in_damage_range`, `DAMAGE`, and `FIRE_TICKS`.
//! `tick` places fire on the strike cell and counts the life down.
//!
//! A struck villager becomes a witch (villager document, 13.6; R576:
//! `EntityStore::turn`).
//!
//! Absent: the tracking range (no network in v1), the Pig conversion (its
//! target is out of the v1 roster, R96), and the strike rule's 8 point
//! figure (Spec 10.1.2 leaves it unverified). The
//! 15 block detection radius (L264) has no v1 user, so it is absent too.
//! A creeper is charged by a strike within `CHARGE_RANGE` (Spec 7.5), which
//! is wider than the damage radius here, so it need not be struck.
//!
//! The skeleton horse trap of Spec 1.5.6 is absent too: a strike
//! spawns no horse (R105).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_player::{Body, BodyParams};
use haiku_world::{SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Radius of the strike's damage, in blocks (L264).
pub const DAMAGE_RADIUS: f64 = 3.0;

/// Damage of a bolt to a creature or player (L4610).
pub const DAMAGE: f32 = 5.0;

/// Ticks a victim stays alight after a bolt (L2056, 8 seconds).
pub const FIRE_TICKS: i32 = 160;

/// Ticks a bolt lasts (APPROX, R96).
const LIFE_TICKS: i32 = 2;

/// Width and height of the bolt box, in blocks; the box is not used by
/// any rule (R97).
const BOLT_SIZE: f64 = 1.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A lightning bolt at its strike point.
///
/// `life` counts down to zero, and `struck` is true once the strike has
/// set its fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LightningBolt {
  /// Ticks left before the bolt is removed (APPROX, R96).
  pub life: i32,
  /// Whether the strike's block effect has run.
  pub struck: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightningBolt {
  /// A fresh bolt that has not struck yet.
  pub fn new() -> LightningBolt {
    LightningBolt {
      life: LIFE_TICKS,
      struck: false,
    }
  }

  /// The body parameters of a bolt; its box is unused (R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: BOLT_SIZE,
      height: BOLT_SIZE,
      eye_height: 0.0,
      gravity: 0.0,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: true,
    }
  }

  /// Whether `target` lies within `DAMAGE_RADIUS` of `centre` (L264).
  pub fn in_damage_range(centre: Vec3, target: &Aabb) -> bool {
    within(centre, target, DAMAGE_RADIUS)
  }

  /// Takes one tick of the bolt and returns true when it is removed.
  ///
  /// On the first tick the strike cell takes fire when it is air and the
  /// fire can survive there (L2011, APPROX, R96).
  ///
  /// # Panics
  ///
  /// When the strike cell is in an unloaded chunk, which the store never
  /// strikes.
  pub(crate) fn tick(&mut self, body: &Body, w: &mut World) -> bool {
    if !self.struck {
      self.struck = true;
      ignite(body, w);
    }
    self.life -= 1;
    self.life <= 0
  }
}

impl Default for LightningBolt {
  /// The same as `LightningBolt::new`.
  fn default() -> LightningBolt {
    LightningBolt::new()
  }
}

/// Whether the box `target` lies within `radius` of `centre`.
fn within(centre: Vec3, target: &Aabb, radius: f64) -> bool {
  let x = centre.x.clamp(target.min.x, target.max.x);
  let y = centre.y.clamp(target.min.y, target.max.y);
  let z = centre.z.clamp(target.min.z, target.max.z);
  let d = Vec3::new(x, y, z) - centre;
  d.length_sq() <= radius * radius
}

/// Sets fire on the strike cell when it is air and the fire survives.
///
/// The cell above the top layer reads as air but takes no block (L70), so
/// a bolt on a block at the build limit sets no fire (R572).
///
/// # Panics
///
/// When the strike cell is in an unloaded chunk, which the store never
/// strikes.
fn ignite(body: &Body, w: &mut World) {
  let cell = BlockPos::containing(body.pos);
  if !w.dimension.heights.contains_y(cell.y) {
    return;
  }
  let is_air = w.block(cell) == Some(BlockStateId::AIR);
  if !is_air {
    return;
  }
  let fire = w.content().blocks.default_state(BlockKind::Fire);
  if !w.can_survive(fire, cell) {
    return;
  }
  w.set_block(cell, fire, SetBlockFlags::DEFAULT)
    .expect("a strike cell in a loaded chunk accepts fire");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, RockKind};
  use haiku_core::{Aabb, BlockPos, Vec3};
  use haiku_player::Body;
  use haiku_world::SetBlockFlags;

  use super::LightningBolt;
  use crate::natural_spawner::tests::sealed_world;

  fn unit_box_at(x: f64) -> Aabb {
    Aabb::new(Vec3::new(x, 0.0, 0.0), Vec3::new(x + 1.0, 1.0, 1.0))
  }

  #[test]
  fn damage_range_is_three_blocks() {
    let centre = Vec3::new(0.5, 0.5, 0.5);
    assert!(LightningBolt::in_damage_range(centre, &unit_box_at(3.0)));
    assert!(!LightningBolt::in_damage_range(centre, &unit_box_at(4.0)));
  }

  /// The kind of the cell at (8, `y`, 8) after a bolt struck there, on a
  /// stone block directly below it (R572).
  fn struck_cell(y: i32) -> BlockKind {
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut world = sealed_world(stone);
    let state = world.content().blocks.default_state(stone);
    world
      .set_block(BlockPos::new(8, y - 1, 8), state, SetBlockFlags::DEFAULT)
      .expect("the block below is in the height range");
    let feet = Vec3::new(8.5, f64::from(y), 8.5);
    let body = Body::new(feet, LightningBolt::body_params());
    let mut bolt = LightningBolt::new();
    assert!(!bolt.tick(&body, &mut world), "a bolt lasts two ticks");
    assert!(bolt.tick(&body, &mut world), "it is gone after them");
    let cell = world.block(BlockPos::new(8, y, 8)).expect("loaded");
    world.content().blocks.kind_of(cell)
  }

  #[test]
  fn r572_a_bolt_above_the_top_layer_sets_no_fire_and_does_not_panic() {
    // Layer 319 is the highest of the Overworld, so a block there has its
    // top face at y 320, where the strike lands and no block can be.
    assert_eq!(struck_cell(319), BlockKind::Fire, "the last layer burns");
    assert_eq!(struck_cell(320), BlockKind::Air, "nothing above it");
  }
}
