//! The exit of the End: its cells are written by the generator, and
//! written again here into chunks that were saved before they existed
//! (R538).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockKind;
use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_gen::EndExit;
use haiku_world::{ChunkStatus, SetBlockFlags};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks between two looks at the exit. APPROX: one second.
const PERIOD: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: in the End, makes the exit portal stand when the four
  /// chunks it lies in are `Full` and its middle cell is not an End Portal.
  ///
  /// New chunks have the exit from generation. A chunk saved by an older
  /// version has the plain island, so the first time such a chunk is
  /// loaded the exit is written into it, with the same cells the
  /// generator writes (`EndExit`); the saved chunk then keeps it. A cell
  /// that a player changed is not looked at: the portal cells and the
  /// bedrock cannot be broken, so a missing middle cell means a chunk of
  /// the old kind. APPROX: R538 gives no rule for old chunks.
  pub(super) fn tick_end_exit(&mut self) {
    if self.dimension != DimensionId::End {
      return;
    }
    if !self.world.game_time.is_multiple_of(PERIOD) {
      return;
    }
    self.ensure_end_exit();
  }

  /// Writes the exit into the End now, when its chunks are `Full` and it
  /// is missing. Returns how many cells it wrote.
  pub(crate) fn ensure_end_exit(&mut self) -> u32 {
    let centre = EndExit::centre();
    let mut chunks: Vec<ChunkPos> = Vec::new();
    for p in EndExit::bedrock_cells()
      .into_iter()
      .chain(EndExit::portal_cells())
    {
      if !chunks.contains(&p.chunk()) {
        chunks.push(p.chunk());
      }
    }
    let loaded = chunks.iter().all(|c| {
      self
        .world
        .chunk(*c)
        .is_some_and(|ch| ch.status == ChunkStatus::Full)
    });
    if !loaded || self.is_end_portal(centre) {
      return 0;
    }
    let b = &self.world.content().blocks;
    let bedrock = b.default_state(BlockKind::Bedrock);
    let portal = b.default_state(BlockKind::EndPortal);
    let mut written = 0;
    let cells = EndExit::bedrock_cells()
      .into_iter()
      .map(|p| (p, bedrock))
      .chain(EndExit::portal_cells().into_iter().map(|p| (p, portal)));
    for (p, state) in cells {
      self
        .world
        .set_block(p, state, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("a loaded cell {p:?} refused: {e:?}"));
      written += 1;
    }
    written
  }

  /// Whether the cell holds an End Portal.
  fn is_end_portal(&self, p: BlockPos) -> bool {
    let content = self.world.content();
    let kind = self.world.block(p).map(|s| content.blocks.kind_of(s));
    kind == Some(BlockKind::EndPortal)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::Vec3;
  use haiku_world::SetBlockFlags;

  use super::super::stronghold_fixture::{
    go, is_kind, open, run, run_until, scratch,
  };
  use super::*;

  /// A cell beside the exit, outside its pillars, where a walker stands.
  fn beside() -> Vec3 {
    let at = EndExit::centre();
    Vec3::new(f64::from(at.x) + 3.5, f64::from(at.y), f64::from(at.z) + 3.5)
  }

  #[test]
  fn r538_the_end_has_an_exit_that_leaves_it() {
    let dir = scratch("end_exit");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    go(&mut session, beside());
    for p in EndExit::portal_cells() {
      assert!(is_kind(&session, p, BlockKind::EndPortal), "{p:?}");
    }
    for p in EndExit::bedrock_cells() {
      assert!(is_kind(&session, p, BlockKind::Bedrock), "{p:?}");
    }
    // He walks in from the side: the stone of the island beside it is as
    // high as the base, and the cells above the base are open.
    let at = EndExit::centre();
    let step = BlockPos::new(at.x + 2, at.y, at.z);
    assert!(is_kind(&session, step, BlockKind::Air), "open to walk in");
    session.player.body.pos = Vec3::new(
      f64::from(at.x) + 0.5,
      f64::from(at.y),
      f64::from(at.z) + 0.5,
    );
    run_until(&mut session, "the way out", None, |s| {
      s.dimension() == DimensionId::Overworld
    });
    run_until(&mut session, "the arrival", None, |s| !s.arriving());
    assert_eq!(session.dimension(), DimensionId::Overworld);
    session.close().expect("closes");
  }

  #[test]
  fn r538_a_chunk_saved_without_the_exit_gets_it_when_it_loads() {
    let dir = scratch("end_exit_old");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    go(&mut session, beside());
    // The chunks of an older version: the island, and nothing of the exit.
    let stone = session.world.content().blocks.default_state(
      BlockKind::Rock(haiku_content::RockKind::EndStone),
    );
    let exit = EndExit::bedrock_cells()
      .into_iter()
      .chain(EndExit::portal_cells());
    for p in exit {
      let state = if p.y < EndExit::centre().y {
        stone
      } else {
        haiku_content::BlockStateId::AIR
      };
      session
        .world
        .set_block(p, state, SetBlockFlags::RAW)
        .expect("loaded");
    }
    assert!(!is_kind(&session, EndExit::centre(), BlockKind::EndPortal));
    run(&mut session, 25);
    for p in EndExit::portal_cells() {
      assert!(is_kind(&session, p, BlockKind::EndPortal), "{p:?}");
    }
    for p in EndExit::bedrock_cells() {
      assert!(is_kind(&session, p, BlockKind::Bedrock), "{p:?}");
    }
    // A second look changes nothing.
    assert_eq!(session.ensure_end_exit(), 0);
    session.close().expect("closes");
  }
}
