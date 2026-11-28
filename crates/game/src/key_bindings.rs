//! KeyBindings: the key or button bound to each action (12.9.4, 12.10).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::action::Action;
use crate::key::Key;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The key or mouse button bound to each action (12.9.4, 12.10.1).
///
/// A binding is one physical key or button, and `None` is unbound. The
/// table has one entry per `Action::ALL` value, in that order. Debug
/// actions other than the F3 overlay are chords: they are bound to a
/// letter that works while F3 is held (12.10.2), so a chord and a plain
/// action may share a letter without a conflict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBindings {
  keys: Vec<Option<Key>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl KeyBindings {
  /// The default bindings of Spec 12.10.1 and 12.10.2.
  pub fn new() -> KeyBindings {
    KeyBindings {
      keys: Action::ALL.iter().copied().map(default_key).collect(),
    }
  }

  /// The key bound to `action`, or `None` when it is unbound.
  ///
  /// # Panics
  ///
  /// Never: the table holds every action of `Action::ALL`.
  pub fn key(&self, action: Action) -> Option<Key> {
    self.keys[slot(action)]
  }

  /// Binds `action` to `key`, or unbinds it with `None`.
  ///
  /// Binding a key that another action uses is allowed; the Controls
  /// screen shows that as a conflict (12.9.4).
  ///
  /// # Panics
  ///
  /// Never: the table holds every action of `Action::ALL`.
  pub fn set(&mut self, action: Action, key: Option<Key>) {
    self.keys[slot(action)] = key;
  }

  /// Restores the default binding of `action` (the row Reset button).
  ///
  /// # Panics
  ///
  /// Never: the table holds every action of `Action::ALL`.
  pub fn reset_action(&mut self, action: Action) {
    self.set(action, default_key(action));
  }

  /// Restores every default binding (the Reset Keys button, 12.9.4).
  pub fn reset(&mut self) {
    *self = KeyBindings::new();
  }

  /// Every action with its binding, in `Action::ALL` order.
  pub fn iter(&self) -> impl Iterator<Item = (Action, Option<Key>)> + '_ {
    Action::ALL.iter().copied().zip(self.keys.iter().copied())
  }

  /// The actions bound to `key`, in `Action::ALL` order.
  pub fn actions_for(&self, key: Key) -> Vec<Action> {
    self
      .iter()
      .filter(|(_, bound)| *bound == Some(key))
      .map(|(action, _)| action)
      .collect()
  }

  /// The other actions that clash with the binding of `action`.
  ///
  /// Two actions clash when they share a key and are both plain or both
  /// chords; a chord never clashes with a plain action, since the F3
  /// key tells them apart. Empty when `action` is unbound.
  ///
  /// # Panics
  ///
  /// Never: the table holds every action of `Action::ALL`.
  pub fn conflicts(&self, action: Action) -> Vec<Action> {
    let Some(key) = self.key(action) else {
      return Vec::new();
    };
    self
      .iter()
      .filter(|(other, bound)| {
        *other != action
          && *bound == Some(key)
          && is_chord(*other) == is_chord(action)
      })
      .map(|(other, _)| other)
      .collect()
  }
}

impl Default for KeyBindings {
  fn default() -> KeyBindings {
    KeyBindings::new()
  }
}

/// Whether `action` is a chord: a debug action that needs F3 held.
///
/// The F3 overlay itself is a plain action (12.10.1 Debug row).
fn is_chord(action: Action) -> bool {
  matches!(
    action,
    Action::DebugHitboxes
      | Action::DebugCopyLocation
      | Action::DebugClearChat
      | Action::DebugChunkBorders
      | Action::DebugAdvancedTooltips
      | Action::DebugCycleGameMode
      | Action::DebugPauseOnFocusLoss
      | Action::DebugShortcutList
  )
}

/// The position of `action` in the table: its place in `Action::ALL`.
///
/// # Panics
///
/// Never: `Action::ALL` lists every action.
fn slot(action: Action) -> usize {
  Action::ALL
    .iter()
    .position(|listed| *listed == action)
    .expect("every action is listed in Action::ALL")
}

