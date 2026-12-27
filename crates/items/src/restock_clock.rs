//! RestockClock: when a villager restocks (villager document, 10.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError};

use crate::RestockStep;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Restocks a villager makes in one period (10.5).
const MAX_RESTOCKS: u8 = 2;

/// Ticks after the last restock when a new period begins (10.5).
const PERIOD_TICKS: u64 = 12_000;

/// Ticks from the first restock of a period to the second (10.5).
const RESTOCK_GAP_TICKS: u64 = 2_400;

/// Field name for more restocks in a period than a villager makes.
const MADE_FIELD: &str = "restocks of a period";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The restocks of one villager over time (villager document, 10.5; R573).
///
/// A pure state machine: the caller looks at it whenever the villager is
/// at its job site, and does what the returned `RestockStep` says. It
/// knows two times. `now` is the game time in ticks, which only ever
/// grows, and `day` is the number of the day on the world's clock, which
/// jumps ahead when the players sleep.
///
/// APPROX: a villager that nobody looked at for several days begins one
/// new period at the next look, not one for each day, since the document
/// does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RestockClock {
  /// The restocks made in the current period.
  made: u8,
  /// The game time of the last restock, or `None` before the first.
  last: Option<u64>,
  /// The day of the last look, or `None` before the first.
  day: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RestockClock {
  /// The clock of a new villager: no restock and no day seen.
  pub fn new() -> RestockClock {
    RestockClock::default()
  }

  /// The restocks made in the current period, 0 to 2.
  pub fn made(&self) -> u8 {
    self.made
  }

  /// The game time of the last restock, or `None` before the first.
  pub fn last(&self) -> Option<u64> {
    self.last
  }

  /// One look at the clock at game time `now` on day `day`, with `taken`
  /// telling whether an offer has a taken count above 0 (10.5).
  ///
  /// A new period begins when the day is another one than at the last
  /// look, or 12,000 ticks after the last restock of the current period.
  /// The restocks the old period lacked are missed ones, and making them
  /// up sets every taken count to 0, so no restock follows in the same
  /// look. Otherwise the first restock of a period is allowed at any time,
  /// the second from 2,400 ticks after it, and a third is refused.
  ///
  /// APPROX: a period without a restock ends with its day only, since the
  /// document counts the 12,000 ticks from a restock.
  pub fn look(&mut self, now: u64, day: u64, taken: bool) -> RestockStep {
    let since = self.last.map(|last| now.saturating_sub(last));
    let worn_out =
      self.made > 0 && since.is_some_and(|ticks| ticks >= PERIOD_TICKS);
    let new_day = self.day.is_some_and(|seen| seen != day);
    self.day = Some(day);
    let mut missed = 0;
    if worn_out || new_day {
      missed = MAX_RESTOCKS - self.made;
      self.made = 0;
    }
    let spaced = since.is_some_and(|ticks| ticks >= RESTOCK_GAP_TICKS);
    let allowed =
      self.made == 0 || (self.made < MAX_RESTOCKS && spaced);
    let restock = missed == 0 && taken && allowed;
    if restock {
      self.made += 1;
      self.last = Some(now);
    }
    RestockStep { missed, restock }
  }

  /// Writes the clock: the restocks made, then the two optional times.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.u8(self.made);
    for time in [self.last, self.day] {
      w.bool(time.is_some());
      if let Some(ticks) = time {
        w.u64(ticks);
      }
    }
  }

  /// Reads the clock that `encode` wrote.
  ///
  /// # Errors
  ///
  /// Any reader error; `InvalidValue` for more restocks than two.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<RestockClock, CodecError> {
    let made = r.u8()?;
    if made > MAX_RESTOCKS {
      return Err(CodecError::InvalidValue {
        what: MADE_FIELD,
        value: u64::from(made),
      });
    }
    let last = if r.bool()? { Some(r.u64()?) } else { None };
    let day = if r.bool()? { Some(r.u64()?) } else { None };
    Ok(RestockClock { made, last, day })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The step that only restocks.
  const RESTOCK: RestockStep = RestockStep {
    missed: 0,
    restock: true,
  };

  /// The step that does nothing.
  const WAIT: RestockStep = RestockStep {
    missed: 0,
    restock: false,
  };

  /// The step that makes up `missed` restocks.
  fn made_up(missed: u8) -> RestockStep {
    RestockStep {
      missed,
      restock: false,
    }
  }

  #[test]
  fn r573_a_restock_needs_a_taken_offer() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(100, 0, false), WAIT);
    assert_eq!(clock.look(200, 0, true), RESTOCK);
    assert_eq!((clock.made(), clock.last()), (1, Some(200)));
  }

  #[test]
  fn r573_the_second_restock_waits_2400_ticks_and_a_third_is_refused() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(1_000, 0, true), RESTOCK);
    assert_eq!(clock.look(3_399, 0, true), WAIT);
    assert_eq!(clock.look(3_400, 0, true), RESTOCK);
    assert_eq!(clock.look(9_000, 0, true), WAIT, "a third is refused");
    assert_eq!(clock.look(15_399, 0, true), WAIT);
    // 12,000 ticks after the last restock a new period begins. The old
    // one had both restocks, so nothing is made up.
    assert_eq!(clock.look(15_400, 0, true), RESTOCK);
    assert_eq!(clock.made(), 1);
  }

  #[test]
  fn r573_a_new_day_begins_a_period_and_makes_up_the_missing_restocks() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(2_000, 0, true), RESTOCK);
    // One restock on day 0: one is missing. The making up empties the
    // taken counts, so the first restock of day 1 comes at a later look.
    assert_eq!(clock.look(10_000, 1, true), made_up(1));
    assert_eq!(clock.made(), 0);
    assert_eq!(clock.look(10_020, 1, true), RESTOCK);
  }

  #[test]
  fn r573_a_new_villager_misses_two_restocks_on_its_second_day() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(5_000, 0, false), WAIT);
    assert_eq!(clock.look(20_000, 0, false), WAIT, "still the first day");
    assert_eq!(clock.look(24_000, 1, false), made_up(2));
    assert_eq!(clock.look(24_100, 1, false), WAIT, "once for a period");
  }

  #[test]
  fn r573_a_long_absence_is_one_new_period() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(1_000, 0, true), RESTOCK);
    assert_eq!(clock.look(240_000, 10, true), made_up(1));
  }

  #[test]
  fn r573_the_period_ends_12000_ticks_after_a_single_restock() {
    let mut clock = RestockClock::new();
    assert_eq!(clock.look(1_000, 0, true), RESTOCK);
    assert_eq!(clock.look(13_000, 0, false), made_up(1));
    assert_eq!(clock.look(14_000, 0, false), WAIT, "it began only once");
  }

  #[test]
  fn r573_the_clock_round_trips() {
    let mut clock = RestockClock::new();
    for step in 0..2 {
      let mut w = BinWriter::new();
      clock.encode(&mut w);
      let bytes = w.into_bytes();
      let mut r = BinReader::new(&bytes);
      assert_eq!(RestockClock::decode(&mut r), Ok(clock), "step {step}");
      assert_eq!(r.finish(), Ok(()));
      clock.look(7_000, 3, true);
    }
    let mut r = BinReader::new(&[3, 0, 0]);
    assert_eq!(
      RestockClock::decode(&mut r),
      Err(CodecError::InvalidValue {
        what: MADE_FIELD,
        value: 3,
      })
    );
  }
}
