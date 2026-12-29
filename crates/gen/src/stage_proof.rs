//! The proofs of the plan of the stage: it is the plan of the program of the
//! design, there is room at every stair, and one gets everywhere on foot
//! (docs/dragon_design.md, 15 D4 and 19, "the checks"; R643).
//!
//! Only tests. The hashes are those of the program as it was amended for
//! the room at the stairs, so they are not those that stand in 15 D4 (row
//! R643 of docs/architecture.md).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{BlockPos, ChunkPos, Direction, TowerLook};
use haiku_world::Section;

use crate::stage_cells::StageCells;
use crate::stage_plan::StagePlan;
use crate::stage_role::StageRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the stage of these tests.
const SEED: i64 = 7;

/// The highest top of a block that one walks through, in blocks: a carpet.
const CARPET: f64 = 1.0 / 16.0;

/// The free cells that the lead asks for before the foot and behind the head
/// of every flight, in every lane.
const ROOM: i32 = 5;

/// The free cells over each step.
const HEADROOM: i32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The finished blocks of the whole stage, its towers whole and all of its
/// gates open.
pub(crate) struct Raised {
  /// The plan.
  plan: StagePlan,
  /// The lid of every chunk that has one.
  lids: HashMap<ChunkPos, Vec<Section>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The name of `role` in the program of the design.
fn name_of(role: StageRole) -> String {
  let way = |climb: Direction| match climb {
    Direction::East => "e",
    Direction::South => "s",
    Direction::West => "w",
    Direction::North => "n",
    _ => panic!("a step climbs to a side"),
  };
  let name = match role {
    StageRole::Air => "air",
    StageRole::Bale => "bale",
    StageRole::Barrel => "barrel",
    StageRole::BeamX => "beam_x",
    StageRole::Bedrock => "bedrock",
    StageRole::Blanket => "blanket",
    StageRole::Bricks => "bricks",
    StageRole::Brittle => "brittle",
    StageRole::Candle => "candle",
    StageRole::Chair => "chair",
    StageRole::Chest => "chest",
    StageRole::Chorus => "chorus",
    StageRole::Cloth => "cloth",
    StageRole::ClothMark => "cloth_mark",
    StageRole::Crate => "crate",
    StageRole::Crying => "crying",
    StageRole::Dark => "dark",
    StageRole::DarkEdge => "dark_edge",
    StageRole::EndStone => "end_stone",
    StageRole::Flower => "flower",
    StageRole::Froglight => "froglight",
    StageRole::Glass => "glass",
    StageRole::Lamp => "lamp",
    StageRole::Lectern => "lectern",
    StageRole::Log => "log",
    StageRole::Obsidian => "obsidian",
    StageRole::Pillar => "pillar",
    StageRole::Pillow => "pillow",
    StageRole::Plank => "plank",
    StageRole::Portal => "portal",
    StageRole::Pot => "pot",
    StageRole::Purpur => "purpur",
    StageRole::Rail => "rail",
    StageRole::RailDark => "rail_dark",
    StageRole::Rod => "rod",
    StageRole::Rug => "rug",
    StageRole::Shelf => "shelf",
    StageRole::Stove => "stove",
    StageRole::Table => "table",
    StageRole::Up(climb) => return format!("up_{}", way(climb)),
    StageRole::UpDark(climb) => return format!("up_{}_dark", way(climb)),
    StageRole::Violet => "violet",
  };
  name.to_string()
}

/// The hash of `cells` as `port_hash` of the program has it: FNV-1a of 64
/// bits over the cells from the lowest layer up, in each layer from north to
/// south and then from west to east. The room that is kept free counts too.
/// `ground` is added to the layers: the towers are hashed from 0 on, the
/// island in the layers of the world.
pub(crate) fn port_hash(cells: &StageCells, ground: i32) -> String {
  let mut hash = 0xcbf2_9ce4_8422_2325_u64;
  for ([x, h, z], role) in cells.iter() {
    let text = format!("{x} {} {z} {};", h + ground, name_of(role));
    for byte in text.bytes() {
      hash = (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3);
    }
  }
  format!("{hash:016x}")
}

/// How many cells play each role, by name, as `roles` of the program lists
/// them.
pub(crate) fn roles_of(cells: &StageCells) -> String {
  let mut count: BTreeMap<String, usize> = BTreeMap::new();
  for (_, role) in cells.iter() {
    if role != StageRole::Air {
      *count.entry(name_of(role)).or_default() += 1;
    }
  }
  let list: Vec<String> =
    count.iter().map(|(name, n)| format!("{name} {n}")).collect();
  list.join(" ")
}

/// Whether one stands in the cell (`u`, `h`, `v`) of a tower: on a floor, a
/// table or a step, with nothing in this cell and the next. Under the plinth
/// lies the ground of the island.
fn stands(cells: &StageCells, [u, h, v]: [i32; 3]) -> bool {
  let open = |h: i32| cells.at(u, h, v).is_none_or(StageRole::is_open);
  let floor = match cells.at(u, h - 1, v) {
    Some(StageRole::Table | StageRole::Up(_) | StageRole::UpDark(_)) => true,
    Some(role) => role.is_cube(),
    None => h == 1,
  };
  floor && open(h) && open(h + 1)
}

/// The way a step climbs; `None` for every other role.
fn climb_of(role: Option<StageRole>) -> Option<Direction> {
  match role {
    Some(StageRole::Up(climb) | StageRole::UpDark(climb)) => Some(climb),
    _ => None,
  }
}

/// For every lane of every flight of `cells`: the cell of its lowest step,
/// the free cells before its foot, those behind its head, both counted up to
/// `ROOM`, and the fewest over a step of it.
pub(crate) fn lanes(cells: &StageCells) -> Vec<([i32; 3], [i32; 3])> {
  let mut out = Vec::new();
  for ([u, h, v], role) in cells.iter() {
    let Some(climb) = climb_of(Some(role)) else {
      continue;
    };
    let (a, _, b) = climb.offset();
    let step = |i: i32| [u + a * i, h + i, v + b * i];
    let is_step = |i: i32| {
      let [u, h, v] = step(i);
      climb_of(cells.at(u, h, v)) == Some(climb)
    };
    if is_step(-1) {
      continue;
    }
    let steps = (1..).find(|&i| !is_step(i)).expect("a flight ends");
    let foot = (1..=ROOM)
      .take_while(|i| stands(cells, [u - a * i, h, v - b * i]))
      .count();
    let [end_u, top, end_v] = step(steps);
    let head = (0..ROOM)
      .take_while(|i| stands(cells, [end_u + a * i, top, end_v + b * i]))
      .count();
    let over = (0..steps)
      .map(|i| {
        let [u, h, v] = step(i);
        let free = (1..=HEADROOM + 1).take_while(|up| {
          cells.at(u, h + up, v).is_none_or(StageRole::is_open)
        });
        free.count()
      })
      .min()
      .expect("a flight has a step");
    out.push(([u, h, v], [foot as i32, head as i32, over as i32]));
  }
  out
}

impl Raised {
  /// The stage of `SEED`.
  pub(crate) fn whole() -> Raised {
    let plan = StagePlan::of_seed(SEED);
    let (look, content) = (TowerLook::default(), Content::get());
    let lids = plan
      .chunks()
      .into_iter()
      .map(|chunk| {
        let lid = plan.lid(chunk, look, (true, true), content);
        (chunk, lid.expect("the stage reaches its chunks"))
      })
      .collect();
    Raised { plan, lids }
  }

