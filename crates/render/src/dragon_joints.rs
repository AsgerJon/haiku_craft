//! DragonJoints: the joints by which a frame bends the mesh of the dragon
//! (docs/dragon_design.md, 23.4 and 24.1; R649, R700).
//!
//! `DragonFrame` has some thirty joints, as a skeleton has. Here a soft
//! curve is laid through those of the neck, the trunk and the tail, and one
//! through each wing, and many joints are set along them. A point of the
//! mesh hangs on one of these with a share to the next one, so nowhere a
//! hinge shows. `look/joints.py` is the model, and the numbers of the tests
//! are worked out by it.
//!
//! THE MESH STAYS AS IT WAS DRAWN, and with it every measure in the files of
//! the mesh and in the shader: they are blocks of the model. The joints make
//! her as large as she is, for their axes are `DragonFrame::GROWN` long.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Placement, Vec3};
use haiku_mobs::{DragonFrame, DragonPose};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The joints along the spine, from the back of the head to the tip of the
/// tail.
pub(crate) const SPINE: usize = 64;

/// The joints along one wing, from the middle of the body to the tip.
pub(crate) const WING: usize = 25;

/// The joints of one hind leg: the body, thigh, shin and foot.
pub(crate) const LEG: usize = 4;

/// The first joint of the right wing. Those of the left one follow.
pub(crate) const WINGS: usize = SPINE;

/// The first joint of the right hind leg. Those of the left one follow.
pub(crate) const LEGS: usize = WINGS + 2 * WING;

/// The joint of the head.
pub(crate) const SKULL: usize = LEGS + 2 * LEG;

/// The joint of the lower jaw.
pub(crate) const JAW: usize = SKULL + 1;

/// The upper and the lower lid of the right eye. Those of the left one
/// follow.
pub(crate) const LIDS: usize = JAW + 1;

/// The joint of what hangs in the breast.
pub(crate) const BREAST: usize = LIDS + 4;

/// How many joints there are.
pub(crate) const JOINTS: usize = BREAST + 1;

/// The joints from one knot of the spine to the next.
pub(crate) const SPINE_STEPS: usize = 3;

/// The joints from one knot of a wing to the next.
const WING_STEPS: usize = 2;

/// The length of the axes of a joint in the land: that of a block of the
/// model (R700).
const GROWN: f64 = DragonFrame::GROWN;

/// The blocks from one knot of a wing to the next, along its span.
const WING_KNOT: f64 = 13.1 / 12.0;

/// The blocks from one joint of a wing to the next.
pub(crate) const WING_REACH: f64 = WING_KNOT / WING_STEPS as f64;

/// The knots of the spine between neck and tail, in units from her heart
/// (APPROX, R649).
const TRUNK: [Vec3; 3] = [
  Vec3::new(0.0, 3.0, -3.0),
  Vec3::new(0.0, 1.8, -23.0),
  Vec3::new(0.0, 2.2, -43.0),
];

/// How far the curve of the spine goes on into the head, in units (APPROX,
/// R649).
const INTO_HEAD: f64 = 14.0;

/// The way that the left eye looks, from the head (APPROX, R649). The mesh
/// has the ball of the eye by it.
pub(crate) const GAZE: Vec3 = Vec3::new(0.80, 0.06, 0.62);

/// The edge of the upper lid over the middle of the eye in degrees: at rest,
/// and how much higher it is when she smiles, when she bows her head, and in
/// anger (APPROX, R649).
const UPPER_LID: [f64; 4] = [20.0, 16.0, -26.0, 8.0];

/// The same of the lower lid (APPROX, R649).
const LOWER_LID: [f64; 4] = [-30.0, 27.0, 8.0, -4.0];

/// The sides of a pair in the order of the arrays of `DragonFrame`.
const SIDES: [f64; 2] = [-1.0, 1.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The joints of one pose in the land, with axes of one block of the model,
/// which is `DragonFrame::GROWN` blocks of the land. What is on
/// the right side of her has a joint whose left axis goes outward too, so
/// both halves of the mesh have the same places on them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DragonJoints {
  /// Every joint, by the numbers above.
  pub(crate) places: [Placement; JOINTS],
}

