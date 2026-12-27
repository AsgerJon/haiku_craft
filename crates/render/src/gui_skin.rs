//! GuiSkin: what a resource pack says about its interface pictures beside
//! the pictures themselves: how each widget is stretched, and the widths
//! of the glyphs of its font (spec 11.7.2, R569).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;

use crate::nine_slice::NineSlice;
use crate::pack_font::PackFont;
use crate::pack_image::PackImage;
use crate::resource_pack_stack::ResourcePackStack;
use crate::texture_pack_error::TexturePackError;
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What the file that describes a picture adds to the name of the
/// picture (R569).
const META_SUFFIX: &str = ".mcmeta";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The scalings of the interface pictures of a pack stack, and its font
/// (R569). The skin of no pack has neither, and the game then draws its
/// own widgets and glyphs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GuiSkin {
  /// How each interface picture is laid over a rectangle, by `UiSprite`
  /// index. A picture without a scaling is stretched as a whole.
  slices: Vec<Option<NineSlice>>,
  /// The font of the stack, or None when no pack has a font sheet.
  font: Option<PackFont>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GuiSkin {
  /// The skin of no pack: no scaling and no font.
  pub(crate) fn none() -> GuiSkin {
    GuiSkin {
      slices: vec![None; UiSprite::ALL.len()],
      font: None,
    }
  }

  /// The skin of the stack `stack`, whose interface pictures are `ui`,
  /// by `UiSprite` index. The scaling of a picture is read from the file
  /// `<picture>.mcmeta` of the pack that gives the picture.
  ///
  /// # Errors
  ///
  /// `Io` when a read fails, `Meta` for a scaling file that does not
  /// read, and `Shape` for a font sheet that is no grid of 16 by 16
  /// cells.
  ///
  /// # Panics
  ///
  /// When `ui` does not hold one entry for each `UiSprite`.
  pub(crate) fn read(
    stack: &ResourcePackStack,
    ui: &[Option<PackImage>],
  ) -> Result<GuiSkin, TexturePackError> {
    assert_eq!(ui.len(), UiSprite::ALL.len(), "one picture for each sprite");
    let mut slices = Vec::with_capacity(UiSprite::ALL.len());
    for sprite in UiSprite::ALL {
      let path = sprite.path();
      let slice = match scaling_file(stack, path)? {
        Some(meta) => NineSlice::from_meta(&meta).map_err(|reason| {
          TexturePackError::Meta {
            file: format!("{path}{META_SUFFIX}"),
            reason,
          }
        })?,
        None => None,
      };
      slices.push(slice);
    }
    let sheet = UiSprite::FontAscii;
    let font = ui[sheet.index()]
      .as_ref()
      .map(|image| {
        PackFont::of(image).ok_or_else(|| TexturePackError::Shape {
          file: sheet.path().to_string(),
          width: image.width(),
          height: image.height(),
        })
      })
      .transpose()?;
    Ok(GuiSkin { slices, font })
  }

  /// How the picture `sprite` is laid over a rectangle, or None when it
  /// is stretched as a whole.
  pub(crate) fn slice(&self, sprite: UiSprite) -> Option<NineSlice> {
    self.slices[sprite.index()]
  }

  /// The font of the pack, or None when the built-in glyphs are drawn.
  pub(crate) fn font(&self) -> Option<&PackFont> {
    self.font.as_ref()
  }
}

/// The bytes of the file that describes the picture `picture`, a path
/// from the root of a pack: the file beside the picture in the first
/// layer of `stack` that has the picture. None when no layer has the
/// picture, or that layer has no such file.
///
/// # Errors
///
/// `Io` when the read fails.
fn scaling_file(
  stack: &ResourcePackStack,
  picture: &str,
) -> Result<Option<Vec<u8>>, TexturePackError> {
  for layer in stack.layers() {
    if !layer.join(picture).is_file() {
      continue;
    }
    let path = layer.join(format!("{picture}{META_SUFFIX}"));
    if !path.is_file() {
      return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|source| TexturePackError::Io {
      path: path.clone(),
      source,
    })?;
    return Ok(Some(bytes));
  }
  Ok(None)
}

