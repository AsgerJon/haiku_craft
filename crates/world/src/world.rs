//! World: loaded chunks plus world-wide state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::chunk_region::region_order;
use crate::light_engine::{bump_around, LightEngine};
use crate::nibble_array::MAX_LIGHT;
use crate::place_index::PlaceIndex;
use crate::random_ticks::ticks_randomly;
use crate::redstone_guard::RedstoneGuard;
use crate::tick_queue::TickQueue;
use crate::{
  bell, block_updates, collision, comparator, consumers, coral, daylight,
  diode,
  end_portal, explosion_outcome, explosion_plan, fire_spread, fluid_flow,
  gravity_blocks, nether_portal, observer, piston, pressure_plate,
  random_ticks, redstone,
  redstone_torch, switch, target, triggered, tripwire, weather_effects,
};
use crate::{
  BlockHit, BreakContext, BrokenBlock, Chunk, ChunkRegion, ChunkStatus,
  Clock, Difficulty, Explosion, ExplosionOutcome, ExplosionPlan, FluidMode,
  GameRules, HeightmapKind, MoveResult, PlaceContext, PlaceError,
  ContainerFullness, NoContainers, PortalFrame, ScheduledTick, SetBlockFlags,
  TimeMarker, TripwireLinkError, Weather, WorldError, WorldEvent,
};
use haiku_content::{
  Biome, BlockId, BlockKind, BlockStateId, Content, DropContext, FluidState,
  PlaceKind, Precipitation, PropertyKey, StateFlags, StateInfo,
};
use haiku_core::{
  mix64, Aabb, Axis, BlockPos, ChunkPos, DimensionType, Direction,
  GradientNoise,
  Rng, SectionPos, Vec3, CHUNK_WIDTH, SECTION_SIZE, SECTION_VOLUME,
};
use std::collections::{HashMap, HashSet, VecDeque};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the noise behind the temperature lapse and frozen patches
/// (architecture 4.9: noise is seeded from `mix64(seed ^ salt)`).
const CLIMATE_SALT: u64 = 0x636C_696D_6174_6531;

/// The most scheduled ticks run in one game tick; the rest wait a tick.
/// Our own tunable (R84). Architecture section 6 gives the time budget,
/// not this count.
const MAX_SCHEDULED_PER_TICK: usize = 65_536;

/// The most neighbour updates one block change may cascade into; more
/// means two shape rules feed each other, a broken invariant. Our own
/// tunable (R84).
const MAX_UPDATES_PER_CHANGE: usize = 1 << 20;

/// The full sky light level (Spec 1.7.1 (L289)).
const FULL_SKY: f64 = 15.0;

