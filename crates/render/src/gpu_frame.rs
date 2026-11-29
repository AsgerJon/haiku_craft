//! GpuFrame: the camera and fog data every GPU world pass reads.
//!
//! Positions reach the shaders relative to the eye, in single precision,
//! so the view matrix is a rotation only. Depth is reversed: a point at
//! view depth `z` lands at `near / z`, so nearer surfaces are larger and
//! the depth buffer clears to 0 (architecture section 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::camera::Camera;
use crate::fog::RENDER_RAMP_START;
use crate::renderer::{half_tangents, view_basis};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of bytes of one `FrameUniform` as the shaders read it.
pub(crate) const FRAME_BYTES: usize = 192;

/// The number of `f32` values in a 4 by 4 matrix.
const MATRIX_LEN: usize = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The per-frame uniform block, in the layout of `struct Frame` in the
/// WGSL shaders: two matrices and three vectors, all 16-byte aligned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameUniform {
  /// World-to-view rotation, column-major, applied to eye-relative points.
  pub(crate) view: [[f32; 4]; 4],
  /// Reversed-Z perspective projection, column-major.
  pub(crate) proj: [[f32; 4]; 4],
  /// The fog colour as `r, g, b, 0` in 0 to 1.
  pub(crate) fog_colour: [f32; 4],
  /// The cylinder ramp start and end, then the environment ramp start
  /// and end, all in blocks.
  pub(crate) fog_ramp: [f32; 4],
  /// `x` is 1 when the environment ramp applies, else 0.
  pub(crate) fog_flags: [f32; 4],
  /// The sky colour that faded chunks blend from, as `r, g, b, 0`.
  pub(crate) fade_colour: [f32; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FrameUniform {
  /// The frame data of `cam` drawn into `width` by `height` pixels.
  ///
  /// `fog` is `Fog::colour` and `Fog::environment` of the frame, and
  /// `fade` is the overworld sky colour that fading chunks blend from.
  /// `render_blocks` is the render distance in blocks, the far end of the
  /// fog ramp (Fog::apply).
  ///
  /// # Panics
  ///
  /// When `render_blocks` is not positive, or the frame is empty.
  pub(crate) fn new(
    cam: &Camera,
    size: (u32, u32),
    fog: (Rgb, Option<(f64, f64)>),
    fade: Rgb,
    render_blocks: f64,
  ) -> FrameUniform {
    let (width, height) = size;
    assert!(
      render_blocks.is_finite() && render_blocks > 0.0,
      "fog needs a positive render distance, got {render_blocks}"
    );
    assert!(width > 0 && height > 0, "a frame needs a non-zero size");
    let (forward, right, up) = view_basis(cam);
    let view = [
      [right.x as f32, up.x as f32, forward.x as f32, 0.0],
      [right.y as f32, up.y as f32, forward.y as f32, 0.0],
      [right.z as f32, up.z as f32, forward.z as f32, 0.0],
      [0.0, 0.0, 0.0, 1.0],
    ];
    let (tan_x, tan_y) = half_tangents(cam, width, height);
    let near = cam.near;
    let proj = [
      [(1.0 / tan_x) as f32, 0.0, 0.0, 0.0],
      [0.0, (1.0 / tan_y) as f32, 0.0, 0.0],
      [0.0, 0.0, 0.0, 1.0],
      [0.0, 0.0, near, 0.0],
    ];
    let (colour, environment) = fog;
    let fog_colour = [
      f32::from(colour.r) / 255.0,
      f32::from(colour.g) / 255.0,
      f32::from(colour.b) / 255.0,
      0.0,
    ];
    let ramp_start = RENDER_RAMP_START * render_blocks;
    let (env_on, env_start, env_end) = match environment {
      Some((start, end)) => (1.0, start as f32, end as f32),
      None => (0.0, 0.0, 1.0),
    };
    FrameUniform {
      view,
      proj,
      fog_colour,
      fog_ramp: [
        ramp_start as f32,
        render_blocks as f32,
        env_start,
        env_end,
      ],
      fog_flags: [env_on, 0.0, 0.0, 0.0],
      fade_colour: [
        f32::from(fade.r) / 255.0,
        f32::from(fade.g) / 255.0,
        f32::from(fade.b) / 255.0,
        0.0,
      ],
    }
  }

  /// The uniform as bytes, in the order of the WGSL struct.
  pub(crate) fn to_bytes(self) -> Vec<u8> {
    let mut out = Vec::with_capacity(FRAME_BYTES);
    push_matrix(&mut out, &self.view);
    push_matrix(&mut out, &self.proj);
    let rows = [
      self.fog_colour,
      self.fog_ramp,
      self.fog_flags,
      self.fade_colour,
    ];
    for row in rows {
      push_floats(&mut out, &row);
    }
    out
  }
}

/// Appends the values of a column-major matrix as little-endian floats.
fn push_matrix(out: &mut Vec<u8>, m: &[[f32; 4]; 4]) {
  let mut flat = [0.0_f32; MATRIX_LEN];
  for (c, column) in m.iter().enumerate() {
    flat[c * 4..c * 4 + 4].copy_from_slice(column);
  }
  push_floats(out, &flat);
}

/// Appends each value as four little-endian bytes.
pub(crate) fn push_floats(out: &mut Vec<u8>, values: &[f32]) {
  for v in values {
    out.extend_from_slice(&v.to_le_bytes());
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The product of a column-major matrix and a vector.
  fn transform(m: &[[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0_f32; 4];
    for (r, slot) in out.iter_mut().enumerate() {
      *slot = (0..4).map(|c| m[c][r] * v[c]).sum();
    }
    out
  }

  fn camera() -> Camera {
    Camera {
      eye: haiku_core::Vec3::new(0.0, 0.0, 0.0),
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 512.0,
    }
  }

  #[test]
  fn frame_bytes_match_the_wgsl_struct_size() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    assert_eq!(frame.to_bytes().len(), FRAME_BYTES);
  }

  #[test]
  fn depth_is_near_over_view_depth() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    let clip = transform(&frame.proj, [0.0, 0.0, 2.0, 1.0]);
    let depth = clip[2] / clip[3];
    assert!((depth - 0.025).abs() < 1e-6, "depth was {depth}");
  }

  #[test]
  fn view_depth_one_at_the_edge_of_the_field_is_tan_limited() {
    let frame = FrameUniform::new(
      &camera(),
      (64, 36),
      (Rgb::from_hex(0x80_A0_FF), None),
      Rgb::from_hex(0x80_A0_FF),
      192.0,
    );
    let (tan_x, _) = half_tangents(&camera(), 64, 36);
    let clip = transform(&frame.proj, [tan_x as f32 * 3.0, 0.0, 3.0, 1.0]);
    let ndc_x = clip[0] / clip[3];
    assert!((ndc_x - 1.0).abs() < 1e-5, "ndc x was {ndc_x}");
  }
}
