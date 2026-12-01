//! Session: one loaded world and its tick (11.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use haiku_audio::{Audio, BlockSound, Listener};
use haiku_content::{
  BlockKind, Content, ItemDrop, ItemKind, Job, MobKind, Profession,
  PropertyKey, JOB_SITE_RANGE,
};
use haiku_core::{
  mix64, Aabb, BlockPos, ChunkPos, DimensionId, EntityId, Rng, Vec3,
  TICKS_PER_SECOND,
};
use haiku_gen::Generator;
use haiku_items::{
  drops_with_contents, BlockEntities, BlockEntity, Container, Hand,
  ItemStack, Menu, TradeList,
  LootTable, MenuKind, ABANDONED_CAMP_BARREL, ABANDONED_CAMP_CHEST,
  ABANDONED_CAMP_SECRET_CHEST, ANCIENT_CITY_CHEST,
  ANCIENT_CITY_ICE_BOX_CHEST, BASTION_BRIDGE_CHEST,
  BASTION_HOGLIN_STABLE_CHEST, BASTION_OTHER_CHEST, BASTION_TREASURE_CHEST,
  BURIED_TREASURE_CHEST, DESERT_PYRAMID_CHEST, IGLOO_CHEST,
  JUNGLE_TEMPLE_CHEST, MINESHAFT_CHEST, NETHER_BRIDGE_CHEST,
  OCEAN_RUIN_BIG_CHEST, OCEAN_RUIN_SMALL_CHEST, PILLAGER_OUTPOST_CHEST,
  RUINED_PORTAL_CHEST, SHIPWRECK_MAP_CHEST, SHIPWRECK_SUPPLY_CHEST,
  SHIPWRECK_TREASURE_CHEST, STRONGHOLD_CORRIDOR_CHEST,
  STRONGHOLD_CROSSING_CHEST, STRONGHOLD_LIBRARY_CHEST,
  TRIAL_CHAMBER_CHAMBER_DISPENSER, TRIAL_CHAMBER_CORRIDOR_CHEST,
  TRIAL_CHAMBER_CORRIDOR_DISPENSER, TRIAL_CHAMBER_ENTRANCE_CHEST,
  TRIAL_CHAMBER_INTERSECTION_BARREL, TRIAL_CHAMBER_INTERSECTION_CHEST,
  TRIAL_CHAMBER_SUPPLY_CHEST, VILLAGE_ARMORER_CHEST, VILLAGE_BUTCHER_CHEST,
  VILLAGE_CARTOGRAPHER_CHEST, VILLAGE_DESERT_HOUSE_CHEST,
  VILLAGE_FISHER_CHEST, VILLAGE_FLETCHER_CHEST, VILLAGE_MASON_CHEST,
  VILLAGE_PLAINS_HOUSE_CHEST, VILLAGE_SAVANNA_HOUSE_CHEST,
  VILLAGE_SHEPHERD_CHEST, VILLAGE_SNOWY_HOUSE_CHEST,
  VILLAGE_TAIGA_HOUSE_CHEST, VILLAGE_TANNERY_CHEST, VILLAGE_TEMPLE_CHEST,
  VILLAGE_TOOLSMITH_CHEST, VILLAGE_WEAPONSMITH_CHEST,
  WOODLAND_MANSION_CHEST,
};
use haiku_mobs::{
  EntityEvent, EntityKind, EntityStore, MobTickContext, NaturalSpawner,
  SpawnReason,
};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SleepState,
};
use haiku_save::{
  ChunkLoad, ChunkRecord, LevelData, LoadedChunk, SaveError, WorldSave,
};
use haiku_world::{
  ArrowFill, BlockHit, ChestLoot, ChunkRegion, ChunkStatus, Explosion,
  FluidMode, SetBlockFlags, World, WorldEvent,
};

use crate::ambient::surroundings_at;
use crate::arrival::Arrival;
use crate::chunk_loader::ChunkLoader;
use crate::container_readings::ContainerReadings;
use crate::footsteps::plan_footsteps;
use crate::game_error::GameError;
use crate::hopper;
use crate::portal_timer::PortalTimer;
use crate::sound_event::SoundEvent;
use crate::tick_stats::TickStats;
use crate::triggered;

mod travel;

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

/// The salt of the enchantment seed, mixed with the world seed. APPROX:
/// the spec names no salt (Spec 7.9.2 says only "seeded from a
/// per-player enchantment seed"); R333.
const ENCHANT_SEED_SALT: u64 = 3;

/// The inset of a pressure plate's sensing box from the edges of its cell,
/// 1 pixel (L1562, R302): the box is the plate's 14 by 14 footprint.
const PLATE_INSET: f64 = 1.0 / 16.0;

/// The height of a pressure plate's sensing box above the floor of its
/// cell, 4 pixels (APPROX, R302: the spec gives no sensing height).
const PLATE_SENSE_HEIGHT: f64 = 0.25;

/// The bottom of a tripwire string's sensing box above the floor of its
/// cell, 1 pixel (APPROX, R311: the spec gives no sensing box).
const TRIPWIRE_LOW: f64 = 1.0 / 16.0;

/// The top of a tripwire string's sensing box above the floor of its cell,
/// 3 pixels (APPROX, R311, as the outline box of the string).
const TRIPWIRE_HIGH: f64 = 3.0 / 16.0;

/// The extent of a tripwire string's sensing box across its line, 7 to 9
/// pixels of the cell (APPROX, R311, as the outline box of the string).
const TRIPWIRE_ACROSS: (f64, f64) = (7.0 / 16.0, 9.0 / 16.0);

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

/// The slots of a dispenser, a 3 by 3 grid (R307, R359). The items crate
/// keeps the same count as its own `DISPENSER_SLOTS`.
const DISPENSER_SLOTS: usize = 9;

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
  /// The per-player enchantment seed (Spec 7.9.2): the world seed mixed
  /// with a salt, kept in memory only, and moved on by each enchanting
  /// purchase. A new session starts it again, so the offers may re-roll
  /// after a reload (R333).
  pub enchant_seed: u64,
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
  /// The fixed arrows of the dispensers that generation placed, which
  /// `finish_ready` writes with the pending chests (R359).
  pending_arrows: BTreeMap<ChunkPos, Vec<(BlockPos, ArrowFill)>>,
  /// The pending chests of the dimensions the player is not in (R249).
  stashed_chests: BTreeMap<DimensionId, PendingChests>,
  /// The dimension the player is in, the only one loaded (R249).
  dimension: DimensionId,
  /// The terrain worker count, for the workers of a new dimension.
  threads: usize,
  /// The player's portal time and cooldown (Spec 1.3.4, R249).
  portal_timer: PortalTimer,
  /// A portal trip waiting for its destination chunks (R249).
  arrival: Option<Arrival>,
  /// Dimension changes so far this session (R249).
  travels: u64,
  /// The pressure plates that were occupied or still powered at the last
  /// tick, which `tick_pressure_plates` settles again (R302).
  pressed_plates: HashSet<BlockPos>,
  /// The Tripwire strings that an entity touched at the last tick, which
  /// `tick_tripwires` settles again (R311).
  tripwire_touched: HashSet<BlockPos>,
  /// The sound handle the game events play through (R380). The game
  /// keeps the same handle for the whole run.
  audio: Rc<Audio>,
  /// The walked distance that the footsteps were last planned up to
  /// (R385), so each tick plans only the walk since the last one.
  footstep_mark: f64,
}

