//! Joining: the first standing spot of a new player (R572; Spec 1.1.3).
//!
//! The generator picks the world spawn on terrain that is not decorated
//! yet, and a new player starts there. The decoration of that chunk may
//! then put a tree trunk, a wall or a lava lake on the spot, or open a cave
//! under it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, BlockPos, ChunkPos, DimensionId, Vec3};
use haiku_player::Pose;
use haiku_world::World;

use super::travel::block_feet;
use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the world spawn along x and z the first standing spot may
/// lie, in blocks (APPROX: L77 gives 10 for a respawn and names no radius
/// for a first join).
const SPOT_REACH: i32 = 10;

/// How far above or below the world spawn the first standing spot may
/// lie, in blocks (APPROX, no line gives one). It keeps the player on the
/// ground around the spawn, off the tree tops.
const SPOT_RISE: i32 = 4;

/// How far under the feet the ground of a standing spot is looked for, in
/// blocks (APPROX, the depth the respawn search takes).
const FLOOR_PROBE: f64 = 0.1;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Moves a new player who cannot stand on the world spawn point to the
  /// nearest spot where he can, once the chunk `decorated` is the chunk
  /// of that point.
  ///
  /// This runs in the step that decorates the chunk, so it comes before
  /// the player's next tick: until then the bare terrain, or a chunk that
  /// is not loaded, held him in place. A chunk is decorated once in the
  /// life of a world. A player who is not on the spawn point is not new,
  /// and stays where he is. With no spot in reach the player stays on the
  /// spawn point.
  pub(super) fn settle_new_player(&mut self, decorated: ChunkPos) {
    let spawn = self.world.spawn;
    let new_here = self.dimension == DimensionId::Overworld
      && decorated == spawn.chunk()
      && BlockPos::containing(self.player.body.pos) == spawn;
    if !new_here || can_stand(&self.world, spawn) {
      return;
    }
    if let Some(cell) = nearest_spot(&self.world, spawn) {
      self.place_player(block_feet(cell));
    }
  }
}

/// The cell nearest to `spawn` where a player can stand, within
/// `SPOT_REACH` and `SPOT_RISE` of it. Equal distances go by x, then y,
/// then z.
///
/// The cells of the spawn chunk come before all others: a neighbour may
/// still wait for its decoration, which can change its ground.
fn nearest_spot(w: &World, spawn: BlockPos) -> Option<BlockPos> {
  let home = spawn.chunk();
  (-SPOT_REACH..=SPOT_REACH)
    .flat_map(|dx| (-SPOT_REACH..=SPOT_REACH).map(move |dz| (dx, dz)))
    .flat_map(|(dx, dz)| {
      (-SPOT_RISE..=SPOT_RISE).map(move |dy| spawn.add(dx, dy, dz))
    })
    .filter(|&cell| can_stand(w, cell))
    .min_by_key(|&cell| {
      let away = cell.chunk() != home;
      (away, cell.distance_sq(spawn), cell.x, cell.y, cell.z)
    })
}

