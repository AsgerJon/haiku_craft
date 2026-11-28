//! Action: the bindable player and debug actions (Spec 12.10.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An action a key or mouse button can be bound to (Spec 12.10.1).
///
/// The F3 debug combinations are actions too, since the letter keys
/// are rebindable debug actions (Spec 12.10.2). Each variant notes its
/// default key and the line of Spec 12.10.1 or 12.10.2 it comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
  /// Walk forward, default W (L5834).
  WalkForward,
  /// Strafe left, default A (L5835).
  StrafeLeft,
  /// Walk backward, default S (L5836).
  WalkBackward,
  /// Strafe right, default D (L5837).
  StrafeRight,
  /// Jump, default Space (L5838).
  Jump,
  /// Sneak, default Left Shift (L5839).
  Sneak,
  /// Sprint, default Left Control (L5840).
  Sprint,
  /// Attack or destroy, default left mouse button (L5841).
  Attack,
  /// Use the held item or place a block, default right button (L5842).
  UseItem,
  /// Pick the looked-at block, default middle mouse button (L5843).
  PickBlock,
  /// Open or close the inventory, default E (L5844).
  Inventory,
  /// Swap the held item with the off hand, default F (L5845).
  SwapOffHand,
  /// Drop the selected item, default Q (L5846).
  DropItem,
  /// Select hotbar slot 1, default key 1 (L5847).
  Hotbar1,
  /// Select hotbar slot 2, default key 2 (L5847).
  Hotbar2,
  /// Select hotbar slot 3, default key 3 (L5847).
  Hotbar3,
  /// Select hotbar slot 4, default key 4 (L5847).
  Hotbar4,
  /// Select hotbar slot 5, default key 5 (L5847).
  Hotbar5,
  /// Select hotbar slot 6, default key 6 (L5847).
  Hotbar6,
  /// Select hotbar slot 7, default key 7 (L5847).
  Hotbar7,
  /// Select hotbar slot 8, default key 8 (L5847).
  Hotbar8,
  /// Select hotbar slot 9, default key 9 (L5847).
  Hotbar9,
  /// Open the chat line, default T (L5848).
  OpenChat,
  /// Open the command line, default slash (L5849).
  OpenCommand,
  /// Take a screenshot, default F2 (L5853).
  TakeScreenshot,
  /// Cycle the camera perspective, default F5 (L5854).
  TogglePerspective,
  /// Hide or show the interface, default F1 (L5859).
  ToggleGui,
  /// The debug modifier, default F3 (L5865).
  DebugOverlay,
  /// Show hitboxes, F3 with B (L5877).
  DebugHitboxes,
  /// Copy the location as a teleport command, F3 with C (L5878).
  DebugCopyLocation,
  /// Clear the chat, F3 with D (L5879).
  DebugClearChat,
  /// Show chunk boundaries, F3 with G (L5880).
  DebugChunkBorders,
  /// Toggle advanced tooltips, F3 with H (L5881).
  DebugAdvancedTooltips,
  /// Cycle between the previous game mode and Spectator, F3 with N
  /// (L5884).
  DebugCycleGameMode,
  /// Toggle pause on lost focus, F3 with P (L5885).
  DebugPauseOnFocusLoss,
  /// Print the shortcut list to chat, F3 with Q (L5886).
  DebugShortcutList,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Action {
  /// Every action, in the order of the binding table (Spec 12.10.1; R119).
  pub const ALL: [Action; 36] = [
    Action::WalkForward,
    Action::StrafeLeft,
    Action::WalkBackward,
    Action::StrafeRight,
    Action::Jump,
    Action::Sneak,
    Action::Sprint,
    Action::Attack,
    Action::UseItem,
    Action::PickBlock,
    Action::Inventory,
    Action::SwapOffHand,
    Action::DropItem,
    Action::Hotbar1,
    Action::Hotbar2,
    Action::Hotbar3,
    Action::Hotbar4,
    Action::Hotbar5,
    Action::Hotbar6,
    Action::Hotbar7,
    Action::Hotbar8,
    Action::Hotbar9,
    Action::OpenChat,
    Action::OpenCommand,
    Action::TakeScreenshot,
    Action::TogglePerspective,
    Action::ToggleGui,
    Action::DebugOverlay,
    Action::DebugHitboxes,
    Action::DebugCopyLocation,
    Action::DebugClearChat,
    Action::DebugChunkBorders,
    Action::DebugAdvancedTooltips,
    Action::DebugCycleGameMode,
    Action::DebugPauseOnFocusLoss,
    Action::DebugShortcutList,
  ];

  /// The snake_case name this action has in the settings file.
  pub fn name(self) -> &'static str {
    match self {
      Action::WalkForward => "walk_forward",
      Action::StrafeLeft => "strafe_left",
      Action::WalkBackward => "walk_backward",
      Action::StrafeRight => "strafe_right",
      Action::Jump => "jump",
      Action::Sneak => "sneak",
      Action::Sprint => "sprint",
      Action::Attack => "attack",
      Action::UseItem => "use_item",
      Action::PickBlock => "pick_block",
      Action::Inventory => "inventory",
      Action::SwapOffHand => "swap_off_hand",
      Action::DropItem => "drop_item",
      Action::Hotbar1 => "hotbar_1",
      Action::Hotbar2 => "hotbar_2",
      Action::Hotbar3 => "hotbar_3",
      Action::Hotbar4 => "hotbar_4",
      Action::Hotbar5 => "hotbar_5",
      Action::Hotbar6 => "hotbar_6",
      Action::Hotbar7 => "hotbar_7",
      Action::Hotbar8 => "hotbar_8",
      Action::Hotbar9 => "hotbar_9",
      Action::OpenChat => "open_chat",
      Action::OpenCommand => "open_command",
      Action::TakeScreenshot => "take_screenshot",
      Action::TogglePerspective => "toggle_perspective",
      Action::ToggleGui => "toggle_gui",
      Action::DebugOverlay => "debug_overlay",
      Action::DebugHitboxes => "debug_hitboxes",
      Action::DebugCopyLocation => "debug_copy_location",
      Action::DebugClearChat => "debug_clear_chat",
      Action::DebugChunkBorders => "debug_chunk_borders",
      Action::DebugAdvancedTooltips => "debug_advanced_tooltips",
      Action::DebugCycleGameMode => "debug_cycle_game_mode",
      Action::DebugPauseOnFocusLoss => "debug_pause_on_focus_loss",
      Action::DebugShortcutList => "debug_shortcut_list",
    }
  }

  /// The action whose settings-file name is `n`, or `None`.
  pub fn from_name(n: &str) -> Option<Action> {
    Action::ALL.into_iter().find(|a| a.name() == n)
  }

  /// The zero-based hotbar slot this action selects, or `None`.
  ///
  /// Keys 1 to 9 select slots 0 to 8 (Spec 12.10.1, L5847).
  pub fn hotbar_slot(self) -> Option<u8> {
    match self {
      Action::Hotbar1 => Some(0),
      Action::Hotbar2 => Some(1),
      Action::Hotbar3 => Some(2),
      Action::Hotbar4 => Some(3),
      Action::Hotbar5 => Some(4),
      Action::Hotbar6 => Some(5),
      Action::Hotbar7 => Some(6),
      Action::Hotbar8 => Some(7),
      Action::Hotbar9 => Some(8),
      _ => None,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn names_round_trip_and_are_unique() {
    assert_eq!(Action::ALL.len(), 36);
    for action in Action::ALL {
      assert_eq!(Action::from_name(action.name()), Some(action));
    }
    assert_eq!(Action::from_name("Sprint"), None);
  }

  #[test]
  fn spec_12_10_1_hotbar_keys_select_slots_0_to_8() {
    let slots: Vec<u8> = Action::ALL
      .into_iter()
      .filter_map(Action::hotbar_slot)
      .collect();
    assert_eq!(slots, (0..9).collect::<Vec<u8>>());
    assert_eq!(Action::Sprint.hotbar_slot(), None);
  }

  #[test]
  fn spec_12_10_2_debug_letters_are_debug_actions() {
    assert_eq!(Action::DebugHitboxes.name(), "debug_hitboxes");
    assert_eq!(Action::DebugShortcutList.name(), "debug_shortcut_list");
  }
}
