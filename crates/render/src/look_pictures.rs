//! The pictures of the looks of the creatures in a resource pack stack:
//! the baby sheets, the cold and warm coats (R571), and the brown and the
//! young mooshrooms (R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Coat, MobKind};

use crate::armour_sheet::laid_over;
use crate::mob_look::MobLook;
use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_image;
use crate::texture_pack_source::layer_file;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The pack folder of the mob pictures (R436).
const MOB_FOLDER: &str = "assets/minecraft/textures/entity";

/// The baby sheet of each kind that wears no coat, under `MOB_FOLDER`
/// (APPROX: each is the baby of the picture that the grown creature
/// takes, R436, so the tabby kitten, the brown foal and so on).
const BABY_FILES: [(MobKind, &str); 10] = [
  (MobKind::Sheep, "sheep/sheep_baby.png"),
  (MobKind::Villager, "villager/villager_baby.png"),
  (MobKind::Wolf, "wolf/wolf_baby.png"),
  (MobKind::Cat, "cat/cat_tabby_baby.png"),
  (MobKind::Horse, "horse/horse_brown_baby.png"),
  (MobKind::Rabbit, "rabbit/rabbit_brown_baby.png"),
  (MobKind::Fox, "fox/fox_baby.png"),
  (MobKind::Armadillo, "armadillo/armadillo_baby.png"),
  (MobKind::Llama, "llama/llama_brown_baby.png"),
  (MobKind::Camel, "camel/camel_baby.png"),
];

/// The clothes of a baby villager of the plains, laid out as the baby
/// villager's own sheet (APPROX: every baby villager wears them, as every
/// grown one wears those of the plains, R557).
const BABY_CLOTHES: &str =
  "assets/minecraft/textures/entity/villager/baby/plains.png";

/// The sheet of a lamb's white wool in a pack.
const BABY_WOOL_FILE: &str =
  "assets/minecraft/textures/entity/sheep/sheep_wool_baby.png";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The file of the picture of `look` under `MOB_FOLDER`, or None for a
/// look that has no file: a coat on a kind that wears none, and a grown
/// creature of such a kind, whose file is the kind's own (R436).
///
/// The pig, the cow and the chicken have a file for each coat and age,
/// named by the coat, as `cow/cow_cold_baby.png`. Those of the mooshroom
/// lie beside the cow's and are named by its colour, as
/// `cow/mooshroom_red_baby.png` (R596).
pub(crate) fn look_file(look: MobLook) -> Option<String> {
  let age = if look.baby { "_baby" } else { "" };
  if Coat::worn_by(look.kind) {
    let name = look.kind.name();
    let coat = look.coat.name();
    return Some(format!("{name}/{name}_{coat}{age}.png"));
  }
  if look.kind == MobKind::Mooshroom {
    let colour = match look.coat {
      Coat::Brown => Coat::Brown.name(),
      _ => "red",
    };
    return Some(format!("cow/mooshroom_{colour}{age}.png"));
  }
  if !look.baby || look.coat != Coat::Temperate {
    return None;
  }
  BABY_FILES
    .iter()
    .find(|(kind, _)| *kind == look.kind)
    .map(|(_, file)| (*file).to_string())
}

/// The picture of each look of `MobLook::all` that the stack `stack` has a
/// file for, each from the first pack of the stack that has it (R571). A
/// look whose file no pack has is left out, and is then drawn with a
/// nearer picture (`MobLook::nearest`).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture the loader
/// cannot read.
///
/// # Panics
///
/// When a look with a model names no file.
pub(crate) fn read_looks(
  stack: &ResourcePackStack,
) -> Result<Vec<(MobLook, PackImage)>, TexturePackError> {
  let mut looks = Vec::new();
  for look in MobLook::all() {
    let path = look_file(look)
      .unwrap_or_else(|| panic!("the look {look:?} names no file"));
    let file = format!("{MOB_FOLDER}/{path}");
    let Some(bytes) = layer_file(stack, &file)? else {
      continue;
    };
    let picture = decode_image(&file, &bytes)?;
    let picture = if look.kind == MobKind::Villager {
      dressed(stack, picture)?
    } else {
      picture
    };
    looks.push((look, picture));
  }
  Ok(looks)
}

/// The baby villager `bare` with the clothes of the plains laid over it,
/// or as it is when the stack has no such clothes or they are of another
/// size (R557 does the same for the grown villager).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
fn dressed(
  stack: &ResourcePackStack,
  bare: PackImage,
) -> Result<PackImage, TexturePackError> {
  let Some(bytes) = layer_file(stack, BABY_CLOTHES)? else {
    return Ok(bare);
  };
  let clothes = decode_image(BABY_CLOTHES, &bytes)?;
  let size = |p: &PackImage| (p.width(), p.height());
  if size(&bare) == size(&clothes) {
    Ok(laid_over(&bare, &clothes))
  } else {
    Ok(bare)
  }
}

