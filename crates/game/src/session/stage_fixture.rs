//! Test helpers: a session on the stage of the dragon with a few of its
//! chunks, so that a test does not wait for 300 of them (R644). Compiled for
//! tests only.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::Path;

use haiku_content::{BlockKind, BlockStateId, Content, ItemKind};
use haiku_core::{
  BlockPos, ChunkPos, ChunkRect, DimensionHeights, DimensionId, DragonAct,
  Vec3, SECTION_VOLUME,
};
use haiku_gen::{StagePlan, TowerSite};
use haiku_items::{BlockEntity, Container, ItemStack};
use haiku_mobs::EntityStore;
use haiku_player::PlayerInput;
use haiku_save::LoadedChunk;
use haiku_world::{Chunk, ChunkStatus, Section, SetBlockFlags};

use super::stronghold_fixture::{open, stand};
use super::travel::block_feet;
use super::Session;
use crate::chunk_budget::ChunkBudget;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A session in the End, on a new world under `dir`, with no land loaded,
/// and the plan of its stage. No creature comes by itself.
pub(super) fn in_the_end(dir: &Path) -> (Session, StagePlan) {
  let mut session = open(dir);
  session
    .switch_dimension(DimensionId::End)
    .expect("the End opens");
  session.world.rules.spawn_mobs = false;
  let plan = session.generator.stage_plan();
  (session, plan)
}

/// The chunk at `pos` as a file holds it: `Full`, with nothing in it but
/// the blocks `cells` and the contents `held`.
pub(super) fn saved(
  pos: ChunkPos,
  cells: &[(BlockPos, BlockStateId)],
  held: Vec<(BlockPos, BlockEntity)>,
) -> LoadedChunk {
  let mut chunk = Chunk::new(pos, DimensionHeights::END);
  for (at, state) in cells {
    let (lx, lz) = (at.x - pos.min_block_x(), at.z - pos.min_block_z());
    chunk.set_raw(lx as u8, at.y, lz as u8, *state, Content::get());
  }
  chunk.status = ChunkStatus::Full;
  chunk.dirty = false;
  LoadedChunk {
    chunk,
    block_entities: held,
    ticks: Vec::new(),
    entity_blob: EntityStore::new(Content::get()).encode_ids(&[]),
    unknown: Vec::new(),
  }
}

/// Reads the bare chunks `land` from their files, as far as they are not
/// loaded yet. While the stage stands it is raised in them.
pub(super) fn load(
  session: &mut Session,
  land: impl IntoIterator<Item = ChunkPos>,
) {
  for pos in land {
    if session.world.chunk(pos).is_none() {
      let loaded = saved(pos, &[], Vec::new());
      session.adopt(loaded).expect("the chunk is taken in");
    }
  }
}

/// Unloads the chunk at `pos` and reads it again, as for one who goes away
/// and comes back.
pub(super) fn go_and_come(session: &mut Session, pos: ChunkPos) {
  let captures = session.unload_chunk(pos).into_iter().collect();
  session.save.queue_unloaded(captures);
  read(session, pos);
}

/// Reads the saved chunk at `pos`, which is not loaded.
pub(super) fn read(session: &mut Session, pos: ChunkPos) {
  session
    .fill_missing(pos, 0, &mut ChunkBudget::unlimited())
    .expect("the chunk reads");
  assert!(session.is_full(pos), "{pos:?} was never saved");
}

/// A chest with one item of `kind` in it.
pub(super) fn chest_with(kind: ItemKind) -> BlockEntity {
  let mut chest = Container::new(27);
  *chest.slot_mut(4) = Some(ItemStack::of(kind, 1, Content::get()));
  BlockEntity::Chest(chest)
}

/// The kinds of `stacks`, in their order.
pub(super) fn kinds(stacks: &[ItemStack]) -> Vec<ItemKind> {
  let c = Content::get();
  stacks.iter().map(|stack| stack.def(c).kind).collect()
}

/// A session beside the glass of the tower `tower`, whose four chunks are
/// loaded and hold it whole, and its site. She circles.
pub(super) fn at_the_glass(
  dir: &Path,
  tower: usize,
) -> (Session, TowerSite) {
  let (mut session, plan) = in_the_end(dir);
  let site = plan.tower(tower);
  session.level.dragon.act = DragonAct::Circling;
  session.story.act = DragonAct::Circling;
  load(&mut session, site.chunks());
  let feet = rim(&site);
  stand(&mut session, feet);
  (session, site)
}

