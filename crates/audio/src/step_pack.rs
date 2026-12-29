//! StepPack: the footstep clips of the sound folder, decoded when the
//! device opens (architecture R452 and R461).
//!
//! The clips are Ogg Vorbis files named `<folder>_<kind><N>.ogg`. The
//! walk pool of a family holds every walk clip of its folders, and its
//! run pool every run clip (APPROX, `step_set.rs`). Each clip is decoded
//! to mono f32 at `SAMPLE_RATE_HZ`: the channels are averaged, and the
//! rate is converted by linear interpolation (APPROX, our choice).
//!
//! The sound folder is for footsteps only (R461), so the pack holds no
//! other clip. A block break, a block place, and an item pickup play
//! nothing until their clips exist.
//!
//! Nothing is skipped silently. A missing folder, a clip that cannot be
//! read or decoded, and an empty walk pool are errors from `open`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::RefCell;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use rodio::{Decoder, Source};

use crate::audio_error::AudioError;
use crate::footstep::{Footstep, Gait};
use crate::step_set::{walk_kinds, StepSet, RUN_KIND};
use crate::SAMPLE_RATE_HZ;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The splitmix64 increment, the golden-ratio constant (R452).
const SPLITMIX_INCREMENT: u64 = 0x9E37_79B9_7F4A_7C15;

