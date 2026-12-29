//! The tables of the score of the dragon: what is heard and seen at which
//! tick of which clock, one row a line (docs/dragon_design.md, 10.6 and
//! 24.2; R647, R702, R703).
//!
//! THE SILENCES ARE PART OF IT. Nothing sounds in the last twelve ticks
//! before her cry by arrows, and nothing but one beat from the moment he
//! looks at her until the charge. A clip lasts longer than its tick, so
//! where one could reach into a silence the table ends it (`Quiet`). A test
//! holds them.
//!
//! All ticks, pitches and strengths are our own (APPROX, R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::ops::Range;

use haiku_audio::Sound;
use haiku_content::{BlockKind, DyeColor, RockKind};
use haiku_core::{Rgb, Tower};
use haiku_mobs::BurstKind;

use super::score_act::ScoreAct::{
  self, Beat, Breaks, Burst, Flash, Glare, Quiet, Ring, Rubble, Shake, Tick,
};
use super::score_clock::ScoreClock;
use super::score_ring::ScoreRing;
use super::score_spot::ScoreSpot as At;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The brittle glass of a tower.
const GLASS: BlockKind = BlockKind::StainedGlass(DyeColor::Magenta);

/// The stone of the towers and of the island, of which rubble is made.
pub(super) const TOWER: BlockKind = BlockKind::Rock(RockKind::PurpurBlock);

/// See `TOWER`.
const ISLAND: BlockKind = BlockKind::Rock(RockKind::EndStone);

/// The colour of her heart, in which the picture flashes with the last hit.
const HEART_RGB: Rgb = Rgb::from_hex(0xFF_5A_D8);

/// The colour of the great explosion.
const WHITE_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The pitch at which the dread swells for exactly the 224 ticks of a clock
/// (docs/dragon_design.md, 10.3 and 24.2): 14.46 through its seconds.
const DREAD: f32 = 1.291;

/// The tick at which the wave comes out of the well.
const WAVE: u32 = Tower::SURGES;

/// The tick of the blast.
const BLAST: u32 = Tower::BLAST;

/// The tick of the lock at which her heart is heard for the first time.
pub(super) const FIRST_BEAT: u32 = 60;

/// She comes. The four beams and the music are worked out from the clock,
/// and the Endermen scream where they stand (`score_news.rs`), so none of
/// them is a row.
const COMING: [Row; 4] = [
  (20, ScoreAct::Sound(Sound::DragonGrowl, 0.8, At::North)),
  // The padlock on her bar snaps shut.
  (104, ScoreAct::Sound(Sound::MooringParts, 0.7, At::Beside)),
  (168, Shake(0.3)),
  (168, ScoreAct::Sound(Sound::DragonGrowl, 1.0, At::Her)),
];

