//! CrystalPose: a crystal of the towers as it is drawn
//! (docs/dragon_design.md, 7; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Tower, TowerStage, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks in which `CrystalPose::turn` goes round once (APPROX). The
/// inner of the two frames turns three times as fast, the outer one twice as
/// fast the other way: once in 160 and once in 240 ticks.
const TURN: f64 = 480.0;

/// How far it rises and sinks as it floats, in blocks, and in how many
/// ticks (APPROX). At its lowest it is just clear of the glass.
const SWAY: (f64, f64) = (0.15, 80.0);

/// Half of its height, by which its middle lies over the floor it has
/// struck.
const HALF: f64 = 2.0;

/// How far it leans on the floor, in degrees (APPROX).
const LEANS: f64 = 25.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One crystal at one moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrystalPose {
  /// Its middle.
  pub at: Vec3,
  /// How far it has turned about its own axis, in radians, 0 to a whole
  /// turn, once in 480 ticks. Its inner frame turns by three times this
  /// angle and its outer one by minus twice, so neither jumps when it
  /// begins anew.
  pub turn: f64,
  /// How far it leans from the upright, in radians, toward the south.
  pub lean: f64,
  /// How much of its time has run down, 0 to 1: its light goes over from
  /// violet into red by it.
  pub glow: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CrystalPose {
  /// The crystal of `tower`, or `None` when it has blown up. All of it
  /// follows from the clock of the tower and from `now`, the game time with
  /// the share of the running tick.
  ///
  /// `seat` is its middle while it floats: that of the 3 by 3 by 4 cells
  /// over the glass. `pit` is the middle of the top of the floor that it
  /// strikes. It turns over once as it falls.
  pub fn of(
    seat: Vec3,
    pit: Vec3,
    tower: &Tower,
    now: f64,
  ) -> Option<CrystalPose> {
    let turn = (now / TURN).fract() * TAU;
    if tower.stage == TowerStage::Whole {
      let (high, ticks) = SWAY;
      let up = 0.5 * high * (1.0 - (now / ticks * TAU).cos());
      return Some(CrystalPose {
        at: seat + Vec3::new(0.0, up, 0.0),
        turn,
        lean: 0.0,
        glow: 0.0,
      });
    }
    if tower.stage != TowerStage::Broken {
      return None;
    }
    let clock = f64::from(tower.clock) + now.fract();
    let lands = f64::from(Tower::LANDS);
    let lies = pit + Vec3::new(0.0, HALF, 0.0);
    // As anything that falls it is the faster the longer it falls.
    let fallen = (clock / lands).min(1.0).powi(2);
    let lean = if clock < lands {
      fallen * (TAU + LEANS.to_radians())
    } else {
      LEANS.to_radians()
    };
    let time = f64::from(Tower::BLAST) - lands;
    Some(CrystalPose {
      at: seat.lerp(lies, fallen),
      turn,
      lean,
      glow: ((clock - lands) / time).clamp(0.0, 1.0),
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The middle of a crystal over the glass in layer 315.
  const SEAT: Vec3 = Vec3::new(-63.5, 318.0, -63.5);

  /// The middle of the top of the floor in layer 203.
  const PIT: Vec3 = Vec3::new(-63.5, 204.0, -63.5);

  /// The crystal of a tower whose glass broke `clock` ticks before `now`.
  fn fallen(clock: u32, now: f64) -> CrystalPose {
    let tower = Tower {
      stage: TowerStage::Broken,
      clock,
      struck: 0,
    };
    CrystalPose::of(SEAT, PIT, &tower, now).expect("it is there")
  }

  #[test]
  fn r640_a_crystal_floats_over_its_glass() {
    let whole = Tower::default();
    for tick in 0..960 {
      let now = f64::from(tick) * 0.5;
      let pose = CrystalPose::of(SEAT, PIT, &whole, now).expect("it floats");
      let up = pose.at - SEAT;
      assert!((0.0..=0.15 + 1e-12).contains(&up.y), "{now}: {up:?}");
      assert_eq!((up.x, up.z, pose.lean, pose.glow), (0.0, 0.0, 0.0, 0.0));
      assert!((0.0..TAU).contains(&pose.turn), "{now}: {}", pose.turn);
    }
    let high = CrystalPose::of(SEAT, PIT, &whole, 40.0).expect("it floats");
    assert!((high.at.y - 318.15).abs() < 1e-12);
  }

  #[test]
  fn r640_a_crystal_falls_112_layers_in_76_ticks_and_ticks_for_224() {
    assert_eq!(fallen(0, 5.0).at, SEAT);
    // 112 (t / 76)^2 layers after t ticks.
    let half = fallen(38, 5.0);
    assert!((half.at.y - (318.0 - 28.0)).abs() < 1e-9, "{half:?}");
    let between = fallen(37, 5.5);
    let way = 112.0 * (37.5_f64 / 76.0).powi(2);
    assert!((between.at.y - (318.0 - way)).abs() < 1e-9, "{between:?}");
    let lies = Vec3::new(-63.5, 206.0, -63.5);
    for clock in [76, 77, 200, 299] {
      let pose = fallen(clock, 5.25);
      assert!((pose.at - lies).length() < 1e-9, "{clock}: {pose:?}");
      assert!((pose.lean.to_degrees() - 25.0).abs() < 1e-9);
      let share = (f64::from(clock) + 0.25 - 76.0) / 224.0;
      assert!((pose.glow - share).abs() < 1e-12, "{clock}: {pose:?}");
    }
    assert_eq!(fallen(75, 5.0).glow, 0.0, "it has not landed yet");
    // It comes down turned over once, and leaning as it then lies.
    let last = fallen(75, 5.999_999).lean - TAU;
    assert!((last.to_degrees() - 25.0).abs() < 1e-3, "{last}");
  }

  #[test]
  fn r640_no_crystal_is_left_after_the_blast() {
    let torn = Tower {
      stage: TowerStage::Torn,
      clock: 0,
      struck: 0,
    };
    for tower in [torn, Tower::DOWN] {
      assert_eq!(CrystalPose::of(SEAT, PIT, &tower, 7.0), None);
    }
  }
}
