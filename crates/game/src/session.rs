//! Session: one loaded world and its tick (11.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use haiku_audio::{
  Audio, BlockAction, BlockSound, Gait, MovingPart, Sound, VoicePlace,
};
use haiku_content::{
  BlockKind, Content, ItemDrop, ItemKind, ItemUse, MobCue, MobKind,
  PropertyKey, SpawnCategory, StatusEffect,
};
use haiku_core::{
  mix64, Aabb, BlockPos, ChunkPos, ChunkRect, DimensionId, EntityId,
  PosMap, PosSet, Rng, Vec3, TICKS_PER_SECOND,
};
use haiku_gen::{FortressMap, Generator};
use haiku_items::{
  drops_with_contents, BlockEntities, BlockEntity, BookDraw, BookId,
  Container, Hand, ItemStack, Menu, StewDraw, TradeTerms,
  LootTable, MenuKind, ABANDONED_CAMP_BARREL, ABANDONED_CAMP_CHEST,
  ABANDONED_CAMP_SECRET_CHEST, ANCIENT_CITY_CHEST,
  ANCIENT_CITY_ICE_BOX_CHEST, BASTION_BRIDGE_CHEST,
  BASTION_HOGLIN_STABLE_CHEST, BASTION_OTHER_CHEST, BASTION_TREASURE_CHEST,
  BURIED_TREASURE_CHEST, DESERT_PYRAMID_CHEST, IGLOO_CHEST,
  JUNGLE_TEMPLE_CHEST, MINESHAFT_CHEST, MONSTER_ROOM_CHEST,
  NETHER_BRIDGE_CHEST,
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
use haiku_items::{END_SHIP_CHEST, SHIP_CHART_CHEST};
use haiku_mobs::{
  EntityEvent, EntityKind, EntityStore, MobTickContext, MooshroomUse,
  NaturalSpawner, SpawnReason,
};
use haiku_player::{
  GameMode, Player, PlayerEvent, PlayerInput, PlayerTickContext, SignWork,
  SleepState,
};
use haiku_save::{
  ChunkCapture, DreamWay, LevelData, LoadedChunk, RecordChange, WorldSave,
};
use haiku_world::{
  ArrowFill, BlockHit, ChestLoot, ChunkRegion, ChunkStatus, Explosion,
  ExplosionPlan, FluidMode, SetBlockFlags, ShipStock, World, WorldEvent,
};

use crate::arrival::Arrival;
use crate::chunk_budget::ChunkBudget;
use crate::chunk_loader::ChunkLoader;
use crate::container_readings::ContainerReadings;
use crate::dream_trip::DreamTrip;
use crate::fight::Fight;
use crate::fixed_stock::fixed_stock;
use crate::fleet::Fleet;
use crate::footsteps::plan_footsteps;
use crate::game_error::GameError;
use crate::hopper;
use crate::land_maps::LandMaps;
use crate::land_order::square;
use crate::land_work::LandWork;
use crate::perf_counter::Counter;
use crate::perf_counters::PerfCounters;
use crate::perf_counts::Counts;
use crate::perf_interval::Interval;
use crate::perf_phase::Phase;
use crate::portal_timer::PortalTimer;
use crate::reveal_run::RevealRun;
use crate::save_run::SaveRun;
use crate::stronghold_sync::StrongholdSync;
use crate::stronghold_watch::StrongholdWatch;
use crate::tick_stats::TickStats;
use crate::totem_stage::TotemStage;
use crate::triggered;
use crate::world_info::now_ms;

mod aether;
mod arrows;
mod banners;
mod bars;
mod boat_chest;
mod books;
mod choosing;
mod crystals;
mod dragon;
mod dragon_cmd;
mod dreaming;
mod end_exit;
mod eye;
mod far_ship;
#[cfg(test)]
mod fight_fixture;
mod fights;
mod halls;
mod gates;
mod harbour;
mod hearing;
mod homes;
mod join;
mod land;
mod lands;
mod leaving;
mod lids;
mod link;
mod looms;
mod lore;
mod monster_rooms;
mod moorings;
mod old_towers;
mod parts;
mod pearl;
mod pedestals;
mod posing;
mod provisions;
mod readout;
mod respawn;
mod reveal;
#[cfg(test)]
mod reward_tests;
mod sailing;
mod saving;
mod shield;
mod score;
mod score_act;
mod score_clock;
mod score_clocks;
mod score_glow;
mod score_lights;
mod score_mood;
mod score_music;
mod score_news;
mod score_ring;
mod score_rows;
mod score_spot;
mod score_time;
mod score_trial;
mod sculk;
mod ship_scene;
mod ship_view;
mod sight;
mod skyfall;
mod sleep;
mod spawners;
mod tallies;
#[cfg(test)]
mod stage_fixture;
mod stones;
mod story;
mod story_cmd;
mod stronghold;
mod stronghold_cmd;
#[cfg(test)]
mod stronghold_fixture;
mod town;
mod travel;
mod trial;
mod vault;
mod voyage;
mod wards;
mod weather_voices;
#[cfg(test)]
pub(crate) mod wake_fixture;
mod end_ship_cmd;
mod ship_cmd;
mod still_water;
mod surge;
mod enchant_cmd;
#[cfg(test)]
mod flat_tests;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod voyage_tests;
mod totem;
mod trade_watch;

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
pub const SIMULATION_DISTANCE: u32 = 12;

/// The mob spawning radius, in chunks, Chebyshev (L3323, R49).
pub const MOB_SPAWN_CHUNK_RADIUS: i32 = 8;

/// The render distance default, in chunks (L5968).
pub const DEFAULT_RENDER_DISTANCE: u32 = 12;

/// Ticks of mining progress between two strikes that are heard (the
/// block breaking spec, section 7 rule 5: "on every 4th tick").
const HIT_INTERVAL_TICKS: u32 = 4;

/// Ticks of eating or drinking between two bites or gulps that are
/// heard (R523). APPROX: the spec names the eat and drink sounds
/// (13.7.3) and no rhythm for them; 4 ticks gives 8 bites in a meal of
/// 32 ticks.
const CHEW_INTERVAL_TICKS: u32 = 4;

/// The points of damage up to which a fall or a crash sounds light, as a
/// fall of seven blocks does (APPROX: no document gives the limit; R558).
const SMALL_FALL_POINTS: f32 = 4.0;

/// How loud a throw is, against the bow whose clip it has (the owner's sound
/// table; R732).
const THROW_LEVEL: f32 = 0.5;

/// The speed of that clip in a throw, the lowest and from step to step, and
/// how many steps there are: deeper than a bow (APPROX, the table gives no
/// pitch, R732).
const THROW_PITCH: (f32, f32) = (0.5, 0.03);

/// The steps of it (APPROX, the same).
const THROW_PITCHES: u64 = 4;

/// The speed of the clip of an orb, the lowest and from step to step
/// (APPROX, the same).
const ORB_PITCH: (f32, f32) = (0.9, 0.07);

/// The steps of it, and by how many it goes on from orb to orb, so that all
/// come by (APPROX, the same).
const ORB_PITCHES: u64 = 8;

/// See `ORB_PITCHES`.
const ORB_STRIDE: u64 = 3;

/// The speed of a glide, in blocks per tick, at which its wind is loudest
/// (own value, R558).
const FULL_WIND_SPEED: f64 = 1.6;

/// How much the loudness of the wind changes in a tick (own value, R558).
const WIND_STEP: f32 = 0.08;

/// Chunks requested beyond the larger of the render and simulation
/// distances, so that the ring at that distance can decorate and reach
/// `Full` (architecture section 5, step 2). Chunks beyond that distance
/// plus this margin and `UNLOAD_SLACK` unload.
pub const CHUNK_MARGIN: i32 = 2;

/// Chunks beyond the load radius that stay loaded once they are loaded
/// (lag stage 24). A chunk is requested and loaded only within the load
/// radius, and unloaded only beyond the load radius plus this slack, so a
/// player who steps back and forth over one chunk border does not unload
/// and reload a row of chunks each time. APPROX: our own tunable, since
/// the game rules give no unload distance. 1 chunk covers a walk over one
/// border and back, at the cost of at most one more ring of chunks in
/// memory.
pub const UNLOAD_SLACK: i32 = 1;

/// The ticks over which a backlog of far chunks is unloaded at the
/// least (lag stage 24). A tick whose budget is spent still unloads the
/// backlog divided by this, rounded up, so the chunks that wait to
/// unload cannot pile up while the player keeps crossing chunk borders,
/// and no later tick has to unload them all at once. APPROX: the owner's
/// logs give no value; 8 keeps a row of 29 chunks to 4 unloads a tick.
const UNLOAD_SPREAD: usize = 8;

/// The most far chunks that a tick whose budget is spent unloads (R584).
/// A teleport at a render distance of 32 leaves 5,041 of them behind, and
/// an eighth of those takes some 450 ms, in the tick in which he arrives.
/// APPROX: our own tunable. A glide at 33 blocks a second leaves up to 10
/// chunks a tick behind, so 16 keep up with it, and the land of a teleport
/// is gone after 16 seconds.
const UNLOAD_MOST: usize = 16;

/// The chunk ring around the player that must be `Full` before the chunk
/// budget of play applies (lag stage 24): 1 gives the player's own chunk
/// and its eight neighbours. While one of them is missing or not `Full`,
/// the chunk work of the tick has `CATCH_UP_LIMIT`, so the ground near the
/// player is not held back. APPROX: our own tunable, since the game rules
/// give no such ring. 1 is the ring that a respawn needs `Full` too
/// (`RESPAWN_READY_RING`).
const CATCH_UP_RING: i32 = 1;

/// The wall time that the chunk work of one tick may take while somebody
/// waits for land: behind the loading screen, and in the ticks that catch
/// up (`Session::catching_up`; R584).
///
/// APPROX: our own tunable. Such a tick had no limit before, and took 100
/// to 470 ms in the owner's log, in which nothing was drawn. The slow part
/// is with the workers now, so 20 ms of each 50 are enough to take in and
/// to finish all that they make, and the rest draws the loading screen and
/// builds the meshes that it waits for too.
pub(crate) const CATCH_UP_LIMIT: Duration = Duration::from_millis(20);

/// The unloaded chunks that wait before the save thread is given them, all
/// at once and only when it is idle (R585). The spec saves up to 200 in a
/// tick (L5266). APPROX: every write rewrites whole region files (R2), so
/// one write of all that wait costs little more than one of 200, and on a
/// slow disk the chunks that come meanwhile share the next one.
pub const UNLOAD_WRITE_BATCH: usize = 200;

/// The unloaded chunks that may wait for the disk (R585). While that many
/// wait, no far chunk unloads, and those that stay are unloaded when there
/// is room again. APPROX, our own tunable: at some 90 KB a chunk these are
/// 90 MB, and a glide along a view of 32 chunks unloads 150 a second.
const WAITING_LIMIT: usize = 1_024;

/// The time that the copies of a save may take in one tick, or in one
/// frame behind a menu (R585). A copy that has begun is finished, and the
/// closing step of a save comes on top. APPROX, our own tunable.
pub(crate) const COPY_LIMIT: Duration = Duration::from_millis(2);

/// The time that a save may copy in one tick while a trip waits for it, and
/// that the light may spread in one (R720). APPROX, our own: nobody sees the
/// land in the black or in the swirl of a portal, and he waits. At 60 frames
/// a second there are 16 ms for the tick and the frame together.
const LEAVING_LIMIT: Duration = Duration::from_millis(10);

/// The autosave period at the normal tick rate, in seconds (L5270).
pub const AUTOSAVE_SECONDS: u32 = 300;

/// The shortest autosave period, in ticks (L5270).
pub const AUTOSAVE_MIN_TICKS: u32 = 100;

/// The ticks before a save that the disk refused is tried again (R572).
/// APPROX: the spec has a failed save logged and play go on (L5273), and
/// names no time for the next try; 200 ticks are 10 seconds.
const SAVE_RETRY_TICKS: u32 = 200;

/// Light queue steps per tick, the step cap of architecture section 6.
/// The value is our own tunable (R112). Under a chunk budget a tick may do
/// more (`Session::spread_light`, R584).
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

/// The salt of the stream of the extra book of a chest under the trade
/// rebalance (own value, R573).
const CHEST_BOOK_SALT: u64 = 57_300;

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
  /// Where the Nether fortresses stand, for the spawner (R526).
  pub fortresses: FortressMap,
  /// The open world folder, its lock, the unload queue, and the thread
  /// that writes them (R585).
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
  /// Ticks until the unload queue is written again after a write that the
  /// disk refused, or 0 (R572).
  save_retry_in: u32,
  /// The save that is under way, if any (R585).
  saving: Option<SaveRun>,
  /// Whether the save that `begin_last_save` began is written, so that
  /// `close` has nothing left to save (R585).
  all_saved: bool,
  /// The block under the crosshair after the last tick.
  pub target: Option<BlockHit>,
  /// The render distance in chunks, from the settings. It only decides
  /// which chunks are drawn, and whoever draws asks `drawn_distance`, since
  /// one sees less far in the dream (R616).
  pub render_distance: u32,
  /// The simulation distance in chunks, from the settings. The chunks
  /// within it are live, and their blocks and entities tick. It is not
  /// capped by the render distance.
  pub simulation_distance: u32,
  /// The wall time that the main-thread chunk work of one tick may take
  /// once its first items are done, or `None` for no limit (lag stage 24).
  /// `None` is the default, with which every tick does all the chunk work
  /// that is ready, as a headless run needs. `Game` sets it for play. With
  /// a budget the terrain workers decorate the land that is not beside the
  /// player, and decode saved chunks (R584).
  pub chunk_budget: Option<Duration>,
  /// Whether the loading screen hides the world in this tick (R603).
  /// `Game` sets it before every tick. The clock of an End ship and that of
  /// the sleep aboard stand still behind it (the End ship design, 4.2).
  pub(crate) curtain: bool,
  /// The terrain workers.
  loader: ChunkLoader,
  /// Positions requested from the workers and not yet inserted.
  pending: PosSet<ChunkPos>,
  /// The chunks that are out of the world with the terrain workers, which
  /// decorate their regions (R584). They are neither missing nor loaded,
  /// and `recall_land` brings them home.
  lent: PosSet<ChunkPos>,
  /// The lent chunks that changed as far as a save goes, since a creature
  /// or an item came into one. They are marked when they are home (R584).
  owed_marks: Vec<ChunkPos>,
  /// The loaded chunks whose standing fluids were woken (R593).
  woken: PosSet<ChunkPos>,
  /// The loaded chunks that lie bare in the files just as they are, with
  /// their `Chunk::changes` of the moment in which that was so. A chunk with
  /// the same number and no mark needs no writing when it goes
  /// (`unload_chunk`; R618).
  kept: PosMap<ChunkPos, u64>,
  /// What the chunk steps have left to do, kept from tick to tick (R584).
  work: LandWork,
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
  /// Chests that decoration placed, by the centre chunk that holds them
  /// (Spec 3.14.4, L1372). They are filled as soon as the chunk is back in
  /// the world (`keep_decorated`), so none waits when a tick ends (R572).
  pending_chests: BTreeMap<ChunkPos, Vec<(BlockPos, ChestLoot)>>,
  /// The fixed arrows of the dispensers that generation placed, which are
  /// written with the pending chests (R359).
  pending_arrows: BTreeMap<ChunkPos, Vec<(BlockPos, ArrowFill)>>,
  /// The dimension the player is in, the only one loaded (R249).
  dimension: DimensionId,
  /// The terrain worker count, for the workers of a new dimension.
  threads: usize,
  /// The player's portal time and cooldown (Spec 1.3.4, R249).
  portal_timer: PortalTimer,
  /// A portal trip waiting for its destination chunks (R249), or a trip into
  /// the dream or home from it (R618). While it waits, `save_all` leaves the
  /// files as the trip found them (R572).
  arrival: Option<Arrival>,
  /// Dimension changes so far this session (R249).
  travels: u64,
  /// The pressure plates that were occupied or still powered at the last
  /// tick, which `tick_pressure_plates` settles again (R302).
  pressed_plates: PosSet<BlockPos>,
  /// The Tripwire strings that an entity touched at the last tick, which
  /// `tick_tripwires` settles again (R311).
  tripwire_touched: PosSet<BlockPos>,
  /// The sound handle the footsteps play through (R385). The game keeps
  /// the same handle for the whole run.
  audio: Rc<Audio>,
  /// The walked distance that the footsteps were last planned up to
  /// (R385), so each tick plans only the walk since the last one.
  footstep_mark: f64,
  /// The number of sound effects played so far (R523). Each sound takes
  /// the next number, which picks its clip.
  sound_count: u64,
  /// The doors, trapdoors and switches that moved in this tick, whether
  /// each opened or came on, and its middle, for `hear_parts` to play them
  /// together (R612).
  moved_parts: Vec<(MovingPart, bool, Vec3)>,
  /// The lid that was heard to open and not yet to shut, and the middle of
  /// its container (R612; `hear_lid`).
  lid: Option<(MovingPart, Vec3)>,
  /// The player's health when the hurt sound was last looked at (R523):
  /// a lower health at the next look plays the sound.
  heard_health: f32,
  /// The loudness of the wind of a glide, over the deck of an End ship
  /// under way, or over the clouds of the dream, from 0 to 1 (R558, R603,
  /// R616).
  wind: f32,
  /// What the awakening and the sounds of the End ships need from tick to
  /// tick (R603). Runtime only.
  ship_scene: ship_scene::ShipScene,
  /// How far his sleep is, aboard an End ship or in a bed, and his waking
  /// after a trip into the dream or home from it (R604, R618). Runtime only.
  slumber: sleep::SleepAboard,
  /// The bath and the fire of that house, or of that of the dream (R604,
  /// R616). Runtime only.
  harbour: harbour::HarbourWatch,
  /// Whether he has come into the End and has not been looked at yet for the
  /// Super Ender Pearl that everybody gets there (R693). Runtime only: a
  /// world that opens in the End is a way into it too.
  pearl_due: bool,
  /// The horn, the bell and the hint of the dream (R616). Runtime only.
  aether: aether::AetherWatch,
  /// The ship that passes far out in the dream (R617). Runtime only.
  far_ship: far_ship::FarShip,
  /// The trip into the dream or out of it that begins in the next tick
  /// (R616), or as soon as the disk has taken the world (R704). Runtime
  /// only.
  dream_trip: Option<DreamTrip>,
  /// Whether the save that asks the disk for that trip has begun (R704).
  trip_asked: bool,
  /// What the changes of dimension have under way: a trip that waits, and
  /// the threads that work for them (R720). Runtime only.
  leaving: leaving::LeaveWatch,
  /// The End ships in range, and what lies between their docks and the land
  /// (R605). It follows from the level and from the place of the player.
  fleet: Fleet,
  /// The wing gates that stand in range, with how far each is on its way
  /// (R632). Runtime only: a gate that is not here rests as its blocks say.
  gates: gates::Gates,
  /// The timers and counters of the tick, for the lag log (stage 10a).
  perf: PerfCounters,
  /// The gates before the challenge rooms near the player, and what they
  /// know of the last fight (R697). Runtime only, as the wing gates.
  tallies: tallies::TallyWatch,
  /// Which stronghold or sanctuary the player is in (R532).
  stronghold: StrongholdWatch,
  /// The changes of the stronghold record that the last drain took, for
  /// the later steps of the same tick to react to (R532).
  record_changes: Vec<RecordChange>,
  /// The fight that is running, if any (R534). Runtime only: a reload in
  /// the middle of a fight is a loss on load.
  fight: Option<Fight>,
  /// The cells of the stronghold near the player, and when their blocks
  /// are next made to agree with the record (R534).
  sync: StrongholdSync,
  /// The sinking of a shrine that is under way (R538). A save keeps its
  /// start in the stronghold record, and a load takes it up again (R549).
  reveal_run: Option<RevealRun>,
  /// The yaw that a trip or a respawn turned the player to, and the
  /// pitch if it set one, until the game takes them into its look (R538,
  /// R572). Runtime only.
  pub(crate) facing: Option<(f32, Option<f32>)>,
  /// The pop of a totem that is running, and the animations whose turns
  /// come next (R580). Runtime only: a pop ends with the session.
  totem: TotemStage,
  /// The book that is open and the lectern it lies on, or `None` for one in
  /// the hand (the End ship design, 7.6; R601). The game shows its pages
  /// while it is here. Runtime only.
  pub(crate) reading: Option<(BookId, Option<BlockPos>)>,
  /// The keystones whose ritual ran at the last tick, so that one that is
  /// gone since then is heard (R610). Runtime only.
  rituals: Vec<BlockPos>,
  /// The maps of the land round each point where he can wake, while he is in
  /// the dream (docs/aether_design.md, 10; R619). Runtime only.
  lands: Option<LandMaps>,
  /// Whether these maps are still to be read, since the land that he has
  /// left is on its way to the disk (R704).
  lands_due: bool,
  /// Whether he chooses in the bath of the dream where he wakes, from the
  /// full white on until he has picked a place, dreams on, or is taken away
  /// (R620). The game shows its screen while `is_choosing` says so. Runtime
  /// only.
  choosing: bool,
  /// What the story of the dragon needs from tick to tick beside its record
  /// in the level (R640). This and the eight that follow are runtime only,
  /// and each belongs to the module of its name.
  story: story::StoryWatch,
  /// The stones of the stage that are still to go or to come (R640).
  stones: stones::StoneWatch,
  /// His fall off the stage, and the net under it (R640).
  skyfall: skyfall::FallWatch,
  /// The town at the harbour (R640).
  town: town::TownWatch,
  /// The fight with the dragon (R640).
  dragon: dragon::DragonWatch,
  /// The pose in which a command shows her (R640).
  posing: posing::PoseTrial,
  /// The bars at the top of the picture (R640).
  bars: bars::BarWatch,
  /// The bars, the mood and the bursts that a command shows (R640).
  trial: trial::LightTrial,
  /// What the story sounds and shines with (R640).
  score: score::ScoreWatch,
  /// The voices of the rain and the thunder on its way (R710). Runtime only.
  weather_voices: weather_voices::WeatherVoices,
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
  /// queued as chat lines for the first tick. The footsteps of the
  /// session play through `audio` (R385).
  ///
  /// The dimension comes from both, since a world that was left in the
  /// middle of a dream opens in the dream (`opening_dimension`; R618).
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
    mut level: LevelData,
    c: &'static Content,
    threads: usize,
    audio: Rc<Audio>,
  ) -> Result<Session, GameError> {
    if threads == 0 {
      return Err(GameError::InvalidOptions(
        "gen_threads must be at least 1".to_owned(),
      ));
    }
    let mut chat = Vec::new();
    let mut player = match save.load_player().map_err(GameError::Save)? {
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
    // R618: he may dream where the level names the land, and the other way
    // round. From here on both say the same.
    let dimension = homes::opening_dimension(&level, &player);
    let dreams = dimension == DimensionId::Aether;
    let lands = dreams && homes::open_in_dream(&mut level, &mut player);
    let seed = level.seed as u64;
    let world_rng = Rng::new(mix64(seed ^ level.game_time ^ WORLD_RNG_SALT));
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
    // R710: the seed, the time and the rules are those of the save by now.
    world.settle_weather();
    let footstep_mark = player.walked;
    let heard_health = player.health;
    let generator = Arc::new(Generator::for_world(
      level.world_type,
      dimension,
      level.seed,
      c,
    ));
    let loader = ChunkLoader::new(Arc::clone(&generator), threads);
    let fortresses = FortressMap::new(Arc::clone(&generator));
    let session_rng =
      Rng::new(mix64(seed ^ level.game_time ^ SESSION_RNG_SALT));
    // R549: a sinking that the save was made in the middle of goes on.
    // APPROX: its sound is not played again; half a sinking with the
    // whole sound from its beginning would be wrong too.
    let reveal_run = level.strongholds.sinking().map(RevealRun::resumed);
    // R605: before the first tick asks for land, which goes by where the
    // player is seen.
    let fleet = Fleet::opened(&generator, dimension, &level.end);
    // R618: a world that was left on the way into the dream opens in the
    // black, and he lands in the bed.
    let slumber = if lands {
      sleep::SleepAboard::in_the_black()
    } else {
      sleep::SleepAboard::new()
    };
    // The game keeps one handle for its whole run, and the last world may
    // have been left while the player fell asleep (R603, R618).
    audio.set_share(slumber.loudness());
    let mut session = Session {
      world,
      player,
      entities: EntityStore::new(c),
      block_entities: BlockEntities::new(),
      spawner: NaturalSpawner::new(),
      generator,
      fortresses,
      save,
      level,
      rng: session_rng,
      enchant_seed: mix64(seed ^ ENCHANT_SEED_SALT),
      paused: false,
      autosave_in: autosave_interval(),
      save_retry_in: 0,
      saving: None,
      all_saved: false,
      target: None,
      render_distance: DEFAULT_RENDER_DISTANCE,
      simulation_distance: SIMULATION_DISTANCE,
      chunk_budget: None,
      curtain: false,
      loader,
      pending: PosSet::default(),
      lent: PosSet::default(),
      owed_marks: Vec::new(),
      woken: PosSet::default(),
      kept: PosMap::default(),
      work: LandWork::default(),
      pending_respawn: false,
      unloaded: Vec::new(),
      chat,
      stats: TickStats::new(),
      slept_tally: 0,
      pending_chests: BTreeMap::new(),
      pending_arrows: BTreeMap::new(),
      dimension,
      threads,
      portal_timer: PortalTimer::default(),
      // R618: he waits at the bedside until the house is there.
      arrival: lands.then(Arrival::into_the_dream),
      travels: 0,
      pressed_plates: PosSet::default(),
      tripwire_touched: PosSet::default(),
      audio,
      footstep_mark,
      sound_count: 0,
      moved_parts: Vec::new(),
      lid: None,
      heard_health,
      wind: 0.0,
      ship_scene: ship_scene::ShipScene::default(),
      slumber,
      harbour: harbour::HarbourWatch::default(),
      pearl_due: dimension == DimensionId::End,
      aether: aether::AetherWatch::default(),
      far_ship: far_ship::FarShip::default(),
      dream_trip: None,
      trip_asked: false,
      leaving: leaving::LeaveWatch::default(),
      fleet,
      gates: Vec::new(),
      perf: PerfCounters::new(),
      tallies: tallies::TallyWatch::default(),
      stronghold: StrongholdWatch::new(),
      record_changes: Vec::new(),
      fight: None,
      sync: StrongholdSync::new(),
      reveal_run,
      facing: None,
      totem: TotemStage::default(),
      reading: None,
      rituals: Vec::new(),
      lands: None,
      lands_due: false,
      choosing: false,
      story: story::StoryWatch::default(),
      stones: stones::StoneWatch::default(),
      skyfall: skyfall::FallWatch::default(),
      town: town::TownWatch::default(),
      dragon: dragon::DragonWatch::default(),
      posing: posing::PoseTrial::default(),
      bars: bars::BarWatch::default(),
      trial: trial::LightTrial::default(),
      score: score::ScoreWatch::default(),
      weather_voices: weather_voices::WeatherVoices::default(),
    };
    // R616: a world that was left in the dream opens there. Its wards stand
    // before the first tick asks for land.
    session.guard_aether();
    // R618: he may have been left in his bed, and sleeps on.
    session.doze();
    // R619: when all that the maps ask for is there.
    session.read_lands();
    // R640: last, since it may set him down elsewhere in the End.
    session.open_story()?;
    Ok(session)
  }

  /// Runs one tick (architecture section 5) and returns the chat lines
  /// it produced. The `Input` phase of the lag log reads zero here, since
  /// the caller built the input (stage 10a).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a chunk read fails, or a save fails at a
  /// change of dimension or for another reason than the disk (R572).
  ///
  /// # Panics
  ///
  /// When a world invariant breaks, or a terrain worker has stopped.
  pub fn tick(
    &mut self,
    input: &PlayerInput,
  ) -> Result<Vec<String>, GameError> {
    self.tick_with_input_time(input, Duration::ZERO)
  }

  /// Runs one tick like `tick`, and records `input_time`, the time the
  /// caller spent building `input`, as the `Input` phase (stage 10a).
  ///
  /// `tick` passes zero, since it is given the input already built.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a chunk read fails, or a save fails at a
  /// change of dimension or for another reason than the disk (R572).
  ///
  /// # Panics
  ///
  /// When a world invariant breaks, or a terrain worker has stopped.
  pub(crate) fn tick_with_input_time(
    &mut self,
    input: &PlayerInput,
    input_time: Duration,
  ) -> Result<Vec<String>, GameError> {
    let started = Instant::now();
    self.perf.begin_tick();
    self.perf.record(Phase::Input, input_time);
    let mark = Instant::now();
    self.update_chunks()?;
    // R720: a respawn or a landing in it may change the dimension, which has
    // a phase of its own.
    let travel = self.perf.in_tick(Phase::Travel);
    let loading = mark.elapsed().saturating_sub(travel);
    self.perf.record(Phase::ChunkLoad, loading);
    self.poll_lands();
    self.tick_stronghold();
    self.tick_reveal();
    self.tick_end_exit();
    // R604: before the player moves, so that land saved by an older version
    // has its part of the house before he can stand in it. R627: and its
    // part of the tall tower.
    self.tick_harbour();
    self.raise_old_towers();
    self.tick_aether();
    self.tick_far_ship();
    self.tick_homes();
    self.tick_ship();
    // R640: the harbour, then the story of the dragon with all its clocks,
    // then the stones, which follow it.
    self.tick_town();
    self.tick_story();
    self.tick_stones();
    // R693: before he moves, so that it is there for his first throw.
    self.give_super_pearl();
    self.tick_stronghold_blocks();
    // R697: after the pass, which sets the gates, and before anybody moves.
    self.tick_tallies();
    self.world.tick_clock();
    self.night_skip();
    self.world.tick_weather();
    self.tick_weather_voices();
    let ticking = self.ticking_chunks();
    self.wake_still_fluids(&ticking);
    // R605: one aboard an End ship is in two places, by the blocks round
    // him and by the land that he sees.
    let mut players = vec![self.player.body.pos];
    if self.in_docks() {
      players.push(self.place());
    }
    // R364: a comparator behind a container is queued each tick, so a
    // change to the container reaches it within 2 ticks (APPROX). The tick
    // then reads every container through the view of the block entities.
    // R584: a comparator acts in the ticking chunks only, and its container
    // lies at most one chunk beyond them, so the others are not looked at.
    // A comparator out there was queued once and stayed queued.
    let mut container_cells = self.block_entities.positions();
    let centre = self.land_chunk();
    let reach = self.simulation_distance() + 1;
    let docks: Vec<ChunkRect> =
      self.ticking_docks().map(|rect| rect.grown(1)).collect();
    container_cells.retain(|p| {
      let chunk = p.chunk();
      chunk.chebyshev(centre) <= reach
        || docks.iter().any(|rect| rect.contains(chunk))
    });
    self.world.queue_container_readers(&container_cells);
    let content = self.world.content();
    let readings = ContainerReadings::new(&self.block_entities, content);
    let mark = Instant::now();
    self.world.tick_blocks_with(&ticking, &players, &readings);
    self.perf.record(Phase::BlockTicks, mark.elapsed());
    let spawnable = self.spawnable_chunks();
    let mark = Instant::now();
    let fortresses = &self.fortresses;
    let in_fortress = |w: &World, at: BlockPos| fortresses.is_place(w, at);
    let spawned = self.spawner.tick_with_fortress(
      &mut self.entities,
      &self.world,
      &self.player,
      &spawnable,
      &in_fortress,
      &mut self.rng,
    );
    self.perf.record(Phase::Spawner, mark.elapsed());
    self.perf.add(Counter::MobsSpawned, u64::from(spawned));
    let mark = Instant::now();
    self.tick_furnaces(&ticking);
    self.tick_brewing_stands(&ticking);
    self.tick_looms(&ticking);
    self.tick_pedestals(&ticking);
    self.tick_containers();
    self.tick_hoppers(&ticking);
    self.tick_spawners(&ticking);
    self.perf.record(Phase::BlockEntities, mark.elapsed());
    // The player waits, frozen, while a portal trip's chunks load (R249) or
    // a trip into the dream or home begins (R618), in the docks of the End
    // ships until his deck is written (R600), and in the house at the
    // harbour until that is (R604). So he does in the bath while he chooses
    // where he wakes: the screen has his keys, and the pool would carry him
    // over its side (R620). One who falls off the stage of the dragon hangs
    // in the air while the land under him is not there yet (R640).
    let waits = self.trip_holds_him()
      || self.awaits_deck()
      || self.awaits_house()
      || self.is_choosing()
      || self.hangs();
    let events = if waits {
      // The view stands still too, also when he came here in flight.
      self.player.body.prev_pos = self.player.body.pos;
      Vec::new()
    } else {
      // R640: the fall from the stage is led, and nobody dies of its edge.
      // R702: and so is the flight of one whom a tower has thrown off.
      self.guide_fall();
      self.lead_throw();
      self.catch_in_the_void();
      let mark = Instant::now();
      let events = self.tick_player(input, &ticking);
      self.perf.record(Phase::PlayerTick, mark.elapsed());
      events
    };
    for event in events {
      self.route_player_event(event, &ticking);
    }
    // R612: a use may have opened a container, and the events above may
    // have refused its screen.
    self.hear_lid();
    let mark = Instant::now();
    let entity_events = self.tick_entities(&ticking);
    // R568: the screen of a boat's chest follows its boat.
    self.sync_boat_chest();
    self.perf.record(Phase::EntityTick, mark.elapsed());
    let mark = Instant::now();
    let explosions = self.route_entity_events(entity_events);
    for explosion in explosions {
      self.explode(explosion, &ticking);
    }
    self.perf.record(Phase::EntityRoute, mark.elapsed());
    // R640: he has moved, then his arrows, and now the dragon moves. So all
    // three have a place at the beginning of the tick and one at its end.
    self.tick_dragon(input);
    self.tick_fights();
    let mark = Instant::now();
    self.tick_pressure_plates();
    self.tick_tripwires();
    self.perf.record(Phase::Redstone, mark.elapsed());
    for event in self.world.drain_events() {
      self.route_world_event(event, &ticking);
    }
    self.hear_parts();
    // R605: after all that moves a body, and in the tick in which the ship
    // has moved.
    self.cross_airs();
    // R576: a trading screen ends with its villager, also when lightning,
    // which is one of these events, has changed it.
    self.watch_trade();
    // R601: a book closes with its lectern, and with a death.
    self.watch_book();
    // R640: what the story sounds and shines with in this tick, and its
    // bars.
    self.tick_score();
    self.tick_bars();
    // R608: after everything in the tick that may have hurt a creature.
    self.play_cries();
    // R580: after everything in the tick that may have hurt the player.
    self.tick_totem();
    // R604: and after his step, since he may have left the ship with it.
    self.tick_sleep(input);
    self.spread_light();
    self.tick_bath()?;
    // R616: the bath and the commands only ask for it.
    self.tick_dream_trip()?;
    self.tick_departure()?;
    self.tick_portal()?;
    let mark = Instant::now();
    self.save_schedule()?;
    self.perf.record(Phase::Save, mark.elapsed());
    let elapsed = started.elapsed();
    self.stats.record(elapsed.as_secs_f64() * 1000.0);
    self.perf.end_tick(input_time + elapsed);
    Ok(std::mem::take(&mut self.chat))
  }

  /// Writes the changed chunks, every queued one, the level record, and
  /// the player, and waits until they are written (R585). `begin_save`
  /// does the same without waiting.
  ///
  /// A save that is under way is finished first, and an error of it is
  /// dealt with as one of an autosave: what it did not write is written
  /// now.
  ///
  /// It writes nothing while a portal trip waits for its destination
  /// (R572). The files then hold the world as `switch_dimension` saved it
  /// at the start of the trip, with the player in the portal, so a world
  /// that opens again makes the trip again. The trip itself is not saved:
  /// a player saved at its target would have no portal and no platform.
  /// Has the disk refused that save, `WorldSave::close` writes it, with the
  /// level and the player that belong to it (R704).
  ///
  /// The land that is with the terrain workers comes home first, so the
  /// save holds it (R584).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a write fails.
  ///
  /// # Panics
  ///
  /// When the save thread panicked, with its message.
  pub fn save_all(&mut self) -> Result<(), GameError> {
    self.finish_saving()?;
    if self.arrival.is_some() {
      return Ok(());
    }
    self.recall_land();
    self.begin_save();
    self.drive_saving().map_err(GameError::Save)
  }

  /// Respawns the player (Spec 9.9.3).
  ///
  /// The respawn waits until the chunks it reads are loaded: a far
  /// teleport can leave the spawn and the bed unloaded (R166). The death
  /// screen stays open meanwhile, because the player is still dead.
  pub fn respawn(&mut self) {
    self.pending_respawn = true;
    // A player who died in another dimension than his respawn point's
    // wakes there: the next tick changes dimension first (R249, R539).
    if self.dimension == self.wake_dimension() {
      self.finish_respawn();
    }
  }

  /// The dimension in which the dead player wakes: that of his respawn
  /// point, and the End for one who died on the stage of the dragon while
  /// she lives (docs/dragon_design.md, 11.3; R640).
  fn wake_dimension(&self) -> DimensionId {
    if self.wakes_on_stage() {
      DimensionId::End
    } else {
      self.player.respawn_dimension()
    }
  }

  /// Respawns the player if the chunks it reads are all `Full`.
  ///
  /// A missing respawn point is announced in chat. The respawn happens
  /// in the dimension of the point (R539); a respawn anchor that cannot
  /// be used is dropped first, which sends the respawn to the Overworld
  /// on the next tick (`drop_unusable_anchor`). Who died on the stage of
  /// the dragon wakes there, and his point is not read (`wake_on_stage`;
  /// R640).
  fn finish_respawn(&mut self) {
    if !self.pending_respawn {
      return;
    }
    if self.dimension != self.wake_dimension() {
      return;
    }
    let ready = self
      .respawn_chunks(RESPAWN_READY_RING)
      .iter()
      .all(|p| self.is_full(*p));
    if ready && self.wakes_on_stage() {
      self.pending_respawn = false;
      self.wake_on_stage();
      return;
    }
    if !ready || self.drop_unusable_anchor() {
      return;
    }
    self.pending_respawn = false;
    let outcome = self.player.respawn(&mut self.world);
    // R572: the game owns the look, so it takes the one of the respawn,
    // which its own would replace: the yaw of the bed, the anchor or the
    // world spawn, and a level pitch.
    let (yaw, pitch) = (self.player.body.yaw, self.player.body.pitch);
    self.facing = Some((yaw, Some(pitch)));
    if outcome.bed_missing {
      self.chat.push(NO_HOME_BED_MESSAGE.to_owned());
    }
    // R535 (design 10.2): a respawn at a bed of a stronghold makes a fresh
    // kit due at every provision chest of it. R539 (design 13.5): so does
    // a respawn at an anchor of a sanctuary.
    if outcome.used_bed || outcome.used_anchor {
      if let Some(point) = self.player.respawn {
        self.renew_kits_at_bed(point.pos);
      }
    }
  }

  /// The chunks a respawn reads, `reach` chunks out from the world spawn
  /// and from the respawn point when one is set. Within one chunk of the
  /// spawn lie the spawn columns of the respawn radius, and the point's
  /// neighbours (R166). Only the Overworld holds the world spawn, and a
  /// point is read in its own dimension (R539).
  fn respawn_chunks(&self, reach: i32) -> Vec<ChunkPos> {
    let mut out = Vec::new();
    for c in self.respawn_centres() {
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

  /// The chunks of the world spawn and of the respawn point, as far as
  /// each lies in this dimension (`respawn_chunks`), and that of the arrival
  /// on the stage of the dragon for one who wakes there (R640).
  fn respawn_centres(&self) -> Vec<ChunkPos> {
    let mut centres = Vec::new();
    if self.dimension == DimensionId::Overworld {
      centres.push(self.world.spawn.chunk());
    }
    if let Some(point) = self.player.respawn {
      if point.dimension == self.dimension {
        centres.push(point.pos.chunk());
      }
    }
    if self.wakes_on_stage() {
      let (_, arrival) = self.end_landing();
      centres.push(arrival.chunk());
    }
    centres
  }

  /// Saves the world, every loaded chunk of it, and releases the session
  /// lock (L5274). A world that `begin_last_save` has saved already is not
  /// saved again (R585).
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
    // R580: the sounds outlive the session, whose sound handle is that of
    // the whole run. R603, R608: so does every other one.
    session.end_totem();
    session.audio.end_clips();
    if !session.all_saved {
      session.settle_for_good();
      session.save_all()?;
    }
    session.end_sweeping();
    let Session { save, loader, .. } = session;
    loader.shutdown();
    save.close().map_err(GameError::Save)
  }

  /// The chunk positions unloaded since the last call, in unload order.
  pub fn take_unloaded(&mut self) -> Vec<ChunkPos> {
    std::mem::take(&mut self.unloaded)
  }

  /// Whether the chunk under the player is fully generated and no portal
  /// trip is waiting, so the loading screen can close. Aboard an End ship
  /// the chunk of the land that he is seen in must be there too (R605).
  pub fn spawn_ready(&self) -> bool {
    self.arrival.is_none()
      && self.is_full(self.player_chunk())
      && self.is_full(self.land_chunk())
  }

  /// The tick timing of this session.
  pub fn stats(&self) -> &TickStats {
    &self.stats
  }

  /// The tick timing of this session, for the frame loop to note lag.
  pub fn stats_mut(&mut self) -> &mut TickStats {
    &mut self.stats
  }

  /// The timers and counters of the tick, for the lag log (stage 10a).
  pub(crate) fn perf(&self) -> &PerfCounters {
    &self.perf
  }

  /// The span of the tick timers and counters since the last call, which
  /// starts the next span (stage 10a).
  pub(crate) fn take_perf_interval(&mut self) -> Interval {
    self.perf.take_interval()
  }

  /// The sizes of the open world, read for a lag log summary (stage 10a).
  ///
  /// This is called when a summary is written, never on a tick.
  pub(crate) fn count_snapshot(&self) -> Counts {
    let loaded = self.world.chunk_positions();
    let full = loaded.iter().copied().filter(|p| self.is_full(*p)).count();
    let mut mobs = 0;
    let mut items = 0;
    let mut arrows = 0;
    for id in self.entities.ids() {
      let Some(entity) = self.entities.get(id) else {
        continue;
      };
      match &entity.kind {
        EntityKind::Mob(_) => mobs += 1,
        EntityKind::Item(_) => items += 1,
        EntityKind::Arrow(_) => arrows += 1,
        _ => {}
      }
    }
    let hostile = self.entities.count(SpawnCategory::Monster);
    Counts {
      // R584: a chunk that is being decorated is in memory too.
      loaded: loaded.len() + self.lent.len(),
      full,
      ticking: self.ticking_chunks().len(),
      live: self.live_chunks().len(),
      entities: self.entities.len(),
      mobs,
      hostile: usize::try_from(hostile).expect("a u32 fits a usize"),
      items,
      arrows,
      dirty: self.dirty_chunks().len(),
    }
  }

  /// The chunk radius the simulation runs in (L5969): the chunks within
  /// it are live, and the others do not tick. In the dream it is held as
  /// the drawn distance is (`held_near`; R616).
  fn simulation_distance(&self) -> i32 {
    live_radius(self.held_near(self.simulation_distance))
  }

  /// The chunk radius that is requested and loaded: every live chunk and
  /// every drawn chunk, plus the margin. A loaded chunk stays loaded up to
  /// `UNLOAD_SLACK` chunks beyond it (lag stage 24). In the dream both
  /// distances are held, since the larger of them counts here (R616).
  fn load_radius(&self) -> i32 {
    let live = self.held_near(self.simulation_distance);
    load_radius_for(self.drawn_distance(), live)
  }

  /// The chunk the player stands in. Aboard an End ship it is one of the
  /// docks; the land goes by `land_chunk` (R605).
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

  /// The loaded chunks of the land within `limit` of the player, full or
  /// not, sorted as `World::chunk_positions` sorts them.
  ///
  /// A chunk that a worker decorates counts as loaded (R584): it comes back
  /// in a tick or two, and `live_chunks` without it would have the hostile
  /// creatures in it removed.
  ///
  /// It asks for the chunks of the square. A tick wants three such lists,
  /// and to sort all loaded chunks for each cost 1 ms at a render distance
  /// of 32 (R584).
  fn within(&self, limit: i32) -> Vec<ChunkPos> {
    square(self.land_chunk(), limit)
      .filter(|p| self.is_loaded(*p))
      .collect()
  }

  /// Whether the chunk at `pos` is in the world, or comes back to it from a
  /// worker that decorates it (R584).
  fn is_loaded(&self, pos: ChunkPos) -> bool {
    self.world.chunk(pos).is_some() || self.lent.contains(&pos)
  }

  /// The loaded `Full` chunks of the land within `limit` of the player,
  /// sorted.
  fn full_within(&self, limit: i32) -> Vec<ChunkPos> {
    square(self.land_chunk(), limit)
      .filter(|p| self.is_full(*p))
      .collect()
  }

  /// The chunks whose blocks tick this tick (L5969, step 6): those of the
  /// land within simulation distance, and the docks of the End ships in
  /// range, which lie behind them in the order too (R605).
  fn ticking_chunks(&self) -> Vec<ChunkPos> {
    let mut ticking = self.full_within(self.simulation_distance());
    self.add_docks(&mut ticking, |pos| self.is_full(pos));
    ticking
  }

  /// The chunks within simulation distance, full or not. Read at the same
  /// moment, it holds every chunk of `ticking_chunks`. A hostile mob
  /// outside it is removed (owner, 2026-12-03; L5969).
  fn live_chunks(&self) -> Vec<ChunkPos> {
    let mut live = self.within(self.simulation_distance());
    self.add_docks(&mut live, |pos| self.is_loaded(pos));
    live
  }

  /// The chunks that natural spawning covers (L3323, step 7). No creature
  /// appears aboard an End ship, nor in the land that somebody aboard sees
  /// (the owner's point 4; R605), and none in the dream (R616).
  fn spawnable_chunks(&self) -> Vec<ChunkPos> {
    if self.in_docks() || self.world.dimension.dream {
      return Vec::new();
    }
    let live = self.simulation_distance();
    let limit = MOB_SPAWN_CHUNK_RADIUS.min(live);
    self.full_within(limit)
  }

  /// The chunks that have changed since they were last saved. Those of the
  /// yard are never among them, since they are never saved (R640).
  fn dirty_chunks(&self) -> Vec<ChunkPos> {
    self
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| self.world.chunk(*p).is_some_and(|c| c.dirty))
      .filter(|p| !self.is_in_yard(*p))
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
    self.level.last_played_ms = now_ms();
    // R549: the sinking under way rides with the record. APPROX: it is
    // written here, when the level is saved, and not at each start and
    // end of a sinking; while the game runs `reveal_run` is the truth.
    let kept = self.reveal_run.as_ref().map(RevealRun::kept);
    self.level.strongholds.set_sinking(kept);
  }

  /// Step 2: takes finished terrain, decorates and finishes chunks, loads
  /// or requests what is missing, and unloads what is too far.
  ///
  /// The steps share one `ChunkBudget` for the tick (lag stage 24). Each
  /// of the five is timed as a phase inside `ChunkLoad`. What a step has
  /// not reached waits on its list for the next tick, and a step whose
  /// list is empty costs nothing (`LandWork`; R584).
  ///
  /// Decorating is what this thread does for it: taking in the regions of
  /// the workers, decorating the few chunks that are done here, and
  /// lending the others (R584). The lending comes after the finishing,
  /// since a chunk that is ready to finish needs its neighbours, and a
  /// region next to it would take some of them away.
  fn update_chunks(&mut self) -> Result<(), GameError> {
    // R539: a dead player wakes in the dimension of his respawn point,
    // and in the Overworld when he has none.
    let wake = self.wake_dimension();
    let elsewhere = self.pending_respawn && self.dimension != wake;
    if elsewhere && self.may_leave_for(wake)? {
      self.switch_dimension(wake)?;
    }
    // R720: nobody will see the land that would come now, each chunk of it
    // would have to be written, and its light waited for.
    if self.is_leaving() {
      if self.goes_on() {
        self.finish_arrival()?;
      }
      return Ok(());
    }
    let centre = self.land_chunk();
    let reach = self.load_radius();
    let mut budget = self.tick_budget();
    let mark = Instant::now();
    self.take_finished(centre, reach, &mut budget)?;
    self.perf.record(Phase::ChunkPoll, mark.elapsed());
    let mark = Instant::now();
    self.take_decorated(centre);
    self.decorate_ready(centre, &mut budget);
    let decorating = mark.elapsed();
    let mark = Instant::now();
    self.finish_ready(centre, &mut budget);
    self.perf.record(Phase::ChunkFinish, mark.elapsed());
    let mark = Instant::now();
    self.lend_ready(centre, &mut budget);
    self
      .perf
      .record(Phase::ChunkDecorate, decorating + mark.elapsed());
    let mark = Instant::now();
    self.fill_missing(centre, reach, &mut budget)?;
    self.perf.record(Phase::ChunkRead, mark.elapsed());
    self.finish_respawn();
    self.finish_arrival()?;
    let mark = Instant::now();
    // R584: asked again, since a respawn may have set the player down far
    // from `centre`. The land that he waited for was unloaded in the same
    // tick, and read again in the next.
    self.unload_far(self.land_chunk(), reach, &mut budget);
    self.perf.record(Phase::ChunkUnload, mark.elapsed());
    Ok(())
  }

  /// The budget of this tick's chunk work (lag stage 24): `tick_limit`,
  /// counted from now.
  fn tick_budget(&self) -> ChunkBudget {
    match self.tick_limit() {
      Some(limit) => ChunkBudget::timed(limit),
      None => ChunkBudget::unlimited(),
    }
  }

  /// The time that the chunk work of this tick may take: `chunk_budget`, or
  /// `CATCH_UP_LIMIT` when that is more and the tick is catching up.
  /// `None`, no limit, when no budget is set.
  fn tick_limit(&self) -> Option<Duration> {
    let limit = self.chunk_budget?;
    if self.catching_up() {
      Some(limit.max(CATCH_UP_LIMIT))
    } else {
      Some(limit)
    }
  }

  /// Whether the player waits for the chunk work of this tick (lag stage
  /// 24): a respawn or a portal trip waits for its chunks, or a chunk
  /// within `CATCH_UP_RING` of the player is not loaded or not `Full`. A
  /// new world, a respawn, a portal trip, and a player who outruns the
  /// budget all get the ground near them sooner so. Aboard an End ship he
  /// waits for the docks round him and for the land that he is seen in
  /// (R605).
  fn catching_up(&self) -> bool {
    let (own, land) = (self.player_chunk(), self.land_chunk());
    self.pending_respawn
      || self.arrival.is_some()
      || !self.ring_full(own, CATCH_UP_RING)
      || (land != own && !self.ring_full(land, CATCH_UP_RING))
  }

  /// Inserts a chunk read from the save with its ticks, block entities,
  /// and entities. Entities that do not decode are left out and reported
  /// (`skip_entities`, R572).
  ///
  /// One of the End may have been saved when the End was 256 layers high. It
  /// gets the layers that it lacks, and the stones of the stage in it are
  /// brought into agreement with the story before anybody sees them
  /// (docs/dragon_design.md, 4.3 and 14.7; R640).
  fn adopt(&mut self, mut loaded: LoadedChunk) -> Result<(), GameError> {
    let heights = self.world.dimension.heights;
    loaded.chunk = loaded.chunk.grown_to(heights);
    let changed = self.agree_loaded(&mut loaded);
    let LoadedChunk {
      chunk,
      block_entities,
      ticks,
      entity_blob,
      unknown,
    } = loaded;
    let chunk_pos = chunk.pos;
    // R618: one out of the unload queue is marked as changed, since no file
    // has it. One with unknown names is written without them, as before.
    let as_saved = !chunk.dirty
      && unknown.is_empty()
      && self.is_bare(&block_entities, &ticks, &entity_blob);
    if as_saved {
      self.kept.insert(chunk_pos, chunk.changes());
    } else {
      self.kept.remove(&chunk_pos);
    }
    if changed {
      self.world.insert_relit(chunk);
    } else {
      self.world.insert_chunk(chunk);
    }
    self.perf.add(Counter::ChunksLoaded, 1);
    self.world.restore_scheduled(ticks);
    for (at, entity) in block_entities {
      if matches!(entity, BlockEntity::Chest(_)) {
        self.work.chests.push(at);
      }
      self.block_entities.insert(at, entity);
    }
    // R536, R668: the lore signs of a stronghold that have no text yet get
    // it now; those that have one are left as they are. R627: and a chunk
    // with the tower of before is raised, as soon as the chunks round it
    // are here.
    self.place_lore(chunk_pos);
    self.note_old_tower(chunk_pos);
    self.seed_ring_spawners(chunk_pos);
    self.seed_room_spawners(chunk_pos);
    let mut ctx = haiku_content::DecodeContext::new(self.world.content());
    if let Err(source) = self.entities.load_chunk(&entity_blob, &mut ctx) {
      self.skip_entities(chunk_pos, &entity_blob, &source.to_string())?;
    }
    let names = unknown
      .iter()
      .chain(ctx.unknown_blocks.iter())
      .chain(ctx.unknown_items.iter());
    for name in names {
      self.chat.push(format!("Skipped unknown name {name}"));
    }
    self.settle_land(chunk_pos);
    Ok(())
  }

  /// Whether `pos` is `Terrain` and its 3 by 3 neighbourhood is loaded,
  /// so that it can be decorated.
  fn ready_to_decorate(&self, pos: ChunkPos) -> bool {
    let terrain = self
      .world
      .chunk(pos)
      .is_some_and(|c| c.status == ChunkStatus::Terrain);
    if !terrain {
      return false;
    }
    for dz in -NEIGHBOUR_RADIUS..=NEIGHBOUR_RADIUS {
      for dx in -NEIGHBOUR_RADIUS..=NEIGHBOUR_RADIUS {
        let neighbour = ChunkPos::new(pos.x + dx, pos.z + dz);
        if self.world.chunk(neighbour).is_none() {
          return false;
        }
      }
    }
    true
  }

  /// Keeps the chests and the arrow fills that decorating `region` left
  /// pending, under the centre chunk that holds them, until
  /// `fill_pending_chests` fills them (R359).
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

  /// Marks ready chunks `Full` and populates them with animals, as far
  /// as `budget` allows. In the dream there are none, whatever its biome
  /// has elsewhere (R616).
  ///
  /// With a limit they go in the order of `land_order` around `centre`,
  /// and the rest waits for the next tick (lag stage 24, R584). With no
  /// limit every one is finished, in the order of
  /// `World::chunk_positions`.
  fn finish_ready(&mut self, centre: ChunkPos, budget: &mut ChunkBudget) {
    self.note_moves();
    if self.work.bare.is_empty() {
      return;
    }
    let listed = self.work.bare.iter().copied();
    let listed = if budget.is_limited() {
      self.land_order(centre).sorted(listed)
    } else {
      let mut all: Vec<ChunkPos> = listed.collect();
      all.sort_unstable_by_key(|p| (p.x, p.z));
      all
    };
    budget.begin_step();
    for pos in listed {
      if !self.ready_to_finish(pos) {
        self.work.bare.remove(&pos);
        continue;
      }
      if !budget.allows() {
        break;
      }
      self.work.bare.remove(&pos);
      // R572: decoration has filled its own chests by now. This fills
      // what was put in the lists by hand.
      self.fill_pending_chests(pos);
      // R536, R668: the lore signs, which the generator has hung, get their
      // text.
      self.place_lore(pos);
      self.seed_ring_spawners(pos);
      // R578: after the chests of the chunk have their loot.
      self.seed_room_spawners(pos);
      // R640: every chunk that was not `Full` in the files comes by here.
      self.agree_new(pos);
      self.world.finish_chunk(pos);
      self.settle_land(pos);
      if !self.world.dimension.dream {
        self.spawner.populate_chunk(
          &mut self.entities,
          &self.world,
          pos,
          &mut self.rng,
        );
      }
      self.perf.add(Counter::ChunksFinished, 1);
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
    let c = self.world.content();
    for (at, loot) in self.pending_chests.remove(&pos).unwrap_or_default() {
      self.fill_at(at, loot);
    }
    for (at, fill) in self.pending_arrows.remove(&pos).unwrap_or_default() {
      self.block_entities.insert(at, arrow_dispenser(fill, c));
    }
  }

  /// Fills the container at `at` with `loot`. A lectern of a great End ship
  /// gets its book.
  ///
  /// # Panics
  ///
  /// When `at` is not loaded, when it has a block entity already, and as
  /// `filled_entity`.
  fn fill_at(&mut self, at: BlockPos, loot: ChestLoot) {
    let c = self.world.content();
    let state = self
      .world
      .block(at)
      .expect("a container to fill lies in a loaded chunk");
    let kind = c.blocks.kind_of(state);
    let seed = self.world.seed;
    let rebalance = self.world.rules.trade_rebalance;
    let entity = filled_entity(loot, seed, at, kind, c, rebalance);
    self.block_entities.insert(at, entity);
  }

  /// Captures the chunks beyond the load radius plus `UNLOAD_SLACK` into
  /// the save queue, as far as `budget` allows. A chunk that is kept for
  /// something else stays (`Session::kept_rects`), and so does every chunk
  /// while `WAITING_LIMIT` of them wait for the disk (R585).
  ///
  /// With a limit the chunks nearest to `centre` go first, and the rest
  /// waits for the next tick (lag stage 24). A spent limit still unloads
  /// one chunk in every `UNLOAD_SPREAD` that wait, rounded up, and at most
  /// `UNLOAD_MOST` (R584), so the waiting chunks stay bounded, and no tick
  /// takes long over them. With no limit every one is unloaded, in the
  /// order of `World::chunk_positions`.
  ///
  /// A chunk that the files hold just as it is leaves without a capture
  /// (`unload_chunk`; R618), so the chunks that have left are counted here
  /// and not the captures.
  fn unload_far(
    &mut self,
    centre: ChunkPos,
    reach: i32,
    budget: &mut ChunkBudget,
  ) {
    self.survey(centre, reach);
    if self.work.far.is_empty() {
      return;
    }
    let mut far = std::mem::take(&mut self.work.far);
    // R584: one that is lent comes back to the list when it comes home.
    far.retain(|pos| self.world.chunk(*pos).is_some());
    if budget.is_limited() {
      nearest_first(&mut far, centre);
    } else {
      far.sort_unstable_by_key(|p| (p.x, p.z));
    }
    far.dedup();
    let floor = far.len().div_ceil(UNLOAD_SPREAD).min(UNLOAD_MOST);
    let room = WAITING_LIMIT.saturating_sub(self.save.queued_len());
    budget.begin_step();
    let mut captures = Vec::new();
    let mut gone = 0;
    for &pos in far.iter().take(room) {
      let allowed = budget.allows();
      if !allowed && gone >= floor {
        break;
      }
      captures.extend(self.unload_chunk(pos));
      gone += 1;
    }
    self.work.far = far.split_off(gone);
    self.save.queue_unloaded(captures);
  }

  /// Removes the chunks at `positions` with their scheduled ticks, block
  /// entities, and entities, and returns all of it for the save, for the
  /// tests. The game goes through `unload_chunk` (R618).
  ///
  /// # Panics
  ///
  /// When a position is not loaded.
  #[cfg(test)]
  fn capture_unloads(
    &mut self,
    positions: Vec<ChunkPos>,
  ) -> Vec<ChunkCapture> {
    let mut captures = Vec::with_capacity(positions.len());
    for pos in positions {
      captures.push(self.capture_unload(pos));
    }
    captures
  }

  /// Removes the chunk at `pos` with its scheduled ticks, block entities,
  /// and entities, and returns all of it for the save, whose thread encodes
  /// it (R585). A menu that shows a block of the chunk closes first, since
  /// its block entity leaves with the chunk (R572), and so does the trading
  /// screen of a villager in it (R574).
  ///
  /// # Panics
  ///
  /// When the position is not loaded.
  fn capture_unload(&mut self, pos: ChunkPos) -> ChunkCapture {
    let shown = self.player.menu.as_ref().is_some_and(|menu| {
      // R574: the trades are saved with the villager, so the visit ends
      // while it is still here to take them back.
      let trader = menu
        .trade_visit()
        .and_then(|visit| self.entities.get(visit.trader));
      menu.targets.iter().any(|target| target.chunk() == pos)
        || trader.is_some_and(|entity| entity.chunk() == pos)
    });
    if shown {
      self.close_menu();
    }
    let ticks = self.world.take_scheduled(pos);
    let block_entities = self.block_entities.take_chunk(pos);
    let entity_blob = self.entities.take_chunk(pos);
    let chunk = self
      .world
      .remove_chunk(pos)
      .expect("a chunk listed as loaded is loaded");
    self.unloaded.push(pos);
    self.woken.remove(&pos);
    self.perf.add(Counter::ChunksUnloaded, 1);
    ChunkCapture {
      chunk,
      block_entities,
      ticks,
      game_time: self.world.game_time,
      entity_blob,
    }
  }


  /// Step 4: the night skip, the sleep tally, and the "no rest" line
  /// (Spec 1.6.2, 9.8.3).
  ///
  /// The deep sleep of one who knows the dream leads into it and ends no
  /// night: that comes when he wakes (docs/aether_design.md, 8.2; R618). So
  /// he dreams also where a rule lets no sleep end the night.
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
    if self.dream_trip.is_some() {
      // R618: behind the loading screen of a world that was left in bed the
      // trip waits, and he stays asleep meanwhile. The deep sleep that began
      // it ends no night.
      return;
    }
    if self.sleeps_into_the_dream() {
      self.begin_dream(DreamWay::Bed);
      return;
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
  ///
  /// The kind of an entity is asked before its chunk, here and in
  /// `tick_brewing_stands`: the chests and spawners of the monster rooms
  /// are many, and to look each up in `ticking` on every tick would cost
  /// more than the furnaces do (R578).
  fn tick_furnaces(&mut self, ticking: &[ChunkPos]) {
    let mut positions = self
      .block_entities
      .positions_where(|e| matches!(e, BlockEntity::Furnace(_)));
    positions.retain(|p| ticking.contains(&p.chunk()));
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
    let mut positions = self
      .block_entities
      .positions_where(|e| matches!(e, BlockEntity::BrewingStand(_)));
    positions.retain(|p| ticking.contains(&p.chunk()));
    let content = self.world.content();
    let mut dropped = Vec::new();
    for pos in positions {
      if let Some(BlockEntity::BrewingStand(stand)) =
        self.block_entities.get_mut(pos)
      {
        let left = stand.tick(content);
        if !left.is_empty() {
          dropped.push((pos, left));
        }
      }
    }
    // A crafting remainder with no room in the ingredient slot drops on
    // top of the stand (potion spec, Brewing stand, step 5; R547).
    for (pos, stacks) in dropped {
      let on_top = Vec3::new(
        f64::from(pos.x) + 0.5,
        f64::from(pos.y) + 1.0,
        f64::from(pos.z) + 0.5,
      );
      self.entities.drop_stacks(on_top, stacks, &mut self.rng);
    }
  }

  /// Step 8b: moves each chest, barrel, and shulker box lid one tick toward
  /// open while a screen shows its block, and sets the `Open` state of a
  /// barrel or shulker box to match (R223, R237).
  ///
  /// Only the lids that can move are looked at, and not those of every
  /// generated chest in the loaded land (R584): the ones of the screen, the
  /// ones that are not shut, and once each the ones that a saved chunk
  /// brought, whose block may have been saved open.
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
    // R584: a chest whose chunk a worker has waits until it is home.
    let read = std::mem::take(&mut self.work.chests);
    let (out, mut moving): (Vec<BlockPos>, Vec<BlockPos>) =
      read.into_iter().partition(|p| self.lent.contains(&p.chunk()));
    self.work.chests = out;
    moving.extend(&shown);
    moving.extend(self.block_entities.positions_where(
      |e| matches!(e, BlockEntity::Chest(chest) if !chest.is_shut()),
    ));
    // The order of the store, so that the blocks change in it.
    moving.sort_unstable_by_key(|p| {
      let chunk = p.chunk();
      (chunk.x, chunk.z, p.x, p.y, p.z)
    });
    moving.dedup();
    for pos in moving {
      if self.lent.contains(&pos.chunk()) {
        continue;
      }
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
    // The look of this tick, which the view has shown since the mouse
    // moved (R586). The player himself takes it over in his tick below.
    let look =
      Vec3::from_angles(input.yaw, input.pitch.clamp(-90.0, 90.0));
    let entity_to = eye + look * self.player.entity_reach();
    let vehicle = self.player.vehicle;
    // A swing stops at the block in front of the creature, as a use does
    // (R572; R431). APPROX: the spec gives the reach only (L4535); the
    // block's outline counts, so tall grass shields what stands behind
    // it. A sleeper lies still and has nothing under his crosshair. Nor
    // has a spectator, who only looks (L4177).
    let touches = self.player.sleep == SleepState::Awake
      && self.player.game_mode != GameMode::Spectator;
    let target = self
      .entities
      .raycast_past(eye, entity_to, vehicle)
      .filter(|t| touches && !self.block_nearer(eye, look, t.distance));
    let mut input = *input;
    // R568: a use on the boat the player sits in opens its chest.
    if input.use_item && self.use_own_boat(eye, look) {
      input.use_item = false;
      input.use_held = false;
    }
    // A use on a villager opens its trades, and a use on an animal with
    // its breeding food feeds it. Either takes the use (R431; R432). A
    // use the animal does not take may tame it, saddle it, or ride it
    // (R433). A use on a boat boards it (R554), or, sneaking, opens its
    // chest or puts the creature in it out (R568).
    let mut taken = false;
    if let Some(hit) = target {
      let nearer_block = self.block_nearer(eye, look, hit.distance);
      if input.use_item && !nearer_block {
        let traded = self.use_boat(hit.id, input.sneak)
          || self.open_trade(hit.id);
        let fed = !traded && self.feed_animal(hit.id, ticking);
        let used = !traded && !fed && self.use_on_animal(hit.id, ticking);
        taken = traded || fed || used;
        input.use_item = !taken;
        // A taken use also drops the hold, so no meal starts on the food
        // the animal took.
        if taken {
          input.use_held = false;
        }
      }
    }
    let area = self.player.body.aabb().inflate(1.0, 1.0, 1.0);
    let boxes = self.entities.boxes_in(area);
    let shown = self.player.menu.is_some();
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
    if !shown {
      self.hold_lid_shut();
    }
    // The hold stays dropped until the button is released (R503). Without
    // that the click that fills a bowl at a mooshroom would begin to eat
    // the stew on the next tick (R596).
    if taken {
      self.player.use_spent = true;
    }
    self.play_footsteps();
    self.play_player_sounds();
    self.play_wind();
    let eye = self.player.eye_pos();
    let block_to = eye + self.player.look() * self.player.block_reach();
    self.target = self.world.raycast(eye, block_to, FluidMode::Ignore);
    self.ready_block_sounds();
    events
  }

  /// Plays the footsteps of the walk since the last tick, at the feet and
  /// heard from the eye (R385, L6298). They go along with the player, so
  /// they stay in the middle when he walks on and turns (R608).
  ///
  /// The walk is the walked distance that passed since `footstep_mark`.
  /// Steps play only while the body stands on the ground, is not
  /// sneaking, and is not flying (L6298). Sprinting plays steps at the
  /// same stride, since the spec gives no faster stride (a choice), and
  /// plays run clips where the family has them (R452, APPROX). A block
  /// under the feet in an unloaded chunk plays no step, since its group
  /// is unknown (APPROX; the spec gives no rule).
  fn play_footsteps(&mut self) {
    let from = self.footstep_mark;
    let to = self.player.walked;
    self.footstep_mark = to;
    let stepping = self.player.body.on_ground
      && !self.player.sneaking
      && !self.player.abilities.flying;
    let gait = if self.player.sprinting {
      Gait::Run
    } else {
      Gait::Walk
    };
    let Some(kind) = self.player.body.ground_kind(&self.world) else {
      return;
    };
    let group = BlockSound::of_kind(kind);
    let feet = self.player.body.pos;
    let eye = self.player.eye_pos();
    for (step, at) in plan_footsteps(group, from, to, stepping, gait, feet) {
      let place = VoicePlace::Own(eye.y - at.y);
      self.audio.play_footstep_at(step, place);
    }
  }

  /// Plays the sounds that the player's state of this tick calls for
  /// (R523): the strike on the block being mined, the bites of a meal
  /// and the gulps of a drink, the hurt, the break of a worn armour piece
  /// (R560), and the shield (R650).
  ///
  /// A block being mined is struck on every `HIT_INTERVAL_TICKS`-th tick
  /// of progress (the block breaking spec, section 7 rule 5). A meal and
  /// a drink sound on every `CHEW_INTERVAL_TICKS`-th tick of the use. The
  /// hurt plays when the health is lower than at the last look, whatever
  /// took it; a dead player makes no sound. The break of a worn piece is
  /// heard also after a hit that killed.
  fn play_player_sounds(&mut self) {
    if let Some(mining) = self.player.mining {
      let struck =
        mining.ticks > 0 && mining.ticks % HIT_INTERVAL_TICKS == 0;
      let blocks = &self.world.content().blocks;
      let kind = self.world.block(mining.pos).map(|s| blocks.kind_of(s));
      if let Some(kind) = kind.filter(|_| struck) {
        self.play_block(kind, BlockAction::Hit, mining.pos);
      }
    }
    if let Some(using) = self.player.using {
      let chews = using.ticks > 0 && using.ticks % CHEW_INTERVAL_TICKS == 0;
      let sound = match using.kind {
        ItemUse::Eat => Some(Sound::Eat),
        ItemUse::DrinkMilk | ItemUse::DrinkPotion => Some(Sound::Drink),
        _ => None,
      };
      if let Some(sound) = sound.filter(|_| chews) {
        self.play_sound(sound, VoicePlace::Own(0.0));
      }
    }
    let health = self.player.health;
    if health < self.heard_health && !self.player.dead {
      self.play_sound(Sound::Hurt, VoicePlace::Own(0.0));
    }
    self.heard_health = health;
    // R560: worn armour that broke since the last tick is heard once,
    // however many pieces broke. APPROX: the documents name the sound of
    // a breaking item (L6272) and not where or how often it plays; it
    // plays at the eye, also when the same hit killed the player.
    if self.player.take_broken() > 0 {
      self.play_sound(Sound::ItemBreak, VoicePlace::Own(0.0));
    }
    self.hear_shield();
  }

  /// Sets the wind that a glider hears: it grows with the square of the
  /// speed, and comes and goes over a few ticks (R558). APPROX: the
  /// owner's table says only that a formula sets its volume. Aboard an End
  /// ship under way the wind over her blows too (R603), in the dream that
  /// over the clouds (R616), and in the story of the dragon that of his
  /// fall (R640), and the loudest of them is heard.
  fn play_wind(&mut self) {
    let glide = if self.player.is_gliding() && !self.player.dead {
      let speed = self.player.body.velocity.length() / FULL_WIND_SPEED;
      (speed * speed).min(1.0) as f32
    } else {
      0.0
    };
    let wanted = glide
      .max(self.ship_scene.wind)
      .max(self.aether_wind())
      .max(self.story_wind());
    self.wind = toward(self.wind, wanted, WIND_STEP);
    self.audio.set_wind(self.wind);
  }

  /// Silences the wind, for a pause, the start of a portal trip (R564),
  /// or the end of the session. It comes back with the next tick of a
  /// glide (R558). The hum of an End ship is held in the same way (R603).
  /// Every other sound is held where it is, those of a totem's pop too, and
  /// goes on with the next tick (R580, R608).
  pub(crate) fn hush(&mut self) {
    self.wind = 0.0;
    self.audio.set_wind(0.0);
    self.ship_scene.hum = 0.0;
    self.audio.set_hum(0.0);
    self.audio.hold_totem(true);
  }

  /// Starts `sound` from `place` with this frame (R523). While it plays the
  /// player hears it from where its place is for him then
  /// (`Session::hear`; R608), which may lie in the docks of an End ship
  /// while he is ashore (R605).
  pub(crate) fn play_sound(&mut self, sound: Sound, place: VoicePlace) {
    self.sound_count += 1;
    self.audio.play_sound_at(sound, self.sound_count, 1.0, place);
  }

  /// Starts `sound` at `at` at `pitch` times the speed of its clip, which
  /// raises it as much (R610; see `play_sound`).
  ///
  /// # Panics
  ///
  /// When `pitch` is not from 0.5 to 2, which a clip is held to (L6259).
  fn play_at_pitch(&mut self, sound: Sound, pitch: f32, at: Vec3) {
    assert!((0.5..=2.0).contains(&pitch), "{sound:?} at pitch {pitch}");
    self.sound_count += 1;
    let place = VoicePlace::At(at);
    self.audio.play_sound_at(sound, self.sound_count, pitch, place);
  }

  /// Starts the sound of `action` on the block of `kind` at `pos` (R523;
  /// see `play_sound`).
  fn play_block(
    &mut self,
    kind: BlockKind,
    action: BlockAction,
    pos: BlockPos,
  ) {
    self.sound_count += 1;
    let block = (BlockSound::of_kind(kind), action);
    let place = VoicePlace::At(block_centre(pos));
    self.audio.play_block_at(block, self.sound_count, place);
  }

  /// The place of what sounds at the feet of the player and goes along with
  /// him (R608).
  fn at_his_feet(&self) -> VoicePlace {
    VoicePlace::Own(self.player.body.params.eye_height)
  }

  /// He throws something: a pearl, a snowball, an egg, a charge, a potion or
  /// a bottle of experience (the owner, 28 December 2026: "throwing
  /// experience bottles give off no sound"; R732). In the owner's table all
  /// of them have the clip of the bow, at half its volume.
  fn hear_throw(&mut self) {
    self.sound_count += 1;
    let step = (self.sound_count % THROW_PITCHES) as f32;
    let pitch = THROW_PITCH.0 + THROW_PITCH.1 * step;
    let place = self.at_his_feet();
    self.audio.play_sound_level_at(
      Sound::Bow,
      self.sound_count,
      pitch,
      THROW_LEVEL,
      place,
    );
  }

  /// An orb goes into him, each a little higher or lower than the last one,
  /// for they come by the dozen (R732).
  fn hear_orb(&mut self) {
    self.sound_count += 1;
    let step = (self.sound_count * ORB_STRIDE % ORB_PITCHES) as f32;
    let pitch = ORB_PITCH.0 + ORB_PITCH.1 * step;
    let place = self.at_his_feet();
    self
      .audio
      .play_sound_at(Sound::OrbTaken, self.sound_count, pitch, place);
  }

  /// Whether the block under the look ray lies nearer than `distance`, so
  /// that a creature behind it cannot be used (R431) or struck (R572).
  /// The ray runs to `distance`, since a creature in Creative is in reach
  /// beyond the reach of blocks (L4535).
  fn block_nearer(&self, eye: Vec3, look: Vec3, distance: f64) -> bool {
    let to = eye + look * distance;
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
    let live = self.live_chunks();
    let mut ctx = mob_context(
      &mut self.world,
      &mut self.player,
      ticking,
      &live,
      &mut self.rng,
    );
    self.entities.feed(id, Hand::Main, &mut ctx)
  }

  /// Uses the main-hand item on the mooshroom `id`: a flower that it eats
  /// or refuses, or an empty bowl that it fills (stew document, 6.2; L3478;
  /// R596), with the sound of it (L6270). A refused flower stays in the
  /// hand and is not planted either, since the use is taken. Returns
  /// whether that is so.
  fn tend_mooshroom(&mut self, id: EntityId, ticking: &[ChunkPos]) -> bool {
    let Some(at) = self.entities.get(id).map(|entity| entity.body.pos)
    else {
      return false;
    };
    let live = self.live_chunks();
    let mut ctx = mob_context(
      &mut self.world,
      &mut self.player,
      ticking,
      &live,
      &mut self.rng,
    );
    let done = self.entities.use_on_mooshroom(id, Hand::Main, &mut ctx);
    let sound = match done {
      None => return false,
      Some(MooshroomUse::RefusedFlower) => return true,
      Some(MooshroomUse::AteFlower) => Sound::MooshroomEat,
      Some(MooshroomUse::GaveMushroomStew) => Sound::MooshroomMilk,
      Some(MooshroomUse::GaveSuspiciousStew) => Sound::MooshroomStew,
    };
    self.play_sound(sound, VoicePlace::Entity(id, at));
    true
  }

  /// Uses the main-hand item, or an empty hand, on the animal `id`: a
  /// flower or a bowl on a mooshroom (`tend_mooshroom`, R596), a taming
  /// food, a saddle, or a ride (Spec 8.5.2, 8.5.4; R433), or shears, a
  /// bucket, or a light (Spec 7.2, 8.3; R554: the rules were built and
  /// nothing called them). Returns whether the animal took the use.
  fn use_on_animal(&mut self, id: EntityId, ticking: &[ChunkPos]) -> bool {
    if self.tend_mooshroom(id, ticking) {
      return true;
    }
    let live = self.live_chunks();
    let mut ctx = mob_context(
      &mut self.world,
      &mut self.player,
      ticking,
      &live,
      &mut self.rng,
    );
    self.entities.tame(id, Hand::Main, &mut ctx)
      || self.entities.saddle(id, Hand::Main, &mut ctx)
      || self.entities.ride(id, Hand::Main, &mut ctx)
      || self.entities.use_on(id, Hand::Main, &mut ctx)
  }

  /// Opens the trading screen of the villager `id` (R431; Spec 7.11.5).
  /// Returns whether `id` is a villager, so its use is taken even when no
  /// screen opens: the villager has no job (L3104), it is a child, a nitwit
  /// or asleep (villager document, 10.1; R574), it panics or hides (13.1,
  /// 13.2; R576), or a screen is open.
  ///
  /// The offers are those that the villager drew when it took its job at a
  /// job site, and it restocks there, so an opening changes nothing (R574).
  /// The prices of the visit are fixed here, by what the villager thinks of
  /// the player at this moment, and by his Hero of the Village effect
  /// (villager document, section 10; R573, R575).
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
    let villager = mob.villager().expect("a villager keeps its state");
    let busy = villager.is_asleep()
      || villager.is_panicking()
      || villager.is_hiding();
    if busy {
      return true;
    }
    // Neither an unemployed villager nor a nitwit has trades, and a child
    // does not trade. They say no (R608).
    let trades = villager.trades().filter(|_| !mob.is_baby());
    let Some(list) = trades else {
      self.entities.cry(id, MobCue::No, &self.player);
      return true;
    };
    // The amplifier of an effect counts from 0, and its level from 1.
    let hero = self.player.effects.get(StatusEffect::HeroOfTheVillage);
    let terms = TradeTerms {
      home: villager.land().expect("a villager that trades is settled"),
      switches: self.world.rules.trade_switches(),
      reputation: villager.reputation(),
      hero_level: hero.map_or(0, |hero| hero.amplifier.saturating_add(1)),
    };
    self.player.menu = Some(Menu::trading(id, list.clone(), terms));
    self.entities.cry(id, MobCue::Trade, &self.player);
    true
  }

  /// Step 10: routes one player event to the crate that handles it.
  ///
  /// A block break and a block place play the sound of the block's
  /// group, an arrow shot the bow, a lit TNT its fuse, and the end of a
  /// meal the burp (R523).
  fn route_player_event(
    &mut self,
    event: PlayerEvent,
    ticking: &[ChunkPos],
  ) {
    match event {
      PlayerEvent::BlockBroken {
        pos,
        kind,
        drops,
        xp,
      } => {
        let at = block_centre(pos);
        self.entities.drop_stacks(at, drops, &mut self.rng);
        self.entities.drop_xp(at, xp);
        self.play_block(kind, BlockAction::Break, pos);
      }
      PlayerEvent::BlockPlaced { pos, kind, .. } => {
        self.play_block(kind, BlockAction::Place, pos);
        // R577: villagers near a bed or job site may claim it first.
        self.entities.note_block_placed(pos, &self.world);
      }
      PlayerEvent::Ate => {
        self.play_sound(Sound::Burp, VoicePlace::Own(0.0));
      }
      PlayerEvent::PearlThrown {
        pos,
        velocity,
        lasts: true,
      } => {
        self.hear_throw();
        self.entities.shoot_super_pearl(pos, velocity);
      }
      PlayerEvent::PearlThrown {
        pos,
        velocity,
        lasts: false,
      } => {
        self.hear_throw();
        self.entities.shoot_pearl(pos, velocity);
      }
      PlayerEvent::Thrown { kind, pos, velocity } => {
        if kind == haiku_content::ThrownKind::EyeOfEnder {
          self.play_sound(Sound::EyeFlies, self.at_his_feet());
          self.throw_eye(pos);
        } else {
          self.hear_throw();
          self.entities.shoot_thrown(kind, pos, velocity);
        }
      }
      PlayerEvent::VaultUsed { pos } => self.use_vault(pos),
      PlayerEvent::Attacked { target, hit } => {
        if hit.sweep.is_some() {
          self.play_sound(Sound::Sweep, VoicePlace::Own(0.0));
        }
        let live = self.live_chunks();
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &live,
          &mut self.rng,
        );
        self.entities.melee(target, &hit, &mut ctx);
      }
      PlayerEvent::UsedOnEntity { target, hand } => {
        let live = self.live_chunks();
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &live,
          &mut self.rng,
        );
        self.entities.use_on(target, hand, &mut ctx);
      }
      PlayerEvent::BoatPlaced { wood, feet, yaw } => {
        self.entities.set_boat(wood, feet, yaw);
      }
      // It burns at his feet and carries him on (R608).
      PlayerEvent::RocketLit { .. } => {
        self.play_sound(Sound::Rocket, self.at_his_feet());
      }
      PlayerEvent::Fell { points } => {
        let sound = if points > SMALL_FALL_POINTS {
          Sound::BigFall
        } else {
          Sound::SmallFall
        };
        self.play_sound(sound, self.at_his_feet());
      }
      PlayerEvent::Equipped { kind } => {
        // Armour has no sound of its own yet (gap).
        if kind == ItemKind::Elytra {
          self.play_sound(Sound::EquipWings, VoicePlace::Own(0.0));
        }
      }
      PlayerEvent::ArrowShot { shot } => {
        self.entities.shoot_bow(&shot, &mut self.rng);
        self.play_sound(Sound::Bow, VoicePlace::Own(0.0));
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
        // R564: a block use spills at the feet, which for a rider are at
        // the seat, and that lies in the ground on land.
        let at = if self.player.vehicle.is_some() {
          self.player.saved_feet()
        } else {
          pos
        };
        self.entities.drop_stacks(at, stacks, &mut self.rng);
      }
      PlayerEvent::TntIgnited { pos } => {
        let tnt = self.entities.prime_tnt(pos, false, &mut self.rng);
        let place = VoicePlace::Entity(tnt, block_centre(pos));
        self.play_sound(Sound::Fuse, place);
      }
      PlayerEvent::SpawnEggUsed { mob, feet, egg } => {
        self.spawn_egg(mob, feet, egg);
      }
      PlayerEvent::SleepRequested { bed } => self.sleep_in(bed),
      PlayerEvent::ProvisionsOpened { pos } => self.provisions_opened(pos),
      PlayerEvent::SignTreated { pos, work } => {
        let sound = match work {
          SignWork::Dyed => Sound::DyeUsed,
          SignWork::Inked => Sound::InkUsed,
          SignWork::Waxed => Sound::WaxOn,
          SignWork::Refused => Sound::SignLocked,
        };
        self.play_sound(sound, VoicePlace::At(block_centre(pos)));
      }
      PlayerEvent::BlockBlast { explosion } => {
        self.play_sound(Sound::Explode, VoicePlace::At(explosion.center));
        self.explode(explosion, ticking);
      }
      PlayerEvent::RespawnSet { .. } => {
        self.chat.push(RESPAWN_SET_MESSAGE.to_owned());
      }
      PlayerEvent::Died { message, drops, xp } => {
        self.player_died(message, drops, xp)
      }
      PlayerEvent::Message(text) => self.chat.push(text),
      PlayerEvent::ChestBoatPlaced { wood, feet, yaw } => {
        self.entities.set_chest_boat(wood, feet, yaw);
      }
      // A thrown splash or lingering potion flies with its stack, and a
      // tipped arrow leaves the bow with its potion (R548).
      PlayerEvent::PotionThrown {
        kind,
        stack,
        pos,
        velocity,
      } => {
        self.hear_throw();
        self.entities.throw_potion(kind, stack, pos, velocity);
      }
      PlayerEvent::TippedArrowShot { shot, arrow } => {
        self.entities.shoot_tipped_bow(&shot, arrow, &mut self.rng);
        self.play_sound(Sound::Bow, VoicePlace::Own(0.0));
      }
      // R601: the books of an End ship.
      PlayerEvent::BookOpened { book, lectern } => {
        self.open_book(book, lectern);
      }
      PlayerEvent::BookLaid { lectern } => self.book_laid(lectern),
      // R610: the sounds of the pedestals.
      PlayerEvent::PedestalSet { pos, eyes } => self.pedestal_set(pos, eyes),
      PlayerEvent::PedestalTaken { pos } => {
        self.play_at_pitch(Sound::PedestalTaken, 1.0, block_centre(pos));
      }
      // R697: a barred gate before a challenge room says one line.
      PlayerEvent::TallyTouched { pos } => self.touch_tally(pos),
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
      let at = self.player.saved_feet();
      self.entities.drop_stacks(at, vec![rest], &mut self.rng);
    }
  }

  /// Starts a sleep in `bed` and posts the respawn line when the bed set
  /// the respawn point (L4116). A villager that sleeps in it wakes and
  /// makes room (villager document, 7; R574). APPROX: also when the sleep
  /// is then refused. For one who knows the dream a save begins (R618). One
  /// who dreams does not fall asleep, so a bed there has a rule of its own
  /// (`bed_in_dream`; R616).
  fn sleep_in(&mut self, bed: BlockPos) {
    if self.world.dimension.dream {
      self.bed_in_dream();
      return;
    }
    self.entities.free_bed(bed, &mut self.world);
    let area = sleep_area(bed);
    let monsters = self.entities.monsters_near(area);
    match self.player.start_sleeping(bed, monsters, &mut self.world) {
      Ok(()) => {
        if self.doze() {
          // R618: so that little is left to copy when the trip begins.
          self.begin_save();
        }
      }
      Err(why) => {
        let PlayerEvent::Message(text) = self.player.refuse_sleep(why)
        else {
          panic!("a refused sleep is always a message");
        };
        self.chat.push(text);
      }
    }
    if self.player.respawn.as_ref().is_some_and(|p| p.pos == bed) {
      self.chat.push(RESPAWN_SET_MESSAGE.to_owned());
    }
  }

  /// Drops what a death leaves, posts the death message when the rule is
  /// on, and respawns at once when the rule says so (Spec 9.9). The open
  /// menu closes first: `Player::report_death` has emptied it, and a
  /// villager's trades are written back here (R572). The open book closes
  /// with it (R601), and his sleep ends (R604, R618). Of a death aboard an
  /// End ship the chat says where the things lie (`mark_death_aboard`;
  /// R605). In a stronghold the level he was on begins anew
  /// (`restart_level`; R670). Near a sculk catalyst his experience goes into
  /// the ground (`leave_experience`; R679).
  fn player_died(
    &mut self,
    message: String,
    drops: Vec<ItemStack>,
    xp: u32,
  ) {
    // R604, R618: a sleeper who dies does not wake in the house, nor at
    // home. His respawn leads out of the dream.
    self.end_sleep();
    self.close_menu();
    // R601: `watch_book` comes later in the tick, and after an immediate
    // respawn it would find the player alive.
    self.reading = None;
    // R564: not the seat of a rider, which lies in the ground on land.
    let at = self.player.saved_feet();
    let lost = !drops.is_empty();
    self.entities.drop_stacks(at, drops, &mut self.rng);
    self.leave_experience(at, xp);
    if self.world.rules.death_messages && !message.is_empty() {
      self.chat.push(message);
    }
    self.mark_death_aboard(lost);
    self.restart_level();
    if self.world.rules.immediate_respawn {
      self.respawn();
    }
  }

  /// Step 11: ticks the entities of the ticking set and despawns the
  /// ones that are done. Returns their events, which
  /// `route_entity_events` routes.
  fn tick_entities(&mut self, ticking: &[ChunkPos]) -> Vec<EntityEvent> {
    // Read after the player has moved this tick, so that a teleport
    // counts for the removal of hostile mobs (owner, 2026-12-03).
    let live = self.live_chunks();
    let mut ctx = mob_context(
      &mut self.world,
      &mut self.player,
      ticking,
      &live,
      &mut self.rng,
    );
    let events = self.entities.tick(&mut ctx);
    // The parts of the tick are timed inside the store (stage 10b).
    let timing = self.entities.last_tick();
    self.perf.record(Phase::MobTicks, timing.mob_ticks);
    self.perf.record(Phase::ItemTicks, timing.item_ticks);
    self.perf.record(Phase::EntitySweep, timing.sweep);
    self.perf.record(Phase::Breeding, timing.breeding);
    self.perf.record(Phase::VillagerRoutes, timing.routes);
    events
  }

  /// Step 11, the routing half: applies the chat lines of the entity tick
  /// and returns its explosions for step 12.
  fn route_entity_events(
    &mut self,
    events: Vec<EntityEvent>,
  ) -> Vec<Explosion> {
    let mut explosions = Vec::new();
    for event in events {
      match event {
        EntityEvent::Message(text) => self.chat.push(text),
        EntityEvent::Exploded(explosion) => {
          let place = VoicePlace::At(explosion.center);
          self.play_sound(Sound::Explode, place);
          explosions.push(explosion);
        }
        EntityEvent::ItemPickedUp => {
          self.play_sound(Sound::Pop, self.at_his_feet());
        }
        // The hiss goes along with its creeper (R608).
        EntityEvent::Hissed { id, at } => {
          self.play_sound(Sound::Hiss, VoicePlace::Entity(id, at));
        }
        EntityEvent::DefenderDied { tag, .. } => {
          self.note_defender_died(tag);
        }
        // The bottle of a thrown potion broke, or one of experience (R548,
        // R732).
        EntityEvent::PotionBroke(at) => {
          self.play_sound(Sound::PotionBreak, VoicePlace::At(at));
        }
        EntityEvent::OrbTaken => self.hear_orb(),
        // The arrow of a creature struck something (R691).
        EntityEvent::ArrowStruck(at) => self.hear_arrow(at),
      }
    }
    explosions
  }

  /// Step 11b: settles each pressure plate that an entity stands in, and
  /// each plate still powered from an earlier press (Spec 5.7.2; R302).
  /// Every entity but an effect cloud (R548) presses a wooden or weighted
  /// plate, items and projectiles included, and only the living (mobs and
  /// the player) press a stone plate. The count comes from the entities'
  /// boxes, so the plates are found from the entities and not scanned in
  /// the world.
  fn tick_pressure_plates(&mut self) {
    let mut occupied: PosMap<BlockPos, (u32, u32)> = PosMap::default();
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
    let mut pressed = PosSet::default();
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
  /// but an effect cloud (R548) touches a string, items and arrows
  /// included, and so does the player (L2217). The strings are found from
  /// the entities' boxes, as the plates are, so the world is not scanned
  /// for them.
  fn tick_tripwires(&mut self) {
    let mut touched: PosSet<BlockPos> = PosSet::default();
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
      let live = self.live_chunks();
      let mut ctx = mob_context(
        &mut self.world,
        &mut self.player,
        ticking,
        &live,
        &mut self.rng,
      );
      self.entities.explode_entities(&plan, &mut ctx);
    }
    self.break_up(plan);
  }

  /// The half of `explode` that is about blocks: takes away those that
  /// `plan` names, and handles their drops and the TNT among them. A
  /// fireball of the dragon does no more than this, since what it does to
  /// the player the fight tells itself (R645).
  fn break_up(&mut self, plan: ExplosionPlan) {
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
        let cell = BlockPos::containing(pos);
        let stacks =
          banners::banner_drops(&mut self.block_entities, cell, stacks, c);
        self.entities.drop_stacks(pos, stacks, &mut self.rng);
      }
      WorldEvent::BlockFalling { pos, state } => {
        let live = self.live_chunks();
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &live,
          &mut self.rng,
        );
        self.entities.on_falling_block(pos, state, &mut ctx);
      }
      WorldEvent::LightningCandidate { pos } => {
        let live = self.live_chunks();
        let mut ctx = mob_context(
          &mut self.world,
          &mut self.player,
          ticking,
          &live,
          &mut self.rng,
        );
        self.entities.on_lightning_candidate(pos, &mut ctx);
      }
      WorldEvent::TntPrimed { pos } => {
        let tnt = self.entities.prime_tnt(pos, false, &mut self.rng);
        let place = VoicePlace::Entity(tnt, block_centre(pos));
        self.play_sound(Sound::Fuse, place);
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
          &mut self.world,
          &mut self.block_entities,
          &mut self.entities,
          &mut self.rng,
          self.player.body.aabb(),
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
      // R612: a door, a trapdoor or a switch is heard at the end of the
      // tick, with all that moved in it (`hear_parts`).
      WorldEvent::PartMoved { at, kind, on } => {
        let part = MovingPart::of_kind(kind)
          .expect("what the world moves has a sound");
        self.moved_parts.push((part, on, at));
      }
      // R576: a bell rings (L2173), and the villagers that hear it hide
      // (villager document, 13.2). In the dream a horn answers it (R616).
      WorldEvent::BellRung { pos } => {
        self.play_sound(Sound::Bell, VoicePlace::At(block_centre(pos)));
        self.entities.ring(pos, &mut self.world);
        self.bell_in_aether();
      }
      WorldEvent::EyeFramed { pos, eyes, opened } => {
        self.eye_framed(pos, eyes, opened);
      }
      // R679: something died near a sculk catalyst, and sculk grows there.
      WorldEvent::SculkBloomed { pos } => {
        let place = VoicePlace::At(block_centre(pos));
        self.play_sound(Sound::SculkBloom, place);
      }
      WorldEvent::SculkSpread { pos } => {
        let place = VoicePlace::At(block_centre(pos));
        self.play_sound(Sound::SculkSpread, place);
      }
      WorldEvent::SculkTopGrows { pos, kind } => {
        self.grow_sculk_top(pos, kind);
      }
    }
  }

  /// Removes a block entity whose block was replaced, and drops its
  /// contents (Spec 4.4.12). When a blast took the entity before this event
  /// came, nothing drops.
  fn lose_entry(&mut self, pos: BlockPos) {
    let stacks = self.take_entry(pos);
    self
      .entities
      .drop_stacks(block_centre(pos), stacks, &mut self.rng);
  }

  /// Removes the block entity at `pos`, whose block goes, if there is one,
  /// and returns what it held. A menu that shows the block closes first,
  /// since its screen reads the entity on every frame (R572).
  fn take_entry(&mut self, pos: BlockPos) -> Vec<ItemStack> {
    let shown = self
      .player
      .menu
      .as_ref()
      .is_some_and(|menu| menu.targets.contains(&pos));
    if shown {
      self.close_menu();
    }
    let entity = self.block_entities.remove(pos);
    let c = self.world.content();
    entity.map_or_else(Vec::new, |entity| stacks_in(entity, c))
  }

  /// Step 15: hands the unload records to the save thread once enough wait
  /// and it is idle, begins an autosave when the timer runs out (L5266,
  /// L5270), and goes on with the save under way (R585). Play goes on when
  /// the disk refuses a write, which is tried again later (L5273, R572).
  ///
  /// While a save is under way it takes the unload records along, so none
  /// are handed over apart from it. Nor are they while the disk owes the
  /// level and the player of the land that he has left: the next save has
  /// newer ones (R704).
  ///
  /// An autosave that is due while a trip waits for its land comes with his
  /// landing, since `begin_save` does nothing until then. So does one that
  /// is due before that, while the trip waits to begin: he would wait for
  /// one more save, and the trip writes everything anyway (R720).
  ///
  /// The timer of the autosave stands still during the end of the dragon
  /// (`holds_saves`; docs/dragon_design.md, 11.2; R640).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a save fails for another reason than the disk
  /// (`goes_on_without`).
  fn save_schedule(&mut self) -> Result<(), GameError> {
    // The world has moved on since the last tick, so no save that is under
    // way or done is the one that a session can end with.
    self.all_saved = false;
    if let Some(run) = &mut self.saving {
      run.go_on();
    }
    self.save_retry_in = self.save_retry_in.saturating_sub(1);
    if self.saving.is_none()
      && self.save_retry_in == 0
      && self.save.backlog() == 0
      && !self.save.owes_parting()
      && self.save.unsent_len() >= UNLOAD_WRITE_BATCH
    {
      self.save.write_queued(usize::MAX);
    }
    if !self.holds_saves() {
      self.autosave_in = self.autosave_in.saturating_sub(1);
      let travels = self.arrival.is_some() || self.is_leaving();
      if self.autosave_in == 0 && !travels {
        self.autosave_in = autosave_interval();
        self.begin_save();
      }
    }
    let leaving = self.is_leaving();
    self.keep_saving(if leaving { LEAVING_LIMIT } else { COPY_LIMIT })
  }
}

