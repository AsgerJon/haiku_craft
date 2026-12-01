//! StonecutState: the stonecutter's input stack and chosen conversion
//! (Spec 7.3, L5531).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stonecutter's input slot and the conversion chosen for it.
///
/// The choice indexes the input's stonecutter options in table order.
/// It is cleared whenever the input changes to another item, and when
/// the input runs out (Spec 7.3, L2874).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StonecutState {
  input: Option<ItemStack>,
  choice: Option<usize>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StonecutState {
  /// The stack in the input slot, if any.
  pub fn input(&self) -> Option<ItemStack> {
    self.input.clone()
  }

  /// The index of the chosen option, if one is chosen.
  pub fn choice(&self) -> Option<usize> {
    self.choice
  }

  /// Puts `input` in the input slot. A different item clears the
  /// choice; the same item, with any count, keeps it.
  pub(crate) fn set_input(&mut self, input: Option<ItemStack>) {
    let old = self.input.as_ref().map(|s| s.item);
    if old != input.as_ref().map(|s| s.item) {
      self.choice = None;
    }
    self.input = input;
  }

  /// Chooses option `index` of the input's options.
  pub(crate) fn set_choice(&mut self, index: usize) {
    self.choice = Some(index);
  }

  /// Empties the input slot and clears the choice.
  pub(crate) fn take_input(&mut self) -> Option<ItemStack> {
    self.choice = None;
    self.input.take()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
