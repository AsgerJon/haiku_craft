//! EntityModel: code-built box models for mobs, items, the player, and
//! the first-person hand, with a depth-tested triangle fill (Spec 13.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind, MobKind};
use haiku_core::{mix64, Aabb, Rgb, Vec3};
use haiku_items::ItemStack;
use haiku_mobs::{Entity, EntityKind};
use haiku_player::{Body, Player};

use crate::camera::Camera;
use crate::framebuffer::Framebuffer;
use crate::gui_painter::name_hue;
use crate::renderer::{half_tangents, project, view_basis, Axes};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The hurt overlay colour, red (L6169).
const HURT_RGB: Rgb = Rgb::from_hex(0xFF_00_00);

/// The hurt overlay opacity, 70 percent (L6169).
const HURT_ALPHA: f32 = 0.7;

/// The white flash overlay opacity of a creeper about to explode
/// (L6169; the step size is own art, R21).
const FLASH_ALPHA: f32 = 0.7;

/// The ticks a creeper keeps each flash step (own art, R21).
const SWELL_STEP: i32 = 3;

/// The dying fall in ticks, 20 (L6169).
const DEATH_TICKS: f64 = 20.0;

/// The dying fall angle in degrees, 90 (L6169: falls sideways).
const DEATH_ANGLE_DEG: f64 = 90.0;

/// The ambient share of the entity light, 0.4 (L6016).
const AMBIENT: f64 = 0.4;

/// The directional share of the entity light, 0.6 (L6016).
const DIRECTIONAL: f64 = 0.6;

/// The first fixed light direction (L6016; the directions are own
/// choices, R21).
const LIGHT_A: Vec3 = Vec3::new(0.4, 1.0, 0.2);

/// The second fixed light direction (L6016; own choice, R21).
const LIGHT_B: Vec3 = Vec3::new(-0.4, 1.0, -0.6);

/// The walk swing rate in radians per tick (own art, R21).
const SWING_RATE: f64 = 0.6;

/// The largest walk swing in radians (own art, R21).
const SWING_MAX: f64 = 0.6;

/// The horizontal speed in blocks per tick that gives a full swing
/// (own art, R21).
const FULL_SWING_SPEED: f64 = 0.125;

/// The player height in blocks, 1.8 (9.1.2, R11).
const PLAYER_HEIGHT: f64 = 1.8;

/// The side of an item cube in blocks (own art, R21).
const ITEM_CUBE: f64 = 0.25;

/// The side of a block-shaped entity, 0.98 (own art, R21).
const BLOCK_CUBE: f64 = 0.98;

/// The experience orb colour (own palette, R21).
const ORB_RGB: Rgb = Rgb::from_hex(0x7F_FF_2F);

/// The primed TNT colour (own palette, R21).
const TNT_RGB: Rgb = Rgb::from_hex(0xB8_2A_2A);

/// The TNT flash colour in its last ticks (own palette, R21).
const TNT_FLASH_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The ticks per TNT flash step (own art, R21).
const TNT_FLASH_STEP: i32 = 5;

/// The fuse ticks below which TNT flashes (own art, R21).
const TNT_FLASH_BELOW: i32 = 40;

/// The arrow shaft colour (own palette, R21).
const ARROW_RGB: Rgb = Rgb::from_hex(0x9A_7A_4A);

/// The arrow half length and half thickness in blocks (own art, R21).
const ARROW_HALF_LENGTH: f64 = 0.3;

/// The arrow half thickness in blocks (own art, R21).
const ARROW_HALF_WIDTH: f64 = 0.03;

/// The lightning bolt colour (own palette, R21).
const BOLT_RGB: Rgb = Rgb::from_hex(0xDC_E6_FF);

/// The lightning bolt height in blocks (own art, R21).
const BOLT_HEIGHT: f64 = 24.0;

/// The number of jagged segments of a lightning bolt (own art, R21).
const BOLT_SEGMENTS: u32 = 8;

/// The half width of a bolt segment in blocks (own art, R21).
const BOLT_HALF_WIDTH: f64 = 0.08;

/// The horizontal jitter of a bolt joint in blocks (own art, R21).
const BOLT_JITTER: f64 = 0.8;

/// The hitbox outline colour (own palette, R21).
const HITBOX_RGB: u32 = 0xFF_FF_FF;

/// The skin colour of the player (own palette, R21).
const SKIN_RGB: Rgb = Rgb::from_hex(0xD9_A7_7B);

/// The shirt colour of the player (own palette, R21).
const SHIRT_RGB: Rgb = Rgb::from_hex(0x2F_7F_A8);

