//! DropContext: how a block was broken, for its loot.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The facts `Content::block_drops` needs about a break (Spec 4.1.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropContext {
  /// `MiningSpeed::correct` of the tool used (true for no tool when
  /// the block needs none).
  pub tool_correct: bool,
  /// Whether the tool was shears (L1468).
  pub shears: bool,
  /// The blast radius when an explosion broke the block (L1465).
  pub explosion_radius: Option<f32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DropContext {
  /// A break by hand or with a tool, not by an explosion.
  pub fn mined(tool_correct: bool, shears: bool) -> DropContext {
    DropContext {
      tool_correct,
      shears,
      explosion_radius: None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
