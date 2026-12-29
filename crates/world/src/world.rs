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
use crate::sculk_life::SculkLife;
use crate::tick_queue::TickQueue;
use crate::{
  bell, block_updates, collision, comparator, consumers, container_lid,
  coral, daylight, diode,
  end_portal, explosion_outcome, explosion_plan, fence_gate, fire_spread,
  fluid_flow, gravity_blocks, nether_portal, observer, piston,
  pressure_plate, random_ticks, redstone,
  redstone_torch, sculk, switch, target, triggered, tripwire,
  weather_effects,
};
use crate::{
  BlockHit, BreakContext, BrokenBlock, Chunk, ChunkRegion, ChunkStatus,
  Clock, Difficulty, Explosion, ExplosionOutcome, ExplosionPlan, FluidMode,
  GameRules, HeightmapKind, MoveResult, PlaceContext, PlaceError,
  ContainerFullness, NoContainers, PortalFrame, ScheduledTick, SculkBloom,
  Section, SetBlockFlags, ShowerField, TimeMarker, TripwireLinkError,
  Weather, WorldError, WorldEvent, CLOUD_CELL_BLOCKS, CLOUD_WIND,
  CLOUD_WIND_WAY, FALL_FROM, FALL_TOP, LEAN, MOST_COVER,
};
use haiku_content::{
  Biome, BlockId, BlockKind, BlockStateId, Content, DropContext, FluidState,
  PlaceKind, Precipitation, PropertyKey, StateFlags, StateInfo,
};
use haiku_core::{
  mix64, Aabb, Axis, BlockPos, ChunkPos, DimensionType, Direction,
  GradientNoise, PosMap, PosSet,
  Rng, SectionPos, Vec3, CHUNK_WIDTH, SECTION_SIZE, SECTION_VOLUME,
};
use std::collections::{HashMap, VecDeque};
use std::ops::RangeInclusive;
use std::sync::OnceLock;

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

/// How far under the lowest layer the void begins, in blocks. APPROX
/// (R602): the spec says that a fall below the bottom of a dimension is
/// lethal (L70, L4581) and gives no depth.
const VOID_DEPTH: i32 = 64;

/// The height of the underside of the clouds, from which the rain leans on
/// its way down (R587, R710).
const CLOUD_BASE: f64 = DimensionType::OVERWORLD.cloud_height;

