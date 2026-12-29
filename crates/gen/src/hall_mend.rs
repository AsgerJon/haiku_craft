//! HallMend: one part of a stronghold that R629 laid anew, and how land
//! that was written before gets it. By the same way the corner rooms and the
//! reward rooms get rid of the piers and corbels that R698 has taken from
//! before the gates, with no word about them here: masonry stands there
//! where the plan has air.
//!
//! The walls of a stronghold cannot be broken. A room of which one chunk
//! was written with the old plan and the next with the new one would stay
//! half and half for good, with a floor that ends at a wall. So a part that
//! has a chunk of the old plan is brought to the plan of today, whole and
//! at once.
//!
//! WHAT IS CHANGED: a cell of the part that holds the masonry of the
//! stronghold (bricks, stairs, lamps, grates, bedrock) or air becomes what
//! the plan of today has there, when that is masonry or air. Such a cell
//! still holds what the old plan had there: nobody can place or break that
//! masonry, so it stands since the land was written, and where air is
//! there never was any. Every other block belongs to a player or is a
//! thing of the stronghold (a chest, a bed, a vault, a fire, a gate, a
//! ward, the walls of the shrine), and stays. Where masonry comes to stand
//! round such a block of a player it is shut in for good: `walls_in` tells
//! the session, which lets a part wait for a chest.
//!
//! HOW IT IS KNOWN WHETHER THAT IS DONE, with no field in any save: by the
//! cells. A part is old when
//!
//! * masonry stands where the plan has air, or a stair where it has a block
//!   or the other way round. Nobody can place that masonry, so it was
//!   written there; or
//! * in one of its chunks more than half of the cells where one stood in
//!   the old plan, and where masonry stands today, are free
//!   (`old_floors.rs`). That tells a chunk that holds only ground which has
//!   become higher.
//!
//! A mended part is neither, and new land never was, so nothing is written
//! there again. A hole that a player in creative mode makes in new masonry
//! stays a hole, since it is no masonry and too small for the second rule.
//!
//! The parts meet only at doors, gates and landings that lie where they
//! lay, so each can be old or new for itself and the way stays open.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{BlockPos, ChunkPos};
use haiku_world::{ChunkStatus, World};

use crate::cell_box::CellBox;
use crate::old_floors::{OldFloors, OldFoot};
use crate::plan_box::PlanBox;
use crate::plan_part::PlanPart;
use crate::stronghold_blocks::StrongholdBlocks;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_role::StrongholdRole;
use crate::stronghold_site::SANCTUARY_BASE_Y;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far from the axis of the sanctuary its steps reach: at the front,
/// and on the other sides.
const SANCTUARY_REACH: (i32, i32) = (21, 18);

