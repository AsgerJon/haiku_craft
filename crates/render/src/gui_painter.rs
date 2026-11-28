//! GuiPainter: widgets and text for the game's screens, in canvas units
//! (Spec 12.1.1, 12.8.2, 12.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, Content, ItemKind};
use haiku_core::{mix64, text_width, Rgb, GLYPH_ADVANCE};
use haiku_items::ItemStack;
use haiku_player::Player;

use crate::bitmap_font::{BitmapFont, GLYPH_COLUMNS, GLYPH_ROWS};
use crate::entity_model::EntityModel;
use crate::framebuffer::Framebuffer;
use crate::sky_renderer::SkyRenderer;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The FNV-1a offset basis of the item colour hash (own art, R21).
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

/// The FNV-1a prime of the item colour hash (own art, R21).
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// The lowest channel of an item colour, 96 (own palette, R21).
const HUE_BASE: u8 = 96;

/// The span of an item colour channel above `HUE_BASE` (own palette,
/// R21).
const HUE_SPAN_MASK: u64 = 0x7F;

/// The side of one inventory slot in canvas units, 18 (own layout,
/// R122).
const SLOT_SIDE: i32 = 18;

/// The side of an item icon in canvas units, 16 (own art, R21).
const ICON_SIDE: i32 = 16;

/// The height of a line of text in canvas units, 9: the 7 glyph rows
/// and 2 of spacing (own layout, R21).
pub(crate) const LINE_HEIGHT: i32 = 9;

/// The shadow offset of text in canvas units, 1 (architecture section
/// 8).
const SHADOW_OFFSET: i32 = 1;

/// The brightness of a text shadow, 25 percent (architecture section 8).
const SHADOW_SCALE: f32 = 0.25;

/// The top face shade of an item cube, 1.0 (L6014).
const SHADE_TOP: f32 = 1.0;

/// The left face shade of an item cube, 0.8 (L6014, north and south).
const SHADE_LEFT: f32 = 0.8;

/// The right face shade of an item cube, 0.6 (L6014, west and east).
const SHADE_RIGHT: f32 = 0.6;

/// The darkened rim of a flat item icon (own art, R21).
const RIM_SHADE: f32 = 0.5;

/// The radius of a flat item icon in canvas units (own art, R21).
const FLAT_RADIUS: f64 = 7.0;

/// The radius of the flat icon's fill before the rim (own art, R21).
const FLAT_FILL_RADIUS: f64 = 6.0;

/// The width of a durability bar in canvas units, 13 (own layout, R21).
const DURABILITY_WIDTH: f64 = 13.0;

/// The pointer span in canvas units that turns the preview model fully
/// (own layout, R21).
const PREVIEW_SPAN: f32 = 40.0;

/// The biome whose colours the title panorama uses (own art, R21).
const PANORAMA_BIOME: Biome = Biome::Plains;

/// The panel fill, light grey (own palette, R21).
const PANEL_FILL: u32 = 0xFF_C6_C6_C6;

/// The panel bevel highlight (own palette, R21).
const PANEL_LIGHT: u32 = 0xFF_FF_FF_FF;

/// The panel bevel shadow (own palette, R21).
const PANEL_DARK: u32 = 0xFF_55_55_55;

/// The slot fill (own palette, R21).
const SLOT_FILL: u32 = 0xFF_8B_8B_8B;

/// The slot bevel highlight (own palette, R21).
const SLOT_LIGHT: u32 = 0xFF_FF_FF_FF;

/// The slot bevel shadow (own palette, R21).
const SLOT_DARK: u32 = 0xFF_37_37_37;

/// The hover tint over a slot or button (own palette, R21).
const HOVER_TINT: u32 = 0x80_FF_FF_FF;

/// The button fill (own palette, R21).
const BUTTON_FILL: u32 = 0xFF_3C_3C_3C;

