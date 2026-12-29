//! Audio: the sound handle the game holds (architecture R379, R381,
//! R452, R461, R608, R647, and R695).
//!
//! A tick asks for a sound with the place that it comes from
//! (`VoicePlace`), and `follow`, once in each frame, starts it and lets
//! every sound that plays follow its place and the ears of the player. The
//! music has no place: `set_music` says in every tick what is to be heard.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::Cell;
use std::fmt;
use std::path::Path;

use haiku_content::{MobKind, MobSound};

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::device_output::DeviceOutput;
use crate::footstep::Footstep;
use crate::hearing::Hearing;
use crate::moving_part::MovingPart;
use crate::music_cue::MusicCue;
use crate::sound::Sound;
use crate::sound_group::SoundGroup;
use crate::sound_volumes::SoundVolumes;
use crate::totem_voice::TotemVoice;
use crate::voice_place::VoicePlace;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sound handle: it plays the sounds on the default output device, or
/// it accepts every sound and plays none.
///
/// The window builds one handle at start and keeps it for the whole run,
/// because dropping a device-backed handle closes the device. Opening
/// never falls back to the silent handle: `--no-audio` chooses that.
pub enum Audio {
  /// No output. Every footstep is accepted and nothing plays
  /// (`--no-audio`). It keeps the places of the volume sliders, which the
  /// options show all the same (R609).
  Silent(Cell<SoundVolumes>),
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
    Audio::Silent(Cell::new(SoundVolumes::default()))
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
    matches!(self, Audio::Silent(_))
  }

  /// Asks for the footstep `step` from `place`, at the step's gain and
  /// pitch (R385). The next `follow` starts it. The silent handle accepts it
  /// and does nothing.
  pub fn play_footstep_at(&self, step: Footstep, place: VoicePlace) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.play_footstep_at(step, place),
    }
  }

  /// Asks for the sound of what the player does to a block, its group and
  /// the action, from `place` (R523). `pick` is the count of sounds played
  /// so far, which picks the clip. The next `follow` starts it. The silent
  /// handle accepts it and does nothing.
  pub fn play_block_at(
    &self,
    block: (BlockSound, BlockAction),
    pick: u64,
    place: VoicePlace,
  ) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.play_block_at(block, pick, place),
    }
  }

  /// Asks for `sound` from `place`, which may be an entity that it follows
  /// (R523, R608). `pick` is the count of sounds played so far, which picks
  /// the clip, and `pitch` its speed, 1 as it was recorded and held to 0.5
  /// to 2 (L6259). The next `follow` starts it, if it is in range then. A
  /// clip that is not decoded yet is not played and not waited for. The
  /// silent handle accepts it and does nothing.
  pub fn play_sound_at(
    &self,
    sound: Sound,
    pick: u64,
    pitch: f32,
    place: VoicePlace,
  ) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => {
        output.play_sound_at(sound, pick, pitch, place);
      }
    }
  }

  /// Asks for `sound` as `play_sound_at` does, but `level` loud (R695).
  ///
  /// `level` is the play volume of this one voice, from 0 to 1, in place of
  /// `Sound::volume`: it is heard at the source as loud as `level` times the
  /// volume of its clip. It carries as far as `play_sound_at` lets the sound
  /// carry, and `pitch` is held to 0.5 to 2 as there. The gates before the
  /// challenge rooms play each of their sounds at a volume of its own
  /// (docs/challenge_gates_design.md, 6). The silent handle accepts it and
  /// does nothing.
  ///
  /// # Panics
  ///
  /// When there is a device, and `level` is not finite or below 0.
  pub fn play_sound_level_at(
    &self,
    sound: Sound,
    pick: u64,
    pitch: f32,
    level: f32,
    place: VoicePlace,
  ) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => {
        output.play_sound_level_at(sound, pick, pitch, level, place);
      }
    }
  }

  /// Asks for the sound of `part`, a part that opens or comes on when its
  /// flag is true, and shuts or goes off when it is false, from `place`
  /// (R612). `pick` is the count of sounds played so far, which picks the
  /// clip, and `pitch` its speed, 1 as it was recorded and held to 0.5 to 2
  /// (L6259). It is one of the sounds of blocks. The next `follow` starts
  /// it. The silent handle accepts it and does nothing.
  pub fn play_part_at(
    &self,
    part: (MovingPart, bool),
    pick: u64,
    pitch: f32,
    place: VoicePlace,
  ) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => {
        output.play_part_at(part, pick, pitch, place);
      }
    }
  }

  /// Asks for the sound `sound` of a creature from `place`, which is the
  /// creature itself (R608). Its event follows from its kind and from what
  /// it does. A cue that the owner's table has no event for is silent, and
  /// so is one whose clip is not decoded yet. The silent handle accepts it
  /// and does nothing.
  pub fn play_mob_at(&self, sound: MobSound, place: VoicePlace) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.play_mob_at(sound, place),
    }
  }

  /// Asks for the step `sound` of a creature on a block of the group `under`
  /// from `place`: the step event of the creature where the table has one,
  /// and else the step of the block (R608). The silent handle accepts it and
  /// does nothing.
  pub fn play_mob_step_at(
    &self,
    sound: MobSound,
    under: BlockSound,
    place: VoicePlace,
  ) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => {
        output.play_mob_step_at(sound, under, place);
      }
    }
  }

  /// Lets every sound that plays follow its source and the player, whose
  /// ears are where `hearing` has them, and starts the sounds that were
  /// asked for since the last call (R608). The game calls it once in each
  /// frame, after the ticks of the frame. The silent handle does nothing
  /// and asks nothing.
  pub fn follow(&self, hearing: &Hearing<'_>) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.follow(hearing),
    }
  }

  /// Has the clips of the block group `group` decoded beside the game, so
  /// that they are there when the player works on one of its blocks (R608).
  /// A group that was readied before costs nothing. The silent handle does
  /// nothing and reads no file.
  pub fn ready_block(&self, group: BlockSound) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.ready_block(group),
    }
  }

  /// Has the clips of the creature `kind`, the grown one or the `young` one,
  /// decoded beside the game, so that they are there when it is heard
  /// (R608). What was readied before costs nothing. The silent handle does
  /// nothing and reads no file.
  pub fn ready_mob(&self, kind: MobKind, young: bool) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.ready_mob(kind, young),
    }
  }

  /// Has the clips of the sounds of the fight with the dragon decoded beside
  /// the game (`Sound::is_of_fight`; R647), 25.6 MB. The game calls it when
  /// the player comes to the End while she lives; what was readied before
  /// costs nothing, and a sound that nobody readied is silent the first time
  /// that it is asked for. The silent handle does nothing and reads no file.
  pub fn ready_fight(&self) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.ready_fight(),
    }
  }

  /// Has the clips of the gates before the challenge rooms decoded beside
  /// the game (`Sound::is_of_tally`; R695), 6.8 MB. The game calls it when
  /// the player first comes to a stronghold; what was readied before costs
  /// nothing, and a sound that nobody readied is silent the first time that
  /// it is asked for. The silent handle does nothing and reads no file.
  pub fn ready_tallies(&self) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.ready_tallies(),
    }
  }

  /// Has `cue` play, or no music, from now on, in both ears (R647).
  ///
  /// The same track goes on, and glides to the level and the pitch of `cue`.
  /// Another one begins at its beginning and rises, and the one before it
  /// fades beside it. 95 percent of every change is done after `fade`
  /// seconds. After `None` the same track begins anew.
  ///
  /// The game calls it in each tick: it does nothing while `cue` is what it
  /// was, also when `fade` is another, and a track that has come to its end
  /// is not begun again. Between two ticks, and so in a pause, the music
  /// goes on (L6332). It goes by its volume slider and by the share of all
  /// sounds. The silent handle does nothing.
  ///
  /// # Panics
  ///
  /// When there is a device, and the level or the pitch of `cue` or `fade`
  /// is not finite.
  pub fn set_music(&self, cue: Option<MusicCue>, fade: f32) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.set_music(cue, fade),
    }
  }

  /// Sets the loudness of the wind that the player hears in a glide, from
  /// 0, which stops it, to 1 (R558). The silent handle does nothing.
  pub fn set_wind(&self, level: f32) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.set_wind(level),
    }
  }

  /// Sets the loudness of the hum of an End ship, a second loop beside the
  /// wind, from 0, which holds it, to 1 (R603). The silent handle does
  /// nothing.
  pub fn set_hum(&self, level: f32) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.set_hum(level),
    }
  }

  /// Sets the share of its loudness that every sound has, held to 0 to 1:
  /// those that play glide to it at once (R603, R608). It is 1 when the
  /// handle opens. The silent handle does nothing.
  pub fn set_share(&self, share: f32) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.set_share(share),
    }
  }

  /// Sets the places of the volume sliders (R609). Every sound goes by them
  /// at once, those that play from the next `follow` on, and one whose level
  /// comes to 0 does not begin (L6259). Every slider is at 1 when the handle
  /// opens. They are the player's options, apart from the share of
  /// `set_share`. The silent handle only keeps them.
  pub fn set_volumes(&self, volumes: SoundVolumes) {
    match self {
      Audio::Silent(kept) => kept.set(volumes),
      Audio::Device(output) => output.set_volumes(volumes),
    }
  }

  /// The places of the volume sliders that were set last (R609).
  pub fn volumes(&self) -> SoundVolumes {
    match self {
      Audio::Silent(kept) => kept.get(),
      Audio::Device(output) => output.volumes(),
    }
  }

  /// Plays the voice of the creature `kind` once, in both ears, at the
  /// level that the sliders give it, so that its slider can be set by ear
  /// (R609). A trial before it ends. It is heard in a pause and with no
  /// world too. The silent handle does nothing.
  pub fn try_mob(&self, kind: MobKind) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.try_mob(kind),
    }
  }

  /// Plays one sound of `group` as `try_mob` does the voice of a creature,
  /// at the level that the sliders give the group (R609): a bell for the
  /// master, a zombie, a pig, a stone that is put down, a bite of food, and
  /// a rocket for the surroundings. For the music it is four seconds of the
  /// track of the fight, and nothing while music plays (R647).
  pub fn try_group(&self, group: SoundGroup) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.try_group(group),
    }
  }

  /// Ends every sound that is playing or held, when its world is left
  /// (R603, R608). Each fades within some 40 ms. The wind and the hum have
  /// levels of their own, and so have the sounds of a totem. The music ends
  /// too, within a second (R647). The silent handle does nothing.
  pub fn end_clips(&self) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.end_clips(),
    }
  }

  /// Ends every sound that does not come from the player himself, at a
  /// change of dimension: its place stays behind (R608). So does the score
  /// of the dragon when he leaves her stage, and where its tables have a
  /// silence (R647). The music plays on until `set_music` says otherwise.
  /// The silent handle does nothing.
  pub fn leave_places(&self) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.leave_places(),
    }
  }

  /// Starts the game's own totem sound, in both ears (R580). One that is
  /// still playing ends. `pick` is the count of sounds played so far,
  /// which picks the clip. The silent handle does nothing.
  pub fn start_totem(&self, pick: u64) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.start_totem(pick),
    }
  }

  /// Decodes the clip `file` of a resource pack, so that `start_track`
  /// finds it ready and holds up no tick (R580). The silent handle does
  /// nothing and reads no file.
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when the file cannot be read or decoded, or when
  /// it is longer than there is room for (`SoundBank::ready_file`).
  pub fn ready_track(&self, file: &Path) -> Result<(), AudioError> {
    match self {
      Audio::Silent(_) => Ok(()),
      Audio::Device(output) => output.ready_track(file),
    }
  }

  /// Starts the clip `file` of a resource pack as the sound of a totem's
  /// pop, in both ears, at `volume`, which is held to 0 to 1, and at
  /// `pitch`, which is held to 0.5 to 2 (L6259; R580). It goes by the volume
  /// slider of `group` (R609). One that is still playing ends. The silent
  /// handle does nothing.
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when `ready_track` has not decoded the file, since a
  /// tick decodes none (R608). Nothing is playing in its place then.
  pub fn start_track(
    &self,
    file: &Path,
    group: SoundGroup,
    volume: f32,
    pitch: f32,
  ) -> Result<(), AudioError> {
    match self {
      Audio::Silent(_) => Ok(()),
      Audio::Device(output) => {
        output.start_track(file, group, volume, pitch)
      }
    }
  }

  /// Sets the sound of a totem's pop to the share `level` of the level it
  /// started at. A share of 0 ends it (R580). The silent handle, and a
  /// voice that is not playing, do nothing.
  pub fn set_totem_level(&self, voice: TotemVoice, level: f32) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.set_totem_level(voice, level),
    }
  }

  /// Holds the two sounds of a totem's pop where they are when `held` is
  /// true, and lets them go on when it is false (R580). So it does with
  /// every other sound that plays (R608); the wind and the hum have levels
  /// of their own, and the music plays on (R647). The silent handle does
  /// nothing.
  pub fn hold_totem(&self, held: bool) {
    match self {
      Audio::Silent(_) => {}
      Audio::Device(output) => output.hold_totem(held),
    }
  }
}

