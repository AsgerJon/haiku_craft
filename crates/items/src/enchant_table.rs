//! Enchant table: the pure rules of the enchanting table (Spec 7.9).
//!
//! The shelf ring, the three offers, the level modifier, the weighted
//! pick of enchantments, and the purchase check. Each function takes
//! the world's answers as arguments, so this module has no world
//! dependency. The offer is built by `plan_offer`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  enchantability, BlockKind, Enchantment, ItemKind, StateFlags,
};
use haiku_core::{mix64, BlockPos, Rng};

use crate::OfferPlan;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Most bookshelves that count toward a table (L3073, L3077).
pub const MAX_SHELF_POWER: u8 = 15;

/// Offer slots on the table, shown as 1, 2, and 3 (L3077).
pub const OFFER_SLOTS: usize = 3;

/// Cells in the shelf ring: 16 on each of two layers (L3073).
const RING_CELLS: usize = 32;

/// Horizontal distance of the shelf ring from the table (L3073).
const RING_REACH: i32 = 2;

/// Heights of the shelf ring, the table's and one above (L3073).
const RING_HEIGHTS: [i32; 2] = [0, 1];

/// Lowest roll of R1 (L3077).
const R1_LOW: u32 = 1;

/// Highest roll of R1 (L3077).
const R1_HIGH: u32 = 8;

/// Outcomes of the continue roll, 0 to 49 (L3089).
const CONTINUE_ODDS: u32 = 50;

/// Scale of the random factor on the level (L3087).
const BONUS_SCALE: f64 = 0.15;

/// Salt of the offer stream, the ASCII bytes of "enchant" (APPROX: the
/// spec names no salt; any fixed value keeps offers apart from other
/// streams of the same seed).
const ENCHANT_SALT: u64 = 0x656E_6368_616E_7400;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The 32 cells of the shelf ring around a table (Spec 7.9.1, L3073).
///
/// The ring is two blocks from the table in each horizontal direction,
/// so the larger of |dx| and |dz| is 2, at the table's height and one
/// block above (dy 0 and 1).
pub fn ring_cells(table: BlockPos) -> Vec<BlockPos> {
  let mut cells = Vec::with_capacity(RING_CELLS);
  for dy in RING_HEIGHTS {
    for dz in -RING_REACH..=RING_REACH {
      for dx in -RING_REACH..=RING_REACH {
        if dx.abs().max(dz.abs()) == RING_REACH {
          cells.push(table.add(dx, dy, dz));
        }
      }
    }
  }
  cells
}

/// The cell between a ring shelf and the table (Spec 7.9.1, L3073).
///
/// The offset of the shelf from the table, with dx and dz halved by
/// integer division (truncating toward zero), at the shelf's height.
/// A shelf on an axis gets the cell next to the table between them. Off
/// the axes the halved offset is the diagonal cell (APPROX: the spec
/// does not say what "between" means there).
pub fn middle_cell(table: BlockPos, shelf: BlockPos) -> BlockPos {
  let dx = shelf.x - table.x;
  let dy = shelf.y - table.y;
  let dz = shelf.z - table.z;
  table.add(dx / 2, dy, dz / 2)
}

/// Whether a block counts as a shelf of the table (Spec 7.9.1, L3073).
///
/// Only the plain Bookshelf counts. The Chiseled Bookshelf does not.
pub fn counts_as_shelf(kind: BlockKind) -> bool {
  kind == BlockKind::Bookshelf
}

/// Whether a middle cell is empty or replaceable (Spec 7.9.1, L3073).
///
/// Uses the same flags the world uses to place a block over a cell
/// (`StateFlags::AIR` and `StateFlags::REPLACEABLE`).
pub fn is_clear_middle(flags: StateFlags) -> bool {
  flags.intersects(StateFlags::AIR.union(StateFlags::REPLACEABLE))
}

