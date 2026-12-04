//! VersionEntry: one version history row (Spec 11.1, 11.5.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, Codec, CodecError, VersionInfo};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One row of a world's version history (Spec 11.5.1).
///
/// A row is appended each time a build opens the world. Derives
/// `Clone, Debug, PartialEq, Eq`: its strings are heap data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VersionEntry {
  /// The human-readable release name, such as "26.3".
  pub name: String,
  /// The version id.
  pub id: String,
  /// The release series, such as "main".
  pub series: String,
  /// Whether the build was a stable release, not a snapshot.
  pub stable: bool,
  /// The world data version that build writes (L5046).
  pub data_version: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VersionEntry {
  /// The row for this build, from `VersionInfo::CURRENT` (L5043).
  pub fn current() -> VersionEntry {
    let v = VersionInfo::CURRENT;
    VersionEntry {
      name: v.name.to_string(),
      id: v.id.to_string(),
      series: v.series.to_string(),
      stable: v.stable,
      data_version: v.data_version,
    }
  }
}

impl Codec for VersionEntry {
  fn encode(&self, w: &mut BinWriter) {
    w.str(&self.name);
    w.str(&self.id);
    w.str(&self.series);
    w.bool(self.stable);
    w.u32(self.data_version);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<VersionEntry, CodecError> {
    let name = r.str(r.remaining())?.to_string();
    let id = r.str(r.remaining())?.to_string();
    let series = r.str(r.remaining())?.to_string();
    let stable = r.bool()?;
    let data_version = r.u32()?;
    Ok(VersionEntry {
      name,
      id,
      series,
      stable,
      data_version,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_11_1_current_row_carries_the_build_identifiers() {
    let row = VersionEntry::current();
    assert_eq!(row.name, "26.3");
    assert_eq!(row.id, "26.3");
    assert_eq!(row.series, "main");
    assert!(row.stable);
    assert_eq!(row.data_version, 5024);
  }

  #[test]
  fn spec_11_5_1_version_row_round_trips_through_the_codec() {
    let row = VersionEntry::current();
    let mut w = BinWriter::new();
    row.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let back = VersionEntry::decode(&mut r).expect("row decodes");
    r.finish().expect("row uses every byte");
    assert_eq!(back, row);
  }
}