/// The button fill while hovered (own palette, R21).
const BUTTON_HOVER: u32 = 0xFF_5C_5C_80;

/// The button fill while disabled (own palette, R21).
const BUTTON_OFF: u32 = 0xFF_20_20_20;

/// The button bevel highlight (own palette, R21).
const BUTTON_LIGHT: u32 = 0xFF_88_88_88;

/// The button bevel shadow (own palette, R21).
const BUTTON_DARK: u32 = 0xFF_10_10_10;

/// The text field fill (own palette, R21).
const FIELD_FILL: u32 = 0xFF_00_00_00;

/// The text field border (own palette, R21).
const FIELD_EDGE: u32 = 0xFF_A0_A0_A0;

/// The focused text field border (own palette, R21).
const FIELD_FOCUS: u32 = 0xFF_FF_FF_FF;

/// The selected list row tint (own palette, R21).
const LIST_SELECTED: u32 = 0x60_80_80_FF;

/// The filled part of a slider (own palette, R21).
const SLIDER_FILL: u32 = 0xFF_4A_6A_9A;

/// The tooltip fill (own palette, R21).
const TOOLTIP_FILL: u32 = 0xF0_10_00_10;

/// The tooltip border (own palette, R21).
const TOOLTIP_EDGE: u32 = 0xFF_28_00_50;

/// The empty part of a furnace arrow (own palette, R21).
const ARROW_EMPTY: u32 = 0xFF_37_37_37;

/// The filled part of a furnace arrow (own palette, R21).
const ARROW_FULL: u32 = 0xFF_FF_FF_FF;

/// The empty part of a furnace flame (own palette, R21).
const FLAME_EMPTY: u32 = 0xFF_37_37_37;

/// The lit part of a furnace flame (own palette, R21).
const FLAME_FULL: u32 = 0xFF_FF_8A_1A;

/// The durability bar back (own palette, R21).
const DURABILITY_BACK: u32 = 0xFF_00_00_00;

/// The full colour of text, white (own palette, R21).
const TEXT_WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The colour of disabled text and dim labels (own palette, R21).
const TEXT_DIM: Rgb = Rgb::from_hex(0x70_70_70);

/// The colour of a hint in an empty text field (own palette, R21).
const TEXT_HINT: Rgb = Rgb::from_hex(0x90_90_90);