/// The bookshelf power of a table (Spec 7.9.1, L3073).
///
/// Counts the ring cells for which `is_shelf` holds and whose middle
/// cell (see `middle_cell`) passes `is_clear`, and caps the count at
/// 15 (`MAX_SHELF_POWER`). The world supplies both answers.
pub fn shelf_power<S, C>(table: BlockPos, is_shelf: S, is_clear: C) -> u8
where
  S: Fn(BlockPos) -> bool,
  C: Fn(BlockPos) -> bool,
{
  let counted = ring_cells(table)
    .into_iter()
    .filter(|&shelf| is_shelf(shelf) && is_clear(middle_cell(table, shelf)))
    .count();
  let capped = counted.min(usize::from(MAX_SHELF_POWER));
  u8::try_from(capped).expect("the count is capped at 15")
}

/// The three offer levels of a table (Spec 7.9.2, L3077 and L3078).
///
/// `b` is the bookshelf count, `r1` the roll from 1 to 8, and `r2` the
/// roll from 0 to `b`. The base is `r1 + b / 2 + r2`. Offer 1 is
/// `max(base / 3, 1)`, offer 2 is `base * 2 / 3 + 1`, and offer 3 is
/// `max(base, 2 * b)`, all in integer division. An offer below its slot
/// number is `None` (blank).
///
/// # Panics
///
/// When `b` is above 15, `r1` is outside 1 to 8, or `r2` is above `b`.
pub fn offer_levels(b: u8, r1: u32, r2: u32) -> [Option<u32>; OFFER_SLOTS] {
  assert!(
    b <= MAX_SHELF_POWER,
    "at most {MAX_SHELF_POWER} shelves, not {b}"
  );
  assert!(
    (R1_LOW..=R1_HIGH).contains(&r1),
    "R1 is {R1_LOW} to {R1_HIGH}, not {r1}"
  );
  assert!(r2 <= u32::from(b), "R2 is 0 to {b}, not {r2}");
  let shelves = u32::from(b);
  let base = r1 + shelves / 2 + r2;
  [
    blank_below(1, (base / 3).max(1)),
    blank_below(2, base * 2 / 3 + 1),
    blank_below(3, base.max(2 * shelves)),
  ]
}

/// The level of an offer, or `None` when it is below its slot (L3078).
fn blank_below(slot: u32, level: u32) -> Option<u32> {
  if level < slot {
    None
  } else {
    Some(level)
  }
}

/// The level after the enchantability and the random factor (Spec
/// 7.9.3, L3087).
///
/// The offered level `level` becomes `L + 1 + random(0 to E / 4) +
/// random(0 to E / 4)` with integer division of `E`, the enchantability
/// (`enchantability`). Then the random factor is applied (`apply_bonus`).
/// Draws come from `rng` in that order.
///
/// # Panics
///
/// When `level` is 0.
pub fn modified_level(level: u32, enchantability: u8, rng: &mut Rng) -> u32 {
  assert!(level >= 1, "an offer level is at least 1, not {level}");
  let quarter = u32::from(enchantability) / 4;
  let boost = 1 + rng.below(quarter + 1) + rng.below(quarter + 1);
  let boosted = level + boost;
  let f1 = rng.next_f64();
  let f2 = rng.next_f64();
  apply_bonus(boosted, f1, f2)
}

/// The boosted level scaled by `bonus = (f1 + f2 - 1) * 0.15` (Spec
/// 7.9.3, L3087).
///
/// Rounds half away from zero (APPROX: the spec says "round" and names
/// no tie rule), and is at least 1.
fn apply_bonus(boosted: u32, f1: f64, f2: f64) -> u32 {
  let bonus = (f1 + f2 - 1.0) * BONUS_SCALE;
  let base = f64::from(boosted);
  let value = base + base * bonus;
  (value.round() as u32).max(1)
}

