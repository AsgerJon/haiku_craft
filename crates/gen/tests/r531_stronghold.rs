//! The stronghold built into the world, checked by program on a real
//! generated region (R531, design sections 7, 8, 13, 14 and T3, T4, T11,
//! T13, T14, T15).
//!
//! A site of the world is generated through the real `Generator` in a
//! test world: its terrain, then the decoration of every chunk around it.
//! The blocks are read back and checked against the plan. The block light
//! is the engine's own.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::{Mutex, OnceLock};

use haiku_content::{
  Biome, BlockKind, BlockStateId, Content, DyeColor, PropertyKey, RockKind,
  WoodType,
};
use haiku_core::{
  Axis, BlockPos, ChunkPos, DimensionId, Direction, Rng, CHUNK_WIDTH,
};
use haiku_gen::{
  CellBox, Generator, PlanPart, PointKind, StrongholdPlan, StrongholdRole,
  StrongholdSite, ARENA_LAMP_SLOTS,
};
use haiku_world::{SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The cells around the plan's box that are generated and read, so that
/// the trees of the chunks beside the box are there to be kept out.
const MARGIN: i32 = 12;

/// The cells above the plan's box that are read, to see that nothing but
/// the tower stands over the plaza (R627).
const ABOVE: i32 = 50;

/// The least block light on a walkable cell of a safe part (R531).
const LIT: u8 = 8;

/// The seed range searched for a stronghold in a forest.
const FOREST_SEEDS: std::ops::RangeInclusive<i64> = 1..=120;

/// The point near which the sites are looked up (the first ring).
const NEAR: (i32, i32) = (2000, 1500);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The role type, shortened.
type R = StrongholdRole;

/// The blocks and the light of a box of cells, read from a world.
struct Snap {
  /// The cells held.
  area: CellBox,
  /// The state of each cell, x fastest, then z, then y.
  states: Vec<BlockStateId>,
  /// The block light of each cell, in the same order (0 when unread).
  light: Vec<u8>,
}

/// A site generated in a test world.
struct Built {
  /// The world seed.
  seed: i64,
  /// The plan of the site, in the dimension of the world.
  plan: StrongholdPlan,
  /// What was read from the world.
  snap: Snap,
  /// The world itself, for the checks that write to it.
  world: Mutex<World>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Snap {
  /// The index of `p`, which must lie in the snapshot.
  fn index(&self, p: BlockPos) -> usize {
    let [sx, _, sz] = self.area.size();
    let (x, y, z) = (
      p.x - self.area.lo[0],
      p.y - self.area.lo[1],
      p.z - self.area.lo[2],
    );
    assert!(self.area.contains(p), "{p:?} is outside the snapshot");
    ((y * sz + z) * sx + x) as usize
  }

  /// The state at `p`.
  fn get(&self, p: BlockPos) -> BlockStateId {
    self.states[self.index(p)]
  }

  /// The block light at `p`.
  fn light(&self, p: BlockPos) -> u8 {
    self.light[self.index(p)]
  }
}

/// The content.
fn content() -> &'static Content {
  Content::get()
}

/// The kind of the block at `p`.
fn kind(snap: &Snap, p: BlockPos) -> BlockKind {
  content().blocks.kind_of(snap.get(p))
}

/// The value of property `key` at `p`.
fn value(snap: &Snap, p: BlockPos, key: PropertyKey) -> Option<u8> {
  content().blocks.value(snap.get(p), key)
}

/// The chunks that cover the columns of `b`, as `(x range, z range)`.
fn chunk_span(b: &CellBox) -> (Vec<i32>, Vec<i32>) {
  let cover = |lo: i32, hi: i32| {
    (lo.div_euclid(CHUNK_WIDTH)..=hi.div_euclid(CHUNK_WIDTH)).collect()
  };
  (cover(b.lo[0], b.hi[0]), cover(b.lo[2], b.hi[2]))
}

/// Generates the world around `plan` in `dimension`: the terrain of the
/// chunks that cover the plan's box with `MARGIN` and one ring more, then
/// the decoration of the chunks inside, in forward or reverse order. The
/// chunks are finished and their light is settled.
fn generate(
  gen: &Generator,
  dimension: DimensionId,
  plan: &StrongholdPlan,
  reverse: bool,
) -> (World, CellBox) {
  let c = content();
  let seed = plan.site().seed;
  let wide = plan.bounds().expand(MARGIN);
  let (xs, zs) = chunk_span(&wide);
  let mut world =
    World::new_in(dimension.dimension_type(), seed, Rng::new(0), c);
  let (x_last, z_last) = (xs[xs.len() - 1] + 1, zs[zs.len() - 1] + 1);
  for cx in xs[0] - 1..=x_last {
    for cz in zs[0] - 1..=z_last {
      world.insert_chunk(gen.generate_terrain(ChunkPos::new(cx, cz)));
    }
  }
  let mut order: Vec<ChunkPos> = Vec::new();
  for &cx in &xs {
    for &cz in &zs {
      order.push(ChunkPos::new(cx, cz));
    }
  }
  if reverse {
    order.reverse();
  }
  for &pos in &order {
    let mut region = world.take_region(pos).expect("the region is loaded");
    gen.decorate(&mut region);
    world.put_region(region);
  }
  for &pos in &order {
    world.finish_chunk(pos);
  }
  world.process_light(usize::MAX);
  (world, wide)
}

/// Reads the blocks and the light of `area` from `world`.
fn read(world: &World, area: CellBox) -> Snap {
  let mut states = Vec::new();
  let mut light = Vec::new();
  for p in area.cells() {
    states.push(world.block(p).expect("the chunk is loaded"));
    light.push(world.block_light(p).unwrap_or(0));
  }
  Snap {
    area,
    states,
    light,
  }
}

/// The stronghold of `seed` that lies nearest to `NEAR`.
fn site_of(seed: i64) -> (Generator, StrongholdSite) {
  let gen = Generator::new(seed, content());
  let site = gen.stronghold_site_nearest(NEAR.0, NEAR.1);
  (gen, site)
}

/// The seed whose nearest stronghold stands in the most forest: the share
/// of forest, taiga and jungle biomes at 169 samples around the plaza
/// decides, and the first seed with at least 70 percent wins.
fn forest_seed() -> i64 {
  let wooded = |b: Biome| {
    matches!(
      b,
      Biome::Forest
        | Biome::BirchForest
        | Biome::OldGrowthBirchForest
        | Biome::DarkForest
        | Biome::Taiga
        | Biome::OldGrowthPineTaiga
        | Biome::OldGrowthSpruceTaiga
        | Biome::Jungle
    )
  };
  let mut best = (0, 1);
  for seed in FOREST_SEEDS {
    let (gen, site) = site_of(seed);
    if site.on_piers {
      continue;
    }
    let (ax, az) = site.axis;
    let mut hits = 0;
    for i in -6..=6 {
      for j in -6..=6 {
        hits += i32::from(wooded(gen.biome_at(ax + i * 8, 0, az + j * 8)));
      }
    }
    if hits >= 118 {
      return seed;
    }
    if hits > best.0 {
      best = (hits, seed);
    }
  }
  best.1
}

/// The fixture: the forest stronghold generated in forward order.
fn built() -> &'static Built {
  static BUILT: OnceLock<Built> = OnceLock::new();
  BUILT.get_or_init(|| build_overworld(forest_seed(), false))
}

