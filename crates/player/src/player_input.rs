//! PlayerInput: one tick of player intentions.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The player's intentions for one tick, built by the game from the
/// key states and mouse deltas since the last tick (architecture 5).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PlayerInput {
  /// Forward movement, -1 to 1 (positive is forward).
  pub forward: f32,
  /// Sideways movement, -1 to 1 (positive is to the left).
  pub strafe: f32,
  /// Whether jump is held.
  pub jump: bool,
  /// Whether sneak is held.
  pub sneak: bool,
  /// Whether sprint is held.
  pub sprint: bool,
  /// The yaw in degrees, absolute.
  pub yaw: f32,
  /// The pitch in degrees, absolute; the player clamps it to +-90.
  pub pitch: f32,
  /// Whether the attack button went down this tick: a swing.
  pub attack: bool,
  /// Whether the attack button is held this tick: mining continues.
  pub mine: bool,
  /// Whether the use button went down this tick.
  pub use_item: bool,
  /// Whether the use button is held this tick. It continues an eating,
  /// drinking, shield or bow use, which releasing the button ends.
  /// Throwing, trading and feeding stay on `use_item`, the press edge.
  /// Placing a block is repeated while it is held, see `use_repeat`.
  pub use_held: bool,
  /// The ticks between two placings of a block while the use button
  /// stays held (R562), or `None` when a held button places nothing
  /// after its press. The game sets it from the key the use action is
  /// bound to: a mouse button or a keyboard key. Only the placing of a
  /// block repeats. Zero ticks is not a period: the player refuses it.
  ///
  /// APPROX: the default is `None`, which is what a held button did
  /// before R562. The game sends a period whenever the use action is
  /// bound to a key.
  pub use_repeat: Option<u32>,
  /// Whether the pick-block button went down this tick.
  pub pick_block: bool,
  /// A hotbar slot, 0 to 8, selected this tick.
  pub hotbar: Option<u8>,
  /// A drop this tick: `Some(true)` drops the whole stack in the main
  /// hand, `Some(false)` drops one item from it, and none of a tool, a
  /// piece of armour or a totem (R595).
  pub drop: Option<bool>,
  /// Whether the main and off hands swap this tick.
  pub swap_hands: bool,
  /// Whether flight is toggled this tick.
  pub toggle_flight: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
