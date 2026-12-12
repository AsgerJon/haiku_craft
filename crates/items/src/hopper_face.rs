//! HopperFace: the side of a brewing stand a hopper works on (potion
//! spec, Brewing stand; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The face of a brewing stand a hopper puts an item in through. A hopper
/// below takes items out, which needs no face (potion spec, Brewing stand,
/// table "Hopper access").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HopperFace {
  /// A hopper above, facing down: it fills the ingredient slot.
  Above,
  /// A hopper beside, facing the stand: it fills the bottle slots and the
  /// fuel slot.
  Side,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
