//! WorldType: what land the Overworld of a world is made of (R665).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::flat_preset::FlatPreset;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The stored code of the normal world. The others are those of the
/// presets (`FlatPreset::code`).
const NORMAL_CODE: u8 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The world type that a player chooses when he creates a world, saved with
/// the level (the playtest report of 2026-12-28, issue 13; R665).
///
/// It decides the land of the Overworld. The other dimensions are the same
/// in every type, but for the sanctuaries of the Nether: they are the other
/// half of the strongholds, and a superflat world has neither.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldType {
  /// The land that the seed makes.
  Normal,
  /// Superflat: the same layers everywhere, with nothing on them or in
  /// them.
  Flat(FlatPreset),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WorldType {
  /// The name on the Create New World screen.
  pub fn name(self) -> &'static str {
    match self {
      WorldType::Normal => "Normal",
      WorldType::Flat(_) => "Superflat",
    }
  }

  /// The preset of a superflat world, or `None`.
  pub fn flat(self) -> Option<FlatPreset> {
    match self {
      WorldType::Normal => None,
      WorldType::Flat(preset) => Some(preset),
    }
  }

  /// The stored code.
  fn code(self) -> u8 {
    match self {
      WorldType::Normal => NORMAL_CODE,
      WorldType::Flat(preset) => preset.code(),
    }
  }
}

impl Codec for WorldType {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(self.code());
  }

  fn decode(r: &mut BinReader<'_>) -> Result<WorldType, CodecError> {
    let code = r.u8()?;
    if code == NORMAL_CODE {
      return Ok(WorldType::Normal);
    }
    FlatPreset::from_code(code)
      .map(WorldType::Flat)
      .ok_or(CodecError::InvalidValue {
        what: "world type",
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

  /// The bytes of `t`.
  fn bytes_of(t: WorldType) -> Vec<u8> {
    let mut w = BinWriter::new();
    t.encode(&mut w);
    w.into_bytes()
  }

  #[test]
  fn r665_the_codes_never_change() {
    // They stand in the saves.
    assert_eq!(bytes_of(WorldType::Normal), [0]);
    let flat = |p: FlatPreset| bytes_of(WorldType::Flat(p));
    assert_eq!(flat(FlatPreset::CLASSIC), [1]);
    assert_eq!(flat(FlatPreset::REDSTONE_READY), [2]);
  }

  #[test]
  fn r665_a_type_round_trips_and_an_unknown_one_is_refused() {
    let flat = FlatPreset::ALL.map(WorldType::Flat);
    for t in flat.into_iter().chain([WorldType::Normal]) {
      let bytes = bytes_of(t);
      let mut r = BinReader::new(&bytes);
      assert_eq!(WorldType::decode(&mut r), Ok(t));
      r.finish().expect("no trailing bytes");
      assert_eq!(t.flat().is_some(), t.name() == "Superflat");
    }
    let mut r = BinReader::new(&[250]);
    assert!(matches!(
      WorldType::decode(&mut r),
      Err(CodecError::InvalidValue { value: 250, .. })
    ));
  }
}
