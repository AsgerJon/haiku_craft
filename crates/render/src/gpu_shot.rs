//! GpuShot: an offscreen colour target the composed picture of a frame
//! is drawn into, and the readback that brings it to the CPU.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc;

use crate::gpu_error::GpuError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour format of the shot target that every screenshot is read
/// from: bytes in R, G, B, A order, so the readback is a plain byte
/// shuffle with no gamma step.
pub(crate) const SHOT_FORMAT: wgpu::TextureFormat =
  wgpu::TextureFormat::Rgba8Unorm;

/// The bytes per pixel of a shot, in either of its formats.
pub(crate) const PIXEL_BYTES: u32 = 4;

/// The place of the green byte in a pixel of either format.
const GREEN: usize = 1;

/// The row alignment that buffer copies require (wgpu's
/// COPY_BYTES_PER_ROW_ALIGNMENT).
pub(crate) const ROW_ALIGN: u32 = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An offscreen colour texture at one size, with a buffer that receives
/// its picture for the CPU (lag stage 27).
///
/// The composite pass draws the finished picture of a frame into it: the
/// world, the hand and the screen effects under the HUD and the screens.
/// It has no depth, since the composite pass tests none. The window's
/// software presentation, the screenshots and the picture of the frame
/// bench read the picture from here.
///
/// Its format is `SHOT_FORMAT`, or `Bgra8Unorm` for the target that
/// stands in for the window's surface in the frame bench. Both hold
/// eight bits a channel with no gamma step, and the readback knows the
/// byte order of each.
#[derive(Debug)]
pub(crate) struct GpuShot {
  /// Width in pixels.
  width: u32,
  /// Height in pixels.
  height: u32,
  /// The colour format of the texture.
  format: wgpu::TextureFormat,
  /// The places of the red and the blue byte in a pixel of `format`.
  red_blue: (usize, usize),
  /// The colour texture the composite pass renders into.
  colour: wgpu::Texture,
  /// The buffer the colour is copied into for the CPU.
  readback: wgpu::Buffer,
  /// The bytes of one copied row, padded to `ROW_ALIGN`.
  row_bytes: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuShot {
  /// A colour texture of `format` and a readback buffer for a `width`
  /// by `height` picture.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0, or `format` is neither `Rgba8Unorm`
  /// nor `Bgra8Unorm`.
  pub(crate) fn new(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
  ) -> GpuShot {
    assert!(width > 0 && height > 0, "a shot needs a non-zero size");
    let red_blue = red_and_blue(format);
    let colour = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("shot colour"),
      size: wgpu::Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });
    let row_bytes = align_up(width * PIXEL_BYTES, ROW_ALIGN);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("shot readback"),
      size: u64::from(row_bytes) * u64::from(height),
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    GpuShot {
      width,
      height,
      format,
      red_blue,
      colour,
      readback,
      row_bytes,
    }
  }

  /// The width in pixels.
  pub(crate) fn width(&self) -> u32 {
    self.width
  }

  /// The height in pixels.
  pub(crate) fn height(&self) -> u32 {
    self.height
  }

  /// The colour format, which a pass that draws into `colour_view` is
  /// made for.
  pub(crate) fn format(&self) -> wgpu::TextureFormat {
    self.format
  }

  /// A view of the colour texture, for a render pass attachment.
  pub(crate) fn colour_view(&self) -> wgpu::TextureView {
    self
      .colour
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// Records the copy of the colour texture into the readback buffer.
  pub(crate) fn record_readback(&self, encoder: &mut wgpu::CommandEncoder) {
    encoder.copy_texture_to_buffer(
      wgpu::TexelCopyTextureInfo {
        texture: &self.colour,
        mip_level: 0,
        origin: wgpu::Origin3d::ZERO,
        aspect: wgpu::TextureAspect::All,
      },
      wgpu::TexelCopyBufferInfo {
        buffer: &self.readback,
        layout: wgpu::TexelCopyBufferLayout {
          offset: 0,
          bytes_per_row: Some(self.row_bytes),
          rows_per_image: Some(self.height),
        },
      },
      wgpu::Extent3d {
        width: self.width,
        height: self.height,
        depth_or_array_layers: 1,
      },
    );
  }

  /// Waits for the GPU and writes the colour into `out` as `0x00RRGGBB`.
  ///
  /// Call after the submission that holds `record_readback`. The wait
  /// also covers every pass submitted before it, so it holds the GPU's
  /// drawing of the world as well as the copy.
  ///
  /// # Errors
  ///
  /// When the buffer cannot be mapped or the device cannot be polled.
  ///
  /// # Panics
  ///
  /// When `out` does not hold exactly `width` times `height` pixels.
  pub(crate) fn read(
    &self,
    device: &wgpu::Device,
    out: &mut [u32],
  ) -> Result<(), GpuError> {
    let (w, h) = (self.width as usize, self.height as usize);
    assert!(out.len() == w * h, "output must be {w} by {h} pixels");
    let slice = self.readback.slice(..);
    let (tx, rx) = mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |result| {
      tx.send(result).expect("the readback waits for the mapping");
    });
    device
      .poll(wgpu::PollType::wait_indefinitely())
      .map_err(GpuError::Poll)?;
    let mapped = rx.recv().map_err(|_| GpuError::MapChannel)?;
    mapped.map_err(GpuError::Map)?;
    {
      let bytes = slice.get_mapped_range().map_err(GpuError::Range)?;
      let row = self.row_bytes as usize;
      for y in 0..h {
        let line = &bytes[y * row..y * row + w * PIXEL_BYTES as usize];
        for (x, px) in line.as_chunks::<4>().0.iter().enumerate() {
          out[y * w + x] = pixel(px, self.red_blue);
        }
      }
    }
    self.readback.unmap();
    Ok(())
  }
}

