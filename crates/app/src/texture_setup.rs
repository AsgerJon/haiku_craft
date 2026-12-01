//! TextureSetup: the texture sheet of the built-in tiles or of a resource
//! pack stack.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use haiku_content::Content;
use haiku_game::DEFAULT_RESOURCE_PACKS;
use haiku_render::{ResourcePackStack, TextureAtlas, TexturePack};

use crate::app_error::AppError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The default resource pack stack as paths from the working folder: the
/// Faithful pack first, then chill-pack for the files it lacks (R195),
/// both under `textures/` (R361).
pub fn default_layers() -> Vec<PathBuf> {
  DEFAULT_RESOURCE_PACKS.iter().map(PathBuf::from).collect()
}

/// The texture sheet of the built-in tiles, when `layers` is empty, or of
/// the resource pack stack `layers`, highest priority first, with its
/// textures in place of the built-in tiles it names (spec 11.7, R149,
/// R195).
///
/// A summary goes to standard error: the folders of the stack, how many
/// tiles and interface pictures the stack replaced, and how many of its
/// files name no block or item, so a misspelt name shows as a count.
///
/// # Errors
///
/// `AppError::ResourcePack` when a pack folder cannot be read.
pub fn texture_sheet(
  content: &Content,
  layers: &[PathBuf],
) -> Result<TextureAtlas, AppError> {
  if layers.is_empty() {
    return Ok(TextureAtlas::build(content));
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
  Ok(TextureAtlas::with_pack(content, &loaded))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use super::*;

  #[test]
  fn no_pack_gives_the_built_in_sheet() {
    let content = Content::get();
    let sheet = texture_sheet(content, &[]).expect("the built-in sheet");
    assert_eq!(sheet, TextureAtlas::build(content));
  }

  #[test]
  fn a_missing_pack_folder_is_an_error() {
    let content = Content::get();
    let missing = vec![PathBuf::from("no/such/resource/pack")];
    let result = texture_sheet(content, &missing);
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
}
