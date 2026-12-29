//! TallyPose: where the parts of a gate before the challenge rooms are while
//! it moves (docs/challenge_gates_design.md, 5; R696).
//!
//! The places are those of the art: x to the right, y down and z towards one
//! who is about to go into the arena, in texels from the left top corner of
//! the opening in the middle of the wall.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{TallySight, TallyTrack, Vec3};

use crate::tally_group::TallyGroup;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The corner about which the door of gate 1 swings, on the side of the
/// arena, at the height about which it leans (APPROX, R696, as all numbers
/// here).
const DOOR_HINGE: Vec3 = Vec3::new(1.0, 27.0, -2.5);

/// The corners about which the two leaves of gate 2 swing.
const LEAF_HINGES: [Vec3; 2] =
  [Vec3::new(0.0, 0.0, -3.0), Vec3::new(96.0, 0.0, -3.0)];

/// The nail of the plank of gate 1.
const NAIL: Vec3 = Vec3::new(66.0, 97.4, 0.0);

/// The middle of the great wheel and of the small one in the left leaf of
/// gate 3. Those in the right leaf are their mirror image.
const WHEELS: [Vec3; 2] =
  [Vec3::new(19.5, 112.5, 0.0), Vec3::new(35.5, 109.5, 0.0)];

/// The texels that a leaf of gate 3 goes aside while its great wheel turns
/// by one radian. The small one has half its 16 teeth and turns twice as
/// far, the other way.
const WHEEL_ROLL: f64 = 11.0;