/// The enchantments the table may pick at `level`, with their levels
/// (Spec 7.9.3, L3088).
///
/// These are the non-treasure enchantments whose primary set holds
/// `target` (L4795; an axe is a tool here, R591). Each
/// is taken at the highest level whose range contains `level` (L4797).
/// Enchantments with no such level are left out.
fn candidates(target: ItemKind, level: u32) -> Vec<(Enchantment, u8)> {
  Enchantment::ALL
    .into_iter()
    .filter(|e| e.offered_by_table() && e.is_primary_for(target))
    .filter_map(|e| covering_level(e, level).map(|k| (e, k)))
    .collect()
}

/// The highest level of `e` whose minimum and maximum power contain
/// `level` (Spec 7.9.3, L3088; ranges from L3001 to L3043).
fn covering_level(e: Enchantment, level: u32) -> Option<u8> {
  (1..=e.max_level())
    .rev()
    .find(|&k| e.min_cost(k) <= level && level <= e.max_cost(k))
}

/// The index of a pool entry drawn by weight (Spec 7.9.3, L3089).
///
/// # Panics
///
/// When the pool is empty.
fn pick_by_weight(rng: &mut Rng, pool: &[(Enchantment, u8)]) -> usize {
  let total: u32 = pool.iter().map(|(e, _)| u32::from(e.weight())).sum();
  let mut roll = rng.below(total);
  for (index, (e, _)) in pool.iter().enumerate() {
    let weight = u32::from(e.weight());
    if roll < weight {
      return index;
    }
    roll -= weight;
  }
  unreachable!("the roll is below the total weight")
}

/// Removes the candidates that cannot sit with `chosen` (Spec 7.9.3,
/// L3089, L4801 to L4809).
///
/// A candidate goes when it is one of the chosen enchantments, or
/// conflicts with one of them. APPROX: the spec names "the chosen
/// enchantment" (one), so checking every chosen one is the stricter
/// reading.
fn prune(pool: &mut Vec<(Enchantment, u8)>, chosen: &[(Enchantment, u8)]) {
  pool.retain(|(candidate, _)| {
    chosen.iter().all(|(held, _)| {
      *held != *candidate && !held.conflicts_with(*candidate)
    })
  });
}

/// Draws the result enchantments from `pool` (Spec 7.9.3, L3089).
///
/// The first is drawn by weight. Then, while a roll from 0 to 49 is not
/// above `level`, the conflicting candidates are removed, another is
/// drawn by weight, and `level` is halved (rounded down). APPROX: when
/// no candidate is left, the draws stop, since the spec does not say.
fn choose(
  rng: &mut Rng,
  mut pool: Vec<(Enchantment, u8)>,
  level: u32,
) -> Vec<(Enchantment, u8)> {
  let mut chosen = Vec::new();
  let first = pick_by_weight(rng, &pool);
  chosen.push(pool.remove(first));
  let mut current = level;
  while rng.below(CONTINUE_ODDS) <= current {
    prune(&mut pool, &chosen);
    if pool.is_empty() {
      break;
    }
    let next = pick_by_weight(rng, &pool);
    chosen.push(pool.remove(next));
    current /= 2;
  }
  chosen
}

/// The enchantments a table of power `power` gives `target`, whose
/// enchantability is `rating` (Spec 7.9.3): the modifier, then the picks,
/// drawn from `rng` in that order.
///
/// # Panics
///
/// When `power` is 0, or no enchantment has a level at the modified power.
fn roll_enchants(
  target: ItemKind,
  rating: u8,
  power: u32,
  rng: &mut Rng,
) -> Vec<(Enchantment, u8)> {
  let level = modified_level(power, rating, rng);
  let pool = candidates(target, level);
  assert!(
    !pool.is_empty(),
    "an enchantable item has a candidate at level {level}"
  );
  choose(rng, pool, level)
}

