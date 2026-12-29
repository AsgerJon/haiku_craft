//! Trade pools of the villager professions, by career level (villager
//! document of 26 December 2026, sections 11 and 12; R431, R573).
//!
//! One file per group of professions, `rebalance.rs` for the two tables of
//! the trade rebalance, `books.rs` for the standard book pool, and
//! `rows.rs` for the builders of a row. A row whose item is not in the
//! catalog has no entry, and nothing stands in for it. Those rows are the
//! bucket of cod, the enchanted fishing rod, the maps that point to a
//! place, the compass, the item frame, the crossbow in both forms, the
//! leather horse armour, the book and quill, the clock and the painting.
//! Each file names its own.
//!
//! Villagers draw from these pools in `draw_offers` (`haiku_items`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

pub(crate) mod books;
pub(crate) mod crafts;
pub(crate) mod food;
pub(crate) mod library;
pub(crate) mod rebalance;
pub(crate) mod rows;
pub(crate) mod smiths;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use crate::{
    ArmorMaterial, ArmorPiece, Content, Enchantment, ItemKind,
    PriceMultiplier, Profession, Trade, TradeGoods, TradeSwitches,
    VillagerType, TOP_LEVEL,
  };

  /// The switches with the rebalance `rebalance` and full books.
  fn switches(rebalance: bool) -> TradeSwitches {
    TradeSwitches {
      rebalance,
      reduced_master_books: false,
    }
  }

  /// The pool sizes of `profession` by level.
  fn sizes(profession: Profession, rebalance: bool) -> [usize; 5] {
    [1, 2, 3, 4, 5]
      .map(|level| profession.trades(level, switches(rebalance)).len())
  }

  /// The rows of the pool of `profession` at `level` that a villager of
  /// `home` has, with the rebalance on.
  fn rows_of(
    profession: Profession,
    level: u8,
    home: VillagerType,
  ) -> Vec<Trade> {
    let mut pool = profession.trades(level, switches(true));
    pool.retain(|trade| trade.homes.contains(&home));
    pool
  }

  #[test]
  fn r431_every_trade_has_a_payment_and_a_result() {
    // Every item of every row is in the catalog, each count fits a stack,
    // and only a book rolls its whole price (10.2).
    let c = Content::get();
    for rebalance in [false, true] {
      for profession in Profession::ALL {
        for level in 1..=TOP_LEVEL {
          for trade in profession.trades(level, switches(rebalance)) {
            let who = format!("{profession:?} level {level} {trade:?}");
            let (wanted, price) = trade.wants;
            assert_eq!(price == 0, trade.gives.rolls_price(), "{who}");
            for (kind, count) in
              [(wanted, price.max(1)), trade.gives.item()]
                .into_iter()
                .chain(trade.also)
            {
              let most = c.items.def(c.items.id(kind)).max_stack;
              assert!((1..=most).contains(&count), "{who}");
            }
            assert!(trade.max_uses >= 1, "{who} has no uses");
            assert!(trade.xp >= 1, "{who} gives no experience");
            assert!(!trade.homes.is_empty(), "{who} is for nobody");
          }
        }
      }
    }
  }

  #[test]
  fn r431_the_first_level_of_each_profession_offers_trades() {
    for profession in Profession::ALL {
      for home in VillagerType::ALL {
        assert!(!rows_of(profession, 1, home).is_empty(), "{profession:?}");
      }
    }
  }

  #[test]
  fn r431_the_pool_sizes_match_the_built_rows() {
    // Villager document 11: the rows of each table by level, less the rows
    // whose items the catalog lacks (named at the top of each file). The
    // numbers of R431 changed with the tables of R573.
    let rows = [
      (Profession::Armorer, [5, 4, 5, 2, 2]),
      (Profession::Butcher, [4, 3, 2, 1, 1]),
      (Profession::Cartographer, [2, 1, 0, 15, 1]),
      (Profession::Cleric, [2, 2, 2, 3, 2]),
      (Profession::Farmer, [5, 3, 2, 2, 2]),
      (Profession::Fisherman, [3, 3, 1, 1, 6]),
      (Profession::Fletcher, [3, 2, 1, 2, 2]),
      (Profession::Leatherworker, [3, 3, 2, 1, 2]),
      (Profession::Librarian, [3, 3, 3, 1, 2]),
      (Profession::Mason, [2, 2, 7, 33, 2]),
      (Profession::Shepherd, [5, 37, 21, 22, 0]),
      (Profession::Toolsmith, [5, 2, 5, 3, 1]),
      (Profession::Weaponsmith, [3, 2, 1, 2, 1]),
    ];
    for (profession, want) in rows {
      assert_eq!(sizes(profession, false), want, "{profession:?}");
    }
  }

  #[test]
  fn r652_the_master_cartographer_sells_the_globe_pattern() {
    // Villager document 11.3, level 5: 8 emeralds, 12 uses, 30 experience.
    let rows = rows_of(Profession::Cartographer, 5, VillagerType::Plains);
    let globe = ItemKind::BannerPattern(crate::PatternItem::Globe);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].gives, TradeGoods::Plain(globe, 1));
    assert_eq!(rows[0].wants, (ItemKind::Emerald, 8));
    assert_eq!((rows[0].max_uses, rows[0].xp), (12, 30));
  }

  #[test]
  fn r573_the_rebalance_changes_the_librarian_and_the_armorer_only() {
    // Villager document 11, the note before 11.1, and 12.1 and 12.2.
    for profession in Profession::ALL {
      let same = (1..=TOP_LEVEL).all(|level| {
        profession.trades(level, switches(false))
          == profession.trades(level, switches(true))
      });
      let changes =
        matches!(profession, Profession::Librarian | Profession::Armorer);
      assert_eq!(same, !changes, "{profession:?}");
    }
    assert_eq!(sizes(Profession::Librarian, true), [3, 3, 3, 0, 3]);
    assert_eq!(sizes(Profession::Armorer, true), [2, 8, 3, 26, 16]);
  }

  #[test]
  fn r573_the_reduced_switch_changes_no_pool() {
    // The switch picks the level of the special book, not the entries.
    let reduced = TradeSwitches {
      rebalance: true,
      reduced_master_books: true,
    };
    for profession in Profession::ALL {
      for level in 1..=TOP_LEVEL {
        assert_eq!(
          profession.trades(level, reduced),
          profession.trades(level, switches(true))
        );
      }
    }
  }

  #[test]
  fn r573_the_rebalanced_armorer_has_the_rows_of_each_type() {
    // Villager document 12.2: the number of rows by level that each type
    // may draw from.
    let rows = [
      (VillagerType::Desert, [2, 4, 3, 4, 3]),
      (VillagerType::Jungle, [1, 4, 3, 4, 3]),
      (VillagerType::Plains, [2, 4, 3, 4, 3]),
      (VillagerType::Savanna, [2, 4, 3, 4, 3]),
      (VillagerType::Snow, [2, 4, 3, 2, 3]),
      (VillagerType::Swamp, [1, 4, 3, 4, 3]),
      (VillagerType::Taiga, [2, 4, 3, 4, 3]),
    ];
    for (home, want) in rows {
      let got = [1, 2, 3, 4, 5]
        .map(|level| rows_of(Profession::Armorer, level, home).len());
      assert_eq!(got, want, "{home:?}");
    }
  }

  #[test]
  fn r573_single_rows_of_the_rebalanced_armorer_match_the_tables() {
    let armour = ItemKind::Armor;
    // Savanna Expert: cursed iron leggings for 5 emeralds.
    let savanna = rows_of(Profession::Armorer, 4, VillagerType::Savanna);
    let leggings = armour(ArmorPiece::Leggings, ArmorMaterial::Iron);
    let cursed =
      TradeGoods::Enchanted(leggings, Enchantment::CurseOfBinding, 1);
    let row = savanna.iter().find(|row| row.gives == cursed);
    let row = row.expect("the savanna sells cursed leggings");
    assert_eq!(row.wants, (ItemKind::Emerald, 5));
    assert_eq!((row.max_uses, row.xp), (3, 15));
    assert_eq!(row.multiplier, PriceMultiplier::Ordinary);
    // Taiga Expert: 2 emeralds and a chestplate for a helmet.
    let taiga = rows_of(Profession::Armorer, 4, VillagerType::Taiga);
    let chestplate = armour(ArmorPiece::Chestplate, ArmorMaterial::Diamond);
    let helmet = armour(ArmorPiece::Helmet, ArmorMaterial::Diamond);
    let row = taiga.iter().find(|row| row.also == Some((chestplate, 1)));
    let row = row.expect("the taiga takes a chestplate");
    assert_eq!(row.wants, (ItemKind::Emerald, 2));
    assert_eq!(row.gives, TradeGoods::Plain(helmet, 1));
    // Taiga Master: 1 block of diamond for 42 emeralds, 12 uses.
    let taiga = rows_of(Profession::Armorer, 5, VillagerType::Taiga);
    let sale = TradeGoods::Plain(ItemKind::Emerald, 42);
    let row = taiga.iter().find(|row| row.gives == sale);
    let row = row.expect("the taiga buys a block of diamond");
    assert_eq!((row.wants.1, row.max_uses, row.xp), (1, 12, 30));
    // Swamp Master: chainmail boots with Depth Strider for 8 emeralds.
    let swamp = rows_of(Profession::Armorer, 5, VillagerType::Swamp);
    let boots = armour(ArmorPiece::Boots, ArmorMaterial::Chainmail);
    let goods = TradeGoods::Enchanted(boots, Enchantment::DepthStrider, 1);
    let row = swamp.iter().find(|row| row.gives == goods);
    let row = row.expect("the swamp sells chainmail boots");
    assert_eq!((row.wants, row.also), ((ItemKind::Emerald, 8), None));
  }

  #[test]
  fn r573_every_fixed_enchantment_fits_its_item() {
    for level in 1..=TOP_LEVEL {
      for trade in Profession::Armorer.trades(level, switches(true)) {
        if let TradeGoods::Enchanted(kind, enchantment, at) = trade.gives {
          assert!(enchantment.applies_to(kind), "{trade:?}");
          assert!(at <= enchantment.max_level(), "{trade:?}");
        }
      }
    }
  }

  #[test]
  fn r573_the_cartographer_banners_follow_the_biome_type() {
    // Villager document 11.3: 5, 3, 4, 4, 5, 3 and 4 banners.
    let counts = VillagerType::ALL
      .map(|home| rows_of(Profession::Cartographer, 4, home).len());
    assert_eq!(counts, [5, 3, 4, 4, 5, 3, 4]);
  }

  #[test]
  fn r573_the_fisherman_buys_one_boat_wood_for_each_type() {
    // Villager document 11.6: one pufferfish row and one boat row.
    for home in VillagerType::ALL {
      let rows = rows_of(Profession::Fisherman, 5, home);
      let boats = rows
        .iter()
        .filter(|row| matches!(row.wants.0, ItemKind::Boat(_)))
        .count();
      assert_eq!((rows.len(), boats), (2, 1), "{home:?}");
    }
  }

  #[test]
  #[should_panic(expected = "a level is 1 to 5, not 6")]
  fn r431_a_level_past_five_is_refused() {
    Profession::Armorer.trades(6, switches(true));
  }
}
