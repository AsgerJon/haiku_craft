//! Proofs that land written before R629 gets the rooms of today: the old
//! floors and steps are put into a world that the writer has written, and
//! `HallMend` has to give back every cell of it (R629). The same for the
//! piers and corbels that were taken out for the gates (R698).
//!
//! The old plan itself is not kept. Where one stood in it is told by
//! `old_floors.rs`, and what lay round it follows: masonry under the feet
//! or a stair, and the free height over them.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::BlockPos;
use haiku_world::{SetBlockFlags, World};

use crate::hall_mend::HallMend;
use crate::old_floors::{OldFloors, OldFoot};
use crate::plan_part::PlanPart;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The free height over the feet in a corner room.
const ROOM_CLEAR: i32 = 7;

/// The cells over the old ground that are freed in the deep hall and in the
/// sanctuary: as high as the apron and the forecourt are now.
const LOW_CLEAR: i32 = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Writes the default block of `kind` in the cell `at`.
fn set(world: &mut World, at: BlockPos, kind: BlockKind) {
  let state = world.content().blocks.default_state(kind);
  world
    .set_block(at, state, SetBlockFlags::RAW)
    .expect("the world is loaded");
}

/// Every block of the world in the box of `plan`.
fn read(world: &World, plan: &StrongholdPlan) -> Vec<BlockStateId> {
  plan
    .bounds()
    .cells()
    .map(|p| world.block(p).expect("the world is loaded"))
    .collect()
}

/// Lays the old floor `floor` in the world in place of the new one: the
/// stair or the masonry under each of its cells, `clear` free cells from
/// there up, and masonry over them as far as `top`.
///
/// Only cells that the plan has free or of masonry are touched, so the
/// things of the stronghold stand where they stood.
fn lay_old(
  world: &mut World,
  plan: &StrongholdPlan,
  floor: &[OldFoot],
  clear: i32,
  top: i32,
) {
  for &(feet, step) in floor {
    let mut put = |y: i32, kind: BlockKind| {
      let at = BlockPos::new(feet.x, y, feet.z);
      let ours = plan
        .role_at(at)
        .is_some_and(|r| r == StrongholdRole::Air || r.is_unbreakable());
      if ours {
        set(world, at, kind);
      }
    };
    put(
      feet.y - 1,
      match step {
        Some(_) => BlockKind::WardedStoneBrickStairs,
        None => BlockKind::WardedStoneBricks,
      },
    );
    for y in feet.y..feet.y + clear {
      put(y, BlockKind::Air);
    }
    for y in feet.y + clear..=top {
      put(y, BlockKind::WardedStoneBricks);
    }
  }
}

/// Lays the old floor in every corner room and reward room of `plan`, and
/// returns the number of rooms.
fn lay_old_rooms(world: &mut World, plan: &StrongholdPlan) -> usize {
  let old = OldFloors::round(plan.site().axis);
  let mut laid = 0;
  for hall in plan.boxes_of(PlanPart::Staging) {
    let corners = plan.boxes_of(PlanPart::CornerStair);
    let rooms = corners
      .chain(plan.boxes_of(PlanPart::Reward))
      .filter(|b| b.level == hall.level);
    for (n, room) in rooms.enumerate() {
      let floor = old.room(hall.feet, n);
      lay_old(world, plan, &floor, ROOM_CLEAR, room.area.hi[1]);
      laid += 1;
    }
  }
  laid
}

/// Lays the old ground round the dais of `plan`.
fn lay_old_hall(world: &mut World, plan: &StrongholdPlan) {
  let site = plan.site();
  let floor = OldFloors::round(site.axis).hall(site.deep_floor());
  lay_old(world, plan, &floor, LOW_CLEAR, i32::MIN);
}

