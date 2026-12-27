//! Generator: the chunk generation entry point.
//!
//! Contract: docs/architecture.md section 3.4.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::Arc;

use haiku_content::{
  Biome, BlockKind, Content, FluidKind, RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, DimensionId, Rng, CHUNK_WIDTH,
};
use haiku_world::{Chunk, ChunkRegion, ChunkStatus, World};

use crate::aquifer::Aquifer;
use crate::biome_source::BiomeSource;
use crate::cell_box::CellBox;
use crate::climate_sample::ClimateSample;
use crate::end_ship::EndShip;
use crate::end_terrain::EndTerrain;
use crate::feature_step::FeatureStep;
use crate::nether_features::decorate_nether;
use crate::nether_terrain::NetherTerrain;
use crate::noise_router::NoiseRouter;
use crate::plant_patch::decorate_plants;
use crate::site_book::SiteBook;
use crate::site_fit::PLAZA_HALF;
use crate::stronghold_plan::StrongholdPlan;
use crate::stronghold_site::StrongholdSite;
use crate::stronghold_writer::StrongholdWriter;
use crate::structure_starts;
use crate::surface_builder::SurfaceBuilder;
use crate::terrain_shaper::{TerrainShaper, SEA_LEVEL};
use crate::tree_kind::{decorate_trees, TreeKind};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Width of a biome cell in blocks (architecture section 4.3).
const BIOME_CELL_WIDTH: i32 = 4;

/// Biome cells along one side of a chunk (architecture section 4.3).
const CELLS_PER_SIDE: u8 = 4;

/// Salt of the bedrock roll, one draw per block (architecture 4.9).
const BEDROCK_SALT: u64 = 40_000;

/// Salt of the vegetal decoration stream of a chunk (architecture 4.9).
const VEGETAL_SALT: u64 = 10_200;

/// Largest Chebyshev distance searched for dry land (APPROX, R117).
///
/// The contract asks only for dry land near 0, 0 (architecture section
/// 3.4), so this bound is ours (R117). Some seeds have no dry column
/// within 256 blocks, so the bound is 1,024. It stops a search in a world
/// with no dry land from running forever.
const SPAWN_SEARCH_RADIUS: i32 = 1024;

/// Reason given when no dry column lies within `SPAWN_SEARCH_RADIUS`
/// (R117).
const SPAWN_NOT_FOUND: &str =
  "no dry land within SPAWN_SEARCH_RADIUS of the origin (R117)";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The chunk generator of one world (Spec 2.12).
