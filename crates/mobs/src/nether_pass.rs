//! NetherPass: one tick of monster spawning in the Nether (R555).
//!
//! The rules are those of the owner's document "Minecraft 26.3 Nether
//! skeleton spawn spec", named the skeleton spec below: skeletons in soul
//! sand valleys and in fortresses, and the wither skeleton beside them in
//! the fortress list. It is newer than the four-creatures spec (6.2, 8.2)
//! and the game description (L3323 to L3333, L3387), and wins where they
//! differ. What it does not speak about stays as those two give it: the
//! floor, the water rule, the no-spawn zones and the packs of 5 of the
//! wither skeleton.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Biome, MobKind, SpawnCategory, SpawnEntry, StateFlags};
use haiku_core::{Aabb, BlockPos, ChunkPos, Rng, Vec3};
use haiku_player::Player;
use haiku_world::{Difficulty, HeightmapKind, World};

use crate::entity_store::EntityStore;
use crate::natural_spawner::{
  biome_list, clear_of_player, far_enough, offset_try, pack_limit,
  placement_in, random_column, summon_at, weighted_pick,
  MAX_TRIES_PER_PACK, PACKS_PER_ATTEMPT,
};
use crate::spawn_reason::SpawnReason;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The chunks of one player's spawn area, 17 by 17. The monster cap of the
/// Nether is the cap of the category times the spawnable chunks over this
/// (skeleton spec, Spawn cycle, step 1).
const PLAYER_AREA_CHUNKS: u64 = 289;

/// The creatures of the fortress list that this game has: the wither
/// skeleton with weight 8 and the skeleton with weight 2, both in groups
/// of 5 (skeleton spec, Nether fortress override).
const FORTRESS_LIST: &[SpawnEntry] = &[
  SpawnEntry {
    mob: MobKind::WitherSkeleton,
    weight: 8,
    min_group: 5,
    max_group: 5,
  },
  SpawnEntry {
    mob: MobKind::Skeleton,
    weight: 2,
    min_group: 5,
    max_group: 5,
  },
];

/// The weight in the fortress list of the creatures that this game does
/// not have: blaze 10, zombified piglin 5 and magma cube 3. With the 10 of
/// `FORTRESS_LIST` they make the 28 of the skeleton spec. A draw that
/// lands on one of them spawns nothing (APPROX: no document rules on a
/// creature that is missing; R526).
const FORTRESS_ABSENT_WEIGHT: u32 = 18;

/// The weight in the monster list of the soul sand valley of the creatures
/// that this game does not have: ghast 50 and enderman 1. With the 20 of
/// the skeleton they make the 71 of the skeleton spec (Biome spawn
/// tables). A draw that lands on one of them spawns nothing, as in the
/// fortress list (APPROX; R543).
const SOUL_SAND_ABSENT_WEIGHT: u32 = 51;

/// The charge of a skeleton in a soul sand valley (skeleton spec, Spawn
/// cost budget: q 0.7).
const SOUL_SAND_CHARGE: f64 = 0.7;

/// The energy budget of a skeleton that spawns in a soul sand valley
/// (skeleton spec, Spawn cost budget: B 0.15).
const SOUL_SAND_ENERGY_BUDGET: f64 = 0.15;

