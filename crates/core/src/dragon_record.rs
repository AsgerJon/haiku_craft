//! DragonRecord: the story of the dragon, of her towers and of the harbour,
//! with every clock of it (docs/dragon_design.md, 11.1; R640).
//!
//! It is the one thing that knows where the story stands. The stones, the
//! fight, the bars, the music and the score read it, and the level keeps it
//! (`LevelData::dragon` of haiku_save). It knows no place and no world: the
//! session tells it in each tick what it cannot know (`StoryTick`), and it
//! answers with what has just happened (`StoryNews`). Every figure is our
//! own (APPROX).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BinReader, BinWriter, ChunkPos, Codec, CodecError, DragonAct, StonePatch,
  StoryNews, StoryTick, Tower, TowerLook, TowerStage, TownRecord,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The form of the record on disk, its first byte.
const FORM: u8 = 1;

/// The sixths of a ruin, one blow each.
const SIXTHS: u8 = 6;

/// The tick from the glass on in which a crystal blew up until R703. The
/// record of an older build can hold a clock between the new one and this.
const OLD_BLAST: u32 = 476;

/// The highest number for the place of a gate of the town: no place was free
/// (`TownRecord::gates`).
const LAST_PLACE: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the story of the dragon stands. The default is a world in which
/// nobody has met her, and it is not written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DragonRecord {
  /// The act that goes on.
  pub act: DragonAct,
  /// The ticks of this act so far; 0 in an act without a clock.
  pub clock: u32,
  /// The parts of her heart that are left, 6 to 0.
  pub hearts: u8,
  /// The four towers: the Archive, the Fork, the Garden, the Stack.
  pub towers: [Tower; 4],
  /// Whether he had been in the End before the stage was there; `None` as
  /// long as nobody has asked.
  pub old_way: Option<bool>,
  /// Whether he knew the house at the harbour then.
  pub knew_house: bool,
  /// What the chunks of the stage have gone through, one entry each for
  /// those to which anything was done. `patch` reads it.
  pub stones: Vec<(ChunkPos, StonePatch)>,
  /// The town round the harbour.
  pub town: TownRecord,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DragonRecord {
  /// The ticks of her coming.
  pub const COMES: u32 = 282;

  /// The ticks in which the lock on her bar breaks.
  pub const LOCK: u32 = 80;

  /// The ticks from the sixth arrow to the explosion.
  pub const BY_ARROWS: u32 = 250;

  /// The ticks from the blow of the hand to the explosion, without those
  /// that she waits.
  pub const BY_HAND: u32 = 247;

  /// The tick of `ByHand` at which she waits until he looks at her.
  pub const WAITS_AT: u32 = 186;

  /// The ticks after which the fall is over, landed or not.
  pub const FALL_ENDS: u32 = 1_200;

  /// The parts of a heart that nothing has struck.
  pub const HEARTS: u8 = 6;

  /// The tick of `ByHand` at which she sets out for the place before his
  /// eyes. An end by hand that was broken off goes on from here.
  pub const TO_HIM: u32 = 44;

  /// One tick of the story: the clocks run, and what follows from them is
  /// so. At most one act begins in a tick, and its own clock runs from the
  /// next one on.
  ///
  /// It is called in each tick in which he is in the End, but not behind
  /// the loading screen nor while an arrival waits.
  pub fn tick(&mut self, now: StoryTick) -> Vec<StoryNews> {
    let mut news = Vec::new();
    if self.stage_stands() {
      self.tick_towers(&mut news);
    }
    if let Some(next) = self.next_act(now) {
      self.begin(next);
      news.push(StoryNews::Begins(next));
    }
    news
  }

  /// The glass of the tower `tower` is gone, whoever took it: its crystal
  /// falls. False when it does not count, since the glass was broken before
  /// or phase one is over.
  ///
  /// # Panics
  ///
  /// When there is no such tower: they are 0 to 3.
  pub fn break_glass(&mut self, tower: usize) -> bool {
    let counts = self.act <= DragonAct::Circling
      && self.towers[tower].stage == TowerStage::Whole;
    if counts {
      self.towers[tower] = Tower {
        stage: TowerStage::Broken,
        ..Tower::default()
      };
    }
    counts
  }

  /// She strikes the sixth `side` of the ruin `tower`. Every ruin waits for
  /// its next blow anew. The sixth sixth is the end of the ruin, which is
  /// told. A tower that is no ruin is not touched.
  ///
  /// # Panics
  ///
  /// When there is no such tower, 0 to 3, or no such side, 0 to 5.
  pub fn strike_tower(
    &mut self,
    tower: usize,
    side: u8,
  ) -> Option<StoryNews> {
    assert!(side < SIXTHS, "a ruin has the sides 0 to 5, not {side}");
    if self.towers[tower].stage != TowerStage::Torn {
      return None;
    }
    for ruin in &mut self.towers {
      if ruin.stage == TowerStage::Torn {
        ruin.clock = 0;
      }
    }
    let ruin = &mut self.towers[tower];
    ruin.struck |= 1 << side;
    if ruin.struck != TowerLook::RUIN.struck {
      return None;
    }
    *ruin = Tower::DOWN;
    Some(StoryNews::Down(tower as u8))
  }

  /// Her heart is struck, by a blow of the hand or by an arrow. An arrow
  /// takes one part of it, a blow all of them. The hit that takes the last
  /// part begins the end, which is told.
  ///
  /// It counts in phase two alone, but for one arrow: the first may strike
  /// while the lock breaks and her heart shows itself.
  pub fn strike_heart(&mut self, by_hand: bool) -> Option<StoryNews> {
    let counts = match self.act {
      DragonAct::Angry => true,
      DragonAct::LockBreaks => {
        !by_hand && self.hearts == DragonRecord::HEARTS
      }
      _ => false,
    };
    if !counts {
      return None;
    }
    self.hearts = if by_hand {
      0
    } else {
      self.hearts.saturating_sub(1)
    };
    if self.hearts > 0 {
      return None;
    }
    let end = if by_hand {
      DragonAct::ByHand
    } else {
      DragonAct::ByArrows
    };
    self.begin(end);
    Some(StoryNews::Begins(end))
  }

  /// He leaves the End, by whatever way. She comes anew if she was coming,
  /// a crystal that ticked has blown up, a ruin lies still, and the lock
  /// begins to break anew. Her end waits for him if she is struck to death,
  /// for it is there once in a world. A fall is over.
  pub fn leave(&mut self) {
    for tower in &mut self.towers {
      if matches!(tower.stage, TowerStage::Broken | TowerStage::Torn) {
        *tower = Tower::DOWN;
      }
    }
    match self.act {
      DragonAct::Coming => self.begin(DragonAct::Unmet),
      DragonAct::LockBreaks | DragonAct::ByArrows => self.clock = 0,
      DragonAct::ByHand => self.clock = DragonRecord::TO_HIM,
      DragonAct::Falling => self.begin(DragonAct::Gone),
      DragonAct::Unmet
      | DragonAct::Circling
      | DragonAct::Angry
      | DragonAct::Gone => {}
    }
  }

  /// The story is taken up again, after a load and at each entry into the
  /// End. A crystal that was still falling lies on the floor, with all of
  /// its time, and an end that was broken off begins with her where he can
  /// see her.
  ///
  /// A clock that an older build has written, in which a crystal had 20
  /// seconds on the floor, may stand at a tick at which this one has blown
  /// up already. It keeps the ticks that were left to it, or he would come
  /// back into the blast (R703).
  pub fn opened(&mut self) {
    for tower in &mut self.towers {
      if tower.stage == TowerStage::Broken {
        if tower.clock >= Tower::BLAST {
          let left = OLD_BLAST.saturating_sub(tower.clock).max(1);
          tower.clock = Tower::BLAST - left;
        }
        tower.clock = tower.clock.max(Tower::LANDS);
      }
    }
    match self.act {
      DragonAct::ByArrows => self.clock = 0,
      DragonAct::ByHand => self.clock = DragonRecord::TO_HIM,
      _ => {}
    }
  }

  /// Whether it is the time from the deciding hit to the landing, in which
  /// nothing hurts him and every gate is shut.
  pub fn is_ending(&self) -> bool {
    (DragonAct::ByArrows..=DragonAct::Falling).contains(&self.act)
  }

  /// How many towers have lost their glass.
  pub fn glasses_broken(&self) -> u32 {
    let broken = |tower: &&Tower| tower.stage != TowerStage::Whole;
    self.towers.iter().filter(broken).count() as u32
  }

  /// Whether the island is there: until she blows up.
  pub fn stage_stands(&self) -> bool {
    self.act < DragonAct::Falling
  }

  /// What was done to the chunk `chunk` of the stage.
  pub fn patch(&self, chunk: ChunkPos) -> StonePatch {
    let found = self.stones.iter().find(|(at, _)| *at == chunk);
    found.map_or(StonePatch::default(), |(_, patch)| *patch)
  }

  /// Notes what was done to the chunk `chunk` of the stage. The default
  /// patch forgets the chunk.
  pub fn set_patch(&mut self, chunk: ChunkPos, patch: StonePatch) {
    if patch == StonePatch::default() {
      self.stones.retain(|(at, _)| *at != chunk);
      return;
    }
    match self.stones.iter_mut().find(|(at, _)| *at == chunk) {
      Some((_, known)) => *known = patch,
      None => self.stones.push((chunk, patch)),
    }
  }

  /// Whether there is nothing to write.
  pub fn is_untouched(&self) -> bool {
    *self == DragonRecord::default()
  }

  /// Begins `act` with its clock at 0.
  fn begin(&mut self, act: DragonAct) {
    self.act = act;
    self.clock = 0;
  }

  /// One tick of the towers. Their clocks run wherever he is in the End.
  fn tick_towers(&mut self, news: &mut Vec<StoryNews>) {
    for (number, tower) in (0_u8..).zip(&mut self.towers) {
      match tower.stage {
        TowerStage::Whole | TowerStage::Down => {}
        TowerStage::Broken => {
          tower.clock = tower.clock.saturating_add(1);
          if tower.clock == Tower::LANDS {
            news.push(StoryNews::Lands(number));
          }
          if tower.clock == Tower::SURGES {
            news.push(StoryNews::Surges(number));
          }
          if tower.clock >= Tower::BLAST {
            *tower = Tower {
              stage: TowerStage::Torn,
              ..Tower::default()
            };
            news.push(StoryNews::Blast(number));
          }
        }
        TowerStage::Torn => {
          tower.clock = tower.clock.saturating_add(1);
          if tower.clock >= Tower::FALLS {
            *tower = Tower::DOWN;
            news.push(StoryNews::Down(number));
          }
        }
      }
    }
  }

  /// Runs the clock of the act by one tick. Returns the act that begins now,
  /// if one does.
  fn next_act(&mut self, now: StoryTick) -> Option<DragonAct> {
    let (over, next) = match self.act {
      DragonAct::Unmet => {
        (now.on_stage && now.left_platform, DragonAct::Coming)
      }
      DragonAct::Coming => {
        let over = self.run(now.on_stage, DragonRecord::COMES);
        (over, DragonAct::Circling)
      }
      DragonAct::Circling => {
        let down = |tower: &Tower| tower.stage == TowerStage::Down;
        (self.towers.iter().all(down), DragonAct::LockBreaks)
      }
      DragonAct::LockBreaks => {
        let over = self.run(now.on_stage, DragonRecord::LOCK);
        (over, DragonAct::Angry)
      }
      DragonAct::ByArrows => {
        let over = self.run(now.on_stage, DragonRecord::BY_ARROWS);
        (over, DragonAct::Falling)
      }
      DragonAct::ByHand => {
        let waits = self.clock == DragonRecord::WAITS_AT && !now.sees_her;
        let runs = now.on_stage && !waits;
        (self.run(runs, DragonRecord::BY_HAND), DragonAct::Falling)
      }
      DragonAct::Falling => {
        let late = self.run(true, DragonRecord::FALL_ENDS);
        (late || now.landed, DragonAct::Gone)
      }
      DragonAct::Angry | DragonAct::Gone => return None,
    };
    over.then_some(next)
  }

  /// Runs the clock of the act by one tick if `runs`. Returns whether it has
  /// now come to `end`.
  fn run(&mut self, runs: bool, end: u32) -> bool {
    if runs {
      self.clock = self.clock.saturating_add(1);
    }
    runs && self.clock >= end
  }
}

