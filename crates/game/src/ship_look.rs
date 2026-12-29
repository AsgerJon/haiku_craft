//! ShipLook: what the cells of an End ship that change look like
//! (docs/end_ship_design.md, 4.1 and 7.11; R603).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The look of an End ship, which `Session::keep_look` gives to her lamps,
/// her doors, her sails and her gate.
///
/// A door that once opened stays open in every look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ShipLook {
  /// At her own pier: dark, the sails furled, the gate open.
  Asleep,
  /// So many ticks into the awakening.
  Waking(u32),
  /// Under way: lit, the sails down, the gate shut.
  Awake,
  /// At the quay: as asleep, and the master's cabin stands open.
  Docked,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ShipLook {
  /// Whether a cell that changes at `tick` of the awakening has changed.
  pub(crate) fn has_woken(self, tick: u32) -> bool {
    match self {
      ShipLook::Asleep | ShipLook::Docked => false,
      ShipLook::Waking(now) => tick <= now,
      ShipLook::Awake => true,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r603_a_waking_ship_has_woken_up_to_her_tick() {
    assert!(!ShipLook::Waking(39).has_woken(40));
    assert!(ShipLook::Waking(40).has_woken(40));
    assert!(ShipLook::Waking(41).has_woken(40));
    assert!(ShipLook::Awake.has_woken(520));
    assert!(!ShipLook::Asleep.has_woken(0));
    assert!(!ShipLook::Docked.has_woken(0));
  }
}
