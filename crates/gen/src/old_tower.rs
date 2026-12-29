//! OldTower: the tower of a stronghold as it was written before R627, a box
//! 24 cells high, and what raises it to the tall one in land that was saved
//! with it.
//!
//! WHEN. A chunk is raised once, and its own cells say whether it was: no
//! save has a mark for it. The tall tower has cells that no player can take
//! away or set: the lamps, the grates and the stairs. A chunk in which one
//! of them stands is raised, and one in which none stands is not. A chunk
//! that only an edge of the tower reaches into may have no such cell; then
//! any brick of the tower counts. So a hole that a player makes later stays
//! a hole. Only one who has carried off all of the tower that such an edge
//! holds finds it there again.
//!
//! Land that is older than the strongholds has none of this one, and gets
//! no tower: the masonry under the plaza has to be there.
//!
//! WHAT. A cell takes what the tall tower has there when it still holds what
//! the old one had: `role_before` says that for every cell. A hole in the
//! old wall stays, where the tall tower has a brick too. Air counts as air
//! when snow or grass has come into it. Whatever else stands there is a
//! player's, and the tower goes up round it. Two places are fairer to the
//! tower than to the hole, or its stair and its wall would have gaps: the
//! inside, and the crown row, whose merlons and braziers one may have taken
//! home. What is air there is always filled.
//!
//! Not every build wrote the old tower alike, and `role_before` knows the
//! last one. Before R541 its wall was plain, with no jogs, no pilasters and
//! no merlons, and before R544 one pilaster came down to the plaza, over
//! the first flight of the Well stair. So a brick goes too where only an
//! older build had one (`had_brick`), and the niches of the wall are open.
//!
//! The plan under the plaza is as it was, and so is all that hangs on it:
//! the wards, the gates, the chests and the signs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, BlockStateId, Content, RockKind, StateFlags,
};
use haiku_core::{BlockPos, CHUNK_WIDTH};
use haiku_world::Chunk;

use crate::cell_box::CellBox;
use crate::gatehouse_tower::{folded, GatehouseTower, WALL};
use crate::stronghold_blocks::StrongholdBlocks;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::TOP_RISE;
use crate::stronghold_writer::share_of;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ring of the grates round the mouth of the Well, which had a rail of
/// the same beside the platform.
const MOUTH: i32 = 5;

/// The rows of those grates over the plaza.
const RAIL_ROWS: i32 = 2;

/// The rows of the doorway.
const DOOR_ROWS: i32 = 4;

/// The cells from one jog of the wall to the next: there the wall stood one
/// cell farther in (R541).
const JOG_STEP: i32 = 4;

