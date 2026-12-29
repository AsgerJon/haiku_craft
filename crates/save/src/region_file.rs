//! RegionFile: one region file on disk (Spec 11.5.2, architecture
//! section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs::{self, File, OpenOptions};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use haiku_core::{BinWriter, ChunkPos, Codec};

use crate::atomic_write::write_atomic;
use crate::file_header::{
  fnv1a64, FileHeader, CHECKSUM_LEN, HEADER_LEN, MAGIC_REGION,
};
use crate::region_pos::REGION_SIDE;
use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chunks in one region file, 32 by 32 (L5263).
const REGION_CHUNKS: usize = (REGION_SIDE as usize) * (REGION_SIDE as usize);

/// Bytes of one index entry: offset, length, written time, and checksum
/// (architecture section 7).
const ENTRY_BYTES: usize = 20;

/// Bytes before the first payload: header, index, and the checksum over
/// the header and index (architecture section 7).
const HEAD_BYTES: usize =
  HEADER_LEN + REGION_CHUNKS * ENTRY_BYTES + CHECKSUM_LEN;

/// Suffix of the file that keeps quarantined records (architecture
/// section 7).
const QUARANTINE_SUFFIX: &str = ".corrupt";

/// Last part of the name of a region file set aside as damaged
/// (architecture section 7).
const BROKEN_SUFFIX: &str = "broken";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One region file: its header and index, verified on read.
///
/// Payloads stay on disk and are read on demand. The index slot of a
/// chunk is `index_of`, which is the local `z` times 32 plus the local
/// `x` (architecture section 7).
///
/// The file stays open, so its payloads are those of its own index even
/// when the save thread puts a new file in its place meanwhile (R585).
#[derive(Debug)]
pub struct RegionFile {
  path: PathBuf,
  file: File,
  head: Vec<u8>,
}