impl Default for DragonRecord {
  fn default() -> DragonRecord {
    DragonRecord {
      act: DragonAct::Unmet,
      clock: 0,
      hearts: DragonRecord::HEARTS,
      towers: [Tower::default(); 4],
      old_way: None,
      knew_house: false,
      stones: Vec::new(),
      town: TownRecord::default(),
    }
  }
}

impl Codec for DragonRecord {
  fn encode(&self, w: &mut BinWriter) {
    w.u8(FORM);
    w.u8(self.act as u8);
    w.u32(self.clock);
    for tower in &self.towers {
      w.u8(tower.stage as u8);
      w.u32(tower.clock);
      w.u8(tower.struck);
    }
    w.u8(self.hearts);
    w.u8(match self.old_way {
      None => 0,
      Some(false) => 1,
      Some(true) => 2,
    });
    w.bool(self.knew_house);
    w.u32(count_of(self.stones.len()));
    for (chunk, patch) in &self.stones {
      Codec::encode(chunk, w);
      w.u16(patch.0);
    }
    w.u32(count_of(self.town.laid.len()));
    for chunk in &self.town.laid {
      Codec::encode(chunk, w);
    }
    w.u32(self.town.open);
    w.u32(self.town.shut);
    for place in self.town.gates {
      w.u8(place);
    }
    w.bool(self.town.gift);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<DragonRecord, CodecError> {
    let form = r.u8()?;
    if form != FORM {
      return Err(refused("form of the dragon's record", form));
    }
    let code = r.u8()?;
    let act = DragonAct::from_code(code)
      .ok_or(refused("act of the dragon", code))?;
    let clock = r.u32()?;
    let mut towers = [Tower::default(); 4];
    for tower in &mut towers {
      *tower = tower_of(r)?;
    }
    let hearts = at_most(r, DragonRecord::HEARTS, "heart of the dragon")?;
    let old_way = match r.u8()? {
      0 => None,
      1 => Some(false),
      2 => Some(true),
      other => return Err(refused("old way into the End", other)),
    };
    let knew_house = r.bool()?;
    let mut stones = Vec::new();
    for _ in 0..r.u32()? {
      let chunk = <ChunkPos as Codec>::decode(r)?;
      stones.push((chunk, StonePatch(r.u16()?)));
    }
    let mut laid = Vec::new();
    for _ in 0..r.u32()? {
      laid.push(<ChunkPos as Codec>::decode(r)?);
    }
    let (open, shut) = (r.u32()?, r.u32()?);
    let mut gates = [0; 2];
    for gate in &mut gates {
      *gate = at_most(r, LAST_PLACE, "place of a gate of the harbour")?;
    }
    let gift = r.bool()?;
    Ok(DragonRecord {
      act,
      clock,
      hearts,
      towers,
      old_way,
      knew_house,
      stones,
      town: TownRecord {
        laid,
        open,
        shut,
        gates,
        gift,
      },
    })
  }
}

/// Reads one tower.
///
/// # Errors
///
/// `UnexpectedEnd`, and `InvalidValue` for a stage or a side that no tower
/// has.
fn tower_of(r: &mut BinReader<'_>) -> Result<Tower, CodecError> {
  let code = r.u8()?;
  let stage = TowerStage::from_code(code)
    .ok_or(refused("stage of a tower", code))?;
  Ok(Tower {
    stage,
    clock: r.u32()?,
    struck: at_most(r, TowerLook::RUIN.struck, "blows at a tower")?,
  })
}

/// Reads one byte that is `most` at most.
///
/// # Errors
///
/// `UnexpectedEnd`, and `InvalidValue` for a greater one.
fn at_most(
  r: &mut BinReader<'_>,
  most: u8,
  what: &'static str,
) -> Result<u8, CodecError> {
  let value = r.u8()?;
  if value > most {
    return Err(refused(what, value));
  }
  Ok(value)
}

/// The error for the byte `value`, which `what` never is.
fn refused(what: &'static str, value: u8) -> CodecError {
  CodecError::InvalidValue {
    what,
    value: u64::from(value),
  }
}

/// A count as the `u32` that the record stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_of(n: usize) -> u32 {
  u32::try_from(n).expect("the dragon's record has fewer than 2^32 entries")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::Rng;

