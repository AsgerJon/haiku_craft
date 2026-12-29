//! StrongholdCells: the cells of a plan that the record and the fights
//! change, and what they are written as (stronghold design 8.4, 11.1;
//! R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, BlockStateId, Content, PropertyKey};
use haiku_core::{Aabb, BlockPos, ChunkPos, Vec3, CHUNK_WIDTH};
use haiku_gen::{
  crown_cells, CellBox, PlanPart, PointKind, StrongholdPlan,
  StrongholdRole, ARENA_LAMP_SLOTS, CENTRAL_LAMP_SLOTS,
};
use haiku_mobs::NoSpawnZones;
use haiku_save::StrongholdEntry;
use haiku_world::{ChunkStatus, SetBlockFlags, World};

use crate::tally_gate::TallyGate;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The gate, ward and lamp cells of one plan, found once (R534).
///
/// A gate is air at generation, and of tally gates from the first pass on,
/// which the session opens and shuts (`session/tallies.rs`; R697): shut and
/// barred while its arena is fought, and open for whoever comes at any other
/// time; a ward is a Ward block until the record holds the credit of
/// the champion above it and air after; an arena lamp is unlit until its
/// arena is won and lit after (design 8.4, 11.1; R529, R531); a central
/// lamp of an arena is lit whatever the record says, so that the middle
/// of every arena is well lit also in a stronghold that was generated
/// before the central lamps were planned, whose cells are then floor
/// (R544). The cells
/// are read from the plan's boxes and points, so the plan stays the one
/// place that says where they are.
#[derive(Clone, Debug)]
pub struct StrongholdCells {
  /// The gate cells, by `(level, arena)`.
  gates: Vec<((u8, u8), Vec<BlockPos>)>,
  /// The gates themselves, two to an arena, in the order of the way (R697).
  tallies: Vec<TallyGate>,
  /// The ward cells, by the level of the champion whose credit passes.
  wards: Vec<(u8, Vec<BlockPos>)>,
  /// The lamp cells, by `(level, arena)`.
  lamps: Vec<((u8, u8), Vec<BlockPos>)>,
  /// The lamp cells of the central zones, by `(level, arena)`: lit
  /// always (R544).
  central: Vec<((u8, u8), Vec<BlockPos>)>,
  /// The cells over the gates on the side of the arenas, where land of
  /// before R698 has corbels and the crowns of the gates stand now.
  crowns: Vec<BlockPos>,
  /// The walls of the shrine by layer, the top layer first (R538).
  shrine: Vec<Vec<BlockPos>>,
  /// The chunks that the box of the plan reaches into, by x and then
  /// by z (R549). Every cell above lies in one of them, and a chunk of
  /// them that loads is read once for stray Wards.
  chunks: Vec<ChunkPos>,
  /// The box of the plan (R549).
  bounds: CellBox,
  /// The parts of the plan where nothing hostile may stand but the
  /// defenders of a fight: all of them, the arenas too (R670).
  swept: NoSpawnZones,
  /// Air.
  air: BlockStateId,
  /// The Ward.
  ward: BlockStateId,
  /// The lit Warded Lamp.
  lit: BlockStateId,
  /// The unlit Warded Lamp.
  unlit: BlockStateId,
  /// The Warded Deepslate Bricks the shrine's walls are written as
  /// (R538; the writer's `ShrineWall`).
  shrine_wall: BlockStateId,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl StrongholdCells {
  /// The cells of `plan`, written as the blocks of `content`. A
  /// sanctuary plan has none of the three kinds, and only its swept
  /// zones.
  pub fn of(plan: &StrongholdPlan, content: &Content) -> StrongholdCells {
    let b = &content.blocks;
    let lamp = b.default_state(BlockKind::WardedLamp);
    let mut gates: Vec<((u8, u8), Vec<BlockPos>)> = Vec::new();
    let mut wards: Vec<(u8, Vec<BlockPos>)> = Vec::new();
    let mut lamps: Vec<((u8, u8), Vec<BlockPos>)> = Vec::new();
    let mut central: Vec<((u8, u8), Vec<BlockPos>)> = Vec::new();
    for bx in plan.boxes_of(PlanPart::Gate) {
      let cells: Vec<BlockPos> = bx.area.cells().collect();
      add(&mut gates, (bx.level, bx.slot), &cells);
    }
    // A ward box names the level it guards and, as its slot, the level of
    // the champion whose credit passes it (R529).
    for bx in plan.boxes_of(PlanPart::Ward) {
      let cells: Vec<BlockPos> = bx.area.cells().collect();
      add(&mut wards, bx.slot, &cells);
    }
    for p in plan.points_of(PointKind::ArenaLamp) {
      let arena = p.slot / ARENA_LAMP_SLOTS;
      add(&mut lamps, (p.level, arena), &[p.pos]);
    }
    for p in plan.points_of(PointKind::CentralLamp) {
      let arena = p.slot / CENTRAL_LAMP_SLOTS;
      add(&mut central, (p.level, arena), &[p.pos]);
    }
    let shrine = shrine_layers(plan);
    // R549: every chunk of the box is watched, not only those that
    // hold a cell, so that the pass sees each chunk of the box load.
    // APPROX: the pass now wakes for any chunk of the box, which costs
    // less than a second mask of its own would.
    let bounds = plan.bounds();
    let chunks = box_chunks(&bounds);
    let boxes = plan
      .boxes()
      .iter()
      .filter(|b| b.part.is_safe() || b.part.is_arena())
      .map(|b| (b.area.lo, b.area.hi))
      .collect();
    StrongholdCells {
      gates,
      tallies: TallyGate::all_of(plan, content),
      wards,
      lamps,
      central,
      crowns: crown_cells(plan),
      shrine,
      chunks,
      bounds,
      swept: NoSpawnZones::from_boxes(boxes),
      air: BlockStateId::AIR,
      ward: b.default_state(BlockKind::Ward),
      lit: b.with_value(lamp, PropertyKey::Lit, 1),
      unlit: lamp,
      shrine_wall: b.default_state(BlockKind::WardedDeepslateBricks),
    }
  }

  /// How many layers the walls of the shrine have, 5 in a stronghold
  /// and 0 in a sanctuary (R538).
  pub fn shrine_layers(&self) -> u32 {
    u32::try_from(self.shrine.len()).expect("a few layers fit u32")
  }

  /// The wall cells of one layer of the shrine, layer 0 the roof and
  /// the last layer the one that stands on the dais (R538).
  pub fn shrine_cells(&self, layer: u32) -> &[BlockPos] {
    self
      .shrine
      .get(layer as usize)
      .map_or(&[][..], |cells| cells.as_slice())
  }

  /// Writes the walls of the shrine: the first `gone` layers from the
  /// top as air, the others as walls, in the chunks that are `Full`
  /// (design 13.2; R538). Returns how many cells changed.
  ///
  /// # Panics
  ///
  /// When the world refuses a write in a loaded chunk, which it does not.
  pub fn reconcile_shrine(&self, world: &mut World, gone: u32) -> u32 {
    let mut changed = 0;
    for (i, cells) in self.shrine.iter().enumerate() {
      let sunk = u32::try_from(i).expect("a few layers fit u32") < gone;
      let state = if sunk { self.air } else { self.shrine_wall };
      changed += write_all(world, cells, state);
    }
    changed
  }

  /// Whether every wall cell of the shrine lies in a `Full` chunk, so
  /// that a sinking can be seen and written (R538). False when there is
  /// no shrine.
  pub fn shrine_loaded(&self, world: &World) -> bool {
    !self.shrine.is_empty()
      && self.shrine.iter().flatten().all(|p| is_full(world, p.chunk()))
  }

  /// The state the walls of the shrine are written as, for the tests.
  pub fn shrine_state(&self) -> BlockStateId {
    self.shrine_wall
  }

  /// The gate cells of the arena `arena` of `level`, empty when the plan
  /// has no such arena.
  pub fn gate_cells(&self, level: u8, arena: u8) -> &[BlockPos] {
    self
      .gates
      .iter()
      .find(|(key, _)| *key == (level, arena))
      .map_or(&[][..], |(_, cells)| cells.as_slice())
  }

  /// The gates before and behind the arenas, in the order of the way
  /// (R697). None in a sanctuary.
  pub(crate) fn tallies(&self) -> &[TallyGate] {
    &self.tallies
  }

  /// The ward cells that the credit of the champion of `level` passes.
  pub fn ward_cells(&self, credit: u8) -> &[BlockPos] {
    self
      .wards
      .iter()
      .find(|(key, _)| *key == credit)
      .map_or(&[][..], |(_, cells)| cells.as_slice())
  }

  /// The lamp cells of the arena `arena` of `level`.
  pub fn lamp_cells(&self, level: u8, arena: u8) -> &[BlockPos] {
    self
      .lamps
      .iter()
      .find(|(key, _)| *key == (level, arena))
      .map_or(&[][..], |(_, cells)| cells.as_slice())
  }

  /// The central lamp cells of the arena `arena` of `level`: lit
  /// always (R544).
  pub fn central_lamp_cells(&self, level: u8, arena: u8) -> &[BlockPos] {
    self
      .central
      .iter()
      .find(|(key, _)| *key == (level, arena))
      .map_or(&[][..], |(_, cells)| cells.as_slice())
  }

  /// The credits that have wards, lowest first.
  pub fn ward_credits(&self) -> Vec<u8> {
    let mut v: Vec<u8> = self.wards.iter().map(|(k, _)| *k).collect();
    v.sort_unstable();
    v
  }

  /// The chunks that the box of the plan reaches into, sorted (R549).
  pub fn chunks(&self) -> &[ChunkPos] {
    &self.chunks
  }

  /// The parts of the plan where nothing hostile may stand but the
  /// defenders of a fight (design 10.1, 11.4): the safe ones, and since R670
  /// the arenas, where no other creature may join a wave.
  pub fn swept_zones(&self) -> &NoSpawnZones {
    &self.swept
  }

  /// The state of a ward, for the tests.
  pub fn ward_state(&self) -> BlockStateId {
    self.ward
  }

  /// One bit for each chunk of `chunks()` that is loaded and `Full`, so
  /// that a change of the mask says a chunk has come or gone. At most 64
  /// chunks are read; the box of a stronghold reaches into 30 at most and
  /// that of a sanctuary into 49.
  ///
  /// # Panics
  ///
  /// When the box reaches into more than 64 chunks.
  pub fn loaded_mask(&self, world: &World) -> u64 {
    assert!(self.chunks.len() <= 64, "a plan spans at most 64 chunks");
    let mut mask = 0_u64;
    for (i, pos) in self.chunks.iter().enumerate() {
      if is_full(world, *pos) {
        mask |= 1 << i;
      }
    }
    mask
  }

  /// Whether every gate cell of the arena lies in a `Full` chunk.
  pub fn gates_loaded(&self, world: &World, level: u8, arena: u8) -> bool {
    self
      .gate_cells(level, arena)
      .iter()
      .all(|p| is_full(world, p.chunk()))
  }

  /// Writes every gate, ward and lamp cell that lies in a `Full` chunk as
  /// the record `entry` and the running fight `running` say, and returns
  /// how many cells it changed.
  ///
  /// The gate cells hold tally gates (R697), shut when `running` is their
  /// arena. At any other time one that stands there keeps what it is, open
  /// or shut, since the session moves it. Whatever else is in such a cell,
  /// the air of new land and the Warded Grates of a world that was saved in
  /// a fight before R697, becomes a shut gate, or an open one where a body
  /// stands: `stands` says so of the box of a cell.
  ///
  /// A ward stands until `entry` holds the champion credit of its level; a
  /// lamp is lit when `entry` holds the credit of its arena (design 8.4,
  /// 11.1); a central lamp is lit whatever the record and the fight say
  /// (R544). Cells of an unloaded chunk are left for the next call.
  ///
  /// # Panics
  ///
  /// When the world refuses a write in a loaded chunk, which it does not.
  pub fn reconcile(
    &self,
    world: &mut World,
    entry: &StrongholdEntry,
    running: Option<(u8, u8)>,
    stands: &dyn Fn(Aabb) -> bool,
  ) -> u32 {
    let mut changed = 0;
    for gate in &self.tallies {
      let (_, level, arena) = gate.key;
      let fights = running == Some((level, arena));
      changed += settle_gate(world, gate, fights, stands);
    }
    for (credit, cells) in &self.wards {
      let state = if entry.has_champion_credit(*credit) {
        self.air
      } else {
        self.ward
      };
      changed += write_all(world, cells, state);
    }
    for ((level, arena), cells) in &self.lamps {
      let state = if entry.has_credit(*level, *arena) {
        self.lit
      } else {
        self.unlit
      };
      changed += write_all(world, cells, state);
    }
    for (_, cells) in &self.central {
      changed += write_all(world, cells, self.lit);
    }
    changed
  }

  /// Takes away the corbels that land of before R698 has over the gates of
  /// its arenas, where the crowns of the gates stand now, and returns how
  /// many cells changed. Nothing goes while the fight `running` is on: no
  /// wall changes round a player who fights.
  ///
  /// Only masonry of the stronghold goes. Nobody can place or break that, so
  /// where some stands in such a cell it stands since the land was written.
  /// Everything else there is of a player and stays, and so does a torch or
  /// a sign that he has hung on a corbel, since the neighbours of the cell
  /// are not worked, as when a room is mended (`session/halls.rs`).
  ///
  /// # Panics
  ///
  /// When the world refuses a write in a loaded chunk, which it does not.
  pub fn clear_crowns(
    &self,
    world: &mut World,
    running: Option<(u8, u8)>,
  ) -> u32 {
    if running.is_some() {
      return 0;
    }
    let mut changed = 0;
    for &cell in &self.crowns {
      if !is_full(world, cell.chunk()) {
        continue;
      }
      let state = world.block(cell).expect("a full chunk holds its cells");
      if !is_brick(world.content().blocks.kind_of(state)) {
        continue;
      }
      world
        .set_block(cell, self.air, SetBlockFlags::LIGHT)
        .unwrap_or_else(|e| {
          panic!("a loaded cell {cell:?} refused: {e:?}")
        });
      changed += 1;
    }
    changed
  }

  /// Removes the Ward blocks that stand in the box of the plan and are
  /// no ward cell of it, in the chunks of `fresh`, a mask as
  /// `loaded_mask` gives it (R549). Returns how many cells changed.
  ///
  /// A chunk that was written before R544 holds the last ward of the
  /// Well stair one cell lower than the plan has it now. `reconcile`
  /// writes the cells of the plan only, so the lowest row of the old
  /// ward would stand whatever the record says. The session passes the
  /// chunks that became `Full` since its last pass, so a chunk is read
  /// once when it loads. The stairs of such a chunk, which lie one cell
  /// lower than the plan's, are left as they are.
  ///
  /// APPROX: the design knows one plan. A stray Ward becomes air, not
  /// what the plan has in that cell, and the region is the whole box of
  /// the plan. A Ward that is put into the box later stays until its
  /// chunk loads again. In an old chunk the cell under the last ward is
  /// then a hole one cell high while the credit is missing; it opens to
  /// the flight behind the ward only.
  ///
  /// # Panics
  ///
  /// When the world refuses a write in a loaded chunk, which it does not.
  pub fn clear_stray_wards(&self, world: &mut World, fresh: u64) -> u32 {
    let mut stray: Vec<BlockPos> = Vec::new();
    for (i, pos) in self.chunks.iter().enumerate() {
      if fresh & (1 << i) != 0 {
        stray.extend(self.stray_wards_in(world, *pos));
      }
    }
    write_all(world, &stray, self.air)
  }

  /// The Ward blocks of the chunk at `pos` that stand in the box of the
  /// plan and are no ward cell of it (R549). None in a chunk that is not
  /// `Full`.
  ///
  /// # Panics
  ///
  /// When `pos` is no chunk of `chunks()`, which the one caller rules
  /// out.
  fn stray_wards_in(&self, world: &World, pos: ChunkPos) -> Vec<BlockPos> {
    let Some(chunk) = world.chunk(pos) else {
      return Vec::new();
    };
    if chunk.status != ChunkStatus::Full {
      return Vec::new();
    }
    // Most chunks of the box hold no Ward at all. One look through the
    // states of each section says so and saves the walk.
    let any = (0..chunk.section_count()).any(|i| {
      let states = chunk.section(i).states();
      states.is_some_and(|s| s.contains(&self.ward))
    });
    if !any {
      return Vec::new();
    }
    let (x0, z0) = (pos.min_block_x(), pos.min_block_z());
    let (x1, z1) = (x0 + CHUNK_WIDTH - 1, z0 + CHUNK_WIDTH - 1);
    let column = CellBox::new(
      [x0, self.bounds.lo[1], z0],
      [x1, self.bounds.hi[1], z1],
    );
    let part = self
      .bounds
      .clip(&column)
      .expect("a chunk of the box holds cells of the box");
    part
      .cells()
      .filter(|p| world.block(*p) == Some(self.ward))
      .filter(|p| !self.is_ward_cell(*p))
      .collect()
  }

  /// Whether `p` is a cell of a ward of the plan.
  fn is_ward_cell(&self, p: BlockPos) -> bool {
    self.wards.iter().any(|(_, cells)| cells.contains(&p))
  }

  /// Writes the gates of one arena closed or open, whatever the record
  /// says and whoever is in them, in the chunks that are loaded. Returns how
  /// many cells changed.
  pub fn set_gates(
    &self,
    world: &mut World,
    level: u8,
    arena: u8,
    closed: bool,
  ) -> u32 {
    let mut changed = 0;
    for gate in &self.tallies {
      if (gate.key.1, gate.key.2) != (level, arena) {
        continue;
      }
      let cells = gate.cells().into_iter().zip(gate.blocks(!closed));
      for (at, state) in cells {
        changed += write_all(world, &[at], state);
      }
    }
    changed
  }
}

/// The wall cells of the plan's shrine, one list for each layer from
/// the top down: the cells of the `Shrine` box that the plan names
/// `ShrineWall` (design 13.1; R538). A sanctuary has none.
fn shrine_layers(plan: &StrongholdPlan) -> Vec<Vec<BlockPos>> {
  let mut layers: Vec<(i32, Vec<BlockPos>)> = Vec::new();
  for bx in plan.boxes_of(PlanPart::Shrine) {
    for cell in bx.area.cells() {
      if plan.role_at(cell) != Some(StrongholdRole::ShrineWall) {
        continue;
      }
      match layers.iter_mut().find(|(y, _)| *y == cell.y) {
        Some((_, cells)) => cells.push(cell),
        None => layers.push((cell.y, vec![cell])),
      }
    }
  }
  layers.sort_by_key(|(y, _)| std::cmp::Reverse(*y));
  layers.into_iter().map(|(_, cells)| cells).collect()
}

/// The chunks that the box `b` reaches into, by x and then by z (R549).
fn box_chunks(b: &CellBox) -> Vec<ChunkPos> {
  let lo = BlockPos::new(b.lo[0], b.lo[1], b.lo[2]).chunk();
  let hi = BlockPos::new(b.hi[0], b.lo[1], b.hi[2]).chunk();
  let mut chunks = Vec::new();
  for x in lo.x..=hi.x {
    for z in lo.z..=hi.z {
      chunks.push(ChunkPos::new(x, z));
    }
  }
  chunks
}

/// Adds `cells` to the entry of `key`, making it when there is none.
fn add<K: PartialEq + Copy>(
  list: &mut Vec<(K, Vec<BlockPos>)>,
  key: K,
  cells: &[BlockPos],
) {
  match list.iter_mut().find(|(k, _)| *k == key) {
    Some((_, have)) => have.extend_from_slice(cells),
    None => list.push((key, cells.to_vec())),
  }
}

/// Makes the cells of `gate` that lie in a `Full` chunk tally gates, all of
/// them shut while it `fights` (R697; `StrongholdCells::reconcile`). Returns
/// how many cells changed.
fn settle_gate(
  world: &mut World,
  gate: &TallyGate,
  fights: bool,
  stands: &dyn Fn(Aabb) -> bool,
) -> u32 {
  let mut changed = 0;
  let states = gate.blocks(false).into_iter().zip(gate.blocks(true));
  for (at, (shut, open)) in gate.cells().into_iter().zip(states) {
    if !is_full(world, at.chunk()) {
      continue;
    }
    let is_gate = [shut, open].map(Some).contains(&world.block(at));
    if is_gate && !fights {
      continue;
    }
    let state = if !fights && stands(cell_box(at)) {
      open
    } else {
      shut
    };
    changed += write_all(world, &[at], state);
  }
  changed
}

/// The box of the cell `at`.
fn cell_box(at: BlockPos) -> Aabb {
  let low = Vec3::new(f64::from(at.x), f64::from(at.y), f64::from(at.z));
  Aabb::new(low, low + Vec3::new(1.0, 1.0, 1.0))
}

/// Whether `kind` is one of the bricks of which the stronghold builds its
/// walls and what stands against them.
fn is_brick(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::WardedStoneBricks
      | BlockKind::WardedMossyStoneBricks
      | BlockKind::WardedCrackedStoneBricks
      | BlockKind::WardedDeepslateBricks
      | BlockKind::WardedCrackedDeepslateBricks
  )
}

