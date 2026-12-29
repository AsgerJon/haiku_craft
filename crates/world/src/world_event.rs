//! WorldEvent: effects the world hands to other crates.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, ItemDrop, WoodType};
use haiku_core::{BlockPos, Vec3};

use crate::PortalFrame;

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
  /// A Note Block became powered and plays its note (Spec 5.7.3, L2163;
  /// R305). The receiver would play the sound; the sound is a gap.
  NotePlayed {
    /// The cell of the Note Block.
    pos: BlockPos,
    /// The pitch factor, 2 to the power of the note over 12 (L2163).
    pitch: f64,
  },
  /// A Dispenser or Dropper's action is due, 4 ticks after its rising
  /// signal (Spec 5.10, L2273 to L2276; R307). The session runs the
  /// action, since the world holds no block entities. The cell is the
  /// block's, and it is checked when the tick runs.
  DispenserTriggered {
    /// The cell of the Dispenser or Dropper.
    pos: BlockPos,
  },
  /// A Crafter's check is due, 4 ticks after its rising signal (Spec
  /// 5.8.11, L2241; R307). The session crafts from its grid and ejects the
  /// result, since the world holds no block entities.
  CrafterTriggered {
    /// The cell of the Crafter.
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
  /// A Nether Portal frame was lit (Spec 1.3.3, R249): the receiver
  /// records its opening so travel from the other dimension finds it
  /// (Spec 1.3.5 (L157)).
  PortalLit {
    /// The opening, now full of portal blocks.
    frame: PortalFrame,
  },
  /// A sapling reached its growth step (Spec 4.4.6 (L1679)): the
  /// receiver grows a tree of `wood` there (haiku_gen, R52).
  SaplingGrows {
    /// The sapling's cell.
    pos: BlockPos,
    /// The wood of the sapling.
    wood: WoodType,
  },
  /// A door, a trapdoor or a switch has moved: it has opened or come on,
  /// or it has shut or gone off (Spec L1767, L6276, L6277; R612). It is
  /// for the ear alone: the receiver plays the sound.
  ///
  /// One comes for each movement, whoever makes it: a hand, power, a
  /// villager, or a burst of wind. None comes of a state that is only
  /// written, by the generator, a load, a command, or a copper door that
  /// changes its stage.
  PartMoved {
    /// The middle of the thing, which for a door is where its two halves
    /// meet.
    at: Vec3,
    /// The kind of its block.
    kind: BlockKind,
    /// Whether it has opened or come on.
    on: bool,
  },
  /// A bell rang: a player used it, an arrow hit it, or it took power
  /// (Spec 5.7.3, L2173; R576). The receiver plays the sound and tells
  /// the villagers, which hide (the villager document, 13.2).
  BellRung {
    /// The cell of the bell.
    pos: BlockPos,
  },
  /// An Eye of Ender has gone into an End Portal Frame (Spec 1.3.6; the
  /// owner, R692). The receiver plays the sounds.
  EyeFramed {
    /// The cell of the frame.
    pos: BlockPos,
    /// The eyes that the other frames of its ring held already, 0 to 11,
    /// and 0 where no whole ring stands.
    eyes: usize,
    /// The middle of the opening, when this eye has lit it.
    opened: Option<BlockPos>,
  },
  /// A sculk catalyst blooms, because something died near it (R679). The
  /// receiver plays the sound.
  SculkBloomed {
    /// The cell of the catalyst.
    pos: BlockPos,
  },
  /// Sculk has spread by a step (R679). The receiver plays the sound.
  SculkSpread {
    /// The last block that turned into sculk.
    pos: BlockPos,
  },
  /// A sculk sensor or a sculk shrieker is due to come up on new sculk
  /// (R680). The receiver places it when nobody stands in the cell: the
  /// world does not know the bodies, and a shrieker is a whole block.
  SculkTopGrows {
    /// The cell over the sculk.
    pos: BlockPos,
    /// The sensor or the shrieker.
    kind: BlockKind,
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

  #[test]
  fn r305_a_note_played_event_carries_its_pitch() {
    let at = BlockPos::new(0, 64, 0);
    let e = WorldEvent::NotePlayed { pos: at, pitch: 2.0 };
    assert_eq!(e.clone(), e);
    assert_ne!(e, WorldEvent::NotePlayed { pos: at, pitch: 1.0 });
  }
}
