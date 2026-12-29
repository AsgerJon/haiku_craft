//! GuiPainter: widgets and text for the game's screens, in canvas units
//! (Spec 12.1.1, 12.8.2, 12.8.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_content::{Biome, BlockId, Content, ItemKind};
use haiku_core::{mix64, text_width, Aabb, Direction, Rgb, GLYPH_ADVANCE};
use haiku_items::{ItemStack, MenuKind};
use haiku_player::Player;

use crate::bitmap_font::{BitmapFont, GLYPH_COLUMNS, GLYPH_ROWS};
use crate::compass_needle::{NeedleView, REST_FRAME};
use crate::entity_model::{preview_camera, EntityModel};
use crate::flat_batch::FlatBatch;
use crate::framebuffer::Framebuffer;
use crate::item_layer::look_layers;
use crate::overlay::Overlay;
use crate::pack_image::PackImage;
use crate::potion_look::{potion_look, tint_texel};
use crate::sky_renderer::SkyRenderer;
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::{Front, TextureId};
use crate::textured_items::{block_boxes, is_box_model};
use crate::ui_sprite::UiSprite;
use crate::window_art::{WindowArt, BURN_BOX, FUEL_BOX};
use crate::world_picture::scaled;

mod banner_art;
mod effect_art;
mod island_art;
mod pack_art;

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
pub(crate) const ICON_SIDE: i32 = 16;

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

/// The colour that tints grass-type textures in block icons, which have no
/// biome. Own colour, R148.
const GRASS_ICON_TINT: u32 = 0x91_BD_59;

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

/// What the pixels of enchanted armour have over their colour in the
/// scratch framebuffer of the preview, a bit that no colour uses (R590).
const SHIMMER_PIXEL: u32 = 1 << 24;

/// The biome whose colours the title panorama uses (own art, R21).
pub(crate) const PANORAMA_BIOME: Biome = Biome::Plains;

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

/// The highlight of selected text in a field (own palette, R21; issue cua).
const FIELD_SELECTION: u32 = 0xFF_33_66_CC;

/// The selected list row tint, faint enough for the grey lines on it (own
/// palette, R21; R606).
const LIST_SELECTED: u32 = 0x40_80_80_FF;

/// The line about a row of the list of worlds: white that lets the ground
/// through, so that it is lighter than any sky behind it (APPROX, own
/// palette, R606).
const LIST_EDGE: u32 = 0x50_FF_FF_FF;

/// The line about the selected row of the list (APPROX, own palette,
/// R606).
const LIST_EDGE_SELECTED: u32 = 0xFF_FF_FF_FF;

/// The dark frame about the picture of a world (APPROX, own palette,
/// R606).
const PICTURE_EDGE: u32 = 0xFF_10_10_10;

/// The lines of a list row under its name, a light grey (APPROX, own
/// palette, R606). On the ground of the list its contrast is about 4 to 1
/// over the plain sky of the menu, and 3 to 1 over the brightest cloud.
const LIST_GREY: Rgb = Rgb::from_hex(0xD8_D8_D8);

/// The room between the picture of a world and its lines, and between the
/// lines and the edge of the row, in canvas units (APPROX, own layout,
/// R606).
const LIST_PAD: i32 = 4;

/// What ends a line of a list row that is too long for it (R606).
const DOTS: &str = "...";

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

/// The empty part of a brewing bar and fuel gauge (own palette, R402).
const BREW_EMPTY: u32 = 0xFF_37_37_37;

/// The filled part of a brewing progress bar (own palette, R402).
const BREW_FULL: u32 = 0xFF_B4_7A_E0;

/// The filled part of a brewing fuel gauge (own palette, R402).
const BREW_FUEL_FULL: u32 = 0xFF_FF_8A_1A;

/// The durability bar back (own palette, R21).
const DURABILITY_BACK: u32 = 0xFF_00_00_00;

/// The faint outline of a pearl in its empty slot: dark and mostly clear, so
/// that the slot reads as empty (own palette, R694).
const PEARL_SHADE: u32 = 0x60_20_20_20;

/// The outline of a pearl of 12 units in an icon of 16, as runs of units:
/// the row, the first column, and the length (APPROX, our own drawing,
/// R694). The last four lie inside, as light and shade on it. No unit is
/// named twice.
const PEARL_OUTLINE: [(i32, i32, i32); 26] = [
  (2, 6, 4),
  (3, 4, 2),
  (3, 10, 2),
  (4, 3, 1),
  (4, 12, 1),
  (5, 3, 1),
  (5, 12, 1),
  (6, 2, 1),
  (6, 13, 1),
  (7, 2, 1),
  (7, 13, 1),
  (8, 2, 1),
  (8, 13, 1),
  (9, 2, 1),
  (9, 13, 1),
  (10, 3, 1),
  (10, 12, 1),
  (11, 3, 1),
  (11, 12, 1),
  (12, 4, 2),
  (12, 10, 2),
  (13, 6, 4),
  (5, 6, 2),
  (6, 5, 1),
  (9, 10, 1),
  (10, 8, 2),
];

/// The veil over an item that cannot be used yet: pale, as L5563 has it, and
/// half clear, so that the item shows through (own palette, R650).
const COOLDOWN_VEIL: u32 = 0x80_FF_FF_FF;

/// The full colour of text, white (own palette, R21).
const TEXT_WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The colour of disabled text and dim labels (own palette, R21).
const TEXT_DIM: Rgb = Rgb::from_hex(0x70_70_70);

/// The colour of the time of day before a line of the chat: a quiet grey
/// (APPROX, own palette, R592).
const CHAT_STAMP: Rgb = Rgb::from_hex(0xA0_A0_A0);

/// The alpha of the strip behind a row of the chat, half of 255 (L5664, 50
/// percent).
const CHAT_BG_ALPHA: f32 = 128.0;

/// The space beside the text of a row of the chat, 2. The game wraps the
/// lines with the same (`ChatPlace` of haiku_game, R592).
const CHAT_PAD: i32 = 2;

/// The colour of a hint in an empty text field (own palette, R21).
const TEXT_HINT: Rgb = Rgb::from_hex(0x90_90_90);

