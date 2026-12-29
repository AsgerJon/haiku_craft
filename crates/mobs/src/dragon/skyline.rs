//! Skyline: the stage with what stands on it at one moment
//! (docs/dragon_design.md, 6.3 and 24.1; R645, R701).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Tower, TowerStage, Vec3};

use super::course::Course;
use super::land::Land;
use super::room::Room;
use super::sky_field::SkyField;
use super::ways::{heading, left_of, level};
use crate::dragon_frame::DragonFrame;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How high she keeps away from a tower that stands, in layers over the
/// ground: over its crystal (APPROX, R645).
const STANDS: f64 = 130.0;

/// The same of a ruin that she has not torn down yet: no stone of it is
/// higher than 40 (docs/dragon_design.md, 7.3).
const TORN: f64 = 44.0;

/// The same of what is left then, 13 layers at most and room for her
/// (APPROX, the program: 11 and 4).
const RUBBLE: f64 = 15.0;

/// So far under her heart the tips of her wings come at the bottom of a beat
/// and in a bend, in blocks (APPROX, R701; 14 at the bottom of a beat).
const DROOPS: f64 = 16.0;

/// How near to a wall a wing counts as one that it is over, in blocks: the
/// planks of a tower reach 2 out of its walls (APPROX, R701).
const BESIDE: f64 = 3.0;

/// The places of her wings, in parts of `DragonFrame::SPAN`, under which the
/// ground is asked for (own choice, R701).
const UNDER: [f64; 5] = [-1.0, -0.5, 0.0, 0.5, 1.0];

/// Where the tips of her wings are, for they are swept back: how far aside,
/// in the same parts, and how many blocks behind her heart. The ground is
/// asked for there too, or she would dip them into a hill that she has
/// passed (worked out from the poses, R701).
const TIPS: (f64, f64) = (0.9, 11.0);

