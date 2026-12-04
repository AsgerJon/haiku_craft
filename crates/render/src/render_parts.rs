//! RenderParts: the wall time of the steps inside the world's drawing
//! (lag stage 15) and inside the composite of the frame (lag stage 27).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The wall time of the steps of a frame's drawing, and the size of what
/// the frame sent to the GPU (lag stage 15, lag stage 27).
///
/// The steps belong to two calls. `upload`, `submit`, `hand`, and
/// `effects` are disjoint parts of `RenderTiming::world`, and
/// `Renderer::draw_world` returns them. They do not cover all of it: the
/// camera, the section list, and the culling are outside every step.
/// `overlay`, `composite`, and `readback` are the steps of
/// `Renderer::compose`, which returns them, and they are no part of
/// `RenderTiming::world`. `Renderer::show_offscreen` returns `overlay`,
/// `composite`, and `wait` in their place: it reads nothing back and
/// waits for the GPU instead. `plus` joins the parts of the calls of one
/// frame.
///
/// On the CPU path `upload`, `submit`, `overlay`, `composite`,
/// `readback`, and `wait` stay zero. It is plain data: it holds no
/// handle and does no I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderParts {
  /// Turning the frame's batches into vertex bytes and writing them, the
  /// uniforms, and the draw slots to the GPU queue.
  pub upload: Duration,
  /// Recording the render passes of the world and the hand and
  /// submitting them.
  pub submit: Duration,
  /// Writing the overlay of the HUD and the screens to the GPU queue for
  /// the composite pass, with the tables of the screen effects when one
  /// is on (lag stage 27).
  pub overlay: Duration,
  /// Recording the composite pass, which lays the overlay over the world
  /// on the GPU, and submitting it (lag stage 27).
  pub composite: Duration,
  /// Waiting for the GPU and copying the composed picture back to the
  /// CPU. The wait covers the world's passes as well as the composite,
  /// since nothing waits for the GPU before it. Zero for a frame that
  /// is not read back.
  pub readback: Duration,
  /// Waiting for the GPU to finish the passes of a frame that is
  /// neither read back nor shown in a window (`Renderer::show_offscreen`,
  /// lag stage 27, the present to the window). The frame bench waits
  /// here, so that its frames are not submitted faster than the GPU
  /// draws them. The wait covers the world's passes as well as the
  /// composite. Zero for every other frame.
  pub wait: Duration,
  /// The first-person hand, drawn and laid over the frame on the CPU
  /// path. The GPU path draws the hand inside `submit`, so this stays
  /// near zero there.
  pub hand: Duration,
  /// The full-screen effects of freezing, sleep, nausea, and the portal:
  /// their tables, and on the CPU path their pass over the frame.
  pub effects: Duration,
  /// The bytes of batch vertices written this frame: the entities, the
  /// lines, and the textured geometry. Section meshes are not counted,
  /// since they are uploaded once.
  pub batch_bytes: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RenderParts {
  /// The same parts, with `hand` and `effects` as the times of the hand
  /// and of the full-screen effects.
  pub fn with_overlays(self, hand: Duration, effects: Duration) -> Self {
    RenderParts {
      hand,
      effects,
      ..self
    }
  }

  /// The parts of two calls of one frame, added step by step: those that
  /// `Renderer::draw_world` returned and those that `Renderer::compose`
  /// or `Renderer::show_offscreen` returned.
  pub fn plus(self, other: RenderParts) -> RenderParts {
    RenderParts {
      upload: self.upload + other.upload,
      submit: self.submit + other.submit,
      overlay: self.overlay + other.overlay,
      composite: self.composite + other.composite,
      readback: self.readback + other.readback,
      wait: self.wait + other.wait,
      hand: self.hand + other.hand,
      effects: self.effects + other.effects,
      batch_bytes: self.batch_bytes + other.batch_bytes,
    }
  }

  /// The time the steps cover together: those inside the world's drawing
  /// and those of the composite.
  pub fn covered(&self) -> Duration {
    self.upload
      + self.submit
      + self.overlay
      + self.composite
      + self.readback
      + self.wait
      + self.hand
      + self.effects
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A duration of `n` milliseconds.
  fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
  }

  #[test]
  fn default_parts_cover_no_time() {
    let parts = RenderParts::default();
    assert_eq!(parts.covered(), Duration::ZERO);
    assert_eq!(parts.batch_bytes, 0);
  }

  #[test]
  fn the_overlays_keep_the_gpu_steps() {
    let gpu = RenderParts {
      upload: ms(4),
      submit: ms(2),
      batch_bytes: 72,
      ..RenderParts::default()
    };
    let parts = gpu.with_overlays(ms(5), ms(1));
    assert_eq!(parts.upload, ms(4));
    assert_eq!(parts.submit, ms(2));
    assert_eq!(parts.hand, ms(5));
    assert_eq!(parts.effects, ms(1));
    assert_eq!(parts.batch_bytes, 72);
    assert_eq!(parts.covered(), ms(12));
  }

  #[test]
  fn the_composite_joins_the_world_step_by_step() {
    let world = RenderParts {
      upload: ms(4),
      submit: ms(2),
      hand: ms(1),
      effects: ms(1),
      batch_bytes: 72,
      ..RenderParts::default()
    };
    let composed = RenderParts {
      overlay: ms(3),
      composite: ms(1),
      readback: ms(6),
      ..RenderParts::default()
    };
    let parts = world.plus(composed);
    assert_eq!(parts.upload, ms(4));
    assert_eq!(parts.submit, ms(2));
    assert_eq!(parts.overlay, ms(3));
    assert_eq!(parts.composite, ms(1));
    assert_eq!(parts.readback, ms(6));
    assert_eq!(parts.hand, ms(1));
    assert_eq!(parts.effects, ms(1));
    assert_eq!(parts.batch_bytes, 72);
    assert_eq!(parts, composed.plus(world), "the order does not matter");
  }

  #[test]
  fn every_step_counts_toward_the_covered_time() {
    let parts = RenderParts {
      upload: ms(1),
      submit: ms(2),
      overlay: ms(4),
      composite: ms(8),
      readback: ms(16),
      wait: ms(128),
      hand: ms(32),
      effects: ms(64),
      batch_bytes: 9,
    };
    assert_eq!(parts.covered(), ms(255));
    // Adding nothing changes nothing.
    assert_eq!(parts.plus(RenderParts::default()), parts);
  }

  #[test]
  fn the_wait_of_an_unread_frame_joins_the_world_as_a_step_of_its_own() {
    let world = RenderParts {
      upload: ms(4),
      submit: ms(2),
      ..RenderParts::default()
    };
    let offscreen = RenderParts {
      overlay: ms(1),
      composite: ms(1),
      wait: ms(3),
      ..RenderParts::default()
    };
    let parts = world.plus(offscreen);
    assert_eq!(parts.wait, ms(3));
    assert_eq!(parts.readback, Duration::ZERO, "nothing was read back");
    assert_eq!(parts.covered(), ms(11));
    assert_eq!(parts.plus(offscreen).wait, ms(6));
  }
}
