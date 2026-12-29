//! LandReader: saved land read beside the game, for the maps of the dream
//! (docs/aether_design.md, 10.2; R619).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::{Path, PathBuf};

use haiku_content::Content;
use haiku_core::{ChunkPos, DimensionId};
use haiku_world::Chunk;

use crate::chunk_record::ChunkRecord;
use crate::region_file::RegionFile;
use crate::region_folder::REGION_DIR;
use crate::region_pos::RegionPos;
use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Reads single chunks of a world folder, of any dimension, and changes
/// nothing in it (R619).
///
/// It writes no file and sets none aside, not even a damaged one: the loader
/// of the game does that, with its notice, when the player goes there (R54).
/// So it may run on a thread of its own beside an open `WorldSave`. A region
/// file is replaced in one step, and one that is open stays what it was, so
/// what is read is whole at any time.
#[derive(Debug)]
pub struct LandReader {
  /// The world folder.
  world: PathBuf,
  /// The catalog that the names of the blocks belong to.
  content: &'static Content,
  /// The region that was read last, and its file unless it has none. It
  /// stays open, since the chunks of a map lie in few regions.
  open: Option<((DimensionId, RegionPos), Option<RegionFile>)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl LandReader {
  /// A reader of the world folder `world`. It opens nothing yet.
  pub fn new(world: &Path, c: &'static Content) -> LandReader {
    LandReader {
      world: world.to_path_buf(),
      content: c,
      open: None,
    }
  }

  /// The chunk at `pos` of `dimension` as it was saved last, or `None` when
  /// it was never saved.
  ///
  /// # Errors
  ///
  /// `Corrupt` when the region file or the bytes of the chunk are damaged,
  /// `Codec` when they do not decode, and `Io` when the file cannot be read.
  /// Everything stays as it is on the disk.
  pub fn chunk(
    &mut self,
    dimension: DimensionId,
    pos: ChunkPos,
  ) -> Result<Option<Chunk>, SaveError> {
    let region = RegionPos::of(pos);
    let path = self
      .world
      .join(dimension.folder())
      .join(REGION_DIR)
      .join(region.file_name());
    let wanted = (dimension, region);
    if !matches!(&self.open, Some((at, _)) if *at == wanted) {
      // A damaged one is not kept, so each of its chunks says so.
      self.open = None;
      let file = RegionFile::read(&path)?;
      self.open = Some((wanted, file));
    }
    let Some((_, Some(file))) = &self.open else {
      return Ok(None);
    };
    let index = RegionFile::index_of(pos);
    let Some(bytes) = file.payload(index)? else {
      return Ok(None);
    };
    let corrupt = |reason: String| SaveError::Corrupt {
      path: path.clone(),
      reason,
    };
    file.check_payload(index, &bytes).map_err(corrupt)?;
    let chunk = ChunkRecord::from_bytes(pos, bytes)
      .decode(0, self.content)
      .map_err(|source| SaveError::codec(&path, source))?
      .chunk;
    if chunk.pos != pos {
      return Err(corrupt(format!(
        "the record of {pos:?} holds the chunk {:?}",
        chunk.pos
      )));
    }
    Ok(Some(chunk))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::chunk_capture::ChunkCapture;
  use crate::level_data::LevelData;
  use crate::save_layout::SaveLayout;
  use crate::world_save::WorldSave;
  use haiku_content::{Biome, BlockKind, DyeColor, RockKind};
  use haiku_core::{BlockPos, DimensionHeights, Rng};
  use haiku_player::GameMode;
  use haiku_world::{Clock, Difficulty, GameRules, LandMap, Weather};
  use std::collections::BTreeMap;
  use std::fs;
  use std::time::SystemTime;

  /// The bed of the Overworld that is saved. Its map meets four regions.
  const BED: BlockPos = BlockPos::new(3, 64, -2);

  /// The anchor of the Nether that is saved, under its roof.
  const ANCHOR: BlockPos = BlockPos::new(700, 41, 20);

  /// A fresh scratch root for one test.
  fn root(name: &str) -> PathBuf {
    let root = std::env::temp_dir()
      .join(format!("haiku_land_reader_{}_{name}", std::process::id()));
    if root.exists() {
      fs::remove_dir_all(&root).expect("clears an old test root");
    }
    fs::create_dir_all(&root).expect("creates the test root");
    root
  }

  fn level() -> LevelData {
    LevelData {
      world_name: "Land".to_string(),
      seed: 7,
      game_time: 0,
      clock: Clock::new(),
      weather: Weather::new(&mut Rng::new(3)),
      spawn: BlockPos::new(0, 80, 0),
      spawn_angle: 0.0,
      default_game_mode: GameMode::Survival,
      difficulty: Difficulty::Normal,
      difficulty_locked: false,
      commands_allowed: false,
      rules: GameRules::new(),
      last_played_ms: 0,
      created_ms: None,
      version_history: Vec::new(),
      dimension: DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: crate::StrongholdRecord::new(),
      end: crate::EndRecord::default(),
      dream: crate::DreamRecord::default(),
      world_type: haiku_world::WorldType::Normal,
      dragon: haiku_core::DragonRecord::default(),
    }
  }

  /// The land of a map round `at`: a floor of `floor` right under it, a roof
  /// when there is one, and `mark` in the cell itself.
  fn land(
    at: BlockPos,
    heights: DimensionHeights,
    layers: &[(i32, BlockKind)],
    mark: BlockKind,
  ) -> Vec<Chunk> {
    let c = Content::get();
    let mut chunks = Vec::new();
    for pos in LandMap::chunks(at) {
      let mut chunk = Chunk::new(pos, heights);
      for lz in 0..16 {
        for lx in 0..16 {
          for &(y, kind) in layers {
            chunk.set_raw(lx, y, lz, c.blocks.default_state(kind), c);
          }
        }
      }
      chunk.set_biome(1, 2, Biome::Forest);
      if pos == at.chunk() {
        let lx = at.x.rem_euclid(16) as u8;
        let lz = at.z.rem_euclid(16) as u8;
        chunk.set_raw(lx, at.y, lz, c.blocks.default_state(mark), c);
      }
      chunk.dirty = false;
      chunks.push(chunk);
    }
    chunks
  }

  /// The land round `BED`.
  fn overworld() -> Vec<Chunk> {
    let layers = [(BED.y - 1, BlockKind::GrassBlock)];
    let bed = BlockKind::Bed(DyeColor::Red);
    land(BED, DimensionHeights::OVERWORLD, &layers, bed)
  }

  /// The land round `ANCHOR`. A file does not keep the logical height of a
  /// chunk, so these have the one of the dream, which is as high as the
  /// Nether and counts all of its layers (R640).
  fn nether() -> Vec<Chunk> {
    let rock = BlockKind::Rock(RockKind::Netherrack);
    let layers =
      [(ANCHOR.y - 1, rock), (60, rock), (127, BlockKind::Bedrock)];
    let anchor = BlockKind::RespawnAnchor;
    land(ANCHOR, DimensionHeights::AETHER, &layers, anchor)
  }

  /// Saves `chunks` in `dimension`, as the game does.
  fn save(world: &mut WorldSave, dimension: DimensionId, chunks: &[Chunk]) {
    world.set_dimension(dimension);
    let captures = chunks.iter().map(|chunk| ChunkCapture {
      chunk: chunk.clone(),
      block_entities: Vec::new(),
      ticks: Vec::new(),
      game_time: 0,
      entity_blob: Vec::new(),
    });
    world.save_chunks(captures.collect()).expect("saves the land");
  }

  /// A closed world under `root` with the land of both dimensions, and its
  /// folder.
  fn world(root: &Path) -> PathBuf {
    let layout = SaveLayout::new(root.join("saves"), root.join("backups"));
    let c = Content::get();
    let mut world =
      WorldSave::create(&layout, "world", &level(), c).expect("creates");
    save(&mut world, DimensionId::Overworld, &overworld());
    save(&mut world, DimensionId::Nether, &nether());
    world.close().expect("closes");
    layout.world_dir("world")
  }

  /// Every file under `folder` with its bytes and the time of its last
  /// change.
  fn files(folder: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut found = BTreeMap::new();
    for entry in fs::read_dir(folder).expect("the folder is read") {
      let path = entry.expect("the entry is read").path();
      if path.is_dir() {
        found.extend(files(&path));
        continue;
      }
      let changed = fs::metadata(&path)
        .and_then(|about| about.modified())
        .expect("the file has a time");
      found.insert(path.clone(), (fs::read(&path).expect("reads"), changed));
    }
    found
  }

  /// The region file of the chunk `pos` of the Overworld.
  fn region(folder: &Path, pos: ChunkPos) -> PathBuf {
    let regions = folder.join("overworld").join("region");
    regions.join(RegionPos::of(pos).file_name())
  }

  /// The map round `at` out of the files of `folder`. Chunks that are
  /// missing or damaged are left out.
  fn map(folder: &Path, dimension: DimensionId, at: BlockPos) -> LandMap {
    let c = Content::get();
    let mut reader = LandReader::new(folder, c);
    let roofed = dimension.dimension_type().has_ceiling;
    let mut map = LandMap::new(at, roofed);
    for pos in LandMap::chunks(at) {
      if let Ok(Some(chunk)) = reader.chunk(dimension, pos) {
        map.take(&chunk, c);
      }
    }
    map
  }

  /// The map round `at` of `chunks` that never were on a disk.
  fn drawn(at: BlockPos, roofed: bool, chunks: &[Chunk]) -> LandMap {
    let mut map = LandMap::new(at, roofed);
    for chunk in chunks {
      map.take(chunk, Content::get());
    }
    map
  }

  #[test]
  fn r619_the_reader_gives_the_land_as_it_is_and_changes_no_file() {
    let root = root("unchanged");
    let folder = world(&root);
    let before = files(&folder);
    let mut reader = LandReader::new(&folder, Content::get());
    for (dimension, chunks) in [
      (DimensionId::Overworld, overworld()),
      (DimensionId::Nether, nether()),
    ] {
      for want in chunks {
        let read = reader.chunk(dimension, want.pos).expect("it is whole");
        assert_eq!(read, Some(want));
      }
    }
    // A chunk that was never saved, in a region that is there and in one
    // that is not, and a dimension without a folder.
    let absent = ChunkPos::new(20, 20);
    let mut nothing = |dimension: DimensionId, pos: ChunkPos| {
      let read = reader.chunk(dimension, pos).expect("nothing is wrong");
      assert_eq!(read, None, "{dimension:?} {pos:?}");
    };
    nothing(DimensionId::Overworld, absent);
    nothing(DimensionId::Overworld, ChunkPos::new(900, 900));
    nothing(DimensionId::End, absent);
    assert_eq!(files(&folder), before, "the reader changed a file");
    fs::remove_dir_all(&root).expect("removes the test root");
  }

  #[test]
  fn r619_a_map_from_the_disk_is_that_of_the_land() {
    let root = root("map");
    let folder = world(&root);
    let above = map(&folder, DimensionId::Overworld, BED);
    assert_eq!(above, drawn(BED, false, &overworld()));
    let under = map(&folder, DimensionId::Nether, ANCHOR);
    assert_eq!(under, drawn(ANCHOR, true, &nether()));
    let blocks = &Content::get().blocks;
    let kind = |map: &LandMap| map.mark().map(|state| blocks.kind_of(state));
    assert_eq!(kind(&above), Some(BlockKind::Bed(DyeColor::Red)));
    assert_eq!(kind(&under), Some(BlockKind::RespawnAnchor));
    fs::remove_dir_all(&root).expect("removes the test root");
  }

  #[test]
  fn r619_damaged_land_is_told_and_left_where_it_is() {
    let root = root("damaged");
    let folder = world(&root);
    // The last byte of the file belongs to its last chunk. The other region
    // loses its head, and with it all its chunks.
    let (own, south) = (BED.chunk(), ChunkPos::new(0, 0));
    let chunk_hurt = region(&folder, own);
    let mut image = fs::read(&chunk_hurt).expect("reads");
    let last = image.len() - 1;
    image[last] ^= 0xff;
    fs::write(&chunk_hurt, &image).expect("writes the damage");
    let head_hurt = region(&folder, south);
    fs::write(&head_hurt, b"garbage").expect("writes the damage");
    assert_ne!(chunk_hurt, head_hurt);

    let before = files(&folder);
    let mut reader = LandReader::new(&folder, Content::get());
    assert!(reader.chunk(DimensionId::Overworld, own).is_ok());
    let hurt = LandMap::chunks(BED)
      .into_iter()
      .filter(|pos| RegionPos::of(*pos) == RegionPos::of(own))
      .max_by_key(|pos| RegionFile::index_of(*pos))
      .expect("the region holds land of the map");
    for pos in [hurt, south, south] {
      let read = reader.chunk(DimensionId::Overworld, pos);
      assert!(
        matches!(read, Err(SaveError::Corrupt { .. })),
        "{pos:?}: {read:?}"
      );
    }
    let seen = map(&folder, DimensionId::Overworld, BED);
    assert!(seen.mark().is_some(), "the chunk of the bed is whole");
    assert!(seen.top(0, 0).is_some());
    assert_eq!(seen.top(0, 20), None, "land of the lost region");
    assert_eq!(files(&folder), before, "damage is not set aside here");
    fs::remove_dir_all(&root).expect("removes the test root");
  }
}
