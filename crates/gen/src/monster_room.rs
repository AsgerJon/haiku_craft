//! MonsterRoom: the monster room of Spec 2.11, a small cobblestone room
//! with a monster spawner and chests, sealed in solid rock (R352).
//!
//! The rooms are the first feature of the underground structures step
//! (Spec 2.12, L899). Each chunk makes 10 attempts at a height from 0 to
//! 319, and 4 attempts from -58 to -1 [L884]. An attempt writes its room
//! only when the whole box lies in base rock, so a room never breaks into
//! a cave (APPROX). Base rock is Stone, its variants, Tuff and Deepslate
//! (`OreHost`): below Y 0 the ground is Deepslate, and a neighbour chunk
//! that was decorated first may have put granite or tuff here (R572). The
//! box lies inside the chunk, so only the chunk that makes the attempt
//! writes it. Its two chests are pending with the monster room loot, which
//! the session fills from a table of our own (R578).
//!
//! The generator cannot write block entities, so a room is written with a
//! bare Spawner block. The attempts of a chunk follow from the seed alone
//! (`MonsterRoom::attempts`), and the session reads them to find the
//! spawners and to give each its block entity (R578).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, Rng, CHUNK_WIDTH};
use haiku_world::{ChestLoot, ChunkRegion};

use crate::ore_host::OreHost;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the monster room stream (architecture 4.9, own value).
const SALT: u64 = 10_300;

/// Attempts per chunk at any height from `ANYWHERE_LOW` to `ANYWHERE_HIGH`
/// [L884] (R352). The spec's count is read as attempts (APPROX).
const ANYWHERE_ATTEMPTS: u32 = 10;

/// The lowest attempt height of the anywhere band [L884].
const ANYWHERE_LOW: i32 = 0;

/// The highest attempt height of the anywhere band [L884].
const ANYWHERE_HIGH: i32 = 319;

/// Attempts per chunk in the deep band, from `DEEP_LOW` to `DEEP_HIGH`
/// [L884] (R352). The spec's count is read as attempts (APPROX).
const DEEP_ATTEMPTS: u32 = 4;

/// The lowest attempt height of the deep band [L884].
const DEEP_LOW: i32 = -58;

/// The highest attempt height of the deep band [L884].
const DEEP_HIGH: i32 = -1;

/// Salt of the choice which attempts are kept (own value, R578).
const KEPT_SALT: u64 = 10_301;

/// One attempt in this many is kept (APPROX, own figure; R578).
///
/// The spec counts attempts and does not say how many of them succeed
/// [L884]. Nearly every attempt under the ground lies whole in rock, which
/// gave 3 to 6 rooms in each chunk. As long as the rooms were empty that
/// did not matter. With loot and creatures it would, so about one chunk
/// in five has a room now.
const KEPT_ONE_IN: u32 = 20;

/// The room's width along x, walls included (APPROX, R352): the spec
/// gives "a small cobblestone room" [L884] and no size.
const WIDTH: i32 = 7;

/// The room's height from floor to roof, both included (APPROX, R352).
const HEIGHT: i32 = 5;

/// The room's depth along z, walls included (APPROX, R352).
const DEPTH: i32 = 7;

/// The local layer of the spawner and the chests, the first above the
/// floor (APPROX, R352).
const STANDS_AT: i32 = 1;

/// The local column of the spawner, on the first layer above the floor
/// (APPROX, R352): the spec places a spawner in the room [L884] but not
/// where.
const SPAWNER_AT: (i32, i32) = (3, 3);

