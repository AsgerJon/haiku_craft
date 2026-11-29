//! ResourcePackStack: the resource packs in use, layered so that the first
//! pack with a file gives that file (spec 11.7.3, R195).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::PathBuf;

use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_source::TEXTURES_FOLDER;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The resource packs in use, highest priority first (spec 11.7.3, R195).
///
/// A file of a folder is taken from the first pack that has it, so a pack
/// placed first overrides the packs after it, and a later pack fills any
/// gap the earlier ones leave. The default stack is Faithful first with
/// chill-pack under it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResourcePackStack {
  /// The pack folders, highest priority first.
  layers: Vec<PathBuf>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ResourcePackStack {
  /// The stack of the pack folders `layers`, highest priority first.
  ///
  /// An empty list is the stack with no packs, which gives the built-in
  /// art.
  ///
  /// # Errors
  ///
  /// `Io` when a layer cannot be read, `NotAPack` when a layer is not a
  /// folder, and `NoTextures` when a layer has no textures folder.
  pub fn new(
    layers: Vec<PathBuf>,
  ) -> Result<ResourcePackStack, TexturePackError> {
    for layer in &layers {
      let meta =
        fs::metadata(layer).map_err(|source| TexturePackError::Io {
          path: layer.clone(),
          source,
        })?;
      if !meta.is_dir() {
        return Err(TexturePackError::NotAPack {
          path: layer.clone(),
        });
      }
      if !layer.join(TEXTURES_FOLDER).is_dir() {
        return Err(TexturePackError::NoTextures {
          path: layer.clone(),
        });
      }
    }
    Ok(ResourcePackStack { layers })
  }

  /// The pack folders, highest priority first.
  pub fn layers(&self) -> &[PathBuf] {
    &self.layers
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn an_empty_stack_has_no_layers() {
    let stack = ResourcePackStack::new(Vec::new()).expect("empty stack");
    assert!(stack.layers().is_empty());
  }

  #[test]
  fn a_missing_layer_is_an_io_error() {
    let missing = PathBuf::from("no/such/resource/pack/layer");
    let result = ResourcePackStack::new(vec![missing]);
    assert!(matches!(result, Err(TexturePackError::Io { .. })));
  }
}
