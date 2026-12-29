//! Which music the story of the dragon has at which moment, and how fast one
//! goes over into the other (docs/dragon_design.md, 10.2; R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{MusicCue, MusicTrack};
use haiku_core::{DragonAct, TICKS_PER_SECOND};

use super::score_time::ScoreTime;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of her coming at which the music begins, with the first beam
/// (docs/dragon_design.md, 10.2; APPROX, as is every figure here).
const BEGINS_AT: u32 = 40;

/// The tick of the wreck at which that of the fall begins: once the island
/// has burst and the noise goes down, since its first notes are soft (R705).
pub(super) const FALL_AT: u32 = 80;

/// The level of the music for one who is in a tower, for one who hears the
/// clock of a crystal, and for one who is dead.
const IN_A_TOWER: f32 = 0.6;

/// See `IN_A_TOWER`.
const UNDER_THE_CLOCK: f32 = 0.35;

/// See `IN_A_TOWER`.
const FOR_THE_DEAD: f32 = 0.35;

/// The pitch of her anger with two parts of her heart left, and with one:
/// one half step and two over that of the track.
const LAST_PITCHES: (f32, f32) = (1.189, 1.260);

/// The seconds in which the tracks rise when they begin: that of the fight,
/// of her anger and of the fall, whose first notes are soft by themselves.
const RISES: [f32; 3] = [1.5, 1.0, 0.1];

/// The seconds in which they end: the fight as the lock breaks, her anger
/// with the last hit, which is silence at once, and the fall when he leaves.
const ENDS: [f32; 3] = [0.5, 0.1, 2.0];

/// The seconds in which the music sinks and in which it comes back, and
/// those in which it changes its pitch.
const GLIDES: (f32, f32, f32) = (2.0, 4.0, 2.0);

/// The ticks for which the cue of the fall is given beyond its length, for
/// what a player who is behind has not played yet (APPROX, R647).
const SPARE: u32 = 60;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The ticks from the beginning of the music of the fall until it is over.
/// In a pause it goes on, so it may be over sooner.
pub(super) fn fall_ticks() -> u32 {
  let ticks = MusicTrack::Fall.seconds() * TICKS_PER_SECOND as f32;
  ticks as u32 + SPARE
}

/// The music of the story at `time`, or `None` for silence. `inside` says
/// whether he is in a tower that stands, `dead` whether he is dead, and
/// `falls` whether the music of the fall has begun and is not over.
pub(super) fn cue_of(
  time: &ScoreTime,
  inside: bool,
  dead: bool,
  falls: bool,
) -> Option<MusicCue> {
  let rules = match time.act {
    DragonAct::Coming => time.clock >= BEGINS_AT,
    DragonAct::Circling => true,
    _ => false,
  };
  let cue = match time.act {
    _ if rules => {
      let level = if time.is_ticking() {
        UNDER_THE_CLOCK
      } else if inside {
        IN_A_TOWER
      } else {
        1.0
      };
      MusicCue {
        level,
        ..MusicCue::of(MusicTrack::Fight)
      }
    }
    DragonAct::Angry => {
      let own = MusicCue::of(MusicTrack::Anger);
      let (two, one) = LAST_PITCHES;
      let pitch = match time.hearts {
        0 | 1 => one,
        2 => two,
        _ => own.pitch,
      };
      MusicCue { pitch, ..own }
    }
    DragonAct::Falling | DragonAct::Gone if falls => {
      MusicCue::of(MusicTrack::Fall)
    }
    _ => return None,
  };
  let most = if dead { FOR_THE_DEAD } else { 1.0 };
  Some(MusicCue {
    level: cue.level.min(most),
    ..cue
  })
}

