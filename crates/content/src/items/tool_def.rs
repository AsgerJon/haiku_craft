//! ToolDef: the combat and wear numbers of one tool (Spec 6.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ToolKind, ToolMaterial};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One material tool or sword (Spec 6.3.1 to 6.3.4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolDef {
  /// Tool family.
  pub kind: ToolKind,
  /// Material.
  pub material: ToolMaterial,
  /// Attack damage added to the player's base 1.0 (L2465).
  pub attack_damage: f32,
  /// Attack speed modifier on the base 4.0 (L2464).
  pub attack_speed: f32,
  /// Durability lost per block mined (L2471).
  pub wear_per_block: u16,
  /// Durability lost per attack (L2470).
  pub wear_per_attack: u16,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
