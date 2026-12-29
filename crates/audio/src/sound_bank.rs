//! SoundBank: the effect clips of the sound folder (architecture R523
//! and R524).
//!
//! The footsteps stay with `StepPack`. The bank holds every other sound
//! the game plays: the break, place, and hit sound of each block group,
//! the sounds of `Sound`, what each creature is heard with (R608), and what
//! each `MovingPart` sounds like when it opens and when it shuts (R612).
//! Which clip files a sound has, and the volume and range of each file,
//! come from the owner's sound table in the sound folder
//! (`sound_volumes.json`), by the name of the sound's event.
//!
//! No clip is decoded in a tick (R608). `ready` and `ready_block` have the
//! clips of a sound decoded on the thread of a `ClipDecoder`, and what is
//! not there yet when it is to play is asked for and not played. The clips
//! of the sounds of `Sound` take 26.7 MB, which `DeviceOutput` asks for at
//! the start (`ready_start`), but for those of the fight with the dragon,
//! 25.6 MB more, which are asked for when he comes to the End while she
//! lives (`ready_fight`; R647), and for those of the gates before the
//! challenge rooms, 6.8 MB, which are asked for when he first comes to a
//! stronghold (`ready_tallies`; R695). The music is not decoded here but
//! while it plays; the bank only knows its files.
//! Those of all block groups would take 139.8 MB more, so a
//! group is readied when the player looks at one of its blocks or holds
//! one, for about 1 MB. The clips of a creature are readied when the first
//! of its kind comes near (`ready_mob`): 0.5 to 4.8 MB each, and 54.2 MB for
//! all of them and their young. The work of the villagers, 14 MB for all
//! professions and 5 for an armorer alone, is asked for by its first play.
//!
//! Nothing is skipped silently. A table that cannot be read and an event
//! that the table does not hold are errors from `open`; for a creature it is
//! none, since the table does not have every cue for every creature, and
//! that cue is silent. A clip file that is
//! not in the folder, or that cannot be decoded, is told once on standard
//! error with its name, and the game goes on without it (R608). A clip file
//! of a resource pack is not of the folder: it is decoded when the packs are
//! read, and what is wrong with it is an error (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::{Cell, RefCell};
use std::collections::hash_map::Entry;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use haiku_content::{MobCue, MobKind, MobSound};
use serde_json::Value;

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::clip_decoder::{clip_samples, ClipDecoder};
use crate::mob_events::{mob_events, mob_volume, step_cue};
use crate::mob_pool::MobPool;
use crate::moving_part::MovingPart;
use crate::music_piece::MusicPiece;
use crate::music_track::MusicTrack;
use crate::sound::Sound;
use crate::sound_clip::SoundClip;
use crate::step_pack::clip_index;
use crate::step_set::StepSet;
use crate::voice_call::VoiceCall;
use crate::voice_place::VoicePlace;
use crate::volume_slider::VolumeSlider;
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The file of the sound folder that holds the owner's sound table.
const TABLE_FILE: &str = "sound_volumes.json";

/// What every clip path of the table starts with, before the path under
/// the sound folder.
const PATH_PREFIX: &str = "sounds/";

/// The most events a clip entry may pass through to reach a file. The
/// table lets an entry name another event in place of a file.
const EVENT_DEPTH: u32 = 4;

/// The most minutes that the decoded clips of resource packs last
/// together. APPROX: our own bound on their memory (R580).
const PACK_MINUTES: usize = 20;

/// The samples of `PACK_MINUTES`, which take about 202 MiB.
const PACK_SAMPLES: usize = PACK_MINUTES * 60 * SAMPLE_RATE_HZ as usize;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A clip for the trial of a volume slider: its gain at the source, and its
/// samples (R609).
type Trial = (f32, Arc<[f32]>);

/// What the creatures are heard with, and the place of each cue in it.
type MobPools = (Vec<MobPool>, HashMap<(MobKind, bool, MobCue), usize>);

