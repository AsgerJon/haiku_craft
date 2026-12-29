//! VoiceDesk: what holds for every voice at once (architecture R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the game sets for every voice at once and each one reads on the
/// audio thread: the share of its loudness, and whether it is held.
#[derive(Debug)]
pub(crate) struct VoiceDesk {
  /// The bits of the share, from 0 to 1.
  share: AtomicU32,
  /// Whether the voices wait where they are.
  held: AtomicBool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VoiceDesk {
  /// A desk at which every voice plays at its full loudness.
  pub(crate) fn new() -> VoiceDesk {
    VoiceDesk {
      share: AtomicU32::new(1.0_f32.to_bits()),
      held: AtomicBool::new(false),
    }
  }

  /// Sets the share of its loudness that every voice has, held to 0 to 1.
  pub(crate) fn set_share(&self, share: f32) {
    let bits = share.clamp(0.0, 1.0).to_bits();
    self.share.store(bits, Ordering::Relaxed);
  }

  /// The share of its loudness that every voice has.
  pub(crate) fn share(&self) -> f32 {
    f32::from_bits(self.share.load(Ordering::Relaxed))
  }

  /// Has every voice wait where it is, or go on.
  pub(crate) fn hold(&self, held: bool) {
    self.held.store(held, Ordering::Relaxed);
  }

  /// Whether the voices wait.
  pub(crate) fn is_held(&self) -> bool {
    self.held.load(Ordering::Relaxed)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r608_a_desk_begins_at_the_full_share_and_keeps_it_from_0_to_1() {
    let desk = VoiceDesk::new();
    assert_eq!((desk.share(), desk.is_held()), (1.0, false));
    for (set, wanted) in [(0.25, 0.25), (3.0, 1.0), (-1.0, 0.0)] {
      desk.set_share(set);
      assert_eq!(desk.share(), wanted);
    }
    desk.hold(true);
    assert!(desk.is_held());
    desk.hold(false);
    assert!(!desk.is_held());
  }
}
