//! MiningState: progress on a block (Spec 4.1.1, 6.2.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MiningSpeed;
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Divides progress when the held tool is correct (L1444).
const CORRECT_DIVISOR: f32 = 30.0;

/// Divides progress when the held tool is not correct (L1444).
const WRONG_DIVISOR: f32 = 100.0;

/// Speed gained per haste level, 20 percent (L1446). Each level counts
/// as one, so amplifier 0 is level 1.
const HASTE_STEP: f32 = 0.2;

/// Speed factor per mining fatigue level, a power of 0.3 (L1446).
const FATIGUE_BASE: f32 = 0.3;

/// Speed divisor while the eyes are under water (L1446).
const SUBMERGED_DIVISOR: f32 = 5.0;

/// Speed divisor while airborne (L1446).
const AIRBORNE_DIVISOR: f32 = 5.0;

/// Number of crack stages drawn, 0 to 9 (architecture 3.6).
const CRACK_STAGE_COUNT: f32 = 10.0;

/// Highest crack stage (architecture 3.6).
const CRACK_STAGE_LAST: f32 = 9.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block being mined by the player (Spec 4.1.1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiningState {
  /// The block being mined.
  pub pos: BlockPos,
  /// The face the player struck.
  pub face: Direction,
  /// Accumulated progress; the block breaks at 1.0.
  pub progress: f32,
  /// Ticks spent mining so far.
  pub ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MiningState {
  /// A new mining of `pos` through `face`, with no progress yet.
  pub(crate) fn new(pos: BlockPos, face: Direction) -> MiningState {
    MiningState {
      pos,
      face,
      progress: 0.0,
      ticks: 0,
    }
  }

  /// The destroy stage to draw, from 0 to 9.
  pub fn crack_stage(&self) -> u8 {
    let stage = (self.progress * CRACK_STAGE_COUNT).floor();
    stage.clamp(0.0, CRACK_STAGE_LAST) as u8
  }

  /// Adds one tick of `rate` progress; true once the block breaks.
  ///
  /// Progress may pass 1.0 in the tick that breaks the block.
  ///
  /// # Panics
  ///
  /// When the tick count would overflow `u32`.
  pub(crate) fn advance(&mut self, rate: f32) -> bool {
    self.progress += rate;
    self.ticks = self
      .ticks
      .checked_add(1)
      .expect("a mining tick count fits in u32");
    self.progress >= 1.0
  }

  /// The progress one tick adds to breaking a block (Spec 4.1.1).
  ///
  /// `speed` is the tool's mining speed from `Content::mining_speed`
  /// (Spec 6.2.3). `hardness` is the block's hardness. `haste` and
  /// `fatigue` count effect levels, where amplifier 0 is level 1.
  /// `submerged` and `airborne` are the body states. Returns `None`
  /// for hardness below 0, which no normal means break, and infinity
  /// for hardness 0, which breaks in one tick.
  ///
  /// APPROX: the spec gives the haste, fatigue, submerged and airborne
  /// constants but infers their use (L1818). The submerged exception
  /// for suitable gear is absent because enchantments are deferred
  /// (architecture R6).
  ///
  /// # Panics
  ///
  /// When `fatigue` exceeds the range of `i32`.
  pub(crate) fn tick_rate(
    speed: MiningSpeed,
    hardness: f32,
    haste: u32,
    fatigue: u32,
    submerged: bool,
    airborne: bool,
  ) -> Option<f32> {
    if hardness < 0.0 {
      return None;
    }
    if hardness == 0.0 {
      return Some(f32::INFINITY);
    }
    let mut effective = speed.speed * (1.0 + HASTE_STEP * haste as f32);
    let exponent =
      i32::try_from(fatigue).expect("mining fatigue levels fit in i32");
    effective *= FATIGUE_BASE.powi(exponent);
    if submerged {
      effective /= SUBMERGED_DIVISOR;
    }
    if airborne {
      effective /= AIRBORNE_DIVISOR;
    }
    let divisor = if speed.correct {
      CORRECT_DIVISOR
    } else {
      WRONG_DIVISOR
    };
    Some(effective / hardness / divisor)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn bare_hand() -> MiningSpeed {
    MiningSpeed {
      speed: 1.0,
      correct: false,
    }
  }

  fn origin() -> BlockPos {
    BlockPos { x: 0, y: 0, z: 0 }
  }

  #[test]
  fn crack_stage_runs_from_zero_to_nine() {
    let mut m = MiningState::new(origin(), Direction::Up);
    assert_eq!(m.crack_stage(), 0);
    m.progress = 0.55;
    assert_eq!(m.crack_stage(), 5);
    m.progress = 1.0;
    assert_eq!(m.crack_stage(), 9);
  }

  #[test]
  fn hardness_minus_one_cannot_be_mined() {
    let rate = MiningState::tick_rate(bare_hand(), -1.0, 0, 0, false, false);
    assert_eq!(rate, None);
  }

  #[test]
  fn hardness_zero_breaks_in_one_tick() {
    let rate = MiningState::tick_rate(bare_hand(), 0.0, 0, 0, false, false);
    let mut m = MiningState::new(origin(), Direction::Up);
    let rate = rate.expect("hardness 0 is minable");
    assert!(m.advance(rate));
  }

  #[test]
  fn wrong_tool_divides_by_one_hundred() {
    let rate = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, false, false);
    let rate = rate.expect("hardness 1 is minable");
    assert!((rate - 0.01).abs() < 1e-6);
  }

  #[test]
  fn correct_tool_divides_by_thirty() {
    let speed = MiningSpeed {
      speed: 6.0,
      correct: true,
    };
    let rate = MiningState::tick_rate(speed, 3.0, 0, 0, false, false);
    let rate = rate.expect("hardness 3 is minable");
    assert!((rate - 6.0 / 3.0 / 30.0).abs() < 1e-6);
  }

  #[test]
  fn airborne_and_submerged_each_divide_by_five() {
    let base = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, false, false);
    let both = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, true, true);
    let base = base.expect("minable");
    let both = both.expect("minable");
    assert!((both - base / 25.0).abs() < 1e-6);
  }
}
