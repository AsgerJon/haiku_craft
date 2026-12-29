//! The pictures of the story of the dragon: that of the crystals, of the
//! figures on the island and of her fireballs (docs/dragon_design.md, 6, 7.1
//! and 14.5; R641). She herself has none since R649: all that is on her is
//! worked out.
//!
//! Each has a sheet of so many units, and a pack draws it a whole number of
//! times as fine. Without a pack there is a plain one of each (own art), so
//! what draws them always has a picture.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::skin::Skin;
use crate::skin_key::SkinKey;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_image;
use crate::texture_pack_source::layer_file;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The keys of these pictures.
pub(crate) const FIGHT: [SkinKey; 3] =
  [SkinKey::Crystal, SkinKey::Shade, SkinKey::Ball];

/// The pack folder of the pictures.
const FOLDER: &str = "assets/minecraft/textures/entity";

/// The frames of a crystal without a pack (APPROX, R641).
const PLAIN_FRAME: u32 = 0xFF_C4_DC_F0;

/// The core of a crystal without a pack, and the veins in it (APPROX,
/// R641).
const PLAIN_CORE: [u32; 2] = [0xFF_B4_5A_E8, 0xFF_F0_C0_FF];

/// A figure of the island without a pack (APPROX, R641).
const PLAIN_SHADE: u32 = 0xFF_12_10_18;

/// A fireball without a pack, from its middle outward (APPROX, R641).
const PLAIN_BALL: [u32; 3] = [0xFF_FF_E8_FF, 0xFF_D8_78_FF, 0xFF_7A_2A_A8];

/// The texel of a hole.
const HOLE: u32 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The width and the height of the sheet of `key` in units.
///
/// # Panics
///
/// When `key` is no picture of the story of the dragon.
pub(crate) fn sheet_of(key: SkinKey) -> (u32, u32) {
  match key {
    SkinKey::Crystal => (128, 64),
    SkinKey::Shade => (64, 32),
    SkinKey::Ball => (16, 16),
    _ => panic!("{key:?} is no picture of the story of the dragon"),
  }
}

/// Whether `picture` is a whole number of times as large as the sheet of
/// `key`.
///
/// # Panics
///
/// As `sheet_of`.
pub(crate) fn fits(key: SkinKey, picture: &PackImage) -> bool {
  let (width, height) = sheet_of(key);
  let fine = picture.width() / width;
  let size = (picture.width(), picture.height());
  fine > 0 && size == (width * fine, height * fine)
}

/// Whether `picture`, which fits its sheet, can show what it is for. A
/// crystal without holes in its frame hides its core, and a figure whose
/// limbs lie elsewhere in the sheet floats without them. Such a picture is
/// of another layout (APPROX, R641).
fn shows(key: SkinKey, picture: &PackImage) -> bool {
  let fine = picture.width() / sheet_of(key).0;
  let solid =
    |x: u32, y: u32| Skin::is_solid(picture.texel(x * fine, y * fine));
  match key {
    // The middle of the front of the frame, and of that of the core.
    SkinKey::Crystal => !solid(24, 24) && solid(88, 24),
    // The brow on the front of the head, and the front of a limb. Below the
    // brow the mouth may be a hole, through which one sees the jaw.
    SkinKey::Shade => solid(12, 10) && solid(58, 16),
    _ => true,
  }
}

/// The pictures that the stack `stack` has, each from the first pack that
/// has it in the layout of its sheet. A pack that has it in another one is
/// passed over, and the packs below it are asked. One that no pack has so is
/// left out, and the plain one is drawn.
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture the loader
/// cannot read.
pub(crate) fn read_fight(
  stack: &ResourcePackStack,
) -> Result<Vec<(SkinKey, PackImage)>, TexturePackError> {
  let mut pictures = Vec::new();
  for (key, name) in [
    (SkinKey::Crystal, "end_crystal/end_crystal.png"),
    (SkinKey::Shade, "enderman/enderman.png"),
    (SkinKey::Ball, "enderdragon/dragon_fireball.png"),
  ] {
    let file = format!("{FOLDER}/{name}");
    for layer in stack.layers() {
      let pack = ResourcePackStack::new(vec![layer.clone()])?;
      let Some(bytes) = layer_file(&pack, &file)? else {
        continue;
      };
      let picture = decode_image(&file, &bytes)?;
      if fits(key, &picture) && shows(key, &picture) {
        pictures.push((key, picture));
        break;
      }
    }
  }
  Ok(pictures)
}

