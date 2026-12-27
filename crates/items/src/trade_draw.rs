//! Drawing the offers of a career level (villager document, 10.1, 10.2 and
//! 12.1).
//!
//! Function-only file. The random parts of an offer are rolled here, once.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  is_dyeable, mix_dye_colors, Content, DyeColor, Enchantment, PotionBase,
  PotionType, Profession, StatusEffect, Trade, TradeGoods, TradeSwitches,
  VillagerType, STANDARD_BOOKS, TOP_LEVEL,
};
use haiku_core::{Rgb, Rng};

use crate::enchant_table::enchant_at;
use crate::{ItemStack, OfferState};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The entries drawn for each level (10.1).
pub const PICKS: usize = 2;

/// The entries drawn for a Master librarian (10.1).
pub const MASTER_LIBRARIAN_PICKS: usize = 3;

/// The highest price an offer can have, one stack of emeralds (10.2).
const PRICE_CAP: u32 = 64;

/// The lowest power E of enchanted gear (10.2).
const POWER_LOW: u32 = 5;

/// How many powers E there are, 5 to 19 (10.2).
const POWERS: u32 = 15;

/// The fixed part of the price of a book (10.2, B; 12.1, S).
const BOOK_BASE: u32 = 2;

/// What each level adds to the fixed part of the price of a book.
const BOOK_STEP: u32 = 3;

/// What each level adds to the largest random part of the price of a book.
const BOOK_SPREAD_STEP: u32 = 10;

/// The largest random part of rule B at level 0: it runs from 0 to
/// 4 + 10 x L (10.2).
const RULE_B_SPREAD: u32 = 4;

/// The same for a special book, whose random part runs from 0 to
/// 5 + 10 x L (12.1).
const SPECIAL_SPREAD: u32 = 5;

/// The stew effects with their durations in ticks (10.2, Suspicious stew).
/// The table has two more, which are no status effects of this game yet:
/// blindness for 6 seconds and saturation for 7 seconds. The four that
/// exist are equally likely.
const STEWS: [(StatusEffect, u32); 4] = [
  (StatusEffect::NightVision, 100),
  (StatusEffect::JumpBoost, 160),
  (StatusEffect::Weakness, 140),
  (StatusEffect::Poison, 280),
];

/// The dyes mixed into a leather item for sale, by a roll out of 16: one
/// dye below the first number, two below the second, three from there on,
/// so with the chances 1/16, 6/16 and 9/16 (10.2, Dyed leather; R574).
const DYE_ROLLS: (u32, u32, u32) = (1, 7, 16);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The offers a villager of `profession` and the biome type `home` gains on
/// reaching `level` (villager document, 10.1; R573).
///
/// The pool of the level loses every entry whose biome condition the
/// villager fails. Two different entries are drawn from the rest, each
/// equally likely, and three for a Master librarian. A pool with no more
/// entries than that gives them all, in table order. The random parts are
/// rolled at once. The switches are read here and nowhere else, so an
/// offer that exists never changes with them.
///
/// # Panics
///
/// When `level` is outside 1 to 5.
pub fn draw_offers(
  profession: Profession,
  level: u8,
  home: VillagerType,
  switches: TradeSwitches,
  c: &Content,
  rng: &mut Rng,
) -> Vec<OfferState> {
  let mut pool = profession.trades(level, switches);
  pool.retain(|trade| trade.homes.contains(&home));
  let master = profession == Profession::Librarian && level == TOP_LEVEL;
  let picks = if master { MASTER_LIBRARIAN_PICKS } else { PICKS };
  let chosen: Vec<Trade> = if pool.len() <= picks {
    pool
  } else {
    (0..picks)
      .map(|_| {
        let at = index_below(pool.len(), rng);
        pool.swap_remove(at)
      })
      .collect()
  };
  chosen
    .iter()
    .map(|trade| roll_offer(trade, home, switches, c, rng))
    .collect()
}

