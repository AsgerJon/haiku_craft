//! RenderSettings: the render options the renderer reads each frame.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_player::MainHand;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Default field of view in degrees (L5975).
const DEFAULT_FOV_DEGREES: f32 = 70.0;

/// Default render distance in chunks (L5968).
const DEFAULT_RENDER_DISTANCE: u32 = 12;

/// Default FOV effects scale, from 0 to 1 (L5975).
const DEFAULT_FOV_EFFECTS: f32 = 1.0;

/// Default damage tilt scale, from 0 to 1 (L5978).
const DEFAULT_DAMAGE_TILT: f32 = 1.0;

/// Default brightness (gamma), from 0 to 1 (L5976).
const DEFAULT_GAMMA: f32 = 0.5;

/// Default chunk fade-in time in seconds (L5973).
const DEFAULT_CHUNK_FADE_SECONDS: f32 = 0.75;

/// Default for smooth lighting, on (L5778).
const DEFAULT_SMOOTH_LIGHTING: bool = true;

/// Default for fancy clouds, on (L5780).
const DEFAULT_FANCY_CLOUDS: bool = true;

/// Default for view bobbing. Our own choice, see R63.
const DEFAULT_VIEW_BOBBING: bool = true;

/// Default internal render scale: the frame has half the window size per
/// side, a quarter of the pixels (R22, R134).
const DEFAULT_RENDER_SCALE: u32 = 2;

/// Default main hand, the right hand (R211).
const DEFAULT_MAIN_HAND: MainHand = MainHand::Right;

/// Default for the lingering effect indicator, on (SS 2; R597).
const DEFAULT_LINGERING_EFFECTS: bool = true;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The render options read each frame (architecture section 3.9).
///
/// Each field mirrors a setting of the same name in haiku_game.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderSettings {
  /// Field of view in degrees, from 30 to 110 (L5917).
  pub fov_degrees: f32,
  /// Render distance in chunks, from 2 to 32 (L5968).
  pub render_distance: u32,
  /// Whether the first-person view bobs while walking.
  pub view_bobbing: bool,
  /// Scale of the field changes from sprinting and flying, 0 to 1.
  pub fov_effects: f32,
  /// Scale of the camera tilt when hurt, from 0 to 1 (L5978).
  pub damage_tilt: f32,
  /// Whether block light is averaged over the corners (L5778).
  pub smooth_lighting: bool,
  /// Whether clouds are drawn in the fancy style (L5780).
  pub fancy_clouds: bool,
  /// Brightness from 0 to 1, where 0.5 is the default (L5976).
  pub gamma: f32,
  /// Internal render scale: the picture of the world has the pixels of the
  /// window divided by this on each side, and is then scaled up (R22). 1
  /// gives every pixel of the window. The GUI follows it in a window of
  /// Full HD or less, and in a larger one it has fewer pixels in any case
  /// (`FrameSizes`, R706).
  pub render_scale: u32,
  /// Fade-in time of newly drawn chunks in seconds (L5973).
  pub chunk_fade_seconds: f32,
  /// The side the first-person arm and held item are drawn on, set by the
  /// Skin menu (R211).
  pub main_hand: MainHand,
  /// Whether the icon of an effect that has run out stays for a while in
  /// red (SS 2, SS 9; R597).
  pub lingering_effects: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Default for RenderSettings {
  /// The spec defaults (sections 12.9.3, 12.12, and 13.1.1).
  fn default() -> RenderSettings {
    RenderSettings {
      fov_degrees: DEFAULT_FOV_DEGREES,
      render_distance: DEFAULT_RENDER_DISTANCE,
      view_bobbing: DEFAULT_VIEW_BOBBING,
      fov_effects: DEFAULT_FOV_EFFECTS,
      damage_tilt: DEFAULT_DAMAGE_TILT,
      smooth_lighting: DEFAULT_SMOOTH_LIGHTING,
      fancy_clouds: DEFAULT_FANCY_CLOUDS,
      gamma: DEFAULT_GAMMA,
      render_scale: DEFAULT_RENDER_SCALE,
      chunk_fade_seconds: DEFAULT_CHUNK_FADE_SECONDS,
      main_hand: DEFAULT_MAIN_HAND,
      lingering_effects: DEFAULT_LINGERING_EFFECTS,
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
  fn spec_12_12_default_fov_is_70() {
    assert_eq!(RenderSettings::default().fov_degrees, 70.0);
  }

  #[test]
  fn spec_13_1_1_default_render_distance_is_12() {
    assert_eq!(RenderSettings::default().render_distance, 12);
  }

  #[test]
  fn spec_13_1_1_default_chunk_fade_is_0_75_seconds() {
    assert_eq!(RenderSettings::default().chunk_fade_seconds, 0.75);
  }

  #[test]
  fn spec_13_1_1_default_gamma_is_one_half() {
    assert_eq!(RenderSettings::default().gamma, 0.5);
  }

  #[test]
  fn spec_13_1_1_default_fov_effects_and_damage_tilt_are_one() {
    let s = RenderSettings::default();
    assert_eq!(s.fov_effects, 1.0);
    assert_eq!(s.damage_tilt, 1.0);
  }

  /// Own choice (R211): the default keeps the right hand.
  #[test]
  fn default_main_hand_is_the_right_hand() {
    assert_eq!(RenderSettings::default().main_hand, MainHand::Right);
  }
}
