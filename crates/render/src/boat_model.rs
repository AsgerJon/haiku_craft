//! BoatModel: how a boat or raft is drawn (R554).
//!
//! A boat is a floor, two sides, a bow and a stern, and two paddles that
//! swing while they row. A raft is a flat deck with the same paddles. The
//! boxes take the planks of the boat's wood. APPROX: the spec gives the
//! size and the paddles' swing, and no model, so the shape is our own.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, WoodType};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_mobs::{Boat, Entity, PADDLE_STEP};
use haiku_world::World;

use crate::camera::lerp_angle;
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::{block_face_tiles, light_at};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A box as its low and its high corner, in blocks from the middle of the
/// boat's bottom, with +z toward the bow and +x to the left.
type Corners = [[f64; 3]; 2];

/// The boxes of a boat's hull. The long ones are cut in two, so that no
/// face is longer than the planks picture it shows.
const HULL: [Corners; 8] = [
  [[-0.5, 0.0, -0.8], [0.5, 0.19, 0.0]],
  [[-0.5, 0.0, 0.0], [0.5, 0.19, 0.8]],
  [[0.5, 0.0, -0.8], [0.62, 0.56, 0.0]],
  [[0.5, 0.0, 0.0], [0.62, 0.56, 0.8]],
  [[-0.62, 0.0, -0.8], [-0.5, 0.56, 0.0]],
  [[-0.62, 0.0, 0.0], [-0.5, 0.56, 0.8]],
  [[-0.5, 0.0, 0.8], [0.5, 0.56, 0.92]],
  [[-0.5, 0.0, -0.92], [0.5, 0.56, -0.8]],
];

/// The boxes of a raft's deck.
const DECK: [Corners; 4] = [
  [[-0.62, 0.06, -0.9], [0.0, 0.3, 0.0]],
  [[-0.62, 0.06, 0.0], [0.0, 0.3, 0.9]],
  [[0.0, 0.06, -0.9], [0.62, 0.3, 0.0]],
  [[0.0, 0.06, 0.0], [0.62, 0.3, 0.9]],
];

/// The shaft and the blade of a paddle, from its pin outward along +x.
const PADDLE: [Corners; 2] = [
  [[-0.3, -0.035, -0.035], [0.65, 0.035, 0.035]],
  [[0.65, -0.12, -0.03], [1.0, 0.12, 0.03]],
];

/// Where the left paddle is pinned; the right one is across from it.
const PIN: Vec3 = Vec3::new(0.56, 0.6, 0.0);

/// How far lower the paddles of a raft are pinned, on its flat deck.
const RAFT_PIN_DROP: f64 = 0.24;

/// How far a paddle dips at the middle of its swing, in radians.
const DIP: f64 = 0.5;

/// How far the dip changes over a stroke, in radians.
const DIP_SWING: f64 = 0.2;

/// How far a paddle sweeps ahead and back, in radians.
const SWEEP: f64 = 0.5;

/// No tint.
const PLAIN: [f32; 3] = [1.0; 3];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds the boat `boat` of `entity` to `batch`, at `partial` of the way to
/// the next tick.
pub(crate) fn push_boat(
  batch: &mut TexturedBatch,
  entity: &Entity,
  boat: &Boat,
  partial: f32,
  world: &World,
) {
  let body = &entity.body;
  let feet = body.lerp_pos(partial);
  let yaw = f64::from(lerp_angle(body.prev_yaw, body.yaw, partial));
  let planks = world.content().blocks.id(BlockKind::Planks(boat.wood));
  let tiles = block_face_tiles(planks);
  let cell = BlockPos::containing(feet + Vec3::new(0.0, 0.5, 0.0));
  let light = light_at(world, cell);
  let turn = yaw.to_radians().sin_cos();
  let mut push = |shape: &Corners, pose: &dyn Fn(Vec3) -> Vec3| {
    let [low, high] = shape.map(|[x, y, z]| Vec3::new(x, y, z));
    let corners =
      box_corners(low, high).map(|p| feet + about_y(pose(p), turn));
    // The planks picture is laid from one corner of each box.
    let size = Aabb::new(Vec3::ZERO, high - low);
    batch.push_cell_box(corners, size, tiles, light, PLAIN);
  };
  let raft = boat.wood == WoodType::Bamboo;
  if raft {
    DECK.iter().for_each(|shape| push(shape, &|p| p));
  } else {
    HULL.iter().for_each(|shape| push(shape, &|p| p));
  }
  let drop = if raft { RAFT_PIN_DROP } else { 0.0 };
  for (side, rows) in boat.rowing.into_iter().enumerate() {
    // The stored swing is that of the tick just done.
    let ahead = if rows { partial - 1.0 } else { 0.0 };
    let swing = f64::from(boat.paddles[side] + ahead * PADDLE_STEP);
    let pose = |p: Vec3| {
      paddle_point(p, side == 1, swing) - Vec3::new(0.0, drop, 0.0)
    };
    PADDLE.iter().for_each(|shape| push(shape, &pose));
  }
}

