//! ContainerFullness: the analog reading of a container (Spec 5.7.1
//! (L2128), 5.7.2 (L2153), 5.8.2 (L2188); R364).
//!
//! The world holds no block entities, so it cannot read a chest's slots.
//! The game reads them: it passes a `&dyn ContainerFullness` into each
//! block tick, and a comparator's rear reading asks it for the fullness of
//! the container behind. The world asks only for the kinds that L2153 gives
//! a reading and that hold slots (`reads_fullness`).
//!
//! The trait is read-only and object safe. The world keeps no reference to
//! it: each tick takes it as an argument.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::World;
use haiku_content::BlockKind;
use haiku_core::BlockPos;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The 0 to 15 analog reading of the container at a position (L2128,
/// L2153; R364). The game implements it over its block entities.
pub trait ContainerFullness {
  /// The reading of the container at `pos`, from 0 to 15, or `None` when
  /// no container with slots is there.
  fn fullness(&self, pos: BlockPos) -> Option<u8>;
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether a block of `kind` gives a container reading (L2153; R364): a
/// chest in any form, a shulker box, a barrel, a furnace in any form, a
/// brewing stand (R402), a hopper, a dispenser, a dropper, or a crafter.
/// The other kinds that L2153 lists hold no slots, so they have no reading
/// here (a gap).
pub(crate) fn reads_fullness(kind: BlockKind) -> bool {
  kind.is_chest()
    || kind.is_shulker_box()
    || matches!(
      kind,
      BlockKind::Barrel
        | BlockKind::Furnace
        | BlockKind::BlastFurnace
        | BlockKind::Smoker
        | BlockKind::BrewingStand
        | BlockKind::Hopper
        | BlockKind::Dispenser
        | BlockKind::Dropper
        | BlockKind::Crafter
    )
}

/// The reading that a comparator gets from the block at `pos` through
/// `containers` (L2188; R364). `None` when the block is not a container kind
/// of L2153, when `pos` is not loaded, or when `containers` has no entry for
/// `pos`.
pub(crate) fn reading(
  w: &World,
  containers: &dyn ContainerFullness,
  pos: BlockPos,
) -> Option<u8> {
  let kind = w.kind_at(pos)?;
  if !reads_fullness(kind) {
    return None;
  }
  containers.fullness(pos)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind};
  use haiku_content::MineralKind;
  use std::collections::HashMap;

  /// Fixed readings for tests: the reading given for each position.
  #[derive(Default)]
  pub(crate) struct FixedReadings {
    cells: HashMap<BlockPos, u8>,
  }

  impl FixedReadings {
    /// Sets the reading at `pos` to `value`.
    pub(crate) fn set(&mut self, pos: BlockPos, value: u8) {
      self.cells.insert(pos, value);
    }
  }

  impl ContainerFullness for FixedReadings {
    fn fullness(&self, pos: BlockPos) -> Option<u8> {
      self.cells.get(&pos).copied()
    }
  }

  /// Takes the trait object, so the test fails to compile when the trait
  /// is not object safe (R364).
  fn takes_dyn(c: &dyn ContainerFullness, pos: BlockPos) -> Option<u8> {
    c.fullness(pos)
  }

  #[test]
  fn r364_the_trait_is_object_safe() {
    let mut fixed = FixedReadings::default();
    fixed.set(BlockPos::new(0, 64, 0), 7);
    assert_eq!(takes_dyn(&fixed, BlockPos::new(0, 64, 0)), Some(7));
    assert_eq!(takes_dyn(&fixed, BlockPos::new(1, 64, 0)), None);
  }

  #[test]
  fn r364_every_container_kind_of_l2153_with_slots_reads_fullness() {
    assert!(reads_fullness(BlockKind::Chest), "the chest");
    assert!(reads_fullness(BlockKind::TrappedChest), "the trapped chest");
    assert!(reads_fullness(BlockKind::Barrel), "the barrel");
    assert!(reads_fullness(BlockKind::ShulkerBox), "the shulker box");
    assert!(reads_fullness(BlockKind::Furnace), "the furnace");
    assert!(reads_fullness(BlockKind::Hopper), "the hopper");
    assert!(reads_fullness(BlockKind::Dispenser), "the dispenser");
    assert!(reads_fullness(BlockKind::Dropper), "the dropper");
    assert!(reads_fullness(BlockKind::Crafter), "the crafter");
  }

  #[test]
  fn r402_the_brewing_stand_gives_a_fullness_reading() {
    assert!(reads_fullness(BlockKind::BrewingStand), "the brewing stand");
  }

  #[test]
  fn r364_a_block_with_no_slots_has_no_fullness_reading() {
    assert!(!reads_fullness(BlockKind::Air), "air");
    assert!(!reads_fullness(BlockKind::RedstoneWire), "dust");
    assert!(!reads_fullness(BlockKind::MineralBlock(MineralKind::Redstone)));
  }

  #[test]
  fn r364_reading_asks_the_trait_only_for_a_container_kind() {
    let mut w = flat_world();
    let stone = BlockPos::new(3, 64, 3);
    put_kind(&mut w, stone, BlockKind::MineralBlock(MineralKind::Redstone));
    let chest = BlockPos::new(4, 64, 3);
    put_kind(&mut w, chest, BlockKind::Chest);
    let mut fixed = FixedReadings::default();
    fixed.set(stone, 9);
    fixed.set(chest, 9);
    assert_eq!(reading(&w, &fixed, stone), None, "a block: no reading");
    assert_eq!(reading(&w, &fixed, chest), Some(9), "a chest: its reading");
    let empty = FixedReadings::default();
    assert_eq!(reading(&w, &empty, chest), None, "no entry: no reading");
  }
}
