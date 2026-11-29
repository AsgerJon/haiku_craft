//! TexturePackImage: decodes one block texture into one atlas tile.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Display;

use crate::pack_image::PackImage;
use crate::texture_atlas::TILE_SIDE;
use crate::texture_pack_error::TexturePackError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The widest texture the loader reads, in texels (R149). It bounds the
/// memory one texture can take.
const MAX_SIDE: u32 = 512;

/// The number of colour channels of an RGBA texel.
const RGBA: usize = 4;

/// The widest or tallest interface picture the loader reads, in texels. It
/// bounds the memory one picture can take, and is checked before the decode
/// buffer is made (R195).
const MAX_PICTURE_SIDE: u32 = 2048;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The 16 by 16 texels of the tile for the PNG `bytes`, as 0xAARRGGBB.
///
/// A texture of side `16 * k`, with `k` a power of two, is averaged down
/// `k` by `k` texels at a time, so 32 texels become 16. A texture taller
/// than it is wide is a strip of square frames, and its first frame is
/// used (R149). Greyscale textures are read as grey, and the alpha of a
/// texture without one is 255.
///
/// # Errors
///
/// `Png` when the bytes are not a PNG, `Colour` for a colour type the
/// loader does not read, and `Shape` when the size is not one it reads.
pub(crate) fn decode_tile(
  file: &str,
  bytes: &[u8],
) -> Result<Vec<u32>, TexturePackError> {
  let mut decoder = png::Decoder::new(bytes);
  decoder.set_transformations(png::Transformations::normalize_to_color8());
  let mut reader =
    decoder.read_info().map_err(|err| png_error(file, err))?;
  let mut buf = vec![0_u8; reader.output_buffer_size()];
  let info = reader
    .next_frame(&mut buf)
    .map_err(|err| png_error(file, err))?;
  let (width, height) = (info.width, info.height);
  check_shape(file, width, height)?;
  let channels = channels_of(file, info.color_type)?;
  let factor = width / TILE_SIDE;
  let mut out = Vec::with_capacity((TILE_SIDE * TILE_SIDE) as usize);
  for ty in 0..TILE_SIDE {
    for tx in 0..TILE_SIDE {
      let mut sums = [0_u32; RGBA];
      for dy in 0..factor {
        for dx in 0..factor {
          let x = (tx * factor + dx) as usize;
          let y = (ty * factor + dy) as usize;
          let at = y * info.line_size + x * channels;
          let texel = texel_of(&buf[at..at + channels]);
          for (sum, value) in sums.iter_mut().zip(texel) {
            *sum += u32::from(value);
          }
        }
      }
      out.push(average(sums, factor * factor));
    }
  }
  Ok(out)
}

/// The picture of the PNG `bytes` at the size of its file, as 0xAARRGGBB.
/// The greyscale and alpha rules are those of `decode_tile`, but no shape
/// rule applies: an interface picture keeps its own size (R195).
///
/// # Errors
///
/// `Png` when the bytes are not a PNG and `Colour` for a colour type the
/// loader does not read.
pub(crate) fn decode_image(
  file: &str,
  bytes: &[u8],
) -> Result<PackImage, TexturePackError> {
  let mut decoder = png::Decoder::new(bytes);
  decoder.set_transformations(png::Transformations::normalize_to_color8());
  let mut reader =
    decoder.read_info().map_err(|err| png_error(file, err))?;
  let (width, height) = (reader.info().width, reader.info().height);
  check_picture_size(file, width, height)?;
  let mut buf = vec![0_u8; reader.output_buffer_size()];
  let info = reader
    .next_frame(&mut buf)
    .map_err(|err| png_error(file, err))?;
  let channels = channels_of(file, info.color_type)?;
  let mut texels = Vec::with_capacity((width * height) as usize);
  for y in 0..info.height as usize {
    for x in 0..info.width as usize {
      let at = y * info.line_size + x * channels;
      let texel = texel_of(&buf[at..at + channels]);
      texels.push(argb(texel));
    }
  }
  Ok(PackImage::new(info.width, info.height, texels))
}

