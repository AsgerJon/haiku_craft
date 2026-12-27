//! ArrowFill: the fixed arrows a Dispenser holds from generation (R359).
//!
//! Generation cannot roll loot, and the arrows of a jungle temple's
//! dispenser are a fixed content, not a loot table (L1366, R359). The
//! session writes the stacks into the first slots of the dispenser once
//! its chunk is decorated (R572).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fixed arrows of a Dispenser placed by generation (R359).
///
/// A fill holds `picks` stacks of `count` arrows each, put in the first
/// `picks` slots. The numbers are APPROX where a spec range is given (the
/// jungle temple's 1 to 2 picks of 2 to 7 arrows, L1366), since a fixed
/// content takes one value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArrowFill {
  picks: u8,
  count: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArrowFill {
  /// A fill of `picks` stacks of `count` arrows each.
  ///
  /// # Panics
  ///
  /// When `picks` or `count` is 0.
  pub const fn new(picks: u8, count: u8) -> ArrowFill {
    assert!(picks > 0, "an arrow fill holds at least one stack");
    assert!(count > 0, "an arrow stack holds at least one arrow");
    ArrowFill { picks, count }
  }

  /// The number of stacks, in the first slots.
  pub const fn picks(self) -> u8 {
    self.picks
  }

  /// The number of arrows in each stack.
  pub const fn count(self) -> u8 {
    self.count
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::ArrowFill;

  #[test]
  fn r359_a_fill_holds_its_picks_and_count() {
    let fill = ArrowFill::new(2, 4);
    assert_eq!(fill.picks(), 2);
    assert_eq!(fill.count(), 4);
  }

  #[test]
  #[should_panic(expected = "at least one stack")]
  fn r359_a_fill_with_no_stack_is_refused() {
    ArrowFill::new(0, 4);
  }
}
