//! Opinion: what one villager thinks of one player (villager document,
//! 9.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError};

use super::opinion_kind::OpinionKind;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Field name for a counter above the maximum of its kind.
const COUNTER_FIELD: &str = "opinion counter of a villager";

/// A counter below this is removed (villager document, 9.1, marked (V)
/// there).
const FORGET_BELOW: u8 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The five counters of one villager for one player (villager document,
/// 9.1; R574, R575).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Opinion {
  /// One counter for each kind, in the order of `OpinionKind::ALL`.
  counters: [u8; 5],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Opinion {
  /// Whether every counter is 0, as for a stranger.
  pub(super) fn is_blank(&self) -> bool {
    self.counters.iter().all(|&count| count == 0)
  }

  /// The counter of `kind`.
  pub fn value(&self, kind: OpinionKind) -> u8 {
    self.counters[index_of(kind)]
  }

  /// Raises the counter of `kind` by `points`, up to its maximum (9.1).
  pub(crate) fn raise(&mut self, kind: OpinionKind, points: u32) {
    let counter = &mut self.counters[index_of(kind)];
    let raised = u32::from(*counter)
      .saturating_add(points)
      .min(u32::from(kind.maximum()));
    *counter = u8::try_from(raised).expect("a maximum fits a byte");
  }

  /// The reputation: the sum of counter times weight, from -700 to 150
  /// (9.1; R575).
  pub fn reputation(&self) -> i32 {
    OpinionKind::ALL
      .into_iter()
      .map(|kind| i32::from(self.value(kind)) * kind.weight())
      .sum()
  }

  /// Takes the daily loss of `days` days off every counter (9.1; R575). A
  /// counter that comes below 2 is removed. A counter only falls, so the
  /// days can be counted in one step.
  pub(super) fn fade(&mut self, days: u64) {
    for (counter, kind) in self.counters.iter_mut().zip(OpinionKind::ALL) {
      let loss = u64::from(kind.daily_loss()).saturating_mul(days);
      let left = u64::from(*counter).saturating_sub(loss);
      let left = u8::try_from(left).expect("a loss leaves less");
      *counter = kept(left);
    }
  }

  /// Takes in what another villager thinks, as `word` was before the two
  /// began to talk: each counter that can be passed on is lowered by its
  /// loss, and the larger of it and the own one stays (9.2, marked (V)
  /// there; R575).
  ///
  /// The document passes up to 10 entries. One player has 4 at most that
  /// can be passed on, so all of them are.
  pub(super) fn hear(&mut self, word: Opinion) {
    for (i, kind) in OpinionKind::ALL.into_iter().enumerate() {
      if let Some(loss) = kind.shared_loss() {
        let heard = kept(word.counters[i].saturating_sub(loss));
        self.counters[i] = self.counters[i].max(heard);
      }
    }
  }

  /// Writes the five counters, one byte each.
  pub(super) fn encode(&self, w: &mut BinWriter) {
    w.raw(&self.counters);
  }

  /// Reads what `encode` wrote.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, or `InvalidValue` for a counter
  /// above the maximum of its kind.
  pub(super) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<Opinion, CodecError> {
    let mut counters = [0_u8; 5];
    for (counter, kind) in counters.iter_mut().zip(OpinionKind::ALL) {
      let value = r.u8()?;
      if value > kind.maximum() {
        return Err(CodecError::InvalidValue {
          what: COUNTER_FIELD,
          value: u64::from(value),
        });
      }
      *counter = value;
    }
    Ok(Opinion { counters })
  }
}

/// The place of `kind` in the list of the counters.
fn index_of(kind: OpinionKind) -> usize {
  OpinionKind::ALL
    .iter()
    .position(|&listed| listed == kind)
    .expect("every kind is listed")
}

/// What is left of a counter that has fallen to `value`: 0 when it is below
/// 2 (9.1, marked (V) there).
fn kept(value: u8) -> u8 {
  if value < FORGET_BELOW {
    0
  } else {
    value
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r574_a_counter_rises_up_to_its_maximum() {
    // Villager document 9.1: business has a maximum of 25.
    let mut opinion = Opinion::default();
    opinion.raise(OpinionKind::Business, 24);
    assert_eq!(opinion.counters, [0, 0, 24, 0, 0]);
    opinion.raise(OpinionKind::Business, 2);
    assert_eq!(opinion.counters, [0, 0, 25, 0, 0]);
  }

  #[test]
  fn r574_a_counter_is_read_up_to_its_maximum_and_no_further() {
    // Villager document 9.1, Maximum.
    let most: [u8; 5] = [20, 25, 25, 200, 100];
    let full = Opinion::decode(&mut BinReader::new(&most));
    assert_eq!(full, Ok(Opinion { counters: most }));
    for i in 0..most.len() {
      let mut above = most;
      above[i] += 1;
      let got = Opinion::decode(&mut BinReader::new(&above));
      assert!(got.is_err(), "counter {i}");
    }
    assert!(Opinion::default().is_blank());
    assert!(!Opinion { counters: most }.is_blank());
  }

  #[test]
  fn r575_the_reputation_lies_between_700_below_and_150_above_zero() {
    // Villager document 9.1.
    let of = |counters: [u8; 5]| Opinion { counters }.reputation();
    assert_eq!(of([0; 5]), 0);
    assert_eq!(of([20, 25, 25, 0, 0]), 150);
    assert_eq!(of([0, 0, 0, 200, 100]), -700);
    assert_eq!(of([20, 25, 0, 0, 0]), 125, "one cure");
    assert_eq!(of([0, 0, 0, 0, 25]), -125, "one witnessed killing");
  }

  #[test]
  fn r575_a_day_takes_its_loss_and_removes_what_is_below_two() {
    // Villager document 9.1, Loss per day.
    let mut opinion = Opinion {
      counters: [20, 25, 2, 25, 25],
    };
    opinion.fade(1);
    assert_eq!(opinion.counters, [20, 24, 0, 5, 15]);
    opinion.fade(1);
    assert_eq!(opinion.counters, [20, 23, 0, 0, 5]);
    opinion.fade(21);
    assert_eq!(opinion.counters, [20, 2, 0, 0, 0]);
    opinion.fade(1);
    assert_eq!(opinion.counters, [20, 0, 0, 0, 0], "1 is below 2");
    opinion.fade(u64::MAX);
    assert_eq!(opinion.counters, [20, 0, 0, 0, 0], "it never fades");
  }

  #[test]
  fn r575_many_days_at_once_are_as_many_single_days() {
    let start = Opinion {
      counters: [20, 25, 25, 200, 100],
    };
    let mut slow = start;
    for days in 0..=30 {
      let mut fast = start;
      fast.fade(days);
      assert_eq!(fast, slow, "after {days} days");
      slow.fade(1);
    }
  }

  #[test]
  fn r575_what_is_heard_is_lowered_and_never_lowers_the_own_counter() {
    // Villager document 9.2 and 9.1, Loss when shared.
    let word = Opinion {
      counters: [20, 25, 20, 25, 25],
    };
    let mut blank = Opinion::default();
    blank.hear(word);
    assert_eq!(blank.counters, [0, 20, 0, 5, 15]);
    let mut own = Opinion {
      counters: [0, 22, 7, 3, 100],
    };
    own.hear(word);
    assert_eq!(own.counters, [0, 22, 7, 5, 100]);
    // 6 - 5 is 1, which is below 2.
    let mut other = Opinion::default();
    other.hear(Opinion {
      counters: [0, 6, 0, 0, 0],
    });
    assert!(other.is_blank());
  }
}
