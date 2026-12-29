//! Screenshot: writes a framebuffer as an 8-bit RGB PNG (Spec 12.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::path::Path;

use png::{BitDepth, ColorType, Encoder, EncodingError};

use crate::framebuffer::Framebuffer;
use crate::screenshot_error::ScreenshotError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Writes the colour buffer of `fb` to `path` as an RGB PNG.
///
/// The PNG is encoded in memory first, so a failed encode never leaves
/// a partly written file behind. The parent directory must exist.
///
/// # Errors
///
/// Returns `ScreenshotError::Encode` when the encoder rejects the image
/// (for example a zero size), and `ScreenshotError::Io` when the file
/// cannot be written.
pub fn write_png(
  fb: &Framebuffer,
  path: &Path,
) -> Result<(), ScreenshotError> {
  let bytes = encode_rgb(fb.width, fb.height, &fb.rgb8())
    .map_err(|err| encode_error(path, err))?;
  fs::write(path, &bytes).map_err(|source| ScreenshotError::Io {
    path: path.to_path_buf(),
    source,
  })
}

/// The bytes of an RGB PNG of `width` by `height` pixels with the colours
/// `rgb`, red, green and blue row by row from the top.
///
/// # Errors
///
/// The error of the encoder when it rejects the image.
pub(crate) fn encode_rgb(
  width: u32,
  height: u32,
  rgb: &[u8],
) -> Result<Vec<u8>, EncodingError> {
  let mut bytes: Vec<u8> = Vec::new();
  let mut encoder = Encoder::new(&mut bytes, width, height);
  encoder.set_color(ColorType::Rgb);
  encoder.set_depth(BitDepth::Eight);
  let mut writer = encoder.write_header()?;
  writer.write_image_data(rgb)?;
  writer.finish()?;
  Ok(bytes)
}

/// Maps a PNG encoder error, keeping I/O failures as I/O errors.
fn encode_error(path: &Path, err: EncodingError) -> ScreenshotError {
  match err {
    EncodingError::IoError(source) => ScreenshotError::Io {
      path: path.to_path_buf(),
      source,
    },
    other => ScreenshotError::Encode(other.to_string()),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::Rgb;
  use std::path::PathBuf;

  /// The PNG file signature, the first eight bytes of every PNG (R121).
  const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

  fn scratch_path(name: &str) -> PathBuf {
    let dir = std::env::temp_dir();
    dir.join(format!("haiku_render_{}_{name}", std::process::id()))
  }

  #[test]
  fn writes_a_png_with_the_signature() {
    let mut fb = Framebuffer::new(2, 2);
    fb.clear(Rgb::from_hex(0x40_80_C0));
    let path = scratch_path("signature.png");
    write_png(&fb, &path).expect("a 2 by 2 PNG should write");
    let bytes = fs::read(&path).expect("the written PNG should read");
    assert_eq!(&bytes[..8], &PNG_SIGNATURE);
    fs::remove_file(&path).expect("the test PNG should be removable");
  }

  #[test]
  fn missing_directory_is_an_io_error() {
    let fb = Framebuffer::new(1, 1);
    let path = scratch_path("no_such_dir").join("shot.png");
    let err = write_png(&fb, &path).expect_err("the write must fail");
    assert!(matches!(err, ScreenshotError::Io { .. }), "{err:?}");
  }
}