/// The least distance the spawn cost counts, in cells, so that a charge in
/// the very place of the new creature gives a large but finite energy.
/// APPROX: own value (R543); every distance below 3.27 cells refuses the
/// spawn anyway.
const CROWD_MIN_DISTANCE: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One tick of monster spawning in the Nether (skeleton spec, Spawn
/// cycle): what the passes of its chunks share.
///
/// The room and the charges are counted once, when the tick starts, and
/// each creature that the tick spawns changes them right away.
pub(crate) struct NetherPass<'a> {
  /// Whether the fortress list applies at a cell of the world (Nether
  /// Fortress spec 9.1; skeleton spec, Nether fortress override).
  fortress: &'a dyn Fn(&World, BlockPos) -> bool,
  /// The feet of the creatures that carry a spawn cost: the living
  /// skeletons that stand in a soul sand valley, in a spawnable chunk
  /// (skeleton spec, Spawn cost budget).
  charges: Vec<Vec3>,
  /// The monsters that may still appear before the cap is full.
  room: u64,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> NetherPass<'a> {
  /// Runs one tick of monster spawning over the `spawnable` chunks of the
  /// Nether (skeleton spec, Spawn cycle). Returns the number of mobs
  /// spawned.
  ///
  /// A chunk is skipped once the cap is full (step 1). APPROX: the
  /// document checks the cap once for each chunk, so that a pass may go
  /// over it; here a pass also stops at the cap, so the count never passes
  /// it (R492). The cap of one player's surroundings is a gap of the
  /// document and is not built: the game has one player.
  ///
  /// # Panics
  ///
  /// When a chunk in `spawnable` is not loaded.
  pub(crate) fn run(
    s: &mut EntityStore,
    w: &World,
    p: &Player,
    spawnable: &[ChunkPos],
    fortress: &'a dyn Fn(&World, BlockPos) -> bool,
    rng: &mut Rng,
  ) -> u32 {
    let mut pass = NetherPass::begin(s, w, spawnable, fortress);
    let player = BlockPos::containing(p.body.pos);
    let mut spawned = 0;
    for chunk in spawnable {
      if pass.room == 0 {
        break;
      }
      spawned += pass.chunk_pass(s, w, player, *chunk, rng);
    }
    spawned
  }

  /// The state at the start of a tick: the room under the monster cap and
  /// the charges that stand (skeleton spec, Spawn cycle step 1 and Spawn
  /// cost budget).
  ///
  /// The cap is `monster_cap` of the spawnable chunks. Every loaded
  /// monster of the store counts against it, wherever it stands: the
  /// document does not say which monsters count, so the owner's rule of
  /// 2026-12-03 stays (R492).
  fn begin(
    s: &EntityStore,
    w: &World,
    spawnable: &[ChunkPos],
    fortress: &'a dyn Fn(&World, BlockPos) -> bool,
  ) -> NetherPass<'a> {
    let living = u64::from(s.count(SpawnCategory::Monster));
    let room = monster_cap(spawnable.len()).saturating_sub(living);
    let charges: Vec<Vec3> = s
      .living_feet(MobKind::Skeleton)
      .into_iter()
      .filter(|feet| {
        let cell = BlockPos::containing(*feet);
        has_cost(w, MobKind::Skeleton, cell)
          && spawnable.contains(&cell.chunk())
      })
      .collect();
    NetherPass {
      fortress,
      charges,
      room,
    }
  }

  /// The pass of one chunk: one centre and the packs that walk from it
  /// (skeleton spec, Spawn cycle steps 2 and 3). Returns the number of
  /// mobs spawned.
  ///
  /// # Panics
  ///
  /// When `chunk` is not loaded.
  fn chunk_pass(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    player: BlockPos,
    chunk: ChunkPos,
    rng: &mut Rng,
  ) -> u32 {
    match centre_of(w, chunk, rng) {
      Some(centre) => self.packs(s, w, player, centre, rng),
      None => 0,
    }
  }

  /// The three packs of one chunk pass, each a walk that starts back at
  /// `centre` (skeleton spec, Spawn cycle steps 3 to 5). Returns the
  /// number of mobs spawned.
  ///
  /// A pack first has 1 to 4 steps. Every step moves, the first one too,
  /// and keeps the height of the centre. At its first step that is more
  /// than 24 cells from the player the pack draws its kind from the list
  /// that holds at that cell, and the group of the entry becomes its
  /// number of steps (APPROX: the steps already taken count towards it).
  /// A pack whose draw gives nothing ends. That step and each later one
  /// places one creature of the kind when the cell is in range of the
  /// player (`far_enough`: the document's "at least 24" is read as the
  /// more than 24 of L3331 and four-creatures spec 3.1), the list at the
  /// cell still names the kind, and `place` allows it. The pass ends when
  /// it has placed as many creatures as the cluster of the kind just
  /// placed allows (`cluster_cap`).
  fn packs(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    player: BlockPos,
    centre: BlockPos,
    rng: &mut Rng,
  ) -> u32 {
    let mut spawned = 0;
    for _ in 0..PACKS_PER_ATTEMPT {
      let mut pos = centre;
      let mut steps = 1 + rng.below(MAX_TRIES_PER_PACK);
      let mut kind: Option<MobKind> = None;
      let mut step = 0;
      while step < steps {
        step += 1;
        if self.room == 0 {
          return spawned;
        }
        pos = offset_try(pos, rng);
        if !clear_of_player(player, pos) {
          continue;
        }
        let listed = (self.fortress)(w, pos);
        let (entries, absent) = list_at(w, pos, listed);
        let mob = match kind {
          Some(mob) => mob,
          None => {
            let Some(entry) = pick(entries, absent, rng) else {
              break;
            };
            kind = Some(entry.mob);
            steps = group_roll(&entry, rng);
            entry.mob
          }
        };
        if !far_enough(player, pos) {
          continue;
        }
        if !names(entries, mob) {
          continue;
        }
        if !self.place(s, w, mob, pos, listed, rng) {
          continue;
        }
        spawned += 1;
        if spawned >= cluster_cap(mob) {
          return spawned;
        }
      }
    }
    spawned
  }

  /// Places one `mob` in the cell `pos` when the checks of a step hold
  /// (skeleton spec, the table of checks). Returns whether it was spawned.
  ///
  /// `listed` says that `pos` is a fortress place. The checks, in the
  /// order they are made: the difficulty is not Peaceful; the spawn cost
  /// of the biome at `pos` allows it, in a fortress place too; the floor,
  /// the water rule and the light hold (`placement_in`: block light of at
  /// most 7 for every creature this pass can place); no living creature
  /// stands in its body (APPROX: the document says "entities" and names
  /// no kinds, so items, arrows and orbs do not count); its body is free
  /// of blocks and outside the no-spawn zones (the summon). The distance
  /// to the player and the list were checked by the caller.
  ///
  /// A creature that is placed takes one place of the room, and adds its
  /// charge when the biome gives it one.
  ///
  /// # Panics
  ///
  /// When `mob` is a wither skeleton and `listed` is false: only the
  /// fortress list names it.
  fn place(
    &mut self,
    s: &mut EntityStore,
    w: &World,
    mob: MobKind,
    pos: BlockPos,
    listed: bool,
    rng: &mut Rng,
  ) -> bool {
    let def = w.content().mob(mob);
    if w.difficulty == Difficulty::Peaceful && !def.allowed_in_peaceful {
      return false;
    }
    let feet = feet_at(pos);
    let cost = has_cost(w, mob, pos);
    if cost {
      let energy = crowding_energy(&self.charges, feet);
      if energy > SOUL_SAND_ENERGY_BUDGET {
        return false;
      }
    }
    if !placement_in(w, def, pos, listed, rng) {
      return false;
    }
    let body = Aabb::of_body(feet, def.width, def.height);
    if !s.boxes_in(body).is_empty() {
      return false;
    }
    if !summon_at(s, w, mob, pos, SpawnReason::Natural, rng) {
      return false;
    }
    self.room -= 1;
    if cost {
      self.charges.push(feet);
    }
    true
  }
}

