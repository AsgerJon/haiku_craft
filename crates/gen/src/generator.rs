//! Generator: the chunk generation entry point.
//!
//! Contract: docs/architecture.md section 3.4.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;
use std::sync::Arc;

use haiku_content::{
  Biome, BlockKind, BlockStateId, Content, FluidKind, RockKind, WoodType,
};
use haiku_core::{
  BlockPos, ChunkPos, DimensionHeights, DimensionId, Rng, CHUNK_WIDTH,
  DOCKS_FROM_CHUNK,
};
use haiku_world::{
  Chunk, ChunkRegion, ChunkStatus, World, WorldType,
};

use crate::aether_plan::AetherPlan;
use crate::aquifer::Aquifer;
use crate::biome_source::BiomeSource;
use crate::cell_box::CellBox;
use crate::climate_sample::ClimateSample;
use crate::end_ship::EndShip;
use crate::end_terrain::EndTerrain;
use crate::feature_step::FeatureStep;
use crate::flat_land::FlatLand;
use crate::great_ship::{GreatShip, HARBOUR_SHIP};
use crate::harbour::Harbour;
use crate::harbour_plan::HarbourPlan;
use crate::harbour_town::HarbourTown;
use crate::lake::lakes_near;
use crate::monster_room::MonsterRoom;
use crate::nether_features::decorate_nether;
use crate::nether_terrain::NetherTerrain;
use crate::noise_router::NoiseRouter;
use crate::old_tower::OldTower;
use crate::plant_patch::decorate_plants;
use crate::ship_route::ShipRoute;
use crate::site_book::SiteBook;
use crate::site_fit::PLAZA_HALF;
use crate::site_lookup::SiteLookup;
use crate::stage_piece::{is_yard, StagePiece};
use crate::stage_plan::StagePlan;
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

/// The biome of all of the dream, for the green of its grass and its name
/// on the debug screen (APPROX, R616). Its animals do not come there.
const DREAM_BIOME: Biome = Biome::CherryGrove;

