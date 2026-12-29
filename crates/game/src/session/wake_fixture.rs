//! Test helpers: a game whose player stands in the bath of the dream, with
//! the beds that a test gives him (R620). Compiled for tests only.
//!
//! No tick of the session runs here, only that of the bath, so no land is
//! made round it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Duration;

use haiku_content::{BlockKind, Content};
use haiku_core::{BlockPos, DimensionId};
use haiku_player::{Home, RespawnPoint};
use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

use super::menu_tests::{game_in, world_of};
use super::stronghold_fixture::stand;
use super::travel::block_feet;
use crate::dream_trip::DreamTrip;
use crate::game::Game;
use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A cell of the water of the bath (docs/aether_design.md, 3.3).
pub(crate) const BATH: BlockPos = BlockPos::new(7, 212, -4);

/// More ticks than the bath needs until its screen opens.
const OPENS_WITHIN: u32 = 70;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The head of the bed `index` of `bather`, 100 blocks from the next one.
fn head(index: usize) -> BlockPos {
  BlockPos::new(100 * index as i32 + 100, 64, 0)
}

/// The place of that bed.
pub(crate) fn bed(index: usize) -> WakeAt {
  WakeAt::Home(DimensionId::Overworld, head(index))
}

/// A game whose player stands in the bath in his dream number `dreams`,
/// with `beds` beds, the first of them his respawn point. No screen is open.
pub(crate) fn bather(tag: &str, beds: usize, dreams: u32) -> Game {
  let mut game = game_in(tag);
  let session = world_of(&mut game);
  session
    .switch_dimension(DimensionId::Aether)
    .expect("the dream opens");
  let homes = |index: usize| RespawnPoint::bed(head(index), 0.0);
  session.player.respawn = (beds > 0).then(|| homes(0));
  // The first one last, so that it is the one he used last.
  for index in (0..beds).rev() {
    let point = homes(index);
    session.player.homes.note(Home { point, day: None });
  }
  session.level.dream.dreams = dreams;
  let heights = DimensionId::Aether.dimension_type().heights;
  let mut chunk = Chunk::new(BATH.chunk(), heights);
  chunk.status = ChunkStatus::Full;
  session.world.insert_chunk(chunk);
  let water = Content::get().blocks.default_state(BlockKind::Water);
  session
    .world
    .set_block(BATH, water, SetBlockFlags::RAW)
    .expect("the chunk is loaded");
  stand(session, block_feet(BATH));
  game
}

/// Has his file come from an older version, which knew one bed only.
pub(crate) fn from_older_file(game: &mut Game) {
  world_of(game).player.homes.older = true;
}

/// Lets him stand in the bath for `ticks` ticks.
pub(crate) fn bathe(game: &mut Game, ticks: u32) {
  for _ in 0..ticks {
    let session = world_of(game);
    stand(session, block_feet(BATH));
    session.tick_bath().expect("nothing is saved");
    game.sync_wake();
  }
}

/// Lets him stand in the bath until its screen opens, and returns after how
/// many ticks it did.
///
/// # Panics
///
/// When it does not open.
pub(crate) fn bathe_until_open(game: &mut Game) -> u32 {
  for ticks in 1..=OPENS_WITHIN {
    bathe(game, 1);
    if game.dream_sky().is_some() {
      return ticks;
    }
  }
  panic!("the screen of the bath does not open");
}

/// Sets him out of the water for a tick.
pub(crate) fn step_out(game: &mut Game) {
  let session = world_of(game);
  stand(session, block_feet(BATH.add(0, 5, 0)));
  session.tick_bath().expect("nothing is saved");
  game.sync_wake();
}

/// Lets `seconds` go by for all that moves on a screen.
pub(crate) fn wait(game: &mut Game, seconds: f32) {
  game.started -= Duration::from_secs_f32(seconds);
}

/// The place that he is on his way to, once the trip home is asked for.
pub(crate) fn trip_home(game: &Game) -> Option<WakeAt> {
  match game.session()?.dream_trip {
    Some(DreamTrip::Home(at)) => Some(at),
    _ => None,
  }
}

/// How many sounds were asked for so far.
pub(crate) fn heard(game: &Game) -> u64 {
  game.session().expect("a world is open").sound_count
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
