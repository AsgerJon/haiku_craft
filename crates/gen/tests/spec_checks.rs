//! Spec checks for haiku_gen: cleanroom spec 2.5 (biome table), 2.8.2
//! (ore table), 2.10.2 (tree heights) and 2.12 (stage order).
//!
//! Black-box: only the public API of haiku_gen and of the public types
//! it names. Biomes are compared by `Biome::name`. Stage B: selection
//! yields the 52 surface biomes, and every expected biome of these rules
//! must be one of them (a model error fails the check).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeSet;
use std::sync::OnceLock;

use haiku_content::{
  Biome, BlockKind, Content, OreKind, RockKind, WoodType,
};
use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
use haiku_gen::Generator;
use haiku_world::{Chunk, ChunkStatus, SetBlockFlags, World};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// World seed shared by every check (own tunable, R90).
const SEED: i64 = 1_234_567;

/// The biome scan covers 2 * SCAN_HALF samples per side (own tunable,
/// R90).
const SCAN_HALF: i32 = 128;

/// Distance in blocks between scan samples; a multiple of 4 so that
/// every sample sits on a biome cell centre (own tunable, R90).
const SCAN_STEP: i32 = 64;

/// Samples this close to a band edge are skipped as ambiguous (own
/// tunable, R90).
const MARGIN: f64 = 0.003;

/// The 52 surface biome names that selection yields in Stage B (Spec
/// 2.6.2, L620 to L674), snake_case as `Biome::name` gives them.
const SURFACE_NAMES: [&str; 52] = [
  "plains",
  "sunflower_plains",
  "meadow",
  "cherry_grove",
  "savanna",
  "savanna_plateau",
  "windswept_savanna",
  "forest",
  "birch_forest",
  "old_growth_birch_forest",
  "dark_forest",
  "flower_forest",
  "dappled_forest",
  "pale_garden",
  "taiga",
  "snowy_taiga",
  "old_growth_pine_taiga",
  "old_growth_spruce_taiga",
  "grove",
  "windswept_hills",
  "windswept_gravelly_hills",
  "windswept_forest",
  "jungle",
  "sparse_jungle",
  "bamboo_jungle",
  "desert",
  "badlands",
  "eroded_badlands",
  "wooded_badlands",
  "snowy_plains",
  "ice_spikes",
  "snowy_slopes",
  "frozen_peaks",
  "jagged_peaks",
  "stony_peaks",
  "snowy_beach",
  "beach",
  "stony_shore",
  "frozen_river",
  "river",
  "swamp",
  "mangrove_swamp",
  "mushroom_fields",
  "ocean",
  "deep_ocean",
  "cold_ocean",
  "deep_cold_ocean",
  "frozen_ocean",
  "deep_frozen_ocean",
  "lukewarm_ocean",
  "deep_lukewarm_ocean",
  "warm_ocean",
];

/// Temperature band edges (Spec 2.5.1).
const TEMP_EDGES: [f64; 4] = [-0.45, -0.15, 0.2, 0.55];

/// Humidity band edges (Spec 2.5.1).
const HUM_EDGES: [f64; 4] = [-0.35, -0.1, 0.1, 0.3];

/// Erosion band edges (Spec 2.5.1).
const ERO_EDGES: [f64; 6] = [-0.78, -0.375, -0.2225, 0.05, 0.45, 0.55];

/// Continentalness edges (Spec 2.5.1 and 2.5.2).
const CONT_EDGES: [f64; 8] =
  [-1.2, -1.05, -0.455, -0.19, -0.11, 0.03, 0.3, 0.8];

/// Interior ridge slice edges (Spec 2.5.3).
const RIDGE_EDGES: [f64; 12] = [
  -0.9333, -0.7667, -0.5667, -0.4, -0.2667, -0.05, 0.05, 0.2667, 0.4,
  0.5667, 0.7667, 0.9333,
];

/// Slice kind of each of the 13 ridge segments (Spec 2.5.3).
const SLICES: [Slice; 13] = [
  Slice::Mid,
  Slice::High,
  Slice::Peaks,
  Slice::High,
  Slice::Mid,
  Slice::Low,
  Slice::Valleys,
  Slice::Low,
  Slice::Mid,
  Slice::High,
  Slice::Peaks,
  Slice::High,
  Slice::Mid,
];