/// The most seconds that one clip lasts. APPROX: our own bound, so that a
/// file of a resource pack cannot take all the memory (R580).
const CLIP_SECONDS: usize = 600;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The decoded footstep clips: a walk pool and a run pool for each
/// family, and the clip each pool played last (R452).
pub struct StepPack {
  /// The clips of each pool, by family index and then gait index. Each
  /// clip is mono at `SAMPLE_RATE_HZ`. A run pool may be empty.
  pools: Vec<[Vec<Arc<[f32]>>; 2]>,
  /// The clip index each pool played last, by family index and then
  /// gait index. `None` before the pool's first step.
  last: RefCell<Vec<[Option<usize>; 2]>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StepPack {
  /// Loads and decodes the footstep clips of every family from `folder`,
  /// which holds the folders that `StepSet::folder` names (R452).
  ///
  /// The folder is the caller's choice, and nothing is read from a fixed
  /// path. Every clip of a walk or run pool is decoded now.
  ///
  /// # Errors
  ///
  /// `AudioError::StepPack` when a folder is missing, a clip file cannot
  /// be read or decoded, or a walk pool holds no clip.
  pub fn open(folder: &Path) -> Result<StepPack, AudioError> {
    let mut pools = Vec::with_capacity(StepSet::COUNT);
    for set in StepSet::ALL {
      let walk = load_pool(folder, set, Gait::Walk)?;
      let run = load_pool(folder, set, Gait::Run)?;
      pools.push([walk, run]);
    }
    Ok(StepPack {
      pools,
      last: RefCell::new(vec![[None, None]; StepSet::COUNT]),
    })
  }

  /// The number of decoded samples held, over every clip of every pool.
  /// Each sample is one f32, four bytes (R452).
  pub fn sample_count(&self) -> usize {
    self
      .pools
      .iter()
      .flat_map(|gaits| gaits.iter())
      .flat_map(|pool| pool.iter())
      .map(|clip| clip.len())
      .sum()
  }

  /// The clip that `step` plays, mono at `SAMPLE_RATE_HZ` (R452), shared
  /// and not copied; the voice that plays it reads it at the step's pitch
  /// (R608). The clip is picked, and the pick is kept as the pool's last
  /// clip.
  pub fn render(&self, step: &Footstep) -> Arc<[f32]> {
    let (gait, index) = self.pick(step);
    let clip = &self.pools[step.family.index()][gait.index()][index];
    Arc::clone(clip)
  }

  /// Picks the pool that `step` plays from, and the clip index in it, and
  /// records the pick as the pool's last clip (R452).
  ///
  /// A run step takes the run pool when its family has run clips, and
  /// the walk pool otherwise (APPROX: the spec gives no sprint sound).
  pub(crate) fn pick(&self, step: &Footstep) -> (Gait, usize) {
    let family = step.family.index();
    let has_run = !self.pools[family][Gait::Run.index()].is_empty();
    let gait = match step.gait {
      Gait::Run if has_run => Gait::Run,
      _ => Gait::Walk,
    };
    let pool = &self.pools[family][gait.index()];
    let mut last = self.last.borrow_mut();
    let slot = &mut last[family][gait.index()];
    let index = clip_index(step.step, pool.len(), *slot);
    *slot = Some(index);
    (gait, index)
  }
}

/// The clips of the pool of `set` for `gait`, each decoded, in pool
/// order (R452).
///
/// The walk pool must hold a clip, so an empty walk pool is an error.
/// The run pool may be empty.
fn load_pool(
  root: &Path,
  set: StepSet,
  gait: Gait,
) -> Result<Vec<Arc<[f32]>>, AudioError> {
  let mut clips = Vec::new();
  let folder = set.folder();
  let kinds: &[&str] = match gait {
    Gait::Walk => walk_kinds(folder),
    Gait::Run => &[RUN_KIND],
  };
  for path in clip_files(&root.join(folder), folder, kinds)? {
    clips.push(Arc::from(decode_clip(&path)?));
  }
  if gait == Gait::Walk && clips.is_empty() {
    let reason = format!("the walk pool of {set:?} is empty");
    return Err(step_error(root, reason));
  }
  Ok(clips)
}

/// The clip files of `dir`, the folder `folder`, that hold a clip of one
/// of `kinds`, in pool order: by kind as listed, then by clip number,
/// then by name (R452).
///
/// A file that names no clip of these kinds is not in the pool, and it is
/// not read.
fn clip_files(
  dir: &Path,
  folder: &str,
  kinds: &[&str],
) -> Result<Vec<PathBuf>, AudioError> {
  if !dir.is_dir() {
    return Err(step_error(dir, "the folder is missing".to_string()));
  }
  let listing = fs::read_dir(dir).map_err(|e| {
    step_error(dir, format!("cannot be listed: {e}"))
  })?;
  let prefix = format!("{folder}_");
  let mut found: Vec<(usize, u64, String, PathBuf)> = Vec::new();
  for entry in listing {
    let entry = entry.map_err(|e| {
      step_error(dir, format!("cannot be listed: {e}"))
    })?;
    let path = entry.path();
    let name = entry.file_name().to_string_lossy().into_owned();
    let Some(rest) = name.strip_prefix(prefix.as_str()) else {
      continue;
    };
    let Some(stem) = rest.strip_suffix(".ogg") else {
      continue;
    };
    for (position, kind) in kinds.iter().enumerate() {
      let Some(digits) = stem.strip_prefix(*kind) else {
        continue;
      };
      if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        continue;
      }
      let number: u64 = digits.parse().map_err(|_| {
        step_error(&path, "has no clip number".to_string())
      })?;
      found.push((position, number, name.clone(), path.clone()));
    }
  }
  found.sort();
  Ok(found.into_iter().map(|(_, _, _, path)| path).collect())
}

/// Decodes the clip file `path` to mono f32 at `SAMPLE_RATE_HZ` (R452).
///
/// # Errors
///
/// `AudioError::StepPack` when the file cannot be read or decoded, when
/// it decodes to no samples, or when it lasts more than `CLIP_SECONDS`.
pub(crate) fn decode_clip(path: &Path) -> Result<Vec<f32>, AudioError> {
  decode_within(path, CLIP_SECONDS)
}

/// As `decode_clip`, with room for `seconds` seconds. What lies past them
/// is not decoded.
fn decode_within(
  path: &Path,
  seconds: usize,
) -> Result<Vec<f32>, AudioError> {
  let file = File::open(path)
    .map_err(|e| step_error(path, format!("cannot be read: {e}")))?;
  let decoder = Decoder::try_from(file)
    .map_err(|e| step_error(path, format!("cannot be decoded: {e}")))?;
  let channels = usize::from(decoder.channels().get());
  let rate = decoder.sample_rate().get();
  let room = seconds * rate as usize * channels;
  let interleaved: Vec<f32> = decoder.take(room + 1).collect();
  if interleaved.len() > room {
    let reason = format!("lasts more than {seconds} seconds");
    return Err(step_error(path, reason));
  }
  let mono = mix_to_mono(&interleaved, channels);
  let clip = resample(&mono, rate, SAMPLE_RATE_HZ);
  if clip.is_empty() {
    return Err(step_error(path, "decodes to no samples".to_string()));
  }
  Ok(clip)
}

