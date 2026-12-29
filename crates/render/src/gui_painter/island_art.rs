//! The islands, the ink and the soft buttons of the screen of the bath in
//! the painter (docs/aether_design.md, 11; R620).
//!
//! A texel of an island is a square of whole pixels, never smoothed, and so
//! is the light behind the picked one, which lies on the same grid.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use super::*;
use crate::island_look::IslandLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The dark blue ink of all words of the screen (APPROX, R620).
const INK: u32 = 0xFF_26_30_4F;

/// White, of the light behind the picked island and of the soft buttons.
const WHITE: u32 = 0xFF_FF_FF_FF;

/// How white the light behind the picked island is in its middle (APPROX,
/// R620).
const GLOW: f32 = 0.7;

/// How far that light reaches beyond the picture at each side, in canvas
/// units. It stays on the card, which is 7 units wider there (APPROX, R620).
const GLOW_OUT: i32 = 6;

/// The mist that a pale island is mixed toward (APPROX, R620).
const MIST: Rgb = Rgb::from_hex(0xF1_F4_FD);

/// How far it is mixed toward it (APPROX, R620).
const PALE: f32 = 0.55;

/// How white a soft button is (APPROX, R620).
const SOFT: f32 = 0.45;

/// How white it is under the pointer (APPROX, R620).
const SOFT_POINTED: f32 = 0.70;

/// How white it is when it cannot be pressed (APPROX, R620).
const SOFT_OFF: f32 = 0.20;

/// How much ink its label has then (APPROX, R620).
const SOFT_OFF_INK: f32 = 0.45;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GuiPainter<'_> {
  /// Draws the island `look`: the white light behind it, when it has one,
  /// and its picture in the middle of its place, with a square of
  /// `IslandLook::texel_side` pixels for each texel. Nothing of the picture
  /// lies outside its place or beyond an end of what is shown.
  ///
  /// # Panics
  ///
  /// When the alpha of the island is outside 0 to 1.
  pub fn island(&mut self, look: &IslandLook<'_>) {
    assert!(
      (0.0..=1.0).contains(&look.alpha),
      "the alpha {} of an island is outside 0 to 1",
      look.alpha
    );
    if look.lit {
      self.island_light(look);
    }
    let scale = self.gui_scale;
    let side = look.texel_side(scale);
    let (left, top) = look.corner(scale);
    for row in 0..look.picture.height() {
      let y = top + row as i32 * side;
      let seen = look.alpha * look.seen((y, y + side), scale);
      if seen <= 0.0 {
        continue;
      }
      for column in 0..look.picture.width() {
        let texel = look.picture.texel(column, row);
        if texel >> 24 == 0 {
          continue;
        }
        let texel = if look.open { texel } else { paled(texel) };
        let x = left + column as i32 * side;
        self.island_texel((x, y), side, faded(texel, seen));
      }
    }
  }

  /// Draws `text` in the dark ink of the screen, without a shadow, in the
  /// middle of a strip that is given as its left, its top and its width.
  /// `alpha` of the ink is there, from 0 to 1.
  ///
  /// # Panics
  ///
  /// When `scale` is 0, or `alpha` is outside 0 to 1.
  pub fn ink(
    &mut self,
    (left, top, width): (i32, i32, i32),
    text: &str,
    scale: u32,
    alpha: f32,
  ) {
    assert!(scale >= 1, "text scale must be at least 1");
    assert!(
      (0.0..=1.0).contains(&alpha),
      "the alpha {alpha} of ink is outside 0 to 1"
    );
    let x = left + (width - text_span(text, scale)) / 2;
    self.glyphs_argb(x, top, text, faded(INK, alpha), scale);
  }

  /// Draws a soft button over `r`: white that lets the sky through, without
  /// the four corners, and the label in ink on it. One that cannot be
  /// pressed is pale, also under the pointer.
  pub fn soft_button(
    &mut self,
    r: (i32, i32, i32, i32),
    label: &str,
    hovered: bool,
    enabled: bool,
  ) {
    let (white, ink) = match (enabled, hovered) {
      (true, true) => (SOFT_POINTED, 1.0),
      (true, false) => (SOFT, 1.0),
      (false, _) => (SOFT_OFF, SOFT_OFF_INK),
    };
    let ground = faded(WHITE, white);
    let (x, y, w, h) = r;
    self.fill((x + 1, y, w - 2, 1), ground);
    self.fill((x, y + 1, w, h - 2), ground);
    self.fill((x + 1, y + h - 1, w - 2, 1), ground);
    let top = y + (h - GLYPH_ROWS as i32) / 2;
    self.ink((x, top, w), label, 1, ink);
  }

  /// Draws the white light behind the island `look`: an ellipse round the
  /// middle of its picture, on the same squares, that is gone `GLOW_OUT`
  /// units beyond it. It fades with the island.
  fn island_light(&mut self, look: &IslandLook<'_>) {
    let scale = self.gui_scale;
    let side = look.texel_side(scale);
    let (left, top) = look.corner(scale);
    let wide = look.picture.width() as i32;
    let high = look.picture.height() as i32;
    let out = GLOW_OUT * scale as i32 / side;
    // The way from the middle to the row or the column `at`, as a part of
    // that to the rim of the light.
    let part = |at: i32, across: i32| -> f32 {
      (2 * at + 1 - across) as f32 / (across + 2 * out) as f32
    };
    for row in -out..high + out {
      let y = top + row * side;
      let seen = look.alpha * look.seen((y, y + side), scale);
      if seen <= 0.0 {
        continue;
      }
      let down = part(row, high);
      for column in -out..wide + out {
        let along = part(column, wide);
        let far = along * along + down * down;
        if far < 1.0 {
          let white = GLOW * (1.0 - far * far) * seen;
          let x = left + column * side;
          self.island_texel((x, y), side, faded(WHITE, white));
        }
      }
    }
  }

  /// Blends `argb` over the square of `side` pixels of the screen whose top
  /// left pixel is `(x, y)`, as far as the overlay reaches.
  fn island_texel(&mut self, (x, y): (i32, i32), side: i32, argb: u32) {
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    for py in y.max(0)..(y + side).min(high) {
      for px in x.max(0)..(x + side).min(wide) {
        let index = py as usize * wide as usize + px as usize;
        self.overlay.blend(index, argb);
      }
    }
  }
}

