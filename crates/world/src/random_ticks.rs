//! Random-tick growth, spread, decay, and weathering, and bone meal
//! (Spec 1.1.3, 4.4.3, 4.4.6, 4.4.7, 4.4.10, 5.13.2); free functions
//! serving `World`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::block_updates::vegetation_ground;
use crate::copper_wax::is_waxed;
use crate::door;
use crate::{fluid_flow, World, WorldEvent};
use haiku_content::{
  BlockKind, BlockStateId, BlockTag, Content, CopperStage, CropKind,
  DoubleBlockHalf, FluidKind, PropertyKey, StateFlags,
};
use haiku_core::{BlockPos, Direction, Vec3};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Grass and mycelium spread with raw light 9 or more above (Spec
/// 4.4.3 (L1605)).
const SPREAD_LIGHT: u8 = 9;

/// Spread attempts per random tick (Spec 4.4.3 (L1605)).
const SPREAD_ATTEMPTS: u32 = 4;

/// Spread reach below the block (Spec 4.4.3 (L1605)).
const SPREAD_DOWN: i32 = -3;

/// Spread reach above the block (Spec 4.4.3 (L1605)).
const SPREAD_UP: i32 = 1;

/// A fully opaque cell, which turns grass back to dirt (Spec 4.4.3
/// (L1605)).
const OPAQUE: u8 = 15;

/// Farmland finds water within this many blocks sideways (Spec 4.4.3
/// (L1607)).
const FARMLAND_WATER_RANGE: i32 = 4;

/// Wet farmland moisture (Spec 4.4.3 (L1607)).
const MAX_MOISTURE: u8 = 7;

/// Snow layers melt above this block light (Spec 4.4.3 (L1611)).
const SNOW_MELT_ABOVE: u8 = 11;

/// Ice melts above this block light minus its own opacity (Spec 4.4.3
/// (L1612), inferred there).
const ICE_MELT_BASE: u8 = 11;

/// The leaf distance of a decaying leaf (Spec 4.4.6 (L1675)).
const MAX_LEAF_DISTANCE: u8 = 7;

/// Saplings and crops grow with raw light 9 or more (Spec 4.4.6
/// (L1679), 4.4.7 (L1690)).
const GROW_LIGHT: u8 = 9;

/// A sapling advances with chance 1 in 7 (Spec 4.4.6 (L1679)).
const SAPLING_ROLL: u32 = 7;

/// Bone meal advances a sapling with chance 0.45 (Spec 4.4.6 (L1679)).
const SAPLING_BONE_MEAL: f64 = 0.45;

/// Crops die below this raw light unless open to the sky (Spec 4.4.7
/// (L1690)).
const CROP_SURVIVE_LIGHT: u8 = 8;

/// Crop growth chance is 1 / (floor(25 / speed) + 1) (Spec 4.4.7
/// (L1690)).
const GROWTH_NUMERATOR: f32 = 25.0;

/// Base crop growth speed (Spec 4.4.7 (L1690)).
const BASE_SPEED: f32 = 1.0;

/// Farmland under a crop adds 1, or 3 when moist (Spec 4.4.7 (L1690);
/// the scaling reading of "3, 4, 2" is APPROX).
const DRY_FARMLAND: f32 = 1.0;

/// Moist farmland under a crop (moisture above 0) adds this to the
/// growth speed instead of `DRY_FARMLAND` (Spec 4.4.7 (L1690)).
const MOIST_FARMLAND: f32 = 3.0;

/// The eight farmland cells around the centre count a quarter (APPROX,
/// Spec 4.4.7 (L1690) "4").
const SIDE_FARMLAND_DIVISOR: f32 = 4.0;

/// Crowded crops grow at half speed (APPROX, Spec 4.4.7 (L1690) "2").
const CROWDED_DIVISOR: f32 = 2.0;

/// Ripe age of a beetroot (Spec 4.4.7 (L1689): ages 0 to 3).
const BEETROOT_MAX_AGE: u8 = 3;

/// Ripe age of Nether Wart (Spec 4.4.7 (L1687): ages 0 to 3). R256.
const NETHER_WART_MAX_AGE: u8 = 3;

/// Ripe age of the other crops and stems (Spec 4.4.7 (L1689): ages 0
/// to 7).
const CROP_MAX_AGE: u8 = 7;

/// Bone meal advances a crop 2 to 5 stages (Spec 4.4.7 (L1690)).
const BONE_MEAL_STAGES: (i32, i32) = (2, 5);

/// Sugar cane and cactus grow to 3 blocks (Spec 4.4.7 (L1687)).
const MAX_COLUMN: u32 = 3;

/// Sugar cane and cactus age wraps after 15 (Spec 4.4.7 (L1687)).
const MAX_COLUMN_AGE: u8 = 15;

/// A full-height cactus grows a flower with this chance on a wrap
/// (APPROX reading of Spec 4.4.7 (L1687) "0.25").
const FLOWER_AT_FULL_HEIGHT: f64 = 0.25;

/// A shorter cactus grows a flower instead of a segment with this
/// chance (APPROX reading of Spec 4.4.7 (L1687) "0.1").
const FLOWER_BELOW_FULL_HEIGHT: f64 = 0.1;

/// Cocoa advances with chance 1 in 5 (Spec 4.4.7 (L1687)).
const COCOA_ROLL: u32 = 5;

/// The ripe cocoa age (Spec 4.4.7 (L1687)).
const COCOA_MAX_AGE: u8 = 2;

/// Sweet berry bushes advance with this chance (APPROX; the spec gives
/// ages 0 to 3 only, Spec 4.4.7 (L1687)).
const BERRY_GROWTH: f64 = 0.2;

/// The ripe sweet berry age (Spec 4.4.7 (L1687)).
const BERRY_MAX_AGE: u8 = 3;

/// Kelp grows with this chance (APPROX; Spec 4.4.7 (L1687) gives the
/// age only).
const KELP_GROWTH: f64 = 0.14;

/// The oldest kelp (content `PropertySpec::AGE_25`). Our own value
/// (R85): the spec gives no kelp age.
const KELP_MAX_AGE: u8 = 25;

/// Mushrooms spread with chance 1 in 25 (APPROX; Spec 4.4.7 (L1687)
/// "random spread").
const MUSHROOM_ROLL: u32 = 25;

/// Mushrooms of the kind nearby, at this count or more, stop the
/// spread. Our own tunable (R84): the spec gives no count.
const MUSHROOM_CROWD: usize = 5;

/// Sideways radius of the mushroom crowd search. Our own tunable
/// (R84): the spec gives no radius.
const MUSHROOM_RANGE: i32 = 4;

/// Weathering is tried with chance 0.0569 per random tick (Spec
/// 4.4.10 (L1719)).
const COPPER_BASE: f64 = 0.0569;

/// Copper looks for neighbours within this Manhattan distance (APPROX;
/// Spec 4.4.10 (L1719) calls the shape inferred).
const COPPER_RANGE: i32 = 4;

/// Bone meal on grass: picks (Spec 4.4.3 (L1605), "about 128").
const BONE_MEAL_PICKS: u32 = 128;

/// Bone meal picks that grow a flower (Spec 4.4.3 (L1605)).
const BONE_MEAL_FLOWERS: f64 = 0.10;

/// Bone meal picks that grow short grass (Spec 4.4.3 (L1605)).
const BONE_MEAL_GRASS: f64 = 0.125;

/// Bone meal pick reach sideways (APPROX, "nearby" in Spec 4.4.3 (L1605)).
const BONE_MEAL_REACH: i32 = 3;

/// Frosted ice first updates 60 to 120 ticks after placement (Spec
/// 5.13.2 (L2317)).
const FROSTED_FIRST: (i32, i32) = (60, 120);

/// Frosted ice then updates every 20 to 40 ticks (Spec 5.13.2 (L2317)).
const FROSTED_REPEAT: (i32, i32) = (20, 40);

/// Frosted ice melts at once with fewer frosted neighbours than this
/// (Spec 5.13.2 (L2317)).
const FROSTED_MELT_BELOW: usize = 2;

/// Frosted ice ages faster with fewer frosted neighbours than this
/// (Spec 5.13.2 (L2317)).
const FROSTED_FAST_BELOW: usize = 4;

/// Frosted ice ages by light on a roll of 1 in 3, or always with fewer
/// than `FROSTED_FAST_BELOW` frosted neighbours. Our own tunable (R84):
/// Spec 5.13.2 (L2317) gives no roll, only that ageing follows light and
/// neighbours.
const FROSTED_AGE_ROLL: u32 = 3;

/// Frosted ice has four ages (Spec 5.13.2 (L2317): ages 0 to 3).
/// Without an age key in the v1 catalog, each ageing step melts it with
/// chance 1 in 4, our own tunable (R84).
const FROSTED_AGES: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Whether state `s` receives random ticks: the row flag (Spec 4.1.8),
/// lava (Spec 5.2.5 (L1907)), and copper that can still weather and is
/// not waxed (Spec 4.4.10 (L1719); R421). A copper door weathers once,
/// from its lower half, which steps the upper half with it (R420).
pub(crate) fn ticks_randomly(c: &Content, s: BlockStateId) -> bool {
  if c.blocks.info(s).flags.contains(StateFlags::RANDOM_TICKS) {
    return true;
  }
  match c.blocks.kind_of(s) {
    BlockKind::Lava => true,
    _ if upper_copper_door(c, s) => false,
    k => weathered(k).is_some() && !is_waxed(c, s),
  }
}

/// Whether `s` is the upper half of a copper door (R420). Such a half
/// takes no weathering tick of its own.
fn upper_copper_door(c: &Content, s: BlockStateId) -> bool {
  c.blocks.kind_of(s).is_copper_door()
    && c.blocks.value(s, PropertyKey::DoubleBlockHalf)
      == Some(DoubleBlockHalf::Upper.index())
}

/// The random tick of the block `s` at `pos`.
pub(crate) fn random_tick(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  players: &[Vec3],
) {
  let kind = w.kind_of(s);
  match kind {
    BlockKind::GrassBlock | BlockKind::Mycelium => {
      spread_grass(w, pos, kind)
    }
    BlockKind::Farmland => farmland(w, pos, s),
    BlockKind::SnowLayer => {
      if w.block_light(pos).is_some_and(|l| l > SNOW_MELT_ABOVE) {
        w.put(pos, BlockStateId::AIR);
      }
    }
    BlockKind::Ice => melt_ice(w, pos, s),
    BlockKind::Leaves(_) => decay(w, pos, s),
    BlockKind::Sapling(_) => {
      if w.raw_light(pos) >= GROW_LIGHT && w.rng().below(SAPLING_ROLL) == 0 {
        advance_sapling(w, pos, s);
      }
    }
    BlockKind::Crop(_) | BlockKind::PumpkinStem | BlockKind::MelonStem => {
      crop(w, pos, s)
    }
    BlockKind::SugarCane | BlockKind::Cactus => column(w, pos, s),
    BlockKind::Kelp => kelp(w, pos, s),
    BlockKind::SweetBerryBush => {
      let age = w.value(s, PropertyKey::Age);
      let lit = w.raw_light(pos.offset(Direction::Up)) >= GROW_LIGHT;
      if age < BERRY_MAX_AGE && lit && w.rng().chance(BERRY_GROWTH) {
        w.put(pos, w.with(s, PropertyKey::Age, age + 1));
      }
    }
    BlockKind::Cocoa => {
      let age = w.value(s, PropertyKey::Age);
      if age < COCOA_MAX_AGE && w.rng().below(COCOA_ROLL) == 0 {
        w.put(pos, w.with(s, PropertyKey::Age, age + 1));
      }
    }
    BlockKind::BrownMushroom | BlockKind::RedMushroom => {
      mushroom(w, pos, kind)
    }
    BlockKind::Lava => fluid_flow::lava_random_tick(w, pos, players),
    k => {
      // Waxed copper keeps its stage (Spec 4.4.10; R421).
      let waxed = is_waxed(w.content(), s);
      if let Some(next) = weathered(k).filter(|_| !waxed) {
        weather_copper(w, pos, s, next);
      }
    }
  }
}

/// Grass and mycelium spread onto dirt, or revert under an opaque or
/// unlit cell (Spec 4.4.3 (L1605-L1606)).
fn spread_grass(w: &mut World, pos: BlockPos, kind: BlockKind) {
  if !can_stay_grass(w, pos) {
    let dirt = w.state_of(BlockKind::Dirt);
    w.put(pos, dirt);
    return;
  }
  if w.raw_light(pos.offset(Direction::Up)) < SPREAD_LIGHT {
    return;
  }
  for _ in 0..SPREAD_ATTEMPTS {
    let dx = w.rng().range_i32(-1, 1);
    let dy = w.rng().range_i32(SPREAD_DOWN, SPREAD_UP);
    let dz = w.rng().range_i32(-1, 1);
    let t = pos.add(dx, dy, dz);
    if w.kind_at(t) != Some(BlockKind::Dirt) || !can_stay_grass(w, t) {
      continue;
    }
    let snowed =
      w.kind_at(t.offset(Direction::Up)) == Some(BlockKind::SnowLayer);
    if !snowed && w.raw_light(t.offset(Direction::Up)) >= SPREAD_LIGHT {
      let s = w.state_of(kind);
      w.put(t, s);
    }
  }
}

/// Grass survives under a cell that is not opaque and has some light
/// ("lacks light" read as raw light 0, APPROX).
fn can_stay_grass(w: &World, pos: BlockPos) -> bool {
  let above = pos.offset(Direction::Up);
  match w.info_at(above) {
    Some(info) => info.opacity < OPAQUE && w.raw_light(above) > 0,
    None => true,
  }
}

/// Farmland wets within 4 blocks of water or under rain, else dries,
/// and with no crop turns to dirt (Spec 4.4.3 (L1607)).
fn farmland(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let r = FARMLAND_WATER_RANGE;
  let mut wet = w.is_raining_at(pos.offset(Direction::Up));
  'search: for dy in -1..=1 {
    for dz in -r..=r {
      for dx in -r..=r {
        let p = pos.add(dx, dy, dz);
        if w.fluid(p).is_some_and(|f| f.kind == FluidKind::Water) {
          wet = true;
          break 'search;
        }
      }
    }
  }
  let m = w.value(s, PropertyKey::Moisture);
  if wet {
    if m < MAX_MOISTURE {
      w.put(pos, w.with(s, PropertyKey::Moisture, MAX_MOISTURE));
    }
  } else if m > 0 {
    w.put(pos, w.with(s, PropertyKey::Moisture, m - 1));
  } else if !maintains_farmland(w, pos.offset(Direction::Up)) {
    let dirt = w.state_of(BlockKind::Dirt);
    w.put(pos, dirt);
  }
}