/// The enchantments of `item` as an enchanting table of power `power`
/// would give them, without treasure enchantments (villager document,
/// 10.2, symbol E; R573). The list is never empty.
///
/// # Panics
///
/// When `item` has no enchantability or `power` is 0.
pub fn enchant_at(
  item: ItemKind,
  power: u32,
  rng: &mut Rng,
) -> Vec<(Enchantment, u8)> {
  let rating = enchantability(item)
    .unwrap_or_else(|| panic!("{item:?} has no enchantability"));
  roll_enchants(item, rating, power, rng)
}

/// The offer in one slot, from the per-player enchantment seed (Spec
/// 7.9.2 and 7.9.3).
///
/// `seed` is the per-player enchantment seed (L3079), `slot` the offer
/// from 1 to 3, `item` the item on the table, and `b` the bookshelf
/// count. Returns `None` when the item has no enchantability (L3080) or
/// the offer is blank (L3078). One stream, seeded from `seed` and
/// `ENCHANT_SALT`, gives the rolls R1 and R2, the modifier, and the
/// picks, so the same arguments always give the same plan. A book takes
/// the Enchanted Book's candidates, and keeps one of its picks at random
/// (L3090; APPROX: the kept pick is drawn uniformly).
///
/// # Panics
///
/// When `slot` is outside 1 to 3, or `b` is above 15.
pub fn plan_offer(
  seed: u64,
  slot: u8,
  item: ItemKind,
  b: u8,
) -> Option<OfferPlan> {
  assert!(
    (1..=OFFER_SLOTS).contains(&usize::from(slot)),
    "offer slots are 1 to {OFFER_SLOTS}, not {slot}"
  );
  assert!(
    b <= MAX_SHELF_POWER,
    "at most {MAX_SHELF_POWER} shelves, not {b}"
  );
  let rating = enchantability(item)?;
  let mut rng = Rng::new(mix64(seed ^ ENCHANT_SALT));
  let r1 = R1_LOW + rng.below(R1_HIGH - R1_LOW + 1);
  let r2 = rng.below(u32::from(b) + 1);
  let offered = offer_levels(b, r1, r2)[usize::from(slot) - 1]?;
  let target = if item == ItemKind::Book {
    ItemKind::EnchantedBook
  } else {
    item
  };
  let mut result = roll_enchants(target, rating, offered, &mut rng);
  if item == ItemKind::Book && result.len() > 1 {
    let count = u32::try_from(result.len()).expect("a pool is short");
    let keep = usize::try_from(rng.below(count)).expect("an index fits");
    let kept = result.swap_remove(keep);
    result = vec![kept];
  }
  Some(OfferPlan::new(slot, offered, result))
}

