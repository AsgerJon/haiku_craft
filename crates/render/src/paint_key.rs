//! PaintKey: what the paint of the overlay was made from (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::hud_state::HudState;
use crate::hud_view::HudView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The values that the HUD and the screens of a frame are painted from,
/// next to the primitives of the screens, which the app compares (R586).
/// The paint of a frame with an equal key can be shown again.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PaintKey {
  /// The pixels of a canvas unit.
  pub(crate) gui_scale: u32,
  /// What the game says of the HUD: its lines, and whether it is hidden.
  pub(crate) hud: HudState,
  /// What the HUD shows of the player, or None on a frame with no world.
  pub(crate) view: Option<HudView>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
