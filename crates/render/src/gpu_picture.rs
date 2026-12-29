//! GpuPicture: a copy of the world of one frame that the CPU can read once
//! the GPU has made it, for the picture of a saved world (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::gpu_error::GpuError;
use crate::gpu_shot::{
  align_up, pixel, red_and_blue, PIXEL_BYTES, ROW_ALIGN,
};
use crate::gpu_target::{GpuTarget, COLOUR_FORMAT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The colours of the world target at one moment of one frame, on their
/// way to the CPU.
///
/// Nothing waits for it: the copy is recorded among the passes of the
/// frame, the GPU library tells when it can be read, and it is read on
/// whatever thread it was given to.
#[derive(Debug)]
pub(crate) struct GpuPicture {
  /// The width and the height in pixels.
  size: (u32, u32),
  /// The bytes from one row to the next, padded to `ROW_ALIGN`.
  row_bytes: u32,
  /// The buffer that the colours are copied into.
  buffer: wgpu::Buffer,
  /// Where it is told that the buffer can be read, or None before `ask`.
  told: Option<Receiver<Result<(), wgpu::BufferAsyncError>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuPicture {
  /// Records the copy of the colour of `target` as it is at this place
  /// among the passes of `encoder`. Call `ask` once they are submitted.
  pub(crate) fn record(
    device: &wgpu::Device,
    encoder: &mut wgpu::CommandEncoder,
    target: &GpuTarget,
  ) -> GpuPicture {
    let size = (target.width(), target.height());
    let row_bytes = align_up(size.0 * PIXEL_BYTES, ROW_ALIGN);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("world picture"),
      size: u64::from(row_bytes) * u64::from(size.1),
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    target.copy_colour(encoder, &buffer, row_bytes);
    GpuPicture {
      size,
      row_bytes,
      buffer,
      told: None,
    }
  }

  /// Asks the GPU library to tell when the copy can be read. It does so
  /// while the device is polled or a later frame is submitted.
  pub(crate) fn ask(&mut self) {
    let (tell, told) = mpsc::channel();
    let slice = self.buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, move |result| {
      // Nobody listens when the picture was dropped in the meantime.
      tell.send(result).ok();
    });
    self.told = Some(told);
  }

  /// Whether the copy can be read by now.
  ///
  /// # Errors
  ///
  /// When the buffer could not be mapped.
  ///
  /// # Panics
  ///
  /// When `ask` was not called.
  pub(crate) fn is_ready(&self) -> Result<bool, GpuError> {
    let told = self.told.as_ref().expect("the copy was asked for");
    match told.try_recv() {
      Ok(Ok(())) => Ok(true),
      Ok(Err(error)) => Err(GpuError::Map(error)),
      Err(TryRecvError::Empty) => Ok(false),
      Err(TryRecvError::Disconnected) => Err(GpuError::MapChannel),
    }
  }

  /// The width and the height in pixels.
  pub(crate) fn size(&self) -> (u32, u32) {
    self.size
  }

  /// The colours, row by row from the top, as `0x00RRGGBB`. Call it once
  /// `is_ready` has said so.
  ///
  /// # Errors
  ///
  /// When the buffer is not mapped.
  pub(crate) fn read(self) -> Result<Vec<u32>, GpuError> {
    let row = self.row_bytes as usize;
    let used = (self.size.0 * PIXEL_BYTES) as usize;
    let order = red_and_blue(COLOUR_FORMAT);
    let mut colours =
      Vec::with_capacity(self.size.0 as usize * self.size.1 as usize);
    {
      let slice = self.buffer.slice(..);
      let bytes = slice.get_mapped_range().map_err(GpuError::Range)?;
      for y in 0..self.size.1 as usize {
        let line = &bytes[y * row..y * row + used];
        let pixels = line.as_chunks::<4>().0.iter();
        colours.extend(pixels.map(|px| pixel(px, order)));
      }
    }
    self.buffer.unmap();
    Ok(colours)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
