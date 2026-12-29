//! The spawners of the session: the block entities of Spawner blocks, the
//! batches they make, and the ring of vex spawners of the sanctuary
//! (stronghold design 4, 13.4, 13.6, T15; R540).
//!
//! A spawner acts only while a player is within its range, and its
//! creatures appear even where natural spawning is refused (a spawner is
//! not natural spawning), but not on Peaceful. A Spawner block that has
//! no block entity does nothing. That is the case in a mineshaft (cave
//! spiders, L1357), a Nether fortress (blazes) and a woodland mansion
//! (spiders, L1407), since the game has none of these creatures (R578).
//!
//! The generator cannot write block entities, so when a sanctuary chunk
//! becomes `Full`, and when one is read from the save, the session gives
//! each of its ring spawners the entity of a vex spawner if it has none.
//! Both steps are idempotent: a cell that has an entity is left alone.
//! The spawners of the monster rooms get theirs in `monster_rooms.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, MobKind};
use haiku_core::{Aabb, BlockPos, ChunkPos, DimensionId, Rng, Vec3};
use haiku_gen::PointKind;
use haiku_items::{
  BlockEntities, BlockEntity, SpawnerEntity, NEARBY_CAP, NEARBY_RANGE,
  SPAWN_COUNT, SPAWN_RANGE,
};
use haiku_mobs::{EntityStore, SpawnReason};
use haiku_player::GameMode;
use haiku_world::{Difficulty, World};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The range, in blocks, at which a player wakes a spawner of the
/// sanctuary ring (stronghold design 13.4: "its usual range").
///
/// APPROX: the design gives no figure. 16 is the usual range of
/// `SpawnerEntity` (`ACTIVATION_RANGE`), and the ring of R529 was laid out
/// for it. Checked against the real plan (test
/// `r540_the_ring_wakes_a_walker_crossing_it_and_no_one_inside`): the
/// farthest a walker crossing the ring's circle stands from the nearest
/// spawner is about 15.8 blocks, and the nearest a player standing inside
/// the sanctuary comes to a spawner is about 16.3, so one range of 16
/// serves both claims, with a margin of about 0.2 each way. The range is
/// kept per spawner (`SpawnerEntity::with_range`), so it can move without
/// touching the plan.
pub(super) const RING_RANGE: u8 = 16;

/// The creature the ring's spawners make (design 13.4).
pub(super) const RING_KIND: MobKind = MobKind::Vex;

/// The places that a batch tries for one creature, when the creature is
/// not the ring's (R578).
///
/// APPROX, our own figure: the inside of a monster room is 5 by 3 by 5
/// cells and the places lie within `SPAWN_RANGE`, so more than four of
/// five fall in its walls. With one place for each creature a batch made
/// 0.7 creatures on average, and with four it makes 2.2.
const PLACE_TRIES: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step 8f: runs the awake spawners of the ticking chunks (R540).
  ///
  /// Nothing runs while the player waits for a portal trip, is dead, or
  /// is a spectator, so none of them wakes a spawner. Peaceful stops
  /// every spawner, and its clocks stand still meanwhile.
  pub(super) fn tick_spawners(&mut self, ticking: &[ChunkPos]) {
    let waking = self.arrival.is_none()
      && !self.player.dead
      && self.player.game_mode != GameMode::Spectator;
    let feet = waking.then_some(self.player.body.pos);
    run_spawners(
      &mut self.block_entities,
      &mut self.entities,
      &self.world,
      feet,
      ticking,
      &mut self.rng,
    );
  }

  /// Gives each spawner cell of the sanctuary ring that lies in `chunk`
  /// the entity of a vex spawner, if it has none (design 13.4; R540).
  ///
  /// Idempotent. A cell that already has an entity keeps it, and a cell
  /// that is no longer a Spawner block (a player replaced it) is left
  /// alone. Called when a chunk is finished, and when one is read from the
  /// save. It does nothing outside the Nether.
  ///
  /// # Panics
  ///
  /// When a ring cell lies outside the loaded chunk `chunk`.
  pub(super) fn seed_ring_spawners(&mut self, chunk: ChunkPos) {
    if self.dimension != DimensionId::Nether {
      return;
    }
    for site in self.generator.sanctuaries_meeting(chunk) {
      let plan = self.generator.sanctuary_plan(&site);
      for point in plan.points_of(PointKind::Spawner) {
        if point.pos.chunk() == chunk {
          self.seed_spawner(point.pos);
        }
      }
    }
  }

  /// Makes the cell `at` keep a vex spawner, as far as the cell allows.
  fn seed_spawner(&mut self, at: BlockPos) {
    if self.block_entities.get(at).is_some() {
      return;
    }
    let c = self.world.content();
    let state = self
      .world
      .block(at)
      .expect("a ring cell lies in the loaded chunk");
    if c.blocks.kind_of(state) != BlockKind::Spawner {
      return;
    }
    let spawner = SpawnerEntity::with_range(RING_KIND, RING_RANGE);
    self.block_entities.insert(at, BlockEntity::Spawner(spawner));
  }
}

