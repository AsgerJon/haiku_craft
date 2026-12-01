//! Adaptation: how a structure reshapes the terrain around its footprint
//! (Spec 3.1.5).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The terrain rule of a structure type (Spec 3.1.5, L1058 to L1065).
///
/// `Bury` and `BoxBeard` are built, and `ThinBeard` and `Encapsulate` are
/// built for a planned footprint (R357, R358). `ThinBeard` and
/// `Encapsulate` on a fixed shape are gaps: a type that names them is
/// refused until its unit builds them, so no structure is placed with
/// terrain the spec describes and the code leaves out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Adaptation {
  /// The structure leaves the terrain unchanged (Spec 3.1.5, L1065).
  Unchanged,
  /// Solid terrain covers the structure up to the ground (L1063).
  Bury,
  /// Terrain is filled under the box and cleared above it (L1062,
  /// APPROX: the spec says "shaped within the box", inferred).
  BoxBeard,
  /// A thin layer of terrain under and above the pieces (L1061). Built
  /// for a planned footprint, which cuts it in its floor layer (R357).
  ThinBeard,
  /// Solid terrain is formed around the structure (L1064). Built for a
  /// planned footprint, which fills its empty cells with stone (R358).
  Encapsulate,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
