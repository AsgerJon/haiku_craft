//! Optional values in the record of a villager: one bool byte, then the
//! value when there is one (R574).
//!
//! Function-only file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Writes whether there is a `value`, then the value with `write`.
pub(super) fn write_optional<T>(
  w: &mut BinWriter,
  value: Option<T>,
  write: impl FnOnce(&mut BinWriter, T),
) {
  w.bool(value.is_some());
  if let Some(value) = value {
    write(w, value);
  }
}

/// Reads what `write_optional` wrote, the value with `read`.
///
/// # Errors
///
/// Any error of the flag or of `read`.
pub(super) fn read_optional<T>(
  r: &mut BinReader<'_>,
  read: impl FnOnce(&mut BinReader<'_>) -> Result<T, CodecError>,
) -> Result<Option<T>, CodecError> {
  if r.bool()? {
    Ok(Some(read(r)?))
  } else {
    Ok(None)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
