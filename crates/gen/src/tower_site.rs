//! TowerSite: where one of the four towers of the stage stands, and its
//! parts (docs/dragon_design.md, 5, 7 and 14.3; R643).
//!
//! Every part is given in the land. `h` in the design counts the layers over
//! the top of the island, `StagePlan::TOP`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::{PI, TAU};
use std::ops::RangeInclusive;

use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};

use crate::cell_box::CellBox;
use crate::stage_book::StageBook;
use crate::stage_cells::{floor_of, CROWN, FLOOR, STOREYS};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The towers: the Archive, the Fork, the Garden and the Stack. The middle
/// column of each from the middle of the stage, east and south, and its
/// quarter turns (APPROX, R643). A middle is a corner of four chunks.
pub(crate) const PLACES: [(i32, i32, i32); 4] =
  [(-64, -64, 0), (64, -64, 0), (64, 64, 2), (-64, 64, 2)];

/// The highest layer of a crystal, which is layer 319 of the world.
const CRYSTAL_TOP: i32 = 120;

/// The blocks to each side of the middle that count as inside (APPROX,
/// R643).
const BODY: i32 = 14;

/// The blocks from the middle that the rubble of a tower reaches (APPROX,
/// R643).
pub(crate) const RUBBLE: i32 = 23;

