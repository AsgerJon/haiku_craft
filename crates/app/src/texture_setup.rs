//! TextureSetup: the texture sheet and the mob skins of the built-in tiles
//! or of a resource pack stack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use haiku_content::{ArmorMaterial, ArmorPiece, Content, MobKind};
use haiku_game::DEFAULT_RESOURCE_PACKS;
use haiku_render::{
  ArmourLooks, ArmourTextures, PackImage, Renderer, ResourcePackStack,
  SkyArt, TextureAtlas, TexturePack,
};
use haiku_render::MobLook;

use crate::app_error::AppError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The textures of a run: the texture sheet, and the skin picture of each
/// roster mob that the pack gives (R436).
///
/// Without a pack the sheet is the built-in one, and no mob has a skin.
pub struct Textures {
  /// The texture sheet the renderer draws the tiles from.
  pub sheet: TextureAtlas,
  /// The skin picture of each mob kind the pack gives, in `MobKind::ALL`
  /// order. A kind the pack lacks has no entry and keeps its colour.
  pub mob_skins: Vec<(MobKind, PackImage)>,
  /// The texture of each armour piece and material the pack gives (R556).
  pub armour: ArmourTextures,
  /// The picture of a sheep's white wool, when the pack gives one (R557).
  pub wool: Option<PackImage>,
  /// The picture of the worn wings, when the pack gives one (R558).
  pub wings: Option<PackImage>,
  /// The pictures of the babies and of the cold and warm coats that the
  /// pack gives (R571).
  pub mob_looks: Vec<(MobLook, PackImage)>,
  /// The picture of a lamb's white wool, when the pack gives one (R571).
  pub baby_wool: Option<PackImage>,
  /// The pictures of the sky that the pack gives: the sun, the moon of
  /// each phase, and the End sky (R570). Without a pack it has none.
  pub sky: SkyArt,
  /// The pictures of worn armour that is dyed or trimmed, those that the
  /// pack gives (R565, R566).
  pub armour_looks: ArmourLooks,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The default resource pack stack as paths from the working folder: the
/// Faithful pack first, then chill-pack for the files it lacks (R195),
/// both under `textures/` (R361).
pub fn default_layers() -> Vec<PathBuf> {
  DEFAULT_RESOURCE_PACKS.iter().map(PathBuf::from).collect()
}

/// The textures of the built-in tiles, when `layers` is empty, or of the
/// resource pack stack `layers`, highest priority first, with its textures
/// in place of the built-in tiles it names (spec 11.7, R149, R195). The
/// stack also gives the skin picture of each roster mob it has (R436).
///
/// A summary goes to standard error: the folders of the stack, how many
/// tiles and interface pictures the stack replaced, and how many of its
/// files name no block or item, so a misspelt name shows as a count.
///
/// # Errors
///
/// `AppError::ResourcePack` when a pack folder cannot be read.
pub fn load_textures(
  content: &Content,
  layers: &[PathBuf],
) -> Result<Textures, AppError> {
  if layers.is_empty() {
    return Ok(Textures {
      sheet: TextureAtlas::build(content),
      mob_skins: Vec::new(),
      armour: Vec::new(),
      wool: None,
      wings: None,
      mob_looks: Vec::new(),
      baby_wool: None,
      sky: SkyArt::default(),
      armour_looks: ArmourLooks::default(),
    });
  }
  let stack = ResourcePackStack::new(layers.to_vec())
    .map_err(AppError::ResourcePack)?;
  let loaded =
    TexturePack::load(&stack, content).map_err(AppError::ResourcePack)?;
  let folders: Vec<String> = layers
    .iter()
    .map(|layer| layer.display().to_string())
    .collect();
  eprintln!(
    "haiku_craft: resource packs {}: {} tiles, {} item sprites and {} \
     interface pictures replaced; {} block files and {} item files name \
     nothing",
    folders.join(", "),
    loaded.applied(),
    loaded.sprites_applied(),
    loaded.ui_applied(),
    loaded.unmatched().len(),
    loaded.item_unmatched().len(),
  );
  let mob_skins = MobKind::ALL
    .iter()
    .filter_map(|&kind| {
      loaded.mob_skin(kind).map(|picture| (kind, picture.clone()))
    })
    .collect();
  Ok(Textures {
    sheet: TextureAtlas::with_pack(content, &loaded),
    mob_skins,
    armour: loaded.armour().to_vec(),
    wool: loaded.wool().cloned(),
    wings: loaded.wings().cloned(),
    mob_looks: loaded.mob_looks().to_vec(),
    baby_wool: loaded.baby_wool().cloned(),
    sky: loaded.sky().clone(),
    armour_looks: loaded.armour_looks().clone(),
  })
}

/// Gives each roster mob its skin from `skins` (R437, R438).
///
/// Every mob kind gets one call. A kind with no entry in `skins` is set to
/// no skin, so it keeps its colour, and a skin from an earlier pack does
/// not outlast a change of pack.
pub fn apply_mob_skins(
  renderer: &mut Renderer,
  skins: &[(MobKind, PackImage)],
) {
  for kind in MobKind::ALL {
    let picture = skins
      .iter()
      .find(|(mob, _)| *mob == kind)
      .map(|(_, picture)| picture.clone());
    renderer.set_mob_skin(kind, picture);
  }
}

/// Gives the babies and the cold and warm coats their pictures from
/// `looks`, and the lambs their wool from `baby_wool` (R571).
///
/// Every look gets one call. A look with no entry in `looks` is set to no
/// picture, so that it is drawn with a nearer picture and a picture from
/// an earlier pack does not outlast a change of pack. A picture that the
/// models do not take, since it is in no layout of its look, is named on
/// standard error and not used.
pub fn apply_mob_looks(
  renderer: &mut Renderer,
  looks: &[(MobLook, PackImage)],
  baby_wool: Option<&PackImage>,
) {
  for look in MobLook::all() {
    let picture = looks
      .iter()
      .find(|(held, _)| *held == look)
      .map(|(_, picture)| picture.clone());
    if !renderer.set_look_skin(look, picture) {
      eprintln!(
        "haiku_craft: the picture of {look:?} is in no layout of its \
         model and is not used"
      );
    }
  }
  if !renderer.set_baby_wool(baby_wool) {
    eprintln!(
      "haiku_craft: the picture of a lamb's wool is in no layout of its \
       model and is not used"
    );
  }
}

/// Gives worn armour its textures from `armour` (R556). Every piece and
/// material gets one call, and one without an entry takes the built-in
/// texture, so that none of an earlier pack stays.
pub fn apply_armour(
  renderer: &mut Renderer,
  armour: &[((ArmorPiece, ArmorMaterial), PackImage)],
) {
  for piece in ArmorPiece::ALL {
    for material in ArmorMaterial::ALL {
      let picture = armour
        .iter()
        .find(|(key, _)| *key == (piece, material))
        .map(|(_, picture)| picture.clone());
      renderer.set_armour(piece, material, picture);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::fs;
  use std::path::Path;

  use haiku_core::Rgb;
  use haiku_render::{write_png, Framebuffer, RenderSettings};

  use super::*;

  /// A pack folder `name` in the temp directory, with a 4 by 4 picture of
  /// the pig at the path the pack loader reads for it (R436).
  fn pig_pack(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_app_pig_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let folder = dir.join("assets/minecraft/textures/entity/pig");
    fs::create_dir_all(&folder).expect("make the pig folder");
    let mut picture = Framebuffer::new(4, 4);
    picture.clear(Rgb::from_hex(0xC0_30_30));
    let file = folder.join("pig_temperate.png");
    write_png(&picture, &file).expect("write the pig picture");
    dir
  }

  /// A renderer of a 4 by 4 window, which has no skin of its own.
  fn renderer() -> Renderer {
    Renderer::new(Content::get(), RenderSettings::default(), 4, 4)
  }

  #[test]
  fn no_pack_gives_the_built_in_sheet() {
    let content = Content::get();
    let textures = load_textures(content, &[]).expect("the built-in sheet");
    assert_eq!(textures.sheet, TextureAtlas::build(content));
    // R565, R566: no pictures of dyed or trimmed armour either.
    assert_eq!(textures.armour_looks, ArmourLooks::default());
  }

  #[test]
  fn a_missing_pack_folder_is_an_error() {
    let content = Content::get();
    let missing = vec![PathBuf::from("no/such/resource/pack")];
    let result = load_textures(content, &missing);
    assert!(matches!(result, Err(AppError::ResourcePack(_))));
  }

  #[test]
  fn the_default_layers_are_faithful_then_chill_pack() {
    let layers = default_layers();
    assert_eq!(
      layers,
      vec![
        PathBuf::from("textures/Faithful 32x - 26.3"),
        PathBuf::from("textures/chill-pack"),
      ]
    );
    assert!(Path::new(&layers[0]).is_relative());
  }

  #[test]
  fn with_no_pack_no_mob_gets_a_skin() {
    let textures = load_textures(Content::get(), &[]).expect("no pack");
    assert!(textures.mob_skins.is_empty(), "no pack, no skins");
    let mut renderer = renderer();
    apply_mob_skins(&mut renderer, &textures.mob_skins);
    for kind in MobKind::ALL {
      assert!(renderer.mob_skin(kind).is_none(), "{kind:?} is coloured");
    }
  }

  #[test]
  fn a_pack_with_a_pig_picture_gives_the_pig_a_skin() {
    let dir = pig_pack("setup");
    let loaded = load_textures(Content::get(), std::slice::from_ref(&dir));
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let textures = loaded.expect("the pack loads");
    let mut renderer = renderer();
    apply_mob_skins(&mut renderer, &textures.mob_skins);
    let skin = renderer.mob_skin(MobKind::Pig).expect("the pig skin");
    assert_eq!((skin.width(), skin.height()), (4, 4), "the pig picture");
    for kind in MobKind::ALL {
      if kind != MobKind::Pig {
        assert!(renderer.mob_skin(kind).is_none(), "{kind:?} is coloured");
      }
    }
  }

  #[test]
  fn leaving_the_pack_clears_the_pig_skin() {
    let dir = pig_pack("leaving");
    let loaded = load_textures(Content::get(), std::slice::from_ref(&dir));
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let textures = loaded.expect("the pack loads");
    let mut renderer = renderer();
    apply_mob_skins(&mut renderer, &textures.mob_skins);
    assert!(renderer.mob_skin(MobKind::Pig).is_some(), "the pig skin");
    let none = load_textures(Content::get(), &[]).expect("no pack");
    apply_mob_skins(&mut renderer, &none.mob_skins);
    assert!(renderer.mob_skin(MobKind::Pig).is_none(), "the pig cleared");
  }

  /// A pack folder `name` in the temp directory, with a picture of the
  /// baby pig, `side` texels square, at the path the loader reads (R571).
  fn piglet_pack(name: &str, side: u32) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_app_piglet_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let folder = dir.join("assets/minecraft/textures/entity/pig");
    fs::create_dir_all(&folder).expect("make the pig folder");
    let mut picture = Framebuffer::new(side, side);
    picture.clear(Rgb::from_hex(0xE0_A0_A0));
    let file = folder.join("pig_temperate_baby.png");
    write_png(&picture, &file).expect("write the piglet picture");
    dir
  }

  /// The look of a baby pig in the temperate coat.
  fn piglet() -> MobLook {
    MobLook {
      kind: MobKind::Pig,
      baby: true,
      coat: haiku_content::Coat::Temperate,
    }
  }

  /// The textures of the pack folder `dir`, which is removed.
  fn pack_textures(dir: &Path) -> Textures {
    let layers = [dir.to_path_buf()];
    let loaded = load_textures(Content::get(), &layers);
    fs::remove_dir_all(dir).expect("remove the pack folder");
    loaded.expect("the pack loads")
  }

  #[test]
  fn r571_a_pack_with_a_piglet_sheet_gives_the_piglet_its_look() {
    // The sheet of a piglet is 32 units wide, so 64 texels hold it twice.
    let textures = pack_textures(&piglet_pack("fits", 64));
    let mut renderer = renderer();
    apply_mob_looks(
      &mut renderer,
      &textures.mob_looks,
      textures.baby_wool.as_ref(),
    );
    let skin = renderer.look_skin(piglet()).expect("the piglet picture");
    assert_eq!((skin.width(), skin.height()), (64, 64));
    assert!(renderer.mob_skin(MobKind::Pig).is_none(), "the grown pig");
    // Leaving the pack clears the look.
    let none = load_textures(Content::get(), &[]).expect("no pack");
    apply_mob_looks(&mut renderer, &none.mob_looks, None);
    assert!(renderer.look_skin(piglet()).is_none(), "the piglet cleared");
  }

  #[test]
  fn r571_a_piglet_sheet_of_another_shape_is_read_but_not_used() {
    let textures = pack_textures(&piglet_pack("unfit", 4));
    assert_eq!(textures.mob_looks.len(), 1, "the loader reads the file");
    let mut renderer = renderer();
    apply_mob_looks(&mut renderer, &textures.mob_looks, None);
    assert!(renderer.look_skin(piglet()).is_none(), "no layout, no look");
  }

  /// A pack folder `name` in the temp directory, with a 4 by 4 picture
  /// of the sun at the path the pack loader reads for it (R570).
  fn sun_pack(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_app_sun_pack_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let folder = dir.join("assets/minecraft/textures/environment/celestial");
    fs::create_dir_all(&folder).expect("make the celestial folder");
    let mut picture = Framebuffer::new(4, 4);
    picture.clear(Rgb::from_hex(0xFF_F0_C0));
    let file = folder.join("sun.png");
    write_png(&picture, &file).expect("write the sun picture");
    dir
  }

  #[test]
  fn r570_with_no_pack_the_sky_has_no_picture() {
    let textures = load_textures(Content::get(), &[]).expect("no pack");
    assert_eq!(textures.sky, SkyArt::default());
  }

  #[test]
  fn r570_a_pack_with_a_sun_picture_gives_the_sky_its_picture() {
    let dir = sun_pack("setup");
    let loaded = load_textures(Content::get(), std::slice::from_ref(&dir));
    fs::remove_dir_all(&dir).expect("remove the pack folder");
    let textures = loaded.expect("the pack loads");
    assert_ne!(textures.sky, SkyArt::default(), "the sun's picture");
    // The renderer takes the art, and the art of no pack after it.
    let mut renderer = renderer();
    renderer.set_sky_art(textures.sky);
    renderer.set_sky_art(SkyArt::default());
  }
}