/// Whether the block at `p` keeps farmland (Spec 4.6.3 (L1795)).
fn maintains_farmland(w: &World, p: BlockPos) -> bool {
  w.block(p).is_some_and(|s| {
    let c = w.content();
    c.tags
      .block_has(BlockTag::MaintainsFarmland, c.blocks.block_of(s))
  })
}

/// Ice melts into water above block light 11 minus its opacity (Spec
/// 4.4.3 (L1612), 5.13.2 (L2316)).
fn melt_ice(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let opacity = w.content().blocks.info(s).opacity;
  let threshold = ICE_MELT_BASE.saturating_sub(opacity);
  if w.block_light(pos).is_some_and(|l| l > threshold) {
    let water = w.state_of(BlockKind::Water);
    w.put(pos, water);
  }
}

/// A leaf that is not persistent and 7 from any log decays, dropping
/// its loot (Spec 4.4.6 (L1675)).
fn decay(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let persistent = w.value(s, PropertyKey::Persistent) == 1;
  let far = w.value(s, PropertyKey::Distance) == MAX_LEAF_DISTANCE;
  if !persistent && far {
    w.pop_block(pos);
  }
}

/// Recomputes a leaf's distance to the nearest log through leaves, at
/// most 7 (Spec 4.4.6 (L1675)).
pub(crate) fn leaf_distance_tick(w: &mut World, pos: BlockPos) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  let mut best = MAX_LEAF_DISTANCE;
  for d in Direction::ALL {
    let Some(n) = w.block(pos.offset(d)) else {
      continue;
    };
    let c = w.content();
    if c.tags.block_has(BlockTag::Logs, c.blocks.block_of(n)) {
      best = 1;
      break;
    }
    if let BlockKind::Leaves(_) = w.kind_of(n) {
      let nd = w.value(n, PropertyKey::Distance);
      best = best.min(nd.saturating_add(1)).min(MAX_LEAF_DISTANCE);
    }
  }
  if w.value(s, PropertyKey::Distance) != best {
    w.put(pos, w.with(s, PropertyKey::Distance, best));
  }
}