/// The mono samples of `interleaved`, which has `channels` channels per
/// frame: the mean of each frame's channels (APPROX, our downmix).
fn mix_to_mono(interleaved: &[f32], channels: usize) -> Vec<f32> {
  interleaved
    .chunks(channels)
    .map(|frame| frame.iter().sum::<f32>() / frame.len() as f32)
    .collect()
}

/// The samples of `samples`, recorded at `from` hertz, read again at `to`
/// hertz with linear interpolation (APPROX, our choice).
fn resample(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
  let count = (samples.len() as u64 * u64::from(to))
    .div_ceil(u64::from(from)) as usize;
  let rate = f64::from(from) / f64::from(to);
  (0..count)
    .map(|i| interpolate(samples, i as f64 * rate))
    .collect()
}

/// The sample at `position`, 0 or more, in `samples`, between its two
/// neighbours with linear interpolation. Past the end, a sample reads as
/// silence.
pub(crate) fn interpolate(samples: &[f32], position: f64) -> f32 {
  let index = position as usize;
  let fraction = (position - index as f64) as f32;
  let here = samples.get(index).copied().unwrap_or(0.0);
  let next = samples.get(index + 1).copied().unwrap_or(0.0);
  here + (next - here) * fraction
}

/// The clip index of step `step` in a pool of `len` clips, given the
/// clip index the pool played last, `last` (R452, APPROX).
///
/// The index is the splitmix64 mix of `step`, modulo `len`. When it
/// equals `last`, one is added modulo `len`, so a pool never plays the
/// same clip twice in a row, for `len` above 1. The mix has no random
/// number generator, so the same steps always pick the same clips.
///
/// # Panics
///
/// Panics if `len` is zero.
pub(crate) fn clip_index(
  step: u64,
  len: usize,
  last: Option<usize>,
) -> usize {
  assert!(len > 0, "a pool has no clips");
  let raw = (splitmix64(step) % len as u64) as usize;
  match last {
    Some(previous) if len > 1 && raw == previous => (raw + 1) % len,
    _ => raw,
  }
}

/// The splitmix64 mix of `value` (R452): a fixed bijection on 64-bit
/// numbers, so that consecutive steps pick unrelated clips.
fn splitmix64(value: u64) -> u64 {
  let mut z = value.wrapping_add(SPLITMIX_INCREMENT);
  z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
  z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
  z ^ (z >> 31)
}