/// The effect clips of the sound folder: the clips of each sound, and
/// the clips decoded so far (R523, R524).
pub struct SoundBank {
  /// The clips of each `Sound`, by `Sound::index`, in table order. A pool
  /// is empty when none of its files is there.
  sounds: Vec<Vec<SoundClip>>,
  /// The clips of each block group and action, at
  /// `group.index() * BlockAction::COUNT + action.index()`, in table
  /// order. The pools of the silent group are empty.
  blocks: Vec<Vec<SoundClip>>,
  /// What the creatures are heard with, for each cue that the table has an
  /// event for (R608).
  mobs: Vec<MobPool>,
  /// The place in `mobs` of what a creature is heard with: its kind,
  /// whether it is young, and what it does.
  cues: HashMap<(MobKind, bool, MobCue), usize>,
  /// The clips of each `MovingPart`, in table order: those of shutting at
  /// `2 * part.index()`, and those of opening behind them (R612).
  parts: Vec<Vec<SoundClip>>,
  /// The clips of each `MusicTrack`, by `MusicTrack::index` (R647): none for
  /// a piece of the game's own (R705). They are streamed and never lie in
  /// `decoded`.
  tracks: Vec<Vec<SoundClip>>,
  /// The thread that decodes the clips (R608).
  decoder: ClipDecoder,
  /// The clips that were asked for, by file: the samples, mono at
  /// `SAMPLE_RATE_HZ`, or `None` for one that is not decoded yet or cannot
  /// be.
  decoded: RefCell<HashMap<PathBuf, Option<Arc<[f32]>>>>,
  /// The block groups that were readied, by `BlockSound::index` (R608).
  groups: RefCell<Vec<bool>>,
  /// The creatures that were readied, the grown and the young ones of a kind
  /// by themselves (R608).
  forms: RefCell<Vec<(MobKind, bool)>>,
  /// Whether the sounds of the fight were readied (R647).
  fight: Cell<bool>,
  /// Whether those of the gates before the challenge rooms were (R695).
  tallies: Cell<bool>,
  /// The samples in `decoded` that came by `ready_file` (R580).
  pack_samples: Cell<usize>,
  /// The clip index each pool played last: the pools of `sounds`, then
  /// those of `blocks`, of `mobs` and of `parts`. `None` before the pool's
  /// first play.
  last: RefCell<Vec<Option<usize>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundBank {
  /// Reads the sound table of `folder` and finds the clips of every
  /// sound. No clip is decoded yet. The clip files that are not there are
  /// told on standard error, each once, and left out (R608).
  ///
  /// # Errors
  ///
  /// `AudioError::SoundBank` when the table cannot be read, or has no event
  /// for a sound, a track, a block group or a moving part.
  pub fn open(folder: &Path) -> Result<SoundBank, AudioError> {
    let table = read_table(folder)?;
    let mut sounds = Vec::with_capacity(Sound::COUNT);
    for sound in Sound::ALL {
      sounds.push(listed_clips(folder, &table, sound.event())?);
    }
    let mut tracks = Vec::with_capacity(MusicTrack::COUNT);
    for track in MusicTrack::ALL {
      tracks.push(match track.event() {
        Some(event) => listed_clips(folder, &table, event)?,
        None => Vec::new(),
      });
    }
    let mut blocks =
      Vec::with_capacity(BlockSound::COUNT * BlockAction::COUNT);
    for group in BlockSound::ALL {
      for action in BlockAction::ALL {
        blocks.push(block_clips(folder, &table, group, action)?);
      }
    }
    let (mut mobs, cues) = mob_pools(folder, &table)?;
    let mut parts = part_pools(folder, &table)?;
    let mut missing = leave_out_missing(&mut sounds);
    missing.extend(leave_out_missing(&mut blocks));
    missing.extend(leave_out_missing(&mut parts));
    missing.extend(leave_out_missing(&mut tracks));
    let clips_of_mobs = mobs.iter_mut().map(|pool| &mut pool.clips);
    missing.extend(leave_out_missing(clips_of_mobs));
    for file in missing {
      eprintln!("haiku_craft: no sound file {}", file.display());
    }
    let pools = sounds.len() + blocks.len() + mobs.len() + parts.len();
    Ok(SoundBank {
      sounds,
      blocks,
      mobs,
      cues,
      parts,
      tracks,
      decoder: ClipDecoder::start(),
      decoded: RefCell::new(HashMap::new()),
      groups: RefCell::new(vec![false; BlockSound::COUNT]),
      forms: RefCell::new(Vec::new()),
      fight: Cell::new(false),
      tallies: Cell::new(false),
      pack_samples: Cell::new(0),
      last: RefCell::new(vec![None; pools]),
    })
  }

  /// The clip that `sound` plays as its `pick`-th play, with its samples,
  /// mono at `SAMPLE_RATE_HZ` and shared, or `None` while they are not
  /// decoded (R608). No file plays twice in a row from a pool of more than
  /// one.
  pub fn render(
    &self,
    sound: Sound,
    pick: u64,
  ) -> Option<(SoundClip, Arc<[f32]>)> {
    let slot = sound.index();
    self.clip_of(&self.sounds[slot], slot, pick)
  }

  /// The voice of `sound` from `place` at `pitch`, `level` loud: the clip
  /// that it plays as its `pick`-th play (R523, R695). `level` is the play
  /// volume of this one voice. How far it carries is what the sound's own
  /// volume gives, so a soft note of a gate is heard from as far away as a
  /// loud one. `None` while the clip is not decoded.
  ///
  /// # Panics
  ///
  /// When `level` is not finite or below 0.
  pub(crate) fn sound_call(
    &self,
    sound: Sound,
    pick: u64,
    pitch: f32,
    level: f32,
    place: VoicePlace,
  ) -> Option<VoiceCall> {
    assert!(
      level.is_finite() && level >= 0.0,
      "{sound:?} at the volume {level}"
    );
    let (clip, samples) = self.render(sound, pick)?;
    Some(VoiceCall {
      samples,
      pitch,
      gain: clip.gain(level),
      slider: VolumeSlider::of_sound(sound),
      range: clip.range(sound.volume()),
      place,
      own: place.is_own(),
    })
  }

  /// The clip that `action` on a block of `group` plays as its `pick`-th
  /// play, with its samples and the pitch of the action and the group, or
  /// `None` for the silent group and while they are not decoded (R608).
  pub fn render_block(
    &self,
    group: BlockSound,
    action: BlockAction,
    pick: u64,
  ) -> Option<(SoundClip, Arc<[f32]>, f32)> {
    let pool = group.index() * BlockAction::COUNT + action.index();
    let clips = &self.blocks[pool];
    let (clip, samples) =
      self.clip_of(clips, self.sounds.len() + pool, pick)?;
    Some((clip, samples, action.pitch() * group.pitch()))
  }

  /// The clip that `part` plays as its `pick`-th play when it opens or
  /// comes on (`on`), or when it shuts or goes off, with its samples as they
  /// were recorded, or `None` while they are not decoded (R612).
  pub fn render_part(
    &self,
    part: MovingPart,
    on: bool,
    pick: u64,
  ) -> Option<(SoundClip, Arc<[f32]>)> {
    let before = self.sounds.len() + self.blocks.len() + self.mobs.len();
    let pool = 2 * part.index() + usize::from(on);
    self.clip_of(&self.parts[pool], before + pool, pick)
  }

  /// The clips of `part` when it opens or comes on (`on`), or when it
  /// shuts or goes off, in table order (R612).
  pub fn part_clips(&self, part: MovingPart, on: bool) -> &[SoundClip] {
    &self.parts[2 * part.index() + usize::from(on)]
  }

  /// The voice of the creature sound `sound` from `place`: its clip, its
  /// volume and its pitch (R608). `None` for a cue that the table has no
  /// event for, and while the clip is not decoded.
  pub(crate) fn mob_call(
    &self,
    sound: &MobSound,
    place: VoicePlace,
  ) -> Option<VoiceCall> {
    let number = *self.cues.get(&(sound.kind, sound.young, sound.cue))?;
    let pool = &self.mobs[number];
    let slot = self.sounds.len() + self.blocks.len() + number;
    let (clip, samples) = self.clip_of(&pool.clips, slot, sound.pick)?;
    Some(VoiceCall {
      samples,
      pitch: sound.pitch * pool.pitch,
      gain: clip.gain(pool.volume),
      slider: VolumeSlider::Mob(sound.kind),
      range: clip.range(pool.volume),
      place,
      own: place.is_own(),
    })
  }

  /// What the step `sound` of a creature is heard with on a block of
  /// `under`: the step event of the creature, or that for such a block where
  /// it has one (`step_cue`). `None` when the table has no step for the
  /// creature, which is then heard with the step of the block (R608).
  pub(crate) fn step_sound(
    &self,
    sound: MobSound,
    under: BlockSound,
  ) -> Option<MobSound> {
    let cues = [step_cue(sound.kind, under), MobCue::Step];
    let mut own = cues.into_iter().map(|cue| MobSound { cue, ..sound });
    own.find(|step| {
      self.cues.contains_key(&(step.kind, step.young, step.cue))
    })
  }

  /// The voice of the creature `kind` for the trial of its volume slider,
  /// as its gain and its samples: what it says of its own accord, or how it
  /// is hurt for one that says nothing (R609). `None` as `at_once` has it.
  pub(crate) fn mob_trial(&self, kind: MobKind) -> Option<Trial> {
    let cues = [MobCue::Ambient, MobCue::Hurt];
    let place = |cue| self.cues.get(&(kind, false, cue));
    let pool = &self.mobs[*cues.into_iter().find_map(place)?];
    self.at_once(&pool.clips, pool.volume)
  }

  /// The first clip of `sound` for the trial of a volume slider (R609).
  pub(crate) fn sound_trial(&self, sound: Sound) -> Option<Trial> {
    self.at_once(self.sound_clips(sound), sound.volume())
  }

  /// The first clip of `action` on `group` for the trial of a volume slider
  /// (R609).
  pub(crate) fn block_trial(
    &self,
    group: BlockSound,
    action: BlockAction,
  ) -> Option<Trial> {
    let clips = self.block_clips(group, action);
    self.at_once(clips, action.volume(group.volume()))
  }

  /// The first clip of `clips` played at the volume `play`, as its gain at
  /// the source and its samples (R609). One that is not decoded yet is
  /// decoded here and now, some milliseconds for a second of sound: this is
  /// for a menu, and no tick asks for it. `None` when no file of the pool is
  /// there, and for one that cannot be decoded, which is told on standard
  /// error.
  fn at_once(&self, clips: &[SoundClip], play: f32) -> Option<Trial> {
    let clip = clips.first()?;
    if let Some(samples) = self.samples_of(&clip.path) {
      return Some((clip.gain(play), samples));
    }
    match clip_samples(&clip.path) {
      Ok(samples) => {
        let kept = Some(Arc::clone(&samples));
        self.decoded.borrow_mut().insert(clip.path.clone(), kept);
        Some((clip.gain(play), samples))
      }
      Err(error) => {
        eprintln!("haiku_craft: {error}");
        None
      }
    }
  }

  /// The clips of `action` on `group`, in table order: empty for the
  /// silent group.
  pub fn block_clips(
    &self,
    group: BlockSound,
    action: BlockAction,
  ) -> &[SoundClip] {
    &self.blocks[group.index() * BlockAction::COUNT + action.index()]
  }

  /// The clips of `sound`, in table order.
  pub fn sound_clips(&self, sound: Sound) -> &[SoundClip] {
    &self.sounds[sound.index()]
  }

  /// Where each track of the music comes from, by `MusicTrack::index`, or
  /// `None` for one whose file is not in the folder (R647, R705).
  pub(crate) fn track_pieces(
    &self,
  ) -> [Option<MusicPiece>; MusicTrack::COUNT] {
    MusicTrack::ALL.map(|track| {
      let listed = || self.tracks[track.index()].first().cloned();
      track.own().or_else(|| listed().map(MusicPiece::Listed))
    })
  }

  /// Has the clips decoded that any game may need from its start on: those
  /// of every sound but the ones of the fight with the dragon and of the
  /// gates before the challenge rooms, and those of every moving part (R608,
  /// R612, R647, R695).
  pub(crate) fn ready_start(&self) {
    for sound in Sound::ALL {
      if !sound.is_of_fight() && !sound.is_of_tally() {
        self.ready(sound);
      }
    }
    for part in MovingPart::ALL {
      self.ready_part(part);
    }
  }

  /// Has the clips of the fight with the dragon decoded on the thread for
  /// that (R647; see `Audio::ready_fight`). Once they were readied it costs
  /// nothing.
  pub(crate) fn ready_fight(&self) {
    if !self.fight.replace(true) {
      for sound in Sound::ALL {
        if sound.is_of_fight() {
          self.ready(sound);
        }
      }
    }
  }

  /// Has the clips of the gates before the challenge rooms decoded on the
  /// thread for that (R695; see `Audio::ready_tallies`). Once they were
  /// readied it costs nothing.
  pub(crate) fn ready_tallies(&self) {
    if !self.tallies.replace(true) {
      for sound in Sound::ALL {
        if sound.is_of_tally() {
          self.ready(sound);
        }
      }
    }
  }

  /// Has the clips of `sound` decoded on the thread for that, so that they
  /// are there when it plays (R608).
  pub fn ready(&self, sound: Sound) {
    self.ask(self.sound_clips(sound));
  }

  /// Has the clips of `part`, opening and shutting, decoded on the thread
  /// for that (R612).
  pub fn ready_part(&self, part: MovingPart) {
    for on in [false, true] {
      self.ask(self.part_clips(part, on));
    }
  }

  /// Has the clips of the block group `group` decoded on the thread for
  /// that, so that they are there when one of its blocks is struck, broken
  /// or placed (R608). A group that was readied before costs nothing.
  pub fn ready_block(&self, group: BlockSound) {
    let mut groups = self.groups.borrow_mut();
    if !std::mem::replace(&mut groups[group.index()], true) {
      for action in BlockAction::ALL {
        self.ask(self.block_clips(group, action));
      }
    }
  }

  /// Has the clips of every sound of the creature `kind`, grown or young,
  /// decoded on the thread for that, so that they are there when the first
  /// one that comes near is heard (R608). What was readied before costs
  /// nothing. The work of a villager is left out: there are thirteen, and
  /// some last long.
  pub fn ready_mob(&self, kind: MobKind, young: bool) {
    let mut forms = self.forms.borrow_mut();
    if forms.contains(&(kind, young)) {
      return;
    }
    forms.push((kind, young));
    for cue in MobCue::all() {
      if matches!(cue, MobCue::Work(_)) {
        continue;
      }
      if let Some(&number) = self.cues.get(&(kind, young, cue)) {
        self.ask(&self.mobs[number].clips);
      }
    }
  }

  /// Decodes the clip `file` of a resource pack, which need not be in the
  /// sound folder (R580). It is kept, as the other clips are, so that a
  /// file is decoded once.
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when the file cannot be read or decoded, or when
  /// it lasts longer than one clip may, or than the clips of the packs
  /// before it leave of `PACK_MINUTES`.
  pub fn ready_file(&self, file: &Path) -> Result<(), AudioError> {
    if self.samples_of(file).is_some() {
      return Ok(());
    }
    let samples = clip_samples(file)?;
    let held = self.pack_samples.get() + samples.len();
    if held > PACK_SAMPLES {
      return Err(AudioError::Clip {
        path: file.to_path_buf(),
        reason: format!(
          "with it the clips of the packs last more than {PACK_MINUTES} \
           minutes"
        ),
      });
    }
    self.pack_samples.set(held);
    let mut decoded = self.decoded.borrow_mut();
    decoded.insert(file.to_path_buf(), Some(samples));
    Ok(())
  }

  /// The samples of the clip `file` of a resource pack, mono at
  /// `SAMPLE_RATE_HZ` and shared (R580). It is not decoded here, since a
  /// tick asks for it (R608).
  ///
  /// # Errors
  ///
  /// `AudioError::Clip` when `ready_file` has not decoded it.
  pub fn render_file(&self, file: &Path) -> Result<Arc<[f32]>, AudioError> {
    self.samples_of(file).ok_or_else(|| AudioError::Clip {
      path: file.to_path_buf(),
      reason: "it was not decoded ahead".to_string(),
    })
  }

  /// The clip of `clips` that the `pick`-th play of the pool in `slot`
  /// takes, with its decoded samples. The pick is kept as the pool's
  /// last clip, and the next one is of another file if there is any: a file
  /// lies in the pool as often as its weight, so another place in it may
  /// hold the same one (R608). A pool without clips has none, and one whose
  /// clip is not decoded yet asks for all its clips and has none this time.
  fn clip_of(
    &self,
    clips: &[SoundClip],
    slot: usize,
    pick: u64,
  ) -> Option<(SoundClip, Arc<[f32]>)> {
    if clips.is_empty() {
      return None;
    }
    let mut last = self.last.borrow_mut();
    let first = clip_index(pick, clips.len(), last[slot]);
    let played = last[slot].map(|place| &clips[place].path);
    let index = (0..clips.len())
      .map(|on| (first + on) % clips.len())
      .find(|&place| Some(&clips[place].path) != played)
      .unwrap_or(first);
    let clip = &clips[index];
    let Some(samples) = self.samples_of(&clip.path) else {
      self.ask(clips);
      return None;
    };
    last[slot] = Some(index);
    Some((clip.clone(), samples))
  }

  /// Has every clip of `clips` decoded that was not asked for before.
  fn ask(&self, clips: &[SoundClip]) {
    let mut decoded = self.decoded.borrow_mut();
    for clip in clips {
      if let Entry::Vacant(place) = decoded.entry(clip.path.clone()) {
        place.insert(None);
        self.decoder.order(clip.path.clone());
      }
    }
  }

  /// The samples of the clip file `file`, or `None` while it is not decoded.
  /// What the thread has done since the last look is taken in first, and a
  /// file that cannot be decoded is told once on standard error.
  fn samples_of(&self, file: &Path) -> Option<Arc<[f32]>> {
    let mut decoded = self.decoded.borrow_mut();
    while let Some((done, samples)) = self.decoder.take() {
      match samples {
        Ok(samples) => {
          decoded.insert(done, Some(samples));
        }
        Err(error) => eprintln!("haiku_craft: {error}"),
      }
    }
    decoded.get(file).cloned().flatten()
  }
}

/// Takes the clips whose files are not in the folder out of `pools`, and
/// returns those files.
fn leave_out_missing<'a>(
  pools: impl IntoIterator<Item = &'a mut Vec<SoundClip>>,
) -> BTreeSet<PathBuf> {
  let mut missing = BTreeSet::new();
  for pool in pools {
    pool.retain(|clip| {
      let here = clip.path.is_file();
      if !here {
        missing.insert(clip.path.clone());
      }
      here
    });
  }
  missing
}

