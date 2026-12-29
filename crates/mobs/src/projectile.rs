//! Projectiles: the flight that arrows and other projectiles share (Spec
//! 8.10.6, 6.6.2; R366).
//!
//! A projectile flies by its `Ballistics`. Each tick it moves by its
//! velocity, then drags and falls (L3838), by the share of its gravity
//! that the dimension leaves (R626). `fly` stops it at the first
//! block or entity on its path and reports what it met. A block hit is
//! returned as a `BlockHit`, so the world can let a target or a button
//! react (`World::projectile_hit`). An entity hit is returned as the id, so
//! the store deals the damage once and removes the projectile. A projectile
//! that meets nothing keeps flying.
//!
//! The spec gives no time limit for a projectile in flight, so none is set
//! here (gap, R366). A projectile that has stuck lives `stuck_life` ticks
//! after it stuck, and the store removes it then.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, EntityId, Vec3};
use haiku_player::Body;
use haiku_world::{BlockHit, FluidMode, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The flight rules of one kind of projectile (L3838, L2211; R366).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Ballistics {
  /// Downward acceleration per tick, in blocks per tick squared (L3838),
  /// where the dimension leaves all of it (R626).
  pub(crate) gravity: f64,
  /// The share of its speed kept per tick in air (L3838).
  pub(crate) air_drag: f64,
  /// The share of its speed kept per tick in water (L3838, L4757).
  pub(crate) water_drag: f64,
  /// Whether the projectile is pickup-style, which holds a target longer
  /// (L2211).
  pub(crate) pickup_style: bool,
  /// Ticks a projectile lives after it sticks in a block (L3838).
  pub(crate) stuck_life: u32,
  /// How much larger a body counts on every side for the projectile, in
  /// blocks (bow document, 7; R690): 0 for all but a creature's arrow.
  pub(crate) margin: f64,
}

/// What one tick of flight met (R366).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum FlightStep {
  /// Nothing was met, so the projectile moved.
  Flying,
  /// An entity was met first. The projectile did not move.
  Struck(EntityId),
  /// A block was met first. The projectile stopped at the hit point.
  Blocked(BlockHit),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Ballistics {
  /// The share of the way from `from` to `to` after which the projectile
  /// meets the body `aabb`, or `None` when it passes it.
  ///
  /// With a `margin` the body counts as that much larger. A projectile that
  /// is within the margin already has met it: so an archer hits who stands
  /// before its bow, and who steps into the way of an arrow is hit (R690).
  /// But a body whose middle lies behind it is not on its way. Creatures do
  /// not push each other apart, and archers that stand close together would
  /// shoot each other in the back.
  /// Without one the rule is that of R366, by which it has to come from
  /// outside.
  pub(crate) fn meets(
    &self,
    aabb: &Aabb,
    from: Vec3,
    to: Vec3,
  ) -> Option<f64> {
    if self.margin <= 0.0 {
      return aabb.ray(from, to).map(|(share, _)| share);
    }
    let grown = aabb.inflate(self.margin, self.margin, self.margin);
    if grown.contains(from) {
      let ahead = (aabb.center() - from).dot(to - from) > 0.0;
      return ahead.then_some(0.0);
    }
    grown.ray(from, to).map(|(share, _)| share)
  }
}

/// Flies `body` by one tick under `rules` and reports what it met (R366).
///
/// `targets` lists the boxes that can be struck, with their ids, which
/// count as larger by the margin of `rules` (`Ballistics::meets`). `owner`
/// is never struck. An entity met before the first block wins, and the
/// projectile then stays where it is. A block met first stops the
/// projectile at the hit point. Otherwise it moves, drags (L3838, L4757),
/// and falls (L3838). Of one that has moved, also into a block, `prev_pos`
/// is where it was before, so that its whole way in the tick is known
/// (R640).
pub(crate) fn fly(
  body: &mut Body,
  w: &World,
  rules: &Ballistics,
  owner: Option<EntityId>,
  targets: &[(EntityId, Aabb)],
) -> FlightStep {
  let from = body.aabb().center();
  let velocity = body.velocity;
  let to = from + velocity;
  let len = velocity.length();
  let block = w.raycast(from, to, FluidMode::Ignore);
  let block_dist = block.as_ref().map(|hit| (hit.point - from).length());
  let mut struck: Option<(f64, EntityId)> = None;
  for &(id, aabb) in targets {
    if owner == Some(id) {
      continue;
    }
    if let Some(t) = rules.meets(&aabb, from, to) {
      let d = t * len;
      if struck.is_none_or(|(best, _)| d < best) {
        struck = Some((d, id));
      }
    }
  }
  if let Some((d, id)) = struck {
    if block_dist.is_none_or(|b| d <= b) {
      return FlightStep::Struck(id);
    }
  }
  body.prev_pos = body.pos;
  if let Some(hit) = block {
    body.pos = body.pos + (hit.point - from);
    body.velocity = Vec3::ZERO;
    return FlightStep::Blocked(hit);
  }
  body.pos = body.pos + velocity;
  let drag = if body.in_water {
    rules.water_drag
  } else {
    rules.air_drag
  };
  let v = velocity * drag;
  let pull = w.dimension.pull(rules.gravity);
  body.velocity = Vec3::new(v.x, v.y - pull, v.z);
  orient(body);
  FlightStep::Flying
}

/// Points the body along its velocity (rendering only).
///
/// The angles follow `Vec3::from_angles`, so a body facing its velocity
/// reads back the same direction.
pub(crate) fn orient(body: &mut Body) {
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
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{
    Aabb, BlockPos, ChunkPos, Direction, DimensionHeights, EntityId, Rng,
    Vec3,
  };
  use haiku_player::Body;
  use haiku_world::{Chunk, SetBlockFlags, World};

  use super::{fly, Ballistics, FlightStep};
  use crate::arrow::{Arrow, ARROW_RULES};

  /// A world with one empty loaded chunk at the origin.
  fn empty_world() -> World {
    let mut w = World::new(1, Rng::new(1), Content::get());
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    w.insert_chunk(chunk);
    w
  }

  /// An arrow body with its feet at `feet`, moving at `velocity`.
  fn shot(feet: Vec3, velocity: Vec3) -> Body {
    let mut body = Body::new(feet, Arrow::body_params());
    body.velocity = velocity;
    body
  }

  /// An arrow at 0.5, 100, 0.5 moving 1 block per tick along +x.
  fn eastward() -> Body {
    shot(Vec3::new(0.5, 100.0, 0.5), Vec3::new(1.0, 0.0, 0.0))
  }

  /// One tick of an arrow's flight under the spec's arrow rules.
  fn tick_arrow(body: &mut Body, w: &World) -> FlightStep {
    fly(body, w, &ARROW_RULES, None, &[])
  }

  #[test]
  fn r366_a_projectile_falls_on_the_spec_arc() {
    let w = empty_world();
    let mut body = eastward();
    let start = body.pos;
    assert_eq!(tick_arrow(&mut body, &w), FlightStep::Flying);
    assert!((body.pos.x - start.x - 1.0).abs() < 1e-9, "one block on");
    assert!((body.pos.y - start.y).abs() < 1e-9, "no fall in tick 1");
    assert!((body.velocity.y + 0.05).abs() < 1e-9, "gravity in tick 1");
    assert_eq!(tick_arrow(&mut body, &w), FlightStep::Flying);
    assert!((body.pos.x - start.x - 1.99).abs() < 1e-9, "drag 0.99");
    assert!((body.pos.y - start.y + 0.05).abs() < 1e-9, "fall in tick 2");
  }

  #[test]
  fn r366_the_rules_set_the_gravity_and_the_drag() {
    let w = empty_world();
    let rules = Ballistics {
      gravity: 0.0,
      air_drag: 1.0,
      water_drag: 0.6,
      pickup_style: false,
      stuck_life: 10,
      margin: 0.0,
    };
    let mut body = eastward();
    assert_eq!(fly(&mut body, &w, &rules, None, &[]), FlightStep::Flying);
    assert_eq!(body.velocity, Vec3::new(1.0, 0.0, 0.0));
  }

  #[test]
  fn r690_a_margin_makes_a_body_larger_and_covers_who_is_within_it() {
    let w = empty_world();
    let wide = Ballistics {
      margin: 0.3,
      ..ARROW_RULES
    };
    let foe = EntityId(4);
    let box_at = |x: f64, z: f64| {
      Aabb::of_body(Vec3::new(x, 99.5, z), 0.6, 1.8)
    };
    let step = |rules: &Ballistics, target: Aabb| {
      fly(&mut eastward(), &w, rules, None, &[(foe, target)])
    };
    // It passes 0.55 blocks beside the middle of a body 0.6 wide.
    let beside = box_at(1.1, 1.05);
    assert_eq!(step(&wide, beside), FlightStep::Struck(foe));
    assert_eq!(step(&ARROW_RULES, beside), FlightStep::Flying);
    // 0.65 blocks are too far for both.
    let far = box_at(1.1, 1.15);
    assert_eq!(step(&wide, far), FlightStep::Flying);
    // It starts within the margin of this one.
    let close = box_at(1.0, 0.5);
    assert_eq!(step(&wide, close), FlightStep::Struck(foe));
    // And within that of this one, which stands behind it.
    let behind = box_at(0.0, 0.5);
    assert_eq!(step(&wide, behind), FlightStep::Flying);
  }

  #[test]
  fn r366_a_projectile_sticks_in_the_first_block_it_meets() {
    let mut w = empty_world();
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let wall = BlockPos::new(3, 100, 0);
    w.set_block(wall, stone, SetBlockFlags::DEFAULT).expect("loaded");
    let mut body = eastward();
    let mut step = FlightStep::Flying;
    for _ in 0..10 {
      step = tick_arrow(&mut body, &w);
      if step != FlightStep::Flying {
        break;
      }
    }
    match step {
      FlightStep::Blocked(hit) => {
        assert_eq!(hit.pos, wall, "the wall it met");
        assert_eq!(hit.face, Direction::West, "entered from the -x side");
        assert_eq!(body.velocity, Vec3::ZERO, "it stops");
      }
      other => panic!("the projectile should stick, not {other:?}"),
    }
  }

  #[test]
  fn r640_the_last_step_into_a_block_keeps_where_it_began() {
    let mut w = empty_world();
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let wall = BlockPos::new(5, 100, 0);
    w.set_block(wall, stone, SetBlockFlags::DEFAULT).expect("loaded");
    // Three blocks a tick: the wall is met in the second one.
    let fast = Vec3::new(3.0, 0.0, 0.0);
    let mut body = shot(Vec3::new(0.5, 100.0, 0.5), fast);
    assert_eq!(tick_arrow(&mut body, &w), FlightStep::Flying);
    let before = body.pos;
    let step = tick_arrow(&mut body, &w);
    assert!(matches!(step, FlightStep::Blocked(_)), "{step:?}");
    assert_eq!(body.prev_pos, before);
    assert!((body.pos.x - 5.0).abs() < 1e-9, "it sticks in the face");
  }
}