/// Basic middle table, rows temperature band, columns humidity band
/// (Spec 2.5.3, L541-L545).
const BASIC_MIDDLE: [[&str; 5]; 5] = [
  [
    "snowy_plains",
    "snowy_plains",
    "snowy_plains",
    "snowy_taiga",
    "taiga",
  ],
  [
    "plains",
    "plains",
    "forest",
    "taiga",
    "old_growth_spruce_taiga",
  ],
  [
    "flower_forest",
    "plains",
    "forest",
    "birch_forest",
    "dark_forest",
  ],
  ["savanna", "savanna", "forest", "jungle", "jungle"],
  ["desert", "desert", "desert", "desert", "desert"],
];

/// Plateau table, rows temperature band, columns humidity band
/// (Spec 2.5.3, L553-L557).
const PLATEAU: [[&str; 5]; 5] = [
  [
    "snowy_plains",
    "snowy_plains",
    "snowy_plains",
    "snowy_taiga",
    "snowy_taiga",
  ],
  [
    "meadow",
    "meadow",
    "forest",
    "taiga",
    "old_growth_spruce_taiga",
  ],
  ["meadow", "meadow", "meadow", "meadow", "pale_garden"],
  [
    "savanna_plateau",
    "savanna_plateau",
    "forest",
    "forest",
    "jungle",
  ],
  [
    "badlands",
    "badlands",
    "badlands",
    "wooded_badlands",
    "wooded_badlands",
  ],
];

/// Ocean names by temperature band (Spec 2.5.2).
const OCEAN: [&str; 5] = [
  "frozen_ocean",
  "cold_ocean",
  "ocean",
  "lukewarm_ocean",
  "warm_ocean",
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Ridge slice kinds of Spec 2.5.3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slice {
  Mid,
  High,
  Peaks,
  Low,
  Valleys,
}

/// One sampled surface column: its climate and its biome name.
struct Column {
  x: i32,
  z: i32,
  temp: f64,
  humid: f64,
  cont: f64,
  erosion: f64,
  ridges: f64,
  biome: &'static str,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Index of the band of `v`: the number of edges that are <= `v`.
fn band(v: f64, edges: &[f64]) -> usize {
  edges.iter().filter(|e| v >= **e).count()
}

/// Whether `v` lies within `MARGIN` of one of the edges.
fn near_edge(v: f64, edges: &[f64]) -> bool {
  edges.iter().any(|e| (v - *e).abs() < MARGIN)
}

/// Whether no parameter of the column sits on a band edge.
fn stable(c: &Column) -> bool {
  !near_edge(c.temp, &TEMP_EDGES)
    && !near_edge(c.humid, &HUM_EDGES)
    && !near_edge(c.erosion, &ERO_EDGES)
    && !near_edge(c.cont, &CONT_EDGES)
    && !near_edge(c.ridges, &RIDGE_EDGES)
}

/// Temperature band of a column (Spec 2.5.1).
fn tb(c: &Column) -> usize {
  band(c.temp, &TEMP_EDGES)
}

/// Humidity band of a column (Spec 2.5.1).
fn hb(c: &Column) -> usize {
  band(c.humid, &HUM_EDGES)
}

/// Erosion band of a column (Spec 2.5.1).
fn eb(c: &Column) -> usize {
  band(c.erosion, &ERO_EDGES)
}

/// Ridge slice of a column (Spec 2.5.3).
fn sl(c: &Column) -> Slice {
  SLICES[band(c.ridges, &RIDGE_EDGES)]
}

/// Variant middle biome on the positive ridge side, if one exists.
fn variant_middle(t: usize, h: usize) -> Option<&'static str> {
  match (t, h) {
    (0, 0) => Some("ice_spikes"),
    (0, 2) => Some("snowy_taiga"),
    (1, 0) => Some("dappled_forest"),
    (1, 4) => Some("old_growth_pine_taiga"),
    (2, 0) => Some("sunflower_plains"),
    (2, 3) => Some("old_growth_birch_forest"),
    (3, 2) => Some("plains"),
    (3, 3) => Some("sparse_jungle"),
    (3, 4) => Some("bamboo_jungle"),
    _ => None,
  }
}

/// Shattered (windswept) biome; None means the middle biome applies.
fn shattered(t: usize, h: usize) -> Option<&'static str> {
  match (t, h) {
    (0..=1, 0..=1) => Some("windswept_gravelly_hills"),
    (0..=1, 2) | (2, 0..=2) => Some("windswept_hills"),
    (0..=2, _) => Some("windswept_forest"),
    _ => None,
  }
}