/// The events of the sound table of `folder`, by name.
///
/// # Errors
///
/// `AudioError::SoundBank` when the table file cannot be read, is not
/// JSON, or has no `events` object.
pub(crate) fn read_table(folder: &Path) -> Result<Value, AudioError> {
  let path = folder.join(TABLE_FILE);
  let text = fs::read_to_string(&path)
    .map_err(|e| bank_error(&path, format!("no sound table: {e}")))?;
  let not_json = |e: serde_json::Error| {
    bank_error(&path, format!("a table that is not JSON: {e}"))
  };
  let mut table: Value = serde_json::from_str(&text).map_err(not_json)?;
  match table.get_mut("events") {
    Some(events) if events.is_object() => Ok(events.take()),
    _ => Err(bank_error(&path, "a table with no events".to_string())),
  }
}

/// What each creature is heard with, grown and young, for every cue: the
/// clips of the first event of `mob_events` that the table holds, and where
/// each lies in the list. A cue without an event has no place (R608).
///
/// # Errors
///
/// `AudioError::SoundBank` when an entry is not as the table's format has
/// it.
fn mob_pools(
  folder: &Path,
  table: &Value,
) -> Result<MobPools, AudioError> {
  let (mut pools, mut places) = (Vec::new(), HashMap::new());
  for kind in MobKind::ALL {
    for form in [(kind, false), (kind, true)] {
      for cue in MobCue::all() {
        for (event, pitch) in mob_events(form.0, form.1, cue) {
          let clips = event_clips(folder, table, &event, EVENT_DEPTH)?;
          if clips.is_empty() {
            continue;
          }
          places.insert((form.0, form.1, cue), pools.len());
          let volume = mob_volume(table, &event, cue);
          pools.push(MobPool {
            clips,
            volume,
            pitch,
          });
          break;
        }
      }
    }
  }
  Ok((pools, places))
}

/// The clips of each `MovingPart`, as `SoundBank::parts` has them (R612).
///
/// # Errors
///
/// `AudioError::SoundBank` when one of its events is not in the table with a
/// clip.
fn part_pools(
  folder: &Path,
  table: &Value,
) -> Result<Vec<Vec<SoundClip>>, AudioError> {
  let mut parts = Vec::with_capacity(MovingPart::COUNT * 2);
  for part in MovingPart::ALL {
    for on in [false, true] {
      let event = part.event(on);
      let clips = event_clips(folder, table, &event, EVENT_DEPTH)?;
      if clips.is_empty() {
        let reason = format!("no clip for the event {event}");
        return Err(bank_error(folder, reason));
      }
      parts.push(clips);
    }
  }
  Ok(parts)
}

/// The clips of `action` on a block of `group`: those of the first event
/// of `block_events` that the table holds. The silent group has none.
///
/// # Errors
///
/// `AudioError::SoundBank` when none of the events is in the table with a
/// clip.
fn block_clips(
  folder: &Path,
  table: &Value,
  group: BlockSound,
  action: BlockAction,
) -> Result<Vec<SoundClip>, AudioError> {
  let Some(set) = group.step_set() else {
    return Ok(Vec::new());
  };
  for event in block_events(group, set, action) {
    let clips = event_clips(folder, table, &event, EVENT_DEPTH)?;
    if !clips.is_empty() {
      return Ok(clips);
    }
  }
  let reason = format!("no event for {action:?} on {group:?}");
  Err(bank_error(folder, reason))
}

/// The names of the events to look up for `action` on a block of
/// `group`, best first: the group's own event, then that of the classic
/// material of its footstep family `set`.
///
/// APPROX: the table lists events and not which five events make a
/// sound type, so the group's own event is found by its name
/// (`block.<group>.<action>`), and a group with no event of that name
/// for an action takes its classic material's. 107 of the 130 sounding
/// groups have all their own events.
fn block_events(
  group: BlockSound,
  set: StepSet,
  action: BlockAction,
) -> [String; 2] {
  let stem = match action {
    BlockAction::Break => "break",
    BlockAction::Place => "place",
    BlockAction::Hit => "hit",
  };
  let own = format!("block.{}.{stem}", block_name(group));
  let classic = format!("block.{}.{stem}", classic_material(set));
  [own, classic]
}

/// The name of `group` in its event names: the group's name in lower
/// case with underscores, except for the groups whose events the table
/// names another way (APPROX, our own table: the table's names with
/// `_block`, and three groups that share the events of the group they
/// are a form of).
fn block_name(group: BlockSound) -> String {
  let other = match group {
    BlockSound::Slime => "slime_block",
    BlockSound::Honey => "honey_block",
    BlockSound::Coral => "coral_block",
    BlockSound::Netherite => "netherite_block",
    BlockSound::Amethyst => "amethyst_block",
    BlockSound::Dripstone => "dripstone_block",
    BlockSound::CrackedDecoratedPot => "decorated_pot",
    BlockSound::HardCrop => "crop",
    BlockSound::TwistingVines => "weeping_vines",
    _ => return snake_case(&format!("{group:?}")),
  };
  other.to_string()
}

