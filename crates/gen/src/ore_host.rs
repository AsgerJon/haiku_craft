//! OreHost: the base rocks that ores and veins may replace (Spec 2.8.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, OreKind, RockKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Lowest Y at which tuff ore takes the stone variant (L714).
///
/// Below this Y, tuff ore takes the deepslate variant.
const TUFF_STONE_MIN_Y: i32 = 0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A base rock that an ore or a large vein may replace (Spec 2.8.1).
///
/// The stone types of the ore rows and the "any base rock" class of
/// 2.8.2 name the same six rocks (L750), so one enum serves both.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum OreHost {
  /// Stone, which takes the stone variant of an ore.
  Stone,
  /// Granite, which takes the stone variant of an ore.
  Granite,
  /// Diorite, which takes the stone variant of an ore.
  Diorite,
  /// Andesite, which takes the stone variant of an ore.
  Andesite,
  /// Tuff, which takes the stone variant of an ore at Y 0 and above and
  /// the deepslate variant below Y 0 (L714).
  Tuff,
  /// Deepslate, which takes the deepslate variant of an ore (L714).
  Deepslate,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl OreHost {
  /// The host that `block` is, or `None` when it is not a base rock.
  pub(crate) fn of(block: BlockKind) -> Option<OreHost> {
    match block {
      BlockKind::Rock(RockKind::Stone) => Some(OreHost::Stone),
      BlockKind::Rock(RockKind::Granite) => Some(OreHost::Granite),
      BlockKind::Rock(RockKind::Diorite) => Some(OreHost::Diorite),
      BlockKind::Rock(RockKind::Andesite) => Some(OreHost::Andesite),
      BlockKind::Rock(RockKind::Tuff) => Some(OreHost::Tuff),
      BlockKind::Rock(RockKind::Deepslate) => Some(OreHost::Deepslate),
      _ => None,
    }
  }

  /// The block an ore of `kind` becomes when it replaces this host at
  /// height `y`.
  pub(crate) fn ore_block(self, kind: OreKind, y: i32) -> BlockKind {
    match self {
      OreHost::Stone
      | OreHost::Granite
      | OreHost::Diorite
      | OreHost::Andesite => BlockKind::Ore(kind),
      OreHost::Tuff => {
        if y >= TUFF_STONE_MIN_Y {
          BlockKind::Ore(kind)
        } else {
          BlockKind::DeepslateOre(kind)
        }
      }
      OreHost::Deepslate => BlockKind::DeepslateOre(kind),
    }
  }

  /// The infested block that replaces this host at height `y` (L748).
  ///
  /// The stone types take Infested Stone and Deepslate takes Infested
  /// Deepslate (L1577 and L1578 give the two blocks). Tuff follows the
  /// height rule of `ore_block` (APPROX, R370: L714 names that rule for
  /// ores, and the table applies it to every row).
  pub(crate) fn infested_block(self, y: i32) -> BlockKind {
    let stone = BlockKind::Rock(RockKind::InfestedStone);
    let deep = BlockKind::Rock(RockKind::InfestedDeepslate);
    match self {
      OreHost::Stone
      | OreHost::Granite
      | OreHost::Diorite
      | OreHost::Andesite => stone,
      OreHost::Tuff => {
        if y >= TUFF_STONE_MIN_Y {
          stone
        } else {
          deep
        }
      }
      OreHost::Deepslate => deep,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::OreHost;
  use haiku_content::{BlockKind, OreKind, RockKind};

  #[test]
  fn base_rocks_map_to_their_host() {
    let pairs = [
      (RockKind::Stone, OreHost::Stone),
      (RockKind::Granite, OreHost::Granite),
      (RockKind::Diorite, OreHost::Diorite),
      (RockKind::Andesite, OreHost::Andesite),
      (RockKind::Tuff, OreHost::Tuff),
      (RockKind::Deepslate, OreHost::Deepslate),
    ];
    for (rock, host) in pairs {
      assert_eq!(OreHost::of(BlockKind::Rock(rock)), Some(host));
    }
  }

  #[test]
  fn other_blocks_are_not_hosts() {
    assert_eq!(OreHost::of(BlockKind::Air), None);
    assert_eq!(OreHost::of(BlockKind::Dirt), None);
    assert_eq!(OreHost::of(BlockKind::Rock(RockKind::Calcite)), None);
  }

  #[test]
  fn tuff_takes_the_variant_by_height() {
    let stone = BlockKind::Ore(OreKind::Coal);
    let deep = BlockKind::DeepslateOre(OreKind::Coal);
    assert_eq!(OreHost::Tuff.ore_block(OreKind::Coal, 0), stone);
    assert_eq!(OreHost::Tuff.ore_block(OreKind::Coal, -1), deep);
  }

  #[test]
  fn deepslate_takes_the_deepslate_ore() {
    let deep = BlockKind::DeepslateOre(OreKind::Iron);
    assert_eq!(OreHost::Deepslate.ore_block(OreKind::Iron, 40), deep);
    let stone = BlockKind::Ore(OreKind::Iron);
    assert_eq!(OreHost::Stone.ore_block(OreKind::Iron, -40), stone);
  }

  #[test]
  fn r370_infested_stone_takes_the_infested_variant() {
    let stone = BlockKind::Rock(RockKind::InfestedStone);
    let deep = BlockKind::Rock(RockKind::InfestedDeepslate);
    assert_eq!(OreHost::Stone.infested_block(0), stone);
    assert_eq!(OreHost::Granite.infested_block(0), stone);
    assert_eq!(OreHost::Deepslate.infested_block(-40), deep);
    assert_eq!(OreHost::Tuff.infested_block(0), stone);
    assert_eq!(OreHost::Tuff.infested_block(-1), deep);
  }
}
