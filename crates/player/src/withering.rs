//! Withering: the timed harm of a wither skeleton's blow (four-creatures
//! spec 8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a withering lasts, 10 seconds. Each blow renews it to this
/// (four-creatures spec 8.3).
const WITHER_TICKS: u32 = 200;

/// Ticks between the points of a withering, 2 seconds (four-creatures
/// spec 8.3).
const WITHER_PERIOD: u32 = 40;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The withering on one player: the ticks it has left (four-creatures
/// spec 8.3).
///
/// Withering takes 1 point every `WITHER_PERIOD` ticks, so 5 points in
/// all when it is not renewed. Unlike poison, it can kill: `tick` reports
/// its last point too, and the caller applies it without a floor. The
/// state is runtime only: it is not saved, so a reloaded player is not
/// withered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Withering {
  /// Ticks left, 0 when the player is not withered.
  remaining: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Withering {
  /// Starts the withering, or renews it to the full `WITHER_TICKS`.
  pub fn renew(&mut self) {
    self.remaining = WITHER_TICKS;
  }

  /// Whether the withering still runs.
  pub fn is_active(&self) -> bool {
    self.remaining > 0
  }

  /// Ends the withering at once, as a totem or a respawn ends the effects.
  pub fn clear(&mut self) {
    self.remaining = 0;
  }

  /// Advances the withering by one tick and returns the points it takes
  /// now: 1 on each period, and 0 otherwise. The first point falls
  /// `WITHER_PERIOD` ticks after the blow, the last at the end.
  pub fn tick(&mut self) -> f32 {
    if self.remaining == 0 {
      return 0.0;
    }
    self.remaining -= 1;
    if self.remaining.is_multiple_of(WITHER_PERIOD) {
      1.0
    } else {
      0.0
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The ticks, counted from 1, on which `w` takes a point over `ticks`.
  fn point_ticks(w: &mut Withering, ticks: u32) -> Vec<u32> {
    (1..=ticks).filter(|_| w.tick() > 0.0).collect()
  }

  #[test]
  fn four_creatures_a_blow_takes_five_points_in_200_ticks() {
    let mut w = Withering::default();
    w.renew();
    let points = point_ticks(&mut w, 200);
    assert_eq!(points, vec![40, 80, 120, 160, 200], "one point per 2 s");
    assert!(!w.is_active(), "the withering ends after 200 ticks");
  }

  #[test]
  fn four_creatures_an_idle_withering_takes_nothing() {
    let mut w = Withering::default();
    assert!(!w.is_active());
    assert_eq!(point_ticks(&mut w, 300), Vec::<u32>::new());
  }

  #[test]
  fn four_creatures_a_renewed_withering_runs_its_full_200_ticks_again() {
    let mut w = Withering::default();
    w.renew();
    assert_eq!(point_ticks(&mut w, 100), vec![40, 80]);
    w.renew();
    let again = point_ticks(&mut w, 200);
    assert_eq!(again.len(), 5, "five points after the renewal");
    assert_eq!(again.first(), Some(&40));
  }

  #[test]
  fn four_creatures_clear_ends_the_withering_at_once() {
    let mut w = Withering::default();
    w.renew();
    w.clear();
    assert!(!w.is_active());
    assert_eq!(w.tick(), 0.0, "no point after the clear");
  }
}
