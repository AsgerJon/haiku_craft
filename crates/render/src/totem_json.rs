//! Reading a totem animation from its file, `totem_animations/NAME.json`
//! of a resource pack (R580).
//!
//! The format is that of the owner's mod, whose README is the
//! specification (`trollingOfUndying/README.md` of his shared folder). A
//! field that the README does not know is not an error there and is passed
//! over here too, so a misspelt name leaves its field at the default.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_player::{
  PackId, TotemAnimation, TotemEasing, TotemFrames, TotemKeyframe,
  TotemMotion, TotemSource,
};
use serde_json::Value;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest number that a field may hold, on either side of 0. APPROX:
/// no length, time or place of a picture is near it, and it keeps every
/// sum and product of the numbers finite.
const LARGEST: f64 = 1.0e6;

/// The ending of a file of a picture.
const PICTURE_ENDING: &str = ".png";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The animation `name` that the text `text` of its file describes, with
/// the README's defaults for what it leaves out. A field that holds `null`
/// counts as left out (APPROX).
///
/// The pictures and the sound are only named in it: whoever reads the
/// packs finds the files of `frames`, and puts those of `sound` in
/// `tracks`. The keyframes are read only when the animation moves along
/// them.
///
/// # Errors
///
/// The reason why the animation is left out, as a sentence without its
/// stop: the text is not JSON, it names no pictures, or a field holds what
/// the README does not allow. APPROX: a number outside the range that the
/// README gives is refused and not bent into it, except for a volume above
/// 1, which plays at 1.
pub(crate) fn read_totem_animation(
  name: &str,
  text: &str,
) -> Result<TotemAnimation, String> {
  let file: Value =
    serde_json::from_str(text).map_err(|e| format!("it is not JSON: {e}"))?;
  if !file.is_object() {
    return Err("it holds no JSON object".to_string());
  }
  let plain = TotemAnimation::new(name, frames_of(&file)?);
  let aspect_ratio = match field(&file, "aspect_ratio") {
    Some(_) => Some(above_zero(&file, "aspect_ratio", 1.0)?),
    None => None,
  };
  let order = match field(&file, "order") {
    Some(_) => Some(whole(&file, "order", 0)?),
    None => None,
  };
  let sound_source =
    word(&file, "sound_source", plain.sound_source, TotemSource::from_name)?;
  Ok(TotemAnimation {
    order,
    duration_ticks: ticks(&file, "duration_ticks", plain.duration_ticks, 1)?,
    fps: above_zero(&file, "fps", plain.fps)?,
    loop_frames: flag(&file, "loop_frames", plain.loop_frames)?,
    aspect_ratio,
    sound: words(&file, "sound")?.map(str::to_string),
    sound_source,
    sound_volume: not_below_zero(&file, "sound_volume", 1.0)?.min(1.0),
    sound_pitch: above_zero(&file, "sound_pitch", plain.sound_pitch)?,
    stop_sound_at_end: flag(&file, "stop_sound_at_end", true)?,
    hide_vanilla_item: flag(&file, "hide_vanilla_item", true)?,
    hide_vanilla_particles: flag(&file, "hide_vanilla_particles", false)?,
    mute_vanilla_sound: flag(&file, "mute_vanilla_sound", true)?,
    vanilla_sound_ticks: ticks(&file, "vanilla_sound_ticks", 0, 0)?,
    vanilla_sound_fade_ticks: ticks(
      &file,
      "vanilla_sound_fade_ticks",
      plain.vanilla_sound_fade_ticks,
      0,
    )?,
    motion: motion_of(&file)?,
    alpha: share(&file, "alpha", plain.alpha)?,
    size_scale: not_below_zero(&file, "size_scale", plain.size_scale)?,
    player_face: field(&file, "player_face").is_some(),
    ..plain
  })
}

/// The pictures that the field `frames` of `file` names.
fn frames_of(file: &Value) -> Result<TotemFrames, String> {
  let Some(value) = field(file, "frames") else {
    return Err("it names no frames".to_string());
  };
  if let Some(text) = value.as_str() {
    let id = PackId::parse(text).map_err(|e| format!("frames: {e}"))?;
    return Ok(if id.path().ends_with(PICTURE_ENDING) {
      TotemFrames::Files(vec![id])
    } else {
      TotemFrames::Folder(id)
    });
  }
  let Some(list) = value.as_array() else {
    return Err("frames is no folder, no file and no list".to_string());
  };
  if list.is_empty() {
    return Err("frames is an empty list".to_string());
  }
  let mut files = Vec::with_capacity(list.len());
  for entry in list {
    let text = entry
      .as_str()
      .ok_or_else(|| format!("frames lists {entry}, which is no text"))?;
    let id = PackId::parse(text).map_err(|e| format!("frames: {e}"))?;
    if !id.path().ends_with(PICTURE_ENDING) {
      return Err(format!("frames lists {id}, which is no .png file"));
    }
    files.push(id);
  }
  Ok(TotemFrames::Files(files))
}

