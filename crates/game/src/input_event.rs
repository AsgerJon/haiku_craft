//! InputEvent: device input the app forwards to the game.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::key::Key;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One input event from the window, forwarded by haiku_craft.
///
/// Positions and motion use the units named on each variant.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InputEvent {
  /// A key or mouse button went down. `repeat` is true for an
  /// auto-repeat of a key that is still held.
  KeyDown {
    /// The key or mouse button.
    key: Key,
    /// True for an auto-repeat.
    repeat: bool,
  },
  /// A key or mouse button came up.
  KeyUp(Key),
  /// One character of typed text.
  Text(char),
  /// Raw mouse motion in mouse counts, not window pixels.
  MouseMove {
    /// Horizontal motion in mouse counts.
    dx: f64,
    /// Vertical motion in mouse counts.
    dy: f64,
  },
  /// Cursor position in canvas units, already divided by the render
  /// scale and the GUI scale by haiku_craft.
  Cursor {
    /// Horizontal position in canvas units.
    x: f64,
    /// Vertical position in canvas units.
    y: f64,
  },
  /// Scroll wheel movement in notches. The hotbar moves one slot per
  /// notch (Spec 12.10.1, L5870).
  Wheel(f32),
  /// The window lost focus.
  FocusLost,
  /// The framebuffer changed size, in pixels.
  Resized {
    /// Framebuffer width in pixels.
    width: u32,
    /// Framebuffer height in pixels.
    height: u32,
  },
  /// The user asked to close the window.
  CloseRequested,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn key_events_keep_their_key_and_repeat_flag() {
    let down = InputEvent::KeyDown {
      key: Key::W,
      repeat: true,
    };
    assert_eq!(
      down,
      InputEvent::KeyDown {
        key: Key::W,
        repeat: true,
      }
    );
    assert_ne!(down, InputEvent::KeyUp(Key::W));
  }

  #[test]
  fn events_are_copied_by_value() {
    let event = InputEvent::Cursor { x: 1.5, y: 2.0 };
    let copy = event;
    assert_eq!(event, copy);
  }
}
