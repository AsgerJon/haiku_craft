//! What keeps the lid of a container shut (the owner, 28 December 2026,
//! issue 6; R682).
//!
//! Two rules, and they are not one:
//!
//! - The lid of a shulker box moves into the half block that lies before it,
//!   in the direction the box faces. Any collision box in there keeps it
//!   shut: a stone, a pane of glass, a slab on the near side, a chest. A
//!   torch has none, and a slab on the far side leaves the half block free.
//! - The lid of a chest is kept shut by a solid, opaque, full block right
//!   above it and by nothing else that is a block. Of a double chest one
//!   half is enough, since the two have one lid.
//!
//! What is no block is not known here: the session asks for the boats in the
//! half block of a shulker box (`Session::hold_lid_shut`). Every other
//! container opens whatever stands round it. APPROX: the owner names the two
//! kinds only, so the Provision Chest of a stronghold, which has a chest's
//! name and no lid that turns, is one of the others.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::collision::{self, OPAQUE};
use crate::World;
use haiku_content::{BlockStateId, ChestType, PropertyKey, StateFlags};
use haiku_core::{Aabb, BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the lid of a shulker box moves, in blocks: half a block (the
/// owner, R682).
const LID_WAY: f64 = 0.5;

/// What a block above a chest must be to keep it shut: solid, and full to
/// the edges of its cell (the owner, R682). It must be opaque too.
const HEAVY: StateFlags =
  StateFlags::FULL_CUBE.union(StateFlags::REDSTONE_CONDUCTOR);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The half block that the lid of the shulker box at `pos` moves into, in
/// the direction the box faces, or `None` when no shulker box stands there.
pub(crate) fn lid_space(w: &World, pos: BlockPos) -> Option<Aabb> {
  let s = w.block(pos)?;
  if !w.kind_of(s).is_shulker_box() {
    return None;
  }
  let facing = usize::from(w.value(s, PropertyKey::Facing));
  let (dx, dy, dz) = Direction::from_index(facing).offset();
  let span = |cell: i32, step: i32| {
    let low = f64::from(cell);
    match step {
      1 => (low + 1.0, low + 1.0 + LID_WAY),
      -1 => (low - LID_WAY, low),
      _ => (low, low + 1.0),
    }
  };
  let (x, y, z) = (span(pos.x, dx), span(pos.y, dy), span(pos.z, dz));
  Some(Aabb::new(Vec3::new(x.0, y.0, z.0), Vec3::new(x.1, y.1, z.1)))
}

/// Whether a block keeps the container at `pos` shut: a shulker box by the
/// first rule of this file and a chest by the second. False for any other
/// block, and for a cell that is not loaded.
pub(crate) fn is_held_shut(w: &World, pos: BlockPos) -> bool {
  if let Some(space) = lid_space(w, pos) {
    return !collision::collisions(w, space).is_empty();
  }
  let Some(s) = w.block(pos).filter(|&s| w.kind_of(s).is_chest()) else {
    return false;
  };
  is_covered(w, pos)
    || other_half(w, s, pos).is_some_and(|half| is_covered(w, half))
}

/// Whether a solid, opaque, full block lies right on the cell `pos`.
fn is_covered(w: &World, pos: BlockPos) -> bool {
  let above = w.info_at(pos.offset(Direction::Up));
  above.is_some_and(|info| {
    info.flags.contains(HEAVY) && info.opacity >= OPAQUE
  })
}

/// The cell of the other half of the chest in state `s` at `pos`, or `None`
/// for a single chest. The partner of a left half lies clockwise of its
/// facing (Spec 4.4.12 (L1741)).
fn other_half(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> Option<BlockPos> {
  let facing = usize::from(w.value(s, PropertyKey::HorizontalFacing));
  let right = Direction::HORIZONTAL[facing].rotate_cw();
  match ChestType::from_index(w.value(s, PropertyKey::ChestType)) {
    ChestType::Single => None,
    ChestType::Left => Some(pos.offset(right)),
    ChestType::Right => Some(pos.offset(right.opposite())),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind};
  use crate::{FluidMode, SetBlockFlags};
  use haiku_content::{
    BlockKind, CopperStage, DyeColor, RockKind, SlabType,
  };

  /// The cell of the container in these tests, with free air round it.
  const AT: BlockPos = BlockPos { x: 1, y: 70, z: 1 };

  const STONE: BlockKind = BlockKind::Rock(RockKind::Stone);

  /// Sets the state `s` at `pos`.
  fn put(w: &mut World, pos: BlockPos, s: BlockStateId) {
    w.set_block(pos, s, SetBlockFlags::RAW).expect("loaded");
  }

  /// Sets a shulker box at `AT` that opens toward `way`.
  fn put_box(w: &mut World, way: Direction) {
    let s = w.state_of(BlockKind::DyedShulkerBox(DyeColor::Lime));
    let s = w.with(s, PropertyKey::Facing, way.index() as u8);
    put(w, AT, s);
  }

  /// A stone slab that lies in the `half` of its cell.
  fn slab(w: &World, half: SlabType) -> BlockStateId {
    let s = w.state_of(BlockKind::RockSlab(RockKind::Stone));
    w.with(s, PropertyKey::SlabType, half.index())
  }

  /// The rows of the owner's table: what lies above, and whether it keeps a
  /// shulker box and a chest shut.
  fn table(w: &World) -> Vec<(BlockStateId, bool, bool)> {
    let of = |kind| w.state_of(kind);
    vec![
      (BlockStateId::AIR, false, false),
      (of(STONE), true, true),
      (of(BlockKind::Glass), true, false),
      (slab(w, SlabType::Bottom), true, false),
      (slab(w, SlabType::Top), false, false),
      (of(BlockKind::Chest), true, false),
      (of(BlockKind::Torch), false, false),
    ]
  }

  #[test]
  fn r682_the_table_of_the_owner_holds_for_a_shulker_box() {
    let mut w = flat_world();
    put_box(&mut w, Direction::Up);
    for (above, shut, _) in table(&w) {
      put(&mut w, AT.offset(Direction::Up), above);
      let name = w.content().blocks.describe(above);
      assert_eq!(w.container_is_held_shut(AT), shut, "{name}");
    }
  }

  #[test]
  fn r682_the_table_of_the_owner_holds_for_every_chest() {
    let mut w = flat_world();
    let chests = [
      BlockKind::Chest,
      BlockKind::TrappedChest,
      BlockKind::CopperChest(CopperStage::Weathered),
    ];
    for kind in chests {
      let chest = w.state_of(kind);
      put(&mut w, AT, chest);
      for (above, _, shut) in table(&w) {
        put(&mut w, AT.offset(Direction::Up), above);
        let name = w.content().blocks.describe(above);
        assert_eq!(w.container_is_held_shut(AT), shut, "{kind:?}, {name}");
      }
    }
  }

  #[test]
  fn r681_a_flat_look_at_the_top_of_a_lid_meets_it() {
    let mut w = flat_world();
    // The eye of one who stands two blocks away, on the floor of the box.
    let eye = AT.center() + Vec3::new(-2.2, 1.12, 0.0);
    for (kind, top) in [
      (BlockKind::ShulkerBox, 0.5),
      (BlockKind::DyedShulkerBox(DyeColor::Red), 0.5),
      (BlockKind::Chest, 0.375),
      (BlockKind::TrappedChest, 0.375),
    ] {
      let state = w.state_of(kind);
      put(&mut w, AT, state);
      let aim = AT.center() + Vec3::new(0.0, top, 0.0);
      let to = eye + (aim - eye) * 2.0;
      let hit = w.raycast(eye, to, FluidMode::Ignore).expect("the lid");
      assert_eq!((hit.pos, hit.face), (AT, Direction::Up), "{kind:?}");
    }
  }

  #[test]
  fn r681_a_look_from_each_side_meets_that_face_of_a_box() {
    let mut w = flat_world();
    for way in Direction::ALL {
      put_box(&mut w, way);
      for face in Direction::ALL {
        let (dx, dy, dz) = face.offset();
        let out = Vec3::new(f64::from(dx), f64::from(dy), f64::from(dz));
        // A little beside the middle, on the half of the lid and on that of
        // the base.
        for aside in [-0.3, 0.3] {
          let aim = AT.center() + Vec3::new(aside, aside, aside);
          let eye = aim + out * 3.0;
          let hit = w.raycast(eye, aim, FluidMode::Ignore).expect("a box");
          assert_eq!((hit.pos, hit.face), (AT, face), "{way:?}");
        }
      }
    }
  }

  #[test]
  fn r682_a_box_looks_where_its_lid_goes_and_nowhere_else() {
    let mut w = flat_world();
    for way in Direction::ALL {
      put_box(&mut w, way);
      for side in Direction::ALL {
        put_kind(&mut w, AT.offset(side), STONE);
        assert_eq!(w.container_is_held_shut(AT), side == way, "{way:?}");
        put_kind(&mut w, AT.offset(side), BlockKind::Air);
      }
      let space = w.shulker_lid_space(AT).expect("a shulker box");
      let size = space.max - space.min;
      assert_eq!(size.x * size.y * size.z, 0.5, "half a block");
      let (dx, dy, dz) = way.offset();
      let to = |step: i32| f64::from(step) * 0.75;
      let middle = AT.center() + Vec3::new(to(dx), to(dy), to(dz));
      assert_eq!(space.center(), middle, "{way:?}");
    }
  }

  #[test]
  fn r682_a_lid_that_goes_sideways_is_stopped_by_either_slab() {
    let mut w = flat_world();
    put_box(&mut w, Direction::East);
    for half in [SlabType::Bottom, SlabType::Top] {
      let lying = slab(&w, half);
      put(&mut w, AT.offset(Direction::East), lying);
      assert!(w.container_is_held_shut(AT), "{half:?}");
    }
  }

  #[test]
  fn r682_a_stone_on_one_half_keeps_a_double_chest_shut() {
    let mut w = flat_world();
    for (n, facing) in Direction::HORIZONTAL.into_iter().enumerate() {
      let single = w.state_of(BlockKind::Chest);
      let single = w.with(single, PropertyKey::HorizontalFacing, n as u8);
      let half = |w: &World, t: ChestType| {
        w.with(single, PropertyKey::ChestType, t.index())
      };
      let right = AT.offset(facing.rotate_cw());
      let (a, b) = (half(&w, ChestType::Left), half(&w, ChestType::Right));
      put(&mut w, AT, a);
      put(&mut w, right, b);
      assert!(!w.container_is_held_shut(AT));
      for covered in [AT, right] {
        put_kind(&mut w, covered.offset(Direction::Up), STONE);
        assert!(w.container_is_held_shut(AT), "{facing:?}");
        assert!(w.container_is_held_shut(right), "{facing:?}");
        put_kind(&mut w, covered.offset(Direction::Up), BlockKind::Air);
      }
      // Beside a single chest a stone on the next cell does nothing.
      put(&mut w, right, BlockStateId::AIR);
      put(&mut w, AT, single);
      put_kind(&mut w, right.offset(Direction::Up), STONE);
      assert!(!w.container_is_held_shut(AT), "{facing:?}");
      put_kind(&mut w, right.offset(Direction::Up), BlockKind::Air);
    }
  }

  #[test]
  fn r682_every_other_container_opens_under_a_stone() {
    let mut w = flat_world();
    put_kind(&mut w, AT.offset(Direction::Up), STONE);
    for kind in [
      BlockKind::Barrel,
      BlockKind::ProvisionChest,
      BlockKind::Hopper,
      BlockKind::Dispenser,
      BlockKind::Furnace,
    ] {
      let state = w.state_of(kind);
      put(&mut w, AT, state);
      assert!(!w.container_is_held_shut(AT), "{kind:?}");
      assert_eq!(w.shulker_lid_space(AT), None, "{kind:?}");
    }
    let far = BlockPos::new(4_000, 70, 0);
    assert!(!w.container_is_held_shut(far), "a cell that is not loaded");
  }
}
