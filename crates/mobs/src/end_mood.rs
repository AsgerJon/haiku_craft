//! EndMood: the sky and the light of the End (docs/dragon_design.md, 10.5;
//! R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the End looks at one moment of the story. The default is `STILL`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndMood {
  /// The strength of the picture of the sky.
  pub sky: f32,
  /// What its red, green and blue are multiplied by.
  pub tint: [f32; 3],
  /// The factor of the light that comes from the sky.
  pub light: f32,
  /// The colour of that light.
  pub light_rgb: Rgb,
  /// The colour of the fog.
  pub fog: Rgb,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndMood {
  /// The End as it was before the dragon (R394, R570, R603): the harbour,
  /// the ships, and every place far from the stage. All figures of the
  /// other moods are our own (APPROX, R640).
  pub const STILL: EndMood = EndMood {
    sky: 0.16,
    tint: [1.0, 1.0, 1.0],
    light: 0.20,
    light_rgb: Rgb::from_hex(0xC8_D2_C4),
    fog: Rgb::from_hex(0x0C_06_14),
  };

  /// Phase one, in which she rules.
  pub const HERS: EndMood = EndMood {
    sky: 0.20,
    tint: [1.0, 0.85, 1.05],
    light: 0.20,
    light_rgb: Rgb::from_hex(0xC6_B8_DA),
    fog: Rgb::from_hex(0x10_06_1C),
  };

  /// What the sky comes to by a quarter with each tower that falls.
  pub const BLEEDING: EndMood = EndMood {
    sky: 0.26,
    tint: [1.1, 0.6, 0.85],
    light: 0.17,
    light_rgb: Rgb::from_hex(0xD8_A0_C4),
    fog: Rgb::from_hex(0x1C_06_18),
  };

  /// Phase two.
  pub const ANGER: EndMood = EndMood {
    sky: 0.32,
    tint: [1.2, 0.45, 0.7],
    light: 0.15,
    light_rgb: Rgb::from_hex(0xF0_88_B8),
    fog: Rgb::from_hex(0x28_08_14),
  };

  /// Her last ascent, and the time before her smile.
  pub const HUSH: EndMood = EndMood {
    sky: 0.05,
    tint: [1.0, 0.9, 1.0],
    light: 0.07,
    light_rgb: Rgb::from_hex(0xB0_A0_C0),
    fog: Rgb::from_hex(0x06_03_0A),
  };

  /// The one tick of the explosion.
  pub const WHITE: EndMood = EndMood {
    sky: 0.60,
    tint: [1.0, 1.0, 1.0],
    light: 1.00,
    light_rgb: Rgb::from_hex(0xFF_F4_FF),
    fog: Rgb::from_hex(0x58_48_58),
  };

  /// After it, while the island breaks.
  pub const EMBER: EndMood = EndMood {
    sky: 0.12,
    tint: [1.2, 0.6, 0.4],
    light: 0.45,
    light_rgb: Rgb::from_hex(0xFF_B0_80),
    fog: Rgb::from_hex(0x30_14_10),
  };

  /// The fall, in which the stars come out.
  pub const CLEAR: EndMood = EndMood {
    sky: 0.34,
    tint: [0.85, 0.95, 1.15],
    light: 0.24,
    light_rgb: Rgb::from_hex(0xC8_D4_F0),
    fog: Rgb::from_hex(0x0A_0A_1C),
  };

  /// The mood `share` of the way from this one to `other`. It is this one
  /// to the bit at 0, and the other one at 1.
  ///
  /// # Panics
  ///
  /// When `share` is outside [0, 1] or NaN.
  pub fn toward(self, other: EndMood, share: f32) -> EndMood {
    let part = |a: f32, b: f32| a * (1.0 - share) + b * share;
    let [red, green, blue] = self.tint;
    let [to_red, to_green, to_blue] = other.tint;
    EndMood {
      sky: part(self.sky, other.sky),
      tint: [
        part(red, to_red),
        part(green, to_green),
        part(blue, to_blue),
      ],
      light: part(self.light, other.light),
      light_rgb: self.light_rgb.lerp(other.light_rgb, share),
      fog: self.fog.lerp(other.fog, share),
    }
  }
}

impl Default for EndMood {
  fn default() -> EndMood {
    EndMood::STILL
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::EndMood;
  use haiku_core::Rgb;

  #[test]
  fn r640_a_mood_goes_over_into_another() {
    let (from, to) = (EndMood::STILL, EndMood::WHITE);
    assert_eq!(from.toward(to, 0.0), from);
    assert_eq!(from.toward(to, 1.0), to);
    let half = from.toward(to, 0.5);
    assert!((half.sky - 0.38).abs() < 1e-6, "{half:?}");
    assert!((half.light - 0.60).abs() < 1e-6, "{half:?}");
    assert_eq!(half.fog, Rgb::from_hex(0x32_27_36));
    assert_eq!(EndMood::default(), EndMood::STILL);
  }
}