  /// The plan.
  pub(crate) fn plan(&self) -> &StagePlan {
    &self.plan
  }

  /// The block in the cell `at` of the land.
  pub(crate) fn state(&self, at: BlockPos) -> BlockStateId {
    let section = at.y.div_euclid(16) - StagePlan::LID as i32;
    let lid = self.lids.get(&at.chunk());
    match (lid, usize::try_from(section)) {
      (Some(lid), Ok(section)) if section < lid.len() => {
        lid[section].get(at.local_index())
      }
      _ => BlockStateId::AIR,
    }
  }

  /// The highest part of the block in `at` that stops one, 0 for none.
  fn top(&self, at: BlockPos) -> f64 {
    let blocks = &Content::get().blocks;
    let state = self.state(at);
    let shape = blocks.shape(blocks.info(state).collision);
    shape.iter().map(|part| part.max.y).fold(0.0, f64::max)
  }

  /// Whether `high` cells from `at` up are free.
  fn is_free(&self, at: BlockPos, high: i32) -> bool {
    (0..high).all(|up| self.top(at.add(0, up, 0)) <= CARPET)
  }

  /// Whether one whose feet are in `at` stands on something.
  fn stands(&self, at: BlockPos) -> bool {
    self.top(at.add(0, -1, 0)) == 1.0 && self.is_free(at, 2)
  }

