//! The villager's own state on a creature: making it, reading it, and
//! taking it from a save (villager document, section 4; R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ContentCodec, DecodeContext, MobKind};
use haiku_core::{BinReader, CodecError};

use super::Mob;
use crate::entity::encode_index;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Field name for the state of a villager on another creature.
const KIND_FIELD: &str = "villager state on a creature of the save slot";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// The state a new creature of `kind` starts with: that of a villager
  /// that has no biome type yet, for a zombie villager too, and none for
  /// every other kind. It draws no
  /// random number, so the rolls of `Mob::new` keep their places.
  pub(super) fn fresh_villager(kind: MobKind) -> Option<Box<Villager>> {
    Villager::kept_by(kind).then(|| Box::new(Villager::unsettled()))
  }

  /// What only a villager has: its biome type, job, trades and places. A
  /// zombie villager keeps it (villager document, 13.4; R576). `None` for
  /// every other kind.
  pub fn villager(&self) -> Option<&Villager> {
    self.villager.as_deref()
  }

  /// Reads the state that `Villager::encode` wrote, onto this creature.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, a value outside its range, or a
  /// creature of a kind that keeps no such state.
  pub(crate) fn decode_villager(
    &mut self,
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<(), CodecError> {
    let state = Villager::decode(r, ctx)?;
    if !Villager::kept_by(self.kind) {
      let slot = encode_index(&MobKind::SAVE_SLOTS, &Some(self.kind));
      return Err(CodecError::InvalidValue {
        what: KIND_FIELD,
        value: u64::from(slot),
      });
    }
    self.villager = Some(Box::new(state));
    Ok(())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
