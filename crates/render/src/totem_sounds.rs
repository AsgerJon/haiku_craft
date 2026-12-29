//! The clips of the sound of a totem animation, found by the `sounds.json`
//! of the resource packs (R580).
//!
//! The format is the one that the README of the owner's mod shows under
//! "Sound": an event has a list of clips, and a clip is an object with the
//! full name of its file, or that name alone. The clip
//! `<namespace>:<path>` is the file `assets/<namespace>/sounds/<path>.ogg`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::Path;

use haiku_player::{PackId, TotemTrack};
use serde_json::Value;

use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_source::layer_path;
use crate::totem_json::{above_zero, field, not_below_zero, whole, words};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest weight of a clip, which is how many times it counts when
/// one is picked. APPROX, since the README gives no bound.
const MAX_WEIGHT: i64 = 1000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The clips that the sound event `sound`, a full name, may play. What is
/// wrong with them is added to `faults`, each as a sentence without its
/// stop. Without a clip the animation plays silently (the README,
/// "Checking a pack").
///
/// APPROX, since the README says only that these files are merged: the
/// pack placed highest whose `sounds.json` has the event gives all of its
/// clips, and the files of the clips come from the highest pack that has
/// them. The sounds of the game itself have no `sounds.json`, so an event
/// of another namespace that no pack describes is not found.
pub(crate) fn read_tracks(
  stack: &ResourcePackStack,
  sound: &str,
  faults: &mut Vec<String>,
) -> Vec<TotemTrack> {
  let id = match PackId::parse(sound) {
    Ok(id) => id,
    Err(reason) => {
      faults.push(format!("sound: {reason}"));
      return Vec::new();
    }
  };
  let table = format!("assets/{}/sounds.json", id.namespace());
  for layer in stack.layers() {
    let path = layer.join(&table);
    if !path.is_file() {
      continue;
    }
    let clips = match clips_of(&path, id.path()) {
      Ok(Some(clips)) => clips,
      Ok(None) => continue,
      Err(reason) => {
        faults.push(format!("{}: {reason}", path.display()));
        continue;
      }
    };
    if clips.is_empty() {
      faults.push(format!("the sound {id} lists no clip"));
    }
    let mut tracks = Vec::new();
    for clip in &clips {
      match track_of(stack, id.namespace(), clip) {
        Ok(track) => tracks.push(track),
        Err(reason) => faults.push(format!("the sound {id}: {reason}")),
      }
    }
    return tracks;
  }
  faults.push(format!("no pack has the sound {id}, so none is heard"));
  Vec::new()
}

/// The clips that the `sounds.json` at `path` lists for the event `event`,
/// or `None` when it does not have the event.
///
/// # Errors
///
/// The reason, when the file does not read or the event has no list.
fn clips_of(
  path: &Path,
  event: &str,
) -> Result<Option<Vec<Value>>, String> {
  let text = fs::read_to_string(path)
    .map_err(|e| format!("it cannot be read: {e}"))?;
  let table: Value =
    serde_json::from_str(&text).map_err(|e| format!("it is not JSON: {e}"))?;
  let Some(found) = field(&table, event) else {
    return Ok(None);
  };
  match field(found, "sounds").and_then(Value::as_array) {
    Some(clips) => Ok(Some(clips.clone())),
    None => Err(format!("{event} has no list of sounds")),
  }
}