/// The text caret colour, opaque white (own palette, R21).
const TEXT_WHITE_ARGB: u32 = 0xFF_FF_FF_FF;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Paints the game's screens and HUD into the overlay of a frame.
///
/// Widgets take a rectangle `r` of (x, y, width, height) in canvas
/// units. One canvas unit is `gui_scale` framebuffer pixels, so the
/// canvas is the framebuffer divided by `gui_scale` (architecture
/// section 8). Drawing outside the framebuffer is clipped.
///
/// The overlay has the size of the GUI (`FrameSizes`, R706) and is laid
/// over the frame after the painting (lag stage 27), and a framebuffer pixel
/// here is one of the overlay. A colour with alpha blends over
/// what the overlay holds at that texel, and where the overlay is still
/// empty it keeps its alpha for the world under it.
pub struct GuiPainter<'a> {
  /// The overlay painted into, at the size of the GUI.
  overlay: &'a mut Overlay,
  /// The framebuffer the sky of the title panorama is drawn into before
  /// it is copied into the overlay. The renderer keeps it between
  /// frames, and `panorama` gives it the size of the overlay.
  sky_frame: &'a mut Framebuffer,
  /// Framebuffer pixels per canvas unit, at least 1.
  gui_scale: u32,
  /// The catalog, for item names and the panorama biome.
  content: &'static Content,
  /// The sky, for the title panorama.
  sky: &'a SkyRenderer,
  /// The entity models, for the inventory player preview.
  models: &'a EntityModel,
  /// The texture sheet, for the faces of block icons (R148).
  atlas: &'a TextureAtlas,
  /// The viewer whose reading the needle of an Ender Compass shows, or
  /// None where no world is shown (R537).
  needle: Option<NeedleView>,
  /// The pictured container window that is being painted: its top left
  /// corner and its kind. The slots and gauges painted after it are laid
  /// into its picture. None while no window was drawn from a picture of
  /// the pack (R569).
  pictured: Option<(i32, i32, MenuKind)>,
  /// Whether the icon that is being painted is that of an enchanted item,
  /// whose texels the overlay marks for the shimmer (R590).
  shimmers: bool,
  /// The place of the slot made for the Super Ender Pearl, from the time it
  /// is told until the next slot is painted (R694).
  pearl_at: Option<(i32, i32)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> GuiPainter<'a> {
  /// A painter into `overlay` at `gui_scale` pixels per canvas unit.
  /// `sky_frame` is the scratch framebuffer of `panorama`, of any size.
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0. The game resolves the Auto scale before it
  /// reaches the renderer.
  pub(crate) fn new(
    overlay: &'a mut Overlay,
    sky_frame: &'a mut Framebuffer,
    gui_scale: u32,
    content: &'static Content,
    sky: &'a SkyRenderer,
    models: &'a EntityModel,
    atlas: &'a TextureAtlas,
  ) -> GuiPainter<'a> {
    assert!(gui_scale >= 1, "the GUI scale must be at least 1");
    GuiPainter {
      overlay,
      sky_frame,
      gui_scale,
      content,
      sky,
      models,
      atlas,
      needle: None,
      pictured: None,
      shimmers: false,
      pearl_at: None,
    }
  }

  /// Goes on painting at `gui_scale` pixels per canvas unit, and returns
  /// the scale so far, for the caller to go back to (R592).
  ///
  /// # Panics
  ///
  /// When `gui_scale` is 0.
  pub(crate) fn set_scale(&mut self, gui_scale: u32) -> u32 {
    assert!(gui_scale >= 1, "the GUI scale must be at least 1");
    std::mem::replace(&mut self.gui_scale, gui_scale)
  }

  /// Sets the viewer whose reading an Ender Compass icon shows (R537).
  /// Without one the icon shows its needle straight ahead.
  pub(crate) fn set_needle(&mut self, needle: NeedleView) {
    self.needle = Some(needle);
  }

  /// The canvas size in units, the framebuffer divided by the scale.
  pub fn canvas(&self) -> (i32, i32) {
    let scale = self.gui_scale;
    (
      (self.overlay.width() / scale) as i32,
      (self.overlay.height() / scale) as i32,
    )
  }

  /// Blends `argb` (alpha in the top byte) over a rectangle.
  pub fn fill(&mut self, r: (i32, i32, i32, i32), argb: u32) {
    let (x0, y0, x1, y1) = self.clip(r);
    let width = self.overlay.width() as usize;
    for py in y0..y1 {
      for px in x0..x1 {
        self.overlay.blend(py * width + px, argb);
      }
    }
  }

  /// The interface picture `sprite` of the resource pack, at its own size,
  /// or None when the pack gives none (R195).
  pub(crate) fn ui_sprite(&self, sprite: UiSprite) -> Option<&'a PackImage> {
    let atlas: &'a TextureAtlas = self.atlas;
    atlas.ui(sprite)
  }

  /// Blends `image` over the canvas with its top left at (`x`, `y`), one
  /// canvas unit per texel (R195).
  pub(crate) fn blit(&mut self, x: i32, y: i32, image: &PackImage) {
    self.blit_columns(x, y, image, image.width() as i32);
  }

  /// Blends the first `columns` columns of `image` over the canvas, so a
  /// bar fills from its left edge. A count above the width draws the whole
  /// picture (R195).
  pub(crate) fn blit_columns(
    &mut self,
    x: i32,
    y: i32,
    image: &PackImage,
    columns: i32,
  ) {
    let shown = columns.clamp(0, image.width() as i32) as u32;
    for ty in 0..image.height() {
      for tx in 0..shown {
        let argb = image.texel(tx, ty);
        if argb >> 24 != 0 {
          let at = (x + tx as i32, y + ty as i32, 1, 1);
          self.fill(at, argb);
        }
      }
    }
  }

  /// Blends `image` over the canvas scaled to `width` by `height` units,
  /// with its top left at (`x`, `y`). The HUD is laid out in vanilla units,
  /// and a pack may draw its pictures at another size: Faithful's HUD is
  /// twice the vanilla size, so each picture is sampled to its layout size
  /// (R206).
  pub(crate) fn blit_fit(
    &mut self,
    x: i32,
    y: i32,
    image: &PackImage,
    width: i32,
    height: i32,
  ) {
    self.blit_fit_columns(x, y, image, width, height, width);
  }

  /// As `blit_fit`, drawing only the first `columns` units of the fitted
  /// picture, so a bar fills from its left edge (R206).
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0.
  pub(crate) fn blit_fit_columns(
    &mut self,
    x: i32,
    y: i32,
    image: &PackImage,
    width: i32,
    height: i32,
    columns: i32,
  ) {
    self.blit_fit_span((x, y), image, (width, height), 0..columns);
  }

  /// As `blit_fit`, drawing only the units `columns` of the fitted picture,
  /// each where it lies in the whole of it, so that a bar can be broken into
  /// pieces. `at` is the top left of the whole picture and `size` its width
  /// and height; what `columns` holds beyond them is left out (R646).
  ///
  /// # Panics
  ///
  /// When a side of `size` is not above 0.
  pub(crate) fn blit_fit_span(
    &mut self,
    at: (i32, i32),
    image: &PackImage,
    size: (i32, i32),
    columns: Range<i32>,
  ) {
    let ((x, y), (width, height)) = (at, size);
    assert!(width > 0 && height > 0, "a fitted picture needs a size");
    let scale = self.gui_scale as i32;
    let (pw, ph) = (i64::from(image.width()), i64::from(image.height()));
    let (w, h) = (i64::from(width * scale), i64::from(height * scale));
    let first = columns.start.clamp(0, width) * scale;
    let last = columns.end.clamp(0, width) * scale;
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    for ty in 0..height * scale {
      // The centre of each source span, so a picture twice the size takes
      // the middle texel of each two by two block. The picture is sampled
      // at the pixels of the screen, so a larger scale shows more of it
      // (R556).
      let sy = (2 * i64::from(ty) + 1) * ph / (2 * h);
      for tx in first..last {
        let (px, py) = (x * scale + tx, y * scale + ty);
        if !(0..wide).contains(&px) || !(0..high).contains(&py) {
          continue;
        }
        let sx = (2 * i64::from(tx) + 1) * pw / (2 * w);
        let argb = image.texel(sx as u32, sy as u32);
        if argb >> 24 != 0 {
          let at = py as usize * wide as usize + px as usize;
          self.overlay.blend(at, argb);
        }
      }
    }
  }

  /// Blends `image` with its centre at `centre` on the canvas (R195).
  fn blit_centred(&mut self, centre: (i32, i32), image: &PackImage) {
    let x = centre.0 - image.width() as i32 / 2;
    let y = centre.1 - image.height() as i32 / 2;
    self.blit(x, y, image);
  }

  /// Blends `image` repeated from the top left corner of `r` over the
  /// rectangle `r` only (R195).
  pub(crate) fn tile_within(
    &mut self,
    r: (i32, i32, i32, i32),
    image: &PackImage,
  ) {
    let (x0, y0, w, h) = r;
    let (iw, ih) = (image.width() as i32, image.height() as i32);
    for py in 0..h {
      for px in 0..w {
        let texel = image.texel((px % iw) as u32, (py % ih) as u32);
        if texel >> 24 != 0 {
          self.fill((x0 + px, y0 + py, 1, 1), texel);
        }
      }
    }
  }

  /// Blends `image` over the whole canvas, repeated from the top left
  /// corner in whole tiles (R195).
  pub(crate) fn tile(&mut self, image: &PackImage) {
    let (cw, ch) = self.canvas();
    let (w, h) = (image.width() as i32, image.height() as i32);
    let mut y = 0;
    while y < ch {
      let mut x = 0;
      while x < cw {
        self.blit(x, y, image);
        x += w;
      }
      y += h;
    }
  }

  /// Draws the bevelled panel behind a list or a dialog over a rectangle:
  /// the picture of the pack, which may let the world shine through, or
  /// grey without one.
  pub fn panel(&mut self, r: (i32, i32, i32, i32)) {
    match self.ui_sprite(UiSprite::MenuListBackground) {
      Some(image) => self.tile_within(r, image),
      None => self.fill(r, PANEL_FILL),
    }
    self.bevel(r);
  }

  /// Draws the bevelled grey panel of a window with slots over a
  /// rectangle. Nothing shines through it, whatever the pack gives for the
  /// back of a list (the owner's features/inventory_icons.md, R589).
  pub fn solid_panel(&mut self, r: (i32, i32, i32, i32)) {
    self.fill(r, PANEL_FILL);
    self.bevel(r);
  }

  /// Draws the light and the dark edges of a panel over a rectangle.
  fn bevel(&mut self, r: (i32, i32, i32, i32)) {
    let (x, y, w, h) = r;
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
  /// section 8). A glyph of the pack's font is drawn in the same advance,
  /// and its tail may reach one unit lower (`pack_art`, R569).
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

  /// Draws `text` as `text` does, with its shadow at scale 1, at the
  /// opacity `alpha` from 0 to 1, so that what is behind shows through
  /// (R552).
  pub fn faded_text(
    &mut self,
    x: i32,
    y: i32,
    text: &str,
    color: Rgb,
    alpha: f32,
  ) {
    let cover = ((alpha.clamp(0.0, 1.0) * 255.0).round() as u32) << 24;
    let dim = cover | color.scale(SHADOW_SCALE).to_u32();
    let (sx, sy) = (x + SHADOW_OFFSET, y + SHADOW_OFFSET);
    self.glyphs_argb(sx, sy, text, dim, 1);
    self.glyphs_argb(x, y, text, cover | color.to_u32(), 1);
  }

  /// Draws a row of the chat over the strip `r`: the time of day `stamp` in
  /// grey, and `text` in white, `indent` units to the right of the place
  /// of the time. The strip and both texts have the opacity `alpha` from 0
  /// to 1 (12.7.2; R552, R592). The HUD draws the closed chat with this and
  /// the chat screen the open one.
  pub fn chat_row(
    &mut self,
    r: (i32, i32, i32, i32),
    stamp: &str,
    text: &str,
    indent: i32,
    alpha: f32,
  ) {
    let alpha = alpha.clamp(0.0, 1.0);
    self.fill(r, ((CHAT_BG_ALPHA * alpha).round() as u32) << 24);
    let (x, y) = (r.0 + CHAT_PAD, r.1 + 1);
    self.faded_text(x, y, stamp, CHAT_STAMP, alpha);
    self.faded_text(x + indent, y, text, TEXT_WHITE, alpha);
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
    // The picture of the pack for the state of the button, where the
    // pack has it (R569).
    if !self.pack_button(r, hovered, enabled) {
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
    }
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
    // The track and the handle of the pack, where it has both (R569).
    if !self.pack_slider(r, fraction, hovered) {
      let fill = if hovered { BUTTON_HOVER } else { BUTTON_FILL };
      self.fill(r, fill);
      let filled = (f64::from(w) * f64::from(fraction)).round() as i32;
      self.fill((x, y, filled, h), SLIDER_FILL);
    }
    let tx = x + (w - text_span(label, 1)) / 2;
    let ty = y + (h - GLYPH_ROWS as i32) / 2;
    self.text(tx, ty, label, TEXT_WHITE, true, 1);
  }

  /// Draws a text field with its text, or its hint when empty.
  ///
  /// `cursor` is the caret position in characters, drawn only when the
  /// field is focused. A text that is longer than the field is shown
  /// from the first character that keeps the caret inside the field, and
  /// cut where the room ends, so the text, its selection and the caret
  /// stay inside (R564).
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
    selection: Option<(usize, usize)>,
  ) {
    let chars = text.chars().count();
    assert!(
      cursor <= chars,
      "cursor {cursor} is past the {chars} characters of the field"
    );
    let (x, y, w, h) = r;
    // The picture of the pack for a field at rest or in use, where the
    // pack has it (R569).
    if !self.pack_field(r, focused) {
      self.fill(r, FIELD_FILL);
      let edge = if focused { FIELD_FOCUS } else { FIELD_EDGE };
      self.fill((x, y, w, 1), edge);
      self.fill((x, y + h - 1, w, 1), edge);
      self.fill((x, y, 1, h), edge);
      self.fill((x + w - 1, y, 1, h), edge);
    }
    let tx = x + 4;
    let ty = y + (h - GLYPH_ROWS as i32) / 2;
    // APPROX: the documents give no rule for a text longer than its box
    // (L5655 gives only the 256 characters of the chat). The box shows
    // the characters `first..last`: from the first one that keeps the
    // caret inside, and as many as there is room for (R564).
    let all: Vec<char> = text.chars().collect();
    let span = |from: usize, to: usize| -> i32 {
      let part: String = all[from..to].iter().collect();
      text_span(&part, 1)
    };
    let room = w - 8;
    let mut first = 0;
    while first < cursor && span(first, cursor) > room {
      first += 1;
    }
    let mut last = chars;
    while last > cursor && span(first, last) > room {
      last -= 1;
    }
    if let Some((start, end)) = selection {
      assert!(
        start < end && end <= chars,
        "selection {start}..{end} is outside the {chars} characters"
      );
      let from = start.clamp(first, last);
      let to = end.clamp(first, last);
      let left = tx + span(first, from);
      let width = span(from, to);
      let height = GLYPH_ROWS as i32 + 2;
      self.fill((left, ty - 1, width, height), FIELD_SELECTION);
    }
    if text.is_empty() && !focused {
      self.text(tx, ty, hint, TEXT_HINT, false, 1);
    } else {
      let shown: String = all[first..last].iter().collect();
      self.text(tx, ty, &shown, TEXT_WHITE, false, 1);
    }
    if focused {
      let caret = tx + span(first, cursor);
      self.fill((caret, ty, 1, GLYPH_ROWS as i32), TEXT_WHITE_ARGB);
    }
  }

  /// Draws the row `r` of the list of worlds (R606): a thin line about it,
  /// `picture` in the area `place` with a dark frame about that, and to the
  /// right of it `lines`, the first one in white and the others in grey.
  /// The line about the selected row is white, and the row is lighter
  /// behind its lines and not over its picture.
  ///
  /// A line that is longer than the row has room for is cut and ends in
  /// dots. The lines lie in the middle of the height of the row.
  ///
  /// # Panics
  ///
  /// When `place` is empty.
  pub fn list_row(
    &mut self,
    r: (i32, i32, i32, i32),
    place: (i32, i32, i32, i32),
    picture: &PackImage,
    lines: &[String],
    selected: bool,
  ) {
    let (x, y, w, h) = r;
    if selected {
      self.fill(r, LIST_SELECTED);
      self.outline(r, LIST_EDGE_SELECTED);
    } else {
      self.outline(r, LIST_EDGE);
    }
    let (px, py, pw, ph) = place;
    self.outline((px - 1, py - 1, pw + 2, ph + 2), PICTURE_EDGE);
    self.world_picture(place, picture);
    let left = px + pw + 1 + LIST_PAD;
    let room = x + w - LIST_PAD - left;
    let below = LINE_HEIGHT - GLYPH_ROWS as i32;
    let high = lines.len() as i32 * LINE_HEIGHT - below;
    let top = y + (h - high) / 2;
    for (i, line) in lines.iter().enumerate() {
      let colour = if i == 0 { TEXT_WHITE } else { LIST_GREY };
      let ly = top + i as i32 * LINE_HEIGHT;
      self.text(left, ly, &cut_to(line, room), colour, true, 1);
    }
  }

  /// Draws `picture` over the rectangle `r`, scaled to its pixels on the
  /// screen by averages (R606).
  fn world_picture(
    &mut self,
    r: (i32, i32, i32, i32),
    picture: &PackImage,
  ) {
    let (x, y, w, h) = r;
    assert!(w > 0 && h > 0, "the picture of a world needs a place");
    let scale = self.gui_scale as i32;
    let (across, down) = (w * scale, h * scale);
    let shown = scaled(picture, (across as u32, down as u32));
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    for (index, argb) in shown.into_iter().enumerate() {
      let index = index as i32;
      let (px, py) =
        (x * scale + index % across, y * scale + index / across);
      if (0..wide).contains(&px) && (0..high).contains(&py) {
        self.overlay.blend((py * wide + px) as usize, argb);
      }
    }
  }

  /// Draws a line of one unit along the inside of the edges of a rectangle,
  /// over no place twice, so that a colour with an alpha is even (R606).
  fn outline(&mut self, r: (i32, i32, i32, i32), argb: u32) {
    let (x, y, w, h) = r;
    self.fill((x, y, w, 1), argb);
    self.fill((x, y + h - 1, w, 1), argb);
    self.fill((x, y + 1, 1, h - 2), argb);
    self.fill((x + w - 1, y + 1, 1, h - 2), argb);
  }

  /// Draws the cell of a slot, `SLOT_SIDE` wide, whose top left corner is at
  /// (`x`, `y`): sunk into the panel, dark above and light below.
  fn cell(&mut self, x: i32, y: i32) {
    self.fill((x, y, SLOT_SIDE, SLOT_SIDE), SLOT_LIGHT);
    self.fill((x, y, SLOT_SIDE - 1, SLOT_SIDE - 1), SLOT_DARK);
    self.fill((x + 1, y + 1, ICON_SIDE, ICON_SIDE), SLOT_FILL);
  }

  /// Tells that the slot at (`x`, `y`), which is painted next, is the one
  /// made for the Super Ender Pearl (R694). No pack has it in its picture of
  /// the inventory, so its cell is drawn over that (`pearl_cell`), and while
  /// it is empty the faint outline of a pearl.
  pub fn pearl_place(&mut self, x: i32, y: i32) {
    self.pearl_at = Some((x, y));
  }

  /// Draws an inventory slot with its item, if any.
  ///
  /// A pack may give two pictures for the slot under the pointer, one for
  /// behind the item and one for before it. One that hides the item lies
  /// behind it, whatever the pack calls it (`hides_item`, R589).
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
    // In a pictured window the picture has the slot, and the icon lies
    // in it at the place that the layout gives. The built-in slot is
    // drawn from that place, with its icon one unit in (R569).
    let of_pearl = self.pearl_at.take() == Some((x, y));
    let (ix, iy) = if self.pictured.is_some() {
      if of_pearl {
        self.pearl_cell(x - 1, y - 1);
      }
      (x, y)
    } else {
      self.cell(x, y);
      (x + 1, y + 1)
    };
    if of_pearl && stack.is_none() {
      for (row, column, wide) in PEARL_OUTLINE {
        self.fill((ix + column, iy + row, wide, 1), PEARL_SHADE);
      }
    }
    let back = self.ui_sprite(UiSprite::SlotHighlightBack);
    let front = self.ui_sprite(UiSprite::SlotHighlightFront);
    let back = back.or(front.filter(|image| hides_item(image)));
    let front = front.filter(|image| !hides_item(image));
    let centre = (ix + ICON_SIDE / 2, iy + ICON_SIDE / 2);
    if hovered {
      if back.is_none() && front.is_none() {
        self.fill((ix, iy, ICON_SIDE, ICON_SIDE), HOVER_TINT);
      }
      if let Some(image) = back {
        self.blit_centred(centre, image);
      }
    }
    if let Some(stack) = stack {
      self.item(ix, iy, stack);
    }
    if hovered {
      if let Some(image) = front {
        self.blit_centred(centre, image);
      }
    }
  }

  /// Lays the veil of a cooldown over the item that `slot` has drawn at the
  /// same place, for an item that has to wait out the part `share` of it, 0
  /// to 1 (L5563; R650).
  pub fn slot_veil(&mut self, x: i32, y: i32, share: f32) {
    // The built-in slot has its icon one unit in, as `slot` draws it.
    let edge = i32::from(self.pictured.is_none());
    self.veil(x + edge, y + edge, veil_rows(share));
  }

  /// Lays the veil of a cooldown over the lowest `rows` units of the icon at
  /// (`x`, `y`). It shrinks toward the bottom as the time runs out (L5563;
  /// R650).
  pub(crate) fn veil(&mut self, x: i32, y: i32, rows: i32) {
    self.fill((x, y + ICON_SIDE - rows, ICON_SIDE, rows), COOLDOWN_VEIL);
  }

  /// Draws an item's 16 by 16 icon, its count, and its durability bar.
  ///
  /// Blocks draw as an isometric cube. Other items draw their sprite from
  /// the texture pack (R152), or a flat disc when the pack has none; the
  /// disc colour comes from the item's name (own palette, R21). The icon of
  /// an enchanted item is marked for the shimmer, which its count and its
  /// durability bar lie over (`ItemStack::shimmers`, R590).
  ///
  /// # Panics
  ///
  /// When the stack's item is not registered in the catalog.
  pub fn item(&mut self, x: i32, y: i32, stack: &ItemStack) {
    self.shimmers = stack.shimmers(self.content);
    let def = stack.def(self.content);
    // A dyed item without a picture is a disc in its dye (R565).
    let hue = match stack.dyed {
      Some(dye) => dye,
      None => name_hue(def.name),
    };
    // A banner shows its cloth, and so does a shield with arms (R652).
    let bears = self.arms_icon(x, y, stack);
    match def.kind {
      _ if bears => {}
      ItemKind::Block(kind) => {
        let block = self.content.blocks.id(kind);
        if is_box_model(self.content.blocks.def(block).model) {
          self.icon_boxes(x, y, block);
        } else {
          // A block that is not drawn as boxes, such as a torch, shows its
          // item sprite; without one, its own block texture (R167).
          let atlas = self.atlas;
          let item = self.content.items.id(def.kind);
          let tile = match atlas.item_tile(item) {
            Some(tile) => tile,
            None => TextureId::for_face(block, Direction::North, None),
          };
          self.icon_sprite(x, y, tile);
        }
      }
      _ => {
        let atlas = self.atlas;
        let id = self.content.items.id(def.kind);
        // An Ender Compass shows the picture of its needle (R537).
        // Wings that carry no more show their torn picture (R558).
        let torn =
          def.kind == ItemKind::Elytra && stack.is_worn_out(self.content);
        let tile = match self.needle_frame(stack) {
          Some(frame) => Some(atlas.compass_tile(frame)),
          None if torn => atlas.torn_wings_tile().or(atlas.item_tile(id)),
          None => atlas.item_tile(id),
        };
        // A potion bottle or a tipped arrow draws its coloured layer in
        // the colour of the potion, and no glint (R547).
        let look = potion_look(stack, self.content);
        // A dyed or a trimmed item draws its own pictures, each in its
        // colour (R565, R566).
        let layers = look_layers(stack, self.content, atlas);
        match (tile, look) {
          _ if !layers.is_empty() => {
            for layer in layers {
              self.icon_sprite_tinted(x, y, layer.tile, layer.tint);
            }
          }
          (Some(tile), Some((layer, color))) => {
            self.icon_sprite(x, y, tile);
            if let Some((layer_tile, _)) = atlas.liquid(layer) {
              self.icon_sprite_tinted(x, y, layer_tile, color);
            }
          }
          (Some(tile), None) => self.icon_sprite(x, y, tile),
          (None, Some((_, color))) => self.icon_disc(x, y, color),
          (None, None) => self.icon_disc(x, y, hue),
        }
      }
    }
    self.shimmers = false;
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

  /// The compass picture `stack` shows, or None when it is no Ender
  /// Compass (R537). The overlay notes it, since the needle turns with the
  /// viewer and with time (R586).
  fn needle_frame(&mut self, stack: &ItemStack) -> Option<usize> {
    let frame = match self.needle {
      Some(view) => view.frame(stack, self.content),
      None => (stack.def(self.content).kind == ItemKind::EnderCompass)
        .then_some(REST_FRAME),
    };
    if let Some(frame) = frame {
      self.overlay.note_needle(stack, frame);
    }
    frame
  }

  /// Has the overlay note an icon of `tile` when the tile moves with time
  /// (R586).
  fn note_tile(&mut self, tile: TextureId) {
    if self.atlas.moves(tile) {
      self.overlay.note_moving();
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
    if self.pack_bar(WindowArt::burn, BURN_BOX, fraction) {
      return;
    }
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
    if self.pack_flame(fraction) {
      return;
    }
    self.fill((x, y, 14, 14), FLAME_EMPTY);
    let height = (14.0 * f64::from(fraction)).round() as i32;
    self.fill((x, y + 14 - height, 14, height), FLAME_FULL);
  }

  /// Draws the brewing progress bar, a 9 by 28 column filled from the
  /// bottom to `fraction` (R402). APPROX: a plain bar, since the bubble
  /// animation of Spec 12.4 is a gap.
  ///
  /// # Panics
  ///
  /// When `fraction` is outside 0 to 1.
  pub fn brew_progress(&mut self, x: i32, y: i32, fraction: f32) {
    assert!(
      (0.0..=1.0).contains(&fraction),
      "brew fraction outside 0 to 1"
    );
    if self.pack_brew(fraction) {
      return;
    }
    self.fill((x, y, 9, 28), BREW_EMPTY);
    let height = (28.0 * f64::from(fraction)).round() as i32;
    self.fill((x, y + 28 - height, 9, height), BREW_FULL);
  }

  /// Draws the brewing fuel gauge, an 18 by 4 bar filled from the left to
  /// `fraction` of the fuel uses left (R402).
  ///
  /// # Panics
  ///
  /// When `fraction` is outside 0 to 1.
  pub fn brew_fuel(&mut self, x: i32, y: i32, fraction: f32) {
    assert!(
      (0.0..=1.0).contains(&fraction),
      "fuel fraction outside 0 to 1"
    );
    if self.pack_bar(WindowArt::fuel, FUEL_BOX, fraction) {
      return;
    }
    self.fill((x, y, 18, 4), BREW_EMPTY);
    let width = (18.0 * f64::from(fraction)).round() as i32;
    self.fill((x, y, width, 4), BREW_FUEL_FULL);
  }

  /// Draws a tooltip box with one coloured line of text per entry, its top
  /// left at (`x`, `y`). A box that would leave the canvas there is moved
  /// inside it, so that every line of an enchanted item is seen (APPROX,
  /// R590). One larger than the canvas starts at its left or top edge.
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
    let (wide, high) = self.canvas();
    let x = x.min(wide - w).max(0);
    let y = y.min(high - h).max(0);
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
  /// over the pixels it covers, which become opaque texels. Those of
  /// enchanted armour and wings are marked for the shimmer (R590).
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
    // The look is already the pointer's offset from the rectangle's centre
    // (screen_layout), so it is only scaled here (R169).
    let nx = (look_x / PREVIEW_SPAN).clamp(-1.0, 1.0);
    let ny = (look_y / PREVIEW_SPAN).clamp(-1.0, 1.0);
    let scale = self.gui_scale;
    let pw = w as u32 * scale;
    let ph = h as u32 * scale;
    let mut scratch = Framebuffer::new(pw, ph);
    scratch.clear(Rgb::from_hex(0));
    let mut batch = FlatBatch::new();
    self
      .models
      .draw_preview(&mut batch, p, f64::from(nx), f64::from(ny));
    let marked = |shown: Rgb, _: (u32, u32), _: u32| {
      SHIMMER_PIXEL | shown.to_u32()
    };
    let cam = preview_camera();
    batch.fill_lit(&mut scratch, &cam, self.models, marked);
    let fw = i64::from(self.overlay.width());
    let fh = i64::from(self.overlay.height());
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
        let seen = scratch.color[src];
        self.overlay.put(dst, seen);
        if seen & SHIMMER_PIXEL != 0 {
          self.overlay.mark(dx as u32, dy as u32, scale, 0xFF);
        }
      }
    }
  }

  /// Draws the title panorama at `seconds` over the whole framebuffer.
  /// The window has it under the overlay instead, where the GPU draws it
  /// (`Renderer::draw_panorama`, R592).
  ///
  /// The sky is drawn into the scratch framebuffer, which takes the size
  /// of the overlay first, and every pixel of it becomes an opaque texel
  /// of the overlay.
  ///
  /// # Panics
  ///
  /// When `seconds` is not finite.
  pub fn panorama(&mut self, seconds: f32) {
    let biome = self.content.biome(PANORAMA_BIOME);
    let colours = (biome.sky_color, biome.fog_color);
    let (width, height) = (self.overlay.width(), self.overlay.height());
    if self.sky_frame.width != width || self.sky_frame.height != height {
      *self.sky_frame = Framebuffer::new(width, height);
    }
    self.sky.panorama(self.sky_frame, seconds, colours);
    for (index, &colour) in self.sky_frame.color.iter().enumerate() {
      self.overlay.put(index, colour);
    }
  }

  /// The backdrop of a screen over the world: the pack's in-world menu
  /// picture tiled over the frame, or the frame darkened by half when the
  /// pack gives none (R195). The darkening is black at half alpha over
  /// every texel of the overlay, which halves the world under it and
  /// what was painted before it.
  pub fn dim(&mut self) {
    if let Some(image) = self.ui_sprite(UiSprite::InworldBackground) {
      self.tile(image);
      return;
    }
    self.overlay.dim();
  }

  /// The pixel bounds `(x0, y0, x1, y1)` of a canvas rectangle, clipped
  /// to the framebuffer.
  fn clip(&self, r: (i32, i32, i32, i32)) -> (usize, usize, usize, usize) {
    let scale = i64::from(self.gui_scale);
    let (x, y) = (i64::from(r.0), i64::from(r.1));
    let (w, h) = (i64::from(r.2), i64::from(r.3));
    let fw = i64::from(self.overlay.width());
    let fh = i64::from(self.overlay.height());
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
    self.glyphs_argb(x, y, text, 0xFF_00_00_00 | colour.to_u32(), scale);
  }

  /// `glyphs` in a colour with its alpha in the top byte (R552).
  fn glyphs_argb(
    &mut self,
    x: i32,
    y: i32,
    text: &str,
    argb: u32,
    scale: u32,
  ) {
    let step = GLYPH_ADVANCE * scale as i32;
    let s = scale as i32;
    for (i, ch) in text.chars().enumerate() {
      let gx = x + i as i32 * step;
      // A glyph of the pack's font takes the place of the built-in one,
      // inside the same advance (R569).
      if self.pack_glyph(ch, (gx, y), argb, scale) {
        continue;
      }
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

  /// An isometric block in a 16 by 16 icon at (`x`, `y`), with the block's
  /// own textures on the three faces each box shows (R148, R183). A whole
  /// cell is the cube icon. The boxes are painted back to front, so the
  /// nearest box with an opaque texel at a pixel is the one shown.
  fn icon_boxes(&mut self, x: i32, y: i32, block: BlockId) {
    let atlas = self.atlas;
    let tiles = [
      self.face_tile(block, Direction::Up),
      self.face_tile(block, Direction::North),
      self.face_tile(block, Direction::East),
    ];
    for tile in tiles {
      self.note_tile(tile);
    }
    let shades = [SHADE_TOP, SHADE_LEFT, SHADE_RIGHT];
    let mut boxes = block_boxes(self.content, block).to_vec();
    boxes.sort_by(|a, b| icon_depth(a).total_cmp(&icon_depth(b)));
    let scale = f64::from(self.gui_scale);
    let coarse = self.gui_scale == 1;
    self.icon(x, y, |px, py| {
      let cx = (f64::from(px) + 0.5) / scale;
      let cy = (f64::from(py) + 0.5) / scale;
      for b in boxes.iter().rev() {
        let Some((face, u, v)) = icon_face(b, cx, cy) else {
          continue;
        };
        let tile = tiles[face];
        let texel = if coarse {
          let at = |c: f64| ((c.clamp(0.0, 1.0) * 16.0) as u32).min(15);
          atlas.half_texel(tile, at(u), at(v))
        } else {
          atlas.sample(tile, u as f32, v as f32)
        };
        if texel >> 24 == 0 {
          continue;
        }
        let colour = Rgb::from_hex(texel & 0x00FF_FFFF);
        let colour = colour.scale(shades[face]);
        let colour = if atlas.is_tinted(tile) {
          multiply(colour, Rgb::from_hex(GRASS_ICON_TINT))
        } else {
          colour
        };
        return 0xFF_00_00_00 | colour.to_u32();
      }
      0
    });
  }

  /// Paints an icon of 16 by 16 units at (`x`, `y`) pixel by pixel: the
  /// pixel (`px`, `py`) of the icon, which is 16 times the scale wide, is
  /// blended as `argb_at(px, py)` (R556). When the item is enchanted, each
  /// is marked for the shimmer as strongly as it covers (R590): at scale 1
  /// most texels of a thin item, as a bow, are averages with a clear one
  /// (`icon_texel`).
  fn icon<F>(&mut self, x: i32, y: i32, argb_at: F)
  where
    F: Fn(u32, u32) -> u32,
  {
    self.square((x, y, ICON_SIDE), argb_at);
  }

  /// Paints a square, given as its left, its top and its side in units,
  /// pixel by pixel as `icon` does (R597).
  fn square<F>(&mut self, (x, y, side): (i32, i32, i32), argb_at: F)
  where
    F: Fn(u32, u32) -> u32,
  {
    self.oblong((x, y, side, side), argb_at);
  }

  /// Paints a rectangle, given as its left, its top, its width and its
  /// height in units, pixel by pixel as `icon` does (R652).
  fn oblong<F>(&mut self, (x, y, w, h): (i32, i32, i32, i32), argb_at: F)
  where
    F: Fn(u32, u32) -> u32,
  {
    let scale = self.gui_scale as i32;
    let (wide, high) =
      (self.overlay.width() as i32, self.overlay.height() as i32);
    for py in 0..h * scale {
      for px in 0..w * scale {
        let (sx, sy) = (x * scale + px, y * scale + py);
        if !(0..wide).contains(&sx) || !(0..high).contains(&sy) {
          continue;
        }
        let argb = argb_at(px as u32, py as u32);
        let alpha = (argb >> 24) as u8;
        if alpha == 0 {
          continue;
        }
        let at = sy as usize * wide as usize + sx as usize;
        self.overlay.blend(at, argb);
        if self.shimmers {
          let (column, row) = (sx as u32, sy as u32);
          self.overlay.mark(column, row, self.gui_scale, alpha);
        }
      }
    }
  }

  /// The texel of `tile` at pixel (`px`, `py`) of an icon. At scale 1 an
  /// icon has half the pixels of a tile on each side, so it takes the
  /// averaged texels (R556).
  fn icon_texel(
    atlas: &TextureAtlas,
    scale: u32,
    tile: TextureId,
    (px, py): (u32, u32),
  ) -> u32 {
    if scale == 1 {
      return atlas.half_texel(tile, px, py);
    }
    let side = (ICON_SIDE as u32 * scale) as f32;
    let (u, v) = (px as f32 + 0.5, py as f32 + 0.5);
    atlas.sample(tile, u / side, v / side)
  }

  /// The texture of one face of a block, with no biome tint applied.
  fn face_tile(&self, block: BlockId, face: Direction) -> TextureId {
    // An icon shows the front of a block that faces the viewer (R200).
    let front = Front {
      direction: Direction::North,
      lit: false,
    };
    TextureId::for_oriented(block, face, None, Some(front))
  }

  /// Draws the sprite on atlas tile `tile` as an icon, leaving its holes
  /// (texels with alpha 0) as they are.
  fn icon_sprite(&mut self, x: i32, y: i32, tile: TextureId) {
    self.note_tile(tile);
    let (atlas, scale) = (self.atlas, self.gui_scale);
    self.icon(x, y, |px, py| {
      Self::icon_texel(atlas, scale, tile, (px, py))
    });
  }

  /// A sprite from `tile` with each colour channel multiplied by the
  /// same channel of `color`, as an icon (R547).
  fn icon_sprite_tinted(
    &mut self,
    x: i32,
    y: i32,
    tile: TextureId,
    color: Rgb,
  ) {
    self.note_tile(tile);
    let (atlas, scale) = (self.atlas, self.gui_scale);
    self.icon(x, y, |px, py| {
      let texel = Self::icon_texel(atlas, scale, tile, (px, py));
      if texel >> 24 == 0 {
        0
      } else {
        tint_texel(texel, color)
      }
    });
  }

  /// A flat disc of `hue` with a darker rim in a 16 by 16 icon.
  fn icon_disc(&mut self, x: i32, y: i32, hue: Rgb) {
    let scale = self.gui_scale;
    self.icon(x, y, |px, py| {
      disc_texel((px / scale) as i32, (py / scale) as i32, hue)
    });
  }
}

/// Whether a highlight picture that lies centred over a slot would hide the
/// item in it: half of the texels over the icon or more are opaque (APPROX,
/// our own bound, R589).
fn hides_item(image: &PackImage) -> bool {
  let side = ICON_SIDE as u32;
  let (wide, high) = (image.width().min(side), image.height().min(side));
  let left = (image.width() - wide) / 2;
  let top = (image.height() - high) / 2;
  let opaque = (0..high)
    .flat_map(|y| (0..wide).map(move |x| (x, y)))
    .filter(|&(x, y)| image.texel(left + x, top + y) >> 24 == 0xFF)
    .count();
  2 * opaque >= (side * side) as usize
}

/// The texel at (`x`, `y`) of the flat disc of `hue` that stands for an
/// item without a picture, as 0xAARRGGBB: `ICON_SIDE` texels square, clear
/// outside the disc and darker at its rim (own art, R21).
pub(crate) fn disc_texel(x: i32, y: i32, hue: Rgb) -> u32 {
  let dx = f64::from(x) + 0.5 - 8.0;
  let dy = f64::from(y) + 0.5 - 8.0;
  let d = dx.hypot(dy);
  if d > FLAT_RADIUS {
    return 0;
  }
  let colour = if d > FLAT_FILL_RADIUS {
    hue.scale(RIM_SHADE)
  } else {
    hue
  };
  0xFF_00_00_00 | colour.to_u32()
}

/// The pixel width of `text` at `scale`, in canvas units.
pub(crate) fn text_span(text: &str, scale: u32) -> i32 {
  text_width(text) * scale as i32
}

/// `text`, or as much of its beginning as leaves room for `DOTS` after it
/// in `room` canvas units (R606).
fn cut_to(text: &str, room: i32) -> String {
  if text_span(text, 1) <= room {
    return text.to_string();
  }
  let kept = (room - text_span(DOTS, 1)).max(0) / GLYPH_ADVANCE;
  let start: String = text.chars().take(kept as usize).collect();
  format!("{}{DOTS}", start.trim_end())
}

/// The colour of a durability bar at `left` of its full length.
fn durability_colour(left: f32) -> u32 {
  let green = (510.0 * left).min(255.0) as u32;
  let red = (510.0 * (1.0 - left)).min(255.0) as u32;
  0xFF_00_00_00 | (red << 16) | (green << 8)
}

/// The rows of an icon that the veil of a cooldown covers when the part
/// `share` of it, 0 to 1, is left: at least one until it is over (R650).
pub(crate) fn veil_rows(share: f32) -> i32 {
  (share.clamp(0.0, 1.0) * ICON_SIDE as f32).ceil() as i32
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

/// `colour` with each channel multiplied by the same channel of `tint`,
/// as a fraction of a full byte.
fn multiply(colour: Rgb, tint: Rgb) -> Rgb {
  let mul =
    |c: u8, t: u8| -> u8 { ((u16::from(c) * u16::from(t)) / 255) as u8 };
  Rgb {
    r: mul(colour.r, tint.r),
    g: mul(colour.g, tint.g),
    b: mul(colour.b, tint.b),
  }
}

/// The depth of a box in an icon: the dot of its centre with (1, 1, -1),
/// the way the icon's viewer looks. Larger is nearer the viewer (R183).
fn icon_depth(b: &Aabb) -> f64 {
  let c = (b.min + b.max) * 0.5;
  c.x + c.y - c.z
}

/// Whether `v` lies in the span from `lo` up to, not including, `hi`.
fn within(v: f64, lo: f64, hi: f64) -> bool {
  v >= lo && v < hi
}

/// The face of box `b` that the icon pixel centred on (`cx`, `cy`) shows,
/// with its texture coordinates, or `None` when the box misses the pixel.
///
/// The icon projects a point (x, y, z) of a block cell to the pixel
/// (8 (x + z), 12 + 4 x - 4 z - 8 y), so the viewer looks along
/// (1, 1, -1) and sees the north face (z low), the east face (x high),
/// and the top (R148). The face is 0 for the top, 1 for north, and 2 for
/// east. The north and east faces take the mesher's coordinates, x and
/// 1 minus y, or z and 1 minus y (R183). The top keeps the diamond
/// mapping of the cube icon (R148), so a whole cell draws as before.
fn icon_face(b: &Aabb, cx: f64, cy: f64) -> Option<(usize, f64, f64)> {
  let (lo, hi) = (b.min, b.max);
  // The north face lies at z = lo.z, where cx / 8 = x + z.
  let x = cx / 8.0 - lo.z;
  let y = (12.0 + 4.0 * x - 4.0 * lo.z - cy) / 8.0;
  if within(x, lo.x, hi.x) && within(y, lo.y, hi.y) {
    return Some((1, x, 1.0 - y));
  }
  // The east face lies at x = hi.x.
  let z = cx / 8.0 - hi.x;
  let y = (12.0 + 4.0 * hi.x - 4.0 * z - cy) / 8.0;
  if within(z, lo.z, hi.z) && within(y, lo.y, hi.y) {
    return Some((2, z, 1.0 - y));
  }
  // The top lies at y = hi.y, where x + z = cx / 8 and
  // x - z = (cy - 12 + 8 hi.y) / 4.
  let sum = cx / 8.0;
  let diff = (cy - 12.0 + 8.0 * hi.y) / 4.0;
  let x = (sum + diff) / 2.0;
  let z = (sum - diff) / 2.0;
  if within(x, lo.x, hi.x) && within(z, lo.z, hi.z) {
    return Some((0, (x + z) / 2.0, 0.5 + (x - z) / 2.0));
  }
  None
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_atlas::TILE_SIDE;
  use haiku_content::{BlockKind, RockKind, WoodType};
  use haiku_core::Vec3;
  use haiku_items::ItemStack;
  use haiku_player::GameMode;

  /// The alpha byte of an opaque texel of the overlay, 0xAARRGGBB.
  const OPAQUE: u32 = 0xFF_00_00_00;

  /// The texels of `overlay` as 0xAARRGGBB, row by row from the top.
  fn texels(overlay: &Overlay) -> Vec<u32> {
    let count = overlay.width() as usize * overlay.height() as usize;
    (0..count).map(|index| overlay.texel(index)).collect()
  }

  /// The texels that `paint` leaves in an empty overlay of `size` (width,
  /// height) pixels, through a painter at `gui_scale` that draws the
  /// tiles of `atlas`. A painted texel is opaque unless its colour had an
  /// alpha, and a texel that was not painted is 0.
  fn painted_with<F>(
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
    texels(&overlay)
  }

  /// As `painted_with`, with the built-in texture sheet.
  fn painted<F>(size: (u32, u32), gui_scale: u32, paint: F) -> Vec<u32>
  where
    F: FnOnce(&mut GuiPainter<'_>),
  {
    let atlas = TextureAtlas::build(Content::get());
    painted_with(&atlas, size, gui_scale, paint)
  }

  #[test]
  fn block_icons_show_the_block_textures_not_one_colour() {
    let content = Content::get();
    let stone = ItemStack::of(
      ItemKind::Block(BlockKind::Rock(RockKind::Stone)),
      1,
      content,
    );
    let icon = painted((16, 16), 1, |painter| painter.item(0, 0, &stone));
    let mut colours: Vec<u32> =
      icon.iter().copied().filter(|&c| c != 0).collect();
    colours.sort_unstable();
    colours.dedup();
    assert!(
      colours.len() >= 8,
      "a stone icon has {} colours, so it is one flat colour",
      colours.len()
    );
    assert!(
      colours.iter().all(|&c| (c & OPAQUE) == OPAQUE),
      "a texel of the icon is not opaque"
    );
  }

  #[test]
  fn r248_a_shulker_box_icon_is_a_cube_not_a_flat_sprite() {
    let content = Content::get();
    let shulker = ItemStack::of(
      ItemKind::Block(BlockKind::ShulkerBox),
      1,
      content,
    );
    let icon = painted((16, 16), 1, |painter| painter.item(0, 0, &shulker));
    // The cube's hexagon leaves the corner of the icon empty, and its
    // centre is filled. A flat sprite would fill the corner too.
    assert_eq!(icon[0], 0, "the corner is filled, so it is flat");
    assert_ne!(icon[8 * 16 + 8], 0, "the centre is empty");
    assert_eq!(icon[8 * 16 + 8] & OPAQUE, OPAQUE, "the centre is opaque");
  }

  #[test]
  fn r606_a_row_has_its_picture_on_the_left_and_its_lines_beside_it() {
    let atlas = TextureAtlas::build(Content::get());
    let green = 0xFF_00_80_00;
    let picture = PackImage::new(1, 1, vec![green]);
    let long = "W".repeat(60);
    let lines = vec![long.clone(), "b".to_string(), long.clone(), long];
    for (scale, selected) in [(1, false), (1, true), (3, false), (4, true)] {
      let size = (310 * scale, 44 * scale);
      let row = painted_with(&atlas, size, scale, |painter| {
        let (r, place) = ((5, 2, 300, 40), (7, 4, 64, 36));
        painter.list_row(r, place, &picture, &lines, selected);
      });
      let at = |x: u32, y: u32| {
        row[(y * scale * size.0 + x * scale) as usize]
      };
      let edge = if selected { LIST_EDGE_SELECTED } else { LIST_EDGE };
      assert_eq!(at(5, 2) >> 24, edge >> 24, "the line about the row");
      assert_eq!(at(6, 3), PICTURE_EDGE);
      let ground = at(302, 20);
      assert_eq!(ground != 0, selected, "the selected row is lighter");
      for y in 0..44 {
        for x in (0..5).chain(305..310) {
          assert_eq!(at(x, y), 0, "({x}, {y}) is outside the row");
        }
        if (4..40).contains(&y) {
          assert!((7..71).all(|x| at(x, y) == green), "row {y}");
        }
        if (3..41).contains(&y) {
          let beside = (72..76).chain(301..304);
          for x in beside {
            assert_eq!(at(x, y), ground, "a line runs over ({x}, {y})");
          }
        }
      }
      let line_has = |top: u32, colour: Rgb| {
        let wanted = OPAQUE | colour.to_u32();
        (top..top + 7).any(|y| (76..301).any(|x| at(x, y) == wanted))
      };
      assert!(line_has(5, TEXT_WHITE), "the name is white");
      assert!(!line_has(14, TEXT_WHITE) && line_has(14, LIST_GREY));
    }
  }

  #[test]
  fn r606_a_line_that_is_too_long_ends_in_dots() {
    assert_eq!(cut_to("abc", 18), "abc");
    assert_eq!(cut_to("abcdef", 35), "ab...");
    assert_eq!(cut_to("ab cdefg", 36), "ab...", "no space before them");
    assert_eq!(cut_to("", 0), "");
    for room in 18..100 {
      assert!(text_span(&cut_to(&"x".repeat(50), room), 1) <= room);
    }
  }

  /// The icon of `stack` painted for the viewer `view`, as texels.
  fn compass_icon(stack: &ItemStack, view: Option<NeedleView>) -> Vec<u32> {
    let atlas = TextureAtlas::build(Content::get());
    painted_with(&atlas, (TILE_SIDE, TILE_SIDE), 2, |painter| {
      if let Some(view) = view {
        painter.set_needle(view);
      }
      painter.item(0, 0, stack);
    })
  }

  /// The texels of compass picture `frame` of the built-in sheet.
  fn compass_texels_of(frame: usize) -> Vec<u32> {
    let atlas = TextureAtlas::build(Content::get());
    let tile = atlas.compass_tile(frame);
    (0..TILE_SIDE * TILE_SIDE)
      .map(|i| atlas.texel(tile, i % TILE_SIDE, i / TILE_SIDE))
      .collect()
  }

  #[test]
  fn r537_a_compass_icon_shows_the_needle_picture_of_its_reading() {
    use haiku_core::{BlockPos, DimensionId};
    use haiku_items::CompassTarget;
    let content = Content::get();
    let target = CompassTarget {
      door: BlockPos::new(0, 70, 500),
      dimension: DimensionId::Overworld,
    };
    let bound = ItemStack::of(ItemKind::EnderCompass, 1, content)
      .with_compass(target, content);
    let at = |yaw: f32, dimension: DimensionId| {
      NeedleView::new(Vec3::new(0.5, 70.0, 0.5), yaw, Some(dimension), 0.0)
    };
    // Facing the door, the needle is straight ahead: picture 16.
    let ahead = compass_icon(&bound, Some(at(0.0, DimensionId::Overworld)));
    assert_eq!(ahead, compass_texels_of(16));
    // A quarter turn to the left puts the door on the right: picture 24.
    let left = at(90.0, DimensionId::Overworld);
    let turned = compass_icon(&bound, Some(left));
    assert_ne!(turned, ahead);
    // In another dimension the needle spins: picture 0 at time 0.
    let spin = compass_icon(&bound, Some(at(0.0, DimensionId::Nether)));
    assert_ne!(spin, ahead);
    // With no viewer the needle rests straight ahead.
    assert_eq!(compass_icon(&bound, None), ahead);
  }

  #[test]
  fn r537_an_unbound_compass_icon_spins_with_the_game_time() {
    use haiku_core::DimensionId;
    let content = Content::get();
    let unbound = ItemStack::of(ItemKind::EnderCompass, 1, content);
    let at = |time: f64| {
      NeedleView::new(
        Vec3::ZERO,
        0.0,
        Some(DimensionId::Overworld),
        time,
      )
    };
    let first = compass_icon(&unbound, Some(at(3.0)));
    let second = compass_icon(&unbound, Some(at(4.0)));
    let again = compass_icon(&unbound, Some(at(35.0)));
    assert_ne!(first, second, "the needle did not move");
    assert_eq!(first, again, "a turn is 32 ticks");
  }

  #[test]
  fn r537_another_item_icon_is_not_affected_by_the_viewer() {
    use haiku_core::DimensionId;
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let view = NeedleView::new(
      Vec3::ZERO,
      0.0,
      Some(DimensionId::Overworld),
      9.0,
    );
    assert_eq!(compass_icon(&stick, Some(view)), compass_icon(&stick, None));
  }

  #[test]
  fn a_pack_sprite_is_drawn_in_the_item_icon() {
    let content = Content::get();
    let pickaxe = haiku_content::ItemKind::Tool(
      haiku_content::ToolKind::Pickaxe,
      haiku_content::ToolMaterial::Wood,
    );
    let stack = ItemStack::of(pickaxe, 1, content);
    // A blue sprite whose left column is transparent.
    let data: Vec<u8> = (0..256)
      .flat_map(|i| {
        if i % 16 == 0 {
          [0, 0, 0, 0]
        } else {
          [0, 0, 0xFF, 0xFF]
        }
      })
      .collect();
    let png = crate::texture_pack_image::encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &data,
    );
    let files = vec![("wooden_pickaxe.png".to_string(), png)];
    let pack = crate::texture_pack::TexturePack::from_files(
      content,
      Vec::new(),
      files,
    )
    .expect("the sprite loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let icon = painted_with(&atlas, (16, 16), 1, |painter| {
      painter.item(0, 0, &stack);
    });
    let centre = icon[8 * 16 + 8];
    let hole = icon[8 * 16];
    assert_eq!(centre, 0xFF_00_00_FF, "the icon is not the sprite");
    assert_eq!(hole, 0, "the sprite's hole was painted over");
  }

  /// The PNG of a 16 by 16 sprite that is white where `lit` says and clear
  /// elsewhere.
  fn half_sprite(lit: impl Fn(usize) -> bool) -> Vec<u8> {
    let data: Vec<u8> = (0..256)
      .flat_map(|i| {
        if lit(i % 16) {
          [0xFF, 0xFF, 0xFF, 0xFF]
        } else {
          [0, 0, 0, 0]
        }
      })
      .collect();
    crate::texture_pack_image::encode_png(
      16,
      16,
      png::ColorType::Rgba,
      &data,
    )
  }

  #[test]
  fn r547_a_potion_icon_tints_its_liquid_and_leaves_the_glass() {
    use haiku_content::{CustomPotion, ItemKind};
    let content = Content::get();
    // The bottle is the left half, the liquid layer the right half.
    let files = vec![
      ("potion.png".to_string(), half_sprite(|x| x < 8)),
      ("potion_overlay.png".to_string(), half_sprite(|x| x >= 8)),
    ];
    let pack = crate::texture_pack::TexturePack::from_files(
      content,
      Vec::new(),
      files,
    )
    .expect("the sprites load");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let red = haiku_core::Rgb::from_hex(0xFF0000);
    let stack = ItemStack::of(ItemKind::Potion, 1, content)
      .with_custom_potion(
        CustomPotion {
          color: Some(red),
          effects: Vec::new(),
        },
        content,
      );
    let icon = painted_with(&atlas, (16, 16), 1, |painter| {
      painter.item(0, 0, &stack);
    });
    assert_eq!(icon[8 * 16 + 4], 0xFF_FF_FF_FF, "the glass is untinted");
    assert_eq!(icon[8 * 16 + 12], 0xFF_FF_00_00, "the liquid is red");
    // Without a custom colour the liquid takes the colour of the potion.
    let water = ItemStack::of(ItemKind::Potion, 1, content);
    let icon = painted_with(&atlas, (16, 16), 1, |painter| {
      painter.item(0, 0, &water);
    });
    let base = haiku_content::PotionType::BASE_COLOR;
    assert_eq!(icon[8 * 16 + 12] & 0x00FF_FFFF, base.to_u32());
  }

  #[test]
  fn r547_a_potion_without_a_pack_picture_is_a_disc_of_its_colour() {
    use haiku_content::ItemKind;
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stack = ItemStack::of(ItemKind::Potion, 1, content);
    let icon = painted_with(&atlas, (16, 16), 1, |painter| {
      painter.item(0, 0, &stack);
    });
    let base = haiku_content::PotionType::BASE_COLOR;
    assert_eq!(icon[8 * 16 + 8], 0xFF_00_00_00 | base.to_u32());
  }

  #[test]
  fn opaque_source_replaces_the_destination() {
    let out = painted((1, 1), 1, |painter| {
      painter.fill((0, 0, 1, 1), 0xFF_11_22_33);
      painter.fill((0, 0, 1, 1), 0xFF_AA_BB_CC);
    });
    assert_eq!(out, vec![0xFF_AA_BB_CC_u32]);
  }

  #[test]
  fn transparent_source_keeps_the_destination() {
    let out = painted((2, 1), 1, |painter| {
      painter.fill((0, 0, 1, 1), 0xFF_11_22_33);
      painter.fill((0, 0, 2, 1), 0x00_AA_BB_CC);
    });
    assert_eq!(out, vec![0xFF_11_22_33_u32, 0]);
  }

  #[test]
  fn half_alpha_mixes_the_channels() {
    // Over a black texel the channels mix as they did over a black
    // frame. Over an empty texel the colour keeps its alpha, for the
    // world that the overlay is laid over.
    let out = painted((2, 1), 1, |painter| {
      painter.fill((0, 0, 1, 1), 0xFF_00_00_00);
      painter.fill((0, 0, 2, 1), 0x80_FF_FF_FF);
    });
    assert_eq!(out, vec![0xFF_80_80_80_u32, 0x80_80_80_80]);
  }

  #[test]
  fn a_fill_past_the_edge_is_clipped_to_the_overlay() {
    let colour: u32 = 0xFF_12_34_56;
    let out =
      painted((4, 2), 1, |painter| painter.fill((-3, -1, 5, 9), colour));
    assert_eq!(out, vec![colour, colour, 0, 0, colour, colour, 0, 0]);
  }

  /// The texels of a focused text field of 100 by 12 units at (2, 2) on
  /// a canvas of 160 by 16, holding `text` with the caret at `cursor`
  /// and `selection` marked.
  fn field_texels(
    text: &str,
    cursor: usize,
    selection: Option<(usize, usize)>,
  ) -> Vec<u32> {
    painted((160, 16), 1, |painter| {
      painter.text_field((2, 2, 100, 12), text, "", true, cursor, selection);
    })
  }

  /// The columns between the side borders of the field of `field_texels`
  /// whose seven glyph rows, 4 to 10, are all of the caret's white.
  fn caret_columns(out: &[u32]) -> Vec<usize> {
    let white = |x: usize, y: usize| out[y * 160 + x] == TEXT_WHITE_ARGB;
    (3..101_usize)
      .filter(|&x| (4..11_usize).all(|y| white(x, y)))
      .collect()
  }

  /// Whether a texel outside the field of `field_texels` was painted.
  fn painted_outside(out: &[u32]) -> bool {
    (0..16_usize).any(|y| {
      (0..160_usize).any(|x| {
        let inside = (2..102).contains(&x) && (2..14).contains(&y);
        !inside && out[y * 160 + x] != 0
      })
    })
  }

  #[test]
  fn r564_a_text_longer_than_its_field_keeps_the_caret_inside() {
    // 40 dashes need 240 units and the field has 92 for them. A dash
    // lights one glyph row, so no column of the text looks like a caret.
    let text = "-".repeat(40);
    // The caret at the end and the whole text selected. Before R564 the
    // text and its selection ran on to the edge of the canvas, and the
    // caret was drawn past it.
    let out = field_texels(&text, 40, Some((0, 40)));
    assert!(!painted_outside(&out), "the text or its selection runs out");
    // The caret stands after as many characters as there is room for.
    let fit = (1..=40_usize)
      .rev()
      .find(|&n| text_span(&"-".repeat(n), 1) <= 92)
      .expect("one character fits");
    let caret = 6 + text_span(&"-".repeat(fit), 1);
    let caret = usize::try_from(caret).expect("the caret is on the canvas");
    assert_eq!(caret_columns(&out), vec![caret]);
    // The caret at the start: the text is shown from its first character
    // and is cut where the room ends.
    let out = field_texels(&text, 0, None);
    assert!(!painted_outside(&out), "the text runs out of the field");
    assert_eq!(caret_columns(&out), vec![6]);
  }

  #[test]
  fn one_canvas_unit_is_a_square_of_scale_pixels() {
    let mut canvas = (0, 0);
    let out = painted((7, 5), 2, |painter| {
      canvas = painter.canvas();
      painter.fill((1, 0, 1, 1), 0xFF_FF_FF_FF);
    });
    assert_eq!(canvas, (3, 2), "the canvas is the overlay over the scale");
    for y in 0..5_usize {
      for x in 0..7_usize {
        let inside = (2..4).contains(&x) && y < 2;
        assert_eq!(out[y * 7 + x] != 0, inside, "pixel ({x}, {y})");
      }
    }
  }

  #[test]
  fn r694_the_empty_slot_of_the_pearl_has_a_cell_and_a_faint_outline() {
    let content = Content::get();
    let pearl = ItemStack::of(ItemKind::SuperEnderPearl, 1, content);
    let size = (24_u32, 24_u32);
    let shown = |own: bool, stack: Option<&ItemStack>| {
      painted(size, 1, |painter| {
        if own {
          painter.pearl_place(3, 3);
        }
        painter.slot(3, 3, stack, false);
      })
    };
    // Without a pack the cell is that of any slot, and the outline lies in
    // it: once round, and gone when a thing lies there.
    let (plain, empty) = (shown(false, None), shown(true, None));
    let marked = plain.iter().zip(&empty).filter(|(a, b)| a != b).count();
    let units: i32 = PEARL_OUTLINE.iter().map(|(_, _, wide)| wide).sum();
    assert_eq!(marked, units as usize, "no unit is painted twice");
    assert_eq!(shown(false, Some(&pearl)), shown(true, Some(&pearl)));
    for (row, column, wide) in PEARL_OUTLINE {
      assert!((0..ICON_SIDE).contains(&row), "row {row}");
      assert!(column >= 0 && column + wide <= ICON_SIDE, "row {row}");
    }
  }

  #[test]
  fn r694_the_next_slot_is_no_slot_of_the_pearl() {
    let size = (48_u32, 24_u32);
    let twice = painted(size, 1, |painter| {
      painter.pearl_place(3, 3);
      painter.slot(3, 3, None, false);
      painter.slot(24, 3, None, false);
    });
    let place = |x: usize| -> Vec<u32> {
      let row = |y: usize| twice[y * 48 + x..y * 48 + x + 18].to_vec();
      (3..21).flat_map(row).collect()
    };
    assert_ne!(place(3), place(24), "the outline lies in the first alone");
  }

  #[test]
  fn r650_the_veil_of_a_cooldown_shrinks_to_the_bottom_of_the_icon() {
    let rows = [1.0, 0.5, 0.01, 0.0].map(veil_rows);
    assert_eq!(rows, [16, 8, 1, 0]);
    // An empty canvas of one icon: what is painted is the veil alone.
    let veiled = |rows: i32| {
      painted((16, 16), 1, |painter| painter.veil(0, 0, rows))
    };
    let out = veiled(5);
    let (clear, covered) = out.split_at(11 * 16);
    assert!(clear.iter().all(|&t| t == 0), "the upper rows are free");
    assert!(covered.iter().all(|&t| t >> 24 == 0x80), "and half clear");
    assert!(veiled(0).iter().all(|&t| t == 0));
    // In a built-in slot the icon lies one unit in, and so does the veil.
    let slot = painted((18, 18), 1, |painter| painter.slot_veil(0, 0, 1.0));
    assert_eq!(slot.iter().filter(|&&t| t != 0).count(), 16 * 16);
    assert_eq!((slot[0], slot[17 * 18 + 17]), (0, 0));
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

  /// The texels an item icon of block `kind` paints, as the overlay holds
  /// them, row by row.
  fn icon_pixels(kind: BlockKind) -> Vec<u32> {
    let content = Content::get();
    let stack = ItemStack::of(ItemKind::Block(kind), 1, content);
    painted((16, 16), 1, |painter| painter.item(0, 0, &stack))
  }

  #[test]
  fn a_bottom_slab_icon_is_shorter_than_a_block_icon() {
    let block = icon_pixels(BlockKind::Rock(RockKind::Stone));
    let slab = icon_pixels(BlockKind::RockSlab(RockKind::Stone));
    let rows = |pixels: &[u32]| {
      pixels
        .chunks(16)
        .filter(|row| row.iter().any(|&c| c != 0))
        .count()
    };
    assert_eq!(rows(&block), 16, "a block icon fills the icon");
    let (block_rows, slab_rows) = (rows(&block), rows(&slab));
    assert!(
      slab_rows < block_rows,
      "a slab icon is {slab_rows} rows tall, a block's {block_rows}"
    );
  }

  #[test]
  fn a_stairs_icon_has_its_step_and_a_cut_back_corner() {
    let filled =
      |pixels: Vec<u32>| pixels.iter().filter(|&&c| c != 0).count();
    let block = filled(icon_pixels(BlockKind::Rock(RockKind::Stone)));
    let slab = filled(icon_pixels(BlockKind::WoodSlab(WoodType::Oak)));
    let stairs = filled(icon_pixels(BlockKind::WoodStairs(WoodType::Oak)));
    // The step adds pixels to the bottom slab's icon, and the back top
    // corner that the stairs lack leaves the icon short of a full block.
    assert!(
      slab < stairs && stairs < block,
      "slab {slab}, stairs {stairs}, block {block} pixels"
    );
  }

  #[test]
  fn a_picture_twice_the_layout_size_is_sampled_to_its_units() {
    // Four columns, red red blue blue, in both rows (Faithful's HUD is
    // twice the layout's size, R206).
    let (red, blue) = (0xFF_FF_00_00, 0xFF_00_00_FF);
    let row = vec![red, red, blue, blue];
    let image = PackImage::new(4, 2, [row.clone(), row].concat());
    let out =
      painted((4, 2), 1, |painter| painter.blit_fit(0, 0, &image, 2, 1));
    assert_eq!(out[0], 0xFF_FF_00_00);
    assert_eq!(out[1], 0xFF_00_00_FF);
    assert_eq!(out[2], 0);
  }

  #[test]
  fn a_fitted_bar_fills_only_the_first_columns() {
    let image = PackImage::new(2, 1, vec![0xFF_FF_00_00, 0xFF_00_00_FF]);
    let out = painted((4, 1), 1, |painter| {
      painter.blit_fit_columns(0, 0, &image, 4, 1, 2);
    });
    // Four units from two texels: the first two units read red, and the
    // columns past the bar's fill stay clear.
    assert_eq!(out[0], 0xFF_FF_00_00);
    assert_eq!(out[1], 0xFF_FF_00_00);
    assert_eq!(out[2], 0);
    assert_eq!(out[3], 0);
  }

  #[test]
  fn a_blitted_picture_lands_at_its_place_and_skips_clear_texels() {
    let image = PackImage::new(2, 1, vec![0xFF_FF_00_00, 0x00_00_FF_00]);
    let out = painted((8, 8), 1, |painter| painter.blit(3, 4, &image));
    assert_eq!(out[4 * 8 + 3], 0xFF_FF_00_00);
    assert_eq!(out[4 * 8 + 4], 0);
  }

  #[test]
  fn a_tiled_picture_repeats_over_the_whole_canvas() {
    let image = PackImage::new(
      2,
      2,
      vec![0xFF_11_11_11, 0xFF_22_22_22, 0xFF_33_33_33, 0xFF_44_44_44],
    );
    let out = painted((4, 4), 1, |painter| painter.tile(&image));
    for y in 0..4_u32 {
      for x in 0..4_u32 {
        let at = (y * 4 + x) as usize;
        let expected = image.texel(x % 2, y % 2);
        assert_eq!(out[at], expected, "texel ({x}, {y})");
      }
    }
  }

  #[test]
  fn dim_halves_what_was_painted_and_lays_half_black_elsewhere() {
    // The built-in sheet has no in-world menu picture, so the dim is the
    // darkening by half.
    let out = painted((2, 1), 1, |painter| {
      painter.fill((0, 0, 1, 1), 0xFF_40_80_C0);
      painter.dim();
    });
    assert_eq!(out, vec![0xFF_20_40_60_u32, 0x80_00_00_00]);
  }

  #[test]
  fn dim_reaches_the_pixels_past_the_canvas() {
    // At scale 2 the canvas of a 3 by 3 overlay is one unit, 2 by 2
    // pixels. The dim darkens every pixel, as it did on the frame.
    let out = painted((3, 3), 2, |painter| painter.dim());
    assert!(out.iter().all(|&texel| texel == 0x8000_0000), "{out:x?}");
  }

  #[test]
  fn the_panorama_covers_the_overlay_with_the_sky_it_drew() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let sky = SkyRenderer::new(false);
    let models = EntityModel::new(content);
    let mut overlay = Overlay::new(8, 6);
    let mut sky_frame = Framebuffer::new(0, 0);
    {
      let mut painter = GuiPainter::new(
        &mut overlay,
        &mut sky_frame,
        1,
        content,
        &sky,
        &models,
        &atlas,
      );
      painter.fill((0, 0, 8, 6), 0x80_FF_00_00);
      painter.panorama(1.5);
    }
    // The scratch frame took the size of the overlay, and holds the sky
    // that the old painter drew straight into the frame.
    let biome = content.biome(PANORAMA_BIOME);
    let mut direct = Framebuffer::new(8, 6);
    sky.panorama(&mut direct, 1.5, (biome.sky_color, biome.fog_color));
    assert_eq!((sky_frame.width, sky_frame.height), (8, 6));
    assert_eq!(sky_frame.color, direct.color);
    for (index, &colour) in direct.color.iter().enumerate() {
      assert_eq!(overlay.texel(index), OPAQUE | colour, "texel {index}");
    }
  }

  #[test]
  fn the_player_preview_paints_opaque_texels_and_leaves_the_rest() {
    let content = Content::get();
    let player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let out = painted((64, 64), 1, |painter| {
      painter.player_preview((0, 0, 64, 64), &player, 0.0, 0.0);
    });
    let opaque = out.iter().filter(|&&t| (t & OPAQUE) == OPAQUE).count();
    let empty = out.iter().filter(|&&t| t == 0).count();
    assert!(opaque > 0, "the preview painted nothing");
    assert!(empty > 0, "the preview filled its whole rectangle");
    assert_eq!(opaque + empty, out.len(), "a preview texel is translucent");
  }

  #[test]
  fn r590_the_enchanted_armour_of_the_preview_is_marked() {
    use haiku_content::{ArmorMaterial, Enchantment};
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let preview = |player: &Player| {
      let mut texels = Vec::new();
      let marks = marks_of(Vec::new(), (64, 64), 2, |painter| {
        painter.player_preview((0, 0, 32, 32), player, 0.0, 0.0);
        texels = painter.overlay.bytes().to_vec();
      });
      (texels, marks)
    };
    // Armour slot 36 holds the helmet (R161).
    *player.inventory.slot_mut(36) = Some(helmet(ArmorMaterial::Iron));
    let (plain, none) = preview(&player);
    assert!(none.iter().all(|&mark| mark == 0), "a plain helmet");
    let safe = vec![(Enchantment::Protection, 1)];
    let enchanted = helmet(ArmorMaterial::Iron).with_enchants(safe, content);
    *player.inventory.slot_mut(36) = Some(enchanted);
    let (same, marks) = preview(&player);
    assert_eq!(same, plain, "the picture itself does not change");
    // The head is in the upper half, and the texels beside it have none.
    let marked = marks.iter().filter(|&&mark| mark == 255).count();
    assert!(marked > 20, "{marked} texels of the helmet");
    assert!(marks[32 * 64..].iter().all(|&mark| mark == 0), "the legs");
    for (at, &mark) in marks.iter().enumerate() {
      let alpha = plain[4 * at + 3];
      assert!(mark == 0 || alpha == 255, "texel {at} shows no player");
    }
  }

  #[test]
  fn r561_every_registered_item_draws_an_icon() {
    // The Item Selection screen of Creative mode lists every registered
    // item, so it is the first place that draws the icon of each one
    // (R561). Each icon gets its own cell of one sheet here.
    let content = Content::get();
    let defs = content.items.all();
    let side = ICON_SIDE as usize;
    let columns = 32;
    let rows = defs.len().div_ceil(columns);
    let size = (
      u32::try_from(columns * side).expect("the sheet width fits a u32"),
      u32::try_from(rows * side).expect("the sheet height fits a u32"),
    );
    let out = painted(size, 1, |painter| {
      for (index, def) in defs.iter().enumerate() {
        let stack = ItemStack::of(def.kind, 1, content);
        let x = i32::try_from(index % columns * side).expect("in the sheet");
        let y = i32::try_from(index / columns * side).expect("in the sheet");
        painter.item(x, y, &stack);
      }
    });
    let width = columns * side;
    assert_eq!(out.len(), width * rows * side, "one texel a pixel");
    for (index, def) in defs.iter().enumerate() {
      let (left, top) = (index % columns * side, index / columns * side);
      let drawn = (0..side).any(|dy| {
        (0..side).any(|dx| out[(top + dy) * width + left + dx] != 0)
      });
      assert!(drawn, "{} draws no icon", def.name);
    }
  }

  /// The icon of `stack` at 16 by 16 pixels, with a pack of the item
  /// files `files`.
  fn icon_with(
    files: Vec<(String, Vec<u8>)>,
    stack: &ItemStack,
  ) -> Vec<u32> {
    let content = Content::get();
    let pack = crate::texture_pack::TexturePack::from_files(
      content,
      Vec::new(),
      files,
    )
    .expect("the sprites load");
    let atlas = TextureAtlas::with_pack(content, &pack);
    painted_with(&atlas, (16, 16), 1, |painter| {
      painter.item(0, 0, stack);
    })
  }

  /// One helmet of `material`.
  fn helmet(material: haiku_content::ArmorMaterial) -> ItemStack {
    let piece = haiku_content::ArmorPiece::Helmet;
    ItemStack::of(ItemKind::Armor(piece, material), 1, Content::get())
  }

  #[test]
  fn r565_a_leather_icon_takes_its_dye_and_its_stitches_do_not() {
    use haiku_content::ArmorMaterial;
    let content = Content::get();
    // The leather is the left half of the icon, the stitches the right.
    let files = || {
      vec![
        ("leather_helmet.png".to_string(), half_sprite(|x| x < 8)),
        (
          "leather_helmet_overlay.png".to_string(),
          half_sprite(|x| x >= 8),
        ),
      ]
    };
    let undyed = helmet(ArmorMaterial::Leather);
    let icon = icon_with(files(), &undyed);
    assert_eq!(icon[8 * 16 + 4], 0xFF_A0_65_40, "undyed leather is brown");
    assert_eq!(icon[8 * 16 + 12], 0xFF_FF_FF_FF, "the stitches");
    let dye = Rgb::from_hex(0x3C_44_AA);
    let dyed = undyed.with_dyed(dye, content);
    let icon = icon_with(files(), &dyed);
    assert_eq!(icon[8 * 16 + 4], 0xFF_3C_44_AA, "the dye");
    assert_eq!(icon[8 * 16 + 12], 0xFF_FF_FF_FF, "the stitches");
  }

  #[test]
  fn r565_the_icons_of_whole_and_torn_wings_take_the_dye() {
    let content = Content::get();
    // The whole wings are the left half of the icon, the torn the right.
    let files = || {
      vec![
        ("elytra.png".to_string(), half_sprite(|x| x < 8)),
        ("elytra_broken.png".to_string(), half_sprite(|x| x >= 8)),
      ]
    };
    let dye = Rgb::from_hex(0xB0_2E_26);
    let mut wings =
      ItemStack::of(ItemKind::Elytra, 1, content).with_dyed(dye, content);
    let icon = icon_with(files(), &wings);
    assert_eq!((icon[8 * 16 + 4], icon[8 * 16 + 12]), (0xFF_B0_2E_26, 0));
    wings.damage = 431;
    let icon = icon_with(files(), &wings);
    assert_eq!((icon[8 * 16 + 4], icon[8 * 16 + 12]), (0, 0xFF_B0_2E_26));
  }

  #[test]
  fn r565_a_dyed_item_without_a_pack_picture_is_a_disc_of_its_dye() {
    let content = Content::get();
    let dye = Rgb::from_hex(0x5E_7C_16);
    let wings =
      ItemStack::of(ItemKind::Elytra, 1, content).with_dyed(dye, content);
    let icon = icon_with(Vec::new(), &wings);
    assert_eq!(icon[8 * 16 + 8], 0xFF_5E_7C_16);
  }

  /// The strengths of the shimmer over an overlay of `size` pixels that
  /// `paint` paints into, row by row, from a pack of the item files
  /// `files`.
  fn marks_of<F>(
    files: Vec<(String, Vec<u8>)>,
    size: (u32, u32),
    gui_scale: u32,
    paint: F,
  ) -> Vec<u8>
  where
    F: FnOnce(&mut GuiPainter<'_>),
  {
    let content = Content::get();
    let pack = crate::texture_pack::TexturePack::from_files(
      content,
      Vec::new(),
      files,
    )
    .expect("the sprites load");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let sky = SkyRenderer::new(false);
    let models = EntityModel::new(content);
    let mut overlay = Overlay::new(size.0, size.1);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut painter = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      gui_scale,
      content,
      &sky,
      &models,
      &atlas,
    );
    paint(&mut painter);
    match overlay.marks().rows() {
      Some(_) => overlay.marks().strengths(0, size.1).to_vec(),
      None => vec![0; size.0 as usize * size.1 as usize],
    }
  }

  #[test]
  fn r590_the_opaque_texels_of_an_enchanted_icon_are_marked() {
    use haiku_content::{ArmorMaterial, Enchantment};
    let content = Content::get();
    // The helmet is the left half of the icon.
    let files =
      || vec![("iron_helmet.png".to_string(), half_sprite(|x| x < 8))];
    let plain = helmet(ArmorMaterial::Iron);
    let safe =
      vec![(Enchantment::Protection, 1), (Enchantment::Unbreaking, 1)];
    let enchanted = plain.clone().with_enchants(safe, content);
    let marked = |stack: &ItemStack, scale: u32| {
      let side = 20 * scale;
      marks_of(files(), (side, side), scale, |painter| {
        painter.item(2, 2, stack);
      })
    };
    assert!(marked(&plain, 1).iter().all(|&mark| mark == 0));
    for scale in 1..=3_u32 {
      let marks = marked(&enchanted, scale);
      for (index, &mark) in marks.iter().enumerate() {
        let index = u32::try_from(index).expect("a small overlay");
        let (x, y) = (index % (20 * scale), index / (20 * scale));
        let (x, y) = (x / scale, y / scale);
        let inside = (2..10).contains(&x) && (2..18).contains(&y);
        let wanted = if inside { 255 } else { 0 };
        assert_eq!(mark, wanted, "({x}, {y}) at scale {scale}");
      }
    }
    // An item without a picture is a disc, which shimmers as well.
    let disc = marks_of(Vec::new(), (16, 16), 1, |painter| {
      painter.item(0, 0, &enchanted);
    });
    assert_eq!((disc[8 * 16 + 8], disc[0]), (255, 0));
  }

  #[test]
  fn r590_the_edge_of_an_icon_at_scale_1_shimmers_by_its_share() {
    use haiku_content::{ArmorMaterial, Enchantment};
    let content = Content::get();
    // Pictures of 32 texels a side: the leather is the left 17 columns, and
    // the stitches over it are the columns 7 to 10.
    let columns = |lit: std::ops::Range<usize>| {
      let data: Vec<u8> = (0..32 * 32_usize)
        .flat_map(|i| [if lit.contains(&(i % 32)) { 0xFF } else { 0 }; 4])
        .collect();
      let kind = png::ColorType::Rgba;
      crate::texture_pack_image::encode_png(32, 32, kind, &data)
    };
    let files = vec![
      ("leather_helmet.png".to_string(), columns(0..17)),
      ("leather_helmet_overlay.png".to_string(), columns(7..11)),
    ];
    // A dyed piece paints the two pictures one over the other (R565).
    let enchanted = helmet(ArmorMaterial::Leather)
      .with_dyed(Rgb::from_hex(0x3C_44_AA), content)
      .with_enchants(vec![(Enchantment::Protection, 1)], content);
    let marks = marks_of(files, (16, 16), 1, |painter| {
      painter.item(0, 0, &enchanted);
    });
    // Column 8 is half covered. The half covered edges of the stitches, in
    // the columns 3 and 5, lie on leather and are as strong as it is.
    let row = &marks[8 * 16..9 * 16];
    assert_eq!(row[..8], [255; 8]);
    assert_eq!(row[8..], [128, 0, 0, 0, 0, 0, 0, 0]);
  }

  #[test]
  fn r590_a_tooltip_stays_on_the_canvas() {
    let line = |text: &str| (text.to_string(), Rgb::from_hex(0xFF_FF_FF));
    let lines = [line("Sword"), line("Smite V")];
    let (wide, high) = (text_span("Smite V", 1) + 8, 2 * LINE_HEIGHT + 2);
    // The first and the last texel of the edge, as column and row.
    let shown = |x: i32, y: i32, size: (u32, u32)| {
      let texels = painted(size, 1, |painter| painter.tooltip(x, y, &lines));
      let edges: Vec<(i32, i32)> = (0..)
        .zip(&texels)
        .filter(|&(_, &texel)| texel == TOOLTIP_EDGE)
        .map(|(at, _)| (at % size.0 as i32, at / size.0 as i32))
        .collect();
      (edges[0], edges[edges.len() - 1])
    };
    // With room for it, it is where it was asked for.
    let far = (3 + wide - 1, 4 + high - 1);
    assert_eq!(shown(3, 4, (100, 60)), ((3, 4), far));
    // At the lower right corner it is moved so that the edge is seen.
    let near = (100 - wide, 60 - high);
    assert_eq!(shown(90, 55, (100, 60)), (near, (99, 59)));
    assert_eq!(shown(-5, -8, (100, 60)).0, (0, 0));
    // A canvas that is too small shows the start of it.
    assert_eq!(shown(5, 5, (20, 10)).0, (0, 0));
  }

  #[test]
  fn r590_the_shimmer_lies_under_the_bar_the_tooltip_and_the_next_icon() {
    use haiku_content::{ArmorMaterial, Enchantment};
    let content = Content::get();
    let files =
      || vec![("iron_helmet.png".to_string(), half_sprite(|_| true))];
    let plain = helmet(ArmorMaterial::Iron);
    let mut worn = plain
      .clone()
      .with_enchants(vec![(Enchantment::Protection, 1)], content);
    worn.damage = 20;
    let marks = marks_of(files(), (16, 16), 1, |painter| {
      painter.item(0, 0, &worn);
    });
    // The bar covers 13 by 2 texels from (2, 13).
    assert_eq!((marks[12 * 16 + 5], marks[13 * 16 + 5]), (255, 0));
    let covered = marks_of(files(), (16, 16), 1, |painter| {
      painter.item(0, 0, &worn);
      painter.item(0, 0, &plain);
    });
    assert!(covered.iter().all(|&mark| mark == 0), "a plain icon on top");
  }

  #[test]
  fn r566_a_trimmed_icon_has_the_trim_in_the_colour_of_its_material() {
    use haiku_content::{
      ArmorMaterial, ArmorTrim, TrimMaterial, TrimPattern,
    };
    let content = Content::get();
    // The helmet fills the icon and the trim its right half.
    let files = || {
      vec![
        ("iron_helmet.png".to_string(), half_sprite(|_| true)),
        ("helmet_trim.png".to_string(), half_sprite(|x| x >= 8)),
      ]
    };
    let iron = helmet(ArmorMaterial::Iron);
    let icon = icon_with(files(), &iron);
    assert_eq!(icon[8 * 16 + 12], 0xFF_FF_FF_FF, "no trim, no colour");
    for material in TrimMaterial::ALL {
      let trim = ArmorTrim {
        pattern: TrimPattern::Rib,
        material,
      };
      let icon = icon_with(files(), &iron.clone().with_trim(trim, content));
      let tint = crate::trim_look::trim_tint(material, ArmorMaterial::Iron);
      assert_eq!(icon[8 * 16 + 4], 0xFF_FF_FF_FF, "the helmet");
      assert_eq!(icon[8 * 16 + 12], OPAQUE | tint.to_u32(), "{material:?}");
    }
  }

  #[test]
  fn r646_a_span_of_a_picture_lies_where_it_lies_in_the_whole() {
    let inks = [0xFF_10_00_00, 0xFF_20_00_00, 0xFF_30_00_00, 0xFF_40_00_00];
    let image = PackImage::new(4, 1, inks.to_vec());
    let row = |columns: Range<i32>| -> Vec<u32> {
      painted((12, 2), 2, |gui| {
        gui.blit_fit_span((1, 0), &image, (4, 1), columns);
      })[..12]
        .to_vec()
    };
    let [a, b, c, d] = inks;
    assert_eq!(row(0..4), [0, 0, a, a, b, b, c, c, d, d, 0, 0]);
    assert_eq!(row(1..3), [0, 0, 0, 0, b, b, c, c, 0, 0, 0, 0]);
    assert_eq!(row(-3..1), row(0..1), "nothing lies beside the picture");
    assert_eq!(row(2..9), row(2..4));
    assert_eq!(row(4..7), [0; 12], "nor behind it");
    let whole = painted((12, 2), 2, |gui| {
      gui.blit_fit_columns(1, 0, &image, 4, 1, 3);
    });
    assert_eq!(whole[..12], row(0..3), "a bar that fills from its left");
  }
}