/// A crystal, from its glass on. It ticks 19 times, the next time after a
/// tenth of what is left, 8 ticks at least. A 20th tick would come 6 before
/// the blast, and is left out.
const CRYSTAL: [Row; 49] = [
  (0, Breaks(GLASS, At::Crown)),
  (0, Burst(BurstKind::Shards, At::Crown)),
  (0, ScoreAct::Sound(Sound::CrystalLament, 0.9, At::Crown)),
  (9, ScoreAct::Sound(Sound::CrystalLament, 1.35, At::Crown)),
  (9, ScoreAct::Sound(Sound::DragonGrowl, 1.2, At::Her)),
  // It strikes the obsidian.
  (76, Burst(BurstKind::Embers, At::Floor)),
  (76, Burst(BurstKind::Dust, At::Floor)),
  (76, Shake(0.4)),
  (76, ScoreAct::Sound(Sound::CrystalLands, 1.0, At::Floor)),
  (76, ScoreAct::Sound(Sound::GlassyRing, 0.7, At::Floor)),
  (76, ScoreAct::Sound(Sound::CrystalDread, DREAD, At::Floor)),
  (76, Tick(0)),
  (98, Tick(1)),
  (118, Tick(2)),
  (136, Tick(3)),
  (152, Tick(4)),
  (167, Tick(5)),
  // The wave: a breath that is drawn in 25 ticks, stones that tremble, and
  // it comes out of the well.
  (WAVE - 25, ScoreAct::Sound(Sound::CrystalCharge, 1.3, At::Floor)),
  (WAVE - 20, Shake(0.25)),
  (180, Tick(6)),
  (WAVE - 10, Shake(0.4)),
  (192, Tick(7)),
  (WAVE, Shake(0.8)),
  (WAVE, Ring(ScoreRing::Spills)),
  (WAVE, Burst(BurstKind::Shards, At::Crown)),
  (WAVE, Burst(BurstKind::Dust, At::Crown)),
  (WAVE, ScoreAct::Sound(Sound::WellBursts, 0.7, At::Crown)),
  (203, Tick(8)),
  (213, Tick(9)),
  (222, Tick(10)),
  (230, Tick(11)),
  (238, Tick(12)),
  (246, Tick(13)),
  (254, Tick(14)),
  (262, Tick(15)),
  // The last breath, and the blast. Its own voice is that of the Warden, and
  // nothing else sounds with it until the stones break.
  (BLAST - 33, ScoreAct::Sound(Sound::CrystalCharge, 1.0, At::Floor)),
  (270, Tick(16)),
  (278, Tick(17)),
  (286, Tick(18)),
  (BLAST, Glare),
  (BLAST, Shake(1.0)),
  (BLAST, Ring(ScoreRing::Bursts)),
  (BLAST, Rubble(TOWER, At::Floor)),
  (BLAST, Burst(BurstKind::Embers, At::Floor)),
  (BLAST, Burst(BurstKind::Embers, At::Crown)),
  (BLAST, Burst(BurstKind::Sparks, At::Floor)),
  (BLAST, ScoreAct::Sound(Sound::GreatBlast, 1.0, At::Floor)),
  (BLAST + 6, Burst(BurstKind::Dust, At::Floor)),
  (BLAST + 6, ScoreAct::Sound(Sound::StoneBreaks, 0.7, At::Floor)),
];

/// Nothing is left of a tower: a stud on her bar goes out.
const RUIN: [Row; 1] =
  [(0, ScoreAct::Sound(Sound::MooringParts, 1.0, At::Beside))];

/// The lock breaks: three chains, then the padlock falls, and when the steel
/// has cracked her breast opens.
const LOCK: [Row; 5] = [
  (10, ScoreAct::Sound(Sound::MooringParts, 1.0, At::Beside)),
  (16, ScoreAct::Sound(Sound::MooringParts, 1.1, At::Beside)),
  (22, ScoreAct::Sound(Sound::MooringParts, 0.8, At::Beside)),
  (40, ScoreAct::Sound(Sound::DragonGrowl, 0.7, At::Her)),
  (FIRST_BEAT, Beat(1.0)),
];

/// Her end by arrows: her heart beats slower and slower, her wings carry her
/// up, she hangs without a sound, and cries.
const BY_ARROWS: [Row; 18] = [
  (0, Flash(HEART_RGB, 0.35, 8)),
  (0, Shake(0.3)),
  (0, ScoreAct::Sound(Sound::DragonHurt, 0.8, At::Her)),
  (8, Beat(0.9)),
  (14, ScoreAct::Sound(Sound::DragonGrowl, 1.3, At::Her)),
  (24, ScoreAct::Sound(Sound::DragonFlap, 0.9, At::Her)),
  (30, Beat(0.8)),
  (40, ScoreAct::Sound(Sound::DragonFlap, 0.86, At::Her)),
  (58, ScoreAct::Sound(Sound::DragonFlap, 0.82, At::Her)),
  (66, Beat(0.7)),
  (80, ScoreAct::Sound(Sound::DragonFlap, 0.78, At::Her)),
  (106, ScoreAct::Sound(Sound::DragonFlap, 0.74, At::Her)),
  (110, Beat(0.6)),
  (134, ScoreAct::Sound(Sound::DragonFlap, 0.7, At::Her)),
  // She hangs without a sound. The last beat of her wings takes 25 to 29
  // ticks and that of her heart 37 to 46, so both would reach in here.
  (150, Quiet),
  // The cry, of two voices.
  (162, ScoreAct::Sound(Sound::DragonGrowl, 0.72, At::Her)),
  (164, ScoreAct::Sound(Sound::DragonGrowl, 1.35, At::Her)),
  // The rush, which comes down with her.
  (182, ScoreAct::Sound(Sound::DragonRush, 1.0, At::Her)),
];