/// `value` rounded up to a multiple of `align`.
pub(crate) fn align_up(value: u32, align: u32) -> u32 {
  value.div_ceil(align) * align
}

/// The places of the red and the blue byte in a pixel of `format`.
///
/// # Panics
///
/// When `format` is neither `Rgba8Unorm` nor `Bgra8Unorm`: the readback
/// knows the byte order of these two only.
pub(crate) fn red_and_blue(format: wgpu::TextureFormat) -> (usize, usize) {
  match format {
    wgpu::TextureFormat::Rgba8Unorm => (0, 2),
    wgpu::TextureFormat::Bgra8Unorm => (2, 0),
    other => panic!(
      "a shot is read as Rgba8Unorm or Bgra8Unorm, and not as {other:?}"
    ),
  }
}

/// The colour `0x00RRGGBB` of the four bytes `px` of one pixel, whose
/// red and blue bytes are at the places `red_blue`. The alpha byte is
/// left out.
pub(crate) fn pixel(px: &[u8; 4], red_blue: (usize, usize)) -> u32 {
  let (red, blue) = red_blue;
  (u32::from(px[red]) << 16)
    | (u32::from(px[GREEN]) << 8)
    | u32::from(px[blue])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn rows_are_padded_to_the_copy_alignment() {
    assert_eq!(align_up(960 * 4, ROW_ALIGN), 3840);
    assert_eq!(align_up(4, ROW_ALIGN), 256);
    assert_eq!(align_up(64 * 4, ROW_ALIGN), 256);
  }

  #[test]
  fn a_pixel_is_read_in_the_byte_order_of_its_format() {
    // The same colour, 0x112233, as each format stores it.
    let rgba = red_and_blue(wgpu::TextureFormat::Rgba8Unorm);
    assert_eq!(pixel(&[0x11, 0x22, 0x33, 0xFF], rgba), 0x11_22_33);
    let bgra = red_and_blue(wgpu::TextureFormat::Bgra8Unorm);
    assert_eq!(pixel(&[0x33, 0x22, 0x11, 0xFF], bgra), 0x11_22_33);
    // The alpha byte never reaches the colour.
    assert_eq!(pixel(&[0x33, 0x22, 0x11, 0x00], bgra), 0x11_22_33);
  }

  #[test]
  fn the_shot_format_is_one_the_readback_knows() {
    assert_eq!(red_and_blue(SHOT_FORMAT), (0, 2));
  }

  #[test]
  #[should_panic(expected = "Rgba8Unorm or Bgra8Unorm")]
  fn a_format_with_a_gamma_step_is_not_read() {
    red_and_blue(wgpu::TextureFormat::Bgra8UnormSrgb);
  }
}
