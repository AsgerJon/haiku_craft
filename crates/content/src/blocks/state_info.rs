//! StateInfo: everything the hot paths read about one block state.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{
  BlockId, FluidState, RenderLayer, ShapeId, StateFlags, TintKind,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Per-state facts, computed once when the registry is built.
///
/// One lookup answers light, meshing, physics, and fluid questions
/// (architecture 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StateInfo {
  /// The block this state belongs to.
  pub block: BlockId,
  /// Light opacity 0..=15 (Spec 1.7.1).
  pub opacity: u8,
  /// Emitted light 0..=15 (Spec 4.1.6).
  pub emission: u8,
  /// Row and derived flags.
  pub flags: StateFlags,
  /// Boxes entities collide with.
  pub collision: ShapeId,
  /// Boxes the crosshair targets.
  pub outline: ShapeId,
  /// Boxes the mesh of a section draws: the outline, but for a chest or a
  /// shulker box only the part below the lid (R223, R681).
  pub drawn: ShapeId,
  /// The fluid in the cell, if any.
  pub fluid: Option<FluidState>,
  /// The draw pass.
  pub render_layer: RenderLayer,
  /// The colour multiplier.
  pub tint: TintKind,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