  /// Whether the block in `at` is a step that climbs toward `d`.
  fn climbs(&self, at: BlockPos, d: Direction) -> bool {
    let blocks = &Content::get().blocks;
    let state = self.state(at);
    let side = blocks.value(state, PropertyKey::HorizontalFacing);
    matches!(blocks.kind_of(state), BlockKind::RockStairs(_))
      && side.map(|side| Direction::HORIZONTAL[usize::from(side)]) == Some(d)
  }

  /// Where one gets from `at` with one step, without a jump: up a stair,
  /// level, or one down; from any edge down when `falls` says so, but never
  /// into the void.
  fn steps(&self, at: BlockPos, falls: bool) -> Vec<BlockPos> {
    let mut out = Vec::new();
    for d in Direction::HORIZONTAL {
      let next = at.offset(d);
      let up = next.add(0, 1, 0);
      if self.climbs(next, d) && self.is_free(at, 3) && self.stands(up) {
        out.push(up);
        continue;
      }
      if !self.is_free(next, 2) {
        continue;
      }
      let deepest = if falls { next.y - 144 } else { 1 };
      let landing = (0..=deepest)
        .map(|down| next.add(0, -down, 0))
        .find(|cell| self.top(cell.add(0, -1, 0)) > CARPET);
      if let Some(cell) = landing.filter(|cell| self.stands(*cell)) {
        out.push(cell);
      }
    }
    out
  }

  /// Every place that one reaches from `start`, as `steps` has it.
  pub(crate) fn walk(
    &self,
    start: BlockPos,
    falls: bool,
  ) -> HashSet<BlockPos> {
    assert!(self.stands(start), "the walk begins on a floor");
    let mut seen = HashSet::from([start]);
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      for next in self.steps(at, falls) {
        if seen.insert(next) {
          line.push_back(next);
        }
      }
    }
    seen
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_core::EndGate;

  use super::*;
  use crate::stage_cells::{floor_of, side, CROWN, STOREYS};
  use crate::tower_archive::archive;
  use crate::tower_fork::fork;
  use crate::tower_garden::garden;
  use crate::tower_stack::stack;

