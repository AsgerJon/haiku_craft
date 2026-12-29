//! Overlay: the picture of the HUD and the screens of one frame, with
//! alpha, laid over the world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::atomic::{AtomicU64, Ordering};

use haiku_items::ItemStack;

use crate::framebuffer::Framebuffer;
use crate::glint_art::GlintArt;
use crate::glint_marks::GlintMarks;
use crate::glint_scroll::GlintScroll;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of one texel: blue, green, red, alpha.
const TEXEL_BYTES: usize = 4;

/// The largest value of a channel, 255.
const FULL: u32 = 255;

/// The half that rounds a division by `FULL` to the nearest value, 127,
/// as the blend of the painters rounded before the layer existed.
const ROUND: u32 = 127;

/// The alpha byte of an opaque texel, in its place in 0xAARRGGBB.
const OPAQUE: u32 = 0xFF00_0000;

/// The three colour bytes of 0xAARRGGBB.
const COLOUR: u32 = 0x00FF_FFFF;

/// The source of `dim`: black at half alpha, which halves what lies
/// under it.
const DIM_ARGB: u32 = 0x8000_0000;

/// The bits of a texel that stay when each of its four bytes is halved:
/// `dim` shifts the whole texel right by one and keeps these.
const HALVED: u32 = 0x7F7F_7F7F;

