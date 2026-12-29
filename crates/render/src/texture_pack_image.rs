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

/// The narrowest texture the loader reads, in texels (R149).
const MIN_SIDE: u32 = 16;

/// The number of colour channels of an RGBA texel.
const RGBA: usize = 4;

/// The widest or tallest interface picture the loader reads, in texels. It
/// bounds the memory one picture can take, and is checked before the decode
/// buffer is made (R195).
pub(crate) const MAX_PICTURE_SIDE: u32 = 2048;

/// The most texels a strip of frames may hold, and the most that the tiles
/// of its frames may hold together, as a narrow frame still becomes a
/// whole tile. It bounds the memory one strip can take, and is checked
/// before the decode buffer is made. A strip has no cap on its height
/// alone: the flow strip of a pack with tiles of 64 texels is 128 by 4096
/// (R564, APPROX: our own budget, 128 frames of the widest texture, 32
/// frames of the widest flow strip, or 32768 tiles).
const MAX_STRIP_TEXELS: u64 = 1 << 25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The texels of the tile for the PNG `bytes`, as 0xAARRGGBB: the first of
/// `decode_frames`.
///
/// # Errors
///
/// As `decode_frames`.
pub(crate) fn decode_tile(
  file: &str,
  bytes: &[u8],
) -> Result<Vec<u32>, TexturePackError> {
  let mut frames = decode_frames(file, bytes)?;
  Ok(frames.swap_remove(0))
}

/// The tiles of the PNG `bytes`, as 0xAARRGGBB, from the top down. A
/// texture taller than it is wide is a strip of square frames, and each
/// frame is one tile (R149, R556); any other texture is one tile.
///
/// A texture as wide as a tile is read texel by texel. A wider one, always
/// by a power of two, is averaged down, and one 16 texels wide shows each
/// texel as a square of `TILE_SIDE / 16` texels (R556). Greyscale textures
/// are read as grey, and the alpha of a texture without one is 255.
///
/// # Errors
///
/// `Png` when the bytes are not a PNG, `Colour` for a colour type the
/// loader does not read, and `Shape` when the size is not one it reads.
pub(crate) fn decode_frames(
  file: &str,
  bytes: &[u8],
) -> Result<Vec<Vec<u32>>, TexturePackError> {
  let picture = decode_strip(file, bytes)?;
  let (width, height) = (picture.width(), picture.height());
  check_shape(file, width, height)?;
  Ok(
    (0..height / width)
      .map(|frame| tile_of(&picture, (0, frame * width, width, width)))
      .collect(),
  )
}

/// The tile that shows the part `(x, y, width, height)` of `picture`, in
/// texels, stretched over the whole tile (R556). Each texel of the tile is
/// the average of the texels it covers, or the one texel it lies in.
///
/// # Panics
///
/// When the part is empty or reaches outside the picture.
pub(crate) fn tile_of(
  picture: &PackImage,
  part: (u32, u32, u32, u32),
) -> Vec<u32> {
  let (x0, y0, width, height) = part;
  assert!(width > 0 && height > 0, "an empty part of a picture");
  let span = |at: u32, size: u32| -> (u32, u32) {
    let lo = at * size / TILE_SIDE;
    let hi = ((at + 1) * size / TILE_SIDE).max(lo + 1);
    (lo, hi)
  };
  let mut out = Vec::with_capacity((TILE_SIDE * TILE_SIDE) as usize);
  for ty in 0..TILE_SIDE {
    let (top, bottom) = span(ty, height);
    for tx in 0..TILE_SIDE {
      let (left, right) = span(tx, width);
      let covered = (top..bottom)
        .flat_map(|y| (left..right).map(move |x| (x, y)))
        .map(|(x, y)| picture.texel(x0 + x, y0 + y));
      out.push(average(covered));
    }
  }
  out
}

/// The average of `texels`, each 0xAARRGGBB, rounded to the nearest. The
/// colour of a texel counts by its alpha, so the colour under a hole does
/// not darken the edge of a leaf (R556).
///
/// # Panics
///
/// When there are no texels.
pub(crate) fn average(texels: impl Iterator<Item = u32>) -> u32 {
  let mut sums = [0_u32; 3];
  let (mut alpha, mut count) = (0, 0);
  for texel in texels {
    let weight = texel >> 24;
    for (sum, shift) in sums.iter_mut().zip([16, 8, 0]) {
      *sum += ((texel >> shift) & 0xFF) * weight;
    }
    alpha += weight;
    count += 1;
  }
  assert!(count > 0, "the average of no texels");
  if alpha == 0 {
    return 0;
  }
  let [red, green, blue] = sums.map(|sum| (sum + alpha / 2) / alpha);
  let mean = (alpha + count / 2) / count;
  (mean << 24) | (red << 16) | (green << 8) | blue
}