/// Sky darkening below this counts as bright outside (Spec 1.4.5
/// (L220)).
const BRIGHT_BELOW: u8 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The loaded world: chunks, scheduled ticks, light work, events, and
/// the world-wide state the session keeps authoritative while it runs
/// (architecture 3.3).
///
/// Reads return `None` when the chunk is not loaded. A loaded column
/// reads air outside the height range, block light 0, and sky light
/// 15 above the top and 0 below the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
  /// The dimension's rules: the Overworld or the Nether (R249).
  pub dimension: DimensionType,
  /// The world seed.
  pub seed: i64,
  /// Game ticks since the world began, raised every tick (Spec 1.4.1).
  pub game_time: u64,
  /// The Overworld clock (Spec 1.4.1).
  pub clock: Clock,
  /// The weather (Spec 1.5).
  pub weather: Weather,
  /// The game rules (Spec 9.12).
  pub rules: GameRules,
  /// The difficulty (Spec 9.11).
  pub difficulty: Difficulty,
  /// Whether the difficulty is locked for good.
  pub difficulty_locked: bool,
  /// The world spawn point (Spec 1.1.3 (L77)).
  pub spawn: BlockPos,
  /// The facing yaw at the spawn point, degrees.
  pub spawn_angle: f32,
  content: &'static Content,
  rng: Rng,
  chunks: HashMap<ChunkPos, Chunk>,
  ticks: TickQueue,
  light: LightEngine,
  events: Vec<WorldEvent>,
  updates: VecDeque<BlockPos>,
  updating: bool,
  rods: HashSet<BlockPos>,
  /// The Hoppers in loaded chunks, by cell (R308). Kept as the rods are:
  /// on each write and on each chunk load, so the session finds them.
  hoppers: HashSet<BlockPos>,
  /// The toggle records of the Redstone Torches, by cell (R303). Kept in
  /// memory only (gap).
  torches: HashMap<BlockPos, redstone_torch::TorchRecord>,
  /// The per-cascade guard of the redstone wires (R312).
  redstone: RedstoneGuard,
  climate: GradientNoise,
  /// The beds, bells and job sites in loaded chunks, by cell (R574).
  places: PlaceIndex,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl World {
  /// An empty Overworld with default rules, Normal difficulty, a new
  /// clock, and fresh weather drawn from `rng`, which the world keeps
  /// for block ticks, weather, and explosions (architecture 4.9).
  pub fn new(seed: i64, rng: Rng, content: &'static Content) -> World {
    World::new_in(DimensionType::OVERWORLD, seed, rng, content)
  }

  /// An empty world of `dimension`, otherwise as `new` (R249). The
  /// session copies the shared clock, weather, rules, and spawn into it.
  pub fn new_in(
    dimension: DimensionType,
    seed: i64,
    mut rng: Rng,
    content: &'static Content,
  ) -> World {
    let weather = Weather::new(&mut rng);
    let mut climate_rng = Rng::new(mix64(seed as u64 ^ CLIMATE_SALT));
    let spawn = BlockPos::new(0, dimension.sea_level + 1, 0);
    World {
      dimension,
      seed,
      game_time: 0,
      clock: Clock::new(),
      weather,
      rules: GameRules::new(),
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      spawn,
      spawn_angle: 0.0,
      content,
      rng,
      chunks: HashMap::new(),
      ticks: TickQueue::new(),
      light: LightEngine::new(),
      events: Vec::new(),
      updates: VecDeque::new(),
      updating: false,
      rods: HashSet::new(),
      hoppers: HashSet::new(),
      torches: HashMap::new(),
      redstone: RedstoneGuard::new(),
      climate: GradientNoise::new(&mut climate_rng),
      places: PlaceIndex::default(),
    }
  }

  /// The catalog.
  pub fn content(&self) -> &'static Content {
    self.content
  }

  /// The world's random stream (architecture 4.9, salt 1).
  pub fn rng(&mut self) -> &mut Rng {
    &mut self.rng
  }

  /// Adds a chunk. A `Full` chunk (loaded from disk) gets its border
  /// light reconciled with loaded `Full` neighbours.
  ///
  /// # Panics
  ///
  /// When a chunk at that position is already loaded, or the chunk's
  /// height range is not the dimension's.
  pub fn insert_chunk(&mut self, chunk: Chunk) {
    let pos = chunk.pos;
    assert!(
      !self.chunks.contains_key(&pos),
      "chunk {pos:?} is already loaded"
    );
    let h = chunk.heights();
    let d = self.dimension.heights;
    assert!(
      h.min_y == d.min_y && h.height == d.height,
      "chunk {pos:?} covers {}..+{}, the dimension {}..+{}",
      h.min_y,
      h.height,
      d.min_y,
      d.height
    );
    self.index_rods(&chunk);
    self.index_hoppers(&chunk);
    let full = chunk.status == ChunkStatus::Full;
    self.chunks.insert(pos, chunk);
    if full {
      self.light.seed_borders(&self.chunks, self.content, pos);
    }
  }

  /// Removes a chunk, returning it.
  ///
  /// # Panics
  ///
  /// When scheduled ticks remain in it (take them first with
  /// `take_scheduled`).
  pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<Chunk> {
    assert!(
      self.ticks.in_chunk(pos).is_empty(),
      "chunk {pos:?} still has scheduled ticks"
    );
    self.rods.retain(|r| r.chunk() != pos);
    self.hoppers.retain(|h| h.chunk() != pos);
    self.places.forget(pos);
    self.chunks.remove(&pos)
  }

  /// The positions of every loaded chunk, sorted by x, then z.
  pub fn chunk_positions(&self) -> Vec<ChunkPos> {
    let mut out: Vec<ChunkPos> = self.chunks.keys().copied().collect();
    out.sort_by_key(|p| (p.x, p.z));
    out
  }

  /// The loaded chunk at `pos`.
  pub fn chunk(&self, pos: ChunkPos) -> Option<&Chunk> {
    self.chunks.get(&pos)
  }

  /// The loaded chunk at `pos`, writable.
  pub fn chunk_mut(&mut self, pos: ChunkPos) -> Option<&mut Chunk> {
    self.chunks.get_mut(&pos)
  }

  /// Takes the nine chunks around `center` out for decoration; `None`
  /// (and nothing taken) unless all nine are loaded.
  ///
  /// # Panics
  ///
  /// Never. Every position is checked to be loaded before any chunk is
  /// removed, and the nine positions around `center` are distinct, so
  /// each removal finds its chunk.
  pub fn take_region(&mut self, center: ChunkPos) -> Option<ChunkRegion> {
    let order = region_order(center);
    if !order.iter().all(|p| self.chunks.contains_key(p)) {
      return None;
    }
    let chunks = order
      .iter()
      .map(|p| self.chunks.remove(p).expect("checked above"))
      .collect();
    Some(ChunkRegion::new(center, chunks, self.content))
  }

  /// Returns a region's chunks to the world.
  ///
  /// # Panics
  ///
  /// When one of its positions was loaded again meanwhile.
  pub fn put_region(&mut self, region: ChunkRegion) {
    for chunk in region.into_chunks() {
      let pos = chunk.pos;
      let old = self.chunks.insert(pos, chunk);
      assert!(old.is_none(), "chunk {pos:?} was loaded twice");
    }
  }

  /// Marks a loaded chunk `Full` and queues its first light (Spec
  /// 1.7.1; architecture 4.6). The chunk counts as changed, since its
  /// status is saved with it (Spec 11.5.2, L5265; R572). Its places are
  /// listed here, since decoration writes into a region and passes by
  /// `set_block` (R574).
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub fn finish_chunk(&mut self, pos: ChunkPos) {
    let chunk = self
      .chunks
      .get_mut(&pos)
      .unwrap_or_else(|| panic!("chunk {pos:?} to finish is not loaded"));
    chunk.status = ChunkStatus::Full;
    chunk.dirty = true;
    let (_, places) = find_in_chunk(chunk, self.content);
    self.places.replace(pos, places);
    self.light.light_chunk(&mut self.chunks, self.content, pos);
  }

  /// The state at `pos`; air outside the height range.
  pub fn block(&self, pos: BlockPos) -> Option<BlockStateId> {
    let chunk = self.chunks.get(&pos.chunk())?;
    if !self.dimension.heights.contains_y(pos.y) {
      return Some(BlockStateId::AIR);
    }
    let (lx, lz) = local(pos);
    Some(chunk.block(lx, pos.y, lz))
  }

  /// Writes `s` at `pos` with the follow-up work in `f`; returns the
  /// old state. Replacing a block-entity state with a state of another
  /// block emits `BlockEntityLost` (architecture 4.10, R48).
  ///
  /// # Errors
  ///
  /// `OutOfHeight` outside the height range, `ChunkNotLoaded` when the
  /// chunk is missing.
  pub fn set_block(
    &mut self,
    pos: BlockPos,
    s: BlockStateId,
    f: SetBlockFlags,
  ) -> Result<BlockStateId, WorldError> {
    self.write(pos, s, f, true)
  }

  /// The block light at `pos`.
  pub fn block_light(&self, pos: BlockPos) -> Option<u8> {
    self.light_at(pos, false)
  }

  /// The sky light at `pos`, before sky darkening.
  pub fn sky_light(&self, pos: BlockPos) -> Option<u8> {
    self.light_at(pos, true)
  }

  /// The gameplay brightness: max(block, sky - darkening) (Spec 1.7.1
  /// (L290)).
  pub fn brightness(&self, pos: BlockPos) -> Option<u8> {
    let block = self.block_light(pos)?;
    let sky = self.sky_light(pos)?;
    Some(block.max(sky.saturating_sub(self.sky_darkening())))
  }

  /// floor(15 - sky light level), the level after the weather blend of
  /// Spec 1.5.4: 0 at midday, 11 at night, 3 in rain, 5 in a storm
  /// (Spec 1.4.5 (L221), R10).
  pub fn sky_darkening(&self) -> u8 {
    let level =
      weather_effects::sky_level(self.clock.sky_level(), &self.weather);
    (FULL_SKY - level).floor() as u8
  }

  /// "Bright outside": a day cycle and sky darkening below 4 (Spec
  /// 1.4.5 (L220)). The dimensions with a day cycle are exactly those
  /// with weather (1.2.1 to 1.2.3).
  pub fn is_bright(&self) -> bool {
    self.dimension.has_weather && self.sky_darkening() < BRIGHT_BELOW
  }

  /// The heightmap top of column (`x`, `z`).
  pub fn height(&self, kind: HeightmapKind, x: i32, z: i32) -> Option<i32> {
    let pos = BlockPos::new(x, 0, z);
    let chunk = self.chunks.get(&pos.chunk())?;
    let (lx, lz) = local(pos);
    Some(chunk.height(kind, lx, lz))
  }

  /// The biome at `pos` (the surface biome at every depth).
  pub fn biome(&self, pos: BlockPos) -> Option<Biome> {
    let chunk = self.chunks.get(&pos.chunk())?;
    let (lx, lz) = local(pos);
    Some(chunk.biome(lx, lz))
  }

  /// The temperature at `pos` with modifier and height lapse (Spec
  /// 1.5.5 (L250)).
  pub fn temperature(&self, pos: BlockPos) -> Option<f32> {
    let biome = self.biome(pos)?;
    Some(weather_effects::temperature(self, biome, pos))
  }

  /// What falls at `pos` when it rains (Spec 1.5.5 (L250)).
  pub fn precipitation(&self, pos: BlockPos) -> Option<Precipitation> {
    let biome = self.biome(pos)?;
    let t = self.temperature(pos)?;
    Some(self.content.biome(biome).precipitation(t))
  }

  /// Whether rain (not snow) falls on `pos`: raining, open to the sky,
  /// and a rain biome there (Spec 1.5.5 (L250-L251)).
  pub fn is_raining_at(&self, pos: BlockPos) -> bool {
    self.weather.raining
      && self.can_see_sky(pos)
      && self.precipitation(pos) == Some(Precipitation::Rain)
  }

  /// Whether `pos` lies at or above the column's top motion-blocking
  /// block (Spec 1.5.5 (L251)); false when not loaded.
  pub fn can_see_sky(&self, pos: BlockPos) -> bool {
    match self.height(HeightmapKind::MotionBlocking, pos.x, pos.z) {
      Some(top) => pos.y >= top,
      None => false,
    }
  }

  /// The fluid in `pos`, including waterlogged water.
  pub fn fluid(&self, pos: BlockPos) -> Option<FluidState> {
    self.info_at(pos)?.fluid
  }

  /// The unit flow direction of the fluid at `pos`, or zero (Spec
  /// 5.2.7 (L1924)).
  pub fn fluid_flow(&self, pos: BlockPos) -> Vec3 {
    fluid_flow::flow_vector(self, pos)
  }

  /// The collision boxes meeting `area`; unloaded chunks are solid
  /// cubes (R27).
  pub fn collisions(&self, area: Aabb) -> Vec<Aabb> {
    collision::collisions(self, area)
  }

  /// Sweeps `aabb` by `motion` against the collision boxes, stepping
  /// up by at most `step_height` (Spec 5.3.1).
  pub fn move_aabb(
    &self,
    aabb: Aabb,
    motion: Vec3,
    step_height: f64,
  ) -> MoveResult {
    collision::move_aabb(self, aabb, motion, step_height)
  }

  /// The first block outline (and fluid, per `fluids`) on the segment
  /// from `from` to `to`.
  pub fn raycast(
    &self,
    from: Vec3,
    to: Vec3,
    fluids: FluidMode,
  ) -> Option<BlockHit> {
    collision::raycast(self, from, to, fluids)
  }

  /// Whether `aabb` overlaps an opaque full cube (suffocation, Spec
  /// 9.4).
  pub fn is_in_wall(&self, aabb: Aabb) -> bool {
    collision::is_in_wall(self, aabb)
  }

  /// Places a block (Spec 4.1, 4.2, 4.1.9); returns the placed state.
  ///
  /// # Errors
  ///
  /// The `PlaceError` reasons.
  pub fn place_block(
    &mut self,
    ctx: &PlaceContext,
  ) -> Result<BlockStateId, PlaceError> {
    block_updates::place(self, ctx)
  }

  /// Breaks the block at `pos` (Spec 4.1.1, 4.1.3), leaving water in
  /// a waterlogged cell and under broken ice over a solid or fluid
  /// block (Spec 4.4.3 (L1612)). Never emits `BlockEntityLost`: the
  /// caller removes the block entity itself (architecture 4.10, R48).
  ///
  /// # Errors
  ///
  /// `ChunkNotLoaded`, `OutOfHeight`, or `Unbreakable` (hardness -1).
  pub fn break_block(
    &mut self,
    pos: BlockPos,
    ctx: BreakContext,
  ) -> Result<BrokenBlock, WorldError> {
    block_updates::break_block(self, pos, ctx)
  }

  /// Whether state `s` could stand at `pos` (support, ground).
  pub fn can_survive(&self, s: BlockStateId, pos: BlockPos) -> bool {
    block_updates::can_survive(self, s, pos)
  }

  /// Lights the Obsidian frame around the empty cell `pos` when it is
  /// complete, filling its opening with portal blocks (Spec 1.3.2,
  /// 1.3.3). Returns the opening, or None when nothing lit.
  pub fn light_portal(&mut self, pos: BlockPos) -> Option<PortalFrame> {
    nether_portal::light(self, pos)
  }

  /// The opening of the portal surface holding `pos`, or None when no
  /// portal block stands there (Spec 1.3.5, R249).
  pub fn portal_frame_at(&self, pos: BlockPos) -> Option<PortalFrame> {
    nether_portal::frame_at(self, pos)
  }

  /// Builds a new minimal portal near `target` along `axis` (X or Z), on
  /// the best site within 16 blocks or forced in place, and returns its
  /// opening (Spec 1.3.5 (L158), R249).
  ///
  /// # Panics
  ///
  /// When a cell a forced portal writes is not loaded: callers wait for
  /// the chunks around `target` first.
  pub fn create_portal(
    &mut self,
    target: BlockPos,
    axis: Axis,
  ) -> PortalFrame {
    nether_portal::create(self, target, axis)
  }

  /// Puts an Eye of Ender into the End Portal Frame at `pos`, when the
  /// frame is empty. A ring of twelve eyed frames that is now complete
  /// lights its opening with End Portal blocks. Returns true when the eye
  /// went in (Spec 1.3.6, R392).
  pub fn place_eye(&mut self, pos: BlockPos) -> bool {
    end_portal::place_eye(self, pos)
  }

  /// Builds the End's arrival platform around `at`: a 5 by 5 Obsidian
  /// floor one block below it, with three blocks of air above (Spec
  /// 1.3.6, R392).
  ///
  /// # Panics
  ///
  /// When a cell of the platform is not loaded: callers wait for the
  /// chunks around `at` first.
  pub fn build_end_arrival(&mut self, at: BlockPos) {
    end_portal::build_arrival(self, at)
  }

  /// Bone meal on `pos`; true when the item is used up (Spec 4.4.3,
  /// 4.4.6, 4.4.7).
  pub fn apply_bone_meal(&mut self, pos: BlockPos) -> bool {
    random_ticks::apply_bone_meal(self, pos)
  }

  /// Raises `game_time` and advances the clock (Spec 1.4.1 (L178)).
  pub fn tick_clock(&mut self) {
    self.game_time += 1;
    self.clock.advance(self.rules.advance_time);
  }

  /// Advances the weather where it exists (Spec 1.5.1 (L226), 1.5.3);
  /// with the weather rule off only the fades move.
  pub fn tick_weather(&mut self) {
    if !self.dimension.has_weather {
      return;
    }
    if self.rules.update_weather {
      self.weather.tick(&mut self.rng);
    } else {
      self.weather.fade();
    }
  }

  /// Section 5 step 6 for a world with no block entities: the same as
  /// `tick_blocks_with` with `NoContainers`, so every container reads as
  /// nothing (R364).
  ///
  /// # Panics
  ///
  /// When a ticking chunk is not loaded or not `Full`.
  pub fn tick_blocks(&mut self, ticking: &[ChunkPos], players: &[Vec3]) {
    self.tick_blocks_with(ticking, players, &NoContainers);
  }

  /// Section 5 step 6: due scheduled ticks, then per chunk the
  /// lightning roll, the ice and snow roll, and random ticks (Spec
  /// 1.1.3, 1.5.5, 1.5.6). `players` holds player positions for the
  /// fire spread radius (Spec 5.1). `containers` gives the fullness of
  /// the containers that a comparator reads (R364); the world keeps no
  /// reference to it.
  ///
  /// # Panics
  ///
  /// When a ticking chunk is not loaded or not `Full`.
  pub fn tick_blocks_with(
    &mut self,
    ticking: &[ChunkPos],
    players: &[Vec3],
    containers: &dyn ContainerFullness,
  ) {
    for pos in ticking {
      let chunk = self
        .chunks
        .get(pos)
        .unwrap_or_else(|| panic!("ticking chunk {pos:?} is not loaded"));
      assert_eq!(
        chunk.status,
        ChunkStatus::Full,
        "ticking chunk {pos:?} is not Full"
      );
    }
    let set: HashSet<ChunkPos> = ticking.iter().copied().collect();
    let due =
      self
        .ticks
        .pop_due(self.game_time, MAX_SCHEDULED_PER_TICK, |c| {
          set.contains(&c)
        });
    for t in due {
      self.run_scheduled(t, players, containers);
    }
    // R312: the wires that a due tick queued settle in one cascade.
    self.run_updates();
    for &pos in ticking {
      weather_effects::chunk_weather(self, pos);
      self.random_ticks_in(pos, players);
    }
  }

  /// Queues each comparator whose rear is one of `cells` for its update,
  /// so that it reads the fullness of a container that changed (R364).
  /// A comparator that already waits keeps its wait, so a call costs
  /// nothing more than one wait per comparator. The reading then comes
  /// within 2 ticks (APPROX: the spec gives no timing for a container's
  /// reading, and the game calls this each tick for every container).
  pub fn queue_container_readers(&mut self, cells: &[BlockPos]) {
    for &cell in cells {
      for dir in Direction::HORIZONTAL {
        let pos = cell.offset(dir);
        let Some(s) = self.block(pos) else {
          continue;
        };
        if self.kind_of(s) == BlockKind::Comparator
          && diode::behind(self, pos, s) == cell
        {
          comparator::update(self, pos, s);
        }
      }
    }
  }

  /// Schedules an update of `block` at `pos` in `delay` ticks; one
  /// per cell and block at a time.
  pub fn schedule_tick(
    &mut self,
    pos: BlockPos,
    block: BlockId,
    delay: u32,
  ) {
    self.ticks.schedule(ScheduledTick {
      pos,
      block,
      due: self.game_time + u64::from(delay),
    });
  }

  /// Copies of the ticks waiting in chunk `pos`, for autosave.
  pub fn scheduled_in(&self, pos: ChunkPos) -> Vec<ScheduledTick> {
    self.ticks.in_chunk(pos)
  }

  /// Removes and returns the ticks waiting in chunk `pos`, for
  /// unloading.
  pub fn take_scheduled(&mut self, pos: ChunkPos) -> Vec<ScheduledTick> {
    self.ticks.take_chunk(pos)
  }

  /// Puts saved ticks back (their `due` is absolute).
  pub fn restore_scheduled(&mut self, ticks: Vec<ScheduledTick>) {
    for t in ticks {
      self.ticks.schedule(t);
    }
  }

  /// Runs up to `max_steps` light steps; returns the queue length left.
  ///
  /// The queue is held in memory only. Work that is still queued when a
  /// chunk or the world is dropped is lost: a saved chunk keeps the light
  /// it had, and a later load reconciles its borders only
  /// (`insert_chunk`). A caller that saves a world for the last time can
  /// finish the work first with `usize::MAX` (R572).
  pub fn process_light(&mut self, max_steps: usize) -> usize {
    self
      .light
      .process(&mut self.chunks, self.content, max_steps)
  }

  /// Skips the night (Spec 1.6.2 (L277), 9.8.3 (L4121)): the clock
  /// moves to the next wake-up marker when the advance time rule is
  /// on, and rain is reset to clear when the weather rule is on.
  pub fn skip_night(&mut self) {
    if self.rules.advance_time {
      let wake = self.clock.next_marker(TimeMarker::WakeUp);
      self.clock.set(wake);
    }
    if self.rules.update_weather && self.weather.raining {
      self.weather.clear_now();
    }
  }

  /// The events since the last call, in emission order.
  pub fn drain_events(&mut self) -> Vec<WorldEvent> {
    std::mem::take(&mut self.events)
  }

  /// Casts the 1,352 rays of an explosion and lists the blocks it
  /// destroys (Spec 5.6.2 step 2); changes nothing.
  pub fn plan_explosion(&mut self, e: Explosion) -> ExplosionPlan {
    explosion_plan::plan(self, e)
  }

  /// The fraction of rays from `center` to points across `target`
  /// that no collision box blocks (Spec 5.6.2 step 3 (L2094)).
  pub fn explosion_exposure(&self, center: Vec3, target: Aabb) -> f32 {
    collision::exposure(self, center, target)
  }

  /// Destroys the planned blocks, primes TNT, and sets fires (Spec
  /// 5.6.2 steps 4 and 5).
  pub fn apply_explosion(
    &mut self,
    plan: ExplosionPlan,
  ) -> ExplosionOutcome {
    explosion_outcome::apply(self, plan)
  }

  /// The revision of a loaded section.
  pub fn section_revision(&self, pos: SectionPos) -> Option<u32> {
    let chunk = self.chunks.get(&pos.chunk())?;
    let i = pos.y - self.dimension.heights.min_section();
    let i = usize::try_from(i).ok()?;
    if i >= chunk.section_count() {
      return None;
    }
    Some(chunk.section(i).revision())
  }

  /// The state facts at `pos`.
  pub(crate) fn info_at(&self, pos: BlockPos) -> Option<&'static StateInfo> {
    let content = self.content;
    self.block(pos).map(|s| content.blocks.info(s))
  }

  /// The block kind at `pos`.
  pub(crate) fn kind_at(&self, pos: BlockPos) -> Option<BlockKind> {
    self.block(pos).map(|s| self.content.blocks.kind_of(s))
  }

  /// The kind of state `s`.
  pub(crate) fn kind_of(&self, s: BlockStateId) -> BlockKind {
    self.content.blocks.kind_of(s)
  }

  /// The default state of `k`.
  pub(crate) fn state_of(&self, k: BlockKind) -> BlockStateId {
    self.content.blocks.default_state(k)
  }

  /// The value of `key` in `s`.
  ///
  /// # Panics
  ///
  /// When the block of `s` lacks `key`.
  pub(crate) fn value(&self, s: BlockStateId, key: PropertyKey) -> u8 {
    self.content.blocks.value(s, key).unwrap_or_else(|| {
      panic!("{} has no {key:?}", self.content.blocks.describe(s))
    })
  }

  /// `s` with `key` set to `v`.
  pub(crate) fn with(
    &self,
    s: BlockStateId,
    key: PropertyKey,
    v: u8,
  ) -> BlockStateId {
    self.content.blocks.with_value(s, key, v)
  }

  /// Whether `pos` is in a loaded chunk and the height range.
  pub(crate) fn is_loaded(&self, pos: BlockPos) -> bool {
    self.dimension.heights.contains_y(pos.y)
      && self.chunks.contains_key(&pos.chunk())
  }

  /// Whether `pos` is a loaded cell of the height range that holds air
  /// (R572). `block` reads air above the top and below the bottom layer
  /// too, where no block can exist (L70), so a rule that fills an empty
  /// cell asks this instead.
  pub(crate) fn is_free_air(&self, pos: BlockPos) -> bool {
    self.is_loaded(pos) && self.block(pos) == Some(BlockStateId::AIR)
  }

  /// Writes `s` at a loaded `pos` with all follow-up work.
  ///
  /// # Panics
  ///
  /// When `pos` is not loaded (callers check first).
  pub(crate) fn put(&mut self, pos: BlockPos, s: BlockStateId) {
    self
      .write(pos, s, SetBlockFlags::DEFAULT, true)
      .unwrap_or_else(|e| panic!("world write at {pos:?} failed: {e}"));
  }

  /// Writes `s` at a loaded `pos` without emitting `BlockEntityLost`
  /// (player breaks, R48; the stage change of a copper chest, R572).
  ///
  /// # Panics
  ///
  /// When `pos` is not loaded.
  pub(crate) fn put_keeping_entity(
    &mut self,
    pos: BlockPos,
    s: BlockStateId,
  ) {
    self
      .write(pos, s, SetBlockFlags::DEFAULT, false)
      .unwrap_or_else(|e| panic!("world write at {pos:?} failed: {e}"));
  }

  /// Writes `s` with light work only; the caller queues the neighbour
  /// updates with `notify` once every part of a placement is written.
  pub(crate) fn put_quiet(&mut self, pos: BlockPos, s: BlockStateId) {
    self
      .write(pos, s, SetBlockFlags::LIGHT, true)
      .unwrap_or_else(|e| panic!("world write at {pos:?} failed: {e}"));
  }

  /// Runs neighbour updates for each of `cells` and their neighbours.
  pub(crate) fn notify(&mut self, cells: &[BlockPos]) {
    for &p in cells {
      self.queue_updates(p);
    }
    self.run_updates();
  }

  /// The raw light at `pos`: max(block, sky) without darkening, 0 when
  /// not loaded; plants read this (Spec 4.4.6, 4.4.7).
  pub(crate) fn raw_light(&self, pos: BlockPos) -> u8 {
    match (self.block_light(pos), self.sky_light(pos)) {
      (Some(b), Some(s)) => b.max(s),
      _ => 0,
    }
  }

  /// Records an event for `drain_events`.
  pub(crate) fn emit(&mut self, e: WorldEvent) {
    self.events.push(e);
  }

  /// What a cell becomes when its block goes away: a water source for
  /// a waterlogged state, else air.
  pub(crate) fn remains_of(&self, s: BlockStateId) -> BlockStateId {
    let info = self.content.blocks.info(s);
    let water = info.flags.contains(StateFlags::WATERLOGGED);
    let is_water_block = self.kind_of(s) == BlockKind::Water;
    if water && !is_water_block {
      self.state_of(BlockKind::Water)
    } else {
      BlockStateId::AIR
    }
  }

  /// Breaks the block at a loaded `pos` without a player: its drops
  /// leave as `DropItems` when the block drops rule is on (Spec 4.1.3).
  /// Either half of a two-part block drops what the whole block drops, as
  /// a player's break does (L1469, R572); the other half then goes without
  /// a drop of its own.
  pub(crate) fn pop_block(&mut self, pos: BlockPos) {
    let s = self.block(pos).expect("pop_block on a loaded cell");
    if s == BlockStateId::AIR {
      return;
    }
    let loot = block_updates::loot_state(self, s, pos);
    self.drop_items_of(pos, loot);
    let rest = self.remains_of(s);
    self.put(pos, rest);
  }

  /// Emits the drops of state `s` broken at `pos` without a tool.
  pub(crate) fn drop_items_of(&mut self, pos: BlockPos, s: BlockStateId) {
    if !self.rules.block_drops {
      return;
    }
    let ctx = DropContext::mined(true, false);
    let drops = self.content.block_drops(s, ctx, &mut self.rng);
    if !drops.is_empty() {
      self.events.push(WorldEvent::DropItems {
        pos: pos.center(),
        drops,
      });
    }
  }

  /// Schedules an update of the block of `s` at `pos` in `delay` ticks.
  pub(crate) fn schedule_state(
    &mut self,
    pos: BlockPos,
    s: BlockStateId,
    delay: u32,
  ) {
    let block = self.content.blocks.block_of(s);
    self.schedule_tick(pos, block, delay);
  }

  /// The toggle record of the torch at `pos`, if it has one (R303).
  pub(crate) fn torch_record(
    &self,
    pos: BlockPos,
  ) -> Option<&redstone_torch::TorchRecord> {
    self.torches.get(&pos)
  }

  /// The toggle record of the torch at `pos`, made empty when missing
  /// (R303).
  pub(crate) fn torch_record_mut(
    &mut self,
    pos: BlockPos,
  ) -> &mut redstone_torch::TorchRecord {
    self.torches.entry(pos).or_default()
  }

  /// Drops the toggle record of the torch at `pos` (R303).
  pub(crate) fn clear_torch_record(&mut self, pos: BlockPos) {
    self.torches.remove(&pos);
  }

  /// Removes the tick waiting for `block` at `pos`, if one waits (R302: a
  /// plate that is occupied again keeps its power).
  pub(crate) fn cancel_tick(&mut self, pos: BlockPos, block: BlockId) {
    self.ticks.cancel(pos, block);
  }

  /// The noise behind the temperature lapse and frozen patches.
  pub(crate) fn climate(&self) -> &GradientNoise {
    &self.climate
  }

  /// The closest Lightning Rod within `range` blocks of `pos`.
  pub(crate) fn closest_rod(
    &self,
    pos: BlockPos,
    range: i64,
  ) -> Option<BlockPos> {
    self
      .rods
      .iter()
      .copied()
      .filter(|r| r.distance_sq(pos) <= range * range)
      .min_by_key(|r| (r.distance_sq(pos), r.x, r.y, r.z))
  }

  /// The Hoppers in the chunks `chunks`, sorted by (x, y, z), so the session
  /// visits them in the same order every tick (R308).
  pub fn hoppers_in(&self, chunks: &[ChunkPos]) -> Vec<BlockPos> {
    let mut out: Vec<BlockPos> = self
      .hoppers
      .iter()
      .copied()
      .filter(|h| chunks.contains(&h.chunk()))
      .collect();
    out.sort_by_key(|h| (h.x, h.y, h.z));
    out
  }

  /// The beds, bells and job sites whose cell lies within `radius` cells
  /// of `centre`, nearest first, ties by x, y, z (villager document,
  /// section 5; R574). It looks at the lists of the loaded chunks and at
  /// no block, so a place in an unloaded chunk is left out.
  pub fn places_near(
    &self,
    centre: BlockPos,
    radius: i32,
  ) -> Vec<(BlockPos, PlaceKind)> {
    self.places.near(centre, radius)
  }

  /// What a villager can claim at `pos` (villager document, 5.1; R574).
  /// `None` also when the chunk is not loaded, where nobody knows; ask
  /// `block` first to tell the two apart.
  pub fn place_at(&self, pos: BlockPos) -> Option<PlaceKind> {
    self.places.at(pos)
  }

  /// The cells whose bed, bell or job site went away since the last call,
  /// also when another one stands there by now (villager document, 5.4;
  /// R574). `EntityStore::tick` ends the claims on them.
  pub fn take_lost_places(&mut self) -> Vec<BlockPos> {
    self.places.take_lost()
  }

  /// The light layer value at `pos`, with the out-of-height rules.
  fn light_at(&self, pos: BlockPos, sky: bool) -> Option<u8> {
    let chunk = self.chunks.get(&pos.chunk())?;
    let h = self.dimension.heights;
    if pos.y > h.max_y() {
      return Some(if sky { MAX_LIGHT } else { 0 });
    }
    if pos.y < h.min_y {
      return Some(0);
    }
    let si = ((pos.y - h.min_y) / SECTION_SIZE) as usize;
    let s = chunk.section(si);
    let layer = if sky { s.sky_light() } else { s.block_light() };
    Some(layer.get(pos.local_index()))
  }

  /// The write behind `set_block`.
  fn write(
    &mut self,
    pos: BlockPos,
    s: BlockStateId,
    f: SetBlockFlags,
    emit_lost: bool,
  ) -> Result<BlockStateId, WorldError> {
    if !self.dimension.heights.contains_y(pos.y) {
      return Err(WorldError::OutOfHeight(pos));
    }
    let content = self.content;
    let chunk = self
      .chunks
      .get_mut(&pos.chunk())
      .ok_or(WorldError::ChunkNotLoaded(pos.chunk()))?;
    let (lx, lz) = local(pos);
    let old = chunk.set_raw(lx, pos.y, lz, s, content);
    if old == s {
      return Ok(old);
    }
    // R301, R302, R303, R304, R306: a button, plate, torch, diode, or
    // daylight detector that leaves its cell takes its release, recheck,
    // output, or update tick with it, so the tick of an old press cannot act
    // on a later block. A torch also takes its toggle record.
    let old_block = content.blocks.block_of(old);
    let old_kind = content.blocks.kind_of(old);
    // R307: a dispenser, dropper, or crafter that leaves its cell takes its
    // action tick with it (L2274), so a later block of its kind is not hit.
    if old_block != content.blocks.block_of(s) {
      // R311: a tripwire string that leaves its cell takes its recheck too.
      if old_kind.is_button()
        || old_kind.is_pressure_plate()
        || old_kind.is_redstone_torch()
        || old_kind.is_diode()
        || old_kind == BlockKind::DaylightDetector
        || old_kind.is_triggered_block()
        || old_kind.is_piston()
        || old_kind == BlockKind::Tripwire
      {
        self.ticks.cancel(pos, old_block);
      }
      if old_kind.is_redstone_torch() {
        self.torches.remove(&pos);
      }
    }
    let full = chunk.status == ChunkStatus::Full;
    bump_around(&mut self.chunks, pos);
    if self.is_rod(old) {
      self.rods.remove(&pos);
    }
    if self.is_rod(s) {
      self.rods.insert(pos);
    }
    // R308: a Hopper that leaves its cell, or one that is placed, updates
    // the hopper index the session reads.
    if old_kind == BlockKind::Hopper {
      self.hoppers.remove(&pos);
    }
    if content.blocks.kind_of(s) == BlockKind::Hopper {
      self.hoppers.insert(pos);
    }
    // R574: so do the places a villager can claim, whatever the flags.
    let was = PlaceKind::of_state(&content.blocks, old);
    let now = PlaceKind::of_state(&content.blocks, s);
    self.places.change(pos, was, now);
    let blocks = &content.blocks;
    let had_entity = blocks
      .info(old)
      .flags
      .contains(StateFlags::HAS_BLOCK_ENTITY);
    if emit_lost && had_entity && blocks.block_of(old) != blocks.block_of(s)
    {
      self.events.push(WorldEvent::BlockEntityLost { pos, old });
    }
    if f.contains(SetBlockFlags::LIGHT) && full {
      self.light.recheck(pos);
    }
    // R305: an observer that faces this cell pulses when the cell changes
    // (L2191, L2193), and a new observer that a neighbour powers pulses
    // too (L2194). A block update has no direction, so the write does it.
    observer::watch(self, pos);
    if content.blocks.kind_of(s) == BlockKind::Observer
      && old_kind != BlockKind::Observer
    {
      observer::placed(self, pos);
    }
    // R306: a new daylight detector schedules its first update (L2206).
    if content.blocks.kind_of(s) == BlockKind::DaylightDetector
      && old_kind != BlockKind::DaylightDetector
    {
      daylight::placed(self, pos);
    }
    // R311: a tripwire string or hook that changes queues the hooks of its
    // line, since a hook's output is read from its line (L2217, L2218).
    let tripwire_kind = |k: BlockKind| {
      matches!(k, BlockKind::Tripwire | BlockKind::TripwireHook)
    };
    if tripwire_kind(old_kind) || tripwire_kind(content.blocks.kind_of(s)) {
      tripwire::queue_hooks(self, pos);
    }
    if f.contains(SetBlockFlags::NEIGHBORS) {
      self.queue_updates(pos);
      self.run_updates();
    }
    Ok(old)
  }

  /// Queues `pos` and its six neighbours for a neighbour update, the wires
  /// that link through `pos` (R300), the rails that link through it (R310),
  /// and the power-driven blocks beside the full cubes at and around `pos`
  /// (R305).
  pub(crate) fn queue_updates(&mut self, pos: BlockPos) {
    self.push_update(pos);
    for d in Direction::ALL {
      self.push_update(pos.offset(d));
    }
    crate::redstone::queue_linked_wires(self, pos);
    crate::rail::queue_linked_rails(self, pos);
    crate::redstone::queue_consumers_beside_cubes(self, pos);
  }

  /// Queues one cell for a neighbour update, without its neighbours
  /// (R300).
  pub(crate) fn queue_update(&mut self, pos: BlockPos) {
    self.push_update(pos);
  }

  /// Puts one cell in the update queue. A redstone wire that is already
  /// queued is not queued twice: it is taken after the change that queues
  /// it again, so it reads the newer state (R312).
  fn push_update(&mut self, pos: BlockPos) {
    if self.kind_at(pos) == Some(BlockKind::RedstoneWire) {
      if self.redstone.is_queued(pos) {
        return;
      }
      self.redstone.mark_queued(pos);
    }
    self.updates.push_back(pos);
  }

  /// The redstone guard, for the wire updates of the running cascade
  /// (R312).
  pub(crate) fn redstone_mut(&mut self) -> &mut RedstoneGuard {
    &mut self.redstone
  }

  /// The wire updates deferred to the next game tick since the world
  /// began, because a cascade spent its budget of wire writes (R312).
  pub fn redstone_deferred(&self) -> u64 {
    self.redstone.deferred()
  }

  /// Takes a use on the lever, button, or wooden door at `pos` (Spec 5.7.2,
  /// R301; L1655, R372). A lever toggles, a button is pressed for its hold
  /// time, and a wooden door toggles with both halves. Returns `false` when
  /// `pos` holds none of these, or lies in an unloaded chunk.
  pub fn use_switch(&mut self, pos: BlockPos) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    switch::use_at(self, pos)
  }

  /// Takes a use on the repeater or comparator at `pos` (Spec 5.8.2, 5.8.4;
  /// R304). A repeater cycles its delay setting, and a comparator toggles
  /// its mode. Returns `false` when `pos` holds neither, or lies in an
  /// unloaded chunk.
  pub fn use_diode(&mut self, pos: BlockPos) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    diode::use_at(self, pos)
  }

  /// Takes a use on the daylight detector at `pos` (Spec 5.8.5 (L2205);
  /// R306): it toggles between inverted and not. Returns `false` when `pos`
  /// holds no detector, or lies in an unloaded chunk.
  pub fn use_daylight_detector(&mut self, pos: BlockPos) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    daylight::use_at(self, pos)
  }

  /// Takes a use on the bell at `pos`: it rings (Spec 5.7.3 (L2173);
  /// R576). Returns `false` when `pos` holds no bell, or lies in an
  /// unloaded chunk.
  pub fn ring_bell(&mut self, pos: BlockPos) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    bell::ring(self, pos)
  }

  /// Takes a projectile's hit on the block `hit` (Spec 5.7.2, 5.8.6; R366).
  /// A target is powered from where the hit lands, for 20 ticks after an
  /// arrow (`pickup_style` true) and 8 ticks after another projectile
  /// (L2211). A wooden button is pressed for its hold, as arrows press it
  /// (L2136). A lever and a stone button take no hit (L2134, L2135). A bell
  /// rings when it is hit (L2173; R576). Returns `false` when the block
  /// takes no hit, or lies in an unloaded chunk.
  pub fn projectile_hit(
    &mut self,
    hit: BlockHit,
    pickup_style: bool,
  ) -> bool {
    if !self.is_loaded(hit.pos) {
      return false;
    }
    let Some(s) = self.block(hit.pos) else {
      return false;
    };
    match self.kind_of(s) {
      BlockKind::Target => target::strike(self, &hit, pickup_style),
      BlockKind::WoodButton(_) => switch::use_at(self, hit.pos),
      BlockKind::Bell => bell::ring(self, hit.pos),
      _ => false,
    }
  }

  /// Takes a Fire Charge's hit on the block `hit` (L2011; R367). A
  /// flammable block lights the cell in front of the hit face, which the
  /// fire spread then takes. Returns `false` when no fire is placed.
  pub fn fire_charge_hit(&mut self, hit: BlockHit) -> bool {
    fire_spread::ignite_front(self, hit)
  }

  /// Takes a Wind Charge's burst at `centre` (L2085, L2134; R367). Every
  /// lever and button whose cell centre lies within `radius` takes a use,
  /// as a player's use would give it. Returns how many took it.
  pub fn wind_burst(&mut self, centre: Vec3, radius: f64) -> u32 {
    switch::burst_at(self, centre, radius)
  }

  /// The redstone power the cell at `pos` receives from its six
  /// neighbours (Spec 5.7.1, R300). A wire gives its stored level, 0 to
  /// 15. Returns 0 for a cell that is not loaded.
  pub fn power_at(&self, pos: BlockPos) -> u8 {
    if !self.is_loaded(pos) {
      return 0;
    }
    crate::redstone::power_at(self, pos)
  }

  /// Settles the Tripwire string at `pos` against the entities touching it
  /// (Spec 5.8.7; R311). `touched` says whether an entity touches it now;
  /// the session calls this for each string touched now or at the last
  /// tick. Returns whether the string is powered after the call, and `false`
  /// for a cell that holds no string or lies in an unloaded chunk.
  pub fn settle_tripwire(&mut self, pos: BlockPos, touched: bool) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    tripwire::settle(self, pos, touched)
  }

  /// Whether the Tripwire string at `pos` runs along x (`Some(true)`) or
  /// along z (`Some(false)`). `None` when `pos` holds no string, or lies in
  /// an unloaded chunk (Spec 5.8.7; R311).
  pub fn tripwire_runs_x(&self, pos: BlockPos) -> Option<bool> {
    let s = self.block(pos)?;
    if self.kind_of(s) != BlockKind::Tripwire {
      return None;
    }
    Some(self.value(s, PropertyKey::HorizontalAxis) == 0)
  }

  /// Links the Tripwire Hooks at `a` and `b` with a string between them
  /// (Spec 5.8.7; R311). The hooks face each other along one horizontal
  /// line, 1 to 42 apart (L2216), with air between them. A refused pair
  /// leaves the world unchanged.
  ///
  /// # Errors
  ///
  /// `TripwireLinkError` for a pair that is not a line of two hooks.
  pub fn link_tripwire(
    &mut self,
    a: BlockPos,
    b: BlockPos,
  ) -> Result<(), TripwireLinkError> {
    tripwire::link(self, a, b)
  }

  /// Settles the pressure plate at `pos` against the entities inside its
  /// box (Spec 5.7.2; R302). `occupants` counts every entity inside and
  /// `living` the living ones; the session calls this each tick. Returns
  /// whether the plate still gives power. Returns `false` for a cell that
  /// holds no plate or lies in an unloaded chunk.
  pub fn settle_pressure_plate(
    &mut self,
    pos: BlockPos,
    occupants: u32,
    living: u32,
  ) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    pressure_plate::settle(self, pos, occupants, living)
  }

  /// Drains the neighbour update queue, unless already draining.
  ///
  /// # Panics
  ///
  /// When one change cascades into more than `MAX_UPDATES_PER_CHANGE`
  /// updates.
  fn run_updates(&mut self) {
    if self.updating {
      return;
    }
    self.updating = true;
    self.redstone.begin();
    let mut count = 0_usize;
    while let Some(p) = self.updates.pop_front() {
      self.redstone.mark_taken(p);
      count += 1;
      assert!(
        count <= MAX_UPDATES_PER_CHANGE,
        "neighbour updates do not settle near {p:?}"
      );
      block_updates::update(self, p);
    }
    self.redstone.end(count);
    self.updating = false;
  }

  /// Runs one due scheduled tick if its cell still holds its block.
  fn run_scheduled(
    &mut self,
    t: ScheduledTick,
    players: &[Vec3],
    containers: &dyn ContainerFullness,
  ) {
    let Some(s) = self.block(t.pos) else {
      return;
    };
    if self.content.blocks.block_of(s) != t.block {
      return;
    }
    let kind = self.kind_of(s);
    match kind {
      BlockKind::Leaves(_) => random_ticks::leaf_distance_tick(self, t.pos),
      BlockKind::Fire => fire_spread::fire_tick(self, t.pos, players),
      BlockKind::FrostedIce => random_ticks::frosted_ice_tick(self, t.pos),
      // R301: a pressed button is released when its hold time is up.
      k if k.is_button() => switch::release_tick(self, t.pos),
      // R302: a plate is released when its hold time is up.
      k if k.is_pressure_plate() => {
        pressure_plate::release_tick(self, t.pos);
      }
      // R303: a torch toggles, or rechecks after a burnout, when its tick is
      // due (L2180, L2182).
      k if k.is_redstone_torch() => redstone_torch::tick(self, t.pos),
      // R376: live coral dies when its tick is due and no water is beside
      // it (L1753, APPROX delay).
      k if k.is_live_coral() => coral::tick(self, t.pos),
      // R304: a diode changes its output, or rechecks it, when its tick is
      // due (L2198, L2190).
      // R364: a comparator reads the containers that the tick is given.
      k if k.is_diode() => diode::tick(self, t.pos, containers),
      // R305: a lamp goes out 4 ticks after its power is lost (L2161), and
      // an observer turns its pulse on, then off (L2194).
      BlockKind::RedstoneLamp => consumers::tick(self, t.pos),
      BlockKind::Observer => observer::tick(self, t.pos),
      // R306: a daylight detector refreshes its output and schedules its
      // next update, 20 ticks on (L2206).
      BlockKind::DaylightDetector => daylight::tick(self, t.pos),
      // R366: a target is released when its hold after a hit is up (L2211).
      BlockKind::Target => target::release_tick(self, t.pos),
      // R307: a dispenser, dropper, or crafter emits its action when its
      // tick is due, 4 ticks after a rising signal (L2274, L2241).
      k if k.is_triggered_block() => triggered::tick(self, t.pos),
      // R309: a piston moves 2 ticks after its power changes (L2258).
      k if k.is_piston() => piston::tick(self, t.pos),
      // R311: a powered tripwire string rechecks its touch every 10 ticks
      // (L2217).
      BlockKind::Tripwire => tripwire::release_tick(self, t.pos),
      // R312: a wire that the budget deferred is queued for a cascade in
      // `tick_blocks`.
      BlockKind::RedstoneWire => redstone::queue_deferred(self, t.pos),
      _ => {}
    }
    let info = self.content.blocks.info(s);
    if info.flags.contains(StateFlags::FALLS) {
      gravity_blocks::gravity_tick(self, t.pos);
    }
    let still = self.block(t.pos).map(|n| self.content.blocks.block_of(n));
    if still == Some(t.block) && self.fluid(t.pos).is_some() {
      fluid_flow::fluid_tick(self, t.pos);
    }
  }

  /// The random ticks of one chunk (Spec 1.1.3 (L76)).
  fn random_ticks_in(&mut self, pos: ChunkPos, players: &[Vec3]) {
    let speed = self.rules.random_tick_speed;
    if speed <= 0 {
      return;
    }
    let count = self.chunks[&pos].section_count();
    let min_y = self.dimension.heights.min_y;
    for si in 0..count {
      if self.chunks[&pos].section(si).random_tickers() == 0 {
        continue;
      }
      for _ in 0..speed {
        let i = self.rng.below(SECTION_VOLUME as u32) as usize;
        let s = self.chunks[&pos].section(si).get(i);
        if !ticks_randomly(self.content, s) {
          continue;
        }
        let p = BlockPos::new(
          pos.min_block_x() + (i & 15) as i32,
          min_y + si as i32 * SECTION_SIZE + (i >> 8) as i32,
          pos.min_block_z() + ((i >> 4) & 15) as i32,
        );
        random_ticks::random_tick(self, p, s, players);
      }
    }
  }

  /// Whether `s` is a Lightning Rod state (Spec 1.5.6 (L261)).
  fn is_rod(&self, s: BlockStateId) -> bool {
    matches!(self.kind_of(s), BlockKind::LightningRod(_))
  }

  /// Adds the rods of `chunk` to the rod index.
  fn index_rods(&mut self, chunk: &Chunk) {
    let min_y = chunk.heights().min_y;
    for si in 0..chunk.section_count() {
      let Some(states) = chunk.section(si).states() else {
        continue;
      };
      for (i, &s) in states.iter().enumerate() {
        if s != BlockStateId::AIR && self.is_rod(s) {
          self.rods.insert(BlockPos::new(
            chunk.pos.min_block_x() + (i & 15) as i32,
            min_y + si as i32 * SECTION_SIZE + (i >> 8) as i32,
            chunk.pos.min_block_z() + ((i >> 4) & 15) as i32,
          ));
        }
      }
    }
  }

  /// Adds the Hoppers of `chunk` to the hopper index (R308), and its
  /// beds, bells and job sites to the place index (R574).
  fn index_hoppers(&mut self, chunk: &Chunk) {
    let (hoppers, places) = find_in_chunk(chunk, self.content);
    self.hoppers.extend(hoppers);
    self.places.replace(chunk.pos, places);
  }
}