/// The audio error for a folder or clip that did not load, with the
/// reason as its text (R452).
fn step_error(path: &Path, reason: String) -> AudioError {
  AudioError::StepPack {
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
  use crate::block_sound::BlockSound;
  use crate::step_set::WALK_KIND;
  use crate::voice_source::one_ear;

  /// The most decoded bytes the pack may hold: 64 MB (R452). APPROX: our
  /// own memory bound, since the spec names no sound files.
  const MAX_DECODED_BYTES: usize = 64 * 1024 * 1024;

  /// The footstep clip folder of the repository, found from this crate.
  fn sound_folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures/sounds")
  }

  /// The pack of the real sound folder, which must load.
  fn real_pack() -> StepPack {
    StepPack::open(&sound_folder()).expect("the sound folder loads")
  }

  /// A footstep of `family` and `gait` at step `step`, at pitch 1.
  fn step_of(family: StepSet, gait: Gait, step: u64) -> Footstep {
    Footstep {
      family,
      gait,
      step,
      gain: 0.15,
      pitch: 1.0,
    }
  }

  /// A ramp of `len` samples from 0 up to `len - 1`, exact in f32.
  fn ramp(len: usize) -> Vec<f32> {
    (0..len).map(|i| i as f32).collect()
  }

  /// An empty folder for `name`, with a folder for every family name,
  /// under the system temporary folder. A test removes it when done.
  fn scratch_folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("haiku_r452_{name}"));
    let _ = fs::remove_dir_all(&dir);
    for set in StepSet::ALL {
      let folder = dir.join(set.folder());
      fs::create_dir_all(folder).expect("a scratch folder");
    }
    dir
  }

  #[test]
  fn r452_the_pack_loads_the_sound_folder() {
    let pack = real_pack();
    for set in StepSet::ALL {
      let walk = &pack.pools[set.index()][Gait::Walk.index()];
      assert!(!walk.is_empty(), "{set:?} has no walk clip");
    }
  }

  #[test]
  fn r452_every_clip_decodes_at_the_bank_rate() {
    let pack = real_pack();
    for gaits in &pack.pools {
      for pool in gaits {
        for clip in pool {
          assert!(!clip.is_empty());
          assert!(clip.iter().all(|x| x.is_finite() && x.abs() < 4.0));
        }
      }
    }
    let bytes = pack.sample_count() * 4;
    eprintln!("r452: the decoded footstep clips hold {bytes} bytes");
    assert!(bytes <= MAX_DECODED_BYTES, "{bytes} bytes");
  }

  #[test]
  fn r580_a_clip_that_lasts_too_long_is_an_error() {
    // One step of stone lasts more than no seconds and less than ten.
    let clip = sound_folder().join("stone").join("stone_walk1.ogg");
    match decode_within(&clip, 0) {
      Err(AudioError::StepPack { path, reason }) => {
        assert_eq!(path, clip);
        assert_eq!(reason, "lasts more than 0 seconds");
      }
      other => panic!("there is no room, got {other:?}"),
    }
    assert_eq!(decode_within(&clip, 10), decode_clip(&clip));
  }

  #[test]
  fn r452_a_48_khz_clip_is_resampled_to_the_bank_rate() {
    let clip = vec![0.5_f32; 48_000];
    let bank = resample(&clip, 48_000, SAMPLE_RATE_HZ);
    assert_eq!(bank.len(), 44_100);
    assert!(bank.iter().all(|x| (x - 0.5).abs() < 1e-6));
    assert_eq!(resample(&clip, 48_000, 48_000), clip);
  }

  #[test]
  fn r452_the_channels_are_averaged_to_mono() {
    assert_eq!(mix_to_mono(&[1.0, 0.0, 0.5, 0.5], 2), vec![0.5, 0.5]);
  }

  #[test]
  fn r452_a_missing_folder_is_an_error() {
    let missing = PathBuf::from("no/such/footstep/folder");
    match StepPack::open(&missing) {
      Err(AudioError::StepPack { path, .. }) => {
        assert!(path.starts_with(&missing), "{}", path.display());
      }
      Err(e) => panic!("the wrong error: {e}"),
      Ok(_) => panic!("a missing folder must not load"),
    }
  }

  #[test]
  fn r452_an_empty_walk_pool_is_an_error() {
    let dir = scratch_folder("empty_walk");
    let result = StepPack::open(&dir);
    let _ = fs::remove_dir_all(&dir);
    match result {
      Err(AudioError::StepPack { reason, .. }) => {
        assert!(reason.contains("walk pool"), "{reason}");
      }
      Err(e) => panic!("the wrong error: {e}"),
      Ok(_) => panic!("an empty walk pool must not load"),
    }
  }

  #[test]
  fn r452_an_undecodable_clip_is_an_error() {
    let dir = scratch_folder("bad_clip");
    let clip = dir.join("stone").join("stone_walk1.ogg");
    fs::write(&clip, b"this is not an ogg file").expect("a scratch clip");
    let result = StepPack::open(&dir);
    let _ = fs::remove_dir_all(&dir);
    match result {
      Err(AudioError::StepPack { path, reason }) => {
        assert!(path.ends_with("stone_walk1.ogg"), "{}", path.display());
        assert!(reason.contains("decoded"), "{reason}");
      }
      Err(e) => panic!("the wrong error: {e}"),
      Ok(_) => panic!("an undecodable clip must not load"),
    }
  }

  #[test]
  fn r452_consecutive_steps_never_repeat_a_clip() {
    for len in 2..=40 {
      let mut last = None;
      for step in 1..=200_u64 {
        let index = clip_index(step, len, last);
        assert!(index < len, "{index} of {len} clips");
        if let Some(previous) = last {
          assert_ne!(index, previous, "step {step} of {len} clips");
        }
        last = Some(index);
      }
    }
  }

  #[test]
  fn r452_the_clip_choice_reaches_every_clip_of_a_pool() {
    for len in [11_usize, 40] {
      let mut seen = vec![false; len];
      let mut last = None;
      for step in 1..=2000_u64 {
        let index = clip_index(step, len, last);
        seen[index] = true;
        last = Some(index);
      }
      assert!(seen.iter().all(|s| *s), "{len} clips");
    }
  }

  #[test]
  fn r452_a_sprint_step_takes_a_run_clip_when_there_is_one() {
    let pack = real_pack();
    for set in [StepSet::Stone, StepSet::Wood, StepSet::Metal] {
      let (gait, index) = pack.pick(&step_of(set, Gait::Run, 1));
      assert_eq!(gait, Gait::Run, "{set:?}");
      let run = &pack.pools[set.index()][Gait::Run.index()];
      assert!(index < run.len(), "{set:?}");
    }
  }

  #[test]
  fn r452_a_sprint_step_falls_back_to_walk_when_there_are_no_run_clips() {
    let pack = real_pack();
    let soft = &pack.pools[StepSet::Soft.index()];
    assert!(soft[Gait::Run.index()].is_empty());
    let (gait, index) = pack.pick(&step_of(StepSet::Soft, Gait::Run, 1));
    assert_eq!(gait, Gait::Walk);
    assert!(index < soft[Gait::Walk.index()].len());
  }

  #[test]
  fn r452_metal_pitch_1_5_shortens_the_clip() {
    let clip = ramp(1500);
    let fast = one_ear(&clip, 1.5);
    assert_eq!(fast.len(), 1000);
    assert_eq!(fast[2], 3.0);
    let pack = real_pack();
    let mut metal = step_of(StepSet::Metal, Gait::Walk, 1);
    metal.pitch = BlockSound::Metal.pitch();
    let (gait, index) = pack.pick(&metal);
    let played = &pack.pools[StepSet::Metal.index()][gait.index()][index];
    let shorter = one_ear(played, metal.pitch);
    assert!(shorter.len() < played.len());
    let expected = (played.len() as f64 / 1.5).ceil() as usize;
    assert_eq!(shorter.len(), expected);
  }

  #[test]
  fn r452_the_pitch_is_clamped_to_half_and_double() {
    let clip = ramp(400);
    assert_eq!(one_ear(&clip, 1.0), clip);
    assert_eq!(one_ear(&clip, 2.0).len(), 200);
    assert_eq!(one_ear(&clip, 3.0), one_ear(&clip, 2.0));
    assert_eq!(one_ear(&clip, 0.5).len(), 800);
    assert_eq!(one_ear(&clip, 0.1), one_ear(&clip, 0.5));
  }

  #[test]
  fn r452_the_pitch_reads_between_the_samples() {
    let clip = [0.0_f32, 2.0, 4.0, 6.0];
    assert_eq!(one_ear(&clip, 2.0), vec![0.0, 4.0]);
    assert_eq!(one_ear(&clip, 1.5), vec![0.0, 3.0, 6.0]);
  }

  #[test]
  fn r452_the_clip_names_match_by_kind_and_number() {
    let dir = scratch_folder("clip_names");
    let stone = dir.join("stone");
    let names = [
      "stone_walk1.ogg",
      "stone_walk12.ogg",
      "stone_run1.ogg",
      "stone_walkx.ogg",
      "stone_walk.ogg",
      "stones_walk2.ogg",
      "stone_walk3.wav",
      "stone_walk4.ogg.bak",
    ];
    for name in names {
      fs::write(stone.join(name), b"").expect("a scratch name");
    }
    let found = clip_files(&stone, "stone", &[WALK_KIND]);
    let _ = fs::remove_dir_all(&dir);
    let found: Vec<String> = found
      .expect("the folder lists")
      .iter()
      .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
      .collect();
    assert_eq!(found, vec!["stone_walk1.ogg", "stone_walk12.ogg"]);
  }
}
