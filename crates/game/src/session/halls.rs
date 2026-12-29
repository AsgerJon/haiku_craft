//! The rooms of a stronghold in land that was written before R629, whose
//! stairs ended at a wall: each is brought to the plan of today, once
//! (R629). So are the rooms before the gates of the arenas, where land of
//! before R698 has piers and corbels that hide the gates.
//!
//! What a part is, how it shows by its own cells whether it is done, and
//! which of its cells change is told in `haiku_gen::HallMend`. Here is
//! when: a part changes in one tick, whole, when all of its chunks are
//! there. So half of it is never seen, and the way is never shut. One part
//! is looked at in a tick, so that no tick has the work of them all.
//!
//! A part waits while the player is in it, for the floor goes from under
//! his feet and steps rise where there were none. Only the sanctuary does
//! not wait for him to go, since he comes into it by the portal that
//! stands inside, and its floor stays where it is. No part changes while a
//! body, his or that of a creature or a thing, is where masonry will
//! stand, so nothing is ever walled in. A creature that loses its floor
//! falls 3 blocks at most, which hurts nobody. The defenders of a fight
//! are held to their arena, of which no cell changes.
//!
//! Nothing of the player's is lost by it either. A part waits as long as a
//! chest or another block with contents or a text stands where masonry
//! would close round it, since nobody could break his way back to it. And
//! it waits as long as he would wake after a death on ground that goes, for
//! a bed without a place to stand beside it is no respawn point any more.
//! He takes the chest away or sleeps elsewhere, and the part changes.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;

use haiku_content::BlockStateId;
use haiku_core::{Aabb, BlockPos};
use haiku_gen::{HallMend, StrongholdPlan};
use haiku_world::SetBlockFlags;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks until the next part is looked at after one that has to wait,
/// or when none has all its chunks (APPROX: one second).
const REST: u64 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step: looks at one part of the stronghold or sanctuary near the
  /// player. It is forgotten when it is as `plan` has it, mended when it was
  /// written with the old plan, and looked at again later when it has to
  /// wait (R629).
  pub(super) fn mend_halls(&mut self, plan: &StrongholdPlan) {
    let now = self.world.game_time;
    let mut halls = self.sync.take_halls(now);
    if halls.is_empty() {
      return;
    }
    let mut rest = REST;
    if let Some(i) = halls.iter().position(|h| h.is_loaded(&self.world)) {
      let hall = halls.remove(i);
      let old = hall.is_old(plan, &self.world);
      if old && !self.mend_hall(&hall, plan) {
        // The others come first the next time.
        halls.push(hall);
      } else {
        rest = 1;
      }
    }
    self.sync.keep_halls(halls, now + rest);
  }

  /// Brings the loaded part `hall` to `plan`, unless somebody or something
  /// is in the way (see the module doc). Returns whether it did.
  ///
  /// The blocks are written with their light and without the work of their
  /// neighbours, as the decoration does, so that a torch or a carpet that
  /// the player has set stays where it is.
  ///
  /// # Panics
  ///
  /// When the world refuses a write in a loaded chunk, which it does not.
  fn mend_hall(&mut self, hall: &HallMend, plan: &StrongholdPlan) -> bool {
    let body = &self.player.body;
    if !plan.is_sanctuary() && hall.holds(BlockPos::containing(body.pos)) {
      return false;
    }
    let stores = self.block_entities.positions();
    if stores.iter().any(|at| hall.walls_in(plan, *at)) {
      return false;
    }
    let changes = hall.changes(plan, &self.world);
    if self.takes_waking_place(&changes) {
      return false;
    }
    let solid: HashSet<BlockPos> = changes
      .iter()
      .filter(|(_, state)| *state != BlockStateId::AIR)
      .map(|(at, _)| *at)
      .collect();
    let things = self.entities.occupant_boxes();
    let mut bodies = things.iter().map(|(b, _)| *b).chain([body.aabb()]);
    if bodies.any(|b| reaches(&b, &solid)) {
      return false;
    }
    for (at, state) in changes {
      self
        .world
        .set_block(at, state, SetBlockFlags::LIGHT)
        .unwrap_or_else(|e| panic!("a loaded cell {at:?} refused: {e:?}"));
    }
    true
  }

  /// Whether `changes` take the cell in which the player would wake now,
  /// beside his bed or his anchor: the floor from under it, or the room for
  /// his body. A point that cannot wake him, or one that lies in another
  /// dimension or in land that is not there, is none of theirs.
  fn takes_waking_place(
    &self,
    changes: &[(BlockPos, BlockStateId)],
  ) -> bool {
    let here = self.player.respawn.is_some_and(|point| {
      point.dimension == self.dimension
        && self.world.block(point.pos).is_some()
    });
    if !here {
      return false;
    }
    let Some(feet) = self.player.respawn_spot(&self.world) else {
      return false;
    };
    let cell = BlockPos::containing(feet);
    let (floor, head) = (cell.add(0, -1, 0), cell.add(0, 1, 0));
    changes.iter().any(|(at, state)| {
      if *state == BlockStateId::AIR {
        *at == floor
      } else {
        *at == cell || *at == head
      }
    })
  }
}

