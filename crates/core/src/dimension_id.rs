//! DimensionId: which dimension a place is in (Spec 1.2, 1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{BinReader, BinWriter, Codec, CodecError, DimensionType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Field name for an unknown dimension code (architecture section 7,
/// R249).
const DIMENSION_FIELD: &str = "dimension";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The dimensions the game knows: the Overworld and the Nether (Spec
/// 1.2.1, 1.2.2, R249), and the End (Spec 1.2.3, R390). Only the End's
/// rules are built; its terrain, portal, and sky are gaps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DimensionId {
  /// The Overworld (Spec 1.2.1).
  Overworld,
  /// The Nether (Spec 1.2.2).
  Nether,
  /// The End (Spec 1.2.3, R390).
  End,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DimensionId {
  /// Every dimension, in code order.
  pub const ALL: [DimensionId; 3] = [
    DimensionId::Overworld,
    DimensionId::Nether,
    DimensionId::End,
  ];

  /// The rules of the dimension.
  pub fn dimension_type(self) -> DimensionType {
    match self {
      DimensionId::Overworld => DimensionType::OVERWORLD,
      DimensionId::Nether => DimensionType::NETHER,
      DimensionId::End => DimensionType::END,
    }
  }

  /// The folder of the dimension's storage in a world folder
  /// (architecture section 7, R249).
  pub fn folder(self) -> &'static str {
    match self {
      DimensionId::Overworld => "overworld",
      DimensionId::Nether => "the_nether",
      // APPROX: the Nether's R249 name pattern; the spec's list at
      // [L5253] writes "end" and gives no folder name.
      DimensionId::End => "the_end",
    }
  }

  /// The name shown on the debug screen.
  pub fn display_name(self) -> &'static str {
    match self {
      DimensionId::Overworld => "Overworld",
      DimensionId::Nether => "The Nether",
      DimensionId::End => "The End",
    }
  }

  /// The dimension a Nether Portal leads to from this one (Spec 1.3.1).
  pub fn portal_target(self) -> DimensionId {
    match self {
      DimensionId::Overworld => DimensionId::Nether,
      DimensionId::Nether => DimensionId::Overworld,
      // The exit portal returns the player to the world (Spec 1.3.6).
      // APPROX: "the world" is read as the Overworld, the only dimension
      // that holds the world spawn point (Spec 1.1.3 [L77]).
      DimensionId::End => DimensionId::Overworld,
    }
  }

  /// The stored code: Overworld 0, Nether 1, End 2 (APPROX: the next code
  /// after R249's two; no spec value).
  pub fn code(self) -> u8 {
    match self {
      DimensionId::Overworld => 0,
      DimensionId::Nether => 1,
      DimensionId::End => 2,
    }
  }

  /// The dimension stored as `code`, or `None`.
  pub fn from_code(code: u8) -> Option<DimensionId> {
    DimensionId::ALL.into_iter().find(|d| d.code() == code)
  }
}

impl Codec for DimensionId {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(self.code());
  }

  fn decode(r: &mut BinReader<'_>) -> Result<DimensionId, CodecError> {
    let code = r.u8()?;
    DimensionId::from_code(code).ok_or(CodecError::InvalidValue {
      what: DIMENSION_FIELD,
      value: u64::from(code),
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
  fn r249_codes_round_trip_and_reject_unknown() {
    for d in DimensionId::ALL {
      let mut w = BinWriter::new();
      d.encode(&mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      assert_eq!(DimensionId::decode(&mut r), Ok(d));
    }
    let bytes = [7_u8];
    let mut r = BinReader::new(&bytes);
    assert!(DimensionId::decode(&mut r).is_err());
  }

  #[test]
  fn spec_1_3_1_a_nether_portal_links_the_overworld_and_the_nether() {
    assert_eq!(DimensionId::Overworld.portal_target(), DimensionId::Nether);
    assert_eq!(DimensionId::Nether.portal_target(), DimensionId::Overworld);
  }

  #[test]
  fn each_id_has_its_own_rules_and_folder() {
    assert_eq!(DimensionId::Nether.dimension_type(), DimensionType::NETHER);
    assert_ne!(
      DimensionId::Overworld.folder(),
      DimensionId::Nether.folder()
    );
  }

  #[test]
  fn r390_the_end_is_listed_once_with_code_2_and_its_rules() {
    assert_eq!(DimensionId::ALL.len(), 3);
    assert_eq!(
      DimensionId::ALL.iter().filter(|d| **d == DimensionId::End).count(),
      1
    );
    assert_eq!(DimensionId::End.code(), 2);
    assert_eq!(DimensionId::from_code(2), Some(DimensionId::End));
    assert_eq!(DimensionId::End.dimension_type(), DimensionType::END);
    assert_eq!(DimensionId::End.folder(), "the_end");
    assert_eq!(DimensionId::End.display_name(), "The End");
  }

  #[test]
  fn r390_the_end_exit_portal_returns_to_the_overworld() {
    assert_eq!(DimensionId::End.portal_target(), DimensionId::Overworld);
  }
}