/// `p` turned about the vertical axis by the yaw of sine `s` and cosine
/// `c`: +z goes to the way that yaw looks.
fn about_y(p: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
}

/// The point `p` of a paddle, in the boat's frame, at the swing `swing`.
/// The right paddle is the left one turned half about the boat's middle,
/// with its sweep the other way, so that both go ahead together.
fn paddle_point(p: Vec3, right: bool, swing: f64) -> Vec3 {
  let (ds, dc) = (DIP + DIP_SWING * swing.sin()).sin_cos();
  let dipped = Vec3::new(p.x * dc + p.y * ds, p.y * dc - p.x * ds, p.z);
  let sweep = SWEEP * swing.cos();
  if right {
    let at = PIN + about_y(dipped, (-sweep).sin_cos());
    Vec3::new(-at.x, at.y, -at.z)
  } else {
    PIN + about_y(dipped, sweep.sin_cos())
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
  use haiku_mobs::{EntityKind, EntityStore};

  /// The triangles of a boat of `wood` at (4, 70, 4) with the bow at
  /// `yaw`, as its corners.
  fn drawn(wood: WoodType, yaw: f32) -> Vec<Vec3> {
    let c = Content::get();
    let world = World::new(1, Rng::new(1), c);
    let mut store = EntityStore::new(c);
    let id = store.set_boat(wood, Vec3::new(4.0, 70.0, 4.0), yaw);
    let entity = store.get(id).expect("the boat");
    let EntityKind::Boat(boat) = &entity.kind else {
      panic!("no boat");
    };
    let mut batch = TexturedBatch::new();
    push_boat(&mut batch, entity, boat, 0.5, &world);
    let corners = batch.triangles().iter().flat_map(|t| t.corners);
    corners.map(|p| p - Vec3::new(4.0, 70.0, 4.0)).collect()
  }

  /// The largest and the smallest of `pick` over `points`.
  fn span(points: &[Vec3], pick: fn(&Vec3) -> f64) -> (f64, f64) {
    points.iter().map(pick).fold((f64::MAX, f64::MIN), |(lo, hi), v| {
      (lo.min(v), hi.max(v))
    })
  }

  #[test]
  fn r554_a_boat_has_its_hull_and_two_paddles() {
    let boat = drawn(WoodType::Oak, 0.0);
    // Eight boxes of hull and two of each paddle, 12 triangles a box.
    assert_eq!(boat.len(), (8 + 4) * 12 * 3);
    let raft = drawn(WoodType::Bamboo, 0.0);
    assert_eq!(raft.len(), (4 + 4) * 12 * 3);
    let (left, right) = (span(&boat, |p| p.x).1, span(&boat, |p| p.x).0);
    assert!(left > 1.2 && (left + right).abs() < 1e-9, "{left} {right}");
    let (back, bow) = span(&boat, |p| p.z);
    assert!((bow - 0.92).abs() < 1e-9 && (back + 0.92).abs() < 1e-9);
  }

  #[test]
  fn r554_the_bow_points_along_the_yaw() {
    // At yaw 90 the player looks along -x, so the length lies along x.
    let boat = drawn(WoodType::Oak, 90.0);
    let hull: Vec<Vec3> = boat[..8 * 36].to_vec();
    let (low, high) = span(&hull, |p| p.x);
    assert!((high - low - 1.84).abs() < 1e-9);
    let (low, high) = span(&hull, |p| p.z);
    assert!((high - low - 1.24).abs() < 1e-9);
    let turn = 90_f64.to_radians().sin_cos();
    let bow = about_y(Vec3::new(0.0, 0.0, 1.0), turn);
    assert!((bow - Vec3::from_angles(90.0, 0.0)).length() < 1e-9);
  }

  #[test]
  fn r554_both_paddles_sweep_ahead_together() {
    let tip = Vec3::new(1.0, 0.0, 0.0);
    for swing in [0.0, 1.0, 2.0, 3.0] {
      let left = paddle_point(tip, false, swing);
      let right = paddle_point(tip, true, swing);
      assert!((left.x + right.x).abs() < 1e-9, "across from each other");
      assert!((left.z - right.z).abs() < 1e-9, "as far ahead");
      assert!((left.y - right.y).abs() < 1e-9 && left.y < 0.4, "dipped");
    }
  }
}
