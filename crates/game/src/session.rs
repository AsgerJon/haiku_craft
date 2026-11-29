//! Session: one loaded world and its tick (11.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use haiku_content::{Content, MobKind, PropertyKey};
use haiku_core::{
  mix64, Aabb, BlockPos, ChunkPos, EntityId, Rng, Vec3, TICKS_PER_SECOND,
};
use haiku_gen::Generator;
use haiku_items::{
  BlockEntities, BlockEntity, Container, ItemStack, LootTable, IGLOO_CHEST,
};
use haiku_mobs::{
  EntityEvent, EntityStore, MobTickContext, NaturalSpawner, SpawnReason,
};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_save::{
  ChunkLoad, ChunkRecord, LevelData, LoadedChunk, SaveError, WorldSave,
};
use haiku_world::{
  BlockHit, ChestLoot, ChunkRegion, ChunkStatus, Explosion, FluidMode,
  SetBlockFlags, World, WorldEvent,
};

use crate::chunk_loader::ChunkLoader;
use crate::game_error::GameError;
use crate::tick_stats::TickStats;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunk ring around the spawn that a respawn needs `Full` (R166).
const RESPAWN_READY_RING: i32 = 1;

/// The chunk ring around the spawn that stays loaded while a respawn
/// waits. A chunk becomes `Full` only once its neighbours are decorated,
/// and a decorated chunk needs its neighbours generated, so the ring is
/// two chunks wider than the ring that must be `Full` (R166).
const RESPAWN_KEEP_RING: i32 = 3;

/// The simulation distance default, in chunks (L5969).
pub const SIMULATION_DISTANCE: i32 = 12;

/// The mob spawning radius, in chunks, Chebyshev (L3323, R49).
pub const MOB_SPAWN_CHUNK_RADIUS: i32 = 8;

/// The render distance default, in chunks (L5968).
pub const DEFAULT_RENDER_DISTANCE: u32 = 12;

/// Chunks requested beyond the render distance, so that the ring at the
/// render distance can decorate and reach `Full` (architecture section
/// 5, step 2). Chunks beyond render distance plus this margin unload.
pub const CHUNK_MARGIN: i32 = 2;

/// Queued unload records written per tick once this many wait (L5266).
pub const UNLOAD_WRITE_BATCH: usize = 200;

/// The autosave period at the normal tick rate, in seconds (L5270).
pub const AUTOSAVE_SECONDS: u32 = 300;

/// The shortest autosave period, in ticks (L5270).
pub const AUTOSAVE_MIN_TICKS: u32 = 100;

/// Light queue steps per tick, the step cap of architecture section 6.
/// The value is our own tunable (R112).
pub const LIGHT_STEPS_PER_TICK: usize = 2_048;

/// The salt of the world's random stream (architecture section 4.9).
pub const WORLD_RNG_SALT: u64 = 1;

/// The salt of the session's random stream (architecture section 4.9).
pub const SESSION_RNG_SALT: u64 = 2;

/// The horizontal radius of the bed monster check, in blocks (L4114).
pub const SLEEP_MONSTER_RADIUS: i32 = 8;

/// The vertical radius of the bed monster check, in blocks (L4114).
pub const SLEEP_MONSTER_HEIGHT: i32 = 5;

/// The highest sleep percentage that can still skip the night (L4123).
pub const MAX_SKIPPABLE_PERCENT: i32 = 100;

/// Chat line after a bed sets the respawn point (L4116).
pub const RESPAWN_SET_MESSAGE: &str = "Respawn point set";

/// Chat line when sleep can never skip the night (L4123).
pub const NO_REST_MESSAGE: &str = "No amount of rest can pass this night";

/// Chat line when the night is skipped (L4124).
pub const SLEEP_THROUGH_MESSAGE: &str = "Sleeping through this night";

/// Chat line when the saved respawn point is missing (L4154).
pub const NO_HOME_BED_MESSAGE: &str =
  "You have no home bed or charged respawn anchor, or it was obstructed";

/// The chunk radius of a chunk's neighbourhood, in chunks, as a Chebyshev
/// distance: 1 gives the eight neighbours (structural, R119).
const NEIGHBOUR_RADIUS: i32 = 1;

/// Slots of a chest, which a generated chest is made with (R159).
const CHEST_SLOTS: usize = 27;

