//! Key: physical keys and mouse buttons (12.10).
//!
//! Key codes are physical positions (Spec 12.10, L5830), so a binding
//! follows the key position rather than the keyboard layout. The names
//! are the text of the Key Binds screen and of the options file.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A physical key or a mouse button (Spec 12.10.1, L5830).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
  /// The A key.
  A,
  /// The B key.
  B,
  /// The C key.
  C,
  /// The D key.
  D,
  /// The E key.
  E,
  /// The F key.
  F,
  /// The G key.
  G,
  /// The H key.
  H,
  /// The I key.
  I,
  /// The J key.
  J,
  /// The K key.
  K,
  /// The L key.
  L,
  /// The M key.
  M,
  /// The N key.
  N,
  /// The O key.
  O,
  /// The P key.
  P,
  /// The Q key.
  Q,
  /// The R key.
  R,
  /// The S key.
  S,
  /// The T key.
  T,
  /// The U key.
  U,
  /// The V key.
  V,
  /// The W key.
  W,
  /// The X key.
  X,
  /// The Y key.
  Y,
  /// The Z key.
  Z,
  /// The 0 key on the number row.
  Digit0,
  /// The 1 key on the number row.
  Digit1,
  /// The 2 key on the number row.
  Digit2,
  /// The 3 key on the number row.
  Digit3,
  /// The 4 key on the number row.
  Digit4,
  /// The 5 key on the number row.
  Digit5,
  /// The 6 key on the number row.
  Digit6,
  /// The 7 key on the number row.
  Digit7,
  /// The 8 key on the number row.
  Digit8,
  /// The 9 key on the number row.
  Digit9,
  /// The F1 function key.
  F1,
  /// The F2 function key.
  F2,
  /// The F3 function key.
  F3,
  /// The F4 function key.
  F4,
  /// The F5 function key.
  F5,
  /// The F6 function key.
  F6,
  /// The F7 function key.
  F7,
  /// The F8 function key.
  F8,
  /// The F9 function key.
  F9,
  /// The F10 function key.
  F10,
  /// The F11 function key.
  F11,
  /// The F12 function key.
  F12,
  /// The Escape key.
  Escape,
  /// The Enter key.
  Enter,
  /// The Tab key.
  Tab,
  /// The space bar.
  Space,
  /// The Backspace key.
  Backspace,
  /// The Delete key.
  Delete,
  /// The left arrow key.
  Left,
  /// The right arrow key.
  Right,
  /// The up arrow key.
  Up,
  /// The down arrow key.
  Down,
  /// The Home key.
  Home,
  /// The End key.
  End,
  /// The Page Up key.
  PageUp,
  /// The Page Down key.
  PageDown,
  /// The left Shift key.
  LeftShift,
  /// The right Shift key.
  RightShift,
  /// The left Control key.
  LeftControl,
  /// The right Control key.
  RightControl,
  /// The left Alt key.
  LeftAlt,
  /// The right Alt key.
  RightAlt,
  /// The slash key, which opens a command (L5849).
  Slash,
  /// The minus key.
  Minus,
  /// The equals key.
  Equal,
  /// The comma key.
  Comma,
  /// The period key.
  Period,
  /// The semicolon key.
  Semicolon,
  /// The apostrophe key.
  Quote,
  /// The left square bracket key.
  LeftBracket,
  /// The right square bracket key.
  RightBracket,
  /// The backslash key.
  Backslash,
  /// The grave accent key, above Tab.
  Backquote,
  /// The left mouse button.
  MouseLeft,
  /// The right mouse button.
  MouseRight,
  /// The middle mouse button.
  MouseMiddle,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Key {
  /// Every key in declaration order (structural constant, R119).
  pub const ALL: [Key; 82] = [
    Key::A,
    Key::B,
    Key::C,
    Key::D,
    Key::E,
    Key::F,
    Key::G,
    Key::H,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::M,
    Key::N,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::V,
    Key::W,
    Key::X,
    Key::Y,
    Key::Z,
    Key::Digit0,
    Key::Digit1,
    Key::Digit2,
    Key::Digit3,
    Key::Digit4,
    Key::Digit5,
    Key::Digit6,
    Key::Digit7,
    Key::Digit8,
    Key::Digit9,
    Key::F1,
    Key::F2,
    Key::F3,
    Key::F4,
    Key::F5,
    Key::F6,
    Key::F7,
    Key::F8,
    Key::F9,
    Key::F10,
    Key::F11,
    Key::F12,
    Key::Escape,
    Key::Enter,
    Key::Tab,
    Key::Space,
    Key::Backspace,
    Key::Delete,
    Key::Left,
    Key::Right,
    Key::Up,
    Key::Down,
    Key::Home,
    Key::End,
    Key::PageUp,
    Key::PageDown,
    Key::LeftShift,
    Key::RightShift,
    Key::LeftControl,
    Key::RightControl,
    Key::LeftAlt,
    Key::RightAlt,
    Key::Slash,
    Key::Minus,
    Key::Equal,
    Key::Comma,
    Key::Period,
    Key::Semicolon,
    Key::Quote,
    Key::LeftBracket,
    Key::RightBracket,
    Key::Backslash,
    Key::Backquote,
    Key::MouseLeft,
    Key::MouseRight,
    Key::MouseMiddle,
  ];

  /// The display and options-file name of this key.
  ///
  /// The names are unique, so `from_name` inverts this function.
  pub fn name(self) -> &'static str {
    match self {
      Key::A => "A",
      Key::B => "B",
      Key::C => "C",
      Key::D => "D",
      Key::E => "E",
      Key::F => "F",
      Key::G => "G",
      Key::H => "H",
      Key::I => "I",
      Key::J => "J",
      Key::K => "K",
      Key::L => "L",
      Key::M => "M",
      Key::N => "N",
      Key::O => "O",
      Key::P => "P",
      Key::Q => "Q",
      Key::R => "R",
      Key::S => "S",
      Key::T => "T",
      Key::U => "U",
      Key::V => "V",
      Key::W => "W",
      Key::X => "X",
      Key::Y => "Y",
      Key::Z => "Z",
      Key::Digit0 => "0",
      Key::Digit1 => "1",
      Key::Digit2 => "2",
      Key::Digit3 => "3",
      Key::Digit4 => "4",
      Key::Digit5 => "5",
      Key::Digit6 => "6",
      Key::Digit7 => "7",
      Key::Digit8 => "8",
      Key::Digit9 => "9",
      Key::F1 => "F1",
      Key::F2 => "F2",
      Key::F3 => "F3",
      Key::F4 => "F4",
      Key::F5 => "F5",
      Key::F6 => "F6",
      Key::F7 => "F7",
      Key::F8 => "F8",
      Key::F9 => "F9",
      Key::F10 => "F10",
      Key::F11 => "F11",
      Key::F12 => "F12",
      Key::Escape => "Escape",
      Key::Enter => "Enter",
      Key::Tab => "Tab",
      Key::Space => "Space",
      Key::Backspace => "Backspace",
      Key::Delete => "Delete",
      Key::Left => "Left Arrow",
      Key::Right => "Right Arrow",
      Key::Up => "Up Arrow",
      Key::Down => "Down Arrow",
      Key::Home => "Home",
      Key::End => "End",
      Key::PageUp => "Page Up",
      Key::PageDown => "Page Down",
      Key::LeftShift => "Left Shift",
      Key::RightShift => "Right Shift",
      Key::LeftControl => "Left Ctrl",
      Key::RightControl => "Right Ctrl",
      Key::LeftAlt => "Left Alt",
      Key::RightAlt => "Right Alt",
      Key::Slash => "/",
      Key::Minus => "-",
      Key::Equal => "=",
      Key::Comma => ",",
      Key::Period => ".",
      Key::Semicolon => ";",
      Key::Quote => "'",
      Key::LeftBracket => "[",
      Key::RightBracket => "]",
      Key::Backslash => "\\",
      Key::Backquote => "`",
      Key::MouseLeft => "Left Mouse Button",
      Key::MouseRight => "Right Mouse Button",
      Key::MouseMiddle => "Middle Mouse Button",
    }
  }

  /// The key with the given name, or `None` when no key has it.
  ///
  /// The match is exact and case-sensitive.
  pub fn from_name(n: &str) -> Option<Key> {
    Key::ALL.iter().copied().find(|key| key.name() == n)
  }

  /// Whether this is a mouse button, and not a keyboard key (R562).
  ///
  /// APPROX: the three buttons of this type are the mouse buttons, and
  /// every other key counts as a keyboard key. The owner's issue
  /// right_click tells the two devices apart and names no key.
  pub fn is_mouse(self) -> bool {
    matches!(self, Key::MouseLeft | Key::MouseRight | Key::MouseMiddle)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn spec_12_10_1_names_are_unique() {
    let names: HashSet<&str> = Key::ALL.iter().map(|k| k.name()).collect();
    assert_eq!(names.len(), Key::ALL.len());
  }

  #[test]
  fn spec_12_10_1_from_name_inverts_name() {
    for key in Key::ALL {
      assert_eq!(Key::from_name(key.name()), Some(key));
    }
  }

  #[test]
  fn spec_12_10_1_unknown_names_are_none() {
    assert_eq!(Key::from_name(""), None);
    assert_eq!(Key::from_name("w"), None);
    assert_eq!(Key::from_name("Left"), None);
  }

  #[test]
  fn spec_12_10_1_default_bindings_have_their_names() {
    assert_eq!(Key::W.name(), "W");
    assert_eq!(Key::Space.name(), "Space");
    assert_eq!(Key::LeftShift.name(), "Left Shift");
    assert_eq!(Key::LeftControl.name(), "Left Ctrl");
    assert_eq!(Key::T.name(), "T");
    assert_eq!(Key::Slash.name(), "/");
    assert_eq!(Key::F1.name(), "F1");
    assert_eq!(Key::F3.name(), "F3");
    assert_eq!(Key::MouseLeft.name(), "Left Mouse Button");
    assert_eq!(Key::from_name("Digit1"), None);
    assert_eq!(Key::from_name("1"), Some(Key::Digit1));
  }

  #[test]
  fn r562_the_three_mouse_buttons_are_the_only_mouse_keys() {
    let mice: Vec<Key> =
      Key::ALL.iter().copied().filter(|k| k.is_mouse()).collect();
    assert_eq!(
      mice,
      vec![Key::MouseLeft, Key::MouseRight, Key::MouseMiddle]
    );
  }
}
