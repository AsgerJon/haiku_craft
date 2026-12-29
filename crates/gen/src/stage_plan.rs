//! StagePlan: the stage of the dragon, high over the harbour: an island with
//! two bays, the stump on which one arrives, the gates behind it and four
//! towers of 120 layers (docs/dragon_design.md, 4, 5 and 14.3; R643).
//!
//! The owner asked for towers "far larger" than the ones he knew, for
//! crystals at the full height of the world, and for Endermen that run over
//! the edge before his eyes. The stage hangs from layer 158 to layer 319 of
//! the End, over the harbour, which ends at layer 127. Its blocks are the
//! same in every world (`stage_book.rs`), only its place goes by the seed.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{BTreeMap, HashMap};

use haiku_content::{BlockKind, BlockStateId, Content, RockKind};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, EndGate, TowerLook, Vec3,
  CHUNK_WIDTH, SECTION_SIZE,
};
use haiku_world::{Section, ShipStock};

use crate::harbour::Harbour;
use crate::placed_cells::from_above;
use crate::stage_book::StageBook;
use crate::stage_island::{
  shore, BARRELS, GATES, STUMP, STUMP_SIZE, TOP,
};
use crate::tower_site::{tower_near, TowerSite};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks beyond `REACH` in which one is still at the stage (APPROX,
/// R643).
const ROUND_IT: i32 = 20;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The stage of one world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StagePlan {
  /// The chunk whose low corner is the middle.
  corner: ChunkPos,
}

/// A cell with what was in it and what is in it.
type Change = (BlockPos, BlockStateId, BlockStateId);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The place of a block in the sections of a lid: which section, and which
/// cell of it.
fn place_in_lid(at: BlockPos) -> (usize, usize) {
  let section = (at.y / SECTION_SIZE) as usize - StagePlan::LID;
  (section, at.local_index())
}

impl StagePlan {
  /// The top layer of the island.
  pub const TOP: i32 = TOP;

  /// The lowest section that belongs to the stage, counted from the bottom
  /// of the world. Everything from here up is the stage's.
  pub const LID: usize = 9;

  /// No rock lies further from the middle than this, in blocks.
  pub const REACH: i32 = 145;

  /// The stage of the world with `seed`.
  ///
  /// # Panics
  ///
  /// When that world has no place for a harbour (see `Harbour::of`).
  pub fn of_seed(seed: i64) -> StagePlan {
    StagePlan::over(&Harbour::of(seed))
  }

  /// The stage over `harbour`: its middle is the corner of four chunks that
  /// lies nearest to the middle of the harbour, 8 blocks off at most, so
  /// that its chunks are the same in every world.
  pub(crate) fn over(harbour: &Harbour) -> StagePlan {
    let half = CHUNK_WIDTH / 2;
    StagePlan {
      corner: harbour.centre().add(half, 0, half).chunk(),
    }
  }

  /// The middle of the stage, one cell over its ground.
  pub fn middle(&self) -> BlockPos {
    self.in_the_land(BlockPos::new(0, TOP + 1, 0))
  }

  /// Where the feet of one are who comes through the portal.
  pub fn arrival(&self) -> BlockPos {
    let (x, z) = STUMP;
    self.middle().add(x, STUMP_SIZE.1, z)
  }

  /// Whether one whose feet are in `feet` stands on the 9 by 9 of Obsidian
  /// on which one arrives.
  pub fn is_platform(&self, feet: BlockPos) -> bool {
    let (at, half) = (self.arrival(), STUMP_SIZE.0);
    feet.y == at.y
      && (feet.x - at.x).abs() <= half
      && (feet.z - at.z).abs() <= half
  }

  /// Whether the place `at` belongs to the stage: from its lowest section up
  /// and within `REACH` and 20 blocks of its middle.
  pub fn holds(&self, at: Vec3) -> bool {
    let low = StagePlan::LID as i32 * SECTION_SIZE;
    let (x, z) = self.off_the_middle(at.x, at.z);
    let across = f64::from(StagePlan::REACH + ROUND_IT);
    at.y >= f64::from(low) && x.hypot(z) <= across
  }

  /// The 323 chunks that hold rock or that a lamp on it can reach. The
  /// stage has a lid for each of them and for no other.
  pub fn chunks(&self) -> Vec<ChunkPos> {
    let reached = StageBook::get().reached().iter();
    reached
      .map(|at| ChunkPos::new(at.x + self.corner.x, at.z + self.corner.z))
      .collect()
  }

  /// The feet of one who stands on the rock of the island in the column
  /// (`x`, `z`), or `None` beside the island. What stands on the rock is not
  /// asked for.
  pub fn ground(&self, x: i32, z: i32) -> Option<i32> {
    let at = self.seen_from_the_middle(BlockPos::new(x, TOP, z));
    let rock = StageBook::get().rock_at(at.x, at.z);
    rock.map(|(_, high)| high + 1)
  }

  /// The blocks from the place (`x`, `z`) to the edge of the island, the
  /// edge of a bay too; below 0 beside the island.
  pub fn to_rim(&self, x: f64, z: f64) -> f64 {
    let (x, z) = self.off_the_middle(x, z);
    shore(x, z)
  }

  /// The nine cells of End Portal of `gate`, by z and then by x, whether it
  /// is open or not. They lie in the floor (R673).
  pub fn gate(&self, gate: EndGate) -> [BlockPos; 9] {
    let (x, z) = match gate {
      EndGate::Home => GATES[0],
      EndGate::Old => GATES[1],
      EndGate::Harbour => GATES[2],
    };
    let at = self.middle().add(x, -1, z);
    [0, 1, 2, 3, 4, 5, 6, 7, 8]
      .map(|i: i32| at.add(i % 3 - 1, 0, i / 3 - 1))
  }

  /// The place of a tower: 0 the Archive, 1 the Fork, 2 the Garden, 3 the
  /// Stack.
  ///
  /// # Panics
  ///
  /// When the stage has no such tower.
  pub fn tower(&self, tower: usize) -> TowerSite {
    TowerSite::of(tower, self.middle().add(0, -1, 0))
  }

  /// The tower that has stones or rubble in `chunk`, if there is one.
  pub fn tower_of(&self, chunk: ChunkPos) -> Option<usize> {
    tower_near(self.chunk_from_the_middle(chunk))
  }

  /// The 11 sections of `chunk` from `LID` up, or `None` where the stage
  /// does not reach. `look` is that of the tower in the chunk. `gates` says
  /// whether the old gate and the gate to the harbour have their portal
  /// cells. The light is the caller's.
  pub fn lid(
    &self,
    chunk: ChunkPos,
    look: TowerLook,
    gates: (bool, bool),
    c: &Content,
  ) -> Option<Vec<Section>> {
    let book = StageBook::get();
    let chunk = self.chunk_from_the_middle(chunk);
    if !book.reached().contains(&chunk) {
      return None;
    }
    let count = DimensionHeights::END.section_count();
    let mut lid: Vec<Section> =
      (StagePlan::LID..count).map(|_| Section::empty(0)).collect();
    let stone = BlockKind::Rock(RockKind::EndStone);
    let stone = c.blocks.default_state(stone);
    let row = CHUNK_WIDTH as usize;
    for (place, rock) in book.rock_in(chunk).iter().enumerate() {
      let Some((low, high)) = *rock else {
        continue;
      };
      let (lx, lz) = (place % row, place / row);
      for y in low..=high {
        let at = chunk.block(lx as u8, y, lz as u8);
        let (section, cell) = place_in_lid(at);
        lid[section].set(cell, stone, c);
      }
    }
    let mut cells = match tower_near(chunk) {
      Some(number) => book.tower(number).cells_in(chunk, look),
      None => Vec::new(),
    };
    // What stands on the island takes the place of the rubble of a tower.
    cells.extend_from_slice(book.dress().in_chunk(chunk));
    for (gate, open) in book.gates().iter().zip([gates.0, gates.1]) {
      if open {
        cells.extend_from_slice(gate.in_chunk(chunk));
      }
    }
    for (at, state) in cells {
      let (section, cell) = place_in_lid(at);
      lid[section].set(cell, state, c);
    }
    Some(lid)
  }

  /// The cells of `chunk` that differ between two looks of its tower, from
  /// above: where, what was there, what is.
  ///
  /// Who writes them compares the kind of what is there with that of what
  /// was, and never the states: lamps go out, rails join anew, doors and
  /// barrels open.
  pub fn changes(
    &self,
    chunk: ChunkPos,
    from: TowerLook,
    to: TowerLook,
    c: &Content,
  ) -> Vec<(BlockPos, BlockStateId, BlockStateId)> {
    let chunk = self.chunk_from_the_middle(chunk);
    let Some(number) = tower_near(chunk) else {
      return Vec::new();
    };
    let book = StageBook::get();
    let tower = book.tower(number);
    let was = tower.cells_in(chunk, from);
    let is: HashMap<BlockPos, BlockStateId> =
      tower.cells_in(chunk, to).into_iter().collect();
    let bare = |at: BlockPos| book.bare(at, c);
    let mut changes: BTreeMap<_, Change> = BTreeMap::new();
    for (&at, &now) in &is {
      changes.insert(from_above(at), (at, bare(at), now));
    }
    for (at, then) in was {
      let now = is.get(&at).copied().unwrap_or_else(|| bare(at));
      changes.insert(from_above(at), (at, then, now));
    }
    changes
      .into_values()
      .filter(|&(at, then, now)| {
        then != now && book.dress().at(at).is_none()
      })
      .map(|(at, then, now)| (self.in_the_land(at), then, now))
      .collect()
  }

  /// Whether the plan has a block of `kind` in `cell` in any of its looks,
  /// the gates open or not. What is no such cell is the player's.
  pub fn owns(&self, cell: BlockPos, kind: BlockKind) -> bool {
    let (book, content) = (StageBook::get(), Content::get());
    let at = self.seen_from_the_middle(cell);
    let is_it =
      |state: BlockStateId| content.blocks.kind_of(state) == kind;
    if let Some(state) = book.dress().at(at) {
      return is_it(state);
    }
    if book.gates().iter().filter_map(|cells| cells.at(at)).any(is_it) {
      return true;
    }
    let looks = match tower_near(at.chunk()) {
      Some(number) => book.tower(number).ever_in(at),
      None => [None; 3],
    };
    // Where a look has nothing of the tower one sees the rock.
    let bare = book.bare(at, content);
    looks.into_iter().any(|look| match look {
      Some(state) => is_it(state),
      None => bare != BlockStateId::AIR && is_it(bare),
    })
  }

  /// The containers in `chunk` that hold something at first, with what it
  /// is. Those of a tower stand only as long as it is whole.
  pub fn stocks_in(&self, chunk: ChunkPos) -> Vec<(BlockPos, ShipStock)> {
    let mut stocks = BARRELS
      .map(|(x, z)| (BlockPos::new(x, TOP + 1, z), ShipStock::Quiver))
      .to_vec();
    for tower in StageBook::get().towers() {
      stocks.extend_from_slice(tower.stocks());
    }
    stocks
      .into_iter()
      .map(|(at, stock)| (self.in_the_land(at), stock))
      .filter(|(at, _)| at.chunk() == chunk)
      .collect()
  }

  /// The place (`x`, `z`) of the land, counted from the middle.
  fn off_the_middle(&self, x: f64, z: f64) -> (f64, f64) {
    let middle = self.middle();
    (x - f64::from(middle.x), z - f64::from(middle.z))
  }

  /// The cell `at` of the land, counted from the middle.
  fn seen_from_the_middle(&self, at: BlockPos) -> BlockPos {
    let (x, z) = (self.corner.min_block_x(), self.corner.min_block_z());
    at.add(-x, 0, -z)
  }

  /// The cell of the land that is `at` when counted from the middle.
  fn in_the_land(&self, at: BlockPos) -> BlockPos {
    at.add(self.corner.min_block_x(), 0, self.corner.min_block_z())
  }

  /// The chunk `chunk` of the land, counted from the middle.
  fn chunk_from_the_middle(&self, chunk: ChunkPos) -> ChunkPos {
    ChunkPos::new(chunk.x - self.corner.x, chunk.z - self.corner.z)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{DyeColor, PropertyKey};

  use super::*;

  /// The seed of the worlds of these tests.
  const SEED: i64 = 7;

  /// The looks that these tests go through: whole, blown up, struck at two
  /// sixths, at the four others, and all that is left at the end.
  fn looks() -> [TowerLook; 5] {
    let blown = |struck| TowerLook {
      blown: true,
      struck,
    };
    [
      TowerLook::default(),
      blown(0),
      blown(0b10_0100),
      blown(0b01_1011),
      TowerLook::RUIN,
    ]
  }

  /// The block in `at`, a cell of `chunk`, in the lid of that chunk.
  fn in_lid(lid: &[Section], at: BlockPos) -> BlockStateId {
    let (section, cell) = place_in_lid(at);
    lid[section].get(cell)
  }

  /// The chunks that can hold a stone of the tower `number`.
  fn chunks_of(plan: &StagePlan, number: usize) -> Vec<ChunkPos> {
    let chunks = plan.chunks().into_iter();
    chunks
      .filter(|&chunk| plan.tower_of(chunk) == Some(number))
      .collect()
  }

  #[test]
  fn r643_the_middle_is_the_corner_of_chunks_nearest_to_the_harbour() {
    for seed in 0..20 {
      let plan = StagePlan::of_seed(seed);
      let (middle, centre) = (plan.middle(), Harbour::of(seed).centre());
      assert_eq!(middle.y, 200);
      assert_eq!((middle.x % 16, middle.z % 16), (0, 0), "seed {seed}");
      let (dx, dz) = (middle.x - centre.x, middle.z - centre.z);
      assert!(dx.abs() <= 8 && dz.abs() <= 8, "seed {seed}: {dx} {dz}");
      assert_eq!(plan.arrival(), middle.add(0, 8, 118));
    }
  }

  #[test]
  fn r643_the_stage_says_who_is_on_it() {
    let plan = StagePlan::of_seed(SEED);
    let at = |x: i32, y: i32, z: i32| plan.middle().add(x, y - 200, z);
    assert!(plan.is_platform(at(4, 208, 114)));
    assert!(!plan.is_platform(at(5, 208, 114)));
    assert!(!plan.is_platform(at(0, 207, 118)));
    assert!(plan.holds(at(0, 144, 0).center()));
    assert!(!plan.holds(at(0, 143, 0).center()), "the harbour's");
    assert!(plan.holds(at(160, 250, 0).center()));
    assert!(!plan.holds(at(120, 250, 120).center()), "too far out");
    // The ground, a hill, a bay and the void.
    let ground = |x: i32, z: i32| {
      let column = at(x, 0, z);
      plan.ground(column.x, column.z)
    };
    assert_eq!(ground(0, 0), Some(200));
    assert_eq!(ground(4, -112), Some(212));
    assert_eq!(ground(52, 116), None, "a bay");
    assert_eq!(ground(300, 0), None);
    let rim = |x: i32, z: i32| {
      let column = at(x, 0, z);
      plan.to_rim(f64::from(column.x), f64::from(column.z))
    };
    assert!((rim(0, 118) - 19.087_231).abs() < 1e-5);
    assert_eq!(rim(-52, 116), -28.0, "the middle of a bay");
  }

  #[test]
  fn r643_a_lid_holds_every_block_of_its_chunk_and_no_other() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    let open = (true, true);
    let (mut blocks, mut rods, mut lowest) = (0, 0, i32::MAX);
    let (mut portals, mut panes) = (Vec::new(), Vec::new());
    for chunk in plan.chunks() {
      let lid = plan
        .lid(chunk, TowerLook::default(), open, c)
        .expect("a chunk of the stage has a lid");
      assert_eq!(lid.len(), 11);
      for (section, y0) in lid.iter().zip((144..).step_by(16)) {
        for cell in 0..4_096 {
          let state = section.get(cell);
          if state == BlockStateId::AIR {
            continue;
          }
          blocks += 1;
          let y = y0 + (cell >> 8) as i32;
          lowest = lowest.min(y);
          let (lx, lz) = (cell as u8 & 15, (cell >> 4) as u8 & 15);
          match c.blocks.kind_of(state) {
            BlockKind::EndRod => rods += 1,
            BlockKind::EndPortal => portals.push(chunk.block(lx, y, lz)),
            BlockKind::StainedGlass(DyeColor::Magenta) => {
              panes.push(chunk.block(lx, y, lz));
            }
            _ => {}
          }
        }
      }
    }
    assert_eq!(lowest, 158, "nothing hangs lower");
    // Worked out by the program: 1,073,288 blocks of rock; those of the four
    // towers, 49 of each in the place of rock; and 4,009 of what stands on
    // the island, 2,199 in the place of rock.
    let towers = 18_121 + 20_235 + 14_920 + 17_188 - 4 * 49;
    assert_eq!(blocks, 1_073_288 + towers + 4_009 - 2_199);
    assert_eq!(rods, 32 + 14 + 4 + 6 + 14);
    // Nobody leaves the End by a step while he looks up at her: all gates
    // stand behind the arrival.
    assert_eq!(portals.len(), 27);
    for at in portals {
      let (dx, dz) = (at.x - plan.middle().x, at.z - plan.middle().z);
      let away = f64::from(dx).hypot(f64::from(dz));
      assert!(away >= 100.0, "a portal {away} blocks from the middle");
    }
    // The brittle glass is under the crystals and nowhere else, and there
    // is room for each of them.
    assert_eq!(panes.len(), 4 * 25);
    let sites = [0, 1, 2, 3].map(|number| plan.tower(number));
    for at in panes {
      assert!(sites.iter().any(|site| site.glass().contains(at)), "{at:?}");
    }
    for site in sites {
      for at in site.crystal().cells() {
        let lid = plan
          .lid(at.chunk(), TowerLook::default(), open, c)
          .expect("a chunk of a tower");
        assert_eq!(in_lid(&lid, at), BlockStateId::AIR, "{at:?}");
      }
    }
    let beside = ChunkPos::new(plan.middle().x / 16 + 12, 0);
    assert_eq!(plan.lid(beside, TowerLook::default(), open, c), None);
  }

  #[test]
  fn r643_changes_lead_from_one_lid_to_the_other_from_above() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    let gates = (false, true);
    for number in 0..4 {
      let mut changed = 0;
      for chunk in chunks_of(&plan, number) {
        let lids = looks().map(|look| {
          let lid = plan.lid(chunk, look, gates, c);
          (look, lid.expect("a chunk of a tower"))
        });
        for (from, before) in &lids {
          for (to, after) in &lids {
            let mut before = before.clone();
            let changes = plan.changes(chunk, *from, *to, c);
            let mut layer = i32::MAX;
            for (at, was, is) in changes {
              assert_eq!(at.chunk(), chunk);
              assert!(at.y <= layer, "{at:?} comes after a lower cell");
              layer = at.y;
              assert_ne!(was, is, "{at:?} does not change");
              assert_eq!(in_lid(&before, at), was, "{at:?}");
              let (section, cell) = place_in_lid(at);
              before[section].set(cell, is, c);
              changed += 1;
            }
            assert!(before == *after, "{chunk:?}: {from:?} to {to:?}");
          }
        }
      }
      assert!(changed > 0, "the tower {number} never changes");
    }
    // A chunk without a tower has nothing to change.
    let quiet = plan.middle().add(0, 0, 100).chunk();
    let [whole, .., ruin] = looks();
    assert!(plan.changes(quiet, whole, ruin, c).is_empty());
  }

  #[test]
  fn r643_the_plan_owns_every_block_of_every_look() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    for number in 0..4 {
      for chunk in chunks_of(&plan, number) {
        for look in looks() {
          let lid = plan
            .lid(chunk, look, (true, true), c)
            .expect("a chunk of a tower");
          let low = chunk.block(0, 144, 0);
          for (i, section) in (0..).zip(&lid) {
            for cell in 0..4_096_i32 {
              let state = section.get(cell as usize);
              if state != BlockStateId::AIR {
                let y = 16 * i + (cell >> 8);
                let at = low.add(cell & 15, y, (cell >> 4) & 15);
                let kind = c.blocks.kind_of(state);
                assert!(plan.owns(at, kind), "{at:?} {kind:?}");
              }
            }
          }
        }
      }
    }
    // A lamp that has gone out is still the plan's, and what it never had
    // is not.
    let floor = plan.tower(0).floor();
    let lamp = floor.add(5, 8, 0);
    assert!(plan.owns(lamp, BlockKind::ShipLamp));
    assert!(!plan.owns(lamp, BlockKind::CraftingTable));
    assert!(plan.owns(floor, BlockKind::Obsidian));
    assert!(!plan.owns(floor.add(0, 4, 0), BlockKind::Obsidian), "air");
    for gate in [EndGate::Home, EndGate::Old, EndGate::Harbour] {
      for cell in plan.gate(gate) {
        assert!(plan.owns(cell, BlockKind::EndPortal), "{gate:?}");
        assert!(!plan.owns(cell, BlockKind::CryingObsidian), "{gate:?}");
      }
    }
    let stone = BlockKind::Rock(RockKind::EndStone);
    let rock = plan.middle().add(40, -1, 0);
    assert!(plan.owns(rock, stone));
    assert!(!plan.owns(rock.add(0, 1, 0), stone), "over the ground");
  }

  #[test]
  fn r643_two_gates_are_open_only_when_they_are_asked_for() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    let shut_or_open =
      [(false, false), (true, false), (false, true), (true, true)];
    for gates in shut_or_open {
      for (gate, open) in [
        (EndGate::Home, true),
        (EndGate::Old, gates.0),
        (EndGate::Harbour, gates.1),
      ] {
        for cell in plan.gate(gate) {
          let lid = plan
            .lid(cell.chunk(), TowerLook::default(), gates, c)
            .expect("the gates stand on the island");
          let there = in_lid(&lid, cell) == portal;
          assert_eq!(there, open, "{gate:?} {gates:?}");
        }
      }
    }
  }

  #[test]
  fn r643_the_lamps_of_a_tower_are_listed_as_the_crystal_passes_them() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    for (number, count) in [(0, 132), (1, 172), (2, 52), (3, 52)] {
      let site = plan.tower(number);
      let (floor, lamps) = (site.floor(), site.lamps());
      assert_eq!(lamps.len(), count, "the tower {number}");
      let sorted = lamps.windows(2).all(|two| two[0].0 >= two[1].0);
      assert!(sorted, "from above");
      let lids: HashMap<ChunkPos, Vec<Section>> = site
        .chunks()
        .into_iter()
        .map(|chunk| {
          let look = TowerLook::default();
          let lid = plan.lid(chunk, look, (false, false), c);
          (chunk, lid.expect("a chunk of a tower"))
        })
        .collect();
      for &(layer, [x, y, z]) in lamps {
        let at = floor.add(x, y, z);
        assert_eq!(at.y, layer);
        assert!(layer > 199 + 12, "those of the hall stay lit");
        let state = in_lid(&lids[&at.chunk()], at);
        assert_eq!(c.blocks.kind_of(state), BlockKind::ShipLamp);
        assert_eq!(c.blocks.value(state, PropertyKey::Lit), Some(1));
      }
    }
  }

  #[test]
  fn r643_each_stock_of_the_stage_lies_in_a_container_that_can_hold_it() {
    let plan = StagePlan::of_seed(SEED);
    let c = Content::get();
    let mut found = Vec::new();
    for chunk in plan.chunks() {
      for (at, stock) in plan.stocks_in(chunk) {
        assert_eq!(at.chunk(), chunk, "{stock:?}");
        let lid = plan
          .lid(chunk, TowerLook::default(), (false, false), c)
          .expect("a chunk of the stage has a lid");
        let kind = c.blocks.kind_of(in_lid(&lid, at));
        let want = match stock {
          ShipStock::Quiver => BlockKind::Barrel,
          ShipStock::OilLeft | ShipStock::OilRight => BlockKind::Chest,
          _ => BlockKind::Lectern,
        };
        assert_eq!(kind, want, "{stock:?} at {at:?}");
        found.push((stock, at));
      }
    }
    let at = |x: i32, h: i32, z: i32| plan.middle().add(x, h - 1, z);
    for stock in [
      (ShipStock::Quiver, at(5, 1, 113)),
      (ShipStock::Quiver, at(3, 1, 17)),
      (ShipStock::Tally, at(-64, 69, -69)),
      (ShipStock::HouseRule, at(64, 93, 71)),
      (ShipStock::HouseRule, at(-67, 93, 56)),
      // As one stands before them, with the wall in the west.
      (ShipStock::OilLeft, at(-75, 53, 71)),
      (ShipStock::OilRight, at(-75, 53, 70)),
    ] {
      assert!(found.contains(&stock), "{stock:?}");
    }
    assert_eq!(found.len(), 7);
  }

  #[test]
  fn r643_the_plan_is_the_same_in_any_order_of_chunks() {
    let c = Content::get();
    let plan = StagePlan::of_seed(SEED);
    let chunks = plan.chunks();
    assert_eq!(chunks.len(), 323);
    let lid = |&chunk: &ChunkPos| {
      let look = TowerLook::RUIN;
      let lid = plan.lid(chunk, look, (false, true), c);
      (chunk, lid.expect("a chunk of the stage has a lid"))
    };
    let forward: Vec<_> = chunks.iter().map(lid).collect();
    let mut backward: Vec<_> = chunks.iter().rev().map(lid).collect();
    backward.reverse();
    for (one, other) in forward.iter().zip(&backward) {
      assert!(one == other, "{:?}", one.0);
    }
    // Another world has the same stage in another place.
    let there = StagePlan::of_seed(SEED + 1);
    let (from, to) = (plan.middle().chunk(), there.middle().chunk());
    assert_ne!(from, to, "two harbours");
    for (chunk, lid) in &forward {
      let at =
        ChunkPos::new(chunk.x + to.x - from.x, chunk.z + to.z - from.z);
      let other = there.lid(at, TowerLook::RUIN, (false, true), c);
      assert!(other.as_ref() == Some(lid), "{at:?}");
    }
  }

  #[test]
  fn r643_no_tower_stands_in_the_way_of_another() {
    let plan = StagePlan::of_seed(SEED);
    for number in 0..4 {
      let site = plan.tower(number);
      for chunk in site.chunks() {
        assert_eq!(plan.tower_of(chunk), Some(number));
      }
      assert_eq!(chunks_of(&plan, number).len(), 13, "with its rubble");
    }
    assert_eq!(plan.tower_of(plan.middle().chunk()), None);
  }
}
