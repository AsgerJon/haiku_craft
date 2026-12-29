//! SaveWorker: the work of the save thread (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use haiku_content::Content;
use haiku_core::DimensionId;

use crate::atomic_write::{make_dir, write_keeping_old};
use crate::chunk_record::ChunkRecord;
use crate::file_header::{seal_payload, MAGIC_LEVEL, MAGIC_PLAYER};
use crate::region_file::RegionFile;
use crate::region_folder::RegionFolder;
use crate::region_pos::RegionPos;
use crate::save_error::SaveError;
use crate::save_job::SaveJob;
use crate::save_layout::LEVEL_FILE;
use crate::save_reply::SaveReply;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of player files (architecture section 7).
pub(crate) const PLAYER_DIR: &str = "players";

/// The player file of the single player (architecture section 7).
pub(crate) const PLAYER_FILE: &str = "player.dat";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of the save thread, the only writer of a world's level,
/// player and region files while the world is open (R585).
///
/// It encodes each chunk as it comes and holds the records until a
/// `Write`, so that every region file is written once for a whole save.
#[derive(Debug)]
pub(crate) struct SaveWorker {
  /// The world folder.
  dir: PathBuf,
  content: &'static Content,
  /// The gate that `RegionFolder` asks for.
  gate: Arc<Mutex<()>>,
  /// The records that wait for the next `Write`, by chunk `(x, z)`.
  held: BTreeMap<(i32, i32), ChunkRecord>,
  /// Whether a job was refused and no `Resume` came since.
  refused: bool,
}

/// Records to write, as `(chunk index, payload)` pairs grouped by the
/// region they belong to, keyed by region `(x, z)`.
type RegionBatch<'a> = BTreeMap<(i32, i32), Vec<(usize, &'a [u8])>>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl SaveWorker {
  /// A worker for the world folder `dir`, with nothing held.
  pub(crate) fn new(
    dir: PathBuf,
    content: &'static Content,
    gate: Arc<Mutex<()>>,
  ) -> SaveWorker {
    SaveWorker {
      dir,
      content,
      gate,
      held: BTreeMap::new(),
      refused: false,
    }
  }

  /// Does the numbered jobs in their order, until their sender is gone
  /// and the last one is done.
  ///
  /// # Panics
  ///
  /// When a chunk breaks an invariant of `ChunkRecord::capture`, when
  /// the system clock is before 1970 or after 2106, or when nobody takes
  /// the replies.
  pub(crate) fn run(
    mut self,
    jobs: &Receiver<(u64, SaveJob)>,
    replies: &Sender<SaveReply>,
  ) {
    for (number, job) in jobs {
      if matches!(job, SaveJob::Resume) {
        self.refused = false;
      }
      if self.refused {
        continue;
      }
      let mut notices = Vec::new();
      let result = self.work(job, &mut notices);
      if result.is_err() {
        // The main thread sends these again, or newer ones (R572).
        self.refused = true;
        self.held.clear();
      }
      replies
        .send(SaveReply {
          job: number,
          notices,
          result,
        })
        .expect("the open save takes the replies of its thread");
    }
  }

  /// Does one job and returns the number of chunk records it wrote.
  ///
  /// # Errors
  ///
  /// `Io` when a file cannot be read or written, and `Corrupt` when an
  /// entry of a region file points outside it.
  fn work(
    &mut self,
    job: SaveJob,
    notices: &mut Vec<String>,
  ) -> Result<usize, SaveError> {
    match job {
      SaveJob::Chunk(capture) => {
        let record = capture.encode(self.content);
        self.held.insert((record.pos.x, record.pos.z), record);
      }
      SaveJob::Write(dimension) => {
        return self.write_held(dimension, notices);
      }
      SaveJob::Level(payload) => {
        let image = seal_payload(MAGIC_LEVEL, &payload);
        write_keeping_old(&self.dir.join(LEVEL_FILE), &image)?;
      }
      SaveJob::Player(payload) => {
        let folder = self.dir.join(PLAYER_DIR);
        make_dir(&folder)?;
        let image = seal_payload(MAGIC_PLAYER, &payload);
        write_keeping_old(&folder.join(PLAYER_FILE), &image)?;
      }
      SaveJob::Resume => {}
    }
    Ok(0)
  }

  /// Writes the held records into the region files of `dimension`, one
  /// rewrite for each region, and returns how many there were. They are
  /// held no more, whatever comes of it.
  ///
  /// # Errors
  ///
  /// As `work`. Regions already written stay written.
  fn write_held(
    &mut self,
    dimension: DimensionId,
    notices: &mut Vec<String>,
  ) -> Result<usize, SaveError> {
    let held = std::mem::take(&mut self.held);
    let mut regions: RegionBatch<'_> = BTreeMap::new();
    for record in held.values() {
      let region = RegionPos::of(record.pos);
      regions
        .entry((region.x, region.z))
        .or_default()
        .push((RegionFile::index_of(record.pos), record.payload()));
    }
    let folder = RegionFolder::of(&self.dir, dimension, &self.gate);
    let written = now_secs();
    for ((x, z), fresh) in regions {
      folder.make()?;
      let file = folder.file(RegionPos { x, z });
      let existing = folder.open(&file, notices)?;
      RegionFile::write(&file, existing.as_ref(), &fresh, written)?;
    }
    Ok(held.len())
  }
}

/// The current Unix time in whole seconds, as region slots record it.
///
/// # Panics
///
/// When the system clock is before 1970 or after 2106.
fn now_secs() -> u32 {
  let secs = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("the system clock is after 1970")
    .as_secs();
  u32::try_from(secs).expect("the time fits in a u32 until 2106")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