/// Chests waiting for their chunks to finish, by the chunk that holds
/// them.
type PendingChests = BTreeMap<ChunkPos, Vec<(BlockPos, ChestLoot)>>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Opens a session on a world whose folder is already open.
  ///
  /// The world, its clock, weather, rules, and difficulty come from
  /// `level`. The player is read from the save, or placed at the world
  /// spawn when the save has none. Unknown names and save notices are
  /// queued as chat lines for the first tick. The game events of the
  /// session play through `audio` (R380).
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
    audio: Rc<Audio>,
  ) -> Result<Session, GameError> {
    if threads == 0 {
      return Err(GameError::InvalidOptions(
        "gen_threads must be at least 1".to_owned(),
      ));
    }
    let seed = level.seed as u64;
    let world_rng = Rng::new(mix64(seed ^ level.game_time ^ WORLD_RNG_SALT));
    let dimension = level.dimension;
    save.set_dimension(dimension);
    let mut world =
      World::new_in(dimension.dimension_type(), level.seed, world_rng, c);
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
    let footstep_mark = player.walked;
    let generator =
      Arc::new(Generator::for_dimension(dimension, level.seed, c));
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
      enchant_seed: mix64(seed ^ ENCHANT_SEED_SALT),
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
      pending_arrows: BTreeMap::new(),
      stashed_chests: BTreeMap::new(),
      dimension,
      threads,
      portal_timer: PortalTimer::default(),
      arrival: None,
      travels: 0,
      pressed_plates: HashSet::new(),
      tripwire_touched: HashSet::new(),
      audio,
      footstep_mark,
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
    // R364: a comparator behind a container is queued each tick, so a
    // change to the container reaches it within 2 ticks (APPROX). The tick
    // then reads every container through the view of the block entities.
    let container_cells = self.block_entities.positions();
    self.world.queue_container_readers(&container_cells);
    let content = self.world.content();
    let readings = ContainerReadings::new(&self.block_entities, content);
    self.world.tick_blocks_with(&ticking, &players, &readings);
    let spawnable = self.spawnable_chunks();
    self.spawner.tick(
      &mut self.entities,
      &self.world,
      &self.player,
      &spawnable,
      &mut self.rng,
    );
    self.tick_furnaces(&ticking);
    self.tick_brewing_stands(&ticking);
    self.tick_containers();
    self.tick_hoppers(&ticking);
    // The player waits, frozen, while a portal trip's chunks load (R249).
    let events = if self.arrival.is_some() {
      Vec::new()
    } else {
      self.tick_player(input, &ticking)
    };
    for event in events {
      self.route_player_event(event, &ticking);
    }
    for explosion in self.tick_entities(&ticking) {
      self.explode(explosion, &ticking);
    }
    self.tick_pressure_plates();
    self.tick_tripwires();
    for event in self.world.drain_events() {
      self.route_world_event(event, &ticking);
    }
    // R380: the hits that landed during this tick, from the player's own
    // tick, the mobs, the explosions, and the world, play the hurt sound
    // once.
    if self.player.take_landed_hit() {
      self.play(SoundEvent::PlayerHurt);
    }
    // R386: a mob hit or death that a later step raised, such as an
    // explosion's, plays its voice in this tick.
    let late = self.entities.take_events();
    self.play_entity_sounds(&late);
    // R387: the ambient loop follows the surroundings of the player's
    // cell, once this tick, after the player and the weather have moved.
    self.update_ambient();
    self.world.process_light(LIGHT_STEPS_PER_TICK);
    self.tick_portal()?;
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
    // A player who died in the Nether respawns in the Overworld: the next
    // tick changes dimension first (R249).
    if self.dimension == DimensionId::Overworld {
      self.finish_respawn();
    }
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

  /// Whether the chunk under the player is fully generated and no portal
  /// trip is waiting, so the loading screen can close.
  pub fn spawn_ready(&self) -> bool {
    self.arrival.is_none() && self.is_full(self.player_chunk())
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
    self.level.dimension = self.dimension;
    let now = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("the clock is after the Unix epoch");
    self.level.last_played_ms = u64::try_from(now.as_millis())
      .expect("the time in milliseconds fits a u64");
  }

  /// Step 2: takes finished terrain, loads or requests what is missing,
  /// decorates and finishes chunks, and unloads what is too far.
  fn update_chunks(&mut self) -> Result<(), GameError> {
    if self.pending_respawn && self.dimension != DimensionId::Overworld {
      self.switch_dimension(DimensionId::Overworld)?;
    }
    let centre = self.player_chunk();
    let reach = self.load_radius();
    self.take_finished(centre, reach);
    self.decorate_ready();
    self.finish_ready();
    self.fill_missing(centre, reach)?;
    self.finish_respawn();
    self.finish_arrival();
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

  /// Keeps the chests and the arrow fills that decorating `region` left
  /// pending, under the centre chunk that holds them, until `finish_ready`
  /// fills them (R359).
  ///
  /// # Panics
  ///
  /// When a pending chest or arrow fill lies outside the centre chunk,
  /// since generation records only the centre's own blocks (Spec 3.14.4,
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
    for (at, fill) in region.take_pending_arrows() {
      let holder = at.chunk();
      assert_eq!(
        holder, centre,
        "pending arrows {at:?} are outside {centre:?}"
      );
      self
        .pending_arrows
        .entry(holder)
        .or_default()
        .push((at, fill));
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

  /// Places a filled container at each pending loot position of chunk
  /// `pos`, and a dispenser with its fixed arrows at each pending arrow
  /// fill, and forgets them (Spec 3.14.4, L1372; R359).
  ///
  /// # Panics
  ///
  /// When a pending loot position holds no block, or a block entity
  /// already exists at a pending position, or an arrow fill names more
  /// stacks than a dispenser holds.
  fn fill_pending_chests(&mut self, pos: ChunkPos) {
    let seed = self.world.seed;
    let c = self.world.content();
    for (at, loot) in self.pending_chests.remove(&pos).unwrap_or_default() {
      let state = self
        .world
        .block(at)
        .expect("a pending chest lies in a loaded chunk");
      let kind = c.blocks.kind_of(state);
      let entity = filled_entity(loot, seed, at, kind, c);
      self.block_entities.insert(at, entity);
    }
    for (at, fill) in self.pending_arrows.remove(&pos).unwrap_or_default() {
      self.block_entities.insert(at, arrow_dispenser(fill, c));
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
    let records = self.capture_unloads(far);
    self.save.queue_unloaded(records);
  }

  /// Removes the chunks at `positions` with their scheduled ticks, block
  /// entities, and entities, and returns their save records.
  ///
  /// # Panics
  ///
  /// When a position is not loaded.
  fn capture_unloads(
    &mut self,
    positions: Vec<ChunkPos>,
  ) -> Vec<ChunkRecord> {
    let mut records = Vec::with_capacity(positions.len());
    for pos in positions {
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
    records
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

  /// Step 8a: ticks the brewing stands in the ticking set (Spec 7.6.1;
  /// R402). A stand changes no block state, since the spec's bottle
  /// properties are a gap, so nothing is written back to the world.
  fn tick_brewing_stands(&mut self, ticking: &[ChunkPos]) {
    let positions: Vec<BlockPos> = self
      .block_entities
      .positions()
      .into_iter()
      .filter(|p| ticking.contains(&p.chunk()))
      .collect();
    let content = self.world.content();
    for pos in positions {
      if let Some(BlockEntity::BrewingStand(stand)) =
        self.block_entities.get_mut(pos)
      {
        stand.tick(content);
      }
    }
  }

  /// Step 8b: moves each chest, barrel, and shulker box lid one tick toward
  /// open while a screen shows its block, and sets the `Open` state of a
  /// barrel or shulker box to match (R223, R237).
  fn tick_containers(&mut self) {
    let shown: Vec<BlockPos> = match &self.player.menu {
      Some(menu) => match menu.kind {
        MenuKind::Chest { .. }
        | MenuKind::Barrel
        | MenuKind::ShulkerBox => menu.targets.clone(),
        _ => Vec::new(),
      },
      None => Vec::new(),
    };
    let content = self.world.content();
    let mut writes = Vec::new();
    for pos in self.block_entities.positions() {
      let open = shown.contains(&pos);
      let Some(BlockEntity::Chest(container)) =
        self.block_entities.get_mut(pos)
      else {
        continue;
      };
      container.step_lid(open);
      let state = self
        .world
        .block(pos)
        .expect("a block entity sits in a loaded chunk");
      let kind = content.blocks.kind_of(state);
      let has_open_state = matches!(
        kind,
        BlockKind::Barrel
          | BlockKind::ShulkerBox
          | BlockKind::DyedShulkerBox(_)
      );
      if has_open_state {
        let next =
          content
            .blocks
            .with_value(state, PropertyKey::Open, u8::from(open));
        if next != state {
          writes.push((pos, next));
        }
      }
    }
    for (pos, state) in writes {
      self
        .world
        .set_block(pos, state, SetBlockFlags::DEFAULT)
        .expect("a barrel or shulker box accepts its open state");
    }
  }

  /// Step 8c: runs each hopper in the ticking chunks (Spec 5.11; R308). The
  /// world lists the cells of the hoppers, and a hopper with no store entry
  /// gets an empty one here before its cycle.
  fn tick_hoppers(&mut self, ticking: &[ChunkPos]) {
    for pos in self.world.hoppers_in(ticking) {
      if self.block_entities.get(pos).is_none() {
        let entity = BlockEntity::empty_for(BlockKind::Hopper)
          .expect("a hopper keeps a store");
        self.block_entities.insert(pos, entity);
      }
      hopper::tick(
        pos,
        &self.world,
        &mut self.block_entities,
        &mut self.entities,
      );
    }
  }

  /// Step 9: runs the player with the entity under the crosshair, and
  /// records the block under it.
  fn tick_player(
    &mut self,
    input: &PlayerInput,
    ticking: &[ChunkPos],
  ) -> Vec<PlayerEvent> {
    let eye = self.player.eye_pos();
    let look = self.player.look();
    let entity_to = eye + look * self.player.entity_reach();
    let target = self.entities.raycast(eye, entity_to);
    let mut input = *input;
    // A use on a villager opens its trades, and a use on an animal with
    // its breeding food feeds it. Either takes the use (R431; R432). A
    // use the animal does not take may tame it, saddle it, or ride it
    // (R433).
    if let Some(hit) = target {
      let nearer_block = self.block_nearer(eye, look, hit.distance);
      if input.use_item && !nearer_block {
        let traded = self.open_trade(hit.id);
        let fed = !traded && self.feed_animal(hit.id, ticking);
        let used = !traded && !fed && self.use_on_animal(hit.id, ticking);
        input.use_item = !(traded || fed || used);
      }
    }
    let area = self.player.body.aabb().inflate(1.0, 1.0, 1.0);
    let boxes = self.entities.boxes_in(area);
    let events = {
      let mut ctx = PlayerTickContext {
        world: &mut self.world,
        block_entities: &mut self.block_entities,
        target,
        entity_boxes: &boxes,
        rng: &mut self.rng,
        enchant_seed: self.enchant_seed,
      };
      self.player.tick(&input, &mut ctx)
    };
    self.play_footsteps();
    let eye = self.player.eye_pos();
    let block_to = eye + self.player.look() * self.player.block_reach();
    self.target = self.world.raycast(eye, block_to, FluidMode::Ignore);
    events
  }

  /// Plays the footsteps of the walk since the last tick, at the feet and
  /// heard from the eye (R385, L6298).
  ///
  /// The walk is the walked distance that passed since `footstep_mark`.
  /// Steps play only while the body stands on the ground, is not
  /// sneaking, and is not flying (L6298). Sprinting plays steps at the
  /// same stride, since the spec gives no faster stride (a choice). A
  /// block under the feet in an unloaded chunk plays no step, since its
  /// group is unknown (APPROX; the spec gives no rule).
  fn play_footsteps(&mut self) {
    let from = self.footstep_mark;
    let to = self.player.walked;
    self.footstep_mark = to;
    let stepping = self.player.body.on_ground
      && !self.player.sneaking
      && !self.player.abilities.flying;
    let Some(kind) = self.player.body.ground_kind(&self.world) else {
      return;
    };
    let group = BlockSound::of_kind(kind);
    let feet = self.player.body.pos;
    let listener =
      Listener::new(self.player.eye_pos(), self.player.body.yaw);
    for (step, at) in plan_footsteps(group, from, to, stepping, feet) {
      self.audio.play_footstep_at(step, at, &listener);
    }
  }

  /// Sets the ambient loop from the surroundings of the player's cell,
  /// once a tick (R387, R384).
  ///
  /// A cell in an unloaded chunk has no surroundings, so the loops keep
  /// their state for that tick (APPROX: the spec gives no rule for a cell
  /// that is not loaded, so the fade waits for the chunk).
  fn update_ambient(&self) {
    let cell = BlockPos::containing(self.player.body.pos);
    if let Some(place) = surroundings_at(&self.world, cell) {
      self.audio.set_ambient(place);
    }
  }

  /// Plays the sound of `event` through the session's handle (R380),
  /// centred at full volume (R381).
  fn play(&self, event: SoundEvent) {
    self.audio.play(event.sound());
  }

  /// Plays the sound of `event` at `source`, heard by the player (R381).
  ///
  /// The listener is the player's eye at the player's yaw, the pose the
  /// camera is built from. The session has no camera, so a third-person
  /// view does not move the listener (a gap).
  fn play_at(&self, event: SoundEvent, source: Vec3) {
    let listener =
      Listener::new(self.player.eye_pos(), self.player.body.yaw);
    self.audio.play_at(event.sound(), source, &listener);
  }

  /// Plays the voice or sound of each entity event that has one (R380,
  /// R386). A mob voice plays at the mob's feet, heard from the eye (R381).
  /// The pickups play centred, as the player's own sounds do.
  fn play_entity_sounds(&self, events: &[EntityEvent]) {
    for event in events {
      let Some(sound) = SoundEvent::from_entity_event(event) else {
        continue;
      };
      match event {
        EntityEvent::MobAmbient { pos, .. }
        | EntityEvent::MobHurt { pos, .. }
        | EntityEvent::MobDied { pos, .. } => self.play_at(sound, *pos),
        _ => self.play(sound),
      }
    }
  }

  /// Whether the block under the look ray lies nearer than `distance`, so
  /// that a villager behind it cannot be used (R431).
  fn block_nearer(&self, eye: Vec3, look: Vec3, distance: f64) -> bool {
    let to = eye + look * self.player.block_reach();
    match self.world.raycast(eye, to, FluidMode::Ignore) {
      Some(hit) => (hit.point - eye).length() < distance,
      None => false,
    }
  }

  /// Feeds the animal `id` the held item when it is one of the animal's
  /// breeding foods (Spec 8.5.1; R432), or a horse's feeding food (R433).
  /// Returns whether the animal took it, so that the use is taken and the
  /// food is not eaten.
  fn feed_animal(&mut self, id: EntityId, ticking: &[ChunkPos]) -> bool {
    let mut ctx = mob_context(
      &mut self.world,
      &mut self.player,
      ticking,
      &mut self.rng,
    );
    self.entities.feed(id, Hand::Main, &mut ctx)
  }

  /// Uses the main-hand item, or an empty hand, on the animal `id`: a
  /// taming food, a saddle, or a ride (Spec 8.5.2, 8.5.4; R433). Returns
  /// whether the animal took the use.
  fn use_on_animal(&mut self, id: EntityId, ticking: &[ChunkPos]) -> bool {
    let mut ctx =
      mob_context(&mut self.world, &mut self.player, ticking, &mut self.rng);
    self.entities.tame(id, Hand::Main, &mut ctx)
      || self.entities.saddle(id, Hand::Main, &mut ctx)
      || self.entities.ride(id, Hand::Main, &mut ctx)
  }

  /// Opens the trading screen of the villager `id` (R431; Spec 7.11.5).
  /// Returns whether `id` is a villager, so its use is taken even when no
  /// screen opens: the villager has no job (L3104), or a screen is open.
  ///
  /// The trades of a villager are drawn from its profession the first time
  /// its screen opens, and kept on the mob. The restock is checked on each
  /// opening (APPROX timing, see `TradeList::refresh`).
  fn open_trade(&mut self, id: EntityId) -> bool {
    let Some(entity) = self.entities.get(id) else {
      return false;
    };
    let EntityKind::Mob(mob) = &entity.kind else {
      return false;
    };
    if mob.kind != MobKind::Villager {
      return false;
    }
    if self.player.menu.is_some() {
      return true;
    }
    let centre = BlockPos::containing(entity.body.pos);
    let existing = mob.trades.clone();
    let list = match existing {
      Some(list) => Some(list),
      None => match Job::from_sites(&self.workstations_near(centre)) {
        Job::Unemployed => None,
        Job::Profession(profession) => {
          Some(TradeList::new(profession, &mut self.rng))
        }
      },
    };
    if let Some(mut list) = list {
      list.refresh(self.world.game_time);
      self.player.menu = Some(Menu::trading(id, list));
    }
    true
  }

  /// The workstation blocks within `JOB_SITE_RANGE` of `centre`, each with
  /// its distance, for `Job::from_sites` (L3104, L3106).
  ///
  /// APPROX: the search is the cube of the range around `centre`, kept to
  /// the blocks within the range's sphere. A block in an unloaded chunk
  /// does not count.
  fn workstations_near(&self, centre: BlockPos) -> Vec<(BlockKind, f64)> {
    let content = self.world.content();
    let reach = JOB_SITE_RANGE.floor() as i32;
    let mut sites = Vec::new();
    for dx in -reach..=reach {
      for dy in -reach..=reach {
        for dz in -reach..=reach {
          let squared = dx * dx + dy * dy + dz * dz;
          let distance = f64::from(squared).sqrt();
          if distance > JOB_SITE_RANGE {
            continue;
          }
          let pos =
            BlockPos::new(centre.x + dx, centre.y + dy, centre.z + dz);
          let Some(state) = self.world.block(pos) else {
            continue;
          };
          let kind = content.blocks.kind_of(state);
          if Profession::for_job_site(kind).is_some() {
            sites.push((kind, distance));
          }
        }
      }
    }
    sites
  }

  /// Step 10: routes one player event to the crate that handles it.
  fn route_player_event(
    &mut self,
    event: PlayerEvent,
    ticking: &[ChunkPos],
  ) {
    if let Some(sound) = SoundEvent::from_player_event(&event) {
      // R381: a block's sound comes from the centre of that block.
      match &event {
        PlayerEvent::BlockBroken { pos, .. }
        | PlayerEvent::BlockPlaced { pos, .. } => {
          self.play_at(sound, block_centre(*pos));
        }
        _ => self.play(sound),
      }
    }
    match event {
      PlayerEvent::BlockBroken { pos, drops, xp } => {
        let at = block_centre(pos);
        self.entities.drop_stacks(at, drops, &mut self.rng);
        self.entities.drop_xp(at, xp);
      }
      PlayerEvent::BlockPlaced { .. } => {}
      PlayerEvent::PearlThrown { pos, velocity } => {
        self.entities.shoot_pearl(pos, velocity);
      }
      PlayerEvent::Thrown { kind, pos, velocity } => {
        self.entities.shoot_thrown(kind, pos, velocity);
      }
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
    self.play_entity_sounds(&events);
    let mut explosions = Vec::new();
    for event in events {
      match event {
        EntityEvent::Message(text) => self.chat.push(text),
        EntityEvent::Exploded(explosion) => explosions.push(explosion),
        EntityEvent::ItemPickedUp
        | EntityEvent::ExperiencePickedUp { .. }
        | EntityEvent::MobAmbient { .. }
        | EntityEvent::MobHurt { .. }
        | EntityEvent::MobDied { .. } => {}
      }
    }
    explosions
  }

  /// Step 11b: settles each pressure plate that an entity stands in, and
  /// each plate still powered from an earlier press (Spec 5.7.2; R302).
  /// Every entity presses a wooden or weighted plate, items and projectiles
  /// included, and only the living (mobs and the player) press a stone
  /// plate. The count comes from the entities' boxes, so the plates are
  /// found from the entities and not scanned in the world.
  fn tick_pressure_plates(&mut self) {
    let mut occupied: HashMap<BlockPos, (u32, u32)> = HashMap::new();
    let mut bodies = self.entities.occupant_boxes();
    bodies.push((self.player.body.aabb(), true));
    for (body, living) in bodies {
      for cell in plate_cells(body) {
        if !plate_sensor(cell).intersects(&body) {
          continue;
        }
        let count = occupied.entry(cell).or_insert((0, 0));
        count.0 += 1;
        if living {
          count.1 += 1;
        }
      }
    }
    // Sorted, so that the plates settle in the same order every run.
    let mut cells: Vec<BlockPos> = occupied
      .keys()
      .copied()
      .chain(self.pressed_plates.iter().copied())
      .collect();
    cells.sort_by_key(|p| (p.x, p.y, p.z));
    cells.dedup();
    let mut pressed = HashSet::new();
    for cell in cells {
      let (all, living) = occupied.get(&cell).copied().unwrap_or((0, 0));
      if self.world.settle_pressure_plate(cell, all, living) {
        pressed.insert(cell);
      }
    }
    self.pressed_plates = pressed;
  }

  /// Step 11c: settles each Tripwire string that an entity touches, and
  /// each string touched at the last tick (Spec 5.8.7; R311). Every entity
  /// touches a string, items and arrows included, and so does the player
  /// (L2217). The strings are found from the entities' boxes, as the plates
  /// are, so the world is not scanned for them.
  fn tick_tripwires(&mut self) {
    let mut touched: HashSet<BlockPos> = HashSet::new();
    let mut bodies = self.entities.occupant_boxes();
    bodies.push((self.player.body.aabb(), true));
    for (body, _) in bodies {
      for cell in plate_cells(body) {
        let Some(along_x) = self.world.tripwire_runs_x(cell) else {
          continue;
        };
        if tripwire_sensor(cell, along_x).intersects(&body) {
          touched.insert(cell);
        }
      }
    }
    // Sorted, so that the strings settle in the same order every run.
    let mut cells: Vec<BlockPos> = touched
      .iter()
      .chain(self.tripwire_touched.iter())
      .copied()
      .collect();
    cells.sort_by_key(|p| (p.x, p.y, p.z));
    cells.dedup();
    for cell in cells {
      self.world.settle_tripwire(cell, touched.contains(&cell));
    }
    self.tripwire_touched = touched;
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
      let stacks =
        explosion_drop_stacks(&mut self.block_entities, pos, drop, c);
      self.entities.drop_stacks(block_centre(pos), stacks, &mut self.rng);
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
      // R305: a Note Block plays its note. The sound and its pitch are not
      // played yet (a gap, L2163, L6250), so the event is received and
      // dropped here.
      WorldEvent::NotePlayed { .. } => {}
      // R307: a Dispenser or Dropper's action, and a Crafter's check, run
      // here, where the block entities and the item entities are held.
      WorldEvent::DispenserTriggered { pos } => {
        triggered::dispense(
          pos,
          &self.world,
          &mut self.block_entities,
          &mut self.entities,
          &mut self.rng,
        );
      }
      WorldEvent::CrafterTriggered { pos } => {
        triggered::craft(
          pos,
          &self.world,
          &mut self.block_entities,
          &mut self.entities,
          &mut self.rng,
        );
      }
      WorldEvent::BlockEntityLost { pos, .. } => self.lose_entry(pos),
      WorldEvent::PortalLit { frame } => {
        self.remember_portal(self.dimension, frame.corner);
      }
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
      BlockEntity::Dispenser(mut grid)
      | BlockEntity::Dropper(mut grid)
      | BlockEntity::Crafter(mut grid) => grid.take_all(),
      BlockEntity::Hopper(h) => {
        h.into_store().into_slots().into_iter().flatten().collect()
      }
      BlockEntity::Furnace(furnace) => {
        [furnace.input, furnace.fuel, furnace.output]
          .into_iter()
          .flatten()
          .collect()
      }
      BlockEntity::BrewingStand(stand) => {
        let stand = *stand;
        stand
          .bottles
          .into_iter()
          .flatten()
          .chain(stand.ingredient)
          .chain(stand.fuel)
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
pub(crate) fn block_centre(pos: BlockPos) -> Vec3 {
  Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y) + 0.5,
    f64::from(pos.z) + 0.5,
  )
}

/// The sensing box of the pressure plate at `cell`: its 14 by 14 footprint
/// from the floor of the cell up to `PLATE_SENSE_HEIGHT` (R302).
fn plate_sensor(cell: BlockPos) -> Aabb {
  let x = f64::from(cell.x);
  let y = f64::from(cell.y);
  let z = f64::from(cell.z);
  Aabb::new(
    Vec3::new(x + PLATE_INSET, y, z + PLATE_INSET),
    Vec3::new(
      x + 1.0 - PLATE_INSET,
      y + PLATE_SENSE_HEIGHT,
      z + 1.0 - PLATE_INSET,
    ),
  )
}

/// The sensing box of the Tripwire string at `cell`, running along x when
/// `along_x` and along z otherwise: its full cell length, and the thin
/// band of `TRIPWIRE_ACROSS` across its line (R311).
fn tripwire_sensor(cell: BlockPos, along_x: bool) -> Aabb {
  let x = f64::from(cell.x);
  let y = f64::from(cell.y);
  let z = f64::from(cell.z);
  let (lo, hi) = TRIPWIRE_ACROSS;
  let (min, max) = if along_x {
    (
      Vec3::new(x, y + TRIPWIRE_LOW, z + lo),
      Vec3::new(x + 1.0, y + TRIPWIRE_HIGH, z + hi),
    )
  } else {
    (
      Vec3::new(x + lo, y + TRIPWIRE_LOW, z),
      Vec3::new(x + hi, y + TRIPWIRE_HIGH, z + 1.0),
    )
  };
  Aabb::new(min, max)
}

/// The cells whose sensing box may meet `body`: the cells under its
/// footprint, from one below its feet up to its top (R302).
fn plate_cells(body: Aabb) -> Vec<BlockPos> {
  let x0 = body.min.x.floor() as i32;
  let x1 = body.max.x.floor() as i32;
  let y0 = body.min.y.floor() as i32 - 1;
  let y1 = body.max.y.floor() as i32;
  let z0 = body.min.z.floor() as i32;
  let z1 = body.max.z.floor() as i32;
  let mut cells = Vec::new();
  for x in x0..=x1 {
    for y in y0..=y1 {
      for z in z0..=z1 {
        cells.push(BlockPos::new(x, y, z));
      }
    }
  }
  cells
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

/// The stacks one explosion drop becomes. A shulker box's contents ride on
/// its item (R247): its block entity is taken here, before step 13 routes
/// the BlockEntityLost event of the blast, which then finds no entry and
/// spills nothing. Any other drop is one stack, and its block entity
/// spills later through `lose_entry`.
fn explosion_drop_stacks(
  entities: &mut BlockEntities,
  pos: BlockPos,
  drop: ItemDrop,
  c: &Content,
) -> Vec<ItemStack> {
  let stack = ItemStack::new(drop.item, drop.count, c);
  if !stack.is_shulker_box(c) {
    return vec![stack];
  }
  match entities.remove(pos) {
    Some(entity) => drops_with_contents(vec![stack], entity, c),
    None => vec![stack],
  }
}

/// The loot table that fills a chest of the kind `loot` names, or `None`
/// when the chest is left empty.
///
/// The monster room chest has no table, since the spec names no items for
/// it [L884]. Its contents are a gap, so it stays empty (R352).
fn chest_table(loot: ChestLoot) -> Option<&'static LootTable> {
  match loot {
    ChestLoot::Igloo => Some(&IGLOO_CHEST),
    ChestLoot::BuriedTreasure => Some(&BURIED_TREASURE_CHEST),
    ChestLoot::DesertPyramid => Some(&DESERT_PYRAMID_CHEST),
    ChestLoot::JungleTemple => Some(&JUNGLE_TEMPLE_CHEST),
    ChestLoot::ShipwreckSupply => Some(&SHIPWRECK_SUPPLY_CHEST),
    ChestLoot::ShipwreckMap => Some(&SHIPWRECK_MAP_CHEST),
    ChestLoot::ShipwreckTreasure => Some(&SHIPWRECK_TREASURE_CHEST),
    ChestLoot::OceanRuinSmall => Some(&OCEAN_RUIN_SMALL_CHEST),
    ChestLoot::OceanRuinBig => Some(&OCEAN_RUIN_BIG_CHEST),
    ChestLoot::Mineshaft => Some(&MINESHAFT_CHEST),
    ChestLoot::StrongholdCorridor => Some(&STRONGHOLD_CORRIDOR_CHEST),
    ChestLoot::StrongholdCrossing => Some(&STRONGHOLD_CROSSING_CHEST),
    ChestLoot::StrongholdLibrary => Some(&STRONGHOLD_LIBRARY_CHEST),
    ChestLoot::VillagePlainsHouse => Some(&VILLAGE_PLAINS_HOUSE_CHEST),
    ChestLoot::VillageDesertHouse => Some(&VILLAGE_DESERT_HOUSE_CHEST),
    ChestLoot::VillageSavannaHouse => Some(&VILLAGE_SAVANNA_HOUSE_CHEST),
    ChestLoot::VillageSnowyHouse => Some(&VILLAGE_SNOWY_HOUSE_CHEST),
    ChestLoot::VillageTaigaHouse => Some(&VILLAGE_TAIGA_HOUSE_CHEST),
    ChestLoot::VillageArmorer => Some(&VILLAGE_ARMORER_CHEST),
    ChestLoot::VillageButcher => Some(&VILLAGE_BUTCHER_CHEST),
    ChestLoot::VillageCartographer => Some(&VILLAGE_CARTOGRAPHER_CHEST),
    ChestLoot::VillageFisher => Some(&VILLAGE_FISHER_CHEST),
    ChestLoot::VillageFletcher => Some(&VILLAGE_FLETCHER_CHEST),
    ChestLoot::VillageMason => Some(&VILLAGE_MASON_CHEST),
    ChestLoot::VillageShepherd => Some(&VILLAGE_SHEPHERD_CHEST),
    ChestLoot::VillageTannery => Some(&VILLAGE_TANNERY_CHEST),
    ChestLoot::VillageTemple => Some(&VILLAGE_TEMPLE_CHEST),
    ChestLoot::VillageToolsmith => Some(&VILLAGE_TOOLSMITH_CHEST),
    ChestLoot::VillageWeaponsmith => Some(&VILLAGE_WEAPONSMITH_CHEST),
    ChestLoot::PillagerOutpost => Some(&PILLAGER_OUTPOST_CHEST),
    ChestLoot::AbandonedCampChest => Some(&ABANDONED_CAMP_CHEST),
    ChestLoot::AbandonedCampBarrel => Some(&ABANDONED_CAMP_BARREL),
    ChestLoot::AbandonedCampSecret => Some(&ABANDONED_CAMP_SECRET_CHEST),
    ChestLoot::TrialChamberEntrance => Some(&TRIAL_CHAMBER_ENTRANCE_CHEST),
    ChestLoot::TrialChamberSupply => Some(&TRIAL_CHAMBER_SUPPLY_CHEST),
    ChestLoot::TrialChamberCorridor => Some(&TRIAL_CHAMBER_CORRIDOR_CHEST),
    ChestLoot::TrialChamberIntersection => {
      Some(&TRIAL_CHAMBER_INTERSECTION_CHEST)
    }
    ChestLoot::TrialChamberIntersectionBarrel => {
      Some(&TRIAL_CHAMBER_INTERSECTION_BARREL)
    }
    ChestLoot::TrialChamberCorridorDispenser => {
      Some(&TRIAL_CHAMBER_CORRIDOR_DISPENSER)
    }
    ChestLoot::TrialChamberChamberDispenser => {
      Some(&TRIAL_CHAMBER_CHAMBER_DISPENSER)
    }
    ChestLoot::AncientCity => Some(&ANCIENT_CITY_CHEST),
    ChestLoot::AncientCityIceBox => Some(&ANCIENT_CITY_ICE_BOX_CHEST),
    ChestLoot::WoodlandMansion => Some(&WOODLAND_MANSION_CHEST),
    ChestLoot::RuinedPortal => Some(&RUINED_PORTAL_CHEST),
    ChestLoot::NetherBridge => Some(&NETHER_BRIDGE_CHEST),
    ChestLoot::BastionOther => Some(&BASTION_OTHER_CHEST),
    ChestLoot::BastionBridge => Some(&BASTION_BRIDGE_CHEST),
    ChestLoot::BastionHoglinStable => Some(&BASTION_HOGLIN_STABLE_CHEST),
    ChestLoot::BastionTreasure => Some(&BASTION_TREASURE_CHEST),
    ChestLoot::MonsterRoom => None,
  }
}

/// A chest of `CHEST_SLOTS` slots, filled by one roll of the table of
/// `loot`, or left empty when `loot` has no table (R352). The roll draws
/// from the world seed and the chest's position, so one chest always gets
/// the same contents.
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
  fill_container(loot, seed, at, c, CHEST_SLOTS)
}

/// A container of `slots` slots, filled by one roll of the table of
/// `loot` at `at` (Spec 3.14.4, L1372; R359).
fn fill_container(
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  c: &Content,
  slots: usize,
) -> Container {
  let mut chest = Container::new(slots);
  let Some(table) = chest_table(loot) else {
    return chest;
  };
  let mut rng = Rng::for_block(seed, CHEST_LOOT_SALT, at);
  let stacks = table.roll(&mut rng, c);
  for stack in stacks {
    let free = (0..chest.len()).find(|&i| chest.slot(i).is_none());
    let i = free.expect("a generated chest has a free slot per stack");
    *chest.slot_mut(i) = Some(stack);
  }
  chest
}

/// The block entity that a pending loot fills at `at`, sized for `kind`:
/// a dispenser holds its 9 slots (R359), and any other container a chest's
/// `CHEST_SLOTS`.
fn filled_entity(
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  kind: BlockKind,
  c: &Content,
) -> BlockEntity {
  match kind {
    BlockKind::Dispenser => {
      BlockEntity::Dispenser(fill_container(
        loot,
        seed,
        at,
        c,
        DISPENSER_SLOTS,
      ))
    }
    _ => BlockEntity::Chest(fill_chest(loot, seed, at, c)),
  }
}

/// The dispenser that holds the fixed arrows of `fill` in its first slots,
/// one stack of `fill.count()` arrows in each (R359). The arrows are a
/// fixed content, not loot, so no table rolls them.
///
/// # Panics
///
/// When `fill` names more stacks than a dispenser has slots.
fn arrow_dispenser(fill: ArrowFill, c: &Content) -> BlockEntity {
  let picks = usize::from(fill.picks());
  assert!(
    picks <= DISPENSER_SLOTS,
    "an arrow fill of {picks} stacks does not fit a dispenser"
  );
  let arrow = c.items.id(ItemKind::Arrow);
  let mut grid = Container::new(DISPENSER_SLOTS);
  for i in 0..picks {
    *grid.slot_mut(i) = Some(ItemStack::new(arrow, fill.count(), c));
  }
  BlockEntity::Dispenser(grid)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::command::Command;
  use haiku_content::{BlockKind, FoodKind, ItemKind, RockKind};
  use haiku_core::DimensionHeights;
  use haiku_items::Hopper;
  use haiku_save::SaveLayout;
  use haiku_world::{
    Chunk, Clock, Difficulty, GameRules, SetBlockFlags, Weather,
  };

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
      dimension: haiku_core::DimensionId::Overworld,
      portals: Vec::new(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    Session::create(save, level, c, 1, audio).expect("the session opens")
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
  fn r352_a_monster_room_chest_is_left_empty() {
    let c = Content::get();
    let at = BlockPos::new(5, 20, 9);
    for seed in 0..32 {
      let chest = fill_chest(ChestLoot::MonsterRoom, seed, at, c);
      let filled = (0..chest.len())
        .filter(|&i| chest.slot(i).is_some())
        .count();
      assert_eq!(filled, 0, "seed {seed} filled a monster room chest");
    }
  }

  #[test]
  fn r352_a_buried_treasure_chest_holds_its_heart_and_listed_items() {
    let c = Content::get();
    let at = BlockPos::new(9, 63, 9);
    let mut listed: Vec<ItemKind> = BURIED_TREASURE_CHEST
      .guaranteed
      .iter()
      .map(|&(item, _)| item)
      .collect();
    for pool in BURIED_TREASURE_CHEST.pools {
      listed.extend(pool.entries.iter().filter_map(|e| e.item));
    }
    for seed in 0..64 {
      let chest = fill_chest(ChestLoot::BuriedTreasure, seed, at, c);
      let stacks: Vec<&ItemStack> =
        (0..chest.len()).filter_map(|i| chest.slot(i)).collect();
      let heart = ItemKind::HeartOfTheSea;
      assert!(
        stacks.iter().any(|s| s.def(c).kind == heart),
        "seed {seed} has no heart of the sea"
      );
      for stack in stacks {
        assert!(
          listed.contains(&stack.def(c).kind),
          "seed {seed} has an unlisted item"
        );
      }
    }
  }

  #[test]
  fn r354_a_pending_shipwreck_chest_is_placed_filled() {
    let dir = scratch("shipwreck");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::ShipwreckTreasure)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::ShipwreckTreasure, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r354_a_pending_ocean_ruin_chest_is_placed_filled() {
    let dir = scratch("ocean_ruin");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::OceanRuinSmall)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::OceanRuinSmall, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r355_a_pending_mineshaft_chest_is_placed_filled() {
    let dir = scratch("mineshaft");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::Mineshaft)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::Mineshaft, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r355_a_pending_stronghold_library_chest_is_placed_filled() {
    let dir = scratch("stronghold_library");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::StrongholdLibrary)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::StrongholdLibrary, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r357_a_pending_village_chest_is_placed_filled() {
    let dir = scratch("village_chest");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::VillagePlainsHouse)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::VillagePlainsHouse, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r358_a_pending_camp_barrel_is_placed_filled() {
    let dir = scratch("camp_barrel");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::AbandonedCampBarrel)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::AbandonedCampBarrel, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r358_a_pending_trial_chest_is_placed_filled() {
    let dir = scratch("trial_chest");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::TrialChamberSupply)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::TrialChamberSupply, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r358_every_new_chest_loot_names_a_table() {
    let new = [
      ChestLoot::PillagerOutpost,
      ChestLoot::AbandonedCampChest,
      ChestLoot::AbandonedCampBarrel,
      ChestLoot::AbandonedCampSecret,
      ChestLoot::TrialChamberEntrance,
      ChestLoot::TrialChamberSupply,
      ChestLoot::TrialChamberCorridor,
      ChestLoot::TrialChamberIntersection,
      ChestLoot::TrialChamberIntersectionBarrel,
      ChestLoot::AncientCity,
      ChestLoot::AncientCityIceBox,
      ChestLoot::WoodlandMansion,
    ];
    for loot in new {
      assert!(chest_table(loot).is_some(), "{loot:?} names no table");
    }
  }

  #[test]
  fn r359_a_pending_trial_dispenser_is_placed_filled() {
    let dir = scratch("trial_dispenser");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    let c = Content::get();
    let dispenser = c.blocks.default_state(BlockKind::Dispenser);
    session
      .world
      .set_block(at, dispenser, SetBlockFlags::DEFAULT)
      .expect("a loaded block takes a dispenser");
    let loot = ChestLoot::TrialChamberCorridorDispenser;
    session.pending_chests.insert(centre, vec![(at, loot)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let expected = BlockEntity::Dispenser(fill_container(
      loot,
      7,
      at,
      c,
      DISPENSER_SLOTS,
    ));
    assert_eq!(entity, Some(&expected));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r359_a_pending_arrow_fill_is_placed_in_the_dispenser() {
    let dir = scratch("arrow_fill");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    let c = Content::get();
    let dispenser = c.blocks.default_state(BlockKind::Dispenser);
    session
      .world
      .set_block(at, dispenser, SetBlockFlags::DEFAULT)
      .expect("a loaded block takes a dispenser");
    let fill = ArrowFill::new(2, 4);
    session.pending_arrows.insert(centre, vec![(at, fill)]);
    session.finish_ready();
    let Some(BlockEntity::Dispenser(grid)) = session.block_entities.get(at)
    else {
      panic!("the arrow fill places a dispenser at {at:?}");
    };
    let arrow = c.items.id(ItemKind::Arrow);
    for i in 0..2 {
      let stack = grid.slot(i).expect("a stack in each pick");
      assert_eq!(stack.item, arrow, "slot {i} holds arrows");
      assert_eq!(stack.count, 4, "slot {i} holds four");
    }
    assert!(grid.slot(2).is_none(), "no third stack is written");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r359_every_new_dispenser_loot_names_a_table() {
    let new = [
      ChestLoot::TrialChamberCorridorDispenser,
      ChestLoot::TrialChamberChamberDispenser,
    ];
    for loot in new {
      assert!(chest_table(loot).is_some(), "{loot:?} names no table");
    }
  }

  #[test]
  fn r356_a_pending_ruined_portal_chest_is_placed_filled() {
    let dir = scratch("ruined_portal");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::RuinedPortal)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::RuinedPortal, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r356_a_pending_bastion_treasure_chest_is_placed_filled() {
    let dir = scratch("bastion_treasure");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::BastionTreasure)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::BastionTreasure, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r355_the_stronghold_corridor_and_crossing_chests_are_filled() {
    let dir = scratch("stronghold_corridor");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let corridor = BlockPos::new(9, 63, 9);
    let crossing = BlockPos::new(10, 63, 9);
    session.pending_chests.insert(
      centre,
      vec![
        (corridor, ChestLoot::StrongholdCorridor),
        (crossing, ChestLoot::StrongholdCrossing),
      ],
    );
    session.finish_ready();
    let c = Content::get();
    let want = fill_chest(ChestLoot::StrongholdCorridor, 7, corridor, c);
    let got = session.block_entities.get(corridor);
    assert_eq!(got, Some(&BlockEntity::Chest(want)));
    let want = fill_chest(ChestLoot::StrongholdCrossing, 7, crossing, c);
    let got = session.block_entities.get(crossing);
    assert_eq!(got, Some(&BlockEntity::Chest(want)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r353_a_pending_desert_pyramid_chest_is_placed_filled() {
    let dir = scratch("desert_pyramid");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::DesertPyramid)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::DesertPyramid, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r353_a_pending_jungle_temple_chest_is_placed_filled() {
    let dir = scratch("jungle_temple");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::JungleTemple)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::JungleTemple, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r352_a_pending_monster_room_chest_is_placed_empty() {
    let dir = scratch("monster_room");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(5, 20, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::MonsterRoom)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let empty = Container::new(CHEST_SLOTS);
    assert_eq!(entity, Some(&BlockEntity::Chest(empty)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r352_a_pending_buried_treasure_chest_is_placed_filled() {
    let dir = scratch("buried_treasure");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(9, 63, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::BuriedTreasure)]);
    session.finish_ready();
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::BuriedTreasure, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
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
  fn r247_an_exploded_shulker_box_keeps_its_contents_on_its_item() {
    let c = Content::get();
    let at = BlockPos::new(5, 64, 9);
    let mut entities = BlockEntities::new();
    let mut slots = vec![None; 27];
    slots[3] = Some(ItemStack::of(ItemKind::Stick, 5, c));
    entities
      .insert(at, BlockEntity::Chest(Container::from_slots(slots.clone())));
    let shulker = c.items.id(ItemKind::Block(BlockKind::ShulkerBox));
    let drop = ItemDrop { item: shulker, count: 1 };
    let stacks = explosion_drop_stacks(&mut entities, at, drop, c);
    assert_eq!(stacks.len(), 1, "a loose stack spilled: {stacks:?}");
    assert_eq!(stacks[0].contents, Some(slots));
    assert!(entities.get(at).is_none(), "the box's entry is left behind");
  }

  #[test]
  fn r247_an_exploded_chest_still_spills_through_its_entry() {
    let c = Content::get();
    let at = BlockPos::new(5, 64, 9);
    let mut entities = BlockEntities::new();
    entities.insert(at, BlockEntity::Chest(Container::new(27)));
    let chest = c.items.id(ItemKind::Block(BlockKind::Chest));
    let drop = ItemDrop { item: chest, count: 1 };
    let stacks = explosion_drop_stacks(&mut entities, at, drop, c);
    assert_eq!(stacks.len(), 1);
    assert!(stacks[0].contents.is_none());
    assert!(entities.get(at).is_some(), "the chest's entry was taken");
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

  /// The plain items of R197, by catalog name.
  const R197_ITEMS: [&str; 23] = [
    "ender_pearl",
    "blaze_powder",
    "ender_eye",
    "ghast_tear",
    "magma_cream",
    "nether_star",
    "fermented_spider_eye",
    "glistering_melon_slice",
    "glowstone_dust",
    "honeycomb",
    "ink_sac",
    "glow_ink_sac",
    "nautilus_shell",
    "heart_of_the_sea",
    "prismarine_shard",
    "prismarine_crystals",
    "rabbit_hide",
    "rabbit_foot",
    "shulker_shell",
    "slime_ball",
    "echo_shard",
    "amethyst_shard",
    "phantom_membrane",
  ];

  #[test]
  fn every_r197_item_can_be_given_and_is_counted_in_the_inventory() {
    let dir = scratch("r197_items");
    let mut session = empty_session(&dir);
    session.level.commands_allowed = true;
    let c = Content::get();
    for name in R197_ITEMS {
      let item = c.items.by_name(name).expect("the item is in the catalog");
      Command::Give { item, count: 1 }
        .execute(&mut session)
        .expect("give gives the item");
      let held = session.player.inventory.count(item);
      assert_eq!(held, 1, "{name} is not in the inventory");
    }
  }

  #[test]
  fn ender_pearls_stack_to_sixteen() {
    let c = Content::get();
    let item = c
      .items
      .by_name("ender_pearl")
      .expect("the item is in the catalog");
    assert_eq!(c.items.def(item).max_stack, 16);
  }

  /// Lays a stone floor at y 60 over the test area, puts the player on
  /// it, and sets a stone block at `wall` (R367).
  fn r367_floor_and_wall(session: &mut Session, wall: BlockPos) {
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    for x in -8..=8 {
      for z in -8..=8 {
        session
          .world
          .set_block(BlockPos::new(x, 60, z), stone, SetBlockFlags::DEFAULT)
          .expect("the floor is written");
      }
    }
    session.player.body.pos = Vec3::new(0.5, 61.0, 0.5);
    session
      .world
      .set_block(wall, stone, SetBlockFlags::DEFAULT)
      .expect("the wall is written");
  }

  #[test]
  fn r367_a_thrown_egg_is_removed_at_a_wall_and_breaks_nothing() {
    let dir = scratch("r367_egg");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let wall = BlockPos::new(3, 61, 0);
    r367_floor_and_wall(&mut session, wall);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    let throw = PlayerEvent::Thrown {
      kind: haiku_content::ThrownKind::Egg,
      pos: Vec3::new(0.5, 61.5, 0.5),
      velocity: Vec3::new(1.0, 0.0, 0.0),
    };
    session.route_player_event(throw, &[centre]);
    for _ in 0..10 {
      session.tick(&PlayerInput::default()).expect("the tick runs");
    }
    let ids = session.entities.ids();
    let thrown = ids.iter().any(|id| {
      let kind = session.entities.get(*id).map(|e| &e.kind);
      matches!(kind, Some(haiku_mobs::EntityKind::Thrown(_)))
    });
    assert!(!thrown, "the egg is removed by its hit");
    assert_eq!(session.world.block(wall), Some(stone), "the wall stands");
  }

  #[test]
  fn r367_a_thrown_experience_bottle_releases_orbs_at_a_wall() {
    let dir = scratch("r367_bottle");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    r367_floor_and_wall(&mut session, BlockPos::new(3, 61, 0));
    let throw = PlayerEvent::Thrown {
      kind: haiku_content::ThrownKind::ExperienceBottle,
      pos: Vec3::new(0.5, 61.5, 0.5),
      velocity: Vec3::new(1.0, 0.0, 0.0),
    };
    session.route_player_event(throw, &[centre]);
    for _ in 0..10 {
      session.tick(&PlayerInput::default()).expect("the tick runs");
    }
    let ids = session.entities.ids();
    let orbs = ids
      .iter()
      .filter(|id| {
        let kind = session.entities.get(**id).map(|e| &e.kind);
        matches!(kind, Some(haiku_mobs::EntityKind::ExperienceOrb(_)))
      })
      .count();
    assert!(orbs >= 1, "the bottle released experience orbs");
  }

  #[test]
  fn a_thrown_pearl_teleports_the_player_and_costs_five_health() {
    let dir = scratch("pearl_landing");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    for x in -8..=8 {
      for z in -8..=8 {
        session
          .world
          .set_block(BlockPos::new(x, 60, z), stone, SetBlockFlags::DEFAULT)
          .expect("the floor is written");
      }
    }
    session.player.body.pos = Vec3::new(0.5, 61.0, 0.5);
    let throw = PlayerEvent::PearlThrown {
      pos: Vec3::new(6.5, 70.0, 6.5),
      velocity: Vec3::ZERO,
    };
    session.route_player_event(throw, &[centre]);
    // Stop on the tick the player arrives, before natural regeneration.
    for _ in 0..200 {
      session
        .tick(&PlayerInput::default())
        .expect("the tick runs");
      let feet = session.player.body.pos;
      if (feet.x - 6.5).abs() < 0.5 {
        break;
      }
    }
    let feet = session.player.body.pos;
    assert!((feet.x - 6.5).abs() < 0.5, "the player is at {feet:?}");
    assert!((feet.z - 6.5).abs() < 0.5, "the player is at {feet:?}");
    assert_eq!(session.player.health, session.player.max_health() - 5.0);
  }

  /// A stone floor at y 60 under a plate of `kind` at (0, 61, 0), with dust
  /// at (1, 61, 0) beside the plate (R302). Returns the plate and the dust.
  fn plate_with_dust(
    session: &mut Session,
    kind: BlockKind,
  ) -> (BlockPos, BlockPos) {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for pos in [BlockPos::new(0, 60, 0), BlockPos::new(1, 60, 0)] {
      session
        .world
        .set_block(pos, stone, SetBlockFlags::DEFAULT)
        .expect("the floor is written");
    }
    let plate = BlockPos::new(0, 61, 0);
    let dust = BlockPos::new(1, 61, 0);
    let plate_state = c.blocks.default_state(kind);
    session
      .world
      .set_block(plate, plate_state, SetBlockFlags::DEFAULT)
      .expect("the plate is written");
    let wire = c.blocks.default_state(BlockKind::RedstoneWire);
    session
      .world
      .set_block(dust, wire, SetBlockFlags::DEFAULT)
      .expect("the dust is written");
    (plate, dust)
  }

  #[test]
  fn r302_an_item_on_a_wooden_plate_powers_it() {
    let dir = scratch("plate_item_wood");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let kind = BlockKind::WoodPressurePlate(haiku_content::WoodType::Oak);
    let (_, dust) = plate_with_dust(&mut session, kind);
    // An item lies on the plate: its feet at the top of the plate.
    let feet = Vec3::new(0.5, 61.0625, 0.5);
    let mut rng = Rng::new(3);
    let stack = ItemStack::of(ItemKind::Stick, 1, Content::get());
    session.entities.drop_stacks(feet, vec![stack], &mut rng);
    assert_eq!(session.world.power_at(dust), 0, "not scanned yet");
    session.tick_pressure_plates();
    assert_eq!(session.world.power_at(dust), 15, "the item presses wood");
  }

  #[test]
  fn r302_an_item_on_a_stone_plate_does_not_power_it() {
    let dir = scratch("plate_item_stone");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (_, dust) =
      plate_with_dust(&mut session, BlockKind::StonePressurePlate);
    let feet = Vec3::new(0.5, 61.0625, 0.5);
    let mut rng = Rng::new(3);
    let stack = ItemStack::of(ItemKind::Stick, 1, Content::get());
    session.entities.drop_stacks(feet, vec![stack], &mut rng);
    session.tick_pressure_plates();
    assert_eq!(session.world.power_at(dust), 0, "an item is not living");
  }

  #[test]
  fn r302_a_player_standing_on_a_stone_plate_powers_it() {
    let dir = scratch("plate_player_stone");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (_, dust) =
      plate_with_dust(&mut session, BlockKind::StonePressurePlate);
    session.player.body.pos = Vec3::new(0.5, 61.0625, 0.5);
    session.tick_pressure_plates();
    assert_eq!(session.world.power_at(dust), 15, "the player is living");
  }

  /// Lays a floor under a tripwire line at y 61 from x 0 to 4, with its two
  /// hooks, the string between them, and dust beside the first hook. Returns
  /// the dust cell (R311).
  fn tripwire_line(session: &mut Session) -> BlockPos {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in -1..=4 {
      session
        .world
        .set_block(BlockPos::new(x, 60, 0), stone, SetBlockFlags::DEFAULT)
        .expect("the floor is written");
    }
    let hook = c.blocks.default_state(BlockKind::TripwireHook);
    // Floor hooks: the first faces east (index 1), the second west (3).
    let east = c.blocks.with_value(hook, PropertyKey::HorizontalFacing, 1);
    let west = c.blocks.with_value(hook, PropertyKey::HorizontalFacing, 3);
    let first = BlockPos::new(0, 61, 0);
    let second = BlockPos::new(4, 61, 0);
    session
      .world
      .set_block(first, east, SetBlockFlags::DEFAULT)
      .expect("the first hook is written");
    session
      .world
      .set_block(second, west, SetBlockFlags::DEFAULT)
      .expect("the second hook is written");
    session
      .world
      .link_tripwire(first, second)
      .expect("the hooks are 4 apart, in line");
    let dust = BlockPos::new(-1, 61, 0);
    let wire = c.blocks.default_state(BlockKind::RedstoneWire);
    session
      .world
      .set_block(dust, wire, SetBlockFlags::DEFAULT)
      .expect("the dust is written");
    dust
  }

  #[test]
  fn r311_an_item_walking_into_a_string_powers_the_hook_line() {
    let dir = scratch("tripwire_item");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let dust = tripwire_line(&mut session);
    assert_eq!(session.world.power_at(dust), 0, "not scanned yet");
    // An item lies across the string at x 2, its feet on the floor.
    let feet = Vec3::new(2.5, 61.0625, 0.5);
    let mut rng = Rng::new(3);
    let stack = ItemStack::of(ItemKind::Stick, 1, Content::get());
    session.entities.drop_stacks(feet, vec![stack], &mut rng);
    session.tick_tripwires();
    assert_eq!(session.world.power_at(dust), 15, "the item touches it");
  }

  #[test]
  fn r311_a_string_nobody_touches_stays_off() {
    let dir = scratch("tripwire_idle");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let dust = tripwire_line(&mut session);
    session.tick_tripwires();
    assert_eq!(session.world.power_at(dust), 0, "no contact, no power");
  }

  #[test]
  fn r311_a_player_in_the_line_powers_it() {
    let dir = scratch("tripwire_player");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let dust = tripwire_line(&mut session);
    session.player.body.pos = Vec3::new(2.5, 61.0625, 0.5);
    session.tick_tripwires();
    assert_eq!(session.world.power_at(dust), 15, "the player is touching");
  }

  /// Writes a block of `kind` at `pos` in the session's world (R307).
  fn put_block(session: &mut Session, pos: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(pos, state, SetBlockFlags::DEFAULT)
      .expect("the cell is in a loaded chunk");
  }

  /// Runs `n` game ticks of the world's blocks, routing the events they
  /// emit as `Session::tick` does (R307). The player is not ticked, so no
  /// item is picked up.
  fn run_block_ticks(session: &mut Session, n: u32) {
    let chunks = session.world.chunk_positions();
    for pos in &chunks {
      if let Some(chunk) = session.world.chunk_mut(*pos) {
        chunk.status = ChunkStatus::Full;
      }
    }
    for _ in 0..n {
      session.world.tick_clock();
      session.world.tick_blocks(&chunks, &[]);
      for event in session.world.drain_events() {
        session.route_world_event(event, &chunks);
      }
    }
  }

  /// The number of item entities in the session (R307).
  fn item_count(session: &Session) -> usize {
    session
      .entities
      .ids()
      .into_iter()
      .filter(|&id| {
        let kind = session.entities.get(id).map(|e| &e.kind);
        matches!(kind, Some(haiku_mobs::EntityKind::Item(_)))
      })
      .count()
  }

  /// The items a container holds, counted over its stacks (R307).
  fn total_items(store: &Container) -> u32 {
    (0..store.len())
      .filter_map(|i| store.slot(i))
      .map(|s| u32::from(s.count))
      .sum()
  }

  #[test]
  fn r307_a_rising_signal_drops_a_random_non_empty_slot_4_ticks_later() {
    let dir = scratch("dispenser_drop");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let disp = BlockPos::new(4, 64, 4);
    put_block(&mut session, disp, BlockKind::Dispenser);
    let mut grid = Container::new(9);
    *grid.slot_mut(2) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    *grid.slot_mut(5) = Some(ItemStack::of(ItemKind::Flint, 1, c));
    session
      .block_entities
      .insert(disp, BlockEntity::Dispenser(grid));
    put_block(
      &mut session,
      BlockPos::new(4, 64, 5),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    run_block_ticks(&mut session, 3);
    assert_eq!(item_count(&session), 0, "nothing dropped at 3 ticks");
    run_block_ticks(&mut session, 1);
    assert_eq!(item_count(&session), 1, "one item drops at 4 ticks");
    let Some(BlockEntity::Dispenser(grid)) = session.block_entities.get(disp)
    else {
      panic!("the dispenser keeps its grid");
    };
    assert_eq!(total_items(grid), 1, "one item left the grid");
  }

  #[test]
  fn r307_an_empty_dispenser_only_clicks() {
    let dir = scratch("dispenser_click");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let disp = BlockPos::new(4, 64, 4);
    put_block(&mut session, disp, BlockKind::Dispenser);
    put_block(
      &mut session,
      BlockPos::new(4, 64, 5),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    run_block_ticks(&mut session, 4);
    assert_eq!(item_count(&session), 0, "an empty grid drops nothing");
    let Some(BlockEntity::Dispenser(grid)) = session.block_entities.get(disp)
    else {
      panic!("the dispenser made its empty grid");
    };
    assert_eq!(total_items(grid), 0, "the grid is still empty");
  }

  #[test]
  fn r307_a_dropper_with_a_chest_in_front_moves_the_item_into_the_chest() {
    let dir = scratch("dropper_chest");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let drop = BlockPos::new(4, 64, 4);
    // The dropper faces north (its default), so its front is the cell to
    // the north, where the chest stands.
    let front = BlockPos::new(4, 64, 3);
    put_block(&mut session, drop, BlockKind::Dropper);
    put_block(&mut session, front, BlockKind::Chest);
    let mut grid = Container::new(9);
    *grid.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    session
      .block_entities
      .insert(drop, BlockEntity::Dropper(grid));
    put_block(
      &mut session,
      BlockPos::new(4, 64, 5),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    run_block_ticks(&mut session, 4);
    assert_eq!(item_count(&session), 0, "the item went into the chest");
    let Some(BlockEntity::Chest(chest)) = session.block_entities.get(front)
    else {
      panic!("the chest in front holds the item");
    };
    assert_eq!(total_items(chest), 1, "one item in the chest");
    assert_eq!(chest.slot(0).map(|s| s.count), Some(1), "in the first slot");
  }

  #[test]
  fn r307_the_crafter_result_leaves_from_its_front() {
    let dir = scratch("crafter_front");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let crafter = BlockPos::new(4, 64, 4);
    // Two oak planks down the first column make 4 sticks (L2832). The
    // crafter faces north, so the chest in front takes the result.
    let front = BlockPos::new(4, 64, 3);
    put_block(&mut session, crafter, BlockKind::Crafter);
    put_block(&mut session, front, BlockKind::Chest);
    let oak = haiku_content::WoodType::Oak;
    let planks = ItemKind::Block(BlockKind::Planks(oak));
    let mut grid = Container::new(9);
    *grid.slot_mut(0) = Some(ItemStack::of(planks, 1, c));
    *grid.slot_mut(3) = Some(ItemStack::of(planks, 1, c));
    session
      .block_entities
      .insert(crafter, BlockEntity::Crafter(grid));
    put_block(
      &mut session,
      BlockPos::new(4, 64, 5),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    run_block_ticks(&mut session, 4);
    assert_eq!(item_count(&session), 0, "the result went into the chest");
    let Some(BlockEntity::Chest(chest)) = session.block_entities.get(front)
    else {
      panic!("the chest in front holds the result");
    };
    assert_eq!(total_items(chest), 4, "the 4 sticks of one craft");
    let Some(BlockEntity::Crafter(grid)) =
      session.block_entities.get(crafter)
    else {
      panic!("the crafter keeps its grid");
    };
    assert_eq!(total_items(grid), 0, "the two planks were used");
  }

  /// Writes a Hopper at `pos` facing `facing`, its `HopperFacing` value: 0
  /// is down, then north, south, west, and east (R308).
  fn put_hopper(session: &mut Session, pos: BlockPos, facing: u8) {
    let c = Content::get();
    let hopper = c.blocks.default_state(BlockKind::Hopper);
    let state =
      c.blocks
        .with_value(hopper, PropertyKey::HopperFacing, facing);
    session
      .world
      .set_block(pos, state, SetBlockFlags::DEFAULT)
      .expect("the cell is in a loaded chunk");
  }

  /// Gives the hopper at `pos` a store holding `count` sticks in its first
  /// slot (R308).
  fn stocked_hopper(session: &mut Session, pos: BlockPos, count: u8) {
    let c = Content::get();
    let mut hopper = Hopper::new();
    *hopper.store_mut().slot_mut(0) =
      Some(ItemStack::of(ItemKind::Stick, count, c));
    session
      .block_entities
      .insert(pos, BlockEntity::Hopper(hopper));
  }

  /// Runs `n` game ticks of the hoppers, as `Session::tick` does (R308).
  fn run_hopper_ticks(session: &mut Session, n: u32) {
    let chunks = session.world.chunk_positions();
    for _ in 0..n {
      session.tick_hoppers(&chunks);
    }
  }

  /// The items in the store at `pos`, 0 when the block has none yet (R308).
  fn store_total(session: &Session, pos: BlockPos) -> u32 {
    session
      .block_entities
      .get(pos)
      .and_then(BlockEntity::container)
      .map_or(0, total_items)
  }

  /// The wait left of the hopper at `pos` (R308).
  ///
  /// # Panics
  ///
  /// When the block at `pos` has no hopper store.
  fn cooldown_of(session: &Session, pos: BlockPos) -> u8 {
    match session.block_entities.get(pos) {
      Some(BlockEntity::Hopper(hopper)) => hopper.cooldown(),
      _ => panic!("a hopper keeps its store at {pos:?}"),
    }
  }

  /// The ids of the item entities in the session (R308).
  fn item_ids(session: &Session) -> Vec<EntityId> {
    session
      .entities
      .ids()
      .into_iter()
      .filter(|&id| {
        let kind = session.entities.get(id).map(|e| &e.kind);
        matches!(kind, Some(haiku_mobs::EntityKind::Item(_)))
      })
      .collect()
  }

  /// Ends the pickup delay of the item entity `id`, so a hopper may take it
  /// (R308).
  ///
  /// # Panics
  ///
  /// When `id` is not an item entity in the session.
  fn end_pickup_delay(session: &mut Session, id: EntityId) {
    let Some(entity) = session.entities.get_mut(id) else {
      panic!("the item is in the session");
    };
    let haiku_mobs::EntityKind::Item(item) = &mut entity.kind else {
      panic!("the entity is an item");
    };
    item.pickup_delay = 0;
  }

  #[test]
  fn r308_a_hopper_moves_one_item_into_the_chest_in_front_and_waits_8_ticks()
  {
    let dir = scratch("hopper_chest");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let hop = BlockPos::new(4, 64, 4);
    let front = BlockPos::new(4, 64, 3);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, front, BlockKind::Chest);
    stocked_hopper(&mut session, hop, 2);
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, front), 1, "one item at tick 1");
    assert_eq!(store_total(&session, hop), 1, "one item left");
    run_hopper_ticks(&mut session, 7);
    assert_eq!(store_total(&session, front), 1, "still waiting at tick 8");
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, front), 2, "the next at tick 9");
    assert_eq!(store_total(&session, hop), 0, "the hopper is empty");
  }

  #[test]
  fn r308_a_hopper_gets_its_store_on_its_first_tick() {
    let dir = scratch("hopper_store");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let hop = BlockPos::new(4, 64, 4);
    put_hopper(&mut session, hop, 1);
    assert!(session.block_entities.get(hop).is_none(), "no store yet");
    run_hopper_ticks(&mut session, 1);
    assert!(matches!(
      session.block_entities.get(hop),
      Some(BlockEntity::Hopper(_))
    ));
    assert_eq!(store_total(&session, hop), 0, "the store is empty");
  }

  #[test]
  fn r308_a_full_chest_in_front_stops_the_transfer() {
    let dir = scratch("hopper_full");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    let front = BlockPos::new(4, 64, 3);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, front, BlockKind::Chest);
    let max = ItemStack::of(ItemKind::Stick, 1, c).max_stack(c);
    let mut chest = Container::new(27);
    for i in 0..27 {
      *chest.slot_mut(i) = Some(ItemStack::of(ItemKind::Stick, max, c));
    }
    session
      .block_entities
      .insert(front, BlockEntity::Chest(chest));
    stocked_hopper(&mut session, hop, 1);
    run_hopper_ticks(&mut session, 20);
    assert_eq!(store_total(&session, hop), 1, "the item stays put");
    assert_eq!(cooldown_of(&session, hop), 0, "no transfer, no wait");
    assert_eq!(store_total(&session, front), 27 * u32::from(max));
  }

  #[test]
  fn r308_a_powered_hopper_does_not_move() {
    let dir = scratch("hopper_powered");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let hop = BlockPos::new(4, 64, 4);
    let front = BlockPos::new(4, 64, 3);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, front, BlockKind::Chest);
    stocked_hopper(&mut session, hop, 1);
    put_block(
      &mut session,
      BlockPos::new(3, 64, 4),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    assert!(session.world.power_at(hop) > 0, "the signal reaches it");
    run_hopper_ticks(&mut session, 20);
    assert_eq!(store_total(&session, front), 0, "a powered hopper is idle");
    assert_eq!(store_total(&session, hop), 1, "its item stays");
  }

  #[test]
  fn r308_a_hopper_under_an_item_entity_picks_it_up() {
    let dir = scratch("hopper_pickup");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    put_hopper(&mut session, hop, 1);
    let above = block_centre(BlockPos::new(4, 65, 4));
    let stack = ItemStack::of(ItemKind::Stick, 3, c);
    session
      .entities
      .drop_stacks(above, vec![stack], &mut session.rng);
    let id = item_ids(&session)[0];
    end_pickup_delay(&mut session, id);
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, hop), 1, "one item comes up");
    assert_eq!(item_count(&session), 1, "two stay on the ground");
  }

  #[test]
  fn r308_an_item_under_a_pickup_delay_is_left_for_later() {
    let dir = scratch("hopper_delay");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    put_hopper(&mut session, hop, 1);
    let above = block_centre(BlockPos::new(4, 65, 4));
    let stack = ItemStack::of(ItemKind::Stick, 1, c);
    session
      .entities
      .drop_stacks(above, vec![stack], &mut session.rng);
    run_hopper_ticks(&mut session, 3);
    assert_eq!(store_total(&session, hop), 0, "the delay of 10 holds it");
  }

  #[test]
  fn r308_a_container_above_stops_the_item_pickup() {
    let dir = scratch("hopper_above");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, BlockPos::new(4, 65, 4), BlockKind::Chest);
    let inside = block_centre(hop);
    let stack = ItemStack::of(ItemKind::Stick, 1, c);
    session
      .entities
      .drop_stacks(inside, vec![stack], &mut session.rng);
    let id = item_ids(&session)[0];
    end_pickup_delay(&mut session, id);
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, hop), 0, "the chest above blocks it");
    assert_eq!(item_count(&session), 1, "the item stays where it is");
  }

  #[test]
  fn r308_a_hopper_takes_one_item_from_the_chest_above() {
    let dir = scratch("hopper_take");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    let above = BlockPos::new(4, 65, 4);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, above, BlockKind::Chest);
    let mut chest = Container::new(27);
    *chest.slot_mut(3) = Some(ItemStack::of(ItemKind::Stick, 2, c));
    session
      .block_entities
      .insert(above, BlockEntity::Chest(chest));
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, hop), 1, "one item comes down");
    assert_eq!(store_total(&session, above), 1, "one item left above");
  }

  #[test]
  fn r308_a_dropper_drops_its_item_into_the_hopper_in_front() {
    let dir = scratch("dropper_hopper");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let drop = BlockPos::new(4, 64, 4);
    // The dropper faces north (its default), so the hopper in front stands
    // to the north, facing north as well.
    let front = BlockPos::new(4, 64, 3);
    put_block(&mut session, drop, BlockKind::Dropper);
    put_hopper(&mut session, front, 1);
    let mut grid = Container::new(9);
    *grid.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    session
      .block_entities
      .insert(drop, BlockEntity::Dropper(grid));
    put_block(
      &mut session,
      BlockPos::new(4, 64, 5),
      BlockKind::MineralBlock(haiku_content::MineralKind::Redstone),
    );
    run_block_ticks(&mut session, 4);
    assert_eq!(store_total(&session, front), 1, "the hopper took the item");
    assert_eq!(item_count(&session), 0, "nothing was thrown out");
  }

  #[test]
  fn r432_a_wheat_use_on_a_cow_feeds_it_and_uses_the_wheat() {
    // [L3617] Wheat is a cow's breeding food, and one wheat is used.
    let dir = scratch("r432_feed");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let cow = session
      .entities
      .summon(
        MobKind::Cow,
        feet,
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let wheat = ItemKind::Wheat;
    let held = ItemStack::of(wheat, 1, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    let ticking = [ChunkPos::new(0, 0)];
    assert!(session.feed_animal(cow, &ticking), "the cow takes wheat");
    assert!(session.player.inventory.hand(Hand::Main).is_none());
    let love = match session.entities.get(cow).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => mob.love_ticks,
      _ => -1,
    };
    assert_eq!(love, 600, "the cow is in love for 600 ticks");
  }

  #[test]
  fn r433_a_cod_use_on_a_cat_tames_it_and_uses_the_cod() {
    // [L3643] Raw fish tames a cat (APPROX: every use, as the spec gives
    // no chance), and one fish is used.
    let dir = scratch("r433_tame");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let cat = session
      .entities
      .summon(
        MobKind::Cat,
        feet,
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let cod = ItemKind::Food(haiku_content::FoodKind::Cod);
    let held = ItemStack::of(cod, 2, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    let ticking = [ChunkPos::new(0, 0)];
    assert!(
      session.use_on_animal(cat, &ticking),
      "the cat takes the cod"
    );
    let held_left = session
      .player
      .inventory
      .hand(Hand::Main)
      .map_or(0, |s| s.count);
    assert_eq!(held_left, 1, "one cod is used");
    let tamed = match session.entities.get(cat).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => mob.tamed,
      _ => false,
    };
    assert!(tamed, "the cat is tamed");
  }
}
