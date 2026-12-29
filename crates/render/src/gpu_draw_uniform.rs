//! GpuDrawUniform: the per-draw data of a GPU pass, read at a dynamic
//! offset so one buffer serves every batch of a frame. The sections have
//! their place in an instance instead (`GpuSections`, R583).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::gpu_frame::push_floats;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The byte stride between draw slots. Dynamic uniform offsets must be a
/// multiple of the device's minimum alignment, 256 on current hardware.
pub(crate) const DRAW_STRIDE: u64 = 256;

/// The number of bytes one draw slot holds as the shaders read it.
pub(crate) const DRAW_BYTES: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The data of one draw, in the layout of `struct Draw` in the shaders.
///
/// `origin` is the world position of the draw's local origin relative to
/// the eye, and `fade` is the chunk fade-in amount (1 is fully drawn).
/// `fog` is 1 when the draw takes the distance fog and 0 when it does not
/// (the first-person hand is drawn without it, as on the CPU).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct DrawUniform {
  /// The eye-relative origin, in blocks.
  pub(crate) origin: [f32; 3],
  /// The fade-in amount from 0 to 1.
  pub(crate) fade: f32,
  /// Whether the fog applies to this draw.
  pub(crate) fog: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DrawUniform {
  /// The slot as bytes, padded to `DRAW_BYTES`.
  pub(crate) fn to_bytes(self) -> [u8; DRAW_BYTES] {
    let mut out = Vec::with_capacity(DRAW_BYTES);
    let fog = if self.fog { 1.0 } else { 0.0 };
    push_floats(
      &mut out,
      &[
        self.origin[0],
        self.origin[1],
        self.origin[2],
        self.fade,
        fog,
        0.0,
        0.0,
        0.0,
      ],
    );
    let mut bytes = [0_u8; DRAW_BYTES];
    bytes.copy_from_slice(&out);
    bytes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn slot_holds_origin_fade_and_fog_flag() {
    let draw = DrawUniform {
      origin: [1.0, 2.0, 3.0],
      fade: 0.5,
      fog: true,
    };
    let bytes = draw.to_bytes();
    assert_eq!(bytes.len(), DRAW_BYTES);
    let fog =
      f32::from_le_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    assert_eq!(fog, 1.0);
    let fade =
      f32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]);
    assert_eq!(fade, 0.5);
  }
}