/// Whether the box `b` shares volume with one of `cells`.
fn reaches(b: &Aabb, cells: &HashSet<BlockPos>) -> bool {
  let span = |lo: f64, hi: f64| lo.floor() as i32..hi.ceil() as i32;
  span(b.min.x, b.max.x).any(|x| {
    span(b.min.y, b.max.y).any(|y| {
      span(b.min.z, b.max.z)
        .any(|z| cells.contains(&BlockPos::new(x, y, z)))
    })
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::sync::Arc;

  use haiku_content::{BlockKind, Content, DyeColor, RockKind};
  use haiku_core::Vec3;
  use haiku_gen::{CellBox, PlanPart, StrongholdSite};
  use haiku_items::{BlockEntity, Container};
  use haiku_player::RespawnPoint;

  use super::super::block_feet;
  use super::super::stronghold_fixture::{
    go, is_kind, middle, open, reopen, room, run, scratch, site_of,
  };
  use super::*;

  /// The ticks in which every part near the player is looked at, and once
  /// more after a rest: one a tick, and there are 22 of them at most.
  const LONG: u32 = 80;

  /// Every block of `area`.
  fn read(session: &Session, area: &CellBox) -> Vec<BlockStateId> {
    area
      .cells()
      .map(|p| session.world.block(p).expect("the room is loaded"))
      .collect()
  }

  /// Writes the default block of `kind` in the cell `at`, as an older
  /// version or a player has left it there.
  fn leave(session: &mut Session, at: BlockPos, kind: BlockKind) {
    let state = Content::get().blocks.default_state(kind);
    session
      .world
      .set_block(at, state, SetBlockFlags::RAW)
      .expect("the room is loaded");
  }

  /// A new world, its stronghold, and the player on the second landing of
  /// the Well stair, 8 cells under the plaza: he stands in no part that a
  /// test mends, and all of their chunks are there.
  fn on_the_stair(
    tag: &str,
  ) -> (Session, StrongholdSite, Arc<StrongholdPlan>) {
    let mut session = open(&scratch(tag));
    let (site, plan) = site_of(&session);
    let (ax, az) = site.axis;
    let landing = BlockPos::new(ax - 8, site.g - 8, az - 8);
    go(&mut session, block_feet(landing));
    (session, site, plan)
  }

  /// The part of `plan` that holds the cell `at`, with all its chunks there
  /// in `session`.
  fn part_with(
    session: &Session,
    plan: &StrongholdPlan,
    at: BlockPos,
  ) -> HallMend {
    let hall = HallMend::of(plan)
      .into_iter()
      .find(|h| h.holds(at))
      .expect("the cell lies in a part");
    assert!(hall.is_loaded(&session.world), "the whole part is there");
    hall
  }

  #[test]
  fn r629_an_old_room_is_mended_once_when_nobody_is_in_it() {
    let dir = scratch("old_room");
    let mut session = open(&dir);
    let (site, plan) = site_of(&session);
    let level = site.first_number();
    // The corner room front left, and the hall beside it.
    let corner = room(&plan, PlanPart::CornerStair, level);
    let hall = middle(&room(&plan, PlanPart::Staging, level));
    let f = corner.feet;
    let (ax, az) = site.axis;
    let at = |u: i32, y: i32, v: i32| BlockPos::new(ax + u, y, az + v);
    go(&mut session, hall);
    run(&mut session, LONG);
    let area = corner.area.expand(1);
    let new = read(&session, &area);
    // The room is new: a hole that a player in creative mode makes in it
    // is his and stays.
    let hole = at(-20, f - 1, 24);
    leave(&mut session, hole, BlockKind::Air);
    run(&mut session, LONG);
    assert_eq!(session.world.block(hole), Some(BlockStateId::AIR));
    // Now the room as the old plan had it at the head of the steps: the
    // floor reached 2 cells further and the top step lay in front of that.
    for u in -25..=-13 {
      let steps = BlockKind::WardedStoneBrickStairs;
      leave(&mut session, at(u, f - 1, 17), steps);
      leave(&mut session, at(u, f - 1, 18), BlockKind::WardedStoneBricks);
    }
    // And a block that the player has put on the landing.
    let own = BlockKind::Rock(RockKind::Cobblestone);
    let kept = at(-20, f - 1, 16);
    leave(&mut session, kept, own);
    session.close().expect("closes");

    let mut again = reopen(&dir);
    let old = at(-20, f - 1, 17);
    let stair = |s: &Session| {
      let state = s.world.block(old).expect("the room is loaded");
      s.world.content().blocks.kind_of(state)
        == BlockKind::WardedStoneBrickStairs
    };
    // The player stands in the room when it is loaded: it waits for him.
    go(&mut again, block_feet(at(-20, f, 22)));
    run(&mut again, LONG);
    assert!(stair(&again), "nothing changes under his feet");
    go(&mut again, hall);
    run(&mut again, LONG);
    assert!(!stair(&again), "the room is mended when he has left it");
    let state = Content::get().blocks.default_state(own);
    assert_eq!(again.world.block(kept), Some(state), "his block stays");
    let mended = read(&again, &area);
    let differ: Vec<BlockPos> = area
      .cells()
      .zip(new.iter().zip(&mended))
      .filter(|(_, (a, b))| a != b)
      .map(|(p, _)| p)
      .collect();
    assert_eq!(differ, vec![kept], "all else is as the plan has it");
    again.close().expect("closes");
  }

  #[test]
  fn r629_a_part_waits_for_a_chest_that_it_would_wall_in() {
    let (mut session, site, plan) = on_the_stair("old_chest");
    let d = site.deep_floor();
    let (ax, az) = site.axis;
    let at = |u: i32, y: i32, v: i32| BlockPos::new(ax + u, y, az + v);
    let chest = at(8, d, 6);
    let hall = part_with(&session, &plan, chest);
    // The hall as the old plan had it: a top step against the dais, and the
    // floor round the chest free, where the apron lies now.
    let step = BlockKind::WardedStoneBrickStairs;
    leave(&mut session, at(5, d + 2, 0), step);
    for y in d..=d + 2 {
      for (u, v) in (7..=9).flat_map(|u| (5..=7).map(move |v| (u, v))) {
        leave(&mut session, at(u, y, v), BlockKind::Air);
      }
    }
    leave(&mut session, chest, BlockKind::Chest);
    let goods = BlockEntity::Chest(Container::new(27));
    session.block_entities.insert(chest, goods);
    assert!(hall.is_old(&plan, &session.world));
    assert!(!session.mend_hall(&hall, &plan), "it waits for the chest");
    assert!(is_kind(&session, chest, BlockKind::Chest));
    let over = chest.add(0, 1, 0);
    assert_eq!(session.world.block(over), Some(BlockStateId::AIR));
    // He takes the chest away.
    session.block_entities.remove(chest).expect("the chest's entry");
    leave(&mut session, chest, BlockKind::Air);
    assert!(session.mend_hall(&hall, &plan), "nothing holds it back");
    assert!(!hall.is_old(&plan, &session.world));
    assert_ne!(session.world.block(chest), Some(BlockStateId::AIR));
  }

  #[test]
  fn r629_a_part_waits_while_he_would_wake_on_ground_that_goes() {
    let (mut session, site, plan) = on_the_stair("old_bed");
    let f = site.first_floor();
    let (ax, az) = site.axis;
    let at = |u: i32, y: i32, v: i32| BlockPos::new(ax + u, y, az + v);
    // Back left, on the old floor, 3 cells over the floor of today.
    let bed = at(-20, f - 3, -22);
    let hall = part_with(&session, &plan, bed);
    for (u, v) in (-21..=-19).flat_map(|u| (-23..=-21).map(move |v| (u, v)))
    {
      leave(&mut session, at(u, f - 4, v), BlockKind::WardedStoneBricks);
    }
    let kind = BlockKind::Bed(DyeColor::Red);
    leave(&mut session, bed, kind);
    session.player.respawn = Some(RespawnPoint::bed(bed, 0.0));
    let place = session.player.respawn_spot(&session.world);
    assert!(place.is_some(), "he can wake beside the bed");
    assert!(hall.is_old(&plan, &session.world));
    assert!(!session.mend_hall(&hall, &plan), "it waits for his bed");
    assert_eq!(session.player.respawn_spot(&session.world), place);
    // He sleeps in a bed on the landing, which lies where it lay.
    let other = at(-20, f - 3, -13);
    leave(&mut session, other, kind);
    session.player.respawn = Some(RespawnPoint::bed(other, 0.0));
    let place = session.player.respawn_spot(&session.world);
    assert!(place.is_some(), "he can wake on the landing");
    assert!(session.mend_hall(&hall, &plan), "that ground stays");
    assert_eq!(session.player.respawn_spot(&session.world), place);
    let floor = session.world.block(bed.add(0, -1, 0));
    assert_eq!(floor, Some(BlockStateId::AIR), "the old floor is gone");
    assert!(is_kind(&session, bed, kind), "the bed itself stays");
  }

  #[test]
  fn r629_a_body_is_in_the_way_only_where_it_shares_a_cell() {
    let cells = HashSet::from([BlockPos::new(3, 10, -4)]);
    let body = |x: f64, y: f64, z: f64| {
      Aabb::of_body(Vec3::new(x, y, z), 0.6, 1.8)
    };
    assert!(reaches(&body(3.5, 10.0, -3.5), &cells), "in it");
    assert!(reaches(&body(2.8, 9.0, -3.5), &cells), "with an arm in it");
    assert!(!reaches(&body(3.5, 11.0, -3.5), &cells), "on top of it");
    assert!(!reaches(&body(3.5, 8.2, -3.5), &cells), "right under it");
    assert!(!reaches(&body(2.5, 10.0, -3.5), &cells), "beside it");
  }
}
