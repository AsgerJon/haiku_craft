//! RoadStone: one lamp of the road between a mooring and the harbour of the
//! End ships (docs/end_ship_design.md, 7.5; R604).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, PropertyKey, RockKind,
};
use haiku_core::{BlockPos, Direction};

use crate::cell_box::CellBox;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The radius of the disc under the lamp, in blocks (APPROX, R604).
const DISC: i32 = 2;

/// The radius of the plus under the disc, in blocks (APPROX, R604).
const PLUS: i32 = 1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One stone of a road: an End Rod on a small island of End Stone, that
/// somebody set beside the course (APPROX, R604).
///
/// The generator writes none. The session lays them ahead of the ship that
/// sails and takes them away behind her.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoadStone {
  /// The land cell of its End Rod.
  pub lamp: BlockPos,
  /// The tick of the voyage from which on it lies 120 blocks and more
  /// behind the stern.
  pub passed: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RoadStone {
  /// Its cells with their blocks: a disc of 13 End Stone right under the
  /// lamp, a plus of 5 under that, and the upright End Rod last.
  pub fn cells(&self, c: &Content) -> Vec<(BlockPos, BlockStateId)> {
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let mut out = Vec::new();
    for (down, radius) in [(2, PLUS), (1, DISC)] {
      for dz in -radius..=radius {
        for dx in -radius..=radius {
          if dx * dx + dz * dz <= radius * radius {
            out.push((self.lamp.add(dx, -down, dz), stone));
          }
        }
      }
    }
    let up = Direction::Up.index() as u8;
    let rod = c.blocks.default_state(BlockKind::EndRod);
    let rod = c.blocks.with_value(rod, PropertyKey::Facing, up);
    out.push((self.lamp, rod));
    out
  }

  /// The box round its cells: 5 by 5, and 4 high, with the layer over the
  /// lamp. The session looks here for what a player has built on it.
  pub fn area(&self) -> CellBox {
    let BlockPos { x, y, z } = self.lamp;
    CellBox::new([x - DISC, y - 2, z - DISC], [x + DISC, y + 1, z + DISC])
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::collections::HashSet;

  use super::*;

  #[test]
  fn r604_a_stone_is_18_end_stone_and_an_upright_rod() {
    let c = Content::get();
    let stone = RoadStone {
      lamp: BlockPos::new(100, 90, -40),
      passed: 7,
    };
    let cells = stone.cells(c);
    assert_eq!(cells.len(), 13 + 5 + 1);
    let places: HashSet<BlockPos> =
      cells.iter().map(|&(at, _)| at).collect();
    assert_eq!(places.len(), cells.len(), "no cell comes twice");
    let of_layer = |y: i32| places.iter().filter(|at| at.y == y).count();
    assert_eq!((of_layer(88), of_layer(89), of_layer(90)), (5, 13, 1));
    for &(at, state) in &cells {
      assert!(stone.area().contains(at), "{at:?}");
      let want = if at == stone.lamp {
        BlockKind::EndRod
      } else {
        BlockKind::Rock(RockKind::EndStone)
      };
      assert_eq!(c.blocks.kind_of(state), want, "{at:?}");
    }
    let (last, rod) = cells[cells.len() - 1];
    assert_eq!(last, stone.lamp, "the lamp is set last, on its stone");
    let up = c.blocks.value(rod, PropertyKey::Facing);
    assert_eq!(up, Some(1), "it stands upright");
    assert!(c.blocks.info(rod).emission > 0, "it gives light");
    assert_eq!(stone.area().size(), [5, 4, 5]);
  }
}
