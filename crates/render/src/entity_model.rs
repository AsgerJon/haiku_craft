//! EntityModel: code-built box models for mobs, items, the player, and
//! the first-person hand, with a depth-tested triangle fill (Spec 13.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorMaterial, ArmorPiece, Content, ItemKind, MobKind, ThrownKind,
};
use haiku_core::{mix64, Aabb, Rgb, Vec3};
use haiku_items::{EquipmentSlot, ItemStack};
use haiku_mobs::{Entity, EntityKind};
use haiku_player::{Body, MainHand, Player};

use crate::armour_texture::armour_skin;
use crate::camera::Camera;
use crate::display_pose::{
  DisplayPose, FIRST_PERSON_BLOCK, FIRST_PERSON_FLAT,
};
use crate::flat_batch::FlatBatch;
use crate::gui_painter::name_hue;
use crate::item_model::ItemModel;
use crate::renderer::{view_basis, Axes};
use crate::skin::Skin;
use crate::skin_faces::push_texels;
use crate::skin_region::{SkinRegion, PLAYER_SKIN_REGIONS};
use crate::textured_batch::TexturedBatch;
use crate::textured_triangle::TexturedTriangle;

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

/// One texel of the player model, in blocks: the 32 texels of the model's
/// height span the player's height, so the skin is laid on the body at its
/// own scale (R173).
const TEXEL: f64 = PLAYER_HEIGHT / 32.0;

/// The indices of the player's boxes in `player_parts`, in the order it
/// builds them (R162, R164).
pub(crate) const PART_RIGHT_LEG: usize = 0;
pub(crate) const PART_LEFT_LEG: usize = 1;
pub(crate) const PART_BODY: usize = 2;
pub(crate) const PART_RIGHT_ARM: usize = 3;
pub(crate) const PART_LEFT_ARM: usize = 4;
pub(crate) const PART_HEAD: usize = 5;

/// How far worn armour stands off the body, in blocks: one texel (own
/// art, R164).
const ARMOUR_GROW: f64 = 1.0 * TEXEL;

/// How far a worn chestplate's arms stand off the arms, in blocks: two
/// texels. The arms overlap the body inside the chestplate, so their front
/// faces must lie in front of the body's, or the two fight for depth (own
/// art, R172).
const ARM_GROW: f64 = 2.0 * TEXEL;

/// The height of worn boots above the feet, in blocks: four texels (own
/// art, R164).
const BOOT_HEIGHT: f64 = 4.0 * TEXEL;

/// How far a worn chestplate stands off the body, in blocks: one and a
/// half texels, so that its faces do not share the plane of the leggings
/// it covers at the hips (own art, R164).
const CHEST_GROW: f64 = 1.5 * TEXEL;

/// How far worn boots stand off the leg, in blocks: one and a half texels,
/// so that they lie outside the leggings and do not share their faces
/// (own art, R164).
const BOOT_GROW: f64 = 1.5 * TEXEL;

/// How far the outer skin layer stands off its base, in blocks: half a
/// texel (R162).
const OUTER_GROW: f64 = 0.5 * TEXEL;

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
const HITBOX_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The skin colour of the player (own palette, R21).
const SKIN_RGB: Rgb = Rgb::from_hex(0xD9_A7_7B);

/// The shirt colour of the player (own palette, R21).
const SHIRT_RGB: Rgb = Rgb::from_hex(0x2F_7F_A8);

/// The trouser colour of the player (own palette, R21).
const TROUSER_RGB: Rgb = Rgb::from_hex(0x3A_3F_7A);

/// The preview camera distance in blocks (own art, R21).
const PREVIEW_DISTANCE: f64 = 4.0;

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

/// The turn of the bare arm at the peak of a swing, in quarter turns
/// about the shoulder (own art, R21, R216): half a quarter turn, 45
/// degrees, so the fist strikes down and inward and stays in view beside
/// the hotbar. A full quarter turn took it below the hotbar.
const HAND_SWING_TURNS: f64 = 0.5;

/// The tint of held geometry, which is not biome-tinted (R156).
const HELD_TINT: [f32; 3] = [1.0; 3];

/// The first-person arm in view space (own art, R21, R212, R213, R216): a
/// limb 0.75 blocks long, hanging from its shoulder `ARM_PIVOT` down to the
/// wrist at the bottom of the box. The skin's arm rows run along this
/// length, so the wrist (and the bracelet) sits at the hand end. x from
/// 0.75 to 1.0, z from 0.75 to 1.05, y from -1.85 (the wrist) to -1.1 (the
/// shoulder). R216 moved the whole arm 0.9 blocks to the left, from the
/// corner of the screen to beside the hotbar.
const ARM_MIN: Vec3 = Vec3::new(0.75, -1.85, 0.75);

/// The far corner of the first-person arm box, the shoulder end (see
/// `ARM_MIN`, own art, R21, R212, R213, R216).
const ARM_MAX: Vec3 = Vec3::new(1.0, -1.1, 1.05);

/// The shoulder: the pivot of the arm in view space, below the bottom edge
/// to the right of the hotbar (own art, R212, R213, R216).
const ARM_PIVOT: Vec3 = Vec3::new(1.0, -1.1, 0.8);

/// The vertical field of view in degrees at which the arm's pose was fitted
/// and approved (R213). The arm is drawn as at this field whatever the
/// camera's own field, so, like the held item (spec 5917), it does not
/// change with the field of view setting (R216).
const ARM_POSE_FIELD_DEG: f64 = 105.6;

/// The pitch of the first-person arm at rest, in radians about the
/// shoulder: minus 135 degrees, so the arm points ahead, away from the eye
/// (own art, R212, R213).
const ARM_REST_LIFT: f64 = -2.356;

/// The yaw of the first-person arm at rest, in radians about the shoulder's
/// vertical axis: minus 35 degrees, which turns the forward arm to the
/// left, toward the middle of the view (own art, R212, R213).
const ARM_YAW: f64 = -0.6109;

/// The field of view in degrees at which the hand and the held item are
/// drawn, whatever the camera's own field (spec 5917).
const HAND_FIELD_DEG: f64 = 70.0;

/// The anchor of a held item in the hand frame, in blocks (own placement,
/// R215). The hand frame has x to the right, y up, and z toward the viewer,
/// the frame of the spec's display placements. Fitted to the reference clip
/// (textures/tool_usage.mp4, a wooden pickaxe at rest): silhouette overlap
/// 0.98, reached from two starting points (the clip now sits in textures/,
/// R361).
const HELD_ANCHOR: Vec3 = Vec3::new(0.545, -0.52, -0.735);

/// How far a held item moves at the peak of a swing, in the hand frame:
/// toward the middle of the view and up (own art, R215, fitted to the swing
/// peak of the reference clip).
const SWING_MOVE: Vec3 = Vec3::new(-0.365, 0.235, 0.0);

/// The turn of a held item about x at the peak of a swing, in degrees: the
/// chop that tips its head forward (own art, R215, fitted as `SWING_MOVE`).
const SWING_CHOP_DEG: f64 = -81.0;

/// The turn of a held item about y at the peak of a swing, in degrees, after
/// the chop: it turns the item's face to the viewer (own art, R215, fitted
/// as `SWING_MOVE`).
const SWING_TURN_DEG: f64 = 34.0;