  /// A tick in which he is on the stage, off the platform, and looks at her.
  const HERE: StoryTick = StoryTick {
    on_stage: true,
    left_platform: true,
    sees_her: true,
    landed: false,
  };

  /// The bytes of `record`.
  fn bytes_of(record: &DragonRecord) -> Vec<u8> {
    let mut w = BinWriter::new();
    Codec::encode(record, &mut w);
    w.into_bytes()
  }

  /// The record that all of `bytes` hold.
  fn read(bytes: &[u8]) -> Result<DragonRecord, CodecError> {
    let mut r = BinReader::new(bytes);
    let record = <DragonRecord as Codec>::decode(&mut r)?;
    r.finish()?;
    Ok(record)
  }

  /// The story in `act`, with every tower gone if it is after phase one.
  fn story(act: DragonAct) -> DragonRecord {
    let mut story = DragonRecord {
      act,
      ..DragonRecord::default()
    };
    if act > DragonAct::Circling {
      story.towers = [Tower::DOWN; 4];
    }
    story
  }

  /// The ticks until something happens in `story`, and what it is.
  fn wait(story: &mut DragonRecord, now: StoryTick) -> (u32, StoryNews) {
    for tick in 1..=2_000 {
      let news = story.tick(now);
      if let [one] = news[..] {
        return (tick, one);
      }
      assert!(news.is_empty(), "{news:?} at once");
    }
    panic!("nothing happens in {story:?}");
  }

