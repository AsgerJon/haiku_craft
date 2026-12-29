//! The great wings on the wall of an End ship (docs/end_ship_design.md, 7.8
//! and 13; R600).
//!
//! The owner wants a pair of wings that hangs in plain sight and out of
//! reach. The hook is a block and is meshed with its section. The wings are
//! the pair that a player wears, at full spread and three times the size,
//! and they are drawn here, apart from the mesh, as the item of a pedestal
//! is. They are no item and no entity, and they shine: no light of the store
//! dims them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, PropertyKey};
use haiku_core::{BlockPos, Direction, Vec3};
use haiku_world::World;

use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How many times larger the wings are than worn ones (APPROX, R600; the End
/// ship design, 7.8). They span some seven and a half blocks and are three
/// high, so they fill the wall over the loom between its two End Rods.
const WING_SCALE: f64 = 3.0;

/// How far the root of the wings stands out from the wall, in blocks: on the
/// peg of the mount, which reaches 6 of 16 (APPROX, R600). The wings lean
/// back by an eighth of a block over their root and touch no wall.
const ROOT_OUT: f64 = 4.0 / 16.0;

/// How far the wings reach out of the section of their hook at the most,
/// rounded up, in blocks along each axis (R600). They are drawn with that
/// section, so the view tests it with a box so much larger
/// (`TerrainGrid::add_visible`).
pub(crate) const WINGS_REACH: Vec3 = Vec3::new(4.0, 4.0, 4.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the great wings that hang from the wing mount at `pos` (R600).
/// Records nothing where no wing mount stands any more: the mesh that names
/// the place may be older than the world.
///
/// # Panics
///
/// When a wing mount has no facing, which the catalog rules out.
pub(crate) fn push_wing_mount(
  batch: &mut FlatBatch,
  models: &EntityModel,
  world: &World,
  pos: BlockPos,
) {
  let blocks = &world.content().blocks;
  let Some(state) = world.block(pos) else {
    return;
  };
  if blocks.kind_of(state) != BlockKind::WingMount {
    return;
  }
  let facing = blocks
    .value(state, PropertyKey::HorizontalFacing)
    .expect("a wing mount declares its facing");
  let room = Direction::HORIZONTAL[usize::from(facing)];
  let root = root_of(pos, room);
  models.push_wing_mount(batch, root, wall_yaw(room), WING_SCALE);
}

/// The point from which the wings of the mount at `pos` hang, whose room
/// lies toward `room`: in the middle of the cell, `ROOT_OUT` before its
/// wall.
fn root_of(pos: BlockPos, room: Direction) -> Vec3 {
  let (dx, _, dz) = room.offset();
  let from_middle = ROOT_OUT - 0.5;
  Vec3::new(
    f64::from(pos.x) + 0.5 + f64::from(dx) * from_middle,
    f64::from(pos.y) + 0.5,
    f64::from(pos.z) + 0.5 + f64::from(dz) * from_middle,
  )
}

/// The yaw, in radians, of a body that looks at the wall and has the `room`
/// at its back. A body of yaw `a` looks along (-sin `a`, cos `a`).
fn wall_yaw(room: Direction) -> f64 {
  let (dx, _, dz) = room.offset();
  f64::from(dx).atan2(f64::from(-dz))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::Content;
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, SetBlockFlags};

  use crate::skin_key::SkinKey;

  /// The cell of the mount of the tests.
  const AT: BlockPos = BlockPos::new(8, 70, 8);

  /// The wings of a mount at `AT` whose room lies toward `room`, or of an
  /// empty cell for None, in a world without any light.
  fn wings(room: Option<Direction>) -> FlatBatch {
    let c = Content::get();
    let mut world = World::new(0, Rng::new(1), c);
    world.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    if let Some(room) = room {
      let side = Direction::HORIZONTAL
        .iter()
        .position(|d| *d == room)
        .expect("a room lies to a side");
      let mount = c.blocks.with_value(
        c.blocks.default_state(BlockKind::WingMount),
        PropertyKey::HorizontalFacing,
        side as u8,
      );
      world
        .set_block(AT, mount, SetBlockFlags::RAW)
        .expect("the cell lies in the loaded chunk");
    }
    let mut batch = FlatBatch::new();
    push_wing_mount(&mut batch, &EntityModel::new(c), &world, AT);
    batch
  }

  /// The lowest and the highest value of `of` over the corners of `batch`.
  fn span(batch: &FlatBatch, of: impl Fn(Vec3) -> f64) -> (f64, f64) {
    let corners = batch.faces().iter().flat_map(|face| face.corners);
    corners.map(of).fold(
      (f64::INFINITY, f64::NEG_INFINITY),
      |(low, high), v| (low.min(v), high.max(v)),
    )
  }

  #[test]
  fn r600_the_wings_hang_before_their_wall_on_every_side() {
    for room in Direction::HORIZONTAL {
      let batch = wings(Some(room));
      let (dx, _, dz) = room.offset();
      let (dx, dz) = (f64::from(dx), f64::from(dz));
      // How far a point stands out from the wall, which is half a block
      // behind the middle of the cell.
      let out = |p: Vec3| (p.x - 8.5) * dx + (p.z - 8.5) * dz + 0.5;
      let (near, far) = span(&batch, out);
      assert!(near > 0.05, "{room:?}: {near} from the wall");
      assert!(far < 1.0, "{room:?}: {far} into the room");
      // As wide to one side as to the other, some seven blocks in all. The
      // End Rods beside them stand 5 blocks from the hook.
      let across = |p: Vec3| (p.z - 8.5) * dx - (p.x - 8.5) * dz;
      let (left, right) = span(&batch, across);
      assert!((left + right).abs() < 1e-9, "{room:?}: {left}, {right}");
      assert!((7.0..8.0).contains(&(right - left)), "{}", right - left);
      let (low, high) = span(&batch, |p| p.y - 70.5);
      assert!(low > -1.5 && low < -1.0, "{room:?}: hangs to {low}");
      assert!(high > 1.0 && high < 2.0, "{room:?}: rises to {high}");
      // The hook may lie at the edge of its section, half a block from the
      // next one.
      let out_of_section = right.max(high).max(-low) - 0.5;
      assert!(out_of_section < WINGS_REACH.x, "{out_of_section} blocks");
    }
  }

  #[test]
  fn r600_the_wings_shine_in_a_dark_store() {
    let batch = wings(Some(Direction::East));
    assert_eq!(batch.faces().len(), 12, "two boxes of six faces");
    assert!(batch.triangles().is_empty() && batch.lines().is_empty());
    for face in batch.faces() {
      assert_eq!(face.key, SkinKey::Wings);
      assert_eq!(face.light, 1.0, "full brightness, whatever the light");
      assert!(face.tint.is_none() && face.overlay.is_none());
    }
  }

  #[test]
  fn r600_a_mount_that_is_gone_shows_no_wings() {
    assert!(wings(None).faces().is_empty());
  }
}