/// The trouser colour of the player (own palette, R21).
const TROUSER_RGB: Rgb = Rgb::from_hex(0x3A_3F_7A);

/// The preview camera distance in blocks (own art, R21).
const PREVIEW_DISTANCE: f64 = 3.6;

/// The preview camera height in blocks, the model's middle (own art,
/// R21).
const PREVIEW_EYE_Y: f64 = 0.9;

/// The preview field of view in degrees (own art, R21).
const PREVIEW_FOV_DEG: f32 = 30.0;

/// The largest preview turn in degrees for a full pointer offset (own
/// art, R21).
const PREVIEW_TURN_DEG: f64 = 30.0;

/// The hand arm colour, the skin colour (own palette, R21).
const HAND_RGB: Rgb = SKIN_RGB;

/// The swing time of the hand in ticks (own art, R21).
const HAND_SWING_TURNS: f64 = 1.0;

/// The fixed arm box of the first-person hand in view space (own art,
/// R21): x from 0.2 to 0.45, y from -0.6 to -0.25, z from 0.45 to 0.75.
const ARM_MIN: Vec3 = Vec3::new(0.2, -0.6, 0.45);

/// The far corner of the first-person arm box (see `ARM_MIN`, own art,
/// R21).
const ARM_MAX: Vec3 = Vec3::new(0.45, -0.25, 0.75);

/// The pivot of the arm swing in view space (own art, R21).
const ARM_PIVOT: Vec3 = Vec3::new(0.4, -0.5, 0.6);

/// The thickness of a flat held item in blocks (own art, R21).
const FLAT_ITEM_DEPTH: f64 = 0.03;

/// The faces of a box as four corner indices, each cycled in order.
/// Corner `i` has x from bit 0, y from bit 1, and z from bit 2
/// (structural, R123).
const FACES: [[usize; 4]; 6] = [
  [0, 2, 6, 4],
  [1, 5, 7, 3],
  [0, 4, 5, 1],
  [2, 3, 7, 6],
  [0, 1, 3, 2],
  [4, 6, 7, 5],
];

/// The pairs of corner indices joined by an edge of a box (structural,
/// R123).
const EDGES: [(usize, usize); 12] = [
  (0, 1),
  (2, 3),
  (4, 5),
  (6, 7),
  (0, 2),
  (1, 3),
  (4, 6),
  (5, 7),
  (0, 4),
  (1, 5),
  (2, 6),
  (3, 7),
];

/// The divisor of a 53-bit fraction (R123).
const FRACTION_DIVISOR: f64 = 9_007_199_254_740_992.0;

/// One box of a model: its extent in model space (feet at the origin,
/// +Z forward, +X right), its colour, the pivot it turns about, and the
/// pitch in radians about the pivot's X axis.
type Part = (Aabb, Rgb, Vec3, f64);

/// An overlay blended over every colour of a model: colour and opacity.
type Overlay = Option<(Rgb, f32)>;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The box models of every entity the v1 renders (Spec 13.4).
///
/// Mobs, items, orbs, primed TNT, falling blocks, arrows, and lightning
/// are drawn as flat-shaded boxes; the player and the hand use the same
/// boxes. Helper functions below serve these models.
#[derive(Debug)]
pub struct EntityModel {
  /// The catalog, for mob sizes and item and block names.
  content: &'static Content,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityModel {
  /// A model set over the catalog `content`.
  pub fn new(content: &'static Content) -> EntityModel {
    EntityModel { content }
  }