/// The local columns of the two chests, on the first layer above the
/// floor (APPROX, R352): the spec says "chests" [L884] and gives neither
/// their number nor their place.
const CHEST_AT: [(i32, i32); 2] = [(1, 1), (5, 5)];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One attempt at a monster room: the place where its box would stand
/// (Spec 2.11, L884; R578).
///
/// The seed and the chunk give the place, and the rock around it decides
/// whether the room is written. So an attempt names cells to look at, and
/// a room stands only where the cell of the spawner holds a Spawner block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonsterRoom {
  /// The west, low and north corner of the box, walls included.
  origin: BlockPos,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MonsterRoom {
  /// The attempts of `chunk` in the world with `seed`, in the order in
  /// which they are made (Spec 2.11, L884; R578).
  ///
  /// The anywhere band runs first, then the deep band, each drawing its
  /// places from the chunk's own stream. Nothing but the seed and the
  /// chunk is read, so `place` and the session get the same list.
  pub(crate) fn attempts(seed: i64, chunk: ChunkPos) -> Vec<MonsterRoom> {
    let mut rng = Rng::for_chunk(seed, SALT, chunk);
    let mut out = Vec::new();
    for (count, low, high) in [
      (ANYWHERE_ATTEMPTS, ANYWHERE_LOW, ANYWHERE_HIGH),
      (DEEP_ATTEMPTS, DEEP_LOW, DEEP_HIGH),
    ] {
      for _ in 0..count {
        let x = chunk.min_block_x() + rng.range_i32(0, CHUNK_WIDTH - WIDTH);
        let z = chunk.min_block_z() + rng.range_i32(0, CHUNK_WIDTH - DEPTH);
        let y = rng.range_i32(low, high);
        out.push(MonsterRoom {
          origin: BlockPos::new(x, y, z),
        });
      }
    }
    out
  }

  /// Whether this attempt is made at all in the world with `seed`
  /// (`KEPT_ONE_IN`, R578).
  ///
  /// The choice has a stream of its own, so the places of the attempts are
  /// those of the builds that kept them all, and the rooms of those builds
  /// are still found.
  pub(crate) fn is_kept(&self, seed: i64) -> bool {
    Rng::for_block(seed, KEPT_SALT, self.origin).below(KEPT_ONE_IN) == 0
  }

  /// The cell of the spawner, if the room was written (R578).
  pub fn spawner(&self) -> BlockPos {
    self.origin.add(SPAWNER_AT.0, STANDS_AT, SPAWNER_AT.1)
  }

  /// The cells of the two chests, if the room was written (R578).
  pub fn chests(&self) -> [BlockPos; 2] {
    CHEST_AT.map(|(lx, lz)| self.origin.add(lx, STANDS_AT, lz))
  }
}

/// Places the monster rooms that the attempts of the centre chunk of
/// `region` reach, as far as they are kept (Spec 2.11, L884; R578).
///
/// The places are fixed before the first room is written, so the seed
/// fixes every room, whether an attempt succeeds or not.
pub(crate) fn place(region: &mut ChunkRegion, seed: i64) {
  for room in MonsterRoom::attempts(seed, region.center()) {
    if room.is_kept(seed) {
      place_room(region, room.origin);
    }
  }
}

/// Writes the room whose floor corner is `origin`, if its whole box lies
/// in base rock inside the region.
///
/// Every cell of the box is written, so the room replaces the rock it
/// sits in. Each chest is recorded as pending with the monster room loot.
fn place_room(region: &mut ChunkRegion, origin: BlockPos) {
  if !is_solid_rock(region, origin) {
    return;
  }
  let content = region.content();
  for ly in 0..HEIGHT {
    for lz in 0..DEPTH {
      for lx in 0..WIDTH {
        let kind = cell_kind(lx, ly, lz);
        let pos = origin.add(lx, ly, lz);
        region.set_block(pos, content.blocks.default_state(kind));
        if kind == BlockKind::Chest {
          region.push_pending_chest(pos, ChestLoot::MonsterRoom);
        }
      }
    }
  }
}