/// Whether the chunk at `pos` is loaded and `Full`.
fn is_full(world: &World, pos: ChunkPos) -> bool {
  world
    .chunk(pos)
    .is_some_and(|c| c.status == ChunkStatus::Full)
}

/// Writes `state` in every cell of `cells` that lies in a `Full` chunk
/// and does not hold it yet. Returns how many cells changed.
fn write_all(
  world: &mut World,
  cells: &[BlockPos],
  state: BlockStateId,
) -> u32 {
  let mut changed = 0;
  for &cell in cells {
    if !is_full(world, cell.chunk()) {
      continue;
    }
    if world.block(cell) == Some(state) {
      continue;
    }
    world
      .set_block(cell, state, SetBlockFlags::DEFAULT)
      .unwrap_or_else(|e| panic!("a loaded cell {cell:?} refused: {e:?}"));
    changed += 1;
  }
  changed
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::RockKind;
  use haiku_core::{DimensionHeights, Rng};
  use haiku_gen::StrongholdSite;
  use haiku_world::Chunk;

  use super::*;

  /// The cells of the stronghold of the site that the plan tests use,
  /// and its plan.
  fn cells_and_plan() -> (StrongholdCells, StrongholdPlan) {
    let site = StrongholdSite::new(1, 0, (100, 200), 70);
    let plan = StrongholdPlan::stronghold(&site);
    (StrongholdCells::of(&plan, Content::get()), plan)
  }

  #[test]
  fn r549_the_chunks_are_every_chunk_of_the_box_in_order() {
    let (cells, plan) = cells_and_plan();
    let b = plan.bounds();
    let lo = BlockPos::new(b.lo[0], b.lo[1], b.lo[2]).chunk();
    let hi = BlockPos::new(b.hi[0], b.hi[1], b.hi[2]).chunk();
    let chunks = cells.chunks();
    let across = (hi.x - lo.x + 1) * (hi.z - lo.z + 1);
    assert_eq!(chunks.len(), usize::try_from(across).expect("a few"));
    assert!(chunks.len() <= 64, "the mask holds them");
    assert_eq!((chunks.first(), chunks.last()), (Some(&lo), Some(&hi)));
    let ordered = chunks
      .windows(2)
      .all(|w| (w[0].x, w[0].z) < (w[1].x, w[1].z));
    assert!(ordered, "by x and then by z");
    // Every cell that a pass writes lies in one of them.
    let keyed = cells
      .gates
      .iter()
      .chain(cells.lamps.iter())
      .chain(cells.central.iter())
      .flat_map(|(_, list)| list.iter());
    let written: Vec<BlockPos> = keyed
      .chain(cells.wards.iter().flat_map(|(_, list)| list.iter()))
      .chain(cells.shrine.iter().flatten())
      .chain(cells.crowns.iter())
      .copied()
      .collect();
    assert!(!written.is_empty(), "the plan has cells");
    assert!(!cells.ward_credits().is_empty(), "and wards among them");
    for c in written {
      assert!(chunks.contains(&c.chunk()), "{c:?}");
    }
  }

  /// A world of air with every chunk of the box of `cells`.
  fn empty_world(cells: &StrongholdCells) -> World {
    let mut world = World::new(1, Rng::new(1), Content::get());
    for pos in cells.chunks() {
      let mut chunk = Chunk::new(*pos, DimensionHeights::OVERWORLD);
      chunk.status = ChunkStatus::Full;
      world.insert_chunk(chunk);
    }
    world
  }

  #[test]
  fn r698_the_corbels_over_the_gates_go_but_never_in_a_fight() {
    let (cells, plan) = cells_and_plan();
    let mut world = empty_world(&cells);
    let b = &Content::get().blocks;
    let corbels = [
      BlockKind::WardedStoneBricks,
      BlockKind::WardedMossyStoneBricks,
      BlockKind::WardedCrackedStoneBricks,
      BlockKind::WardedDeepslateBricks,
      BlockKind::WardedCrackedDeepslateBricks,
    ]
    .map(|kind| b.default_state(kind));
    let raw = SetBlockFlags::RAW;
    for (at, state) in cells.crowns.iter().zip(corbels) {
      world.set_block(*at, state, raw).expect("the chunk is loaded");
    }
    // A block of the player in such a cell, his torch on a corbel, and
    // masonry of a wall, which is none of these cells.
    let own = cells.crowns[corbels.len()];
    let gate = plan.boxes_of(PlanPart::Gate).next().expect("a gate");
    let wall = BlockPos::new(
      gate.area.lo[0],
      gate.area.hi[1] + 1,
      gate.area.lo[2],
    );
    let torch = cells.crowns[0].add(0, 0, -1);
    let stone = BlockKind::Rock(RockKind::Cobblestone);
    let kept = [
      (own, b.default_state(stone)),
      (wall, corbels[0]),
      (torch, b.default_state(BlockKind::WallTorch)),
    ];
    for (at, state) in kept {
      world.set_block(at, state, raw).expect("the chunk is loaded");
    }
    assert!(!cells.crowns.contains(&wall), "a wall is no crown");
    assert_eq!(cells.clear_crowns(&mut world, Some((1, 0))), 0, "a fight");
    assert_eq!(world.block(cells.crowns[0]), Some(corbels[0]));
    assert_eq!(cells.clear_crowns(&mut world, None), 5, "they are gone");
    for at in &cells.crowns[..corbels.len()] {
      assert_eq!(world.block(*at), Some(BlockStateId::AIR), "{at:?}");
    }
    for (at, state) in kept {
      assert_eq!(world.block(at), Some(state), "kept at {at:?}");
    }
    assert_eq!(cells.clear_crowns(&mut world, None), 0, "once is enough");
  }

  #[test]
  fn r697_the_pass_sets_the_gates_and_an_open_one_stays_open() {
    let (cells, _) = cells_and_plan();
    let mut world = empty_world(&cells);
    let blocks = &Content::get().blocks;
    let entry = StrongholdEntry::new();
    let nobody = |_: Aabb| false;
    let is = |world: &World, gate: &TallyGate, open: bool| {
      let mut cells = gate.cells().into_iter().zip(gate.blocks(open));
      cells.all(|(at, state)| world.block(at) == Some(state))
    };
    // A world that was saved in the middle of a fight before R697 has grates
    // in two gates, and air in all others.
    let (_, level, arena) = cells.tallies[0].key;
    let grate = blocks.default_state(BlockKind::WardedGrate);
    let old = cells.gate_cells(level, arena).to_vec();
    assert_eq!(write_all(&mut world, &old, grate), 24);
    cells.reconcile(&mut world, &entry, None, &nobody);
    assert_eq!(cells.tallies.len(), 30, "six to a level");
    for gate in &cells.tallies {
      assert!(is(&world, gate, false), "{gate:?}");
    }
    // One that the session has opened is left as it is, but in a fight.
    assert_eq!(cells.set_gates(&mut world, level, arena, false), 24);
    assert_eq!(cells.reconcile(&mut world, &entry, None, &nobody), 0);
    assert!(is(&world, &cells.tallies[1], true), "it stays open");
    let fights = Some((level, arena));
    assert_eq!(cells.reconcile(&mut world, &entry, fights, &nobody), 24);
    assert!(is(&world, &cells.tallies[1], false), "a fight shuts it");
    assert_eq!(cells.reconcile(&mut world, &entry, None, &nobody), 0);
    // Where a body stands in an opening of old land no block closes on it.
    let gate = cells.tallies[2];
    write_all(&mut world, &gate.cells(), BlockStateId::AIR);
    let body = cell_box(gate.foot);
    let stands = |area: Aabb| area.intersects(&body);
    assert_eq!(cells.reconcile(&mut world, &entry, None, &stands), 12);
    let at_his_feet = world.block(gate.foot);
    assert_eq!(at_his_feet, Some(gate.blocks(true)[1]), "it lets him go");
    let over = world.block(gate.foot.add(0, 1, 0));
    assert_eq!(over, Some(gate.blocks(false)[4]));
  }

  #[test]
  fn r549_a_ward_the_plan_does_not_name_goes_and_a_ward_cell_stays() {
    let (cells, plan) = cells_and_plan();
    let mut world = empty_world(&cells);
    let ward = cells.ward_state();
    let last = *cells.ward_credits().last().expect("a ward");
    let low = cells
      .ward_cells(last)
      .iter()
      .min_by_key(|p| p.y)
      .copied()
      .expect("the last ward has cells");
    // Where a chunk made before R544 holds the last ward's lowest row.
    let stray = BlockPos::new(low.x, low.y - 1, low.z);
    // Over the top of the box, in the same chunk: not ours to touch.
    let above = BlockPos::new(low.x, plan.bounds().hi[1] + 1, low.z);
    for p in [low, stray, above] {
      world
        .set_block(p, ward, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    }
    let all = cells.loaded_mask(&world);
    assert_eq!(cells.clear_stray_wards(&mut world, 0), 0, "no new chunk");
    assert_eq!(world.block(stray), Some(ward));
    assert_eq!(cells.clear_stray_wards(&mut world, all), 1);
    assert_eq!(world.block(stray), Some(BlockStateId::AIR));
    assert_eq!(world.block(low), Some(ward), "a ward cell of the plan");
    assert_eq!(world.block(above), Some(ward), "outside the box");
    assert_eq!(cells.clear_stray_wards(&mut world, all), 0, "none left");
  }
}
