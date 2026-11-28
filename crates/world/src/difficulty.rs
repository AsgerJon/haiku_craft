//! Difficulty: the four difficulty levels (Spec 9.11).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A difficulty level, numbered 0 to 3 (Spec 9.11 (L4183); R40).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Difficulty {
  /// 0: no hostile mobs, no hunger drain.
  Peaceful,
  /// 1: hostile mobs deal less damage.
  Easy,
  /// 2: the default (Spec 1.10.1 (L344)).
  Normal,
  /// 3: hostile mobs deal more damage.
  Hard,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Difficulty {
  /// Every level in id order.
  /// Variant table, exempt from C7 (R85).
  const ALL: [Difficulty; 4] = [
    Difficulty::Peaceful,
    Difficulty::Easy,
    Difficulty::Normal,
    Difficulty::Hard,
  ];

  /// The numeric level: Peaceful 0, Easy 1, Normal 2, Hard 3.
  pub fn id(self) -> u8 {
    match self {
      Difficulty::Peaceful => 0,
      Difficulty::Easy => 1,
      Difficulty::Normal => 2,
      Difficulty::Hard => 3,
    }
  }

  /// The level with numeric id `id`, or `None` above 3.
  pub fn from_id(id: u8) -> Option<Difficulty> {
    Difficulty::ALL.into_iter().find(|d| d.id() == id)
  }

  /// The lowercase name the difficulty command takes.
  pub fn name(self) -> &'static str {
    match self {
      Difficulty::Peaceful => "peaceful",
      Difficulty::Easy => "easy",
      Difficulty::Normal => "normal",
      Difficulty::Hard => "hard",
    }
  }

  /// The level named `n` (lowercase), or `None`.
  pub fn from_name(n: &str) -> Option<Difficulty> {
    Difficulty::ALL.into_iter().find(|d| d.name() == n)
  }
}

impl Codec for Difficulty {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(self.id());
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Difficulty, CodecError> {
    let id = r.u8()?;
    Difficulty::from_id(id).ok_or(CodecError::InvalidValue {
      what: "difficulty",
      value: u64::from(id),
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
  fn spec_9_11_levels_are_numbered_0_to_3() {
    assert_eq!(Difficulty::Peaceful.id(), 0);
    assert_eq!(Difficulty::Easy.id(), 1);
    assert_eq!(Difficulty::Normal.id(), 2);
    assert_eq!(Difficulty::Hard.id(), 3);
    assert_eq!(Difficulty::from_id(4), None);
    for d in Difficulty::ALL {
      assert_eq!(Difficulty::from_id(d.id()), Some(d));
      assert_eq!(Difficulty::from_name(d.name()), Some(d));
    }
    assert_eq!(Difficulty::from_name("Hard"), None);
  }

  #[test]
  fn codec_round_trip_and_rejects_bad_ids() {
    for d in Difficulty::ALL {
      let mut w = BinWriter::new();
      d.encode(&mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      assert_eq!(Difficulty::decode(&mut r), Ok(d));
    }
    let mut r = BinReader::new(&[9]);
    assert!(matches!(
      Difficulty::decode(&mut r),
      Err(CodecError::InvalidValue { value: 9, .. })
    ));
  }
}
