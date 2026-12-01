//! NaturalSpawner: natural spawning and creatures at world generation.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_content::{
  BiomeDef, BlockKind, Content, MobDef, MobKind, SpawnCategory, SpawnEntry,
  SpawnRule, StateFlags,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionType, Rng, Vec3, CHUNK_WIDTH,
};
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

/// Chunks in the 17 by 17 area the caps are scaled to (L3323, R49).
const SPAWN_AREA_CHUNKS: u64 = 289;

/// Packs tried per category in each chunk attempt (L3327).
const PACKS_PER_ATTEMPT: u32 = 3;

/// Tries per pack run from 1 to this many (L3330).
const MAX_TRIES_PER_PACK: u32 = 4;

/// Each try moves by (0 to 5) minus (0 to 5) on each horizontal axis
/// (L3330).
const TRY_OFFSET_MAX: i32 = 5;

/// The squared distance, in blocks squared, that must be exceeded from a
/// player and from the world spawn (L3331).
const MIN_DISTANCE_SQ: i64 = 576;

/// The default largest pack, in mobs (L3333).
const MAX_PACK_SIZE: u32 = 4;

/// The sky roll is uniform from 0 to 31, so 32 sides (L3337).
const SKY_ROLL_SIDES: u32 = 32;

/// The sky darkening that spawning takes during a thunderstorm (Spec
/// 1.7.2 (L300), the reading ruled on in R360 and R362). It replaces the
/// sky cap of Spec 8.2.3 (L3337).
const THUNDER_DARKENING: u8 = 10;

/// Animals need a light above this level (L3339).
const ANIMAL_LIGHT_ABOVE: u8 = 8;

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
  /// Monsters are attempted every tick and creatures once every 400
  /// ticks (L3323), each only while the game rules allow it (L3466). A
  /// category's budget is `cap() x spawnable.len() / 289` (R49) less the
  /// mobs of that category already in `spawnable`. This is also the
  /// per-player cap of L3323, since v1 has one player. Returns the number
  /// of mobs spawned.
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
    let area = u64::try_from(spawnable.len()).expect("chunk count fits u64");
    let set: HashSet<ChunkPos> = spawnable.iter().copied().collect();
    let mut spawned = 0;
    for category in [SpawnCategory::Monster, SpawnCategory::Creature] {
      if !category_active(category, w) {
        continue;
      }
      let cap = category_cap(category, area);
      let mut budget = cap.saturating_sub(s.count_in(category, &set));
      for chunk in spawnable {
        if budget == 0 {
          break;
        }
        spawned +=
          attempt_chunk(s, w, p, *chunk, category, &mut budget, rng);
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

/// The mob budget of `category` over `area` chunks (L3323, R49).
fn category_cap(category: SpawnCategory, area: u64) -> u64 {
  u64::from(category.cap()) * area / SPAWN_AREA_CHUNKS
}

/// One chunk attempt for `category`: up to three packs (L3327).
///
/// A starting block that conducts redstone abandons the rest of the
/// attempt (L3329). Returns the number of mobs spawned.
fn attempt_chunk(
  s: &mut EntityStore,
  w: &World,
  p: &Player,
  chunk: ChunkPos,
  category: SpawnCategory,
  budget: &mut u64,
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
    spawned += spawn_pack(s, w, p, start, category, budget, rng);
    if *budget == 0 {
      break;
    }
  }
  spawned
}

/// One pack of up to `MAX_PACK_SIZE` mobs from one weighted entry (L3330).
///
/// The first try picks the entry, and its group roll caps the pack (L3332).
/// Each later try moves the position first. A try spawns when it lies
/// beyond 24 blocks from the player and the spawn (L3331) and the
/// placement rule holds (L3333).
fn spawn_pack(
  s: &mut EntityStore,
  w: &World,
  p: &Player,
  start: BlockPos,
  category: SpawnCategory,
  budget: &mut u64,
  rng: &mut Rng,
) -> u32 {
  let content: &'static Content = w.content();
  let biome = w.biome(start).expect("spawnable chunks are loaded");
  let tries = 1 + rng.below(MAX_TRIES_PER_PACK);
  let entries = biome_list(content.biome(biome), category);
  let Some(entry) = weighted_pick(entries, rng) else {
    return 0;
  };
  let def = content.mob(entry.mob);
  if w.difficulty == Difficulty::Peaceful && !def.allowed_in_peaceful {
    return 0;
  }
  let group = u32::try_from(
    rng.range_i32(i32::from(entry.min_group), i32::from(entry.max_group)),
  )
  .expect("group sizes are not negative");
  let limit = group.min(MAX_PACK_SIZE);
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
    if !far_enough(player, w.spawn, pos) {
      continue;
    }
    let why = SpawnReason::Natural;
    if place_and_summon(s, w, entry.mob, pos, why, rng) {
      pack += 1;
      *budget -= 1;
    }
  }
  pack
}

