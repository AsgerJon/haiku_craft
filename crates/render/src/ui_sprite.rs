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
  /// The sheet of the font: a grid of 16 by 16 glyphs (R569).
  FontAscii,
  /// A button that can be pressed (R569).
  Button,
  /// A button under the pointer (R569).
  ButtonHighlighted,
  /// A button that cannot be pressed (R569).
  ButtonDisabled,
  /// The track of a slider (R569).
  Slider,
  /// The track of a slider under the pointer (R569).
  SliderHighlighted,
  /// The handle of a slider (R569).
  SliderHandle,
  /// The handle of a slider under the pointer (R569).
  SliderHandleHighlighted,
  /// A text field (R569).
  TextField,
  /// A text field that takes typed text (R569).
  TextFieldHighlighted,
  /// The window of the player inventory (R569).
  WindowInventory,
  /// The window of a chest of up to six rows (R569).
  WindowGeneric54,
  /// The window of a Shulker Box (R569).
  WindowShulkerBox,
  /// The window of a Furnace (R569).
  WindowFurnace,
  /// The window of a Blast Furnace (R569).
  WindowBlastFurnace,
  /// The window of a Smoker (R569).
  WindowSmoker,
  /// The window of a Brewing Stand (R569).
  WindowBrewingStand,
  /// The window of a Grindstone (R569).
  WindowGrindstone,
  /// The window of a Smithing Table (R569).
  WindowSmithing,
  /// The filled progress arrow of a Furnace (R569).
  FurnaceBurn,
  /// The lit flame of a Furnace (R569).
  FurnaceLit,
  /// The filled progress arrow of a Blast Furnace (R569).
  BlastFurnaceBurn,
  /// The lit flame of a Blast Furnace (R569).
  BlastFurnaceLit,
  /// The filled progress arrow of a Smoker (R569).
  SmokerBurn,
  /// The lit flame of a Smoker (R569).
  SmokerLit,
  /// The filled progress arrow of a Brewing Stand (R569).
  BrewProgress,
  /// The bubbles of a Brewing Stand at work (R569).
  BrewBubbles,
  /// The filled fuel gauge of a Brewing Stand (R569).
  BrewFuel,
  /// The frame of the icon of a status effect (SS 8; R597).
  EffectBack,
  /// The frame of the icon of an effect from a beacon (SS 8; R597).
  EffectBackAmbient,
  /// The window of a Loom (R652).
  WindowLoom,
  /// A button of the Loom with a pattern on it (R652).
  LoomPattern,
  /// The same under the pointer (R652).
  LoomPatternHovered,
  /// The same when its pattern is chosen (R652).
  LoomPatternChosen,
  /// The scroller of the Loom (R652).
  LoomScroller,
  /// The scroller of the Loom with nothing to scroll (R652).
  LoomScrollerOff,
  /// The empty bar of steel, for the locked bar of the dragon (R646).
  BossWhiteBack,
  /// The filled bar of steel (R646).
  BossWhiteFront,
  /// The empty bar in magenta, for the pieces of her heart (R646).
  BossPinkBack,
  /// The filled bar in magenta (R646).
  BossPinkFront,
  /// The empty bar of a crystal that floats or falls (R646).
  BossPurpleBack,
  /// The filled bar of such a crystal (R646).
  BossPurpleFront,
  /// The empty bar of a crystal whose time runs down (R646).
  BossRedBack,
  /// The filled bar of such a crystal (R646).
  BossRedFront,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UiSprite {
  /// Every interface picture, in index order.
  pub(crate) const ALL: [UiSprite; 62] = [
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
    UiSprite::FontAscii,
    UiSprite::Button,
    UiSprite::ButtonHighlighted,
    UiSprite::ButtonDisabled,
    UiSprite::Slider,
    UiSprite::SliderHighlighted,
    UiSprite::SliderHandle,
    UiSprite::SliderHandleHighlighted,
    UiSprite::TextField,
    UiSprite::TextFieldHighlighted,
    UiSprite::WindowInventory,
    UiSprite::WindowGeneric54,
    UiSprite::WindowShulkerBox,
    UiSprite::WindowFurnace,
    UiSprite::WindowBlastFurnace,
    UiSprite::WindowSmoker,
    UiSprite::WindowBrewingStand,
    UiSprite::WindowGrindstone,
    UiSprite::WindowSmithing,
    UiSprite::FurnaceBurn,
    UiSprite::FurnaceLit,
    UiSprite::BlastFurnaceBurn,
    UiSprite::BlastFurnaceLit,
    UiSprite::SmokerBurn,
    UiSprite::SmokerLit,
    UiSprite::BrewProgress,
    UiSprite::BrewBubbles,
    UiSprite::BrewFuel,
    UiSprite::EffectBack,
    UiSprite::EffectBackAmbient,
    UiSprite::WindowLoom,
    UiSprite::LoomPattern,
    UiSprite::LoomPatternHovered,
    UiSprite::LoomPatternChosen,
    UiSprite::LoomScroller,
    UiSprite::LoomScrollerOff,
    UiSprite::BossWhiteBack,
    UiSprite::BossWhiteFront,
    UiSprite::BossPinkBack,
    UiSprite::BossPinkFront,
    UiSprite::BossPurpleBack,
    UiSprite::BossPurpleFront,
    UiSprite::BossRedBack,
    UiSprite::BossRedFront,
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
      UiSprite::FontAscii => "assets/minecraft/textures/font/ascii.png",
      UiSprite::Button => {
        "assets/minecraft/textures/gui/sprites/widget/button.png"
      }
      UiSprite::ButtonHighlighted => {
        "assets/minecraft/textures/gui/sprites/widget/button_highlighted.png"
      }
      UiSprite::ButtonDisabled => {
        "assets/minecraft/textures/gui/sprites/widget/button_disabled.png"
      }
      UiSprite::Slider => {
        "assets/minecraft/textures/gui/sprites/widget/slider.png"
      }
      UiSprite::SliderHighlighted => {
        "assets/minecraft/textures/gui/sprites/widget/slider_highlighted.png"
      }
      UiSprite::SliderHandle => {
        "assets/minecraft/textures/gui/sprites/widget/slider_handle.png"
      }
      UiSprite::SliderHandleHighlighted => {
        "assets/minecraft/textures/gui/sprites/widget/\
         slider_handle_highlighted.png"
      }
      UiSprite::TextField => {
        "assets/minecraft/textures/gui/sprites/widget/text_field.png"
      }
      UiSprite::TextFieldHighlighted => {
        "assets/minecraft/textures/gui/sprites/widget/\
         text_field_highlighted.png"
      }
      UiSprite::WindowInventory => {
        "assets/minecraft/textures/gui/container/inventory.png"
      }
      UiSprite::WindowGeneric54 => {
        "assets/minecraft/textures/gui/container/generic_54.png"
      }
      UiSprite::WindowShulkerBox => {
        "assets/minecraft/textures/gui/container/shulker_box.png"
      }
      UiSprite::WindowFurnace => {
        "assets/minecraft/textures/gui/container/furnace.png"
      }
      UiSprite::WindowBlastFurnace => {
        "assets/minecraft/textures/gui/container/blast_furnace.png"
      }
      UiSprite::WindowSmoker => {
        "assets/minecraft/textures/gui/container/smoker.png"
      }
      UiSprite::WindowBrewingStand => {
        "assets/minecraft/textures/gui/container/brewing_stand.png"
      }
      UiSprite::WindowGrindstone => {
        "assets/minecraft/textures/gui/container/grindstone.png"
      }
      UiSprite::WindowSmithing => {
        "assets/minecraft/textures/gui/container/smithing.png"
      }
      UiSprite::FurnaceBurn => {
        "assets/minecraft/textures/gui/sprites/container/furnace/\
         burn_progress.png"
      }
      UiSprite::FurnaceLit => {
        "assets/minecraft/textures/gui/sprites/container/furnace/\
         lit_progress.png"
      }
      UiSprite::BlastFurnaceBurn => {
        "assets/minecraft/textures/gui/sprites/container/blast_furnace/\
         burn_progress.png"
      }
      UiSprite::BlastFurnaceLit => {
        "assets/minecraft/textures/gui/sprites/container/blast_furnace/\
         lit_progress.png"
      }
      UiSprite::SmokerBurn => {
        "assets/minecraft/textures/gui/sprites/container/smoker/\
         burn_progress.png"
      }
      UiSprite::SmokerLit => {
        "assets/minecraft/textures/gui/sprites/container/smoker/\
         lit_progress.png"
      }
      UiSprite::BrewProgress => {
        "assets/minecraft/textures/gui/sprites/container/brewing_stand/\
         brew_progress.png"
      }
      UiSprite::BrewBubbles => {
        "assets/minecraft/textures/gui/sprites/container/brewing_stand/\
         bubbles.png"
      }
      UiSprite::BrewFuel => {
        "assets/minecraft/textures/gui/sprites/container/brewing_stand/\
         fuel_length.png"
      }
      UiSprite::EffectBack => {
        "assets/minecraft/textures/gui/sprites/hud/effect_background.png"
      }
      UiSprite::EffectBackAmbient => {
        "assets/minecraft/textures/gui/sprites/hud/\
         effect_background_ambient.png"
      }
      UiSprite::WindowLoom => {
        "assets/minecraft/textures/gui/container/loom.png"
      }
      UiSprite::LoomPattern => {
        "assets/minecraft/textures/gui/sprites/container/loom/\
         pattern.png"
      }
      UiSprite::LoomPatternHovered => {
        "assets/minecraft/textures/gui/sprites/container/loom/\
         pattern_highlighted.png"
      }
      UiSprite::LoomPatternChosen => {
        "assets/minecraft/textures/gui/sprites/container/loom/\
         pattern_selected.png"
      }
      UiSprite::LoomScroller => {
        "assets/minecraft/textures/gui/sprites/container/loom/\
         scroller.png"
      }
      UiSprite::LoomScrollerOff => {
        "assets/minecraft/textures/gui/sprites/container/loom/\
         scroller_disabled.png"
      }
      UiSprite::BossWhiteBack => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         white_background.png"
      }
      UiSprite::BossWhiteFront => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         white_progress.png"
      }
      UiSprite::BossPinkBack => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         pink_background.png"
      }
      UiSprite::BossPinkFront => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         pink_progress.png"
      }
      UiSprite::BossPurpleBack => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         purple_background.png"
      }
      UiSprite::BossPurpleFront => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         purple_progress.png"
      }
      UiSprite::BossRedBack => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         red_background.png"
      }
      UiSprite::BossRedFront => {
        "assets/minecraft/textures/gui/sprites/boss_bar/\
         red_progress.png"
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

  #[test]
  fn r569_the_interface_has_62_pictures_and_no_file_twice() {
    assert_eq!(UiSprite::ALL.len(), 62);
    for (place, first) in UiSprite::ALL.iter().enumerate() {
      for second in &UiSprite::ALL[place + 1..] {
        assert_ne!(first.path(), second.path(), "{first:?}, {second:?}");
      }
    }
  }

  #[test]
  fn r569_the_font_the_widgets_and_the_windows_name_their_files() {
    let folder = "assets/minecraft/textures";
    let font = UiSprite::FontAscii.path();
    assert_eq!(font, format!("{folder}/font/ascii.png"));
    let button = UiSprite::ButtonHighlighted.path();
    let widgets = format!("{folder}/gui/sprites/widget");
    assert_eq!(button, format!("{widgets}/button_highlighted.png"));
    let chest = UiSprite::WindowGeneric54.path();
    assert_eq!(chest, format!("{folder}/gui/container/generic_54.png"));
    let bubbles = UiSprite::BrewBubbles.path();
    let gauges = format!("{folder}/gui/sprites/container");
    assert_eq!(bubbles, format!("{gauges}/brewing_stand/bubbles.png"));
  }

  #[test]
  fn r646_the_bars_have_their_pictures_in_a_folder_of_their_own() {
    let folder = "assets/minecraft/textures/gui/sprites/boss_bar";
    let steel = UiSprite::BossWhiteFront.path();
    assert_eq!(steel, format!("{folder}/white_progress.png"));
    let empty = UiSprite::BossPinkBack.path();
    assert_eq!(empty, format!("{folder}/pink_background.png"));
  }
}
