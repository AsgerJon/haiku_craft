//! NavBlock: what one block state means to a creature that looks for a way
//! (R574, R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockRegistry, BlockStateId, PropertyKey};
use haiku_core::Aabb;

use crate::nav_traits::NavTraits;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Pixels in a block, the unit of every height of the way finding.
pub(crate) const PX: i32 = 16;

/// The part of a cell, from 0 to 1 on x and on z, that an adult villager in
/// its middle covers: it is 0.6 wide (villager document, 4.2).
const BODY: (f64, f64) = (0.2, 0.8);

/// How high a box at the edge of a cell must reach to stop a crossing. A
/// creature steps over anything of 9 pixels, since its step height of 0.6
/// is 9.6 pixels.
const PANEL_FROM: f64 = 9.0 / 16.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One block state for the way finding, worked out once for each state
/// (`NavTable`), so that a search reads no shape (R574).
///
/// The sides are counted as `Direction::HORIZONTAL` is: north 0, east 1,
/// south 2, west 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NavBlock {
  /// The highest top, in pixels, of the boxes under a body in the middle of
  /// the cell, 0 for none. A fence has 24.
  pub(crate) top: u8,
  /// The lowest underside, in pixels, of those boxes, 16 for none.
  pub(crate) under: u8,
  /// Bit `i` is set when a box stands between the middle of the cell and
  /// its side `i`, such as the panel of a door.
  panels: u8,
  /// What the block is (R577).
  traits: NavTraits,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NavBlock {
  /// A cell of a chunk that is not loaded: solid, as for collisions (R27).
  pub(crate) const SOLID: NavBlock = NavBlock {
    top: 16,
    under: 0,
    panels: 0b1111,
    traits: NavTraits::NONE,
  };

  /// What the state `s` means to a creature on foot.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub(crate) fn of_state(
    blocks: &BlockRegistry,
    s: BlockStateId,
  ) -> NavBlock {
    let info = blocks.info(s);
    let lit = blocks.value(s, PropertyKey::Lit) == Some(1);
    let traits = NavTraits::of(blocks.kind_of(s), lit, info);
    if traits.intersects(NavTraits::HOLLOW) {
      return NavBlock {
        traits,
        ..NavBlock::SOLID
      };
    }
    let (mut top, mut under, mut panels) = (0.0_f64, 1.0_f64, 0_u8);
    let (low, high) = ((0.0, BODY.0), (BODY.1, 1.0));
    let strips = [(BODY, low), (high, BODY), (BODY, high), (low, BODY)];
    for shape in blocks.shape(info.collision) {
      if covers(shape, BODY, BODY) {
        top = top.max(shape.max.y);
        under = under.min(shape.min.y);
        continue;
      }
      if shape.max.y <= PANEL_FROM {
        continue;
      }
      for (side, (x, z)) in strips.into_iter().enumerate() {
        if covers(shape, x, z) {
          panels |= 1_u8 << side;
        }
      }
    }
    NavBlock {
      top: pixels(top),
      under: pixels(under),
      panels,
      traits,
    }
  }

  /// Whether the block has any of the traits `o` (R577).
  pub(crate) fn has(self, o: NavTraits) -> bool {
    self.traits.intersects(o)
  }

  /// Whether a box stands between the middle of the cell and its `side`.
  pub(crate) fn blocks_side(self, side: usize) -> bool {
    self.panels & (1_u8 << side) != 0
  }
}

/// Whether `shape` meets the part of a cell from `x.0` to `x.1` and from
/// `z.0` to `z.1`, at any height.
fn covers(shape: &Aabb, x: (f64, f64), z: (f64, f64)) -> bool {
  shape.min.x < x.1
    && shape.max.x > x.0
    && shape.min.z < z.1
    && shape.max.z > z.0
}

