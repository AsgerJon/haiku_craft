//! NaturalSpawner: natural spawning and creatures at world generation.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::{
  Biome, BiomeDef, BlockKind, Content, FluidKind, MobDef, MobKind,
  SpawnCategory, SpawnEntry, SpawnRule, StateFlags,
};
use haiku_core::{BlockPos, ChunkPos, Rng, Vec3, CHUNK_WIDTH};
use haiku_player::Player;
use haiku_world::{
  Difficulty, GameRuleKey, GameRuleValue, HeightmapKind, World,
};

use crate::entity_store::EntityStore;
use crate::spawn_reason::SpawnReason;
use crate::summon_error::SummonError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Packs tried per category in each chunk attempt (L3327).
const PACKS_PER_ATTEMPT: u32 = 3;

/// Tries per pack run from 1 to this many (L3330).
const MAX_TRIES_PER_PACK: u32 = 4;

/// Each try moves by (0 to 5) minus (0 to 5) on each horizontal axis
/// (L3330).
const TRY_OFFSET_MAX: i32 = 5;

/// The squared distance, in blocks squared, that a passive mob must exceed
/// from a player and from the world spawn (L3331). Passive categories keep
/// this rule. Hostiles use the two hostile constants below.
const PASSIVE_MIN_DISTANCE_SQ: i64 = 576;

/// The squared distance, in blocks squared, that a hostile must exceed
/// from the player: 24 blocks, so a hostile is never within 24 cells
/// (Spec 3.1). It equals `PASSIVE_MIN_DISTANCE_SQ`, and replaces the
/// earlier 32 block user rule.
const HOSTILE_MIN_DISTANCE_SQ: i64 = 576;

/// The greatest squared distance, in blocks squared, from the player to a
/// hostile: 128 blocks (Spec 3.1). A hostile past it vanishes at once, so
/// it is never placed past it.
const HOSTILE_MAX_DISTANCE_SQ: i64 = 16384;

/// The opacity of a block that lets no light through (Spec 1.7.1 (L293)).
const FULL_OPACITY: u8 = 15;

/// The largest pack of a zombie, skeleton or creeper, in mobs (Spec 3.1).
const MAX_PACK_SIZE: u32 = 4;

/// The largest pack of a wither skeleton, in mobs (Spec 3.1).
const WITHER_PACK_SIZE: u32 = 5;

/// The brightest light level at which a creature of the fortress list may
/// appear in a fortress place (four-creatures spec 8.2 and 6.2).
const FORTRESS_LIGHT: u8 = 7;

/// The total weight of the fortress list (Nether Fortress spec 9.2).
const FORTRESS_WEIGHT_TOTAL: u32 = 28;

/// The weight of the wither skeleton in the fortress list (Nether
/// Fortress spec 9.2, four-creatures spec 8.2). The other 20 belong to
/// creatures that this game does not have: a draw that lands on one of
/// them spawns nothing (APPROX: the spec gives the list, and no rule for
/// a missing creature).
const FORTRESS_WITHER_WEIGHT: u32 = 8;

/// One fortress draw in this many gives a skeleton in place of the wither
/// skeleton (four-creatures spec 6.2 and 8.2). APPROX: the spec does not
/// say whether the choice is made per pack or per creature; it is made per
/// pack here.
const FORTRESS_SKELETON_ONE_IN: u32 = 5;

/// The group of a fortress pack, for the wither skeleton and the skeleton
/// that takes its place (Nether Fortress spec 9.2: 5 for both).
///
/// APPROX: a pack of 5 needs 5 tries, so a fortress pack runs from 1 to
/// this many tries where an ordinary pack runs from 1 to
/// `MAX_TRIES_PER_PACK`. The spec gives the group and no number of tries.
const FORTRESS_GROUP: u32 = WITHER_PACK_SIZE;

/// The brightest light level at which a skeleton may spawn in a soul sand
/// valley, 7 or less (Spec 6.2). No other monster gets this exception.
const SOUL_SAND_SKELETON_LIGHT: u8 = 7;

/// The weight in the soul sand valley's monster list of the creatures
/// this game does not have: Ghast 50 and Enderman 1 (L3387). A draw
/// that lands on one of them spawns nothing, so the skeleton keeps its
/// share of 20 in 71 and the valley is not filled with skeletons alone
/// (R543), as the fortress list keeps its shares (R526). APPROX: the
/// Strider of the same line (weight 60) is left out, as a creature that
/// is no monster; the spec gives no categories on that line.
const SOUL_SAND_ABSENT_WEIGHT: u32 = 51;

/// The least distance the crowding sum counts, in cells, so that two
/// creatures in one place give a large but finite energy. Own value,
/// R543.
const CROWD_MIN_DISTANCE: f64 = 0.25;

/// The charge of a skeleton in a soul sand valley (L3387: "a charge of
/// 0.7").
const SOUL_SAND_CHARGE: f64 = 0.7;

/// The energy budget of a spawn in a soul sand valley (L3387: "a energy
/// budget of 0.15 (a crowding limit, so the biome is less dense)").
const SOUL_SAND_ENERGY_BUDGET: f64 = 0.15;

/// The sky roll is uniform from 0 to 31, so 32 sides (L3337).
const SKY_ROLL_SIDES: u32 = 32;

/// The sky darkening that spawning takes during a thunderstorm (Spec
/// 1.7.2 (L300), the reading ruled on in R360 and R362). It replaces the
/// sky cap of Spec 8.2.3 (L3337).
const THUNDER_DARKENING: u8 = 10;

/// Animals need a light above this level (L3339).
const ANIMAL_LIGHT_ABOVE: u8 = 8;

/// The nearest a reinforcement appears to the zombie that called it, in
/// blocks, measured across the ground (Spec 5.6).
const REINFORCE_MIN_DISTANCE: f64 = 7.0;

/// The farthest a reinforcement appears from the zombie that called it, in
/// blocks, measured across the ground (Spec 5.6).
const REINFORCE_MAX_DISTANCE: f64 = 40.0;

/// APPROX: the tries a reinforcement makes for a bearing and a distance
/// before it gives up, since the spec gives no search count. Nothing
/// appears when all of them fail (Spec 5.6).
const REINFORCE_TRIES: u32 = 16;

/// APPROX: the cells above and below the caller's feet that a reinforcement
/// searches for a floor, since the spec gives no height search (Spec 5.6).
const REINFORCE_HEIGHT_SPAN: i32 = 8;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Natural spawning and the creatures of world generation (Spec 8.2).
///
/// The spawner keeps no state: every rule reads the world, the player,
/// and the store on each call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NaturalSpawner;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for NaturalSpawner {
  fn default() -> NaturalSpawner {
    NaturalSpawner::new()
  }
}

impl NaturalSpawner {
  /// A spawner with no state.
  pub fn new() -> NaturalSpawner {
    NaturalSpawner
  }

  /// Runs one tick of natural spawning over `spawnable` (L3323).
  ///
  /// Each category is attempted at its `spawn_interval`: monsters every
  /// tick and creatures once every 400 ticks (L3323), each only while the
  /// game rules allow it (L3466). A category's budget is its full cap
  /// (`category_cap`) less every loaded mob of that category in `s`,
  /// wherever it stands (owner, 2026-12-03). Only the chunks of
  /// `spawnable` hold spawn spots. Returns the number of mobs spawned.
  ///
  /// # Panics
  ///
  /// When a chunk in `spawnable` is not loaded.
  pub fn tick(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    p: &Player,
    spawnable: &[ChunkPos],
    rng: &mut Rng,
  ) -> u32 {
    self.tick_with_fortress(s, w, p, spawnable, &no_fortress, rng)
  }

  /// As `tick`, for a world whose Nether fortresses `fortress` knows (R526).
  ///
  /// `fortress` says whether the fortress list applies at a cell of the
  /// world (Nether Fortress spec 9.1). Where it does, a hostile attempt
  /// draws from the fortress list in place of the biome's: the wither
  /// skeleton, or a skeleton in its place, and nothing for the creatures
  /// that this game does not have (see `FORTRESS_WITHER_WEIGHT`). `tick`
  /// is this with no fortress anywhere.
  ///
  /// # Panics
  ///
  /// When a chunk in `spawnable` is not loaded.
  pub fn tick_with_fortress(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    p: &Player,
    spawnable: &[ChunkPos],
    fortress: &dyn Fn(&World, BlockPos) -> bool,
    rng: &mut Rng,
  ) -> u32 {
    let mut spawned = 0;
    // APPROX: all seven categories are attempted, so each cap binds once a
    // mob of that category exists. The five new ones have no biome list.
    for category in SpawnCategory::ALL {
      if !category_active(category, w) {
        continue;
      }
      let cap = category_cap(category);
      let mut budget = cap.saturating_sub(u64::from(s.count(category)));
      for chunk in spawnable {
        if budget == 0 {
          break;
        }
        spawned += attempt_chunk(
          s,
          w,
          p,
          *chunk,
          category,
          &mut budget,
          fortress,
          rng,
        );
      }
    }
    spawned
  }

  /// Creates the animals of a chunk that has just been generated (L3444).
  ///
  /// A random column picks the biome. With that biome's creature
  /// probability (L3444) the chunk gets one group from its creature list,
  /// placed around the surface at that column. A member that fails the
  /// animal rules is skipped. Returns the number of animals created.
  ///
  /// # Panics
  ///
  /// When `pos` is not a loaded chunk.
  pub fn populate_chunk(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    pos: ChunkPos,
    rng: &mut Rng,
  ) -> u32 {
    assert!(
      w.chunk(pos).is_some(),
      "populate_chunk needs a loaded chunk"
    );
    let (x, z) = random_column(pos, rng);
    let biome = w
      .biome(BlockPos::new(x, 0, z))
      .expect("a loaded chunk has biomes");
    let def = w.content().biome(biome);
    if !rng.chance(f64::from(def.creature_probability)) {
      return 0;
    }
    let Some(entry) = weighted_pick(def.creatures, rng) else {
      return 0;
    };
    let top = w
      .height(HeightmapKind::MotionBlocking, x, z)
      .expect("a loaded chunk has heightmaps");
    let pivot = BlockPos::new(x, top, z);
    let group = u32::try_from(
      rng.range_i32(i32::from(entry.min_group), i32::from(entry.max_group)),
    )
    .expect("group sizes are not negative");
    let mut spawned = 0;
    for _ in 0..group {
      let at = offset_try(pivot, rng);
      let why = SpawnReason::ChunkGeneration;
      if place_and_summon(s, w, entry.mob, at, why, rng) {
        spawned += 1;
      }
    }
    spawned
  }
}

/// The fortress lookup of a world without fortresses: nowhere.
fn no_fortress(_: &World, _: BlockPos) -> bool {
  false
}

/// Whether `category` may spawn this tick (L3323, L3466).
fn category_active(category: SpawnCategory, w: &World) -> bool {
  if !w.game_time.is_multiple_of(category.spawn_interval()) {
    return false;
  }
  if !rule_on(w, GameRuleKey::SpawnMobs) {
    return false;
  }
  let monsters = GameRuleKey::SpawnMonsters;
  category != SpawnCategory::Monster || rule_on(w, monsters)
}

/// The value of a boolean game rule.
///
/// # Panics
///
/// When `key` is not a boolean rule.
fn rule_on(w: &World, key: GameRuleKey) -> bool {
  match w.rules.get(key) {
    GameRuleValue::Bool(on) => on,
    GameRuleValue::Int(_) => panic!("{key:?} is not a boolean rule"),
  }
}

/// The mob cap of `category` for the whole dimension (L3300).
///
/// This is the full `SpawnCategory::cap` value, with no scaling by the
/// spawn area. It follows the owner's instruction of 2026-12-03, which
/// counts the mobs of the whole dimension against the cap, wherever they
/// stand.
fn category_cap(category: SpawnCategory) -> u64 {
  u64::from(category.cap())
}

