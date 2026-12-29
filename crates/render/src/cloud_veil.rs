//! CloudVeil: what the clouds and the haze lay over one pixel (R587).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The largest colour channel value, 255 (structural, R123).
const CHANNEL_MOST: f64 = 255.0;

/// The share of the picture behind it that a cloud covers where it counts
/// as there for what is drawn later: one half (APPROX, R587).
pub(crate) const HALF_SHARE: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The clouds along one ray, gathered from the eye outward (R587).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CloudVeil {
  /// The colour that is added to the picture: red, green and blue from 0
  /// to 255, each already multiplied by its share.
  pub(crate) colour: [f64; 3],
  /// The share of the picture behind that is hidden, from 0 to 1.
  pub(crate) share: f64,
  /// The share of the ray the clouds have taken, from 0 to 1. At 1 the
  /// ray ends. It is `share` without the loss of far clouds, so that a
  /// far cloud hides what lies behind it though it is pale itself.
  pub(crate) taken: f64,
  /// The distance at which the ray first entered a cloud, if it did.
  pub(crate) entry: Option<f64>,
  /// The distance at which the clouds came to hide half of what is
  /// behind them, if they do.
  pub(crate) half: Option<f64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl CloudVeil {
  /// The veil of a clear sky, which changes nothing.
  pub(crate) const CLEAR: CloudVeil = CloudVeil {
    colour: [0.0; 3],
    share: 0.0,
    taken: 0.0,
    entry: None,
    half: None,
  };

  /// Adds a stretch of cloud from the first to the second of `stretch`,
  /// in blocks from the eye, behind those already added.
  ///
  /// It would take `gain` of the ray, or as much of that as is left, and
  /// `strength` of it is seen, from 0 to 1, in the colour `tone`.
  pub(crate) fn add(
    &mut self,
    stretch: (f64, f64),
    gain: f64,
    strength: f64,
    tone: [f64; 3],
  ) {
    let (from, to) = stretch;
    self.entry.get_or_insert(from);
    let own = gain.min(1.0 - self.taken) * strength;
    if self.half.is_none() && self.share + own >= HALF_SHARE {
      let part = (HALF_SHARE - self.share) / (gain * strength);
      self.half = Some(from + (to - from) * part);
    }
    for (channel, value) in self.colour.iter_mut().zip(tone) {
      *channel += own * value;
    }
    self.share += own;
    self.taken = (self.taken + gain).min(1.0);
  }

  /// This veil with `front` of the colour `tone` laid before it and `back`
  /// of the same colour behind it, each a share from 0 to 1.
  pub(crate) fn between(
    self,
    front: f64,
    back: f64,
    tone: [f64; 3],
  ) -> CloudVeil {
    let seen = 1.0 - front;
    let behind = back * (1.0 - self.share);
    let mut colour = self.colour;
    for (channel, value) in colour.iter_mut().zip(tone) {
      *channel = (*channel + behind * value) * seen + front * value;
    }
    CloudVeil {
      colour,
      share: 1.0 - seen * (1.0 - self.share) * (1.0 - back),
      ..self
    }
  }

  /// What lies `part` of the way, from 0 to 1, from this veil to `open`,
  /// that of the same ray without the land that ends this one. It keeps the
  /// depth of this one, and is for `over` alone (R617).
  pub(crate) fn toward(self, open: CloudVeil, part: f64) -> CloudVeil {
    CloudVeil {
      colour: mixed(self.colour, open.colour, part),
      share: self.share + (open.share - self.share) * part,
      ..self
    }
  }

  /// The pixel `under` (`0x00RRGGBB`) with this veil laid over it.
  pub(crate) fn over(&self, under: u32) -> u32 {
    let mut out = 0;
    for (channel, shift) in self.colour.iter().zip([16_u32, 8, 0]) {
      let behind = f64::from((under >> shift) & 0xFF);
      let mixed = channel + behind * (1.0 - self.share);
      out |= (mixed.round().clamp(0.0, CHANNEL_MOST) as u32) << shift;
    }
    out
  }
}

/// The colour `t` of the way from `a` to `b`, channel by channel.
pub(crate) fn mixed(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
  std::array::from_fn(|k| a[k] + (b[k] - a[k]) * t)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// White, as the tones of the clouds are written.
  const WHITE: [f64; 3] = [255.0; 3];

  #[test]
  fn r587_a_ray_through_thin_cloud_takes_what_is_left() {
    let mut veil = CloudVeil::CLEAR;
    assert_eq!(veil.over(0x12_34_56), 0x12_34_56);
    veil.add((10.0, 12.0), 0.25, 1.0, WHITE);
    assert_eq!((veil.share, veil.taken), (0.25, 0.25));
    assert_eq!((veil.entry, veil.half), (Some(10.0), None));
    // 2 blocks more would take all of the ray, and 0.75 is left. A half
    // is reached a quarter of the way through them.
    veil.add((12.0, 14.0), 1.0, 1.0, WHITE);
    assert_eq!((veil.share, veil.taken), (1.0, 1.0));
    assert_eq!((veil.entry, veil.half), (Some(10.0), Some(12.5)));
    assert_eq!(veil.over(0x12_34_56), 0xFF_FF_FF);
  }

  #[test]
  fn r587_a_far_cloud_is_pale_and_ends_the_ray_all_the_same() {
    let mut veil = CloudVeil::CLEAR;
    veil.add((900.0, 901.0), 2.0, 0.4, WHITE);
    assert_eq!((veil.share, veil.taken), (0.4, 1.0));
    assert_eq!(veil.half, None, "a pale cloud hides no half");
    assert_eq!(veil.over(0x00_00_00), 0x66_66_66);
  }

  #[test]
  fn r587_haze_before_and_behind_a_cloud_is_the_haze_of_a_clear_sky() {
    // Two sheets of a half and a fifth hide 0.6 of what is behind them,
    // and with no cloud between them their order does not show.
    let veil = CloudVeil::CLEAR.between(0.5, 0.2, WHITE);
    assert!((veil.share - 0.6).abs() < 1e-12);
    assert!((veil.colour[0] - 153.0).abs() < 1e-9);
    // A black cloud that hides all lets the sheet before it show only.
    let mut dark = CloudVeil::CLEAR;
    dark.add((1.0, 2.0), 1.0, 1.0, [0.0; 3]);
    let veil = dark.between(0.5, 0.2, WHITE);
    assert_eq!(veil.share, 1.0);
    assert_eq!(veil.over(0xFF_FF_FF), 0x80_80_80);
  }
}