  /// Draws one entity at its partial-tick position.
  ///
  /// Returns the number of triangles handed to the fill, before the
  /// near-plane and depth tests.
  ///
  /// # Panics
  ///
  /// When the catalog has no row for the entity's mob or block kind, a
  /// broken catalog invariant.
  pub fn draw_entity(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    entity: &Entity,
    partial: f32,
  ) -> u32 {
    let feet = entity.body.lerp_pos(partial);
    let yaw = lerp_angle(entity.body.prev_yaw, entity.body.yaw, partial);
    let age = f64::from(entity.age) + f64::from(partial);
    match &entity.kind {
      EntityKind::Mob(mob) => {
        let def = self.content.mob(mob.kind);
        let speed = entity.body.velocity.horizontal_length();
        let swing = swing_amount(speed) * (age * SWING_RATE).sin();
        let parts = mob_parts(mob.kind, def.width, def.height, swing);
        let dying = mob.death_ticks > 0;
        let roll = if dying {
          let t = (f64::from(mob.death_ticks) + f64::from(partial))
            .min(DEATH_TICKS)
            / DEATH_TICKS;
          -(DEATH_ANGLE_DEG * t).to_radians()
        } else {
          0.0
        };
        let overlay = if dying || mob.damage_window.hurt_flash > 0 {
          Some((HURT_RGB, HURT_ALPHA))
        } else if mob.swell > 0 && (mob.swell / SWELL_STEP) % 2 == 1 {
          Some((Rgb::from_hex(0xFF_FF_FF), FLASH_ALPHA))
        } else {
          None
        };
        draw_parts(fb, cam, feet, yaw, roll, &parts, overlay)
      }
      EntityKind::Item(item) => {
        let name = item.stack.def(self.content).name;
        let bob = 0.5 * ITEM_CUBE + 0.04 * (age * 0.1).sin();
        let spin = age * 0.05;
        let centre = feet + Vec3::new(0.0, bob, 0.0);
        cube(fb, cam, centre, ITEM_CUBE, name_hue(name), spin)
      }
      EntityKind::ExperienceOrb(_) => {
        let centre = feet + Vec3::new(0.0, ITEM_CUBE, 0.0);
        cube(fb, cam, centre, ITEM_CUBE, ORB_RGB, 0.0)
      }
      EntityKind::PrimedTnt(tnt) => {
        let flash =
          tnt.fuse < TNT_FLASH_BELOW && (tnt.fuse / TNT_FLASH_STEP) % 2 == 1;
        let colour = if flash { TNT_FLASH_RGB } else { TNT_RGB };
        let centre = feet + Vec3::new(0.0, 0.5 * BLOCK_CUBE, 0.0);
        cube(fb, cam, centre, BLOCK_CUBE, colour, 0.0)
      }
      EntityKind::FallingBlock(falling) => {
        let kind = self.content.blocks.kind_of(falling.state);
        let id = self.content.blocks.id(kind);
        let name = self.content.blocks.def(id).name;
        let centre = feet + Vec3::new(0.0, 0.5 * BLOCK_CUBE, 0.0);
        cube(fb, cam, centre, BLOCK_CUBE, name_hue(name), 0.0)
      }
      EntityKind::Arrow(_) => {
        let v = entity.body.velocity;
        let horizontal = v.x.hypot(v.z);
        let yaw = (-v.x).atan2(v.z);
        let pitch = -v.y.atan2(horizontal);
        let part: Part = (arrow_box(), ARROW_RGB, Vec3::ZERO, pitch);
        draw_parts(fb, cam, feet, yaw, 0.0, &[part], None)
      }
      EntityKind::LightningBolt(bolt) => {
        let life = u64::from(bolt.life as u32);
        let seed = u64::from(entity.id.0) ^ (life << 32);
        draw_bolt(fb, cam, feet, seed)
      }
    }
  }

  /// Draws the player in third person at its partial-tick position.
  ///
  /// `time` is the game time in ticks plus the partial tick, which
  /// drives the walk swing. Dead players are not drawn.
  pub fn draw_player(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    player: &Player,
    time: f64,
    partial: f32,
  ) -> u32 {
    if player.dead {
      return 0;
    }
    let feet = player.body.lerp_pos(partial);
    let yaw = lerp_angle(player.body.prev_yaw, player.body.yaw, partial);
    let speed = player.body.velocity.horizontal_length();
    let scale = player_scale(&player.body);
    let parts = player_parts(scale, time, speed, player.body.pitch);
    draw_parts(fb, cam, feet, yaw, 0.0, &parts, None)
  }

  /// Draws the player into `fb` for the inventory screen.
  ///
  /// The model stands at the origin of `fb`'s camera and turns toward
  /// the pointer offset `look_x` and `look_y`, each from -1 to 1.
  pub fn draw_preview(
    &self,
    fb: &mut Framebuffer,
    player: &Player,
    look_x: f64,
    look_y: f64,
  ) -> u32 {
    let cam = Camera {
      eye: Vec3::new(0.0, PREVIEW_EYE_Y, PREVIEW_DISTANCE),
      yaw: 180.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: PREVIEW_FOV_DEG,
      near: 0.05,
      far: 64.0,
    };
    let scale = player_scale(&player.body);
    let parts = player_parts(scale, 0.0, 0.0, (-look_y * 20.0) as f32);
    let yaw = look_x.clamp(-1.0, 1.0) * PREVIEW_TURN_DEG;
    draw_parts(fb, &cam, Vec3::ZERO, yaw.to_radians(), 0.0, &parts, None)
  }

