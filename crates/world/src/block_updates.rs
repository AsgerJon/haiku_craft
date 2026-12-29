//! Placement states, neighbour shapes, survival, and breaking (Spec
//! 4.1, 4.2, 4.3, 4.4); free functions serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  consumers, coral, diode, fence_gate, fire_spread, fluid_flow,
  gravity_blocks,
  nether_portal, piston, rail, random_ticks, redstone, redstone_torch,
  sculk, sign, switch,
  triggered, tripwire, BreakContext, BrokenBlock, PlaceContext, PlaceError,
  World, WorldError,
};
use haiku_content::{
  AttachFace, BedPart, BlockKind, BlockModel, BlockStateId, BlockTag,
  ChestType,
  CropKind, DoubleBlockHalf, DropContext, FluidKind, Half, PropertyKey,
  PottedPlant, RockKind, SlabType, SmallFlower, StairsShape, StateFlags,
  WallSide,
  WoodType,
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
  let full = StateFlags::FULL_CUBE;
  if w.content().blocks.info(s).flags.contains(full) {
    redstone::wake_wire_beside(w, pos);
    // R305: the consumers beside a full cube are queued with the change, in
    // `World::queue_updates`, not here, so a consumer cannot wake the
    // consumer that woke it (L2124, L2127; 5.7.3).
    // R310: a carried cube powers the rails beside it (L2124, 5.12.1).
    rail::wake_beside(w, pos);
  }
  // R303: a change within two blocks can change the power that a torch's
  // mount receives, so the torches near it wake. A torch wakes no torch.
  if !kind.is_redstone_torch() {
    redstone_torch::queue_torches_near(w, pos);
  }
  // R304: a change within two blocks can change a diode's input through a
  // full cube, so the diodes near it wake. A diode wakes no diode.
  if !kind.is_diode() {
    diode::queue_diodes_near(w, pos);
  }
  // R307: a triggered block reads the cell above it, so a change beside
  // that cell wakes the triggered block below it.
  triggered::queue_near(w, pos);
  // R309: a piston reads its power and pushes or pulls its line (L2256). Its
  // head goes when the base that holds it goes (L2265). Neither needs
  // support, so they come before the support check.
  piston::queue_near(w, pos);
  if kind.is_piston() {
    piston::update(w, pos, s);
    return;
  }
  if kind == BlockKind::PistonHead {
    piston::update_head(w, pos, s);
    return;
  }
  if !support_ok(w, s, pos) && !is_snow_on_ice(w, kind, pos) {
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
  // R310: a rail settles the Powered flags of its chain (L2295). Its shape
  // was settled above, and a rail has no scheduled tick.
  if kind.is_rail() {
    rail::settle_chain(w, pos);
    return;
  }
  if kind == BlockKind::RedstoneWire {
    redstone::update_wire(w, pos, s);
    return;
  }
  // R303: a torch schedules or cancels its toggle (L2180).
  if kind.is_redstone_torch() {
    redstone_torch::update(w, pos, s);
    return;
  }
  // R304: a diode schedules or cancels its output change (L2190, L2198).
  if kind.is_diode() {
    diode::update(w, pos, s);
    return;
  }
  // R307: a dispenser, dropper, or crafter follows its power and schedules
  // its action 4 ticks after a rising signal (L2273, L2274, L2241).
  if kind.is_triggered_block() {
    triggered::update(w, pos, s);
    return;
  }
  // R305: a lamp, copper bulb, note block, or TNT reads its power (L2161 to
  // L2169). An observer has no neighbour rule: it watches its front cell
  // through `World::write` (`observer.rs`).
  if kind.is_power_consumer() {
    // R572: a waterlogged trapdoor flows as a source (L1512; water flow 4,
    // 8.3). Its tick is kept when the power changes the panel, since the
    // block stays the same.
    if w.content().blocks.info(s).fluid.is_some() {
      fluid_flow::schedule(w, pos, s);
    }
    consumers::update(w, pos, s);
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
    // R376: live coral without water beside it is due to die (L1753).
    _ if kind.is_live_coral() => coral::schedule(w, pos, s),
    // R679: a catalyst that a piston moved in its bloom ends it here.
    BlockKind::SculkCatalyst => sculk::schedule_end(w, pos, s),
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
    if w.is_warded(cell) {
      return Err(PlaceError::Warded);
    }
    w.put(cell, merged);
    return Ok(merged);
  }
  let current = w.block(ctx.pos).expect("loaded");
  // R680: a vein takes one face after the other (`merge`). One that has the
  // face already stays as it is, and the item in the hand.
  let same_vein = w.kind_of(current) == ctx.block
    && model_of(w, current) == BlockModel::Multiface;
  if same_vein || !replaceable(w, current) {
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
    // R572: only the partner of a new chest is written over a block, the
    // chest it pairs with (`pair_chest`). The head of a bed and an upper
    // half need a free cell, also beside a block of their own kind.
    let partner = w.kind_of(st).is_chest()
      && w.content().blocks.block_of(old) == w.content().blocks.block_of(st);
    if p != ctx.pos && !replaceable(w, old) && !partner {
      return Err(PlaceError::NotReplaceable);
    }
    if !support_ok(w, st, p) {
      return Err(PlaceError::CannotSurvive);
    }
    check_blockers(w, st, p, &ctx.blockers)?;
    // R602: no part of the block may come to lie in a ward.
    if w.is_warded(p) {
      return Err(PlaceError::Warded);
    }
  }
  let cells: Vec<BlockPos> = parts.iter().map(|&(p, _)| p).collect();
  for (p, st) in parts {
    w.put_quiet(p, st);
  }
  w.notify_placed(&cells);
  Ok(main)
}

/// Breaks the block at `pos` for a player (Spec 4.1.1, 4.1.3).
///
/// Ice leaves water, except where Silk Touch lifts it whole (L1612, L2316;
/// R675).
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
  if def.hardness < 0.0 || w.is_warded(pos) {
    return Err(WorldError::Unbreakable(pos));
  }
  // R311: shears disarm an armed tripwire string and leave it in place, so
  // nothing drops (L2217). A disarmed string breaks as any block does.
  if ctx.shears
    && w.kind_of(s) == BlockKind::Tripwire
    && tripwire::disarm(w, pos)
  {
    return Ok(BrokenBlock {
      old: s,
      drops: Vec::new(),
      xp: 0,
    });
  }
  let loot = loot_state(w, s, pos);
  let earns = ctx.drop_items && w.rules.block_drops;
  let (drops, xp) = if earns {
    let how = DropContext {
      tool_correct: ctx.tool_correct,
      shears: ctx.shears,
      tool: ctx.tool,
      silk_touch: ctx.silk_touch,
      fortune: ctx.fortune,
      explosion_radius: None,
    };
    let drops = content.block_drops(loot, how, w.rng());
    let xp = content.block_xp(s, how, w.rng());
    (drops, xp)
  } else {
    (Vec::new(), 0)
  };
  let melts = w.kind_of(s) == BlockKind::Ice
    && !ctx.silk_touch
    && water_stays_under_ice(w, pos);
  let rest = if melts {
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
    BlockKind::NetherPortal => nether_portal::portal_supported(w, s, pos),
    BlockKind::SnowLayer => snow_can_survive(w, pos),
    BlockKind::Torch
    | BlockKind::SoulTorch
    | BlockKind::CopperTorch
    | BlockKind::RedstoneTorch => center_support(w, below),
    // APPROX: the spec gives no support rule for candles, so they stand
    // on the floor as torches do (R235).
    BlockKind::Candle | BlockKind::DyedCandle(_) => center_support(w, below),
    // R300: the wire needs a solid top below it (APPROX: the spec names no
    // support rule for the dust).
    BlockKind::RedstoneWire => solid_face(w, below, Direction::Up),
    BlockKind::WallTorch
    | BlockKind::SoulWallTorch
    | BlockKind::CopperWallTorch
    | BlockKind::RedstoneWallTorch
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
    // R301: a lever or button needs a solid face on its mount (L1529).
    k if k.is_switch() => switch::supported(w, s, pos),
    // R311: a tripwire hook needs a solid face on its mount, as a lever does
    // (L2218, L1529; APPROX for the floor and ceiling mounts).
    BlockKind::TripwireHook => switch::supported(w, s, pos),
    // R302: a plate needs a solid top below it (APPROX: the spec names no
    // support rule for plates).
    k if k.is_pressure_plate() => solid_face(w, below, Direction::Up),
    // R304: a diode needs a solid top below it (APPROX: the spec names no
    // support rule for diodes, as for the dust and the plates).
    k if k.is_diode() => solid_face(w, below, Direction::Up),
    // R310: a rail needs a solid top below it (APPROX: the spec names no
    // support rule for rails, as for the dust and the plates).
    k if k.is_rail() => solid_face(w, below, Direction::Up),
    BlockKind::Cocoa => {
      let log = pos.offset(horizontal_facing(w, s));
      matches!(
        w.kind_at(log),
        None
          | Some(BlockKind::Log(WoodType::Jungle))
          | Some(BlockKind::Wood(WoodType::Jungle))
      )
    }
    BlockKind::Vine | BlockKind::GlowLichen | BlockKind::ResinClump => {
      vine_attached(w, s, pos)
    }
    BlockKind::SculkVein => faces_attached(w, s, pos, &VEIN_FACES),
    BlockKind::ShelfMushroom => shelf_mushroom_attached(w, s, pos),
    // Nether Wart stands on Soul Sand only (L1793), not farmland (R256).
    BlockKind::Crop(CropKind::NetherWart) => {
      matches!(below_kind, None | Some(BlockKind::SoulSand))
    }
    // The Wither Rose sits on the three dirt-type blocks (L1606, and the
    // dirt-type tag of L1788: Dirt, Coarse Dirt, Rooted Dirt), or on
    // Netherrack, Soul Sand, or Soul Soil (L1685, L1793). Grass, mud, and
    // Farmland do not take it, unlike the other flowers (R259).
    BlockKind::Flower(SmallFlower::WitherRose) => matches!(
      below_kind,
      None
        | Some(BlockKind::Dirt)
        | Some(BlockKind::CoarseDirt)
        | Some(BlockKind::RootedDirt)
        | Some(BlockKind::Rock(RockKind::Netherrack))
        | Some(BlockKind::SoulSand)
        | Some(BlockKind::SoulSoil)
    ),
    BlockKind::Crop(_) | BlockKind::PumpkinStem | BlockKind::MelonStem => {
      matches!(below_kind, None | Some(BlockKind::Farmland))
    }
    BlockKind::SugarCane => sugar_cane_ok(w, pos),
    BlockKind::Azalea | BlockKind::FloweringAzalea => {
      ground || matches!(below_kind, Some(BlockKind::Clay))
    }
    BlockKind::CrimsonFungus
    | BlockKind::WarpedFungus
    | BlockKind::CrimsonRoots
    | BlockKind::WarpedRoots
    | BlockKind::NetherSprouts => {
      ground
        || matches!(
          below_kind,
          Some(BlockKind::CrimsonNylium)
            | Some(BlockKind::WarpedNylium)
            | Some(BlockKind::SoulSoil)
            | Some(BlockKind::Rock(RockKind::Netherrack))
        )
    }
    BlockKind::HangingRoots
    | BlockKind::PaleHangingMoss
    | BlockKind::SporeBlossom => {
      // Hung from the block above, whose underside is solid (R224).
      solid_face(w, pos.offset(Direction::Up), Direction::Down)
    }
    BlockKind::CaveVines | BlockKind::CaveVinesPlant => hanging_vine_ok(
      w,
      pos,
      [BlockKind::CaveVines, BlockKind::CaveVinesPlant],
    ),
    BlockKind::WeepingVines | BlockKind::WeepingVinesPlant => {
      hanging_vine_ok(
        w,
        pos,
        [BlockKind::WeepingVines, BlockKind::WeepingVinesPlant],
      )
    }
    BlockKind::TwistingVines | BlockKind::TwistingVinesPlant => {
      standing_vine_ok(
        w,
        pos,
        [BlockKind::TwistingVines, BlockKind::TwistingVinesPlant],
      )
    }
    BlockKind::AmethystCluster
    | BlockKind::LargeAmethystBud
    | BlockKind::MediumAmethystBud
    | BlockKind::SmallAmethystBud => {
      // Standing on the block below, whose top is solid (R224).
      solid_face(w, below, Direction::Up)
    }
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
    // Small Dripleaf stands on vegetation ground or Clay, as the Azalea does
    // (APPROX, R252: L1793 names the tag without members). Its upper half
    // is held by its lower half (`partner_ok`), as a tall flower's is.
    BlockKind::SmallDripleaf => {
      lower_half(w, s) == Some(false)
        || ground
        || matches!(below_kind, Some(BlockKind::Clay))
    }
    // The Big Dripleaf and its Stem stand on a stem, on vegetation ground,
    // or on Clay (APPROX, R252: L1793 names the tag without members).
    BlockKind::BigDripleaf | BlockKind::BigDripleafStem => {
      matches!(below_kind, Some(BlockKind::BigDripleafStem))
        || ground
        || matches!(below_kind, Some(BlockKind::Clay))
    }
    // The Chorus Plant and the Chorus Flower stand on End Stone only
    // (L1687, L1793; R252).
    BlockKind::ChorusPlant | BlockKind::ChorusFlower => {
      matches!(below_kind, Some(BlockKind::Rock(RockKind::EndStone)))
    }
    // APPROX: the spec gives no support rule for cakes, flower pots, or
    // potted plants, so they stand on a solid top as candles do (R239,
    // R377).
    BlockKind::Cake | BlockKind::FlowerPot | BlockKind::Potted(_) => {
      center_support(w, below)
    }
    // APPROX: the spec gives no support rule for Candle Cakes, so they stand
    // on a solid top as cakes do (R260).
    BlockKind::CandleCake | BlockKind::DyedCandleCake(_) => {
      center_support(w, below)
    }
    // APPROX: the spec gives no support rule for sea pickles or turtle
    // eggs, so they stand on a solid top as candles do (R238).
    BlockKind::SeaPickle | BlockKind::TurtleEgg => center_support(w, below),
    // APPROX: the spec gives no support rule for frogspawn, so it floats
    // on a water source below, as a lily pad does (R238).
    BlockKind::Frogspawn => w
      .fluid(below)
      .is_some_and(|f| f.kind == FluidKind::Water && f.is_source()),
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
    // R372, R420: a door's lower half stands on a solid top face, and its
    // upper half is held by the lower one (`partner_ok`), as a tall flower's
    // is (L1655).
    // R423: the waxed copper door stands as its unwaxed door does.
    BlockKind::WoodDoor(_)
    | BlockKind::IronDoor
    | BlockKind::CopperDoor(_)
    | BlockKind::WaxedCopperDoor(_) => {
      lower_half(w, s) == Some(false) || solid_face(w, below, Direction::Up)
    }
    // APPROX: the spec gives no support rule for trapdoors, so they stand
    // anywhere (R373, R420, R423).
    BlockKind::WoodTrapdoor(_)
    | BlockKind::IronTrapdoor
    | BlockKind::CopperTrapdoor(_)
    | BlockKind::WaxedCopperTrapdoor(_) => true,
    // R374, APPROX: the spec gives no support rule for signs. A standing
    // sign needs a solid top below it, a wall sign the wall behind its
    // facing (as the wall torch, L1667), and a ceiling hanging sign a solid
    // bottom above it.
    BlockKind::WoodSign(_) => solid_face(w, below, Direction::Up),
    k if k.is_wall_sign() => {
      let f = horizontal_facing(w, s);
      solid_face(w, pos.offset(f.opposite()), f)
    }
    BlockKind::WoodHangingSign(_) => {
      solid_face(w, pos.offset(Direction::Up), Direction::Down)
    }
    // R375, APPROX: the spec gives no support rule for banners. A standing
    // banner needs a solid top below it, as a standing sign does (R374), and
    // a wall banner the wall behind its facing.
    BlockKind::Banner(_) => solid_face(w, below, Direction::Up),
    k if k.is_wall_banner() => {
      let f = horizontal_facing(w, s);
      solid_face(w, pos.offset(f.opposite()), f)
    }
    // R376, APPROX: the spec gives no support rule for coral. A coral plant
    // stands on a solid top, as a sea pickle does (R238). A coral fan needs
    // a solid top below it, as a banner does (R375), and a wall fan the wall
    // behind its facing, as a wall banner does.
    BlockKind::CoralPlant(_) | BlockKind::DeadCoralPlant(_) => {
      center_support(w, below)
    }
    BlockKind::CoralFan(_) | BlockKind::DeadCoralFan(_) => {
      solid_face(w, below, Direction::Up)
    }
    BlockKind::CoralWallFan(_) | BlockKind::DeadCoralWallFan(_) => {
      let f = horizontal_facing(w, s);
      solid_face(w, pos.offset(f.opposite()), f)
    }
    BlockKind::LeafLitter => solid_face(w, below, Direction::Up),
    BlockKind::Carpet(_) => below_kind != Some(BlockKind::Air),
    // APPROX: the spec gives no placement rule for anvils, so they stand
    // anywhere. Their fall when unsupported is the FALLS flag (L1504,
    // L1982, R243), not this rule.
    BlockKind::Anvil
    | BlockKind::ChippedAnvil
    | BlockKind::DamagedAnvil => true,
    // Scaffolding stands anywhere: the spec gives no placement rule, and
    // its fall when unsupported is not built (L2005, R230).
    BlockKind::Scaffolding => true,
    // A composter stands anywhere: the spec gives no placement rule (APPROX,
    // R231). Its walls need no floor, as the block below forms it.
    BlockKind::Composter => true,
    // A bee nest or beehive stands anywhere: the spec gives no placement
    // rule (APPROX, R232).
    BlockKind::BeeNest | BlockKind::Beehive => true,
    // The utility blocks stand anywhere: the spec gives no placement rule
    // (APPROX, R233).
    BlockKind::NoteBlock
    | BlockKind::Jukebox
    | BlockKind::SmithingTable
    | BlockKind::FletchingTable
    | BlockKind::CartographyTable
    | BlockKind::Loom
    | BlockKind::Grindstone
    | BlockKind::Target
    | BlockKind::RedstoneLamp => true,
    // A shulker box stands anywhere: the spec gives no placement rule
    // (APPROX, R237).
    BlockKind::ShulkerBox | BlockKind::DyedShulkerBox(_) => true,
    // The Dispenser, Dropper, and Observer stand anywhere: the spec gives no
    // placement rule (APPROX, R234).
    BlockKind::Dispenser | BlockKind::Dropper | BlockKind::Observer => true,
    // The Crafter and the Enchanting Table stand anywhere: the spec gives no
    // placement rule (APPROX, R244).
    BlockKind::Crafter | BlockKind::EnchantingTable => true,
    // A cauldron and a brewing stand stand anywhere: the spec gives no
    // placement rule (APPROX, R245).
    BlockKind::Cauldron | BlockKind::BrewingStand => true,
    // A hopper, a lectern, and a bell stand anywhere: the spec gives no
    // placement rule (APPROX, R246). The bell's attachment (L1536) is not
    // built, so it is one centred box.
    BlockKind::Hopper | BlockKind::Lectern | BlockKind::Bell => true,
    // A pointed dripstone and a sulfur spike stand anywhere: the spec gives
    // no placement rule for them (APPROX, R250). Their fall when the face
    // they hang from or stand on is lost (L1504, L1589) is not built, so an
    // unsupported spike stays where it is (a gap, R250).
    BlockKind::PointedDripstone | BlockKind::SulfurSpike => true,
    // A campfire, a soul campfire, a decorated pot, and a dried ghast stand
    // anywhere: the spec gives no placement rule for them (APPROX, R253).
    BlockKind::Campfire
    | BlockKind::SoulCampfire
    | BlockKind::DecoratedPot
    | BlockKind::DriedGhast => true,
    // A beacon and a conduit stand anywhere: the spec gives no placement
    // rule for them (APPROX, R258).
    BlockKind::Beacon | BlockKind::Conduit => true,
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

/// Whether a block of `kind` at `pos` is snow that lies on ice (R581).
///
/// The world lays snow on the water that it freezes (L614), while snow
/// may not be put on ice (L1611). So nobody can place it there, and what
/// the world has laid stays until the ice under it goes. Before, the first
/// change beside such a layer popped it, that change popped the layers
/// beside it, and a whole frozen sea dropped its snow at once.
fn is_snow_on_ice(w: &World, kind: BlockKind, pos: BlockPos) -> bool {
  let below = pos.offset(Direction::Down);
  kind == BlockKind::SnowLayer && w.kind_at(below) == Some(BlockKind::Ice)
}

/// The covered faces of a vine, each with the direction of its face.
const VINE_FACES: [(PropertyKey, Direction); 5] = [
  (PropertyKey::Up, Direction::Up),
  (PropertyKey::North, Direction::North),
  (PropertyKey::East, Direction::East),
  (PropertyKey::South, Direction::South),
  (PropertyKey::West, Direction::West),
];

/// The faces of a sculk vein, each with its direction (R680).
const VEIN_FACES: [(PropertyKey, Direction); 6] = [
  (PropertyKey::Up, Direction::Up),
  (PropertyKey::North, Direction::North),
  (PropertyKey::East, Direction::East),
  (PropertyKey::South, Direction::South),
  (PropertyKey::West, Direction::West),
  (PropertyKey::Down, Direction::Down),
];

/// The four side faces of a shelf mushroom, each with its direction (R226).
const SHELF_SIDE_FACES: [(PropertyKey, Direction); 4] = [
  (PropertyKey::North, Direction::North),
  (PropertyKey::East, Direction::East),
  (PropertyKey::South, Direction::South),
  (PropertyKey::West, Direction::West),
];

/// The key of the face of a sculk vein toward `side` (R680).
pub(crate) fn vein_key(side: Direction) -> PropertyKey {
  match side {
    Direction::Up => PropertyKey::Up,
    Direction::North => PropertyKey::North,
    Direction::East => PropertyKey::East,
    Direction::South => PropertyKey::South,
    Direction::West => PropertyKey::West,
    Direction::Down => PropertyKey::Down,
  }
}

/// The sculk vein `s` without the faces that have nothing behind them
/// (R680).
fn vein_shape(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  VEIN_FACES.iter().fold(s, |left, &(key, d)| {
    if solid_face(w, pos.offset(d), d.opposite()) {
      left
    } else {
      w.with(left, key, 0)
    }
  })
}

/// A vine needs a solid block behind one of its covered faces.
fn vine_attached(w: &World, s: BlockStateId, pos: BlockPos) -> bool {
  faces_attached(w, s, pos, &VINE_FACES)
}

/// A shelf mushroom needs a solid block behind one of its side faces. It
/// never holds its top face, so a state with the top set is unsupported
/// (R226, APPROX: the spec names no face). It grows on poplar logs (L817),
/// and is a multiface built like Glow Lichen (R225) with the top left out.
fn shelf_mushroom_attached(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> bool {
  w.value(s, PropertyKey::Up) == 0
    && faces_attached(w, s, pos, &SHELF_SIDE_FACES)
}

/// Whether a face of `s` in `faces` is set and has a solid block behind it.
fn faces_attached(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
  faces: &[(PropertyKey, Direction)],
) -> bool {
  faces.iter().any(|&(key, d)| {
    w.value(s, key) == 1 && solid_face(w, pos.offset(d), d.opposite())
  })
}

/// A hanging vine hangs from a solid underside above, or from a vine of
/// its own family above (R251, APPROX: the spec names no attachment).
fn hanging_vine_ok(
  w: &World,
  pos: BlockPos,
  family: [BlockKind; 2],
) -> bool {
  let above = pos.offset(Direction::Up);
  solid_face(w, above, Direction::Down)
    || w.kind_at(above).is_some_and(|k| family.contains(&k))
}

/// A standing vine stands on a solid top below, or on a vine of its own
/// family below (R251, APPROX: the spec names no attachment).
fn standing_vine_ok(
  w: &World,
  pos: BlockPos,
  family: [BlockKind; 2],
) -> bool {
  let below = pos.offset(Direction::Down);
  solid_face(w, below, Direction::Up)
    || w.kind_at(below).is_some_and(|k| family.contains(&k))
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
/// connections, a gate lowered beside a wall, stairs corners, the faces of a
/// sculk vein (R680), snowy grass, chest pairs, and farmland under a solid
/// block (Spec 4.3, 4.4.3).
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
    // R625: a gate is lowered beside a wall (L1659).
    BlockModel::FenceGate => return fence_gate::shape(w, s, pos),
    BlockModel::Stairs => {
      let shape = stairs_shape(w, s, pos);
      return w.with(s, PropertyKey::StairsShape, shape.index());
    }
    BlockModel::Multiface => return vein_shape(w, s, pos),
    _ => {}
  }
  match kind {
    BlockKind::RedstoneWire => redstone::shape(w, s, pos),
    // R310: a rail takes its shape from its links (L1534).
    k if k.is_rail() => rail::shape(w, s, pos),
    BlockKind::GrassBlock => {
      let snowy = matches!(
        w.kind_at(pos.offset(Direction::Up)),
        Some(BlockKind::SnowLayer) | Some(BlockKind::SnowBlock)
      );
      w.with(s, PropertyKey::Snowy, u8::from(snowy))
    }
    k if k.is_chest() => chest_shape(w, s, pos),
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
/// facing. The partner must be a chest of the same kind (R242).
fn chest_shape(w: &World, s: BlockStateId, pos: BlockPos) -> BlockStateId {
  let t = ChestType::from_index(w.value(s, PropertyKey::ChestType));
  let f = horizontal_facing(w, s);
  let kind = w.kind_of(s);
  let (side, want) = match t {
    ChestType::Single => return s,
    ChestType::Left => (f.rotate_cw(), ChestType::Right),
    ChestType::Right => (ccw(f), ChestType::Left),
  };
  let paired = w.block(pos.offset(side)).is_some_and(|o| {
    w.kind_of(o) == kind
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

/// The way a block with six facings looks when `ctx` places it.
///
/// Most look away from the face they are set against: a rod, a piston, and a
/// shulker box, whose lid opens that way (the owner, R681). A container with
/// a front turns it to the one who places it, up or down too when he looks
/// more steeply than along the ground (R682): a barrel, a dispenser, a
/// dropper and a crafter. APPROX: the documents say that they face six ways
/// and not how. They do as a chest and a furnace do, whose front looks at
/// him. Before, the front of one on the floor always looked up.
fn way_of(kind: BlockKind, ctx: &PlaceContext) -> Direction {
  if kind != BlockKind::Barrel && !kind.is_triggered_block() {
    return ctx.face;
  }
  let look = Vec3::from_angles(ctx.yaw, ctx.pitch);
  let level = look.x.abs().max(look.z.abs());
  if look.y.abs() <= level {
    Direction::from_yaw(ctx.yaw).opposite()
  } else if look.y < 0.0 {
    Direction::Up
  } else {
    Direction::Down
  }
}

/// The `HopperFacing` value of a hopper that is set against the face `face`
/// of a block: its spout leads into that block from the side, and else down
/// (R682). APPROX: the spec gives the facings only (L2282). Before, every
/// hopper that was placed led down.
fn spout_of(face: Direction) -> u8 {
  // The values are down, north, south, west and east (R246).
  match face.opposite() {
    Direction::Down | Direction::Up => 0,
    Direction::North => 1,
    Direction::South => 2,
    Direction::West => 3,
    Direction::East => 4,
  }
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

/// A slab merging into a single slab of its kind, a snow layer added to
/// a stack (Spec 4.4.2 (L1598), 4.4.3 (L1611)), or a pottable plant put
/// into an empty flower pot (L1754; R377) in either cell. A sculk vein in
/// the target cell gets one more face (R680).
///
/// A slab merges only when its half equals the half of the slab it
/// meets (Spec 4.4.2 (L1598)). A slab in the target cell merges on any
/// face. A slab in the clicked cell merges only on the face that opens
/// it: Up for a bottom slab, Down for a top slab.
fn merge(w: &World, ctx: &PlaceContext) -> Option<(BlockPos, BlockStateId)> {
  let blocks = &w.content().blocks;
  let kind = ctx.block;
  // R377: a pottable plant fills an empty flower pot in either cell. A pot
  // holds one plant, so a potted cell is not a flower pot and never merges.
  if let Some(plant) = PottedPlant::from_plant(kind) {
    for cell in [ctx.against, ctx.pos] {
      let Some(s) = w.block(cell) else {
        continue;
      };
      if blocks.kind_of(s) == BlockKind::FlowerPot {
        let potted = blocks.default_state(BlockKind::Potted(plant));
        return Some((cell, potted));
      }
    }
  }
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
    if clicked_into && model_of(w, s) == BlockModel::Multiface {
      let side = ctx.face.opposite();
      let key = vein_key(side);
      if w.value(s, key) == 0 && solid_face(w, cell.offset(side), ctx.face) {
        return Some((cell, w.with(s, key, 1)));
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
    // R303: the Redstone Torch on a side face is the wall form.
    (BlockKind::RedstoneTorch, true, _) => BlockKind::RedstoneWallTorch,
    (
      BlockKind::Torch
      | BlockKind::SoulTorch
      | BlockKind::CopperTorch
      | BlockKind::RedstoneTorch,
      false,
      Direction::Down,
    ) => return Err(PlaceError::CannotSurvive),
    // R374: a sign clicked on a side face is the wall form (L1667). A
    // standing sign needs a floor, and a hanging sign a ceiling, so each is
    // refused on the face it cannot take.
    (BlockKind::WoodSign(w), true, _) => BlockKind::WoodWallSign(w),
    (BlockKind::WoodHangingSign(w), true, _) => {
      BlockKind::WoodWallHangingSign(w)
    }
    (BlockKind::WoodSign(_), false, Direction::Down)
    | (BlockKind::WoodHangingSign(_), false, Direction::Up) => {
      return Err(PlaceError::CannotSurvive)
    }
    // R375: a banner clicked on a side face is the wall form (L1710). A
    // standing banner needs a floor, so a ceiling click is refused.
    (BlockKind::Banner(c), true, _) => BlockKind::WallBanner(c),
    (BlockKind::Banner(_), false, Direction::Down) => {
      return Err(PlaceError::CannotSurvive)
    }
    // R376: a coral fan clicked on a side face is the wall fan of its type
    // (L1753), and a fan on a ceiling is refused, as a banner is (R375).
    (BlockKind::CoralFan(c), true, _) => BlockKind::CoralWallFan(c),
    (BlockKind::DeadCoralFan(c), true, _) => BlockKind::DeadCoralWallFan(c),
    (
      BlockKind::CoralFan(_) | BlockKind::DeadCoralFan(_),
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
          // R372: a door faces the look direction, as a gate does (L1655).
          // APPROX (R373): a trapdoor does too, as the spec gives it no
          // placement facing. Its half is taken from the click, as a
          // stair's is (`takes_top_half`).
          BlockModel::Stairs
          | BlockModel::FenceGate
          | BlockModel::Bed
          | BlockModel::Door
          | BlockModel::Trapdoor => look,
          // R374: a wall sign faces away from its wall, as a torch does.
          // R375: a wall banner does too. R376: a coral wall fan does too
          // (APPROX: L1753 gives it no facing).
          BlockModel::Ladder
          | BlockModel::WallTorch
          | BlockModel::WallSign
          | BlockModel::WallHangingSign
          | BlockModel::WallBanner
          | BlockModel::CoralWallFan => {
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
          // R301: a wall switch faces away from its wall; a floor or
          // ceiling switch takes the look direction. R311: a tripwire hook
          // faces the same way, so its line leaves its wall.
          BlockModel::Lever
          | BlockModel::Button
          | BlockModel::TripwireHook => {
            if horizontal_face {
              ctx.face
            } else {
              look.opposite()
            }
          }
          _ => look.opposite(),
        };
        facing_value(d)
      }
      PropertyKey::Facing => way_of(kind, ctx).index() as u8,
      PropertyKey::HopperFacing => spout_of(ctx.face),
      // R374: a standing sign takes its rotation from the placer's yaw, and
      // a ceiling hanging sign is attached when a side neighbour is solid.
      PropertyKey::Rotation => sign::rotation_for_yaw(ctx.yaw),
      PropertyKey::Attached => u8::from(sign::hanging_attached(w, target)),
      // R301: a clicked top face mounts a floor switch, a clicked bottom
      // face a ceiling switch, and a side face a wall switch (L1529).
      PropertyKey::AttachFace => match ctx.face {
        Direction::Up => AttachFace::Floor.index(),
        Direction::Down => AttachFace::Ceiling.index(),
        _ => AttachFace::Wall.index(),
      },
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
      | PropertyKey::Down
        if def.model == BlockModel::Multiface =>
      {
        u8::from(spec.key == vein_key(ctx.face.opposite()))
      }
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
        // A shelf mushroom never takes its top face (R226).
        if kind == BlockKind::ShelfMushroom && key == PropertyKey::Up {
          return Err(PlaceError::CannotSurvive);
        }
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
  if kind.is_chest() && !ctx.sneaking {
    pair_chest(w, kind, &mut parts);
  }
  Ok(parts)
}

/// Pairs a new single chest of `kind` with a single chest of the same kind
/// beside it facing the same way (Spec 4.4.12 (L1741); R242).
fn pair_chest(
  w: &World,
  kind: BlockKind,
  parts: &mut Vec<(BlockPos, BlockStateId)>,
) {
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
    let single = w.kind_of(o) == kind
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
pub(crate) fn loot_state(
  w: &World,
  s: BlockStateId,
  pos: BlockPos,
) -> BlockStateId {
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
  use crate::world::tests::{flat_world, moved, put_kind, SURFACE};
  use crate::{SetBlockFlags, WorldEvent};
  use haiku_content::{
    CopperStage, CoralKind, CropKind, DyeColor, ItemKind, MineralKind,
    RockKind, SmallFlower, TallFlower,
  };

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
  fn r305_two_tnt_blocks_side_by_side_settle_at_once() {
    // Spec 5.6.4 (L2113) and 5.7.3 (L2168): TNT primes only when powered.
    // Neither block here is powered, so no TNT is primed, and the cascade
    // of the second placement drains a few updates. A player's box stands
    // over the second cell, as when the player jumps to place it.
    let mut w = flat_world();
    let on_grass = BlockPos::new(1, SURFACE, 0);
    let first = BlockPos::new(1, SURFACE + 1, 0);
    let ok = w.place_block(&ctx(BlockKind::Tnt, on_grass, Direction::Up));
    assert!(ok.is_ok(), "the first TNT is placed");
    let second = BlockPos::new(0, SURFACE + 1, 0);
    let mut c = ctx(
      BlockKind::Tnt,
      BlockPos::new(0, SURFACE, 0),
      Direction::Up,
    );
    c.blockers = vec![Aabb::new(
      Vec3::new(0.2, 65.5, 0.2),
      Vec3::new(0.8, 67.3, 0.8),
    )];
    assert!(w.place_block(&c).is_ok(), "the second TNT is placed");
    assert_eq!(w.kind_at(first), Some(BlockKind::Tnt), "the first stays");
    assert_eq!(w.kind_at(second), Some(BlockKind::Tnt), "the second stays");
    let events = w.drain_events();
    assert!(
      !events.iter().any(|e| matches!(e, WorldEvent::TntPrimed { .. })),
      "no TNT is primed"
    );
    let drained = w.redstone_mut().peak_pops();
    assert!(drained <= 32, "a cascade drained {drained} updates");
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
  fn r374_a_sign_clicked_on_a_side_becomes_the_wall_form() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), side, Direction::East);
    w.place_block(&c).expect("wall sign");
    let sign_pos = side.offset(Direction::East);
    assert_eq!(
      w.kind_at(sign_pos),
      Some(BlockKind::WoodWallSign(WoodType::Oak)),
      "L1667"
    );
    let s = w.block(sign_pos).expect("placed");
    assert_eq!(horizontal_facing(&w, s), Direction::East, "L1667");
  }

  #[test]
  fn r374_a_wall_sign_needs_a_wall_behind_it() {
    let mut w = flat_world();
    let air = ground().offset(Direction::Up);
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), air, Direction::East);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r374_a_standing_sign_needs_solid_ground_below() {
    let mut w = flat_world();
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), ground(), Direction::Up);
    let s = w.place_block(&c).expect("standing sign on grass");
    assert_eq!(w.kind_of(s), BlockKind::WoodSign(WoodType::Oak));
    let floating = BlockPos::new(5, SURFACE + 5, 5);
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), floating, Direction::Up);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r374_a_standing_sign_takes_its_rotation_from_the_yaw() {
    let mut w = flat_world();
    let mut c =
      ctx(BlockKind::WoodSign(WoodType::Oak), ground(), Direction::Up);
    c.yaw = 180.0;
    let s = w.place_block(&c).expect("standing sign");
    assert_eq!(w.value(s, PropertyKey::Rotation), 0, "north is step 0");
  }

  #[test]
  fn r374_a_hanging_sign_needs_a_ceiling_and_a_floor_is_refused() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let hang =
      ctx(BlockKind::WoodHangingSign(WoodType::Oak), roof, Direction::Down);
    w.place_block(&hang).expect("hanging sign under a ceiling");
    let hung = roof.offset(Direction::Down);
    assert_eq!(
      w.kind_at(hung),
      Some(BlockKind::WoodHangingSign(WoodType::Oak)),
      "L1667"
    );
    let open = BlockPos::new(5, SURFACE + 5, 5);
    let c =
      ctx(BlockKind::WoodHangingSign(WoodType::Oak), open, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
    let field = BlockPos::new(5, SURFACE, 5);
    let floor = ctx(
      BlockKind::WoodHangingSign(WoodType::Oak),
      field,
      Direction::Up,
    );
    assert_eq!(w.place_block(&floor), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r374_a_standing_sign_is_refused_on_a_ceiling() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), roof, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r374_a_hanging_sign_is_attached_beside_a_solid_face() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let hung = roof.offset(Direction::Down);
    let beside = hung.offset(Direction::East);
    put_kind(&mut w, beside, BlockKind::Rock(RockKind::Stone));
    let hang =
      ctx(BlockKind::WoodHangingSign(WoodType::Oak), roof, Direction::Down);
    let s = w.place_block(&hang).expect("hanging sign");
    assert_eq!(w.value(s, PropertyKey::Attached), 1, "APPROX: beside wall");
  }

  #[test]
  fn r374_a_wall_sign_pops_when_its_wall_is_removed() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::WoodSign(WoodType::Oak), side, Direction::East);
    w.place_block(&c).expect("wall sign");
    let sign_pos = side.offset(Direction::East);
    w.drain_events();
    w.set_block(side, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    assert_eq!(w.kind_at(sign_pos), Some(BlockKind::Air));
    assert!(matches!(
      w.drain_events().as_slice(),
      [WorldEvent::DropItems { .. }]
    ));
  }

  #[test]
  fn r375_a_banner_clicked_on_a_side_becomes_the_wall_form() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::Banner(DyeColor::Red), side, Direction::East);
    w.place_block(&c).expect("wall banner");
    let banner_pos = side.offset(Direction::East);
    assert_eq!(
      w.kind_at(banner_pos),
      Some(BlockKind::WallBanner(DyeColor::Red)),
      "L1710 (R375)"
    );
    let s = w.block(banner_pos).expect("placed");
    assert_eq!(horizontal_facing(&w, s), Direction::East, "L1520 (R375)");
  }

  #[test]
  fn r375_a_wall_banner_needs_a_wall_behind_it() {
    let mut w = flat_world();
    let air = ground().offset(Direction::Up);
    let c = ctx(BlockKind::Banner(DyeColor::Red), air, Direction::East);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r375_a_wall_banner_pops_when_its_wall_is_removed() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::Banner(DyeColor::Red), side, Direction::East);
    w.place_block(&c).expect("wall banner");
    let banner_pos = side.offset(Direction::East);
    w.drain_events();
    w.set_block(side, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    assert_eq!(w.kind_at(banner_pos), Some(BlockKind::Air));
    assert!(matches!(
      w.drain_events().as_slice(),
      [WorldEvent::DropItems { .. }]
    ));
  }

  #[test]
  fn r375_a_standing_banner_needs_solid_ground_below() {
    let mut w = flat_world();
    let c = ctx(BlockKind::Banner(DyeColor::Red), ground(), Direction::Up);
    let s = w.place_block(&c).expect("standing banner on grass");
    assert_eq!(w.kind_of(s), BlockKind::Banner(DyeColor::Red));
    let floating = BlockPos::new(5, SURFACE + 5, 5);
    let c = ctx(BlockKind::Banner(DyeColor::Red), floating, Direction::Up);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r375_a_standing_banner_is_refused_on_a_ceiling() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::Banner(DyeColor::Red), roof, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r303_a_redstone_torch_clicked_on_a_side_becomes_a_wall_torch() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::RedstoneTorch, roof, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
    put_kind(&mut w, roof, BlockKind::Air);
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let wall = ctx(BlockKind::RedstoneTorch, side, Direction::East);
    w.place_block(&wall).expect("wall torch");
    let torch = side.offset(Direction::East);
    assert_eq!(w.kind_at(torch), Some(BlockKind::RedstoneWallTorch));
    let floor = BlockPos::new(5, SURFACE, 5);
    let standing = ctx(BlockKind::RedstoneTorch, floor, Direction::Up);
    let s = w.place_block(&standing).expect("standing torch");
    assert_eq!(w.kind_of(s), BlockKind::RedstoneTorch);
    let lit = w.value(s, PropertyKey::Lit);
    assert_eq!(lit, 1, "a placed redstone torch is lit by default");
  }

  #[test]
  fn r304_a_repeater_needs_a_solid_top_and_faces_the_look() {
    let mut w = flat_world();
    let floating = ground().add(0, 3, 0);
    let air = ctx(BlockKind::Repeater, floating, Direction::Up);
    assert_eq!(w.place_block(&air), Err(PlaceError::CannotSurvive));
    let c = ctx(BlockKind::Repeater, ground(), Direction::Up);
    let s = w.place_block(&c).expect("a repeater on the ground");
    assert_eq!(w.kind_of(s), BlockKind::Repeater);
    let look = Direction::from_yaw(0.0).opposite();
    let facing = w.value(s, PropertyKey::HorizontalFacing);
    assert_eq!(facing, facing_value(look));
  }

  #[test]
  fn r301_a_lever_clicked_on_a_side_takes_that_face_and_pops_without_it() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::Lever, side, Direction::East);
    w.place_block(&c).expect("a wall lever");
    let lever = side.offset(Direction::East);
    assert_eq!(w.kind_at(lever), Some(BlockKind::Lever));
    let s = w.block(lever).expect("loaded");
    assert_eq!(
      w.value(s, PropertyKey::AttachFace),
      AttachFace::Wall.index()
    );
    assert_eq!(w.value(s, PropertyKey::HorizontalFacing), 1, "east");
    w.drain_events();
    w.set_block(side, BlockStateId::AIR, SetBlockFlags::DEFAULT)
      .expect("loaded");
    assert_eq!(w.kind_at(lever), Some(BlockKind::Air), "the lever pops");
    assert!(matches!(
      w.drain_events().as_slice(),
      [WorldEvent::DropItems { .. }]
    ));
  }

  #[test]
  fn r301_a_lever_clicked_on_a_top_face_stands_on_the_floor() {
    let mut w = flat_world();
    let c = ctx(BlockKind::Lever, ground(), Direction::Up);
    w.place_block(&c).expect("a floor lever");
    let lever = ground().offset(Direction::Up);
    let s = w.block(lever).expect("loaded");
    assert_eq!(
      w.value(s, PropertyKey::AttachFace),
      AttachFace::Floor.index()
    );
  }

  #[test]
  fn r301_a_button_clicked_on_a_bottom_face_hangs_from_the_ceiling() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::WoodButton(WoodType::Oak), roof, Direction::Down);
    w.place_block(&c).expect("a ceiling button");
    let button = roof.offset(Direction::Down);
    let oak = BlockKind::WoodButton(WoodType::Oak);
    assert_eq!(w.kind_at(button), Some(oak));
    let s = w.block(button).expect("loaded");
    assert_eq!(
      w.value(s, PropertyKey::AttachFace),
      AttachFace::Ceiling.index()
    );
  }

  #[test]
  fn r301_a_switch_needs_a_solid_face_behind_it() {
    let mut w = flat_world();
    let air = ground().offset(Direction::Up);
    let c = ctx(BlockKind::Lever, air, Direction::East);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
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

  /// A flat world with a field of 7 by 7 cells of ice over the ground,
  /// each with the layer of snow that the generator lays on it (L614).
  /// Returns the cell of the ice in the middle.
  fn frozen_field(w: &mut World) -> BlockPos {
    let middle = ground().offset(Direction::Up);
    let snow = w.state_of(BlockKind::SnowLayer);
    for x in -3..=3 {
      for z in -3..=3 {
        let ice = middle.add(x, 0, z);
        put_kind(w, ice, BlockKind::Ice);
        w.set_block(ice.offset(Direction::Up), snow, SetBlockFlags::RAW)
          .expect("loaded");
      }
    }
    w.drain_events();
    middle
  }

  /// The number of cells of the field round `middle` that keep their snow.
  fn snow_left(w: &World, middle: BlockPos) -> usize {
    let cells = (-3..=3).flat_map(|x| (-3..=3).map(move |z| (x, z)));
    cells
      .filter(|&(x, z)| {
        w.kind_at(middle.add(x, 1, z)) == Some(BlockKind::SnowLayer)
      })
      .count()
  }

  /// How many times something was dropped since the last look.
  fn drops(w: &mut World) -> usize {
    let events = w.drain_events();
    let dropped =
      |e: &&WorldEvent| matches!(e, WorldEvent::DropItems { .. });
    events.iter().filter(dropped).count()
  }

  #[test]
  fn r581_the_snow_on_a_frozen_sea_does_not_fall_in_a_chain() {
    let mut w = flat_world();
    let middle = frozen_field(&mut w);
    assert_eq!(snow_left(&w, middle), 49);
    // One layer is taken away, which updates the four beside it.
    w.put(middle.offset(Direction::Up), BlockStateId::AIR);
    assert_eq!(snow_left(&w, middle), 48, "only the one that was taken");
    assert_eq!(drops(&mut w), 0, "nothing falls");
  }

  #[test]
  fn r581_snow_goes_with_the_ice_under_it_and_no_other_does() {
    let mut w = flat_world();
    let middle = frozen_field(&mut w);
    w.put(middle, BlockStateId::AIR);
    assert_eq!(snow_left(&w, middle), 48);
    assert_eq!(drops(&mut w), 1, "the layer over the hole");
  }

  #[test]
  fn r581_nobody_can_put_snow_on_ice() {
    let mut w = flat_world();
    let ice = ground().offset(Direction::Up);
    put_kind(&mut w, ice, BlockKind::Ice);
    let put = w.place_block(&ctx(BlockKind::SnowLayer, ice, Direction::Up));
    assert!(put.is_err(), "L1611 forbids it");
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
      .break_block(low.offset(Direction::Up), BreakContext::BARE)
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
  fn r218_azaleas_stand_on_vegetation_ground_or_clay_only() {
    let mut w = flat_world();
    let azalea = w.state_of(BlockKind::Azalea);
    let above = ground().offset(Direction::Up);
    assert!(w.can_survive(azalea, above), "grass is vegetation ground");
    put_kind(&mut w, ground(), BlockKind::Clay);
    assert!(w.can_survive(azalea, above), "clay is accepted");
    put_kind(&mut w, ground(), BlockKind::Rock(RockKind::Stone));
    assert!(!w.can_survive(azalea, above), "stone is not ground");
  }

  #[test]
  fn r218_the_nether_plants_stand_on_nylium_and_netherrack() {
    let mut w = flat_world();
    let fungus = w.state_of(BlockKind::CrimsonFungus);
    let above = ground().offset(Direction::Up);
    put_kind(&mut w, ground(), BlockKind::CrimsonNylium);
    assert!(w.can_survive(fungus, above), "crimson nylium");
    put_kind(&mut w, ground(), BlockKind::Rock(RockKind::Netherrack));
    assert!(w.can_survive(fungus, above), "netherrack");
    put_kind(&mut w, ground(), BlockKind::Rock(RockKind::Stone));
    assert!(!w.can_survive(fungus, above), "stone is not ground");
  }

  #[test]
  fn r225_a_multiface_stays_only_where_a_grown_face_is_solid() {
    let mut w = flat_world();
    let lichen = w.state_of(BlockKind::GlowLichen);
    let above = ground().offset(Direction::Up);
    let grown = w.with(lichen, PropertyKey::North, 1);
    assert!(!w.can_survive(grown, above), "no solid block to the north");
    let wall = above.offset(Direction::North);
    put_kind(&mut w, wall, BlockKind::Rock(RockKind::Stone));
    assert!(w.can_survive(grown, above), "a wall on the grown face");
    assert!(!w.can_survive(lichen, above), "nothing grown");
  }

  #[test]
  fn r680_a_sculk_vein_lies_on_each_side_of_a_block() {
    let mut w = flat_world();
    let block = ground().add(0, 5, 0);
    put_kind(&mut w, block, BlockKind::Rock(RockKind::Stone));
    for face in Direction::ALL {
      let placed = w
        .place_block(&ctx(BlockKind::SculkVein, block, face))
        .unwrap_or_else(|e| panic!("on the {face:?} side: {e}"));
      for side in Direction::ALL {
        let on = w.value(placed, vein_key(side)) == 1;
        assert_eq!(on, side == face.opposite(), "{face:?}, {side:?}");
      }
      assert_eq!(w.block(block.offset(face)), Some(placed));
    }
    // Without the block all six of them fall off.
    put_kind(&mut w, block, BlockKind::Air);
    for face in Direction::ALL {
      assert_eq!(w.kind_at(block.offset(face)), Some(BlockKind::Air));
    }
  }

  #[test]
  fn r680_a_vein_takes_face_after_face_and_lets_go_of_one_alone() {
    let mut w = flat_world();
    let vein = BlockKind::SculkVein;
    let cell = ground().offset(Direction::Up);
    let wall = cell.offset(Direction::North);
    put_kind(&mut w, wall, BlockKind::Rock(RockKind::Stone));
    let on_floor = ctx(vein, ground(), Direction::Up);
    let on_wall = ctx(vein, wall, Direction::South);
    assert_eq!(on_floor.pos, on_wall.pos, "both go into one cell");
    assert!(w.place_block(&on_floor).is_ok());
    let both = w.place_block(&on_wall).expect("one more face");
    assert_eq!(w.value(both, PropertyKey::Down), 1);
    assert_eq!(w.value(both, PropertyKey::North), 1);
    let again = w.place_block(&on_wall);
    assert_eq!(again, Err(PlaceError::NotReplaceable), "it is there");
    put_kind(&mut w, wall, BlockKind::Air);
    let left = w.with(both, PropertyKey::North, 0);
    assert_eq!(w.block(cell), Some(left), "the floor holds the rest");
    // It gives way to a block, as glow lichen does.
    let dirt = ctx(BlockKind::Dirt, ground(), Direction::Up);
    assert!(w.place_block(&dirt).is_ok());
    assert_eq!(w.kind_at(cell), Some(BlockKind::Dirt));
  }

  #[test]
  fn r226_a_shelf_mushroom_holds_its_sides_and_never_its_top() {
    let mut w = flat_world();
    let shelf = w.state_of(BlockKind::ShelfMushroom);
    let lichen = w.state_of(BlockKind::GlowLichen);
    let above = ground().offset(Direction::Up);
    let ceiling = above.offset(Direction::Up);
    put_kind(&mut w, ceiling, BlockKind::Rock(RockKind::Stone));
    let lichen_top = w.with(lichen, PropertyKey::Up, 1);
    assert!(w.can_survive(lichen_top, above), "lichen holds its top");
    let top = w.with(shelf, PropertyKey::Up, 1);
    assert!(!w.can_survive(top, above), "the top never holds it");
    let wall = above.offset(Direction::North);
    put_kind(&mut w, wall, BlockKind::Rock(RockKind::Stone));
    let side = w.with(shelf, PropertyKey::North, 1);
    assert!(w.can_survive(side, above), "a wall on its north side");
    assert!(!w.can_survive(shelf, above), "nothing grown");
  }

  #[test]
  fn r226_a_shelf_mushroom_is_placed_on_a_side_and_not_under_or_on_top() {
    let mut w = flat_world();
    let above = ground().offset(Direction::Up);
    let ceiling = above.offset(Direction::Up);
    put_kind(&mut w, ceiling, BlockKind::Rock(RockKind::Stone));
    let wall = above.offset(Direction::North);
    put_kind(&mut w, wall, BlockKind::Rock(RockKind::Stone));
    let under = ctx(BlockKind::ShelfMushroom, ceiling, Direction::Down);
    assert_eq!(w.place_block(&under), Err(PlaceError::CannotSurvive));
    let on_top = ctx(BlockKind::ShelfMushroom, ground(), Direction::Up);
    assert_eq!(w.place_block(&on_top), Err(PlaceError::CannotSurvive));
    let side = ctx(BlockKind::ShelfMushroom, wall, Direction::South);
    let placed = w.place_block(&side).expect("a side placement");
    assert_eq!(w.value(placed, PropertyKey::North), 1, "north is set");
    assert_eq!(w.value(placed, PropertyKey::Up), 0, "the top is not");
  }

  #[test]
  fn r243_the_anvils_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [
      BlockKind::Anvil,
      BlockKind::ChippedAnvil,
      BlockKind::DamagedAnvil,
    ] {
      let anvil = w.state_of(kind);
      assert!(w.can_survive(anvil, high), "{kind:?}: APPROX, no rule");
    }
  }

  #[test]
  fn r230_scaffolding_stands_in_air_with_no_support() {
    let w = flat_world();
    let scaffold = w.state_of(BlockKind::Scaffolding);
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    assert!(w.can_survive(scaffold, high), "no support is needed");
  }

  #[test]
  fn r231_a_composter_stands_in_air_with_no_support() {
    let w = flat_world();
    let composter = w.state_of(BlockKind::Composter);
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    assert!(w.can_survive(composter, high), "the spec gives no rule");
  }

  #[test]
  fn r232_a_beehive_and_a_bee_nest_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::Beehive, BlockKind::BeeNest] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r233_the_utility_blocks_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [
      BlockKind::NoteBlock,
      BlockKind::Jukebox,
      BlockKind::SmithingTable,
      BlockKind::FletchingTable,
      BlockKind::CartographyTable,
      BlockKind::Loom,
      BlockKind::Grindstone,
      BlockKind::Target,
      BlockKind::RedstoneLamp,
    ] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r234_the_dispenser_dropper_and_observer_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Observer,
    ] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r253_the_campfires_pot_and_dried_ghast_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [
      BlockKind::Campfire,
      BlockKind::SoulCampfire,
      BlockKind::DecoratedPot,
      BlockKind::DriedGhast,
    ] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r528_water_beside_a_lit_brazier_does_not_put_it_out() {
    let mut w = flat_world();
    let pos = BlockPos::new(2, SURFACE + 1, 2);
    let lit = w.state_of(BlockKind::Brazier);
    let lit = w.with(lit, PropertyKey::Lit, 1);
    w.set_block(pos, lit, SetBlockFlags::DEFAULT).expect("loaded");
    put_kind(&mut w, BlockPos::new(3, SURFACE + 1, 2), BlockKind::Water);
    put_kind(&mut w, BlockPos::new(2, SURFACE + 2, 2), BlockKind::Water);
    let chunks = w.chunk_positions();
    for _ in 0..60 {
      w.tick_clock();
      w.tick_blocks(&chunks, &[]);
    }
    let now = w.block(pos).expect("loaded");
    assert_eq!(w.kind_of(now), BlockKind::Brazier, "it stands");
    assert_eq!(w.value(now, PropertyKey::Lit), 1, "it is still lit");
  }

  #[test]
  fn r258_the_beacon_and_conduit_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::Beacon, BlockKind::Conduit] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: APPROX, no rule");
    }
  }

  #[test]
  fn r245_the_cauldron_and_brewing_stand_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::Cauldron, BlockKind::BrewingStand] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r246_the_hopper_lectern_and_bell_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::Hopper, BlockKind::Lectern, BlockKind::Bell] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r244_the_crafter_and_enchanting_table_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::Crafter, BlockKind::EnchantingTable] {
      let state = w.state_of(kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r250_the_speleothems_stand_in_air_and_do_not_fall_yet() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    for kind in [BlockKind::PointedDripstone, BlockKind::SulfurSpike] {
      let state = w.state_of(kind);
      assert_eq!(w.kind_of(state), kind);
      assert!(w.can_survive(state, high), "{kind:?}: no rule given");
    }
  }

  #[test]
  fn r681_a_lid_opens_away_from_what_the_box_was_set_against() {
    let mut w = flat_world();
    let held = BlockPos::new(3, SURFACE + 5, 3);
    put_kind(&mut w, held, BlockKind::Rock(RockKind::Stone));
    for kind in [
      BlockKind::ShulkerBox,
      BlockKind::DyedShulkerBox(DyeColor::Cyan),
    ] {
      for face in Direction::ALL {
        let mut c = ctx(kind, held, face);
        // Where the player looks has no part in it.
        c.yaw = 45.0;
        c.pitch = -80.0;
        let s = w.place_block(&c).expect("the box stands in the air");
        assert_eq!(w.block(held.offset(face)), Some(s));
        let way = w.value(s, PropertyKey::Facing);
        assert_eq!(way, face.index() as u8, "{kind:?} on {face:?}");
        put_kind(&mut w, held.offset(face), BlockKind::Air);
      }
    }
  }

  #[test]
  fn r682_a_container_with_a_front_turns_it_to_the_player() {
    let looks = [
      (180.0, 0.0, Direction::South),
      (180.0, 40.0, Direction::South),
      (90.0, -40.0, Direction::East),
      (0.0, 80.0, Direction::Up),
      (0.0, -80.0, Direction::Down),
    ];
    let mut w = flat_world();
    let cell = ground().offset(Direction::Up);
    for kind in [
      BlockKind::Barrel,
      BlockKind::Dispenser,
      BlockKind::Dropper,
      BlockKind::Crafter,
    ] {
      for (yaw, pitch, front) in looks {
        let mut c = ctx(kind, ground(), Direction::Up);
        c.yaw = yaw;
        c.pitch = pitch;
        let s = w.place_block(&c).expect("it stands on the ground");
        let way = w.value(s, PropertyKey::Facing);
        assert_eq!(way, front.index() as u8, "{kind:?} at {yaw}, {pitch}");
        put_kind(&mut w, cell, BlockKind::Air);
      }
    }
    // A piston and a rod still go by the face.
    for kind in [BlockKind::Piston, BlockKind::EndRod] {
      let mut c = ctx(kind, ground(), Direction::Up);
      c.yaw = 180.0;
      let s = w.place_block(&c).expect("it stands on the ground");
      let way = w.value(s, PropertyKey::Facing);
      assert_eq!(way, Direction::Up.index() as u8, "{kind:?}");
      put_kind(&mut w, cell, BlockKind::Air);
    }
  }

  #[test]
  fn r682_a_hopper_leads_into_the_block_it_was_set_against() {
    let names = [
      (Direction::Up, "down"),
      (Direction::Down, "down"),
      (Direction::North, "south"),
      (Direction::South, "north"),
      (Direction::West, "east"),
      (Direction::East, "west"),
    ];
    let mut w = flat_world();
    let held = BlockPos::new(3, SURFACE + 5, 3);
    put_kind(&mut w, held, BlockKind::Barrel);
    for (face, name) in names {
      let c = ctx(BlockKind::Hopper, held, face);
      let s = w.place_block(&c).expect("a hopper stands anywhere");
      let key = PropertyKey::HopperFacing;
      assert_eq!(key.value_text(w.value(s, key)), name, "on {face:?}");
    }
  }

  #[test]
  fn r237_the_shulker_boxes_stand_in_air_with_no_support() {
    let w = flat_world();
    let high = BlockPos::new(2, SURFACE + 5, 2);
    assert_eq!(w.block(high), Some(BlockStateId::AIR));
    let plain = w.state_of(BlockKind::ShulkerBox);
    assert!(w.can_survive(plain, high), "the spec gives no rule");
    let dyed = w.state_of(BlockKind::DyedShulkerBox(DyeColor::Lime));
    assert!(w.can_survive(dyed, high), "the spec gives no rule");
  }

  #[test]
  fn r235_candles_stand_on_a_solid_top_and_not_in_air() {
    let mut w = flat_world();
    let high = ground().add(0, 2, 0);
    let in_air = ctx(BlockKind::Candle, high, Direction::Up);
    assert_eq!(w.place_block(&in_air), Err(PlaceError::CannotSurvive));
    let on_grass = ctx(BlockKind::Candle, ground(), Direction::Up);
    w.place_block(&on_grass).expect("a candle on grass");
    let placed = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(placed), Some(BlockKind::Candle));
  }

  #[test]
  fn r238_sea_pickles_and_turtle_eggs_stand_on_a_solid_top() {
    let mut w = flat_world();
    let high = ground().add(0, 2, 0);
    let egg_in_air = ctx(BlockKind::TurtleEgg, high, Direction::Up);
    assert_eq!(w.place_block(&egg_in_air), Err(PlaceError::CannotSurvive));
    let pickle = ctx(BlockKind::SeaPickle, ground(), Direction::Up);
    w.place_block(&pickle).expect("a sea pickle on grass");
    let placed = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(placed), Some(BlockKind::SeaPickle));
    let egg = w.state_of(BlockKind::TurtleEgg);
    assert!(w.can_survive(egg, placed), "a solid top below");
    assert!(!w.can_survive(egg, high), "no solid top below");
  }

  #[test]
  fn r239_a_cake_and_a_flower_pot_stand_on_a_solid_top() {
    let mut w = flat_world();
    let high = ground().add(0, 2, 0);
    let cake_in_air = ctx(BlockKind::Cake, high, Direction::Up);
    assert_eq!(w.place_block(&cake_in_air), Err(PlaceError::CannotSurvive));
    let pot = ctx(BlockKind::FlowerPot, ground(), Direction::Up);
    w.place_block(&pot).expect("a flower pot on grass");
    let placed = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(placed), Some(BlockKind::FlowerPot));
    let cake = w.state_of(BlockKind::Cake);
    assert!(w.can_survive(cake, placed), "a solid top below");
    assert!(!w.can_survive(cake, high), "no solid top below");
  }

  /// A flower pot on grass, with its cell above, for the R377 tests.
  fn pot_on_grass() -> (World, BlockPos) {
    let mut w = flat_world();
    let pot = ctx(BlockKind::FlowerPot, ground(), Direction::Up);
    w.place_block(&pot).expect("a flower pot on grass");
    (w, ground().offset(Direction::Up))
  }

  #[test]
  fn r377_a_pottable_plant_fills_an_empty_flower_pot() {
    let (mut w, pot_at) = pot_on_grass();
    let oak = PottedPlant::Sapling(WoodType::Oak);
    let fill = ctx(BlockKind::Sapling(WoodType::Oak), pot_at, Direction::Up);
    w.place_block(&fill).expect("an oak sapling goes in the pot");
    assert_eq!(w.kind_at(pot_at), Some(BlockKind::Potted(oak)));
    let above = pot_at.offset(Direction::Up);
    assert_eq!(w.kind_at(above), Some(BlockKind::Air), "nothing beside it");
  }

  #[test]
  fn r377_a_pot_holds_one_plant_and_a_second_plant_is_refused() {
    let (mut w, pot_at) = pot_on_grass();
    let oak = BlockKind::Potted(PottedPlant::Sapling(WoodType::Oak));
    let fill = ctx(BlockKind::Sapling(WoodType::Oak), pot_at, Direction::Up);
    w.place_block(&fill).expect("an oak sapling goes in the pot");
    let second = ctx(BlockKind::Fern, pot_at, Direction::Up);
    assert_eq!(w.place_block(&second), Err(PlaceError::CannotSurvive));
    assert_eq!(w.kind_at(pot_at), Some(oak), "the pot keeps its plant");
  }

  #[test]
  fn r377_a_block_that_is_not_a_plant_does_not_fill_a_pot() {
    let (mut w, pot_at) = pot_on_grass();
    let stone = ctx(BlockKind::Rock(RockKind::Stone), pot_at, Direction::Up);
    w.place_block(&stone).expect("stone sits on the pot's top");
    assert_eq!(w.kind_at(pot_at), Some(BlockKind::FlowerPot));
    let above = pot_at.offset(Direction::Up);
    assert_eq!(w.kind_at(above), Some(BlockKind::Rock(RockKind::Stone)));
  }

  #[test]
  fn r377_a_potted_plant_stands_on_a_solid_top_and_not_in_air() {
    let w = flat_world();
    let high = ground().add(0, 2, 0);
    let potted = w.state_of(BlockKind::Potted(PottedPlant::Fern));
    let on_grass = ground().offset(Direction::Up);
    assert!(w.can_survive(potted, on_grass), "a solid top below");
    assert!(!w.can_survive(potted, high), "no solid top below");
  }

  #[test]
  fn r260_candle_cakes_stand_on_a_solid_top_and_not_in_air() {
    let mut w = flat_world();
    let high = ground().add(0, 2, 0);
    let in_air = ctx(BlockKind::CandleCake, high, Direction::Up);
    assert_eq!(w.place_block(&in_air), Err(PlaceError::CannotSurvive));
    let dyed = BlockKind::DyedCandleCake(DyeColor::Pink);
    let on_grass = ctx(dyed, ground(), Direction::Up);
    w.place_block(&on_grass).expect("a pink candle cake on grass");
    let placed = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(placed), Some(dyed));
    let plain = w.state_of(BlockKind::CandleCake);
    assert!(w.can_survive(plain, placed), "a solid top below");
    assert!(!w.can_survive(plain, high), "no solid top below");
  }

  #[test]
  fn r238_frogspawn_floats_on_a_water_source_and_not_on_grass() {
    let mut w = flat_world();
    let surface = ground().offset(Direction::Up);
    put_kind(&mut w, surface, BlockKind::Water);
    let above = surface.offset(Direction::Up);
    let spawn = w.state_of(BlockKind::Frogspawn);
    assert!(w.can_survive(spawn, above), "on a water source");
    assert!(!w.can_survive(spawn, surface), "grass below is not water");
    assert!(!w.can_survive(spawn, ground().add(0, 3, 0)), "air below");
  }

  #[test]
  fn r376_a_coral_fan_clicked_on_a_side_becomes_the_wall_fan() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::CoralFan(CoralKind::Tube), side, Direction::East);
    w.place_block(&c).expect("wall fan");
    let fan_pos = side.offset(Direction::East);
    assert_eq!(
      w.kind_at(fan_pos),
      Some(BlockKind::CoralWallFan(CoralKind::Tube)),
      "L1753 (R376)"
    );
    let s = w.block(fan_pos).expect("placed");
    assert_eq!(horizontal_facing(&w, s), Direction::East, "APPROX (R376)");
  }

  #[test]
  fn r376_a_coral_fan_is_refused_on_a_ceiling() {
    let mut w = flat_world();
    let roof = ground().add(0, 2, 0);
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    let c = ctx(BlockKind::CoralFan(CoralKind::Fire), roof, Direction::Down);
    assert_eq!(w.place_block(&c), Err(PlaceError::CannotSurvive));
  }

  #[test]
  fn r376_coral_plants_and_fans_stand_on_a_solid_top() {
    let w = flat_world();
    let above = ground().offset(Direction::Up);
    let air = ground().add(0, 3, 0);
    for kind in [
      BlockKind::CoralPlant(CoralKind::Brain),
      BlockKind::DeadCoralPlant(CoralKind::Brain),
      BlockKind::CoralFan(CoralKind::Horn),
      BlockKind::DeadCoralFan(CoralKind::Horn),
    ] {
      let s = w.state_of(kind);
      assert!(w.can_survive(s, above), "a solid top (APPROX, R376)");
      assert!(!w.can_survive(s, air), "air below (R376)");
    }
  }

  #[test]
  fn r376_a_coral_wall_fan_needs_the_wall_behind_its_facing() {
    let mut w = flat_world();
    let stone = ground().offset(Direction::Up);
    put_kind(&mut w, stone, BlockKind::Rock(RockKind::Stone));
    let fan_pos = stone.offset(Direction::East);
    let base = w.state_of(BlockKind::CoralWallFan(CoralKind::Horn));
    // Facing east, the wall is west (L1520 facing, APPROX for coral).
    let east = w.with(base, PropertyKey::HorizontalFacing, 1);
    assert!(w.can_survive(east, fan_pos), "the wall is west");
    // Facing west, the wall would be east, and there is none.
    let west = w.with(base, PropertyKey::HorizontalFacing, 3);
    assert!(!w.can_survive(west, fan_pos), "no wall to the east");
  }

  #[test]
  fn r376_a_coral_wall_fan_pops_when_its_wall_is_removed() {
    let mut w = flat_world();
    let side = ground().offset(Direction::Up);
    put_kind(&mut w, side, BlockKind::Rock(RockKind::Stone));
    let kind = BlockKind::CoralFan(CoralKind::Bubble);
    let c = ctx(kind, side, Direction::East);
    w.place_block(&c).expect("wall fan");
    let fan_pos = side.offset(Direction::East);
    put_kind(&mut w, side, BlockKind::Air);
    w.notify(&[side]);
    assert_ne!(
      w.kind_at(fan_pos),
      Some(BlockKind::CoralWallFan(CoralKind::Bubble)),
      "the wall is gone (APPROX, R376)"
    );
  }

  #[test]
  fn r251_cave_vines_hang_from_a_ceiling_or_their_own_plant() {
    let mut w = flat_world();
    let head = w.state_of(BlockKind::CaveVines);
    let plant = w.state_of(BlockKind::CaveVinesPlant);
    let here = ground().offset(Direction::Up);
    let ceiling = here.offset(Direction::Up);
    let roof = ceiling.offset(Direction::Up);
    assert!(!w.can_survive(head, here), "no ceiling or plant above");
    // The plant needs its own roof, or the neighbour update breaks it.
    put_kind(&mut w, roof, BlockKind::Rock(RockKind::Stone));
    put_kind(&mut w, ceiling, BlockKind::CaveVinesPlant);
    assert!(w.can_survive(plant, ceiling), "a stone roof above the plant");
    assert!(w.can_survive(head, here), "its own plant above");
  }

  #[test]
  fn r251_twisting_vines_stand_on_a_solid_top_or_their_own_kind() {
    let mut w = flat_world();
    let head = w.state_of(BlockKind::TwistingVines);
    let here = ground().offset(Direction::Up);
    let higher = here.offset(Direction::Up);
    assert!(w.can_survive(head, here), "grass below");
    assert!(!w.can_survive(head, higher), "air below");
    put_kind(&mut w, ground(), BlockKind::TwistingVinesPlant);
    assert!(w.can_survive(head, here), "its own plant below");
  }

  #[test]
  fn r252_small_dripleaf_places_both_halves_and_stands_on_ground_or_clay() {
    let mut w = flat_world();
    let k = BlockKind::SmallDripleaf;
    w.place_block(&ctx(k, ground(), Direction::Up))
      .expect("dripleaf");
    let low = ground().offset(Direction::Up);
    assert_eq!(w.kind_at(low.offset(Direction::Up)), Some(k));
    let lower = w.state_of(k);
    assert!(w.can_survive(lower, low), "grass below, its top above");
    put_kind(&mut w, ground(), BlockKind::Clay);
    assert!(w.can_survive(lower, low), "clay below");
    put_kind(&mut w, ground(), BlockKind::Rock(RockKind::Stone));
    assert!(!w.can_survive(lower, low), "stone below");
  }

  #[test]
  fn r252_big_dripleaf_stands_on_a_stem_or_ground_and_the_stem_stacks() {
    let mut w = flat_world();
    let head = w.state_of(BlockKind::BigDripleaf);
    let stem = w.state_of(BlockKind::BigDripleafStem);
    let here = ground().offset(Direction::Up);
    let higher = here.offset(Direction::Up);
    assert!(w.can_survive(stem, here), "grass below the stem");
    assert!(w.can_survive(head, here), "grass below the head");
    assert!(!w.can_survive(head, higher), "air below the head");
    put_kind(&mut w, here, BlockKind::BigDripleafStem);
    assert!(w.can_survive(head, higher), "a stem below the head");
    assert!(w.can_survive(stem, higher), "a stem below a stem");
  }

  #[test]
  fn r252_chorus_plant_and_flower_stand_on_end_stone_only() {
    let mut w = flat_world();
    let here = ground().offset(Direction::Up);
    let plant = w.state_of(BlockKind::ChorusPlant);
    let flower = w.state_of(BlockKind::ChorusFlower);
    assert!(!w.can_survive(plant, here), "grass below");
    assert!(!w.can_survive(flower, here), "grass below");
    put_kind(&mut w, ground(), BlockKind::Rock(RockKind::EndStone));
    assert!(w.can_survive(plant, here), "End Stone below the plant");
    assert!(w.can_survive(flower, here), "End Stone below the flower");
  }

  #[test]
  fn r224_hanging_plants_need_a_solid_block_above_and_crystals_one_below() {
    let mut w = flat_world();
    let roots = w.state_of(BlockKind::HangingRoots);
    let bud = w.state_of(BlockKind::SmallAmethystBud);
    let above = ground().offset(Direction::Up);
    let ceiling = above.offset(Direction::Up);
    assert!(!w.can_survive(roots, above), "no block above");
    put_kind(&mut w, ceiling, BlockKind::Rock(RockKind::Stone));
    assert!(w.can_survive(roots, above), "a ceiling above");
    assert!(w.can_survive(bud, above), "a floor below");
    assert!(!w.can_survive(bud, ceiling), "air below");
  }

  #[test]
  fn crops_need_farmland() {
    let w = flat_world();
    let wheat = w.state_of(BlockKind::Crop(CropKind::Wheat));
    assert!(!w.can_survive(wheat, ground().offset(Direction::Up)));
  }

  #[test]
  fn r256_nether_wart_stands_on_soul_sand_and_not_on_farmland() {
    let mut w = flat_world();
    let wart = w.state_of(BlockKind::Crop(CropKind::NetherWart));
    let here = ground().offset(Direction::Up);
    assert!(!w.can_survive(wart, here), "grass below (L1793)");
    put_kind(&mut w, ground(), BlockKind::Farmland);
    assert!(!w.can_survive(wart, here), "farmland is not Soul Sand");
    put_kind(&mut w, ground(), BlockKind::SoulSand);
    assert!(w.can_survive(wart, here), "Soul Sand below (L1793)");
  }

  #[test]
  fn r259_the_wither_rose_sits_on_dirt_types_and_the_nether_grounds() {
    let mut w = flat_world();
    let rose = w.state_of(BlockKind::Flower(SmallFlower::WitherRose));
    let here = ground().offset(Direction::Up);
    let yes = [
      BlockKind::Dirt,
      BlockKind::CoarseDirt,
      BlockKind::RootedDirt,
      BlockKind::Rock(RockKind::Netherrack),
      BlockKind::SoulSand,
      BlockKind::SoulSoil,
    ];
    for kind in yes {
      put_kind(&mut w, ground(), kind);
      assert!(w.can_survive(rose, here), "{kind:?} takes it (L1685)");
    }
    // Grass, mud, and Farmland are vegetation ground, but not dirt-type
    // (L1606, L1788), so the rose does not stand on them (R259).
    let no = [BlockKind::GrassBlock, BlockKind::Mud, BlockKind::Farmland];
    for kind in no {
      put_kind(&mut w, ground(), kind);
      assert!(!w.can_survive(rose, here), "{kind:?} refuses it");
    }
  }

  #[test]
  fn break_block_drops_and_refuses_bedrock() {
    let mut w = flat_world();
    let b = w
      .break_block(ground(), BreakContext::BARE)
      .expect("broken");
    assert_eq!(b.old, w.state_of(BlockKind::GrassBlock));
    assert_eq!(b.drops.len(), 1);
    let bedrock = BlockPos::new(0, -64, 0);
    assert_eq!(
      w.break_block(bedrock, BreakContext::BARE),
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
        ..BreakContext::BARE
      },
    )
    .expect("broken");
    assert_eq!(w.kind_at(at), Some(BlockKind::Water));
  }

  #[test]
  fn r675_silk_touch_lifts_ice_and_leaves_no_water() {
    let mut w = flat_world();
    let at = ground().offset(Direction::Up);
    let silk = BreakContext {
      silk_touch: true,
      ..BreakContext::BARE
    };
    for kind in [BlockKind::Ice, BlockKind::PackedIce, BlockKind::BlueIce] {
      put_kind(&mut w, at, kind);
      let broken = w.break_block(at, silk).expect("broken");
      let own = w.content().items.id(ItemKind::Block(kind));
      let got: Vec<_> =
        broken.drops.iter().map(|d| (d.item, d.count)).collect();
      assert_eq!(got, [(own, 1)], "{kind:?} (L1612)");
      assert_eq!(w.kind_at(at), Some(BlockKind::Air), "{kind:?} (L2316)");
    }
  }

  #[test]
  fn r675_sculk_gives_its_experience_and_silk_touch_the_block() {
    let mut w = flat_world();
    let at = ground().offset(Direction::Up);
    let silk = BreakContext {
      silk_touch: true,
      ..BreakContext::BARE
    };
    let rich = BreakContext {
      fortune: 3,
      ..BreakContext::BARE
    };
    for (kind, xp) in [
      (BlockKind::Sculk, 1),
      (BlockKind::SculkCatalyst, 5),
      (BlockKind::SculkShrieker, 5),
      (BlockKind::SculkSensor, 5),
      (BlockKind::CalibratedSculkSensor, 5),
    ] {
      for how in [BreakContext::BARE, rich] {
        put_kind(&mut w, at, kind);
        let broken = w.break_block(at, how).expect("broken");
        assert!(broken.drops.is_empty(), "{kind:?} drops nothing");
        assert_eq!(broken.xp, xp, "{kind:?}: the owner's figure");
      }
      put_kind(&mut w, at, kind);
      let broken = w.break_block(at, silk).expect("broken");
      assert_eq!(broken.drops.len(), 1, "{kind:?} itself");
      assert_eq!(broken.xp, 0, "{kind:?}: no experience (L4852)");
    }
  }

  #[test]
  fn r675_no_drops_mean_no_experience_either() {
    let mut w = flat_world();
    let at = ground().offset(Direction::Up);
    put_kind(&mut w, at, BlockKind::SculkCatalyst);
    let creative = BreakContext {
      drop_items: false,
      ..BreakContext::BARE
    };
    let broken = w.break_block(at, creative).expect("broken");
    assert_eq!((broken.drops.len(), broken.xp), (0, 0));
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
  fn r242_a_trapped_chest_pairs_only_with_a_trapped_chest() {
    let mut w = flat_world();
    w.place_block(&ctx(BlockKind::Chest, ground(), Direction::Up))
      .expect("chest");
    w.place_block(&ctx(
      BlockKind::TrappedChest,
      ground().add(1, 0, 0),
      Direction::Up,
    ))
    .expect("trapped chest");
    let chest = w.block(ground().offset(Direction::Up)).expect("loaded");
    let trapped = w.block(ground().add(1, 1, 0)).expect("loaded");
    let single = ChestType::Single.index();
    assert_eq!(w.value(chest, PropertyKey::ChestType), single);
    assert_eq!(w.value(trapped, PropertyKey::ChestType), single);
    w.place_block(&ctx(
      BlockKind::TrappedChest,
      ground().add(2, 0, 0),
      Direction::Up,
    ))
    .expect("trapped chest");
    let first = w.block(ground().add(1, 1, 0)).expect("loaded");
    let second = w.block(ground().add(2, 1, 0)).expect("loaded");
    assert_ne!(w.value(first, PropertyKey::ChestType), single);
    assert_ne!(w.value(second, PropertyKey::ChestType), single);
  }

  #[test]
  fn r242_copper_chests_pair_only_within_their_own_stage() {
    let mut w = flat_world();
    let unaffected = BlockKind::CopperChest(CopperStage::Unaffected);
    let exposed = BlockKind::CopperChest(CopperStage::Exposed);
    w.place_block(&ctx(unaffected, ground(), Direction::Up))
      .expect("copper chest");
    w.place_block(&ctx(exposed, ground().add(1, 0, 0), Direction::Up))
      .expect("exposed copper chest");
    let single = ChestType::Single.index();
    let a = w.block(ground().offset(Direction::Up)).expect("loaded");
    let b = w.block(ground().add(1, 1, 0)).expect("loaded");
    assert_eq!(w.value(a, PropertyKey::ChestType), single);
    assert_eq!(w.value(b, PropertyKey::ChestType), single);
    w.place_block(&ctx(unaffected, ground().add(2, 0, 0), Direction::Up))
      .expect("copper chest");
    let c = w.block(ground().add(2, 1, 0)).expect("loaded");
    assert_eq!(w.value(c, PropertyKey::ChestType), single, "no pair");
    w.place_block(&ctx(unaffected, ground().add(3, 0, 0), Direction::Up))
      .expect("copper chest");
    let c = w.block(ground().add(2, 1, 0)).expect("loaded");
    let d = w.block(ground().add(3, 1, 0)).expect("loaded");
    assert_ne!(w.value(c, PropertyKey::ChestType), single, "a pair");
    assert_ne!(w.value(d, PropertyKey::ChestType), single, "a pair");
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

  #[test]
  fn r572_a_bed_does_not_take_the_cell_of_another_bed() {
    let mut w = flat_world();
    let bed = BlockKind::Bed(DyeColor::Red);
    // The yaw of `ctx` is 0 for both beds, so both point the same way.
    let look = Direction::from_yaw(0.0);
    w.place_block(&ctx(bed, ground(), Direction::Up))
      .expect("placed");
    let foot = ground().offset(Direction::Up);
    let head = foot.offset(look);
    let before = (w.block(foot), w.block(head));
    assert_eq!(w.kind_at(head), Some(bed), "the first bed has a head");
    // The head of this one would lie on the foot of the first.
    let beside = ground().offset(look.opposite());
    assert_eq!(
      w.place_block(&ctx(bed, beside, Direction::Up)),
      Err(PlaceError::NotReplaceable)
    );
    assert_eq!((w.block(foot), w.block(head)), before, "it is whole");
  }

  #[test]
  fn r602_nothing_is_placed_in_a_ward_nor_broken_there() {
    let mut w = flat_world();
    let cell = ground().offset(Direction::Up);
    let slab = BlockKind::RockSlab(RockKind::Stone);
    w.set_wards(vec![(ground(), cell)]);
    let warded = Err(PlaceError::Warded);
    let dirt = ctx(BlockKind::Dirt, ground(), Direction::Up);
    assert_eq!(w.place_block(&dirt), warded);
    // A bed whose foot lies outside and whose head would lie in the ward:
    // the yaw of 0 looks south.
    let bed = BlockKind::Bed(DyeColor::Red);
    let beside = ctx(bed, ground().add(0, 0, -1), Direction::Up);
    assert_eq!(w.place_block(&beside), warded);
    assert_eq!(w.block(cell), Some(BlockStateId::AIR));
    assert_eq!(w.block(cell.add(0, 0, -1)), Some(BlockStateId::AIR));
    // A second slab on one that stands in the ward.
    put_kind(&mut w, cell, slab);
    let half = w.block(cell);
    let again = ctx(slab, cell, Direction::Up);
    assert_eq!(w.place_block(&again), warded);
    assert_eq!(w.block(cell), half);
    let how = BreakContext::BARE;
    let kept = Err(WorldError::Unbreakable(cell));
    assert_eq!(w.break_block(cell, how), kept);
    assert_eq!(w.block(cell), half);
    // On free ground all of it goes.
    w.set_wards(Vec::new());
    assert!(w.place_block(&beside).is_err(), "the slab is in the way");
    assert!(w.place_block(&again).is_ok());
    assert!(w.break_block(cell, how).is_ok());
    assert!(w.place_block(&beside).is_ok());
  }

  #[test]
  fn r612_a_door_that_is_put_down_open_or_broken_is_silent() {
    let mut w = flat_world();
    let lower = ground().offset(Direction::Up);
    let source = lower.offset(Direction::East);
    let redstone = BlockKind::MineralBlock(MineralKind::Redstone);
    put_kind(&mut w, source, redstone);
    let door = BlockKind::IronDoor;
    w.place_block(&ctx(door, ground(), Direction::Up)).expect("placed");
    let s = w.block(lower).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Open), 1, "the power opens it");
    assert!(moved(&mut w).is_empty(), "it stood open from the start");
    put_kind(&mut w, source, BlockKind::Air);
    assert_eq!(moved(&mut w), [(door, false)], "now it moves");
    let broken = BreakContext::BARE;
    w.break_block(lower, broken).expect("broken");
    assert!(moved(&mut w).is_empty());
    // A source that is put down beside a door opens it, and is heard.
    w.place_block(&ctx(door, ground(), Direction::Up)).expect("placed");
    let under = source.offset(Direction::Down);
    w.place_block(&ctx(redstone, under, Direction::Up)).expect("placed");
    assert_eq!(moved(&mut w), [(door, true)]);
  }
}
