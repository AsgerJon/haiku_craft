//! FileHeader: magic and data version of a file (architecture
//! section 7).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::Path;

use haiku_core::{BinReader, BinWriter, Codec, CodecError};

use crate::save_error::SaveError;
use crate::version_check::DATA_VERSION;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Magic of a level settings file, "HCLV" (architecture section 7).
pub const MAGIC_LEVEL: [u8; 4] = *b"HCLV";

/// Magic of a player record file, "HCPL" (architecture section 7).
pub const MAGIC_PLAYER: [u8; 4] = *b"HCPL";

/// Magic of a region file, "HCRG" (architecture section 7).
pub const MAGIC_REGION: [u8; 4] = *b"HCRG";

/// Bytes in a magic, 4 (architecture section 7).
pub const MAGIC_LEN: usize = 4;

/// Bytes in a `FileHeader`: a 4-byte magic and a `u32` data version
/// (architecture section 7).
pub const HEADER_LEN: usize = 8;

/// The data version of a file that was never stamped (architecture
/// section 7, R54). Such a file is `Corrupt`.
const UNSTAMPED_DATA_VERSION: u32 = 0;

/// Bytes of the FNV-1a 64 checksum that ends a level or player file
/// (architecture section 7).
pub const CHECKSUM_LEN: usize = 8;

/// The FNV-1a 64 offset basis (architecture section 7).
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;

/// The FNV-1a 64 prime (architecture section 7).
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The version header at the start of a save file (L5046).
///
/// Encodes as the 4 magic bytes, then `data_version` as a big-endian
/// `u32`. Derives `Clone, Copy, Debug, PartialEq, Eq, Hash`: it is
/// 8 bytes and holds no float.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileHeader {
  /// The four bytes that name the file kind.
  pub magic: [u8; 4],
  /// The world data version the file was written with.
  pub data_version: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl FileHeader {
  /// A header for `magic` stamped with this build's data version.
  pub fn current(magic: [u8; 4]) -> FileHeader {
    FileHeader {
      magic,
      data_version: DATA_VERSION,
    }
  }
}

impl Codec for FileHeader {
  fn encode(&self, w: &mut BinWriter) {
    w.raw(&self.magic);
    w.u32(self.data_version);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<FileHeader, CodecError> {
    let magic: [u8; 4] = r
      .raw(MAGIC_LEN)?
      .try_into()
      .expect("raw(MAGIC_LEN) yields exactly MAGIC_LEN bytes");
    let data_version = r.u32()?;
    Ok(FileHeader {
      magic,
      data_version,
    })
  }
}

/// Builds a whole file: header, payload, then the payload's checksum.
///
/// The checksum is FNV-1a 64 over the payload alone (architecture
/// section 7).
pub(crate) fn seal_payload(magic: [u8; 4], payload: &[u8]) -> Vec<u8> {
  let mut w = BinWriter::new();
  FileHeader::current(magic).encode(&mut w);
  w.raw(payload);
  w.u64(fnv1a64(payload));
  w.into_bytes()
}

/// Checks a whole file built by `seal_payload` and returns its parts.
///
/// The header's magic must equal `magic`, its data version must not be
/// 0, and the payload's checksum must match. A data version above or
/// below this build is accepted here, so the caller reads it through
/// `VersionCheck`.
///
/// # Errors
///
/// `Corrupt` for a short file, a wrong magic, data version 0, or a
/// failed checksum. `Codec` when a header or checksum field cannot be
/// read.
pub(crate) fn open_payload<'a>(
  path: &Path,
  bytes: &'a [u8],
  magic: [u8; 4],
) -> Result<(FileHeader, &'a [u8]), SaveError> {
  let corrupt = |reason: String| SaveError::Corrupt {
    path: path.to_path_buf(),
    reason,
  };
  if bytes.len() < HEADER_LEN + CHECKSUM_LEN {
    return Err(corrupt(format!(
      "{} bytes is shorter than a header and a checksum",
      bytes.len()
    )));
  }
  let mut header_reader = BinReader::new(&bytes[..HEADER_LEN]);
  let header = FileHeader::decode(&mut header_reader)
    .map_err(|source| SaveError::codec(path, source))?;
  if header.magic != magic {
    return Err(corrupt(format!(
      "magic {} where {} was expected",
      magic_text(header.magic),
      magic_text(magic)
    )));
  }
  if header.data_version == UNSTAMPED_DATA_VERSION {
    return Err(corrupt("data version 0".to_string()));
  }
  let split = bytes.len() - CHECKSUM_LEN;
  let body = &bytes[HEADER_LEN..split];
  let stored = BinReader::new(&bytes[split..])
    .u64()
    .map_err(|source| SaveError::codec(path, source))?;
  let actual = fnv1a64(body);
  if stored != actual {
    return Err(corrupt(format!(
      "checksum {actual:016x} where {stored:016x} was stored"
    )));
  }
  Ok((header, body))
}