/// `name`, written in capitals without spaces, in lower case with an
/// underscore before each capital but the first: `NetherBricks` gives
/// `nether_bricks`.
pub(crate) fn snake_case(name: &str) -> String {
  let mut out = String::with_capacity(name.len() + 4);
  for (position, letter) in name.chars().enumerate() {
    if letter.is_ascii_uppercase() && position > 0 {
      out.push('_');
    }
    out.push(letter.to_ascii_lowercase());
  }
  out
}

/// The classic material whose events a block of the footstep family
/// `set` plays when its group has none of its own for an action.
///
/// APPROX: our own table. Metal and glass take stone, as the nearest
/// hard material, and the soft family takes wool.
fn classic_material(set: StepSet) -> &'static str {
  match set {
    StepSet::Stone | StepSet::Metal | StepSet::Glass => "stone",
    StepSet::Wood => "wood",
    StepSet::Grass | StepSet::Earth | StepSet::Mud => "grass",
    StepSet::Gravel => "gravel",
    StepSet::Sand => "sand",
    StepSet::Snow => "snow",
    StepSet::Soft => "wool",
  }
}

/// The clips of the event `event`, which the table must hold, as
/// `event_clips` has them.
///
/// # Errors
///
/// `AudioError::SoundBank` when the event is not in the table, or one of its
/// entries is not as the table's format has it.
fn listed_clips(
  folder: &Path,
  table: &Value,
  event: &str,
) -> Result<Vec<SoundClip>, AudioError> {
  if table.get(event).is_none() {
    let reason = format!("no event {event} in its table");
    return Err(bank_error(folder, reason));
  }
  event_clips(folder, table, event, EVENT_DEPTH)
}

/// The clips of the event `name` of `table`, in table order, each as
/// many times as its weight, whether its file is in `folder` or not. An
/// event that the table does not hold has none. An entry that names another
/// event gives that event's clips, through at most `depth` events.
///
/// # Errors
///
/// `AudioError::SoundBank` when an entry is not as the table's format
/// has it.
fn event_clips(
  folder: &Path,
  table: &Value,
  name: &str,
  depth: u32,
) -> Result<Vec<SoundClip>, AudioError> {
  let Some(event) = table.get(name) else {
    return Ok(Vec::new());
  };
  let bad = |what: &str| bank_error(folder, format!("{name}: {what}"));
  let files = event
    .get("files")
    .and_then(Value::as_array)
    .ok_or_else(|| bad("an event with no files list"))?;
  let mut clips = Vec::new();
  for file in files {
    if let Some(other) = file.get("event").and_then(Value::as_str) {
      if depth == 0 {
        return Err(bad("events that name each other without end"));
      }
      clips.extend(event_clips(folder, table, other, depth - 1)?);
      continue;
    }
    let listed = file
      .get("path")
      .and_then(Value::as_str)
      .ok_or_else(|| bad("a file with no path"))?;
    let under = listed
      .strip_prefix(PATH_PREFIX)
      .ok_or_else(|| bad("a path outside sounds/"))?;
    let number = |key: &str| {
      file
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| bad("a file with a number missing"))
    };
    let clip = SoundClip {
      path: folder.join(under),
      volume: number("volume")? as f32,
      attenuation: number("attenuation_distance")? as f32,
    };
    let weight = number("weight")?.max(1.0) as usize;
    clips.extend(std::iter::repeat_n(clip, weight));
  }
  Ok(clips)
}

