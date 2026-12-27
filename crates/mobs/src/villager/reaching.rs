//! What a villager makes of the ways to its places: whether it can still
//! reach them, and the sign it shows when it cannot (villager document,
//! 16.5; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::BlockPos;

use super::Villager;
use crate::goal::Goal;
use crate::way::Way;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a villager remembers that it could reach a place: only
/// then does it show the sign when it can reach none (16.5).
const REMEMBERS: u64 = 1_200;

/// Ticks after which the sign ends at the latest (16.5).
const SIGN_TICKS: u64 = 24_000;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Villager {
  /// Whether it shows the sign of one that is stranded: it could reach a
  /// place of its own a while ago and can reach none now (16.5; R577).
  pub fn is_stranded(&self) -> bool {
    self.sign_since.is_some()
  }

  /// Takes note of what a search has told about the way to `goal` at the
  /// game time `now`, when that is one of its places (16.5; R577). When a
  /// way is open again that was shut, it does not wait any longer to go
  /// there. A place that it has set aside since it was stuck on an open way
  /// it leaves alone for the whole 600 ticks (rule 3).
  pub(crate) fn hear_of_way(&mut self, goal: Goal, way: Way, now: u64) {
    let goal = match (goal, way) {
      // A cell at the bell tells of the bell only when it can be reached.
      (Goal::Gather { bell, .. }, Way::Open(_)) => Goal::at_bell(bell),
      (Goal::Gather { .. }, _) => return,
      _ => goal,
    };
    let held = [self.places.bed, self.places.site, self.places.bell];
    let Some(at) = goal.place().filter(|at| held.contains(&Some(*at)))
    else {
      return;
    };
    let known = self.day.way_to(at);
    let reopens = known.is_some_and(|access| access.way == Way::Shut);
    self.day.note_way(goal, way, now);
    if matches!(way, Way::Open(_)) {
      if self.is_stranded() || (reopens && self.day.shuns(at, now)) {
        self.day.turn_back_to(at);
        self.day.idle_until = self.day.idle_until.min(now);
      }
      self.be_at_home(now);
    }
  }

  /// Notes that it can reach one of its places at the game time `now`, or
  /// that it is there. That ends the sign, and whatever carried it off has
  /// brought it back (16.5; R577).
  pub(crate) fn be_at_home(&mut self, now: u64) {
    self.reached = Some(now);
    self.day.unsaved |= self.is_stranded() || self.carried;
    self.sign_since = None;
    self.carried = false;
  }

  /// Notes that a boat carries it off. It "never shows the sign" then (16.5;
  /// R577).
  pub(crate) fn be_carried(&mut self) {
    self.day.unsaved |= self.is_stranded() || !self.carried;
    self.sign_since = None;
    self.carried = true;
  }

  /// Begins or ends the sign at the game time `now`: "If it could reach a
  /// claimed place within the last 1,200 ticks and now cannot reach any, it
  /// shows a visible sign ... The sign stops when it can reach one again, or
  /// after 24,000 ticks" (16.5; R577). One without any place shows none.
  pub(crate) fn mind_sign(&mut self, now: u64) {
    let held = [self.places.bed, self.places.site, self.places.bell];
    let shut = |at: &BlockPos| {
      let known = self.day.way_to(*at);
      known.is_some_and(|access| access.way == Way::Shut)
    };
    let owns = held.iter().flatten().next().is_some();
    let shows = match self.sign_since {
      Some(since) => owns && now.saturating_sub(since) < SIGN_TICKS,
      None => {
        let lately = self
          .reached
          .is_some_and(|last| now.saturating_sub(last) <= REMEMBERS);
        owns && lately && !self.carried && held.iter().flatten().all(shut)
      }
    };
    if shows != self.is_stranded() {
      self.sign_since = shows.then_some(now);
      self.day.unsaved = true;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The bed of the tests.
  const BED: BlockPos = BlockPos::new(3, 64, 3);

  /// The bell of the tests.
  const BELL: BlockPos = BlockPos::new(8, 64, 8);

  /// The goal of a walk to the bed.
  const HOME: Goal = Goal::Beside {
    head: BED,
    foot: BlockPos::new(4, 64, 3),
  };

  /// A villager with a bed and a bell that could reach its bed at the time
  /// 1,000.
  fn settled() -> Villager {
    let mut villager = Villager::unsettled();
    villager.places.bed = Some(BED);
    villager.places.bell = Some(BELL);
    villager.hear_of_way(HOME, Way::Open(5), 1_000);
    villager
  }

  /// Tells `villager` that no way leads to its bed, nor to its bell when
  /// `both`, at the time `now`, and has it mind its sign.
  fn cut_off(villager: &mut Villager, both: bool, now: u64) {
    villager.hear_of_way(HOME, Way::Shut, now);
    if both {
      villager.hear_of_way(Goal::at_bell(BELL), Way::Shut, now);
    }
    villager.mind_sign(now);
  }

  #[test]
  fn r577_the_sign_shows_when_every_place_is_cut_off() {
    // Villager document 16.5, Accidents.
    let mut villager = settled();
    assert_eq!(villager.reached, Some(1_000));
    cut_off(&mut villager, false, 1_100);
    assert!(!villager.is_stranded(), "nothing is known of the bell");
    villager.hear_of_way(Goal::at_bell(BELL), Way::Unsure, 1_200);
    villager.mind_sign(1_200);
    assert!(!villager.is_stranded(), "that is no no");
    let cell = BlockPos::new(9, 64, 8);
    let spot = Goal::Gather { bell: BELL, cell };
    villager.hear_of_way(spot, Way::Shut, 1_300);
    villager.mind_sign(1_300);
    assert!(!villager.is_stranded(), "one cell at the bell is not all");
    villager.day.unsaved = false;
    cut_off(&mut villager, true, 1_400);
    assert!(villager.is_stranded() && villager.day.unsaved);
    villager.hear_of_way(spot, Way::Open(3), 1_500);
    villager.mind_sign(1_500);
    assert!(!villager.is_stranded(), "it can get to the bell again");
    assert_eq!(villager.reached, Some(1_500));
  }

  #[test]
  fn r577_the_sign_needs_a_way_in_the_last_1200_ticks_and_ends() {
    // Villager document 16.5.
    let mut late = settled();
    cut_off(&mut late, true, 2_201);
    assert!(!late.is_stranded(), "1,201 ticks");
    let mut villager = settled();
    cut_off(&mut villager, true, 2_200);
    assert!(villager.is_stranded());
    villager.mind_sign(26_199);
    assert!(villager.is_stranded());
    villager.mind_sign(26_200);
    assert!(!villager.is_stranded(), "24,000 ticks");
    villager.mind_sign(26_201);
    assert!(!villager.is_stranded(), "it does not begin again");
    // Without a place there is nothing to reach.
    let mut homeless = settled();
    cut_off(&mut homeless, true, 1_100);
    homeless.lose_place(BED);
    homeless.lose_place(BELL);
    homeless.mind_sign(1_101);
    assert!(!homeless.is_stranded());
  }

  #[test]
  fn r577_whoever_was_carried_off_shows_no_sign() {
    // Villager document 16.5: "A villager that was carried off by boat or
    // minecart never shows the sign."
    let mut villager = settled();
    villager.be_carried();
    cut_off(&mut villager, true, 1_100);
    assert!(!villager.is_stranded());
    villager.hear_of_way(HOME, Way::Open(9), 1_200);
    assert!(!villager.carried, "it is back");
    cut_off(&mut villager, true, 1_300);
    assert!(villager.is_stranded());
    villager.be_carried();
    assert!(!villager.is_stranded() && villager.carried);
  }

  #[test]
  fn r577_an_open_way_has_the_villager_set_out_again() {
    let mut villager = settled();
    villager.day.shun(BED, 1_000, 600);
    villager.day.idle_until = 1_500;
    // Villager document 16.5, rule 3: it was stuck on a way that was open
    // all along, so it leaves the bed alone for its time.
    villager.hear_of_way(HOME, Way::Open(5), 1_020);
    assert!(villager.day.shuns(BED, 1_020));
    assert_eq!(villager.day.idle_until, 1_500);
    // A way that was shut is open again.
    villager.hear_of_way(HOME, Way::Shut, 1_050);
    villager.hear_of_way(HOME, Way::Open(5), 1_100);
    assert!(!villager.day.shuns(BED, 1_100));
    assert_eq!(villager.day.idle_until, 1_100);
    // Otherwise it goes on with what it does.
    villager.day.idle_until = 1_500;
    villager.hear_of_way(HOME, Way::Open(5), 1_200);
    assert_eq!(villager.day.idle_until, 1_500);
    // The way to a place that it does not hold is nothing to it.
    let other = Goal::AtSite(BlockPos::new(1, 64, 1));
    villager.hear_of_way(other, Way::Open(2), 9_000);
    assert_eq!(villager.reached, Some(1_200));
  }
}