///
/// Built once per seed and shared through `Arc`. Every method depends only
/// on the seed and the position it is given, so the result does not depend
/// on the order or the thread.
#[derive(Clone, Debug, PartialEq)]
pub struct Generator {
  /// The world seed, which keys every noise and random stream.
  seed: i64,
  /// The catalog the generated states resolve against.
  content: &'static Content,
  /// The seeded noise fields (Spec 2.2, APPROX).
  router: NoiseRouter,
  /// The height curves and density formula (Spec 2.3).
  shaper: TerrainShaper,
  /// The biome selection (Spec 2.5).
  biomes: BiomeSource,
  /// The underground fluids (Spec 2.4, APPROX).
  aquifer: Aquifer,
  /// The surface rules and the deepslate gradient (Spec 2.7).
  surface: SurfaceBuilder,
  /// The dimension this generator fills (R249).
  dimension: DimensionId,
  /// The Nether's caverns and biomes, used when `dimension` is the
  /// Nether (Spec 2.13, R249).
  nether: NetherTerrain,
  /// The End's islands, used when `dimension` is the End (Spec 2.13,
  /// R391).
  end: EndTerrain,
  /// The stronghold sites and their plans, shared between clones
  /// (R529).
  sites: SiteBook,
  /// The blocks that the stronghold and the sanctuary are written with
  /// (R531).
  writer: StrongholdWriter,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Generator {
  /// The Overworld generator of the world with `seed`, reading blocks
  /// from `content`.
  pub fn new(seed: i64, content: &'static Content) -> Generator {
    Generator::for_dimension(DimensionId::Overworld, seed, content)
  }

  /// The generator of `dimension` in the world with `seed` (R249, R391).
  pub fn for_dimension(
    dimension: DimensionId,
    seed: i64,
    content: &'static Content,
  ) -> Generator {
    Generator {
      seed,
      content,
      router: NoiseRouter::new(seed),
      shaper: TerrainShaper::new(),
      biomes: BiomeSource::new(content),
      aquifer: Aquifer::new(seed),
      surface: SurfaceBuilder::new(seed),
      dimension,
      nether: NetherTerrain::new(seed),
      end: EndTerrain::new(seed),
      sites: SiteBook::new(seed),
      writer: StrongholdWriter::new(content),
    }
  }

  /// The dimension this generator fills.
  pub fn dimension(&self) -> DimensionId {
    self.dimension
  }

  /// The world seed, for the queries that derive structures from it
  /// without a region (R526).
  pub(crate) fn seed(&self) -> i64 {
    self.seed
  }

  /// Panics when this generator fills the End, for a read that the End
  /// does not have yet (Spec 2.13, R391).
  ///
  /// # Panics
  ///
  /// When `dimension` is the End.
  fn refuse_end(&self, what: &str) {
    assert!(
      self.dimension != DimensionId::End,
      "{what} is not built for the End (Spec 2.13, R391)"
    );
  }

  /// The terrain of chunk `pos`, with status `Terrain` (Spec 2.12).
  ///
  /// Density decides solid and empty blocks, the aquifers fill the empty
  /// ones with water, lava, or air, and the surface rules then rewrite
  /// the stone of each column. Biome cells are set first, since the
  /// surface rules read them.
  ///
  /// # Panics
  ///
  /// When the catalog lacks a block state this stage writes, which
  /// `Content::build` rules out.
  pub fn generate_terrain(&self, pos: ChunkPos) -> Chunk {
    if self.dimension == DimensionId::Nether {
      return self.nether.generate(pos, self.content);
    }
    if self.dimension == DimensionId::End {
      return self.end.generate(pos, self.content);
    }
    let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
    for cz in 0..CELLS_PER_SIDE {
      for cx in 0..CELLS_PER_SIDE {
        let x = pos.min_block_x() + cell_offset(cx);
        let z = pos.min_block_z() + cell_offset(cz);
        let biome = self.biome_of_column(x, z);
        chunk.set_biome(cx, cz, biome);
      }
    }
    for lz in 0..CHUNK_WIDTH as u8 {
      for lx in 0..CHUNK_WIDTH as u8 {
        self.shape_column(&mut chunk, lx, lz);
      }
    }
    self.surface.apply(&mut chunk, self.content);
    chunk
  }

  /// Places the decoration steps of Spec 2.12 into the centre of `region`.
  ///
  /// The steps run in spec order, and the centre chunk ends with status
  /// `Decorated`. Writes stay inside the region.
  ///
  /// # Panics
  ///
  /// When the region does not hold the centre chunk's columns, which a
  /// region taken from the world always does.
  pub fn decorate(&self, region: &mut ChunkRegion) {
    // The biome of any column, for the candidates of the start stage. The
    // chunks hold the same biome, so a candidate beyond the region is read
    // as the world reads it (R357).
    let biome = |at: BlockPos| Some(self.biome_at(at.x, at.y, at.z));
    if self.dimension == DimensionId::Nether {
      // The Nether structures (R356) are placed from their own floors, so
      // their starts never read the overworld ground: this closure panics
      // if one does. The surface and the underground decoration steps write
      // them before the Nether features, as the overworld order does.
      let no_ground = |x: i32, z: i32| -> i32 {
        panic!("the Nether has no raw ground at ({x}, {z}) (R356)")
      };
      let starts =
        structure_starts::collect(region, self.seed, &no_ground, &biome);
      structure_starts::write_step(
        region,
        &starts,
        FeatureStep::SurfaceStructures,
        &no_ground,
      );
      structure_starts::write_step(
        region,
        &starts,
        FeatureStep::UndergroundDecoration,
        &no_ground,
      );
      decorate_nether(region, self.seed);
      // The sanctuary is built last, over whatever the Nether put there
      // (R531, design 14.3).
      self.build_sanctuaries(region);
      region.center_chunk_mut().status = ChunkStatus::Decorated;
      return;
    }
    if self.dimension == DimensionId::End {
      // The End's features are not built (R391 gap: chorus, End City,
      // gateways). The overworld steps must not run on End Stone, so the
      // centre chunk is marked decorated with nothing placed but the End
      // ships of the outer islands (R567).
      EndShip::decorate(region, self.seed);
      region.center_chunk_mut().status = ChunkStatus::Decorated;
      return;
    }
    let centre = region.center();
    let (x0, z0) = (centre.min_block_x(), centre.min_block_z());
    let mut biomes = Vec::new();
    for cz in 0..CELLS_PER_SIDE {
      for cx in 0..CELLS_PER_SIDE {
        let at =
          BlockPos::new(x0 + cell_offset(cx), 0, z0 + cell_offset(cz));
        biomes.push(region.biome(at));
      }
    }
    let per_row = usize::from(CELLS_PER_SIDE);
    let temperature = |at: BlockPos| -> f64 {
      let col = cell_index(x0, at.x);
      let row = cell_index(z0, at.z);
      let biome = biomes[row * per_row + col];
      let frozen = self.router.frozen(at.x, at.z);
      f64::from(self.biomes.temperature(biome, at, frozen))
    };
    let vegetal = |region: &mut ChunkRegion, seed: i64| {
      let centre = region.center();
      let mut rng = Rng::for_chunk(seed, VEGETAL_SALT, centre);
      let grass = self.router.grass(
        centre.min_block_x() + CHUNK_WIDTH / 2,
        centre.min_block_z() + CHUNK_WIDTH / 2,
      );
      // Nothing grows on a stronghold's plaza, and no canopy overhangs
      // it, whichever chunk the tree or plant comes from (R531).
      let keep = self.plaza_columns_near(region.center());
      decorate_trees(region, &mut rng, &keep);
      decorate_plants(region, grass, &mut rng, &keep);
    };
    // The starts are fixed from the raw ground before any step writes, so
    // every chunk a footprint reaches derives the same start (R351).
    let ground =
      |x: i32, z: i32| self.shaper.preliminary_surface(&self.router, x, z);
    let starts =
      structure_starts::collect(region, self.seed, &ground, &biome);
    // The carvers ask for the aquifer fluid of each centre block (Spec 2.4,
    // R368). The climate and the preliminary surface of the 256 centre
    // columns are read once here, so each block costs one aquifer lookup.
    let columns: Vec<(ClimateSample, i32)> = (0..CHUNK_WIDTH * CHUNK_WIDTH)
      .map(|i| {
        let x = x0 + i % CHUNK_WIDTH;
        let z = z0 + i / CHUNK_WIDTH;
        let climate = self.router.column_climate(x, z);
        (climate, self.shaper.preliminary_surface(&self.router, x, z))
      })
      .collect();
    let fluid = |at: BlockPos| -> Option<Option<FluidKind>> {
      let index = (at.z - z0) * CHUNK_WIDTH + (at.x - x0);
      let (climate, surface) = &columns[index as usize];
      let here = climate.clone().with_height(at.y);
      self.aquifer.fluid_at(at, &here, *surface)
    };
    for step in FeatureStep::ALL {
      step.run(
        region,
        self.seed,
        &temperature,
        &vegetal,
        &starts,
        &ground,
        &fluid,
      );
    }
    // The stronghold is built last, over caves, lakes, ores and every
    // other structure (R531, design 14.3).
    self.build_strongholds(region);
    region.center_chunk_mut().status = ChunkStatus::Decorated;
  }

  /// The biome at column (`x`, `z`), the same at every height (Spec 2.5).
  ///
  /// The biome is chosen once per 4 by 4 cell, so every column of a cell
  /// gets the cell's biome. Height does not change the biome, since v1 has
  /// no cave biomes and depth is ignored (decision R7).
  ///
  /// # Panics
  ///
  /// When this generator fills the End, whose biomes are not built (R391).
  pub fn biome_at(&self, x: i32, _y: i32, z: i32) -> Biome {
    if self.dimension == DimensionId::Nether {
      return self.nether.biome(x, z);
    }
    self.refuse_end("biome_at");
    self.biome_of_column(x, z)
  }

  /// The climate at a block position, for the F3 overlay (Spec 2.5.1).
  ///
  /// # Panics
  ///
  /// When this generator fills the End, whose climate is not built (R391).
  pub fn climate_at(&self, x: i32, y: i32, z: i32) -> ClimateSample {
    self.refuse_end("climate_at");
    self.router.climate(BlockPos::new(x, y, z))
  }

  /// A standing position on dry land near the origin (architecture 3.4).
  ///
  /// The search walks outward in square rings and takes the first column
  /// whose surface lies above sea level. The result is the air block
  /// over that surface.
  ///
  /// # Panics
  ///
  /// When no dry column lies within `SPAWN_SEARCH_RADIUS` of the origin,
  /// or when this generator fills the End (R391).
  pub fn find_spawn(&self) -> BlockPos {
    self.refuse_end("find_spawn");
    self
      .spawn_within(SPAWN_SEARCH_RADIUS)
      .expect(SPAWN_NOT_FOUND)
  }

  /// The first dry column in rings up to `radius`, or `None` if no ring
  /// holds one.
  ///
  /// The rings are the same as in `find_spawn`, so a larger radius only
  /// appends rings and never changes the spawn of a smaller one. A column
  /// is a candidate when its simplified surface is above sea level, and
  /// then the real generated terrain decides: the fine base noise is not
  /// in the simplified surface, so the two can differ by several blocks,
  /// and the player must not start inside the ground (R146).
  fn spawn_within(&self, radius: i32) -> Option<BlockPos> {
    let mut chunks: HashMap<ChunkPos, Chunk> = HashMap::new();
    for r in 0..=radius {
      for (x, z) in ring(r) {
        let surface = self.shaper.preliminary_surface(&self.router, x, z);
        if surface <= SEA_LEVEL {
          continue;
        }
        let pos = ChunkPos::new(
          x.div_euclid(CHUNK_WIDTH),
          z.div_euclid(CHUNK_WIDTH),
        );
        let chunk = chunks
          .entry(pos)
          .or_insert_with(|| self.generate_terrain(pos));
        let (lx, lz) = (
          x.rem_euclid(CHUNK_WIDTH) as u8,
          z.rem_euclid(CHUNK_WIDTH) as u8,
        );
        if let Some(top) = self.dry_top(chunk, lx, lz) {
          return Some(BlockPos::new(x, top + 1, z));
        }
      }
    }
    None
  }

  /// The top solid block of a generated column, when it is dry land above
  /// sea level with two blocks of air above it for the player (R146).
  fn dry_top(&self, chunk: &Chunk, lx: u8, lz: u8) -> Option<i32> {
    let air = self.content.blocks.default_state(BlockKind::Air);
    let mut top = None;
    let heights = DimensionHeights::OVERWORLD;
    for y in (heights.min_y..=heights.max_y()).rev() {
      let state = chunk.block(lx, y, lz);
      if state == air {
        continue;
      }
      let kind = self.content.blocks.kind_of(state);
      top = if matches!(kind, BlockKind::Water) {
        None
      } else {
        Some(y)
      };
      break;
    }
    let y = top?;
    if y <= SEA_LEVEL {
      return None;
    }
    let headroom = (1..=2).all(|dy| chunk.block(lx, y + dy, lz) == air);
    headroom.then_some(y)
  }

  /// Replaces the sapling at `pos` with a tree of its wood (L1679).
  ///
  /// Returns false and changes nothing unless `world` still holds
  /// `Sapling(wood)` at `pos`, and every cell of the tree is loaded,
  /// inside the height range, and replaceable (2.10.2). The rng is
  /// drawn only once the sapling is confirmed.
  ///
  /// # Panics
  ///
  /// When the catalog lacks a row the tree writes, or a write fails after
  /// every cell was checked (R52).
  pub fn grow_tree(
    &self,
    world: &mut World,
    pos: BlockPos,
    wood: WoodType,
    rng: &mut Rng,
  ) -> bool {
    let Some(state) = world.block(pos) else {
      return false;
    };
    if self.content.blocks.kind_of(state) != BlockKind::Sapling(wood) {
      return false;
    }
    let kind = TreeKind::grown_from(wood, rng);
    kind.place(world, self.content, pos, Some(wood), rng)
  }

  /// The biome of the cell that holds column (`x`, `z`).
  fn biome_of_column(&self, x: i32, z: i32) -> Biome {
    let climate = self.router.column_climate(cell_centre(x), cell_centre(z));
    self.biomes.biome(&climate)
  }

  /// Writes the shaped blocks of column (`lx`, `lz`) of `chunk`.
  ///
  /// Air is the chunk's starting state, so an empty position writes
  /// nothing.
  ///
  /// The column is written from the top down. Every empty position above
  /// the first solid block of the column is open to the sky, so it takes
  /// the global fluid: air above sea level and water from sea level down
  /// to the ground (R522). Only below that first solid block do the
  /// aquifers decide. The preliminary surface alone must not make that
  /// split: it lies a few blocks above the real sea floor in most ocean
  /// columns, and the aquifers left the positions between the two as a
  /// layer of air under the sea, dark enough for hostile mobs to appear
  /// in.
  fn shape_column(&self, chunk: &mut Chunk, lx: u8, lz: u8) {
    let heights = DimensionHeights::OVERWORLD;
    let x = chunk.pos.min_block_x() + i32::from(lx);
    let z = chunk.pos.min_block_z() + i32::from(lz);
    let column = self.router.column_climate(x, z);
    let jagged = self.router.jagged(x, z);
    let surface = self.shaper.preliminary_surface(&self.router, x, z);
    let mut open_to_sky = true;
    for y in (heights.min_y..=heights.max_y()).rev() {
      let at = BlockPos::new(x, y, z);
      let here = column.clone().with_height(y);
      let base = self.router.base_noise(at);
      let density = self.shaper.density(y, &here, jagged, base);
      let kind = if self.bedrock_at(at) {
        Some(BlockKind::Bedrock)
      } else if density > 0.0 {
        Some(BlockKind::Rock(RockKind::Stone))
      } else if open_to_sky {
        fluid_block(Aquifer::global_fluid(y))
      } else {
        self.empty_kind(at, &here, surface)
      };
      if density > 0.0 || kind == Some(BlockKind::Bedrock) {
        open_to_sky = false;
      }
      if let Some(kind) = kind {
        let state = self.content.blocks.default_state(kind);
        chunk.set_raw(lx, y, lz, state, self.content);
      }
    }
  }

  /// The block of a position that the density left empty (Spec 2.4).
  ///
  /// `None` means the position is air.
  fn empty_kind(
    &self,
    at: BlockPos,
    climate: &ClimateSample,
    surface: i32,
  ) -> Option<BlockKind> {
    match self.aquifer.fluid_at(at, climate, surface) {
      None => Some(BlockKind::Rock(RockKind::Stone)),
      Some(fluid) => fluid_block(fluid),
    }
  }

  /// Whether the unbreakable bottom layer takes `at` (Spec 2.1.1, L426).
  fn bedrock_at(&self, at: BlockPos) -> bool {
    let chance = TerrainShaper::bedrock_chance(at.y);
    chance > 0.0
      && Rng::for_block(self.seed, BEDROCK_SALT, at).chance(chance)
  }
}

/// The block of a fluid answer: `None`, which is air, for no fluid.
fn fluid_block(fluid: Option<FluidKind>) -> Option<BlockKind> {
  match fluid {
    None => None,
    Some(FluidKind::Water) => Some(BlockKind::Water),
    Some(FluidKind::Lava) => Some(BlockKind::Lava),
  }
}

/// Local offset of biome cell `index` from the chunk's west or north edge.
///
/// The offset is the cell's start plus half a cell, so the column sits at
/// the cell's centre.
fn cell_offset(index: u8) -> i32 {
  i32::from(index) * BIOME_CELL_WIDTH + BIOME_CELL_WIDTH / 2
}

// Stronghold sites and plans (R529). Each site is fitted once and cached;
// see `site_fit::fit_site` for what one costs.
impl Generator {
  /// The ground height the site fit reads at column `(x, z)`.
  fn fit_surface(&self, x: i32, z: i32) -> i32 {
    self.shaper.preliminary_surface(&self.router, x, z)
  }

