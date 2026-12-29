//! Voyage: the End ship that is away from her pier, or about to leave.
//!
//! The level keeps one voyage at most (docs/end_ship_design.md, 4.1 and
//! 6.2; R604). Every other ship lies at her own pier and needs no word.
//! The clock counts sixteenths of a tick, since a ship slows down by
//! degrees when the land ahead of her is late.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks from the start of the loom to the moment the mooring lets go
/// (APPROX).
pub const WAKING_TICKS: u32 = 540;

/// The parts of one tick that `Voyage::clock` counts.
pub const CLOCK_PER_TICK: u32 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stage of a voyage. The codes are append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoyageStage {
  /// At her pier; the lamps come on.
  Waking,
  /// Under way.
  Sailing,
  /// At the quay of the harbour.
  Docked,
}

/// The one ship that is not simply moored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voyage {
  /// The id of her site.
  pub ship: ChunkPos,
  /// What she does.
  pub stage: VoyageStage,
  /// How long she has done it, in sixteenths of a tick.
  pub clock: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Voyage {
  /// The whole ticks of the stage that are over.
  pub fn ticks(&self) -> u32 {
    self.clock / CLOCK_PER_TICK
  }
}

impl Codec for Voyage {
  fn encode(&self, w: &mut BinWriter) {
    w.i32(self.ship.x);
    w.i32(self.ship.z);
    w.u8(match self.stage {
      VoyageStage::Waking => 0,
      VoyageStage::Sailing => 1,
      VoyageStage::Docked => 2,
    });
    w.u32(self.clock);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Voyage, CodecError> {
    let ship = ChunkPos::new(r.i32()?, r.i32()?);
    let stage = match r.u8()? {
      0 => VoyageStage::Waking,
      1 => VoyageStage::Sailing,
      2 => VoyageStage::Docked,
      other => {
        return Err(CodecError::InvalidValue {
          what: "voyage stage",
          value: u64::from(other),
        })
      }
    };
    Ok(Voyage {
      ship,
      stage,
      clock: r.u32()?,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The voyage of the ship (-3, 7) in `stage`, 1,234 ticks and a half on.
  fn voyage(stage: VoyageStage) -> Voyage {
    Voyage {
      ship: ChunkPos::new(-3, 7),
      stage,
      clock: 1_234 * CLOCK_PER_TICK + 8,
    }
  }

  /// The bytes of `voyage`.
  fn bytes_of(voyage: &Voyage) -> Vec<u8> {
    let mut w = BinWriter::new();
    Codec::encode(voyage, &mut w);
    w.into_bytes()
  }

  #[test]
  fn r604_a_voyage_reads_back_in_each_of_its_stages() {
    for (code, stage) in [
      (0, VoyageStage::Waking),
      (1, VoyageStage::Sailing),
      (2, VoyageStage::Docked),
    ] {
      let voyage = voyage(stage);
      let bytes = bytes_of(&voyage);
      // Two coordinates, the stage and the clock.
      assert_eq!(bytes.len(), 4 + 4 + 1 + 4, "{stage:?}");
      assert_eq!(bytes[8], code, "the code of {stage:?} stays");
      let mut r = BinReader::new(&bytes);
      let back = <Voyage as Codec>::decode(&mut r).expect("decodes");
      r.finish().expect("no trailing bytes");
      assert_eq!(back, voyage);
    }
  }

  #[test]
  fn r604_a_stage_without_a_name_is_an_error() {
    let mut bytes = bytes_of(&voyage(VoyageStage::Docked));
    bytes[8] = 3;
    let mut r = BinReader::new(&bytes);
    assert_eq!(
      <Voyage as Codec>::decode(&mut r),
      Err(CodecError::InvalidValue {
        what: "voyage stage",
        value: 3,
      })
    );
  }

  #[test]
  fn r604_the_clock_counts_the_ticks_that_are_over() {
    assert_eq!(voyage(VoyageStage::Sailing).ticks(), 1_234);
    let last = Voyage {
      clock: WAKING_TICKS * CLOCK_PER_TICK - 1,
      ..voyage(VoyageStage::Waking)
    };
    assert_eq!(last.ticks(), WAKING_TICKS - 1);
  }
}