/// A knot of a curve: where it is, which way is up there, and which way is
/// ahead.
type Knot = (Vec3, Vec3, Vec3);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonJoints {
  /// The joints of `pose`.
  ///
  /// # Panics
  ///
  /// When the pose looks nowhere (`DragonFrame::of`).
  pub(crate) fn of(pose: &DragonPose) -> DragonJoints {
    let frame = DragonFrame::of(pose);
    let (body, skull) = (in_blocks(&frame.body), in_blocks(&frame.skull));
    // Each joint is given below; this one is that of the breast.
    let mut places = [body; JOINTS];
    let knots = spine_knots(&frame);
    for (n, place) in places.iter_mut().take(SPINE).enumerate() {
      *place = spine_joint(&knots, n);
    }
    let rest = DragonFrame::of(&DragonPose::GLIDE);
    for (k, side) in SIDES.into_iter().enumerate() {
      let knots = wing_knots(&frame, k);
      let first = WINGS + k * WING;
      for (n, place) in places[first..first + WING].iter_mut().enumerate() {
        *place = wing_joint(&knots, n, side);
      }
      let first = LEGS + k * LEG;
      places[first].left = body.left * side;
      for (n, now) in frame.hind[k].iter().enumerate() {
        places[first + 1 + n] = carried(&rest.hind[k][n], now, side);
      }
      let first = LIDS + 2 * k;
      for (n, turn) in lids(pose).into_iter().enumerate() {
        places[first + n] = lid(&skull, side, turn);
      }
    }
    places[SKULL] = skull;
    places[JAW] = in_blocks(&frame.jaw);
    DragonJoints { places }
  }

  /// The joint between number `joint` and the next one, `share` of the way.
  pub(crate) fn between(&self, joint: usize, share: f64) -> Placement {
    let (a, b) = (&self.places[joint], &self.places[(joint + 1) % JOINTS]);
    Placement {
      origin: a.origin.lerp(b.origin, share),
      left: a.left.lerp(b.left, share),
      up: a.up.lerp(b.up, share),
      ahead: a.ahead.lerp(b.ahead, share),
    }
  }
}

/// `joint` with axes of one block of the model in the place of one unit.
fn in_blocks(joint: &Placement) -> Placement {
  let block = 1.0 / DragonFrame::DRAWN;
  Placement {
    origin: joint.origin,
    left: joint.left * block,
    up: joint.up * block,
    ahead: joint.ahead * block,
  }
}

/// How much each of four knots in a row counts at the share `f` of the way
/// from the second one to the third, and in the slope there. The curve goes
/// near its knots and bends softly everywhere (a cubic B-spline).
pub(crate) fn weights(f: f64) -> ([f64; 4], [f64; 4]) {
  let (g, f2, f3) = (1.0 - f, f * f, f * f * f);
  (
    [
      g * g * g / 6.0,
      (3.0 * f3 - 6.0 * f2 + 4.0) / 6.0,
      (-3.0 * f3 + 3.0 * f2 + 3.0 * f + 1.0) / 6.0,
      f3 / 6.0,
    ],
    [
      -g * g / 2.0,
      (3.0 * f2 - 4.0 * f) / 2.0,
      (-3.0 * f2 + 2.0 * f + 1.0) / 2.0,
      f2 / 2.0,
    ],
  )
}

/// The place `n` of a curve with `steps` places from knot to knot, which
/// begins at the second one: the knot there and the slope.
fn on_curve(knots: &[Knot], n: usize, steps: usize) -> (Knot, Vec3) {
  let first = (n / steps).min(knots.len() - 4);
  let share = (n - first * steps) as f64 / steps as f64;
  let (here, slope) = weights(share);
  let sum = |by: [f64; 4], part: fn(&Knot) -> Vec3| {
    knots[first..first + 4]
      .iter()
      .zip(by)
      .fold(Vec3::ZERO, |sum, (knot, much)| sum + part(knot) * much)
  };
  let knot = (sum(here, |k| k.0), sum(here, |k| k.1), sum(here, |k| k.2));
  (knot, sum(slope, |k| k.0))
}

