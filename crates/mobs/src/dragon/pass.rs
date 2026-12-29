//! Pass: one pass of the dragon at him (docs/dragon_design.md, 6.5 and 6.6;
//! R645).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::flight_leg::FlightLeg;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What is known of the pass that is on its way: from her choice of a way in
/// until she is behind him.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pass {
  /// The side from which she comes (`Approach::side`).
  pub(crate) side: f64,
  /// The ticks that its line will have.
  pub(crate) line: u32,
  /// How far beside him it goes, 0 but for one who practises.
  pub(crate) aside: f64,
  /// The climb behind the line, once that is fixed.
  pub(crate) climb: Option<FlightLeg>,
  /// The least distance of her heart from his body since the line is fixed.
  pub(crate) least: f64,
  /// Whether her heart has shut, since an arrow struck it: one arrow, one
  /// pass.
  pub(crate) shut: bool,
  /// Whether a tired arm has met her heart: she does no more than brush him,
  /// however straight she comes.
  pub(crate) tired: bool,
  /// Whether an arrow struck her in the very tick of the hit: she passes
  /// through him and does nothing.
  pub(crate) spares: bool,
  /// Whether it has been told what she did to him.
  pub(crate) told: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Pass {
  /// A pass from `side` whose line will have `line` ticks and goes by
  /// `aside` blocks beside him.
  pub(crate) fn new(side: f64, line: u32, aside: f64) -> Pass {
    Pass {
      side,
      line,
      aside,
      climb: None,
      least: f64::INFINITY,
      shut: false,
      tired: false,
      spares: false,
      told: false,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
