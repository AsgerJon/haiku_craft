//! TallyMotion: how a gate before the challenge rooms moves and wakes from
//! tick to tick (docs/challenge_gates_design.md, 5 and 7; R697).
//!
//! It knows neither the world nor who comes: `Session::tick_tallies` tells
//! it, and makes the blocks agree with it. So the leaves, the bar, the marks
//! and the way through are worked out in one place.
//!
//! THE COUNT. A gate that wakes for one who has not won its arena counts
//! itself: one stroke after the other takes light, each with its note. When
//! he calls it before it is done, the strokes that are still dark take light
//! one a tick, and only then the gate parts. So its tune is always heard to
//! its end.
//!
//! A FIGHT begins and ends in the tick before the one in which a gate hears
//! of it, since the fights go after the gates in a tick. Its slam and its
//! opening after the fight count from there, so in the first tick that they
//! are seen they are one tick old.
//!
//! Nothing of it is saved. A gate that comes into range begins at rest, as
//! its blocks say.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  tally_of, tally_ticks, tally_track, TallyLight, TallyMove, TallySight,
  TallyTrack, TALLY_AFTER, TALLY_COUNT_STEP, TALLY_FREE, TALLY_LEAD,
  TALLY_LEVELS, TALLY_LINGER, TALLY_MEET,
};

