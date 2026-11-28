//! VersionCheck: save version versus this build (Spec 11.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Ordering;

use haiku_core::VersionInfo;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The world data version of this build, 5023 (L5046).
///
/// Read from `VersionInfo::CURRENT`, which holds the 11.1 identifiers.
pub const DATA_VERSION: u32 = VersionInfo::CURRENT.data_version;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a save's version compares with this build (Spec 11.1).
///
/// Derives `Clone, Debug, PartialEq, Eq`: `Incompatible` holds a
/// `String`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VersionCheck {
  /// The save carries this build's data version.
  Current,
  /// The save is older (R54). Version 1 has no upgrade steps (section
  /// 7 of the architecture).
  Older {
    /// The data version found in the file.
    data_version: u32,
  },
  /// The save is newer; loading may corrupt it (L5056).
  Newer {
    /// The data version found in the file.
    data_version: u32,
  },
  /// The save belongs to another release series and cannot open.
  Incompatible {
    /// The series that wrote the save.
    series: String,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl VersionCheck {
  /// Compares a save's data version and series with this build.
  ///
  /// `series` is the series of the build that last opened the world.
  /// A series other than this build's is `Incompatible`. Otherwise the
  /// data version decides: equal is `Current`, lower is `Older`, and
  /// higher is `Newer`.
  pub fn judge(data_version: u32, series: &str) -> VersionCheck {
    if series != VersionInfo::CURRENT.series {
      return VersionCheck::Incompatible {
        series: series.to_string(),
      };
    }
    match data_version.cmp(&DATA_VERSION) {
      Ordering::Less => VersionCheck::Older { data_version },
      Ordering::Equal => VersionCheck::Current,
      Ordering::Greater => VersionCheck::Newer { data_version },
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_11_1_data_version_is_5023() {
    assert_eq!(DATA_VERSION, 5023);
  }

  #[test]
  fn spec_11_1_equal_data_version_is_current() {
    assert_eq!(VersionCheck::judge(5023, "main"), VersionCheck::Current);
  }

  #[test]
  fn spec_11_1_lower_data_version_is_older() {
    assert_eq!(
      VersionCheck::judge(5022, "main"),
      VersionCheck::Older { data_version: 5022 }
    );
  }

  #[test]
  fn spec_11_1_higher_data_version_is_newer() {
    assert_eq!(
      VersionCheck::judge(5024, "main"),
      VersionCheck::Newer { data_version: 5024 }
    );
  }

  #[test]
  fn spec_11_1_other_series_is_incompatible_whatever_the_data_version() {
    assert_eq!(
      VersionCheck::judge(5023, "snapshot"),
      VersionCheck::Incompatible {
        series: "snapshot".to_string()
      }
    );
  }
}