/// The rows by which the jog over the first flight of the Well stair began
/// higher (R544).
const JOG_LIFT: i32 = 2;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The old tower of one stronghold beside the tall one that takes its place
/// (R627).
pub(crate) struct OldTower<'a> {
  /// The plan of the stronghold, with the tall tower.
  plan: &'a StrongholdPlan,
  /// The tall tower.
  tower: GatehouseTower,
  /// The blocks of the roles.
  blocks: &'a StrongholdBlocks,
  /// The catalog that the chunks are written with.
  content: &'a Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl<'a> OldTower<'a> {
  /// The old tower of the stronghold of `plan`.
  ///
  /// # Panics
  ///
  /// When `plan` is a sanctuary, which has no tower.
  pub(crate) fn of(
    plan: &'a StrongholdPlan,
    blocks: &'a StrongholdBlocks,
    content: &'a Content,
  ) -> OldTower<'a> {
    let tower = *plan.tower().expect("a stronghold has its tower");
    OldTower {
      plan,
      tower,
      blocks,
      content,
    }
  }

  /// Whether a part of the old tower stands in `chunk` that is not raised
  /// yet. The head of this file says how the cells tell.
  pub(crate) fn stands_in(&self, chunk: &Chunk) -> bool {
    self.is_founded(chunk) && !self.is_raised(chunk)
  }

  /// The cells of `chunk`, or of the part of it in `within`, that change
  /// when its part of the old tower is raised, each with its new block.
  pub(crate) fn raised(
    &self,
    chunk: &Chunk,
    within: Option<&CellBox>,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let rows = (self.tower.g - 1, self.tower.bounds().hi[1]);
    let area = self.part(chunk, rows).and_then(|part| match within {
      Some(area) => part.clip(area),
      None => Some(part),
    });
    let Some(area) = area else {
      return Vec::new();
    };
    let mut changes = Vec::new();
    for p in area.cells() {
      let now = self.role_now(p);
      let here = state_in(chunk, p);
      if self.gives_way(p, now, here) {
        let state = self.state(now, p);
        if state != here {
          changes.push((p, state));
        }
      }
    }
    changes
  }

  /// Whether the stronghold was written into `chunk` at all: an unbreakable
  /// cell of its plan stands at the level of the plaza or right under it.
  fn is_founded(&self, chunk: &Chunk) -> bool {
    let g = self.tower.g;
    self.part(chunk, (g - 2, g)).is_some_and(|area| {
      area.cells().any(|p| {
        let role = self.role_now(p);
        role.is_unbreakable() && state_in(chunk, p) == self.state(role, p)
      })
    })
  }

  /// Whether the tall tower stands in `chunk`, or has no cell in it.
  fn is_raised(&self, chunk: &Chunk) -> bool {
    let whole = self.tower.bounds();
    let Some(area) = self.part(chunk, (whole.lo[1], whole.hi[1])) else {
      return true;
    };
    // Whether there is a cell that no player can touch, and whether one of
    // the others stands: `None` while there is none at all.
    let (mut firm, mut loose) = (false, None);
    for p in area.cells() {
      let now = self.role_now(p);
      if now == StrongholdRole::Air || self.role_before(p) == Some(now) {
        continue;
      }
      let stands = state_in(chunk, p) == self.state(now, p);
      if now.is_unbreakable() {
        if stands {
          return true;
        }
        firm = true;
      } else {
        loose = Some(stands || loose == Some(true));
      }
    }
    !firm && loose != Some(false)
  }

  /// Whether the cell `p`, which holds `here`, takes the role `now` that the
  /// tall tower has there.
  fn gives_way(
    &self,
    p: BlockPos,
    now: StrongholdRole,
    here: BlockStateId,
  ) -> bool {
    use StrongholdRole as R;
    let Some(before) = self.role_before(p) else {
      return false;
    };
    let info = self.content.blocks.info(here);
    let free = info.flags.contains(StateFlags::REPLACEABLE)
      && info.fluid.is_none();
    let kind = self.content.blocks.kind_of(here);
    let brick = is_brick(kind);
    if now == R::Brick && brick {
      return false;
    }
    let (u, h, v) = self.local(p);
    let open = folded(u, v).0 < WALL || h == TOP_RISE;
    let older = brick && had_brick(u, h, v);
    if before == now {
      return if now == R::Air { older } else { open && free };
    }
    let as_before = match before {
      R::Air => free || older,
      R::Brick => brick,
      R::Fire => kind == BlockKind::Brazier,
      R::Grate => kind == BlockKind::WardedGrate,
      _ => kind == BlockKind::Rock(RockKind::PolishedAndesite),
    };
    as_before || (open && free)
  }

  /// What the plan before R627 had in the cell `p`, a cell in the columns of
  /// the tower's box from the floor of the plaza up. `None` where the row
  /// under the tower is as it was.
  fn role_before(&self, p: BlockPos) -> Option<StrongholdRole> {
    use StrongholdRole as R;
    let (u, h, v) = self.local(p);
    let (a, b) = folded(u, v);
    let platform = (MOUTH + 1..WALL).contains(&u);
    if h < 0 {
      // The platform ended at the corner, and had no lamp.
      return if (u, v) == (8, 8) {
        Some(R::Paving)
      } else if platform && (0..=MOUTH).contains(&v) {
        Some(R::Air)
      } else {
        None
      };
    }
    let south = v == a;
    let rail = a == MOUTH || (platform && v == MOUTH);
    if rail && h < RAIL_ROWS {
      return Some(R::Grate);
    }
    if h >= TOP_RISE {
      // The open crown: braziers and merlons.
      let row = h == TOP_RISE && a == WALL;
      return Some(if row && (b == 0 || b == WALL) {
        R::Fire
      } else if row && b % 2 == 1 {
        R::Brick
      } else {
        R::Air
      });
    }
    if south && a == WALL && b <= 1 && h < DOOR_ROWS {
      return Some(R::Air);
    }
    let wall = a == wall_ring(u, h, v);
    Some(if wall { R::Brick } else { R::Air })
  }

  /// What the plan has in the cell `p` of the tower's columns now.
  fn role_now(&self, p: BlockPos) -> StrongholdRole {
    self
      .plan
      .role_at(p)
      .expect("the plan holds the columns of its tower")
  }

  /// The block of `role` in the cell `p`.
  fn state(&self, role: StrongholdRole, p: BlockPos) -> BlockStateId {
    let share = share_of(self.plan, role, p.y);
    self.blocks.state(role, p, self.plan.site().seed, share)
  }

  /// The cell `p` as the tower counts: east of the axis, over the plaza and
  /// south of the axis.
  fn local(&self, p: BlockPos) -> (i32, i32, i32) {
    let (x, z) = self.plan.site().axis;
    (p.x - x, p.y - self.tower.g, p.z - z)
  }

  /// The rows `lo` to `hi` of the tower's columns that lie in `chunk`.
  fn part(&self, chunk: &Chunk, (lo, hi): (i32, i32)) -> Option<CellBox> {
    let whole = self.tower.bounds();
    let (x, z) = (chunk.pos.min_block_x(), chunk.pos.min_block_z());
    let far = CHUNK_WIDTH - 1;
    CellBox::new(
      [whole.lo[0], lo, whole.lo[2]],
      [whole.hi[0], hi, whole.hi[2]],
    )
    .clip(&CellBox::new([x, lo, z], [x + far, hi, z + far]))
  }
}