  /// Draws the first-person hand and the selected item in view space.
  ///
  /// `swing` runs from 0 (rest) to 1 (the swing's end).
  ///
  /// # Panics
  ///
  /// When the held item is not registered in the catalog.
  pub fn draw_hand(
    &self,
    fb: &mut Framebuffer,
    cam: &Camera,
    held: Option<&ItemStack>,
    swing: f64,
  ) -> u32 {
    let axes = view_basis(cam);
    let tangents = half_tangents(cam, fb.width, fb.height);
    let angle = swing * HAND_SWING_TURNS * std::f64::consts::FRAC_PI_2;
    let arm = view_box(ARM_MIN, ARM_MAX, ARM_PIVOT, angle);
    let mut count = 0;
    let corners = arm.map(|c| to_view(axes, cam.eye, c));
    count += draw_box(fb, cam, tangents, axes, &corners, HAND_RGB);
    if let Some(stack) = held {
      let hue = name_hue(stack.def(self.content).name);
      let is_block =
        matches!(stack.def(self.content).kind, ItemKind::Block(_));
      let item = if is_block {
        (Vec3::new(0.1, -0.5, 0.45), Vec3::new(0.35, -0.25, 0.7))
      } else {
        let z = ARM_MIN.z - 0.05;
        (
          Vec3::new(0.14, -0.5, z),
          Vec3::new(0.34, -0.25, z + FLAT_ITEM_DEPTH),
        )
      };
      let item_box = view_box(item.0, item.1, ARM_PIVOT, angle);
      let corners = item_box.map(|c| to_view(axes, cam.eye, c));
      count += draw_box(fb, cam, tangents, axes, &corners, hue);
    }
    count
  }

  /// Draws the wireframe of a hitbox in white (12.10.2, F3+B).
  pub fn draw_hitbox(&self, fb: &mut Framebuffer, cam: &Camera, aabb: Aabb) {
    draw_wire_box(fb, cam, aabb, HITBOX_RGB);
  }
}

/// Draws the twelve edges of `aabb` in `colour`, with depth testing.
///
/// Serves the hitbox and the block outline (12.10.2).
pub(crate) fn draw_wire_box(
  fb: &mut Framebuffer,
  cam: &Camera,
  aabb: Aabb,
  colour: u32,
) {
  let corners = box_corners(aabb);
  for (a, b) in EDGES {
    draw_line(fb, cam, corners[a], corners[b], colour);
  }
}

/// Draws a line segment with depth testing, clipped at the near plane.
///
/// Serves the hitbox and chunk border overlays (12.10.2).
pub(crate) fn draw_line(
  fb: &mut Framebuffer,
  cam: &Camera,
  a: Vec3,
  b: Vec3,
  colour: u32,
) {
  let axes = view_basis(cam);
  let near = f64::from(cam.near);
  let za = (a - cam.eye).dot(axes.0);
  let zb = (b - cam.eye).dot(axes.0);
  if za < near && zb < near {
    return;
  }
  let (a, b) = if za < near {
    (a.lerp(b, (near - za) / (zb - za)), b)
  } else if zb < near {
    (a, a.lerp(b, (near - za) / (zb - za)))
  } else {
    (a, b)
  };
  let tangents = half_tangents(cam, fb.width, fb.height);
  let size = (fb.width, fb.height);
  let Some((x0, y0, z0)) = project(cam, axes, tangents, size, a) else {
    return;
  };
  let Some((x1, y1, z1)) = project(cam, axes, tangents, size, b) else {
    return;
  };
  let dx = x1 - x0;
  let dy = y1 - y0;
  let steps = dx.abs().max(dy.abs()).ceil().clamp(1.0, 8192.0) as u32;
  let stride = fb.width as usize;
  for s in 0..=steps {
    let t = f64::from(s) / f64::from(steps);
    let px = (x0 + dx * t).floor();
    let py = (y0 + dy * t).floor();
    if px < 0.0 || py < 0.0 {
      continue;
    }
    if px >= f64::from(fb.width) || py >= f64::from(fb.height) {
      continue;
    }
    let inv = z0 + (z1 - z0) * t;
    let idx = py as usize * stride + px as usize;
    if inv > f64::from(fb.depth[idx]) {
      fb.depth[idx] = inv as f32;
      fb.color[idx] = colour;
    }
  }
}

/// The interpolated angle in degrees between `prev` and `cur`, taking
/// the short way round.
fn lerp_angle(prev: f32, cur: f32, t: f32) -> f64 {
  let mut delta = cur - prev;
  while delta > 180.0 {
    delta -= 360.0;
  }
  while delta < -180.0 {
    delta += 360.0;
  }
  f64::from(prev + delta * t).to_radians()
}