use crate::tally_gate::TallyGate;
use crate::tally_news::TallyNews;
use crate::tally_told::TallyTold;
use crate::tally_voice::TallyVoice;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of the slam from which on the leaves of each gate rest. A gate
/// that is shut already as a fight begins, as the one at the other end of
/// the arena is, begins there: only its bar comes, and no leaf jumps.
const SLAM_RESTS: [f32; TALLY_LEVELS] = [9.0, 6.0, 9.0, 7.0, 6.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The leaves, the bar and the light of one gate (R697).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TallyMotion {
  /// Its level, 1 to 5.
  level: u8,
  /// What its leaves do.
  moves: TallyMove,
  /// The ticks into `moves` at the last tick and at this one, 0 while it
  /// rests. They lie between two whole ones after a turn on the way
  /// (`TallyMove::Closing`).
  ticks: (f32, f32),
  /// How far it is awake.
  light: TallyLight,
  /// The ticks that it still stays open for when nobody calls.
  waits: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyMotion {
  /// A gate of `level` that sleeps, and rests as its blocks say, `open` or
  /// shut.
  pub(crate) fn resting(level: u8, open: bool) -> TallyMotion {
    TallyMotion {
      level,
      moves: if open {
        TallyMove::Open
      } else {
        TallyMove::Shut
      },
      ticks: (0.0, 0.0),
      light: TallyLight::Rest,
      waits: if open { TALLY_LINGER } else { 0 },
    }
  }

  /// Goes on by one tick by what `news` says of it, and returns what is
  /// heard.
  ///
  /// A gate that has begun to open opens the whole way. While it shuts it
  /// turns round when somebody comes, from where it is and without a sound
  /// of its own.
  pub(crate) fn step(&mut self, news: TallyNews) -> Vec<TallyVoice> {
    let over = if news.told == TallyTold::Barred {
      None
    } else {
      // Of a fight that ended without a word nobody has won anything.
      news.over.or_else(|| self.is_barred().then_some(false))
    };
    let mut heard = self.shine(news, over);
    heard.extend(self.go(news, over));
    if self.is_red() {
      self.light = TallyLight::Wave;
    }
    heard
  }

  /// Brings the light on by one tick, and returns the note of a stroke that
  /// begins to take light, or what the end of a fight is heard with.
  fn shine(
    &mut self,
    news: TallyNews,
    over: Option<bool>,
  ) -> Vec<TallyVoice> {
    if let Some(won) = over {
      self.light = if won {
        TallyLight::Won(1.0)
      } else {
        TallyLight::Lost(1.0)
      };
      return TallyVoice::end(self.level, won);
    }
    let after = TALLY_AFTER as f32;
    let fights = news.told == TallyTold::Barred;
    // One who comes from the side of the arena, after it is won, wakes it by
    // his call.
    let wakes = news.seen || !(fights || news.told == TallyTold::Quiet);
    let stays = wakes || fights || self.moves != TallyMove::Shut;
    let mut stroke = None;
    self.light = match self.light {
      TallyLight::Rest if news.seen && news.counts => {
        stroke = Some(0);
        TallyLight::Count {
          lit: 0,
          ticks: 0.0,
        }
      }
      TallyLight::Rest if wakes => TallyLight::Waking(0.0),
      TallyLight::Rest => TallyLight::Rest,
      _ if !stays => TallyLight::Rest,
      // The strokes are behind him when a fight begins, and are red soon.
      TallyLight::Count { lit, ticks } if fights => {
        TallyLight::Count { lit, ticks }
      }
      TallyLight::Count { lit, ticks } => {
        let hurries = news.told == TallyTold::Called;
        let step = tally_of(TALLY_COUNT_STEP, self.level) as f32;
        if !hurries && ticks + 1.0 < step {
          TallyLight::Count {
            lit,
            ticks: ticks + 1.0,
          }
        } else if lit + 1 < self.level {
          stroke = Some(lit + 1);
          TallyLight::Count {
            lit: lit + 1,
            ticks: 0.0,
          }
        } else {
          TallyLight::Waking(0.0)
        }
      }
      TallyLight::Waking(ticks) if ticks + 1.0 < after => {
        TallyLight::Waking(ticks + 1.0)
      }
      TallyLight::Won(ticks) if ticks + 1.0 < after => {
        TallyLight::Won(ticks + 1.0)
      }
      TallyLight::Lost(ticks) if ticks + 1.0 < after => {
        TallyLight::Lost(ticks + 1.0)
      }
      TallyLight::Waking(_)
      | TallyLight::Won(_)
      | TallyLight::Lost(_)
      | TallyLight::Awake
      | TallyLight::Wave => TallyLight::Awake,
    };
    match stroke {
      Some(number) => TallyVoice::note(self.level, number),
      None => Vec::new(),
    }
  }

  /// Moves the leaves and the bar by one tick, and returns what is heard of
  /// them.
  fn go(&mut self, news: TallyNews, over: Option<bool>) -> Vec<TallyVoice> {
    self.waits = match news.told {
      TallyTold::Held | TallyTold::Won | TallyTold::Called => TALLY_LINGER,
      TallyTold::Barred | TallyTold::Lost => 0,
      TallyTold::Quiet if over.is_some() => TALLY_LINGER,
      TallyTold::Quiet => self.waits.saturating_sub(1),
    };
    if news.told == TallyTold::Barred {
      return self.slam();
    }
    if over.is_some() && self.is_barred() {
      return self.unbar();
    }
    // The tune is heard to its end before the gate parts for one who comes.
    // For a body that is in it already it opens at once.
    let counts = matches!(self.light, TallyLight::Count { .. });
    let parts = match news.told {
      TallyTold::Called => !counts,
      TallyTold::Quiet => over.is_some(),
      _ => true,
    };
    let quiet = news.told == TallyTold::Quiet;
    let lead = tally_of(TALLY_LEAD, self.level) as f32;
    match self.moves {
      TallyMove::Shut if parts => self.part(0.0, news.jumps),
      TallyMove::Closing if !quiet => {
        let back = self.ticks.1 / 2.0;
        let whole = tally_ticks(self.level, TallyMove::Opening) as f32;
        self.part(whole - back, news.jumps)
      }
      TallyMove::Open if quiet && self.waits == 0 => {
        self.moves = TallyMove::Closing;
        self.ticks = (0.0, 0.0);
        Vec::new()
      }
      // The bar has gone and the leaves would begin to swing.
      TallyMove::Won if news.jumps && self.ticks.1 < lead => {
        self.rest(TallyMove::Open);
        Vec::new()
      }
      _ => self.run_on(),
    }
  }

  /// Begins to open, from the tick `from` of the opening. When a body stands
  /// where the leaves swing (`jumps`), which only a load, a pearl or a
  /// command can bring about, they are at their end at once.
  fn part(&mut self, from: f32, jumps: bool) -> Vec<TallyVoice> {
    self.moves = TallyMove::Opening;
    self.ticks = (from, from);
    if jumps {
      self.rest(TallyMove::Open);
    }
    if from > 0.0 {
      return Vec::new();
    }
    TallyVoice::of_move(self.level, TallyMove::Opening, -1.0, 0.0)
  }

  /// Falls shut, or goes on to, and then stands barred. The fight began in
  /// the tick before the first one in which the gate hears of it.
  fn slam(&mut self) -> Vec<TallyVoice> {
    if self.is_barred() {
      return self.run_on();
    }
    // Of a gate that is shut already only what comes after is heard, and of
    // any other all, also when it was half way.
    let (from, after) = if self.moves == TallyMove::Shut {
      let rests = tally_of(SLAM_RESTS, self.level);
      (rests, rests)
    } else {
      (self.tick_in(TallyMove::Slam), -1.0)
    };
    self.moves = TallyMove::Slam;
    self.ticks = (from, from + 1.0);
    TallyVoice::of_move(self.level, TallyMove::Slam, after, from + 1.0)
  }

  /// The fight is over: the bar lifts, and then the gate opens. The fight
  /// ended in the tick before this one. One whose leaves have not met yet
  /// has no bar to lift and turns round.
  fn unbar(&mut self) -> Vec<TallyVoice> {
    if !self.is_red() {
      let from = self.tick_in(TallyMove::Opening);
      return self.part(from, false);
    }
    self.moves = TallyMove::Won;
    self.ticks = (0.0, 1.0);
    TallyVoice::of_move(self.level, TallyMove::Won, -1.0, 1.0)
  }

  /// Goes on by one tick in the movement that is under way, and comes to
  /// rest in the tick after its last one.
  fn run_on(&mut self) -> Vec<TallyVoice> {
    let last = tally_ticks(self.level, self.moves) as f32;
    let now = self.ticks.1;
    if now >= last {
      self.rest(match self.moves {
        TallyMove::Opening | TallyMove::Won => TallyMove::Open,
        TallyMove::Closing => TallyMove::Shut,
        TallyMove::Slam => TallyMove::Barred,
        resting => resting,
      });
      return Vec::new();
    }
    let next = (now + 1.0).min(last);
    self.ticks = (now, next);
    let leaf = |tick: f32| {
      tally_track(self.level, self.moves, TallyTrack::Leaf, tick)
    };
    let meets = leaf(now) > 0.0 && leaf(next) <= 0.0;
    if self.moves == TallyMove::Closing && meets {
      return vec![TallyVoice::softly(self.level)];
    }
    TallyVoice::of_move(self.level, self.moves, now, next)
  }

  /// Comes to rest, `Shut`, `Open` or `Barred`.
  fn rest(&mut self, moves: TallyMove) {
    self.moves = moves;
    self.ticks = (0.0, 0.0);
  }

  /// The first whole tick of `moves`, the opening or the slam, at which the
  /// leaves are as far on that way as they are now, so that they go on from
  /// where they are.
  ///
  /// # Panics
  ///
  /// When they are farther than that movement ever brings them, which no
  /// other one does.
  fn tick_in(&self, moves: TallyMove) -> f32 {
    let leaf = |moves: TallyMove, tick: f32| {
      tally_track(self.level, moves, TallyTrack::Leaf, tick)
    };
    let now = leaf(self.moves, self.ticks.1);
    let opens = moves == TallyMove::Opening;
    let last = tally_ticks(self.level, moves);
    let there = |tick: &u32| {
      let then = leaf(moves, *tick as f32);
      if opens {
        then >= now
      } else {
        then <= now
      }
    };
    let tick = (0..=last).find(there);
    tick.expect("the leaves are on their way") as f32
  }

  /// Whether it is barred, or falls shut to be so.
  pub(crate) fn is_barred(&self) -> bool {
    matches!(self.moves, TallyMove::Slam | TallyMove::Barred)
  }

  /// Whether its bar lifts after a fight and it opens then.
  pub(crate) fn is_lifted(&self) -> bool {
    self.moves == TallyMove::Won
  }

  /// Whether nobody sees through it: it stands shut, barred or not.
  pub(crate) fn is_closed(&self) -> bool {
    matches!(self.moves, TallyMove::Shut | TallyMove::Barred)
  }

  /// Whether nothing of it goes on: it stands shut and sleeps.
  pub(crate) fn is_asleep(&self) -> bool {
    self.moves == TallyMove::Shut && self.light == TallyLight::Rest
  }

  /// Whether its marks are red: a fight runs and the leaves have met.
  fn is_red(&self) -> bool {
    match self.moves {
      TallyMove::Barred => true,
      TallyMove::Slam => {
        self.ticks.1 >= tally_of(TALLY_MEET, self.level) as f32
      }
      _ => false,
    }
  }

  /// Whether a body may pass. The cells of the gate are open then.
  pub(crate) fn is_free(&self) -> bool {
    let free = tally_of(TALLY_FREE, self.level) as f32;
    let now = self.ticks.1;
    match self.moves {
      TallyMove::Shut | TallyMove::Slam | TallyMove::Barred => false,
      TallyMove::Open => true,
      TallyMove::Opening => now >= free,
      TallyMove::Closing => {
        let whole = tally_ticks(self.level, TallyMove::Opening) as f32;
        whole - now / 2.0 >= free
      }
      TallyMove::Won => {
        now - tally_of(TALLY_LEAD, self.level) as f32 >= free
      }
    }
  }

  /// What a frame has to know of it, as the gate `gate`, with its edges when
  /// it is drawn `whole`.
  pub(crate) fn sight(&self, gate: &TallyGate, whole: bool) -> TallySight {
    TallySight {
      foot: gate.foot,
      arena: gate.arena,
      level: self.level,
      moves: self.moves,
      ticks: self.ticks,
      light: self.light,
      whole,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// What a gate is told in a tick in which nothing else is said of it.
  fn news(told: TallyTold) -> TallyNews {
    TallyNews {
      told,
      seen: false,
      counts: false,
      jumps: false,
      over: None,
    }
  }

  /// The news of a tick in which he is in the room before a gate whose arena
  /// he has not won.
  fn comes(told: TallyTold) -> TallyNews {
    TallyNews {
      seen: true,
      counts: true,
      ..news(told)
    }
  }

  /// Steps `gate` by a tick in which it is `told` this and nothing else.
  fn step(gate: &mut TallyMotion, told: TallyTold) -> Vec<TallyVoice> {
    gate.step(news(told))
  }

  /// Where the leaves of `gate` are at the end of this tick.
  fn leaf(gate: &TallyMotion) -> f32 {
    let leaf = TallyTrack::Leaf;
    tally_track(gate.level, gate.moves, leaf, gate.ticks.1)
  }

  /// The ticks that `moves` of gate `level` takes.
  fn whole(level: u8, moves: TallyMove) -> u32 {
    tally_ticks(level, moves)
  }

  /// A gate of `level` that has just begun to shut softly.
  fn closing(level: u8) -> TallyMotion {
    let mut gate = TallyMotion::resting(level, true);
    for _ in 0..TALLY_LINGER {
      step(&mut gate, TallyTold::Quiet);
    }
    assert_eq!(gate.moves, TallyMove::Closing, "gate {level}");
    gate
  }

  /// A gate of `level` that has slammed behind him and is barred.
  fn barred(level: u8) -> TallyMotion {
    let mut gate = TallyMotion::resting(level, true);
    for _ in 0..=whole(level, TallyMove::Slam) {
      step(&mut gate, TallyTold::Barred);
    }
    assert_eq!(gate.moves, TallyMove::Barred, "gate {level}");
    gate
  }

  #[test]
  fn r697_a_gate_opens_for_one_who_calls_and_shuts_when_he_has_gone() {
    for level in 1..=5 {
      let mut gate = TallyMotion::resting(level, false);
      for _ in 0..5 {
        assert!(step(&mut gate, TallyTold::Quiet).is_empty());
        assert!(gate.is_asleep() && gate.is_closed() && !gate.is_free());
      }
      let opening = TallyMove::Opening;
      let first = TallyVoice::of_move(level, opening, -1.0, 0.0);
      assert_eq!(step(&mut gate, TallyTold::Called), first);
      assert_eq!((gate.moves, gate.ticks), (opening, (0.0, 0.0)));
      let opens = whole(level, opening);
      let free = tally_of(TALLY_FREE, level);
      for tick in 1..=opens {
        step(&mut gate, TallyTold::Called);
        let now = tick as f32;
        assert_eq!(gate.ticks, (now - 1.0, now), "gate {level}");
        assert_eq!(gate.is_free(), tick >= free, "gate {level}, {tick}");
      }
      for _ in 0..100 {
        assert!(step(&mut gate, TallyTold::Called).is_empty());
        assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
      }
      // He goes. It waits, and then shuts at half the pace.
      for _ in 1..TALLY_LINGER {
        assert!(step(&mut gate, TallyTold::Quiet).is_empty());
        assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
      }
      let mut heard = step(&mut gate, TallyTold::Quiet);
      assert_eq!(gate.moves, TallyMove::Closing, "gate {level}");
      for tick in 1..=2 * opens {
        heard.extend(step(&mut gate, TallyTold::Quiet));
        let back = opens as f32 - tick as f32 / 2.0;
        assert_eq!(gate.is_free(), back >= free as f32, "{level}, {tick}");
      }
      assert_eq!(heard, [TallyVoice::softly(level)], "once, and softly");
      for _ in 0..2 {
        step(&mut gate, TallyTold::Quiet);
      }
      assert!(gate.is_asleep(), "gate {level}");
    }
  }

  #[test]
  fn r697_one_who_comes_back_turns_the_leaves_round_on_their_way() {
    for level in 1..=5 {
      for ticks in 1..2 * whole(level, TallyMove::Opening) {
        let mut gate = closing(level);
        for _ in 0..ticks {
          step(&mut gate, TallyTold::Quiet);
        }
        let (was, free) = (leaf(&gate), gate.is_free());
        let heard = step(&mut gate, TallyTold::Called);
        assert!(heard.is_empty(), "gate {level}: it is heard once");
        assert_eq!(gate.moves, TallyMove::Opening, "gate {level}");
        assert_eq!(leaf(&gate), was, "gate {level}, {ticks}: no leap");
        assert_eq!(gate.is_free(), free, "gate {level}, {ticks}");
        // He turns away again: it opens to its end all the same.
        for _ in 0..=whole(level, TallyMove::Opening) {
          step(&mut gate, TallyTold::Quiet);
        }
        assert_eq!(gate.moves, TallyMove::Open, "gate {level}, {ticks}");
      }
    }
  }

  #[test]
  fn r697_a_gate_never_shuts_on_a_body() {
    for level in 1..=5 {
      let mut open = TallyMotion::resting(level, true);
      for _ in 0..200 {
        step(&mut open, TallyTold::Held);
        assert!(open.is_free(), "gate {level}");
      }
      // One that shuts turns round as long as its cells are open.
      let mut gate = closing(level);
      while gate.is_free() {
        step(&mut gate, TallyTold::Quiet);
        let mut held = gate;
        step(&mut held, TallyTold::Held);
        assert_eq!(held.is_free(), gate.is_free(), "gate {level}");
        assert_eq!(held.moves, TallyMove::Opening, "gate {level}");
      }
      // And one that is shut comes open, and does not count first.
      let mut shut = TallyMotion::resting(level, false);
      shut.step(comes(TallyTold::Held));
      assert_eq!(shut.moves, TallyMove::Opening, "gate {level}");
    }
  }

  #[test]
  fn r697_a_gate_counts_itself_once_for_each_visit() {
    for level in 1..=5 {
      let mut gate = TallyMotion::resting(level, false);
      let pace = tally_of(TALLY_COUNT_STEP, level);
      let counted = u32::from(level) * pace;
      for visit in 0..2 {
        for tick in 0..200 {
          let heard = gate.step(comes(TallyTold::Quiet));
          let stroke = u8::try_from(tick / pace).expect("a few strokes");
          let begins = tick % pace == 0 && stroke < level;
          let want = if begins {
            TallyVoice::note(level, stroke)
          } else {
            Vec::new()
          };
          assert_eq!(heard, want, "gate {level}, {visit}, tick {tick}");
          let light = if tick < counted {
            TallyLight::Count {
              lit: stroke,
              ticks: (tick % pace) as f32,
            }
          } else if tick < counted + TALLY_AFTER {
            TallyLight::Waking((tick - counted) as f32)
          } else {
            TallyLight::Awake
          };
          assert_eq!(gate.light, light, "gate {level}, tick {tick}");
          assert!(gate.is_closed(), "nobody calls it");
        }
        // He leaves the room, and it sleeps.
        step(&mut gate, TallyTold::Quiet);
        assert!(gate.is_asleep(), "gate {level}");
      }
      // Without the notes, when its arena is won.
      let won = TallyNews {
        counts: false,
        ..comes(TallyTold::Quiet)
      };
      for tick in 0..TALLY_AFTER {
        assert!(gate.step(won).is_empty(), "gate {level}");
        assert_eq!(gate.light, TallyLight::Waking(tick as f32));
      }
      assert!(gate.step(won).is_empty(), "gate {level}");
      assert_eq!(gate.light, TallyLight::Awake, "gate {level}");
    }
  }

  #[test]
  fn r697_a_gate_that_is_called_early_runs_through_its_last_strokes() {
    for level in 1..=5 {
      // After how many ticks of its count he calls it.
      for early in 0..=u32::from(level) * tally_of(TALLY_COUNT_STEP, level) {
        let mut gate = TallyMotion::resting(level, false);
        let mut heard = Vec::new();
        for _ in 0..early {
          heard.extend(gate.step(comes(TallyTold::Quiet)));
        }
        let mut waits = 0;
        loop {
          let now = gate.step(comes(TallyTold::Called));
          if gate.moves == TallyMove::Opening {
            break;
          }
          heard.extend(now);
          waits += 1;
        }
        assert!(waits <= level, "gate {level}: one stroke a tick, {early}");
        let tune: Vec<TallyVoice> =
          (0..level).flat_map(|k| TallyVoice::note(level, k)).collect();
        assert_eq!(heard, tune, "gate {level}, {early}: all of it");
      }
    }
  }

  #[test]
  fn r697_a_fight_shuts_the_gate_at_once_and_the_red_waits_for_the_leaves() {
    for level in 1..=5 {
      let name = format!("gate {level}");
      let mut gate = TallyMotion::resting(level, true);
      gate.light = TallyLight::Awake;
      let last = whole(level, TallyMove::Slam);
      let mut heard = Vec::new();
      for tick in 1..=last {
        heard.extend(step(&mut gate, TallyTold::Barred));
        assert!(!gate.is_free(), "{name}: nobody gets out");
        let now = tick as f32;
        assert_eq!(gate.ticks, (now - 1.0, now), "{name}");
        let red = tick >= tally_of(TALLY_MEET, level);
        assert_eq!(gate.light == TallyLight::Wave, red, "{name}, {tick}");
      }
      let slam = TallyMove::Slam;
      let all = TallyVoice::of_move(level, slam, -1.0, last as f32);
      assert_eq!(heard, all, "{name}: each sound once");
      for _ in 0..100 {
        assert!(step(&mut gate, TallyTold::Barred).is_empty(), "{name}");
        assert_eq!(gate.moves, TallyMove::Barred, "{name}");
        assert!(gate.light == TallyLight::Wave && !gate.is_free());
      }
    }
  }

  #[test]
  fn r697_a_gate_that_is_shut_as_a_fight_begins_moves_only_its_bar() {
    for level in 1..=5 {
      let mut gate = TallyMotion::resting(level, false);
      while gate.moves != TallyMove::Barred {
        step(&mut gate, TallyTold::Barred);
        assert_eq!(gate.light, TallyLight::Wave, "gate {level}");
        let parts: &[TallyTrack] = match level {
          1 => &[TallyTrack::Leaf, TallyTrack::Sag],
          3 => &[TallyTrack::Leaf, TallyTrack::Bolt],
          4 => &[TallyTrack::Leaf, TallyTrack::Side],
          _ => &[TallyTrack::Leaf],
        };
        for &part in parts {
          for tick in [gate.ticks.0, gate.ticks.1] {
            let at = tally_track(level, gate.moves, part, tick);
            assert_eq!(at, 0.0, "gate {level}, {part:?}: no leap");
          }
        }
      }
      // The table says when the leaves have come to rest.
      let rests = tally_of(SLAM_RESTS, level);
      let slam = TallyMove::Slam;
      let bar = whole(level, slam) as f32 - rests;
      assert_eq!(bar > 1.0, level <= 2, "gate {level} has {bar} for a bar");
    }
  }

  #[test]
  fn r697_after_a_fight_the_gate_is_free_by_tick_15_and_stays_open() {
    for level in 1..=5 {
      for won in [true, false] {
        let name = format!("gate {level}, won {won}");
        let mut gate = barred(level);
        let told = if won { TallyTold::Won } else { TallyTold::Lost };
        let end = TallyNews {
          over: Some(won),
          ..news(told)
        };
        let mut heard = gate.step(end);
        assert!(gate.is_lifted(), "{name}: the bar goes first");
        let free =
          tally_of(TALLY_LEAD, level) + tally_of(TALLY_FREE, level);
        assert!(free < 15, "{name}");
        // The fight ended in tick 0, the one before.
        for tick in 1..TALLY_LINGER {
          if tick > 1 {
            heard.extend(step(&mut gate, told));
          }
          assert_eq!(gate.is_free(), tick >= free, "{name}, tick {tick}");
          let light = match (tick < TALLY_AFTER, won) {
            (false, _) => TallyLight::Awake,
            (true, true) => TallyLight::Won(tick as f32),
            (true, false) => TallyLight::Lost(tick as f32),
          };
          assert_eq!(gate.light, light, "{name}, tick {tick}");
        }
        assert_eq!(gate.moves, TallyMove::Open, "{name}");
        assert!(!gate.is_lifted(), "{name}: that is over");
        let mut all = TallyVoice::end(level, won);
        let after = whole(level, TallyMove::Won) as f32;
        all.extend(TallyVoice::of_move(level, TallyMove::Won, -1.0, after));
        let count = |voices: &[TallyVoice], one: &TallyVoice| {
          voices.iter().filter(|voice| *voice == one).count()
        };
        assert_eq!(heard.len(), all.len(), "{name}");
        for one in &all {
          assert_eq!(count(&heard, one), count(&all, one), "{name}");
        }
        // The ticks after a loss are over: nobody is there, and it shuts. A
        // gate that is won waits for him to go.
        step(&mut gate, TallyTold::Quiet);
        let shuts = gate.moves == TallyMove::Closing;
        assert_eq!(shuts, !won, "{name}");
      }
    }
  }

  #[test]
  fn r697_an_arrow_in_a_barred_gate_does_not_hide_the_end_of_the_fight() {
    for level in 1..=5 {
      let mut gate = barred(level);
      let held = TallyNews {
        over: Some(true),
        ..news(TallyTold::Held)
      };
      gate.step(held);
      assert_eq!(gate.moves, TallyMove::Won, "gate {level}");
      assert_eq!(gate.light, TallyLight::Won(1.0), "gate {level}");
      // And a fight that ended without a word was lost.
      let mut gate = barred(level);
      let heard = step(&mut gate, TallyTold::Quiet);
      assert_eq!(heard[0], TallyVoice::end(level, false)[0]);
      assert_eq!(gate.moves, TallyMove::Won, "gate {level}");
      assert_eq!(gate.light, TallyLight::Lost(1.0), "gate {level}");
    }
  }

  #[test]
  fn r697_a_win_without_a_fight_opens_the_shut_gate_and_flashes_once() {
    // On Peaceful the arena is won as he steps in.
    for level in 1..=5 {
      let mut gate = TallyMotion::resting(level, false);
      let end = TallyNews {
        over: Some(true),
        ..news(TallyTold::Won)
      };
      let first = gate.step(end);
      assert!(first.starts_with(&TallyVoice::end(level, true)));
      assert_eq!(gate.moves, TallyMove::Opening, "no bar to lift");
      let mut flashes = 0;
      for _ in 0..100 {
        flashes += u32::from(matches!(gate.light, TallyLight::Won(_)));
        step(&mut gate, TallyTold::Won);
      }
      assert_eq!(flashes, TALLY_AFTER - 1, "gate {level}");
      assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
    }
  }

  #[test]
  fn r697_a_fight_that_ends_before_the_leaves_have_met_turns_them_round() {
    for level in 1..=5 {
      for ticks in 1..tally_of(TALLY_MEET, level) {
        let mut gate = TallyMotion::resting(level, true);
        for _ in 0..ticks {
          step(&mut gate, TallyTold::Barred);
        }
        let was = leaf(&gate);
        step(&mut gate, TallyTold::Quiet);
        assert_eq!(gate.moves, TallyMove::Opening, "gate {level}");
        assert!(leaf(&gate) >= was, "gate {level}, {ticks}: onward");
      }
    }
  }

  #[test]
  fn r697_a_body_where_the_leaves_swing_finds_them_at_their_end() {
    for level in 1..=2 {
      let jumps = |told: TallyTold| TallyNews {
        jumps: true,
        ..news(told)
      };
      let mut gate = TallyMotion::resting(level, false);
      gate.step(jumps(TallyTold::Called));
      assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
      assert!(gate.is_free(), "gate {level}");
      // As it shuts and he is there again, and after a fight.
      let mut gate = closing(level);
      step(&mut gate, TallyTold::Quiet);
      gate.step(jumps(TallyTold::Called));
      assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
      let mut gate = barred(level);
      step(&mut gate, TallyTold::Lost);
      gate.step(jumps(TallyTold::Lost));
      assert_eq!(gate.moves, TallyMove::Open, "gate {level}");
      // Leaves that are on their way go on.
      let mut gate = TallyMotion::resting(level, false);
      step(&mut gate, TallyTold::Called);
      gate.step(jumps(TallyTold::Called));
      assert_eq!(gate.moves, TallyMove::Opening, "gate {level}");
    }
  }
}
