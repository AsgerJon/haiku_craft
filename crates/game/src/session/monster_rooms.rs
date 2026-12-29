//! The monster rooms of the session: the block entities of their spawners,
//! and the loot of the rooms that an older build saved (Spec 2.11, L884;
//! R578).
//!
//! The generator writes a room with a bare Spawner block, which does
//! nothing. When a chunk becomes `Full`, and when one is read from the
//! save, the session looks at the 14 cells where the spawner of a room of
//! that chunk could stand (`Generator::monster_rooms_tried`), and gives
//! each that holds a Spawner block and has no block entity a spawner of
//! Zombies or of Skeletons.
//!
//! A room that an older build saved also has two chests with nothing in
//! them. Most were filled with nothing, since there was no loot table for
//! them. Some have no block entity at all: before R572 the list of the
//! chests to fill was lost with the session when a chunk was saved as
//! `Decorated`. The step that gives the spawner its block entity fills
//! both. It can come only once for a room, so a chest that a player has
//! emptied stays empty after that.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, MobKind};
use haiku_core::{BlockPos, ChunkPos, Rng};
use haiku_items::{BlockEntity, SpawnerEntity};
use haiku_world::ChestLoot;

use super::{fill_chest, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The salt of the stream that chooses the creature of a room (own value,
/// R578).
const ROOM_KIND_SALT: u64 = 57_800;

/// The creatures that the spawner of a monster room can make, at equal
/// chances (R578).
///
/// APPROX: the description puts a monster spawner in the room [L884] and
/// does not name its creatures. The two are hostile creatures of the dark
/// that the game has and that walk on a floor. The creeper is left out,
/// since its blast would open the room and spoil the chests.
const ROOM_KINDS: [MobKind; 2] = [MobKind::Zombie, MobKind::Skeleton];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Gives the spawner of each monster room of `chunk` its block entity,
  /// if it has none, and fills the chests of such a room when they hold
  /// nothing (R578).
  ///
  /// A cell that has a block entity is left alone, and so is one that is no
  /// Spawner block: no room was written there, or a player has broken the
  /// spawner. The chests of a new chunk were filled when it was decorated
  /// (`keep_decorated`), so the second part finds work only in a chunk of
  /// an older build. The chunk then counts as changed, so that the next
  /// save keeps this.
  ///
  /// It reads one block for each of the 14 attempts, and two more in a
  /// room, and walks over no cells. It does nothing outside the Overworld,
  /// which alone has monster rooms.
  ///
  /// # Panics
  ///
  /// When `chunk` is not loaded.
  pub(super) fn seed_room_spawners(&mut self, chunk: ChunkPos) {
    for room in self.generator.monster_rooms_tried(chunk) {
      let at = room.spawner();
      let bare = self.block_entities.get(at).is_none();
      if !bare || self.kind_in_room(at) != BlockKind::Spawner {
        continue;
      }
      let spawner = SpawnerEntity::new(room_kind(self.world.seed, at));
      self.block_entities.insert(at, BlockEntity::Spawner(spawner));
      for chest in room.chests() {
        self.fill_room_chest(chest);
      }
      self.mark_changed(chunk);
    }
  }

  /// Fills the chest at `at` with the loot of a monster room, if a Chest
  /// block stands there with no item in it (R578). Anything else a player
  /// may have made of the cell is left as it is.
  ///
  /// A Chest block with no block entity counts as empty. An entity comes
  /// when a chest is filled or opened, and it is saved, so a chest without
  /// one never held an item. In a new chunk every chest has one by now
  /// (`keep_decorated`), and no list of chests to fill waits for the cell.
  ///
  /// The loot is the one that the chest gets in a new chunk: it follows
  /// from the world seed and the cell (`fill_chest`).
  fn fill_room_chest(&mut self, at: BlockPos) {
    if self.kind_in_room(at) != BlockKind::Chest {
      return;
    }
    let empty = match self.block_entities.get(at) {
      None => true,
      Some(BlockEntity::Chest(chest)) => {
        (0..chest.len()).all(|i| chest.slot(i).is_none())
      }
      Some(_) => false,
    };
    if !empty {
      return;
    }
    let c = self.world.content();
    let loot = fill_chest(ChestLoot::MonsterRoom, self.world.seed, at, c);
    // `insert` refuses a cell that has an entity, so the empty one goes.
    self.block_entities.remove(at);
    self.block_entities.insert(at, BlockEntity::Chest(loot));
  }

  /// The kind of the block at `at`, a cell of a monster room.
  ///
  /// # Panics
  ///
  /// When the chunk of `at` is not loaded.
  fn kind_in_room(&self, at: BlockPos) -> BlockKind {
    let state = self
      .world
      .block(at)
      .expect("a room lies in the loaded chunk that tried it");
    self.world.content().blocks.kind_of(state)
  }
}

/// The creature of the monster room whose spawner stands at `at`, in the
/// world with `seed` (R578). It follows from the two alone, so a room has
/// the same creature whenever it is asked.
fn room_kind(seed: i64, at: BlockPos) -> MobKind {
  let mut rng = Rng::for_block(seed, ROOM_KIND_SALT, at);
  let choices = u32::try_from(ROOM_KINDS.len()).expect("few kinds");
  ROOM_KINDS[rng.below(choices) as usize]
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{Content, ItemKind, RockKind};
  use haiku_core::{DimensionHeights, Vec3};
  use haiku_gen::MonsterRoom;
  use haiku_items::{Container, ItemStack, ACTIVATION_RANGE};
  use haiku_mobs::{EntityKind, SpawnReason};
  use haiku_player::GameMode;
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::*;
  use crate::chunk_budget::ChunkBudget;
  use crate::session::stronghold_fixture::{
    is_kind, open, reopen, run, scratch, stand, wait_ring, SEED,
  };
  use crate::session::CHEST_SLOTS;

  /// The chunk of the rooms that the tests write.
  const ORIGIN: ChunkPos = ChunkPos::new(0, 0);

  /// The first deep attempt at `ORIGIN`, whose whole box lies below Y 0.
  fn room_of(session: &Session) -> MonsterRoom {
    session.generator.monster_rooms_tried(ORIGIN)[10]
  }

  /// Loads an empty `Decorated` chunk of the Overworld at `pos`.
  fn load_empty(session: &mut Session, pos: ChunkPos) {
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Decorated;
    session.world.insert_chunk(chunk);
  }

  /// Loads the nine empty chunks round `ORIGIN`.
  fn load_nine(session: &mut Session) {
    for x in -1..=1 {
      for z in -1..=1 {
        load_empty(session, ChunkPos::new(x, z));
      }
    }
  }

  /// Writes the blocks of `room`, as the generator does, and no block
  /// entity.
  fn build(session: &mut Session, room: &MonsterRoom) {
    let corner = room.spawner().add(-3, -1, -3);
    let mut put = |at: BlockPos, kind: BlockKind| {
      let state = Content::get().blocks.default_state(kind);
      session
        .world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("a loaded cell takes the block");
    };
    for y in 0..5 {
      for z in 0..7 {
        for x in 0..7 {
          let inside = (1..4).contains(&y)
            && (1..6).contains(&z)
            && (1..6).contains(&x);
          let kind = if inside {
            BlockKind::Air
          } else {
            BlockKind::Rock(RockKind::Cobblestone)
          };
          put(corner.add(x, y, z), kind);
        }
      }
    }
    put(room.spawner(), BlockKind::Spawner);
    for at in room.chests() {
      put(at, BlockKind::Chest);
    }
  }

  /// Leaves `room` as a build before R578 did: its spawner has no block
  /// entity, and its two chests were filled with nothing.
  fn build_old(session: &mut Session, room: &MonsterRoom) {
    build(session, room);
    for at in room.chests() {
      let empty = BlockEntity::Chest(Container::new(CHEST_SLOTS));
      session.block_entities.insert(at, empty);
    }
  }

  /// Reads the chunks within `reach` of `ORIGIN` back from the save.
  fn read(session: &mut Session, reach: i32) {
    session
      .fill_missing(ORIGIN, reach, &mut ChunkBudget::unlimited())
      .expect("the read goes through");
    assert!(session.world.chunk(ORIGIN).is_some(), "it is not saved");
  }

  /// Whether the chunk at `ORIGIN` counts as changed.
  fn changed(session: &Session) -> bool {
    session.world.chunk(ORIGIN).expect("loaded").dirty
  }

  /// The spawner's block entity at `at`, if there is one.
  fn spawner_at(session: &Session, at: BlockPos) -> Option<SpawnerEntity> {
    match session.block_entities.get(at) {
      Some(BlockEntity::Spawner(spawner)) => Some(*spawner),
      _ => None,
    }
  }

  /// The contents of the chest at `at`.
  fn chest_at(session: &Session, at: BlockPos) -> Container {
    match session.block_entities.get(at) {
      Some(BlockEntity::Chest(chest)) => chest.clone(),
      other => panic!("no chest at {at:?}: {other:?}"),
    }
  }

  /// The chest at `at` for writing.
  fn open_chest(session: &mut Session, at: BlockPos) -> &mut Container {
    let Some(BlockEntity::Chest(chest)) = session.block_entities.get_mut(at)
    else {
      panic!("no chest at {at:?}");
    };
    chest
  }

  /// The number of stacks in `chest`.
  fn stacks(chest: &Container) -> usize {
    (0..chest.len()).filter(|&i| chest.slot(i).is_some()).count()
  }

  #[test]
  fn r578_the_creature_of_a_room_follows_from_the_seed_and_the_place() {
    let kinds = |seed: i64| -> Vec<MobKind> {
      (0..400)
        .map(|i| room_kind(seed, BlockPos::new(i * 16 + 7, -20, 9)))
        .collect()
    };
    let first = kinds(SEED);
    assert_eq!(kinds(SEED), first, "asked again, it is the same");
    assert_ne!(kinds(SEED + 1), first, "another world, other rooms");
    let zombies = first.iter().filter(|k| **k == MobKind::Zombie).count();
    // Half of 400 with a deviation of 10: the band is five of them wide.
    assert!((150..=250).contains(&zombies), "{zombies} of 400");
    assert!(first.iter().all(|k| ROOM_KINDS.contains(k)));
  }

  #[test]
  fn r578_an_old_room_is_mended_once_when_it_is_read() {
    let dir = scratch("r578_old");
    let mut session = open(&dir);
    let room = room_of(&session);
    load_empty(&mut session, ORIGIN);
    build_old(&mut session, &room);
    assert_eq!(spawner_at(&session, room.spawner()), None);
    session.close().expect("closes");
    // The owner loads it with this build: it works, and it has its loot.
    let mut again = reopen(&dir);
    read(&mut again, 0);
    let spawner = SpawnerEntity::new(room_kind(SEED, room.spawner()));
    assert_eq!(spawner.range(), ACTIVATION_RANGE);
    assert_eq!(spawner_at(&again, room.spawner()), Some(spawner));
    let c = Content::get();
    for at in room.chests() {
      let loot = fill_chest(ChestLoot::MonsterRoom, SEED, at, c);
      assert!(stacks(&loot) >= 4, "the table is never empty");
      assert_eq!(chest_at(&again, at), loot);
    }
    assert!(changed(&again), "the mended chunk is not saved");
    // He empties one chest. Read again, it stays empty.
    let [first, second] = room.chests();
    open_chest(&mut again, first).take_all();
    let kept = chest_at(&again, second);
    again.close().expect("closes");
    let mut third = reopen(&dir);
    read(&mut third, 0);
    assert_eq!(stacks(&chest_at(&third, first)), 0, "it was filled again");
    assert_eq!(chest_at(&third, second), kept);
    assert_eq!(spawner_at(&third, room.spawner()), Some(spawner));
    assert!(!changed(&third), "there was nothing left to mend");
    drop(third);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r578_a_room_chest_with_no_block_entity_gets_its_loot_once() {
    // Builds before R572 kept the chests to fill in memory only, so a
    // chunk that they saved as `Decorated` came back with bare chests.
    let dir = scratch("r578_bare");
    let mut session = open(&dir);
    let room = room_of(&session);
    load_nine(&mut session);
    build(&mut session, &room);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read(&mut again, 1);
    let c = Content::get();
    for at in room.chests() {
      let loot = fill_chest(ChestLoot::MonsterRoom, SEED, at, c);
      assert!(stacks(&loot) >= 4, "the table is never empty");
      assert_eq!(chest_at(&again, at), loot, "the chest at {at:?}");
    }
    assert!(spawner_at(&again, room.spawner()).is_some());
    assert!(changed(&again), "the mended chunk is not saved");
    // He empties one chest before the chunk is finished. It stays empty
    // through that, and over a save and a load.
    let [first, second] = room.chests();
    open_chest(&mut again, first).take_all();
    let kept = chest_at(&again, second);
    again.finish_ready(ORIGIN, &mut ChunkBudget::unlimited());
    let status = again.world.chunk(ORIGIN).map(|chunk| chunk.status);
    assert_eq!(status, Some(ChunkStatus::Full));
    assert_eq!(stacks(&chest_at(&again, first)), 0, "it was filled again");
    again.close().expect("closes");
    let mut third = reopen(&dir);
    read(&mut third, 1);
    assert_eq!(stacks(&chest_at(&third, first)), 0, "it was filled again");
    assert_eq!(chest_at(&third, second), kept);
    drop(third);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r578_a_chest_that_is_used_or_gone_is_left_alone() {
    let dir = scratch("r578_used");
    let mut session = open(&dir);
    let room = room_of(&session);
    let [used, gone] = room.chests();
    load_empty(&mut session, ORIGIN);
    build_old(&mut session, &room);
    // A player keeps a stick in one chest and has taken the other away.
    let c = Content::get();
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    *open_chest(&mut session, used).slot_mut(26) = Some(stick);
    let mine = chest_at(&session, used);
    session.block_entities.remove(gone);
    let air = c.blocks.default_state(BlockKind::Air);
    session
      .world
      .set_block(gone, air, SetBlockFlags::RAW)
      .expect("a loaded cell takes air");
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read(&mut again, 0);
    assert!(spawner_at(&again, room.spawner()).is_some());
    assert_eq!(chest_at(&again, used), mine, "his chest was touched");
    assert!(again.block_entities.get(gone).is_none(), "{gone:?}");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r578_an_old_room_in_an_unfinished_chunk_is_mended_before_the_end() {
    // The chunk was saved as `Decorated`, at the edge of what was loaded.
    // It is mended when it is read, and finishing it changes no more.
    let dir = scratch("r578_edge");
    let mut session = open(&dir);
    let room = room_of(&session);
    load_nine(&mut session);
    build_old(&mut session, &room);
    session.close().expect("closes");
    let mut again = reopen(&dir);
    read(&mut again, 1);
    let spawner = spawner_at(&again, room.spawner());
    assert!(spawner.is_some(), "it has to work once it is read");
    let [first, second] = room.chests();
    open_chest(&mut again, first).take_all();
    let kept = chest_at(&again, second);
    assert!(stacks(&kept) >= 4, "it has its loot once it is read");
    again.finish_ready(ORIGIN, &mut ChunkBudget::unlimited());
    let status = again.world.chunk(ORIGIN).map(|chunk| chunk.status);
    assert_eq!(status, Some(ChunkStatus::Full));
    assert_eq!(spawner_at(&again, room.spawner()), spawner);
    assert_eq!(stacks(&chest_at(&again, first)), 0);
    assert_eq!(chest_at(&again, second), kept);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r578_a_new_room_has_its_loot_before_its_spawner() {
    let dir = scratch("r578_order");
    let mut session = open(&dir);
    let room = room_of(&session);
    load_nine(&mut session);
    build(&mut session, &room);
    let mut region = session
      .world
      .take_region(ORIGIN)
      .expect("the nine chunks are loaded");
    for at in room.chests() {
      region.push_pending_chest(at, ChestLoot::MonsterRoom);
    }
    session.keep_decorated(region);
    assert_eq!(spawner_at(&session, room.spawner()), None);
    // One stack goes, to tell the chest from one that is filled anew.
    let [first, second] = room.chests();
    assert!(open_chest(&mut session, first).slot_mut(0).take().is_some());
    let before = [first, second].map(|at| chest_at(&session, at));
    assert!(before.iter().all(|chest| stacks(chest) >= 3));
    session.finish_ready(ORIGIN, &mut ChunkBudget::unlimited());
    let spawner = SpawnerEntity::new(room_kind(SEED, room.spawner()));
    assert_eq!(spawner_at(&session, room.spawner()), Some(spawner));
    let after = [first, second].map(|at| chest_at(&session, at));
    assert_eq!(after, before, "a chest with loot was filled again");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The kinds of the creatures that a spawner made and that stand in the
  /// box of `room`.
  fn made_in(session: &Session, room: &MonsterRoom) -> Vec<MobKind> {
    let corner = room.spawner().add(-3, -1, -3);
    let mut out = Vec::new();
    for id in session.entities.ids() {
      if session.entities.reason(id) != Some(SpawnReason::Spawner) {
        continue;
      }
      let entity = session.entities.get(id).expect("a listed one lives");
      let at = BlockPos::containing(entity.body.pos);
      let here = (0..7).contains(&(at.x - corner.x))
        && (0..5).contains(&(at.y - corner.y))
        && (0..7).contains(&(at.z - corner.z));
      match &entity.kind {
        EntityKind::Mob(mob) if here => out.push(mob.kind),
        _ => {}
      }
    }
    out
  }

  #[test]
  fn r578_the_rooms_of_generated_chunks_work_and_have_loot() {
    let dir = scratch("r578_new");
    let mut session = open(&dir);
    // He waits in the air as a spectator, so he wakes no spawner.
    wait_ring(&mut session, Vec3::new(8.5, 300.0, 8.5));
    let mut rooms: Vec<MonsterRoom> = Vec::new();
    for pos in session.full_within(2) {
      let tried = session.generator.monster_rooms_tried(pos);
      rooms.extend(
        tried
          .iter()
          .filter(|r| is_kind(&session, r.spawner(), BlockKind::Spawner)),
      );
    }
    assert!(!rooms.is_empty(), "no monster room in 25 chunks");
    for room in &rooms {
      let at = room.spawner();
      let works = Some(SpawnerEntity::new(room_kind(SEED, at)));
      assert_eq!(spawner_at(&session, at), works, "at {at:?}");
      for chest in room.chests() {
        // A mineshaft may have been written over it.
        if is_kind(&session, chest, BlockKind::Chest) {
          let n = stacks(&chest_at(&session, chest));
          assert!(n > 0, "the chest at {chest:?} is empty");
        }
      }
    }
    // He goes into a room that is whole, and creatures come.
    let whole = rooms.iter().find(|r| {
      let chests = r.chests();
      let feet = r.spawner().add(0, 0, -2);
      chests.iter().all(|at| is_kind(&session, *at, BlockKind::Chest))
        && is_kind(&session, feet, BlockKind::Air)
    });
    let room = *whole.expect("one room has nothing written over it");
    let at = room.spawner();
    session.player.set_game_mode(GameMode::Creative);
    let feet = Vec3::new(
      f64::from(at.x) + 0.5,
      f64::from(at.y),
      f64::from(at.z) - 1.5,
    );
    stand(&mut session, feet);
    // The first batch comes after 20 ticks, and one in 24 makes none. Five
    // batches fit into this wait at the least.
    for _ in 0..4_000 {
      run(&mut session, 1);
      if !made_in(&session, &room).is_empty() {
        break;
      }
    }
    let made = made_in(&session, &room);
    assert!(!made.is_empty(), "the spawner at {at:?} makes nothing");
    let kind = room_kind(SEED, at);
    assert!(made.iter().all(|k| *k == kind), "{made:?}, not {kind:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
