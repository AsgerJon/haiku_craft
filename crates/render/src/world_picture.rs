//! The pictures of the saved worlds in the list of worlds (R606): how one
//! is made from a frame, written, read and scaled to its place.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;
use crate::screenshot::encode_rgb;
use crate::screenshot_error::ScreenshotError;
use crate::texture_pack_error::TexturePackError;
use crate::texture_pack_image::decode_image;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width and the height of the picture of a world in pixels, 16 to 9.
/// APPROX: our own size, that of its place in the list at GUI scale 4.
pub(crate) const PICTURE_SIZE: (u32, u32) = (256, 144);

/// The shape of the picture of a world, width to height.
const SHAPE: (u32, u32) = (16, 9);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The picture of a world from a frame of `size` (width, height) pixels,
/// whose colour at column `x` and row `y` is `colour_at(x, y)`, with the
/// top byte left out. It is cut to 16 to 9 from the middle and scaled to
/// `PICTURE_SIZE` by averages, so that no edge in it is jagged.
///
/// # Panics
///
/// When a side of the frame is zero.
pub(crate) fn picture_of<F>(size: (u32, u32), colour_at: F) -> PackImage
where
  F: Fn(u32, u32) -> u32,
{
  let ((left, top), cut) = middle(size);
  let texels =
    averaged(cut, PICTURE_SIZE, |x, y| colour_at(left + x, top + y));
  PackImage::new(PICTURE_SIZE.0, PICTURE_SIZE.1, texels)
}

/// The colours of `picture` scaled to `size` (width, height) pixels by
/// averages, row by row from the top, as opaque 0xAARRGGBB.
///
/// # Panics
///
/// When a side of `size` is zero.
pub(crate) fn scaled(picture: &PackImage, size: (u32, u32)) -> Vec<u32> {
  let from = (picture.width(), picture.height());
  let texels = picture.texels();
  averaged(from, size, |x, y| texels[(y * from.0 + x) as usize])
}

/// The bytes of the file that keeps `picture`: an RGB PNG.
///
/// # Errors
///
/// `ScreenshotError::Encode` when the encoder rejects the picture.
pub fn encode_world_picture(
  picture: &PackImage,
) -> Result<Vec<u8>, ScreenshotError> {
  let rgb: Vec<u8> = picture
    .texels()
    .iter()
    .flat_map(|texel| [16, 8, 0].map(|shift| (texel >> shift) as u8))
    .collect();
  encode_rgb(picture.width(), picture.height(), &rgb)
    .map_err(|err| ScreenshotError::Encode(err.to_string()))
}

/// The picture of a world from `bytes`, those of the file `file`. A PNG of
/// another size, which the player may have put there, is cut and scaled as
/// a frame is.
///
/// # Errors
///
/// The errors of a picture of a resource pack: bytes that are no PNG, a
/// colour type that is not read, and a side past 2048 pixels, which is
/// refused before anything is decoded.
pub fn decode_world_picture(
  file: &str,
  bytes: &[u8],
) -> Result<PackImage, TexturePackError> {
  let read = decode_image(file, bytes)?;
  let size = (read.width(), read.height());
  if size == PICTURE_SIZE {
    return Ok(read);
  }
  Ok(picture_of(size, |x, y| read.texel(x, y)))
}

/// The largest part of a frame of `size` in the shape of a picture that
/// lies in its middle: its left and top, and its width and height.
fn middle((wide, high): (u32, u32)) -> ((u32, u32), (u32, u32)) {
  assert!(wide > 0 && high > 0, "a picture is made of a frame");
  let (cut_wide, cut_high) = if wide * SHAPE.1 > high * SHAPE.0 {
    (high * SHAPE.0 / SHAPE.1, high)
  } else {
    (wide, wide * SHAPE.1 / SHAPE.0)
  };
  let cut = (cut_wide.max(1), cut_high.max(1));
  (((wide - cut.0) / 2, (high - cut.1) / 2), cut)
}

/// The colours `colour_at(x, y)` of a picture of `from` (width, height)
/// scaled to `to`: each colour of the result is the mean of the area of the
/// source that lies under it, with the parts of the texels at its edge. It
/// is opaque whatever the source is.
fn averaged<F>(from: (u32, u32), to: (u32, u32), colour_at: F) -> Vec<u32>
where
  F: Fn(u32, u32) -> u32,
{
  assert!(to.0 > 0 && to.1 > 0, "a picture is scaled to some size");
  let whole = u64::from(from.0) * u64::from(from.1);
  let mut out = Vec::with_capacity(to.0 as usize * to.1 as usize);
  for row in 0..to.1 {
    for column in 0..to.0 {
      let mut sums = [0_u64; 3];
      for (y, high) in parts_under(row, from.1, to.1) {
        for (x, wide) in parts_under(column, from.0, to.0) {
          let colour = colour_at(x, y);
          let weight = u64::from(high) * u64::from(wide);
          for (sum, shift) in sums.iter_mut().zip([16, 8, 0]) {
            *sum += u64::from((colour >> shift) & 0xFF) * weight;
          }
        }
      }
      let [red, green, blue] =
        sums.map(|sum| ((sum + whole / 2) / whole) as u32);
      out.push(0xFF_00_00_00 | (red << 16) | (green << 8) | blue);
    }
  }
  out
}

