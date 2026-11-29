//! Skin: the 64 by 64 texels of a player skin (R162).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Display;

use crate::skin_error::SkinError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of a skin in texels. Only 64 by 64 skins are read (R162).
pub const SKIN_SIDE: u32 = 64;

/// The alpha byte that a texel needs to be drawn (R162, as the cutout of
/// the terrain textures).
const SOLID_ALPHA: u8 = 0x80;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A player skin: `SKIN_SIDE` by `SKIN_SIDE` texels as 0xAARRGGBB, row by
/// row from the top (R162).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Skin {
  texels: Vec<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Skin {
  /// The skin of the PNG `bytes`, with greyscale read as grey and a
  /// missing alpha read as opaque.
  ///
  /// # Errors
  ///
  /// `Png` when the bytes are not a PNG, `Colour` for a colour type the
  /// loader does not read, and `Size` when the skin is not 64 texels
  /// square.
  pub fn from_png(bytes: &[u8]) -> Result<Skin, SkinError> {
    let mut decoder = png::Decoder::new(bytes);
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(png_error)?;
    let mut buf = vec![0_u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(png_error)?;
    if info.width != SKIN_SIDE || info.height != SKIN_SIDE {
      return Err(SkinError::Size {
        width: info.width,
        height: info.height,
      });
    }
    let channels = match info.color_type {
      png::ColorType::Grayscale => 1,
      png::ColorType::GrayscaleAlpha => 2,
      png::ColorType::Rgb => 3,
      png::ColorType::Rgba => 4,
      _ => return Err(SkinError::Colour),
    };
    let side = SKIN_SIDE as usize;
    let mut texels = Vec::with_capacity(side * side);
    for y in 0..side {
      for x in 0..side {
        let at = y * info.line_size + x * channels;
        texels.push(argb_of(&buf[at..at + channels]));
      }
    }
    Ok(Skin { texels })
  }

  /// The texel at column `x`, row `y`, from the top left (R173).
  ///
  /// # Panics
  ///
  /// When `x` or `y` is outside the skin.
  pub(crate) fn texel(&self, x: u32, y: u32) -> u32 {
    assert!(
      x < SKIN_SIDE && y < SKIN_SIDE,
      "texel {x}, {y} is off the skin"
    );
    self.texels[(y * SKIN_SIDE + x) as usize]
  }

  /// A skin of the texels `texels`, row by row from the top (R172).
  ///
  /// # Panics
  ///
  /// When there are not `SKIN_SIDE` squared texels.
  pub(crate) fn from_texels(texels: Vec<u32>) -> Skin {
    let count = (SKIN_SIDE * SKIN_SIDE) as usize;
    assert!(texels.len() == count, "a skin has {count} texels");
    Skin { texels }
  }

  /// Whether the texel `argb` is drawn at all (its alpha is solid).
  pub(crate) fn is_solid(argb: u32) -> bool {
    (argb >> 24) as u8 >= SOLID_ALPHA
  }
}

/// The error for a PNG that the decoder rejects.
fn png_error(err: impl Display) -> SkinError {
  SkinError::Png {
    reason: err.to_string(),
  }
}

/// The 0xAARRGGBB value of one decoded texel of `channels` channels.
fn argb_of(px: &[u8]) -> u32 {
  let (r, g, b, a) = match px.len() {
    1 => (px[0], px[0], px[0], u8::MAX),
    2 => (px[0], px[0], px[0], px[1]),
    3 => (px[0], px[1], px[2], u8::MAX),
    _ => (px[0], px[1], px[2], px[3]),
  };
  u32::from(a) << 24 | u32::from(r) << 16 | u32::from(g) << 8 | u32::from(b)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_pack_image::encode_png;

  /// A skin whose texel (x, y) is red x*4 and green y*4, opaque.
  fn gradient_png() -> Vec<u8> {
    let side = SKIN_SIDE as usize;
    let mut data = Vec::with_capacity(side * side * 4);
    for y in 0..side {
      for x in 0..side {
        data.extend_from_slice(&[(x * 4) as u8, (y * 4) as u8, 0, 255]);
      }
    }
    encode_png(SKIN_SIDE, SKIN_SIDE, png::ColorType::Rgba, &data)
  }

  #[test]
  fn a_skin_keeps_each_texel_where_the_png_has_it() {
    let skin = Skin::from_png(&gradient_png()).expect("a valid skin");
    let texel = skin.texel(10, 20);
    assert_eq!(texel, 0xFF_28_50_00);
  }

  #[test]
  fn a_32_texel_skin_is_refused_with_its_size() {
    let data = vec![255_u8; 32 * 32 * 4];
    let png = encode_png(32, 32, png::ColorType::Rgba, &data);
    assert_eq!(
      Skin::from_png(&png),
      Err(SkinError::Size {
        width: 32,
        height: 32,
      })
    );
  }

  #[test]
  fn bytes_that_are_not_a_png_are_refused() {
    let err = Skin::from_png(b"not a picture").expect_err("refused");
    assert!(matches!(err, SkinError::Png { .. }));
  }
}