/// The turn of the first-person arm for a swing: the rest pitch plus the
/// swing turn (R212).
fn hand_angle(swing: f64) -> f64 {
  ARM_REST_LIFT + swing * HAND_SWING_TURNS * std::f64::consts::FRAC_PI_2
}

/// The point `p` turned by the arm's pitch `angle` about the shoulder
/// `pivot`, then yawed by `ARM_YAW` about the same pivot (R212).
fn hand_turn(p: Vec3, pivot: Vec3, angle: f64) -> Vec3 {
  rot_y(rot_x(p - pivot, angle), ARM_YAW) + pivot
}

/// The hand frame point of `p`, a point of a held item's model placed by
/// `pose`, for a swing of `swing`, 0 at rest and 1 at the peak (R215). The
/// swing chops and turns the placed item about the anchor and moves it,
/// each in proportion to `swing`.
fn held_point(pose: &DisplayPose, swing: f64, p: Vec3) -> Vec3 {
  let placed = pose.apply(p);
  let chop = (SWING_CHOP_DEG * swing).to_radians();
  let turn = (SWING_TURN_DEG * swing).to_radians();
  rot_y(rot_x(placed, chop), turn) + HELD_ANCHOR + SWING_MOVE * swing
}

/// The scale of the hand frame's x and y that draws the hand as at the
/// fixed `HAND_FIELD_DEG`, though it is projected with `cam`'s own field
/// (spec 5917, R215). A point lands on the screen at x over its depth
/// times the half tangent of the field, so scaling x and y by the ratio of
/// the half tangents gives the picture of the fixed field.
fn hand_field(cam: &Camera) -> f64 {
  let half_tan = |deg: f64| (deg.to_radians() / 2.0).tan();
  half_tan(f64::from(cam.fov_y_degrees)) / half_tan(HAND_FIELD_DEG)
}

/// The world point of `p` in the hand frame (R215). The hand frame's z
/// points toward the viewer, so it is flipped into the view frame, and x
/// and y are scaled by `field` (see `hand_field`).
fn hand_to_world(axes: Axes, eye: Vec3, field: f64, p: Vec3) -> Vec3 {
  to_view(axes, eye, Vec3::new(p.x * field, p.y * field, -p.z))
}

/// The scale of the arm's x and y that draws the arm as at
/// `ARM_POSE_FIELD_DEG`, though it is projected with `cam`'s own field
/// (R216; see `hand_field`).
fn arm_field(cam: &Camera) -> f64 {
  let half_tan = |deg: f64| (deg.to_radians() / 2.0).tan();
  half_tan(f64::from(cam.fov_y_degrees)) / half_tan(ARM_POSE_FIELD_DEG)
}

