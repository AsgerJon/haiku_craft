//! SpawnRule: the placement rule a mob spawns under (Spec 8.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which placement rule natural spawning checks (Spec 8.2.3, 8.2.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpawnRule {
  /// Monster light limits on a solid block (Spec 8.2.3).
  MonsterLight,
  /// Animals on grass with enough light (Spec 8.2.4).
  Animal,
  /// Monster light, with the End's lifting of the light-level-0 rule
  /// (Spec 1.2.3 (L104 to L113), R393, user ruling R390 item 2). Only
  /// endermen use it, and the enderman is not built yet (Spec 8.3.3,
  /// DEFER), so no mob carries this rule.
  EnderLight,
  /// Placed by a village structure or a spawn egg, never by natural
  /// spawning: no biome list names it (R430; villages are L1161).
  Structure,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
