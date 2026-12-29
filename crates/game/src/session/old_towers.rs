//! The towers of the strongholds in land that was saved before R627: they
//! were 24 blocks high, and are raised to the top of the world.
//!
//! WHEN. Each chunk is looked at once, when it comes from the save. Its own
//! cells say whether a part of an old tower stands in it, and what of that
//! changes (`haiku_gen`, `old_tower.rs`), so no save holds a mark for it.
//! The chunk then waits on a list until its neighbours are in the world. The
//! light that the crown takes away and that the lamps give goes over the
//! borders, and a neighbour that came from the save later would bring its
//! old light along. One chunk is raised in a tick.
//!
//! WHAT IT COSTS. Once in the life of a world, a tick for each of the nine
//! to sixteen chunks of a tower, with some 14,000 blocks in the dearest one
//! (APPROX, not measured). A chunk of a tower that was raised costs a look
//! at some hundred cells each time it is loaded.
//!
//! WHO STANDS THERE. A chunk waits while the player is where the tower gets
//! a wall, or on what goes. The rest of the tower goes up round him, and
//! this part as soon as he has stepped aside. A creature is not asked: it
//! does not suffocate, and one who digs it out has it back.
//!
//! WHAT IS SAVED. A written block marks its chunk as changed, so the chunk
//! is written when it leaves (`unload_chunk`; R618), and the next look finds
//! the tall tower in it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::BlockStateId;
use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_gen::CellBox;
use haiku_world::SetBlockFlags;

