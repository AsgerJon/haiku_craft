//! TallyInk: one letter of the art of the gates before the challenge rooms,
//! with its colours (docs/challenge_gates_design.md, 4; R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::tally_look::TallyLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The stuffs of which the marks are made: these flash when a fight is won
/// (`MARKS` of the program that drew the art).
const MARK_STUFFS: [&str; 6] =
  ["chalk", "lamp", "blade", "glass", "mark", "cut"];

/// The alpha of a texel that is there.
const OPAQUE: u32 = 0xFF00_0000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A letter of the art. The colours are 0xRRGGBB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TallyInk {
  /// The letter that stands for it in the rows of the parts.
  pub(crate) letter: u8,
  /// Its colour where it does not shine, in the light of the place.
  pub(crate) dull: u32,
  /// Its colour in each `TallyLook`, or None where it does not shine then.
  pub(crate) shine: [Option<u32>; 3],
  /// What it stands for, as `chalk`.
  pub(crate) stuff: &'static str,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyInk {
  /// The texel of the ink, 0xAARRGGBB, on the layer `look`, or on the dull
  /// picture for None. It is clear on a layer on which it does not shine.
  pub(crate) fn texel(&self, look: Option<TallyLook>) -> u32 {
    let colour = match look {
      Some(look) => self.shine[look.index()],
      None => Some(self.dull),
    };
    colour.map_or(0, |rgb| OPAQUE | rgb)
  }

  /// Whether the marks of a gate are made of it.
  pub(crate) fn is_mark(&self) -> bool {
    MARK_STUFFS.contains(&self.stuff)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_an_ink_is_clear_where_it_does_not_shine() {
    let ink = TallyInk {
      letter: b'a',
      dull: 0x00_00_00,
      shine: [None, Some(0x12_34_56), Some(0xFF_00_00)],
      stuff: "eye",
    };
    assert_eq!(ink.texel(None), 0xFF00_0000, "black, and no hole");
    assert_eq!(ink.texel(Some(TallyLook::Rest)), 0);
    assert_eq!(ink.texel(Some(TallyLook::Calm)), 0xFF12_3456);
    assert_eq!(ink.texel(Some(TallyLook::Wave)), 0xFFFF_0000);
    assert!(!ink.is_mark());
    assert!(TallyInk { stuff: "cut", ..ink }.is_mark());
  }
}
