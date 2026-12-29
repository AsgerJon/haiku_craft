//! Entity culling: the entities of a frame that may be drawn.
//!
//! An entity is drawn only when its box reaches the chunk square that
//! the terrain is drawn in, and when its box, grown by the reach of a
//! model, has some part in front of the eye and is not wholly past one
//! side of the view (lag stage 16b, R564). The tests are conservative:
//! an entity inside the render distance whose model can reach the screen
//! is never left out.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, BlockPos, ChunkPos, EntityId, Vec3};
use haiku_mobs::EntityStore;

use crate::camera::Camera;
use crate::renderer::{view_basis, Axes};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a model may reach past the body box of its entity, in blocks
/// (own tunable, lag stage 16b). The box is grown by this much before it
/// is tested against the eye plane and the sides of the view, so that a
/// head ahead of the box, a dying mob lying on its side, and the hearts
/// over an animal are not cut off at the edge of the screen.
///
/// APPROX: the largest reach today is 2.46 blocks, the head of a dying
/// camel, which lies 3.31 blocks from its feet against a half width of
/// 0.85. A standing camel reaches 1.31, a dying wither skeleton 2.09 and
/// a dying llama 1.98 (R564; the value was 1 until then, less than any of
/// these). The test `r564_no_mob_leaves_its_box_by_more_than_the_reach`
/// of `entity_model.rs` holds every model to it.
pub(crate) const MODEL_REACH: f64 = 2.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether the box `aabb` reaches the chunk square of `radius` chunks
/// around the chunk `eye`, the square that `TerrainGrid` draws.
///
/// APPROX: the box is tested by its chunk range rather than by its feet,
/// so an entity that straddles the edge of the square is kept.
pub(crate) fn in_render_range(
  aabb: &Aabb,
  eye: ChunkPos,
  radius: u32,
) -> bool {
  let low = BlockPos::containing(aabb.min).chunk();
  let high = BlockPos::containing(aabb.max).chunk();
  let reach = i64::from(radius);
  let across = |lo: i32, hi: i32, centre: i32| {
    let c = i64::from(centre);
    i64::from(hi) >= c - reach && i64::from(lo) <= c + reach
  };
  across(low.x, high.x, eye.x) && across(low.z, high.z, eye.z)
}

/// Whether the whole box `aabb` lies behind the eye plane at `eye`.
///
/// The plane runs through the eye at right angles to `forward`. A box
/// with no part in front of that plane cannot reach the screen.
///
/// Only the eye plane is tested here. `outside_view` tests the sides.
/// `draw_list` passes the box grown by `MODEL_REACH`, as a model may
/// reach ahead of its box (R564).
pub(crate) fn behind_eye(aabb: &Aabb, eye: Vec3, forward: Vec3) -> bool {
  // The corner of the box that lies farthest along the view.
  let ahead = Vec3::new(
    far_coord(forward.x, aabb.min.x, aabb.max.x),
    far_coord(forward.y, aabb.min.y, aabb.max.y),
    far_coord(forward.z, aabb.min.z, aabb.max.z),
  );
  (ahead - eye).dot(forward) < 0.0
}

/// The end of a box along one axis that lies farther along `dir`.
pub(crate) fn far_coord(dir: f64, low: f64, high: f64) -> f64 {
  if dir >= 0.0 { high } else { low }
}

/// Whether the box `aabb`, grown by `MODEL_REACH` on every side, lies
/// wholly past one side of the view from `eye` (lag stage 16b).
///
/// `axes` are the forward, right, and up axes of the camera, and
/// `tangents` the tangents of half its horizontal and vertical field.
/// The four sides of the view are planes through the eye. A box whose
/// eight corners all lie beyond the same plane cannot reach the screen.
/// The planes are linear, so the test is exact for the grown box and
/// never leaves out a box that reaches the view.
pub(crate) fn outside_view(
  aabb: &Aabb,
  eye: Vec3,
  axes: Axes,
  tangents: (f64, f64),
) -> bool {
  let (forward, right, up) = axes;
  let (tx, ty) = tangents;
  let reach = Vec3::new(MODEL_REACH, MODEL_REACH, MODEL_REACH);
  let (low, high) = (aabb.min - reach, aabb.max + reach);
  // Whether every corner so far lies past the left, right, lower, and
  // upper side.
  let mut past = [true; 4];
  for corner in 0..8 {
    let pick = |bit: usize, lo: f64, hi: f64| {
      if corner & bit == 0 { lo } else { hi }
    };
    let point = Vec3::new(
      pick(1, low.x, high.x),
      pick(2, low.y, high.y),
      pick(4, low.z, high.z),
    );
    let d = point - eye;
    let (x, y, z) = (d.dot(right), d.dot(up), d.dot(forward));
    past[0] &= x < -z * tx;
    past[1] &= x > z * tx;
    past[2] &= y < -z * ty;
    past[3] &= y > z * ty;
  }
  past.iter().any(|&side| side)
}

