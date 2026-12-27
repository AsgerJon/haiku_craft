//! Camera: the eye, look angles, and lens for one frame (Spec 12.12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::ItemUse;
use haiku_core::{BlockPos, Vec3, CHUNK_WIDTH};
use haiku_player::{Perspective, Player, FULL_DRAW_TICKS};
use haiku_world::FluidMode;

use crate::render_settings::RenderSettings;
use crate::scene::Scene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Smallest field of view on the slider, in degrees (L5917).
const FOV_MIN_DEGREES: f32 = 30.0;

/// Largest field of view on the slider, in degrees (L5917).
const FOV_MAX_DEGREES: f32 = 110.0;

/// Near clipping distance in blocks (L5918).
const NEAR_PLANE: f32 = 0.05;

/// Distance of the third-person camera from the player (L5916).
const THIRD_PERSON_DISTANCE: f64 = 4.0;

/// How far the camera stops short of a wall, beyond the near plane, so
/// that the head of the third-person model, which reaches about this far
/// behind the eye's axis, is not clipped (R175).
const MODEL_CLEARANCE: f32 = 0.25;

/// Ticks the hurt flash lasts after a hit (L4666).
const HURT_FLASH_TICKS: i32 = 10;

/// Own tunable: the hurt roll at a full flash, before Damage Tilt.
///
/// Decision row R120.
const HURT_TILT_DEGREES: f32 = 14.0;

/// Own tunable: field widening while sprinting, at FOV effects 1.
///
/// Decision row R120.
const SPRINT_FOV_DEGREES: f32 = 10.0;

/// Own tunable: field widening while flying, at FOV effects 1.
///
/// Decision row R120.
const FLIGHT_FOV_DEGREES: f32 = 5.0;

/// Own tunable: field narrowing at a full bow draw, at FOV effects 1
/// (APPROX: L5917 names the bow draw among the effects and gives no
/// figure; R553).
const BOW_FOV_DEGREES: f32 = 10.0;

/// Own tunable: vertical bob height at full walking speed, in blocks.
///
/// Decision row R120.
const BOB_HEIGHT_BLOCKS: f64 = 0.05;

/// Own tunable: blocks walked for one full bob cycle.
///
/// Decision row R120.
const BOB_CYCLE_BLOCKS: f64 = 1.0;

/// Own tunable: horizontal speed in blocks per tick for a full bob.
///
/// Decision row R120.
const BOB_FULL_SPEED: f64 = 0.2;

/// Own tunable: far plane in chunk widths per chunk of render distance.
///
/// Decision row R120.
const FAR_SPAN_FACTOR: f32 = 2.0;

/// A half turn in degrees. Structural, see R123.
const HALF_TURN_DEGREES: f32 = 180.0;