/// The monster cap of the Nether for `spawnable` spawnable chunks: 70
/// times the chunks over 289 (skeleton spec, Spawn cycle step 1).
///
/// With the 289 chunks around one player it is the 70 of the category.
/// APPROX: the division rounds down, so fewer than 5 chunks spawn
/// nothing; the document gives the fraction and no rounding.
///
/// # Panics
///
/// When `spawnable` does not fit in `u64`.
fn monster_cap(spawnable: usize) -> u64 {
  let chunks = u64::try_from(spawnable).expect("a chunk count fits u64");
  u64::from(SpawnCategory::Monster.cap()) * chunks / PLAYER_AREA_CHUNKS
}

/// The centre of the pass of `chunk`, or `None` when it lies in a solid
/// block, which ends the pass (skeleton spec, Spawn cycle step 2).
///
/// The column is uniform in the chunk. The height is uniform from the
/// bottom of the world to one above the top block of the column, which is
/// what the world surface heightmap holds. APPROX: both ends are
/// included; the document says "between" and no more. Under the roof of
/// the Nether that is the range from 0 to 128. The solid block is the one
/// the general rule abandons an attempt for (L3329).
///
/// # Panics
///
/// When `chunk` is not loaded.
fn centre_of(w: &World, chunk: ChunkPos, rng: &mut Rng) -> Option<BlockPos> {
  let (x, z) = random_column(chunk, rng);
  let top = w
    .height(HeightmapKind::WorldSurface, x, z)
    .expect("spawnable chunks are loaded");
  let y = rng.range_i32(w.dimension.heights.min_y, top);
  let centre = BlockPos::new(x, y, z);
  let state = w.block(centre).expect("spawnable chunks are loaded");
  let flags = w.content().blocks.info(state).flags;
  if flags.contains(StateFlags::REDSTONE_CONDUCTOR) {
    None
  } else {
    Some(centre)
  }
}

/// The monster list that holds at `pos`, and the weight on it of the
/// creatures that this game does not have (skeleton spec, Nether fortress
/// override and Biome spawn tables).
///
/// In a fortress place (`listed`) the fortress list replaces the list of
/// the biome completely. Elsewhere the list is the biome's: the skeleton
/// alone in a soul sand valley, and nothing in the four other biomes of
/// the Nether. An unloaded cell has no biome, and so an empty list.
fn list_at(
  w: &World,
  pos: BlockPos,
  listed: bool,
) -> (&'static [SpawnEntry], u32) {
  if listed {
    return (FORTRESS_LIST, FORTRESS_ABSENT_WEIGHT);
  }
  let Some(biome) = w.biome(pos) else {
    return (&[], 0);
  };
  let absent = if biome == Biome::SoulSandValley {
    SOUL_SAND_ABSENT_WEIGHT
  } else {
    0
  };
  let def = w.content().biome(biome);
  (biome_list(def, SpawnCategory::Monster), absent)
}

/// The entry that one draw from `entries` gives, or `None` when the list
/// is empty or the draw lands on one of the creatures that this game does
/// not have, which hold `absent` of the weight.
fn pick(
  entries: &[SpawnEntry],
  absent: u32,
  rng: &mut Rng,
) -> Option<SpawnEntry> {
  let present: u32 = entries.iter().map(|e| e.weight).sum();
  if present == 0 || rng.below(present + absent) < absent {
    return None;
  }
  weighted_pick(entries, rng)
}

/// Whether `entries` names `mob` with a weight, so that a pack of `mob`
/// may place one where that list holds (skeleton spec, the List check).
fn names(entries: &[SpawnEntry], mob: MobKind) -> bool {
  entries.iter().any(|e| e.mob == mob && e.weight > 0)
}

/// The group that `entry` gives this time, in mobs (L3332).
fn group_roll(entry: &SpawnEntry, rng: &mut Rng) -> u32 {
  let least = i32::from(entry.min_group);
  let most = i32::from(entry.max_group);
  u32::try_from(rng.range_i32(least, most))
    .expect("group sizes are not negative")
}

/// The most creatures one chunk pass holds once it has placed a `mob`:
/// the cluster of the kind, 4 for the skeleton (skeleton spec, Spawn
/// cycle step 5) and 5 for the wither skeleton (four-creatures spec 3.1
/// and 8.2, which the skeleton spec does not speak about).
///
/// APPROX: a pass may hold both kinds, and no document says which cluster
/// then counts; the cluster of the kind just placed does.
fn cluster_cap(mob: MobKind) -> u32 {
  pack_limit(mob, u32::MAX)
}

/// Whether the biome at `pos` gives `mob` a spawn cost (skeleton spec,
/// Spawn cost budget): the skeleton in a soul sand valley. The ghast, the
/// enderman and the strider have one there too, and are not in this game.
fn has_cost(w: &World, mob: MobKind, pos: BlockPos) -> bool {
  mob == MobKind::Skeleton && w.biome(pos) == Some(Biome::SoulSandValley)
}

/// The middle of the floor of the cell `pos`, where a creature that is
/// summoned into the cell has its feet.
fn feet_at(pos: BlockPos) -> Vec3 {
  let centre = pos.center();
  Vec3::new(centre.x, f64::from(pos.y), centre.z)
}

