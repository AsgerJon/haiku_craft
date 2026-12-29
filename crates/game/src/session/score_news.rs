//! What the score does with the things that happen in the fight, which have
//! no tick of their own (docs/dragon_design.md, 10.6 and 14.7; R647). The
//! fight itself plays no sound and draws no light: it only tells
//! (`Session::fight_news`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_core::{DragonAct, Vec3};
use haiku_mobs::{BurstKind, FightEvent};

use super::score_act::ScoreAct;
use super::score_rows::TOWER;
use super::score_spot::ScoreSpot;
use super::score_time::ScoreTime;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of her coming from which on her wings are heard, with the music
/// (docs/dragon_design.md, 10.6; APPROX).
const FLAPS_FROM: u32 = 40;

/// The shake of one whom she brushes, and the speed with which she throws
/// him, in blocks a tick (docs/dragon_design.md, 6.5 and 10.6; APPROX). A
/// weaker throw shakes him less.
const BRUSH: (f32, f64) = (0.8, 2.64);

/// The shake of a fireball that bursts, and how near to him that has to be
/// (docs/dragon_design.md, 10.6; APPROX).
const BALL: (f32, f64) = (0.35, 12.0);

/// The pitch at which stones break under her first blow at a side of a ruin,
/// and what each further side adds: 0.6 to 0.9 (docs/dragon_design.md, 10.6;
/// APPROX).
const BLOWS: (f32, f32) = (0.6, 0.06);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Where `event` has happened, or `None` for what comes from herself.
pub(super) fn place_of(event: &FightEvent) -> Option<Vec3> {
  match *event {
    FightEvent::Rings(at)
    | FightEvent::Burst { at, .. }
    | FightEvent::Embers(at)
    | FightEvent::Blow { at, .. }
    | FightEvent::HeartStruck { at, .. }
    | FightEvent::TiredArm(at)
    | FightEvent::ShadeScreams(at)
    | FightEvent::ShadeLeaps(at) => Some(at),
    FightEvent::Flap
    | FightEvent::Growl
    | FightEvent::Roar
    | FightEvent::Shoots
    | FightEvent::Hurt { .. }
    | FightEvent::Rammed { .. }
    | FightEvent::Throw(_) => None,
  }
}