/// A full turn in degrees. Structural, see R123.
const FULL_TURN_DEGREES: f32 = 360.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The eye, look angles, and lens for one frame (architecture 3.9).
///
/// The view looks along `Vec3::from_angles(yaw, pitch)`. `roll` turns
/// the image about that axis.
#[derive(Clone, Debug, PartialEq)]
pub struct Camera {
  /// The eye in world blocks, interpolated by the partial tick.
  pub eye: Vec3,
  /// Yaw in degrees. Yaw 0 faces +Z.
  pub yaw: f32,
  /// Pitch in degrees. Positive looks down.
  pub pitch: f32,
  /// Roll in degrees, positive with the left side down: from the hurt tilt
  /// and the bank of a glide.
  pub roll: f32,
  /// Vertical field of view in degrees, after FOV effects.
  pub fov_y_degrees: f32,
  /// Near clipping distance in blocks (L5918).
  pub near: f32,
  /// Far clipping distance in blocks, from the render distance.
  pub far: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Camera {
  /// The camera for one frame, from the scene and the render settings.
  ///
  /// The eye and angles are interpolated by the partial tick. Third
  /// person distance is cut short by a raycast into the world.
  ///
  /// # Panics
  ///
  /// When `fov_degrees` is outside 30 to 110, when `fov_effects` or
  /// `damage_tilt` is outside 0 to 1, or when `partial_tick` is outside
  /// 0 to 1.
  pub fn of(scene: &Scene<'_>, s: &RenderSettings) -> Camera {
    check_settings(s);
    let partial = scene.partial_tick;
    assert!(
      (0.0..=1.0).contains(&partial),
      "partial_tick must be 0 to 1, got {partial}"
    );
    let player = scene.player;
    let body = &player.body;
    let feet = body.lerp_pos(partial);
    let eye = feet + (player.eye_pos() - body.pos);
    let yaw = lerp_angle(body.prev_yaw, body.yaw, partial);
    let pitch = body.prev_pitch + (body.pitch - body.prev_pitch) * partial;
    let fov = field_of_view(s, player.sprinting, player.abilities.flying)
      - bow_zoom(player, partial) * s.fov_effects;
    let hurt = hurt_roll(player.damage_window.hurt_flash, s.damage_tilt);
    // The view of a glider leans with it. From outside, the view stays
    // level and the model leans (R559).
    let roll = match player.perspective {
      Perspective::FirstPerson => hurt + player.bank(partial),
      _ => hurt,
    };
    let look = Vec3::from_angles(yaw, pitch);
    let (eye, yaw, pitch) = match player.perspective {
      Perspective::FirstPerson => {
        let bob = if s.view_bobbing {
          let walked = player.walked_prev
            + (player.walked - player.walked_prev) * f64::from(partial);
          bob_offset(walked, body.velocity, body.on_ground)
        } else {
          0.0
        };
        (eye + Vec3::new(0.0, bob, 0.0), yaw, pitch)
      }
      Perspective::ThirdPersonBack => {
        (third_person_eye(scene, eye, look, -1.0), yaw, pitch)
      }
      Perspective::ThirdPersonFront => (
        third_person_eye(scene, eye, look, 1.0),
        yaw + HALF_TURN_DEGREES,
        -pitch,
      ),
    };
    Camera {
      eye,
      yaw,
      pitch,
      roll,
      fov_y_degrees: fov,
      near: NEAR_PLANE,
      far: far_plane(s.render_distance),
    }
  }
}

/// Checks the ranges the camera relies on.
///
/// # Panics
///
/// When a value is outside its spec range.
fn check_settings(s: &RenderSettings) {
  assert!(
    (FOV_MIN_DEGREES..=FOV_MAX_DEGREES).contains(&s.fov_degrees),
    "fov_degrees must be 30 to 110, got {}",
    s.fov_degrees
  );
  assert!(
    (0.0..=1.0).contains(&s.fov_effects),
    "fov_effects must be 0 to 1, got {}",
    s.fov_effects
  );
  assert!(
    (0.0..=1.0).contains(&s.damage_tilt),
    "damage_tilt must be 0 to 1, got {}",
    s.damage_tilt
  );
}

/// The field of view after sprint and flight widening.
///
/// The widening is scaled by `fov_effects`, so 0 keeps the base field.
fn field_of_view(s: &RenderSettings, sprinting: bool, flying: bool) -> f32 {
  let sprint = if sprinting { SPRINT_FOV_DEGREES } else { 0.0 };
  let flight = if flying { FLIGHT_FOV_DEGREES } else { 0.0 };
  s.fov_degrees + (sprint + flight) * s.fov_effects
}

/// The degrees the field narrows while `player` draws a bow: the power of
/// the draw times `BOW_FOV_DEGREES` (R553).
fn bow_zoom(player: &Player, partial: f32) -> f32 {
  let Some(using) = player.using.filter(|u| u.kind == ItemUse::DrawBow)
  else {
    return 0.0;
  };
  let pull =
    ((using.ticks as f32 + partial) / FULL_DRAW_TICKS as f32).min(1.0);
  BOW_FOV_DEGREES * (pull * pull + 2.0 * pull) / 3.0
}

/// Interpolates between two yaw angles along the shorter turn.
pub(crate) fn lerp_angle(prev: f32, now: f32, t: f32) -> f32 {
  let turn = (now - prev).rem_euclid(FULL_TURN_DEGREES);
  let turn = if turn >= HALF_TURN_DEGREES {
    turn - FULL_TURN_DEGREES
  } else {
    turn
  };
  prev + turn * t
}

/// The roll from the hurt flash, scaled by Damage Tilt.
///
/// The roll is full when the flash just began and fades to zero.
fn hurt_roll(flash: i32, damage_tilt: f32) -> f32 {
  let left = flash.clamp(0, HURT_FLASH_TICKS);
  let fraction = left as f32 / HURT_FLASH_TICKS as f32;
  HURT_TILT_DEGREES * damage_tilt * fraction
}

/// The vertical bob of the first-person eye, in blocks.
///
/// The phase is the distance walked on the ground, `walked`, so the bob
/// keeps its rhythm through turns and far from the origin (R153). Its
/// size grows with the horizontal speed, and it is zero in the air and at
/// rest.
fn bob_offset(walked: f64, velocity: Vec3, on_ground: bool) -> f64 {
  let speed = velocity.horizontal_length();
  if !on_ground || speed <= 0.0 {
    return 0.0;
  }
  let amplitude = BOB_HEIGHT_BLOCKS * (speed / BOB_FULL_SPEED).min(1.0);
  amplitude * (walked / BOB_CYCLE_BLOCKS * TAU).sin()
}

/// The third-person eye, behind (`sign` -1) or in front (`sign` 1).
///
/// The camera stops short of the first block the raycast hits, by the
/// near clipping distance, so that block's face is not clipped.
///
/// The ray ends without a hit at a chunk that is not loaded, and a frame
/// reads the biome at its camera. So the camera stays at the player's eye,
/// whose chunk is loaded, until the chunk it would stand in has come
/// (APPROX, R572: the spec names no such case).
fn third_person_eye(
  scene: &Scene<'_>,
  eye: Vec3,
  look: Vec3,
  sign: f64,
) -> Vec3 {
  let reach = eye + look * (sign * THIRD_PERSON_DISTANCE);
  let distance = match scene.world.raycast(eye, reach, FluidMode::Ignore) {
    Some(hit) => {
      let to_hit = (hit.point - eye).length();
      (to_hit - f64::from(NEAR_PLANE) - f64::from(MODEL_CLEARANCE)).max(0.0)
    }
    None => THIRD_PERSON_DISTANCE,
  };
  let at = eye + look * (sign * distance);
  if scene.world.biome(BlockPos::containing(at)).is_none() {
    return eye;
  }
  at
}

/// The far clipping distance for a render distance in chunks.
///
/// It spans the diagonal of the loaded square of chunks.
fn far_plane(render_distance: u32) -> f32 {
  FAR_SPAN_FACTOR * (render_distance as f32 + 1.0) * CHUNK_WIDTH as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, ItemKind};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::{BlockEntities, Hand};
  use haiku_mobs::EntityStore;
  use haiku_player::{GameMode, ItemUseState};
  use haiku_world::{Chunk, World};