  #[test]
  fn r640_the_acts_follow_as_the_table_has_them() {
    use DragonAct::*;
    let mut record = DragonRecord::default();
    let step = |record: &mut DragonRecord| wait(record, HERE);
    assert_eq!(step(&mut record), (1, StoryNews::Begins(Coming)));
    assert_eq!(step(&mut record), (282, StoryNews::Begins(Circling)));
    record.towers = [Tower::DOWN; 4];
    assert_eq!(step(&mut record), (1, StoryNews::Begins(LockBreaks)));
    assert_eq!(step(&mut record), (80, StoryNews::Begins(Angry)));
    for left in (1..6).rev() {
      assert_eq!(record.strike_heart(false), None);
      assert_eq!((record.hearts, record.act), (left, Angry));
    }
    let end = record.strike_heart(false);
    assert_eq!(end, Some(StoryNews::Begins(ByArrows)));
    assert_eq!((record.hearts, record.clock), (0, 0));
    assert_eq!(step(&mut record), (250, StoryNews::Begins(Falling)));
    assert_eq!(step(&mut record), (1_200, StoryNews::Begins(Gone)));
    for _ in 0..10 {
      assert!(record.tick(HERE).is_empty());
    }
    assert_eq!((record.act, record.clock), (Gone, 0));
  }