/// Badlands choice on the negative ridge side (Spec 2.5.3).
fn badlands_choice(h: usize) -> &'static str {
  if h <= 2 {
    "badlands"
  } else {
    "wooded_badlands"
  }
}

/// Middle biome, or the badlands choice at temperature band 4.
fn middle_or_badlands(t: usize, h: usize) -> &'static str {
  if t == 4 {
    badlands_choice(h)
  } else {
    BASIC_MIDDLE[t][h]
  }
}

/// Beach choice at the coast (Spec 2.5.3).
fn beach_choice(t: usize) -> &'static str {
  match t {
    0 => "snowy_beach",
    4 => "desert",
    _ => "beach",
  }
}

/// River choice in valleys (Spec 2.5.3).
fn river_choice(t: usize) -> &'static str {
  if t == 0 {
    "frozen_river"
  } else {
    "river"
  }
}

/// Describes one mismatch for a failure message.
fn describe(c: &Column, want: &str) -> String {
  format!(
    "({},{}) t={:.3} h={:.3} c={:.3} e={:.3} r={:.3} got {} want {}",
    c.x, c.z, c.temp, c.humid, c.cont, c.erosion, c.ridges, c.biome, want
  )
}

/// Fails when no sample reached the rule or any sample was wrong.
fn check(spec: &str, checked: usize, bad: &[String]) {
  assert!(checked > 0, "{spec}: no sample reached this rule");
  assert!(
    bad.is_empty(),
    "{spec}: {} of {checked} wrong; first: {}",
    bad.len(),
    bad[0]
  );
}

/// Samples the biome at every cell centre of a square around the origin.
fn scan_columns() -> Vec<Column> {
  let gen = Generator::new(SEED, Content::get());
  let mut out = Vec::new();
  for i in -SCAN_HALF..SCAN_HALF {
    for j in -SCAN_HALF..SCAN_HALF {
      // SCAN_STEP * i + 2 is the centre column of a 4 by 4 cell.
      let x = SCAN_STEP * i + 2;
      let z = SCAN_STEP * j + 2;
      let c = gen.climate_at(x, 0, z);
      out.push(Column {
        x,
        z,
        temp: c.temperature,
        humid: c.humidity,
        cont: c.continentalness,
        erosion: c.erosion,
        ridges: c.ridges,
        biome: gen.biome_at(x, 0, z).name(),
      });
    }
  }
  out
}

/// The shared biome scan, built once for all tests.
fn columns() -> &'static [Column] {
  static COLUMNS: OnceLock<Vec<Column>> = OnceLock::new();
  COLUMNS.get_or_init(scan_columns).as_slice()
}

/// Whether `name` is one of the 52 surface biomes (Spec 2.6.2).
fn is_surface(name: &str) -> bool {
  SURFACE_NAMES.contains(&name)
}

/// Checks the biome of every stable column that `select` accepts.
///
/// An expected biome that is not a surface biome fails the check, since
/// it would be a mistake in the model of the rule.
fn check_rule(
  spec: &str,
  select: impl Fn(&Column) -> bool,
  expect: impl Fn(&Column) -> &'static str,
) {
  let mut checked = 0;
  let mut bad = Vec::new();
  for col in columns() {
    if !stable(col) || !select(col) {
      continue;
    }
    let want = expect(col);
    assert!(is_surface(want), "{spec}: {want} is not a surface biome");
    checked += 1;
    if col.biome != want {
      bad.push(describe(col, want));
    }
  }
  check(spec, checked, &bad);
}

/// Whether an ore or stone kind is one this checker knows about.
fn is_ore_or_rock(kind: BlockKind) -> bool {
  matches!(
    kind,
    BlockKind::Ore(_)
      | BlockKind::DeepslateOre(_)
      | BlockKind::Rock(RockKind::Granite)
      | BlockKind::Rock(RockKind::Diorite)
      | BlockKind::Rock(RockKind::Andesite)
  )
}

