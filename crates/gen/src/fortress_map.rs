//! FortressMap: where the Nether fortresses of one world stand, asked
//! without loaded chunks (Nether Fortress spec 9.1, R526).
//!
//! A fortress is a pure function of the seed (spec 7.5), so the map
//! derives the starts that reach a chunk the way generation does, from the
//! seed alone. Growing a layout costs far more than finding its start, so
//! each fortress is grown once and shared, and the sites that reach a
//! chunk are kept per chunk. A query that finds both in the caches costs
//! two hash lookups and a handful of box tests.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use haiku_content::{BlockKind, RockKind};
use haiku_core::{BlockPos, ChunkPos, DimensionId};
use haiku_world::World;

use crate::generator::Generator;
use crate::set_kind::SetKind;
use crate::structure_starts::collect_at;
use crate::structure_type::StructureType;
use crate::structure_types::STRUCTURE_TYPES;
use crate::fortress_site::FortressSite;
use crate::nether_fortress;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The name of the fortress row in the structure table.
const FORTRESS_NAME: &str = "Nether Fortress";

/// The most chunks whose site lists the map keeps. A full cache is
/// dropped and filled again, since every entry is derived from the seed.
/// APPROX: the bound is ours; 4096 chunks cover a square of 64 chunks.
const CHUNKS_KEPT: usize = 4096;

/// The most grown fortresses the map keeps, dropped as the chunk lists
/// are. APPROX: the bound is ours.
const SITES_KEPT: usize = 64;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The fortresses of one Nether, found from the seed alone.
///
/// The map answers the same for every chunk and every call order, since
/// each answer is a pure function of the seed. It shares one generator,
/// whose biome source decides which candidates take a fortress.
#[derive(Debug)]
pub struct FortressMap {
  /// The generator of the dimension the map describes.
  generator: Arc<Generator>,
  /// The rows of the Nether complex set. A start is chosen among all of
  /// them, so the fortress may not be asked alone (spec 3.1.1).
  types: Vec<StructureType>,
  /// What the map has derived so far.
  cache: Mutex<Derived>,
}

