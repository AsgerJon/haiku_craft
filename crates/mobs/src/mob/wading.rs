//! How a creature comes out of water and lava (R651).
//!
//! A pool of an arena is one block deep and has a rim of one block. The
//! water is too deep for a jump from its floor, and the pop at the surface
//! (`Body::travel`, L1951) asks for feet from which the rim is one step up
//! (R594). A player holds the jump and swims up there. No creature did, so
//! it stood on the floor of the pool and pushed against the rim.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::FluidKind;
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_player::Body;
use haiku_world::World;

use super::{face, Mob};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from its own cell a creature in lava looks for a bank, in cells
/// along x and z (APPROX, R651). The widest pool of lava in a stronghold is
/// 9 by 2.
const BANK_REACH: i32 = 4;

/// How far under the feet the ground of a bank is looked for, in blocks
/// (structural).
const GROUND_PROBE: f64 = 0.1;

/// How deep lava stands on a creature that no longer swims up, in blocks
/// (APPROX, R651): deep enough to stay in it, so that it keeps its way, and
/// little enough that the rim of a pool is one step up.
const FLOATS: f64 = 0.45;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// What `step`, the input and the speed that the goal of the creature
  /// gives in this tick, becomes in water and in lava. `gait` is the speed
  /// at which it walks about.
  ///
  /// In water one that walks against a wall swims up along it, until the
  /// pop at the surface puts it on the rim. In lava it walks to the nearest
  /// bank, whatever its goal is, and swims up to the surface on the way,
  /// unless lava does not hurt it. A villager has its own way ashore
  /// (`Stride`).
  pub(super) fn wade(
    &self,
    body: &mut Body,
    w: &World,
    step: (Vec3, f64),
    gait: f64,
  ) -> (Vec3, f64) {
    if self.villager.is_some() {
      return step;
    }
    let (input, speed) = step;
    let sunk = body.in_lava && lava_over(body, w) > FLOATS;
    if body.in_lava && !body.params.fire_immune {
      if let Some(bank) = nearest_bank(body, w) {
        face(body, bank.x - body.pos.x, bank.z - body.pos.z);
        let up = if sunk { 1.0 } else { 0.0 };
        return (Vec3::new(0.0, up, 1.0), speed.max(gait));
      }
    }
    let blocked = body.in_water && body.horizontal_collision;
    if input.z > 0.0 && (sunk || blocked) {
      return (Vec3::new(input.x, 1.0, input.z), speed);
    }
    step
  }
}

/// How high the lava in the cell of the feet stands over them, in blocks,
/// and 0 when there is none.
fn lava_over(body: &Body, w: &World) -> f64 {
  let cell = BlockPos::containing(body.pos);
  w.fluid(cell)
    .filter(|fluid| fluid.kind == FluidKind::Lava)
    .map_or(0.0, |fluid| {
      f64::from(cell.y) + f64::from(fluid.height()) - body.pos.y
    })
}

