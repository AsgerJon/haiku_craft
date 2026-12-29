//! DragonFrame: the joints of the dragon in the land (docs/dragon_design.md,
//! 6.1, 23 and 24.1; R640, R649, R700).
//!
//! The picture bends its one mesh by these joints, and what hits her is
//! asked by the balls round the same ones, so the two cannot drift apart.
//! Every measure is our own (APPROX, R649), in units of `DragonFrame::UNIT`:
//! to the left of a joint, up from it and ahead of it. `look/frame.py` has
//! the same ones, and the numbers of the tests are worked out by it.
//!
//! HER SIZE IS ONE NUMBER, `DragonFrame::GROWN` (R700). The model stays as
//! it was drawn, and all that hangs on her size is made of this number.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Placement, Turn, Vec3};

use crate::dragon_pose::{DragonPose, JAW};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The sides of a pair in the order of their arrays: the right one, whose
/// points lie at negative places to her left, and the left one.
const SIDES: [f64; 2] = [-1.0, 1.0];

/// How far her head sinks when she bows it, in degrees.
const BOW: f64 = 20.0;

/// How far her head leans to one side when she tilts it, in degrees.
const TILT: f64 = 12.0;

/// How many links of the tail turn as `DragonPose::tail` has it first.
const ROOT: usize = 4;

/// Where the neck begins from her heart, and how long each of its five links
/// is, in units (APPROX, R649).
const NECK: (Vec3, f64) = (Vec3::new(0.0, 6.5, 14.0), 14.0);

/// Where the jaw is hinged from the back of the head (APPROX, R649).
const JAW_HINGE: Vec3 = Vec3::new(0.0, -1.05, -0.5);

/// Where the left hip is from her heart, and how long thigh and shin are, in
/// units (APPROX, R649).
const HIP: (Vec3, (f64, f64)) =
  (Vec3::new(10.5, 2.5, -41.5), (17.4, 19.0));

/// How far outward a thigh points, and by how much less a shin does, in
/// degrees (APPROX, R649).
const SPLAY: (f64, f64) = (64.5, 38.0);

/// Where the tail begins from her heart, in units (APPROX, R649).
pub(crate) const TAIL: Vec3 = Vec3::new(0.0, 3.0, -62.0);

/// Where the left side of the breast hangs from her heart, in units (APPROX,
/// R649).
const DOOR: Vec3 = Vec3::new(9.0, -2.0, 9.0);

/// The tip of the snout from the back of the head, in units (APPROX, R649).
const SNOUT: Vec3 = Vec3::new(0.0, -1.5, 35.0);

/// The left hip of a fore leg, and how long its thigh and its shin are. She
/// has none any more that are drawn; the fight still moves them (R649).
const FORE: (Vec3, (f64, f64)) =
  (Vec3::new(13.0, -2.0, -10.0), (20.0, 21.0));

/// The balls along the trunk: how far ahead of her heart each is, and how
/// far it reaches, in units (APPROX, R649).
const TRUNK_BALLS: [(f64, f64); 4] =
  [(-14.0, 14.0), (-30.0, 13.5), (-44.0, 12.0), (-57.0, 10.0)];