/// The swing amplitude for a horizontal speed in blocks per tick.
fn swing_amount(speed: f64) -> f64 {
  (speed / FULL_SWING_SPEED).min(1.0) * SWING_MAX
}

/// The player's size relative to its standing height (9.1.2).
fn player_scale(body: &Body) -> f64 {
  let aabb = body.aabb();
  (aabb.max.y - aabb.min.y) / PLAYER_HEIGHT
}

/// The boxes of a mob standing on its feet, with its legs at `swing`.
///
/// Mobs are a body, a head at the front, four legs, and arms for the
/// two bipeds. The proportions are our own (R11, R21).
fn mob_parts(
  kind: MobKind,
  width: f64,
  height: f64,
  swing: f64,
) -> Vec<Part> {
  let (body_rgb, head_rgb, leg_rgb) = mob_colours(kind);
  let leg_h = 0.4 * height;
  let leg_w = 0.28 * width;
  let body_top = leg_h + 0.5 * height;
  let half_w = 0.5 * width;
  let half_d = 0.35 * width;
  let head_side = 0.6 * width.min(height);
  let head_bottom = body_top - 0.6 * head_side;
  let mut parts: Vec<Part> = Vec::new();
  for (x, z, phase) in [
    (-half_w + 0.5 * leg_w, half_d - 0.5 * leg_w, 1.0),
    (half_w - 0.5 * leg_w, half_d - 0.5 * leg_w, -1.0),
    (-half_w + 0.5 * leg_w, -half_d + 0.5 * leg_w, -1.0),
    (half_w - 0.5 * leg_w, -half_d + 0.5 * leg_w, 1.0),
  ] {
    let min = Vec3::new(x - 0.5 * leg_w, 0.0, z - 0.5 * leg_w);
    let max = Vec3::new(x + 0.5 * leg_w, leg_h, z + 0.5 * leg_w);
    let pivot = Vec3::new(x, leg_h, z);
    parts.push((Aabb::new(min, max), leg_rgb, pivot, phase * swing));
  }
  let body = Aabb::new(
    Vec3::new(-half_w, leg_h, -half_d),
    Vec3::new(half_w, body_top, half_d),
  );
  parts.push((body, body_rgb, Vec3::ZERO, 0.0));
  let head_min = Vec3::new(-0.5 * head_side, head_bottom, half_d);
  let head_max =
    Vec3::new(0.5 * head_side, head_bottom + head_side, half_d + head_side);
  parts.push((Aabb::new(head_min, head_max), head_rgb, Vec3::ZERO, 0.0));
  if matches!(kind, MobKind::Zombie | MobKind::Skeleton) {
    for sign in [-1.0, 1.0] {
      let x = sign * (half_w + 0.5 * leg_w);
      let low = body_top - 0.5 * height;
      let min = Vec3::new(x - 0.5 * leg_w, low, -0.5 * leg_w);
      let max = Vec3::new(x + 0.5 * leg_w, body_top, 0.5 * leg_w);
      let pivot = Vec3::new(x, body_top, 0.0);
      parts.push((Aabb::new(min, max), body_rgb, pivot, -swing));
    }
  }
  parts
}

/// The body, head, and leg colours of a mob (our own palette, R21).
fn mob_colours(kind: MobKind) -> (Rgb, Rgb, Rgb) {
  match kind {
    MobKind::Pig => (
      Rgb::from_hex(0xE8_A0_A0),
      Rgb::from_hex(0xE8_A0_A0),
      Rgb::from_hex(0xD0_8A_8A),
    ),
    MobKind::Cow => (
      Rgb::from_hex(0x5A_3D_22),
      Rgb::from_hex(0xE8_E0_D0),
      Rgb::from_hex(0x3D_2A_18),
    ),
    MobKind::Sheep => (
      Rgb::from_hex(0xE6_E6_E6),
      Rgb::from_hex(0xC8_C0_B8),
      Rgb::from_hex(0x6A_6A_6A),
    ),
    MobKind::Chicken => (
      Rgb::from_hex(0xF2_F2_F2),
      Rgb::from_hex(0xF2_F2_F2),
      Rgb::from_hex(0xD8_9A_3A),
    ),
    MobKind::Zombie => (
      Rgb::from_hex(0x3A_6E_A5),
      Rgb::from_hex(0x5C_8C_3C),
      Rgb::from_hex(0x2A_3A_5A),
    ),
    MobKind::Skeleton => (
      Rgb::from_hex(0xC8_C8_C0),
      Rgb::from_hex(0xD8_D8_D0),
      Rgb::from_hex(0xB8_B8_B0),
    ),
    MobKind::Creeper => (
      Rgb::from_hex(0x3C_9A_3C),
      Rgb::from_hex(0x2F_7A_2F),
      Rgb::from_hex(0x2A_6A_2A),
    ),
    MobKind::Spider => (
      Rgb::from_hex(0x2B_23_20),
      Rgb::from_hex(0x2B_23_20),
      Rgb::from_hex(0x1F_1A_18),
    ),
  }
}

