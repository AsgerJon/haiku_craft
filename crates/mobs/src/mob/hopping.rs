//! How a creature gets over a block in its way (the playtest of 28 December
//! 2026, 15; R667).
//!
//! A body walks up what is no higher than its step of 0.6 blocks. Until R667
//! no creature but the villager ever jumped, so all others stood before the
//! first full block. Villagers have rules of their own (`Stride::jump`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Vec3};
use haiku_player::Body;
use haiku_world::World;

use super::Mob;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far ahead the look for a way over what stops it goes, in blocks (own
/// tunable, R667): so far that the box lies over the edge of the next cell,
/// also when it comes at an angle.
const LOOK_AHEAD: f64 = 0.4;

/// The heights at which the way has to be free, in blocks, of which one is
/// enough (APPROX, R667). A jump goes up 1.25. The first one is for a low
/// ceiling, which cuts the jump short over a whole block. The second one is
/// for a block with something flat on it. A fence is higher than both.
const RISES: [f64; 2] = [1.01, 1.2];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// Has the creature jump when the input `input` walks it against something
  /// that a jump leads over. In water and in lava it climbs out in another
  /// way (`Mob::wade`).
  pub(super) fn hop(&self, body: &mut Body, w: &World, input: Vec3) {
    let walks = input.z > 0.0 && self.villager.is_none();
    let stopped = body.on_ground && body.horizontal_collision;
    let wet = body.in_water || body.in_lava;
    if walks && stopped && !wet && leads_over(body, w) {
      body.jump(w);
    }
  }
}

/// Whether there is room for `body` over what stops it, and above it for the
/// way up.
fn leads_over(body: &Body, w: &World) -> bool {
  let ahead = Vec3::from_angles(body.yaw, 0.0) * LOOK_AHEAD;
  let (width, height) = (body.params.width, body.params.height);
  let is_free = |at: Vec3| {
    w.collisions(Aabb::of_body(at, width, height)).is_empty()
  };
  RISES.into_iter().any(|rise| {
    let up = body.pos + Vec3::new(0.0, rise, 0.0);
    is_free(up) && is_free(up + ahead)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, MobKind, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, EntityId, Rng};
  use haiku_player::{BodyParams, GameMode, Player};
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::mob_tick_context::MobTickContext;

  /// Where the creatures of the tests stand.
  const START: Vec3 = Vec3::new(3.5, 1.0, 8.5);

  /// A stone floor at y 0 with a wall across it at x 7, `wall` blocks high,
  /// and a ceiling whose lower side is at y `room` + 1.
  fn hall(wall: i32, room: i32) -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    w.insert_chunk(chunk);
    let stone =
      c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let mut put = |x: i32, y: i32, z: i32| {
      w.set_block(BlockPos::new(x, y, z), stone, SetBlockFlags::RAW)
        .expect("the test chunk is loaded");
    };
    for x in 0..16 {
      for z in 0..16 {
        put(x, 0, z);
        put(x, room + 1, z);
      }
    }
    for z in 0..16 {
      for y in 1..=wall {
        put(7, y, z);
      }
    }
    w
  }

  /// The body of a creature of `kind` at `START`.
  fn body_of(kind: MobKind) -> Body {
    let def = Content::get().mob(kind);
    let params = BodyParams {
      width: def.width,
      height: def.height,
      eye_height: def.eye_height,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: def.fall_immune,
      fire_immune: false,
    };
    Body::new(START, params)
  }

  /// Whether a creature of `kind` that hunts a player at `prey` gets behind
  /// the wall of `w` within 120 ticks.
  fn gets_over(kind: MobKind, w: &mut World, prey: Vec3) -> bool {
    let c = Content::get();
    let mut player = Player::new(prey, GameMode::Survival, c);
    let mut rng = Rng::new(9);
    let mut mob = Mob::new(kind, c, &mut rng);
    let mut body = body_of(kind);
    for _ in 0..120 {
      body.update_fluids(w);
      let mut ctx = MobTickContext {
        world: w,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      mob.tick(EntityId(1), &mut body, &mut ctx, None);
      if body.pos.x > 7.5 && body.on_ground {
        return true;
      }
    }
    false
  }

  #[test]
  fn r667_a_creature_jumps_over_one_block_and_not_over_two() {
    // Straight on, and at an angle.
    for prey in [Vec3::new(12.5, 1.0, 8.5), Vec3::new(11.5, 1.0, 13.5)] {
      for kind in [MobKind::Zombie, MobKind::Creeper] {
        assert!(gets_over(kind, &mut hall(1, 8), prey), "{kind:?}");
        assert!(!gets_over(kind, &mut hall(2, 8), prey), "{kind:?}");
      }
    }
  }

  #[test]
  fn r667_a_low_ceiling_still_leaves_room_for_the_step() {
    let prey = Vec3::new(12.5, 1.0, 8.5);
    // Three blocks of air: two over the block, and it is 1.95 high.
    assert!(gets_over(MobKind::Zombie, &mut hall(1, 3), prey));
    // Under two there is no way through.
    assert!(!gets_over(MobKind::Zombie, &mut hall(1, 2), prey));
  }

  #[test]
  fn r667_what_stands_or_is_not_stopped_stays_on_the_ground() {
    let c = Content::get();
    let w = hall(1, 8);
    let mob = Mob::new(MobKind::Zombie, c, &mut Rng::new(3));
    let mut body = body_of(MobKind::Zombie);
    // Before the wall, with the look to it, which is the east.
    body.pos = Vec3::new(6.69, 1.0, 8.5);
    body.yaw = -90.0;
    body.on_ground = true;
    let ahead = Vec3::new(0.0, 0.0, 1.0);
    mob.hop(&mut body, &w, ahead);
    assert_eq!(body.velocity.y, 0.0, "nothing stops it");
    body.horizontal_collision = true;
    mob.hop(&mut body, &w, Vec3::ZERO);
    assert_eq!(body.velocity.y, 0.0, "it does not walk");
    mob.hop(&mut body, &w, ahead);
    assert!(body.velocity.y > 0.0 && !body.on_ground);
  }
}
