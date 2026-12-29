//! The command `dragon pose`, which shows the dragon without a fight
//! (docs/dragon_design.md, 6.2, 11.4, 23 and 24.1; R641, R649, R700).
//!
//! It is there to judge her by before anything hangs on her: her body, her
//! cry, and the smile.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;
use haiku_mobs::{DragonFrame, DragonPose, EndSight};

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;
use crate::pose_name::PoseName;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far before him her heart is in the poses of her flight, in blocks
/// (APPROX, R641, R700: 2.5 times as far as before she had grown, so that he
/// sees all of her).
const AWAY: f64 = 50.0;

/// How high over his feet her heart is in these poses, so that no wing
/// reaches into the ground, and in a pass (APPROX, R641).
const OVER_FEET: f64 = 17.5;

/// See `OVER_FEET`.
const PASSES: f64 = 3.8;

/// How far before his eye the tip of her snout is when she lies before him
/// and holds her head level, in blocks (8.2 of the design).
const BEFORE_EYE: f64 = 2.6;

/// How high over the ground her heart is when she lies on it, in blocks. The
/// body of R649 is lower than that of 8.2 of the design.
const RESTS: f64 = DragonFrame::RESTS;

/// The ticks from one beat of her heart to the next, those in which it
/// swells, and those in which it shrinks again (6.1 and 10.6).
const BEAT: (f64, f64, f64) = (22.0, 3.0, 8.0);

/// How far her body is raised when she hangs in the air and cries, in
/// degrees (APPROX, R641).
const HANGS: f64 = 24.0;

/// The reply to `dragon pose off`. Own text (APPROX, R641).
const TAKEN_AWAY: &str = "The dragon is no longer shown";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pose that the command shows (R640). Runtime only.
#[derive(Debug, Default)]
pub(super) struct PoseTrial {
  /// She, where she is shown.
  shown: Option<DragonPose>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Puts the pose of the command into `sight`, in place of the dragon of
  /// the fight. In an open breast her heart beats.
  pub(super) fn show_pose(&self, sight: &mut EndSight, partial: f32) {
    if let Some(pose) = &self.posing.shown {
      let (every, ..) = BEAT;
      let ticks = (self.world.game_time % every as u64) as f64;
      sight.dragon = Some(DragonPose {
        beat: beat_at(ticks + f64::from(partial)),
        ..pose.clone()
      });
    }
  }

  /// `dragon pose` (`dragon_command`): shows her where he looks at this
  /// moment. There she stays, until another pose is asked for or `off`.
  ///
  /// # Errors
  ///
  /// `Failed` when `op` is another sub-command.
  pub(super) fn pose_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    let DragonOp::Pose(name) = op else {
      return Err(CommandError::Failed(format!("{op:?} shows no pose")));
    };
    self.posing.shown = name.map(|name| self.posed(name));
    let text = match name {
      Some(name) => format!("Showing the dragon: {}", name.name()),
      None => TAKEN_AWAY.to_owned(),
    };
    Ok(CommandOutput::line(text))
  }

  /// She in the pose `name`, before him and looking at him. The poses of her
  /// flight are 50 blocks away. In the others she lies before his eyes. One
  /// who flies sees her cry as she does at the end by arrows, hanging in the
  /// air 50 blocks before him.
  fn posed(&self, name: PoseName) -> DragonPose {
    let player = &self.player;
    let (feet, eye) = (player.body.pos, player.eye_pos());
    let look = Vec3::from_angles(player.body.yaw, 0.0);
    let above = |height: f64| Vec3::new(0.0, height, 0.0);
    let pose = match name {
      PoseName::Glide => DragonPose::GLIDE,
      PoseName::Up => DragonPose::UP,
      PoseName::Down => DragonPose::DOWN,
      PoseName::Dive => {
        return DragonPose {
          heart: feet + look * AWAY + above(PASSES),
          ahead: -look,
          shine: 1.0,
          anger: 1.0,
          ..DragonPose::DIVE
        };
      }
      PoseName::Cry if player.abilities.flying => {
        let (sin, cos) = HANGS.to_radians().sin_cos();
        return DragonPose {
          heart: eye + look * AWAY,
          ahead: above(sin) - look * cos,
          ..DragonPose::HANGING_CRY
        };
      }
      PoseName::Lie => DragonPose::DEFEAT,
      PoseName::Cry => DragonPose::LYING_CRY,
      PoseName::Smile => DragonPose::SMILE,
    };
    let lies = matches!(
      name,
      PoseName::Lie | PoseName::Cry | PoseName::Smile
    );
    let heart = if lies {
      // Where her snout would be if she lay with a level head.
      let snout = DragonFrame::of(&DragonPose::LIE).snout();
      feet + look * (BEFORE_EYE + snout.z) + above(RESTS)
    } else {
      feet + look * AWAY + above(OVER_FEET)
    };
    DragonPose {
      heart,
      ahead: -look,
      ..pose
    }
  }
}

