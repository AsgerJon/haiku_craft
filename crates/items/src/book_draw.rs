//! BookDraw: the extra enchanted book of five kinds of chest under the
//! trade rebalance (villager document, 12.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, Enchantment, ItemKind};
use haiku_core::Rng;

use crate::trade_draw::random_level;
use crate::ItemStack;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One chance at an enchanted book of one enchantment (villager document,
/// 12.3; R573).
///
/// A loot table cannot see the settings of the world, and its entries hold
/// plain items. So the five chances are a second set of draws, which the
/// caller makes beside the ordinary table while the rebalance is on.
///
/// In the Desert Pyramid and the Ancient City the book shares one draw with
/// the armour trim template. That template is no item of this game, so its
/// share gives nothing here and the book can be drawn on its own. When the
/// template comes, one draw must hold both.
///
/// The document also lowers the ordinary random book of the Desert Pyramid
/// from weight 20 of 247 to 10 of 237. That book has no entry in
/// `DESERT_PYRAMID_CHEST` (a gap, R353), so there is no weight to lower. A
/// later unit that adds the entry has to give it both weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BookDraw {
  /// The enchantment of the book.
  pub enchantment: Enchantment,
  /// The chance is `wins` in `of`.
  pub wins: u32,
  /// The number of equally likely outcomes.
  pub of: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl BookDraw {
  /// The Abandoned Mineshaft chest: Efficiency, 1 in 5.
  pub const MINESHAFT: BookDraw =
    BookDraw::new(Enchantment::Efficiency, 1, 5);

  /// The Desert Pyramid chest: Unbreaking, 2 in 7.
  pub const DESERT_PYRAMID: BookDraw =
    BookDraw::new(Enchantment::Unbreaking, 2, 7);

  /// The Jungle Temple chest: Unbreaking, 1 in 2.
  pub const JUNGLE_TEMPLE: BookDraw =
    BookDraw::new(Enchantment::Unbreaking, 1, 2);

  /// The Pillager Outpost chest: Quick Charge, 2 in 3.
  pub const PILLAGER_OUTPOST: BookDraw =
    BookDraw::new(Enchantment::QuickCharge, 2, 3);

  /// The Ancient City chest: Mending, 1 in 20.
  pub const ANCIENT_CITY: BookDraw =
    BookDraw::new(Enchantment::Mending, 1, 20);

  /// A chance of `wins` in `of` at a book of `enchantment`.
  const fn new(enchantment: Enchantment, wins: u32, of: u32) -> BookDraw {
    BookDraw {
      enchantment,
      wins,
      of,
    }
  }

  /// The book of one chest, or `None`. Its level is from 1 to the highest,
  /// all equally likely (12.3).
  pub fn roll(&self, rng: &mut Rng, c: &Content) -> Option<ItemStack> {
    if rng.below(self.of) >= self.wins {
      return None;
    }
    let level = random_level(self.enchantment, rng);
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c);
    Some(book.with_enchants(vec![(self.enchantment, level)], c))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r573_the_five_chests_have_the_chances_of_the_table() {
    // Villager document 12.3. Over 42,000 chests the largest standard
    // deviation is 102, for a chance of 1 in 2.
    let c = Content::get();
    let rows = [
      (BookDraw::MINESHAFT, Enchantment::Efficiency, 8_400_i32),
      (BookDraw::DESERT_PYRAMID, Enchantment::Unbreaking, 12_000),
      (BookDraw::JUNGLE_TEMPLE, Enchantment::Unbreaking, 21_000),
      (BookDraw::PILLAGER_OUTPOST, Enchantment::QuickCharge, 28_000),
      (BookDraw::ANCIENT_CITY, Enchantment::Mending, 2_100),
    ];
    let mut rng = Rng::new(573);
    for (draw, enchantment, expected) in rows {
      let mut books = 0_i32;
      let mut levels = Vec::new();
      for _ in 0..42_000 {
        if let Some(book) = draw.roll(&mut rng, c) {
          books += 1;
          assert_eq!(book.enchants.len(), 1);
          let (held, level) = book.enchants[0];
          assert_eq!(held, enchantment);
          if !levels.contains(&level) {
            levels.push(level);
          }
        }
      }
      assert!((books - expected).abs() < 520, "{enchantment:?}: {books}");
      let highest = usize::from(enchantment.max_level());
      assert_eq!(levels.len(), highest, "every level comes up");
    }
  }
}