/// The audio error for the sound bank, with the reason as its text.
fn bank_error(path: &Path, reason: String) -> AudioError {
  AudioError::SoundBank {
    path: path.to_path_buf(),
    reason,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::thread;
  use std::time::{Duration, Instant};

  use haiku_core::Vec3;

  use super::*;
  use crate::step_pack::decode_clip;
  use crate::voice_source::one_ear;

  /// The sound folder of the repository, found from this crate.
  fn sound_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds")
  }

  /// The bank of the real sound folder, which must open.
  fn real_bank() -> SoundBank {
    SoundBank::open(&sound_folder()).expect("the sound folder opens")
  }

  /// The events of the real sound table.
  fn real_table() -> Value {
    read_table(&sound_folder()).expect("the table reads")
  }

  /// The folder and file name of the clip, as `folder/file`.
  fn tail(clip: &SoundClip) -> String {
    let path = &clip.path;
    let file = path.file_name().expect("a file").to_string_lossy();
    let dir = path.parent().and_then(Path::file_name).expect("a folder");
    format!("{}/{file}", dir.to_string_lossy())
  }

  /// Waits until the thread has decoded all that `bank` asked for.
  fn settle(bank: &SoundBank) {
    let started = Instant::now();
    let waits = || bank.decoded.borrow().values().any(Option::is_none);
    while waits() {
      assert!(started.elapsed() < Duration::from_secs(60), "it hangs");
      thread::sleep(Duration::from_millis(1));
      // A look at any file takes in what is done.
      assert!(bank.samples_of(Path::new("")).is_none());
    }
  }

  /// The first clip of `action` on `group`, as `folder/file`.
  fn first(
    bank: &SoundBank,
    group: BlockSound,
    action: BlockAction,
  ) -> String {
    tail(&bank.block_clips(group, action)[0])
  }

  /// The play volumes that the table lists for the event `name` in the
  /// category `category`.
  fn table_volumes(table: &Value, name: &str, category: &str) -> Vec<f64> {
    let plays = table[name]["plays"].as_array().expect("plays");
    plays
      .iter()
      .filter(|play| play["category"] == category)
      .filter_map(|play| play["volume"].as_f64())
      .collect()
  }

  #[test]
  fn r523_snake_case_puts_an_underscore_before_each_later_capital() {
    assert_eq!(snake_case("Stone"), "stone");
    assert_eq!(snake_case("NetherBricks"), "nether_bricks");
    let long = snake_case("BambooWoodHangingSign");
    assert_eq!(long, "bamboo_wood_hanging_sign");
  }

  #[test]
  fn r524_every_sound_has_the_clips_of_its_event() {
    let bank = real_bank();
    for sound in Sound::ALL {
      assert!(!bank.sound_clips(sound).is_empty(), "{sound:?}");
    }
    // Three bites, three hurts, four blasts, and single clips.
    assert_eq!(bank.sound_clips(Sound::Eat).len(), 3);
    assert_eq!(bank.sound_clips(Sound::Hurt).len(), 3);
    assert_eq!(bank.sound_clips(Sound::Explode).len(), 4);
    assert_eq!(tail(&bank.sound_clips(Sound::Pop)[0]), "random/pop.ogg");
    assert_eq!(tail(&bank.sound_clips(Sound::Burp)[0]), "random/burp.ogg");
    assert_eq!(tail(&bank.sound_clips(Sound::Hurt)[0]), "damage/hit1.ogg");
    // R548: the three clips of breaking glass.
    let glass = bank.sound_clips(Sound::PotionBreak);
    assert_eq!(glass.len(), 3);
    assert_eq!(tail(&glass[0]), "random/glass1.ogg");
  }

  #[test]
  fn r524_the_volume_of_each_sound_is_one_the_table_lists() {
    // Eating and drinking have no play site in the table; the sound
    // volume spec gives 1.0 as the working value for them, for a breaking
    // item (R560) and for a shield (R650). The wind of a glide has a play
    // site whose volume is a formula (R558). Of the End ship's sounds one
    // has a play site without a volume and one a range, two are listed
    // louder than 1, which carries them farther than she needs, and three
    // have a volume of our own, by how far they are to carry (R603). So has
    // the voice of the ritual, which is gone 7 blocks away at the volume of
    // the table (R610), and so have all sounds of the fight with the dragon
    // (R647), which have a test of their own. The bell of a wing gate is
    // softer than that of a note block (R632). The water that rises in a
    // gate before a challenge room has no play site (R695).
    let table = real_table();
    let carried = [Sound::IronDoor, Sound::SailFalls, Sound::RitualVoice];
    for sound in Sound::ALL.into_iter().filter(|s| !s.is_of_fight()) {
      let plays = table[sound.event()]["plays"].as_array().expect("plays");
      let listed: Vec<f64> =
        plays.iter().filter_map(|p| p["volume"].as_f64()).collect();
      let ours = f64::from(sound.volume());
      if listed.is_empty() {
        let free = [
          Sound::Eat,
          Sound::Drink,
          Sound::Wind,
          Sound::ItemBreak,
          Sound::ShipLeaves,
          Sound::FireCrackle,
          Sound::ShieldBlock,
          Sound::ShieldBreak,
          Sound::WaterRises,
        ];
        assert!(free.contains(&sound), "{sound:?}");
        assert_eq!(ours, 1.0, "{sound:?}");
      } else if [Sound::Heartbeat, Sound::Horn].contains(&sound) {
        assert_eq!(ours, 1.0, "{sound:?}");
        assert!(listed.iter().all(|v| *v > 1.0), "{sound:?}: {listed:?}");
      } else if sound == Sound::VeinClick {
        assert_eq!(ours, 4.0, "{sound:?}");
      } else if carried.contains(&sound) {
        assert_eq!(ours, 3.0, "{sound:?}");
      } else if sound == Sound::GateNote {
        assert_eq!((ours, listed), (0.5, vec![3.0]), "{sound:?}");
      } else {
        let near = listed.iter().any(|v| (v - ours).abs() < 1e-6);
        assert!(near, "{sound:?}: {ours} is not in {listed:?}");
      }
    }
  }

  #[test]
  fn r608_a_clip_that_is_not_decoded_yet_is_not_played_nor_waited_for() {
    let bank = real_bank();
    assert!(bank.decoded.borrow().is_empty(), "opening decodes nothing");
    bank.ready(Sound::Heartbeat);
    settle(&bank);
    let decoded = || bank.decoded.borrow().len();
    assert_eq!(decoded(), 4, "all four of its clips");
    for pick in 0..40 {
      let (clip, samples) =
        bank.render(Sound::Heartbeat, pick).expect("it was readied");
      assert!(!samples.is_empty(), "{}", clip.path.display());
    }
    bank.ready(Sound::Heartbeat);
    assert_eq!(decoded(), 4, "none is asked for twice");
    // One that nobody readied is asked for, and heard the next time.
    assert!(bank.render(Sound::Hurt, 0).is_none());
    assert_eq!(decoded(), 7, "all three of its clips");
    settle(&bank);
    assert!(bank.render(Sound::Hurt, 1).is_some());
  }

  #[test]
  fn r608_two_plays_of_a_clip_share_its_samples() {
    let bank = real_bank();
    bank.ready(Sound::Hiss);
    settle(&bank);
    let play = |pick| bank.render(Sound::Hiss, pick).expect("one clip").1;
    assert!(Arc::ptr_eq(&play(0), &play(1)));
  }

  /// The sound of a creature at its own pitch 1, as its `pick`-th.
  fn sound_of(
    kind: MobKind,
    young: bool,
    cue: MobCue,
    pick: u64,
  ) -> MobSound {
    MobSound {
      kind,
      young,
      cue,
      pitch: 1.0,
      pick,
    }
  }

  /// The pool that the grown creature `kind` has for `cue`, if any.
  fn pool(bank: &SoundBank, kind: MobKind, cue: MobCue) -> Option<&MobPool> {
    let place = bank.cues.get(&(kind, false, cue))?;
    Some(&bank.mobs[*place])
  }

  #[test]
  fn r608_every_creature_is_heard_as_far_as_the_table_goes() {
    let bank = real_bank();
    let has = |kind, cue| pool(&bank, kind, cue).is_some();
    for kind in MobKind::ALL {
      assert!(has(kind, MobCue::Hurt), "{kind:?}");
      assert!(has(kind, MobCue::Death), "{kind:?}");
      // The creeper comes "without a sound" (four-creatures spec, 7), and
      // the table has no voice of the golem either. The mobs crate has the
      // same two (`entity_store/cries.rs`).
      let mute = [MobKind::Creeper, MobKind::IronGolem].contains(&kind);
      assert_eq!(has(kind, MobCue::Ambient), !mute, "{kind:?}");
    }
    let done = [
      (MobKind::Skeleton, MobCue::Shoot),
      (MobKind::Vex, MobCue::Charge),
      (MobKind::Zombie, MobCue::Infect),
      (MobKind::ZombieVillager, MobCue::Cure),
      (MobKind::ZombieVillager, MobCue::Converted),
      (MobKind::IronGolem, MobCue::Attack),
      (MobKind::IronGolem, MobCue::Damage),
      (MobKind::IronGolem, MobCue::Repair),
      (MobKind::Wolf, MobCue::Growl),
      (MobKind::Wolf, MobCue::Pant),
      (MobKind::Wolf, MobCue::Whine),
      (MobKind::Wolf, MobCue::Shake),
      (MobKind::Cat, MobCue::StrayAmbient),
      (MobKind::Cat, MobCue::Purr),
      (MobKind::Cat, MobCue::Hiss),
      (MobKind::Cat, MobCue::Eat),
      (MobKind::Cow, MobCue::Milk),
      (MobKind::Sheep, MobCue::Shear),
      (MobKind::Chicken, MobCue::Egg),
      (MobKind::Horse, MobCue::Angry),
      (MobKind::Horse, MobCue::Saddle),
      (MobKind::Horse, MobCue::StepWood),
      (MobKind::Camel, MobCue::StepSand),
      (MobKind::Villager, MobCue::Trade),
      (MobKind::Villager, MobCue::Yes),
      (MobKind::Villager, MobCue::No),
    ];
    for (kind, cue) in done {
      assert!(has(kind, cue), "{kind:?} {cue:?}");
    }
    for job in haiku_content::Profession::ALL {
      assert!(has(MobKind::Villager, MobCue::Work(job)), "{job:?}");
    }
    for pool in &bank.mobs {
      assert!(!pool.clips.is_empty(), "every file is in the folder");
    }
  }

  #[test]
  fn r608_the_creatures_are_as_loud_as_the_table_has_them() {
    let bank = real_bank();
    let wanted = [
      (MobKind::Zombie, MobCue::Ambient, 1.0),
      (MobKind::Zombie, MobCue::Step, 0.15),
      (MobKind::Zombie, MobCue::Infect, 2.0),
      (MobKind::ZombieVillager, MobCue::Cure, 1.0),
      (MobKind::Skeleton, MobCue::Shoot, 1.0),
      (MobKind::Wolf, MobCue::Growl, 0.4),
      (MobKind::Cat, MobCue::Purr, 1.0),
      (MobKind::Cow, MobCue::Hurt, 0.4),
      (MobKind::Mooshroom, MobCue::Hurt, 0.4),
      (MobKind::Fox, MobCue::Ambient, 1.0),
      // The table has a formula for the hoofs of a horse and no number.
      (MobKind::Horse, MobCue::Step, 0.15),
      (MobKind::IronGolem, MobCue::Step, 1.0),
    ];
    for (kind, cue, volume) in wanted {
      let found = pool(&bank, kind, cue).expect("the table has it").volume;
      assert_eq!(found, volume, "{kind:?} {cue:?}");
    }
  }

  #[test]
  fn r609_every_creature_has_a_voice_to_try_its_slider_with() {
    let bank = real_bank();
    for kind in MobKind::ALL {
      let (gain, samples) = bank.mob_trial(kind).expect("a voice");
      assert!(gain > 0.0 && !samples.is_empty(), "{kind:?}");
    }
    let folder = |kind: MobKind, cue: MobCue| {
      let clip = &pool(&bank, kind, cue).expect("a pool").clips[0];
      let folder = clip.path.parent().and_then(Path::file_name);
      folder.expect("a folder").to_string_lossy().into_owned()
    };
    assert_eq!(folder(MobKind::Zombie, MobCue::Ambient), "zombie");
    assert_eq!(folder(MobKind::Creeper, MobCue::Hurt), "creeper");
    assert_eq!(folder(MobKind::Mooshroom, MobCue::Ambient), "cow");
    assert!(pool(&bank, MobKind::Creeper, MobCue::Ambient).is_none());
    let stone = (BlockSound::Stone, BlockAction::Place);
    assert!(bank.block_trial(stone.0, stone.1).is_some());
    for sound in [Sound::Bell, Sound::Eat, Sound::Rocket] {
      assert!(bank.sound_trial(sound).is_some(), "{sound:?}");
    }
  }

  #[test]
  fn r608_a_young_one_is_heard_with_its_own_clips_or_higher() {
    let bank = real_bank();
    for kind in [MobKind::Pig, MobKind::Zombie] {
      bank.ready_mob(kind, true);
    }
    settle(&bank);
    let place = VoicePlace::Own(0.0);
    let pitch = |kind, cue| {
      let sound = MobSound {
        pitch: 0.95,
        ..sound_of(kind, true, cue, 1)
      };
      bank.mob_call(&sound, place).expect("it was readied").pitch
    };
    assert_eq!(pitch(MobKind::Pig, MobCue::Death), 0.95);
    assert_eq!(pitch(MobKind::Zombie, MobCue::Death), 0.95 * 1.4);
    let own = bank.cues[&(MobKind::Pig, true, MobCue::Death)];
    assert_eq!(tail(&bank.mobs[own].clips[0]), "baby_pig/death.ogg");
  }

  #[test]
  fn r608_a_creature_is_readied_once_and_without_the_work_of_villagers() {
    let bank = real_bank();
    let asked = || bank.decoded.borrow().len();
    let call = |cue| {
      let sound = sound_of(MobKind::Villager, false, cue, 1);
      bank.mob_call(&sound, VoicePlace::Own(0.0)).is_some()
    };
    // Nobody waits for a clip that is not there yet.
    assert!(!call(MobCue::Hurt));
    bank.ready_mob(MobKind::Villager, false);
    let count = asked();
    bank.ready_mob(MobKind::Villager, false);
    assert_eq!(asked(), count);
    settle(&bank);
    assert!(call(MobCue::Hurt) && call(MobCue::No));
    // The first work of a profession asks for its clips.
    let work = MobCue::Work(haiku_content::Profession::Cleric);
    assert!(!call(work));
    settle(&bank);
    assert!(call(work));
  }

  #[test]
  fn r608_no_voice_repeats_in_a_row_however_many_creatures_there_are() {
    let bank = real_bank();
    // The table lists one clip of the witch and both cracks of the golem
    // twice, and has a weight of 3 for one of the two of a chick.
    for (kind, young, cue) in [
      (MobKind::Zombie, false, MobCue::Ambient),
      (MobKind::Witch, false, MobCue::Ambient),
      (MobKind::IronGolem, false, MobCue::Damage),
      (MobKind::Chicken, true, MobCue::Ambient),
    ] {
      bank.ready_mob(kind, young);
      settle(&bank);
      let mut last: Option<Arc<[f32]>> = None;
      for pick in 0..200 {
        let voice = sound_of(kind, young, cue, pick);
        let call = bank.mob_call(&voice, VoicePlace::Own(0.0));
        let samples = call.expect("it was readied").samples;
        let same = last.is_some_and(|last| Arc::ptr_eq(&last, &samples));
        assert!(!same, "{kind:?} {cue:?}: pick {pick} repeats");
        last = Some(samples);
      }
    }
  }

  #[test]
  fn r608_a_pool_of_a_single_file_plays_it_each_time() {
    let bank = real_bank();
    bank.ready(Sound::Totem);
    settle(&bank);
    let clip = bank.sound_clips(Sound::Totem)[0].clone();
    let twice = [clip.clone(), clip];
    for pick in 0..10 {
      assert!(bank.clip_of(&twice, 0, pick).is_some(), "pick {pick}");
    }
  }

  #[test]
  fn r608_who_has_no_step_of_its_own_steps_with_the_block() {
    let bank = real_bank();
    let step = |kind, young, under| {
      let sound = sound_of(kind, young, MobCue::Step, 1);
      bank.step_sound(sound, under).map(|own| own.cue)
    };
    let (sand, wood) = (BlockSound::Sand, BlockSound::Wood);
    assert_eq!(step(MobKind::Zombie, false, sand), Some(MobCue::Step));
    assert_eq!(step(MobKind::Camel, false, sand), Some(MobCue::StepSand));
    assert_eq!(step(MobKind::Horse, true, wood), Some(MobCue::StepWood));
    assert_eq!(step(MobKind::Rabbit, false, wood), Some(MobCue::Step));
    for kind in [MobKind::Villager, MobKind::Witch, MobKind::Cat] {
      assert_eq!(step(kind, false, wood), None, "{kind:?}");
    }
    assert_eq!(step(MobKind::Fox, true, sand), None);
  }

  #[test]
  fn r608_a_block_group_is_readied_as_a_whole_and_once() {
    let bank = real_bank();
    let stone = BlockSound::Stone;
    assert!(bank.render_block(stone, BlockAction::Hit, 0).is_none());
    bank.ready_block(stone);
    let asked = bank.decoded.borrow().len();
    bank.ready_block(stone);
    bank.ready_block(BlockSound::Empty);
    assert_eq!(bank.decoded.borrow().len(), asked);
    settle(&bank);
    for action in BlockAction::ALL {
      assert!(bank.render_block(stone, action, 1).is_some(), "{action:?}");
    }
  }

  #[test]
  fn r603_the_light_the_doors_and_the_sails_carry_through_the_ship() {
    // From the loom the second branch of the light is 9.1 blocks away at
    // its second click, 16.8 at its third and 24.7 at its fourth; the
    // nearest iron door is 15.5 away and the nearest mast 19.4.
    let bank = real_bank();
    let carries = [
      (Sound::VeinClick, 24.0),
      (Sound::IronDoor, 43.2),
      (Sound::SailFalls, 48.0),
    ];
    for (sound, blocks) in carries {
      for clip in bank.sound_clips(sound) {
        let range = clip.range(sound.volume());
        assert!((range - blocks).abs() < 1e-3, "{sound:?}: {range}");
        assert_eq!(clip.gain(sound.volume()), 1.0, "{sound:?}");
      }
    }
  }

  #[test]
  fn r632_the_stone_and_the_bell_of_a_gate_are_equally_soft() {
    let bank = real_bank();
    for (sound, folder) in [
      (Sound::GateMoves, "grindstone/grindstone"),
      (Sound::GateNote, "note/bell.ogg"),
    ] {
      let clips = bank.sound_clips(sound);
      assert!(!clips.is_empty(), "{sound:?}");
      for clip in clips {
        assert!(tail(clip).starts_with(folder), "{sound:?}");
        assert_eq!(clip.gain(sound.volume()), 0.5, "{sound:?}");
        assert_eq!(clip.range(sound.volume()), 16.0, "{sound:?}");
      }
    }
  }

  #[test]
  fn r650_a_shield_has_five_clips_of_a_block_and_the_one_of_a_break() {
    let bank = real_bank();
    let block = bank.sound_clips(Sound::ShieldBlock);
    let names: Vec<String> = block.iter().map(tail).collect();
    let want: Vec<String> =
      (1..=5).map(|n| format!("shield/block{n}.ogg")).collect();
    assert_eq!(names, want);
    let broken = bank.sound_clips(Sound::ShieldBreak);
    assert_eq!(broken.len(), 1);
    assert_eq!(tail(&broken[0]), "random/break.ogg");
    for sound in [Sound::ShieldBlock, Sound::ShieldBreak] {
      for clip in bank.sound_clips(sound) {
        assert_eq!(clip.gain(sound.volume()), 1.0, "{sound:?}");
        assert_eq!(clip.range(sound.volume()), 16.0, "{sound:?}");
      }
    }
  }

  #[test]
  fn r671_the_sweep_of_a_sword_has_seven_clips() {
    let bank = real_bank();
    let clips = bank.sound_clips(Sound::Sweep);
    assert_eq!(clips.len(), 7);
    assert_eq!(tail(&clips[0]), "attack/sweep1.ogg");
  }

  #[test]
  fn r679_the_sounds_of_sculk_have_their_clips_and_their_reach() {
    let bank = real_bank();
    let bloom = bank.sound_clips(Sound::SculkBloom);
    assert_eq!(bloom.len(), 13);
    assert_eq!(tail(&bloom[0]), "soulspeed/soulspeed1.ogg");
    for clip in bloom {
      assert_eq!(clip.gain(Sound::SculkBloom.volume()), 0.5);
      assert_eq!(clip.range(Sound::SculkBloom.volume()), 12.0);
    }
    let spread = bank.sound_clips(Sound::SculkSpread);
    assert_eq!(spread.len(), 5);
    assert_eq!(tail(&spread[0]), "sculk/spread1.ogg");
  }

  #[test]
  fn r692_the_portal_and_the_signs_have_their_clips() {
    let bank = real_bank();
    for (sound, file) in [
      (Sound::EyeSet, "end_portal/eyeplace1.ogg"),
      (Sound::PortalOpens, "end_portal/endportal.ogg"),
      (Sound::DyeUsed, "dye/dye.ogg"),
      (Sound::InkUsed, "ink_sac/ink_sac1.ogg"),
      (Sound::WaxOn, "honeycomb/wax_on1.ogg"),
      (Sound::SignLocked, "sign/waxed_interact_fail1.ogg"),
    ] {
      let clips = bank.sound_clips(sound);
      assert_eq!(tail(&clips[0]), file, "{sound:?}");
    }
  }

  #[test]
  fn r691_the_knock_of_an_arrow_has_four_clips_and_carries_16_blocks() {
    let bank = real_bank();
    let clips = bank.sound_clips(Sound::ArrowHit);
    let names: Vec<String> = clips.iter().map(tail).collect();
    let want: Vec<String> =
      (1..=4).map(|n| format!("random/bowhit{n}.ogg")).collect();
    assert_eq!(names, want);
    for clip in clips {
      assert_eq!(clip.gain(Sound::ArrowHit.volume()), 1.0);
      assert_eq!(clip.range(Sound::ArrowHit.volume()), 16.0);
    }
  }

  #[test]
  fn r652_the_choosing_of_a_pattern_has_five_clips() {
    let bank = real_bank();
    let clips = bank.sound_clips(Sound::WeavePick);
    let names: Vec<String> = clips.iter().map(tail).collect();
    let want: Vec<String> =
      (1..=5).map(|n| format!("loom/select_pattern{n}.ogg")).collect();
    assert_eq!(names, want);
  }

  #[test]
  fn r560_a_breaking_item_has_the_one_break_clip() {
    let bank = real_bank();
    let clips = bank.sound_clips(Sound::ItemBreak);
    assert_eq!(clips.len(), 1);
    assert_eq!(tail(&clips[0]), "random/break.ogg");
  }

  #[test]
  fn r524_block_volumes_are_those_the_table_lists_for_blocks() {
    // For every group with events of its own, the table's volume in the
    // BLOCKS category is (V + 1) / 2 for a break and a place, and
    // (V + 1) / 8 for a hit, with the group's own V.
    let table = real_table();
    let mut checked = 0;
    for group in BlockSound::ALL {
      for (action, stem) in [
        (BlockAction::Break, "break"),
        (BlockAction::Place, "place"),
        (BlockAction::Hit, "hit"),
      ] {
        let name = format!("block.{}.{stem}", block_name(group));
        if table.get(&name).is_none() {
          continue;
        }
        let listed = table_volumes(&table, &name, "BLOCKS");
        if listed.is_empty() {
          continue;
        }
        let ours = f64::from(action.volume(group.volume()));
        let near = listed.iter().any(|v| (v - ours).abs() < 1e-6);
        // The one event where the table and the spec's rule differ: the
        // table lists 1.0 for placing an anvil, and (0.3 + 1) / 2 is
        // 0.65. The rule is kept, and the difference is put to the owner.
        if name == "block.anvil.place" {
          assert_eq!(listed, [1.0], "the table changed: look again");
          assert!((ours - 0.65).abs() < 1e-6);
          continue;
        }
        assert!(near, "{name}: {ours} is not in {listed:?}");
        checked += 1;
      }
    }
    assert!(checked > 200, "only {checked} events were compared");
  }

  #[test]
  fn r524_every_block_group_has_its_three_sounds_but_the_silent_one() {
    let bank = real_bank();
    for group in BlockSound::ALL {
      for action in BlockAction::ALL {
        let clips = bank.block_clips(group, action);
        let silent = group == BlockSound::Empty;
        assert_eq!(clips.is_empty(), silent, "{group:?} {action:?}");
        for clip in clips {
          assert!(clip.volume > 0.0 && clip.volume <= 1.3, "{clip:?}");
          assert!(clip.attenuation >= 1.0, "{clip:?}");
        }
      }
    }
    assert!(bank
      .render_block(BlockSound::Empty, BlockAction::Break, 1)
      .is_none());
  }

  #[test]
  fn r524_a_group_plays_the_clips_of_its_own_events() {
    let bank = real_bank();
    use BlockAction::{Break, Hit, Place};
    assert_eq!(first(&bank, BlockSound::Stone, Break), "dig/stone1.ogg");
    assert_eq!(first(&bank, BlockSound::Stone, Place), "dig/stone1.ogg");
    assert_eq!(first(&bank, BlockSound::Stone, Hit), "step/stone1.ogg");
    assert_eq!(first(&bank, BlockSound::Wood, Break), "dig/wood1.ogg");
    assert_eq!(first(&bank, BlockSound::Wool, Break), "dig/cloth1.ogg");
    let deep = BlockSound::Deepslate;
    assert_eq!(first(&bank, deep, Break), "deepslate/break1.ogg");
    assert_eq!(first(&bank, deep, Place), "deepslate/place1.ogg");
    assert_eq!(first(&bank, deep, Hit), "deepslate/step1.ogg");
    let glass = BlockSound::Glass;
    assert_eq!(first(&bank, glass, Break), "random/glass1.ogg");
    // Groups whose events the table names with `_block`.
    let honey = BlockSound::Honey;
    assert_eq!(first(&bank, honey, Break), "honeyblock/break1.ogg");
    let amethyst = BlockSound::Amethyst;
    assert_eq!(first(&bank, amethyst, Break), "amethyst/break1.ogg");
  }

  #[test]
  fn r524_a_group_without_an_event_takes_its_classic_material() {
    // The table has no event named for glow lichen, and only a place
    // event for the lily pad: both are of the grass family.
    let table = real_table();
    assert!(table.get("block.glow_lichen.break").is_none());
    assert!(table.get("block.lily_pad.break").is_none());
    assert!(table.get("block.lily_pad.place").is_some());
    let bank = real_bank();
    let grass = first(&bank, BlockSound::Grass, BlockAction::Break);
    let lichen = BlockSound::GlowLichen;
    assert_eq!(first(&bank, lichen, BlockAction::Break), grass);
    let pad = BlockSound::LilyPad;
    assert_eq!(first(&bank, pad, BlockAction::Break), grass);
    assert_ne!(first(&bank, pad, BlockAction::Place), grass);
  }

  #[test]
  fn r523_no_clip_repeats_in_a_row_and_each_decodes() {
    let bank = real_bank();
    bank.ready(Sound::Hurt);
    settle(&bank);
    let mut last: Option<PathBuf> = None;
    for pick in 0..40 {
      let (clip, samples) =
        bank.render(Sound::Hurt, pick).expect("it was readied");
      assert!(!samples.is_empty(), "pick {pick} decodes");
      assert_ne!(Some(&clip.path), last.as_ref(), "pick {pick} repeats");
      last = Some(clip.path);
    }
  }

  #[test]
  fn r523_a_block_clip_plays_at_the_pitch_of_its_action() {
    // A break plays at 0.8 of the clip's speed, so it lasts 1 / 0.8 of
    // the clip.
    let bank = real_bank();
    let stone = BlockSound::Stone;
    bank.ready_block(stone);
    settle(&bank);
    let (clip, samples, pitch) = bank
      .render_block(stone, BlockAction::Break, 1)
      .expect("stone breaks with a sound");
    assert_eq!(pitch, 0.8);
    let plain = decode_clip(&clip.path).expect("the clip decodes").len();
    let want = (plain as f64 / 0.8).ceil() as usize;
    let got = one_ear(&samples, pitch).len();
    assert!(got.abs_diff(want) <= 1, "{got} samples, not {want}");
  }

  #[test]
  fn r580_the_totem_has_its_one_clip_which_decodes() {
    let bank = real_bank();
    let clips = bank.sound_clips(Sound::Totem);
    assert_eq!(clips.len(), 1);
    assert_eq!(tail(&clips[0]), "totem/use_totem.ogg");
    bank.ready(Sound::Totem);
    settle(&bank);
    let (_, samples) =
      bank.render(Sound::Totem, 0).expect("it was readied");
    let again = bank.render_file(&clips[0].path);
    assert_eq!(again, Ok(samples), "a file by its path is the same clip");
  }

  #[test]
  fn r580_a_file_that_is_missing_or_no_clip_is_an_error_and_no_panic() {
    let bank = real_bank();
    let missing = Path::new("no/such/clip.ogg");
    match bank.ready_file(missing) {
      Err(AudioError::Clip { path, .. }) => assert_eq!(path, missing),
      other => panic!("a missing file must fail, got {other:?}"),
    }
    // A tick never decodes one, so there it is an error too (R608).
    let file = &bank.sound_clips(Sound::Totem)[0].path;
    match bank.render_file(file) {
      Err(AudioError::Clip { reason, .. }) => {
        assert_eq!(reason, "it was not decoded ahead");
      }
      other => panic!("nobody readied it, got {other:?}"),
    }
    // The table itself is a file that is no clip.
    let table = sound_folder().join(TABLE_FILE);
    let result = bank.ready_file(&table);
    assert!(matches!(result, Err(AudioError::Clip { .. })));
  }

  #[test]
  fn r580_the_clips_of_the_packs_are_bounded_together() {
    let bank = real_bank();
    let file = &bank.sound_clips(Sound::Totem)[0].path;
    bank.pack_samples.set(PACK_SAMPLES);
    match bank.ready_file(file) {
      Err(AudioError::Clip { path, reason }) => {
        assert_eq!(&path, file);
        assert!(reason.contains("more than 20 minutes"), "{reason}");
      }
      other => panic!("there is no room left, got {other:?}"),
    }
    bank.pack_samples.set(0);
    assert_eq!(bank.ready_file(file), Ok(()));
    let held = bank.pack_samples.get();
    assert!(held > 0);
    assert_eq!(bank.ready_file(file), Ok(()));
    assert_eq!(bank.pack_samples.get(), held, "a file counts once");
  }

  #[test]
  fn r612_each_part_has_the_clips_of_its_two_events() {
    let bank = real_bank();
    let table = real_table();
    for part in MovingPart::ALL {
      for on in [false, true] {
        let event = part.event(on);
        let clips = bank.part_clips(part, on);
        assert!(!clips.is_empty(), "{event}");
        for clip in clips {
          let reach = clip.range(part.volume());
          assert!(reach <= MovingPart::REACH, "{event}: {reach}");
        }
        // The table lists one volume for each, and none for the plain
        // copper chest.
        let listed = table_volumes(&table, &event, "BLOCKS");
        let bare = part == MovingPart::CopperChest;
        assert_eq!(listed.is_empty(), bare, "{event}");
        let ours = f64::from(part.volume());
        let same = listed.iter().all(|v| (v - ours).abs() < 1e-6);
        assert!(same, "{event}: {ours} is not {listed:?}");
      }
    }
  }

  #[test]
  fn r612_a_part_opens_and_shuts_with_clips_of_its_own() {
    let bank = real_bank();
    let file = |part, on| tail(&bank.part_clips(part, on)[0]);
    let door = MovingPart::WoodDoor;
    assert_eq!(file(door, true), "wooden_door/open1.ogg");
    assert_eq!(file(door, false), "wooden_door/close1.ogg");
    let chest = MovingPart::Chest;
    assert_eq!(file(chest, true), "chest/open.ogg");
    assert_eq!(file(chest, false), "chest/close1.ogg");
    assert_eq!(file(MovingPart::Lever, true), "random/click.ogg");
    let gate = MovingPart::WoodGate;
    assert_eq!(file(gate, true), "fence_gate/open1.ogg");
    // What plays is of that pool, and it decodes.
    for part in [door, chest, gate, MovingPart::Lever] {
      bank.ready_part(part);
      settle(&bank);
      for on in [false, true] {
        let played = bank.render_part(part, on, 7);
        let (clip, samples) = played.expect("it was readied");
        assert!(bank.part_clips(part, on).contains(&clip), "{part:?}");
        assert!(!samples.is_empty(), "{}", clip.path.display());
      }
    }
  }

  #[test]
  fn r647_who_never_enters_the_end_has_decoded_nothing_of_the_fight() {
    let bank = real_bank();
    bank.ready_start();
    let asked = |clip: &SoundClip| {
      bank.decoded.borrow().contains_key(&clip.path)
    };
    // The beat of her wings and that of her heart are heard aboard an End
    // ship too, and the clock of a crystal has the bell of a wing gate, so
    // they are there from the start.
    let (mut spared, mut shared) = (0, Vec::new());
    // The gates before the challenge rooms have a test of their own (R695).
    let others = || Sound::ALL.into_iter().filter(|s| !s.is_of_tally());
    for sound in others() {
      let clips = bank.sound_clips(sound);
      if !sound.is_of_fight() {
        assert!(clips.iter().all(asked), "{sound:?}");
      } else if clips.iter().any(asked) {
        shared.push(sound);
      } else {
        spared += clips.len();
      }
    }
    let there =
      [Sound::DragonFlap, Sound::DragonHeart, Sound::CrystalTick];
    assert_eq!(shared, there);
    assert_eq!(spared, 42, "the files of the other 15");
    let before = bank.decoded.borrow().len();
    for _ in 0..2 {
      bank.ready_fight();
      assert_eq!(bank.decoded.borrow().len(), before + spared);
    }
    for sound in others() {
      assert!(bank.sound_clips(sound).iter().all(asked), "{sound:?}");
    }
    // No track is ever among the clips.
    for clip in bank.tracks.iter().flatten() {
      assert!(!asked(clip), "{}", clip.path.display());
    }
  }

  #[test]
  fn r695_the_sounds_of_the_gates_are_decoded_at_the_first_stronghold() {
    let bank = real_bank();
    bank.ready_start();
    let asked = |clip: &SoundClip| {
      bank.decoded.borrow().contains_key(&clip.path)
    };
    let tallies = || Sound::ALL.into_iter().filter(|s| s.is_of_tally());
    // What opens and shuts has these clips too, and a mooring that parts.
    let there: Vec<Sound> = tallies()
      .filter(|sound| bank.sound_clips(*sound).iter().all(asked))
      .collect();
    let want = [
      Sound::DoorOpens,
      Sound::DoorShuts,
      Sound::TrapdoorOpens,
      Sound::TrapdoorShuts,
      Sound::GateFlies,
      Sound::ChainMoves,
      Sound::DrawbarSlides,
      Sound::IronDoorShuts,
    ];
    assert_eq!(there, want);
    // The table lists some files more than once.
    let spared: BTreeSet<PathBuf> = tallies()
      .flat_map(|sound| bank.sound_clips(sound))
      .filter(|clip| !asked(clip))
      .map(|clip| clip.path.clone())
      .collect();
    assert_eq!(spared.len(), 36, "the files of the other 17");
    let before = bank.decoded.borrow().len();
    for _ in 0..2 {
      bank.ready_tallies();
      assert_eq!(bank.decoded.borrow().len(), before + spared.len());
    }
    assert!(tallies().all(|s| bank.sound_clips(s).iter().all(asked)));
  }

  #[test]
  fn r695_a_voice_is_as_loud_as_its_play_and_carries_as_its_sound() {
    let bank = real_bank();
    let (chime, bell) = (Sound::RitualChime, Sound::GateNote);
    for sound in [chime, bell] {
      bank.ready(sound);
    }
    settle(&bank);
    let heard = |sound, level| {
      let place = VoicePlace::At(Vec3::new(1.0, 2.0, 3.0));
      let call = bank.sound_call(sound, 0, 0.749, level, place);
      let call = call.expect("it was readied");
      assert_eq!((call.pitch, call.own), (0.749, false));
      assert_eq!(call.place, place);
      (call.gain, call.range)
    };
    // The third note of gate 4, and that of gate 5 (design, 6).
    assert_eq!(heard(chime, 0.45), (0.45, 48.0));
    assert_eq!(heard(bell, 0.5), (0.5, 16.0));
    // At the volume of the sound itself it is what `play_sound_at` plays.
    assert_eq!(heard(chime, chime.volume()), (1.0, 48.0));
    assert_eq!(heard(bell, bell.volume()), (0.5, 16.0));
    assert_eq!(heard(bell, 0.0), (0.0, 16.0));
  }

  #[test]
  fn r695_the_tune_carries_from_the_hall_door_to_the_first_gate() {
    let bank = real_bank();
    for sound in Sound::ALL.into_iter().filter(|s| s.is_of_tally()) {
      let clips = bank.sound_clips(sound);
      assert!(!clips.is_empty(), "{sound:?}");
      let wanted = match sound {
        Sound::XylophoneNote
        | Sound::CowbellNote
        | Sound::IronNote
        | Sound::HarpNote => 48.0,
        Sound::WheelTurns => 5.0,
        _ => 16.0,
      };
      for clip in clips {
        assert_eq!(clip.range(sound.volume()), wanted, "{sound:?}");
      }
    }
  }

  #[test]
  fn r647_the_sounds_of_the_fight_carry_as_far_as_they_have_to() {
    let bank = real_bank();
    let reach = [
      (Sound::DragonGrowl, 256.0),
      (Sound::DragonFlap, 128.0),
      (Sound::DragonHurt, 128.0),
      (Sound::DragonShoot, 160.0),
      (Sound::DragonRush, 134.4),
      (Sound::DragonHeart, 128.0),
      (Sound::DragonEnds, 112.0),
      (Sound::GlassyRing, 128.0),
      (Sound::HeartStruck, 16.0),
      (Sound::CrystalLament, 134.4),
      (Sound::CrystalLands, 160.0),
      (Sound::CrystalDread, 192.0),
      (Sound::CrystalTick, 192.0),
      (Sound::CrystalCharge, 128.0),
      (Sound::GreatBlast, 192.0),
      (Sound::StoneBreaks, 96.0),
      (Sound::EndermanScreams, 64.0),
      (Sound::WellBursts, 128.0),
    ];
    for (sound, blocks) in reach {
      let clips = bank.sound_clips(sound);
      assert!(!clips.is_empty(), "{sound:?}");
      for clip in clips {
        let range = clip.range(sound.volume());
        assert!((range - blocks).abs() < 1e-3, "{sound:?}: {range}");
      }
    }
  }

  #[test]
  fn r647_each_track_has_the_file_of_its_event() {
    let bank = real_bank();
    let pieces = bank.track_pieces();
    let piece = |track: MusicTrack| {
      let piece = pieces[track.index()].as_ref().expect("it is there");
      assert_eq!(piece.volume(), 1.0, "{track:?}");
      piece
    };
    for track in [MusicTrack::Fight, MusicTrack::Anger] {
      match piece(track) {
        MusicPiece::Listed(clip) => {
          assert!(clip.path.is_file(), "{track:?}");
          assert_eq!(tail(clip), "end/boss.ogg");
        }
        MusicPiece::Own { name, .. } => panic!("{track:?} is {name}"),
      }
    }
    // R705: what is heard after her end is a piece of the game's own.
    assert_eq!(piece(MusicTrack::Fall).name(), "clair_de_lune.ogg");
  }

  #[test]
  fn r524_a_folder_without_the_table_is_an_error_that_names_it() {
    let missing = Path::new("no/such/sound/folder");
    match SoundBank::open(missing) {
      Err(AudioError::SoundBank { path, reason }) => {
        assert!(path.ends_with(TABLE_FILE), "{}", path.display());
        assert!(reason.contains("no sound table"), "{reason}");
      }
      Err(e) => panic!("the wrong error: {e}"),
      Ok(_) => panic!("a missing folder must not open"),
    }
  }

  #[test]
  fn r608_a_listed_clip_that_is_not_in_the_folder_is_left_out() {
    let dir = std::env::temp_dir()
      .join(format!("haiku_bank_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch dir");
    let table: Value = serde_json::from_str(
      r#"{"a.b": {"files": [{"path": "sounds/x/gone.ogg", "volume": 1.0,
          "attenuation_distance": 16, "weight": 1}]},
          "loop.one": {"files": [{"event": "loop.two"}]},
          "loop.two": {"files": [{"event": "loop.one"}]}}"#,
    )
    .expect("the test table is JSON");
    let gone = event_clips(&dir, &table, "a.b", EVENT_DEPTH)
      .expect("the entry is in order");
    let here = SoundClip {
      path: sound_folder().join("random/pop.ogg"),
      ..gone[0].clone()
    };
    // It is named once, however often the table lists it.
    let mut pools = [gone.clone(), vec![here.clone(), gone[0].clone()]];
    let missing = leave_out_missing(&mut pools);
    assert_eq!(missing, BTreeSet::from([dir.join("x/gone.ogg")]));
    assert_eq!(pools, [Vec::new(), vec![here]]);
    // An event the table does not hold has no clips, and events that
    // name each other in a ring are an error, not a hang.
    let none = event_clips(&dir, &table, "not.there", EVENT_DEPTH);
    assert_eq!(none, Ok(Vec::new()));
    assert!(event_clips(&dir, &table, "loop.one", EVENT_DEPTH).is_err());
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