/// The RGBA bytes of a PNG of `width` by `height` texels whose texel at
/// (`x`, `y`) is `argb_at(x, y)`, as 0xAARRGGBB. For the tests of the
/// interface pictures.
#[cfg(test)]
pub(crate) fn png_of(
  width: u32,
  height: u32,
  argb_at: impl Fn(u32, u32) -> u32,
) -> Vec<u8> {
  let mut data = Vec::with_capacity((width * height * 4) as usize);
  for y in 0..height {
    for x in 0..width {
      let argb = argb_at(x, y);
      let [alpha, red, green, blue] = argb.to_be_bytes();
      data.extend_from_slice(&[red, green, blue, alpha]);
    }
  }
  crate::texture_pack_image::encode_png(
    width,
    height,
    png::ColorType::Rgba,
    &data,
  )
}

/// The texture pack of a pack folder that holds `files`, each a path
/// from the root of the pack and its bytes. The folder is made in the
/// temp directory under `name` and removed again. For the tests of the
/// interface pictures.
#[cfg(test)]
pub(crate) fn pack_of(
  name: &str,
  files: &[(&str, Vec<u8>)],
) -> Result<crate::texture_pack::TexturePack, TexturePackError> {
  let dir = std::env::temp_dir()
    .join(format!("haiku_gui_skin_{}_{name}", std::process::id()));
  if dir.exists() {
    fs::remove_dir_all(&dir).expect("clear the pack folder");
  }
  fs::create_dir_all(dir.join("assets/minecraft/textures"))
    .expect("make the textures folder");
  for (relative, bytes) in files {
    let file = dir.join(relative);
    fs::create_dir_all(file.parent().expect("a folder"))
      .expect("make the folder of the file");
    fs::write(&file, bytes).expect("write the file");
  }
  let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
  let content = haiku_content::Content::get();
  let loaded = crate::texture_pack::TexturePack::load(&stack, content);
  fs::remove_dir_all(&dir).expect("remove the pack folder");
  loaded
}

