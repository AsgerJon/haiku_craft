//! VersionInfo: this build's identifiers (Spec 11.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The version identifiers this build carries (Spec 11.1).
///
/// Derives `Clone, Debug, PartialEq` without `Copy`: its three string
/// fields make it larger than 32 bytes (architecture section 3.0).
#[derive(Clone, Debug, PartialEq)]
pub struct VersionInfo {
  /// The human-readable release name.
  pub name: &'static str,
  /// The version id.
  pub id: &'static str,
  /// The release line; worlds from another series are incompatible.
  pub series: &'static str,
  /// Whether this is a stable build rather than a snapshot.
  pub stable: bool,
  /// The world data version stamped into every saved record.
  pub data_version: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VersionInfo {
  /// This build: 26.3 of series main, stable, data version 5023.
  ///
  /// Spec 11.1 [L5043-L5046].
  pub const CURRENT: VersionInfo = VersionInfo {
    name: "26.3",
    id: "26.3",
    series: "main",
    stable: true,
    data_version: 5023,
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_11_1_version_name_and_id_are_26_3() {
    assert_eq!(VersionInfo::CURRENT.name, "26.3");
    assert_eq!(VersionInfo::CURRENT.id, "26.3");
  }

  #[test]
  fn spec_11_1_series_is_main_and_build_is_stable() {
    let v = VersionInfo::CURRENT;
    assert_eq!(v.series, "main");
    assert!(v.stable);
  }

  #[test]
  fn spec_11_1_data_version_is_5023() {
    assert_eq!(VersionInfo::CURRENT.data_version, 5023);
  }

  #[test]
  fn derive_class_is_not_copy_since_it_exceeds_32_bytes() {
    assert!(std::mem::size_of::<VersionInfo>() > 32);
  }
}