/// The salt of a generated chest's loot stream (own value, R191).
const CHEST_LOOT_SALT: u64 = 50_200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One loaded world and the simulation that runs it (architecture 3.10).
///
/// `tick` runs the steps of architecture section 5 in order. Every
/// mutation happens on the main thread (architecture section 6).
#[derive(Debug)]
pub struct Session {
  /// The loaded chunks, block ticks, light, and weather.
  pub world: World,
  /// The single player.
  pub player: Player,
  /// Every non-player entity.
  pub entities: EntityStore,
  /// Chest and furnace contents.
  pub block_entities: BlockEntities,
  /// The natural spawner and its caps.
  pub spawner: NaturalSpawner,
  /// The terrain generator, shared with the workers.
  pub generator: Arc<Generator>,
  /// The open world folder, its lock, and the unload queue.
  pub save: WorldSave,
  /// The level record that autosave writes.
  pub level: LevelData,
  /// The session's random stream (architecture section 4.9).
  pub rng: Rng,
  /// Whether the pause menu holds the simulation.
  pub paused: bool,
  /// Ticks until the next autosave (L5270).
  pub autosave_in: u32,
  /// The block under the crosshair after the last tick.
  pub target: Option<BlockHit>,
  /// The render distance in chunks, from the settings.
  pub render_distance: u32,
  /// The terrain workers.
  loader: ChunkLoader,
  /// Positions requested from the workers and not yet inserted.
  pending: HashSet<ChunkPos>,
  /// Whether a respawn waits until the chunks it reads are loaded (R166).
  pending_respawn: bool,
  /// Positions unloaded since the last `take_unloaded`.
  unloaded: Vec<ChunkPos>,
  /// Chat lines waiting for the next tick to return them.
  chat: Vec<String>,
  /// Tick timing for the F3 overlay and the lag warning.
  stats: TickStats,
  /// Sleeping players seen at the last tick, for the chat tally.
  slept_tally: i64,
  /// Chests that decoration placed and `finish_ready` fills, by the
  /// centre chunk that holds them (Spec 3.14.4, L1372).
  pending_chests: BTreeMap<ChunkPos, Vec<(BlockPos, ChestLoot)>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Opens a session on a world whose folder is already open.
  ///
  /// The world, its clock, weather, rules, and difficulty come from
  /// `level`. The player is read from the save, or placed at the world
  /// spawn when the save has none. Unknown names and save notices are
  /// queued as chat lines for the first tick.
  ///
  /// # Errors
  ///
  /// `GameError::InvalidOptions` when `threads` is 0, and
  /// `GameError::Save` when the player file has no valid copy.
  ///
  /// # Panics
  ///
  /// When a terrain worker thread cannot start.
  pub fn create(
    mut save: WorldSave,
    level: LevelData,
    c: &'static Content,
    threads: usize,
  ) -> Result<Session, GameError> {
    if threads == 0 {
      return Err(GameError::InvalidOptions(
        "gen_threads must be at least 1".to_owned(),
      ));
    }
    let seed = level.seed as u64;
    let world_rng = Rng::new(mix64(seed ^ level.game_time ^ WORLD_RNG_SALT));
    let mut world = World::new(level.seed, world_rng, c);
    world.game_time = level.game_time;
    world.clock = level.clock;
    world.weather = level.weather;
    world.rules = level.rules.clone();
    world.difficulty = level.difficulty;
    world.difficulty_locked = level.difficulty_locked;
    world.spawn = level.spawn;
    world.spawn_angle = level.spawn_angle;
    let mut chat = Vec::new();
    let player = match save.load_player().map_err(GameError::Save)? {
      Some((player, notes)) => {
        chat.extend(notes);
        player
      }
      None => {
        let feet = block_feet(level.spawn);
        Player::new(feet, level.default_game_mode, c)
      }
    };
    chat.extend(save.take_notices());
    let generator = Arc::new(Generator::new(level.seed, c));
    let loader = ChunkLoader::new(Arc::clone(&generator), threads);
    let session_rng =
      Rng::new(mix64(seed ^ level.game_time ^ SESSION_RNG_SALT));
    Ok(Session {
      world,
      player,
      entities: EntityStore::new(c),
      block_entities: BlockEntities::new(),
      spawner: NaturalSpawner::new(),
      generator,
      save,
      level,
      rng: session_rng,
      paused: false,
      autosave_in: autosave_interval(),
      target: None,
      render_distance: DEFAULT_RENDER_DISTANCE,
      loader,
      pending: HashSet::new(),
      pending_respawn: false,
      unloaded: Vec::new(),
      chat,
      stats: TickStats::new(),
      slept_tally: 0,
      pending_chests: BTreeMap::new(),
    })
  }

  /// Runs one tick (architecture section 5) and returns the chat lines
  /// it produced.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a write or a chunk read fails.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks, or a terrain worker has stopped.
  pub fn tick(
    &mut self,
    input: &PlayerInput,
  ) -> Result<Vec<String>, GameError> {
    let started = Instant::now();
    self.update_chunks()?;
    self.world.tick_clock();
    self.night_skip();
    self.world.tick_weather();
    let ticking = self.ticking_chunks();
    let players = [self.player.body.pos];
    self.world.tick_blocks(&ticking, &players);
    let spawnable = self.spawnable_chunks();
    self.spawner.tick(
      &mut self.entities,
      &self.world,
      &self.player,
      &spawnable,
      &mut self.rng,
    );
    self.tick_furnaces(&ticking);
    for event in self.tick_player(input) {
      self.route_player_event(event, &ticking);
    }
    for explosion in self.tick_entities(&ticking) {
      self.explode(explosion, &ticking);
    }
    for event in self.world.drain_events() {
      self.route_world_event(event, &ticking);
    }
    self.world.process_light(LIGHT_STEPS_PER_TICK);
    self.save_schedule()?;
    let elapsed = started.elapsed().as_secs_f64() * 1000.0;
    self.stats.record(elapsed);
    Ok(std::mem::take(&mut self.chat))
  }

  /// Writes the changed chunks, the player, and the level record.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a write fails.
  ///
  /// # Panics
  ///
  /// When a chunk marked dirty is not loaded, which a consistent session
  /// never has.
  pub fn save_all(&mut self) -> Result<(), GameError> {
    for pos in self.entities.take_dirty_chunks() {
      if let Some(chunk) = self.world.chunk_mut(pos) {
        chunk.dirty = true;
      }
    }
    // Block entities change through the player and the menus, which do
    // not mark chunks, so every chunk holding one is saved (architecture
    // section 5, step 8).
    for pos in self.block_entities.positions() {
      if let Some(chunk) = self.world.chunk_mut(pos.chunk()) {
        chunk.dirty = true;
      }
    }
    let dirty = self.dirty_chunks();
    let content = self.world.content();
    let mut records = Vec::with_capacity(dirty.len());
    for &pos in &dirty {
      let ticks = self.world.scheduled_in(pos);
      let blocks = self.block_entities.in_chunk(pos);
      let blob = self.entities.encode_chunk(pos);
      let chunk = self.world.chunk(pos).expect("a dirty chunk is loaded");
      records.push(ChunkRecord::capture(
        chunk,
        &blocks,
        &ticks,
        self.world.game_time,
        blob,
        content,
      ));
    }
    self.save.save_chunks(records).map_err(GameError::Save)?;
    for pos in dirty {
      if let Some(chunk) = self.world.chunk_mut(pos) {
        chunk.dirty = false;
      }
    }
    self.sync_level();
    self.save.save_level(&self.level).map_err(GameError::Save)?;
    self
      .save
      .save_player(&self.player)
      .map_err(GameError::Save)?;
    let notes = self.save.take_notices();
    self.chat.extend(notes);
    Ok(())
  }

