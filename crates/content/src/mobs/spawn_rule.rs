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
  /// Animals on a wolf's floors with the animal light: grass, snow
  /// layer, snow block, coarse dirt, or podzol (Spec 8.2.4 table, L3351,
  /// R435). Only the wolf uses it, since no other floor list is built.
  WolfFloor,
  /// Animals on a rabbit's floors with the animal light: grass, snow
  /// layer, snow block, or sand (Spec 8.2.4 table, L3352, R440). Only the
  /// rabbit uses it, since no other floor list is built.
  RabbitFloor,
  /// Animals on a fox's floors with the animal light: grass, snow layer,
  /// snow block, podzol, or coarse dirt (Spec 8.2.4 table, L3356, R441).
  /// Only the fox uses it, since no other floor list is built.
  FoxFloor,
  /// Animals on an armadillo's floors with the animal light: grass,
  /// badlands terracotta (plain and dyed), red sand, or coarse dirt (Spec
  /// 8.2.4 table, L3359, R442). Only the armadillo uses it, since no other
  /// floor list is built.
  ArmadilloFloor,
  /// Animals on a sand block with the animal light: sand, red sand, or
  /// suspicious sand (Spec 8.2.4 table "any sand block", L1609, R445).
  /// Only the camel uses it.
  SandFloor,
  /// Animals on mycelium with the animal light (Spec 8.2.4 table, L3368:
  /// "needs a mycelium floor", which the spec marks as inferred; R596).
  /// Only the mooshroom uses it.
  MyceliumFloor,
  /// Monster light, with the End's lifting of the light-level-0 rule
  /// (Spec 1.2.3 (L104 to L113), R393, user ruling R390 item 2). Only
  /// endermen use it, and the enderman is not built yet (Spec 8.3.3,
  /// DEFER), so no mob carries this rule.
  EnderLight,
  /// Placed by a village or swamp hut structure or a spawn egg, never by
  /// natural spawning: no biome list names it (R430, R435; villages are
  /// L1161, swamp huts L1369, and the cat is structure-only at L3420).
  Structure,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
