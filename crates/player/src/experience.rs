//! Experience: levels, progress, and total points (Spec 9.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::experience_error::ExperienceError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// First level of the middle cost band (L4068).
const MID_START: u32 = 15;

/// First level of the top cost band (L4068).
const TOP_START: u32 = 30;

/// Points for level 0 in the first band, 7 plus 2 per level (L4068).
const LOW_BASE: u64 = 7;

/// Points added per level in the first band (L4068).
const LOW_STEP: u64 = 2;

/// Points for level 15 in the middle band, 37 plus 5 per level (L4068).
const MID_BASE: u64 = 37;

/// Points added per level in the middle band (L4068).
const MID_STEP: u64 = 5;

/// Points for level 30 in the top band, 112 plus 9 per level (L4068).
const TOP_BASE: u64 = 112;

/// Points added per level in the top band (L4068).
const TOP_STEP: u64 = 9;

/// Cap on the total points earned, the largest i32 (L4066, architecture
/// 4.8).
const TOTAL_CAP: u32 = 2_147_483_647;

/// The highest level a gain reaches, the largest i32 as for the total.
/// APPROX (R572): the spec names no highest level.
const LEVEL_CAP: u32 = 2_147_483_647;

/// Points dropped on death per level (L4090).
const DEATH_POINTS_PER_LEVEL: u32 = 7;

/// Largest points dropped on death (L4090).
const DEATH_POINTS_CAP: u32 = 100;