/// One chunk attempt for `category`: up to three packs (L3327).
///
/// A starting block that conducts redstone abandons the rest of the
/// attempt (L3329). Returns the number of mobs spawned.
#[allow(clippy::too_many_arguments)]
fn attempt_chunk(
  s: &mut EntityStore,
  w: &World,
  p: &Player,
  chunk: ChunkPos,
  category: SpawnCategory,
  budget: &mut u64,
  fortress: &dyn Fn(&World, BlockPos) -> bool,
  rng: &mut Rng,
) -> u32 {
  let (x, z) = random_column(chunk, rng);
  let heights = w.dimension.heights;
  let mut spawned = 0;
  for _ in 0..PACKS_PER_ATTEMPT {
    let y = rng.range_i32(heights.min_y, heights.max_y());
    let start = BlockPos::new(x, y, z);
    let state = w.block(start).expect("spawnable chunks are loaded");
    let flags = w.content().blocks.info(state).flags;
    if flags.contains(StateFlags::REDSTONE_CONDUCTOR) {
      break;
    }
    spawned +=
      spawn_pack(s, w, p, start, category, budget, fortress, rng);
    if *budget == 0 {
      break;
    }
  }
  spawned
}

/// One pack of up to `MAX_PACK_SIZE` mobs from one weighted entry (L3330).
///
/// The first try picks the entry, and its group roll caps the pack (L3332).
/// Each later try moves the position first. A try spawns when it is in
/// range (L3331: `far_enough` for hostiles, `passive_far_enough` for the
/// rest) and the placement rule holds (L3333).
///
/// A hostile pack that starts in a fortress place (`fortress`, spec 9.1)
/// draws from the fortress list in place of the biome's (R526). Each of
/// its tries must itself lie in a fortress place, so that no wither
/// skeleton stands outside one, and its light limit is `FORTRESS_LIGHT`.
#[allow(clippy::too_many_arguments)]
fn spawn_pack(
  s: &mut EntityStore,
  w: &World,
  p: &Player,
  start: BlockPos,
  category: SpawnCategory,
  budget: &mut u64,
  fortress: &dyn Fn(&World, BlockPos) -> bool,
  rng: &mut Rng,
) -> u32 {
  let content: &'static Content = w.content();
  let biome = w.biome(start).expect("spawnable chunks are loaded");
  let listed = category == SpawnCategory::Monster && fortress(w, start);
  let tries_cap = if listed {
    FORTRESS_GROUP
  } else {
    MAX_TRIES_PER_PACK
  };
  let tries = 1 + rng.below(tries_cap);
  let (mob, limit) = if listed {
    let Some(mob) = fortress_pick(rng) else {
      return 0;
    };
    (mob, FORTRESS_GROUP)
  } else {
    let entries = biome_list(content.biome(biome), category);
    if lands_on_absent(biome, category, entries, rng) {
      return 0;
    }
    let Some(entry) = weighted_pick(entries, rng) else {
      return 0;
    };
    let group = u32::try_from(
      rng.range_i32(i32::from(entry.min_group), i32::from(entry.max_group)),
    )
    .expect("group sizes are not negative");
    (entry.mob, pack_limit(entry.mob, group))
  };
  let def = content.mob(mob);
  if w.difficulty == Difficulty::Peaceful && !def.allowed_in_peaceful {
    return 0;
  }
  let player = BlockPos::containing(p.body.pos);
  let mut pos = start;
  let mut pack = 0;
  for attempt in 0..tries {
    if pack >= limit || *budget == 0 {
      break;
    }
    if attempt > 0 {
      pos = offset_try(pos, rng);
    }
    let in_range = if category == SpawnCategory::Monster {
      far_enough(player, pos)
    } else {
      passive_far_enough(player, w.spawn, pos)
    };
    if !in_range {
      continue;
    }
    if listed && !fortress(w, pos) {
      continue;
    }
    if !listed && crowded(s, w, mob, pos) {
      continue;
    }
    let why = SpawnReason::Natural;
    if place_and_summon_in(s, w, mob, pos, why, listed, rng) {
      pack += 1;
      *budget -= 1;
    }
  }
  pack
}

/// Whether a draw from the monster list of `biome` lands on a creature
/// that this game does not have, so that the pack spawns nothing
/// (R543). Only the soul sand valley has such a weight
/// (`SOUL_SAND_ABSENT_WEIGHT`); every other list is drawn among the
/// creatures that exist, as before.
fn lands_on_absent(
  biome: Biome,
  category: SpawnCategory,
  entries: &[SpawnEntry],
  rng: &mut Rng,
) -> bool {
  let valley = biome == Biome::SoulSandValley;
  if !valley || category != SpawnCategory::Monster || entries.is_empty() {
    return false;
  }
  let present: u32 = entries.iter().map(|e| e.weight).sum();
  rng.below(present + SOUL_SAND_ABSENT_WEIGHT) < SOUL_SAND_ABSENT_WEIGHT
}

/// Whether the crowding limit of the soul sand valley refuses a
/// skeleton at `pos` (L3387, R543).
fn crowded(
  s: &EntityStore,
  w: &World,
  kind: MobKind,
  pos: BlockPos,
) -> bool {
  let valley = w.biome(pos) == Some(Biome::SoulSandValley);
  if kind != MobKind::Skeleton || !valley {
    return false;
  }
  let at = Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y),
    f64::from(pos.z) + 0.5,
  );
  crowding_energy(&s.living_feet(kind), at) > SOUL_SAND_ENERGY_BUDGET
}

/// The energy a new skeleton would have at `at` among the living ones
/// at `others`: its charge times the sum of each other's charge over
/// the distance to it.
///
/// APPROX: the spec gives the charge 0.7 and the budget 0.15 and says
/// only that they are "a crowding limit, so the biome is less dense"
/// (L3387). It gives no formula. This one refuses a place within about
/// 3.3 cells of one skeleton, 6.5 of two and 13 of four, so skeletons
/// stand apart and a valley holds fewer of them.
fn crowding_energy(others: &[Vec3], at: Vec3) -> f64 {
  let field: f64 = others
    .iter()
    .map(|o| SOUL_SAND_CHARGE / (*o - at).length().max(CROWD_MIN_DISTANCE))
    .sum();
  SOUL_SAND_CHARGE * field
}

/// The creature that a draw from the fortress list gives, or `None` when
/// the draw lands on a creature that this game does not have (Nether
/// Fortress spec 9.2, four-creatures spec 8.2).
///
/// The wither skeleton holds `FORTRESS_WITHER_WEIGHT` of
/// `FORTRESS_WEIGHT_TOTAL`. One draw in `FORTRESS_SKELETON_ONE_IN` of
/// those gives a skeleton in its place.
fn fortress_pick(rng: &mut Rng) -> Option<MobKind> {
  if rng.below(FORTRESS_WEIGHT_TOTAL) >= FORTRESS_WITHER_WEIGHT {
    return None;
  }
  if rng.below(FORTRESS_SKELETON_ONE_IN) == 0 {
    Some(MobKind::Skeleton)
  } else {
    Some(MobKind::WitherSkeleton)
  }
}

/// The largest pack that a group roll of `group` makes for `kind`, in mobs
/// (Spec 3.1): 5 for the wither skeleton, 4 for the rest.
fn pack_limit(kind: MobKind, group: u32) -> u32 {
  let cap = match kind {
    MobKind::WitherSkeleton => WITHER_PACK_SIZE,
    _ => MAX_PACK_SIZE,
  };
  group.min(cap)
}

/// Whether a hostile at `pos` is more than 24 blocks from the player
/// (Spec 3.1). The test is Euclidean. A hostile is never within 24 cells,
/// so a distance of exactly 24 is refused.
///
/// The player counts as the centre of its containing block, so the +0.5
/// offsets of the two cell centres cancel and the squared distance is an
/// integer (APPROX: the player's exact position is not used).
fn clear_of_player(player: BlockPos, pos: BlockPos) -> bool {
  player.distance_sq(pos) > HOSTILE_MIN_DISTANCE_SQ
}

/// Whether a hostile at `pos` may spawn for the player: more than 24 and
/// at most 128 blocks from the player (Spec 3.1). A hostile past 128
/// blocks would vanish at once, so it is not placed there.
fn far_enough(player: BlockPos, pos: BlockPos) -> bool {
  clear_of_player(player, pos)
    && player.distance_sq(pos) <= HOSTILE_MAX_DISTANCE_SQ
}

/// Whether a passive mob at `pos` is more than 24 blocks from the player
/// and the spawn (L3331). Passive categories keep this rule.
fn passive_far_enough(
  player: BlockPos,
  spawn: BlockPos,
  pos: BlockPos,
) -> bool {
  player.distance_sq(pos) > PASSIVE_MIN_DISTANCE_SQ
    && spawn.distance_sq(pos) > PASSIVE_MIN_DISTANCE_SQ
}

/// Checks the placement rule at `at` and summons `mob` there if it holds.
///
/// Returns whether a mob was spawned. An obstructed or unloaded position
/// is an ordinary failed try, not an error of the caller.
fn place_and_summon(
  s: &mut EntityStore,
  w: &World,
  mob: MobKind,
  at: BlockPos,
  why: SpawnReason,
  rng: &mut Rng,
) -> bool {
  let def = w.content().mob(mob);
  if !placement_ok(w, def, at, rng) {
    return false;
  }
  summon_at(s, w, mob, at, why, rng)
}

/// As `place_and_summon`, with `in_fortress` saying that `at` is a
/// fortress place (spec 9.1), where the fortress light limit applies
/// (R526).
fn place_and_summon_in(
  s: &mut EntityStore,
  w: &World,
  mob: MobKind,
  at: BlockPos,
  why: SpawnReason,
  in_fortress: bool,
  rng: &mut Rng,
) -> bool {
  let def = w.content().mob(mob);
  if !placement_in(w, def, at, in_fortress, rng) {
    return false;
  }
  summon_at(s, w, mob, at, why, rng)
}

/// Summons `mob` with its feet in the middle of the cell `at`. Returns
/// whether a mob was spawned.
fn summon_at(
  s: &mut EntityStore,
  w: &World,
  mob: MobKind,
  at: BlockPos,
  why: SpawnReason,
  rng: &mut Rng,
) -> bool {
  let centre = at.center();
  let feet = Vec3::new(centre.x, f64::from(at.y), centre.z);
  match s.summon(mob, feet, why, w, rng) {
    Ok(_) => true,
    Err(SummonError::Obstructed)
    | Err(SummonError::ChunkNotLoaded)
    | Err(SummonError::OutOfWorld)
    | Err(SummonError::NoSpawnZone) => false,
  }
}

/// Calls one reinforcement zombie near `from`, the feet of the zombie that
/// the player hit (Spec 5.6).
///
/// Each try picks a bearing and a distance from `REINFORCE_MIN_DISTANCE`
/// to `REINFORCE_MAX_DISTANCE`, measured across the ground from cell
/// centres. It then scans `REINFORCE_HEIGHT_SPAN` cells down and up for a
/// spot where a zombie could ordinarily appear (`placement_ok`) and that
/// is more than 24 blocks from `player` (Spec 3.1). A newcomer past 128
/// blocks is left to the despawn rule. The first spot that holds gets the
/// zombie. When no try finds one, nothing appears.
pub(crate) fn reinforce(
  s: &mut EntityStore,
  w: &World,
  from: Vec3,
  player: BlockPos,
  rng: &mut Rng,
) {
  for _ in 0..REINFORCE_TRIES {
    let bearing = rng.next_f64() * TAU;
    let reach = REINFORCE_MIN_DISTANCE
      + rng.next_f64() * (REINFORCE_MAX_DISTANCE - REINFORCE_MIN_DISTANCE);
    let x = from.x + bearing.cos() * reach;
    let z = from.z + bearing.sin() * reach;
    let column = BlockPos::containing(Vec3::new(x, from.y, z));
    let dx = f64::from(column.x) + 0.5 - from.x;
    let dz = f64::from(column.z) + 0.5 - from.z;
    let across = (dx * dx + dz * dz).sqrt();
    let band = REINFORCE_MIN_DISTANCE..=REINFORCE_MAX_DISTANCE;
    if !band.contains(&across) {
      continue;
    }
    for dy in -REINFORCE_HEIGHT_SPAN..=REINFORCE_HEIGHT_SPAN {
      let at = BlockPos::new(column.x, column.y + dy, column.z);
      if !w.dimension.heights.contains_y(at.y) {
        continue;
      }
      if !clear_of_player(player, at) {
        continue;
      }
      let why = SpawnReason::Reinforcement;
      if place_and_summon(s, w, MobKind::Zombie, at, why, rng) {
        return;
      }
    }
  }
}

/// The placement rule of `def` at `at`: its floor and its light (L3343).
fn placement_ok(
  w: &World,
  def: &MobDef,
  at: BlockPos,
  rng: &mut Rng,
) -> bool {
  placement_in(w, def, at, false, rng)
}