  /// Respawns the player (Spec 9.9.3).
  ///
  /// The respawn waits until the chunks it reads are loaded: a far
  /// teleport can leave the spawn and the bed unloaded (R166). The death
  /// screen stays open meanwhile, because the player is still dead.
  pub fn respawn(&mut self) {
    self.pending_respawn = true;
    self.finish_respawn();
  }

  /// Respawns the player if the chunks it reads are all `Full`.
  ///
  /// A missing respawn point is announced in chat.
  fn finish_respawn(&mut self) {
    if !self.pending_respawn {
      return;
    }
    let ready = self
      .respawn_chunks(RESPAWN_READY_RING)
      .iter()
      .all(|p| self.is_full(*p));
    if !ready {
      return;
    }
    self.pending_respawn = false;
    let outcome = self.player.respawn(&mut self.world);
    if outcome.bed_missing {
      self.chat.push(NO_HOME_BED_MESSAGE.to_owned());
    }
  }

  /// The chunks a respawn reads, `reach` chunks out from the world spawn
  /// and from the bed when one is set. Within one chunk of the spawn lie
  /// the spawn columns of the respawn radius, and the bed's neighbours
  /// (R166).
  fn respawn_chunks(&self, reach: i32) -> Vec<ChunkPos> {
    let mut centres = vec![self.world.spawn.chunk()];
    if let Some(point) = self.player.respawn {
      centres.push(point.pos.chunk());
    }
    let mut out = Vec::new();
    for c in centres {
      for dz in -reach..=reach {
        for dx in -reach..=reach {
          let pos = ChunkPos::new(c.x + dx, c.z + dz);
          if !out.contains(&pos) {
            out.push(pos);
          }
        }
      }
    }
    out
  }

  /// Whether the chunk at `pos` is kept loaded for a waiting respawn.
  fn kept_for_respawn(&self, pos: ChunkPos) -> bool {
    self.pending_respawn
      && self.respawn_chunks(RESPAWN_KEEP_RING).contains(&pos)
  }

  /// Saves the world and releases the session lock.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a final write or the lock release fails.
  ///
  /// # Panics
  ///
  /// When a terrain worker thread panicked.
  pub fn close(self) -> Result<(), GameError> {
    let mut session = self;
    session.save_all()?;
    let Session { save, loader, .. } = session;
    loader.shutdown();
    save.close().map_err(GameError::Save)
  }

  /// The chunk positions unloaded since the last call, in unload order.
  pub fn take_unloaded(&mut self) -> Vec<ChunkPos> {
    std::mem::take(&mut self.unloaded)
  }

  /// Whether the chunk under the player is fully generated, so the
  /// loading screen can close.
  pub fn spawn_ready(&self) -> bool {
    self.is_full(self.player_chunk())
  }

  /// The tick timing of this session.
  pub fn stats(&self) -> &TickStats {
    &self.stats
  }

  /// The tick timing of this session, for the frame loop to note lag.
  pub fn stats_mut(&mut self) -> &mut TickStats {
    &mut self.stats
  }

  /// The render distance in chunks, as an integer.
  ///
  /// # Panics
  ///
  /// When the render distance does not fit an `i32`.
  fn radius(&self) -> i32 {
    i32::try_from(self.render_distance)
      .expect("the render distance fits an i32")
  }

  /// The chunk radius the simulation runs in (L5969): the simulation
  /// distance, capped at the render distance.
  fn simulation_distance(&self) -> i32 {
    SIMULATION_DISTANCE.min(self.radius())
  }

  /// The chunk radius that stays loaded and requested.
  fn load_radius(&self) -> i32 {
    self.radius() + CHUNK_MARGIN
  }

  /// The chunk the player stands in.
  fn player_chunk(&self) -> ChunkPos {
    BlockPos::containing(self.player.body.pos).chunk()
  }

  /// Whether the loaded chunk at `pos` has status `Full`.
  fn is_full(&self, pos: ChunkPos) -> bool {
    self
      .world
      .chunk(pos)
      .is_some_and(|c| c.status == ChunkStatus::Full)
  }