/// The picture of `key` without a pack, one texel to a unit (own art).
///
/// # Panics
///
/// As `sheet_of`.
pub(crate) fn plain_picture(key: SkinKey) -> PackImage {
  let (width, height) = sheet_of(key);
  let paint: fn(u32, u32) -> u32 = match key {
    SkinKey::Crystal => plain_crystal,
    SkinKey::Ball => plain_ball,
    _ => plain_shade,
  };
  let texels = (0..width * height)
    .map(|i| paint(i % width, i / width))
    .collect();
  PackImage::new(width, height, texels)
}

/// The plain crystal: squares with an open middle for the frame in the left
/// half of the sheet, and the core with its veins in the right one.
fn plain_crystal(x: u32, y: u32) -> u32 {
  if x < 64 {
    let edge = |a: u32| matches!(a % 16, 0 | 15);
    return if edge(x) || edge(y) { PLAIN_FRAME } else { HOLE };
  }
  let vein = (x * 5 + y * 3) % 11 < 2;
  PLAIN_CORE[usize::from(vein)]
}

/// The plain figure is of one colour everywhere.
fn plain_shade(_x: u32, _y: u32) -> u32 {
  PLAIN_SHADE
}

/// The plain fireball: a disc that is brighter toward its middle.
fn plain_ball(x: u32, y: u32) -> u32 {
  // Twice the distance of the middle of the texel from that of the sheet,
  // squared.
  let far = |a: u32| (2 * a + 1).abs_diff(16).pow(2);
  match far(x) + far(y) {
    0..=20 => PLAIN_BALL[0],
    21..=60 => PLAIN_BALL[1],
    61..=130 => PLAIN_BALL[2],
    _ => HOLE,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::{Path, PathBuf};

  use haiku_core::Rgb;

  use super::*;
  use crate::dragon_net::Rect;
  use crate::framebuffer::Framebuffer;
  use crate::screenshot::write_png;

  #[test]
  fn r641_a_picture_fits_that_is_a_whole_number_of_sheets() {
    let sized = |w: u32, h: u32| {
      PackImage::new(w, h, vec![PLAIN_SHADE; (w * h) as usize])
    };
    assert!(fits(SkinKey::Crystal, &sized(128, 64)));
    assert!(!fits(SkinKey::Crystal, &sized(192, 96)));
    assert!(!fits(SkinKey::Crystal, &sized(64, 32)));
    assert!(!fits(SkinKey::Crystal, &sized(128, 128)));
    assert!(fits(SkinKey::Crystal, &sized(256, 128)));
    assert!(!fits(SkinKey::Shade, &sized(64, 64)));
    // A crystal and a figure of one solid colour are of another layout: the
    // first has a frame like a box.
    assert!(!shows(SkinKey::Crystal, &sized(128, 64)));
    assert!(shows(SkinKey::Shade, &sized(64, 32)));
  }

  #[test]
  fn r641_a_figure_may_have_a_hole_for_its_mouth_but_needs_its_limbs() {
    let with_hole = |(u, v, wide, high): Rect| {
      let texels = (0..64 * 32_u32)
        .map(|i| {
          let (x, y) = (i % 64, i / 64);
          let (columns, rows) = (u..u + wide, v..v + high);
          if columns.contains(&x) && rows.contains(&y) {
            HOLE
          } else {
            PLAIN_SHADE
          }
        })
        .collect();
      PackImage::new(64, 32, texels)
    };
    // The two lowest rows of the front of the head, as Faithful has it.
    assert!(shows(SkinKey::Shade, &with_hole((8, 14, 8, 2))));
    assert!(!shows(SkinKey::Shade, &with_hole((56, 0, 8, 32))));
  }

  #[test]
  fn r641_the_plain_pictures_are_in_the_layout_of_their_sheets() {
    for key in FIGHT {
      let plain = plain_picture(key);
      assert!(fits(key, &plain) && shows(key, &plain), "{key:?}");
    }
    let ball = plain_picture(SkinKey::Ball);
    assert_eq!(ball.texel(0, 0), HOLE);
    assert_eq!(ball.texel(8, 7), PLAIN_BALL[0]);
    assert_eq!(ball.texel(2, 8), PLAIN_BALL[2]);
  }

  #[test]
  #[should_panic(expected = "is no picture of the story of the dragon")]
  fn r641_the_wings_of_the_player_have_no_sheet_here() {
    sheet_of(SkinKey::Wings);
  }

  /// The place of a pack folder for the test `name`, with nothing there.
  fn cleared(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_fight_{name}_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    dir
  }

  /// Writes a picture of one colour at `name` below the pack folder `dir`.
  fn write(dir: &Path, name: &str, size: (u32, u32)) {
    let file = dir.join(FOLDER).join(name);
    let folder = file.parent().expect("a folder");
    fs::create_dir_all(folder).expect("make the folder of the picture");
    let mut picture = Framebuffer::new(size.0, size.1);
    picture.clear(Rgb::from_hex(0x20_30_40));
    write_png(&picture, &file).expect("write the picture");
  }

  #[test]
  fn r641_a_pack_gives_the_pictures_that_are_in_their_layout() {
    let dir = cleared("pack");
    // Hers is not read any more (R649).
    write(&dir, "enderdragon/dragon.png", (256, 256));
    write(&dir, "enderdragon/dragon_fireball.png", (32, 32));
    write(&dir, "enderman/enderman.png", (64, 48));
    write(&dir, "end_crystal/end_crystal.png", (128, 64));
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let read = read_fight(&stack).expect("the pictures are read");
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let keys: Vec<SkinKey> = read.iter().map(|(key, _)| *key).collect();
    assert_eq!(keys, [SkinKey::Ball], "the others are left out");
    assert_eq!(read[0].1.texel(30, 7), 0xFF_20_30_40);
  }

  #[test]
  fn r641_a_pack_below_gives_what_the_one_above_has_in_another_layout() {
    let [above, below] = ["above", "below"].map(cleared);
    write(&above, "enderdragon/dragon_fireball.png", (32, 32));
    write(&above, "enderman/enderman.png", (64, 48));
    write(&below, "enderdragon/dragon_fireball.png", (16, 16));
    write(&below, "enderman/enderman.png", (128, 64));
    let stack = ResourcePackStack::new(vec![above.clone(), below.clone()])
      .expect("two packs");
    let read = read_fight(&stack).expect("the pictures are read");
    for dir in [above, below] {
      fs::remove_dir_all(&dir).expect("remove the pack folder");
    }
    let found: Vec<(SkinKey, u32)> =
      read.iter().map(|(key, image)| (*key, image.width())).collect();
    assert_eq!(found, [(SkinKey::Shade, 128), (SkinKey::Ball, 32)]);
  }

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r641_the_packs_of_the_owner_give_all_three_pictures() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../textures");
    let faithful = root.join("Faithful 32x - 26.3");
    let chill = root.join("chill-pack");
    // Crystal and figure of chill-pack are in another layout, so with it
    // above the other pack those two come from below it.
    for (layers, wide) in [
      (vec![faithful.clone()], [256, 128, 32]),
      (vec![faithful.clone(), chill.clone()], [256, 128, 32]),
      (vec![chill, faithful], [256, 128, 16]),
    ] {
      let stack = ResourcePackStack::new(layers).expect("the packs");
      let read = read_fight(&stack).expect("the pictures are read");
      let keys: Vec<SkinKey> = read.iter().map(|(key, _)| *key).collect();
      assert_eq!(keys, FIGHT);
      let widths: Vec<u32> =
        read.iter().map(|(_, image)| image.width()).collect();
      assert_eq!(widths, wide);
    }
  }
}