/// A sapling's growth step: stage 0 to 1, or at stage 1 the tree
/// (Spec 4.4.6 (L1679)).
fn advance_sapling(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let BlockKind::Sapling(wood) = w.kind_of(s) else {
    panic!("advance_sapling on a non-sapling");
  };
  if w.value(s, PropertyKey::Stage) == 0 {
    w.put(pos, w.with(s, PropertyKey::Stage, 1));
  } else {
    w.emit(WorldEvent::SaplingGrows { pos, wood });
  }
}

/// The ripe age of a crop or stem (Spec 4.4.7 (L1689), and L1687 for
/// Nether Wart, R256).
fn max_age(kind: BlockKind) -> u8 {
  match kind {
    BlockKind::Crop(CropKind::Beetroots) => BEETROOT_MAX_AGE,
    BlockKind::Crop(CropKind::NetherWart) => NETHER_WART_MAX_AGE,
    _ => CROP_MAX_AGE,
  }
}

/// Crop and stem growth (Spec 4.4.7 (L1690)); a ripe stem tries to
/// grow its fruit beside it.
///
/// Nether Wart takes no light rule (R572). The light rules of L1690 are
/// for the crops of L1689, and Nether Wart is listed apart from them
/// (L1687). The Nether Fortress document (8, 8.3) counts it among the
/// things of value in a fortress and names no light for its hall, so the
/// hall is taken as dark (APPROX). Its growth chance stays the crops'
/// (APPROX, R256).
fn crop(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let kind = w.kind_of(s);
  let needs_light = kind != BlockKind::Crop(CropKind::NetherWart);
  let light = w.raw_light(pos);
  if needs_light && light < CROP_SURVIVE_LIGHT && !w.can_see_sky(pos) {
    w.pop_block(pos);
    return;
  }
  if needs_light && light < GROW_LIGHT {
    return;
  }
  let speed = growth_speed(w, pos, kind);
  let roll = (GROWTH_NUMERATOR / speed).floor() as u32 + 1;
  if w.rng().below(roll) != 0 {
    return;
  }
  let age = w.value(s, PropertyKey::Age);
  if age < max_age(kind) {
    w.put(pos, w.with(s, PropertyKey::Age, age + 1));
    return;
  }
  let fruit = match kind {
    BlockKind::PumpkinStem => BlockKind::Pumpkin,
    BlockKind::MelonStem => BlockKind::Melon,
    _ => return,
  };
  let d = Direction::HORIZONTAL[w.rng().below(4) as usize];
  let t = pos.offset(d);
  let ground = w
    .kind_at(t.offset(Direction::Down))
    .is_some_and(vegetation_ground);
  if w.block(t) == Some(BlockStateId::AIR) && ground {
    let f = w.state_of(fruit);
    w.put(t, f);
  }
}

/// The growth speed of a crop from its farmland and neighbours (Spec
/// 4.4.7 (L1690), APPROX reading).
fn growth_speed(w: &World, pos: BlockPos, kind: BlockKind) -> f32 {
  let mut speed = BASE_SPEED;
  for dz in -1..=1 {
    for dx in -1..=1 {
      let p = pos.add(dx, -1, dz);
      let Some(s) = w.block(p) else {
        continue;
      };
      if w.kind_of(s) != BlockKind::Farmland {
        continue;
      }
      let mut g = if w.value(s, PropertyKey::Moisture) > 0 {
        MOIST_FARMLAND
      } else {
        DRY_FARMLAND
      };
      if dx != 0 || dz != 0 {
        g /= SIDE_FARMLAND_DIVISOR;
      }
      speed += g;
    }
  }
  let same = |dx: i32, dz: i32| w.kind_at(pos.add(dx, 0, dz)) == Some(kind);
  let row_z = same(0, -1) || same(0, 1);
  let row_x = same(-1, 0) || same(1, 0);
  let diagonal = same(-1, -1) || same(1, -1) || same(1, 1) || same(-1, 1);
  if (row_x && row_z) || diagonal {
    speed /= CROWDED_DIVISOR;
  }
  speed
}

