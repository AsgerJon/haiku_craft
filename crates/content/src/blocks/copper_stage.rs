//! CopperStage: the four weathering stages of copper (Spec 4.4.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A weathering stage of the copper family (L1718).
///
/// Waxed forms are the `Waxed` flag of each kind, not stages (R421).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CopperStage {
  /// Plain copper, the first stage (L1718).
  Unaffected,
  /// Exposed, the second stage (L1718).
  Exposed,
  /// Weathered, the third stage (L1718).
  Weathered,
  /// Oxidized, the last stage (L1718).
  Oxidized,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CopperStage {
  /// Every member in declaration order.
  pub const ALL: [CopperStage; 4] = [
    CopperStage::Unaffected,
    CopperStage::Exposed,
    CopperStage::Weathered,
    CopperStage::Oxidized,
  ];

  /// The snake_case name used in block and item names.
  pub fn name(self) -> &'static str {
    match self {
      CopperStage::Unaffected => "unaffected",
      CopperStage::Exposed => "exposed",
      CopperStage::Weathered => "weathered",
      CopperStage::Oxidized => "oxidized",
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
