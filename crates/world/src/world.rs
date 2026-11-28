//! World: loaded chunks plus world-wide state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::chunk_region::region_order;
use crate::light_engine::{bump_around, LightEngine};
use crate::nibble_array::MAX_LIGHT;
use crate::random_ticks::ticks_randomly;
use crate::tick_queue::TickQueue;
use crate::{
  block_updates, collision, explosion_outcome, explosion_plan, fire_spread,
  fluid_flow, gravity_blocks, random_ticks, weather_effects,
};
use crate::{
  BlockHit, BreakContext, BrokenBlock, Chunk, ChunkRegion, ChunkStatus,
  Clock, Difficulty, Explosion, ExplosionOutcome, ExplosionPlan, FluidMode,
  GameRules, HeightmapKind, MoveResult, PlaceContext, PlaceError,
  ScheduledTick, SetBlockFlags, TimeMarker, Weather, WorldError, WorldEvent,
};
use haiku_content::{
  Biome, BlockId, BlockKind, BlockStateId, Content, DropContext, FluidState,
  Precipitation, PropertyKey, StateFlags, StateInfo,
};
use haiku_core::{
  mix64, Aabb, BlockPos, ChunkPos, DimensionType, Direction, GradientNoise,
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
  /// The dimension's rules (the Overworld in v1).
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
  climate: GradientNoise,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl World {
  /// An empty Overworld with default rules, Normal difficulty, a new
  /// clock, and fresh weather drawn from `rng`, which the world keeps
  /// for block ticks, weather, and explosions (architecture 4.9).
  pub fn new(seed: i64, mut rng: Rng, content: &'static Content) -> World {
    let weather = Weather::new(&mut rng);
    let mut climate_rng = Rng::new(mix64(seed as u64 ^ CLIMATE_SALT));
    let dimension = DimensionType::OVERWORLD;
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
      climate: GradientNoise::new(&mut climate_rng),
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
  /// 1.7.1; architecture 4.6).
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

  /// Section 5 step 6: due scheduled ticks, then per chunk the
  /// lightning roll, the ice and snow roll, and random ticks (Spec
  /// 1.1.3, 1.5.5, 1.5.6). `players` holds player positions for the
  /// fire spread radius (Spec 5.1).
  ///
  /// # Panics
  ///
  /// When a ticking chunk is not loaded or not `Full`.
  pub fn tick_blocks(&mut self, ticking: &[ChunkPos], players: &[Vec3]) {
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
      self.run_scheduled(t, players);
    }
    for &pos in ticking {
      weather_effects::chunk_weather(self, pos);
      self.random_ticks_in(pos, players);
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
  /// (player breaks, R48).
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
  pub(crate) fn pop_block(&mut self, pos: BlockPos) {
    let s = self.block(pos).expect("pop_block on a loaded cell");
    if s == BlockStateId::AIR {
      return;
    }
    self.drop_items_of(pos, s);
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
    let full = chunk.status == ChunkStatus::Full;
    bump_around(&mut self.chunks, pos);
    if self.is_rod(old) {
      self.rods.remove(&pos);
    }
    if self.is_rod(s) {
      self.rods.insert(pos);
    }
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
    if f.contains(SetBlockFlags::NEIGHBORS) {
      self.queue_updates(pos);
      self.run_updates();
    }
    Ok(old)
  }

  /// Queues `pos` and its six neighbours for a neighbour update.
  fn queue_updates(&mut self, pos: BlockPos) {
    self.updates.push_back(pos);
    for d in Direction::ALL {
      self.updates.push_back(pos.offset(d));
    }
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
    let mut count = 0_usize;
    while let Some(p) = self.updates.pop_front() {
      count += 1;
      assert!(
        count <= MAX_UPDATES_PER_CHANGE,
        "neighbour updates do not settle near {p:?}"
      );
      block_updates::update(self, p);
    }
    self.updating = false;
  }

  /// Runs one due scheduled tick if its cell still holds its block.
  fn run_scheduled(&mut self, t: ScheduledTick, players: &[Vec3]) {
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
  use haiku_content::RockKind;
  use haiku_core::DimensionHeights;

  /// The grass surface layer of `flat_world`.
  pub(crate) const SURFACE: i32 = 63;

  /// A world of 5 by 5 lit flat chunks around the origin: bedrock at
  /// -64, stone to 59, dirt to 62, grass at 63, air above.
  pub(crate) fn flat_world() -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let dirt = c.blocks.default_state(BlockKind::Dirt);
    let grass = c.blocks.default_state(BlockKind::GrassBlock);
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    for cz in -2..=2 {
      for cx in -2..=2 {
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
}
