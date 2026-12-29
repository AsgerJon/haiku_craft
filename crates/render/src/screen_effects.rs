//! ScreenEffects: the full-screen effects of one frame, as tables.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;
use haiku_core::Rgb;
use haiku_player::{BedView, SleepState};

use crate::framebuffer::Framebuffer;
use crate::scene::Scene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The black of the sleep darkening (L6016 step 6).
const BLACK: Rgb = Rgb::from_hex(0x00_00_00);

/// The sleep darkening at its darkest, 0.8 (R62, own tunable).
const SLEEP_DARKEST: f32 = 0.8;

/// The ticks over which the darkening fades after waking (R62, own
/// tunable).
const WAKE_FADE_TICKS: f32 = 20.0;

/// The powder snow freezing tint colour, a pale icy blue (R62, own
/// palette, R21).
const FREEZE_RGB: Rgb = Rgb::from_hex(0xA0_C8_FF);

/// The frozen ticks at which the freezing tint is at its strongest
/// (R62, own tunable).
const FREEZE_FULL_TICKS: f32 = 140.0;

/// The strongest freezing tint, 0.6 (R62, own tunable).
const FREEZE_MAX_ALPHA: f32 = 0.6;

/// The nausea wobble amplitude in pixels of the GUI at amplifier 0 (R62,
/// own tunable; R706).
const NAUSEA_AMPLITUDE_PX: f64 = 6.0;

/// The nausea wobble spatial frequency per row of the GUI (R62, own
/// tunable; R706).
const NAUSEA_FREQUENCY: f64 = 0.05;

/// The nausea wobble speed in radians per second (R62, own tunable).
const NAUSEA_SPEED: f64 = 2.0;

/// The violet of the Nether Portal overlay, 0x00RRGGBB (APPROX, R254).
const PORTAL_RGB: Rgb = Rgb::from_hex(0x8E_3C_FF);

/// The overlay's alpha at full portal time (APPROX, R254). The spec's
/// swirl overlay has alpha at least 0.2 (Spec 12.5.13 (L5625)); this one
/// grows from 0, so that it builds up as the trip nears.
const PORTAL_TINT_MAX: f32 = 0.4;

/// The portal warp in pixels of the GUI at full portal time (APPROX, R254,
/// R706).
const PORTAL_WARP_PX: f64 = 10.0;

/// The portal ripple's spatial frequency, in radians per pixel of the GUI
/// (APPROX, R254, R706).
const RIPPLE_FREQUENCY: f64 = 0.045;

/// The portal ripple's speed in radians per second (APPROX, R254).
const RIPPLE_SPEED: f64 = 3.0;