/// The Hoppers of `chunk` (R308) and the places a villager can claim in it
/// (R574), found in one walk over its cells, which runs on the main thread
/// for every chunk that is loaded.
fn find_in_chunk(
  chunk: &Chunk,
  c: &Content,
) -> (Vec<BlockPos>, Vec<(BlockPos, PlaceKind)>) {
  let mut hoppers = Vec::new();
  let mut places = Vec::new();
  let min_y = chunk.heights().min_y;
  // The last state that is neither: most neighbours are equal.
  let mut plain = BlockStateId::AIR;
  for si in 0..chunk.section_count() {
    let Some(states) = chunk.section(si).states() else {
      continue;
    };
    for (i, &s) in states.iter().enumerate() {
      if s == BlockStateId::AIR || s == plain {
        continue;
      }
      let hopper = c.blocks.kind_of(s) == BlockKind::Hopper;
      let place = PlaceKind::of_state(&c.blocks, s);
      if !hopper && place.is_none() {
        plain = s;
        continue;
      }
      let at = BlockPos::new(
        chunk.pos.min_block_x() + (i & 15) as i32,
        min_y + si as i32 * SECTION_SIZE + (i >> 8) as i32,
        chunk.pos.min_block_z() + ((i >> 4) & 15) as i32,
      );
      if hopper {
        hoppers.push(at);
      }
      if let Some(kind) = place {
        places.push((at, kind));
      }
    }
  }
  (hoppers, places)
}