  /// The stronghold site whose axis lies nearest to `(x, z)`, for the
  /// compass and the thrown eye (design 6.4, 6.5).
  ///
  /// Only the sites that could still be nearest after the fit to the land
  /// are fitted, normally one or two. A site is fitted once per world and
  /// kept, behind a `OnceLock`, so worker threads share it.
  /// One fit reads at most about 1,000 columns of the preliminary
  /// surface, each up to 360 density evaluations; measured on the build
  /// machine it takes about 4 ms.
  pub fn stronghold_site_nearest(&self, x: i32, z: i32) -> StrongholdSite {
    self
      .sites
      .nearest((x, z), false, &|a, b| self.fit_surface(a, b))
  }

  /// The stronghold sites whose plan boxes meet the columns of `chunk`.
  pub fn stronghold_sites_meeting(
    &self,
    chunk: ChunkPos,
  ) -> Vec<StrongholdSite> {
    self
      .sites
      .meeting(chunk, false, &|a, b| self.fit_surface(a, b))
  }

  /// The plan of the stronghold at `site`, built once and kept.
  pub fn stronghold_plan(
    &self,
    site: &StrongholdSite,
  ) -> Arc<StrongholdPlan> {
    self.sites.plan(site, false)
  }

  /// The site whose sanctuary lies nearest to the Nether column
  /// `(x, z)`.
  pub fn sanctuary_site_nearest(&self, x: i32, z: i32) -> StrongholdSite {
    self
      .sites
      .nearest((x, z), true, &|a, b| self.fit_surface(a, b))
  }