/// The world point of the arm's view-space point `p` (z away from the
/// eye), with x and y scaled by `field` (see `arm_field`, R216).
fn arm_to_world(axes: Axes, eye: Vec3, field: f64, p: Vec3) -> Vec3 {
  to_view(axes, eye, Vec3::new(p.x * field, p.y * field, p.z))
}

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
/// +Z forward, -X the player's right, R178), its colour, the pivot it
/// turns about, and the pitch in radians about the pivot's X axis.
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
  /// The player's skin, or None for the plain colours (R162).
  skin: Option<Skin>,
  /// The armour texture of each piece in each material, built once (R172,
  /// R181).
  armour: Vec<((ArmorPiece, ArmorMaterial), Skin)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityModel {
  /// A model set over the catalog `content`.
  pub fn new(content: &'static Content) -> EntityModel {
    EntityModel {
      content,
      skin: None,
      armour: ArmorPiece::ALL
        .iter()
        .flat_map(|p| {
          ArmorMaterial::ALL
            .iter()
            .map(move |m| ((*p, *m), armour_skin(*p, *m)))
        })
        .collect(),
    }
  }

  /// Sets the skin the player model is drawn with, or None for the plain
  /// colours (R162).
  pub fn set_skin(&mut self, skin: Option<Skin>) {
    self.skin = skin;
  }

  /// Records one entity at its partial-tick position into `batch`.
  ///
  /// Returns the number of triangles recorded.
  ///
  /// # Panics
  ///
  /// When the catalog has no row for the entity's mob or block kind, a
  /// broken catalog invariant.
  pub fn draw_entity(
    &self,
    batch: &mut FlatBatch,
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
        draw_parts(batch, feet, yaw, roll, &parts, overlay)
      }
      EntityKind::Item(item) => {
        let name = item.stack.def(self.content).name;
        let bob = 0.5 * ITEM_CUBE + 0.04 * (age * 0.1).sin();
        let spin = age * 0.05;
        let centre = feet + Vec3::new(0.0, bob, 0.0);
        cube(batch, centre, ITEM_CUBE, name_hue(name), spin)
      }
      EntityKind::ExperienceOrb(_) => {
        let centre = feet + Vec3::new(0.0, ITEM_CUBE, 0.0);
        cube(batch, centre, ITEM_CUBE, ORB_RGB, 0.0)
      }
      EntityKind::PrimedTnt(tnt) => {
        let flash =
          tnt.fuse < TNT_FLASH_BELOW && (tnt.fuse / TNT_FLASH_STEP) % 2 == 1;
        let colour = if flash { TNT_FLASH_RGB } else { TNT_RGB };
        let centre = feet + Vec3::new(0.0, 0.5 * BLOCK_CUBE, 0.0);
        cube(batch, centre, BLOCK_CUBE, colour, 0.0)
      }
      EntityKind::FallingBlock(falling) => {
        let kind = self.content.blocks.kind_of(falling.state);
        let id = self.content.blocks.id(kind);
        let name = self.content.blocks.def(id).name;
        let centre = feet + Vec3::new(0.0, 0.5 * BLOCK_CUBE, 0.0);
        cube(batch, centre, BLOCK_CUBE, name_hue(name), 0.0)
      }
      EntityKind::Arrow(_) => {
        let v = entity.body.velocity;
        let horizontal = v.x.hypot(v.z);
        let yaw = (-v.x).atan2(v.z);
        let pitch = -v.y.atan2(horizontal);
        let part: Part = (arrow_box(), ARROW_RGB, Vec3::ZERO, pitch);
        draw_parts(batch, feet, yaw, 0.0, &[part], None)
      }
      EntityKind::EnderPearl(_) => {
        // A pearl is a small cube in its name's colour (APPROX, own art).
        const PEARL_CUBE: f64 = 0.25;
        let centre = feet + Vec3::new(0.0, 0.5 * PEARL_CUBE, 0.0);
        cube(batch, centre, PEARL_CUBE, name_hue("ender_pearl"), 0.0)
      }
      EntityKind::Thrown(thrown) => {
        // A thrown item is a small cube in its item's colour (APPROX, own
        // art, R367).
        const THROWN_CUBE: f64 = 0.25;
        let name = match thrown.kind {
          ThrownKind::Snowball => "snowball",
          ThrownKind::Egg => "egg",
          ThrownKind::FireCharge => "fire_charge",
          ThrownKind::WindCharge => "wind_charge",
          ThrownKind::ExperienceBottle => "experience_bottle",
        };
        let centre = feet + Vec3::new(0.0, 0.5 * THROWN_CUBE, 0.0);
        cube(batch, centre, THROWN_CUBE, name_hue(name), 0.0)
      }
      EntityKind::LightningBolt(bolt) => {
        let life = u64::from(bolt.life as u32);
        let seed = u64::from(entity.id.0) ^ (life << 32);
        draw_bolt(batch, feet, seed)
      }
    }
  }

  /// Records the player in third person at its partial-tick position.
  ///
  /// `time` is the game time in ticks plus the partial tick, which
  /// drives the walk swing. Dead players record nothing. Returns the
  /// number of triangles recorded.
  pub fn draw_player(
    &self,
    batch: &mut FlatBatch,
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
    // The body's pitch is positive when looking down, and it is interpolated
    // with the partial tick like the camera's. The head's argument is
    // positive when looking up (R175).
    let body = &player.body;
    let pitch = body.prev_pitch + (body.pitch - body.prev_pitch) * partial;
    let parts = player_parts(scale, time, speed, -pitch);
    self.draw_model(batch, player, feet, yaw, &parts)
  }

  /// Records the player for the inventory screen into `batch`.
  ///
  /// The model stands at the origin of the preview camera (see
  /// `preview_camera`) and turns toward the pointer offset `look_x` and
  /// `look_y`, each from -1 to 1. Returns the number of triangles
  /// recorded.
  pub fn draw_preview(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    look_x: f64,
    look_y: f64,
  ) -> u32 {
    let scale = player_scale(&player.body);
    let parts = player_parts(scale, 0.0, 0.0, (-look_y * 20.0) as f32);
    let yaw = (look_x.clamp(-1.0, 1.0) * PREVIEW_TURN_DEG).to_radians();
    self.draw_model(batch, player, Vec3::ZERO, yaw, &parts)
  }

  /// Records the body of the player and its worn armour (R173).
  ///
  /// Each body part is drawn as one flat quad per texel of the skin, or as
  /// a plain box when there is no skin. The armour follows, one texel per
  /// quad of its material's texture, over the boxes it covers. Every part
  /// is placed at `feet`, turned by `yaw`, and posed by `parts`.
  fn draw_model(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    feet: Vec3,
    yaw: f64,
    parts: &[Part],
  ) -> u32 {
    let mut count = 0;
    for (index, region) in PLAYER_SKIN_REGIONS.iter().enumerate() {
      let (aabb, _, pivot, pitch) = parts[index];
      let to_world = |p: Vec3| place(feet, yaw, 0.0, p, pivot, pitch);
      match self.skin.as_ref() {
        Some(skin) => {
          count += push_texels(
            batch,
            skin,
            (aabb.min, aabb.max),
            0.0,
            (region.base, region.size),
            to_world,
            light,
          );
          count += push_texels(
            batch,
            skin,
            (aabb.min, aabb.max),
            OUTER_GROW,
            (region.outer, region.size),
            to_world,
            light,
          );
        }
        None => {
          count +=
            draw_parts(batch, feet, yaw, 0.0, &parts[index..=index], None);
        }
      }
    }
    for (piece, material) in self.worn_armour(player) {
      let skin = self.armour_skin(piece, material);
      let boots = matches!(piece, ArmorPiece::Boots);
      for &(index, grow) in armour_boxes(piece) {
        let (aabb, _, pivot, pitch) = parts[index];
        let to_world = |p: Vec3| place(feet, yaw, 0.0, p, pivot, pitch);
        // Boots stand from the feet to BOOT_HEIGHT; their growth goes on the
        // sides, not below the feet (R177).
        let (min, max) = if boots {
          let top = aabb.min.y + BOOT_HEIGHT * player_scale(&player.body);
          (
            Vec3::new(aabb.min.x, aabb.min.y + grow, aabb.min.z),
            Vec3::new(aabb.max.x, top - grow, aabb.max.z),
          )
        } else {
          (aabb.min, aabb.max)
        };
        let region = PLAYER_SKIN_REGIONS[index];
        // Boots cover the lowest texel rows of the leg, so they take those
        // rows and no others (R177).
        let texels = if boots {
          boot_texels(region)
        } else {
          (region.base, region.size)
        };
        count += push_texels(
          batch,
          skin,
          (min, max),
          grow,
          texels,
          to_world,
          light,
        );
      }
    }
    count
  }

  /// The armour texture of `piece` in `material` (R172, R181).
  fn armour_skin(
    &self,
    piece: ArmorPiece,
    material: ArmorMaterial,
  ) -> &Skin {
    self
      .armour
      .iter()
      .find(|(key, _)| *key == (piece, material))
      .map(|(_, skin)| skin)
      .expect("every armour piece and material has a texture")
  }

  /// The worn armour of `player`, head to feet, as (piece, material).
  fn worn_armour(
    &self,
    player: &Player,
  ) -> Vec<(ArmorPiece, ArmorMaterial)> {
    [
      EquipmentSlot::Head,
      EquipmentSlot::Chest,
      EquipmentSlot::Legs,
      EquipmentSlot::Feet,
    ]
    .into_iter()
    .filter_map(|slot| {
      let stack = player.inventory.equipment(slot)?;
      match stack.def(self.content).kind {
        ItemKind::Armor(piece, material) => Some((piece, material)),
        _ => None,
      }
    })
    .collect()
  }

  /// Records the first-person hand and the selected item in view space.
  ///
  /// `side` is the hand drawn (R211). `swing` runs from 0 (rest) to 1
  /// (the swing's end). Returns the number of triangles recorded.
  ///
  /// # Panics
  ///
  /// When the held item is not registered in the catalog.
  pub fn draw_hand(
    &self,
    batch: &mut FlatBatch,
    cam: &Camera,
    side: MainHand,
    held: Option<&ItemStack>,
    swing: f64,
  ) -> u32 {
    let axes = hand_axes(cam, side);
    let angle = hand_angle(swing);
    let Some(stack) = held else {
      return match self.skin.as_ref() {
        Some(skin) => push_hand_skin(batch, cam, side, skin, angle),
        None => {
          let arm = view_box(ARM_MIN, ARM_MAX, ARM_PIVOT, angle);
          let field = arm_field(cam);
          let corners = arm.map(|c| arm_to_world(axes, cam.eye, field, c));
          draw_box(batch, &corners, HAND_RGB)
        }
      };
    };
    // A held item hides the arm, so only the item is drawn (R158).
    let hue = name_hue(stack.def(self.content).name);
    let is_block =
      matches!(stack.def(self.content).kind, ItemKind::Block(_));
    let field = hand_field(cam);
    let item = if is_block {
      held_block_corners(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0), swing)
    } else {
      // The sprite's plate, placed as a flat item's model is (R215).
      let half = Vec3::new(0.5, 0.5, FLAT_ITEM_DEPTH / 2.0);
      box_corners(Aabb::new(-half, half))
        .map(|c| held_point(&FIRST_PERSON_FLAT, swing, c))
    };
    let corners = item.map(|c| hand_to_world(axes, cam.eye, field, c));
    draw_box(batch, &corners, hue)
  }

  /// Adds the boxes of a held block to `batch`, each with the block's
  /// face tiles (R156, R183). `boxes` are in cell units of the block.
  /// `side` is the hand holding it (R211).
  pub fn push_held_boxes(
    &self,
    batch: &mut TexturedBatch,
    cam: &Camera,
    boxes: &[Aabb],
    tiles: [u32; 6],
    light: (f32, f32),
    (side, swing): (MainHand, f64),
  ) {
    let axes = hand_axes(cam, side);
    let field = hand_field(cam);
    for cell in boxes {
      let corners = held_block_corners(cell.min, cell.max, swing);
      let world = corners.map(|c| hand_to_world(axes, cam.eye, field, c));
      batch.push_cell_box(world, *cell, tiles, light, HELD_TINT);
    }
  }

  /// Adds a held item's extruded model to `batch` (R161). The item is held
  /// with the first-person display of a flat item (spec 13.2.5), which a
  /// handheld tool uses too, about `HELD_ANCHOR`, and drawn at the fixed
  /// hand field (spec 5917, R215). `side` is the hand holding it (R211).
  pub fn push_held_model(
    &self,
    batch: &mut TexturedBatch,
    cam: &Camera,
    side: MainHand,
    model: &ItemModel,
    light: (f32, f32),
    swing: f64,
  ) {
    let axes = hand_axes(cam, side);
    let field = hand_field(cam);
    for tri in model.triangles() {
      let corners = tri.corners.map(|p| {
        let hand = held_point(&FIRST_PERSON_FLAT, swing, p);
        hand_to_world(axes, cam.eye, field, hand)
      });
      batch.push_triangle(TexturedTriangle {
        corners,
        block_light: light.0,
        sky_light: light.1,
        tint: HELD_TINT,
        ..*tri
      });
    }
  }

  /// Records the wireframe of a hitbox in white (12.10.2, F3+B).
  pub fn draw_hitbox(&self, batch: &mut FlatBatch, aabb: Aabb) {
    draw_wire_box(batch, aabb, HITBOX_RGB);
  }
}