/// Reason given to whoever asks a superflat world for its strongholds
/// (R665).
const NO_STRONGHOLDS: &str = "a superflat world has no stronghold (R665)";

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
  /// The type of the world, which decides the land of its Overworld and
  /// whether it has strongholds (R665).
  world_type: WorldType,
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
  /// The harbour of the great End ships, found with the generator of the
  /// End, whose ships need it; `None` in the other dimensions (R600).
  harbour: Option<Harbour>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Generator {
  /// The Overworld generator of the normal world with `seed`, reading
  /// blocks from `content`.
  pub fn new(seed: i64, content: &'static Content) -> Generator {
    Generator::for_dimension(DimensionId::Overworld, seed, content)
  }

  /// The generator of `dimension` in the normal world with `seed` (R249,
  /// R391).
  pub fn for_dimension(
    dimension: DimensionId,
    seed: i64,
    content: &'static Content,
  ) -> Generator {
    Generator::for_world(WorldType::Normal, dimension, seed, content)
  }

  /// The generator of `dimension` in the world of `world_type` with `seed`
  /// (R665).
  ///
  /// The type changes the Overworld, and in the Nether only that a
  /// superflat world has no sanctuaries, as it has no strongholds.
  pub fn for_world(
    world_type: WorldType,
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
      world_type,
      nether: NetherTerrain::new(seed),
      end: EndTerrain::new(seed),
      sites: SiteBook::new(seed),
      writer: StrongholdWriter::new(content),
      harbour: (dimension == DimensionId::End).then(|| Harbour::of(seed)),
    }
  }

  /// The dimension this generator fills.
  pub fn dimension(&self) -> DimensionId {
    self.dimension
  }

  /// The flat land that this generator fills the Overworld with, or `None`
  /// in a normal world and in every other dimension (R665).
  fn flat_land(&self) -> Option<FlatLand> {
    match self.dimension {
      DimensionId::Overworld => self.world_type.flat().map(FlatLand::new),
      DimensionId::Nether | DimensionId::End | DimensionId::Aether => None,
    }
  }

  /// Whether the world has strongholds, with their sanctuaries in the
  /// Nether. A superflat world has neither, since nothing is built on its
  /// land or in it (R665).
  ///
  /// Where it is false, no chunk meets a site and none is within reach, and
  /// nobody may ask for the nearest one.
  pub fn has_strongholds(&self) -> bool {
    self.world_type.flat().is_none()
  }

  /// The catalog the generated states resolve against, for the workers
  /// that read saved chunks beside making new ones (R584).
  pub fn content(&self) -> &'static Content {
    self.content
  }

  /// The world seed, for the queries that derive structures from it
  /// without a region (R526).
  pub(crate) fn seed(&self) -> i64 {
    self.seed
  }

  /// Panics when this generator fills the End or the dream, for a read that
  /// the End does not have yet (Spec 2.13, R391) and the dream never will
  /// (R616).
  ///
  /// # Panics
  ///
  /// When `dimension` is the End or the Aether.
  fn refuse_end(&self, what: &str) {
    assert!(
      self.dimension != DimensionId::End,
      "{what} is not built for the End (Spec 2.13, R391)"
    );
    assert!(
      self.dimension != DimensionId::Aether,
      "{what} is not built for the Aether (R616)"
    );
  }

  /// The terrain of chunk `pos`, with status `Terrain` (Spec 2.12).
  ///
  /// # Panics
  ///
  /// When the catalog lacks a block state this stage writes, which
  /// `Content::build` rules out.
  pub fn generate_terrain(&self, pos: ChunkPos) -> Chunk {
    if let Some(land) = self.flat_land() {
      return land.chunk(pos, self.content);
    }
    match self.dimension {
      DimensionId::Overworld => self.overworld_terrain(pos),
      DimensionId::Nether => self.nether.generate(pos, self.content),
      DimensionId::End => {
        let mut chunk = self.end.generate(pos, self.content);
        // The harbour of the great End ships and its house (R604).
        self.harbour_plan().write(&mut chunk, self.content);
        // The town round it (R642).
        self.harbour_town().write(&mut chunk, self.content);
        chunk
      }
      DimensionId::Aether => self.dream_terrain(pos),
    }
  }

  /// The terrain of a chunk of the dream: what the plan of its island has
  /// there, and else nothing (R616).
  fn dream_terrain(&self, pos: ChunkPos) -> Chunk {
    let heights = self.dimension.dimension_type().heights;
    let mut chunk = Chunk::new(pos, heights);
    for cz in 0..CELLS_PER_SIDE {
      for cx in 0..CELLS_PER_SIDE {
        chunk.set_biome(cx, cz, DREAM_BIOME);
      }
    }
    AetherPlan.write(&mut chunk, self.content);
    chunk
  }

  /// The terrain of a chunk of the Overworld.
  ///
  /// Density decides solid and empty blocks, the aquifers fill the empty
  /// ones with water, lava, or air, and the surface rules then rewrite
  /// the stone of each column. Biome cells are set first, since the
  /// surface rules read them.
  fn overworld_terrain(&self, pos: ChunkPos) -> Chunk {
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
  /// The centre chunk ends with status `Decorated`. Writes stay inside the
  /// region.
  ///
  /// # Panics
  ///
  /// When the region does not hold the centre chunk's columns, which a
  /// region taken from the world always does.
  pub fn decorate(&self, region: &mut ChunkRegion) {
    match self.dimension {
      // Nothing lies on flat land or in it (R665).
      DimensionId::Overworld if self.flat_land().is_some() => {}
      DimensionId::Overworld => self.decorate_overworld(region),
      DimensionId::Nether => self.decorate_the_nether(region),
      DimensionId::End => self.decorate_the_end(region),
      // What the house of the dream holds (R616). No step of the land may
      // run there, and nothing here may stop the game, whatever a player
      // has done to the place.
      // The ship that passes far out lies in its docks (R617).
      DimensionId::Aether if region.center().x >= DOCKS_FROM_CHUNK => {
        GreatShip::dreamt().write_awake(region);
      }
      DimensionId::Aether => AetherPlan.record_stocks(region),
    }
    region.center_chunk_mut().status = ChunkStatus::Decorated;
  }

  /// The decoration of a chunk of the Nether.
  fn decorate_the_nether(&self, region: &mut ChunkRegion) {
    let biome = |at: BlockPos| Some(self.biome_at(at.x, at.y, at.z));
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
  }

  /// The decoration of a chunk of the End.
  ///
  /// The End's features are not built (R391 gap: chorus, End City,
  /// gateways). The overworld steps must not run on End Stone, so the
  /// centre chunk is marked decorated with nothing placed. New land has
  /// none of the small ships of R567: the great End ships have taken
  /// their place, which lie in the docks, where no land is made (R600,
  /// R605). East of all docks lies the yard with the pieces of the stage of
  /// the dragon, so it is asked for first (R643).
  fn decorate_the_end(&self, region: &mut ChunkRegion) {
    if is_yard(region.center()) {
      StagePiece::decorate(region);
    } else if region.center().x >= DOCKS_FROM_CHUNK {
      GreatShip::decorate(region, self.seed, &self.harbour());
    } else {
      // What the house at the harbour holds (R604), and the town (R642).
      self.harbour_plan().record_stocks(region);
      self.harbour_town().record_stocks(region);
    }
  }

  /// The decoration of a chunk of the Overworld: the steps in the order of
  /// the spec.
  fn decorate_overworld(&self, region: &mut ChunkRegion) {
    // The biome of any column, for the candidates of the start stage. The
    // chunks hold the same biome, so a candidate beyond the region is read
    // as the world reads it (R357).
    let biome = |at: BlockPos| Some(self.biome_at(at.x, at.y, at.z));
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
    let ground =
      |x: i32, z: i32| self.shaper.preliminary_surface(&self.router, x, z);
    // The lava lakes are drawn before any step writes too, from the land as
    // the terrain makes it: the steps write them, and what grows here keeps
    // out of what they change in the chunks beside this one (R657).
    let land = |x: i32, z: i32| self.shaper.land_surface(&self.router, x, z);
    let lakes = lakes_near(self.seed, centre, &ground, &land);
    let vegetal = |region: &mut ChunkRegion, seed: i64| {
      let centre = region.center();
      let mut rng = Rng::for_chunk(seed, VEGETAL_SALT, centre);
      let grass = self.router.grass(
        centre.min_block_x() + CHUNK_WIDTH / 2,
        centre.min_block_z() + CHUNK_WIDTH / 2,
      );
      // Nothing grows on a stronghold's plaza, and no canopy overhangs
      // it, whichever chunk the tree or plant comes from (R531).
      let mut keep = self.plaza_columns_near(region.center());
      for lake in &lakes {
        keep.extend(lake.columns_beside(region.center()));
      }
      decorate_trees(region, &mut rng, &keep);
      decorate_plants(region, grass, &mut rng, &keep);
    };
    // The starts are fixed from the raw ground before any step writes, so
    // every chunk a footprint reaches derives the same start (R351).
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
        &lakes,
        &fluid,
      );
    }
    // The stronghold is built last, over caves, lakes, ores and every
    // other structure (R531, design 14.3).
    self.build_strongholds(region);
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
    if self.dimension == DimensionId::Aether {
      return DREAM_BIOME;
    }
    self.refuse_end("biome_at");
    if let Some(preset) = self.world_type.flat() {
      return preset.biome;
    }
    self.biome_of_column(x, z)
  }

  /// The climate at a block position, for the F3 overlay (Spec 2.5.1).
  ///
  /// # Panics
  ///
  /// When this generator fills the End, whose climate is not built (R391),
  /// or the dream (R616) or flat land (R665), which have none.
  pub fn climate_at(&self, x: i32, y: i32, z: i32) -> ClimateSample {
    self.refuse_end("climate_at");
    assert!(
      self.flat_land().is_none(),
      "climate_at is not built for a superflat world (R665)"
    );
    self.router.climate(BlockPos::new(x, y, z))
  }

  /// A standing position on dry land near the origin (architecture 3.4).
  ///
  /// The search walks outward in square rings and takes the first column
  /// whose surface lies above sea level. The result is the air block
  /// over that surface. On flat land it is the one over the origin (R665).
  ///
  /// # Panics
  ///
  /// When no dry column lies within `SPAWN_SEARCH_RADIUS` of the origin,
  /// or when this generator fills the End (R391) or the dream (R616).
  pub fn find_spawn(&self) -> BlockPos {
    self.refuse_end("find_spawn");
    if let Some(land) = self.flat_land() {
      return land.spawn();
    }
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
  ///
  /// What is the same at every height, the warped position and the terms of
  /// the climate, is worked out once for the column and not for each block
  /// (R657): the land is the same to the bit.
  fn shape_column(&self, chunk: &mut Chunk, lx: u8, lz: u8) {
    let heights = DimensionHeights::OVERWORLD;
    let x = chunk.pos.min_block_x() + i32::from(lx);
    let z = chunk.pos.min_block_z() + i32::from(lz);
    let column = self.router.column_climate(x, z);
    let jagged = self.router.jagged(x, z);
    let terms = self.shaper.column_terms(&column, jagged);
    let warped = self.router.warped(x, z);
    let surface = self.shaper.preliminary_surface(&self.router, x, z);
    let mut open_to_sky = true;
    for y in (heights.min_y..=heights.max_y()).rev() {
      let at = BlockPos::new(x, y, z);
      let base = self.router.base_noise_in(warped, y);
      let density = self.shaper.density_in(y, terms, base);
      let kind = if self.bedrock_at(at) {
        Some(BlockKind::Bedrock)
      } else if density > 0.0 {
        Some(BlockKind::Rock(RockKind::Stone))
      } else if open_to_sky {
        fluid_block(Aquifer::global_fluid(y))
      } else {
        self.empty_kind(at, &column.clone().with_height(y), surface)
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
  ///
  /// # Panics
  ///
  /// When the world has no strongholds (`has_strongholds`; R665).
  pub fn stronghold_site_nearest(&self, x: i32, z: i32) -> StrongholdSite {
    assert!(self.has_strongholds(), "{NO_STRONGHOLDS}");
    self
      .sites
      .nearest((x, z), false, &|a, b| self.fit_surface(a, b))
  }

  /// The stronghold site nearest to the column `(x, z)` when its plan may
  /// lie within `reach` cells of it, without a wait for a fit (R611). With
  /// `nether` the column is one of the Nether and the plan is the
  /// sanctuary.
  ///
  /// Whoever gets `Unfitted` calls `stronghold_site_nearest`, or
  /// `sanctuary_site_nearest` in the Nether, on another thread and asks
  /// again.
  pub fn stronghold_site_within(
    &self,
    (x, z): (i32, i32),
    nether: bool,
    reach: i32,
  ) -> SiteLookup {
    if !self.has_strongholds() {
      return SiteLookup::Nothing;
    }
    self
      .sites
      .within((x, z), nether, reach, &|a, b| self.fit_surface(a, b))
  }

  /// The stronghold sites whose plan boxes meet the columns of `chunk`.
  pub fn stronghold_sites_meeting(
    &self,
    chunk: ChunkPos,
  ) -> Vec<StrongholdSite> {
    if !self.has_strongholds() {
      return Vec::new();
    }
    self
      .sites
      .meeting(chunk, false, &|a, b| self.fit_surface(a, b))
  }

  /// The plan of the stronghold at `site`, or of its sanctuary with
  /// `nether`, when it was built already. A plan takes some 90 ms, which no
  /// tick has (R611).
  pub fn kept_plan(
    &self,
    site: &StrongholdSite,
    nether: bool,
  ) -> Option<Arc<StrongholdPlan>> {
    self.sites.kept_plan(site, nether)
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
  ///
  /// # Panics
  ///
  /// When the world has no strongholds (`has_strongholds`; R665).
  pub fn sanctuary_site_nearest(&self, x: i32, z: i32) -> StrongholdSite {
    assert!(self.has_strongholds(), "{NO_STRONGHOLDS}");
    self
      .sites
      .nearest((x, z), true, &|a, b| self.fit_surface(a, b))
  }

  /// The sites whose sanctuary plan boxes meet the Nether columns of
  /// `chunk`.
  pub fn sanctuaries_meeting(&self, chunk: ChunkPos) -> Vec<StrongholdSite> {
    if !self.has_strongholds() {
      return Vec::new();
    }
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

  /// Whether the tower of a stronghold stands in `chunk` as it was before
  /// R627, so that it is to be raised: `old_tower.rs` says how the cells
  /// tell. The chunk is one of the Overworld that was read from the save.
  /// Bare terrain has no tower yet and gets the tall one.
  pub fn has_old_tower(&self, chunk: &Chunk) -> bool {
    chunk.status != ChunkStatus::Terrain
      && self
        .stronghold_sites_meeting(chunk.pos)
        .iter()
        .any(|site| {
          let plan = self.stronghold_plan(site);
          let old = self.old_tower(&plan);
          old.stands_in(chunk)
        })
  }

  /// The cells of `chunk`, or of the part of it in `within`, that change
  /// when its part of an old tower is raised, each with its new block
  /// (R627). To be asked for a chunk that `has_old_tower` names.
  pub fn raised_tower(
    &self,
    chunk: &Chunk,
    within: Option<&CellBox>,
  ) -> Vec<(BlockPos, BlockStateId)> {
    self
      .stronghold_sites_meeting(chunk.pos)
      .iter()
      .flat_map(|site| {
        let plan = self.stronghold_plan(site);
        let old = self.old_tower(&plan);
        old.raised(chunk, within)
      })
      .collect()
  }

  /// The tower that the stronghold of `plan` had before R627.
  fn old_tower<'a>(&'a self, plan: &'a StrongholdPlan) -> OldTower<'a> {
    OldTower::of(plan, self.writer.blocks(), self.content)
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
  /// The small End ship whose mooring lies nearest to column (`x`, `z`)
  /// (R567). It stands only in land that was made before R605. `None` when
  /// this generator does not fill the End, which alone has ships, or when
  /// no ship lies within the reach of the search (see `EndShip::nearest`).
  pub fn end_ship_nearest(&self, x: i32, z: i32) -> Option<EndShip> {
    if self.dimension != DimensionId::End {
      return None;
    }
    EndShip::nearest(self.seed, x, z)
  }

  /// The small End ships whose boxes have a column in `chunk` (R567). They
  /// stand only in land that was made before R605. Empty when this
  /// generator does not fill the End, which alone has ships.
  pub fn end_ships_meeting(&self, chunk: ChunkPos) -> Vec<EndShip> {
    if self.dimension != DimensionId::End {
      return Vec::new();
    }
    EndShip::meeting(self.seed, chunk)
  }
}

// The great End ships and their harbour (R600). All of these find nothing
// when this generator does not fill the End, but for the harbour and the
// stage over it, which are functions of the seed.
impl Generator {
  /// The site of the harbour to which every great End ship sails.
  pub fn harbour(&self) -> Harbour {
    self.harbour.unwrap_or_else(|| Harbour::of(self.seed))
  }

  /// The stage of the dragon, which hangs over the harbour (R643).
  pub fn stage_plan(&self) -> StagePlan {
    StagePlan::over(&self.harbour())
  }

  /// The great End ship of the group `id`, or `None` when that group holds
  /// none. `HARBOUR_SHIP` is that of the harbour itself (R642).
  pub fn great_ship(&self, id: ChunkPos) -> Option<GreatShip> {
    if self.dimension != DimensionId::End {
      return None;
    }
    if id == HARBOUR_SHIP {
      return Some(GreatShip::of_harbour(&self.harbour()));
    }
    GreatShip::in_group(self.seed, &self.harbour(), id)
  }

  /// The great End ships whose hull or pier, as seen at the pier, lies
  /// within `reach` chunks of the land chunk `land`, by id.
  pub fn great_ships_near(
    &self,
    land: ChunkPos,
    reach: i32,
  ) -> Vec<GreatShip> {
    if self.dimension != DimensionId::End {
      return Vec::new();
    }
    GreatShip::near(self.seed, &self.harbour(), land, reach)
  }

  /// The great End ship whose mooring lies nearest to column (`x`, `z`)
  /// and whose id `skip` does not name, among the groups within 6 of the
  /// column's own.
  pub fn great_ship_nearest(
    &self,
    x: i32,
    z: i32,
    skip: &[ChunkPos],
  ) -> Option<GreatShip> {
    if self.dimension != DimensionId::End {
      return None;
    }
    GreatShip::nearest(self.seed, &self.harbour(), (x, z), skip)
  }
}

// The harbour with its house, and the road to it (R604).
impl Generator {
  /// The harbour to which every great End ship sails, block by block: a
  /// function of the seed, as its site is.
  pub fn harbour_plan(&self) -> HarbourPlan {
    HarbourPlan::of(self.harbour())
  }

  /// The town round the harbour, block by block (R642). What it draws is not
  /// among the cells of `harbour_plan`.
  pub fn harbour_town(&self) -> HarbourTown {
    HarbourTown::of(self.harbour())
  }

  /// The way of `ship` from her pier to the harbour, and that of the ship of
  /// the harbour out of it (R642). It takes some milliseconds to find, so
  /// the caller asks once and keeps it.
  pub fn ship_route(&self, ship: &GreatShip) -> ShipRoute {
    if ship.is_of_harbour() {
      ShipRoute::outward(self.seed, &self.harbour(), ship)
    } else {
      ShipRoute::of(self.seed, &self.harbour(), ship)
    }
  }
}

// Monster rooms (R578).
impl Generator {
  /// The attempts at monster rooms of `chunk` (Spec 2.11, L884; R578).
  ///
  /// These are places to look at, not rooms: a room stands only where the
  /// cell of its spawner holds a Spawner block. Empty when this generator
  /// does not fill the Overworld, which alone has such rooms, and on flat
  /// land, which has none (R665). It reads no block and no noise, only
  /// three random numbers for each attempt.
  pub fn monster_rooms_tried(&self, chunk: ChunkPos) -> Vec<MonsterRoom> {
    let rooms = self.dimension == DimensionId::Overworld;
    if !rooms || self.flat_land().is_some() {
      return Vec::new();
    }
    MonsterRoom::attempts(self.seed, chunk)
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
  use haiku_core::{BlockPos, ChunkPos, DimensionId, Rng};
  use haiku_world::{ChunkStatus, FlatPreset, World, WorldType};

  use super::{ring, Generator};
  use crate::monster_room::MonsterRoom;
  use crate::site_lookup::SiteLookup;
  use crate::terrain_shaper::SEA_LEVEL;

  /// A generator for `seed` over the shared catalog.
  fn generator(seed: i64) -> Generator {
    Generator::new(seed, Content::get())
  }

  /// The generator of `dimension` in the superflat world of `preset`.
  fn flat(preset: FlatPreset, dimension: DimensionId) -> Generator {
    let world_type = WorldType::Flat(preset);
    Generator::for_world(world_type, dimension, 7, Content::get())
  }

  #[test]
  fn r665_nothing_is_added_to_flat_land() {
    for preset in FlatPreset::ALL {
      let g = flat(preset, DimensionId::Overworld);
      let mut world = World::new(7, Rng::new(7), Content::get());
      for dx in -1..=1 {
        for dz in -1..=1 {
          world.insert_chunk(g.generate_terrain(ChunkPos::new(dx, dz)));
        }
      }
      let centre = ChunkPos::new(0, 0);
      let mut region = world.take_region(centre).expect("nine chunks");
      let mut want = region.clone();
      want.center_chunk_mut().status = ChunkStatus::Decorated;
      g.decorate(&mut region);
      assert!(region == want, "{} was decorated", preset.name);
      assert_eq!(g.biome_at(900, 70, -4_000), preset.biome);
      assert!(g.monster_rooms_tried(centre).is_empty());
    }
  }

  #[test]
  fn r665_a_new_player_stands_on_the_top_layer() {
    for (preset, y) in
      [(FlatPreset::CLASSIC, -60), (FlatPreset::REDSTONE_READY, 56)]
    {
      let spawn = flat(preset, DimensionId::Overworld).find_spawn();
      assert_eq!(spawn, BlockPos::new(0, y, 0), "{}", preset.name);
    }
  }

  #[test]
  fn r665_a_flat_world_has_no_stronghold_and_no_sanctuary() {
    // The places are those of the normal world with the same seed.
    let normal = generator(7);
    assert!(normal.has_strongholds());
    let site = normal.stronghold_site_nearest(0, 0);
    let door = site.door();
    let (sx, sz) = site.sanctuary_axis();
    let there = BlockPos::new(sx, 0, sz).chunk();
    assert!(!normal.stronghold_sites_meeting(door.chunk()).is_empty());
    let over = flat(FlatPreset::CLASSIC, DimensionId::Overworld);
    assert!(!over.has_strongholds());
    assert!(over.stronghold_sites_meeting(door.chunk()).is_empty());
    let near = over.stronghold_site_within((door.x, door.z), false, 256);
    assert_eq!(near, SiteLookup::Nothing);
    let nether = flat(FlatPreset::CLASSIC, DimensionId::Nether);
    assert!(nether.sanctuaries_meeting(there).is_empty());
    let near = nether.stronghold_site_within((sx, sz), true, 256);
    assert_eq!(near, SiteLookup::Nothing);
  }

  #[test]
  #[should_panic(expected = "a superflat world has no stronghold")]
  fn r665_nobody_may_ask_a_flat_world_for_its_nearest_stronghold() {
    flat(FlatPreset::CLASSIC, DimensionId::Overworld)
      .stronghold_site_nearest(0, 0);
  }

  #[test]
  fn r665_the_other_dimensions_of_a_flat_world_have_their_own_land() {
    let c = Content::get();
    for dimension in
      [DimensionId::Nether, DimensionId::End, DimensionId::Aether]
    {
      let normal = Generator::for_dimension(dimension, 7, c);
      let flat = flat(FlatPreset::CLASSIC, dimension);
      for pos in [ChunkPos::new(0, 0), ChunkPos::new(-5, 3)] {
        let same =
          flat.generate_terrain(pos) == normal.generate_terrain(pos);
        assert!(same, "{dimension:?} at {pos:?}");
      }
    }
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
  fn r578_only_the_overworld_tries_monster_rooms() {
    let c = Content::get();
    let chunk = ChunkPos::new(4, -9);
    let over = generator(7).monster_rooms_tried(chunk);
    assert_eq!(over, MonsterRoom::attempts(7, chunk));
    for dimension in [
      DimensionId::Nether,
      DimensionId::End,
      DimensionId::Aether,
    ] {
      let g = Generator::for_dimension(dimension, 7, c);
      assert!(g.monster_rooms_tried(chunk).is_empty(), "{dimension:?}");
    }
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

  /// The generator of the dream.
  fn dream() -> Generator {
    Generator::for_dimension(DimensionId::Aether, 7, Content::get())
  }

  #[test]
  fn r616_the_dream_has_one_biome_and_the_lawn_in_its_middle() {
    let g = dream();
    assert_eq!(g.dimension(), DimensionId::Aether);
    assert_eq!(g.biome_at(-900, 0, 77), g.biome_at(0, 212, 0));
    let chunk = g.generate_terrain(ChunkPos::new(0, 1));
    let kinds = &Content::get().blocks;
    let path = kinds.kind_of(chunk.block(0, 212, 0));
    assert_eq!(path, BlockKind::DirtPath, "before the stairs");
    let feet = chunk.block(0, 213, 0);
    assert_eq!(feet, BlockStateId::AIR);
    assert_eq!(chunk.status, ChunkStatus::Terrain);
  }

  #[test]
  #[should_panic(expected = "find_spawn is not built for the Aether")]
  fn r616_nobody_looks_for_a_spawn_in_the_dream() {
    dream().find_spawn();
  }
}