/// The picture of a lamb's white wool in the stack `stack`, or None when
/// no pack has it (R571).
///
/// # Errors
///
/// `Io` when a read fails, and the decode errors of a picture.
pub(crate) fn read_baby_wool(
  stack: &ResourcePackStack,
) -> Result<Option<PackImage>, TexturePackError> {
  match layer_file(stack, BABY_WOOL_FILE)? {
    Some(bytes) => Ok(Some(decode_image(BABY_WOOL_FILE, &bytes)?)),
    None => Ok(None),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::PathBuf;

  use haiku_core::Rgb;

  use super::*;
  use crate::framebuffer::Framebuffer;
  use crate::screenshot::write_png;

  /// A pack folder `name` in the temp directory, with a 4 by 4 picture in
  /// `colour` at each of the paths `files` from the root of the pack.
  fn pack(name: &str, files: &[(&str, u32)]) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_look_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    for (relative, colour) in files {
      let file = dir.join(relative);
      fs::create_dir_all(file.parent().expect("a folder"))
        .expect("make the folder of the picture");
      let mut picture = Framebuffer::new(4, 4);
      picture.clear(Rgb::from_hex(*colour));
      write_png(&picture, &file).expect("write the picture");
    }
    dir
  }

  /// What `read` gives for the pack folder `dir`, which is removed.
  fn with_pack<T>(
    dir: PathBuf,
    read: impl Fn(&ResourcePackStack) -> Result<T, TexturePackError>,
  ) -> T {
    let stack = ResourcePackStack::new(vec![dir.clone()]);
    let got = stack.and_then(|stack| read(&stack));
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    got.expect("the pack reads")
  }

  #[test]
  fn r571_every_look_with_a_model_names_one_file() {
    let looks = MobLook::all();
    let files: Vec<String> = looks
      .iter()
      .map(|&look| look_file(look).expect("a look has a file"))
      .collect();
    for (index, file) in files.iter().enumerate() {
      assert!(!files[..index].contains(file), "{file} is named twice");
    }
    let calf = MobLook {
      kind: MobKind::Cow,
      baby: true,
      coat: Coat::Cold,
    };
    let file = look_file(calf).expect("a calf has a file");
    assert_eq!(file, "cow/cow_cold_baby.png");
    let hen = MobLook {
      kind: MobKind::Chicken,
      baby: false,
      coat: Coat::Warm,
    };
    let file = look_file(hen).expect("a hen has a file");
    assert_eq!(file, "chicken/chicken_warm.png");
    let kitten = MobLook {
      kind: MobKind::Cat,
      baby: true,
      coat: Coat::Temperate,
    };
    let file = look_file(kitten).expect("a kitten has a file");
    assert_eq!(file, "cat/cat_tabby_baby.png");
  }

  #[test]
  fn r596_the_pictures_of_a_mooshroom_lie_beside_those_of_the_cow() {
    for (baby, coat, want) in [
      (false, Coat::Brown, "cow/mooshroom_brown.png"),
      (true, Coat::Temperate, "cow/mooshroom_red_baby.png"),
      (true, Coat::Brown, "cow/mooshroom_brown_baby.png"),
    ] {
      let kind = MobKind::Mooshroom;
      let look = MobLook { kind, baby, coat };
      assert_eq!(look_file(look).as_deref(), Some(want));
    }
  }

  #[test]
  fn r571_the_loader_reads_the_looks_the_pack_has_and_no_other() {
    let dir = pack(
      "looks",
      &[
        ("assets/minecraft/textures/entity/cow/cow_warm.png", 0x80_40_20),
        ("assets/minecraft/textures/entity/fox/fox_baby.png", 0xE0_80_20),
        ("assets/minecraft/textures/entity/fox/fox.png", 0x10_10_10),
      ],
    );
    let looks = with_pack(dir, read_looks);
    let found: Vec<MobLook> = looks.iter().map(|(look, _)| *look).collect();
    let cow = MobLook {
      kind: MobKind::Cow,
      baby: false,
      coat: Coat::Warm,
    };
    let cub = MobLook {
      kind: MobKind::Fox,
      baby: true,
      coat: Coat::Temperate,
    };
    assert_eq!(found, [cow, cub]);
    assert_eq!(looks[0].1.texel(0, 0), 0xFF_80_40_20);
    assert_eq!(looks[1].1.texel(3, 3), 0xFF_E0_80_20);
  }

  #[test]
  fn r571_a_baby_villager_wears_the_clothes_of_the_plains() {
    let dir = pack(
      "clothes",
      &[
        (
          "assets/minecraft/textures/entity/villager/villager_baby.png",
          0x10_20_30,
        ),
        (BABY_CLOTHES, 0xA0_B0_C0),
      ],
    );
    let looks = with_pack(dir, read_looks);
    assert_eq!(looks.len(), 1);
    assert_eq!(looks[0].0.kind, MobKind::Villager);
    // The test clothes are solid, so they cover the whole villager.
    assert_eq!(looks[0].1.texel(1, 2), 0xFF_A0_B0_C0);
  }

  #[test]
  fn r571_the_wool_of_a_lamb_is_read_when_the_pack_has_it() {
    let woolly = pack("wool", &[(BABY_WOOL_FILE, 0xF0_F0_F0)]);
    let wool = with_pack(woolly, read_baby_wool).expect("the wool");
    assert_eq!((wool.width(), wool.height()), (4, 4));
    let without = pack("no_wool", &[(BABY_CLOTHES, 0x00_00_00)]);
    assert!(with_pack(without, read_baby_wool).is_none());
  }
}
