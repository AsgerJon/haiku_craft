//! CompassTarget: the Gatehouse door an Ender Compass is bound to (design
//! 6.4; R533).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, DimensionId,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The payload of a bound Ender Compass: the door of the Gatehouse of
/// the stronghold nearest to the keystone at the end of the ritual, and
/// the dimension that door is in (design 6.4; R533).
///
/// It rides on the item stack (`ItemStack::compass`), so the compass
/// stays bound when handed over, stored, dropped, picked up, and saved.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CompassTarget {
  /// The door of the Gatehouse (`StrongholdSite::door`, R529).
  pub door: BlockPos,
  /// The dimension the door is in. The ritual works in the Overworld
  /// only (APPROX, R533), so this is the Overworld for every compass the
  /// game makes; a needle read in any other dimension spins.
  pub dimension: DimensionId,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Codec for CompassTarget {
  fn encode(&self, w: &mut BinWriter) {
    self.dimension.encode(w);
    w.i32(self.door.x);
    w.i32(self.door.y);
    w.i32(self.door.z);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<CompassTarget, CodecError> {
    let dimension = DimensionId::decode(r)?;
    let (x, y, z) = (r.i32()?, r.i32()?, r.i32()?);
    Ok(CompassTarget {
      door: BlockPos::new(x, y, z),
      dimension,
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
  fn r533_a_target_round_trips() {
    let t = CompassTarget {
      door: BlockPos::new(-1280, 71, 4096),
      dimension: DimensionId::Overworld,
    };
    let mut w = BinWriter::new();
    t.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert_eq!(CompassTarget::decode(&mut r), Ok(t));
    r.finish().expect("nothing left");
  }

  #[test]
  fn r533_an_unknown_dimension_code_is_refused() {
    let mut w = BinWriter::new();
    w.u8(9);
    w.i32(0);
    w.i32(0);
    w.i32(0);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    assert!(CompassTarget::decode(&mut r).is_err());
  }
}
