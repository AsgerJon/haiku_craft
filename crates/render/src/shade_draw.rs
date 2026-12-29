//! The figures of the Endermen on the island, and the fireballs of the
//! dragon (docs/dragon_design.md, 6.7 and 14.5; R641).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{Placement, Rgb, Turn, Vec3};
use haiku_mobs::{BallPose, ShadePose};

use crate::dragon_net::DragonNet;
use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::net_piece::NetPiece;
use crate::sight_pen::SightPen;
use crate::skin_key::SkinKey;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks to a unit of a figure, which is 50 units high.
const UNIT: f64 = 1.0 / 16.0;

/// The net of the head.
const HEAD: DragonNet = DragonNet::new((0, 0), [8, 8, 8]);

/// The net of the lower jaw, a second head that only its teeth and its floor
/// are left of.
const JAW: DragonNet = DragonNet::new((0, 16), [8, 8, 8]);

/// The net of the body.
const BODY: DragonNet = DragonNet::new((32, 16), [8, 12, 4]);

/// The net of an arm and of a leg.
const LIMB: DragonNet = DragonNet::new((56, 0), [2, 30, 2]);

/// The sides of a pair: the right one, whose points lie at negative places
/// to the left, and the left one.
const SIDES: [f64; 2] = [-1.0, 1.0];

/// How far a plate that shines lies before what it lies on, in units.
const HAIR: f64 = 0.08;

/// The height of the hips and of the neck in units.
const HIPS: f64 = 30.0;

/// See `HIPS`.
const NECK: f64 = 42.0;

/// The height of the shoulders in units, one below the top of an arm.
const SHOULDERS: f64 = 41.0;

/// How far a leg and an arm stand from the middle.
const STANCE: (f64, f64) = (2.0, 5.0);

/// How large the jaw is against the head, in which it is hidden while it is
/// shut (own art).
const INSIDE: f64 = 0.93;

/// How far the jaw drops in units (APPROX, R641).
const DROPS: f64 = 5.0;

/// How far a leg swings with a stride, in radians; an arm half as far
/// (APPROX, R641).
const SWING: f64 = 0.6;

/// How far the arms are thrown up in fright, and how far they then spread,
/// in radians (APPROX, R641).
const THROWN: f64 = 2.7;

/// See `THROWN`.
const SPREAD: f64 = 0.25;

/// How far the arms of one who stands hang from the body, in radians
/// (APPROX, R641).
const HANGS: f64 = 0.04;

/// The eyes, which shine by themselves (APPROX, R641).
const EYE: Rgb = Rgb::from_hex(0xE3_A4_FF);

/// White.
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The side of the picture of a fireball in blocks (APPROX, R641).
const BALL: f64 = 1.5;

/// How much its size wavers as it turns (APPROX, R641).
const WAVERS: f64 = 0.06;

/// The blocks in which it turns once about the way to the eye (APPROX,
/// R641).
const ROLLS: f64 = 9.0;

/// How far it shines by itself: the way of the light of the frame toward
/// white (APPROX, R641).
const BURNS: f32 = 0.7;

/// How many turns its seed picks from, at which it begins.
const STARTS: u16 = 1024;

