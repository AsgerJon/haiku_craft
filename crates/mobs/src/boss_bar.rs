//! BossBar: a bar at the top of the screen (docs/dragon_design.md, 10.1;
//! R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::boss_bar_look::BossBarLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One bar, with its name over it. It says whole units and whole ticks, so
/// the screen is painted anew only when something of it changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BossBar {
  /// Whose bar it is.
  pub name: String,
  /// How it is drawn.
  pub look: BossBarLook,
  /// How much of it is filled, 0 to 182 units.
  pub filled: i32,
  /// How bright it is lit, 0 to 3.
  pub flash: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
