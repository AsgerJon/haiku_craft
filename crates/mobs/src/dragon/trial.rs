//! Trial: a fight and its story side by side, for tests (R645). It does with
//! what the fight tells what the session does with it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  Aabb, DragonAct, DragonRecord, EntityId, Rng, StoryTick, Tower, Vec3,
};

use super::arrow_fate::ArrowFate;
use super::disc::{stage, Disc};
use super::dragon_fight::DragonFight;
use super::fight_event::FightEvent;
use super::foe::Foe;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The record, the fight, and what the clock of the smile is told.
#[derive(Clone, Debug)]
pub(crate) struct Trial {
  /// The story.
  pub(crate) story: DragonRecord,
  /// The fight.
  pub(crate) fight: DragonFight,
  /// Whether he looks at her as she lies before him.
  pub(crate) sees_her: bool,
  /// What stands on the stage besides the towers.
  pub(crate) wall: Option<Aabb>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Trial {
  /// The story at the beginning of `act`, and a fight that knows nothing of
  /// it yet. From `LockBreaks` on the towers are down.
  pub(crate) fn new(act: DragonAct, seed: u64) -> Trial {
    let mut story = DragonRecord {
      act,
      ..DragonRecord::default()
    };
    if act >= DragonAct::LockBreaks {
      story.towers = [Tower::DOWN; 4];
    }
    Trial {
      story,
      fight: DragonFight::begin(stage(), Rng::new(seed)),
      sees_her: true,
      wall: None,
    }
  }

  /// The stage as the record has it.
  pub(crate) fn disc(&self) -> Disc {
    let disc = Disc::of(&self.story.towers);
    match self.wall {
      Some(wall) => disc.and(wall),
      None => disc,
    }
  }

  /// One tick: the record, then the fight, then what it tells is written
  /// into the record.
  pub(crate) fn tick(
    &mut self,
    foe: Option<&Foe>,
    arrows: &[(EntityId, Vec3, Vec3)],
  ) -> (Vec<FightEvent>, Vec<(EntityId, ArrowFate)>) {
    self.story.tick(StoryTick {
      on_stage: true,
      left_platform: true,
      sees_her: self.sees_her,
      landed: false,
    });
    let disc = self.disc();
    let told = disc
      .with(|land| self.fight.tick(&self.story, foe, arrows, land));
    for event in &told.0 {
      match event {
        FightEvent::Blow { tower, side, .. } => {
          self.story.strike_tower(usize::from(*tower), *side);
        }
        FightEvent::HeartStruck { by_hand, .. } => {
          self.story.strike_heart(*by_hand);
        }
        _ => {}
      }
    }
    told
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
