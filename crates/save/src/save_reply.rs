//! SaveReply: the answer of the save thread to one job (R585).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::save_error::SaveError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The answer of the save thread to one job (R585).
///
/// After a refused job the thread passes over every job until `Resume`,
/// and sends no answer to those: nothing of a save is written after a
/// part of it that failed.
#[derive(Debug)]
pub(crate) struct SaveReply {
  /// The number of the job.
  pub(crate) job: u64,
  /// What chat and the log must say of it, such as a region set aside.
  pub(crate) notices: Vec<String>,
  /// The chunk records that the job wrote, or why it was refused.
  pub(crate) result: Result<usize, SaveError>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