/// How far a beat has swollen her heart `ticks` after it began, 0 to 1.
fn beat_at(ticks: f64) -> f64 {
  let (_, swells, shrinks) = BEAT;
  if ticks < swells {
    ticks / swells
  } else {
    (1.0 - (ticks - swells) / shrinks).max(0.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::DimensionId;

  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;

  /// Where he stands in these tests.
  const FEET: Vec3 = Vec3::new(40.5, 90.0, -12.5);

  /// A session in the End under a scratch folder of the name `tag`, he at
  /// `FEET` with a look to the east that is turned downward.
  fn there(tag: &str) -> (std::path::PathBuf, Session) {
    let dir = scratch(tag);
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    stand(&mut session, FEET);
    session.player.body.yaw = -90.0;
    session.player.body.pitch = 35.0;
    session.player.abilities.flying = false;
    (dir, session)
  }

  /// What the command shows for `name`.
  fn shown(session: &mut Session, name: PoseName) -> DragonPose {
    let op = DragonOp::Pose(Some(name));
    let told = session.dragon_command(op).expect("she is shown");
    assert!(told.lines[0].ends_with(name.name()), "{told:?}");
    let sight = session.end_sight(0.0).expect("it is the End");
    sight.dragon.expect("she is there")
  }

  #[test]
  fn r641_a_pose_of_her_flight_stands_50_blocks_before_him() {
    let (dir, mut session) = there("r641_flight");
    let east = Vec3::new(1.0, 0.0, 0.0);
    for name in
      [PoseName::Glide, PoseName::Up, PoseName::Down, PoseName::Dive]
    {
      let pose = shown(&mut session, name);
      let off = pose.heart - FEET;
      assert!((off.x - 50.0).abs() < 1e-5, "{name:?}: {off:?}");
      assert!(off.z.abs() < 1e-5, "{name:?}: {off:?}");
      assert!((pose.ahead + east).length() < 1e-6, "she looks at him");
      // No part of her wings is in the ground on which he stands.
      let frame = DragonFrame::of(&pose);
      for hand in frame.hands {
        assert!(hand.origin.y > FEET.y, "{name:?}");
      }
    }
    assert_eq!(shown(&mut session, PoseName::Dive).shine, 1.0);
    // It goes away with the command, and out of the picture.
    let off = session.dragon_command(DragonOp::Pose(None));
    assert_eq!(off.expect("she goes").lines, [TAKEN_AWAY]);
    let sight = session.end_sight(0.0).expect("it is the End");
    assert!(sight.dragon.is_none());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r641_she_lies_before_his_eyes_where_he_looked() {
    let (dir, mut session) = there("r641_lies");
    let lost = shown(&mut session, PoseName::Lie);
    assert!((lost.heart.y - FEET.y - RESTS).abs() < 1e-9);
    assert_eq!((lost.face.bow, lost.glow), (1.0, 0.0));
    // With a level head the tip of her snout is 2.6 blocks before his eye
    // and 2.1 over it: so large is she (R700).
    let level = DragonPose {
      heart: lost.heart,
      ahead: lost.ahead,
      ..DragonPose::LIE
    };
    let tip = DragonFrame::of(&level).snout() - session.player.eye_pos();
    assert!((tip.x - 2.6).abs() < 1e-5, "{tip:?}");
    assert!(tip.z.abs() < 0.08, "{tip:?}");
    assert!((tip.y - 2.1).abs() < 0.2, "{tip:?}");
    // She stays there when he looks elsewhere.
    session.player.body.yaw = 10.0;
    let sight = session.end_sight(0.5).expect("it is the End");
    assert_eq!(sight.dragon.expect("she is there").heart, lost.heart);
    // Asked again, she lies where he looks now.
    let cry = shown(&mut session, PoseName::Cry);
    assert!(cry.heart.z > FEET.z + 8.0, "{:?}", cry.heart);
    assert_eq!((cry.face.jaw, cry.glow, cry.anger), (1.0, 1.0, 0.0));
    let smile = shown(&mut session, PoseName::Smile);
    assert_eq!(smile.heart, cry.heart);
    let face = smile.face;
    assert_eq!((face.corners, face.lids, face.tilt), (1.0, 1.0, 1.0));
    assert_eq!((face.bow, smile.glow, smile.anger), (0.0, 0.0, 0.0));
    // One who flies sees the cry as it is in the air.
    session.player.abilities.flying = true;
    let high = shown(&mut session, PoseName::Cry);
    let away = high.heart - session.player.eye_pos();
    assert!((away.length() - 50.0).abs() < 1e-5, "{away:?}");
    assert!(high.ahead.y > 0.3 && high.glow == 1.0);
    assert_eq!(high.anger, 1.0, "the night is still in her");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r649_he_sees_her_smile_from_the_side_and_near() {
    // He looks at her from the south, on the ground that she lies on.
    let level = DragonFrame::of(&DragonPose::LIE).snout();
    let pose = DragonPose {
      heart: Vec3::new(0.0, RESTS, 0.0),
      ..DragonPose::SMILE
    };
    let frame = DragonFrame::of(&pose);
    let (skull, unit) = (&frame.skull, DragonFrame::UNIT);
    let [right, left] = frame.eyes();
    // The eye of one who stands is 1.62 over his feet, and of one who sneaks
    // 1.27.
    for height in [1.62, 1.27] {
      let eye = Vec3::new(0.0, height, level.z + BEFORE_EYE);
      // The middle of her head, and the corner of her mouth.
      let middle = skull.at(Vec3::new(0.0, 0.0, 17.0));
      let corner = skull.at(Vec3::new(6.6, -0.4, 0.0));
      for (name, place) in
        [("eye", left), ("middle", middle), ("mouth", corner)]
      {
        let far = (place - eye).length();
        assert!((4.0..7.5).contains(&far), "{name}: {far}");
      }
      assert!((4.5..6.0).contains(&(middle - eye).length()));
      // Her left side is turned to him, and the face lies across his look.
      let toward = (eye - middle).normalized();
      let side = skull.left.dot(toward) / unit;
      assert!(side > 0.75, "{side}: he sees the side of her head");
      // It is on that side that the head is raised.
      assert!(skull.left.y > 0.0, "she tilts it");
      let nearer = (right - eye).length() - (left - eye).length();
      assert!(nearer > 0.4, "{nearer}: it is her left eye that he sees");
    }
    // No ball round her comes near to him.
    let him = Vec3::new(0.0, 1.0, level.z + BEFORE_EYE);
    for (middle, reach) in frame.balls() {
      assert!((middle - him).length() > reach + 2.0, "{middle:?}");
    }
  }

  #[test]
  fn r649_she_lies_on_the_ground_and_not_in_it() {
    let lies = |pose: DragonPose| DragonPose {
      heart: Vec3::new(0.0, RESTS, 0.0),
      ..pose
    };
    let all =
      [DragonPose::DEFEAT, DragonPose::SMILE, DragonPose::LYING_CRY];
    for pose in all.map(lies) {
      let frame = DragonFrame::of(&pose);
      let chin = frame.jaw.at(Vec3::new(0.0, -2.0, 33.0));
      assert!(chin.y > 0.0, "{chin:?}");
      for hand in &frame.hands {
        // The claws hang some 4 units under the wrist.
        let claw = hand.at(Vec3::new(0.0, -4.0, 36.0));
        assert!(claw.y > -0.25, "{claw:?}");
      }
    }
  }

  #[test]
  fn r641_her_heart_beats_once_in_22_ticks() {
    assert_eq!((beat_at(0.0), beat_at(3.0)), (0.0, 1.0));
    assert!((beat_at(7.0) - 0.5).abs() < 1e-12);
    assert_eq!((beat_at(11.0), beat_at(21.9)), (0.0, 0.0));
  }
}
