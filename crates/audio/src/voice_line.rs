//! VoiceLine: what the game and the audio thread tell each other about one
//! voice (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use crate::gains::Gains;
use crate::heard::Heard;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the game and the audio thread tell each other about one voice. The
/// game writes how it is heard and whether it is to end; the thread writes
/// that it is over.
///
/// Every value is an atomic of its own, so that nobody waits for anybody. A
/// reader may find some of them new and others old. He reads them again
/// after 1.5 ms and glides to them, so that is not heard.
#[derive(Debug)]
pub(crate) struct VoiceLine {
  /// The bits of `Gains::left`.
  left: AtomicU32,
  /// The bits of `Gains::right`.
  right: AtomicU32,
  /// The bits of `Heard::left_lag`.
  left_lag: AtomicU32,
  /// The bits of `Heard::clear`.
  clear: AtomicU32,
  /// Whether the voice is to fall silent and end.
  ending: AtomicBool,
  /// Whether it has ended.
  over: AtomicBool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VoiceLine {
  /// The line of a voice that begins as it is heard now.
  pub(crate) fn new(heard: Heard) -> VoiceLine {
    VoiceLine {
      left: bits(heard.gains.left),
      right: bits(heard.gains.right),
      left_lag: bits(heard.left_lag),
      clear: bits(heard.clear),
      ending: AtomicBool::new(false),
      over: AtomicBool::new(false),
    }
  }

  /// Sets how the voice is heard from now on, or that it is out of range.
  /// Then only its levels go.
  pub(crate) fn set(&self, heard: Option<Heard>) {
    let Some(heard) = heard else {
      put(&self.left, 0.0);
      put(&self.right, 0.0);
      return;
    };
    put(&self.left, heard.gains.left);
    put(&self.right, heard.gains.right);
    put(&self.left_lag, heard.left_lag);
    put(&self.clear, heard.clear);
  }

  /// How the voice is to be heard.
  pub(crate) fn heard(&self) -> Heard {
    Heard {
      gains: Gains {
        left: take(&self.left),
        right: take(&self.right),
      },
      left_lag: take(&self.left_lag),
      clear: take(&self.clear),
    }
  }

  /// Has the voice fall silent and end.
  pub(crate) fn end(&self) {
    self.ending.store(true, Ordering::Relaxed);
  }

  /// Whether the voice is to end.
  pub(crate) fn is_ending(&self) -> bool {
    self.ending.load(Ordering::Relaxed)
  }

  /// Tells that the voice has ended.
  pub(crate) fn finish(&self) {
    self.over.store(true, Ordering::Relaxed);
  }

  /// Whether the voice has ended.
  pub(crate) fn is_over(&self) -> bool {
    self.over.load(Ordering::Relaxed)
  }
}

/// An atomic that holds `value`.
pub(crate) fn bits(value: f32) -> AtomicU32 {
  AtomicU32::new(value.to_bits())
}

/// Writes `value` into `place`.
pub(crate) fn put(place: &AtomicU32, value: f32) {
  place.store(value.to_bits(), Ordering::Relaxed);
}

/// The value in `place`.
pub(crate) fn take(place: &AtomicU32) -> f32 {
  f32::from_bits(place.load(Ordering::Relaxed))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r608_a_line_gives_what_was_written_and_keeps_its_side_out_of_range() {
    let line = VoiceLine::new(Heard::OWN);
    assert_eq!(line.heard(), Heard::OWN);
    let left = Heard {
      gains: Gains {
        left: 0.75,
        right: 0.125,
      },
      left_lag: -20.0,
      clear: 0.5,
    };
    line.set(Some(left));
    assert_eq!(line.heard(), left);
    line.set(None);
    assert_eq!(line.heard(), left.scaled(0.0));
    assert!(!line.is_ending() && !line.is_over());
    line.end();
    assert!(line.is_ending() && !line.is_over());
    line.finish();
    assert!(line.is_over());
  }
}