/// The boxes of the player: two legs, a body, two arms, and a head.
///
/// `scale` shrinks the model when sneaking. The walk swing follows
/// `time` and `speed`; `head_pitch` is the look pitch in degrees.
fn player_parts(
  scale: f64,
  time: f64,
  speed: f64,
  head_pitch: f32,
) -> Vec<Part> {
  let swing = swing_amount(speed) * (time * SWING_RATE).sin();
  let s = |v: f64| v * scale;
  let mut parts: Vec<Part> = Vec::new();
  for (x, phase) in [(-0.125, 1.0), (0.125, -1.0)] {
    let min = Vec3::new(s(x - 0.125), 0.0, s(-0.125));
    let max = Vec3::new(s(x + 0.125), s(0.75), s(0.125));
    let pivot = Vec3::new(s(x), s(0.75), 0.0);
    parts.push((Aabb::new(min, max), TROUSER_RGB, pivot, phase * swing));
  }
  let body = Aabb::new(
    Vec3::new(s(-0.25), s(0.75), s(-0.125)),
    Vec3::new(s(0.25), s(1.3), s(0.125)),
  );
  parts.push((body, SHIRT_RGB, Vec3::ZERO, 0.0));
  for (x, phase) in [(-0.375, -1.0), (0.375, 1.0)] {
    let min = Vec3::new(s(x - 0.125), s(0.55), s(-0.125));
    let max = Vec3::new(s(x + 0.125), s(1.3), s(0.125));
    let pivot = Vec3::new(s(x), s(1.3), 0.0);
    parts.push((Aabb::new(min, max), SHIRT_RGB, pivot, phase * swing));
  }
  let head_min = Vec3::new(s(-0.25), s(1.3), s(-0.25));
  let head_max = Vec3::new(s(0.25), s(1.8), s(0.25));
  let pitch = (-f64::from(head_pitch)).clamp(-45.0, 45.0).to_radians();
  let pivot = Vec3::new(0.0, s(1.3), 0.0);
  parts.push((Aabb::new(head_min, head_max), SKIN_RGB, pivot, pitch));
  parts
}

/// The box of a view-space or model-space extent turned about `pivot`.
fn view_box(min: Vec3, max: Vec3, pivot: Vec3, pitch: f64) -> [Vec3; 8] {
  let mut corners = box_corners(Aabb::new(min, max));
  for c in corners.iter_mut() {
    *c = rot_x(*c - pivot, pitch) + pivot;
  }
  corners
}

/// The eight corners of `aabb`, indexed by the bits of `FACES`.
fn box_corners(aabb: Aabb) -> [Vec3; 8] {
  let (lo, hi) = (aabb.min, aabb.max);
  let pick = |bit: usize, a: f64, b: f64| if bit == 0 { a } else { b };
  let mut out = [Vec3::ZERO; 8];
  for (i, slot) in out.iter_mut().enumerate() {
    *slot = Vec3::new(
      pick(i & 1, lo.x, hi.x),
      pick((i >> 1) & 1, lo.y, hi.y),
      pick((i >> 2) & 1, lo.z, hi.z),
    );
  }
  out
}

/// A view-space point in world space, from the camera's axes.
fn to_view(axes: Axes, eye: Vec3, p: Vec3) -> Vec3 {
  eye + axes.0 * p.z + axes.1 * p.x + axes.2 * p.y
}

/// Rotates `v` about the X axis by `a` radians (the Y and Z plane).
fn rot_x(v: Vec3, a: f64) -> Vec3 {
  let (s, c) = a.sin_cos();
  Vec3::new(v.x, v.y * c - v.z * s, v.y * s + v.z * c)
}

/// Rotates `v` about the Z axis by `a` radians (the X and Y plane).
fn rot_z(v: Vec3, a: f64) -> Vec3 {
  let (s, c) = a.sin_cos();
  Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
}

/// The world point of a model-space point, after the part's pivot turn
/// and the entity's roll and yaw about its feet.
fn place(
  feet: Vec3,
  yaw: f64,
  roll: f64,
  p: Vec3,
  pivot: Vec3,
  pitch: f64,
) -> Vec3 {
  let turned = rot_x(p - pivot, pitch) + pivot;
  let r = rot_z(turned, roll);
  let (s, c) = yaw.sin_cos();
  let forward = Vec3::new(-s, 0.0, c);
  let right = Vec3::new(-c, 0.0, -s);
  feet + right * r.x + Vec3::new(0.0, r.y, 0.0) + forward * r.z
}