/// What a map keeps between queries.
#[derive(Debug, Default)]
struct Derived {
  /// Each grown fortress, by its candidate chunk.
  sites: HashMap<ChunkPos, Arc<FortressSite>>,
  /// The fortresses whose envelope reaches a chunk, by that chunk.
  chunks: HashMap<ChunkPos, Vec<Arc<FortressSite>>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FortressMap {
  /// The map of the fortresses that `generator` builds.
  ///
  /// A generator of another dimension than the Nether gives a map that
  /// holds no fortress, which is true: no fortress stands there.
  pub fn new(generator: Arc<Generator>) -> FortressMap {
    let types: Vec<StructureType> = STRUCTURE_TYPES
      .iter()
      .copied()
      .filter(|t| t.set == SetKind::NetherComplexes)
      .collect();
    assert!(
      types.iter().any(|t| t.name == FORTRESS_NAME),
      "the structure table has no row named {FORTRESS_NAME}"
    );
    FortressMap {
      generator,
      types,
      cache: Mutex::new(Derived::default()),
    }
  }

  /// The fortresses whose envelope reaches the chunk `chunk`.
  ///
  /// The list holds every fortress that can have a box in the chunk, and
  /// possibly more. It is empty outside the Nether.
  pub fn sites_near(&self, chunk: ChunkPos) -> Vec<Arc<FortressSite>> {
    if self.generator.dimension() != DimensionId::Nether {
      return Vec::new();
    }
    let mut cache = self.cache.lock().expect("the fortress cache lock");
    if let Some(sites) = cache.chunks.get(&chunk) {
      return sites.clone();
    }
    if cache.chunks.len() >= CHUNKS_KEPT {
      cache.chunks.clear();
    }
    let sites = self.derive(chunk, &mut cache);
    cache.chunks.insert(chunk, sites.clone());
    sites
  }

  /// The fortress whose overall box holds the cell `at`, if any.
  pub fn site_at(&self, at: BlockPos) -> Option<Arc<FortressSite>> {
    self
      .sites_near(at.chunk())
      .into_iter()
      .find(|site| site.in_overall(at))
  }

  /// Whether the fortress list applies at the cell `at` of `w` (spec 9.1):
  /// `at` lies inside the box of one piece, or inside the overall box with
  /// nether bricks directly below.
  ///
  /// Nothing needs to be loaded for the boxes. The block below is read
  /// only when `at` lies in an overall box but in no piece box, and an
  /// unloaded cell there is not bricks.
  pub fn is_place(&self, w: &World, at: BlockPos) -> bool {
    self.sites_near(at.chunk()).iter().any(|site| {
      site.in_piece(at)
        || (site.in_overall(at) && bricks_below(w, at))
    })
  }

  /// The sites that reach `chunk`, grown from the seed, with the grown
  /// fortresses taken from or added to `cache`.
  fn derive(
    &self,
    chunk: ChunkPos,
    cache: &mut Derived,
  ) -> Vec<Arc<FortressSite>> {
    let no_ground = |x: i32, z: i32| -> i32 {
      panic!("the Nether has no raw ground at ({x}, {z}) (R356)")
    };
    let generator = &self.generator;
    let biome = |at: BlockPos| Some(generator.biome_at(at.x, at.y, at.z));
    let starts = collect_at(
      chunk,
      generator.seed(),
      &no_ground,
      &biome,
      &self.types,
      false,
    );
    let mut sites = Vec::new();
    for start in starts.iter().filter(|s| s.ty.name == FORTRESS_NAME) {
      if cache.sites.len() >= SITES_KEPT {
        cache.sites.clear();
      }
      let site = cache.sites.entry(start.candidate).or_insert_with(|| {
        let layout = nether_fortress::layout(start.plan);
        let (x, z) = (start.origin.x, start.origin.z);
        let origin = BlockPos::new(x, layout.floor(), z);
        let candidate = start.candidate;
        Arc::new(FortressSite::from_layout(candidate, origin, &layout))
      });
      sites.push(Arc::clone(site));
    }
    sites
  }
}

/// Whether the cell below `at` is a nether bricks block (spec 9.1, test 2).
fn bricks_below(w: &World, at: BlockPos) -> bool {
  w.block(at.add(0, -1, 0)).is_some_and(|state| {
    w.content().blocks.kind_of(state)
      == BlockKind::Rock(RockKind::NetherBricks)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{FortressMap, FORTRESS_NAME};
  use crate::generator::Generator;
  use crate::structure_types::STRUCTURE_TYPES;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{
    BlockPos, ChunkPos, DimensionHeights, DimensionId, DimensionType, Rng,
  };
  use haiku_world::{Chunk, SetBlockFlags, World};
  use std::sync::Arc;
  use std::time::Instant;

  /// The seed of the tests.
  const SEED: i64 = 7;

  /// The Nether generator of `seed`.
  fn nether(seed: i64) -> Arc<Generator> {
    Arc::new(Generator::for_dimension(
      DimensionId::Nether,
      seed,
      Content::get(),
    ))
  }

  /// The chunks of a square of `radius` around the origin, row by row.
  fn square(radius: i32) -> Vec<ChunkPos> {
    let mut chunks = Vec::new();
    for z in -radius..=radius {
      for x in -radius..=radius {
        chunks.push(ChunkPos::new(x, z));
      }
    }
    chunks
  }

  /// The seed, a map of it and the first chunk whose list holds a
  /// fortress, searching the seeds from `SEED` upward. The search is
  /// bounded.
  fn map_with_fortress() -> (i64, FortressMap, ChunkPos) {
    for seed in SEED..SEED + 40 {
      let map = FortressMap::new(nether(seed));
      for chunk in square(40) {
        if !map.sites_near(chunk).is_empty() {
          return (seed, map, chunk);
        }
      }
    }
    panic!("no fortress within 40 chunks of the origin in 40 seeds");
  }

  #[test]
  fn r526_the_table_names_the_fortress_row() {
    let named = STRUCTURE_TYPES.iter().any(|t| t.name == FORTRESS_NAME);
    assert!(named, "{FORTRESS_NAME} is not a row of the table");
  }

  #[test]
  fn r526_a_fortress_is_found_the_same_from_two_chunks() {
    let (seed, map, chunk) = map_with_fortress();
    let site = Arc::clone(&map.sites_near(chunk)[0]);
    // A second chunk that the same fortress reaches.
    let other = square(40)
      .into_iter()
      .find(|c| {
        *c != chunk && map.sites_near(*c).iter().any(|s| **s == *site)
      })
      .expect("a fortress reaches more than one chunk");
    // A fresh map of the same seed, asked from the other chunk first and
    // with nothing cached, derives the same fortress.
    let fresh = FortressMap::new(nether(seed));
    let from_other = fresh.sites_near(other);
    assert!(from_other.iter().any(|s| **s == *site));
    let from_first = fresh.sites_near(chunk);
    assert!(from_first.iter().any(|s| **s == *site));
  }

  #[test]
  fn r526_a_cell_of_a_piece_box_finds_its_fortress_in_any_order() {
    let (seed, map, chunk) = map_with_fortress();
    let site = Arc::clone(&map.sites_near(chunk)[0]);
    let b = site.pieces()[0];
    let inside = BlockPos::new(b[0], b[1], b[2]);
    assert!(site.in_piece(inside));
    assert_eq!(*map.site_at(inside).expect("the cell lies in a box"), *site);
    // The same answer from a map that has cached many other chunks first.
    let busy = FortressMap::new(nether(seed));
    for c in square(12) {
      busy.sites_near(c);
    }
    assert_eq!(*busy.site_at(inside).expect("still there"), *site);
  }

  #[test]
  fn r526_no_fortress_stands_in_the_overworld() {
    let overworld = Arc::new(Generator::new(SEED, Content::get()));
    let map = FortressMap::new(overworld);
    for chunk in square(40) {
      assert!(map.sites_near(chunk).is_empty(), "{chunk:?}");
    }
  }

  /// A Nether world with the chunk of `at` loaded, whose cell under `at`
  /// holds `floor` and whose other cells hold air.
  fn nether_with_floor(at: BlockPos, floor: BlockKind) -> World {
    let content = Content::get();
    let mut world = World::new_in(
      DimensionType::NETHER,
      SEED,
      Rng::new(SEED as u64),
      content,
    );
    let pos = at.chunk();
    world.insert_chunk(Chunk::new(pos, DimensionHeights::NETHER));
    let state = content.blocks.default_state(floor);
    world
      .set_block(at.add(0, -1, 0), state, SetBlockFlags::DEFAULT)
      .expect("a loaded cell takes a block");
    world.finish_chunk(pos);
    world
  }

  #[test]
  fn r526_the_block_below_decides_in_the_overall_box_only() {
    let (_, map, chunk) = map_with_fortress();
    let site = Arc::clone(&map.sites_near(chunk)[0]);
    // A cell of the overall box that lies in no piece box.
    let o = site.overall();
    let mut gap = None;
    'scan: for z in o[2]..=o[5] {
      for x in o[0]..=o[3] {
        let at = BlockPos::new(x, o[4], z);
        if !site.in_piece(at) {
          gap = Some(at);
          break 'scan;
        }
      }
    }
    let at = gap.expect("the overall box holds a cell outside the pieces");
    let bricks = BlockKind::Rock(RockKind::NetherBricks);
    let rock = BlockKind::Rock(RockKind::Netherrack);
    let on_bricks = nether_with_floor(at, bricks);
    assert!(map.is_place(&on_bricks, at), "bricks inside the box");
    let on_rock = nether_with_floor(at, rock);
    assert!(!map.is_place(&on_rock, at), "netherrack, in no piece");
    // The same bricks far outside the box do not count.
    let far = BlockPos::new(o[3] + 400, o[4], o[5] + 400);
    let far_bricks = nether_with_floor(far, bricks);
    assert!(!map.is_place(&far_bricks, far), "bricks outside the box");
  }

  #[test]
  fn r526_timing_of_the_first_and_the_cached_query() {
    let (seed, found, chunk) = map_with_fortress();
    drop(found);
    let map = FortressMap::new(nether(seed));
    let start = Instant::now();
    let sites = map.sites_near(chunk);
    let grown = start.elapsed();
    let b = sites[0].overall();
    let near = BlockPos::new(b[0], b[1], b[2]).chunk();
    let start = Instant::now();
    let others = map.sites_near(near);
    let shared = start.elapsed();
    let start = Instant::now();
    let rounds = 100_000;
    for _ in 0..rounds {
      map.sites_near(chunk);
    }
    let cached = start.elapsed() / rounds;
    let start = Instant::now();
    let mut empty = 0;
    for c in square(8) {
      empty += map.sites_near(c).len();
    }
    let sweep = start.elapsed();
    println!(
      "TIMING first {grown:?} ({} sites), next chunk {shared:?} ({}), \
       cached {cached:?} per query, 289 chunks {sweep:?} ({empty})",
      sites.len(),
      others.len()
    );
  }
}