/// Generates the stronghold of `seed` in the Overworld.
fn build_overworld(seed: i64, reverse: bool) -> Built {
  let (gen, site) = site_of(seed);
  let plan = StrongholdPlan::clone(&gen.stronghold_plan(&site));
  let (world, wide) = generate(&gen, DimensionId::Overworld, &plan, reverse);
  let top = (plan.bounds().hi[1] + ABOVE).min(319);
  let area = CellBox::new(
    [wide.lo[0], plan.bounds().lo[1], wide.lo[2]],
    [wide.hi[0], top, wide.hi[2]],
  );
  Built {
    seed,
    snap: read(&world, area),
    plan,
    world: Mutex::new(world),
  }
}

/// The sanctuary fixture: the Nether around the sanctuary of the same
/// site.
fn built_nether() -> &'static Built {
  static BUILT: OnceLock<Built> = OnceLock::new();
  BUILT.get_or_init(|| build_nether(built().seed, false))
}

/// Generates the Nether around the sanctuary of the stronghold of `seed`.
fn build_nether(seed: i64, reverse: bool) -> Built {
  let (_, site) = site_of(seed);
  let dim = DimensionId::Nether;
  let gen = Generator::for_dimension(dim, seed, content());
  let plan = StrongholdPlan::clone(&gen.sanctuary_plan(&site));
  let (world, wide) = generate(&gen, dim, &plan, reverse);
  let area = CellBox::new(
    [wide.lo[0], 120, wide.lo[2]],
    [wide.hi[0], plan.bounds().hi[1] + 4, wide.hi[2]],
  );
  Built {
    seed,
    snap: read(&world, area),
    plan,
    world: Mutex::new(world),
  }
}

/// The cell of local `(u, y, v)` of `plan`.
fn at(plan: &StrongholdPlan, u: i32, y: i32, v: i32) -> BlockPos {
  let (ax, az) = plan.site().axis;
  BlockPos::new(ax + u, y, az + v)
}

/// Whether the plan claims the cell `p`: the underground box and the
/// plaza's columns from the paving up, whatever their role, and any cell
/// that has a role other than air (R531).
fn claimed(plan: &StrongholdPlan, p: BlockPos, role: R) -> bool {
  if plan.is_sanctuary() || role != R::Air {
    return true;
  }
  let site = plan.site();
  let (ax, az) = site.axis;
  let plaza = (p.x - ax).abs() <= 26 && (p.z - az).abs() <= 26;
  site.underground_box().contains(p) || (plaza && p.y >= site.g - 1)
}

/// The block of a tone of an arena theme (R541, `arena_theme.rs`).
fn dress_kind(theme: u8, tone: u8) -> BlockKind {
  use RockKind as Rk;
  let tone = usize::from(tone);
  let rock = |row: [Rk; 3]| BlockKind::Rock(row[tone]);
  match theme {
    1 => rock([
      Rk::Cobblestone,
      Rk::MossyCobblestone,
      Rk::PolishedBlackstone,
    ]),
    2 => rock([Rk::CobbledDeepslate, Rk::Tuff, Rk::DripstoneBlock]),
    3 => BlockKind::Planks(if tone == 0 {
      WoodType::Spruce
    } else {
      WoodType::DarkOak
    }),
    4 => rock([Rk::PrismarineBricks, Rk::Prismarine, Rk::DarkPrismarine]),
    5 => rock([
      Rk::NetherBricks,
      Rk::RedNetherBricks,
      Rk::PolishedBlackstoneBricks,
    ]),
    other => panic!("no theme {other}"),
  }
}