  /// The sites whose sanctuary plan boxes meet the Nether columns of
  /// `chunk`.
  pub fn sanctuaries_meeting(&self, chunk: ChunkPos) -> Vec<StrongholdSite> {
    self
      .sites
      .meeting(chunk, true, &|a, b| self.fit_surface(a, b))
  }

  /// The plan of the sanctuary of `site`, in Nether coordinates.
  pub fn sanctuary_plan(
    &self,
    site: &StrongholdSite,
  ) -> Arc<StrongholdPlan> {
    self.sites.plan(site, true)
  }

  /// Writes the cells of every stronghold that reaches the centre chunk
  /// of `region` (R531). The plan is a function of the site, so each
  /// chunk writes its own columns of the same stronghold.
  fn build_strongholds(&self, region: &mut ChunkRegion) {
    for site in self.stronghold_sites_meeting(region.center()) {
      let plan = self.stronghold_plan(&site);
      self
        .writer
        .write(region, &plan, DimensionHeights::OVERWORLD);
    }
  }

  /// Writes the cells of every sanctuary that reaches the centre chunk
  /// of the Nether `region` (R531).
  fn build_sanctuaries(&self, region: &mut ChunkRegion) {
    for site in self.sanctuaries_meeting(region.center()) {
      let plan = self.sanctuary_plan(&site);
      self.writer.write(region, &plan, DimensionHeights::NETHER);
    }
  }

