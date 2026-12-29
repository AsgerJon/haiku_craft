//! TotemView: one picture of a pop at a moment, for the renderer (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::{
  TotemAnimation, TotemFlight, TotemKeyframe, TotemMotion, TotemPose,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One picture of a pop at a moment, for the renderer: which animation it
/// belongs to, and how long that has run. The renderer knows the pictures
/// by the name of the animation, and asks which of them shows and where.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TotemView<'a> {
  /// The animation.
  pub animation: &'a TotemAnimation,
  /// The ticks since its start, with the part of the running tick.
  pub elapsed: f32,
  /// The side that a flight swings out to: 1 for the right and -1 for the
  /// left.
  pub side: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemView<'_> {
  /// Which of the `count` pictures of the animation shows, from 0.
  ///
  /// # Panics
  ///
  /// When `count` is 0.
  pub fn frame(&self, count: usize) -> usize {
    self.animation.frame_at(self.elapsed, count)
  }

  /// Where the picture is drawn on a screen of `screen` pixels, its width
  /// and its height. `pixel` is how many of these pixels one pixel of the
  /// window is: 1 on the window itself, and less on a frame that is
  /// smaller and is stretched over the window. `aspect` is the width of
  /// the picture over its height, from `TotemAnimation::aspect`.
  pub fn pose(
    &self,
    screen: (f32, f32),
    pixel: f32,
    aspect: f32,
  ) -> TotemPose {
    let (width, height) = screen;
    let shown = self.animation;
    let ticks = shown.duration_ticks.max(1) as f32;
    let time = (self.elapsed / ticks).clamp(0.0, 1.0);
    match &shown.motion {
      TotemMotion::Keyframes(path) => {
        let at = TotemKeyframe::at(path, time);
        let tall = at.size * height;
        TotemPose {
          x: at.x * width + at.offset_x * pixel,
          y: at.y * height + at.offset_y * pixel,
          width: tall * aspect,
          height: tall,
          rotation: at.rotation,
          mirrored: at.flip,
          alpha: at.alpha * shown.alpha,
        }
      }
      TotemMotion::Flight => {
        let at = TotemFlight::at(time, self.side);
        let tall = at.size * shown.size_scale * height;
        let short = width.min(height);
        TotemPose {
          x: width / 2.0 + at.aside * short,
          y: height / 2.0 + at.below * short,
          width: tall * aspect * at.facing.abs(),
          height: tall,
          rotation: at.lean,
          mirrored: at.facing < 0.0,
          alpha: shown.alpha,
        }
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::totem::TotemFrames;

  /// The view of `animation` after `elapsed` ticks, to the right.
  fn view(animation: &TotemAnimation, elapsed: f32) -> TotemView<'_> {
    TotemView {
      animation,
      elapsed,
      side: 1.0,
    }
  }

  #[test]
  fn r580_a_still_picture_stands_in_the_middle_of_any_screen() {
    let a = TotemAnimation::new("x", TotemFrames::Files(Vec::new()));
    let pose = view(&a, 12.5).pose((800.0, 400.0), 1.0, 1.5);
    assert_eq!((pose.x, pose.y), (400.0, 200.0));
    assert_eq!((pose.width, pose.height), (300.0, 200.0));
    assert_eq!((pose.rotation, pose.mirrored), (0.0, false));
    assert_eq!(pose.alpha, 1.0);
  }

  #[test]
  fn r580_a_shift_is_in_pixels_of_the_window() {
    // The path of the README: 819 pixels from the left to the right.
    let mut a = TotemAnimation::new("x", TotemFrames::Files(Vec::new()));
    let start = TotemKeyframe {
      offset_x: -819.0,
      y: 0.62,
      size: 0.6,
      ..TotemKeyframe::FIRST
    };
    let end = TotemKeyframe {
      time: 1.0,
      offset_x: 819.0,
      ..start
    };
    a.motion = TotemMotion::Keyframes(vec![start, end]);
    a.alpha = 0.5;
    let pose = view(&a, 0.0).pose((1920.0, 1000.0), 1.0, 1.0);
    assert_eq!((pose.x, pose.y), (141.0, 620.0));
    assert_eq!((pose.height, pose.alpha), (600.0, 0.5));
    let half = view(&a, 0.0).pose((960.0, 500.0), 0.5, 1.0);
    assert_eq!(half.x, 70.5, "a frame of half the size shows the same");
    let middle = view(&a, 20.0).pose((1920.0, 1000.0), 1.0, 1.0);
    assert_eq!(middle.x, 960.0);
  }

  #[test]
  fn r580_the_flight_is_drawn_at_57_percent_of_the_height_at_most() {
    let mut a = TotemAnimation::built_in();
    // Tick 30 of 40: near, no longer turning.
    let pose = view(&a, 30.0).pose((800.0, 1000.0), 1.0, 1.0);
    assert!((pose.height - 570.0).abs() < 1e-3, "{}", pose.height);
    assert_eq!(pose.width, pose.height, "it faces the viewer");
    assert!(!pose.mirrored);
    assert!(pose.x > 400.0, "it swings to the right");
    a.size_scale = 0.5;
    a.alpha = 0.6;
    let small = view(&a, 30.0).pose((800.0, 1000.0), 1.0, 1.0);
    assert!((small.height - 285.0).abs() < 1e-3, "{}", small.height);
    assert_eq!(small.alpha, 0.6);
    let start = view(&a, 0.0).pose((800.0, 1000.0), 1.0, 1.0);
    assert!(start.mirrored, "it starts turned away");
  }

  #[test]
  fn r580_a_screen_without_pixels_shows_nothing() {
    let still = TotemAnimation::new("x", TotemFrames::Files(Vec::new()));
    for a in [still, TotemAnimation::built_in()] {
      let pose = view(&a, 20.0).pose((0.0, 0.0), 1.0, 1.0);
      assert!(!pose.is_visible());
      assert_eq!(pose.finder()(0.0, 0.0), None);
    }
  }
}
