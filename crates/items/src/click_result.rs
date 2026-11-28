//! ClickResult: side effects of a click.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::RecipeId;

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a `Menu::click` hands back to the game.
#[derive(Clone, Debug, PartialEq)]
pub struct ClickResult {
  /// Stacks the player throws out (drop key, a click outside the
  /// window, crafting remainders with no room).
  pub dropped: Vec<ItemStack>,
  /// Experience released by taking furnace output (Spec 7.4.1).
  pub xp: u32,
  /// The recipe crafted, when the click crafted.
  pub crafted: Option<RecipeId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
