//! ClickAction: slot input gestures (Spec 12.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::SlotRef;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One slot gesture of a container screen (Spec 12.4 (L5516)).
#[derive(Clone, Debug, PartialEq)]
pub enum ClickAction {
  /// Left click: pick up, put down, merge, or swap the whole stack.
  Primary(SlotRef),
  /// Right click: pick up half, or put down one.
  Secondary(SlotRef),
  /// Shift-click: move the stack to the other side.
  QuickMove(SlotRef),
  /// A number key: swap the slot with a hotbar slot.
  HotbarSwap {
    /// The hovered slot.
    slot: SlotRef,
    /// Hotbar slot, 0 to 8.
    hotbar: u8,
  },
  /// The swap-offhand key: swap the slot with the off-hand slot.
  OffhandSwap(SlotRef),
  /// The drop key over a slot, with an empty cursor.
  Drop {
    /// The hovered slot.
    slot: SlotRef,
    /// Whole stack (Ctrl held) instead of one item.
    whole: bool,
  },
  /// Double-click: gather matching items onto the cursor.
  Gather(SlotRef),
  /// Left drag: spread the cursor stack evenly over the slots.
  SpreadEven(Vec<SlotRef>),
  /// Right drag: put one cursor item in each slot.
  SpreadOne(Vec<SlotRef>),
  /// A click outside the window: drop from the cursor.
  DropCursor {
    /// Whole cursor stack (left click) instead of one item.
    whole: bool,
  },
  /// Stonecutter: choose the conversion at `index` of the input's
  /// options, in table order (Spec 7.3). Takes no item. An index past
  /// the input's options, with no input, or on another menu does
  /// nothing.
  Choose {
    /// Index of the option, from 0 in table order.
    index: usize,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