/// The width of the opening in texels.
const WIDE: f64 = 96.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A movement without any change of size: a turn, and then a shift.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyPose {
  /// Where the ways along x, y and z go. Each has the length 1.
  pub(crate) ways: [Vec3; 3],
  /// Where the left top corner of the opening goes.
  pub(crate) from: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyPose {
  /// No movement.
  pub(crate) const STILL: TallyPose = TallyPose {
    ways: [
      Vec3::new(1.0, 0.0, 0.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.0, 0.0, 1.0),
    ],
    from: Vec3::ZERO,
  };

  /// A shift by `x` to the right and `y` down.
  fn shifted(x: f64, y: f64) -> TallyPose {
    TallyPose {
      from: Vec3::new(x, y, 0.0),
      ..TallyPose::STILL
    }
  }

  /// The turn that leaves `about` where it is and takes the three ways to
  /// `ways`.
  fn turned(about: Vec3, ways: [Vec3; 3]) -> TallyPose {
    let turn = TallyPose {
      ways,
      from: Vec3::ZERO,
    };
    TallyPose {
      ways,
      from: about - turn.point(about),
    }
  }

  /// A turn by `degrees` about `about` in the plane of the wall, from the
  /// right towards the floor.
  fn rolled(about: Vec3, degrees: f64) -> TallyPose {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let ways = [
      Vec3::new(cos, sin, 0.0),
      Vec3::new(-sin, cos, 0.0),
      Vec3::new(0.0, 0.0, 1.0),
    ];
    TallyPose::turned(about, ways)
  }

  /// A turn by `degrees` about the upright line through `about` that brings
  /// what is on its right out of the arena, after it has leaned by `lean`
  /// degrees as `rolled` does it.
  fn swung(about: Vec3, degrees: f64, lean: f64) -> TallyPose {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (down, level) = lean.to_radians().sin_cos();
    let ways = [
      Vec3::new(cos * level, down, sin * level),
      Vec3::new(-cos * down, level, -sin * down),
      Vec3::new(-sin, 0.0, cos),
    ];
    TallyPose::turned(about, ways)
  }

  /// This movement and then `next`.
  fn then(&self, next: &TallyPose) -> TallyPose {
    TallyPose {
      ways: self.ways.map(|way| next.way(way)),
      from: next.point(self.from),
    }
  }

  /// Where the way `way` goes, whatever its length.
  pub(crate) fn way(&self, way: Vec3) -> Vec3 {
    let [x, y, z] = self.ways;
    x * way.x + y * way.y + z * way.z
  }

  /// Where the point `at` goes.
  pub(crate) fn point(&self, at: Vec3) -> Vec3 {
    self.way(at) + self.from
  }

  /// The point that goes to `at`.
  pub(crate) fn taken_back(&self, at: Vec3) -> Vec3 {
    let off = at - self.from;
    let [x, y, z] = self.ways.map(|way| off.dot(way));
    Vec3::new(x, y, z)
  }
}

/// The door of gate 1 when it stands `degrees` open and leans by `lean`.
pub(crate) fn door_pose(degrees: f64, lean: f64) -> TallyPose {
  TallyPose::swung(DOOR_HINGE, degrees, lean)
}

/// Where `group` of the gate `sight` is, `partial` of the way from the last
/// tick to this one. `gaze` is how far the pupil of gate 5 has gone after
/// the player, to the right and down.
///
/// # Panics
///
/// When the gate has no such group.
pub(crate) fn tally_pose(
  sight: &TallySight,
  group: TallyGroup,
  partial: f32,
  gaze: (f64, f64),
) -> TallyPose {
  let at = |track: TallyTrack| f64::from(sight.track(track, partial));
  let leaf = || at(TallyTrack::Leaf);
  let door = || door_pose(leaf(), at(TallyTrack::Sag));
  let mirrored = |place: Vec3| Vec3::new(WIDE - place.x, place.y, place.z);
  // Each half goes along the normal of the cut, by as much in x as in y.
  let aside = || leaf() * std::f64::consts::FRAC_1_SQRT_2;
  match (sight.level, group) {
    (_, TallyGroup::Still) => TallyPose::STILL,
    (1, TallyGroup::Door) => door(),
    (1, TallyGroup::Bar) => {
      TallyPose::rolled(NAIL, at(TallyTrack::Bar)).then(&door())
    }
    (2, TallyGroup::Bar) => TallyPose::shifted(at(TallyTrack::Bar), 0.0),
    (2, TallyGroup::Left) => TallyPose::swung(LEAF_HINGES[0], leaf(), 0.0),
    (2, TallyGroup::Right) => TallyPose::swung(LEAF_HINGES[1], -leaf(), 0.0),
    (3, TallyGroup::Left) => TallyPose::shifted(-leaf(), 0.0),
    (3, TallyGroup::Right) => TallyPose::shifted(leaf(), 0.0),
    (3, TallyGroup::Bolt) => TallyPose::shifted(0.0, -at(TallyTrack::Bolt)),
    (3, wheel) if wheel.is_wheel() => {
      let gone = leaf();
      let turn = (gone / WHEEL_ROLL).to_degrees();
      let [great, small] = WHEELS;
      let (about, turn, gone) = match wheel {
        TallyGroup::WheelLeft => (great, -turn, -gone),
        TallyGroup::WheelRight => (mirrored(great), turn, gone),
        TallyGroup::SmallLeft => (small, 2.0 * turn, -gone),
        _ => (mirrored(small), -2.0 * turn, gone),
      };
      let away = TallyPose::shifted(gone, 0.0);
      TallyPose::rolled(about, turn).then(&away)
    }
    (4, TallyGroup::Mid) => TallyPose::shifted(0.0, leaf()),
    (4, TallyGroup::Side) => TallyPose::shifted(0.0, at(TallyTrack::Side)),
    (5, TallyGroup::High) => TallyPose::shifted(-aside(), -aside()),
    (5, TallyGroup::Low) => TallyPose::shifted(aside(), aside()),
    (5, TallyGroup::Pupil) => TallyPose::shifted(gaze.0, gaze.1),
    (level, group) => panic!("gate {level} has no {group:?}"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_core::{
    tally_ticks, BlockPos, Direction, TallyLight, TallyMove,
  };

  use crate::tally_art::tally_art;

  /// Every movement of a gate.
  const MOVES: [TallyMove; 7] = [
    TallyMove::Shut,
    TallyMove::Open,
    TallyMove::Opening,
    TallyMove::Closing,
    TallyMove::Slam,
    TallyMove::Barred,
    TallyMove::Won,
  ];

  /// Gate `level`, `tick` ticks into `moves`.
  fn sight(level: u8, moves: TallyMove, tick: f32) -> TallySight {
    TallySight {
      foot: BlockPos::new(0, 0, 0),
      arena: Direction::North,
      level,
      moves,
      ticks: (tick, tick),
      light: TallyLight::Awake,
      whole: true,
    }
  }

  /// Where `group` is in that gate.
  fn pose(
    level: u8,
    group: TallyGroup,
    moves: TallyMove,
    tick: f32,
  ) -> TallyPose {
    tally_pose(&sight(level, moves, tick), group, 1.0, (0.0, 0.0))
  }

  /// Whether two places are the same but for the rounding.
  fn near(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-9
  }

  #[test]
  fn r696_every_part_of_a_shut_gate_is_where_the_art_has_it() {
    let at = Vec3::new(17.0, 90.0, 3.0);
    for level in 1..=5 {
      for part in &tally_art(level).parts {
        if part.group == TallyGroup::Bar {
          continue;
        }
        let pose = pose(level, part.group, TallyMove::Shut, 0.0);
        assert!(near(pose.point(at), at), "{level}: {:?}", part.group);
      }
    }
    // The bars lie across in a fight, and are out of the way without one.
    for level in 1..=2 {
      let across = pose(level, TallyGroup::Bar, TallyMove::Barred, 0.0);
      assert!(near(across.point(at), at), "gate {level}");
      let gone = pose(level, TallyGroup::Bar, TallyMove::Shut, 0.0);
      assert!(!near(gone.point(at), at), "gate {level}");
    }
  }

  #[test]
  fn r696_a_movement_can_be_taken_back() {
    let at = Vec3::new(17.0, 90.0, 3.0);
    for level in 1..=5 {
      for part in &tally_art(level).parts {
        for tick in 0..16 {
          let tick = tick as f32 + 0.3;
          let pose = pose(level, part.group, TallyMove::Won, tick);
          let there = pose.point(at);
          assert!(near(pose.taken_back(there), at), "{level}, {tick}");
          let far = pose.point(at + Vec3::new(3.0, 4.0, 0.0)) - there;
          assert!((far.length() - 5.0).abs() < 1e-9, "no change of size");
        }
      }
    }
  }

  #[test]
  fn r696_the_door_and_the_leaves_swing_out_of_the_arena() {
    let ends = [
      (1, TallyGroup::Door, Vec3::new(94.0, 60.0, 0.0)),
      (2, TallyGroup::Left, Vec3::new(48.0, 60.0, 0.0)),
      (2, TallyGroup::Right, Vec3::new(48.0, 60.0, 0.0)),
    ];
    for (level, group, end) in ends {
      let open = pose(level, group, TallyMove::Open, 0.0).point(end);
      let wide = if level == 1 { 93.0 } else { 48.0 };
      assert!(open.z > wide - 6.0, "{level}: {open:?} stands in the room");
      // Aside of the opening, but for its own thickness.
      let beside = if group == TallyGroup::Right { 91.0 } else { 5.0 };
      let clear = (open.x - beside) * (beside - 48.0);
      assert!(clear > 0.0, "{level}: {open:?} is in the way");
    }
    let sag = pose(1, TallyGroup::Door, TallyMove::Open, 0.0);
    let end = Vec3::new(94.0, 27.0, 0.0);
    assert!(sag.point(end).y > 29.0, "its far end hangs lower");
  }

  #[test]
  fn r696_nothing_of_gates_1_and_2_moves_into_the_face_of_the_blocks() {
    // The shut shape of the blocks ends 8 texels behind the middle of the
    // wall, and one who leans on it must not stand in the plank.
    let mut least = [0.0_f64; 2];
    for level in 1..=2 {
      for moves in MOVES {
        let steps = tally_ticks(level, moves) * 4;
        for step in 0..=steps {
          let sight = sight(level, moves, step as f32 / 4.0);
          for part in &tally_art(level).parts {
            if part.group == TallyGroup::Still {
              continue;
            }
            let pose = tally_pose(&sight, part.group, 1.0, (0.0, 0.0));
            let (x, y) = (f64::from(part.x), f64::from(part.y));
            let (wide, high) = (part.wide as f64, part.high as f64);
            for corner in 0..8 {
              let pick = |bit: usize, a: f64, b: f64| {
                if corner & bit == 0 { a } else { b }
              };
              let at = pose.point(Vec3::new(
                pick(1, x, x + wide),
                pick(2, y, y + high),
                pick(4, f64::from(part.front), f64::from(part.back)),
              ));
              let most = &mut least[usize::from(level) - 1];
              *most = most.min(at.z);
            }
          }
        }
      }
    }
    assert!(least.iter().all(|&z| z > -8.0), "{least:?}");
    assert!((least[0] + 7.8).abs() < 1e-5, "the plank: {least:?}");
  }

  #[test]
  fn r696_the_wheels_of_gate_3_turn_two_to_one_the_other_way() {
    let turn = |group: TallyGroup| {
      let way = pose(3, group, TallyMove::Opening, 12.0).ways[0];
      way.y.atan2(way.x)
    };
    // At this tick the leaf has gone 41 texels.
    let whole = std::f64::consts::TAU;
    let great = 41.0 / WHEEL_ROLL;
    let same = |a: f64, b: f64| {
      let off = (a - b).rem_euclid(whole);
      off.min(whole - off) < 1e-9
    };
    assert!(same(turn(TallyGroup::WheelLeft), -great));
    assert!(same(turn(TallyGroup::SmallLeft), 2.0 * great));
    assert!(same(turn(TallyGroup::WheelRight), great));
    assert!(same(turn(TallyGroup::SmallRight), -2.0 * great));
    // A wheel stays in its leaf: its middle goes aside with it.
    let left = pose(3, TallyGroup::WheelLeft, TallyMove::Opening, 12.0);
    let middle = left.point(WHEELS[0]);
    assert!(near(middle, WHEELS[0] - Vec3::new(41.0, 0.0, 0.0)));
  }

  #[test]
  fn r696_the_halves_of_gate_5_glide_away_from_the_cut() {
    let at = Vec3::new(48.0, 64.0, 0.0);
    for (group, sign) in [(TallyGroup::High, -1.0), (TallyGroup::Low, 1.0)] {
      let open = pose(5, group, TallyMove::Open, 0.0).point(at) - at;
      assert!((open.length() - 84.0).abs() < 1e-6, "{group:?}");
      assert!((open.x - open.y).abs() < 1e-9 && open.x * sign > 0.0);
    }
    let sight = sight(5, TallyMove::Shut, 0.0);
    let gaze = tally_pose(&sight, TallyGroup::Pupil, 1.0, (-2.0, 1.0));
    assert!(near(gaze.point(at), Vec3::new(46.0, 65.0, 0.0)));
  }

  #[test]
  #[should_panic(expected = "gate 4 has no Door")]
  fn r696_a_gate_has_only_its_own_groups() {
    pose(4, TallyGroup::Door, TallyMove::Shut, 0.0);
  }
}