/// The kinds a cell of `role` may be written as.
fn kinds_of(role: R) -> Vec<BlockKind> {
  use BlockKind as K;
  match role {
    R::Air | R::Gate { .. } | R::EndOpening => vec![K::Air],
    R::Warded { .. } => vec![
      K::WardedStoneBricks,
      K::WardedMossyStoneBricks,
      K::WardedCrackedStoneBricks,
      K::WardedDeepslateBricks,
      K::WardedCrackedDeepslateBricks,
    ],
    R::Brick => vec![
      K::Rock(RockKind::StoneBricks),
      K::Rock(RockKind::MossyStoneBricks),
      K::Rock(RockKind::CrackedStoneBricks),
    ],
    R::Bedrock | R::Fill => vec![K::Bedrock],
    R::Grate => vec![K::WardedGrate],
    R::Ward { .. } => vec![K::Ward],
    R::Stair { .. } => {
      vec![K::WardedStoneBrickStairs, K::WardedDeepslateBrickStairs]
    }
    R::Paving => vec![K::Rock(RockKind::PolishedAndesite)],
    R::Accent => vec![K::Rock(RockKind::ChiseledCinnabar)],
    R::Fire | R::Brazier { .. } => vec![K::Brazier],
    R::BedHead { .. } | R::BedFoot { .. } => vec![K::Bed(DyeColor::Red)],
    R::ProvisionChest { .. } => vec![K::ProvisionChest],
    R::Vault { .. } => vec![K::Vault],
    R::Lore { .. } => vec![K::WoodWallSign(WoodType::DarkOak)],
    R::PortalFrame => vec![K::WardedObsidian],
    R::Portal { .. } => vec![K::NetherPortal],
    R::ShrineWall | R::Pier => vec![K::WardedDeepslateBricks],
    R::Anchor => vec![K::RespawnAnchor],
    R::Spawner => vec![K::Spawner],
    R::EndFrame => vec![K::EndPortalFrame],
    R::Lava => vec![K::Lava],
    R::Lamp | R::ArenaLamp => vec![K::WardedLamp],
    R::Relief { .. } => vec![
      K::WardedStoneBricks,
      K::WardedMossyStoneBricks,
      K::WardedCrackedStoneBricks,
      K::WardedDeepslateBricks,
      K::WardedCrackedDeepslateBricks,
    ],
    R::Dress { theme, tone } => vec![dress_kind(theme, tone)],
    R::Water => vec![K::Water],
    R::BrazierUnlit { .. } => vec![K::Brazier],
    R::Trim { .. } => vec![K::RockStairs(RockKind::StoneBricks)],
    R::Ember => vec![K::Shroomlight],
  }
}

/// The horizontal facing value of `d`.
fn facing_value(d: Direction) -> u8 {
  Direction::HORIZONTAL
    .iter()
    .position(|&h| h == d)
    .expect("a horizontal direction") as u8
}

/// What is wrong with the block at `p` for `role`, if anything.
fn mismatch(snap: &Snap, p: BlockPos, role: R) -> Option<String> {
  let k = kind(snap, p);
  if !kinds_of(role).contains(&k) {
    return Some(format!("{role:?} is {k:?}"));
  }
  let v = |key| value(snap, p, key);
  let wrong = match role {
    R::Stair { facing } => {
      let rising = facing_value(facing.opposite());
      v(PropertyKey::HorizontalFacing) != Some(rising)
    }
    R::Fire | R::Brazier { .. } => v(PropertyKey::Lit) != Some(1),
    R::BrazierUnlit { .. } => v(PropertyKey::Lit) != Some(0),
    R::BedHead { facing } => {
      v(PropertyKey::BedPart) != Some(1)
        || v(PropertyKey::HorizontalFacing) != Some(facing_value(facing))
    }
    R::BedFoot { facing } => {
      v(PropertyKey::BedPart) != Some(0)
        || v(PropertyKey::HorizontalFacing) != Some(facing_value(facing))
    }
    R::Lore { .. } => {
      let north = facing_value(Direction::North);
      v(PropertyKey::HorizontalFacing) != Some(north)
    }
    R::Portal { axis } => {
      v(PropertyKey::HorizontalAxis) != Some(u8::from(axis == Axis::Z))
    }
    R::Anchor => v(PropertyKey::Charges) != Some(4),
    R::EndFrame => v(PropertyKey::Eye) != Some(0),
    R::Lava => v(PropertyKey::Level) != Some(0),
    R::Lamp => v(PropertyKey::Lit) != Some(1),
    R::ArenaLamp => v(PropertyKey::Lit) != Some(0),
    R::Trim { facing, hanging } => {
      v(PropertyKey::HorizontalFacing) != Some(facing_value(facing))
        || v(PropertyKey::Half) != Some(u8::from(hanging))
    }
    _ => false,
  };
  wrong.then(|| format!("{role:?} has the wrong state at {k:?}"))
}

/// Whether a body passes the block at `p`: air only (a gate is air, a
/// ward and every other block are not).
fn passable(snap: &Snap, p: BlockPos) -> bool {
  snap.area.contains(p) && snap.get(p) == BlockStateId::AIR
}

/// Whether a stair block stands at `p`.
fn is_stair(snap: &Snap, p: BlockPos) -> bool {
  matches!(
    kind(snap, p),
    BlockKind::WardedStoneBrickStairs | BlockKind::WardedDeepslateBrickStairs
  )
}

/// Whether the block at `p` is a floor for the feet above it.
fn is_floor(snap: &Snap, p: BlockPos) -> bool {
  !matches!(
    kind(snap, p),
    BlockKind::Air
      | BlockKind::Water
      | BlockKind::Lava
      | BlockKind::Bed(_)
      | BlockKind::ProvisionChest
      | BlockKind::Vault
      | BlockKind::WoodWallSign(_)
      | BlockKind::Brazier
      | BlockKind::RespawnAnchor
      | BlockKind::Spawner
      | BlockKind::NetherPortal
      | BlockKind::EndPortalFrame
  )
}

