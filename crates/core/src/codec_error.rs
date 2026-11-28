//! CodecError: why a binary record failed to decode.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Why bytes could not be decoded into a value.
///
/// File headers, versions, and checksums belong to haiku_save, so
/// there is no magic, version, or checksum variant (architecture
/// section 3.1, section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodecError {
  /// A read needed more bytes than remained.
  UnexpectedEnd {
    /// Bytes the read needed.
    needed: usize,
    /// Bytes left in the input.
    remaining: usize,
  },
  /// A length prefix exceeded the limit the caller allows.
  LengthTooLarge {
    /// The length read from the input.
    len: usize,
    /// The largest length the caller accepts.
    max: usize,
  },
  /// A string field was not valid UTF-8.
  InvalidUtf8,
  /// A field held a value outside its domain.
  InvalidValue {
    /// What the field is, for the message.
    what: &'static str,
    /// The raw value read.
    value: u64,
  },
  /// Bytes were left over after the last field.
  TrailingBytes {
    /// How many bytes were left.
    count: usize,
  },
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl fmt::Display for CodecError {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    match self {
      CodecError::UnexpectedEnd { needed, remaining } => write!(
        f,
        "unexpected end of data: needed {needed} bytes, {remaining} left"
      ),
      CodecError::LengthTooLarge { len, max } => {
        write!(f, "length {len} exceeds the limit of {max}")
      }
      CodecError::InvalidUtf8 => write!(f, "string is not valid UTF-8"),
      CodecError::InvalidValue { what, value } => {
        write!(f, "invalid {what}: {value}")
      }
      CodecError::TrailingBytes { count } => {
        write!(f, "{count} trailing bytes after the last field")
      }
    }
  }
}

impl std::error::Error for CodecError {}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  fn is_error<E: std::error::Error>(_: &E) -> bool {
    true
  }

  #[test]
  fn display_names_the_numbers() {
    let e = CodecError::UnexpectedEnd {
      needed: 4,
      remaining: 1,
    };
    assert_eq!(
      e.to_string(),
      "unexpected end of data: needed 4 bytes, 1 left"
    );
    let e = CodecError::LengthTooLarge { len: 99, max: 16 };
    assert_eq!(e.to_string(), "length 99 exceeds the limit of 16");
    assert_eq!(
      CodecError::InvalidUtf8.to_string(),
      "string is not valid UTF-8"
    );
    let e = CodecError::InvalidValue {
      what: "bool",
      value: 2,
    };
    assert_eq!(e.to_string(), "invalid bool: 2");
    let e = CodecError::TrailingBytes { count: 3 };
    assert_eq!(e.to_string(), "3 trailing bytes after the last field");
  }

  #[test]
  fn implements_std_error() {
    assert!(is_error(&CodecError::InvalidUtf8));
  }

  #[test]
  fn derive_class_is_copy_since_it_fits_32_bytes() {
    assert!(std::mem::size_of::<CodecError>() <= 32);
  }
}