/// A payload copied from an existing region file: its bytes, written
/// time, and checksum.
type CopiedSlot<'a> = (&'a [u8], u32, u64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl RegionFile {
  /// The index slot of chunk `pos` within its region.
  pub fn index_of(pos: ChunkPos) -> usize {
    let lx = pos.x.rem_euclid(REGION_SIDE);
    let lz = pos.z.rem_euclid(REGION_SIDE);
    (lz * REGION_SIDE + lx) as usize
  }

  /// Reads the header and index of the region file at `path`.
  ///
  /// Returns `None` when the file does not exist.
  ///
  /// # Errors
  ///
  /// `SaveError::Corrupt` for a short file, a wrong magic, data version
  /// 0, a failed header checksum, or an entry outside the file, and
  /// `SaveError::Io` for other read failures.
  pub fn read(path: &Path) -> Result<Option<RegionFile>, SaveError> {
    let mut file = match File::open(path) {
      Ok(file) => file,
      Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
      Err(source) => return Err(SaveError::io(path, source)),
    };
    let len = file.metadata().map_err(|s| SaveError::io(path, s))?.len();
    if len < HEAD_BYTES as u64 {
      return Err(corrupt(path, "file is shorter than its header"));
    }
    let mut head = vec![0_u8; HEAD_BYTES];
    file
      .read_exact(&mut head)
      .map_err(|s| SaveError::io(path, s))?;
    if head[..4] != MAGIC_REGION[..] {
      let found = String::from_utf8_lossy(&head[..4]).into_owned();
      let wanted = String::from_utf8_lossy(&MAGIC_REGION).into_owned();
      return Err(corrupt(path, format!("magic {found} is not {wanted}")));
    }
    if read_u32(&head, 4) == 0 {
      return Err(corrupt(path, "data version 0"));
    }
    let stored = read_u64(&head, HEAD_BYTES - CHECKSUM_LEN);
    let actual = fnv1a64(&head[..HEAD_BYTES - CHECKSUM_LEN]);
    if actual != stored {
      return Err(corrupt(
        path,
        format!("header checksum {actual:016x} is not {stored:016x}"),
      ));
    }
    let region = RegionFile {
      path: path.to_path_buf(),
      file,
      head,
    };
    for index in 0..REGION_CHUNKS {
      let (offset, length, _, _) = region.entry(index);
      let end = u64::from(offset) + u64::from(length);
      if length != 0 && (u64::from(offset) < HEAD_BYTES as u64 || end > len)
      {
        return Err(corrupt(
          path,
          format!("index entry {index} lies outside the file"),
        ));
      }
    }
    Ok(Some(region))
  }

  /// Whether slot `index` has a payload (R640). It is not read.
  ///
  /// # Panics
  ///
  /// When `index` is not below 1,024.
  pub fn holds(&self, index: usize) -> bool {
    let (_, length, _, _) = self.entry(index);
    length != 0
  }

  /// The raw bytes of the payload in slot `index`, or `None` when the
  /// slot is empty.
  ///
  /// The checksum is not checked here; see `check_payload`.
  ///
  /// # Panics
  ///
  /// When `index` is not below 1,024.
  ///
  /// # Errors
  ///
  /// `SaveError::Io` when the file cannot be read.
  pub fn payload(&self, index: usize) -> Result<Option<Vec<u8>>, SaveError> {
    let (offset, length, _, _) = self.entry(index);
    if length == 0 {
      return Ok(None);
    }
    let mut file = &self.file;
    file
      .seek(SeekFrom::Start(u64::from(offset)))
      .map_err(|s| SaveError::io(&self.path, s))?;
    let mut bytes = vec![0_u8; length as usize];
    file
      .read_exact(&mut bytes)
      .map_err(|s| SaveError::io(&self.path, s))?;
    Ok(Some(bytes))
  }

  /// Checks `bytes`, read from slot `index`, against the slot checksum.
  ///
  /// # Panics
  ///
  /// When `index` is not below 1,024.
  ///
  /// # Errors
  ///
  /// A reason text when the FNV-1a 64 checksum of `bytes` differs.
  pub fn check_payload(
    &self,
    index: usize,
    bytes: &[u8],
  ) -> Result<(), String> {
    let (_, _, _, stored) = self.entry(index);
    let actual = fnv1a64(bytes);
    if actual == stored {
      Ok(())
    } else {
      Err(format!(
        "payload checksum {actual:016x} is not {stored:016x}"
      ))
    }
  }

  /// Writes the region file at `path`, replacing the slots in `fresh`.
  ///
  /// Every other slot is copied from `existing` with its bytes, written
  /// time, and checksum, even when that payload is damaged, so nothing
  /// is lost by a rewrite (R2, R54). `written` stamps the fresh slots.
  /// The file is replaced atomically.
  ///
  /// # Panics
  ///
  /// When a slot index in `fresh` is not below 1,024, or when the file
  /// would need an offset above `u32::MAX`.
  ///
  /// # Errors
  ///
  /// `SaveError::Io` when a file cannot be read or written, and
  /// `SaveError::Corrupt` when an entry of `existing` points outside
  /// its file.
  pub fn write(
    path: &Path,
    existing: Option<&RegionFile>,
    fresh: &[(usize, &[u8])],
    written: u32,
  ) -> Result<(), SaveError> {
    let old_bytes = match existing {
      Some(region) => {
        fs::read(&region.path).map_err(|s| SaveError::io(&region.path, s))?
      }
      None => Vec::new(),
    };
    let mut replacements: Vec<Option<&[u8]>> = vec![None; REGION_CHUNKS];
    for &(index, bytes) in fresh {
      replacements[index] = Some(bytes);
    }
    let mut slots: Vec<(u32, u32, u32, u64)> =
      Vec::with_capacity(REGION_CHUNKS);
    let mut body: Vec<u8> = Vec::new();
    let mut next = HEAD_BYTES;
    for (index, replacement) in replacements.iter().enumerate() {
      let slot = match replacement {
        Some(bytes) => Some((*bytes, written, fnv1a64(bytes))),
        None => match existing {
          Some(region) => region.slot_bytes(index, &old_bytes)?,
          None => None,
        },
      };
      match slot {
        None => slots.push((0, 0, 0, 0)),
        Some((bytes, stamp, checksum)) => {
          let offset = to_u32(next);
          let length = to_u32(bytes.len());
          slots.push((offset, length, stamp, checksum));
          body.extend_from_slice(bytes);
          next += bytes.len();
        }
      }
    }
    let mut head = BinWriter::new();
    Codec::encode(&FileHeader::current(MAGIC_REGION), &mut head);
    for (offset, length, stamp, checksum) in slots {
      head.u32(offset);
      head.u32(length);
      head.u32(stamp);
      head.u64(checksum);
    }
    let mut image = head.into_bytes();
    let checksum = fnv1a64(&image);
    image.extend_from_slice(&checksum.to_be_bytes());
    image.extend_from_slice(&body);
    write_atomic(path, &image)
  }

  /// Appends a rejected chunk record to the quarantine file beside this
  /// region (architecture section 7).
  ///
  /// The record holds the chunk position, the reason, and the bytes, so
  /// nothing is destroyed. Returns the quarantine file path.
  ///
  /// # Errors
  ///
  /// `SaveError::Io` when the quarantine file cannot be written.
  pub fn quarantine(
    &self,
    pos: ChunkPos,
    reason: &str,
    bytes: &[u8],
  ) -> Result<PathBuf, SaveError> {
    quarantine_beside(&self.path, pos, reason, bytes)
  }

  /// Renames the damaged region file at `path` aside (architecture
  /// section 7).
  ///
  /// The new name is the file name, the time in milliseconds, and
  /// `broken`, for example `r.0.0.hcr.1700000000000.broken`. Returns
  /// the new path.
  ///
  /// # Panics
  ///
  /// When the system clock is before 1970.
  ///
  /// # Errors
  ///
  /// `SaveError::Io` when the rename fails.
  pub fn set_aside(path: &Path) -> Result<PathBuf, SaveError> {
    let millis = SystemTime::now()
      .duration_since(UNIX_EPOCH)
      .expect("the system clock is after 1970")
      .as_millis();
    let kept = beside(path, &format!(".{millis}.{BROKEN_SUFFIX}"));
    fs::rename(path, &kept).map_err(|s| SaveError::io(path, s))?;
    Ok(kept)
  }

  /// The `(offset, length, written, checksum)` of slot `index`.
  ///
  /// # Panics
  ///
  /// When `index` is not below 1,024.
  fn entry(&self, index: usize) -> (u32, u32, u32, u64) {
    let at = HEADER_LEN + index * ENTRY_BYTES;
    (
      read_u32(&self.head, at),
      read_u32(&self.head, at + 4),
      read_u32(&self.head, at + 8),
      read_u64(&self.head, at + 12),
    )
  }

  /// The bytes and stamps of slot `index` taken from `old`, the bytes
  /// of this file, or `None` when the slot is empty.
  ///
  /// # Errors
  ///
  /// `SaveError::Corrupt` when the entry points outside `old`.
  fn slot_bytes<'a>(
    &self,
    index: usize,
    old: &'a [u8],
  ) -> Result<Option<CopiedSlot<'a>>, SaveError> {
    let (offset, length, stamp, checksum) = self.entry(index);
    if length == 0 {
      return Ok(None);
    }
    let start = offset as usize;
    match old.get(start..start + length as usize) {
      Some(bytes) => Ok(Some((bytes, stamp, checksum))),
      None => Err(corrupt(
        &self.path,
        format!("index entry {index} lies outside the file"),
      )),
    }
  }
}

