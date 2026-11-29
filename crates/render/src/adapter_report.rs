//! The description of the GPU that the backend will use.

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
/// The name, API, and kind of the GPU adapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdapterReport {
  /// The marketing name of the device, such as the card model.
  pub name: String,
  /// The graphics API in use, such as Vulkan.
  pub backend: String,
  /// Whether the device is discrete, integrated, or virtual.
  pub device_type: String,
  /// The driver name and version as the driver reports them.
  pub driver: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------
impl fmt::Display for AdapterReport {
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    write!(
      f,
      "{} ({}, {}, driver {})",
      self.name, self.backend, self.device_type, self.driver
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
