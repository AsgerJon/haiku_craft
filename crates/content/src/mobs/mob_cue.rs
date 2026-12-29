//! MobCue: what a creature does that is heard (Spec 13.7.3, L6269 to
//! L6272; R608).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Profession;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What a creature does that is heard. The sound event of the owner's table
/// follows from the creature and from the word of the cue
/// (`entity.zombie.hurt`), which the audio crate makes of the name of the
/// member. A creature whose event the table does not have is silent there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MobCue {
  /// It speaks of its own accord, now and then.
  Ambient,
  /// A cat that nobody has tamed speaks of its own accord.
  StrayAmbient,
  /// A wolf growls at a creature that runs from it.
  Growl,
  /// A cat hisses at a creature that runs from it.
  Hiss,
  /// A tamed wolf pants.
  Pant,
  /// A tamed cat purrs.
  Purr,
  /// A tamed wolf that is badly hurt whines.
  Whine,
  /// A wolf shakes the water off.
  Shake,
  /// It is hurt.
  Hurt,
  /// An iron golem cracks.
  Damage,
  /// It dies.
  Death,
  /// It takes a step.
  Step,
  /// A camel takes a step on sand (L6305).
  StepSand,
  /// A horse takes a step on wood.
  StepWood,
  /// It shoots its bow.
  Shoot,
  /// A vex goes for its victim.
  Charge,
  /// It strikes another creature, or an iron golem strikes anybody.
  Attack,
  /// A zombie makes a zombie villager of a villager.
  Infect,
  /// The cure of a zombie villager begins.
  Cure,
  /// A zombie villager is a villager again.
  Converted,
  /// An iron golem is mended.
  Repair,
  /// A sheep is shorn.
  Shear,
  /// A cow is milked.
  Milk,
  /// A hen lays an egg.
  Egg,
  /// It eats from the hand of the player.
  Eat,
  /// A horse throws its rider off.
  Angry,
  /// A horse is saddled.
  Saddle,
  /// A villager haggles.
  Trade,
  /// A villager says yes.
  Yes,
  /// A villager says no.
  No,
  /// A villager works at its job site, each profession with a sound of its
  /// own.
  Work(Profession),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MobCue {
  /// Every cue but the work of a villager, in declaration order.
  const PLAIN: [MobCue; 30] = [
    MobCue::Ambient,
    MobCue::StrayAmbient,
    MobCue::Growl,
    MobCue::Hiss,
    MobCue::Pant,
    MobCue::Purr,
    MobCue::Whine,
    MobCue::Shake,
    MobCue::Hurt,
    MobCue::Damage,
    MobCue::Death,
    MobCue::Step,
    MobCue::StepSand,
    MobCue::StepWood,
    MobCue::Shoot,
    MobCue::Charge,
    MobCue::Attack,
    MobCue::Infect,
    MobCue::Cure,
    MobCue::Converted,
    MobCue::Repair,
    MobCue::Shear,
    MobCue::Milk,
    MobCue::Egg,
    MobCue::Eat,
    MobCue::Angry,
    MobCue::Saddle,
    MobCue::Trade,
    MobCue::Yes,
    MobCue::No,
  ];

  /// Every cue: those in declaration order, and then the work of each
  /// profession.
  pub fn all() -> impl Iterator<Item = MobCue> {
    let work = Profession::ALL.into_iter().map(MobCue::Work);
    MobCue::PLAIN.into_iter().chain(work)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn r608_every_cue_is_listed_once() {
    let all: Vec<MobCue> = MobCue::all().collect();
    let once: HashSet<MobCue> = all.iter().copied().collect();
    assert_eq!(all.len(), 30 + 13);
    assert_eq!(once.len(), all.len());
    assert_eq!(all[0], MobCue::Ambient);
    assert_eq!(all[29], MobCue::No);
    assert_eq!(all[30], MobCue::Work(Profession::Armorer));
  }
}
