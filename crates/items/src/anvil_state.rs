//! AnvilState: the anvil's left and right inputs and its name box (Spec
//! 7.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::anvil_plan::AnvilPlan;
use crate::item_stack::ITEM_NAME_CHARS;
use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The anvil's left and right slots and its name box (Spec 7.7, L5526).
///
/// The name box reads the item's own name until the player types in it,
/// so a fresh item shows its name and a rename is only a change of text.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AnvilState {
  left: Option<ItemStack>,
  right: Option<ItemStack>,
  typed: Option<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AnvilState {
  /// The left slot: the item worked on (Spec 7.7).
  pub fn left(&self) -> Option<&ItemStack> {
    self.left.as_ref()
  }

  /// The right slot: the material, the sacrifice, or a book (Spec 7.7).
  pub fn right(&self) -> Option<&ItemStack> {
    self.right.as_ref()
  }

  /// The text the player typed in the name box, or `None` while the box
  /// is untouched (R401).
  pub fn typed_name(&self) -> Option<&str> {
    self.typed.as_deref()
  }

  /// Types `name` into the name box (Spec 7.7.1, L2994). An empty name
  /// clears the item's name on the next operation.
  ///
  /// # Panics
  ///
  /// When `name` holds more than `ITEM_NAME_CHARS` characters (L5526).
  pub fn set_name(&mut self, name: &str) {
    assert!(
      name.chars().count() <= ITEM_NAME_CHARS,
      "an anvil name holds at most {ITEM_NAME_CHARS} characters (L5526)"
    );
    self.typed = Some(name.to_string());
  }

  /// The name the box reads for `left`: the typed text, or the item's own
  /// name when the box is untouched, and empty when it has neither.
  pub(crate) fn name_for(&self, left: &ItemStack) -> String {
    match (&self.typed, &left.name) {
      (Some(text), _) => text.clone(),
      (None, Some(own)) => own.clone(),
      (None, None) => String::new(),
    }
  }

  /// The left slot, for writing.
  pub(crate) fn left_mut(&mut self) -> &mut Option<ItemStack> {
    &mut self.left
  }

  /// The right slot, for writing.
  pub(crate) fn right_mut(&mut self) -> &mut Option<ItemStack> {
    &mut self.right
  }

  /// Empties both input slots, for closing the menu.
  pub(crate) fn take_inputs(&mut self) -> Vec<ItemStack> {
    self.left.take().into_iter().chain(self.right.take()).collect()
  }

  /// Consumes a take of `plan`: the left item is replaced by the result,
  /// and the right slot gives up `plan.right_used()` units (Spec 7.7.3).
  pub(crate) fn consume(&mut self, plan: &AnvilPlan) {
    self.left = None;
    let Some(right) = self.right.as_mut() else {
      return;
    };
    if plan.right_used() >= right.count {
      self.right = None;
    } else {
      right.count -= plan.right_used();
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
