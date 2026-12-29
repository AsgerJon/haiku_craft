//! Water and lava flow, mixing, and lava fire; free functions serving
//! `World`. Water follows the water flow document (WF, sections 2 to 11 of
//! the root file `Cleanroom specification water flow.md`). Lava keeps its
//! own numbers and special rules from Spec 5.2 and shares the structure of
//! water: no overwriting, and down before sideways.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{fire_spread, World};
use haiku_content::{
  BlockKind, BlockStateId, FluidKind, FluidState, PropertyKey, StateFlags,
};
use haiku_core::{BlockPos, ChunkPos, Direction, Vec3, SECTION_SIZE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Water tick delay in ticks (WF 4: a re-evaluation 5 ticks after the
/// event).
pub(crate) const WATER_DELAY: u32 = 5;

/// Lava tick delay in the Overworld in ticks (Spec 5.2.2 (L1871)).
pub(crate) const LAVA_DELAY: u32 = 30;

/// Lava tick delay in the Nether in ticks, its "fast lava" (Spec 5.2.2
/// (L1871, L1876), R249).
const FAST_LAVA_DELAY: u32 = 10;

/// Amount Nether lava loses per block, as water (Spec 5.2.2 (L1872),
/// R249).
const FAST_LAVA_DROP: u8 = 1;

/// Blocks Nether lava searches for a drop, the first step included
/// (Spec 5.2.2 (L1874), R249).
const FAST_LAVA_SLOPE: u32 = 4;

/// Amount water loses per block of horizontal travel (WF 6.2: a source
/// and falling water send 7, flowing water sends its amount minus 1).
const WATER_DROP: u8 = 1;

/// Amount Overworld lava loses per block (Spec 5.2.2 (L1872)).
const LAVA_DROP: u8 = 2;

/// Blocks water searches for a drop, the first step included (WF 6.3:
/// the first step plus at most 4 more).
const WATER_SLOPE: u32 = 5;

/// Blocks Overworld lava searches for a drop, the first step included
/// (Spec 5.2.2 table, 2 blocks).
const LAVA_SLOPE: u32 = 2;

/// Rising lava waits this many times longer (Spec 5.2.2 (L1878)).
const LAVA_SLOWDOWN: u32 = 4;

/// Rising lava slows down unless a roll below this hits 0, a 3 in 4
/// chance (Spec 5.2.2 (L1878)).
const LAVA_SLOWDOWN_ROLL: u32 = 4;

/// Horizontal source neighbours that make a cell a source (WF 7.1).
const SOURCES_TO_CONVERT: usize = 2;

/// Horizontal source neighbours that let a cell over water or in the
/// air also spread sideways (WF 6.1, the exception).
const SOURCES_TO_WIDEN: usize = 3;

/// The amount of a full cell and of a source or falling cell (WF 3).
const FULL: u8 = 8;

/// The search score of a candidate with no drop in reach (WF 6.3).
const NO_DROP: u32 = 1000;

/// Most lava fire attempts upward, drawn 0 to 2 (Spec 5.2.5 (L1907)).
const LAVA_FIRE_ATTEMPTS: u32 = 3;

/// Cells sampled around lava when no upward attempt is drawn (Spec
/// 5.2.5 (L1907); the count is APPROX).
const LAVA_FIRE_SAMPLES: u32 = 3;

/// The divisor of a nominal height: a cell's amount over 9, so a source
/// and falling water sit at 8/9 (WF 10).
const NINTHS: f64 = 9.0;

/// The step that the water below a neighbour counts as lower in the
/// current, 8/9 (WF 10).
const SURFACE_STEP: f64 = 8.0 / 9.0;

/// The downward push that falling water beside a solid side face adds to
/// its unit horizontal vector (WF 10).
const FALL_PUSH: f64 = 6.0;

/// The least strength of lava that water takes over: 4 of 9 (WF 9).
const THICK_LAVA: u8 = 4;

/// Ticks after which a fluid cell beside land that is not loaded looks
/// again, 2 seconds. APPROX, our own (R593).
const EDGE_WAIT: u32 = 40;

/// Block kinds that block water although the catalog flags them washable
/// (WF 8.1). APPROX: the list is ours. The document names sugar cane as
/// blocking. Doors, signs and ladders carry no WASHABLE flag, so they
/// block without being listed here.
const BLOCKS_WATER: [BlockKind; 1] = [BlockKind::SugarCane];

/// Block kinds that flowing water washes away without a WASHABLE flag
/// (WF 8.2). APPROX: the document names snow layers as washable, and the
/// catalog gives them SOLID and REPLACEABLE only.
const WASHED_WITHOUT_FLAG: [BlockKind; 1] = [BlockKind::SnowLayer];

/// Block kinds that are ice, which never counts as a solid side face for
/// falling water (WF 10).
const ICE_KINDS: [BlockKind; 4] = [
  BlockKind::Ice,
  BlockKind::PackedIce,
  BlockKind::BlueIce,
  BlockKind::FrostedIce,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The tick delay of a fluid; `fast` is the dimension's fast lava (the
/// Nether, Spec 5.2.2 (L1876)).
pub(crate) fn delay(kind: FluidKind, fast: bool) -> u32 {
  match kind {
    FluidKind::Water => WATER_DELAY,
    FluidKind::Lava if fast => FAST_LAVA_DELAY,
    FluidKind::Lava => LAVA_DELAY,
  }
}

/// The amount a fluid loses per block of sideways travel.
fn drop_off(kind: FluidKind, fast: bool) -> u8 {
  match kind {
    FluidKind::Water => WATER_DROP,
    FluidKind::Lava if fast => FAST_LAVA_DROP,
    FluidKind::Lava => LAVA_DROP,
  }
}

/// How far a fluid looks for a drop, the first step included, in blocks.
fn slope(kind: FluidKind, fast: bool) -> u32 {
  match kind {
    FluidKind::Water => WATER_SLOPE,
    FluidKind::Lava if fast => FAST_LAVA_SLOPE,
    FluidKind::Lava => LAVA_SLOPE,
  }
}

/// The horizontal steps a fluid takes past the first one in its drop
/// search (WF 6.3).
fn steps_past_first(kind: FluidKind, fast: bool) -> u32 {
  slope(kind, fast) - 1
}

/// Schedules the fluid update of the cell holding `s`.
pub(crate) fn schedule(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let kind = w
    .content()
    .blocks
    .info(s)
    .fluid
    .expect("schedule a fluid cell")
    .kind;
  let fast = w.dimension.ultrawarm;
  w.schedule_state(pos, s, delay(kind, fast));
}

/// Schedules the fluid cells that share a face with `pos` before `pos`
/// itself is written. WF 5 notifies the six face cells and then schedules
/// the changed cell, so on the same tick the neighbours run first. The
/// write of `pos` would otherwise schedule it first.
fn notify_fluid_faces(w: &mut World, pos: BlockPos) {
  for d in Direction::ALL {
    let n = pos.offset(d);
    let Some(s) = w.block(n) else {
      continue;
    };
    if w.content().blocks.info(s).fluid.is_some() {
      schedule(w, n, s);
    }
  }
}

/// One fluid update: recompute a flowing or falling cell (WF 5), then
/// spread (WF 6). A source skips section 5.
pub(crate) fn fluid_tick(w: &mut World, pos: BlockPos) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  let Some(fluid) = w.content().blocks.info(s).fluid else {
    return;
  };
  if w.kind_of(s) == BlockKind::Lava && lava_meets_water(w, pos) {
    return;
  }
  let mut current = fluid;
  if is_fluid_block(w, s) && !fluid.is_source() {
    match incoming(w, pos, fluid.kind) {
      None => {
        w.put(pos, BlockStateId::AIR);
        return;
      }
      Some(f) if f != fluid => {
        let rising = f.height() > fluid.height();
        if fluid.kind == FluidKind::Lava
          && rising
          && w.rng().below(LAVA_SLOWDOWN_ROLL) != 0
        {
          let wait = delay(FluidKind::Lava, w.dimension.ultrawarm);
          w.schedule_state(pos, s, wait * LAVA_SLOWDOWN);
          return;
        }
        notify_fluid_faces(w, pos);
        let new = fluid_block(w, f);
        w.put(pos, new);
        current = f;
      }
      Some(_) => {}
    }
  }
  spread(w, pos, current);
  // What is not loaded takes no fluid, and nothing would tell this cell
  // when it is there. So it looks again in a while (R593).
  let edge = Direction::HORIZONTAL
    .iter()
    .any(|&d| !w.is_loaded(pos.offset(d)));
  if edge {
    let s = w.block(pos).expect("the updated cell is loaded");
    if is_fluid_block(w, s) {
      w.schedule_state(pos, s, EDGE_WAIT);
    }
  }
}

/// The fluid blocks of the chunk at `pos` that have somewhere to go, with
/// their states: the cell below takes them, or a cell beside them does and
/// their strength reaches it. Over a drop only a source runs to its sides,
/// as in `spread` (R593). And those that nothing feeds any more, which an
/// update takes away (R644).
///
/// The generator leaves the fluid of the aquifers standing where a cave
/// cuts it open, and schedules nothing. Fluid that has come to rest is
/// seldom among these, and an update leaves it as it is. When the stage of
/// the dragon goes, a spring of the player's goes with it, and nobody tells
/// the water that it fed.
pub(crate) fn standing(
  w: &World,
  pos: ChunkPos,
) -> Vec<(BlockPos, BlockStateId)> {
  let Some(chunk) = w.chunk(pos) else {
    return Vec::new();
  };
  let fast = w.dimension.ultrawarm;
  let mut out = Vec::new();
  for layer in 0..chunk.section_count() {
    let Some(states) = chunk.section(layer).states() else {
      continue;
    };
    let floor = w.dimension.heights.min_y + layer as i32 * SECTION_SIZE;
    // Most cells hold what the one before them holds.
    let mut dry = BlockStateId::AIR;
    for (i, &s) in states.iter().enumerate() {
      if s == dry {
        continue;
      }
      let fluid = w.content().blocks.info(s).fluid;
      let Some(f) = fluid.filter(|_| is_fluid_block(w, s)) else {
        dry = s;
        continue;
      };
      let i = i as i32;
      let (x, z) = (i % SECTION_SIZE, i / SECTION_SIZE % SECTION_SIZE);
      let y = i / (SECTION_SIZE * SECTION_SIZE);
      let (west, north) = (pos.min_block_x(), pos.min_block_z());
      let at = BlockPos::new(west + x, floor + y, north + z);
      // A neighbour in this section with the same state takes nothing, and
      // a look at the list is far cheaper than one at the world: a sea has
      // ten thousand cells a chunk.
      let takes = |d: Direction| {
        let n = at.offset(d);
        let inside = n.chunk() == pos
          && n.y >= floor
          && n.y < floor + SECTION_SIZE;
        !(inside && states[n.local_index()] == s) && accepts(w, n, f.kind)
      };
      let reaches = strength(f) > drop_off(f.kind, fast);
      let unfed = !f.is_source() && incoming(w, at, f.kind).is_none();
      let flows = unfed
        || takes(Direction::Down)
        || (reaches
          && (f.is_source() || !stands_over_drop(w, at, f.kind))
          && Direction::HORIZONTAL.iter().any(|&d| takes(d)));
      if flows {
        out.push((at, s));
      }
    }
  }
  out
}

/// The strength a fluid passes on: 8 for a source or falling fluid, its
/// amount for flowing fluid (WF 3).
fn strength(f: FluidState) -> u8 {
  if f.is_source() || f.falling {
    FULL
  } else {
    f.amount
  }
}

/// The state section 5 gives the cell `pos` for `kind` (WF 5, rules 1
/// to 4; WF 6.4 uses the same rules for a cell that holds no water): a
/// source when rule 1 holds, falling water when rule 2 holds, flowing
/// water one weaker than the strongest horizontal neighbour otherwise.
/// `None` when nothing feeds the cell.
fn incoming(
  w: &World,
  pos: BlockPos,
  kind: FluidKind,
) -> Option<FluidState> {
  let mut sources = 0;
  let mut best = 0_u8;
  for d in Direction::HORIZONTAL {
    if let Some(f) = w.fluid(pos.offset(d)) {
      if f.kind != kind {
        continue;
      }
      if f.is_source() {
        sources += 1;
      }
      best = best.max(strength(f));
    }
  }
  if sources >= SOURCES_TO_CONVERT && conversion_on(w, kind) {
    let below = pos.offset(Direction::Down);
    let solid = w
      .info_at(below)
      .is_some_and(|i| i.flags.contains(StateFlags::MOTION_BLOCKING));
    if solid || source_at(w, below, kind) {
      return Some(FluidState::source(kind));
    }
  }
  if holds(w, pos.offset(Direction::Up), kind) {
    return Some(FluidState {
      kind,
      amount: FULL,
      falling: true,
    });
  }
  let amount = best.saturating_sub(drop_off(kind, w.dimension.ultrawarm));
  (amount > 0).then_some(FluidState {
    kind,
    amount,
    falling: false,
  })
}

/// Whether the source conversion rule of `kind` is on (Spec 5.1; WF 7
/// for water).
fn conversion_on(w: &World, kind: FluidKind) -> bool {
  match kind {
    FluidKind::Water => w.rules.water_source_conversion,
    FluidKind::Lava => w.rules.lava_source_conversion,
  }
}

/// Section 6 for the cell `pos`, which now holds `f` (WF 6.1 to 6.4).
/// Water goes down first. Sideways spread follows only when nothing fell,
/// or when three sources flank the cell; without a fall, it spreads only
/// when it is a source or does not stand over a drop.
fn spread(w: &mut World, pos: BlockPos, f: FluidState) {
  let kind = f.kind;
  let fast = w.dimension.ultrawarm;
  let below = pos.offset(Direction::Down);
  if kind == FluidKind::Water {
    // WF 9: lava that touches this water reacts before any takeover.
    lava_meets_water(w, below);
  }
  let fell = if place(w, below, kind) {
    true
  } else if kind == FluidKind::Lava
    && takes_stone(w, below)
    && !w.is_warded(below)
  {
    // Lava falling into water makes stone (Spec 5.2.4 [L1899]).
    let stone = w
      .state_of(BlockKind::Rock(haiku_content::RockKind::Stone));
    w.put(below, stone);
    true
  } else {
    false
  };
  if fell {
    // APPROX: WF 6.1 says that with three flanking sources the cell
    // "also performs 6.2 to 6.4"; read here as sideways spread without
    // the 6.2 test, since the fall itself already placed water.
    let flanking = Direction::HORIZONTAL
      .iter()
      .filter(|&&d| source_at(w, pos.offset(d), kind))
      .count();
    if flanking < SOURCES_TO_WIDEN {
      return;
    }
  } else if !f.is_source() && stands_over_drop(w, pos, kind) {
    return;
  }
  let next = strength(f).saturating_sub(drop_off(kind, fast));
  if next == 0 {
    return;
  }
  for d in sideways(w, pos, kind) {
    let n = pos.offset(d);
    if kind == FluidKind::Water {
      // WF 9: lava that touches this water reacts before any takeover.
      lava_meets_water(w, n);
    }
    place(w, n, kind);
  }
}

/// The sideways directions of `pos` (WF 6.3): the walkable neighbours
/// with the lowest score. A neighbour scores 0 when it stands over a
/// drop, else the fewest steps to such a cell within the search, else
/// `NO_DROP`. When no drop is in range, every neighbour ties and all of
/// them are kept.
fn sideways(w: &World, pos: BlockPos, kind: FluidKind) -> Vec<Direction> {
  let reach = steps_past_first(kind, w.dimension.ultrawarm);
  let scored: Vec<(Direction, u32)> = Direction::HORIZONTAL
    .iter()
    .copied()
    .filter(|&d| walkable(w, pos.offset(d), kind))
    .map(|d| (d, drop_steps(w, pos.offset(d), d, reach, kind)))
    .collect();
  let Some(best) = scored.iter().map(|&(_, score)| score).min() else {
    return Vec::new();
  };
  scored
    .into_iter()
    .filter(|&(_, score)| score == best)
    .map(|(d, _)| d)
    .collect()
}

/// The fewest horizontal steps from `p`, reached by moving `from`, to a
/// cell that stands over a drop, within `left` steps: 0 when `p` does,
/// `NO_DROP` when none is in reach. A step never reverses the step
/// before it, so the first step never returns to the source cell.
fn drop_steps(
  w: &World,
  p: BlockPos,
  from: Direction,
  left: u32,
  kind: FluidKind,
) -> u32 {
  if stands_over_drop(w, p, kind) {
    return 0;
  }
  if left == 0 {
    return NO_DROP;
  }
  let mut best = NO_DROP;
  for d in Direction::HORIZONTAL {
    if d == from.opposite() {
      continue;
    }
    let n = p.offset(d);
    if walkable(w, n, kind) {
      let steps = drop_steps(w, n, d, left - 1, kind);
      if steps < NO_DROP {
        best = best.min(steps + 1);
      }
    }
  }
  best
}

/// Whether the cell at `p` is open (WF 2, 8.1): loaded, holding no fluid,
/// and empty or holding an object on the washable list.
fn open(w: &World, p: BlockPos) -> bool {
  if !w.is_loaded(p) {
    return false;
  }
  let s = w.block(p).expect("a loaded cell has a state");
  let info = w.content().blocks.info(s);
  info.fluid.is_none() && open_kind(w.kind_of(s), info.flags)
}

/// Whether a cell of `kind` with `flags` is open to water (WF 2, 8.1):
/// empty, or holding an object that water washes away.
fn open_kind(kind: BlockKind, flags: StateFlags) -> bool {
  flags.contains(StateFlags::AIR) || washed_away(kind, flags)
}

/// Whether flowing water washes away an object of `kind` with `flags`
/// (WF 8.2). APPROX: the list is ours. It is the catalog's WASHABLE flag
/// plus `WASHED_WITHOUT_FLAG`, less `BLOCKS_WATER`.
fn washed_away(kind: BlockKind, flags: StateFlags) -> bool {
  if BLOCKS_WATER.contains(&kind) {
    return false;
  }
  flags.contains(StateFlags::WASHABLE) || WASHED_WITHOUT_FLAG.contains(&kind)
}

/// Whether a fluid of `kind` may move through `p` in the search (WF
/// 6.3): loaded, not blocked, and not a source of `kind`. Open cells,
/// flowing or falling water, and the other fluid pass. APPROX: the other
/// fluid passes as the engine always let it, since WF 6.3 only excludes
/// blocked cells and sources.
fn walkable(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  if !w.is_loaded(p) {
    return false;
  }
  let s = w.block(p).expect("a loaded cell has a state");
  let info = w.content().blocks.info(s);
  match info.fluid {
    Some(f) if is_fluid_block(w, s) => f.kind != kind || !f.is_source(),
    Some(_) => false,
    None => open_kind(w.kind_of(s), info.flags),
  }
}

/// Whether `p` holds fluid of `kind`, in any state, including a fluid
/// inside a waterlogged block.
fn holds(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  w.fluid(p).is_some_and(|f| f.kind == kind)
}

/// Whether lava that comes down on `p` turns the cell to stone (Spec 5.2.4
/// [L1899], WF 9): it holds water, and not inside a waterlogged object. A
/// fluid does not replace such an object (L1512, WF 8.1, 8.3), so the
/// object blocks the lava (R572). APPROX: seagrass and kelp do not count as
/// such objects, since fluids destroy them (L1862), so their cell turns to
/// stone.
fn takes_stone(w: &World, p: BlockPos) -> bool {
  let object = w.block(p).is_some_and(|s| {
    let blocks = &w.content().blocks;
    blocks.value(s, PropertyKey::Waterlogged).is_some()
  });
  holds(w, p, FluidKind::Water) && !object
}

/// Whether `p` holds a source of `kind`.
fn source_at(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  w.fluid(p).is_some_and(|f| f.kind == kind && f.is_source())
}

/// Whether the cell `p` stands over a drop for `kind` (WF 2): the cell
/// below holds the fluid, or is open. APPROX: connection (WF 8.4) is not
/// tested, so every cell counts as connected, as the engine had it. APPROX
/// for lava: it uses the same rule, since WF is about water and the old
/// text gives lava no other drop rule; lava over water is not a drop, and
/// lava falling into water is handled by the stone rule in `spread`.
fn stands_over_drop(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  let below = p.offset(Direction::Down);
  open(w, below) || holds(w, below, kind)
}

/// Places fluid of `kind` into the cell `p`, in the state section 5 gives
/// it (WF 6.4). A washable cell loses its object first (WF 8.2). Returns
/// whether fluid was placed. A cell that holds fluid is never overwritten,
/// except that water takes over the lava cell that `accepts` admits.
fn place(w: &mut World, p: BlockPos, kind: FluidKind) -> bool {
  if !accepts(w, p, kind) {
    return false;
  }
  let Some(f) = incoming(w, p, kind) else {
    return false;
  };
  let s = w.block(p).expect("an accepting cell is loaded");
  if w.fluid(p).is_none() && s != BlockStateId::AIR {
    // Flowing water washes weak blocks away (WF 8.2).
    w.drop_items_of(p, s);
  }
  let new = fluid_block(w, f);
  w.put(p, new);
  true
}

/// Whether water of `kind` may enter the cell `p` (WF 6.4, 9): an open
/// cell takes it. Water also takes a lava cell that is at least 4/9 full
/// (see `lava_is_thick`); thinner lava refuses it. Any other cell refuses,
/// and so does every warded one (R602).
fn accepts(w: &World, p: BlockPos, kind: FluidKind) -> bool {
  let takes = open(w, p)
    || kind == FluidKind::Water
      && holds(w, p, FluidKind::Lava)
      && lava_is_thick(w, p);
  takes && !w.is_warded(p)
}

/// Whether the lava at `p` is at least 4/9 full (WF 9): a source, flowing
/// lava of amount 4 or more, or lava with lava above it. APPROX: falling
/// lava counts as 8, as falling water does (WF 3), since the document
/// gives falling lava no amount of its own.
fn lava_is_thick(w: &World, p: BlockPos) -> bool {
  let Some(f) = w.fluid(p) else {
    return false;
  };
  strength(f) >= THICK_LAVA
    || holds(w, p.offset(Direction::Up), FluidKind::Lava)
}

/// Lava touched by water on any side but below becomes obsidian (a
/// source) or cobblestone (Spec 5.2.4 (L1897-L1898)); true when it
/// changed. Warded lava stays lava (R602).
pub(crate) fn lava_meets_water(w: &mut World, pos: BlockPos) -> bool {
  let Some(lava) = w.fluid(pos) else {
    return false;
  };
  if lava.kind != FluidKind::Lava {
    return false;
  }
  let touched = [
    Direction::Up,
    Direction::North,
    Direction::East,
    Direction::South,
    Direction::West,
  ]
  .iter()
  .any(|&d| {
    w.fluid(pos.offset(d))
      .is_some_and(|f| f.kind == FluidKind::Water)
  });
  if !touched || w.is_warded(pos) {
    return false;
  }
  let result = if lava.is_source() {
    BlockKind::Obsidian
  } else {
    BlockKind::Rock(haiku_content::RockKind::Cobblestone)
  };
  let s = w.state_of(result);
  w.put(pos, s);
  true
}

/// The fluid block state that stores `f`.
fn fluid_block(w: &World, f: FluidState) -> BlockStateId {
  let kind = match f.kind {
    FluidKind::Water => BlockKind::Water,
    FluidKind::Lava => BlockKind::Lava,
  };
  w.with(w.state_of(kind), PropertyKey::Level, f.level())
}

/// Whether `s` is a Water or Lava block (not a waterlogged block).
fn is_fluid_block(w: &World, s: BlockStateId) -> bool {
  matches!(w.kind_of(s), BlockKind::Water | BlockKind::Lava)
}

/// The nominal height of a fluid cell (WF 10): its amount over 9, where a
/// source and falling water count as 8. APPROX: lava uses the same.
fn nominal(f: FluidState) -> f64 {
  f64::from(strength(f)) / NINTHS
}

/// Whether the cell `p` has a solid side face for falling water (WF 10).
/// A cell holding water or ice never counts. APPROX: a cell counts when
/// its object blocks motion; the document asks for the full face, and the
/// shape of each object is not tested per side.
fn solid_side(w: &World, p: BlockPos) -> bool {
  let Some(s) = w.block(p) else {
    return false;
  };
  let info = w.content().blocks.info(s);
  info.flags.contains(StateFlags::MOTION_BLOCKING)
    && !holds(w, p, FluidKind::Water)
    && !ICE_KINDS.contains(&w.kind_of(s))
}

/// Whether a horizontal neighbour of `pos`, or the cell above that
/// neighbour, has a solid side face (WF 10).
fn beside_solid(w: &World, pos: BlockPos) -> bool {
  Direction::HORIZONTAL.iter().any(|&d| {
    let n = pos.offset(d);
    solid_side(w, n) || solid_side(w, n.offset(Direction::Up))
  })
}

/// The flow direction at `pos` (WF 10): the four sideways contributions of
/// the nominal heights, summed and normalized. Falling water beside a solid
/// side face then adds a push of `FALL_PUSH` down to its unit horizontal
/// vector, and is normalized again. APPROX: the document gives the current
/// of water only, so lava uses the same arithmetic. APPROX: a zero
/// horizontal sum counts as a zero unit vector. Zero for a still or empty
/// cell.
pub(crate) fn flow_vector(w: &World, pos: BlockPos) -> Vec3 {
  let Some(f) = w.fluid(pos) else {
    return Vec3::ZERO;
  };
  let own = nominal(f);
  let mut flow = Vec3::ZERO;
  for d in Direction::HORIZONTAL {
    let n = pos.offset(d);
    let (dx, _, dz) = d.offset();
    let dir = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
    let diff = match w.fluid(n) {
      Some(o) if o.kind == f.kind => own - nominal(o),
      Some(_) => continue,
      None => {
        // WF 10: an empty neighbour counts only when it is not on the list
        // of objects that block fluid flow. APPROX: the document names that
        // second list and gives no contents, so the open test (WF 8.1)
        // stands in for it. The water below lies one step lower, by 8/9.
        if !open(w, n) {
          continue;
        }
        match w.fluid(n.offset(Direction::Down)) {
          Some(o) if o.kind == f.kind => own - (nominal(o) - SURFACE_STEP),
          _ => continue,
        }
      }
    };
    flow = flow + dir * diff;
  }
  if f.falling && beside_solid(w, pos) {
    let horizontal = Vec3::new(flow.x, 0.0, flow.z);
    let unit = if horizontal.length_sq() == 0.0 {
      Vec3::ZERO
    } else {
      horizontal.normalized()
    };
    flow = Vec3::new(unit.x, -FALL_PUSH, unit.z);
  }
  if flow.length_sq() == 0.0 {
    Vec3::ZERO
  } else {
    flow.normalized()
  }
}

/// Lava setting fire to its surroundings on a random tick (Spec 5.2.5
/// (L1907)).
pub(crate) fn lava_random_tick(
  w: &mut World,
  pos: BlockPos,
  players: &[Vec3],
) {
  if !fire_spread::fire_may_spread(w, pos, players) {
    return;
  }
  let attempts = w.rng().below(LAVA_FIRE_ATTEMPTS);
  if attempts > 0 {
    let mut p = pos;
    for _ in 0..attempts {
      let dx = w.rng().range_i32(-1, 1);
      let dz = w.rng().range_i32(-1, 1);
      p = p.add(dx, 1, dz);
      if !w.is_loaded(p) {
        return;
      }
      let s = w.block(p).expect("loaded");
      if s == BlockStateId::AIR {
        if Direction::ALL.iter().any(|&d| lava_ignites(w, p.offset(d))) {
          fire_spread::place_fire(w, p, 0);
          return;
        }
      } else if w
        .content()
        .blocks
        .info(s)
        .flags
        .contains(StateFlags::MOTION_BLOCKING)
      {
        return;
      }
    }
  } else {
    for _ in 0..LAVA_FIRE_SAMPLES {
      let dx = w.rng().range_i32(-1, 1);
      let dz = w.rng().range_i32(-1, 1);
      let p = pos.add(dx, 0, dz);
      if !w.is_loaded(p) || !w.is_loaded(p.offset(Direction::Up)) {
        return;
      }
      if w.block(p.offset(Direction::Up)) == Some(BlockStateId::AIR)
        && lava_ignites(w, p)
      {
        fire_spread::place_fire(w, p.offset(Direction::Up), 0);
      }
    }
  }
}

/// Whether lava can set the block at `p` alight (Spec 4.1.5 (L1496)).
fn lava_ignites(w: &World, p: BlockPos) -> bool {
  let Some(s) = w.block(p) else {
    return false;
  };
  let blocks = &w.content().blocks;
  let def = blocks.def(blocks.block_of(s));
  def.ignited_by_lava
    && !blocks.info(s).flags.contains(StateFlags::WATERLOGGED)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{all_chunks, flat_world, put_kind, SURFACE};
  use crate::{World, WorldEvent};
  use haiku_content::{Content, ItemDrop, ItemKind, RockKind, WoodType};

  /// Runs `n` game ticks of scheduled block updates.
  fn run(w: &mut World, n: u32) {
    let chunks = all_chunks(w);
    w.rules.random_tick_speed = 0;
    for _ in 0..n {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
  }

  fn at(x: i32, z: i32) -> BlockPos {
    BlockPos::new(x, SURFACE + 1, z)
  }

  fn amount(w: &World, p: BlockPos) -> Option<u8> {
    w.fluid(p).map(|f| f.amount)
  }

  #[test]
  fn spec_5_2_2_tick_delays() {
    assert_eq!(delay(FluidKind::Water, false), 5);
    assert_eq!(delay(FluidKind::Lava, false), 30);
    assert_eq!(delay(FluidKind::Water, true), 5);
    assert_eq!(delay(FluidKind::Lava, true), 10);
  }

  #[test]
  fn spec_5_2_2_water_reaches_7_blocks() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5 * 10);
    for i in 1..=7 {
      assert_eq!(amount(&w, at(i, 0)), Some(8 - i as u8), "block {i}");
    }
    assert_eq!(amount(&w, at(8, 0)), None);
    assert_eq!(amount(&w, at(4, 3)), Some(1));
  }

  #[test]
  fn spec_5_2_2_lava_reaches_3_blocks() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    run(&mut w, 30 * 30);
    assert_eq!(amount(&w, at(1, 0)), Some(6));
    assert_eq!(amount(&w, at(2, 0)), Some(4));
    assert_eq!(amount(&w, at(3, 0)), Some(2));
    assert_eq!(amount(&w, at(4, 0)), None);
  }

  #[test]
  fn spec_5_2_3_removed_source_dries_up() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 50);
    put_kind(&mut w, at(0, 0), BlockKind::Air);
    run(&mut w, 200);
    for i in 0..=7 {
      assert_eq!(amount(&w, at(i, 0)), None, "block {i}");
    }
  }

  #[test]
  fn spec_5_2_3_two_sources_make_a_third() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    put_kind(&mut w, at(2, 0), BlockKind::Water);
    run(&mut w, 30);
    assert!(w.fluid(at(1, 0)).is_some_and(|f| f.is_source()));
  }

  #[test]
  fn spec_5_2_3_lava_does_not_convert_by_default() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    put_kind(&mut w, at(2, 0), BlockKind::Lava);
    run(&mut w, 300);
    assert!(w.fluid(at(1, 0)).is_some_and(|f| !f.is_source()));
  }

  /// WF 6.3: lava below a cell is not a drop for water, so a sideways
  /// neighbour over air wins the search and the one over lava does not.
  #[test]
  fn wf_6_3_lava_below_is_not_a_drop() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 1).offset(Direction::Down), BlockKind::Air);
    put_kind(&mut w, at(1, 0).offset(Direction::Down), BlockKind::Lava);
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(amount(&w, at(0, 1)), Some(7));
    assert_eq!(amount(&w, at(1, 0)), None);
  }

  #[test]
  fn spec_5_2_3_water_prefers_the_way_down() {
    let mut w = flat_world();
    put_kind(&mut w, at(2, 0).offset(Direction::Down), BlockKind::Air);
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(amount(&w, at(1, 0)), Some(7));
    assert_eq!(amount(&w, at(-1, 0)), None);
    assert_eq!(amount(&w, at(0, 1)), None);
  }

  #[test]
  fn spec_5_2_4_water_on_lava_makes_obsidian_and_cobblestone() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Lava);
    put_kind(&mut w, at(1, 0), BlockKind::Water);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Obsidian));
    let mut w = flat_world();
    let lava = w.state_of(BlockKind::Lava);
    let flowing = w.with(lava, PropertyKey::Level, 2);
    w.set_block(at(0, 0), flowing, crate::SetBlockFlags::DEFAULT)
      .expect("loaded");
    put_kind(&mut w, at(0, 1), BlockKind::Water);
    assert_eq!(
      w.kind_at(at(0, 0)),
      Some(BlockKind::Rock(RockKind::Cobblestone))
    );
  }

  #[test]
  fn spec_5_2_4_lava_falling_into_water_makes_stone() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    put_kind(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Lava);
    run(&mut w, 31);
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Rock(RockKind::Stone)));
  }

  #[test]
  fn spec_5_2_1_flowing_water_washes_plants_away() {
    let mut w = flat_world();
    put_kind(&mut w, at(1, 0), BlockKind::ShortGrass);
    w.drain_events();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(w.kind_at(at(1, 0)), Some(BlockKind::Water));
  }

  #[test]
  fn spec_5_2_7_flow_points_downstream() {
    let mut w = flat_world();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 50);
    let v = w.fluid_flow(at(3, 0));
    assert!(v.x > 0.5, "{v:?}");
    assert_eq!(w.fluid_flow(at(20, 20)), Vec3::ZERO);
  }

  #[test]
  fn spec_5_2_5_lava_fire_attempts_are_0_to_2() {
    assert_eq!(LAVA_FIRE_ATTEMPTS - 1, 2);
  }

  #[test]
  fn spec_5_2_2_drop_off_and_slope_distances() {
    assert_eq!(drop_off(FluidKind::Water, false), 1);
    assert_eq!(drop_off(FluidKind::Lava, false), 2);
    // WF 6.3 gives water a search of the first step plus 4 more, so 5
    // blocks counting the first step. The engine had 4 before the water
    // flow document, which reached only the first step plus 3.
    assert_eq!(slope(FluidKind::Water, false), 5);
    assert_eq!(steps_past_first(FluidKind::Water, false), 4);
    assert_eq!(slope(FluidKind::Lava, false), 2);
    // The Nether's fast lava travels as water does (L1872, L1874).
    assert_eq!(drop_off(FluidKind::Lava, true), 1);
    assert_eq!(slope(FluidKind::Lava, true), 4);
  }

  #[test]
  fn spec_5_2_2_rising_lava_waits_4_times_with_chance_3_in_4() {
    assert_eq!(LAVA_SLOWDOWN, 4);
    assert_eq!(LAVA_SLOWDOWN_ROLL - 1, 3);
  }

  #[test]
  fn spec_5_2_3_conversion_needs_2_sources_widening_3() {
    assert_eq!(SOURCES_TO_CONVERT, 2);
    assert_eq!(SOURCES_TO_WIDEN, 3);
  }

  /// Writes the state `s` at `p` with no follow-up work.
  fn raw_state(w: &mut World, p: BlockPos, s: BlockStateId) {
    w.set_block(p, s, crate::SetBlockFlags::RAW).expect("loaded");
  }

  /// Writes the default state of `k` at `p` with no follow-up work.
  fn raw(w: &mut World, p: BlockPos, k: BlockKind) {
    let s = w.state_of(k);
    raw_state(w, p, s);
  }

  #[test]
  fn r593_water_that_was_left_standing_is_found_and_flows() {
    let mut w = flat_world();
    let home = ChunkPos::new(0, 0);
    // A wall of water over the ground, as a cave leaves it, and a pool in
    // the ground that has nowhere to go.
    for y in 2..5 {
      raw(&mut w, BlockPos::new(8, SURFACE + y, 8), BlockKind::Water);
    }
    raw(&mut w, BlockPos::new(3, SURFACE, 3), BlockKind::Water);
    let found: Vec<BlockPos> =
      standing(&w, home).into_iter().map(|(at, _)| at).collect();
    // The lowest one can fall. The two over it are sources, which run out
    // to their sides over water too (WF 6.2).
    let wall = [2, 3, 4].map(|y| BlockPos::new(8, SURFACE + y, 8));
    assert_eq!(found, wall);
    assert!(standing(&w, ChunkPos::new(1, 0)).is_empty());
    assert!(standing(&w, ChunkPos::new(90, 0)).is_empty(), "not loaded");
    assert_eq!(w.wake_fluids(home), 3);
    run(&mut w, 60);
    assert_eq!(amount(&w, at(8, 8)), Some(8), "it fell to the ground");
    assert_eq!(amount(&w, at(9, 8)), Some(8), "it falls beside it too");
    assert_eq!(amount(&w, at(10, 8)), Some(7), "and ran out there");
    let pool = w.fluid(BlockPos::new(3, SURFACE, 3));
    assert!(pool.is_some_and(|f| f.is_source()));
    assert!(standing(&w, home).is_empty(), "all of it is at rest");
  }

  #[test]
  fn r644_water_whose_spring_is_gone_is_found_and_dries_up() {
    let mut w = flat_world();
    let home = ChunkPos::new(0, 0);
    let spring = BlockPos::new(8, SURFACE + 9, 8);
    let source = w.state_of(BlockKind::Water);
    let falls = w.with(source, PropertyKey::Level, 8);
    // A pit in the ground, so that the foot of the fall runs nowhere.
    let foot = BlockPos::new(8, SURFACE, 8);
    for y in foot.y..spring.y {
      raw_state(&mut w, BlockPos { y, ..foot }, falls);
    }
    raw_state(&mut w, spring, source);
    let wall = BlockKind::Rock(RockKind::Stone);
    for d in Direction::HORIZONTAL {
      raw(&mut w, spring.offset(d), wall);
    }
    assert!(standing(&w, home).is_empty(), "it is fed, and at rest");
    // The spring goes, and nobody tells the water under it.
    raw(&mut w, spring, BlockKind::Air);
    run(&mut w, 60);
    let top = spring.offset(Direction::Down);
    assert!(w.fluid(top).is_some(), "nothing would ever take it away");
    let found = standing(&w, home);
    assert_eq!(found, [(top, falls)]);
    assert_eq!(w.wake_fluids(home), 1);
    run(&mut w, 60);
    for y in foot.y..=spring.y {
      assert_eq!(w.fluid(BlockPos { y, ..foot }), None, "layer {y}");
    }
  }

  /// WF 2 and 8.2: an empty cell, a plant, a torch and a snow layer are
  /// open to water; a stone block is not.
  #[test]
  fn wf_2_open_cells_are_empty_or_washed() {
    let mut w = flat_world();
    assert!(open(&w, at(0, 0)));
    let kinds = [
      BlockKind::ShortGrass,
      BlockKind::Torch,
      BlockKind::SnowLayer,
    ];
    for k in kinds {
      raw(&mut w, at(0, 0), k);
      assert!(open(&w, at(0, 0)), "{k:?}");
    }
    raw(&mut w, at(0, 0), BlockKind::Rock(RockKind::Stone));
    assert!(!open(&w, at(0, 0)));
  }

  /// WF 8.1: a ladder, sugar cane and an iron door block water, though a
  /// creature can walk through a ladder. The list is APPROX.
  #[test]
  fn wf_8_1_ladder_sugar_cane_and_door_block_water() {
    let mut w = flat_world();
    let kinds = [
      BlockKind::Ladder,
      BlockKind::SugarCane,
      BlockKind::IronDoor,
    ];
    for k in kinds {
      raw(&mut w, at(0, 0), k);
      assert!(!open(&w, at(0, 0)), "{k:?}");
    }
  }

  /// WF 8.2: flowing water washes a snow layer away, as it does a plant.
  #[test]
  fn wf_8_2_snow_layer_is_washed_away() {
    let mut w = flat_world();
    raw(&mut w, at(1, 0), BlockKind::SnowLayer);
    w.drain_events();
    put_kind(&mut w, at(0, 0), BlockKind::Water);
    run(&mut w, 5);
    assert_eq!(w.kind_at(at(1, 0)), Some(BlockKind::Water));
  }

  /// The tick, counted from 1, on which water that starts at `from`
  /// takes the cell `to`, with `kind` standing in `to` at the start.
  fn arrival(kind: BlockKind, from: BlockPos, to: BlockPos) -> u32 {
    let mut w = flat_world();
    raw(&mut w, to, kind);
    put_kind(&mut w, from, BlockKind::Water);
    for tick in 1..=40 {
      run(&mut w, 1);
      if w.kind_at(to) == Some(BlockKind::Water) {
        return tick;
      }
    }
    panic!("water never took the cell that held {kind:?}");
  }

  /// The owner's rule (2026-12-03): a cobweb does not hold water back.
  /// Where it would stand in the way of the flow, it comes off as one
  /// string, on the tick the water would have taken an empty cell.
  #[test]
  fn r520_flowing_water_takes_a_cobweb_off_as_a_string() {
    let string = Content::get().items.id(ItemKind::String);
    let beside = (at(0, 0), at(1, 0));
    let below = (at(0, 0).offset(Direction::Up), at(0, 0));
    for (from, to) in [beside, below] {
      let mut w = flat_world();
      raw(&mut w, to, BlockKind::Cobweb);
      w.drain_events();
      put_kind(&mut w, from, BlockKind::Water);
      let free = arrival(BlockKind::Air, from, to);
      run(&mut w, free - 1);
      assert_eq!(w.kind_at(to), Some(BlockKind::Cobweb), "not yet");
      let early = w.drain_events();
      let dropped_early = early
        .iter()
        .any(|e| matches!(e, WorldEvent::DropItems { .. }));
      assert!(!dropped_early, "nothing dropped yet");
      run(&mut w, 1);
      assert_eq!(w.kind_at(to), Some(BlockKind::Water), "no delay");
      let dropped: Vec<WorldEvent> = w
        .drain_events()
        .into_iter()
        .filter(|e| matches!(e, WorldEvent::DropItems { .. }))
        .collect();
      let want = WorldEvent::DropItems {
        pos: to.center(),
        drops: vec![ItemDrop {
          item: string,
          count: 1,
        }],
      };
      assert_eq!(dropped, vec![want], "one string, where the web was");
    }
    assert_eq!(
      arrival(BlockKind::Cobweb, beside.0, beside.1),
      arrival(BlockKind::Air, beside.0, beside.1),
      "a cobweb takes as long as an empty cell"
    );
  }

  /// WF 9: water takes a lava cell only when the lava is at least 4/9
  /// full: a source, flowing lava of amount 4 or more, or lava with lava
  /// above it. Thinner lava refuses the water.
  #[test]
  fn wf_9_water_takes_lava_at_4_of_9_or_more() {
    let mut w = flat_world();
    let lava = w.state_of(BlockKind::Lava);
    let thin = w.with(lava, PropertyKey::Level, 6);
    let four = w.with(lava, PropertyKey::Level, 4);
    raw(&mut w, at(1, 0), BlockKind::Water);
    raw_state(&mut w, at(0, 0), thin);
    assert!(!lava_is_thick(&w, at(0, 0)));
    assert!(!place(&mut w, at(0, 0), FluidKind::Water));
    assert_eq!(w.kind_at(at(0, 0)), Some(BlockKind::Lava));
    raw(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Lava);
    assert!(lava_is_thick(&w, at(0, 0)));
    raw(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Air);
    raw_state(&mut w, at(0, 0), four);
    assert!(lava_is_thick(&w, at(0, 0)));
    assert!(place(&mut w, at(0, 0), FluidKind::Water));
    assert!(w.fluid(at(0, 0)).is_some_and(|f| f.kind == FluidKind::Water));
  }

  /// WF 10: falling water beside a solid side face is pushed almost
  /// straight down. With the side open it is not pushed down.
  #[test]
  fn wf_10_falling_water_beside_a_wall_is_pushed_down() {
    let mut w = flat_world();
    let water = w.state_of(BlockKind::Water);
    let falling = w.with(water, PropertyKey::Level, 8);
    let flowing = w.with(water, PropertyKey::Level, 4);
    raw_state(&mut w, at(-1, 0), flowing);
    raw_state(&mut w, at(0, 0), falling);
    let open_side = flow_vector(&w, at(0, 0));
    assert!(open_side.y.abs() < 1e-9, "{open_side:?}");
    raw(&mut w, at(1, 0), BlockKind::Rock(RockKind::Stone));
    let v = flow_vector(&w, at(0, 0));
    assert!(v.y < -0.9 && v.x < 0.0, "{v:?}");
  }

  /// WF 10: water and ice beside falling water are not solid side faces.
  #[test]
  fn wf_10_water_and_ice_are_not_solid_faces() {
    let mut w = flat_world();
    let water = w.state_of(BlockKind::Water);
    let falling = w.with(water, PropertyKey::Level, 8);
    let flowing = w.with(water, PropertyKey::Level, 4);
    raw_state(&mut w, at(0, 0), falling);
    raw_state(&mut w, at(1, 0), flowing);
    let v = flow_vector(&w, at(0, 0));
    assert!(v.y.abs() < 1e-9 && v.x > 0.0, "{v:?}");
    raw(&mut w, at(1, 0), BlockKind::Ice);
    assert_eq!(flow_vector(&w, at(0, 0)), Vec3::ZERO);
  }

  /// WF 10: only falling water gets the downward addition, so flowing
  /// water with water above it is not pushed down.
  #[test]
  fn wf_10_flowing_water_with_water_above_gets_no_push() {
    let mut w = flat_world();
    let water = w.state_of(BlockKind::Water);
    let flowing = w.with(water, PropertyKey::Level, 4);
    raw_state(&mut w, at(0, 0), flowing);
    raw(&mut w, at(0, 0).offset(Direction::Up), BlockKind::Water);
    assert_eq!(flow_vector(&w, at(0, 0)), Vec3::ZERO);
  }

  /// WF 10: a blocked neighbour gives no contribution, even over water,
  /// and an open empty neighbour over water does.
  #[test]
  fn wf_10_blocked_neighbour_gives_no_push() {
    let mut w = flat_world();
    let water = w.state_of(BlockKind::Water);
    let flowing = w.with(water, PropertyKey::Level, 4);
    raw_state(&mut w, at(0, 0), flowing);
    raw(&mut w, BlockPos::new(1, SURFACE, 0), BlockKind::Water);
    raw(&mut w, at(1, 0), BlockKind::Ladder);
    assert_eq!(flow_vector(&w, at(0, 0)), Vec3::ZERO);
    raw(&mut w, at(1, 0), BlockKind::Air);
    let v = flow_vector(&w, at(0, 0));
    assert!(v.x > 0.99 && v.z.abs() < 1e-9, "{v:?}");
  }

  /// WF 10: the nominal height is the amount over 9, and a source or a
  /// falling cell counts as 8.
  #[test]
  fn wf_10_nominal_height_is_ninths() {
    let source = FluidState::source(FluidKind::Water);
    let falling = FluidState {
      kind: FluidKind::Water,
      amount: 8,
      falling: true,
    };
    let flowing = FluidState {
      kind: FluidKind::Water,
      amount: 4,
      falling: false,
    };
    assert!((nominal(source) - 8.0 / 9.0).abs() < 1e-12);
    assert!((nominal(falling) - 8.0 / 9.0).abs() < 1e-12);
    assert!((nominal(flowing) - 4.0 / 9.0).abs() < 1e-12);
  }

  #[test]
  fn r572_lava_over_a_waterlogged_slab_leaves_the_slab() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = 0;
    let slab = BlockKind::WoodSlab(WoodType::Oak);
    let wet = w.with(w.state_of(slab), PropertyKey::Waterlogged, 1);
    raw_state(&mut w, at(0, 0), wet);
    let lava = at(0, 0).offset(Direction::Up);
    put_kind(&mut w, lava, BlockKind::Lava);
    run(&mut w, 31);
    assert_eq!(w.kind_at(at(0, 0)), Some(slab), "not turned to stone");
    let beside = lava.offset(Direction::East);
    assert_eq!(amount(&w, beside), Some(6), "the lava goes sideways");
  }

  #[test]
  fn r572_stone_forms_in_a_water_cell_and_not_in_a_waterlogged_object() {
    let mut w = flat_world();
    let p = at(0, 0);
    for (k, want) in [
      (BlockKind::Water, true),
      (BlockKind::Kelp, true),
      (BlockKind::Air, false),
      (BlockKind::Chest, false),
    ] {
      raw(&mut w, p, k);
      assert_eq!(takes_stone(&w, p), want, "{k:?}");
    }
    let dry = w.state_of(BlockKind::Chest);
    let wet = w.with(dry, PropertyKey::Waterlogged, 1);
    raw_state(&mut w, p, wet);
    assert!(holds(&w, p, FluidKind::Water), "the chest holds water");
    assert!(!takes_stone(&w, p), "a waterlogged chest stays");
  }

  #[test]
  fn r572_the_water_of_a_waterlogged_trapdoor_flows() {
    let mut w = flat_world();
    for d in Direction::HORIZONTAL {
      let wall = at(0, 0).offset(d);
      put_kind(&mut w, wall, BlockKind::Rock(RockKind::Stone));
    }
    let trap = BlockKind::WoodTrapdoor(WoodType::Oak);
    let wet = w.with(w.state_of(trap), PropertyKey::Waterlogged, 1);
    w.set_block(at(0, 0), wet, crate::SetBlockFlags::DEFAULT)
      .expect("loaded");
    run(&mut w, 10);
    put_kind(&mut w, at(1, 0), BlockKind::Air);
    run(&mut w, WATER_DELAY);
    assert_eq!(amount(&w, at(1, 0)), Some(7), "it flows as a source");
    assert_eq!(w.kind_at(at(0, 0)), Some(trap), "the trapdoor stays");
  }

  #[test]
  fn r602_no_fluid_flows_or_falls_into_a_ward() {
    let lo = at(1, -8);
    let hi = BlockPos::new(8, SURFACE + 3, 8);
    for (block, kind) in [
      (BlockKind::Water, FluidKind::Water),
      (BlockKind::Lava, FluidKind::Lava),
    ] {
      let mut w = flat_world();
      w.set_wards(vec![(lo, hi)]);
      // One source beside the ward, and one on top of it.
      put_kind(&mut w, at(0, 0), block);
      let top = BlockPos::new(4, hi.y + 1, 0);
      put_kind(&mut w, top, block);
      run(&mut w, 600);
      assert!(holds(&w, at(-1, 0), kind), "{kind:?} flows the other way");
      assert!(holds(&w, top.add(1, 0, 0), kind), "and over the ward");
      for x in lo.x..=hi.x {
        for y in lo.y..=hi.y {
          for z in lo.z..=hi.z {
            let cell = BlockPos::new(x, y, z);
            let state = w.block(cell);
            assert_eq!(state, Some(BlockStateId::AIR), "{cell:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r602_the_water_and_the_lava_of_a_ward_turn_into_no_stone() {
    let mut w = flat_world();
    let (bath, hearth) = (at(0, 0), at(4, 0));
    raw(&mut w, bath, BlockKind::Water);
    raw(&mut w, hearth, BlockKind::Lava);
    w.set_wards(vec![(bath, bath), (hearth, hearth)]);
    put_kind(&mut w, bath.offset(Direction::Up), BlockKind::Lava);
    run(&mut w, 100);
    assert_eq!(w.kind_at(bath), Some(BlockKind::Water));
    put_kind(&mut w, hearth.offset(Direction::Up), BlockKind::Water);
    run(&mut w, 200);
    assert_eq!(w.kind_at(bath), Some(BlockKind::Water));
    assert_eq!(w.kind_at(hearth), Some(BlockKind::Lava));
  }

  #[test]
  fn r602_lava_sets_no_warded_cell_alight() {
    let mut w = flat_world();
    w.rules.fire_spread_radius = -1;
    let (lava, planks) = (at(0, 0), at(1, 0));
    let over = planks.offset(Direction::Up);
    raw(&mut w, lava, BlockKind::Lava);
    put_kind(&mut w, planks, BlockKind::Planks(WoodType::Oak));
    w.set_wards(vec![(planks, over)]);
    for _ in 0..5_000 {
      lava_random_tick(&mut w, lava, &[]);
    }
    assert_eq!(w.kind_at(over), Some(BlockKind::Air));
    w.set_wards(Vec::new());
    for _ in 0..5_000 {
      lava_random_tick(&mut w, lava, &[]);
    }
    assert_eq!(w.kind_at(over), Some(BlockKind::Fire), "on free ground");
  }
}