/// Draws every part of a model placed at `feet`.
fn draw_parts(
  fb: &mut Framebuffer,
  cam: &Camera,
  feet: Vec3,
  yaw: f64,
  roll: f64,
  parts: &[Part],
  overlay: Overlay,
) -> u32 {
  let axes = view_basis(cam);
  let tangents = half_tangents(cam, fb.width, fb.height);
  let mut count = 0;
  for &(aabb, colour, pivot, pitch) in parts {
    let corners =
      box_corners(aabb).map(|c| place(feet, yaw, roll, c, pivot, pitch));
    let tint = match overlay {
      Some((rgb, alpha)) => colour.lerp(rgb, alpha),
      None => colour,
    };
    count += draw_box(fb, cam, tangents, axes, &corners, tint);
  }
  count
}

/// A cube of side `side` centred on `centre`, turned by `yaw` radians.
fn cube(
  fb: &mut Framebuffer,
  cam: &Camera,
  centre: Vec3,
  side: f64,
  colour: Rgb,
  yaw: f64,
) -> u32 {
  let half = 0.5 * side;
  let aabb =
    Aabb::new(Vec3::new(-half, -half, -half), Vec3::new(half, half, half));
  let part: Part = (aabb, colour, Vec3::ZERO, 0.0);
  draw_parts(fb, cam, centre, yaw, 0.0, &[part], None)
}

/// The thin shaft of an arrow along its local forward axis.
fn arrow_box() -> Aabb {
  Aabb::new(
    Vec3::new(-ARROW_HALF_WIDTH, -ARROW_HALF_WIDTH, -ARROW_HALF_LENGTH),
    Vec3::new(ARROW_HALF_WIDTH, ARROW_HALF_WIDTH, ARROW_HALF_LENGTH),
  )
}

/// Draws a jagged lightning bolt rising from `feet`.
fn draw_bolt(
  fb: &mut Framebuffer,
  cam: &Camera,
  feet: Vec3,
  seed: u64,
) -> u32 {
  let axes = view_basis(cam);
  let tangents = half_tangents(cam, fb.width, fb.height);
  let mut count = 0;
  let mut previous = feet;
  for i in 1..=BOLT_SEGMENTS {
    let frac = f64::from(i) / f64::from(BOLT_SEGMENTS);
    let key = seed ^ u64::from(i).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let jitter = (mix64(key) >> 11) as f64 / FRACTION_DIVISOR - 0.5;
    let next =
      feet + Vec3::new(jitter * BOLT_JITTER, BOLT_HEIGHT * frac, 0.0);
    let lo = Vec3::new(
      previous.x.min(next.x) - BOLT_HALF_WIDTH,
      previous.y.min(next.y),
      previous.z.min(next.z) - BOLT_HALF_WIDTH,
    );
    let hi = Vec3::new(
      previous.x.max(next.x) + BOLT_HALF_WIDTH,
      previous.y.max(next.y),
      previous.z.max(next.z) + BOLT_HALF_WIDTH,
    );
    let corners = box_corners(Aabb::new(lo, hi));
    count += draw_box(fb, cam, tangents, axes, &corners, BOLT_RGB);
    previous = next;
  }
  count
}

/// Draws one box given its eight world corners, one colour per face.
///
/// Each face is shaded by its normal (L6016) and split into two
/// triangles. Returns the number of triangles handed to the fill.
fn draw_box(
  fb: &mut Framebuffer,
  cam: &Camera,
  tangents: (f64, f64),
  axes: Axes,
  corners: &[Vec3; 8],
  colour: Rgb,
) -> u32 {
  let size = (fb.width, fb.height);
  let mut centre = Vec3::ZERO;
  for c in corners {
    centre = centre + *c;
  }
  centre = centre * (1.0 / 8.0);
  let mut count = 0;
  for face in FACES {
    let [a, b, c, d] = face.map(|i| corners[i]);
    let face_centre = (a + b + c + d) * 0.25;
    let mut normal = (b - a).cross(c - a);
    let len = normal.length();
    if len < 1e-12 {
      continue;
    }
    normal = normal * (1.0 / len);
    if normal.dot(face_centre - centre) < 0.0 {
      normal = -normal;
    }
    let shade = light(normal);
    let fill = colour.scale(shade).to_u32();
    for tri in [[a, b, c], [a, c, d]] {
      let mut screen = [(0.0, 0.0, 0.0); 3];
      let mut visible = true;
      for (slot, p) in screen.iter_mut().zip(tri) {
        match project(cam, axes, tangents, size, p) {
          Some(point) => *slot = point,
          None => visible = false,
        }
      }
      if visible {
        fill_triangle(fb, screen, fill);
        count += 1;
      }
    }
  }
  count
}

