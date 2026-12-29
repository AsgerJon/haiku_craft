//! The land around the player (R584): how the session finds out what there
//! is to do for it, what the terrain workers do of that, and how what they
//! made comes home.
//!
//! WHAT THERE IS TO DO. Nothing here looks at every loaded chunk in every
//! tick. The world notes each chunk that comes, goes or changes its status,
//! and `note_moves` puts it and its neighbours on the lists of `LandWork`.
//! What is missing and what is too far follow from the chunk that the
//! player is in, so `survey` works them out when he enters another one.
//!
//! TWO PLACES. Aboard an End ship his blocks lie in the docks, and the land
//! goes by before him (R605). So the load radius lies round the chunk of
//! the land that he is seen in (`Session::land_chunk`), and what else has to
//! stay loaded is a list of rectangles (`Session::kept_rects`): the docks
//! of the ships in range among them.
//!
//! DECORATING. A region is the nine chunks around one that is ready to
//! decorate. It is taken out of the world, so a worker owns it and no lock
//! is needed, and put back when it is decorated.
//!
//! WHY NOTHING THAT TICKS OR IS DRAWN LEAVES THE WORLD. A chunk becomes
//! `Full` only when its eight neighbours are `Decorated` or `Full`
//! (`ready_to_finish`), and no chunk ever goes back to `Terrain`. So a
//! `Terrain` chunk has no `Full` neighbour. The middle of a region is
//! `Terrain` (`ready_to_decorate`), so none of the nine is `Full`, and
//! only `Full` chunks tick, are lit, are drawn and are asked for by the
//! rules of the game. One case breaks the first sentence: a chunk whose
//! record is lost, by a crash between two writes or a damaged file, is
//! made anew as `Terrain` among `Full` neighbours. `lend_ready` finds it,
//! and its region stays here.
//!
//! WHAT THE REST SEES OF IT. A lent chunk reads as not loaded. A `Full`
//! chunk that borders one, two chunks from the middle, sees over its edge
//! what it sees at the edge of the loaded land. The player never does,
//! since no chunk beside his own is lent (`HERE_RING`, `take_decorated`).
//! What stands in a lent chunk stays with the session, and the chunk counts
//! as live (`Session::within`), so the hostile creatures in it are not
//! removed as those outside the simulation distance are.
//!
//! WHAT IS OUT AT ONCE. Two regions never overlap, because a region is
//! taken only when its nine chunks are in the world. The order in which
//! the chunks are decorated was never fixed: a budget of time decided it.
//! Now the workers do too, so blocks near chunk borders may differ from
//! run to run as they did before (R572, the known gap of generation).
//!
//! SAVED LAND. The main thread reads the bytes of a chunk, since the save
//! writes the same files, and a worker decodes them. The chunk is not in
//! the world meanwhile, so nobody can change it, and no newer record of it
//! can come up.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::time::Instant;

use haiku_core::{ChunkPos, ChunkRect};
use haiku_save::{ChunkRead, StoredChunk};
use haiku_world::ChunkRegion;

use super::{
  Session, CATCH_UP_RING, LEAVING_LIMIT, LIGHT_STEPS_PER_TICK,
  NEIGHBOUR_RADIUS, UNLOAD_SLACK,
};
use crate::chunk_budget::ChunkBudget;
use crate::game_error::GameError;
use crate::land_order::{square, LandOrder};
use crate::land_work::LandView;
use crate::new_land::NewLand;
use crate::perf_counter::Counter;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance from the player's chunk, in chunks, up to which this
/// thread decorates a chunk itself. A region reaches one chunk out from
/// its middle, so the player's chunk and its eight neighbours, all that he
/// can touch, are never lent. They are also the ones he waits for: nine
/// middles so close to each other would go out one after another, a tick
/// each.
const HERE_RING: i32 = CATCH_UP_RING + NEIGHBOUR_RADIUS;

/// The regions that may be out for each worker. APPROX: our own. A region
/// takes 5 to 12 ms, so six keep a worker busy until the next tick, 50 ms
/// later. What waits is not lost to a save: a recall takes it back
/// untouched.
const REGIONS_PER_WORKER: usize = 6;