  #[test]
  fn r640_one_blow_ends_it_and_she_waits_for_his_eyes() {
    let mut record = story(DragonAct::Angry);
    let end = record.strike_heart(true);
    assert_eq!(end, Some(StoryNews::Begins(DragonAct::ByHand)));
    assert_eq!(record.hearts, 0);
    let away = StoryTick {
      sees_her: false,
      ..HERE
    };
    for _ in 0..400 {
      assert!(record.tick(away).is_empty());
    }
    assert_eq!(record.clock, 186, "she waits");
    let fall = StoryNews::Begins(DragonAct::Falling);
    assert_eq!(wait(&mut record, HERE), (247 - 186, fall));
    let landed = StoryTick {
      landed: true,
      ..StoryTick::default()
    };
    let gone = StoryNews::Begins(DragonAct::Gone);
    assert_eq!(record.tick(landed), [gone]);
  }

  #[test]
  fn r640_the_clocks_stand_while_he_is_dead_or_away() {
    let nobody = StoryTick {
      on_stage: false,
      ..HERE
    };
    for act in [
      DragonAct::Unmet,
      DragonAct::Coming,
      DragonAct::LockBreaks,
      DragonAct::Angry,
      DragonAct::ByArrows,
      DragonAct::ByHand,
    ] {
      let mut record = story(act);
      record.clock = 7;
      let before = record.clone();
      for _ in 0..2_000 {
        assert!(record.tick(nobody).is_empty());
      }
      assert_eq!(record, before);
    }
    // On the platform he is not met either, however long he stands there.
    let mut record = DragonRecord::default();
    let waits = StoryTick {
      left_platform: false,
      ..HERE
    };
    assert!(record.tick(waits).is_empty());
    assert!(record.is_untouched());
    // The fall and the towers do not wait for him.
    let mut record = story(DragonAct::Falling);
    let gone = StoryNews::Begins(DragonAct::Gone);
    assert_eq!(wait(&mut record, nobody), (1_200, gone));
    let mut record = story(DragonAct::Circling);
    assert!(record.break_glass(2));
    assert_eq!(wait(&mut record, nobody), (76, StoryNews::Lands(2)));
    assert_eq!(record.towers[2].left(), Some(224));
    assert_eq!(wait(&mut record, nobody), (124, StoryNews::Surges(2)));
    assert_eq!(wait(&mut record, nobody), (100, StoryNews::Blast(2)));
    assert_eq!(wait(&mut record, nobody), (900, StoryNews::Down(2)));
    assert_eq!(record.towers[2], Tower::DOWN);
  }

