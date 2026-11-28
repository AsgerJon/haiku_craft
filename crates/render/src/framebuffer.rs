//! Framebuffer: u32 colour and f32 depth buffers.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Depth of an empty pixel: 1 / z at infinity (architecture section 8).
const DEPTH_CLEAR: f32 = 0.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Colour and depth buffers at one size (architecture section 8).
///
/// Colour pixels are `0x00RRGGBB`, the softbuffer format. Depth holds
/// `1 / z` of the nearest surface, so a larger value is closer and
/// `0` means nothing has been drawn there.
#[derive(Clone, Debug, PartialEq)]
pub struct Framebuffer {
  /// Width in pixels.
  pub width: u32,
  /// Height in pixels.
  pub height: u32,
  /// Colour per pixel, row by row from the top, as `0x00RRGGBB`.
  pub color: Vec<u32>,
  /// Depth per pixel, `1 / z`, in the same layout as `color`.
  pub depth: Vec<f32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Framebuffer {
  /// A framebuffer of `width` by `height` pixels, colour black.
  ///
  /// A zero width or height gives empty buffers.
  ///
  /// # Panics
  ///
  /// When the pixel count does not fit in `usize`.
  pub fn new(width: u32, height: u32) -> Framebuffer {
    let len = (width as usize)
      .checked_mul(height as usize)
      .expect("framebuffer pixel count overflows usize");
    Framebuffer {
      width,
      height,
      color: vec![0; len],
      depth: vec![DEPTH_CLEAR; len],
    }
  }

  /// Fills every colour pixel with `rgb` and clears the depth.
  pub fn clear(&mut self, rgb: Rgb) {
    self.color.fill(rgb.to_u32());
    self.depth.fill(DEPTH_CLEAR);
  }

  /// The colour buffer as `R, G, B` bytes, row by row from the top.
  pub fn rgb8(&self) -> Vec<u8> {
    let mut out = Vec::with_capacity(self.color.len() * 3);
    for &px in &self.color {
      out.push((px >> 16) as u8);
      out.push((px >> 8) as u8);
      out.push(px as u8);
    }
    out
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn new_sizes_both_buffers_to_the_pixel_count() {
    let fb = Framebuffer::new(4, 3);
    assert_eq!(fb.color.len(), 12);
    assert_eq!(fb.depth.len(), 12);
    assert!(fb.depth.iter().all(|&d| d == DEPTH_CLEAR));
  }

  #[test]
  fn clear_sets_colour_and_resets_depth() {
    let mut fb = Framebuffer::new(2, 2);
    fb.depth[1] = 5.0;
    fb.clear(Rgb::from_hex(0x12_34_56));
    assert!(fb.color.iter().all(|&c| c == 0x0012_3456));
    assert!(fb.depth.iter().all(|&d| d == DEPTH_CLEAR));
  }

  #[test]
  fn rgb8_packs_red_green_blue_in_order() {
    let mut fb = Framebuffer::new(2, 1);
    fb.color[0] = 0x00_12_34_56;
    fb.color[1] = 0x00_AB_CD_EF;
    assert_eq!(fb.rgb8(), vec![0x12, 0x34, 0x56, 0xAB, 0xCD, 0xEF]);
  }

  #[test]
  fn zero_size_gives_empty_buffers() {
    let fb = Framebuffer::new(0, 5);
    assert!(fb.color.is_empty());
    assert!(fb.rgb8().is_empty());
  }
}