/// Sugar cane and cactus: the age counts to 15, then the column grows
/// a block, up to 3 high (Spec 4.4.7 (L1687)).
fn column(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let above = pos.offset(Direction::Up);
  if !w.is_free_air(above) {
    return;
  }
  let kind = w.kind_of(s);
  let mut height = 1;
  while w.kind_at(pos.add(0, -(height as i32), 0)) == Some(kind) {
    height += 1;
  }
  let age = w.value(s, PropertyKey::Age);
  if age < MAX_COLUMN_AGE {
    w.put(pos, w.with(s, PropertyKey::Age, age + 1));
    return;
  }
  let grown = match (kind, height < MAX_COLUMN) {
    (BlockKind::Cactus, true) => {
      if w.rng().chance(FLOWER_BELOW_FULL_HEIGHT) {
        Some(BlockKind::CactusFlower)
      } else {
        Some(BlockKind::Cactus)
      }
    }
    (BlockKind::Cactus, false) => w
      .rng()
      .chance(FLOWER_AT_FULL_HEIGHT)
      .then_some(BlockKind::CactusFlower),
    (_, true) => Some(kind),
    (_, false) => None,
  };
  w.put(pos, w.with(s, PropertyKey::Age, 0));
  if let Some(k) = grown {
    let g = w.state_of(k);
    w.put(above, g);
  }
}

/// Kelp grows up into a water source (APPROX chance).
fn kelp(w: &mut World, pos: BlockPos, s: BlockStateId) {
  let age = w.value(s, PropertyKey::Age);
  let above = pos.offset(Direction::Up);
  let water_above = w.block(above).is_some_and(|a| {
    w.kind_of(a) == BlockKind::Water
      && w.fluid(above).is_some_and(|f| f.is_source())
  });
  if age < KELP_MAX_AGE && water_above && w.rng().chance(KELP_GROWTH) {
    let tip = w.with(w.state_of(BlockKind::Kelp), PropertyKey::Age, age + 1);
    w.put(above, tip);
    let plant = w.state_of(BlockKind::KelpPlant);
    w.put(pos, plant);
  }
}

/// Mushrooms spread to a dim neighbour cell unless crowded (APPROX).
fn mushroom(w: &mut World, pos: BlockPos, kind: BlockKind) {
  if w.rng().below(MUSHROOM_ROLL) != 0 {
    return;
  }
  let r = MUSHROOM_RANGE;
  let mut count = 0;
  for dy in -1..=1 {
    for dz in -r..=r {
      for dx in -r..=r {
        if w.kind_at(pos.add(dx, dy, dz)) == Some(kind) {
          count += 1;
        }
      }
    }
  }
  if count >= MUSHROOM_CROWD {
    return;
  }
  let dx = w.rng().range_i32(-1, 1);
  let dy = w.rng().range_i32(-1, 1);
  let dz = w.rng().range_i32(-1, 1);
  let t = pos.add(dx, dy, dz);
  let s = w.state_of(kind);
  if w.is_free_air(t) && w.can_survive(s, t) {
    w.put(t, s);
  }
}

/// The next weathering stage of a copper block kind, `None` for
/// oxidized and for blocks that do not weather (Spec 4.4.10 (L1718)). A
/// waxed door or trapdoor has no next stage, as it never weathers (R423).
pub(crate) fn weathered(k: BlockKind) -> Option<BlockKind> {
  let next = |s: CopperStage| -> Option<CopperStage> {
    match s {
      CopperStage::Unaffected => Some(CopperStage::Exposed),
      CopperStage::Exposed => Some(CopperStage::Weathered),
      CopperStage::Weathered => Some(CopperStage::Oxidized),
      CopperStage::Oxidized => None,
    }
  };
  Some(match k {
    BlockKind::CopperBlock(s) => BlockKind::CopperBlock(next(s)?),
    BlockKind::CutCopper(s) => BlockKind::CutCopper(next(s)?),
    BlockKind::CutCopperStairs(s) => BlockKind::CutCopperStairs(next(s)?),
    BlockKind::CutCopperSlab(s) => BlockKind::CutCopperSlab(next(s)?),
    BlockKind::ChiseledCopper(s) => BlockKind::ChiseledCopper(next(s)?),
    BlockKind::CopperGrate(s) => BlockKind::CopperGrate(next(s)?),
    BlockKind::CopperBars(s) => BlockKind::CopperBars(next(s)?),
    BlockKind::CopperChain(s) => BlockKind::CopperChain(next(s)?),
    BlockKind::LightningRod(s) => BlockKind::LightningRod(next(s)?),
    BlockKind::CopperLantern(s) => BlockKind::CopperLantern(next(s)?),
    BlockKind::CopperBulb(s) => BlockKind::CopperBulb(next(s)?),
    BlockKind::CopperChest(s) => BlockKind::CopperChest(next(s)?),
    BlockKind::CopperDoor(s) => BlockKind::CopperDoor(next(s)?),
    BlockKind::CopperTrapdoor(s) => BlockKind::CopperTrapdoor(next(s)?),
    _ => return None,
  })
}

/// The stage of a copper kind (oxidized included). A waxed door or
/// trapdoor keeps the stage it was waxed at (R423), though it never moves
/// from it.
pub(crate) fn copper_stage(k: BlockKind) -> Option<CopperStage> {
  match k {
    BlockKind::CopperBlock(s)
    | BlockKind::CutCopper(s)
    | BlockKind::CutCopperStairs(s)
    | BlockKind::CutCopperSlab(s)
    | BlockKind::ChiseledCopper(s)
    | BlockKind::CopperGrate(s)
    | BlockKind::CopperBars(s)
    | BlockKind::CopperChain(s)
    | BlockKind::LightningRod(s)
    | BlockKind::CopperBulb(s)
    | BlockKind::CopperChest(s)
    | BlockKind::CopperDoor(s)
    | BlockKind::WaxedCopperDoor(s)
    | BlockKind::CopperTrapdoor(s)
    | BlockKind::WaxedCopperTrapdoor(s)
    | BlockKind::CopperLantern(s) => Some(s),
    _ => None,
  }
}

/// The order of a stage, 0 for unaffected.
pub(crate) fn stage_rank(s: CopperStage) -> usize {
  CopperStage::ALL
    .iter()
    .position(|&x| x == s)
    .expect("every stage is listed")
}