/// The clip `clip` of a `sounds.json` of `namespace`. APPROX: a name
/// without a namespace is one of `namespace`, and the volume, the pitch
/// and the weight are 1 where the clip does not say.
///
/// # Errors
///
/// The reason, when the clip has no name, a number that is not allowed, or
/// a file that no pack has.
fn track_of(
  stack: &ResourcePackStack,
  namespace: &str,
  clip: &Value,
) -> Result<TotemTrack, String> {
  let name = match clip.as_str() {
    Some(name) => name,
    None => words(clip, "name")?
      .ok_or_else(|| format!("{clip} names no file"))?,
  };
  let id = if name.contains(':') {
    PackId::parse(name)?
  } else {
    PackId::parse(&format!("{namespace}:{name}"))?
  };
  let place = format!("assets/{}/sounds/{}.ogg", id.namespace(), id.path());
  let Some(file) = layer_path(stack, &place) else {
    return Err(format!("no pack has the file {place}"));
  };
  let weight = whole(clip, "weight", 1)?;
  if !(1..=MAX_WEIGHT).contains(&weight) {
    return Err(format!("weight is {weight}, not from 1 to {MAX_WEIGHT}"));
  }
  Ok(TotemTrack {
    file,
    volume: not_below_zero(clip, "volume", 1.0)?,
    pitch: above_zero(clip, "pitch", 1.0)?,
    weight: weight as u32,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::path::PathBuf;

  /// A clean pack folder named after `name` in the temp directory, with
  /// the files `files`, each a path from the pack and its text.
  fn pack(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_totem_snd_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    for (path, text) in files {
      let file = dir.join("assets").join(path);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the folder");
      fs::write(&file, text).expect("write the file");
    }
    dir
  }

  /// The clips of `sound` in the packs `dirs`, which are removed, and what
  /// is wrong.
  fn read(dirs: &[PathBuf], sound: &str) -> (Vec<TotemTrack>, Vec<String>) {
    let stack = ResourcePackStack::new(dirs.to_vec()).expect("the packs");
    let mut faults = Vec::new();
    let tracks = read_tracks(&stack, sound, &mut faults);
    for dir in dirs {
      fs::remove_dir_all(dir).expect("remove the pack folder");
    }
    (tracks, faults)
  }

  #[test]
  fn r580_an_event_gives_its_clips_with_weight_volume_and_pitch() {
    let dir = pack(
      "clips",
      &[
        (
          "trollingofundying/sounds.json",
          r#"{ "a.b": { "sounds": [
            { "name": "trollingofundying:a/one", "stream": true },
            { "name": "other:two", "volume": 0.5, "pitch": 2,
              "weight": 1000 },
            "a/three" ] } }"#,
        ),
        ("trollingofundying/sounds/a/one.ogg", "1"),
        ("other/sounds/two.ogg", "2"),
        ("trollingofundying/sounds/a/three.ogg", "3"),
      ],
    );
    let sounds = dir.join("assets/trollingofundying/sounds");
    let two = dir.join("assets/other/sounds/two.ogg");
    let (tracks, faults) = read(&[dir], "trollingofundying:a.b");
    assert!(faults.is_empty(), "{faults:?}");
    let files: Vec<&PathBuf> = tracks.iter().map(|t| &t.file).collect();
    let one = sounds.join("a/one.ogg");
    let three = sounds.join("a/three.ogg");
    assert_eq!(files, [&one, &two, &three], "each once");
    let weights: Vec<u32> = tracks.iter().map(|t| t.weight).collect();
    assert_eq!(weights, [1, 1000, 1]);
    assert_eq!((tracks[0].volume, tracks[0].pitch), (1.0, 1.0));
    assert_eq!((tracks[1].volume, tracks[1].pitch), (0.5, 2.0));
  }

  #[test]
  fn r580_the_highest_pack_with_the_event_gives_it() {
    let table = r#"{ "x": { "sounds": ["x"] } }"#;
    let file = "trollingofundying/sounds.json";
    let clip = "trollingofundying/sounds/x.ogg";
    let first = pack("high", &[(file, r#"{ "y": {} }"#), (clip, "1")]);
    let second = pack("low", &[(file, table), (clip, "2")]);
    let wanted = first.join("assets").join(clip);
    let (tracks, faults) = read(&[first, second], "trollingofundying:x");
    assert!(faults.is_empty(), "{faults:?}");
    // The event is that of the lower pack, and its clip that of the
    // higher one.
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].file, wanted);
  }

  #[test]
  fn r580_a_sound_that_is_not_there_is_reported_and_silent() {
    let table = r#"{ "gone": { "sounds": ["gone", 3] },
      "none": { "sounds": [] }, "bad": {},
      "light": { "sounds": [{ "name": "here", "weight": 0 }] },
      "heavy": { "sounds": [{ "name": "here", "weight": 1001 }] } }"#;
    for (sound, reason) in [
      ("minecraft:entity.villager.celebrate", "no pack has the sound"),
      ("trollingofundying:other", "no pack has the sound"),
      ("no_namespace", "names no namespace"),
      ("trollingofundying:gone", "sounds/gone.ogg"),
      ("trollingofundying:none", "lists no clip"),
      ("trollingofundying:bad", "bad has no list of sounds"),
      ("trollingofundying:light", "weight is 0"),
      ("trollingofundying:heavy", "weight is 1001"),
    ] {
      let dir = pack(
        "missing",
        &[
          ("trollingofundying/sounds.json", table),
          ("trollingofundying/sounds/here.ogg", "1"),
        ],
      );
      let (tracks, faults) = read(&[dir], sound);
      assert!(tracks.is_empty(), "{sound}");
      assert!(faults[0].contains(reason), "{sound}: {faults:?}");
    }
    let dir = pack("broken", &[("trollingofundying/sounds.json", "{")]);
    let (tracks, faults) = read(&[dir], "trollingofundying:x");
    assert!(tracks.is_empty());
    assert!(faults[0].contains("it is not JSON"), "{faults:?}");
  }
}
