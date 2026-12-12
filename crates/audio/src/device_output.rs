//! DeviceOutput: the open default output device and the footsteps it
//! plays in stereo (architecture R379, R381, and R452). The rodio types
//! stay inside this file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::num::NonZero;
use std::path::Path;

use haiku_core::Vec3;
use rodio::buffer::SamplesBuffer;
use rodio::{
  ChannelCount, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Player,
  SampleRate, Source,
};

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::footstep::Footstep;
use crate::listener::Listener;
use crate::sound::Sound;
use crate::sound_bank::SoundBank;
use crate::sound_clip::SoundClip;
use crate::step_pack::StepPack;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The channel count of the device output: two, for stereo (R381).
///
/// The spec's directional audio setting that is off is classic stereo
/// (L6259; the setting itself is at L5753), so the output has a left and
/// a right channel. The footstep clips are mono (R452) and are mixed into
/// these two channels.
const CHANNEL_COUNT: u16 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The open default output device, with the footstep clips it plays.
///
/// Dropping it closes the device, so its owner keeps it alive for the
/// whole run. The default device is the "System Default" of the options
/// (L5751, L6259); a device picker is not built (R379 gap).
pub struct DeviceOutput {
  /// The loop of the wind in a glide, empty until the first glide (R558).
  /// It is dropped before the sink it plays in.
  wind: Player,
  /// The rodio sink that holds the device open and mixes the clips.
  sink: MixerDeviceSink,
  /// The footstep clips, decoded once when the device opens (R452).
  steps: StepPack,
  /// The clips of every other sound, decoded as they are first played
  /// (R523).
  effects: SoundBank,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DeviceOutput {
  /// Loads the footstep clips of `steps`, then opens the default output
  /// device in stereo.
  ///
  /// Only the default device is tried, so there is no fallback to another
  /// device (L6259 names the default as the device). Two channels are
  /// requested, not negotiated: a device that refuses them fails to open
  /// with its error, and no other layout is tried. The clips load first,
  /// so a missing folder fails before the device is touched (R452). The
  /// same folder holds the clips of the other sounds, whose files are
  /// found now and decoded when they first play (R523).
  ///
  /// # Errors
  ///
  /// `AudioError::StepPack` when a footstep clip does not load, and
  /// `AudioError::DeviceOpen` when the default device does not open.
  pub fn open_default(steps: &Path) -> Result<DeviceOutput, AudioError> {
    let folder = steps;
    let steps = StepPack::open(folder)?;
    let effects = SoundBank::open(folder)?;
    let builder = DeviceSinkBuilder::from_default_device()
      .map_err(device_error)?
      .with_channels(channel_count());
    let mut sink = builder.open_stream().map_err(device_error)?;
    // APPROX: rodio prints a line when a sink drops; the game ends with
    // that drop, so the line is turned off (our choice, R379).
    sink.log_on_drop(false);
    let wind = Player::connect_new(sink.mixer());
    Ok(DeviceOutput {
      wind,
      sink,
      steps,
      effects,
    })
  }

  /// Starts the sound of `action` on a block of `group` at `source`, as
  /// heard by `listener` (R523). `pick` is the count of sounds played so
  /// far, which picks the clip. The silent group, and a source beyond
  /// the audible range, play nothing.
  pub fn play_block_at(
    &self,
    (group, action): (BlockSound, BlockAction),
    pick: u64,
    source: Vec3,
    listener: &Listener,
  ) {
    let Some((clip, samples)) =
      self.effects.render_block(group, action, pick)
    else {
      return;
    };
    let play = action.volume(group.volume());
    self.mix_clip(&clip, &samples, play, source, listener);
  }

  /// Starts `sound` at `source`, as heard by `listener` (R523). `pick`
  /// is the count of sounds played so far, which picks the clip. A
  /// source beyond the audible range plays nothing.
  pub fn play_sound_at(
    &self,
    sound: Sound,
    pick: u64,
    source: Vec3,
    listener: &Listener,
  ) {
    let (clip, samples) = self.effects.render(sound, pick);
    self.mix_clip(&clip, &samples, sound.volume(), source, listener);
  }

  /// Mixes `samples`, the decoded `clip`, played at the volume `play`
  /// at `source`, as heard by `listener` (R524): the clip's gain at its
  /// source, and the stereo levels within the clip's range. Beyond the
  /// range nothing is mixed.
  fn mix_clip(
    &self,
    clip: &SoundClip,
    samples: &[f32],
    play: f32,
    source: Vec3,
    listener: &Listener,
  ) {
    if let Some(levels) = listener.gains_within(source, clip.range(play)) {
      let scaled = levels.scaled(clip.gain(play));
      self.mix_stereo(scaled.interleave(samples));
    }
  }

  /// Starts the footstep `step` at `source`, as heard by `listener` (R385).
  /// The clip is picked and pitched (R452), then the step's gain scales it
  /// before the stereo levels of the source. A source beyond the audible
  /// range plays nothing, and picks no clip.
  pub fn play_footstep_at(
    &self,
    step: Footstep,
    source: Vec3,
    listener: &Listener,
  ) {
    if let Some(levels) = listener.gains_at(source) {
      let clip = self.steps.render(&step);
      let scaled = levels.scaled(step.gain);
      let stereo = scaled.interleave(&clip);
      self.mix_stereo(stereo);
    }
  }

  /// Plays the wind of a glide in a loop at `level`, from 0 to 1 of its
  /// own volume, in both ears. A level of 0 holds it (R558).
  ///
  /// # Panics
  ///
  /// When the clip of the wind cannot be decoded.
  pub fn set_wind(&self, level: f32) {
    if level <= 0.0 {
      self.wind.pause();
      return;
    }
    let sound = Sound::Wind;
    let clip = &self.effects.sound_clips(sound)[0];
    self.wind.set_volume(level.min(1.0) * clip.gain(sound.volume()));
    if self.wind.empty() {
      let (_, mono) = self.effects.render(sound, 0);
      let stereo = mono.iter().flat_map(|s| [*s, *s]).collect::<Vec<f32>>();
      let buffer =
        SamplesBuffer::new(channel_count(), sample_rate(), stereo);
      self.wind.append(buffer.repeat_infinite());
    }
    if self.wind.is_paused() {
      self.wind.play();
    }
  }

  /// Adds interleaved stereo samples to the mixer at the sample rate of
  /// the clips.
  fn mix_stereo(&self, stereo: Vec<f32>) {
    let buffer = SamplesBuffer::new(channel_count(), sample_rate(), stereo);
    self.sink.mixer().add(buffer);
  }
}

/// The stereo channel count in rodio's type.
fn channel_count() -> ChannelCount {
  NonZero::new(CHANNEL_COUNT).expect("a stereo output has two channels")
}

/// The sample rate of the clips in rodio's type.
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
  fn r379_the_sample_rate_is_the_clip_rate() {
    assert_eq!(sample_rate().get(), SAMPLE_RATE_HZ);
  }
}
