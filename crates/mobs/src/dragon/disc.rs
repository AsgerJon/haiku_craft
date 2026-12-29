//! Disc: the stage of the tests of the fight, without a world (R645).
//!
//! It is a flat disc with the two bays, on which each tower is a box as high
//! as its stage has it. Nothing else stands on it but what a test puts
//! there.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, Tower, TowerStage, Vec3};

use super::land::Land;
use super::sky_field::SkyField;
use super::sky_tower::SkyTower;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bays of the stage: how far their middles are east and south of the
/// middle, and how far they reach.
const BAYS: [(f64, f64, f64); 2] =
  [(-52.0, 116.0, 28.0), (52.0, 116.0, 28.0)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The land of a test.
#[derive(Clone, Debug)]
pub(crate) struct Disc {
  /// The stage.
  field: SkyField,
  /// What stands on it.
  boxes: Vec<Aabb>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The stage of New World: its middle at (-1856, 200, 3520), four towers 128
/// blocks apart.
pub(crate) fn stage() -> SkyField {
  let middle = Vec3::new(-1856.0, 200.0, 3520.0);
  let tower = |x: f64, z: f64| SkyTower {
    pit: middle + Vec3::new(x + 0.5, 4.0, z + 0.5),
    half: 12.0,
    seat: 318.0,
  };
  SkyField {
    middle,
    rim: 136.0,
    towers: [
      tower(-64.0, -64.0),
      tower(64.0, -64.0),
      tower(64.0, 64.0),
      tower(-64.0, 64.0),
    ],
  }
}

impl Disc {
  /// The stage with these towers.
  pub(crate) fn of(towers: &[Tower; 4]) -> Disc {
    let field = stage();
    let box_of = |(place, tower): (&SkyTower, &Tower)| {
      let pit = place.pit;
      let top = match tower.stage {
        TowerStage::Whole | TowerStage::Broken => 320.0,
        TowerStage::Torn => 240.0,
        TowerStage::Down => 213.0,
      };
      Aabb::new(
        Vec3::new(pit.x - 12.0, 200.0, pit.z - 12.0),
        Vec3::new(pit.x + 12.0, top, pit.z + 12.0),
      )
    };
    let boxes = field.towers.iter().zip(towers).map(box_of).collect();
    Disc { field, boxes }
  }

  /// The same stage on which `block` stands too.
  pub(crate) fn and(mut self, block: Aabb) -> Disc {
    self.boxes.push(block);
    self
  }

  /// Asks `question` of it as a `Land`.
  pub(crate) fn with<R>(
    &self,
    question: impl FnOnce(&Land<'_>) -> R,
  ) -> R {
    let free = |from: Vec3, to: Vec3| self.is_free(from, to);
    let ground = |x: i32, z: i32| self.ground(x, z);
    question(&Land {
      free: &free,
      ground: &ground,
    })
  }

  /// Whether nothing stands between two places. Both ends are over the
  /// ground when the way between them is.
  fn is_free(&self, from: Vec3, to: Vec3) -> bool {
    from.y.min(to.y) >= 200.0
      && self.boxes.iter().all(|tower| tower.ray(from, to).is_none())
  }

  /// The feet of one who stands in a column.
  fn ground(&self, x: i32, z: i32) -> Option<i32> {
    let dx = f64::from(x) + 0.5 - self.field.middle.x;
    let dz = f64::from(z) + 0.5 - self.field.middle.z;
    let in_a_bay = |(east, south, far): (f64, f64, f64)| {
      (dx - east).hypot(dz - south) < far
    };
    let holds =
      dx.hypot(dz) <= self.field.rim && !BAYS.into_iter().any(in_a_bay);
    holds.then_some(200)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
