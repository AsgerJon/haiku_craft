//! PresentUniform: the sizes, the flags, the background colour, and the
//! place of the shimmer that the composite pass of a GPU frame reads.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rgb;

use crate::glint_art::GLINT_SIDE;
use crate::glint_scroll::GlintScroll;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The bytes of the `Present` uniform of present.wgsl: twenty words, of
/// which the last two are unused.
pub(crate) const PRESENT_BYTES: usize = 80;

/// The bytes of one word of the uniform.
const WORD_BYTES: usize = 4;

/// The fourth word of a background colour: an alpha of 255, opaque.
const OPAQUE: u32 = 255;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The data of one composite pass, in the layout of `struct Present` in
/// present.wgsl (lag stage 27).
///
/// Every word is a whole number, since the pass works in whole numbers
/// only: three sizes, four flags, a colour as bytes, and the place of the
/// shimmer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PresentUniform {
  /// The size of the world's picture, in texels: width and height.
  pub(crate) frame: (u32, u32),
  /// The size of the target of the pass, in pixels: width and height.
  pub(crate) window: (u32, u32),
  /// Whether the nausea wobble and the portal ripple move texels, in that
  /// order.
  pub(crate) warps: (bool, bool),
  /// Whether a tint changes any channel value, so that the pass reads the
  /// tint table.
  pub(crate) tint: bool,
  /// The colour under the overlay of a frame that drew no world, or None
  /// when the frame drew one and the pass reads the world's picture.
  pub(crate) background: Option<Rgb>,
  /// Where the picture of the shimmer lies over the overlay, or None when
  /// the overlay has no enchanted item, and the pass reads neither the
  /// marks nor the picture (R590).
  pub(crate) glint: Option<GlintScroll>,
  /// The size of the overlay, in texels: width and height. A side is as long
  /// as that of the world's picture, or shorter (R706).
  pub(crate) gui: (u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PresentUniform {
  /// The uniform as bytes: the frame size at byte 0, the target size at
  /// byte 8, the flags at byte 16 (wobble, ripple, tint, world drawn),
  /// the background colour at byte 32 (red, green, blue, 255), the shimmer
  /// at byte 48 (the pixels that its picture covers, the texels that it is
  /// shifted by across and down, and the texels of a side), and the overlay
  /// size at byte 64. Two zero words fill it up to the length that a
  /// uniform struct with a vec4 has.
  ///
  /// A frame that drew a world has no background, and the four words of
  /// the colour are zero: the pass does not read them then. Without a
  /// shimmer its four words are zero.
  pub(crate) fn to_bytes(self) -> [u8; PRESENT_BYTES] {
    let (wobble, ripple) = self.warps;
    let colour = match self.background {
      Some(rgb) => {
        [u32::from(rgb.r), u32::from(rgb.g), u32::from(rgb.b), OPAQUE]
      }
      None => [0; 4],
    };
    let glint = match self.glint {
      Some(place) => {
        [place.span, place.shift.0, place.shift.1, GLINT_SIDE]
      }
      None => [0; 4],
    };
    let words: [u32; PRESENT_BYTES / WORD_BYTES] = [
      self.frame.0,
      self.frame.1,
      self.window.0,
      self.window.1,
      u32::from(wobble),
      u32::from(ripple),
      u32::from(self.tint),
      u32::from(self.background.is_none()),
      colour[0],
      colour[1],
      colour[2],
      colour[3],
      glint[0],
      glint[1],
      glint[2],
      glint[3],
      self.gui.0,
      self.gui.1,
      0,
      0,
    ];
    let mut bytes = [0_u8; PRESENT_BYTES];
    let (slots, _) = bytes.as_chunks_mut::<WORD_BYTES>();
    for (slot, word) in slots.iter_mut().zip(words) {
      *slot = word.to_le_bytes();
    }
    bytes
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The `u32` at byte `at` of `bytes`.
  fn word_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("four bytes"))
  }

  /// The uniform of a 960 by 540 frame shown in a 1920 by 1080 window.
  fn known() -> PresentUniform {
    PresentUniform {
      frame: (960, 540),
      window: (1920, 1080),
      warps: (false, false),
      tint: false,
      background: None,
      glint: None,
      gui: (960, 540),
    }
  }

  #[test]
  fn the_uniform_is_twenty_words() {
    let bytes = known().to_bytes();
    assert_eq!(bytes.len(), 80);
    assert_eq!(PRESENT_BYTES, 20 * WORD_BYTES);
    // A uniform struct with a vec4 is a multiple of 16 bytes long: five
    // times 16 here. The tests of gpu_present.rs hold the size and the
    // offsets against the struct of the shader itself.
    assert_eq!(PRESENT_BYTES, 5 * 16);
  }

  #[test]
  fn r706_the_size_of_the_overlay_lies_at_byte_64() {
    // A world of 3840 by 2160 under a GUI of 1920 by 1080.
    let sharp = PresentUniform {
      frame: (3840, 2160),
      window: (3840, 2160),
      gui: (1920, 1080),
      ..known()
    };
    let bytes = sharp.to_bytes();
    let words = [0, 4, 8, 12, 64, 68, 72, 76].map(|at| word_at(&bytes, at));
    assert_eq!(words, [3840, 2160, 3840, 2160, 1920, 1080, 0, 0]);
  }

  #[test]
  fn r590_the_place_of_the_shimmer_lies_at_byte_48() {
    let shimmering = PresentUniform {
      glint: Some(GlintScroll {
        span: 128,
        shift: (224, 240),
      }),
      ..known()
    };
    let bytes = shimmering.to_bytes();
    let words = [48, 52, 56, 60].map(|at| word_at(&bytes, at));
    assert_eq!(words, [128, 224, 240, 256]);
    assert!(known().to_bytes()[48..64].iter().all(|&b| b == 0), "without");
  }

  #[test]
  fn the_sizes_lie_at_bytes_0_and_8() {
    let bytes = known().to_bytes();
    assert_eq!(word_at(&bytes, 0), 960, "the frame width");
    assert_eq!(word_at(&bytes, 4), 540, "the frame height");
    assert_eq!(word_at(&bytes, 8), 1920, "the target width");
    assert_eq!(word_at(&bytes, 12), 1080, "the target height");
  }

  #[test]
  fn a_plain_frame_with_a_world_sets_the_world_flag_alone() {
    let bytes = known().to_bytes();
    assert_eq!(word_at(&bytes, 16), 0, "no wobble");
    assert_eq!(word_at(&bytes, 20), 0, "no ripple");
    assert_eq!(word_at(&bytes, 24), 0, "no tint");
    assert_eq!(word_at(&bytes, 28), 1, "the frame drew a world");
    assert!(bytes[32..64].iter().all(|&b| b == 0), "no background");
  }

  #[test]
  fn each_effect_has_a_flag_of_its_own() {
    let wobble = PresentUniform {
      warps: (true, false),
      ..known()
    };
    let ripple = PresentUniform {
      warps: (false, true),
      ..known()
    };
    let tint = PresentUniform {
      tint: true,
      ..known()
    };
    let flags = |uniform: PresentUniform| {
      let bytes = uniform.to_bytes();
      [16, 20, 24, 28].map(|at| word_at(&bytes, at))
    };
    assert_eq!(flags(wobble), [1, 0, 0, 1]);
    assert_eq!(flags(ripple), [0, 1, 0, 1]);
    assert_eq!(flags(tint), [0, 0, 1, 1]);
  }

  #[test]
  fn a_frame_with_no_world_sends_its_background_as_bytes() {
    let uniform = PresentUniform {
      frame: (8, 6),
      window: (8, 6),
      background: Some(Rgb::from_hex(0x33_66_FF)),
      ..known()
    };
    let bytes = uniform.to_bytes();
    assert_eq!(word_at(&bytes, 0), 8);
    assert_eq!(word_at(&bytes, 12), 6);
    assert_eq!(word_at(&bytes, 28), 0, "no world was drawn");
    assert_eq!(word_at(&bytes, 32), 0x33, "red");
    assert_eq!(word_at(&bytes, 36), 0x66, "green");
    assert_eq!(word_at(&bytes, 40), 0xFF, "blue");
    assert_eq!(word_at(&bytes, 44), 255, "opaque");
  }
}