/// How far the ball round each link of the neck reaches (APPROX, R649).
const NECK_BALLS: [f64; 5] = [10.0, 9.0, 8.5, 8.0, 8.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Every joint of a pose in the land. In a pair the right one comes first.
#[derive(Clone, Debug, PartialEq)]
pub struct DragonFrame {
  /// The trunk, whose origin is her heart.
  pub body: Placement,
  /// Where the two sides of the breast hang that swing open before her
  /// heart.
  pub doors: [Placement; 2],
  /// The five links of the neck, each of which reaches 14 ahead.
  pub neck: [Placement; 5],
  /// The back of the head. The snout reaches 35 ahead of it.
  pub skull: Placement,
  /// The hinge of the jaw, which reaches 35 ahead.
  pub jaw: Placement,
  /// The shoulders. The line of a wing goes from there 44 aside. Its elbow
  /// lies 3 behind that line, and its skin goes 25 to 30 back.
  pub arms: [Placement; 2],
  /// The wrists, from which the line of the wing goes on 86 aside. The one
  /// finger that carries the skin begins 28 ahead of it and ends 46 behind
  /// it.
  pub hands: [Placement; 2],
  /// Hip, knee and foot of the fore legs, which go down from there. They are
  /// not drawn (R649).
  pub fore: [[Placement; 3]; 2],
  /// The same of the hind legs. The long toe that carries the skin reaches
  /// 46.6 down from the foot.
  pub hind: [[Placement; 3]; 2],
  /// The twelve links of the tail, each of which reaches 10 back.
  pub tail: [Placement; 12],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonFrame {
  /// How many times larger she is than the model of R649 was drawn, which is
  /// 28 blocks long and 26 across: 70 and 65 blocks (APPROX, R700). The
  /// owner: "The dragon should be mucher larger." It is the largest number
  /// by which her wings pass between two towers and leave 20 blocks on each
  /// side. Whoever changes it runs the programs of section 24.1 again.
  pub const GROWN: f64 = 2.5;

  /// The length of one unit in blocks of the model, in which the mesh of
  /// `haiku_render` is made.
  pub const DRAWN: f64 = 1.5 / 16.0;

  /// The length of one unit in blocks of the land.
  pub const UNIT: f64 = DragonFrame::GROWN * DragonFrame::DRAWN;

  /// How far a spread wing reaches aside of her heart, in blocks: 32.3.
  pub const SPAN: f64 = 138.0 * DragonFrame::UNIT;

  /// How far the tip of her tail is behind her heart, in blocks: 42.7. No
  /// other point of her is farther from it.
  pub const TRAILS: f64 = 182.0 * DragonFrame::UNIT;

  /// The middle of the left eye from the back of the head, in units (APPROX,
  /// R649).
  pub const EYE: Vec3 = Vec3::new(5.16, 2.68, 9.82);

  /// Where the left shoulder is from her heart, in units (APPROX, R649).
  pub const SHOULDER: Vec3 = Vec3::new(9.6, 7.7, -11.0);

  /// How far aside of the shoulder the wrist is, in units (APPROX, R649).
  pub const ARM: f64 = 44.0;

  /// The length of each of the twelve links of the tail, in units (APPROX,
  /// R649).
  pub const TAIL_LINK: f64 = 10.0;

  /// How high over the ground her heart is when she lies on it with
  /// `DragonPose::LIE`, in blocks: her belly and her wrists touch it then
  /// (APPROX, R649).
  pub const RESTS: f64 = 1.2 * DragonFrame::GROWN;

  /// The joints of `pose`.
  ///
  /// # Panics
  ///
  /// When the pose looks nowhere: its `ahead` has no length.
  pub fn of(pose: &DragonPose) -> DragonFrame {
    let unit = DragonFrame::UNIT;
    let body =
      Placement::facing(pose.heart, pose.ahead, pose.roll, unit);
    let door = |k: usize| {
      let side = SIDES[k];
      let open = Turn {
        yaw: side * pose.doors,
        ..Turn::default()
      };
      body.turned(on(side, DOOR), open)
    };

    let (root, long) = NECK;
    let onward = Vec3::new(0.0, 0.0, long);
    let mut link = body.turned(root, pose.neck[0]);
    let mut neck = [link; 5];
    for (place, turn) in neck.iter_mut().zip(pose.neck).skip(1) {
      link = link.turned(onward, turn);
      *place = link;
    }
    let face = pose.face;
    let head = Turn {
      yaw: pose.head.yaw,
      pitch: pose.head.pitch + f64::from(face.bow) * BOW.to_radians(),
      roll: pose.head.roll + f64::from(face.tilt) * TILT.to_radians(),
    };
    let skull = link.turned(onward, head);
    let open = Turn::nod(f64::from(face.jaw) * JAW.to_radians());
    let jaw = skull.turned(JAW_HINGE, open);

    let arm = |k: usize| {
      body.turned(on(SIDES[k], DragonFrame::SHOULDER), pose.arm[k])
    };
    let arms = [arm(0), arm(1)];
    let hand = |k: usize| {
      let at = Vec3::new(DragonFrame::ARM * SIDES[k], 0.0, 0.0);
      arms[k].turned(at, pose.hand[k])
    };
    let fore = |k: usize| {
      let (hip, down) = FORE;
      let turn = Turn {
        yaw: SIDES[k] * pose.fore_out,
        ..Turn::nod(pose.fore[0])
      };
      let bends = [Turn::nod(pose.fore[1]), Turn::nod(pose.fore[2])];
      leg(&body, (on(SIDES[k], hip), turn), bends, down)
    };
    let hind = |k: usize| {
      let (hip, down) = HIP;
      let (thigh, shin) = SPLAY;
      let turn = Turn {
        yaw: -SIDES[k] * thigh.to_radians(),
        ..Turn::nod(pose.hind[0])
      };
      // The leg goes down from its joints, so a roll bends it aside.
      let knee = Turn {
        roll: -SIDES[k] * shin.to_radians(),
        ..Turn::nod(pose.hind[1])
      };
      let bends = [knee, Turn::nod(pose.hind[2])];
      leg(&body, (on(SIDES[k], hip), turn), bends, down)
    };

    let [root, end] = pose.tail;
    let back = Vec3::new(0.0, 0.0, -DragonFrame::TAIL_LINK);
    let mut link = body.turned(TAIL, root);
    let mut tail = [link; 12];
    for (number, place) in tail.iter_mut().enumerate().skip(1) {
      let turn = if number < ROOT { root } else { end };
      link = link.turned(back, turn);
      *place = link;
    }

    DragonFrame {
      body,
      doors: [door(0), door(1)],
      neck,
      skull,
      jaw,
      arms,
      hands: [hand(0), hand(1)],
      fore: [fore(0), fore(1)],
      hind: [hind(0), hind(1)],
      tail,
    }
  }

  /// The middles of her eyes, at the sides of her head.
  pub fn eyes(&self) -> [Vec3; 2] {
    SIDES.map(|side| self.skull.at(on(side, DragonFrame::EYE)))
  }

  /// The tip of her snout.
  pub fn snout(&self) -> Vec3 {
    self.skull.at(SNOUT)
  }

  /// The balls on which an arrow rings that does not strike her heart, each
  /// with its middle and how far it reaches in blocks (APPROX, R649): along
  /// the trunk, the neck, the head, the bones of the wings, the thighs and
  /// the tail. They leave the way to an open heart free from before her,
  /// and the skin of the wings behind their bones lets an arrow through.
  pub fn balls(&self) -> [(Vec3, f64); 28] {
    let ball = |joint: &Placement, at: [f64; 3], reach: f64| {
      let [left, up, ahead] = at;
      let middle = joint.at(Vec3::new(left, up, ahead));
      (middle, reach * DragonFrame::UNIT)
    };
    let trunk = |k: usize| {
      let (ahead, reach) = TRUNK_BALLS[k];
      ball(&self.body, [0.0, 2.0, ahead], reach)
    };
    let neck = |k: usize| {
      ball(&self.neck[k], [0.0, 0.0, 7.0], NECK_BALLS[k])
    };
    let arm = |k: usize, out: f64, ahead: f64| {
      ball(&self.arms[k], [SIDES[k] * out, 0.0, ahead], 11.0)
    };
    let hand = |k: usize, out: f64, ahead: f64, reach: f64| {
      ball(&self.hands[k], [SIDES[k] * out, 0.0, ahead], reach)
    };
    let thigh = |k: usize| ball(&self.hind[k][0], [0.0, -8.0, 0.0], 10.0);
    let tail = |k: usize| ball(&self.tail[k], [0.0, 0.0, -10.0], 10.4);
    [
      trunk(0),
      trunk(1),
      trunk(2),
      trunk(3),
      neck(0),
      neck(1),
      neck(2),
      neck(3),
      neck(4),
      ball(&self.skull, [0.0, 0.0, 7.0], 10.5),
      ball(&self.skull, [0.0, -1.0, 26.0], 9.5),
      arm(0, 9.0, 4.0),
      arm(0, 30.0, 12.0),
      hand(0, 2.0, 28.0, 9.0),
      hand(0, 27.0, 24.0, 12.0),
      hand(0, 55.0, 7.0, 12.0),
      arm(1, 9.0, 4.0),
      arm(1, 30.0, 12.0),
      hand(1, 2.0, 28.0, 9.0),
      hand(1, 27.0, 24.0, 12.0),
      hand(1, 55.0, 7.0, 12.0),
      thigh(0),
      thigh(1),
      tail(1),
      tail(3),
      tail(5),
      tail(7),
      tail(9),
    ]
  }
}

/// The place `left`, given for the left side of a pair, on the side `side`
/// of `SIDES`.
fn on(side: f64, left: Vec3) -> Vec3 {
  Vec3::new(left.x * side, left.y, left.z)
}

/// Hip, knee and foot of a leg that hangs on `body` at the point and with
/// the turn `hip`: its knee and its foot are turned by `bends`, and lie
/// `down` below the joint before them.
fn leg(
  body: &Placement,
  hip: (Vec3, Turn),
  bends: [Turn; 2],
  down: (f64, f64),
) -> [Placement; 3] {
  let [knee, foot] = bends;
  let top = body.turned(hip.0, hip.1);
  let middle = top.turned(Vec3::new(0.0, -down.0, 0.0), knee);
  let end = middle.turned(Vec3::new(0.0, -down.1, 0.0), foot);
  [top, middle, end]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The point of a joint that a test looks at, in units of the joint.
  const fn p(left: f64, up: f64, ahead: f64) -> Vec3 {
    Vec3::new(left, up, ahead)
  }

  /// Points at the ends of what hangs on her joints, in units from her
  /// heart: a point of the left side of the breast, the tips of snout and
  /// jaw, the tips of the right and the left wing, the end of the left hind
  /// leg, and the tip of the tail.
  fn ends(pose: &DragonPose) -> [Vec3; 7] {
    let frame = DragonFrame::of(pose);
    let ends = [
      frame.doors[1].at(p(-9.0, 8.0, 3.0)),
      frame.snout(),
      frame.jaw.at(p(0.0, 0.0, 35.0)),
      frame.hands[0].at(p(-86.0, 0.0, -46.0)),
      frame.hands[1].at(p(86.0, 0.0, -46.0)),
      frame.hind[1][2].at(p(0.0, -46.6, 0.0)),
      frame.tail[11].at(p(0.0, 0.0, -10.0)),
    ];
    ends.map(|end| end * (1.0 / DragonFrame::UNIT))
  }

  /// Checks points against what `look/rings.py` has printed with four
  /// places.
  fn same(name: &str, got: &[Vec3], want: &[[f64; 3]]) {
    assert_eq!(got.len(), want.len());
    for (k, (a, b)) in got.iter().zip(want).enumerate() {
      let off = *a - Vec3::new(b[0], b[1], b[2]);
      assert!(off.length() < 2e-4, "{name}, point {k}: {a:?} is not {b:?}");
    }
  }

  #[test]
  fn r640_the_five_poses_are_those_of_the_program() {
    // Worked out by `look/rings.py`, which has the same frame (R649).
    let door = [0.0, 6.0, 12.0];
    let toe = [55.4756, 2.5, -107.6986];
    let tip = [0.0, -5.3636, -181.6044];
    let glide = [
      door,
      [0.0, 18.8144, 115.7912],
      [0.0, 18.0812, 115.2173],
      [-137.6353, 29.5667, -57.0],
      [137.6353, 29.5667, -57.0],
      toe,
      tip,
    ];
    let up = [
      door,
      [0.0, 12.4456, 116.9646],
      [0.0, 11.7329, 116.3655],
      [-104.7795, 83.1394, -72.5048],
      [104.7795, 83.1394, -72.5048],
      toe,
      tip,
    ];
    let down = [
      door,
      [0.0, 23.2881, 114.4516],
      [0.0, 22.5449, 113.8906],
      [-127.3894, -59.5082, -38.8201],
      [127.3894, -59.5082, -38.8201],
      toe,
      tip,
    ];
    let dive = [
      [15.1530, 6.0, 16.2208],
      [0.0, 36.4914, 76.6285],
      [0.0, 20.0397, 62.9950],
      [-142.8305, 31.3527, -36.4987],
      [142.8305, 31.3527, -36.4987],
      [55.3611, 2.4853, -107.6440],
      [0.0, 1.9531, -181.8873],
    ];
    let lie = [
      door,
      [0.1732, 3.085, 100.4473],
      [0.1711, 2.319, 99.918],
      [-90.0993, 8.718, -105.4755],
      [90.0993, 8.718, -105.4755],
      [54.8871, -1.661, -107.3743],
      [-68.9329, -7.0764, -150.3214],
    ];
    same("GLIDE", &ends(&DragonPose::GLIDE), &glide);
    same("UP", &ends(&DragonPose::UP), &up);
    same("DOWN", &ends(&DragonPose::DOWN), &down);
    same("DIVE", &ends(&DragonPose::DIVE), &dive);
    same("LIE", &ends(&DragonPose::LIE), &lie);
  }

  #[test]
  fn r700_she_is_70_blocks_long_and_65_across() {
    let [_, snout, _, right, left, _, tip] = ends(&DragonPose::GLIDE);
    let unit = DragonFrame::UNIT;
    let (long, across) = (snout.z - tip.z, left.x - right.x);
    assert!((69.0..71.0).contains(&(long * unit)), "{long}");
    assert!((64.0..66.0).contains(&(across * unit)), "{across}");
    // More than twice what she was, and nothing reaches beyond the bounds by
    // which the ways, the fog and the arrows go.
    assert!(long * unit > 2.0 * 27.9 && across * unit > 2.0 * 25.8);
    for pose in [DragonPose::GLIDE, DragonPose::UP, DragonPose::DOWN] {
      let [.., right, left, _, tip] = ends(&pose);
      assert!(right.x.abs() * unit <= DragonFrame::SPAN);
      assert!(left.x * unit <= DragonFrame::SPAN);
      assert!(tip.length() * unit <= DragonFrame::TRAILS);
    }
  }

  #[test]
  fn r640_a_pose_between_two_is_that_of_the_program() {
    // `mixed(DIVE, UP, 0.25)` there: breast, jaw and left wing.
    let pose = DragonPose::DIVE.mix(&DragonPose::UP, 0.25);
    let got = ends(&pose);
    let want = [
      [11.0428, 6.0, 18.2643],
      [0.0, 21.7802, 81.1675],
      [136.5614, 43.9327, -50.1034],
    ];
    same("DIVE to UP", &[got[0], got[2], got[4]], &want);
  }

  #[test]
  fn r640_she_stands_in_the_land_as_her_place_and_her_way_say() {
    // To the east, her left side is in the north.
    let heart = Vec3::new(-1856.0, 240.0, 3520.0);
    let pose = DragonPose {
      heart,
      ahead: Vec3::new(2.0, 0.0, 0.0),
      ..DragonPose::GLIDE
    };
    let frame = DragonFrame::of(&pose);
    let unit = DragonFrame::UNIT;
    let snout = frame.snout() - heart;
    let want = Vec3::new(115.7912 * unit, 18.8144 * unit, 0.0);
    assert!((snout - want).length() < 1e-4, "{snout:?}");
    let [right, left] = frame.eyes();
    let aside = DragonFrame::EYE.x * unit;
    assert!((right.z - heart.z - aside).abs() < 1e-9, "{right:?}");
    assert!((left.z - heart.z + aside).abs() < 1e-9, "{left:?}");
    // Banked by a quarter turn, her left wing is up.
    let banked = DragonPose {
      roll: std::f64::consts::FRAC_PI_2,
      ..pose
    };
    let frame = DragonFrame::of(&banked);
    assert!(frame.hands[1].origin.y > heart.y + 11.0);
    assert!(frame.hands[0].origin.y < heart.y - 11.0);
  }

  #[test]
  fn r640_her_face_moves_her_head_and_her_jaw() {
    let calm = DragonFrame::of(&DragonPose::LIE);
    let mut pose = DragonPose::LIE;
    pose.face.bow = 1.0;
    let bowed = DragonFrame::of(&pose);
    assert_eq!(bowed.skull.origin, calm.skull.origin);
    assert!(bowed.snout().y < calm.snout().y - 1.0, "nose down");
    pose.face.bow = 0.0;
    pose.face.tilt = 1.0;
    let [right, left] = DragonFrame::of(&pose).eyes();
    let apart = 2.0 * DragonFrame::EYE.x * DragonFrame::UNIT;
    let lean = ((left.y - right.y) / apart).asin().to_degrees();
    assert!((11.0..13.0).contains(&lean), "{lean} degrees");
    let mut pose = DragonPose::LIE;
    pose.face.jaw = 1.0;
    let open = DragonFrame::of(&pose);
    let chin = p(0.0, 0.0, 35.0);
    assert!(open.jaw.at(chin).y < calm.jaw.at(chin).y - 1.0);
    assert_eq!(open.skull, calm.skull);
  }

  #[test]
  fn r640_the_balls_lie_along_her_and_leave_the_heart_free() {
    let poses = [
      DragonPose::GLIDE,
      DragonPose::UP,
      DragonPose::DOWN,
      DragonPose::DIVE,
      DragonPose::LIE,
    ];
    for pose in &poses {
      let frame = DragonFrame::of(pose);
      let balls = frame.balls();
      let held = |at: Vec3| {
        balls.iter().any(|(middle, reach)| (at - *middle).length() < *reach)
      };
      // The bones and the eyes are covered.
      assert!(frame.neck.iter().all(|link| held(link.origin)));
      assert!(frame.eyes().into_iter().all(held) && held(frame.snout()));
      for side in [0, 1] {
        // The wrist, and a place on the finger behind it.
        let wing = SIDES[side];
        let hand = &frame.hands[side];
        assert!(held(hand.at(p(2.0 * wing, 0.0, 28.0))), "a wrist");
        assert!(held(hand.at(p(59.5 * wing, 0.0, 3.2))), "a finger");
        assert!(held(frame.hind[side][0].at(p(0.0, -8.0, 0.0))), "a thigh");
        // The skin behind them lets an arrow through.
        assert!(!held(hand.at(p(30.0 * wing, 0.0, -10.0))), "a skin");
      }
      for link in &frame.tail[2..11] {
        assert!(held(link.origin), "the tail");
      }
      assert!(held(frame.body.at(p(0.0, 2.0, -36.0))), "the trunk");
    }
    // An arrow from before her comes within 2.2 blocks of the open heart
    // before it meets a ball (R700: 1.1 before she had grown).
    let balls = DragonFrame::of(&DragonPose::DIVE).balls();
    for aside in [-2.5, 0.0, 2.5] {
      for up in [-2.5, 0.0, 2.5] {
        let from = Vec3::new(aside, up, 100.0);
        for step in 0..4_000 {
          let at = from.lerp(Vec3::ZERO, f64::from(step) / 4_000.0);
          if at.length() <= 2.2 {
            break;
          }
          let met = balls
            .iter()
            .position(|(middle, reach)| (at - *middle).length() < *reach);
          assert_eq!(met, None, "{at:?}");
        }
      }
    }
  }
}
