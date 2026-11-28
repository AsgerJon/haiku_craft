//! WorldEvent: effects the world hands to other crates.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, ItemDrop, WoodType};
use haiku_core::{BlockPos, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect on items, entities, block entities, or trees that the
/// world cannot apply itself (architecture section 2).
///
/// `Session::tick` routes each one (section 5, step 13). There are no
/// rain events: the renderer reads `World.weather` (R56).
#[derive(Clone, Debug, PartialEq)]
pub enum WorldEvent {
  /// Items to spawn as item entities, from a block that broke without
  /// a player (washed away, decayed, popped off its support).
  DropItems {
    /// Where the items appear (the block centre).
    pos: Vec3,
    /// The items.
    drops: Vec<ItemDrop>,
  },
  /// A gravity block left its cell and becomes a falling block
  /// entity (Spec 5.4.2); the block is already removed.
  BlockFalling {
    /// The cell it left.
    pos: BlockPos,
    /// The state that falls.
    state: BlockStateId,
  },
  /// A TNT block was primed by fire (Spec 5.5.2 step 7, 5.6.4); the
  /// block is already removed.
  TntPrimed {
    /// The cell the TNT block filled.
    pos: BlockPos,
  },
  /// A lightning strike attempt (Spec 1.5.6 (L260-L262), R28).
  ///
  /// `pos` is the air cell on top of the column's surface, or, when a
  /// Lightning Rod lies within 128 blocks, the cell just above the
  /// closest rod; in that case the block below `pos` is the rod and
  /// no entity is chosen. The receiver picks an entity target and
  /// checks that it rains at the strike point.
  LightningCandidate {
    /// The strike point before entity targeting.
    pos: BlockPos,
  },
  /// A state holding a block entity was replaced by a state of a
  /// different block (architecture 4.10, R48); the receiver spills
  /// and removes the entry.
  BlockEntityLost {
    /// The cell of the block entity.
    pos: BlockPos,
    /// The state that held it.
    old: BlockStateId,
  },
  /// A sapling reached its growth step (Spec 4.4.6 (L1679)): the
  /// receiver grows a tree of `wood` there (haiku_gen, R52).
  SaplingGrows {
    /// The sapling's cell.
    pos: BlockPos,
    /// The wood of the sapling.
    wood: WoodType,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn events_compare_by_value() {
    let e = WorldEvent::SaplingGrows {
      pos: BlockPos::new(0, 64, 0),
      wood: WoodType::Oak,
    };
    assert_eq!(e.clone(), e);
    assert_ne!(
      e,
      WorldEvent::TntPrimed {
        pos: BlockPos::new(0, 64, 0)
      }
    );
  }
}
