//! The pictures of joined glass that a resource pack brings (R615).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;

use haiku_content::Content;

use crate::glass_art::{glass_kinds, GLASS_SETS};
use crate::glass_picture::GLASS_PICTURES;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_tile;
use crate::texture_pack_source::{first_layer, layer_file, BLOCK_FOLDER};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of the pictures of joined glass, from the root of a pack. Each
/// kind of glass has a folder in it with the name of its block, which holds
/// `0.png` to `46.png` and the rules `<block>.properties` and
/// `<pane>.properties`. A pack that keeps them elsewhere has none for us
/// (APPROX).
const GLASS_FOLDER: &str = "assets/minecraft/optifine/ctm/glass";

/// The namespace that the rules may write before the name of a block.
const NAMESPACE: &str = "minecraft:";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The 47 tiles of each kind of glass, by the sets of `glass_kinds` and the
/// numbers of `GlassPicture`, or None for a kind without files in the packs.
pub(crate) type GlassTable = Vec<Option<Vec<Vec<u32>>>>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The pictures of joined glass that the packs of `stack` bring.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
pub(crate) fn read_glass(
  stack: &ResourcePackStack,
  content: &Content,
) -> Result<GlassTable, TexturePackError> {
  let name = |kind| content.blocks.def(content.blocks.id(kind)).name;
  (0..GLASS_SETS)
    .map(|set| {
      let (block, pane) = glass_kinds(set);
      read_set(stack, name(block), pane.map(name))
    })
    .collect()
}

/// The pictures of the glass `block` and its `pane`, from the first pack
/// that has rules for them, or None when it does not bring the 47 pictures
/// that are expected.
///
/// Rules that say anything else than those of the Faithful pack are not
/// followed: such glass has the made pictures (`joined_pictures`). So has
/// the glass of a pack above the one with the rules, or a window would not
/// look like the block it is made of.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn read_set(
  stack: &ResourcePackStack,
  block: &str,
  pane: Option<&str>,
) -> Result<Option<Vec<Vec<u32>>>, TexturePackError> {
  let folder = format!("{GLASS_FOLDER}/{block}");
  let rules = format!("{folder}/{block}.properties");
  let Some(place) = first_layer(stack, &rules) else {
    return Ok(None);
  };
  let own = first_layer(stack, &format!("{BLOCK_FOLDER}/{block}.png"));
  if own.is_some_and(|own| own < place) {
    return Ok(None);
  }
  let pack = ResourcePackStack::new(vec![stack.layers()[place].clone()])?;
  let expected = match layer_file(&pack, &rules)? {
    Some(bytes) => is_expected(&bytes, block, false),
    None => false,
  };
  if !expected {
    return Ok(None);
  }
  // A pane shows the pictures of its glass, and needs no rules of its own.
  if let Some(pane) = pane {
    let rules = format!("{folder}/{pane}.properties");
    if let Some(bytes) = layer_file(&pack, &rules)? {
      if !is_expected(&bytes, pane, true) {
        return Ok(None);
      }
    }
  }
  let mut pictures = Vec::with_capacity(GLASS_PICTURES);
  for number in 0..GLASS_PICTURES {
    let file = format!("{folder}/{number}.png");
    let Some(bytes) = layer_file(&pack, &file)? else {
      return Ok(None);
    };
    pictures.push(decode_tile(&file, &bytes)?);
  }
  Ok(Some(pictures))
}

