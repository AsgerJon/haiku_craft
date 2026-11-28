//! DecodeContext: what `ContentCodec::decode` reads names against.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::Content;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The catalog plus the unknown names met while decoding (R13).
#[derive(Clone, Debug, PartialEq)]
pub struct DecodeContext {
  /// The catalog names resolve against.
  pub content: &'static Content,
  /// Block names with no block, in the order met (Spec 11.9).
  pub unknown_blocks: Vec<String>,
  /// Item names with no item, in the order met (Spec 11.9).
  pub unknown_items: Vec<String>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl DecodeContext {
  /// A context with no unknown names yet.
  pub fn new(content: &'static Content) -> DecodeContext {
    DecodeContext {
      content,
      unknown_blocks: Vec::new(),
      unknown_items: Vec::new(),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