/// The knots of the spine, from within the head to beyond the tail.
fn spine_knots(frame: &DragonFrame) -> Vec<Knot> {
  let knot = |joint: &Placement, at: Vec3| {
    let block = 1.0 / DragonFrame::DRAWN;
    (joint.at(at), joint.up * block, joint.ahead * block)
  };
  let ahead = |by: f64| Vec3::new(0.0, 0.0, by);
  let mut knots = vec![
    knot(&frame.skull, ahead(INTO_HEAD)),
    knot(&frame.skull, Vec3::ZERO),
  ];
  let neck = frame.neck.iter().rev();
  knots.extend(neck.map(|link| knot(link, Vec3::ZERO)));
  knots.extend(TRUNK.map(|at| knot(&frame.body, at)));
  knots.extend(frame.tail.iter().map(|link| knot(link, Vec3::ZERO)));
  let [.., last] = &frame.tail;
  let link = DragonFrame::TAIL_LINK;
  knots.extend([-link, -2.0 * link].map(|by| knot(last, ahead(by))));
  knots
}

/// The joint `n` of the spine, which looks along the curve toward the head.
fn spine_joint(knots: &[Knot], n: usize) -> Placement {
  let ((origin, up, _), slope) = on_curve(knots, n, SPINE_STEPS);
  let ahead = -slope.normalized();
  let left = up.cross(ahead).normalized();
  Placement {
    origin,
    left: left * GROWN,
    up: ahead.cross(left) * GROWN,
    ahead: ahead * GROWN,
  }
}

/// The knots of the wing `k`, evenly spread over its span: they lie on the
/// body, on the arm and on the hand.
fn wing_knots(frame: &DragonFrame, k: usize) -> Vec<Knot> {
  let (side, block) = (SIDES[k], 1.0 / DragonFrame::DRAWN);
  let Vec3 { x: shoulder, y, z } = DragonFrame::SHOULDER;
  let wrist = shoulder + DragonFrame::ARM;
  let last = (WING - 1) / WING_STEPS + 1;
  (0..=last + 1)
    .map(|n| {
      let out = (n as f64 - 1.0) * WING_KNOT * block;
      let (joint, at) = if out < shoulder {
        (&frame.body, Vec3::new(side * out, y, z))
      } else if out < wrist {
        let along = side * (out - shoulder);
        (&frame.arms[k], Vec3::new(along, 0.0, 0.0))
      } else {
        (&frame.hands[k], Vec3::new(side * (out - wrist), 0.0, 0.0))
      };
      (joint.at(at), joint.up * block, joint.ahead * block)
    })
    .collect()
}

/// The joint `n` of a wing on the side `side`, whose left axis goes outward.
fn wing_joint(knots: &[Knot], n: usize, side: f64) -> Placement {
  let ((origin, _, ahead), slope) = on_curve(knots, n, WING_STEPS);
  let left = slope.normalized();
  let ahead = (ahead - left * left.dot(ahead)).normalized();
  Placement {
    origin,
    left: left * GROWN,
    up: ahead.cross(left) * (side * GROWN),
    ahead: ahead * GROWN,
  }
}

/// What carries a place of the rest pose, in blocks of the model from her
/// heart, along with a joint that was at `rest` there and is at `now`. On
/// the right side (`side` is -1) the place is given as that of its mirror
/// image.
fn carried(rest: &Placement, now: &Placement, side: f64) -> Placement {
  let scale = 1.0 / rest.left.length_sq();
  let to = |place: Vec3| {
    let from = place * GROWN - rest.origin;
    let axes = [rest.left, rest.up, rest.ahead];
    let [x, y, z] = axes.map(|axis| from.dot(axis) * scale);
    now.at(Vec3::new(x, y, z))
  };
  let origin = to(Vec3::ZERO);
  Placement {
    origin,
    left: to(Vec3::new(side, 0.0, 0.0)) - origin,
    up: to(Vec3::new(0.0, 1.0, 0.0)) - origin,
    ahead: to(Vec3::new(0.0, 0.0, 1.0)) - origin,
  }
}

/// How far the upper and the lower lid are turned up from the middle of the
/// eye, in radians.
fn lids(pose: &DragonPose) -> [f64; 2] {
  let smiles = f64::from(pose.face.lids);
  let bows = f64::from(pose.face.bow) * (1.0 - smiles);
  [UPPER_LID, LOWER_LID].map(|[rest, smile, bow, rage]| {
    let turn = rest + smile * smiles + bow * bows + rage * pose.anger;
    turn.to_radians()
  })
}