/// The camera of the inventory preview, which fills the preview batch.
///
/// The preview model stands at the origin of this camera's view.
pub(crate) fn preview_camera() -> Camera {
  Camera {
    eye: Vec3::new(0.0, PREVIEW_EYE_Y, PREVIEW_DISTANCE),
    yaw: 180.0,
    pitch: 0.0,
    roll: 0.0,
    fov_y_degrees: PREVIEW_FOV_DEG,
    near: 0.05,
    far: 64.0,
  }
}

/// Records the twelve edges of `aabb` in `colour` into `batch`.
///
/// Serves the hitbox and the block outline (12.10.2).
pub(crate) fn draw_wire_box(batch: &mut FlatBatch, aabb: Aabb, colour: Rgb) {
  let corners = box_corners(aabb);
  for (a, b) in EDGES {
    batch.push_line(corners[a], corners[b], colour);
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
    // APPROX: a brown robe, skin head, and dark legs (R21, R430).
    MobKind::Villager => (
      Rgb::from_hex(0x6B_4A_2E),
      Rgb::from_hex(0xC8_A2_7C),
      Rgb::from_hex(0x3E_2C_1E),
    ),
    // APPROX: a grey coat, a paler head, and dark legs (R21, R433).
    MobKind::Wolf => (
      Rgb::from_hex(0xB8_B8_B8),
      Rgb::from_hex(0xD8_D8_D8),
      Rgb::from_hex(0x8A_8A_8A),
    ),
    // APPROX: a ginger tabby coat, a lighter head, and brown legs (R21,
    // R433). The eleven cat variants of L3591 are a gap.
    MobKind::Cat => (
      Rgb::from_hex(0xD9_A0_5B),
      Rgb::from_hex(0xE8_B8_78),
      Rgb::from_hex(0x9A_6A_3A),
    ),
    // APPROX: a bay coat, a darker head, and dark legs (R21, R433).
    MobKind::Horse => (
      Rgb::from_hex(0x8B_5A_2B),
      Rgb::from_hex(0x6B_44_23),
      Rgb::from_hex(0x3E_2A_18),
    ),
  }
}

/// The boxes of the player: two legs, a body, two arms, and a head, in
/// the order of the `PART_` indices (R162).
///
/// `scale` shrinks the model when sneaking. The walk swing follows
/// `time` and `speed`; `head_pitch` is the look pitch in degrees, positive
/// when looking up (R175).
fn player_parts(
  scale: f64,
  time: f64,
  speed: f64,
  head_pitch: f32,
) -> Vec<Part> {
  let swing = swing_amount(speed) * (time * SWING_RATE).sin();
  // The layout is in texels of the skin, with the feet at 0 and the top
  // of the head at 32 (R173).
  let t = |v: f64| v * TEXEL * scale;
  let mut parts: Vec<Part> = Vec::new();
  for (x, phase) in [(-2.0, 1.0), (2.0, -1.0)] {
    let min = Vec3::new(t(x - 2.0), 0.0, t(-2.0));
    let max = Vec3::new(t(x + 2.0), t(12.0), t(2.0));
    let pivot = Vec3::new(t(x), t(12.0), 0.0);
    parts.push((Aabb::new(min, max), TROUSER_RGB, pivot, phase * swing));
  }
  let body = Aabb::new(
    Vec3::new(t(-4.0), t(12.0), t(-2.0)),
    Vec3::new(t(4.0), t(24.0), t(2.0)),
  );
  parts.push((body, SHIRT_RGB, Vec3::ZERO, 0.0));
  for (x, phase) in [(-6.0, -1.0), (6.0, 1.0)] {
    let min = Vec3::new(t(x - 2.0), t(12.0), t(-2.0));
    let max = Vec3::new(t(x + 2.0), t(24.0), t(2.0));
    let pivot = Vec3::new(t(x), t(24.0), 0.0);
    parts.push((Aabb::new(min, max), SHIRT_RGB, pivot, phase * swing));
  }
  let head_min = Vec3::new(t(-4.0), t(24.0), t(-4.0));
  let head_max = Vec3::new(t(4.0), t(32.0), t(4.0));
  let pitch = (-f64::from(head_pitch)).clamp(-45.0, 45.0).to_radians();
  let pivot = Vec3::new(0.0, t(24.0), 0.0);
  parts.push((Aabb::new(head_min, head_max), SKIN_RGB, pivot, pitch));
  parts
}

/// The texels of a leg region that boots cover: the lowest `BOOT_HEIGHT`
/// texel rows of the leg, in the same layout (R177).
fn boot_texels(leg: SkinRegion) -> ((u32, u32), [u32; 3]) {
  let [w, h, d] = leg.size;
  let rows = (BOOT_HEIGHT / TEXEL).round() as u32;
  ((leg.base.0, leg.base.1 + h - rows), [w, rows, d])
}

/// The boxes a worn armour piece covers, as (part index, growth in
/// blocks) (R164). Boots cover the lower part of the legs only, which the
/// callers clip to `BOOT_HEIGHT`.
fn armour_boxes(piece: ArmorPiece) -> &'static [(usize, f64)] {
  match piece {
    ArmorPiece::Helmet => &[(PART_HEAD, ARMOUR_GROW)],
    ArmorPiece::Chestplate => &[
      (PART_BODY, CHEST_GROW),
      (PART_RIGHT_ARM, ARM_GROW),
      (PART_LEFT_ARM, ARM_GROW),
    ],
    ArmorPiece::Leggings => {
      &[(PART_RIGHT_LEG, ARMOUR_GROW), (PART_LEFT_LEG, ARMOUR_GROW)]
    }
    ArmorPiece::Boots => {
      &[(PART_RIGHT_LEG, BOOT_GROW), (PART_LEFT_LEG, BOOT_GROW)]
    }
  }
}

