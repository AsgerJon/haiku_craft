//! The pictures of an Ender Compass: the pack's needle pictures tinted
//! for the Ender Compass, the built-in pictures where the pack has none,
//! and the glowing picture (R537).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use crate::compass_needle::{GLOW_FRAME, NEEDLE_FRAMES};
use crate::texture_atlas::TILE_SIDE;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The picture that the glowing one is the brightened copy of: the
/// needle straight ahead (R537).
const GLOW_SOURCE: usize = NEEDLE_FRAMES / 2;

/// How far a texel of the glowing picture goes toward white, 0 to 1
/// (R537, APPROX: the design says only that the needle glows).
const GLOW_SHARE: f32 = 0.55;

/// The factors of the red, green and blue channels of a pack picture
/// (R537, APPROX: the pack has no Ender Compass picture, so its compass
/// is tinted toward violet to tell the two apart).
const ENDER_TINT: [f32; 3] = [0.82, 0.70, 1.0];

/// The blue added to a tinted texel, in 0 to 255 (R537, APPROX).
const ENDER_LIFT: f32 = 14.0;

/// The face of the built-in compass, as 0xRRGGBB (own art, R537).
const FACE_RGB: u32 = 0x2A_26_3C;

/// The rim of the built-in compass, as 0xRRGGBB (own art, R537).
const RIM_RGB: u32 = 0x9A_94_B8;

/// The tip of the built-in needle, as 0xRRGGBB (own art, R537).
const TIP_RGB: u32 = 0xD8_3A_5A;

/// The tail of the built-in needle, as 0xRRGGBB (own art, R537).
const TAIL_RGB: u32 = 0xE6_E2_F4;

/// The radius of the built-in compass in sixteenths of the tile, from its
/// middle (own art, R537).
const DISC_RADIUS: f64 = 7.6;

/// The radius where the rim starts (own art, R537).
const RIM_INNER: f64 = 6.2;

/// The length of the built-in needle's tip from the middle, in texels
/// (own art, R537).
const TIP_LENGTH: f64 = 5.5;

/// The length of the built-in needle's tail from the middle, in texels
/// (own art, R537).
const TAIL_LENGTH: f64 = 3.5;

/// The half width of the built-in needle, in texels (own art, R537).
const NEEDLE_HALF_WIDTH: f64 = 0.8;

/// The alpha of a solid texel.
const OPAQUE: u32 = 0xFF;