  /// The four towers by name, in the order of their numbers.
  fn towers() -> [(&'static str, StageCells); 4] {
    [
      ("archive", archive()),
      ("fork", fork()),
      ("garden", garden()),
      ("stack", stack()),
    ]
  }

  #[test]
  fn r643_every_stair_of_every_tower_has_room_in_every_lane() {
    for (name, cells) in towers() {
      let lanes = lanes(&cells);
      // 7 lanes at the door, 3 on each storey, 2 twice on the crown.
      assert_eq!(lanes.len(), 7 + 3 * STOREYS as usize + 4, "{name}");
      for (cell, [foot, head, over]) in lanes {
        // Between the walls of the three highest storeys of the Archive lie
        // 17 cells: 4 before the foot, 8 steps, 5 behind the head. In the
        // Stack the head has 4 to the wall, since the next flight begins at
        // its side. Everywhere else are at least five at both ends.
        let on_a_storey = (floor_of(0) + 1..=floor_of(11) + 1)
          .contains(&cell[1]);
        let is_high = on_a_storey && cell[1] > floor_of(9);
        let least_foot =
          if name == "archive" && is_high { 4 } else { ROOM };
        let least_head =
          if name == "stack" && on_a_storey { 4 } else { ROOM };
        let place = format!("{name}, the lane that begins at {cell:?}");
        assert!(foot >= least_foot, "{place}: {foot} before its foot");
        assert!(head >= least_head, "{place}: {head} behind its head");
        assert!(over >= HEADROOM, "{place}: {over} cells over a step");
      }
    }
  }

  #[test]
  fn r643_every_last_step_is_level_with_the_floor_it_leads_to() {
    for (name, cells) in towers() {
      for ([u, h, v], role) in cells.iter() {
        let Some(climb) = climb_of(Some(role)) else {
          continue;
        };
        let (a, _, b) = climb.offset();
        if climb_of(cells.at(u + a, h + 1, v + b)) == Some(climb) {
          continue;
        }
        let floor = cells.at(u + a, h, v + b);
        let is_level = floor.is_some_and(StageRole::is_cube);
        assert!(is_level, "{name}: {u} {h} {v}");
      }
    }
  }

  #[test]
  fn r643_every_lane_of_a_grand_stair_leads_through_the_door() {
    // The row of the wall with the door, and that of the last step.
    let doors = [(11, 15), (8, 15), (11, 15), (9, 13)];
    for ((name, cells), (door, stair)) in towers().into_iter().zip(doors) {
      let climb = climb_of(cells.at(0, floor_of(0), stair));
      assert_eq!(climb, Some(Direction::North), "{name}: the last step");
      let height = |u: i32| {
        (floor_of(0) + 1..)
          .find(|&h| {
            cells.at(u, h, door).is_some_and(|role| !role.is_open())
          })
          .expect("there is something over the door")
      };
      for u in -3..=3 {
        for v in door - 1..stair {
          let feet = [u, floor_of(0) + 1, v];
          assert!(stands(&cells, feet), "{name}: one stops at {feet:?}");
        }
        // One lintel over all of them, high enough, and no post that hangs
        // down into the open door.
        assert!(height(u) > floor_of(0) + HEADROOM, "{name}: lane {u}");
        assert_eq!(height(u), height(0), "{name}: lane {u}");
      }
    }
  }

  #[test]
  fn r643_every_plank_ends_over_a_clear_fall() {
    let is_open =
      |role: Option<StageRole>| role.is_none_or(StageRole::is_open);
    let gallery = floor_of(STOREYS);
    let planks = [[2, 0], [2, 0], [0, 1], [3, 2]];
    for ((name, cells), sides) in towers().into_iter().zip(planks) {
      for s in sides {
        let at = |r: i32, h: i32| {
          let (u, v) = side(s, 0, r);
          cells.at(u, h, v)
        };
        let end = (9..)
          .find(|&r| is_open(at(r, gallery)))
          .expect("a plank ends");
        // From the inner edge of the parapet out: nothing to climb over.
        for r in 9..end {
          let rail = at(r, gallery + 1);
          assert!(is_open(rail), "{name}, side {s}: {rail:?} on the plank");
        }
        for h in floor_of(0) + 1..=gallery {
          let role = at(end, h);
          assert!(is_open(role), "{name}, side {s}: {role:?} at {h}");
        }
      }
    }
  }

  #[test]
  fn r643_one_walks_from_the_stump_to_the_gates_and_to_the_glass() {
    let stage = Raised::whole();
    let plan = stage.plan();
    let arrival = plan.arrival();
    assert!(plan.is_platform(arrival));
    // On the stump he can walk about, and there is no way down but a drop.
    let up_there = stage.walk(arrival, false);
    assert!(up_there.iter().all(|&at| plan.is_platform(at)), "no stair");
    assert_eq!(up_there.len(), 77, "9 by 9 without the four rods");
    // One step over the northern edge, and he stands on the ground.
    let edge = plan.middle().add(0, 8, 114);
    let foot = plan.middle().add(0, 0, 113);
    assert!(stage.steps(edge, true).contains(&foot), "the first step");
    let seen = stage.walk(foot, false);
    assert!(!seen.contains(&arrival), "nobody climbs back up");
    for gate in [EndGate::Home, EndGate::Old, EndGate::Harbour] {
      for cell in plan.gate(gate) {
        let kind = Content::get().blocks.kind_of(stage.state(cell));
        assert_eq!(kind, BlockKind::EndPortal, "{gate:?} {cell:?}");
        assert!(seen.contains(&cell), "{gate:?} is out of reach: {cell:?}");
      }
    }
    let names = ["archive", "fork", "garden", "stack"];
    for (number, name) in names.into_iter().enumerate() {
      let floor = plan.tower(number).floor();
      let at = |u: i32, h: i32, v: i32| floor.add(u, h - 4, v);
      assert!(seen.contains(&at(0, 5, 0)), "{name}: the obsidian floor");
      for storey in 0..=STOREYS {
        let f = floor_of(storey) + 1;
        let reached = (-13..=13)
          .flat_map(|u| (-13..=13).map(move |v| (u, v)))
          .any(|(u, v)| seen.contains(&at(u, f, v)));
        assert!(reached, "{name}: storey {storey}");
      }
      for s in 0..4 {
        let (u, v) = side(s, 0, 3);
        let rim = at(u, CROWN + 1, v);
        assert!(seen.contains(&rim), "{name}: the rim on side {s}");
      }
    }
  }
}
