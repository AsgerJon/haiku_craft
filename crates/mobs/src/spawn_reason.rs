//! SpawnReason: why an entity was created.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why an entity was created (R64).
///
/// Natural spawning checks light and placement. Commands and spawn eggs
/// skip those checks (L3462). The reason is recorded with each spawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpawnReason {
  /// Natural spawning in a loaded chunk near a player (L3323).
  Natural,
  /// Animals placed when a chunk is first generated (L3444).
  ChunkGeneration,
  /// A summon command, which skips light and biome checks (L3462).
  Command,
  /// A spawn egg used on a block face (L3462).
  SpawnEgg,
  /// A zombie called by a damaged zombie (L3452).
  Reinforcement,
  /// A Chicken hatched from a thrown Egg (L3842; R367). The spec gives the
  /// hatch odds but no reason name, so this reason is ours (APPROX).
  Hatch,
  /// A baby born to two animals in Love mode (L3611; R432). The spec
  /// gives the breeding rule but no reason name, so this reason is ours
  /// (APPROX).
  Breed,
  /// A creature made by a spawner block (R540). It is not natural
  /// spawning: light, biome and the no-spawn zones do not refuse it. The
  /// spawner itself obeys Peaceful. The reason is ours (APPROX).
  Spawner,
  /// An iron golem that villagers called (villager document, 13.3; R576).
  VillagerCall,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_8_2_10_egg_and_command_reasons_differ() {
    assert_ne!(SpawnReason::SpawnEgg, SpawnReason::Command);
    assert_ne!(SpawnReason::Natural, SpawnReason::ChunkGeneration);
  }
}