/// Whether the rules in `bytes` say that `block` shows the pictures 0 to 46
/// as the glass beside it asks for, on its `sides` alone or on every face,
/// and nothing else.
fn is_expected(bytes: &[u8], block: &str, sides: bool) -> bool {
  let text = String::from_utf8_lossy(bytes);
  let said: BTreeMap<&str, &str> = text
    .lines()
    .map(str::trim)
    .filter(|line| !line.is_empty() && !line.starts_with('#'))
    .map(|line| line.split_once('=').unwrap_or((line, "")))
    .map(|(key, value)| (key.trim(), value.trim()))
    .map(|(key, value)| (key, value.trim_start_matches(NAMESPACE)))
    .collect();
  let mut expected = BTreeMap::from([
    ("matchBlocks", block),
    ("method", "ctm"),
    ("tiles", "0-46"),
  ]);
  if sides {
    expected.insert("faces", "sides");
  }
  said == expected
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_pack_image::encode_png;
  use crate::texture_pack_source::TEXTURES_FOLDER;
  use std::fs;
  use std::path::{Path, PathBuf};

  /// The rules of clear glass and of its pane, as Faithful has them.
  const RULES: &str = "matchBlocks=glass\nmethod=ctm\ntiles=0-46";
  const PANE_RULES: &str =
    "matchBlocks=glass_pane\nmethod=ctm\ntiles=0-46\nfaces=sides";

  /// A PNG of 16 by 16 texels of the grey `shade`.
  fn grey(shade: u8) -> Vec<u8> {
    encode_png(16, 16, png::ColorType::Grayscale, &[shade; 256])
  }

  /// A pack folder named after `name` in the temp directory, with an empty
  /// textures folder.
  fn pack_folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_glass_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    fs::create_dir_all(dir.join(TEXTURES_FOLDER)).expect("a folder");
    dir
  }

  /// Writes the pictures of clear glass into `dir`, picture `n` of the grey
  /// `n`, with the rules `rules` and those of the pane.
  fn add_glass(dir: &Path, rules: &str) {
    let folder = dir.join(GLASS_FOLDER).join("glass");
    fs::create_dir_all(&folder).expect("a folder");
    fs::write(folder.join("glass.properties"), rules).expect("rules");
    fs::write(folder.join("glass_pane.properties"), PANE_RULES)
      .expect("rules");
    for number in 0..47_u8 {
      fs::write(folder.join(format!("{number}.png")), grey(number))
        .expect("a picture");
    }
  }

  /// What the stack of `dirs` brings, whose folders are removed.
  fn read(dirs: &[PathBuf]) -> GlassTable {
    let stack = ResourcePackStack::new(dirs.to_vec()).expect("the packs");
    let table = read_glass(&stack, Content::get());
    for dir in dirs {
      fs::remove_dir_all(dir).expect("remove the pack folder");
    }
    table.expect("the glass reads")
  }

  #[test]
  fn r615_the_rules_of_the_faithful_pack_are_known() {
    let said = |rules: &str, block, sides| {
      is_expected(rules.as_bytes(), block, sides)
    };
    assert!(said(RULES, "glass", false));
    assert!(said(PANE_RULES, "glass_pane", true));
    assert!(!said(RULES, "red_stained_glass", false), "another block");
    assert!(!said(PANE_RULES, "glass_pane", false), "sides alone");
    let long = "# glass\r\nmatchBlocks = minecraft:glass\r\n\r\n\
                method=ctm\r\ntiles=0-46\r\n";
    assert!(said(long, "glass", false), "notes and spaces say nothing");
    for other in [
      "matchBlocks=glass\nmethod=random\ntiles=0-46",
      "matchBlocks=glass\nmethod=ctm\ntiles=0-11",
      "matchBlocks=glass\nmethod=ctm\ntiles=0-46\nbiomes=desert",
      "matchBlocks=glass\nmethod=ctm\ntiles=0-46\nnonsense",
      "",
    ] {
      assert!(!said(other, "glass", false), "{other}");
    }
    assert!(!is_expected(&[0xFF, 0xFE, 0], "glass", false), "no text");
  }

  #[test]
  fn r615_a_pack_gives_its_47_pictures() {
    let dir = pack_folder("whole");
    add_glass(&dir, RULES);
    let table = read(&[dir]);
    assert_eq!(table.len(), GLASS_SETS);
    let glass = table[0].as_ref().expect("clear glass has pictures");
    assert_eq!(glass.len(), GLASS_PICTURES);
    for (number, tile) in glass.iter().enumerate() {
      let grey = number as u32 * 0x0001_0101 + 0xFF00_0000;
      assert!(tile.iter().all(|&texel| texel == grey), "{number}");
    }
    assert!(table[1..].iter().all(Option::is_none), "no other glass");
  }

  #[test]
  fn r615_what_is_not_expected_is_left_alone() {
    let odd = pack_folder("odd_rules");
    add_glass(&odd, "matchBlocks=glass\nmethod=horizontal\ntiles=0-3");
    assert!(read(&[odd])[0].is_none(), "another way to join");
    let pane = pack_folder("odd_pane");
    add_glass(&pane, RULES);
    let rules = pane.join(GLASS_FOLDER).join("glass/glass_pane.properties");
    fs::write(rules, "method=fixed").expect("rules");
    assert!(read(&[pane])[0].is_none(), "another rule for the pane");
    let short = pack_folder("one_missing");
    add_glass(&short, RULES);
    fs::remove_file(short.join(GLASS_FOLDER).join("glass/30.png"))
      .expect("remove a picture");
    assert!(read(&[short])[0].is_none(), "a picture is missing");
  }

  #[test]
  fn r615_the_pictures_go_with_the_glass_of_their_own_pack() {
    let pair = |name: &str| {
      let plain = pack_folder(&format!("{name}_plain"));
      let block = plain.join(BLOCK_FOLDER);
      fs::create_dir_all(&block).expect("a folder");
      fs::write(block.join("glass.png"), grey(9)).expect("a picture");
      let joined = pack_folder(&format!("{name}_joined"));
      add_glass(&joined, RULES);
      (plain, joined)
    };
    let (plain, joined) = pair("above");
    assert!(read(&[joined, plain])[0].is_some(), "the pack with the files");
    let (plain, joined) = pair("below");
    assert!(read(&[plain, joined])[0].is_none(), "other glass over it");
  }

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r615_the_faithful_pack_brings_every_kind_of_glass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures");
    let faithful = root.join("Faithful 32x - 26.3");
    let stack = ResourcePackStack::new(vec![faithful]).expect("the pack");
    let table = read_glass(&stack, Content::get()).expect("it reads");
    assert!(table.iter().all(Option::is_some));
  }
}