/// The text caret colour, opaque white (own palette, R21).
const TEXT_WHITE_ARGB: u32 = 0xFF_FF_FF_FF;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Paints the game's screens and HUD into a framebuffer.
///
/// Widgets take a rectangle `r` of (x, y, width, height) in canvas
/// units. One canvas unit is `gui_scale` framebuffer pixels, so the
/// canvas is the framebuffer divided by `gui_scale` (architecture
/// section 8). Drawing outside the framebuffer is clipped.
pub struct GuiPainter<'a> {
  /// The framebuffer painted into.
  frame: &'a mut Framebuffer,
  /// Framebuffer pixels per canvas unit, at least 1.
  gui_scale: u32,
  /// The catalog, for item names and the panorama biome.
  content: &'static Content,
  /// The sky, for the title panorama.
  sky: &'a SkyRenderer,
  /// The entity models, for the inventory player preview.
  models: &'a EntityModel,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> GuiPainter<'a> {
  /// A painter over `frame` at `gui_scale` pixels per canvas unit.
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0. The game resolves the Auto scale before it
  /// reaches the renderer.
  pub(crate) fn new(
    frame: &'a mut Framebuffer,
    gui_scale: u32,
    content: &'static Content,
    sky: &'a SkyRenderer,
    models: &'a EntityModel,
  ) -> GuiPainter<'a> {
    assert!(gui_scale >= 1, "the GUI scale must be at least 1");
    GuiPainter {
      frame,
      gui_scale,
      content,
      sky,
      models,
    }
  }

  /// The canvas size in units, the framebuffer divided by the scale.
  pub fn canvas(&self) -> (i32, i32) {
    let scale = self.gui_scale;
    (
      (self.frame.width / scale) as i32,
      (self.frame.height / scale) as i32,
    )
  }

  /// Blends `argb` (alpha in the top byte) over a rectangle.
  pub fn fill(&mut self, r: (i32, i32, i32, i32), argb: u32) {
    let (x0, y0, x1, y1) = self.clip(r);
    let width = self.frame.width as usize;
    for py in y0..y1 {
      for px in x0..x1 {
        let idx = py * width + px;
        self.frame.color[idx] = blend(self.frame.color[idx], argb);
      }
    }
  }

  /// Draws a bevelled grey panel over a rectangle.
  pub fn panel(&mut self, r: (i32, i32, i32, i32)) {
    let (x, y, w, h) = r;
    self.fill(r, PANEL_FILL);
    self.fill((x, y, w, 1), PANEL_LIGHT);
    self.fill((x, y, 1, h), PANEL_LIGHT);
    self.fill((x, y + h - 1, w, 1), PANEL_DARK);
    self.fill((x + w - 1, y, 1, h), PANEL_DARK);
  }

  /// Draws `text` with its top left corner at (`x`, `y`).
  ///
  /// Each glyph is 5 by 7 units at scale 1 and advances
  /// `GLYPH_ADVANCE` times `scale`. A shadow is drawn first, one unit
  /// down and right, at a quarter of the brightness (architecture
  /// section 8).
  ///
  /// # Panics
  ///
  /// When `scale` is 0.
  pub fn text(
    &mut self,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb,
    shadow: bool,
    scale: u32,
  ) {
    assert!(scale >= 1, "text scale must be at least 1");
    if shadow {
      let dim = color.scale(SHADOW_SCALE);
      self.glyphs(x + SHADOW_OFFSET, y + SHADOW_OFFSET, text, dim, scale);
    }
    self.glyphs(x, y, text, color, scale);
  }

  /// Draws a button with a centred label.
  pub fn button(
    &mut self,
    r: (i32, i32, i32, i32),
    label: &str,
    hovered: bool,
    enabled: bool,
  ) {
    let (x, y, w, h) = r;
    let fill = if !enabled {
      BUTTON_OFF
    } else if hovered {
      BUTTON_HOVER
    } else {
      BUTTON_FILL
    };
    self.fill(r, fill);
    self.fill((x, y, w, 1), BUTTON_LIGHT);
    self.fill((x, y, 1, h), BUTTON_LIGHT);
    self.fill((x, y + h - 1, w, 1), BUTTON_DARK);
    self.fill((x + w - 1, y, 1, h), BUTTON_DARK);
    let colour = if enabled { TEXT_WHITE } else { TEXT_DIM };
    let tx = x + (w - text_span(label, 1)) / 2;
    let ty = y + (h - GLYPH_ROWS as i32) / 2;
    self.text(tx, ty, label, colour, true, 1);
  }

  /// Draws a slider: its filled share, then its label.
  ///
  /// # Panics
  ///
  /// When `fraction` is outside 0 to 1.
  pub fn slider(
    &mut self,
    r: (i32, i32, i32, i32),
    label: &str,
    fraction: f32,
    hovered: bool,
  ) {
    assert!(
      (0.0..=1.0).contains(&fraction),
      "slider fraction {fraction} is outside 0 to 1"
    );
    let (x, y, w, h) = r;
    let fill = if hovered { BUTTON_HOVER } else { BUTTON_FILL };
    self.fill(r, fill);
    let filled = (f64::from(w) * f64::from(fraction)).round() as i32;
    self.fill((x, y, filled, h), SLIDER_FILL);
    let tx = x + (w - text_span(label, 1)) / 2;
    let ty = y + (h - GLYPH_ROWS as i32) / 2;
    self.text(tx, ty, label, TEXT_WHITE, true, 1);
  }

  /// Draws a text field with its text, or its hint when empty.
  ///
  /// `cursor` is the caret position in characters, drawn only when the
  /// field is focused.
  ///
  /// # Panics
  ///
  /// When `cursor` is past the end of `text`.
  pub fn text_field(
    &mut self,
    r: (i32, i32, i32, i32),
    text: &str,
    hint: &str,
    focused: bool,
    cursor: usize,
  ) {
    let chars = text.chars().count();
    assert!(
      cursor <= chars,
      "cursor {cursor} is past the {chars} characters of the field"
    );
    let (x, y, w, h) = r;
    self.fill(r, FIELD_FILL);
    let edge = if focused { FIELD_FOCUS } else { FIELD_EDGE };
    self.fill((x, y, w, 1), edge);
    self.fill((x, y + h - 1, w, 1), edge);
    self.fill((x, y, 1, h), edge);
    self.fill((x + w - 1, y, 1, h), edge);
    let tx = x + 4;
    let ty = y + (h - GLYPH_ROWS as i32) / 2;
    if text.is_empty() && !focused {
      self.text(tx, ty, hint, TEXT_HINT, false, 1);
    } else {
      self.text(tx, ty, text, TEXT_WHITE, false, 1);
    }
    if focused {
      let before: String = text.chars().take(cursor).collect();
      let caret = tx + text_span(&before, 1);
      self.fill((caret, ty, 1, GLYPH_ROWS as i32), TEXT_WHITE_ARGB);
    }
  }

  /// Draws one list row: a highlight when selected, then its lines.
  pub fn list_row(
    &mut self,
    r: (i32, i32, i32, i32),
    lines: &[String],
    selected: bool,
  ) {
    let (x, y, _, h) = r;
    if selected {
      self.fill(r, LIST_SELECTED);
    }
    for (i, line) in lines.iter().enumerate() {
      let ly = y + 2 + i as i32 * LINE_HEIGHT;
      if ly + GLYPH_ROWS as i32 > y + h {
        break;
      }
      self.text(x + 3, ly, line, TEXT_WHITE, true, 1);
    }
  }

  /// Draws an inventory slot with its item, if any.
  ///
  /// # Panics
  ///
  /// When the stack's item is not registered in the catalog.
  pub fn slot(
    &mut self,
    x: i32,
    y: i32,
    stack: Option<&ItemStack>,
    hovered: bool,
  ) {
    self.fill((x, y, SLOT_SIDE, SLOT_SIDE), SLOT_LIGHT);
    self.fill((x, y, SLOT_SIDE - 1, SLOT_SIDE - 1), SLOT_DARK);
    self.fill((x + 1, y + 1, ICON_SIDE, ICON_SIDE), SLOT_FILL);
    if hovered {
      self.fill((x + 1, y + 1, ICON_SIDE, ICON_SIDE), HOVER_TINT);
    }
    if let Some(stack) = stack {
      self.item(x + 1, y + 1, stack);
    }
  }

  /// Draws an item's 16 by 16 icon, its count, and its durability bar.
  ///
  /// Blocks draw as an isometric cube, other items as a flat disc. The
  /// colour of each comes from the item's name (own palette, R21).
  ///
  /// # Panics
  ///
  /// When the stack's item is not registered in the catalog.
  pub fn item(&mut self, x: i32, y: i32, stack: &ItemStack) {
    let def = stack.def(self.content);
    let hue = name_hue(def.name);
    match def.kind {
      ItemKind::Block(_) => self.icon_cube(x, y, hue),
      _ => self.icon_disc(x, y, hue),
    }
    if stack.count > 1 {
      let count = stack.count.to_string();
      let span = text_span(&count, 1);
      let cx = x + ICON_SIDE - span;
      self.text(cx, y + 9, &count, TEXT_WHITE, true, 1);
    }
    if stack.damage > 0 && def.max_damage > 0 {
      let left = 1.0 - f64::from(stack.damage) / f64::from(def.max_damage);
      let left = left.clamp(0.0, 1.0);
      let bar_x = x + 2;
      let bar_y = y + 13;
      self.fill((bar_x, bar_y, 13, 2), DURABILITY_BACK);
      let width = (DURABILITY_WIDTH * left).round() as i32;
      let colour = durability_colour(left as f32);
      self.fill((bar_x, bar_y, width, 2), colour);
    }
  }

  /// Draws the furnace progress arrow filled to `fraction`.
  ///
  /// # Panics
  ///
  /// When `fraction` is outside 0 to 1.
  pub fn furnace_arrow(&mut self, x: i32, y: i32, fraction: f32) {
    assert!(
      (0.0..=1.0).contains(&fraction),
      "arrow fraction outside 0 to 1"
    );
    self.fill((x, y, 24, 17), ARROW_EMPTY);
    let width = (24.0 * f64::from(fraction)).round() as i32;
    self.fill((x, y, width, 17), ARROW_FULL);
  }

  /// Draws the furnace flame, filled from the bottom to `fraction`.
  ///
  /// # Panics
  ///
  /// When `fraction` is outside 0 to 1.
  pub fn furnace_flame(&mut self, x: i32, y: i32, fraction: f32) {
    assert!(
      (0.0..=1.0).contains(&fraction),
      "flame fraction outside 0 to 1"
    );
    self.fill((x, y, 14, 14), FLAME_EMPTY);
    let height = (14.0 * f64::from(fraction)).round() as i32;
    self.fill((x, y + 14 - height, 14, height), FLAME_FULL);
  }

  /// Draws a tooltip box with one coloured line of text per entry.
  pub fn tooltip(&mut self, x: i32, y: i32, lines: &[(String, Rgb)]) {
    if lines.is_empty() {
      return;
    }
    let widest = lines
      .iter()
      .map(|(text, _)| text_span(text, 1))
      .fold(0, i32::max);
    let w = widest + 8;
    let h = lines.len() as i32 * LINE_HEIGHT + 2;
    self.fill((x, y, w, h), TOOLTIP_FILL);
    self.fill((x, y, w, 1), TOOLTIP_EDGE);
    self.fill((x, y + h - 1, w, 1), TOOLTIP_EDGE);
    self.fill((x, y, 1, h), TOOLTIP_EDGE);
    self.fill((x + w - 1, y, 1, h), TOOLTIP_EDGE);
    for (i, (text, colour)) in lines.iter().enumerate() {
      let ly = y + 2 + i as i32 * LINE_HEIGHT;
      self.text(x + 4, ly, text, *colour, true, 1);
    }
  }

  /// Draws the player model in the rectangle `r`.
  ///
  /// The model turns toward the pointer at (`look_x`, `look_y`) in
  /// canvas units, within 40 units of the rectangle's centre (own
  /// layout, R21). It is drawn into a scratch framebuffer and copied
  /// over the pixels it covers.
  ///
  /// # Panics
  ///
  /// When the rectangle is empty.
  pub fn player_preview(
    &mut self,
    r: (i32, i32, i32, i32),
    p: &Player,
    look_x: f32,
    look_y: f32,
  ) {
    let (x, y, w, h) = r;
    assert!(w > 0 && h > 0, "the preview rectangle is empty");
    let cx = x as f32 + w as f32 * 0.5;
    let cy = y as f32 + h as f32 * 0.5;
    let nx = ((look_x - cx) / PREVIEW_SPAN).clamp(-1.0, 1.0);
    let ny = ((look_y - cy) / PREVIEW_SPAN).clamp(-1.0, 1.0);
    let scale = self.gui_scale;
    let pw = w as u32 * scale;
    let ph = h as u32 * scale;
    let mut scratch = Framebuffer::new(pw, ph);
    scratch.clear(Rgb::from_hex(0));
    self
      .models
      .draw_preview(&mut scratch, p, f64::from(nx), f64::from(ny));
    let (fw, fh) = (self.frame.width as i64, self.frame.height as i64);
    let ox = i64::from(x) * i64::from(scale);
    let oy = i64::from(y) * i64::from(scale);
    for py in 0..ph as i64 {
      for px in 0..pw as i64 {
        let src = (py as usize) * pw as usize + px as usize;
        if scratch.depth[src] <= 0.0 {
          continue;
        }
        let (dx, dy) = (ox + px, oy + py);
        if dx < 0 || dy < 0 || dx >= fw || dy >= fh {
          continue;
        }
        let dst = dy as usize * fw as usize + dx as usize;
        self.frame.color[dst] = scratch.color[src];
      }
    }
  }

  /// Draws the title panorama at `seconds` into the whole framebuffer.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub fn panorama(&mut self, seconds: f32) {
    let biome = self.content.biome(PANORAMA_BIOME);
    let colours = (biome.sky_color, biome.fog_color);
    self.sky.panorama(self.frame, seconds, colours);
  }

  /// Darkens the whole framebuffer by half, the backdrop of a screen.
  pub fn dim(&mut self) {
    for c in self.frame.color.iter_mut() {
      *c = (*c >> 1) & 0x007F_7F7F;
    }
  }

  /// The pixel bounds `(x0, y0, x1, y1)` of a canvas rectangle, clipped
  /// to the framebuffer.
  fn clip(&self, r: (i32, i32, i32, i32)) -> (usize, usize, usize, usize) {
    let scale = i64::from(self.gui_scale);
    let (x, y) = (i64::from(r.0), i64::from(r.1));
    let (w, h) = (i64::from(r.2), i64::from(r.3));
    let fw = i64::from(self.frame.width);
    let fh = i64::from(self.frame.height);
    let x0 = (x * scale).clamp(0, fw);
    let y0 = (y * scale).clamp(0, fh);
    let x1 = ((x + w) * scale).clamp(0, fw);
    let y1 = ((y + h) * scale).clamp(0, fh);
    (
      x0 as usize,
      y0 as usize,
      x1.max(x0) as usize,
      y1.max(y0) as usize,
    )
  }

  /// Writes the glyphs of `text` with their top left at (`x`, `y`),
  /// without a shadow.
  fn glyphs(&mut self, x: i32, y: i32, text: &str, colour: Rgb, scale: u32) {
    let argb = 0xFF_00_00_00 | colour.to_u32();
    let step = GLYPH_ADVANCE * scale as i32;
    let s = scale as i32;
    for (i, ch) in text.chars().enumerate() {
      let gx = x + i as i32 * step;
      for row in 0..GLYPH_ROWS {
        for col in 0..GLYPH_COLUMNS {
          if BitmapFont::is_set(ch, col, row) {
            let px = gx + col as i32 * s;
            let py = y + row as i32 * s;
            self.fill((px, py, s, s), argb);
          }
        }
      }
    }
  }

  /// An isometric cube of `hue` in a 16 by 16 icon at (`x`, `y`).
  fn icon_cube(&mut self, x: i32, y: i32, hue: Rgb) {
    let top = hue.scale(SHADE_TOP);
    let left = hue.scale(SHADE_LEFT);
    let right = hue.scale(SHADE_RIGHT);
    for py in 0..ICON_SIDE {
      for px in 0..ICON_SIDE {
        let cx = f64::from(px) + 0.5;
        let cy = f64::from(py) + 0.5;
        let colour = if cx < 8.0 {
          let top_edge = 4.0 + cx * 0.5;
          let bottom_edge = 12.0 + cx * 0.5;
          if cy >= top_edge && cy < bottom_edge {
            Some(left)
          } else {
            None
          }
        } else {
          let top_edge = 12.0 - cx * 0.5;
          let bottom_edge = 20.0 - cx * 0.5;
          if cy >= top_edge && cy < bottom_edge {
            Some(right)
          } else {
            None
          }
        };
        let colour = match colour {
          Some(c) => Some(c),
          None => {
            let diamond = (cx - 8.0).abs() / 8.0 + (cy - 4.0).abs() / 4.0;
            (diamond <= 1.0).then_some(top)
          }
        };
        if let Some(c) = colour {
          self.fill((x + px, y + py, 1, 1), 0xFF_00_00_00 | c.to_u32());
        }
      }
    }
  }

  /// A flat disc of `hue` with a darker rim in a 16 by 16 icon.
  fn icon_disc(&mut self, x: i32, y: i32, hue: Rgb) {
    let rim = hue.scale(RIM_SHADE);
    for py in 0..ICON_SIDE {
      for px in 0..ICON_SIDE {
        let dx = f64::from(px) + 0.5 - 8.0;
        let dy = f64::from(py) + 0.5 - 8.0;
        let d = dx.hypot(dy);
        if d > FLAT_RADIUS {
          continue;
        }
        let colour = if d > FLAT_FILL_RADIUS { rim } else { hue };
        self.fill((x + px, y + py, 1, 1), 0xFF_00_00_00 | colour.to_u32());
      }
    }
  }
}

