//! PackImage: one resource pack picture at the size of its file (R195).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A picture from a resource pack, at the size of its file (R195). Unlike
/// a block tile it is not averaged to 16 by 16, so an interface picture
/// keeps its own size.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackImage {
  /// The width in texels.
  width: u32,
  /// The height in texels.
  height: u32,
  /// The texels, row by row, as 0xAARRGGBB.
  texels: Vec<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PackImage {
  /// The picture of `width` by `height` texels, row by row, as
  /// 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When a side is zero or `texels` does not hold `width * height`
  /// texels.
  pub(crate) fn new(width: u32, height: u32, texels: Vec<u32>) -> PackImage {
    assert!(width > 0 && height > 0, "a picture needs two sides");
    assert_eq!(
      texels.len(),
      (width * height) as usize,
      "a {width} by {height} picture holds {} texels",
      texels.len()
    );
    PackImage {
      width,
      height,
      texels,
    }
  }

  /// The width in texels.
  pub fn width(&self) -> u32 {
    self.width
  }

  /// The height in texels.
  pub fn height(&self) -> u32 {
    self.height
  }

  /// The texel at column `x` and row `y`, as 0xAARRGGBB.
  ///
  /// # Panics
  ///
  /// When `x` or `y` is outside the picture.
  pub fn texel(&self, x: u32, y: u32) -> u32 {
    assert!(
      x < self.width && y < self.height,
      "texel ({x}, {y}) is outside a {} by {} picture",
      self.width,
      self.height
    );
    self.texels[(y * self.width + x) as usize]
  }

  /// The texels, row by row, as 0xAARRGGBB (R565).
  pub(crate) fn texels(&self) -> &[u32] {
    &self.texels
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn a_picture_reads_back_its_texels_by_column_and_row() {
    let image = PackImage::new(2, 2, vec![1, 2, 3, 4]);
    assert_eq!(image.width(), 2);
    assert_eq!(image.height(), 2);
    assert_eq!(image.texel(0, 0), 1);
    assert_eq!(image.texel(1, 0), 2);
    assert_eq!(image.texel(0, 1), 3);
    assert_eq!(image.texel(1, 1), 4);
  }

  #[test]
  #[should_panic(expected = "holds")]
  fn a_picture_with_too_few_texels_is_refused() {
    PackImage::new(2, 2, vec![0; 3]);
  }

  #[test]
  #[should_panic(expected = "outside")]
  fn a_texel_outside_the_picture_is_refused() {
    let image = PackImage::new(1, 1, vec![0]);
    image.texel(1, 0);
  }
}