/// Whether feet at `p` stand on a floor with room for a body.
fn standable(snap: &Snap, p: BlockPos) -> bool {
  passable(snap, p)
    && passable(snap, p.add(0, 1, 0))
    && snap.area.contains(p.add(0, -1, 0))
    && is_floor(snap, p.add(0, -1, 0))
}

/// The cells a walker with feet at `p` can step to: level moves, and one
/// cell up or down where a stair is part of the step.
fn steps(snap: &Snap, p: BlockPos) -> Vec<BlockPos> {
  let mut out = Vec::new();
  for (dx, dz) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
    let q = p.add(dx, 0, dz);
    if standable(snap, q) {
      out.push(q);
    }
    let down = q.add(0, -1, 0);
    if passable(snap, q.add(0, 1, 0))
      && standable(snap, down)
      && (is_stair(snap, p.add(0, -1, 0))
        || is_stair(snap, down.add(0, -1, 0)))
    {
      out.push(down);
    }
    let above = q.add(0, 1, 0);
    if passable(snap, p.add(0, 2, 0))
      && standable(snap, above)
      && (is_stair(snap, p.add(0, -1, 0))
        || is_stair(snap, above.add(0, -1, 0)))
    {
      out.push(above);
    }
  }
  out
}

/// Every cell reachable on foot from `start`, with the cell each was
/// reached from.
fn reach(snap: &Snap, start: BlockPos) -> HashMap<BlockPos, BlockPos> {
  assert!(standable(snap, start), "{start:?} is not standable");
  let mut from = HashMap::new();
  from.insert(start, start);
  let mut queue = VecDeque::from([start]);
  while let Some(p) = queue.pop_front() {
    for q in steps(snap, p) {
      if let std::collections::hash_map::Entry::Vacant(e) = from.entry(q) {
        e.insert(p);
        queue.push_back(q);
      }
    }
  }
  from
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

// ---- The cells equal the plan --------------------------------------------

#[test]
fn r531_every_cell_of_the_box_is_the_block_of_its_role() {
  let b = built();
  let mut bad: Vec<String> = Vec::new();
  let mut checked = 0;
  for p in b.plan.bounds().cells() {
    let role = b.plan.role_at(p).expect("inside the box");
    if !claimed(&b.plan, p, role) {
      continue;
    }
    checked += 1;
    if let Some(why) = mismatch(&b.snap, p, role) {
      bad.push(format!("{p:?}: {why}"));
    }
  }
  assert!(checked > 100_000, "only {checked} cells were checked");
  assert!(
    bad.is_empty(),
    "{} wrong cells, first: {:?}",
    bad.len(),
    &bad[..bad.len().min(8)]
  );
}

#[test]
fn r531_the_masonry_darkens_with_depth_in_the_written_blocks() {
  let b = built();
  let mut shares: HashMap<u8, (u32, u32)> = HashMap::new();
  for p in b.plan.bounds().cells() {
    if let Some(R::Warded { dark }) = b.plan.role_at(p) {
      let e = shares.entry(dark).or_insert((0, 0));
      e.0 += 1;
      e.1 += u32::from(matches!(
        kind(&b.snap, p),
        BlockKind::WardedDeepslateBricks
          | BlockKind::WardedCrackedDeepslateBricks
      ));
    }
  }
  let mut last = 0.0;
  let mut keys: Vec<u8> = shares.keys().copied().collect();
  keys.sort_unstable();
  assert!(keys.len() >= 6, "the shares are {keys:?}");
  for dark in keys {
    let (all, deep) = shares[&dark];
    let seen = f64::from(deep) * 100.0 / f64::from(all);
    assert!(
      (seen - f64::from(dark)).abs() <= 4.0,
      "dark share {dark}: {seen} percent of {all} cells are deepslate"
    );
    assert!(seen >= last - 4.0, "the share falls with depth");
    last = seen;
  }
}

#[test]
fn r531_the_plaza_is_clear_above_the_plan_and_forests_stand_beside_it() {
  let b = built();
  let site = *b.plan.site();
  let (ax, az) = site.axis;
  let top = b.snap.area.hi[1];
  // R627: over the plan's box the tower goes on, cell by cell as the plan
  // has it, and everything else over the plaza is air.
  let mut stray = Vec::new();
  let mut tower = 0;
  for x in ax - 26..=ax + 26 {
    for z in az - 26..=az + 26 {
      for y in site.g + 25..=top {
        let p = BlockPos::new(x, y, z);
        let role = b.plan.role_at(p).unwrap_or(R::Air);
        tower += u32::from(role != R::Air);
        if let Some(why) = mismatch(&b.snap, p, role) {
          stray.push((p, why));
        }
      }
    }
  }
  assert!(tower > 5_000, "only {tower} blocks of the tower");
  assert!(
    stray.is_empty(),
    "{} cells above the plaza: {:?}",
    stray.len(),
    &stray[..stray.len().min(6)]
  );
  // The test is not empty: trees grow in the cells around the plaza.
  let mut wood = 0;
  for p in b.snap.area.cells() {
    let outside = (p.x - ax).abs() > 26 || (p.z - az).abs() > 26;
    if outside && p.y >= site.g {
      wood += u32::from(matches!(
        kind(&b.snap, p),
        BlockKind::Log(_) | BlockKind::Leaves(_)
      ));
    }
  }
  assert!(wood > 40, "only {wood} wood blocks stand around the plaza");
}

// ---- The seal ------------------------------------------------------------

#[test]
fn r531_nothing_outside_reaches_the_inside_but_through_the_tower() {
  let b = built();
  let site = *b.plan.site();
  let (ax, az) = site.axis;
  let mass = site.underground_box();
  let free = |p: BlockPos| {
    b.snap.area.contains(p)
      && matches!(
        kind(&b.snap, p),
        BlockKind::Air | BlockKind::Water | BlockKind::Lava
      )
  };
  let tower = |p: BlockPos| {
    (p.x - ax).abs() <= 10 && (p.z - az).abs() <= 10 && p.y >= site.g - 1
  };
  let mut seen: HashSet<BlockPos> = HashSet::new();
  let mut queue: VecDeque<BlockPos> = VecDeque::new();
  for p in b.snap.area.cells() {
    if !mass.contains(p) && free(p) && !tower(p) && seen.insert(p) {
      queue.push_back(p);
    }
  }
  let mut inside = 0;
  while let Some(p) = queue.pop_front() {
    for d in Direction::ALL {
      let q = p.offset(d);
      if !free(q) || tower(q) || seen.contains(&q) {
        continue;
      }
      if mass.contains(q) {
        inside += 1;
        continue;
      }
      seen.insert(q);
      queue.push_back(q);
    }
  }
  assert_eq!(inside, 0, "{inside} open cells touch the inside");
  assert!(seen.len() > 100_000, "the flood covered only {}", seen.len());
}

// ---- The way down --------------------------------------------------------

#[test]
fn r531_a_walk_leads_from_the_door_to_the_camp_on_real_blocks() {
  let b = built();
  let plan = &b.plan;
  let d = plan.site().deep_floor();
  let start = plan.door().add(0, 0, 2);
  let from = reach(&b.snap, start);
  let camp = at(plan, -1, d + 3, 14);
  assert!(from.contains_key(&camp), "the camp is not reached");
  // The feet never rise along the route, but at the stairs.
  let mut path = vec![camp];
  while from[path.last().expect("a path")] != *path.last().expect("a path")
  {
    let last = *path.last().expect("a path");
    path.push(from[&last]);
  }
  path.reverse();
  let mut deepest = start.y;
  for w in path.windows(2) {
    assert!(w[1].y <= w[0].y + 1, "a jump from {:?} to {:?}", w[0], w[1]);
    deepest = deepest.min(w[1].y);
  }
  assert_eq!(deepest, d + 3, "the walk ends on the camp's terrace");
  // The Ward blocks stand closed, so the Well stair is a way down for
  // nobody at generation, and each of the five staging halls is on it.
  for number in 1..=5_u8 {
    let hall = plan
      .boxes_of(PlanPart::Staging)
      .find(|h| h.level == number)
      .expect("a staging hall");
    let inside = [(0, 0), (3, 3), (-4, 5)].map(|(du, dv)| {
      at(plan, du, hall.feet, 19 + dv)
    });
    assert!(
      inside.iter().any(|p| from.contains_key(p)),
      "hall {number} is not on the route"
    );
  }
}

/// The height of the collision of the block at `p` over the point
/// `(fx, fz)` of its cell, in cells of the block, or 0 where no box
/// covers the point.
fn top_at(snap: &Snap, p: BlockPos, fx: f64, fz: f64) -> f64 {
  let info = content().blocks.info(snap.get(p));
  content()
    .blocks
    .shape(info.collision)
    .iter()
    .filter(|b| {
      b.min.x <= fx && fx <= b.max.x && b.min.z <= fz && fz <= b.max.z
    })
    .map(|b| b.max.y)
    .fold(0.0, f64::max)
}

#[test]
fn r531_the_stairs_go_down_with_the_walker_in_the_blocks() {
  // A walker goes down toward the plan's `facing`: the low half of the
  // stair block lies on that side and the high half behind him.
  let b = built();
  let mut checked = 0;
  for p in b.plan.bounds().cells() {
    let Some(R::Stair { facing }) = b.plan.role_at(p) else {
      continue;
    };
    let (dx, _, dz) = facing.offset();
    let (dx, dz) = (f64::from(dx), f64::from(dz));
    let ahead = top_at(&b.snap, p, 0.5 + 0.25 * dx, 0.5 + 0.25 * dz);
    let behind = top_at(&b.snap, p, 0.5 - 0.25 * dx, 0.5 - 0.25 * dz);
    assert_eq!((ahead, behind), (0.5, 1.0), "the stair at {p:?}");
    checked += 1;
  }
  assert!(checked > 500, "only {checked} stairs");
}

// ---- Light ---------------------------------------------------------------

/// Whether the plan makes `p` a cell where a walker of a safe part may
/// stand, and the cell is not inside the Well or the closed shrine.
fn walkable_safe(plan: &StrongholdPlan, p: BlockPos) -> bool {
  let free = |q: BlockPos| {
    matches!(plan.role_at(q), Some(R::Air) | Some(R::Ward { .. }))
  };
  if !free(p) || !free(p.add(0, 1, 0)) {
    return false;
  }
  let floor = plan.role_at(p.add(0, -1, 0));
  if !floor.is_some_and(|r| r.is_floor() && r != R::ShrineWall) {
    return false;
  }
  let safe = [
    PlanPart::WellStair,
    PlanPart::Staging,
    PlanPart::CornerStair,
    PlanPart::Reward,
    PlanPart::DeepHall,
    PlanPart::Camp,
    PlanPart::Dais,
    PlanPart::Tunnel,
    PlanPart::FinalFlight,
    PlanPart::Door,
    PlanPart::Ward,
    PlanPart::Sanctuary,
    PlanPart::SanctuaryStaging,
  ];
  let inside_of = |part: PlanPart| {
    plan.boxes_of(part).any(|b| b.area.contains(p))
  };
  let gatehouse_door = plan
    .boxes_of(PlanPart::Door)
    .any(|b| b.level == 0 && b.slot == 0 && b.area.contains(p));
  safe.iter().any(|&part| inside_of(part))
    && !inside_of(PlanPart::Well)
    && !inside_of(PlanPart::Shrine)
    && !gatehouse_door
}

/// Whether `p` is a standing cell inside an arena room.
fn walkable_arena(plan: &StrongholdPlan, p: BlockPos) -> bool {
  let free = |q: BlockPos| {
    matches!(plan.role_at(q), Some(R::Air) | Some(R::Gate { .. }))
  };
  free(p)
    && free(p.add(0, 1, 0))
    && plan.role_at(p.add(0, -1, 0)).is_some_and(R::is_floor)
    && [PlanPart::FirstRank, PlanPart::SecondRank, PlanPart::Champion]
      .iter()
      .any(|&part| plan.boxes_of(part).any(|b| b.area.contains(p)))
}

#[test]
fn r531_every_walkable_cell_of_the_safe_parts_has_block_light_8() {
  let b = built();
  let mut checked = 0;
  let mut dark = Vec::new();
  for p in b.plan.bounds().cells() {
    if walkable_safe(&b.plan, p) {
      checked += 1;
      if b.snap.light(p) < LIT {
        dark.push((p, b.snap.light(p)));
      }
    }
  }
  assert!(checked > 5_000, "only {checked} walkable cells");
  assert!(
    dark.is_empty(),
    "{} dark cells, first {:?}",
    dark.len(),
    &dark[..dark.len().min(6)]
  );
}

/// The block light that lamps at `sources` give through the blocks of
/// `snap`: a step costs the greater of 1 and the opacity of the cell
/// entered, and a source gives 15.
fn spread_blocks(
  snap: &Snap,
  sources: &[BlockPos],
) -> HashMap<BlockPos, u8> {
  let mut light: HashMap<BlockPos, u8> = HashMap::new();
  let mut queue: VecDeque<BlockPos> = VecDeque::new();
  for &s in sources {
    light.insert(s, 15);
    queue.push_back(s);
  }
  while let Some(p) = queue.pop_front() {
    let l = light[&p];
    for d in Direction::ALL {
      let q = p.offset(d);
      if !snap.area.contains(q) {
        continue;
      }
      let info = content().blocks.info(snap.get(q));
      let cost = info.opacity.max(1);
      if l <= cost || light.get(&q).copied().unwrap_or(0) >= l - cost {
        continue;
      }
      light.insert(q, l - cost);
      queue.push_back(q);
    }
  }
  light
}

#[test]
fn r531_the_arenas_hold_the_same_lamps_unlit_and_light_up_when_won() {
  let b = built();
  let plan = &b.plan;
  let levels = u32::from(plan.site().levels);
  let points: Vec<_> = plan.points_of(PointKind::ArenaLamp).collect();
  assert!(points.len() as u32 >= 3 * levels * 4, "{} lamps", points.len());
  for q in &points {
    assert_eq!(kind(&b.snap, q.pos), BlockKind::WardedLamp);
    assert_eq!(value(&b.snap, q.pos, PropertyKey::Lit), Some(0), "unlit");
    assert!(q.slot / ARENA_LAMP_SLOTS < 3, "arena of lamp {q:?}");
    assert_eq!(plan.role_at(q.pos), Some(R::ArenaLamp));
  }
  for level in 1..=5_u8 {
    for arena in 0..3_u8 {
      let n = points
        .iter()
        .filter(|q| q.level == level && q.slot / ARENA_LAMP_SLOTS == arena)
        .count();
      let built_level = level >= plan.site().first_number();
      assert_eq!(n > 0, built_level, "level {level} arena {arena}: {n}");
    }
  }
  // Lit, the lamps of an arena light every standing cell of it to 8.
  let sources: Vec<BlockPos> = points.iter().map(|q| q.pos).collect();
  let lit = spread_blocks(&b.snap, &sources);
  let mut checked = 0;
  for p in plan.bounds().cells() {
    if walkable_arena(plan, p) {
      checked += 1;
      let l = lit.get(&p).copied().unwrap_or(0);
      assert!(l >= LIT, "arena cell {p:?} has {l} with its lamps lit");
    }
  }
  assert!(checked > 2_000, "only {checked} arena cells");
}

// ---- Determinism ---------------------------------------------------------

#[test]
fn r531_t13_the_same_seed_in_the_other_order_gives_the_same_blocks() {
  let first = built();
  let second = build_overworld(first.seed, true);
  assert_eq!(first.snap.area, second.snap.area);
  // The stronghold's own cells (and the plaza's columns above the plan)
  // are the same. The natural ground around it is not: an ore blob that
  // crosses a chunk border lies where the chunk decorated first puts it,
  // which is the older behaviour of the generator and not this unit's.
  let (ax, az) = first.plan.site().axis;
  let plaza = |p: BlockPos| (p.x - ax).abs() <= 26 && (p.z - az).abs() <= 26;
  let wrong: Vec<String> = first
    .snap
    .area
    .cells()
    .filter(|&p| {
      let role = first.plan.role_at(p);
      let own = role.is_some_and(|r| claimed(&first.plan, p, r))
        || (plaza(p) && p.y >= first.plan.site().g);
      own && first.snap.get(p) != second.snap.get(p)
    })
    .take(6)
    .map(|p| {
      format!(
        "{p:?} {:?}: {:?} then {:?}",
        first.plan.role_at(p),
        kind(&first.snap, p),
        kind(&second.snap, p)
      )
    })
    .collect();
  assert!(wrong.is_empty(), "the blocks differ, first at {wrong:?}");
}

#[test]
fn r531_t13_the_sanctuary_is_the_same_in_the_other_order_too() {
  let first = built_nether();
  let second = build_nether(first.seed, true);
  let wrong: Vec<BlockPos> = first
    .plan
    .bounds()
    .cells()
    .filter(|&p| first.snap.get(p) != second.snap.get(p))
    .take(6)
    .collect();
  assert!(wrong.is_empty(), "the blocks differ, first at {wrong:?}");
}

// ---- Portals -------------------------------------------------------------

/// Writes stone beside the portal at `arrival`, which updates the cells
/// around it, and checks that every portal cell of `plan` still stands.
fn portal_survives(b: &Built, level: u8, arrival: PointKind) {
  let cells: Vec<BlockPos> = b
    .plan
    .points_of(PointKind::PortalCell)
    .filter(|q| q.level == level)
    .map(|q| q.pos)
    .collect();
  assert_eq!(cells.len(), 9, "a portal of 3 by 3 cells");
  let frames = b
    .plan
    .points_of(PointKind::PortalFrame)
    .filter(|q| q.level == level)
    .count();
  assert_eq!(frames, 12, "a frame of 12 cells, with no corners");
  for p in &cells {
    assert_eq!(kind(&b.snap, *p), BlockKind::NetherPortal, "{p:?}");
  }
  let mut world = b.world.lock().expect("the world is not poisoned");
  let rock = BlockKind::Rock(RockKind::Stone);
  let stone = content().blocks.default_state(rock);
  let arrival = b.plan.points_of(arrival).next().expect("an arrival").pos;
  // Stone on both faces of the portal updates every cell around it.
  let mut placed: Vec<(BlockPos, BlockStateId)> = Vec::new();
  for p in &cells {
    let Some(R::Portal { axis }) = b.plan.role_at(*p) else {
      panic!("{p:?} is no portal cell in the plan");
    };
    let faces = match axis {
      Axis::X => [Direction::North, Direction::South],
      _ => [Direction::West, Direction::East],
    };
    for d in faces {
      let n = p.offset(d);
      if world.block(n) == Some(BlockStateId::AIR) {
        let old = world
          .set_block(n, stone, SetBlockFlags::DEFAULT)
          .expect("the chunk is loaded");
        placed.push((n, old));
      }
    }
  }
  assert!(placed.iter().any(|(n, _)| *n == arrival), "the arrival cell");
  world.process_light(usize::MAX);
  for p in &cells {
    let k = world.block(*p).map(|s| content().blocks.kind_of(s));
    assert_eq!(k, Some(BlockKind::NetherPortal), "{p:?} went out");
  }
  for (n, old) in placed {
    world
      .set_block(n, old, SetBlockFlags::DEFAULT)
      .expect("the chunk is loaded");
  }
}

#[test]
fn r531_the_deep_portal_is_lit_framed_in_warded_obsidian_and_stays() {
  let b = built();
  for q in b.plan.points_of(PointKind::PortalFrame) {
    assert_eq!(kind(&b.snap, q.pos), BlockKind::WardedObsidian);
  }
  portal_survives(b, 0, PointKind::DeepArrival);
}

// ---- The liquids of the arenas (R541) -----------------------------------

#[test]
fn r541_the_liquids_of_the_arenas_stay_in_their_basins_under_the_fluid_rules(
) {
  // The world's own flow rules run on the written blocks: every source of
  // water and lava is taken out and put back, so that the world schedules
  // its flow, and the world ticks for 600 ticks (lava waits 30). Then no
  // liquid lies where the plan has none, and none is gone. A sentinel
  // proves that the rules are at work: with one kerb cell broken, the
  // water does flow out through the gap.
  let b = built();
  let plan = &b.plan;
  let site = *plan.site();
  let liquid =
    |k: BlockKind| matches!(k, BlockKind::Water | BlockKind::Lava);
  let planned = |p: BlockPos| {
    matches!(plan.role_at(p), Some(R::Water | R::Lava))
  };
  let sources: Vec<(BlockPos, BlockStateId)> = plan
    .bounds()
    .cells()
    .filter(|&p| planned(p))
    .map(|p| (p, b.snap.get(p)))
    .collect();
  assert!(sources.len() > 100, "{} sources", sources.len());
  let (xs, zs) = chunk_span(&b.snap.area);
  let chunks: Vec<ChunkPos> = xs
    .iter()
    .flat_map(|&x| zs.iter().map(move |&z| ChunkPos::new(x, z)))
    .collect();
  let mut world = b.world.lock().expect("the world is not poisoned");
  let air = BlockStateId::AIR;
  let flags = SetBlockFlags::DEFAULT;
  for (p, _) in &sources {
    world.set_block(*p, air, flags).expect("the chunk is loaded");
  }
  for (p, s) in &sources {
    world.set_block(*p, *s, flags).expect("the chunk is loaded");
  }
  for _ in 0..600 {
    world.tick_clock();
    world.tick_blocks(&chunks, &[]);
  }
  let in_world = |w: &World, p: BlockPos| {
    w.block(p).is_some_and(|s| liquid(content().blocks.kind_of(s)))
  };
  let mass = site.underground_box();
  let wrong: Vec<BlockPos> = mass
    .cells()
    .filter(|&p| planned(p) != in_world(&world, p))
    .take(8)
    .collect();
  assert!(wrong.is_empty(), "liquid moved at {wrong:?}");
  // The sentinel: break a kerb beside water, and the water flows.
  let (water, kerb) = sources
    .iter()
    .filter(|(p, _)| plan.role_at(*p) == Some(R::Water))
    .find_map(|(p, _)| {
      Direction::HORIZONTAL
        .iter()
        .map(|&d| p.offset(d))
        .find(|q| matches!(plan.role_at(*q), Some(R::Dress { .. })))
        .map(|q| (*p, q))
    })
    .expect("a kerb stands beside the water");
  let old = world.set_block(kerb, air, flags).expect("loaded");
  for _ in 0..200 {
    world.tick_clock();
    world.tick_blocks(&chunks, &[]);
  }
  let flowed = in_world(&world, kerb);
  world.set_block(kerb, old, flags).expect("loaded");
  let mut put_back = 0;
  for p in mass.cells() {
    if in_world(&world, p) && !planned(p) {
      world.set_block(p, air, flags).expect("loaded");
      put_back += 1;
    }
  }
  assert!(
    flowed && put_back > 0,
    "the sentinel did not flow from {water:?} through {kerb:?}"
  );
}

// ---- The sanctuary -------------------------------------------------------

#[test]
fn r531_the_sanctuary_stands_on_the_roof_at_the_axis_over_eight() {
  let b = built_nether();
  let site = *b.plan.site();
  let (sx, sz) = site.sanctuary_axis();
  assert_eq!(
    (sx, sz),
    (site.axis.0.div_euclid(8), site.axis.1.div_euclid(8))
  );
  assert!(b.plan.is_sanctuary());
  // The roof of the Nether lies under the plinth.
  for (du, dv) in [(0, 0), (-16, -16), (16, 16), (0, 14)] {
    let roof = BlockPos::new(sx + du, 127, sz + dv);
    assert_eq!(kind(&b.snap, roof), BlockKind::Bedrock);
    let floor = BlockPos::new(sx + du, 128, sz + dv);
    assert_eq!(
      b.plan.role_at(floor).map(R::is_floor),
      Some(true),
      "the plinth at {floor:?}"
    );
  }
  let mut bad: Vec<String> = Vec::new();
  for p in b.plan.bounds().cells() {
    let role = b.plan.role_at(p).expect("inside the box");
    if let Some(why) = mismatch(&b.snap, p, role) {
      bad.push(format!("{p:?}: {why}"));
    }
  }
  assert!(
    bad.is_empty(),
    "{} wrong cells, first {:?}",
    bad.len(),
    &bad[..bad.len().min(6)]
  );
}

#[test]
fn r531_the_sanctuary_holds_its_lit_portal_frames_anchors_and_lava() {
  let b = built_nether();
  let plan = &b.plan;
  let count = |k: BlockKind| {
    plan
      .bounds()
      .cells()
      .filter(|&p| kind(&b.snap, p) == k)
      .count()
  };
  assert_eq!(count(BlockKind::EndPortalFrame), 12, "12 frames");
  assert_eq!(count(BlockKind::RespawnAnchor), 4, "4 anchors");
  assert_eq!(count(BlockKind::Spawner), 8, "8 spawners");
  assert_eq!(count(BlockKind::NetherPortal), 9, "the arrival portal");
  for q in plan.points_of(PointKind::EndFrame) {
    assert_eq!(value(&b.snap, q.pos, PropertyKey::Eye), Some(0), "no eye");
  }
  for q in plan.points_of(PointKind::Anchor) {
    assert_eq!(value(&b.snap, q.pos, PropertyKey::Charges), Some(4));
  }
  // Lava lies under the opening, and the opening is empty air.
  for q in plan.points_of(PointKind::EndOpening) {
    assert_eq!(kind(&b.snap, q.pos), BlockKind::Air);
    let under = q.pos.add(0, -1, 0);
    assert_eq!(kind(&b.snap, under), BlockKind::Lava, "under {:?}", q.pos);
  }
  // Each spawner stands inside a 3 by 3 by 3 shell of bedrock.
  for q in plan.points_of(PointKind::Spawner) {
    for d in Direction::ALL {
      let n = q.pos.offset(d);
      assert_eq!(kind(&b.snap, n), BlockKind::Bedrock, "{:?} {d:?}", q.pos);
    }
  }
  portal_survives(b, 1, PointKind::SanctuaryArrival);
}

#[test]
fn r531_every_walkable_cell_of_the_sanctuary_has_block_light_8() {
  let b = built_nether();
  let mut checked = 0;
  let mut dark = Vec::new();
  for p in b.plan.bounds().cells() {
    if walkable_safe(&b.plan, p) {
      checked += 1;
      if b.snap.light(p) < LIT {
        dark.push((p, b.snap.light(p)));
      }
    }
  }
  assert!(checked > 800, "only {checked} walkable cells");
  assert!(
    dark.is_empty(),
    "{} dark cells, first {:?}",
    dark.len(),
    &dark[..dark.len().min(6)]
  );
}

// ---- The accent ----------------------------------------------------------

#[test]
fn r531_the_accent_is_written_by_no_other_generator() {
  // Chiseled Cinnabar has a recipe (two Cinnabar slabs, L2841), but its
  // only source is Cinnabar, which no generator writes: so a player
  // cannot get the accent, and only the stronghold's block table (the
  // one source file that names the family) writes it.
  let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
  let mut holders = Vec::new();
  for entry in std::fs::read_dir(src).expect("the source folder") {
    let path = entry.expect("an entry").path();
    let text = std::fs::read_to_string(&path).expect("a source file");
    if text.contains("Cinnabar") {
      holders.push(path.file_name().expect("a name").to_owned());
    }
  }
  assert_eq!(
    holders,
    [std::ffi::OsString::from("stronghold_blocks.rs")],
    "only the stronghold's block table names the accent"
  );
}