/// The stamp that the next emptied layer takes (`Overlay::stamp`).
static NEXT_STAMP: AtomicU64 = AtomicU64::new(0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The picture of the HUD and the screens of one frame (lag stage 27).
///
/// The painters used to draw straight over the world's frame, which
/// forces the world's picture back from the GPU every frame. They now
/// draw into this layer, and the layer is laid over the world once: by
/// `lay_over` on the CPU path, and by the composite pass on the GPU path
/// (`GpuPresent`), of which `lay_over` is the reference.
///
/// A texel holds a colour and an alpha, the colour already multiplied by
/// the alpha (premultiplied), so that laying the layer over the world is
/// `texel + world * (1 - alpha)` in each channel. A cleared layer is
/// empty: every alpha is 0 and the world shows through. The bytes are
/// kept as blue, green, red, alpha, which is the order of a `Bgra8Unorm`
/// texture, so an upload copies nothing first. Read as a little-endian
/// word, a texel is 0xAARRGGBB, the form the painters give colours in.
///
/// Every value is a whole number. A texel that is laid over an opaque
/// texel, and an opaque texel that is laid over the world, show the very
/// values the painters wrote before the layer existed. A translucent
/// colour over the world is rounded twice, once when it is stored and
/// once when it is laid, so it may differ by 1 in a channel, with or
/// without a `dim` under it or over it. Every further translucent colour
/// that is laid over a texel which is not opaque yet is rounded once
/// more, so two such colours may differ by 2 from the old painters.
///
/// A layer may be shown in many frames (R586). It notes what of its
/// picture changes with time alone, which `Renderer::paint_needed` asks
/// for before it shows the layer again. Two layers are equal when their
/// pictures are.
///
/// The shimmer of enchanted items is not in the picture (R590). The layer
/// holds marks where it lies, and the light that moves over them is added
/// after the layer is laid over the world: by `shimmer_over` on the CPU
/// path, and by the composite pass on the GPU path. So the layer is not
/// painted again for it.
#[derive(Clone, Debug)]
pub(crate) struct Overlay {
  /// The width in pixels.
  width: u32,
  /// The height in pixels.
  height: u32,
  /// The texels row by row from the top, four bytes each: blue, green,
  /// red, alpha, the colour premultiplied.
  bytes: Vec<u8>,
  /// The number of this picture, new for every emptied layer.
  stamp: u64,
  /// Whether an icon shows a tile that moves with time.
  moving: bool,
  /// The Ender Compasses in the picture, each with the picture of the
  /// needle that it shows.
  needles: Vec<(ItemStack, usize)>,
  /// Where the shimmer of enchanted items lies over the picture.
  marks: GlintMarks,
  /// The seconds of the frame that shows the layer, which the place of the
  /// shimmer follows.
  seconds: f64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Overlay {
  /// An empty layer of `width` by `height` pixels.
  ///
  /// # Panics
  ///
  /// When `width` or `height` is 0, or the byte count does not fit in
  /// `usize`.
  pub(crate) fn new(width: u32, height: u32) -> Overlay {
    assert!(width > 0 && height > 0, "an overlay needs a non-zero size");
    let len = (width as usize)
      .checked_mul(height as usize)
      .and_then(|texels| texels.checked_mul(TEXEL_BYTES))
      .expect("overlay byte count overflows usize");
    Overlay {
      width,
      height,
      bytes: vec![0; len],
      stamp: next_stamp(),
      moving: false,
      needles: Vec::new(),
      marks: GlintMarks::new(width, height),
      seconds: 0.0,
    }
  }

  /// The width in pixels.
  pub(crate) fn width(&self) -> u32 {
    self.width
  }

  /// The height in pixels.
  pub(crate) fn height(&self) -> u32 {
    self.height
  }

  /// Empties the layer: every texel shows the world. A new picture
  /// starts here, with a stamp of its own.
  pub(crate) fn clear(&mut self) {
    self.bytes.fill(0);
    self.stamp = next_stamp();
    self.moving = false;
    self.needles.clear();
    self.marks.clear();
  }

  /// Sets the moment of the frame that shows the layer, in seconds. It
  /// moves the shimmer and nothing else (R590).
  pub(crate) fn set_seconds(&mut self, seconds: f64) {
    self.seconds = seconds;
  }

  /// Marks the texel at column `x` and row `y` for the shimmer. A painter
  /// with `scale` pixels to a canvas unit has just painted it with a texel
  /// of an enchanted item of the alpha `strength`: the shimmer is as strong
  /// there (`GlintMarks::mark`, R590).
  ///
  /// # Panics
  ///
  /// When the texel is outside the layer.
  pub(crate) fn mark(&mut self, x: u32, y: u32, scale: u32, strength: u8) {
    self.marks.mark(x, y, scale, strength);
  }

  /// Where the shimmer lies over the picture, for the composite pass.
  pub(crate) fn marks(&self) -> &GlintMarks {
    &self.marks
  }

  /// Where the picture of the shimmer lies in this frame, or None when no
  /// texel is marked for it (R590).
  pub(crate) fn scroll(&self) -> Option<GlintScroll> {
    let scale = self.marks.scale();
    self.marks.rows()?;
    Some(GlintScroll::at(self.seconds, scale))
  }

  /// The number of the picture that was started last. No other picture of
  /// the run has it, so a picture that was sent to the GPU with this stamp
  /// need not be sent again. A picture is painted in full before it is
  /// sent (`Renderer::gui`).
  pub(crate) fn stamp(&self) -> u64 {
    self.stamp
  }

  /// Notes that an icon shows a tile that moves with time.
  pub(crate) fn note_moving(&mut self) {
    self.moving = true;
  }

  /// Whether an icon shows a tile that moves with time.
  pub(crate) fn is_moving(&self) -> bool {
    self.moving
  }

  /// Notes that the compass `stack` shows picture `frame` of the needle.
  pub(crate) fn note_needle(&mut self, stack: &ItemStack, frame: usize) {
    self.needles.push((stack.clone(), frame));
  }

  /// The compasses in the picture, each with its picture of the needle.
  pub(crate) fn needles(&self) -> &[(ItemStack, usize)] {
    &self.needles
  }

  /// The texel at `index` (row times width plus column) as 0xAARRGGBB,
  /// the colour premultiplied.
  ///
  /// # Panics
  ///
  /// When `index` is past the layer.
  pub(crate) fn texel(&self, index: usize) -> u32 {
    let (texels, _) = self.bytes.as_chunks::<TEXEL_BYTES>();
    u32::from_le_bytes(texels[index])
  }

  /// Lays the colour `argb` over the texel at `index`. `argb` is
  /// 0xAARRGGBB with a straight (not premultiplied) colour, as the
  /// painters give it.
  ///
  /// An alpha of 255 replaces the texel, and an alpha of 0 leaves it.
  /// Over a texel that is already opaque, the result is the blend the
  /// painters made before the layer existed, value for value.
  ///
  /// # Panics
  ///
  /// When `index` is past the layer.
  pub(crate) fn blend(&mut self, index: usize, argb: u32) {
    let under = self.texel(index);
    self.set(index, over(under, argb));
    self.marks.cover(index, argb >> 24);
  }

  /// Sets the texel at `index` to the opaque colour `rgb` (0x00RRGGBB;
  /// the top byte is ignored).
  ///
  /// # Panics
  ///
  /// When `index` is past the layer.
  pub(crate) fn put(&mut self, index: usize, rgb: u32) {
    self.set(index, OPAQUE | (rgb & COLOUR));
    self.marks.cover(index, FULL);
  }

  /// Halves everything under the layer and in it: black at half alpha
  /// over every texel. Over the world this shows each channel halved,
  /// as the screens darkened the frame before the layer existed, and a
  /// texel that was painted before keeps its alpha and halves its
  /// colour.
  pub(crate) fn dim(&mut self) {
    let (texels, _) = self.bytes.as_chunks_mut::<TEXEL_BYTES>();
    for texel in texels {
      *texel = dimmed(u32::from_le_bytes(*texel)).to_le_bytes();
    }
    self.marks.halve();
  }

  /// The texels as bytes for the GPU: blue, green, red, alpha, row by
  /// row from the top, the colour premultiplied. The composite pass of
  /// the GPU path uploads them as they are.
  pub(crate) fn bytes(&self) -> &[u8] {
    &self.bytes
  }

  /// Lays the layer over `frame`: each colour channel becomes
  /// `texel + world * (255 - alpha) / 255`, rounded to the nearest
  /// value. A pixel under an empty texel is not written, and the depth
  /// of `frame` is left as it is.
  ///
  /// # Panics
  ///
  /// When `frame` does not have the size of the layer.
  pub(crate) fn lay_over(&self, frame: &mut Framebuffer) {
    assert!(
      frame.width == self.width && frame.height == self.height,
      "an overlay of {} by {} does not fit a frame of {} by {}",
      self.width,
      self.height,
      frame.width,
      frame.height
    );
    let (texels, _) = self.bytes.as_chunks::<TEXEL_BYTES>();
    for (world, bytes) in frame.color.iter_mut().zip(texels) {
      let texel = u32::from_le_bytes(*bytes);
      if texel >> 24 != 0 {
        *world = laid(texel, *world);
      }
    }
  }

  /// Adds the light of the shimmer `art` to `frame`, over which the layer
  /// was laid, at the marked texels (R590). To each channel goes
  /// `light * mark / 255`, rounded to the nearest value, up to 255: the
  /// shimmer adds to the colour and covers nothing.
  ///
  /// # Panics
  ///
  /// When `frame` does not have the size of the layer.
  pub(crate) fn shimmer_over(
    &self,
    frame: &mut Framebuffer,
    art: &GlintArt,
  ) {
    assert!(
      frame.width == self.width && frame.height == self.height,
      "the marks of another frame"
    );
    let (Some(scroll), Some((first, end))) =
      (self.scroll(), self.marks.rows())
    else {
      return;
    };
    let wide = self.width as usize;
    let start = first as usize * wide;
    let pixels = frame.color[start..].chunks_exact_mut(wide);
    let marks = self.marks.strengths(first, end).chunks_exact(wide);
    for ((pixels, marks), y) in pixels.zip(marks).zip(first..) {
      for ((pixel, &mark), x) in pixels.iter_mut().zip(marks).zip(0..) {
        if mark > 0 {
          let (column, row) = scroll.texel(x, y);
          *pixel = lit(*pixel, art.light(column, row), u32::from(mark));
        }
      }
    }
  }

  /// Writes `texel` (0xAARRGGBB, premultiplied) at `index`.
  ///
  /// # Panics
  ///
  /// When `index` is past the layer.
  fn set(&mut self, index: usize, texel: u32) {
    let (texels, _) = self.bytes.as_chunks_mut::<TEXEL_BYTES>();
    texels[index] = texel.to_le_bytes();
  }
}

impl PartialEq for Overlay {
  /// Whether both show the same picture at the same size.
  fn eq(&self, other: &Overlay) -> bool {
    let size = |layer: &Overlay| (layer.width, layer.height);
    size(self) == size(other) && self.bytes == other.bytes
  }
}

/// A stamp that no picture of the run has had.
fn next_stamp() -> u64 {
  NEXT_STAMP.fetch_add(1, Ordering::Relaxed)
}

/// The texel that the straight colour `argb` (0xAARRGGBB) gives over the
/// premultiplied texel `under`: the over operator in whole numbers.
///
/// With the source colour `s` and alpha `a`, a stored channel `c` becomes
/// `(s * a + c * (255 - a) + 127) / 255`, and the stored alpha `k`
/// becomes `(255 * a + k * (255 - a) + 127) / 255`. A source channel is
/// at most 255, so a stored channel never passes the stored alpha.
fn over(under: u32, argb: u32) -> u32 {
  let alpha = argb >> 24;
  if alpha == 0 {
    return under;
  }
  if alpha == FULL {
    return argb;
  }
  let keep = FULL - alpha;
  let colour = |shift: u32| -> u32 {
    let source = (argb >> shift) & 0xFF;
    let below = (under >> shift) & 0xFF;
    (source * alpha + below * keep + ROUND) / FULL
  };
  let cover = (FULL * alpha + (under >> 24) * keep + ROUND) / FULL;
  (cover << 24) | (colour(16) << 16) | (colour(8) << 8) | colour(0)
}

/// The premultiplied texel `under` with black at half alpha over it,
/// which is `over(under, DIM_ARGB)` worked out for the whole texel at
/// once: `(127 * c + 127) / 255` is `c >> 1` for every channel value,
/// and the alpha `k` becomes `128 + (k >> 1)`.
fn dimmed(under: u32) -> u32 {
  ((under >> 1) & HALVED) + DIM_ARGB
}

/// The colour (0x00RRGGBB) that the premultiplied `texel` (0xAARRGGBB)
/// shows over the world colour `world`: each channel is
/// `(c * 255 + w * (255 - k) + 127) / 255` for the stored channel `c`,
/// the stored alpha `k` and the world's channel `w`. An empty texel
/// gives `world` as it is.
///
/// A stored channel is at most the stored alpha, so the sum is at most
/// 255 times 255 and the channel fits a byte.
fn laid(texel: u32, world: u32) -> u32 {
  let alpha = texel >> 24;
  if alpha == 0 {
    return world;
  }
  if alpha == FULL {
    return texel & COLOUR;
  }
  let keep = FULL - alpha;
  let channel = |shift: u32| -> u32 {
    let top = (texel >> shift) & 0xFF;
    let below = (world >> shift) & 0xFF;
    debug_assert!(top <= alpha, "texel {texel:08x} is not premultiplied");
    (top * FULL + below * keep + ROUND) / FULL
  };
  (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

/// The colour (0x00RRGGBB) of a pixel of the colour `shown` under the light
/// `light` (0x00RRGGBB) at the strength `mark`, 0 to 255: each channel is
/// `shown + (light * mark + 127) / 255`, and 255 at the most (R590).
fn lit(shown: u32, light: u32, mark: u32) -> u32 {
  let channel = |shift: u32| -> u32 {
    let added = (((light >> shift) & 0xFF) * mark + ROUND) / FULL;
    (((shown >> shift) & 0xFF) + added).min(FULL)
  };
  (channel(16) << 16) | (channel(8) << 8) | channel(0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The blend the painters made straight over the frame before the
  /// layer existed: `src` (0xAARRGGBB, straight) over the opaque `dst`.
  fn old_blend(dst: u32, src: u32) -> u32 {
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

  /// A colour whose three channels all hold `value`.
  fn grey(value: u32) -> u32 {
    (value << 16) | (value << 8) | value
  }

  /// A colour whose three channels hold three different values made
  /// from `value`, so that one pass over `value` tries three pairs.
  fn spread(value: u32, twist: u32) -> u32 {
    (value << 16) | ((255 - value) << 8) | (value ^ twist)
  }

  /// The largest difference between the same channel of two colours.
  fn apart(a: u32, b: u32) -> u32 {
    [16, 8, 0]
      .into_iter()
      .map(|shift| ((a >> shift) & 0xFF).abs_diff((b >> shift) & 0xFF))
      .fold(0, u32::max)
  }

  /// Whether no colour channel of the premultiplied `texel` is above its
  /// alpha.
  fn premultiplied(texel: u32) -> bool {
    let alpha = texel >> 24;
    [16, 8, 0]
      .into_iter()
      .all(|shift| ((texel >> shift) & 0xFF) <= alpha)
  }

  #[test]
  fn a_new_layer_is_empty() {
    let overlay = Overlay::new(4, 3);
    assert_eq!((overlay.width(), overlay.height()), (4, 3));
    assert_eq!(overlay.bytes().len(), 4 * 3 * 4);
    assert!((0..12).all(|i| overlay.texel(i) == 0));
  }

  #[test]
  fn r586_every_emptied_layer_has_a_stamp_of_its_own() {
    let mut overlay = Overlay::new(2, 1);
    let first = overlay.stamp();
    overlay.put(0, 0x11_22_33);
    assert_eq!(overlay.stamp(), first, "it is one picture until emptied");
    overlay.note_moving();
    overlay.clear();
    assert_ne!(overlay.stamp(), first);
    assert!(!overlay.is_moving(), "the notes go with the picture");
    assert_ne!(Overlay::new(2, 1).stamp(), overlay.stamp());
    assert_eq!(Overlay::new(2, 1), overlay, "the picture is the same");
  }

  #[test]
  fn r590_the_shimmer_adds_light_to_the_marked_texels_alone() {
    let art = GlintArt::default();
    let mut overlay = Overlay::new(4, 2);
    let mut frame = Framebuffer::new(4, 2);
    for at in 0..8 {
      overlay.put(at, 0x10_20_30);
    }
    overlay.lay_over(&mut frame);
    overlay.shimmer_over(&mut frame, &art);
    assert!(frame.color.iter().all(|&c| c == 0x10_20_30), "no mark");
    let stamp = overlay.stamp();
    overlay.mark(2, 1, 1, 0xFF);
    let mut seen = Vec::new();
    // Over ten seconds the light at the texel comes and goes, with one
    // picture in the layer all the time.
    for tenth in 0..100 {
      overlay.set_seconds(f64::from(tenth) / 10.0);
      overlay.lay_over(&mut frame);
      overlay.shimmer_over(&mut frame, &art);
      for (at, &colour) in frame.color.iter().enumerate() {
        if at == 6 {
          let at_least = |shift: u32| {
            (colour >> shift) & 0xFF >= (0x10_20_30 >> shift) & 0xFF
          };
          assert!([16, 8, 0].into_iter().all(at_least), "{colour:06x}");
          seen.push(colour);
        } else {
          assert_eq!(colour, 0x10_20_30, "texel {at} has no mark");
        }
      }
    }
    seen.sort_unstable();
    seen.dedup();
    assert!(seen.len() > 10, "the shimmer moves: {} colours", seen.len());
    assert!(seen.iter().all(|&c| c != 0x10_20_30), "it always shows");
    assert_eq!(overlay.stamp(), stamp, "it is one picture");
  }

  #[test]
  fn r590_the_light_stops_at_the_full_value_and_follows_the_mark() {
    assert_eq!(lit(0x10_FF_F0, 0x20_20_20, 255), 0x30_FF_FF);
    assert_eq!(lit(0x10_20_30, 0xFF_FF_FF, 0), 0x10_20_30);
    assert_eq!(lit(0, 0xFF_80_01, 128), 0x80_40_01);
  }

  #[test]
  fn r590_later_paint_covers_the_shimmer_as_it_covers_the_picture() {
    let mut overlay = Overlay::new(4, 1);
    for x in 0..4 {
      overlay.put(x as usize, 0x40_40_40);
      overlay.mark(x, 0, 1, 0xFF);
    }
    overlay.blend(0, 0xFF_00_00_00);
    overlay.blend(1, 0x80_FF_FF_FF);
    overlay.put(2, 0x50_50_50);
    assert_eq!(overlay.marks().strengths(0, 1), [0, 127, 0, 255]);
    overlay.dim();
    assert_eq!(overlay.marks().strengths(0, 1), [0, 63, 0, 127]);
    assert!(overlay.scroll().is_some());
    overlay.clear();
    assert!(overlay.scroll().is_none(), "the marks go with the picture");
  }

  #[test]
  #[should_panic(expected = "non-zero size")]
  fn a_layer_with_no_size_is_refused() {
    Overlay::new(0, 4);
  }

  #[test]
  fn an_opaque_colour_replaces_the_texel() {
    // Over an empty, a translucent, and an opaque texel alike.
    let mut overlay = Overlay::new(3, 1);
    overlay.blend(1, 0x80_10_20_30);
    overlay.put(2, 0x44_55_66);
    for index in 0..3 {
      overlay.blend(index, 0xFF_AA_BB_CC);
      assert_eq!(overlay.texel(index), 0xFF_AA_BB_CC, "texel {index}");
    }
    overlay.put(1, 0x00_12_34_56);
    assert_eq!(overlay.texel(1), 0xFF_12_34_56);
    overlay.put(1, 0x77_65_43_21);
    assert_eq!(overlay.texel(1), 0xFF_65_43_21, "the top byte is ignored");
  }

  #[test]
  fn a_clear_colour_leaves_the_texel() {
    // Over an empty, a translucent, and an opaque texel alike.
    let mut overlay = Overlay::new(3, 1);
    overlay.blend(1, 0x80_10_20_30);
    overlay.put(2, 0x12_34_56);
    let before = overlay.clone();
    for index in 0..3 {
      overlay.blend(index, 0x00_FF_FF_FF);
    }
    assert_eq!(overlay, before);
    assert_eq!(overlay.texel(0), 0);
    assert_eq!(overlay.texel(2), 0xFF_12_34_56);
  }

  #[test]
  fn the_bytes_are_blue_green_red_alpha() {
    let mut overlay = Overlay::new(1, 1);
    overlay.put(0, 0x11_22_33);
    assert_eq!(overlay.bytes(), [0x33_u8, 0x22, 0x11, 0xFF]);
  }

  #[test]
  fn over_an_opaque_texel_the_blend_is_the_old_blend() {
    // Every alpha with every source value, over every fifth stored
    // value, 0 and 255 included. The three channels hold three different
    // pairs of values, so one pass tries them all.
    for alpha in 0..=255_u32 {
      for source in 0..=255_u32 {
        let argb = (alpha << 24) | spread(source, 0xA5);
        for stored in (0..=255_u32).step_by(5) {
          let below = spread(stored, 0x5A);
          let expected = OPAQUE | old_blend(below, argb);
          assert_eq!(
            over(OPAQUE | below, argb),
            expected,
            "{argb:08x} over {below:06x}"
          );
        }
      }
    }
  }

  #[test]
  fn blend_writes_the_over_operator_into_the_texel() {
    let mut overlay = Overlay::new(2, 1);
    overlay.put(0, 0x33_66_99);
    overlay.blend(0, 0x60_80_80_FF);
    let expected = OPAQUE | old_blend(0x33_66_99, 0x60_80_80_FF);
    assert_eq!(overlay.texel(0), expected);
    assert_eq!(overlay.texel(1), 0, "the texel beside it is untouched");
  }

  #[test]
  fn a_translucent_colour_over_an_empty_texel_keeps_its_alpha() {
    let mut overlay = Overlay::new(1, 1);
    overlay.blend(0, 0x80_FF_00_40);
    // Premultiplied: 255 * 128 / 255 = 128, 0, and 64 * 128 / 255 = 32.
    assert_eq!(overlay.texel(0), 0x80_80_00_20);
    for alpha in 0..=255_u32 {
      let texel = over(0, (alpha << 24) | 0x00_FF_80_01);
      assert_eq!(texel >> 24, alpha, "alpha {alpha}");
    }
  }

  #[test]
  fn the_colour_never_passes_the_alpha() {
    // A stored channel is at most the stored alpha, whatever is laid
    // over what. `laid` relies on it to stay inside a byte.
    let steps = || (0..=255_u32).step_by(15);
    for first in steps() {
      for alpha_one in steps() {
        let one = over(0, (alpha_one << 24) | grey(first));
        assert!(premultiplied(one), "{one:08x}");
        for second in steps() {
          for alpha_two in steps() {
            let two = over(one, (alpha_two << 24) | grey(second));
            assert!(premultiplied(two), "{two:08x} over {one:08x}");
            let dim = dimmed(two);
            assert!(premultiplied(dim), "{dim:08x} from {two:08x}");
          }
        }
      }
    }
  }

  #[test]
  fn laying_a_translucent_texel_is_the_old_blend_within_one_level() {
    // One fill over the world: the layer rounds once when it stores the
    // texel and once when it is laid, so a channel may differ by 1.
    // Every alpha, every third source value, and every fifth world
    // value, 0 and 255 included in each.
    let mut differing = 0_u32;
    for alpha in 0..=255_u32 {
      for source in (0..=255_u32).step_by(3) {
        let argb = (alpha << 24) | spread(source, 0xA5);
        let texel = over(0, argb);
        for value in (0..=255_u32).step_by(5) {
          let world = spread(value, 0x5A);
          let shown = laid(texel, world);
          let old = old_blend(world, argb);
          let gap = apart(shown, old);
          assert!(gap <= 1, "{argb:08x} over {world:06x}: {shown:06x}");
          if alpha == 0 || alpha == 255 {
            assert_eq!(shown, old, "{argb:08x} over {world:06x}");
          }
          differing += gap;
        }
      }
    }
    // The bound is met: some translucent texels do differ by 1.
    assert!(differing > 0, "no texel differs, so the bound is not tried");
  }

  #[test]
  fn half_black_over_the_world_is_exactly_half() {
    // The dim, the chat background and the debug strips: one layer of
    // black at half alpha shows the world as the old blend showed it.
    for value in 0..=255_u32 {
      let world = grey(value);
      let shown = laid(over(0, DIM_ARGB), world);
      assert_eq!(shown, grey(value >> 1), "the world at {value}");
      assert_eq!(shown, old_blend(world, DIM_ARGB), "the old blend");
    }
  }

  #[test]
  fn dim_halves_every_channel_as_the_old_dim_did() {
    // The old dim was `c >> 1` per channel, on the world and on what was
    // painted before it.
    for value in 0..=255_u32 {
      let colour = grey(value);
      let mut over_world = Overlay::new(1, 1);
      over_world.dim();
      assert_eq!(over_world.texel(0), DIM_ARGB, "half black is stored");
      let shown = laid(over_world.texel(0), colour);
      assert_eq!(shown, grey(value >> 1), "the world at {value}");
      let mut over_paint = Overlay::new(1, 1);
      over_paint.put(0, colour);
      over_paint.dim();
      let expected = OPAQUE | grey(value >> 1);
      assert_eq!(over_paint.texel(0), expected, "paint at {value}");
    }
  }

  #[test]
  fn dim_is_the_over_operator_with_half_black() {
    // Every stored channel value under every stored alpha.
    for alpha in 0..=255_u32 {
      for value in 0..=255_u32 {
        let under = (alpha << 24) | grey(value);
        assert_eq!(dimmed(under), over(under, DIM_ARGB), "{under:08x}");
      }
    }
  }

  #[test]
  fn a_dim_with_one_translucent_colour_stays_within_one_level() {
    // A highlight over a dim, and a dim over the hotbar: one translucent
    // colour with half black under it or over it. The old painters
    // halved the frame in place and blended straight over it. Every
    // alpha, every third source value, and every fifth world value, 0
    // and 255 included in each.
    let old_dim = |colour: u32| (colour >> 1) & 0x007F_7F7F;
    for alpha in 0..=255_u32 {
      for source in (0..=255_u32).step_by(3) {
        let argb = (alpha << 24) | spread(source, 0xA5);
        let over_dim = over(DIM_ARGB, argb);
        let under_dim = dimmed(over(0, argb));
        for value in (0..=255_u32).step_by(5) {
          let world = spread(value, 0x5A);
          let shown_over = laid(over_dim, world);
          let old_over = old_blend(old_dim(world), argb);
          assert!(
            apart(shown_over, old_over) <= 1,
            "{argb:08x} over a dim over {world:06x}: {shown_over:06x}"
          );
          let shown_under = laid(under_dim, world);
          let old_under = old_dim(old_blend(world, argb));
          assert!(
            apart(shown_under, old_under) <= 1,
            "a dim over {argb:08x} over {world:06x}: {shown_under:06x}"
          );
        }
      }
    }
  }

  #[test]
  fn two_translucent_colours_stay_within_two_levels() {
    // A second translucent colour over a texel that is not opaque yet is
    // rounded once more, so the 1 level of one colour does not hold for
    // two: they stay within 2. Every fifteenth alpha and every
    // seventeenth value of both colours and of the world, 0 and 255
    // included in each.
    let alphas = || (0..=255_u32).step_by(15);
    let values = || (0..=255_u32).step_by(17);
    let mut beyond_one = 0_u32;
    for alpha_one in alphas() {
      for first in values() {
        let one = (alpha_one << 24) | spread(first, 0xA5);
        for alpha_two in alphas() {
          for second in values() {
            let two = (alpha_two << 24) | spread(second, 0x3C);
            let texel = over(over(0, one), two);
            for value in values() {
              let world = spread(value, 0x5A);
              let old = old_blend(old_blend(world, one), two);
              let gap = apart(laid(texel, world), old);
              assert!(gap <= 2, "{two:08x} over {one:08x} over {world:06x}");
              if gap > 1 {
                beyond_one += 1;
              }
            }
          }
        }
      }
    }
    // The limit is real: some pairs of colours do differ by 2.
    assert!(beyond_one > 0, "no pair differs by 2, so the limit is gone");
  }

  #[test]
  fn dim_reaches_every_texel() {
    let mut overlay = Overlay::new(3, 2);
    overlay.put(4, 0x40_80_C0);
    overlay.dim();
    for index in 0..6 {
      let expected = if index == 4 { 0xFF_20_40_60 } else { DIM_ARGB };
      assert_eq!(overlay.texel(index), expected, "texel {index}");
    }
  }

  #[test]
  fn an_empty_layer_leaves_the_world() {
    let overlay = Overlay::new(3, 2);
    let mut frame = Framebuffer::new(3, 2);
    for (i, c) in frame.color.iter_mut().enumerate() {
      *c = 0x10_20_30 + i as u32;
    }
    frame.depth[2] = 0.25;
    let before = frame.clone();
    overlay.lay_over(&mut frame);
    assert_eq!(frame, before);
  }

  #[test]
  fn an_opaque_texel_hides_the_world() {
    let mut overlay = Overlay::new(2, 1);
    overlay.put(1, 0xAB_CD_EF);
    let mut frame = Framebuffer::new(2, 1);
    frame.color[0] = 0x11_11_11;
    frame.color[1] = 0x22_22_22;
    frame.depth[1] = 0.5;
    overlay.lay_over(&mut frame);
    assert_eq!(frame.color, vec![0x11_11_11, 0xAB_CD_EF]);
    assert_eq!(frame.depth[1], 0.5, "the depth is left as it is");
  }

  #[test]
  fn a_translucent_texel_mixes_with_the_world_in_lay_over() {
    let mut overlay = Overlay::new(1, 1);
    overlay.blend(0, 0xA0_10_10_10);
    let mut frame = Framebuffer::new(1, 1);
    frame.color[0] = 0x80_C0_FF;
    overlay.lay_over(&mut frame);
    let old = old_blend(0x80_C0_FF, 0xA0_10_10_10);
    assert!(apart(frame.color[0], old) <= 1, "{:06x}", frame.color[0]);
    assert_eq!(frame.color[0] >> 24, 0, "the frame keeps 0x00RRGGBB");
  }

  #[test]
  fn clear_empties_a_painted_layer() {
    let mut overlay = Overlay::new(2, 2);
    overlay.put(3, 0xFF_FF_FF);
    overlay.blend(0, 0x80_FF_FF_FF);
    overlay.clear();
    assert!((0..4).all(|i| overlay.texel(i) == 0));
    assert_eq!(overlay, Overlay::new(2, 2));
  }

  #[test]
  #[should_panic(expected = "does not fit")]
  fn a_frame_of_another_size_is_refused() {
    Overlay::new(2, 2).lay_over(&mut Framebuffer::new(3, 2));
  }
}