/// What bleeds out of her on her way up, and the streak behind her as she
/// falls.
const BY_ARROWS_ROUND: [Round; 2] = [
  (8, 150, 6, Burst(BurstKind::Embers, At::Her)),
  (217, 250, 4, Burst(BurstKind::Embers, At::Her)),
];

/// Her end by hand.
const BY_HAND: [Row; 12] = [
  (0, Flash(HEART_RGB, 0.35, 8)),
  (0, Shake(0.8)),
  (0, ScoreAct::Sound(Sound::HeartStruck, 1.0, At::Her)),
  (0, ScoreAct::Sound(Sound::DragonHurt, 0.7, At::Her)),
  (14, ScoreAct::Sound(Sound::DragonGrowl, 1.3, At::Her)),
  (34, Beat(0.9)),
  (58, Beat(0.8)),
  (84, Beat(0.7)),
  // The cry.
  (96, ScoreAct::Sound(Sound::DragonGrowl, 0.72, At::Her)),
  // The tick after `DragonRecord::WAITS_AT`: he looks at her, and the growl
  // with which she called him, which takes 75 ticks, ends.
  (187, Quiet),
  // The last beat, with the smile.
  (190, Beat(0.6)),
  (214, ScoreAct::Sound(Sound::CrystalCharge, 1.0, At::Her)),
];

/// What she throws up where she ploughs the ground.
const BY_HAND_ROUND: [Round; 2] = [
  (8, 35, 4, Burst(BurstKind::Dust, At::Plough)),
  (8, 35, 8, Rubble(ISLAND, At::Plough)),
];

/// She blows up, and the island breaks. The music begins at `FALL_AT` of
/// `score_music.rs`.
const WRECK: [Row; 17] = [
  (0, Flash(WHITE_RGB, 0.85, 24)),
  (0, Shake(1.0)),
  (0, Burst(BurstKind::Embers, At::Wreck)),
  (0, Rubble(ISLAND, At::Wreck)),
  (0, Burst(BurstKind::Shards, At::Wreck)),
  (0, ScoreAct::Sound(Sound::GreatBlast, 0.8, At::Wreck)),
  (0, ScoreAct::Sound(Sound::Explode, 0.7, At::Wreck)),
  (4, Ring(ScoreRing::Breaks)),
  (4, ScoreAct::Sound(Sound::DragonEnds, 1.0, At::Wreck)),
  (18, Shake(0.5)),
  (18, ScoreAct::Sound(Sound::StoneBreaks, 0.7, At::Wreck)),
  (40, Shake(0.5)),
  (40, ScoreAct::Sound(Sound::StoneBreaks, 0.8, At::Wreck)),
  (60, Shake(0.5)),
  (60, ScoreAct::Sound(Sound::Explode, 0.6, At::Wreck)),
  (94, Shake(0.5)),
  (94, ScoreAct::Sound(Sound::StoneBreaks, 0.5, At::Wreck)),
];

/// What flies up where the ring of the wreck is nearest to him.
const WRECK_ROUND: [Round; 2] = [
  (4, 60, 5, Rubble(ISLAND, At::Rim)),
  (4, 60, 5, Burst(BurstKind::Dust, At::Rim)),
];

/// The fall, by the ticks that are left: the bell of the harbour, once.
const FALL: [Row; 1] =
  [(60, ScoreAct::Sound(Sound::Bell, 1.0, At::Bell))];

/// After the landing: the last stone of the island falls past.
const LANDING: [Row; 3] = [
  (0, Burst(BurstKind::Dust, At::There)),
  (20, Rubble(ISLAND, At::Void)),
  (20, Breaks(ISLAND, At::Void)),
];

/// The ticks of the clock of a crystal at which it ticks.
const TICKS: usize = 19;

/// The pitch of its first tick and of its last one.
const TICK_PITCH: (f32, f32) = (0.8, 1.4);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row: the tick of its clock, and what happens then.
type Row = (u32, ScoreAct);

