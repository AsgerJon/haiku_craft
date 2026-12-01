//! The ambient loops that play, and their gains, tick by tick (R387).
//!
//! Each tick the track reads the surroundings and takes the loop that
//! `AmbientChoice` picks (R384). It moves the fader one step toward that
//! choice, then returns the changes for the output. A loop the choice
//! newly picks starts. Every playing loop has its gain set, so the fade
//! runs over `FADE_TICKS` (L6339). A loop that has faded to a gain of 0
//! stops. A loop still playing is never started again, so a steady place
//! rebuilds nothing.
//!
//! A loop starts from its first sample each time it starts (APPROX: the
//! spec gives no phase rule). A loop that the choice picks again while
//! it fades out keeps playing and rises from its current gain (a choice:
//! the spec gives no rule for a loop that returns mid-fade). The track
//! needs no device, so its rules are tested here.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::ambient_choice::AmbientChoice;
use crate::loop_command::LoopCommand;
use crate::loop_fader::LoopFader;
use crate::sound::Sound;
use crate::surroundings::Surroundings;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ambient loops that play, and the fader that sets their gains.
///
/// The track starts with no loop playing. `update` is called once a tick
/// and is the only place a loop starts or stops, so the output follows
/// the returned commands exactly.
#[derive(Debug)]
pub(crate) struct AmbientTrack {
  /// The gain of every loop, moved one step toward the choice per tick.
  fader: LoopFader,
  /// The loops playing now, in the order they started (R387).
  playing: Vec<Sound>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl AmbientTrack {
  /// A track with no loop playing.
  pub(crate) fn new() -> AmbientTrack {
    AmbientTrack {
      fader: LoopFader::new(),
      playing: Vec::new(),
    }
  }

  /// Moves the track one tick toward the choice for `place` and returns
  /// the changes to the output, in the order they must be applied.
  ///
  /// A start comes before the gains, so a new loop has its gain set on
  /// the tick it starts. A stop is the last change for its loop.
  pub(crate) fn update(&mut self, place: Surroundings) -> Vec<LoopCommand> {
    let choice = AmbientChoice::choose(place);
    self.fader.step(choice);
    let mut commands = Vec::new();
    if let Some(sound) = choice.sound {
      if !self.playing.contains(&sound) {
        self.playing.push(sound);
        commands.push(LoopCommand::Start(sound));
      }
    }
    let fader = &self.fader;
    self.playing.retain(|sound| {
      let gain = fader.gain(*sound);
      if choice.sound != Some(*sound) && gain == 0.0 {
        commands.push(LoopCommand::Stop(*sound));
        return false;
      }
      commands.push(LoopCommand::Gain {
        sound: *sound,
        gain,
      });
      true
    });
    commands
  }
}

impl Default for AmbientTrack {
  fn default() -> AmbientTrack {
    AmbientTrack::new()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::loop_fader::FADE_TICKS;

  /// Open plains at the surface with the given sky light and rain.
  fn open(sky_light: u8, rain: f32) -> Surroundings {
    Surroundings {
      desert: false,
      depth: 0,
      sky_light,
      rain,
    }
  }

  /// A cave cell: no sky light, 10 blocks below the surface.
  fn cave() -> Surroundings {
    Surroundings {
      desert: false,
      depth: 10,
      sky_light: 0,
      rain: 0.0,
    }
  }

  /// How many times `sound` starts in `commands`.
  fn starts(commands: &[LoopCommand], sound: Sound) -> usize {
    commands
      .iter()
      .filter(|c| **c == LoopCommand::Start(sound))
      .count()
  }

  /// How many times `sound` stops in `commands`.
  fn stops(commands: &[LoopCommand], sound: Sound) -> usize {
    commands
      .iter()
      .filter(|c| **c == LoopCommand::Stop(sound))
      .count()
  }

  /// The gain `sound` is set to in `commands`, if it is set.
  fn gain_of(commands: &[LoopCommand], sound: Sound) -> Option<f32> {
    commands.iter().find_map(|c| match *c {
      LoopCommand::Gain { sound: s, gain } if s == sound => Some(gain),
      _ => None,
    })
  }

  #[test]
  fn r387_a_new_track_plays_nothing() {
    let track = AmbientTrack::new();
    assert!(track.playing.is_empty());
    assert!(AmbientTrack::default().playing.is_empty());
  }

  #[test]
  fn r387_silence_from_silence_emits_nothing() {
    let mut track = AmbientTrack::new();
    let silent = open(15, 0.0);
    for _ in 0..FADE_TICKS {
      assert!(track.update(silent).is_empty());
    }
  }

  #[test]
  fn r387_the_choice_follows_the_surroundings() {
    let mut track = AmbientTrack::new();
    for _ in 0..FADE_TICKS {
      track.update(cave());
    }
    assert_eq!(track.playing, [Sound::CaveDrone]);
    track.update(open(15, 1.0));
    assert_eq!(track.playing, [Sound::CaveDrone, Sound::RainLoop]);
    for _ in 0..(2 * FADE_TICKS) {
      track.update(open(15, 1.0));
    }
    assert_eq!(track.playing, [Sound::RainLoop]);
  }

  #[test]
  fn r387_a_steady_place_starts_its_loop_once() {
    let mut track = AmbientTrack::new();
    let mut count = 0;
    for _ in 0..(2 * FADE_TICKS) {
      let commands = track.update(open(15, 1.0));
      count += starts(&commands, Sound::RainLoop);
    }
    assert_eq!(count, 1);
  }

  #[test]
  fn r387_a_change_starts_the_new_loop_and_fades_the_old_one() {
    let mut track = AmbientTrack::new();
    for _ in 0..FADE_TICKS {
      track.update(cave());
    }
    let first = track.update(open(15, 1.0));
    assert_eq!(starts(&first, Sound::RainLoop), 1);
    assert_eq!(starts(&first, Sound::CaveDrone), 0);
    let cave_gain = gain_of(&first, Sound::CaveDrone);
    let cave_gain = cave_gain.expect("the old loop fades");
    let rain_gain = gain_of(&first, Sound::RainLoop);
    let rain_gain = rain_gain.expect("the new loop has a gain");
    assert!(cave_gain > 0.0 && cave_gain < 1.0, "{cave_gain}");
    assert!(rain_gain > 0.0 && rain_gain < 1.0, "{rain_gain}");
    let mut stopped = stops(&first, Sound::CaveDrone);
    for _ in 1..(2 * FADE_TICKS) {
      let commands = track.update(open(15, 1.0));
      stopped += stops(&commands, Sound::CaveDrone);
    }
    assert_eq!(stopped, 1);
    assert_eq!(track.playing, [Sound::RainLoop]);
  }

  #[test]
  fn r387_the_fades_are_monotonic_and_stay_within_zero_and_one() {
    let mut track = AmbientTrack::new();
    for _ in 0..(2 * FADE_TICKS) {
      track.update(cave());
    }
    let mut cave_gains = Vec::new();
    let mut rain_gains = Vec::new();
    for _ in 0..(2 * FADE_TICKS) {
      let commands = track.update(open(15, 1.0));
      if let Some(gain) = gain_of(&commands, Sound::CaveDrone) {
        cave_gains.push(gain);
      }
      if let Some(gain) = gain_of(&commands, Sound::RainLoop) {
        rain_gains.push(gain);
      }
    }
    assert!(!cave_gains.is_empty() && !rain_gains.is_empty());
    assert!(cave_gains.windows(2).all(|w| w[1] <= w[0]), "{cave_gains:?}");
    assert!(rain_gains.windows(2).all(|w| w[1] >= w[0]), "{rain_gains:?}");
    for gain in cave_gains.iter().chain(&rain_gains) {
      assert!((0.0..=1.0).contains(gain), "{gain}");
    }
    assert_eq!(rain_gains.last(), Some(&1.0));
  }

  #[test]
  fn r387_a_loop_sets_its_gain_to_the_choice_level() {
    let mut track = AmbientTrack::new();
    let desert = Surroundings {
      desert: true,
      depth: 0,
      sky_light: 15,
      rain: 0.0,
    };
    for _ in 0..(2 * FADE_TICKS) {
      track.update(desert);
    }
    let commands = track.update(desert);
    let level = AmbientChoice::choose(desert).level;
    assert_eq!(gain_of(&commands, Sound::WindLoop), Some(level));
  }

  #[test]
  fn r387_a_silent_place_stops_every_loop_after_its_fade() {
    let mut track = AmbientTrack::new();
    for _ in 0..(2 * FADE_TICKS) {
      track.update(cave());
    }
    let mut stopped = 0;
    for _ in 0..(2 * FADE_TICKS) {
      let commands = track.update(open(15, 0.0));
      stopped += stops(&commands, Sound::CaveDrone);
    }
    assert_eq!(stopped, 1);
    assert!(track.playing.is_empty());
  }

  #[test]
  fn r387_a_loop_picked_again_mid_fade_is_not_restarted() {
    let mut track = AmbientTrack::new();
    for _ in 0..FADE_TICKS {
      track.update(cave());
    }
    for _ in 0..5 {
      track.update(open(15, 1.0));
    }
    let back = track.update(cave());
    assert_eq!(starts(&back, Sound::CaveDrone), 0);
    assert!(track.playing.contains(&Sound::CaveDrone));
    // The cave level at depth 10 is below 1 (R384), so the returning
    // loop rises from its faded gain to that level and no further.
    let level = AmbientChoice::choose(cave()).level;
    let mut previous = 0.0_f32;
    for _ in 0..FADE_TICKS {
      let commands = track.update(cave());
      let gain = gain_of(&commands, Sound::CaveDrone);
      let gain = gain.expect("the returning loop has a gain");
      assert!(gain >= previous, "{gain} after {previous}");
      assert!(gain <= level, "{gain} above {level}");
      previous = gain;
    }
    assert_eq!(previous, level);
  }
}
