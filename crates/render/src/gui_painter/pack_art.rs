//! The interface pictures of a resource pack in the painter: widgets
//! stretched as the pack says, the glyphs of its font, and the windows
//! and gauges of the container screens (Spec 12.1.3, 12.4, 12.8.3; R569).
//!
//! Each method here draws from a picture of the pack and says whether it
//! did. Where the pack lacks the picture the caller draws the built-in
//! look, as it did before.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::BREW_TICKS;

use super::*;
use crate::nine_slice::{fit_axis, NineSlice};
use crate::pack_glyph::CELL_UNITS;
use crate::window_art::{
  BREW_BOX, BUBBLE_BOX, LIT_BOX, OFFHAND_BOX, SHEET_UNITS, WINDOW_UNITS,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of the handle of a slider in canvas units when the pack
/// has no scaling file for its picture, 8 (APPROX). Faithful's file
/// gives the same width (R569).
const SLIDER_HANDLE: i32 = 8;

/// The ticks that one step of the bubbles of a Brewing Stand lasts, 2.
/// APPROX: the description names a bubble animation and gives no timing
/// (L5524; R569).
const BUBBLE_TICKS: u32 = 2;

/// The steps in which the bubbles of a Brewing Stand rise before they
/// start again, 7: from none to the whole picture. APPROX, as
/// `BUBBLE_TICKS` (R569).
const BUBBLE_STEPS: u32 = 7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> GuiPainter<'a> {
  /// Draws the window of a container screen of `kind` over `r`: the
  /// picture of the pack, where the pack has one and the slots of the
  /// game lie in the slots of the picture (`WindowArt::of`), and the
  /// bevelled panel otherwise. The slots and gauges painted after a
  /// pictured window are laid into its picture (R569).
  ///
  /// The picture is drawn at its own size from the top left of `r`, 176
  /// units wide. It may be a unit shorter than `r`.
  pub fn window(&mut self, r: (i32, i32, i32, i32), kind: MenuKind) {
    let found = WindowArt::of(kind)
      .and_then(|art| self.ui_sprite(art.sprite).map(|image| (art, image)));
    let Some((art, image)) = found else {
      self.pictured = None;
      self.solid_panel(r);
      return;
    };
    let (x, y, _, _) = r;
    let (top, upper) = art.upper;
    let (foot, lower) = art.lower;
    let head = (0, top, WINDOW_UNITS, upper);
    self.blit_part(image, SHEET_UNITS, head, (x, y));
    let rest = (0, foot, WINDOW_UNITS, lower);
    self.blit_part(image, SHEET_UNITS, rest, (x, y + upper));
    self.pictured = Some((x, y, kind));
  }

  /// Draws the cell of the slot made for the Super Ender Pearl over the
  /// picture of the inventory, with its top left corner at (`x`, `y`): the
  /// cell that the picture has for the off hand, once more. So the two look
  /// alike in every pack and at every scale (R694).
  ///
  /// # Panics
  ///
  /// When the pack has no picture of the inventory.
  pub(super) fn pearl_cell(&mut self, x: i32, y: i32) {
    let image = self
      .ui_sprite(UiSprite::WindowInventory)
      .expect("the window was drawn from its picture");
    self.blit_part(image, SHEET_UNITS, OFFHAND_BOX, (x, y));
  }

  /// Draws the button picture of the pack for the state of a button
  /// over `r`: disabled, under the pointer, or at rest. Returns false,
  /// and draws nothing, when the pack lacks that picture (R569).
  pub(super) fn pack_button(
    &mut self,
    r: (i32, i32, i32, i32),
    hovered: bool,
    enabled: bool,
  ) -> bool {
    let sprite = if !enabled {
      UiSprite::ButtonDisabled
    } else if hovered {
      UiSprite::ButtonHighlighted
    } else {
      UiSprite::Button
    };
    self.pack_widget(r, sprite)
  }

  /// Draws the text field picture of the pack over `r`: the one of a
  /// field that takes typed text when `focused`, else the one at rest.
  /// Returns false, and draws nothing, when the pack lacks that picture
  /// (R569). APPROX: the pack names its second picture highlighted, and
  /// no document says when a field is; the game knows only the focus.
  pub(super) fn pack_field(
    &mut self,
    r: (i32, i32, i32, i32),
    focused: bool,
  ) -> bool {
    let sprite = if focused {
      UiSprite::TextFieldHighlighted
    } else {
      UiSprite::TextField
    };
    self.pack_widget(r, sprite)
  }

  /// Draws the track of a slider over `r` and its handle at `fraction`
  /// of the way the handle can travel, from the pictures of the pack:
  /// those of a slider under the pointer when `hovered`. Returns false,
  /// and draws nothing, when the pack lacks the track or the handle
  /// (R569). APPROX: the handle marks the value in place of the filled
  /// share of the built-in slider; no document describes a slider's
  /// look.
  pub(super) fn pack_slider(
    &mut self,
    r: (i32, i32, i32, i32),
    fraction: f32,
    hovered: bool,
  ) -> bool {
    let (track, handle) = if hovered {
      (UiSprite::SliderHighlighted, UiSprite::SliderHandleHighlighted)
    } else {
      (UiSprite::Slider, UiSprite::SliderHandle)
    };
    let (Some(rail), Some(knob)) =
      (self.ui_sprite(track), self.ui_sprite(handle))
    else {
      return false;
    };
    let (x, y, w, h) = r;
    let slice = self.slice(track);
    self.stretch(r, rail, slice);
    let slice = self.slice(handle);
    let wide = slice.map_or(SLIDER_HANDLE, |s| s.width() as i32).min(w);
    let travel = f64::from(w - wide) * f64::from(fraction);
    self.stretch((x + travel.round() as i32, y, wide, h), knob, slice);
    true
  }

  /// Lays the first columns of the gauge picture that `pick` names over
  /// its box `place` of the pictured window: `fraction` of its width,
  /// so the gauge fills from its left. Returns false, and draws nothing,
  /// when no pictured window with such a gauge is being painted or the
  /// pack lacks the picture (R569).
  pub(super) fn pack_bar(
    &mut self,
    pick: fn(MenuKind) -> Option<UiSprite>,
    place: (i32, i32, i32, i32),
    fraction: f32,
  ) -> bool {
    let (_, _, wide, high) = place;
    self.gauge_part(pick, place, (0, 0, share(wide, fraction), high))
  }

  /// Lays the lower rows of the lit flame of the pack over the flame of
  /// a pictured furnace window: `fraction` of its height, so the flame
  /// shrinks toward its foot as the fuel burns (L5520). Returns false as
  /// `pack_bar` does (R569).
  pub(super) fn pack_flame(&mut self, fraction: f32) -> bool {
    let (_, _, wide, high) = LIT_BOX;
    let shown = share(high, fraction);
    let part = (0, high - shown, wide, shown);
    self.gauge_part(WindowArt::lit, LIT_BOX, part)
  }

  /// Lays the upper rows of the progress arrow of the pack over the
  /// arrow of a pictured Brewing Stand window, `fraction` of its height,
  /// and the bubbles beside it as far as they have risen (L5524).
  /// Returns false as `pack_bar` does. A pack without the bubbles shows
  /// the arrow alone (R569). APPROX: the arrow points down, so it fills
  /// from its top; the description gives it no direction.
  pub(super) fn pack_brew(&mut self, fraction: f32) -> bool {
    let (_, _, wide, high) = BREW_BOX;
    let part = (0, 0, wide, share(high, fraction));
    if !self.gauge_part(WindowArt::brew, BREW_BOX, part) {
      return false;
    }
    let (_, _, wide, high) = BUBBLE_BOX;
    let shown = bubble_rows(fraction, high);
    let part = (0, high - shown, wide, shown);
    self.gauge_part(WindowArt::bubbles, BUBBLE_BOX, part);
    true
  }

  /// Blends the glyph of `ch` in the font of the pack in the colour
  /// `argb`, with the start of its advance and the top of its line at
  /// `at` and `scale` units of the canvas to a unit of the glyph. Each
  /// texel of the sheet gives its share of the colour, so a white sheet
  /// draws the colour itself. The sheet is sampled at the pixels of the
  /// screen. Returns false, and draws nothing, when the pack has no
  /// font or its font has no glyph of `ch` (R569).
  pub(super) fn pack_glyph(
    &mut self,
    ch: char,
    at: (i32, i32),
    argb: u32,
    scale: u32,
  ) -> bool {
    let atlas: &'a TextureAtlas = self.atlas;
    let Some(font) = atlas.gui_skin().font() else {
      return false;
    };
    let Some(glyph) = font.glyph(ch) else {
      return false;
    };
    if glyph.units == 0 {
      // A clear space: the glyph of the pack, with nothing to draw.
      return true;
    }
    let zoom = scale * self.gui_scale;
    let unit = self.gui_scale as i32;
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    let left = (at.0 + (glyph.inset * scale) as i32) * unit;
    let top = at.1 * unit;
    let columns: Vec<u32> = (0..glyph.units * zoom)
      .map(|pixel| glyph.column(pixel, zoom))
      .collect();
    for pixel in 0..CELL_UNITS * zoom {
      let py = top + pixel as i32;
      if !(0..high).contains(&py) {
        continue;
      }
      let sy = glyph.row(pixel, zoom);
      for (tx, &sx) in columns.iter().enumerate() {
        let px = left + tx as i32;
        let texel = font.texel(sx, sy);
        if texel >> 24 == 0 || !(0..wide).contains(&px) {
          continue;
        }
        let ink = glyph_ink(texel, argb);
        if ink >> 24 != 0 {
          let index = py as usize * wide as usize + px as usize;
          self.overlay.blend(index, ink);
        }
      }
    }
    true
  }

  /// Draws the widget picture `sprite` of the pack over `r`, stretched
  /// as the pack says. Returns false, and draws nothing, when the pack
  /// lacks the picture.
  fn pack_widget(
    &mut self,
    r: (i32, i32, i32, i32),
    sprite: UiSprite,
  ) -> bool {
    let Some(image) = self.ui_sprite(sprite) else {
      return false;
    };
    let slice = self.slice(sprite);
    self.stretch(r, image, slice);
    true
  }

  /// How the pack lays the interface picture `sprite` over a rectangle,
  /// or None when the picture is stretched as a whole.
  fn slice(&self, sprite: UiSprite) -> Option<NineSlice> {
    self.atlas.gui_skin().slice(sprite)
  }

  /// The picture of the gauge that `pick` names for the kind of the
  /// pictured window that is being painted, and the corner of that
  /// window. None when the window is a built-in panel, when it has no
  /// such gauge, or when the pack lacks the picture.
  fn gauge(
    &self,
    pick: fn(MenuKind) -> Option<UiSprite>,
  ) -> Option<(&'a PackImage, i32, i32)> {
    let (x, y, kind) = self.pictured?;
    let image = self.ui_sprite(pick(kind)?)?;
    Some((image, x, y))
  }

  /// Lays the part `part` of the gauge picture that `pick` names over
  /// the same part of its box `place` of the pictured window. `part` is
  /// a left, a top, a width and a height inside the box, and `place` is
  /// the left and top of the box in the window and its size, all in
  /// canvas units. Returns false, and draws nothing, when `gauge` gives
  /// no picture.
  fn gauge_part(
    &mut self,
    pick: fn(MenuKind) -> Option<UiSprite>,
    place: (i32, i32, i32, i32),
    part: (i32, i32, i32, i32),
  ) -> bool {
    let Some((image, wx, wy)) = self.gauge(pick) else {
      return false;
    };
    let at = (wx + place.0 + part.0, wy + place.1 + part.1);
    self.blit_part(image, place.2, part, at);
    true
  }

  /// Lays `image` over the rectangle `r`: with a `slice` its borders
  /// keep their size and its middle fills the rest, and without one the
  /// whole picture is stretched. The picture is sampled at the pixels of
  /// the screen, and clear texels are skipped. A rectangle without a
  /// width or a height draws nothing.
  fn stretch(
    &mut self,
    r: (i32, i32, i32, i32),
    image: &PackImage,
    slice: Option<NineSlice>,
  ) {
    let (x, y, w, h) = r;
    if w <= 0 || h <= 0 {
      return;
    }
    let scale = self.gui_scale;
    let (across, down) = (w as u32, h as u32);
    let (columns, rows) = match slice {
      Some(slice) => (
        slice.columns(across, scale, image.width()),
        slice.rows(down, scale, image.height()),
      ),
      None => (
        fit_axis(across, scale, image.width()),
        fit_axis(down, scale, image.height()),
      ),
    };
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    let (left, top) = (x * scale as i32, y * scale as i32);
    for (ty, &sy) in rows.iter().enumerate() {
      let py = top + ty as i32;
      if !(0..high).contains(&py) {
        continue;
      }
      for (tx, &sx) in columns.iter().enumerate() {
        let px = left + tx as i32;
        if !(0..wide).contains(&px) {
          continue;
        }
        let argb = image.texel(sx, sy);
        if argb >> 24 != 0 {
          let index = py as usize * wide as usize + px as usize;
          self.overlay.blend(index, argb);
        }
      }
    }
  }

  /// Blends the part `src` of `image` over the canvas with its top left
  /// at `at`. `src` is the left, top, width and height of the part in
  /// canvas units of the picture, and the whole picture is `wide` units
  /// across, so a pack may hold any number of texels to a unit. The
  /// picture is sampled at the pixels of the screen. Clear texels and
  /// what lies past the picture are skipped.
  ///
  /// # Panics
  ///
  /// When `wide` is not above 0, or the part starts left of or above the
  /// picture.
  fn blit_part(
    &mut self,
    image: &PackImage,
    wide: i32,
    src: (i32, i32, i32, i32),
    at: (i32, i32),
  ) {
    let (sx, sy, sw, sh) = src;
    assert!(wide > 0, "a picture is at least one unit wide");
    assert!(sx >= 0 && sy >= 0, "the part starts outside the picture");
    let scale = self.gui_scale as i32;
    let texels = i64::from(image.width());
    let span = 2 * i64::from(wide) * i64::from(scale);
    // The texel under the centre of a pixel of the whole picture.
    let texel_at = |pixel: i32| (2 * i64::from(pixel) + 1) * texels / span;
    let columns: Vec<i64> = (0..sw * scale)
      .map(|tx| texel_at(sx * scale + tx))
      .collect();
    let rows = 0..i64::from(image.height());
    let (fw, fh) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    for ty in 0..sh * scale {
      let py = at.1 * scale + ty;
      let v = texel_at(sy * scale + ty);
      if !(0..fh).contains(&py) || !rows.contains(&v) {
        continue;
      }
      for (tx, &u) in columns.iter().enumerate() {
        let px = at.0 * scale + tx as i32;
        if !(0..fw).contains(&px) || !(0..texels).contains(&u) {
          continue;
        }
        let argb = image.texel(u as u32, v as u32);
        if argb >> 24 != 0 {
          let index = py as usize * fw as usize + px as usize;
          self.overlay.blend(index, argb);
        }
      }
    }
  }
}