/// `share` of a block in pixels. Every shape is drawn in whole pixels.
fn pixels(share: f64) -> u8 {
  (share * f64::from(PX)).round() as u8
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{
    BedPart, BlockKind, Content, DyeColor, Half, RockKind, SlabType,
    SmallFlower, WoodType,
  };

  /// The values that a case sets on the default state of its kind.
  type Values<'a> = &'a [(PropertyKey, u8)];

  /// The default state of `kind` with the values `set`.
  fn of(kind: BlockKind, set: &[(PropertyKey, u8)]) -> NavBlock {
    let blocks = &Content::get().blocks;
    let mut s = blocks.default_state(kind);
    for &(key, value) in set {
      s = blocks.with_value(s, key, value);
    }
    NavBlock::of_state(blocks, s)
  }

  /// The top and the underside of `block`.
  fn span(block: NavBlock) -> (u8, u8) {
    (block.top, block.under)
  }

  #[test]
  fn r574_the_heights_are_those_of_the_boxes_under_the_middle() {
    let stone = RockKind::Stone;
    let slab = BlockKind::RockSlab(stone);
    let low = [(PropertyKey::SlabType, SlabType::Bottom.index())];
    let high = [(PropertyKey::SlabType, SlabType::Top.index())];
    let oak = WoodType::Oak;
    let bed = BlockKind::Bed(DyeColor::Red);
    let head = [(PropertyKey::BedPart, BedPart::Head.index())];
    let shut = [(PropertyKey::Open, 0)];
    let open = [(PropertyKey::Open, 1)];
    let on = |half: Half| {
      [(PropertyKey::Open, 0), (PropertyKey::Half, half.index())]
    };
    let (flap, lid) = (on(Half::Bottom), on(Half::Top));
    let trapdoor = BlockKind::WoodTrapdoor(oak);
    let gate = BlockKind::FenceGate(oak);
    let plain: &[(PropertyKey, u8)] = &[];
    let cases: [(BlockKind, Values<'_>, (u8, u8)); 12] = [
      (BlockKind::Air, plain, (0, 16)),
      (BlockKind::Rock(stone), plain, (16, 0)),
      (slab, &low, (8, 0)),
      (slab, &high, (16, 8)),
      (BlockKind::Farmland, plain, (15, 0)),
      (bed, &head, (9, 0)),
      (BlockKind::Fence(oak), plain, (24, 0)),
      (gate, &shut, (24, 0)),
      (gate, &open, (0, 16)),
      (trapdoor, &flap, (3, 0)),
      (trapdoor, &lid, (16, 13)),
      (BlockKind::Torch, plain, (0, 16)),
    ];
    for (kind, set, want) in cases {
      assert_eq!(span(of(kind, set)), want, "{kind:?} {set:?}");
    }
  }

  #[test]
  fn r574_a_door_and_a_ladder_are_panels_at_one_side() {
    // Facing north, a closed panel stands at the south side (L1554).
    let north = (PropertyKey::HorizontalFacing, 0);
    let oak = BlockKind::WoodDoor(WoodType::Oak);
    let door = |open: u8| {
      let hinge = (PropertyKey::Hinge, 0);
      of(oak, &[north, hinge, (PropertyKey::Open, open)])
    };
    let sides = |block: NavBlock| {
      let mut out = Vec::new();
      for side in 0..4 {
        if block.blocks_side(side) {
          out.push(side);
        }
      }
      out
    };
    assert_eq!(sides(door(0)), vec![2]);
    assert_eq!(sides(door(1)), vec![3], "on the side of its hinge");
    assert_eq!(span(door(0)), (0, 16), "the middle is free");
    assert!(door(0).has(NavTraits::HAND_DOOR));
    assert_eq!(sides(of(BlockKind::Ladder, &[north])), vec![2]);
    let iron = of(BlockKind::IronDoor, &[north, (PropertyKey::Open, 0)]);
    assert_eq!(sides(iron), vec![2]);
    let opens = iron.has(NavTraits::HAND_DOOR);
    assert!(!opens, "no villager opens it (villager document, 4.2)");
  }

  #[test]
  fn r625_only_the_open_value_of_a_gate_matters_to_a_creature() {
    let gate = BlockKind::FenceGate(WoodType::Oak);
    let plain = |open: u8| of(gate, &[(PropertyKey::Open, open)]);
    assert_eq!((span(plain(0)), span(plain(1))), ((24, 0), (0, 16)));
    assert!((0..4).all(|side| !plain(1).blocks_side(side)), "no leaf");
    assert!(!plain(0).has(NavTraits::HAND_DOOR), "no villager opens it");
    for open in 0..2 {
      for facing in 0..4 {
        for flag in [PropertyKey::InWall, PropertyKey::Powered] {
          let set = [
            (PropertyKey::Open, open),
            (PropertyKey::HorizontalFacing, facing),
            (flag, 1),
          ];
          assert_eq!(of(gate, &set), plain(open), "{set:?}");
        }
      }
    }
  }

  #[test]
  fn r574_what_hurts_and_what_is_hollow_is_shunned() {
    let rose = BlockKind::Flower(SmallFlower::WitherRose);
    let lit = |on: u8| of(BlockKind::Campfire, &[(PropertyKey::Lit, on)]);
    let shunned = |block: NavBlock| block.has(NavTraits::SHUNNED);
    for kind in [
      BlockKind::Lava,
      BlockKind::Fire,
      BlockKind::Cactus,
      BlockKind::NetherPortal,
      BlockKind::Composter,
      BlockKind::Cauldron,
      BlockKind::Hopper,
      rose,
    ] {
      assert!(shunned(of(kind, &[])), "{kind:?}");
    }
    assert!(shunned(lit(1)) && !shunned(lit(0)));
    assert!(!shunned(of(BlockKind::Water, &[])));
    assert!(of(BlockKind::Water, &[]).has(NavTraits::WATER));
    assert!(!shunned(of(BlockKind::Lectern, &[])));
  }

  #[test]
  fn r577_a_waterlogged_block_is_water_and_keeps_its_boxes() {
    let blocks = &Content::get().blocks;
    let ladder = blocks.default_state(BlockKind::Ladder);
    let wet = blocks.with_value(ladder, PropertyKey::Waterlogged, 1);
    let dry = NavBlock::of_state(blocks, ladder);
    let row = NavBlock::of_state(blocks, wet);
    assert!(row.has(NavTraits::WATER) && !dry.has(NavTraits::WATER));
    assert!((0..4).any(|side| row.blocks_side(side)));
    assert_eq!(span(row), span(dry));
  }
}
