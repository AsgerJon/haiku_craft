//! DreamRecord: what the world remembers of the dreams of its player
//! (docs/aether_design.md, 9.1; R618).
//!
//! It is one optional field of the level. That `now` is set is the word of
//! the files that he dreams: whoever opens the world then opens the dream,
//! whatever dimension the level names, so a crash on the way into it leads
//! into the house and never past it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::dream_way::DreamWay;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The byte of `now` for one who does not dream. The numbers of `DreamWay`
/// begin after it.
const AWAKE: u8 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the level keeps of the dreams (R618). A world in which nobody has
/// dreamed keeps the default, which is not written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DreamRecord {
  /// How many dreams have begun, the one that goes on included.
  pub dreams: u32,
  /// How the dream began that goes on, `None` for one who is awake.
  pub now: Option<DreamWay>,
  /// The new wings that are owed to him, since his bag had no room for them
  /// when he fell asleep aboard. A loom makes nothing but a whole Elytra,
  /// so their number is enough.
  pub wings: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DreamRecord {
  /// Whether there is nothing to write.
  pub fn is_empty(&self) -> bool {
    *self == DreamRecord::default()
  }
}

impl Codec for DreamRecord {
  fn encode(&self, w: &mut BinWriter) {
    w.u32(self.dreams);
    w.u8(self.now.map_or(AWAKE, |way| way as u8));
    w.u8(self.wings);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<DreamRecord, CodecError> {
    Ok(DreamRecord {
      dreams: r.u32()?,
      now: way_of(r.u8()?)?,
      wings: r.u8()?,
    })
  }
}

/// The way that the byte `code` of the record stands for.
///
/// # Errors
///
/// `InvalidValue` for a number that no way has.
fn way_of(code: u8) -> Result<Option<DreamWay>, CodecError> {
  if code == AWAKE {
    return Ok(None);
  }
  [DreamWay::Bed, DreamWay::Ship, DreamWay::Command]
    .into_iter()
    .find(|way| *way as u8 == code)
    .map(Some)
    .ok_or(CodecError::InvalidValue {
      what: "way into a dream",
      value: u64::from(code),
    })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The bytes of `record`.
  fn bytes_of(record: &DreamRecord) -> Vec<u8> {
    let mut w = BinWriter::new();
    Codec::encode(record, &mut w);
    w.into_bytes()
  }

  /// The record that `bytes` begin with.
  fn read(bytes: &[u8]) -> Result<DreamRecord, CodecError> {
    let mut r = BinReader::new(bytes);
    let record = <DreamRecord as Codec>::decode(&mut r)?;
    r.finish()?;
    Ok(record)
  }

  #[test]
  fn r618_every_mixture_of_a_dream_record_reads_back() {
    let ways = [
      None,
      Some(DreamWay::Bed),
      Some(DreamWay::Ship),
      Some(DreamWay::Command),
    ];
    for dreams in [0, 1, u32::MAX] {
      for now in ways {
        for wings in [0, 1, u8::MAX] {
          let record = DreamRecord { dreams, now, wings };
          let nothing = dreams == 0 && now.is_none() && wings == 0;
          assert_eq!(record.is_empty(), nothing, "{record:?}");
          assert_eq!(read(&bytes_of(&record)), Ok(record));
        }
      }
    }
  }

  #[test]
  fn r618_a_dream_record_that_is_cut_off_is_an_error() {
    let record = DreamRecord {
      dreams: 7,
      now: Some(DreamWay::Ship),
      wings: 1,
    };
    let bytes = bytes_of(&record);
    assert_eq!(bytes, [0, 0, 0, 7, 2, 1]);
    for end in 0..bytes.len() {
      let back = read(&bytes[..end]);
      assert!(back.is_err(), "{end} of {} bytes read", bytes.len());
    }
  }

  #[test]
  fn r618_a_way_that_nobody_knows_is_an_error() {
    for code in 4..=u8::MAX {
      assert_eq!(
        read(&[0, 0, 0, 7, code, 1]),
        Err(CodecError::InvalidValue {
          what: "way into a dream",
          value: u64::from(code),
        })
      );
    }
  }
}