/// Whether the player can pay for an offer (Spec 7.9.3, L3084 to
/// L3086).
///
/// The plan must exist, since a blank offer cannot be bought. The
/// player must have `lapis` of at least the slot number (N), at least N
/// experience levels, and at least the offered level (L3086).
pub fn can_buy(
  plan: Option<&OfferPlan>,
  player_level: u32,
  lapis: u8,
) -> bool {
  match plan {
    None => false,
    Some(plan) => {
      let cost = plan.slot();
      lapis >= cost
        && u32::from(cost) <= player_level
        && plan.offered_level() <= player_level
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{ArmorMaterial, ArmorPiece, ToolKind, ToolMaterial};
  use std::collections::HashSet;

  /// The table of the tests, away from the origin.
  const TABLE: BlockPos = BlockPos::new(10, 64, -3);

  /// Items that take enchantments, with the plain Book (L3080, L3090).
  fn enchantable_items() -> Vec<ItemKind> {
    vec![
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond),
      ItemKind::Tool(ToolKind::Hoe, ToolMaterial::Wood),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather),
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Golden),
      ItemKind::Bow,
      ItemKind::Book,
    ]
  }

  /// The planned offers of every item and slot at 15 shelves, over
  /// `seeds` seeds, skipping blank offers.
  fn all_plans(seeds: u64) -> Vec<OfferPlan> {
    let mut plans = Vec::new();
    for item in enchantable_items() {
      for slot in 1..=3 {
        for seed in 0..seeds {
          if let Some(plan) = plan_offer(seed, slot, item, 15) {
            plans.push(plan);
          }
        }
      }
    }
    plans
  }

  #[test]
  fn r332_the_ring_has_32_cells_two_blocks_out() {
    // [L3073] two blocks from the table, at its height or one above.
    let ring = ring_cells(TABLE);
    assert_eq!(ring.len(), 32, "16 cells on each of two layers");
    let distinct: HashSet<BlockPos> = ring.iter().copied().collect();
    assert_eq!(distinct.len(), 32, "no cell repeats");
    for cell in &ring {
      let dx = cell.x - TABLE.x;
      let dy = cell.y - TABLE.y;
      let dz = cell.z - TABLE.z;
      assert!(dy == 0 || dy == 1, "{cell:?} is at the table or one above");
      assert_eq!(dx.abs().max(dz.abs()), 2, "{cell:?} is two blocks out");
    }
    // The cell next to the table, and the cell two above, are not in it.
    assert!(!ring.contains(&TABLE.add(1, 0, 0)));
    assert!(!ring.contains(&TABLE.add(2, 2, 0)));
  }

  #[test]
  fn r332_the_middle_cell_is_the_halved_offset() {
    // [L3073] the cell between a shelf and the table, halving dx and dz.
    let s = TABLE.add(2, 0, 0);
    assert_eq!(middle_cell(TABLE, s), TABLE.add(1, 0, 0));
    let s = TABLE.add(-2, 1, 2);
    assert_eq!(middle_cell(TABLE, s), TABLE.add(-1, 1, 1));
    // Integer halving truncates toward zero, so -1 / 2 is 0 (APPROX).
    let s = TABLE.add(-1, 0, 2);
    assert_eq!(middle_cell(TABLE, s), TABLE.add(0, 0, 1));
    let s = TABLE.add(0, 0, -2);
    assert_eq!(middle_cell(TABLE, s), TABLE.add(0, 0, -1));
  }

  #[test]
  fn r332_only_plain_bookshelves_count_and_air_or_replaceable_middles() {
    // [L3073] only Bookshelves count, not the chiseled ones.
    assert!(counts_as_shelf(BlockKind::Bookshelf));
    assert!(!counts_as_shelf(BlockKind::ChiseledBookshelf));
    assert!(!counts_as_shelf(BlockKind::EnchantingTable));
    // [L3073] the middle cell is empty (air) or replaceable.
    assert!(is_clear_middle(StateFlags::AIR));
    assert!(is_clear_middle(StateFlags::REPLACEABLE));
    assert!(!is_clear_middle(StateFlags::FULL_CUBE));
    assert!(!is_clear_middle(StateFlags::NONE));
  }

  #[test]
  fn r332_shelf_power_is_capped_at_15() {
    // [L3073] the count is capped at 15.
    let ring = ring_cells(TABLE);
    let full = shelf_power(TABLE, |p| ring.contains(&p), |_| true);
    assert_eq!(full, 15, "32 shelves with clear middles cap at 15");
    assert_eq!(MAX_SHELF_POWER, 15, "the cap is 15 (L3073)");
    let none = shelf_power(TABLE, |_| false, |_| true);
    assert_eq!(none, 0, "a table with no shelves has power 0");
    // Below the cap the count is exact.
    let fourteen = &ring[..14];
    let exact = shelf_power(TABLE, |p| fourteen.contains(&p), |_| true);
    assert_eq!(exact, 14, "14 counted shelves give 14");
    // A shelf two high is outside the ring, so it does not count.
    let high = TABLE.add(2, 2, 0);
    assert_eq!(shelf_power(TABLE, |p| p == high, |_| true), 0);
  }

  #[test]
  fn r332_a_blocked_middle_does_not_count() {
    // [L3073] (2,0,0) and (2,0,1) both have the middle (1,0,0), so a
    // solid block there removes both from the count.
    let shelves = [
      TABLE.add(2, 0, 0),
      TABLE.add(2, 0, 1),
      TABLE.add(0, 0, 2),
      TABLE.add(-2, 0, -2),
    ];
    let blocked = TABLE.add(1, 0, 0);
    let power =
      shelf_power(TABLE, |p| shelves.contains(&p), |p| p != blocked);
    assert_eq!(power, 2, "two of the four shelves have a clear middle");
  }

  #[test]
  fn r332_with_no_shelves_the_first_offer_is_never_blank() {
    // [L3078] with b = 0 the base is R1 and R2 is 0. Offer 1 is at
    // least 1, so it is never blank; offers 2 and 3 are blank for small
    // rolls.
    assert_eq!(offer_levels(0, 1, 0), [Some(1), None, None]);
    assert_eq!(offer_levels(0, 2, 0), [Some(1), Some(2), None]);
    assert_eq!(offer_levels(0, 3, 0), [Some(1), Some(3), Some(3)]);
    // Offer 1 is 1 for a base from 3 to 5, and 2 from 6.
    assert_eq!(offer_levels(0, 5, 0), [Some(1), Some(4), Some(5)]);
    assert_eq!(offer_levels(0, 6, 0), [Some(2), Some(5), Some(6)]);
    assert_eq!(offer_levels(0, 8, 0), [Some(2), Some(6), Some(8)]);
  }

  #[test]
  fn r332_the_offer_formula_on_fixed_rolls() {
    // [L3077] base = 5 + floor(4 / 2) + 2 = 9; offer 3 is max(9, 8).
    assert_eq!(offer_levels(4, 5, 2), [Some(3), Some(7), Some(9)]);
    // [L3077] base = 1 + 7 + 0 = 8; offer 3 is 2 * 15 = 30.
    assert_eq!(offer_levels(15, 1, 0), [Some(2), Some(6), Some(30)]);
    // [L3077] base = 8 + 7 + 15 = 30; offer 3 is max(30, 30).
    assert_eq!(offer_levels(15, 8, 15), [Some(10), Some(21), Some(30)]);
    // [L3077] base = 1 + 1 + 0 = 2; offer 3 is 2 * 2 = 4.
    assert_eq!(offer_levels(2, 1, 0), [Some(1), Some(2), Some(4)]);
  }

  #[test]
  #[should_panic(expected = "R1 is 1 to 8, not 0")]
  fn r332_an_r1_of_zero_is_refused() {
    offer_levels(3, 0, 0);
  }

  #[test]
  #[should_panic(expected = "R2 is 0 to 3, not 4")]
  fn r332_an_r2_above_the_shelves_is_refused() {
    offer_levels(3, 4, 4);
  }

  #[test]
  #[should_panic(expected = "at most 15 shelves, not 16")]
  fn r332_more_than_15_shelves_is_refused() {
    offer_levels(16, 4, 0);
  }

  #[test]
  fn r332_the_modifier_applies_the_random_factor_at_most_15_percent() {
    // [L3087] the bonus is (f1 + f2 - 1) * 0.15, at least 1 in all.
    assert_eq!(apply_bonus(20, 0.5, 0.5), 20, "a zero bonus keeps it");
    assert_eq!(apply_bonus(20, 0.0, 0.0), 17, "-15 percent is 17");
    assert_eq!(apply_bonus(1, 0.0, 0.0), 1, "the level is at least 1");
  }

  #[test]
  fn r332_the_modified_level_stays_in_its_bounds() {
    // [L3087] L = 10 and E = 15 give L' = 11 to 17 (E / 4 is 3), so the
    // bonus of 15 percent gives 9 to 20 after rounding.
    for seed in 0..2000_u64 {
      let mut rng = Rng::new(seed);
      let level = modified_level(10, 15, &mut rng);
      assert!((9..=20).contains(&level), "seed {seed} gave {level}");
    }
  }

  #[test]
  fn r332_the_clue_matches_the_paid_result() {
    // [L3091] the clue is the first enchantment of the result.
    let plans = all_plans(120);
    assert!(!plans.is_empty(), "some offers are not blank");
    for plan in &plans {
      assert_eq!(plan.clue(), plan.enchantments()[0]);
    }
  }

  #[test]
  fn r332_prune_removes_conflicts_and_the_chosen() {
    // [L4803] Protection excludes Fire Protection (armour group), and
    // the chosen Protection itself leaves the pool.
    let mut pool = vec![
      (Enchantment::Protection, 1),
      (Enchantment::FireProtection, 1),
      (Enchantment::FeatherFalling, 1),
      (Enchantment::Riptide, 1),
      (Enchantment::Loyalty, 1),
      (Enchantment::Channeling, 1),
    ];
    prune(&mut pool, &[(Enchantment::Protection, 1)]);
    let names: Vec<Enchantment> = pool.iter().map(|(e, _)| *e).collect();
    assert_eq!(
      names,
      vec![
        Enchantment::FeatherFalling,
        Enchantment::Riptide,
        Enchantment::Loyalty,
        Enchantment::Channeling,
      ]
    );
    // [L4809] Riptide excludes Loyalty and Channeling.
    prune(&mut pool, &[(Enchantment::Riptide, 1)]);
    let names: Vec<Enchantment> = pool.iter().map(|(e, _)| *e).collect();
    assert_eq!(names, vec![Enchantment::FeatherFalling]);
    // [L4809] Loyalty and Channeling may share an item.
    let mut trident =
      vec![(Enchantment::Channeling, 1), (Enchantment::Riptide, 1)];
    prune(&mut trident, &[(Enchantment::Loyalty, 1)]);
    let names: Vec<Enchantment> = trident.iter().map(|(e, _)| *e).collect();
    assert_eq!(names, vec![Enchantment::Channeling]);
  }

  #[test]
  fn r332_a_result_has_no_conflicting_or_repeated_enchantment() {
    // [L3089] conflicts are removed, so no two picks conflict or repeat.
    let mut multi = 0;
    for plan in all_plans(200) {
      let held = plan.enchantments();
      if held.len() > 1 {
        multi += 1;
      }
      for (i, (a, _)) in held.iter().enumerate() {
        for (b, _) in &held[i + 1..] {
          assert_ne!(a, b, "{a:?} is picked twice");
          assert!(!a.conflicts_with(*b), "{a:?} and {b:?} conflict");
        }
      }
    }
    assert!(multi > 0, "some results carry more than one enchantment");
  }

  #[test]
  fn r332_treasure_never_appears() {
    // [L3091] treasure and curses are never offered.
    for level in 1..=50 {
      for target in [ItemKind::EnchantedBook, ItemKind::Bow] {
        for (e, _) in candidates(target, level) {
          assert!(!e.is_treasure(), "{e:?} is treasure at level {level}");
        }
      }
    }
    for plan in all_plans(200) {
      for (e, _) in plan.enchantments() {
        assert!(!e.is_treasure(), "{e:?} is treasure in a plan");
      }
    }
  }

  #[test]
  fn r573_gear_enchanted_at_a_power_has_table_enchantments_only() {
    // Villager document 10.2, symbol E: powers 5 to 19 on every kind of
    // gear that the trade tables enchant.
    let gear = [
      ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Diamond),
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Diamond),
      ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond),
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Diamond),
      ItemKind::Bow,
    ];
    let mut rng = Rng::new(573);
    for item in gear {
      for power in 5..=19 {
        for _ in 0..40 {
          let held = enchant_at(item, power, &mut rng);
          assert!(!held.is_empty(), "{item:?} at {power}");
          for (e, level) in held {
            assert!(!e.is_treasure() && e.is_primary_for(item), "{e:?}");
            assert!((1..=e.max_level()).contains(&level), "{e:?} {level}");
          }
        }
      }
    }
  }

  #[test]
  fn r332_a_book_keeps_one_enchantment() {
    // [L3090] a book that would get more than one keeps one at random.
    let mut books = 0;
    for seed in 0..300_u64 {
      for slot in 1..=3 {
        if let Some(plan) = plan_offer(seed, slot, ItemKind::Book, 15) {
          books += 1;
          assert_eq!(
            plan.enchantments().len(),
            1,
            "seed {seed} slot {slot}"
          );
        }
      }
    }
    assert!(books > 0, "some book offers are not blank");
  }

  #[test]
  fn r332_the_same_seed_gives_the_same_plan() {
    // [L3079] the offers stay the same for the same seed.
    for item in enchantable_items() {
      for slot in 1..=3 {
        for seed in 0..40_u64 {
          let first = plan_offer(seed, slot, item, 9);
          assert_eq!(first, plan_offer(seed, slot, item, 9));
        }
      }
    }
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let plans: Vec<_> =
      (0..50_u64).map(|s| plan_offer(s, 3, sword, 15)).collect();
    assert!(
      plans.windows(2).any(|w| w[0] != w[1]),
      "different seeds give different offers"
    );
  }

  #[test]
  fn r332_items_without_enchantability_have_no_plan() {
    // [L3080] the item must have an enchantability rating.
    assert_eq!(plan_offer(7, 1, ItemKind::Shield, 15), None);
    assert_eq!(plan_offer(7, 1, ItemKind::Stick, 15), None);
  }

  #[test]
  fn r332_a_blank_offer_has_no_plan() {
    // [L3078] with no shelves, offer 1 is never blank, and offer 3 is
    // blank when R1 is 1 or 2.
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let first: Vec<bool> = (0..200_u64)
      .map(|s| plan_offer(s, 1, sword, 0).is_some())
      .collect();
    assert!(first.iter().all(|&shown| shown), "offer 1 is never blank");
    let third: Vec<bool> = (0..200_u64)
      .map(|s| plan_offer(s, 3, sword, 0).is_some())
      .collect();
    assert!(
      third.iter().any(|&shown| shown),
      "offer 3 is sometimes shown"
    );
    assert!(
      third.iter().any(|&shown| !shown),
      "offer 3 is sometimes blank"
    );
  }

  #[test]
  fn r332_the_offered_level_is_at_least_the_slot() {
    // [L3078] an offer shown is at or above its slot number.
    for plan in all_plans(120) {
      let slot = u32::from(plan.slot());
      assert!(plan.offered_level() >= slot, "slot {slot} is not blank");
    }
  }

  #[test]
  fn r332_can_buy_needs_the_lapis_and_the_levels() {
    // [L3086] N lapis and N levels are spent, and the level must reach
    // the offered level.
    let plan = OfferPlan::new(2, 12, vec![(Enchantment::Power, 1)]);
    assert!(!can_buy(None, 99, 99), "a blank offer cannot be bought");
    assert!(can_buy(Some(&plan), 12, 2), "2 lapis and 12 levels");
    assert!(!can_buy(Some(&plan), 12, 1), "1 lapis is short");
    assert!(!can_buy(Some(&plan), 11, 2), "11 levels is short of 12");
    // [L3086] the offered level, here 5, is the requirement.
    let low = OfferPlan::new(1, 5, vec![(Enchantment::Power, 1)]);
    assert!(can_buy(Some(&low), 5, 1), "level 5 meets the offer 5");
    assert!(!can_buy(Some(&low), 4, 1), "level 4 is below the offer 5");
    // [L3086] slot 3 spends 3 levels, and the offer is 3.
    let third = OfferPlan::new(3, 3, vec![(Enchantment::Power, 1)]);
    assert!(!can_buy(Some(&third), 2, 3), "2 levels cannot pay 3");
    assert!(can_buy(Some(&third), 3, 3), "3 levels and 3 lapis pay");
  }
}