  /// The columns of the plazas that lie in the nine chunks around
  /// `centre`, which trees and plants keep out of (R531).
  fn plaza_columns_near(&self, centre: ChunkPos) -> Vec<CellBox> {
    let mut seen: Vec<u32> = Vec::new();
    let mut out = Vec::new();
    for dz in -1..=1 {
      for dx in -1..=1 {
        let chunk = ChunkPos::new(centre.x + dx, centre.z + dz);
        for site in self.stronghold_sites_meeting(chunk) {
          if seen.contains(&site.index) {
            continue;
          }
          seen.push(site.index);
          let (ax, az) = site.axis;
          out.push(CellBox::new(
            [ax - PLAZA_HALF, site.g - 1, az - PLAZA_HALF],
            [ax + PLAZA_HALF, site.g + 1, az + PLAZA_HALF],
          ));
        }
      }
    }
    out
  }
}

// End ships (R567).
impl Generator {
  /// The End ship whose mooring lies nearest to column (`x`, `z`), for
  /// the locate command (R567). `None` when this generator does not
  /// fill the End, which alone has ships, or when no ship lies within
  /// the reach of the search (see `EndShip::nearest`).
  pub fn end_ship_nearest(&self, x: i32, z: i32) -> Option<EndShip> {
    if self.dimension != DimensionId::End {
      return None;
    }
    EndShip::nearest(self.seed, x, z)
  }