/// The ring in which the wall of the old tower stood on the way from the
/// axis to the cell `(u, v)`, `h` rows over the plaza: `WALL`, and one cell
/// farther in at a jog.
fn wall_ring(u: i32, h: i32, v: i32) -> i32 {
  let (a, b) = folded(u, v);
  let left_out = v == a && (b == 0 || (u == -JOG_STEP && h < JOG_LIFT));
  let jog = b % JOG_STEP == 0 && b < a && !left_out;
  if jog {
    WALL - 1
  } else {
    WALL
  }
}

/// Whether an older build had a brick in the cell `(u, v)`, `h` rows over
/// the plaza, where the last one before R627 had none: in a jog, before
/// R541, and in the pilaster over the first flight of the Well stair, before
/// R544. The doorway is no such cell: a brick in it is a player's.
fn had_brick(u: i32, h: i32, v: i32) -> bool {
  let in_jog = folded(u, v).0 == WALL && wall_ring(u, h, v) < WALL;
  let on_flight = (u, v) == (-JOG_STEP, WALL - 1) && h < JOG_LIFT;
  (0..TOP_RISE).contains(&h) && (in_jog || on_flight)
}

/// Whether `kind` is one of the bricks of the tower, worn or whole.
fn is_brick(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Rock(
      RockKind::StoneBricks
        | RockKind::MossyStoneBricks
        | RockKind::CrackedStoneBricks
    )
  )
}

