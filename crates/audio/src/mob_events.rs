//! Which sound event a creature is heard with, and how loud (architecture
//! R608).
//!
//! The event follows from the creature and the cue: `entity.<name>.<cue>`,
//! as in `entity.zombie.hurt`. The few creatures that the table names
//! otherwise are in one list, `OTHER_EVENTS`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{MobCue, MobKind, VOICE_PLAN};
use serde_json::Value;

use crate::block_sound::BlockSound;
use crate::sound_bank::snake_case;
use crate::step_set::StepSet;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The creatures whose event for a cue has another name than theirs.
///
/// APPROX, our own choice: the table has events of the mooshroom for what is
/// done with it alone, so it has the voice of the cow whose build it has. A
/// rabbit hops, so its jump is its step.
const OTHER_EVENTS: [(MobKind, MobCue, &str); 5] = [
  (MobKind::Mooshroom, MobCue::Ambient, "entity.cow.ambient"),
  (MobKind::Mooshroom, MobCue::Hurt, "entity.cow.hurt"),
  (MobKind::Mooshroom, MobCue::Death, "entity.cow.death"),
  (MobKind::Mooshroom, MobCue::Step, "entity.cow.step"),
  (MobKind::Rabbit, MobCue::Step, "entity.rabbit.jump"),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The events that the creature `kind` may be heard with when it does `cue`,
/// best first, each with the pitch of its clips. A young one has the events
/// of `baby_<name>` where the table has them, and else those of the grown
/// one at a higher pitch.
pub(crate) fn mob_events(
  kind: MobKind,
  young: bool,
  cue: MobCue,
) -> Vec<(String, f32)> {
  let word = cue_word(cue);
  let other = OTHER_EVENTS
    .iter()
    .find(|(whose, what, _)| (*whose, *what) == (kind, cue));
  let grown = match other {
    Some((_, _, event)) => (*event).to_string(),
    None => format!("entity.{}.{word}", kind.name()),
  };
  if young {
    let own = format!("entity.baby_{}.{word}", kind.name());
    vec![(own, 1.0), (grown, VOICE_PLAN.young_pitch)]
  } else {
    vec![(grown, 1.0)]
  }
}

/// The last word of the events of `cue`: its name in lower case with
/// underscores, and `work_<profession>` for a villager at work.
fn cue_word(cue: MobCue) -> String {
  match cue {
    MobCue::Work(job) => format!("work_{}", snake_case(&format!("{job:?}"))),
    _ => snake_case(&format!("{cue:?}")),
  }
}

/// The volume at which the event `name` of `table` is played: the lowest
/// number that the table lists for it, so that nothing is louder or carries
/// farther than it has to, and the lower end of a range only where it lists
/// nothing else (APPROX). An event whose places have a formula alone has the
/// plain volume of `cue` (`VOICE_PLAN`).
pub(crate) fn mob_volume(table: &Value, name: &str, cue: MobCue) -> f32 {
  let plays = table[name]["plays"].as_array();
  let listed: Vec<&Value> = plays
    .into_iter()
    .flatten()
    .map(|play| &play["volume"])
    .collect();
  let numbers = listed.iter().filter_map(|volume| volume.as_f64());
  // A range is a list of its two ends.
  let ranges = listed.iter().filter_map(|volume| volume[0].as_f64());
  let lowest = numbers.reduce(f64::min).or(ranges.reduce(f64::min));
  match lowest {
    Some(volume) => volume as f32,
    None if is_step(cue) => VOICE_PLAN.plain_step,
    None => VOICE_PLAN.plain_volume,
  }
}

/// Whether `cue` is a step of one kind or another.
fn is_step(cue: MobCue) -> bool {
  matches!(cue, MobCue::Step | MobCue::StepSand | MobCue::StepWood)
}

/// The cue of a step of the creature `kind` on a block of `under`: "Camels
/// step with a separate sand sound on sand and concrete powder" (L6305), and
/// the table has a step on wood for the horse.
pub(crate) fn step_cue(kind: MobKind, under: BlockSound) -> MobCue {
  match (kind, under.step_set()) {
    (MobKind::Camel, Some(StepSet::Sand)) => MobCue::StepSand,
    (MobKind::Horse, Some(StepSet::Wood)) => MobCue::StepWood,
    _ => MobCue::Step,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::Profession;

  use super::*;

  /// The names of the events of a cue, best first.
  fn names(kind: MobKind, young: bool, cue: MobCue) -> Vec<String> {
    let events = mob_events(kind, young, cue);
    events.into_iter().map(|(name, _)| name).collect()
  }

  #[test]
  fn r608_the_event_follows_from_the_creature_and_the_cue() {
    let grown = |kind, cue| names(kind, false, cue);
    assert_eq!(grown(MobKind::Zombie, MobCue::Hurt), ["entity.zombie.hurt"]);
    let bones = grown(MobKind::WitherSkeleton, MobCue::Ambient);
    assert_eq!(bones, ["entity.wither_skeleton.ambient"]);
    let stray = grown(MobKind::Cat, MobCue::StrayAmbient);
    assert_eq!(stray, ["entity.cat.stray_ambient"]);
    let work = MobCue::Work(Profession::Weaponsmith);
    let smith = grown(MobKind::Villager, work);
    assert_eq!(smith, ["entity.villager.work_weaponsmith"]);
    // The two that the table names otherwise.
    let cow = grown(MobKind::Mooshroom, MobCue::Hurt);
    assert_eq!(cow, ["entity.cow.hurt"]);
    let hop = grown(MobKind::Rabbit, MobCue::Step);
    assert_eq!(hop, ["entity.rabbit.jump"]);
  }

  #[test]
  fn r608_a_young_one_has_its_own_event_first_and_is_higher_without() {
    let young = mob_events(MobKind::Pig, true, MobCue::Death);
    let own = ("entity.baby_pig.death".to_string(), 1.0);
    let grown = ("entity.pig.death".to_string(), VOICE_PLAN.young_pitch);
    assert_eq!(young, [own, grown]);
  }

  #[test]
  fn r608_the_volume_is_the_lowest_that_the_table_lists() {
    let table: Value = serde_json::from_str(
      r#"{"a": {"plays": [{"volume": 2.0}, {"volume": 1.0}]},
          "b": {"plays": [{"volume": [1.0, 2.0]}]},
          "e": {"plays": [{"volume": [0.2, 1.0]}, {"volume": 0.9}]},
          "c": {"plays": [{"formula": "by its speed"}]},
          "d": {"plays": []}}"#,
    )
    .expect("the test table is JSON");
    let volume = |name, cue| mob_volume(&table, name, cue);
    assert_eq!(volume("a", MobCue::Ambient), 1.0);
    assert_eq!(volume("b", MobCue::Cure), 1.0);
    assert_eq!(volume("e", MobCue::Purr), 0.9, "a number before a range");
    assert_eq!(volume("c", MobCue::Step), 0.15);
    assert_eq!(volume("c", MobCue::StepWood), 0.15);
    assert_eq!(volume("d", MobCue::Eat), 1.0);
  }

  #[test]
  fn r608_a_camel_steps_on_sand_and_a_horse_on_wood_otherwise() {
    let (sand, wood) = (BlockSound::Sand, BlockSound::Wood);
    assert_eq!(step_cue(MobKind::Camel, sand), MobCue::StepSand);
    assert_eq!(step_cue(MobKind::Camel, wood), MobCue::Step);
    assert_eq!(step_cue(MobKind::Horse, wood), MobCue::StepWood);
    assert_eq!(step_cue(MobKind::Horse, sand), MobCue::Step);
    assert_eq!(step_cue(MobKind::Zombie, sand), MobCue::Step);
  }
}
