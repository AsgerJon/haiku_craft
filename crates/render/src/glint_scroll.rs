//! GlintScroll: where the moving picture of the shimmer lies over the
//! pixels of a frame (L6141, R590).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::glint_art::GLINT_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The canvas units that the picture covers before it repeats: the width of
/// four icons, so an icon shows one or two of its stripes (APPROX, R590).
/// In the world a unit is a 16th of a block of the item or of the model.
pub(crate) const GLINT_UNITS: u32 = 64;

/// The speed of the shimmer, the default of the option "glint speed"
/// (L5978), which this game does not offer.
const GLINT_SPEED: f64 = 0.5;

/// The seconds in which the picture moves by its own width to the right, at
/// a speed of 1 (APPROX, R590). At the default speed a stripe crosses an
/// icon in two seconds.
const ACROSS_SECONDS: f64 = 4.0;

/// The seconds in which the picture moves by its own height down, at a
/// speed of 1 (APPROX, R590).
const DOWN_SECONDS: f64 = 8.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the picture of the shimmer lies over the frame (R590).
///
/// The picture lies over the whole frame, and an enchanted item shows the
/// part that is over it, so the stripes run on from one slot to the next.
/// It moves by whole texels of the picture, 32 a second to the right and 16
/// down, so it moves alike at every GUI scale. Every step is in whole
/// numbers, so that the composite pass of the GPU finds the same texel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlintScroll {
  /// The pixels of the frame that the picture covers along each side.
  pub(crate) span: u32,
  /// The texels of the picture that are added across and down to the place
  /// that a pixel has in the picture, each below `GLINT_SIDE`.
  pub(crate) shift: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GlintScroll {
  /// The place of the picture at `seconds` for icons that are painted with
  /// `scale` pixels to a canvas unit. It moves to the right and down.
  ///
  /// # Panics
  ///
  /// When `scale` is 0.
  pub(crate) fn at(seconds: f64, scale: u32) -> GlintScroll {
    assert!(scale > 0, "a canvas unit has pixels");
    let shift = |period: f64| {
      // What a pixel shows lay to the left of it and above it before.
      let moved = gone(seconds, period) * f64::from(GLINT_SIDE);
      (GLINT_SIDE - moved as u32) % GLINT_SIDE
    };
    GlintScroll {
      span: GLINT_UNITS * scale,
      shift: (shift(ACROSS_SECONDS), shift(DOWN_SECONDS)),
    }
  }

  /// What is added to a place on an item or on worn armour in the world at
  /// `seconds`, in texels of the picture across and down, to find its place
  /// in the picture: over 0, and `GLINT_SIDE` at the most. The picture
  /// moves as it does on the screen, but not by whole texels.
  pub(crate) fn in_world(seconds: f64) -> [f32; 2] {
    [ACROSS_SECONDS, DOWN_SECONDS].map(|period| {
      ((1.0 - gone(seconds, period)) * f64::from(GLINT_SIDE)) as f32
    })
  }

  /// The column and the row of the texel of the picture that lies over the
  /// pixel at column `x` and row `y`.
  pub(crate) fn texel(self, x: u32, y: u32) -> (u32, u32) {
    let along = |at: u32, shift: u32| {
      (at % self.span * GLINT_SIDE / self.span + shift) % GLINT_SIDE
    };
    (along(x, self.shift.0), along(y, self.shift.1))
  }
}

/// The share of its side that the picture has moved by at `seconds`, from 0
/// to less than 1, when it takes `period` seconds for all of it at a speed
/// of 1.
fn gone(seconds: f64, period: f64) -> f64 {
  (seconds * GLINT_SPEED / period).rem_euclid(1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r590_the_picture_moves_right_and_down_and_comes_round() {
    let still = GlintScroll::at(0.0, 2);
    assert_eq!((still.span, still.shift), (128, (0, 0)));
    assert_eq!(still.texel(0, 0), (0, 0));
    assert_eq!(still.texel(127, 64), (254, 128));
    assert_eq!(still.texel(128, 129), (0, 2), "it repeats");
    // In one second it has gone an eighth of its width and a sixteenth of
    // its height: what lay over (0, 0) lies over (16, 8).
    let later = GlintScroll::at(1.0, 2);
    assert_eq!(later.shift, (224, 240));
    assert_eq!(later.texel(16, 8), (0, 0));
    assert_eq!(GlintScroll::at(16.0, 2), still, "a whole round");
  }

  #[test]
  fn r590_the_picture_moves_in_steps_of_a_texel_at_every_scale() {
    // In a second it goes 32 texels to the right and 16 down. A pixel of
    // scale 1 covers four texels, and the picture does not jump by those.
    for scale in 1..=4 {
      let mut steps: Vec<(u32, u32)> = (0..64)
        .map(|at| GlintScroll::at(f64::from(at) / 64.0, scale).shift)
        .collect();
      steps.dedup();
      assert_eq!(steps.len(), 32, "at scale {scale}");
      assert_eq!(steps[..3], [(0, 0), (255, 0), (254, 255)]);
    }
  }

  #[test]
  fn r590_the_picture_moves_in_the_world_as_on_the_screen() {
    assert_eq!(GlintScroll::in_world(0.0), [256.0, 256.0]);
    // An eighth of its width and a sixteenth of its height in a second.
    assert_eq!(GlintScroll::in_world(1.0), [224.0, 240.0]);
    for tenth in 0..200 {
      let [x, y] = GlintScroll::in_world(f64::from(tenth) * 0.1);
      assert!(x > 0.0 && x <= 256.0 && y > 0.0 && y <= 256.0);
      // The same texel lies at the corner, but for whole texels.
      let scroll = GlintScroll::at(f64::from(tenth) * 0.1, 1);
      let (column, row) = scroll.texel(0, 0);
      let near = |at: f32, texel: u32| {
        let apart = (at - texel as f32).rem_euclid(256.0);
        !(1.001..=254.999).contains(&apart)
      };
      assert!(near(x, column) && near(y, row), "{scroll:?}: {x}, {y}");
    }
  }

  #[test]
  fn r590_every_texel_that_a_pixel_shows_is_in_the_picture() {
    for scale in 1..=6 {
      for tenth in 0..200 {
        let scroll = GlintScroll::at(f64::from(tenth) * 0.13, scale);
        let (across, down) = scroll.shift;
        assert!(across < GLINT_SIDE && down < GLINT_SIDE);
        for at in [0, 1, scroll.span - 1, scroll.span, 3839] {
          let (x, y) = scroll.texel(at, at);
          assert!(x < GLINT_SIDE && y < GLINT_SIDE, "{scroll:?}, {at}");
        }
      }
    }
  }
}