/// Whether every cell of the room box at `origin` lies inside the region
/// and is base rock (`OreHost`).
fn is_solid_rock(region: &ChunkRegion, origin: BlockPos) -> bool {
  (0..HEIGHT).all(|ly| {
    (0..DEPTH).all(|lz| {
      (0..WIDTH).all(|lx| {
        let pos = origin.add(lx, ly, lz);
        region.contains(pos) && OreHost::of(kind_at(region, pos)).is_some()
      })
    })
  })
}

/// The block kind of the room cell (`lx`, `ly`, `lz`).
///
/// The shell is cobblestone: the floor, the roof and the four walls. The
/// inside is air, except the spawner and the chests on the first layer
/// above the floor.
fn cell_kind(lx: i32, ly: i32, lz: i32) -> BlockKind {
  let shell = lx == 0
    || lx == WIDTH - 1
    || lz == 0
    || lz == DEPTH - 1
    || ly == 0
    || ly == HEIGHT - 1;
  if shell {
    BlockKind::Rock(RockKind::Cobblestone)
  } else if ly != STANDS_AT {
    BlockKind::Air
  } else if (lx, lz) == SPAWNER_AT {
    BlockKind::Spawner
  } else if CHEST_AT.contains(&(lx, lz)) {
    BlockKind::Chest
  } else {
    BlockKind::Air
  }
}