/// The nearest place on dry ground beside the fluid that `body` is in, at
/// the level of its cell or one block higher, where its whole body has room.
/// `None` when there is none within `BANK_REACH`.
fn nearest_bank(body: &Body, w: &World) -> Option<Vec3> {
  let own = BlockPos::containing(body.pos);
  let (width, height) = (body.params.width, body.params.height);
  let mut best: Option<(f64, Vec3)> = None;
  for dx in -BANK_REACH..=BANK_REACH {
    for dz in -BANK_REACH..=BANK_REACH {
      for up in [0, 1] {
        let cell = own.add(dx, up, dz);
        let feet = Vec3::new(
          f64::from(cell.x) + 0.5,
          f64::from(cell.y),
          f64::from(cell.z) + 0.5,
        );
        let far = (feet - body.pos).horizontal_length();
        if best.is_some_and(|(nearest, _)| far >= nearest) {
          continue;
        }
        let room = Aabb::of_body(feet, width, height);
        let under = room.offset(Vec3::new(0.0, -GROUND_PROBE, 0.0));
        let stands = w.fluid(cell).is_none()
          && w.collisions(room).is_empty()
          && !w.collisions(under).is_empty();
        if stands {
          best = Some((far, feet));
        }
      }
    }
  }
  best.map(|(_, feet)| feet)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, MobKind, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights, EntityId, Rng};
  use haiku_player::{BodyParams, GameMode, Player};
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::super::is_fire_immune;
  use super::*;
  use crate::mob_tick_context::MobTickContext;

  /// The middle of the pool of the tests.
  const MIDDLE: Vec3 = Vec3::new(8.5, 1.0, 8.5);

  /// A stone floor at y 0 with a pool of `fluid` on it, 3 by 3 and one
  /// block deep, in a rim of one block, as `ArenaSketch::basin` has it.
  fn pool(fluid: BlockKind) -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    w.insert_chunk(chunk);
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut put = |x: i32, y: i32, z: i32, kind: BlockKind| {
      let state = c.blocks.default_state(kind);
      w.set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
        .expect("the test chunk is loaded");
    };
    for x in 0..16 {
      for z in 0..16 {
        put(x, 0, z, stone);
        match (x - 8_i32).abs().max((z - 8_i32).abs()) {
          0 | 1 => put(x, 1, z, fluid),
          2 => put(x, 1, z, stone),
          _ => {}
        }
      }
    }
    w
  }

  /// The body of a creature of `kind` on the floor in the middle of the
  /// pool.
  fn body_of(kind: MobKind) -> Body {
    let def = Content::get().mob(kind);
    let params = BodyParams {
      width: def.width,
      height: def.height,
      eye_height: def.eye_height,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: def.fall_immune,
      fire_immune: is_fire_immune(kind),
    };
    Body::new(MIDDLE, params)
  }

  /// The ticks until a creature of `kind` that hunts a player beside the
  /// pool of `fluid` stands on the rim or behind it, 200 at most.
  fn ticks_to_leave(kind: MobKind, fluid: BlockKind) -> u32 {
    let c = Content::get();
    let mut w = pool(fluid);
    let feet = Vec3::new(13.5, 1.0, 8.5);
    let mut player = Player::new(feet, GameMode::Survival, c);
    let mut rng = Rng::new(9);
    let mut mob = Mob::new(kind, c, &mut rng);
    // The fire does not end the test.
    mob.health = 1000.0;
    let mut body = body_of(kind);
    for tick in 1..=200 {
      body.update_fluids(&w);
      let mut ctx = MobTickContext {
        world: &mut w,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      mob.tick(EntityId(1), &mut body, &mut ctx, None);
      let out = (body.pos.x - MIDDLE.x)
        .abs()
        .max((body.pos.z - MIDDLE.z).abs());
      if body.on_ground && out > 1.5 {
        return tick;
      }
    }
    200
  }

  #[test]
  fn r651_a_creature_climbs_out_of_water_one_block_deep() {
    for kind in [MobKind::Zombie, MobKind::Creeper] {
      let ticks = ticks_to_leave(kind, BlockKind::Water);
      assert!(ticks < 120, "{kind:?} is still in the pool");
    }
  }

  #[test]
  fn r651_a_creature_leaves_lava_by_the_nearest_bank() {
    let ticks = ticks_to_leave(MobKind::Zombie, BlockKind::Lava);
    assert!(ticks < 80, "it is still in the lava");
    // From a place near the west rim it goes west, though its prey is in
    // the east.
    let w = pool(BlockKind::Lava);
    let mut body = body_of(MobKind::Zombie);
    body.pos = Vec3::new(7.4, 1.0, 8.5);
    let bank = nearest_bank(&body, &w).expect("a rim is near");
    assert_eq!(bank, Vec3::new(6.5, 2.0, 8.5));
  }

  #[test]
  fn r651_what_walks_on_dry_land_walks_as_before() {
    let c = Content::get();
    let w = pool(BlockKind::Water);
    let mob = Mob::new(MobKind::Zombie, c, &mut Rng::new(3));
    let mut body = body_of(MobKind::Zombie);
    let step = (Vec3::new(0.0, 0.0, 1.0), 0.2);
    body.horizontal_collision = true;
    assert_eq!(mob.wade(&mut body, &w, step, 0.1), step);
    // In water it swims up only against a wall.
    body.in_water = true;
    body.horizontal_collision = false;
    assert_eq!(mob.wade(&mut body, &w, step, 0.1), step);
    body.horizontal_collision = true;
    let up = (Vec3::new(0.0, 1.0, 1.0), 0.2);
    assert_eq!(mob.wade(&mut body, &w, step, 0.1), up);
    // One that stands still stays where it is.
    let still = (Vec3::ZERO, 0.0);
    assert_eq!(mob.wade(&mut body, &w, still, 0.1), still);
  }
}
