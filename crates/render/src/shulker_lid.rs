//! The lid of a shulker box (R237, R681). The box's base is in its section
//! mesh, and its lid is drawn here apart from it, moved by how far its
//! screen has opened it toward the way the box faces: up, down or to a side.
//!
//! The lid is a plate of half a block with a leg at each of its four
//! corners. Shut, the legs stand beside the cross of the base
//! (`block_shapes.rs`), so lid and base fill the cell together and nothing
//! of the one lies in the other.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::PropertyKey;
use haiku_core::{Aabb, BlockPos, Direction, Vec3};
use haiku_items::BlockEntity;

use crate::scene::Scene;
use crate::shulker_picture::{box_uv, part_role};
use crate::texture_id::{TextureId, ROLE_TOP};
use crate::textured_batch::TexturedBatch;
use crate::textured_items::light_at;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far a fully open lid moves, in blocks: half a block (the owner,
/// R682).
const LID_LIFT: f64 = 0.5;

/// The tint of a lid: none.
const UNTINTED: [f32; 3] = [1.0, 1.0, 1.0];

/// The boxes of the lid of a shulker box that opens upward, as corners in
/// sixteenths of the cell: the plate and the four legs (R681; read off the
/// box's sheet in the pack, as the base of `block_shapes.rs` is).
const LID: [[[f64; 3]; 2]; 5] = [
  [[0.0, 8.0, 0.0], [16.0, 16.0, 16.0]],
  [[0.0, 4.0, 0.0], [4.0, 8.0, 4.0]],
  [[12.0, 4.0, 0.0], [16.0, 8.0, 4.0]],
  [[0.0, 4.0, 12.0], [4.0, 8.0, 16.0]],
  [[12.0, 4.0, 12.0], [16.0, 8.0, 16.0]],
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
  if !content.blocks.kind_of(state).is_shulker_box() {
    return;
  }
  let facing = content
    .blocks
    .value(state, PropertyKey::Facing)
    .expect("a shulker box declares its facing");
  let facing = Direction::from_index(usize::from(facing));
  let open = match scene.block_entities.get(pos) {
    Some(BlockEntity::Chest(container)) => container.lid_at(partial),
    _ => 0.0,
  };
  let block = content.blocks.block_of(state);
  let corner =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let place = corner + lift(facing, open);
  let light = light_at(world, pos);
  for part in lid_boxes(facing) {
    for face in Direction::ALL {
      if !is_seen(&part, face, facing, open > 0.0) {
        continue;
      }
      let role = part_role(face, facing, ROLE_TOP);
      let tile = TextureId::for_part(block, role).index() as u32;
      batch.push_face(
        (part, face),
        place,
        |p| box_uv(face, facing, [p.x as f32, p.y as f32, p.z as f32]),
        tile,
        light,
        UNTINTED,
      );
    }
  }
}

/// How far the lid of a box that opens toward `facing` has moved when it is
/// `open` of the way from shut (0) to open (1).
fn lift(facing: Direction, open: f32) -> Vec3 {
  let (dx, dy, dz) = facing.offset();
  let way = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
  way * (f64::from(open) * LID_LIFT)
}

/// The boxes of the shut lid of a box that opens toward `facing`, in cell
/// units.
fn lid_boxes(facing: Direction) -> [Aabb; 5] {
  LID.map(|corners| {
    let [a, b] = corners.map(|c| tipped(c.map(|v| v / 16.0), facing));
    let low = Vec3::new(a.x.min(b.x), a.y.min(b.y), a.z.min(b.z));
    let high = Vec3::new(a.x.max(b.x), a.y.max(b.y), a.z.max(b.z));
    Aabb::new(low, high)
  })
}

/// The point `p` of a box that opens upward, in cell units, for one that
/// opens toward `facing`. The box looks the same from its four sides, so
/// only the height has to find its way.
fn tipped([x, height, z]: [f64; 3], facing: Direction) -> Vec3 {
  match facing {
    Direction::Up => Vec3::new(x, height, z),
    Direction::Down => Vec3::new(x, 1.0 - height, z),
    Direction::North => Vec3::new(x, z, 1.0 - height),
    Direction::South => Vec3::new(x, z, height),
    Direction::West => Vec3::new(1.0 - height, x, z),
    Direction::East => Vec3::new(height, x, z),
  }
}

/// Whether the face `face` of the part `part` of a lid that opens toward
/// `facing` can be seen. What lies on the edge of the cell can be. What lies
/// inside is covered by the base while the lid is shut, and the ends of the
/// legs are always covered by the plate that they hang from.
fn is_seen(
  part: &Aabb,
  face: Direction,
  facing: Direction,
  open: bool,
) -> bool {
  let (low, high) = match face {
    Direction::West | Direction::East => (part.min.x, part.max.x),
    Direction::Down | Direction::Up => (part.min.y, part.max.y),
    Direction::North | Direction::South => (part.min.z, part.max.z),
  };
  let on_edge = match face {
    Direction::Up | Direction::South | Direction::East => high == 1.0,
    Direction::Down | Direction::North | Direction::West => low == 0.0,
  };
  on_edge || (open && face != facing)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content};

  /// The room that `boxes` take.
  fn volume(boxes: &[Aabb]) -> f64 {
    let sizes = boxes.iter().map(|b| b.max - b.min);
    sizes.map(|size| size.x * size.y * size.z).sum()
  }

  #[test]
  fn r681_the_shut_lid_and_the_base_fill_the_cell_and_do_not_overlap() {
    let blocks = &Content::get().blocks;
    let state = blocks.default_state(BlockKind::ShulkerBox);
    for facing in Direction::ALL {
      let way = facing.index() as u8;
      let turned = blocks.with_value(state, PropertyKey::Facing, way);
      let mut all = blocks.shape(blocks.info(turned).drawn).to_vec();
      all.extend(lid_boxes(facing));
      assert!((volume(&all) - 1.0).abs() < 1e-9, "{facing:?}");
      for (i, a) in all.iter().enumerate() {
        let apart = all[i + 1..].iter().all(|b| !a.intersects(b));
        assert!(apart, "{facing:?}: {a:?} lies in another part");
      }
    }
  }

  #[test]
  fn r681_an_open_lid_stands_half_a_block_on_where_the_box_faces() {
    for facing in Direction::ALL {
      assert_eq!(lift(facing, 0.0), Vec3::ZERO, "shut");
      let moved = lift(facing, 1.0);
      assert_eq!(moved.length(), 0.5, "{facing:?}");
      let (dx, dy, dz) = facing.offset();
      let way = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
      assert_eq!(moved, way * 0.5, "{facing:?}");
      // The plate of the lid is the half of the cell on that side.
      let plate = lid_boxes(facing)[0];
      let middle = Vec3::new(0.5, 0.5, 0.5);
      assert_eq!(plate.center() - middle, way * 0.25, "{facing:?}");
    }
  }

  #[test]
  fn r681_a_shut_lid_draws_only_what_lies_on_the_edge_of_its_cell() {
    for facing in Direction::ALL {
      let seen = |open: bool| {
        let boxes = lid_boxes(facing);
        let faces = boxes.iter().flat_map(|part| {
          Direction::ALL.map(|face| is_seen(part, face, facing, open))
        });
        faces.filter(|seen| *seen).count()
      };
      // The end and the four sides of the plate, and two of each leg.
      assert_eq!(seen(false), 5 + 4 * 2, "{facing:?}");
      // All but the ends by which the legs hang from the plate.
      assert_eq!(seen(true), 6 * 5 - 4, "{facing:?}");
    }
  }
}
