//! TotemPacks: the totem animations that the resource packs bring, with
//! their pictures (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use haiku_player::{TotemAnimation, TotemFault, TotemFrames, TotemLibrary};

use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_image::{
  decode_image, picture_size, MAX_PICTURE_SIDE,
};
use crate::texture_pack_source::{layer_path, list_folder};
use crate::totem_json::read_totem_animation;
use crate::totem_sounds::read_tracks;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The namespaces whose animations are read: the game's own, and that of
/// the owner's mod, so that its packs work as they are. Of two animations
/// of one name the one of the game's own namespace is kept.
const NAMESPACES: [&str; 2] = ["haiku_craft", "trollingofundying"];

/// The folder of the animations in a namespace (the README of the mod,
/// "How the mod finds animations").
const ANIMATION_FOLDER: &str = "totem_animations";

/// The one animation of an older pack (the README, "Checking a pack").
const OLDER_FILE: &str = "assets/trollingofundying/totem_animation.json";

/// The name of the animation in `OLDER_FILE`.
const OLDER_NAME: &str = "totem_animation";

/// The ending of the file of an animation.
const JSON_ENDING: &str = ".json";

/// The ending of the file of a picture.
const PNG_ENDING: &str = ".png";

/// The most texels that the pictures of one animation hold together,
/// which take 128 MiB. APPROX: about twice the 66 MB that the README calls
/// too many, and twelve times the 11 MB of its common pack.
const FILM_TEXELS: u64 = 1 << 25;

