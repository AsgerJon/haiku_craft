//! EndRecord: what the world remembers of its End ships and their harbour.
//!
//! It is one optional field of the level (docs/end_ship_design.md, 4.3,
//! 4.4 and 6.2; R604): the ship that is away, the sites that were looked
//! through, and the chunks of the harbour that were written. No place in it
//! depends on where a ship is seen, so no mixture of old and new files can
//! cut a ship or double her chests.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, CodecError};

use crate::voyage::Voyage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the level keeps of the End ships. A world without any keeps the
/// default, which is not written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndRecord {
  /// The ship that is away from her pier, or about to leave.
  pub voyage: Option<Voyage>,
  /// The sites whose land has been looked through, by id: true for a ship
  /// that lies there, false for a site where a player has built.
  pub sites: Vec<(ChunkPos, bool)>,
  /// The chunks of the harbour whose part has been written.
  pub harbour: Vec<ChunkPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EndRecord {
  /// Whether a ship lies at the site `id`; `None` while nobody has looked.
  pub fn site(&self, id: ChunkPos) -> Option<bool> {
    self.sites.iter().find(|(at, _)| *at == id).map(|(_, open)| *open)
  }

  /// Whether there is nothing to write.
  pub fn is_empty(&self) -> bool {
    *self == EndRecord::default()
  }
}

impl Codec for EndRecord {
  fn encode(&self, w: &mut BinWriter) {
    w.bool(self.voyage.is_some());
    if let Some(voyage) = &self.voyage {
      Codec::encode(voyage, w);
    }
    w.u32(count_of(self.sites.len()));
    for (id, open) in &self.sites {
      w.i32(id.x);
      w.i32(id.z);
      w.bool(*open);
    }
    w.u32(count_of(self.harbour.len()));
    for chunk in &self.harbour {
      w.i32(chunk.x);
      w.i32(chunk.z);
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<EndRecord, CodecError> {
    let voyage = if r.bool()? {
      Some(<Voyage as Codec>::decode(r)?)
    } else {
      None
    };
    let mut sites = Vec::new();
    for _ in 0..r.u32()? {
      sites.push((ChunkPos::new(r.i32()?, r.i32()?), r.bool()?));
    }
    let mut harbour = Vec::new();
    for _ in 0..r.u32()? {
      harbour.push(ChunkPos::new(r.i32()?, r.i32()?));
    }
    Ok(EndRecord {
      voyage,
      sites,
      harbour,
    })
  }
}

/// A count as the `u32` the record stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_of(n: usize) -> u32 {
  u32::try_from(n).expect("the End record holds fewer than 2^32 entries")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::voyage::VoyageStage;

  /// The bytes of `record`.
  fn bytes_of(record: &EndRecord) -> Vec<u8> {
    let mut w = BinWriter::new();
    Codec::encode(record, &mut w);
    w.into_bytes()
  }

  /// The three parts of a record, each filled.
  fn parts() -> (Voyage, Vec<(ChunkPos, bool)>, Vec<ChunkPos>) {
    let voyage = Voyage {
      ship: ChunkPos::new(-1, 0),
      stage: VoyageStage::Sailing,
      clock: 40_007,
    };
    let sites =
      vec![(ChunkPos::new(-1, 0), true), (ChunkPos::new(4, -9), false)];
    let harbour = vec![ChunkPos::new(240, -31), ChunkPos::new(-250, 6)];
    (voyage, sites, harbour)
  }

  #[test]
  fn r604_every_mixture_of_a_record_reads_back() {
    let (voyage, sites, harbour) = parts();
    for mixture in 0..8 {
      let has = |part: i32| mixture & part != 0;
      let record = EndRecord {
        voyage: has(1).then_some(voyage),
        sites: if has(2) { sites.clone() } else { Vec::new() },
        harbour: if has(4) { harbour.clone() } else { Vec::new() },
      };
      assert_eq!(record.is_empty(), mixture == 0, "{record:?}");
      let bytes = bytes_of(&record);
      let mut r = BinReader::new(&bytes);
      let back = <EndRecord as Codec>::decode(&mut r).expect("decodes");
      r.finish().expect("no trailing bytes");
      assert_eq!(back, record);
    }
  }

  #[test]
  fn r604_a_record_that_is_cut_off_is_an_error() {
    let (voyage, sites, harbour) = parts();
    let record = EndRecord {
      voyage: Some(voyage),
      sites,
      harbour,
    };
    let bytes = bytes_of(&record);
    for end in 0..bytes.len() {
      let mut r = BinReader::new(&bytes[..end]);
      let back = <EndRecord as Codec>::decode(&mut r);
      assert!(back.is_err(), "{end} of {} bytes read", bytes.len());
    }
  }

  #[test]
  fn r604_a_site_is_open_or_refused_or_nobody_has_looked() {
    let record = EndRecord {
      sites: parts().1,
      ..EndRecord::default()
    };
    assert_eq!(record.site(ChunkPos::new(-1, 0)), Some(true));
    assert_eq!(record.site(ChunkPos::new(4, -9)), Some(false));
    assert_eq!(record.site(ChunkPos::new(0, 0)), None);
  }
}