/// The colour `argb` as the texel `texel` of a font sheet shows it: each
/// channel of the colour, the alpha too, times the same channel of the
/// texel as a share of a full byte. A white opaque texel gives the
/// colour itself and a clear texel gives nothing.
fn glyph_ink(texel: u32, argb: u32) -> u32 {
  let mut ink = 0;
  for shift in [24_u32, 16, 8, 0] {
    let mixed = ((texel >> shift) & 0xFF) * ((argb >> shift) & 0xFF);
    ink |= ((mixed + 127) / 255) << shift;
  }
  ink
}

/// The whole units of `span` that a gauge at `fraction` shows.
fn share(span: i32, fraction: f32) -> i32 {
  (f64::from(span) * f64::from(fraction)).round() as i32
}

/// The rows of the bubbles of a Brewing Stand that show, from the foot
/// of their picture of `high` rows, when the brew is `fraction` done.
/// None show while nothing brews. The bubbles rise in `BUBBLE_STEPS`
/// steps of `BUBBLE_TICKS` ticks and then start again (APPROX, see the
/// constants).
fn bubble_rows(fraction: f32, high: i32) -> i32 {
  let ticks = (f64::from(fraction) * f64::from(BREW_TICKS)).round() as u32;
  let step = (ticks / BUBBLE_TICKS) % BUBBLE_STEPS;
  high * step as i32 / (BUBBLE_STEPS as i32 - 1)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gui_skin::{atlas_of, png_of};
  use haiku_content::{BlockKind, CookingStation, RockKind};

  /// The alpha byte of an opaque texel, 0xAARRGGBB.
  const OPAQUE: u32 = 0xFF_00_00_00;

  /// An opaque white texel.
  const WHITE: u32 = 0xFF_FF_FF_FF;

  /// The texels that `paint` leaves in an empty overlay of `size` (width,
  /// height) pixels, through a painter at `gui_scale` over `atlas`, row
  /// by row from the top, as 0xAARRGGBB.
  fn painted<F>(
    atlas: &TextureAtlas,
    size: (u32, u32),
    gui_scale: u32,
    paint: F,
  ) -> Vec<u32>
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
    let count = overlay.width() as usize * overlay.height() as usize;
    (0..count).map(|index| overlay.texel(index)).collect()
  }

  /// A picture of `width` by `height` texels, every texel `argb`.
  fn solid(width: u32, height: u32, argb: u32) -> Vec<u8> {
    png_of(width, height, |_, _| argb)
  }

  /// The texel at (`x`, `y`) of a picture whose texels hold their own
  /// place, for places below 256.
  fn placed(x: u32, y: u32) -> u32 {
    OPAQUE | (x << 8) | y
  }

  /// The texel at (`x`, `y`) of a picture of up to 4096 texels a side
  /// whose texels hold their own place.
  fn placed_fine(x: u32, y: u32) -> u32 {
    OPAQUE | (x << 12) | y
  }

  /// A font sheet with cells of `cell` texels, in which `lit(ch, x, y)`
  /// says whether texel (`x`, `y`) of the cell of `ch` is white.
  fn font_png(cell: u32, lit: impl Fn(char, u32, u32) -> bool) -> Vec<u8> {
    png_of(16 * cell, 16 * cell, |x, y| {
      let code = (y / cell) * 16 + x / cell;
      let ch = char::from_u32(code).expect("a code below 256");
      if lit(ch, x % cell, y % cell) {
        WHITE
      } else {
        0
      }
    })
  }

  /// The texture sheet over a pack whose font sheet is `sheet`.
  fn font_atlas(name: &str, sheet: Vec<u8>) -> TextureAtlas {
    atlas_of(name, &[(UiSprite::FontAscii.path(), sheet)])
  }

  /// A font sheet with one texel to a unit whose A fills its first five
  /// columns and seven rows.
  fn block_a() -> Vec<u8> {
    font_png(8, |ch, x, y| ch == 'A' && x < 5 && y < 7)
  }

  /// The scaling file of a picture of `size` units with borders of
  /// `sides` units at its left and right and of `ends` above and below.
  fn scaling(size: (u32, u32), sides: u32, ends: u32) -> Vec<u8> {
    let border = format!(
      "\"left\": {sides}, \"top\": {ends}, \"right\": {sides}, \
       \"bottom\": {ends}"
    );
    let text = format!(
      "{{\"gui\": {{\"scaling\": {{\"type\": \"nine_slice\", \
       \"width\": {}, \"height\": {}, \"border\": {{{border}}}}}}}}}",
      size.0, size.1
    );
    text.into_bytes()
  }

  #[test]
  fn r569_a_pack_glyph_is_drawn_inside_the_built_in_advance() {
    // One texel to a unit. The A fills five columns and seven rows, and
    // the i one column.
    let sheet = font_png(8, |ch, x, y| match ch {
      'A' => x < 5 && y < 7,
      'i' => x == 0 && y < 7,
      _ => false,
    });
    let atlas = font_atlas("font_units", sheet);
    let ink = Rgb::from_hex(0x12_34_56);
    let out = painted(&atlas, (24, 9), 1, |painter| {
      painter.text(0, 0, "AiB", ink, false, 1);
    });
    let at = |x: usize, y: usize| out[y * 24 + x];
    let colour = OPAQUE | ink.to_u32();
    // The built-in A is clear in its top left corner; the pack's is not.
    assert_eq!(at(0, 0), colour);
    assert_eq!(at(4, 6), colour);
    assert_eq!(at(5, 0), 0, "the sixth column is the gap of the advance");
    assert_eq!(at(0, 7), 0, "the eighth row of the cell is clear");
    // The i starts one advance on and stands in the middle column.
    assert_eq!(at(8, 0), colour);
    assert_eq!((at(6, 0), at(7, 0), at(9, 0)), (0, 0, 0));
    // The sheet has no B, so the built-in B is drawn: four lit columns
    // in its top row.
    assert_eq!(at(12, 0), colour);
    assert_eq!(at(15, 0), colour);
    assert_eq!(at(16, 0), 0);
  }

  #[test]
  fn r569_a_sheet_of_two_texels_to_a_unit_shows_each_at_scale_two() {
    // Faithful's cells are 16 texels. Texel (9, 5) of the A alone is
    // white, so the A is five units wide.
    let sheet = font_png(16, |ch, x, y| ch == 'A' && x == 9 && y == 5);
    let atlas = font_atlas("font_fine", sheet);
    let out = painted(&atlas, (16, 20), 2, |painter| {
      painter.text(1, 1, "A", TEXT_WHITE, false, 1);
    });
    let lit: Vec<usize> = (0..out.len()).filter(|&i| out[i] != 0).collect();
    assert_eq!(lit, vec![7 * 16 + 11], "pixel (2 + 9, 2 + 5)");
  }

  #[test]
  fn r569_a_larger_text_scale_enlarges_the_pack_glyph() {
    let atlas = font_atlas("font_large", block_a());
    let out = painted(&atlas, (12, 16), 1, |painter| {
      painter.text(0, 0, "A", TEXT_WHITE, false, 2);
    });
    let lit = |x: usize, y: usize| out[y * 12 + x] != 0;
    assert!(lit(0, 0) && lit(9, 13), "ten by fourteen pixels are lit");
    assert!(!lit(10, 0) && !lit(0, 14));
  }

  #[test]
  fn r569_the_shadow_of_a_pack_glyph_lies_one_unit_down_and_right() {
    let atlas = font_atlas("font_shadow", block_a());
    let out = painted(&atlas, (8, 9), 1, |painter| {
      painter.text(0, 0, "A", TEXT_WHITE, true, 1);
    });
    let at = |x: usize, y: usize| out[y * 8 + x];
    let shadow = OPAQUE | TEXT_WHITE.scale(SHADOW_SCALE).to_u32();
    assert_eq!(at(0, 0), WHITE);
    assert_eq!(at(5, 1), shadow, "right of the glyph");
    assert_eq!(at(1, 7), shadow, "under the glyph");
    assert_eq!(at(6, 0), 0);
  }

  #[test]
  fn r569_a_faded_pack_glyph_is_blended_at_the_alpha_of_its_text() {
    let atlas = font_atlas("font_faded", block_a());
    let draw = |alpha: f32| {
      painted(&atlas, (8, 9), 1, |painter| {
        painter.faded_text(0, 0, "A", TEXT_WHITE, alpha);
      })
    };
    // Half white over an empty texel keeps its alpha, as a fill does.
    assert_eq!(draw(0.5)[0], 0x80_80_80_80);
    assert!(draw(0.0).iter().all(|&texel| texel == 0), "a clear text");
  }

  #[test]
  fn r569_without_a_pack_font_the_built_in_glyph_is_drawn() {
    let atlas = TextureAtlas::build(Content::get());
    let out = painted(&atlas, (6, 7), 1, |painter| {
      painter.text(0, 0, "A", TEXT_WHITE, false, 1);
    });
    // The top row of the built-in A is " ### ".
    assert_eq!(out[0], 0);
    assert_eq!(out[2], WHITE);
  }

  #[test]
  fn r617_the_letters_of_the_dream_are_drawn_with_a_font_of_a_pack_too() {
    // A sheet has a cell for each code up to 255, and what lies in those
    // past the tilde goes by a table that we do not read. This one is white
    // in all of them, and the two letters are the built-in ones.
    let sheet = font_png(8, |ch, x, y| ch > '~' && x < 5 && y < 7);
    let pack = font_atlas("font_dream", sheet);
    let plain = TextureAtlas::build(Content::get());
    let shown = |atlas: &TextureAtlas| {
      painted(atlas, (12, 7), 1, |painter| {
        painter.text(0, 0, "\u{c6}\u{e6}", TEXT_WHITE, false, 1);
      })
    };
    let letters = shown(&pack);
    assert_eq!(letters, shown(&plain));
    // The top row of the capital is " ####", and of the small letter the
    // third row is the first one: "## # ".
    assert_eq!(letters[0], 0);
    assert_eq!(letters[1], WHITE);
    assert_eq!(letters[6], 0);
    assert_eq!(letters[2 * 12 + 6], WHITE);
    assert_eq!(letters[2 * 12 + 8], 0);
  }

  #[test]
  fn r569_the_ink_of_a_glyph_is_the_colour_times_the_texel() {
    assert_eq!(glyph_ink(WHITE, 0x80_12_34_56), 0x80_12_34_56);
    assert_eq!(glyph_ink(0, WHITE), 0);
    assert_eq!(glyph_ink(0x80_FF_FF_FF, WHITE), 0x80_FF_FF_FF);
    assert_eq!(glyph_ink(WHITE, 0), 0);
  }

  #[test]
  fn r569_a_button_keeps_its_borders_and_cuts_its_middle() {
    // 400 by 40 texels for 200 by 20 units: a red border at the left, a
    // blue one at the right, and green between them.
    let (red, green, blue) =
      (0xFF_FF_00_00_u32, 0xFF_00_FF_00_u32, 0xFF_00_00_FF_u32);
    let picture = png_of(400, 40, |x, _| {
      if x < 40 {
        red
      } else if x < 360 {
        green
      } else {
        blue
      }
    });
    let path = UiSprite::Button.path();
    let meta = format!("{path}.mcmeta");
    let files = vec![
      (path, picture),
      (meta.as_str(), scaling((200, 20), 20, 4)),
    ];
    let atlas = atlas_of("button_slices", &files);
    let out = painted(&atlas, (100, 20), 1, |painter| {
      painter.button((0, 0, 100, 20), "", false, true);
    });
    let at = |x: usize, y: usize| out[y * 100 + x];
    assert_eq!((at(0, 0), at(19, 19)), (red, red));
    assert_eq!((at(20, 0), at(79, 10)), (green, green));
    assert_eq!((at(80, 0), at(99, 19)), (blue, blue));
  }

  #[test]
  fn r569_a_button_shows_the_picture_of_its_state_under_its_label() {
    let (rest, over, off) =
      (0xFF_10_20_30_u32, 0xFF_40_50_60_u32, 0xFF_70_80_90_u32);
    let files = vec![
      (UiSprite::Button.path(), solid(8, 4, rest)),
      (UiSprite::ButtonHighlighted.path(), solid(8, 4, over)),
      (UiSprite::ButtonDisabled.path(), solid(8, 4, off)),
    ];
    let atlas = atlas_of("button_states", &files);
    let draw = |label: &str, hovered: bool, enabled: bool| {
      painted(&atlas, (30, 12), 1, |painter| {
        painter.button((0, 0, 30, 12), label, hovered, enabled);
      })
    };
    assert!(draw("", false, true).iter().all(|&texel| texel == rest));
    assert!(draw("", true, true).iter().all(|&texel| texel == over));
    assert!(draw("", true, false).iter().all(|&texel| texel == off));
    // The label is drawn over the picture, in white on a button that
    // can be pressed.
    let labelled = draw("A", false, true);
    assert_eq!(labelled[0], rest);
    assert!(labelled.contains(&WHITE), "the label is missing");
  }

  #[test]
  fn r569_a_state_that_the_pack_lacks_keeps_the_built_in_button() {
    let files = vec![(UiSprite::Button.path(), solid(8, 4, 0xFF_10_20_30))];
    let atlas = atlas_of("button_partial", &files);
    let out = painted(&atlas, (30, 12), 1, |painter| {
      painter.button((0, 0, 30, 12), "", true, true);
    });
    assert_eq!(out[0], BUTTON_LIGHT);
    assert_eq!(out[30 + 1], BUTTON_HOVER);
    assert_eq!(out[11 * 30 + 29], BUTTON_DARK);
  }

  #[test]
  fn r569_a_slider_is_its_track_with_the_handle_at_its_value() {
    let (rail, knob) = (0xFF_20_20_20_u32, 0xFF_E0_E0_E0_u32);
    let handle = UiSprite::SliderHandle.path();
    let meta = format!("{handle}.mcmeta");
    let files = vec![
      (UiSprite::Slider.path(), solid(8, 4, rail)),
      (handle, solid(16, 40, knob)),
      (meta.as_str(), scaling((8, 20), 2, 2)),
    ];
    let atlas = atlas_of("slider", &files);
    let out = painted(&atlas, (108, 20), 1, |painter| {
      painter.slider((0, 0, 108, 20), "", 0.5, false);
    });
    let at = |x: usize, y: usize| out[y * 108 + x];
    // The handle is 8 units wide, so it has 100 units to travel.
    assert_eq!((at(0, 0), at(49, 0)), (rail, rail));
    assert_eq!((at(50, 0), at(57, 19)), (knob, knob));
    assert_eq!((at(58, 19), at(107, 19)), (rail, rail));
  }

  #[test]
  fn r569_a_slider_under_the_pointer_shows_its_own_pictures() {
    let (rail, knob) = (0xFF_30_30_30_u32, 0xFF_F0_F0_F0_u32);
    let files = vec![
      (UiSprite::Slider.path(), solid(8, 4, 0xFF_01_01_01)),
      (UiSprite::SliderHandle.path(), solid(8, 4, 0xFF_02_02_02)),
      (UiSprite::SliderHighlighted.path(), solid(8, 4, rail)),
      (UiSprite::SliderHandleHighlighted.path(), solid(8, 4, knob)),
    ];
    let atlas = atlas_of("slider_hovered", &files);
    let out = painted(&atlas, (58, 10), 1, |painter| {
      painter.slider((0, 0, 58, 10), "", 1.0, true);
    });
    // Without a scaling file the handle is 8 units wide. At the full
    // value it ends at the right edge of the track.
    assert_eq!((out[0], out[49]), (rail, rail));
    assert_eq!((out[50], out[57]), (knob, knob));
  }

  #[test]
  fn r569_a_slider_without_both_pictures_keeps_the_built_in_one() {
    let files = vec![(UiSprite::Slider.path(), solid(8, 4, 0xFF_20_20_20))];
    let atlas = atlas_of("slider_partial", &files);
    let out = painted(&atlas, (100, 20), 1, |painter| {
      painter.slider((0, 0, 100, 20), "", 0.5, false);
    });
    assert_eq!(out[0], SLIDER_FILL);
    assert_eq!(out[99], BUTTON_FILL);
  }

  #[test]
  fn r569_a_text_field_shows_the_picture_of_its_state() {
    let (rest, typing) = (0xFF_01_02_03_u32, 0xFF_04_05_06_u32);
    let files = vec![
      (UiSprite::TextField.path(), solid(8, 4, rest)),
      (UiSprite::TextFieldHighlighted.path(), solid(8, 4, typing)),
    ];
    let atlas = atlas_of("text_field", &files);
    let draw = |focused: bool| {
      painted(&atlas, (40, 12), 1, |painter| {
        painter.text_field((0, 0, 40, 12), "", "", focused, 0, None);
      })
    };
    let idle = draw(false);
    assert!(idle.iter().all(|&texel| texel == rest), "no hint, no caret");
    let busy = draw(true);
    assert_eq!(busy[0], typing);
    assert_eq!(busy[2 * 40 + 4], WHITE, "the caret");
  }

  #[test]
  fn r569_a_container_window_is_the_picture_of_the_pack() {
    let picture = png_of(256, 256, placed);
    let files = vec![(UiSprite::WindowInventory.path(), picture)];
    let atlas = atlas_of("window_inventory", &files);
    let out = painted(&atlas, (184, 172), 1, |painter| {
      painter.window((3, 2, 176, 167), MenuKind::Inventory);
    });
    let at = |x: usize, y: usize| out[y * 184 + x];
    assert_eq!(at(3, 2), placed(0, 0));
    assert_eq!(at(178, 167), placed(175, 165));
    assert_eq!(at(2, 2), 0);
    assert_eq!(at(179, 2), 0, "the window is 176 units wide");
    assert_eq!(at(3, 168), 0, "the picture is 166 units high");
  }

  #[test]
  fn r694_the_slot_of_the_pearl_has_the_cell_of_the_off_hand_in_a_picture() {
    let picture = png_of(256, 256, placed);
    let files = vec![(UiSprite::WindowInventory.path(), picture)];
    let atlas = atlas_of("window_pearl", &files);
    let shown = |own: bool| {
      painted(&atlas, (176, 166), 1, |painter| {
        painter.window((0, 0, 176, 167), MenuKind::Inventory);
        if own {
          painter.pearl_place(95, 62);
        }
        painter.slot(95, 62, None, false);
      })
    };
    let (plain, own) = (shown(false), shown(true));
    let at = |x: usize, y: usize| own[y * 176 + x];
    assert_eq!(at(94, 61), placed(76, 61), "the corners of the cell");
    assert_eq!(at(111, 61), placed(93, 61));
    assert_eq!(at(94, 78), placed(76, 78));
    assert_eq!(at(111, 78), placed(93, 78));
    assert_ne!(at(101, 64), placed(83, 64), "the outline lies over it");
    let changed = plain.iter().zip(&own).filter(|(a, b)| a != b).count();
    assert_eq!(changed, 18 * 18, "nothing round it is painted over");
  }

  #[test]
  fn r569_a_window_picture_of_twice_the_size_is_sampled_to_the_screen() {
    // 512 texels for the 256 units of the sheet, as Faithful's.
    let picture = png_of(512, 512, placed_fine);
    let files = vec![(UiSprite::WindowInventory.path(), picture)];
    let atlas = atlas_of("window_fine", &files);
    // At one pixel to a unit a pixel shows the texel under its centre.
    let coarse = painted(&atlas, (176, 166), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Inventory);
    });
    assert_eq!(coarse[20 * 176 + 10], placed_fine(21, 41));
    // At two pixels to a unit each texel is one pixel.
    let fine = painted(&atlas, (352, 334), 2, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Inventory);
    });
    assert_eq!(fine[20 * 352 + 10], placed_fine(10, 20));
    assert_eq!(fine[331 * 352 + 351], placed_fine(351, 331));
    assert_eq!(fine[332 * 352], 0, "past the 166 units of the picture");
  }

  #[test]
  fn r569_a_chest_window_joins_the_top_and_the_foot_of_its_picture() {
    let picture = png_of(256, 256, placed);
    let files = vec![(UiSprite::WindowGeneric54.path(), picture)];
    let atlas = atlas_of("window_chest", &files);
    let out = painted(&atlas, (176, 168), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Chest { rows: 3 });
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    assert_eq!(at(5, 70), placed(5, 70), "the edge of the third row");
    assert_eq!(at(5, 71), placed(5, 127), "the foot starts here");
    assert_eq!(at(5, 84), placed(5, 140), "the player's first row");
    assert_eq!(at(175, 165), placed(175, 221), "the bottom edge");
    assert_eq!(at(5, 166), 0);
  }

  #[test]
  fn r569_a_slot_of_a_pictured_window_lays_its_icon_into_the_picture() {
    let content = Content::get();
    let stick = ItemStack::of(ItemKind::Stick, 1, content);
    let hue = name_hue(stick.def(content).name);
    let rim = OPAQUE | hue.scale(RIM_SHADE).to_u32();
    let picture = png_of(256, 256, placed);
    let files = vec![(UiSprite::WindowInventory.path(), picture)];
    let atlas = atlas_of("window_slots", &files);
    let out = painted(&atlas, (176, 166), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Inventory);
      painter.slot(8, 84, None, false);
      painter.slot(26, 84, Some(&stick), false);
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    // An empty slot leaves the picture as it is: the picture has the
    // slot.
    assert_eq!(at(8, 84), placed(8, 84));
    assert_eq!(at(25, 101), placed(25, 101));
    // A stick without a picture is a disc of 14 units in its icon of 16.
    // Its rim starts in the second row of the icon, over its middle, so
    // the icon lies at the place of the slot and not one unit in.
    assert_eq!(at(26 + 8, 84), placed(34, 84));
    assert_eq!(at(26 + 8, 84 + 1), rim);
  }

  #[test]
  fn r569_a_window_without_a_picture_is_the_panel_with_its_own_slots() {
    let atlas = TextureAtlas::build(Content::get());
    let out = painted(&atlas, (176, 167), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Inventory);
      painter.slot(8, 84, None, false);
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    assert_eq!(at(0, 0), PANEL_LIGHT);
    assert_eq!(at(1, 1), PANEL_FILL);
    assert_eq!(at(175, 166), PANEL_DARK);
    assert_eq!(at(8, 84), SLOT_DARK);
    assert_eq!(at(9, 85), SLOT_FILL);
    assert_eq!(at(25, 101), SLOT_LIGHT);
  }

  #[test]
  fn r589_a_window_with_slots_is_solid_and_a_list_as_the_pack_has_it() {
    let files = vec![(
      UiSprite::MenuListBackground.path(),
      solid(16, 16, 0x70_00_00_00),
    )];
    let atlas = atlas_of("solid_window", &files);
    let r = (0, 0, 176, 167);
    let window = painted(&atlas, (176, 167), 1, |painter| {
      painter.window(r, MenuKind::Crafting);
    });
    assert_eq!(window[176 + 1], PANEL_FILL);
    let list = painted(&atlas, (176, 167), 1, |painter| painter.panel(r));
    assert_ne!(list[176 + 1], PANEL_FILL);
  }

  #[test]
  fn r589_a_solid_highlight_lies_behind_the_item() {
    let c = Content::get();
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    let stack = ItemStack::of(stone, 1, c);
    let middle = |name: &str, argb: u32, hovered: bool| {
      let picture = solid(24, 24, argb);
      let files = vec![(UiSprite::SlotHighlightFront.path(), picture)];
      let atlas = atlas_of(name, &files);
      let out = painted(&atlas, (18, 18), 1, |painter| {
        painter.slot(0, 0, Some(&stack), hovered);
      });
      (out[0], out[9 * 18 + 9])
    };
    let red = 0xFF_FF_00_00;
    let (_, item) = middle("rest_slot", red, false);
    assert_eq!(middle("solid_front", red, true), (red, item));
    // One that lets the item through lies over it, as the pack asks.
    let (_, veiled) = middle("clear_front", 0x40_FF_00_00, true);
    assert_ne!(veiled, item);
  }

  #[test]
  fn r569_a_panel_window_after_a_pictured_one_has_its_own_slots_again() {
    let picture = png_of(256, 256, placed);
    let files = vec![(UiSprite::WindowInventory.path(), picture)];
    let atlas = atlas_of("window_reset", &files);
    let out = painted(&atlas, (176, 167), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::Inventory);
      // The Crafting Table keeps its panel: its grid lies one unit
      // lower than the grid of its picture.
      painter.window((0, 0, 176, 167), MenuKind::Crafting);
      painter.slot(8, 84, None, false);
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    assert_eq!(at(1, 1), PANEL_FILL);
    assert_eq!(at(8, 84), SLOT_DARK);
    assert_eq!(at(25, 101), SLOT_LIGHT);
  }

  #[test]
  fn r569_the_gauges_of_a_pictured_furnace_are_pictures_of_the_pack() {
    let (wall, burn, lit) =
      (0xFF_C6_C6_C6_u32, 0xFF_FF_00_00_u32, 0xFF_FF_80_00_u32);
    // The gauges hold two texels to a unit, as Faithful's.
    let files = vec![
      (UiSprite::WindowFurnace.path(), solid(256, 256, wall)),
      (UiSprite::FurnaceBurn.path(), solid(48, 32, burn)),
      (UiSprite::FurnaceLit.path(), solid(28, 28, lit)),
    ];
    let atlas = atlas_of("furnace_gauges", &files);
    let kind = MenuKind::Furnace(CookingStation::Furnace);
    let out = painted(&atlas, (200, 180), 1, |painter| {
      painter.window((10, 5, 176, 167), kind);
      painter.furnace_arrow(10 + 79, 5 + 34, 0.5);
      painter.furnace_flame(10 + 56, 5 + 36, 0.5);
    });
    let at = |x: usize, y: usize| out[y * 200 + x];
    // Half of the arrow: the first 12 of its 24 columns, 16 rows.
    assert_eq!((at(89, 39), at(100, 54)), (burn, burn));
    assert_eq!(at(101, 39), wall);
    assert_eq!(at(89, 55), wall, "the picture is 16 rows high, not 17");
    // Half of the flame: the lower 7 of its 14 rows.
    assert_eq!((at(66, 48), at(79, 54)), (lit, lit));
    assert_eq!((at(66, 47), at(80, 54)), (wall, wall));
  }

  #[test]
  fn r569_the_gauges_of_a_panel_window_stay_the_built_in_bars() {
    // The pack has the arrow and no picture of the window.
    let files =
      vec![(UiSprite::FurnaceBurn.path(), solid(48, 32, 0xFF_FF_00_00))];
    let atlas = atlas_of("furnace_bars", &files);
    let kind = MenuKind::Furnace(CookingStation::Furnace);
    let out = painted(&atlas, (176, 167), 1, |painter| {
      painter.window((0, 0, 176, 167), kind);
      painter.furnace_arrow(79, 34, 0.5);
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    assert_eq!(at(79, 34), ARROW_FULL);
    assert_eq!(at(79 + 23, 34), ARROW_EMPTY);
    assert_eq!(at(79, 34 + 16), ARROW_FULL, "the bar is 17 rows high");
  }

  #[test]
  fn r569_a_pictured_brewing_stand_shows_its_arrow_bubbles_and_fuel() {
    let (wall, arrow) = (0xFF_C6_C6_C6_u32, 0xFF_FF_FF_FF_u32);
    let (bubble, fuel) = (0xFF_00_00_FF_u32, 0xFF_FF_C1_00_u32);
    let files = vec![
      (UiSprite::WindowBrewingStand.path(), solid(256, 256, wall)),
      (UiSprite::BrewProgress.path(), solid(9, 28, arrow)),
      (UiSprite::BrewBubbles.path(), solid(12, 29, bubble)),
      (UiSprite::BrewFuel.path(), solid(18, 4, fuel)),
    ];
    let atlas = atlas_of("brewing_gauges", &files);
    let out = painted(&atlas, (176, 166), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::BrewingStand);
      painter.brew_progress(97, 18, 0.5);
      painter.brew_fuel(17, 36, 0.5);
    });
    let at = |x: usize, y: usize| out[y * 176 + x];
    // Half of the arrow from its top: 14 of 28 rows, at (97, 16) where
    // the picture has it, two rows above the built-in bar.
    assert_eq!((at(97, 16), at(105, 29)), (arrow, arrow));
    assert_eq!((at(97, 30), at(106, 16)), (wall, wall));
    // At 200 of 400 ticks the bubbles are at step 2 of 6: the lower 9
    // of their 29 rows, in their box at (63, 14).
    assert_eq!((at(63, 34), at(74, 42)), (bubble, bubble));
    assert_eq!((at(63, 33), at(75, 42), at(63, 43)), (wall, wall, wall));
    // Half of the fuel gauge at (60, 44), where the picture has it, and
    // nothing at the place of the built-in gauge.
    assert_eq!((at(60, 44), at(68, 47)), (fuel, fuel));
    assert_eq!((at(69, 44), at(17, 36)), (wall, wall));
  }

  #[test]
  fn r569_a_brewing_stand_at_rest_shows_its_picture_alone() {
    let wall = 0xFF_C6_C6_C6_u32;
    let files = vec![
      (UiSprite::WindowBrewingStand.path(), solid(256, 256, wall)),
      (UiSprite::BrewProgress.path(), solid(9, 28, WHITE)),
      (UiSprite::BrewBubbles.path(), solid(12, 29, WHITE)),
      (UiSprite::BrewFuel.path(), solid(18, 4, WHITE)),
    ];
    let atlas = atlas_of("brewing_rest", &files);
    let out = painted(&atlas, (176, 166), 1, |painter| {
      painter.window((0, 0, 176, 167), MenuKind::BrewingStand);
      painter.brew_progress(97, 18, 0.0);
      painter.brew_fuel(17, 36, 0.0);
    });
    assert!(out.iter().all(|&texel| texel == wall));
  }

  #[test]
  fn r569_the_bubbles_rise_in_steps_and_start_again() {
    let at = |ticks: u32| bubble_rows(ticks as f32 / BREW_TICKS as f32, 29);
    assert_eq!(at(0), 0, "nothing brews");
    assert_eq!(at(2), 4);
    assert_eq!(at(12), 29, "the whole picture");
    assert_eq!(at(14), 0, "the bubbles start again");
    assert_eq!(share(24, 0.5), 12);
    assert_eq!(share(14, 1.0), 14);
  }
}
