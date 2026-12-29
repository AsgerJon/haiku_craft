//! ScoreClocks: which rows of the score of the dragon are due
//! (docs/dragon_design.md, 10.6; R647).
//!
//! It is told in each tick where the story stands, and compares that with
//! what it was told in the tick before. So a clock that stands still plays
//! nothing twice. After a load, or a return to the End, it has been told
//! nothing yet: it only takes note, and goes on with the next row.
//!
//! A clock that jumps, which a command alone can make it do, plays the rows
//! of the tick that it jumps to and none of those between. The command for
//! the strike of a crystal hangs on that. One that jumps back to its first
//! tick is told from there on once more, so the owner can look at an end as
//! often as he likes. And the dread of a crystal that a command takes away
//! ends with it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_audio::Sound;
use haiku_core::{DragonAct, Tower, TowerStage, TICKS_PER_SECOND};

use super::score_act::ScoreAct;
use super::score_clock::ScoreClock;
use super::score_rows::acts_in;
use super::score_spot::ScoreSpot;
use super::score_time::ScoreTime;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks since the glass broke of a tower whose blast nobody has heard:
/// later than every row of a crystal.
const LONG_AGO: u32 = 1_000_000;

/// The dread of a crystal, whose whole swell takes 14.46 seconds as it was
/// recorded: its pitch is this number through the seconds that are left, 2
/// at most, so that it ends with them (docs/dragon_design.md, 10.3; APPROX).
const SWELLS: (f32, f32) = (14.46, 2.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A row that is due, with the tower that it belongs to, 0 to 3; `None` for
/// what has no tower.
pub(super) type Due = (Option<usize>, ScoreAct);

/// The clocks of the story as they were in the tick before. Runtime only.
#[derive(Clone, Debug, Default)]
pub(super) struct ScoreClocks {
  /// The act and its clock; `None` before the first tick.
  act: Option<(DragonAct, u32)>,
  /// The stage of each tower, and the ticks since its glass broke, which run
  /// on by themselves once it has blown up; `None` before the first tick.
  towers: Option<[(TowerStage, u32); 4]>,
  /// The least ticks that were left of the fall.
  left: Option<u32>,
  /// The ticks since he has landed.
  landed: Option<u32>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The ticks of a clock whose rows are due when it stands at `now`, and
/// stood at `last` in the tick before. One that has just `begun` is told
/// from its first row on, also when it has run on by one already.
fn due(begun: bool, last: u32, now: u32) -> Range<u32> {
  if begun && now <= 1 {
    0..now + 1
  } else if begun || now != last {
    now..now + 1
  } else {
    now..now
  }
}

/// The dread under the clock of a crystal of which `left` ticks are left.
fn dread(left: u32) -> ScoreAct {
  let (whole, most) = SWELLS;
  let seconds = left.max(1) as f32 / TICKS_PER_SECOND as f32;
  let pitch = (whole / seconds).min(most);
  ScoreAct::Sound(Sound::CrystalDread, pitch, ScoreSpot::Floor)
}

/// Whether the dread under the clock of a crystal sounds on for nothing. The
/// crystal was as `before` in the tick before, and is gone now without its
/// blast, or its clock has jumped: a command has done it.
fn is_broken_off(before: (TowerStage, u32), tower: &Tower) -> bool {
  let (stage, last) = before;
  let sounds = stage == TowerStage::Broken
    && (Tower::LANDS..Tower::BLAST).contains(&last);
  let goes_on = match tower.stage {
    TowerStage::Broken => (last..=last + 1).contains(&tower.clock),
    TowerStage::Torn => true,
    TowerStage::Whole | TowerStage::Down => false,
  };
  sounds && !goes_on
}

impl ScoreClocks {
  /// The clocks of a story of which nothing has happened yet, so that
  /// whatever comes next is told from there on.
  pub(super) fn before_all() -> ScoreClocks {
    ScoreClocks {
      act: Some((DragonAct::Unmet, 0)),
      towers: Some([(TowerStage::Whole, 0); 4]),
      left: None,
      landed: None,
    }
  }

  /// The rows that are due now that the story stands at `time`: those of the
  /// act, and then those of each tower.
  ///
  /// One who `returns` to the stage hears the dread of each crystal that
  /// ticks, as one does after a load. So he does when the dread of another
  /// one had to be ended (`is_broken_off`), since all sounds end with it.
  pub(super) fn hear(
    &mut self,
    time: &ScoreTime,
    returns: bool,
  ) -> Vec<Due> {
    let mut out = Vec::new();
    let before = self.act.replace((time.act, time.clock));
    if let (Some((act, last)), Some(clock)) =
      (before, ScoreClock::of(time.act))
    {
      let begins = act != time.act || time.clock < last;
      let ticks = due(begins, last, time.clock);
      let acts = acts_in(clock, ticks).into_iter();
      out.extend(acts.map(|act| (None, act)));
    }
    if time.act != DragonAct::Falling {
      self.left = None;
    }
    let first = self.towers.is_none();
    let mut towers = self
      .towers
      .unwrap_or(time.towers.map(|tower| (tower.stage, LONG_AGO)));
    let mut pairs = towers.iter().zip(&time.towers);
    let ends = pairs.any(|(before, tower)| is_broken_off(*before, tower));
    if ends {
      // Before all others, or it would end what begins in this tick.
      out.insert(0, (None, ScoreAct::Quiet));
    }
    let anew = first || returns || ends;
    for (number, before) in towers.iter_mut().enumerate() {
      let tower = &time.towers[number];
      let (now, acts) = hear_tower(*before, tower, anew);
      *before = now;
      out.extend(acts.into_iter().map(|act| (Some(number), act)));
    }
    self.towers = Some(towers);
    out
  }

  /// The rows of the fall that are due now that `left` ticks of it are left,
  /// each once, however the count goes to and fro. The first count is only
  /// noted.
  pub(super) fn hear_fall(&mut self, left: Option<u32>) -> Vec<Due> {
    let Some(left) = left else {
      return Vec::new();
    };
    let last = self.left.unwrap_or(left);
    let low = last.min(left);
    self.left = Some(low);
    let acts = acts_in(ScoreClock::Fall, low..last).into_iter();
    acts.map(|act| (None, act)).collect()
  }

  /// The rows after the landing that are due now that he has landed `landed`
  /// ticks ago.
  pub(super) fn hear_landing(&mut self, landed: Option<u32>) -> Vec<Due> {
    let before = std::mem::replace(&mut self.landed, landed);
    let Some(now) = landed else {
      return Vec::new();
    };
    let ticks = match before {
      Some(last) => due(false, last, now),
      None if now <= 1 => due(true, 0, now),
      None => return Vec::new(),
    };
    let acts = acts_in(ScoreClock::Landing, ticks).into_iter();
    acts.map(|act| (None, act)).collect()
  }
}

/// What a tower does that was as `before` in the tick before, its stage and
/// the ticks since its glass broke, and is `tower` now: how it is noted, and
/// what is due.
///
/// `anew` is the first look at it, or one after a while in which he heard
/// nothing: of a crystal that ticks he hears the dread, and no row but that
/// of this very tick.
fn hear_tower(
  before: (TowerStage, u32),
  tower: &Tower,
  anew: bool,
) -> ((TowerStage, u32), Vec<ScoreAct>) {
  let (stage, last) = before;
  let since = match (tower.stage, stage) {
    (TowerStage::Whole, _) => 0,
    (TowerStage::Broken, _) => tower.clock,
    (TowerStage::Torn, TowerStage::Broken) => Tower::BLAST,
    (_, TowerStage::Torn | TowerStage::Down) => last.saturating_add(1),
    _ => LONG_AGO,
  };
  let now = (tower.stage, since);
  let resumed = tower.left().map(dread).into_iter();
  if tower.stage == TowerStage::Whole {
    return (now, Vec::new());
  }
  if anew && last == LONG_AGO {
    return (now, resumed.collect());
  }
  let ticks = due(stage == TowerStage::Whole, last, since);
  // The dread begins with the strike. A clock that has jumped over that, or
  // one that he comes back to, goes on with what is left of it.
  let jumps = !ticks.is_empty() && ticks.start > last + 1;
  let mut acts = acts_in(ScoreClock::Crystal, ticks);
  if (anew || jumps) && since > Tower::LANDS {
    acts.extend(resumed);
  }
  if tower.stage == TowerStage::Down && stage != TowerStage::Down {
    acts.extend(acts_in(ScoreClock::Ruin, 0..1));
  }
  (now, acts)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::{DragonRecord, StoryTick};

  /// One tick of `record` while he is there, and what the score hears of it.
  fn step(clocks: &mut ScoreClocks, record: &mut DragonRecord) -> Vec<Due> {
    record.tick(StoryTick {
      on_stage: true,
      left_platform: true,
      sees_her: true,
      landed: false,
    });
    clocks.hear(&ScoreTime::of(record), false)
  }

  /// What the score hears in `ticks` ticks of `record`.
  fn run(
    clocks: &mut ScoreClocks,
    record: &mut DragonRecord,
    ticks: u32,
  ) -> Vec<Due> {
    (0..ticks).flat_map(|_| step(clocks, record)).collect()
  }

  /// The rows of `clock` in `ticks`, as those of the tower `tower`.
  fn table(
    tower: Option<usize>,
    clock: ScoreClock,
    ticks: Range<u32>,
  ) -> Vec<Due> {
    let acts = acts_in(clock, ticks).into_iter();
    acts.map(|act| (tower, act)).collect()
  }

  /// A story in the act `act` at `clock`.
  fn story(act: DragonAct, clock: u32) -> DragonRecord {
    DragonRecord {
      act,
      clock,
      ..DragonRecord::default()
    }
  }

  /// A story in which the glass of the first tower broke `clock` ticks ago.
  fn broken(clock: u32) -> DragonRecord {
    let mut record = story(DragonAct::Circling, 0);
    record.towers[0] = Tower {
      stage: TowerStage::Broken,
      clock,
      struck: 0,
    };
    record
  }

  #[test]
  fn r647_the_whole_story_tells_every_row_once_and_in_order() {
    let mut record = DragonRecord::default();
    let mut clocks = ScoreClocks::default();
    assert!(clocks.hear(&ScoreTime::of(&record), false).is_empty());
    let told = run(&mut clocks, &mut record, 1 + DragonRecord::COMES);
    assert_eq!(record.act, DragonAct::Circling);
    let coming = table(None, ScoreClock::Coming, 0..DragonRecord::COMES);
    assert_eq!(told, coming);

    // Four crystals, 10 ticks apart, and ruins whose clocks each blow sets
    // back to 0.
    let mut told = Vec::new();
    for tower in 0..4 {
      assert!(record.break_glass(tower));
      told.extend(run(&mut clocks, &mut record, 10));
    }
    told.extend(run(&mut clocks, &mut record, 520));
    for tower in 0..4 {
      for side in 0..6 {
        record.strike_tower(tower, side);
        told.extend(run(&mut clocks, &mut record, 2));
      }
    }
    for tower in 0..4 {
      let own: Vec<Due> =
        told.iter().filter(|due| due.0 == Some(tower)).copied().collect();
      let over = Tower::BLAST + 7;
      let mut wanted = table(Some(tower), ScoreClock::Crystal, 0..over);
      wanted.extend(table(Some(tower), ScoreClock::Ruin, 0..1));
      assert_eq!(own, wanted, "tower {tower}");
    }

    // The last blow has begun the breaking of the lock two ticks ago.
    assert_eq!((record.act, record.clock), (DragonAct::LockBreaks, 1));
    let lock = run(&mut clocks, &mut record, DragonRecord::LOCK - 1);
    let wanted = table(None, ScoreClock::Lock, 0..DragonRecord::LOCK);
    assert_eq!(lock, wanted);
    assert_eq!(record.act, DragonAct::Angry);
    assert!(run(&mut clocks, &mut record, 100).is_empty());

    // The fight strikes her heart after the story has ticked, so the first
    // tick of the end is told at 0.
    for _ in 0..6 {
      record.strike_heart(false);
    }
    let mut told = clocks.hear(&ScoreTime::of(&record), false);
    told.extend(run(&mut clocks, &mut record, DragonRecord::BY_ARROWS - 1));
    let over = DragonRecord::BY_ARROWS;
    assert_eq!(told, table(None, ScoreClock::ByArrows, 0..over));
    let told = run(&mut clocks, &mut record, 282);
    assert_eq!(record.act, DragonAct::Falling);
    assert_eq!(told, table(None, ScoreClock::Wreck, 0..282));
  }

  #[test]
  fn r647_a_load_in_the_middle_of_a_table_goes_on_with_the_next_row() {
    let acts = [
      (DragonAct::Coming, ScoreClock::Coming, DragonRecord::COMES),
      (DragonAct::LockBreaks, ScoreClock::Lock, DragonRecord::LOCK),
      (
        DragonAct::ByArrows,
        ScoreClock::ByArrows,
        DragonRecord::BY_ARROWS,
      ),
      (DragonAct::ByHand, ScoreClock::ByHand, DragonRecord::BY_HAND),
      (DragonAct::Falling, ScoreClock::Wreck, 282),
    ];
    for (act, clock, over) in acts {
      for at in (0..over - 1).step_by(3) {
        let mut record = story(act, at);
        let mut clocks = ScoreClocks::default();
        let first = clocks.hear(&ScoreTime::of(&record), false);
        assert!(first.is_empty(), "{act:?} at {at}: {first:?}");
        let told = run(&mut clocks, &mut record, over - 1 - at);
        let wanted = table(None, clock, at + 1..over);
        assert_eq!(told, wanted, "{act:?} at {at}");
      }
    }
  }

  #[test]
  fn r647_a_crystal_that_is_loaded_goes_on_with_what_is_left_of_the_dread() {
    for at in (0..Tower::BLAST).step_by(4) {
      let mut record = broken(at);
      let mut clocks = ScoreClocks::default();
      let first = clocks.hear(&ScoreTime::of(&record), false);
      match (record.towers[0].left(), &first[..]) {
        (None, []) => {}
        (
          Some(left),
          [(Some(0), ScoreAct::Sound(Sound::CrystalDread, pitch, _))],
        ) => {
          let seconds = left as f32 / 20.0;
          let wanted = (14.46 / seconds).min(2.0);
          assert!((pitch - wanted).abs() < 1e-5, "{at}: {pitch}");
        }
        (left, other) => panic!("{at}, {left:?}: {other:?}"),
      }
      let told = run(&mut clocks, &mut record, Tower::BLAST + 5 - at);
      let over = Tower::BLAST + 6;
      let wanted = table(Some(0), ScoreClock::Crystal, at + 1..over);
      assert_eq!(told, wanted, "{at}");
    }
    // The whole of it is that of the table.
    let whole = dread(Tower::BLAST - Tower::LANDS);
    let ScoreAct::Sound(_, pitch, _) = whole else {
      panic!("it is a sound: {whole:?}");
    };
    assert!((pitch - 1.291).abs() < 1e-3);
    // Who comes back to it hears it too.
    let mut clocks = ScoreClocks::default();
    let time = |clock: u32| ScoreTime::of(&broken(clock));
    clocks.hear(&time(200), false);
    assert_eq!(clocks.hear(&time(201), true), [(Some(0), dread(99))]);
  }

  #[test]
  fn r647_a_clock_that_stands_still_plays_nothing_twice() {
    for (act, at) in [
      (DragonAct::ByHand, DragonRecord::WAITS_AT),
      (DragonAct::Coming, 168),
      (DragonAct::ByArrows, 0),
    ] {
      let mut clocks = ScoreClocks::before_all();
      let time = ScoreTime::of(&story(act, at));
      let told = clocks.hear(&time, false);
      let clock = ScoreClock::of(act).expect("it has a table");
      assert_eq!(told, table(None, clock, at..at + 1), "{act:?}");
      for _ in 0..3 {
        assert!(clocks.hear(&time, false).is_empty(), "{act:?}");
      }
    }
    // `dragon end hand` once more in the middle of it begins it anew.
    let mut clocks = ScoreClocks::before_all();
    let mut record = story(DragonAct::ByHand, 90);
    clocks.hear(&ScoreTime::of(&record), false);
    record.clock = 0;
    let told = step(&mut clocks, &mut record);
    assert_eq!(told, table(None, ScoreClock::ByHand, 0..2));
  }

  #[test]
  fn r647_the_dread_ends_with_a_crystal_that_a_command_takes_away() {
    let mut record = broken(200);
    record.towers[1] = Tower {
      clock: 250,
      ..record.towers[0]
    };
    let mut clocks = ScoreClocks::default();
    clocks.hear(&ScoreTime::of(&record), false);
    // `dragon tower 1 down`: all is silent, and the other one is heard again
    // with what is left of its time.
    record.towers[0] = Tower::DOWN;
    let mut wanted = vec![(None, ScoreAct::Quiet)];
    wanted.extend(table(Some(0), ScoreClock::Ruin, 0..1));
    wanted.push((Some(1), dread(49)));
    assert_eq!(step(&mut clocks, &mut record), wanted);
    // A clock that is set back: another dread takes the place of its own.
    let begins = Tower::BLAST - 60;
    record.towers[1].clock = begins;
    let mut wanted = vec![(None, ScoreAct::Quiet)];
    let next = begins + 1..begins + 2;
    wanted.extend(table(Some(1), ScoreClock::Crystal, next));
    wanted.push((Some(1), dread(59)));
    assert_eq!(step(&mut clocks, &mut record), wanted);
    // A blast cuts nothing off.
    let told = run(&mut clocks, &mut record, 70);
    assert!(told.iter().all(|due| due.1 != ScoreAct::Quiet), "{told:?}");
  }

  #[test]
  fn r647_a_command_has_the_strike_and_the_blast_heard() {
    let strike = table(Some(0), ScoreClock::Crystal, 76..77);
    for before in [None, Some(30)] {
      let mut clocks = ScoreClocks::before_all();
      if let Some(clock) = before {
        clocks.hear(&ScoreTime::of(&broken(clock)), false);
      }
      // `dragon tower 1 land` sets the clock to 75, and it ticks.
      let mut record = broken(Tower::LANDS - 1);
      assert_eq!(step(&mut clocks, &mut record), strike, "{before:?}");
    }
    // `dragon tower 1 blast`: 3 seconds of the dread, then the blast.
    let mut clocks = ScoreClocks::before_all();
    let begins = Tower::BLAST - 60;
    let mut record = broken(begins);
    let next = begins + 1..begins + 2;
    let mut wanted = table(Some(0), ScoreClock::Crystal, next);
    wanted.push((Some(0), dread(59)));
    assert_eq!(step(&mut clocks, &mut record), wanted);
    let told = run(&mut clocks, &mut record, 70);
    let rest = begins + 2..begins + 72;
    assert_eq!(told, table(Some(0), ScoreClock::Crystal, rest));
    // `dragon tower 1 down`: a stud goes out and nothing else.
    let mut clocks = ScoreClocks::before_all();
    let mut record = story(DragonAct::Circling, 0);
    record.towers[0] = Tower::DOWN;
    let told = run(&mut clocks, &mut record, 9);
    assert_eq!(told, table(Some(0), ScoreClock::Ruin, 0..1));
  }

  #[test]
  fn r647_the_bell_rings_once_and_the_landing_is_told_once() {
    let mut clocks = ScoreClocks::default();
    let bell = table(None, ScoreClock::Fall, 60..61);
    let mut told = Vec::new();
    for left in [None, Some(62), Some(61), Some(62), Some(58), Some(61)] {
      told.extend(clocks.hear_fall(left));
    }
    assert_eq!(told, bell);
    for left in (0..61).rev() {
      assert!(clocks.hear_fall(Some(left)).is_empty(), "{left}");
    }
    // Who is loaded in the last ticks hears no bell.
    let mut clocks = ScoreClocks::default();
    assert!(clocks.hear_fall(Some(60)).is_empty());
    assert!(clocks.hear_fall(Some(59)).is_empty());

    let all = table(None, ScoreClock::Landing, 0..100);
    for first in [0, 1] {
      let mut clocks = ScoreClocks::default();
      assert!(clocks.hear_landing(None).is_empty());
      let told: Vec<Due> = (first..100)
        .flat_map(|t| clocks.hear_landing(Some(t)))
        .collect();
      assert_eq!(told, all, "from {first} on");
    }
  }
}