  #[test]
  fn r640_six_blows_bring_a_ruin_down_and_hold_the_others() {
    let mut record = story(DragonAct::Circling);
    let whole = record.strike_tower(1, 0);
    assert_eq!((whole, record.towers[1]), (None, Tower::default()));
    let torn = Tower {
      stage: TowerStage::Torn,
      clock: 800,
      struck: 0,
    };
    record.towers = [torn, torn, Tower::DOWN, Tower::default()];
    for side in [3, 0, 5, 1, 1, 4] {
      assert_eq!(record.strike_tower(0, side), None);
    }
    assert_eq!(record.towers[0].struck, 0b11_1011);
    assert_eq!((record.towers[0].clock, record.towers[1].clock), (0, 0));
    assert_eq!(record.strike_tower(0, 2), Some(StoryNews::Down(0)));
    assert_eq!(record.towers[0], Tower::DOWN);
    assert_eq!(record.towers[1].struck, 0);
    assert_eq!(record.strike_tower(0, 2), None, "nothing is left of it");
    assert_eq!(record.glasses_broken(), 3);
  }

  #[test]
  fn r640_glass_counts_once_and_up_to_phase_one() {
    for act in DragonAct::ALL {
      let mut record = DragonRecord {
        act,
        ..DragonRecord::default()
      };
      let counts = act <= DragonAct::Circling;
      assert_eq!(record.break_glass(3), counts, "{act:?}");
      assert!(!record.break_glass(3), "{act:?}");
      assert_eq!(record.glasses_broken(), u32::from(counts));
    }
  }

  #[test]
  fn r640_the_heart_is_struck_in_phase_two_alone() {
    for act in DragonAct::ALL {
      for by_hand in [false, true] {
        let mut record = story(act);
        let before = record.clone();
        let news = record.strike_heart(by_hand);
        match (act, by_hand) {
          (DragonAct::Angry, true) => assert!(news.is_some()),
          (DragonAct::Angry | DragonAct::LockBreaks, false) => {
            assert_eq!((news, record.hearts), (None, 5), "{act:?}");
          }
          _ => assert_eq!((news, record), (None, before), "{act:?}"),
        }
      }
    }
    // A second arrow while the lock breaks is no hit.
    let mut record = story(DragonAct::LockBreaks);
    assert_eq!(record.strike_heart(false), None);
    assert_eq!(record.strike_heart(false), None);
    assert_eq!(record.hearts, 5);
  }

  #[test]
  fn r640_what_a_leaving_and_an_opening_do_to_each_act() {
    use DragonAct::*;
    for (act, left, clock) in [
      (Unmet, Unmet, 0),
      (Coming, Unmet, 0),
      (LockBreaks, LockBreaks, 0),
      (ByArrows, ByArrows, 0),
      (ByHand, ByHand, 44),
      (Falling, Gone, 0),
    ] {
      let mut record = story(act);
      record.clock = 60;
      record.leave();
      assert_eq!(record.act, left, "{act:?}");
      if act != Unmet {
        assert_eq!(record.clock, clock, "{act:?}");
      }
    }
    for (act, clock) in [
      (Coming, 60),
      (LockBreaks, 60),
      (ByArrows, 0),
      (ByHand, 44),
      (Falling, 60),
    ] {
      let mut record = story(act);
      record.clock = 60;
      record.opened();
      assert_eq!((record.act, record.clock), (act, clock));
    }
  }

  #[test]
  fn r640_what_a_leaving_and_an_opening_do_to_the_towers() {
    let tower = |stage: TowerStage, clock: u32| Tower {
      stage,
      clock,
      struck: 0,
    };
    let mut record = story(DragonAct::Circling);
    record.towers = [
      Tower::default(),
      tower(TowerStage::Broken, 20),
      tower(TowerStage::Broken, 250),
      tower(TowerStage::Torn, 500),
    ];
    let mut opened = record.clone();
    opened.opened();
    assert_eq!(opened.towers[1].left(), Some(224), "it lies there");
    assert_eq!(opened.towers[2..], record.towers[2..]);
    record.leave();
    let gone = Tower::DOWN;
    assert_eq!(record.towers, [Tower::default(), gone, gone, gone]);
    assert_eq!(record.act, DragonAct::Circling);
  }