/// The least length in blocks of a way that has a direction (structural).
const POINT: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records one of the figures as an eye at `eye` sees it, in the light
/// `lit`. Its eyes shine by themselves. Whoever runs has the arms up, and so
/// has one whose jaw has dropped.
pub(crate) fn push_shade(
  batch: &mut FlatBatch,
  models: &EntityModel,
  lit: Rgb,
  shade: &ShadePose,
  eye: Vec3,
) {
  let mut pen = SightPen::new(batch, models, SkinKey::Shade, eye);
  let start = pen.mark();
  let ahead = Vec3::new(shade.yaw.sin(), 0.0, shade.yaw.cos());
  let feet = Placement::facing(shade.feet, ahead, 0.0, UNIT);
  let head = feet.turned(Vec3::new(0.0, NECK, 0.0), shade.head);
  // The mouth is a hole in both, through which one sees them from inside.
  pen.see_through = true;
  pen.piece(&NetPiece::whole(&head, HEAD, [-4.0, 0.0, -4.0]));
  let sunk = head.at(Vec3::new(0.0, -DROPS * shade.jaw, 0.0));
  let jaw = Placement {
    origin: sunk,
    left: head.left * INSIDE,
    up: head.up * INSIDE,
    ahead: head.ahead * INSIDE,
  };
  pen.piece(&NetPiece::whole(&jaw, JAW, [-4.0, 0.3, -4.0]));
  pen.see_through = false;
  pen.piece(&NetPiece::whole(&feet, BODY, [-4.0, HIPS, -2.0]));

  let runs = shade.step != 0.0;
  let fright = if runs { 1.0 } else { shade.jaw };
  let swing = SWING * shade.step.sin();
  for side in SIDES {
    let leg = Turn::nod(side * swing);
    let arm = Turn {
      yaw: 0.0,
      pitch: -side * 0.5 * swing - THROWN * fright,
      roll: side * (HANGS + SPREAD * fright),
    };
    for (turn, aside, up, base) in [
      (leg, STANCE.0, HIPS, -30.0),
      (arm, STANCE.1, SHOULDERS, -29.0),
    ] {
      let joint = feet.turned(Vec3::new(side * aside, up, 0.0), turn);
      let right = NetPiece::whole(&joint, LIMB, [-1.0, base, -1.0]);
      let limb = if side < 0.0 { right } else { right.mirrored() };
      pen.piece(&limb);
    }
  }
  pen.darken_since(start, lit);
  for side in SIDES {
    let wide = (side, 4.0 * side);
    pen.front(&head, wide, (3.0, 4.0), 4.0 + HAIR, EYE);
  }
}

