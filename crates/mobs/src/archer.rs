//! Archer: the cycle of a creature's shots, and what it knows of its target
//! (bow document, 4 and 5; R689).
//!
//! Every shot is a full draw of 20 ticks. When the target is not in sight
//! then, the bow stays drawn and the arrow leaves in the first tick in which
//! it is again. After more than 60 ticks out of sight the bow goes down and
//! the target is forgotten. The wait after a shot is not kept here: it is
//! the `attack_cooldown` of the creature, which is saved.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::EntityId;

use crate::bow_rules::{
  DRAW_TICKS, PATIENCE_TICKS, SETTLE_TICKS, TURN_TICKS,
};
use crate::bow_stage::BowStage;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a creature with a bow keeps in mind from tick to tick. Runtime only:
/// it is not saved, so a loaded skeleton looks for its target anew and draws
/// from the beginning. The default is one that has no target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Archer {
  /// Whom it aims at.
  target: Option<EntityId>,
  /// Whom it aimed at last, also once it has lowered the bow, so that it
  /// knows a new target from one that it had already.
  last: Option<EntityId>,
  /// Ticks for which the target has been in sight without a break.
  seen: u32,
  /// Ticks for which the target has been out of sight without a break.
  unseen: u32,
  /// Ticks in which it has pulled the string, up to `DRAW_TICKS`, or 0 when
  /// it does not draw.
  drawn: u32,
  /// Whether it goes away from the target as it circles, and not closer.
  pub(crate) back: bool,
  /// Ticks of circling since it might last change its way.
  circled: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Archer {
  /// Whether it aims at anybody.
  pub(crate) fn has_target(&self) -> bool {
    self.target.is_some()
  }

  /// Whether `id` stays its target for one more tick out of sight: it is
  /// already, and has not been hidden for `PATIENCE_TICKS` yet.
  pub(crate) fn keeps(&self, id: EntityId) -> bool {
    self.target == Some(id) && self.unseen < PATIENCE_TICKS
  }

  /// Lowers the bow and lets the target go.
  pub(crate) fn lower(&mut self) {
    *self = Archer {
      last: self.last,
      ..Archer::default()
    };
  }

  /// Notes that `id` is its target in this tick, and whether it sees it. For
  /// another target than before it begins anew, also the draw. Returns
  /// whether it is a new one, at which the first shot has no wait (bow
  /// document, 4.1). One that it let go and has found again is not.
  pub(crate) fn watch(&mut self, id: EntityId, in_sight: bool) -> bool {
    let is_new = self.last != Some(id);
    if self.target != Some(id) {
      *self = Archer {
        target: Some(id),
        last: Some(id),
        ..Archer::default()
      };
    }
    if in_sight {
      self.seen = self.seen.saturating_add(1);
      self.unseen = 0;
    } else {
      self.seen = 0;
      self.unseen = self.unseen.saturating_add(1);
    }
    is_new
  }

  /// Goes on with the shot by one tick, once `watch` has had its turn.
  /// `rested` says whether the wait after the last shot is over, so that the
  /// draw may begin. Returns whether the arrow leaves the bow now, which is
  /// `DRAW_TICKS` ticks after the draw began, or as soon as the target is in
  /// sight after that.
  pub(crate) fn work(&mut self, rested: bool) -> bool {
    if self.drawn == 0 {
      if rested {
        self.drawn = 1;
      }
      return false;
    }
    if self.drawn < DRAW_TICKS {
      self.drawn += 1;
      return false;
    }
    let looses = self.seen > 0;
    if looses {
      self.drawn = 0;
    }
    looses
  }

  /// What its bow shows.
  pub(crate) fn stage(&self) -> BowStage {
    match self.drawn.checked_sub(1) {
      Some(ticks) => BowStage::after(ticks),
      None => BowStage::Rest,
    }
  }

  /// Whether it has seen its target for long enough to circle it.
  pub(crate) fn is_settled(&self) -> bool {
    self.seen >= SETTLE_TICKS
  }

  /// Notes a tick in which it walks straight to its target.
  pub(crate) fn walks(&mut self) {
    self.circled = 0;
  }

  /// Notes a tick in which it circles, and says whether it may change its
  /// way now, which is so once in `TURN_TICKS` ticks.
  pub(crate) fn circles(&mut self) -> bool {
    self.circled += 1;
    let due = self.circled >= TURN_TICKS;
    if due {
      self.circled = 0;
    }
    due
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The ticks at which an archer looses, whose target is in sight when
  /// `sees` says so, with a wait of `wait` ticks after each shot, in `ticks`
  /// ticks. It forgets the target as `Mob` has it do.
  fn shots(wait: u32, ticks: u32, sees: impl Fn(u32) -> bool) -> Vec<u32> {
    let mut archer = Archer::default();
    let mut rest = 0_u32;
    let mut out = Vec::new();
    for tick in 1..=ticks {
      rest = rest.saturating_sub(1);
      let seen = sees(tick);
      if !seen && !archer.keeps(EntityId::PLAYER) {
        archer = Archer::default();
        continue;
      }
      archer.watch(EntityId::PLAYER, seen);
      if archer.work(rest == 0) {
        rest = wait;
        out.push(tick);
      }
    }
    out
  }

  #[test]
  fn r689_a_shot_is_a_draw_and_a_wait_and_the_first_has_no_wait() {
    assert_eq!(shots(40, 200, |_| true), [21, 81, 141]);
    assert_eq!(shots(20, 120, |_| true), [21, 61, 101]);
  }

  #[test]
  fn r689_a_target_out_of_sight_is_waited_for_and_then_forgotten() {
    // The draw is over at tick 21. Hidden from tick 15 on for 60 ticks it is
    // shot at as it steps out, and after one more the draw begins anew.
    let hidden = |for_ticks: u32| {
      move |tick: u32| !(15..15 + for_ticks).contains(&tick)
    };
    assert_eq!(shots(40, 100, hidden(40)), [55]);
    assert_eq!(shots(40, 100, hidden(60)), [75]);
    assert_eq!(shots(40, 100, hidden(61)), [96]);
  }

  #[test]
  fn r691_the_stages_follow_the_ticks_of_the_draw() {
    let mut archer = Archer::default();
    assert_eq!(archer.stage(), BowStage::Rest);
    let mut stages = Vec::new();
    for _ in 0..40 {
      // Out of sight, so it holds the string at the end.
      archer.watch(EntityId::PLAYER, false);
      assert!(!archer.work(true));
      stages.push(archer.stage());
    }
    let count = |stage: BowStage| {
      stages.iter().filter(|held| **held == stage).count()
    };
    assert_eq!(count(BowStage::Slight), 13, "ticks 0 to 12");
    assert_eq!(count(BowStage::Half), 5, "ticks 13 to 17");
    assert_eq!(count(BowStage::Full), 22, "from tick 18 on");
    archer.watch(EntityId::PLAYER, true);
    assert!(archer.work(true), "and it looses at the first sight");
    assert_eq!(archer.stage(), BowStage::Rest);
  }

  #[test]
  fn r689_another_target_is_drawn_at_from_the_beginning() {
    let mut archer = Archer::default();
    for _ in 0..10 {
      archer.watch(EntityId::PLAYER, true);
      archer.work(true);
    }
    archer.watch(EntityId(7), true);
    assert!(!archer.keeps(EntityId::PLAYER) && archer.keeps(EntityId(7)));
    assert_eq!(archer.stage(), BowStage::Rest);
    assert!(!archer.is_settled());
  }

  #[test]
  fn r689_a_target_is_new_until_it_has_been_aimed_at() {
    let mut archer = Archer::default();
    assert!(archer.watch(EntityId::PLAYER, true), "the first one");
    assert!(!archer.watch(EntityId::PLAYER, true));
    // One that went out of its range for a moment has to wait as before.
    archer.lower();
    assert!(!archer.has_target());
    assert!(!archer.watch(EntityId::PLAYER, true));
    assert!(archer.watch(EntityId(7), true), "another one");
    assert!(archer.watch(EntityId::PLAYER, true), "and back again");
  }

  #[test]
  fn r689_it_may_change_its_way_once_in_20_ticks_of_circling() {
    let mut archer = Archer::default();
    let due = (1..=60).filter(|_| archer.circles()).count();
    assert_eq!(due, 3);
    for _ in 0..15 {
      assert!(!archer.circles());
    }
    archer.walks();
    assert!((0..19).all(|_| !archer.circles()), "counted anew");
    assert!(archer.circles());
  }
}