/// Calls `f` with the kind and absolute Y of every ore or stone block.
fn scan_kinds(chunk: &Chunk, mut f: impl FnMut(BlockKind, i32)) {
  let blocks = &Content::get().blocks;
  for y in -64..=319 {
    for lx in 0..16u8 {
      for lz in 0..16u8 {
        let kind = blocks.kind_of(chunk.block(lx, y, lz));
        if is_ore_or_rock(kind) {
          f(kind, y);
        }
      }
    }
  }
}

/// Union of the spec's height ranges for one ore (Spec 2.8.2).
fn ore_range(k: OreKind) -> (i32, i32) {
  match k {
    OreKind::Coal => (0, 319),
    OreKind::Iron => (-64, 384),
    OreKind::Copper => (-16, 112),
    OreKind::Gold => (-64, 256),
    OreKind::Redstone => (-96, -32),
    OreKind::Lapis => (-64, 64),
    OreKind::Diamond => (-144, 16),
    OreKind::Emerald => (-16, 480),
  }
}

/// Granite, diorite and andesite heights (Spec 2.8.2).
fn rock_ok(y: i32) -> bool {
  (0..=60).contains(&y) || (64..=128).contains(&y)
}

/// A world with 3 by 3 empty chunks around the origin.
fn tree_world(trial: u64) -> World {
  let mut world = World::new(SEED, Rng::new(trial), Content::get());
  for cx in -1..=1 {
    for cz in -1..=1 {
      let pos = ChunkPos::new(cx, cz);
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    }
  }
  world
}

/// Puts `soil` under `base` and a sapling of `wood` at `base`.
fn place_sapling(
  world: &mut World,
  base: BlockPos,
  wood: WoodType,
  soil: BlockKind,
) {
  let blocks = &Content::get().blocks;
  let below = base.add(0, -1, 0);
  let soil_state = blocks.default_state(soil);
  let soiled = world.set_block(below, soil_state, SetBlockFlags(0));
  assert!(soiled.is_ok(), "could not place soil at {below:?}");
  let state = blocks.default_state(BlockKind::Sapling(wood));
  let placed = world.set_block(base, state, SetBlockFlags(0));
  assert!(placed.is_ok(), "could not place sapling at {base:?}");
}

/// Count of consecutive logs of `wood` from `base` upward.
fn trunk_height(world: &World, base: BlockPos, wood: WoodType) -> i32 {
  let blocks = &Content::get().blocks;
  let mut h = 0;
  while let Some(s) = world.block(base.add(0, h, 0)) {
    if blocks.kind_of(s) != BlockKind::Log(wood) {
      break;
    }
    h += 1;
  }
  h
}

/// Whether a log of `wood` sits beside the trunk column at `base`.
///
/// Only a branching tree, the fancy oak of 2.10.2, has such a log.
fn has_branch(world: &World, base: BlockPos, wood: WoodType) -> bool {
  let blocks = &Content::get().blocks;
  for dx in -4..=4 {
    for dz in -4..=4 {
      if dx == 0 && dz == 0 {
        continue;
      }
      for dy in 0..=16 {
        let hit = world.block(base.add(dx, dy, dz));
        if hit.map(|s| blocks.kind_of(s)) == Some(BlockKind::Log(wood)) {
          return true;
        }
      }
    }
  }
  false
}

/// Grows trees of `wood` in fresh worlds and checks the trunk range.
///
/// `fancy` is the trunk range of the branching variant when the wood
/// has one (4.4.6). A tree with a branch is held to that range instead.
fn check_tree(
  spec: &str,
  wood: WoodType,
  lo: i32,
  hi: i32,
  fancy: Option<(i32, i32)>,
) {
  let gen = Generator::new(SEED, Content::get());
  let base = BlockPos::new(8, 64, 8);
  let trials: u64 = 48;
  let mut seen = BTreeSet::new();
  let mut bad = Vec::new();
  for trial in 1..=trials {
    let mut world = tree_world(trial);
    place_sapling(&mut world, base, wood, BlockKind::Dirt);
    let mut rng = Rng::new(trial);
    if !gen.grow_tree(&mut world, base, wood, &mut rng) {
      bad.push(format!("trial {trial}: grow_tree returned false"));
      continue;
    }
    let h = trunk_height(&world, base, wood);
    let branching = fancy.is_some() && has_branch(&world, base, wood);
    let (lo_t, hi_t) = match fancy {
      Some(range) if branching => range,
      _ => (lo, hi),
    };
    if !branching {
      seen.insert(h);
    }
    if h < lo_t || h > hi_t {
      bad.push(format!("trial {trial}: trunk {h}, want {lo_t}..={hi_t}"));
    }
  }
  for want in [lo, hi] {
    if !seen.contains(&want) {
      bad.push(format!("no trial gave trunk {want}"));
    }
  }
  check(spec, trials as usize, &bad);
}