/// Slack below 1 that still counts as a full unit of progress. Progress
/// is stored as f32, so a sum that should be exactly 1 can land a few
/// ulps short and must not hold back the level-up (Spec 9.7.1). Our
/// own tunable, R91.
const PROGRESS_SLACK: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The player's experience: level, progress, and total points.
///
/// Progress is the fraction 0 to 1 toward the next level (Spec 9.7.1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Experience {
  /// The current level, from 0.
  pub level: u32,
  /// Fraction 0 to 1 toward the next level.
  pub progress: f32,
  /// Total points earned, capped at the largest i32.
  pub total: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Experience {
  /// Points needed to go from `level` to `level + 1` (Spec 9.7.1).
  ///
  /// Saturates at `u32::MAX`, which no reachable level gets to.
  pub fn needed(level: u32) -> u32 {
    let l = u64::from(level);
    let n = if level < MID_START {
      LOW_BASE + LOW_STEP * l
    } else if level < TOP_START {
      MID_BASE + MID_STEP * (l - u64::from(MID_START))
    } else {
      TOP_BASE + TOP_STEP * (l - u64::from(TOP_START))
    };
    u32::try_from(n.min(u64::from(u32::MAX)))
      .expect("clamped to the u32 range")
  }

  /// Adds `p` points to the total and to the progress (Spec 9.7.1).
  ///
  /// Each full unit of progress raises the level by one, and the
  /// leftover progress is rescaled to the new level's requirement. At
  /// `LEVEL_CAP` the level stays, with its progress full (R572).
  pub fn add_points(&mut self, p: u32) {
    self.total = self.total.saturating_add(p).min(TOTAL_CAP);
    let mut frac = f64::from(self.progress)
      + f64::from(p) / f64::from(Self::needed(self.level));
    while frac >= 1.0 - PROGRESS_SLACK && self.level < LEVEL_CAP {
      let old = f64::from(Self::needed(self.level));
      self.level += 1;
      let new = f64::from(Self::needed(self.level));
      frac = ((frac - 1.0) * old / new).max(0.0);
    }
    self.progress = frac.min(1.0) as f32;
  }

  /// Adds `n` levels, which may be negative (Spec 9.7.1).
  ///
  /// A level that would go below 0 becomes 0, and progress and total
  /// points are cleared with it. A gain stops at `LEVEL_CAP` (R572).
  pub fn add_levels(&mut self, n: i32) {
    let next = i64::from(self.level) + i64::from(n);
    if next < 0 {
      self.level = 0;
      self.progress = 0.0;
      self.total = 0;
    } else {
      let capped = next.min(i64::from(LEVEL_CAP));
      self.level = u32::try_from(capped).expect("a capped level fits u32");
    }
  }

  /// Sets the points toward the next level (Spec 9.7.5).
  ///
  /// The total is left as it is. Progress becomes `p / needed`, so a
  /// value equal to the requirement reads 1.0 until the next gain.
  ///
  /// # Errors
  ///
  /// When `p` is above `needed(level)`.
  pub fn set_points(&mut self, p: u32) -> Result<(), ExperienceError> {
    let max = Self::needed(self.level);
    if p > max {
      return Err(ExperienceError::PointsExceedLevel { max });
    }
    self.progress = p as f32 / max as f32;
    Ok(())
  }

  /// Points dropped on death: the lesser of 7 per level and 100
  /// (Spec 9.7.4).
  pub fn death_drop(&self) -> u32 {
    self
      .level
      .saturating_mul(DEATH_POINTS_PER_LEVEL)
      .min(DEATH_POINTS_CAP)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Tolerance for float comparisons in these tests. Our own value,
  /// R91.
  const EPS: f32 = 1e-5;

  #[test]
  fn spec_9_7_1_level_1_takes_7_points() {
    assert_eq!(Experience::needed(0), 7);
    let mut e = Experience::default();
    e.add_points(7);
    assert_eq!(e.level, 1);
    assert!(e.progress.abs() < EPS);
  }

  #[test]
  fn spec_9_7_1_level_10_to_11_needs_27_points() {
    assert_eq!(Experience::needed(10), 27);
  }

  #[test]
  fn spec_9_7_1_level_15_takes_315_cumulative_points() {
    let sum: u32 = (0..15).map(Experience::needed).sum();
    assert_eq!(sum, 315);
  }

  #[test]
  fn spec_9_7_1_level_30_takes_1395_cumulative_points() {
    let sum: u32 = (0..30).map(Experience::needed).sum();
    assert_eq!(sum, 1395);
  }

  #[test]
  fn spec_9_7_1_leftover_progress_is_rescaled() {
    let mut e = Experience::default();
    e.add_points(8);
    assert_eq!(e.level, 1);
    assert!((e.progress - 1.0 / 9.0).abs() < EPS);
  }

  #[test]
  fn spec_9_7_1_add_levels_clamps_at_zero_and_clears() {
    let mut e = Experience {
      level: 3,
      progress: 0.5,
      total: 50,
    };
    e.add_levels(-1);
    assert_eq!(e.level, 2);
    assert!((e.progress - 0.5).abs() < EPS);
    assert_eq!(e.total, 50);
    e.add_levels(-9);
    assert_eq!(e.level, 0);
    assert_eq!(e.progress, 0.0);
    assert_eq!(e.total, 0);
  }

  #[test]
  fn spec_9_7_5_set_points_refuses_above_the_level() {
    let mut e = Experience::default();
    assert_eq!(e.set_points(3), Ok(()));
    assert!((e.progress - 3.0 / 7.0).abs() < EPS);
    assert_eq!(
      e.set_points(8),
      Err(ExperienceError::PointsExceedLevel { max: 7 })
    );
  }

  #[test]
  fn spec_9_7_4_death_drop_is_7_per_level_up_to_100() {
    let at = |level: u32| Experience {
      level,
      progress: 0.0,
      total: 0,
    };
    assert_eq!(at(0).death_drop(), 0);
    assert_eq!(at(5).death_drop(), 35);
    assert_eq!(at(20).death_drop(), 100);
  }

  #[test]
  fn r572_levels_stop_at_the_cap() {
    // The xp command adds any i32. The third gain panicked before R572.
    let mut e = Experience::default();
    for _ in 0..3 {
      e.add_levels(i32::MAX);
    }
    assert_eq!(e.level, LEVEL_CAP);
    e.add_levels(-1);
    assert_eq!(e.level, LEVEL_CAP - 1);
  }

  #[test]
  fn r572_points_at_the_highest_level_fill_the_bar_and_stop() {
    // The level of a save may be any u32. At its largest one more level
    // panicked before R572.
    for level in [LEVEL_CAP, u32::MAX] {
      let mut e = Experience {
        level,
        progress: 1.0,
        total: 0,
      };
      e.add_points(u32::MAX);
      assert_eq!(e.level, level);
      assert_eq!(e.progress, 1.0);
      assert_eq!(e.total, TOTAL_CAP);
    }
  }

  #[test]
  fn spec_9_7_1_total_is_capped_at_the_largest_i32() {
    let mut e = Experience::default();
    e.add_points(u32::MAX);
    assert_eq!(e.total, 2_147_483_647);
    assert!(e.progress >= 0.0 && e.progress < 1.0);
  }
}
