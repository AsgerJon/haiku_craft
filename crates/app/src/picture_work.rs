//! PictureWork: one task of the thread of the world pictures (R606).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use haiku_game::write_world_picture;
use haiku_render::{
  decode_world_picture, encode_world_picture, PackImage, WorldShot,
};

use crate::picture_news::{PictureNews, PictureStamp};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The most bytes of a file that is read as the picture of a world.
/// APPROX: our own bound. The game writes some 80,000 at most.
const MAX_FILE_BYTES: u64 = 1 << 24;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A picture of a world to read or to write.
///
/// A failure of either ends nothing: it is told on standard error, and the
/// list shows the default picture or the one of before.
#[derive(Debug)]
pub enum PictureWork {
  /// Read the picture of a world for the list.
  Read {
    /// The folder of the world.
    folder: String,
    /// The file of the picture, which need not be there.
    file: PathBuf,
    /// The stamp of the picture that the list has, if it has one.
    seen: Option<PictureStamp>,
  },
  /// Make the picture of a world and write it.
  Write {
    /// The file of the picture.
    file: PathBuf,
    /// The world of the frame that the picture is made of.
    shot: WorldShot,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PictureWork {
  /// Does the task. Returns what the list has to know, or None when it has
  /// it already. A picture that is written is not told: the list looks for
  /// it when it opens.
  pub fn run(self) -> Option<PictureNews> {
    match self {
      PictureWork::Read { folder, file, seen } => {
        let stamp = stamp_of(&file).unwrap_or_else(|error| {
          tell(&file, "read", &error.to_string());
          None
        });
        if stamp == seen {
          return None;
        }
        let picture = stamp.and_then(|stamp| match read(&file, stamp) {
          Ok(picture) => Some((stamp, picture)),
          Err(reason) => {
            tell(&file, "read", &reason);
            None
          }
        });
        Some(PictureNews { folder, picture })
      }
      PictureWork::Write { file, shot } => {
        if let Err(reason) = write(&file, shot) {
          tell(&file, "written", &reason);
        }
        None
      }
    }
  }
}

/// Says on standard error that the picture `file` was not read or written,
/// which is `what`, and why.
fn tell(file: &Path, what: &str, reason: &str) {
  let file = file.display();
  eprintln!("haiku_craft: the picture {file} was not {what}: {reason}");
}

/// The stamp of `file`, or None when there is no such file.
///
/// # Errors
///
/// When the file system does not tell it.
fn stamp_of(file: &Path) -> io::Result<Option<PictureStamp>> {
  match fs::metadata(file) {
    Ok(data) => Ok(Some((data.modified()?, data.len()))),
    Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
    Err(error) => Err(error),
  }
}

/// The picture in `file`, whose stamp is given.
///
/// # Errors
///
/// The reason, when the file is too large, is not read, or holds no
/// picture.
fn read(
  file: &Path,
  (_, length): PictureStamp,
) -> Result<PackImage, String> {
  if length > MAX_FILE_BYTES {
    return Err(format!(
      "it has {length} bytes, more than {MAX_FILE_BYTES}"
    ));
  }
  let bytes = fs::read(file).map_err(|error| error.to_string())?;
  let name = file.display().to_string();
  decode_world_picture(&name, &bytes).map_err(|error| error.to_string())
}

/// Makes the picture of `shot` and writes it to `file`.
///
/// # Errors
///
/// The reason, when the GPU does not give the frame, or the file is not
/// written.
fn write(file: &Path, shot: WorldShot) -> Result<(), String> {
  let picture = shot.picture().map_err(|error| error.to_string())?;
  let bytes =
    encode_world_picture(&picture).map_err(|error| error.to_string())?;
  write_world_picture(file, &bytes).map_err(|error| error.to_string())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_render::default_world_picture;

  /// The task to read `file` when the list has seen `seen`.
  fn reading(file: &Path, seen: Option<PictureStamp>) -> PictureWork {
    PictureWork::Read {
      folder: "a".to_string(),
      file: file.to_path_buf(),
      seen,
    }
  }

  #[test]
  fn r606_a_picture_is_read_once_and_a_bad_one_ends_nothing() {
    let name = format!("haiku_picture_work_{}.png", std::process::id());
    let file = std::env::temp_dir().join(name);
    assert!(reading(&file, None).run().is_none(), "there is none yet");
    let picture = default_world_picture();
    let bytes = encode_world_picture(&picture).expect("it is encoded");
    write_world_picture(&file, &bytes).expect("it is written");
    let news = reading(&file, None).run().expect("a picture is there");
    assert_eq!(news.folder, "a");
    let (stamp, read) = news.picture.expect("it is read");
    assert_eq!((read.width(), read.height()), (256, 144));
    assert_eq!(read.texel(0, 0), picture.texel(0, 0));
    assert!(reading(&file, Some(stamp)).run().is_none(), "the same one");
    // Another file in its place is no picture.
    fs::write(&file, b"no picture").expect("the file is written");
    let news = reading(&file, Some(stamp)).run().expect("it changed");
    assert!(news.picture.is_none());
    fs::remove_file(&file).expect("the file goes");
    let news = reading(&file, Some(stamp)).run().expect("it is gone");
    assert!(news.picture.is_none());
  }

  #[test]
  fn r606_a_huge_file_is_not_read() {
    let stamp = (std::time::SystemTime::UNIX_EPOCH, MAX_FILE_BYTES + 1);
    let refused = read(Path::new("no such file"), stamp);
    assert!(refused.is_err_and(|reason| reason.contains("more than")));
  }
}
