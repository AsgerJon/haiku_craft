//! NavTable: the way finding facts of every block state (R574).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::sync::LazyLock;

use haiku_content::{BlockStateId, Content};

use crate::nav_block::NavBlock;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The table of the one catalog, made at the first search.
static TABLE: LazyLock<NavTable> = LazyLock::new(NavTable::build);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One `NavBlock` for each block state, by the index of the state. A search
/// looks at thousands of cells, and reads one row for each.
#[derive(Debug)]
pub(crate) struct NavTable {
  /// The rows, in the order of the state ids.
  rows: Vec<NavBlock>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl NavTable {
  /// The table of the catalog (`Content::get`).
  pub(crate) fn get() -> &'static NavTable {
    &TABLE
  }

  /// Works out the row of every state.
  fn build() -> NavTable {
    let blocks = &Content::get().blocks;
    let rows = (0..blocks.state_count())
      .map(|index| {
        let id = u16::try_from(index).expect("the states fit a u16");
        NavBlock::of_state(blocks, BlockStateId(id))
      })
      .collect();
    NavTable { rows }
  }

  /// The row of the state `s`.
  ///
  /// # Panics
  ///
  /// When `s` is not a registered state.
  pub(crate) fn row(&self, s: BlockStateId) -> NavBlock {
    self.rows[s.index()]
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
