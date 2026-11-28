//! Flammability: how readily fire spreads to and consumes a block.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The ignite and burn odds of a flammable block (Spec 4.1.5, 5.5.3).
///
/// A block without a `Flammability` never burns (L1496). The pairs of
/// (L1485-L1495) are the associated constants, so rows name them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Flammability {
  /// Encouragement: how readily neighbouring fire spreads here.
  pub ignite: u8,
  /// Burn chance: how readily fire consumes the block.
  pub burn: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Flammability {
  /// 5 / 20: planks and their slabs, stairs, fences, gates (L1485).
  pub const PLANKS: Flammability = Flammability {
    ignite: 5,
    burn: 20,
  };

  /// 5 / 5: logs, woods, stripped forms, Block of Coal (L1486).
  pub const LOGS: Flammability = Flammability { ignite: 5, burn: 5 };

  /// 30 / 60: leaves and wool (L1487).
  pub const LEAVES: Flammability = Flammability {
    ignite: 30,
    burn: 60,
  };

  /// 60 / 20: carpets and Hay Bale (L1488).
  pub const CARPET: Flammability = Flammability {
    ignite: 60,
    burn: 20,
  };

  /// 30 / 20: Bookshelf (L1489).
  pub const BOOKSHELF: Flammability = Flammability {
    ignite: 30,
    burn: 20,
  };

  /// 15 / 100: TNT and Vine (L1491).
  pub const TNT: Flammability = Flammability {
    ignite: 15,
    burn: 100,
  };

  /// 60 / 100: grasses, ferns, flowers, dead bush, bushes, Leaf Litter,
  /// Sweet Berry Bush (L1492).
  pub const PLANTS: Flammability = Flammability {
    ignite: 60,
    burn: 100,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_4_1_5_planks_are_5_over_20() {
    assert_eq!(
      Flammability::PLANKS,
      Flammability {
        ignite: 5,
        burn: 20
      }
    );
  }
}
