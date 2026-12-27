//! SoundBank: the effect clips of the sound folder (architecture R523
//! and R524).
//!
//! The footsteps stay with `StepPack`. The bank holds every other sound
//! the game plays: the break, place, and hit sound of each block group,
//! and the sounds of `Sound`. Which clip files a sound has, and the
//! volume and range of each file, come from the owner's sound table in
//! the sound folder (`sound_volumes.json`), by the name of the sound's
//! event. A clip is decoded the first time it plays, since the folder
//! holds far more clips than a run uses.
//!
//! Nothing is skipped silently. A table that cannot be read, an event
//! the table does not hold, and a clip file that is not in the folder
//! are errors from `open`. A clip that cannot be decoded when it is
//! first played is a panic that names the file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::audio_error::AudioError;
use crate::block_action::BlockAction;
use crate::block_sound::BlockSound;
use crate::sound::Sound;
use crate::sound_clip::SoundClip;
use crate::step_pack::{at_pitch, clip_index, decode_clip};
use crate::step_set::StepSet;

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

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The effect clips of the sound folder: the clips of each sound, and
/// the clips decoded so far (R523, R524).
pub struct SoundBank {
  /// The clips of each `Sound`, by `Sound::index`, in table order.
  sounds: Vec<Vec<SoundClip>>,
  /// The clips of each block group and action, at
  /// `group.index() * BlockAction::COUNT + action.index()`, in table
  /// order. The pools of the silent group are empty.
  blocks: Vec<Vec<SoundClip>>,
  /// The decoded clips, by file. Each is mono at `SAMPLE_RATE_HZ`.
  decoded: RefCell<HashMap<PathBuf, Vec<f32>>>,
  /// The clip index each pool played last: the pools of `sounds`, then
  /// those of `blocks`. `None` before the pool's first play.
  last: RefCell<Vec<Option<usize>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SoundBank {
  /// Reads the sound table of `folder` and finds the clips of every
  /// sound. No clip is decoded yet.
  ///
  /// # Errors
  ///
  /// `AudioError::SoundBank` when the table cannot be read, a sound or a
  /// block group has no event with clips in it, or a clip file of such
  /// an event is not in the folder.
  pub fn open(folder: &Path) -> Result<SoundBank, AudioError> {
    let table = read_table(folder)?;
    let mut sounds = Vec::with_capacity(Sound::COUNT);
    for sound in Sound::ALL {
      let clips = event_clips(folder, &table, sound.event(), EVENT_DEPTH)?;
      if clips.is_empty() {
        let reason = format!("no clip for the event {}", sound.event());
        return Err(bank_error(folder, reason));
      }
      sounds.push(clips);
    }
    let mut blocks =
      Vec::with_capacity(BlockSound::COUNT * BlockAction::COUNT);
    for group in BlockSound::ALL {
      for action in BlockAction::ALL {
        blocks.push(block_clips(folder, &table, group, action)?);
      }
    }
    let pools = sounds.len() + blocks.len();
    Ok(SoundBank {
      sounds,
      blocks,
      decoded: RefCell::new(HashMap::new()),
      last: RefCell::new(vec![None; pools]),
    })
  }

  /// The clip that `sound` plays as its `pick`-th play, with its samples,
  /// mono at `SAMPLE_RATE_HZ`. No clip plays twice in a row from a pool
  /// of more than one.
  ///
  /// # Panics
  ///
  /// When the picked clip file cannot be decoded.
  pub fn render(&self, sound: Sound, pick: u64) -> (SoundClip, Vec<f32>) {
    let slot = sound.index();
    self.clip_of(&self.sounds[slot], slot, pick)
  }

  /// The clip that `action` on a block of `group` plays as its `pick`-th
  /// play, with its samples at the pitch of the action and the group, or
  /// `None` for the silent group.
  ///
  /// # Panics
  ///
  /// When the picked clip file cannot be decoded.
  pub fn render_block(
    &self,
    group: BlockSound,
    action: BlockAction,
    pick: u64,
  ) -> Option<(SoundClip, Vec<f32>)> {
    let pool = group.index() * BlockAction::COUNT + action.index();
    let clips = &self.blocks[pool];
    if clips.is_empty() {
      return None;
    }
    let (clip, samples) =
      self.clip_of(clips, self.sounds.len() + pool, pick);
    let pitched = at_pitch(&samples, action.pitch() * group.pitch());
    Some((clip, pitched))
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

  /// The clip of `clips` that the `pick`-th play of the pool in `slot`
  /// takes, with its decoded samples. The pick is kept as the pool's
  /// last clip.
  fn clip_of(
    &self,
    clips: &[SoundClip],
    slot: usize,
    pick: u64,
  ) -> (SoundClip, Vec<f32>) {
    let mut last = self.last.borrow_mut();
    let index = clip_index(pick, clips.len(), last[slot]);
    last[slot] = Some(index);
    let clip = clips[index].clone();
    let mut decoded = self.decoded.borrow_mut();
    if let Some(samples) = decoded.get(&clip.path) {
      return (clip, samples.clone());
    }
    let samples = decode_clip(&clip.path).unwrap_or_else(|e| panic!("{e}"));
    decoded.insert(clip.path.clone(), samples.clone());
    (clip, samples)
  }
}

/// The events of the sound table of `folder`, by name.
///
/// # Errors
///
/// `AudioError::SoundBank` when the table file cannot be read, is not
/// JSON, or has no `events` object.
fn read_table(folder: &Path) -> Result<Value, AudioError> {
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

/// The clips of `action` on a block of `group`: those of the first event
/// of `block_events` that the table holds. The silent group has none.
///
/// # Errors
///
/// `AudioError::SoundBank` when none of the events is in the table, or a
/// clip file of the event is not in the folder.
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
fn snake_case(name: &str) -> String {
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
    StepSet::Grass => "grass",
    StepSet::Gravel => "gravel",
    StepSet::Sand => "sand",
    StepSet::Snow => "snow",
    StepSet::Soft => "wool",
  }
}

/// The clips of the event `name` of `table`, in table order, each as
/// many times as its weight. An event that the table does not hold has
/// none. An entry that names another event gives that event's clips,
/// through at most `depth` events.
///
/// # Errors
///
/// `AudioError::SoundBank` when an entry is not as the table's format
/// has it, or a clip file is not in `folder`.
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
    let path = folder.join(under);
    if !path.is_file() {
      return Err(bank_error(&path, format!("no clip file for {name}")));
    }
    let number = |key: &str| {
      file
        .get(key)
        .and_then(Value::as_f64)
        .ok_or_else(|| bad("a file with a number missing"))
    };
    let clip = SoundClip {
      path,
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
  use super::*;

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
    // volume spec gives 1.0 as the working value for them, and for a
    // breaking item (R560). The wind of a glide has a play site whose
    // volume is a formula (R558).
    let table = real_table();
    for sound in Sound::ALL {
      let plays = table[sound.event()]["plays"].as_array().expect("plays");
      let listed: Vec<f64> =
        plays.iter().filter_map(|p| p["volume"].as_f64()).collect();
      let ours = f64::from(sound.volume());
      if listed.is_empty() {
        let free = [Sound::Eat, Sound::Drink, Sound::Wind, Sound::ItemBreak];
        assert!(free.contains(&sound), "{sound:?}");
        assert_eq!(ours, 1.0, "{sound:?}");
      } else {
        let near = listed.iter().any(|v| (v - ours).abs() < 1e-6);
        assert!(near, "{sound:?}: {ours} is not in {listed:?}");
      }
    }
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
    let mut last: Option<PathBuf> = None;
    for pick in 0..40 {
      let (clip, samples) = bank.render(Sound::Hurt, pick);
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
    let (clip, pitched) = bank
      .render_block(stone, BlockAction::Break, 1)
      .expect("stone breaks with a sound");
    let plain = decode_clip(&clip.path).expect("the clip decodes").len();
    let want = (plain as f64 / 0.8).ceil() as usize;
    let got = pitched.len();
    assert!(got.abs_diff(want) <= 1, "{got} samples, not {want}");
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
  fn r524_a_listed_clip_that_is_not_in_the_folder_is_an_error() {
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
    match event_clips(&dir, &table, "a.b", EVENT_DEPTH) {
      Err(AudioError::SoundBank { path, .. }) => {
        assert!(path.ends_with("x/gone.ogg"), "{}", path.display());
      }
      other => panic!("a missing clip must fail, got {other:?}"),
    }
    // An event the table does not hold has no clips, and events that
    // name each other in a ring are an error, not a hang.
    let none = event_clips(&dir, &table, "not.there", EVENT_DEPTH);
    assert_eq!(none, Ok(Vec::new()));
    assert!(event_clips(&dir, &table, "loop.one", EVENT_DEPTH).is_err());
    fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