/// The number of values a colour channel takes.
pub(crate) const CHANNEL_VALUES: usize = 256;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The full-screen effects of one frame: powder snow freezing, sleep
/// darkening, the nausea wobble, the portal ripple and tint, and the veil
/// of a journey (Spec 12.5.13, R62, R254, R603), worked out once as tables
/// (lag stage 27).
///
/// The effects act on the world and the hand, before the HUD is laid
/// over them. A tint turns each colour channel into another value, so
/// every tint of the frame together is one table per channel. A wobble
/// or a ripple moves pixels, so each is a table of shifts per row or per
/// column. The CPU path applies the tables with `apply`, and the GPU
/// path sends the same tables to its composite pass, so both show the
/// same picture.
///
/// The frame is the picture of the world, which may have more pixels than
/// the GUI (`FrameSizes`, R706). The waves keep the size that they have on
/// the screen: they are measured in pixels of the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ScreenEffects {
  /// The value each channel value shows after every tint of the frame:
  /// `tint[v]` holds the red, green, and blue that `v` turns into.
  tint: [[u8; 3]; CHANNEL_VALUES],
  /// The sideways shift of each row by the nausea wobble, in pixels, or
  /// None without nausea.
  wobble: Option<Vec<i32>>,
  /// The portal ripple: the sideways shift of each row and the vertical
  /// shift of each column, in pixels, or None outside a portal.
  ripple: Option<(Vec<i32>, Vec<i32>)>,
  /// The width of the frame the shifts were made for, in pixels.
  width: u32,
  /// The height of the frame the shifts were made for, in pixels.
  height: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScreenEffects {
  /// The effects of the frame of `scene`, for a frame of `size` (width,
  /// height) pixels, of which `grain` lie side by side under one of the GUI
  /// (`FrameSizes::grain`, R706).
  ///
  /// The tints come in this order: freezing, sleep, portal, veil. The
  /// wobble comes before the ripple.
  ///
  /// The veil stands in the place of the tint of the sleep, also where it
  /// is clear: who wakes after a journey is held in the bed as one who is
  /// just waking, and the veil alone says how dark it is for him (R603).
  pub(crate) fn of(
    scene: &Scene<'_>,
    size: (u32, u32),
    grain: f64,
  ) -> ScreenEffects {
    let mut tints: Vec<(Rgb, f32)> = Vec::new();
    let frozen = scene.player.body.frozen_ticks.max(0) as f32;
    if frozen > 0.0 {
      let ratio = (frozen / FREEZE_FULL_TICKS).clamp(0.0, 1.0);
      tints.push((FREEZE_RGB, ratio * FREEZE_MAX_ALPHA));
    }
    let darkness = match scene.player.sleep {
      // R685: his eyes stay open until he has seen what is over him.
      SleepState::Asleep { ticks, .. } => {
        BedView::shut(ticks) * SLEEP_DARKEST
      }
      // It clears from as dark as it was, or one who gets up at once would
      // see it go dark first.
      SleepState::Waking { ticks } => {
        let left = 1.0 - ticks as f32 / WAKE_FADE_TICKS;
        let was = scene.player.shut_at_rise() * SLEEP_DARKEST;
        left.clamp(0.0, 1.0) * was
      }
      SleepState::Awake => 0.0,
    };
    if darkness > 0.0 && scene.veil.is_none() {
      tints.push((BLACK, darkness));
    }
    let nausea =
      scene.player.effects.get(StatusEffect::Nausea).map(|effect| {
        NAUSEA_AMPLITUDE_PX * (f64::from(effect.amplifier) + 1.0)
      });
    // Standing in a portal: the frame ripples and turns violet as the
    // portal time fills, so the trip reads as coming (R254).
    let mut portal = None;
    if scene.portal > 0.0 {
      let progress = scene.portal.clamp(0.0, 1.0);
      portal = Some(f64::from(progress) * PORTAL_WARP_PX);
      tints.push((PORTAL_RGB, PORTAL_TINT_MAX * progress));
    }
    tints.extend(scene.veil);
    let warps = (nausea, portal);
    ScreenEffects::at_grain(&tints, warps, scene.seconds, size, grain)
  }

  /// The effects with no tint and no shift, for a frame of `size`: those
  /// of a frame that draws no world.
  pub(crate) fn none(size: (u32, u32)) -> ScreenEffects {
    ScreenEffects::build(&[], (None, None), 0.0, size)
  }

  /// The effects from their parts: the `tints` in the order they are
  /// laid (colour and amount from 0 to 1), the amplitudes in pixels of
  /// the nausea wobble and of the portal ripple (`warps`, None for an
  /// effect that is off), the time in `seconds`, and the frame `size`,
  /// whose pixels are those of the GUI.
  ///
  /// # Panics
  ///
  /// When a tint amount is outside 0 to 1.
  pub(crate) fn build(
    tints: &[(Rgb, f32)],
    warps: (Option<f64>, Option<f64>),
    seconds: f64,
    size: (u32, u32),
  ) -> ScreenEffects {
    ScreenEffects::at_grain(tints, warps, seconds, size, 1.0)
  }

  /// As `build`, for a frame of which `grain` pixels lie side by side under
  /// one of the GUI, by which the amplitudes are measured: each wave is so
  /// many times as high and as long in the pixels of the frame (R706).
  ///
  /// # Panics
  ///
  /// As for `build`, and when `grain` is less than 1.
  pub(crate) fn at_grain(
    tints: &[(Rgb, f32)],
    warps: (Option<f64>, Option<f64>),
    seconds: f64,
    size: (u32, u32),
    grain: f64,
  ) -> ScreenEffects {
    assert!(grain >= 1.0, "the world is never coarser than the GUI");
    let (width, height) = size;
    let mut tint = [[0_u8; 3]; CHANNEL_VALUES];
    for (value, slot) in tint.iter_mut().enumerate() {
      let grey = value as u8;
      let mut colour = Rgb {
        r: grey,
        g: grey,
        b: grey,
      };
      for &(toward, amount) in tints {
        colour = colour.lerp(toward, amount);
      }
      *slot = [colour.r, colour.g, colour.b];
    }
    let (nausea, portal) = warps;
    let wobble = nausea.map(|amplitude| {
      (0..height)
        .map(|y| {
          let row = f64::from(y) / grain;
          let phase = row * NAUSEA_FREQUENCY + seconds * NAUSEA_SPEED;
          (amplitude * grain * phase.sin()).round() as i32
        })
        .collect()
    });
    let ripple = portal.map(|amplitude| {
      let across = (0..height)
        .map(|y| {
          let row = f64::from(y) / grain;
          let phase = row * RIPPLE_FREQUENCY + seconds * RIPPLE_SPEED;
          (amplitude * grain * phase.sin()).round() as i32
        })
        .collect();
      let down = (0..width)
        .map(|x| {
          let column = f64::from(x) / grain;
          let phase =
            column * RIPPLE_FREQUENCY * 1.3 - seconds * RIPPLE_SPEED * 0.7;
          (amplitude * grain * phase.cos()).round() as i32
        })
        .collect();
      (across, down)
    });
    ScreenEffects {
      tint,
      wobble,
      ripple,
      width,
      height,
    }
  }

  /// The size of the frame the effects were made for, in pixels: width
  /// and height.
  pub(crate) fn size(&self) -> (u32, u32) {
    (self.width, self.height)
  }

  /// Whether the frame shows as it is: no tint changes a value and no
  /// shift moves a pixel. Only the tests call it: the composite pass asks
  /// for each effect with `tints` and `warps`.
  #[cfg(test)]
  pub(crate) fn is_plain(&self) -> bool {
    !self.tints() && self.wobble.is_none() && self.ripple.is_none()
  }

  /// Whether a tint changes any channel value. The composite pass reads
  /// the tint table only then.
  pub(crate) fn tints(&self) -> bool {
    self
      .tint
      .iter()
      .enumerate()
      .any(|(value, slot)| slot.iter().any(|&c| usize::from(c) != value))
  }

  /// The pixel of the frame before the effects that pixel (`x`, `y`)
  /// shows after the shifts.
  ///
  /// The wobble is applied first and the ripple second, so reading
  /// backwards the ripple's shift comes first and the wobble's second.
  /// Each shifted coordinate is held inside the frame.
  ///
  /// # Panics
  ///
  /// When the pixel is outside the frame the effects were made for.
  pub(crate) fn source(&self, x: u32, y: u32) -> (u32, u32) {
    assert!(
      x < self.width && y < self.height,
      "pixel ({x}, {y}) is outside the {} by {} frame",
      self.width,
      self.height
    );
    let held = |value: i64, len: u32| value.clamp(0, i64::from(len) - 1);
    let (mut sx, mut sy) = (i64::from(x), i64::from(y));
    if let Some((across, down)) = &self.ripple {
      let moved_x = sx + i64::from(across[y as usize]);
      let moved_y = sy + i64::from(down[x as usize]);
      sx = held(moved_x, self.width);
      sy = held(moved_y, self.height);
    }
    if let Some(shift) = &self.wobble {
      sx = held(sx + i64::from(shift[sy as usize]), self.width);
    }
    (sx as u32, sy as u32)
  }

  /// The colour that `colour` (0x00RRGGBB) shows after the tints.
  pub(crate) fn tinted(&self, colour: u32) -> u32 {
    let r = self.tint[((colour >> 16) & 0xFF) as usize][0];
    let g = self.tint[((colour >> 8) & 0xFF) as usize][1];
    let b = self.tint[(colour & 0xFF) as usize][2];
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
  }

  /// Applies the effects to `frame` in place, as the CPU path shows them.
  ///
  /// # Panics
  ///
  /// When `frame` does not have the size the effects were made for.
  pub(crate) fn apply(&self, frame: &mut Framebuffer) {
    assert!(
      frame.width == self.width && frame.height == self.height,
      "the effects of a {} by {} frame do not fit a {} by {} frame",
      self.width,
      self.height,
      frame.width,
      frame.height
    );
    let width = self.width as usize;
    if self.wobble.is_some() || self.ripple.is_some() {
      let before = frame.color.clone();
      for y in 0..self.height {
        for x in 0..self.width {
          let (sx, sy) = self.source(x, y);
          frame.color[y as usize * width + x as usize] =
            before[sy as usize * width + sx as usize];
        }
      }
    }
    if self.tints() {
      for colour in frame.color.iter_mut() {
        *colour = self.tinted(*colour);
      }
    }
  }

  /// The tint table as texels for the GPU: `CHANNEL_VALUES` texels of
  /// red, green, blue, and an alpha of 255, texel `v` holding what the
  /// value `v` turns into in each channel.
  pub(crate) fn tint_texels(&self) -> Vec<u8> {
    self
      .tint
      .iter()
      .flat_map(|&[r, g, b]| [r, g, b, u8::MAX])
      .collect()
  }

  /// The shifts as words for the GPU: the ripple's shift of each row,
  /// then its shift of each column, then the wobble's shift of each row,
  /// so `2 * height + width` words. An effect that is off gives zeros.
  pub(crate) fn shift_words(&self) -> Vec<i32> {
    let (h, w) = (self.height as usize, self.width as usize);
    let mut words = vec![0_i32; 2 * h + w];
    if let Some((across, down)) = &self.ripple {
      words[..h].copy_from_slice(across);
      words[h..h + w].copy_from_slice(down);
    }
    if let Some(shift) = &self.wobble {
      words[h + w..].copy_from_slice(shift);
    }
    words
  }

  /// Whether the wobble and the ripple are on, in that order. The
  /// composite pass reads the shifts of an effect only when it is on.
  pub(crate) fn warps(&self) -> (bool, bool) {
    (self.wobble.is_some(), self.ripple.is_some())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The frame size of the tests.
  const SIZE: (u32, u32) = (64, 48);

  /// A frame of `SIZE` whose pixels all differ.
  fn numbered() -> Framebuffer {
    let mut frame = Framebuffer::new(SIZE.0, SIZE.1);
    for (i, c) in frame.color.iter_mut().enumerate() {
      *c = (i as u32).wrapping_mul(2_654_435_761) & 0x00FF_FFFF;
    }
    frame
  }

  /// The tint as the renderer applied it before the tables: every pixel
  /// blended toward `colour` by `amount`.
  fn old_tint(frame: &mut Framebuffer, colour: Rgb, amount: f32) {
    for c in frame.color.iter_mut() {
      let current = Rgb::from_hex(*c & 0x00FF_FFFF);
      *c = current.lerp(colour, amount).to_u32();
    }
  }

  /// What the tint table must hold as texels: each of the 256 channel
  /// values as a grey pixel, after the old tint toward each colour of
  /// `tints` in turn, as red, green, blue, and an alpha of 255.
  fn old_tint_of_every_value(tints: &[(Rgb, f32)]) -> Vec<u8> {
    let mut greys = Framebuffer::new(CHANNEL_VALUES as u32, 1);
    for (value, c) in greys.color.iter_mut().enumerate() {
      *c = value as u32 * 0x01_01_01;
    }
    for &(colour, amount) in tints {
      old_tint(&mut greys, colour, amount);
    }
    greys
      .color
      .iter()
      .flat_map(|&c| [(c >> 16) as u8, (c >> 8) as u8, c as u8, u8::MAX])
      .collect()
  }

  /// The ripple as the renderer applied it before the tables.
  fn old_ripple(frame: &mut Framebuffer, seconds: f64, amplitude: f64) {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let source = frame.color.clone();
    let across: Vec<i64> = (0..height)
      .map(|y| {
        let phase = y as f64 * RIPPLE_FREQUENCY + seconds * RIPPLE_SPEED;
        (amplitude * phase.sin()).round() as i64
      })
      .collect();
    let down: Vec<i64> = (0..width)
      .map(|x| {
        let phase =
          x as f64 * RIPPLE_FREQUENCY * 1.3 - seconds * RIPPLE_SPEED * 0.7;
        (amplitude * phase.cos()).round() as i64
      })
      .collect();
    for y in 0..height {
      for x in 0..width {
        let sx = (x as i64 + across[y]).clamp(0, width as i64 - 1) as usize;
        let sy = (y as i64 + down[x]).clamp(0, height as i64 - 1) as usize;
        frame.color[y * width + x] = source[sy * width + sx];
      }
    }
  }

  /// The wobble as the renderer applied it before the tables.
  fn old_wobble(frame: &mut Framebuffer, seconds: f64, amplitude: f64) {
    let width = frame.width as usize;
    let height = frame.height as usize;
    let source = frame.color.clone();
    for y in 0..height {
      let phase = y as f64 * NAUSEA_FREQUENCY + seconds * NAUSEA_SPEED;
      let shift = (amplitude * phase.sin()).round() as i64;
      for x in 0..width {
        let sx = (x as i64 + shift).clamp(0, width as i64 - 1) as usize;
        frame.color[y * width + x] = source[y * width + sx];
      }
    }
  }

  #[test]
  fn no_effect_leaves_the_frame_as_it_is() {
    let effects = ScreenEffects::none(SIZE);
    assert!(effects.is_plain());
    assert_eq!(effects.warps(), (false, false));
    let mut frame = numbered();
    let before = frame.color.clone();
    effects.apply(&mut frame);
    assert_eq!(frame.color, before);
    assert!(effects.shift_words().iter().all(|&w| w == 0));
    for (value, texel) in effects.tint_texels().chunks(4).enumerate() {
      let v = value as u8;
      assert_eq!(texel, [v, v, v, 255]);
    }
  }

  #[test]
  fn one_tint_is_the_old_tint_for_every_channel_value() {
    for amount in [0.0, 0.1, 0.37, 0.6, 1.0] {
      let tints = [(FREEZE_RGB, amount)];
      let effects = ScreenEffects::build(&tints, (None, None), 0.0, SIZE);
      let mut expected = numbered();
      old_tint(&mut expected, FREEZE_RGB, amount);
      let mut frame = numbered();
      effects.apply(&mut frame);
      assert_eq!(frame.color, expected.color, "amount {amount}");
      // The texels the GPU reads hold the same tint, for all 256 values.
      let texels = old_tint_of_every_value(&tints);
      assert_eq!(effects.tint_texels(), texels, "amount {amount}");
    }
  }

  #[test]
  fn the_tints_are_laid_in_their_order() {
    let tints = [(FREEZE_RGB, 0.45), (BLACK, 0.8), (PORTAL_RGB, 0.25)];
    let effects = ScreenEffects::build(&tints, (None, None), 0.0, SIZE);
    let mut expected = numbered();
    for (colour, amount) in tints {
      old_tint(&mut expected, colour, amount);
    }
    let mut frame = numbered();
    effects.apply(&mut frame);
    assert_eq!(frame.color, expected.color);
    assert!(!effects.is_plain());
    // The texels the GPU reads hold the whole chain, for all 256 values.
    assert_eq!(effects.tint_texels(), old_tint_of_every_value(&tints));
  }

  #[test]
  fn the_tint_flag_is_set_when_a_value_changes() {
    assert!(!ScreenEffects::none(SIZE).tints(), "no tint");
    let unseen = [(FREEZE_RGB, 0.0)];
    let effects = ScreenEffects::build(&unseen, (None, None), 0.0, SIZE);
    assert!(!effects.tints(), "a tint of amount 0 changes nothing");
    for tint in [(FREEZE_RGB, 0.1), (BLACK, 0.8), (PORTAL_RGB, 1.0)] {
      let effects = ScreenEffects::build(&[tint], (None, None), 0.0, SIZE);
      assert!(effects.tints(), "{tint:?}");
    }
    // A shift moves pixels and changes no value.
    let warped =
      ScreenEffects::build(&[], (Some(6.0), Some(10.0)), 0.5, SIZE);
    assert!(!warped.tints());
    assert!(!warped.is_plain());
  }

  #[test]
  fn the_effects_know_the_frame_they_were_made_for() {
    assert_eq!(ScreenEffects::none(SIZE).size(), SIZE);
    assert_eq!(ScreenEffects::none((7, 3)).size(), (7, 3));
    assert_eq!(ScreenEffects::none((7, 3)).shift_words().len(), 2 * 3 + 7);
  }

  #[test]
  fn the_wobble_is_the_old_wobble() {
    for amplitude in [6.0, 12.0, 18.0] {
      let effects =
        ScreenEffects::build(&[], (Some(amplitude), None), 2.75, SIZE);
      let mut expected = numbered();
      old_wobble(&mut expected, 2.75, amplitude);
      let mut frame = numbered();
      effects.apply(&mut frame);
      assert_eq!(frame.color, expected.color, "amplitude {amplitude}");
    }
  }

  #[test]
  fn the_ripple_is_the_old_ripple() {
    for amplitude in [2.0, 5.5, 10.0] {
      let effects =
        ScreenEffects::build(&[], (None, Some(amplitude)), 1.5, SIZE);
      let mut expected = numbered();
      old_ripple(&mut expected, 1.5, amplitude);
      let mut frame = numbered();
      effects.apply(&mut frame);
      assert_eq!(frame.color, expected.color, "amplitude {amplitude}");
    }
  }

  #[test]
  fn every_effect_together_is_the_old_chain() {
    // The old order: freeze tint, sleep tint, wobble, ripple, portal
    // tint. A tint moves no pixel, so it may be laid after the shifts.
    let tints = [(FREEZE_RGB, 0.3), (BLACK, 0.5), (PORTAL_RGB, 0.4)];
    let warps = (Some(12.0), Some(10.0));
    let effects = ScreenEffects::build(&tints, warps, 3.25, SIZE);
    let mut expected = numbered();
    old_tint(&mut expected, FREEZE_RGB, 0.3);
    old_tint(&mut expected, BLACK, 0.5);
    old_wobble(&mut expected, 3.25, 12.0);
    old_ripple(&mut expected, 3.25, 10.0);
    old_tint(&mut expected, PORTAL_RGB, 0.4);
    let mut frame = numbered();
    effects.apply(&mut frame);
    assert_eq!(frame.color, expected.color);
    assert_eq!(effects.warps(), (true, true));
  }

  #[test]
  fn r254_the_portal_ripple_grows_with_its_amplitude() {
    let moved = |amplitude: f64| {
      let effects =
        ScreenEffects::build(&[], (None, Some(amplitude)), 1.5, SIZE);
      let mut frame = Framebuffer::new(SIZE.0, SIZE.1);
      for (i, c) in frame.color.iter_mut().enumerate() {
        *c = i as u32;
      }
      let before = frame.color.clone();
      effects.apply(&mut frame);
      frame
        .color
        .iter()
        .zip(&before)
        .filter(|(after, before)| after != before)
        .count()
    };
    assert_eq!(moved(0.0), 0, "no warp, no pixel moves");
    assert!(moved(2.0) > 0, "a small warp moves some pixels");
    assert!(moved(8.0) > moved(2.0), "more progress moves more pixels");
  }

  #[test]
  fn the_shift_words_hold_the_ripple_then_the_wobble() {
    let effects =
      ScreenEffects::build(&[], (Some(6.0), Some(10.0)), 0.5, SIZE);
    let words = effects.shift_words();
    let (w, h) = (SIZE.0 as usize, SIZE.1 as usize);
    assert_eq!(words.len(), 2 * h + w);
    // The words give the same source pixel as `source` does.
    for y in 0..SIZE.1 {
      for x in 0..SIZE.0 {
        let hold = |v: i32, len: u32| v.clamp(0, len as i32 - 1);
        let sx = hold(x as i32 + words[y as usize], SIZE.0);
        let sy = hold(y as i32 + words[h + x as usize], SIZE.1);
        let sx = hold(sx + words[h + w + sy as usize], SIZE.0);
        assert_eq!(effects.source(x, y), (sx as u32, sy as u32));
      }
    }
  }

  #[test]
  fn r706_the_waves_are_as_large_on_the_screen_in_a_finer_world() {
    let warps = (Some(6.0), Some(10.0));
    let fine_size = (2 * SIZE.0, 2 * SIZE.1);
    let coarse = ScreenEffects::build(&[], warps, 1.5, SIZE);
    let fine = ScreenEffects::at_grain(&[], warps, 1.5, fine_size, 2.0);
    assert_eq!(fine.size(), fine_size);
    let (coarse, fine) = (coarse.shift_words(), fine.shift_words());
    assert_eq!(fine.len(), 2 * coarse.len());
    // Every table has twice the words, and each second one is the shift of
    // a pixel of the GUI, in pixels that are half as large. The rounding
    // is finer, so the two are at most a pixel apart.
    for (at, &shift) in coarse.iter().enumerate() {
      let twice = fine[2 * at];
      assert!((twice - 2 * shift).abs() <= 1, "{twice} for {shift}");
    }
    assert!(fine.iter().any(|&shift| shift > 10), "it is twice as high");
    assert!(fine.iter().any(|shift| shift % 2 != 0), "and moves finer");
  }

  #[test]
  #[should_panic(expected = "never coarser")]
  fn r706_a_world_with_fewer_pixels_than_the_gui_is_refused() {
    ScreenEffects::at_grain(&[], (None, None), 0.0, SIZE, 0.5);
  }

  #[test]
  #[should_panic(expected = "do not fit")]
  fn a_frame_of_another_size_is_refused() {
    let mut frame = Framebuffer::new(8, 8);
    ScreenEffects::none(SIZE).apply(&mut frame);
  }
}