/// The layers of the sanctuary up to its ceiling: the plinth, the free
/// height and one for a lamp in the roof.
const SANCTUARY_TALL: i32 = 12;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One part of a stronghold that R629 laid anew: a corner room, a reward
/// room, the Well stair, the deep hall, or the whole sanctuary.
#[derive(Clone, Debug)]
pub struct HallMend {
  /// The cells of the part with its walls, as boxes.
  areas: Vec<CellBox>,
  /// The cells where one stood in the old plan and where the plan of today
  /// has masonry.
  risen: Vec<BlockPos>,
  /// The chunks that the boxes reach into, by x and then by z.
  chunks: Vec<ChunkPos>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl HallMend {
  /// The parts of the stronghold or the sanctuary of `plan`, in the order
  /// of the route.
  ///
  /// # Panics
  ///
  /// When the plan lacks a room that every stronghold has.
  pub fn of(plan: &StrongholdPlan) -> Vec<HallMend> {
    let site = plan.site();
    if plan.is_sanctuary() {
      return vec![HallMend::sanctuary(plan)];
    }
    let old = OldFloors::round(site.axis);
    let mut out = vec![HallMend::well_stair(plan)];
    let halls: Vec<&PlanBox> = plan.boxes_of(PlanPart::Staging).collect();
    for (i, hall) in halls.iter().enumerate() {
      let corners = plan.boxes_of(PlanPart::CornerStair);
      let rooms = corners
        .chain(plan.boxes_of(PlanPart::Reward))
        .filter(|b| b.level == hall.level);
      for (n, room) in rooms.enumerate() {
        let mut areas = vec![room.area.expand(1)];
        // The lamps in the floor of a hall stand by the light that comes
        // in from the rooms beside it: front left, and the reward room of
        // the level above.
        let beside = match n {
          0 => Some(*hall),
          3 => halls.get(i + 1).copied(),
          _ => None,
        };
        areas.extend(beside.map(|hall| floor_of(&hall.area)));
        out.push(HallMend::new(plan, areas, &old.room(hall.feet, n)));
      }
    }
    let part = |part: PlanPart| {
      let found = plan.boxes_of(part).next();
      found.expect("a stronghold has a deep hall and a tunnel").area
    };
    let deep = vec![
      part(PlanPart::DeepHall).expand(1),
      part(PlanPart::Tunnel).expand(1),
    ];
    out.push(HallMend::new(plan, deep, &old.hall(site.deep_floor())));
    out
  }

  /// The part of the cells `areas`, in which one stood on `floor` before.
  fn new(
    plan: &StrongholdPlan,
    areas: Vec<CellBox>,
    floor: &[OldFoot],
  ) -> HallMend {
    let risen = floor
      .iter()
      .map(|(at, _)| *at)
      .filter(|at| plan.role_at(*at).is_some_and(is_wall))
      .collect();
    let mut chunks = Vec::new();
    for area in &areas {
      let corner = |c: [i32; 3]| BlockPos::new(c[0], c[1], c[2]).chunk();
      let (lo, hi) = (corner(area.lo), corner(area.hi));
      for x in lo.x..=hi.x {
        chunks.extend((lo.z..=hi.z).map(|z| ChunkPos::new(x, z)));
      }
    }
    chunks.sort_unstable();
    chunks.dedup();
    HallMend {
      areas,
      risen,
      chunks,
    }
  }

  /// The Well stair: the ring with the walls on both of its sides, from
  /// the deep hall's ceiling up to the plaza. Its steps lay one cell nearer
  /// the corners, so nowhere has only the ground risen.
  fn well_stair(plan: &StrongholdPlan) -> HallMend {
    let site = plan.site();
    let (ax, az) = site.axis;
    let (low, high) = (site.deep_floor() + 13, site.g - 1);
    let areas = [
      ((-10, -5), (-10, 10)),
      ((5, 10), (-10, 10)),
      ((-4, 4), (-10, -5)),
      ((-4, 4), (5, 10)),
    ]
    .map(|(u, v)| {
      CellBox::new(
        [ax + u.0, low, az + v.0],
        [ax + u.1, high, az + v.1],
      )
    });
    HallMend::new(plan, areas.to_vec(), &[])
  }

  /// The sanctuary, from the roof of the Nether up to its ceiling.
  fn sanctuary(plan: &StrongholdPlan) -> HallMend {
    let (sx, sz) = plan.site().sanctuary_axis();
    let (front, side) = SANCTUARY_REACH;
    let base = SANCTUARY_BASE_Y;
    let area = CellBox::new(
      [sx - side, base, sz - side],
      [sx + side, base + SANCTUARY_TALL - 1, sz + front],
    );
    let old = OldFloors::round((sx, sz));
    HallMend::new(plan, vec![area], &old.sanctuary())
  }

  /// Whether the cell `p` lies in the part or in one of its walls.
  pub fn holds(&self, p: BlockPos) -> bool {
    self.areas.iter().any(|a| a.contains(p))
  }

  /// Whether `plan` has masonry in the cell `p` of the part. A block of a
  /// player that stands there is not replaced, but walled in when the part
  /// is mended.
  pub fn walls_in(&self, plan: &StrongholdPlan, p: BlockPos) -> bool {
    self.holds(p) && plan.role_at(p).is_some_and(is_wall)
  }

  /// Whether every chunk that the part reaches into is `Full`, so that it
  /// can be read and mended whole.
  pub fn is_loaded(&self, world: &World) -> bool {
    self.chunks.iter().all(|pos| {
      world
        .chunk(*pos)
        .is_some_and(|c| c.status == ChunkStatus::Full)
    })
  }

  /// Whether a chunk of the part was written with the old plan (see the
  /// module doc).
  pub fn is_old(&self, plan: &StrongholdPlan, world: &World) -> bool {
    let blocks = &world.content().blocks;
    let kind_at = |p: BlockPos| world.block(p).map(|s| blocks.kind_of(s));
    let stands = self.areas.iter().flat_map(CellBox::cells).any(|p| {
      let (Some(role), Some(kind)) = (plan.role_at(p), kind_at(p)) else {
        return false;
      };
      let stair = matches!(role, StrongholdRole::Stair { .. });
      is_masonry(role)
        && is_ours(kind)
        && kind != BlockKind::Air
        && (role == StrongholdRole::Air || is_stair(kind) != stair)
    });
    stands
      || self.chunks.iter().any(|chunk| {
        let here = self.risen.iter().filter(|p| p.chunk() == *chunk);
        let kinds: Vec<Option<BlockKind>> =
          here.map(|p| kind_at(*p)).collect();
        let free = kinds.iter().filter(|k| **k == Some(BlockKind::Air));
        2 * free.count() > kinds.len()
      })
  }

  /// The cells of the part that have to change to agree with `plan`, with
  /// the block that each gets (see the module doc).
  ///
  /// A cell of a chunk that is not loaded is left out: see `is_loaded`.
  pub fn changes(
    &self,
    plan: &StrongholdPlan,
    world: &World,
  ) -> Vec<(BlockPos, BlockStateId)> {
    let content = world.content();
    let table = StrongholdBlocks::new(content);
    let site = plan.site();
    let mut out = Vec::new();
    for p in self.areas.iter().flat_map(CellBox::cells) {
      let Some(role) = plan.role_at(p).filter(|r| is_masonry(*r)) else {
        continue;
      };
      let dark = if plan.is_sanctuary() {
        100
      } else {
        site.dark_at(p.y)
      };
      let want = table.state(role, p, site.seed, dark);
      let ours = world.block(p).is_some_and(|now| {
        now != want && is_ours(content.blocks.kind_of(now))
      });
      if ours {
        out.push((p, want));
      }
    }
    out
  }
}

/// The layer of floor blocks under the room `area`.
fn floor_of(area: &CellBox) -> CellBox {
  let y = area.lo[1] - 1;
  CellBox::new([area.lo[0], y, area.lo[2]], [area.hi[0], y, area.hi[2]])
}

/// Whether a cell with the role `role` is free, or masonry that stands from
/// the start and that nothing in the game changes. A lamp of an arena is
/// not: it burns when the arena is won.
fn is_masonry(role: StrongholdRole) -> bool {
  role == StrongholdRole::Air
    || (role.is_unbreakable() && role != StrongholdRole::ArenaLamp)
}

/// Whether a cell with the role `role` holds such masonry.
fn is_wall(role: StrongholdRole) -> bool {
  role != StrongholdRole::Air && is_masonry(role)
}

/// Whether `kind` is one of the two stairs of the stronghold.
fn is_stair(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::WardedStoneBrickStairs | BlockKind::WardedDeepslateBrickStairs
  )
}

/// Whether a block of the kind `kind` in a stronghold was written with it:
/// air, bedrock and the masonry that nobody places or breaks.
fn is_ours(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Air
      | BlockKind::Bedrock
      | BlockKind::WardedStoneBricks
      | BlockKind::WardedMossyStoneBricks
      | BlockKind::WardedCrackedStoneBricks
      | BlockKind::WardedDeepslateBricks
      | BlockKind::WardedCrackedDeepslateBricks
      | BlockKind::WardedStoneBrickStairs
      | BlockKind::WardedDeepslateBrickStairs
      | BlockKind::WardedGrate
      | BlockKind::WardedLamp
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
