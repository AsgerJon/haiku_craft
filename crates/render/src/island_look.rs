//! IslandLook: an island of the screen of the bath, as the painter draws it
//! (docs/aether_design.md, 11.1; R620).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::pack_image::PackImage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The way in canvas units over which an island fades out before an end of
/// what is shown that cuts it (APPROX, R620).
const FADES_OVER: i32 = 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One island of the screen of the bath: its picture, where that goes, and
/// how much of it is seen. All places are in canvas units.
#[derive(Clone, Copy, Debug)]
pub struct IslandLook<'a> {
  /// The picture, one texel to a block, with the light at the place in it
  /// (`Renderer::island`).
  pub picture: &'a PackImage,
  /// The area for the picture: its left, its top, its width and its height.
  pub place: (i32, i32, i32, i32),
  /// How much of the island is there, from 0 for clear to 1.
  pub alpha: f32,
  /// Whether a white light lies behind it, as behind the picked one.
  pub lit: bool,
  /// Whether he can wake there. An island that is not open is pale.
  pub open: bool,
  /// The top and the bottom of what is shown. An end that lies inside
  /// `place` cuts the island, which fades out before it.
  pub shown: (i32, i32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl IslandLook<'_> {
  /// The side of a texel of the picture in pixels of the screen, at
  /// `gui_scale` pixels for a canvas unit. It is a whole number, so that no
  /// texel is wider than its neighbour: the largest with which the picture
  /// has room in `place`, and 1 at least.
  pub(crate) fn texel_side(&self, gui_scale: u32) -> i32 {
    let (_, _, w, h) = self.place;
    let scale = gui_scale as i32;
    let across = w * scale / self.picture.width() as i32;
    let down = h * scale / self.picture.height() as i32;
    across.min(down).max(1)
  }

  /// The pixel of the screen with the top left corner of the picture, which
  /// lies in the middle of `place`.
  pub(crate) fn corner(&self, gui_scale: u32) -> (i32, i32) {
    let (x, y, w, h) = self.place;
    let scale = gui_scale as i32;
    let side = self.texel_side(gui_scale);
    let left_over = w * scale - side * self.picture.width() as i32;
    let under = h * scale - side * self.picture.height() as i32;
    (x * scale + left_over / 2, y * scale + under / 2)
  }

  /// How much is seen of a row of texels that begins at the pixel row `top`
  /// and ends before `end`, from 0 to 1. No part of a row that is seen lies
  /// beyond an end that cuts the island, and nothing is seen of an island
  /// that lies beyond one as a whole.
  pub(crate) fn seen(&self, (top, end): (i32, i32), gui_scale: u32) -> f32 {
    let (_, y, _, h) = self.place;
    let (first, last) = self.shown;
    if first >= y + h || last <= y {
      return 0.0;
    }
    let scale = gui_scale as i32;
    let way = (FADES_OVER * scale) as f32;
    let mut seen = 1.0_f32;
    if first > y {
      seen = seen.min((top - first * scale) as f32 / way);
    }
    if last < y + h {
      seen = seen.min((last * scale - end) as f32 / way);
    }
    seen.max(0.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A clear picture of the size of an island.
  fn picture() -> PackImage {
    PackImage::new(129, 144, vec![0; 129 * 144])
  }

  /// The island of `picture` at `place` on a canvas of which `shown` is
  /// seen.
  fn look(
    picture: &PackImage,
    place: (i32, i32, i32, i32),
    shown: (i32, i32),
  ) -> IslandLook<'_> {
    IslandLook {
      picture,
      place,
      alpha: 1.0,
      lit: false,
      open: true,
      shown,
    }
  }

  #[test]
  fn r620_a_texel_has_whole_pixels_and_the_picture_lies_in_the_middle() {
    let picture = picture();
    // For each size of a card the side of a texel and the corner at the
    // scales 1 to 4. At 2, that of the owner, it is 4, 3 and 2.
    let large = [
      (2, (100, 50)),
      (4, (200, 100)),
      (6, (300, 150)),
      (8, (400, 200)),
    ];
    let middle = [
      (1, (132, 86)),
      (3, (200, 100)),
      (4, (333, 186)),
      (6, (401, 200)),
    ];
    let small = [
      (1, (100, 50)),
      (2, (200, 100)),
      (3, (300, 150)),
      (4, (400, 200)),
    ];
    for ((w, h), wanted) in
      [((258, 288), large), ((194, 216), middle), ((129, 144), small)]
    {
      let look = look(&picture, (100, 50, w, h), (0, 540));
      for (scale, (side, corner)) in (1..=4_u32).zip(wanted) {
        let what = format!("{w} by {h} at scale {scale}");
        assert_eq!(look.texel_side(scale), side, "{what}");
        assert_eq!(look.corner(scale), corner, "{what}");
        assert!(side * 129 <= w * scale as i32, "{what}");
        assert!(side * 144 <= h * scale as i32, "{what}");
      }
    }
    let tiny = look(&picture, (0, 0, 60, 60), (0, 540));
    assert_eq!(tiny.texel_side(1), 1, "never nothing");
  }

  #[test]
  fn r620_an_end_that_cuts_the_island_fades_it_out_over_24_units() {
    let picture = picture();
    // Whole: neither end lies in it, however near they are.
    let whole = look(&picture, (0, 36, 129, 144), (36, 180));
    for top in [72, 100, 358] {
      assert_eq!(whole.seen((top, top + 2), 2), 1.0, "row {top}");
    }
    let above = look(&picture, (0, 20, 129, 144), (36, 504));
    // The end lies at the pixel row 72, and the island is whole from 120.
    for (top, want) in
      [(40, 0.0), (70, 0.0), (72, 0.0), (96, 0.5), (120, 1.0), (326, 1.0)]
    {
      assert_eq!(above.seen((top, top + 2), 2), want, "row {top}");
    }
    let below = look(&picture, (0, 400, 129, 144), (36, 504));
    // The end lies at the pixel row 1008.
    for (top, want) in
      [(800, 1.0), (958, 1.0), (982, 0.5), (1006, 0.0), (1086, 0.0)]
    {
      assert_eq!(below.seen((top, top + 2), 2), want, "row {top}");
    }
    // Out of view, with nothing of its light left either.
    for shown in [(164, 504), (-90, 20)] {
      let away = look(&picture, (0, 20, 129, 144), shown);
      for top in [30, 40, 328, 338] {
        assert_eq!(away.seen((top, top + 2), 2), 0.0, "row {top}");
      }
    }
  }
}
