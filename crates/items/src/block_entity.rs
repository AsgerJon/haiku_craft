//! BlockEntity: chest or furnace contents.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ContentCodec, DecodeContext};
use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{Container, Furnace};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Disk tag of a chest record: 0 in the block entity record of the
/// crate README's Disk layout note (decision R83).
const CHEST_TAG: u8 = 0;

/// Disk tag of a furnace record: 1 in the block entity record of the
/// crate README's Disk layout note (decision R83).
const FURNACE_TAG: u8 = 1;

/// Field name for an unknown block entity tag (crate README, Disk
/// layout; decision R83).
const TAG_FIELD: &str = "block entity tag";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The item state a block keeps beside its block state (architecture
/// 4.10; Spec 4.4.12, 7.4.1).
#[derive(Clone, Debug, PartialEq)]
pub enum BlockEntity {
  /// A chest's 27 slots; a large chest is two of these.
  Chest(Container),
  /// A Furnace, Blast Furnace, or Smoker.
  Furnace(Furnace),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ContentCodec for BlockEntity {
  fn encode(&self, w: &mut BinWriter, content: &Content) {
    match self {
      BlockEntity::Chest(chest) => {
        w.u8(CHEST_TAG);
        chest.encode(w, content);
      }
      BlockEntity::Furnace(furnace) => {
        w.u8(FURNACE_TAG);
        furnace.encode(w, content);
      }
    }
  }

  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<BlockEntity, CodecError> {
    match r.u8()? {
      CHEST_TAG => Ok(BlockEntity::Chest(Container::decode(r, ctx)?)),
      FURNACE_TAG => Ok(BlockEntity::Furnace(Furnace::decode(r, ctx)?)),
      tag => Err(CodecError::InvalidValue {
        what: TAG_FIELD,
        value: u64::from(tag),
      }),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ItemStack;
  use haiku_content::{CookingStation, ItemKind};

  fn content() -> &'static Content {
    Content::get()
  }

  fn round_trip(e: &BlockEntity) -> BlockEntity {
    let c = content();
    let mut w = BinWriter::new();
    e.encode(&mut w, c);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let out = BlockEntity::decode(&mut r, &mut ctx).expect("decodes");
    r.finish().expect("no trailing bytes");
    out
  }

  #[test]
  fn chest_round_trips() {
    let c = content();
    let mut chest = Container::new(27);
    *chest.slot_mut(13) = Some(ItemStack::of(ItemKind::Diamond, 5, c));
    let e = BlockEntity::Chest(chest);
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn furnace_round_trips() {
    let c = content();
    let mut f = Furnace::new(CookingStation::BlastFurnace);
    f.fuel = Some(ItemStack::of(ItemKind::Charcoal, 9, c));
    f.burn_left = 12;
    f.burn_total = 800;
    let e = BlockEntity::Furnace(f);
    assert_eq!(round_trip(&e), e);
  }

  #[test]
  fn unknown_items_in_a_chest_are_reported() {
    let c = content();
    let mut w = BinWriter::new();
    w.u8(CHEST_TAG);
    w.u32(2);
    w.bool(true);
    w.str("resin_clump");
    w.u8(3);
    w.u16(0);
    w.bool(false);
    w.bool(false);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(c);
    let e = BlockEntity::decode(&mut r, &mut ctx).expect("decodes");
    assert_eq!(e, BlockEntity::Chest(Container::new(2)));
    assert_eq!(ctx.unknown_items, vec!["resin_clump".to_string()]);
  }

  #[test]
  fn decode_rejects_unknown_tags() {
    let bytes = [7_u8];
    let mut r = BinReader::new(&bytes);
    let mut ctx = DecodeContext::new(content());
    assert_eq!(
      BlockEntity::decode(&mut r, &mut ctx),
      Err(CodecError::InvalidValue {
        what: TAG_FIELD,
        value: 7,
      })
    );
  }
}
