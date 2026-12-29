//! Choir: what the creatures near the player are heard with, and when
//! (R608).
//!
//! A creature speaks now and then of its own accord. So that a crowd is no
//! wall of noise, no other one of its side does for some time after it, and
//! one whose time comes meanwhile stays silent and waits anew. One that has
//! just taken the player for its target is a warning and keeps its turn
//! until that time is over, and it speaks a second time soon after, when it
//! is nearer. The two sides are the hostile creatures and all others. Of the
//! steps that fall together the nearest is heard, and of the blows and
//! deaths a few. The numbers are in `VOICE_PLAN`.
//!
//! All chance here comes from a stream of its own, so that the world goes on
//! the same whether anybody hears it or not. Nothing of it is saved.
//!
//! WHAT IT COSTS, by estimate and not measured: for a creature out of
//! hearing a look into the map of the entities and two distances, some 50 ns
//! in a tick, and for one that is near about four times as much.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;

use haiku_content::{MobCue, MobKind, MobSound, VOICE_PLAN};
use haiku_core::{EntityId, Rng, Vec3};

use crate::mob_cry::MobCry;
use crate::throat::Throat;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the stream of the voices (structural, R608).
const SEED: u64 = 0x5EED_0608;

/// The most sounds that wait to be taken (structural). The session takes
/// them in every tick, and a store that nobody listens to keeps no more.
const MOST_CRIES: usize = 64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the creatures near the player are heard with, and when.
#[derive(Clone, Debug)]
pub(crate) struct Choir {
  /// The stream of all chance in it.
  rng: Rng,
  /// The throats of the creatures that are near.
  throats: BTreeMap<EntityId, Throat>,
  /// What is heard and was not taken yet.
  cries: Vec<MobCry>,
  /// How many sounds were made so far.
  count: u64,
  /// Ticks for which no friendly and no hostile creature speaks of its own
  /// accord.
  quiet: [u32; 2],
  /// Ticks for which none is heard to suffer from fire and the like.
  ache_rest: u32,
  /// How many were near and hurt or killed since the last `take`.
  blows: u32,
  /// Ticks for which no step is heard.
  step_rest: u32,
  /// The nearest step of this tick, and how far away it is.
  step: Option<(f64, MobCry)>,
  /// The kinds that came near so far, the grown and the young ones by
  /// themselves.
  met: Vec<(MobKind, bool)>,
  /// How many of them `take_met` has given out.
  told: usize,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Choir {
  /// A choir that nobody has joined.
  pub(crate) fn new() -> Choir {
    Choir {
      rng: Rng::new(SEED),
      throats: BTreeMap::new(),
      cries: Vec::new(),
      count: 0,
      quiet: [0; 2],
      ache_rest: 0,
      blows: 0,
      step_rest: 0,
      step: None,
      met: Vec::new(),
      told: 0,
    }
  }

  /// Begins a tick, before the creatures have theirs.
  pub(crate) fn begin(&mut self) {
    for quiet in &mut self.quiet {
      *quiet = quiet.saturating_sub(1);
    }
    self.ache_rest = self.ache_rest.saturating_sub(1);
    self.step_rest = self.step_rest.saturating_sub(1);
  }

  /// Ends a tick, after the creatures had theirs: the nearest step is heard,
  /// and those that are not near any more are forgotten.
  pub(crate) fn end(&mut self) {
    self.throats.retain(|_, throat| std::mem::take(&mut throat.near));
    if let Some((_, step)) = self.step.take() {
      if self.step_rest == 0 {
        self.step_rest = VOICE_PLAN.step_gap;
        self.say(step);
      }
    }
  }

  /// Takes what was heard since the last time, in order.
  pub(crate) fn take(&mut self) -> Vec<MobCry> {
    self.blows = 0;
    std::mem::take(&mut self.cries)
  }

  /// Notes that a creature of the kind and the age `form` is near.
  pub(crate) fn meet(&mut self, form: (MobKind, bool)) {
    if !self.met.contains(&form) {
      self.met.push(form);
    }
  }

  /// The kinds that came near for the first time since the last call, each
  /// with whether it was a young one.
  pub(crate) fn take_met(&mut self) -> Vec<(MobKind, bool)> {
    let new = self.met[self.told..].to_vec();
    self.told = self.met.len();
    new
  }

  /// The throat of the creature `id`, which is near in this tick. One that
  /// has just come near may speak at any time within its longest wait.
  pub(crate) fn throat(
    &mut self,
    id: EntityId,
    hostile: bool,
  ) -> &mut Throat {
    let rng = &mut self.rng;
    let longest = wait_of(hostile).1;
    let throat = self
      .throats
      .entry(id)
      .or_insert_with(|| Throat::new(rng.range_i32(1, longest)));
    throat.near = true;
    throat
  }

  /// Lets the creature `id` wait for its turn to speak of its own accord,
  /// one tick more. Returns `None` while it is silent, and when it speaks
  /// whether it has just taken the player for its target, which `hunts` says
  /// of this tick.
  ///
  /// `heard` says whether it is near enough to be heard. One that is not
  /// keeps its turn until it is, so that who comes near is soon heard. One
  /// that has just taken him for its target also keeps it while another one
  /// of its side was heard, so that none strikes without a warning. The
  /// first one often comes from the edge of hearing, so its next wait is a
  /// short one, and it is heard again before it is with him.
  ///
  /// # Panics
  ///
  /// When it has no throat in this tick.
  pub(crate) fn speaks(
    &mut self,
    id: EntityId,
    hostile: bool,
    hunts: bool,
    heard: bool,
  ) -> Option<bool> {
    let rng = &mut self.rng;
    let throat = self.throats.get_mut(&id).expect("who is near has one");
    if hunts {
      if throat.calm >= VOICE_PLAN.calm_ticks {
        let (least, most) = VOICE_PLAN.roused_wait;
        throat.roused = true;
        throat.wait = throat.wait.min(rng.range_i32(least, most));
      }
      throat.calm = 0;
    } else {
      throat.calm = throat.calm.saturating_add(1);
    }
    throat.wait = (throat.wait - 1).max(0);
    if throat.wait > 0 || !heard {
      return None;
    }
    let quiet = &mut self.quiet[usize::from(hostile)];
    if *quiet > 0 && throat.roused {
      return None;
    }
    let roused = std::mem::take(&mut throat.roused);
    let (least, most) = if roused {
      VOICE_PLAN.second_wait
    } else {
      wait_of(hostile)
    };
    throat.wait = rng.range_i32(least, most);
    if *quiet > 0 {
      return None;
    }
    *quiet = if hostile {
      VOICE_PLAN.hostile_gap
    } else {
      VOICE_PLAN.other_gap
    };
    Some(roused)
  }

  /// Whether a creature may be heard to suffer from fire and the like now.
  /// It is asked only when it would be, and then no other one may for a
  /// while.
  pub(crate) fn may_ache(&mut self) -> bool {
    let may = self.ache_rest == 0;
    if may {
      self.ache_rest = VOICE_PLAN.ache_gap;
    }
    may
  }

  /// Whether one more that is near and was hurt or killed is heard. It is
  /// asked only when it would be. Up to `most_blows` are between two times
  /// that `take` is called, which the session does once in a tick, after all
  /// that may hurt one: so many of a crowd in one blast.
  pub(crate) fn may_suffer(&mut self) -> bool {
    self.blows = self.blows.saturating_add(1);
    self.blows <= VOICE_PLAN.most_blows
  }

  /// A random number from 0 to 1 of the stream of the voices.
  pub(crate) fn roll(&mut self) -> f64 {
    self.rng.next_f64()
  }

  /// The sound of the creature `id` with its eyes at `at` that does `cue`,
  /// with the next number and its own pitch.
  pub(crate) fn compose(
    &mut self,
    id: EntityId,
    at: Vec3,
    (kind, young): (MobKind, bool),
    cue: MobCue,
  ) -> MobCry {
    self.count += 1;
    let sound = MobSound {
      kind,
      young,
      cue,
      pitch: pitch_of(id),
      pick: self.count,
    };
    MobCry { id, at, sound }
  }

  /// Has `cry` be heard. Beyond `MOST_CRIES` that nobody has taken it is
  /// dropped.
  pub(crate) fn say(&mut self, cry: MobCry) {
    if self.cries.len() < MOST_CRIES {
      self.cries.push(cry);
    }
  }

  /// Has the step `cry` be heard at the end of the tick, if none is nearer
  /// than `away` blocks.
  pub(crate) fn offer_step(&mut self, away: f64, cry: MobCry) {
    if self.step.is_none_or(|(least, _)| away < least) {
      self.step = Some((away, cry));
    }
  }

  /// How many creatures have a throat.
  #[cfg(test)]
  pub(crate) fn len(&self) -> usize {
    self.throats.len()
  }
}

/// The shortest and the longest wait between two times that a creature
/// speaks of its own accord.
fn wait_of(hostile: bool) -> (i32, i32) {
  if hostile {
    VOICE_PLAN.hostile_wait
  } else {
    VOICE_PLAN.other_wait
  }
}

/// The pitch of the creature `id`, the same as long as it is loaded.
fn pitch_of(id: EntityId) -> f32 {
  let roll = Rng::new(SEED ^ u64::from(id.0)).next_f32();
  1.0 + VOICE_PLAN.pitch_spread * (2.0 * roll - 1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Lets `n` creatures that are near speak for `ticks` ticks, and returns
  /// the ticks in which one was heard.
  fn heard_in(n: u32, hostile: bool, ticks: u32) -> Vec<u32> {
    let mut choir = Choir::new();
    let mut heard = Vec::new();
    for tick in 0..ticks {
      choir.begin();
      for id in (1..=n).map(EntityId) {
        choir.throat(id, hostile);
        if choir.speaks(id, hostile, false, true).is_some() {
          heard.push(tick);
        }
      }
      choir.end();
    }
    heard
  }

  #[test]
  fn r608_one_zombie_is_heard_every_5_to_15_seconds() {
    let heard = heard_in(1, true, 6_000);
    assert!((20..=60).contains(&heard.len()), "{} times", heard.len());
    for pair in heard.windows(2) {
      let wait = pair[1] - pair[0];
      assert!((100..=300).contains(&wait), "{wait} ticks");
    }
  }

  #[test]
  fn r608_twenty_of_a_kind_are_no_wall_of_noise() {
    // In five minutes, and never two within the gap of their side.
    for (hostile, gap, most) in [(true, 40, 150), (false, 80, 75)] {
      let heard = heard_in(20, hostile, 6_000);
      let alone = heard_in(1, hostile, 6_000).len();
      assert!(heard.len() <= most, "{} times", heard.len());
      assert!(heard.len() > alone, "a crowd is heard more often than one");
      let near = heard.windows(2).any(|pair| pair[1] - pair[0] < gap);
      assert!(!near, "two within {gap} ticks");
    }
  }

  #[test]
  fn r608_a_creature_speaks_soon_after_it_takes_him_for_its_target() {
    let mut choir = Choir::new();
    let id = EntityId(7);
    choir.throat(id, true).wait = 250;
    let mut turn = |hunts: bool, heard: bool| {
      choir.begin();
      choir.throat(id, true);
      let spoke = choir.speaks(id, true, hunts, heard);
      choir.end();
      spoke
    };
    for tick in 0..200 {
      assert_eq!(turn(false, true), None, "tick {tick}: 250 are to wait");
    }
    // It hunts him from out of hearing, and keeps its turn until it is near.
    for _ in 0..30 {
      assert_eq!(turn(true, false), None);
    }
    assert_eq!(turn(true, true), Some(true));
    // It is heard a second time soon after, when it is nearer, and then as
    // seldom as any other. Losing sight of him for a moment does not rouse
    // it again.
    let mut next = || {
      let mut turns = 1..=300;
      turns.find(|tick| turn(tick % 10 == 0, true) == Some(false))
    };
    let (second, third) = (next(), next());
    assert!(second.is_some_and(|t| (42..=60).contains(&t)), "{second:?}");
    assert!(third.is_some_and(|t| (100..=300).contains(&t)), "{third:?}");
  }

  #[test]
  fn r608_of_those_that_go_for_him_together_each_is_heard_in_its_turn() {
    // As the four vexes that a spawner makes in one tick.
    let mut choir = Choir::new();
    let mut silent: Vec<EntityId> = (1..=4).map(EntityId).collect();
    let mut heard = Vec::new();
    for tick in 0..150 {
      choir.begin();
      silent.retain(|&id| {
        choir.throat(id, true);
        let spoke = choir.speaks(id, true, true, true);
        if spoke == Some(true) {
          heard.push(tick);
        }
        spoke.is_none()
      });
      choir.end();
    }
    assert_eq!(heard.len(), 4, "each has warned him: {heard:?}");
    assert!(heard[0] < 20, "{heard:?}");
    let in_turn = heard.windows(2).all(|pair| pair[1] - pair[0] == 40);
    assert!(in_turn, "{heard:?}");
  }

  #[test]
  fn r608_of_the_steps_of_a_tick_the_nearest_is_heard() {
    let mut choir = Choir::new();
    let mut heard = Vec::new();
    for _ in 0..4 {
      choir.begin();
      for (id, away) in [(1, 5.0), (2, 3.0), (3, 4.0)] {
        let form = (MobKind::Zombie, false);
        let step =
          choir.compose(EntityId(id), Vec3::ZERO, form, MobCue::Step);
        choir.offer_step(away, step);
      }
      choir.end();
      heard.push(choir.take().iter().map(|cry| cry.id.0).sum::<u32>());
    }
    assert_eq!(heard, [2, 0, 2, 0], "and none in the next tick");
  }

  #[test]
  fn r608_each_creature_has_a_pitch_of_its_own() {
    let ids = (1..40).map(EntityId);
    let pitches: Vec<f32> = ids.map(pitch_of).collect();
    assert_eq!(pitch_of(EntityId(1)), pitches[0], "and keeps it");
    let (low, high) = (1.0 - 0.081, 1.0 + 0.081);
    assert!(pitches.iter().all(|p| (low..=high).contains(p)), "{pitches:?}");
    let mean = pitches.iter().sum::<f32>() / pitches.len() as f32;
    assert!((mean - 1.0).abs() < 0.03, "{mean}");
    assert!(pitches.windows(2).all(|pair| pair[0] != pair[1]));
  }

  #[test]
  fn r608_what_nobody_takes_does_not_pile_up() {
    let mut choir = Choir::new();
    for _ in 0..1_000 {
      let form = (MobKind::Pig, true);
      let cry = choir.compose(EntityId(1), Vec3::ZERO, form, MobCue::Hurt);
      choir.say(cry);
      choir.meet(form);
    }
    assert_eq!(choir.take().len(), MOST_CRIES);
    assert!(choir.take().is_empty());
    assert_eq!(choir.take_met(), [(MobKind::Pig, true)]);
    assert!(choir.take_met().is_empty(), "each is told once");
  }
}
