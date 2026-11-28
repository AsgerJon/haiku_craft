//! Maps winit physical keys and mouse buttons to haiku_game keys.
//!
//! Contract: docs/architecture.md section 3.11. Key codes are physical
//! positions (Spec 12.10, L5830), so a binding follows the key position
//! and not the letter the layout prints on it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_game::Key;
use winit::event::MouseButton;
use winit::keyboard::{KeyCode, PhysicalKey};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The game key at a winit physical key, or `None` when no game key
/// names that position.
pub fn key_of_physical(key: PhysicalKey) -> Option<Key> {
  match key {
    PhysicalKey::Code(code) => key_of_code(code),
    PhysicalKey::Unidentified(_) => None,
  }
}

/// The game key of a mouse button, or `None` for the side buttons and
/// any other button.
pub fn key_of_button(button: MouseButton) -> Option<Key> {
  match button {
    MouseButton::Left => Some(Key::MouseLeft),
    MouseButton::Right => Some(Key::MouseRight),
    MouseButton::Middle => Some(Key::MouseMiddle),
    MouseButton::Back | MouseButton::Forward | MouseButton::Other(_) => None,
  }
}

/// The game key of a known key code, or `None` for codes the game does
/// not bind (keypad digits, function keys past F12, and so on).
fn key_of_code(code: KeyCode) -> Option<Key> {
  let key = match code {
    KeyCode::KeyA => Key::A,
    KeyCode::KeyB => Key::B,
    KeyCode::KeyC => Key::C,
    KeyCode::KeyD => Key::D,
    KeyCode::KeyE => Key::E,
    KeyCode::KeyF => Key::F,
    KeyCode::KeyG => Key::G,
    KeyCode::KeyH => Key::H,
    KeyCode::KeyI => Key::I,
    KeyCode::KeyJ => Key::J,
    KeyCode::KeyK => Key::K,
    KeyCode::KeyL => Key::L,
    KeyCode::KeyM => Key::M,
    KeyCode::KeyN => Key::N,
    KeyCode::KeyO => Key::O,
    KeyCode::KeyP => Key::P,
    KeyCode::KeyQ => Key::Q,
    KeyCode::KeyR => Key::R,
    KeyCode::KeyS => Key::S,
    KeyCode::KeyT => Key::T,
    KeyCode::KeyU => Key::U,
    KeyCode::KeyV => Key::V,
    KeyCode::KeyW => Key::W,
    KeyCode::KeyX => Key::X,
    KeyCode::KeyY => Key::Y,
    KeyCode::KeyZ => Key::Z,
    KeyCode::Digit0 => Key::Digit0,
    KeyCode::Digit1 => Key::Digit1,
    KeyCode::Digit2 => Key::Digit2,
    KeyCode::Digit3 => Key::Digit3,
    KeyCode::Digit4 => Key::Digit4,
    KeyCode::Digit5 => Key::Digit5,
    KeyCode::Digit6 => Key::Digit6,
    KeyCode::Digit7 => Key::Digit7,
    KeyCode::Digit8 => Key::Digit8,
    KeyCode::Digit9 => Key::Digit9,
    KeyCode::F1 => Key::F1,
    KeyCode::F2 => Key::F2,
    KeyCode::F3 => Key::F3,
    KeyCode::F4 => Key::F4,
    KeyCode::F5 => Key::F5,
    KeyCode::F6 => Key::F6,
    KeyCode::F7 => Key::F7,
    KeyCode::F8 => Key::F8,
    KeyCode::F9 => Key::F9,
    KeyCode::F10 => Key::F10,
    KeyCode::F11 => Key::F11,
    KeyCode::F12 => Key::F12,
    KeyCode::Escape => Key::Escape,
    KeyCode::Enter => Key::Enter,
    // The keypad Enter sends chat like the main Enter key.
    KeyCode::NumpadEnter => Key::Enter,
    KeyCode::Tab => Key::Tab,
    KeyCode::Space => Key::Space,
    KeyCode::Backspace => Key::Backspace,
    KeyCode::Delete => Key::Delete,
    KeyCode::ArrowLeft => Key::Left,
    KeyCode::ArrowRight => Key::Right,
    KeyCode::ArrowUp => Key::Up,
    KeyCode::ArrowDown => Key::Down,
    KeyCode::Home => Key::Home,
    KeyCode::End => Key::End,
    KeyCode::PageUp => Key::PageUp,
    KeyCode::PageDown => Key::PageDown,
    KeyCode::ShiftLeft => Key::LeftShift,
    KeyCode::ShiftRight => Key::RightShift,
    KeyCode::ControlLeft => Key::LeftControl,
    KeyCode::ControlRight => Key::RightControl,
    KeyCode::AltLeft => Key::LeftAlt,
    KeyCode::AltRight => Key::RightAlt,
    KeyCode::Slash => Key::Slash,
    KeyCode::Minus => Key::Minus,
    KeyCode::Equal => Key::Equal,
    KeyCode::Comma => Key::Comma,
    KeyCode::Period => Key::Period,
    KeyCode::Semicolon => Key::Semicolon,
    KeyCode::Quote => Key::Quote,
    KeyCode::BracketLeft => Key::LeftBracket,
    KeyCode::BracketRight => Key::RightBracket,
    KeyCode::Backslash => Key::Backslash,
    KeyCode::Backquote => Key::Backquote,
    _ => return None,
  };
  Some(key)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The game key of a key code, through the physical key path.
  fn code(code: KeyCode) -> Option<Key> {
    key_of_physical(PhysicalKey::Code(code))
  }

  #[test]
  fn movement_keys_follow_their_positions() {
    assert_eq!(code(KeyCode::KeyW), Some(Key::W));
    assert_eq!(code(KeyCode::KeyA), Some(Key::A));
    assert_eq!(code(KeyCode::KeyS), Some(Key::S));
    assert_eq!(code(KeyCode::KeyD), Some(Key::D));
    assert_eq!(code(KeyCode::Space), Some(Key::Space));
    assert_eq!(code(KeyCode::ShiftLeft), Some(Key::LeftShift));
    assert_eq!(code(KeyCode::ControlLeft), Some(Key::LeftControl));
  }

  #[test]
  fn hotbar_and_debug_keys_map() {
    assert_eq!(code(KeyCode::Digit1), Some(Key::Digit1));
    assert_eq!(code(KeyCode::Digit9), Some(Key::Digit9));
    assert_eq!(code(KeyCode::F1), Some(Key::F1));
    assert_eq!(code(KeyCode::F3), Some(Key::F3));
    assert_eq!(code(KeyCode::F5), Some(Key::F5));
  }

  #[test]
  fn arrows_and_brackets_map() {
    assert_eq!(code(KeyCode::ArrowUp), Some(Key::Up));
    assert_eq!(code(KeyCode::BracketLeft), Some(Key::LeftBracket));
    assert_eq!(code(KeyCode::Slash), Some(Key::Slash));
  }

  #[test]
  fn unbound_codes_are_none() {
    assert_eq!(code(KeyCode::F13), None);
    assert_eq!(code(KeyCode::PrintScreen), None);
    assert_eq!(
      key_of_physical(PhysicalKey::Unidentified(
        winit::keyboard::NativeKeyCode::Unidentified,
      )),
      None
    );
  }

  #[test]
  fn mouse_buttons_map_to_the_three_bound_buttons() {
    assert_eq!(key_of_button(MouseButton::Left), Some(Key::MouseLeft));
    assert_eq!(key_of_button(MouseButton::Right), Some(Key::MouseRight));
    assert_eq!(key_of_button(MouseButton::Middle), Some(Key::MouseMiddle));
    assert_eq!(key_of_button(MouseButton::Back), None);
    assert_eq!(key_of_button(MouseButton::Other(7)), None);
  }

  #[test]
  fn keypad_enter_sends_chat_like_enter() {
    assert_eq!(code(KeyCode::Enter), Some(Key::Enter));
    assert_eq!(code(KeyCode::NumpadEnter), Some(Key::Enter));
  }

  #[test]
  fn editing_keys_map_to_their_game_keys() {
    assert_eq!(code(KeyCode::Escape), Some(Key::Escape));
    assert_eq!(code(KeyCode::Tab), Some(Key::Tab));
    assert_eq!(code(KeyCode::Backspace), Some(Key::Backspace));
    assert_eq!(code(KeyCode::Delete), Some(Key::Delete));
    assert_eq!(code(KeyCode::Home), Some(Key::Home));
    assert_eq!(code(KeyCode::End), Some(Key::End));
    assert_eq!(code(KeyCode::PageUp), Some(Key::PageUp));
    assert_eq!(code(KeyCode::PageDown), Some(Key::PageDown));
  }

  #[test]
  fn arrows_and_modifiers_keep_their_side() {
    assert_eq!(code(KeyCode::ArrowLeft), Some(Key::Left));
    assert_eq!(code(KeyCode::ArrowRight), Some(Key::Right));
    assert_eq!(code(KeyCode::ArrowDown), Some(Key::Down));
    assert_eq!(code(KeyCode::ShiftRight), Some(Key::RightShift));
    assert_eq!(code(KeyCode::ControlRight), Some(Key::RightControl));
    assert_eq!(code(KeyCode::AltLeft), Some(Key::LeftAlt));
    assert_eq!(code(KeyCode::AltRight), Some(Key::RightAlt));
  }

  #[test]
  fn punctuation_keys_follow_their_positions() {
    assert_eq!(code(KeyCode::Minus), Some(Key::Minus));
    assert_eq!(code(KeyCode::Equal), Some(Key::Equal));
    assert_eq!(code(KeyCode::Comma), Some(Key::Comma));
    assert_eq!(code(KeyCode::Period), Some(Key::Period));
    assert_eq!(code(KeyCode::Semicolon), Some(Key::Semicolon));
    assert_eq!(code(KeyCode::Quote), Some(Key::Quote));
    assert_eq!(code(KeyCode::BracketRight), Some(Key::RightBracket));
    assert_eq!(code(KeyCode::Backslash), Some(Key::Backslash));
    assert_eq!(code(KeyCode::Backquote), Some(Key::Backquote));
  }
}
