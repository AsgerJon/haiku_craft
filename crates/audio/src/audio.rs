//! Audio: the sound handle the game holds (architecture R379, R381,
//! R452, and R461).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::path::Path;

use haiku_core::Vec3;

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::device_output::DeviceOutput;
use crate::footstep::Footstep;
use crate::listener::Listener;
use crate::sound::Sound;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sound handle: it plays the footsteps on the default output device,
/// or it accepts every footstep and plays none.
///
/// The window builds one handle at start and keeps it for the whole run,
/// because dropping a device-backed handle closes the device. Opening
/// never falls back to the silent handle: `--no-audio` chooses that.
pub enum Audio {
  /// No output. Every footstep is accepted and nothing plays
  /// (`--no-audio`).
  Silent,
  /// The default output device, open and ready to mix the footsteps. It
  /// is boxed so the enum stays small next to `Silent` (clippy
  /// large_enum_variant).
  Device(Box<DeviceOutput>),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Audio {
  /// The silent handle, which accepts every footstep and plays nothing.
  pub fn silent() -> Audio {
    Audio::Silent
  }

  /// Loads the footstep clips of the folder `steps`, then opens the
  /// default output device (R452). The folder is the caller's choice.
  ///
  /// # Errors
  ///
  /// `AudioError::StepPack` when a footstep clip does not load, and
  /// `AudioError::DeviceOpen` when the default device does not open.
  pub fn open_default(steps: &Path) -> Result<Audio, AudioError> {
    Audio::open_with(|| DeviceOutput::open_default(steps))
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

  /// Starts the footstep `step` at `source`, as heard by `listener`: the
  /// step's gain applies before the stereo levels of the source (R385).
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

  /// Starts the sound of `action` on a block of `group` at `source`, as
  /// heard by `listener` (R523). `pick` is the count of sounds played so
  /// far, which picks the clip. The silent handle accepts it and does
  /// nothing.
  pub fn play_block_at(
    &self,
    block: (BlockSound, BlockAction),
    pick: u64,
    source: Vec3,
    listener: &Listener,
  ) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => {
        output.play_block_at(block, pick, source, listener);
      }
    }
  }

  /// Starts `sound` at `source`, as heard by `listener` (R523). `pick`
  /// is the count of sounds played so far, which picks the clip. The
  /// silent handle accepts it and does nothing.
  pub fn play_sound_at(
    &self,
    sound: Sound,
    pick: u64,
    source: Vec3,
    listener: &Listener,
  ) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => {
        output.play_sound_at(sound, pick, source, listener);
      }
    }
  }

  /// Sets the loudness of the wind that the player hears in a glide, from
  /// 0, which stops it, to 1 (R558). The silent handle does nothing.
  pub fn set_wind(&self, level: f32) {
    match self {
      Audio::Silent => {}
      Audio::Device(output) => output.set_wind(level),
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
  use crate::footstep::Gait;
  use crate::step_set::StepSet;
  use std::cell::Cell;

  /// A footstep of stone at step 1, at the given gain.
  fn stone_step(gain: f32) -> Footstep {
    Footstep {
      family: StepSet::Stone,
      gait: Gait::Walk,
      step: 1,
      gain,
      pitch: 1.0,
    }
  }

  #[test]
  fn r379_the_silent_handle_is_silent() {
    assert!(Audio::silent().is_silent());
  }

  #[test]
  fn r385_the_silent_handle_accepts_a_footstep() {
    let audio = Audio::silent();
    let listener = Listener::new(Vec3::ZERO, 0.0);
    audio.play_footstep_at(
      stone_step(0.15),
      Vec3::new(0.0, 0.0, 1.0),
      &listener,
    );
    assert!(audio.is_silent());
  }

  #[test]
  fn r381_the_silent_handle_ignores_positions() {
    let audio = Audio::silent();
    let listener = Listener::new(Vec3::ZERO, 0.0);
    let sources = [
      Vec3::new(0.0, 0.0, 4.0),
      Vec3::new(-4.0, 0.0, 0.0),
      Vec3::new(1.0e6, 0.0, 0.0),
    ];
    for source in sources {
      audio.play_footstep_at(stone_step(0.15), source, &listener);
    }
    assert!(audio.is_silent());
  }

  #[test]
  fn r452_a_missing_step_folder_fails_before_the_device() {
    let missing = Path::new("no/such/footstep/folder");
    match Audio::open_default(missing) {
      Err(AudioError::StepPack { path, .. }) => {
        assert!(path.starts_with(missing), "{}", path.display());
      }
      Err(e) => panic!("the wrong error: {e}"),
      Ok(_) => panic!("a missing folder must not open"),
    }
  }

  #[test]
  fn r523_the_silent_handle_accepts_block_sounds_and_effects() {
    let audio = Audio::silent();
    let listener = Listener::new(Vec3::ZERO, 0.0);
    let at = Vec3::new(0.0, 0.0, 2.0);
    let block = (BlockSound::Stone, BlockAction::Break);
    audio.play_block_at(block, 1, at, &listener);
    audio.play_sound_at(Sound::Eat, 2, at, &listener);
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
