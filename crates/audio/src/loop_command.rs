//! One change to an ambient loop on the output (architecture R387).
//!
//! `AmbientTrack` decides the changes each tick, and `DeviceOutput`
//! applies them to the rodio players. Keeping the decision apart from
//! the device lets its tests run without a sound device.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One change to the ambient loops on the output (R387).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum LoopCommand {
  /// Starts the loop `Sound` from its first sample. The loop is silent
  /// until its gain is set, and the same tick's `Gain` sets it.
  Start(Sound),
  /// Sets the gain of a playing loop, from 0 to 1.
  Gain {
    /// The loop whose gain is set.
    sound: Sound,
    /// The new gain, from 0 to 1.
    gain: f32,
  },
  /// Stops a playing loop, which has faded out to a gain of 0.
  Stop(Sound),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
