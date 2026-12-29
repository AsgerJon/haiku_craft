//! Camera: the eye, look angles, and lens for one frame (Spec 12.12).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_content::ItemUse;
use haiku_core::{BlockPos, Vec3, CHUNK_WIDTH, TICKS_PER_SECOND};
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

/// The roll of the hardest shake of the dragon's story in degrees, and how
/// often it goes to and fro in a second (APPROX, docs/dragon_design.md,
/// 10.4; R646).
const SHAKE_ROLL: (f64, f64) = (2.2, 7.3);

/// The blocks by which such a shake moves the eye up and down, and how often
/// in a second (APPROX, R646).
const SHAKE_RISE: (f64, f64) = (0.06, 9.1);

/// The blocks by which it moves the eye aside, and how often in a second
/// (APPROX, R646).
const SHAKE_ASIDE: (f64, f64) = (0.04, 6.1);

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
  /// Roll in degrees, positive with the left side down: from the hurt tilt,
  /// the bank of a glide and a shake (R646).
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
  /// The eye is interpolated by the partial tick, and the view looks the
  /// way the scene does: with the mouse of this very frame in a window
  /// (R586). What a tick changes at once, as the height of the eye does
  /// with the pose, the view follows step by step (`ViewEase`). Third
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
    let view = player.view();
    let rise = Vec3::new(0.0, view.eye(partial), 0.0);
    let eye = feet + (player.eye_pos() - body.pos) + rise;
    let (yaw, pitch) = scene.seen_look();
    let fov = field_of_view(s, view.sprint(partial), view.flight(partial))
      - bow_zoom(player, partial) * s.fov_effects;
    let flash = player.damage_window.hurt_flash;
    let hurt = hurt_roll(flash, partial, s.damage_tilt);
    // What a shake adds goes by the game time, so it stands still in a
    // pause (R646).
    let force = scene.sight.map_or(0.0, |sight| sight.shake);
    let ticks = scene.world.game_time as f64 + f64::from(partial);
    let seconds = ticks / f64::from(TICKS_PER_SECOND);
    let (tilt, aside, up) = shaken(force, seconds, s.damage_tilt);
    // The view of a glider leans with it. From outside, the view stays
    // level and the model leans (R559).
    // R672: a sleeper lies on his back on the pillow and sees the ceiling,
    // wherever the bed faces. This is not as in Java. R685: the view goes
    // there from where he stood.
    let bed = player.bed_view(scene.world, partial);
    let roll = match player.perspective {
      Perspective::FirstPerson => {
        let turned = bed.map_or(0.0, |lying| lying.roll);
        hurt + player.bank(partial) + tilt + turned
      }
      _ => hurt,
    };
    let look = Vec3::from_angles(yaw, pitch);
    let (eye, yaw, pitch) = match (player.perspective, bed) {
      (Perspective::FirstPerson, Some(lying)) => {
        (lying.eye, lying.yaw, lying.pitch)
      }
      (Perspective::FirstPerson, None) => {
        let bob = if s.view_bobbing {
          let walked = player.walked_prev
            + (player.walked - player.walked_prev) * f64::from(partial);
          bob_offset(walked, view.stride(partial))
        } else {
          0.0
        };
        // The look stays as it is, so the crosshair stays true (R646).
        let turn = f64::from(yaw).to_radians();
        let right = Vec3::new(-turn.cos(), 0.0, -turn.sin());
        let moved = Vec3::new(0.0, bob + up, 0.0) + right * aside;
        (eye + moved, yaw, pitch)
      }
      (Perspective::ThirdPersonBack, _) => {
        (third_person_eye(scene, eye, look, -1.0), yaw, pitch)
      }
      (Perspective::ThirdPersonFront, _) => (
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

/// The field of view after sprint and flight widening, of which the view
/// has reached the shares `sprint` and `flight`, from 0 to 1 (R586).
///
/// The widening is scaled by `fov_effects`, so 0 keeps the base field.
fn field_of_view(s: &RenderSettings, sprint: f32, flight: f32) -> f32 {
  let wider = sprint * SPRINT_FOV_DEGREES + flight * FLIGHT_FOV_DEGREES;
  s.fov_degrees + wider * s.fov_effects
}

/// The degrees the field narrows while `player` draws a bow: the power of
/// the draw times `BOW_FOV_DEGREES` (R553). What a draw that has ended
/// narrowed fades out over a few ticks (R586).
fn bow_zoom(player: &Player, partial: f32) -> f32 {
  let loosed = BOW_FOV_DEGREES * player.view().loosed(partial);
  let Some(using) = player.using.filter(|u| u.kind == ItemUse::DrawBow)
  else {
    return loosed;
  };
  let pull =
    ((using.ticks as f32 + partial) / FULL_DRAW_TICKS as f32).min(1.0);
  loosed + BOW_FOV_DEGREES * (pull * pull + 2.0 * pull) / 3.0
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

/// The roll from the hurt flash, scaled by Damage Tilt, at `partial` of
/// the way to the next tick.
///
/// The view tips over in the tick after the blow, and the roll then fades
/// to zero with the flash. APPROX: no document gives the course of the
/// tilt. It fades between the ticks too, where it went down in ten steps
/// of 1.4 degrees, and it comes in 50 ms, where it came in one frame
/// (R586).
fn hurt_roll(flash: i32, partial: f32, damage_tilt: f32) -> f32 {
  let left = flash.clamp(0, HURT_FLASH_TICKS) as f32 - partial;
  let fraction = left.max(0.0) / HURT_FLASH_TICKS as f32;
  let come = if flash >= HURT_FLASH_TICKS { partial } else { 1.0 };
  HURT_TILT_DEGREES * damage_tilt * fraction * come
}

/// What a shake of the force `force`, 0 to 1, does to the view of the first
/// person after `seconds` of the game: the roll in degrees, and the blocks
/// that the eye goes to the right and up. All of it grows with the square of
/// the force and with the setting Damage Tilt, so that who has that at 0 is
/// not shaken. It never turns the look (docs/dragon_design.md, 10.4; R646).
fn shaken(force: f32, seconds: f64, damage_tilt: f32) -> (f32, f64, f64) {
  let force = f64::from(force.clamp(0.0, 1.0));
  let share = force * force * f64::from(damage_tilt);
  let wave = |(most, turns): (f64, f64)| {
    share * most * (TAU * turns * seconds).sin()
  };
  (wave(SHAKE_ROLL) as f32, wave(SHAKE_ASIDE), wave(SHAKE_RISE))
}

/// The vertical bob of the first-person eye, in blocks.
///
/// The phase is the distance walked on the ground, `walked`, so the bob
/// keeps its rhythm through turns and far from the origin (R153). Its
/// size grows with `speed`, the horizontal speed on the ground, which is
/// zero in the air and at rest (`ViewEase::stride`, R586).
fn bob_offset(walked: f64, speed: f64) -> f64 {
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
    assert_eq!(field_of_view(&s, 0.0, 0.0), 70.0);
  }

  #[test]
  fn spec_12_12_fov_effects_scale_the_sprint_widening() {
    let none = RenderSettings {
      fov_effects: 0.0,
      ..RenderSettings::default()
    };
    assert_eq!(field_of_view(&none, 1.0, 0.0), 70.0);
    let full = RenderSettings::default();
    assert_eq!(field_of_view(&full, 1.0, 0.0), 70.0 + SPRINT_FOV_DEGREES);
    let half = RenderSettings {
      fov_effects: 0.5,
      ..RenderSettings::default()
    };
    let expected = 70.0 + SPRINT_FOV_DEGREES * 0.5;
    assert_eq!(field_of_view(&half, 1.0, 0.0), expected);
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
  fn hurt_roll_follows_the_flash_and_is_zero_without_damage_tilt() {
    assert_eq!(hurt_roll(0, 0.5, 1.0), 0.0);
    let half = hurt_roll(HURT_FLASH_TICKS / 2, 0.0, 1.0);
    assert_eq!(half, HURT_TILT_DEGREES / 2.0);
    assert_eq!(hurt_roll(HURT_FLASH_TICKS, 0.5, 0.0), 0.0);
  }

  #[test]
  fn r586_the_hurt_roll_does_not_jump_from_tick_to_tick() {
    // The end of every tick is the beginning of the next one, from the
    // tick of the blow to the last of the flash.
    assert_eq!(hurt_roll(HURT_FLASH_TICKS, 0.0, 1.0), 0.0);
    let mut most = 0.0_f32;
    for flash in 1..=HURT_FLASH_TICKS {
      let end = hurt_roll(flash, 1.0, 1.0);
      assert!((end - hurt_roll(flash - 1, 0.0, 1.0)).abs() < 1e-5);
      most = most.max(end);
    }
    assert!(most > 0.8 * HURT_TILT_DEGREES, "it still tips: {most}");
  }

  #[test]
  fn spec_10_2_2_hurt_flash_lasts_ten_ticks() {
    assert_eq!(HURT_FLASH_TICKS, 10);
  }

  #[test]
  fn bob_is_zero_without_a_stride() {
    // The air and the rest have none (`ViewEase::stride`).
    assert_eq!(bob_offset(3.2, 0.0), 0.0);
    assert!(bob_offset(3.2, 0.1) > 0.0);
  }

  #[test]
  fn bob_peaks_a_quarter_cycle_in_at_full_speed() {
    let bob = bob_offset(BOB_CYCLE_BLOCKS / 4.0, BOB_FULL_SPEED);
    assert!((bob - BOB_HEIGHT_BLOCKS).abs() < 1e-9, "bob {bob}");
  }

  /// The camera of `player`, `partial` of the way between two ticks, in a
  /// frame that looks along `look` (R586).
  fn camera_of(
    player: &Player,
    look: Option<(f32, f32)>,
    partial: f32,
  ) -> Camera {
    camera_in(&open_land(), player, look, partial)
  }

  /// Three empty chunks in a row.
  fn open_land() -> World {
    let mut world = World::new(1, Rng::new(1), Content::get());
    for z in -1..=1 {
      let pos = ChunkPos::new(0, z);
      world.insert_chunk(Chunk::new(pos, DimensionHeights::OVERWORLD));
    }
    world
  }

  /// As `camera_of`, in `world`.
  fn camera_in(
    world: &World,
    player: &Player,
    look: Option<(f32, f32)>,
    partial: f32,
  ) -> Camera {
    shaken_in(world, player, look, partial, 0.0)
  }

  /// As `camera_of`, at the game time and the part of a tick of `time`, with
  /// a shake of the force `shake` (R646).
  fn shaken_camera(
    player: &Player,
    look: Option<(f32, f32)>,
    time: (u64, f32),
    shake: f32,
  ) -> Camera {
    let mut world = open_land();
    world.game_time = time.0;
    shaken_in(&world, player, look, time.1, shake)
  }

  /// As `camera_in`, with a shake of the force `shake` (R646).
  fn shaken_in(
    world: &World,
    player: &Player,
    look: Option<(f32, f32)>,
    partial: f32,
    shake: f32,
  ) -> Camera {
    let sight = haiku_mobs::EndSight {
      shake,
      ..haiku_mobs::EndSight::default()
    };
    let content = Content::get();
    let entities = EntityStore::new(content);
    let block_entities = BlockEntities::new();
    let scene = Scene {
      world,
      player,
      entities: &entities,
      block_entities: &block_entities,
      partial_tick: partial,
      look,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: false,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: Some(&sight),
    };
    Camera::of(&scene, &RenderSettings::default())
  }

  #[test]
  fn r672_a_sleeper_sees_the_ceiling_from_the_pillow_of_any_bed() {
    use haiku_content::{BlockKind, DyeColor, PropertyKey};
    use haiku_core::Direction;
    use haiku_player::{LYING_EYE, PILLOW};
    let blocks = &Content::get().blocks;
    let bed = BlockPos::new(8, 70, 8);
    let half = blocks.default_state(BlockKind::Bed(DyeColor::Red));
    let head = blocks.with_value(half, PropertyKey::BedPart, 1);
    for (facing, toward) in Direction::HORIZONTAL.into_iter().enumerate() {
      let mut world = open_land();
      let turned = blocks.with_value(
        head,
        PropertyKey::HorizontalFacing,
        facing as u8,
      );
      world
        .set_block(bed, turned, haiku_world::SetBlockFlags::RAW)
        .expect("the bed lies in a loaded chunk");
      let mattress = Vec3::new(8.5, 70.5625, 8.5);
      let mut p = Player::new(mattress, GameMode::Survival, Content::get());
      p.body.yaw = 77.0;
      p.body.pitch = 12.0;
      p.sleep = haiku_player::SleepState::Asleep { bed, ticks: 3 };
      let cam = camera_in(&world, &p, Some((77.0, 12.0)), 0.5);
      assert_eq!(cam.pitch, -90.0, "straight up");
      // His feet are toward the foot of the bed, so what is above in the
      // picture is behind his head.
      let (dx, _, dz) = toward.offset();
      let head = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
      let look = Vec3::from_angles(cam.yaw, 0.0);
      assert!((look + head).length() < 1e-5, "{toward:?}: {look:?}");
      let eye = cam.eye - mattress;
      let want = head * PILLOW + Vec3::new(0.0, LYING_EYE, 0.0);
      assert!((eye - want).length() < 1e-6, "{toward:?}: {eye:?}");
      // Once he is up, the camera is his own again.
      p.sleep = haiku_player::SleepState::Awake;
      let cam = camera_in(&world, &p, None, 1.0);
      assert_eq!((cam.yaw, cam.pitch), (77.0, 12.0));
      assert!((cam.eye - p.eye_pos()).length() < 1e-9);
    }
  }

  #[test]
  fn r586_the_view_looks_the_way_of_the_frame_and_not_of_the_ticks() {
    let content = Content::get();
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let mut p = Player::new(feet, GameMode::Survival, content);
    p.body.prev_yaw = 10.0;
    p.body.yaw = 30.0;
    p.body.prev_pitch = -4.0;
    p.body.pitch = 4.0;
    // The place stays between the ticks, whatever the look is.
    p.body.prev_pos = Vec3::new(8.0, 71.0, 8.5);
    let ticks = camera_of(&p, None, 0.5);
    assert_eq!((ticks.yaw, ticks.pitch), (20.0, 0.0));
    let mouse = camera_of(&p, Some((44.0, 7.0)), 0.5);
    assert_eq!((mouse.yaw, mouse.pitch), (44.0, 7.0));
    assert_eq!(mouse.eye, ticks.eye);
    assert!((mouse.eye.x - 8.25).abs() < 1e-9);
    // The camera in front looks back along the same look.
    p.perspective = Perspective::ThirdPersonFront;
    let front = camera_of(&p, Some((44.0, 7.0)), 0.5);
    assert_eq!((front.yaw, front.pitch), (224.0, -7.0));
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
        look: None,
        target: None,
        show_hitboxes: false,
        show_chunk_borders: false,
        hide_hand: false,
        seconds: 0.0,
        portal: 0.0,
        ships: &[],
        gates: &[],
        tallies: &[],
        eye_drift: haiku_core::Drift::NONE,
        veil: None,
        sight: None,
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

  #[test]
  fn r646_a_shake_moves_no_direction_of_the_look() {
    let content = Content::get();
    let feet = Vec3::new(8.5, 71.0, 8.5);
    let mut p = Player::new(feet, GameMode::Survival, content);
    let look = Some((44.0, -20.0));
    let mut most = (0.0_f32, 0.0_f64);
    for tick in 0..40 {
      let still = shaken_camera(&p, look, (tick, 0.5), 0.0);
      let shaken = shaken_camera(&p, look, (tick, 0.5), 1.0);
      assert_eq!((shaken.yaw, shaken.pitch), (44.0, -20.0));
      assert_eq!(shaken.fov_y_degrees, still.fov_y_degrees);
      let moved = shaken.eye - still.eye;
      assert!(moved.length() <= 0.0722, "{tick}: {moved:?}");
      assert!((shaken.roll - still.roll).abs() <= 2.2, "{tick}");
      most.0 = most.0.max(shaken.roll.abs());
      most.1 = most.1.max(moved.length());
    }
    assert!(most.0 > 1.5 && most.1 > 0.05, "it is felt: {most:?}");
    // From outside nothing shakes.
    p.perspective = Perspective::ThirdPersonBack;
    let still = shaken_camera(&p, look, (7, 0.5), 0.0);
    assert_eq!(shaken_camera(&p, look, (7, 0.5), 1.0), still);
  }

  #[test]
  fn r646_a_shake_grows_with_its_square_and_with_damage_tilt() {
    let (roll, aside, up) = shaken(1.0, 0.31, 1.0);
    let (half, ..) = shaken(0.5, 0.31, 1.0);
    assert!((half - roll / 4.0).abs() < 1e-6, "{half} and {roll}");
    assert!(aside != 0.0 && up != 0.0);
    assert_eq!(shaken(1.0, 0.31, 0.0), (0.0, 0.0, 0.0));
    assert_eq!(shaken(0.0, 0.31, 1.0), (0.0, 0.0, 0.0));
    assert_eq!(shaken(7.0, 0.31, 1.0), shaken(1.0, 0.31, 1.0));
  }
}
