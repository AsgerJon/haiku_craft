//! OpinionKind: the five kinds of opinion a villager has of a player
//! (villager document, 9.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One kind of opinion (villager document, 9.1; R574), with the row of its
/// table (R575).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpinionKind {
  /// Lasting gratitude, for curing this villager.
  LastingGratitude,
  /// Gratitude, for curing this villager. It fades.
  Gratitude,
  /// Business, for each completed trade.
  Business,
  /// Anger, for hitting this villager.
  Anger,
  /// Horror, for killing another villager within its sight.
  Horror,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OpinionKind {
  /// Every kind, in the order of the table (9.1), which is the order of
  /// the counters in a save: append only.
  pub const ALL: [OpinionKind; 5] = [
    OpinionKind::LastingGratitude,
    OpinionKind::Gratitude,
    OpinionKind::Business,
    OpinionKind::Anger,
    OpinionKind::Horror,
  ];

  /// How far one cause raises its counter (9.1, Gain).
  pub fn gain(self) -> u8 {
    match self {
      OpinionKind::LastingGratitude => 20,
      OpinionKind::Business => 2,
      OpinionKind::Gratitude
      | OpinionKind::Anger
      | OpinionKind::Horror => 25,
    }
  }

  /// The highest value its counter can have (9.1, Maximum).
  pub fn maximum(self) -> u8 {
    match self {
      OpinionKind::LastingGratitude => 20,
      OpinionKind::Gratitude | OpinionKind::Business => 25,
      OpinionKind::Anger => 200,
      OpinionKind::Horror => 100,
    }
  }

  /// What its counter loses in a day (9.1, Loss per day).
  pub fn daily_loss(self) -> u8 {
    match self {
      OpinionKind::LastingGratitude => 0,
      OpinionKind::Gratitude => 1,
      OpinionKind::Business => 2,
      OpinionKind::Anger => 20,
      OpinionKind::Horror => 10,
    }
  }

  /// What its counter loses on the way to another villager, `None` for the
  /// kind that is never passed on (9.1, Loss when shared).
  pub fn shared_loss(self) -> Option<u8> {
    match self {
      OpinionKind::LastingGratitude => None,
      OpinionKind::Gratitude => Some(5),
      OpinionKind::Business | OpinionKind::Anger => Some(20),
      OpinionKind::Horror => Some(10),
    }
  }

  /// What one point of its counter adds to the reputation (9.1, Weight).
  pub fn weight(self) -> i32 {
    match self {
      OpinionKind::LastingGratitude => 5,
      OpinionKind::Gratitude | OpinionKind::Business => 1,
      OpinionKind::Anger => -1,
      OpinionKind::Horror => -5,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_items::BUSINESS_PER_TRADE;

  #[test]
  fn r575_the_five_kinds_have_the_figures_of_the_table() {
    // Villager document 9.1: gain, maximum, loss per day, loss when
    // shared, weight.
    let table = [
      (OpinionKind::LastingGratitude, 20, 20, 0, None, 5),
      (OpinionKind::Gratitude, 25, 25, 1, Some(5), 1),
      (OpinionKind::Business, 2, 25, 2, Some(20), 1),
      (OpinionKind::Anger, 25, 200, 20, Some(20), -1),
      (OpinionKind::Horror, 25, 100, 10, Some(10), -5),
    ];
    for (row, kind) in table.into_iter().zip(OpinionKind::ALL) {
      let got = (
        kind,
        kind.gain(),
        kind.maximum(),
        kind.daily_loss(),
        kind.shared_loss(),
        kind.weight(),
      );
      assert_eq!(got, row);
    }
    let trade = u32::from(OpinionKind::Business.gain());
    assert_eq!(trade, BUSINESS_PER_TRADE, "one trade, as the screen counts");
  }
}