  /// The End ships whose boxes have a column in `chunk` (R567). Empty
  /// when this generator does not fill the End, which alone has ships.
  pub fn end_ships_meeting(&self, chunk: ChunkPos) -> Vec<EndShip> {
    if self.dimension != DimensionId::End {
      return Vec::new();
    }
    EndShip::meeting(self.seed, chunk)
  }
}

/// The centre column of the biome cell that holds `v`.
fn cell_centre(v: i32) -> i32 {
  v.div_euclid(BIOME_CELL_WIDTH) * BIOME_CELL_WIDTH + BIOME_CELL_WIDTH / 2
}

/// The index of the biome cell that holds `v` in a chunk starting at
/// `origin`.
///
/// # Panics
///
/// When `v` lies outside the chunk's columns.
fn cell_index(origin: i32, v: i32) -> usize {
  let offset = v - origin;
  let cell = offset.div_euclid(BIOME_CELL_WIDTH);
  assert!(
    (0..i32::from(CELLS_PER_SIDE)).contains(&cell),
    "column {v} lies outside the centre chunk"
  );
  usize::try_from(cell).expect("cell index is in 0..CELLS_PER_SIDE")
}

/// The columns at Chebyshev distance `radius` from the origin.
fn ring(radius: i32) -> Vec<(i32, i32)> {
  if radius == 0 {
    return vec![(0, 0)];
  }
  let mut out = Vec::new();
  for d in -radius..=radius {
    out.push((d, -radius));
    out.push((d, radius));
  }
  for d in (-radius + 1)..radius {
    out.push((-radius, d));
    out.push((radius, d));
  }
  out
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, BlockStateId, Content, RockKind};
  use haiku_core::{ChunkPos, DimensionId, Rng};
  use haiku_world::{ChunkStatus, World};