  /// The loaded `Full` chunks within `limit` of the player, sorted.
  fn full_within(&self, limit: i32) -> Vec<ChunkPos> {
    let centre = self.player_chunk();
    self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| p.chebyshev(centre) <= limit && self.is_full(*p))
      .collect()
  }

  /// The chunks whose blocks tick this tick (L5969, step 6).
  fn ticking_chunks(&self) -> Vec<ChunkPos> {
    self.full_within(self.simulation_distance())
  }

  /// The chunks that natural spawning covers (L3323, step 7).
  fn spawnable_chunks(&self) -> Vec<ChunkPos> {
    let limit = MOB_SPAWN_CHUNK_RADIUS.min(self.simulation_distance());
    self.full_within(limit)
  }

  /// The chunks that have changed since they were last saved.
  fn dirty_chunks(&self) -> Vec<ChunkPos> {
    self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| self.world.chunk(*p).is_some_and(|c| c.dirty))
      .collect()
  }

  /// Copies the world's and the player's state into the level record.
  fn sync_level(&mut self) {
    self.level.game_time = self.world.game_time;
    self.level.clock = self.world.clock;
    self.level.weather = self.world.weather;
    self.level.spawn = self.world.spawn;
    self.level.spawn_angle = self.world.spawn_angle;
    self.level.difficulty = self.world.difficulty;
    self.level.difficulty_locked = self.world.difficulty_locked;
    self.level.rules = self.world.rules.clone();
    let now = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("the clock is after the Unix epoch");
    self.level.last_played_ms = u64::try_from(now.as_millis())
      .expect("the time in milliseconds fits a u64");
  }

  /// Step 2: takes finished terrain, loads or requests what is missing,
  /// decorates and finishes chunks, and unloads what is too far.
  fn update_chunks(&mut self) -> Result<(), GameError> {
    let centre = self.player_chunk();
    let reach = self.load_radius();
    self.take_finished(centre, reach);
    self.decorate_ready();
    self.finish_ready();
    self.fill_missing(centre, reach)?;
    self.finish_respawn();
    self.unload_far(centre, reach);
    Ok(())
  }

  /// Inserts the terrain the workers finished inside the load radius.
  /// Results outside it are dropped.
  fn take_finished(&mut self, centre: ChunkPos, reach: i32) {
    for (pos, chunk) in self.loader.poll() {
      self.pending.remove(&pos);
      if pos.chebyshev(centre) <= reach || self.kept_for_respawn(pos) {
        self.world.insert_chunk(chunk);
      }
    }
  }

  /// Loads each missing chunk in the load radius from the save, or asks
  /// a worker for it, nearest first.
  fn fill_missing(
    &mut self,
    centre: ChunkPos,
    reach: i32,
  ) -> Result<(), GameError> {
    let mut missing = Vec::new();
    for dz in -reach..=reach {
      for dx in -reach..=reach {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        if self.world.chunk(pos).is_none() && !self.pending.contains(&pos) {
          missing.push(pos);
        }
      }
    }
    if self.pending_respawn {
      for pos in self.respawn_chunks(RESPAWN_KEEP_RING) {
        let known =
          self.world.chunk(pos).is_some() || self.pending.contains(&pos);
        if !known && !missing.contains(&pos) {
          missing.push(pos);
        }
      }
    }
    missing.sort_by_key(|p| (p.chebyshev(centre), p.x, p.z));
    for pos in missing {
      let game_time = self.world.game_time;
      let loaded = self
        .save
        .load_chunk(pos, game_time)
        .map_err(GameError::Save)?;
      match loaded {
        ChunkLoad::Loaded(chunk) => self.adopt(*chunk)?,
        ChunkLoad::Quarantined { kept, reason } => {
          self.chat.push(format!(
            "Chunk {}, {} quarantined to {}: {reason}",
            pos.x,
            pos.z,
            kept.display()
          ));
          self.request(pos);
        }
        ChunkLoad::Missing => self.request(pos),
      }
    }
    let notes = self.save.take_notices();
    self.chat.extend(notes);
    Ok(())
  }

  /// Asks a worker for the terrain of `pos`.
  fn request(&mut self, pos: ChunkPos) {
    self.loader.request(pos);
    self.pending.insert(pos);
  }

  /// Inserts a chunk read from the save with its ticks, block entities,
  /// and entities.
  fn adopt(&mut self, loaded: LoadedChunk) -> Result<(), GameError> {
    let LoadedChunk {
      chunk,
      block_entities,
      ticks,
      entity_blob,
      unknown,
    } = loaded;
    self.world.insert_chunk(chunk);
    self.world.restore_scheduled(ticks);
    for (at, entity) in block_entities {
      self.block_entities.insert(at, entity);
    }
    let mut ctx = haiku_content::DecodeContext::new(self.world.content());
    let path = self.save.dir().to_path_buf();
    self
      .entities
      .load_chunk(&entity_blob, &mut ctx)
      .map_err(|source| {
        GameError::Save(SaveError::Codec { path, source })
      })?;
    let names = unknown
      .iter()
      .chain(ctx.unknown_blocks.iter())
      .chain(ctx.unknown_items.iter());
    for name in names {
      self.chat.push(format!("Skipped unknown name {name}"));
    }
    Ok(())
  }

  /// Decorates each `Terrain` chunk whose 3 by 3 neighbourhood is loaded
  /// (architecture section 5, step 2).
  fn decorate_ready(&mut self) {
    let candidates: Vec<ChunkPos> = self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| {
        self
          .world
          .chunk(*p)
          .is_some_and(|c| c.status == ChunkStatus::Terrain)
      })
      .collect();
    for pos in candidates {
      if let Some(mut region) = self.world.take_region(pos) {
        self.generator.decorate(&mut region);
        self.stash_pending_chests(&mut region);
        self.world.put_region(region);
      }
    }
  }

  /// Keeps the chests that decorating `region` left pending, under the
  /// centre chunk that holds them, until `finish_ready` fills them.
  ///
  /// # Panics
  ///
  /// When a pending chest lies outside the centre chunk, since
  /// generation records only the centre's own chests (Spec 3.14.4,
  /// L1372).
  fn stash_pending_chests(&mut self, region: &mut ChunkRegion) {
    let centre = region.center();
    for (at, loot) in region.take_pending_chests() {
      let holder = at.chunk();
      assert_eq!(
        holder, centre,
        "pending chest {at:?} is outside {centre:?}"
      );
      self
        .pending_chests
        .entry(holder)
        .or_default()
        .push((at, loot));
    }
  }

  /// Whether `pos` is `Decorated` and all eight neighbours are
  /// `Decorated` or `Full`.
  fn ready_to_finish(&self, pos: ChunkPos) -> bool {
    let decorated = self
      .world
      .chunk(pos)
      .is_some_and(|c| c.status == ChunkStatus::Decorated);
    if !decorated {
      return false;
    }
    for dz in -NEIGHBOUR_RADIUS..=NEIGHBOUR_RADIUS {
      for dx in -NEIGHBOUR_RADIUS..=NEIGHBOUR_RADIUS {
        if dx == 0 && dz == 0 {
          continue;
        }
        let neighbour = ChunkPos::new(pos.x + dx, pos.z + dz);
        let ready = self.world.chunk(neighbour).is_some_and(|c| {
          matches!(c.status, ChunkStatus::Decorated | ChunkStatus::Full)
        });
        if !ready {
          return false;
        }
      }
    }
    true
  }

  /// Marks ready chunks `Full` and populates them with animals.
  fn finish_ready(&mut self) {
    let ready: Vec<ChunkPos> = self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| self.ready_to_finish(*p))
      .collect();
    for pos in ready {
      self.fill_pending_chests(pos);
      self.world.finish_chunk(pos);
      self.spawner.populate_chunk(
        &mut self.entities,
        &self.world,
        pos,
        &mut self.rng,
      );
    }
  }

  /// Places a filled chest at each pending position of chunk `pos`,
  /// and forgets them (Spec 3.14.4, L1372).
  ///
  /// # Panics
  ///
  /// When a block entity already exists at a pending position.
  fn fill_pending_chests(&mut self, pos: ChunkPos) {
    let Some(chests) = self.pending_chests.remove(&pos) else {
      return;
    };
    let seed = self.world.seed;
    let c = self.world.content();
    for (at, loot) in chests {
      let chest = fill_chest(loot, seed, at, c);
      self.block_entities.insert(at, BlockEntity::Chest(chest));
    }
  }

  /// Captures every chunk beyond the load radius into the save queue.
  fn unload_far(&mut self, centre: ChunkPos, reach: i32) {
    let far: Vec<ChunkPos> = self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| p.chebyshev(centre) > reach && !self.kept_for_respawn(*p))
      .collect();
    let mut records = Vec::with_capacity(far.len());
    for pos in far {
      let ticks = self.world.take_scheduled(pos);
      let owned = self.block_entities.take_chunk(pos);
      let blocks: Vec<(BlockPos, &BlockEntity)> =
        owned.iter().map(|(at, e)| (*at, e)).collect();
      let blob = self.entities.take_chunk(pos);
      let chunk = self
        .world
        .remove_chunk(pos)
        .expect("a chunk listed as loaded is loaded");
      records.push(ChunkRecord::capture(
        &chunk,
        &blocks,
        &ticks,
        self.world.game_time,
        blob,
        self.world.content(),
      ));
      self.unloaded.push(pos);
    }
    self.save.queue_unloaded(records);
  }

  /// Step 4: the night skip, the sleep tally, and the "no rest" line
  /// (Spec 1.6.2, 9.8.3).
  fn night_skip(&mut self) {
    let total = i64::from(self.player.game_mode != GameMode::Spectator);
    let asleep = matches!(self.player.sleep, SleepState::Asleep { .. });
    let sleeping = i64::from(total > 0 && asleep);
    let deep = i64::from(sleeping > 0 && self.player.is_deeply_asleep());
    if sleeping != self.slept_tally {
      if sleeping > 0 {
        self
          .chat
          .push(format!("{sleeping}/{total} players sleeping"));
      }
      let started = sleeping > self.slept_tally;
      self.slept_tally = sleeping;
      self.sleep_started(started);
    }
    let percent = self.world.rules.sleep_percentage;
    let needed = sleepers_needed(total, percent);
    let skip = percent <= MAX_SKIPPABLE_PERCENT
      && sleeping >= needed
      && deep >= needed;
    if skip {
      self.world.skip_night();
      if asleep {
        self.player.wake_up(&mut self.world);
      }
      self.chat.push(SLEEP_THROUGH_MESSAGE.to_owned());
    }
  }

  /// Posts the "no rest" line when a sleep starts under a percentage
  /// that can never skip the night (L4123).
  fn sleep_started(&mut self, started: bool) {
    let percent = self.world.rules.sleep_percentage;
    if started && percent > MAX_SKIPPABLE_PERCENT {
      self.chat.push(NO_REST_MESSAGE.to_owned());
    }
  }

  /// Step 8: ticks the furnaces in the ticking set and sets `Lit` where
  /// the burning state changed (R57).
  fn tick_furnaces(&mut self, ticking: &[ChunkPos]) {
    let positions: Vec<BlockPos> = self
      .block_entities
      .positions()
      .into_iter()
      .filter(|p| ticking.contains(&p.chunk()))
      .collect();
    let content = self.world.content();
    for pos in positions {
      let Some(entity) = self.block_entities.get_mut(pos) else {
        continue;
      };
      let BlockEntity::Furnace(furnace) = entity else {
        continue;
      };
      let tick = furnace.tick(content);
      if tick.lit_changed {
        let state = self
          .world
          .block(pos)
          .expect("a block entity sits in a loaded chunk");
        let lit = content.blocks.with_value(
          state,
          PropertyKey::Lit,
          u8::from(tick.lit),
        );
        self
          .world
          .set_block(pos, lit, SetBlockFlags::DEFAULT)
          .expect("a furnace cell accepts its lit state");
      }
    }
  }

  /// Step 9: runs the player with the entity under the crosshair, and
  /// records the block under it.
  fn tick_player(&mut self, input: &PlayerInput) -> Vec<PlayerEvent> {
    let eye = self.player.eye_pos();
    let look = self.player.look();
    let entity_to = eye + look * self.player.entity_reach();
    let target = self.entities.raycast(eye, entity_to);
    let area = self.player.body.aabb().inflate(1.0, 1.0, 1.0);
    let boxes = self.entities.boxes_in(area);
    let events = {
      let mut ctx = PlayerTickContext {
        world: &mut self.world,
        block_entities: &mut self.block_entities,
        target,
        entity_boxes: &boxes,
        rng: &mut self.rng,
      };
      self.player.tick(input, &mut ctx)
    };
    let eye = self.player.eye_pos();
    let block_to = eye + self.player.look() * self.player.block_reach();
    self.target = self.world.raycast(eye, block_to, FluidMode::Ignore);
    events
  }

  /// Step 10: routes one player event to the crate that handles it.
  fn route_player_event(
    &mut self,
    event: PlayerEvent,
    ticking: &[ChunkPos],
  ) {
    match event {
      PlayerEvent::BlockBroken { pos, drops, xp } => {
        let at = block_centre(pos);
        self.entities.drop_stacks(at, drops, &mut self.rng);
        self.entities.drop_xp(at, xp);
      }
      PlayerEvent::BlockPlaced { .. } => {}
      PlayerEvent::Attacked { target, hit } => {
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &mut self.rng,
        );
        self.entities.melee(target, &hit, &mut ctx);
      }
      PlayerEvent::UsedOnEntity { target, hand } => {
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &mut self.rng,
        );
        self.entities.use_on(target, hand, &mut ctx);
      }
      PlayerEvent::ArrowShot {
        pos,
        velocity,
        critical,
      } => {
        self.entities.shoot_arrow(
          pos,
          velocity,
          critical,
          Some(EntityId::PLAYER),
        );
      }
      PlayerEvent::ItemDropped {
        stack,
        pos,
        velocity,
      } => {
        self.entities.throw_item(
          stack,
          pos,
          velocity,
          Some(EntityId::PLAYER),
        );
      }
      PlayerEvent::ItemsSpilled { pos, stacks } => {
        self.entities.drop_stacks(pos, stacks, &mut self.rng);
      }
      PlayerEvent::TntIgnited { pos } => {
        self.entities.prime_tnt(pos, false, &mut self.rng);
      }
      PlayerEvent::SpawnEggUsed { mob, feet, egg } => {
        self.spawn_egg(mob, feet, egg);
      }
      PlayerEvent::SleepRequested { bed } => self.sleep_in(bed),
      PlayerEvent::Died { message, drops, xp } => {
        self.player_died(message, drops, xp)
      }
      PlayerEvent::Message(text) => self.chat.push(text),
    }
  }

  /// Summons the mob of a spawn egg. A failed summon returns the egg to
  /// the inventory, and anything left over drops at the player (R67).
  fn spawn_egg(&mut self, mob: MobKind, feet: Vec3, egg: Option<ItemStack>) {
    let placed = self
      .entities
      .summon(mob, feet, SpawnReason::SpawnEgg, &self.world, &mut self.rng)
      .is_ok();
    if placed {
      return;
    }
    let c = self.world.content();
    let Some(stack) = egg else {
      return;
    };
    if let Some(rest) = self.player.inventory.insert(stack, c) {
      let at = self.player.body.pos;
      self.entities.drop_stacks(at, vec![rest], &mut self.rng);
    }
  }

  /// Starts a sleep in `bed` and posts the respawn line when the bed set
  /// the respawn point (L4116).
  fn sleep_in(&mut self, bed: BlockPos) {
    let area = sleep_area(bed);
    let monsters = self.entities.monsters_near(area);
    if let Err(why) =
      self.player.start_sleeping(bed, monsters, &mut self.world)
    {
      let PlayerEvent::Message(text) = self.player.refuse_sleep(why) else {
        panic!("a refused sleep is always a message");
      };
      self.chat.push(text);
    }
    if self.player.respawn.as_ref().is_some_and(|p| p.pos == bed) {
      self.chat.push(RESPAWN_SET_MESSAGE.to_owned());
    }
  }

  /// Drops what a death leaves, posts the death message when the rule is
  /// on, and respawns at once when the rule says so (Spec 9.9).
  fn player_died(
    &mut self,
    message: String,
    drops: Vec<ItemStack>,
    xp: u32,
  ) {
    let at = self.player.body.pos;
    self.entities.drop_stacks(at, drops, &mut self.rng);
    self.entities.drop_xp(at, xp);
    if self.world.rules.death_messages && !message.is_empty() {
      self.chat.push(message);
    }
    if self.world.rules.immediate_respawn {
      self.respawn();
    }
  }

  /// Step 11: ticks the entities of the ticking set and despawns the
  /// ones that are done. Returns the explosions for step 12.
  fn tick_entities(&mut self, ticking: &[ChunkPos]) -> Vec<Explosion> {
    let events = {
      let mut ctx = mob_context(
        &mut self.world,
        &mut self.player,
        ticking,
        &mut self.rng,
      );
      self.entities.tick(&mut ctx)
    };
    let mut explosions = Vec::new();
    for event in events {
      match event {
        EntityEvent::Message(text) => self.chat.push(text),
        EntityEvent::Exploded(explosion) => explosions.push(explosion),
      }
    }
    explosions
  }

  /// Step 12: plans one explosion, hurts the entities in it, applies it,
  /// and handles its drops and chained TNT (Spec 5.6.2).
  fn explode(&mut self, explosion: Explosion, ticking: &[ChunkPos]) {
    let plan = self.world.plan_explosion(explosion);
    {
      let mut ctx = mob_context(
        &mut self.world,
        &mut self.player,
        ticking,
        &mut self.rng,
      );
      self.entities.explode_entities(&plan, &mut ctx);
    }
    let outcome = self.world.apply_explosion(plan);
    let c = self.world.content();
    for (pos, drop) in outcome.drops {
      let stack = ItemStack::new(drop.item, drop.count, c);
      self.entities.drop_stacks(
        block_centre(pos),
        vec![stack],
        &mut self.rng,
      );
    }
    for pos in outcome.primed_tnt {
      self.entities.prime_tnt(pos, true, &mut self.rng);
    }
  }

  /// Step 13: routes one world event to the crate that handles it.
  fn route_world_event(&mut self, event: WorldEvent, ticking: &[ChunkPos]) {
    match event {
      WorldEvent::DropItems { pos, drops } => {
        let c = self.world.content();
        let stacks = drops
          .iter()
          .map(|d| ItemStack::new(d.item, d.count, c))
          .collect();
        self.entities.drop_stacks(pos, stacks, &mut self.rng);
      }
      WorldEvent::BlockFalling { pos, state } => {
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &mut self.rng,
        );
        self.entities.on_falling_block(pos, state, &mut ctx);
      }
      WorldEvent::LightningCandidate { pos } => {
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &mut self.rng,
        );
        self.entities.on_lightning_candidate(pos, &mut ctx);
      }
      WorldEvent::TntPrimed { pos } => {
        self.entities.prime_tnt(pos, false, &mut self.rng);
      }
      WorldEvent::BlockEntityLost { pos, .. } => self.lose_entry(pos),
      WorldEvent::SaplingGrows { pos, wood } => {
        self
          .generator
          .grow_tree(&mut self.world, pos, wood, &mut self.rng);
      }
    }
  }

  /// Removes a block entity whose block was replaced, and drops its
  /// contents (Spec 4.4.12).
  fn lose_entry(&mut self, pos: BlockPos) {
    let Some(entity) = self.block_entities.remove(pos) else {
      return;
    };
    let stacks = match entity {
      BlockEntity::Chest(mut chest) => chest.take_all(),
      BlockEntity::Furnace(furnace) => {
        [furnace.input, furnace.fuel, furnace.output]
          .into_iter()
          .flatten()
          .collect()
      }
    };
    self
      .entities
      .drop_stacks(block_centre(pos), stacks, &mut self.rng);
  }

  /// Step 15: writes the oldest unload records once enough wait, then
  /// autosaves when the timer runs out (L5266, L5270).
  fn save_schedule(&mut self) -> Result<(), GameError> {
    if self.save.queued_len() >= UNLOAD_WRITE_BATCH {
      self
        .save
        .write_queued(UNLOAD_WRITE_BATCH)
        .map_err(GameError::Save)?;
    }
    self.autosave_in = self.autosave_in.saturating_sub(1);
    if self.autosave_in == 0 {
      self.save_all()?;
      self.autosave_in = autosave_interval();
    }
    Ok(())
  }
}