/// The box of a view-space or model-space extent turned about `pivot`.
fn view_box(min: Vec3, max: Vec3, pivot: Vec3, pitch: f64) -> [Vec3; 8] {
  let mut corners = box_corners(Aabb::new(min, max));
  for c in corners.iter_mut() {
    *c = hand_turn(*c, pivot, pitch);
  }
  corners
}

/// The eight corners of the cell box `min` to `max` (in cell units) as a
/// held block in the hand frame, placed by `FIRST_PERSON_BLOCK` and the
/// swing (R156, R183, R215). The cell's middle is the model's middle.
fn held_block_corners(min: Vec3, max: Vec3, swing: f64) -> [Vec3; 8] {
  let centred = |p: Vec3| p - Vec3::new(0.5, 0.5, 0.5);
  let cell = Aabb::new(centred(min), centred(max));
  box_corners(cell).map(|c| held_point(&FIRST_PERSON_BLOCK, swing, c))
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

/// The axes the first-person hand is built with (R211).
///
/// These are the camera's axes, with the right axis negated for a left
/// hand. The negation mirrors the hand across the view's centre line, so
/// a left hand is drawn on the left of the screen. The camera still
/// projects the hand with its own axes.
fn hand_axes(cam: &Camera, side: MainHand) -> Axes {
  let (forward, right, up) = view_basis(cam);
  match side {
    MainHand::Right => (forward, right, up),
    MainHand::Left => (forward, -right, up),
  }
}

/// Rotates `v` about the X axis by `a` radians (the Y and Z plane).
fn rot_x(v: Vec3, a: f64) -> Vec3 {
  let (s, c) = a.sin_cos();
  Vec3::new(v.x, v.y * c - v.z * s, v.y * s + v.z * c)
}

/// Rotates `v` about the Y axis by `a` radians (the X and Z plane), for the
/// yaw of the first-person arm (R212).
fn rot_y(v: Vec3, a: f64) -> Vec3 {
  let (s, c) = a.sin_cos();
  Vec3::new(v.x * c + v.z * s, v.y, -v.x * s + v.z * c)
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
  // Model -X is the player's right (R178), so the model's x is negated.
  feet - right * r.x + Vec3::new(0.0, r.y, 0.0) + forward * r.z
}

/// Records every part of a model placed at `feet`.
fn draw_parts(
  batch: &mut FlatBatch,
  feet: Vec3,
  yaw: f64,
  roll: f64,
  parts: &[Part],
  overlay: Overlay,
) -> u32 {
  let mut count = 0;
  for &(aabb, colour, pivot, pitch) in parts {
    let corners =
      box_corners(aabb).map(|c| place(feet, yaw, roll, c, pivot, pitch));
    let tint = match overlay {
      Some((rgb, alpha)) => colour.lerp(rgb, alpha),
      None => colour,
    };
    count += draw_box(batch, &corners, tint);
  }
  count
}

/// Records a cube of side `side` centred on `centre`, turned by `yaw`
/// radians.
fn cube(
  batch: &mut FlatBatch,
  centre: Vec3,
  side: f64,
  colour: Rgb,
  yaw: f64,
) -> u32 {
  let half = 0.5 * side;
  let aabb =
    Aabb::new(Vec3::new(-half, -half, -half), Vec3::new(half, half, half));
  let part: Part = (aabb, colour, Vec3::ZERO, 0.0);
  draw_parts(batch, centre, yaw, 0.0, &[part], None)
}

/// The thin shaft of an arrow along its local forward axis.
fn arrow_box() -> Aabb {
  Aabb::new(
    Vec3::new(-ARROW_HALF_WIDTH, -ARROW_HALF_WIDTH, -ARROW_HALF_LENGTH),
    Vec3::new(ARROW_HALF_WIDTH, ARROW_HALF_WIDTH, ARROW_HALF_LENGTH),
  )
}

/// Records a jagged lightning bolt rising from `feet`.
fn draw_bolt(batch: &mut FlatBatch, feet: Vec3, seed: u64) -> u32 {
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
    count += draw_box(batch, &corners, BOLT_RGB);
    previous = next;
  }
  count
}

/// Records one box given its eight world corners, one colour per face.
///
/// Each face is shaded by its normal (L6016) and split into two
/// triangles. Returns the number of triangles recorded.
fn draw_box(batch: &mut FlatBatch, corners: &[Vec3; 8], colour: Rgb) -> u32 {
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
    let shaded = colour.scale(light(normal));
    for tri in [[a, b, c], [a, c, d]] {
      batch.push_triangle(tri, shaded);
      count += 1;
    }
  }
  count
}

/// Records the first-person arm from the skin: the right arm for a right
/// hand and the left arm for a left hand (R211). Each texel is one flat
/// quad, swung by `angle` about the shoulder (R180). The view's axes turn
/// the right arm inside out, so that arm is reflected across its own box:
/// its outer side then faces the right of the screen, as the player's
/// right arm does. The left hand's axes already mirror its arm, so the
/// left arm is not reflected (own choice, R211). Returns the number of
/// triangles recorded.
fn push_hand_skin(
  batch: &mut FlatBatch,
  cam: &Camera,
  side: MainHand,
  skin: &Skin,
  angle: f64,
) -> u32 {
  let axes = hand_axes(cam, side);
  let field = arm_field(cam);
  let mirror = ARM_MIN.x + ARM_MAX.x;
  let to_world = |p: Vec3| {
    let flipped = match side {
      MainHand::Right => Vec3::new(mirror - p.x, p.y, p.z),
      MainHand::Left => p,
    };
    let turned = hand_turn(flipped, ARM_PIVOT, angle);
    arm_to_world(axes, cam.eye, field, turned)
  };
  let arm = match side {
    MainHand::Right => PLAYER_SKIN_REGIONS[PART_RIGHT_ARM],
    MainHand::Left => PLAYER_SKIN_REGIONS[PART_LEFT_ARM],
  };
  let base = push_texels(
    batch,
    skin,
    (ARM_MIN, ARM_MAX),
    0.0,
    (arm.base, arm.size),
    to_world,
    light,
  );
  let outer = push_texels(
    batch,
    skin,
    (ARM_MIN, ARM_MAX),
    OUTER_GROW,
    (arm.outer, arm.size),
    to_world,
    light,
  );
  base + outer
}

