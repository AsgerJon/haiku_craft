//! Rgb: an 8-bit per channel colour.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BinReader, BinWriter, Codec, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bits a `0x00RRGGBB` value may use (architecture section 4.7).
const RGB_MASK: u32 = 0x00FF_FFFF;

/// Bit position of the red channel in `0x00RRGGBB`.
///
/// Architecture sections 4.7 and 8: buffers hold `0x00RRGGBB`, the
/// softbuffer format.
const RED_SHIFT: u32 = 16;

/// Bit position of the green channel in `0x00RRGGBB`.
///
/// Architecture sections 4.7 and 8 (see RED_SHIFT).
const GREEN_SHIFT: u32 = 8;

/// The largest channel value, 255.
///
/// Architecture section 3.1: each channel of `Rgb` is a `u8`.
const CHANNEL_MAX: f32 = u8::MAX as f32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A colour with 8 bits per channel (architecture section 4.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
  /// Red channel.
  pub r: u8,
  /// Green channel.
  pub g: u8,
  /// Blue channel.
  pub b: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Rgb {
  /// The colour written as `0xRRGGBB`.
  ///
  /// # Panics
  ///
  /// When `rgb` has bits above the low 24 set.
  pub const fn from_hex(rgb: u32) -> Rgb {
    assert!(rgb <= RGB_MASK, "Rgb::from_hex takes 0xRRGGBB only");
    Rgb {
      r: (rgb >> RED_SHIFT) as u8,
      g: (rgb >> GREEN_SHIFT) as u8,
      b: rgb as u8,
    }
  }

  /// The colour as `0x00RRGGBB`, the frame buffer format.
  pub fn to_u32(self) -> u32 {
    (u32::from(self.r) << RED_SHIFT)
      | (u32::from(self.g) << GREEN_SHIFT)
      | u32::from(self.b)
  }

  /// The colour a fraction `t` of the way from `self` to `o`.
  ///
  /// Each channel is rounded to the nearest value.
  ///
  /// # Panics
  ///
  /// When `t` is outside [0, 1] or NaN.
  pub fn lerp(self, o: Rgb, t: f32) -> Rgb {
    assert!(
      (0.0..=1.0).contains(&t),
      "Rgb::lerp needs t in [0, 1], got {t}"
    );
    let mix = |a: u8, b: u8| -> u8 {
      let (a, b) = (f32::from(a), f32::from(b));
      (a + (b - a) * t).round() as u8
    };
    Rgb {
      r: mix(self.r, o.r),
      g: mix(self.g, o.g),
      b: mix(self.b, o.b),
    }
  }

  /// Every channel multiplied by `f`, rounded and saturating at 255.
  ///
  /// # Panics
  ///
  /// When `f` is negative or not finite.
  pub fn scale(self, f: f32) -> Rgb {
    assert!(
      f.is_finite() && f >= 0.0,
      "Rgb::scale needs a finite f >= 0, got {f}"
    );
    let mul =
      |c: u8| -> u8 { (f32::from(c) * f).round().min(CHANNEL_MAX) as u8 };
    Rgb {
      r: mul(self.r),
      g: mul(self.g),
      b: mul(self.b),
    }
  }
}

impl Codec for Rgb {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(self.r);
    w.u8(self.g);
    w.u8(self.b);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Rgb, CodecError> {
    let red = r.u8()?;
    let green = r.u8()?;
    let blue = r.u8()?;
    Ok(Rgb {
      r: red,
      g: green,
      b: blue,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn hex_round_trip() {
    let c = Rgb::from_hex(0x12_34_56);
    assert_eq!(
      c,
      Rgb {
        r: 0x12,
        g: 0x34,
        b: 0x56
      }
    );
    assert_eq!(c.to_u32(), 0x0012_3456);
    assert_eq!(Rgb::from_hex(0xFF_FF_FF).to_u32(), RGB_MASK);
  }

  #[test]
  #[should_panic(expected = "0xRRGGBB only")]
  fn from_hex_panics_on_alpha_bits() {
    Rgb::from_hex(0xFF00_0000);
  }

  #[test]
  fn lerp_hits_both_ends_and_rounds_the_middle() {
    let black = Rgb::from_hex(0x00_00_00);
    let white = Rgb::from_hex(0xFF_FF_FF);
    assert_eq!(black.lerp(white, 0.0), black);
    assert_eq!(black.lerp(white, 1.0), white);
    assert_eq!(black.lerp(white, 0.5), Rgb::from_hex(0x80_80_80));
    let a = Rgb::from_hex(0x10_20_30);
    let b = Rgb::from_hex(0x30_20_10);
    assert_eq!(a.lerp(b, 0.5), Rgb::from_hex(0x20_20_20));
  }

  #[test]
  #[should_panic(expected = "t in [0, 1]")]
  fn lerp_panics_past_1() {
    Rgb::from_hex(0).lerp(Rgb::from_hex(1), 1.5);
  }

  #[test]
  fn scale_rounds_and_saturates() {
    let c = Rgb::from_hex(0x64_C8_01);
    assert_eq!(
      c.scale(0.5),
      Rgb {
        r: 50,
        g: 100,
        b: 1
      }
    );
    assert_eq!(c.scale(0.0), Rgb::from_hex(0));
    assert_eq!(
      c.scale(2.0),
      Rgb {
        r: 200,
        g: 255,
        b: 2
      }
    );
  }

  #[test]
  #[should_panic(expected = "finite f >= 0")]
  fn scale_panics_on_negative() {
    Rgb::from_hex(0).scale(-0.1);
  }

  #[test]
  fn codec_round_trip() {
    let c = Rgb::from_hex(0xAB_CD_EF);
    let mut w = BinWriter::new();
    c.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes, vec![0xAB, 0xCD, 0xEF]);
    let mut r = BinReader::new(&bytes);
    assert_eq!(Rgb::decode(&mut r), Ok(c));
    assert_eq!(r.finish(), Ok(()));
  }
}