  #[test]
  fn r703_a_clock_of_an_older_build_keeps_what_was_left_of_it() {
    // The clock as it was saved, and what is left after the opening: a
    // crystal blew up at 476 then.
    for (clock, left) in [
      (10, 224),
      (76, 224),
      (200, 100),
      (299, 1),
      (300, 176),
      (376, 100),
      (475, 1),
      (476, 1),
      (u32::MAX, 1),
    ] {
      let mut record = story(DragonAct::Circling);
      record.towers[1] = Tower {
        stage: TowerStage::Broken,
        clock,
        struck: 0,
      };
      record.opened();
      assert_eq!(record.towers[1].left(), Some(left), "{clock}");
      let kept = record.clone();
      record.opened();
      assert_eq!(record, kept, "{clock}: once is enough");
      let mut news = Vec::new();
      for _ in 0..left {
        news.extend(record.tick(HERE));
      }
      assert_eq!(news.last(), Some(&StoryNews::Blast(1)), "{clock}");
    }
  }

  #[test]
  fn r640_the_times_of_the_stage_and_of_the_end() {
    for act in DragonAct::ALL {
      let record = story(act);
      let ends = matches!(
        act,
        DragonAct::ByArrows | DragonAct::ByHand | DragonAct::Falling
      );
      assert_eq!(record.is_ending(), ends, "{act:?}");
      let gone = matches!(act, DragonAct::Falling | DragonAct::Gone);
      assert_eq!(record.stage_stands(), !gone, "{act:?}");
    }
  }

  #[test]
  fn r640_the_patches_of_the_chunks() {
    let mut record = DragonRecord::default();
    let (near, far) = (ChunkPos::new(-116, 220), ChunkPos::new(4, -4));
    assert_eq!(record.patch(near), StonePatch::default());
    record.set_patch(near, StonePatch(StonePatch::RAISED));
    record.set_patch(far, StonePatch(StonePatch::RAZED));
    record.set_patch(near, StonePatch(StonePatch::MIXED));
    assert_eq!(record.patch(near), StonePatch(StonePatch::MIXED));
    assert_eq!(record.patch(far), StonePatch(StonePatch::RAZED));
    assert_eq!(record.stones.len(), 2);
    assert!(!record.is_untouched());
    for chunk in [near, far] {
      record.set_patch(chunk, StonePatch::default());
    }
    assert!(record.is_untouched());
  }

  /// A record in which every field says something.
  fn full() -> DragonRecord {
    DragonRecord {
      act: DragonAct::Circling,
      clock: 0x0102_0304,
      hearts: 5,
      towers: [
        Tower::default(),
        Tower {
          stage: TowerStage::Broken,
          clock: 75,
          struck: 0,
        },
        Tower {
          stage: TowerStage::Torn,
          clock: 899,
          struck: 0b10_1000,
        },
        Tower::DOWN,
      ],
      old_way: Some(true),
      knew_house: true,
      stones: vec![
        (ChunkPos::new(-116, 220), StonePatch(2047)),
        (ChunkPos::new(7, -9), StonePatch(StonePatch::RAISED)),
      ],
      town: TownRecord {
        laid: vec![ChunkPos::new(-117, 219)],
        open: 0b101,
        shut: 0b010,
        gates: [3, 4],
        gift: true,
      },
    }
  }

  #[test]
  fn r640_the_record_has_the_bytes_of_the_design() {
    let bytes = bytes_of(&full());
    // Form, act, clock; four towers; hearts, old way, the house; two chunks
    // of ten bytes; one of eight; two sets of lots; two gates; the gift.
    let long = 6 + 4 * 6 + 3 + (4 + 2 * 10) + (4 + 8) + 8 + 2 + 1;
    assert_eq!(bytes.len(), long);
    assert_eq!(bytes[..6], [1, 2, 1, 2, 3, 4]);
    assert_eq!(bytes[12..18], [1, 0, 0, 0, 75, 0]);
    assert_eq!(bytes[30..33], [5, 2, 1]);
    assert_eq!(bytes[33..37], [0, 0, 0, 2]);
    assert_eq!(bytes[45..47], [7, 255], "the first patch");
    assert_eq!(bytes[bytes.len() - 3..], [3, 4, 1]);
    assert_eq!(read(&bytes), Ok(full()));
    for old_way in [None, Some(false), Some(true)] {
      let record = DragonRecord {
        old_way,
        ..DragonRecord::default()
      };
      assert_eq!(read(&bytes_of(&record)), Ok(record));
    }
  }

