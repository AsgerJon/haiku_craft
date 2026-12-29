//! The target readout of the HUD: what the crosshair is on, centred at
//! the top of the screen (R545).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::gui_painter::{text_span, GuiPainter, LINE_HEIGHT};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The gap from the top edge of the canvas to the first line, in canvas
/// units (own layout, R545).
const TOP_MARGIN: i32 = 2;

/// The background alpha of a line of the readout, as for the classic
/// overlay (own art, R545).
const STRIP_BG: u32 = 0x80_00_00_00;

/// The text colour of the readout, white (own palette, R545).
const WHITE: Rgb = Rgb::from_hex(0xFF_FF_FF);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// The readout is drawn by free functions: it holds no state of its own.

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The top left corner of each line of the readout on a canvas
/// `canvas_w` units wide, for lines `spans` units wide (R545).
///
/// Each line is centred across the canvas, and the lines stack from the
/// top margin, one `LINE_HEIGHT` apart. The margin begins `top` units down
/// the canvas, where the bars of the dragon end (R646).
pub(crate) fn line_origins(
  canvas_w: i32,
  spans: &[i32],
  top: i32,
) -> Vec<(i32, i32)> {
  spans
    .iter()
    .enumerate()
    .map(|(i, span)| {
      let down = top + TOP_MARGIN + i as i32 * LINE_HEIGHT;
      ((canvas_w - span) / 2, down)
    })
    .collect()
}

/// Draws the readout `lines` at the top centre of the canvas, each on a
/// translucent strip (R545), below the first `top` units of it (R646).
pub(crate) fn draw(gui: &mut GuiPainter<'_>, lines: &[String], top: i32) {
  let (cw, _) = gui.canvas();
  let spans: Vec<i32> = lines.iter().map(|l| text_span(l, 1)).collect();
  let origins = line_origins(cw, &spans, top);
  for ((line, span), (x, y)) in lines.iter().zip(spans).zip(origins) {
    gui.fill((x - 1, y - 1, span + 2, LINE_HEIGHT), STRIP_BG);
    gui.text(x, y, line, WHITE, true, 1);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::Content;

  use crate::entity_model::EntityModel;
  use crate::framebuffer::Framebuffer;
  use crate::overlay::Overlay;
  use crate::sky_renderer::SkyRenderer;
  use crate::texture_atlas::TextureAtlas;

  /// The painted texels of an overlay of `size` pixels after the readout
  /// of `lines` is drawn at `gui_scale` under `top` units of the canvas, as
  /// (column, row) pairs.
  fn painted_cells(
    size: (u32, u32),
    gui_scale: u32,
    lines: &[String],
    top: i32,
  ) -> Vec<(u32, u32)> {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let sky = SkyRenderer::new(false);
    let models = EntityModel::new(content);
    let mut overlay = Overlay::new(size.0, size.1);
    let mut sky_frame = Framebuffer::new(0, 0);
    {
      let mut gui = GuiPainter::new(
        &mut overlay,
        &mut sky_frame,
        gui_scale,
        content,
        &sky,
        &models,
        &atlas,
      );
      draw(&mut gui, lines, top);
    }
    let mut cells = Vec::new();
    for row in 0..size.1 {
      for col in 0..size.0 {
        if overlay.texel((row * size.0 + col) as usize) != 0 {
          cells.push((col, row));
        }
      }
    }
    cells
  }

  #[test]
  fn r545_a_line_is_centred_across_the_canvas() {
    assert_eq!(line_origins(320, &[60], 0), [(130, TOP_MARGIN)]);
    assert_eq!(line_origins(427, &[61], 0), [(183, TOP_MARGIN)]);
  }

  #[test]
  fn r545_lines_stack_from_the_top_margin() {
    let origins = line_origins(320, &[30, 60, 90], 0);
    let ys: Vec<i32> = origins.iter().map(|o| o.1).collect();
    assert_eq!(
      ys,
      [TOP_MARGIN, TOP_MARGIN + LINE_HEIGHT, TOP_MARGIN + 2 * LINE_HEIGHT]
    );
    let xs: Vec<i32> = origins.iter().map(|o| o.0).collect();
    assert_eq!(xs, [145, 130, 115]);
  }

  #[test]
  fn r545_the_readout_is_centred_at_two_sizes_and_gui_scales() {
    let lines = vec!["Stone".to_string(), "12 64 -3".to_string()];
    for (size, scale) in [((1280, 720), 2), ((1920, 1080), 4)] {
      let cells = painted_cells(size, scale, &lines, 0);
      assert!(!cells.is_empty(), "{size:?} paints nothing");
      let left = cells.iter().map(|c| c.0).min().expect("cells");
      let right = cells.iter().map(|c| c.0).max().expect("cells");
      let top = cells.iter().map(|c| c.1).min().expect("cells");
      // The widest strip is the second line: the painted span is
      // centred on the canvas to within one canvas unit.
      let middle = (left + right + 1).div_ceil(2);
      let off = middle.abs_diff(size.0 / 2);
      assert!(off <= scale, "{size:?} is {off} px off centre");
      // The first strip starts one unit above the first line, which
      // lies at the top margin.
      assert_eq!(top, (TOP_MARGIN as u32 - 1) * scale, "{size:?}");
    }
  }

  #[test]
  fn r545_no_lines_paint_nothing() {
    assert!(painted_cells((640, 480), 2, &[], 0).is_empty());
  }

  #[test]
  fn r646_the_readout_moves_down_as_a_whole() {
    let lines = vec!["Stone".to_string(), "12 64 -3".to_string()];
    let size = (1280, 720);
    let free = painted_cells(size, 2, &lines, 0);
    let moved: Vec<(u32, u32)> =
      free.iter().map(|&(x, y)| (x, y + 2 * 21)).collect();
    assert_eq!(painted_cells(size, 2, &lines, 21), moved);
  }
}