/// `argb` with the part `share` of its alpha, from 0 to 1.
fn faded(argb: u32, share: f32) -> u32 {
  let alpha = ((argb >> 24) as f32 * share).round() as u32;
  (alpha << 24) | (argb & 0x00FF_FFFF)
}

/// The texel `argb` of an island where nothing is left: as if it lay in the
/// mist, with its alpha.
fn paled(argb: u32) -> u32 {
  let colour = Rgb::from_hex(argb & 0x00FF_FFFF);
  (argb & 0xFF00_0000) | colour.lerp(MIST, PALE).to_u32()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The place of a small picture on the overlay of most tests.
  const PLACE: (i32, i32, i32, i32) = (10, 10, 129, 144);

  /// The size of that overlay in canvas units.
  const CANVAS: (u32, u32) = (149, 164);

  /// The colour that an overlay has under an island.
  const GROUND: u32 = 0x80_12_34_56;

  /// The overlay of `size` pixels after `paint`, through a painter at
  /// `gui_scale` over `atlas`.
  fn painted<F>(
    atlas: &TextureAtlas,
    size: (u32, u32),
    gui_scale: u32,
    paint: F,
  ) -> Overlay
  where
    F: FnOnce(&mut GuiPainter<'_>),
  {
    let content = Content::get();
    let sky = SkyRenderer::new(false);
    let models = EntityModel::new(content);
    let mut overlay = Overlay::new(size.0, size.1);
    let mut sky_frame = Framebuffer::new(0, 0);
    {
      let mut painter = GuiPainter::new(
        &mut overlay,
        &mut sky_frame,
        gui_scale,
        content,
        &sky,
        &models,
        atlas,
      );
      paint(&mut painter);
    }
    overlay
  }

  /// The built-in texture sheet, whose font draws the words.
  fn plain_atlas() -> TextureAtlas {
    TextureAtlas::build(Content::get())
  }

  /// A picture of the size of an island whose texel `index` is
  /// `texel(index)`.
  fn picture(texel: impl Fn(u32) -> u32) -> PackImage {
    PackImage::new(129, 144, (0..129 * 144).map(texel).collect())
  }

  /// The island of `picture` at `place`, whole, not picked and open.
  fn look(
    picture: &PackImage,
    place: (i32, i32, i32, i32),
  ) -> IslandLook<'_> {
    IslandLook {
      picture,
      place,
      alpha: 1.0,
      lit: false,
      open: true,
      shown: (0, 10_000),
    }
  }

  /// The texel of `overlay` at column `x` and row `y`.
  fn at(overlay: &Overlay, x: u32, y: u32) -> u32 {
    overlay.texel((y * overlay.width() + x) as usize)
  }

  #[test]
  fn r620_every_texel_is_a_square_of_whole_pixels_inside_the_place() {
    let atlas = plain_atlas();
    // No two texels are alike.
    let numbered = picture(|index| 0xFF00_0000 | (7 * index + 1));
    let sizes: [(u32, u32, [u32; 4]); 3] = [
      (258, 288, [2, 4, 6, 8]),
      (194, 216, [1, 3, 4, 6]),
      (129, 144, [1, 2, 3, 4]),
    ];
    for (wide, high, sides) in sizes {
      for (scale, side) in (1..=4_u32).zip(sides) {
        let size = ((wide + 8) * scale, (high + 8) * scale);
        let place = (4, 4, wide as i32, high as i32);
        let overlay = painted(&atlas, size, scale, |painter| {
          painter.island(&look(&numbered, place));
        });
        let left = 4 * scale + (wide * scale - 129 * side) / 2;
        let top = 4 * scale + (high * scale - 144 * side) / 2;
        for y in 0..size.1 {
          for x in 0..size.0 {
            // A pixel before the picture has a number far beyond it.
            let column = x.wrapping_sub(left) / side;
            let row = y.wrapping_sub(top) / side;
            let want = if column < 129 && row < 144 {
              numbered.texel(column, row)
            } else {
              0
            };
            let what = (x, y, scale, wide);
            assert_eq!(at(&overlay, x, y), want, "{what:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r620_an_island_at_alpha_0_or_out_of_view_leaves_the_overlay() {
    let atlas = plain_atlas();
    let full = picture(|_| 0xFF_40_80_20);
    let over = |paint: &dyn Fn(&mut GuiPainter<'_>)| {
      painted(&atlas, CANVAS, 1, |painter| {
        painter.fill((0, 0, 149, 164), GROUND);
        paint(painter);
      })
    };
    let bare = over(&|_| {});
    let picked = IslandLook {
      lit: true,
      ..look(&full, PLACE)
    };
    let clear = over(&|painter| {
      painter.island(&IslandLook {
        alpha: 0.0,
        ..picked
      });
      painter.ink((10, 10, 129), "Taiga", 2, 0.0);
    });
    assert!(clear == bare, "alpha 0");
    // It has been scrolled out over the top and out under the bottom.
    for shown in [(154, 900), (-900, 10)] {
      let away = over(&|painter| {
        painter.island(&IslandLook { shown, ..picked });
      });
      assert!(away == bare, "{shown:?}");
    }
    assert!(over(&|painter| painter.island(&picked)) != bare);
  }

  #[test]
  fn r620_the_same_island_is_painted_the_same_every_time() {
    let atlas = plain_atlas();
    let cloud = picture(|index| ((index % 256) << 24) | 0xF1_F4_FD);
    let land = picture(|index| ((index % 256) << 24) | 0x40_80_20);
    let frame = |picture: &PackImage| {
      painted(&atlas, (298, 328), 2, |painter| {
        painter.island(&IslandLook {
          alpha: 0.6,
          lit: true,
          shown: (0, 140),
          ..look(picture, PLACE)
        });
        painter.ink((10, 150, 129), "Taiga", 1, 0.6);
        painter.soft_button((20, 0, 100, 16), "Dream on", true, true);
      })
    };
    assert!(frame(&land) == frame(&land));
    assert!(frame(&land) != frame(&cloud), "its map has come");
  }

  #[test]
  fn r620_an_island_that_is_cut_fades_out_and_ends_there() {
    let atlas = plain_atlas();
    let full = picture(|_| 0xFF_40_80_20);
    let alphas = |top: i32, shown: (i32, i32)| -> Vec<u32> {
      let overlay = painted(&atlas, CANVAS, 1, |painter| {
        painter.island(&IslandLook {
          shown,
          ..look(&full, (0, top, 129, 144))
        });
      });
      (0..164).map(|y| at(&overlay, 64, y) >> 24).collect()
    };
    let low = alphas(0, (0, 100));
    assert!(low[..76].iter().all(|&alpha| alpha == 255));
    // Half of the 24 units are left at 88.
    assert_eq!((low[87], low[98], low[99]), (128, 11, 0));
    assert!(low[76..100].is_sorted_by(|one, next| one > next));
    assert!(low[100..].iter().all(|&alpha| alpha == 0), "beyond the end");
    let high = alphas(-20, (10, 164));
    assert!(high[..11].iter().all(|&alpha| alpha == 0));
    assert_eq!((high[22], high[33]), (128, 244));
    assert!(high[34..124].iter().all(|&alpha| alpha == 255));
    assert!(high[124..].iter().all(|&alpha| alpha == 0), "its own foot");
  }

  #[test]
  fn r620_a_white_light_lies_behind_the_picked_island_alone() {
    let atlas = plain_atlas();
    // The upper half is land, and the lower half is a hole.
    let half = picture(|index| {
      if index < 129 * 72 {
        0xFF_40_80_20
      } else {
        0
      }
    });
    let draw = |lit: bool| {
      painted(&atlas, CANVAS, 1, |painter| {
        painter.island(&IslandLook {
          lit,
          ..look(&half, PLACE)
        });
      })
    };
    let (plain, picked) = (draw(false), draw(true));
    let white = |alpha: u32| alpha * 0x01_01_01_01;
    for y in 0..CANVAS.1 {
      for x in 0..CANVAS.0 {
        let (under, seen) = (at(&plain, x, y), at(&picked, x, y));
        if under != 0 {
          assert_eq!(seen, under, "({x}, {y}): the land hides it");
          continue;
        }
        assert_eq!(seen, white(seen >> 24), "({x}, {y}) is white");
        let near = (4..145).contains(&x) && (4..160).contains(&y);
        assert!(near || seen == 0, "({x}, {y}) is off the card");
      }
    }
    // Just under the middle, half way out, at the edge and beyond it.
    let along = [74, 106, 138, 144].map(|x| at(&picked, x, 82) >> 24);
    assert!((177..=179).contains(&along[0]), "{along:?}");
    assert!(along.is_sorted_by(|one, next| one > next), "{along:?}");
    assert!(along[3] > 0, "it reaches 6 units beyond the picture");
  }

  #[test]
  fn r620_an_island_with_nothing_left_is_pale() {
    let atlas = plain_atlas();
    let land = picture(|_| 0xFF_40_80_20);
    let overlay = painted(&atlas, CANVAS, 1, |painter| {
      painter.island(&IslandLook {
        open: false,
        ..look(&land, PLACE)
      });
    });
    let seen = at(&overlay, 70, 70);
    assert_eq!(seen, paled(0xFF_40_80_20));
    // 0x40 is 64, and 0.55 of the way from there to 241 is 161.
    assert_eq!(seen >> 16, 0xFF_A1);
    assert_eq!(paled(0x33_F1_F4_FD), 0x33_F1_F4_FD, "the mist stays");
  }

  #[test]
  fn r620_a_soft_button_lets_the_sky_through_and_has_no_corners() {
    let atlas = plain_atlas();
    let draw = |hovered: bool, enabled: bool| {
      painted(&atlas, (120, 24), 1, |painter| {
        let r = (10, 4, 100, 16);
        painter.soft_button(r, "Wake here", hovered, enabled);
      })
    };
    let rest = draw(false, true);
    let ground = |overlay: &Overlay| at(overlay, 12, 6) >> 24;
    for (x, y) in [(10, 4), (109, 4), (10, 19), (109, 19), (9, 8), (12, 3)] {
      assert_eq!(at(&rest, x, y), 0, "({x}, {y})");
    }
    for (x, y) in [(11, 4), (10, 5), (108, 19), (109, 18), (50, 5)] {
      assert_eq!(at(&rest, x, y), ground(&rest) * 0x01_01_01_01);
    }
    assert_eq!(ground(&rest), 115, "0.45 of 255");
    assert!(ground(&draw(true, true)) > 170, "under the pointer");
    let ink = |overlay: &Overlay| {
      (0..120 * 24).filter(|&i| overlay.texel(i) == INK).count()
    };
    assert!(ink(&rest) > 60, "the label is full ink");
    let (off, pointed) = (draw(false, false), draw(true, false));
    assert!(off == pointed, "the pointer does not wake it up");
    assert!(ground(&off) < ground(&rest));
    assert_eq!(ink(&off), 0, "its label is pale");
  }

  #[test]
  fn r620_ink_lies_in_the_middle_of_its_strip_and_has_no_shadow() {
    let atlas = plain_atlas();
    let overlay = painted(&atlas, (60, 20), 1, |painter| {
      painter.ink((10, 2, 40), "HH", 2, 0.5);
    });
    let mut one = Overlay::new(1, 1);
    one.blend(0, 0x80_26_30_4F);
    // Two letters at scale 2 are 24 units wide, so they begin at 18. An H
    // has ink at both sides of its 5 columns and in all 7 rows.
    let inked = |x: u32, y: u32| at(&overlay, x, y) != 0;
    for y in 0..20 {
      for x in 0..60 {
        let texel = at(&overlay, x, y);
        assert!(texel == 0 || texel == one.texel(0), "({x}, {y})");
        let inside = (18..40).contains(&x) && (2..16).contains(&y);
        assert!(inside || texel == 0, "({x}, {y}) is outside");
      }
      assert_eq!(inked(18, y), (2..16).contains(&y), "row {y}");
      assert_eq!(inked(39, y), (2..16).contains(&y), "row {y}");
    }
  }
}
