//! DeviceOutput: the open default output device and the sounds it plays
//! in stereo (architecture R379 and R381), and the ambient loops it
//! plays and fades (R387). The rodio types stay inside this file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::RefCell;
use std::num::NonZero;

use haiku_core::Vec3;
use rodio::buffer::SamplesBuffer;
use rodio::{
  ChannelCount, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink,
  Player, SampleRate, Source,
};

use crate::ambient_track::AmbientTrack;
use crate::audio_error::AudioError;
use crate::footstep::Footstep;
use crate::gains::Gains;
use crate::listener::Listener;
use crate::loop_command::LoopCommand;
use crate::sound::Sound;
use crate::sound_bank::SoundBank;
use crate::surroundings::Surroundings;
use crate::synth::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The channel count of the device output: two, for stereo (R381).
///
/// The spec's directional audio setting that is off is classic stereo
/// (L6259; the setting itself is at L5753), so the output has a left and
/// a right channel. The sounds are mono in the bank (R378) and are mixed
/// into these two channels.
const CHANNEL_COUNT: u16 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The open default output device, with the bank of sounds it plays.
///
/// Dropping it closes the device, so its owner keeps it alive for the
/// whole run. The default device is the "System Default" of the options
/// (L5751, L6259); a device picker is not built (R379 gap).
pub struct DeviceOutput {
  /// The rodio sink that holds the device open and mixes the sounds.
  sink: MixerDeviceSink,
  /// Every sound, rendered once when the device opens.
  bank: SoundBank,
  /// The ambient loops that play and their gains, decided each tick
  /// (R387).
  track: RefCell<AmbientTrack>,
  /// The player of each playing loop, in the order the loops started.
  /// Dropping a player stops its loop (R387).
  loops: RefCell<Vec<(Sound, Player)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DeviceOutput {
  /// Opens the default output device in stereo and renders the sound
  /// bank.
  ///
  /// Only the default device is tried, so there is no fallback to another
  /// device (L6259 names the default as the device). Two channels are
  /// requested, not negotiated: a device that refuses them fails to open
  /// with its error, and no other layout is tried.
  ///
  /// # Errors
  ///
  /// `AudioError::DeviceOpen` when the default device does not open.
  pub fn open_default() -> Result<DeviceOutput, AudioError> {
    let builder = DeviceSinkBuilder::from_default_device()
      .map_err(device_error)?
      .with_channels(channel_count());
    let mut sink = builder.open_stream().map_err(device_error)?;
    // APPROX: rodio prints a line when a sink drops; the game ends with
    // that drop, so the line is turned off (our choice, R379).
    sink.log_on_drop(false);
    Ok(DeviceOutput {
      sink,
      bank: SoundBank::new(),
      track: RefCell::new(AmbientTrack::new()),
      loops: RefCell::new(Vec::new()),
    })
  }

  /// Starts `sound` now, centred at full volume in both channels, mixed
  /// with any sound already playing (R381).
  ///
  /// No volume or pitch is applied here; the category volumes are a later
  /// unit (L6247 to L6259).
  pub fn play(&self, sound: Sound) {
    let stereo = Gains::CENTRE_FULL.interleave(self.bank.get(sound));
    self.mix_stereo(stereo);
  }

  /// Starts `sound` at `source`, panned and attenuated for `listener`,
  /// mixed with any sound already playing (R381). A source beyond the
  /// audible range plays nothing.
  pub fn play_at(&self, sound: Sound, source: Vec3, listener: &Listener) {
    if let Some(stereo) = listener.mix_at(self.bank.get(sound), source) {
      self.mix_stereo(stereo);
    }
  }

  /// Starts a footstep at `source`, as heard by `listener`: the step's
  /// gain scales the sound before the stereo levels of `play_at` (R385).
  /// A source beyond the audible range plays nothing.
  pub fn play_footstep_at(
    &self,
    step: Footstep,
    source: Vec3,
    listener: &Listener,
  ) {
    if let Some(levels) = listener.gains_at(source) {
      let scaled = levels.scaled(step.gain);
      let stereo = scaled.interleave(self.bank.get(step.sound));
      self.mix_stereo(stereo);
    }
  }

  /// Sets the ambient loop for `place` for this tick (R387, R384).
  ///
  /// The track picks the loop and its gain. A loop that the choice newly
  /// picks starts here, and a loop already playing only has its gain set,
  /// so no loop is rebuilt on a steady tick.
  pub fn set_ambient(&self, place: Surroundings) {
    let commands = self.track.borrow_mut().update(place);
    for command in commands {
      self.apply(command);
    }
  }

  /// The number of ambient loops playing now (R387).
  pub fn ambient_loops(&self) -> usize {
    self.loops.borrow().len()
  }

  /// Applies one change to the ambient loops (R387).
  ///
  /// # Panics
  ///
  /// When a gain is set for a loop that is not playing. The track starts
  /// a loop before it sets its gain, so this guards a bug in the track.
  fn apply(&self, command: LoopCommand) {
    match command {
      LoopCommand::Start(sound) => {
        let player = Player::connect_new(self.sink.mixer());
        player.set_volume(0.0);
        let stereo = Gains::CENTRE_FULL.interleave(self.bank.get(sound));
        let looped =
          SamplesBuffer::new(channel_count(), sample_rate(), stereo);
        player.append(looped.repeat_infinite());
        self.loops.borrow_mut().push((sound, player));
      }
      LoopCommand::Gain { sound, gain } => {
        let loops = self.loops.borrow();
        let found = loops.iter().find(|(playing, _)| *playing == sound);
        let Some((_, player)) = found else {
          panic!("{sound:?} is not playing, so it has no gain");
        };
        player.set_volume(gain);
      }
      LoopCommand::Stop(sound) => {
        self.loops.borrow_mut().retain(|(playing, _)| *playing != sound);
      }
    }
  }

  /// Adds interleaved stereo samples to the mixer at the sample rate of
  /// the bank.
  fn mix_stereo(&self, stereo: Vec<f32>) {
    let buffer = SamplesBuffer::new(channel_count(), sample_rate(), stereo);
    self.sink.mixer().add(buffer);
  }
}

/// The stereo channel count in rodio's type.
fn channel_count() -> ChannelCount {
  NonZero::new(CHANNEL_COUNT).expect("a stereo output has two channels")
}

/// The sample rate of the bank in rodio's type.
fn sample_rate() -> SampleRate {
  NonZero::new(SAMPLE_RATE_HZ).expect("the sample rate is not zero")
}

/// The audio error for a device layer error, with its text as the reason.
fn device_error(error: DeviceSinkError) -> AudioError {
  AudioError::DeviceOpen {
    reason: error.to_string(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r379_a_missing_device_names_its_reason() {
    let e = device_error(DeviceSinkError::NoDevice);
    assert_eq!(
      e,
      AudioError::DeviceOpen {
        reason: "Could not find any output device".to_string(),
      }
    );
  }

  #[test]
  fn r381_the_channel_count_is_two() {
    assert_eq!(channel_count().get(), 2);
  }

  #[test]
  fn r379_the_sample_rate_is_the_bank_rate() {
    assert_eq!(sample_rate().get(), SAMPLE_RATE_HZ);
  }
}
