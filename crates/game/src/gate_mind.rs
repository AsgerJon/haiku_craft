//! GateMind: what a wing gate is told in a tick (R632).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the place of a wing gate tells it in a tick: the rule for when it
/// opens (APPROX, R632).
///
/// A gate aboard an End ship gets it from the look of the ship
/// (`Session::ship_gates`). A gate elsewhere may be `Awake` for ever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GateMind {
  /// It sleeps: shut, its lines dull, and nothing opens it. One that is open
  /// shuts first, as soon as nobody is in it.
  Asleep,
  /// It stays what it is: an awake gate goes on as `Awake`, and one that
  /// sleeps as `Asleep`.
  Unchanged,
  /// It wakes: its light has run for so many ticks of `GATE_LIGHT_TICKS`. It
  /// stays shut meanwhile.
  Waking(u32),
  /// It is awake and opens by itself, whoever is near.
  Parting,
  /// It is awake, and opens for whoever comes near.
  Awake,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