/// The motion of the animation in `file`, with its keyframes.
fn motion_of(file: &Value) -> Result<TotemMotion, String> {
  match words(file, "motion")? {
    None | Some(TotemMotion::KEYFRAMES) => {
      Ok(TotemMotion::Keyframes(keyframes_of(file)?))
    }
    Some(TotemMotion::FLIGHT) => Ok(TotemMotion::Flight),
    Some(other) => Err(format!("motion is \"{other}\", which is unknown")),
  }
}

/// The keyframes of `file`, at least one. A keyframe takes every field
/// that it leaves out from the one before it, and the first one takes them
/// from `TotemKeyframe::FIRST`.
fn keyframes_of(file: &Value) -> Result<Vec<TotemKeyframe>, String> {
  let Some(value) = field(file, "keyframes") else {
    return Ok(vec![TotemKeyframe::FIRST]);
  };
  let list = value
    .as_array()
    .ok_or_else(|| "keyframes is no list".to_string())?;
  let mut path: Vec<TotemKeyframe> = Vec::with_capacity(list.len().max(1));
  for (index, entry) in list.iter().enumerate() {
    let last = path.last().copied();
    let key = keyframe_of(entry, last)
      .map_err(|e| format!("keyframe {}: {e}", index + 1))?;
    path.push(key);
  }
  if path.is_empty() {
    path.push(TotemKeyframe::FIRST);
  }
  Ok(path)
}

/// The keyframe that `entry` describes, after the keyframe `last`.
fn keyframe_of(
  entry: &Value,
  last: Option<TotemKeyframe>,
) -> Result<TotemKeyframe, String> {
  if !entry.is_object() {
    return Err(format!("{entry} is no JSON object"));
  }
  let from = last.unwrap_or(TotemKeyframe::FIRST);
  let time = number(entry, "time", from.time)?;
  if last.is_some_and(|last| time < last.time) {
    return Err("its time is before that of the one before it".to_string());
  }
  Ok(TotemKeyframe {
    time,
    x: number(entry, "x", from.x)?,
    y: number(entry, "y", from.y)?,
    offset_x: number(entry, "offset_x", from.offset_x)?,
    offset_y: number(entry, "offset_y", from.offset_y)?,
    size: not_below_zero(entry, "size", from.size)?,
    rotation: number(entry, "rotation", from.rotation)?,
    alpha: share(entry, "alpha", from.alpha)?,
    flip: flag(entry, "flip", from.flip)?,
    easing: word(entry, "easing", from.easing, TotemEasing::from_name)?,
  })
}

/// What the field `key` of `object` holds, or `None` when it is left out
/// or holds `null`.
pub(crate) fn field<'a>(object: &'a Value, key: &str) -> Option<&'a Value> {
  object.get(key).filter(|value| !value.is_null())
}

/// The number in the field `key`, or `missing`.
fn number(object: &Value, key: &str, missing: f32) -> Result<f32, String> {
  let Some(value) = field(object, key) else {
    return Ok(missing);
  };
  match value.as_f64() {
    Some(n) if n.abs() <= LARGEST => Ok(n as f32),
    Some(_) => Err(format!("{key} is {value}, which is out of reach")),
    None => Err(format!("{key} is {value}, which is no number")),
  }
}

/// The number above 0 in the field `key`, or `missing`.
pub(crate) fn above_zero(
  object: &Value,
  key: &str,
  missing: f32,
) -> Result<f32, String> {
  let n = number(object, key, missing)?;
  if n > 0.0 {
    Ok(n)
  } else {
    Err(format!("{key} is {n}, which is not above 0"))
  }
}

/// The number of 0 or more in the field `key`, or `missing`.
pub(crate) fn not_below_zero(
  object: &Value,
  key: &str,
  missing: f32,
) -> Result<f32, String> {
  let n = number(object, key, missing)?;
  if n >= 0.0 {
    Ok(n)
  } else {
    Err(format!("{key} is {n}, which is below 0"))
  }
}

/// The number from 0 to 1 in the field `key`, or `missing`.
fn share(object: &Value, key: &str, missing: f32) -> Result<f32, String> {
  let n = number(object, key, missing)?;
  if (0.0..=1.0).contains(&n) {
    Ok(n)
  } else {
    Err(format!("{key} is {n}, which is not from 0 to 1"))
  }
}

