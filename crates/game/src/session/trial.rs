//! The commands `dragon bar`, `dragon mood` and `dragon burst`, which show
//! the light of the story without it (docs/dragon_design.md, 11.4; R640,
//! R646).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{DragonAct, DragonRecord, Rgb, Tower, TowerStage, Vec3};
use haiku_mobs::{Burst, BurstKind, EndSight, Halo, LightRay, LightRing};
use haiku_world::FluidMode;

use super::Session;
use crate::bar_trial::BarTrial;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;
use crate::mood_name::MoodName;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks for which a burst and the lights beside it are shown (APPROX,
/// R646).
const SHOWN_FOR: u32 = 100;

/// The most blocks from the eye to the place of a burst, when he looks at no
/// block that is nearer (APPROX, R646).
const BURST_AWAY: f64 = 12.0;

/// The blocks by which it lies before the block that he looks at (APPROX,
/// R646).
const BURST_BEFORE: f64 = 0.5;

/// The light of the motes in the fight, and in the fall
/// (docs/dragon_design.md, 10.4).
const MOTES: (f32, f32) = (0.3, 1.0);

/// By how much a shake falls in a tick (docs/dragon_design.md, 10.4).
const SHAKE_FALLS: f32 = 1.0 / 30.0;

/// How hard a crystal shakes the picture that lands, and a blow at a ruin
/// (docs/dragon_design.md, 10.6).
const SHAKES: (f32, f32) = (0.4, 0.5);

/// The colour of the light of a crystal (docs/dragon_design.md, 10.4).
const CRYSTAL_RGB: Rgb = Rgb::from_hex(0xD0_7C_FF);

/// The colour of a beam at half of its strength (docs/dragon_design.md,
/// 10.4).
const BEAM_RGB: Rgb = Rgb::from_hex(0x61_16_50);

/// How far a ring of light runs, in blocks, and how far in a tick
/// (docs/dragon_design.md, 10.6; the speed is APPROX, R646).
const RING: (f32, f32) = (40.0, 2.0);

/// The blocks that a beam of the trial is high (APPROX, R646).
const BEAM_HIGH: f64 = 60.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the commands show (R640). Runtime only.
#[derive(Debug, Default)]
pub(super) struct LightTrial {
  /// The mood in place of that of the story.
  mood: Option<MoodName>,
  /// The story whose bars are shown in place of those of the true one. It
  /// is one that nobody plays: only its bars are looked at (R646).
  bars: Option<DragonRecord>,
  /// The bursts, each with the game time at which it began (R646).
  bursts: Vec<(Burst, u64)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LightTrial {
  /// The story whose bars a command shows, if one does (R646).
  pub(super) fn bars(&self) -> Option<&DragonRecord> {
    self.bars.as_ref()
  }

  /// Runs the clock of the crystal that a command shows by one tick. Its
  /// bars are gone when it would blow up (R646).
  pub(super) fn step_bars(&mut self) {
    let Some(record) = &mut self.bars else {
      return;
    };
    let mut over = false;
    for tower in &mut record.towers {
      if tower.stage == TowerStage::Broken {
        tower.clock += 1;
        over |= tower.clock >= Tower::BLAST;
      }
    }
    if over {
      self.bars = None;
    }
  }
}

impl Session {
  /// Puts what the commands show into `sight`, last of all.
  pub(super) fn show_trial(&self, sight: &mut EndSight, partial: f32) {
    if let Some(name) = self.trial.mood {
      sight.mood = name.mood();
      sight.motes = motes_in(name);
    }
    for (burst, born) in &self.trial.bursts {
      let ticks = self.world.game_time.saturating_sub(*born);
      if ticks < u64::from(SHOWN_FOR) {
        let age = ticks as f32 + partial;
        show_burst(sight, Burst { age, ..*burst });
      }
    }
  }

  /// `dragon bar`, `dragon mood` and `dragon burst` (`dragon_command`).
  /// Every text is our own (APPROX, R646).
  ///
  /// `dragon mood` has no word for none in its place, so the same mood once
  /// more takes it away again.
  ///
  /// # Errors
  ///
  /// `Failed` when `op` is none of the three.
  pub(super) fn light_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    let told = match op {
      DragonOp::Bar(None) => {
        self.trial.bars = None;
        "The bars are those of the story again".to_owned()
      }
      DragonOp::Bar(Some(trial)) => {
        self.trial.bars = Some(story_with(trial));
        "The bars of a trial are shown".to_owned()
      }
      DragonOp::Mood(name) if self.trial.mood == Some(name) => {
        self.trial.mood = None;
        "The mood of the End is that of the story again".to_owned()
      }
      DragonOp::Mood(name) => {
        self.trial.mood = Some(name);
        format!(
          "The mood of the End is \"{0}\"; \"dragon mood {0}\" ends it",
          name.name()
        )
      }
      DragonOp::Burst(kind) => {
        self.begin_burst(kind);
        "It bursts where you look".to_owned()
      }
      other => {
        let reason = format!("{other:?} shows no light of the dragon");
        return Err(CommandError::Failed(reason));
      }
    };
    Ok(CommandOutput::line(told))
  }

  /// Begins a burst of the kind `kind` where the player looks (R646).
  fn begin_burst(&mut self, kind: BurstKind) {
    let now = self.world.game_time;
    let lives = |born: u64| now.saturating_sub(born) < u64::from(SHOWN_FOR);
    self.trial.bursts.retain(|(_, born)| lives(*born));
    let eye = self.player.eye_pos();
    let look = self.player.look();
    let far = eye + look * BURST_AWAY;
    let hit = self.world.raycast(eye, far, FluidMode::Ignore);
    let at = hit.map_or(far, |hit| hit.point - look * BURST_BEFORE);
    // The lights lie in the land, also for one who is aboard a ship.
    let at = at + (self.place() - self.player.body.pos);
    let burst = Burst {
      at,
      kind,
      age: 0.0,
      seed: now,
    };
    self.trial.bursts.push((burst, now));
  }
}

/// A story in which the bars are those of `trial`. The one with a clock has
/// her bar over it, as the true one has.
fn story_with(trial: BarTrial) -> DragonRecord {
  let mut record = DragonRecord {
    act: DragonAct::Circling,
    ..DragonRecord::default()
  };
  match trial {
    BarTrial::Locked(studs) => {
      for tower in record.towers.iter_mut().skip(usize::from(studs)) {
        *tower = Tower::DOWN;
      }
    }
    BarTrial::Hearts(left) => {
      record.act = DragonAct::Angry;
      record.hearts = left;
    }
    BarTrial::Clock(ticks) => {
      record.towers[0] = Tower {
        stage: TowerStage::Broken,
        clock: Tower::BLAST.saturating_sub(ticks),
        struck: 0,
      };
    }
  }
  record
}

/// The light of the motes that goes with the mood `name`
/// (docs/dragon_design.md, 10.4).
fn motes_in(name: MoodName) -> f32 {
  match name {
    MoodName::Still => 0.0,
    MoodName::Clear => MOTES.1,
    MoodName::Hers
    | MoodName::Bleeding
    | MoodName::Anger
    | MoodName::Hush
    | MoodName::White
    | MoodName::Ember => MOTES.0,
  }
}

/// Puts `burst` into `sight` with the lights that the story has beside such
/// a one, so that a command shows each kind of them: with embers a round
/// light, a ring and a shake, with splinters a beam, and with rubble a shake
/// (APPROX, R646).
fn show_burst(sight: &mut EndSight, burst: Burst) {
  let Burst { at, age, .. } = burst;
  sight.bursts.push(burst);
  match burst.kind {
    BurstKind::Rubble(_) => shake(sight, SHAKES.1, age),
    BurstKind::Dust | BurstKind::Sparks => {}
    BurstKind::Embers => {
      shake(sight, SHAKES.0, age);
      let (far, speed) = RING;
      let left = 1.0 - age * speed / far;
      if left > 0.0 {
        sight.halos.push(Halo {
          at,
          reach: 6.0,
          least: 0.03,
          rgb: CRYSTAL_RGB,
          strength: 0.6 * left,
        });
        sight.rings.push(LightRing {
          at,
          radius: age * speed,
          width: 1.0,
          slope: (0.0, 0.0),
          rgb: CRYSTAL_RGB,
          strength: left,
        });
      }
    }
    BurstKind::Shards => sight.rays.push(LightRay {
      from: at,
      to: at + Vec3::new(0.0, BEAM_HIGH, 0.0),
      half: 0.25,
      rgb: BEAM_RGB,
      flow: Some(age * RING.1),
    }),
  }
}

/// Shakes `sight` as hard as something does that shook it by `force` `age`
/// ticks ago, unless it shakes harder already.
fn shake(sight: &mut EndSight, force: f32, age: f32) {
  let left = (force - age * SHAKE_FALLS).max(0.0);
  sight.shake = sight.shake.max(left);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::DimensionId;
  use haiku_mobs::{BossBarLook, EndMood};

  use super::super::stronghold_fixture::{open, scratch};
  use super::*;

  /// A session in the End, in a folder of the name `name`, which it gives
  /// too.
  fn the_end(name: &str) -> (Session, std::path::PathBuf) {
    let dir = scratch(name);
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    (session, dir)
  }

  /// Gives `op` as a command, which has to be done.
  fn say(session: &mut Session, op: DragonOp) {
    let told = session.dragon_command(op).expect("it is done");
    assert_eq!(told.lines.len(), 1, "{op:?}");
  }

  #[test]
  fn r646_a_command_shows_each_of_the_bars() {
    let (mut session, dir) = the_end("r646_trial_bars");
    let look = |session: &mut Session| -> Vec<(BossBarLook, i32)> {
      session.tick_bars();
      let bars = session.boss_bars();
      bars.iter().map(|bar| (bar.look, bar.filled)).collect()
    };
    assert!(look(&mut session).is_empty());
    let locked = |studs| (BossBarLook::Locked { studs, lock: 0 }, 182);
    say(&mut session, DragonOp::Bar(Some(BarTrial::Locked(3))));
    assert_eq!(look(&mut session), [locked(0b0111)]);
    say(&mut session, DragonOp::Bar(Some(BarTrial::Hearts(4))));
    let pieces = |left, falls| BossBarLook::Pieces { left, falls };
    assert_eq!(look(&mut session), [(pieces(4, 1), 182)], "two fall");
    say(&mut session, DragonOp::Bar(Some(BarTrial::Hearts(3))));
    assert_eq!(look(&mut session), [(pieces(3, 1), 121)], "one falls");
    // Three seconds before a blast: hers, and under it that of the crystal.
    say(&mut session, DragonOp::Bar(Some(BarTrial::Clock(60))));
    let clock = BossBarLook::Clock { trembles: true };
    assert_eq!(look(&mut session), [locked(15), (clock, 28)]);
    for _ in 0..59 {
      assert_eq!(look(&mut session).len(), 2);
    }
    assert!(look(&mut session).is_empty(), "it has blown up");
    say(&mut session, DragonOp::Bar(Some(BarTrial::Locked(0))));
    assert_eq!(look(&mut session), [locked(0)]);
    say(&mut session, DragonOp::Bar(None));
    assert!(look(&mut session).is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r646_a_command_shows_a_mood_and_takes_it_away_again() {
    let (mut session, dir) = the_end("r646_trial_mood");
    let mood = |session: &Session| {
      let sight = session.end_sight(0.5).expect("it is the End");
      (sight.mood, sight.motes)
    };
    assert_eq!(mood(&session), (EndMood::STILL, 0.0));
    say(&mut session, DragonOp::Mood(MoodName::Anger));
    assert_eq!(mood(&session), (EndMood::ANGER, 0.3));
    say(&mut session, DragonOp::Mood(MoodName::Clear));
    assert_eq!(mood(&session), (EndMood::CLEAR, 1.0));
    say(&mut session, DragonOp::Mood(MoodName::Clear));
    assert_eq!(mood(&session), (EndMood::STILL, 0.0));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r646_a_command_shows_a_burst_with_its_lights() {
    let (mut session, dir) = the_end("r646_trial_burst");
    let sight = |session: &Session| {
      session.end_sight(0.5).expect("it is the End")
    };
    say(&mut session, DragonOp::Burst(BurstKind::Embers));
    session.world.game_time += 5;
    let shown = sight(&session);
    assert_eq!(shown.bursts.len(), 1);
    assert_eq!(shown.bursts[0].age, 5.5);
    let away = (shown.bursts[0].at - session.player.eye_pos()).length();
    assert!(away < 12.1, "{away}");
    assert_eq!(shown.rings[0].radius, 11.0);
    assert_eq!((shown.halos.len(), shown.rays.len()), (1, 0));
    assert!((shown.shake - (0.4 - 5.5 / 30.0)).abs() < 1e-6);
    say(&mut session, DragonOp::Burst(BurstKind::Shards));
    let shown = sight(&session);
    assert_eq!((shown.bursts.len(), shown.rays.len()), (2, 1));
    session.world.game_time += 100;
    assert_eq!(sight(&session), EndSight::default(), "all is over");
    // Another command of the dragon is none of the light.
    assert!(session.light_command(DragonOp::Come).is_err());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