/// What is heard and seen of `event` while the story stands at `time`.
///
/// Where a table has her voice and her wings, in her coming, in the breaking
/// of the lock and in her end, the growls of the fight are left out, or she
/// would be heard twice. In her end nothing of the fight is heard at all:
/// the silences belong to it.
pub(super) fn acts_of(
  event: &FightEvent,
  time: &ScoreTime,
) -> Vec<ScoreAct> {
  if time.is_her_end() {
    return Vec::new();
  }
  let there = ScoreSpot::There;
  let from_her =
    |sound: Sound, pitch: f32| ScoreAct::Sound(sound, pitch, ScoreSpot::Her);
  let roams = matches!(time.act, DragonAct::Circling | DragonAct::Angry);
  match *event {
    FightEvent::Flap => {
      let early = time.act == DragonAct::Coming && time.clock < FLAPS_FROM;
      let flap = ScoreAct::Sound(Sound::DragonFlap, 1.0, ScoreSpot::Wings);
      if early {
        Vec::new()
      } else {
        vec![flap]
      }
    }
    FightEvent::Growl if roams => vec![from_her(Sound::DragonGrowl, 1.0)],
    FightEvent::Roar if roams => vec![from_her(Sound::DragonGrowl, 1.1)],
    FightEvent::Growl | FightEvent::Roar => Vec::new(),
    FightEvent::Shoots => vec![from_her(Sound::DragonShoot, 1.0)],
    FightEvent::Rings(_) => vec![
      ScoreAct::Sound(Sound::GlassyRing, 1.0, there),
      ScoreAct::Flare,
    ],
    FightEvent::Burst { .. } => vec![
      ScoreAct::Sound(Sound::Explode, 1.2, there),
      ScoreAct::Burst(BurstKind::Embers, there),
      ScoreAct::ShakeWithin(BALL.0, BALL.1),
    ],
    FightEvent::Embers(_) => vec![ScoreAct::Lie],
    // He says himself that he is hurt.
    FightEvent::Hurt { .. } => Vec::new(),
    FightEvent::Rammed { .. } => vec![ScoreAct::Shake(1.0)],
    FightEvent::Throw(speed) => {
      let (most, brush) = BRUSH;
      let share = (speed.length() / brush).min(1.0) as f32;
      vec![ScoreAct::Shake(most * share)]
    }
    FightEvent::Blow { side, .. } => {
      let (first, more) = BLOWS;
      let pitch = first + more * f32::from(side);
      vec![
        ScoreAct::Rubble(TOWER, there),
        ScoreAct::Burst(BurstKind::Dust, there),
        ScoreAct::Shake(0.5),
        from_her(Sound::DragonGrowl, 0.9),
        ScoreAct::Sound(Sound::StoneBreaks, pitch, there),
      ]
    }
    // An arrow. The hit that ends it all has a table of its own, and the act
    // has changed by now.
    FightEvent::HeartStruck { .. } => vec![
      from_her(Sound::DragonHurt, 1.0),
      from_her(Sound::DragonGrowl, 1.2),
      ScoreAct::Burst(BurstKind::Embers, there),
      ScoreAct::Shake(0.15),
    ],
    FightEvent::TiredArm(_) => vec![
      ScoreAct::Sound(Sound::GlassyRing, 0.8, there),
      ScoreAct::Burst(BurstKind::Shards, there),
    ],
    FightEvent::ShadeScreams(_) | FightEvent::ShadeLeaps(_) => {
      vec![ScoreAct::Scream]
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::DamageType;
  use haiku_core::DragonRecord;

  /// The time `clock` of the act `act`.
  fn at(act: DragonAct, clock: u32) -> ScoreTime {
    ScoreTime::of(&DragonRecord {
      act,
      clock,
      ..DragonRecord::default()
    })
  }

  /// One event of each kind.
  fn events() -> [FightEvent; 16] {
    let here = Vec3::new(3.0, 205.0, -4.0);
    [
      FightEvent::Flap,
      FightEvent::Growl,
      FightEvent::Roar,
      FightEvent::Shoots,
      FightEvent::Rings(here),
      FightEvent::Burst {
        at: here,
        breaks: false,
      },
      FightEvent::Burst {
        at: here,
        breaks: true,
      },
      FightEvent::Embers(here),
      FightEvent::Hurt {
        points: 4.0,
        kind: DamageType::MobAttack,
        from: here,
      },
      FightEvent::Rammed { from: here },
      FightEvent::Throw(Vec3::new(2.4, 1.1, 0.0)),
      FightEvent::Blow {
        tower: 2,
        side: 5,
        at: here,
      },
      FightEvent::HeartStruck {
        at: here,
        by_hand: false,
      },
      FightEvent::TiredArm(here),
      FightEvent::ShadeScreams(here),
      FightEvent::ShadeLeaps(here),
    ]
  }

  /// The pitches of her growls among `acts`.
  fn growls(acts: &[ScoreAct]) -> Vec<f32> {
    acts
      .iter()
      .filter_map(|act| match act {
        ScoreAct::Sound(Sound::DragonGrowl, pitch, _) => Some(*pitch),
        _ => None,
      })
      .collect()
  }

  #[test]
  fn r647_what_happens_has_a_place_when_its_acts_ask_for_one() {
    for event in events() {
      for act in acts_of(&event, &at(DragonAct::Angry, 0)) {
        let asks = match act {
          ScoreAct::Sound(_, pitch, spot) => {
            assert!((0.5..=2.0).contains(&pitch), "{event:?}: {act:?}");
            spot == ScoreSpot::There
          }
          ScoreAct::Burst(_, spot) | ScoreAct::Rubble(_, spot) => {
            spot == ScoreSpot::There
          }
          ScoreAct::Lie | ScoreAct::ShakeWithin(..) | ScoreAct::Scream => {
            true
          }
          _ => false,
        };
        assert!(!asks || place_of(&event).is_some(), "{event:?}: {act:?}");
      }
    }
  }

  #[test]
  fn r647_nothing_of_the_fight_is_heard_in_her_end() {
    for event in events() {
      for act in [DragonAct::ByArrows, DragonAct::ByHand] {
        assert!(acts_of(&event, &at(act, 155)).is_empty(), "{event:?}");
      }
    }
  }

  #[test]
  fn r647_her_growls_are_those_of_the_table_where_it_has_them() {
    let growl = |act: DragonAct, event: FightEvent| {
      growls(&acts_of(&event, &at(act, 168)))
    };
    assert_eq!(growl(DragonAct::Circling, FightEvent::Growl), [1.0]);
    assert_eq!(growl(DragonAct::Angry, FightEvent::Roar), [1.1]);
    for act in [DragonAct::Coming, DragonAct::LockBreaks] {
      assert!(growl(act, FightEvent::Growl).is_empty(), "{act:?}");
      assert!(growl(act, FightEvent::Roar).is_empty(), "{act:?}");
    }
    let flaps = |clock: u32| {
      acts_of(&FightEvent::Flap, &at(DragonAct::Coming, clock)).len()
    };
    assert_eq!((flaps(39), flaps(40)), (0, 1));
  }

  #[test]
  fn r647_a_brush_shakes_him_and_a_gust_hardly() {
    let shake = |speed: Vec3| {
      let event = FightEvent::Throw(speed);
      match acts_of(&event, &at(DragonAct::Angry, 0))[..] {
        [ScoreAct::Shake(by)] => by,
        ref other => panic!("a throw does {other:?}"),
      }
    };
    assert!((shake(Vec3::new(2.4, 1.1, 0.0)) - 0.8).abs() < 1e-3);
    assert!(shake(Vec3::new(0.0, 0.0, 0.5)) < 0.16);
    assert!(shake(Vec3::new(9.0, 9.0, 0.0)) <= 0.8);
  }
}
