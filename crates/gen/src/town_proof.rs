//! The proofs of the town round the harbour: it is the plan of the design,
//! it leaves what stood there before alone, and one can walk through it
//! (docs/dragon_design.md, 15 D3 and 19; R642).
//!
//! Only tests. The walk goes over the finished blocks, with those of
//! `HarbourPlan` among them, and reads their shapes, so a stair that faces
//! the wrong way stops it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet, VecDeque};

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{BlockPos, Direction};

use crate::harbour::Harbour;
use crate::harbour_plan::HarbourPlan;
use crate::harbour_town::HarbourTown;
use crate::town_role::TownRole;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The seed of the harbour of these tests.
const SEED: i64 = 7;

/// The highest top of a block that one walks through, in blocks: a carpet.
const CARPET: f64 = 1.0 / 16.0;

/// The hash of the cells that the town draws: `port_hash` of the program of
/// the design over the cells of `new_harbour`, once its stairs have the room
/// that the owner wants (the lighthouse is 17 across, the office 17 long),
/// and once all that hangs in the great houses hangs from their roofs. As it
/// stands in the design the program gives 8ed90e7244234dda. With the two
/// gates in the floor and not on it (R673) the hash is this one; before it
/// was e63d92b2e344acb0.
const PORT_HASH: u64 = 0x2067_8657_cc2c_b633;

/// How often each role is drawn, by the names of the program.
const COUNTS: [(&str, usize); 46] = [
  ("air", 18_467),
  ("bale", 31),
  ("barrel", 4),
  ("bars", 76),
  ("beam_x", 8),
  ("beam_z", 52),
  ("bedrock", 32),
  ("bell", 1),
  ("blanket", 6),
  ("bricks", 6_913),
  ("candle", 19),
  ("candle_dead", 1),
  ("carpet", 9),
  ("chain", 102),
  ("chair", 82),
  ("chest", 2),
  ("chorus", 72),
  ("cloth", 216),
  ("cloth_mark", 77),
  ("crate", 170),
  ("end_stone", 60),
  ("flower", 29),
  ("glass", 882),
  ("lamp", 57),
  ("lantern", 25),
  ("lectern", 1),
  ("log", 1_169),
  ("loom", 5),
  ("obsidian", 22),
  ("pillar", 576),
  ("pillow", 6),
  ("plank", 198),
  ("portal", 18),
  ("pot", 10),
  ("purpur", 2_216),
  ("rail", 95),
  ("rod", 64),
  ("roof", 2_408),
  ("rug", 9),
  ("shelf", 63),
  ("stove", 12),
  ("table", 61),
  ("up_e", 20),
  ("up_n", 20),
  ("up_s", 20),
  ("up_w", 50),
];

/// The cells of the rock of the moles over which nothing is drawn, worked
/// out by the program.
const MOLES: usize = 90_840;

/// The free cells before the foot and behind the head of every row of a
/// stair, and those over each of its steps (the owner, 27 December 2026; the
/// numbers APPROX, R642).
const ROOM: (i32, i32) = (5, 4);

/// The steps of all stairs: seven flights in the lighthouse, one in the
/// office, two wide each and five high, and that to the low quay.
const STEPS: usize = 7 * 10 + 10 + 30;