/// The texels of a side of `from` that lie under texel `at` of the same
/// side scaled to `to`, each with the length of it that does. The lengths
/// are in parts of a texel of the source, `to` to one, and add up to
/// `from`.
fn parts_under(
  at: u32,
  from: u32,
  to: u32,
) -> impl Iterator<Item = (u32, u32)> {
  let (start, end) = (at * from, (at + 1) * from);
  let first = start / to;
  let past = end.div_ceil(to);
  (first..past).map(move |texel| {
    let low = start.max(texel * to);
    let high = end.min((texel + 1) * to);
    (texel, high - low)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r606_a_frame_is_cut_to_16_to_9_from_its_middle() {
    assert_eq!(middle((1920, 1080)), ((0, 0), (1920, 1080)));
    assert_eq!(middle((1000, 1000)), ((0, 219), (1000, 562)));
    assert_eq!(middle((4000, 900)), ((1200, 0), (1600, 900)));
    assert_eq!(middle((1, 1)), ((0, 0), (1, 1)));
  }

  #[test]
  fn r606_the_parts_under_a_texel_add_up_to_its_area() {
    // Three texels become two: one and a half lie under each.
    let under = |at: u32| parts_under(at, 3, 2).collect::<Vec<_>>();
    assert_eq!(under(0), [(0, 2), (1, 1)]);
    assert_eq!(under(1), [(1, 1), (2, 2)]);
    // Two become three.
    let under = |at: u32| parts_under(at, 2, 3).collect::<Vec<_>>();
    assert_eq!(under(0), [(0, 2)]);
    assert_eq!(under(1), [(0, 1), (1, 1)]);
    assert_eq!(under(2), [(1, 2)]);
  }

  #[test]
  fn r606_a_picture_is_scaled_by_averages() {
    // A white and a black column side by side become one grey one.
    let bars = PackImage::new(2, 1, vec![0xFF_FF_FF_FF, 0xFF_00_00_00]);
    assert_eq!(scaled(&bars, (1, 1)), [0xFF_80_80_80]);
    assert_eq!(
      scaled(&bars, (4, 1)),
      [0xFF_FF_FF_FF, 0xFF_FF_FF_FF, 0xFF_00_00_00, 0xFF_00_00_00]
    );
    // One colour stays what it is at any size, and alpha is left out.
    let plain = PackImage::new(3, 2, vec![0x00_12_34_56; 6]);
    assert_eq!(scaled(&plain, (5, 7)), vec![0xFF_12_34_56; 35]);
  }

  #[test]
  fn r606_a_picture_is_the_middle_of_the_frame_at_its_own_size() {
    // A frame of twice the width: red at the sides and blue between them.
    let side = |x: u32| !(256..768).contains(&x);
    let colour = |x: u32, _: u32| if side(x) { 0xFF_00_00 } else { 0xFF };
    let picture = picture_of((1024, 288), colour);
    let size = (picture.width(), picture.height());
    assert_eq!(size, PICTURE_SIZE);
    assert!(picture.texels().iter().all(|&t| t == 0xFF_00_00_FF));
  }

  #[test]
  fn r606_a_picture_is_read_as_it_was_written() {
    let texels: Vec<u32> = (0..PICTURE_SIZE.0 * PICTURE_SIZE.1)
      .map(|i| 0xFF_00_00_00 | (i.wrapping_mul(2_654_435_761) >> 8))
      .collect();
    let picture = PackImage::new(PICTURE_SIZE.0, PICTURE_SIZE.1, texels);
    let bytes = encode_world_picture(&picture).expect("it is written");
    let read = decode_world_picture("thumbnail.png", &bytes);
    assert_eq!(read.expect("it is read"), picture);
  }

  #[test]
  fn r606_a_picture_of_another_size_is_fitted_and_a_broken_one_refused() {
    let small = PackImage::new(4, 4, vec![0xFF_10_20_30; 16]);
    let bytes = encode_world_picture(&small).expect("it is written");
    let read = decode_world_picture("a", &bytes).expect("it is read");
    assert_eq!((read.width(), read.height()), PICTURE_SIZE);
    assert!(read.texels().iter().all(|&t| t == 0xFF_10_20_30));
    assert!(decode_world_picture("b", b"no picture").is_err());
    let half = &bytes[..bytes.len() / 2];
    assert!(decode_world_picture("c", half).is_err());
    // A side past the cap is refused by the header alone.
    let wide = PackImage::new(4096, 1, vec![0xFF_00_00_00; 4096]);
    let bytes = encode_world_picture(&wide).expect("it is written");
    assert!(decode_world_picture("d", &bytes).is_err());
  }
}