/// The local column of `pos` in its chunk.
fn local(pos: BlockPos) -> (u8, u8) {
  (
    pos.x.rem_euclid(CHUNK_WIDTH) as u8,
    pos.z.rem_euclid(CHUNK_WIDTH) as u8,
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::{GameRuleKey, GameRuleValue, WeatherKind};
  use haiku_content::{BedPart, DyeColor, Profession, RockKind};
  use haiku_core::DimensionHeights;

  /// The grass surface layer of `flat_world`.
  pub(crate) const SURFACE: i32 = 63;

  /// A world of 5 by 5 lit flat chunks around the origin: bedrock at
  /// -64, stone to 59, dirt to 62, grass at 63, air above.
  pub(crate) fn flat_world() -> World {
    flat_world_in(-2, 2)
  }

  /// A flat world of the chunks from `lo` to `hi` on each axis, inclusive,
  /// built as `flat_world` builds its 5 by 5 chunks (R312).
  pub(crate) fn flat_world_in(lo: i32, hi: i32) -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    let grass = c.blocks.default_state(BlockKind::GrassBlock);
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    for cz in lo..=hi {
      for cx in lo..=hi {
        let mut chunk =
          Chunk::new(ChunkPos::new(cx, cz), DimensionHeights::OVERWORLD);
        for lz in 0..16 {
          for lx in 0..16 {
            chunk.set_raw(lx, -64, lz, bedrock, c);
            for y in -63..60 {
              chunk.set_raw(lx, y, lz, stone, c);
            }
            for y in 60..SURFACE {
              chunk.set_raw(lx, y, lz, dirt, c);
            }
            chunk.set_raw(lx, SURFACE, lz, grass, c);
          }
        }
        w.insert_chunk(chunk);
      }
    }
    for pos in w.chunk_positions() {
      w.finish_chunk(pos);
    }
    w.process_light(usize::MAX);
    w
  }

  /// Sets `k` at `pos` with all follow-up work and settles the light.
  pub(crate) fn put_kind(w: &mut World, pos: BlockPos, k: BlockKind) {
    let s = w.state_of(k);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// Places a diode of `kind` at `pos` facing `d` and settles the light
  /// (R304). Its other states are the defaults of its schema.
  pub(crate) fn put_diode(
    w: &mut World,
    pos: BlockPos,
    kind: BlockKind,
    d: Direction,
  ) {
    let index = Direction::HORIZONTAL
      .iter()
      .position(|&h| h == d)
      .expect("a horizontal facing");
    let s = w.state_of(kind);
    let s = w.with(s, PropertyKey::HorizontalFacing, index as u8);
    w.set_block(pos, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  /// The chunks of `flat_world`.
  pub(crate) fn all_chunks(w: &World) -> Vec<ChunkPos> {
    w.chunk_positions()
  }

  #[test]
  fn reads_follow_the_out_of_height_rules() {
    let w = flat_world();
    let top = BlockPos::new(0, 400, 0);
    assert_eq!(w.block(top), Some(BlockStateId::AIR));
    assert_eq!(w.sky_light(top), Some(15));
    assert_eq!(w.block_light(top), Some(0));
    let below = BlockPos::new(0, -80, 0);
    assert_eq!(w.sky_light(below), Some(0));
    assert_eq!(w.block(BlockPos::new(1_000, 64, 0)), None);
  }

  #[test]
  fn spec_1_7_1_open_sky_is_15_and_ground_is_dark() {
    let w = flat_world();
    assert_eq!(w.sky_light(BlockPos::new(3, SURFACE + 1, 3)), Some(15));
    assert_eq!(w.sky_light(BlockPos::new(3, SURFACE, 3)), Some(0));
    assert_eq!(w.sky_light(BlockPos::new(3, 0, 3)), Some(0));
  }

  #[test]
  fn spec_1_7_1_torch_lights_n_minus_1_blocks_away() {
    let mut w = flat_world();
    let torch = BlockPos::new(0, SURFACE + 1, 0);
    put_kind(&mut w, torch, BlockKind::Torch);
    assert_eq!(w.block_light(torch), Some(14));
    assert_eq!(w.block_light(torch.add(1, 0, 0)), Some(13));
    assert_eq!(w.block_light(torch.add(13, 0, 0)), Some(1));
    assert_eq!(w.block_light(torch.add(14, 0, 0)), Some(0));
    assert_eq!(w.block_light(torch.add(3, 4, 0)), Some(7));
    // Removing the torch darkens everything again.
    put_kind(&mut w, torch, BlockKind::Air);
    assert_eq!(w.block_light(torch), Some(0));
    assert_eq!(w.block_light(torch.add(5, 0, 0)), Some(0));
  }

  #[test]
  fn spec_1_7_1_sky_spreads_sideways_under_a_roof() {
    let mut w = flat_world();
    let stone = BlockKind::Rock(RockKind::Stone);
    for x in -3..=3 {
      for z in -3..=3 {
        put_kind(&mut w, BlockPos::new(x, SURFACE + 3, z), stone);
      }
    }
    let under = BlockPos::new(0, SURFACE + 1, 0);
    // Light enters from the open edge 4 blocks away, losing 1 a block.
    assert_eq!(w.sky_light(under), Some(11));
    assert_eq!(w.sky_light(BlockPos::new(0, SURFACE + 4, 0)), Some(15));
  }

  #[test]
  fn light_work_raises_a_section_revision_once_a_call() {
    let mut w = flat_world();
    // An inner cell of its section, so the block write names no other.
    let torch = BlockPos::new(8, SURFACE + 5, 8);
    let at = torch.section();
    let before = w.section_revision(at).expect("loaded");
    let state = w.state_of(BlockKind::Torch);
    w.set_block(torch, state, SetBlockFlags::LIGHT)
      .expect("loaded");
    let written = w.section_revision(at);
    assert_eq!(written, Some(before + 1), "the block write");
    w.process_light(usize::MAX);
    assert_eq!(w.block_light(torch.add(13, 0, 0)), Some(1), "it spread");
    let lit = w.section_revision(at);
    assert_eq!(lit, Some(before + 2), "one raise for all its cells");
  }

  #[test]
  fn spec_1_7_1_brightness_subtracts_darkening() {
    let mut w = flat_world();
    let p = BlockPos::new(2, SURFACE + 1, 2);
    w.clock.set(6_000);
    assert_eq!(w.brightness(p), Some(15));
    w.clock.set(18_000);
    assert_eq!(w.sky_darkening(), 11);
    assert_eq!(w.brightness(p), Some(4));
  }

  #[test]
  fn spec_1_4_5_darkening_night_11_rain_3_thunder_5() {
    let mut w = flat_world();
    w.clock.set(6_000);
    assert_eq!(w.sky_darkening(), 0);
    assert!(w.is_bright());
    let mut rng = Rng::new(3);
    w.weather.set(WeatherKind::Rain, Some(10_000), &mut rng);
    w.weather.rain_level = 1.0;
    w.weather.prev_rain_level = 1.0;
    assert_eq!(w.sky_darkening(), 3);
    assert!(w.is_bright());
    w.weather.set(WeatherKind::Thunder, Some(10_000), &mut rng);
    w.weather.thunder_level = 1.0;
    w.weather.prev_thunder_level = 1.0;
    assert_eq!(w.sky_darkening(), 5);
    assert!(!w.is_bright());
  }

  #[test]
  fn spec_1_4_1_tick_clock_raises_game_time_and_the_clock() {
    let mut w = flat_world();
    w.tick_clock();
    assert_eq!((w.game_time, w.clock.total_ticks), (1, 1));
    w.rules
      .set(GameRuleKey::AdvanceTime, GameRuleValue::Bool(false))
      .expect("bool rule");
    w.tick_clock();
    assert_eq!((w.game_time, w.clock.total_ticks), (2, 1));
  }

  #[test]
  fn spec_1_6_2_skip_night_moves_to_day_time_0_and_clears_rain() {
    let mut w = flat_world();
    w.clock.set(24_000 * 2 + 15_000);
    let mut rng = Rng::new(3);
    w.weather.set(WeatherKind::Rain, Some(5_000), &mut rng);
    w.skip_night();
    assert_eq!(w.clock.day_time(), 0);
    assert_eq!(w.clock.day(), 3);
    assert_eq!(w.weather.kind(), WeatherKind::Clear);
  }

  #[test]
  fn spec_1_6_2_skip_night_respects_the_rules() {
    let mut w = flat_world();
    w.clock.set(15_000);
    w.rules.advance_time = false;
    w.rules.update_weather = false;
    let mut rng = Rng::new(3);
    w.weather.set(WeatherKind::Rain, Some(5_000), &mut rng);
    w.skip_night();
    assert_eq!(w.clock.day_time(), 15_000);
    assert_eq!(w.weather.kind(), WeatherKind::Rain);
  }

  #[test]
  fn set_block_reports_errors_and_marks_dirty() {
    let mut w = flat_world();
    let dirt = w.state_of(BlockKind::Dirt);
    let far = BlockPos::new(500, 64, 0);
    assert_eq!(
      w.set_block(far, dirt, SetBlockFlags::DEFAULT),
      Err(WorldError::ChunkNotLoaded(far.chunk()))
    );
    let high = BlockPos::new(0, 320, 0);
    assert_eq!(
      w.set_block(high, dirt, SetBlockFlags::DEFAULT),
      Err(WorldError::OutOfHeight(high))
    );
    let p = BlockPos::new(1, SURFACE + 1, 1);
    let rev = w.section_revision(p.section()).expect("loaded");
    w.chunk_mut(p.chunk()).expect("loaded").dirty = false;
    assert_eq!(
      w.set_block(p, dirt, SetBlockFlags::RAW),
      Ok(BlockStateId::AIR)
    );
    assert!(w.chunk(p.chunk()).expect("loaded").dirty);
    assert!(w.section_revision(p.section()).expect("loaded") > rev);
  }

  #[test]
  fn r572_finishing_a_chunk_marks_it_changed() {
    // The save holds the chunk as Decorated. Left clean, it would load as
    // Decorated again and roll its first animals once more (L3444).
    let mut w = flat_world();
    let pos = ChunkPos::new(0, 0);
    let chunk = w.chunk_mut(pos).expect("loaded");
    chunk.status = ChunkStatus::Decorated;
    chunk.dirty = false;
    w.finish_chunk(pos);
    let chunk = w.chunk(pos).expect("loaded");
    assert_eq!(chunk.status, ChunkStatus::Full);
    assert!(chunk.dirty, "the new status is not saved");
  }

  #[test]
  fn block_entity_lost_only_for_another_block() {
    let mut w = flat_world();
    let p = BlockPos::new(1, SURFACE + 1, 1);
    put_kind(&mut w, p, BlockKind::Chest);
    w.drain_events();
    let chest = w.block(p).expect("loaded");
    let other = w.with(chest, PropertyKey::HorizontalFacing, 2);
    w.set_block(p, other, SetBlockFlags::RAW).expect("loaded");
    assert!(w.drain_events().is_empty());
    w.set_block(p, BlockStateId::AIR, SetBlockFlags::RAW)
      .expect("loaded");
    assert_eq!(
      w.drain_events(),
      vec![WorldEvent::BlockEntityLost { pos: p, old: other }]
    );
  }

  #[test]
  fn regions_take_and_return_nine_chunks() {
    let mut w = flat_world();
    let r = w.take_region(ChunkPos::new(0, 0)).expect("all loaded");
    assert_eq!(w.chunk_positions().len(), 16);
    assert!(w.take_region(ChunkPos::new(2, 2)).is_none());
    w.put_region(r);
    assert_eq!(w.chunk_positions().len(), 25);
  }

  #[test]
  #[should_panic(expected = "already loaded")]
  fn insert_chunk_panics_when_present() {
    let mut w = flat_world();
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
  }

  #[test]
  #[should_panic(expected = "scheduled ticks")]
  fn remove_chunk_panics_with_ticks_left() {
    let mut w = flat_world();
    w.schedule_tick(BlockPos::new(0, 64, 0), BlockId(1), 5);
    w.remove_chunk(ChunkPos::new(0, 0));
  }

  #[test]
  fn scheduled_ticks_are_taken_and_restored() {
    let mut w = flat_world();
    w.game_time = 100;
    w.schedule_tick(BlockPos::new(0, 64, 0), BlockId(1), 5);
    let copy = w.scheduled_in(ChunkPos::new(0, 0));
    assert_eq!(copy.len(), 1);
    assert_eq!(copy[0].due, 105);
    let taken = w.take_scheduled(ChunkPos::new(0, 0));
    assert_eq!(taken, copy);
    assert!(w.remove_chunk(ChunkPos::new(0, 0)).is_some());
    w.restore_scheduled(taken);
    assert_eq!(w.scheduled_in(ChunkPos::new(0, 0)).len(), 1);
  }

  #[test]
  fn spec_1_5_5_rain_reaches_only_open_columns() {
    let mut w = flat_world();
    let mut rng = Rng::new(3);
    w.weather.set(WeatherKind::Rain, Some(5_000), &mut rng);
    let open = BlockPos::new(4, SURFACE + 1, 4);
    assert!(w.is_raining_at(open));
    put_kind(&mut w, open.add(0, 5, 0), BlockKind::Rock(RockKind::Stone));
    assert!(!w.is_raining_at(open));
    assert!(!w.can_see_sky(open));
  }

  #[test]
  fn chunk_positions_are_sorted() {
    let w = flat_world();
    let p = all_chunks(&w);
    assert_eq!(p.first(), Some(&ChunkPos::new(-2, -2)));
    assert_eq!(p.last(), Some(&ChunkPos::new(2, 2)));
  }

  #[test]
  fn r308_a_hopper_is_listed_in_the_chunks_it_stands_in() {
    let mut w = flat_world();
    let high = BlockPos::new(1, 64, 1);
    let low = BlockPos::new(-17, 64, 3);
    put_kind(&mut w, high, BlockKind::Hopper);
    put_kind(&mut w, low, BlockKind::Hopper);
    let all = all_chunks(&w);
    assert_eq!(w.hoppers_in(&all), vec![low, high], "sorted by x");
    assert_eq!(w.hoppers_in(&[ChunkPos::new(0, 0)]), vec![high]);
  }

  #[test]
  fn r308_a_hopper_leaves_the_index_when_its_cell_is_replaced() {
    let mut w = flat_world();
    let p = BlockPos::new(1, 64, 1);
    put_kind(&mut w, p, BlockKind::Hopper);
    put_kind(&mut w, p, BlockKind::Air);
    assert!(w.hoppers_in(&all_chunks(&w)).is_empty());
  }

  #[test]
  fn r308_the_hopper_index_is_dropped_with_its_chunk() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(1, 64, 1), BlockKind::Hopper);
    assert!(w.remove_chunk(ChunkPos::new(0, 0)).is_some());
    assert!(w.hoppers_in(&all_chunks(&w)).is_empty());
  }

  #[test]
  fn r308_a_hopper_in_a_loaded_chunk_is_indexed_on_load() {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let mut chunk =
      Chunk::new(ChunkPos::new(3, -1), DimensionHeights::OVERWORLD);
    let hopper = c.blocks.default_state(BlockKind::Hopper);
    chunk.set_raw(2, 70, 5, hopper, c);
    w.insert_chunk(chunk);
    let at = BlockPos::new(50, 70, -11);
    assert_eq!(w.hoppers_in(&[ChunkPos::new(3, -1)]), vec![at]);
  }
  #[test]
  fn r312_a_queued_wire_is_queued_once() {
    let mut w = flat_world();
    let p = BlockPos::new(0, 64, 0);
    let wire = w.state_of(BlockKind::RedstoneWire);
    w.set_block(p, wire, SetBlockFlags::LIGHT).expect("loaded");
    w.queue_update(p);
    w.queue_update(p);
    assert_eq!(w.updates.len(), 1, "the second queue is dropped");
    w.notify(&[]);
    assert!(w.updates.is_empty(), "the cascade drains the queue");
    assert_eq!(w.redstone_deferred(), 0);
  }

  #[test]
  fn r572_free_air_ends_with_the_layers_and_the_loaded_chunks() {
    let mut w = flat_world();
    let h = w.dimension.heights;
    let top = BlockPos::new(0, h.max_y(), 0);
    let bottom = BlockPos::new(0, h.min_y, 0);
    put_kind(&mut w, bottom, BlockKind::Air);
    assert!(w.is_free_air(top), "the top layer");
    assert!(w.is_free_air(bottom), "the bottom layer");
    assert!(!w.is_free_air(top.offset(Direction::Up)), "above the top");
    assert!(!w.is_free_air(bottom.offset(Direction::Down)), "below");
    assert!(!w.is_free_air(BlockPos::new(0, SURFACE, 0)), "grass");
    assert!(!w.is_free_air(BlockPos::new(1_000, 64, 0)), "not loaded");
  }

  #[test]
  fn r572_light_that_crosses_a_border_marks_the_next_chunk_dirty() {
    let mut w = flat_world();
    // Light 14 from x 13 reaches x 26, so the chunk from x 16 on.
    let torch = BlockPos::new(13, SURFACE + 1, 8);
    let beside = ChunkPos::new(1, 0);
    let far = ChunkPos::new(-2, -2);
    // First the light rises there, then it falls again.
    for kind in [BlockKind::Torch, BlockKind::Air] {
      for pos in w.chunk_positions() {
        w.chunk_mut(pos).expect("loaded").dirty = false;
      }
      put_kind(&mut w, torch, kind);
      assert!(w.chunk(beside).expect("loaded").dirty, "{kind:?}");
      assert!(!w.chunk(far).expect("loaded").dirty, "{kind:?}: far off");
    }
  }

  #[test]
  fn r572_a_finished_chunk_is_dirty() {
    let mut w = World::new(1, Rng::new(1), Content::get());
    let pos = ChunkPos::new(0, 0);
    w.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    assert!(!w.chunk(pos).expect("loaded").dirty, "all air, untouched");
    w.finish_chunk(pos);
    assert!(w.chunk(pos).expect("loaded").dirty, "its first light is new");
  }

  /// The state of the half `part` of a red bed (R574).
  fn bed_half(w: &World, part: BedPart) -> BlockStateId {
    let bed = w.state_of(BlockKind::Bed(DyeColor::Red));
    w.with(bed, PropertyKey::BedPart, part.index())
  }

  #[test]
  fn r574_the_places_within_the_range_are_listed_nearest_first() {
    let mut w = flat_world();
    let centre = BlockPos::new(-20, 64, 0);
    let edge = BlockPos::new(28, 64, 0);
    let outside = BlockPos::new(29, 64, 0);
    let east = BlockPos::new(-15, 64, 0);
    let west = BlockPos::new(-25, 64, 0);
    for (pos, kind) in [
      (edge, BlockKind::Lectern),
      (outside, BlockKind::Lectern),
      (east, BlockKind::Barrel),
      (west, BlockKind::Composter),
      (BlockPos::new(-20, 64, 2), BlockKind::Hopper),
    ] {
      put_kind(&mut w, pos, kind);
    }
    let want = vec![
      (west, PlaceKind::JobSite(Profession::Farmer)),
      (east, PlaceKind::JobSite(Profession::Fisherman)),
      (edge, PlaceKind::JobSite(Profession::Librarian)),
    ];
    assert_eq!(w.places_near(centre, 48), want, "48 cells, 49 are too far");
    assert_eq!(w.places_near(centre, 5).len(), 2);
    assert!(w.places_near(centre, 4).is_empty());
  }

  #[test]
  fn r574_a_broken_place_is_lost_and_an_occupied_bed_is_not() {
    let mut w = flat_world();
    let head = BlockPos::new(3, 64, 3);
    let foot = BlockPos::new(3, 64, 4);
    let raw = SetBlockFlags::RAW;
    let (top, end) =
      (bed_half(&w, BedPart::Head), bed_half(&w, BedPart::Foot));
    w.set_block(head, top, raw).expect("loaded");
    w.set_block(foot, end, raw).expect("loaded");
    assert_eq!(w.places_near(head, 8), vec![(head, PlaceKind::Bed)]);
    assert!(w.take_lost_places().is_empty());
    let taken = w.with(top, PropertyKey::Occupied, 1);
    w.set_block(head, taken, raw).expect("loaded");
    assert!(w.take_lost_places().is_empty(), "still the same bed");
    // Broken and set again before anyone looked: the old one is lost.
    w.set_block(head, BlockStateId::AIR, raw).expect("loaded");
    assert_eq!(w.place_at(head), None);
    w.set_block(head, top, raw).expect("loaded");
    assert_eq!(w.place_at(head), Some(PlaceKind::Bed));
    assert_eq!(w.take_lost_places(), vec![head]);
    assert!(w.take_lost_places().is_empty(), "told once");
  }

  #[test]
  fn r574_the_place_index_follows_its_chunk() {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let home = ChunkPos::new(3, -1);
    let mut chunk = Chunk::new(home, DimensionHeights::OVERWORLD);
    let lectern = c.blocks.default_state(BlockKind::Lectern);
    chunk.set_raw(2, 70, 5, lectern, c);
    w.insert_chunk(chunk);
    let at = BlockPos::new(50, 70, -11);
    let place = PlaceKind::JobSite(Profession::Librarian);
    assert_eq!(w.places_near(at, 1), vec![(at, place)]);
    assert!(w.remove_chunk(home).is_some());
    assert_eq!(w.place_at(at), None);
    assert!(w.take_lost_places().is_empty(), "the block still stands");
  }

  #[test]
  fn r574_a_bell_set_by_decoration_is_found_once_its_chunk_is_done() {
    let mut w = World::new(1, Rng::new(1), Content::get());
    for z in -1..=1 {
      for x in -1..=1 {
        let pos = ChunkPos::new(x, z);
        w.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    let home = ChunkPos::new(0, 0);
    let at = BlockPos::new(4, 70, 9);
    let mut region = w.take_region(home).expect("nine chunks are loaded");
    region.set_block(at, w.state_of(BlockKind::Bell));
    w.put_region(region);
    w.finish_chunk(home);
    assert_eq!(w.place_at(at), Some(PlaceKind::Bell));
  }
}