/// The feet of one who stands on the rim of the glass of the tower at
/// `site`, east of it.
pub(super) fn rim(site: &TowerSite) -> Vec3 {
  let glass = site.glass();
  let z = site.floor().z;
  block_feet(BlockPos::new(glass.hi[0] + 1, glass.hi[1] + 1, z))
}

/// The chunks within `reach` chunks of the one that holds `at`.
pub(super) fn round(
  at: BlockPos,
  reach: i32,
) -> impl Iterator<Item = ChunkPos> {
  ChunkRect::around(at.chunk(), reach).positions()
}

/// The chunks of the stage in which the tower `tower` has stones or rubble.
pub(super) fn land_of(plan: &StagePlan, tower: usize) -> Vec<ChunkPos> {
  let chunks = plan.chunks().into_iter();
  chunks
    .filter(|pos| plan.tower_of(*pos) == Some(tower))
    .collect()
}

/// Goes on to the act `act` as a clock or a hit would: its own clock is at
/// 0, and the next tick lets happen what it brings.
pub(super) fn begin(session: &mut Session, act: DragonAct) {
  session.level.dragon.act = act;
  session.level.dragon.clock = 0;
}

/// Runs the part of a tick that is of the story, its clocks, the stones and
/// a step of the player with `input`, and settles the light. No land is
/// asked for: a whole tick on the stage wants more than 1,300 chunks.
pub(super) fn story_tick(session: &mut Session, input: &PlayerInput) {
  session.tick_story();
  session.tick_stones();
  if session.hangs() || session.arriving() {
    session.player.body.prev_pos = session.player.body.pos;
  } else {
    session.guide_fall();
    session.lead_throw();
    session.catch_in_the_void();
    session.tick_player(input, &[]);
  }
  session.world.process_light(usize::MAX);
}

/// Runs `story_tick` with no input `ticks` times.
pub(super) fn story_ticks(session: &mut Session, ticks: u32) {
  for _ in 0..ticks {
    story_tick(session, &PlayerInput::default());
  }
}

/// Panics unless the same chunks are loaded in `a` and `b`, with the same
/// blocks and the same light in every cell.
pub(super) fn assert_same_land(a: &Session, b: &Session, what: &str) {
  let land = a.world.chunk_positions();
  assert_eq!(land, b.world.chunk_positions(), "{what}");
  let name = |state: BlockStateId| Content::get().blocks.describe(state);
  for pos in land {
    let one = a.world.chunk(pos).expect("it is listed");
    let other = b.world.chunk(pos).expect("it is listed");
    for si in 0..one.section_count() {
      let (s, t) = (one.section(si), other.section(si));
      for i in 0..SECTION_VOLUME {
        let (now, want) = (s.get(i), t.get(i));
        let at = || format!("{what}: {pos:?}, section {si}, cell {i}");
        assert!(now == want, "{}: {}, not {}", at(), name(now), name(want));
        let light = |of: &Section| {
          (of.block_light().get(i), of.sky_light().get(i))
        };
        let lights = (light(s), light(t));
        assert!(lights.0 == lights.1, "{}: {lights:?}", at());
      }
    }
  }
}

/// Panics when the contents of a container hang on a cell that holds none.
pub(super) fn nothing_hangs(session: &Session) {
  for at in session.block_entities.positions() {
    let kind = kind(session, at);
    let holds = kind.is_chest()
      || matches!(
        kind,
        BlockKind::Barrel | BlockKind::Furnace | BlockKind::Lectern
      );
    let entity = session.block_entities.get(at);
    assert!(holds, "{entity:?} hangs on {kind:?} at {at:?}");
  }
}

/// The kind of the block at `at`, whose chunk is loaded.
pub(super) fn kind(session: &Session, at: BlockPos) -> BlockKind {
  let state = session.world.block(at).expect("the chunk is loaded");
  Content::get().blocks.kind_of(state)
}

/// Writes the block of `kind` at `at`, without light or neighbours.
pub(super) fn put(session: &mut Session, at: BlockPos, kind: BlockKind) {
  let state = Content::get().blocks.default_state(kind);
  session
    .world
    .set_block(at, state, SetBlockFlags::RAW)
    .expect("the chunk is loaded");
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