/// The ids of the entities of `entities` that may be drawn from `cam`
/// with the render distance `radius`, in ascending id order.
///
/// `tangents` are the tangents of half the horizontal and vertical field
/// of the frame (`half_tangents`). An entity is left out when its box
/// lies outside the render distance or, grown by the reach of a model,
/// wholly behind the eye or wholly past one side of the view (R564: the
/// eye plane was tested with the bare box, which cut off the head of an
/// animal that stood just behind it). The list is a subsequence of the
/// ids that `EntityStore::ids` gives, so no entity is added or reordered.
pub(crate) fn draw_list(
  entities: &EntityStore,
  cam: &Camera,
  radius: u32,
  tangents: (f64, f64),
) -> Vec<EntityId> {
  let eye = BlockPos::containing(cam.eye).chunk();
  let axes = view_basis(cam);
  let (forward, _, _) = axes;
  let mut out = Vec::new();
  for id in entities.ids() {
    let Some(entity) = entities.get(id) else {
      continue;
    };
    let aabb = entity.body.aabb();
    if !in_render_range(&aabb, eye, radius) {
      continue;
    }
    let grown = aabb.inflate(MODEL_REACH, MODEL_REACH, MODEL_REACH);
    if behind_eye(&grown, cam.eye, forward) {
      continue;
    }
    if outside_view(&aabb, cam.eye, axes, tangents) {
      continue;
    }
    out.push(id);
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Instant;

  use haiku_content::Content;

  use super::*;

  /// The render distance of the tests, in chunks.
  const RADIUS: u32 = 12;

  /// The half tangents of a 70 degree view, 16 wide by 9 high.
  const TANGENTS: (f64, f64) = (1.2448, 0.7002);

  /// A camera at height 64 at the origin, facing +Z at yaw 0.
  fn camera(yaw: f32) -> Camera {
    Camera {
      eye: Vec3::new(0.0, 64.0, 0.0),
      yaw,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 256.0,
    }
  }

  #[test]
  fn render_cull_far_entity_is_not_in_the_draw_list() {
    let mut store = EntityStore::new(Content::get());
    let near = store.shoot_pearl(Vec3::new(0.0, 64.0, 5.0), Vec3::ZERO);
    let far = store.shoot_pearl(Vec3::new(0.0, 64.0, 5000.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&near), "{ids:?}");
    assert!(!ids.contains(&far), "{ids:?}");
  }

  #[test]
  fn render_cull_follows_the_chunk_edge_of_the_render_distance() {
    let mut store = EntityStore::new(Content::get());
    // Chunk 12 is the last column inside a render distance of 12.
    // Both lie straight ahead, so only the distance tells them apart.
    let inside = store.shoot_pearl(Vec3::new(0.5, 64.0, 200.5), Vec3::ZERO);
    let outside = store.shoot_pearl(Vec3::new(0.5, 64.0, 216.5), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&inside), "{ids:?}");
    assert!(!ids.contains(&outside), "{ids:?}");
  }

  #[test]
  fn render_cull_entity_behind_the_eye_is_not_in_the_draw_list() {
    let mut store = EntityStore::new(Content::get());
    let front = store.shoot_pearl(Vec3::new(0.0, 64.0, 5.0), Vec3::ZERO);
    let behind = store.shoot_pearl(Vec3::new(0.0, 64.0, -5.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&front), "{ids:?}");
    assert!(!ids.contains(&behind), "{ids:?}");
  }

  #[test]
  fn lag16b_an_entity_far_beside_the_view_is_not_in_the_draw_list() {
    // The camera looks along +z. At 10 blocks ahead the view is about
    // 12.4 blocks wide to each side, so 40 blocks to the side is out.
    let mut store = EntityStore::new(Content::get());
    let ahead = store.shoot_pearl(Vec3::new(0.0, 64.0, 10.0), Vec3::ZERO);
    let left = store.shoot_pearl(Vec3::new(40.0, 64.0, 10.0), Vec3::ZERO);
    let right = store.shoot_pearl(Vec3::new(-40.0, 64.0, 10.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&ahead), "{ids:?}");
    assert!(!ids.contains(&left), "{ids:?}");
    assert!(!ids.contains(&right), "{ids:?}");
  }

  #[test]
  fn lag16b_an_entity_far_under_or_over_the_view_is_left_out() {
    // At 10 blocks ahead the view is about 7 blocks high to each side.
    let mut store = EntityStore::new(Content::get());
    let under = store.shoot_pearl(Vec3::new(0.0, 34.0, 10.0), Vec3::ZERO);
    let over = store.shoot_pearl(Vec3::new(0.0, 94.0, 10.0), Vec3::ZERO);
    let level = store.shoot_pearl(Vec3::new(0.0, 66.0, 10.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(!ids.contains(&under), "{ids:?}");
    assert!(!ids.contains(&over), "{ids:?}");
    assert!(ids.contains(&level), "{ids:?}");
  }

  #[test]
  fn lag16b_an_entity_just_past_the_edge_is_kept_for_its_model() {
    // At 10 blocks ahead the edge of the view is 12.448 blocks to the
    // side. A box just past it is within the reach of a model, so it is
    // kept. A box more than the reach past the edge is left out. The far
    // box stood at x 16 while the reach was 1 block; with 2.5 blocks the
    // box grown toward the eye ends at z 12.625, where the edge is at
    // x 15.72, so the far box must start beyond x 18.22 (R564).
    let mut store = EntityStore::new(Content::get());
    let near = store.shoot_pearl(Vec3::new(13.2, 64.0, 10.0), Vec3::ZERO);
    let far = store.shoot_pearl(Vec3::new(20.0, 64.0, 10.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&near), "{ids:?}");
    assert!(!ids.contains(&far), "{ids:?}");
  }

  #[test]
  fn r564_an_entity_just_behind_the_eye_is_kept_for_its_model() {
    // The head of a camel ends 1.3 blocks ahead of its box, so a box that
    // ends less than the reach behind the eye plane is kept, and one that
    // ends farther behind it is left out.
    let mut store = EntityStore::new(Content::get());
    let near = store.shoot_pearl(Vec3::new(1.0, 64.0, -1.0), Vec3::ZERO);
    let far = store.shoot_pearl(Vec3::new(1.0, 64.0, -4.0), Vec3::ZERO);
    let ids = draw_list(&store, &camera(0.0), RADIUS, TANGENTS);
    assert!(ids.contains(&near), "{ids:?}");
    assert!(!ids.contains(&far), "{ids:?}");
  }

  #[test]
  fn lag16b_a_box_around_the_eye_is_inside_the_view() {
    let cam = camera(0.0);
    let axes = view_basis(&cam);
    let around = Aabb::new(
      cam.eye - Vec3::new(0.3, 1.6, 0.3),
      cam.eye + Vec3::new(0.3, 0.2, 0.3),
    );
    assert!(!outside_view(&around, cam.eye, axes, TANGENTS));
  }

  #[test]
  fn lag16b_the_view_test_turns_with_the_camera() {
    // The same box is ahead of a camera that faces it and beside one
    // that looks a quarter turn away.
    let facing = camera(0.0);
    let turned = camera(90.0);
    let ahead = Aabb::new(
      Vec3::new(-0.3, 63.0, 29.7),
      Vec3::new(0.3, 65.0, 30.3),
    );
    let outside = |cam: &Camera| {
      outside_view(&ahead, cam.eye, view_basis(cam), TANGENTS)
    };
    assert!(!outside(&facing), "the box ahead is outside the view");
    assert!(outside(&turned), "the box beside the view is inside it");
  }

  #[test]
  fn render_cull_draw_list_time_for_2000_entities() {
    let mut store = EntityStore::new(Content::get());
    // One entity in ten is near, the rest lie far beyond the distance.
    for i in 0..2000_u32 {
      let z = if i.is_multiple_of(10) { 5.0 } else { 5000.0 + f64::from(i) };
      store.shoot_pearl(Vec3::new(0.0, 64.0, z), Vec3::ZERO);
    }
    let cam = camera(0.0);
    let started = Instant::now();
    let ids = draw_list(&store, &cam, RADIUS, TANGENTS);
    let elapsed = started.elapsed();
    println!(
      "draw list of 2000 entities, {} kept, built in {:?}",
      ids.len(),
      elapsed
    );
  }
}
