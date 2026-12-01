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
  /// Experience released by taking furnace output (Spec 7.4.1) or a
  /// grindstone result (Spec 7.8; R403).
  pub xp: u32,
  /// The recipe crafted, when the click crafted.
  pub crafted: Option<RecipeId>,
  /// Experience levels the anvil take cost (Spec 7.7.3; R401). The game
  /// deducts them. Zero for every other click.
  pub levels: u32,
  /// Whether the anvil take wore the anvil: a 12 percent roll per take
  /// (Spec 7.7.3, L3059; R401). The game turns the anvil at the menu's
  /// target into its next state, and a Damaged Anvil is destroyed.
  pub anvil_wear: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