  #[test]
  fn r640_a_record_that_is_cut_off_or_wrong_is_an_error() {
    let bytes = bytes_of(&full());
    for end in 0..bytes.len() {
      let back = read(&bytes[..end]);
      assert!(back.is_err(), "{end} of {} bytes read", bytes.len());
    }
    // The form, the act, the stage and the blows of the first tower, the
    // hearts, the old way, the house, a gate, the gift.
    let last = bytes.len() - 1;
    for (at, value) in [
      (0, 2),
      (1, 9),
      (6, 4),
      (11, 64),
      (30, 7),
      (31, 3),
      (32, 2),
      (last - 2, 5),
      (last, 2),
    ] {
      let mut wrong = bytes.clone();
      wrong[at] = value;
      let back = read(&wrong);
      let refused = matches!(back, Err(CodecError::InvalidValue { .. }));
      assert!(refused, "{value} at {at}: {back:?}");
    }
  }

  /// Whether the act `next` may follow on the act `last` within one tick,
  /// for one who has left the End in it or not.
  fn may_follow(last: DragonAct, next: DragonAct, left: bool) -> bool {
    use DragonAct::*;
    match (last, next) {
      (Coming, Unmet) | (Falling, Gone) if left => true,
      (Unmet, Coming)
      | (Coming, Circling)
      | (Circling, LockBreaks)
      | (LockBreaks, Angry)
      | (Angry, ByArrows | ByHand)
      | (ByArrows | ByHand, Falling)
      | (Falling, Gone) => true,
      _ => last == next,
    }
  }

  #[test]
  fn r640_every_story_goes_forward_and_is_won() {
    let mut ends = [0, 0];
    for seed in 0..100 {
      let mut rng = Rng::new(640 + seed);
      let mut record = DragonRecord::default();
      let (mut ticks, mut dead) = (0, 0_u32);
      while record.act != DragonAct::Gone {
        ticks += 1;
        assert!(ticks < 100_000, "seed {seed} never ends: {record:?}");
        let before = record.clone();
        // He leaves and comes back, or quits and comes back, or dies.
        let left = rng.chance(1.0 / 900.0);
        if left {
          record.leave();
          record.opened();
        } else if rng.chance(1.0 / 900.0) {
          record.opened();
        } else if rng.chance(1.0 / 500.0) {
          dead = 60;
        }
        dead = dead.saturating_sub(1);
        let on_stage = dead == 0;
        // He climbs and shoots, and she strikes at what is left.
        if on_stage && rng.chance(1.0 / 90.0) {
          record.break_glass(rng.below(4) as usize);
        }
        if rng.chance(1.0 / 20.0) {
          let side = rng.below(6) as u8;
          record.strike_tower(rng.below(4) as usize, side);
        }
        if on_stage && rng.chance(1.0 / 60.0) {
          let by_hand = rng.chance(0.15);
          record.strike_heart(by_hand);
        }
        record.tick(StoryTick {
          on_stage,
          left_platform: rng.chance(0.1),
          sees_her: rng.chance(0.05),
          landed: rng.chance(1.0 / 300.0),
        });
        let told = || format!("seed {seed}: {before:?} to {record:?}");
        assert!(may_follow(before.act, record.act, left), "{}", told());
        assert!(record.hearts <= before.hearts, "{}", told());
        for (was, is) in before.towers.iter().zip(&record.towers) {
          assert!(is.stage >= was.stage, "{}", told());
        }
        if record.act > DragonAct::Circling {
          assert_eq!(record.towers, [Tower::DOWN; 4], "{}", told());
        }
        if record.act == DragonAct::Falling && before.act != record.act {
          ends[usize::from(before.act == DragonAct::ByHand)] += 1;
        }
        let bytes = bytes_of(&record);
        assert_eq!(read(&bytes).as_ref(), Ok(&record));
      }
    }
    assert_eq!(ends[0] + ends[1], 100, "no end is skipped");
    assert!(ends[0] > 10 && ends[1] > 10, "both ends: {ends:?}");
  }

  #[test]
  fn r640_without_a_dragon_phase_two_comes_by_itself() {
    let mut record = DragonRecord::default();
    let mut begun = Vec::new();
    for tick in 0..2_000 {
      if tick == 300 {
        for tower in 0..4 {
          assert!(record.break_glass(tower));
        }
      }
      for news in record.tick(HERE) {
        if let StoryNews::Begins(act) = news {
          begun.push(act);
        }
      }
    }
    let acts = [
      DragonAct::Coming,
      DragonAct::Circling,
      DragonAct::LockBreaks,
      DragonAct::Angry,
    ];
    assert_eq!(begun, acts);
  }
}
