//! SilkRule: what Silk Touch changes about a block's drop (R675).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What Silk Touch changes about the drop of a block (L1466, L4852; R675).
///
/// The template of every row holds `ByLoot`, so a new block has the right
/// rule without a word about it. A row names another one only where the
/// block is an exception. The tool a block needs stays needed, and with
/// Silk Touch no block gives experience (`Content::block_xp`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SilkRule {
  /// The block drops its own item in place of its loot, also where the
  /// loot is `Nothing`; Snow drops one for each layer.
  ///
  /// Two things stay as they are. A block without an item of its own
  /// keeps its loot: a torch on a wall, Farmland, a crop, a stem, a
  /// potted plant. So does a plant that only shears take whole
  /// (`BlockLoot::ShearsOr`), since the spec names shears there and Silk
  /// Touch elsewhere (L1468, L1687).
  ByLoot,
  /// The block drops its own item, also where its loot asks for shears
  /// (the Cobweb, L1751).
  Itself,
  /// No difference. The block stands for another one, whose item it gives
  /// (an infested block, L1577; a Candle Cake, L1709), or it is not to be
  /// had at all (a Spawner, L1751; Budding Amethyst, L1590).
  NoDifference,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