/// Checks that an interface picture of `width` by `height` texels is not
/// empty and fits within `MAX_PICTURE_SIDE` on each side (R195).
///
/// # Errors
///
/// `Shape` for a picture outside those sides.
fn check_picture_size(
  file: &str,
  width: u32,
  height: u32,
) -> Result<(), TexturePackError> {
  let fits = (1..=MAX_PICTURE_SIDE).contains(&width)
    && (1..=MAX_PICTURE_SIDE).contains(&height);
  if fits {
    return Ok(());
  }
  Err(TexturePackError::Shape {
    file: file.to_string(),
    width,
    height,
  })
}

/// The 0xAARRGGBB value of one `[red, green, blue, alpha]` texel.
fn argb(texel: [u8; RGBA]) -> u32 {
  let [red, green, blue, alpha] = texel.map(u32::from);
  (alpha << 24) | (red << 16) | (green << 8) | blue
}

/// The error for a PNG that `file` holds and the decoder rejects.
fn png_error(file: &str, err: impl Display) -> TexturePackError {
  TexturePackError::Png {
    file: file.to_string(),
    reason: err.to_string(),
  }
}

/// Checks that a texture of `width` by `height` texels is one the loader
/// reads: a square of `16 * k` texels with `k` a power of two, at most
/// `MAX_SIDE` wide, or a strip of such squares (R149).
///
/// # Errors
///
/// `Shape` for any other size.
fn check_shape(
  file: &str,
  width: u32,
  height: u32,
) -> Result<(), TexturePackError> {
  let ratio = width / TILE_SIDE;
  let square = (TILE_SIDE..=MAX_SIDE).contains(&width)
    && width.is_multiple_of(TILE_SIDE)
    && ratio.is_power_of_two();
  let strip = height >= width && height.is_multiple_of(width);
  if square && strip {
    return Ok(());
  }
  Err(TexturePackError::Shape {
    file: file.to_string(),
    width,
    height,
  })
}

/// The number of channels of a decoded texture of colour type `color`.
///
/// # Errors
///
/// `Colour` for a palette or any other colour type the loader does not
/// read. The normalising decode expands palettes, so this is a guard.
fn channels_of(
  file: &str,
  color: png::ColorType,
) -> Result<usize, TexturePackError> {
  match color {
    png::ColorType::Grayscale => Ok(1),
    png::ColorType::GrayscaleAlpha => Ok(2),
    png::ColorType::Rgb => Ok(3),
    png::ColorType::Rgba => Ok(4),
    _ => Err(TexturePackError::Colour {
      file: file.to_string(),
    }),
  }
}

/// The `[red, green, blue, alpha]` values of one decoded texel.
///
/// `px` holds one, two, three, or four channels, as `channels_of` gives.
fn texel_of(px: &[u8]) -> [u8; RGBA] {
  match px.len() {
    1 => [px[0], px[0], px[0], u8::MAX],
    2 => [px[0], px[0], px[0], px[1]],
    3 => [px[0], px[1], px[2], u8::MAX],
    _ => [px[0], px[1], px[2], px[3]],
  }
}

/// The averaged texel of `count` summed texels, rounded to the nearest,
/// as 0xAARRGGBB.
fn average(sums: [u32; RGBA], count: u32) -> u32 {
  let mut channel = [0_u32; RGBA];
  for (out, sum) in channel.iter_mut().zip(sums) {
    *out = (sum + count / 2) / count;
  }
  let [red, green, blue, alpha] = channel;
  (alpha << 24) | (red << 16) | (green << 8) | blue
}

