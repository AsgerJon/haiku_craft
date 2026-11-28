//! RenderStats: counters and timing of the last drawn frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Counters and timing of the last drawn frame (architecture 3.9).
///
/// Every field starts at zero, so the default is an empty frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderStats {
  /// Chunk sections drawn this frame.
  pub sections_drawn: u32,
  /// Chunk sections still waiting on the mesh workers.
  pub sections_meshing: u32,
  /// Triangles that reached the rasterizer after clipping.
  pub triangles: u32,
  /// Entities drawn this frame.
  pub entities_drawn: u32,
  /// Wall time of the frame in milliseconds.
  pub frame_ms: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn default_is_an_empty_frame() {
    let s = RenderStats::default();
    assert_eq!(s.sections_drawn, 0);
    assert_eq!(s.sections_meshing, 0);
    assert_eq!(s.triangles, 0);
    assert_eq!(s.entities_drawn, 0);
    assert_eq!(s.frame_ms, 0.0);
  }
}