/// The decorated centre chunk at (0, 0), built once.
fn decorated_centre() -> &'static Chunk {
  static CENTRE: OnceLock<Chunk> = OnceLock::new();
  CENTRE.get_or_init(build_decorated_centre)
}

/// The decorated chunk (8, 8) of the shared seed.
///
/// Chunk (0, 0) is a desert. Its rock was sandstone down to bedrock before
/// R572, which left no base rock for ores to replace, so these checks
/// took another chunk. They stay there: `desert_chunk` serves the desert.
fn build_decorated_centre() -> Chunk {
  let gen = Generator::new(SEED, Content::get());
  decorated_chunk(&gen, ChunkPos::new(8, 8))
}

/// Generates the 3 by 3 terrain chunks around `centre`, then decorates
/// `centre` and returns it.
fn decorated_chunk(gen: &Generator, centre: ChunkPos) -> Chunk {
  let mut world = World::new(SEED, Rng::new(7), Content::get());
  for dx in -1..=1 {
    for dz in -1..=1 {
      let pos = ChunkPos::new(centre.x + dx, centre.z + dz);
      world.insert_chunk(gen.generate_terrain(pos));
    }
  }
  let mut region = world.take_region(centre).expect("region is loaded");
  gen.decorate(&mut region);
  world.put_region(region);
  world.chunk(centre).expect("centre is loaded").clone()
}