/// Records the core of a fireball as an eye at `eye` sees it, in the light
/// `lit`: its picture, turned to the eye, and turning as it flies.
pub(crate) fn push_ball(
  batch: &mut FlatBatch,
  models: &EntityModel,
  lit: Rgb,
  ball: &BallPose,
  eye: Vec3,
) {
  let toward = eye - ball.at;
  if toward.length() < POINT {
    // The eye is in its middle, where it has no side.
    return;
  }
  let speed = ball.velocity.length();
  let flown = if speed < POINT {
    0.0
  } else {
    ball.at.dot(ball.velocity) / speed
  };
  let start = (ball.seed % u64::from(STARTS)) as f64 / f64::from(STARTS);
  let turned = (flown / ROLLS + start).fract() * TAU;
  let side = BALL * (1.0 + WAVERS * (3.0 * turned).sin());
  let face = Placement::facing(ball.at, toward, turned, side);
  let at = |x: f64, y: f64| face.at(Vec3::new(x, y, 0.0));
  let corners = [at(-0.5, 0.5), at(0.5, 0.5), at(0.5, -0.5), at(-0.5, -0.5)];
  let mut pen = SightPen::new(batch, models, SkinKey::Ball, eye);
  let mark = pen.mark();
  pen.face(corners, (0, 0, 16, 16), 1.0);
  pen.darken_since(mark, lit.lerp(WHITE, BURNS));
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Content;

  use super::*;
  use crate::dragon_net::Rect;

  /// What the light of a frame leaves of a colour in these tests.
  const LIT: Rgb = Rgb::from_hex(0x40_40_40);

  /// One who stands at the origin and looks south.
  const STANDS: ShadePose = ShadePose {
    feet: Vec3::ZERO,
    yaw: 0.0,
    head: Turn::nod(0.0),
    step: 0.0,
    jaw: 0.0,
  };

  /// The figure `shade` as an eye 12 blocks south of the origin sees it.
  fn drawn(shade: &ShadePose) -> FlatBatch {
    let models = EntityModel::new(Content::get());
    let mut batch = FlatBatch::new();
    let eye = Vec3::new(0.3, 1.62, 12.0);
    push_shade(&mut batch, &models, LIT, shade, eye);
    batch
  }

  /// The greatest height of the faces of `batch` whose picture begins in
  /// column `first` of the sheet or right of it.
  fn top(batch: &FlatBatch, first: u32) -> f64 {
    let faces = batch.faces().iter().filter(|f| f.rect.0 >= first);
    faces.flat_map(|f| f.corners).fold(f64::MIN, |a, c| a.max(c.y))
  }

  #[test]
  fn r641_a_figure_is_50_units_high_and_its_eyes_shine() {
    let batch = drawn(&STANDS);
    assert!((top(&batch, 0) - 50.0 / 16.0).abs() < 1e-9);
    let feet = batch.faces().iter().flat_map(|f| f.corners);
    let low = feet.fold(f64::MAX, |a, corner| a.min(corner.y));
    assert!(low.abs() < 1e-9, "it stands on the ground: {low}");
    // Two eyes of two triangles each, before the head, 45 units up.
    let eyes = batch.triangles();
    assert_eq!(eyes.len(), 4);
    for eye in eyes {
      assert_eq!(eye.colour, EYE, "no light darkens them");
      for corner in eye.corners {
        assert!((45.0..=46.0).contains(&(corner.y * 16.0)), "{corner:?}");
        assert!(corner.z > 0.25);
      }
    }
    assert!(batch.faces().iter().all(|f| f.light < 0.26), "its skin");
  }

  #[test]
  fn r641_in_fright_the_jaw_drops_and_the_arms_go_up() {
    // The limbs lie right of column 56 of the sheet.
    let calm = drawn(&STANDS);
    assert!(top(&calm, 56) < 43.0 / 16.0, "the arms hang");
    let frightened = drawn(&ShadePose { jaw: 1.0, ..STANDS });
    assert!(top(&frightened, 56) > 60.0 / 16.0, "the arms are up");
    let runs = drawn(&ShadePose {
      step: 1.0,
      ..STANDS
    });
    assert!(top(&runs, 56) > 60.0 / 16.0, "whoever runs has them up");
    // The floor of the jaw, which the net has under its head.
    let floor = |batch: &FlatBatch| {
      let jaw = |r: (u32, u32, u32, u32)| r.0 < 32 && r.1 >= 16;
      let faces = batch.faces().iter().filter(|f| jaw(f.rect));
      let corners = faces.flat_map(|f| f.corners);
      corners.fold(f64::MAX, |a, corner| a.min(corner.y))
    };
    let down = floor(&calm) - floor(&frightened);
    assert!((down - DROPS / 16.0).abs() < 1e-9, "{down}");
  }

  #[test]
  fn r641_through_the_mouth_one_sees_the_head_from_inside() {
    // The eye is before the figure. What looks away from it is drawn of the
    // head and of the jaw, which have holes, and not of the body.
    for jaw in [0.0, 1.0] {
      let batch = drawn(&ShadePose { jaw, ..STANDS });
      let count = |rect: Rect| {
        batch.faces().iter().filter(|face| face.rect == rect).count()
      };
      assert_eq!(count((24, 8, 8, 8)), 1, "the back of the head");
      assert_eq!(count((24, 24, 8, 8)), 1, "the back of the jaw");
      assert_eq!(count((36, 20, 8, 12)), 1, "the front of the body");
      assert_eq!(count((48, 20, 8, 12)), 0, "the back of the body");
    }
  }

  #[test]
  fn r641_a_figure_faces_the_way_its_yaw_says() {
    // A quarter turn is toward the east.
    let batch = drawn(&ShadePose {
      yaw: 0.25 * TAU,
      ..STANDS
    });
    for eye in batch.triangles() {
      assert!(eye.corners.iter().all(|c| c.x > 0.25), "{eye:?}");
    }
  }

  #[test]
  fn r641_a_fireball_shows_its_picture_to_the_eye() {
    let models = EntityModel::new(Content::get());
    let ball = |at: Vec3, velocity: Vec3| BallPose {
      at,
      velocity,
      seed: 77,
    };
    let south = Vec3::new(0.0, 0.0, 1.4);
    let eye = Vec3::new(0.0, 1.62, 0.0);
    let shown = |ball: &BallPose| {
      let mut batch = FlatBatch::new();
      push_ball(&mut batch, &models, LIT, ball, eye);
      batch.faces().to_vec()
    };
    for at in [Vec3::new(4.0, 30.0, -20.0), Vec3::new(0.0, 40.0, 0.0)] {
      let faces = shown(&ball(at, south));
      assert_eq!(faces.len(), 1);
      let [a, b, c, _] = faces[0].corners;
      let normal = (b - a).cross(c - a).normalized();
      let way = (eye - at).normalized();
      assert!((normal.dot(way).abs() - 1.0).abs() < 1e-9, "{normal:?}");
      let middle = (a + c) * 0.5;
      assert!((middle - at).length() < 1e-9);
      let side = (b - a).length() / BALL;
      assert!((0.93..1.07).contains(&side), "{side}");
      assert!(faces[0].light > 0.7, "it burns in the dark");
    }
    // One that stands still, and one in which the eye is.
    let still = ball(Vec3::new(3.0, 3.0, 3.0), Vec3::ZERO);
    assert_eq!(shown(&still).len(), 1);
    assert!(shown(&ball(eye, south)).is_empty());
  }
}
