//! ContainerDrag: a press in an open container, and the slots the cursor
//! has passed over since, until the button is released (R174).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::key::Key;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A drag of one mouse button over the slots of an open container (R174).
///
/// A plain drag collects the slots and acts on release: a left drag spreads
/// the cursor's stack evenly over them, a right drag deposits one item in
/// each. A quick drag, started with Shift held, moves every slot it crosses
/// at once and collects nothing.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ContainerDrag {
  button: Key,
  slots: Vec<usize>,
  quick: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ContainerDrag {
  /// A drag of `button` that starts on the slot at `first`, a slot index of
  /// the open menu.
  pub(crate) fn new(
    button: Key,
    first: usize,
    quick: bool,
  ) -> ContainerDrag {
    ContainerDrag {
      button,
      slots: vec![first],
      quick,
    }
  }

  /// The button that started the drag.
  pub(crate) fn button(&self) -> Key {
    self.button
  }

  /// Whether the drag moves each slot it crosses at once.
  pub(crate) fn quick(&self) -> bool {
    self.quick
  }

  /// The slot indices the drag has passed over, in order.
  pub(crate) fn slots(&self) -> &[usize] {
    &self.slots
  }

  /// Records that the drag passed over `index`. Returns whether the slot is
  /// new to the drag.
  pub(crate) fn visit(&mut self, index: usize) -> bool {
    if self.slots.contains(&index) {
      return false;
    }
    self.slots.push(index);
    true
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_slot_is_collected_once() {
    let mut drag = ContainerDrag::new(Key::MouseLeft, 4, false);
    assert!(drag.visit(5));
    assert!(!drag.visit(5));
    assert!(!drag.visit(4));
    assert_eq!(drag.slots(), &[4, 5]);
  }
}
