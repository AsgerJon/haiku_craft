//! StonePatch: what the stones of one chunk of the stage have gone through
//! (docs/dragon_design.md, 11.1; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::TowerLook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What was done to a chunk of the stage, one bit for each thing. The
/// default is a chunk to which nothing was done. The bits are written to
/// disk (APPROX, our own): 0 to 5 the sixths of its tower that are struck,
/// 6 `BLOWN`, 7 `RAISED`, 8 `RAZED`, 9 `MIXED`, 10 `ANEW`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StonePatch(pub u16);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StonePatch {
  /// The six bits of the sixths that the dragon has struck down.
  pub const STRUCK: u16 = 63;

  /// The crystal of its tower has blown up.
  pub const BLOWN: u16 = 1 << 6;

  /// The stage was written into it.
  pub const RAISED: u16 = 1 << 7;

  /// The stage was taken out of it again.
  pub const RAZED: u16 = 1 << 8;

  /// Something of a player's lay there before it was raised.
  pub const MIXED: u16 = 1 << 9;

  /// It is to be razed and then raised (the command `dragon reset`).
  pub const ANEW: u16 = 1 << 10;

  /// Whether all of `bits` are set.
  pub fn has(self, bits: u16) -> bool {
    self.0 & bits == bits
  }

  /// The look of its tower that its stones have.
  pub fn look(self) -> TowerLook {
    TowerLook {
      blown: self.has(StonePatch::BLOWN),
      struck: (self.0 & StonePatch::STRUCK) as u8,
    }
  }

  /// This patch, with the stones of its tower as `look` has them.
  pub fn with_look(self, look: TowerLook) -> StonePatch {
    let rest = self.0 & !(StonePatch::STRUCK | StonePatch::BLOWN);
    let blown = if look.blown { StonePatch::BLOWN } else { 0 };
    let struck = u16::from(look.struck) & StonePatch::STRUCK;
    StonePatch(rest | blown | struck)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r640_the_bits_of_a_patch_stand_apart() {
    let bits = [
      StonePatch::STRUCK,
      StonePatch::BLOWN,
      StonePatch::RAISED,
      StonePatch::RAZED,
      StonePatch::MIXED,
      StonePatch::ANEW,
    ];
    assert_eq!(bits, [63, 64, 128, 256, 512, 1024]);
    assert_eq!(bits.iter().sum::<u16>(), 2047, "no bit twice");
    assert!(StonePatch(2047).has(StonePatch::MIXED));
    assert!(!StonePatch(2047 - 512).has(StonePatch::MIXED));
  }

  #[test]
  fn r640_a_patch_keeps_the_look_of_its_tower() {
    let raised = StonePatch(StonePatch::RAISED | StonePatch::MIXED);
    assert_eq!(raised.look(), TowerLook::default());
    let torn = TowerLook {
      blown: true,
      struck: 0b10_0001,
    };
    for look in [torn, TowerLook::RUIN, TowerLook::default()] {
      let patch = raised.with_look(look);
      assert_eq!(patch.look(), look);
      assert!(patch.has(StonePatch::RAISED | StonePatch::MIXED));
      assert_eq!(patch.with_look(torn), raised.with_look(torn));
    }
  }
}