/// The energy a new skeleton would have at `at` among the charges at
/// `others`: its charge times the sum of each charge over the straight
/// distance to it (skeleton spec, Spawn cost budget).
///
/// With the budget of 0.15 one charge refuses a place within 3.27 cells,
/// two within 6.5 of both and ten within 33 of all.
fn crowding_energy(others: &[Vec3], at: Vec3) -> f64 {
  let field: f64 = others
    .iter()
    .map(|o| SOUL_SAND_CHARGE / (*o - at).length().max(CROWD_MIN_DISTANCE))
    .sum();
  SOUL_SAND_CHARGE * field
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::{EntityKind, NaturalSpawner};
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{DimensionHeights, DimensionType, CHUNK_WIDTH};
  use haiku_player::GameMode;
  use haiku_world::{Chunk, SetBlockFlags};

  /// The chunk at the origin, which every test world holds.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// The centre of the test passes: the middle of `HOME`, one cell above
  /// the floor.
  const CENTRE: BlockPos = BlockPos::new(8, 64, 8);

  /// The cell of a player 72 cells south of `CENTRE`. A walk of 5 steps
  /// reaches at most 25 cells from the centre on each axis, so every cell
  /// it can reach lies more than 24 and at most 128 cells from here.
  const FAR_PLAYER: BlockPos = BlockPos::new(8, 64, 80);

  /// Room for more monsters than any test spawns.
  const ROOM: u64 = 1 << 20;

  /// The nether bricks block, the floor of a fortress.
  fn bricks() -> BlockKind {
    BlockKind::Rock(RockKind::NetherBricks)
  }

  /// A Nether of the chunks within `radius` of `HOME`, all of `biome`:
  /// stone at y 62, nether bricks at y 63 and a stone ceiling at y 70, so
  /// that the cells between are dark. Above the ceiling the columns are
  /// open, as they are above the roof of the Nether.
  fn nether_world(biome: Biome, radius: i32) -> World {
    let content = Content::get();
    let mut world =
      World::new_in(DimensionType::NETHER, 1, Rng::new(1), content);
    let rock = BlockKind::Rock(RockKind::Stone);
    for cz in -radius..=radius {
      for cx in -radius..=radius {
        let pos = ChunkPos::new(cx, cz);
        let mut chunk = Chunk::new(pos, DimensionHeights::NETHER);
        for bz in 0..4 {
          for bx in 0..4 {
            chunk.set_biome(bx, bz, biome);
          }
        }
        world.insert_chunk(chunk);
        for z in 0..CHUNK_WIDTH {
          for x in 0..CHUNK_WIDTH {
            for (y, kind) in [(62, rock), (63, bricks()), (70, rock)] {
              let at = BlockPos::new(
                pos.min_block_x() + x,
                y,
                pos.min_block_z() + z,
              );
              let state = content.blocks.default_state(kind);
              world
                .set_block(at, state, SetBlockFlags::DEFAULT)
                .expect("a loaded cell takes a block");
            }
          }
        }
        world.finish_chunk(pos);
      }
    }
    world
  }

  /// Gives every column of the loaded chunk `chunk` of `world` with a
  /// local x of 8 or more, or all its columns when `whole`, to the nether
  /// wastes.
  fn lay_wastes(world: &mut World, chunk: ChunkPos, whole: bool) {
    let first = if whole { 0 } else { 2 };
    let loaded = world.chunk_mut(chunk).expect("the chunk is loaded");
    for bz in 0..4 {
      for bx in first..4 {
        loaded.set_biome(bx, bz, Biome::NetherWastes);
      }
    }
  }

  /// A fortress lookup that holds every cell.
  fn everywhere(_: &World, _: BlockPos) -> bool {
    true
  }

  /// A fortress lookup that holds no cell.
  fn nowhere(_: &World, _: BlockPos) -> bool {
    false
  }

  /// A fortress lookup that holds every cell with an x of `to_x` or less.
  fn west_of(to_x: i32) -> impl Fn(&World, BlockPos) -> bool {
    move |_, at| at.x <= to_x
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

  /// The mobs that the packs of one chunk pass from `centre` leave in a
  /// fresh store, with the player in the cell `player`, the fortress
  /// lookup `fortress`, no charge standing and room for any number.
  fn one_pass(
    world: &World,
    player: BlockPos,
    centre: BlockPos,
    fortress: &dyn Fn(&World, BlockPos) -> bool,
    rng: &mut Rng,
  ) -> Vec<(MobKind, BlockPos)> {
    let mut store = EntityStore::new(Content::get());
    let mut pass = NetherPass {
      fortress,
      charges: Vec::new(),
      room: ROOM,
    };
    let spawned = pass.packs(&mut store, world, player, centre, rng);
    let mobs = mobs_of(&store);
    assert_eq!(mobs.len(), spawned as usize, "the count is what stands");
    mobs
  }

  /// Summons a `kind` by command with its feet at (`x`, 64, `z`).
  fn stand(
    store: &mut EntityStore,
    world: &World,
    kind: MobKind,
    x: f64,
    z: f64,
  ) {
    let feet = Vec3::new(x, 64.0, z);
    let why = SpawnReason::Command;
    store
      .summon(kind, feet, why, world, &mut Rng::new(7))
      .expect("the cell is free and loaded");
  }

  /// Asks `pass` to place a `kind` in the cell `at`, taken as a fortress
  /// place, with a fixed stream of chances. Returns whether it stands.
  fn put(
    pass: &mut NetherPass<'_>,
    store: &mut EntityStore,
    world: &World,
    kind: MobKind,
    at: BlockPos,
  ) -> bool {
    pass.place(store, world, kind, at, true, &mut Rng::new(9))
  }

  #[test]
  fn r555_the_fortress_list_gives_8_withers_and_2_skeletons_in_28() {
    // Skeleton spec, Nether fortress override: wither skeleton 8 and
    // skeleton 2 of 28, both in groups of 5. The 18 of the blaze, the
    // zombified piglin and the magma cube spawn nothing.
    let present: u32 = FORTRESS_LIST.iter().map(|e| e.weight).sum();
    assert_eq!(present + FORTRESS_ABSENT_WEIGHT, 28);
    for entry in FORTRESS_LIST {
      assert_eq!((entry.min_group, entry.max_group), (5, 5));
    }
    let mut rng = Rng::new(555);
    let draws = 56_000;
    let (mut withers, mut skeletons) = (0, 0);
    for _ in 0..draws {
      let drawn = pick(FORTRESS_LIST, FORTRESS_ABSENT_WEIGHT, &mut rng);
      match drawn.map(|entry| entry.mob) {
        Some(MobKind::WitherSkeleton) => withers += 1,
        Some(MobKind::Skeleton) => skeletons += 1,
        Some(other) => panic!("the fortress list gave {other:?}"),
        None => {}
      }
    }
    let share = |n: i32| f64::from(n) / f64::from(draws);
    assert!((share(withers) - 8.0 / 28.0).abs() < 0.01, "{withers}");
    assert!((share(skeletons) - 2.0 / 28.0).abs() < 0.01, "{skeletons}");
  }

  #[test]
  fn r555_a_valley_draw_gives_the_skeleton_20_times_in_71() {
    // Skeleton spec, Biome spawn tables: skeleton 20, ghast 50 and
    // enderman 1, group 5. The two that this game lacks keep their weight
    // and spawn nothing.
    let world = nether_world(Biome::SoulSandValley, 0);
    let (entries, absent) = list_at(&world, CENTRE, false);
    assert_eq!(entries.len(), 1, "only the skeleton exists");
    assert_eq!(entries[0].weight + absent, 71);
    let mut rng = Rng::new(5551);
    let draws = 71_000;
    let mut skeletons = 0;
    for _ in 0..draws {
      if let Some(entry) = pick(entries, absent, &mut rng) {
        assert_eq!(entry.mob, MobKind::Skeleton);
        assert_eq!(group_roll(&entry, &mut rng), 5, "a group of 5");
        skeletons += 1;
      }
    }
    let share = f64::from(skeletons) / f64::from(draws);
    assert!((share - 20.0 / 71.0).abs() < 0.01, "share {share}");
  }

  #[test]
  fn r555_the_fortress_list_replaces_the_list_of_the_biome() {
    let valley = nether_world(Biome::SoulSandValley, 0);
    let wastes = nether_world(Biome::NetherWastes, 0);
    let skeleton = MobKind::Skeleton;
    let wither = MobKind::WitherSkeleton;
    // In a fortress place the fortress list holds, whatever the biome.
    for world in [&valley, &wastes] {
      let (entries, absent) = list_at(world, CENTRE, true);
      assert_eq!(entries, FORTRESS_LIST);
      assert_eq!(absent, FORTRESS_ABSENT_WEIGHT);
      assert!(names(entries, skeleton) && names(entries, wither));
    }
    // Outside one the valley lists the skeleton and no wither skeleton.
    let (entries, absent) = list_at(&valley, CENTRE, false);
    assert!(names(entries, skeleton) && !names(entries, wither));
    assert_eq!(absent, SOUL_SAND_ABSENT_WEIGHT);
    // The wastes list nothing, and an unloaded cell has no list.
    let far = BlockPos::new(400, 64, 8);
    for at in [CENTRE, far] {
      let (entries, absent) = list_at(&wastes, at, false);
      assert!(entries.is_empty(), "a list at {at:?}");
      assert_eq!(absent, 0);
      assert_eq!(pick(entries, absent, &mut Rng::new(1)), None);
    }
    // Of the five biomes of the Nether only the valley lists a skeleton.
    for biome in Biome::NETHER {
      let def = Content::get().biome(biome);
      let listed = names(biome_list(def, SpawnCategory::Monster), skeleton);
      assert_eq!(listed, biome == Biome::SoulSandValley, "{biome:?}");
    }
  }

  #[test]
  fn r555_a_chunk_pass_stops_at_4_skeletons_and_5_wither_skeletons() {
    // Skeleton spec, Spawn cycle step 5: the pass stops when 4 mobs have
    // been spawned, the cluster that skeletons do not override. The
    // wither skeleton keeps its 5 (four-creatures spec 3.1).
    let world = nether_world(Biome::NetherWastes, 1);
    let mut rng = Rng::new(5552);
    let (mut most, mut most_skeletons) = (0, 0);
    for _ in 0..2000 {
      let mobs =
        one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng);
      let skeletons = mobs
        .iter()
        .filter(|(kind, _)| *kind == MobKind::Skeleton)
        .count();
      assert!(mobs.len() <= 5, "a pass of {}", mobs.len());
      assert!(skeletons <= 4, "{skeletons} skeletons in a pass");
      most = most.max(mobs.len());
      most_skeletons = most_skeletons.max(skeletons);
    }
    assert_eq!(most, 5, "no pass of 5 in 2000");
    assert_eq!(most_skeletons, 4, "no pass of 4 skeletons in 2000");
  }

  #[test]
  fn r555_a_pack_takes_5_steps_once_its_kind_is_drawn() {
    // Skeleton spec, Spawn cycle step 4: the group of the entry, 5,
    // becomes the number of steps. A pack of wither skeletons then fills
    // the pass alone most of the time (about 7 passes in 10 hold 5). With
    // the 1 to 4 steps it starts with, one pack could never do so, and
    // fewer than 4 passes in 10 would hold 5.
    let world = nether_world(Biome::NetherWastes, 1);
    let mut rng = Rng::new(5553);
    let (mut filled, mut fives) = (0, 0);
    for _ in 0..2000 {
      let mobs =
        one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng);
      if mobs.is_empty() {
        continue;
      }
      filled += 1;
      if mobs.len() == 5 {
        fives += 1;
      }
    }
    assert!(filled > 1000, "{filled} passes of 2000 placed a creature");
    let share = f64::from(fives) / f64::from(filled);
    assert!(share > 0.5, "{fives} of {filled} passes hold 5");
  }

  #[test]
  fn r555_every_step_moves_and_keeps_the_height_of_the_centre() {
    // Skeleton spec, Spawn cycle step 3: each step moves x and z, with y
    // unchanged, so a creature stands in the centre itself only when the
    // moves cancel (about 1 in 80). A pack whose first creature stood at
    // its start would leave 1 in 5 there.
    let world = nether_world(Biome::NetherWastes, 1);
    let mut rng = Rng::new(5554);
    let (mut total, mut at_centre) = (0, 0);
    for _ in 0..2000 {
      for (_, at) in
        one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng)
      {
        assert_eq!(at.y, CENTRE.y, "a step keeps the height");
        let across = (at.x - CENTRE.x).abs().max((at.z - CENTRE.z).abs());
        assert!(across <= 25, "{at:?} is past 5 steps of 5");
        total += 1;
        if at == CENTRE {
          at_centre += 1;
        }
      }
    }
    assert!(total > 1000, "{total} creatures in 2000 passes");
    let share = f64::from(at_centre) / f64::from(total);
    assert!(share < 0.08, "{at_centre} of {total} stand in the centre");
  }

  #[test]
  fn r555_a_pack_draws_its_kind_where_its_first_step_stands() {
    // Skeleton spec, Spawn cycle step 4: the list is the one for the
    // position of the first step in range. The fortress holds the cells
    // with x up to 7 and the wastes around it list nothing, so a pass
    // whose centre lies outside spawns when a first step walks in, and
    // only there.
    let world = nether_world(Biome::NetherWastes, 0);
    let place = west_of(7);
    let outside = BlockPos::new(9, 64, 8);
    assert!(!place(&world, outside));
    let mut rng = Rng::new(5555);
    let mut inside = 0;
    for _ in 0..1500 {
      for (kind, at) in
        one_pass(&world, FAR_PLAYER, outside, &place, &mut rng)
      {
        assert!(place(&world, at), "{kind:?} outside at {at:?}");
        inside += 1;
      }
    }
    assert!(inside > 0, "no pass from outside walked into the fortress");
  }

  #[test]
  fn r526_a_wither_skeleton_stands_only_in_a_fortress_place() {
    // The fortress holds the cells with x up to 7. Passes start on both
    // sides of the line, and their steps drift across it (skeleton spec,
    // the List check: walking out of a fortress piece drops the kind).
    let world = nether_world(Biome::NetherWastes, 0);
    let place = west_of(7);
    let mut rng = Rng::new(5262);
    let mut inside = 0;
    for centre_x in [2, 5, 7, 8, 10, 13] {
      let centre = BlockPos::new(centre_x, 64, 8);
      for _ in 0..1500 {
        for (kind, at) in
          one_pass(&world, FAR_PLAYER, centre, &place, &mut rng)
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
  }

  #[test]
  fn r555_a_valley_pack_places_no_skeleton_outside_the_valley() {
    // Skeleton spec, the List check: the kind must still be in the list
    // at the new position. The west half of the chunk is a valley and the
    // east half nether wastes, which list no skeleton.
    let mut world = nether_world(Biome::SoulSandValley, 0);
    lay_wastes(&mut world, HOME, false);
    let centre = BlockPos::new(6, 64, 8);
    let valley = Some(Biome::SoulSandValley);
    assert_eq!(world.biome(centre), valley);
    let east = BlockPos::new(8, 64, 8);
    assert_eq!(world.biome(east), Some(Biome::NetherWastes));
    let mut rng = Rng::new(5556);
    let mut total = 0;
    for _ in 0..1500 {
      for (kind, at) in
        one_pass(&world, FAR_PLAYER, centre, &nowhere, &mut rng)
      {
        assert_eq!(kind, MobKind::Skeleton);
        assert_eq!(world.biome(at), valley, "a skeleton at {at:?}");
        total += 1;
      }
    }
    assert!(total > 0, "no skeleton in the valley half");
  }

  #[test]
  fn r555_the_charges_are_the_valley_skeletons_of_spawnable_chunks() {
    // Skeleton spec, Spawn cost budget: the charges are the loaded mobs
    // in a spawnable chunk whose own biome gives their type a cost.
    let mut world = nether_world(Biome::SoulSandValley, 1);
    let east = ChunkPos::new(1, 0);
    lay_wastes(&mut world, east, true);
    let mut store = EntityStore::new(Content::get());
    // In the valley, in a spawnable chunk: the one charge.
    stand(&mut store, &world, MobKind::Skeleton, 8.5, 8.5);
    // In the wastes: its biome gives it no cost.
    stand(&mut store, &world, MobKind::Skeleton, 24.5, 8.5);
    // In the valley, but in a chunk that is not spawnable.
    stand(&mut store, &world, MobKind::Skeleton, -8.5, 8.5);
    // A wither skeleton has no cost anywhere.
    stand(&mut store, &world, MobKind::WitherSkeleton, 8.5, 12.5);
    let spawnable = [HOME, east];
    let lookup: &dyn Fn(&World, BlockPos) -> bool = &nowhere;
    let pass = NetherPass::begin(&store, &world, &spawnable, lookup);
    assert_eq!(pass.charges, vec![Vec3::new(8.5, 64.0, 8.5)]);
  }

  #[test]
  fn r555_the_spawn_cost_holds_in_a_fortress_in_a_valley() {
    // Skeleton spec, Spawn cost budget: the fortress list does not switch
    // the cost off. Each skeleton of a pass adds its charge right away, so
    // no two of them stand within 3.27 cells in a valley. The wastes give
    // no cost, and there they stand side by side.
    let nearest = |biome: Biome| {
      let world = nether_world(biome, 1);
      let mut rng = Rng::new(5557);
      let mut least = f64::INFINITY;
      for _ in 0..3000 {
        let feet: Vec<Vec3> =
          one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng)
            .into_iter()
            .filter(|(kind, _)| *kind == MobKind::Skeleton)
            .map(|(_, at)| feet_at(at))
            .collect();
        for (i, a) in feet.iter().enumerate() {
          for b in &feet[i + 1..] {
            least = least.min((*a - *b).length());
          }
        }
      }
      least
    };
    let valley = nearest(Biome::SoulSandValley);
    assert!(valley.is_finite(), "no pass placed two skeletons");
    assert!(valley > 3.26, "two valley skeletons {valley} cells apart");
    let wastes = nearest(Biome::NetherWastes);
    assert!(wastes < 3.0, "the wastes have no cost: {wastes}");
  }

  #[test]
  fn r555_the_spawn_cost_follows_the_figures_of_the_document() {
    // Skeleton spec, Spawn cost budget: one mob at 3.27 blocks uses the
    // whole budget, two need to be 6.5 away, ten 33 away.
    let at = Vec3::new(0.5, 64.0, 0.5);
    let crowd = |count: usize, d: f64| {
      let others = vec![Vec3::new(0.5 + d, 64.0, 0.5); count];
      crowding_energy(&others, at)
    };
    let budget = SOUL_SAND_ENERGY_BUDGET;
    assert!(crowd(1, 3.2) > budget && crowd(1, 3.3) <= budget);
    assert!(crowd(2, 6.4) > budget && crowd(2, 6.6) <= budget);
    assert!(crowd(10, 32.0) > budget && crowd(10, 33.0) <= budget);
    // The distance is the straight one, the height included.
    let above = [Vec3::new(0.5, 67.0, 0.5)];
    assert!(crowding_energy(&above, at) > budget);
  }

  #[test]
  fn r543_the_crowding_energy_keeps_skeletons_apart() {
    // Charge 0.7, budget 0.15. One skeleton refuses a place nearer than
    // 0.49 / 0.15, about 3.27 cells.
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
  fn r555_only_a_valley_skeleton_carries_a_spawn_cost() {
    let valley = nether_world(Biome::SoulSandValley, 0);
    let wastes = nether_world(Biome::NetherWastes, 0);
    let skeleton = MobKind::Skeleton;
    let wither = MobKind::WitherSkeleton;
    assert!(has_cost(&valley, skeleton, CENTRE));
    assert!(!has_cost(&wastes, skeleton, CENTRE), "not in the wastes");
    assert!(!has_cost(&valley, wither, CENTRE), "not a wither skeleton");
    let beside = CENTRE.add(2, 0, 0);
    let apart = CENTRE.add(4, 0, 0);
    for (world, held) in [(&valley, true), (&wastes, false)] {
      let mut store = EntityStore::new(Content::get());
      let mut pass = NetherPass {
        fortress: &everywhere,
        charges: Vec::new(),
        room: ROOM,
      };
      assert!(put(&mut pass, &mut store, world, skeleton, CENTRE));
      // Two cells from the first: 0.49 / 2 is over the budget of 0.15.
      let second = put(&mut pass, &mut store, world, skeleton, beside);
      assert_eq!(second, !held, "a skeleton two cells from another");
      if held {
        // A wither skeleton has no cost, and four cells are far enough.
        assert!(put(&mut pass, &mut store, world, wither, beside));
        assert!(put(&mut pass, &mut store, world, skeleton, apart));
        assert_eq!(pass.charges.len(), 2, "each skeleton adds its charge");
      } else {
        assert!(pass.charges.is_empty(), "no charge in the wastes");
      }
    }
  }

  #[test]
  fn r555_a_creature_in_the_cell_refuses_the_step() {
    // Skeleton spec, the Collision check: the box of the new creature is
    // free of entities.
    let world = nether_world(Biome::NetherWastes, 0);
    let mut store = EntityStore::new(Content::get());
    let mut pass = NetherPass {
      fortress: &everywhere,
      charges: Vec::new(),
      room: ROOM,
    };
    let skeleton = MobKind::Skeleton;
    let wither = MobKind::WitherSkeleton;
    assert!(put(&mut pass, &mut store, &world, wither, CENTRE));
    let again = put(&mut pass, &mut store, &world, skeleton, CENTRE);
    assert!(!again, "a skeleton inside a wither skeleton");
    // The bodies of two creatures in neighbouring cells do not touch.
    let beside = CENTRE.add(1, 0, 0);
    assert!(put(&mut pass, &mut store, &world, skeleton, beside));
    assert_eq!(store.len(), 2);
    assert_eq!(pass.room, ROOM - 2, "each creature takes one place");
  }

  #[test]
  fn r555_no_two_creatures_of_a_pass_share_a_cell() {
    let world = nether_world(Biome::NetherWastes, 1);
    let mut rng = Rng::new(5560);
    let mut pairs = 0;
    for _ in 0..2000 {
      let mut cells: Vec<BlockPos> =
        one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng)
          .into_iter()
          .map(|(_, at)| at)
          .collect();
      let all = cells.len();
      if all > 1 {
        pairs += 1;
      }
      cells.sort_by_key(|c| (c.x, c.y, c.z));
      cells.dedup();
      assert_eq!(cells.len(), all, "two creatures in one cell");
    }
    assert!(pairs > 0, "no pass placed two creatures");
  }

  #[test]
  fn r555_the_centre_lies_from_the_bottom_to_one_above_the_top_block() {
    // Skeleton spec, Spawn cycle step 2: y runs from the bottom of the
    // world to the top of the world surface plus 1, and a centre in a
    // solid block ends the pass. The top block here is the ceiling at
    // y 70, and the solid layers are y 62, 63 and 70.
    let world = nether_world(Biome::SoulSandValley, 0);
    let top = world.height(HeightmapKind::WorldSurface, 8, 8);
    assert_eq!(top, Some(71), "one above the ceiling");
    let mut rng = Rng::new(5561);
    let (mut lowest, mut highest, mut ended) = (i32::MAX, i32::MIN, 0);
    for _ in 0..4000 {
      let Some(centre) = centre_of(&world, HOME, &mut rng) else {
        ended += 1;
        continue;
      };
      assert_eq!(centre.chunk(), HOME);
      assert!(
        ![62, 63, 70].contains(&centre.y),
        "a centre in the solid layer {}",
        centre.y
      );
      lowest = lowest.min(centre.y);
      highest = highest.max(centre.y);
    }
    assert_eq!((lowest, highest), (0, 71));
    assert!(ended > 0, "no centre of 4000 lay in a solid block");
  }

  #[test]
  fn r555_the_nether_tests_block_light_only_and_allows_7() {
    // Skeleton spec, the Light check: block light at most 7, and only
    // that test counts. The cell above the ceiling is open, so the light
    // engine gives it sky light 15, which the Nether does not read.
    let content = Content::get();
    let mut world = nether_world(Biome::SoulSandValley, 0);
    let skeleton = content.mob(MobKind::Skeleton);
    let above = BlockPos::new(8, 71, 8);
    assert_eq!(world.sky_light(above), Some(15));
    assert_eq!(world.block_light(above), Some(0));
    let mut rng = Rng::new(5562);
    for _ in 0..200 {
      assert!(placement_in(&world, skeleton, above, false, &mut rng));
    }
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
    for listed in [false, true] {
      for _ in 0..100 {
        let at_7 = placement_in(&world, skeleton, seven, listed, &mut rng);
        assert!(at_7, "light 7, fortress place {listed}");
        let at_8 = placement_in(&world, skeleton, eight, listed, &mut rng);
        assert!(!at_8, "light 8, fortress place {listed}");
      }
    }
  }

  #[test]
  fn r555_the_monster_cap_is_70_times_the_spawnable_chunks_over_289() {
    // Skeleton spec, Spawn cycle step 1.
    assert_eq!(monster_cap(289), 70);
    assert_eq!(monster_cap(578), 140);
    assert_eq!(monster_cap(81), 19);
    assert_eq!(monster_cap(25), 6);
    assert_eq!(monster_cap(5), 1);
    assert_eq!(monster_cap(4), 0);
    assert_eq!(monster_cap(0), 0);
    // The room is the cap less every monster of the store (R492).
    let world = nether_world(Biome::SoulSandValley, 0);
    let mut store = EntityStore::new(Content::get());
    for x in [2.5, 8.5, 13.5] {
      stand(&mut store, &world, MobKind::Skeleton, x, 8.5);
    }
    let area: Vec<ChunkPos> =
      (0..289).map(|i| ChunkPos::new(i % 17, i / 17)).collect();
    let lookup: &dyn Fn(&World, BlockPos) -> bool = &nowhere;
    let pass = NetherPass::begin(&store, &world, &area, lookup);
    assert_eq!(pass.room, 67);
    assert_eq!(pass.charges.len(), 3);
    let few = NetherPass::begin(&store, &world, &[HOME], lookup);
    assert_eq!(few.room, 0, "one chunk has no room");
  }

  #[test]
  fn r555_the_tick_fills_the_nether_to_its_cap_and_no_further() {
    // 25 spawnable chunks give a cap of 6 where the category has 70.
    let content = Content::get();
    let world = nether_world(Biome::NetherWastes, 2);
    let spawnable = world.chunk_positions();
    assert_eq!(spawnable.len(), 25);
    let feet = FAR_PLAYER.center();
    let player = Player::new(feet, GameMode::Survival, content);
    let monster = SpawnCategory::Monster;
    let mut store = EntityStore::new(content);
    let mut spawner = NaturalSpawner::new();
    let mut rng = Rng::new(5563);
    for _ in 0..400 {
      spawner.tick_with_fortress(
        &mut store,
        &world,
        &player,
        &spawnable,
        &everywhere,
        &mut rng,
      );
      let monsters = store.count(monster);
      assert!(monsters <= 6, "{monsters} monsters against a cap of 6");
    }
    assert_eq!(store.count(monster), 6, "the cap is reached");
    for (kind, at) in mobs_of(&store) {
      let listed =
        matches!(kind, MobKind::WitherSkeleton | MobKind::Skeleton);
      assert!(listed, "the fortress list gave {kind:?}");
      assert!(far_enough(FAR_PLAYER, at), "{at:?} is out of range");
    }
    // Without a fortress the wastes list nothing.
    let mut store = EntityStore::new(content);
    for _ in 0..400 {
      spawner.tick(&mut store, &world, &player, &spawnable, &mut rng);
    }
    assert_eq!(store.len(), 0, "the wastes spawned a creature");
  }

  #[test]
  fn r526_nothing_spawns_on_peaceful_in_a_fortress() {
    let mut world = nether_world(Biome::NetherWastes, 0);
    world.difficulty = Difficulty::Peaceful;
    let mut rng = Rng::new(5266);
    for _ in 0..1500 {
      let mobs =
        one_pass(&world, FAR_PLAYER, CENTRE, &everywhere, &mut rng);
      assert!(mobs.is_empty(), "{mobs:?} on Peaceful");
    }
  }

  #[test]
  fn r526_a_fortress_pack_keeps_24_cells_from_the_player() {
    // The player stands 23 cells east of the centre, so only the steps
    // that walk away from him are in range.
    let world = nether_world(Biome::NetherWastes, 0);
    let here = BlockPos::new(31, 64, 8);
    assert!(!far_enough(here, CENTRE));
    let mut rng = Rng::new(5267);
    let mut spawned = 0;
    for _ in 0..1500 {
      for (_, at) in one_pass(&world, here, CENTRE, &everywhere, &mut rng) {
        assert!(far_enough(here, at), "{at:?} is within 24 cells");
        spawned += 1;
      }
    }
    assert!(spawned > 0, "no creature spawned on the far side");
    // Past 128 cells a creature would vanish at once: none is placed.
    let away = BlockPos::new(8, 64, 180);
    for _ in 0..300 {
      let mobs = one_pass(&world, away, CENTRE, &everywhere, &mut rng);
      assert!(mobs.is_empty(), "{mobs:?} past 128 cells");
    }
  }
}