/// The chunks that may be asked for at once for each worker, new ones and
/// saved ones. APPROX: our own. A worker has done them after some 60 ms,
/// so it does not run dry before the next tick, and what is asked of it is
/// never long out of date: a player who turns, or is set down elsewhere,
/// has the land around him begun a tick or two later.
const ASKED_PER_WORKER: usize = 32;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Whether the workers decorate land and decode saved chunks. They do
  /// under a chunk budget. With none, as in a headless run, the workers
  /// make bare terrain only, and each tick does all that is ready itself,
  /// however fast they are.
  fn hands_out(&self) -> bool {
    self.chunk_budget.is_some()
  }

  /// The order in which land is made for a player who is seen in the land
  /// chunk `centre`, for a respawn that waits, and for the docks of the End
  /// ships in range. Aboard a ship under way he goes where she goes, so her
  /// speed counts with his (R605).
  pub(super) fn land_order(&self, centre: ChunkPos) -> LandOrder {
    let mut places = vec![centre];
    if self.pending_respawn {
      places.extend(self.respawn_centres());
    }
    places.extend(self.shown_docks().map(|docks| docks.middle()));
    if self.in_docks() {
      places.push(self.player_chunk());
    }
    let speed = self.player.body.velocity + self.eye_drift().speed();
    LandOrder::new(places, speed)
  }

  /// Puts the chunks that changed since the last call on the lists of what
  /// there is to do, with their neighbours.
  ///
  /// Every step that reads the lists calls this first, since the step
  /// before it may have changed chunks. With no change it costs nothing.
  pub(super) fn note_moves(&mut self) {
    for pos in self.world.take_moved() {
      if self.world.chunk(pos).is_none() {
        // A chunk of the view that went away is missing now, but one that
        // a worker decorates is not.
        if self.work.in_view(pos) && !self.lent.contains(&pos) {
          self.work.view = None;
        }
        continue;
      }
      for beside in nine_around(pos) {
        if let Some(chunk) = self.world.chunk(beside) {
          self.work.look_at(beside, chunk.status);
        }
      }
      if self.work.view.as_ref().is_some_and(|view| is_far(view, pos)) {
        self.work.far.push(pos);
      }
    }
  }

  /// Works out anew which chunks are missing and which are too far, when
  /// the player has entered another chunk, the load radius `reach` has
  /// changed, or other land has to stay loaded than before (`kept_rects`):
  /// a respawn has begun or ended, or an End ship has come into range.
  pub(super) fn survey(&mut self, centre: ChunkPos, reach: i32) {
    self.note_moves();
    let view: LandView = (centre, reach, self.kept_rects());
    if self.work.view.as_ref() == Some(&view) {
      return;
    }
    let kept = view.2.iter().flat_map(ChunkRect::positions);
    let missing = square(centre, reach)
      .chain(kept)
      .filter(|pos| self.is_missing(*pos));
    let mut missing = self.land_order(centre).sorted(missing);
    missing.reverse();
    let mut far = self.world.chunks_beyond(centre, reach + UNLOAD_SLACK);
    far.retain(|pos| is_far(&view, *pos));
    self.work.missing = missing;
    self.work.far = far;
    self.work.view = Some(view);
  }

  /// Takes the chunks that the workers have finished, as far as `budget`
  /// allows, and puts those into the world that lie inside the load radius
  /// `reach` or are kept (`kept_rects`).
  ///
  /// # Errors
  ///
  /// As `take_land`.
  ///
  /// # Panics
  ///
  /// When a worker has stopped.
  pub(super) fn take_finished(
    &mut self,
    centre: ChunkPos,
    reach: i32,
    budget: &mut ChunkBudget,
  ) -> Result<(), GameError> {
    budget.begin_step();
    while budget.allows() {
      let Some(land) = self.loader.next_land() else {
        break;
      };
      self.take_land(land, centre, reach)?;
    }
    Ok(())
  }

  /// Puts one chunk of a worker into the world, or drops it when it lies
  /// beyond the load radius `reach` by now and nothing keeps it.
  /// One within `UNLOAD_SLACK` of the radius is dropped too: the slack
  /// keeps chunks, and never loads one (lag stage 24).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a damaged record cannot be kept in the
  /// quarantine file.
  pub(super) fn take_land(
    &mut self,
    land: NewLand,
    centre: ChunkPos,
    reach: i32,
  ) -> Result<(), GameError> {
    let pos = land.pos();
    self.pending.remove(&pos);
    let is_kept = |rect: &ChunkRect| rect.contains(pos);
    if pos.chebyshev(centre) > reach
      && !self.kept_rects().iter().any(is_kept)
    {
      return Ok(());
    }
    match land {
      NewLand::Made(chunk) => {
        self.world.insert_terrain(*chunk);
        self.perf.add(Counter::ChunksLoaded, 1);
        Ok(())
      }
      NewLand::Read { mut loaded, asked } => {
        // The ticks of a chunk move along with the world until it is in.
        let late = self.world.game_time - asked;
        for tick in &mut loaded.ticks {
          tick.due += late;
        }
        self.adopt(*loaded)
      }
      NewLand::Bad { stored, reason } => self.refuse(&stored, &reason),
    }
  }

  /// Loads each missing chunk in the load radius from the save, or asks
  /// a worker for it, in the order of `land_order`, as far as `budget`
  /// allows and the workers have room.
  ///
  /// Each read of the save is one item of the budget, whether it finds
  /// the chunk or not. A position that is not reached stays on the list
  /// for the next tick (lag stage 24).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a read fails, and as `take_land`.
  pub(super) fn fill_missing(
    &mut self,
    centre: ChunkPos,
    reach: i32,
    budget: &mut ChunkBudget,
  ) -> Result<(), GameError> {
    self.survey(centre, reach);
    let most = if self.hands_out() {
      self.loader.threads() * ASKED_PER_WORKER
    } else {
      usize::MAX
    };
    budget.begin_step();
    while let Some(pos) = self.work.missing.pop() {
      if !self.is_missing(pos) {
        continue;
      }
      if self.loader.asked() >= most || !budget.allows() {
        self.work.missing.push(pos);
        break;
      }
      self.fetch(pos)?;
    }
    self.pass_on_notices();
    Ok(())
  }

  /// Whether nobody has the chunk at `pos`: it is not loaded, not asked of
  /// a worker, and not lent to one (R584).
  pub(super) fn is_missing(&self, pos: ChunkPos) -> bool {
    self.world.chunk(pos).is_none()
      && !self.pending.contains(&pos)
      && !self.lent.contains(&pos)
  }

  /// Reads the missing chunk at `pos` from the save, or asks a worker for
  /// its terrain when it was never saved. The bytes of a saved chunk go to
  /// a worker too, when there is work for them (`hands_out`).
  fn fetch(&mut self, pos: ChunkPos) -> Result<(), GameError> {
    let now = self.world.game_time;
    let read = self.save.read_chunk(pos, now).map_err(GameError::Save)?;
    let stored = match read {
      ChunkRead::Missing => {
        self.request(pos);
        return Ok(());
      }
      ChunkRead::Waiting(loaded) => return self.adopt(*loaded),
      ChunkRead::Stored(stored) => stored,
    };
    if self.hands_out() {
      self.loader.decode(stored, now);
      self.pending.insert(pos);
      return Ok(());
    }
    match stored.decode(now, self.world.content()) {
      Ok(loaded) => self.adopt(loaded),
      Err(reason) => self.refuse(&stored, &reason),
    }
  }

  /// Asks a worker for the terrain of `pos`.
  fn request(&mut self, pos: ChunkPos) {
    self.loader.request(pos);
    self.pending.insert(pos);
  }

  /// Keeps the damaged record `stored`, which was refused for `reason`, in
  /// the quarantine file, says so in chat, and asks for new terrain in its
  /// place (R54).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when the quarantine file cannot be written.
  fn refuse(
    &mut self,
    stored: &StoredChunk,
    reason: &str,
  ) -> Result<(), GameError> {
    let kept = stored.quarantine(reason).map_err(GameError::Save)?;
    let pos = stored.pos();
    self.chat.push(format!(
      "Chunk {}, {} quarantined to {}: {reason}",
      pos.x,
      pos.z,
      kept.display()
    ));
    self.request(pos);
    Ok(())
  }

  /// Takes in the regions that the workers have decorated since the last
  /// tick. When the player, who is seen in the land chunk `centre`, has come
  /// beside a chunk that is still out, by a teleport for one, all come back.
  /// Aboard an End ship that holds for the chunk of the docks that he is in
  /// too (R605).
  ///
  /// # Panics
  ///
  /// When a worker has stopped, and as `keep_decorated`.
  pub(super) fn take_decorated(&mut self, centre: ChunkPos) {
    let own = self.player_chunk();
    let mut beside = nine_around(centre).chain(nine_around(own));
    if beside.any(|pos| self.lent.contains(&pos)) {
      self.recall_land();
      return;
    }
    for region in self.loader.poll_regions() {
      self.take_in(region);
    }
  }

  /// Brings all land home: what no worker has begun as it was, and the
  /// rest decorated. Waits for the regions that a worker has in hand, one
  /// for each worker, so not longer than the slowest of them takes, 5 to
  /// 12 ms.
  ///
  /// Whoever needs the whole world calls this first: a save, a change of
  /// dimension and the end of the session (R584).
  ///
  /// # Panics
  ///
  /// As `take_decorated`.
  pub(super) fn recall_land(&mut self) {
    let (untouched, decorated) = self.loader.recall();
    for region in untouched {
      self.strike_off(region.center());
      self.world.put_region(region);
    }
    for region in decorated {
      self.take_in(region);
    }
    assert!(self.lent.is_empty(), "land is out that no worker has");
  }

  /// Decorates the chunks that are ready for it and that this thread does
  /// itself, as far as `budget` allows (architecture section 5, step 2).
  ///
  /// When the workers decorate (`hands_out`) these are the ones that
  /// somebody waits for or could touch: those within `HERE_RING` of the
  /// player's chunk `centre`, or of a chunk that a waiting respawn leads
  /// to. `lend_ready` sees to the others. Else they are all that is ready,
  /// in the order of `World::chunk_positions`.
  ///
  /// # Panics
  ///
  /// As `decorate_here`.
  pub(super) fn decorate_ready(
    &mut self,
    centre: ChunkPos,
    budget: &mut ChunkBudget,
  ) {
    self.note_moves();
    if self.work.raw.is_empty() {
      return;
    }
    let mut ready = if self.hands_out() {
      let order = self.land_order(centre);
      order.sorted(order.squares(HERE_RING))
    } else {
      let mut all: Vec<ChunkPos> = self.work.raw.iter().copied().collect();
      all.sort_unstable_by_key(|pos| (pos.x, pos.z));
      all
    };
    ready.retain(|pos| self.ready_to_decorate(*pos));
    if !self.hands_out() {
      // `ready` was the whole list, and `lend_ready`, which strikes off
      // what is not ready, has nothing to lend.
      self.work.raw = ready.iter().copied().collect();
    }
    budget.begin_step();
    for pos in ready {
      if !budget.allows() {
        break;
      }
      self.decorate_here(pos);
    }
  }

  /// Decorates the chunk at `pos` on this thread.
  ///
  /// # Panics
  ///
  /// When one of the nine chunks around it is not loaded, which
  /// `ready_to_decorate` rules out, and as `keep_decorated`.
  fn decorate_here(&mut self, pos: ChunkPos) {
    let mut region = self
      .world
      .take_region(pos)
      .expect("a chunk ready to decorate has its nine chunks loaded");
    self.generator.decorate(&mut region);
    self.take_in(region);
  }

  /// Lends the regions around the chunks that are ready to decorate to the
  /// workers, in the order of `land_order` around `centre`, until enough
  /// are out. One that shares a chunk with a region that is out is not
  /// ready, and is again when that comes home.
  ///
  /// The regions within `HERE_RING` are `decorate_ready`'s. One with a
  /// `Full` chunk in it, which the head of this file explains, is decorated
  /// here as well, as far as `budget` allows.
  ///
  /// # Panics
  ///
  /// As `decorate_here`.
  pub(super) fn lend_ready(
    &mut self,
    centre: ChunkPos,
    budget: &mut ChunkBudget,
  ) {
    let most = self.loader.threads() * REGIONS_PER_WORKER;
    if !self.hands_out() || self.loader.lent() >= most {
      return;
    }
    self.note_moves();
    let order = self.land_order(centre);
    budget.begin_step();
    for pos in order.sorted(self.work.raw.iter().copied()) {
      if self.loader.lent() >= most {
        break;
      }
      if !self.ready_to_decorate(pos) {
        self.work.raw.remove(&pos);
        continue;
      }
      if order.distance(pos) <= HERE_RING {
        continue;
      }
      if nine_around(pos).any(|beside| self.is_full(beside)) {
        if budget.allows() {
          self.decorate_here(pos);
        }
        continue;
      }
      let region = self
        .world
        .take_region(pos)
        .expect("a chunk ready to decorate has its nine chunks loaded");
      self.work.raw.remove(&pos);
      self.lent.extend(nine_around(pos));
      self.loader.lend(region);
    }
  }

  /// Spreads the light that waits, by `LIGHT_STEPS_PER_TICK` steps.
  ///
  /// Under a chunk budget it goes on while some is left, for half as long
  /// as the chunk work of the tick may take: 3 ms in play and 10 behind the
  /// loading screen (APPROX, our own). Several chunks are finished in a
  /// tick now, and with the fixed steps their light would fall behind, and
  /// a torch that the player sets would wait for all of it (R584). While a
  /// trip waits for this light it is `LEAVING_LIMIT` (R720).
  pub(super) fn spread_light(&mut self) {
    let mark = Instant::now();
    let mut left = self.world.process_light(LIGHT_STEPS_PER_TICK);
    let Some(limit) = self.tick_limit() else {
      return;
    };
    let limit = if self.is_leaving() {
      LEAVING_LIMIT
    } else {
      limit / 2
    };
    while left > 0 && mark.elapsed() < limit {
      left = self.world.process_light(LIGHT_STEPS_PER_TICK);
    }
  }

  /// Puts a region that was decorated, here or by a worker, back into the
  /// world, with what follows the decoration: its chests and dispensers
  /// are filled, and a new player is set down on the final ground.
  fn take_in(&mut self, region: ChunkRegion) {
    let middle = region.center();
    self.strike_off(middle);
    self.work.raw.remove(&middle);
    self.keep_decorated(region);
    self.perf.add(Counter::ChunksDecorated, 1);
    // R572: the ground of the spawn point is final only now.
    self.settle_new_player(middle);
  }

  /// Forgets that the nine chunks around `middle` are out, if they are.
  fn strike_off(&mut self, middle: ChunkPos) {
    for pos in nine_around(middle) {
      self.lent.remove(&pos);
    }
  }
}