/// The default binding of `action` (L5834 to L5871, L5876 to L5894).
///
/// Chords hold the letter they are pressed with while F3 is held.
/// Spec bindings that have no `Action` (multiplayer, creative, and the
/// other absent rows of 12.10) have no entry here.
fn default_key(action: Action) -> Option<Key> {
  match action {
    Action::WalkForward => Some(Key::W),
    Action::StrafeLeft => Some(Key::A),
    Action::WalkBackward => Some(Key::S),
    Action::StrafeRight => Some(Key::D),
    Action::Jump => Some(Key::Space),
    Action::Sneak => Some(Key::LeftShift),
    Action::Sprint => Some(Key::LeftControl),
    Action::Attack => Some(Key::MouseLeft),
    Action::UseItem => Some(Key::MouseRight),
    Action::PickBlock => Some(Key::MouseMiddle),
    Action::Inventory => Some(Key::E),
    Action::SwapOffHand => Some(Key::F),
    Action::DropItem => Some(Key::Q),
    Action::Hotbar1 => Some(Key::Digit1),
    Action::Hotbar2 => Some(Key::Digit2),
    Action::Hotbar3 => Some(Key::Digit3),
    Action::Hotbar4 => Some(Key::Digit4),
    Action::Hotbar5 => Some(Key::Digit5),
    Action::Hotbar6 => Some(Key::Digit6),
    Action::Hotbar7 => Some(Key::Digit7),
    Action::Hotbar8 => Some(Key::Digit8),
    Action::Hotbar9 => Some(Key::Digit9),
    Action::OpenChat => Some(Key::T),
    Action::OpenCommand => Some(Key::Slash),
    Action::TakeScreenshot => Some(Key::F2),
    Action::TogglePerspective => Some(Key::F5),
    Action::ToggleGui => Some(Key::F1),
    Action::DebugOverlay => Some(Key::F3),
    Action::DebugHitboxes => Some(Key::B),
    Action::DebugCopyLocation => Some(Key::C),
    Action::DebugClearChat => Some(Key::D),
    Action::DebugChunkBorders => Some(Key::G),
    Action::DebugAdvancedTooltips => Some(Key::H),
    Action::DebugCycleGameMode => Some(Key::N),
    Action::DebugPauseOnFocusLoss => Some(Key::P),
    Action::DebugShortcutList => Some(Key::Q),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_12_10_1_movement_and_mouse_defaults() {
    let bindings = KeyBindings::new();
    assert_eq!(bindings.key(Action::WalkForward), Some(Key::W));
    assert_eq!(bindings.key(Action::StrafeLeft), Some(Key::A));
    assert_eq!(bindings.key(Action::WalkBackward), Some(Key::S));
    assert_eq!(bindings.key(Action::StrafeRight), Some(Key::D));
    assert_eq!(bindings.key(Action::Jump), Some(Key::Space));
    assert_eq!(bindings.key(Action::Sneak), Some(Key::LeftShift));
    assert_eq!(bindings.key(Action::Sprint), Some(Key::LeftControl));
    assert_eq!(bindings.key(Action::Attack), Some(Key::MouseLeft));
    assert_eq!(bindings.key(Action::UseItem), Some(Key::MouseRight));
    assert_eq!(bindings.key(Action::PickBlock), Some(Key::MouseMiddle));
  }

  #[test]
  fn spec_12_10_1_inventory_hotbar_and_misc_defaults() {
    let bindings = KeyBindings::new();
    assert_eq!(bindings.key(Action::Inventory), Some(Key::E));
    assert_eq!(bindings.key(Action::SwapOffHand), Some(Key::F));
    assert_eq!(bindings.key(Action::DropItem), Some(Key::Q));
    assert_eq!(bindings.key(Action::Hotbar1), Some(Key::Digit1));
    assert_eq!(bindings.key(Action::Hotbar9), Some(Key::Digit9));
    assert_eq!(bindings.key(Action::OpenChat), Some(Key::T));
    assert_eq!(bindings.key(Action::OpenCommand), Some(Key::Slash));
    assert_eq!(bindings.key(Action::TakeScreenshot), Some(Key::F2));
    assert_eq!(bindings.key(Action::TogglePerspective), Some(Key::F5));
    assert_eq!(bindings.key(Action::ToggleGui), Some(Key::F1));
  }

  #[test]
  fn spec_12_10_2_debug_keys_are_f3_and_its_chords() {
    let bindings = KeyBindings::new();
    assert_eq!(bindings.key(Action::DebugOverlay), Some(Key::F3));
    assert_eq!(bindings.key(Action::DebugHitboxes), Some(Key::B));
    assert_eq!(bindings.key(Action::DebugCopyLocation), Some(Key::C));
    assert_eq!(bindings.key(Action::DebugShortcutList), Some(Key::Q));
  }

  #[test]
  fn spec_12_10_1_default_bindings_do_not_clash() {
    let bindings = KeyBindings::new();
    for action in Action::ALL {
      assert!(
        bindings.conflicts(action).is_empty(),
        "{action:?} clashes by default"
      );
    }
  }

  #[test]
  fn spec_12_9_4_a_plain_key_reused_is_a_conflict() {
    let mut bindings = KeyBindings::new();
    bindings.set(Action::SwapOffHand, Some(Key::Q));
    assert_eq!(
      bindings.conflicts(Action::SwapOffHand),
      vec![Action::DropItem]
    );
    assert_eq!(
      bindings.actions_for(Key::Q),
      vec![
        Action::SwapOffHand,
        Action::DropItem,
        Action::DebugShortcutList,
      ]
    );
  }

  #[test]
  fn spec_12_9_4_unbound_action_clashes_with_nothing() {
    let mut bindings = KeyBindings::new();
    bindings.set(Action::Sneak, None);
    assert_eq!(bindings.key(Action::Sneak), None);
    assert!(bindings.conflicts(Action::Sneak).is_empty());
  }

  #[test]
  fn spec_12_9_4_reset_restores_every_default() {
    let mut bindings = KeyBindings::new();
    bindings.set(Action::Jump, Some(Key::Enter));
    bindings.reset_action(Action::Jump);
    assert_eq!(bindings.key(Action::Jump), Some(Key::Space));
    bindings.set(Action::Jump, None);
    bindings.set(Action::Attack, Some(Key::X));
    bindings.reset();
    assert_eq!(bindings, KeyBindings::new());
  }
}