/// Appends `bytes` of the chunk at `pos` to the quarantine file beside
/// the region file `region`, which need not exist (architecture section
/// 7, R54). Returns the quarantine file path.
///
/// # Errors
///
/// `SaveError::Io` when the quarantine file cannot be written.
pub(crate) fn quarantine_beside(
  region: &Path,
  pos: ChunkPos,
  reason: &str,
  bytes: &[u8],
) -> Result<PathBuf, SaveError> {
  let kept = beside(region, QUARANTINE_SUFFIX);
  let mut record = BinWriter::new();
  record.i32(pos.x);
  record.i32(pos.z);
  record.str(reason);
  record.bytes(bytes);
  let mut file = OpenOptions::new()
    .create(true)
    .append(true)
    .open(&kept)
    .map_err(|s| SaveError::io(&kept, s))?;
  file
    .write_all(&record.into_bytes())
    .map_err(|s| SaveError::io(&kept, s))?;
  Ok(kept)
}

/// The big-endian `u32` at byte `at` of `bytes`.
fn read_u32(bytes: &[u8], at: usize) -> u32 {
  u32::from_be_bytes([
    bytes[at],
    bytes[at + 1],
    bytes[at + 2],
    bytes[at + 3],
  ])
}

/// The big-endian `u64` at byte `at` of `bytes`.
fn read_u64(bytes: &[u8], at: usize) -> u64 {
  let mut out = [0_u8; 8];
  out.copy_from_slice(&bytes[at..at + 8]);
  u64::from_be_bytes(out)
}

