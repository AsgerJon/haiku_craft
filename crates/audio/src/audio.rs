//! Audio: the sound handle the game holds (architecture R379, R381, and
//! R387).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

use haiku_core::Vec3;

use crate::audio_error::AudioError;
use crate::device_output::DeviceOutput;
use crate::footstep::Footstep;
use crate::listener::Listener;
use crate::sound::Sound;
use crate::surroundings::Surroundings;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sound handle: it plays on the default output device, or it accepts
/// every sound and plays none.
///
/// The window builds one handle at start and keeps it for the whole run,
/// because dropping a device-backed handle closes the device. Opening
/// never falls back to the silent handle: `--no-audio` chooses that.
pub enum Audio {
  /// No output. Every sound is accepted and nothing plays (`--no-audio`).
  Silent,
  /// The default output device, open and ready to mix sounds. It is boxed
  /// so the enum stays small next to `Silent` (clippy large_enum_variant).
  Device(Box<DeviceOutput>),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Audio {
  /// The silent handle, which accepts every sound and plays nothing.
  pub fn silent() -> Audio {
    Audio::Silent
  }

  /// Opens the default output device.
  ///
  /// # Errors
  ///
  /// `AudioError::DeviceOpen` when the default device does not open.
  pub fn open_default() -> Result<Audio, AudioError> {
    Audio::open_with(DeviceOutput::open_default)
  }

  /// Opens the output with `opener`, which is called exactly once. Its
  /// error is returned as it is.
  ///
  /// # Errors
  ///
  /// The error that `opener` returns.
  pub fn open_with<F>(opener: F) -> Result<Audio, AudioError>
  where
    F: FnOnce() -> Result<DeviceOutput, AudioError>,
  {
    opener().map(|output| Audio::Device(Box::new(output)))
  }

  /// Whether this handle plays nothing.
  pub fn is_silent(&self) -> bool {
    matches!(self, Audio::Silent)
  }

  /// Starts `sound` now, centred at full volume in both channels (R381).
  /// The silent handle accepts it and does nothing.
  pub fn play(&self, sound: Sound) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => output.play(sound),
    }
  }

  /// Starts `sound` at `source`, as heard by `listener`: panned by the
  /// source's bearing and fading with its distance (R381). A source
  /// beyond the audible range plays nothing. The silent handle ignores
  /// the position and does nothing.
  pub fn play_at(&self, sound: Sound, source: Vec3, listener: &Listener) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => output.play_at(sound, source, listener),
    }
  }

  /// Starts the footstep `step` at `source`, as heard by `listener`: the
  /// step's gain applies before the stereo levels of `play_at` (R385).
  /// The silent handle accepts it and does nothing.
  pub fn play_footstep_at(
    &self,
    step: Footstep,
    source: Vec3,
    listener: &Listener,
  ) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => {
        output.play_footstep_at(step, source, listener)
      }
    }
  }

  /// Sets the ambient loop for `place`, the surroundings of the player
  /// this tick (R387, R384). The loop plays until the choice changes, and
  /// it fades between loops over 40 ticks (L6339). Call it once a tick.
  /// The silent handle accepts the call and plays nothing.
  pub fn set_ambient(&self, place: Surroundings) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => output.set_ambient(place),
    }
  }

  /// The number of ambient loops that play now (R387). The silent handle
  /// plays none, so it returns 0.
  pub fn ambient_loops(&self) -> usize {
    match self {
      Audio::Silent => 0,
      Audio::Device(output) => output.ambient_loops(),
    }
  }
}

// The device sink has no useful text, so the handle names only its
// variant (R380). The session derives `Debug` and holds the handle.
impl fmt::Debug for Audio {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Audio::Silent => f.write_str("Audio::Silent"),
      Audio::Device(_) => f.write_str("Audio::Device"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::cell::Cell;

  #[test]
  fn r379_the_silent_handle_accepts_every_sound() {
    let audio = Audio::silent();
    for sound in Sound::ALL {
      audio.play(sound);
    }
    assert_eq!(Sound::ALL.len(), Sound::COUNT);
    assert!(audio.is_silent());
  }

  #[test]
  fn r379_the_silent_handle_is_silent() {
    assert!(Audio::silent().is_silent());
  }

  #[test]
  fn r385_the_silent_handle_accepts_a_footstep() {
    use crate::step_set::StepSet;
    let audio = Audio::silent();
    let step = Footstep {
      sound: StepSet::Stone.sound(0),
      gain: 0.15,
      pitch: 1.0,
    };
    let listener = Listener::new(Vec3::ZERO, 0.0);
    audio.play_footstep_at(step, Vec3::new(0.0, 0.0, 1.0), &listener);
    assert!(audio.is_silent());
  }

  #[test]
  fn r387_the_silent_handle_starts_no_loop() {
    let audio = Audio::silent();
    let rain = Surroundings {
      desert: false,
      depth: 0,
      sky_light: 15,
      rain: 1.0,
    };
    let cave = Surroundings {
      desert: false,
      depth: 10,
      sky_light: 0,
      rain: 0.0,
    };
    for _ in 0..3 {
      audio.set_ambient(rain);
    }
    audio.set_ambient(cave);
    assert_eq!(audio.ambient_loops(), 0);
    assert!(audio.is_silent());
  }

  #[test]
  fn r381_the_silent_handle_ignores_positions() {
    let audio = Audio::silent();
    let listener = Listener::new(Vec3::ZERO, 0.0);
    audio.play_at(Sound::Hurt, Vec3::new(0.0, 0.0, 4.0), &listener);
    audio.play_at(Sound::Hurt, Vec3::new(-4.0, 0.0, 0.0), &listener);
    audio.play_at(Sound::Hurt, Vec3::new(1.0e6, 0.0, 0.0), &listener);
    assert!(audio.is_silent());
  }

  #[test]
  fn r379_an_injected_open_failure_is_the_error() {
    let expected = AudioError::DeviceOpen {
      reason: "no device".to_string(),
    };
    let result = Audio::open_with(|| Err(expected.clone()));
    match result {
      Err(e) => assert_eq!(e, expected),
      Ok(_) => panic!("a failed open must not give a handle"),
    }
  }

  #[test]
  fn r380_the_handle_debugs_by_its_variant() {
    assert_eq!(format!("{:?}", Audio::silent()), "Audio::Silent");
  }

  #[test]
  fn r379_the_opener_runs_exactly_once() {
    let calls = Cell::new(0_u32);
    let result = Audio::open_with(|| {
      calls.set(calls.get() + 1);
      Err(AudioError::DeviceOpen {
        reason: "none".to_string(),
      })
    });
    assert!(result.is_err());
    assert_eq!(calls.get(), 1);
  }
}