/// The parts of a ruin, of which each blow strikes one down.
const SIXTHS: f64 = 6.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The place of one tower of the stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TowerSite {
  /// Which tower it is, 0 to 3.
  number: usize,
  /// Its middle column, in the top layer of the island.
  foot: BlockPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// To which sixth of its tower a column belongs, `dx` east and `dz` south of
/// the middle in the land: 0 to 5 (docs/dragon_design.md, 7.3).
pub(crate) fn sixth_of(dx: i32, dz: i32) -> u8 {
  let angle = f64::from(dz).atan2(f64::from(dx)) + PI;
  let sixth = (angle / TAU * SIXTHS).floor();
  // The angle of a column straight to the west is a whole turn.
  sixth.min(SIXTHS - 1.0) as u8
}

/// The tower that has stones or rubble in `chunk`, a chunk counted from the
/// middle of the stage, if there is one. No two towers share a chunk.
pub(crate) fn tower_near(chunk: ChunkPos) -> Option<usize> {
  let off = |chunk: i32, middle: i32| {
    let low = chunk * CHUNK_WIDTH - middle;
    low.max(1 - low - CHUNK_WIDTH).max(0)
  };
  PLACES.iter().position(|&(x, z, _)| {
    let (dx, dz) = (off(chunk.x, x), off(chunk.z, z));
    dx < 2 * CHUNK_WIDTH
      && dz < 2 * CHUNK_WIDTH
      && dx * dx + dz * dz <= RUBBLE * RUBBLE
  })
}

impl TowerSite {
  /// The sections, counted from the bottom of the world, that fall as one
  /// piece when the crystal blows up: all that lies over 40 layers up.
  pub const TOP: RangeInclusive<usize> = 15..=19;

  /// The tower `number`, 0 to 3, of the stage whose middle column is that of
  /// `middle`, a cell of the top layer of the island.
  ///
  /// # Panics
  ///
  /// When the stage has no such tower.
  pub(crate) fn of(number: usize, middle: BlockPos) -> TowerSite {
    let Some(&(x, z, _)) = PLACES.get(number) else {
      panic!("the stage has the towers 0 to 3, and not {number}");
    };
    TowerSite {
      number,
      foot: middle.add(x, 0, z),
    }
  }

  /// The middle of the obsidian floor on which the crystal strikes.
  pub fn floor(&self) -> BlockPos {
    self.foot.add(0, FLOOR, 0)
  }

  /// The 25 panes of the brittle glass.
  pub fn glass(&self) -> CellBox {
    self.part(2, CROWN, CROWN)
  }

  /// The cells over the glass in which the crystal floats: 3 by 3 by 4, up
  /// to layer 319.
  pub fn crystal(&self) -> CellBox {
    self.part(1, CROWN + 1, CRYSTAL_TOP)
  }

  /// All that counts as inside of it: hall, storeys, gallery, rim, planks,
  /// ledges and balconies.
  pub fn body(&self) -> CellBox {
    self.part(BODY, FLOOR + 1, CRYSTAL_TOP)
  }

  /// The part of `body` from the floor of the gallery up. An arrow that
  /// strikes the glass counts only when it comes from here.
  pub fn crown(&self) -> CellBox {
    self.part(BODY, floor_of(STOREYS), CRYSTAL_TOP)
  }

  /// The four chunks that hold the tower, by z and then by x. Beyond them
  /// lie only the last steps of its grand stair and its rubble.
  pub fn chunks(&self) -> [ChunkPos; 4] {
    let at = self.foot.chunk();
    [(-1, -1), (0, -1), (-1, 0), (0, 0)]
      .map(|(x, z)| ChunkPos::new(at.x + x, at.z + z))
  }

  /// The lamps that go out as the crystal falls past them, from above: the
  /// layer of each in the world, and its cell counted from `floor`. Those up
  /// to `h` 12 stay lit and are not among them.
  pub fn lamps(&self) -> &'static [(i32, [i32; 3])] {
    StageBook::get().tower(self.number).lamps()
  }

  /// To which sixth of the tower the column of `cell` belongs, 0 to 5.
  pub fn sector(&self, cell: BlockPos) -> u8 {
    sixth_of(cell.x - self.foot.x, cell.z - self.foot.z)
  }

  /// The box `reach` to each side of the middle, from the layer `low` to the
  /// layer `high` over the ground.
  fn part(&self, reach: i32, low: i32, high: i32) -> CellBox {
    let BlockPos { x, y, z } = self.foot;
    CellBox::new(
      [x - reach, y + low, z - reach],
      [x + reach, y + high, z + reach],
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::stage_island::TOP;

  /// The tower `number` of a stage in the middle of the world.
  fn site(number: usize) -> TowerSite {
    TowerSite::of(number, BlockPos::new(0, TOP, 0))
  }

  #[test]
  fn r643_the_parts_of_a_tower_lie_where_the_design_has_them() {
    let fork = site(1);
    assert_eq!(fork.floor(), BlockPos::new(64, 203, -64));
    let glass = CellBox::new([62, 315, -66], [66, 315, -62]);
    assert_eq!(fork.glass(), glass);
    assert_eq!(fork.glass().volume(), 25);
    assert_eq!(fork.crystal().size(), [3, 4, 3]);
    assert_eq!(fork.crystal().hi[1], 319, "the highest layer of the End");
    let body = CellBox::new([50, 204, -78], [78, 319, -50]);
    assert_eq!(fork.body(), body);
    assert_eq!(fork.crown().lo, [50, 299, -78]);
    assert_eq!(fork.crown().hi, body.hi);
    let chunks = [(3, -5), (4, -5), (3, -4), (4, -4)];
    assert_eq!(fork.chunks(), chunks.map(|(x, z)| ChunkPos::new(x, z)));
  }

  #[test]
  fn r643_a_ruin_has_six_sixths() {
    let archive = site(0);
    let of = |x: i32, z: i32| {
      archive.sector(BlockPos::new(-64 + x, 210, -64 + z))
    };
    // The bounds lie at every 60 degrees, from the west on over the north.
    assert_eq!(of(-9, -1), 0);
    assert_eq!(of(0, -9), 1);
    assert_eq!(of(9, -1), 2);
    assert_eq!(of(9, 0), 3, "straight to the east");
    assert_eq!(of(0, 9), 4);
    assert_eq!(of(-9, 1), 5);
    assert_eq!(of(-9, 0), 5, "straight to the west");
    assert_eq!(of(0, 0), 3, "the middle");
  }

  #[test]
  fn r643_no_two_towers_share_a_chunk() {
    let mut found = [0; 4];
    for x in -12..12 {
      for z in -12..12 {
        let near: Vec<usize> = (0..4)
          .filter(|&number| {
            let (east, south, _) = PLACES[number];
            let blocks = |chunk: i32, middle: i32| {
              let low = chunk * CHUNK_WIDTH - middle;
              (low..low + CHUNK_WIDTH).map(|b| b * b).min()
            };
            let away = [blocks(x, east), blocks(z, south)];
            let sum: i32 = away.iter().flatten().sum();
            sum <= RUBBLE * RUBBLE
          })
          .collect();
        assert!(near.len() <= 1, "{x} {z}: {near:?}");
        let tower = tower_near(ChunkPos::new(x, z));
        assert_eq!(tower, near.first().copied(), "{x} {z}");
        if let Some(tower) = tower {
          found[tower] += 1;
        }
      }
    }
    // The four chunks of each, eight at their sides, and one corner: a
    // column 16 to both sides is nearer than one 17 or more.
    assert_eq!(found, [13; 4]);
  }
}
