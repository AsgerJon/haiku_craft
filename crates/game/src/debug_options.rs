//! DebugOptions: which debug information is shown (R545).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::debug_option::DebugOption;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ticks of the Debug window, one per `DebugOption` (R545).
///
/// Every option is off by default. The settings file keeps each tick as
/// a `debug_<key>` line, and a file without the lines loads with the
/// options off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DebugOptions {
  /// Whether each option is ticked, in the order of `DebugOption::ALL`.
  on: [bool; DebugOption::ALL.len()],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DebugOptions {
  /// Whether `option` is ticked.
  pub fn get(&self, option: DebugOption) -> bool {
    self.on[option.index()]
  }

  /// Ticks or unticks `option`.
  pub fn set(&mut self, option: DebugOption, on: bool) {
    self.on[option.index()] = on;
  }

  /// Flips `option`.
  pub fn toggle(&mut self, option: DebugOption) {
    self.on[option.index()] = !self.on[option.index()];
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r545_every_option_is_off_by_default() {
    let options = DebugOptions::default();
    for option in DebugOption::ALL {
      assert!(!options.get(option), "{option:?} starts off");
    }
  }

  #[test]
  fn r545_an_option_ticks_and_unticks_alone() {
    let mut options = DebugOptions::default();
    options.toggle(DebugOption::Coordinates);
    assert!(options.get(DebugOption::Coordinates));
    assert!(!options.get(DebugOption::StateInformation));
    options.set(DebugOption::Coordinates, false);
    assert_eq!(options, DebugOptions::default());
  }
}
