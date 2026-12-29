//! The icon of a status effect in the painter, for the corner of the
//! screen and for the list beside the inventory (SS 8, 9.1; R597).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::SQRT_2;

use super::*;
use crate::effect_icon::EffectIcon;
use crate::effect_look::EffectLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The part of its side that the picture lies inside the frame, as a
/// divisor: 3 of 24 units, which leaves 18 for the picture (SS 8).
const INSET_PART: i32 = 8;

/// The colour that the brightness of a picture is scaled onto when its
/// effect has run out (SS 9.1).
const ENDED_PICTURE: Rgb = Rgb::from_hex(0xFF_55_55);

/// The frame of an effect that has run out, dark red (SS 9.1).
const ENDED_FRAME: u32 = 0xAA_00_00;

/// The line across the icon of an effect that has run out (SS 9.1).
const LINE_ARGB: u32 = 0xFF_FF_FF_FF;

/// Half the thickness of that line as a share of the side of the frame: 1
/// of 24 units, so that the line is 2 pixels thick before the scaling of
/// the interface (SS 9.1).
const LINE_HALF: f64 = 1.0 / 24.0;

/// The brightness left to a picture in the dark half of a flash. APPROX:
/// the documents give no look for it (R597).
const DARK_SHARE: f32 = 0.5;

/// The wall of the built-in frame (own palette, R597).
const FRAME_FILL: u32 = 0xFF_20_20_20;

/// The rim of the built-in frame (own palette, R597).
const FRAME_RIM: u32 = 0xFF_60_60_60;

/// The rim of the built-in frame of a beacon's effect, blue (SS 8; own
/// palette, R597).
const FRAME_RIM_AMBIENT: u32 = 0xFF_40_80_E0;

/// The alpha byte of an opaque texel, 0xAARRGGBB.
const OPAQUE: u32 = 0xFF_00_00_00;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> GuiPainter<'a> {
  /// Draws the icon `icon` of a status effect as a square of `side` canvas
  /// units with its top left at (`x`, `y`): the frame, the picture in it,
  /// and the line across the icon of an effect that has run out (SS 8,
  /// 9.1). Frame and picture come from the pack, each where it has one.
  ///
  /// Everything is worked out at the pixels of the screen, so a larger GUI
  /// scale shows more of a picture and a smoother line.
  ///
  /// # Panics
  ///
  /// When `side` is below 8, which leaves the frame no room.
  pub fn effect_icon(
    &mut self,
    x: i32,
    y: i32,
    side: i32,
    icon: EffectIcon,
  ) {
    assert!(side >= INSET_PART, "an icon of {side} units has no frame");
    self.effect_frame((x, y, side), icon);
    let inset = side / INSET_PART;
    self.effect_picture((x + inset, y + inset, side - 2 * inset), icon);
    if icon.look == EffectLook::Ended {
      self.effect_line((x, y, side));
    }
  }

  /// Draws the frame of `icon` over the square `at` (left, top, side).
  ///
  /// APPROX: the frame of an effect that has run out keeps the shape and
  /// the wall of the picture of the pack, and all of the picture that has
  /// another colour than its middle, which is the rim, is dark red.
  fn effect_frame(&mut self, at: (i32, i32, i32), icon: EffectIcon) {
    let ended = icon.look == EffectLook::Ended;
    let sprite = if icon.ambient {
      UiSprite::EffectBackAmbient
    } else {
      UiSprite::EffectBack
    };
    if let Some(image) = self.ui_sprite(sprite) {
      let wall = image.texel(image.width() / 2, image.height() / 2);
      let span = self.pixels(at.2);
      self.square(at, |px, py| {
        let texel = fitted(image, span, (px, py));
        if ended && texel != wall {
          (texel & OPAQUE) | ENDED_FRAME
        } else {
          texel
        }
      });
      return;
    }
    let rim = if ended {
      OPAQUE | ENDED_FRAME
    } else if icon.ambient {
      FRAME_RIM_AMBIENT
    } else {
      FRAME_RIM
    };
    let (x, y, side) = at;
    self.fill((x, y, side, side), rim);
    self.fill((x + 1, y + 1, side - 2, side - 2), FRAME_FILL);
  }

  /// Draws the picture of `icon` over the square `at` (left, top, side):
  /// that of the pack, or the colour of the effect with the first letter
  /// of its name (own art, R122).
  fn effect_picture(&mut self, at: (i32, i32, i32), icon: EffectIcon) {
    let atlas: &'a TextureAtlas = self.atlas;
    if let Some(image) = atlas.effect(icon.effect) {
      let span = self.pixels(at.2);
      self.square(at, |px, py| {
        shaded(fitted(image, span, (px, py)), icon.look)
      });
      return;
    }
    let (x, y, side) = at;
    let colour = OPAQUE | icon.effect.color().to_u32();
    self.fill((x, y, side, side), shaded(colour, icon.look));
    let ink = shaded(TEXT_WHITE.to_u32(), icon.look);
    let name = icon.effect.display_name();
    let initial: String = name.chars().take(1).collect();
    let tx = x + (side - GLYPH_COLUMNS as i32) / 2;
    let ty = y + (side - GLYPH_ROWS as i32) / 2;
    self.text(tx, ty, &initial, Rgb::from_hex(ink), true, 1);
  }

  /// Draws the white line from the lower left to the upper right corner of
  /// the square `at` (left, top, side; SS 9.1).
  fn effect_line(&mut self, at: (i32, i32, i32)) {
    let span = f64::from(self.pixels(at.2));
    // On the line the way to the right and the way down add up to the
    // side. A pixel is on it when its middle is within half the thickness,
    // and a step across the line is the root of 2 in that sum.
    let reach = span * LINE_HALF * SQRT_2;
    self.square(at, |px, py| {
      let off = f64::from(px) + f64::from(py) + 1.0 - span;
      if off.abs() <= reach {
        LINE_ARGB
      } else {
        0
      }
    });
  }

  /// The pixels of the screen along `units` canvas units.
  fn pixels(&self, units: i32) -> u32 {
    units as u32 * self.gui_scale
  }
}