/// The seconds in which the music `from` goes over into `to`.
pub(super) fn fade_of(from: Option<MusicCue>, to: Option<MusicCue>) -> f32 {
  let (sinks, comes_back, turns) = GLIDES;
  match (from, to) {
    (None, None) => 0.0,
    (Some(old), None) => ENDS[old.track.index()],
    (Some(old), Some(new)) if old.track == new.track => {
      if new.pitch != old.pitch {
        turns
      } else if new.level > old.level {
        comes_back
      } else {
        sinks
      }
    }
    (_, Some(new)) => RISES[new.track.index()],
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::{DragonRecord, Tower, TowerStage};

  /// The tick `clock` of the act `act`, with `hearts` parts of her heart.
  fn at(act: DragonAct, clock: u32, hearts: u8) -> ScoreTime {
    ScoreTime::of(&DragonRecord {
      act,
      clock,
      hearts,
      ..DragonRecord::default()
    })
  }

  /// The track and the level that one hears who is alive and outside.
  fn heard(time: &ScoreTime) -> Option<(MusicTrack, f32, f32)> {
    let cue = cue_of(time, false, false, time.clock >= FALL_AT)?;
    Some((cue.track, cue.level, cue.pitch))
  }

  #[test]
  fn r647_each_state_of_the_table_has_its_music() {
    use DragonAct::*;
    let fight = Some((MusicTrack::Fight, 1.0, 1.0));
    let fall = Some((MusicTrack::Fall, 1.0, 1.0));
    let anger = |pitch: f32| Some((MusicTrack::Anger, 1.0, pitch));
    for (act, clock, hearts, wanted) in [
      (Unmet, 0, 6, None),
      (Coming, 39, 6, None),
      (Coming, 40, 6, fight),
      (Circling, 0, 6, fight),
      (LockBreaks, 0, 6, None),
      (LockBreaks, 79, 5, None),
      (Angry, 0, 6, anger(1.122)),
      (Angry, 0, 3, anger(1.122)),
      (Angry, 0, 2, anger(1.189)),
      (Angry, 0, 1, anger(1.260)),
      (ByArrows, 0, 0, None),
      (ByArrows, 249, 0, None),
      (ByHand, 190, 0, None),
      (Falling, FALL_AT - 1, 0, None),
      (Falling, FALL_AT, 0, fall),
    ] {
      assert_eq!(heard(&at(act, clock, hearts)), wanted, "{act:?} {clock}");
    }
    let gone = at(Gone, 0, 0);
    let cue = cue_of(&gone, false, false, true).expect("it goes on");
    assert_eq!(cue, MusicCue::of(MusicTrack::Fall));
    assert_eq!(cue_of(&gone, false, false, false), None, "after a load");
    assert!(fall_ticks() > 6_263 && fall_ticks() < 6_400);
  }

  #[test]
  fn r647_the_music_steps_back_in_a_tower_under_a_clock_and_for_the_dead() {
    let level = |time: &ScoreTime, inside: bool, dead: bool| {
      cue_of(time, inside, dead, false).expect("there is music").level
    };
    let mut time = at(DragonAct::Circling, 0, 6);
    assert_eq!(level(&time, true, false), 0.6);
    assert_eq!(level(&time, true, true), 0.35);
    time.towers[2] = Tower {
      stage: TowerStage::Broken,
      clock: 75,
      struck: 0,
    };
    assert_eq!(level(&time, false, false), 1.0, "it still falls");
    time.towers[2].clock = 76;
    assert_eq!(level(&time, false, false), 0.35);
    assert_eq!(level(&time, true, false), 0.35);
    let angry = at(DragonAct::Angry, 0, 4);
    assert_eq!(level(&angry, false, false), 1.0);
    assert_eq!(level(&angry, false, true), 0.35);
  }

  #[test]
  fn r647_the_silence_after_the_last_hit_comes_at_once() {
    let fight = MusicCue::of(MusicTrack::Fight);
    let low = MusicCue {
      level: 0.35,
      ..fight
    };
    let anger = MusicCue::of(MusicTrack::Anger);
    let last = MusicCue {
      pitch: 1.26,
      ..anger
    };
    let fall = MusicCue::of(MusicTrack::Fall);
    for (from, to, seconds) in [
      (None, Some(fight), 1.5),
      (Some(fight), Some(low), 2.0),
      (Some(low), Some(fight), 4.0),
      (Some(fight), None, 0.5),
      (None, Some(anger), 1.0),
      (Some(anger), Some(last), 2.0),
      (Some(last), None, 0.1),
      (None, Some(fall), 0.1),
    ] {
      assert_eq!(fade_of(from, to), seconds, "{from:?} to {to:?}");
    }
  }
}
