//! ScoreTrial: a table of the score of the dragon that runs without her, for
//! the command `dragon score` (docs/dragon_design.md, 11.4; R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  DragonAct, DragonRecord, StoryTick, Tower, TowerStage, Vec3,
};

use super::score_time::ScoreTime;
use crate::score_scene::ScoreScene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick at which the trial of a crystal is over: the dust of its blast
/// has settled (APPROX, R647).
const CRYSTAL_OVER: u32 = Tower::BLAST + 100;

/// The tick at which that of the wreck is over: the sky is clear, and the
/// music of the fall has been heard for a while (APPROX, R647).
const WRECK_OVER: u32 = 400;

/// How far over the place of a trial her side of it is, in blocks (APPROX,
/// R647).
const HER_HEIGHT: f64 = 14.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A story of its own that goes through one scene. The true one goes on
/// beside it, and is not heard meanwhile.
#[derive(Debug)]
pub(super) struct ScoreTrial {
  /// The scene.
  scene: ScoreScene,
  /// Its story.
  record: DragonRecord,
  /// The ticks of the scene so far.
  clock: u32,
  /// Whether its first tick has been told.
  begun: bool,
  /// Where it plays: the middle of the stage and of the floor of its tower.
  pub(super) at: Vec3,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreTrial {
  /// The scene `scene` at `at` from its tick `tick` on, or `None` when it is
  /// over by then. That of a crystal has nothing more to begin with once it
  /// has blown up.
  pub(super) fn new(
    scene: ScoreScene,
    tick: u32,
    at: Vec3,
  ) -> Option<ScoreTrial> {
    let last = match scene {
      ScoreScene::Crystal => Tower::BLAST,
      _ => ScoreTrial::over(scene),
    };
    if tick >= last {
      return None;
    }
    let mut record = DragonRecord {
      clock: tick,
      ..DragonRecord::default()
    };
    record.act = match scene {
      ScoreScene::Coming => DragonAct::Coming,
      ScoreScene::Crystal => DragonAct::Circling,
      ScoreScene::Arrows => DragonAct::ByArrows,
      ScoreScene::Hand => DragonAct::ByHand,
      ScoreScene::Wreck => DragonAct::Falling,
    };
    if scene == ScoreScene::Crystal {
      record.clock = 0;
      record.towers[0] = Tower {
        stage: TowerStage::Broken,
        clock: tick,
        struck: 0,
      };
    }
    Some(ScoreTrial {
      scene,
      record,
      clock: tick,
      begun: false,
      at,
    })
  }

  /// The tick at which `scene` is over.
  fn over(scene: ScoreScene) -> u32 {
    match scene {
      ScoreScene::Coming => DragonRecord::COMES,
      ScoreScene::Crystal => CRYSTAL_OVER,
      ScoreScene::Arrows => DragonRecord::BY_ARROWS,
      ScoreScene::Hand => DragonRecord::BY_HAND,
      ScoreScene::Wreck => WRECK_OVER,
    }
  }

  /// Goes on by one tick, but for the first call, after which it stands at
  /// the tick that was asked for. False when the scene is over.
  pub(super) fn step(&mut self) -> bool {
    if !std::mem::replace(&mut self.begun, true) {
      return true;
    }
    self.clock += 1;
    self.record.tick(StoryTick {
      on_stage: true,
      left_platform: true,
      sees_her: true,
      landed: false,
    });
    self.clock < ScoreTrial::over(self.scene)
  }

  /// Where its story stands.
  pub(super) fn time(&self) -> ScoreTime {
    ScoreTime::of(&self.record)
  }

  /// Where she would be.
  pub(super) fn her(&self) -> Vec3 {
    self.at + Vec3::new(0.0, HER_HEIGHT, 0.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::score_act::ScoreAct;
  use super::super::score_clock::ScoreClock;
  use super::super::score_clocks::ScoreClocks;
  use super::super::score_rows::acts_in;
  use super::*;

  /// What is heard and seen of a trial of `scene` from `tick` on.
  fn told(scene: ScoreScene, tick: u32) -> Vec<ScoreAct> {
    let mut trial =
      ScoreTrial::new(scene, tick, Vec3::ZERO).expect("it is not over");
    let mut clocks = ScoreClocks::before_all();
    let mut out = Vec::new();
    while trial.step() {
      let due = clocks.hear(&trial.time(), false);
      out.extend(due.into_iter().map(|due| due.1));
    }
    out
  }

  #[test]
  fn r647_a_trial_tells_its_table_from_the_tick_that_is_asked_for() {
    for (scene, clock) in [
      (ScoreScene::Coming, ScoreClock::Coming),
      (ScoreScene::Arrows, ScoreClock::ByArrows),
      (ScoreScene::Hand, ScoreClock::ByHand),
      (ScoreScene::Wreck, ScoreClock::Wreck),
      (ScoreScene::Crystal, ScoreClock::Crystal),
    ] {
      let over = ScoreTrial::over(scene);
      assert_eq!(told(scene, 0), acts_in(clock, 0..over), "{scene:?}");
      assert_eq!(told(scene, 60), acts_in(clock, 60..over), "{scene:?}");
      assert!(ScoreTrial::new(scene, over, Vec3::ZERO).is_none());
    }
    let blown = Tower::BLAST;
    let late = ScoreTrial::new(ScoreScene::Crystal, blown, Vec3::ZERO);
    assert!(late.is_none(), "it has blown up");
    // From the strike on, with the whole of its dread.
    let strike = told(ScoreScene::Crystal, Tower::LANDS);
    let wanted = acts_in(ScoreClock::Crystal, Tower::LANDS..CRYSTAL_OVER);
    assert_eq!(strike, wanted);
  }
}
