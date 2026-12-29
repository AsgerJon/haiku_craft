//! DeviceOutput: the open default output device and what it plays in
//! stereo (architecture R379, R381, R452, R608, and R647). The rodio types
//! stay inside this file, the two sources and the decoders of the clips and
//! of the music.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::{Cell, RefCell};
use std::num::NonZero;
use std::path::Path;
use std::sync::Arc;

use haiku_content::{MobKind, MobSound, VOICE_PLAN};
use rodio::buffer::SamplesBuffer;
use rodio::{
  ChannelCount, DeviceSinkBuilder, DeviceSinkError, MixerDeviceSink, Player,
  SampleRate, Source,
};

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::footstep::{Footstep, Gait, STEP_GAIN};
use crate::heard::Heard;
use crate::hearing::Hearing;
use crate::listener::AUDIBLE_RANGE_BLOCKS;
use crate::moving_part::MovingPart;
use crate::music_cue::MusicCue;
use crate::music_desk::MusicDesk;
use crate::sound::Sound;
use crate::sound_bank::SoundBank;
use crate::sound_group::SoundGroup;
use crate::sound_volumes::SoundVolumes;
use crate::step_pack::StepPack;
use crate::totem_voice::TotemVoice;
use crate::voice_call::VoiceCall;
use crate::voice_place::VoicePlace;
use crate::voices::Voices;
use crate::volume_slider::VolumeSlider;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The channel count of the device output: two, for stereo (R381).
///
/// The spec's directional audio setting that is off is classic stereo
/// (L6259; the setting itself is at L5753), so the output has a left and
/// a right channel. The clips are mono (R452), and a voice plays its clip
/// into these two channels.
const CHANNEL_COUNT: u16 = 2;

/// The share of its loudness that the trial of a volume slider has: that of
/// a source in the middle of its range. At the source most sounds are at
/// their loudest already, and a slider moved up from 100 percent would
/// change nothing that can be heard (APPROX, our own choice, R609).
const TRIAL_SHARE: f32 = 0.5;