/// Mends every part of `plan` that is old in `world`, and returns how many
/// were.
fn mend_all(world: &mut World, plan: &StrongholdPlan) -> usize {
  let mut mended = 0;
  for hall in HallMend::of(plan) {
    assert!(hall.is_loaded(world), "the whole plan is loaded");
    if !hall.is_old(plan, world) {
      continue;
    }
    for (at, state) in hall.changes(plan, world) {
      world
        .set_block(at, state, SetBlockFlags::RAW)
        .expect("the world is loaded");
    }
    assert!(!hall.is_old(plan, world), "a part is mended once");
    mended += 1;
  }
  mended
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::RockKind;
  use haiku_core::ChunkPos;

  use super::*;
  use crate::builder_gate::crown_cells;
  use crate::plan_builder::PlanBuilder;
  use crate::point_kind::PointKind;
  use crate::stronghold_proof::world_of;
  use crate::stronghold_site::StrongholdSite;

  /// A stronghold of three levels, or its sanctuary with `nether`.
  fn plan(nether: bool) -> StrongholdPlan {
    let site = StrongholdSite::new(7, 0, (0, 0), 20);
    if nether {
      StrongholdPlan::sanctuary(&site)
    } else {
      StrongholdPlan::stronghold(&site)
    }
  }

  #[test]
  fn r629_new_land_has_no_old_part() {
    for nether in [false, true] {
      let plan = plan(nether);
      let mut world = world_of(&plan);
      let parts = HallMend::of(&plan).len();
      let levels = usize::from(plan.site().levels);
      assert_eq!(parts, if nether { 1 } else { 4 * levels + 2 });
      assert_eq!(mend_all(&mut world, &plan), 0, "nether {nether}");
    }
  }

  #[test]
  fn r629_old_land_gets_the_plan_of_today_cell_for_cell() {
    let plan = plan(false);
    let mut world = world_of(&plan);
    let new = read(&world, &plan);
    let laid = lay_old_rooms(&mut world, &plan);
    lay_old_hall(&mut world, &plan);
    // The Well stair: on the west side of the second turn the steps lay one
    // cell nearer the corner.
    let f = plan.site().first_floor();
    for x in -9..=-6 {
      for k in 1..=3 {
        let at = BlockPos::new(x, f - 3 - k, -2 - k);
        set(&mut world, at, BlockKind::WardedStoneBrickStairs);
      }
    }
    assert!(read(&world, &plan) != new, "the land is old");
    // A block of the player in an old room stays, and it alone.
    let reward = plan.boxes_of(PlanPart::Reward).next().expect("a room");
    let own = BlockKind::Rock(RockKind::Cobblestone);
    let kept = BlockPos::new(20, reward.feet + 2, 20);
    set(&mut world, kept, own);
    assert_eq!(mend_all(&mut world, &plan), laid + 2);
    let differ: Vec<BlockPos> = plan
      .bounds()
      .cells()
      .zip(new.iter().zip(read(&world, &plan)))
      .filter(|(_, (a, b))| **a != *b)
      .map(|(p, _)| p)
      .collect();
    assert_eq!(differ, vec![kept]);
    let state = world.content().blocks.default_state(own);
    assert_eq!(world.block(kept), Some(state));
  }

  #[test]
  fn r698_old_rooms_lose_their_corbels_and_the_piers_before_the_gates() {
    let plan = plan(false);
    let mut world = world_of(&plan);
    let new = read(&world, &plan);
    // The land as it was before: masonry in every cell that the last pass
    // of the plan has changed.
    let mut before = PlanBuilder::stronghold(plan.site());
    before.paint();
    let changed: Vec<BlockPos> = plan
      .bounds()
      .cells()
      .filter(|p| before.grid.get(*p) != plan.role_at(*p))
      .collect();
    for &at in &changed {
      set(&mut world, at, BlockKind::WardedStoneBricks);
    }
    // And two things of the player: a torch on a pier and a chest beside
    // one. They stay where they are, and no room waits for the chest.
    let hall = plan.boxes_of(PlanPart::Staging).next().expect("a hall");
    let own = [
      (BlockPos::new(18, hall.feet - 7, -12), BlockKind::WallTorch),
      (BlockPos::new(-12, hall.feet - 6, -18), BlockKind::Chest),
    ];
    let parts = HallMend::of(&plan);
    for (at, kind) in own {
      set(&mut world, at, kind);
      assert!(parts.iter().any(|h| h.holds(at)), "{at:?} is in a room");
      assert!(!parts.iter().any(|h| h.walls_in(&plan, at)), "{at:?}");
    }
    let rooms = plan.boxes_of(PlanPart::Staging).count() * 4;
    assert_eq!(mend_all(&mut world, &plan), rooms, "every room was old");
    // What is left is over the gates on the side of the arenas, which are
    // no part of a mend: the session takes it by `crown_cells`.
    let crowns = crown_cells(&plan);
    let left: Vec<BlockPos> = plan
      .bounds()
      .cells()
      .zip(new.iter().zip(read(&world, &plan)))
      .filter(|(_, (a, b))| **a != *b)
      .map(|(p, _)| p)
      .filter(|p| own.iter().all(|(at, _)| at != p))
      .collect();
    // Six corbels a level, 3 cells high.
    assert_eq!(left.len(), rooms / 4 * 6 * 3);
    assert!(left.iter().all(|p| crowns.contains(p)), "{left:?}");
    for (at, kind) in own {
      let state = world.content().blocks.default_state(kind);
      assert_eq!(world.block(at), Some(state), "{at:?}");
    }
  }

  #[test]
  fn r629_a_chunk_of_the_old_plan_among_new_ones_is_found() {
    // A stronghold of which a player has seen a part: one chunk of the
    // hall was written before R629 and the others after. With the axis at
    // x 8 it holds the place of the west flight, where the floor of the
    // hall lay, and no old step.
    let site = StrongholdSite::new(7, 0, (8, 0), 20);
    let plan = StrongholdPlan::stronghold(&site);
    let mut world = world_of(&plan);
    let new = read(&world, &plan);
    let mut old = OldFloors::round(site.axis).hall(site.deep_floor());
    old.retain(|(at, _)| at.chunk() == ChunkPos::new(-1, -1));
    assert_eq!(old.len(), 3 * 11, "3 cells from the flight to the edge");
    assert!(old.iter().all(|(_, step)| step.is_none()));
    lay_old(&mut world, &plan, &old, LOW_CLEAR, i32::MIN);
    assert_eq!(mend_all(&mut world, &plan), 1);
    assert!(read(&world, &plan) == new, "every cell is as in new land");
  }

  #[test]
  fn r629_an_old_sanctuary_gets_its_forecourt_and_its_apron() {
    let plan = plan(true);
    let mut world = world_of(&plan);
    let new = read(&world, &plan);
    let old = OldFloors::round(plan.site().sanctuary_axis());
    lay_old(&mut world, &plan, &old.sanctuary(), LOW_CLEAR, i32::MIN);
    assert!(read(&world, &plan) != new, "the land is old");
    assert_eq!(mend_all(&mut world, &plan), 1);
    assert!(read(&world, &plan) == new, "every cell is as in new land");
  }

  #[test]
  fn r629_a_hole_in_new_masonry_stays_a_hole() {
    // A player in creative mode breaks what nobody else can.
    let plan = plan(false);
    let mut world = world_of(&plan);
    let d = plan.site().deep_floor();
    let hole: Vec<BlockPos> = (0..3)
      .flat_map(|k| (0..3).map(move |j| (k, j)))
      .map(|(k, j)| BlockPos::new(6 + k, d + j, -6))
      .collect();
    for &at in &hole {
      set(&mut world, at, BlockKind::Air);
    }
    assert_eq!(mend_all(&mut world, &plan), 0);
    for at in hole {
      assert_eq!(world.block(at), Some(BlockStateId::AIR), "{at:?}");
    }
  }

  #[test]
  fn r629_only_what_stands_in_new_masonry_is_walled_in() {
    let holds_things = |kind: PointKind| {
      matches!(
        kind,
        PointKind::ProvisionChest
          | PointKind::Vault
          | PointKind::Lore
          | PointKind::Spawner
      )
    };
    for nether in [false, true] {
      let plan = plan(nether);
      let parts = HallMend::of(&plan);
      let shut =
        |p: BlockPos| parts.iter().any(|h| h.walls_in(&plan, p));
      // The things of the stronghold itself stand where they stood, so
      // none of them is ever a reason to wait.
      let things = plan.points().iter().filter(|p| holds_things(p.kind));
      let mut seen = 0;
      for thing in things {
        assert!(!shut(thing.pos), "{thing:?}");
        seen += 1;
      }
      assert!(seen > 0, "nether {nether}: no chest in the plan");
    }
    // On the old floor of the hall the apron rises, and beyond it the
    // floor is free as before. A cell of an arena is in no part.
    let plan = plan(false);
    let d = plan.site().deep_floor();
    let parts = HallMend::of(&plan);
    let shut = |p: BlockPos| parts.iter().any(|h| h.walls_in(&plan, p));
    assert!(shut(BlockPos::new(8, d, 6)), "where the apron lies now");
    assert!(!shut(BlockPos::new(13, d, 0)), "on the floor of the hall");
    let arena = plan.boxes_of(PlanPart::FirstRank).next().expect("arena");
    let [x, _, z] = arena.area.lo;
    let floor = BlockPos::new(x + 3, arena.feet - 1, z + 3);
    assert!(!shut(floor), "the floor of an arena");
  }

  #[test]
  fn r629_what_the_stronghold_changes_by_itself_is_left_alone() {
    // A closed gate, an open ward and a sunken shrine follow the record
    // and not the plan. All of them lie in or beside the mended parts. A
    // gate is of grates in land of before, and of tally gates since R695.
    let gates = [BlockKind::WardedGrate, BlockKind::TallyGate];
    let plan = plan(false);
    let mut world = world_of(&plan);
    lay_old_rooms(&mut world, &plan);
    lay_old_hall(&mut world, &plan);
    let mut own = Vec::new();
    for b in plan.boxes_of(PlanPart::Gate) {
      let cells = b.area.cells().enumerate();
      own.extend(cells.map(|(n, p)| (p, gates[n % 2])));
    }
    for part in [PlanPart::Ward, PlanPart::Shrine] {
      for b in plan.boxes_of(part) {
        own.extend(b.area.cells().map(|p| (p, BlockKind::Air)));
      }
    }
    for (at, kind) in &own {
      set(&mut world, *at, *kind);
    }
    let rooms = plan.boxes_of(PlanPart::Staging).count() * 4;
    assert_eq!(mend_all(&mut world, &plan), rooms + 1);
    let blocks = &world.content().blocks;
    for (at, kind) in &own {
      let now = world.block(*at).expect("the world is loaded");
      assert_eq!(blocks.kind_of(now), *kind, "{at:?}");
    }
  }
}
