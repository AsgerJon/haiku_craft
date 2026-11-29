//! GpuTarget: the colour and depth textures the world is drawn into, and
//! the readback that brings the colour back to the CPU framebuffer.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc;

use crate::gpu_error::GpuError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The colour format of the world target: bytes in R, G, B, A order, so
/// the readback is a plain byte shuffle with no gamma step.
pub(crate) const COLOUR_FORMAT: wgpu::TextureFormat =
  wgpu::TextureFormat::Rgba8Unorm;

/// The depth format of the world target, cleared to 0 for reversed-Z.
pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat =
  wgpu::TextureFormat::Depth32Float;

/// The bytes per pixel of `COLOUR_FORMAT`.
const PIXEL_BYTES: u32 = 4;

/// The row alignment that buffer copies require (wgpu's
/// COPY_BYTES_PER_ROW_ALIGNMENT).
const ROW_ALIGN: u32 = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The offscreen colour and depth textures at one frame size, with a
/// buffer that receives the colour for the CPU (architecture section 8).
#[derive(Debug)]
pub(crate) struct GpuTarget {
  /// Width in pixels, the frame width.
  width: u32,
  /// Height in pixels, the frame height.
  height: u32,
  /// The colour texture the passes render into.
  colour: wgpu::Texture,
  /// The depth texture the passes test and write.
  depth: wgpu::Texture,
  /// The buffer the colour is copied into for the CPU.
  readback: wgpu::Buffer,
  /// The bytes of one copied row, padded to `ROW_ALIGN`.
  row_bytes: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuTarget {
  /// Textures and a readback buffer for a `width` by `height` frame.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0.
  pub(crate) fn new(
    device: &wgpu::Device,
    width: u32,
    height: u32,
  ) -> GpuTarget {
    assert!(width > 0 && height > 0, "a target needs a non-zero size");
    let size = wgpu::Extent3d {
      width,
      height,
      depth_or_array_layers: 1,
    };
    let colour = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("world colour"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: COLOUR_FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT
        | wgpu::TextureUsages::COPY_SRC,
      view_formats: &[],
    });
    let depth = device.create_texture(&wgpu::TextureDescriptor {
      label: Some("world depth"),
      size,
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format: DEPTH_FORMAT,
      usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
      view_formats: &[],
    });
    let row_bytes = align_up(width * PIXEL_BYTES, ROW_ALIGN);
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("world readback"),
      size: u64::from(row_bytes) * u64::from(height),
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    GpuTarget {
      width,
      height,
      colour,
      depth,
      readback,
      row_bytes,
    }
  }

  /// The frame width in pixels.
  pub(crate) fn width(&self) -> u32 {
    self.width
  }

  /// The frame height in pixels.
  pub(crate) fn height(&self) -> u32 {
    self.height
  }

  /// A view of the colour texture, for a render pass attachment.
  pub(crate) fn colour_view(&self) -> wgpu::TextureView {
    self
      .colour
      .create_view(&wgpu::TextureViewDescriptor::default())
  }

  /// A view of the depth texture, for a render pass attachment.
  pub(crate) fn depth_view(&self) -> wgpu::TextureView {
    self
      .depth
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
  /// Call after the submission that holds `record_readback`.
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
          out[y * w + x] = (u32::from(px[0]) << 16)
            | (u32::from(px[1]) << 8)
            | u32::from(px[2]);
        }
      }
    }
    self.readback.unmap();
    Ok(())
  }
}

/// `value` rounded up to a multiple of `align`.
fn align_up(value: u32, align: u32) -> u32 {
  value.div_ceil(align) * align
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
}