/// Weathering (Spec 4.4.10 (L1719)): base chance 0.0569; a less
/// weathered copper block nearby holds it back, more weathered ones
/// raise the chance as ((more + 1) / (all + 1)) squared (APPROX shape).
fn weather_copper(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
  next: BlockKind,
) {
  if !w.rng().chance(COPPER_BASE) {
    return;
  }
  let own =
    stage_rank(copper_stage(w.kind_of(s)).expect("weathering copper"));
  // The other half of a copper door is the same block, not a neighbour
  // (R420).
  let other = door::copper_other_half(w, pos, s);
  let (mut same, mut more) = (0_u32, 0_u32);
  let r = COPPER_RANGE;
  for dy in -r..=r {
    for dz in -r..=r {
      for dx in -r..=r {
        let manhattan = dx.abs() + dy.abs() + dz.abs();
        if manhattan == 0 || manhattan > r {
          continue;
        }
        let at = pos.add(dx, dy, dz);
        if other == Some(at) {
          continue;
        }
        let Some(n) = w.block(at) else {
          continue;
        };
        // Waxed neighbours are not weathering blocks (APPROX; R421).
        if is_waxed(w.content(), n) {
          continue;
        }
        let Some(stage) = copper_stage(w.kind_of(n)) else {
          continue;
        };
        let rank = stage_rank(stage);
        if rank < own {
          return;
        }
        if rank > own {
          more += 1;
        } else {
          same += 1;
        }
      }
    }
  }
  let ratio = f64::from(more + 1) / f64::from(same + more + 1);
  if w.rng().chance(ratio * ratio) {
    let new = convert(w, s, next);
    door::put_stage(w, pos, s, new);
  }
}

/// The state of `kind` with the property values of `s` it shares. Used by
/// the random ticks and by the coral death (R376).
pub(crate) fn convert(
  w: &World,
  s: BlockStateId,
  kind: BlockKind,
) -> BlockStateId {
  let blocks = &w.content().blocks;
  let old = blocks.def(blocks.block_of(s));
  let mut out = blocks.default_state(kind);
  let new_def = blocks.def(blocks.block_of(out));
  for spec in old.properties {
    if new_def.property_index(spec.key).is_some() {
      let v = w.value(s, spec.key);
      out = blocks.with_value(out, spec.key, v);
    }
  }
  out
}

/// Schedules the first frosted ice update (Spec 5.13.2 (L2317)).
pub(crate) fn schedule_frosted_ice(
  w: &mut World,
  pos: BlockPos,
  s: BlockStateId,
) {
  let delay = w.rng().range_i32(FROSTED_FIRST.0, FROSTED_FIRST.1) as u32;
  w.schedule_state(pos, s, delay);
}

/// A frosted ice update (Spec 5.13.2 (L2317)): it melts with fewer
/// than two frosted neighbours, else ages when lit or lonely; the four
/// ages are drawn as a 1 in 4 melt per ageing step (APPROX).
pub(crate) fn frosted_ice_tick(w: &mut World, pos: BlockPos) {
  let s = w.block(pos).expect("a due tick is in a loaded chunk");
  let frosted = Direction::ALL
    .iter()
    .filter(|&&d| w.kind_at(pos.offset(d)) == Some(BlockKind::FrostedIce))
    .count();
  let water = w.state_of(BlockKind::Water);
  if frosted < FROSTED_MELT_BELOW {
    w.put(pos, water);
    return;
  }
  let opacity = w.content().blocks.info(s).opacity;
  let lit = w.raw_light(pos) > ICE_MELT_BASE.saturating_sub(opacity);
  let ages =
    w.rng().below(FROSTED_AGE_ROLL) == 0 || frosted < FROSTED_FAST_BELOW;
  if ages && lit && w.rng().below(FROSTED_AGES) == 0 {
    w.put(pos, water);
    return;
  }
  let delay = w.rng().range_i32(FROSTED_REPEAT.0, FROSTED_REPEAT.1) as u32;
  w.schedule_state(pos, s, delay);
}

/// Bone meal (Spec 4.4.3 (L1605), 4.4.6 (L1679), 4.4.7 (L1690)):
/// crops and stems gain 2 to 5 stages, saplings advance with chance
/// 0.45, grass grows plants around it. True when the item is used up.
pub(crate) fn apply_bone_meal(w: &mut World, pos: BlockPos) -> bool {
  let Some(s) = w.block(pos) else {
    return false;
  };
  let kind = w.kind_of(s);
  match kind {
    BlockKind::Crop(_) | BlockKind::PumpkinStem | BlockKind::MelonStem => {
      let age = w.value(s, PropertyKey::Age);
      let max = max_age(kind);
      if age >= max {
        return false;
      }
      let gain = w.rng().range_i32(BONE_MEAL_STAGES.0, BONE_MEAL_STAGES.1);
      let new = (i32::from(age) + gain).min(i32::from(max)) as u8;
      w.put(pos, w.with(s, PropertyKey::Age, new));
      true
    }
    BlockKind::Sapling(_) => {
      if w.rng().chance(SAPLING_BONE_MEAL) {
        advance_sapling(w, pos, s);
      }
      true
    }
    BlockKind::GrassBlock => {
      if w.block(pos.offset(Direction::Up)) != Some(BlockStateId::AIR) {
        return false;
      }
      grow_around(w, pos);
      true
    }
    _ => false,
  }
}

/// Bone meal on grass: about 128 picks near `pos`, flowers on 10
/// percent from the biome's list and short grass on 12.5 percent (Spec
/// 4.4.3 (L1605); flowers from `BiomeDef.flowers`, R46).
fn grow_around(w: &mut World, pos: BlockPos) {
  for _ in 0..BONE_MEAL_PICKS {
    let dx = w.rng().range_i32(-BONE_MEAL_REACH, BONE_MEAL_REACH);
    let dy = w.rng().range_i32(-1, 1);
    let dz = w.rng().range_i32(-BONE_MEAL_REACH, BONE_MEAL_REACH);
    let ground = pos.add(dx, dy, dz);
    let t = ground.offset(Direction::Up);
    let open = w.is_free_air(t);
    if w.kind_at(ground) != Some(BlockKind::GrassBlock) || !open {
      continue;
    }
    let roll = w.rng().next_f64();
    let plant = if roll < BONE_MEAL_FLOWERS {
      pick_flower(w, t)
    } else if roll < BONE_MEAL_FLOWERS + BONE_MEAL_GRASS {
      Some(BlockKind::ShortGrass)
    } else {
      None
    };
    if let Some(k) = plant {
      place_plant(w, t, k);
    }
  }
}

/// A weighted flower of the biome at `pos`, if it lists any.
fn pick_flower(w: &mut World, pos: BlockPos) -> Option<BlockKind> {
  let biome = w.biome(pos)?;
  let flowers = w.content().biome(biome).flowers;
  let total: u32 = flowers.iter().map(|&(_, wt)| wt).sum();
  if total == 0 {
    return None;
  }
  let mut roll = w.rng().below(total);
  for &(k, wt) in flowers {
    if roll < wt {
      return Some(k);
    }
    roll -= wt;
  }
  unreachable!("the roll is below the weight total")
}