// Every figure here that is not marked as structural is our own (APPROX,
// R645), as docs/dragon_design.md has it in the places that are named.

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stage and how high each of its towers is. She asks it for every way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Skyline {
  /// The places of the stage.
  pub(crate) field: SkyField,
  /// Up to which layer over the ground each tower is in her way.
  heights: [f64; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Skyline {
  /// The stage `field` with its towers as the record has them.
  pub(crate) fn of(field: SkyField, towers: &[Tower; 4]) -> Skyline {
    let heights = towers.map(|tower| match tower.stage {
      TowerStage::Whole | TowerStage::Broken => STANDS,
      TowerStage::Torn => TORN,
      TowerStage::Down => RUBBLE,
    });
    Skyline { field, heights }
  }

  /// The same as if the tower `tower` were not there.
  pub(crate) fn without(&self, tower: usize) -> Skyline {
    let mut heights = self.heights;
    heights[tower] = f64::NEG_INFINITY;
    Skyline {
      field: self.field,
      heights,
    }
  }

  /// The top layer of the island, from which all heights are counted.
  pub(crate) fn top(&self) -> f64 {
    self.field.middle.y - 1.0
  }

  /// How far `at` is from the nearest wall that reaches up to it, in blocks
  /// along the axis on which it is farther. Below 0 it is in the tower.
  pub(crate) fn wall(&self, at: Vec3) -> f64 {
    let height = at.y - self.top();
    let mut least = f64::INFINITY;
    for (tower, reaches) in self.field.towers.iter().zip(self.heights) {
      if height < reaches {
        let (dx, dz) = (at.x - tower.pit.x, at.z - tower.pit.z);
        least = least.min(dx.abs().max(dz.abs()) - tower.half);
      }
    }
    least
  }

  /// Whether her spread wings keep `keep` blocks from the walls of all that
  /// reaches up to them, when her heart is at `at` and she flies along
  /// `way`. Her head and her tail lie on her way itself (`wall`).
  pub(crate) fn clears(&self, at: Vec3, way: Vec3, keep: f64) -> bool {
    let Some(on) = level(way) else {
      return true;
    };
    let aside = left_of(on) * DragonFrame::SPAN;
    let low = at.y - self.top() - DROOPS;
    let mut towers = self.field.towers.iter().zip(self.heights);
    towers.all(|(tower, reaches)| {
      low >= reaches || is_apart(at - tower.pit, aside, tower.half + keep)
    })
  }

  /// Whether a tower or a ruin stands over which she cannot lift her wings.
  pub(crate) fn has_towers(&self) -> bool {
    self.heights.iter().any(|high| *high > RUBBLE)
  }

  /// How much room she has there.
  pub(crate) fn room(&self, at: Vec3, way: Vec3, land: &Land<'_>) -> Room {
    let on = level(way).unwrap_or(Vec3::ZERO);
    let aside = left_of(on) * DragonFrame::SPAN;
    let (out, back) = TIPS;
    let tips = [-out, out].map(|part| at + aside * part - on * back);
    let under = UNDER
      .into_iter()
      .map(|part| at + aside * part)
      .chain(tips)
      .filter_map(|place| land.floor(place))
      .map(|floor| at.y - floor)
      .fold(f64::INFINITY, f64::min);
    Room {
      under,
      beside: !self.clears(at, way, BESIDE),
    }
  }

  /// The angle of `at` round the middle: 0 in the east, growing toward the
  /// south.
  pub(crate) fn angle(&self, at: Vec3) -> f64 {
    let from = at - self.field.middle;
    from.z.atan2(from.x)
  }

  /// The place at `angle` on a circle round the middle with the radius
  /// `reach`, `height` layers over the ground, and the way of one who goes
  /// round it there: with a growing angle when `sense` is 1, else -1.
  pub(crate) fn on_ring(
    &self,
    angle: f64,
    (reach, height): (f64, f64),
    sense: f64,
  ) -> (Vec3, Vec3) {
    around(self.field.middle, self.top() + height, angle, reach, sense)
  }

  /// The way round the middle in which she flies already, as `on_ring`
  /// takes it.
  pub(crate) fn sense(&self, her: Course) -> f64 {
    sense_about(self.field.middle, her)
  }
}

/// The place at `angle` on a circle round `middle` at the layer `y`, and the
/// way round it there (`Skyline::on_ring`).
pub(crate) fn around(
  middle: Vec3,
  y: f64,
  angle: f64,
  reach: f64,
  sense: f64,
) -> (Vec3, Vec3) {
  let out = heading(angle);
  let place = middle + out * reach;
  let way = Vec3::new(-out.z, 0.0, out.x) * sense;
  (Vec3::new(place.x, y, place.z), way)
}

/// Whether a line that reaches from `off` by `aside` to both sides misses
/// the square round the origin whose walls are `half` from there, all of it
/// seen from above: it does when the two lie apart along one of the walls or
/// across the line.
fn is_apart(off: Vec3, aside: Vec3, half: f64) -> bool {
  let (x, z) = (aside.x.abs(), aside.z.abs());
  let across = (off.x * aside.z - off.z * aside.x).abs();
  off.x.abs() > half + x
    || off.z.abs() > half + z
    || across > half * (x + z)
}

/// Which way she flies round `middle`: 1 with a growing angle, else -1.
pub(crate) fn sense_about(middle: Vec3, her: Course) -> f64 {
  let out = her.at - middle;
  if her.way.z * out.x - her.way.x * out.z >= 0.0 {
    1.0
  } else {
    -1.0
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::dragon::disc::{stage, Disc};

  /// South and east.
  const SOUTH: Vec3 = Vec3::new(0.0, 0.0, 1.0);

  /// See `SOUTH`.
  const EAST: Vec3 = Vec3::new(1.0, 0.0, 0.0);

  #[test]
  fn r701_her_wings_pass_between_two_towers_in_the_middle_alone() {
    let sky = Skyline::of(stage(), &[Tower::default(); 4]);
    // Between the two northern towers, whose walls are 104 apart, going
    // south: she reaches 32.3 to each side.
    let at = |east: f64, high: f64| {
      stage().middle + Vec3::new(0.5 + east, high, -63.5)
    };
    for (east, clears) in
      [(0.0, true), (16.0, true), (-16.0, true), (17.0, false)]
    {
      assert_eq!(sky.clears(at(east, 70.0), SOUTH, 3.0), clears, "{east}");
    }
    // Going east it is her head that comes to the wall, and `wall` asks for
    // that.
    assert!(sky.clears(at(40.0, 70.0), EAST, 3.0));
    assert_eq!(sky.wall(at(40.0, 70.0)), 12.0);
    assert!(sky.has_towers());
    assert!(!Skyline::of(stage(), &[Tower::DOWN; 4]).has_towers());
    // High over all of it she has room, and straight up nothing is asked.
    assert!(sky.clears(at(40.0, 147.0), SOUTH, 3.0));
    assert!(sky.clears(at(40.0, 70.0), Vec3::new(0.0, 1.0, 0.0), 3.0));
  }

  #[test]
  fn r701_her_room_is_that_of_the_ground_under_all_of_her_wings() {
    let down = [Tower::DOWN; 4];
    let sky = Skyline::of(stage(), &down);
    let disc = Disc::of(&down);
    let room = |at: Vec3, way: Vec3| {
      disc.with(|land| sky.room(stage().middle + at, way, land))
    };
    let middle = room(Vec3::new(0.5, 3.8, 0.5), SOUTH);
    assert!((middle.under - 3.8).abs() < 1e-9 && !middle.beside);
    // Beside a ruin, which is 14 layers high at the most.
    let beside = Vec3::new(40.0, 3.8, 64.5);
    assert!(room(beside, SOUTH).beside);
    assert!(!room(beside + Vec3::new(0.0, 28.0, 0.0), SOUTH).beside);
    assert!(!room(beside, EAST).beside, "her wings are not over it");
    // Beyond the edge there is no ground, but one of her wings is over it.
    let over_the_edge = Vec3::new(-150.0, 20.0, 0.0);
    assert!((room(over_the_edge, SOUTH).under - 20.0).abs() < 1e-9);
    let away = Vec3::new(-180.0, 20.0, 0.0);
    assert_eq!(room(away, SOUTH), Room::OPEN);
    // Beyond the northern edge her swept wing tips are still over it when
    // she leaves the island, and not when she comes.
    let north = Vec3::new(0.0, 20.0, -140.0);
    assert_eq!(room(north, SOUTH), Room::OPEN);
    assert!((room(north, -SOUTH).under - 20.0).abs() < 1e-9);
  }
}
