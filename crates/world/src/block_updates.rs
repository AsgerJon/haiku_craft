//! Placement states, neighbour shapes, survival, and breaking (Spec
//! 4.1, 4.2, 4.3, 4.4); free functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  fire_spread, fluid_flow, gravity_blocks, random_ticks, BreakContext,
  BrokenBlock, PlaceContext, PlaceError, World, WorldError,
};
use haiku_content::{
  BedPart, BlockKind, BlockModel, BlockStateId, BlockTag, ChestType,
  DoubleBlockHalf, DropContext, FluidKind, Half, PropertyKey, SlabType,
  StairsShape, StateFlags, WallSide, WoodType,
};
use haiku_core::{Aabb, BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Tolerance when testing whether a box covers a block face. Our own
/// tunable (R84).
const FACE_EPS: f64 = 1e-6;

/// The most snow layers in one cell (Spec 4.4.3 (L1611)).
const MAX_SNOW_LAYERS: u8 = 8;

/// Mushrooms off mycelium and podzol need raw light below this
/// (APPROX: the spec gives only "own light rules", Spec 1.7.2 (L305)).
const MUSHROOM_LIGHT_BELOW: u8 = 13;

/// Delay of the leaf distance update after a neighbour change. Our
/// own value (R85); Spec 4.4.6 gives none.
const LEAF_UPDATE_DELAY: u32 = 1;

/// The horizontal directions with their connection keys.
/// Direction table, exempt from C7 (R85).
const SIDES: [(Direction, PropertyKey); 4] = [
  (Direction::North, PropertyKey::North),
  (Direction::East, PropertyKey::East),
  (Direction::South, PropertyKey::South),
  (Direction::West, PropertyKey::West),
];

/// The horizontal directions with their wall arm keys.
/// Direction table, exempt from C7 (R85).
const WALL_SIDES: [(Direction, PropertyKey); 4] = [
  (Direction::North, PropertyKey::WallNorth),
  (Direction::East, PropertyKey::WallEast),
  (Direction::South, PropertyKey::WallSouth),
  (Direction::West, PropertyKey::WallWest),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The neighbour update of one cell: survival, shape, conversions,
/// and the scheduled ticks its block needs.
pub(crate) fn update(w: &mut World, pos: BlockPos) {
  if !w.is_loaded(pos) {
    return;
  }
  let s = w.block(pos).expect("loaded");
  if s == BlockStateId::AIR {
    return;
  }
  let kind = w.kind_of(s);
  if !support_ok(w, s, pos) {
    if kind == BlockKind::Fire {
      w.put(pos, BlockStateId::AIR);
    } else {
      w.pop_block(pos);
    }
    return;
  }
  if !partner_ok(w, s, pos) {
    // The dropping half already dropped (Spec 4.1.3 [L1469]).
    let rest = w.remains_of(s);
    w.put(pos, rest);
    return;
  }
  let shaped = shape(w, s, pos);
  if shaped != s {
    w.put(pos, shaped);
    return;
  }
  if let BlockKind::ConcretePowder(color) = kind {
    if gravity_blocks::concrete_check(w, pos, color) {
      return;
    }
  }
  if kind == BlockKind::Lava && fluid_flow::lava_meets_water(w, pos) {
    return;
  }
  let info = w.content().blocks.info(s);
  if info.fluid.is_some() {
    fluid_flow::schedule(w, pos, s);
  }
  if info.flags.contains(StateFlags::FALLS) {
    gravity_blocks::schedule(w, pos, s);
  }
  match kind {
    BlockKind::Fire => fire_spread::schedule(w, pos, s),
    BlockKind::Leaves(_) => w.schedule_state(pos, s, LEAF_UPDATE_DELAY),
    BlockKind::FrostedIce => random_ticks::schedule_frosted_ice(w, pos, s),
    _ => {}
  }
}

/// Places a block for a player (Spec 4.1.9, 4.2, 4.4).
pub(crate) fn place(
  w: &mut World,
  ctx: &PlaceContext,
) -> Result<BlockStateId, PlaceError> {
  if !w.dimension.heights.contains_y(ctx.pos.y) {
    return Err(PlaceError::OutOfHeight);
  }
  if w.block(ctx.pos).is_none() {
    return Err(PlaceError::ChunkNotLoaded);
  }
  if let Some((cell, merged)) = merge(w, ctx) {
    check_blockers(w, merged, cell, &ctx.blockers)?;
    w.put(cell, merged);
    return Ok(merged);
  }
  let current = w.block(ctx.pos).expect("loaded");
  if !replaceable(w, current) {
    return Err(PlaceError::NotReplaceable);
  }
  let parts = placement(w, ctx)?;
  let main = parts[0].1;
  for &(p, st) in &parts {
    let Some(old) = w.block(p) else {
      return Err(PlaceError::ChunkNotLoaded);
    };
    if !w.dimension.heights.contains_y(p.y) {
      return Err(PlaceError::OutOfHeight);
    }
    let same_block =
      w.content().blocks.block_of(old) == w.content().blocks.block_of(st);
    if p != ctx.pos && !replaceable(w, old) && !same_block {
      return Err(PlaceError::NotReplaceable);
    }
    if !support_ok(w, st, p) {
      return Err(PlaceError::CannotSurvive);
    }
    check_blockers(w, st, p, &ctx.blockers)?;
  }
  let cells: Vec<BlockPos> = parts.iter().map(|&(p, _)| p).collect();
  for (p, st) in parts {
    w.put_quiet(p, st);
  }
  w.notify(&cells);
  Ok(main)
}

/// Breaks the block at `pos` for a player (Spec 4.1.1, 4.1.3).
pub(crate) fn break_block(
  w: &mut World,
  pos: BlockPos,
  ctx: BreakContext,
) -> Result<BrokenBlock, WorldError> {
  if !w.dimension.heights.contains_y(pos.y) {
    return Err(WorldError::OutOfHeight(pos));
  }
  let s = w
    .block(pos)
    .ok_or(WorldError::ChunkNotLoaded(pos.chunk()))?;
  let content = w.content();
  let def = content.blocks.def(content.blocks.block_of(s));
  if def.hardness < 0.0 {
    return Err(WorldError::Unbreakable(pos));
  }
  let loot = loot_state(w, s, pos);
  let earns = ctx.drop_items && w.rules.block_drops;
  let (drops, xp) = if earns {
    let dc = DropContext::mined(ctx.tool_correct, ctx.shears);
    let drops = content.block_drops(loot, dc, w.rng());
    let xp = if ctx.tool_correct || !def.requires_tool {
      content.block_xp(s, w.rng())
    } else {
      0
    };
    (drops, xp)
  } else {
    (Vec::new(), 0)
  };
  let rest =
    if w.kind_of(s) == BlockKind::Ice && water_stays_under_ice(w, pos) {
      w.state_of(BlockKind::Water)
    } else {
      w.remains_of(s)
    };
  w.put_keeping_entity(pos, rest);
  Ok(BrokenBlock { old: s, drops, xp })
}

/// Whether state `s` could stand at `pos`: its support and ground, and
/// for two-part blocks, the other half.
pub(crate) fn can_survive(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> bool {
  support_ok(w, s, pos) && partner_ok(w, s, pos)
}

/// Whether the block at `p` has a full collision face toward `d`;
/// unloaded cells count as solid (R27).
pub(crate) fn solid_face(w: &World, p: BlockPos, d: Direction) -> bool {
  let Some(s) = w.block(p) else {
    return true;
  };
  let blocks = &w.content().blocks;
  covers_face(blocks.shape(blocks.info(s).collision), d)
}

/// Whether the boxes `boxes` (block-local) together cover the whole face
/// toward `d`. The boxes lying flush against that face cover their
/// rectangles, and those must cover its square: the back of a stairs block
/// is its base and its quarter together (Spec 4.3, L1553).
fn covers_face(boxes: &[Aabb], d: Direction) -> bool {
  let rects: Vec<[f64; 4]> = boxes
    .iter()
    .filter(|b| flush(b, d))
    .map(|b| face_rect(b, d))
    .collect();
  covers_square(&rects)
}

/// Whether box `b` lies flush against the face toward `d`.
fn flush(b: &Aabb, d: Direction) -> bool {
  match d {
    Direction::Up => b.max.y >= 1.0 - FACE_EPS,
    Direction::Down => b.min.y <= FACE_EPS,
    Direction::North => b.min.z <= FACE_EPS,
    Direction::South => b.max.z >= 1.0 - FACE_EPS,
    Direction::West => b.min.x <= FACE_EPS,
    Direction::East => b.max.x >= 1.0 - FACE_EPS,
  }
}

/// The extent of box `b` in the plane of the face toward `d`, as
/// [u0, u1, v0, v1].
fn face_rect(b: &Aabb, d: Direction) -> [f64; 4] {
  match d {
    Direction::Up | Direction::Down => [b.min.x, b.max.x, b.min.z, b.max.z],
    Direction::North | Direction::South => {
      [b.min.x, b.max.x, b.min.y, b.max.y]
    }
    Direction::West | Direction::East => {
      [b.min.z, b.max.z, b.min.y, b.max.y]
    }
  }
}

/// Whether the rectangles `rects`, each [u0, u1, v0, v1], cover the unit
/// square. Exact for boxes on the 1/16 grid: the grid cut by every edge
/// lies wholly inside or outside each rectangle, so the middle of each grid
/// cell decides it.
fn covers_square(rects: &[[f64; 4]]) -> bool {
  let mut us = vec![0.0, 1.0];
  let mut vs = vec![0.0, 1.0];
  for r in rects {
    us.extend([r[0], r[1]].into_iter().filter(|c| *c > 0.0 && *c < 1.0));
    vs.extend([r[2], r[3]].into_iter().filter(|c| *c > 0.0 && *c < 1.0));
  }
  us.sort_by(f64::total_cmp);
  us.dedup();
  vs.sort_by(f64::total_cmp);
  vs.dedup();
  us.windows(2).all(|du| {
    vs.windows(2).all(|dv| {
      let (mu, mv) = ((du[0] + du[1]) / 2.0, (dv[0] + dv[1]) / 2.0);
      rects
        .iter()
        .any(|r| r[0] <= mu && mu <= r[1] && r[2] <= mv && mv <= r[3])
    })
  })
}

/// Whether placement may overwrite state `s` (Spec 4.5 (L1771)).
pub(crate) fn replaceable(w: &World, s: BlockStateId) -> bool {
  let flags = w.content().blocks.info(s).flags;
  flags.intersects(StateFlags::AIR.union(StateFlags::REPLACEABLE))
}

/// Whether kind `k` is vegetation ground (Spec 4.4.7 (L1683)): the v1
/// dirt-type, grass-type, and mud blocks and Farmland.
pub(crate) fn vegetation_ground(k: BlockKind) -> bool {
  matches!(
    k,
    BlockKind::Dirt
      | BlockKind::CoarseDirt
      | BlockKind::GrassBlock
      | BlockKind::Podzol
      | BlockKind::Mycelium
      | BlockKind::Farmland
      | BlockKind::Mud
      | BlockKind::MuddyMangroveRoots
  )
}

/// The support and ground rules of each block.
fn support_ok(w: &World, s: BlockStateId, pos: BlockPos) -> bool {
  let kind = w.kind_of(s);
  let below = pos.offset(Direction::Down);
  let below_kind = w.kind_at(below);
  let ground = below_kind.is_none_or(vegetation_ground);
  match kind {
    BlockKind::Fire => fire_spread::fire_can_survive(w, pos),
    BlockKind::SnowLayer => snow_can_survive(w, pos),
    BlockKind::Torch | BlockKind::SoulTorch | BlockKind::CopperTorch => {
      center_support(w, below)
    }
    BlockKind::WallTorch
    | BlockKind::SoulWallTorch
    | BlockKind::CopperWallTorch
    | BlockKind::Ladder => {
      let f = horizontal_facing(w, s);
      solid_face(w, pos.offset(f.opposite()), f)
    }
    BlockKind::Lantern
    | BlockKind::SoulLantern
    | BlockKind::CopperLantern(_) => {
      if w.value(s, PropertyKey::Hanging) == 1 {
        center_support_below_of(w, pos.offset(Direction::Up))
      } else {
        center_support(w, below)
      }
    }
    BlockKind::Cocoa => {
      let log = pos.offset(horizontal_facing(w, s));
      matches!(
        w.kind_at(log),
        None
          | Some(BlockKind::Log(WoodType::Jungle))
          | Some(BlockKind::Wood(WoodType::Jungle))
      )
    }
    BlockKind::Vine => vine_attached(w, s, pos),
    BlockKind::Crop(_) | BlockKind::PumpkinStem | BlockKind::MelonStem => {
      matches!(below_kind, None | Some(BlockKind::Farmland))
    }
    BlockKind::SugarCane => sugar_cane_ok(w, pos),
    BlockKind::Cactus => cactus_ok(w, pos),
    BlockKind::CactusFlower => {
      matches!(below_kind, None | Some(BlockKind::Cactus))
    }
    BlockKind::LilyPad => {
      let water = w
        .fluid(below)
        .is_some_and(|f| f.kind == FluidKind::Water && f.is_source());
      let ice = matches!(
        below_kind,
        Some(BlockKind::Ice) | Some(BlockKind::FrostedIce)
      );
      below_kind.is_none() || water || ice
    }
    BlockKind::Seagrass | BlockKind::TallSeagrass => {
      lower_half(w, s) == Some(false) || solid_face(w, below, Direction::Up)
    }
    BlockKind::Kelp | BlockKind::KelpPlant => {
      matches!(
        below_kind,
        Some(BlockKind::Kelp) | Some(BlockKind::KelpPlant)
      ) || solid_face(w, below, Direction::Up)
    }
    BlockKind::BrownMushroom | BlockKind::RedMushroom => {
      let rich = matches!(
        below_kind,
        Some(BlockKind::Mycelium) | Some(BlockKind::Podzol)
      );
      solid_face(w, below, Direction::Up)
        && (rich || w.raw_light(pos) < MUSHROOM_LIGHT_BELOW)
    }
    BlockKind::DeadBush
    | BlockKind::ShortDryGrass
    | BlockKind::TallDryGrass => {
      ground
        || matches!(
          below_kind,
          Some(BlockKind::Sand)
            | Some(BlockKind::RedSand)
            | Some(BlockKind::Terracotta)
            | Some(BlockKind::DyedTerracotta(_))
        )
    }
    BlockKind::ShortGrass
    | BlockKind::Fern
    | BlockKind::Bush
    | BlockKind::FireflyBush
    | BlockKind::Flower(_)
    | BlockKind::Wildflowers
    | BlockKind::SweetBerryBush
    | BlockKind::Sapling(_) => ground,
    BlockKind::TallGrass
    | BlockKind::LargeFern
    | BlockKind::TallFlower(_) => lower_half(w, s) == Some(false) || ground,
    BlockKind::LeafLitter => solid_face(w, below, Direction::Up),
    BlockKind::Carpet(_) => below_kind != Some(BlockKind::Air),
    _ => true,
  }
}

/// The other half of a two-part block is in place.
fn partner_ok(w: &World, s: BlockStateId, pos: BlockPos) -> bool {
  let blocks = &w.content().blocks;
  let block = blocks.block_of(s);
  if let Some(lower) = lower_half(w, s) {
    let other = if lower {
      pos.offset(Direction::Up)
    } else {
      pos.offset(Direction::Down)
    };
    let Some(o) = w.block(other) else {
      return true;
    };
    return blocks.block_of(o) == block && lower_half(w, o) == Some(!lower);
  }
  if blocks.value(s, PropertyKey::BedPart).is_some() {
    let f = horizontal_facing(w, s);
    let foot = w.value(s, PropertyKey::BedPart) == BedPart::Foot.index();
    let other = if foot {
      pos.offset(f)
    } else {
      pos.offset(f.opposite())
    };
    let Some(o) = w.block(other) else {
      return true;
    };
    return blocks.block_of(o) == block
      && w.value(o, PropertyKey::BedPart)
        != w.value(s, PropertyKey::BedPart)
      && horizontal_facing(w, o) == f;
  }
  true
}

/// For a two-part plant: `Some(true)` for the lower half.
fn lower_half(w: &World, s: BlockStateId) -> Option<bool> {
  w.content()
    .blocks
    .value(s, PropertyKey::DoubleBlockHalf)
    .map(|v| v == DoubleBlockHalf::Lower.index())
}

/// A solid top face below, or a fence or wall post (torches,
/// lanterns).
fn center_support(w: &World, below: BlockPos) -> bool {
  if solid_face(w, below, Direction::Up) {
    return true;
  }
  let Some(s) = w.block(below) else {
    return true;
  };
  let model = model_of(w, s);
  matches!(model, BlockModel::Fence | BlockModel::Wall)
}

/// A solid bottom face at `above`, or a chain (hanging lanterns).
fn center_support_below_of(w: &World, above: BlockPos) -> bool {
  if solid_face(w, above, Direction::Down) {
    return true;
  }
  let Some(s) = w.block(above) else {
    return true;
  };
  matches!(model_of(w, s), BlockModel::Chain | BlockModel::Fence)
}

/// Snow layers need a solid top or a full snow stack below, and not
/// ice (Spec 4.4.3 (L1611)).
fn snow_can_survive(w: &World, pos: BlockPos) -> bool {
  let below = pos.offset(Direction::Down);
  let Some(s) = w.block(below) else {
    return true;
  };
  let blocks = &w.content().blocks;
  let tags = &w.content().tags;
  if tags.block_has(BlockTag::SnowLayerCannotSurviveOn, blocks.block_of(s)) {
    return false;
  }
  if w.kind_of(s) == BlockKind::SnowLayer {
    return w.value(s, PropertyKey::Layers) == MAX_SNOW_LAYERS;
  }
  solid_face(w, below, Direction::Up)
    || matches!(w.kind_of(s), BlockKind::SoulSand | BlockKind::Mud)
}

/// A vine needs a solid block behind one of its covered faces.
fn vine_attached(w: &World, s: BlockStateId, pos: BlockPos) -> bool {
  let faces = [
    (PropertyKey::Up, Direction::Up),
    (PropertyKey::North, Direction::North),
    (PropertyKey::East, Direction::East),
    (PropertyKey::South, Direction::South),
    (PropertyKey::West, Direction::West),
  ];
  faces.iter().any(|&(key, d)| {
    w.value(s, key) == 1 && solid_face(w, pos.offset(d), d.opposite())
  })
}

/// Sugar cane stands on cane, or on vegetation ground or sand beside
/// water (Spec 4.4.7 (L1683)).
fn sugar_cane_ok(w: &World, pos: BlockPos) -> bool {
  let below = pos.offset(Direction::Down);
  let Some(k) = w.kind_at(below) else {
    return true;
  };
  if k == BlockKind::SugarCane {
    return true;
  }
  let sand = matches!(k, BlockKind::Sand | BlockKind::RedSand);
  if !(vegetation_ground(k) || sand) {
    return false;
  }
  Direction::HORIZONTAL.iter().any(|&d| {
    let n = below.offset(d);
    w.fluid(n).is_some_and(|f| f.kind == FluidKind::Water)
      || w.kind_at(n) == Some(BlockKind::FrostedIce)
  })
}

/// Cactus stands on cactus or sand with no solid block or lava beside
/// it (Spec 4.4.7 (L1683)(L1687)).
fn cactus_ok(w: &World, pos: BlockPos) -> bool {
  let below = w.kind_at(pos.offset(Direction::Down));
  let base = matches!(
    below,
    None
      | Some(BlockKind::Cactus)
      | Some(BlockKind::Sand)
      | Some(BlockKind::RedSand)
  );
  base
    && Direction::HORIZONTAL.iter().all(|&d| {
      let n = pos.offset(d);
      let Some(info) = w.info_at(n) else {
        return true;
      };
      let lava = info.fluid.is_some_and(|f| f.kind == FluidKind::Lava);
      !info.flags.contains(StateFlags::MOTION_BLOCKING) && !lava
    })
}

/// The shape a block takes from its neighbours: fence, pane, and wall
/// connections, stairs corners, snowy grass, chest pairs, and farmland
/// under a solid block (Spec 4.3, 4.4.3).
fn shape(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  let kind = w.kind_of(s);
  match model_of(w, s) {
    BlockModel::Fence | BlockModel::Pane => {
      let mut out = s;
      for (d, key) in SIDES {
        let on = connects(w, s, pos.offset(d), d);
        out = w.with(out, key, u8::from(on));
      }
      return out;
    }
    BlockModel::Wall => return wall_shape(w, s, pos),
    BlockModel::Stairs => {
      let shape = stairs_shape(w, s, pos);
      return w.with(s, PropertyKey::StairsShape, shape.index());
    }
    _ => {}
  }
  match kind {
    BlockKind::GrassBlock => {
      let snowy = matches!(
        w.kind_at(pos.offset(Direction::Up)),
        Some(BlockKind::SnowLayer) | Some(BlockKind::SnowBlock)
      );
      w.with(s, PropertyKey::Snowy, u8::from(snowy))
    }
    BlockKind::Chest => chest_shape(w, s, pos),
    BlockKind::Farmland => {
      let above = pos.offset(Direction::Up);
      let Some(a) = w.block(above) else {
        return s;
      };
      let content = w.content();
      let solid = content
        .blocks
        .info(a)
        .flags
        .contains(StateFlags::MOTION_BLOCKING);
      let keeps = content
        .tags
        .block_has(BlockTag::MaintainsFarmland, content.blocks.block_of(a));
      if solid && !keeps {
        w.state_of(BlockKind::Dirt)
      } else {
        s
      }
    }
    _ => s,
  }
}

/// The model of state `s`.
fn model_of(w: &World, s: BlockStateId) -> BlockModel {
  let blocks = &w.content().blocks;
  blocks.def(blocks.block_of(s)).model
}

/// Whether a fence, pane, or wall `s` joins the block at `n`, which
/// lies toward `d` (Spec 4.3 (L1557), 4.4.5 (L1661)).
fn connects(w: &World, s: BlockStateId, n: BlockPos, d: Direction) -> bool {
  let Some(o) = w.block(n) else {
    return false;
  };
  let mine = model_of(w, s);
  let theirs = model_of(w, o);
  let gate_in_line = theirs == BlockModel::FenceGate
    && horizontal_facing(w, o).axis() != d.axis();
  let same_family = match mine {
    BlockModel::Fence => theirs == BlockModel::Fence,
    BlockModel::Pane => {
      matches!(theirs, BlockModel::Pane | BlockModel::Wall)
    }
    _ => matches!(theirs, BlockModel::Wall | BlockModel::Pane),
  };
  same_family || gate_in_line || solid_face(w, n, d.opposite())
}

/// Wall arms and post (Spec 4.3 (L1556)): an arm is Low, or Tall
/// under a solid block; the post hides on a straight run (APPROX).
fn wall_shape(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  let tall = solid_face(w, pos.offset(Direction::Up), Direction::Down)
    && w.block(pos.offset(Direction::Up)).is_some();
  let mut on = [false; 4];
  let mut out = s;
  for (i, (d, key)) in WALL_SIDES.into_iter().enumerate() {
    on[i] = connects(w, s, pos.offset(d), d);
    let side = match (on[i], tall) {
      (false, _) => WallSide::None,
      (true, false) => WallSide::Low,
      (true, true) => WallSide::Tall,
    };
    out = w.with(out, key, side.index());
  }
  let straight =
    (on == [true, false, true, false]) || (on == [false, true, false, true]);
  w.with(out, PropertyKey::Up, u8::from(!straight))
}

/// The corner shape of stairs from the stairs in front and behind.
fn stairs_shape(w: &World, s: BlockStateId, pos: BlockPos) -> StairsShape {
  let f = horizontal_facing(w, s);
  let half = w.value(s, PropertyKey::Half);
  let stairs_at = |p: BlockPos| -> Option<BlockStateId> {
    let o = w.block(p)?;
    let same_half =
      w.content().blocks.value(o, PropertyKey::Half) == Some(half);
    (model_of(w, o) == BlockModel::Stairs && same_half).then_some(o)
  };
  let can_take = |p: BlockPos| -> bool {
    match stairs_at(p) {
      Some(o) => horizontal_facing(w, o) != f,
      None => true,
    }
  };
  if let Some(front) = stairs_at(pos.offset(f)) {
    let d = horizontal_facing(w, front);
    if d.axis() != f.axis() && can_take(pos.offset(d.opposite())) {
      return if d == ccw(f) {
        StairsShape::OuterLeft
      } else {
        StairsShape::OuterRight
      };
    }
  }
  if let Some(back) = stairs_at(pos.offset(f.opposite())) {
    let d = horizontal_facing(w, back);
    if d.axis() != f.axis() && can_take(pos.offset(d)) {
      return if d == ccw(f) {
        StairsShape::InnerLeft
      } else {
        StairsShape::InnerRight
      };
    }
  }
  StairsShape::Straight
}

/// A double chest half without its partner becomes single (Spec
/// 4.4.12 (L1741)); a Left half's partner lies clockwise of its
/// facing.
fn chest_shape(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  let t = ChestType::from_index(w.value(s, PropertyKey::ChestType));
  let f = horizontal_facing(w, s);
  let (side, want) = match t {
    ChestType::Single => return s,
    ChestType::Left => (f.rotate_cw(), ChestType::Right),
    ChestType::Right => (ccw(f), ChestType::Left),
  };
  let paired = w.block(pos.offset(side)).is_some_and(|o| {
    w.kind_of(o) == BlockKind::Chest
      && horizontal_facing(w, o) == f
      && w.value(o, PropertyKey::ChestType) == want.index()
  });
  if paired {
    s
  } else {
    w.with(s, PropertyKey::ChestType, ChestType::Single.index())
  }
}

/// The horizontal facing stored in `s`.
fn horizontal_facing(w: &World, s: BlockStateId) -> Direction {
  Direction::HORIZONTAL
    [usize::from(w.value(s, PropertyKey::HorizontalFacing))]
}

/// `d` turned counter-clockwise (seen from above).
fn ccw(d: Direction) -> Direction {
  d.rotate_cw().opposite()
}

/// The stored value of horizontal direction `d`.
fn facing_value(d: Direction) -> u8 {
  Direction::HORIZONTAL
    .iter()
    .position(|&h| h == d)
    .unwrap_or_else(|| panic!("{d:?} is not horizontal")) as u8
}

/// Whether the block `ctx` places takes the top half of its cell: a
/// Down face gives top, an Up face bottom, and a horizontal face top
/// when the hit lies above the middle of the cell (Spec 4.4.2 (L1598)).
fn takes_top_half(ctx: &PlaceContext) -> bool {
  match ctx.face {
    Direction::Down => true,
    Direction::Up => false,
    _ => ctx.hit.y - ctx.hit.y.floor() > 0.5,
  }
}

/// A slab merging into a single slab of its kind, or a snow layer
/// added to a stack (Spec 4.4.2 (L1598), 4.4.3 (L1611)).
///
/// A slab merges only when its half equals the half of the slab it
/// meets (Spec 4.4.2 (L1598)). A slab in the target cell merges on any
/// face. A slab in the clicked cell merges only on the face that opens
/// it: Up for a bottom slab, Down for a top slab.
fn merge(w: &World, ctx: &PlaceContext) -> Option<(BlockPos, BlockStateId)> {
  let blocks = &w.content().blocks;
  let kind = ctx.block;
  for cell in [ctx.against, ctx.pos] {
    let Some(s) = w.block(cell) else {
      continue;
    };
    if blocks.kind_of(s) != kind {
      continue;
    }
    let clicked_into = cell == ctx.pos;
    if model_of(w, s) == BlockModel::Slab {
      let t = SlabType::from_index(w.value(s, PropertyKey::SlabType));
      let top = takes_top_half(ctx);
      let (open_side, same_half) = match t {
        SlabType::Bottom => (ctx.face == Direction::Up, !top),
        SlabType::Top => (ctx.face == Direction::Down, top),
        SlabType::Double => (false, false),
      };
      if same_half && (clicked_into || open_side) {
        let double =
          w.with(s, PropertyKey::SlabType, SlabType::Double.index());
        return Some((cell, w.with(double, PropertyKey::Waterlogged, 0)));
      }
    }
    if kind == BlockKind::SnowLayer {
      let layers = w.value(s, PropertyKey::Layers);
      let opens = clicked_into || ctx.face == Direction::Up;
      if opens && layers < MAX_SNOW_LAYERS {
        return Some((cell, w.with(s, PropertyKey::Layers, layers + 1)));
      }
    }
  }
  None
}

/// The states a placement writes: the block first, then any second
/// half or chest partner.
fn placement(
  w: &World,
  ctx: &PlaceContext,
) -> Result<Vec<(BlockPos, BlockStateId)>, PlaceError> {
  let target = ctx.pos;
  let horizontal_face = ctx.face.axis() != haiku_core::Axis::Y;
  let kind = match (ctx.block, horizontal_face, ctx.face) {
    (BlockKind::Torch, true, _) => BlockKind::WallTorch,
    (BlockKind::SoulTorch, true, _) => BlockKind::SoulWallTorch,
    (BlockKind::CopperTorch, true, _) => BlockKind::CopperWallTorch,
    (
      BlockKind::Torch | BlockKind::SoulTorch | BlockKind::CopperTorch,
      false,
      Direction::Down,
    ) => return Err(PlaceError::CannotSurvive),
    (k, _, _) => k,
  };
  let blocks = &w.content().blocks;
  let def = blocks.def(blocks.id(kind));
  let look = Direction::from_yaw(ctx.yaw);
  let top_half = takes_top_half(ctx);
  let mut s = def.default_state;
  for spec in def.properties {
    let v = match spec.key {
      PropertyKey::Axis => ctx.face.axis().index(),
      PropertyKey::HorizontalFacing => {
        let d = match def.model {
          BlockModel::Stairs | BlockModel::FenceGate | BlockModel::Bed => {
            look
          }
          BlockModel::Ladder | BlockModel::WallTorch => {
            if !horizontal_face {
              return Err(PlaceError::CannotSurvive);
            }
            ctx.face
          }
          BlockModel::Cocoa => {
            if !horizontal_face {
              return Err(PlaceError::CannotSurvive);
            }
            ctx.face.opposite()
          }
          _ => look.opposite(),
        };
        facing_value(d)
      }
      PropertyKey::Facing => ctx.face.index() as u8,
      PropertyKey::Half => {
        if top_half {
          Half::Top.index()
        } else {
          Half::Bottom.index()
        }
      }
      PropertyKey::SlabType => {
        if top_half {
          SlabType::Top.index()
        } else {
          SlabType::Bottom.index()
        }
      }
      PropertyKey::Waterlogged => {
        let water = w
          .fluid(target)
          .is_some_and(|f| f.kind == FluidKind::Water && f.is_source());
        u8::from(water)
      }
      PropertyKey::Persistent => 1,
      PropertyKey::Hanging => u8::from(ctx.face == Direction::Down),
      PropertyKey::Up
      | PropertyKey::North
      | PropertyKey::East
      | PropertyKey::South
      | PropertyKey::West
        if def.model == BlockModel::Vine =>
      {
        let attach = if ctx.face == Direction::Down {
          Direction::Up
        } else {
          ctx.face.opposite()
        };
        let key = match attach {
          Direction::Up => PropertyKey::Up,
          Direction::North => PropertyKey::North,
          Direction::East => PropertyKey::East,
          Direction::South => PropertyKey::South,
          Direction::West => PropertyKey::West,
          Direction::Down => return Err(PlaceError::CannotSurvive),
        };
        u8::from(spec.key == key)
      }
      _ => continue,
    };
    s = blocks.with_value(s, spec.key, v);
  }
  let s = shape(w, s, target);
  let mut parts = vec![(target, s)];
  if lower_half(w, s).is_some() {
    let up = w.with(
      s,
      PropertyKey::DoubleBlockHalf,
      DoubleBlockHalf::Upper.index(),
    );
    parts.push((target.offset(Direction::Up), up));
  }
  if blocks.value(s, PropertyKey::BedPart).is_some() {
    let f = horizontal_facing(w, s);
    let head = w.with(s, PropertyKey::BedPart, BedPart::Head.index());
    parts.push((target.offset(f), head));
  }
  if kind == BlockKind::Chest && !ctx.sneaking {
    pair_chest(w, &mut parts);
  }
  Ok(parts)
}

/// Pairs a new single chest with a single chest beside it facing the
/// same way (Spec 4.4.12 (L1741)).
fn pair_chest(w: &World, parts: &mut Vec<(BlockPos, BlockStateId)>) {
  let (pos, s) = parts[0];
  let f = horizontal_facing(w, s);
  for (side, mine, theirs) in [
    (f.rotate_cw(), ChestType::Left, ChestType::Right),
    (ccw(f), ChestType::Right, ChestType::Left),
  ] {
    let n = pos.offset(side);
    let Some(o) = w.block(n) else {
      continue;
    };
    let single = w.kind_of(o) == BlockKind::Chest
      && horizontal_facing(w, o) == f
      && w.value(o, PropertyKey::ChestType) == ChestType::Single.index();
    if single {
      parts[0].1 = w.with(s, PropertyKey::ChestType, mine.index());
      parts.push((n, w.with(o, PropertyKey::ChestType, theirs.index())));
      return;
    }
  }
}

/// Fails with `Obstructed` when the collision shape of `s` at `pos`
/// meets an entity box.
fn check_blockers(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
  blockers: &[Aabb],
) -> Result<(), PlaceError> {
  let blocks = &w.content().blocks;
  let offset =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  for b in blocks.shape(blocks.info(s).collision) {
    let placed = b.offset(offset);
    if blockers.iter().any(|e| e.intersects(&placed)) {
      return Err(PlaceError::Obstructed);
    }
  }
  Ok(())
}

/// The state whose loot a break yields: the lower half of a tall plant
/// and the head of a bed drop for the whole block (Spec 4.1.3 (L1469)).
fn loot_state(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  let blocks = &w.content().blocks;
  if lower_half(w, s) == Some(false) {
    if let Some(o) = w.block(pos.offset(Direction::Down)) {
      if blocks.block_of(o) == blocks.block_of(s) {
        return o;
      }
    }
  }
  if blocks.value(s, PropertyKey::BedPart) == Some(BedPart::Foot.index()) {
    let head = pos.offset(horizontal_facing(w, s));
    if let Some(o) = w.block(head) {
      if blocks.block_of(o) == blocks.block_of(s) {
        return o;
      }
    }
  }
  s
}

/// Broken ice leaves water over a motion-blocking or fluid block
/// (Spec 4.4.3 (L1612), 5.13.2 (L2316)).
fn water_stays_under_ice(w: &World, pos: BlockPos) -> bool {
  match w.info_at(pos.offset(Direction::Down)) {
    Some(info) => {
      info.flags.contains(StateFlags::MOTION_BLOCKING)
        || info.fluid.is_some()
    }
    None => false,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use crate::{SetBlockFlags, WorldEvent};
  use haiku_content::{CropKind, RockKind, TallFlower};

  fn ctx(
    block: BlockKind,
    against: BlockPos,
    face: Direction,
  ) -> PlaceContext {
    PlaceContext {
      block,
      pos: against.offset(face),
      against,
      face,
      hit: against.center(),
      yaw: 0.0,
      pitch: 45.0,
      sneaking: false,
      blockers: Vec::new(),
    }
  }

  fn ground() -> BlockPos {
    BlockPos::new(2, SURFACE, 2)
  }

  #[test]
  fn placing_a_block_on_grass() {
    let mut w = flat_world();
    let s = w
      .place_block(&ctx(BlockKind::Dirt, ground(), Direction::Up))
      .expect("placed");
    assert_eq!(s, w.state_of(BlockKind::Dirt));
    assert_eq!(w.block(ground().offset(Direction::Up)), Some(s));
  }

  #[test]
  fn placing_into_a_solid_block_is_refused() {
    let mut w = flat_world();
    let mut c = ctx(BlockKind::Dirt, ground(), Direction::Up);
    c.pos = ground();
    assert_eq!(w.place_block(&c), Err(PlaceError::NotReplaceable));
  }

  #[test]
  fn placing_over_an_entity_is_obstructed() {
    let mut w = flat_world();
    let mut c = ctx(BlockKind::Dirt, ground(), Direction::Up);
    let feet = ground().offset(Direction::Up).center();
    c.blockers.push(Aabb::of_body(
      Vec3::new(feet.x, feet.y - 0.5, feet.z),
      0.6,
      1.8,
    ));
    assert_eq!(w.place_block(&c), Err(PlaceError::Obstructed));
  }

  #[test]
  fn torches_need_support_and_pop_without_it() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::Torch, roof, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
    put_kind(&mut w, roof, BlockKind::Air);
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let wall = ctx(BlockKind::Torch, side, Direction::East);
    w.place_block(&wall).expect("wall torch");
    let torch = side.offset(Direction::East);
    assert_eq!(w.kind_at(torch), Some(BlockKind::WallTorch));
    w.drain_events();
    w.set_block(side, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    assert_eq!(w.kind_at(torch), Some(BlockKind::Air));
    assert!(matches!(
      w.drain_events().as_slice(),
      [WorldEvent::DropItems { .. }]
    ));
  }

  #[test]
  fn spec_4_4_2_two_bottom_slabs_make_a_double_slab() {
    let mut w = flat_world();
    let slab = BlockKind::RockSlab(RockKind::Stone);
    w.place_block(&ctx(slab, ground(), Direction::Up))
      .expect("slab");
    let first = ground().offset(Direction::Up);
    let mut again = ctx(slab, first, Direction::Up);
    again.hit = Vec3::new(2.5, f64::from(SURFACE) + 1.5, 2.5);
    let s = w.place_block(&again).expect("merged");
    assert_eq!(w.block(first), Some(s));
    assert_eq!(w.value(s, PropertyKey::SlabType), SlabType::Double.index());
  }

  #[test]
  fn a_top_slab_clicked_into_a_bottom_slab_does_not_double_it() {
    let mut w = flat_world();
    let slab = BlockKind::RockSlab(RockKind::Stone);
    w.place_block(&ctx(slab, ground(), Direction::Up))
      .expect("slab");
    let cell = ground().offset(Direction::Up);
    let side = cell.offset(Direction::East);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let mut c = ctx(slab, side, Direction::West);
    c.hit = Vec3::new(
      f64::from(side.x),
      f64::from(cell.y) + 0.75,
      f64::from(side.z) + 0.5,
    );
    assert_eq!(w.place_block(&c), Err(PlaceError::NotReplaceable));
    let s = w.block(cell).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::SlabType), SlabType::Bottom.index());
  }

  #[test]
  fn a_bottom_slab_clicked_into_from_the_side_low_doubles_it() {
    let mut w = flat_world();
    let slab = BlockKind::RockSlab(RockKind::Stone);
    w.place_block(&ctx(slab, ground(), Direction::Up))
      .expect("slab");
    let cell = ground().offset(Direction::Up);
    let side = cell.offset(Direction::East);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let mut c = ctx(slab, side, Direction::West);
    c.hit = Vec3::new(
      f64::from(side.x),
      f64::from(cell.y) + 0.25,
      f64::from(side.z) + 0.5,
    );
    let s = w.place_block(&c).expect("merged");
    assert_eq!(w.block(cell), Some(s));
    assert_eq!(w.value(s, PropertyKey::SlabType), SlabType::Double.index());
  }

  #[test]
  fn two_top_slabs_make_a_double_slab() {
    let mut w = flat_world();
    let slab = BlockKind::RockSlab(RockKind::Stone);
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    w.place_block(&ctx(slab, roof, Direction::Down))
      .expect("top slab");
    let cell = roof.offset(Direction::Down);
    let s = w
      .place_block(&ctx(slab, roof, Direction::Down))
      .expect("merged");
    assert_eq!(w.block(cell), Some(s));
    assert_eq!(w.value(s, PropertyKey::SlabType), SlabType::Double.index());
  }

  #[test]
  fn a_bottom_slab_clicked_from_the_side_places_beside_it() {
    let mut w = flat_world();
    let slab = BlockKind::RockSlab(RockKind::Stone);
    w.place_block(&ctx(slab, ground(), Direction::Up))
      .expect("slab");
    let cell = ground().offset(Direction::Up);
    let beside = cell.offset(Direction::East);
    let mut c = ctx(slab, cell, Direction::East);
    c.hit = Vec3::new(
      f64::from(cell.x) + 1.0,
      f64::from(cell.y) + 0.25,
      f64::from(cell.z) + 0.5,
    );
    let s = w.place_block(&c).expect("placed beside");
    assert_eq!(w.block(beside), Some(s));
    assert_eq!(w.value(s, PropertyKey::SlabType), SlabType::Bottom.index());
    let kept = w.block(cell).expect("loaded");
    let kept_type = w.value(kept, PropertyKey::SlabType);
    assert_eq!(kept_type, SlabType::Bottom.index());
  }

  #[test]
  fn spec_4_4_3_snow_layers_stack_to_8() {
    let mut w = flat_world();
    let at = ground().offset(Direction::Up);
    w.place_block(&ctx(BlockKind::SnowLayer, ground(), Direction::Up))
      .expect("snow");
    for n in 2..=8 {
      let s = w
        .place_block(&ctx(BlockKind::SnowLayer, at, Direction::Up))
        .expect("layer");
      assert_eq!(w.value(s, PropertyKey::Layers), n);
    }
    assert_eq!(
      w.value(w.block(ground()).expect("loaded"), PropertyKey::Snowy),
      1
    );
  }

  #[test]
  fn spec_4_1_9_placing_into_water_waterlogs() {
    let mut w = flat_world();
    put_kind(&mut w, ground().offset(Direction::Up), BlockKind::Water);
    let mut c = ctx(
      BlockKind::RockSlab(RockKind::Stone),
      ground(),
      Direction::Up,
    );
    c.hit = Vec3::new(2.5, f64::from(SURFACE) + 1.0, 2.5);
    let s = w.place_block(&c).expect("slab");
    assert_eq!(w.value(s, PropertyKey::Waterlogged), 1);
  }

  #[test]
  fn tall_plants_place_two_halves_and_break_together() {
    let mut w = flat_world();
    let k = BlockKind::TallFlower(TallFlower::Lilac);
    w.place_block(&ctx(k, ground(), Direction::Up))
      .expect("lilac");
    let low = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(low.offset(Direction::Up)), Some(k));
    w.drain_events();
    let b = w
      .break_block(
        low.offset(Direction::Up),
        BreakContext {
          tool_correct: true,
          shears: false,
          drop_items: true,
        },
      )
      .expect("broken");
    assert_eq!(b.drops.len(), 1);
    assert_eq!(w.kind_at(low), Some(BlockKind::Air));
    assert!(w.drain_events().is_empty());
  }

  #[test]
  fn fences_connect_to_fences_and_solid_faces() {
    let mut w = flat_world();
    let fence = BlockKind::Fence(WoodType::Oak);
    let a = ground().offset(Direction::Up);
    w.place_block(&ctx(fence, ground(), Direction::Up))
      .expect("fence");
    w.place_block(&ctx(fence, ground().add(1, 0, 0), Direction::Up))
      .expect("fence");
    let s = w.block(a).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::East), 1);
    assert_eq!(w.value(s, PropertyKey::West), 0);
    put_kind(&mut w, a.add(0, 0, -1), BlockKind::Rock(RockKind::Stone));
    let s = w.block(a).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::North), 1);
  }

  #[test]
  fn crops_need_farmland() {
    let w = flat_world();
    let wheat = w.state_of(BlockKind::Crop(CropKind::Wheat));
    assert!(!w.can_survive(wheat, ground().offset(Direction::Up)));
  }

  #[test]
  fn break_block_drops_and_refuses_bedrock() {
    let mut w = flat_world();
    let b = w
      .break_block(
        ground(),
        BreakContext {
          tool_correct: true,
          shears: false,
          drop_items: true,
        },
      )
      .expect("broken");
    assert_eq!(b.old, w.state_of(BlockKind::GrassBlock));
    assert_eq!(b.drops.len(), 1);
    let bedrock = BlockPos::new(0, -64, 0);
    assert_eq!(
      w.break_block(
        bedrock,
        BreakContext {
          tool_correct: true,
          shears: false,
          drop_items: true,
        }
      ),
      Err(WorldError::Unbreakable(bedrock))
    );
  }

  #[test]
  fn spec_4_4_3_broken_ice_over_ground_leaves_water() {
    let mut w = flat_world();
    let at = ground().offset(Direction::Up);
    put_kind(&mut w, at, BlockKind::Ice);
    w.break_block(
      at,
      BreakContext {
        tool_correct: false,
        shears: false,
        drop_items: true,
      },
    )
    .expect("broken");
    assert_eq!(w.kind_at(at), Some(BlockKind::Water));
  }

  #[test]
  fn spec_4_4_3_farmland_under_a_solid_block_reverts() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Farmland);
    put_kind(
      &mut w,
      ground().offset(Direction::Up),
      BlockKind::Rock(RockKind::Stone),
    );
    assert_eq!(w.kind_at(ground()), Some(BlockKind::Dirt));
  }

  #[test]
  fn chests_pair_with_a_single_neighbour() {
    let mut w = flat_world();
    w.place_block(&ctx(BlockKind::Chest, ground(), Direction::Up))
      .expect("chest");
    w.place_block(&ctx(
      BlockKind::Chest,
      ground().add(1, 0, 0),
      Direction::Up,
    ))
    .expect("chest");
    let a = w.block(ground().offset(Direction::Up)).expect("loaded");
    let b = w.block(ground().add(1, 1, 0)).expect("loaded");
    assert_ne!(
      w.value(a, PropertyKey::ChestType),
      ChestType::Single.index()
    );
    assert_ne!(
      w.value(b, PropertyKey::ChestType),
      ChestType::Single.index()
    );
    w.set_block(
      ground().add(1, 1, 0),
      BlockStateId::AIR,
      SetBlockFlags::DEFAULT,
    )
    .expect("loaded");
    let a = w.block(ground().offset(Direction::Up)).expect("loaded");
    assert_eq!(
      w.value(a, PropertyKey::ChestType),
      ChestType::Single.index()
    );
  }

  #[test]
  fn solid_faces_of_slabs() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::RockSlab(RockKind::Stone));
    assert!(!solid_face(&w, p, Direction::Up));
    assert!(solid_face(&w, p, Direction::Down));
    assert!(solid_face(&w, ground(), Direction::Up));
  }

  /// Writes state `s` at `p` and lights it, as a placement does.
  fn put_state(w: &mut World, p: BlockPos, s: BlockStateId) {
    w.set_block(p, s, SetBlockFlags::DEFAULT).expect("loaded");
    w.process_light(usize::MAX);
  }

  #[test]
  fn top_and_double_slabs_are_solid_on_top_and_bottom_slabs_are_not() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let blocks = &w.content().blocks;
    let bottom = blocks.default_state(BlockKind::RockSlab(RockKind::Stone));
    let top = blocks.with_value(
      bottom,
      PropertyKey::SlabType,
      SlabType::Top.index(),
    );
    let double = blocks.with_value(
      bottom,
      PropertyKey::SlabType,
      SlabType::Double.index(),
    );
    put_state(&mut w, p, top);
    assert!(solid_face(&w, p, Direction::Up), "a top slab has no top");
    put_state(&mut w, p, double);
    assert!(solid_face(&w, p, Direction::Up), "a double slab has no top");
    put_state(&mut w, p, bottom);
    assert!(!solid_face(&w, p, Direction::Up), "a bottom slab has a top");
  }

  #[test]
  fn upside_down_stairs_are_solid_on_top_and_bottom_stairs_are_not() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let blocks = &w.content().blocks;
    let stairs =
      blocks.default_state(BlockKind::RockStairs(RockKind::Stone));
    let upper =
      blocks.with_value(stairs, PropertyKey::Half, Half::Top.index());
    put_state(&mut w, p, upper);
    assert!(
      solid_face(&w, p, Direction::Up),
      "upside-down stairs: no top"
    );
    assert!(
      !solid_face(&w, p, Direction::Down),
      "its underside is solid"
    );
    put_state(&mut w, p, stairs);
    assert!(
      !solid_face(&w, p, Direction::Up),
      "bottom stairs have a top"
    );
    assert!(
      solid_face(&w, p, Direction::Down),
      "bottom stairs: no bottom"
    );
  }

  #[test]
  fn a_torch_sticks_to_the_back_of_stairs_and_not_to_the_open_front() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let stairs = w
      .content()
      .blocks
      .default_state(BlockKind::RockStairs(RockKind::Stone));
    put_state(&mut w, p, stairs);
    let sides = [
      Direction::North,
      Direction::South,
      Direction::East,
      Direction::West,
    ];
    let mut held = 0;
    for side in sides {
      if w.place_block(&ctx(BlockKind::Torch, p, side)).is_ok() {
        held += 1;
      }
    }
    assert_eq!(held, 1, "torches stick to {held} sides of the stairs");
  }
}
