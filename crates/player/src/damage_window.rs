//! DamageWindow: invulnerability after a hit (Spec 10.2.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks of invulnerability a hit opens (L4666).
const INVULNERABLE_TICKS: i32 = 20;

/// Countdown above which a hit deals only its excess (L4666).
const PARTIAL_ABOVE: i32 = 10;

/// Ticks the hurt flash lasts after a hit (L4666).
const FLASH_TICKS: i32 = 10;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The invulnerability window and hurt flash of one victim.
///
/// Mobs and the player each hold one (Spec 10.2.2). The window is
/// driven by `admit` for each hit and by `tick` once per tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DamageWindow {
  /// Ticks of invulnerability left.
  pub invul_ticks: i32,
  /// The amount of the hit that last opened or raised the window.
  pub last_hurt: f32,
  /// Ticks of the hurt flash left.
  pub hurt_flash: i32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DamageWindow {
  /// Admits a hit of `amount` and returns the damage it deals.
  ///
  /// Returns None when the hit deals nothing. While more than 10 ticks
  /// of the window remain, a hit deals only the excess over the last
  /// hit, and a weaker or equal hit deals nothing; that partial hit
  /// does not restart the window. At 10 ticks or fewer, and for a
  /// `bypass` type, the hit applies in full and restarts the window.
  /// A negative amount counts as 0 (Spec 10.2.1 step 3).
  ///
  /// APPROX: the first sentence of Spec 10.2.2 says nothing gets
  /// through for the first 10 ticks, which contradicts its detailed
  /// rule. The detailed rule is used. A bypass hit restarting the
  /// window is inferred from "skip it" (Spec 10.2.2).
  ///
  /// # Panics
  ///
  /// When `amount` is NaN.
  pub fn admit(&mut self, amount: f32, bypass: bool) -> Option<f32> {
    assert!(!amount.is_nan(), "DamageWindow::admit got a NaN amount");
    let amount = amount.max(0.0);
    if !bypass && self.invul_ticks > PARTIAL_ABOVE {
      if amount <= self.last_hurt {
        return None;
      }
      let dealt = amount - self.last_hurt;
      self.last_hurt = amount;
      self.hurt_flash = FLASH_TICKS;
      return Some(dealt);
    }
    self.last_hurt = amount;
    self.invul_ticks = INVULNERABLE_TICKS;
    self.hurt_flash = FLASH_TICKS;
    Some(amount)
  }

  /// Counts the window and the hurt flash down by one tick.
  pub fn tick(&mut self) {
    if self.invul_ticks > 0 {
      self.invul_ticks -= 1;
    }
    if self.hurt_flash > 0 {
      self.hurt_flash -= 1;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_10_2_2_full_hit_opens_a_20_tick_window() {
    let mut w = DamageWindow::default();
    assert_eq!(w.admit(4.0, false), Some(4.0));
    assert_eq!(w.invul_ticks, 20);
    assert_eq!(w.last_hurt, 4.0);
    assert_eq!(w.hurt_flash, 10);
  }

  #[test]
  fn spec_10_2_2_partial_hit_deals_only_the_excess() {
    let mut w = DamageWindow::default();
    w.admit(4.0, false);
    w.tick();
    assert_eq!(w.admit(6.0, false), Some(2.0));
    assert_eq!(w.admit(5.0, false), None);
    assert_eq!(w.admit(6.0, false), None);
    assert_eq!(w.invul_ticks, 19);
  }

  #[test]
  fn spec_10_2_2_hit_applies_in_full_at_10_ticks_or_fewer() {
    let mut w = DamageWindow::default();
    w.admit(4.0, false);
    for _ in 0..10 {
      w.tick();
    }
    assert_eq!(w.invul_ticks, 10);
    assert_eq!(w.admit(3.0, false), Some(3.0));
    assert_eq!(w.invul_ticks, 20);
    assert_eq!(w.last_hurt, 3.0);
  }

  #[test]
  fn spec_10_2_2_bypass_hit_applies_in_full() {
    let mut w = DamageWindow::default();
    w.admit(4.0, false);
    assert_eq!(w.admit(1.0, true), Some(1.0));
    assert_eq!(w.invul_ticks, 20);
  }

  #[test]
  fn spec_10_2_2_hurt_flash_lasts_10_ticks() {
    let mut w = DamageWindow::default();
    w.admit(4.0, false);
    for _ in 0..9 {
      w.tick();
    }
    assert_eq!(w.hurt_flash, 1);
    w.tick();
    w.tick();
    assert_eq!(w.hurt_flash, 0);
  }

  #[test]
  fn spec_10_2_1_negative_amount_counts_as_zero() {
    let mut w = DamageWindow::default();
    assert_eq!(w.admit(-2.0, false), Some(0.0));
  }

  /// Spec 10.2.2 cadence. The window is 20 ticks long. For its first 10
  /// ticks a hit of the same or a lower size deals nothing. In its last
  /// 10 ticks a hit lands in full and restarts the window, so a constant
  /// source lands once every 10 ticks.
  #[test]
  fn spec_10_2_2_constant_source_lands_every_10_ticks() {
    let mut w = DamageWindow::default();
    assert_eq!(w.admit(4.0, false), Some(4.0));
    let mut landed: Vec<u32> = Vec::new();
    for t in 1..=30_u32 {
      w.tick();
      if w.admit(4.0, false) == Some(4.0) {
        landed.push(t);
      }
    }
    assert_eq!(landed, vec![10, 20, 30]);
  }
}
