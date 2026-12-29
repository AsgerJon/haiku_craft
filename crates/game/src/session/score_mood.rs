//! The mood of the End, the motes in its air and the wind of the fall, as
//! they follow from the story of the dragon (docs/dragon_design.md, 10.4 to
//! 10.6; R647).
//!
//! They are worked out anew in each tick, so a load or a command finds them
//! right at once.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{DragonAct, TowerStage};
use haiku_mobs::EndMood;

use super::score_time::ScoreTime;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks in which her mood comes over the End as she comes
/// (docs/dragon_design.md, 10.6; APPROX, as is every figure here).
const HERS_IN: u32 = 80;

/// The ticks in which the sky goes over into her anger as the lock breaks.
const ANGER_IN: u32 = 60;

/// The tick of her end by arrows at which the End falls silent, and the
/// ticks that it takes.
const HUSH_BY_ARROWS: (u32, u32) = (14, 80);

/// The same for her end by hand.
const HUSH_BY_HAND: (u32, u32) = (20, 60);

/// The ticks in which the white of the explosion goes over into the light of
/// the embers.
const EMBER_IN: u32 = 30;

/// The tick of the wreck from which on the sky clears, and the ticks that it
/// takes. The motes come with it.
const CLEARS: (u32, u32) = (60, 120);

/// The tick after the landing from which on the End is again as it was, and
/// the ticks that it takes.
const STILL_AGAIN: (u32, u32) = (100, 300);

/// The light of the motes in the fight, in the fall and at the harbour
/// (docs/dragon_design.md, 10.4).
const MOTES: (f32, f32, f32) = (0.3, 1.0, 0.1);

/// The most that the wind of the fall is heard, the speed in blocks a tick
/// at which it is, the ticks before the landing from which on it sinks, and
/// to what (docs/dragon_design.md, 8.4 and 10.6).
const WIND: (f32, f64, u32, f32) = (0.6, 0.8, 40, 0.1);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far a change has come at `clock` that begins at the tick `from` and
/// takes `ticks` ticks, 0 to 1.
fn share_of(clock: u32, from: u32, ticks: u32) -> f32 {
  (clock.saturating_sub(from) as f32 / ticks as f32).min(1.0)
}

/// How far the sky has turned red: a quarter for each tower that has blown
/// up.
pub(super) fn bled(time: &ScoreTime) -> f32 {
  let gone = [TowerStage::Torn, TowerStage::Down];
  let fallen = time.towers.iter().filter(|t| gone.contains(&t.stage));
  fallen.count() as f32 / time.towers.len() as f32
}

/// The mood of the story at `time`, or `None` when it is over and has none
/// any more. `red` is how far the sky has turned red, which goes after
/// `bled` by degrees, and `landed` the ticks since he has landed.
pub(super) fn mood_of(
  time: &ScoreTime,
  red: f32,
  landed: Option<u32>,
) -> Option<EndMood> {
  let clock = time.clock;
  let ruled = EndMood::HERS.toward(EndMood::BLEEDING, red);
  Some(match time.act {
    DragonAct::Unmet => EndMood::STILL,
    DragonAct::Coming => {
      EndMood::STILL.toward(EndMood::HERS, share_of(clock, 0, HERS_IN))
    }
    DragonAct::Circling => ruled,
    DragonAct::LockBreaks => {
      ruled.toward(EndMood::ANGER, share_of(clock, 0, ANGER_IN))
    }
    DragonAct::Angry => EndMood::ANGER,
    DragonAct::ByArrows => {
      let (from, ticks) = HUSH_BY_ARROWS;
      EndMood::ANGER.toward(EndMood::HUSH, share_of(clock, from, ticks))
    }
    DragonAct::ByHand => {
      let (from, ticks) = HUSH_BY_HAND;
      EndMood::ANGER.toward(EndMood::HUSH, share_of(clock, from, ticks))
    }
    DragonAct::Falling => {
      let (from, ticks) = CLEARS;
      EndMood::WHITE
        .toward(EndMood::EMBER, share_of(clock, 0, EMBER_IN))
        .toward(EndMood::CLEAR, share_of(clock, from, ticks))
    }
    DragonAct::Gone => {
      let (from, ticks) = STILL_AGAIN;
      EndMood::CLEAR.toward(EndMood::STILL, share_of(landed?, from, ticks))
    }
  })
}

/// The light of the motes at `time` for one who is `near` the stage, or who
/// has landed `landed` ticks ago.
pub(super) fn motes_of(
  time: &ScoreTime,
  near: bool,
  landed: Option<u32>,
) -> f32 {
  let (fight, fall, harbour) = MOTES;
  match time.act {
    DragonAct::Unmet => 0.0,
    DragonAct::Falling if time.clock >= CLEARS.0 => fall,
    DragonAct::Gone => match landed {
      Some(ticks) if ticks < STILL_AGAIN.0 => fall,
      Some(_) => harbour,
      None => 0.0,
    },
    _ if near => fight,
    _ => 0.0,
  }
}

