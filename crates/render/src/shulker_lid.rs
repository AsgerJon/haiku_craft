//! The lid of a shulker box (R237). The box's base is in its section mesh,
//! and its lid is drawn here apart from it, lifted straight up by how far
//! its screen has opened it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{BlockPos, Direction, Vec3};
use haiku_items::BlockEntity;

use crate::scene::Scene;
use crate::texture_id::{Front, TextureId};
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::light_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lid's height in blocks: the upper half of the cell, above the base
/// (APPROX, R237: the spec gives no shape, so the base and lid split the
/// cell evenly).
const LID_HEIGHT: f64 = 0.5;

/// How far a fully open lid rises, in blocks: half a block (APPROX, R237).
const LID_LIFT: f64 = 0.5;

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

/// Pushes the lid of the shulker box at `pos`, opened by its screen state
/// at `partial` of the way to the next tick. Does nothing where no shulker
/// box stands.
pub(crate) fn push_shulker_lid(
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
  if !matches!(kind, BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_)) {
    return;
  }
  let facing = content
    .blocks
    .value(state, PropertyKey::Facing)
    .expect("a shulker box declares its facing");
  let front = Direction::ALL[usize::from(facing)];
  // The drawn outline of a shulker box is its base, which the lid sits on.
  let info = content.blocks.info(state);
  let base = content.blocks.shape(info.outline)[0];
  let origin =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let open = match scene.block_entities.get(pos) {
    Some(BlockEntity::Chest(container)) => container.lid_at(partial),
    _ => 0.0,
  };
  let (min, max) = lid_bounds(
    origin + base.min,
    origin + base.max,
    f64::from(open) * LID_LIFT,
  );
  let block = info.block;
  let shut_front = Some(Front {
    direction: front,
    lit: false,
  });
  let tiles = FACE_ORDER.map(|face| {
    let id = TextureId::for_oriented(block, face, None, shut_front);
    id.index() as u32
  });
  let corners = box_corners(min, max);
  batch.push_box(corners, tiles, light_at(world, pos), UNTINTED);
}

/// The lid of a box whose base spans `base_min` to `base_max` in world
/// space. The lid covers the base's top and rises by `lift` blocks; the
/// result is its minimum and maximum corners.
fn lid_bounds(base_min: Vec3, base_max: Vec3, lift: f64) -> (Vec3, Vec3) {
  let bottom = base_max.y + lift;
  let min = Vec3::new(base_min.x, bottom, base_min.z);
  let max = Vec3::new(base_max.x, bottom + LID_HEIGHT, base_max.z);
  (min, max)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The base of a shulker box in its cell at the origin: the lower half.
  fn base() -> (Vec3, Vec3) {
    (Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.5, 1.0))
  }

  #[test]
  fn r237_a_shut_lid_sits_on_the_base_in_the_upper_half() {
    let (lo, hi) = base();
    let (min, max) = lid_bounds(lo, hi, 0.0);
    assert_eq!(min, Vec3::new(0.0, 0.5, 0.0));
    assert_eq!(max, Vec3::new(1.0, 1.0, 1.0), "the cell's top");
  }

  #[test]
  fn r237_an_open_lid_rises_by_half_a_block_and_keeps_its_footprint() {
    let (lo, hi) = base();
    let (min, max) = lid_bounds(lo, hi, LID_LIFT);
    assert!((min.y - 1.0).abs() < 1e-9, "{min:?}");
    assert!((max.y - 1.5).abs() < 1e-9, "{max:?}");
    assert_eq!((min.x, min.z), (lo.x, lo.z));
    assert_eq!((max.x, max.z), (hi.x, hi.z));
  }
}