/// The kind of the block at `pos`.
///
/// # Panics
///
/// When `pos` lies outside the region's columns.
fn kind_at(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
  region.content().blocks.kind_of(region.block(pos))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    place_room, MonsterRoom, DEEP_HIGH, DEEP_LOW, HEIGHT, KEPT_ONE_IN,
  };
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, CHUNK_WIDTH};
  use haiku_world::{ChestLoot, Chunk, ChunkRegion, World};

  /// The seed of the tests.
  const SEED: i64 = 7;

  /// The highest stone of the test ground: stone lies at Y 63 and below.
  const TOP: i32 = 63;

  /// A region of stone from the bottom of the world up to `top`, around
  /// `centre`. Above `top` the region is air.
  fn rock_region(centre: ChunkPos, top: i32) -> ChunkRegion {
    region_of(centre, top, RockKind::Stone)
  }

  /// The region of `rock_region`, built of `rock` in place of stone.
  fn region_of(centre: ChunkPos, top: i32, rock: RockKind) -> ChunkRegion {
    let content = Content::get();
    let state = content.blocks.default_state(BlockKind::Rock(rock));
    let mut world = World::new(SEED, Rng::new(SEED as u64), content);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in -64..=top {
              chunk.set_raw(lx, y, lz, state, content);
            }
          }
        }
        world.insert_chunk(chunk);
      }
    }
    world
      .take_region(centre)
      .expect("the nine chunks were inserted")
  }

  /// The kind of the block at `pos` in `region`.
  fn kind(region: &ChunkRegion, pos: BlockPos) -> BlockKind {
    region.content().blocks.kind_of(region.block(pos))
  }

  /// Writes every attempt of the centre chunk of `region`, kept or not, so
  /// that a test has rooms to look at.
  fn place(region: &mut ChunkRegion, seed: i64) {
    for room in MonsterRoom::attempts(seed, region.center()) {
      place_room(region, room.origin);
    }
  }

  /// The positions in the centre chunk of every block of kind `want`.
  fn positions_of(region: &ChunkRegion, want: BlockKind) -> Vec<BlockPos> {
    let heights = DimensionHeights::OVERWORLD;
    let centre = region.center();
    let mut out = Vec::new();
    for y in heights.min_y..=heights.max_y() {
      for z in centre.min_block_z()..centre.min_block_z() + CHUNK_WIDTH {
        for x in centre.min_block_x()..centre.min_block_x() + CHUNK_WIDTH {
          let pos = BlockPos::new(x, y, z);
          if kind(region, pos) == want {
            out.push(pos);
          }
        }
      }
    }
    out
  }

  #[test]
  fn r352_a_monster_room_is_underground_in_the_rock() {
    let centre = ChunkPos::new(0, 0);
    let mut region = rock_region(centre, TOP);
    place(&mut region, SEED);
    let spawners = positions_of(&region, BlockKind::Spawner);
    assert!(!spawners.is_empty(), "no monster room in the chunk");
    for at in spawners {
      // The spawner lies on the first layer above the floor, so the roof
      // is three layers above the spawner.
      let roof = at.y + HEIGHT - 2;
      assert!(roof <= TOP, "the room at {at:?} reaches the open air");
      assert_eq!(at.chunk(), centre, "the room at {at:?} leaves the chunk");
    }
  }

  // R578: the name ended in `and_empty`, for the session filled these
  // chests with nothing while there was no table for them.
  #[test]
  fn r352_a_monster_room_holds_two_chests_that_are_pending() {
    let mut region = rock_region(ChunkPos::new(0, 0), TOP);
    place(&mut region, SEED);
    let rooms = positions_of(&region, BlockKind::Spawner).len();
    assert!(rooms > 0, "no monster room in the chunk");
    let chests = region.take_pending_chests();
    assert_eq!(chests.len(), 2 * rooms, "two chests per room");
    for (at, loot) in &chests {
      assert_eq!(*loot, ChestLoot::MonsterRoom, "the loot of {at:?}");
      assert_eq!(kind(&region, *at), BlockKind::Chest, "no chest at {at:?}");
    }
  }

  #[test]
  fn r572_a_deep_monster_room_sits_in_the_deepslate() {
    // The surface rules leave no Stone at Y 0 and below (L427), so the
    // deep band meets Deepslate only. The rock here ends at Y 0 and the
    // attempts of the other band start there, so each room is a deep one.
    let centre = ChunkPos::new(0, 0);
    let mut region = region_of(centre, 0, RockKind::Deepslate);
    place(&mut region, SEED);
    let spawners = positions_of(&region, BlockKind::Spawner);
    assert!(!spawners.is_empty(), "no monster room in the deepslate");
    for at in spawners {
      let floor = at.y - 1;
      assert!((DEEP_LOW..=DEEP_HIGH).contains(&floor), "a floor at {floor}");
    }
  }

  #[test]
  fn r572_a_room_stands_the_same_in_every_base_rock() {
    // The blobs of a neighbour decorated first may have reached into this
    // chunk, and must not take its rooms away.
    let centre = ChunkPos::new(0, 0);
    let mut stone = rock_region(centre, TOP);
    place(&mut stone, SEED);
    let rooms = positions_of(&stone, BlockKind::Spawner);
    assert!(!rooms.is_empty(), "no monster room in the chunk");
    for rock in [RockKind::Granite, RockKind::Tuff, RockKind::Deepslate] {
      let mut other = region_of(centre, TOP, rock);
      place(&mut other, SEED);
      let found = positions_of(&other, BlockKind::Spawner);
      assert_eq!(found, rooms, "the rooms in {rock:?}");
    }
  }

  #[test]
  fn r352_rooms_are_not_placed_in_air() {
    let mut region = rock_region(ChunkPos::new(0, 0), -65);
    place(&mut region, SEED);
    let spawners = positions_of(&region, BlockKind::Spawner);
    assert!(spawners.is_empty(), "a room was placed in air");
  }

  #[test]
  fn r352_the_same_seed_gives_the_same_rooms() {
    let centre = ChunkPos::new(0, 0);
    let mut first = rock_region(centre, TOP);
    let mut again = rock_region(centre, TOP);
    place(&mut first, SEED);
    place(&mut again, SEED);
    let heights = DimensionHeights::OVERWORLD;
    for y in heights.min_y..=heights.max_y() {
      for z in centre.min_block_z()..centre.min_block_z() + CHUNK_WIDTH {
        for x in centre.min_block_x()..centre.min_block_x() + CHUNK_WIDTH {
          let pos = BlockPos::new(x, y, z);
          assert_eq!(first.block(pos), again.block(pos), "at {pos:?}");
        }
      }
    }
  }

  #[test]
  fn r578_the_attempts_of_a_chunk_are_the_places_of_its_rooms() {
    for (x, z) in [(0, 0), (-3, 2), (5, -7)] {
      let centre = ChunkPos::new(x, z);
      let tried = MonsterRoom::attempts(SEED, centre);
      assert_eq!(tried.len(), 14, "ten anywhere and four deep [L884]");
      let cells = tried.iter().flat_map(|room| {
        let [first, second] = room.chests();
        [room.spawner(), first, second]
      });
      for cell in cells {
        assert_eq!(cell.chunk(), centre, "{cell:?} is in another chunk");
      }
      let mut region = rock_region(centre, TOP);
      place(&mut region, SEED);
      let stands = |at: BlockPos| kind(&region, at) == BlockKind::Spawner;
      let rooms: Vec<MonsterRoom> =
        tried.into_iter().filter(|r| stands(r.spawner())).collect();
      assert!(!rooms.is_empty(), "no monster room in {centre:?}");
      // Every spawner of the chunk is the one of an attempt.
      let order = |p: &BlockPos| (p.y, p.z, p.x);
      let mut spawners: Vec<BlockPos> =
        rooms.iter().map(MonsterRoom::spawner).collect();
      spawners.sort_by_key(order);
      assert_eq!(spawners, positions_of(&region, BlockKind::Spawner));
      // And so is every chest, in the order in which they are pending.
      let chests: Vec<BlockPos> =
        rooms.iter().flat_map(MonsterRoom::chests).collect();
      let pending: Vec<BlockPos> = region
        .take_pending_chests()
        .into_iter()
        .map(|(at, _)| at)
        .collect();
      assert_eq!(chests, pending, "the chests of {centre:?}");
    }
  }

  #[test]
  fn r578_the_attempts_do_not_read_the_rock() {
    // A chunk of air holds no room, and its attempts are the same.
    let centre = ChunkPos::new(0, 0);
    let before = MonsterRoom::attempts(SEED, centre);
    let mut region = rock_region(centre, -65);
    place(&mut region, SEED);
    assert_eq!(MonsterRoom::attempts(SEED, centre), before);
    let held = before
      .iter()
      .filter(|r| kind(&region, r.spawner()) == BlockKind::Spawner)
      .count();
    assert_eq!(held, 0, "an attempt is not yet a room");
  }

  #[test]
  fn r578_one_attempt_in_twenty_is_kept() {
    let mut tried = 0_u32;
    let mut kept = 0_u32;
    for x in 0..40 {
      for z in 0..25 {
        for room in MonsterRoom::attempts(SEED, ChunkPos::new(x, z)) {
          tried += 1;
          kept += u32::from(room.is_kept(SEED));
        }
      }
    }
    assert_eq!(tried, 14_000);
    let mean = tried / KEPT_ONE_IN;
    assert!(kept.abs_diff(mean) < 150, "{kept} of {tried} are kept");
  }

  #[test]
  fn r578_only_the_kept_attempts_are_written() {
    // The first chunk with a kept attempt that lies whole in the rock.
    let deep =
      |r: &MonsterRoom| r.is_kept(SEED) && r.origin.y + HEIGHT < TOP;
    let centre = (0..500)
      .map(|x| ChunkPos::new(x, 0))
      .find(|c| MonsterRoom::attempts(SEED, *c).iter().any(deep))
      .expect("a room in 500 chunks");
    let mut region = rock_region(centre, TOP);
    super::place(&mut region, SEED);
    let found = positions_of(&region, BlockKind::Spawner);
    assert!(!found.is_empty(), "the room of {centre:?} is missing");
    for at in found {
      let tried = MonsterRoom::attempts(SEED, centre);
      let own = tried.iter().find(|r| r.spawner() == at);
      assert!(own.is_some_and(|r| r.is_kept(SEED)), "{at:?} is not kept");
    }
  }
}