/// Whether `pos` is more than 24 blocks from the player and the spawn
/// (L3331).
fn far_enough(player: BlockPos, spawn: BlockPos, pos: BlockPos) -> bool {
  player.distance_sq(pos) > MIN_DISTANCE_SQ
    && spawn.distance_sq(pos) > MIN_DISTANCE_SQ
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
  let centre = at.center();
  let feet = Vec3::new(centre.x, f64::from(at.y), centre.z);
  match s.summon(mob, feet, why, w, rng) {
    Ok(_) => true,
    Err(SummonError::Obstructed)
    | Err(SummonError::ChunkNotLoaded)
    | Err(SummonError::OutOfWorld) => false,
  }
}

/// The placement rule of `def` at `at`: its floor and its light (L3343).
fn placement_ok(
  w: &World,
  def: &MobDef,
  at: BlockPos,
  rng: &mut Rng,
) -> bool {
  let Some(floor) = w.block(at.add(0, -1, 0)) else {
    return false;
  };
  match def.spawn_rule {
    SpawnRule::MonsterLight | SpawnRule::EnderLight => {
      let flags = w.content().blocks.info(floor).flags;
      let exempt = brightness_exempt(&w.dimension, def.spawn_rule);
      flags.contains(StateFlags::SPAWNABLE_ON)
        && monster_light(w, at, exempt, rng)
    }
    SpawnRule::Animal => {
      let grass = w.content().blocks.kind_of(floor) == BlockKind::GrassBlock;
      grass && animal_light(w, at)
    }
    // No biome list names such a mob (R430), so reaching this arm means
    // a spawn list was edited wrongly: fail loudly rather than refuse.
    SpawnRule::Structure => {
      panic!("{} is placed by structures, not natural spawning", def.name)
    }
  }
}

/// The monster light rule at `at` (Spec 1.7.2 (L298 to L300), R362).
///
/// `exempt` lifts the light-level-0 requirement (R393), see
/// `brightness_exempt`.
fn monster_light(
  w: &World,
  at: BlockPos,
  exempt: bool,
  rng: &mut Rng,
) -> bool {
  let (Some(sky), Some(block)) = (w.sky_light(at), w.block_light(at)) else {
    return false;
  };
  let darkening = darkening_for(w.weather.thundering, w.sky_darkening());
  monster_light_passes(
    sky,
    block,
    darkening,
    w.dimension.monster_block_light_limit,
    (
      w.dimension.monster_light_max,
      w.dimension.monster_light_fixed,
    ),
    exempt,
    rng,
  )
}

