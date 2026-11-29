//! GpuTextured: the bytes of the textured batch for the GPU (R156).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

use crate::gpu_frame::push_floats;
use crate::gpu_sections::TERRAIN_VERTEX_BYTES;
use crate::textured_batch::TexturedBatch;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The corners of one triangle (R156).
const CORNERS: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The vertices of `batch` in the terrain layout, relative to `eye`.
///
/// Each corner is moved to the eye in double precision before it is
/// narrowed, as the flat batch does, so far geometry keeps its accuracy.
/// The layout is position, uv, tile, light, shade, and tint, as the
/// terrain pipelines read it (R156).
pub(crate) fn textured_bytes(batch: &TexturedBatch, eye: Vec3) -> Vec<u8> {
  let mut out = Vec::with_capacity(
    batch.triangles().len() * CORNERS * TERRAIN_VERTEX_BYTES as usize,
  );
  for tri in batch.triangles() {
    for k in 0..CORNERS {
      let rel = tri.corners[k] - eye;
      push_floats(&mut out, &[rel.x as f32, rel.y as f32, rel.z as f32]);
      push_floats(&mut out, &tri.uv[k]);
      out.extend_from_slice(&tri.tile.to_le_bytes());
      push_floats(&mut out, &[tri.block_light, tri.sky_light, tri.shade]);
      push_floats(&mut out, &tri.tint);
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::textured_batch::TexturedBatch;

  #[test]
  fn each_corner_is_one_terrain_vertex_relative_to_the_eye() {
    let mut batch = TexturedBatch::new();
    let eye = Vec3::new(10.0, 64.0, -3.0);
    let corners = [
      Vec3::new(11.0, 64.0, -3.0),
      Vec3::new(10.0, 65.0, -3.0),
      Vec3::new(10.0, 64.0, -2.0),
      Vec3::new(10.0, 64.0, -2.0),
    ];
    batch.push_quad(corners, 4, (1.0, 2.0), 0.5, [1.0; 3]);
    let bytes = textured_bytes(&batch, eye);
    let vertex = TERRAIN_VERTEX_BYTES as usize;
    assert_eq!(bytes.len(), 2 * CORNERS * vertex);
    let x = f32::from_le_bytes(bytes[0..4].try_into().expect("four bytes"));
    let y = f32::from_le_bytes(bytes[4..8].try_into().expect("four bytes"));
    assert_eq!((x, y), (1.0, 0.0));
  }
}