/// A row that comes again: at its first tick, and then each so many ticks as
/// the third number says, as long as the second one is not reached.
type Round = (u32, u32, u32, ScoreAct);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The rows of the table of `clock`, by their ticks.
fn rows_of(clock: ScoreClock) -> &'static [Row] {
  match clock {
    ScoreClock::Coming => &COMING,
    ScoreClock::Crystal => &CRYSTAL,
    ScoreClock::Ruin => &RUIN,
    ScoreClock::Lock => &LOCK,
    ScoreClock::ByArrows => &BY_ARROWS,
    ScoreClock::ByHand => &BY_HAND,
    ScoreClock::Wreck => &WRECK,
    ScoreClock::Fall => &FALL,
    ScoreClock::Landing => &LANDING,
  }
}

/// The rows of that table that come again.
fn rounds_of(clock: ScoreClock) -> &'static [Round] {
  match clock {
    ScoreClock::ByArrows => &BY_ARROWS_ROUND,
    ScoreClock::ByHand => &BY_HAND_ROUND,
    ScoreClock::Wreck => &WRECK_ROUND,
    ScoreClock::Coming
    | ScoreClock::Crystal
    | ScoreClock::Ruin
    | ScoreClock::Lock
    | ScoreClock::Fall
    | ScoreClock::Landing => &[],
  }
}

/// All that the table of `clock` does in `ticks`, tick by tick, in each the
/// rows before the ones that come again.
pub(super) fn acts_in(
  clock: ScoreClock,
  ticks: Range<u32>,
) -> Vec<ScoreAct> {
  let mut out = Vec::new();
  for tick in ticks {
    let rows = rows_of(clock).iter().filter(|row| row.0 == tick);
    out.extend(rows.map(|row| row.1));
    let again = |round: &&Round| {
      let (first, end, every, _) = **round;
      (first..end).contains(&tick) && (tick - first).is_multiple_of(every)
    };
    let rounds = rounds_of(clock).iter().filter(again);
    out.extend(rounds.map(|round| round.3));
  }
  out
}

/// The pitch of the tick `number` of the clock of a crystal: it rises from
/// the first one to the last.
pub(super) fn tick_pitch(number: u8) -> f32 {
  let (low, high) = TICK_PITCH;
  let share = f32::from(number) / (TICKS - 1) as f32;
  low + (high - low) * share.min(1.0)
}

/// The ticks since a crystal has ticked last, `clock` ticks after its glass
/// broke, or `None` before its first tick.
pub(super) fn since_tick(clock: f32) -> Option<f32> {
  let ticks = CRYSTAL.iter().filter(|row| matches!(row.1, Tick(_)));
  ticks
    .map(|row| clock - row.0 as f32)
    .filter(|since| *since >= 0.0)
    .reduce(f32::min)
}

/// The blocks that a sound of the score carries: the table of section 10.3
/// of the design, and those of the older sounds beside it, which the audio
/// crate works out from their files. A block that breaks carries as far as
/// any plain sound.
pub(super) fn reach_of(sound: Sound) -> f64 {
  match sound {
    Sound::Bell => 384.0,
    Sound::DragonGrowl => 256.0,
    Sound::CrystalDread | Sound::CrystalTick | Sound::GreatBlast => 192.0,
    Sound::DragonShoot | Sound::CrystalLands => 160.0,
    Sound::DragonRush | Sound::CrystalLament => 134.0,
    Sound::DragonFlap
    | Sound::DragonHurt
    | Sound::DragonHeart
    | Sound::GlassyRing
    | Sound::CrystalCharge
    | Sound::WellBursts => 128.0,
    Sound::DragonEnds => 112.0,
    Sound::StoneBreaks => 96.0,
    Sound::Explode | Sound::EndermanScreams => 64.0,
    _ => PLAIN_REACH,
  }
}