/// The block in the cell `p`, which lies in the columns of `chunk`.
fn state_in(chunk: &Chunk, p: BlockPos) -> BlockStateId {
  let local = |c: i32| {
    u8::try_from(c.rem_euclid(CHUNK_WIDTH)).expect("a chunk is 16 wide")
  };
  chunk.block(local(p.x), p.y, local(p.z))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::{ChunkPos, DimensionHeights};
  use haiku_world::{ChunkStatus, SetBlockFlags, World};

  use super::*;
  use crate::stronghold_proof::world_of;
  use crate::stronghold_site::StrongholdSite;

  /// The share of worn bricks that the old tower had at every height.
  const OLD_WEAR: u8 = 30;

  /// The plan of a stronghold with its axis at `axis` and its plaza at `g`.
  fn plan_at(axis: (i32, i32), g: i32) -> StrongholdPlan {
    StrongholdPlan::stronghold(&StrongholdSite::new(5, 0, axis, g))
  }

  /// Writes `state` at `p`, whose chunk is loaded.
  fn set(world: &mut World, p: BlockPos, state: BlockStateId) {
    world
      .set_block(p, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
  }

  /// The chunk at `pos`, which is loaded.
  fn chunk_of(world: &World, pos: ChunkPos) -> &Chunk {
    world.chunk(pos).expect("the chunk is loaded")
  }

  /// A world with the stronghold of `old` as it was written before R627.
  fn old_world(old: &OldTower<'_>) -> World {
    let mut world = world_of(old.plan);
    let mut area = old.tower.bounds();
    area.lo[1] -= 1;
    for p in area.cells() {
      if let Some(role) = old.role_before(p) {
        let seed = old.plan.site().seed;
        let state = old.blocks.state(role, p, seed, OLD_WEAR);
        set(&mut world, p, state);
      }
    }
    world
  }

  /// The chunks that the box of the tower reaches into.
  fn chunks_of(old: &OldTower<'_>) -> Vec<ChunkPos> {
    let b = old.tower.bounds();
    let span =
      |a: usize| b.lo[a].div_euclid(16)..=b.hi[a].div_euclid(16);
    span(0)
      .flat_map(|x| span(2).map(move |z| ChunkPos::new(x, z)))
      .collect()
  }

  /// Raises the part of the tower in the chunk at `pos`, and returns how
  /// many cells changed.
  fn raise(world: &mut World, old: &OldTower<'_>, pos: ChunkPos) -> usize {
    let changes = old.raised(chunk_of(world, pos), None);
    for &(p, state) in &changes {
      set(world, p, state);
    }
    changes.len()
  }

  #[test]
  fn r627_an_old_tower_becomes_the_tall_one_and_only_once() {
    // The second axis lies in the corner of a chunk, so that chunks hold a
    // column or two of the tower only.
    let blocks = StrongholdBlocks::new(Content::get());
    for (axis, g) in [((0, 0), 64), ((15, -1), 100), ((8, 8), 295)] {
      let plan = plan_at(axis, g);
      let old = OldTower::of(&plan, &blocks, Content::get());
      let new = world_of(&plan);
      let mut world = old_world(&old);
      for pos in chunks_of(&old) {
        let name = format!("g {g}, {pos:?}");
        let whole = old.tower.bounds();
        let holds = whole.cells().any(|p| {
          p.chunk() == pos && old.role_now(p) != StrongholdRole::Air
        });
        assert!(!old.stands_in(chunk_of(&new, pos)), "new: {name}");
        assert_eq!(old.stands_in(chunk_of(&world, pos)), holds, "{name}");
        assert_eq!(raise(&mut world, &old, pos) > 0, holds, "{name}");
        assert!(!old.stands_in(chunk_of(&world, pos)), "raised: {name}");
        assert_eq!(raise(&mut world, &old, pos), 0, "again: {name}");
      }
      // Every cell is that of a new tower, but that a brick of the old wall
      // keeps its wear.
      let mut area = old.tower.bounds();
      area.lo[1] -= 1;
      for p in area.cells() {
        let kept = old.role_before(p) == Some(StrongholdRole::Brick)
          && old.role_now(p) == StrongholdRole::Brick;
        if !kept {
          assert_eq!(world.block(p), new.block(p), "g {g}: {p:?}");
        }
      }
    }
  }

  #[test]
  fn r627_a_tower_of_the_first_builds_becomes_the_tall_one_too() {
    // Before R541 the wall had no jogs, no pilasters and no merlons. On the
    // highest plaza the deck lies far under the old crown row, so there the
    // upper half of the wall goes.
    let content = Content::get();
    let blocks = StrongholdBlocks::new(content);
    let stone = BlockKind::Rock(RockKind::StoneBricks);
    let brick = content.blocks.default_state(stone);
    for g in [64, 295] {
      let plan = plan_at((0, 0), g);
      let old = OldTower::of(&plan, &blocks, content);
      let new = world_of(&plan);
      let mut world = old_world(&old);
      let mut area = old.tower.bounds();
      for p in area.cells() {
        let (u, h, v) = old.local(p);
        let door = v == WALL && u.abs() <= 1 && h < DOOR_ROWS;
        if folded(u, v).0 == WALL && h < TOP_RISE && !door {
          set(&mut world, p, brick);
        } else if old.role_before(p) == Some(StrongholdRole::Brick) {
          set(&mut world, p, BlockStateId::AIR);
        }
      }
      for pos in chunks_of(&old) {
        raise(&mut world, &old, pos);
        assert_eq!(raise(&mut world, &old, pos), 0, "g {g}, {pos:?}");
      }
      area.lo[1] -= 1;
      for p in area.cells() {
        let here = world.block(p).expect("a loaded cell");
        if old.role_now(p) == StrongholdRole::Brick {
          let kind = content.blocks.kind_of(here);
          assert!(is_brick(kind), "g {g}: {kind:?} at {p:?}");
        } else {
          assert_eq!(Some(here), new.block(p), "g {g}: {p:?}");
        }
      }
    }
  }

  #[test]
  fn r627_a_pilaster_on_the_well_stair_goes_and_a_closed_door_stays() {
    // Before R544 a pilaster came down to the plaza over the first flight
    // of the Well stair. A brick in the doorway is the player's.
    let content = Content::get();
    let blocks = StrongholdBlocks::new(content);
    let plan = plan_at((0, 0), 64);
    let old = OldTower::of(&plan, &blocks, content);
    let mut world = old_world(&old);
    let stone = BlockKind::Rock(RockKind::StoneBricks);
    let brick = content.blocks.default_state(stone);
    let pilaster = [64, 65].map(|y| BlockPos::new(-4, y, 9));
    let closed = BlockPos::new(1, 65, 10);
    for p in [pilaster[0], pilaster[1], closed] {
      assert_eq!(old.role_before(p), Some(StrongholdRole::Air), "{p:?}");
      assert_eq!(old.role_now(p), StrongholdRole::Air, "{p:?}");
      set(&mut world, p, brick);
    }
    for pos in chunks_of(&old) {
      raise(&mut world, &old, pos);
    }
    for p in pilaster {
      assert_eq!(world.block(p), Some(BlockStateId::AIR), "{p:?}");
    }
    assert_eq!(world.block(closed), Some(brick), "his closed door");
  }

  #[test]
  fn r627_a_block_of_the_player_stays_and_so_does_his_hole() {
    let content = Content::get();
    let blocks = StrongholdBlocks::new(content);
    let plan = plan_at((0, 0), 64);
    let old = OldTower::of(&plan, &blocks, content);
    let mut world = old_world(&old);
    let state = |kind: BlockKind| content.blocks.default_state(kind);
    let cobble = state(BlockKind::Rock(RockKind::Cobblestone));
    // On the crown where the wall goes on, over the open middle, on the
    // stair to come, and on the plaza where the foot will stand.
    let his = [(10, 89, 6), (0, 100, 0), (7, 68, 0), (12, 64, 9)]
      .map(|(x, y, z)| BlockPos::new(x, y, z));
    for p in his {
      set(&mut world, p, cobble);
    }
    // A hole in the old wall, and one where a brazier stood on the crown.
    let hole = BlockPos::new(10, 74, 6);
    assert_eq!(old.role_before(hole), Some(StrongholdRole::Brick));
    assert_eq!(old.role_now(hole), StrongholdRole::Brick);
    let taken = BlockPos::new(10, 88, 0);
    assert_eq!(old.role_before(taken), Some(StrongholdRole::Fire));
    assert_ne!(old.role_now(taken), StrongholdRole::Air);
    for p in [hole, taken] {
      set(&mut world, p, BlockStateId::AIR);
    }
    // Snow on the plaza gives way.
    let snow = BlockPos::new(11, 64, 9);
    set(&mut world, snow, state(BlockKind::SnowLayer));
    for pos in chunks_of(&old) {
      assert!(raise(&mut world, &old, pos) > 0, "{pos:?}");
    }
    for p in his {
      assert_eq!(world.block(p), Some(cobble), "{p:?}");
    }
    assert_eq!(world.block(hole), Some(BlockStateId::AIR));
    for p in [taken, snow] {
      let want = old.state(old.role_now(p), p);
      assert_eq!(world.block(p), Some(want), "{p:?}");
    }
    // A hole that he makes afterwards is no reason to raise it again.
    let later = BlockPos::new(11, 100, 2);
    assert_eq!(old.role_now(later), StrongholdRole::Brick);
    set(&mut world, later, BlockStateId::AIR);
    for pos in chunks_of(&old) {
      assert!(!old.stands_in(chunk_of(&world, pos)), "{pos:?}");
    }
  }

  #[test]
  fn r627_land_older_than_the_strongholds_gets_no_tower() {
    let blocks = StrongholdBlocks::new(Content::get());
    let plan = plan_at((0, 0), 64);
    let old = OldTower::of(&plan, &blocks, Content::get());
    for pos in chunks_of(&old) {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      chunk.status = ChunkStatus::Full;
      assert!(!old.stands_in(&chunk), "{pos:?}");
    }
  }

  #[test]
  fn r627_a_part_of_a_chunk_is_asked_for_alone() {
    let blocks = StrongholdBlocks::new(Content::get());
    let plan = plan_at((0, 0), 64);
    let old = OldTower::of(&plan, &blocks, Content::get());
    let world = old_world(&old);
    let chunk = chunk_of(&world, ChunkPos::new(0, 0));
    let asked = |p: [i32; 3]| {
      let area = CellBox::new(p, [p[0], p[1] + 1, p[2]]);
      old.raised(chunk, Some(&area)).len()
    };
    assert_eq!(asked([12, 64, 9]), 2, "a wall comes there");
    assert_eq!(asked([2, 70, 2]), 0, "the middle stays open");
    assert_eq!(asked([40, 70, 2]), 0, "beside the tower");
  }
}