/// A chunk whose 16 biome cells are all desert, on a grid of every 12th
/// chunk within 600 chunks of the origin.
fn desert_chunk(gen: &Generator) -> ChunkPos {
  let steps = || (-600..=600).step_by(12);
  let desert = |pos: &ChunkPos| {
    (0..16).all(|i| {
      let x = pos.min_block_x() + i % 4 * 4 + 2;
      let z = pos.min_block_z() + i / 4 * 4 + 2;
      gen.biome_at(x, 0, z) == Biome::Desert
    })
  };
  steps()
    .flat_map(|x| steps().map(move |z| ChunkPos::new(x, z)))
    .find(desert)
    .expect("a desert lies within 600 chunks of the origin")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[test]
fn spec_2_5_2_ocean_by_temperature() {
  check_rule(
    "2.5.2 ocean (cont -0.455 to -0.19)",
    |c| (-0.455..-0.19).contains(&c.cont),
    |c| OCEAN[tb(c)],
  );
}

#[test]
fn spec_2_5_3_basic_middle_table() {
  check_rule(
    "2.5.3 basic middle table (mid, erosion 3, coast to near)",
    |c| {
      sl(c) == Slice::Mid
        && c.ridges < 0.0
        && eb(c) == 3
        && (-0.19..0.03).contains(&c.cont)
    },
    |c| BASIC_MIDDLE[tb(c)][hb(c)],
  );
}

#[test]
fn spec_2_5_3_middle_or_badlands_far_inland() {
  check_rule(
    "2.5.3 middle or badlands (mid, erosion 3, mid to far inland)",
    |c| {
      sl(c) == Slice::Mid && c.ridges < 0.0 && eb(c) == 3 && c.cont >= 0.03
    },
    |c| middle_or_badlands(tb(c), hb(c)),
  );
}

#[test]
fn spec_2_5_3_variant_middle_table() {
  check_rule(
    "2.5.3 variant middle (mid, positive ridges, erosion 3)",
    |c| {
      sl(c) == Slice::Mid
        && c.ridges >= 0.0
        && eb(c) == 3
        && (-0.19..0.03).contains(&c.cont)
    },
    |c| variant_middle(tb(c), hb(c)).unwrap_or(BASIC_MIDDLE[tb(c)][hb(c)]),
  );
}

#[test]
fn spec_2_5_3_plateau_table() {
  check_rule(
    "2.5.3 plateau table (high or peaks, erosion 2, mid to far)",
    |c| {
      matches!(sl(c), Slice::High | Slice::Peaks)
        && c.ridges < 0.0
        && eb(c) == 2
        && c.cont >= 0.03
    },
    |c| PLATEAU[tb(c)][hb(c)],
  );
}

#[test]
fn spec_2_5_3_slice_edges() {
  check_rule(
    "2.5.3 slice edges (erosion 2, mid inland, negative ridges)",
    |c| {
      eb(c) == 2
        && (0.03..0.3).contains(&c.cont)
        && (c.ridges < 0.0 || sl(c) == Slice::Valleys)
    },
    |c| match sl(c) {
      Slice::Valleys => river_choice(tb(c)),
      Slice::High | Slice::Peaks => PLATEAU[tb(c)][hb(c)],
      Slice::Mid | Slice::Low => middle_or_badlands(tb(c), hb(c)),
    },
  );
}

#[test]
fn spec_2_5_3_shattered_table() {
  check_rule(
    "2.5.3 shattered table (mid, erosion 5, mid to far)",
    |c| {
      sl(c) == Slice::Mid && c.ridges < 0.0 && eb(c) == 5 && c.cont >= 0.03
    },
    |c| shattered(tb(c), hb(c)).unwrap_or(BASIC_MIDDLE[tb(c)][hb(c)]),
  );
}

#[test]
fn spec_2_5_3_beach_at_coast() {
  check_rule(
    "2.5.3 beach (mid, erosion 4, coast, negative ridges)",
    |c| {
      sl(c) == Slice::Mid
        && c.ridges < 0.0
        && eb(c) == 4
        && (-0.19..-0.11).contains(&c.cont)
    },
    |c| beach_choice(tb(c)),
  );
}

#[test]
fn spec_2_8_2_ore_height_ranges() {
  let mut checked = 0;
  let mut bad = Vec::new();
  scan_kinds(decorated_centre(), |kind, y| {
    let ok = match kind {
      BlockKind::Ore(k) | BlockKind::DeepslateOre(k) => {
        let (lo, hi) = ore_range(k);
        (lo..=hi).contains(&y)
      }
      _ => rock_ok(y),
    };
    checked += 1;
    if !ok {
      bad.push(format!("{kind:?} at y={y}"));
    }
  });
  check("2.8.2 ore and stone height ranges", checked, &bad);
}

#[test]
fn spec_2_8_2_ore_presence() {
  let mut found: Vec<OreKind> = Vec::new();
  scan_kinds(decorated_centre(), |kind, _| {
    if let BlockKind::Ore(k) | BlockKind::DeepslateOre(k) = kind {
      if !found.contains(&k) {
        found.push(k);
      }
    }
  });
  let wanted = [
    OreKind::Coal,
    OreKind::Iron,
    OreKind::Copper,
    OreKind::Gold,
    OreKind::Redstone,
    OreKind::Lapis,
    OreKind::Diamond,
  ];
  let mut bad = Vec::new();
  for k in wanted {
    if !found.contains(&k) {
      bad.push(format!("{k:?} absent from centre chunk"));
    }
  }
  check("2.8.2 ore presence in centre chunk", wanted.len(), &bad);
}

#[test]
fn r572_a_desert_holds_deepslate_and_ores_under_its_sandstone() {
  let gen = Generator::new(SEED, Content::get());
  let centre = desert_chunk(&gen);
  let chunk = decorated_chunk(&gen, centre);
  let blocks = &Content::get().blocks;
  let (mut ores, mut deepslate) = (0_u32, 0_u32);
  for y in -60..=40 {
    for lx in 0..16u8 {
      for lz in 0..16u8 {
        let kind = blocks.kind_of(chunk.block(lx, y, lz));
        let ore =
          matches!(kind, BlockKind::Ore(_) | BlockKind::DeepslateOre(_));
        ores += u32::from(ore);
        let deep = kind == BlockKind::Rock(RockKind::Deepslate);
        deepslate += u32::from(deep);
      }
    }
  }
  let mut bad = Vec::new();
  if ores == 0 {
    bad.push(format!("no ore in the desert chunk {centre:?}"));
  }
  if deepslate == 0 {
    bad.push(format!("no deepslate in the desert chunk {centre:?}"));
  }
  check("2.7, 2.8.2 the rock of a desert", 2, &bad);
}

#[test]
fn spec_2_8_2_emerald_mountain_only() {
  let chunk = decorated_centre();
  let mut emerald = false;
  scan_kinds(chunk, |kind, _| {
    if matches!(
      kind,
      BlockKind::Ore(OreKind::Emerald)
        | BlockKind::DeepslateOre(OreKind::Emerald)
    ) {
      emerald = true;
    }
  });
  // L750: emerald occurs only in the mountain biomes, which are the ten
  // this checker allows (R370 widened the list from Windswept Hills).
  let mountain = [
    Biome::Meadow,
    Biome::CherryGrove,
    Biome::Grove,
    Biome::SnowySlopes,
    Biome::FrozenPeaks,
    Biome::JaggedPeaks,
    Biome::StonyPeaks,
    Biome::WindsweptHills,
    Biome::WindsweptGravellyHills,
    Biome::WindsweptForest,
  ];
  let mut has_mountain = false;
  for lx in 0..16u8 {
    for lz in 0..16u8 {
      if mountain.contains(&chunk.biome(lx, lz)) {
        has_mountain = true;
      }
    }
  }
  let mut bad = Vec::new();
  if emerald && !has_mountain {
    bad.push("emerald in a chunk with no mountain biome".to_string());
  }
  check("2.8.2 emerald only in mountain biomes", 1, &bad);
}

#[test]
fn spec_2_10_2_oak_height() {
  check_tree(
    "2.10.2 oak trunk 4 + 0..2 (fancy 3 + 0..11, 4.4.6)",
    WoodType::Oak,
    4,
    6,
    Some((3, 14)),
  );
}

#[test]
fn spec_2_10_2_birch_height() {
  check_tree("2.10.2 birch trunk 5 + 0..2", WoodType::Birch, 5, 7, None);
}

#[test]
fn spec_2_10_2_spruce_height() {
  check_tree(
    "2.10.2 spruce trunk 5 + 0..2 + 0..1",
    WoodType::Spruce,
    5,
    8,
    None,
  );
}

#[test]
fn spec_2_10_2_jungle_height() {
  check_tree(
    "2.10.2 jungle trunk 4 + 0..8",
    WoodType::Jungle,
    4,
    12,
    None,
  );
}

#[test]
fn spec_2_10_2_dirt_under_trunk() {
  let gen = Generator::new(SEED, Content::get());
  let base = BlockPos::new(8, 64, 8);
  let mut world = tree_world(1);
  place_sapling(&mut world, base, WoodType::Oak, BlockKind::GrassBlock);
  let mut rng = Rng::new(1);
  let grown = gen.grow_tree(&mut world, base, WoodType::Oak, &mut rng);
  let below = base.add(0, -1, 0);
  let kind = world.block(below).map(|s| Content::get().blocks.kind_of(s));
  let mut bad = Vec::new();
  if !grown {
    bad.push("grow_tree returned false".to_string());
  }
  if kind != Some(BlockKind::Dirt) {
    bad.push(format!("block under trunk is {kind:?}, want Dirt"));
  }
  check("2.10.2 dirt beneath trunk", 1, &bad);
}

// The per-step order of 2.12 is not observable through the public API,
// so this only checks the terrain and decorated chunk stages.
#[test]
fn spec_2_12_stage_order() {
  let gen = Generator::new(SEED, Content::get());
  let terrain = gen.generate_terrain(ChunkPos::new(0, 0)).status;
  let decorated = decorated_centre().status;
  let mut bad = Vec::new();
  if terrain != ChunkStatus::Terrain {
    bad.push(format!("terrain stage gave {terrain:?}, want Terrain"));
  }
  if decorated != ChunkStatus::Decorated {
    bad.push(format!("decorated centre is {decorated:?}"));
  }
  check("2.12 stage order (terrain, then decorated)", 2, &bad);
}