/// FNV-1a 64 hash of `bytes` (architecture section 7).
pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
  bytes.iter().fold(FNV_OFFSET_BASIS, |hash, &byte| {
    (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
  })
}

/// A magic as text for an error message.
fn magic_text(magic: [u8; 4]) -> String {
  String::from_utf8_lossy(&magic).into_owned()
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A file with a hand-picked header, for error cases.
  fn raw_file(magic: [u8; 4], data_version: u32, payload: &[u8]) -> Vec<u8> {
    let mut w = BinWriter::new();
    w.raw(&magic);
    w.u32(data_version);
    w.raw(payload);
    w.u64(fnv1a64(payload));
    w.into_bytes()
  }

  #[test]
  fn spec_11_1_header_stamps_data_version_5024() {
    let h = FileHeader::current(MAGIC_LEVEL);
    assert_eq!(h.data_version, 5024);
    assert_eq!(h.magic, *b"HCLV");
  }

  #[test]
  fn header_round_trips_through_the_codec() {
    let h = FileHeader::current(MAGIC_PLAYER);
    let mut w = BinWriter::new();
    h.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes.len(), HEADER_LEN);
    let mut r = BinReader::new(&bytes);
    assert_eq!(FileHeader::decode(&mut r), Ok(h));
  }

  #[test]
  fn spec_11_5_6_sealed_payload_opens_to_the_same_bytes() {
    let sealed = seal_payload(MAGIC_LEVEL, b"payload");
    let path = Path::new("level.dat");
    let (h, body) =
      open_payload(path, &sealed, MAGIC_LEVEL).expect("a sealed file opens");
    assert_eq!(h, FileHeader::current(MAGIC_LEVEL));
    assert_eq!(body, b"payload");
  }

  #[test]
  fn spec_11_5_6_wrong_magic_is_corrupt() {
    let sealed = seal_payload(MAGIC_LEVEL, b"payload");
    let err = open_payload(Path::new("p.dat"), &sealed, MAGIC_PLAYER)
      .expect_err("wrong magic is refused");
    assert!(matches!(err, SaveError::Corrupt { .. }));
  }

  #[test]
  fn spec_11_5_6_flipped_payload_byte_fails_the_checksum() {
    let mut sealed = seal_payload(MAGIC_LEVEL, b"payload");
    sealed[HEADER_LEN] ^= 0x01;
    let err = open_payload(Path::new("level.dat"), &sealed, MAGIC_LEVEL)
      .expect_err("a flipped byte is refused");
    assert!(matches!(err, SaveError::Corrupt { .. }));
  }

  #[test]
  fn spec_11_1_data_version_zero_is_corrupt() {
    let bytes = raw_file(MAGIC_LEVEL, 0, b"x");
    let err = open_payload(Path::new("level.dat"), &bytes, MAGIC_LEVEL)
      .expect_err("data version 0 is refused");
    assert!(matches!(err, SaveError::Corrupt { .. }));
  }

  #[test]
  fn spec_11_1_newer_data_version_is_accepted_by_the_envelope() {
    let bytes = raw_file(MAGIC_LEVEL, 5024, b"x");
    let (h, _) = open_payload(Path::new("level.dat"), &bytes, MAGIC_LEVEL)
      .expect("a newer version still opens the envelope");
    assert_eq!(h.data_version, 5024);
  }

  #[test]
  fn file_shorter_than_header_and_checksum_is_corrupt() {
    let err = open_payload(Path::new("level.dat"), &[0; 15], MAGIC_LEVEL)
      .expect_err("a short file is refused");
    assert!(matches!(err, SaveError::Corrupt { .. }));
  }

  #[test]
  fn fnv1a64_matches_the_published_vectors() {
    assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
  }
}
