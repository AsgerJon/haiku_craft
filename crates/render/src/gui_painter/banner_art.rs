//! Banners on the screens: the flat cloths and the buttons of the Loom, and
//! the icons of banners and of shields with arms (L5529, L6093; R652).
//!
//! All of them are the composed pictures of the entity models, made smaller
//! by the mean of the texels under each pixel, since a pattern of one unit
//! would come and go between the pixels otherwise.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BannerArms, BlockKind, ItemKind};
use haiku_items::ItemStack;

use super::{GuiPainter, ICON_SIDE};
use crate::arms_key::ArmsKey;
use crate::arms_looks::ARMS_SHEET;
use crate::pack_image::PackImage;
use crate::ui_sprite::UiSprite;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The side of an icon of a banner in units of its sheet: the banner is 44
/// high and stands in the middle.
const BANNER_ICON: f64 = 44.0;

/// The left edge of the cloth and of the bar in that icon, in units.
const CLOTH_LEFT: f64 = 12.0;

/// The width and the height of the cloth, in units.
const CLOTH: (f64, f64) = (20.0, 40.0);

/// The front of the pole in the banner sheet, as column, row, width and
/// height in units (read off the picture).
const POLE: (f64, f64, f64, f64) = (46.0, 2.0, 2.0, 42.0);

/// The place of the pole in the icon: its left edge and its top, in units.
const POLE_AT: (f64, f64) = (21.0, 2.0);

/// The front of the plate of a shield in its net, in units.
const PLATE: (f64, f64, f64, f64) = (1.0, 1.0, 12.0, 22.0);

/// The place of the plate in the icon, in units of the canvas, as the icon
/// of the plain shield has it (R556).
const PLATE_AT: (f64, f64, f64, f64) = (4.0, 1.0, 8.0, 14.0);

/// The built-in button of a pattern: its face, its face under the pointer,
/// its face when it is chosen, and its light edge (own art).
const BUTTON: [u32; 4] =
  [0xFF_9E_90_71, 0xFF_B8_88_AE, 0xFF_51_49_3A, 0xFF_CB_C0_A6];

/// The built-in scroller, and the one with nothing to scroll (own art).
const SCROLLER: [u32; 2] = [0xFF_C6_C6_C6, 0xFF_8B_8B_8B];