/// The most a cell of the map of the clouds can be ready to rain, a full
/// byte (structural, R123).
const READY_MOST: f64 = 255.0;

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
  chunks: PosMap<ChunkPos, Chunk>,
  ticks: TickQueue,
  light: LightEngine,
  events: Vec<WorldEvent>,
  updates: VecDeque<BlockPos>,
  updating: bool,
  rods: PosSet<BlockPos>,
  /// The Hoppers in loaded chunks, by cell (R308). Kept as the rods are:
  /// on each write and on each chunk load, so the session finds them.
  hoppers: PosSet<BlockPos>,
  /// The toggle records of the Redstone Torches, by cell (R303). Kept in
  /// memory only (gap).
  torches: PosMap<BlockPos, redstone_torch::TorchRecord>,
  /// The per-cascade guard of the redstone wires (R312).
  redstone: RedstoneGuard,
  climate: GradientNoise,
  /// The beds, bells and job sites in loaded chunks, by cell (R574).
  places: PlaceIndex,
  /// The chunks that changed since the last `take_moved`, in the order it
  /// happened, for the session to find what it has to do next (R584).
  moved: Vec<ChunkPos>,
  /// The warded boxes, each by its low and its high corner (R602). They
  /// are a rule of the place and are not saved.
  wards: Vec<(BlockPos, BlockPos)>,
  /// The sculk catalysts in loaded chunks and what grows from them (R679).
  sculk: SculkLife,
  /// Which clouds of this world rain first. It is worked out at the first
  /// question, so a world in which nobody asks draws none of its numbers
  /// (R710).
  showers: OnceLock<ShowerField>,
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
      chunks: PosMap::default(),
      ticks: TickQueue::new(),
      light: LightEngine::new(),
      events: Vec::new(),
      updates: VecDeque::new(),
      updating: false,
      rods: PosSet::default(),
      hoppers: PosSet::default(),
      torches: PosMap::default(),
      redstone: RedstoneGuard::new(),
      climate: GradientNoise::new(&mut climate_rng),
      places: PlaceIndex::default(),
      moved: Vec::new(),
      wards: Vec::new(),
      sculk: SculkLife::default(),
      showers: OnceLock::new(),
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
    self.check_new(&chunk);
    self.index_rods(&chunk);
    self.index_hoppers(&chunk);
    let pos = chunk.pos;
    let full = chunk.status == ChunkStatus::Full;
    self.keep_chunk(chunk);
    if full {
      self.light.seed_borders(&self.chunks, self.content, pos);
    }
  }

  /// Adds a `Full` chunk whose blocks were changed while it was in no world,
  /// and makes its light anew, as `finish_chunk` does for new land
  /// (docs/dragon_design.md, 14.2; R640). It counts as changed from then on.
  ///
  /// # Panics
  ///
  /// As `insert_chunk`, and when the chunk is not `Full`.
  pub fn insert_relit(&mut self, chunk: Chunk) {
    let pos = chunk.pos;
    self.insert_chunk(chunk);
    self.light.light_chunk(&mut self.chunks, self.content, pos);
  }

  /// Puts a copy of `sections` of the loaded chunk `from`, blocks and light,
  /// into the `Full` chunk `to`, where they are bare: the top of a tower of
  /// the stage, which falls as one piece (docs/dragon_design.md, 7.3 and
  /// 14.2; R644).
  ///
  /// The copy is there to be looked at. It has the light that it had where
  /// it came from, which spreads no further, and the lists of the world know
  /// nothing of it: no hopper works in it, and no villager finds a bed.
  ///
  /// # Panics
  ///
  /// When one of the two chunks is not loaded, `to` is not `Full`, or it
  /// holds a block in `sections`.
  pub fn lift(
    &mut self,
    from: ChunkPos,
    to: ChunkPos,
    sections: RangeInclusive<usize>,
  ) {
    let c = self.content;
    let whole = self
      .chunks
      .get(&from)
      .unwrap_or_else(|| panic!("chunk {from:?} to copy is not loaded"));
    let copies: Vec<Section> =
      sections.clone().map(|si| whole.section(si).clone()).collect();
    let place = self
      .chunks
      .get_mut(&to)
      .unwrap_or_else(|| panic!("chunk {to:?} for a copy is not loaded"));
    let full = place.status == ChunkStatus::Full;
    assert!(full, "chunk {to:?} for a copy is not Full");
    let bare = place.is_bare_in(sections.clone());
    assert!(bare, "chunk {to:?} has no room for a copy of {from:?}");
    for (si, copy) in sections.clone().zip(copies) {
      *place.section_mut(si) = copy;
    }
    place.recompute_heightmaps(c);
    place.dirty = true;
    self.light.raise_round(&mut self.chunks, to, &sections);
  }

  /// Empties `sections` of the loaded chunk `pos` but for the cells of
  /// `left`, forgets what the lists of the world hold of the others (rods,
  /// hoppers, torches, places, catalysts, scheduled ticks), and opens the
  /// sky over what is left. That light does not spread yet: `even_light`
  /// sees to it, and until then the land under `sections` is drawn as it was
  /// (docs/dragon_design.md, 8.3 and 14.2; R644).
  ///
  /// The light of the lamps that go is taken back wherever it had come to.
  ///
  /// It says nothing of block entities. The caller knows which cells go, and
  /// takes theirs away itself. Nor does it tell the fluid round `sections`
  /// that its feed or its floor is gone: that is for `wake_fluids`, once the
  /// chunks beside this one are as they shall be.
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded, and when a cell of `left` does not lie in
  /// what is emptied.
  pub fn raze(
    &mut self,
    pos: ChunkPos,
    sections: RangeInclusive<usize>,
    left: &[(BlockPos, BlockStateId)],
  ) {
    let c = self.content;
    let chunk = self
      .chunks
      .get_mut(&pos)
      .unwrap_or_else(|| panic!("chunk {pos:?} to raze is not loaded"));
    let min_y = chunk.heights().min_y;
    let layer = |section: usize| min_y + section as i32 * SECTION_SIZE;
    let (low, high) = (layer(*sections.start()), layer(sections.end() + 1));
    let within =
      |at: BlockPos| at.chunk() == pos && (low..high).contains(&at.y);
    let mut before = Vec::new();
    for si in sections.clone() {
      let mut bare = Section::empty(0);
      *bare.sky_light_mut() = chunk.section(si).sky_light().clone();
      before.push(std::mem::replace(chunk.section_mut(si), bare));
    }
    let mut kept: PosSet<BlockPos> = PosSet::default();
    for &(at, state) in left {
      assert!(within(at), "{at:?} is not in what is razed at {pos:?}");
      let si = ((at.y - min_y) / SECTION_SIZE) as usize;
      chunk.section_mut(si).set(at.local_index(), state, c);
      kept.insert(at);
    }
    chunk.recompute_heightmaps(c);
    self
      .light
      .light_razed(&mut self.chunks, c, pos, &sections, &before);
    let goes = |at: BlockPos| within(at) && !kept.contains(&at);
    self.rods.retain(|at| !goes(*at));
    self.hoppers.retain(|at| !goes(*at));
    self.torches.retain(|at, _| !goes(*at));
    for (at, place) in self.places.in_chunk(pos) {
      if goes(at) {
        self.places.change(at, Some(place), None);
      }
    }
    self.sculk.catalysts.remove_where(pos, goes);
    for tick in self.ticks.in_chunk(pos) {
      if goes(tick.pos) {
        self.ticks.cancel(tick.pos, tick.block);
      }
    }
  }

  /// Lets the light of the loaded chunk `pos` spread into its corners and
  /// over its borders: for a chunk whose neighbours were razed too
  /// (docs/dragon_design.md, 14.2; R644). Until all of them are, their
  /// stones would only be lit to be taken away. One that is not `Full` has
  /// no light yet.
  pub fn even_light(&mut self, pos: ChunkPos) {
    self
      .light
      .even_chunk(&mut self.chunks, self.content, pos);
  }

  /// Adds a chunk of bare terrain that the generator has just made.
  ///
  /// It is `insert_chunk` without the search for lightning rods, hoppers,
  /// beds, bells and job sites, which takes 0.2 ms, the most that new land
  /// cost the main thread when it came in. The generator puts none of them
  /// into terrain, and `finish_chunk` lists the places that the decoration
  /// brings (R584).
  ///
  /// # Panics
  ///
  /// As `insert_chunk`, and when the chunk is not `Terrain`.
  pub fn insert_terrain(&mut self, chunk: Chunk) {
    self.check_new(&chunk);
    assert_eq!(chunk.status, ChunkStatus::Terrain, "this is not new land");
    self.keep_chunk(chunk);
  }

  /// Checks that `chunk` can be added to the world.
  ///
  /// # Panics
  ///
  /// As `insert_chunk`.
  fn check_new(&self, chunk: &Chunk) {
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
  }

  /// Puts `chunk` in its place, which is empty, and notes it (R584).
  fn keep_chunk(&mut self, chunk: Chunk) {
    self.moved.push(chunk.pos);
    self.chunks.insert(chunk.pos, chunk);
  }

  /// Removes a chunk, returning it.
  ///
  /// # Panics
  ///
  /// When scheduled ticks remain in it (take them first with
  /// `take_scheduled`).
  pub fn remove_chunk(&mut self, pos: ChunkPos) -> Option<Chunk> {
    assert!(
      self.ticks.is_free(pos),
      "chunk {pos:?} still has scheduled ticks"
    );
    self.rods.retain(|r| r.chunk() != pos);
    self.hoppers.retain(|h| h.chunk() != pos);
    self.places.forget(pos);
    self.sculk.catalysts.forget(pos);
    self.moved.push(pos);
    self.chunks.remove(&pos)
  }

  /// Takes all land out of a world that is given up right after this: every
  /// chunk in the order of `chunk_positions`, and the waiting ticks of each
  /// that has some, their `due` absolute (R720).
  ///
  /// It is `take_scheduled` and `remove_chunk` for all of them at once. The
  /// ticks are walked once, and the lists of the world, which nobody asks
  /// any more, are not kept for each chunk.
  pub fn take_land(
    &mut self,
  ) -> (Vec<Chunk>, HashMap<ChunkPos, Vec<ScheduledTick>>) {
    let ticks = self.ticks.by_chunk();
    self.ticks = TickQueue::new();
    let mut land = Vec::with_capacity(self.chunks.len());
    for pos in self.chunk_positions() {
      land.extend(self.chunks.remove(&pos));
      self.moved.push(pos);
    }
    self.rods.clear();
    self.hoppers.clear();
    self.places = PlaceIndex::default();
    self.sculk = SculkLife::default();
    (land, ticks)
  }

  /// The positions of the chunks that came, went or changed their status
  /// since the last call, in the order it happened (R584).
  ///
  /// A chunk that `take_region` takes is not among them: whoever takes it
  /// knows of it, and it is noted when it comes back.
  pub fn take_moved(&mut self) -> Vec<ChunkPos> {
    std::mem::take(&mut self.moved)
  }

  /// The positions of every loaded chunk, sorted by x, then z.
  pub fn chunk_positions(&self) -> Vec<ChunkPos> {
    let mut out: Vec<ChunkPos> = self.chunks.keys().copied().collect();
    out.sort_by_key(|p| (p.x, p.z));
    out
  }

  /// Every loaded chunk, each once, in no fixed order: a caller whose
  /// result depends on the order takes `chunk_positions`. It costs no
  /// lookup and no list, so the renderer can walk it in every frame
  /// (R583).
  pub fn loaded_chunks(&self) -> impl Iterator<Item = &Chunk> + '_ {
    self.chunks.values()
  }

  /// The loaded chunks that lie more than `reach` chunks from `centre`, in
  /// the order of `chunk_positions` (R584).
  pub fn chunks_beyond(
    &self,
    centre: ChunkPos,
    reach: i32,
  ) -> Vec<ChunkPos> {
    let mut out: Vec<ChunkPos> = self
      .chunks
      .keys()
      .copied()
      .filter(|pos| pos.chebyshev(centre) > reach)
      .collect();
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
  /// (and nothing taken) unless all nine are loaded. Until `put_region`
  /// they read as not loaded, and the caller sees to it that nobody loads
  /// them again (R584). The chunks are moved, and none of their blocks is
  /// copied.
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
      self.moved.push(pos);
    }
  }

  /// Marks a loaded chunk `Full` and queues its first light (Spec
  /// 1.7.1; architecture 4.6). The chunk counts as changed, since its
  /// status is saved with it (Spec 11.5.2, L5265; R572). Its places and its
  /// sculk catalysts are listed here, since decoration writes into a region
  /// and passes by `set_block` (R574, R679).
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
    let (_, places, catalysts) = find_in_chunk(chunk, self.content);
    self.places.replace(pos, places);
    self.sculk.catalysts.replace(pos, catalysts);
    self.moved.push(pos);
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

  /// Replaces the boxes of cells that no player and no process of the
  /// world changes, corners included (R602): the End ships, their piers
  /// and the house. Nothing is placed, broken, poured, lit, blown up,
  /// pushed or dropped in such a cell. `set_block` asks nothing: it is the
  /// hand of the game and of the commands.
  ///
  /// # Panics
  ///
  /// When the first corner of a box is not its low one.
  pub fn set_wards(&mut self, boxes: Vec<(BlockPos, BlockPos)>) {
    for (lo, hi) in &boxes {
      assert!(
        lo.x <= hi.x && lo.y <= hi.y && lo.z <= hi.z,
        "a ward goes from its low corner to its high one: {lo:?}, {hi:?}"
      );
    }
    self.wards = boxes;
  }

  /// Whether `pos` lies in a warded box (R602). It walks the list, so a
  /// rule asks it last, after what is cheaper.
  pub fn is_warded(&self, pos: BlockPos) -> bool {
    self.wards.iter().any(|(lo, hi)| {
      (lo.x..=hi.x).contains(&pos.x)
        && (lo.y..=hi.y).contains(&pos.y)
        && (lo.z..=hi.z).contains(&pos.z)
    })
  }

  /// Whether what has its feet at `feet` has fallen into the void, more
  /// than `VOID_DEPTH` blocks under the lowest layer (L70, L4581; R602).
  pub fn in_void(&self, feet: Vec3) -> bool {
    feet.y < f64::from(self.dimension.heights.min_y - VOID_DEPTH)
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
  /// (Spec 1.4.5 (L221), R10). It is 0 in the dream at every hour of the
  /// land, whose clock it carries along (APPROX, R616).
  pub fn sky_darkening(&self) -> u8 {
    if self.dimension.dream {
      return 0;
    }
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
  /// and a rain biome there (Spec 1.5.5 (L250-L251)). Never in a dimension
  /// without weather, where the weather of the Overworld is only carried
  /// along (Spec 1.5.1 (L226); R616).
  pub fn is_raining_at(&self, pos: BlockPos) -> bool {
    self.dimension.has_weather
      && self.weather.raining
      && self.can_see_sky(pos)
      && self.precipitation(pos) == Some(Precipitation::Rain)
  }

  /// How ready the clouds straight over the place `(x, z)` are to rain, from
  /// 0 for the last to 1 for the first (R710; docs/sky_design.md, 5.1).
  pub fn shower_ready(&self, x: f64, z: f64) -> f64 {
    self.ready_by(x, z, 0.0)
  }

  /// How deep in a shower the place `(x, y, z)` lies, once the clouds have
  /// gathered, as a share of the map: over 0 it is in one, and rain falls
  /// where it is over `FALL_FROM` (R710; docs/sky_design.md, 5.4).
  ///
  /// It asks for the clouds out of which the rain there has fallen, which
  /// the wind has carried along on its way down, as the picture does.
  pub fn rain_depth(&self, x: f64, y: f64, z: f64) -> f64 {
    let drop = LEAN * (y - CLOUD_BASE).min(0.0);
    let cover = f64::from(self.weather.shown(1.0).cover).min(MOST_COVER);
    self.ready_by(x, z, drop) - (1.0 - cover)
  }

  /// Whether anything falls out of the clouds on the way to `pos`, rain or
  /// snow, whatever roof is over it (R710; docs/sky_design.md, 5.4). The
  /// flag is asked first, so a clear day costs nothing.
  pub fn falls_at(&self, pos: BlockPos) -> bool {
    let wet = self.dimension.has_weather && self.weather.raining;
    if !wet || pos.y >= FALL_TOP {
      return false;
    }
    let [x, y, z] = [pos.x, pos.y, pos.z].map(|cell| f64::from(cell) + 0.5);
    self.rain_depth(x, y, z) > FALL_FROM
  }

  /// Puts the levels of the weather that are not saved where they belong,
  /// once the seed, the time, the weather and the rules of this world are
  /// set: after a load and after a trip (R710; docs/sky_design.md, 5.7).
  ///
  /// There is nothing to settle while every level is that of a flag, which
  /// `Weather::decode` sees to.
  pub fn settle_weather(&mut self) {}

  /// How ready the clouds are, from 0 to 1, that are over the place `(x, z)`
  /// moved by `drop` blocks along the wind.
  fn ready_by(&self, x: f64, z: f64, drop: f64) -> f64 {
    let time = self.game_time as f64;
    let east = x - CLOUD_WIND.0 * time + CLOUD_WIND_WAY.0 * drop;
    let south = z - CLOUD_WIND.1 * time + CLOUD_WIND_WAY.1 * drop;
    let cell = |at: f64| (at / CLOUD_CELL_BLOCKS).floor() as i64;
    let showers = self.showers.get_or_init(|| ShowerField::of(self.seed));
    f64::from(showers.ready(cell(east), cell(south))) / READY_MOST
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
  /// The `PlaceError` reasons. `Warded` when a cell that it would write
  /// lies in a ward (R602).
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
  /// `ChunkNotLoaded`, `OutOfHeight`, or `Unbreakable` (hardness -1, or a
  /// warded cell; R602).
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
  /// opening (Spec 1.3.5 (L158), R249). Where the ground does not reach out
  /// on both sides of it, it gets a platform to step out on (R660).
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

  /// Raises `game_time` and advances the clock (Spec 1.4.1 (L178)). In the
  /// dream the clock stands still: a night there takes no time (R616).
  pub fn tick_clock(&mut self) {
    self.game_time += 1;
    let runs = self.rules.advance_time && !self.dimension.dream;
    self.clock.advance(runs);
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
    let set: PosSet<ChunkPos> = ticking.iter().copied().collect();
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
    // R679: what grows from the sculk catalysts, in finished land alone.
    sculk::tick(self);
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

  /// Schedules an update of every fluid block of chunk `pos` that has
  /// somewhere to go, or that nothing feeds any more, and returns how many
  /// there are (R593, R644).
  ///
  /// The generator leaves water and lava standing where a cave cuts them
  /// open, and nothing else would start them. `raze` takes a spring away and
  /// does not tell what it fed. The chunks beside `pos` should be there,
  /// since what is not loaded takes no fluid and feeds none.
  pub fn wake_fluids(&mut self, pos: ChunkPos) -> usize {
    let cells = fluid_flow::standing(self, pos);
    for &(at, state) in &cells {
      fluid_flow::schedule(self, at, state);
    }
    cells.len()
  }

  /// Copies of the ticks waiting in chunk `pos`, for autosave.
  pub fn scheduled_in(&self, pos: ChunkPos) -> Vec<ScheduledTick> {
    self.ticks.in_chunk(pos)
  }

  /// Copies of all waiting ticks by their chunk, those of a chunk as
  /// `scheduled_in` gives them, for a save of many chunks (R585). A chunk
  /// with no waiting tick is not listed.
  pub fn scheduled_by_chunk(&self) -> HashMap<ChunkPos, Vec<ScheduledTick>> {
    self.ticks.by_chunk()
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

  /// The light steps that wait now, without a step of them (R720). Each of
  /// them may bring more.
  pub fn light_waiting(&self) -> usize {
    self.light.pending()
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
    Some(chunk.revision(i))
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

  /// `notify` for the `cells` of a block that was just put down. A door
  /// that is put down beside a source stands open from its first moment,
  /// so that is no movement, and its event is taken back (R612).
  pub(crate) fn notify_placed(&mut self, cells: &[BlockPos]) {
    let before = self.events.len();
    self.notify(cells);
    let after = self.events.split_off(before);
    let own = |event: &WorldEvent| {
      matches!(event, WorldEvent::PartMoved { at, .. }
        if cells.contains(&BlockPos::containing(*at)))
    };
    self.events.extend(after.into_iter().filter(|event| !own(event)));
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

  /// Says that the door, the trapdoor or the switch in the state `s` has
  /// moved, with its middle at `at`: that it opens or comes on (`on`), or
  /// that it shuts or goes off (R612).
  pub(crate) fn part_moved(&mut self, at: Vec3, s: BlockStateId, on: bool) {
    let kind = self.kind_of(s);
    self.emit(WorldEvent::PartMoved { at, kind, on });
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

  /// The sculk catalyst that answers a death at `feet`: the nearest one of
  /// those whose middle lies within 8 blocks (the second playtest report of
  /// 28 December 2026, issue 5; R679). It asks a list and looks at no block,
  /// so a hundred deaths in one tick cost next to nothing.
  pub fn catalyst_near(&self, feet: Vec3) -> Option<BlockPos> {
    self.sculk.catalysts.nearest(feet, sculk::CATALYST_RANGE)
  }

  /// Has the catalyst at `catalyst`, which `catalyst_near` gave, bloom for a
  /// death at `feet`, and lets sculk grow there for `points` of experience,
  /// one for each new block (R679). The caller then drops no orbs, also when
  /// there is nothing that sculk grows on.
  ///
  /// # Panics
  ///
  /// When no catalyst stands at `catalyst`.
  pub fn feed_catalyst(
    &mut self,
    catalyst: BlockPos,
    feet: Vec3,
    points: u32,
  ) {
    sculk::feed(self, catalyst, feet, points);
  }

  /// Lets the sculk that grows now come to its end at once, and returns the
  /// events of it, which `drain_events` does not give again (R679). What
  /// grows is not saved, so whoever saves the world for the last time, or
  /// leaves it, calls this first and nothing of the experience is lost by
  /// that.
  pub fn settle_sculk(&mut self) -> Vec<WorldEvent> {
    let before = self.events.len();
    sculk::settle(self);
    self.events.split_off(before)
  }

  /// The blooms of the catalysts whose souls are to be seen, the oldest
  /// first, for the renderer (R679).
  pub fn blooms(&self) -> &[SculkBloom] {
    &self.sculk.blooms
  }

  /// Replaces the boxes in which no sculk grows, corners included (R679):
  /// places whose blocks belong to the game, though a player may dig in some
  /// of them. The cells of the wards need not be among them.
  pub fn bar_sculk(&mut self, boxes: Vec<(BlockPos, BlockPos)>) {
    self.sculk.barred = boxes;
  }

  /// What the world knows of its sculk (R679).
  pub(crate) fn sculk(&self) -> &SculkLife {
    &self.sculk
  }

  /// What the world knows of its sculk, to change (R679).
  pub(crate) fn sculk_mut(&mut self) -> &mut SculkLife {
    &mut self.sculk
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
    // R679: so do the sculk catalysts, for the deaths near them.
    if old_kind == BlockKind::SculkCatalyst {
      self.sculk.catalysts.remove(pos);
    }
    if content.blocks.kind_of(s) == BlockKind::SculkCatalyst {
      self.sculk.catalysts.add(pos);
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

  /// Takes a use on the fence gate at `pos` (Spec 4.4.5 (L1659), 4.5
  /// (L1767); R625). A shut gate opens with its leaves away from `from`,
  /// where the user stands, and an open one shuts. Returns `false` when
  /// `pos` holds no gate, or lies in an unloaded chunk.
  pub fn use_fence_gate(&mut self, pos: BlockPos, from: Vec3) -> bool {
    if !self.is_loaded(pos) {
      return false;
    }
    fence_gate::use_at(self, pos, from)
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

  /// Whether a block keeps the lid of the container at `pos` shut (R682):
  /// for a shulker box any collision box in `shulker_lid_space`, and for a
  /// chest, of which both halves count, a solid, opaque, full block right
  /// above it. False for every other block, and for one in an unloaded
  /// chunk.
  pub fn container_is_held_shut(&self, pos: BlockPos) -> bool {
    container_lid::is_held_shut(self, pos)
  }

  /// The half block that the lid of the shulker box at `pos` moves into, in
  /// the direction the box faces (R682). `None` when `pos` holds no shulker
  /// box, or lies in an unloaded chunk.
  pub fn shulker_lid_space(&self, pos: BlockPos) -> Option<Aabb> {
    container_lid::lid_space(self, pos)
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
  /// as a player's use would give it, and so does every wooden door,
  /// wooden trapdoor and fence gate (R372, R373, R625). Returns how many
  /// took it.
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
      // R679: the bloom of a sculk catalyst is over.
      BlockKind::SculkCatalyst => sculk::end_bloom(self, t.pos),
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

  /// Adds the Hoppers of `chunk` to the hopper index (R308), its beds,
  /// bells and job sites to the place index (R574), and its sculk catalysts
  /// to theirs (R679).
  fn index_hoppers(&mut self, chunk: &Chunk) {
    let (hoppers, places, catalysts) = find_in_chunk(chunk, self.content);
    self.hoppers.extend(hoppers);
    self.places.replace(chunk.pos, places);
    self.sculk.catalysts.replace(chunk.pos, catalysts);
  }
}

/// The Hoppers of `chunk` (R308), the places a villager can claim in it
/// (R574) and its sculk catalysts (R679), found in one walk over its cells,
/// which runs on the main thread for every chunk that is loaded.
fn find_in_chunk(
  chunk: &Chunk,
  c: &Content,
) -> (Vec<BlockPos>, Vec<(BlockPos, PlaceKind)>, Vec<BlockPos>) {
  let mut hoppers = Vec::new();
  let mut places = Vec::new();
  let mut catalysts = Vec::new();
  let min_y = chunk.heights().min_y;
  // The last state that is none of them: most neighbours are equal.
  let mut plain = BlockStateId::AIR;
  for si in 0..chunk.section_count() {
    let Some(states) = chunk.section(si).states() else {
      continue;
    };
    for (i, &s) in states.iter().enumerate() {
      if s == BlockStateId::AIR || s == plain {
        continue;
      }
      let kind = c.blocks.kind_of(s);
      let hopper = kind == BlockKind::Hopper;
      let catalyst = kind == BlockKind::SculkCatalyst;
      let place = PlaceKind::of_state(&c.blocks, s);
      if !hopper && !catalyst && place.is_none() {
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
      if catalyst {
        catalysts.push(at);
      }
      if let Some(kind) = place {
        places.push((at, kind));
      }
    }
  }
  (hoppers, places, catalysts)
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
  use haiku_content::{
    BedPart, CopperStage, DyeColor, Profession, RockKind,
  };
  use haiku_core::{ChunkRect, DimensionHeights};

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

  /// What has opened or come on (true) and what has shut or gone off since
  /// the last look at the events, in the order it happened (R612).
  pub(crate) fn moved(w: &mut World) -> Vec<(BlockKind, bool)> {
    w.drain_events()
      .into_iter()
      .filter_map(|event| match event {
        WorldEvent::PartMoved { kind, on, .. } => Some((kind, on)),
        _ => None,
      })
      .collect()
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

  /// The number that `Chunk::changes` gives for a chunk, with what it
  /// stands for: the status, and the revision and the emptiness of every
  /// section (R583).
  type ChangeFacts = (u64, ChunkStatus, Vec<(u32, bool)>);

  /// The change facts of every loaded chunk of `w` (R583).
  fn change_facts(w: &World) -> HashMap<ChunkPos, ChangeFacts> {
    w.loaded_chunks()
      .map(|chunk| {
        let sections = (0..chunk.section_count())
          .map(|i| (chunk.revision(i), chunk.section(i).is_empty()))
          .collect();
        (chunk.pos, (chunk.changes(), chunk.status, sections))
      })
      .collect()
  }

  #[test]
  fn r583_every_change_of_a_section_or_a_status_changes_its_chunk() {
    type Step = fn(&mut World);
    let steps: [(&str, Step); 6] = [
      ("a block write at a corner of a section", |w| {
        let dirt = w.state_of(BlockKind::Dirt);
        let corner = BlockPos::new(0, 80, 0);
        w.set_block(corner, dirt, SetBlockFlags::RAW).expect("loaded");
      }),
      ("the write that empties the section again", |w| {
        let corner = BlockPos::new(0, 80, 0);
        w.set_block(corner, BlockStateId::AIR, SetBlockFlags::RAW)
          .expect("loaded");
      }),
      ("a torch and its light", |w| {
        put_kind(w, BlockPos::new(8, SURFACE + 1, 8), BlockKind::Torch);
      }),
      ("a status written into the field", |w| {
        let chunk = w.chunk_mut(ChunkPos::new(1, 1)).expect("loaded");
        chunk.status = ChunkStatus::Decorated;
      }),
      ("a finished chunk", |w| w.finish_chunk(ChunkPos::new(1, 1))),
      ("the light of the finished chunk", |w| {
        w.process_light(usize::MAX);
      }),
    ];
    let mut w = flat_world();
    for (name, step) in steps {
      let before = change_facts(&w);
      step(&mut w);
      let after = change_facts(&w);
      assert_eq!(before.len(), after.len(), "{name}");
      let mut changed = 0;
      for (pos, (number, status, sections)) in &after {
        let (old_number, old_status, old_sections) = &before[pos];
        let same = status == old_status && sections == old_sections;
        assert_eq!(number == old_number, same, "{name} at {pos:?}");
        changed += usize::from(!same);
      }
      // The light of the finished chunk may have nothing left to spread.
      let quiet = name == "the light of the finished chunk";
      assert!(changed > 0 || quiet, "{name} changed nothing");
    }
  }

  #[test]
  fn r583_the_loaded_chunks_are_walked_once_each() {
    let w = flat_world();
    let mut met: Vec<ChunkPos> = w.loaded_chunks().map(|c| c.pos).collect();
    met.sort_by_key(|p| (p.x, p.z));
    assert_eq!(met, w.chunk_positions());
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
  fn r584_every_chunk_that_changes_is_noted_once() {
    let heights = DimensionHeights::OVERWORLD;
    let at = |x: i32, z: i32| ChunkPos::new(x, z);
    let mut w = World::new(1, Rng::new(1), Content::get());
    for x in -1..=1 {
      for z in -1..=1 {
        w.insert_terrain(Chunk::new(at(x, z), heights));
      }
    }
    assert_eq!(w.take_moved(), w.chunk_positions(), "all nine came");
    assert!(w.take_moved().is_empty(), "each is told once");
    let region = w.take_region(at(0, 0)).expect("nine chunks");
    assert!(w.take_moved().is_empty(), "the taker knows");
    w.put_region(region);
    let mut back = w.take_moved();
    back.sort_by_key(|p| (p.x, p.z));
    assert_eq!(back, w.chunk_positions(), "all nine are back");
    w.finish_chunk(at(0, 0));
    w.remove_chunk(at(1, 1));
    w.insert_chunk(Chunk::new(at(5, 0), heights));
    assert_eq!(w.take_moved(), vec![at(0, 0), at(1, 1), at(5, 0)]);
    assert_eq!(w.chunks_beyond(at(0, 0), 1), vec![at(5, 0)]);
    assert!(w.chunks_beyond(at(0, 0), 5).is_empty());
  }

  #[test]
  #[should_panic(expected = "not new land")]
  fn r584_only_bare_terrain_comes_in_without_a_search() {
    let mut w = World::new(1, Rng::new(1), Content::get());
    let pos = ChunkPos::new(0, 0);
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Decorated;
    w.insert_terrain(chunk);
  }

  #[test]
  fn r640_a_chunk_that_was_changed_outside_comes_in_with_new_light() {
    let c = Content::get();
    let state = |kind| c.blocks.default_state(kind);
    let mut w = flat_world();
    let mut chunk =
      w.remove_chunk(ChunkPos::new(0, 0)).expect("it is loaded");
    chunk.set_raw(15, SURFACE + 1, 8, state(BlockKind::Glowstone), c);
    chunk.set_raw(4, SURFACE + 9, 4, state(BlockKind::Dirt), c);
    chunk.dirty = false;
    w.insert_relit(chunk);
    w.process_light(usize::MAX);
    let lamp = |x: i32| w.block_light(BlockPos::new(x, SURFACE + 1, 8));
    assert_eq!((lamp(15), lamp(13)), (Some(15), Some(13)));
    assert_eq!(lamp(17), Some(13), "over the border");
    let sky = |x: i32| w.sky_light(BlockPos::new(x, SURFACE + 8, 4));
    assert_eq!((sky(4), sky(5)), (Some(14), Some(15)), "under the roof");
    let chunk = w.chunk(ChunkPos::new(0, 0)).expect("it is loaded");
    assert!(chunk.dirty, "its new light is saved");
  }

  #[test]
  fn r644_what_is_lifted_stands_twice_and_what_is_razed_not_at_all() {
    let mut w = flat_world();
    let (from, to) = (ChunkPos::new(0, 0), ChunkPos::new(1, -1));
    // Section 9 of the Overworld begins at layer 80.
    let lamp = BlockPos::new(15, 90, 8);
    let foreign = BlockPos::new(3, 100, 3);
    let below = BlockPos::new(3, 79, 3);
    put_kind(&mut w, lamp, BlockKind::Glowstone);
    put_kind(&mut w, foreign, BlockKind::Dirt);
    put_kind(&mut w, below, BlockKind::Hopper);
    let top = BlockPos::new(4, 101, 4);
    put_kind(&mut w, top, BlockKind::Hopper);
    w.lift(from, to, 9..=12);
    w.even_light(to);
    w.process_light(usize::MAX);
    let glowstone = Some(BlockKind::Glowstone);
    let twin = lamp.add(16, 0, -16);
    assert_eq!((w.kind_at(lamp), w.kind_at(twin)), (glowstone, glowstone));
    assert_eq!(w.block_light(twin), Some(15));
    let gone = w.kind_at(below.add(16, 0, -16));
    assert_eq!(gone, Some(BlockKind::Air), "it lies under the sections");
    let dirt = w.block(foreign).expect("it is loaded");
    w.raze(from, 9..=12, &[(foreign, dirt)]);
    w.even_light(from);
    w.process_light(usize::MAX);
    assert_eq!(w.block(foreign), Some(dirt), "it was to be left");
    assert_eq!(w.kind_at(lamp), Some(BlockKind::Air));
    assert_eq!(w.block_light(lamp), Some(0), "no light stays behind");
    assert_eq!(w.sky_light(lamp), Some(15));
    let hoppers = w.hoppers_in(&[from]);
    assert_eq!(hoppers, [below], "the lists know of what is gone");
    assert_eq!(w.kind_at(twin), glowstone, "the copy stands");
  }

  /// Writes the block of `kind` at `at` with its light queued, and without
  /// updates of what is beside it.
  fn set_kind(w: &mut World, at: BlockPos, kind: BlockKind) {
    let state = w.state_of(kind);
    w.set_block(at, state, SetBlockFlags::LIGHT).expect("loaded");
  }

  /// Panics unless `a` and `b` have the same blocks, the same light, the
  /// same heights and the same lists.
  fn assert_same_land(a: &mut World, b: &mut World) {
    a.take_lost_places();
    b.take_lost_places();
    assert_eq!(a.chunk_positions(), b.chunk_positions());
    for pos in a.chunk_positions() {
      let (one, other) = (&a.chunks[&pos], &b.chunks[&pos]);
      for si in 0..one.section_count() {
        let (s, t) = (one.section(si), other.section(si));
        for i in 0..SECTION_VOLUME {
          let cell = |of: &Section| {
            (of.get(i), of.block_light().get(i), of.sky_light().get(i))
          };
          assert_eq!(cell(s), cell(t), "{pos:?}, section {si}, cell {i}");
        }
        assert_eq!(s.random_tickers(), t.random_tickers());
      }
      for kind in HeightmapKind::ALL {
        for i in 0..=u8::MAX {
          let at = |chunk: &Chunk| chunk.height(kind, i % 16, i / 16);
          assert_eq!(at(one), at(other), "{pos:?} {kind:?} {i}");
        }
      }
    }
    assert_eq!(a.rods, b.rods);
    assert_eq!(a.hoppers, b.hoppers);
    assert_eq!(a.torches, b.torches);
    assert_eq!(a.places, b.places);
    assert_eq!(a.scheduled_by_chunk(), b.scheduled_by_chunk());
  }

  #[test]
  fn r644_razed_land_is_that_of_a_world_that_never_had_the_stones() {
    let mut plain = flat_world();
    // The harbour: a roof with a lamp, a hopper, a bell and a rod under it,
    // and a stone of his in the air where the stage will be.
    let floor = SURFACE + 1;
    let planks = BlockKind::Rock(RockKind::PurpurBlock);
    for (x, z) in (0..100).map(|i| (i % 10 - 4, i / 10 - 4)) {
      set_kind(&mut plain, BlockPos::new(x, floor + 4, z), planks);
    }
    for (x, kind) in [
      (0, BlockKind::Torch),
      (1, BlockKind::Hopper),
      (2, BlockKind::Bell),
      (3, BlockKind::LightningRod(CopperStage::Unaffected)),
    ] {
      set_kind(&mut plain, BlockPos::new(x, floor, 0), kind);
    }
    let his = [BlockPos::new(5, 120, 5), BlockPos::new(6, 120, 5)];
    set_kind(&mut plain, his[0], BlockKind::Dirt);
    set_kind(&mut plain, his[1], BlockKind::Torch);
    plain.process_light(usize::MAX);
    let mut w = plain.clone();
    // The stage: a slab over nine chunks, with lamps over its edge and deep
    // under it, whose light comes down to the harbour, and with one of each
    // thing that the world keeps a list of.
    let stone = BlockKind::Rock(RockKind::EndStone);
    let nine = ChunkRect::around(ChunkPos::new(0, 0), 1);
    for pos in nine.positions() {
      for i in 0..=u8::MAX {
        set_kind(&mut w, pos.block(i % 16, 110, i / 16), stone);
      }
      let lamp = pos.block(15, 82, 0);
      set_kind(&mut w, lamp, BlockKind::Glowstone);
      set_kind(&mut w, pos.block(0, 111, 9), BlockKind::Glowstone);
      let clock = pos.block(4, 111, 4);
      set_kind(&mut w, clock, BlockKind::RedstoneTorch);
      w.torch_record_mut(clock);
      let lit = w.block(clock).expect("loaded");
      w.schedule_state(clock, lit, 40);
      set_kind(&mut w, pos.block(5, 111, 4), BlockKind::Hopper);
      set_kind(&mut w, pos.block(6, 111, 4), BlockKind::Bell);
      let rod = BlockKind::LightningRod(CopperStage::Exposed);
      set_kind(&mut w, pos.block(7, 111, 4), rod);
    }
    // A tick of his own waits under it in both worlds.
    let bell = plain.state_of(BlockKind::Bell);
    for world in [&mut w, &mut plain] {
      world.schedule_state(BlockPos::new(2, floor, 0), bell, 90);
    }
    w.process_light(usize::MAX);
    let under = BlockPos::new(8, floor + 6, 8);
    assert_eq!(plain.sky_light(under), Some(15));
    assert!(w.sky_light(under).is_some_and(|sky| sky < 15), "in the shade");
    assert_eq!(w.hoppers.len(), 10);
    // It goes chunk by chunk, and light is spread in between.
    for pos in nine.positions() {
      let left: Vec<(BlockPos, BlockStateId)> = his
        .into_iter()
        .filter(|at| at.chunk() == pos)
        .map(|at| (at, w.block(at).expect("loaded")))
        .collect();
      w.raze(pos, 9..=12, &left);
      assert!(w.chunk(pos).is_some_and(|chunk| chunk.dirty));
      w.process_light(100);
    }
    for pos in nine.positions() {
      w.even_light(pos);
      w.process_light(100);
    }
    w.process_light(usize::MAX);
    assert_same_land(&mut w, &mut plain);
  }

  #[test]
  fn r644_a_copy_has_the_light_it_had_and_is_in_no_list() {
    let mut w = flat_world();
    let (from, to) = (ChunkPos::new(0, 0), ChunkPos::new(2, 2));
    for (x, y, kind) in [
      (3, 90, BlockKind::Glowstone),
      (4, 90, BlockKind::Hopper),
      (5, 90, BlockKind::Bell),
      // The layer under the sections that are lifted.
      (3, 79, BlockKind::Dirt),
    ] {
      put_kind(&mut w, BlockPos::new(x, y, 3), kind);
    }
    let before = w.clone();
    let copied = BlockPos::new(35, 90, 35).section();
    let drawn = |w: &World| w.section_revision(copied);
    w.lift(from, to, 9..=12);
    assert_ne!(drawn(&w), drawn(&before), "it is to be drawn");
    assert_eq!(w.process_light(usize::MAX), 0, "no light spreads from it");
    for si in 9..=12 {
      let (own, copy) = (&w.chunks[&from], &w.chunks[&to]);
      assert_eq!(own.section(si), copy.section(si), "section {si}");
    }
    let dirt = w.kind_at(BlockPos::new(35, 79, 35));
    assert_eq!(dirt, Some(BlockKind::Air));
    let copy = &w.chunks[&to];
    assert_eq!(copy.height(HeightmapKind::WorldSurface, 3, 3), 91);
    assert_eq!((&w.hoppers, &w.places), (&before.hoppers, &before.places));
    // And it goes again without a trace.
    w.raze(to, 9..=12, &[]);
    w.even_light(to);
    w.process_light(usize::MAX);
    let mut before = before;
    assert_same_land(&mut w, &mut before);
  }

  #[test]
  #[should_panic(expected = "has no room for a copy")]
  fn r644_no_copy_is_put_over_blocks() {
    let mut w = flat_world();
    let at = BlockPos::new(20, 90, 3);
    put_kind(&mut w, at, BlockKind::Dirt);
    w.lift(ChunkPos::new(0, 0), at.chunk(), 9..=12);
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
  fn r720_all_land_is_taken_as_it_is_chunk_by_chunk() {
    let mut w = flat_world();
    put_kind(&mut w, BlockPos::new(1, 64, 1), BlockKind::Hopper);
    w.schedule_tick(BlockPos::new(1, 64, 0), BlockId(1), 9);
    w.schedule_tick(BlockPos::new(-3, 64, 0), BlockId(1), 7);
    w.schedule_tick(BlockPos::new(0, 64, 0), BlockId(1), 5);
    let mut one_by_one = w.clone();
    let (land, mut ticks) = w.take_land();
    let order: Vec<ChunkPos> = land.iter().map(|chunk| chunk.pos).collect();
    assert_eq!(order, all_chunks(&one_by_one));
    for chunk in land {
      let pos = chunk.pos;
      let waiting = ticks.remove(&pos).unwrap_or_default();
      assert_eq!(waiting, one_by_one.take_scheduled(pos), "{pos:?}");
      assert_eq!(Some(chunk), one_by_one.remove_chunk(pos), "{pos:?}");
    }
    assert!(ticks.is_empty());
    assert!(all_chunks(&w).is_empty());
    assert!(w.scheduled_by_chunk().is_empty());
    assert!(w.hoppers_in(&order).is_empty());
  }

  #[test]
  fn r585_the_ticks_by_chunk_are_those_of_each_chunk() {
    let mut w = flat_world();
    let near = ChunkPos::new(0, 0);
    let west = ChunkPos::new(-1, 0);
    w.schedule_tick(BlockPos::new(1, 64, 0), BlockId(1), 9);
    w.schedule_tick(BlockPos::new(-3, 64, 0), BlockId(1), 7);
    w.schedule_tick(BlockPos::new(0, 64, 0), BlockId(1), 5);
    let all = w.scheduled_by_chunk();
    assert_eq!(all.len(), 2, "a chunk with no tick is not listed");
    assert_eq!(all[&near], w.scheduled_in(near), "in the same order");
    assert_eq!(all[&near].len(), 2);
    assert_eq!(all[&west], w.scheduled_in(west));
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
  fn r616_it_rains_nowhere_in_a_dimension_without_weather() {
    let mut w = flat_world();
    let mut rng = Rng::new(3);
    w.weather.set(WeatherKind::Rain, Some(5_000), &mut rng);
    let open = BlockPos::new(4, SURFACE + 1, 4);
    assert!(w.is_raining_at(open));
    w.dimension.has_weather = false;
    assert!(w.weather.raining, "the weather of the land goes along");
    assert!(!w.is_raining_at(open));
  }

  #[test]
  fn r710_the_rain_at_a_place_comes_out_of_the_clouds_it_leaned_from() {
    let mut w = flat_world();
    let field = ShowerField::of(w.seed);
    let ready = |ix: i64, iz: i64| f64::from(field.ready(ix, iz)) / 255.0;
    // Straight under the clouds nothing has leaned yet.
    let cell = (25, -7);
    let (x, z) = (cell.0 as f64 * 4.0 + 1.0, cell.1 as f64 * 4.0 + 3.0);
    let own = ready(cell.0, cell.1);
    assert_eq!(w.shower_ready(x, z), own);
    let depth = w.rain_depth(x, 192.0, z);
    assert!((depth - (own - (1.0 - 1.15))).abs() < 1e-6, "{depth}");
    // 100 blocks under them the rain has come 28 blocks along the wind:
    // 26.88 to the east and 7.84 to the south.
    let from = ((x - 26.88) / 4.0, (z - 7.84) / 4.0);
    let own = ready(from.0.floor() as i64, from.1.floor() as i64);
    let depth = w.rain_depth(x, 92.0, z);
    assert!((depth - (own - (1.0 - 1.15))).abs() < 1e-6, "{depth}");
    // The wind has moved the map on by 48 blocks and 14.
    w.game_time = 1_000;
    let from = ((x - 48.0) / 4.0, (z - 14.0) / 4.0);
    let own = ready(from.0.floor() as i64, from.1.floor() as i64);
    assert_eq!(w.shower_ready(x, z), own);
  }

  #[test]
  fn r710_a_rain_that_was_set_falls_everywhere_under_216() {
    let mut w = flat_world();
    let mut rng = Rng::new(3);
    let places = (0..64).map(|k| BlockPos::new(k * 61, SURFACE, k * -47));
    let places: Vec<BlockPos> = places.collect();
    assert!(!places.iter().any(|&at| w.falls_at(at)), "it does not rain");
    w.weather.set(WeatherKind::Rain, Some(5_000), &mut rng);
    assert!(places.iter().all(|&at| w.falls_at(at)));
    assert!(w.falls_at(BlockPos::new(4, 215, 4)));
    assert!(!w.falls_at(BlockPos::new(4, 216, 4)), "over the clouds");
    w.dimension.has_weather = false;
    assert!(!places.iter().any(|&at| w.falls_at(at)));
  }

  #[test]
  fn r616_the_clock_stands_in_the_dream_and_the_game_time_goes_on() {
    let mut w = World::new_in(
      DimensionType::AETHER,
      1,
      Rng::new(1),
      Content::get(),
    );
    w.clock.set(18_000);
    let hour = w.clock.total_ticks;
    for _ in 0..200 {
      w.tick_clock();
    }
    assert_eq!((w.game_time, w.clock.total_ticks), (200, hour));
    // The night of the land darkens nothing there.
    assert_eq!(w.sky_darkening(), 0);
    w.dimension.dream = false;
    assert_eq!(w.sky_darkening(), 11, "at the same hour elsewhere");
    w.tick_clock();
    assert_eq!((w.game_time, w.clock.total_ticks), (201, hour + 1));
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

  #[test]
  fn r679_a_catalyst_of_an_ancient_city_is_found_once_its_chunk_is_done() {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    for z in -1..=1 {
      for x in -1..=1 {
        let pos = ChunkPos::new(x, z);
        w.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
      }
    }
    let home = ChunkPos::new(0, 0);
    let at = BlockPos::new(4, -40, 9);
    let mut region = w.take_region(home).expect("nine chunks are loaded");
    region.set_block(at, w.state_of(BlockKind::SculkCatalyst));
    w.put_region(region);
    assert_eq!(w.catalyst_near(at.center()), None, "not finished yet");
    w.finish_chunk(home);
    assert_eq!(w.catalyst_near(at.center()), Some(at));
    // And in a chunk that comes from the files.
    let far = ChunkPos::new(8, 8);
    let mut chunk = Chunk::new(far, DimensionHeights::OVERWORLD);
    let catalyst = c.blocks.default_state(BlockKind::SculkCatalyst);
    chunk.set_raw(2, 70, 5, catalyst, c);
    w.insert_chunk(chunk);
    let there = BlockPos::new(130, 70, 133);
    assert_eq!(w.catalyst_near(there.center()), Some(there));
  }

  #[test]
  fn r602_a_ward_holds_both_of_its_corners_and_no_cell_beside_it() {
    let mut w = flat_world();
    let lo = BlockPos::new(1, SURFACE, -3);
    let hi = BlockPos::new(4, SURFACE + 2, 0);
    let other = BlockPos::new(20, SURFACE, 20);
    assert!(!w.is_warded(lo), "a new world has no ward");
    w.set_wards(vec![(other, other), (lo, hi)]);
    for cell in [lo, hi, other, BlockPos::new(2, SURFACE + 1, -1)] {
      assert!(w.is_warded(cell), "{cell:?}");
    }
    for cell in [
      lo.add(-1, 0, 0),
      lo.add(0, -1, 0),
      lo.add(0, 0, -1),
      hi.add(1, 0, 0),
      hi.add(0, 1, 0),
      hi.add(0, 0, 1),
    ] {
      assert!(!w.is_warded(cell), "{cell:?}");
    }
    w.set_wards(Vec::new());
    assert!(!w.is_warded(lo), "the new list replaces the old one");
  }

  #[test]
  #[should_panic(expected = "from its low corner")]
  fn r602_a_ward_with_its_corners_the_wrong_way_round_is_refused() {
    let mut w = flat_world();
    let (lo, hi) = (BlockPos::new(0, 0, 0), BlockPos::new(3, 3, -1));
    w.set_wards(vec![(lo, hi)]);
  }

  #[test]
  fn r602_the_game_and_the_commands_write_in_a_ward() {
    let mut w = flat_world();
    let at = BlockPos::new(0, SURFACE, 0);
    w.set_wards(vec![(at, at)]);
    let glass = w.state_of(BlockKind::Glass);
    let grass = w.state_of(BlockKind::GrassBlock);
    let old = w.set_block(at, glass, SetBlockFlags::DEFAULT);
    assert_eq!(old, Ok(grass));
    assert_eq!(w.block(at), Some(glass));
  }

  #[test]
  fn r602_the_void_begins_64_blocks_under_the_lowest_layer() {
    for dimension in [DimensionType::OVERWORLD, DimensionType::END] {
      let bottom = f64::from(dimension.heights.min_y);
      let w = World::new_in(dimension, 1, Rng::new(1), Content::get());
      let at = |y: f64| Vec3::new(4_194_310.5, y, -7.5);
      assert!(!w.in_void(at(bottom)), "under the floor is no void yet");
      assert!(!w.in_void(at(bottom - 64.0)));
      assert!(w.in_void(at(bottom - 64.001)));
    }
  }
}
