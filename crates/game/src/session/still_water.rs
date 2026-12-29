//! The fluids that the generator left standing: how the session starts them
//! (R593).
//!
//! A cave that cuts an underground lake open leaves its water as it was,
//! with open sides, and no block changes there to start it. So the session
//! looks once at each chunk that begins to tick, new or loaded, and wakes
//! what has somewhere to go. A chunk that was unloaded is looked at again.
//!
//! So is one from which stones of the stage of the dragon were taken, and
//! those beside it (R644): a spring of the player's may have gone with them,
//! and what it fed would hang in the air for ever.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::ChunkPos;

use super::{nearest_first, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most chunks that are looked at in a tick. APPROX, our own: one look
/// takes some 0.1 ms, twice that in an ocean. A flight at 33 blocks a second
/// brings 2 to 3 new ones a tick, and a world that was just entered is
/// through after 8 seconds, the nearest chunks first.
const LOOKS_PER_TICK: usize = 4;

/// The way to each of the four chunks that share a side with one.
const SIDES: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Wakes the standing fluids of the chunks in `ticking` that have not been
  /// looked at since they were loaded, `LOOKS_PER_TICK` at a time.
  ///
  /// A chunk waits until the four beside it are `Full`, so that what flows
  /// over its border finds land there.
  pub(super) fn wake_still_fluids(&mut self, ticking: &[ChunkPos]) {
    let mut fresh: Vec<ChunkPos> = ticking
      .iter()
      .copied()
      .filter(|pos| !self.woken.contains(pos) && self.sides_full(*pos))
      .collect();
    if fresh.is_empty() {
      return;
    }
    nearest_first(&mut fresh, self.player_chunk());
    for pos in fresh.into_iter().take(LOOKS_PER_TICK) {
      self.world.wake_fluids(pos);
      self.woken.insert(pos);
    }
  }

  /// Has the fluids of the chunk `pos` and of the four beside it looked at
  /// once more: blocks were taken away in `pos` without an update of what is
  /// round them (R644).
  pub(super) fn look_at_fluids_anew(&mut self, pos: ChunkPos) {
    self.woken.remove(&pos);
    for (dx, dz) in SIDES {
      self.woken.remove(&ChunkPos::new(pos.x + dx, pos.z + dz));
    }
  }

  /// Whether the four chunks that share a side with `pos` are `Full`.
  fn sides_full(&self, pos: ChunkPos) -> bool {
    SIDES
      .iter()
      .all(|(dx, dz)| self.is_full(ChunkPos::new(pos.x + dx, pos.z + dz)))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content};
  use haiku_core::{BlockPos, DimensionHeights};
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::session::stronghold_fixture::{open, scratch};

  /// The chunk with the water.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// Loads an empty `Full` chunk at `pos`.
  fn load(session: &mut Session, pos: ChunkPos) {
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
  }

  #[test]
  fn r593_standing_water_is_woken_once_its_sides_are_there() {
    let dir = scratch("r593_wake");
    let mut session = open(&dir);
    let sides = [(1, 0), (-1, 0), (0, 1), (0, -1)];
    load(&mut session, HOME);
    let water =
      Content::get().blocks.default_state(BlockKind::Water);
    session
      .world
      .set_block(BlockPos::new(8, 100, 8), water, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let waiting = |session: &Session| session.world.scheduled_in(HOME).len();
    session.wake_still_fluids(&[HOME]);
    assert_eq!(waiting(&session), 0, "its sides are not there");
    for (x, z) in sides {
      load(&mut session, ChunkPos::new(x, z));
    }
    session.wake_still_fluids(&[HOME]);
    assert_eq!(waiting(&session), 1);
    // It is looked at once, and again after it was away.
    session.world.take_scheduled(HOME);
    session.wake_still_fluids(&[HOME]);
    assert_eq!(waiting(&session), 0);
    let gone = session.capture_unload(HOME);
    session.world.insert_chunk(gone.chunk);
    session.wake_still_fluids(&[HOME]);
    assert_eq!(waiting(&session), 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
