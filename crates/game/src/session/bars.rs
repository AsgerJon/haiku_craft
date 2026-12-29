//! The bars at the top of the picture: that of the dragon and that of a
//! crystal (docs/dragon_design.md, 10.1; R640, R646).
//!
//! What they show follows from the record of the story alone, in each tick
//! anew, so a load or a command needs nothing told. Only two things are kept
//! from tick to tick: how long a bar stays lit, and the pieces of her heart
//! that are falling. A command can show a record of its own in their place
//! (`trial.rs`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BlockPos, DimensionId, DragonAct, DragonRecord, Tower, TowerStage,
};
use haiku_mobs::{BossBar, BossBarLook, FightEvent};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name over her bar (docs/dragon_design.md, 10.1).
const HER_NAME: &str = "Ender Dragon";

/// The name over the bar of a crystal (docs/dragon_design.md, 1.2).
const ITS_NAME: &str = "End Crystal";

/// The units of a full bar.
const FULL: u32 = 182;

/// Her bar among the two that `BarWatch` lights.
const HERS: usize = 0;

/// That of the crystal.
const ITS: usize = 1;

/// The most that a bar is lit (`BossBar::flash`), and for how many ticks an
/// arrow lights hers (docs/dragon_design.md, 10.1).
const BRIGHT: u8 = 3;

/// For how many ticks a beat of her heart lights her pieces
/// (docs/dragon_design.md, 10.1).
const BEAT: u8 = 2;

/// The ticks from one light on a bar to the next, at the least: 2.5 in a
/// second (docs/dragon_design.md, 10.4).
const DARK_FOR: u8 = 8;

/// The tick of her coming at which her bar begins to fill
/// (docs/dragon_design.md, 10.1).
const FILLS_AT: u32 = 60;

/// The ticks in which it fills.
const FILLS_IN: u32 = 40;

/// The tick of her coming at which the padlock snaps shut.
const SHUTS_AT: u32 = 104;

/// The ticks of the breaking of the lock at which a chain goes and the
/// padlock jumps (docs/dragon_design.md, 10.6). They are too near to each
/// other for a light at each of them (`DARK_FOR`), so the first one has it.
const CHAINS: [u32; 2] = [10, 16];

/// The ticks for which the padlock stays up when it jumps (APPROX, R646).
const JUMPS_FOR: u32 = 3;

/// The tick at which the last chain goes and the padlock falls.
const DROPS_AT: u32 = 22;

/// The tick at which the steel cracks into the six pieces.
const CRACKS_AT: u32 = 30;

/// The tick of the end by hand at which her bar is gone
/// (docs/dragon_design.md, 10.1). By arrows it stays, empty, until she blows
/// up.
const GONE_BY_HAND: u32 = 14;

/// The units that a lost piece falls, one in a tick
/// (docs/dragon_design.md, 10.1).
const FALLS_FOR: u8 = 8;

/// The ticks before the blast in which the bar of a crystal trembles
/// (docs/dragon_design.md, 10.1).
const TREMBLES_FOR: u32 = 100;

/// The least ticks from one tick of the clock of a crystal to the next, and
/// the share of the time that is left (docs/dragon_design.md, 10.6).
const CLOCK_PACE: (u32, u32) = (8, 10);

