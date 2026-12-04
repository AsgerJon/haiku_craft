//! BenchFrame: the times and counts of one frame of a frame bench.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

use haiku_render::RenderTiming;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes in one mebibyte.
const MEBIBYTE: f64 = 1_048_576.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The times and counts of one drawn frame of a bench (lag stage 15).
#[derive(Clone, Copy, Debug)]
pub struct BenchFrame {
  /// The whole frame: the world, the HUD, the composite, and on the
  /// CPU path the present.
  pub total: Duration,
  /// The parts of the world's drawing. Its `parts` also hold the steps
  /// of the composite of the frame, which are no part of the world's
  /// time: the overlay upload, the composite pass, and the wait for the
  /// GPU. The readback is zero, since a timed frame is not read back.
  pub timing: RenderTiming,
  /// The HUD painting, with the emptying of its overlay. On the CPU
  /// path it also holds the laying of the overlay over the frame. The
  /// steps of the GPU composite are not in it.
  pub hud: Duration,
  /// The scaling into the window buffer, on the CPU path. Zero on the
  /// GPU path, whose composite pass draws at the size of the window.
  pub present: Duration,
  /// The triangles of the frame.
  pub triangles: u32,
  /// The entities drawn in the frame.
  pub entities: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BenchFrame {
  /// One line with the counts of this frame.
  pub fn counts_line(&self) -> String {
    let counts = self.timing.counts;
    let megabytes = self.timing.parts.batch_bytes as f64 / MEBIBYTE;
    format!(
      "  last frame: triangles {}, entities {}, draws {}, sections {}, \
       culled {}, batch upload {megabytes:.1} MiB",
      self.triangles,
      self.entities,
      counts.draws,
      counts.sections_drawn,
      counts.sections_culled,
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_counts_line_names_the_triangles() {
    let frame = BenchFrame {
      total: Duration::ZERO,
      timing: RenderTiming::default(),
      hud: Duration::ZERO,
      present: Duration::ZERO,
      triangles: 1234,
      entities: 7,
    };
    let line = frame.counts_line();
    assert!(line.contains("triangles 1234"), "{line}");
    assert!(line.contains("entities 7"), "{line}");
    assert!(line.contains("0.0 MiB"), "{line}");
  }
}
