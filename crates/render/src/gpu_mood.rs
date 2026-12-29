//! GpuMood: the twilight and the showers of a frame on the GPU (R710;
//! docs/sky_design.md, 8.2): `struct Twilight` and `struct Shower` of
//! `shaders/twilight.wgsl` and `shaders/shower.wgsl`, a uniform each.
//!
//! Every shader that asks for them binds the same two buffers, which are
//! written once a frame. A clear day and a clear night write nothing: the
//! rows of a plain mood are there already.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::gpu_frame::push_floats;
use crate::shower::SHOWER_ROWS;
use crate::sky_mood::{SkyMood, TWILIGHT_ROWS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one row, a vec4 of f32 (structural, R123).
const ROW_BYTES: usize = 16;

/// The bytes of the uniform of the twilight.
pub(crate) const TWILIGHT_BYTES: usize = TWILIGHT_ROWS * ROW_BYTES;

/// The bytes of the uniform of the showers.
pub(crate) const SHOWER_BYTES: usize = SHOWER_ROWS * ROW_BYTES;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The two uniforms of the hour and the weather (R710).
#[derive(Debug)]
pub(crate) struct GpuMood {
  /// The rows of `SkyMood::twilight_rows`.
  twilight: wgpu::Buffer,
  /// The rows of `SkyMood::shower_rows`.
  shower: wgpu::Buffer,
  /// Whether the buffers hold a plain mood, of which one is as good as
  /// another: no shader reads its sun.
  is_plain: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GpuMood {
  /// The uniforms on `device`, with a plain mood in them, which goes to
  /// `queue`.
  pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> GpuMood {
    let buffer = |label: &str, bytes: usize| {
      device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size: bytes as u64,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
      })
    };
    let mut own = GpuMood {
      twilight: buffer("twilight uniform", TWILIGHT_BYTES),
      shower: buffer("shower uniform", SHOWER_BYTES),
      is_plain: false,
    };
    own.write(queue, &SkyMood::PLAIN);
    own
  }

  /// Sends `mood` to `queue` for the frame about to be drawn, unless it is
  /// plain and the last one was too.
  pub(crate) fn write(&mut self, queue: &wgpu::Queue, mood: &SkyMood) {
    let plain = mood.is_plain();
    if plain && self.is_plain {
      return;
    }
    let twilight = row_bytes(&mood.twilight_rows());
    queue.write_buffer(&self.twilight, 0, &twilight);
    queue.write_buffer(&self.shower, 0, &row_bytes(&mood.shower_rows()));
    self.is_plain = plain;
  }

  /// The uniform of the twilight, for a bind group.
  pub(crate) fn twilight(&self) -> wgpu::BindingResource<'_> {
    self.twilight.as_entire_binding()
  }

  /// The uniform of the showers, for a bind group.
  pub(crate) fn shower(&self) -> wgpu::BindingResource<'_> {
    self.shower.as_entire_binding()
  }
}

/// `rows` as little-endian bytes, in their order.
fn row_bytes(rows: &[[f32; 4]]) -> Vec<u8> {
  let mut out = Vec::with_capacity(rows.len() * ROW_BYTES);
  for row in rows {
    push_floats(&mut out, row);
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r710_the_two_uniforms_are_as_long_as_their_structs() {
    // The rows are counted against the texts in `sky_mood.rs` and
    // `shower.rs`.
    assert_eq!((TWILIGHT_BYTES, SHOWER_BYTES), (336, 176));
    let mood = SkyMood::PLAIN;
    let twilight = row_bytes(&mood.twilight_rows());
    assert_eq!(twilight.len(), TWILIGHT_BYTES);
    let shower = row_bytes(&mood.shower_rows());
    assert_eq!(shower.len(), SHOWER_BYTES);
    // The first lane of the last row of the twilight is the tint of the
    // sun, and the last of the second row of the showers the highest cloud.
    assert_eq!(twilight[320..324], 1.0_f32.to_le_bytes());
    assert_eq!(shower[28..32], 20.0_f32.to_le_bytes());
  }
}