/// The picture of the PNG `bytes` at the size of its file, as 0xAARRGGBB.
/// The greyscale and alpha rules are those of `decode_tile`, but no shape
/// rule applies: an interface picture keeps its own size (R195).
///
/// # Errors
///
/// `Png` when the bytes are not a PNG, `Colour` for a colour type the
/// loader does not read, and `Shape` for a picture that is empty or has a
/// side past `MAX_PICTURE_SIDE`.
pub(crate) fn decode_image(
  file: &str,
  bytes: &[u8],
) -> Result<PackImage, TexturePackError> {
  decode_within(file, bytes, check_picture_size)
}

/// The width and the height of the PNG `bytes`, read from its header alone,
/// so that a caller can weigh a picture before it is decoded (R580).
///
/// # Errors
///
/// `Png` when the bytes are not a PNG.
pub(crate) fn picture_size(
  file: &str,
  bytes: &[u8],
) -> Result<(u32, u32), TexturePackError> {
  let reader = png::Decoder::new(bytes)
    .read_info()
    .map_err(|err| png_error(file, err))?;
  Ok((reader.info().width, reader.info().height))
}

/// The strip of frames of the PNG `bytes` at the size of its file, as
/// 0xAARRGGBB. It is read as `decode_image` reads a picture, but its size
/// is held by `MAX_STRIP_TEXELS` and not by a cap on each side, so a strip
/// of many frames is read whatever its height (R564).
///
/// # Errors
///
/// `Png` when the bytes are not a PNG, `Colour` for a colour type the
/// loader does not read, and `Shape` for a strip that is empty or that
/// holds, itself or in its tiles, more than `MAX_STRIP_TEXELS` texels.
pub(crate) fn decode_strip(
  file: &str,
  bytes: &[u8],
) -> Result<PackImage, TexturePackError> {
  decode_within(file, bytes, check_strip_size)
}