/// The chunk `middle` and its eight neighbours: the chunks of its region.
fn nine_around(middle: ChunkPos) -> impl Iterator<Item = ChunkPos> {
  square(middle, NEIGHBOUR_RADIUS)
}

/// Whether a chunk at `pos` lies beyond all that stays loaded for `view`:
/// the load radius with its slack, and the rectangles that are kept.
fn is_far(view: &LandView, pos: ChunkPos) -> bool {
  let (centre, reach, kept) = view;
  pos.chebyshev(*centre) > *reach + UNLOAD_SLACK
    && !kept.iter().any(|rect| rect.contains(pos))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::ops::RangeInclusive;
  use std::path::Path;
  use std::thread;
  use std::time::Duration;

  use haiku_content::{
    BlockKind, Content, ItemKind, MobKind, PropertyKey, RockKind,
  };
  use haiku_core::{BlockPos, DimensionHeights, DimensionId, Rng, Vec3};
  use haiku_gen::ShipPlan;
  use haiku_items::{BlockEntity, Container, ItemStack};
  use haiku_mobs::SpawnReason;
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::session::stronghold_fixture::{open, reopen, scratch, stand};
  use crate::session::{CATCH_UP_LIMIT, RESPAWN_KEEP_RING};

  /// The chunk that `lending` has decorated: 4 chunks from the player.
  const MIDDLE: ChunkPos = ChunkPos::new(4, 0);

  /// The chunk of the player and of the world spawn of the fixture.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// The longest that a test waits for the workers, in steps of 1 ms.
  const PATIENCE: u32 = 60_000;

  /// Loads the bare terrain of the chunks with x in `xs` and z from -1 to
  /// 1. Only the middle row has all its neighbours.
  fn load_terrain(session: &mut Session, xs: RangeInclusive<i32>) {
    for x in xs {
      for z in -1..=1 {
        let pos = ChunkPos::new(x, z);
        let chunk = session.generator.generate_terrain(pos);
        session.world.insert_chunk(chunk);
      }
    }
  }

  /// Marks every missing position inside the load radius as asked of a
  /// worker, so that the world gets no chunk but those of the test.
  fn hold_missing(session: &mut Session) {
    let centre = session.player_chunk();
    let reach = session.load_radius();
    for dz in -reach..=reach {
      for dx in -reach..=reach {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        if session.is_missing(pos) {
          session.pending.insert(pos);
        }
      }
    }
  }

  /// Runs the chunk steps of one tick.
  fn step(session: &mut Session) {
    session.update_chunks().expect("the chunk steps run");
  }

  /// A session under a chunk budget with nothing but nine chunks of bare
  /// terrain, whose region has just gone to the worker.
  fn lending(dir: &Path) -> Session {
    let mut session = open(dir);
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    step(&mut session);
    assert_eq!(session.lent.len(), 9, "the region is not out");
    session
  }

  /// Runs the chunk steps until no land is out.
  fn wait_home(session: &mut Session) {
    for _ in 0..PATIENCE {
      if session.lent.is_empty() {
        return;
      }
      thread::sleep(Duration::from_millis(1));
      step(session);
    }
    panic!("the worker keeps the land");
  }

  /// The status of the chunk at `pos`, `None` when it is not loaded.
  fn status(session: &Session, pos: ChunkPos) -> Option<ChunkStatus> {
    session.world.chunk(pos).map(|chunk| chunk.status)
  }

  /// The chunks that were decorated since the last call.
  fn decorated(session: &mut Session) -> u64 {
    session.perf.take_interval().counter(Counter::ChunksDecorated)
  }

  /// Loads an empty chunk of `status` at `pos`.
  fn put_chunk(session: &mut Session, pos: ChunkPos, status: ChunkStatus) {
    let mut chunk = Chunk::new(pos, session.world.dimension.heights);
    chunk.status = status;
    session.world.insert_chunk(chunk);
  }

  /// Takes what the workers finish until the chunk at `HOME` is loaded.
  fn wait_read(session: &mut Session) {
    for _ in 0..PATIENCE {
      let mut budget = ChunkBudget::unlimited();
      session
        .take_finished(HOME, 0, &mut budget)
        .expect("the chunk comes in");
      if session.world.chunk(HOME).is_some() {
        return;
      }
      thread::sleep(Duration::from_millis(1));
    }
    panic!("the worker keeps the chunk");
  }

  /// Reads the nine chunks around `MIDDLE` from the save, and asks no
  /// worker for one of them.
  fn assert_saved(session: &mut Session) {
    session.chunk_budget = None;
    session
      .fill_missing(MIDDLE, 1, &mut ChunkBudget::unlimited())
      .expect("the reads go through");
    assert!(session.pending.is_empty(), "a chunk was not saved");
    assert_eq!(session.world.chunk_positions().len(), 9);
  }

  #[test]
  fn r584_land_far_from_the_player_is_decorated_by_a_worker() {
    let dir = scratch("r584_far");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    let asked = session.pending.clone();
    let mut want = session.world.clone();
    step(&mut session);
    // Out of the world, and neither unloaded nor asked for again.
    assert_eq!(session.lent.len(), 9);
    assert!(session.world.chunk_positions().is_empty());
    assert!(session.take_unloaded().is_empty());
    assert_eq!(session.pending, asked);
    assert_eq!(session.count_snapshot().loaded, 9, "still in memory");
    assert_eq!(decorated(&mut session), 0);
    wait_home(&mut session);
    assert_eq!(decorated(&mut session), 1);
    assert_eq!(session.pending, asked);
    // It is what this thread makes of the same terrain.
    let mut region = want.take_region(MIDDLE).expect("nine chunks");
    session.generator.decorate(&mut region);
    want.put_region(region);
    for pos in nine_around(MIDDLE) {
      let same = session.world.chunk(pos) == want.chunk(pos);
      assert!(same, "the chunk {pos:?} differs");
    }
    assert_eq!(status(&session, MIDDLE), Some(ChunkStatus::Decorated));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_save_and_the_end_of_the_session_bring_the_land_home() {
    let dir = scratch("r584_close");
    let mut session = lending(&dir);
    session.save_all().expect("saves");
    assert!(session.lent.is_empty(), "the save did not wait");
    for pos in nine_around(MIDDLE) {
      let chunk = session.world.chunk(pos).expect("the chunk is home");
      assert!(!chunk.dirty, "{pos:?} is not saved");
    }
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_saved(&mut again);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_thing_that_comes_into_land_that_is_out_is_saved_with_it() {
    use haiku_save::ChunkLoad;
    let c = Content::get();
    let at = ChunkPos::new(3, 0);
    let dir = scratch("r584_item");
    let mut session = open(&dir);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    session.save_all().expect("saves");
    session.chunk_budget = Some(Duration::ZERO);
    step(&mut session);
    assert!(session.lent.contains(&at), "it is out, and saved as it was");
    // The store says once that the item came. The save that hears it
    // cannot mark the chunk yet.
    session.entities.drop_stacks(
      Vec3::new(56.5, 300.0, 8.5),
      vec![ItemStack::of(ItemKind::Stick, 1, c)],
      &mut session.rng,
    );
    session.begin_save();
    session.finish_saving().expect("saves");
    assert!(session.lent.is_empty() && session.owed_marks.is_empty());
    let want = session.entities.encode_chunk(at);
    let now = session.world.game_time;
    match session.save.load_chunk(at, now).expect("reads") {
      ChunkLoad::Loaded(loaded) => assert_eq!(loaded.entity_blob, want),
      other => panic!("the chunk is saved, not {other:?}"),
    }
    assert_ne!(want, vec![0, 0, 0, 0], "the item lies in it");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_world_that_is_left_keeps_the_land_that_is_out() {
    let dir = scratch("r584_leave");
    let session = lending(&dir);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_saved(&mut again);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_change_of_dimension_brings_the_land_home() {
    let dir = scratch("r584_travel");
    let mut session = lending(&dir);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    assert!(session.lent.is_empty());
    assert!(session.world.chunk_positions().is_empty());
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens again");
    assert_saved(&mut session);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_player_who_comes_beside_land_that_is_out_gets_it_back() {
    let dir = scratch("r584_beside");
    let mut session = lending(&dir);
    // Chunk (3, 0), which is out, as a teleport sets him down there.
    stand(&mut session, Vec3::new(56.5, 100.0, 8.5));
    hold_missing(&mut session);
    step(&mut session);
    assert!(session.lent.is_empty(), "the land beside him is out");
    assert_eq!(session.world.chunk_positions().len(), 9);
    assert_eq!(status(&session, MIDDLE), Some(ChunkStatus::Decorated));
    assert_eq!(decorated(&mut session), 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_the_chunks_within_two_of_the_player_are_decorated_at_once() {
    let dir = scratch("r584_near");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 1..=3);
    hold_missing(&mut session);
    step(&mut session);
    assert!(session.lent.is_empty());
    let near = ChunkPos::new(2, 0);
    assert_eq!(status(&session, near), Some(ChunkStatus::Decorated));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_full_chunk_is_never_lent() {
    // The record of `MIDDLE` was lost, so it is bare terrain again beside
    // a neighbour that is `Full`.
    let dir = scratch("r584_full");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    let full = ChunkPos::new(5, 0);
    session.world.finish_chunk(full);
    step(&mut session);
    assert!(session.lent.is_empty());
    assert_eq!(status(&session, full), Some(ChunkStatus::Full));
    assert_eq!(status(&session, MIDDLE), Some(ChunkStatus::Decorated));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_respawn_far_away_waits_for_no_worker() {
    // The player died in chunk (62, 0), and wakes at the world spawn.
    let dir = scratch("r584_respawn");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    stand(&mut session, Vec3::new(1_000.5, 100.0, 0.5));
    session.pending_respawn = true;
    let home = session.world.spawn.chunk();
    assert_eq!(home, ChunkPos::new(0, 0), "the spawn of the fixture");
    load_terrain(&mut session, -1..=1);
    hold_missing(&mut session);
    for pos in session.respawn_chunks(RESPAWN_KEEP_RING) {
      if session.is_missing(pos) {
        session.pending.insert(pos);
      }
    }
    step(&mut session);
    assert!(session.lent.is_empty());
    assert_eq!(status(&session, home), Some(ChunkStatus::Decorated));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_chest_keeps_its_things_while_its_chunk_is_out() {
    // A chest in the chunk (3, 0), which is lent with the region of its
    // neighbour. Its block entity stays with the session.
    let c = Content::get();
    let dir = scratch("r584_chest");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    let at = BlockPos::new(50, 250, 3);
    let chest = c.blocks.default_state(BlockKind::Chest);
    session
      .world
      .set_block(at, chest, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let mut slots = Container::new(27);
    *slots.slot_mut(4) = Some(ItemStack::of(ItemKind::Stick, 5, c));
    let entity = BlockEntity::Chest(slots);
    session.block_entities.insert(at, entity.clone());
    step(&mut session);
    assert!(session.lent.contains(&at.chunk()));
    session.tick_containers();
    session.world.queue_container_readers(&[at]);
    assert_eq!(session.block_entities.get(at), Some(&entity));
    wait_home(&mut session);
    session.tick_containers();
    assert_eq!(session.block_entities.get(at), Some(&entity));
    assert_eq!(session.world.block(at), Some(chest));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_hostile_creature_stays_while_its_chunk_is_out() {
    // The zombie stands in the chunk (3, 0), which is lent with the region
    // of its neighbour, 3 chunks from the player and so inside the
    // simulation distance. One outside it would be removed at once.
    let dir = scratch("r584_zombie");
    let mut session = open(&dir);
    session.simulation_distance = 5;
    session.chunk_budget = Some(Duration::ZERO);
    stand(&mut session, Vec3::new(8.5, 300.0, 8.5));
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    let zombie = session
      .entities
      .summon(
        MobKind::Zombie,
        Vec3::new(56.5, 300.0, 8.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the air is free");
    step(&mut session);
    assert!(session.lent.contains(&ChunkPos::new(3, 0)));
    assert_eq!(session.live_chunks().len(), 9, "what is out is live");
    assert!(session.ticking_chunks().is_empty(), "and does not tick");
    session.tick_entities(&[]);
    assert!(session.entities.get(zombie).is_some(), "it was removed");
    wait_home(&mut session);
    session.tick_entities(&[]);
    assert!(session.entities.get(zombie).is_some(), "it went later");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_regions_that_are_out_together_share_no_chunk() {
    // Four chunks in a row are ready, 4 to 7 chunks away. The first and
    // the last have no chunk in common, and the two between wait.
    let dir = scratch("r584_row");
    let mut session = open(&dir);
    session.render_distance = 6;
    session.chunk_budget = Some(Duration::ZERO);
    load_terrain(&mut session, 3..=8);
    hold_missing(&mut session);
    step(&mut session);
    assert_eq!(session.loader.lent(), 2);
    assert_eq!(session.lent.len(), 18, "two times nine");
    wait_home(&mut session);
    for x in 4..=7 {
      let pos = ChunkPos::new(x, 0);
      let now = status(&session, pos);
      assert_eq!(now, Some(ChunkStatus::Decorated), "{pos:?}");
    }
    assert_eq!(decorated(&mut session), 4);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// Checks the lists of `session` against a look at every chunk, for a
  /// player in `centre`, a load radius of `reach` and the rectangles that
  /// are kept besides.
  fn assert_lists(session: &mut Session, centre: ChunkPos, reach: i32) {
    session.survey(centre, reach);
    for pos in session.world.chunk_positions() {
      if session.ready_to_decorate(pos) {
        assert!(session.work.raw.contains(&pos), "{pos:?} is ready");
      }
      if session.ready_to_finish(pos) {
        assert!(session.work.bare.contains(&pos), "{pos:?} is ready");
      }
    }
    let by_place = |mut list: Vec<ChunkPos>| {
      list.sort_by_key(|pos| (pos.x, pos.z));
      list.dedup();
      list
    };
    let mut missing = session.work.missing.clone();
    missing.retain(|pos| session.is_missing(*pos));
    let kept = session.kept_rects();
    let all: Vec<ChunkPos> = square(centre, reach)
      .chain(kept.iter().flat_map(ChunkRect::positions))
      .filter(|pos| session.world.chunk(*pos).is_none())
      .collect();
    assert_eq!(by_place(missing), by_place(all), "the missing chunks");
    let mut far = session.work.far.clone();
    far.retain(|pos| session.world.chunk(*pos).is_some());
    let mut beyond =
      session.world.chunks_beyond(centre, reach + UNLOAD_SLACK);
    beyond.retain(|pos| !kept.iter().any(|rect| rect.contains(*pos)));
    assert_eq!(by_place(far), beyond, "the chunks that are too far");
  }

  /// Strikes off the lists what is not ready, as the steps do.
  fn strike_unready(session: &mut Session) {
    let mut raw = session.work.raw.clone();
    raw.retain(|pos| session.ready_to_decorate(*pos));
    session.work.raw = raw;
    let mut bare = session.work.bare.clone();
    bare.retain(|pos| session.ready_to_finish(*pos));
    session.work.bare = bare;
  }

  #[test]
  fn r584_the_lists_hold_what_a_look_at_every_chunk_finds() {
    let dir = scratch("r584_lists");
    let mut session = open(&dir);
    let mut rng = Rng::new(584);
    let mut centre = HOME;
    let any = |rng: &mut Rng| {
      ChunkPos::new(rng.range_i32(-4, 4), rng.range_i32(-4, 4))
    };
    for _ in 0..600 {
      let pos = any(&mut rng);
      match (rng.below(8), status(&session, pos)) {
        (0, Some(_)) => {
          session.world.remove_chunk(pos);
        }
        (1, Some(ChunkStatus::Decorated)) => session.world.finish_chunk(pos),
        (2, _) => centre = any(&mut rng),
        (3 | 4, Some(ChunkStatus::Terrain)) => {
          // As a worker decorates it, with a tick while it is out.
          if let Some(mut region) = session.world.take_region(pos) {
            strike_unready(&mut session);
            region.center_chunk_mut().status = ChunkStatus::Decorated;
            session.world.put_region(region);
          }
        }
        (_, None) => {
          let new = [ChunkStatus::Terrain, ChunkStatus::Decorated];
          put_chunk(&mut session, pos, new[rng.below(2) as usize]);
        }
        _ => strike_unready(&mut session),
      }
      assert_lists(&mut session, centre, 2);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r605_the_lists_hold_the_docks_and_the_site_of_a_ship_too() {
    let dir = scratch("r605_lists");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    let deck = ship.dock_cell(ShipPlan::DECK_START).center();
    let pier = ship.mooring().center();
    let away = pier + Vec3::new(900.0, 0.0, 0.0);
    let reach = session.load_radius();
    let mut rng = Rng::new(605);
    for step in 0..500 {
      // He is at the pier, aboard, and where she is not in range, by turns,
      // and her site gets its answer half way.
      if step % 20 == 0 {
        stand(&mut session, [pier, deck, away][step / 20 % 3]);
      }
      if step == 250 {
        session.level.end.sites.push((ship.id(), true));
      }
      let at = session.player.body.pos;
      let end = &session.level.end;
      session.fleet.gather(&session.generator, end, at, reach);
      let centre = session.land_chunk();
      // A chunk of the land in the load radius and a little beyond, or one
      // in or beside a rectangle that is kept.
      let kept = session.kept_rects();
      let mut rect = ChunkRect::around(centre, reach);
      if !kept.is_empty() && rng.below(2) == 0 {
        rect = kept[rng.below(kept.len() as u32) as usize];
      }
      let ChunkRect { lo, hi } = rect.grown(UNLOAD_SLACK + 1);
      let x = rng.range_i32(lo.x, hi.x);
      let pos = ChunkPos::new(x, rng.range_i32(lo.z, hi.z));
      match (rng.below(6), status(&session, pos)) {
        (0, Some(_)) => {
          session.world.remove_chunk(pos);
        }
        (1, Some(ChunkStatus::Decorated)) => session.world.finish_chunk(pos),
        (_, None) => {
          let new = [ChunkStatus::Terrain, ChunkStatus::Decorated];
          put_chunk(&mut session, pos, new[rng.below(2) as usize]);
        }
        _ => strike_unready(&mut session),
      }
      assert_lists(&mut session, centre, reach);
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_still_world_leaves_the_lists_empty() {
    // Everything inside the load radius of 4 is loaded, all of it is
    // decorated, and what can be finished gets finished.
    let dir = scratch("r584_still");
    let mut session = open(&dir);
    session.chunk_budget = Some(Duration::ZERO);
    for pos in square(HOME, 4) {
      put_chunk(&mut session, pos, ChunkStatus::Decorated);
    }
    let most = 7 * 7 + 1;
    for _ in 0..most {
      step(&mut session);
    }
    assert!(session.ring_full(HOME, 3), "a chunk is not finished");
    let work = &session.work;
    assert!(work.raw.is_empty() && work.bare.is_empty());
    assert!(work.missing.is_empty() && work.far.is_empty());
    assert_eq!(work.view, Some((HOME, 4, Vec::new())));
    assert!(session.world.take_moved().is_empty(), "nothing changes");
    assert!(session.pending.is_empty() && session.lent.is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_without_a_budget_the_list_forgets_what_is_not_ready() {
    // Nine chunks of terrain. The middle one is decorated in the first
    // tick, and the eight round it never have all their neighbours.
    let dir = scratch("r584_forget");
    let mut session = open(&dir);
    load_terrain(&mut session, 3..=5);
    hold_missing(&mut session);
    step(&mut session);
    assert_eq!(status(&session, MIDDLE), Some(ChunkStatus::Decorated));
    // The nine came back into the world, so the next tick asks once more.
    step(&mut session);
    let work = &session.work;
    assert!(work.raw.is_empty() && work.bare.is_empty(), "{work:?}");
    // One of them is ready as soon as its last neighbour has come.
    load_terrain(&mut session, 2..=2);
    step(&mut session);
    let next = ChunkPos::new(3, 0);
    assert_eq!(status(&session, next), Some(ChunkStatus::Decorated));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_the_workers_are_asked_for_near_land_first_and_then_ahead() {
    // The load radius is 8, so 289 chunks are missing, and one worker is
    // asked for 32 of them: the 25 within 2 chunks, and of the next ring
    // the 7 on the side that he flies to.
    let dir = scratch("r584_ahead");
    let mut session = open(&dir);
    session.render_distance = 6;
    session.chunk_budget = Some(Duration::ZERO);
    session.player.body.velocity = Vec3::new(0.0, -0.2, -1.65);
    let reach = session.load_radius();
    session
      .fill_missing(HOME, reach, &mut ChunkBudget::unlimited())
      .expect("a new world has nothing to read");
    assert_eq!(session.loader.asked(), ASKED_PER_WORKER);
    let mut asked: Vec<ChunkPos> = session.pending.iter().copied().collect();
    asked.sort_by_key(|pos| (pos.x, pos.z));
    let want: Vec<ChunkPos> = square(HOME, 3)
      .filter(|pos| pos.chebyshev(HOME) <= 2 || pos.z == -3)
      .collect();
    assert_eq!(asked, want);
    assert_eq!(session.work.missing.len(), 17 * 17 - 32, "the rest waits");
    // Nothing more is asked for until something has come.
    session
      .fill_missing(HOME, reach, &mut ChunkBudget::unlimited())
      .expect("a new world has nothing to read");
    assert_eq!(session.pending.len(), ASKED_PER_WORKER);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_saved_land_is_decoded_by_a_worker() {
    let c = Content::get();
    let dir = scratch("r584_saved");
    let mut session = open(&dir);
    put_chunk(&mut session, HOME, ChunkStatus::Decorated);
    let at = BlockPos::new(3, 70, 4);
    let stone = c.blocks.id(BlockKind::Rock(RockKind::Stone));
    session.world.game_time = 100;
    session.world.schedule_tick(at, stone, 50);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.world.game_time, 100);
    again.chunk_budget = Some(Duration::ZERO);
    again
      .fill_missing(HOME, 0, &mut ChunkBudget::unlimited())
      .expect("the bytes are read");
    assert!(again.world.chunk(HOME).is_none(), "it is with a worker");
    assert!(again.pending.contains(&HOME));
    // Its ticks move along with the time that the worker takes.
    again.world.game_time += 7;
    wait_read(&mut again);
    assert!(again.pending.is_empty());
    assert_eq!(status(&again, HOME), Some(ChunkStatus::Decorated));
    let ticks = again.world.scheduled_in(HOME);
    assert_eq!(ticks.len(), 1);
    assert_eq!((ticks[0].pos, ticks[0].due), (at, 157));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_damaged_chunk_is_kept_aside_and_made_anew() {
    let dir = scratch("r584_damaged");
    let mut session = open(&dir);
    put_chunk(&mut session, HOME, ChunkStatus::Full);
    let file = session
      .save
      .dir()
      .join(DimensionId::Overworld.folder())
      .join("region")
      .join("r.0.0.hcr");
    session.close().expect("closes");
    let mut image = std::fs::read(&file).expect("the region was written");
    *image.last_mut().expect("it holds a chunk") ^= 0xff;
    std::fs::write(&file, &image).expect("the damage is written");
    let mut again = reopen(&dir);
    again.chunk_budget = Some(Duration::ZERO);
    again
      .fill_missing(HOME, 0, &mut ChunkBudget::unlimited())
      .expect("the bytes are read");
    wait_read(&mut again);
    let told = |line: &String| line.contains("Chunk 0, 0 quarantined to");
    assert!(again.chat.iter().any(told), "{:?}", again.chat);
    assert_eq!(status(&again, HOME), Some(ChunkStatus::Terrain));
    assert!(again.pending.is_empty());
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_barrel_that_was_saved_open_is_shut_once_it_is_read() {
    let c = Content::get();
    let dir = scratch("r584_barrel");
    let mut session = open(&dir);
    put_chunk(&mut session, HOME, ChunkStatus::Full);
    let at = BlockPos::new(5, 70, 5);
    let shut = c.blocks.default_state(BlockKind::Barrel);
    let open_lid = c.blocks.with_value(shut, PropertyKey::Open, 1);
    session
      .world
      .set_block(at, open_lid, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let barrel = BlockEntity::Chest(Container::new(27));
    session.block_entities.insert(at, barrel);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    again
      .fill_missing(HOME, 0, &mut ChunkBudget::unlimited())
      .expect("the read goes through");
    assert_eq!(again.world.block(at), Some(open_lid));
    again.tick_containers();
    let now = c.blocks.with_value(shut, PropertyKey::Open, 0);
    assert_eq!(again.world.block(at), Some(now));
    assert!(again.work.chests.is_empty(), "it is looked at once");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_respawn_keeps_the_land_that_it_waited_for() {
    // The player died in chunk (62, 0). The nine chunks round the world
    // spawn are ready in the tick in which he wakes there.
    let c = Content::get();
    let dir = scratch("r584_wakes");
    let mut session = open(&dir);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for pos in square(HOME, 1) {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      for lx in 0..16 {
        for lz in 0..16 {
          chunk.set_raw(lx, 63, lz, stone, c);
        }
      }
      session.world.insert_chunk(chunk);
      session.world.finish_chunk(pos);
    }
    stand(&mut session, Vec3::new(1_000.5, 100.0, 0.5));
    session.pending_respawn = true;
    step(&mut session);
    assert!(!session.pending_respawn, "he still waits");
    assert_eq!(session.player_chunk(), HOME);
    assert!(session.ring_full(HOME, 1), "the land was unloaded");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_light_that_waits_is_spread_further_under_a_chunk_budget() {
    let dir = scratch("r584_light");
    let mut session = open(&dir);
    for pos in square(HOME, 1) {
      put_chunk(&mut session, pos, ChunkStatus::Decorated);
      session.world.finish_chunk(pos);
    }
    session.world.process_light(usize::MAX);
    // The light of one lamp in the open reaches 4,089 cells.
    let lamp = Content::get().blocks.default_state(BlockKind::Glowstone);
    let at = BlockPos::new(8, 128, 8);
    session
      .world
      .set_block(at, lamp, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes the lamp");
    let far = at.add(10, 0, 0);
    session.spread_light();
    assert!(session.world.process_light(0) > 0, "2,048 steps are few");
    // Half a minute is far more than it takes.
    session.chunk_budget = Some(Duration::from_secs(60));
    session.spread_light();
    assert_eq!(session.world.process_light(0), 0, "some light waits");
    assert_eq!(session.world.block_light(far), Some(5));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// Runs the chunk steps until the 25 chunks round `centre` are `Full`,
  /// and returns what was loaded, decorated and finished since the last
  /// call.
  fn make_land(session: &mut Session, centre: ChunkPos) -> [u64; 3] {
    for _ in 0..PATIENCE {
      if session.ring_full(centre, 2) {
        let span = session.perf.take_interval();
        return [
          Counter::ChunksLoaded,
          Counter::ChunksDecorated,
          Counter::ChunksFinished,
        ]
        .map(|counter| span.counter(counter));
      }
      step(session);
      thread::sleep(Duration::from_millis(1));
    }
    panic!("the land round {centre:?} is not made");
  }

  #[test]
  fn r584_a_new_world_is_made_and_then_row_by_row_ahead_of_the_player() {
    let dir = scratch("r584_new_world");
    let mut session = open(&dir);
    // Not on the spawn point, from which a new player is moved away.
    stand(&mut session, Vec3::new(8.5, 300.0, 8.5));
    // As the loading screen runs it. The load radius is 4: 81 chunks of
    // terrain, 49 of them with all their neighbours, and 25 whose
    // neighbours are decorated too.
    session.chunk_budget = Some(CATCH_UP_LIMIT);
    assert_eq!(make_land(&mut session, HOME), [81, 49, 25]);
    assert!(session.lent.is_empty() && session.pending.is_empty());
    // One chunk further east it is one row of each, and nothing goes: the
    // row behind is within the slack.
    session.chunk_budget = Some(Duration::from_millis(4));
    stand(&mut session, Vec3::new(24.5, 300.0, 8.5));
    let next = ChunkPos::new(1, 0);
    assert_eq!(make_land(&mut session, next), [9, 7, 5]);
    assert!(session.take_unloaded().is_empty());
    // One more, and the row behind is too far.
    stand(&mut session, Vec3::new(40.5, 300.0, 8.5));
    assert_eq!(make_land(&mut session, ChunkPos::new(2, 0)), [9, 7, 5]);
    for _ in 0..9 {
      step(&mut session);
    }
    let mut gone = session.take_unloaded();
    gone.sort_by_key(|pos| (pos.x, pos.z));
    let behind: Vec<ChunkPos> =
      (-4..=4).map(|z| ChunkPos::new(-4, z)).collect();
    assert_eq!(gone, behind);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