/// Whether a standing player fits in `cell`, on solid ground and with his
/// feet and his head out of water and lava.
fn can_stand(w: &World, cell: BlockPos) -> bool {
  let feet = block_feet(cell);
  let (width, height, _) = Pose::Standing.size();
  let body = Aabb::of_body(feet, width, height);
  let under = Vec3::new(feet.x, feet.y - FLOOR_PROBE, feet.z);
  let ground = Aabb::of_body(under, width, FLOOR_PROBE);
  w.fluid(cell).is_none()
    && w.fluid(cell.add(0, 1, 0)).is_none()
    && w.collisions(body).is_empty()
    && !w.collisions(ground).is_empty()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, RockKind, WoodType};
  use haiku_core::{DimensionHeights, CHUNK_WIDTH};
  use haiku_world::Chunk;

  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;
  use crate::chunk_budget::ChunkBudget;

  /// The world spawn of the fixture: the air over a floor at Y 63, in the
  /// north west column of chunk (0, 0).
  const SPAWN: BlockPos = BlockPos::new(0, 64, 0);

  /// A session of the fixture under `dir` whose chunk (0, 0) and its eight
  /// neighbours are stone up to Y 63, with `special` naming the cells of
  /// chunk (0, 0) that hold another block.
  fn on_flat_ground(
    dir: &std::path::Path,
    special: &dyn Fn(i32, i32, i32) -> Option<BlockKind>,
  ) -> Session {
    let c = Content::get();
    let mut session = open(dir);
    assert_eq!(session.world.spawn, SPAWN, "the spawn of the fixture");
    let rock = BlockKind::Rock(RockKind::Stone);
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(dx, dz);
        let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
        for lz in 0..16_u8 {
          for lx in 0..16_u8 {
            for y in 56..72 {
              let own = if (dx, dz) == (0, 0) {
                special(i32::from(lx), y, i32::from(lz))
              } else {
                None
              };
              let kind = match own {
                Some(kind) => kind,
                None if y < 64 => rock,
                None => BlockKind::Air,
              };
              let state = c.blocks.default_state(kind);
              chunk.set_raw(lx, y, lz, state, c);
            }
          }
        }
        session.world.insert_chunk(chunk);
      }
    }
    session
  }

  /// Settles the player of a flat world with `special` cells and returns
  /// the feet he ends with.
  fn settled(
    tag: &str,
    special: &dyn Fn(i32, i32, i32) -> Option<BlockKind>,
  ) -> Vec3 {
    let dir = scratch(tag);
    let mut session = on_flat_ground(&dir, special);
    session.settle_new_player(SPAWN.chunk());
    let feet = session.player.body.pos;
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    feet
  }

  #[test]
  fn r572_a_new_player_stays_on_a_spawn_that_is_free() {
    let feet = settled("join_free", &|_, _, _| None);
    assert_eq!(feet, block_feet(SPAWN));
  }

  #[test]
  fn r572_a_new_player_does_not_start_inside_a_tree() {
    // A trunk of five logs on the spawn column.
    let log = BlockKind::Log(WoodType::Oak);
    let feet = settled("join_trunk", &|x, y, z| {
      let trunk = (x, z) == (0, 0) && (64..69).contains(&y);
      trunk.then_some(log)
    });
    // The free columns beside it are (0, 1) and (1, 0): the lower x.
    assert_eq!(feet, block_feet(BlockPos::new(0, 64, 1)));
  }

  #[test]
  fn r572_a_new_player_does_not_start_in_a_lava_lake() {
    // Lava fills the floor of the columns up to 3 blocks from the spawn.
    // It is one block deep, over stone, so its bed would hold a player.
    let feet = settled("join_lava", &|x, y, z| {
      let pit = x < 4 && z < 4 && y == 63;
      pit.then_some(BlockKind::Lava)
    });
    assert_eq!(feet, block_feet(BlockPos::new(0, 64, 4)));
  }

  #[test]
  fn r572_a_spawn_chunk_with_no_ground_sends_the_player_next_door() {
    // Lava covers the whole spawn chunk. The nearest columns beyond it are
    // (-1, 0) and (0, -1).
    let feet = settled("join_next_door", &|_, y, _| {
      (y == 63).then_some(BlockKind::Lava)
    });
    assert_eq!(feet, block_feet(BlockPos::new(-1, 64, 0)));
  }

  #[test]
  fn r572_only_a_player_on_the_spawn_of_its_own_chunk_is_moved() {
    let dir = scratch("join_others");
    let log = BlockKind::Log(WoodType::Oak);
    let mut session = on_flat_ground(&dir, &|x, y, z| {
      let trunk = (x, z) == (0, 0) && (64..69).contains(&y);
      trunk.then_some(log)
    });
    // Another chunk is decorated.
    session.settle_new_player(ChunkPos::new(1, 0));
    assert_eq!(session.player.body.pos, block_feet(SPAWN));
    // The player has walked off, into a wall of his own choice.
    let elsewhere = block_feet(BlockPos::new(8, 60, 8));
    stand(&mut session, elsewhere);
    session.settle_new_player(SPAWN.chunk());
    assert_eq!(session.player.body.pos, elsewhere);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r572_the_decoration_of_the_spawn_chunk_settles_the_player() {
    // Real terrain around the spawn that the generator picks, with a block
    // in the spawn cell that stands for the trunk a tree may put there.
    let dir = scratch("join_decorated");
    let mut session = open(&dir);
    let spawn = session.generator.find_spawn();
    session.world.spawn = spawn;
    stand(&mut session, block_feet(spawn));
    let home = spawn.chunk();
    let c = Content::get();
    let log = c.blocks.default_state(BlockKind::Log(WoodType::Oak));
    for dz in -1..=1 {
      for dx in -1..=1 {
        let pos = ChunkPos::new(home.x + dx, home.z + dz);
        let mut chunk = session.generator.generate_terrain(pos);
        if pos == home {
          let lx = spawn.x.rem_euclid(CHUNK_WIDTH) as u8;
          let lz = spawn.z.rem_euclid(CHUNK_WIDTH) as u8;
          chunk.set_raw(lx, spawn.y, lz, log, c);
        }
        session.world.insert_chunk(chunk);
      }
    }
    assert!(!can_stand(&session.world, spawn), "the spawn is blocked");
    session.decorate_ready(home, &mut ChunkBudget::unlimited());
    let cell = BlockPos::containing(session.player.body.pos);
    assert!(can_stand(&session.world, cell), "the player is at {cell:?}");
    assert_eq!(session.player.body.pos, block_feet(cell));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
