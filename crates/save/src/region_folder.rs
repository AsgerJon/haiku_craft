//! RegionFolder: the region files of one dimension (Spec 11.5.2).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use haiku_core::DimensionId;

use crate::atomic_write::make_dir;
use crate::region_file::RegionFile;
use crate::region_pos::RegionPos;
use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The folder of region files under a dimension's folder (architecture
/// section 7). The dimension folders are `DimensionId::folder` (R249).
pub(crate) const REGION_DIR: &str = "region";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The folder of the region files of one dimension of a world.
///
/// The main thread reads the files and the save thread writes them
/// (R585). A write replaces a file in one step, and an open file stays
/// what it was, so a read needs no lock. Setting a damaged file aside
/// does: `gate` makes the look at a file and its renaming one step, so
/// that no thread moves away the good file that the other put in place
/// of a damaged one.
#[derive(Debug)]
pub(crate) struct RegionFolder {
  dir: PathBuf,
  gate: Arc<Mutex<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RegionFolder {
  /// The region folder of `dimension` under the world folder `world`.
  /// Every user of a world shares one `gate`.
  pub(crate) fn of(
    world: &Path,
    dimension: DimensionId,
    gate: &Arc<Mutex<()>>,
  ) -> RegionFolder {
    RegionFolder {
      dir: world.join(dimension.folder()).join(REGION_DIR),
      gate: Arc::clone(gate),
    }
  }

  /// Creates the folder unless it is there.
  ///
  /// # Errors
  ///
  /// `Io` when the folder cannot be created.
  pub(crate) fn make(&self) -> Result<(), SaveError> {
    make_dir(&self.dir)
  }

  /// The path of the file of `region`.
  pub(crate) fn file(&self, region: RegionPos) -> PathBuf {
    self.dir.join(region.file_name())
  }

  /// Opens the region file at `path`. A damaged one is set aside, with a
  /// notice, and reads as `None`, so its chunks load as missing (R54).
  ///
  /// # Errors
  ///
  /// `Io` for read failures and for a failed rename.
  ///
  /// # Panics
  ///
  /// When the other thread panicked at this same step.
  pub(crate) fn open(
    &self,
    path: &Path,
    notices: &mut Vec<String>,
  ) -> Result<Option<RegionFile>, SaveError> {
    let _step = self
      .gate
      .lock()
      .expect("no thread panics while it opens a region file");
    match RegionFile::read(path) {
      Ok(region) => Ok(region),
      Err(SaveError::Corrupt { path: bad, reason }) => {
        let kept = RegionFile::set_aside(&bad)?;
        notices.push(format!(
          "region {} was damaged ({reason}); moved to {}",
          bad.display(),
          kept.display()
        ));
        Ok(None)
      }
      Err(e) => Err(e),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
