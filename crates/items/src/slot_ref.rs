//! SlotRef: the address of one slot in a menu.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One slot of an open menu (Spec 12.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlotRef {
  /// A `PlayerInventory` slot: 0 to 35 in every menu, 36 to 40 (armor,
  /// off-hand) in the inventory menu only.
  Player(usize),
  /// A crafting grid cell, row-major from the top left.
  Grid(usize),
  /// The crafting output; take only.
  GridResult,
  /// The stonecutter input: one item whose conversions are offered.
  StonecutterInput,
  /// The stonecutter output: one use of the chosen conversion; take
  /// only (Spec 7.3, L5531).
  StonecutterOutput,
  /// A chest slot.
  Container {
    /// Index into `Menu::targets`; 0 is the top chest.
    target: usize,
    /// Slot of that chest, 0 to 26.
    index: usize,
  },
  /// The furnace input slot.
  FurnaceInput,
  /// The furnace fuel slot; fuel items only.
  FurnaceFuel,
  /// The furnace output slot; take only.
  FurnaceOutput,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
