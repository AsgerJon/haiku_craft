//! Bells: they ring when used, hit by an arrow, or powered (Spec 5.7.3
//! (L2173); R576).
//!
//! A ring is a `WorldEvent::BellRung`, one event for all three ways, since
//! power and an arrow have no player event. The receiver plays the sound
//! and sends the villagers home (the villager document, 13.2). The world
//! itself changes nothing but the `Powered` flag, which keeps the power
//! seen at the last update, so a held signal rings once.
//!
//! APPROX (R576): a use rings a bell from every side and at every height.
//! The spec says only "powered or hit".

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{redstone, World, WorldEvent};
use haiku_content::{BlockKind, BlockStateId, PropertyKey};
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Rings the bell at `pos` (L2173; R576). Returns false when the cell
/// holds no bell.
pub(crate) fn ring(w: &mut World, pos: BlockPos) -> bool {
  if w.kind_at(pos) != Some(BlockKind::Bell) {
    return false;
  }
  w.emit(WorldEvent::BellRung { pos });
  true
}

/// Settles the bell at `pos` in state `s` after a neighbour change (L2173;
/// R576). `Powered` follows the input, and the bell rings only when a
/// signal rises, so a held signal rings it once and a falling one does
/// not.
pub(crate) fn power_update(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let powered = redstone::power_at(w, pos) > 0;
  if powered == (w.value(s, PropertyKey::Powered) == 1) {
    return;
  }
  let next = w.with(s, PropertyKey::Powered, u8::from(powered));
  w.put(pos, next);
  if powered {
    w.emit(WorldEvent::BellRung { pos });
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind};
  use crate::BlockHit;
  use haiku_content::MineralKind;
  use haiku_core::{Direction, Vec3};

  /// The cell of the bell in these tests.
  const BELL: BlockPos = BlockPos { x: 1, y: 64, z: 0 };

  /// The flat world with a bell, and no event left over.
  fn world_with_bell() -> World {
    let mut w = flat_world();
    put_kind(&mut w, BELL, BlockKind::Bell);
    w.drain_events();
    w
  }

  /// How often a bell rang since the last call.
  fn rings(w: &mut World) -> usize {
    let rung = WorldEvent::BellRung { pos: BELL };
    w.drain_events().iter().filter(|e| **e == rung).count()
  }

  #[test]
  fn r576_a_use_rings_a_bell_and_nothing_else() {
    let mut w = world_with_bell();
    assert!(w.ring_bell(BELL), "the bell takes the use");
    assert_eq!(rings(&mut w), 1);
    assert!(!w.ring_bell(BELL.offset(Direction::Up)), "air");
    let far = BlockPos::new(4_000, 64, 0);
    assert!(!w.ring_bell(far), "a chunk that is not loaded");
    assert_eq!(rings(&mut w), 0);
  }

  #[test]
  fn r576_a_bell_rings_once_when_a_signal_rises() {
    let mut w = world_with_bell();
    let source = BlockKind::MineralBlock(MineralKind::Redstone);
    let at = BlockPos::new(0, 64, 0);
    put_kind(&mut w, at, source);
    assert_eq!(rings(&mut w), 1, "the signal rises");
    // Another neighbour changes while the signal holds.
    put_kind(&mut w, BlockPos::new(1, 64, 1), source);
    assert_eq!(rings(&mut w), 0, "a held signal");
    put_kind(&mut w, BlockPos::new(1, 64, 1), BlockKind::Air);
    put_kind(&mut w, at, BlockKind::Air);
    assert_eq!(rings(&mut w), 0, "a falling signal");
    put_kind(&mut w, at, source);
    assert_eq!(rings(&mut w), 1, "it rises again");
    assert_eq!(w.kind_at(BELL), Some(BlockKind::Bell), "still a bell");
  }

  #[test]
  fn r576_an_arrow_rings_a_bell() {
    let mut w = world_with_bell();
    let hit = BlockHit {
      pos: BELL,
      face: Direction::West,
      point: Vec3::new(1.25, 64.5, 0.5),
    };
    assert!(w.projectile_hit(hit, true), "the bell takes the hit");
    assert_eq!(rings(&mut w), 1);
  }
}
