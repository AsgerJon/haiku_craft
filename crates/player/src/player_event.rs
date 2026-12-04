//! PlayerEvent: effects a player tick produced.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, MobKind, ThrownKind};
use haiku_core::{BlockPos, EntityId, Vec3};
use haiku_items::{Hand, ItemStack};

use crate::melee_hit::MeleeHit;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An effect of a player tick, routed by the session (architecture 5,
/// step 10). Events come out in emission order.
#[derive(Clone, Debug, PartialEq)]
pub enum PlayerEvent {
  /// A thrown item of `kind` was thrown from `pos` at `velocity` (L2610;
  /// R367). The launch speed is the pearl's (APPROX).
  Thrown {
    /// The item thrown.
    kind: ThrownKind,
    /// Where the item starts: the player's eye.
    pos: Vec3,
    /// The launch velocity in blocks per tick.
    velocity: Vec3,
  },
  /// An ender pearl was thrown from `pos` at `velocity` (L3843).
  PearlThrown {
    /// Where the pearl starts: the player's eye.
    pos: Vec3,
    /// The launch velocity in blocks per tick.
    velocity: Vec3,
  },
  /// A block was broken. `drops` include the contents of a block
  /// entity the player removed (R48).
  BlockBroken {
    /// The broken block.
    pos: BlockPos,
    /// The kind of the block before it was removed. The break is silent
    /// for now (R461), so the kind picks no sound yet.
    kind: BlockKind,
    /// The items it drops, with any removed block entity's contents.
    drops: Vec<ItemStack>,
    /// The experience points it releases.
    xp: u32,
  },
  /// A block was placed from the held item (R380). The place is silent
  /// for now (R461), so the session routes the event and plays nothing.
  BlockPlaced {
    /// The position of the new block.
    pos: BlockPos,
    /// The kind of the placed block, read from the placed state (R454).
    kind: BlockKind,
    /// The state that was placed.
    state: BlockStateId,
  },
  /// A melee swing at an entity (Spec 10.3.2).
  Attacked {
    /// The entity swung at.
    target: EntityId,
    /// The hit as the swing describes it.
    hit: MeleeHit,
  },
  /// The player used an item on an entity (shear, milk, ignite).
  UsedOnEntity {
    /// The entity used on.
    target: EntityId,
    /// The hand that used the item.
    hand: Hand,
  },
  /// A bow was shot.
  ArrowShot {
    /// Where the arrow starts.
    pos: Vec3,
    /// The arrow's launch velocity.
    velocity: Vec3,
    /// Whether the arrow is a critical shot.
    critical: bool,
  },
  /// A stack was dropped from the hand.
  ItemDropped {
    /// The dropped stack.
    stack: ItemStack,
    /// Where it appears.
    pos: Vec3,
    /// Its launch velocity.
    velocity: Vec3,
  },
  /// Stacks spilled at a position, such as a closed menu's contents.
  ItemsSpilled {
    /// Where the stacks appear.
    pos: Vec3,
    /// The spilled stacks.
    stacks: Vec<ItemStack>,
  },
  /// A bed was used, so sleeping is requested (Spec 9.8.2).
  SleepRequested {
    /// The bed block.
    bed: BlockPos,
  },
  /// A TNT block was ignited; the block is already removed.
  TntIgnited {
    /// The TNT position.
    pos: BlockPos,
  },
  /// A spawn egg was used (Spec 8.2.10, R67). The egg is already out of
  /// the hand: `None` under infinite materials.
  SpawnEggUsed {
    /// The mob to summon.
    mob: MobKind,
    /// The feet position of the mob, at the block's centre column.
    feet: Vec3,
    /// The egg taken from the hand, if any.
    egg: Option<ItemStack>,
  },
  /// The player finished a meal: the food was eaten and its item used
  /// up (Spec 9.3.5). The game plays the burp from it (R523).
  Ate,
  /// The player died. Items and experience are empty under
  /// `keep_inventory` (Spec 9.9.1).
  Died {
    /// The death message, with the victim's name filled in.
    message: String,
    /// The loot that drops at the death position.
    drops: Vec<ItemStack>,
    /// The experience points that drop at the death position.
    xp: u32,
  },
  /// A chat line for the player.
  Message(String),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