/// The mob tick context over the session's parts, for one call.
fn mob_context<'a>(
  world: &'a mut World,
  player: &'a mut Player,
  ticking: &'a [ChunkPos],
  rng: &'a mut Rng,
) -> MobTickContext<'a> {
  MobTickContext {
    world,
    player,
    ticking,
    rng,
  }
}

/// The feet position of a player standing on `block`.
fn block_feet(block: BlockPos) -> Vec3 {
  Vec3::new(
    f64::from(block.x) + 0.5,
    f64::from(block.y),
    f64::from(block.z) + 0.5,
  )
}

/// The centre of the block at `pos`.
fn block_centre(pos: BlockPos) -> Vec3 {
  Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y) + 0.5,
    f64::from(pos.z) + 0.5,
  )
}

/// The box that counts hostile mobs for a bed (L4114).
fn sleep_area(bed: BlockPos) -> Aabb {
  let h = f64::from(SLEEP_MONSTER_RADIUS);
  let v = f64::from(SLEEP_MONSTER_HEIGHT);
  let centre = block_centre(bed);
  Aabb::new(
    Vec3::new(centre.x - h, centre.y - v, centre.z - h),
    Vec3::new(centre.x + h, centre.y + v, centre.z + h),
  )
}

/// Ticks between two autosaves at the normal tick rate (L5270).
fn autosave_interval() -> u32 {
  (AUTOSAVE_SECONDS * TICKS_PER_SECOND).max(AUTOSAVE_MIN_TICKS)
}