/// The picture of the PNG `bytes` at the size of its file, as 0xAARRGGBB,
/// when `check` passes its width and height. `check` runs on the header,
/// before the decode buffer is made, so it bounds the memory of the decode
/// (R195, R564).
///
/// # Errors
///
/// `Png` when the bytes are not a PNG, `Colour` for a colour type the
/// loader does not read, and the error of `check`.
fn decode_within(
  file: &str,
  bytes: &[u8],
  check: fn(&str, u32, u32) -> Result<(), TexturePackError>,
) -> Result<PackImage, TexturePackError> {
  let mut decoder = png::Decoder::new(bytes);
  decoder.set_transformations(png::Transformations::normalize_to_color8());
  let mut reader =
    decoder.read_info().map_err(|err| png_error(file, err))?;
  let (width, height) = (reader.info().width, reader.info().height);
  check(file, width, height)?;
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

/// Checks that a strip of `width` by `height` texels is not empty, and
/// that neither it nor the tiles of its square frames hold more than
/// `MAX_STRIP_TEXELS` texels (R564). The shape of its frames is the
/// caller's to check.
///
/// # Errors
///
/// `Shape` for a strip outside that budget.
fn check_strip_size(
  file: &str,
  width: u32,
  height: u32,
) -> Result<(), TexturePackError> {
  let texels = u64::from(width) * u64::from(height);
  // Each frame becomes a whole tile, however narrow the strip is. A width
  // of 0 is refused by the texels.
  let frames = u64::from(height / width.max(1));
  let tiles = frames * u64::from(TILE_SIDE * TILE_SIDE);
  if (1..=MAX_STRIP_TEXELS).contains(&texels) && tiles <= MAX_STRIP_TEXELS {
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
  let ratio = width / MIN_SIDE;
  let square = (MIN_SIDE..=MAX_SIDE).contains(&width)
    && width.is_multiple_of(MIN_SIDE)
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
    assert_eq!(tile.len(), (TILE_SIDE * TILE_SIDE) as usize);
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

  /// A square picture of `side` texels whose columns are white and black
  /// by turns.
  fn striped(side: u32) -> Vec<u8> {
    let mut data = Vec::new();
    for _y in 0..side {
      for x in 0..side {
        let v = if x % 2 == 0 { 0xFF } else { 0x00 };
        data.extend_from_slice(&[v, v, v, 0xFF]);
      }
    }
    encode_png(side, side, png::ColorType::Rgba, &data)
  }

  #[test]
  fn r556_a_32_texel_tile_keeps_every_texel() {
    let tile = decode_tile("a.png", &striped(32)).expect("it decodes");
    for (i, &texel) in tile.iter().enumerate() {
      let white = i % 2 == 0;
      let expected = if white { 0xFFFF_FFFF } else { 0xFF00_0000 };
      assert_eq!(texel, expected, "texel {i}");
    }
  }

  #[test]
  fn r556_a_wider_tile_is_averaged_down() {
    // Each 2 by 2 block holds two white and two black texels.
    let tile = decode_tile("wide.png", &striped(64)).expect("it decodes");
    assert_eq!(tile.len(), (TILE_SIDE * TILE_SIDE) as usize);
    assert!(tile.iter().all(|&t| t == 0xFF80_8080));
  }

  #[test]
  fn r556_a_16_texel_tile_shows_each_texel_as_a_square() {
    let tile = decode_tile("a.png", &striped(16)).expect("it decodes");
    let at = |x: u32, y: u32| tile[(y * TILE_SIDE + x) as usize];
    assert_eq!([at(0, 0), at(1, 0), at(0, 1), at(1, 1)], [0xFFFF_FFFF; 4]);
    assert_eq!(at(2, 0), 0xFF00_0000);
  }

  #[test]
  fn r556_a_hole_does_not_darken_the_average() {
    let leaf = 0xFF20_8030;
    assert_eq!(average([leaf, 0, 0, leaf].into_iter()), 0x8020_8030);
    assert_eq!(average([0, 0].into_iter()), 0);
  }

  #[test]
  fn r556_a_strip_gives_all_its_frames() {
    let mut data = solid_rgba(16, [0xFF, 0x00, 0x00, 0xFF]);
    data.extend(solid_rgba(16, [0x00, 0x00, 0xFF, 0xFF]));
    let bytes = encode_png(16, 32, png::ColorType::Rgba, &data);
    let frames = decode_frames("a.png", &bytes).expect("it decodes");
    assert_eq!(frames.len(), 2);
    assert!(frames[1].iter().all(|&t| t == 0xFF00_00FF));
  }

  #[test]
  fn r564_a_strip_taller_than_a_picture_gives_all_its_frames() {
    // 256 frames of 16 texels: twice the cap on the side of a picture.
    let height = 2 * MAX_PICTURE_SIDE;
    let mut data = vec![0x40_u8; (16 * (height - 16) * 4) as usize];
    data.extend(solid_rgba(16, [0x00, 0x00, 0xFF, 0xFF]));
    let bytes = encode_png(16, height, png::ColorType::Rgba, &data);
    let frames = decode_frames("flow.png", &bytes).expect("it decodes");
    assert_eq!(frames.len(), 256);
    assert!(frames[0].iter().all(|&t| t == 0x4040_4040));
    assert!(frames[255].iter().all(|&t| t == 0xFF00_00FF));
    let tile = decode_tile("flow.png", &bytes).expect("it decodes");
    assert_eq!(tile, frames[0]);
  }

  #[test]
  fn r564_a_strip_is_held_by_its_texels_and_not_by_its_height() {
    // The flow strip of a pack with tiles of 512 texels, and one twice
    // as tall.
    assert!(check_strip_size("flow.png", 1024, 1 << 15).is_ok());
    let over = check_strip_size("flow.png", 1024, 1 << 16);
    assert!(matches!(
      over,
      Err(TexturePackError::Shape {
        width: 1024,
        height: 65_536,
        ..
      })
    ));
    assert!(check_strip_size("none.png", 0, 16).is_err());
    assert!(check_strip_size("wide.png", u32::MAX, u32::MAX).is_err());
  }

  #[test]
  fn r564_a_narrow_strip_is_held_by_the_tiles_of_its_frames() {
    // 32768 frames of 16 texels fill the budget with their tiles.
    assert!(check_strip_size("tall.png", 16, 1 << 19).is_ok());
    assert!(check_strip_size("tall.png", 16, (1 << 19) + 16).is_err());
    // These two hold 2^25 texels, which is in the budget, but 2^17 and
    // 2^23 frames, whose tiles would take 512 MiB and 32 GiB.
    assert!(check_strip_size("tall.png", 16, 1 << 21).is_err());
    assert!(check_strip_size("thin.png", 2, 1 << 24).is_err());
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
