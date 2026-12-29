//! Fence gates (Spec 4.4.5 (L1659), 4.3 (L1555), 5.7.2 (L2162); R625): a
//! gate is one cell. A use toggles a gate of every wood (L1767), a wind
//! burst does the same (L2085, L2162), and a power edge opens or shuts it.
//!
//! - Side: the leaves of an open gate stand on the side to which it faces
//!   (`block_shapes.rs`). A gate that opens turns away from whoever opens
//!   it, along the axis it has. APPROX: the documents name no side.
//! - Power: a gate opens at a rising signal and shuts at a falling one, as
//!   the trapdoor does (`trapdoor.rs`, L2162). `Powered` keeps the input
//!   seen at the last settle, so a held signal changes nothing more, and a
//!   use may still toggle a powered gate. APPROX: the documents give no
//!   rule for a held signal and a use.
//! - Wall: `InWall` lowers the gate beside a wall (L1659). It follows the
//!   walls at its two ends, whether the gate is open or shut.
//!
//! Every movement goes through `swing`, and nothing else does. A state that
//! is only written, such as `Powered` or `InWall`, is no movement.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::redstone;
use crate::World;
use haiku_content::{BlockKind, BlockModel, BlockStateId, PropertyKey};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Moves the gate at `pos` into the state `next`, whose `Open` value is not
/// the one it had (R625). Every opening and shutting of a gate goes through
/// here, once each, and is told with `World::part_moved` (R612).
fn swing(w: &mut World, pos: BlockPos, next: BlockStateId) {
  let open = w.value(next, PropertyKey::Open) == 1;
  w.part_moved(pos.center(), next, open);
  w.put(pos, next);
}

/// The facing value with which the leaves of the gate at `pos` in state `s`
/// swing away from `from` (R625): the one it has, or the opposite one when
/// `from` lies on the side to which it faces. APPROX: who stands in line
/// with the shut leaves does not turn it.
fn facing_away(w: &World, pos: BlockPos, s: BlockStateId, from: Vec3) -> u8 {
  let facing = w.value(s, PropertyKey::HorizontalFacing);
  let (dx, _, dz) = Direction::HORIZONTAL[usize::from(facing)].offset();
  let apart = from - pos.center();
  let ahead = apart.x * f64::from(dx) + apart.z * f64::from(dz);
  if ahead > 0.0 {
    (facing + 2) % 4
  } else {
    facing
  }
}

/// Takes a use or a wind burst on the gate at `pos` (L1659, L1767, L2085;
/// R625). A shut gate opens with its leaves away from `from`, which is where
/// the user stands or the middle of the burst, and an open gate shuts. Its
/// powered state is kept. Returns `false` when `pos` holds no gate.
pub(crate) fn use_at(w: &mut World, pos: BlockPos, from: Vec3) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  if !matches!(w.kind_of(s), BlockKind::FenceGate(_)) {
    return false;
  }
  let next = if w.value(s, PropertyKey::Open) == 1 {
    w.with(s, PropertyKey::Open, 0)
  } else {
    let facing = facing_away(w, pos, s, from);
    let turned = w.with(s, PropertyKey::HorizontalFacing, facing);
    w.with(turned, PropertyKey::Open, 1)
  };
  swing(w, pos, next);
  true
}

/// Settles the gate at `pos` in state `s` after a neighbour change (L2162;
/// R625). A rising signal opens it toward its facing, and a falling one
/// shuts it. A held signal changes nothing. A gate that a hand has already
/// brought to where the signal wants it only keeps the new input.
pub(crate) fn power_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = u8::from(redstone::power_at(w, pos) > 0);
  if powered == w.value(s, PropertyKey::Powered) {
    return;
  }
  let next = w.with(s, PropertyKey::Powered, powered);
  if powered == w.value(s, PropertyKey::Open) {
    w.put(pos, next);
  } else {
    let next = w.with(next, PropertyKey::Open, powered);
    swing(w, pos, next);
  }
}

