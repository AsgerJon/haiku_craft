//! StageBook: the whole stage worked out once, block by block
//! (docs/dragon_design.md, 14.3; R643).
//!
//! The stage is the same in every world but for its place, so one book does
//! for all of them. Its places are counted from the middle of the stage, the
//! layers from the bottom of the world.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeSet, HashMap};
use std::sync::OnceLock;

use haiku_content::{BlockKind, BlockStateId, Content, RockKind};
use haiku_core::{BlockPos, ChunkPos, CHUNK_WIDTH};

use crate::placed_cells::PlacedCells;
use crate::stage_cells::StageCells;
use crate::stage_island::{belly, crest, dress, GATES, TOP};
use crate::stage_paint::StagePaint;
use crate::stage_role::StageRole;
use crate::tower_book::TowerBook;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks from the middle of the stage in which rock can lie: 160 blocks
/// to each side, and it reaches 145.
const REACH_CHUNKS: i32 = 10;

/// The columns of a chunk.
const COLUMNS: usize = (CHUNK_WIDTH * CHUNK_WIDTH) as usize;

/// The one book behind `StageBook::get`.
static BOOK: OnceLock<StageBook> = OnceLock::new();

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stage, block by block, in the states of the one catalog.
#[derive(Debug)]
pub(crate) struct StageBook {
  /// The lowest and the highest layer of rock of each column of a chunk, by
  /// z and then by x; only of chunks that have rock.
  rock: HashMap<ChunkPos, Vec<Option<(i32, i32)>>>,
  /// Every chunk that has rock or that a lamp on it can reach, in order.
  reached: BTreeSet<ChunkPos>,
  /// What stands on the island, without its towers and without the portal
  /// cells that are in `gates`.
  dress: PlacedCells,
  /// The portal cells of the old gate, and those of the gate to the harbour.
  gates: [PlacedCells; 2],
  /// The four towers.
  towers: [TowerBook; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The rock of `chunk`, or `None` when it has none.
fn rock_of(chunk: ChunkPos) -> Option<Vec<Option<(i32, i32)>>> {
  let (x0, z0) = (chunk.min_block_x(), chunk.min_block_z());
  let mut columns = Vec::with_capacity(COLUMNS);
  for z in z0..z0 + CHUNK_WIDTH {
    for x in x0..x0 + CHUNK_WIDTH {
      columns.push(crest(x, z).map(|high| (belly(x, z), high)));
    }
  }
  columns.iter().any(Option::is_some).then_some(columns)
}

/// `chunk` and those round it that a lamp on its rock can reach, 15 blocks
/// from a column.
fn lit_from(
  chunk: ChunkPos,
  columns: &[Option<(i32, i32)>],
) -> BTreeSet<ChunkPos> {
  // Which side a column reaches along one axis: a lamp in the first row of a
  // chunk ends in the last one, a lamp in any other row lights the next.
  let sides = |place: i32| {
    let before = place < CHUNK_WIDTH - 1;
    let after = place > 0;
    [(-1, before), (0, true), (1, after)]
  };
  let mut out = BTreeSet::new();
  for (place, rock) in (0..).zip(columns) {
    if rock.is_none() {
      continue;
    }
    for (dz, along_z) in sides(place / CHUNK_WIDTH) {
      for (dx, along_x) in sides(place % CHUNK_WIDTH) {
        if along_x && along_z {
          out.insert(ChunkPos::new(chunk.x + dx, chunk.z + dz));
        }
      }
    }
  }
  out
}

impl StageBook {
  /// The book. It is worked out on the first call.
  pub(crate) fn get() -> &'static StageBook {
    BOOK.get_or_init(|| StageBook::built(Content::get()))
  }

  /// Whether it was worked out already (`EndPlans`).
  pub(crate) fn is_there() -> bool {
    BOOK.get().is_some()
  }

  /// Works the stage out in the blocks of `content`.
  fn built(content: &Content) -> StageBook {
    let mut rock = HashMap::new();
    let mut reached = BTreeSet::new();
    for z in -REACH_CHUNKS..REACH_CHUNKS {
      for x in -REACH_CHUNKS..REACH_CHUNKS {
        let chunk = ChunkPos::new(x, z);
        if let Some(columns) = rock_of(chunk) {
          reached.extend(lit_from(chunk, &columns));
          rock.insert(chunk, columns);
        }
      }
    }
    let mut dressed = StageCells::default();
    let mut gates = [StageCells::default(), StageCells::default()];
    for ([x, h, z], role) in dress().iter() {
      // The gate home is always there, the two others when they are asked
      // for.
      let gate = GATES[1..].iter().position(|&(east, south)| {
        (x - east).abs() <= 1 && (z - south).abs() <= 1
      });
      match gate {
        Some(gate) if role == StageRole::Portal => {
          gates[gate].put(x, h, z, role);
        }
        _ => dressed.put(x, h, z, role),
      }
    }
    let foot = BlockPos::new(0, TOP, 0);
    let placed = |cells: &StageCells| {
      StagePaint::placed(cells, foot, content)
    };
    StageBook {
      rock,
      reached,
      dress: placed(&dressed),
      gates: [placed(&gates[0]), placed(&gates[1])],
      towers: [0, 1, 2, 3].map(|number| TowerBook::of(number, content)),
    }
  }

  /// Every chunk that has rock or that a lamp on it can reach, in order.
  pub(crate) fn reached(&self) -> &BTreeSet<ChunkPos> {
    &self.reached
  }

  /// The rock of the columns of `chunk`, by z and then by x: the lowest and
  /// the highest layer of each; empty for a chunk without rock.
  pub(crate) fn rock_in(&self, chunk: ChunkPos) -> &[Option<(i32, i32)>] {
    let columns = self.rock.get(&chunk);
    columns.map_or(&[][..], |columns| columns.as_slice())
  }

  /// The rock of the column (`x`, `z`), or `None` beside the island.
  pub(crate) fn rock_at(&self, x: i32, z: i32) -> Option<(i32, i32)> {
    let chunk = BlockPos::new(x, TOP, z).chunk();
    let row = z.rem_euclid(CHUNK_WIDTH) * CHUNK_WIDTH;
    let place = (row + x.rem_euclid(CHUNK_WIDTH)) as usize;
    self.rock_in(chunk).get(place).copied().flatten()
  }

  /// What stands on the island, without towers and gates.
  pub(crate) fn dress(&self) -> &PlacedCells {
    &self.dress
  }

  /// The portal cells of the old gate, and those of the gate to the harbour.
  pub(crate) fn gates(&self) -> &[PlacedCells; 2] {
    &self.gates
  }

  /// The tower `number`.
  ///
  /// # Panics
  ///
  /// When the stage has no such tower.
  pub(crate) fn tower(&self, number: usize) -> &TowerBook {
    &self.towers[number]
  }

  /// All four towers.
  pub(crate) fn towers(&self) -> &[TowerBook; 4] {
    &self.towers
  }

  /// The block in `cell` when no tower and nothing on the island is there:
  /// rock or air.
  pub(crate) fn bare(&self, cell: BlockPos, c: &Content) -> BlockStateId {
    let rock = self.rock_at(cell.x, cell.z);
    if rock.is_some_and(|(low, high)| (low..=high).contains(&cell.y)) {
      c.blocks.default_state(BlockKind::Rock(RockKind::EndStone))
    } else {
      BlockStateId::AIR
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r643_the_chunks_of_the_stage_are_as_many_as_in_the_design() {
    let book = StageBook::get();
    assert_eq!(book.rock.len(), 248, "chunks with rock");
    assert_eq!(book.reached().len(), 323, "and those that a lamp reaches");
    assert!(book.rock.keys().all(|chunk| book.reached().contains(chunk)));
  }

  #[test]
  fn r643_a_lamp_in_the_first_row_does_not_reach_the_chunk_behind() {
    let mut columns = vec![None; COLUMNS];
    columns[0] = Some((190, 199));
    let chunk = ChunkPos::new(4, 4);
    let lit = lit_from(chunk, &columns);
    // 15 blocks to the south east end in the last row of the chunk itself.
    let north_west = [(3, 3), (3, 4), (4, 3), (4, 4)];
    let want = north_west.map(|(x, z)| ChunkPos::new(x, z));
    assert_eq!(lit, BTreeSet::from(want));
  }
}
