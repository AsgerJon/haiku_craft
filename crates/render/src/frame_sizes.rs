//! FrameSizes: how many pixels the world and the GUI of a frame have (R160,
//! R706).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most pixels the GUI of a frame may have (R160). The HUD and the
/// screens are painted by the processor and sent to the GPU, and a pixel of
/// the GUI has to be large enough to be read, so in a window with more
/// pixels one of the GUI covers a square of 2 by 2 or more. 1920 by 1080
/// fits.
///
/// A world whose frames go through the processor keeps to it too: at 4K the
/// readback of a frame alone took about 50 ms.
const MAX_GUI_PIXELS: u64 = 2_100_000;

/// The largest scale that the budget may raise a window to (R160).
const MAX_BUDGET_SCALE: u32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The two sizes of a frame, each as width and height in pixels (R706).
///
/// The world has the pixels of the window over the `render_scale` of the
/// options, without a limit. The GUI has fewer in a large window, and the
/// composite lays each of its pixels over a square of the world's. Where the
/// frames go through the processor both have the size of the GUI, which is
/// how every frame was before R706.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FrameSizes {
  /// The size of the picture of the world: of the framebuffer, the target
  /// on the GPU, and the screen effects.
  pub(crate) world: (u32, u32),
  /// The size of the overlay with the HUD and the screens.
  pub(crate) gui: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FrameSizes {
  /// The sizes of a frame for a `window` of so many pixels (width, height)
  /// at the render scale `scale`. `limited` says that the world keeps to
  /// the budget of the GUI, since its frames go through the processor.
  ///
  /// Each side is that of the window divided by a whole number, at least 1
  /// pixel.
  ///
  /// # Panics
  ///
  /// When `scale` is 0.
  pub(crate) fn of(
    window: (u32, u32),
    scale: u32,
    limited: bool,
  ) -> FrameSizes {
    let gui = window_over(window, budget_scale(window, scale));
    let world = if limited {
      gui
    } else {
      window_over(window, scale)
    };
    FrameSizes { world, gui }
  }

  /// How many pixels of the world lie under one of the GUI, across and down
  /// alike: 1 where both have one size, and never less. What has a size in
  /// pixels, as the shifts of the screen effects, is that many times as
  /// large in the world, so that it looks as it did when the world had the
  /// pixels of the GUI.
  pub(crate) fn grain(&self) -> f64 {
    f64::from(self.world.1) / f64::from(self.gui.1)
  }

  /// `grain` in whole pixels, for what is drawn with whole ones: how thick a
  /// line is and how wide a star.
  pub(crate) fn thickness(&self) -> u32 {
    self.grain().round() as u32
  }
}

/// The size of `window` divided by `scale`, at least 1 pixel on a side.
fn window_over(window: (u32, u32), scale: u32) -> (u32, u32) {
  ((window.0 / scale).max(1), (window.1 / scale).max(1))
}

/// The scale at which a `window` keeps to the budget: the `requested` one,
/// raised by whole steps until there are at most `MAX_GUI_PIXELS` pixels
/// (R160).
///
/// # Panics
///
/// When `requested` is 0.
fn budget_scale(window: (u32, u32), requested: u32) -> u32 {
  assert!(requested >= 1, "the render scale must be at least 1");
  let mut scale = requested;
  loop {
    let (width, height) = window_over(window, scale);
    let pixels = u64::from(width) * u64::from(height);
    if pixels <= MAX_GUI_PIXELS || scale >= MAX_BUDGET_SCALE {
      return scale;
    }
    scale += 1;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A window of 1080 rows, which is within the budget.
  const FULL_HD: (u32, u32) = (1920, 1080);

  /// A window of 1440 rows.
  const QHD: (u32, u32) = (2560, 1440);

  /// A window of 2160 rows, a 4K screen.
  const UHD: (u32, u32) = (3840, 2160);

  #[test]
  fn frame_is_the_window_over_the_render_scale() {
    // R160: the size of the GUI, and of a world that is limited to it.
    let sizes = [
      ((640, 480), 2, (320, 240)),
      ((3, 1), 2, (1, 1)),
      (FULL_HD, 1, FULL_HD),
      (QHD, 1, (1280, 720)),
      (UHD, 1, FULL_HD),
      (UHD, 2, FULL_HD),
    ];
    for (window, scale, want) in sizes {
      let limited = FrameSizes::of(window, scale, true);
      assert_eq!(limited.gui, want, "{window:?} at {scale}");
      assert_eq!(limited.world, want, "{window:?} at {scale}");
      assert_eq!((limited.grain(), limited.thickness()), (1.0, 1));
      let sharp = FrameSizes::of(window, scale, false);
      assert_eq!(sharp.gui, want, "the GUI is the same either way");
    }
  }

  #[test]
  fn r706_the_world_has_every_pixel_of_the_window_at_scale_one() {
    for window in [(854, 480), FULL_HD, QHD, UHD, (7680, 4320)] {
      let sizes = FrameSizes::of(window, 1, false);
      assert_eq!(sizes.world, window);
    }
  }

  #[test]
  fn r706_the_render_scale_turns_the_world_down_and_not_the_gui() {
    // In a window over Full HD the scale 2 is the picture from before.
    let (sharp, coarse) =
      (FrameSizes::of(UHD, 1, false), FrameSizes::of(UHD, 2, false));
    assert_eq!(coarse.world, FULL_HD);
    assert_eq!(coarse.gui, sharp.gui);
    assert_eq!(coarse, FrameSizes::of(UHD, 1, true));
  }

  #[test]
  fn r706_a_pixel_of_the_gui_lies_over_whole_pixels_of_the_world() {
    let grain = |window, scale| FrameSizes::of(window, scale, false).grain();
    assert_eq!(grain(FULL_HD, 1), 1.0);
    assert_eq!(grain(FULL_HD, 2), 1.0);
    assert_eq!(grain(QHD, 1), 2.0);
    assert_eq!(grain(UHD, 1), 2.0);
    assert_eq!(grain((7680, 4320), 1), 4.0);
    // An odd side leaves a pixel over, which makes no line thicker.
    let odd = FrameSizes::of((2561, 1441), 1, false);
    assert_eq!((odd.gui, odd.thickness()), ((1280, 720), 2));
  }

  #[test]
  #[should_panic(expected = "at least 1")]
  fn r706_a_render_scale_of_zero_is_refused() {
    FrameSizes::of(FULL_HD, 0, false);
  }
}