/// The placement rule of `def` at `at`, where `in_fortress` says that `at`
/// is a fortress place (spec 9.1, R526).
///
/// In a fortress place a wither skeleton, which no biome list names, takes
/// the rule of a monster, and a monster of the fortress list takes the
/// light limit `FORTRESS_LIGHT`. Nothing else changes. Without a fortress
/// place the wither skeleton still has no route, so it panics.
fn placement_in(
  w: &World,
  def: &MobDef,
  at: BlockPos,
  in_fortress: bool,
  rng: &mut Rng,
) -> bool {
  let Some(floor) = w.block(at.add(0, -1, 0)) else {
    return false;
  };
  let fortress_wither = in_fortress && def.kind == MobKind::WitherSkeleton;
  match def.spawn_rule {
    // Hostiles (Monster) need a solid, opaque floor and light 0 (user
    // rules, which replace the floor and light tests of Spec 8.2.3 for
    // them), and no water in the cells of their body (the owner's rule
    // of R521). The other categories keep the SPAWNABLE_ON floor. No
    // non-hostile mob uses these rules in the roster.
    SpawnRule::MonsterLight | SpawnRule::EnderLight => {
      let info = w.content().blocks.info(floor);
      if def.category == SpawnCategory::Monster {
        let limit = if in_fortress {
          FORTRESS_LIGHT
        } else {
          monster_light_limit(w, at, def.kind)
        };
        hostile_biome_ok(w, at)
          && hostile_floor(info.flags, info.opacity)
          && out_of_water(w, def, at)
          && monster_light(w, at, limit, rng)
      } else {
        info.flags.contains(StateFlags::SPAWNABLE_ON)
          && monster_light(w, at, 0, rng)
      }
    }
    SpawnRule::Animal => {
      let grass = w.content().blocks.kind_of(floor) == BlockKind::GrassBlock;
      grass && animal_light(w, at)
    }
    SpawnRule::WolfFloor => {
      let kind = w.content().blocks.kind_of(floor);
      wolf_floor(kind) && animal_light(w, at)
    }
    SpawnRule::RabbitFloor => {
      let kind = w.content().blocks.kind_of(floor);
      rabbit_floor(kind) && animal_light(w, at)
    }
    SpawnRule::FoxFloor => {
      let kind = w.content().blocks.kind_of(floor);
      fox_floor(kind) && animal_light(w, at)
    }
    SpawnRule::ArmadilloFloor => {
      let kind = w.content().blocks.kind_of(floor);
      armadillo_floor(kind) && animal_light(w, at)
    }
    SpawnRule::SandFloor => {
      let kind = w.content().blocks.kind_of(floor);
      sand_floor(kind) && animal_light(w, at)
    }
    // The wither skeleton is placed by the fortress list in a fortress
    // place (R526): it takes the monster rule at the fortress light.
    SpawnRule::Structure if fortress_wither => {
      let info = w.content().blocks.info(floor);
      hostile_biome_ok(w, at)
        && hostile_floor(info.flags, info.opacity)
        && out_of_water(w, def, at)
        && monster_light(w, at, FORTRESS_LIGHT, rng)
    }
    // No other mob of this rule has a route (R430), so reaching this arm
    // means a spawn list was edited wrongly: fail loudly, not refuse.
    SpawnRule::Structure => {
      panic!("{} is placed by structures, not natural spawning", def.name)
    }
  }
}

/// The floor test for a hostile (user rule, in place of SPAWNABLE_ON).
///
/// The top must be solid and opaque. `SOLID` holds `SPAWNABLE_ON` and
/// `REDSTONE_CONDUCTOR`, so leaves and glass fail on it. `FULL_CUBE`
/// fails slabs and other shaped blocks, and opacity must be
/// `FULL_OPACITY`. APPROX: `FULL_CUBE` is read as the solid top face, as
/// the spec names no test.
fn hostile_floor(flags: StateFlags, opacity: u8) -> bool {
  flags.contains(StateFlags::SOLID)
    && flags.contains(StateFlags::FULL_CUBE)
    && opacity == FULL_OPACITY
}

/// Whether no cell that the body of `def` fills at `at` holds water (the
/// owner's rule, 2026-12-03: "mobs can't spawn in water, hostile mobs").
///
/// A mob appears in the middle of the cell `at`, and no mob is wider than
/// a cell, so its body fills the cells from `at` up to its height, rounded
/// up: two cells for a zombie, three for a wither skeleton. A cell holds
/// water when it is a water block, flowing or still, or a waterlogged
/// block. Lava is not named by the rule; a lava cell fails the light test
/// already.
fn out_of_water(w: &World, def: &MobDef, at: BlockPos) -> bool {
  let cells = def.height.ceil().max(1.0) as i32;
  (0..cells).all(|up| {
    let fluid = w.fluid(at.add(0, up, 0));
    !fluid.is_some_and(|f| f.kind == FluidKind::Water)
  })
}

/// Whether a hostile may stand in the biome at `at` (Spec 3.1).
///
/// No hostile appears in mushroom fields. The deep dark is not in the v1
/// biome enum, so it has no test here. An unloaded cell has no biome and
/// fails.
fn hostile_biome_ok(w: &World, at: BlockPos) -> bool {
  w.biome(at).is_some_and(|biome| biome != Biome::MushroomFields)
}

/// The brightest level a monster of `kind` may stand at `at` (Spec 3.1,
/// 6.2).
///
/// Every monster needs brightness 0, except a skeleton in a soul sand
/// valley, which may stand at `SOUL_SAND_SKELETON_LIGHT` or less (Spec
/// 6.2). That exception covers that biome and that kind only.
fn monster_light_limit(w: &World, at: BlockPos, kind: MobKind) -> u8 {
  let soul_sand = w.biome(at) == Some(Biome::SoulSandValley);
  if kind == MobKind::Skeleton && soul_sand {
    SOUL_SAND_SKELETON_LIGHT
  } else {
    0
  }
}

/// The monster light rule at `at`, with the brightest level `limit`
/// (Spec 1.7.2 (L298 to L300), R362, Spec 6.2).
///
/// The sky and block light of the cell and the darkening of the current
/// weather feed `monster_light_passes`.
fn monster_light(
  w: &World,
  at: BlockPos,
  limit: u8,
  rng: &mut Rng,
) -> bool {
  let (Some(sky), Some(block)) = (w.sky_light(at), w.block_light(at)) else {
    return false;
  };
  let darkening = darkening_for(w.weather.thundering, w.sky_darkening());
  monster_light_passes(sky, block, darkening, limit, rng)
}

/// The sky darkening that spawning uses (Spec 1.7.2 (L300), R362).
///
/// A thunderstorm takes the darkening as 10. Otherwise the current
/// darkening of Spec 1.4.5 (L221) applies.
fn darkening_for(thundering: bool, darkening: u8) -> u8 {
  if thundering {
    THUNDER_DARKENING
  } else {
    darkening
  }
}

/// The monster brightness: the larger of block light and sky light after
/// darkening (Spec 1.7.2 (L300), 1.7.1 (L290)).
///
/// Sky light at or below the darkening counts as 0 (the saturating
/// subtraction), so a cell under cover at night has brightness 0.
fn monster_brightness(sky: u8, block: u8, darkening: u8) -> u8 {
  block.max(sky.saturating_sub(darkening))
}

/// The monster light rule on given light levels (Spec 1.7.2 (L298 to
/// L300), R362, Spec 6.2).
///
/// Sky light must not exceed a roll from 0 to 31 (L298). The monster
/// brightness must then not exceed `limit`. `monster_light_limit` gives 0
/// for every monster but the soul sand valley skeleton (Spec 6.2).
///
/// The brightness rule is a user rule that overrides spec 8.2.3 (L299 to
/// L300). That spec allowed a block light limit, a roll up to the
/// dimension maximum, and the Nether's fixed 7 (Spec 1.2.2 (L102)). None
/// of them applies now, so the Overworld, Nether and End all spawn only at
/// brightness 0 (R362), bar the soul sand skeleton. Block light above the
/// limit gives a brightness above it, and so fails.
fn monster_light_passes(
  sky: u8,
  block: u8,
  darkening: u8,
  limit: u8,
  rng: &mut Rng,
) -> bool {
  if u32::from(sky) > rng.below(SKY_ROLL_SIDES) {
    return false;
  }
  monster_brightness(sky, block, darkening) <= limit
}

/// The animal light rule at `at` (L3339).
fn animal_light(w: &World, at: BlockPos) -> bool {
  let (Some(sky), Some(block)) = (w.sky_light(at), w.block_light(at)) else {
    return false;
  };
  animal_light_passes(sky, block)
}

/// Whether the brighter of sky and block light is above 8 (L3339).
fn animal_light_passes(sky: u8, block: u8) -> bool {
  sky.max(block) > ANIMAL_LIGHT_ABOVE
}

/// Whether a wolf may stand on a block of `kind` (Spec 8.2.4 table,
/// L3351, R435): grass, snow layer, snow block, coarse dirt, or podzol.
/// APPROX: the table's "snow" is read as the snow layer (L1611).
fn wolf_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::GrassBlock
      | BlockKind::SnowLayer
      | BlockKind::SnowBlock
      | BlockKind::CoarseDirt
      | BlockKind::Podzol
  )
}

/// Whether a rabbit may stand on a block of `kind` (Spec 8.2.4 table,
/// L3352, R440): grass, snow layer, snow block, or sand. APPROX: the
/// table's "snow" is read as the snow layer, as the wolf's is (R435).
fn rabbit_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::GrassBlock
      | BlockKind::SnowLayer
      | BlockKind::SnowBlock
      | BlockKind::Sand
  )
}

/// Whether a fox may stand on a block of `kind` (Spec 8.2.4 table, L3356,
/// R441): grass, snow layer, snow block, podzol, or coarse dirt. APPROX:
/// the table's "snow" is read as the snow layer, as the wolf's is (R435).
fn fox_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::GrassBlock
      | BlockKind::SnowLayer
      | BlockKind::SnowBlock
      | BlockKind::Podzol
      | BlockKind::CoarseDirt
  )
}

/// Whether an armadillo may stand on a block of `kind` (Spec 8.2.4 table,
/// L3359, R442): grass, plain or dyed terracotta, red sand, or coarse
/// dirt. APPROX: the terracotta is read as the plain and the 16 dyed
/// blocks, since the spec names no set; glazed terracotta is left out.
fn armadillo_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::GrassBlock
      | BlockKind::Terracotta
      | BlockKind::DyedTerracotta(_)
      | BlockKind::RedSand
      | BlockKind::CoarseDirt
  )
}

/// Whether a camel may stand on a block of `kind` (Spec 8.2.4 table,
/// L3357, R445): any sand block. APPROX: the sand blocks are read as
/// sand, red sand, and suspicious sand (L1609), since the spec names no
/// list of them.
fn sand_floor(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Sand | BlockKind::RedSand | BlockKind::SuspiciousSand
  )
}

/// The spawn list of `category` in a biome (L3370).
fn biome_list(
  def: &'static BiomeDef,
  category: SpawnCategory,
) -> &'static [SpawnEntry] {
  match category {
    SpawnCategory::Monster => def.monsters,
    SpawnCategory::Creature => def.creatures,
    // No biome list names a mob of these five categories yet (APPROX:
    // the roster has none), so their attempts pick no entry and spawn none.
    SpawnCategory::Ambient
    | SpawnCategory::WaterCreature
    | SpawnCategory::WaterAmbient
    | SpawnCategory::UndergroundWaterCreature
    | SpawnCategory::Axolotl => &[],
  }
}

/// Picks an entry by weight, or `None` when no entry has weight (L3372).
fn weighted_pick(
  entries: &[SpawnEntry],
  rng: &mut Rng,
) -> Option<SpawnEntry> {
  let total: u64 = entries.iter().map(|e| u64::from(e.weight)).sum();
  if total == 0 {
    return None;
  }
  let total = u32::try_from(total).expect("spawn weights fit u32");
  let mut remaining = rng.below(total);
  for entry in entries {
    if remaining < entry.weight {
      return Some(*entry);
    }
    remaining -= entry.weight;
  }
  panic!("the draw lies below the total weight");
}