  use super::{ring, Generator};
  use crate::terrain_shaper::SEA_LEVEL;

  /// A generator for `seed` over the shared catalog.
  fn generator(seed: i64) -> Generator {
    Generator::new(seed, Content::get())
  }

  #[test]
  fn terrain_is_the_same_on_every_call() {
    let g = generator(7);
    let pos = ChunkPos::new(3, -2);
    let first = g.generate_terrain(pos);
    assert_eq!(first.status, ChunkStatus::Terrain);
    assert_eq!(first, g.generate_terrain(pos));
  }

  #[test]
  fn r391_the_end_generator_builds_the_end_islands() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, 7, c);
    assert_eq!(g.dimension(), DimensionId::End);
    let pos = ChunkPos::new(0, 0);
    let chunk = g.generate_terrain(pos);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    assert_eq!(chunk.block(8, 64, 8), stone);
    assert_ne!(chunk, generator(7).generate_terrain(pos));
  }

  #[test]
  #[should_panic(expected = "biome_at is not built for the End")]
  fn r391_the_end_biomes_are_refused_not_read_from_the_overworld() {
    let g = Generator::for_dimension(DimensionId::End, 7, Content::get());
    g.biome_at(0, 0, 0);
  }

  #[test]
  fn r391_the_end_decorate_places_no_overworld_features() {
    let c = Content::get();
    let g = Generator::for_dimension(DimensionId::End, 7, c);
    let mut world =
      World::new_in(DimensionId::End.dimension_type(), 7, Rng::new(7), c);
    for dx in -1..=1 {
      for dz in -1..=1 {
        world.insert_chunk(g.generate_terrain(ChunkPos::new(dx, dz)));
      }
    }
    let centre = ChunkPos::new(0, 0);
    let mut region = world.take_region(centre).expect("region is loaded");
    g.decorate(&mut region);
    world.put_region(region);
    let decorated = world.chunk(centre).expect("centre is loaded");
    assert_eq!(decorated.status, ChunkStatus::Decorated);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::EndStone));
    let bedrock = c.blocks.default_state(BlockKind::Bedrock);
    let portal = c.blocks.default_state(BlockKind::EndPortal);
    for y in 0..256 {
      for lz in 0..16 {
        for lx in 0..16 {
          let b = decorated.block(lx, y, lz);
          // R538: and the cells of the exit portal.
          let exit = b == bedrock || b == portal;
          let plain = b == BlockStateId::AIR || b == stone || exit;
          assert!(plain, "a feature block at {lx}, {y}, {lz}");
        }
      }
    }
  }

  #[test]
  fn r522_the_sea_reaches_the_sea_floor() {
    // The owner saw hostile mobs appear "in the ocean" (2026-12-04). A
    // probe of seed 1 around the origin found the cause: the water stopped
    // at about y 49 and a layer of air lay between it and the floor at y
    // 43 to 45. From the top of a column down to its first block that is
    // neither air nor water, no position at or below sea level may be air.
    let c = Content::get();
    let g = generator(1);
    let air = BlockStateId::AIR;
    let water = c.blocks.default_state(BlockKind::Water);
    let mut deep_columns = 0;
    for cx in -3..=2 {
      for cz in -3..=2 {
        let chunk = g.generate_terrain(ChunkPos::new(cx, cz));
        for lz in 0..16 {
          for lx in 0..16 {
            let mut depth = 0;
            for y in (-64..=SEA_LEVEL).rev() {
              let b = chunk.block(lx, y, lz);
              if b == water {
                depth += 1;
                continue;
              }
              assert_ne!(
                b, air,
                "air under the sea at chunk {cx}, {cz}, column {lx}, {lz}, \
                 y {y}, with {depth} water above"
              );
              break;
            }
            deep_columns += u32::from(depth >= 14);
          }
        }
      }
    }
    // The area is ocean, so the test looked at real sea: seed 1 has more
    // than a thousand columns here with 14 or more blocks of water.
    assert!(deep_columns > 1000, "only {deep_columns} deep columns");
  }

  #[test]
  fn spawn_is_above_sea_level() {
    let spawn = generator(7).find_spawn();
    assert!(spawn.y > SEA_LEVEL, "spawn {spawn:?} is under water");
  }

  #[test]
  fn spawn_is_found_past_the_old_radius() {
    // The radius before R117, which left some seeds without a spawn.
    const OLD_RADIUS: i32 = 256;
    // Seed 10 is the known seed with no dry land within OLD_RADIUS.
    let seed: i64 = 10;
    assert!(
      generator(seed).spawn_within(OLD_RADIUS).is_none(),
      "seed {seed} has dry land within {OLD_RADIUS} blocks"
    );
    let spawn = generator(seed).find_spawn();
    assert!(spawn.y > SEA_LEVEL, "spawn {spawn:?} is under water");
    let reach = spawn.x.abs().max(spawn.z.abs());
    assert!(reach > OLD_RADIUS, "seed {seed}: spawn {spawn:?} is near");
  }

  #[test]
  fn biome_ignores_height() {
    let g = generator(11);
    assert_eq!(g.biome_at(40, 0, -9), g.biome_at(40, 200, -9));
  }

  #[test]
  fn rings_hold_each_column_once() {
    let cells = ring(2);
    assert_eq!(cells.len(), 16);
    assert!(cells.iter().all(|&(x, z)| x.abs().max(z.abs()) == 2));
  }
}
