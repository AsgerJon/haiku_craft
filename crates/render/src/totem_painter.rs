//! TotemPainter: the pictures of a totem's pop, and how they are laid into
//! the overlay (R580).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::ops::Range;

use haiku_content::{Content, ItemKind};
use haiku_player::{TotemAnimation, TotemFrames, TotemPose, TotemView};

use crate::gui_painter::{disc_texel, name_hue, ICON_SIDE};
use crate::overlay::Overlay;
use crate::pack_image::PackImage;
use crate::texture_atlas::{TextureAtlas, TILE_SIDE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The opacity of a picture that hides what is under it, in the steps
/// that `lay` counts in.
const WHOLE: f32 = 256.0;

/// The three colour bytes of 0xAARRGGBB.
const COLOUR: u32 = 0x00FF_FFFF;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The pictures of a totem's pop: that of the item itself, for the game's
/// own animation, and those of the animations of the resource packs.
///
/// They are flat pictures of any size, held as they were read and not in
/// the texture sheet. They are laid into the `Overlay`, which both ways of
/// drawing lay over the world: the processor by `Overlay::lay_over`, and
/// the GPU by its composite pass. So a pop looks the same in both.
#[derive(Debug)]
pub(crate) struct TotemPainter {
  /// The picture of the item, as the inventory shows it.
  item: PackImage,
  /// The pictures of each animation of the packs, by its name.
  films: HashMap<String, Vec<PackImage>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TotemPainter {
  /// The painter with the picture of the item in `atlas`, and with no
  /// animation of a pack yet. Without a pack that has the picture, the
  /// item is the flat disc that the inventory shows for it.
  pub(crate) fn new(
    content: &Content,
    atlas: &TextureAtlas,
  ) -> TotemPainter {
    let id = content.items.id(ItemKind::TotemOfUndying);
    let item = match atlas.item_tile(id) {
      Some(tile) => square(TILE_SIDE, |x, y| atlas.texel(tile, x, y)),
      None => {
        let hue = name_hue(content.items.def(id).name);
        let texel = |x: u32, y: u32| disc_texel(x as i32, y as i32, hue);
        square(ICON_SIDE as u32, texel)
      }
    };
    TotemPainter {
      item,
      films: HashMap::new(),
    }
  }

  /// Takes the pictures of the animations of the packs, in place of those
  /// it had.
  pub(crate) fn set_films(
    &mut self,
    films: HashMap<String, Vec<PackImage>>,
  ) {
    self.films = films;
  }

  /// Lays the picture of `view` into `overlay`, over what it holds.
  /// `pixel` is how many pixels of the overlay one pixel of the window is.
  ///
  /// # Panics
  ///
  /// When the animation has no pictures here: the films and the library
  /// of the game must be those of one `TotemPacks`.
  pub(crate) fn paint(
    &self,
    overlay: &mut Overlay,
    view: &TotemView<'_>,
    pixel: f32,
  ) {
    let film = self.film(view.animation);
    let picture = &film[view.frame(film.len())];
    let aspect = view.animation.aspect(film[0].width(), film[0].height());
    let screen = (overlay.width() as f32, overlay.height() as f32);
    lay(overlay, picture, &view.pose(screen, pixel, aspect));
  }

  /// The pictures of `animation`, in the order in which they show.
  ///
  /// # Panics
  ///
  /// As for `paint`.
  fn film(&self, animation: &TotemAnimation) -> &[PackImage] {
    if animation.frames == TotemFrames::Item {
      return std::slice::from_ref(&self.item);
    }
    self
      .films
      .get(&animation.name)
      .expect("the films are those of the library that plays")
  }
}

/// Lays `picture` into `overlay` as `pose` has it. A part outside the
/// overlay is cut off.
///
/// APPROX: each pixel takes the texel under its centre, as every other
/// picture of the game does, so a large picture shows its texels and a
/// turned one has steps at its edges.
fn lay(overlay: &mut Overlay, picture: &PackImage, pose: &TotemPose) {
  let corners = pose.corners();
  let columns = covered(corners.map(|(x, _)| x), overlay.width());
  let rows = covered(corners.map(|(_, y)| y), overlay.height());
  let (wide, high) = (picture.width(), picture.height());
  let opacity = (pose.alpha.clamp(0.0, 1.0) * WHOLE).round() as u32;
  let place = pose.finder();
  for y in rows {
    let row = y as usize * overlay.width() as usize;
    for x in columns.clone() {
      let Some((u, v)) = place(x as f32 + 0.5, y as f32 + 0.5) else {
        continue;
      };
      let tx = ((u * wide as f32) as u32).min(wide - 1);
      let ty = ((v * high as f32) as u32).min(high - 1);
      let texel = picture.texel(tx, ty);
      let cover = ((texel >> 24) * opacity) >> 8;
      if cover > 0 {
        let colour = (cover << 24) | (texel & COLOUR);
        overlay.blend(row + x as usize, colour);
      }
    }
  }
}

/// The pixels of an axis of `side` pixels that a shape with its corners at
/// `at` may touch.
fn covered(at: [f32; 4], side: u32) -> Range<u32> {
  let first = at.into_iter().fold(f32::INFINITY, f32::min);
  let last = at.into_iter().fold(f32::NEG_INFINITY, f32::max);
  let end = side as f32;
  let from = first.floor().clamp(0.0, end) as u32;
  let to = last.ceil().clamp(0.0, end) as u32;
  from..to
}

/// The picture of `side` by `side` texels that `texel` gives by column and
/// row.
fn square(side: u32, texel: impl Fn(u32, u32) -> u32) -> PackImage {
  let texels = (0..side * side)
    .map(|at| texel(at % side, at / side))
    .collect();
  PackImage::new(side, side, texels)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gpu_error::GpuError;
  use crate::render_settings::RenderSettings;
  use crate::renderer::Renderer;
  use crate::resource_pack_stack::ResourcePackStack;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;
  use crate::texture_pack_source::ITEM_FOLDER;
  use haiku_core::Rgb;
  use haiku_player::{PackId, TotemKeyframe, TotemMotion};

  /// An opaque red.
  const RED: u32 = 0xFF_FF_00_00;

  /// An opaque green.
  const GREEN: u32 = 0xFF_00_FF_00;

  /// An opaque blue.
  const BLUE: u32 = 0xFF_00_00_FF;

  /// An opaque white.
  const WHITE: u32 = 0xFF_FF_FF_FF;

  /// The colour behind the frames below.
  const BACK: Rgb = Rgb::from_hex(0x10_20_30);

  /// A picture 4 wide and 2 high about the middle of 8 by 4 pixels.
  fn pose() -> TotemPose {
    TotemPose {
      x: 4.0,
      y: 2.0,
      width: 4.0,
      height: 2.0,
      rotation: 0.0,
      mirrored: false,
      alpha: 1.0,
    }
  }

  /// The texels of 8 by 4 pixels, row by row, after a picture with a red
  /// left and a blue right half was laid into them as `pose` has it.
  fn laid(pose: TotemPose) -> Vec<u32> {
    let picture = PackImage::new(2, 1, vec![RED, BLUE]);
    let mut overlay = Overlay::new(8, 4);
    lay(&mut overlay, &picture, &pose);
    (0..32).map(|at| overlay.texel(at)).collect()
  }

  #[test]
  fn r580_a_picture_covers_its_rectangle_and_nothing_else() {
    let row = [0, 0, RED, RED, BLUE, BLUE, 0, 0];
    let clear = [0; 8];
    assert_eq!(laid(pose()), [clear, row, row, clear].concat());
    let mut mirrored = pose();
    mirrored.mirrored = true;
    let row = [0, 0, BLUE, BLUE, RED, RED, 0, 0];
    assert_eq!(laid(mirrored), [clear, row, row, clear].concat());
  }

  #[test]
  fn r580_a_quarter_turn_to_the_right_puts_the_left_side_on_top() {
    let mut turned = pose();
    turned.rotation = 90.0;
    let red = [0, 0, 0, RED, RED, 0, 0, 0];
    let blue = [0, 0, 0, BLUE, BLUE, 0, 0, 0];
    assert_eq!(laid(turned), [red, red, blue, blue].concat());
  }

  #[test]
  fn r580_the_opacity_scales_that_of_the_texels() {
    let mut faint = pose();
    faint.alpha = 0.5;
    // 255 * 128 / 256 is 127, and the overlay keeps the colour times it.
    assert_eq!(laid(faint)[8 + 2], 0x7F_7F_00_00);
    faint.alpha = 0.0;
    assert_eq!(laid(faint), [0; 32]);
  }

  #[test]
  fn r580_a_picture_past_the_edges_is_cut_off() {
    let mut large = pose();
    large.width = 1000.0;
    large.height = 1000.0;
    let half = [RED, RED, RED, RED, BLUE, BLUE, BLUE, BLUE];
    assert_eq!(laid(large), half.repeat(4), "it fills the screen");
    // The largest size that a file may give, a million screens.
    large.width = 1.0e9;
    large.height = 1.0e9;
    assert!(laid(large).iter().all(|texel| texel >> 24 == 0xFF));
    for (x, y) in [(-1.0e6, 2.0), (4.0, 1.0e6), (1.0e6, -1.0e6)] {
      let mut away = pose();
      away.x = x;
      away.y = y;
      assert_eq!(laid(away), [0; 32], "at {x}, {y}");
    }
    let mut edge = pose();
    edge.x = 0.0;
    let row = [BLUE, BLUE, 0, 0, 0, 0, 0, 0];
    let clear = [0; 8];
    assert_eq!(laid(edge), [clear, row, row, clear].concat());
  }

  /// A renderer of a square window of `side` pixels at `scale`, with an
  /// animation `x` of one white and one green texel.
  fn renderer(side: u32, scale: u32) -> Renderer {
    let settings = RenderSettings {
      render_scale: scale,
      ..RenderSettings::default()
    };
    let mut renderer = Renderer::new(Content::get(), settings, side, side);
    let film = [WHITE, GREEN].map(|texel| PackImage::new(1, 1, vec![texel]));
    let films = HashMap::from([("x".to_string(), film.to_vec())]);
    renderer.set_totem_films(films);
    renderer
  }

  /// The animation `x`, which stands still in the middle, half as high as
  /// the screen.
  fn still() -> TotemAnimation {
    let id = PackId::parse("haiku_craft:textures/x").expect("a folder");
    TotemAnimation::new("x", TotemFrames::Folder(id))
  }

  /// The view of `animation` after `elapsed` ticks.
  fn view(animation: &TotemAnimation, elapsed: f32) -> TotemView<'_> {
    TotemView {
      animation,
      elapsed,
      side: 1.0,
    }
  }

  /// Paints a frame of 8 by 8 pixels: a HUD of three red rows, the pop,
  /// and a screen with a blue square at (5, 5).
  fn paint_all(renderer: &mut Renderer, views: &[TotemView<'_>]) {
    renderer.clear_gui_background(BACK);
    renderer.gui(1).fill((0, 0, 8, 3), RED);
    renderer.draw_totem(views);
    renderer.gui(1).fill((5, 5, 3, 3), BLUE);
    renderer.compose();
  }

  #[test]
  fn r580_a_pop_goes_over_the_hud_and_under_a_screen() {
    let mut renderer = renderer(8, 1);
    let animation = still();
    paint_all(&mut renderer, &[view(&animation, 0.0)]);
    let shown = renderer.framebuffer();
    let at = |x: usize, y: usize| shown.color[y * 8 + x];
    assert_eq!(at(3, 2), WHITE & COLOUR, "over the HUD");
    assert_eq!(at(1, 2), RED & COLOUR, "the HUD beside it");
    assert_eq!(at(2, 4), WHITE & COLOUR, "over the world");
    assert_eq!(at(5, 5), BLUE & COLOUR, "under the screen");
    assert_eq!(at(1, 6), BACK.to_u32());
    // One tick later the second picture shows.
    paint_all(&mut renderer, &[view(&animation, 1.0)]);
    let texel = renderer.framebuffer().color[4 * 8 + 2];
    assert_eq!(texel, GREEN & COLOUR);
  }

  #[test]
  fn r580_a_pop_leaves_nothing_in_the_next_frame() {
    // The HUD may be hidden, so the pop can be all that is painted.
    let mut renderer = renderer(8, 1);
    let animation = still();
    renderer.clear_gui_background(BACK);
    renderer.gui(1).fill((0, 0, 8, 8), RED);
    renderer.compose();
    renderer.clear_gui_background(BACK);
    renderer.draw_totem(&[view(&animation, 0.0)]);
    renderer.compose();
    let color = &renderer.framebuffer().color;
    assert_eq!((color[0], color[4 * 8 + 4]), (BACK.to_u32(), 0xFF_FF_FF));
    renderer.clear_gui_background(BACK);
    renderer.draw_totem(&[]);
    renderer.compose();
    assert_eq!(renderer.framebuffer().color, vec![BACK.to_u32(); 64]);
  }

  #[test]
  fn r586_a_pop_is_painted_away_and_the_paint_is_kept_after_it() {
    use crate::hud_state::HudState;
    let mut renderer = renderer(8, 1);
    let animation = still();
    let hud = HudState::default();
    // The app asks for new paint while a pop shows and once after it.
    let mut frame = |views: &[TotemView<'_>], new_paint: bool| {
      renderer.clear_gui_background(BACK);
      let needed = renderer.paint_needed(None, &hud, 1, new_paint);
      if needed {
        renderer.gui(1).fill((0, 0, 8, 3), RED);
        renderer.draw_totem(views);
      }
      renderer.compose();
      (needed, renderer.framebuffer().color[4 * 8 + 2])
    };
    let first = frame(&[view(&animation, 0.0)], true);
    assert_eq!(first, (true, WHITE & COLOUR));
    let second = frame(&[view(&animation, 1.0)], true);
    assert_eq!(second, (true, GREEN & COLOUR));
    assert_eq!(frame(&[], true), (true, BACK.to_u32()), "it is gone");
    assert_eq!(frame(&[], false), (false, BACK.to_u32()));
  }

  #[test]
  fn r580_a_shift_counts_the_pixels_of_the_window_at_any_scale() {
    // A window of 16 by 16 pixels shows a frame of 8 by 8, so a shift of
    // 4 pixels of the window is one of 2 pixels of the frame.
    let mut renderer = renderer(16, 2);
    let mut animation = still();
    animation.motion = TotemMotion::Keyframes(vec![TotemKeyframe {
      offset_x: 4.0,
      ..TotemKeyframe::FIRST
    }]);
    renderer.clear_gui_background(BACK);
    renderer.draw_totem(&[view(&animation, 0.0)]);
    renderer.compose();
    let row = &renderer.framebuffer().color[4 * 8..5 * 8];
    let (back, white) = (BACK.to_u32(), WHITE & COLOUR);
    let wanted = [back, back, back, back, white, white, white, white];
    assert_eq!(row, wanted);
  }

  #[test]
  #[ignore = "needs a GPU; run with --ignored"]
  fn r580_the_gpu_shows_the_pop_that_the_processor_shows(
  ) -> Result<(), GpuError> {
    let mut by_processor = renderer(8, 1);
    let mut by_gpu = renderer(8, 1);
    by_gpu.use_gpu()?;
    let mut animation = still();
    animation.alpha = 0.6;
    for renderer in [&mut by_processor, &mut by_gpu] {
      paint_all(renderer, &[view(&animation, 0.0)]);
    }
    let wanted = &by_processor.framebuffer().color;
    assert_eq!(&by_gpu.framebuffer().color, wanted);
    Ok(())
  }

  #[test]
  fn r580_the_built_in_pop_shows_the_disc_of_the_item_without_a_pack() {
    let content = Content::get();
    let painter = TotemPainter::new(content, &TextureAtlas::build(content));
    let film = painter.film(&TotemAnimation::built_in()).to_vec();
    assert_eq!(film.len(), 1);
    assert_eq!((film[0].width(), film[0].height()), (16, 16));
    assert_eq!(film[0].texel(0, 0), 0, "clear at the corner");
    assert_eq!(film[0].texel(8, 8) >> 24, 0xFF, "opaque in the middle");
  }

  #[test]
  fn r580_the_built_in_pop_shows_the_item_picture_of_the_pack() {
    let content = Content::get();
    let id = content.items.id(ItemKind::TotemOfUndying);
    let dir = std::env::temp_dir()
      .join(format!("haiku_totem_item_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("clear the pack folder");
    }
    let folder = dir.join(ITEM_FOLDER);
    std::fs::create_dir_all(&folder).expect("make the item folder");
    let data = [0x20, 0x40, 0x60, 0xFF].repeat(32 * 32);
    let bytes = encode_png(32, 32, png::ColorType::Rgba, &data);
    let file = format!("{}.png", content.items.def(id).name);
    std::fs::write(folder.join(file), bytes).expect("write the picture");
    let stack = ResourcePackStack::new(vec![dir.clone()]).expect("a pack");
    let loaded = TexturePack::load(&stack, content);
    std::fs::remove_dir_all(&dir).expect("remove the pack folder");
    let pack = loaded.expect("the pack loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let painter = TotemPainter::new(content, &atlas);
    assert_eq!((painter.item.width(), painter.item.height()), (32, 32));
    assert_eq!(painter.item.texel(5, 9), 0xFF_20_40_60);
  }
}