/// The seconds in which the music falls silent when its world is left
/// (APPROX, R647).
const LEAVE_FADE: f32 = 0.3;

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
  /// The loop of the hum of an End ship, empty until she first sails
  /// (R603). It is dropped before the sink it plays in.
  hum: Player,
  /// The level that the wind was last set to, without the share.
  wind_level: Cell<f32>,
  /// The level that the hum was last set to, without the share.
  hum_level: Cell<f32>,
  /// Every other sound that plays, and the places of the volume sliders
  /// (R608, R609).
  voices: RefCell<Voices>,
  /// The music, which no pause holds (R647).
  music: RefCell<MusicDesk>,
  /// The last trial of a volume slider, which falls silent when the next
  /// one takes its place (R609). It is dropped before the sink it plays in.
  trial: RefCell<Option<Player>>,
  /// The rodio sink that holds the device open and mixes the voices.
  sink: MixerDeviceSink,
  /// The footstep clips, decoded once when the device opens (R452).
  steps: StepPack,
  /// The clips of every other sound (R523), decoded on a thread of their
  /// own (R608).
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
  /// found now (R523). Those of `Sound` are decoded from now on beside the
  /// game: 85 clips of 151 seconds, which take 26.7 MB (R608). So are
  /// those of the ritual (R610) and of what opens and clicks, some 12 MB
  /// (R612), and the five short ones of a shield (R650). Those of the fight
  /// with the dragon are not (`ready_fight`; R647), nor are those of the
  /// gates before the challenge rooms (`ready_tallies`; R695).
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
    let hum = Player::connect_new(sink.mixer());
    effects.ready_start();
    Ok(DeviceOutput {
      wind,
      hum,
      wind_level: Cell::new(0.0),
      hum_level: Cell::new(0.0),
      voices: RefCell::new(Voices::new()),
      music: RefCell::new(MusicDesk::new(effects.track_pieces())),
      trial: RefCell::new(None),
      sink,
      steps,
      effects,
    })
  }

  /// Asks for the sound of `action` on a block of `group` from `place`
  /// (R523). `pick` is the count of sounds played so far, which picks the
  /// clip. The silent group, and a clip that is not decoded yet, play
  /// nothing. The blocks that sound are those that the player works on, so
  /// it counts as one of his own sounds (R608).
  pub fn play_block_at(
    &self,
    (group, action): (BlockSound, BlockAction),
    pick: u64,
    place: VoicePlace,
  ) {
    let found = self.effects.render_block(group, action, pick);
    if let Some((clip, samples, pitch)) = found {
      let play = action.volume(group.volume());
      self.voices.borrow_mut().request(VoiceCall {
        samples,
        pitch,
        gain: clip.gain(play),
        slider: VolumeSlider::Group(SoundGroup::Blocks),
        range: clip.range(play),
        place,
        own: true,
      });
    }
  }

  /// Asks for `sound` from `place` at `pitch` (R523, R608). `pick` is the
  /// count of sounds played so far, which picks the clip. A clip that is
  /// not decoded yet plays nothing.
  pub fn play_sound_at(
    &self,
    sound: Sound,
    pick: u64,
    pitch: f32,
    place: VoicePlace,
  ) {
    let level = sound.volume();
    self.play_sound_level_at(sound, pick, pitch, level, place);
  }

  /// Asks for `sound` from `place` at `pitch`, `level` loud in place of its
  /// own volume (R695; see `Audio::play_sound_level_at`). A clip that is not
  /// decoded yet plays nothing.
  ///
  /// # Panics
  ///
  /// When `level` is not finite or below 0.
  pub fn play_sound_level_at(
    &self,
    sound: Sound,
    pick: u64,
    pitch: f32,
    level: f32,
    place: VoicePlace,
  ) {
    let call = self.effects.sound_call(sound, pick, pitch, level, place);
    if let Some(call) = call {
      self.voices.borrow_mut().request(call);
    }
  }

  /// Asks for the sound of a part that opens or comes on (true), or that
  /// shuts or goes off, from `place` and at `pitch` (R612; see
  /// `Audio::play_part_at`). A clip that is not decoded yet plays nothing.
  pub fn play_part_at(
    &self,
    (part, on): (MovingPart, bool),
    pick: u64,
    pitch: f32,
    place: VoicePlace,
  ) {
    if let Some((clip, samples)) = self.effects.render_part(part, on, pick) {
      self.voices.borrow_mut().request(VoiceCall {
        samples,
        pitch,
        gain: clip.gain(part.volume()),
        slider: VolumeSlider::Group(SoundGroup::Blocks),
        range: clip.range(part.volume()),
        place,
        own: place.is_own(),
      });
    }
  }

  /// Asks for the sound `sound` of a creature from `place` (R608; see
  /// `Audio::play_mob_at`).
  pub fn play_mob_at(&self, sound: MobSound, place: VoicePlace) {
    if let Some(call) = self.effects.mob_call(&sound, place) {
      self.voices.borrow_mut().request(call);
    }
  }

  /// Asks for the step `sound` of a creature on a block of `under` from
  /// `place` (R608; see `Audio::play_mob_step_at`).
  pub fn play_mob_step_at(
    &self,
    sound: MobSound,
    under: BlockSound,
    place: VoicePlace,
  ) {
    if let Some(own) = self.effects.step_sound(sound, under) {
      self.play_mob_at(own, place);
    } else if let Some(family) = under.step_set() {
      let raise = if sound.young {
        VOICE_PLAN.young_pitch
      } else {
        1.0
      };
      let step = Footstep {
        family,
        gait: Gait::Walk,
        step: sound.pick,
        gain: STEP_GAIN * under.volume(),
        pitch: under.pitch() * sound.pitch * raise,
      };
      self.start_step(step, place, VolumeSlider::Mob(sound.kind));
    }
  }

  /// Asks for the footstep `step` from `place` (R385): its clip is picked
  /// (R452) and played at the step's pitch and gain.
  pub fn play_footstep_at(&self, step: Footstep, place: VoicePlace) {
    let slider = VolumeSlider::Group(SoundGroup::Players);
    self.start_step(step, place, slider);
  }

  /// Asks for the footstep `step` from `place`, which goes by `slider`
  /// (R609): the player's, or that of a creature.
  fn start_step(
    &self,
    step: Footstep,
    place: VoicePlace,
    slider: VolumeSlider,
  ) {
    self.voices.borrow_mut().request(VoiceCall {
      samples: self.steps.render(&step),
      pitch: step.pitch,
      gain: step.gain,
      slider,
      range: AUDIBLE_RANGE_BLOCKS,
      place,
      own: place.is_own(),
    });
  }

  /// Lets every voice follow its source and the player, and starts those
  /// that were asked for since the last frame (R608; see `Audio::follow`).
  pub fn follow(&self, hearing: &Hearing<'_>) {
    let sources = self.voices.borrow_mut().follow(hearing);
    for source in sources {
      self.sink.mixer().add(source);
    }
    self.music.borrow_mut().follow();
  }

  /// Has `cue` play, or no music, from now on (R647; see
  /// `Audio::set_music`). A track that begins is given to the mixer here and
  /// not in `follow`, since it has no place that a frame would have to know.
  pub fn set_music(&self, cue: Option<MusicCue>, fade: f32) {
    let begun = self.music.borrow_mut().set(cue, fade);
    if let Some(source) = begun {
      self.sink.mixer().add(source);
    }
  }

  /// Hands the music the level of its volume slider and the share of all
  /// sounds, which it has at once (R647).
  fn level_music(&self) {
    let slider = self.volumes().group(SoundGroup::Music);
    let share = self.voices.borrow().share();
    self.music.borrow_mut().set_levels(slider, share);
  }

  /// Plays the wind of a glide in a loop at `level`, from 0 to 1 of its
  /// own volume, in both ears. A level of 0 holds it (R558).
  pub fn set_wind(&self, level: f32) {
    self.wind_level.set(level);
    self.play_loop(&self.wind, Sound::Wind, level);
  }

  /// Plays the hum of an End ship in a loop at `level`, as `set_wind` does
  /// the wind (R603; see `Audio::set_hum`).
  pub fn set_hum(&self, level: f32) {
    self.hum_level.set(level);
    self.play_loop(&self.hum, Sound::Hum, level);
  }

  /// Sets the share of its loudness that every sound has (R603; see
  /// `Audio::set_share`): the voices, the music and the two loops.
  pub fn set_share(&self, share: f32) {
    self.voices.borrow().set_share(share);
    self.level_music();
    self.play_loop(&self.wind, Sound::Wind, self.wind_level.get());
    self.play_loop(&self.hum, Sound::Hum, self.hum_level.get());
  }

  /// The places of the volume sliders (R609).
  pub fn volumes(&self) -> SoundVolumes {
    *self.voices.borrow().volumes()
  }

  /// Sets the places of the volume sliders, for what plays as well (R609;
  /// see `Audio::set_volumes`).
  pub fn set_volumes(&self, volumes: SoundVolumes) {
    self.voices.borrow_mut().set_volumes(volumes);
    self.level_music();
    self.play_loop(&self.wind, Sound::Wind, self.wind_level.get());
    self.play_loop(&self.hum, Sound::Hum, self.hum_level.get());
  }

  /// Plays the voice of the creature `kind` once at the level of its slider
  /// (R609; see `Audio::try_mob`).
  pub fn try_mob(&self, kind: MobKind) {
    self.start_trial(self.effects.mob_trial(kind), self.volumes().mob(kind));
  }

  /// Plays a sound of `group` once at the level of its slider, and of the
  /// music the first seconds of a track (R609, R647; see
  /// `Audio::try_group`).
  pub fn try_group(&self, group: SoundGroup) {
    let bank = &self.effects;
    let clip = match group {
      SoundGroup::Master => bank.sound_trial(Sound::Bell),
      SoundGroup::Music => return self.try_music(),
      // Not at the levels of these two creatures, which may be turned off.
      SoundGroup::Hostile => bank.mob_trial(MobKind::Zombie),
      SoundGroup::Friendly => bank.mob_trial(MobKind::Pig),
      SoundGroup::Blocks => {
        bank.block_trial(BlockSound::Stone, BlockAction::Place)
      }
      SoundGroup::Players => bank.sound_trial(Sound::Eat),
      SoundGroup::Ambient => bank.sound_trial(Sound::Rocket),
    };
    self.start_trial(clip, self.volumes().group(group));
  }

  /// Plays four seconds of music at the level of its slider, if none plays
  /// already, in place of the trial before it (R647). As with the others the
  /// share of all sounds has no part in it, and it is heard in a pause and
  /// with no world.
  fn try_music(&self) {
    *self.trial.borrow_mut() = None;
    let begun = self.music.borrow_mut().try_out();
    if let Some(source) = begun {
      self.sink.mixer().add(source);
    }
  }

  /// Starts `clip`, given as its gain at the source and its samples, in both
  /// ears as the trial of a slider that gives `level`, in place of the trial
  /// before it (R609). The share of all sounds has no part in it: the trial
  /// is of the option, not of what the world sounds like now. No hold stops
  /// it either, so it is heard in a pause.
  fn start_trial(&self, clip: Option<(f32, Arc<[f32]>)>, level: f32) {
    self.music.borrow_mut().end_trial();
    let started = clip.and_then(|(gain, mono)| {
      let volume = trial_volume(gain, level);
      (volume > 0.0).then(|| {
        let stereo =
          mono.iter().flat_map(|s| [*s, *s]).collect::<Vec<f32>>();
        let buffer =
          SamplesBuffer::new(channel_count(), sample_rate(), stereo);
        let player = Player::connect_new(self.sink.mixer());
        player.set_volume(volume);
        player.append(buffer);
        player
      })
    });
    *self.trial.borrow_mut() = started;
  }

  /// Has the clips of the block group `group` decoded ahead (R608; see
  /// `Audio::ready_block`).
  pub fn ready_block(&self, group: BlockSound) {
    self.effects.ready_block(group);
  }

  /// Has the clips of the creature `kind`, grown or young, decoded ahead
  /// (R608; see `Audio::ready_mob`).
  pub fn ready_mob(&self, kind: MobKind, young: bool) {
    self.effects.ready_mob(kind, young);
  }

  /// Has the clips of the fight with the dragon decoded ahead (R647; see
  /// `Audio::ready_fight`).
  pub fn ready_fight(&self) {
    self.effects.ready_fight();
  }

  /// Has the clips of the gates before the challenge rooms decoded ahead
  /// (R695; see `Audio::ready_tallies`).
  pub fn ready_tallies(&self) {
    self.effects.ready_tallies();
  }

  /// Plays the first clip of `sound` in the loop `player`, in both ears, at
  /// `level` of its own volume, at the share of all sounds and at the level
  /// of its volume slider (R609). The loop is held while that is silent, and
  /// begins once its clip is decoded.
  fn play_loop(&self, player: &Player, sound: Sound, level: f32) {
    let Some(clip) = self.effects.sound_clips(sound).first() else {
      return;
    };
    let share = self.voices.borrow().share();
    let gain = clip.gain(sound.volume()) * self.volumes().sound(sound);
    let volume = loop_volume(level, share, gain);
    if volume <= 0.0 {
      player.pause();
      return;
    }
    player.set_volume(volume);
    if player.empty() {
      let Some((_, mono)) = self.effects.render(sound, 0) else {
        return;
      };
      let stereo = mono.iter().flat_map(|s| [*s, *s]).collect::<Vec<f32>>();
      let buffer =
        SamplesBuffer::new(channel_count(), sample_rate(), stereo);
      player.append(buffer.repeat_infinite());
    }
    if player.is_paused() {
      player.play();
    }
  }

  /// Starts the game's own totem sound (R580; see `Audio::start_totem`).
  pub fn start_totem(&self, pick: u64) {
    let sound = Sound::Totem;
    if let Some((clip, samples)) = self.effects.render(sound, pick) {
      let gain = clip.gain(sound.volume());
      let voice = (TotemVoice::Own, SoundGroup::Players);
      self.start_voice(voice, samples, 1.0, gain);
    }
  }

  /// Decodes the clip `file` ahead of its first play (R580; see
  /// `Audio::ready_track`).
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` as `SoundBank::ready_file` has it.
  pub fn ready_track(&self, file: &Path) -> Result<(), AudioError> {
    self.effects.ready_file(file)
  }

  /// Starts the clip `file` as the sound of a totem's pop, by the volume
  /// slider of `group` (R580, R609; see `Audio::start_track`).
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` as `SoundBank::render_file` has it.
  ///
  /// # Panics
  ///
  /// When `pitch` is not finite.
  pub fn start_track(
    &self,
    file: &Path,
    group: SoundGroup,
    volume: f32,
    pitch: f32,
  ) -> Result<(), AudioError> {
    self.set_totem_level(TotemVoice::Track, 0.0);
    let samples = self.effects.render_file(file)?;
    let gain = volume.clamp(0.0, 1.0);
    let voice = (TotemVoice::Track, group);
    self.start_voice(voice, samples, pitch, gain);
    Ok(())
  }

  /// Sets a sound of a totem's pop to the share `level` of its level, or
  /// ends it at 0 (R580; see `Audio::set_totem_level`).
  pub fn set_totem_level(&self, voice: TotemVoice, level: f32) {
    self.voices.borrow_mut().set_totem_level(voice, level);
  }

  /// Holds every voice, the sounds of a totem's pop too, or lets them go on
  /// (R580, R608). The music plays on (L6332; R647).
  pub fn hold_totem(&self, held: bool) {
    self.voices.borrow().hold(held);
  }

  /// Ends every voice but those of a totem, and the music (R608, R647; see
  /// `Audio::end_clips`).
  pub fn end_clips(&self) {
    self.voices.borrow_mut().end_all();
    self.set_music(None, LEAVE_FADE);
  }

  /// Ends every voice that does not come from the player himself (R608; see
  /// `Audio::leave_places`).
  pub fn leave_places(&self) {
    self.voices.borrow_mut().leave_places();
  }

  /// Starts `samples` as the sound `voice` of a totem's pop, at `pitch` and
  /// at `gain` in both ears, in place of the one that it played (R580). It
  /// goes by the volume slider of the group beside it (R609).
  fn start_voice(
    &self,
    (voice, group): (TotemVoice, SoundGroup),
    samples: Arc<[f32]>,
    pitch: f32,
    gain: f32,
  ) {
    let mut voices = self.voices.borrow_mut();
    let source = voices.start_totem(voice, group, samples, pitch, gain);
    self.sink.mixer().add(source);
  }
}

