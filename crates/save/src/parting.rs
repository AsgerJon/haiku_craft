//! Parting: the level and the player that belong to land which was left
//! (R704).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The level and the player of the moment in which he left a dimension, as
/// long as nobody knows that the files have them.
///
/// The disk may refuse the write that follows a trip. The land that he left
/// then still waits in the queue, and he is elsewhere. Were it written alone
/// at the end of the session, a stack that he had just taken out of a chest
/// would be nowhere, and one that he had put there twice. So that land goes
/// with these two.
#[derive(Debug)]
pub(crate) struct Parting {
  /// The payload of the level file.
  pub(crate) level: Vec<u8>,
  /// The payload of the player file.
  pub(crate) player: Vec<u8>,
  /// Whether the two go before the land: something went out of it into his
  /// bag in that very moment. A crash between the files then finds it twice
  /// at the worst, and never nowhere.
  pub(crate) first: bool,
  /// The job that ends the write of all of it, or `None` while it was handed
  /// to none.
  pub(crate) job: Option<u64>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
