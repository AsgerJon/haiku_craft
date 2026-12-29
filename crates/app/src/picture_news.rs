//! PictureNews: what the thread of the world pictures has found (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::SystemTime;

use haiku_render::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// By what a file is known to be the one that was read: when it was last
/// changed, and how many bytes it has.
pub type PictureStamp = (SystemTime, u64);

/// The picture of a world that is another one than the list has.
#[derive(Debug)]
pub struct PictureNews {
  /// The folder of the world.
  pub folder: String,
  /// The picture and the stamp of its file, or None when the world has no
  /// picture, or none that can be read.
  pub picture: Option<(PictureStamp, PackImage)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