/// The stereo channel count in rodio's type.
pub(crate) fn channel_count() -> ChannelCount {
  NonZero::new(CHANNEL_COUNT).expect("a stereo output has two channels")
}

/// The sample rate of the clips in rodio's type.
pub(crate) fn sample_rate() -> SampleRate {
  NonZero::new(SAMPLE_RATE_HZ).expect("the sample rate is not zero")
}

/// The volume of a loop that is set to `level`, whose clip has the gain
/// `gain`, while every sound has the share `share` of its loudness: 0 when
/// the loop is to be held (R603).
fn loop_volume(level: f32, share: f32, gain: f32) -> f32 {
  level.clamp(0.0, 1.0) * share * gain
}

/// The level in each ear of the trial of a volume slider that gives
/// `level`, with a clip that has the gain `gain` at its source (R609).
fn trial_volume(gain: f32, level: f32) -> f32 {
  (gain * TRIAL_SHARE * level).min(1.0) * Heard::OWN.loudness()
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
  fn r603_a_loop_takes_its_level_and_the_share_of_all_sounds() {
    assert_eq!(loop_volume(0.5, 1.0, 0.5), 0.25);
    assert_eq!(loop_volume(0.5, 0.5, 0.5), 0.125);
    assert_eq!(loop_volume(3.0, 1.0, 0.5), 0.5, "no louder than 1");
    assert_eq!(loop_volume(0.0, 1.0, 0.5), 0.0, "held");
    assert_eq!(loop_volume(-1.0, 1.0, 0.5), 0.0);
    assert_eq!(loop_volume(1.0, 0.0, 0.5), 0.0, "all is still");
  }

  #[test]
  fn r609_a_trial_is_louder_all_the_way_up_to_200_percent() {
    let middle = Heard::OWN.loudness();
    assert_eq!(trial_volume(1.0, 0.0), 0.0, "off is silent");
    assert_eq!(trial_volume(1.0, 1.0), 0.5 * middle);
    assert_eq!(trial_volume(0.5, 1.0), 0.25 * middle);
    assert_eq!(trial_volume(1.0, SoundVolumes::MOB_MOST), middle);
    let mut last = 0.0;
    for step in 1..=40 {
      let volume = trial_volume(1.0, step as f32 * 0.05);
      assert!(volume > last, "step {step}");
      last = volume;
    }
  }

  #[test]
  fn r379_the_sample_rate_is_the_clip_rate() {
    assert_eq!(sample_rate().get(), SAMPLE_RATE_HZ);
  }
}