/// The blocks from the box of a tower within which its bar is shown
/// (docs/dragon_design.md, 10.1).
const BESIDE: i32 = 12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The bars of this tick (R640). Runtime only: they follow from the record
/// of the story.
#[derive(Debug, Default)]
pub(super) struct BarWatch {
  /// What is shown, the uppermost first.
  shown: Vec<BossBar>,
  /// How bright hers and that of the crystal are lit, which is also the
  /// ticks until they are not (R646).
  lit: [u8; 2],
  /// The ticks until each of them may be lit anew (R646).
  rest: [u8; 2],
  /// The parts of her heart in the last tick, `None` when no bar of hers was
  /// worked out then (R646).
  hearts: Option<u8>,
  /// The parts of her heart before the last hit, and the units that the
  /// pieces have fallen which it took, while they fall (R646).
  falling: Option<(u8, u8)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BarWatch {
  /// Lights the bar `bar`, `HERS` or `ITS`, for `ticks` ticks from this one
  /// on, unless it was lit a moment ago (R646).
  fn light(&mut self, bar: usize, ticks: u8) {
    if self.rest[bar] == 0 {
      self.lit[bar] = ticks;
      self.rest[bar] = DARK_FOR;
    }
  }

  /// Takes note of the parts of her heart that are left, and lets what the
  /// last hit took fall by one unit more (R646).
  fn watch(&mut self, hearts: u8) {
    if let Some(before) = self.hearts.filter(|&before| before > hearts) {
      self.falling = Some((before, 0));
    }
    self.hearts = Some(hearts);
    self.falling = self
      .falling
      .map(|(before, units)| (before, units + 1))
      .filter(|&(_, units)| units <= FALLS_FOR);
  }

  /// Ends a tick (R646).
  fn step(&mut self) {
    self.lit = self.lit.map(|ticks| ticks.saturating_sub(1));
    self.rest = self.rest.map(|ticks| ticks.saturating_sub(1));
  }
}

impl Session {
  /// Tick step after that of the score: works the bars out anew.
  ///
  /// There are none outside of the End, and in it none where he is not near
  /// the stage, as long as no command shows one (R646).
  pub(super) fn tick_bars(&mut self) {
    let near = self.near_stage();
    let beside = if near { self.crystal_beside() } else { None };
    let struck: Vec<usize> = self
      .crystal_rings()
      .iter()
      .map(|(tower, _)| usize::from(*tower))
      .collect();
    let rings = |news: &FightEvent| matches!(news, FightEvent::Rings(_));
    if self.fight_news().iter().any(rings) {
      self.bars.light(HERS, BRIGHT);
    }
    let here = self.dimension == DimensionId::End;
    let trial = self.trial.bars().filter(|_| here);
    let record = trial.or(near.then_some(&self.level.dragon));
    self.bars.shown = match record {
      Some(record) => {
        self.bars.watch(record.hearts);
        let crystal = crystal_shown(record, beside);
        // One that falls or ticks has a light of its own.
        let rings = |tower: usize| {
          struck.contains(&tower)
            && record.towers[tower].stage == TowerStage::Whole
        };
        if crystal.is_some_and(rings) {
          self.bars.light(ITS, BRIGHT);
        }
        let hers = her_bar(record, self.bars.lit[HERS], self.bars.falling);
        let its = crystal
          .map(|tower| its_bar(&record.towers[tower], self.bars.lit[ITS]));
        hers.into_iter().chain(its).collect()
      }
      None => {
        self.bars.hearts = None;
        self.bars.falling = None;
        Vec::new()
      }
    };
    self.bars.step();
    self.trial.step_bars();
  }

  /// The bars that the HUD draws, the uppermost first.
  pub fn boss_bars(&self) -> Vec<BossBar> {
    self.bars.shown.clone()
  }

  /// Lights the pieces of her bar for a moment, with each beat of her heart
  /// that the score plays.
  pub(super) fn beat_bars(&mut self) {
    self.bars.light(HERS, BEAT);
  }