/// A random column inside `chunk`, as block x and z.
fn random_column(chunk: ChunkPos, rng: &mut Rng) -> (i32, i32) {
  let x = chunk.min_block_x() + rng.range_i32(0, CHUNK_WIDTH - 1);
  let z = chunk.min_block_z() + rng.range_i32(0, CHUNK_WIDTH - 1);
  (x, z)
}

/// `from` moved by (0 to 5) minus (0 to 5) on each horizontal axis (L3330).
fn offset_try(from: BlockPos, rng: &mut Rng) -> BlockPos {
  let dx = offset_axis(rng);
  let dz = offset_axis(rng);
  from.add(dx, 0, dz)
}

/// One horizontal offset: (0 to 5) minus (0 to 5) (L3330).
fn offset_axis(rng: &mut Rng) -> i32 {
  let first = rng.range_i32(0, TRY_OFFSET_MAX);
  let second = rng.range_i32(0, TRY_OFFSET_MAX);
  first - second
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
pub(crate) mod tests {
  use super::*;
  use crate::{EntityKind, Mob, NoSpawnZones};
  use haiku_content::{DyeColor, LeafType, RockKind};
  use haiku_core::DimensionHeights;
  use haiku_player::{Body, GameMode};
  use haiku_world::{Chunk, SetBlockFlags};

  fn entry(mob: MobKind, weight: u32) -> SpawnEntry {
    SpawnEntry {
      mob,
      weight,
      min_group: 1,
      max_group: 1,
    }
  }

  #[test]
  fn owner_2026_12_03_caps_are_the_full_values() {
    assert_eq!(category_cap(SpawnCategory::Monster), 70);
    assert_eq!(category_cap(SpawnCategory::Creature), 10);
    assert_eq!(category_cap(SpawnCategory::Ambient), 15);
    assert_eq!(category_cap(SpawnCategory::WaterCreature), 5);
    assert_eq!(category_cap(SpawnCategory::WaterAmbient), 20);
    assert_eq!(category_cap(SpawnCategory::UndergroundWaterCreature), 5);
    assert_eq!(category_cap(SpawnCategory::Axolotl), 5);
  }

  #[test]
  fn owner_2026_12_03_cap_is_the_full_value_for_every_category() {
    // The cap takes no spawn area, so no area can scale it.
    for category in SpawnCategory::ALL {
      let full = u64::from(category.cap());
      assert_eq!(category_cap(category), full, "{category:?}");
    }
  }

  #[test]
  fn spec_8_2_1_max_pack_is_four() {
    assert_eq!(MAX_PACK_SIZE, 4);
    assert_eq!(MAX_TRIES_PER_PACK, 4);
  }

  #[test]
  fn spec_8_2_3_sky_light_above_the_roll_never_spawns() {
    let mut rng = Rng::new(7);
    for _ in 0..500 {
      assert!(!monster_light_passes(32, 0, 0, 0, &mut rng));
    }
  }

  #[test]
  fn spec_8_2_3_block_light_above_the_limit_never_spawns() {
    let mut rng = Rng::new(8);
    for _ in 0..500 {
      assert!(!monster_light_passes(0, 1, 0, 0, &mut rng));
    }
  }

  #[test]
  fn spec_8_2_3_full_darkness_always_passes() {
    let mut rng = Rng::new(9);
    for _ in 0..500 {
      assert!(monster_light_passes(0, 0, 0, 0, &mut rng));
    }
  }

  #[test]
  fn r362_light_1_or_more_never_spawns_in_the_overworld() {
    let mut rng = Rng::new(12);
    for _ in 0..500 {
      // Sky light 1 by day: brightness 1.
      assert!(!monster_light_passes(1, 0, 0, 0, &mut rng));
      // Sky light 12 at night: brightness 1 after darkening 11.
      assert!(!monster_light_passes(12, 0, 11, 0, &mut rng));
    }
    assert_eq!(monster_brightness(12, 0, 11), 1);
  }

  #[test]
  fn r362_a_dark_cave_cell_at_light_0_spawns() {
    let mut rng = Rng::new(13);
    for _ in 0..500 {
      assert!(monster_light_passes(0, 0, 11, 0, &mut rng));
    }
    // Sky light 5 under night darkening 11 is brightness 0. It spawns
    // whenever the sky roll passes, so over 500 tries it spawns at least
    // once.
    let mut spawned = false;
    for _ in 0..500 {
      spawned |= monster_light_passes(5, 0, 11, 0, &mut rng);
    }
    assert!(spawned);
  }

  #[test]
  fn r362_an_open_cell_at_night_has_light_4_and_does_not_spawn() {
    let mut rng = Rng::new(14);
    assert_eq!(monster_brightness(15, 0, 11), 4);
    for _ in 0..500 {
      assert!(!monster_light_passes(15, 0, 11, 0, &mut rng));
    }
  }

  #[test]
  fn r362_thunder_takes_darkening_10_not_a_sky_cap() {
    let mut rng = Rng::new(15);
    assert_eq!(darkening_for(true, 0), 10);
    assert_eq!(darkening_for(true, 11), 10);
    assert_eq!(darkening_for(false, 11), 11);
    assert_eq!(monster_brightness(11, 0, 10), 1);
    assert_eq!(monster_brightness(10, 0, 10), 0);
    for _ in 0..500 {
      assert!(!monster_light_passes(11, 0, 10, 0, &mut rng));
    }
    let mut spawned = false;
    for _ in 0..500 {
      spawned |= monster_light_passes(10, 0, 10, 0, &mut rng);
    }
    assert!(spawned);
  }

  #[test]
  fn r362_passive_light_rule_is_unchanged() {
    assert!(!animal_light_passes(8, 8));
    assert!(animal_light_passes(9, 0));
    assert!(animal_light_passes(0, 9));
    assert!(!animal_light_passes(0, 0));
    // Animals ignore darkening: sky 9 is above 8 at night, where the
    // monster brightness of the same cell is 0.
    assert!(animal_light_passes(9, 0));
    assert_eq!(monster_brightness(9, 0, 11), 0);
  }

  #[test]
  fn issue_hostile_spawn_nether_light_7_is_refused() {
    // The Nether's fixed 7 (Spec 1.2.2 (L102)) no longer lets a hostile
    // spawn: only brightness 0 does, in every dimension.
    let mut rng = Rng::new(11);
    for _ in 0..200 {
      assert!(!monster_light_passes(0, 7, 0, 0, &mut rng));
      assert!(!monster_light_passes(0, 1, 0, 0, &mut rng));
      assert!(monster_light_passes(0, 0, 0, 0, &mut rng));
    }
  }

  #[test]
  fn issue_hostile_spawn_end_light_1_is_refused() {
    // The End's ender exemption (R393) is gone: light 1 fails there too.
    let mut rng = Rng::new(16);
    assert_eq!(monster_brightness(1, 0, 0), 1);
    for _ in 0..500 {
      assert!(!monster_light_passes(1, 0, 0, 0, &mut rng));
    }
  }

  #[test]
  fn issue_hostile_spawn_sky_and_block_light_still_refuse() {
    let mut rng = Rng::new(19);
    for _ in 0..500 {
      assert!(!monster_light_passes(32, 0, 0, 0, &mut rng));
      assert!(!monster_light_passes(0, 1, 0, 0, &mut rng));
    }
  }

  #[test]
  fn issue_hostile_spawn_refused_at_light_1_on_an_opaque_floor() {
    let content = Content::get();
    let grass = content.blocks.default_state(BlockKind::GrassBlock);
    let info = content.blocks.info(grass);
    let mut rng = Rng::new(21);
    assert!(hostile_floor(info.flags, info.opacity));
    for _ in 0..500 {
      assert!(!monster_light_passes(1, 0, 0, 0, &mut rng));
      assert!(!monster_light_passes(0, 1, 0, 0, &mut rng));
    }
  }

  #[test]
  fn spec_8_2_3_animal_light_must_exceed_8() {
    assert!(!animal_light_passes(8, 8));
    assert!(animal_light_passes(9, 0));
    assert!(animal_light_passes(0, 9));
  }

  #[test]
  fn spec_8_2_5_weighted_pick_ignores_zero_weights() {
    let mut rng = Rng::new(11);
    let entries = [entry(MobKind::Pig, 0), entry(MobKind::Cow, 5)];
    for _ in 0..200 {
      let picked = weighted_pick(&entries, &mut rng);
      assert_eq!(picked.map(|e| e.mob), Some(MobKind::Cow));
    }
    assert_eq!(weighted_pick(&[], &mut rng), None);
  }

  #[test]
  fn spec_3_1_a_hostile_needs_more_than_24_and_at_most_128_blocks() {
    let player = BlockPos::new(0, 64, 0);
    assert!(!far_enough(player, BlockPos::new(23, 64, 0)));
    assert!(!far_enough(player, BlockPos::new(24, 64, 0)));
    assert!(far_enough(player, BlockPos::new(25, 64, 0)));
    assert!(far_enough(player, BlockPos::new(0, 64, 128)));
    assert!(!far_enough(player, BlockPos::new(0, 64, 129)));
  }

  #[test]
  fn spec_3_1_hostile_distance_is_geometric() {
    let player = BlockPos::new(0, 64, 0);
    // 17 by 17 is about 24.04 blocks, so it passes. Chebyshev would say 17.
    assert!(far_enough(player, BlockPos::new(17, 64, 17)));
    // 16 by 16 is about 22.6 blocks, so it fails.
    assert!(!far_enough(player, BlockPos::new(16, 64, 16)));
    // 90 by 90 is about 127.3 blocks, so it passes; 91 by 91 is about
    // 128.7 blocks, so it fails.
    assert!(far_enough(player, BlockPos::new(90, 64, 90)));
    assert!(!far_enough(player, BlockPos::new(91, 64, 91)));
  }

  #[test]
  fn spec_8_2_2_passive_far_enough_needs_more_than_24_blocks() {
    let player = BlockPos::new(0, 64, 0);
    let spawn = BlockPos::new(1000, 64, 1000);
    assert!(!passive_far_enough(player, spawn, BlockPos::new(24, 64, 0)));
    assert!(passive_far_enough(player, spawn, BlockPos::new(25, 64, 0)));
  }

  #[test]
  fn spec_8_2_2_passive_far_enough_keeps_the_world_spawn_check() {
    let player = BlockPos::new(0, 64, 0);
    let spawn = BlockPos::new(30, 64, 0);
    // 40 blocks from the player but 10 from the spawn: refused.
    assert!(!passive_far_enough(player, spawn, BlockPos::new(40, 64, 0)));
  }

  /// A world with the chunk at (0, 0) in `biome`: a stone base at y 62, a
  /// grass layer at y 63, and a stone roof at (3, 70, 3) when `roof` is
  /// set (R435).
  fn grass_world(biome: Biome, roof: bool) -> World {
    floor_world(biome, BlockKind::GrassBlock, roof)
  }

  /// As `grass_world`, with `floor` in place of the grass layer (R445).
  pub(crate) fn floor_world(
    biome: Biome,
    floor: BlockKind,
    roof: bool,
  ) -> World {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    for cz in 0..4 {
      for cx in 0..4 {
        chunk.set_biome(cx, cz, biome);
      }
    }
    world.insert_chunk(chunk);
    // A stone base at y 62 gives the snow layer of the floor test a solid
    // top face. Snow on air below breaks, so it would leave no floor.
    let rock = BlockKind::Rock(RockKind::Stone);
    let base = content.blocks.default_state(rock);
    let top = content.blocks.default_state(floor);
    for z in 0..CHUNK_WIDTH {
      for x in 0..CHUNK_WIDTH {
        world
          .set_block(BlockPos::new(x, 62, z), base, SetBlockFlags::DEFAULT)
          .expect("a loaded block takes stone");
        world
          .set_block(BlockPos::new(x, 63, z), top, SetBlockFlags::DEFAULT)
          .expect("a loaded block takes its floor");
      }
    }
    if roof {
      let stone = content.blocks.default_state(rock);
      world
        .set_block(BlockPos::new(3, 70, 3), stone, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes stone");
    }
    world.finish_chunk(ChunkPos::new(0, 0));
    world.spawn = BlockPos::new(1000, 64, 1000);
    world
  }

  /// A world with `floor` at y 63 over a stone base at y 62, under a stone
  /// ceiling at y 70 over the whole chunk. Every cell at y 64 has sky light
  /// 0 and block light 0 (R362), so only the floor decides a hostile spawn.
  /// The chunk is plains.
  pub(crate) fn sealed_world(floor: BlockKind) -> World {
    sealed_world_in(Biome::Plains, floor)
  }

  /// As `sealed_world`, with every cell of the chunk in `biome`.
  pub(crate) fn sealed_world_in(biome: Biome, floor: BlockKind) -> World {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    for cz in 0..4 {
      for cx in 0..4 {
        chunk.set_biome(cx, cz, biome);
      }
    }
    world.insert_chunk(chunk);
    let rock = BlockKind::Rock(RockKind::Stone);
    let base = content.blocks.default_state(rock);
    let top = content.blocks.default_state(floor);
    for z in 0..CHUNK_WIDTH {
      for x in 0..CHUNK_WIDTH {
        world
          .set_block(BlockPos::new(x, 62, z), base, SetBlockFlags::DEFAULT)
          .expect("a loaded block takes stone");
        world
          .set_block(BlockPos::new(x, 63, z), top, SetBlockFlags::DEFAULT)
          .expect("a loaded block takes its floor");
        world
          .set_block(BlockPos::new(x, 70, z), base, SetBlockFlags::DEFAULT)
          .expect("a loaded block takes stone");
      }
    }
    world.finish_chunk(ChunkPos::new(0, 0));
    world
  }

  #[test]
  fn issue_hostile_spawn_needs_a_solid_opaque_floor() {
    let content = Content::get();
    let zombie = content.mob(MobKind::Zombie);
    let at = BlockPos::new(8, 64, 8);
    let cases = [
      (BlockKind::GrassBlock, true),
      (BlockKind::Rock(RockKind::Stone), true),
      (BlockKind::Glass, false),
    ];
    for (floor, ok) in cases {
      let world = sealed_world(floor);
      let mut rng = Rng::new(20);
      let got = placement_ok(&world, zombie, at, &mut rng);
      assert_eq!(got, ok, "a hostile on {floor:?}");
    }
  }

  #[test]
  fn issue_hostile_spawn_refused_on_leaves_and_slabs() {
    let content = Content::get();
    let zombie = content.mob(MobKind::Zombie);
    let at = BlockPos::new(8, 64, 8);
    let cases = [
      BlockKind::Leaves(LeafType::Oak),
      BlockKind::RockSlab(RockKind::Stone),
    ];
    for floor in cases {
      let world = sealed_world(floor);
      let mut rng = Rng::new(22);
      let got = placement_ok(&world, zombie, at, &mut rng);
      assert!(!got, "a hostile on {floor:?}");
    }
  }

  /// A player far from the test cells and from the world spawn (R435).
  fn far_player() -> Player {
    let at = Vec3::new(200.5, 64.0, 200.5);
    Player::new(at, GameMode::Survival, Content::get())
  }

  /// The number of mobs of `kind` in `store` (R435).
  fn count_kind(store: &EntityStore, kind: MobKind) -> usize {
    store
      .ids()
      .into_iter()
      .filter_map(|id| match store.get(id).map(|e| &e.kind) {
        Some(EntityKind::Mob(mob)) => Some(mob.kind),
        _ => None,
      })
      .filter(|found| *found == kind)
      .count()
  }

  /// Runs `rounds` creature pack attempts at (8, 64, 8) of a grass world
  /// in `biome`, and returns the mobs of `kind` that they leave (R435).
  fn spawns_of(biome: Biome, kind: MobKind, rounds: u32) -> usize {
    spawns_on(biome, BlockKind::GrassBlock, kind, rounds)
  }

  /// As `spawns_of`, on a world whose floor is `floor` (R445).
  fn spawns_on(
    biome: Biome,
    floor: BlockKind,
    kind: MobKind,
    rounds: u32,
  ) -> usize {
    spawns_in(biome, floor, kind, SpawnCategory::Creature, rounds)
  }

  /// As `spawns_on`, for any spawn category: the mobs of `kind` that
  /// `rounds` pack attempts of `category` leave.
  fn spawns_in(
    biome: Biome,
    floor: BlockKind,
    kind: MobKind,
    category: SpawnCategory,
    rounds: u32,
  ) -> usize {
    let world = floor_world(biome, floor, false);
    let player = far_player();
    let mut store = EntityStore::new(Content::get());
    let mut rng = Rng::new(435);
    let mut budget: u64 = 1 << 20;
    let start = BlockPos::new(8, 64, 8);
    for _ in 0..rounds {
      spawn_pack(
        &mut store,
        &world,
        &player,
        start,
        category,
        &mut budget,
        &no_fortress,
        &mut rng,
      );
    }
    count_kind(&store, kind)
  }

  #[test]
  fn r435_a_wolf_spawns_in_a_forest_and_never_in_a_desert() {
    assert!(spawns_of(Biome::Forest, MobKind::Wolf, 300) > 0);
    assert_eq!(spawns_of(Biome::Desert, MobKind::Wolf, 300), 0);
    let desert = Content::get().biome(Biome::Desert);
    assert!(desert.creatures.iter().all(|e| e.mob != MobKind::Wolf));
  }

  #[test]
  fn r435_a_horse_spawns_in_plains() {
    assert!(spawns_of(Biome::Plains, MobKind::Horse, 300) > 0);
  }

  #[test]
  fn r435_a_wolf_needs_one_of_its_five_floors() {
    let content = Content::get();
    let mut world = grass_world(Biome::Plains, false);
    let wolf = content.mob(MobKind::Wolf);
    let horse = content.mob(MobKind::Horse);
    let mut rng = Rng::new(436);
    let cases = [
      (BlockKind::GrassBlock, true),
      (BlockKind::SnowLayer, true),
      (BlockKind::SnowBlock, true),
      (BlockKind::CoarseDirt, true),
      (BlockKind::Podzol, true),
      (BlockKind::Rock(RockKind::Stone), false),
    ];
    for (x, (floor, wolf_ok)) in (0..).zip(cases) {
      let state = content.blocks.default_state(floor);
      world
        .set_block(BlockPos::new(x, 63, 0), state, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes a floor");
      let at = BlockPos::new(x, 64, 0);
      let wolf_got = placement_ok(&world, wolf, at, &mut rng);
      assert_eq!(wolf_got, wolf_ok, "a wolf on {floor:?}");
      let horse_ok = floor == BlockKind::GrassBlock;
      let horse_got = placement_ok(&world, horse, at, &mut rng);
      assert_eq!(horse_got, horse_ok, "a horse on {floor:?}");
    }
  }

  #[test]
  fn r435_passive_spawns_keep_the_r362_light_rule() {
    let content = Content::get();
    let world = grass_world(Biome::Forest, true);
    let roofed = BlockPos::new(3, 64, 3);
    let open = BlockPos::new(9, 64, 9);
    let mut rng = Rng::new(437);
    assert_eq!(world.sky_light(roofed), Some(0), "the roof shades it");
    // The monster rule passes at brightness 0, but the passive rule needs
    // light above 8, so the same roofed cell takes no wolf or horse.
    assert!(monster_light(&world, roofed, 0, &mut rng));
    let wolf = content.mob(MobKind::Wolf);
    let horse = content.mob(MobKind::Horse);
    assert!(!placement_ok(&world, wolf, roofed, &mut rng));
    assert!(!placement_ok(&world, horse, roofed, &mut rng));
    assert!(placement_ok(&world, wolf, open, &mut rng));
    assert!(placement_ok(&world, horse, open, &mut rng));
  }

  /// The biomes whose creature list names a rabbit (R440): Meadow, Cherry
  /// Grove, Flower Forest, Dappled Forest, the four taiga types, Grove,
  /// Desert, Snowy Plains, Ice Spikes, and Snowy Slopes.
  const RABBIT_BIOMES: [Biome; 13] = [
    Biome::Meadow,
    Biome::CherryGrove,
    Biome::FlowerForest,
    Biome::DappledForest,
    Biome::Taiga,
    Biome::SnowyTaiga,
    Biome::OldGrowthPineTaiga,
    Biome::OldGrowthSpruceTaiga,
    Biome::Grove,
    Biome::Desert,
    Biome::SnowyPlains,
    Biome::IceSpikes,
    Biome::SnowySlopes,
  ];

  #[test]
  fn r440_a_rabbit_spawns_in_each_listed_biome_and_in_no_other() {
    for biome in Biome::ALL {
      let spawned = spawns_of(biome, MobKind::Rabbit, 300);
      if RABBIT_BIOMES.contains(&biome) {
        assert!(spawned > 0, "{biome:?} spawns no rabbit");
      } else {
        assert_eq!(spawned, 0, "{biome:?} spawns a rabbit");
      }
    }
  }

  #[test]
  fn r440_a_rabbit_needs_one_of_its_four_floors() {
    let content = Content::get();
    let mut world = grass_world(Biome::Plains, false);
    let rabbit = content.mob(MobKind::Rabbit);
    let mut rng = Rng::new(440);
    let cases = [
      (BlockKind::GrassBlock, true),
      (BlockKind::SnowLayer, true),
      (BlockKind::SnowBlock, true),
      (BlockKind::Sand, true),
      (BlockKind::CoarseDirt, false),
      (BlockKind::Rock(RockKind::Stone), false),
    ];
    for (x, (floor, ok)) in (0..).zip(cases) {
      let state = content.blocks.default_state(floor);
      world
        .set_block(BlockPos::new(x, 63, 0), state, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes a floor");
      let at = BlockPos::new(x, 64, 0);
      let got = placement_ok(&world, rabbit, at, &mut rng);
      assert_eq!(got, ok, "a rabbit on {floor:?}");
    }
  }

  /// The biomes whose creature list names a fox (R441): the four taiga
  /// types, Dappled Forest, and Grove.
  const FOX_BIOMES: [Biome; 6] = [
    Biome::Taiga,
    Biome::SnowyTaiga,
    Biome::OldGrowthPineTaiga,
    Biome::OldGrowthSpruceTaiga,
    Biome::DappledForest,
    Biome::Grove,
  ];

  #[test]
  fn r441_a_fox_spawns_in_each_listed_biome_and_in_no_other() {
    for biome in Biome::ALL {
      let spawned = spawns_of(biome, MobKind::Fox, 300);
      if FOX_BIOMES.contains(&biome) {
        assert!(spawned > 0, "{biome:?} spawns no fox");
      } else {
        assert_eq!(spawned, 0, "{biome:?} spawns a fox");
      }
    }
  }

  #[test]
  fn r441_a_fox_needs_one_of_its_five_floors() {
    let content = Content::get();
    let mut world = grass_world(Biome::Plains, false);
    let fox = content.mob(MobKind::Fox);
    let mut rng = Rng::new(441);
    let cases = [
      (BlockKind::GrassBlock, true),
      (BlockKind::SnowLayer, true),
      (BlockKind::SnowBlock, true),
      (BlockKind::Podzol, true),
      (BlockKind::CoarseDirt, true),
      (BlockKind::Sand, false),
      (BlockKind::Rock(RockKind::Stone), false),
    ];
    for (x, (floor, ok)) in (0..).zip(cases) {
      let state = content.blocks.default_state(floor);
      world
        .set_block(BlockPos::new(x, 63, 0), state, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes a floor");
      let at = BlockPos::new(x, 64, 0);
      let got = placement_ok(&world, fox, at, &mut rng);
      assert_eq!(got, ok, "a fox on {floor:?}");
    }
  }

  /// The biomes whose creature list names an armadillo (R442): the three
  /// savanna types and the three badlands types.
  const ARMADILLO_BIOMES: [Biome; 6] = [
    Biome::Savanna,
    Biome::SavannaPlateau,
    Biome::WindsweptSavanna,
    Biome::Badlands,
    Biome::ErodedBadlands,
    Biome::WoodedBadlands,
  ];

  #[test]
  fn r442_an_armadillo_spawns_in_each_listed_biome_and_in_no_other() {
    for biome in Biome::ALL {
      let spawned = spawns_of(biome, MobKind::Armadillo, 300);
      if ARMADILLO_BIOMES.contains(&biome) {
        assert!(spawned > 0, "{biome:?} spawns no armadillo");
      } else {
        assert_eq!(spawned, 0, "{biome:?} spawns an armadillo");
      }
    }
  }

  #[test]
  fn r442_an_armadillo_needs_one_of_its_five_floors() {
    let content = Content::get();
    let mut world = grass_world(Biome::Savanna, false);
    let armadillo = content.mob(MobKind::Armadillo);
    let mut rng = Rng::new(442);
    let cases = [
      (BlockKind::GrassBlock, true),
      (BlockKind::Terracotta, true),
      (BlockKind::DyedTerracotta(DyeColor::Red), true),
      (BlockKind::RedSand, true),
      (BlockKind::CoarseDirt, true),
      (BlockKind::GlazedTerracotta(DyeColor::White), false),
      (BlockKind::Sand, false),
      (BlockKind::Rock(RockKind::Stone), false),
    ];
    for (x, (floor, ok)) in (0..).zip(cases) {
      let state = content.blocks.default_state(floor);
      world
        .set_block(BlockPos::new(x, 63, 0), state, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes a floor");
      let at = BlockPos::new(x, 64, 0);
      let got = placement_ok(&world, armadillo, at, &mut rng);
      assert_eq!(got, ok, "an armadillo on {floor:?}");
    }
  }

  #[test]
  fn r444_a_llama_spawns_in_the_four_biomes_the_spec_names() {
    for biome in [
      Biome::SavannaPlateau,
      Biome::WindsweptHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptForest,
    ] {
      assert!(spawns_of(biome, MobKind::Llama, 500) > 0, "{biome:?}");
    }
  }

  #[test]
  fn r444_a_llama_spawns_in_no_other_biome() {
    let listed = [
      Biome::SavannaPlateau,
      Biome::WindsweptHills,
      Biome::WindsweptGravellyHills,
      Biome::WindsweptForest,
    ];
    for biome in Biome::ALL {
      if listed.contains(&biome) {
        continue;
      }
      assert_eq!(spawns_of(biome, MobKind::Llama, 60), 0, "{biome:?}");
    }
  }

  #[test]
  fn r445_a_camel_spawns_in_the_desert_on_sand() {
    let spawned =
      spawns_on(Biome::Desert, BlockKind::Sand, MobKind::Camel, 500);
    assert!(spawned > 0, "the desert lists the camel (L3417)");
  }

  #[test]
  fn r445_a_camel_spawns_in_no_other_biome() {
    for biome in Biome::ALL {
      if biome == Biome::Desert {
        continue;
      }
      let spawned = spawns_on(biome, BlockKind::Sand, MobKind::Camel, 60);
      assert_eq!(spawned, 0, "{biome:?}");
    }
  }

  #[test]
  fn r445_a_camel_needs_a_sand_block_under_it() {
    let content = Content::get();
    let mut world = floor_world(Biome::Desert, BlockKind::Sand, false);
    let camel = content.mob(MobKind::Camel);
    let mut rng = Rng::new(445);
    let cases = [
      (BlockKind::Sand, true),
      (BlockKind::RedSand, true),
      (BlockKind::SuspiciousSand, true),
      (BlockKind::GrassBlock, false),
      (BlockKind::Rock(RockKind::Stone), false),
    ];
    for (x, (floor, camel_ok)) in (0..).zip(cases) {
      let state = content.blocks.default_state(floor);
      world
        .set_block(BlockPos::new(x, 63, 0), state, SetBlockFlags::DEFAULT)
        .expect("a loaded block takes a floor");
      let at = BlockPos::new(x, 64, 0);
      let got = placement_ok(&world, camel, at, &mut rng);
      assert_eq!(got, camel_ok, "a camel on {floor:?}");
    }
  }

  #[test]
  fn spec_5_6_a_reinforcement_appears_7_to_40_cells_from_the_zombie() {
    let content = Content::get();
    let from = Vec3::new(1.5, 64.0, 1.5);
    let player = BlockPos::new(-20, 64, 1);
    let mut spawned = 0;
    for seed in 0..40 {
      let world = sealed_world(BlockKind::GrassBlock);
      let mut store = EntityStore::new(content);
      let mut rng = Rng::new(seed);
      reinforce(&mut store, &world, from, player, &mut rng);
      for id in store.ids() {
        if store.reason(id) != Some(SpawnReason::Reinforcement) {
          continue;
        }
        spawned += 1;
        let at = store.get(id).map(|e| e.body.pos);
        let at = at.expect("the newcomer is in the store");
        let across = (at.x - from.x).hypot(at.z - from.z);
        assert!((7.0..=40.0).contains(&across), "{across} cells away");
      }
    }
    assert!(spawned > 0, "a reinforcement in 40 tries");
  }

  #[test]
  fn spec_5_6_no_reinforcement_appears_without_a_zombie_floor() {
    let content = Content::get();
    let from = Vec3::new(1.5, 64.0, 1.5);
    let player = BlockPos::new(-20, 64, 1);
    for seed in 0..10 {
      let world = sealed_world(BlockKind::Glass);
      let mut store = EntityStore::new(content);
      let mut rng = Rng::new(seed);
      reinforce(&mut store, &world, from, player, &mut rng);
      assert!(store.is_empty(), "no spot on glass, seed {seed}");
    }
  }

  /// A player standing at height 64 over (`x`, `z`), for the spawn tests.
  fn player_at(x: f64, z: f64) -> Player {
    Player::new(Vec3::new(x, 64.0, z), GameMode::Survival, Content::get())
  }

  /// The cells of every mob in `store` (Spec 3.1).
  fn mob_cells(store: &EntityStore) -> Vec<BlockPos> {
    store
      .ids()
      .into_iter()
      .filter_map(|id| store.get(id))
      .filter(|e| matches!(e.kind, EntityKind::Mob(_)))
      .map(|e| BlockPos::containing(e.body.pos))
      .collect()
  }

  /// The cells of the mobs that `rounds` Monster pack attempts from `start`
  /// leave in `world`, with the player at `player` (Spec 3.1).
  fn hostile_cells(
    world: &World,
    player: &Player,
    start: BlockPos,
    seed: u64,
    rounds: u32,
  ) -> Vec<BlockPos> {
    let mut store = EntityStore::new(Content::get());
    let mut rng = Rng::new(seed);
    let mut budget: u64 = 1 << 20;
    for _ in 0..rounds {
      spawn_pack(
        &mut store,
        world,
        player,
        start,
        SpawnCategory::Monster,
        &mut budget,
        &no_fortress,
        &mut rng,
      );
    }
    mob_cells(&store)
  }

  #[test]
  fn spec_3_1_a_hostile_is_refused_at_23_blocks_and_allowed_at_25() {
    let world = sealed_world(BlockKind::GrassBlock);
    let start = BlockPos::new(8, 64, 8);
    let near = player_at(31.5, 8.5);
    let far = player_at(33.5, 8.5);
    let near_cell = BlockPos::containing(near.body.pos);
    let far_cell = BlockPos::containing(far.body.pos);
    assert_eq!(near_cell.distance_sq(start), 529, "23 blocks");
    assert_eq!(far_cell.distance_sq(start), 625, "25 blocks");
    assert!(!far_enough(near_cell, start));
    assert!(far_enough(far_cell, start));
    let mut allowed = 0;
    for seed in 0..8 {
      for cell in hostile_cells(&world, &near, start, seed, 4) {
        assert!(
          near_cell.distance_sq(cell) > HOSTILE_MIN_DISTANCE_SQ,
          "{cell:?} is within 24 blocks of the player, seed {seed}"
        );
      }
      allowed += hostile_cells(&world, &far, start, seed, 4).len();
    }
    assert!(allowed > 0, "no hostile at 25 blocks");
  }

  #[test]
  fn spec_3_1_a_reinforcement_is_refused_within_24_blocks_of_the_player() {
    let content = Content::get();
    let from = Vec3::new(1.5, 64.0, 1.5);
    let near = BlockPos::new(12, 64, 8);
    let far = BlockPos::new(-20, 64, 1);
    let mut near_spawns = 0;
    let mut far_spawns = 0;
    for seed in 0..40 {
      let world = sealed_world(BlockKind::GrassBlock);
      let mut rng = Rng::new(seed);
      let mut store = EntityStore::new(content);
      reinforce(&mut store, &world, from, near, &mut rng);
      near_spawns += store.len();
      let mut store = EntityStore::new(content);
      reinforce(&mut store, &world, from, far, &mut rng);
      far_spawns += store.len();
    }
    assert_eq!(near_spawns, 0, "a reinforcement within 24 blocks");
    assert!(far_spawns > 0, "no reinforcement on the control");
  }

  #[test]
  fn spec_3_1_no_hostile_spawns_in_mushroom_fields() {
    let content = Content::get();
    let start = BlockPos::new(8, 64, 8);
    let player = player_at(33.5, 8.5);
    let plains = sealed_world(BlockKind::GrassBlock);
    let fields =
      sealed_world_in(Biome::MushroomFields, BlockKind::GrassBlock);
    let zombie = content.mob(MobKind::Zombie);
    let mut rng = Rng::new(31);
    assert!(placement_ok(&plains, zombie, start, &mut rng));
    assert!(!placement_ok(&fields, zombie, start, &mut rng));
    let mut plains_spawns = 0;
    for seed in 0..8 {
      let cells = hostile_cells(&fields, &player, start, seed, 4);
      assert!(cells.is_empty(), "a hostile in mushroom fields, {seed}");
      plains_spawns += hostile_cells(&plains, &player, start, seed, 4).len();
    }
    assert!(plains_spawns > 0, "the control spawns in plains");
  }

  /// Fills the layer `y` of the sealed world's chunk with still water.
  fn flood_layer(world: &mut World, y: i32) {
    let water = Content::get().blocks.default_state(BlockKind::Water);
    for z in 0..CHUNK_WIDTH {
      for x in 0..CHUNK_WIDTH {
        world
          .set_block(BlockPos::new(x, y, z), water, SetBlockFlags::RAW)
          .expect("a loaded block takes water");
      }
    }
  }

  #[test]
  fn r521_no_hostile_spawns_with_its_body_in_water() {
    // The owner's rule (2026-12-03): hostile mobs cannot spawn in water.
    // The sealed world is dark, with a grass floor at y 63, so only the
    // water decides.
    let content = Content::get();
    let at = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(31);
    let dry = sealed_world(BlockKind::GrassBlock);
    let mut feet = sealed_world(BlockKind::GrassBlock);
    flood_layer(&mut feet, 64);
    let mut head = sealed_world(BlockKind::GrassBlock);
    flood_layer(&mut head, 65);
    let mut above = sealed_world(BlockKind::GrassBlock);
    flood_layer(&mut above, 66);
    let land = [MobKind::Zombie, MobKind::Skeleton, MobKind::Creeper];
    for kind in land {
      let def = content.mob(kind);
      assert!(def.height > 1.0 && def.height <= 2.0, "{kind:?} is 2 tall");
      assert!(placement_ok(&dry, def, at, &mut rng), "{kind:?} on land");
      assert!(!placement_ok(&feet, def, at, &mut rng), "{kind:?}, feet");
      assert!(!placement_ok(&head, def, at, &mut rng), "{kind:?}, head");
      // Water over the head does not touch the body.
      assert!(placement_ok(&above, def, at, &mut rng), "{kind:?}, above");
    }
    // The wither skeleton is 2.4 tall, so the third cell counts for it.
    // It is placed by its structure and has no natural placement rule,
    // so the water test is asked directly.
    let wither = content.mob(MobKind::WitherSkeleton);
    assert!(wither.height > 2.0 && wither.height <= 3.0);
    assert!(out_of_water(&dry, wither, at));
    assert!(!out_of_water(&feet, wither, at));
    assert!(!out_of_water(&head, wither, at));
    assert!(!out_of_water(&above, wither, at));
    let zombie = content.mob(MobKind::Zombie);
    assert!(out_of_water(&above, zombie, at), "two cells for a zombie");
  }

  #[test]
  fn r521_a_flooded_cave_spawns_no_hostile_pack() {
    // The same rule through the pack spawner: a dark, flooded chamber
    // gets no hostile in any of 8 seeds, and the dry one does.
    let start = BlockPos::new(8, 64, 8);
    let player = player_at(33.5, 8.5);
    let dry = sealed_world(BlockKind::GrassBlock);
    let mut wet = sealed_world(BlockKind::GrassBlock);
    for y in 64..70 {
      flood_layer(&mut wet, y);
    }
    let mut dry_spawns = 0;
    for seed in 0..8 {
      let cells = hostile_cells(&wet, &player, start, seed, 4);
      assert!(cells.is_empty(), "a hostile in water, seed {seed}");
      dry_spawns += hostile_cells(&dry, &player, start, seed, 4).len();
    }
    assert!(dry_spawns > 0, "the control spawns on dry ground");
  }

  #[test]
  fn spec_2_peaceful_spawns_no_hostile() {
    let content = Content::get();
    let hostiles = [
      MobKind::Zombie,
      MobKind::Skeleton,
      MobKind::Creeper,
      MobKind::WitherSkeleton,
    ];
    for kind in hostiles {
      let allowed = content.mob(kind).allowed_in_peaceful;
      assert!(!allowed, "{kind:?} is allowed on Peaceful");
    }
    let mut world = sealed_world(BlockKind::GrassBlock);
    world.difficulty = Difficulty::Peaceful;
    let start = BlockPos::new(8, 64, 8);
    let player = player_at(33.5, 8.5);
    for seed in 0..8 {
      let cells = hostile_cells(&world, &player, start, seed, 4);
      assert!(cells.is_empty(), "a hostile on Peaceful, seed {seed}");
    }
  }

  #[test]
  fn spec_3_1_a_zombie_is_refused_at_light_1_and_allowed_at_light_0() {
    let world = sealed_world(BlockKind::GrassBlock);
    let at = BlockPos::new(8, 64, 8);
    let limit = monster_light_limit(&world, at, MobKind::Zombie);
    assert_eq!(limit, 0, "the ordinary world allows brightness 0 only");
    let zombie = Content::get().mob(MobKind::Zombie);
    let mut rng = Rng::new(31);
    assert!(placement_ok(&world, zombie, at, &mut rng));
    for _ in 0..200 {
      assert!(monster_light_passes(0, 0, 0, limit, &mut rng));
      assert!(!monster_light_passes(0, 1, 0, limit, &mut rng));
    }
  }

  #[test]
  fn r543_a_valley_draw_keeps_the_skeleton_at_20_in_71() {
    // L3387: Skeleton 20, Ghast 50, Enderman 1. The two that this game
    // lacks keep their weight and spawn nothing.
    let content = Content::get();
    let valley = content.biome(Biome::SoulSandValley);
    let entries = biome_list(valley, SpawnCategory::Monster);
    assert_eq!(entries.len(), 1, "only the skeleton exists");
    assert_eq!(entries[0].weight, 20);
    let mut rng = Rng::new(543);
    let draws = 71_000;
    let kept = (0..draws)
      .filter(|_| {
        !lands_on_absent(
          Biome::SoulSandValley,
          SpawnCategory::Monster,
          entries,
          &mut rng,
        )
      })
      .count();
    let share = kept as f64 / f64::from(draws);
    assert!((share - 20.0 / 71.0).abs() < 0.01, "share {share}");
    // No other biome and no other category loses a draw.
    let plains = biome_list(
      content.biome(Biome::Plains),
      SpawnCategory::Monster,
    );
    for _ in 0..1000 {
      assert!(!lands_on_absent(
        Biome::Plains,
        SpawnCategory::Monster,
        plains,
        &mut rng
      ));
      assert!(!lands_on_absent(
        Biome::SoulSandValley,
        SpawnCategory::Creature,
        entries,
        &mut rng
      ));
    }
  }

  #[test]
  fn r543_the_crowding_energy_keeps_skeletons_apart() {
    // L3387: charge 0.7, budget 0.15. One skeleton refuses a place
    // nearer than 0.49 / 0.15, about 3.27 cells.
    let at = Vec3::new(0.5, 64.0, 0.5);
    let one = |d: f64| [Vec3::new(0.5 + d, 64.0, 0.5)];
    assert!(crowding_energy(&[], at) == 0.0, "an empty valley is free");
    assert!(crowding_energy(&one(3.0), at) > SOUL_SAND_ENERGY_BUDGET);
    assert!(crowding_energy(&one(3.5), at) < SOUL_SAND_ENERGY_BUDGET);
    // Four at 12 cells are too many, four at 14 are not.
    let ring = |d: f64| {
      [
        Vec3::new(0.5 + d, 64.0, 0.5),
        Vec3::new(0.5 - d, 64.0, 0.5),
        Vec3::new(0.5, 64.0, 0.5 + d),
        Vec3::new(0.5, 64.0, 0.5 - d),
      ]
    };
    assert!(crowding_energy(&ring(12.0), at) > SOUL_SAND_ENERGY_BUDGET);
    assert!(crowding_energy(&ring(14.0), at) < SOUL_SAND_ENERGY_BUDGET);
    // Two in one place give a finite figure.
    assert!(crowding_energy(&[at], at).is_finite());
  }

  #[test]
  fn r543_only_a_valley_skeleton_is_held_by_the_crowding_limit() {
    let floor = BlockKind::Rock(RockKind::Stone);
    let valley = sealed_world_in(Biome::SoulSandValley, floor);
    let plains = sealed_world(floor);
    let at = BlockPos::new(8, 64, 8);
    let mut s = EntityStore::new(Content::get());
    let mut rng = Rng::new(5);
    let near = Vec3::new(9.5, 64.0, 8.5);
    let why = SpawnReason::Command;
    s.summon(MobKind::Skeleton, near, why, &valley, &mut rng)
      .expect("a skeleton stands beside the cell");
    assert!(crowded(&s, &valley, MobKind::Skeleton, at));
    assert!(!crowded(&s, &plains, MobKind::Skeleton, at), "not in plains");
    assert!(!crowded(&s, &valley, MobKind::Zombie, at), "not a zombie");
    let far = BlockPos::new(14, 64, 14);
    assert!(!crowded(&s, &valley, MobKind::Skeleton, far), "far enough");
  }

  #[test]
  fn spec_6_2_a_soul_sand_skeleton_is_allowed_at_light_7_and_refused_at_8() {
    let floor = BlockKind::GrassBlock;
    let soul_sand = floor_world(Biome::SoulSandValley, floor, false);
    let at = BlockPos::new(8, 64, 8);
    let limit = monster_light_limit(&soul_sand, at, MobKind::Skeleton);
    assert_eq!(limit, 7, "the soul sand valley skeleton");
    assert_eq!(monster_light_limit(&soul_sand, at, MobKind::Zombie), 0);
    assert_eq!(monster_light_limit(&soul_sand, at, MobKind::Creeper), 0);
    let plains = floor_world(Biome::Plains, floor, false);
    assert_eq!(monster_light_limit(&plains, at, MobKind::Skeleton), 0);
    let mut rng = Rng::new(62);
    for _ in 0..200 {
      assert!(monster_light_passes(0, 7, 0, limit, &mut rng));
      assert!(!monster_light_passes(0, 8, 0, limit, &mut rng));
    }
  }

  #[test]
  fn spec_3_1_a_wither_pack_is_capped_at_5_and_a_zombie_pack_at_4() {
    assert_eq!(pack_limit(MobKind::WitherSkeleton, 9), 5);
    assert_eq!(pack_limit(MobKind::WitherSkeleton, 4), 4);
    assert_eq!(pack_limit(MobKind::Zombie, 9), 4);
    assert_eq!(pack_limit(MobKind::Zombie, 3), 3);
    assert_eq!(pack_limit(MobKind::Creeper, 5), 4);
    assert_eq!(pack_limit(MobKind::Skeleton, 5), 4);
  }

  /// Adds `count` zombies with their feet at `feet` to `store` (R435).
  ///
  /// The cap counts every mob of the store, so these zombies need no
  /// loaded chunk of their own for the test.
  fn add_zombies(store: &mut EntityStore, count: u32, feet: Vec3) {
    let content = Content::get();
    let mut rng = Rng::new(100);
    for _ in 0..count {
      let mob = Mob::new(MobKind::Zombie, content, &mut rng);
      let params = Mob::body_params(content.mob(MobKind::Zombie), false);
      let body = Body::new(feet, params);
      store.spawn(EntityKind::Mob(mob), body, SpawnReason::Command);
    }
  }

  #[test]
  fn owner_2026_12_03_seventy_far_zombies_leave_no_monster_room() {
    let content = Content::get();
    let world = sealed_world(BlockKind::GrassBlock);
    let player = player_at(40.5, 8.5);
    let spawnable = [ChunkPos::new(0, 0)];
    for seed in 0..5 {
      let mut store = EntityStore::new(content);
      // 100 blocks east of the player, outside the spawnable chunk.
      add_zombies(&mut store, 70, Vec3::new(140.5, 64.0, 8.5));
      let mut spawner = NaturalSpawner::new();
      let mut rng = Rng::new(seed);
      for _ in 0..3000 {
        spawner.tick(&mut store, &world, &player, &spawnable, &mut rng);
      }
      assert_eq!(store.count(SpawnCategory::Monster), 70, "seed {seed}");
      assert_eq!(store.len(), 70, "seed {seed}");
    }
  }

  #[test]
  fn owner_2026_12_03_sixty_nine_far_zombies_leave_one_monster_room() {
    let content = Content::get();
    let world = sealed_world(BlockKind::GrassBlock);
    let player = player_at(40.5, 8.5);
    let here = BlockPos::containing(player.body.pos);
    let spawnable = [ChunkPos::new(0, 0)];
    let mut spawned_near = 0;
    for seed in 0..5 {
      let mut store = EntityStore::new(content);
      add_zombies(&mut store, 69, Vec3::new(140.5, 64.0, 8.5));
      let mut spawner = NaturalSpawner::new();
      let mut rng = Rng::new(seed);
      for _ in 0..3000 {
        spawner.tick(&mut store, &world, &player, &spawnable, &mut rng);
      }
      let monsters = store.count(SpawnCategory::Monster);
      assert!(monsters <= 70, "seed {seed} holds {monsters} monsters");
      for cell in mob_cells(&store) {
        if cell.chunk() == ChunkPos::new(0, 0) {
          assert!(far_enough(here, cell), "seed {seed} spawned at {cell:?}");
          spawned_near += 1;
        }
      }
    }
    assert!(spawned_near > 0, "no seed of five spawned a monster nearby");
  }

  #[test]
  fn s9_natural_hostiles_are_not_persistent() {
    let world = sealed_world(BlockKind::GrassBlock);
    let player = player_at(33.5, 8.5);
    let start = BlockPos::new(8, 64, 8);
    let mut spawned = 0;
    for seed in 0..8 {
      let mut store = EntityStore::new(Content::get());
      let mut rng = Rng::new(seed);
      let mut budget: u64 = 1 << 20;
      for _ in 0..4 {
        spawn_pack(
          &mut store,
          &world,
          &player,
          start,
          SpawnCategory::Monster,
          &mut budget,
          &no_fortress,
          &mut rng,
        );
      }
      for id in store.ids() {
        if let Some(EntityKind::Mob(mob)) = store.get(id).map(|e| &e.kind) {
          spawned += 1;
          assert!(!mob.persistent, "seed {seed}: {:?}", mob.kind);
        }
      }
    }
    assert!(spawned > 0, "no hostile spawned to check");
  }

  /// The nether bricks block, the floor of a fortress.
  fn bricks() -> BlockKind {
    BlockKind::Rock(RockKind::NetherBricks)
  }

  /// A fortress lookup that holds every cell with x in `0..=to_x`.
  fn west_of(to_x: i32) -> impl Fn(&World, BlockPos) -> bool {
    move |_, at| (0..=to_x).contains(&at.x)
  }

  /// A fortress lookup that holds every cell.
  fn everywhere(_: &World, _: BlockPos) -> bool {
    true
  }

  /// The mobs of `store` as (kind, cell).
  fn mobs_of(store: &EntityStore) -> Vec<(MobKind, BlockPos)> {
    store
      .ids()
      .into_iter()
      .filter_map(|id| store.get(id))
      .filter_map(|e| match &e.kind {
        EntityKind::Mob(mob) => {
          Some((mob.kind, BlockPos::containing(e.body.pos)))
        }
        _ => None,
      })
      .collect()
  }

  /// One Monster pack from `start` in `world`, in a fresh store, with the
  /// fortress lookup `fortress`. Returns the mobs it leaves.
  fn one_pack(
    world: &World,
    player: &Player,
    start: BlockPos,
    fortress: &dyn Fn(&World, BlockPos) -> bool,
    rng: &mut Rng,
  ) -> Vec<(MobKind, BlockPos)> {
    let mut store = EntityStore::new(Content::get());
    let mut budget: u64 = 1 << 20;
    spawn_pack(
      &mut store,
      world,
      player,
      start,
      SpawnCategory::Monster,
      &mut budget,
      fortress,
      rng,
    );
    mobs_of(&store)
  }

  #[test]
  fn r526_a_fortress_draw_gives_8_in_28_and_4_wither_to_1_skeleton() {
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let player = player_at(40.5, 8.5);
    let start = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(526);
    let (mut attempts, mut withers, mut skeletons) = (0, 0, 0);
    for _ in 0..4000 {
      attempts += 1;
      let kinds: Vec<MobKind> =
        one_pack(&world, &player, start, &everywhere, &mut rng)
          .into_iter()
          .map(|(kind, _)| kind)
          .collect();
      let Some(first) = kinds.first() else {
        continue;
      };
      assert!(
        kinds.iter().all(|k| k == first),
        "a pack holds one kind: {kinds:?}"
      );
      match first {
        MobKind::WitherSkeleton => withers += 1,
        MobKind::Skeleton => skeletons += 1,
        other => panic!("the fortress list gave {other:?}"),
      }
    }
    let spawning = f64::from(withers + skeletons) / f64::from(attempts);
    assert!(
      (spawning - 8.0 / 28.0).abs() < 0.03,
      "{} of {attempts} attempts spawned, not near 8 in 28",
      withers + skeletons
    );
    let share = f64::from(skeletons) / f64::from(withers + skeletons);
    assert!(
      (share - 0.2).abs() < 0.05,
      "{skeletons} skeletons to {withers} wither skeletons, not 1 to 4"
    );
  }

  #[test]
  fn r526_a_fortress_pack_never_exceeds_5_and_can_reach_5() {
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let player = player_at(40.5, 8.5);
    let start = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(5261);
    let mut largest = 0;
    for _ in 0..3000 {
      let pack = one_pack(&world, &player, start, &everywhere, &mut rng);
      assert!(pack.len() <= 5, "a pack of {}", pack.len());
      largest = largest.max(pack.len());
    }
    assert_eq!(largest, 5, "no pack of 5 in 3000 attempts");
  }

  #[test]
  fn r526_a_wither_skeleton_stands_only_in_a_fortress_place() {
    // The fortress holds the cells with x up to 7. Packs start on both
    // sides of the line, and their tries drift across it.
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let player = player_at(40.5, 8.5);
    let place = west_of(7);
    let mut rng = Rng::new(5262);
    let (mut inside, mut outside) = (0, 0);
    for start_x in [2, 5, 7, 8, 10, 13] {
      let start = BlockPos::new(start_x, 64, 8);
      for _ in 0..1500 {
        for (kind, at) in one_pack(&world, &player, start, &place, &mut rng)
        {
          assert!(
            place(&world, at),
            "{kind:?} stands outside the fortress at {at:?}"
          );
          inside += 1;
        }
      }
    }
    assert!(inside > 0, "nothing spawned inside the fortress");
    // Nether wastes has no spawn list here, so outside it nothing spawns.
    let start = BlockPos::new(12, 64, 8);
    for _ in 0..1500 {
      let pack = one_pack(&world, &player, start, &place, &mut rng);
      outside += pack.len();
    }
    assert_eq!(outside, 0, "creatures spawned outside the fortress");
  }

  #[test]
  fn r526_no_wither_skeleton_without_a_fortress_in_any_biome() {
    let player = player_at(40.5, 8.5);
    let start = BlockPos::new(8, 64, 8);
    let biomes = [Biome::NetherWastes, Biome::SoulSandValley, Biome::Plains];
    for biome in biomes {
      let world = sealed_world_in(biome, bricks());
      let mut rng = Rng::new(5263);
      let mut total = 0;
      for _ in 0..1500 {
        let pack =
          one_pack(&world, &player, start, &no_fortress, &mut rng);
        total += pack.len();
        assert!(
          pack.iter().all(|(k, _)| *k != MobKind::WitherSkeleton),
          "a wither skeleton in {biome:?} outside a fortress"
        );
      }
      if biome != Biome::NetherWastes {
        assert!(total > 0, "the control {biome:?} spawns its own list");
      }
    }
  }

  #[test]
  fn r526_light_7_allows_and_light_8_refuses_in_a_fortress_place() {
    let content = Content::get();
    let mut world = sealed_world_in(Biome::NetherWastes, bricks());
    // A torch gives 14 at its own cell and one less for each cell away.
    let torch = BlockPos::new(2, 64, 8);
    let state = content.blocks.default_state(BlockKind::Torch);
    world
      .set_block(torch, state, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes a torch");
    world.process_light(usize::MAX);
    let seven = torch.add(7, 0, 0);
    let eight = torch.add(6, 0, 0);
    assert_eq!(world.block_light(seven), Some(7));
    assert_eq!(world.block_light(eight), Some(8));
    let mut rng = Rng::new(5264);
    for kind in [MobKind::WitherSkeleton, MobKind::Skeleton] {
      let def = content.mob(kind);
      for _ in 0..100 {
        let allowed = placement_in(&world, def, seven, true, &mut rng);
        assert!(allowed, "{kind:?} at light 7");
        let refused = !placement_in(&world, def, eight, true, &mut rng);
        assert!(refused, "{kind:?} at light 8");
      }
    }
    // Outside a fortress place the ordinary limit of 0 holds at light 7.
    let zombie = content.mob(MobKind::Zombie);
    assert!(!placement_in(&world, zombie, seven, false, &mut rng));
  }

  #[test]
  fn r526_a_fortress_wither_needs_room_a_floor_and_dry_cells() {
    let content = Content::get();
    let wither = content.mob(MobKind::WitherSkeleton);
    let at = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(5265);
    let on_bricks = sealed_world_in(Biome::NetherWastes, bricks());
    assert!(placement_in(&on_bricks, wither, at, true, &mut rng));
    let stone = BlockKind::Rock(RockKind::Stone);
    let mut flooded = sealed_world_in(Biome::NetherWastes, stone);
    flood_layer(&mut flooded, 66);
    // The third cell of its 2.4 high body holds water.
    assert!(!placement_in(&flooded, wither, at, true, &mut rng));
    // No floor: air under the cell.
    let hover = BlockPos::new(8, 66, 8);
    assert!(!placement_in(&on_bricks, wither, hover, true, &mut rng));
  }

  #[test]
  #[should_panic(expected = "placed by structures")]
  fn r526_a_wither_skeleton_outside_a_fortress_place_still_panics() {
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let wither = Content::get().mob(MobKind::WitherSkeleton);
    let at = BlockPos::new(8, 64, 8);
    placement_in(&world, wither, at, false, &mut Rng::new(1));
  }

  #[test]
  fn r526_nothing_spawns_on_peaceful_in_a_fortress() {
    let mut world = sealed_world_in(Biome::NetherWastes, bricks());
    world.difficulty = Difficulty::Peaceful;
    let player = player_at(40.5, 8.5);
    let start = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(5266);
    for _ in 0..1500 {
      let pack = one_pack(&world, &player, start, &everywhere, &mut rng);
      assert!(pack.is_empty(), "{pack:?} on Peaceful");
    }
  }

  #[test]
  fn r526_a_fortress_pack_keeps_24_cells_from_the_player() {
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let player = player_at(31.5, 8.5);
    let here = BlockPos::containing(player.body.pos);
    let start = BlockPos::new(8, 64, 8);
    let mut rng = Rng::new(5267);
    let mut spawned = 0;
    for _ in 0..1500 {
      for (_, at) in one_pack(&world, &player, start, &everywhere, &mut rng)
      {
        assert!(far_enough(here, at), "{at:?} is within 24 cells");
        spawned += 1;
      }
    }
    assert!(spawned > 0, "no creature spawned on the control side");
  }

  #[test]
  fn r526_the_tick_spawns_wither_skeletons_only_with_a_fortress() {
    let content = Content::get();
    let world = sealed_world_in(Biome::NetherWastes, bricks());
    let player = player_at(40.5, 8.5);
    let spawnable = [ChunkPos::new(0, 0)];
    let mut withers = 0;
    for seed in 0..3 {
      let mut store = EntityStore::new(content);
      let mut spawner = NaturalSpawner::new();
      let mut rng = Rng::new(seed);
      for _ in 0..3000 {
        spawner.tick_with_fortress(
          &mut store,
          &world,
          &player,
          &spawnable,
          &everywhere,
          &mut rng,
        );
      }
      let kinds: Vec<MobKind> =
        mobs_of(&store).into_iter().map(|(k, _)| k).collect();
      withers += kinds
        .iter()
        .filter(|k| **k == MobKind::WitherSkeleton)
        .count();
      let monsters = store.count(SpawnCategory::Monster);
      assert!(monsters <= 70, "seed {seed}: {monsters} against the cap");
      assert!(
        kinds
          .iter()
          .all(|k| matches!(k, MobKind::WitherSkeleton | MobKind::Skeleton)),
        "seed {seed}: {kinds:?}"
      );
    }
    assert!(withers > 0, "no wither skeleton in three runs");
    let mut store = EntityStore::new(content);
    let mut spawner = NaturalSpawner::new();
    let mut rng = Rng::new(9);
    for _ in 0..3000 {
      spawner.tick(&mut store, &world, &player, &spawnable, &mut rng);
    }
    assert_eq!(store.len(), 0, "the plain tick knows no fortress");
  }

  /// Zones that hold the cells with x in `0..=to_x`, any y and z.
  fn zones_west_of(to_x: i32) -> NoSpawnZones {
    NoSpawnZones::from_boxes(vec![(
      [0, -64, -64],
      [to_x, 320, 64],
    )])
  }

  #[test]
  fn r532_no_hostile_pack_appears_inside_a_no_spawn_zone() {
    let world = sealed_world(BlockKind::GrassBlock);
    let start = BlockPos::new(8, 64, 8);
    let player = player_at(60.5, 8.5);
    let mut inside_without = 0;
    let mut outside_with = 0;
    for seed in 0..40 {
      let plain = hostile_cells(&world, &player, start, seed, 4);
      inside_without += plain.iter().filter(|c| c.x <= 7).count();
      let mut store = EntityStore::new(Content::get());
      store.set_no_spawn_zones(zones_west_of(7));
      let mut rng = Rng::new(seed);
      let mut budget: u64 = 1 << 20;
      for _ in 0..4 {
        spawn_pack(
          &mut store,
          &world,
          &player,
          start,
          SpawnCategory::Monster,
          &mut budget,
          &no_fortress,
          &mut rng,
        );
      }
      for cell in mob_cells(&store) {
        assert!(cell.x >= 8, "a hostile appeared inside the zone: {cell:?}");
        outside_with += 1;
      }
    }
    assert!(inside_without > 0, "the control never reached the zone");
    assert!(outside_with > 0, "nothing spawned beside the zone");
  }

  #[test]
  fn r532_no_reinforcement_appears_inside_a_no_spawn_zone() {
    let content = Content::get();
    let from = Vec3::new(1.5, 64.0, 1.5);
    let player = BlockPos::new(-20, 64, 1);
    let mut control = 0;
    for seed in 0..40 {
      let world = sealed_world(BlockKind::GrassBlock);
      let mut rng = Rng::new(seed);
      let mut store = EntityStore::new(content);
      reinforce(&mut store, &world, from, player, &mut rng);
      control += store.len();
      let mut store = EntityStore::new(content);
      store.set_no_spawn_zones(zones_west_of(15));
      reinforce(&mut store, &world, from, player, &mut rng);
      assert_eq!(store.len(), 0, "a reinforcement in the zone");
    }
    assert!(control > 0, "no reinforcement on the control");
  }

  #[test]
  fn r532_a_zone_keeps_out_hostiles_only_and_only_natural_ones() {
    let world = sealed_world(BlockKind::GrassBlock);
    let at = BlockPos::new(5, 64, 5);
    let mut rng = Rng::new(3);
    let mut store = EntityStore::new(Content::get());
    store.set_no_spawn_zones(zones_west_of(15));
    let natural = SpawnReason::Natural;
    assert!(!summon_at(
      &mut store,
      &world,
      MobKind::Zombie,
      at,
      natural,
      &mut rng
    ));
    assert!(summon_at(
      &mut store,
      &world,
      MobKind::Cow,
      at,
      natural,
      &mut rng
    ));
    let command = SpawnReason::Command;
    assert!(summon_at(
      &mut store,
      &world,
      MobKind::Zombie,
      BlockPos::new(9, 64, 9),
      command,
      &mut rng
    ));
  }
}
