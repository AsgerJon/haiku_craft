//! Test helpers: a session on open ground of the stage of the dragon, with
//! the few chunks round the player alone, and a tick of what the fight needs
//! of a whole one (R645). Compiled for tests only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::Path;

use haiku_content::{BlockKind, Content, RockKind};
use haiku_core::{
  BlockPos, ChunkPos, ChunkRect, DimensionHeights, DimensionId, DragonAct,
  StoryTick, Tower, Vec3, CHUNK_WIDTH,
};
use haiku_gen::StagePlan;
use haiku_mobs::EntityStore;
use haiku_player::PlayerInput;
use haiku_save::LoadedChunk;
use haiku_world::{Chunk, ChunkStatus};

use super::stronghold_fixture::{open, stand};
use super::travel::block_feet;
use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Where he stands in these tests, in blocks east and south of the middle:
/// flat ground on which nothing stands, 20 blocks and more from every way,
/// tower and hill, so that it is the same with the plan of the stage as with
/// the stand-in for it.
const SPOT: (i32, i32) = (60, 8);

/// The chunks round him that are there, to each side: more than 32 blocks,
/// so that nobody is thrown out of them.
const REACH: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The place in which he stands in these tests.
pub(super) fn spot(session: &Session) -> Vec3 {
  let (east, south) = SPOT;
  block_feet(session.generator.stage_plan().middle().add(east, 0, south))
}

/// The chunk at `pos` as a file holds it: `Full`, with the top layer of the
/// island in it and nothing else.
fn bare_ground(plan: &StagePlan, pos: ChunkPos) -> LoadedChunk {
  let c = Content::get();
  let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
  let mut chunk = Chunk::new(pos, DimensionHeights::END);
  for lz in 0..CHUNK_WIDTH as u8 {
    for lx in 0..CHUNK_WIDTH as u8 {
      let BlockPos { x, z, .. } = pos.block(lx, 0, lz);
      if let Some(feet) = plan.ground(x, z) {
        chunk.set_raw(lx, feet - 1, lz, stone, c);
      }
    }
  }
  chunk.status = ChunkStatus::Full;
  chunk.dirty = false;
  LoadedChunk {
    chunk,
    block_entities: Vec::new(),
    ticks: Vec::new(),
    entity_blob: EntityStore::new(c).encode_ids(&[]),
    unknown: Vec::new(),
  }
}

/// The chunks round `spot`.
fn land_round(session: &Session) -> Vec<ChunkPos> {
  let middle = BlockPos::containing(spot(session)).chunk();
  ChunkRect::around(middle, REACH).positions().collect()
}

/// Puts the ground round `spot` into the world, as far as it is not there.
pub(super) fn lay_ground(session: &mut Session) {
  let plan = session.generator.stage_plan();
  for pos in land_round(session) {
    if session.world.chunk(pos).is_none() {
      let loaded = bare_ground(&plan, pos);
      session.adopt(loaded).expect("the chunk is taken in");
    }
  }
}

/// A session in the End on a new world under `dir`, in which the act `act`
/// of the story begins and he stands at `spot`. From `LockBreaks` on the
/// towers are down. No creature comes by itself.
pub(super) fn on_the_stage(dir: &Path, act: DragonAct) -> Session {
  let mut session = open(dir);
  session
    .switch_dimension(DimensionId::End)
    .expect("the End opens");
  session.world.rules.spawn_mobs = false;
  let story = &mut session.level.dragon;
  story.act = act;
  story.clock = 0;
  if act >= DragonAct::LockBreaks {
    story.towers = [Tower::DOWN; 4];
  }
  lay_ground(&mut session);
  let feet = spot(&session);
  stand(&mut session, feet);
  session.resume_fight();
  session
}

/// The part of a tick that the fight needs, in its order: the clocks of the
/// record, his step with `input`, the entities round him, and the dragon. No
/// land is asked for: a whole tick on the stage wants more than 1,300
/// chunks.
pub(super) fn fight_tick(session: &mut Session, input: &PlayerInput) {
  let now = StoryTick {
    on_stage: session.is_on_stage(),
    left_platform: true,
    sees_her: session.sees_her(),
    landed: false,
  };
  session.level.dragon.tick(now);
  let land = land_round(session);
  session.tick_player(input, &land);
  session.tick_entities(&land);
  session.tick_dragon(input);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