/// How loud the wind of the fall is, 0 to 1, for one who comes along at
/// `speed` blocks a tick and has `left` ticks to go, if that is known.
pub(super) fn wind_of(speed: f64, left: Option<u32>) -> f32 {
  let (most, full, sinks, low) = WIND;
  let wind = most * (speed / full).min(1.0) as f32;
  let left = left.map_or(1.0, |ticks| ticks as f32 / sinks as f32);
  wind.min(low + (most - low) * left.min(1.0))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::{DragonRecord, Tower};

  /// The mood at the tick `clock` of the act `act`.
  fn mood(act: DragonAct, clock: u32) -> Option<EndMood> {
    let record = DragonRecord {
      act,
      clock,
      ..DragonRecord::default()
    };
    mood_of(&ScoreTime::of(&record), 0.0, None)
  }

  #[test]
  fn r647_each_act_begins_with_the_mood_in_which_the_one_before_it_ends() {
    assert_eq!(mood(DragonAct::Unmet, 0), Some(EndMood::STILL));
    assert_eq!(mood(DragonAct::Coming, 0), Some(EndMood::STILL));
    assert_eq!(mood(DragonAct::Coming, 80), Some(EndMood::HERS));
    assert_eq!(mood(DragonAct::Circling, 0), Some(EndMood::HERS));
    assert_eq!(mood(DragonAct::LockBreaks, 0), Some(EndMood::HERS));
    assert_eq!(mood(DragonAct::LockBreaks, 60), Some(EndMood::ANGER));
    for end in [DragonAct::ByArrows, DragonAct::ByHand] {
      assert_eq!(mood(end, 14), Some(EndMood::ANGER), "{end:?}");
      assert_eq!(mood(end, 94), Some(EndMood::HUSH), "{end:?}");
    }
    assert_eq!(mood(DragonAct::Falling, 0), Some(EndMood::WHITE));
    assert_eq!(mood(DragonAct::Falling, 30), Some(EndMood::EMBER));
    assert_eq!(mood(DragonAct::Falling, 60), Some(EndMood::EMBER));
    assert_eq!(mood(DragonAct::Falling, 180), Some(EndMood::CLEAR));
    assert_eq!(mood(DragonAct::Gone, 0), None, "after a load");
  }

  #[test]
  fn r647_the_end_is_as_it_was_400_ticks_after_the_landing() {
    let gone = ScoreTime::of(&DragonRecord {
      act: DragonAct::Gone,
      ..DragonRecord::default()
    });
    let after = |ticks: u32| mood_of(&gone, 1.0, Some(ticks));
    assert_eq!(after(0), Some(EndMood::CLEAR));
    assert_eq!(after(100), Some(EndMood::CLEAR));
    assert_eq!(after(400), Some(EndMood::STILL));
    assert_eq!(after(9_000), Some(EndMood::STILL));
    assert_eq!(motes_of(&gone, false, Some(50)), 1.0);
    assert_eq!(motes_of(&gone, false, Some(100)), 0.1);
    assert_eq!(motes_of(&gone, false, None), 0.0);
  }

  #[test]
  fn r647_the_sky_turns_red_by_a_quarter_for_each_tower() {
    let mut record = DragonRecord {
      act: DragonAct::Circling,
      ..DragonRecord::default()
    };
    record.towers[1].stage = TowerStage::Broken;
    assert_eq!(bled(&ScoreTime::of(&record)), 0.0, "it still stands");
    record.towers[1].stage = TowerStage::Torn;
    record.towers[3] = Tower::DOWN;
    let time = ScoreTime::of(&record);
    assert_eq!(bled(&time), 0.5);
    let sky = mood_of(&time, 0.5, None).expect("she rules").sky;
    assert!((sky - 0.23).abs() < 1e-6, "{sky}");
    assert_eq!(motes_of(&time, true, None), 0.3);
    assert_eq!(motes_of(&time, false, None), 0.0);
  }

  #[test]
  fn r647_the_wind_follows_his_speed_and_sinks_before_the_landing() {
    assert!((wind_of(0.8, None) - 0.6).abs() < 1e-6);
    assert!((wind_of(3.6, Some(200)) - 0.6).abs() < 1e-6, "no louder");
    assert!((wind_of(0.4, Some(200)) - 0.3).abs() < 1e-6);
    assert!((wind_of(0.8, Some(20)) - 0.35).abs() < 1e-6);
    assert!((wind_of(0.8, Some(0)) - 0.1).abs() < 1e-6);
    assert_eq!(wind_of(0.0, Some(0)), 0.0);
  }
}
