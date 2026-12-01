//! PairState: the two input slots of a Grindstone or a Cartography
//! Table (Spec 7.8, L5527; L5530; R403).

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

/// The two input slots of an open Grindstone (top and bottom) or
/// Cartography Table (map and other) (Spec 7.8, L5527, L5530; R403).
/// Neither holds a result: the result is planned from the two inputs.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PairState {
  first: Option<ItemStack>,
  second: Option<ItemStack>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PairState {
  /// The first input, if it holds an item.
  pub fn first(&self) -> Option<&ItemStack> {
    self.first.as_ref()
  }

  /// The second input, if it holds an item.
  pub fn second(&self) -> Option<&ItemStack> {
    self.second.as_ref()
  }

  /// The first input, for writing.
  pub(crate) fn first_mut(&mut self) -> &mut Option<ItemStack> {
    &mut self.first
  }

  /// The second input, for writing.
  pub(crate) fn second_mut(&mut self) -> &mut Option<ItemStack> {
    &mut self.second
  }

  /// Removes both inputs and returns what they held, first then second.
  pub(crate) fn take_all(&mut self) -> Vec<ItemStack> {
    self.first.take().into_iter().chain(self.second.take()).collect()
  }

  /// Uses `first` items of the first input and `second` items of the
  /// second, as a take of the planned result does.
  ///
  /// # Panics
  ///
  /// When an input holds fewer items than the plan used, which is a
  /// broken invariant of the plan.
  pub(crate) fn consume(&mut self, first: u8, second: u8) {
    use_units(&mut self.first, first);
    use_units(&mut self.second, second);
  }
}

/// Removes `n` items from `slot`, clearing it when it runs out.
///
/// # Panics
///
/// When `slot` holds fewer than `n` items.
fn use_units(slot: &mut Option<ItemStack>, n: u8) {
  if n == 0 {
    return;
  }
  let Some(mut st) = slot.take() else {
    panic!("{n} items were planned from an empty input");
  };
  assert!(n <= st.count, "{n} items planned, {} held", st.count);
  if n < st.count {
    st.split(n);
    *slot = Some(st);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