/// Places plant `k` at `pos`, both halves for a tall plant.
fn place_plant(w: &mut World, pos: BlockPos, k: BlockKind) {
  let s = w.state_of(k);
  let blocks = &w.content().blocks;
  if blocks.value(s, PropertyKey::DoubleBlockHalf).is_some() {
    if !w.is_free_air(pos.offset(Direction::Up)) {
      return;
    }
    let upper = w.with(
      s,
      PropertyKey::DoubleBlockHalf,
      DoubleBlockHalf::Upper.index(),
    );
    w.put_quiet(pos, s);
    w.put_quiet(pos.offset(Direction::Up), upper);
    w.notify(&[pos, pos.offset(Direction::Up)]);
  } else if w.can_survive(s, pos) {
    w.put(pos, s);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::world::tests::{flat_world, put_kind, SURFACE};
  use crate::SetBlockFlags;
  use haiku_content::{ChestType, LeafType, RockKind, TallFlower, WoodType};

  fn ground() -> BlockPos {
    BlockPos::new(1, SURFACE, 1)
  }

  #[test]
  fn spec_4_1_8_tickers_include_lava_and_copper() {
    let c = Content::get();
    let lava = c.blocks.default_state(BlockKind::Lava);
    assert!(ticks_randomly(c, lava));
    let fresh = c
      .blocks
      .default_state(BlockKind::CopperBlock(CopperStage::Unaffected));
    assert!(ticks_randomly(c, fresh));
    let done = c
      .blocks
      .default_state(BlockKind::CopperBlock(CopperStage::Oxidized));
    assert!(!ticks_randomly(c, done));
    assert!(!ticks_randomly(c, c.blocks.default_state(BlockKind::Dirt)));
  }

  #[test]
  fn spec_4_4_10_weathering_steps_through_four_stages() {
    let k = BlockKind::CutCopperStairs(CopperStage::Unaffected);
    let k = weathered(k).expect("exposed");
    let k = weathered(k).expect("weathered");
    let k = weathered(k).expect("oxidized");
    assert_eq!(k, BlockKind::CutCopperStairs(CopperStage::Oxidized));
    assert_eq!(weathered(k), None);
    assert_eq!(COPPER_BASE, 0.0569);
  }

  #[test]
  fn spec_4_4_10_lone_copper_weathers_at_the_base_rate() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::CopperBlock(CopperStage::Unaffected));
    let s = w.block(p).expect("loaded");
    let next = BlockKind::CopperBlock(CopperStage::Exposed);
    let mut changed = 0;
    for _ in 0..2_000 {
      w.set_block(p, s, SetBlockFlags::RAW).expect("loaded");
      weather_copper(&mut w, p, s, next);
      if w.kind_at(p) == Some(next) {
        changed += 1;
      }
    }
    // 0.0569 of 2,000 is about 114.
    assert!((70..=160).contains(&changed), "{changed}");
  }

  #[test]
  fn r240_copper_bulbs_weather_to_the_next_stage_and_keep_their_lit_state() {
    let first = BlockKind::CopperBulb(CopperStage::Unaffected);
    let exposed = BlockKind::CopperBulb(CopperStage::Exposed);
    assert_eq!(weathered(first), Some(exposed), "L1718");
    let oxidized = BlockKind::CopperBulb(CopperStage::Oxidized);
    assert_eq!(weathered(oxidized), None, "oxidized is the last stage");
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let lit = w.with(w.state_of(first), PropertyKey::Lit, 1);
    w.set_block(p, lit, SetBlockFlags::RAW).expect("loaded");
    let next = convert(&w, lit, exposed);
    assert_eq!(w.kind_of(next), exposed);
    assert_eq!(w.value(next, PropertyKey::Lit), 1, "lit is kept");
    assert_eq!(w.value(next, PropertyKey::Powered), 0, "unpowered");
  }

  #[test]
  fn r242_copper_chests_weather_and_keep_their_chest_state() {
    let first = BlockKind::CopperChest(CopperStage::Unaffected);
    let exposed = BlockKind::CopperChest(CopperStage::Exposed);
    assert_eq!(weathered(first), Some(exposed), "L1718");
    let oxidized = BlockKind::CopperChest(CopperStage::Oxidized);
    assert_eq!(weathered(oxidized), None, "oxidized is the last stage");
    let c = Content::get();
    assert!(ticks_randomly(c, c.blocks.default_state(first)));
    assert!(!ticks_randomly(c, c.blocks.default_state(oxidized)));
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let left = w.with(
      w.state_of(first),
      PropertyKey::ChestType,
      ChestType::Left.index(),
    );
    w.set_block(p, left, SetBlockFlags::RAW).expect("loaded");
    let next = convert(&w, left, exposed);
    assert_eq!(w.kind_of(next), exposed);
    assert_eq!(
      w.value(next, PropertyKey::ChestType),
      ChestType::Left.index(),
      "the half of a double chest is kept"
    );
  }

  #[test]
  fn spec_4_4_3_grass_spreads_onto_lit_dirt() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Dirt);
    for _ in 0..400 {
      spread_grass(&mut w, ground().add(1, 0, 0), BlockKind::GrassBlock);
    }
    assert_eq!(w.kind_at(ground()), Some(BlockKind::GrassBlock));
  }

  #[test]
  fn spec_4_4_3_grass_under_an_opaque_block_reverts() {
    let mut w = flat_world();
    put_kind(
      &mut w,
      ground().offset(Direction::Up),
      BlockKind::Rock(RockKind::Stone),
    );
    spread_grass(&mut w, ground(), BlockKind::GrassBlock);
    assert_eq!(w.kind_at(ground()), Some(BlockKind::Dirt));
  }

  #[test]
  fn spec_4_4_3_farmland_dries_then_turns_to_dirt() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Farmland);
    let wet =
      w.with(w.block(ground()).expect("loaded"), PropertyKey::Moisture, 7);
    w.set_block(ground(), wet, SetBlockFlags::RAW)
      .expect("loaded");
    for m in (0..7).rev() {
      let s = w.block(ground()).expect("loaded");
      farmland(&mut w, ground(), s);
      assert_eq!(
        w.value(w.block(ground()).expect("loaded"), PropertyKey::Moisture),
        m
      );
    }
    let s = w.block(ground()).expect("loaded");
    farmland(&mut w, ground(), s);
    assert_eq!(w.kind_at(ground()), Some(BlockKind::Dirt));
  }

  #[test]
  fn spec_4_4_3_farmland_within_4_of_water_is_wet() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Farmland);
    put_kind(&mut w, ground().add(4, 0, 0), BlockKind::Water);
    let s = w.block(ground()).expect("loaded");
    farmland(&mut w, ground(), s);
    let s = w.block(ground()).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Moisture), 7);
  }

  #[test]
  fn spec_4_4_3_snow_melts_above_block_light_11() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::SnowLayer);
    let s = w.block(p).expect("loaded");
    random_tick(&mut w, p, s, &[]);
    assert_eq!(w.kind_at(p), Some(BlockKind::SnowLayer));
    put_kind(&mut w, p.add(1, 0, 0), BlockKind::Lantern);
    random_tick(&mut w, p, s, &[]);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
  }

  #[test]
  fn spec_5_13_2_ice_melts_in_strong_block_light() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::Ice);
    let s = w.block(p).expect("loaded");
    melt_ice(&mut w, p, s);
    assert_eq!(w.kind_at(p), Some(BlockKind::Ice));
    put_kind(&mut w, p.add(1, 0, 0), BlockKind::Lantern);
    melt_ice(&mut w, p, s);
    assert_eq!(w.kind_at(p), Some(BlockKind::Water));
  }

  #[test]
  fn spec_4_4_6_leaves_decay_at_distance_7_unless_persistent() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    let leaf = w.state_of(BlockKind::Leaves(LeafType::Oak));
    assert_eq!(w.value(leaf, PropertyKey::Distance), 7);
    w.set_block(p, leaf, SetBlockFlags::RAW).expect("loaded");
    decay(&mut w, p, leaf);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air));
    let kept = w.with(leaf, PropertyKey::Persistent, 1);
    w.set_block(p, kept, SetBlockFlags::RAW).expect("loaded");
    decay(&mut w, p, kept);
    assert_eq!(w.block(p), Some(kept));
  }

  #[test]
  fn spec_4_4_6_leaf_distance_counts_from_logs() {
    let mut w = flat_world();
    let log = ground().offset(Direction::Up);
    put_kind(&mut w, log, BlockKind::Log(WoodType::Oak));
    let leaf = w.state_of(BlockKind::Leaves(LeafType::Oak));
    for i in 1..=8 {
      let p = log.add(i, 0, 0);
      w.set_block(p, leaf, SetBlockFlags::RAW).expect("loaded");
    }
    for _ in 0..8 {
      for i in 1..=8 {
        leaf_distance_tick(&mut w, log.add(i, 0, 0));
      }
    }
    for i in 1..=8 {
      let s = w.block(log.add(i, 0, 0)).expect("loaded");
      let want = (i as u8).min(7);
      assert_eq!(w.value(s, PropertyKey::Distance), want, "leaf {i}");
    }
  }

  #[test]
  fn spec_4_4_6_sapling_stage_then_tree_event() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::Sapling(WoodType::Birch));
    let s = w.block(p).expect("loaded");
    advance_sapling(&mut w, p, s);
    let s = w.block(p).expect("loaded");
    assert_eq!(w.value(s, PropertyKey::Stage), 1);
    w.drain_events();
    advance_sapling(&mut w, p, s);
    assert_eq!(
      w.drain_events(),
      vec![WorldEvent::SaplingGrows {
        pos: p,
        wood: WoodType::Birch
      }]
    );
  }

  #[test]
  fn spec_4_4_6_bone_meal_on_saplings_succeeds_45_percent() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::Sapling(WoodType::Oak));
    let young = w.block(p).expect("loaded");
    let mut grown = 0;
    for _ in 0..1_000 {
      w.set_block(p, young, SetBlockFlags::RAW).expect("loaded");
      assert!(w.apply_bone_meal(p));
      if w.block(p) != Some(young) {
        grown += 1;
      }
    }
    assert!((380..=520).contains(&grown), "{grown}");
  }

  #[test]
  fn spec_4_4_7_bone_meal_adds_2_to_5_stages() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Farmland);
    let p = ground().offset(Direction::Up);
    let wheat = w.state_of(BlockKind::Crop(CropKind::Wheat));
    let mut seen = [false; 8];
    for _ in 0..200 {
      w.set_block(p, wheat, SetBlockFlags::RAW).expect("loaded");
      assert!(w.apply_bone_meal(p));
      let age = w.value(w.block(p).expect("loaded"), PropertyKey::Age);
      assert!((2..=5).contains(&age), "{age}");
      seen[age as usize] = true;
    }
    assert!(seen[2] && seen[5]);
    let ripe = w.with(wheat, PropertyKey::Age, 7);
    w.set_block(p, ripe, SetBlockFlags::RAW).expect("loaded");
    assert!(!w.apply_bone_meal(p));
  }

  #[test]
  fn r256_nether_wart_ripens_at_age_3_and_bone_meal_stops_there() {
    assert_eq!(max_age(BlockKind::Crop(CropKind::NetherWart)), 3);
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::SoulSand);
    let p = ground().offset(Direction::Up);
    let wart = w.state_of(BlockKind::Crop(CropKind::NetherWart));
    let mut seen = [false; 4];
    for _ in 0..200 {
      w.set_block(p, wart, SetBlockFlags::RAW).expect("loaded");
      assert!(w.apply_bone_meal(p));
      let age = w.value(w.block(p).expect("loaded"), PropertyKey::Age);
      assert!((2..=3).contains(&age), "{age}");
      seen[age as usize] = true;
    }
    assert!(seen[2] && seen[3]);
    let ripe = w.with(wart, PropertyKey::Age, 3);
    w.set_block(p, ripe, SetBlockFlags::RAW).expect("loaded");
    assert!(!w.apply_bone_meal(p), "ripe Nether Wart takes no more");
  }

  #[test]
  fn spec_4_4_7_crop_growth_chance_is_1_over_floor_25_over_speed_plus_1() {
    let mut w = flat_world();
    put_kind(&mut w, ground(), BlockKind::Farmland);
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::Crop(CropKind::Wheat));
    // One dry farmland cell: speed 2, chance 1 / (12 + 1).
    let speed = growth_speed(&w, p, BlockKind::Crop(CropKind::Wheat));
    assert_eq!(speed, 2.0);
    assert_eq!((GROWTH_NUMERATOR / speed).floor() as u32 + 1, 13);
    let wet =
      w.with(w.block(ground()).expect("loaded"), PropertyKey::Moisture, 7);
    w.set_block(ground(), wet, SetBlockFlags::RAW)
      .expect("loaded");
    assert_eq!(growth_speed(&w, p, BlockKind::Crop(CropKind::Wheat)), 4.0);
  }

  #[test]
  fn spec_4_4_7_sugar_cane_grows_to_3_blocks() {
    let mut w = flat_world();
    put_kind(&mut w, ground().add(1, 0, 0), BlockKind::Water);
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::SugarCane);
    for _ in 0..200 {
      for y in 0..4 {
        let q = p.add(0, y, 0);
        if let Some(s) = w.block(q) {
          if w.kind_of(s) == BlockKind::SugarCane {
            column(&mut w, q, s);
          }
        }
      }
    }
    assert_eq!(w.kind_at(p.add(0, 2, 0)), Some(BlockKind::SugarCane));
    assert_eq!(w.kind_at(p.add(0, 3, 0)), Some(BlockKind::Air));
  }

  #[test]
  fn spec_4_4_3_bone_meal_grows_grass_and_flowers_around() {
    let mut w = flat_world();
    assert!(w.apply_bone_meal(ground()));
    let mut plants = 0;
    for dz in -3..=3 {
      for dx in -3..=3 {
        let k = w.kind_at(ground().add(dx, 1, dz));
        if k != Some(BlockKind::Air) {
          plants += 1;
        }
      }
    }
    assert!(plants > 5, "{plants}");
  }

  #[test]
  fn spec_5_13_2_lonely_frosted_ice_melts() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::FrostedIce);
    frosted_ice_tick(&mut w, p);
    assert_eq!(w.kind_at(p), Some(BlockKind::Water));
  }

  #[test]
  fn spec_4_4_6_and_4_4_7_growth_numbers() {
    assert_eq!((GROW_LIGHT, SAPLING_ROLL), (9, 7));
    assert_eq!(SAPLING_BONE_MEAL, 0.45);
    assert_eq!(CROP_SURVIVE_LIGHT, 8);
    assert_eq!((MAX_COLUMN, MAX_COLUMN_AGE), (3, 15));
    assert_eq!((COCOA_ROLL, COCOA_MAX_AGE), (5, 2));
    assert_eq!(BONE_MEAL_STAGES, (2, 5));
    assert_eq!(max_age(BlockKind::Crop(CropKind::Wheat)), 7);
    assert_eq!(max_age(BlockKind::Crop(CropKind::Beetroots)), 3);
  }

  #[test]
  fn spec_4_4_3_spread_and_melt_numbers() {
    assert_eq!((SPREAD_LIGHT, SPREAD_ATTEMPTS), (9, 4));
    assert_eq!((SPREAD_DOWN, SPREAD_UP), (-3, 1));
    assert_eq!((FARMLAND_WATER_RANGE, MAX_MOISTURE), (4, 7));
    assert_eq!((SNOW_MELT_ABOVE, ICE_MELT_BASE), (11, 11));
    assert_eq!(BONE_MEAL_PICKS, 128);
    assert_eq!((BONE_MEAL_FLOWERS, BONE_MEAL_GRASS), (0.10, 0.125));
  }

  #[test]
  fn spec_5_13_2_frosted_ice_repeats_every_20_to_40() {
    assert_eq!(FROSTED_REPEAT, (20, 40));
    assert_eq!((FROSTED_MELT_BELOW, FROSTED_FAST_BELOW), (2, 4));
  }

  #[test]
  fn spec_5_13_2_frosted_ice_first_update_60_to_120() {
    let mut w = flat_world();
    let p = ground().offset(Direction::Up);
    put_kind(&mut w, p, BlockKind::FrostedIce);
    let t = w.scheduled_in(p.chunk());
    assert_eq!(t.len(), 1);
    assert!((60..=120).contains(&t[0].due));
  }

  /// The highest cell of the column that `ground` stands in (L70).
  fn top_cell(w: &World) -> BlockPos {
    BlockPos::new(1, w.dimension.heights.max_y(), 1)
  }

  #[test]
  fn r572_a_cactus_on_the_top_layer_does_not_grow_out_of_the_world() {
    let mut w = flat_world();
    let top = top_cell(&w);
    put_kind(&mut w, top.offset(Direction::Down), BlockKind::Sand);
    put_kind(&mut w, top, BlockKind::Cactus);
    // One tick for each age, and the tick that would grow the column.
    for _ in 0..=MAX_COLUMN_AGE {
      let s = w.block(top).expect("loaded");
      column(&mut w, top, s);
    }
    assert_eq!(w.kind_at(top), Some(BlockKind::Cactus));
  }

  #[test]
  fn r572_bone_meal_on_the_top_layer_grows_nothing_above_it() {
    let mut w = flat_world();
    let top = top_cell(&w);
    for dz in -3..=3 {
      for dx in -3..=3 {
        put_kind(&mut w, top.add(dx, 0, dz), BlockKind::GrassBlock);
      }
    }
    assert!(w.apply_bone_meal(top), "the item is used");
    assert_eq!(w.kind_at(top), Some(BlockKind::GrassBlock));
  }

  #[test]
  fn r572_a_tall_flower_needs_both_cells_inside_the_world() {
    let mut w = flat_world();
    let flower = BlockKind::TallFlower(TallFlower::Sunflower);
    let top = top_cell(&w);
    put_kind(&mut w, top.offset(Direction::Down), BlockKind::GrassBlock);
    place_plant(&mut w, top, flower);
    assert_eq!(w.kind_at(top), Some(BlockKind::Air), "no lone half");
    let p = ground().offset(Direction::Up);
    place_plant(&mut w, p, flower);
    assert_eq!(w.kind_at(p), Some(flower), "it grows where it fits");
  }

  #[test]
  fn r572_a_mushroom_does_not_spread_above_the_top_layer() {
    let mut w = flat_world();
    let top = top_cell(&w);
    // Mycelium below the mushroom and around it at its own height. Only
    // the cells above that ring have ground for a second mushroom.
    put_kind(&mut w, top.offset(Direction::Down), BlockKind::Mycelium);
    for dz in -1..=1 {
      for dx in -1..=1 {
        if dx != 0 || dz != 0 {
          put_kind(&mut w, top.add(dx, 0, dz), BlockKind::Mycelium);
        }
      }
    }
    put_kind(&mut w, top, BlockKind::BrownMushroom);
    for _ in 0..2_000 {
      mushroom(&mut w, top, BlockKind::BrownMushroom);
    }
    assert_eq!(w.kind_at(top), Some(BlockKind::BrownMushroom));
  }

  #[test]
  fn r572_nether_wart_lives_and_ripens_in_the_dark() {
    let mut w = flat_world();
    let wart = BlockKind::Crop(CropKind::NetherWart);
    // A closed cell in the stone, which no light reaches.
    let p = BlockPos::new(1, 10, 1);
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::SoulSand);
    put_kind(&mut w, p, wart);
    assert_eq!(w.raw_light(p), 0, "no light");
    w.drain_events();
    // A stage takes 26 ticks on average.
    for _ in 0..2_000 {
      let s = w.block(p).expect("loaded");
      random_tick(&mut w, p, s, &[]);
    }
    let s = w.block(p).expect("loaded");
    assert_eq!(w.kind_of(s), wart, "it is not popped");
    assert_eq!(w.value(s, PropertyKey::Age), NETHER_WART_MAX_AGE);
    assert!(w.drain_events().is_empty(), "nothing dropped");
  }

  #[test]
  fn r572_wheat_still_dies_in_the_dark() {
    let mut w = flat_world();
    let p = BlockPos::new(1, 10, 1);
    // The cell is dug first: farmland under a solid block turns to dirt.
    put_kind(&mut w, p, BlockKind::Air);
    put_kind(&mut w, p.offset(Direction::Down), BlockKind::Farmland);
    put_kind(&mut w, p, BlockKind::Crop(CropKind::Wheat));
    let s = w.block(p).expect("loaded");
    assert_eq!(w.kind_of(s), BlockKind::Crop(CropKind::Wheat));
    random_tick(&mut w, p, s, &[]);
    assert_eq!(w.kind_at(p), Some(BlockKind::Air), "L1690");
  }
}
