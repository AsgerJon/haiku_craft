//! ContentCodec: binary encoding of values that name content.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BinReader, BinWriter, CodecError};

use crate::{Content, DecodeContext};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Encoding for values holding block or item ids (architecture 4.2).
///
/// Ids are not stable, so implementors write names and resolve them
/// on decode; unknown names go to the context's lists (11.9, R13).
pub trait ContentCodec: Sized {
  /// Writes `self`, naming content through `content`.
  fn encode(&self, w: &mut BinWriter, content: &Content);

  /// Reads a value, resolving names through `ctx`.
  ///
  /// # Errors
  ///
  /// Any `CodecError` the reader or the value's own checks raise.
  fn decode(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<Self, CodecError>;
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
