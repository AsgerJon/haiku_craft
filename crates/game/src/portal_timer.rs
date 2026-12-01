//! PortalTimer: the player's time in a Nether Portal (Spec 1.3.4, R249).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks a non-creative player stands in a portal before travelling, 80
/// (Spec 1.3.4 (L149), L4215). The game rule that sets it is not built,
/// so this is its default.
pub(crate) const SURVIVAL_DELAY: u32 = 80;

/// Ticks a creative player waits: none (Spec 1.3.4 (L149), L4214).
pub(crate) const CREATIVE_DELAY: u32 = 0;

/// Portal time lost per tick outside a portal (Spec 1.3.4 (L150)).
const DECAY_PER_TICK: u32 = 4;

/// A player's portal cooldown after travelling, 10 ticks (Spec 1.3.4
/// (L151)).
const PLAYER_COOLDOWN: u32 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The portal time and cooldown of the player (Spec 1.3.4).
///
/// Neither is saved (APPROX, R249): a reload starts both at 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct PortalTimer {
  /// Ticks of portal time gathered.
  time: u32,
  /// Ticks before the player may travel again.
  cooldown: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PortalTimer {
  /// One tick, `inside` a portal or not, with the travel `delay`.
  /// Returns true when the player travels now.
  ///
  /// While the cooldown runs, standing in a portal holds it at full, so
  /// a player who arrives in a portal must step out before it can carry
  /// them back (APPROX, R249: the spec gives the cooldown, not when it
  /// runs down).
  pub(crate) fn tick(&mut self, inside: bool, delay: u32) -> bool {
    if !inside {
      self.time = self.time.saturating_sub(DECAY_PER_TICK);
      self.cooldown = self.cooldown.saturating_sub(1);
      return false;
    }
    if self.cooldown > 0 {
      self.cooldown = PLAYER_COOLDOWN;
      return false;
    }
    self.time += 1;
    self.time > delay
  }

  /// Starts the cooldown and clears the portal time after a dimension
  /// change (Spec 1.3.4 (L151)).
  pub(crate) fn arrived(&mut self) {
    self.time = 0;
    self.cooldown = PLAYER_COOLDOWN;
  }

  /// The share of the travel `delay` gathered, from 0 to 1 (R254). A
  /// delay of 0 is an instant trip, which shows nothing, so it gives 0.
  pub(crate) fn progress(&self, delay: u32) -> f32 {
    if delay == 0 {
      return 0.0;
    }
    (self.time as f32 / delay as f32).clamp(0.0, 1.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_3_4_a_survival_player_waits_80_ticks() {
    let mut t = PortalTimer::default();
    for _ in 0..SURVIVAL_DELAY {
      assert!(!t.tick(true, SURVIVAL_DELAY));
    }
    assert!(t.tick(true, SURVIVAL_DELAY));
  }

  #[test]
  fn spec_1_3_4_a_creative_player_travels_at_once() {
    let mut t = PortalTimer::default();
    assert!(t.tick(true, CREATIVE_DELAY));
  }

  #[test]
  fn spec_1_3_4_leaving_takes_off_4_ticks_a_tick() {
    let mut t = PortalTimer::default();
    for _ in 0..40 {
      t.tick(true, SURVIVAL_DELAY);
    }
    for _ in 0..5 {
      t.tick(false, SURVIVAL_DELAY);
    }
    // 40 - 20 = 20 left, so 60 more ticks inside reach 80.
    for _ in 0..60 {
      assert!(!t.tick(true, SURVIVAL_DELAY));
    }
    assert!(t.tick(true, SURVIVAL_DELAY));
  }

  #[test]
  fn r249_after_arriving_the_player_must_step_out_first() {
    let mut t = PortalTimer::default();
    t.arrived();
    for _ in 0..200 {
      assert!(!t.tick(true, CREATIVE_DELAY));
    }
    for _ in 0..PLAYER_COOLDOWN {
      t.tick(false, CREATIVE_DELAY);
    }
    assert!(t.tick(true, CREATIVE_DELAY));
  }

  #[test]
  fn r254_progress_is_the_share_of_the_delay_gathered() {
    let mut t = PortalTimer::default();
    assert_eq!(t.progress(SURVIVAL_DELAY), 0.0);
    for _ in 0..40 {
      t.tick(true, SURVIVAL_DELAY);
    }
    assert!((t.progress(SURVIVAL_DELAY) - 0.5).abs() < 1e-6);
    // Leaving takes 4 off the 40, so the overlay fades as the player steps
    // out.
    t.tick(false, SURVIVAL_DELAY);
    assert!(t.progress(SURVIVAL_DELAY) < 0.5);
    assert_eq!(t.progress(CREATIVE_DELAY), 0.0);
  }
}
