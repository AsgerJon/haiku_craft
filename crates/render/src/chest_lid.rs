//! The lid of a chest (R223). The chest's body is in its section mesh, and
//! its lid is drawn here apart from it, turning about the hinge on its back
//! edge by how far its screen has opened it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::FRAC_PI_2;

use haiku_content::PropertyKey;
use haiku_core::{BlockPos, Direction, Vec3};
use haiku_items::BlockEntity;

use crate::scene::Scene;
use crate::texture_id::TextureId;
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::light_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lid's thickness in blocks. A shut chest is 14 sixteenths high and
/// its body is 10 (L1563, R223), so the lid spans 4 sixteenths.
const LID_THICKNESS: f64 = 4.0 / 16.0;

/// How far a fully open lid turns, in radians: a quarter turn (APPROX,
/// R223).
const LID_TURN: f64 = FRAC_PI_2;

/// The tint of a lid: none.
const UNTINTED: [f32; 3] = [1.0, 1.0, 1.0];

/// The faces of a box in the order `push_box` takes their tiles (R156).
const FACE_ORDER: [Direction; 6] = [
  Direction::Up,
  Direction::Down,
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Pushes the lid of the chest at `pos`, opened by its screen state at
/// `partial` of the way to the next tick. Does nothing where no chest
/// stands.
pub(crate) fn push_chest_lid(
  batch: &mut TexturedBatch,
  scene: &Scene<'_>,
  pos: BlockPos,
  partial: f32,
) {
  let world = scene.world;
  let content = world.content();
  let Some(state) = world.block(pos) else {
    return;
  };
  let kind = content.blocks.kind_of(state);
  if !kind.is_chest() {
    return;
  }
  let facing = content
    .blocks
    .value(state, PropertyKey::HorizontalFacing)
    .expect("a chest declares its facing");
  let front = Direction::HORIZONTAL[usize::from(facing)];
  // The drawn outline of a chest is its body, which the lid sits on.
  let outline = content.blocks.info(state).outline;
  let body = content.blocks.shape(outline)[0];
  let base = Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let min = base + body.min;
  let lid_min = Vec3::new(min.x, base.y + body.max.y, min.z);
  let lid_max = Vec3::new(
    base.x + body.max.x,
    base.y + body.max.y + LID_THICKNESS,
    base.z + body.max.z,
  );
  let open = match scene.block_entities.get(pos) {
    Some(BlockEntity::Chest(container)) => container.lid_at(partial),
    _ => 0.0,
  };
  let angle = f64::from(open) * LID_TURN;
  let corners = lid_corners(lid_min, lid_max, front, angle);
  let block = content.blocks.id(kind);
  let tiles = FACE_ORDER
    .map(|face| TextureId::for_chest_lid(block, face, front).index() as u32);
  batch.push_box(corners, tiles, light_at(world, pos), UNTINTED);
}

/// The corners of the lid box `min`..`max` turned `angle` radians about its
/// hinge, which runs along the back edge (opposite `front`) at the lid's
/// bottom. A turn lifts the front edge, so an open lid stands behind the
/// chest. The corners are in the order `box_corners` gives.
fn lid_corners(
  min: Vec3,
  max: Vec3,
  front: Direction,
  angle: f64,
) -> [Vec3; 8] {
  let (dx, _, dz) = front.offset();
  let (dx, dz) = (f64::from(dx), f64::from(dz));
  let back_x = if dx > 0.0 { min.x } else { max.x };
  let back_z = if dz > 0.0 { min.z } else { max.z };
  let (sin, cos) = angle.sin_cos();
  box_corners(min, max).map(|c| {
    let (rx, rz) = (c.x - back_x, c.z - back_z);
    // Distance towards the front, and the part across it.
    let along = rx * dx + rz * dz;
    let across_x = rx - along * dx;
    let across_z = rz - along * dz;
    let height = c.y - min.y;
    let along_turned = along * cos - height * sin;
    let height_turned = along * sin + height * cos;
    Vec3::new(
      back_x + across_x + along_turned * dx,
      min.y + height_turned,
      back_z + across_z + along_turned * dz,
    )
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The lid of a chest facing south, on a body 10 sixteenths high.
  fn lid() -> (Vec3, Vec3) {
    let min = Vec3::new(1.0 / 16.0, 10.0 / 16.0, 1.0 / 16.0);
    let max = Vec3::new(15.0 / 16.0, 14.0 / 16.0, 15.0 / 16.0);
    (min, max)
  }

  #[test]
  fn r223_a_shut_lid_keeps_its_box() {
    let (min, max) = lid();
    let shut = lid_corners(min, max, Direction::South, 0.0);
    assert_eq!(shut, box_corners(min, max));
  }

  #[test]
  fn r223_an_open_lid_rises_at_its_front_edge() {
    // The lid turns about the back edge (z = 1/16 for a south front), so
    // its front bottom edge lifts to the lid's span above the hinge.
    let (min, max) = lid();
    let open = lid_corners(min, max, Direction::South, LID_TURN);
    let front_bottom = open[4];
    let span = 14.0 / 16.0;
    let rise = (front_bottom.y - (min.y + span)).abs();
    assert!(rise < 1e-9, "{front_bottom:?}");
    assert!((front_bottom.z - min.z).abs() < 1e-9, "{front_bottom:?}");
  }

  #[test]
  fn r223_an_open_lid_stands_behind_the_back_edge() {
    // The back top edge swings to the hinge height, a lid's thickness
    // behind the hinge.
    let (min, max) = lid();
    let open = lid_corners(min, max, Direction::South, LID_TURN);
    let back_top = open[2];
    assert!((back_top.y - min.y).abs() < 1e-9, "{back_top:?}");
    assert!((back_top.z - (min.z - LID_THICKNESS)).abs() < 1e-9);
  }

  #[test]
  fn r223_the_facing_decides_the_hinge() {
    // A lid facing west hinges on its east edge, so its front lifts there.
    let (min, max) = lid();
    let open = lid_corners(min, max, Direction::West, LID_TURN);
    // Corner 0 is low on every axis, so it is the west (front) bottom edge.
    let front_bottom = open[0];
    let span = 14.0 / 16.0;
    let rise = (front_bottom.y - (min.y + span)).abs();
    assert!(rise < 1e-9, "{front_bottom:?}");
    assert!((front_bottom.x - max.x).abs() < 1e-9, "{front_bottom:?}");
  }
}
