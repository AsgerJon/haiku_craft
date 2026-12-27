//! Profession: the jobs a villager takes from its workstation (Spec 7.11.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::catalog::trades::{crafts, food, library, rebalance, smiths};
use crate::{BlockKind, Trade, TradeSwitches};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The highest villager level, Master (L3122).
pub const TOP_LEVEL: u8 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A villager profession, each with the workstation that gives it
/// (L3106 to L3120).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Profession {
  /// Armorer, from a Blast Furnace (L3108).
  Armorer,
  /// Butcher, from a Smoker (L3109).
  Butcher,
  /// Cartographer, from a Cartography Table (L3110).
  Cartographer,
  /// Cleric, from a Brewing Stand (L3111).
  Cleric,
  /// Farmer, from a Composter (L3112).
  Farmer,
  /// Fisherman, from a Barrel (L3113).
  Fisherman,
  /// Fletcher, from a Fletching Table (L3114).
  Fletcher,
  /// Leatherworker, from a Cauldron (L3115).
  Leatherworker,
  /// Librarian, from a Lectern (L3116).
  Librarian,
  /// Mason, from a Stonecutter (L3117).
  Mason,
  /// Shepherd, from a Loom (L3118).
  Shepherd,
  /// Toolsmith, from a Smithing Table (L3119).
  Toolsmith,
  /// Weaponsmith, from a Grindstone (L3120).
  Weaponsmith,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Profession {
  /// Every profession in table order (L3108 to L3120).
  pub const ALL: [Profession; 13] = [
    Profession::Armorer,
    Profession::Butcher,
    Profession::Cartographer,
    Profession::Cleric,
    Profession::Farmer,
    Profession::Fisherman,
    Profession::Fletcher,
    Profession::Leatherworker,
    Profession::Librarian,
    Profession::Mason,
    Profession::Shepherd,
    Profession::Toolsmith,
    Profession::Weaponsmith,
  ];

  /// The workstation block that gives this profession (L3106 to L3120).
  ///
  /// The Cauldron is the only cauldron form built (R245). The spec's
  /// water, lava, and powder snow cauldrons (L3115) are a gap.
  pub fn job_site(self) -> BlockKind {
    match self {
      Profession::Armorer => BlockKind::BlastFurnace,
      Profession::Butcher => BlockKind::Smoker,
      Profession::Cartographer => BlockKind::CartographyTable,
      Profession::Cleric => BlockKind::BrewingStand,
      Profession::Farmer => BlockKind::Composter,
      Profession::Fisherman => BlockKind::Barrel,
      Profession::Fletcher => BlockKind::FletchingTable,
      Profession::Leatherworker => BlockKind::Cauldron,
      Profession::Librarian => BlockKind::Lectern,
      Profession::Mason => BlockKind::Stonecutter,
      Profession::Shepherd => BlockKind::Loom,
      Profession::Toolsmith => BlockKind::SmithingTable,
      Profession::Weaponsmith => BlockKind::Grindstone,
    }
  }

  /// The profession a workstation block gives, or None when the block is
  /// no workstation (L3106 to L3120).
  pub fn for_job_site(block: BlockKind) -> Option<Profession> {
    Profession::ALL.into_iter().find(|p| p.job_site() == block)
  }

  /// The trade pool of this profession at `level`, from 1 to 5 (villager
  /// document, sections 11 and 12; R573). With the rebalance on, 12.1 and
  /// 12.2 replace the pools of the librarian and the armorer. The pool
  /// holds the entries of every biome type (`Trade::homes`); a villager
  /// draws its offers from those of its own type (`draw_offers` in
  /// `haiku_items`). The rows that are not built are listed in
  /// `catalog/trades.rs`.
  ///
  /// # Panics
  ///
  /// When `level` is outside 1 to 5 (L3122).
  pub fn trades(self, level: u8, switches: TradeSwitches) -> Vec<Trade> {
    assert!(
      (1..=TOP_LEVEL).contains(&level),
      "a level is 1 to {TOP_LEVEL}, not {level}"
    );
    let pools: [Vec<Trade>; 5] = match self {
      Profession::Armorer if switches.rebalance => rebalance::armorer(),
      Profession::Armorer => smiths::armorer(),
      Profession::Butcher => food::butcher(),
      Profession::Cartographer => crafts::cartographer(),
      Profession::Cleric => crafts::cleric(),
      Profession::Farmer => food::farmer(),
      Profession::Fisherman => food::fisherman(),
      Profession::Fletcher => crafts::fletcher(),
      Profession::Leatherworker => crafts::leatherworker(),
      Profession::Librarian if switches.rebalance => {
        rebalance::librarian()
      }
      Profession::Librarian => library::librarian(),
      Profession::Mason => library::mason(),
      Profession::Shepherd => library::shepherd(),
      Profession::Toolsmith => smiths::toolsmith(),
      Profession::Weaponsmith => smiths::weaponsmith(),
    };
    pools
      .into_iter()
      .nth(usize::from(level - 1))
      .expect("a profession has five pools")
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r430_each_profession_maps_to_its_job_site() {
    for p in Profession::ALL {
      assert_eq!(Profession::for_job_site(p.job_site()), Some(p), "{p:?}");
    }
  }

  #[test]
  fn r430_the_thirteen_job_sites_are_distinct() {
    let sites: Vec<BlockKind> =
      Profession::ALL.iter().map(|p| p.job_site()).collect();
    assert_eq!(sites.len(), 13);
    for (i, site) in sites.iter().enumerate() {
      assert!(!sites[i + 1..].contains(site), "{site:?} is shared");
    }
  }

  #[test]
  fn r431_the_top_level_is_five_and_has_trades() {
    // [L3122] Master is level 5; the Cleric's level 5 holds two rows.
    assert_eq!(TOP_LEVEL, 5);
    let switches = TradeSwitches::default();
    let pool = Profession::Cleric.trades(TOP_LEVEL, switches);
    assert_eq!(pool.len(), 2);
  }

  #[test]
  fn r431_a_plain_block_is_no_job_site() {
    assert_eq!(Profession::for_job_site(BlockKind::Chest), None);
    assert_eq!(Profession::for_job_site(BlockKind::Dirt), None);
  }
}