/// The whole number in the field `key`, or `missing`.
pub(crate) fn whole(
  object: &Value,
  key: &str,
  missing: i64,
) -> Result<i64, String> {
  let Some(value) = field(object, key) else {
    return Ok(missing);
  };
  match value.as_f64() {
    Some(n) if n.fract() == 0.0 && n.abs() <= LARGEST => Ok(n as i64),
    _ => Err(format!("{key} is {value}, which is no whole number")),
  }
}

/// The count of ticks in the field `key`, at least `least`, or `missing`.
fn ticks(
  object: &Value,
  key: &str,
  missing: u32,
  least: u32,
) -> Result<u32, String> {
  let n = whole(object, key, i64::from(missing))?;
  if n < i64::from(least) {
    return Err(format!("{key} is {n}, which is below {least}"));
  }
  Ok(u32::try_from(n).expect("a whole number is at most a million"))
}

/// The yes or no in the field `key`, or `missing`.
fn flag(object: &Value, key: &str, missing: bool) -> Result<bool, String> {
  let Some(value) = field(object, key) else {
    return Ok(missing);
  };
  value
    .as_bool()
    .ok_or_else(|| format!("{key} is {value}, not true or false"))
}

/// The text in the field `key`, or `None` when it is left out.
pub(crate) fn words<'a>(
  object: &'a Value,
  key: &str,
) -> Result<Option<&'a str>, String> {
  let Some(value) = field(object, key) else {
    return Ok(None);
  };
  match value.as_str() {
    Some(text) => Ok(Some(text)),
    None => Err(format!("{key} is {value}, which is no text")),
  }
}