/// The joint of a lid of the eye on the side `side` of `skull`, which is
/// turned up by `turn`: ahead is the way out of the eye.
fn lid(skull: &Placement, side: f64, turn: f64) -> Placement {
  let gaze = GAZE.normalized();
  let left = Vec3::new(0.0, 1.0, 0.0).cross(gaze).normalized();
  let top = gaze.cross(left);
  let (sin, cos) = turn.sin_cos();
  let land = |way: Vec3| {
    skull.left * (way.x * side) + skull.up * way.y + skull.ahead * way.z
  };
  let eye = DragonFrame::EYE * DragonFrame::DRAWN;
  Placement {
    origin: skull.origin + land(eye),
    left: land(left),
    up: land(top * cos - gaze * sin),
    ahead: land(gaze * cos + top * sin),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Places of joints in blocks of the model, and the sums of their three
  /// axes.
  type Wanted = [(usize, [f64; 3], [f64; 3])];

  /// Checks some joints of `pose` against what `look/rings.py` has printed.
  fn same(name: &str, pose: &DragonPose, wanted: &Wanted) {
    let joints = DragonJoints::of(pose);
    for (joint, at, axes) in wanted {
      let place = &joints.places[*joint];
      let sum = place.left + place.up + place.ahead;
      for (got, want) in [(place.origin, at), (sum, axes)] {
        let off = got - Vec3::new(want[0], want[1], want[2]) * GROWN;
        let far = off.length();
        assert!(far < 5e-4, "{name}, {joint}: {got:?} is not {want:?}");
      }
    }
  }

  #[test]
  fn r649_the_joints_of_the_five_poses_are_those_of_the_model() {
    // Worked out by `look/rings.py`: the joint, where it is, and the sum
    // of its axes.
    let wanted: [_; 7] = [
      (0, [0.0000, 2.1330, 7.5920], [1.0000, 0.9278, 1.0673]),
      (12, [0.0000, 0.9998, 2.5637], [1.0000, 1.2817, 0.5977]),
      (63, [0.0000, -0.5028, -17.0254], [1.0000, 1.0000, 1.0000]),
      (76, [-6.4294, 1.8620, -1.0312], [-0.8511, 1.1294, 1.0000]),
      (113, [12.9157, 2.7736, -1.0312], [0.8511, 1.1294, 1.0000]),
      (117, [0.0000, 0.0000, 0.0000], [-1.0000, 1.0000, 1.0000]),
      (126, [0.4838, 2.3194, 8.5279], [1.0242, 1.3445, -0.3785]),
    ];
    same("GLIDE", &DragonPose::GLIDE, &wanted);
    let wanted: [_; 7] = [
      (0, [0.0000, 1.6496, 7.7169], [1.0000, 0.8900, 1.0991]),
      (12, [0.0000, 0.9044, 2.5904], [1.0000, 1.2247, 0.7071]),
      (63, [0.0000, -0.5028, -17.0254], [1.0000, 1.0000, 1.0000]),
      (76, [-5.2655, 4.2644, -1.4959], [-0.3577, 1.4602, 0.8601]),
      (113, [10.4767, 8.0914, -2.5450], [0.3577, 1.4602, 0.8601]),
      (117, [0.0000, 0.0000, 0.0000], [-1.0000, 1.0000, 1.0000]),
      (126, [0.4838, 1.8033, 8.6587], [1.0242, 1.3569, -0.3314]),
    ];
    same("UP", &DragonPose::UP, &wanted);
    let wanted: [_; 7] = [
      (0, [0.0000, 2.4954, 7.4604], [1.0000, 0.9463, 1.0510]),
      (12, [0.0000, 1.0715, 2.5380], [1.0000, 1.3203, 0.5068]),
      (63, [0.0000, -0.5028, -17.0254], [1.0000, 1.0000, 1.0000]),
      (76, [-5.8908, -1.8072, -0.4014], [-1.2020, 0.2994, 1.2106]),
      (113, [11.2300, -5.4635, 0.6123], [1.2020, 0.2994, 1.2106]),
      (117, [0.0000, 0.0000, 0.0000], [-1.0000, 1.0000, 1.0000]),
      (126, [0.4838, 2.6981, 8.3930], [1.0242, 1.3377, -0.4019]),
    ];
    same("DOWN", &DragonPose::DOWN, &wanted);
    let wanted: [_; 7] = [
      (0, [0.0000, 4.6235, 4.1367], [1.0000, 0.7494, 1.1993]),
      (12, [0.0000, 1.9164, 1.2288], [1.0000, 0.8707, -1.1144]),
      (63, [0.0000, 0.1831, -17.0519], [1.0000, 0.9278, 1.0673]),
      (76, [-5.9539, 3.0341, -0.9667], [-0.5623, 1.4613, 0.7406]),
      (113, [12.2011, 4.3883, 0.4620], [0.5623, 1.4613, 0.7406]),
      (117, [-0.0016, -0.3168, -0.0008], [-0.9682, 1.0159, 1.0151]),
      (126, [0.4838, 4.5967, 5.0997], [1.0242, 1.3968, 0.0067]),
    ];
    same("DIVE", &DragonPose::DIVE, &wanted);
    let wanted: [_; 7] = [
      (0, [-0.0976, 0.4736, 6.1634], [1.2347, 0.9528, 0.7534]),
      (12, [0.9059, 0.5308, 2.2251], [1.4404, 0.9114, 0.3074]),
      (63, [-6.4625, -0.6634, -14.0926], [1.3862, 0.8080, -0.6523]),
      (76, [-6.0191, -0.3012, -2.5268], [-1.4373, 0.9151, 0.3108]),
      (113, [11.1409, 0.1883, -6.5802], [1.4373, 0.9151, 0.3108]),
      (117, [0.0639, -0.6689, 0.0156], [-1.0074, 0.9595, 1.0317]),
      (126, [0.4917, 0.7056, 7.0588], [1.0228, 1.3195, -0.4613]),
    ];
    same("LIE", &DragonPose::LIE, &wanted);
  }

  #[test]
  fn r649_no_joint_is_missing_and_each_has_axes_of_a_block_as_drawn() {
    for pose in [DragonPose::GLIDE, DragonPose::DIVE, DragonPose::LIE] {
      let joints = DragonJoints::of(&pose);
      for (number, place) in joints.places.iter().enumerate() {
        for axis in [place.left, place.up, place.ahead] {
          let long = axis.length() / GROWN;
          assert!((long - 1.0).abs() < 1e-9, "{number}: {long}");
        }
        // Two axes of the others are as in a mirror.
        let hand = place.left.cross(place.up).dot(place.ahead);
        let hand = hand.abs() / GROWN.powi(3);
        assert!((hand - 1.0).abs() < 1e-9, "{number}");
      }
      // From joint to joint of a curve it is never far.
      let ends = [(0, SPINE), (WINGS, WING), (WINGS + WING, WING)];
      for (first, count) in ends {
        let row = &joints.places[first..first + count];
        for pair in row.windows(2) {
          let far = (pair[1].origin - pair[0].origin).length() / GROWN;
          assert!((0.05..0.75).contains(&far), "{first}: {far}");
          let bends = pair[0].up.dot(pair[1].up) / (GROWN * GROWN);
          assert!(bends > 0.7, "{first}: no hinge");
        }
      }
    }
  }

  #[test]
  fn r649_the_smile_moves_the_lids_and_the_eyes_stay() {
    let mut pose = DragonPose::GLIDE;
    let calm = DragonJoints::of(&pose);
    pose.face.lids = 1.0;
    let glad = DragonJoints::of(&pose);
    let eyes = DragonFrame::of(&pose).eyes();
    for (k, eye) in eyes.into_iter().enumerate() {
      for n in [LIDS + 2 * k, LIDS + 2 * k + 1] {
        let off = (glad.places[n].origin - eye).length();
        assert!(off < 1e-9, "{n}: {off}");
        let rise =
          |joints: &DragonJoints| joints.places[n].ahead.y / GROWN;
        assert!(rise(&glad) > rise(&calm) + 0.2, "{n}: the lid rises");
      }
    }
  }
}