/// The state `s` of the gate at `pos` with its `InWall` value set (L1659;
/// R625): 1 when a wall stands at either of its two ends, where a wall joins
/// it. APPROX: a wall before or behind the gate does not lower it.
pub(crate) fn shape(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> BlockStateId {
  let facing = w.value(s, PropertyKey::HorizontalFacing);
  let end = Direction::HORIZONTAL[usize::from(facing)].rotate_cw();
  let low =
    is_wall(w, pos.offset(end)) || is_wall(w, pos.offset(end.opposite()));
  w.with(s, PropertyKey::InWall, u8::from(low))
}

/// Whether `pos` holds a wall of any stone (L1600; R625).
fn is_wall(w: &World, pos: BlockPos) -> bool {
  let blocks = &w.content().blocks;
  let model = |s: BlockStateId| blocks.def(blocks.block_of(s)).model;
  w.block(pos).is_some_and(|s| model(s) == BlockModel::Wall)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::switch;
  use crate::world::tests::{flat_world, moved, put_kind};
  use crate::{FluidMode, PlaceContext, SetBlockFlags};
  use haiku_content::{MineralKind, RockKind, WoodType};
  use haiku_core::Aabb;

  /// The cell of the gate of a test.
  const GATE: BlockPos = BlockPos::new(1, 64, 0);

  /// The cell of the lever of a test, west of the gate.
  const LEVER: BlockPos = BlockPos::new(0, 64, 0);

  /// The wall of a test.
  const WALL: BlockKind = BlockKind::RockWall(RockKind::Cobblestone);

  /// Sets an oak gate that faces `facing` at `GATE`.
  fn put_gate(w: &mut World, facing: u8) {
    let s = w.state_of(BlockKind::FenceGate(WoodType::Oak));
    let s = w.with(s, PropertyKey::HorizontalFacing, facing);
    w.set_block(GATE, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// The value of `key` of the gate at `GATE`.
  fn value(w: &World, key: PropertyKey) -> u8 {
    let s = w.block(GATE).expect("loaded");
    w.value(s, key)
  }

  /// The point `far` blocks from the middle of the gate, on the side to
  /// which `facing` points.
  fn before(facing: u8, far: f64) -> Vec3 {
    let (dx, _, dz) = Direction::HORIZONTAL[usize::from(facing)].offset();
    let step = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
    GATE.center() + step * far
  }

  #[test]
  fn r625_a_use_opens_and_shuts_a_gate_of_every_wood() {
    let mut w = flat_world();
    let from = before(2, 2.0);
    for wood in WoodType::ALL {
      let kind = BlockKind::FenceGate(wood);
      put_kind(&mut w, GATE, kind);
      assert_eq!(value(&w, PropertyKey::Open), 0, "{wood:?}: shut at first");
      assert!(w.use_fence_gate(GATE, from), "{wood:?} takes the use");
      assert_eq!(value(&w, PropertyKey::Open), 1, "{wood:?}: open");
      assert!(w.use_fence_gate(GATE, from), "{wood:?} takes another");
      assert_eq!(value(&w, PropertyKey::Open), 0, "{wood:?}: shut again");
      assert_eq!(w.kind_at(GATE), Some(kind));
    }
    let fence = BlockKind::Fence(WoodType::Oak);
    put_kind(&mut w, GATE, fence);
    assert!(!w.use_fence_gate(GATE, from), "a fence takes no use");
    let far = BlockPos::new(900, 64, 0);
    assert!(!w.use_fence_gate(far, from), "nor does an unloaded cell");
  }

  #[test]
  fn r625_the_leaves_swing_away_from_who_opens_the_gate() {
    let mut w = flat_world();
    for facing in 0..4 {
      let round = (facing + 2) % 4;
      for (from, want) in [
        (before(facing, -2.0), facing),
        (before(facing, 2.0), round),
        (before((facing + 1) % 4, 2.0), facing),
      ] {
        put_kind(&mut w, GATE, BlockKind::Air);
        put_gate(&mut w, facing);
        assert!(use_at(&mut w, GATE, from));
        let turned = value(&w, PropertyKey::HorizontalFacing);
        assert_eq!(turned, want, "facing {facing}, used from {from:?}");
        // It shuts as it stands, from whichever side.
        assert!(use_at(&mut w, GATE, before(want, 2.0)));
        assert_eq!(value(&w, PropertyKey::HorizontalFacing), want);
        assert_eq!(value(&w, PropertyKey::Open), 0);
      }
    }
  }

  #[test]
  fn r625_a_rising_signal_opens_the_gate_and_a_falling_one_shuts_it() {
    let mut w = flat_world();
    put_gate(&mut w, 1);
    put_kind(&mut w, LEVER, BlockKind::Lever);
    assert_eq!(value(&w, PropertyKey::Open), 0, "unpowered");
    assert!(w.use_switch(LEVER));
    assert_eq!(value(&w, PropertyKey::Open), 1, "power opens it");
    assert_eq!(value(&w, PropertyKey::Powered), 1);
    assert_eq!(value(&w, PropertyKey::HorizontalFacing), 1, "as it faces");
    assert!(w.use_switch(LEVER));
    assert_eq!(value(&w, PropertyKey::Open), 0, "power lost shuts it");
    assert_eq!(value(&w, PropertyKey::Powered), 0);
  }

  #[test]
  fn r625_a_held_signal_changes_nothing() {
    let mut w = flat_world();
    let from = before(2, 2.0);
    put_gate(&mut w, 0);
    put_kind(&mut w, LEVER, BlockKind::Lever);
    assert!(w.use_switch(LEVER));
    assert!(w.use_fence_gate(GATE, from), "a hand shuts a powered gate");
    assert_eq!(value(&w, PropertyKey::Open), 0);
    assert_eq!(value(&w, PropertyKey::Powered), 1, "still powered");
    let beside = GATE.offset(Direction::East);
    put_kind(&mut w, beside, BlockKind::Rock(RockKind::Stone));
    assert_eq!(value(&w, PropertyKey::Open), 0, "a block update is no edge");
    assert!(w.use_switch(LEVER));
    assert_eq!(value(&w, PropertyKey::Open), 0, "it was shut already");
    assert_eq!(value(&w, PropertyKey::Powered), 0, "and saw the signal go");
    // A gate that a hand has opened stays open when the signal comes.
    assert!(w.use_fence_gate(GATE, from));
    assert!(w.use_switch(LEVER));
    assert_eq!(value(&w, PropertyKey::Open), 1);
    assert_eq!(value(&w, PropertyKey::Powered), 1);
    assert!(w.use_switch(LEVER));
    assert_eq!(value(&w, PropertyKey::Open), 0, "the fall shuts it");
  }

  #[test]
  fn r625_a_cube_carries_the_signal_to_the_gate() {
    // Spec 5.7.1 (L2124), as for the lamp (R305).
    let mut w = flat_world();
    let source = BlockPos::new(-1, 64, 0);
    let cube = BlockKind::Rock(RockKind::Stone);
    put_kind(&mut w, LEVER, cube);
    put_gate(&mut w, 0);
    let block = BlockKind::MineralBlock(MineralKind::Redstone);
    put_kind(&mut w, source, block);
    assert_eq!(value(&w, PropertyKey::Open), 1, "through the stone");
    put_kind(&mut w, source, BlockKind::Air);
    assert_eq!(value(&w, PropertyKey::Open), 0, "and gone again");
  }

  #[test]
  fn r625_an_open_gate_lets_a_body_and_an_arrow_through() {
    let mut w = flat_world();
    put_gate(&mut w, 0);
    // A player south of the gate walks north, and an arrow flies there.
    let body =
      Aabb::new(Vec3::new(1.2, 64.0, 1.4), Vec3::new(1.8, 65.8, 2.0));
    let north = Vec3::new(0.0, 0.0, -2.5);
    let (from, to) = (before(2, 3.0), before(0, 3.0));
    let hit = w.raycast(from, to, FluidMode::Ignore).expect("the gate");
    assert_eq!(hit.pos, GATE, "a shut gate stops the arrow");
    assert!(w.move_aabb(body, north, 0.6).hit_z, "and the body");
    let above = body.offset(Vec3::new(0.0, 1.25, 0.0));
    assert!(w.move_aabb(above, north, 0.0).hit_z, "a jump too (L1555)");
    assert!(w.use_fence_gate(GATE, from));
    assert_eq!(w.raycast(from, to, FluidMode::Ignore), None);
    let moved = w.move_aabb(body, north, 0.6);
    assert!(!moved.hit_z && moved.motion == north, "{moved:?}");
    // The leaf at the west end can still be hit, so the gate can be shut.
    let west = Vec3::new(0.2, 64.5, 0.3);
    let to = west + Vec3::new(1.5, 0.0, 0.0);
    let hit = w.raycast(west, to, FluidMode::Ignore).expect("the leaf");
    assert_eq!((hit.pos, hit.face), (GATE, Direction::West));
  }

  #[test]
  fn r625_a_wall_at_either_end_lowers_the_gate() {
    let mut w = flat_world();
    let from = before(2, 2.0);
    put_gate(&mut w, 0);
    assert_eq!(value(&w, PropertyKey::InWall), 0);
    for end in [Direction::East, Direction::West] {
      let at = GATE.offset(end);
      put_kind(&mut w, at, WALL);
      assert_eq!(value(&w, PropertyKey::InWall), 1, "{end:?}: it came");
      assert!(w.use_fence_gate(GATE, from));
      assert_eq!(value(&w, PropertyKey::InWall), 1, "{end:?}: open");
      put_kind(&mut w, at, BlockKind::Air);
      assert_eq!(value(&w, PropertyKey::InWall), 0, "{end:?}: it went");
      assert_eq!(value(&w, PropertyKey::Open), 1, "the gate stays open");
      assert!(w.use_fence_gate(GATE, from));
    }
    // A wall before it, and a fence at its end, lower nothing.
    put_kind(&mut w, GATE.offset(Direction::South), WALL);
    let fence = BlockKind::Fence(WoodType::Oak);
    put_kind(&mut w, GATE.offset(Direction::East), fence);
    assert_eq!(value(&w, PropertyKey::InWall), 0);
  }

  #[test]
  fn r625_a_gate_is_placed_as_it_faces_and_lowered_at_once() {
    let mut w = flat_world();
    let against = GATE.offset(Direction::Down);
    put_kind(&mut w, GATE.offset(Direction::North), WALL);
    // Looking east, the ends of the gate are north and south.
    let ctx = PlaceContext {
      block: BlockKind::FenceGate(WoodType::Birch),
      pos: GATE,
      against,
      face: Direction::Up,
      hit: against.center(),
      yaw: 270.0,
      pitch: 45.0,
      sneaking: false,
      blockers: Vec::new(),
    };
    let placed = w.place_block(&ctx).expect("placed");
    assert_eq!(w.block(GATE), Some(placed));
    assert_eq!(value(&w, PropertyKey::HorizontalFacing), 1, "as the look");
    assert_eq!(value(&w, PropertyKey::InWall), 1);
    assert_eq!(value(&w, PropertyKey::Open), 0);
  }

  #[test]
  fn r625_a_wind_burst_opens_the_gate_away_from_itself() {
    let mut w = flat_world();
    put_gate(&mut w, 0);
    let burst = before(0, 0.9);
    assert_eq!(switch::burst_at(&mut w, burst, 1.2), 1, "one gate");
    assert_eq!(value(&w, PropertyKey::Open), 1, "L2085, L2162");
    assert_eq!(value(&w, PropertyKey::HorizontalFacing), 2, "turned round");
    assert_eq!(switch::burst_at(&mut w, burst, 1.2), 1);
    assert_eq!(value(&w, PropertyKey::Open), 0, "the next one shuts it");
    let far = before(0, 3.0);
    assert_eq!(switch::burst_at(&mut w, far, 1.2), 0, "out of reach");
  }

  #[test]
  fn r625_a_fence_stays_joined_and_the_light_stays_as_it_is() {
    let mut w = flat_world();
    put_gate(&mut w, 0);
    let post = GATE.offset(Direction::East);
    put_kind(&mut w, post, BlockKind::Fence(WoodType::Oak));
    put_kind(&mut w, GATE.offset(Direction::South), BlockKind::Torch);
    let beyond = GATE.offset(Direction::North);
    let seen = |w: &World| {
      (w.block(post), w.block_light(GATE), w.block_light(beyond))
    };
    let shut = seen(&w);
    let s = w.block(post).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::West), 1, "joined (L1661)");
    // From the north, so that the gate turns round too.
    assert!(w.use_fence_gate(GATE, before(0, 2.0)));
    w.process_light(usize::MAX);
    assert_eq!(value(&w, PropertyKey::Open), 1);
    assert_eq!(seen(&w), shut);
  }

  #[test]
  fn r625_a_gate_of_an_old_world_is_shut_and_unpowered() {
    // Before R625 a gate had no powered value in its saved text.
    let blocks = &haiku_content::Content::get().blocks;
    let text = "oak_fence_gate[facing=east,open=false,in_wall=true]";
    let s = blocks.parse_state(text).expect("an old gate is known");
    let values = [
      (PropertyKey::HorizontalFacing, 1),
      (PropertyKey::Open, 0),
      (PropertyKey::InWall, 1),
      (PropertyKey::Powered, 0),
    ];
    for (key, want) in values {
      assert_eq!(blocks.value(s, key), Some(want), "{key:?}");
    }
  }

  #[test]
  fn r612_a_gate_is_heard_once_for_each_movement() {
    let mut w = flat_world();
    put_gate(&mut w, 2);
    put_kind(&mut w, LEVER, BlockKind::Lever);
    w.drain_events();
    let oak = BlockKind::FenceGate(WoodType::Oak);
    assert!(w.use_fence_gate(GATE, before(2, 2.0)));
    assert_eq!(moved(&mut w), [(oak, true)], "by a hand");
    // The signal finds it open, and shuts it when it goes.
    switch::use_at(&mut w, LEVER);
    assert_eq!(moved(&mut w), [(BlockKind::Lever, true)]);
    switch::use_at(&mut w, LEVER);
    let told = [(BlockKind::Lever, false), (oak, false)];
    assert_eq!(moved(&mut w), told, "by power");
    // A wall beside it lowers it, which is no movement.
    put_kind(&mut w, LEVER, WALL);
    assert!(moved(&mut w).is_empty());
  }
}
