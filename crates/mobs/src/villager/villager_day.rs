//! VillagerDay: what a villager is about at the moment (villager document,
//! section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Activity;
use haiku_core::{BlockPos, EntityId, Vec3};

use super::access::Access;
use super::alarm::Alarm;
use super::commute::Commute;
use super::setback::Setback;
use crate::goal::Goal;
use crate::stride::Stride;
use crate::walk::Walk;
use crate::way::Way;
use crate::yielding::Yielding;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a villager may fail to reach a place before it gives the
/// place up (villager document, 5.4, marked (V) there).
const PATIENCE: u64 = 1_200;

/// Ticks after a failure for which it does something else before it tries
/// the same place again (APPROX).
const TRY_AGAIN: u64 = 200;

/// The failed plans in a row after which it sets a goal aside (villager
/// document, 16.5, rule 3; R577).
const MOST_MISSES: u8 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The part of a villager that is not saved (R574): the walk it is on, and
/// when it does what next. A loaded villager begins with a blank one, and
/// goes by the clock from its first tick.
///
/// Every time is a `World::game_time`.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct VillagerDay {
  /// The errand under way and the route to it.
  pub(crate) walk: Walk,
  /// What the body does in this tick, for `Mob::tick`. `None` before its
  /// first tick.
  pub(crate) stride: Option<Stride>,
  /// The activity of the last tick.
  pub(crate) activity: Option<Activity>,
  /// Until when it stands before it walks on.
  pub(crate) idle_until: u64,
  /// What it looks at while it stands.
  pub(crate) facing: Option<Vec3>,
  /// The jumps left of a child on a bed.
  pub(crate) hops: u8,
  /// When a child looks again where the one it chases has gone.
  pub(crate) chase_until: u64,
  /// When it next looks for a bed, a job site and a bell. `None` before the
  /// first tick.
  pub(crate) look_at: Option<u64>,
  /// Until when it does not lie down again, after waking early.
  pub(crate) awake_until: u64,
  /// When its career level rises next.
  pub(crate) rise_at: Option<u64>,
  /// Whether a saved part of it changed in this tick that its places do not
  /// show, such as its offers.
  pub(crate) unsaved: bool,
  /// Whether anything hurt it since its last tick.
  pub(crate) struck: bool,
  /// From when it talks with another villager again (9.2; R575).
  pub(crate) talk_from: u64,
  /// Whom it courts, for the time that its hearts show (8.4; R575). Ids are
  /// not saved, so a courtship ends when its chunk unloads.
  pub(crate) partner: Option<EntityId>,
  /// The ticks left in which it shows that it is angry (8.4; R575).
  pub(crate) angry_ticks: u32,
  /// From when it has a gift for the Hero of the Village. `None` before it
  /// has seen one (9.4; R575).
  pub(crate) gift_from: Option<u64>,
  /// What frightens it (13.1; R576).
  pub(crate) alarm: Alarm,
  /// From when it looks for an iron golem again (13.3; R576).
  pub(crate) golem_look: u64,
  /// Until when it stands where it is for a reason, such as its work or a
  /// talk, and so also in a no-stop cell (16.3; R577).
  pub(crate) busy_until: u64,
  /// From when it looks for a better footing again, after it found none
  /// (16.3; R577).
  pub(crate) footing_from: u64,
  /// Whom it lets pass, after it has made way for that one (16.6; R577).
  pub(crate) yields: Option<Yielding>,
  /// The walks of any kind that failed since the last one that arrived
  /// (R577).
  pub(crate) flops: u8,
  /// When it next asks whether it can still reach its places (16.5; R577).
  /// 0 before its first tick with the switch on.
  pub(crate) ask_at: u64,
  /// The walk from its job site to its bed, once it has looked for it (16.7;
  /// R577).
  pub(crate) commute: Option<Commute>,
  /// Since when it is in a shelter which it does not leave during the rest
  /// period or a thunderstorm (16.8; R577). `None` when it is in none, and
  /// in the house of its own bed.
  pub(crate) haven: Option<u64>,
  /// Until when it does without a roof in a thunderstorm, after it found
  /// none (R577).
  pub(crate) roofless_until: u64,
  /// Whether a thunderstorm keeps it indoors (16.8; R577).
  pub(crate) storm: bool,
  /// Since when the player looks at it and holds something that it wants
  /// (16.9; R577).
  pub(crate) regard_from: Option<u64>,
  /// Whether it stands still for that player in this tick (16.9; R577).
  pub(crate) attends: bool,
  /// What it knows about the ways to its places, one entry for each.
  access: Vec<Access>,
  /// The failed plans in a row for each place.
  misses: Vec<(BlockPos, u8)>,
  /// Places that it leaves alone, each until a time.
  shunned: Vec<(BlockPos, u64)>,
  /// Places that it holds and failed to reach.
  setbacks: Vec<Setback>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VillagerDay {
  /// Leaves the place at `at` alone for `ticks` ticks from the time `now`
  /// on. Places whose time is over are forgotten.
  pub(crate) fn shun(&mut self, at: BlockPos, now: u64, ticks: u64) {
    self.shunned.retain(|&(place, until)| place != at && until > now);
    self.shunned.push((at, now + ticks));
  }

  /// Whether it leaves the place at `at` alone at the time `now`.
  pub(crate) fn shuns(&self, at: BlockPos, now: u64) -> bool {
    self
      .shunned
      .iter()
      .any(|&(place, until)| place == at && until > now)
  }

  /// Notes that it could not get to the place at `at`. Returns whether it
  /// has failed for so long that it gives the place up (5.4).
  pub(crate) fn fail(&mut self, at: BlockPos, now: u64) -> bool {
    if let Some(old) = self.setbacks.iter_mut().find(|s| s.at == at) {
      old.last = now;
      return now.saturating_sub(old.since) >= PATIENCE;
    }
    self.setbacks.push(Setback {
      at,
      since: now,
      last: now,
    });
    false
  }

  /// Forgets the failures to reach the place at `at`: it stands there, or
  /// holds the place no longer.
  pub(crate) fn settle(&mut self, at: BlockPos) {
    self.setbacks.retain(|setback| setback.at != at);
    self.misses.retain(|&(place, _)| place != at);
  }

  /// Counts one more failed plan for the place at `at`. Returns whether it
  /// is the third in a row, with which the count begins anew: then the
  /// villager sets the place aside (villager document, 16.5, rule 3; R577).
  pub(crate) fn miss(&mut self, at: BlockPos) -> bool {
    let old = self.misses.iter().find(|&&(place, _)| place == at);
    let count = old.map_or(0, |&(_, count)| count) + 1;
    self.misses.retain(|&(place, _)| place != at);
    if count >= MOST_MISSES {
      return true;
    }
    self.misses.push((at, count));
    false
  }

  /// Leaves the place at `at` alone no longer (R577).
  pub(crate) fn turn_back_to(&mut self, at: BlockPos) {
    self.shunned.retain(|&(place, _)| place != at);
    self.settle(at);
  }

  /// Whether it does something else now than to go to the place at `at`. By
  /// the `careful` rules it does so for 600 ticks after three failed plans
  /// (villager document, 16.5, rule 3; R577), and by the plain ones for a
  /// while after each.
  pub(crate) fn avoids(
    &self,
    at: BlockPos,
    now: u64,
    careful: bool,
  ) -> bool {
    if careful {
      self.shuns(at, now)
    } else {
      self.failed_lately(at, now)
    }
  }

  /// Notes what a search has told about the way to the place that `goal` is
  /// about (R577).
  pub(crate) fn note_way(&mut self, goal: Goal, way: Way, now: u64) {
    let entry = Access {
      goal,
      way,
      asked: now,
    };
    let place = goal.place();
    let old = self.access.iter_mut().find(|a| a.goal.place() == place);
    match old {
      // The order stays, since `anchors` is compared with what it was.
      Some(old) => *old = entry,
      None => self.access.push(entry),
    }
  }

  /// What it knows about the way to the place at `at` (R577).
  pub(crate) fn way_to(&self, at: BlockPos) -> Option<Access> {
    let mut known = self.access.iter().copied();
    known.find(|access| access.goal.place() == Some(at))
  }

  /// Forgets the way to the place at `at`, which it holds no longer (R577).
  pub(crate) fn forget_way(&mut self, at: BlockPos) {
    self.access.retain(|access| access.goal.place() != Some(at));
  }

  /// Tells its walk which places it can reach, so that no drop cuts it off
  /// from them: "Anchor: A claimed place the villager can reach right now"
  /// (villager document, 16.1; R577).
  pub(crate) fn hold_anchors(&mut self) {
    let open = self
      .access
      .iter()
      .filter(|access| matches!(access.way, Way::Open(_)));
    self.walk.hold_anchors(open.map(|access| access.goal));
  }

  /// Whether it failed to reach the place at `at` a moment ago, so that it
  /// does something else first.
  pub(crate) fn failed_lately(&self, at: BlockPos, now: u64) -> bool {
    self
      .setbacks
      .iter()
      .any(|s| s.at == at && now.saturating_sub(s.last) < TRY_AGAIN)
  }

  /// Ends the walk under way, and lets it stand until the time `until`.
  pub(crate) fn rest(&mut self, until: u64) {
    self.walk.head_for(None);
    self.idle_until = until;
    self.busy_until = 0;
  }

  /// As `rest`, for a villager that has something to do where it stands
  /// (R577).
  pub(crate) fn stay(&mut self, until: u64) {
    self.rest(until);
    self.busy_until = until;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r574_a_place_is_given_up_after_1200_ticks_of_failures() {
    // Villager document 5.4.
    let bed = BlockPos::new(3, 64, 3);
    let mut day = VillagerDay::default();
    assert!(!day.failed_lately(bed, 0));
    assert!(!day.fail(bed, 100), "the first time");
    assert!(day.failed_lately(bed, 299));
    assert!(!day.failed_lately(bed, 300), "it tries again");
    assert!(!day.fail(bed, 1_299));
    assert!(day.fail(bed, 1_300));
    // It got there once, so the count begins anew.
    day.settle(bed);
    assert!(!day.fail(bed, 1_400));
  }

  #[test]
  fn r577_a_place_is_set_aside_after_three_failed_plans_in_a_row() {
    // Villager document 16.5, rule 3.
    let bed = BlockPos::new(3, 64, 3);
    let site = BlockPos::new(9, 64, 3);
    let mut day = VillagerDay::default();
    assert!(!day.miss(bed) && !day.miss(site) && !day.miss(bed));
    assert!(day.miss(bed), "the third for the bed");
    assert!(!day.miss(bed), "it counts anew");
    // It got to the job site, so its failures there are over.
    assert!(!day.miss(site));
    day.settle(site);
    assert!(!day.miss(site) && !day.miss(site));
    // With the switch off each failure has it do something else.
    day.fail(bed, 100);
    assert!(day.avoids(bed, 150, false) && !day.avoids(bed, 150, true));
    day.shun(bed, 100, 600);
    assert!(day.avoids(bed, 699, true) && !day.avoids(bed, 700, true));
    day.shun(bed, 700, 600);
    day.turn_back_to(bed);
    assert!(!day.avoids(bed, 700, true) && !day.failed_lately(bed, 150));
  }

  #[test]
  fn r577_a_villager_keeps_one_answer_for_each_place() {
    let bed = BlockPos::new(3, 64, 3);
    let bell = Goal::at_bell(BlockPos::new(8, 64, 8));
    let sleep = Goal::Near {
      at: bed,
      reach: 1.0,
    };
    let mut day = VillagerDay::default();
    assert_eq!(day.way_to(bed), None);
    day.note_way(sleep, Way::Open(7), 10);
    day.note_way(bell, Way::Unsure, 20);
    day.note_way(sleep, Way::Shut, 30);
    let access = day.way_to(bed).expect("it asked");
    assert_eq!((access.way, access.asked), (Way::Shut, 30));
    assert_eq!(day.access.len(), 2);
    day.forget_way(bed);
    assert_eq!(day.way_to(bed), None);
    assert_eq!(day.access.len(), 1);
  }

  #[test]
  fn r574_a_shunned_place_is_left_alone_for_its_time() {
    let bed = BlockPos::new(3, 64, 3);
    let other = BlockPos::new(4, 64, 3);
    let mut day = VillagerDay::default();
    day.shun(bed, 0, 50);
    assert!(day.shuns(bed, 49) && !day.shuns(other, 49));
    assert!(!day.shuns(bed, 50));
    day.shun(other, 50, 30);
    assert_eq!(day.shunned.len(), 1, "the bed is forgotten (R575)");
    day.shun(other, 50, 10);
    assert!(!day.shuns(other, 70), "the later word counts");
  }
}