  #[test]
  fn spec_12_12_default_fov_is_70_without_effects() {
    let s = RenderSettings::default();
    assert_eq!(field_of_view(&s, false, false), 70.0);
  }

  #[test]
  fn spec_12_12_fov_effects_scale_the_sprint_widening() {
    let none = RenderSettings {
      fov_effects: 0.0,
      ..RenderSettings::default()
    };
    assert_eq!(field_of_view(&none, true, false), 70.0);
    let full = RenderSettings::default();
    assert_eq!(field_of_view(&full, true, false), 70.0 + SPRINT_FOV_DEGREES);
    let half = RenderSettings {
      fov_effects: 0.5,
      ..RenderSettings::default()
    };
    let expected = 70.0 + SPRINT_FOV_DEGREES * 0.5;
    assert_eq!(field_of_view(&half, true, false), expected);
  }

  #[test]
  fn r553_drawing_a_bow_narrows_the_view() {
    let c = Content::get();
    let mut p = Player::new(Vec3::ZERO, GameMode::Survival, c);
    assert_eq!(bow_zoom(&p, 0.5), 0.0);
    let state = |ticks: u32| ItemUseState {
      hand: Hand::Main,
      item: c.items.id(ItemKind::Bow),
      ticks,
      kind: ItemUse::DrawBow,
    };
    p.using = Some(state(10));
    let half = bow_zoom(&p, 0.0);
    assert!(half > 0.0 && half < BOW_FOV_DEGREES);
    p.using = Some(state(60));
    assert_eq!(bow_zoom(&p, 0.5), BOW_FOV_DEGREES);
  }

  #[test]
  fn spec_12_12_near_clipping_is_0_05_blocks() {
    assert!((NEAR_PLANE - 0.05).abs() < 1e-9);
  }

  #[test]
  fn spec_12_12_third_person_distance_is_4_blocks() {
    assert!((THIRD_PERSON_DISTANCE - 4.0).abs() < 1e-12);
  }