/// Bits of one colour channel shift, red, green, blue.
const CHANNEL_BITS: [u32; 3] = [16, 8, 0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The 256 texels of compass picture `frame`, as 0xAARRGGBB (R537).
///
/// `frame` runs from 0 to `GLOW_FRAME`. A needle picture is the pack's
/// `pack` picture tinted for the Ender Compass, or the built-in picture
/// when the pack has none. The glowing picture is the brightened picture
/// of the needle straight ahead, which `pack_ahead` is the pack's file
/// for.
///
/// # Panics
///
/// When `frame` is past `GLOW_FRAME`, or a pack picture is not one tile.
pub(crate) fn compass_texels(
  frame: usize,
  pack: Option<&[u32]>,
  pack_ahead: Option<&[u32]>,
) -> Vec<u32> {
  assert!(frame <= GLOW_FRAME, "{frame} is not a compass picture");
  let texels = (TILE_SIDE * TILE_SIDE) as usize;
  let source = if frame == GLOW_FRAME { pack_ahead } else { pack };
  let at = if frame == GLOW_FRAME { GLOW_SOURCE } else { frame };
  let mut out = match source {
    Some(own) => {
      assert!(own.len() == texels, "a compass picture is one tile");
      own.iter().map(|&t| ender_tint(t)).collect()
    }
    None => built_in(at),
  };
  if frame == GLOW_FRAME {
    for t in out.iter_mut() {
      *t = brighten(*t);
    }
  }
  out
}

/// `texel` tinted for the Ender Compass, alpha kept (R537).
fn ender_tint(texel: u32) -> u32 {
  if texel >> 24 == 0 {
    return texel;
  }
  let mut out = texel & (OPAQUE << 24);
  for (shift, factor) in CHANNEL_BITS.into_iter().zip(ENDER_TINT) {
    let channel = ((texel >> shift) & 0xFF) as f32;
    let lift = if shift == 0 { ENDER_LIFT } else { 0.0 };
    let tinted = (channel * factor + lift).round().clamp(0.0, 255.0);
    out |= (tinted as u32) << shift;
  }
  out
}

/// `texel` a share of the way toward white, alpha kept (R537).
fn brighten(texel: u32) -> u32 {
  let mut out = texel & (OPAQUE << 24);
  for shift in CHANNEL_BITS {
    let channel = ((texel >> shift) & 0xFF) as f32;
    let lit = channel + (255.0 - channel) * GLOW_SHARE;
    out |= (lit.round().clamp(0.0, 255.0) as u32) << shift;
  }
  out
}

/// The built-in picture of needle picture `frame` (own art, R537): a
/// round face with a rim, and a needle whose tip points as the pack's
/// pictures do, down for picture 0 and a 32nd of a turn clockwise further
/// for each next one.
fn built_in(frame: usize) -> Vec<u32> {
  let angle = frame as f64 * TAU / NEEDLE_FRAMES as f64;
  // Screen y grows downward; clockwise from down goes down, left, up.
  let (dx, dy) = (-angle.sin(), angle.cos());
  // The lengths above are in sixteenths of the tile (R556).
  let unit = f64::from(TILE_SIDE) / 16.0;
  let middle = 0.5 * f64::from(TILE_SIDE);
  let mut out = Vec::with_capacity((TILE_SIDE * TILE_SIDE) as usize);
  for y in 0..TILE_SIDE {
    for x in 0..TILE_SIDE {
      let px = (f64::from(x) + 0.5 - middle) / unit;
      let py = (f64::from(y) + 0.5 - middle) / unit;
      let along = px * dx + py * dy;
      let across = (px * dy - py * dx).abs();
      let texel = if across <= NEEDLE_HALF_WIDTH
        && (0.0..=TIP_LENGTH).contains(&along)
      {
        (OPAQUE << 24) | TIP_RGB
      } else if across <= NEEDLE_HALF_WIDTH
        && (-TAIL_LENGTH..0.0).contains(&along)
      {
        (OPAQUE << 24) | TAIL_RGB
      } else {
        let radius = px.hypot(py);
        if radius > DISC_RADIUS {
          0
        } else if radius > RIM_INNER {
          (OPAQUE << 24) | RIM_RGB
        } else {
          (OPAQUE << 24) | FACE_RGB
        }
      };
      out.push(texel);
    }
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The texels of a tile.
  const TEXELS: usize = (TILE_SIDE * TILE_SIDE) as usize;

  /// The first texel of the sixteenth (`x`, `y`) of the tile.
  fn at(texels: &[u32], x: u32, y: u32) -> u32 {
    let unit = TILE_SIDE / 16;
    texels[(y * unit * TILE_SIDE + x * unit) as usize]
  }

  fn channel_sum(texel: u32) -> u32 {
    (texel & 0xFF) + ((texel >> 8) & 0xFF) + ((texel >> 16) & 0xFF)
  }

  #[test]
  fn r537_a_built_in_needle_points_where_the_pack_pictures_do() {
    // Picture 0: the tip is down. Picture 16: up. Picture 8: left.
    let tip = (OPAQUE << 24) | TIP_RGB;
    let down = compass_texels(0, None, None);
    assert_eq!(at(&down, 8, 12), tip);
    assert_ne!(at(&down, 8, 3), tip);
    let up = compass_texels(16, None, None);
    assert_eq!(at(&up, 7, 3), tip);
    assert_ne!(at(&up, 7, 12), tip);
    let left = compass_texels(8, None, None);
    assert_eq!(at(&left, 3, 7), tip);
    let right = compass_texels(24, None, None);
    assert_eq!(at(&right, 12, 8), tip);
  }

  #[test]
  fn r537_the_corners_of_a_built_in_picture_are_clear() {
    for frame in 0..=GLOW_FRAME {
      let t = compass_texels(frame, None, None);
      assert_eq!(t.len(), TEXELS);
      assert_eq!(at(&t, 0, 0) >> 24, 0, "frame {frame}");
      assert_eq!(at(&t, 15, 15) >> 24, 0, "frame {frame}");
    }
  }

  #[test]
  fn r537_the_glow_is_the_brighter_picture_of_the_needle_ahead() {
    let ahead = compass_texels(16, None, None);
    let glow = compass_texels(GLOW_FRAME, None, None);
    let mut brighter = 0;
    for (a, g) in ahead.iter().zip(&glow) {
      assert_eq!(a >> 24, g >> 24, "alpha is kept");
      if a >> 24 != 0 {
        assert!(channel_sum(*g) >= channel_sum(*a));
        if channel_sum(*g) > channel_sum(*a) {
          brighter += 1;
        }
      }
    }
    assert!(brighter > 100, "only {brighter} texels are brighter");
  }

  #[test]
  fn r537_a_pack_picture_is_tinted_and_keeps_its_alpha() {
    let mut own = vec![0x80_C8_C8_C8_u32; TEXELS];
    own[0] = 0;
    let t = compass_texels(3, Some(&own), None);
    assert_eq!(t[0], 0, "a clear texel stays clear");
    assert_eq!(t[1] >> 24, 0x80);
    assert_ne!(t[1], own[1]);
    // The tint takes more from green than from blue.
    let (g, b) = ((t[1] >> 8) & 0xFF, t[1] & 0xFF);
    assert!(b > g);
  }

  #[test]
  fn r537_the_glow_of_a_pack_is_made_from_the_pack_picture_ahead() {
    let ahead = vec![0xFF_40_40_40_u32; TEXELS];
    let other = vec![0xFF_90_90_90_u32; TEXELS];
    let glow = compass_texels(GLOW_FRAME, Some(&other), Some(&ahead));
    let plain = compass_texels(16, Some(&ahead), None);
    assert!(channel_sum(glow[5]) > channel_sum(plain[5]));
    let from_other = compass_texels(16, Some(&other), None);
    assert!(channel_sum(glow[5]) < channel_sum(brighten(from_other[5])));
  }

  #[test]
  #[should_panic(expected = "not a compass picture")]
  fn r537_a_frame_past_the_glow_is_refused() {
    compass_texels(GLOW_FRAME + 1, None, None);
  }
}
