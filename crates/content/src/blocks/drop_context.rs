//! DropContext: how a block was broken, for its loot.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ToolKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The facts `Content::block_drops` and `Content::block_xp` need about a
/// break (Spec 4.1.3).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropContext {
  /// `MiningSpeed::correct` of the tool used (true for no tool when
  /// the block needs none).
  pub tool_correct: bool,
  /// Whether the tool was shears (L1468).
  pub shears: bool,
  /// The family of the tool used, or `None` for a hand, for any other
  /// item, and for a break by nobody (R675).
  pub tool: Option<ToolKind>,
  /// Whether the tool has Silk Touch (L1466; R675).
  pub silk_touch: bool,
  /// The level of Fortune on the tool, 0 without it (L1467; R675).
  pub fortune: u8,
  /// The blast radius when an explosion broke the block (L1465).
  pub explosion_radius: Option<f32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DropContext {
  /// A break by hand, with a plain tool of no named family, or by nobody:
  /// no Silk Touch, no Fortune, and no explosion.
  pub fn mined(tool_correct: bool, shears: bool) -> DropContext {
    DropContext {
      tool_correct,
      shears,
      tool: None,
      silk_touch: false,
      fortune: 0,
      explosion_radius: None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
