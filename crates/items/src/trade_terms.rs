//! TradeTerms: what a trading screen knows of the villager, the world and
//! the player (villager document, 10.1 and 10.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{TradeSwitches, VillagerType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The terms of one visit to a villager, fixed when its trading screen
/// opens (villager document, section 10: "priced per player at the moment
/// the trading screen opens"; R573).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TradeTerms {
  /// The biome type of the villager, which picks the pool entries (10.1).
  pub home: VillagerType,
  /// The trade switches of the world, read when offers are drawn.
  pub switches: TradeSwitches,
  /// What this villager thinks of this player, -700 to 150 (9.1).
  pub reputation: i32,
  /// The level of the player's Hero of the Village effect, 0 without it.
  pub hero_level: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TradeTerms {
  /// The terms of a stranger: no reputation and no hero effect.
  pub fn new(home: VillagerType, switches: TradeSwitches) -> TradeTerms {
    TradeTerms {
      home,
      switches,
      reputation: 0,
      hero_level: 0,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