/// The width and the height of the scroller, in units.
const SCROLLER_SIZE: (i32, i32) = (12, 15);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl GuiPainter<'_> {
  /// Draws the front of a cloth with `arms` over the rectangle `r`, given as
  /// its left, its top, its width and its height in units.
  pub fn cloth(&mut self, r: (i32, i32, i32, i32), arms: BannerArms) {
    let models = self.models;
    let key = ArmsKey::Cloth(arms);
    let (ox, oy) = models.arms_origin(key);
    let fine = f64::from(models.arms_fine(key));
    let scale = self.gui_scale as i32;
    let (wide, high) =
      (f64::from(r.2 * scale), f64::from(r.3 * scale));
    // The front starts one unit in, after the edges.
    let left = f64::from(ox) + fine;
    let top = f64::from(oy) + fine;
    let (dx, dy) = (CLOTH.0 * fine / wide, CLOTH.1 * fine / high);
    models.with_arms(|page| {
      self.oblong(r, |px, py| {
        let at = (left + f64::from(px) * dx, top + f64::from(py) * dy);
        mean(|x, y| page.texel(x, y), at, (dx, dy))
      });
    });
  }

  /// Draws the button of a pattern in the Loom without its pattern, over
  /// the rectangle `r` in units.
  pub fn pattern_button(
    &mut self,
    r: (i32, i32, i32, i32),
    hovered: bool,
    chosen: bool,
  ) {
    let sprite = if chosen {
      UiSprite::LoomPatternChosen
    } else if hovered {
      UiSprite::LoomPatternHovered
    } else {
      UiSprite::LoomPattern
    };
    if let Some(image) = self.ui_sprite(sprite) {
      self.picture(r, image);
      return;
    }
    let [face, lit, dark, edge] = BUTTON;
    let (x, y, w, h) = r;
    self.fill(r, edge);
    let face = if chosen {
      dark
    } else if hovered {
      lit
    } else {
      face
    };
    self.fill((x + 1, y + 1, w - 1, h - 1), face);
  }

  /// Draws the scroller of the Loom with its left upper corner at (`x`,
  /// `y`), pale when it is not `enabled`.
  pub fn pattern_scroller(&mut self, x: i32, y: i32, enabled: bool) {
    let sprite = if enabled {
      UiSprite::LoomScroller
    } else {
      UiSprite::LoomScrollerOff
    };
    let (w, h) = SCROLLER_SIZE;
    match self.ui_sprite(sprite) {
      Some(image) => self.picture((x, y, w, h), image),
      None => {
        self.fill((x, y, w, h), SCROLLER[usize::from(!enabled)]);
      }
    }
  }

  /// Draws the icon of `stack` at (`x`, `y`) when it shows arms: a banner,
  /// seen from its front, or the plate of a shield that bears some. Returns
  /// whether it was drawn.
  pub(super) fn arms_icon(
    &mut self,
    x: i32,
    y: i32,
    stack: &ItemStack,
  ) -> bool {
    let Some(arms) = stack.shown_arms(self.content) else {
      return false;
    };
    match stack.def(self.content).kind {
      ItemKind::Block(BlockKind::Banner(_)) => self.banner_icon(x, y, arms),
      _ => self.plate_icon(x, y, arms),
    }
    true
  }

  /// Draws a banner with `arms` as an icon: its bar behind the cloth and its
  /// pole under it.
  fn banner_icon(&mut self, x: i32, y: i32, arms: BannerArms) {
    let models = self.models;
    let key = ArmsKey::Cloth(arms);
    let (ox, oy) = models.arms_origin(key);
    let fine = f64::from(models.arms_fine(key));
    let step = BANNER_ICON / f64::from(ICON_SIDE * self.gui_scale as i32);
    models.with_arms(|page| {
      let sheet = &page.looks().sheet;
      let wood = f64::from(sheet.width() / ARMS_SHEET);
      // The texel under a point of the icon in units, or a clear one.
      let texel_at = |u: f64, v: f64| {
        let within = |from: f64, long: f64, at: f64| {
          (from..from + long).contains(&at)
        };
        if within(CLOTH_LEFT, CLOTH.0, u) && within(0.0, CLOTH.1, v) {
          let column = f64::from(ox) + (u - CLOTH_LEFT + 1.0) * fine;
          let row = f64::from(oy) + (v + 1.0) * fine;
          return page.texel(column as u32, row as u32);
        }
        let (px, py, w, h) = POLE;
        if within(POLE_AT.0, w, u) && within(POLE_AT.1, h, v) {
          let column = (px + u - POLE_AT.0) * wood;
          let row = (py + v - POLE_AT.1) * wood;
          return sheet.texel(column as u32, row as u32);
        }
        0
      };
      self.icon(x, y, |px, py| {
        let at = (f64::from(px) * step, f64::from(py) * step);
        spread(texel_at, at, step)
      });
    });
  }

  /// Draws the front of the plate of a shield with `arms` as an icon.
  fn plate_icon(&mut self, x: i32, y: i32, arms: BannerArms) {
    let models = self.models;
    let key = ArmsKey::Plate(arms);
    let (ox, oy) = models.arms_origin(key);
    let fine = f64::from(models.arms_fine(key));
    let scale = f64::from(self.gui_scale);
    let (left, top, wide, high) = PLATE_AT;
    let (u0, v0, uw, vh) = PLATE;
    let step = (uw * fine / (wide * scale), vh * fine / (high * scale));
    models.with_arms(|page| {
      self.icon(x, y, |px, py| {
        let (cx, cy) = (
          f64::from(px) - left * scale,
          f64::from(py) - top * scale,
        );
        let inside = (0.0..wide * scale).contains(&cx)
          && (0.0..high * scale).contains(&cy);
        if !inside {
          return 0;
        }
        let at = (
          f64::from(ox) + u0 * fine + cx * step.0,
          f64::from(oy) + v0 * fine + cy * step.1,
        );
        mean(|x, y| page.texel(x, y), at, step)
      });
    });
  }

  /// Draws the whole of `image` over the rectangle `r` in units, a texel of
  /// it under the middle of each pixel.
  fn picture(&mut self, r: (i32, i32, i32, i32), image: &PackImage) {
    let scale = self.gui_scale;
    let (wide, high) = (r.2 as u32 * scale, r.3 as u32 * scale);
    let (w, h) = (image.width(), image.height());
    self.oblong(r, |px, py| {
      let column = (2 * px + 1) * w / (2 * wide);
      let row = (2 * py + 1) * h / (2 * high);
      image.texel(column, row)
    });
  }
}