  #[test]
  fn spec_12_12_fov_slider_span_is_30_to_110() {
    let low = RenderSettings {
      fov_degrees: FOV_MIN_DEGREES,
      ..RenderSettings::default()
    };
    check_settings(&low);
    let high = RenderSettings {
      fov_degrees: FOV_MAX_DEGREES,
      ..RenderSettings::default()
    };
    check_settings(&high);
  }

  #[test]
  #[should_panic(expected = "fov_degrees must be 30 to 110")]
  fn spec_12_12_fov_above_110_panics() {
    let s = RenderSettings {
      fov_degrees: 111.0,
      ..RenderSettings::default()
    };
    check_settings(&s);
  }

  #[test]
  fn lerp_angle_takes_the_short_way_round() {
    assert!((lerp_angle(170.0, -170.0, 0.5) - 180.0).abs() < 1e-4);
    assert!((lerp_angle(350.0, 10.0, 0.5) - 360.0).abs() < 1e-4);
    assert!((lerp_angle(0.0, 90.0, 0.5) - 45.0).abs() < 1e-4);
  }

  #[test]
  fn hurt_roll_is_full_at_the_flash_and_zero_without_damage_tilt() {
    assert_eq!(hurt_roll(0, 1.0), 0.0);
    assert_eq!(hurt_roll(HURT_FLASH_TICKS, 1.0), HURT_TILT_DEGREES);
    assert_eq!(hurt_roll(HURT_FLASH_TICKS, 0.0), 0.0);
  }

  #[test]
  fn spec_10_2_2_hurt_flash_lasts_ten_ticks() {
    assert_eq!(HURT_FLASH_TICKS, 10);
  }

  #[test]
  fn bob_is_zero_in_the_air_and_at_rest() {
    let walking = Vec3::new(0.1, 0.0, 0.0);
    assert_eq!(bob_offset(3.0, walking, false), 0.0);
    assert_eq!(bob_offset(3.0, Vec3::ZERO, true), 0.0);
  }

  #[test]
  fn bob_peaks_a_quarter_cycle_in_at_full_speed() {
    let velocity = Vec3::new(BOB_FULL_SPEED, 0.0, 0.0);
    let bob = bob_offset(BOB_CYCLE_BLOCKS / 4.0, velocity, true);
    assert!((bob - BOB_HEIGHT_BLOCKS).abs() < 1e-9, "bob {bob}");
  }

  #[test]
  fn bob_depends_on_the_distance_walked_not_the_heading() {
    // Turning changes the velocity direction but not the distance walked,
    // so the bob must match for the same distance whatever the heading.
    let east = Vec3::new(BOB_FULL_SPEED, 0.0, 0.0);
    let south = Vec3::new(0.0, 0.0, BOB_FULL_SPEED);
    let walked = 0.37;
    assert_eq!(
      bob_offset(walked, east, true),
      bob_offset(walked, south, true)
    );
  }

  #[test]
  fn far_plane_spans_the_loaded_square_diagonal() {
    // Twelve chunks of render distance: 2 * 13 * 16 blocks.
    assert_eq!(far_plane(12), 416.0);
  }

  #[test]
  fn r572_the_back_camera_stays_out_of_a_chunk_that_is_not_loaded() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let open =
      |z| Chunk::new(ChunkPos::new(0, z), DimensionHeights::OVERWORLD);
    world.insert_chunk(open(0));
    // The player stands half a block from the north edge of the one
    // loaded chunk and looks along +Z, so the back camera is over it.
    let feet = Vec3::new(8.5, 71.0, 0.5);
    let mut player = Player::new(feet, GameMode::Survival, content);
    player.perspective = Perspective::ThirdPersonBack;
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let settings = RenderSettings::default();
    let eye_in = |world: &World| {
      let scene = Scene {
        world,
        player: &player,
        entities: &entities,
        block_entities: &block_entities,
        partial_tick: 0.0,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
      };
      Camera::of(&scene, &settings).eye
    };
    let eye = eye_in(&world);
    assert!(world.biome(BlockPos::containing(eye)).is_some(), "{eye:?}");
    assert_eq!(eye, player.eye_pos());
    // Once the chunk has come, the camera takes its full distance.
    world.insert_chunk(open(-1));
    let eye = eye_in(&world);
    assert!((eye.z - (0.5 - THIRD_PERSON_DISTANCE)).abs() < 1e-9);
  }
}