/// The places that one reaches on foot from the cloth: `PLACES` of the
/// program, from the middle of the island.
const PLACES: [(&str, [i32; 3]); 22] = [
  ("south pier, head", [0, 73, 66]),
  ("house, door", [0, 73, 8]),
  ("office", [-37, 73, 32]),
  ("the log", [-36, 78, 33]),
  ("waiting hall", [17, 73, 47]),
  ("baggage shed", [40, 73, 45]),
  ("cloth loft", [50, 73, 19]),
  ("first cottage", [-52, 73, -28]),
  ("second cottage", [-40, 73, -28]),
  ("third cottage", [-26, 73, -28]),
  ("yard shed", [47, 73, -52]),
  ("under the ribs", [85, 73, -76]),
  ("the stones", [-78, 73, -78]),
  ("gate court", [20, 73, -38]),
  ("lighthouse, foot", [-79, 73, 75]),
  ("lighthouse, light", [-76, 108, 79]),
  ("the walk round it", [-70, 108, 79]),
  ("low quay", [95, 67, 78]),
  ("a boat", [106, 67, 73]),
  ("west pier", [-100, 73, 0]),
  ("north pier", [0, 73, -100]),
  ("orchard", [-50, 73, 2]),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The finished blocks of the harbour of one world, town and all.
struct Built {
  /// The town.
  town: HarbourTown,
  /// The middle of the island.
  centre: BlockPos,
  /// The state of every cell that is written.
  states: HashMap<BlockPos, BlockStateId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The name of a role in the program of the design.
fn name_of(role: TownRole) -> &'static str {
  use TownRole as R;
  match role {
    R::Air => "air",
    R::Bale => "bale",
    R::Barrel => "barrel",
    R::Bars => "bars",
    R::BeamX => "beam_x",
    R::BeamZ => "beam_z",
    R::Bedrock => "bedrock",
    R::Bell => "bell",
    R::Blanket => "blanket",
    R::Bricks => "bricks",
    R::Candle => "candle",
    R::CandleDead => "candle_dead",
    R::Carpet => "carpet",
    R::Chain => "chain",
    R::Chair => "chair",
    R::Chest => "chest",
    R::Chorus => "chorus",
    R::Cloth => "cloth",
    R::ClothMark => "cloth_mark",
    R::Crate => "crate",
    R::EndStone => "end_stone",
    R::Flower => "flower",
    R::Glass => "glass",
    R::Lamp => "lamp",
    R::Lantern => "lantern",
    R::Lectern => "lectern",
    R::Log => "log",
    R::Loom => "loom",
    R::Obsidian => "obsidian",
    R::Pillar => "pillar",
    R::Pillow => "pillow",
    R::Plank => "plank",
    R::Portal => "portal",
    R::Pot => "pot",
    R::Purpur => "purpur",
    R::Rail => "rail",
    R::Rod => "rod",
    R::Roof => "roof",
    R::Rug => "rug",
    R::Shelf => "shelf",
    R::Stove => "stove",
    R::Table => "table",
    R::UpE => "up_e",
    R::UpN => "up_n",
    R::UpS => "up_s",
    R::UpW => "up_w",
  }
}

/// The way a role rises that is a step; `None` for every other one.
fn rise_of(role: TownRole) -> Option<Direction> {
  match role {
    TownRole::UpE => Some(Direction::East),
    TownRole::UpN => Some(Direction::North),
    TownRole::UpS => Some(Direction::South),
    TownRole::UpW => Some(Direction::West),
    _ => None,
  }
}

/// FNV-1a (64 bit) over the cells layer by layer, row by row: x, y, z and
/// the name of the role. `port_hash` of the program.
fn port_hash(cells: &[([i32; 3], TownRole)]) -> u64 {
  let mut hash = 0xcbf2_9ce4_8422_2325_u64;
  for ([x, y, z], role) in cells {
    let text = format!("{x} {y} {z} {};", name_of(*role));
    for byte in text.bytes() {
      hash ^= u64::from(byte);
      hash = hash.wrapping_mul(0x100_0000_01b3);
    }
  }
  hash
}

impl Built {
  /// The harbour of `SEED`: what stood there before, and over it the town.
  fn new() -> Built {
    let c = Content::get();
    let harbour = Harbour::of(SEED);
    let (plan, town) = (HarbourPlan::of(harbour), HarbourTown::of(harbour));
    let mut states = HashMap::new();
    for chunk in plan.chunks().positions() {
      let cells = plan.cells_in(chunk, c).into_iter();
      states.extend(cells.map(|(at, state, _)| (at, state)));
    }
    for chunk in town.chunks().positions() {
      let cells = town.cells_in(chunk, c).into_iter();
      states.extend(cells.map(|(at, state, _)| (at, state)));
    }
    Built {
      town,
      centre: harbour.centre(),
      states,
    }
  }

  /// The world cell of a cell of the plan.
  fn at(&self, [x, y, z]: [i32; 3]) -> BlockPos {
    self.centre.add(x, y - Harbour::TOP, z)
  }

  /// The state of a cell; air where nothing is written.
  fn state(&self, at: BlockPos) -> BlockStateId {
    self.states.get(&at).copied().unwrap_or(BlockStateId::AIR)
  }

  /// The kind of the block in a cell.
  fn kind(&self, at: BlockPos) -> BlockKind {
    Content::get().blocks.kind_of(self.state(at))
  }

  /// The highest layer of the block's collision within its cell, 0 for one
  /// without.
  fn top(&self, at: BlockPos) -> f64 {
    let blocks = &Content::get().blocks;
    let shape = blocks.info(self.state(at)).collision;
    blocks.shape(shape).iter().map(|b| b.max.y).fold(0.0, f64::max)
  }

  /// Whether a body passes through the cell: air, a carpet, and a wooden
  /// door, which a hand opens.
  fn is_free(&self, at: BlockPos) -> bool {
    matches!(self.kind(at), BlockKind::WoodDoor(_)) || self.top(at) <= CARPET
  }

  /// Whether a player can stand in the cell, with two cells of room.
  fn stands(&self, at: BlockPos) -> bool {
    self.top(at.add(0, -1, 0)) == 1.0
      && self.is_free(at)
      && self.is_free(at.add(0, 1, 0))
  }

  /// Whether the block at `at` is a stair that rises toward `d`.
  fn rises(&self, at: BlockPos, d: Direction) -> bool {
    let blocks = &Content::get().blocks;
    let state = self.state(at);
    matches!(blocks.kind_of(state), BlockKind::RockStairs(_))
      && blocks
        .value(state, PropertyKey::HorizontalFacing)
        .is_some_and(|side| Direction::HORIZONTAL[usize::from(side)] == d)
  }

  /// The place after one step from `at` toward `d` without a jump: on the
  /// level, up a stair that rises that way, or one layer down.
  fn step(&self, at: BlockPos, d: Direction) -> Option<BlockPos> {
    let next = at.offset(d);
    if self.rises(next, d) {
      let up = next.add(0, 1, 0);
      return (self.is_free(at.add(0, 2, 0)) && self.stands(up))
        .then_some(up);
    }
    if !self.is_free(next) || !self.is_free(next.add(0, 1, 0)) {
      return None;
    }
    [next, next.add(0, -1, 0)].into_iter().find(|&q| self.stands(q))
  }

  /// Every cell that one reaches on foot from `start`.
  fn walk(&self, start: BlockPos) -> HashSet<BlockPos> {
    assert!(self.stands(start), "the walk begins on a floor");
    let mut seen = HashSet::from([start]);
    let mut line = VecDeque::from([start]);
    while let Some(at) = line.pop_front() {
      for d in Direction::HORIZONTAL {
        if let Some(next) = self.step(at, d) {
          if seen.insert(next) {
            line.push_back(next);
          }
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
  use std::collections::BTreeMap;

  use haiku_content::RockKind;
  use haiku_core::{EndGate, Vec3};
  use haiku_world::ShipStock;

  use super::*;
  use crate::town_plan::TownPlan;

  #[test]
  fn r642_the_town_is_the_plan_of_the_design_cell_for_cell() {
    let cells = TownPlan::get().cells();
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, role) in cells {
      *counts.entry(name_of(*role)).or_default() += 1;
    }
    let counts: Vec<(&str, usize)> = counts.into_iter().collect();
    assert_eq!(counts, COUNTS);
    assert_eq!(port_hash(cells), PORT_HASH);
  }

  #[test]
  fn r642_the_harbour_of_before_loses_nothing_but_bare_ground() {
    let c = Content::get();
    let harbour = Harbour::of(SEED);
    let (plan, town) = (HarbourPlan::of(harbour), HarbourTown::of(harbour));
    let stone = BlockKind::Rock(RockKind::EndStone);
    let mut before: HashMap<BlockPos, BlockStateId> = HashMap::new();
    for chunk in plan.chunks().positions() {
      for (at, state, _) in plan.cells_in(chunk, c) {
        before.insert(at, state);
      }
    }
    let mut floors = 0;
    for chunk in town.chunks().positions() {
      for (at, state, _) in town.cells_in(chunk, c) {
        let Some(&old) = before.get(&at) else {
          continue;
        };
        let kind = c.blocks.kind_of(old);
        assert_eq!(kind, stone, "{at:?} was more than bare ground");
        assert_eq!(at.y, Harbour::TOP, "{at:?} is under the ground");
        assert_ne!(state, BlockStateId::AIR, "a hole at {at:?}");
        floors += 1;
      }
    }
    assert!(floors > 2_000, "only {floors} cells of floor and way");
  }

  #[test]
  fn r642_each_cell_of_the_town_comes_once_and_in_its_chunk() {
    let c = Content::get();
    let town = HarbourTown::of_seed(SEED);
    let mut seen: HashSet<BlockPos> = HashSet::new();
    for chunk in town.chunks().positions() {
      let mut layer = i32::MIN;
      for (at, _, _) in town.cells_in(chunk, c) {
        assert_eq!(at.chunk(), chunk, "{at:?} belongs to another chunk");
        assert!(at.y >= layer, "{at:?} comes after a higher cell");
        layer = at.y;
        assert!(seen.insert(at), "{at:?} came twice");
      }
    }
    // All that is drawn but the nine cells of the old gate, and the rock of
    // the moles that nothing was drawn over.
    let drawn = TownPlan::get().cells().len();
    assert_eq!(seen.len(), drawn - 9 + MOLES, "no cell is lost");
    for pos in town.chunks().grown(1).positions() {
      if !town.chunks().contains(pos) {
        assert!(town.cells_in(pos, c).is_empty(), "{pos:?} beside it");
      }
    }
  }

  #[test]
  fn r642_every_place_of_the_town_is_reached_on_foot_from_the_cloth() {
    let built = Built::new();
    let reached = built.walk(built.town.cloth());
    for (name, cell) in PLACES {
      assert!(reached.contains(&built.at(cell)), "{name} at {cell:?}");
    }
    for place in 0..3 {
      let (feet, yaw) = built.town.arrival(place);
      assert!(reached.contains(&feet), "before the gate in place {place}");
      assert_eq!(Direction::from_yaw(yaw), Direction::South);
    }
    // The gate has its nine cells, and one can stand before the log.
    let c = Content::get();
    let gate = built.town.gate(EndGate::Home, 0, c);
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    let cells = gate.iter().filter(|(_, state)| *state == portal);
    assert_eq!(cells.count(), 9);
    let west = built.town.log().add(-1, 0, 0);
    assert!(reached.contains(&west), "the one who reads the log");
  }

  #[test]
  fn r642_every_stair_has_room_at_both_ends_and_over_its_steps() {
    // The owner has asked for this four times. Every row of every flight has
    // five free cells on the level before its foot and behind its head, and
    // four cells of air over each step.
    let built = Built::new();
    let plan = TownPlan::get();
    let (ends, over) = ROOM;
    let mut steps = 0;
    for &(cell, role) in plan.cells() {
      let Some(way) = rise_of(role) else {
        continue;
      };
      steps += 1;
      let at = built.at(cell);
      assert!(built.rises(at, way), "{cell:?} rises toward {way:?}");
      for up in 1..=over {
        assert!(built.is_free(at.add(0, up, 0)), "{up} over {cell:?}");
      }
      let (dx, _, dz) = way.offset();
      let step = |n: i32| [cell[0] + n * dx, cell[1] + n, cell[2] + n * dz];
      if plan.role(step(-1)) != Some(role) {
        for n in 1..=ends {
          let foot = at.add(-n * dx, 0, -n * dz);
          assert!(built.stands(foot), "{n} before the foot {cell:?}");
        }
      }
      if plan.role(step(1)) != Some(role) {
        for n in 1..=ends {
          let head = at.add(n * dx, 1, n * dz);
          assert!(built.stands(head), "{n} behind the head {cell:?}");
        }
      }
    }
    assert_eq!(steps, STEPS, "all of them were looked at");
  }

  #[test]
  fn r642_what_hangs_in_the_town_hangs_from_something() {
    let plan = TownPlan::get();
    let is_hung = |cell: [i32; 3]| {
      matches!(plan.role(cell), Some(TownRole::Chain | TownRole::Lamp))
    };
    let (mut chains, mut lamps) = (0, 0);
    for &([x, y, z], role) in plan.cells() {
      // A lamp of the lighthouse is a part of the column in its middle.
      let below = plan.role([x, y - 1, z]);
      let free = matches!(below, Some(TownRole::Air | TownRole::Chain));
      if role == TownRole::Chain {
        chains += 1;
        let mut up = y + 1;
        while is_hung([x, up, z]) {
          up += 1;
        }
        let over = plan.role([x, up, z]);
        let holds = over.is_some_and(TownRole::is_full);
        assert!(holds, "{over:?} over the chain at {x} {y} {z}");
      } else if role == TownRole::Lamp && free {
        lamps += 1;
        let over = plan.role([x, y + 1, z]);
        assert_eq!(over, Some(TownRole::Chain), "the lamp at {x} {y} {z}");
      }
    }
    assert_eq!((chains, lamps), (102, 16));
  }

  #[test]
  fn r642_the_lots_lie_apart_and_hold_all_but_ways_and_gates() {
    let c = Content::get();
    let town = HarbourTown::of_seed(SEED);
    let last = HarbourTown::LOTS - 1;
    assert_eq!(last, 17);
    assert_eq!(town.lot(last), None, "the ways have no box");
    let areas: Vec<_> = (0..last).filter_map(|n| town.lot(n)).collect();
    assert_eq!(areas.len(), last);
    for (n, area) in areas.iter().enumerate() {
      for other in &areas[..n] {
        assert!(!area.intersects(other), "{area:?} and {other:?}");
      }
    }
    let gates: HashSet<BlockPos> = [EndGate::Home, EndGate::Old]
      .into_iter()
      .flat_map(|gate| town.gate(gate, 0, c))
      .map(|(at, _)| at)
      .collect();
    let mut held = [0; HarbourTown::LOTS];
    for chunk in town.chunks().positions() {
      for (at, state, _) in town.cells_in(chunk, c) {
        let lot = town.lot_of(at);
        held[lot] += 1;
        if lot == last && !gates.contains(&at) {
          let kind = c.blocks.kind_of(state);
          let bricks = BlockKind::Rock(RockKind::EndStoneBricks);
          let way = kind == bricks && at.y == Harbour::TOP;
          let post = matches!(
            kind,
            BlockKind::RockWall(_) | BlockKind::Lantern
          );
          assert!(way || post, "{kind:?} at {at:?} is in no lot");
        }
      }
    }
    assert!(held.iter().all(|&n| n > 0), "an empty lot: {held:?}");
    // The named places lie in the lots that the design has them in.
    for (at, lot) in [
      (town.light(), 0),
      (town.twelfth_candle(), 3),
      (town.cloth(), 4),
      (town.egg(), 4),
      (town.log(), 5),
      (town.bell(), 15),
    ] {
      assert_eq!(town.lot_of(at), lot, "{at:?}");
    }
  }

  #[test]
  fn r642_the_other_places_of_the_gates_are_bare_ground() {
    let c = Content::get();
    let built = Built::new();
    for gate in [EndGate::Home, EndGate::Old] {
      for place in 1..3 {
        for (at, _) in built.town.gate(gate, place, c) {
          let ground = BlockPos::new(at.x, Harbour::TOP, at.z);
          assert_eq!(built.top(ground), 1.0, "{gate:?} {place}: {at:?}");
          for up in 1..=5 {
            let over = ground.add(0, up, 0);
            let state = built.state(over);
            assert_eq!(state, BlockStateId::AIR, "{gate:?}: {over:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r642_each_stock_of_the_town_lies_once_in_its_container() {
    let c = Content::get();
    let town = HarbourTown::of_seed(SEED);
    let mut found = Vec::new();
    for chunk in town.chunks().positions() {
      for (at, state, stock) in town.cells_in(chunk, c) {
        let Some(stock) = stock else {
          continue;
        };
        let want = match stock {
          ShipStock::LoftChest | ShipStock::CottageChest => BlockKind::Chest,
          ShipStock::HarbourLog => BlockKind::Lectern,
          _ => BlockKind::Barrel,
        };
        assert_eq!(c.blocks.kind_of(state), want, "{stock:?} at {at:?}");
        assert!(!found.contains(&stock), "{stock:?} twice");
        found.push(stock);
      }
    }
    assert_eq!(found.len(), 6, "{found:?}");
  }

  #[test]
  fn r642_the_lamps_sleep_and_the_great_light_comes_first() {
    let c = Content::get();
    let built = Built::new();
    let lamps = built.town.sleeping_lamps();
    assert_eq!(lamps.len(), 57);
    assert_eq!(lamps[0], built.town.light());
    for at in &lamps {
      let state = built.state(*at);
      assert_eq!(c.blocks.kind_of(state), BlockKind::ShipLamp, "{at:?}");
      assert_eq!(c.blocks.value(state, PropertyKey::Lit), Some(0));
    }
    // Its 27 cells before any other.
    let light = built.town.light();
    let near = |at: &BlockPos| at.distance_sq(light) <= 3;
    assert!(lamps[..27].iter().all(near));
    assert!(!lamps[27..].iter().any(near));
    // The candle of the twelfth stone is out, and eleven others burn there.
    let candle = built.state(built.town.twelfth_candle());
    assert_eq!(c.blocks.kind_of(candle), BlockKind::Candle);
    assert_eq!(c.blocks.value(candle, PropertyKey::Lit), Some(0));
  }

  #[test]
  fn r642_the_place_of_the_egg_is_bare_and_in_free_sight_of_the_cloth() {
    let built = Built::new();
    let egg = built.town.egg();
    assert_eq!(built.state(egg), BlockStateId::AIR, "it waits for her");
    assert_eq!(built.top(egg.add(0, -1, 0)), 1.0, "a post carries it");
    // From his eye over the middle of the cloth to the middle of the egg.
    let feet = built.town.cloth();
    let eye = feet.center() + Vec3::new(0.0, 1.12, 0.0);
    let way = egg.center() - eye;
    for part in 0..200 {
      let at = eye + way * (f64::from(part) / 200.0);
      let cell = BlockPos::containing(at);
      assert_eq!(built.state(cell), BlockStateId::AIR, "{cell:?}");
    }
    assert!(way.length() < 13.0);
  }
}