  /// The tower that he is in or beside, 0 to 3 (R646).
  fn crystal_beside(&self) -> Option<usize> {
    let plan = self.generator.stage_plan();
    let at = BlockPos::containing(self.player.body.pos);
    let holds = |tower: &usize| {
      plan.tower(*tower).body().expand(BESIDE).contains(at)
    };
    (0..self.level.dragon.towers.len()).find(holds)
  }
}

/// `part` of `whole` in units of a full bar. What is left of a clock is
/// shown up to its last tick.
fn units_of(part: u32, whole: u32) -> i32 {
  (part.min(whole) * FULL).div_ceil(whole) as i32
}

/// The unit at which `parts` pieces of her heart end, of six: that of the
/// edges in `boss_bars.rs` of haiku_render.
fn edge_of(parts: u8) -> i32 {
  let whole = u32::from(DragonRecord::HEARTS);
  ((u32::from(parts) * FULL + whole / 2) / whole) as i32
}

/// How bright something is lit that was struck `ticks` ticks ago.
fn shine_after(ticks: u32) -> u8 {
  BRIGHT.saturating_sub(ticks.min(u32::from(BRIGHT)) as u8)
}

/// Her bar in the story `record`, lit by `lit` through arrows and beats, and
/// with the pieces that fall (`BarWatch::falling`). `None` as long as she
/// has none.
///
/// Where the story itself lights the bar, no arrow does, so that no two
/// lights are nearer to each other than `DARK_FOR`.
fn her_bar(
  record: &DragonRecord,
  lit: u8,
  falling: Option<(u8, u8)>,
) -> Option<BossBar> {
  let clock = record.clock;
  let steel = |lock: u8, filled: i32, flash: u8| {
    let studs = studs_of(&record.towers);
    (BossBarLook::Locked { studs, lock }, filled, flash)
  };
  let pieces = |flash: u8| {
    let (before, falls) = match falling {
      Some(falling) => falling,
      None => (record.hearts, 0),
    };
    let left = record.hearts;
    let look = BossBarLook::Pieces { left, falls };
    (look, edge_of(before), flash)
  };
  let full = FULL as i32;
  let (look, filled, flash) = match record.act {
    // From here on she is locked, and an arrow that rings on her says so.
    DragonAct::Coming if clock >= SHUTS_AT + u32::from(DARK_FOR) => {
      steel(u8::from(lit > 0), full, lit)
    }
    // The padlock hangs open, a unit too high, until it snaps shut.
    DragonAct::Coming if clock >= SHUTS_AT => {
      steel(0, full, shine_after(clock - SHUTS_AT))
    }
    DragonAct::Coming if clock >= FILLS_AT => {
      steel(1, units_of(clock - FILLS_AT, FILLS_IN), 0)
    }
    DragonAct::Circling => steel(u8::from(lit > 0), full, lit),
    DragonAct::LockBreaks if clock >= CRACKS_AT + u32::from(DARK_FOR) => {
      pieces(lit)
    }
    DragonAct::LockBreaks if clock >= CRACKS_AT => {
      pieces(shine_after(clock - CRACKS_AT))
    }
    DragonAct::LockBreaks if clock >= DROPS_AT => {
      // 2 is the first unit of its fall.
      let fallen = clock - DROPS_AT;
      steel(2 + fallen as u8, full, shine_after(fallen))
    }
    DragonAct::LockBreaks => {
      let since = |at: u32| clock.checked_sub(at);
      let jumps = |at: u32| since(at).is_some_and(|t| t < JUMPS_FOR);
      let lock = u8::from(CHAINS.into_iter().any(jumps));
      steel(lock, full, since(CHAINS[0]).map_or(0, shine_after))
    }
    DragonAct::Angry | DragonAct::ByArrows => pieces(lit),
    DragonAct::ByHand if clock < GONE_BY_HAND => pieces(lit),
    _ => return None,
  };
  Some(BossBar {
    name: HER_NAME.to_owned(),
    look,
    filled,
    flash,
  })
}

/// One bit for each of `towers` that is not wholly down, whose stud is lit.
fn studs_of(towers: &[Tower]) -> u8 {
  let stands = |tower: &Tower| tower.stage != TowerStage::Down;
  let bit = |(k, tower): (usize, &Tower)| u8::from(stands(tower)) << k;
  towers.iter().enumerate().map(bit).sum()
}

/// The tower whose crystal has a bar: the one that blows up first, else one
/// that falls, else that of `beside`, the tower that he is in or beside, as
/// long as its glass holds. `None` for none of them, and when the stage is
/// gone.
fn crystal_shown(
  record: &DragonRecord,
  beside: Option<usize>,
) -> Option<usize> {
  if !record.stage_stands() {
    return None;
  }
  let towers = &record.towers;
  let clocks = towers.iter().enumerate().filter_map(|(k, tower)| {
    tower.left().map(|left| (left, k))
  });
  let is = |k: usize, stage: TowerStage| towers[k].stage == stage;
  clocks
    .min()
    .map(|(_, k)| k)
    .or_else(|| (0..towers.len()).find(|&k| is(k, TowerStage::Broken)))
    .or(beside.filter(|&k| is(k, TowerStage::Whole)))
}

/// The bar of the crystal of `tower`, lit by `lit` through blows. It is full
/// until the crystal strikes the floor, and from then on it is the time that
/// is left.
fn its_bar(tower: &Tower, lit: u8) -> BossBar {
  let whole = Tower::BLAST - Tower::LANDS;
  let (look, filled, flash) = match tower.left() {
    Some(left) => {
      let trembles = left <= TREMBLES_FOR;
      let shine = shine_after(since_tick(tower.clock));
      (BossBarLook::Clock { trembles }, units_of(left, whole), shine)
    }
    None if tower.stage == TowerStage::Broken => {
      (BossBarLook::Crystal, FULL as i32, shine_after(tower.clock))
    }
    None => (BossBarLook::Crystal, FULL as i32, 0),
  };
  BossBar {
    name: ITS_NAME.to_owned(),
    look,
    filled,
    flash: flash.max(lit),
  }
}

/// The ticks since the clock of a crystal has ticked last, `clock` ticks
/// after its glass broke. It ticks 19 times, the first time as it strikes
/// the floor, and the faster the less is left (docs/dragon_design.md, 10.6).
///
/// # Panics
///
/// When the crystal has not struck the floor yet, or has blown up.
fn since_tick(clock: u32) -> u32 {
  assert!(
    (Tower::LANDS..=Tower::BLAST).contains(&clock),
    "a crystal ticks from {} to {}, not at {clock}",
    Tower::LANDS,
    Tower::BLAST
  );
  let (least, share) = CLOCK_PACE;
  let mut at = Tower::LANDS;
  loop {
    let left = Tower::BLAST - at;
    let next = at + ((left + share / 2) / share).max(least);
    if next > clock || next + least > Tower::BLAST {
      return clock - at;
    }
    at = next;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Vec3;
  use haiku_mobs::EndMood;

  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;

  /// The story in the act `act` at the tick `clock` of it.
  fn story(act: DragonAct, clock: u32) -> DragonRecord {
    DragonRecord {
      act,
      clock,
      ..DragonRecord::default()
    }
  }

  /// A tower whose glass broke `clock` ticks ago.
  fn broken(clock: u32) -> Tower {
    Tower {
      stage: TowerStage::Broken,
      clock,
      struck: 0,
    }
  }

  /// Look, units and light of her bar in the act `act` at the tick `clock`.
  fn hers(act: DragonAct, clock: u32) -> Option<(BossBarLook, i32, u8)> {
    let bar = her_bar(&story(act, clock), 0, None)?;
    assert_eq!(bar.name, "Ender Dragon");
    Some((bar.look, bar.filled, bar.flash))
  }

  /// The steel bar with all studs and its padlock at `lock`.
  fn steel(lock: u8) -> BossBarLook {
    BossBarLook::Locked { studs: 15, lock }
  }

  #[test]
  fn r646_her_bar_fills_as_she_comes_and_the_padlock_shuts() {
    let at = |clock| hers(DragonAct::Coming, clock);
    assert_eq!(hers(DragonAct::Unmet, 0), None);
    assert_eq!(at(59), None);
    assert_eq!(at(60), Some((steel(1), 0, 0)));
    assert_eq!(at(80), Some((steel(1), 91, 0)));
    assert_eq!(at(100), Some((steel(1), 182, 0)));
    assert_eq!(at(103), Some((steel(1), 182, 0)));
    assert_eq!(at(104), Some((steel(0), 182, 3)));
    assert_eq!(at(106), Some((steel(0), 182, 1)));
    assert_eq!(at(281), Some((steel(0), 182, 0)));
    assert_eq!(hers(DragonAct::Circling, 0), Some((steel(0), 182, 0)));
    // The first arrows ring on her while she still comes: the padlock jumps.
    let struck = |clock| {
      let record = story(DragonAct::Coming, clock);
      let bar = her_bar(&record, 3, None).expect("she has a bar");
      (bar.look, bar.filled, bar.flash)
    };
    assert_eq!(struck(111), (steel(0), 182, 0), "it has just shut");
    assert_eq!(struck(112), (steel(1), 182, 3));
    assert_eq!(struck(281), (steel(1), 182, 3));
  }

  #[test]
  fn r646_a_stud_goes_out_with_each_tower_that_is_down() {
    let mut record = story(DragonAct::Circling, 0);
    record.towers[1] = broken(250);
    record.towers[2].stage = TowerStage::Torn;
    record.towers[3] = Tower::DOWN;
    let bar = her_bar(&record, 0, None).expect("she has a bar");
    let studs = 0b0111;
    assert_eq!(bar.look, BossBarLook::Locked { studs, lock: 0 });
    // An arrow rings on her: bar and padlock jump, and it is lit.
    let bar = her_bar(&record, 3, None).expect("she has a bar");
    assert_eq!(bar.look, BossBarLook::Locked { studs, lock: 1 });
    assert_eq!((bar.filled, bar.flash), (182, 3));
  }

  #[test]
  fn r646_the_lock_breaks_and_leaves_six_pieces() {
    let at = |clock| hers(DragonAct::LockBreaks, clock);
    assert_eq!(at(9), Some((steel(0), 182, 0)));
    assert_eq!(at(10), Some((steel(1), 182, 3)), "the first chain");
    assert_eq!(at(13), Some((steel(0), 182, 0)));
    assert_eq!(at(16), Some((steel(1), 182, 0)), "the second");
    assert_eq!(at(19), Some((steel(0), 182, 0)));
    assert_eq!(at(22), Some((steel(2), 182, 3)), "it falls");
    assert_eq!(at(29), Some((steel(9), 182, 0)), "by eight units");
    let six = BossBarLook::Pieces { left: 6, falls: 0 };
    assert_eq!(at(30), Some((six, 182, 3)));
    assert_eq!(at(79), Some((six, 182, 0)));
    assert_eq!(hers(DragonAct::Angry, 0), Some((six, 182, 0)));
  }

  #[test]
  fn r646_the_pieces_end_where_the_picture_has_them() {
    let edges: Vec<i32> = (0..=6).map(edge_of).collect();
    assert_eq!(edges, [0, 30, 61, 91, 121, 152, 182]);
  }

  #[test]
  fn r646_what_a_hit_takes_falls_for_eight_ticks() {
    let mut watch = BarWatch::default();
    let mut record = story(DragonAct::Angry, 0);
    record.hearts = 4;
    let mut look = |record: &DragonRecord| -> (u8, u8, i32) {
      watch.watch(record.hearts);
      let bar = her_bar(record, 0, watch.falling).expect("it is there");
      let BossBarLook::Pieces { left, falls } = bar.look else {
        panic!("her heart has pieces, not {:?}", bar.look);
      };
      (left, falls, bar.filled)
    };
    // After a load nothing falls.
    assert_eq!(look(&record), (4, 0, 121));
    record.hearts = 3;
    for units in 1..=8 {
      assert_eq!(look(&record), (3, units, 121));
    }
    assert_eq!(look(&record), (3, 0, 91));
    // By hand all three go at once, and the bar with them.
    record.act = DragonAct::ByHand;
    record.hearts = 0;
    assert_eq!(look(&record), (0, 1, 91));
    record.clock = 14;
    assert_eq!(her_bar(&record, 0, None), None);
    // By arrows it stays, empty, until she blows up.
    record.act = DragonAct::ByArrows;
    record.clock = 249;
    let bar = her_bar(&record, 0, None).expect("it stays");
    assert_eq!(bar.filled, 0);
    assert_eq!(hers(DragonAct::Falling, 0), None);
    assert_eq!(hers(DragonAct::Gone, 0), None);
  }

  #[test]
  fn r646_the_crystal_that_blows_up_first_has_the_bar() {
    let mut record = story(DragonAct::Circling, 0);
    assert_eq!(crystal_shown(&record, None), None);
    assert_eq!(crystal_shown(&record, Some(2)), Some(2), "he is in it");
    record.towers[3] = broken(40);
    assert_eq!(crystal_shown(&record, Some(2)), Some(3), "one falls");
    record.towers[1] = broken(100);
    record.towers[0] = broken(90);
    assert_eq!(crystal_shown(&record, Some(2)), Some(1), "the least left");
    let mut record = story(DragonAct::Circling, 0);
    record.towers[2] = Tower::DOWN;
    assert_eq!(crystal_shown(&record, Some(2)), None, "it is a ruin");
    let wrecked = story(DragonAct::Falling, 0);
    assert_eq!(crystal_shown(&wrecked, Some(2)), None);
  }

  #[test]
  fn r646_a_crystal_is_full_until_it_strikes_the_floor() {
    let at = |clock| {
      let bar = its_bar(&broken(clock), 0);
      (bar.look, bar.filled, bar.flash)
    };
    let clock = |trembles| BossBarLook::Clock { trembles };
    assert_eq!(its_bar(&Tower::default(), 0).filled, 182);
    assert_eq!(at(0), (BossBarLook::Crystal, 182, 3), "the glass breaks");
    assert_eq!(at(75), (BossBarLook::Crystal, 182, 0));
    assert_eq!(at(76), (clock(false), 182, 3), "it strikes the floor");
    assert_eq!(at(188), (clock(false), 91, 0));
    assert!(matches!(at(199).0, BossBarLook::Clock { trembles: false }));
    // It trembles from the wave on.
    assert_eq!(Tower::BLAST - TREMBLES_FOR, Tower::SURGES);
    assert!(matches!(at(200).0, BossBarLook::Clock { trembles: true }));
    assert_eq!(at(299).1, 1, "a unit is left in the last tick");
  }

  #[test]
  fn r646_the_clock_ticks_19_times_and_ever_faster() {
    let ticks: Vec<u32> = (Tower::LANDS..=Tower::BLAST)
      .filter(|&clock| since_tick(clock) == 0)
      .collect();
    assert_eq!(ticks.len(), 19, "{ticks:?}");
    assert_eq!(ticks[..5], [76, 98, 118, 136, 152]);
    let gaps: Vec<u32> = ticks.windows(2).map(|t| t[1] - t[0]).collect();
    assert!(gaps.windows(2).all(|two| two[0] >= two[1]), "{gaps:?}");
    assert_eq!(gaps[gaps.len() - 1], 8, "2.5 in a second");
  }

  #[test]
  fn r646_no_bar_is_lit_more_often_than_2_5_times_a_second() {
    let mut watch = BarWatch::default();
    let mut begun: Vec<u32> = Vec::new();
    for tick in 0..100 {
      let before = watch.lit[HERS];
      watch.light(HERS, BRIGHT);
      if watch.lit[HERS] > before {
        begun.push(tick);
      }
      watch.step();
    }
    assert_eq!(begun[..3], [0, 8, 16]);
    assert!(begun.windows(2).all(|two| two[1] - two[0] == 8));
    assert_eq!(watch.lit[ITS], 0, "the other one stays dark");
    // Nor does the story light it more often, an arrow in every tick or not.
    for (act, from, to, lit) in [
      (DragonAct::Coming, 60, 112, &[104][..]),
      (DragonAct::LockBreaks, 0, 38, &[10, 22, 30][..]),
    ] {
      let mut begun: Vec<u32> = Vec::new();
      let mut dark = true;
      for clock in from..to {
        let bar = her_bar(&story(act, clock), 3, None);
        let flash = bar.expect("she has a bar").flash;
        if dark && flash > 0 {
          begun.push(clock);
        }
        dark = flash == 0;
      }
      assert_eq!(begun, lit, "{act:?}");
      assert!(begun.windows(2).all(|two| two[1] - two[0] >= 8), "{act:?}");
      // From the next tick on it is the arrows that light it.
      let bar = her_bar(&story(act, to), 3, None);
      assert_eq!(bar.map(|bar| bar.flash), Some(3), "{act:?}");
      assert!(to - lit[lit.len() - 1] >= 8, "{act:?}");
    }
  }

  #[test]
  fn r646_far_from_the_stage_there_is_no_bar_and_the_still_sky() {
    let dir = scratch("r646_far");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let quay = session.generator.harbour().centre();
    let quay = Vec3::new(f64::from(quay.x), 73.0, f64::from(quay.z));
    // His old island, and the harbour under the stage.
    for feet in [Vec3::new(100.5, 50.0, 0.5), quay] {
      stand(&mut session, feet);
      for act in DragonAct::ALL {
        if act == DragonAct::Falling {
          continue;
        }
        session.level.dragon = story(act, 70);
        session.level.dragon.towers[0] = broken(200);
        session.tick_bars();
        assert!(session.boss_bars().is_empty(), "{act:?} at {feet:?}");
        let sight = session.end_sight(0.5).expect("it is the End");
        assert_eq!(sight.mood, EndMood::STILL, "{act:?} at {feet:?}");
      }
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r646_he_is_beside_a_tower_up_to_12_blocks_from_its_box() {
    let dir = scratch("r646_beside");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    for tower in 0..4 {
      let body = session.generator.stage_plan().tower(tower).body();
      let [x, y, z] = body.lo.map(f64::from);
      for (out, want) in [(0.5, true), (-11.5, true), (-12.5, false)] {
        stand(&mut session, Vec3::new(x + out, y + 20.0, z + 0.5));
        let found = session.crystal_beside();
        assert_eq!(found, want.then_some(tower), "{out} of {tower}");
      }
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