/// `value` as a `u32`, for offsets and lengths inside one region file.
///
/// # Panics
///
/// When `value` does not fit in a `u32`.
fn to_u32(value: usize) -> u32 {
  u32::try_from(value).expect("region file offsets fit in u32")
}

/// `path` with `suffix` added to its file name.
fn beside(path: &Path, suffix: &str) -> PathBuf {
  let mut name = path.as_os_str().to_owned();
  name.push(suffix);
  PathBuf::from(name)
}

/// A damaged file at `path`, with the reason it was refused.
fn corrupt(path: &Path, reason: impl Into<String>) -> SaveError {
  SaveError::Corrupt {
    path: path.to_path_buf(),
    reason: reason.into(),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A clean directory for one test, under the system temp directory.
  fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_save_region_{}_{name}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("clears an old test directory");
    }
    fs::create_dir_all(&dir).expect("creates a test directory");
    dir
  }

  #[test]
  fn spec_11_5_2_region_holds_32_by_32_chunks() {
    assert_eq!(REGION_CHUNKS, 1_024);
    assert_eq!(RegionFile::index_of(ChunkPos::new(0, 0)), 0);
    assert_eq!(RegionFile::index_of(ChunkPos::new(31, 31)), 1_023);
    assert_eq!(RegionFile::index_of(ChunkPos::new(32, 0)), 0);
    assert_eq!(RegionFile::index_of(ChunkPos::new(-1, -1)), 1_023);
    assert_eq!(RegionFile::index_of(ChunkPos::new(3, 1)), 35);
  }

  #[test]
  fn write_then_read_returns_the_payloads() {
    let dir = scratch("write_read");
    let path = dir.join("r.0.0.hcr");
    let alpha: &[u8] = b"alpha";
    let omega: &[u8] = b"omega";
    let fresh = [(0, alpha), (1_023, omega)];
    RegionFile::write(&path, None, &fresh, 7).expect("writes");
    let region = RegionFile::read(&path).expect("reads").expect("exists");
    assert_eq!(region.payload(0).expect("reads"), Some(alpha.to_vec()));
    assert_eq!(region.payload(1).expect("reads"), None);
    assert_eq!(region.payload(1_023).expect("reads"), Some(omega.to_vec()));
    assert!(region.check_payload(0, alpha).is_ok());
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn rewrite_keeps_unchanged_slots() {
    let dir = scratch("rewrite");
    let path = dir.join("r.0.0.hcr");
    let five: &[u8] = b"five";
    let nine_old: &[u8] = b"nine";
    let nine: &[u8] = b"NINE!";
    let first_fresh = [(5, five), (9, nine_old)];
    RegionFile::write(&path, None, &first_fresh, 1).expect("writes");
    let first = RegionFile::read(&path).expect("reads").expect("exists");
    RegionFile::write(&path, Some(&first), &[(9, nine)], 2)
      .expect("rewrites");
    let second = RegionFile::read(&path).expect("reads").expect("exists");
    assert_eq!(second.payload(5).expect("reads"), Some(five.to_vec()));
    assert_eq!(second.payload(9).expect("reads"), Some(nine.to_vec()));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn r585_an_open_region_keeps_its_payloads_when_it_is_replaced() {
    let dir = scratch("replaced");
    let path = dir.join("r.0.0.hcr");
    let old: &[u8] = b"the old bytes";
    let new: &[u8] = b"new";
    RegionFile::write(&path, None, &[(4, old)], 1).expect("writes");
    let first = RegionFile::read(&path).expect("reads").expect("exists");
    // The save thread writes the region between the two steps of a read,
    // and puts another payload where the old one began.
    let fresh = [(3, old), (4, new)];
    RegionFile::write(&path, Some(&first), &fresh, 2).expect("rewrites");
    let bytes = first.payload(4).expect("reads").expect("present");
    assert_eq!(bytes, old);
    assert!(first.check_payload(4, &bytes).is_ok(), "nothing is damaged");
    let second = RegionFile::read(&path).expect("reads").expect("exists");
    assert_eq!(second.payload(4).expect("reads"), Some(new.to_vec()));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn damaged_payload_fails_its_checksum() {
    let dir = scratch("bad_payload");
    let path = dir.join("r.0.0.hcr");
    let data: &[u8] = b"intact bytes";
    RegionFile::write(&path, None, &[(2, data)], 1).expect("writes");
    let mut image = fs::read(&path).expect("reads");
    let last = image.len() - 1;
    image[last] ^= 0xff;
    fs::write(&path, &image).expect("writes the damage");
    let region = RegionFile::read(&path).expect("reads").expect("exists");
    let bytes = region.payload(2).expect("reads").expect("present");
    assert!(region.check_payload(2, &bytes).is_err());
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn wrong_magic_is_corrupt() {
    let dir = scratch("magic");
    let path = dir.join("r.0.0.hcr");
    RegionFile::write(&path, None, &[], 1).expect("writes");
    let mut image = fs::read(&path).expect("reads");
    image[0] = b'X';
    fs::write(&path, &image).expect("writes the damage");
    assert!(matches!(
      RegionFile::read(&path),
      Err(SaveError::Corrupt { .. })
    ));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn missing_region_reads_as_none() {
    let dir = scratch("missing");
    let path = dir.join("r.9.9.hcr");
    assert!(RegionFile::read(&path).expect("reads").is_none());
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn set_aside_moves_the_damaged_file() {
    let dir = scratch("set_aside");
    let path = dir.join("r.0.0.hcr");
    RegionFile::write(&path, None, &[], 1).expect("writes");
    let kept = RegionFile::set_aside(&path).expect("renames");
    assert!(!path.exists());
    assert!(kept.exists());
    assert!(kept.to_string_lossy().ends_with(".broken"));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }

  #[test]
  fn quarantine_appends_to_the_corrupt_file() {
    let dir = scratch("quarantine");
    let path = dir.join("r.0.0.hcr");
    RegionFile::write(&path, None, &[], 1).expect("writes");
    let region = RegionFile::read(&path).expect("reads").expect("exists");
    let kept = region
      .quarantine(ChunkPos::new(1, 2), "bad", b"xy")
      .expect("appends");
    let again = region
      .quarantine(ChunkPos::new(1, 2), "bad", b"xy")
      .expect("appends");
    assert_eq!(kept, again);
    assert!(kept.to_string_lossy().ends_with("r.0.0.hcr.corrupt"));
    let size = fs::metadata(&kept).expect("exists").len();
    assert_eq!(size, 2 * (4 + 4 + 4 + 3 + 4 + 2));
    fs::remove_dir_all(&dir).expect("removes the test folder");
  }
}
