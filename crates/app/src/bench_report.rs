//! BenchReport: the summaries of every timed part of a frame bench.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::bench_frame::BenchFrame;
use crate::bench_stat::BenchStat;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The milliseconds in one second.
const MILLIS_PER_SECOND: f64 = 1000.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The summaries of every timed part over the frames of a bench (lag
/// stage 15).
#[derive(Clone, Copy, Debug, Default)]
pub struct BenchReport {
  /// The whole frame.
  total: BenchStat,
  /// The world's drawing without the entities and the mesh build.
  world: BenchStat,
  /// The batch bytes and the queue writes, inside `world`.
  upload: BenchStat,
  /// The render passes of the world and the hand and their submit,
  /// inside `world`.
  submit: BenchStat,
  /// The first-person hand, inside `world`.
  hand: BenchStat,
  /// The full-screen effects, inside `world`.
  effects: BenchStat,
  /// The entity models.
  entities: BenchStat,
  /// The main thread's share of the chunk meshes.
  mesh_build: BenchStat,
  /// The HUD painting, with the emptying of its overlay, and on the CPU
  /// path the laying of the overlay over the frame.
  hud: BenchStat,
  /// The upload of the overlay and of the effect tables for the GPU
  /// composite. It is a part of its own, outside `world` and `hud`.
  overlay: BenchStat,
  /// The composite pass of the GPU and its submit. It is a part of its
  /// own, outside `world` and `hud`.
  composite: BenchStat,
  /// The wait for the GPU to finish a frame that is not read back. It
  /// is a part of its own, outside `world` and `hud`, and it covers the
  /// GPU's drawing of the world as well as the composite.
  wait: BenchStat,
  /// The wait for the GPU and the copy back of the composed picture. It
  /// is a part of its own, outside `world` and `hud`. A timed frame is
  /// not read back, so it is zero unless a frame says otherwise.
  readback: BenchStat,
  /// The scaling into the window buffer on the CPU path. Zero on the
  /// GPU path, whose composite pass draws at the size of the window.
  present: BenchStat,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BenchReport {
  /// Adds the times of one frame.
  pub fn add(&mut self, frame: &BenchFrame) {
    let parts = frame.timing.parts;
    self.total.add(frame.total);
    self.world.add(frame.timing.world);
    self.upload.add(parts.upload);
    self.submit.add(parts.submit);
    self.hand.add(parts.hand);
    self.effects.add(parts.effects);
    self.entities.add(frame.timing.entities);
    self.mesh_build.add(frame.timing.mesh_build);
    self.hud.add(frame.hud);
    self.overlay.add(parts.overlay);
    self.composite.add(parts.composite);
    self.wait.add(parts.wait);
    self.readback.add(parts.readback);
    self.present.add(frame.present);
  }

  /// The frame rate that the mean frame gives, or zero with no frame.
  pub fn fps(&self) -> f64 {
    let mean = self.total.mean_ms();
    if mean > 0.0 {
      MILLIS_PER_SECOND / mean
    } else {
      0.0
    }
  }

  /// One line per part, the whole frame first with its frame rate. The
  /// indented lines are steps inside the world's line. Every other line
  /// is a part of its own, so those lines add up to at most the frame.
  /// A step that a frame did not run reads zero: `overlay`, `composite`,
  /// and `gpu wait` on the CPU path, `present` on the GPU path, and
  /// `readback` on both.
  pub fn lines(&self) -> Vec<String> {
    vec![
      format!("{}   ({:.1} fps)", self.total.line("frame"), self.fps()),
      self.world.line("world"),
      self.upload.line("  upload"),
      self.submit.line("  submit"),
      self.hand.line("  hand"),
      self.effects.line("  effects"),
      self.entities.line("entities"),
      self.mesh_build.line("mesh build"),
      self.hud.line("hud"),
      self.overlay.line("overlay"),
      self.composite.line("composite"),
      self.wait.line("gpu wait"),
      self.readback.line("readback"),
      self.present.line("present"),
    ]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::time::Duration;

  use haiku_render::RenderTiming;

  use super::*;

  /// A frame whose every time is `n` milliseconds.
  fn frame_of(n: u64) -> BenchFrame {
    let d = Duration::from_millis(n);
    BenchFrame {
      total: d,
      timing: RenderTiming::new(d, Duration::ZERO, d, 0),
      hud: d,
      present: d,
      triangles: 0,
      entities: 0,
    }
  }

  #[test]
  fn the_report_averages_its_frames() {
    let mut report = BenchReport::default();
    report.add(&frame_of(2));
    report.add(&frame_of(4));
    assert!((report.total.mean_ms() - 3.0).abs() < 1e-9);
    assert!((report.hud.mean_ms() - 3.0).abs() < 1e-9);
    assert!((report.present.greatest_ms() - 4.0).abs() < 1e-9);
    assert!((report.fps() - 1000.0 / 3.0).abs() < 1e-6);
  }

  #[test]
  fn an_empty_report_has_no_frame_rate() {
    let report = BenchReport::default();
    assert_eq!(report.fps(), 0.0);
  }

  #[test]
  fn the_report_has_one_line_per_part() {
    let lines = BenchReport::default().lines();
    assert_eq!(lines.len(), 14);
    assert!(lines[0].contains("frame"), "{}", lines[0]);
    assert!(lines[8].contains("hud"), "{}", lines[8]);
    assert!(lines[9].contains("overlay"), "{}", lines[9]);
    assert!(lines[10].contains("composite"), "{}", lines[10]);
    assert!(lines[11].contains("gpu wait"), "{}", lines[11]);
    assert!(lines[12].contains("readback"), "{}", lines[12]);
    assert!(lines[13].contains("present"), "{}", lines[13]);
  }

  #[test]
  fn the_steps_of_the_composite_have_lines_of_their_own() {
    use haiku_render::RenderParts;
    // The readback is not a step inside the world: it is not indented,
    // and it takes the time the composite reported.
    let composed = RenderParts {
      overlay: Duration::from_millis(1),
      composite: Duration::from_millis(2),
      readback: Duration::from_millis(6),
      ..RenderParts::default()
    };
    let mut frame = frame_of(10);
    frame.timing = frame.timing.with_parts(composed);
    let mut report = BenchReport::default();
    report.add(&frame);
    assert!((report.overlay.mean_ms() - 1.0).abs() < 1e-9);
    assert!((report.composite.mean_ms() - 2.0).abs() < 1e-9);
    assert!((report.readback.mean_ms() - 6.0).abs() < 1e-9);
    // Every line starts with two spaces, and a step inside the world
    // with two more.
    let lines = report.lines();
    for at in [9, 10, 11, 12] {
      assert!(!lines[at].starts_with("   "), "{}", lines[at]);
    }
    for at in [2, 3, 4, 5] {
      assert!(lines[at].starts_with("    "), "{}", lines[at]);
    }
  }

  #[test]
  fn stage21_a_frame_that_is_not_read_back_reports_its_wait_alone() {
    use haiku_render::RenderParts;
    // The steps of a timed GPU frame: the composite at window size and
    // the wait for the GPU, with no readback and no present.
    let shown = RenderParts {
      overlay: Duration::from_millis(1),
      composite: Duration::from_millis(2),
      wait: Duration::from_millis(3),
      ..RenderParts::default()
    };
    let mut frame = frame_of(10);
    frame.timing = frame.timing.with_parts(shown);
    frame.present = Duration::ZERO;
    let mut report = BenchReport::default();
    report.add(&frame);
    assert!((report.wait.mean_ms() - 3.0).abs() < 1e-9);
    assert_eq!(report.readback.mean_ms(), 0.0);
    assert_eq!(report.present.mean_ms(), 0.0);
    let lines = report.lines();
    assert!(lines[11].contains("3.000"), "{}", lines[11]);
    assert!(lines[12].contains("0.000"), "{}", lines[12]);
    assert!(lines[13].contains("0.000"), "{}", lines[13]);
  }
}
