//! HudView: what the HUD shows of the player, as plain values that two
//! frames can compare (R586).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_items::ItemStack;
use haiku_player::{GameMode, MainHand, Pose};

use crate::effect_icon::EffectIcon;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the HUD and the player preview read of the scene (R586).
///
/// The painters of the HUD are given this and no scene, so two frames with
/// equal views have the same HUD, and the overlay of the first one serves
/// the second (`Renderer::paint_needed`). A value that moves faster than
/// the picture is held as the picture shows it: the attack bar as its
/// filled units, and a flashing effect as lit or dark. The time that an
/// effect has left is not on its icon, so it is not here (R597).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct HudView {
  /// The main hand, which the off-hand slot lies opposite of (R211).
  pub(crate) main_hand: MainHand,
  /// The game mode.
  pub(crate) mode: GameMode,
  /// Whether the view is in the first person.
  pub(crate) first_person: bool,
  /// Whether a spectator has a block under the crosshair, which only then
  /// shows. Always false in the other modes, whose crosshair always shows,
  /// so that a block that comes under it paints nothing anew.
  pub(crate) on_block: bool,
  /// The stacks of the hotbar, from the left.
  pub(crate) hotbar: Vec<Option<ItemStack>>,
  /// The rows of the veil of its cooldown over each of them, 0 to 16, which
  /// change some three times a second at the most over a shield (R650).
  pub(crate) hotbar_veils: Vec<i32>,
  /// The index of the selected slot of the hotbar.
  pub(crate) selected: usize,
  /// The stack in the off hand.
  pub(crate) off_hand: Option<ItemStack>,
  /// The rows of the veil over it (R650).
  pub(crate) off_veil: i32,
  /// The worn pieces, from the head to the feet. The preview of the player
  /// wears them, and the armour row adds up their points.
  pub(crate) worn: Vec<Option<ItemStack>>,
  /// The pose of the player, which the preview takes.
  pub(crate) pose: Pose,
  /// The height of the body in blocks, which the preview is scaled by.
  pub(crate) height: f64,
  /// The filled units of the experience bar.
  pub(crate) experience: i32,
  /// The experience level.
  pub(crate) level: u32,
  /// The health at the most, in points.
  pub(crate) max_health: f32,
  /// The health in points.
  pub(crate) health: f32,
  /// The absorption in points.
  pub(crate) absorption: f32,
  /// Whether the hearts are those of a poisoned player.
  pub(crate) poisoned: bool,
  /// Whether the hearts are those of a player who freezes.
  pub(crate) frozen: bool,
  /// Whether the shaking hearts are down now.
  pub(crate) hearts_down: bool,
  /// The food level.
  pub(crate) food: i32,
  /// Whether the food icons are those of the Hunger effect.
  pub(crate) hungry: bool,
  /// The beat of the shaking food icons, 0 to 2, or None at rest.
  pub(crate) food_beat: Option<u64>,
  /// The air bubbles, or None out of the water with full lungs.
  pub(crate) bubbles: Option<i32>,
  /// The filled units of the attack bar while the attack recharges.
  pub(crate) recharge: Option<i32>,
  /// Whether the full attack shows its sword.
  pub(crate) sword: bool,
  /// The icons of the status effects in the upper and in the lower row,
  /// each row from the right edge of the screen to the left (SS 8; R597).
  pub(crate) effects: [Vec<EffectIcon>; 2],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
