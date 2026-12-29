//! The colours of the dragon in phase one: dark blue green above, ash and
//! bone below, rust and ochre on crest, collar, throat and wings
//! (docs/dragon_design.md, 23.1; R649). Red, green and blue from 0 to 1.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Vec3;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ridge of the back, and the bands across it (APPROX, R649).
pub(crate) const INK: Vec3 = Vec3::new(0.055, 0.075, 0.09);

/// The flanks (APPROX, R649).
pub(crate) const SLATE: Vec3 = Vec3::new(0.17, 0.225, 0.225);

/// Where the flank goes over into the belly (APPROX, R649).
pub(crate) const ASH: Vec3 = Vec3::new(0.46, 0.44, 0.34);

/// The belly and the lips (APPROX, R649).
pub(crate) const BONE: Vec3 = Vec3::new(0.80, 0.74, 0.57);

/// Throat, crest and collar (APPROX, R649).
pub(crate) const RUST: Vec3 = Vec3::new(0.42, 0.12, 0.07);

/// The hems (APPROX, R649).
pub(crate) const OCHRE: Vec3 = Vec3::new(0.62, 0.36, 0.16);

/// Palate and tongue (APPROX, R649).
pub(crate) const GUM: Vec3 = Vec3::new(0.40, 0.11, 0.11);

/// The skin of a wing toward its hem (APPROX, R649).
pub(crate) const LEATHER: Vec3 = Vec3::new(0.30, 0.17, 0.12);

/// The ball of an eye without a GPU (APPROX, R649).
pub(crate) const AMBER: Vec3 = Vec3::new(0.9, 0.5, 0.1);

/// The walls round the heart (APPROX, R649).
pub(crate) const FLESH: Vec3 = Vec3::new(0.24, 0.035, 0.06);

/// What takes its colour from the shader alone.
pub(crate) const PLAIN: Vec3 = Vec3::new(1.0, 1.0, 1.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