/// A PNG of `width` by `height` texels with `data` as its pixels.
///
/// `data` holds the channels of `color`, row by row.
#[cfg(test)]
pub(crate) fn encode_png(
  width: u32,
  height: u32,
  color: png::ColorType,
  data: &[u8],
) -> Vec<u8> {
  let mut out = Vec::new();
  {
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(color);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("the header writes");
    writer.write_image_data(data).expect("the pixels write");
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A square of `side` texels, every texel `px`, as RGBA bytes.
  fn solid_rgba(side: u32, px: [u8; RGBA]) -> Vec<u8> {
    (0..side * side).flat_map(|_| px).collect()
  }

  #[test]
  fn rgba_tile_is_read_as_it_is() {
    let bytes = encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &solid_rgba(16, [0x10, 0x20, 0x30, 0xFF]),
    );
    let tile = decode_tile("a.png", &bytes).expect("the tile decodes");
    assert_eq!(tile.len(), 256);
    assert!(tile.iter().all(|&t| t == 0xFF10_2030));
  }

  #[test]
  fn transparent_texels_stay_holes() {
    let bytes = encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &solid_rgba(16, [0, 0, 0, 0]),
    );
    let tile = decode_tile("leaf.png", &bytes).expect("the tile decodes");
    assert!(tile.iter().all(|&t| t >> 24 == 0));
  }

  #[test]
  fn greyscale_tile_is_read_as_grey_and_opaque() {
    let data = vec![0x40_u8; 256];
    let bytes = encode_png(16, 16, png::ColorType::Grayscale, &data);
    let tile = decode_tile("grey.png", &bytes).expect("the tile decodes");
    assert!(tile.iter().all(|&t| t == 0xFF40_4040));
  }

  #[test]
  fn a_32_texel_tile_is_averaged_down_to_16() {
    // Columns alternate white and black, so each 2 by 2 block averages to
    // (255 + 0 + 255 + 0) / 4, which rounds to 128.
    let mut data = Vec::new();
    for _y in 0..32 {
      for x in 0..32 {
        let v = if x % 2 == 0 { 0xFF } else { 0x00 };
        data.extend_from_slice(&[v, v, v, 0xFF]);
      }
    }
    let bytes = encode_png(32, 32, png::ColorType::Rgba, &data);
    let tile = decode_tile("wide.png", &bytes).expect("the tile decodes");
    assert_eq!(tile.len(), 256);
    assert!(tile.iter().all(|&t| t == 0xFF80_8080));
  }

  #[test]
  fn a_strip_of_frames_uses_its_first_frame() {
    let mut data = solid_rgba(16, [0xFF, 0x00, 0x00, 0xFF]);
    data.extend(solid_rgba(16, [0x00, 0x00, 0xFF, 0xFF]));
    let bytes = encode_png(16, 32, png::ColorType::Rgba, &data);
    let tile = decode_tile("water.png", &bytes).expect("the strip decodes");
    assert!(tile.iter().all(|&t| t == 0xFFFF_0000));
  }

  #[test]
  fn a_texture_of_the_wrong_size_is_refused() {
    let bytes = encode_png(
      24,
      24,
      png::ColorType::Rgba,
      &solid_rgba(24, [0, 0, 0, 0xFF]),
    );
    let result = decode_tile("odd.png", &bytes);
    assert!(matches!(
      result,
      Err(TexturePackError::Shape {
        width: 24,
        height: 24,
        ..
      })
    ));
  }

  #[test]
  fn bytes_that_are_not_a_png_are_refused() {
    let result = decode_tile("junk.png", b"not a png at all");
    assert!(matches!(result, Err(TexturePackError::Png { .. })));
  }

  #[test]
  fn an_interface_picture_keeps_its_own_size() {
    let data = vec![0x80_u8; 182 * 22 * 4];
    let bytes = encode_png(182, 22, png::ColorType::Rgba, &data);
    let image = decode_image("hotbar.png", &bytes).expect("it decodes");
    assert_eq!(image.width(), 182);
    assert_eq!(image.height(), 22);
    assert_eq!(image.texel(181, 21), 0x80_80_80_80);
  }

  #[test]
  fn an_interface_picture_past_the_size_cap_is_refused() {
    let width = MAX_PICTURE_SIDE + 1;
    let data = vec![0_u8; width as usize * 4];
    let bytes = encode_png(width, 1, png::ColorType::Rgba, &data);
    let result = decode_image("wide.png", &bytes);
    assert!(matches!(result, Err(TexturePackError::Shape { .. })));
  }
}
