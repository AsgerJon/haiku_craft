//! ContainerReadings: the session's block entities, read by the world as
//! container fullness (Spec 5.7.1 (L2128), 5.7.2 (L2153); R364).
//!
//! The world cannot see block entities, so each tick the session hands it
//! this view. A position with an entry reads the entry's fullness, from 0
//! to 15 (`BlockEntity::fullness`). A position with no entry reads nothing.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::BlockPos;
use haiku_items::BlockEntities;
use haiku_world::ContainerFullness;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A read-only view of the session's block entities for the world (R364).
#[derive(Clone, Copy)]
pub(crate) struct ContainerReadings<'a> {
  blocks: &'a BlockEntities,
  content: &'a Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> ContainerReadings<'a> {
  /// A view of `blocks`, whose stacks are sized by `content`.
  pub(crate) fn new(
    blocks: &'a BlockEntities,
    content: &'a Content,
  ) -> ContainerReadings<'a> {
    ContainerReadings { blocks, content }
  }
}

impl ContainerFullness for ContainerReadings<'_> {
  fn fullness(&self, pos: BlockPos) -> Option<u8> {
    self.blocks.get(pos).map(|e| e.fullness(self.content))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, ItemKind};
  use haiku_items::{BlockEntity, Container, Furnace, ItemStack};

  fn content() -> &'static Content {
    Content::get()
  }

  /// A full stack of sticks, the largest stack of this test's item.
  fn full_stick(c: &Content) -> ItemStack {
    let max = ItemStack::of(ItemKind::Stick, 1, c).max_stack(c);
    ItemStack::of(ItemKind::Stick, max, c)
  }

  /// One block entity, `e`, at (1, 64, 1), with its position.
  fn one_chest(e: BlockEntity) -> (BlockEntities, BlockPos) {
    let pos = BlockPos::new(1, 64, 1);
    let mut blocks = BlockEntities::new();
    blocks.insert(pos, e);
    (blocks, pos)
  }

  #[test]
  fn r364_an_empty_chest_reads_0() {
    let (blocks, pos) = one_chest(BlockEntity::Chest(Container::new(27)));
    let view = ContainerReadings::new(&blocks, content());
    assert_eq!(view.fullness(pos), Some(0), "an empty chest reads 0");
  }

  #[test]
  fn r364_a_full_chest_reads_15_through_the_view() {
    let c = content();
    let mut chest = Container::new(27);
    for i in 0..27 {
      *chest.slot_mut(i) = Some(full_stick(c));
    }
    let (blocks, pos) = one_chest(BlockEntity::Chest(chest));
    let view = ContainerReadings::new(&blocks, c);
    assert_eq!(view.fullness(pos), Some(15), "a full chest reads 15");
  }

  #[test]
  fn r364_a_barrel_entry_reads_its_slots() {
    let c = content();
    let mut barrel = BlockEntity::empty_for(BlockKind::Barrel)
      .expect("a barrel keeps a container");
    *barrel.container_mut().expect("a store").slot_mut(3) =
      Some(full_stick(c));
    let (blocks, pos) = one_chest(barrel);
    let view = ContainerReadings::new(&blocks, c);
    assert_eq!(view.fullness(pos), Some(1), "one full slot of 27 reads 1");
  }

  #[test]
  fn r364_a_furnace_entry_reads_its_three_slots() {
    let c = content();
    let mut f = Furnace::new(haiku_content::CookingStation::Furnace);
    f.input = Some(full_stick(c));
    let (blocks, pos) = one_chest(BlockEntity::Furnace(Box::new(f)));
    let view = ContainerReadings::new(&blocks, c);
    assert_eq!(view.fullness(pos), Some(5), "one full slot of three");
  }

  #[test]
  fn r364_a_cell_with_no_entry_reads_none() {
    let blocks = BlockEntities::new();
    let view = ContainerReadings::new(&blocks, content());
    assert_eq!(view.fullness(BlockPos::new(0, 64, 0)), None, "no entry");
  }

  #[test]
  fn r364_the_view_is_read_through_the_trait_object() {
    let (blocks, pos) = one_chest(BlockEntity::Chest(Container::new(27)));
    let view = ContainerReadings::new(&blocks, content());
    let dynamic: &dyn ContainerFullness = &view;
    assert_eq!(dynamic.fullness(pos), Some(0));
  }
}