/// The texel of `image` under the middle of the pixel (`px`, `py`) of a
/// square of `span` pixels a side that the whole picture is laid over.
fn fitted(image: &PackImage, span: u32, (px, py): (u32, u32)) -> u32 {
  let at = |pixel: u32, texels: u32| (2 * pixel + 1) * texels / (2 * span);
  image.texel(at(px, image.width()), at(py, image.height()))
}

/// The colour `argb` of a picture in the look `look` of its icon, with its
/// alpha as it is.
///
/// APPROX: the document scales "the brightness of each pixel" onto the red
/// and does not say which measure it means. It is taken as the largest
/// channel here, which leaves the dark blue Night Vision well in sight.
fn shaded(argb: u32, look: EffectLook) -> u32 {
  let colour = Rgb::from_hex(argb & !OPAQUE);
  let shown = match look {
    EffectLook::Lit => colour,
    EffectLook::Dark => colour.scale(DARK_SHARE),
    EffectLook::Ended => {
      let bright = colour.r.max(colour.g).max(colour.b);
      ENDED_PICTURE.scale(f32::from(bright) / f32::from(u8::MAX))
    }
  };
  (argb & OPAQUE) | shown.to_u32()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::gui_skin::{atlas_of, png_of};
  use haiku_content::StatusEffect;

  /// The wall of the frames of `pack_atlas`.
  const WALL: u32 = 0xFF_21_21_21;

  /// The rim of the normal frame of `pack_atlas`.
  const RIM: u32 = 0xFF_55_55_55;

  /// The rim of the blue frame of `pack_atlas`.
  const BLUE: u32 = 0xFF_00_A8_A8;

  /// The picture of Speed in `pack_atlas`.
  const PICTURE: u32 = 0xFF_10_20_80;

  /// The icon of Speed with the look `look`.
  fn speed(ambient: bool, look: EffectLook) -> EffectIcon {
    EffectIcon {
      effect: StatusEffect::Speed,
      ambient,
      look,
    }
  }

  /// A sheet over a pack with frames of 48 texels a side, with a rim of
  /// 2 texels and a clear corner, and with a picture of Speed of 36.
  fn pack_atlas(name: &str) -> TextureAtlas {
    let frame = |rim: u32| {
      png_of(48, 48, move |x, y| match (x, y) {
        (0, 0) => 0,
        (2..=45, 2..=45) => WALL,
        _ => rim,
      })
    };
    let speed = "assets/minecraft/textures/mob_effect/speed.png";
    let files = [
      (UiSprite::EffectBack.path(), frame(RIM)),
      (UiSprite::EffectBackAmbient.path(), frame(BLUE)),
      (speed, png_of(36, 36, |_, _| PICTURE)),
    ];
    atlas_of(name, &files)
  }

  /// The texels of `icon` drawn `side` units square in the corner of an
  /// overlay of just that size, at `gui_scale`.
  fn drawn(
    atlas: &TextureAtlas,
    gui_scale: u32,
    side: u32,
    icon: EffectIcon,
  ) -> Vec<u32> {
    let content = Content::get();
    let sky = SkyRenderer::new(false);
    let models = EntityModel::new(content);
    let span = side * gui_scale;
    let mut overlay = Overlay::new(span, span);
    let mut sky_frame = Framebuffer::new(0, 0);
    let mut painter = GuiPainter::new(
      &mut overlay,
      &mut sky_frame,
      gui_scale,
      content,
      &sky,
      &models,
      atlas,
    );
    painter.effect_icon(0, 0, side as i32, icon);
    (0..(span * span) as usize)
      .map(|index| overlay.texel(index))
      .collect()
  }

  #[test]
  fn r597_a_running_effect_has_the_colours_of_the_pack() {
    let atlas = pack_atlas("effect_active");
    for scale in 1..=4 {
      let side = 24 * scale as usize;
      // A pixel of the rim beside the clear corner, one of the wall between
      // the rim and the picture, and one of the picture.
      let rim = side / 2;
      let wall = 2 * scale as usize * (side + 1);
      let inner = 4 * scale as usize * (side + 1);
      let lit = drawn(&atlas, scale, 24, speed(false, EffectLook::Lit));
      assert_eq!((lit[rim], lit[wall]), (RIM, WALL), "scale {scale}");
      assert_eq!(lit[inner], PICTURE, "scale {scale}");
      let blue = drawn(&atlas, scale, 24, speed(true, EffectLook::Lit));
      assert_eq!((blue[rim], blue[inner]), (BLUE, PICTURE), "a beacon's");
      let dark = drawn(&atlas, scale, 24, speed(false, EffectLook::Dark));
      assert_eq!((dark[rim], dark[inner]), (RIM, 0xFF_08_10_40), "a flash");
    }
  }

  #[test]
  fn r597_an_ended_effect_is_red_under_a_white_line() {
    // [SS 9.1]: the brightness 0x80 of the picture scaled onto FF5555, the
    // frame AA0000, and a line from the lower left to the upper right.
    let atlas = pack_atlas("effect_ended");
    for (scale, thick) in [(1, 3), (2, 5), (3, 9), (4, 11)] {
      let side = 24 * scale as usize;
      for ambient in [false, true] {
        let icon = speed(ambient, EffectLook::Ended);
        let red = drawn(&atlas, scale, 24, icon);
        let at = |x: usize, y: usize| red[y * side + x];
        let inner = 4 * scale as usize;
        assert_eq!(at(side / 2, 0), 0xFF_AA_00_00, "the frame");
        assert_eq!(at(2 * scale as usize, 2 * scale as usize), WALL);
        assert_eq!(at(inner, inner), 0xFF_80_2B_2B, "the picture");
        for place in 0..side {
          let across = at(place, side - 1 - place);
          assert_eq!(across, 0xFF_FF_FF_FF, "{place} at scale {scale}");
        }
        // The rows of the picture that the line crosses whole.
        let middle = side / 2 * side..(side / 2 + 1) * side;
        let white = red[middle].iter().filter(|&&t| t == LINE_ARGB).count();
        assert_eq!(white, thick, "a cut through the line, scale {scale}");
        assert_ne!(at(0, 0), LINE_ARGB, "not the other way across");
        assert_ne!(at(side - 1, side - 1), LINE_ARGB);
      }
    }
  }

  #[test]
  fn r597_the_built_in_icon_has_the_same_looks() {
    let atlas = TextureAtlas::build(Content::get());
    let color = OPAQUE | StatusEffect::Speed.color().to_u32();
    for (side, inner) in [(24, 3), (16, 2)] {
      let corner = inner * (side as usize + 1);
      let look = |ambient, look| {
        let texels = drawn(&atlas, 1, side, speed(ambient, look));
        (texels[0], texels[side as usize + 1], texels[corner])
      };
      let lit = look(false, EffectLook::Lit);
      assert_eq!(lit, (FRAME_RIM, FRAME_FILL, color));
      assert_eq!(look(true, EffectLook::Lit).0, FRAME_RIM_AMBIENT);
      let dark = look(false, EffectLook::Dark);
      assert_eq!(dark.2, shaded(color, EffectLook::Dark));
      let ended = look(true, EffectLook::Ended);
      let red = shaded(color, EffectLook::Ended);
      assert_eq!(ended, (OPAQUE | ENDED_FRAME, FRAME_FILL, red));
    }
  }

  #[test]
  fn r597_the_red_of_a_pixel_follows_its_brightness() {
    let ended = |argb: u32| shaded(argb, EffectLook::Ended);
    assert_eq!(ended(0xFF_FF_FF_FF), 0xFF_FF_55_55);
    assert_eq!(ended(0xFF_00_00_00), 0xFF_00_00_00);
    assert_eq!(ended(0x40_00_FF_00), 0x40_FF_55_55, "the alpha stays");
    assert_eq!(ended(0), 0, "a hole stays a hole");
  }
}