// The device sink has no useful text, so the handle names only its
// variant (R380). The session derives `Debug` and holds the handle.
impl fmt::Debug for Audio {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      Audio::Silent(_) => f.write_str("Audio::Silent"),
      Audio::Device(_) => f.write_str("Audio::Device"),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::MobCue;
  use haiku_core::{EntityId, Vec3};

  use super::*;
  use crate::footstep::Gait;
  use crate::listener::Listener;
  use crate::music_track::MusicTrack;
  use crate::step_set::StepSet;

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
    audio.play_footstep_at(stone_step(0.15), VoicePlace::Own(1.62));
    assert!(audio.is_silent());
  }

  #[test]
  fn r381_the_silent_handle_ignores_positions() {
    let audio = Audio::silent();
    let sources = [
      Vec3::new(0.0, 0.0, 4.0),
      Vec3::new(-4.0, 0.0, 0.0),
      Vec3::new(1.0e6, 0.0, 0.0),
    ];
    for source in sources {
      let place = VoicePlace::At(source);
      audio.play_footstep_at(stone_step(0.15), place);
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
    let at = Vec3::new(0.0, 0.0, 2.0);
    let block = (BlockSound::Stone, BlockAction::Break);
    audio.ready_block(BlockSound::Stone);
    audio.play_block_at(block, 1, VoicePlace::At(at));
    audio.play_sound_at(Sound::Eat, 2, 1.0, VoicePlace::Own(0.0));
    assert!(audio.is_silent());
  }

  #[test]
  fn r608_the_silent_handle_follows_nobody_and_asks_nothing() {
    let audio = Audio::silent();
    let creeper = VoicePlace::Entity(EntityId(1), Vec3::ZERO);
    audio.play_sound_at(Sound::Hiss, 1, 1.2, creeper);
    audio.follow(&Hearing {
      listener: Listener::new(Vec3::ZERO, 0.0),
      entity: &|id: EntityId| panic!("nobody hears {id:?}"),
      seen: &|at: Vec3| panic!("nothing sounds at {at:?}"),
    });
    audio.leave_places();
    assert!(audio.is_silent());
  }

  #[test]
  fn r608_the_silent_handle_accepts_what_a_creature_is_heard_with() {
    let audio = Audio::silent();
    let groan = MobSound {
      kind: MobKind::Zombie,
      young: false,
      cue: MobCue::Ambient,
      pitch: 1.0,
      pick: 1,
    };
    let place = VoicePlace::Entity(EntityId(1), Vec3::ZERO);
    audio.ready_mob(MobKind::Zombie, false);
    audio.play_mob_at(groan, place);
    audio.play_mob_step_at(groan, BlockSound::Stone, place);
    assert!(audio.is_silent());
  }

  #[test]
  fn r612_the_silent_handle_accepts_what_opens_and_shuts() {
    let audio = Audio::silent();
    let place = VoicePlace::At(Vec3::new(0.0, 0.0, 2.0));
    for part in MovingPart::ALL {
      audio.play_part_at((part, true), 1, 0.95, place);
      audio.play_part_at((part, false), 2, 1.0, place);
    }
    assert!(audio.is_silent());
  }

  #[test]
  fn r580_the_silent_handle_accepts_the_sounds_of_a_pop() {
    let audio = Audio::silent();
    audio.start_totem(1);
    let missing = Path::new("no/such.ogg");
    assert_eq!(audio.ready_track(missing), Ok(()), "it reads no file");
    let group = SoundGroup::Players;
    let started = audio.start_track(missing, group, 1.0, 1.0);
    assert_eq!(started, Ok(()), "it reads no file");
    audio.set_totem_level(TotemVoice::Own, 0.5);
    audio.hold_totem(true);
    audio.set_totem_level(TotemVoice::Track, 0.0);
    assert!(audio.is_silent());
  }

  #[test]
  fn r603_the_silent_handle_takes_the_hum_and_the_share() {
    let audio = Audio::silent();
    audio.set_hum(0.8);
    audio.set_share(0.0);
    audio.end_clips();
    audio.set_share(1.0);
    audio.set_hum(0.0);
    assert!(audio.is_silent(), "nothing plays, and no file is read");
  }

  #[test]
  fn r609_the_silent_handle_keeps_the_sliders_and_plays_no_trial() {
    let audio = Audio::silent();
    assert_eq!(audio.volumes(), SoundVolumes::default());
    let mut volumes = SoundVolumes::default();
    volumes.set_group(SoundGroup::Master, 0.5);
    volumes.set_mob(MobKind::Zombie, 1.5);
    audio.set_volumes(volumes);
    assert_eq!(audio.volumes(), volumes);
    for kind in MobKind::ALL {
      audio.try_mob(kind);
    }
    for group in SoundGroup::ALL {
      audio.try_group(group);
    }
    assert_eq!(audio.volumes(), volumes, "a trial moves no slider");
  }

  #[test]
  fn r647_the_silent_handle_accepts_the_music_and_the_fight() {
    let audio = Audio::silent();
    audio.ready_fight();
    for track in MusicTrack::ALL {
      audio.set_music(Some(MusicCue::of(track)), 1.5);
      audio.set_music(None, 0.1);
    }
    audio.end_clips();
    assert!(audio.is_silent(), "nothing plays, and no file is read");
  }

  #[test]
  fn r695_the_silent_handle_accepts_the_sounds_of_the_gates() {
    let audio = Audio::silent();
    audio.ready_tallies();
    let place = VoicePlace::At(Vec3::new(0.0, 0.0, 2.0));
    for sound in Sound::ALL {
      audio.play_sound_level_at(sound, 1, 0.5, 0.35, place);
    }
    assert!(audio.is_silent(), "nothing plays, and no file is read");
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
