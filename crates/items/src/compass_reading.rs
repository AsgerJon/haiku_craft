//! CompassReading: what the needle of an Ender Compass shows its holder
//! (design 6.4; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{DimensionId, Vec3};

use crate::CompassTarget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Within this many cells of the door the needle stops and glows (design
/// 6.4). APPROX: the distance is the horizontal one, since the needle is
/// a bearing on the ground; the design says only "16 cells".
pub const ARRIVED_CELLS: f64 = 16.0;

/// The offset from a cell's corner to its centre.
const CELL_CENTRE: f64 = 0.5;

/// Half the angle of one of the eight sectors of the text, in radians.
const SECTOR_HALF: f64 = std::f64::consts::PI / 8.0;

/// The words of the eight sectors, from straight ahead turning right.
const SECTOR_WORDS: [&str; 8] = [
  "ahead",
  "ahead to the right",
  "to the right",
  "behind to the right",
  "behind",
  "behind to the left",
  "to the left",
  "ahead to the left",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The needle of an Ender Compass for one holder (design 6.4; R533).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CompassReading {
  /// The needle points at the door. A renderer turns it by `bearing`.
  Bearing {
    /// The angle from the holder's facing to the door, in radians:
    /// 0 straight ahead, positive to the right, within -pi to pi.
    bearing: f64,
    /// The horizontal distance to the door in cells.
    cells: f64,
  },
  /// Within 16 cells of the door: the needle stops and glows.
  Arrived,
  /// The needle spins: the holder is in another dimension than the
  /// door, or the compass is unbound (given by command).
  Spinning,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CompassReading {
  /// The reading of a compass bound to `target` (`None` when unbound)
  /// for a holder standing at `at` in `dimension`, facing `yaw` degrees
  /// (zero faces +Z, 90 faces -X; architecture 4.4).
  pub fn of(
    target: Option<&CompassTarget>,
    dimension: DimensionId,
    at: Vec3,
    yaw: f32,
  ) -> CompassReading {
    let Some(target) = target else {
      return CompassReading::Spinning;
    };
    if target.dimension != dimension {
      return CompassReading::Spinning;
    }
    let dx = f64::from(target.door.x) + CELL_CENTRE - at.x;
    let dz = f64::from(target.door.z) + CELL_CENTRE - at.z;
    let cells = dx.hypot(dz);
    if cells <= ARRIVED_CELLS {
      return CompassReading::Arrived;
    }
    let yaw = f64::from(yaw).to_radians();
    let (fx, fz) = (-yaw.sin(), yaw.cos());
    // The right of a holder facing (fx, fz) is (-fz, fx).
    let ahead = dx * fx + dz * fz;
    let right = dx * -fz + dz * fx;
    CompassReading::Bearing {
      bearing: right.atan2(ahead),
      cells,
    }
  }

  /// The reading as one short line, for the debug overlay until the
  /// needle is drawn (R533), for example "Ender compass: 312 cells, to
  /// the left".
  pub fn describe(&self) -> String {
    match *self {
      CompassReading::Spinning => "Ender compass: spinning".to_string(),
      CompassReading::Arrived => "Ender compass: arrived".to_string(),
      CompassReading::Bearing { bearing, cells } => {
        let turn = bearing.rem_euclid(std::f64::consts::TAU);
        let sector = ((turn + SECTOR_HALF) / (2.0 * SECTOR_HALF)) as usize;
        format!(
          "Ender compass: {} cells, {}",
          cells.round() as i64,
          SECTOR_WORDS[sector % SECTOR_WORDS.len()]
        )
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::BlockPos;

  fn target(x: i32, z: i32) -> CompassTarget {
    CompassTarget {
      door: BlockPos::new(x, 70, z),
      dimension: DimensionId::Overworld,
    }
  }

  fn bearing_of(r: CompassReading) -> f64 {
    match r {
      CompassReading::Bearing { bearing, .. } => bearing,
      other => panic!("a bearing was expected, not {other:?}"),
    }
  }

  fn read(t: &CompassTarget, x: f64, z: f64, yaw: f32) -> CompassReading {
    CompassReading::of(
      Some(t),
      DimensionId::Overworld,
      Vec3::new(x, 70.0, z),
      yaw,
    )
  }

  #[test]
  fn r533_a_door_straight_ahead_reads_zero() {
    // Yaw 0 faces +Z: a door to the south is ahead.
    let t = target(0, 500);
    let r = read(&t, 0.5, 0.5, 0.0);
    assert!(bearing_of(r).abs() < 1e-9);
    // Yaw 90 faces -X: a door to the west is ahead.
    let t = target(-500, 0);
    assert!(bearing_of(read(&t, 0.5, 0.5, 90.0)).abs() < 1e-9);
  }

  #[test]
  fn r533_a_door_to_the_right_is_positive() {
    // Facing +Z, the right hand is -X.
    let t = target(-500, 0);
    let b = bearing_of(read(&t, 0.5, 0.5, 0.0));
    assert!((b - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{b}");
    let t = target(500, 0);
    let b = bearing_of(read(&t, 0.5, 0.5, 0.0));
    assert!((b + std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{b}");
  }

  #[test]
  fn r533_the_line_names_the_distance_and_the_side() {
    let t = target(500, 0);
    let line = read(&t, 0.5, 0.5, 0.0).describe();
    assert_eq!(line, "Ender compass: 500 cells, to the left");
    let t = target(-300, 0);
    let line = read(&t, 0.5, 0.5, 0.0).describe();
    assert_eq!(line, "Ender compass: 300 cells, to the right");
    let t = target(0, -300);
    let line = read(&t, 0.5, 0.5, 0.0).describe();
    assert_eq!(line, "Ender compass: 300 cells, behind");
    let t = target(0, 300);
    let line = read(&t, 0.5, 0.5, 0.0).describe();
    assert_eq!(line, "Ender compass: 300 cells, ahead");
  }

  #[test]
  fn r533_within_16_cells_the_holder_has_arrived() {
    let t = target(100, 100);
    for (dx, dz) in [(0.0, 0.0), (15.0, 0.0), (0.0, -15.5), (-11.0, 11.0)] {
      let r = read(&t, 100.5 + dx, 100.5 + dz, 33.0);
      assert_eq!(r, CompassReading::Arrived, "{dx} {dz}");
    }
    let r = read(&t, 100.5 + 17.0, 100.5, 0.0);
    assert!(matches!(r, CompassReading::Bearing { .. }));
  }

  #[test]
  fn r533_another_dimension_or_no_target_spins() {
    let t = target(0, 500);
    let here = Vec3::new(0.5, 70.0, 0.5);
    for dim in [DimensionId::Nether, DimensionId::End] {
      let r = CompassReading::of(Some(&t), dim, here, 0.0);
      assert_eq!(r, CompassReading::Spinning);
    }
    let r = CompassReading::of(None, DimensionId::Overworld, here, 0.0);
    assert_eq!(r, CompassReading::Spinning);
    assert_eq!(r.describe(), "Ender compass: spinning");
  }
}