/// The most texels that the pictures of all animations hold together,
/// which take 256 MiB. APPROX.
const ALL_TEXELS: u64 = 1 << 26;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The totem animations that a stack of resource packs brings: the library
/// for the game, which runs the pops, and the pictures for the renderer.
///
/// The two belong together: every animation of the library has its
/// pictures here. The default is that of no pack.
#[derive(Clone, Debug, Default)]
pub struct TotemPacks {
  /// The animations in the order of their turns, and what was left out of
  /// the packs and why.
  pub library: TotemLibrary,
  /// The pictures of each animation by its name, at least one each, in
  /// the order in which they show.
  pub films: HashMap<String, Vec<PackImage>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemPacks {
  /// Reads every totem animation of `stack` with its pictures, and finds
  /// the clips of its sound.
  ///
  /// Nothing in a pack stops the game: an animation that does not read, or
  /// whose pictures do not, is left out with a fault in the library, and
  /// one whose sound is not found plays silently, with a fault too. The
  /// pictures are decoded here, once, so that the first pop does not
  /// stutter. An animation beyond `FILM_TEXELS`, or one for which
  /// `ALL_TEXELS` leaves no room, is left out as well. The room goes to
  /// the animations by namespace and then by name.
  pub fn load(stack: &ResourcePackStack) -> TotemPacks {
    TotemPacks::within(stack, FILM_TEXELS, ALL_TEXELS)
  }

  /// As `load`, with room for `for_one` texels in one animation and for
  /// `for_all` in all of them.
  fn within(
    stack: &ResourcePackStack,
    for_one: u64,
    for_all: u64,
  ) -> TotemPacks {
    let mut faults = Vec::new();
    let mut animations: Vec<TotemAnimation> = Vec::new();
    let mut films = HashMap::new();
    let mut left = for_all;
    for (name, path) in animation_files(stack, &mut faults) {
      let fault = |reason: String| TotemFault {
        name: name.clone(),
        reason,
      };
      let read = fs::read_to_string(&path)
        .map_err(|e| format!("its file cannot be read: {e}"))
        .and_then(|text| read_totem_animation(&name, &text));
      let mut animation = match read {
        Ok(animation) => animation,
        Err(reason) => {
          faults.push(fault(reason));
          continue;
        }
      };
      // The library keeps the first animation of a name and reports the
      // others, whose pictures and sounds are not needed.
      if animations.iter().any(|a| a.name.eq_ignore_ascii_case(&name)) {
        animations.push(animation);
        continue;
      }
      match film_of(stack, &animation.frames, for_one, left) {
        Ok((film, texels)) => {
          left -= texels;
          films.insert(name.clone(), film);
        }
        Err(reason) => {
          faults.push(fault(reason));
          continue;
        }
      }
      if let Some(sound) = &animation.sound {
        let mut reasons = Vec::new();
        animation.tracks = read_tracks(stack, sound, &mut reasons);
        faults.extend(reasons.into_iter().map(fault));
      }
      animations.push(animation);
    }
    TotemPacks {
      library: TotemLibrary::new(animations, faults),
      films,
    }
  }
}

/// Whether the pack folder `layer` may bring something for a totem's pop:
/// it has a folder of one of the namespaces. Such a pack needs no
/// textures of the game.
pub(crate) fn may_bring_totems(layer: &Path) -> bool {
  let assets = layer.join("assets");
  NAMESPACES.iter().any(|space| assets.join(space).is_dir())
}

/// The files of the animations of `stack`, each with the name of its
/// animation, by namespace and then by name. Of a file that several packs
/// have, that of the highest counts. A folder that cannot be listed is
/// added to `faults`, and the others count without it.
fn animation_files(
  stack: &ResourcePackStack,
  faults: &mut Vec<TotemFault>,
) -> Vec<(String, PathBuf)> {
  let mut all = Vec::new();
  for namespace in NAMESPACES {
    let folder = format!("assets/{namespace}/{ANIMATION_FOLDER}");
    let mut files = BTreeMap::new();
    for layer in stack.layers() {
      match list_folder(layer, &folder, JSON_ENDING) {
        Ok(listed) => {
          for (file, path) in listed {
            files.entry(file).or_insert(path);
          }
        }
        Err(error) => faults.push(TotemFault {
          name: folder.clone(),
          reason: error.to_string(),
        }),
      }
    }
    for (file, path) in files {
      let name = file
        .strip_suffix(JSON_ENDING)
        .expect("the files were listed by their ending");
      all.push((name.to_string(), path));
    }
  }
  if let Some(path) = layer_path(stack, OLDER_FILE) {
    all.push((OLDER_NAME.to_string(), path));
  }
  all
}

/// The pictures that `frames` names in `stack`, decoded, and the texels
/// they hold together.
///
/// # Errors
///
/// The reason, when there is no picture, a file is missing or does not
/// decode, a side is longer than `MAX_PICTURE_SIDE`, or the texels are
/// more than `for_one` or more than `left`, which is what the animations
/// before this one leave. The size of a picture is read before it is
/// decoded, so that no more than the room is taken.
fn film_of(
  stack: &ResourcePackStack,
  frames: &TotemFrames,
  for_one: u64,
  left: u64,
) -> Result<(Vec<PackImage>, u64), String> {
  let files = picture_files(stack, frames)?;
  let mut film = Vec::with_capacity(files.len());
  let mut texels = 0;
  for (name, path) in files {
    let bytes =
      fs::read(&path).map_err(|e| format!("{name} cannot be read: {e}"))?;
    let (width, height) =
      picture_size(&name, &bytes).map_err(|e| e.to_string())?;
    if width.max(height) > MAX_PICTURE_SIDE {
      return Err(format!(
        "{name} is {width} by {height} texels, and a side may have \
         {MAX_PICTURE_SIDE}"
      ));
    }
    texels += u64::from(width) * u64::from(height);
    if texels > for_one {
      return Err(format!(
        "its pictures hold more than the {for_one} texels that one \
         animation may have"
      ));
    }
    if texels > left {
      return Err(format!(
        "its pictures hold more than the {left} texels that the \
         animations before it leave"
      ));
    }
    film.push(decode_image(&name, &bytes).map_err(|e| e.to_string())?);
  }
  Ok((film, texels))
}

/// The files of the pictures that `frames` names, in the order in which
/// they show, each with its name: every `.png` of a folder over all packs
/// of `stack`, by name, or the files of a list. For a file that several
/// packs have, the highest pack gives it.
///
/// # Errors
///
/// The reason, when there is no file, a listed one is in no pack, or a
/// folder cannot be listed.
fn picture_files(
  stack: &ResourcePackStack,
  frames: &TotemFrames,
) -> Result<Vec<(String, PathBuf)>, String> {
  let ids = match frames {
    TotemFrames::Item => {
      return Err("only the game's own animation shows the item".to_string());
    }
    TotemFrames::Files(ids) => ids,
    TotemFrames::Folder(id) => {
      let mut files = BTreeMap::new();
      for layer in stack.layers() {
        let listed = list_folder(layer, &id.in_pack(), PNG_ENDING)
          .map_err(|e| e.to_string())?;
        for (file, path) in listed {
          files.entry(file).or_insert(path);
        }
      }
      if files.is_empty() {
        return Err(format!("no pack has a .png file in the folder {id}"));
      }
      return Ok(files.into_iter().collect());
    }
  };
  let mut files = Vec::with_capacity(ids.len());
  for id in ids {
    let path = layer_path(stack, &id.in_pack())
      .ok_or_else(|| format!("no pack has the picture {id}"))?;
    files.push((id.to_string(), path));
  }
  if files.is_empty() {
    return Err("it lists no pictures".to_string());
  }
  Ok(files)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_pack_image::encode_png;
  use haiku_player::TotemMotion;

  /// The namespace of the owner's mod, as a folder of a pack.
  const MOD: &str = "assets/trollingofundying";

  /// The game's own namespace, as a folder of a pack.
  const OWN: &str = "assets/haiku_craft";

  /// A clean pack folder named after `name` in the temp directory, with
  /// the description file that every pack of the mod has.
  fn pack(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_totem_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    put(&dir, "pack.mcmeta", br#"{ "pack": { "description": "x" } }"#);
    dir
  }

  /// Writes `bytes` to the file `path` of the pack `dir`.
  fn put(dir: &Path, path: &str, bytes: &[u8]) {
    let file = dir.join(path);
    fs::create_dir_all(file.parent().expect("a folder"))
      .expect("make the folder");
    fs::write(&file, bytes).expect("write the file");
  }

  /// Writes a picture of `width` by `height` texels to the file `path` of
  /// the pack `dir`, every texel of the grey `grey`.
  fn paint(dir: &Path, path: &str, (width, height): (u32, u32), grey: u8) {
    let data = [grey, grey, grey, 0xFF].repeat((width * height) as usize);
    let bytes = encode_png(width, height, png::ColorType::Rgba, &data);
    put(dir, path, &bytes);
  }

  /// Writes an animation `name` of the namespace folder `space`, whose
  /// frames are the JSON value `frames`, to the pack `dir`.
  fn animate(dir: &Path, space: &str, name: &str, frames: &str) {
    let text = format!("{{ \"frames\": {frames} }}");
    let path = format!("{space}/totem_animations/{name}.json");
    put(dir, &path, text.as_bytes());
  }

  /// What the packs `dirs` bring within `for_one` and `for_all` texels.
  /// The folders are removed.
  fn load(dirs: &[PathBuf], for_one: u64, for_all: u64) -> TotemPacks {
    let stack = ResourcePackStack::new(dirs.to_vec()).expect("the packs");
    let packs = TotemPacks::within(&stack, for_one, for_all);
    for dir in dirs {
      fs::remove_dir_all(dir).expect("remove the pack folder");
    }
    packs
  }

  /// The names of the animations of `packs`, in the order of their turns.
  fn names(packs: &TotemPacks) -> Vec<&str> {
    let animations = packs.library.animations().iter();
    animations.map(|a| a.name.as_str()).collect()
  }

  /// The faults of `packs`, each as its name and its reason.
  fn faults(packs: &TotemPacks) -> Vec<String> {
    let faults = packs.library.faults().iter();
    faults.map(|f| format!("{}: {}", f.name, f.reason)).collect()
  }

  /// The greys of the pictures of the animation `name`, in their order.
  fn greys(packs: &TotemPacks, name: &str) -> Vec<u32> {
    packs.films[name]
      .iter()
      .map(|picture| picture.texel(0, 0) & 0xFF)
      .collect()
  }

  #[test]
  fn r580_the_layout_of_the_owners_pack_loads_as_it_is() {
    // The folders and files of the pack that the owner's mod brings, as
    // its README lists them. It has no textures of the game.
    let dir = pack("owner");
    put(
      &dir,
      &format!("{MOD}/totem_animations/risitas.json"),
      br#"{
        "duration_ticks": 66,
        "frames": "trollingofundying:textures/totem_animations/risitas",
        "fps": 20,
        "sound": "trollingofundying:totem_animations.risitas",
        "stop_sound_at_end": false,
        "vanilla_sound_ticks": 8,
        "alpha": 0.6,
        "motion": "vanilla_totem"
      }"#,
    );
    let frames = format!("{MOD}/textures/totem_animations/risitas");
    for (file, grey) in [("frame_0002", 20), ("frame_0001", 10)] {
      paint(&dir, &format!("{frames}/{file}.png"), (6, 8), grey);
    }
    put(&dir, &format!("{frames}/notes.txt"), b"no picture");
    put(
      &dir,
      &format!("{MOD}/sounds.json"),
      br#"{ "totem_animations.risitas": { "sounds": [
        { "name": "trollingofundying:totem_animations/risitas",
          "stream": true } ] } }"#,
    );
    let clip = format!("{MOD}/sounds/totem_animations/risitas.ogg");
    put(&dir, &clip, b"a clip");
    let clip = dir.join(clip);
    let packs = load(&[dir], FILM_TEXELS, ALL_TEXELS);
    assert_eq!(faults(&packs), Vec::<String>::new());
    assert_eq!(names(&packs), ["risitas"]);
    let animation = &packs.library.animations()[0];
    assert_eq!(animation.duration_ticks, 66);
    assert_eq!(animation.motion, TotemMotion::Flight);
    assert_eq!(animation.tracks.len(), 1);
    assert_eq!(animation.tracks[0].file, clip);
    assert_eq!(greys(&packs, "risitas"), [10, 20], "by file name");
    let first = &packs.films["risitas"][0];
    assert_eq!((first.width(), first.height()), (6, 8), "at its own size");
  }

  #[test]
  fn r580_the_higher_pack_gives_a_file_that_both_have() {
    let folder = "trollingofundying:textures/x";
    let (high, low) = (pack("high"), pack("low"));
    animate(&high, MOD, "x", &format!("\"{folder}\""));
    animate(&low, MOD, "x", "\"trollingofundying:textures/gone\"");
    animate(&low, MOD, "y", "[\"trollingofundying:textures/x/2.png\"]");
    paint(&high, &format!("{MOD}/textures/x/2.png"), (1, 1), 2);
    for (file, grey) in [("1", 101), ("2", 102), ("3", 103)] {
      let path = format!("{MOD}/textures/x/{file}.png");
      paint(&low, &path, (1, 1), grey);
    }
    let packs = load(&[high, low], FILM_TEXELS, ALL_TEXELS);
    assert_eq!(faults(&packs), Vec::<String>::new());
    assert_eq!(names(&packs), ["x", "y"]);
    assert_eq!(greys(&packs, "x"), [101, 2, 103], "over both packs");
    assert_eq!(greys(&packs, "y"), [2]);
  }

  #[test]
  fn r580_both_namespaces_and_the_older_file_count() {
    let dir = pack("spaces");
    let picture = "\"trollingofundying:textures/1.png\"";
    paint(&dir, &format!("{MOD}/textures/1.png"), (1, 1), 1);
    paint(&dir, &format!("{OWN}/textures/2.png"), (1, 1), 2);
    animate(&dir, OWN, "b", "\"haiku_craft:textures/2.png\"");
    animate(&dir, MOD, "B", picture);
    animate(&dir, MOD, "c", picture);
    let older = format!("{{ \"frames\": {picture} }}");
    put(&dir, OLDER_FILE, older.as_bytes());
    let packs = load(&[dir], FILM_TEXELS, ALL_TEXELS);
    assert_eq!(names(&packs), ["b", "c", "totem_animation"]);
    assert_eq!(greys(&packs, "b"), [2], "the game's own is kept");
    assert_eq!(faults(&packs), ["B: another animation has this name"]);
  }

  #[test]
  fn r580_what_is_broken_is_left_out_with_its_reason() {
    let dir = pack("broken");
    paint(&dir, &format!("{MOD}/textures/1.png"), (1, 1), 1);
    put(&dir, &format!("{MOD}/textures/bad.png"), b"no picture");
    paint(&dir, &format!("{MOD}/textures/long.png"), (2049, 1), 1);
    put(&dir, &format!("{MOD}/totem_animations/a.json"), b"{");
    animate(&dir, MOD, "b", "\"trollingofundying:textures/none\"");
    animate(&dir, MOD, "c", "\"trollingofundying:textures/none.png\"");
    animate(&dir, MOD, "d", "\"trollingofundying:textures/bad.png\"");
    animate(&dir, MOD, "e", "\"trollingofundying:textures/long.png\"");
    put(
      &dir,
      &format!("{MOD}/totem_animations/f.json"),
      br#"{ "frames": "trollingofundying:textures/1.png",
        "sound": "minecraft:entity.villager.celebrate" }"#,
    );
    let packs = load(&[dir], FILM_TEXELS, ALL_TEXELS);
    assert_eq!(names(&packs), ["f"], "a missing sound is no reason");
    assert_eq!(packs.films.len(), 1);
    let faults = faults(&packs);
    let wanted = [
      ("a: ", "it is not JSON"),
      ("b: ", "no pack has a .png file in the folder"),
      ("c: ", "no pack has the picture"),
      ("d: ", "is not a PNG"),
      ("e: ", "is 2049 by 1 texels"),
      ("f: ", "no pack has the sound"),
    ];
    assert_eq!(faults.len(), wanted.len(), "{faults:?}");
    for (fault, (name, reason)) in faults.iter().zip(wanted) {
      assert!(fault.starts_with(name), "{fault}");
      assert!(fault.contains(reason), "{fault}");
    }
  }

  #[test]
  fn r580_the_pictures_are_bounded_for_one_animation_and_for_all() {
    let dir = pack("bounds");
    for (file, side) in [("four", 2), ("nine", 3)] {
      let path = format!("{MOD}/textures/{file}.png");
      paint(&dir, &path, (side, side), 1);
    }
    let four = "\"trollingofundying:textures/four.png\"";
    animate(&dir, MOD, "a", four);
    animate(&dir, MOD, "b", "\"trollingofundying:textures/nine.png\"");
    animate(&dir, MOD, "c", &format!("[{four}, {four}]"));
    animate(&dir, MOD, "d", four);
    // Eight texels for one animation, and ten for all: `b` is too large,
    // and `c` finds six left.
    let packs = load(&[dir], 8, 10);
    assert_eq!(names(&packs), ["a", "d"]);
    let faults = faults(&packs);
    assert_eq!(faults.len(), 2, "{faults:?}");
    assert!(faults[0].starts_with("b: "), "{}", faults[0]);
    assert!(faults[0].contains("more than the 8 texels"), "{}", faults[0]);
    assert!(faults[1].starts_with("c: "), "{}", faults[1]);
    assert!(faults[1].contains("more than the 6 texels"), "{}", faults[1]);
  }

  #[test]
  fn r580_no_pack_brings_no_animation() {
    let stack = ResourcePackStack::new(Vec::new()).expect("no packs");
    let packs = TotemPacks::load(&stack);
    assert!(packs.films.is_empty());
    assert!(packs.library.animations().is_empty());
    assert!(packs.library.faults().is_empty());
  }
}