/// The offer of the pool entry `trade`, with its random parts rolled
/// (10.2).
fn roll_offer(
  trade: &Trade,
  home: VillagerType,
  switches: TradeSwitches,
  c: &Content,
  rng: &mut Rng,
) -> OfferState {
  let base = trade.wants.1;
  let (kind, count) = trade.gives.item();
  let stack = ItemStack::of(kind, count, c);
  let (price, gives) = match trade.gives {
    TradeGoods::Plain(..) if is_dyeable(kind) => {
      // R574: every leather item of the document is sold dyed.
      let color = random_dye_mix(rng);
      (base, stack.with_dyed(color, c))
    }
    TradeGoods::Plain(..) => (base, stack),
    TradeGoods::Enchanted(_, enchantment, level) => {
      (base, stack.with_enchants(vec![(enchantment, level)], c))
    }
    TradeGoods::TableEnchanted(_) => {
      let power = POWER_LOW + rng.below(POWERS);
      let enchants = enchant_at(kind, power, rng);
      let price = capped(u32::from(base) + power);
      (price, stack.with_enchants(enchants, c))
    }
    TradeGoods::StandardBook => {
      let at = index_below(STANDARD_BOOKS.len(), rng);
      rule_b_book(STANDARD_BOOKS[at], stack, c, rng)
    }
    TradeGoods::CommonBook => {
      let books = home.common_books();
      let at = index_below(books.len(), rng);
      rule_b_book(books[at], stack, c, rng)
    }
    TradeGoods::SpecialBook => {
      let (enchantment, level) =
        home.special_book(switches.reduced_master_books);
      let price = special_price(home, enchantment, level, rng);
      (price, stack.with_enchants(vec![(enchantment, level)], c))
    }
    TradeGoods::Stew => {
      let mut stew = stack;
      stew.stew_effect = Some(STEWS[index_below(STEWS.len(), rng)]);
      (base, stew)
    }
    TradeGoods::TippedArrows(_) => {
      let potions = brewable_potions();
      let at = index_below(potions.len(), rng);
      (base, stack.with_potion(potions[at], c))
    }
  };
  OfferState::new(trade, price, gives, c)
}

/// The colour of a leather item for sale (10.2, Dyed leather; R574): the
/// mix of one, two or three random dyes.
///
/// APPROX: each dye is any of the 16, all equally likely, and one colour
/// can come up twice in a mix. The document says no more than "random".
fn random_dye_mix(rng: &mut Rng) -> Rgb {
  let (one, two, rolls) = DYE_ROLLS;
  let roll = rng.below(rolls);
  let dyes = if roll < one {
    1
  } else if roll < two {
    2
  } else {
    3
  };
  let colors: Vec<Rgb> = (0..dyes)
    .map(|_| {
      DyeColor::ALL[index_below(DyeColor::ALL.len(), rng)].diffuse()
    })
    .collect();
  mix_dye_colors(&colors)
}

/// The price and the book of rule B (10.2): `book` holds `enchantment` at
/// a level from 1 to its highest, all equally likely.
fn rule_b_book(
  enchantment: Enchantment,
  book: ItemStack,
  c: &Content,
  rng: &mut Rng,
) -> (u8, ItemStack) {
  let level = random_level(enchantment, rng);
  let double = enchantment.is_treasure();
  let price = book_price(level, RULE_B_SPREAD, double, rng);
  (price, book.with_enchants(vec![(enchantment, level)], c))
}

/// The price S of the special book of `home` (12.1). Silk Touch of the
/// snow and Mending of the swamp follow rule B, where Mending costs double
/// as a treasure enchantment. The other five have the wider random part.
fn special_price(
  home: VillagerType,
  enchantment: Enchantment,
  level: u8,
  rng: &mut Rng,
) -> u8 {
  let by_rule_b = matches!(home, VillagerType::Snow | VillagerType::Swamp);
  let spread = if by_rule_b {
    RULE_B_SPREAD
  } else {
    SPECIAL_SPREAD
  };
  book_price(level, spread, enchantment.is_treasure(), rng)
}

/// The price of a book of `level`: 2 + 3 x L + r, where r is a whole number
/// from 0 to `spread` + 10 x L, all equally likely. It is doubled for a
/// treasure enchantment, then capped at 64 (10.2, 12.1).
fn book_price(level: u8, spread: u32, double: bool, rng: &mut Rng) -> u8 {
  let level = u32::from(level);
  let most = spread + BOOK_SPREAD_STEP * level;
  let price = BOOK_BASE + BOOK_STEP * level + rng.below(most + 1);
  capped(if double { 2 * price } else { price })
}

/// `price` held to one stack of emeralds (10.2: "The total never exceeds
/// 64").
fn capped(price: u32) -> u8 {
  u8::try_from(price.min(PRICE_CAP)).expect("the cap fits a byte")
}

