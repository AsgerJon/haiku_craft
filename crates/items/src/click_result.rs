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
  /// Stacks that found no room, such as a crafting remainder. They fall
  /// at the player's feet.
  pub dropped: Vec<ItemStack>,
  /// The stack the player throws out on purpose, with the drop key over a
  /// slot or a click outside the window. It lands out of his reach (R579).
  pub thrown: Option<ItemStack>,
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
  /// How many banners the click took out of the Loom, each with a layer
  /// more (R652). The game sounds the taking of them.
  pub woven: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
