//! SearchDesk: the turns of the villagers to look for a way, and the rules
//! by which they do (villager document, 16.11; R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::time::Duration;

use haiku_core::EntityId;

use crate::applicant::Applicant;
use crate::step_rules::StepRules;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most searches of all villagers together in one tick (villager
/// document, 16.11, taken over for the plain rules).
const MOST_SEARCHES: usize = 16;

/// The most cells that they look at in one tick. 16 searches to their limit
/// would be 65,536, more than a tick of 50 ms has room for (own value).
/// The search that passes the mark still ends.
const MOST_CELLS: usize = 8_192;

/// Ticks for which one that asks no more keeps its place in the line
/// (APPROX; R577). Some ask once in 40 ticks.
const PATIENCE: u64 = 40;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Shares out the searches of one tick (villager document, 16.11). A
/// villager asks in its own tick and is told at once. The first 16 of those
/// that were sent away before have a turn kept for them: those in danger
/// first, then those that have waited longest (R577).
///
/// It also knows for this tick whether the switch "Smarter villagers" is on,
/// so that one place reads it, and how long the searches took.
#[derive(Clone, Debug, Default)]
pub(crate) struct SearchDesk {
  /// Whether the careful rules hold in this tick.
  careful: bool,
  /// The searches of this tick.
  searches: usize,
  /// The cells they looked at.
  cells: usize,
  /// The time they took.
  time: Duration,
  /// Those that were sent away and have had no turn since.
  line: Vec<Applicant>,
  /// Those for whom a turn is kept in this tick.
  kept: Vec<EntityId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SearchDesk {
  /// Begins the tick at the game time `now` with a new allowance, by the
  /// `careful` rules or the plain ones, and keeps a turn for each of the
  /// first 16 in the line.
  pub(crate) fn open(&mut self, now: u64, careful: bool) {
    self.careful = careful;
    self.searches = 0;
    self.cells = 0;
    self.time = Duration::ZERO;
    self
      .line
      .retain(|one| now.saturating_sub(one.asked) < PATIENCE);
    self
      .line
      .sort_by_key(|one| (Reverse(one.urgent), one.since, one.id));
    let first = self.line.iter().take(MOST_SEARCHES);
    self.kept = first.map(|one| one.id).collect();
  }

  /// Whether the switch "Smarter villagers" is on in this tick (villager
  /// document, 2 and 16; R577).
  pub(crate) fn is_careful(&self) -> bool {
    self.careful
  }

  /// The rules of this tick for the steps of a body `height` blocks high
  /// (R577).
  pub(crate) fn rules(&self, height: f64) -> StepRules {
    if self.careful {
      StepRules::careful(height)
    } else {
      StepRules::plain(height)
    }
  }

  /// Whether `id` may search at the game time `now`, which counts as one
  /// search. One without a kept turn may while there are more turns than
  /// kept ones and nobody else waits. Whoever is sent away stays in the
  /// line, before the others when it is `urgent`.
  pub(crate) fn admit(
    &mut self,
    id: EntityId,
    urgent: bool,
    now: u64,
  ) -> bool {
    let kept = self.kept.iter().position(|&one| one == id);
    let spare = self.searches + self.kept.len() < MOST_SEARCHES
      && self.line.len() == self.kept.len();
    if (kept.is_some() || spare) && self.cells < MOST_CELLS {
      if let Some(place) = kept {
        self.kept.remove(place);
        self.line.retain(|one| one.id != id);
      }
      self.searches += 1;
      return true;
    }
    match self.line.iter_mut().find(|one| one.id == id) {
      Some(one) => {
        one.asked = now;
        one.urgent = urgent;
      }
      None => self.line.push(Applicant {
        id,
        urgent,
        since: now,
        asked: now,
      }),
    }
    false
  }

  /// Notes the `cells` that a search looked at, and the `time` it took.
  pub(crate) fn spend(&mut self, cells: usize, time: Duration) {
    self.cells += cells;
    self.time += time;
  }

  /// The time that the searches of this tick have taken so far (R577).
  pub(crate) fn time(&self) -> Duration {
    self.time
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The ids from 1 to `n` that are admitted in the tick `now`, when all of
  /// them ask in the order of their ids.
  fn served(desk: &mut SearchDesk, now: u64, n: u32) -> Vec<u32> {
    desk.open(now, true);
    (1..=n)
      .filter(|&id| desk.admit(EntityId(id), false, now))
      .collect()
  }

  /// The ids from `from` to `to`.
  fn row(from: u32, to: u32) -> Vec<u32> {
    (from..=to).collect()
  }

  #[test]
  fn r574_sixteen_search_in_a_tick_and_the_rest_come_next() {
    // Until R577 the lower ids waited while the last of a round had their
    // turns, and half of the third tick went to nobody.
    let mut desk = SearchDesk::default();
    assert_eq!(served(&mut desk, 1, 40), row(1, 16));
    assert_eq!(served(&mut desk, 2, 40), row(17, 32));
    let third = [row(1, 8), row(33, 40)].concat();
    assert_eq!(served(&mut desk, 3, 40), third, "the longest wait first");
    assert_eq!(served(&mut desk, 4, 40), row(9, 24));
  }

  #[test]
  fn r574_spent_cells_end_the_searches_of_a_tick() {
    let mut desk = SearchDesk::default();
    desk.open(1, false);
    assert!(desk.admit(EntityId(1), false, 1));
    desk.spend(MOST_CELLS, Duration::from_millis(3));
    assert!(!desk.admit(EntityId(2), false, 1));
    assert_eq!(desk.time(), Duration::from_millis(3));
    desk.open(2, false);
    assert_eq!(desk.time(), Duration::ZERO);
    assert!(desk.admit(EntityId(2), false, 2));
  }

  #[test]
  fn r577_whoever_is_in_danger_comes_first() {
    // Villager document 16.11: "The rest wait in line, those in danger
    // first."
    let mut desk = SearchDesk::default();
    served(&mut desk, 1, 40);
    assert!(!desk.admit(EntityId(99), true, 1), "all turns are taken");
    desk.open(2, true);
    let next = (17..=32).filter(|&id| desk.admit(EntityId(id), false, 2));
    assert_eq!(next.count(), 15, "one of the turns is kept for it");
    assert!(desk.admit(EntityId(99), true, 2));
    assert!(!desk.admit(EntityId(32), false, 2));
  }

  #[test]
  fn r577_a_turn_is_kept_for_40_ticks() {
    // 17 asks once in 40 ticks, and the turns of each tick are taken by
    // others that begin anew.
    let mut desk = SearchDesk::default();
    assert_eq!(served(&mut desk, 1, 17), row(1, 16));
    for now in 2..=40 {
      desk.open(now, true);
      let new = (0..16).map(|i| EntityId(100 + i));
      let taken = new.filter(|&id| desk.admit(id, false, now)).count();
      assert_eq!(taken, 15, "in tick {now}");
    }
    let mut gone = desk.clone();
    desk.open(40, true);
    assert!(desk.admit(EntityId(17), false, 40));
    gone.open(41, true);
    assert!(gone.kept.iter().all(|&id| id != EntityId(17)));
  }

  #[test]
  fn r577_the_desk_knows_the_rules_of_the_tick() {
    let mut desk = SearchDesk::default();
    assert!(!desk.is_careful());
    assert_eq!(desk.rules(1.95), StepRules::plain(1.95));
    desk.open(1, true);
    assert!(desk.is_careful());
    assert_eq!(desk.rules(1.95), StepRules::careful(1.95));
  }
}