/// Whether a mob under `rule` in `dimension` is exempt from the
/// light-level-0 requirement of R362 (R393).
///
/// Only the `EnderLight` rule in the End is exempt (user ruling R390
/// item 2). The End is identified by its rules, since `World` holds a
/// `DimensionType` and not a `DimensionId`. Sky light (Spec 1.7.2 L298)
/// and block light (L299) still apply in the End.
fn brightness_exempt(dimension: &DimensionType, rule: SpawnRule) -> bool {
  rule == SpawnRule::EnderLight && *dimension == DimensionType::END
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
/// L300), R362).
///
/// Sky light must not exceed a roll from 0 to 31 (L298). Block light must
/// not exceed the dimension's limit (L299). The monster brightness must
/// not exceed a roll from 0 to the dimension's monster light maximum, or
/// the maximum itself where the dimension fixes it (the Nether's 7, Spec
/// 1.2.2 (L102)). The Overworld maximum is 0 by the R362 ruling (user
/// ruling R360 item 3, in place of the spec's 7), so only brightness 0
/// spawns there. `exempt` skips the brightness test altogether (R393,
/// endermen in the End); the sky and block tests still run.
fn monster_light_passes(
  sky: u8,
  block: u8,
  darkening: u8,
  block_limit: u8,
  (level_max, fixed): (u8, bool),
  exempt: bool,
  rng: &mut Rng,
) -> bool {
  if u32::from(sky) > rng.below(SKY_ROLL_SIDES) {
    return false;
  }
  if block > block_limit {
    return false;
  }
  if exempt {
    return true;
  }
  let level = u32::from(monster_brightness(sky, block, darkening));
  if fixed {
    return level <= u32::from(level_max);
  }
  level <= rng.below(u32::from(level_max) + 1)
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

/// The spawn list of `category` in a biome (L3370).
fn biome_list(
  def: &'static BiomeDef,
  category: SpawnCategory,
) -> &'static [SpawnEntry] {
  match category {
    SpawnCategory::Monster => def.monsters,
    SpawnCategory::Creature => def.creatures,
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
mod tests {
  use super::*;

  /// The Overworld monster light: block light 0 and a draw top of 0 (R362).
  const OVERWORLD: (u8, bool) = (0, false);

  fn entry(mob: MobKind, weight: u32) -> SpawnEntry {
    SpawnEntry {
      mob,
      weight,
      min_group: 1,
      max_group: 1,
    }
  }

  #[test]
  fn spec_8_2_1_caps_scale_with_the_289_chunk_area() {
    assert_eq!(category_cap(SpawnCategory::Monster, 289), 70);
    assert_eq!(category_cap(SpawnCategory::Creature, 289), 10);
    assert_eq!(category_cap(SpawnCategory::Monster, 144), 34);
    assert_eq!(category_cap(SpawnCategory::Creature, 144), 4);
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
      assert!(!monster_light_passes(
        32, 0, 0, 0, OVERWORLD, false, &mut rng
      ));
    }
  }

  #[test]
  fn spec_8_2_3_block_light_above_the_limit_never_spawns() {
    let mut rng = Rng::new(8);
    for _ in 0..500 {
      assert!(!monster_light_passes(
        0, 1, 0, 0, OVERWORLD, false, &mut rng
      ));
    }
  }

  #[test]
  fn spec_8_2_3_full_darkness_always_passes() {
    let mut rng = Rng::new(9);
    for _ in 0..500 {
      assert!(monster_light_passes(
        0, 0, 0, 0, OVERWORLD, false, &mut rng
      ));
    }
  }

  #[test]
  fn r362_light_1_or_more_never_spawns_in_the_overworld() {
    let mut rng = Rng::new(12);
    for _ in 0..500 {
      // Sky light 1 by day: brightness 1.
      assert!(!monster_light_passes(
        1, 0, 0, 0, OVERWORLD, false, &mut rng
      ));
      // Sky light 12 at night: brightness 1 after darkening 11.
      assert!(!monster_light_passes(
        12, 0, 11, 0, OVERWORLD, false, &mut rng
      ));
    }
    assert_eq!(monster_brightness(12, 0, 11), 1);
  }

  #[test]
  fn r362_a_dark_cave_cell_at_light_0_spawns() {
    let mut rng = Rng::new(13);
    for _ in 0..500 {
      assert!(monster_light_passes(
        0, 0, 11, 0, OVERWORLD, false, &mut rng
      ));
    }
    // Sky light 5 under night darkening 11 is brightness 0. It spawns
    // whenever the sky roll passes, so over 500 tries it spawns at least
    // once.
    let mut spawned = false;
    for _ in 0..500 {
      spawned |=
        monster_light_passes(5, 0, 11, 0, OVERWORLD, false, &mut rng);
    }
    assert!(spawned);
  }

  #[test]
  fn r362_an_open_cell_at_night_has_light_4_and_does_not_spawn() {
    let mut rng = Rng::new(14);
    assert_eq!(monster_brightness(15, 0, 11), 4);
    for _ in 0..500 {
      assert!(!monster_light_passes(
        15, 0, 11, 0, OVERWORLD, false, &mut rng
      ));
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
      assert!(!monster_light_passes(
        11, 0, 10, 0, OVERWORLD, false, &mut rng
      ));
    }
    let mut spawned = false;
    for _ in 0..500 {
      spawned |=
        monster_light_passes(10, 0, 10, 0, OVERWORLD, false, &mut rng);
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
  fn spec_1_2_2_nether_spawns_at_light_7_and_never_at_8() {
    let mut rng = Rng::new(11);
    for _ in 0..200 {
      assert!(monster_light_passes(
        0, 7, 0, 15, (7, true), false, &mut rng
      ));
      assert!(!monster_light_passes(
        0, 8, 0, 15, (7, true), false, &mut rng
      ));
    }
  }

  #[test]
  fn r393_an_ender_light_mob_spawns_at_light_1_in_the_end() {
    let mut rng = Rng::new(16);
    let end = DimensionType::END;
    let exempt = brightness_exempt(&end, SpawnRule::EnderLight);
    assert!(exempt);
    assert_eq!(monster_brightness(1, 0, 0), 1);
    let top = end.monster_light_max;
    let fixed = end.monster_light_fixed;
    let mut spawned = false;
    for _ in 0..500 {
      spawned |= monster_light_passes(
        1, 0, 0, end.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      );
    }
    assert!(spawned);
  }

  #[test]
  fn r393_an_ender_light_mob_does_not_spawn_at_light_1_in_the_overworld() {
    let mut rng = Rng::new(17);
    let over = DimensionType::OVERWORLD;
    let exempt = brightness_exempt(&over, SpawnRule::EnderLight);
    assert!(!exempt);
    let top = over.monster_light_max;
    let fixed = over.monster_light_fixed;
    for _ in 0..500 {
      assert!(!monster_light_passes(
        1, 0, 0, over.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      ));
    }
  }

  #[test]
  fn r393_other_hostiles_still_need_light_0_in_the_end() {
    let mut rng = Rng::new(18);
    let end = DimensionType::END;
    let exempt = brightness_exempt(&end, SpawnRule::MonsterLight);
    assert!(!exempt);
    let top = end.monster_light_max;
    let fixed = end.monster_light_fixed;
    for _ in 0..500 {
      assert!(!monster_light_passes(
        1, 0, 0, end.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      ));
      assert!(monster_light_passes(
        0, 0, 0, end.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      ));
    }
  }

  #[test]
  fn r393_the_exemption_keeps_the_sky_and_block_tests() {
    let mut rng = Rng::new(19);
    let end = DimensionType::END;
    let exempt = brightness_exempt(&end, SpawnRule::EnderLight);
    assert!(exempt);
    let top = end.monster_light_max;
    let fixed = end.monster_light_fixed;
    for _ in 0..500 {
      assert!(!monster_light_passes(
        32, 0, 0, end.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      ));
      assert!(!monster_light_passes(
        0, 1, 0, end.monster_block_light_limit, (top, fixed), exempt,
        &mut rng,
      ));
    }
  }

  #[test]
  fn r393_the_exemption_needs_the_ender_rule_and_the_end() {
    let end = DimensionType::END;
    let over = DimensionType::OVERWORLD;
    let nether = DimensionType::NETHER;
    assert!(brightness_exempt(&end, SpawnRule::EnderLight));
    assert!(!brightness_exempt(&end, SpawnRule::MonsterLight));
    assert!(!brightness_exempt(&over, SpawnRule::EnderLight));
    assert!(!brightness_exempt(&nether, SpawnRule::EnderLight));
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
  fn spec_8_2_2_far_enough_needs_more_than_24_blocks() {
    let player = BlockPos::new(0, 64, 0);
    let spawn = BlockPos::new(1000, 64, 1000);
    assert!(!far_enough(player, spawn, BlockPos::new(24, 64, 0)));
    assert!(far_enough(player, spawn, BlockPos::new(25, 64, 0)));
  }
}