use super::{Session, NEIGHBOUR_RADIUS};
use crate::land_order::square;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Puts the chunk at `pos`, which has just come from the save, on the list
  /// of those that are to be raised, when a part of an old tower stands in
  /// it (R627).
  ///
  /// The site and its plan are at hand: the worker that decoded the chunk
  /// has seen to that (`ready_plans`; R611).
  ///
  /// # Panics
  ///
  /// When the chunk is not loaded.
  pub(super) fn note_old_tower(&mut self, pos: ChunkPos) {
    if self.dimension != DimensionId::Overworld {
      return;
    }
    let chunk = self.world.chunk(pos).expect("the chunk has just come");
    if self.generator.has_old_tower(chunk) {
      self.work.old_towers.push(pos);
    }
  }

  /// Tick step, before the player moves: raises the tower in the first chunk
  /// of the list that is `Full`, has its eight neighbours in the world and
  /// does not have the player in the way (R627). A chunk that has left is
  /// struck off: it is looked at again when it comes back.
  pub(super) fn raise_old_towers(&mut self) {
    let mut waiting = std::mem::take(&mut self.work.old_towers);
    waiting.retain(|pos| self.is_loaded(*pos));
    let next = waiting.iter().position(|pos| {
      self.is_full(*pos)
        && square(*pos, NEIGHBOUR_RADIUS)
          .all(|beside| self.world.chunk(beside).is_some())
        && !self.stands_in_the_way(*pos)
    });
    if let Some(next) = next {
      self.raise_tower(waiting.remove(next));
    }
    self.work.old_towers = waiting;
  }

  /// Whether raising the tower in the loaded chunk at `pos` changes a cell
  /// that the body of the player is in, or one that he stands on.
  fn stands_in_the_way(&self, pos: ChunkPos) -> bool {
    let body = self.player.body.aabb();
    let lo = BlockPos::containing(body.min);
    let hi = BlockPos::containing(body.max);
    let area = CellBox::new([lo.x, lo.y - 1, lo.z], [hi.x, hi.y, hi.z]);
    let chunk = self.world.chunk(pos).expect("the chunk is loaded");
    !self.generator.raised_tower(chunk, Some(&area)).is_empty()
  }

  /// Writes the part of the tall tower that lies in the loaded chunk at
  /// `pos` over that of the old one.
  ///
  /// The blocks are written with their light and without the work of their
  /// neighbours, as the decoration does. Only where a brick goes and nothing
  /// comes do the neighbours hear of it, so that a torch on it drops.
  fn raise_tower(&mut self, pos: ChunkPos) {
    let chunk = self.world.chunk(pos).expect("the chunk is loaded");
    for (at, state) in self.generator.raised_tower(chunk, None) {
      let flags = if state == BlockStateId::AIR {
        SetBlockFlags::DEFAULT
      } else {
        SetBlockFlags::LIGHT
      };
      self
        .world
        .set_block(at, state, flags)
        .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::Vec3;
  use haiku_gen::{GatehouseTower, StrongholdRole, StrongholdSite};

  use super::*;
  use crate::session::stronghold_fixture::{
    go, is_kind, open, reopen, run, run_until, scratch, site_of, stand,
  };

  /// The cell `(u, h, v)` of the tower of `site`: east of the axis, over the
  /// plaza, and south of the axis.
  fn cell(site: &StrongholdSite, u: i32, h: i32, v: i32) -> BlockPos {
    BlockPos::new(site.axis.0 + u, site.g + h, site.axis.1 + v)
  }

  /// The place of feet in the middle of the cell `p`.
  fn feet(p: BlockPos) -> Vec3 {
    p.center() - Vec3::new(0.0, 0.5, 0.0)
  }

  /// Writes `state` at `p`, without light or neighbours.
  fn put(session: &mut Session, p: BlockPos, state: BlockStateId) {
    session
      .world
      .set_block(p, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// Makes the loaded tower of `site` one of the first builds: a wall of 21
  /// by 21 bricks, 24 high, with a doorway, the grates round the mouth of
  /// the Well, and nothing over it. The later ones, cell by cell, are tried
  /// in `old_tower.rs`.
  fn lower(session: &mut Session, site: &StrongholdSite) {
    let kind = BlockKind::Rock(RockKind::StoneBricks);
    let brick = Content::get().blocks.default_state(kind);
    let whole = GatehouseTower::of(site).bounds();
    for p in whole.cells() {
      let (u, v) = (p.x - site.axis.0, p.z - site.axis.1);
      let (ring, h) = (u.abs().max(v.abs()), p.y - site.g);
      let door = v == 10 && u.abs() <= 1 && h < 4;
      if ring == 5 && h < 2 {
        continue;
      }
      let wall = ring == 10 && h < 24 && !door;
      put(session, p, if wall { brick } else { BlockStateId::AIR });
    }
  }

  /// Whether the block is one of the bricks of the tower.
  fn is_brick(session: &Session, p: BlockPos) -> bool {
    [
      RockKind::StoneBricks,
      RockKind::MossyStoneBricks,
      RockKind::CrackedStoneBricks,
    ]
    .iter()
    .any(|&rock| is_kind(session, p, BlockKind::Rock(rock)))
  }

  #[test]
  fn r627_a_saved_tower_is_raised_once_when_its_chunks_load() {
    let dir = scratch("old_tower");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let whole = plan.tower().expect("a stronghold has its tower").bounds();
    // On the floor behind the doorway, where nothing changes.
    let at = feet(cell(&site, 0, 0, 8));
    go(&mut session, at);
    let new: Vec<_> =
      whole.cells().map(|p| (p, session.world.block(p))).collect();
    lower(&mut session, &site);
    // What the player has set on the old crown, and a hole in its wall.
    let rock = BlockKind::Rock(RockKind::Cobblestone);
    let cobble = Content::get().blocks.default_state(rock);
    let (his, hole) = (cell(&site, 10, 25, 6), cell(&site, -10, 10, 6));
    put(&mut session, his, cobble);
    put(&mut session, hole, BlockStateId::AIR);
    session.close().expect("closes");
    let mut session = reopen(&dir);
    go(&mut session, at);
    run_until(&mut session, "the tall tower", Some(at), |s| {
      s.work.old_towers.is_empty()
    });
    for (p, state) in new {
      let here = session.world.block(p);
      if p == his {
        assert_eq!(here, Some(cobble), "his block stays");
      } else if p == hole {
        assert_eq!(here, Some(BlockStateId::AIR), "his hole stays");
      } else if here != state {
        // A brick of the old wall keeps its wear.
        let brick = plan.role_at(p) == Some(StrongholdRole::Brick);
        assert!(brick && is_brick(&session, p), "{here:?} at {p:?}");
      }
    }
    // The save has the tall tower now, and a hole in it is only a hole.
    let later = cell(&site, 11, 40, 2);
    assert!(is_brick(&session, later), "a wall of the tall tower");
    put(&mut session, later, BlockStateId::AIR);
    session.close().expect("closes");
    let mut session = reopen(&dir);
    go(&mut session, at);
    assert!(session.work.old_towers.is_empty(), "nothing is to be raised");
    assert_eq!(session.world.block(later), Some(BlockStateId::AIR));
    assert_eq!(session.world.block(his), Some(cobble));
    session.close().expect("closes");
  }

  #[test]
  fn r627_the_tower_waits_for_one_who_stands_where_its_wall_comes() {
    let dir = scratch("old_tower_wait");
    let mut session = open(&dir);
    let (site, _) = site_of(&session);
    let place = cell(&site, 9, 0, 13);
    go(&mut session, feet(cell(&site, 0, 0, 8)));
    lower(&mut session, &site);
    session.close().expect("closes");
    let mut session = reopen(&dir);
    go(&mut session, feet(place));
    // Every other chunk is raised in time, one in a tick, and his is not.
    let at = Some(feet(place));
    run_until(&mut session, "the rest of the tower", at, |s| {
      s.work.old_towers.len() <= 1
    });
    run(&mut session, 5);
    assert_eq!(session.work.old_towers, vec![place.chunk()]);
    assert!(is_kind(&session, place, BlockKind::Air), "he stands there");
    stand(&mut session, feet(cell(&site, 0, 0, 24)));
    run(&mut session, 2);
    assert!(session.work.old_towers.is_empty());
    assert!(is_brick(&session, place), "the foot of the tower");
    session.close().expect("closes");
  }
}