/// What the word in the field `key` stands for by `from_name`, or
/// `missing`.
fn word<T>(
  object: &Value,
  key: &str,
  missing: T,
  from_name: fn(&str) -> Option<T>,
) -> Result<T, String> {
  let Some(text) = words(object, key)? else {
    return Ok(missing);
  };
  from_name(text)
    .ok_or_else(|| format!("{key} is \"{text}\", which is unknown"))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The folder of the pictures in the files below.
  const FRAMES: &str = "trollingofundying:textures/totem_animations/x";

  /// The animation of a file with the pictures of `FRAMES` and the fields
  /// `more`, each written `"key": value`, one after another.
  fn read(more: &str) -> Result<TotemAnimation, String> {
    let comma = if more.is_empty() { "" } else { "," };
    let text = format!("{{\"frames\": \"{FRAMES}\"{comma}{more}}}");
    read_totem_animation("x", &text)
  }

  /// The keyframes of an animation.
  fn path(animation: &TotemAnimation) -> &[TotemKeyframe] {
    match &animation.motion {
      TotemMotion::Keyframes(path) => path,
      TotemMotion::Flight => panic!("the animation flies"),
    }
  }

  #[test]
  fn r580_a_file_with_frames_only_has_every_default() {
    let folder = PackId::parse(FRAMES).expect("a folder");
    let plain = TotemAnimation::new("x", TotemFrames::Folder(folder));
    assert_eq!(read(""), Ok(plain));
  }

  #[test]
  fn r580_the_built_in_pack_of_the_owner_reads() {
    // The file `risitas.json` of the owner's mod.
    let a = read_totem_animation(
      "risitas",
      r#"{
        "duration_ticks": 66,
        "frames": "trollingofundying:textures/totem_animations/risitas",
        "fps": 20,
        "loop_frames": true,
        "sound": "trollingofundying:totem_animations.risitas",
        "sound_volume": 1.0,
        "stop_sound_at_end": false,
        "vanilla_sound_ticks": 8,
        "hide_vanilla_item": true,
        "hide_vanilla_particles": false,
        "mute_vanilla_sound": true,
        "alpha": 0.6,
        "motion": "vanilla_totem",
        "size_scale": 1.0
      }"#,
    )
    .expect("the owner's file");
    assert_eq!((a.name.as_str(), a.duration_ticks), ("risitas", 66));
    let sound = "trollingofundying:totem_animations.risitas";
    assert_eq!(a.sound.as_deref(), Some(sound));
    assert!(!a.stop_sound_at_end && a.mute_vanilla_sound);
    assert_eq!((a.vanilla_sound_ticks, a.alpha), (8, 0.6));
    assert_eq!(a.motion, TotemMotion::Flight);
    assert_eq!(a.order, None);
  }

  #[test]
  fn r580_the_example_of_the_readme_reads() {
    let a = read(
      r#""order": 1, "sound_source": "voice", "sound_pitch": 1.5,
      "aspect_ratio": 1.5, "vanilla_sound_fade_ticks": 5,
      "keyframes": [
        { "time": 0.0, "x": 0.5, "offset_x": -819, "y": 0.62,
          "size": 0.6, "rotation": 0, "alpha": 1 },
        { "time": 1.0, "offset_x": 819, "flip": true,
          "easing": "ease_out" }
      ]"#,
    )
    .expect("the example");
    assert_eq!((a.order, a.aspect_ratio), (Some(1), Some(1.5)));
    assert_eq!((a.sound_source, a.sound_pitch), (TotemSource::Voice, 1.5));
    assert_eq!(a.vanilla_sound_fade_ticks, 5);
    let path = path(&a);
    assert_eq!(path.len(), 2);
    assert_eq!((path[0].offset_x, path[1].offset_x), (-819.0, 819.0));
    // What the second one leaves out is that of the first.
    assert_eq!((path[1].x, path[1].y, path[1].size), (0.5, 0.62, 0.6));
    assert!(!path[0].flip && path[1].flip);
    assert_eq!(path[0].easing, TotemEasing::Linear);
    assert_eq!(path[1].easing, TotemEasing::EaseOut);
  }

  #[test]
  fn r580_the_frames_are_a_folder_a_file_or_a_list() {
    let frames = |value: &str| {
      let text = format!("{{\"frames\": {value}}}");
      read_totem_animation("x", &text).map(|a| a.frames)
    };
    let id = |text: &str| PackId::parse(text).expect("a name");
    let one = TotemFrames::Files(vec![id("a:x/1.png")]);
    assert_eq!(frames("\"a:x/1.png\""), Ok(one));
    let two = TotemFrames::Files(vec![id("a:x/2.png"), id("b:y.png")]);
    assert_eq!(frames("[\"a:x/2.png\", \"b:y.png\"]"), Ok(two));
    for bad in [
      "[]",
      "3",
      "null",
      "\"x/1.png\"",
      "\"a:../1.png\"",
      "[\"a:x\"]",
      "[1]",
    ] {
      assert!(frames(bad).is_err(), "{bad}");
    }
    let none = read_totem_animation("x", "{}");
    assert_eq!(none, Err("it names no frames".to_string()));
  }

  #[test]
  fn r580_a_broken_file_gives_a_reason_and_no_panic() {
    for text in ["", "{", "[]", "3"] {
      assert!(read_totem_animation("x", text).is_err(), "{text}");
    }
    for (bad, named) in [
      ("\"motion\": \"spiral\"", "motion"),
      ("\"duration_ticks\": 0", "duration_ticks"),
      ("\"duration_ticks\": 1.5", "duration_ticks"),
      ("\"fps\": 0", "fps"),
      ("\"fps\": \"20\"", "fps"),
      ("\"fps\": 1e300", "fps"),
      ("\"loop_frames\": 1", "loop_frames"),
      ("\"aspect_ratio\": -1", "aspect_ratio"),
      ("\"order\": \"first\"", "order"),
      ("\"sound\": 4", "sound"),
      ("\"sound_source\": \"players\"", "sound_source"),
      ("\"sound_volume\": -1", "sound_volume"),
      ("\"alpha\": 60", "alpha"),
      ("\"size_scale\": -1", "size_scale"),
      ("\"vanilla_sound_ticks\": -1", "vanilla_sound_ticks"),
      ("\"keyframes\": 3", "keyframes"),
      ("\"keyframes\": [3]", "keyframe 1"),
      ("\"keyframes\": [{\"easing\": \"slow\"}]", "easing"),
      ("\"keyframes\": [{\"time\": 1}, {\"time\": 0.5}]", "keyframe 2"),
    ] {
      let reason = read(bad).expect_err(bad);
      assert!(reason.contains(named), "{bad}: {reason}");
    }
  }

  #[test]
  fn r580_what_the_readme_lets_pass_passes() {
    // A field that it does not know, a loud volume, a field that says
    // null, and a face, which is not drawn.
    let a = read(
      r#""fsp": 6, "sound_volume": 3, "order": null,
      "player_face": { "track": [null] }, "keyframes": []"#,
    )
    .expect("nothing here is an error");
    assert_eq!((a.fps, a.sound_volume, a.order), (20.0, 1.0, None));
    assert!(a.player_face);
    assert_eq!(path(&a), [TotemKeyframe::FIRST]);
    // The flight needs no keyframes, and does not look at them.
    let flight = r#""motion": "vanilla_totem", "keyframes": 3"#;
    assert!(read(flight).is_ok());
  }
}