/// The blocks that a sound carries which is played at the volume 1.
pub(super) const PLAIN_REACH: f64 = 16.0;

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::DragonRecord;

  /// Every clock, with its first tick and the one at which it is over. The
  /// fall counts down.
  const CLOCKS: [(ScoreClock, u32); 9] = [
    (ScoreClock::Coming, DragonRecord::COMES),
    (ScoreClock::Crystal, Tower::BLAST + 7),
    (ScoreClock::Ruin, 1),
    (ScoreClock::Lock, DragonRecord::LOCK),
    (ScoreClock::ByArrows, DragonRecord::BY_ARROWS),
    (ScoreClock::ByHand, DragonRecord::BY_HAND),
    (ScoreClock::Wreck, 282),
    (ScoreClock::Fall, 299),
    (ScoreClock::Landing, 400),
  ];

  /// Whether `act` is one that is heard.
  fn is_heard(act: &ScoreAct) -> bool {
    matches!(
      act,
      ScoreAct::Sound(..) | Breaks(..) | Beat(_) | Tick(_) | ScoreAct::Scream
    )
  }

  #[test]
  fn r647_the_rows_of_each_table_are_in_order_and_within_its_clock() {
    for (clock, over) in CLOCKS {
      let rows = rows_of(clock);
      assert!(!rows.is_empty(), "{clock:?}");
      for two in rows.windows(2) {
        assert!(two[0].0 <= two[1].0, "{clock:?}: {two:?}");
      }
      let last = rows[rows.len() - 1].0;
      assert!(last < over, "{clock:?} is over at {over}, not at {last}");
      for (first, end, every, act) in rounds_of(clock) {
        assert!(first < end && *end <= over, "{clock:?}: {act:?}");
        assert!(*every >= 4, "{clock:?}: {act:?} too often");
      }
    }
  }

  #[test]
  fn r647_a_table_is_told_whole_tick_by_tick() {
    for (clock, over) in CLOCKS {
      let whole = acts_in(clock, 0..over);
      let again: usize = rounds_of(clock)
        .iter()
        .map(|(first, end, every, _)| {
          ((end - first).div_ceil(*every)) as usize
        })
        .sum();
      assert_eq!(whole.len(), rows_of(clock).len() + again, "{clock:?}");
      let single: Vec<ScoreAct> =
        (0..over).flat_map(|t| acts_in(clock, t..t + 1)).collect();
      assert_eq!(whole, single, "{clock:?}");
    }
    assert_eq!(acts_in(ScoreClock::ByArrows, 217..218).len(), 1);
    assert!(acts_in(ScoreClock::ByArrows, 218..221).is_empty());
  }

  #[test]
  fn r647_a_crystal_ticks_19_times_and_ever_faster() {
    let ticks: Vec<(u32, u8)> = CRYSTAL
      .iter()
      .filter_map(|(tick, act)| match act {
        Tick(number) => Some((*tick, *number)),
        _ => None,
      })
      .collect();
    assert_eq!(ticks.len(), TICKS);
    let mut at = Tower::LANDS;
    for (place, &(tick, number)) in ticks.iter().enumerate() {
      assert_eq!((tick, usize::from(number)), (at, place));
      // The next one after a tenth of what is left, 8 at least: no light
      // pulses faster than 2.5 times a second.
      at += ((Tower::BLAST - at + 5) / 10).max(8);
    }
    assert!(at + 8 > Tower::BLAST, "a 20th would come at {at}");
    assert_eq!(tick_pitch(0), 0.8);
    assert!((tick_pitch(18) - 1.4).abs() < 1e-6);
    assert_eq!(since_tick(75.0), None);
    assert_eq!(since_tick(76.5), Some(0.5));
    assert_eq!(since_tick(117.0), Some(19.0));
    assert_eq!(since_tick(118.0), Some(0.0));
  }

  #[test]
  fn r702_the_wave_is_heard_and_felt_before_it_comes() {
    let at = |tick: u32| acts_in(ScoreClock::Crystal, tick..tick + 1);
    let charge = ScoreAct::Sound(Sound::CrystalCharge, 1.3, At::Floor);
    // The charge lasts 33 ticks, and 25 at this pitch.
    assert!(at(Tower::SURGES - 25).contains(&charge));
    assert!((33.0_f32 / 1.3 - 25.0).abs() < 0.5);
    assert!(at(Tower::SURGES - 20).contains(&Shake(0.25)));
    let comes = at(Tower::SURGES);
    assert!(comes.contains(&Ring(ScoreRing::Spills)), "{comes:?}");
    let wind = ScoreAct::Sound(Sound::WellBursts, 0.7, At::Crown);
    assert!(comes.contains(&wind), "{comes:?}");
  }

  #[test]
  fn r703_the_blast_has_the_voice_of_the_warden_alone() {
    let heard = |ticks: Range<u32>| -> Vec<ScoreAct> {
      let acts = acts_in(ScoreClock::Crystal, ticks).into_iter();
      acts.filter(is_heard).collect()
    };
    let blast = Tower::BLAST;
    let boom = ScoreAct::Sound(Sound::GreatBlast, 1.0, At::Floor);
    assert_eq!(heard(blast..blast + 6), [boom]);
    // The charge begins as many ticks before as its clip is long, and the
    // last tick of the clock is over by then.
    let charge = ScoreAct::Sound(Sound::CrystalCharge, 1.0, At::Floor);
    assert_eq!(heard(blast - 33..blast - 32), [charge]);
    assert!(heard(blast - 13..blast).is_empty());
  }

  #[test]
  fn r647_every_sound_of_the_tables_is_in_reach_of_where_it_is_heard() {
    for (clock, over) in CLOCKS {
      for act in acts_in(clock, 0..over) {
        let (sound, spot) = match act {
          ScoreAct::Sound(sound, pitch, spot) => {
            assert!((0.5..=2.0).contains(&pitch), "{clock:?}: {act:?}");
            (sound, spot)
          }
          Beat(pitch) => {
            assert!((0.5..=2.0).contains(&pitch), "{clock:?}: {act:?}");
            (Sound::DragonHeart, At::Her)
          }
          Tick(_) => (Sound::CrystalTick, At::Floor),
          _ => continue,
        };
        let reach = reach_of(sound);
        let most = spot.most(reach);
        assert!(most > 0.0 && most < reach, "{clock:?}: {act:?}");
        // Dread, clock and blast from 40 blocks, the wreck from 45: none of
        // them carries too little for that.
        let wanted = match spot {
          At::Floor | At::Crown => 40.0,
          At::Wreck => 45.0,
          At::North => 180.0,
          At::Beside => 6.0,
          _ => most,
        };
        assert_eq!(most, wanted, "{clock:?}: {act:?}");
        // Nor does the table of the reaches promise more than the volume
        // gives, but for the bell, whose clips carry farther by themselves.
        let volume = f64::from(sound.volume()).max(1.0) * PLAIN_REACH;
        assert!(reach <= volume || sound == Sound::Bell, "{sound:?}");
      }
    }
  }

  #[test]
  fn r647_the_silences_are_part_of_the_score() {
    let quiet = |clock: ScoreClock, ticks: Range<u32>| {
      let acts = acts_in(clock, ticks);
      assert!(!acts.iter().any(is_heard), "{clock:?}: {acts:?}");
    };
    // Before the cry she hangs without a sound, and nothing bleeds. What
    // began before ends as the silence begins.
    quiet(ScoreClock::ByArrows, 135..162);
    assert_eq!(acts_in(ScoreClock::ByArrows, 150..151), [Quiet]);
    assert!(acts_in(ScoreClock::ByArrows, 151..162).is_empty());
    // Before the smile nothing but his own steps, and after the charge
    // nothing until she blows up.
    quiet(ScoreClock::ByHand, 97..190);
    // The growl for one who does not look ends when her clock goes on.
    let looks = DragonRecord::WAITS_AT + 1;
    assert_eq!(acts_in(ScoreClock::ByHand, looks..looks + 1), [Quiet]);
    quiet(ScoreClock::ByHand, 191..214);
    quiet(ScoreClock::ByHand, 215..DragonRecord::BY_HAND);
    quiet(ScoreClock::Wreck, 95..282);
  }

  #[test]
  fn r647_the_flashes_of_a_table_are_far_apart_and_not_too_bright() {
    for (clock, over) in CLOCKS {
      let mut last: Option<u32> = None;
      for tick in 0..over {
        for act in acts_in(clock, tick..tick + 1) {
          let strength = match act {
            Flash(_, strength, ticks) => {
              assert!(ticks >= 2, "{clock:?}");
              strength
            }
            Glare => 0.85,
            _ => continue,
          };
          assert!((0.0..=0.85).contains(&strength), "{clock:?}");
          let far = last.is_none_or(|before| tick - before >= 20);
          assert!(far, "{clock:?} at {tick}");
          last = Some(tick);
        }
      }
    }
  }
}