/// What the block entity `entity` holds, for one whose block goes (Spec
/// 4.4.12). What has no stacks in it gives none.
fn stacks_in(entity: BlockEntity, c: &Content) -> Vec<ItemStack> {
  match entity {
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
    // R424: a sign's text is lost with its block; it holds no stacks.
    BlockEntity::Sign(_) => Vec::new(),
    // R533: a pedestal's item spills when its block is replaced. A
    // running ritual ends with its keystone, with nothing made.
    BlockEntity::Pedestal(p) => p.into_item().into_iter().collect(),
    // R540: a spawner holds no stacks.
    BlockEntity::Spawner(_) => Vec::new(),
    // R601: the fruit of the pair in progress comes back too.
    BlockEntity::WingLoom(loom) => loom.into_stacks(c),
    // R601: a book that is fixed on its stand goes with it.
    BlockEntity::Lectern(stand) => {
      stand.into_stack(c).into_iter().collect()
    }
    // R652: the layers went with the banner that dropped (`banner_drops`),
    // or are lost with a block that dropped nothing.
    BlockEntity::Banner(_) => Vec::new(),
  }
}

/// The mob tick context over the session's parts, for one call.
fn mob_context<'a>(
  world: &'a mut World,
  player: &'a mut Player,
  ticking: &'a [ChunkPos],
  live: &'a [ChunkPos],
  rng: &'a mut Rng,
) -> MobTickContext<'a> {
  MobTickContext {
    world,
    player,
    ticking,
    live,
    rng,
  }
}