/// Runs every spawner of `blocks` that lies in a ticking chunk for one
/// tick, and returns the number of creatures made (R540).
///
/// A spawner whose range holds `feet` counts its clock down, and when the
/// clock runs out it makes a batch (`make_batch`). `feet` is `None` while
/// no player may wake a spawner. On Peaceful no spawner runs, and no
/// clock moves. An entity whose block is no longer a Spawner is removed
/// when its chunk ticks and a player is near enough for it to run.
pub(super) fn run_spawners(
  blocks: &mut BlockEntities,
  entities: &mut EntityStore,
  world: &World,
  feet: Option<Vec3>,
  ticking: &[ChunkPos],
  rng: &mut Rng,
) -> u32 {
  let Some(feet) = feet else {
    return 0;
  };
  if world.difficulty == Difficulty::Peaceful {
    return 0;
  }
  let mut made = 0;
  for at in blocks.spawner_positions() {
    // R578: the range is asked first. Many chunks hold a monster room, and
    // to look every spawner up in `ticking` on every tick would cost more
    // than all the rest of this step.
    let near = matches!(
      blocks.get(at),
      Some(BlockEntity::Spawner(spawner)) if spawner.wakes_for(at, feet)
    );
    if !near || !ticking.contains(&at.chunk()) {
      continue;
    }
    let state = world
      .block(at)
      .expect("a spawner of a ticking chunk lies in a loaded chunk");
    if world.content().blocks.kind_of(state) != BlockKind::Spawner {
      // The block is gone though its entity stayed (a write that did not
      // report the loss): the entity goes with it, and makes nothing.
      blocks.remove(at);
      continue;
    }
    let Some(BlockEntity::Spawner(spawner)) = blocks.get_mut(at) else {
      unreachable!("{at:?} was listed as a spawner");
    };
    if !spawner.tick(rng) {
      continue;
    }
    let kind = spawner.kind();
    made += make_batch(entities, world, at, kind, rng);
  }
  made
}

/// Makes up to `SPAWN_COUNT` creatures of `kind` near the spawner at
/// `at`, none past `NEARBY_CAP` living ones of that kind within
/// `NEARBY_RANGE` of it, and returns how many came (R540).
///
/// Each creature gets a few places to try (`tries_for`), and one that has
/// no room at any of them is lost, as the batch is a number of tries and
/// not a promise (APPROX: the description gives no retry rule).
fn make_batch(
  entities: &mut EntityStore,
  world: &World,
  at: BlockPos,
  kind: MobKind,
  rng: &mut Rng,
) -> u32 {
  let middle = Vec3::new(
    f64::from(at.x) + 0.5,
    f64::from(at.y) + 0.5,
    f64::from(at.z) + 0.5,
  );
  let reach = Vec3::new(NEARBY_RANGE, NEARBY_RANGE, NEARBY_RANGE);
  let area = Aabb::new(middle - reach, middle + reach);
  let mut made = 0;
  for _ in 0..SPAWN_COUNT {
    if entities.count_living_in(kind, area) >= NEARBY_CAP {
      break;
    }
    let came = (0..tries_for(kind))
      .any(|_| try_place(entities, world, middle, kind, rng));
    if came {
      made += 1;
    }
  }
  made
}