/// The mean of the texels of `texel` under the box that begins at `at` and
/// is as large as `step`, each by how much of it lies in the box. A clear
/// texel has no colour, so it only makes the mean clearer.
fn mean(
  texel: impl Fn(u32, u32) -> u32,
  at: (f64, f64),
  step: (f64, f64),
) -> u32 {
  let (left, top) = at;
  let (right, low) = (left + step.0, top + step.1);
  let mut sum = [0.0_f64; 4];
  let mut row = top.floor();
  while row < low - 1e-9 {
    let tall = (row + 1.0).min(low) - row.max(top);
    let mut column = left.floor();
    while column < right - 1e-9 {
      let wide = (column + 1.0).min(right) - column.max(left);
      add(&mut sum, texel(column as u32, row as u32), wide * tall);
      column += 1.0;
    }
    row += 1.0;
  }
  settle(sum, step.0 * step.1)
}

/// The mean of nine points of `texel` in the square of the side `step` that
/// begins at `at`: enough for an icon, whose texels are no larger than its
/// pixels.
fn spread(
  texel: impl Fn(f64, f64) -> u32,
  at: (f64, f64),
  step: f64,
) -> u32 {
  let mut sum = [0.0_f64; 4];
  for i in 0..9_u32 {
    let (across, down) = (f64::from(i % 3) + 0.5, f64::from(i / 3) + 0.5);
    let u = at.0 + across * step / 3.0;
    let v = at.1 + down * step / 3.0;
    add(&mut sum, texel(u, v), 1.0);
  }
  settle(sum, 9.0)
}

/// Adds the texel `argb` to `sum`, its colours by its alpha and all of it by
/// `share`: the alpha, red, green and blue.
fn add(sum: &mut [f64; 4], argb: u32, share: f64) {
  let [alpha, red, green, blue] = argb.to_be_bytes().map(f64::from);
  sum[0] += alpha * share;
  for (into, channel) in sum[1..].iter_mut().zip([red, green, blue]) {
    *into += channel * alpha * share;
  }
}

/// The texel of the whole `sum` of `add`, whose shares come to `all`.
fn settle(sum: [f64; 4], all: f64) -> u32 {
  let [alpha, red, green, blue] = sum;
  if alpha <= 0.0 {
    return 0;
  }
  let byte = |value: f64| value.round().clamp(0.0, 255.0) as u8;
  let colours = [red, green, blue].map(|sum| byte(sum / alpha));
  let [r, g, b] = colours;
  u32::from_be_bytes([byte(alpha / all), r, g, b])
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r652_the_mean_is_that_of_the_texels_under_the_box() {
    // Two columns, black and white, in every row.
    let bars = |x: u32, _: u32| {
      if x.is_multiple_of(2) { 0xFF_00_00_00 } else { 0xFF_FF_FF_FF }
    };
    let whole = mean(bars, (0.0, 0.0), (2.0, 1.0));
    assert_eq!(whole, 0xFF_80_80_80);
    assert_eq!(mean(bars, (1.0, 0.0), (1.0, 1.0)), 0xFF_FF_FF_FF);
    // A quarter of the box is white.
    let quarter = mean(bars, (0.25, 0.0), (1.0, 3.0));
    assert_eq!(quarter, 0xFF_40_40_40);
  }

  #[test]
  fn r652_a_clear_texel_lends_no_colour() {
    let half = |x: u32, _: u32| if x == 0 { 0x00_00_FF_00 } else { !0 };
    let shown = mean(half, (0.0, 0.0), (2.0, 1.0));
    assert_eq!(shown, 0x80_FF_FF_FF);
    assert_eq!(mean(|_, _| 0, (0.0, 0.0), (3.0, 3.0)), 0);
  }

  #[test]
  fn r652_nine_points_give_the_share_of_an_edge() {
    let edge = |u: f64, _: f64| if u < 1.0 { !0 } else { 0 };
    assert_eq!(spread(edge, (0.0, 0.0), 1.0), 0xFF_FF_FF_FF);
    assert_eq!(spread(edge, (2.0, 0.0), 1.0), 0);
    let shown = spread(edge, (0.0, 0.0), 1.5);
    assert_eq!(shown, 0xAA_FF_FF_FF, "two of three columns");
  }
}