/// `now` brought nearer to `wanted` by at most `step`, for a loudness that
/// comes and goes over a few ticks (R558, R603).
fn toward(now: f32, wanted: f32, step: f32) -> f32 {
  if wanted > now {
    (now + step).min(wanted)
  } else {
    (now - step).max(wanted)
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

/// The chunk radius of the live chunks for a simulation distance of
/// `simulation` chunks (L5969). A chunk within it ticks, and a chunk
/// beyond it does not (issue simulation_distance).
///
/// # Panics
///
/// When `simulation` does not fit an `i32`.
fn live_radius(simulation: u32) -> i32 {
  i32::try_from(simulation)
    .expect("the simulation distance fits an i32")
}

/// The chunk radius that stays loaded for a render distance of `render`
/// and a simulation distance of `simulation` chunks: the larger of the
/// two, plus `CHUNK_MARGIN`, so that every live chunk is loaded (issue
/// simulation_distance).
///
/// # Panics
///
/// When `render` does not fit an `i32`, or `simulation` does not.
fn load_radius_for(render: u32, simulation: u32) -> i32 {
  let drawn = i32::try_from(render)
    .expect("the render distance fits an i32");
  drawn.max(live_radius(simulation)) + CHUNK_MARGIN
}

/// Sorts `positions` nearest to `centre` first: by Chebyshev distance,
/// then by x, then by z, so that the order is the same on every run. Far
/// chunks are unloaded in this order under a chunk budget (lag stage 24).
/// Land is made in that of `LandOrder` (R584).
fn nearest_first(positions: &mut [ChunkPos], centre: ChunkPos) {
  positions.sort_by_key(|p| (p.chebyshev(centre), p.x, p.z));
}

/// The stacks one explosion drop becomes. A shulker box's contents ride on
/// its item (R247): its block entity is taken here, before step 13 routes
/// the BlockEntityLost event of the blast, which then finds no entry and
/// spills nothing. So do the layers of a banner (R652). Any other drop is
/// one stack, and its block entity spills later through `lose_entry`.
fn explosion_drop_stacks(
  entities: &mut BlockEntities,
  pos: BlockPos,
  drop: ItemDrop,
  c: &Content,
) -> Vec<ItemStack> {
  let stack = ItemStack::new(drop.item, drop.count, c);
  if !stack.is_shulker_box(c) {
    return banners::banner_drops(entities, pos, vec![stack], c);
  }
  match entities.remove(pos) {
    Some(entity) => drops_with_contents(vec![stack], entity, c),
    None => vec![stack],
  }
}

/// The loot table that fills a chest of the kind `loot` names, or `None`
/// for a chest of a great End ship or of the house, whose contents are fixed
/// (`fixed_stock`, R600). Of these only the chest beside the map is rolled.
///
/// Every other kind has a table since R578. The monster room was the last
/// one without: the spec names no items for it [L884], so its table is our
/// own (APPROX).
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
    ChestLoot::MonsterRoom => Some(&MONSTER_ROOM_CHEST),
    ChestLoot::EndShip => Some(&END_SHIP_CHEST),
    ChestLoot::Ship(ShipStock::Chart) => Some(&SHIP_CHART_CHEST),
    ChestLoot::Ship(_) => None,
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

/// What the suspicious stews of a chest of the kind `loot` hold, or `None`
/// for a kind whose table has no stew (suspicious stew document, 6.4 and
/// 6.5; R596).
fn chest_stews(loot: ChestLoot) -> Option<StewDraw> {
  match loot {
    ChestLoot::ShipwreckSupply => Some(StewDraw::SHIPWRECK),
    ChestLoot::AncientCityIceBox => Some(StewDraw::ICE_BOX),
    _ => None,
  }
}

/// A container of `slots` slots, filled by one roll of the table of
/// `loot` at `at` (Spec 3.14.4, L1372; R359), or with the fixed contents of
/// a great End ship (R600).
///
/// Ten draws of up to 6 stews each are more than an ice box chest holds.
/// APPROX: what finds no slot is left out, which happens in about 2 of
/// 10,000 such chests (R596). Every other table fits its container.
///
/// # Panics
///
/// When a rolled stack finds no free slot, and as `fixed_stock`.
fn fill_container(
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  c: &Content,
  slots: usize,
) -> Container {
  let mut chest = Container::new(slots);
  if let ChestLoot::Ship(stock) = loot {
    for (slot, stack) in fixed_stock(stock, c) {
      *chest.slot_mut(slot) = Some(stack);
    }
  }
  let Some(table) = chest_table(loot) else {
    return chest;
  };
  let mut rng = Rng::for_block(seed, CHEST_LOOT_SALT, at);
  let mut stacks = table.roll(&mut rng, c);
  if let Some(draw) = chest_stews(loot) {
    stacks.truncate(slots);
    draw.season(&mut stacks, &mut rng, c);
  }
  for stack in stacks {
    let free = (0..chest.len()).find(|&i| chest.slot(i).is_none());
    let i = free.expect("a generated chest has a free slot per stack");
    *chest.slot_mut(i) = Some(stack);
  }
  chest
}

/// The block entity that a pending loot fills at `at`, sized for `kind`:
/// a dispenser holds its 9 slots (R359), and any other container a chest's
/// `CHEST_SLOTS`. With the trade rebalance on, a chest of one of the five
/// kinds also has its chance at a book (`add_book`; R573). A lectern has
/// the book of its stock (`books::stand_of`; R601).
///
/// # Panics
///
/// When a stock of a great End ship would go into a block that holds
/// nothing: it is recorded for a cell with its container only (R600). Also
/// as `books::stand_of`.
fn filled_entity(
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  kind: BlockKind,
  c: &Content,
  rebalance: bool,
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
    BlockKind::Lectern => BlockEntity::Lectern(books::stand_of(loot)),
    _ => {
      let holds = kind.is_chest() || kind == BlockKind::Barrel;
      assert!(
        holds || !matches!(loot, ChestLoot::Ship(_)),
        "{loot:?} at {at:?} would go into {kind:?}, which holds nothing"
      );
      let mut chest = fill_chest(loot, seed, at, c);
      if rebalance {
        add_book(&mut chest, loot, seed, at, c);
      }
      BlockEntity::Chest(chest)
    }
  }
}

/// The extra book of a chest of the kind `loot` under the trade rebalance,
/// or `None` for a kind that has none (villager document, 12.3; R573).
/// APPROX: of the two Ancient City chests the main one has it, not the ice
/// box, since the document names one chest.
fn chest_book(loot: ChestLoot) -> Option<BookDraw> {
  match loot {
    ChestLoot::Mineshaft => Some(BookDraw::MINESHAFT),
    ChestLoot::DesertPyramid => Some(BookDraw::DESERT_PYRAMID),
    ChestLoot::JungleTemple => Some(BookDraw::JUNGLE_TEMPLE),
    ChestLoot::PillagerOutpost => Some(BookDraw::PILLAGER_OUTPOST),
    ChestLoot::AncientCity => Some(BookDraw::ANCIENT_CITY),
    _ => None,
  }
}

/// Puts the extra book of `loot` into the filled `chest`, when its draw
/// wins one (villager document, 12.3; R573). The draw has a stream of its
/// own, so the ordinary loot is the same with the rebalance on and off.
///
/// # Panics
///
/// When the chest has no free slot, which the table sizes rule out.
fn add_book(
  chest: &mut Container,
  loot: ChestLoot,
  seed: i64,
  at: BlockPos,
  c: &Content,
) {
  let Some(draw) = chest_book(loot) else {
    return;
  };
  let mut rng = Rng::for_block(seed, CHEST_BOOK_SALT, at);
  if let Some(book) = draw.roll(&mut rng, c) {
    let free = (0..chest.len()).find(|&i| chest.slot(i).is_none());
    let i = free.expect("a generated chest has a slot for its book");
    *chest.slot_mut(i) = Some(book);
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
  use crate::arrival::Landing;
  use crate::command::Command;
  use crate::new_land::NewLand;
  use haiku_content::{
    BlockKind, CookingStation, FoodKind, ItemKind, PotionBase, PotionTier,
    PotionType, Profession, RockKind, VillagerType,
  };
  use haiku_core::{Axis, DimensionHeights, Direction};
  use haiku_items::{BrewingStand, Furnace, Hopper, Lectern, TradeList};
  use haiku_player::EffectInstance;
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
      created_ms: None,
      version_history: Vec::new(),
      dimension: haiku_core::DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: haiku_save::StrongholdRecord::new(),
      end: haiku_save::EndRecord::default(),
      dream: haiku_save::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    };
    let layout = SaveLayout::new(dir.join("saves"), dir.join("backups"));
    let save = WorldSave::create(&layout, "world", &level, c)
      .expect("the world folder is new");
    let audio = Rc::new(Audio::silent());
    Session::create(save, level, c, 1, audio).expect("the session opens")
  }

  /// Finishes every chunk of `session` that is ready, with no chunk
  /// budget.
  fn finish_all(session: &mut Session) {
    let centre = session.player_chunk();
    session.finish_ready(centre, &mut ChunkBudget::unlimited());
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

  // R578: this test said that the chest is left empty, since the spec
  // names no items for it [L884]. The owner reported the empty chests, and
  // it has a table of our own now.
  #[test]
  fn r352_a_monster_room_chest_is_filled() {
    let c = Content::get();
    let at = BlockPos::new(5, 20, 9);
    for seed in 0..32 {
      let chest = fill_chest(ChestLoot::MonsterRoom, seed, at, c);
      let filled = (0..chest.len())
        .filter(|&i| chest.slot(i).is_some())
        .count();
      assert!((4..=8).contains(&filled), "seed {seed}: {filled} stacks");
    }
  }

  #[test]
  fn r596_every_stew_of_a_chest_holds_one_effect_of_its_source() {
    let c = Content::get();
    let at = BlockPos::new(5, 20, 9);
    let stew = c.items.id(ItemKind::Food(FoodKind::SuspiciousStew));
    // Suspicious stew document, 6.4: 54.3% and 54.9% of the chests.
    let sources = [
      (ChestLoot::ShipwreckSupply, 6_usize),
      (ChestLoot::AncientCityIceBox, 2),
    ];
    for (loot, kinds) in sources {
      let mut with = 0_u32;
      let mut seen: Vec<StatusEffect> = Vec::new();
      for seed in 0..2_000 {
        let chest = fill_chest(loot, seed, at, c);
        let stews: Vec<&ItemStack> = (0..chest.len())
          .filter_map(|i| chest.slot(i))
          .filter(|stack| stack.item == stew)
          .collect();
        with += u32::from(!stews.is_empty());
        for held in stews.iter().map(|stack| &stack.stew_effects) {
          assert_eq!(held.len(), 1, "{loot:?}, seed {seed}");
          if !seen.contains(&held[0].0) {
            seen.push(held[0].0);
          }
        }
      }
      // 1,085 and 1,099 are expected, with a deviation of 22.
      assert!((950..=1_240).contains(&with), "{loot:?}: {with}");
      assert_eq!(seen.len(), kinds, "{loot:?}: {seen:?}");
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
    let entity = session.block_entities.get(at);
    let c = Content::get();
    // The trade rebalance is on by default, so the chest had its chance at
    // a book (R573).
    let loot = ChestLoot::Mineshaft;
    let expected = filled_entity(loot, 7, at, BlockKind::Chest, c, true);
    assert_eq!(entity, Some(&expected));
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    finish_all(&mut session);
    let entity = session.block_entities.get(at);
    let c = Content::get();
    // The trade rebalance is on by default, so the chest had its chance at
    // a book (R573).
    let loot = ChestLoot::DesertPyramid;
    let expected = filled_entity(loot, 7, at, BlockKind::Chest, c, true);
    assert_eq!(entity, Some(&expected));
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
    finish_all(&mut session);
    let entity = session.block_entities.get(at);
    let c = Content::get();
    // The trade rebalance is on by default, so the chest had its chance at
    // a book (R573).
    let loot = ChestLoot::JungleTemple;
    let expected = filled_entity(loot, 7, at, BlockKind::Chest, c, true);
    assert_eq!(entity, Some(&expected));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The stacks of a chest of the kind `loot` with the trade rebalance on
  /// or off, in slot order.
  fn chest_stacks(
    loot: ChestLoot,
    seed: i64,
    rebalance: bool,
  ) -> Vec<ItemStack> {
    let c = Content::get();
    let at = BlockPos::new(9, 63, 9);
    let kind = BlockKind::Chest;
    match filled_entity(loot, seed, at, kind, c, rebalance) {
      BlockEntity::Chest(chest) => {
        (0..chest.len()).filter_map(|i| chest.slot(i).cloned()).collect()
      }
      other => panic!("a chest is filled, not {other:?}"),
    }
  }

  #[test]
  fn r573_the_rebalance_adds_at_most_one_book_to_five_kinds_of_chest() {
    // Villager document 12.3. The ordinary loot is the same either way.
    use haiku_content::Enchantment;
    let rows = [
      (ChestLoot::Mineshaft, Enchantment::Efficiency),
      (ChestLoot::DesertPyramid, Enchantment::Unbreaking),
      (ChestLoot::JungleTemple, Enchantment::Unbreaking),
      (ChestLoot::PillagerOutpost, Enchantment::QuickCharge),
      (ChestLoot::AncientCity, Enchantment::Mending),
    ];
    for (loot, enchantment) in rows {
      let mut books = 0;
      for seed in 0..400 {
        let plain = chest_stacks(loot, seed, false);
        let mut with = chest_stacks(loot, seed, true);
        if with.len() > plain.len() {
          let book = with.pop().expect("one stack more");
          assert_eq!(book.enchants.len(), 1, "{loot:?}");
          assert_eq!(book.enchants[0].0, enchantment, "{loot:?}");
          books += 1;
        }
        assert_eq!(with, plain, "{loot:?} seed {seed}");
      }
      assert!((1..400).contains(&books), "{loot:?} gave {books} books");
    }
    for seed in 0..40 {
      let loot = ChestLoot::BuriedTreasure;
      let plain = chest_stacks(loot, seed, false);
      assert_eq!(chest_stacks(loot, seed, true), plain);
    }
  }

  /// Summons a villager at (8, 64, 8) and returns it with the trades of a
  /// new Novice cleric of the plains, which it does not have yet (R574).
  fn villager_and_trades(session: &mut Session) -> (EntityId, TradeList) {
    let id = session
      .entities
      .summon(
        MobKind::Villager,
        Vec3::new(8.5, 64.0, 8.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let list = TradeList::new(
      Profession::Cleric,
      VillagerType::Plains,
      session.world.rules.trade_switches(),
      Content::get(),
      &mut session.rng,
    );
    (id, list)
  }

  /// Gives the villager `id` the profession of `list` with its offers, as
  /// a job site does (R574).
  fn employ(session: &mut Session, id: EntityId, list: TradeList) {
    match session.entities.get_mut(id).map(|e| &mut e.kind) {
      Some(EntityKind::Mob(mob)) => mob.set_trades(list),
      _ => panic!("the villager is in the store"),
    }
  }

  #[test]
  fn r573_a_villager_trades_by_the_switches_and_keeps_its_offers() {
    // Villager document, section 2 and test 24: a flip of a switch leaves
    // the offers that exist alone. The offers are drawn at the job site
    // since R574, so the test gives them.
    let dir = scratch("r573_switches");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    employ(&mut session, villager, list.clone());
    for rebalance in [true, false] {
      session.world.rules.trade_rebalance = rebalance;
      assert!(session.open_trade(villager), "a villager takes the use");
      let menu = session.player.menu.as_ref().expect("the screen opens");
      let visit = menu.trade_visit().expect("a trading menu");
      assert_eq!(visit.terms.switches.rebalance, rebalance);
      assert_eq!(visit.list, list, "the flip changed no offer");
      session.close_menu();
      assert!(session.player.menu.is_none());
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r575_the_prices_go_by_what_the_villager_thinks_of_the_player() {
    // Villager document 9.1 and 10.3: two trades raise the business by 4,
    // and one blow brings an anger of 25. Both count from the next opening
    // of the screen on.
    let dir = scratch("r575_prices");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    employ(&mut session, villager, list.clone());
    let reputation = |session: &mut Session, id: EntityId| {
      assert!(session.open_trade(id), "a villager takes the use");
      let menu = session.player.menu.as_ref().expect("the screen opens");
      let visit = menu.trade_visit().expect("a trading menu");
      visit.terms.reputation
    };
    assert_eq!(reputation(&mut session, villager), 0);
    session.close_menu();
    let now = session.world.game_time;
    assert!(session.entities.end_trade(villager, list, 4, now));
    assert_eq!(reputation(&mut session, villager), 4);
    session.close_menu();
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = mob_context(
      &mut session.world,
      &mut session.player,
      &ticking,
      &ticking,
      &mut session.rng,
    );
    let blow = haiku_content::DamageSource::new(
      haiku_content::DamageType::PlayerAttack,
    )
    .by(EntityId::PLAYER, true);
    let hurt = session.entities.hurt(villager, &blow, 1.0, &mut ctx);
    assert!(hurt.is_some(), "the blow lands");
    // It panics now and opens no screen (13.1; R576). A villager that has
    // just been loaded is calm, and remembers the blow.
    assert!(session.open_trade(villager), "a villager takes the use");
    assert!(session.player.menu.is_none(), "it runs");
    let blob = session.entities.take_chunk(ticking[0]);
    let mut read = haiku_content::DecodeContext::new(Content::get());
    let loaded = session.entities.load_chunk(&blob, &mut read);
    loaded.expect("the blob decodes");
    let back = session.entities.ids()[0];
    assert_eq!(reputation(&mut session, back), 4 - 25);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r575_the_hero_of_the_village_pays_less() {
    // Villager document 10.3: H goes by the level of the effect.
    let dir = scratch("r575_hero");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    employ(&mut session, villager, list);
    for level in [0_u8, 1, 5] {
      if let Some(amplifier) = level.checked_sub(1) {
        let effect = StatusEffect::HeroOfTheVillage;
        let hero = EffectInstance::timed(effect, amplifier, 9_000);
        session.player.effects.add(hero);
      }
      assert!(session.open_trade(villager), "a villager takes the use");
      let menu = session.player.menu.as_ref().expect("the screen opens");
      let visit = menu.trade_visit().expect("a trading menu");
      assert_eq!(visit.terms.hero_level, level);
      session.close_menu();
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r574_a_villager_without_a_job_opens_no_screen() {
    // Villager document 10.1: unemployed villagers do not trade. A lectern
    // next to it gives no job at a distance: it has to walk there.
    let dir = scratch("r574_jobless");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    put_block(&mut session, BlockPos::new(9, 64, 8), BlockKind::Lectern);
    assert!(session.open_trade(villager), "it takes the use all the same");
    assert!(session.player.menu.is_none());
    assert!(!session.entities.set_trades(villager, list.clone()));
    employ(&mut session, villager, list);
    assert!(session.open_trade(villager));
    assert!(session.player.menu.is_some());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r574_the_mark_of_a_sleeper_that_is_gone_does_not_bar_the_bed() {
    // A villager that a command removed in its sleep leaves its bed marked
    // as occupied. The use of the bed by the player clears that.
    let mut session = r503_session_before_a_wall("r574_bed");
    let c = Content::get();
    // A bed faces north by default: its head is north of its foot.
    let (foot, bed) = (BlockPos::new(1, 64, 3), BlockPos::new(1, 64, 2));
    let kind = BlockKind::Bed(haiku_content::DyeColor::Red);
    let half = c.blocks.default_state(kind);
    let head = c.blocks.with_value(half, PropertyKey::BedPart, 1);
    let taken = c.blocks.with_value(head, PropertyKey::Occupied, 1);
    for (cell, state) in [(foot, half), (bed, taken)] {
      session
        .world
        .set_block(cell, state, SetBlockFlags::RAW)
        .expect("the bed lies in a loaded chunk");
    }
    session.world.clock.set(18_000);
    session.sleep_in(bed);
    let sleep = session.player.sleep;
    assert_eq!(sleep, SleepState::Asleep { bed, ticks: 0 });
  }

  // R578: it was placed empty until the monster room had a loot table.
  #[test]
  fn r352_a_pending_monster_room_chest_is_placed_filled() {
    let dir = scratch("monster_room");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    decorated_nine(&mut session, centre);
    let at = BlockPos::new(5, 20, 9);
    session
      .pending_chests
      .insert(centre, vec![(at, ChestLoot::MonsterRoom)]);
    finish_all(&mut session);
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::MonsterRoom, 7, at, c);
    assert_ne!(expected, Container::new(CHEST_SLOTS), "it has loot");
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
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
    finish_all(&mut session);
    let entity = session.block_entities.get(at);
    let c = Content::get();
    let expected = fill_chest(ChestLoot::BuriedTreasure, 7, at, c);
    assert_eq!(entity, Some(&BlockEntity::Chest(expected)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The contents of a chest of a great End ship with the stock `stock`.
  fn ship_chest(stock: ShipStock, seed: i64) -> Container {
    let at = BlockPos::new(5, 64, 9);
    fill_chest(ChestLoot::Ship(stock), seed, at, Content::get())
  }

  #[test]
  fn r600_a_chest_of_a_ship_holds_its_fixed_stock_in_every_world() {
    let c = Content::get();
    for stock in [
      ShipStock::Fruit,
      ShipStock::WornWings,
      ShipStock::GardenHalf,
      ShipStock::HouseGear,
    ] {
      let chest = ship_chest(stock, 7);
      assert_eq!(chest, ship_chest(stock, 8), "{stock:?} is not rolled");
      let mut left = chest.len();
      for (slot, stack) in fixed_stock(stock, c) {
        assert_eq!(chest.slot(slot), Some(&stack), "{stock:?} slot {slot}");
        left -= 1;
      }
      let bare = (0..chest.len()).filter(|&i| chest.slot(i).is_none());
      assert_eq!(bare.count(), left, "{stock:?} has nothing else");
    }
  }

  #[test]
  fn r600_the_chest_beside_the_map_is_rolled_and_has_no_elytra() {
    let c = Content::get();
    let first = ship_chest(ShipStock::Chart, 0);
    let mut others = 0;
    for seed in 0..64 {
      let chest = ship_chest(ShipStock::Chart, seed);
      let stacks: Vec<&ItemStack> =
        (0..chest.len()).filter_map(|i| chest.slot(i)).collect();
      assert!(!stacks.is_empty(), "seed {seed}");
      let wings = stacks.iter().any(|s| s.def(c).kind == ItemKind::Elytra);
      assert!(!wings, "seed {seed} has an Elytra");
      others += i32::from(chest != first);
    }
    assert!(others > 40, "only {others} of 64 worlds differ");
  }

  /// A session whose nine chunks round the origin are decorated, with the
  /// block `kind` at `at` and `stock` waiting for it.
  fn ship_stock_at(
    dir: &std::path::Path,
    (at, kind): (BlockPos, BlockKind),
    stock: ShipStock,
  ) -> Session {
    let mut session = empty_session(dir);
    let centre = at.chunk();
    decorated_nine(&mut session, centre);
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let loot = ChestLoot::Ship(stock);
    session.pending_chests.insert(centre, vec![(at, loot)]);
    session
  }

  #[test]
  fn r600_a_barrel_gets_its_stock_and_a_lectern_its_book() {
    let dir = scratch("ship_stock");
    let at = BlockPos::new(5, 64, 9);
    let barrel = (at, BlockKind::Barrel);
    let mut session = ship_stock_at(&dir, barrel, ShipStock::Stores);
    finish_all(&mut session);
    let want = fill_chest(
      ChestLoot::Ship(ShipStock::Stores),
      7,
      at,
      Content::get(),
    );
    let entity = session.block_entities.get(at);
    assert_eq!(entity, Some(&BlockEntity::Chest(want)));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    let dir = scratch("ship_lectern");
    let lectern = (at, BlockKind::Lectern);
    let mut session = ship_stock_at(&dir, lectern, ShipStock::ShipBook);
    finish_all(&mut session);
    let book = BlockEntity::Lectern(Lectern {
      book: Some(BookId::ToSteerHer),
      fixed: false,
    });
    assert_eq!(session.block_entities.get(at), Some(&book));
    assert!(session.pending_chests.is_empty(), "nothing is left");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  #[should_panic(expected = "which holds nothing")]
  fn r600_a_chest_is_never_made_in_a_cell_without_a_container() {
    let dir = scratch("ship_nothing");
    let air = (BlockPos::new(5, 64, 9), BlockKind::Air);
    let mut session = ship_stock_at(&dir, air, ShipStock::Fruit);
    finish_all(&mut session);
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
    finish_all(&mut session);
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
    // The throw and the glass (R732).
    assert!(session.sound_count >= 2, "{} sounds", session.sound_count);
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
      lasts: false,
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

  /// Puts a comparator at `reader` and a barrel with a stick in it at the
  /// cell east of it, which the comparator reads, both on stone.
  fn barrel_with_reader(session: &mut Session, reader: BlockPos) {
    let c = Content::get();
    let barrel = reader.offset(Direction::East);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let plain = c.blocks.default_state(BlockKind::Comparator);
    // It faces west (index 3), so its rear is the cell east of it.
    let west = c.blocks.with_value(plain, PropertyKey::HorizontalFacing, 3);
    let cells = [
      (reader.offset(Direction::Down), stone),
      (barrel.offset(Direction::Down), stone),
      (reader, west),
      (barrel, c.blocks.default_state(BlockKind::Barrel)),
    ];
    // Written raw, so that nothing but the tick queues the comparator.
    for (cell, state) in cells {
      session
        .world
        .set_block(cell, state, SetBlockFlags::RAW)
        .expect("the cell is loaded");
    }
    let mut slots = Container::new(27);
    *slots.slot_mut(0) = Some(ItemStack::of(ItemKind::Stick, 1, c));
    session.block_entities.insert(barrel, BlockEntity::Chest(slots));
  }

  #[test]
  fn r584_a_ticking_comparator_reads_a_barrel_in_the_next_chunk() {
    let c = Content::get();
    let dir = scratch("reader_border");
    let mut session = empty_session(&dir);
    session.render_distance = 1;
    session.simulation_distance = 1;
    for x in -1..=3 {
      for z in -1..=1 {
        put_chunk(&mut session, x, z, ChunkStatus::Full);
      }
    }
    hold_missing(&mut session);
    // Chunk 1 is the last that ticks. Its last column is x 31, and the
    // barrel stands in chunk 2. The second pair lies one chunk further out.
    let near = BlockPos::new(31, 64, 8);
    let far = BlockPos::new(47, 64, 8);
    barrel_with_reader(&mut session, near);
    barrel_with_reader(&mut session, far);
    for _ in 0..4 {
      session
        .tick(&PlayerInput::default())
        .expect("the tick runs");
    }
    let power = |at: BlockPos| {
      let state = session.world.block(at).expect("the cell is loaded");
      c.blocks.value(state, PropertyKey::Power)
    };
    assert_eq!(power(near), Some(1), "one stick in a barrel reads 1");
    assert_eq!(power(far), Some(0), "its chunk does not tick");
    let waiting = session.world.scheduled_in(ChunkPos::new(2, 0));
    assert!(waiting.is_empty(), "nobody looked at it: {waiting:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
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

  /// Gives the hopper at `pos` a store holding `stack` in its first slot
  /// (R547).
  fn hopper_holding(session: &mut Session, pos: BlockPos, stack: ItemStack) {
    let mut hopper = Hopper::new();
    *hopper.store_mut().slot_mut(0) = Some(stack);
    session.block_entities.remove(pos);
    session
      .block_entities
      .insert(pos, BlockEntity::Hopper(hopper));
  }

  #[test]
  fn r547_a_hopper_above_a_stand_fills_its_ingredient_slot_only() {
    let dir = scratch("hopper_stand_above");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 65, 4);
    let stand = BlockPos::new(4, 64, 4);
    put_hopper(&mut session, hop, 0);
    put_block(&mut session, stand, BlockKind::BrewingStand);
    hopper_holding(&mut session, hop, ItemStack::of(ItemKind::Sugar, 2, c));
    run_hopper_ticks(&mut session, 1);
    let Some(BlockEntity::BrewingStand(entry)) =
      session.block_entities.get(stand)
    else {
      panic!("the stand got its entry");
    };
    assert_eq!(entry.ingredient.as_ref().map(|s| s.count), Some(1));
    assert_eq!(store_total(&session, hop), 1, "one item left above");
    // A potion bottle does not go in from above.
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let bottle =
      ItemStack::of(ItemKind::Potion, 1, c).with_potion(water, c);
    hopper_holding(&mut session, hop, bottle);
    run_hopper_ticks(&mut session, 20);
    assert_eq!(store_total(&session, hop), 1, "refused from above");
  }

  #[test]
  fn r547_a_hopper_beside_a_stand_fills_bottles_and_fuel_not_ingredients() {
    let dir = scratch("hopper_stand_side");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    let stand = BlockPos::new(4, 64, 3);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, stand, BlockKind::BrewingStand);
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let bottle =
      ItemStack::of(ItemKind::Potion, 1, c).with_potion(water, c);
    hopper_holding(&mut session, hop, bottle);
    run_hopper_ticks(&mut session, 1);
    let held = |session: &Session| match session.block_entities.get(stand) {
      Some(BlockEntity::BrewingStand(entry)) => entry.clone(),
      _ => panic!("the stand got its entry"),
    };
    assert!(held(&session).bottles[0].is_some(), "the bottle went in");
    hopper_holding(&mut session, hop, ItemStack::of(ItemKind::Sugar, 1, c));
    run_hopper_ticks(&mut session, 20);
    assert!(held(&session).ingredient.is_none(), "not from the side");
    assert_eq!(store_total(&session, hop), 1);
    let powder = ItemStack::of(ItemKind::BlazePowder, 1, c);
    hopper_holding(&mut session, hop, powder);
    run_hopper_ticks(&mut session, 20);
    assert!(held(&session).fuel.is_some(), "the fuel went in");
  }

  #[test]
  fn r547_a_hopper_below_a_stand_takes_its_bottles() {
    let dir = scratch("hopper_stand_below");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    let stand = BlockPos::new(4, 65, 4);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, stand, BlockKind::BrewingStand);
    let water = PotionType::new(PotionBase::Water, PotionTier::Normal);
    let mut entry = BrewingStand::new();
    let bottle =
      ItemStack::of(ItemKind::Potion, 1, c).with_potion(water, c);
    entry.bottles[0] = Some(bottle);
    entry.fuel = Some(ItemStack::of(ItemKind::BlazePowder, 3, c));
    session
      .block_entities
      .insert(stand, BlockEntity::BrewingStand(Box::new(entry)));
    run_hopper_ticks(&mut session, 1);
    assert_eq!(store_total(&session, hop), 1, "the bottle came down");
    run_hopper_ticks(&mut session, 40);
    assert_eq!(store_total(&session, hop), 1, "the fuel is not taken");
  }

  #[test]
  fn r549_a_refused_item_makes_no_entry_on_the_stand() {
    let dir = scratch("hopper_stand_refused");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let hop = BlockPos::new(4, 64, 4);
    let stand = BlockPos::new(4, 64, 3);
    put_hopper(&mut session, hop, 1);
    put_block(&mut session, stand, BlockKind::BrewingStand);
    // A stick is no bottle and no fuel: the stand beside takes none.
    hopper_holding(&mut session, hop, ItemStack::of(ItemKind::Stick, 1, c));
    run_hopper_ticks(&mut session, 20);
    assert!(
      session.block_entities.get(stand).is_none(),
      "a refused item makes no entry"
    );
    assert_eq!(store_total(&session, hop), 1, "the stick stays");
    assert_eq!(cooldown_of(&session, hop), 0, "no transfer, no wait");
    // An item the stand takes makes the entry.
    let powder = ItemStack::of(ItemKind::BlazePowder, 1, c);
    hopper_holding(&mut session, hop, powder);
    run_hopper_ticks(&mut session, 1);
    let Some(BlockEntity::BrewingStand(entry)) =
      session.block_entities.get(stand)
    else {
      panic!("an item that is taken makes the entry");
    };
    assert_eq!(entry.fuel.as_ref().map(|s| s.count), Some(1));
  }

  #[test]
  fn r578_a_furnace_and_a_stand_tick_only_in_a_ticking_chunk() {
    // Both steps ask for the kind before they look for the chunk, so that
    // the many chests and spawners of the monster rooms cost little. What
    // ticks is the same as before.
    let dir = scratch("ticking_stations");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let mut furnace = Furnace::new(CookingStation::Furnace);
    furnace.input = Some(ItemStack::of(ItemKind::RawIron, 1, c));
    furnace.fuel = Some(ItemStack::of(ItemKind::Coal, 1, c));
    let mut stand = BrewingStand::new();
    stand.fuel = Some(ItemStack::of(ItemKind::BlazePowder, 1, c));
    let furnace = BlockEntity::Furnace(Box::new(furnace));
    let stand = BlockEntity::BrewingStand(Box::new(stand));
    let chest = BlockEntity::Chest(Container::new(CHEST_SLOTS));
    // X 4 lies in the ticking chunk, and X 20 in the one beside it.
    for x in [4, 20] {
      for (z, kind, entity) in [
        (4, BlockKind::Furnace, &furnace),
        (8, BlockKind::BrewingStand, &stand),
        (12, BlockKind::Chest, &chest),
      ] {
        let at = BlockPos::new(x, 64, z);
        put_block(&mut session, at, kind);
        session.block_entities.insert(at, entity.clone());
      }
    }
    let ticking = [ChunkPos::new(0, 0)];
    session.tick_furnaces(&ticking);
    session.tick_brewing_stands(&ticking);
    let held = |x: i32, z: i32| {
      session.block_entities.get(BlockPos::new(x, 64, z))
    };
    let Some(BlockEntity::Furnace(lit)) = held(4, 4) else {
      panic!("the furnace is gone");
    };
    assert!(lit.burn_left > 0, "the furnace does not burn");
    let Some(BlockEntity::BrewingStand(fuelled)) = held(4, 8) else {
      panic!("the stand is gone");
    };
    assert!(fuelled.fuel_uses > 0, "the stand took no fuel");
    assert_eq!(held(20, 4), Some(&furnace), "a furnace out of range");
    assert_eq!(held(20, 8), Some(&stand), "a stand out of range");
    for x in [4, 20] {
      assert_eq!(held(x, 12), Some(&chest), "the chest at X {x}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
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
  fn regression_a_held_apple_is_eaten_while_hunger_is_below_full() {
    // The owner reported on 2026-12-03 that food could not be eaten while
    // the hunger bar was not full. The press starts the meal, and the held
    // button carries it through its eating time (Spec 9.3.5).
    let dir = scratch("regression_eat");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let apple = haiku_content::FoodKind::Apple;
    let held = ItemStack::of(ItemKind::Food(apple), 2, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    session.player.food.level = 10;
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    let hold = PlayerInput {
      use_held: true,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
    for _ in 1..60 {
      session.tick(&hold).expect("the tick runs");
    }
    let level = session.player.food.level;
    assert!(level > 10, "hunger stayed at {level} after a held meal");
    let left = session
      .player
      .inventory
      .hand(Hand::Main)
      .map_or(0, |s| s.count);
    assert_eq!(left, 1, "one apple is eaten");
  }

  #[test]
  fn releasing_the_use_button_cancels_the_meal() {
    // Releasing the button ends the meal at once, so no food is eaten after
    // the release. The press and three held ticks run first.
    let dir = scratch("release_cancels");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let apple = haiku_content::FoodKind::Apple;
    let held = ItemStack::of(ItemKind::Food(apple), 2, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    session.player.food.level = 10;
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    let hold = PlayerInput {
      use_held: true,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
    for _ in 1..4 {
      session.tick(&hold).expect("the tick runs");
    }
    for _ in 4..60 {
      session.tick(&PlayerInput::default()).expect("the tick runs");
    }
    let level = session.player.food.level;
    assert_eq!(level, 10, "a released meal raised hunger to {level}");
    let left = session
      .player
      .inventory
      .hand(Hand::Main)
      .map_or(0, |s| s.count);
    assert_eq!(left, 2, "a released meal used an apple");
  }

  #[test]
  fn a_press_on_a_block_places_it_and_starts_no_meal() {
    // The press edge places the held stone on the wall in view (R168).
    // Stone is not food, so the press starts no meal either.
    let dir = scratch("press_places");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let stone = BlockKind::Rock(RockKind::Stone);
    for x in 0..=1 {
      for z in 0..=3 {
        put_block(&mut session, BlockPos::new(x, 63, z), stone);
      }
    }
    put_block(&mut session, BlockPos::new(0, 65, 3), stone);
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    let c = Content::get();
    let held = ItemStack::of(ItemKind::Block(stone), 2, c);
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
    let state = session
      .world
      .block(BlockPos::new(0, 65, 2))
      .expect("the cell lies in a loaded chunk");
    assert_eq!(c.blocks.kind_of(state), stone, "the press placed no stone");
    let left = session
      .player
      .inventory
      .hand(Hand::Main)
      .map_or(0, |s| s.count);
    assert_eq!(left, 1, "one stone is used");
    assert!(session.player.using.is_none(), "the press started a meal");
  }

  /// A session with a stone wall in view of the player, as in
  /// `a_press_on_a_block_places_it_and_starts_no_meal`: a press on the
  /// wall places a block at (0, 65, 2).
  fn r503_session_before_a_wall(tag: &str) -> Session {
    let dir = scratch(tag);
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let stone = BlockKind::Rock(RockKind::Stone);
    for x in 0..=1 {
      for z in 0..=3 {
        put_block(&mut session, BlockPos::new(x, 63, z), stone);
      }
    }
    put_block(&mut session, BlockPos::new(0, 65, 3), stone);
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    session
  }

  /// Whether the cell that a press on the wall of
  /// `r503_session_before_a_wall` fills holds stone.
  fn r503_wall_cell_is_stone(session: &Session) -> bool {
    let state = session
      .world
      .block(BlockPos::new(0, 65, 2))
      .expect("the cell lies in a loaded chunk");
    let stone = BlockKind::Rock(RockKind::Stone);
    Content::get().blocks.kind_of(state) == stone
  }

  /// The number of items in `hand` of the player of `session`.
  fn r503_count(session: &Session, hand: Hand) -> u8 {
    session.player.inventory.hand(hand).map_or(0, |s| s.count)
  }

  /// Presses the use button and holds it for 60 ticks in all.
  fn r503_press_and_hold(session: &mut Session) {
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    let hold = PlayerInput {
      use_held: true,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
    for _ in 1..60 {
      session.tick(&hold).expect("the tick runs");
    }
  }

  /// Ticks `session` with no input until the player stands on the
  /// ground.
  fn r523_settle(session: &mut Session) {
    for _ in 0..40 {
      session.tick(&PlayerInput::default()).expect("the tick runs");
    }
    assert!(session.player.body.on_ground, "the player has landed");
  }

  #[test]
  fn r523_a_meal_sounds_its_bites_and_ends_with_a_burp() {
    // Cooked beef takes 32 ticks. The use shows 1 to 31 ticks on the 31
    // ticks before the one that ends the meal, so every fourth of them
    // is a bite that is heard: 7 bites. The tick that ends the meal
    // plays the burp.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r523_meal");
    r523_settle(&mut session);
    let beef = ItemKind::Food(FoodKind::CookedBeef);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(beef, 1, c));
    session.player.food.level = 10;
    assert_eq!(session.sound_count, 0, "no sound before the meal");
    r503_press_and_hold(&mut session);
    assert_eq!(r503_count(&session, Hand::Main), 0, "the beef is eaten");
    assert_eq!(session.sound_count, 8, "7 bites and the burp");
  }

  #[test]
  fn r523_mining_sounds_its_strikes_and_the_break_and_a_place_sounds() {
    // A wooden pickaxe breaks stone 23 ticks of progress after the tick
    // that starts the break. Every fourth tick of progress is a strike
    // that is heard (4, 8, 12, 16 and 20), and the break is one sound
    // more.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r523_mine");
    r523_settle(&mut session);
    let wall = BlockPos::new(0, 65, 3);
    use haiku_content::{ToolKind, ToolMaterial};
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(pick, 1, c));
    let mine = PlayerInput {
      mine: true,
      ..PlayerInput::default()
    };
    let air = Content::get().blocks.default_state(BlockKind::Air);
    let mut ticks = 0;
    while session.world.block(wall) != Some(air) {
      session.tick(&mine).expect("the tick runs");
      ticks += 1;
      assert!(ticks < 100, "the wall did not break");
    }
    assert_eq!(ticks, 24, "the start tick and 23 ticks of progress");
    assert_eq!(session.sound_count, 6, "5 strikes and the break");
    // A placed block is one sound.
    let stone = BlockKind::Rock(RockKind::Stone);
    put_block(&mut session, wall, stone);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Block(stone), 1, c));
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    session.tick(&press).expect("the tick runs");
    assert!(r503_wall_cell_is_stone(&session), "the block was placed");
    assert_eq!(session.sound_count, 7, "the place");
  }

  #[test]
  fn r523_a_hurt_is_heard_once_and_healing_is_silent() {
    let mut session = r503_session_before_a_wall("r523_hurt");
    r523_settle(&mut session);
    let idle = PlayerInput::default();
    session.player.health -= 3.0;
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 1, "the hurt");
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 1, "no new hurt, no new sound");
    session.player.health += 2.0;
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 1, "healing is silent");
  }

  #[test]
  fn r612_a_press_on_a_chest_and_on_a_door_is_heard_in_its_tick() {
    let mut session = r503_session_before_a_wall("r612_press");
    r523_settle(&mut session);
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    let idle = PlayerInput::default();
    let wall = BlockPos::new(0, 65, 3);
    put_block(&mut session, wall, BlockKind::Chest);
    session.tick(&press).expect("the tick runs");
    assert!(session.player.menu.is_some(), "the chest opens");
    assert_eq!(session.sound_count, 1, "its lid");
    session.tick(&idle).expect("the tick runs");
    session.close_menu();
    assert_eq!(session.sound_count, 2, "it shuts");
    // An oak door takes its place, with the lower half in the cell below.
    let blocks = &Content::get().blocks;
    let oak = haiku_content::WoodType::Oak;
    let low = blocks.default_state(BlockKind::WoodDoor(oak));
    let half = haiku_content::DoubleBlockHalf::Upper.index();
    let top = blocks.with_value(low, PropertyKey::DoubleBlockHalf, half);
    for (at, state) in [(wall.offset(Direction::Down), low), (wall, top)] {
      session
        .world
        .set_block(at, state, SetBlockFlags::LIGHT)
        .expect("the cell is in a loaded chunk");
    }
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 2, "a door that is put there");
    session.tick(&press).expect("the tick runs");
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 3, "the press opens both halves once");
    // A villager uses the same call.
    assert!(session.world.use_switch(wall), "the door takes the use");
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 4, "it shuts");
  }

  #[test]
  fn r580_a_pop_plays_the_own_sound_or_that_of_its_animation() {
    use crate::totem_op::TotemOp;
    use haiku_player::{
      TotemAnimation, TotemFrames, TotemLibrary, TotemTrack,
    };
    let mut session = empty_session(&scratch("r580_sounds"));
    let play = TotemOp::Play(None);
    session.totem_command(play.clone()).expect("it plays");
    assert_eq!(session.sound_count, 1, "the game's own sound");
    let frames = TotemFrames::Files(Vec::new());
    let mut animation = TotemAnimation::new("a", frames);
    animation.tracks.push(TotemTrack {
      file: std::path::PathBuf::from("no/such/clip.ogg"),
      volume: 1.0,
      pitch: 1.0,
      weight: 1,
    });
    let library = TotemLibrary::new(vec![animation], Vec::new());
    session.set_totem_library(Rc::new(library), "");
    assert!(session.totem_views(0.0).is_empty(), "the old pop ended");
    session.totem_command(play).expect("it plays");
    assert_eq!(session.sound_count, 2, "only the clip of the pack");
  }

  /// Swings once, and returns whether the swing struck the creature `id`.
  fn r572_strikes(session: &mut Session, id: EntityId) -> bool {
    let swing = PlayerInput {
      attack: true,
      ..PlayerInput::default()
    };
    let events = session.tick_player(&swing, &[]);
    events.iter().any(|event| {
      matches!(
        event,
        PlayerEvent::Attacked { target, .. } if *target == id
      )
    })
  }

  #[test]
  fn r572_a_swing_stops_at_the_block_before_a_creature() {
    // The skeleton stands 1.7 blocks from the eye, within the reach of 3.
    // A zombie may be a baby, which the level look would pass over.
    let mut session = r503_session_before_a_wall("r572_swing");
    let skeleton = session
      .entities
      .summon(
        MobKind::Skeleton,
        Vec3::new(0.5, 64.0, 2.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let strikes = |s: &mut Session| r572_strikes(s, skeleton);
    assert!(strikes(&mut session), "one in the open is struck");
    // A block at the height of the eye, between the two.
    let wall = BlockPos::new(0, 65, 1);
    put_block(&mut session, wall, BlockKind::Rock(RockKind::Stone));
    assert!(!strikes(&mut session), "it is struck through the wall");
    // A sleeper strikes nothing, whatever lies under his crosshair.
    put_block(&mut session, wall, BlockKind::Air);
    session.player.sleep = SleepState::Asleep {
      bed: BlockPos::new(0, 64, 0),
      ticks: 0,
    };
    assert!(!strikes(&mut session), "a sleeper strikes");
  }

  #[test]
  fn r586_a_swing_follows_the_look_of_its_own_tick() {
    // The skeleton stands as in the test above. The player looked west in
    // the last tick, and has turned to it since.
    let mut session = r503_session_before_a_wall("r586_swing");
    let skeleton = session
      .entities
      .summon(
        MobKind::Skeleton,
        Vec3::new(0.5, 64.0, 2.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    session.player.body.yaw = 90.0;
    assert!(r572_strikes(&mut session, skeleton), "it is under the cross");
    // And he strikes nothing once he has turned away from it.
    let away = PlayerInput {
      attack: true,
      yaw: 90.0,
      ..PlayerInput::default()
    };
    let events = session.tick_player(&away, &[]);
    let struck = |event: &PlayerEvent| {
      matches!(event, PlayerEvent::Attacked { .. })
    };
    assert!(!events.iter().any(struck), "it was under the cross before");
  }

  #[test]
  fn r572_a_creative_swing_stops_at_a_pane_beyond_the_block_reach() {
    // [L4535]: blocks are in reach to 4.5, creatures in Creative to 5.0.
    // The skeleton's box starts 4.9 from the eye, and the post of the
    // pane between the two at 4.625.
    let mut session = r503_session_before_a_wall("r572_creative");
    put_block(&mut session, BlockPos::new(0, 65, 3), BlockKind::Air);
    session.player.set_game_mode(GameMode::Creative);
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.75);
    let skeleton = session
      .entities
      .summon(
        MobKind::Skeleton,
        Vec3::new(0.5, 64.0, 5.95),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    assert!(r572_strikes(&mut session, skeleton), "it is in reach");
    let pane = BlockPos::new(0, 65, 5);
    put_block(&mut session, pane, BlockKind::GlassPane);
    assert!(!r572_strikes(&mut session, skeleton), "struck through it");
  }

  #[test]
  fn r572_a_spectator_uses_nothing_on_a_creature() {
    // [L4177]: he "cannot interact with blocks or items". Before R572 the
    // cow took his wheat.
    let mut session = r503_session_before_a_wall("r572_spectator");
    session
      .entities
      .summon(
        MobKind::Cow,
        Vec3::new(0.5, 64.0, 2.0),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let wheat = ItemStack::of(ItemKind::Wheat, 2, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(wheat);
    // The look meets the cow, which is lower than the eye.
    session.player.body.pitch = 40.0;
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      pitch: 40.0,
      ..PlayerInput::default()
    };
    for (mode, left) in [(GameMode::Spectator, 2), (GameMode::Survival, 1)] {
      session.player.set_game_mode(mode);
      session.tick_player(&press, &[]);
      assert_eq!(r503_count(&session, Hand::Main), left, "{mode:?}");
    }
  }

  /// A session with a mooshroom two steps before the player, who looks down
  /// at it and past it to the ground at (0, 63, 2), and its id (R596).
  fn r596_mooshroom_ahead(tag: &str) -> (Session, EntityId) {
    let mut session = r503_session_before_a_wall(tag);
    let id = session
      .entities
      .summon(
        MobKind::Mooshroom,
        Vec3::new(0.5, 64.0, 2.0),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    session.player.body.pitch = 40.0;
    (session, id)
  }

  #[test]
  fn r596_the_click_that_fills_a_bowl_does_not_begin_to_eat_the_stew() {
    let (mut session, _) = r596_mooshroom_ahead("r596_bowl");
    session.player.food.level = 10;
    let bowl = ItemStack::of(ItemKind::Bowl, 1, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(bowl);
    let input = |use_item: bool, use_held: bool| PlayerInput {
      use_item,
      use_held,
      pitch: 40.0,
      ..PlayerInput::default()
    };
    session.tick_player(&input(true, true), &[]);
    let stew = session.player.inventory.hand(Hand::Main);
    let kind = stew.map(|stew| stew.def(Content::get()).kind);
    assert_eq!(kind, Some(ItemKind::Food(FoodKind::MushroomStew)));
    for tick in 0..5 {
      session.tick_player(&input(false, true), &[]);
      assert!(session.player.using.is_none(), "tick {tick} of the hold");
    }
    // Released and pressed again, the button eats: the mooshroom takes no
    // stew.
    session.tick_player(&input(false, false), &[]);
    session.tick_player(&input(true, true), &[]);
    assert!(session.player.using.is_some());
  }

  #[test]
  fn r596_a_refused_flower_is_neither_used_up_nor_planted() {
    // Stew document 6.2: "The flower is kept" (V). The look goes on past
    // the mooshroom to grass, where a flower can stand.
    let (mut session, id) = r596_mooshroom_ahead("r596_refused");
    let ground = BlockPos::new(0, 63, 2);
    put_block(&mut session, ground, BlockKind::GrassBlock);
    let wear = |session: &mut Session, coat: haiku_content::Coat| {
      let entity = session.entities.get_mut(id).expect("in the store");
      let EntityKind::Mob(mob) = &mut entity.kind else {
        panic!("a mooshroom is a creature");
      };
      mob.set_coat(coat);
    };
    wear(&mut session, haiku_content::Coat::Brown);
    let allium = BlockKind::Flower(haiku_content::SmallFlower::Allium);
    let held = ItemStack::of(ItemKind::Block(allium), 3, Content::get());
    *session.player.inventory.hand_mut(Hand::Main) = Some(held);
    let press = PlayerInput {
      use_item: true,
      use_held: true,
      pitch: 40.0,
      ..PlayerInput::default()
    };
    let planted = |session: &Session| {
      let cell = session.world.block(ground.add(0, 1, 0));
      let state = cell.expect("the cell lies in a loaded chunk");
      Content::get().blocks.kind_of(state) == allium
    };
    // The first is eaten, and the second refused.
    for press_number in 1..=2 {
      session.tick_player(&press, &[]);
      let left = r503_count(&session, Hand::Main);
      assert_eq!(left, 2, "press {press_number}");
      assert!(!planted(&session), "press {press_number}");
    }
    // A red one ignores it, so the same press plants it.
    wear(&mut session, haiku_content::Coat::Temperate);
    session.tick_player(&press, &[]);
    assert_eq!(r503_count(&session, Hand::Main), 1);
    assert!(planted(&session));
  }

  #[test]
  fn r572_a_teleport_gets_the_sleeper_up_and_frees_his_bed() {
    // The bed's chunk unloads after a far teleport, so the bed is freed
    // before it. Before R572 the next night skip panicked on it.
    let mut session = r503_session_before_a_wall("r572_teleport");
    let c = Content::get();
    // A bed faces north by default: its head is north of its foot.
    let (foot, bed) = (BlockPos::new(1, 64, 3), BlockPos::new(1, 64, 2));
    let kind = BlockKind::Bed(haiku_content::DyeColor::Red);
    let half = c.blocks.default_state(kind);
    let head = c.blocks.with_value(half, PropertyKey::BedPart, 1);
    let taken = c.blocks.with_value(head, PropertyKey::Occupied, 1);
    for (cell, state) in [(foot, half), (bed, taken)] {
      session
        .world
        .set_block(cell, state, SetBlockFlags::RAW)
        .expect("the bed lies in a loaded chunk");
    }
    session.player.sleep = SleepState::Asleep { bed, ticks: 50 };
    session.level.commands_allowed = true;
    Command::parse("tp 3000 64 0", c)
      .expect("the line is a command")
      .execute(&mut session)
      .expect("the player is teleported");
    let state = session.world.block(bed).expect("the bed is loaded");
    assert_eq!(c.blocks.value(state, PropertyKey::Occupied), Some(0));
    let up = SleepState::Waking { ticks: 0 };
    assert_eq!(session.player.sleep, up, "he does not sleep on");
  }

  #[test]
  fn r560_a_worn_piece_that_breaks_is_heard_once() {
    use haiku_content::{
      ArmorMaterial, ArmorPiece, DamageSource, DamageType,
    };
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r560_break");
    r523_settle(&mut session);
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather);
    let mut helmet = ItemStack::of(kind, 1, c);
    helmet.damage = 54;
    *session.player.inventory.worn_mut(ArmorPiece::Helmet) = Some(helmet);
    assert_eq!(session.sound_count, 0, "no sound before the hit");
    // A cactus hit of 1 point: no push, and armour applies.
    let src = DamageSource::new(DamageType::Cactus);
    let mut rng = Rng::new(0);
    session.player.hurt(&src, 1.0, &mut session.world, &mut rng);
    // The hurt is not what this test listens for.
    session.heard_health = session.player.health;
    let idle = PlayerInput::default();
    session.tick(&idle).expect("the tick runs");
    let head = session.player.inventory.worn_mut(ArmorPiece::Helmet);
    assert!(head.is_none(), "the helmet broke");
    assert_eq!(session.sound_count, 1, "the break");
    session.tick(&idle).expect("the tick runs");
    assert_eq!(session.sound_count, 1, "it is heard once");
  }

  #[test]
  fn r503_main_hand_food_is_eaten_before_an_off_hand_block_is_placed() {
    // The owner tried to eat cooked beef with a block at hand and saw no
    // effect. Before R503 the press placed the off-hand block first.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r503_eat_first");
    let stone = BlockKind::Rock(RockKind::Stone);
    let beef = ItemKind::Food(FoodKind::CookedBeef);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(beef, 2, c));
    *session.player.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Block(stone), 2, c));
    session.player.food.level = 10;
    r503_press_and_hold(&mut session);
    let level = session.player.food.level;
    assert!(level > 10, "hunger stayed at {level}");
    assert_eq!(r503_count(&session, Hand::Main), 1, "one beef is eaten");
    assert_eq!(r503_count(&session, Hand::Off), 2, "a stone was placed");
    assert!(!r503_wall_cell_is_stone(&session), "the block was placed");
  }

  #[test]
  fn r503_a_full_player_places_the_off_hand_block() {
    // Food that cannot be eaten begins no use, so the off hand gets its
    // turn and its block is placed.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r503_full");
    let stone = BlockKind::Rock(RockKind::Stone);
    let beef = ItemKind::Food(FoodKind::CookedBeef);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(beef, 2, c));
    *session.player.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Block(stone), 2, c));
    session.player.food.level = 20;
    r503_press_and_hold(&mut session);
    assert!(r503_wall_cell_is_stone(&session), "no block was placed");
    assert_eq!(r503_count(&session, Hand::Off), 1, "one stone is used");
    assert_eq!(r503_count(&session, Hand::Main), 2, "the beef was eaten");
  }

  #[test]
  fn r503_a_placed_block_spends_the_hold_so_off_hand_food_waits() {
    // The press places the main hand's only block. The same hold then
    // begins no meal. A new press does, since the main hand is now empty
    // and the off hand gets its turn.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r503_spent");
    let stone = BlockKind::Rock(RockKind::Stone);
    let beef = ItemKind::Food(FoodKind::CookedBeef);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Block(stone), 1, c));
    *session.player.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(beef, 2, c));
    session.player.food.level = 10;
    r503_press_and_hold(&mut session);
    assert!(r503_wall_cell_is_stone(&session), "no block was placed");
    assert_eq!(session.player.food.level, 10, "the hold began a meal");
    assert_eq!(r503_count(&session, Hand::Off), 2, "beef was eaten");
    session
      .tick(&PlayerInput::default())
      .expect("the tick runs");
    r503_press_and_hold(&mut session);
    let level = session.player.food.level;
    assert!(level > 10, "the new press began no meal: {level}");
    assert_eq!(r503_count(&session, Hand::Off), 1, "one beef is eaten");
  }

  /// Whether the cell that the second placing of a hold before the wall
  /// of `r503_session_before_a_wall` fills holds stone (R562). The third
  /// cell holds the player.
  fn r562_second_cell_is_stone(session: &Session) -> bool {
    let state = session
      .world
      .block(BlockPos::new(0, 65, 1))
      .expect("the cell lies in a loaded chunk");
    let stone = BlockKind::Rock(RockKind::Stone);
    Content::get().blocks.kind_of(state) == stone
  }

  /// The inputs of a press of the use button and of a tick that keeps it
  /// held, with the repeat `every` (R562).
  fn r562_press_and_hold(every: u32) -> (PlayerInput, PlayerInput) {
    let hold = PlayerInput {
      use_held: true,
      use_repeat: Some(every),
      ..PlayerInput::default()
    };
    let press = PlayerInput {
      use_item: true,
      ..hold
    };
    (press, hold)
  }

  #[test]
  fn r562_a_held_mouse_button_places_the_next_block_four_ticks_on() {
    // The owner's issue right_click: 5 blocks a second on a mouse button.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r562_mouse");
    let stone = BlockKind::Rock(RockKind::Stone);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Block(stone), 5, c));
    let (press, hold) = r562_press_and_hold(4);
    session.tick(&press).expect("the tick runs");
    assert_eq!(r503_count(&session, Hand::Main), 4, "the press places");
    assert!(r503_wall_cell_is_stone(&session), "no stone was placed");
    for _ in 0..3 {
      session.tick(&hold).expect("the tick runs");
    }
    assert_eq!(r503_count(&session, Hand::Main), 4, "placed too soon");
    session.tick(&hold).expect("the tick runs");
    assert_eq!(r503_count(&session, Hand::Main), 3, "the fourth tick");
    assert!(r562_second_cell_is_stone(&session), "the next cell is air");
  }

  #[test]
  fn r562_a_held_key_places_a_block_on_the_next_tick() {
    // The owner's issue right_click: 20 blocks a second on a keyboard key.
    let c = Content::get();
    let mut session = r503_session_before_a_wall("r562_key");
    let stone = BlockKind::Rock(RockKind::Stone);
    *session.player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Block(stone), 5, c));
    let (press, hold) = r562_press_and_hold(1);
    session.tick(&press).expect("the tick runs");
    assert_eq!(r503_count(&session, Hand::Main), 4, "the press places");
    session.tick(&hold).expect("the tick runs");
    assert_eq!(r503_count(&session, Hand::Main), 3, "the next tick");
    assert!(r562_second_cell_is_stone(&session), "the next cell is air");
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

  #[test]
  fn r434_a_feed_use_on_a_wild_cat_is_refused_so_the_cod_tames_it() {
    // [L3643] The cod is a taming use on a wild cat, so the feeding use is
    // refused and the same use then tames it (R434).
    let dir = scratch("r434_feed_tame");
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
      !session.feed_animal(cat, &ticking),
      "the wild cat does not take the cod as food"
    );
    let love = match session.entities.get(cat).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => mob.love_ticks,
      _ => -1,
    };
    assert_eq!(love, 0, "the cat is not in love");
    assert!(
      session.use_on_animal(cat, &ticking),
      "the same use tames it"
    );
    let tamed = match session.entities.get(cat).map(|e| &e.kind) {
      Some(EntityKind::Mob(mob)) => mob.tamed,
      _ => false,
    };
    assert!(tamed, "the cat is tamed");
  }

  #[test]
  fn issue_simulation_distance_render_4_sim_12_is_live_12_load_14() {
    assert_eq!(live_radius(12), 12);
    assert_eq!(load_radius_for(4, 12), 14);
  }

  #[test]
  fn issue_simulation_distance_render_12_sim_4_is_live_4_load_14() {
    assert_eq!(live_radius(4), 4);
    assert_eq!(load_radius_for(12, 4), 14);
  }

  #[test]
  fn issue_simulation_distance_load_radius_adds_the_chunk_margin() {
    assert_eq!(load_radius_for(12, 12), 12 + CHUNK_MARGIN);
    assert_eq!(load_radius_for(4, 12), 12 + CHUNK_MARGIN);
    assert_eq!(load_radius_for(12, 4), 12 + CHUNK_MARGIN);
  }

  #[test]
  fn issue_simulation_distance_every_live_chunk_is_loaded() {
    for render in 2..=32_u32 {
      for simulation in 2..=32_u32 {
        let live = live_radius(simulation);
        let load = load_radius_for(render, simulation);
        assert!(
          load >= live + CHUNK_MARGIN,
          "render {render} sim {simulation}"
        );
        assert!(
          load >= render as i32 + CHUNK_MARGIN,
          "render {render} sim {simulation}"
        );
      }
    }
  }

  #[test]
  fn issue_simulation_distance_live_keeps_the_chunks_that_are_not_full() {
    let dir = scratch("live_not_full");
    let mut session = empty_session(&dir);
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    let heights = DimensionHeights::OVERWORLD;
    session.world.insert_chunk(Chunk::new(ChunkPos::new(0, 0), heights));
    session.world.finish_chunk(ChunkPos::new(0, 0));
    session.world.insert_chunk(Chunk::new(ChunkPos::new(1, 0), heights));
    session.world.insert_chunk(Chunk::new(ChunkPos::new(5, 0), heights));
    let near = vec![ChunkPos::new(0, 0), ChunkPos::new(1, 0)];
    assert_eq!(session.within(2), near, "loaded, full or not");
    assert_eq!(session.full_within(2), vec![ChunkPos::new(0, 0)]);
  }

  #[test]
  fn owner_2026_12_03_a_hostile_outside_the_square_is_removed_in_a_tick() {
    let dir = scratch("owner_live");
    let mut session = empty_session(&dir);
    session.simulation_distance = 5;
    session.player.body.pos = Vec3::new(0.5, 64.0, 0.5);
    let heights = DimensionHeights::OVERWORLD;
    for cx in [0, 6] {
      let pos = ChunkPos::new(cx, 0);
      session.world.insert_chunk(Chunk::new(pos, heights));
      session.world.finish_chunk(pos);
    }
    // Both zombies are within 128 blocks, so only the square can remove
    // the one in chunk 6, which is 6 chunks out and beyond the 5 chunk
    // simulation distance set above.
    let near = session
      .entities
      .summon(
        MobKind::Zombie,
        Vec3::new(8.5, 64.0, 0.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let far = session
      .entities
      .summon(
        MobKind::Zombie,
        Vec3::new(96.5, 64.0, 0.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    session.tick_entities(&[]);
    assert!(session.entities.get(near).is_some(), "the near zombie went");
    assert!(session.entities.get(far).is_none(), "the far zombie stayed");
  }

  #[test]
  fn one_tick_records_one_entity_tick_and_one_tick_total() {
    let dir = scratch("perf_one_tick");
    let mut session = empty_session(&dir);
    session
      .tick(&PlayerInput::default())
      .expect("the tick runs");
    let interval = session.perf.take_interval();
    assert_eq!(interval.count(Phase::EntityTick), 1);
    assert_eq!(interval.count(Phase::TickTotal), 1);
    assert_eq!(interval.count(Phase::Input), 1);
    assert_eq!(interval.count(Phase::Other), 1);
    assert_eq!(interval.count(Phase::MobTicks), 1);
    assert_eq!(interval.count(Phase::ItemTicks), 1);
    assert_eq!(interval.count(Phase::EntitySweep), 1);
    assert_eq!(interval.count(Phase::Breeding), 1);
    assert_eq!(interval.count(Phase::VillagerRoutes), 1);
  }

  #[test]
  fn the_input_time_is_the_input_phase_and_part_of_the_total() {
    let dir = scratch("perf_input");
    let mut session = empty_session(&dir);
    let input = PlayerInput::default();
    session
      .tick_with_input_time(&input, Duration::from_millis(3))
      .expect("the tick runs");
    let interval = session.perf.take_interval();
    assert_eq!(interval.total(Phase::Input), Duration::from_millis(3));
    assert!(interval.total(Phase::TickTotal) >= Duration::from_millis(3));
  }

  #[test]
  fn a_new_session_counts_no_chunks_and_no_mobs() {
    let dir = scratch("perf_counts_empty");
    let session = empty_session(&dir);
    assert_eq!(session.count_snapshot(), Counts::default());
  }

  #[test]
  fn a_zombie_counts_as_a_mob_and_a_hostile_mob() {
    let dir = scratch("perf_counts_zombie");
    let mut session = empty_session(&dir);
    let pos = ChunkPos::new(0, 0);
    session
      .world
      .insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    session.world.finish_chunk(pos);
    session
      .entities
      .summon(
        MobKind::Zombie,
        Vec3::new(0.5, 64.0, 0.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    let counts = session.count_snapshot();
    assert_eq!(counts.entities, 1);
    assert_eq!(counts.mobs, 1);
    assert_eq!(counts.hostile, 1);
    assert_eq!(counts.items, 0);
    assert_eq!(counts.loaded, 1);
  }

  /// Loads an empty chunk at (`x`, `z`) with `status`. A `Full` chunk is
  /// finished as the world finishes one, so that it is lit.
  fn put_chunk(session: &mut Session, x: i32, z: i32, status: ChunkStatus) {
    let pos = ChunkPos::new(x, z);
    let full = status == ChunkStatus::Full;
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    if !full {
      chunk.status = status;
    }
    session.world.insert_chunk(chunk);
    if full {
      session.world.finish_chunk(pos);
    }
  }

  /// The loaded chunks of `session` with `status`, sorted by x, then z.
  fn chunks_with(session: &Session, status: ChunkStatus) -> Vec<ChunkPos> {
    session
      .world
      .chunk_positions()
      .into_iter()
      .filter(|p| {
        session.world.chunk(*p).is_some_and(|c| c.status == status)
      })
      .collect()
  }

  /// Every loaded chunk of `session` with its status, sorted by x, then z.
  fn statuses(session: &Session) -> Vec<(ChunkPos, ChunkStatus)> {
    session
      .world
      .chunk_positions()
      .into_iter()
      .map(|p| {
        let chunk = session.world.chunk(p).expect("the chunk is loaded");
        (p, chunk.status)
      })
      .collect()
  }

  /// Marks every position inside the load radius that holds no chunk as
  /// asked of a worker, so that `fill_missing` asks for none of them. No
  /// worker then delivers a chunk, and the test world holds only the
  /// chunks that the test loads itself.
  fn hold_missing(session: &mut Session) {
    let centre = session.player_chunk();
    let reach = session.load_radius();
    for dz in -reach..=reach {
      for dx in -reach..=reach {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        if session.world.chunk(pos).is_none() {
          session.pending.insert(pos);
        }
      }
    }
  }

  /// Unloads every chunk of `session` into the unload queue of its save,
  /// from which `fill_missing` reads a chunk back.
  fn unload_all(session: &mut Session) {
    let all = session.world.chunk_positions();
    let records = session.capture_unloads(all);
    session.save.queue_unloaded(records);
    session.unloaded.clear();
  }

  /// A chunk budget that is spent from the start: its limit is zero, and
  /// no time is under zero, so each step gets its first item and no more,
  /// however fast the test runs.
  fn spent_budget() -> ChunkBudget {
    ChunkBudget::timed(Duration::ZERO)
  }

  /// A session at distance 2 whose 3 by 3 chunks around the player are
  /// `Full`, with two rings of `Decorated` chunks around them. The last
  /// ring of the load radius is held back, so the 16 chunks of the first
  /// ring are ready to finish and nothing else is.
  fn ringed_session(dir: &std::path::Path) -> Session {
    let mut session = empty_session(dir);
    session.render_distance = 2;
    session.simulation_distance = 2;
    for x in -3..=3_i32 {
      for z in -3..=3_i32 {
        let status = if x.abs() <= 1 && z.abs() <= 1 {
          ChunkStatus::Full
        } else {
          ChunkStatus::Decorated
        };
        put_chunk(&mut session, x, z, status);
      }
    }
    hold_missing(&mut session);
    session
  }

  #[test]
  fn stage_24_a_new_session_has_no_chunk_budget() {
    let dir = scratch("budget_default");
    let session = empty_session(&dir);
    assert_eq!(session.chunk_budget, None);
    assert_eq!(session.tick_limit(), None);
    assert!(!session.tick_budget().is_limited());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_nearest_first_sorts_by_distance_then_x_then_z() {
    let centre = ChunkPos::new(10, -3);
    let at = |dx: i32, dz: i32| ChunkPos::new(centre.x + dx, centre.z + dz);
    let mut positions =
      vec![at(3, 0), at(-1, 1), at(0, -2), at(-2, 0), at(1, -1), at(0, 0)];
    nearest_first(&mut positions, centre);
    let want =
      vec![at(0, 0), at(-1, 1), at(1, -1), at(-2, 0), at(0, -2), at(3, 0)];
    assert_eq!(positions, want);
  }

  #[test]
  fn stage_24_the_budget_waits_until_the_chunks_near_the_player_are_full() {
    let dir = scratch("budget_rule");
    let mut session = empty_session(&dir);
    let play = Some(Duration::from_millis(4));
    let waiting = Some(CATCH_UP_LIMIT);
    session.chunk_budget = play;
    assert!(session.catching_up(), "nothing is loaded");
    assert_eq!(session.tick_limit(), waiting);
    assert!(session.tick_budget().is_limited(), "R584: no tick is free");
    for x in -1..=1 {
      for z in -1..=1 {
        if (x, z) != (1, 1) {
          put_chunk(&mut session, x, z, ChunkStatus::Full);
        }
      }
    }
    assert!(session.catching_up(), "a neighbour is not loaded");
    put_chunk(&mut session, 1, 1, ChunkStatus::Decorated);
    assert!(session.catching_up(), "a neighbour is not Full");
    assert_eq!(session.tick_limit(), waiting);
    session.world.finish_chunk(ChunkPos::new(1, 1));
    assert!(!session.catching_up(), "the 3 by 3 is Full");
    assert_eq!(session.tick_limit(), play);
    session.pending_respawn = true;
    assert!(session.catching_up(), "a respawn waits");
    assert_eq!(session.tick_limit(), waiting);
    session.pending_respawn = false;
    session.arrival = Some(Arrival {
      target: BlockPos::new(0, 64, 0),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    });
    assert!(session.catching_up(), "a portal trip waits");
    assert_eq!(session.tick_limit(), waiting);
    // A budget that is larger already stays as it is.
    let large = Some(CATCH_UP_LIMIT + Duration::from_millis(1));
    session.chunk_budget = large;
    assert_eq!(session.tick_limit(), large);
    session.arrival = None;
    session.chunk_budget = None;
    assert_eq!(session.tick_limit(), None, "no budget is set");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_fresh_session_fills_the_ground_near_first() {
    let dir = scratch("budget_fresh");
    let mut session = empty_session(&dir);
    session.render_distance = 1;
    session.simulation_distance = 1;
    // The save holds 5 by 5 decorated chunks around the player, and the
    // world holds none, as when a saved world opens.
    for x in -2..=2 {
      for z in -2..=2 {
        put_chunk(&mut session, x, z, ChunkStatus::Decorated);
      }
    }
    hold_missing(&mut session);
    unload_all(&mut session);
    assert!(session.world.chunk_positions().is_empty());
    session.chunk_budget = Some(Duration::ZERO);
    // R584: a tick that catches up has `CATCH_UP_LIMIT`, so how much it
    // does is a matter of the clock. It reads one chunk and finishes one
    // at the least, and the 25 are read before the ninth is finished.
    let mut ticks = 0;
    while session.catching_up() {
      assert!(ticks < 25 + 9, "the ground near him does not get done");
      session.update_chunks().expect("the chunk step runs");
      ticks += 1;
    }
    let near = ChunkPos::new(0, 0);
    assert!(session.ring_full(near, CATCH_UP_RING));
    assert_eq!(chunks_with(&session, ChunkStatus::Full).len(), 9);
    assert_eq!(session.world.chunk_positions().len(), 25);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_spent_budget_finishes_one_chunk_a_step_nearest_first() {
    let dir = scratch("budget_finish_step");
    let mut session = empty_session(&dir);
    // A strip of decorated chunks, x -3 to 2 by z -1 to 1. The four chunks
    // (-2, 0) to (1, 0) have all eight neighbours and are ready.
    for x in -3..=2 {
      for z in -1..=1 {
        put_chunk(&mut session, x, z, ChunkStatus::Decorated);
      }
    }
    let centre = ChunkPos::new(0, 0);
    // By x and then z the first would be (-2, 0), which is the farthest.
    let order = [(0, 0), (-1, 0), (1, 0), (-2, 0)];
    for (done, (x, z)) in order.into_iter().enumerate() {
      session.finish_ready(centre, &mut spent_budget());
      let full = chunks_with(&session, ChunkStatus::Full);
      assert_eq!(full.len(), done + 1, "one chunk a step");
      assert!(full.contains(&ChunkPos::new(x, z)), "({x}, {z}) is next");
    }
    session.finish_ready(centre, &mut spent_budget());
    assert_eq!(chunks_with(&session, ChunkStatus::Full).len(), 4);
    let span = session.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksFinished), 4);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_spent_budget_finishes_one_chunk_a_tick() {
    let dir = scratch("budget_finish_tick");
    let free_dir = scratch("budget_finish_free");
    let mut limited = ringed_session(&dir);
    limited.chunk_budget = Some(Duration::ZERO);
    assert!(!limited.catching_up(), "the 3 by 3 is Full");
    for tick in 1..=16_usize {
      limited.update_chunks().expect("the chunk step runs");
      let span = limited.perf.take_interval();
      assert_eq!(span.counter(Counter::ChunksFinished), 1, "tick {tick}");
      let full = chunks_with(&limited, ChunkStatus::Full).len();
      assert_eq!(full, 9 + tick, "tick {tick}");
    }
    limited.update_chunks().expect("the chunk step runs");
    let span = limited.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksFinished), 0, "nothing is left");
    // The same world with no limit finishes all 16 in one tick, and ends
    // with the same chunks Full.
    let mut free = ringed_session(&free_dir);
    free.update_chunks().expect("the chunk step runs");
    let span = free.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksFinished), 16);
    let full = chunks_with(&limited, ChunkStatus::Full);
    assert_eq!(full.len(), 25);
    assert_eq!(full, chunks_with(&free, ChunkStatus::Full));
    assert_eq!(statuses(&limited), statuses(&free));
    drop(limited);
    drop(free);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    std::fs::remove_dir_all(&free_dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_spent_budget_decorates_near_land_here_and_lends_the_rest() {
    let dir = scratch("budget_decorate_tick");
    let free_dir = scratch("budget_decorate_free");
    let mut limited = empty_session(&dir);
    let mut free = empty_session(&free_dir);
    // Decoration reads the ground, so these chunks are real terrain: x -4
    // to 1 by z -2 to 2, the same in both sessions, which share a seed.
    let mut terrain = Vec::new();
    for x in -4..=1 {
      for z in -2..=2 {
        let pos = ChunkPos::new(x, z);
        terrain.push(limited.generator.generate_terrain(pos));
      }
    }
    for session in [&mut limited, &mut free] {
      session.render_distance = 2;
      session.simulation_distance = 2;
      for chunk in &terrain {
        session.world.insert_chunk(chunk.clone());
      }
      // The 3 by 3 around the player is Full, so the limit applies.
      for x in -1..=1 {
        for z in -1..=1 {
          session.world.finish_chunk(ChunkPos::new(x, z));
        }
      }
      hold_missing(session);
    }
    // Six chunks are ready to decorate: (-3, z) and (-2, z) for z -1 to 1.
    // The second three are 2 chunks away, so they are decorated here, one
    // a tick under a spent limit. Of the first three the nearest goes to
    // the worker, and the others share chunks with it.
    limited.chunk_budget = Some(Duration::ZERO);
    assert!(!limited.catching_up(), "the 3 by 3 is Full");
    limited.update_chunks().expect("the chunk step runs");
    let span = limited.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksDecorated), 1, "tick 1");
    assert_eq!(limited.lent.len(), 9, "one region is out");
    assert!(limited.lent.contains(&ChunkPos::new(-4, -2)), "x -4 to -2");
    assert!(limited.lent.contains(&ChunkPos::new(-2, 0)), "z -2 to 0");
    let (mut decorated, mut finished) = (1, 0);
    for _ in 0..60_000 {
      if (decorated, finished) == (6, 1) && limited.lent.is_empty() {
        break;
      }
      std::thread::sleep(Duration::from_millis(1));
      limited.update_chunks().expect("the chunk step runs");
      let span = limited.perf.take_interval();
      decorated += span.counter(Counter::ChunksDecorated);
      finished += span.counter(Counter::ChunksFinished);
    }
    assert_eq!((decorated, finished), (6, 1), "each chunk once");
    // The same world with no limit does it all in one tick, and ends with
    // every chunk in the same status. (-2, 0) is the one chunk whose
    // eight neighbours end up decorated or Full.
    free.update_chunks().expect("the chunk step runs");
    let span = free.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksDecorated), 6);
    assert_eq!(span.counter(Counter::ChunksFinished), 1);
    assert_eq!(statuses(&limited), statuses(&free));
    assert_eq!(chunks_with(&limited, ChunkStatus::Full).len(), 10);
    assert!(limited.is_full(ChunkPos::new(-2, 0)));
    drop(limited);
    drop(free);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    std::fs::remove_dir_all(&free_dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_spent_budget_reads_one_chunk_a_step_nearest_first() {
    let dir = scratch("budget_read");
    let mut session = empty_session(&dir);
    for x in -1..=1 {
      for z in -1..=1 {
        put_chunk(&mut session, x, z, ChunkStatus::Terrain);
      }
    }
    unload_all(&mut session);
    assert_eq!(session.save.queued_len(), 9);
    let centre = ChunkPos::new(0, 0);
    session
      .fill_missing(centre, 1, &mut spent_budget())
      .expect("the read works");
    assert_eq!(session.world.chunk_positions(), vec![centre]);
    session
      .fill_missing(centre, 1, &mut spent_budget())
      .expect("the read works");
    assert_eq!(
      session.world.chunk_positions(),
      vec![ChunkPos::new(-1, -1), centre],
      "the next nearest, by x and then z"
    );
    session
      .fill_missing(centre, 1, &mut ChunkBudget::unlimited())
      .expect("the read works");
    assert_eq!(session.world.chunk_positions().len(), 9, "no limit");
    assert_eq!(session.save.queued_len(), 0);
    assert!(session.pending.is_empty(), "no worker was asked");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_spent_budget_unloads_one_chunk_a_step_nearest_first() {
    let dir = scratch("budget_unload");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    let reach = 3;
    for x in [-7, 5, 6] {
      put_chunk(&mut session, x, 0, ChunkStatus::Terrain);
    }
    // By x and then z the first would be (-7, 0), which is the farthest.
    for x in [5, 6, -7] {
      session.unload_far(centre, reach, &mut spent_budget());
      assert_eq!(session.take_unloaded(), vec![ChunkPos::new(x, 0)]);
    }
    session.unload_far(centre, reach, &mut spent_budget());
    assert!(session.take_unloaded().is_empty(), "nothing is left");
    assert_eq!(session.save.queued_len(), 3);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_spent_budget_unloads_a_share_of_a_long_backlog() {
    // 20 far chunks wait. A spent budget unloads one in every eight of
    // them each step, rounded up, so the backlog shrinks by itself:
    // 20, 17, 14, 12, 10, 8, 7, 6, 5, 4, 3, 2, 1, 0.
    let dir = scratch("budget_unload_share");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    for x in 5..25 {
      put_chunk(&mut session, x, 0, ChunkStatus::Terrain);
    }
    let mut left: usize = 20;
    let mut steps = 0;
    while left > 0 {
      session.unload_far(centre, 3, &mut spent_budget());
      let gone = session.take_unloaded().len();
      assert_eq!(gone, left.div_ceil(UNLOAD_SPREAD), "with {left} left");
      left -= gone;
      steps += 1;
    }
    assert_eq!(steps, 13, "the backlog is gone in 13 steps");
    assert!(session.world.chunk_positions().is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r584_a_spent_budget_unloads_no_more_than_the_most() {
    // The land that a teleport left behind: 200 far chunks. An eighth of
    // them is 25, more than a tick unloads. 16 go in each step while more
    // than 128 wait, and an eighth again after that.
    let dir = scratch("budget_unload_most");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    for x in 5..25 {
      for z in 0..10 {
        put_chunk(&mut session, x, z, ChunkStatus::Terrain);
      }
    }
    let mut gone = Vec::new();
    for _ in 0..6 {
      session.unload_far(centre, 3, &mut spent_budget());
      gone.push(session.take_unloaded().len());
    }
    assert_eq!(gone, vec![16, 16, 16, 16, 16, 15]);
    assert_eq!(gone[0], UNLOAD_MOST);
    let left = session.world.chunk_positions().len();
    assert_eq!(left, 200 - 95, "the rest waits");
    assert_eq!(session.work.far.len(), left, "and stays on the list");
    // A step that has time left goes on until none waits.
    session.unload_far(centre, 3, &mut ChunkBudget::unlimited());
    assert!(session.world.chunk_positions().is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_no_budget_unloads_every_far_chunk_in_position_order() {
    let dir = scratch("budget_unload_free");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    for x in [6, -7, 5] {
      put_chunk(&mut session, x, 0, ChunkStatus::Terrain);
    }
    session.unload_far(centre, 3, &mut ChunkBudget::unlimited());
    let want: Vec<ChunkPos> =
      [-7, 5, 6].into_iter().map(|x| ChunkPos::new(x, 0)).collect();
    assert_eq!(session.take_unloaded(), want, "by x, as before the budget");
    assert!(session.world.chunk_positions().is_empty());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_chunk_one_beyond_the_load_radius_stays_loaded() {
    let dir = scratch("budget_slack");
    let mut session = empty_session(&dir);
    session.render_distance = 1;
    session.simulation_distance = 1;
    let reach = session.load_radius();
    assert_eq!(reach, 3);
    hold_missing(&mut session);
    let kept = reach + UNLOAD_SLACK;
    let gone = kept + 1;
    put_chunk(&mut session, kept, 0, ChunkStatus::Terrain);
    put_chunk(&mut session, -kept, kept, ChunkStatus::Terrain);
    put_chunk(&mut session, gone, 0, ChunkStatus::Terrain);
    put_chunk(&mut session, 0, -gone, ChunkStatus::Terrain);
    session.update_chunks().expect("the chunk step runs");
    assert_eq!(
      session.take_unloaded(),
      vec![ChunkPos::new(0, -gone), ChunkPos::new(gone, 0)],
      "only the chunks at the load radius + 2 unload"
    );
    assert_eq!(
      session.world.chunk_positions(),
      vec![ChunkPos::new(-kept, kept), ChunkPos::new(kept, 0)],
      "the chunks at the load radius + 1 stay"
    );
    assert_eq!(session.save.queued_len(), 2);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_a_worker_result_beyond_the_load_radius_is_dropped() {
    let dir = scratch("budget_results");
    let mut session = empty_session(&dir);
    let centre = ChunkPos::new(0, 0);
    let reach = 3;
    let heights = DimensionHeights::OVERWORLD;
    let inside = ChunkPos::new(reach, 0);
    let slack = ChunkPos::new(reach + UNLOAD_SLACK, 0);
    session.pending.insert(inside);
    session.pending.insert(slack);
    for pos in [inside, slack] {
      let made = NewLand::Made(Box::new(Chunk::new(pos, heights)));
      session
        .take_land(made, centre, reach)
        .expect("new land needs no disk");
    }
    assert_eq!(
      session.world.chunk_positions(),
      vec![inside],
      "the slack keeps chunks and loads none"
    );
    assert!(session.pending.is_empty(), "both results were taken");
    let span = session.perf.take_interval();
    assert_eq!(span.counter(Counter::ChunksLoaded), 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn stage_24_one_tick_times_each_chunk_step_once_inside_chunk_load() {
    let dir = scratch("budget_phases");
    let mut session = empty_session(&dir);
    session.render_distance = 1;
    session.simulation_distance = 1;
    hold_missing(&mut session);
    session
      .tick(&PlayerInput::default())
      .expect("the tick runs");
    let span = session.perf.take_interval();
    assert_eq!(span.count(Phase::ChunkLoad), 1);
    let steps = [
      Phase::ChunkPoll,
      Phase::ChunkDecorate,
      Phase::ChunkFinish,
      Phase::ChunkRead,
      Phase::ChunkUnload,
    ];
    let mut inside = Duration::ZERO;
    for step in steps {
      assert_eq!(span.count(step), 1, "{}", step.name());
      inside += span.total(step);
    }
    // The steps run one after another inside the span that `ChunkLoad`
    // times, so their sum cannot be longer on a clock that never runs
    // backwards.
    assert!(inside <= span.total(Phase::ChunkLoad));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r564_a_rider_on_land_drops_his_things_at_the_bottom_of_the_boat() {
    // boat-2. A boat on a stone floor whose top is at y 61: the seat of
    // its rider lies in the stone.
    let dir = scratch("r564_rider_drops");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in -3..=3 {
      for z in -3..=3 {
        session
          .world
          .set_block(BlockPos::new(x, 60, z), stone, SetBlockFlags::DEFAULT)
          .expect("the floor is written");
      }
    }
    let bottom = Vec3::new(0.5, 61.0, 0.5);
    let wood = haiku_content::WoodType::Oak;
    let boat = session.entities.set_boat(wood, bottom, 0.0);
    assert!(session.entities.board(boat, &mut session.player));
    let seat = session.player.body.pos;
    assert!(seat.y < 60.7, "the seat is in the ground: {seat:?}");
    // What a block use spills with a full inventory falls from the bottom
    // of the boat, and so does what a death leaves.
    let spill = PlayerEvent::ItemsSpilled {
      pos: seat,
      stacks: vec![ItemStack::of(ItemKind::WaterBucket, 1, c)],
    };
    session.route_player_event(spill, &[]);
    let sticks = ItemStack::of(ItemKind::Stick, 3, c);
    session.player_died(String::new(), vec![sticks], 0);
    let dropped = item_ids(&session);
    assert_eq!(dropped.len(), 2);
    for id in dropped {
      let item = session.entities.get(id).expect("the item");
      let at = item.body.pos;
      assert!((at - bottom).length() < 1e-9, "dropped at {at:?}");
    }
    // The command that removes every entity lifts him out first.
    session.level.commands_allowed = true;
    Command::Kill(crate::kill_target::KillTarget::Entities)
      .execute(&mut session)
      .expect("the entities go");
    assert!(session.entities.is_empty());
    assert_eq!(session.player.vehicle, None);
    let feet = session.player.body.pos;
    assert!(feet.y >= 61.0, "he is left in the ground: {feet:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r548_thrown_potions_and_tipped_arrows_keep_their_potion() {
    let dir = scratch("r548_potions");
    let mut session = empty_session(&dir);
    let c = Content::get();
    let poison = PotionType::new(PotionBase::Poison, PotionTier::Normal);
    let item =
      |kind: ItemKind| ItemStack::of(kind, 1, c).with_potion(poison, c);
    let bottle = item(ItemKind::LingeringPotion);
    let tip = item(ItemKind::TippedArrow);
    let pos = Vec3::new(0.5, 70.0, 0.5);
    let throw = PlayerEvent::PotionThrown {
      kind: haiku_content::ThrownKind::LingeringPotion,
      stack: bottle.clone(),
      pos,
      velocity: Vec3::ZERO,
    };
    session.route_player_event(throw, &[]);
    assert_eq!(session.sound_count, 1, "a throw is heard (R732)");
    let shot = haiku_player::BowShot {
      pos,
      velocity: Vec3::new(0.0, 0.0, 3.0),
      critical: false,
      power: 0,
      punch: 0,
      flame: false,
      pickup: true,
    };
    let loosed = PlayerEvent::TippedArrowShot {
      shot,
      arrow: tip.clone(),
    };
    session.route_player_event(loosed, &[]);
    assert_eq!(session.sound_count, 2, "the bow sounds");
    let mut carried = Vec::new();
    for id in session.entities.ids() {
      match &session.entities.get(id).expect("a live entity").kind {
        EntityKind::Thrown(thrown) => carried.push(thrown.potion.clone()),
        EntityKind::Arrow(arrow) => carried.push(arrow.tip.clone()),
        other => panic!("no such entity was added: {other:?}"),
      }
    }
    assert_eq!(carried, vec![Some(bottle), Some(tip)]);
    // The breaking bottle sounds and is no explosion.
    let broke = vec![EntityEvent::PotionBroke(pos)];
    assert!(session.route_entity_events(broke).is_empty());
    assert_eq!(session.sound_count, 3, "the bottle breaks");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r576_a_ringing_bell_is_heard() {
    // L2173, and villager document 13.2.
    let dir = scratch("bell_sound");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    employ(&mut session, villager, list);
    let pos = BlockPos::new(2, 64, 2);
    session.route_world_event(WorldEvent::BellRung { pos }, &[]);
    assert_eq!(session.sound_count, 1, "the bell sounds");
    assert!(session.open_trade(villager), "a villager takes the use");
    assert!(session.player.menu.is_none(), "it hides and does not trade");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r608_a_villager_haggles_and_says_yes_or_no() {
    // L6270.
    let c = Content::get();
    let dir = scratch("r608_haggle");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    session.player.body.pos = Vec3::new(8.5, 64.0, 5.5);
    let (villager, list) = villager_and_trades(&mut session);
    let said = |session: &mut Session| -> Vec<MobCue> {
      let cries = session.entities.take_cries().into_iter();
      cries.map(|cry| cry.sound.cue).collect()
    };
    assert!(session.open_trade(villager), "a villager takes the use");
    assert_eq!(said(&mut session), [MobCue::No], "it has no job");
    employ(&mut session, villager, list);
    assert!(session.open_trade(villager), "a villager takes the use");
    assert_eq!(said(&mut session), [MobCue::Trade]);
    // With nothing to pay it refuses, and then he pays.
    let buy = |session: &mut Session| {
      let click = haiku_items::ClickAction::Trade { index: 0 };
      let menu = session.player.menu.as_mut().expect("the screen is open");
      menu.click(
        click,
        &mut session.player.inventory,
        &mut session.block_entities,
        c,
        &mut session.rng,
      );
      session.answer_trade(0);
      said(session)
    };
    assert_eq!(buy(&mut session), [MobCue::No]);
    let menu = session.player.menu.as_ref().expect("the screen is open");
    let visit = menu.trade_visit().expect("a trading menu");
    for stack in visit.list.offers()[0].payment(&visit.terms, c) {
      assert!(session.player.inventory.insert(stack, c).is_none());
    }
    assert_eq!(buy(&mut session), [MobCue::Yes]);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r576_the_screen_closes_when_its_villager_turns_or_is_far() {
    // Villager document 13.1 and 13.4.
    let c = Content::get();
    let dir = scratch("r576_turned");
    let mut session = empty_session(&dir);
    decorated_nine(&mut session, ChunkPos::new(0, 0));
    let (villager, list) = villager_and_trades(&mut session);
    employ(&mut session, villager, list.clone());
    session.player.body.pos = Vec3::new(8.5, 64.0, 5.5);
    assert!(session.open_trade(villager), "a villager takes the use");
    session.watch_trade();
    let menu = session.player.menu.as_ref().expect("3 blocks are near");
    let terms = menu.trade_visit().expect("a trading menu").terms;
    session.player.body.pos = Vec3::new(8.5, 64.0, -0.5);
    session.watch_trade();
    assert!(session.player.menu.is_none(), "9 blocks are not");
    // He buys something, and then a zombie kills the villager.
    let mut sold = list;
    let mut inventory = haiku_items::PlayerInventory::new();
    for stack in sold.offers()[0].payment(&terms, c) {
      assert!(inventory.insert(stack, c).is_none(), "the payment fits");
    }
    sold
      .trade(0, &terms, &mut inventory, c, &mut Rng::new(1))
      .expect("the price is held");
    session.player.body.pos = Vec3::new(8.5, 64.0, 5.5);
    session.player.menu = Some(Menu::trading(villager, sold.clone(), terms));
    let zombie = session
      .entities
      .summon(
        MobKind::Zombie,
        Vec3::new(10.5, 64.0, 8.5),
        SpawnReason::Command,
        &session.world,
        &mut session.rng,
      )
      .expect("the spot is free");
    session.world.difficulty = Difficulty::Hard;
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = mob_context(
      &mut session.world,
      &mut session.player,
      &ticking,
      &ticking,
      &mut session.rng,
    );
    let bite = haiku_content::DamageSource::new(
      haiku_content::DamageType::MobAttack,
    )
    .by(zombie, false);
    let outcome = session.entities.hurt(villager, &bite, 100.0, &mut ctx);
    assert!(outcome.is_some_and(|outcome| outcome.killed));
    session.watch_trade();
    assert!(session.player.menu.is_none(), "nobody trades there now");
    match session.entities.get(villager).map(|entity| &entity.kind) {
      Some(EntityKind::Mob(mob)) => {
        assert_eq!(mob.kind, MobKind::ZombieVillager);
        let kept = mob.villager().and_then(|state| state.trades());
        assert_eq!(kept, Some(&sold), "the sale counts after a cure");
      }
      _ => panic!("the villager is in the store"),
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
