//! DebugOption: the tickable rows of the Debug window (R545).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The table of the window: for each option, in the order of the
/// variants, its key in the options file and its label (R545). A later
/// option is one variant and one row here, and a count in `ALL`.
const ROWS: [(&str, &str); 5] = [
  ("target_readout", "Target readout"),
  ("state_information", "State information"),
  ("coordinates", "Coordinates"),
  ("creature_health", "Creature health"),
  ("classic_overlay", "Classic overlay"),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One option of the Debug window (R545).
///
/// The owner asked for a window where each piece of debug information
/// is ticked on or off. The variants are in the order of the rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DebugOption {
  /// The master switch of the target readout at the top centre.
  TargetReadout,
  /// The block state as `key=value` pairs in the readout.
  StateInformation,
  /// The cell of a block and the position of a creature in the readout.
  Coordinates,
  /// The health of a creature in the readout.
  CreatureHealth,
  /// The F3 overlay of the earlier versions (Spec 12.11.1).
  ClassicOverlay,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DebugOption {
  /// Every option, in the order of the rows of the window.
  pub const ALL: [DebugOption; 5] = [
    DebugOption::TargetReadout,
    DebugOption::StateInformation,
    DebugOption::Coordinates,
    DebugOption::CreatureHealth,
    DebugOption::ClassicOverlay,
  ];

  /// The position of the option among the rows.
  pub fn index(self) -> usize {
    self as usize
  }

  /// The name of the option in the options file, after `debug_`.
  pub fn key(self) -> &'static str {
    ROWS[self.index()].0
  }

  /// The label of the row of the window.
  pub fn label(self) -> &'static str {
    ROWS[self.index()].1
  }

  /// The option whose file key is `key`, or `None` for an unknown key.
  pub fn from_key(key: &str) -> Option<DebugOption> {
    DebugOption::ALL.into_iter().find(|o| o.key() == key)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r545_the_table_lists_the_options_in_the_order_of_the_variants() {
    assert_eq!(ROWS.len(), DebugOption::ALL.len());
    for (i, option) in DebugOption::ALL.into_iter().enumerate() {
      assert_eq!(option.index(), i, "{option:?} is out of order");
    }
  }

  #[test]
  fn r545_every_key_and_label_is_unique_and_found_again() {
    for option in DebugOption::ALL {
      assert_eq!(DebugOption::from_key(option.key()), Some(option));
      for other in DebugOption::ALL {
        if other != option {
          assert_ne!(other.key(), option.key());
          assert_ne!(other.label(), option.label());
        }
      }
    }
    assert_eq!(DebugOption::from_key("nonsense"), None);
  }

  #[test]
  fn r545_the_labels_are_the_owner_words() {
    let labels: Vec<&str> =
      DebugOption::ALL.iter().map(|o| o.label()).collect();
    assert_eq!(
      labels,
      [
        "Target readout",
        "State information",
        "Coordinates",
        "Creature health",
        "Classic overlay"
      ]
    );
  }
}
