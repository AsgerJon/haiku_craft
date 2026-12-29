//! TexturePackError: why a resource pack cannot be read (spec 11.7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;
use std::io;
use std::path::PathBuf;

use crate::texture_pack_source::TEXTURES_FOLDER;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why a resource pack cannot be read (spec 11.7, R149).
#[derive(Debug)]
pub enum TexturePackError {
  /// The path is not a folder.
  NotAPack {
    /// The path that was given.
    path: PathBuf,
  },
  /// The folder has no textures folder and no folder of the totem
  /// animations (R580), so it is not a pack (R195).
  NoTextures {
    /// The folder that was read.
    path: PathBuf,
  },
  /// A file or folder could not be read.
  Io {
    /// The path that failed.
    path: PathBuf,
    /// The reason the read failed.
    source: io::Error,
  },
  /// A texture file is not a PNG the loader can read.
  Png {
    /// The file name in the block textures folder.
    file: String,
    /// The reason the PNG could not be read.
    reason: String,
  },
  /// A texture is not a square whose side is a power of two times 16,
  /// up to 512 wide, or a strip of such squares (R149).
  Shape {
    /// The file name in the block textures folder.
    file: String,
    /// The width of the texture in texels.
    width: u32,
    /// The height of the texture in texels.
    height: u32,
  },
  /// The file beside a picture does not read: the animation of a moving
  /// texture (R556) or the scaling of an interface picture (R569).
  Meta {
    /// The file, from the root of the pack.
    file: String,
    /// The reason it could not be read.
    reason: String,
  },
  /// A texture uses a colour type the loader does not read.
  Colour {
    /// The file name in the block textures folder.
    file: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for TexturePackError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      TexturePackError::NotAPack { path } => {
        write!(f, "{} is not a folder", path.display())
      }
      TexturePackError::NoTextures { path } => {
        write!(
          f,
          "{} has no {TEXTURES_FOLDER} folder and no totem animations",
          path.display()
        )
      }
      TexturePackError::Io { path, source } => {
        write!(f, "{}: {source}", path.display())
      }
      TexturePackError::Png { file, reason } => {
        write!(f, "{file} is not a PNG the loader reads: {reason}")
      }
      TexturePackError::Shape {
        file,
        width,
        height,
      } => {
        write!(
          f,
          "{file} is {width} by {height} texels; a texture must be a \
           square of 16 times a power of two, up to 512 wide, or a \
           strip of such squares"
        )
      }
      TexturePackError::Meta { file, reason } => {
        write!(f, "{file} does not read: {reason}")
      }
      TexturePackError::Colour { file } => {
        write!(f, "{file} uses a colour type the loader does not read")
      }
    }
  }
}

impl std::error::Error for TexturePackError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn shape_error_names_the_file_and_its_size() {
    let err = TexturePackError::Shape {
      file: "stone.png".to_string(),
      width: 24,
      height: 24,
    };
    let text = err.to_string();
    assert!(text.starts_with("stone.png is 24 by 24 texels"));
  }
}
