//! UiSprite: the interface pictures a resource pack can replace (spec
//! 11.7.2, R195).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A picture of the game's interface that a resource pack may replace
/// (spec 11.7.2, R195). The file is `path()` under the pack root. When no
/// pack in the stack has the file, the game draws its own built-in look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UiSprite {
  /// The crosshair at the centre of the screen.
  Crosshair,
  /// The hotbar background.
  Hotbar,
  /// The frame around the selected hotbar slot.
  HotbarSelection,
  /// The highlight behind a hovered or selected inventory slot.
  SlotHighlightBack,
  /// The highlight over a hovered or selected inventory slot.
  SlotHighlightFront,
  /// The empty experience bar.
  ExperienceBack,
  /// The filled part of the experience bar.
  ExperienceFront,
  /// The empty heart container.
  HeartContainer,
  /// A full heart.
  HeartFull,
  /// A half heart.
  HeartHalf,
  /// An empty hunger icon.
  FoodEmpty,
  /// A half hunger icon.
  FoodHalf,
  /// A full hunger icon.
  FoodFull,
  /// An empty armour icon.
  ArmourEmpty,
  /// A half armour icon.
  ArmourHalf,
  /// A full armour icon.
  ArmourFull,
  /// The backdrop of the in-world menus, drawn over the frame.
  InworldBackground,
  /// The tiled panel behind a list or a dialog (spec 12.1.4).
  MenuListBackground,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UiSprite {
  /// Every interface picture, in index order.
  pub(crate) const ALL: [UiSprite; 18] = [
    UiSprite::Crosshair,
    UiSprite::Hotbar,
    UiSprite::HotbarSelection,
    UiSprite::SlotHighlightBack,
    UiSprite::SlotHighlightFront,
    UiSprite::ExperienceBack,
    UiSprite::ExperienceFront,
    UiSprite::HeartContainer,
    UiSprite::HeartFull,
    UiSprite::HeartHalf,
    UiSprite::FoodEmpty,
    UiSprite::FoodHalf,
    UiSprite::FoodFull,
    UiSprite::ArmourEmpty,
    UiSprite::ArmourHalf,
    UiSprite::ArmourFull,
    UiSprite::InworldBackground,
    UiSprite::MenuListBackground,
  ];

  /// The position of this picture in `ALL`.
  pub(crate) fn index(self) -> usize {
    self as usize
  }

  /// The file of this picture, from the root of a pack.
  pub(crate) fn path(self) -> &'static str {
    match self {
      UiSprite::Crosshair => {
        "assets/minecraft/textures/gui/sprites/hud/crosshair.png"
      }
      UiSprite::Hotbar => {
        "assets/minecraft/textures/gui/sprites/hud/hotbar.png"
      }
      UiSprite::HotbarSelection => {
        "assets/minecraft/textures/gui/sprites/hud/hotbar_selection.png"
      }
      UiSprite::SlotHighlightBack => {
        "assets/minecraft/textures/gui/sprites/container/\
         slot_highlight_back.png"
      }
      UiSprite::SlotHighlightFront => {
        "assets/minecraft/textures/gui/sprites/container/\
         slot_highlight_front.png"
      }
      UiSprite::ExperienceBack => {
        "assets/minecraft/textures/gui/sprites/hud/\
         experience_bar_background.png"
      }
      UiSprite::ExperienceFront => {
        "assets/minecraft/textures/gui/sprites/hud/\
         experience_bar_progress.png"
      }
      UiSprite::HeartContainer => {
        "assets/minecraft/textures/gui/sprites/hud/heart/container.png"
      }
      UiSprite::HeartFull => {
        "assets/minecraft/textures/gui/sprites/hud/heart/full.png"
      }
      UiSprite::HeartHalf => {
        "assets/minecraft/textures/gui/sprites/hud/heart/half.png"
      }
      UiSprite::FoodEmpty => {
        "assets/minecraft/textures/gui/sprites/hud/food_empty.png"
      }
      UiSprite::FoodHalf => {
        "assets/minecraft/textures/gui/sprites/hud/food_half.png"
      }
      UiSprite::FoodFull => {
        "assets/minecraft/textures/gui/sprites/hud/food_full.png"
      }
      UiSprite::ArmourEmpty => {
        "assets/minecraft/textures/gui/sprites/hud/armor_empty.png"
      }
      UiSprite::ArmourHalf => {
        "assets/minecraft/textures/gui/sprites/hud/armor_half.png"
      }
      UiSprite::ArmourFull => {
        "assets/minecraft/textures/gui/sprites/hud/armor_full.png"
      }
      UiSprite::InworldBackground => {
        "assets/minecraft/textures/gui/inworld_menu_background.png"
      }
      UiSprite::MenuListBackground => {
        "assets/minecraft/textures/gui/menu_list_background.png"
      }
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
  fn every_picture_sits_at_its_index() {
    for (position, sprite) in UiSprite::ALL.iter().enumerate() {
      assert_eq!(sprite.index(), position, "{sprite:?} is out of place");
    }
  }

  #[test]
  fn every_picture_is_a_png_under_the_textures_folder() {
    for sprite in UiSprite::ALL {
      let path = sprite.path();
      assert!(
        path.starts_with("assets/minecraft/textures/"),
        "{path} is not under the textures folder"
      );
      assert!(path.ends_with(".png"), "{path} is not a PNG");
    }
  }
}
