//! ClickAction: slot input gestures (Spec 12.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemId;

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
  /// options, in table order (Spec 7.3). Loom: choose the pattern at
  /// `index` of those it offers (R652). Takes no item. An index past the
  /// options, with no input, or on another menu does nothing.
  Choose {
    /// Index of the option, from 0 in table order.
    index: usize,
  },
  /// Enchanting table: buy offer `offer` (Spec 7.9.3). Takes no item
  /// from the cursor. The pure click spends `offer` Lapis Lazuli and
  /// enchants the item slot; the levels are the game's, paid by
  /// `buy_enchant` before this click. An offer that is blank, out of
  /// range, or not paid for by Lapis, and a click on another menu, do
  /// nothing.
  Enchant {
    /// Offer slot, 1 to 3. Also the Lapis and the level cost.
    offer: u8,
  },
  /// Villager trading: complete the trade at offer `index` of the open
  /// trading screen (Spec 7.11.5, 12.4.1). The payment comes from the
  /// inventory, and the result goes to it. Takes no item from the
  /// cursor. A trade that is refused (sold out, unpaid, or without room),
  /// an index with no offer, and a click on another menu do nothing.
  Trade {
    /// Index of the offer, in the order the screen lists them.
    index: usize,
  },
  /// Item Selection screen: take `item` from the catalogue onto the
  /// cursor (Spec 12.4.2, L5550; R561). The cursor then holds a full
  /// stack of it, or one item, in place of what it held. Takes nothing
  /// from a slot. A click on another menu does nothing.
  CreativeTake {
    /// The item taken.
    item: ItemId,
    /// A full stack (a click or a middle click) instead of one item.
    whole: bool,
  },
  /// Item Selection screen: put a full stack of `item` straight into
  /// the hotbar (a shift-click; L5550; R561). It merges into matching
  /// hotbar stacks first and then fills the first empty hotbar slot, as
  /// a quick move does; what finds no room is not kept. The cursor is
  /// untouched. A click on another menu does nothing.
  CreativeStow {
    /// The item stowed.
    item: ItemId,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