/// The places that a batch tries for one creature of `kind` (R578): one
/// for the creature of the ring, whose spawners stand in open air inside a
/// shell (R540), and `PLACE_TRIES` for every other.
fn tries_for(kind: MobKind) -> u32 {
  if kind == RING_KIND {
    1
  } else {
    PLACE_TRIES
  }
}

/// Tries one place for a creature of `kind` near `middle`, the middle of a
/// spawner's block, and returns whether the creature came (R540).
///
/// The place lies within `SPAWN_RANGE` blocks of the middle on each side,
/// and its feet stand on the level of the spawner's block or one block
/// above or below. The reason of the creature is `SpawnReason::Spawner`,
/// which the no-spawn zones do not refuse, and no light is asked for
/// (1.7.2 of the description).
fn try_place(
  entities: &mut EntityStore,
  world: &World,
  middle: Vec3,
  kind: MobKind,
  rng: &mut Rng,
) -> bool {
  let side = f64::from(SPAWN_RANGE);
  let dx = (rng.next_f64() * 2.0 - 1.0) * side;
  let dz = (rng.next_f64() * 2.0 - 1.0) * side;
  let dy = f64::from(rng.range_i32(-1, 1));
  let feet = middle + Vec3::new(dx, dy - 0.5, dz);
  entities
    .summon(kind, feet, SpawnReason::Spawner, world, rng)
    .is_ok()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use haiku_content::{Content, ItemKind, RockKind};
  use haiku_core::{DimensionHeights, EntityId};
  use haiku_gen::{Generator, PlanPart, StrongholdPlan};
  use haiku_items::{
    EquipmentSlot, ACTIVATION_RANGE, FIRST_DELAY, MAX_DELAY, MIN_DELAY,
    NEARBY_CAP,
  };
  use haiku_mobs::{EntityKind, NoSpawnZones};
  use haiku_player::GameMode;
  use haiku_world::{Chunk, SetBlockFlags};

  use super::super::stronghold_fixture::{
    go, open, reopen, run, scratch, stand,
  };
  use super::*;

  /// The spawner's cell in the tests of the small world.
  const CELL: BlockPos = BlockPos::new(8, 64, 8);

  /// The ticking set of the small world: its one chunk.
  fn ticking() -> Vec<ChunkPos> {
    vec![ChunkPos::new(0, 0)]
  }

  /// A world of one empty loaded chunk, on Normal, with a vex spawner of
  /// the usual range at `CELL` in a new block entity store.
  fn small() -> (World, BlockEntities, EntityStore) {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    world.difficulty = Difficulty::Normal;
    let block = content.blocks.default_state(BlockKind::Spawner);
    world
      .set_block(CELL, block, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes the spawner block");
    let mut blocks = BlockEntities::new();
    let spawner = SpawnerEntity::new(MobKind::Vex);
    blocks.insert(CELL, BlockEntity::Spawner(spawner));
    (world, blocks, EntityStore::new(content))
  }

  /// The spawner at `CELL`.
  fn spawner_of(blocks: &BlockEntities) -> SpawnerEntity {
    match blocks.get(CELL) {
      Some(BlockEntity::Spawner(s)) => *s,
      other => panic!("no spawner at the cell: {other:?}"),
    }
  }

  /// The player's feet at `dx` blocks east of the spawner's middle.
  fn feet_at(dx: f64) -> Option<Vec3> {
    Some(Vec3::new(8.5 + dx, 64.5, 8.5))
  }

  /// The vexes of `store`.
  fn vexes(store: &EntityStore) -> Vec<EntityId> {
    store
      .ids()
      .into_iter()
      .filter(|id| {
        matches!(
          store.get(*id).map(|e| &e.kind),
          Some(EntityKind::Mob(m)) if m.kind == MobKind::Vex
        )
      })
      .collect()
  }

  /// Runs `n` ticks and returns the tick numbers (from 1) on which a
  /// batch made at least one creature, with how many it made. Every
  /// creature is removed after its batch, so that the cap does not hide
  /// the pace.
  fn batches(
    world: &World,
    blocks: &mut BlockEntities,
    store: &mut EntityStore,
    feet: Option<Vec3>,
    n: u32,
  ) -> Vec<(u32, u32)> {
    let mut rng = Rng::new(77);
    let mut out = Vec::new();
    for t in 1..=n {
      let made =
        run_spawners(blocks, store, world, feet, &ticking(), &mut rng);
      if made > 0 {
        out.push((t, made));
        for id in vexes(store) {
          store.remove(id);
        }
      }
    }
    out
  }

  #[test]
  fn r540_a_spawner_stands_still_while_no_player_is_in_range() {
    let (world, mut blocks, mut store) = small();
    let range = f64::from(ACTIVATION_RANGE);
    let made = batches(
      &world,
      &mut blocks,
      &mut store,
      feet_at(range + 0.5),
      3_000,
    );
    assert!(made.is_empty(), "{made:?}");
    assert_eq!(spawner_of(&blocks).delay(), FIRST_DELAY, "no clock ran");
    assert!(store.is_empty());
    // And with no player who may wake it, in range or not.
    let none = batches(&world, &mut blocks, &mut store, None, 3_000);
    assert!(none.is_empty());
    assert_eq!(spawner_of(&blocks).delay(), FIRST_DELAY);
  }

  #[test]
  fn r540_a_spawner_makes_its_batches_at_the_stated_pace() {
    let (world, mut blocks, mut store) = small();
    let made =
      batches(&world, &mut blocks, &mut store, feet_at(6.0), 20_000);
    assert_eq!(made[0], (u32::from(FIRST_DELAY), 4), "four, after 20");
    for pair in made.windows(2) {
      let gap = pair[1].0 - pair[0].0;
      assert!(
        (u32::from(MIN_DELAY)..=u32::from(MAX_DELAY)).contains(&gap),
        "{gap} ticks between batches"
      );
    }
    assert!(made.len() >= 30, "{} batches in 20,000 ticks", made.len());
    // Four tries a batch; a try that falls in the spawner's own block has
    // no room and is lost, so a batch may make fewer.
    assert!(made.iter().all(|&(_, n)| n <= 4), "four a batch: {made:?}");
    let full = made.iter().filter(|&&(_, n)| n == 4).count();
    assert!(full * 10 >= made.len() * 9, "most batches make four");
  }

  #[test]
  fn r540_a_spawner_makes_none_past_the_cap_of_its_creatures_near_it() {
    let (world, mut blocks, mut store) = small();
    let mut rng = Rng::new(5);
    let feet = feet_at(6.0);
    for _ in 0..20_000 {
      let at = ticking();
      run_spawners(&mut blocks, &mut store, &world, feet, &at, &mut rng);
    }
    assert_eq!(
      vexes(&store).len(),
      NEARBY_CAP as usize,
      "the cap is reached, and kept, over 20,000 ticks"
    );
    // Killing one lets the next batch make one more.
    let id = vexes(&store)[0];
    store.remove(id);
    for _ in 0..2_000 {
      let at = ticking();
      run_spawners(&mut blocks, &mut store, &world, feet, &at, &mut rng);
    }
    assert_eq!(vexes(&store).len(), NEARBY_CAP as usize);
  }

  #[test]
  fn r540_a_spawner_makes_none_on_peaceful_and_its_clock_waits() {
    let (mut world, mut blocks, mut store) = small();
    world.difficulty = Difficulty::Peaceful;
    let made =
      batches(&world, &mut blocks, &mut store, feet_at(6.0), 3_000);
    assert!(made.is_empty());
    assert_eq!(spawner_of(&blocks).delay(), FIRST_DELAY);
    world.difficulty = Difficulty::Normal;
    let made =
      batches(&world, &mut blocks, &mut store, feet_at(6.0), 100);
    assert_eq!(made[0].0, u32::from(FIRST_DELAY), "it starts when allowed");
  }

  #[test]
  fn r540_a_spawner_in_a_chunk_that_does_not_tick_stands_still() {
    let (world, mut blocks, mut store) = small();
    let mut rng = Rng::new(6);
    let elsewhere = [ChunkPos::new(5, 5)];
    for _ in 0..500 {
      run_spawners(
        &mut blocks,
        &mut store,
        &world,
        feet_at(6.0),
        &elsewhere,
        &mut rng,
      );
    }
    assert!(store.is_empty());
    assert_eq!(spawner_of(&blocks).delay(), FIRST_DELAY);
  }

  #[test]
  fn r540_its_creatures_appear_where_natural_spawning_is_refused() {
    let (world, mut blocks, mut store) = small();
    store.set_no_spawn_zones(NoSpawnZones::from_boxes(vec![(
      [0, 0, 0],
      [15, 200, 15],
    )]));
    let made =
      batches(&world, &mut blocks, &mut store, feet_at(6.0), 100);
    assert_eq!(made, vec![(u32::from(FIRST_DELAY), 4)]);
  }

  #[test]
  fn r540_a_creature_appears_in_air_and_not_in_the_shell_of_bedrock() {
    // The spawner sits in a shell of bedrock three cells a side, as the
    // ring's spawners do: the shell stops the creature's body, and the
    // creature appears in the air round it (design 13.4).
    let (mut world, mut blocks, mut store) = small();
    let content = Content::get();
    let bedrock = content.blocks.default_state(BlockKind::Bedrock);
    for dx in -1..=1 {
      for dy in -1..=1 {
        for dz in -1..=1 {
          if (dx, dy, dz) == (0, 0, 0) {
            continue;
          }
          let at = CELL.add(dx, dy, dz);
          world
            .set_block(at, bedrock, SetBlockFlags::DEFAULT)
            .expect("a loaded cell takes bedrock");
        }
      }
    }
    let mut rng = Rng::new(8);
    let feet = feet_at(6.0);
    for _ in 0..3_000 {
      let at = ticking();
      run_spawners(&mut blocks, &mut store, &world, feet, &at, &mut rng);
    }
    let found = vexes(&store);
    assert!(!found.is_empty(), "the spawner works inside its shell");
    for id in found {
      let body = &store.get(id).expect("live").body;
      assert!(
        world.collisions(body.aabb()).is_empty(),
        "a vex stands in a block at {:?}",
        body.pos
      );
      let near = (body.pos - Vec3::new(8.5, 64.5, 8.5)).length();
      assert!(near < 6.0, "it appears near the spawner, {near}");
    }
  }

  #[test]
  fn r540_a_spawner_whose_block_is_gone_is_removed_and_makes_none() {
    let (mut world, mut blocks, mut store) = small();
    let air = Content::get().blocks.default_state(BlockKind::Air);
    world
      .set_block(CELL, air, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes air");
    let made = batches(&world, &mut blocks, &mut store, feet_at(6.0), 200);
    assert!(made.is_empty(), "{made:?}");
    assert!(blocks.get(CELL).is_none(), "the ghost entity is gone");
    assert!(vexes(&store).is_empty());
  }

  /// The small world with a monster room round `CELL`, closed on all
  /// sides, whose spawner makes `kind` (R352, R578). The inside is 5 by 3
  /// by 5 cells, with the two chests in opposite corners, and the rock
  /// round it is thicker than `SPAWN_RANGE` reaches.
  fn closed_room(kind: MobKind) -> (World, BlockEntities, EntityStore) {
    let (mut world, mut blocks, store) = small();
    let content = Content::get();
    for y in -3..=6 {
      for z in -5..=5 {
        for x in -5..=5 {
          let inside = (0..=2).contains(&y)
            && (-2..=2).contains(&z)
            && (-2..=2).contains(&x);
          let block = match (x, y, z) {
            (0, 0, 0) => BlockKind::Spawner,
            (-2, 0, -2) | (2, 0, 2) => BlockKind::Chest,
            _ if inside => BlockKind::Air,
            _ => BlockKind::Rock(RockKind::Cobblestone),
          };
          let state = content.blocks.default_state(block);
          world
            .set_block(CELL.add(x, y, z), state, SetBlockFlags::RAW)
            .expect("a loaded cell takes the block");
        }
      }
    }
    blocks.remove(CELL);
    let spawner = SpawnerEntity::new(kind);
    blocks.insert(CELL, BlockEntity::Spawner(spawner));
    (world, blocks, store)
  }

  #[test]
  fn r578_a_batch_in_a_closed_room_makes_about_two_creatures() {
    // One place in 5.5 has room, so with four places for each of four
    // creatures a batch makes 4 * (1 - 0.82^4) = 2.2 of them.
    for kind in [MobKind::Zombie, MobKind::Skeleton] {
      let (world, _, mut store) = closed_room(kind);
      let mut rng = Rng::new(41);
      let mut made = 0;
      for _ in 0..1_000 {
        made += make_batch(&mut store, &world, CELL, kind, &mut rng);
        for id in store.ids() {
          let body = &store.get(id).expect("live").body;
          let (at, free) = (body.pos, world.collisions(body.aabb()));
          assert!(free.is_empty(), "{kind:?} stands in a block at {at:?}");
          assert!((6.0..11.0).contains(&at.x), "outside at {at:?}");
          assert!((6.0..11.0).contains(&at.z), "outside at {at:?}");
          store.remove(id);
        }
      }
      let mean = f64::from(made) / 1_000.0;
      assert!((1.9..=2.5).contains(&mean), "{mean} {kind:?} a batch");
    }
    assert_eq!(tries_for(RING_KIND), 1, "the ring is as it was (R540)");
  }

  #[test]
  fn r578_a_room_makes_its_kind_in_range_and_nothing_out_of_it() {
    let content = Content::get();
    for kind in [MobKind::Zombie, MobKind::Skeleton] {
      let (world, mut blocks, mut store) = closed_room(kind);
      let mut rng = Rng::new(12);
      let at = ticking();
      let far = feet_at(f64::from(ACTIVATION_RANGE) + 0.5);
      for _ in 0..3_000 {
        run_spawners(&mut blocks, &mut store, &world, far, &at, &mut rng);
      }
      assert!(store.is_empty(), "{kind:?} with nobody in range");
      assert_eq!(spawner_of(&blocks).delay(), FIRST_DELAY, "no clock ran");
      let near = feet_at(2.0);
      for _ in 0..3_000 {
        run_spawners(&mut blocks, &mut store, &world, near, &at, &mut rng);
      }
      let cap = NEARBY_CAP as usize;
      assert!((1..=cap).contains(&store.len()), "{} came", store.len());
      for id in store.ids() {
        assert_eq!(store.reason(id), Some(SpawnReason::Spawner));
        let entity = store.get(id).expect("live");
        let EntityKind::Mob(mob) = &entity.kind else {
          panic!("a spawner makes creatures only");
        };
        assert_eq!(mob.kind, kind);
        // A skeleton comes with its bow, as every skeleton does.
        if kind == MobKind::Skeleton {
          let held = mob.equipped(EquipmentSlot::Mainhand);
          let held = held.map(|stack| stack.def(content).kind);
          assert_eq!(held, Some(ItemKind::Bow));
        }
      }
    }
  }

  /// The inside of a sanctuary: the boxes a player stands in once he
  /// has come through the portal.
  fn inside_boxes(plan: &StrongholdPlan) -> Vec<haiku_gen::PlanBox> {
    [
      PlanPart::Sanctuary,
      PlanPart::SanctuaryStaging,
      PlanPart::EndDais,
    ]
    .into_iter()
    .flat_map(|part| plan.boxes_of(part).copied().collect::<Vec<_>>())
    .collect()
  }

  /// The ring of `plan` as the session seeds it.
  fn ring(plan: &StrongholdPlan) -> Vec<(BlockPos, SpawnerEntity)> {
    plan
      .points_of(PointKind::Spawner)
      .map(|p| (p.pos, SpawnerEntity::with_range(RING_KIND, RING_RANGE)))
      .collect()
  }

  /// The sanctuary plans of a few worlds.
  fn real_plans() -> Vec<Arc<StrongholdPlan>> {
    let content = Content::get();
    let mut out = Vec::new();
    for seed in [1_i64, 5, 77, 4_242, -9_001] {
      let generator = Generator::new(seed, content);
      for (x, z) in [(0, 0), (3_000, -2_000), (-5_000, 7_000)] {
        let site = generator.sanctuary_site_nearest(x, z);
        out.push(generator.sanctuary_plan(&site));
      }
    }
    out
  }

  #[test]
  fn r540_the_ring_wakes_a_walker_crossing_it_and_no_one_inside() {
    // Design 13.4 and T15: a player who arrives by the portal and stays
    // inside wakes none of the eight, and nobody crosses the ring on foot
    // without waking at least one. Checked on real sanctuary plans, with
    // the range of the ring and the wake rule of the block entity.
    for plan in real_plans() {
      let spawners = ring(&plan);
      assert_eq!(spawners.len(), 8);
      let wakes = |feet: Vec3| {
        spawners
          .iter()
          .filter(|entry| entry.1.wakes_for(entry.0, feet))
          .count()
      };
      // Inside: every spot of the floor of every box a player stands in,
      // on a half-block grid with the far edges included.
      for b in inside_boxes(&plan) {
        let y = f64::from(b.feet.max(b.area.lo[1]));
        let (lo, hi) = (b.area.lo, b.area.hi);
        let steps = |lo: i32, hi: i32| {
          let n = (hi + 1 - lo) * 2;
          (0..=n).map(move |i| {
            (f64::from(lo) + f64::from(i) * 0.5).min(f64::from(hi) + 0.999)
          })
        };
        for x in steps(lo[0], hi[0]) {
          for z in steps(lo[2], hi[2]) {
            let feet = Vec3::new(x, y, z);
            assert_eq!(wakes(feet), 0, "{:?} wakes one at {feet:?}", b.part);
          }
        }
      }
      // On foot across the ring: the circle through the spawners, walked
      // at a quarter of a degree, on the roof and on top of a shell.
      let (sx, sz) = plan.site().sanctuary_axis();
      let (cx, cz) = (f64::from(sx) + 0.5, f64::from(sz) + 0.5);
      for step in 0..1_440 {
        let angle = f64::from(step) * 0.25_f64.to_radians();
        for y in [128.0, 131.0] {
          let feet = Vec3::new(
            cx + 40.0 * angle.cos(),
            y,
            cz + 40.0 * angle.sin(),
          );
          assert!(
            wakes(feet) >= 1,
            "a walker at {feet:?} wakes none (angle {step} quarter degrees)"
          );
        }
      }
    }
  }

  #[test]
  fn r540_the_ring_is_eight_vex_spawners_of_the_usual_range() {
    assert_eq!(RING_KIND, MobKind::Vex);
    assert_eq!(RING_RANGE, ACTIVATION_RANGE, "APPROX: the usual range");
  }

  /// The ring cell with the largest x of the plan of the sanctuary
  /// nearest to the origin of the world of `session`, and the plan.
  fn east_cell(
    session: &Session,
    site: &haiku_gen::StrongholdSite,
  ) -> (BlockPos, Vec<BlockPos>) {
    let plan = session.generator.sanctuary_plan(site);
    let mut cells: Vec<BlockPos> =
      plan.points_of(PointKind::Spawner).map(|p| p.pos).collect();
    cells.sort_by_key(|c| (c.x, c.z));
    (*cells.last().expect("a ring"), cells)
  }

  #[test]
  fn r540_the_cells_get_their_entity_once_wake_by_range_and_survive_a_save()
  {
    let dir = scratch("ring");
    let mut session = open(&dir);
    let site = session.generator.stronghold_site_nearest(0, 0);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    let (east, ring_cells) = east_cell(&session, &site);
    // Outside the ring, 20 blocks from the east spawner, out of range of
    // every spawner (the nearest neighbour is 42 away).
    let outside = Vec3::new(
      f64::from(east.x) + 20.5,
      128.0,
      f64::from(east.z) + 0.5,
    );
    go(&mut session, outside);
    session.player.set_game_mode(GameMode::Creative);
    let entity = |s: &Session, at: BlockPos| match s.block_entities.get(at)
    {
      Some(BlockEntity::Spawner(e)) => Some(*e),
      _ => None,
    };
    let seeded = entity(&session, east).expect("the cell got its entity");
    assert_eq!(seeded.kind(), MobKind::Vex);
    assert_eq!(seeded.range(), RING_RANGE);
    // Once: seeding again changes nothing and adds nothing.
    let count = session.block_entities.spawner_positions().len();
    session.seed_ring_spawners(east.chunk());
    assert_eq!(entity(&session, east), Some(seeded));
    assert_eq!(session.block_entities.spawner_positions().len(), count);
    for cell in session.block_entities.spawner_positions() {
      assert!(ring_cells.contains(&cell), "{cell:?} is no ring cell");
    }
    // Out of range it stands still and makes nothing.
    stand(&mut session, outside);
    run(&mut session, 300);
    let still = entity(&session, east).expect("kept");
    assert_eq!(still.delay(), FIRST_DELAY, "no clock ran out of range");
    let area = Aabb::new(
      Vec3::new(-1e6, 0.0, -1e6),
      Vec3::new(1e6, 255.0, 1e6),
    );
    assert_eq!(
      session.entities.count_living_in(MobKind::Vex, area),
      0,
      "no vex without a player in range"
    );
    // In range it works.
    let near = Vec3::new(
      f64::from(east.x) + 8.5,
      128.0,
      f64::from(east.z) + 0.5,
    );
    stand(&mut session, near);
    run(&mut session, 120);
    let awake = entity(&session, east).expect("kept");
    assert!(awake.delay() > 0 && awake.delay() != FIRST_DELAY);
    let made = session.entities.count_living_in(MobKind::Vex, area);
    assert!((1..=NEARBY_CAP).contains(&made), "{made} vexes after 120");
    // The clock is saved with the chunk: a reopened world has the same
    // entity and seeds nothing over it.
    let saved = entity(&session, east).expect("kept");
    session.close().expect("saves");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension, DimensionId::Nether);
    let at = Vec3::new(
      f64::from(east.x) + 20.5,
      128.0,
      f64::from(east.z) + 0.5,
    );
    go(&mut again, at);
    let loaded = match again.block_entities.get(east) {
      Some(BlockEntity::Spawner(e)) => *e,
      other => panic!("the saved spawner is gone: {other:?}"),
    };
    assert_eq!(loaded.kind(), saved.kind());
    assert_eq!(loaded.range(), saved.range());
    assert!(loaded.delay() <= saved.delay(), "the clock kept its place");
    assert_ne!(loaded.delay(), FIRST_DELAY);
    again.close().expect("saves");
  }
}