/// The entity light of a unit normal, from two fixed directions
/// (L6016): ambient 0.4 plus 0.6 times the two clamped dot products,
/// capped at 1.
pub(crate) fn light(normal: Vec3) -> f32 {
  let a = LIGHT_A.normalized().dot(normal).max(0.0);
  let b = LIGHT_B.normalized().dot(normal).max(0.0);
  (AMBIENT + DIRECTIONAL * (a + b)).min(1.0) as f32
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::framebuffer::Framebuffer;
  use crate::skin::SKIN_SIDE;
  use crate::texture_pack_image::encode_png;
  use crate::textured_items::{block_boxes, block_face_tiles};
  use haiku_content::{BlockKind, WoodType};
  use haiku_player::GameMode;

  /// The plane of the arm's face at local x `x`, as a point on it and its
  /// normal, taken through the arm's turn and the view of `side` (R211).
  fn face_plane(cam: &Camera, side: MainHand, x: f64) -> (Vec3, Vec3) {
    let axes = hand_axes(cam, side);
    let field = arm_field(cam);
    let at = |y: f64, z: f64| {
      let p = Vec3::new(x, y, z);
      let turned = hand_turn(p, ARM_PIVOT, hand_angle(0.0));
      arm_to_world(axes, cam.eye, field, turned)
    };
    let origin = at(ARM_MIN.y, ARM_MIN.z);
    let normal = (at(ARM_MAX.y, ARM_MIN.z) - origin)
      .cross(at(ARM_MIN.y, ARM_MAX.z) - origin);
    (origin, normal)
  }

  /// The colours of the triangles whose corners all lie on `plane`.
  fn colours_on(batch: &FlatBatch, plane: (Vec3, Vec3)) -> Vec<Rgb> {
    let (origin, normal) = plane;
    let tolerance = 1e-6 * normal.length();
    batch
      .triangles()
      .iter()
      .filter(|t| {
        t.corners
          .iter()
          .all(|c| ((*c - origin).dot(normal)).abs() < tolerance)
      })
      .map(|t| t.colour)
      .collect()
  }

  #[test]
  fn zero_yaw_faces_plus_z_and_right_is_minus_x() {
    let fwd = Vec3::new(0.0, 0.0, 1.0);
    let p = place(Vec3::ZERO, 0.0, 0.0, fwd, Vec3::ZERO, 0.0);
    assert!((p.z - 1.0).abs() < 1e-9);
    // Model -X is the player's right, which is world -X at yaw 0 (R178).
    let right = Vec3::new(-1.0, 0.0, 0.0);
    let r = place(Vec3::ZERO, 0.0, 0.0, right, Vec3::ZERO, 0.0);
    assert!((r.x + 1.0).abs() < 1e-9);
  }

  #[test]
  fn the_right_limbs_stand_on_the_players_right() {
    // A skin whose right arm is red and whose left arm is blue: at yaw 0 the
    // red arm must be on world -X (the player's right) and the blue on +X.
    let content = Content::get();
    let player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let mut texels = vec![0_u32; (SKIN_SIDE * SKIN_SIDE) as usize];
    let mut paint = |origin: (u32, u32), size: [u32; 3], colour: u32| {
      let [w, h, d] = size;
      for y in origin.1..origin.1 + d + h {
        for x in origin.0..origin.0 + 2 * d + 2 * w {
          texels[(y * SKIN_SIDE + x) as usize] = 0xFF_00_00_00 | colour;
        }
      }
    };
    let arm = PLAYER_SKIN_REGIONS[PART_RIGHT_ARM];
    paint(arm.base, arm.size, 0xFF_00_00);
    let other = PLAYER_SKIN_REGIONS[PART_LEFT_ARM];
    paint(other.base, other.size, 0x00_00_FF);
    let mut model = EntityModel::new(content);
    model.set_skin(Some(Skin::from_texels(texels)));
    let mut batch = FlatBatch::new();
    model.draw_player(&mut batch, &player, 0.0, 0.0);
    let mean_x = |red: bool| {
      let picked: Vec<f64> = batch
        .triangles()
        .iter()
        .filter(|t| {
          if red {
            t.colour.r > 0 && t.colour.b == 0
          } else {
            t.colour.b > 0 && t.colour.r == 0
          }
        })
        .flat_map(|t| t.corners.iter().map(|p| p.x))
        .collect();
      picked.iter().sum::<f64>() / picked.len() as f64
    };
    assert!(
      mean_x(true) < 0.0,
      "the right arm is on the left: x {}",
      mean_x(true)
    );
    assert!(
      mean_x(false) > 0.0,
      "the left arm is on the right: x {}",
      mean_x(false)
    );
  }

  /// A skin of one opaque colour.
  fn solid_skin(rgb: [u8; 3]) -> Skin {
    let side = crate::skin::SKIN_SIDE;
    let data: Vec<u8> = (0..side * side)
      .flat_map(|_| [rgb[0], rgb[1], rgb[2], 0xFF])
      .collect();
    let png = encode_png(side, side, png::ColorType::Rgba, &data);
    Skin::from_png(&png).expect("a solid skin")
  }

  /// The preview of `player` at rest, into a 160 by 160 frame, with the
  /// skin `skin` drawn over the flat boxes.
  fn preview_frame(skin: Option<Skin>, player: &Player) -> Framebuffer {
    let mut model = EntityModel::new(Content::get());
    model.set_skin(skin);
    let mut batch = FlatBatch::new();
    model.draw_preview(&mut batch, player, 0.0, 0.0);
    let mut frame = Framebuffer::new(160, 160);
    frame.clear(Rgb::from_hex(0));
    batch.fill(&mut frame, &preview_camera());
    frame
  }

  #[test]
  fn a_skin_paints_the_preview_in_its_own_colours() {
    let player = Player::new(Vec3::ZERO, GameMode::Survival, Content::get());
    let green = preview_frame(Some(solid_skin([0x10, 0xC0, 0x30])), &player);
    let painted: Vec<u32> =
      green.color.iter().copied().filter(|&c| c != 0).collect();
    assert!(painted.len() > 500, "only {} pixels painted", painted.len());
    // Shading scales the channels alike, so green stays the largest.
    for c in painted {
      let (r, g, b) = ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF);
      assert!(g >= r && g >= b, "pixel {c:06x} is not the skin's green");
    }
    let plain = preview_frame(None, &player);
    assert!(green.color != plain.color, "the skin changed nothing");
  }

  #[test]
  fn worn_iron_armour_covers_the_body_in_grey() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let bare = preview_frame(None, &player);
    // Armour slots 36 to 39 hold the head, chest, legs, and feet (R161).
    let chest = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    *player.inventory.slot_mut(37) = Some(ItemStack::of(chest, 1, content));
    let armoured = preview_frame(None, &player);
    let changed = bare
      .color
      .iter()
      .zip(&armoured.color)
      .filter(|(a, b)| a != b)
      .count();
    assert!(changed > 200, "the chestplate changed {changed} pixels");
    let grey = armoured
      .color
      .iter()
      .filter(|&&c| {
        let (r, g, b) = ((c >> 16) & 0xFF, (c >> 8) & 0xFF, c & 0xFF);
        c != 0 && r == g && g == b
      })
      .count();
    assert!(grey > 200, "only {grey} grey pixels of iron");
  }

  #[test]
  fn a_chestplate_covers_part_of_the_skin_not_all_of_it() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let red = || {
      Skin::from_texels(vec![
        0xFF_E0_00_00;
        (SKIN_SIDE * SKIN_SIDE) as usize
      ])
    };
    // Pure red: the light on the skin adds no green or blue to it.
    let red_pixels = |frame: &Framebuffer| {
      frame
        .color
        .iter()
        .filter(|&&c| c != 0 && c >> 16 & 0xFF > 0 && c & 0xFF_FF == 0)
        .count()
    };
    let bare = red_pixels(&preview_frame(Some(red()), &player));
    let chest = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    *player.inventory.slot_mut(37) = Some(ItemStack::of(chest, 1, content));
    let armoured = red_pixels(&preview_frame(Some(red()), &player));
    assert!(armoured > 0, "the chestplate hides all of the skin");
    assert!(armoured < bare, "the chestplate hides none of the skin");
  }

  #[test]
  fn a_third_person_player_wears_its_skin() {
    let player = Player::new(Vec3::ZERO, GameMode::Survival, Content::get());
    let mut model = EntityModel::new(Content::get());
    model.set_skin(Some(solid_skin([0xE0, 0x00, 0x00])));
    let mut batch = FlatBatch::new();
    let drawn = model.draw_player(&mut batch, &player, 0.0, 0.0);
    assert!(drawn > 0, "the third-person model drew nothing");
    // Every texel is red, so no triangle has green or blue light in it.
    for tri in batch.triangles() {
      assert_eq!(tri.colour.g, 0, "a triangle is not the skin's red");
      assert_eq!(tri.colour.b, 0, "a triangle is not the skin's red");
    }
  }

  #[test]
  fn the_first_person_arm_shows_its_outer_side_on_the_right() {
    // The skin is green, except the outer side of the right arm, which is
    // red. The outer layer is transparent.
    let side = SKIN_SIDE as usize;
    let mut texels = vec![0_u32; side * side];
    for y in 16..32 {
      for x in 40..56 {
        texels[y * side + x] = 0xFF_00_E0_00;
      }
    }
    for y in 20..32 {
      for x in 40..44 {
        texels[y * side + x] = 0xFF_E0_00_00;
      }
    }
    let mut model = EntityModel::new(Content::get());
    model.set_skin(Some(Skin::from_texels(texels)));
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 100.0,
    };
    let mut batch = FlatBatch::new();
    model.draw_hand(&mut batch, &cam, MainHand::Right, None, 0.0);
    // The outer side of the arm is the box face at its outer x, and the
    // inner side the face at its inner x, both taken through the arm's turn
    // and the view (R211).
    let (outer_plane, inner_plane) = (
      face_plane(&cam, MainHand::Right, ARM_MAX.x),
      face_plane(&cam, MainHand::Right, ARM_MIN.x),
    );
    let outer = colours_on(&batch, outer_plane);
    let inner = colours_on(&batch, inner_plane);
    assert!(!outer.is_empty(), "the outer side of the arm is not drawn");
    assert!(!inner.is_empty(), "the inner side of the arm is not drawn");
    assert!(
      outer.iter().all(|c| c.r > c.g && c.r > c.b),
      "the outer side is not the skin's red"
    );
    assert!(
      inner.iter().all(|c| c.g > c.r && c.g > c.b),
      "the inner side is not the skin's green"
    );
  }

  /// Own choice (R211): a left hand shows the left arm's outer side on
  /// the left of the screen.
  #[test]
  fn the_left_hand_shows_its_outer_side_on_the_left() {
    // The skin is green, except the outer side of the left arm, which is
    // red. The outer layer is transparent.
    let side = SKIN_SIDE as usize;
    let mut texels = vec![0_u32; side * side];
    for y in 48..64 {
      for x in 32..48 {
        texels[y * side + x] = 0xFF_00_E0_00;
      }
    }
    for y in 52..64 {
      for x in 40..44 {
        texels[y * side + x] = 0xFF_E0_00_00;
      }
    }
    let mut model = EntityModel::new(Content::get());
    model.set_skin(Some(Skin::from_texels(texels)));
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 100.0,
    };
    let mut batch = FlatBatch::new();
    model.draw_hand(&mut batch, &cam, MainHand::Left, None, 0.0);
    // The outer side of the arm is the box face at its outer x, and the
    // inner side the face at its inner x, both taken through the arm's turn
    // and the view (R211).
    let (outer_plane, inner_plane) = (
      face_plane(&cam, MainHand::Left, ARM_MAX.x),
      face_plane(&cam, MainHand::Left, ARM_MIN.x),
    );
    let outer = colours_on(&batch, outer_plane);
    let inner = colours_on(&batch, inner_plane);
    assert!(!outer.is_empty(), "the outer side of the arm is not drawn");
    assert!(!inner.is_empty(), "the inner side of the arm is not drawn");
    assert!(
      outer.iter().all(|c| c.r > c.g && c.r > c.b),
      "the outer side is not the skin's red"
    );
    assert!(
      inner.iter().all(|c| c.g > c.r && c.g > c.b),
      "the inner side is not the skin's green"
    );
  }

  /// Own choice (R211): the left hand's basis is the right hand's with
  /// the right axis negated, which mirrors the hand on the screen.
  #[test]
  fn the_left_hand_basis_is_the_right_hand_basis_with_right_negated() {
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 30.0,
      pitch: 20.0,
      roll: 5.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 100.0,
    };
    let (forward, right, up) = view_basis(&cam);
    assert_eq!(hand_axes(&cam, MainHand::Right), (forward, right, up));
    assert_eq!(hand_axes(&cam, MainHand::Left), (forward, -right, up));
  }

  #[test]
  fn worn_armour_shows_on_the_third_person_model() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let mut model = EntityModel::new(content);
    model.set_skin(Some(solid_skin([0xE0, 0x10, 0x10])));
    let mut bare = FlatBatch::new();
    model.draw_player(&mut bare, &player, 0.0, 0.0);
    let chest = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    *player.inventory.slot_mut(37) = Some(ItemStack::of(chest, 1, content));
    let mut worn = FlatBatch::new();
    model.draw_player(&mut worn, &player, 0.0, 0.0);
    let grey = worn
      .triangles()
      .iter()
      .filter(|t| t.colour.r == t.colour.g && t.colour.g == t.colour.b)
      .count();
    assert!(grey > 0, "no grey iron triangles on the third-person model");
    assert!(worn.triangles().len() > bare.triangles().len());
  }

  #[test]
  fn a_head_that_looks_down_nods_forward() {
    // A downward look is a positive pitch; the head turns forward, toward
    // +z, for a positive pitch (R175).
    let down = player_parts(1.0, 0.0, 0.0, -40.0);
    let (_, _, pivot, pitch) = down[PART_HEAD];
    assert!(pitch > 0.0, "a look down gave a pitch of {pitch}");
    let crown = Vec3::new(0.0, TEXEL * 32.0, 0.0);
    let moved = rot_x(crown - pivot, pitch) + pivot;
    assert!(
      moved.z > crown.z,
      "the top of the head does not move forward"
    );
  }

  #[test]
  fn the_model_is_as_tall_as_the_player() {
    let parts = player_parts(1.0, 0.0, 0.0, 0.0);
    let feet = parts
      .iter()
      .map(|p| p.0.min.y)
      .fold(f64::INFINITY, f64::min);
    let top = parts
      .iter()
      .map(|p| p.0.max.y)
      .fold(f64::NEG_INFINITY, f64::max);
    assert!(feet.abs() < 1e-12, "the feet are at {feet}");
    assert!((top - PLAYER_HEIGHT).abs() < 1e-9, "the top is at {top}");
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
  fn box_records_twelve_triangles_shaded_per_face() {
    let mut batch = FlatBatch::new();
    let aabb = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0));
    let corners = box_corners(aabb);
    let white = Rgb::from_hex(0xFF_FF_FF);
    let drawn = draw_box(&mut batch, &corners, white);
    assert_eq!(drawn, 12);
    assert_eq!(batch.triangles().len(), 12);
    // Only the face pointing down is lit by the ambient share alone, so
    // exactly two triangles carry the ambient colour.
    let down = white.scale(light(Vec3::new(0.0, -1.0, 0.0)));
    let ambient = batch
      .triangles()
      .iter()
      .filter(|t| t.colour == down)
      .count();
    assert_eq!(ambient, 2);
  }

  #[test]
  fn wire_box_records_twelve_lines_in_the_colour() {
    let mut batch = FlatBatch::new();
    let aabb = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 3.0));
    let colour = Rgb::from_hex(0x20_80_FF);
    draw_wire_box(&mut batch, aabb, colour);
    assert_eq!(batch.lines().len(), 12);
    assert!(batch.lines().iter().all(|l| l.colour == colour));
    assert!(batch.triangles().is_empty());
  }

  #[test]
  fn cube_records_into_the_batch_it_is_given() {
    let mut batch = FlatBatch::new();
    let drawn = cube(&mut batch, Vec3::ZERO, 0.5, ORB_RGB, 0.0);
    assert_eq!(drawn, 12);
    assert_eq!(batch.triangles().len(), 12);
  }

  #[test]
  fn lerp_angle_takes_the_short_way() {
    let a = lerp_angle(170.0, -170.0, 0.5);
    assert!((a.to_degrees() - 180.0).abs() < 1e-6);
  }

  #[test]
  fn a_held_stairs_block_has_six_textured_faces_per_box() {
    let content = Content::get();
    let kind = BlockKind::WoodStairs(WoodType::Oak);
    let stairs = content.blocks.id(kind);
    let boxes = block_boxes(content, stairs);
    let tiles = block_face_tiles(stairs);
    let models = EntityModel::new(content);
    let mut batch = TexturedBatch::new();
    let cam = preview_camera();
    models.push_held_boxes(
      &mut batch,
      &cam,
      boxes,
      tiles,
      (15.0, 15.0),
      (MainHand::Right, 0.0),
    );
    assert_eq!(batch.triangles().len(), 12 * boxes.len());
    for (i, face) in batch.triangles().chunks(2).enumerate() {
      let tile = tiles[i % 6];
      assert!(face.iter().all(|t| t.tile == tile), "face {i} has tile");
    }
  }

  /// A camera at the origin facing +Z with a vertical field of `fov`.
  fn hand_camera(fov: f32) -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: fov,
      near: 0.05,
      far: 100.0,
    }
  }

  /// Where the held flat item's model point `p` lands on the screen of
  /// `cam`, as x and y over depth times the half tangent of the vertical
  /// field (so x is the normalised x times the aspect).
  fn held_on_screen(
    cam: &Camera,
    side: MainHand,
    swing: f64,
    p: Vec3,
  ) -> (f64, f64) {
    let axes = hand_axes(cam, side);
    let hand = held_point(&FIRST_PERSON_FLAT, swing, p);
    let world = hand_to_world(axes, cam.eye, hand_field(cam), hand);
    let (forward, right, up) = view_basis(cam);
    let v = world - cam.eye;
    let t = (f64::from(cam.fov_y_degrees).to_radians() / 2.0).tan();
    let depth = v.dot(forward);
    (v.dot(right) / (depth * t), v.dot(up) / (depth * t))
  }

  #[test]
  fn r215_the_held_item_keeps_its_place_on_screen_whatever_the_field() {
    // The hand is drawn at a fixed 70 degree field (spec 5917).
    let p = Vec3::new(0.3, -0.2, 0.02);
    let at_70 = held_on_screen(&hand_camera(70.0), MainHand::Right, 0.0, p);
    let wide = held_on_screen(&hand_camera(105.6), MainHand::Right, 0.0, p);
    assert!((at_70.0 - wide.0).abs() < 1e-9, "{at_70:?} {wide:?}");
    assert!((at_70.1 - wide.1).abs() < 1e-9, "{at_70:?} {wide:?}");
  }

  #[test]
  fn r215_a_held_tool_at_rest_sits_low_on_the_right() {
    let cam = hand_camera(70.0);
    let (x, y) = held_on_screen(&cam, MainHand::Right, 0.0, Vec3::ZERO);
    assert!(x > 0.5, "the item sits right of the middle, x {x}");
    assert!(y < -0.4, "the item sits below the middle, y {y}");
  }

  #[test]
  fn r215_the_swing_peak_brings_the_held_item_toward_the_middle() {
    let cam = hand_camera(70.0);
    let rest = held_on_screen(&cam, MainHand::Right, 0.0, Vec3::ZERO);
    let peak = held_on_screen(&cam, MainHand::Right, 1.0, Vec3::ZERO);
    assert!(peak.0 < rest.0 / 2.0, "rest {rest:?} peak {peak:?}");
    assert!(peak.1 > rest.1, "rest {rest:?} peak {peak:?}");
  }

  #[test]
  fn r215_the_left_hand_holds_its_item_on_the_left() {
    let cam = hand_camera(70.0);
    let right = held_on_screen(&cam, MainHand::Right, 0.0, Vec3::ZERO);
    let left = held_on_screen(&cam, MainHand::Left, 0.0, Vec3::ZERO);
    assert!((left.0 + right.0).abs() < 1e-9, "{left:?} {right:?}");
    assert!((left.1 - right.1).abs() < 1e-9, "{left:?} {right:?}");
  }

  /// Where the middle of the arm's wrist lands on the screen of `cam` at
  /// rest, as `held_on_screen` measures it.
  fn wrist_on_screen(cam: &Camera) -> (f64, f64) {
    let axes = hand_axes(cam, MainHand::Right);
    let wrist = Vec3::new(
      (ARM_MIN.x + ARM_MAX.x) / 2.0,
      ARM_MIN.y,
      (ARM_MIN.z + ARM_MAX.z) / 2.0,
    );
    let turned = hand_turn(wrist, ARM_PIVOT, hand_angle(0.0));
    let world = arm_to_world(axes, cam.eye, arm_field(cam), turned);
    let (forward, right, up) = view_basis(cam);
    let v = world - cam.eye;
    let t = (f64::from(cam.fov_y_degrees).to_radians() / 2.0).tan();
    let depth = v.dot(forward);
    (v.dot(right) / (depth * t), v.dot(up) / (depth * t))
  }

  #[test]
  fn r216_the_arm_keeps_its_place_on_screen_whatever_the_field() {
    let at_70 = wrist_on_screen(&hand_camera(70.0));
    let wide = wrist_on_screen(&hand_camera(105.6));
    assert!((at_70.0 - wide.0).abs() < 1e-9, "{at_70:?} {wide:?}");
    assert!((at_70.1 - wide.1).abs() < 1e-9, "{at_70:?} {wide:?}");
  }

  #[test]
  fn r216_the_wrist_sits_beside_the_hotbar_not_in_the_corner() {
    // On a 16 by 9 screen the normalised x is the measure over the aspect.
    let (x, y) = wrist_on_screen(&hand_camera(105.6));
    let ndc_x = x / (16.0 / 9.0);
    assert!(ndc_x > 0.1 && ndc_x < 0.4, "wrist x {ndc_x}");
    assert!(y < -0.2, "the wrist sits low, y {y}");
  }
}
