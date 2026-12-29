//! BlockLoot: what a broken block drops (Spec 4.1.3).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{ItemKind, PropertyKey, ToolKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The loot rule of a block, read by `Content::block_drops`.
///
/// Every rule gives nothing when the block requires a tool and the
/// tool is not correct (L1444). A count or a chance is the one without
/// Silk Touch and Fortune; `SilkRule` and `FortuneRule` beside it in the
/// row say what the two change (R675). Counts are inclusive ranges; a
/// roll of 0 drops nothing (R73).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlockLoot {
  /// One of the block's own item (L1465).
  Itself,
  /// Nothing; Silk Touch still gives the block, when it has an item
  /// (glass, L1696; ice, L1612). `SilkRule::NoDifference` beside it makes
  /// a block that is not to be had at all (R675).
  Nothing,
  /// `min..=max` of `item` (Stone drops Cobblestone (L1575)).
  Item {
    /// The dropped item.
    item: ItemKind,
    /// Smallest count.
    min: u8,
    /// Largest count.
    max: u8,
  },
  /// `min..=max` of `item` with probability `chance`, else one of the
  /// block's own item (Gilded Blackstone: 2 to 5 Gold Nuggets at 0.10,
  /// "otherwise itself" (L1581; R675)).
  ItemChance {
    /// The dropped item.
    item: ItemKind,
    /// Smallest count.
    min: u8,
    /// Largest count.
    max: u8,
    /// Probability of the drop.
    chance: f32,
  },
  /// One `item` with probability `chance`, else one `otherwise`
  /// (Gravel: Flint at 0.1, else Gravel (L1609)).
  Chance {
    /// The rare drop.
    item: ItemKind,
    /// Its probability.
    chance: f32,
    /// The drop when the roll fails.
    otherwise: ItemKind,
  },
  /// With shears, `sheared_count` of `sheared`; without, `min..=max`
  /// of `otherwise` with probability `chance` (L1468)(L1687)(L1751).
  ShearsOr {
    /// The sheared drop (usually the block itself).
    sheared: ItemKind,
    /// How many shears give.
    sheared_count: u8,
    /// The drop without shears.
    otherwise: ItemKind,
    /// Probability of the drop without shears.
    chance: f32,
    /// Smallest count without shears.
    min: u8,
    /// Largest count without shears.
    max: u8,
  },
  /// With one of `tools`, `count` of `item`; broken in any other way,
  /// `otherwise_count` of `otherwise` (R675): an Amethyst Cluster gives
  /// more to a pickaxe (L1590), and a Decorated Pot falls to bricks under
  /// a tool (L2758).
  ToolOr {
    /// The tools that give `item`.
    tools: &'static [ToolKind],
    /// The drop with one of them.
    item: ItemKind,
    /// How many of it.
    count: u8,
    /// The drop in any other way.
    otherwise: ItemKind,
    /// How many of that.
    otherwise_count: u8,
  },
  /// Leaves (L1677): with shears the leaf itself; otherwise each part
  /// rolls separately: one `sapling` at `sapling_chance`, 1 to 2
  /// Sticks at `stick_chance`, one Apple at `apple_chance`.
  Leaves {
    /// The sapling dropped, or `None` (Mangrove Leaves drop Sticks
    /// only).
    sapling: Option<ItemKind>,
    /// Sapling probability.
    sapling_chance: f32,
    /// Stick probability.
    stick_chance: f32,
    /// Apple probability (Oak and Dark Oak only, else 0).
    apple_chance: f32,
  },
  /// With a correct tool, one `per_layer` per snow layer (L1611).
  SnowLayers {
    /// The item dropped per layer.
    per_layer: ItemKind,
  },
  /// One slab item, two for a double slab (L1598).
  Slab,
  /// Itself, from the lower half only (L1469).
  LowerHalf,
  /// Itself, from the head half only (L1711).
  BedHead,
  /// A crop (L1690): below `ripe_age`, one `seed` (or one `crop` when
  /// there is no seed); at `ripe_age`, `ripe_min..=ripe_max` of
  /// `crop`, `seed_min..=seed_max` of `seed`, and one `rare` item at
  /// its chance.
  Crop {
    /// The age at which the crop is ripe.
    ripe_age: u8,
    /// The harvested item.
    crop: ItemKind,
    /// Smallest ripe crop count.
    ripe_min: u8,
    /// Largest ripe crop count.
    ripe_max: u8,
    /// The seed item, if the crop has one.
    seed: Option<ItemKind>,
    /// Smallest ripe seed count.
    seed_min: u8,
    /// Largest ripe seed count.
    seed_max: u8,
    /// An extra ripe drop and its probability (Poisonous Potato).
    rare: Option<(ItemKind, f32)>,
  },
  /// A stem drops its seeds by age with growing chances (L1692).
  Stem {
    /// The seed item.
    seed: ItemKind,
  },
  /// One of its own item per unit of `key`: Wildflowers and Leaf
  /// Litter drop their amount (L1685), candles as many as stand there.
  Amount {
    /// The integer property that counts the units.
    key: PropertyKey,
  },
  /// The flower pot and the plant it holds, one each (L1741; R377). The
  /// pot is the flower pot item, and the plant is `plant`.
  Potted {
    /// The plant item the pot gives back.
    plant: ItemKind,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