/// The texture sheet over the pack that `pack_of` makes of `files`. For
/// the tests of the interface pictures.
#[cfg(test)]
pub(crate) fn atlas_of(
  name: &str,
  files: &[(&str, Vec<u8>)],
) -> crate::texture_atlas::TextureAtlas {
  let pack = pack_of(name, files).expect("the pack loads");
  let content = haiku_content::Content::get();
  crate::texture_atlas::TextureAtlas::with_pack(content, &pack)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A scaling file of a picture of `width` by 20 units with borders of
  /// `border` units.
  fn meta(width: u32, border: u32) -> Vec<u8> {
    format!(
      "{{\"gui\": {{\"scaling\": {{\"type\": \"nine_slice\", \
       \"width\": {width}, \"height\": 20, \"border\": {border}}}}}}}"
    )
    .into_bytes()
  }

  /// A clear picture of `width` by `height` texels.
  fn clear(width: u32, height: u32) -> Vec<u8> {
    png_of(width, height, |_, _| 0)
  }

  #[test]
  fn r569_the_skin_of_no_pack_has_no_scaling_and_no_font() {
    let skin = GuiSkin::none();
    assert!(UiSprite::ALL.iter().all(|s| skin.slice(*s).is_none()));
    assert!(skin.font().is_none());
  }

  #[test]
  fn r569_a_pack_gives_the_scaling_of_a_widget_and_its_font() {
    let button = UiSprite::Button.path();
    let button_meta = format!("{button}{META_SUFFIX}");
    let slider = UiSprite::Slider.path();
    let files = vec![
      (button, clear(400, 40)),
      (button_meta.as_str(), meta(200, 3)),
      (slider, clear(400, 40)),
      (UiSprite::FontAscii.path(), clear(128, 128)),
    ];
    let pack = pack_of("scaling", &files).expect("the pack loads");
    let skin = pack.gui_skin();
    let slice = skin.slice(UiSprite::Button).expect("the button's file");
    assert_eq!(slice.width(), 200);
    assert_eq!(slice.columns(6, 1, 400)[3], 395, "a border of 3 units");
    assert!(skin.slice(UiSprite::Slider).is_none(), "no file beside it");
    assert!(skin.slice(UiSprite::Hotbar).is_none(), "no such picture");
    assert!(skin.font().is_some());
  }

  #[test]
  fn r569_a_pack_without_a_font_sheet_has_no_font() {
    let files = vec![(UiSprite::Button.path(), clear(400, 40))];
    let pack = pack_of("no_font", &files).expect("the pack loads");
    assert!(pack.gui_skin().font().is_none());
  }

  #[test]
  fn r569_a_scaling_file_that_does_not_read_stops_the_load() {
    let button = UiSprite::Button.path();
    let button_meta = format!("{button}{META_SUFFIX}");
    let files = vec![
      (button, clear(400, 40)),
      (button_meta.as_str(), b"junk".to_vec()),
    ];
    match pack_of("bad_meta", &files) {
      Err(TexturePackError::Meta { file, .. }) => {
        assert_eq!(file, button_meta);
      }
      other => panic!("expected a Meta error, got {other:?}"),
    }
  }

  #[test]
  fn r569_a_font_sheet_that_is_no_grid_stops_the_load() {
    let files = vec![(UiSprite::FontAscii.path(), clear(100, 128))];
    match pack_of("bad_font", &files) {
      Err(TexturePackError::Shape { file, width, .. }) => {
        assert_eq!(file, UiSprite::FontAscii.path());
        assert_eq!(width, 100);
      }
      other => panic!("expected a Shape error, got {other:?}"),
    }
  }

  /// Needs the owner's textures folder, which the build machine does not
  /// hold: run it with `cargo test -- --ignored`.
  #[test]
  #[ignore = "needs the textures folder of the repository"]
  fn r569_the_default_packs_give_every_interface_picture_and_the_skin() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
      .join("../../textures");
    let layers =
      vec![root.join("Faithful 32x - 26.3"), root.join("chill-pack")];
    let stack = ResourcePackStack::new(layers).expect("the default packs");
    let content = haiku_content::Content::get();
    let pack = crate::texture_pack::TexturePack::load(&stack, content)
      .expect("the stack loads");
    for sprite in UiSprite::ALL {
      assert!(pack.ui(sprite).is_some(), "{sprite:?} is missing");
    }
    let skin = pack.gui_skin();
    let button = skin.slice(UiSprite::Button).expect("the button's file");
    assert_eq!(button.width(), 200);
    let handle =
      skin.slice(UiSprite::SliderHandle).expect("the handle's file");
    assert_eq!(handle.width(), 8);
    // Faithful's capitals are five units wide, and its i is one.
    let font = skin.font().expect("Faithful has a font sheet");
    let a = font.glyph('A').expect("the sheet has an A");
    assert_eq!((a.units, a.inset), (5, 0));
    let i = font.glyph('i').expect("the sheet has an i");
    assert_eq!((i.units, i.inset), (1, 2));
    // Faithful holds 2 texels to a unit. The first slot of the player's
    // rows, at (8, 84) of the window, is slot grey in its picture.
    let window = pack.ui(UiSprite::WindowInventory).expect("the window");
    assert_eq!(window.width(), 512);
    assert_eq!(window.texel(2 * 8, 2 * 84), 0xFF_8B_8B_8B);
    assert_eq!(window.texel(2 * 8 + 31, 2 * 84 + 31), 0xFF_8B_8B_8B);
  }

  #[test]
  fn r569_a_scaling_file_without_its_picture_is_not_read() {
    // The file beside no picture is junk, and the load does not see it.
    let button_meta = format!("{}{META_SUFFIX}", UiSprite::Button.path());
    let files = vec![(button_meta.as_str(), b"junk".to_vec())];
    let pack = pack_of("lone_meta", &files).expect("the pack loads");
    assert!(pack.gui_skin().slice(UiSprite::Button).is_none());
  }
}
