//! BedView: what one sees who goes to bed (R685).
//!
//! The owner (28 December 2026): "when going to bed, include an animation of
//! the players perspective first moving towards the pillow before turning
//! smoothly to look up at the ceiling/stars/sky". So the view bends down to
//! the pillow, turns over to the side from which he came, and comes to rest
//! on its back (R672). His eyes stay open until he has seen what is over
//! him, and then fall shut. Every figure is our own (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::PI;

use haiku_core::Vec3;
use haiku_world::World;

use crate::bedside::Bedside;
use crate::player::Player;
use crate::sleep_state::SleepState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How high the eye of a sleeper is over his mattress, in blocks (own
/// tunable, R672): with the near plane at 0.05 the bed never comes into the
/// view, and a ceiling right over the cell of the bed is still far off.
pub const LYING_EYE: f64 = 0.25;

/// How far the eye of a sleeper is from the middle of the head half of his
/// bed toward its end, in blocks (own tunable, R672): on the pillow, and
/// clear of a wall behind the bed.
pub const PILLOW: f64 = 0.2;

/// How high over the mattress the eye is as he bends over the pillow, in
/// blocks. It is in the cell over the bed, which is free of blocks, or he
/// could not lie down.
const BENT_EYE: f64 = 0.62;

/// How far it is then from the pillow toward the foot of the bed, in blocks.
const BENT_BACK: f64 = 0.42;

/// The pitch of the look down at the pillow from there, in degrees.
const BENT_PITCH: f32 = 52.0;

/// The ticks in which the view comes to the pillow.
const COMES: f64 = 26.0;

/// The tick from which on it turns over. That is before it has come, so
/// that it does not stand still in between.
const TURNS_FROM: f64 = 18.0;

/// The ticks in which it turns over.
const TURNS: f64 = 36.0;

/// The tick from which on his eyes fall shut: he lies still for half a
/// second before that, and for more than a second he sees well.
const SHUTS_FROM: f32 = 64.0;

/// The tick at which they are shut: the one from which on he sleeps deeply
/// (`DEEP_SLEEP_TICKS`, L4121).
const SHUT: f32 = 100.0;

/// How the eyes fall shut: slowly at first.
const SHUTS_POWER: f32 = 1.5;

/// The pitch of a look straight up, in degrees.
const STRAIGHT_UP: f32 = -90.0;

/// A right angle in degrees.
const QUARTER: f32 = 90.0;

/// Half a turn in degrees.
const HALF_TURN: f32 = 180.0;

/// A whole turn in degrees.
const FULL_TURN: f32 = 360.0;

/// The way up.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// Under this length the part of a look over the ground says no direction.
const NO_WAY: f64 = 1e-6;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The eye and the look of one who lies in bed or is about to, for one
/// frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BedView {
  /// The eye, in world blocks.
  pub eye: Vec3,
  /// The yaw in degrees.
  pub yaw: f32,
  /// The pitch in degrees. Positive looks down.
  pub pitch: f32,
  /// The roll in degrees, positive with the left side down.
  pub roll: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BedView {
  /// The view `ticks` ticks after he lay down at `lies` on the mattress,
  /// with his feet along the yaw `along`. Without `from`, or once the way is
  /// over, he lies on his back.
  fn at(
    (lies, along): (Vec3, f32),
    ticks: f64,
    from: Option<Bedside>,
  ) -> BedView {
    let head = Vec3::from_angles(along + HALF_TURN, 0.0);
    let pillow = lies + head * PILLOW;
    let rest = pillow + UP * LYING_EYE;
    let coming = from.filter(|_| ticks < TURNS_FROM + TURNS);
    let Some(Bedside { eye, look }) = coming else {
      return BedView {
        eye: rest,
        yaw: along,
        pitch: STRAIGHT_UP,
        roll: 0.0,
      };
    };
    let come = smooth(ticks / COMES);
    let turn = smooth((ticks - TURNS_FROM) / TURNS);
    let over = over_the_pillow(lies, along);
    // First the look down at the pillow, with the shorter way round.
    let around = along + HALF_TURN - look.0;
    let round = (around + HALF_TURN).rem_euclid(FULL_TURN) - HALF_TURN;
    let yaw = look.0 + round * come as f32;
    let pitch = look.1 + (BENT_PITCH - look.1) * come as f32;
    let ahead = Vec3::from_angles(yaw, pitch);
    let above = Vec3::from_angles(yaw, pitch - QUARTER);
    // Then half a turn about the line between that look and the way up,
    // which ends on the back with the head where it was. Half way it looks
    // to the side from which he came, and not at the wall.
    let bent = Vec3::from_angles(along + HALF_TURN, BENT_PITCH);
    let toward = (bent + UP).cross(bent).dot(eye - pillow);
    let half = if toward >= 0.0 { PI } else { -PI };
    let axis = (ahead + UP).normalized();
    BedView::looking(
      eye.lerp(over, come) + (rest - over) * turn,
      turned(ahead, axis, half * turn),
      turned(above, axis, half * turn),
    )
  }

  /// The view from `eye` along the unit vector `ahead`, with the unit vector
  /// `above` up in the picture.
  fn looking(eye: Vec3, ahead: Vec3, above: Vec3) -> BedView {
    // Straight up or down the ground gives no yaw. Then the picture does,
    // and there is no roll.
    let yaw = if ahead.horizontal_length() > NO_WAY {
      (-ahead.x).atan2(ahead.z)
    } else {
      let sign = ahead.y.signum();
      (above.x * sign).atan2(-above.z * sign)
    };
    let pitch = (-ahead.y).clamp(-1.0, 1.0).asin();
    // The sides of a picture without roll, as the renderer has them.
    let right = Vec3::new(-yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(ahead);
    let roll = (-above.dot(right)).atan2(above.dot(up));
    BedView {
      eye,
      yaw: yaw.to_degrees() as f32,
      pitch: pitch.to_degrees() as f32,
      roll: roll.to_degrees() as f32,
    }
  }

  /// How far his eyes have fallen shut after `ticks` ticks in bed: 0 while
  /// he sees everything, 1 when they are shut.
  pub fn shut(ticks: u32) -> f32 {
    let part = (ticks as f32 - SHUTS_FROM) / (SHUT - SHUTS_FROM);
    part.clamp(0.0, 1.0).powf(SHUTS_POWER)
  }
}

impl Player {
  /// The view of the first person who sleeps, `partial` of the way to the
  /// next tick, or None when he does not sleep or his bed is gone.
  pub fn bed_view(&self, w: &World, partial: f32) -> Option<BedView> {
    let SleepState::Asleep { ticks, .. } = self.sleep else {
      return None;
    };
    let along = self.bed_yaw(w)?;
    let lies = self.body.lerp_pos(partial);
    let ticks = f64::from(ticks) + f64::from(partial);
    Some(BedView::at((lies, along), ticks, self.bedside))
  }

  /// How far the eyes of one who gets up were shut in the moment in which
  /// he began to, from 0 to 1: the picture clears from there.
  pub fn shut_at_rise(&self) -> f32 {
    self.shut_at_rise
  }
}

/// The place of the eye that bends over the pillow of one who lies at `lies`
/// with his feet along the yaw `along`.
pub(crate) fn over_the_pillow(lies: Vec3, along: f32) -> Vec3 {
  let feet = Vec3::from_angles(along, 0.0);
  lies + feet * (BENT_BACK - PILLOW) + UP * BENT_EYE
}

/// The part of a way that is done at the share `t` of its time, held to 0
/// and 1. It begins and ends at rest, with no jerk.
fn smooth(t: f64) -> f64 {
  let t = t.clamp(0.0, 1.0);
  t * t * t * (t * (t * 6.0 - 15.0) + 10.0)
}

/// `v`, turned by `angle` radians about the unit vector `axis`.
fn turned(v: Vec3, axis: Vec3, angle: f64) -> Vec3 {
  let (sin, cos) = angle.sin_cos();
  v * cos + axis.cross(v) * sin + axis * (axis.dot(v) * (1.0 - cos))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Where he lies in these tests.
  const LIES: Vec3 = Vec3::new(8.5, 70.5625, 8.5);

  /// The look and the up of a view, as the renderer makes them of it.
  fn axes(view: BedView) -> (Vec3, Vec3) {
    let ahead = Vec3::from_angles(view.yaw, view.pitch);
    let yaw = f64::from(view.yaw).to_radians();
    let right = Vec3::new(-yaw.cos(), 0.0, -yaw.sin());
    let up = right.cross(ahead);
    let (sin, cos) = f64::from(view.roll).to_radians().sin_cos();
    (ahead, up * cos - right * sin)
  }

  /// One who stood at `(x, z)` from the mattress and looked at the pillow.
  fn came(x: f64, z: f64) -> Bedside {
    let eye = LIES + Vec3::new(x, 1.06, z);
    let look = (LIES - eye).normalized();
    let yaw = (-look.x).atan2(look.z).to_degrees() as f32;
    let pitch = (-look.y).asin().to_degrees() as f32;
    Bedside {
      eye,
      look: (yaw, pitch),
    }
  }

  /// The angle between two unit vectors in degrees.
  fn between(a: Vec3, b: Vec3) -> f64 {
    a.dot(b).clamp(-1.0, 1.0).acos().to_degrees()
  }

  #[test]
  fn r685_the_way_into_bed_begins_at_his_look_and_ends_on_his_back() {
    for along in [0.0_f32, 90.0, 180.0, -90.0] {
      for (x, z) in [(1.4, 0.3), (-1.4, 0.3), (0.2, 2.4), (-0.3, -1.6)] {
        let from = came(x, z);
        let bed = (LIES, along);
        let first = BedView::at(bed, 0.0, Some(from));
        assert!((first.eye - from.eye).length() < 1e-9);
        let look = Vec3::from_angles(from.look.0, from.look.1);
        let (ahead, up) = axes(first);
        assert!(between(ahead, look) < 1e-3, "{first:?}");
        assert!(up.y > 0.0 && first.roll.abs() < 1e-3, "{first:?}");
        // Just before the end he lies as one who has lain for long.
        let last = TURNS_FROM + TURNS;
        let near = BedView::at(bed, last - 1e-4, Some(from));
        let still = BedView::at(bed, last, Some(from));
        assert_eq!(still, BedView::at(bed, 900.0, None));
        assert_eq!((still.yaw, still.pitch), (along, STRAIGHT_UP));
        assert!((near.eye - still.eye).length() < 1e-6);
        let (a, b) = (axes(near), axes(still));
        assert!(between(a.0, b.0) < 0.1 && between(a.1, b.1) < 0.1);
      }
    }
  }

  #[test]
  fn r685_the_view_comes_to_the_pillow_first_and_never_jumps() {
    let pillow = LIES + Vec3::new(0.0, 0.0, -PILLOW);
    for (x, z) in [(1.6, 0.4), (-1.6, 1.0), (0.1, 2.6)] {
      let from = came(x, z);
      let view = |ticks| BedView::at((LIES, 0.0), ticks, Some(from));
      // Bent over the pillow he looks at it, with his head upright.
      let bent = view(TURNS_FROM);
      let at = (pillow - bent.eye).normalized();
      let (ahead, up) = axes(bent);
      assert!(between(ahead, at) < 25.0, "{bent:?}");
      assert!(up.y > 0.5, "{bent:?}");
      let mut was = view(0.0);
      for step in 1..=600 {
        let now = view(f64::from(step) / 10.0);
        let (a, b) = (axes(was), axes(now));
        // A tenth of a tick: 200 degrees a second at most.
        assert!(between(a.0, b.0) < 1.0, "{step}: {now:?}");
        assert!((now.eye - was.eye).length() < 0.03, "{step}");
        assert!(now.eye.y - LIES.y > LYING_EYE - 1e-9, "{step}");
        was = now;
      }
    }
  }

  #[test]
  fn r685_he_turns_over_to_the_side_he_came_from() {
    for along in [0.0_f32, 90.0, 180.0, -90.0] {
      let feet = Vec3::from_angles(along, 0.0);
      let side = UP.cross(feet);
      for sign in [1.0, -1.0] {
        let by = side * (1.5 * sign) + feet * 0.4;
        let from = came(by.x, by.z);
        let half = TURNS_FROM + TURNS / 2.0;
        let (ahead, _) = axes(BedView::at((LIES, along), half, Some(from)));
        assert!(ahead.dot(side * sign) > 0.8, "{along}: {ahead:?}");
      }
    }
  }

  #[test]
  fn r685_his_eyes_fall_shut_after_he_has_seen_what_is_over_him() {
    let lies = (TURNS_FROM + TURNS) as u32;
    assert_eq!(BedView::shut(0), 0.0);
    assert_eq!(BedView::shut(lies + 10), 0.0);
    assert!(BedView::shut(80) < 0.35, "{}", BedView::shut(80));
    assert_eq!(BedView::shut(100), 1.0);
    assert_eq!(BedView::shut(900), 1.0);
    for tick in 1..=100 {
      let step = BedView::shut(tick) - BedView::shut(tick - 1);
      assert!((0.0..0.05).contains(&step), "{tick}: {step}");
    }
  }
}