/// A level of `enchantment` from 1 to its highest, all equally likely.
pub(crate) fn random_level(enchantment: Enchantment, rng: &mut Rng) -> u8 {
  let roll = rng.below(u32::from(enchantment.max_level()));
  1 + u8::try_from(roll).expect("a level fits a byte")
}

/// The effect potions a tipped arrow is drawn from (10.2): every potion
/// type with an effect that a brewing stand can make, each tier on its own.
///
/// APPROX: the document counts 43 of them. This game has 42 effect potions,
/// and Luck has no brewing recipe (L2969), so 41 are drawn from.
fn brewable_potions() -> Vec<PotionType> {
  let mut all = PotionType::all();
  all.retain(|p| p.base != PotionBase::Luck && !p.effects().is_empty());
  all
}

/// A random index of a list of `len` entries, all equally likely.
///
/// # Panics
///
/// When the list is empty.
fn index_below(len: usize, rng: &mut Rng) -> usize {
  let len = u32::try_from(len).expect("a pool is short");
  usize::try_from(rng.below(len)).expect("an index fits")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, DyeColor, ItemKind,
    PriceMultiplier,
  };
  use std::collections::BTreeSet;

  /// The switches with the rebalance and the reduced books as given.
  fn switches(rebalance: bool, reduced: bool) -> TradeSwitches {
    TradeSwitches {
      rebalance,
      reduced_master_books: reduced,
    }
  }

  /// The offers of one draw with the seed `seed`.
  fn draw(
    profession: Profession,
    level: u8,
    home: VillagerType,
    switches: TradeSwitches,
    seed: u64,
  ) -> Vec<OfferState> {
    let mut rng = Rng::new(seed);
    draw_offers(profession, level, home, switches, Content::get(), &mut rng)
  }

  /// The kind of the item an offer gives.
  fn kind_of(offer: &OfferState) -> ItemKind {
    offer.gives().def(Content::get()).kind
  }

  /// The single enchantment of the book that `offer` gives, if it gives
  /// one, with its level and its price in emeralds.
  fn book_of(offer: &OfferState) -> Option<(Enchantment, u8, u8)> {
    if kind_of(offer) != ItemKind::EnchantedBook {
      return None;
    }
    let c = Content::get();
    let held = &offer.gives().enchants;
    assert_eq!(held.len(), 1, "a book has one enchantment");
    assert_eq!(offer.wants().def(c).kind, ItemKind::Emerald);
    let second = offer.also().expect("a book is paid with a book");
    assert_eq!(*second, ItemStack::of(ItemKind::Book, 1, c));
    assert_eq!(offer.multiplier(), PriceMultiplier::Equipment);
    Some((held[0].0, held[0].1, offer.wants().count))
  }

  /// The candle of `dye`.
  fn candle(dye: DyeColor) -> ItemKind {
    ItemKind::Block(BlockKind::DyedCandle(dye))
  }

  /// The special book of a Master librarian of `home`, after checking that
  /// the two candles stand beside it (tests 21, 22 and 25).
  fn master_book(
    home: VillagerType,
    reduced: bool,
    seed: u64,
  ) -> (Enchantment, u8, u8) {
    let offers = draw(
      Profession::Librarian,
      5,
      home,
      switches(true, reduced),
      seed,
    );
    assert_eq!(offers.len(), 3, "all three entries are taken");
    assert_eq!(kind_of(&offers[0]), candle(DyeColor::Yellow));
    assert_eq!(kind_of(&offers[1]), candle(DyeColor::Red));
    book_of(&offers[2]).expect("the special book is certain")
  }

  /// The lowest and the highest price of `count` special books of `home`,
  /// each of which must be `enchantment` at `level`.
  fn price_span(
    home: VillagerType,
    reduced: bool,
    enchantment: Enchantment,
    level: u8,
    count: u64,
  ) -> (u8, u8) {
    let (mut low, mut high) = (u8::MAX, 0_u8);
    for seed in 0..count {
      let (got, at, price) = master_book(home, reduced, seed);
      assert_eq!((got, at), (enchantment, level), "seed {seed}");
      low = low.min(price);
      high = high.max(price);
    }
    (low, high)
  }

  #[test]
  fn r573_test_21_a_jungle_master_sells_unbreaking_three() {
    // Every price from 11 to 46 has a chance of 1 in 36, so 2,000 draws
    // reach both ends.
    let span = price_span(
      VillagerType::Jungle,
      false,
      Enchantment::Unbreaking,
      3,
      2_000,
    );
    assert_eq!(span, (11, 46));
  }

  #[test]
  fn r573_test_22_reduced_books_make_it_unbreaking_two() {
    let span = price_span(
      VillagerType::Jungle,
      true,
      Enchantment::Unbreaking,
      2,
      2_000,
    );
    assert_eq!(span, (8, 33));
  }

  #[test]
  fn r573_test_25_a_swamp_master_sells_mending_at_the_double_price() {
    for reduced in [false, true] {
      let span = price_span(
        VillagerType::Swamp,
        reduced,
        Enchantment::Mending,
        1,
        1_000,
      );
      assert_eq!(span, (10, 38));
    }
  }

  #[test]
  fn r573_test_26_a_desert_master_asks_64_in_one_case_of_six() {
    // S = 17 + r with r from 0 to 55, capped at 64: 9 of the 56 values
    // reach the cap, which is 16 percent.
    let count = 5_600_u64;
    let mut at_cap = 0_u32;
    let mut low = u8::MAX;
    for seed in 0..count {
      let (enchantment, level, price) =
        master_book(VillagerType::Desert, false, seed);
      assert_eq!((enchantment, level), (Enchantment::Efficiency, 5));
      assert!(price <= 64);
      low = low.min(price);
      at_cap += u32::from(price == 64);
    }
    assert_eq!(low, 17);
    // 900 are expected, with a standard deviation of 27.5.
    assert!((760..=1040).contains(&at_cap), "{at_cap} of {count}");
  }

  #[test]
  fn r573_the_special_prices_are_those_of_the_table() {
    // Villager document 12.1, Special books, both price columns.
    let e = Enchantment::Fortune;
    let taiga = |reduced, level| {
      price_span(VillagerType::Taiga, reduced, e, level, 2_000)
    };
    assert_eq!(taiga(false, 3), (11, 46));
    assert_eq!(taiga(true, 2), (8, 33));
    let e = Enchantment::Protection;
    let plains = |reduced, level| {
      price_span(VillagerType::Plains, reduced, e, level, 2_000)
    };
    assert_eq!(plains(false, 4), (14, 59));
    assert_eq!(plains(true, 3), (11, 46));
    let e = Enchantment::Sharpness;
    let savanna = |reduced, level| {
      price_span(VillagerType::Savanna, reduced, e, level, 2_000)
    };
    assert_eq!(savanna(false, 5), (17, 64));
    assert_eq!(savanna(true, 3), (11, 46));
    let e = Enchantment::SilkTouch;
    let snow =
      |reduced| price_span(VillagerType::Snow, reduced, e, 1, 1_000);
    assert_eq!(snow(false), (5, 19));
    assert_eq!(snow(true), (5, 19));
  }

  #[test]
  fn r573_test_27_two_in_three_plains_novices_sell_a_common_book() {
    let mut books = 0_u32;
    for seed in 0..3_000 {
      let offers = draw(
        Profession::Librarian,
        1,
        VillagerType::Plains,
        switches(true, seed & 1 == 0),
        seed,
      );
      assert_eq!(offers.len(), 2);
      for (enchantment, ..) in offers.iter().filter_map(book_of) {
        books += 1;
        assert!(
          VillagerType::Plains.common_books().contains(&enchantment),
          "{enchantment:?} is no book of the plains"
        );
      }
    }
    // 2,000 are expected, with a standard deviation of 26.
    assert!((1_870..=2_130).contains(&books), "{books} of 3000");
  }

  #[test]
  fn r573_test_28_a_snow_expert_armorer_has_both_its_rows() {
    let c = Content::get();
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    for reduced in [false, true] {
      let offers = draw(
        Profession::Armorer,
        4,
        VillagerType::Snow,
        switches(true, reduced),
        9,
      );
      let want = [
        ItemStack::of(boots, 1, c)
          .with_enchants(vec![(Enchantment::FrostWalker, 1)], c),
        ItemStack::of(helmet, 1, c)
          .with_enchants(vec![(Enchantment::AquaAffinity, 1)], c),
      ];
      assert_eq!(offers.len(), 2);
      for ((offer, goods), price) in offers.iter().zip(&want).zip([8, 9]) {
        assert_eq!(offer.gives(), goods);
        assert_eq!(offer.wants().count, price);
      }
    }
  }

  #[test]
  fn r573_test_29_without_the_rebalance_a_master_sells_two_candles() {
    for home in VillagerType::ALL {
      for reduced in [false, true] {
        let offers = draw(
          Profession::Librarian,
          5,
          home,
          switches(false, reduced),
          4,
        );
        let kinds: Vec<ItemKind> = offers.iter().map(kind_of).collect();
        assert_eq!(
          kinds,
          [candle(DyeColor::Yellow), candle(DyeColor::Red)],
          "{home:?}"
        );
      }
    }
  }

  #[test]
  fn r573_the_standard_books_have_the_prices_of_rule_b() {
    // Villager document 10.2, Book prices that follow from rule B. With
    // 40 enchantments at up to five levels, 40,000 books cover each cell.
    let mut spans = [[(u8::MAX, 0_u8); 2]; 5];
    let mut seen = Vec::new();
    for seed in 0..40_000 {
      let offers = draw(
        Profession::Librarian,
        4,
        VillagerType::Plains,
        switches(false, false),
        seed,
      );
      for (enchantment, level, price) in offers.iter().filter_map(book_of) {
        let double = usize::from(enchantment.is_treasure());
        let (low, high) = &mut spans[usize::from(level) - 1][double];
        *low = price.min(*low);
        *high = price.max(*high);
        if !seen.contains(&enchantment) {
          seen.push(enchantment);
        }
      }
    }
    assert_eq!(seen.len(), STANDARD_BOOKS.len(), "every book is sold");
    let ordinary = [(5, 19), (8, 32), (11, 45), (14, 58), (17, 64)];
    for (level, want) in ordinary.into_iter().enumerate() {
      assert_eq!(spans[level][0], want, "ordinary level {}", level + 1);
    }
    assert_eq!(spans[0][1], (10, 38), "treasure level 1");
    assert_eq!(spans[1][1], (16, 64), "treasure level 2");
    assert_eq!(spans[2][1], (u8::MAX, 0), "no treasure of level 3");
  }

  #[test]
  fn r573_enchanted_gear_adds_its_power_to_the_price() {
    // Villager document 11.1: a Master armorer asks 8 + E and 16 + E, with
    // E from 5 to 19.
    let armour = |piece| ItemKind::Armor(piece, ArmorMaterial::Diamond);
    let (mut low, mut high) = (u8::MAX, 0_u8);
    for seed in 0..600 {
      let offers = draw(
        Profession::Armorer,
        5,
        VillagerType::Plains,
        switches(false, false),
        seed,
      );
      assert_eq!(offers.len(), 2, "both entries are taken");
      for (offer, (piece, base)) in offers
        .iter()
        .zip([(ArmorPiece::Helmet, 8), (ArmorPiece::Chestplate, 16)])
      {
        assert_eq!(kind_of(offer), armour(piece));
        assert!(!offer.gives().enchants.is_empty(), "seed {seed}");
        let power = offer.wants().count - base;
        low = low.min(power);
        high = high.max(power);
      }
    }
    assert_eq!((low, high), (5, 19));
  }

  #[test]
  fn r573_stews_and_tipped_arrows_carry_a_rolled_effect() {
    let mut stews = Vec::new();
    let mut arrows = BTreeSet::new();
    for seed in 0..2_000 {
      let farmer = draw(
        Profession::Farmer,
        4,
        VillagerType::Plains,
        TradeSwitches::default(),
        seed,
      );
      let (effect, ticks) =
        farmer[1].gives().stew_effect.expect("a stew with an effect");
      if !stews.contains(&(effect, ticks)) {
        stews.push((effect, ticks));
      }
      let fletcher = draw(
        Profession::Fletcher,
        5,
        VillagerType::Plains,
        TradeSwitches::default(),
        seed,
      );
      let arrow = fletcher[1].gives();
      assert_eq!(kind_of(&fletcher[1]), ItemKind::TippedArrow);
      assert_eq!(arrow.count, 5);
      assert!(!arrow.potion_effects().is_empty());
      arrows.insert(arrow.potion.expect("a potion type").code());
    }
    assert_eq!(stews.len(), STEWS.len(), "each stew effect comes up");
    assert!(stews.contains(&(StatusEffect::Poison, 280)), "14 seconds");
    assert_eq!(brewable_potions().len(), 41, "42 effect types less Luck");
    assert_eq!(arrows.len(), 41, "each brewable potion comes up");
  }

  #[test]
  fn r573_a_draw_keeps_to_the_biome_type_and_has_no_repeats() {
    for profession in Profession::ALL {
      for home in VillagerType::ALL {
        for level in 1..=TOP_LEVEL {
          let mut pool = profession.trades(level, switches(true, false));
          pool.retain(|trade| trade.homes.contains(&home));
          for seed in 0..12 {
            let offers =
              draw(profession, level, home, switches(true, false), seed);
            let who = format!("{profession:?} {home:?} level {level}");
            let most = if (profession, level) == (Profession::Librarian, 5) {
              3
            } else {
              2
            };
            assert_eq!(offers.len(), pool.len().min(most), "{who}");
            for (i, offer) in offers.iter().enumerate() {
              assert!(!offers[..i].contains(offer), "{who} repeats");
              assert_eq!((offer.uses(), offer.demand()), (0, 0));
            }
          }
        }
      }
    }
  }

  #[test]
  fn r573_a_jungle_novice_armorer_has_one_offer() {
    // Villager document 12.2: "A jungle or swamp Novice therefore has one
    // offer, not two."
    for (home, count) in [
      (VillagerType::Jungle, 1),
      (VillagerType::Swamp, 1),
      (VillagerType::Taiga, 2),
    ] {
      let offers =
        draw(Profession::Armorer, 1, home, TradeSwitches::default(), 1);
      assert_eq!(offers.len(), count, "{home:?}");
    }
  }

  #[test]
  fn r574_every_leather_item_for_sale_is_dyed() {
    // Villager document 11.8: "All leather items are dyed as in 10.2."
    let mut dyed = 0;
    for level in 1..=TOP_LEVEL {
      for seed in 0..40 {
        let offers = draw(
          Profession::Leatherworker,
          level,
          VillagerType::Plains,
          TradeSwitches::default(),
          seed,
        );
        for offer in &offers {
          let leather = matches!(
            kind_of(offer),
            ItemKind::Armor(_, ArmorMaterial::Leather)
          );
          assert_eq!(offer.gives().dyed.is_some(), leather, "{offer:?}");
          dyed += u32::from(leather);
        }
      }
    }
    assert!(dyed > 100, "{dyed} leather items came up");
  }

  #[test]
  fn r574_a_leather_mix_has_one_dye_in_16_and_three_in_nine() {
    // Villager document 10.2, Dyed leather: 1, 2 or 3 dyes with the
    // chances 1/16, 6/16 and 9/16. A mix has a pure dye colour when it
    // has one dye, or one dye two or three times: 1/16 + 6/16 x 1/16 +
    // 9/16 x 1/256 = 361/4096. Of 16,384 mixes 1,444 are expected, with a
    // standard deviation of 36. (No mix of different dyes gives the
    // colour of a single one.)
    let pure: Vec<Rgb> =
      DyeColor::ALL.into_iter().map(DyeColor::diffuse).collect();
    let mut rng = Rng::new(574);
    let mut hits = 0_u32;
    let mut seen = BTreeSet::new();
    for _ in 0..16_384 {
      let color = random_dye_mix(&mut rng);
      hits += u32::from(pure.contains(&color));
      seen.insert(color.to_u32());
    }
    assert!((1_230..=1_600).contains(&hits), "{hits} pure colours");
    assert!(seen.len() > 400, "{} colours", seen.len());
  }

  #[test]
  fn r574_a_colour_of_a_leather_offer_never_changes() {
    // Villager document 10.1: "Random parts of an offer (10.2) are rolled
    // now and never again." The same seed gives the same colours, and
    // other seeds give other ones.
    let home = VillagerType::Plains;
    let deal = |seed| {
      let switches = TradeSwitches::default();
      draw(Profession::Leatherworker, 1, home, switches, seed)
    };
    assert_eq!(deal(3), deal(3));
    let colors = |seed: u64| -> Vec<Option<Rgb>> {
      deal(seed).iter().map(|offer| offer.gives().dyed).collect()
    };
    let first = colors(0);
    assert!((1..60).any(|seed| colors(seed) != first), "one colour only");
  }
}