/// The pixel width of `text` at `scale`, in canvas units.
pub(crate) fn text_span(text: &str, scale: u32) -> i32 {
  text_width(text) * scale as i32
}

/// Blends a source colour with alpha in its top byte over `dst`.
fn blend(dst: u32, src: u32) -> u32 {
  let a = src >> 24;
  if a >= 255 {
    return src & 0x00FF_FFFF;
  }
  if a == 0 {
    return dst;
  }
  let mix = |shift: u32| -> u32 {
    let s = (src >> shift) & 0xFF;
    let d = (dst >> shift) & 0xFF;
    (s * a + d * (255 - a) + 127) / 255
  };
  (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

/// The colour of a durability bar at `left` of its full length.
fn durability_colour(left: f32) -> u32 {
  let green = (510.0 * left).min(255.0) as u32;
  let red = (510.0 * (1.0 - left)).min(255.0) as u32;
  0xFF_00_00_00 | (red << 16) | (green << 8)
}

/// A stable colour for an item or block name, from a muted palette
/// (own art, R21).
pub(crate) fn name_hue(name: &str) -> Rgb {
  let mut h = FNV_OFFSET;
  for b in name.bytes() {
    h ^= u64::from(b);
    h = h.wrapping_mul(FNV_PRIME);
  }
  let m = mix64(h);
  let channel = |shift: u32| HUE_BASE + ((m >> shift) & HUE_SPAN_MASK) as u8;
  Rgb {
    r: channel(0),
    g: channel(8),
    b: channel(16),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn opaque_source_replaces_the_destination() {
    assert_eq!(blend(0x00_11_22_33, 0xFF_AA_BB_CC), 0x00_AA_BB_CC);
  }

  #[test]
  fn transparent_source_keeps_the_destination() {
    assert_eq!(blend(0x00_11_22_33, 0x00_AA_BB_CC), 0x00_11_22_33);
  }

  #[test]
  fn half_alpha_mixes_the_channels() {
    let out = blend(0x00_00_00_00, 0x80_FF_FF_FF);
    assert_eq!(out, 0x00_80_80_80);
  }

  #[test]
  fn name_hue_is_stable_and_in_range() {
    let a = name_hue("stone");
    assert_eq!(a, name_hue("stone"));
    assert!(a.r >= HUE_BASE && a.g >= HUE_BASE && a.b >= HUE_BASE);
  }

  #[test]
  fn text_span_counts_six_units_per_glyph() {
    assert_eq!(text_span("ab", 1), 12);
    assert_eq!(text_span("ab", 2), 24);
  }
}
