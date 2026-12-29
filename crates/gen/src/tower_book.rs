//! TowerBook: one tower of the stage worked out, block by block, in each of
//! its looks (docs/dragon_design.md, 7.3 and 14.3; R643).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockStateId, Content};
use haiku_core::{BlockPos, ChunkPos, TowerLook};
use haiku_world::ShipStock;

use crate::placed_cells::{from_above, PlacedCells};
use crate::stage_cells::{turn, FLOOR};
use crate::stage_island::TOP;
use crate::stage_paint::StagePaint;
use crate::stage_role::StageRole;
use crate::tower_archive::{self, archive};
use crate::tower_fork::{self, fork};
use crate::tower_garden::{self, garden};
use crate::tower_site::{sixth_of, PLACES};
use crate::tower_stack::{self, stack};
use crate::tower_wreck::wreck;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The highest layer over the ground whose lamps stay lit as the crystal
/// falls (docs/dragon_design.md, 7.2).
const LIT_UP_TO: i32 = 12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One tower. All places are counted from the middle of the stage, the
/// layers from the bottom of the world.
#[derive(Clone, Debug)]
pub(crate) struct TowerBook {
  /// Its middle column.
  middle: (i32, i32),
  /// Its blocks when it is whole, after the blast, and after a blow at every
  /// sixth.
  looks: [PlacedCells; 3],
  /// Its lamps, as `TowerSite::lamps` gives them.
  lamps: Vec<(i32, [i32; 3])>,
  /// The containers that hold something at first.
  stocks: Vec<(BlockPos, ShipStock)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TowerBook {
  /// Works out the tower `number`, 0 to 3, in the blocks of `content`.
  ///
  /// # Panics
  ///
  /// When the stage has no such tower.
  pub(crate) fn of(number: usize, content: &Content) -> TowerBook {
    let (whole, stocks) = match number {
      0 => (archive(), tower_archive::STOCKS),
      1 => (fork(), tower_fork::STOCKS),
      2 => (garden(), tower_garden::STOCKS),
      3 => (stack(), tower_stack::STOCKS),
      _ => panic!("the stage has the towers 0 to 3, and not {number}"),
    };
    let (x, z, quarters) = PLACES[number];
    let foot = BlockPos::new(x, TOP, z);
    let ruins = [1, 2].map(|step| wreck(&whole, number, step));
    let [blown, struck] = ruins;
    let looks = [&whole, &blown, &struck].map(|cells| {
      StagePaint::placed(&cells.turned(quarters), foot, content)
    });
    let mut lamps: Vec<(i32, [i32; 3])> = whole
      .turned(quarters)
      .iter()
      .filter(|([_, h, _], role)| {
        *role == StageRole::Lamp && *h > LIT_UP_TO
      })
      .map(|([u, h, v], _)| (TOP + h, [u, h - FLOOR, v]))
      .collect();
    lamps.reverse();
    let stocks = stocks
      .iter()
      .map(|&([u, h, v], stock)| {
        let (u, v) = turn(u, v, quarters);
        (foot.add(u, h, v), stock)
      })
      .collect();
    TowerBook {
      middle: (x, z),
      looks,
      lamps,
      stocks,
    }
  }

  /// The blocks of the tower in `chunk` when it looks as `look` says, from
  /// above. The sixths count only after the blast.
  pub(crate) fn cells_in(
    &self,
    chunk: ChunkPos,
    look: TowerLook,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let [whole, blown, struck] = &self.looks;
    if !look.blown {
      return whole.in_chunk(chunk).to_vec();
    }
    let fell = |at: BlockPos| {
      let sixth = sixth_of(at.x - self.middle.0, at.z - self.middle.1);
      (look.struck >> sixth) & 1 == 1
    };
    let mut out = Vec::new();
    for (cells, down) in [(blown, false), (struck, true)] {
      let cells = cells.in_chunk(chunk).iter().copied();
      out.extend(cells.filter(|&(at, _)| fell(at) == down));
    }
    out.sort_by_key(|&(at, _)| from_above(at));
    out
  }

  /// The blocks in `cell` in the three looks that a column can have.
  pub(crate) fn ever_in(&self, cell: BlockPos) -> [Option<BlockStateId>; 3] {
    [0, 1, 2].map(|look: usize| self.looks[look].at(cell))
  }

  /// The lamps that go out as the crystal falls, from above.
  pub(crate) fn lamps(&self) -> &[(i32, [i32; 3])] {
    &self.lamps
  }

  /// The containers that hold something at first.
  pub(crate) fn stocks(&self) -> &[(BlockPos, ShipStock)] {
    &self.stocks
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
