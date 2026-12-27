//! Cure: the countdown of a zombie villager that is being cured (villager
//! document, 13.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError, Rng};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The shortest cure, in ticks, as long as nothing speeds it up (13.5, step
/// 3).
const SHORTEST: u32 = 3_600;

/// The longest cure, in ticks (13.5, step 3).
const LONGEST: u32 = 6_000;

/// Field name for a countdown outside 1 to `LONGEST`.
const TICKS_FIELD: &str = "ticks of a cure";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cure of a zombie villager (villager document, 13.5; R574). It begins
/// with a golden apple (`Mob::start_cure`), and the store counts it down
/// (`EntityStore::tick_cure`; R576).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cure {
  /// Ticks left, 1 to 6,000.
  pub(crate) ticks: u32,
  /// Whether the player used the golden apple, and so gets the gratitude
  /// of 9.1.
  pub(crate) by_player: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Cure {
  /// The cure that the player begins, with its random length (13.5, step 3;
  /// R576).
  pub(crate) fn begin(rng: &mut Rng) -> Cure {
    Cure {
      ticks: SHORTEST + rng.below(LONGEST - SHORTEST + 1),
      by_player: true,
    }
  }

  /// Writes the ticks left and who began the cure.
  pub(super) fn encode(&self, w: &mut BinWriter) {
    w.u32(self.ticks);
    w.bool(self.by_player);
  }

  /// Reads what `encode` wrote.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, or `InvalidValue` for a countdown
  /// outside 1 to 6,000 ticks.
  pub(super) fn decode(r: &mut BinReader<'_>) -> Result<Cure, CodecError> {
    let ticks = r.u32()?;
    if !(1..=LONGEST).contains(&ticks) {
      return Err(CodecError::InvalidValue {
        what: TICKS_FIELD,
        value: u64::from(ticks),
      });
    }
    let by_player = r.bool()?;
    Ok(Cure { ticks, by_player })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r576_a_cure_takes_3600_to_6000_ticks() {
    // Villager document 13.5, step 3.
    let mut rng = Rng::new(5);
    let mut spread = (LONGEST, SHORTEST);
    for _ in 0..4_000 {
      let cure = Cure::begin(&mut rng);
      assert!((SHORTEST..=LONGEST).contains(&cure.ticks));
      assert!(cure.by_player);
      spread = (spread.0.min(cure.ticks), spread.1.max(cure.ticks));
    }
    assert!(spread.0 < 3_620 && spread.1 > 5_980, "{spread:?}");
  }
}
