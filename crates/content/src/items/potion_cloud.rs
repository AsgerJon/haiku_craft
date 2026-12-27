//! PotionCloud: the figures and rules of the lingering potion's area
//! effect cloud (potion spec, Forms, Lingering potion; R547).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cloud a lingering potion leaves, as constants and pure rules. The
/// cloud entity is `EffectCloud` of haiku_mobs (R548), which reads these.
#[derive(Clone, Copy, Debug)]
pub struct PotionCloud;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PotionCloud {
  /// The radius the cloud starts with, in blocks (6 wide).
  pub const START_RADIUS: f64 = 3.0;

  /// The height of the cloud, in blocks.
  pub const HEIGHT: f64 = 0.5;

  /// Ticks the cloud waits before its first use.
  pub const WAIT_TICKS: u32 = 10;

  /// Ticks the cloud lives after waiting (30 s).
  pub const LIFETIME_TICKS: u32 = 600;

  /// How much the radius shrinks each tick: 3 / 600 = 0.005 blocks.
  pub const SHRINK_PER_TICK: f64 =
    PotionCloud::START_RADIUS / PotionCloud::LIFETIME_TICKS as f64;

  /// How much the radius shrinks each time the cloud affects an entity.
  pub const SHRINK_PER_USE: f64 = 0.5;

  /// The cloud is removed when its radius falls below this.
  pub const MIN_RADIUS: f64 = 0.5;

  /// The cloud looks for entities every this many ticks.
  pub const CHECK_INTERVAL: u32 = 5;

  /// An entity can be affected again after this many ticks.
  pub const REAPPLY_TICKS: u32 = 20;

  /// The duration scale of each use (the form's 0.25).
  pub const USE_SCALE: f64 = 0.25;

  /// The strength of an instant effect in each use.
  pub const USE_INSTANT_STRENGTH: f64 = 0.5;

  /// The radius after `age` ticks past the wait and `uses` uses: the
  /// start radius less 0.005 a tick and 0.5 a use.
  ///
  /// APPROX: the spec gives the rates and not whether the wait counts, so
  /// the shrink counts from the end of the wait.
  pub fn radius(age: u32, uses: u32) -> f64 {
    PotionCloud::START_RADIUS
      - PotionCloud::SHRINK_PER_TICK * f64::from(age)
      - PotionCloud::SHRINK_PER_USE * f64::from(uses)
  }

  /// Whether the cloud is removed: its radius has fallen below 0.5, or
  /// its lifetime has run out.
  pub fn is_gone(age: u32, uses: u32) -> bool {
    age >= PotionCloud::LIFETIME_TICKS
      || PotionCloud::radius(age, uses) < PotionCloud::MIN_RADIUS
  }

  /// Whether an entity whose horizontal distance to the cloud's centre is
  /// `distance` lies within a cloud of `radius`.
  pub fn reaches(radius: f64, distance: f64) -> bool {
    distance <= radius
  }

  /// Whether the cloud checks for entities at `age` ticks past the wait:
  /// every `CHECK_INTERVAL` ticks.
  pub fn checks_at(age: u32) -> bool {
    age.is_multiple_of(PotionCloud::CHECK_INTERVAL)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r547_the_cloud_figures_are_the_spec_table() {
    assert_eq!(PotionCloud::START_RADIUS, 3.0);
    assert_eq!(PotionCloud::HEIGHT, 0.5);
    assert_eq!(PotionCloud::WAIT_TICKS, 10);
    assert_eq!(PotionCloud::LIFETIME_TICKS, 600);
    assert!((PotionCloud::SHRINK_PER_TICK - 0.005).abs() < 1e-12);
    assert_eq!(PotionCloud::SHRINK_PER_USE, 0.5);
    assert_eq!(PotionCloud::MIN_RADIUS, 0.5);
    assert_eq!(PotionCloud::CHECK_INTERVAL, 5);
    assert_eq!(PotionCloud::REAPPLY_TICKS, 20);
    assert_eq!(PotionCloud::USE_SCALE, 0.25);
    assert_eq!(PotionCloud::USE_INSTANT_STRENGTH, 0.5);
  }

  #[test]
  fn r547_the_radius_shrinks_with_time_and_with_each_use() {
    assert_eq!(PotionCloud::radius(0, 0), 3.0);
    assert!((PotionCloud::radius(100, 0) - 2.5).abs() < 1e-9);
    assert!((PotionCloud::radius(0, 2) - 2.0).abs() < 1e-9);
    assert!((PotionCloud::radius(100, 2) - 1.5).abs() < 1e-9);
  }

  #[test]
  fn r547_the_cloud_goes_below_half_a_block_or_at_the_end_of_its_life() {
    assert!(!PotionCloud::is_gone(0, 0));
    assert!(!PotionCloud::is_gone(0, 5), "radius 0.5 is not below 0.5");
    assert!(PotionCloud::is_gone(0, 6), "radius 0 is");
    assert!(!PotionCloud::is_gone(499, 0));
    assert!(PotionCloud::is_gone(501, 0), "radius under 0.5 at tick 501");
    assert!(PotionCloud::is_gone(600, 0));
  }

  #[test]
  fn r547_the_cloud_checks_every_five_ticks_inside_its_radius() {
    assert!(PotionCloud::checks_at(0));
    assert!(!PotionCloud::checks_at(3));
    assert!(PotionCloud::checks_at(5));
    assert!(PotionCloud::reaches(3.0, 3.0));
    assert!(!PotionCloud::reaches(3.0, 3.01));
  }
}