/// The sleepers needed to skip the night: the greater of 1 and the
/// players times the percentage, rounded up (L4121).
fn sleepers_needed(total: i64, percent: i32) -> i64 {
  let scaled = total * i64::from(percent);
  ((scaled + 99).div_euclid(100)).max(1)
}

/// The loot table that fills a chest of the kind `loot` names.
fn chest_table(loot: ChestLoot) -> &'static LootTable {
  match loot {
    ChestLoot::Igloo => &IGLOO_CHEST,
  }
}

/// A chest of `CHEST_SLOTS` slots, filled by one roll of the table of
/// `loot`. The roll draws from the world seed and the chest's position,
/// so one chest always gets the same contents.
///
/// # Panics
///
/// When a rolled stack finds no free slot, which the table sizes rule
/// out (Spec 3.14.4, L1372).
fn fill_chest(
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  c: &Content,
) -> Container {
  let mut rng = Rng::for_block(seed, CHEST_LOOT_SALT, at);
  let stacks = chest_table(loot).roll(&mut rng, c);
  let mut chest = Container::new(CHEST_SLOTS);
  for stack in stacks {
    let free = (0..chest.len()).find(|&i| chest.slot(i).is_none());
    let i = free.expect("a generated chest has a free slot per stack");
    *chest.slot_mut(i) = Some(stack);
  }
  chest
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{FoodKind, ItemKind};
  use haiku_core::DimensionHeights;
  use haiku_save::SaveLayout;
  use haiku_world::{Chunk, Clock, Difficulty, GameRules, Weather};

  /// A new folder for a test world, emptied first.
  fn scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_session_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A session on a new empty world kept under `dir`.
  fn empty_session(dir: &std::path::Path) -> Session {
    let c = Content::get();
    let level = LevelData {
      world_name: "pending chests".to_owned(),
      seed: 7,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(1)),
      spawn: BlockPos::new(0, 64, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: false,
      rules: GameRules::new(),
      last_played_ms: 0,
      version_history: Vec::new(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    Session::create(save, level, c, 1).expect("the session opens")
  }

  /// Loads the nine chunks around `centre`, each `Decorated`.
  fn decorated_nine(session: &mut Session, centre: ChunkPos) {
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        chunk.status = ChunkStatus::Decorated;
        session.world.insert_chunk(chunk);
      }
    }
  }

  #[test]
  fn an_igloo_chest_holds_a_golden_apple_and_at_most_nine_stacks() {
    let c = Content::get();
    let at = BlockPos::new(5, 64, 9);
    let chest = fill_chest(ChestLoot::Igloo, 7, at, c);
    assert_eq!(chest.len(), CHEST_SLOTS);
    let golden = ItemKind::Food(FoodKind::GoldenApple);
    let stacks: Vec<&ItemStack> =
      (0..chest.len()).filter_map(|i| chest.slot(i)).collect();
    assert!(
      stacks.iter().any(|s| s.def(c).kind == golden),
      "the igloo chest has no golden apple"
    );
    // Two to eight picks, one stack each, plus the golden apple.
    assert!((3..=9).contains(&stacks.len()), "{} stacks", stacks.len());
  }

  #[test]
  fn the_same_seed_and_place_give_the_same_chest() {
    let c = Content::get();
    let at = BlockPos::new(5, 64, 9);
    let first = fill_chest(ChestLoot::Igloo, 7, at, c);
    let again = fill_chest(ChestLoot::Igloo, 7, at, c);
    assert_eq!(first, again);
    let others =
      (0..32).any(|seed| fill_chest(ChestLoot::Igloo, seed, at, c) != first);
    assert!(others, "every seed gave the same igloo chest");
  }

  #[test]
  fn decoration_keeps_pending_chests_under_their_centre() {
    let dir = scratch("stash");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(5, 64, 9);
    let mut region = session
      .world
      .take_region(centre)
      .expect("the nine chunks are loaded");
    region.push_pending_chest(at, ChestLoot::Igloo);
    session.stash_pending_chests(&mut region);
    session.world.put_region(region);
    let kept = session.pending_chests.get(&centre);
    assert_eq!(kept, Some(&vec![(at, ChestLoot::Igloo)]));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  #[should_panic(expected = "is outside")]
  fn a_pending_chest_outside_the_centre_is_refused() {
    let dir = scratch("outside");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let mut region = session
      .world
      .take_region(centre)
      .expect("the nine chunks are loaded");
    // x 20 lies in chunk (1, 0), beside the centre.
    region.push_pending_chest(BlockPos::new(20, 64, 9), ChestLoot::Igloo);
    session.stash_pending_chests(&mut region);
  }

  #[test]
  fn finishing_a_chunk_places_its_pending_chest_filled() {
    let dir = scratch("finish");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(5, 64, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::Igloo)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let expected = fill_chest(ChestLoot::Igloo, 7, at, Content::get());
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    assert!(session.pending_chests.is_empty(), "a pending chest is left");
    let status = session.world.chunk(centre).map(|c| c.status);
    assert_eq!(status, Some(ChunkStatus::Full), "the centre did not finish");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn autosave_runs_every_six_thousand_ticks() {
    assert_eq!(autosave_interval(), 6_000);
  }

  #[test]
  fn one_sleeper_is_needed_at_the_default_percentage() {
    assert_eq!(sleepers_needed(1, 100), 1);
    assert_eq!(sleepers_needed(3, 50), 2);
  }

  #[test]
  fn zero_or_one_percent_needs_one_sleeper() {
    assert_eq!(sleepers_needed(4, 0), 1);
    assert_eq!(sleepers_needed(4, 1), 1);
  }

  #[test]
  fn a_spectator_only_world_needs_one_sleeper() {
    assert_eq!(sleepers_needed(0, 100), 1);
  }

  #[test]
  fn block_feet_stand_on_the_block_floor() {
    let feet = block_feet(BlockPos::new(2, 64, -3));
    assert_eq!(feet, Vec3::new(2.5, 64.0, -2.5));
  }

  #[test]
  fn sleep_area_spans_eight_across_and_five_up_and_down() {
    let area = sleep_area(BlockPos::new(0, 64, 0));
    assert_eq!(area.min.x, 0.5 - 8.0);
    assert_eq!(area.max.y, 64.5 + 5.0);
  }
}