/// The entity light of a unit normal, from two fixed directions
/// (L6016): ambient 0.4 plus 0.6 times the two clamped dot products,
/// capped at 1.
fn light(normal: Vec3) -> f32 {
  let a = LIGHT_A.normalized().dot(normal).max(0.0);
  let b = LIGHT_B.normalized().dot(normal).max(0.0);
  (AMBIENT + DIRECTIONAL * (a + b)).min(1.0) as f32
}

/// Fills a screen triangle of (x, y, 1/z) points with a flat colour,
/// keeping only pixels nearer than the depth buffer.
fn fill_triangle(
  fb: &mut Framebuffer,
  tri: [(f64, f64, f64); 3],
  colour: u32,
) {
  let [(ax, ay, az), (bx, by, bz), (cx, cy, cz)] = tri;
  let area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
  if area.abs() < 1e-12 {
    return;
  }
  let width = fb.width as f64;
  let height = fb.height as f64;
  let min_x = ax.min(bx).min(cx).floor().max(0.0);
  let max_x = ax.max(bx).max(cx).ceil().min(width - 1.0);
  let min_y = ay.min(by).min(cy).floor().max(0.0);
  let max_y = ay.max(by).max(cy).ceil().min(height - 1.0);
  if min_x > max_x || min_y > max_y {
    return;
  }
  let stride = fb.width as usize;
  for py in min_y as usize..=max_y as usize {
    for px in min_x as usize..=max_x as usize {
      let (x, y) = (px as f64 + 0.5, py as f64 + 0.5);
      let w0 = ((bx - x) * (cy - y) - (by - y) * (cx - x)) / area;
      let w1 = ((x - ax) * (cy - ay) - (y - ay) * (cx - ax)) / area;
      let w2 = 1.0 - w0 - w1;
      /// Slack in the edge tests, so pixels on a shared edge are kept
      /// (own tunable, R121).
      const EPS: f64 = -1e-9;
      if w0 < EPS || w1 < EPS || w2 < EPS {
        continue;
      }
      let inv = w0 * az + w1 * bz + w2 * cz;
      let idx = py * stride + px;
      if inv > f64::from(fb.depth[idx]) {
        fb.depth[idx] = inv as f32;
        fb.color[idx] = colour;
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
  fn zero_yaw_faces_plus_z_and_right_is_minus_x() {
    let fwd = Vec3::new(0.0, 0.0, 1.0);
    let p = place(Vec3::ZERO, 0.0, 0.0, fwd, Vec3::ZERO, 0.0);
    assert!((p.z - 1.0).abs() < 1e-9);
    let side = Vec3::new(1.0, 0.0, 0.0);
    let r = place(Vec3::ZERO, 0.0, 0.0, side, Vec3::ZERO, 0.0);
    assert!((r.x + 1.0).abs() < 1e-9);
  }

  #[test]
  fn box_corners_span_the_extent() {
    let aabb = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0));
    let corners = box_corners(aabb);
    assert_eq!(corners[0], Vec3::ZERO);
    assert_eq!(corners[7], Vec3::new(1.0, 2.0, 3.0));
  }

  #[test]
  fn light_is_ambient_for_a_side_facing_away() {
    let down = Vec3::new(0.0, -1.0, 0.0);
    assert!((light(down) - AMBIENT as f32).abs() < 1e-6);
  }

  #[test]
  fn fill_triangle_writes_nearer_pixels_only() {
    let mut fb = Framebuffer::new(4, 4);
    let near = [(0.0, 0.0, 2.0), (4.0, 0.0, 2.0), (0.0, 4.0, 2.0)];
    fill_triangle(&mut fb, near, 0x0000_FF00);
    assert_eq!(fb.color[0], 0x0000_FF00);
    let far = [(0.0, 0.0, 1.0), (4.0, 0.0, 1.0), (0.0, 4.0, 1.0)];
    fill_triangle(&mut fb, far, 0x00FF_0000);
    assert_eq!(fb.color[0], 0x0000_FF00);
  }

  #[test]
  fn lerp_angle_takes_the_short_way() {
    let a = lerp_angle(170.0, -170.0, 0.5);
    assert!((a.to_degrees() - 180.0).abs() < 1e-6);
  }
}
