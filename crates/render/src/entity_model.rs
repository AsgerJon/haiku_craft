//! EntityModel: code-built box models for mobs, items, the player, and
//! the first-person hand, with a depth-tested triangle fill (Spec 13.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cell::RefCell;

use haiku_content::{
  ArmorMaterial, ArmorPiece, BannerArms, Coat, Content, DyeColor, ItemKind,
  MobKind, StatusEffect, ThrownKind,
};
use haiku_core::{mix64, Aabb, Rgb, Vec3};
use haiku_items::{EquipmentSlot, Hand, ItemStack};
use haiku_mobs::{Entity, EntityKind, Mob};
use haiku_player::{MainHand, Player, Pose};
use haiku_world::World;

use crate::archer_pose::{ArcherPose, Stance};
use crate::armour_looks::ArmourLooks;
use crate::armour_texture::armour_skin;
use crate::camera::Camera;
use crate::display_pose::{
  DisplayPose, FIRST_PERSON_BLOCK, FIRST_PERSON_FLAT,
};
use crate::arms_key::ArmsKey;
use crate::arms_looks::ArmsLooks;
use crate::arms_page::ArmsPage;
use crate::banner_model::{push_banner, STILL};
use crate::dye_look::pale;
use crate::fight_pictures::{fits, plain_picture, FIGHT};
use crate::flat_batch::FlatBatch;
use crate::gui_painter::name_hue;
use crate::hand_frame::HandFrame;
use crate::item_model::ItemModel;
use crate::mob_held::push_mob_held;
use crate::creature_model::{
  creature_boxes, holds_wool, model_scale, pose, sheet_units, wool_boxes,
};
use crate::baby_model::{baby_wool_boxes, BABY_WOOL_SHEET};
use crate::creature_model::ModelBox;
use crate::mob_look::MobLook;
use crate::pack_image::PackImage;
use crate::potion_look::tint_texel;
use crate::texture_atlas::dye;
use crate::renderer::{view_basis, Axes};
use crate::scene::seen_look;
use crate::shield_model::{
  arm_pitch, arm_point, held_light, held_pose, holds_shield, plain_shield,
  push_shield, SHIELD_SHEET,
};
use crate::skin::{Skin, SKIN_SIDE};
use crate::skin_faces::{push_faces, push_tinted_faces};
use crate::skin_key::SkinKey;
use crate::skin_region::{SkinRegion, PLAYER_SKIN_REGIONS};
use crate::stranded_sign::{shows_sign, sign_parts};
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::TexturedBatch;
use crate::textured_triangle::TexturedTriangle;
use crate::wing_model::{
  fitted, lie_down, lie_in_bed, lying_turn, plain_wings, wing_box,
  wing_point, LYING_MIDDLE, WING_NET, WING_SHEET, WING_SIZE,
};
use crate::worn_piece::WornPiece;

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

/// How much larger a creeper is drawn when its fuse has run out, as a
/// share of its size (four-creatures spec 7.2: "swells while it runs";
/// R530). APPROX: the spec gives no size, so a quarter is ours. The size
/// grows in step with `Mob::swell_factor`, from 1 to 1.25 times.
const SWELL_GROWTH: f64 = 0.25;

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

/// The width in texels of a mob picture at the vanilla density, 64 (APPROX,
/// R437).
const VANILLA_WIDTH: f64 = 64.0;

/// The texels per block of a picture `VANILLA_WIDTH` texels wide, 16
/// (APPROX, R437).
const VANILLA_DENSITY: f64 = 16.0;

/// The height of an upright two-legged mob in model units: legs of 12,
/// a body of 12, and a head of 8 (own model, R511). One unit is one
/// texel of a picture `sheet_units` wide.
const BIPED_UNITS: f64 = 32.0;

/// The height of the legs and of the body of a two-legged mob, in model
/// units (own model, R511).
const BIPED_LIMB_LENGTH: f64 = 12.0;

/// The width and the depth of the body of an upright mob, in model units
/// (own model, R511).
const UPRIGHT_BODY: (f64, f64) = (8.0, 4.0);

/// The side of the head of an upright mob, in model units (own model,
/// R511).
const UPRIGHT_HEAD: f64 = 8.0;

/// How far each leg of an upright mob stands from the middle, in model
/// units (own model, R511).
const UPRIGHT_LEG_GAP: f64 = 2.0;

/// The thickness of a zombie's arms and legs, in model units (own model,
/// R511; it is the limb width of the zombie's picture).
const ZOMBIE_LIMB: u32 = 4;

/// The thickness of a skeleton's arms and legs, in model units (own
/// model, R511; it is the limb width of the skeleton's picture).
const SKELETON_LIMB: u32 = 2;

/// The pitch of a zombie's arms in radians: a quarter turn, so that they
/// point straight ahead (own art, APPROX, R511).
const ARMS_AHEAD: f64 = -std::f64::consts::FRAC_PI_2;

/// The height of a creeper in model units: legs of 6, a body of 12, and
/// a head of 8 (own model, R511).
const CREEPER_UNITS: f64 = 26.0;

/// The height of a creeper's legs, in model units (own model, R511).
const CREEPER_LEG: u32 = 6;

/// The thickness of a creeper's legs, in model units (own model, R511).
const CREEPER_LEG_SIDE: u32 = 4;

/// The place of the head of an upright mob in its picture: the origin of
/// its net and its size as width, height, depth, in layout texels (R511).
/// The layout was read off the pictures of the pack in `textures/`: the
/// head's net at (0, 0), the legs' at (0, 16), the body's at (16, 16), and
/// the arms' at (40, 16), in sheets of `sheet_units` texels.
const HEAD_REGION: Region = ((0, 0), [8, 8, 8]);

/// The place of the body of an upright mob in its picture (R511).
const BODY_REGION: Region = ((16, 16), [8, 12, 4]);

/// The origin of the net of a leg of an upright mob in its picture
/// (R511).
const LEG_ORIGIN: (u32, u32) = (0, 16);

/// The origin of the net of an arm of an upright mob in its picture
/// (R511).
const ARM_ORIGIN: (u32, u32) = (40, 16);

/// The height of a vex in model units: a tail of 5, a body of 4, and a
/// head of 5 (own model, R540; the picture's boxes at half the texels of
/// its 64 wide sheet, see `VEX_TAIL_REGION`).
const VEX_UNITS: f64 = 14.0;

/// The side of the vex's head in model units (own model, R540).
const VEX_HEAD: f64 = 5.0;

/// The width, height, and depth of the vex's body in model units (own
/// model, R540).
const VEX_BODY: (f64, f64, f64) = (3.0, 4.0, 2.0);

/// The width, height, and depth of the vex's tail in model units (own
/// model, R540).
const VEX_TAIL: (f64, f64, f64) = (3.0, 5.0, 2.0);

/// The place of the vex's head in the pack's picture of the vex (the
/// `illager/vex.png`, 64 by 64): the net of a box 10 by 10 by 10 texels
/// at the corner (R540; read off the picture: the head's top and bottom
/// are 10 wide and 10 tall, the strip of its four sides is 40 wide and 10
/// tall).
const VEX_HEAD_REGION: Region = ((0, 0), [10, 10, 10]);

/// The place of the vex's body in its picture: a net at (0, 20), the
/// top 6 wide and 4 tall, the sides a strip 20 wide and 8 tall with a
/// ragged lower edge (R540).
const VEX_BODY_REGION: Region = ((0, 20), [6, 8, 4]);

/// The place of the vex's tail in its picture: a net at (0, 32) whose top
/// is empty and whose sides are a strip 20 wide and 10 tall in see-through
/// texels (R540). Its texels are mostly holes, so the tail is faint.
const VEX_TAIL_REGION: Region = ((0, 32), [6, 10, 4]);

/// The indices of the player's boxes in `player_parts`, in the order it
/// builds them (R162, R164).
pub(crate) const PART_RIGHT_LEG: usize = 0;
pub(crate) const PART_LEFT_LEG: usize = 1;
pub(crate) const PART_BODY: usize = 2;
pub(crate) const PART_RIGHT_ARM: usize = 3;
pub(crate) const PART_LEFT_ARM: usize = 4;
pub(crate) const PART_HEAD: usize = 5;

/// The part index of each of the six boxes of the player, in the order
/// of the `PART_` indices, as a part of the player model (R537).
const PLAYER_LAYOUT: [usize; 6] = [0, 1, 2, 3, 4, 5];

/// The part index in `biped_parts` of the box of each of the `PART_`
/// indices: the legs and the body come first, then the head, then the two
/// arms (R511, R537).
const BIPED_LAYOUT: [usize; 6] = [0, 1, 2, 4, 5, 3];

/// The index of the right arm among the boxes of `biped_parts` (R511).
pub(crate) const BIPED_RIGHT_ARM: usize = 4;

/// The index of the left arm among the boxes of `biped_parts` (R511).
pub(crate) const BIPED_LEFT_ARM: usize = 5;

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

/// The Super Ender Pearl in the air without a picture: the middle of its
/// lime (`LIMES` of texture_pack.rs; APPROX, R725).
const SUPER_PEARL_RGB: Rgb = Rgb::from_hex(0x84_D6_16);

/// The experience orb colour (own palette, R21).
const ORB_RGB: Rgb = Rgb::from_hex(0x7F_FF_2F);

/// The love heart colour, a pink (APPROX: the spec names the heart
/// particle at L6199 but no colour; own palette, R448).
const HEART_RGB: Rgb = Rgb::from_hex(0xFF_5A_8C);

/// The colour of the puffs of an angry villager, a dark red (APPROX: the
/// villager document names angry particles and no colour; own palette,
/// R575).
const ANGRY_RGB: Rgb = Rgb::from_hex(0x8C_1C_14);

/// The colour of the puffs of a mooshroom that refused a flower. APPROX:
/// the stew document names smoke (6.2, V) and gives no look, and there is
/// no particle system, so they rise as the hearts do (own art, R596).
const SMOKE_RGB: Rgb = Rgb::from_hex(0x5A_5A_5A);

/// The body and the leg colour of a brown mooshroom that no pack has a
/// picture of (own palette, R21, R596).
const BROWN_MOOSHROOM: (Rgb, Rgb) =
  (Rgb::from_hex(0x8A_6A_50), Rgb::from_hex(0x5C_46_34));

/// The side of a love heart in blocks (APPROX, own art, R448).
const HEART_CUBE: f64 = 0.2;

/// The ticks between two love hearts of a mob in Love mode, 10 (APPROX:
/// the spec names the heart particle at L6199 but gives no rate, R448).
const HEART_INTERVAL: u32 = 10;

/// The ticks a love heart rises before it is gone, 20 (APPROX, R448).
const HEART_LIFE: u32 = 20;

/// How far a love heart rises over its life, in blocks (APPROX, R448).
const HEART_RISE: f64 = 0.6;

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
pub(crate) const ARROW_HALF_LENGTH: f64 = 0.45;

/// The arrow half thickness in blocks (own art, R21).
const ARROW_HALF_WIDTH: f64 = 0.03;

/// How far the middle of a stuck arrow's shaft lies back from the point
/// it hit, in blocks (own art, R510): two thirds of the half length, so
/// that the tip is 0.1 blocks inside the block.
const ARROW_STUCK_BACK: f64 = 0.35;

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

/// A banner in the hand, in the frame of the hand and in units of its model:
/// upright at the edge of the view, its front toward the player (APPROX,
/// R652).
const HELD_BANNER: DisplayPose = DisplayPose {
  rotation: [-8.0, -30.0, -8.0],
  translation: Vec3::new(0.64, -0.50, -0.95),
  scale: 0.0165,
};

/// How far up its pole the hand holds a banner, in units of its model
/// (APPROX, R652).
const BANNER_GRIP: f64 = 14.0;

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

/// The place of one box in a picture: the origin of its net, and its
/// size as width, height, depth, in texels (R511).
type Region = ((u32, u32), [u32; 3]);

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
  armour: Vec<((ArmorPiece, ArmorMaterial), PackImage)>,
  /// The picture each mob kind is drawn with, for the kinds that have one
  /// (R437). A kind without an entry keeps its colours.
  mob_skins: Vec<(MobKind, PackImage)>,
  /// The wool of a sheep in each colour, or nothing without a picture
  /// (R557).
  wool: Vec<(DyeColor, PackImage)>,
  /// The picture of the wings on the player's back (R558).
  wings: PackImage,
  /// The picture of the shield in his hand (R650).
  shield: PackImage,
  /// The side of his main hand, which his shield in the other hand is
  /// opposite of (R211; R650).
  main_hand: MainHand,
  /// The pictures of armour and wings that are dyed or trimmed. There
  /// is always one of each leather piece and of the wings (R565, R566).
  armour_looks: ArmourLooks,
  /// A count that rises whenever a picture changes, so that the GPU
  /// knows when to rebuild its skin sheet (lag stage 16).
  skin_revision: u64,
  /// The picture of each look of a mob kind that has one of its own: the
  /// babies and the cold and warm coats (R571). Only a picture that holds
  /// the layout of its look is kept.
  looks: Vec<(MobLook, PackImage)>,
  /// The wool of a lamb in each colour, or nothing without a picture
  /// (R571).
  baby_wool: Vec<(DyeColor, PackImage)>,
  /// The composed pictures of banners and of shields with arms, which are
  /// made when they are first seen (`arms_model.rs`, R652).
  pub(crate) arms: RefCell<ArmsPage>,
  /// The pictures of the story of the dragon: one of each key of `FIGHT`,
  /// that of a pack or the plain one (R641).
  fight: Vec<(SkinKey, PackImage)>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityModel {
  /// A model set over the catalog `content`.
  pub fn new(content: &'static Content) -> EntityModel {
    let wings = plain_wings();
    EntityModel {
      content,
      skin: None,
      mob_skins: Vec::new(),
      wool: Vec::new(),
      armour_looks: whole_looks(ArmourLooks::default(), &wings),
      wings,
      shield: plain_shield(),
      main_hand: MainHand::Right,
      arms: RefCell::new(ArmsPage::new(ArmsLooks::default())),
      skin_revision: 0,
      armour: ArmorPiece::ALL
        .iter()
        .flat_map(|p| {
          ArmorMaterial::ALL
            .iter()
            .map(move |m| ((*p, *m), built_in_armour(*p, *m)))
        })
        .collect(),
      looks: Vec::new(),
      baby_wool: Vec::new(),
      fight: Vec::from(FIGHT.map(|key| (key, plain_picture(key)))),
    }
  }

  /// Sets the skin the player model is drawn with, or None for the plain
  /// colours (R162).
  pub fn set_skin(&mut self, skin: Option<Skin>) {
    self.skin = skin;
    self.skin_revision += 1;
  }

  /// Sets the picture a mob of `kind` is drawn with, or None for its
  /// colours (R437).
  pub fn set_mob_skin(&mut self, kind: MobKind, skin: Option<PackImage>) {
    self.mob_skins.retain(|(mob, _)| *mob != kind);
    if let Some(picture) = skin {
      self.mob_skins.push((kind, picture));
    }
    self.skin_revision += 1;
  }

  /// Sets the picture of a sheep's white wool, or None to draw it plain
  /// (R557). Each channel is multiplied by that of the sheep's colour.
  ///
  /// # Panics
  ///
  /// When the picture does not hold the nets of the wool (`holds_wool`),
  /// which `push_wool` would then read outside it or at the wrong places
  /// (R564). `TexturePack::load` gives no such sheet, so no pack brings
  /// one here.
  pub fn set_wool(&mut self, picture: Option<&PackImage>) {
    if let Some(white) = picture {
      let (width, height) = (white.width(), white.height());
      assert!(
        holds_wool(width, height),
        "wool of {width} by {height} texels is in no sheep layout"
      );
    }
    self.wool = match picture {
      None => Vec::new(),
      Some(white) => DyeColor::ALL
        .iter()
        .map(|&colour| (colour, dyed(white, colour)))
        .collect(),
    };
    self.skin_revision += 1;
  }

  /// Sets the picture of the wings, or None for the plain ones (R558).
  ///
  /// # Panics
  ///
  /// When the picture is not a whole number of times as wide as the wings'
  /// sheet, or not twice as wide as it is high.
  pub fn set_wings(&mut self, picture: Option<PackImage>) {
    let picture = picture.unwrap_or_else(plain_wings);
    let (width, height) = (picture.width(), picture.height());
    assert!(
      width > 0 && width.is_multiple_of(WING_SHEET) && width == 2 * height,
      "wings of {width} by {height} texels are in no wing layout"
    );
    self.wings = fitted(&picture);
    self.armour_looks.set(SkinKey::PaleWings, pale(&self.wings));
    self.skin_revision += 1;
  }

  /// Sets the picture of the shield, or None for the plain one (R650).
  ///
  /// # Panics
  ///
  /// When the picture is no sheet of the shield (`holds_shield`), which
  /// `TexturePack::load` gives none of.
  pub fn set_shield(&mut self, picture: Option<PackImage>) {
    let picture = picture.unwrap_or_else(plain_shield);
    assert!(
      holds_shield(&picture),
      "a shield of {} by {} texels is in no shield layout",
      picture.width(),
      picture.height()
    );
    self.shield = picture;
    self.skin_revision += 1;
  }

  /// Sets the side of the player's main hand, which the shield on his arm
  /// goes by (R211; R650).
  pub(crate) fn set_main_hand(&mut self, side: MainHand) {
    self.main_hand = side;
  }

  /// Sets the picture of the story of the dragon that `key` names, or None
  /// for the plain one (R641): the crystals, the figures on the island or
  /// the fireballs. She herself has none since R649.
  ///
  /// # Panics
  ///
  /// When the picture is not a whole number of times as large as its sheet,
  /// or `key` is no picture of that story. `TexturePack::load` gives no
  /// such picture, so no pack brings one here.
  pub fn set_fight_picture(
    &mut self,
    key: SkinKey,
    picture: Option<PackImage>,
  ) {
    let picture = picture.unwrap_or_else(|| plain_picture(key));
    assert!(
      fits(key, &picture),
      "a picture of {} by {} texels is in no layout of {key:?}",
      picture.width(),
      picture.height()
    );
    self.fight.retain(|(held, _)| *held != key);
    self.fight.push((key, picture));
    self.skin_revision += 1;
  }

  /// Sets the pictures that dyed and trimmed armour is drawn with (R565,
  /// R566). A leather piece without one takes the built-in picture, made
  /// light. Stitches and trims without one are not drawn. The pale wings
  /// are made from the picture of `set_wings`, whichever is set first.
  pub fn set_armour_looks(&mut self, looks: ArmourLooks) {
    self.armour_looks = whole_looks(looks, &self.wings);
    self.skin_revision += 1;
  }

  /// Sets the texture that worn armour of `piece` in `material` is drawn
  /// with, or None for the built-in one (R556). The picture is in the
  /// layout of a player skin, and a whole number of times its size.
  ///
  /// # Panics
  ///
  /// When the picture is not a square of that size.
  pub fn set_armour(
    &mut self,
    piece: ArmorPiece,
    material: ArmorMaterial,
    picture: Option<PackImage>,
  ) {
    let picture =
      picture.unwrap_or_else(|| built_in_armour(piece, material));
    let side = picture.width();
    assert!(
      side == picture.height() && side > 0 && side.is_multiple_of(SKIN_SIDE),
      "armour of {side} by {} texels is in no skin layout",
      picture.height()
    );
    self.armour.retain(|(key, _)| *key != (piece, material));
    self.armour.push(((piece, material), picture));
    self.skin_revision += 1;
  }

  /// A count that rises whenever a picture of the models changes (lag
  /// stage 16), or the page of the arms grows. A new design on the page does
  /// not raise it, since it is sent to the GPU by itself (R652).
  pub(crate) fn skin_revision(&self) -> u64 {
    self.skin_revision + self.arms.borrow().grown()
  }

  /// Raises the count of `skin_revision` by `by`.
  pub(crate) fn raise_revision(&mut self, by: u64) {
    self.skin_revision += by;
  }

  /// The key of every picture the models hold: the player's skin when
  /// there is one, every armour texture, the wings, the shield, the wood and
  /// the page of the banners, the three of the story of the dragon, every
  /// picture of dyed and trimmed armour, every mob picture, the wool, and
  /// last the looks and the wool of lambs (lag stage 16; R565, R571, R641,
  /// R650, R652).
  pub(crate) fn skin_keys(&self) -> Vec<SkinKey> {
    let player = self.skin.iter().map(|_| SkinKey::Player);
    let armour = self
      .armour
      .iter()
      .map(|((piece, material), _)| SkinKey::Armour(*piece, *material));
    let mobs = self.mob_skins.iter().map(|(kind, _)| SkinKey::Mob(*kind));
    let wool = self.wool.iter().map(|(colour, _)| SkinKey::Wool(*colour));
    let carried = [
      SkinKey::Wings,
      SkinKey::Shield,
      SkinKey::Banner,
      SkinKey::Arms,
    ];
    let fight = self.fight.iter().map(|(key, _)| *key);
    let worn = player.chain(armour).chain(carried).chain(fight);
    let worn = worn.chain(self.armour_looks.keys());
    // R571: the looks and the wool of lambs come last.
    let looks = self.looks.iter().map(|(look, _)| SkinKey::Look(*look));
    let lambs = self
      .baby_wool
      .iter()
      .map(|(colour, _)| SkinKey::BabyWool(*colour));
    worn.chain(mobs).chain(wool).chain(looks).chain(lambs).collect()
  }

  /// The width and the height in texels of the picture of `key` (lag
  /// stage 16).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of `key`.
  pub(crate) fn skin_size(&self, key: SkinKey) -> (u32, u32) {
    match key {
      SkinKey::Player => {
        // Checks that the picture exists, as `skin_texel` does.
        self.skin_texel(key, 0, 0);
        (SKIN_SIDE, SKIN_SIDE)
      }
      SkinKey::Armour(piece, material) => {
        let picture = self.armour_skin(piece, material);
        (picture.width(), picture.height())
      }
      SkinKey::Mob(kind) => {
        let picture = self
          .mob_skin(kind)
          .unwrap_or_else(|| panic!("no picture of the mob {kind:?}"));
        (picture.width(), picture.height())
      }
      SkinKey::Wool(colour) => {
        let picture = self.wool_picture(colour);
        (picture.width(), picture.height())
      }
      SkinKey::Wings => (self.wings.width(), self.wings.height()),
      SkinKey::Shield => (self.shield.width(), self.shield.height()),
      SkinKey::Banner => {
        let page = self.arms.borrow();
        let sheet = &page.looks().sheet;
        (sheet.width(), sheet.height())
      }
      SkinKey::Arms => self.arms.borrow().size(),
      SkinKey::Look(look) => {
        let picture = self.look_picture(look);
        (picture.width(), picture.height())
      }
      SkinKey::BabyWool(colour) => {
        let picture = self.baby_wool_picture(colour);
        (picture.width(), picture.height())
      }
      SkinKey::Leather(_)
      | SkinKey::Stitches(_)
      | SkinKey::PaleWings
      | SkinKey::Trim(..) => {
        let picture = self.look(key);
        (picture.width(), picture.height())
      }
      SkinKey::Crystal
      | SkinKey::Shade
      | SkinKey::Ball => {
        let picture = self.fight_picture(key);
        (picture.width(), picture.height())
      }
    }
  }

  /// The texel at column `x` and row `y` of the picture of `key`, as
  /// 0xAARRGGBB (lag stage 16).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of `key`, or the texel is outside
  /// the picture.
  pub(crate) fn skin_texel(&self, key: SkinKey, x: u32, y: u32) -> u32 {
    match key {
      SkinKey::Player => self
        .skin
        .as_ref()
        .expect("the player has a skin when a face names it")
        .texel(x, y),
      SkinKey::Armour(piece, material) => {
        self.armour_skin(piece, material).texel(x, y)
      }
      SkinKey::Mob(kind) => self
        .mob_skin(kind)
        .unwrap_or_else(|| panic!("no picture of the mob {kind:?}"))
        .texel(x, y),
      SkinKey::Wool(colour) => self.wool_picture(colour).texel(x, y),
      SkinKey::Wings => self.wings.texel(x, y),
      SkinKey::Shield => self.shield.texel(x, y),
      SkinKey::Banner => self.arms.borrow().looks().sheet.texel(x, y),
      SkinKey::Arms => self.arms.borrow().texel(x, y),
      SkinKey::Look(look) => self.look_picture(look).texel(x, y),
      SkinKey::BabyWool(colour) => {
        self.baby_wool_picture(colour).texel(x, y)
      }
      SkinKey::Leather(_)
      | SkinKey::Stitches(_)
      | SkinKey::PaleWings
      | SkinKey::Trim(..) => self.look(key).texel(x, y),
      SkinKey::Crystal
      | SkinKey::Shade
      | SkinKey::Ball => self.fight_picture(key).texel(x, y),
    }
  }

  /// The picture of the story of the dragon that `key` names (R641).
  ///
  /// # Panics
  ///
  /// When `key` is no picture of that story.
  fn fight_picture(&self, key: SkinKey) -> &PackImage {
    let found = self.fight.iter().find(|(held, _)| *held == key);
    &found
      .unwrap_or_else(|| panic!("no picture of {key:?} in the End"))
      .1
  }

  /// The picture of dyed or trimmed armour of `key` (R565, R566).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of `key`.
  fn look(&self, key: SkinKey) -> &PackImage {
    let picture = self.armour_looks.picture(key);
    picture.unwrap_or_else(|| panic!("no picture of the look {key:?}"))
  }

  /// The picture of wool in `colour` (R557).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of wool.
  fn wool_picture(&self, colour: DyeColor) -> &PackImage {
    let found = self.wool.iter().find(|(c, _)| *c == colour);
    &found
      .unwrap_or_else(|| panic!("no picture of {colour:?} wool"))
      .1
  }

  /// The picture a mob of `kind` is drawn with, if it has one (R437).
  pub(crate) fn mob_skin(&self, kind: MobKind) -> Option<&PackImage> {
    self
      .mob_skins
      .iter()
      .find(|(mob, _)| *mob == kind)
      .map(|(_, picture)| picture)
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
        // A creature under Invisibility shows no body and no wool. What
        // it wears and holds and its hearts still show (L6173; R548).
        let hidden = mob.effects.get(StatusEffect::Invisibility).is_some();
        let (width, height, mut parts) =
          self.mob_model(entity, mob, partial);
        // A villager that sleeps lies in its bed (R574).
        let asleep = mob.villager().is_some_and(|v| v.is_asleep());
        let feet = if asleep {
          lie_in_bed(&mut parts, feet, entity.body.yaw, height)
        } else {
          feet
        };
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
        let stance = (feet, yaw, roll);
        // One that aims with a bow has a hand at the string (R691).
        let pose = ArcherPose::of(mob, self.content);
        let body = if hidden {
          0
        } else {
          let skin = match (self.mob_look(mob), self.mob_skin(mob.kind)) {
            // R571: a baby or a coat with a sheet of its own.
            (Some(own), _) => {
              draw_look_parts(batch, own, stance, &parts, overlay)
            }
            (None, Some(picture)) => draw_skinned_parts(
              batch,
              (mob.kind, picture),
              stance,
              (&parts, pose),
              overlay,
            ),
            (None, None) => {
              let mut count = 0;
              for (index, part) in parts.iter().enumerate() {
                let stance =
                  ArcherPose::stance_of(pose, stance, index, part.2);
                let (feet, yaw, roll) = stance;
                count +=
                  draw_parts(batch, feet, yaw, roll, &[*part], overlay);
              }
              count
            }
          };
          skin
            + self.push_wool(batch, (entity, mob), partial, stance, overlay)
        };
        // Worn armour follows the body, over the boxes it covers (R537).
        let unit = height / BIPED_UNITS;
        let body = body
          + self.mob_armour(
            batch,
            mob,
            (stance, pose),
            (&parts, unit),
            overlay,
          );
        // A dying mob shows no hearts, and only a mob in love shows them
        // (R448).
        let mut count = body;
        let size = (width, height);
        for born in love_hearts(mob.in_love() && !dying, entity.age) {
          count += draw_love_heart(batch, feet, size, age, born, HEART_RGB);
        }
        // Two villagers that find no bed for a child are angry (R575).
        let angry = mob.villager().is_some_and(|v| v.is_angry());
        for born in love_hearts(angry && !dying, entity.age) {
          count += draw_love_heart(batch, feet, size, age, born, ANGRY_RGB);
        }
        // A mooshroom smokes when it has refused a flower (R596).
        for born in love_hearts(mob.is_smoking() && !dying, entity.age) {
          count += draw_love_heart(batch, feet, size, age, born, SMOKE_RGB);
        }
        // One that can get to none of its places shows a sign (R577).
        let stranded = mob.villager().is_some_and(|v| v.is_stranded());
        if shows_sign(stranded && !dying, entity.age) {
          let sign = sign_parts(height);
          count += draw_parts(batch, feet, yaw, 0.0, &sign, None);
        }
        count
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
        let colour = if tnt_flashes(tnt.fuse) {
          TNT_FLASH_RGB
        } else {
          TNT_RGB
        };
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
        let (centre, along) = arrow_pose(entity, partial);
        let yaw = (-along.x).atan2(along.z);
        let pitch = -along.y.atan2(along.x.hypot(along.z));
        let part: Part = (arrow_box(), ARROW_RGB, Vec3::ZERO, pitch);
        draw_parts(batch, centre, yaw, 0.0, &[part], None)
      }
      EntityKind::EnderPearl(pearl) => {
        // A pearl is a small cube in its name's colour, and the Super Ender
        // Pearl is lime (R725; APPROX, own art).
        const PEARL_CUBE: f64 = 0.25;
        let centre = feet + Vec3::new(0.0, 0.5 * PEARL_CUBE, 0.0);
        let colour = if pearl.lasts {
          SUPER_PEARL_RGB
        } else {
          name_hue("ender_pearl")
        };
        cube(batch, centre, PEARL_CUBE, colour, 0.0)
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
          ThrownKind::EyeOfEnder => "ender_eye",
          ThrownKind::SplashPotion => "splash_potion",
          ThrownKind::LingeringPotion => "lingering_potion",
        };
        let centre = feet + Vec3::new(0.0, 0.5 * THROWN_CUBE, 0.0);
        cube(batch, centre, THROWN_CUBE, name_hue(name), 0.0)
      }
      // A boat is drawn with the planks of its wood (boat_model.rs).
      EntityKind::Boat(_) => 0,
      EntityKind::LightningBolt(bolt) => {
        let life = u64::from(bolt.life as u32);
        let seed = u64::from(entity.id.0) ^ (life << 32);
        draw_bolt(batch, feet, seed)
      }
      // An effect cloud is drawn as a ring (small_entities.rs; R548).
      EntityKind::EffectCloud(_) => 0,
    }
  }

  /// The size and the boxes of the mob `mob` of `entity` at `partial` of
  /// the way to the next tick: its width and height in blocks, with a
  /// baby's and a swelling creeper's growth, and the boxes that
  /// `mob_parts`, or `look_parts` for a look with a sheet of its own,
  /// poses by its walk (R448, R511, R530, R571).
  ///
  /// # Panics
  ///
  /// When the catalog has no row for the mob's kind.
  fn mob_model(
    &self,
    entity: &Entity,
    mob: &Mob,
    partial: f32,
  ) -> (f64, f64, Vec<Part>) {
    let def = self.content.mob(mob.kind);
    // A baby is drawn at its share of the grown size (L3611; R448).
    let scale = if mob.is_baby() { mob.kind.baby_scale() } else { 1.0 };
    // A creeper whose fuse runs swells (four-creatures spec 7.2; R530).
    let swell = f64::from(mob.swell_factor(self.content));
    let scale = scale * (1.0 + SWELL_GROWTH * swell);
    let width = def.width * scale;
    let height = def.height * scale;
    let swing = self.walk_swing(entity, partial);
    let parts = match self.mob_look(mob) {
      // R571: a look with a sheet of its own has the boxes of that sheet,
      // and those of a baby sheet are small as they are.
      Some((look, _)) => {
        let baby = if look.baby { mob.kind.baby_scale() } else { 1.0 };
        look_parts(look, model_scale(mob.kind) * scale / baby, swing)
      }
      None => {
        let mut parts = mob_parts(mob.kind, (height, def.height), swing);
        if mob.coat() == Coat::Brown {
          turn_brown(&mut parts);
        }
        // R691: both arms of one that aims with a bow are up, and follow
        // its target.
        if let Some(pose) = ArcherPose::of(mob, self.content) {
          let body = &entity.body;
          let tilt = lerp_angle(body.prev_pitch, body.pitch, partial);
          let (bow, string) = ArcherPose::pitches(tilt);
          parts[pose.bow_arm].3 = bow;
          parts[pose.string_arm].3 = string;
        }
        parts
      }
    };
    (width, height, parts)
  }

  /// Records the wool of a sheep that is not sheared, in its colour, over
  /// the boxes of its body (R557): with the pack's picture of wool, or as
  /// plain boxes without one. Other creatures record nothing. `stance` is
  /// the feet, the yaw and the roll, and `overlay` the colour the body is
  /// blended with. Returns the number of triangles recorded.
  fn push_wool(
    &self,
    batch: &mut FlatBatch,
    (entity, mob): (&Entity, &Mob),
    partial: f32,
    stance: (Vec3, f64, f64),
    overlay: Overlay,
  ) -> u32 {
    let (Some(colour), false) = (mob.wool, mob.sheared) else {
      return 0;
    };
    let def = self.content.mob(mob.kind);
    let (_, height, _) = self.mob_model(entity, mob, partial);
    let swing = self.walk_swing(entity, partial);
    // R571: a lamb drawn with its own boxes wears the wool of its sheet.
    let lamb = self.mob_look(mob).is_some_and(|(look, _)| look.baby);
    let grown = height / def.height;
    let (model, share, units, key) = if lamb {
      let share = grown / mob.kind.baby_scale();
      let key = SkinKey::BabyWool(colour);
      (baby_wool_boxes(), share, BABY_WOOL_SHEET.0, key)
    } else {
      let key = SkinKey::Wool(colour);
      (wool_boxes(), grown, sheet_units(mob.kind), key)
    };
    let pictures = if lamb { &self.baby_wool } else { &self.wool };
    let posed = pose(&model, share, swing);
    let (feet, yaw, roll) = stance;
    let picture = pictures.iter().find(|(c, _)| *c == colour);
    let mut count = 0;
    for (b, (aabb, pivot, pitch)) in model.iter().zip(posed) {
      let Some((_, picture)) = picture else {
        let part = (aabb, Rgb::from_hex(dye(colour)), pivot, pitch);
        count += draw_parts(batch, feet, yaw, roll, &[part], overlay);
        continue;
      };
      let fine = picture.width() / units;
      let net = (b.net.0 * fine, b.net.1 * fine);
      count += push_faces(
        batch,
        (key, overlay),
        (aabb.min, aabb.max),
        0.0,
        (net, b.size.map(|s| s * fine)),
        |p: Vec3| place(feet, yaw, roll, p, pivot, pitch),
        light,
      );
    }
    count
  }

  /// The swing of the legs of `entity` at `partial` of the way to the next
  /// tick, in radians.
  fn walk_swing(&self, entity: &Entity, partial: f32) -> f64 {
    let age = f64::from(entity.age) + f64::from(partial);
    let speed = entity.body.velocity.horizontal_length();
    swing_amount(speed) * (age * SWING_RATE).sin()
  }

  /// Records the armour a creature wears over the boxes of its body, as
  /// the player's armour is recorded (R537). `stance` is the feet, the
  /// yaw and the roll, and the pose of its arms while it aims with a bow
  /// (R691), `model` the boxes of `mob_model` and the size of a
  /// texel of the creature in blocks, and `overlay` the colour its body
  /// is blended with. A creature that wears nothing records nothing.
  /// Returns the number of triangles recorded.
  fn mob_armour(
    &self,
    batch: &mut FlatBatch,
    mob: &Mob,
    (stance, pose): (Stance, Option<ArcherPose>),
    model: (&[Part], f64),
    overlay: Overlay,
  ) -> u32 {
    let equipment = mob.equipment();
    if equipment.is_empty() {
      return 0;
    }
    let worn = worn_pieces(self.content, |slot| equipment.get(slot));
    let (parts, unit) = model;
    let scale = unit / TEXEL;
    push_armour(
      (batch, self),
      &worn,
      (parts, pose),
      &BIPED_LAYOUT,
      stance,
      (scale, BOOT_HEIGHT * scale),
      overlay,
    )
  }

  /// Records the item the mob of `entity` holds in its main hand into
  /// `batches`, the textured and the flat one, at `partial` of the way to
  /// the next tick (R537). `env` is the atlas and the world. Records
  /// nothing for an entity that is no mob or holds nothing. Returns the
  /// number of triangles recorded.
  pub(crate) fn push_mob_held(
    &self,
    batches: (&mut TexturedBatch, &mut FlatBatch),
    entity: &Entity,
    partial: f32,
    env: (&TextureAtlas, &World),
  ) -> u32 {
    let EntityKind::Mob(mob) = &entity.kind else {
      return 0;
    };
    let Some((hand, left, stack)) = self.mob_hand(entity, partial) else {
      return 0;
    };
    // R691: the bow of one that aims shows how far the shot is.
    let stage = mob.bow_stage(self.content);
    push_mob_held(batches, (&hand, left), stack, stage, env)
  }

  /// The place of the hand that holds the main-hand item of the mob of
  /// `entity` at `partial` of the way to the next tick, whether it is the
  /// left hand, and the item, or None for an entity that is no mob or a
  /// mob that holds nothing (R537).
  ///
  /// The hand is the middle of the lower end of the arm of the main hand,
  /// the left arm for a left-handed creature, and its frame turns with the
  /// arm, so the item follows the arm's swing.
  fn mob_hand<'e>(
    &self,
    entity: &'e Entity,
    partial: f32,
  ) -> Option<(HandFrame, bool, &'e ItemStack)> {
    let EntityKind::Mob(mob) = &entity.kind else {
      return None;
    };
    let equipment = mob.equipment();
    let stack = equipment.get(EquipmentSlot::Mainhand)?;
    let (_, _, parts) = self.mob_model(entity, mob, partial);
    let arm = if equipment.left_handed() {
      BIPED_LEFT_ARM
    } else {
      BIPED_RIGHT_ARM
    };
    let (aabb, _, pivot, pitch) =
      *parts.get(arm).expect("an upright mob has two arms");
    let feet = entity.body.lerp_pos(partial);
    let yaw = lerp_angle(entity.body.prev_yaw, entity.body.yaw, partial);
    let roll = if mob.death_ticks > 0 {
      let t = (f64::from(mob.death_ticks) + f64::from(partial))
        .min(DEATH_TICKS)
        / DEATH_TICKS;
      -(DEATH_ANGLE_DEG * t).to_radians()
    } else {
      0.0
    };
    let hand = Vec3::new(
      0.5 * (aabb.min.x + aabb.max.x),
      aabb.min.y,
      0.5 * (aabb.min.z + aabb.max.z),
    );
    let to_world = |p: Vec3| place(feet, yaw, roll, p, pivot, pitch);
    let origin = to_world(hand);
    let frame = HandFrame::new(
      origin,
      [
        to_world(hand + Vec3::new(1.0, 0.0, 0.0)) - origin,
        to_world(hand + Vec3::new(0.0, 1.0, 0.0)) - origin,
        to_world(hand + Vec3::new(0.0, 0.0, 1.0)) - origin,
      ],
    );
    Some((frame, equipment.left_handed(), stack))
  }

  /// Records the player in third person at its partial-tick position. It
  /// looks along `look`, the look of the scene, so that it turns with the
  /// camera behind it (`seen_look`, R586).
  ///
  /// `bed` is the yaw from the pillow to the foot of the bed that he sleeps
  /// in, if he does (`Player::bed_yaw`; R672).
  ///
  /// `time` is the game time in ticks plus the partial tick, which
  /// drives the walk swing. Dead players record nothing. Returns the
  /// number of triangles recorded.
  pub fn draw_player(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    (look, bed): (Option<(f32, f32)>, Option<f32>),
    time: f64,
    partial: f32,
  ) -> u32 {
    if player.dead {
      return 0;
    }
    let feet = player.body.lerp_pos(partial);
    let (yaw, pitch) = seen_look(player, look, partial);
    let yaw = f64::from(yaw).to_radians();
    let scale = player_scale(player);
    let spread = f64::from(player.wing_spread(partial));
    // The pitch is that of the camera, positive when looking down. The
    // head's argument is positive when looking up (R175).
    // A glider keeps its legs and arms still, and tips over as its wings
    // open. A swimmer lies flat at once (R558).
    let (lying, speed) = match player.pose {
      Pose::Gliding => (spread, 0.0),
      Pose::Swimming => (1.0, player.body.velocity.horizontal_length()),
      _ => (0.0, player.body.velocity.horizontal_length()),
    };
    let look = f64::from(pitch);
    let nod = lying_turn(lying, look) - look;
    let mut parts = player_parts(scale, time, speed, nod as f32);
    let guard = player.guard();
    let hold =
      |hand| (guard.share(hand, partial), guard.jolt(hand, partial));
    self.raise_arms(&mut parts, player, hold);
    if lying > 0.0 {
      lie_down(&mut parts, lying, look);
    }
    // R672: a sleeper lies on his back, his head on the pillow.
    if let Some(along) = bed {
      let feet = lie_in_bed(&mut parts, feet, along, PLAYER_HEIGHT);
      let stance = (feet, f64::from(along).to_radians(), 0.0);
      return self.draw_model(batch, player, stance, 0.0, &parts, hold);
    }
    // A glider leans about the middle of its low box (R559).
    let roll = -f64::from(player.bank(partial)).to_radians();
    let stance = (leaning_feet(feet, yaw, roll), yaw, roll);
    self.draw_model(batch, player, stance, spread, &parts, hold)
  }

  /// Records the player for the inventory screen into `batch`.
  ///
  /// The model stands at the origin of the preview camera (see
  /// `preview_camera`) and turns toward the pointer offset `look_x` and
  /// `look_y`, each from -1 to 1. A shield hangs on its arm, since nobody
  /// raises one while a screen is open (R650). Returns the number of
  /// triangles recorded.
  pub fn draw_preview(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    look_x: f64,
    look_y: f64,
  ) -> u32 {
    let scale = player_scale(player);
    let parts = player_parts(scale, 0.0, 0.0, (-look_y * 20.0) as f32);
    let yaw = (look_x.clamp(-1.0, 1.0) * PREVIEW_TURN_DEG).to_radians();
    let stance = (Vec3::ZERO, yaw, 0.0);
    self.draw_model(batch, player, stance, 0.0, &parts, |_| (0.0, 0.0))
  }

  /// The shield in `hand` of `player`, if it holds one (R650).
  fn shield_in<'p>(
    &self,
    player: &'p Player,
    hand: Hand,
  ) -> Option<&'p ItemStack> {
    let held = player.inventory.hand(hand)?;
    (held.def(self.content).kind == ItemKind::Shield).then_some(held)
  }

  /// The index of the arm of `hand` among the parts of a player, and whether
  /// it is the left one (R211; R650).
  fn arm_of(&self, hand: Hand) -> (usize, bool) {
    let side = match hand {
      Hand::Main => self.main_hand,
      Hand::Off => self.main_hand.opposite(),
    };
    match side {
      MainHand::Right => (PART_RIGHT_ARM, false),
      MainHand::Left => (PART_LEFT_ARM, true),
    }
  }

  /// Raises the arms of the standing player `parts` that hold a shield, by
  /// what `hold` gives for a hand: how far its shield is raised and how far
  /// it is thrown back, each from 0 to 1 (R650).
  fn raise_arms(
    &self,
    parts: &mut [Part],
    player: &Player,
    hold: impl Fn(Hand) -> (f64, f64),
  ) {
    for hand in [Hand::Main, Hand::Off] {
      if self.shield_in(player, hand).is_some() {
        let (share, jolt) = hold(hand);
        let arm = &mut parts[self.arm_of(hand).0];
        arm.3 = arm_pitch(arm.3, share, jolt);
      }
    }
  }

  /// Records the shields on the arms of `player`, whose `parts` stand as
  /// `raise_arms` and the pose have left them; `hold` is as there. The
  /// shimmer lies over an enchanted one (R590, R650). Returns the number of
  /// triangles recorded.
  fn push_arm_shields(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    (feet, yaw, roll): (Vec3, f64, f64),
    parts: &[Part],
    hold: impl Fn(Hand) -> (f64, f64),
  ) -> u32 {
    let unit = TEXEL * player_scale(player);
    let mut count = 0;
    for hand in [Hand::Main, Hand::Off] {
      let Some(stack) = self.shield_in(player, hand) else {
        continue;
      };
      let (arm, left) = self.arm_of(hand);
      let (share, _) = hold(hand);
      let (_, _, pivot, pitch) = parts[arm];
      // The right arm holds the mirror image of the left one, so the plate
      // is turned round for it, or its arms would be mirrored too (R652).
      let across = if left { 1.0 } else { -1.0 };
      let turned = |p: Vec3| Vec3::new(p.x * across, p.y, p.z);
      let to_world = |p: Vec3| {
        let on_arm = arm_point(turned(p), share, left) * unit + pivot;
        place(feet, yaw, roll, on_arm, pivot, pitch)
      };
      count += self.push_shield_of(batch, stack, to_world, light);
    }
    count
  }

  /// Records the shield `stack` with the arms on its plate, if it bears any
  /// (R652), and with the shimmer over an enchanted one (R590). `to_world`
  /// and `light` are as for `push_shield`. Returns the number of triangles
  /// recorded.
  pub(crate) fn push_shield_of(
    &self,
    batch: &mut FlatBatch,
    stack: &ItemStack,
    to_world: impl Fn(Vec3) -> Vec3,
    light: impl Fn(Vec3) -> f32,
  ) -> u32 {
    let fine = self.shield.width() / SHIELD_SHEET;
    let arms = stack.arms.map(|arms| {
      let key = ArmsKey::Plate(arms);
      (self.arms_fine(key), self.arms_origin(key))
    });
    let start = batch.mark();
    let count = push_shield(batch, fine, arms, to_world, light);
    if stack.shimmers(self.content) {
      batch.shimmer_since(start, fine);
    }
    count
  }

  /// Records the body of the player and its worn armour (R173).
  ///
  /// Each body part is drawn as the six faces of its box with their
  /// texels of the skin, or as a plain box when there is no skin. The
  /// armour follows, with the texels of its material's texture, over the
  /// boxes it covers. Every part is placed at `feet`, turned by `yaw` and
  /// `roll`, and posed by `parts`. Worn wings are open by `spread`, from 0
  /// to 1 (R558), and a shield is held by what `hold` gives for its hand
  /// (`raise_arms`, R650).
  fn draw_model(
    &self,
    batch: &mut FlatBatch,
    player: &Player,
    (feet, yaw, roll): (Vec3, f64, f64),
    spread: f64,
    parts: &[Part],
    hold: impl Fn(Hand) -> (f64, f64),
  ) -> u32 {
    let mut count = 0;
    for (index, region) in PLAYER_SKIN_REGIONS.iter().enumerate() {
      let (aabb, _, pivot, pitch) = parts[index];
      let to_world = |p: Vec3| place(feet, yaw, roll, p, pivot, pitch);
      match self.skin.as_ref() {
        Some(_) => {
          count += push_faces(
            batch,
            (SkinKey::Player, None),
            (aabb.min, aabb.max),
            0.0,
            (region.base, region.size),
            to_world,
            light,
          );
          count += push_faces(
            batch,
            (SkinKey::Player, None),
            (aabb.min, aabb.max),
            OUTER_GROW,
            (region.outer, region.size),
            to_world,
            light,
          );
        }
        None => {
          let part = &parts[index..=index];
          count += draw_parts(batch, feet, yaw, roll, part, None);
        }
      }
    }
    let worn = self.worn_armour(player);
    // Boots stand from the feet to BOOT_HEIGHT (R177).
    let scale = player_scale(player);
    let boots = BOOT_HEIGHT * scale;
    count += push_armour(
      (batch, self),
      &worn,
      (parts, None),
      &PLAYER_LAYOUT,
      (feet, yaw, roll),
      (1.0, boots),
      None,
    );
    let chest = player.inventory.equipment(EquipmentSlot::Chest);
    let wings =
      chest.filter(|s| s.def(self.content).kind == ItemKind::Elytra);
    if let Some(wings) = wings {
      let body = (&parts[PART_BODY], scale);
      let stance = (feet, yaw, roll);
      count += self.push_wings(batch, stance, body, spread, wings);
    }
    let stance = (feet, yaw, roll);
    count + self.push_arm_shields(batch, player, stance, parts, hold)
  }

  /// Records both wings on the back of `body`, the trunk of a player model
  /// of `scale` at the feet, yaw and roll of `stance`, open by `spread`
  /// (R558). They are the item `wings`: dyed ones are the pale picture in
  /// their colour (R565), and the shimmer lies over enchanted ones (R590).
  /// Returns the number of triangles recorded.
  fn push_wings(
    &self,
    batch: &mut FlatBatch,
    (feet, yaw, roll): (Vec3, f64, f64),
    (body, scale): (&Part, f64),
    spread: f64,
    wings: &ItemStack,
  ) -> u32 {
    let start = batch.mark();
    let &(_, _, pivot, pitch) = body;
    // The trunk of a standing player turns about the feet, so its pivot is
    // also how far it was moved.
    let to_world = |p: Vec3| {
      let on_body = p * (TEXEL * scale) + pivot;
      place(feet, yaw, roll, on_body, pivot, pitch)
    };
    let count =
      self.push_wing_pair(batch, spread, wings.dyed, to_world, light);
    if wings.shimmers(self.content) {
      batch.shimmer_since(start, self.wings.width() / WING_SHEET);
    }
    count
  }

  /// Records the pair of wings that hangs from `hook` on the wall of a great
  /// End ship, at full spread and `scale` times the size of worn ones, seen
  /// from behind as on a back (the End ship design, 7.8; R600).
  ///
  /// `yaw` is that of a body with these wings that faces the wall. No light
  /// is asked for: every face has the full brightness of its picture, so the
  /// wings are the first thing seen in the dark store. Returns the number of
  /// triangles recorded.
  pub(crate) fn push_wing_mount(
    &self,
    batch: &mut FlatBatch,
    hook: Vec3,
    yaw: f64,
    scale: f64,
  ) -> u32 {
    let (_, root) = wing_box();
    let to_world = |p: Vec3| {
      let from_root = (p - root) * (TEXEL * scale);
      place(hook, yaw, 0.0, from_root, Vec3::ZERO, 0.0)
    };
    self.push_wing_pair(batch, 1.0, None, to_world, |_| 1.0)
  }

  /// Records the right and the left wing, open by `spread` from 0 to 1, in
  /// their own picture or, dyed, in the pale one and the colour `dyed`
  /// (R565). `to_world` places a point of `wing_point`, which is in units
  /// from the feet, and `bright` maps the normal of a face to its
  /// brightness. Returns the number of triangles recorded.
  fn push_wing_pair(
    &self,
    batch: &mut FlatBatch,
    spread: f64,
    dyed: Option<Rgb>,
    to_world: impl Fn(Vec3) -> Vec3,
    bright: impl Fn(Vec3) -> f32,
  ) -> u32 {
    let key = match dyed {
      Some(_) => SkinKey::PaleWings,
      None => SkinKey::Wings,
    };
    let fine = self.wings.width() / WING_SHEET;
    let net = (WING_NET.0 * fine, WING_NET.1 * fine);
    let size = WING_SIZE.map(|s| s * fine);
    let mut count = 0;
    for left in [false, true] {
      count += push_tinted_faces(
        batch,
        (key, dyed, None),
        wing_box(),
        0.0,
        (net, size),
        |p: Vec3| to_world(wing_point(p, spread, left)),
        &bright,
      );
    }
    count
  }

  /// The armour texture of `piece` in `material` (R172, R181).
  fn armour_skin(
    &self,
    piece: ArmorPiece,
    material: ArmorMaterial,
  ) -> &PackImage {
    self
      .armour
      .iter()
      .find(|(key, _)| *key == (piece, material))
      .map(|(_, skin)| skin)
      .expect("every armour piece and material has a texture")
  }

  /// The texels of the armour picture of `key` for each texel of a player
  /// skin (R556).
  fn armour_scale(&self, key: SkinKey) -> u32 {
    self.skin_size(key).0 / SKIN_SIDE
  }

  /// The worn armour of `player`, head to feet.
  fn worn_armour(&self, player: &Player) -> Vec<WornPiece> {
    worn_pieces(self.content, |slot| player.inventory.equipment(slot))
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
        Some(_) => push_hand_skin(batch, cam, side, angle),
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

  /// The camera that draws a held item moved by `shift` in the hand frame
  /// of `side` (x toward the hand's side, y up, z toward the viewer), in
  /// blocks (R504). The held item is placed from the camera's eye along
  /// its axes, so moving the eye the other way moves the item. The look of
  /// the camera does not change.
  pub fn held_camera(
    &self,
    cam: &Camera,
    side: MainHand,
    shift: Vec3,
  ) -> Camera {
    let axes = hand_axes(cam, side);
    let field = hand_field(cam);
    let moved = hand_to_world(axes, cam.eye, field, shift);
    Camera { eye: moved, ..*cam }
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
    let look = (swing, HELD_TINT);
    self.push_held_tinted(batch, cam, side, model, light, look);
  }

  /// As `push_held_model`, with every triangle multiplied by `tint`
  /// instead of left as it is: the coloured layer of a potion bottle or a
  /// tipped arrow in the hand (R547). `look` is `(swing, tint)`.
  pub(crate) fn push_held_tinted(
    &self,
    batch: &mut TexturedBatch,
    cam: &Camera,
    side: MainHand,
    model: &ItemModel,
    light: (f32, f32),
    look: (f64, [f32; 3]),
  ) {
    let (swing, tint) = look;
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
        tint,
        ..*tri
      });
    }
  }

  /// Records the shield `stack` held in first person in the hand on `side`
  /// (R211), raised by `share` and thrown back by `jolt`, each from 0 to 1,
  /// at the swing `swing` (R216). It is drawn at the fixed hand field, as a
  /// held item is (spec 5917), and with the shades of one. Returns the
  /// number of triangles recorded (R650).
  pub(crate) fn push_held_shield(
    &self,
    batch: &mut FlatBatch,
    cam: &Camera,
    side: MainHand,
    (share, jolt): (f64, f64),
    swing: f64,
    stack: &ItemStack,
  ) -> u32 {
    let pose = held_pose(share, jolt);
    let to_world = held_body(cam, side, pose, swing);
    self.push_shield_of(batch, stack, to_world, held_shade(cam, side))
  }

  /// Records a banner with `arms` held in first person in the hand on
  /// `side`, at the swing `swing`, as `push_held_shield` does a shield. Its
  /// front looks at the player, and its cloth hangs still. Returns the
  /// number of triangles recorded (R652).
  pub(crate) fn push_held_banner(
    &self,
    batch: &mut FlatBatch,
    cam: &Camera,
    side: MainHand,
    arms: BannerArms,
    swing: f64,
  ) -> u32 {
    let in_hand = held_body(cam, side, HELD_BANNER, swing);
    // The hand is this far up the pole.
    let to_world = |p: Vec3| in_hand(p - Vec3::new(0.0, BANNER_GRIP, 0.0));
    let how = (&STILL[..], true);
    push_banner(batch, self, arms, how, to_world, held_shade(cam, side))
  }

  /// Records the wireframe of a hitbox in white (12.10.2, F3+B).
  pub fn draw_hitbox(&self, batch: &mut FlatBatch, aabb: Aabb) {
    draw_wire_box(batch, aabb, HITBOX_RGB);
  }

  /// Sets the picture that a creature of the look `look` is drawn with,
  /// or None to draw it with a nearer picture (R571). Returns whether the
  /// models took what was given: a picture that does not hold the layout
  /// of the look is not kept, and false is returned, so that a pack with
  /// sheets of another shape draws the creature as a pack without them.
  ///
  /// # Panics
  ///
  /// When `look` is a plain one, whose picture `set_mob_skin` sets.
  pub fn set_look_skin(
    &mut self,
    look: MobLook,
    skin: Option<PackImage>,
  ) -> bool {
    assert!(!look.is_plain(), "{look:?} is the picture of its kind");
    self.looks.retain(|(held, _)| *held != look);
    self.skin_revision += 1;
    let Some(picture) = skin else {
      return true;
    };
    if look_regions(look, &picture).is_none() {
      return false;
    }
    self.looks.push((look, picture));
    true
  }

  /// Sets the picture of a lamb's white wool, or None to draw it plain
  /// (R571). Each channel is multiplied by that of the lamb's colour.
  /// Returns whether the models took what was given: a picture that does
  /// not hold the layout of the lamb's wool is not kept.
  pub fn set_baby_wool(&mut self, picture: Option<&PackImage>) -> bool {
    self.baby_wool = Vec::new();
    self.skin_revision += 1;
    let Some(white) = picture else {
      return true;
    };
    let units = BABY_WOOL_SHEET.0;
    if sheet_regions(&baby_wool_boxes(), units, white).is_none() {
      return false;
    }
    self.baby_wool = DyeColor::ALL
      .iter()
      .map(|&colour| (colour, dyed(white, colour)))
      .collect();
    true
  }

  /// The picture a creature of the look `look` is drawn with, if the
  /// models hold one of its own (R571).
  pub(crate) fn look_skin(&self, look: MobLook) -> Option<&PackImage> {
    self
      .looks
      .iter()
      .find(|(held, _)| *held == look)
      .map(|(_, picture)| picture)
  }

  /// The picture of the look `look` (R571).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of the look.
  fn look_picture(&self, look: MobLook) -> &PackImage {
    self
      .look_skin(look)
      .unwrap_or_else(|| panic!("no picture of the look {look:?}"))
  }

  /// The picture of a lamb's wool in `colour` (R571).
  ///
  /// # Panics
  ///
  /// When the models hold no picture of a lamb's wool.
  fn baby_wool_picture(&self, colour: DyeColor) -> &PackImage {
    let found = self.baby_wool.iter().find(|(c, _)| *c == colour);
    &found
      .unwrap_or_else(|| panic!("no picture of a lamb's {colour:?} wool"))
      .1
  }

  /// The look that `mob` is drawn with and its picture, or None for a
  /// creature that is drawn as its kind is (R571): the nearest look to
  /// its own that the models hold a picture of (`MobLook::nearest`). A
  /// baby whose only picture is a grown one is that model made small.
  fn mob_look(&self, mob: &Mob) -> Option<(MobLook, &PackImage)> {
    MobLook::of(mob)
      .nearest()
      .into_iter()
      .find_map(|look| Some((look, self.look_skin(look)?)))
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
/// Serves the hitbox (12.10.2). The outline of a block has the edges of its
/// own shape (`block_outline.rs`; R631).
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

/// The player's size relative to its standing height (9.1.2). A player that
/// lies flat keeps its size (R558), and so does a sleeper, whose box is
/// only 0.2 high (L3935): by its box it was drawn at a ninth of its size
/// (R564).
fn player_scale(player: &Player) -> f64 {
  let low = matches!(
    player.pose,
    Pose::Gliding | Pose::Swimming | Pose::Sleeping
  );
  if low {
    return 1.0;
  }
  let aabb = player.body.aabb();
  (aabb.max.y - aabb.min.y) / PLAYER_HEIGHT
}

/// The boxes of a mob standing on its feet, with its legs at `swing`.
///
/// A zombie, a skeleton, and a wither skeleton stand upright on two legs
/// with the head on top, and a creeper stands upright on four short legs
/// (R511). The other mobs are four-legged animals. The proportions are
/// our own (R11, R21).
fn mob_parts(
  kind: MobKind,
  (height, full): (f64, f64),
  swing: f64,
) -> Vec<Part> {
  match kind {
    MobKind::Zombie => biped_parts(kind, height, swing, ZOMBIE_LIMB, true),
    MobKind::Skeleton | MobKind::WitherSkeleton => {
      biped_parts(kind, height, swing, SKELETON_LIMB, false)
    }
    MobKind::Creeper => creeper_parts(height, swing),
    MobKind::Vex => vex_parts(height),
    _ => {
      let scale = model_scale(kind) * height / full;
      creature_parts(kind, scale, swing)
    }
  }
}

/// The boxes of an upright two-legged mob `height` blocks tall, in this
/// order: the two legs, the body, the head, and the two arms (R511).
///
/// The model is `BIPED_UNITS` units tall. The legs and the arms are
/// `limb` units thick. The head sits on the body, and the arms hang from
/// the shoulders or, with `arms_ahead`, point straight ahead. The legs
/// swing by `swing`, and hanging arms swing against them.
///
/// Until R511 these mobs had the body of the four-legged animals, with
/// the head stuck on the front of the chest, which the owner saw as
/// "stairs sticking out of their foreheads".
fn biped_parts(
  kind: MobKind,
  height: f64,
  swing: f64,
  limb: u32,
  arms_ahead: bool,
) -> Vec<Part> {
  let (body_rgb, head_rgb, leg_rgb) = mob_colours(kind);
  let unit = height / BIPED_UNITS;
  let leg_top = BIPED_LIMB_LENGTH * unit;
  let body_top = leg_top + BIPED_LIMB_LENGTH * unit;
  let half_limb = 0.5 * f64::from(limb) * unit;
  let half_w = 0.5 * UPRIGHT_BODY.0 * unit;
  let mut parts: Vec<Part> = Vec::new();
  for (side, phase) in [(-1.0, 1.0), (1.0, -1.0)] {
    let x = side * UPRIGHT_LEG_GAP * unit;
    let min = Vec3::new(x - half_limb, 0.0, -half_limb);
    let max = Vec3::new(x + half_limb, leg_top, half_limb);
    let pivot = Vec3::new(x, leg_top, 0.0);
    parts.push((Aabb::new(min, max), leg_rgb, pivot, phase * swing));
  }
  parts.push(upright_body(leg_top, body_top, unit, body_rgb));
  parts.push(upright_head(body_top, unit, head_rgb));
  for (side, phase) in [(-1.0, -1.0), (1.0, 1.0)] {
    let x = side * (half_w + half_limb);
    let min = Vec3::new(x - half_limb, leg_top, -half_limb);
    let max = Vec3::new(x + half_limb, body_top, half_limb);
    // The arm turns about the middle of its top end, the shoulder.
    let pivot = Vec3::new(x, body_top - half_limb, 0.0);
    let pitch = if arms_ahead { ARMS_AHEAD } else { phase * swing };
    parts.push((Aabb::new(min, max), body_rgb, pivot, pitch));
  }
  parts
}

/// The boxes of a creeper `height` blocks tall, in this order: the four
/// legs, the body, and the head (R511). The model is `CREEPER_UNITS`
/// units tall: short legs under the front and the back of an upright
/// body, with the head on top.
fn creeper_parts(height: f64, swing: f64) -> Vec<Part> {
  let (body_rgb, head_rgb, leg_rgb) = mob_colours(MobKind::Creeper);
  let unit = height / CREEPER_UNITS;
  let leg_top = f64::from(CREEPER_LEG) * unit;
  let body_top = leg_top + BIPED_LIMB_LENGTH * unit;
  let half_leg = 0.5 * f64::from(CREEPER_LEG_SIDE) * unit;
  let half_d = 0.5 * UPRIGHT_BODY.1 * unit;
  let mut parts: Vec<Part> = Vec::new();
  for (side, end, phase) in [
    (-1.0, 1.0, 1.0),
    (1.0, 1.0, -1.0),
    (-1.0, -1.0, -1.0),
    (1.0, -1.0, 1.0),
  ] {
    let x = side * UPRIGHT_LEG_GAP * unit;
    let z = end * (half_d + half_leg);
    let min = Vec3::new(x - half_leg, 0.0, z - half_leg);
    let max = Vec3::new(x + half_leg, leg_top, z + half_leg);
    let pivot = Vec3::new(x, leg_top, z);
    parts.push((Aabb::new(min, max), leg_rgb, pivot, phase * swing));
  }
  parts.push(upright_body(leg_top, body_top, unit, body_rgb));
  parts.push(upright_head(body_top, unit, head_rgb));
  parts
}

/// The body box of an upright mob, from `bottom` to `top`, with model
/// units of `unit` blocks (R511).
fn upright_body(bottom: f64, top: f64, unit: f64, colour: Rgb) -> Part {
  let half_w = 0.5 * UPRIGHT_BODY.0 * unit;
  let half_d = 0.5 * UPRIGHT_BODY.1 * unit;
  let aabb = Aabb::new(
    Vec3::new(-half_w, bottom, -half_d),
    Vec3::new(half_w, top, half_d),
  );
  (aabb, colour, Vec3::ZERO, 0.0)
}

/// The head box of an upright mob, standing on the body at `bottom`,
/// with model units of `unit` blocks (R511).
fn upright_head(bottom: f64, unit: f64, colour: Rgb) -> Part {
  let half = 0.5 * UPRIGHT_HEAD * unit;
  let aabb = Aabb::new(
    Vec3::new(-half, bottom, -half),
    Vec3::new(half, bottom + UPRIGHT_HEAD * unit, half),
  );
  (aabb, colour, Vec3::ZERO, 0.0)
}

/// The boxes of a vex `height` blocks tall, in this order: the tail, the
/// body, and the head (R540). The model is `VEX_UNITS` units tall and
/// hangs upright in the air with no limbs: the wings and the sword of the
/// pack's picture are not built, since the picture gives them no net that
/// fits its sheet (the wing's net would end past the right edge).
fn vex_parts(height: f64) -> Vec<Part> {
  let (body_rgb, head_rgb, tail_rgb) = mob_colours(MobKind::Vex);
  let unit = height / VEX_UNITS;
  let boxed = |size: (f64, f64, f64), bottom: f64, rgb: Rgb| -> Part {
    let half = (0.5 * size.0 * unit, 0.5 * size.2 * unit);
    let aabb = Aabb::new(
      Vec3::new(-half.0, bottom, -half.1),
      Vec3::new(half.0, bottom + size.1 * unit, half.1),
    );
    (aabb, rgb, Vec3::ZERO, 0.0)
  };
  let head = (VEX_HEAD, VEX_HEAD, VEX_HEAD);
  vec![
    boxed(VEX_TAIL, 0.0, tail_rgb),
    boxed(VEX_BODY, VEX_TAIL.1 * unit, body_rgb),
    boxed(head, (VEX_TAIL.1 + VEX_BODY.1) * unit, head_rgb),
  ]
}

/// The place of each box of `kind` in a picture of the upright layout,
/// in the order `mob_parts` builds the boxes, in layout texels, or None
/// for a mob that has no layout of its own (R511).
fn mob_regions(kind: MobKind) -> Option<Vec<Region>> {
  let limbs = |limb: u32| {
    let leg = (LEG_ORIGIN, [limb, 12, limb]);
    let arm = (ARM_ORIGIN, [limb, 12, limb]);
    vec![leg, leg, BODY_REGION, HEAD_REGION, arm, arm]
  };
  match kind {
    MobKind::Zombie => Some(limbs(ZOMBIE_LIMB)),
    MobKind::Skeleton | MobKind::WitherSkeleton => {
      Some(limbs(SKELETON_LIMB))
    }
    MobKind::Creeper => {
      let size = [CREEPER_LEG_SIDE, CREEPER_LEG, CREEPER_LEG_SIDE];
      let leg = (LEG_ORIGIN, size);
      Some(vec![leg, leg, leg, leg, BODY_REGION, HEAD_REGION])
    }
    // R540: the vex's own sheet, in the order of `vex_parts`.
    MobKind::Vex => {
      Some(vec![VEX_TAIL_REGION, VEX_BODY_REGION, VEX_HEAD_REGION])
    }
    _ => {
      let model = creature_boxes(kind)?;
      Some(model.iter().map(|b| (b.net, b.size)).collect())
    }
  }
}

/// The regions of `mob_regions` in the texels of `picture`, or None when
/// the mob has no layout or the picture does not hold it (R511).
///
/// A picture `sheet_units` wide holds the layout as it is, and one that
/// is a whole number of times as wide holds it that many times larger,
/// as a pack of a higher resolution does. Any other width, or a picture
/// too short for a region, gives None, and the picture is then laid over
/// the boxes by `mob_density` as it was before R511.
fn picture_regions(
  kind: MobKind,
  picture: &PackImage,
) -> Option<Vec<Region>> {
  let regions = mob_regions(kind)?;
  let units = sheet_units(kind);
  let (width, height) = (picture.width(), picture.height());
  if width == 0 || !width.is_multiple_of(units) {
    return None;
  }
  let scale = width / units;
  let scaled: Vec<Region> = regions
    .iter()
    .map(|&((u, v), size)| ((u * scale, v * scale), size.map(|s| s * scale)))
    .collect();
  // The net of a box is 2 * (width + depth) wide and height + depth tall
  // (`skin_faces`).
  let fits = scaled.iter().all(|&((u, v), [w, h, d])| {
    u + 2 * (w + d) <= width && v + h + d <= height
  });
  fits.then_some(scaled)
}

/// The boxes of a friendly creature at `scale` of its grown size, with its
/// legs at `swing` (R557). Their colours show where the pack has no picture
/// of it.
///
/// # Panics
///
/// When the creature has no model in `creature_model.rs`.
fn creature_parts(kind: MobKind, scale: f64, swing: f64) -> Vec<Part> {
  let model = creature_boxes(kind)
    .unwrap_or_else(|| panic!("{kind:?} has no creature model"));
  let (body_rgb, _, leg_rgb) = mob_colours(kind);
  model
    .iter()
    .zip(pose(&model, scale, swing))
    .map(|(b, (aabb, pivot, pitch))| {
      let colour = if b.is_leg() { leg_rgb } else { body_rgb };
      (aabb, colour, pivot, pitch)
    })
    .collect()
}

/// Gives the boxes of a mooshroom the colours of a brown one in place of
/// those of the red one, for a pack without its picture (R596).
fn turn_brown(parts: &mut [Part]) {
  let (_, _, red_leg) = mob_colours(MobKind::Mooshroom);
  let (body, leg) = BROWN_MOOSHROOM;
  for part in parts {
    part.1 = if part.1 == red_leg { leg } else { body };
  }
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
    // APPROX: the wither skeleton reuses the skeleton's palette, as it
    // reuses the skeleton's picture (four-creatures spec 8.1).
    MobKind::Skeleton | MobKind::WitherSkeleton => (
      Rgb::from_hex(0xC8_C8_C0),
      Rgb::from_hex(0xD8_D8_D0),
      Rgb::from_hex(0xB8_B8_B0),
    ),
    MobKind::Creeper => (
      Rgb::from_hex(0x3C_9A_3C),
      Rgb::from_hex(0x2F_7A_2F),
      Rgb::from_hex(0x2A_6A_2A),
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
    // APPROX: a fawn coat, a cream head, and dark brown legs (R21, R440).
    MobKind::Rabbit => (
      Rgb::from_hex(0xA8_80_58),
      Rgb::from_hex(0xD8_C0_A0),
      Rgb::from_hex(0x6B_4A_30),
    ),
    // APPROX: a rust-red coat, a pale orange head, and black legs (R21,
    // R441). The snow fox's white coat is a gap (8.4).
    MobKind::Fox => (
      Rgb::from_hex(0xC8_64_2A),
      Rgb::from_hex(0xE8_A0_60),
      Rgb::from_hex(0x2A_1E_18),
    ),
    // APPROX: a grey-brown shell, a paler head, and dark legs (R21, R442).
    MobKind::Armadillo => (
      Rgb::from_hex(0x8F_7A_66),
      Rgb::from_hex(0xB3_9C_86),
      Rgb::from_hex(0x5C_4B_3C),
    ),
    // APPROX: a cream coat, a paler head, and dark brown legs (R21, R444).
    // The pack's llama picture is used when the pack has one.
    MobKind::Llama => (
      Rgb::from_hex(0xD6_C3_8A),
      Rgb::from_hex(0xE6_D8_AE),
      Rgb::from_hex(0x6E_5A_3C),
    ),
    // APPROX: a pale blue-grey spirit, a lighter head, and a fainter tail
    // (R21, R540), read off the pack's picture of the vex.
    MobKind::Vex => (
      Rgb::from_hex(0x8D_A3_BD),
      Rgb::from_hex(0x9D_B3_CC),
      Rgb::from_hex(0x7B_5A_9E),
    ),
    // APPROX: a sandy tan coat, a paler head, and brown legs (R21, R445).
    // The pack's camel picture is used when the pack has one.
    MobKind::Camel => (
      Rgb::from_hex(0xC8_A8_6E),
      Rgb::from_hex(0xD8_B8_80),
      Rgb::from_hex(0x9C_7A_4C),
    ),
    // APPROX (R576), read off the pack's pictures: the pale iron of the
    // golem, the torn clothes and the green skin of the zombie villager,
    // and the dark robe of the witch.
    MobKind::IronGolem => (
      Rgb::from_hex(0xD2_C8_BE),
      Rgb::from_hex(0xDC_DC_DC),
      Rgb::from_hex(0xB4_A0_90),
    ),
    MobKind::ZombieVillager => (
      Rgb::from_hex(0x5A_54_50),
      Rgb::from_hex(0x5C_8C_3C),
      Rgb::from_hex(0x46_6E_2E),
    ),
    MobKind::Witch => (
      Rgb::from_hex(0x3A_20_54),
      Rgb::from_hex(0xA0_84_70),
      Rgb::from_hex(0x4A_3C_30),
    ),
    // APPROX: the red mooshroom, by the pack's picture; the brown one has
    // `BROWN_MOOSHROOM` (R21, R596).
    MobKind::Mooshroom => (
      Rgb::from_hex(0xA8_30_2A),
      Rgb::from_hex(0xB8_48_40),
      Rgb::from_hex(0x6E_1C_18),
    ),
  }
}

/// The ages, in ticks, at which the love hearts of a mob are still
/// rising at `age` (R448).
///
/// A heart is emitted every `HEART_INTERVAL` ticks of age while the mob
/// is in Love mode, and it rises for `HEART_LIFE` ticks. The hearts come
/// from the age and the love state, so they need no saved state. The
/// list is empty when the mob is not in love. The puffs of an angry
/// villager rise in the same way (R575).
fn love_hearts(in_love: bool, age: u32) -> Vec<u32> {
  if !in_love {
    return Vec::new();
  }
  (age.saturating_sub(HEART_LIFE - 1)..=age)
    .filter(|born| born.is_multiple_of(HEART_INTERVAL))
    .collect()
}

/// Records one love heart born at age `born`, of a mob at `feet` whose
/// width and height are `size`, in blocks, at its float `age` (R448). The
/// heart is a small cube of the colour `rgb` that rises over its life, and
/// each birth sends it to one of three columns beside the mob (APPROX, own
/// art). Returns the number of triangles recorded.
fn draw_love_heart(
  batch: &mut FlatBatch,
  feet: Vec3,
  size: (f64, f64),
  age: f64,
  born: u32,
  rgb: Rgb,
) -> u32 {
  let (width, height) = size;
  let progress = (age - f64::from(born)) / f64::from(HEART_LIFE);
  let column = f64::from((born / HEART_INTERVAL) % 3) - 1.0;
  let side = column * 0.25 * width;
  let rise = HEART_RISE * progress;
  let centre = feet + Vec3::new(side, height + rise, 0.0);
  cube(batch, centre, HEART_CUBE, rgb, 0.0)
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

/// The white picture `white` in `colour`: each channel multiplied by that
/// of the dye (R557).
fn dyed(white: &PackImage, colour: DyeColor) -> PackImage {
  let (w, h) = (white.width(), white.height());
  let tint = Rgb::from_hex(dye(colour));
  let texels = (0..w * h)
    .map(|i| tint_texel(white.texel(i % w, i / w), tint))
    .collect();
  PackImage::new(w, h, texels)
}

/// The built-in texture of `piece` in `material` as a picture (R172).
fn built_in_armour(
  piece: ArmorPiece,
  material: ArmorMaterial,
) -> PackImage {
  let skin = armour_skin(piece, material);
  let texels = (0..SKIN_SIDE * SKIN_SIDE)
    .map(|i| skin.texel(i % SKIN_SIDE, i / SKIN_SIDE))
    .collect();
  PackImage::new(SKIN_SIDE, SKIN_SIDE, texels)
}

/// `looks` with a picture of every leather piece, the built-in one made
/// light where there is none, and with the pale picture of `wings` (R565).
fn whole_looks(mut looks: ArmourLooks, wings: &PackImage) -> ArmourLooks {
  for piece in ArmorPiece::ALL {
    let key = SkinKey::Leather(piece);
    if looks.picture(key).is_none() {
      let leather = built_in_armour(piece, ArmorMaterial::Leather);
      looks.set(key, pale(&leather));
    }
  }
  looks.set(SkinKey::PaleWings, pale(wings));
  looks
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

/// The armour in the four armour slots, head to feet, where `stack_in`
/// gives the stack of a slot (R164, R537).
fn worn_pieces<'a>(
  content: &Content,
  stack_in: impl Fn(EquipmentSlot) -> Option<&'a ItemStack>,
) -> Vec<WornPiece> {
  [
    EquipmentSlot::Head,
    EquipmentSlot::Chest,
    EquipmentSlot::Legs,
    EquipmentSlot::Feet,
  ]
  .into_iter()
  .filter_map(|slot| WornPiece::of(stack_in(slot)?, content))
  .collect()
}

/// Records worn armour pieces over the boxes `parts` of a model with the
/// armour's pictures (R164, R172, R177, R537). With the boxes comes the pose
/// of the arms of a creature that aims with a bow (R691). `layout` gives the
/// box of each `PART_` index, `stance` the feet, the yaw and the roll, and
/// `scales` the factor the growth of a piece is multiplied by and the
/// height of boots in blocks. `overlay` is blended over every texel.
///
/// A dyed or a trimmed piece is several pictures over the same boxes,
/// each a little larger than the one below it (R565, R566). The shimmer
/// lies over every picture of an enchanted piece, by its place on the box,
/// so it runs on from one picture to the next (R590).
/// Returns the number of triangles recorded.
fn push_armour(
  (batch, models): (&mut FlatBatch, &EntityModel),
  worn: &[WornPiece],
  (parts, pose): (&[Part], Option<ArcherPose>),
  layout: &[usize; 6],
  stance: Stance,
  scales: (f64, f64),
  overlay: Overlay,
) -> u32 {
  let (grow_scale, boot_height) = scales;
  let mut count = 0;
  for piece in worn {
    let boots = matches!(piece.piece, ArmorPiece::Boots);
    for (key, tint, lift) in piece.layers(&models.armour_looks) {
      let fine = models.armour_scale(key);
      let start = batch.mark();
      for &(index, grow) in armour_boxes(piece.piece) {
        let grow = grow * grow_scale;
        let part = layout[index];
        let (aabb, _, pivot, pitch) = parts[part];
        let (feet, yaw, roll) =
          ArcherPose::stance_of(pose, stance, part, pivot);
        let to_world = |p: Vec3| place(feet, yaw, roll, p, pivot, pitch);
        // Boots stand from the feet to the boot height; their growth goes
        // on the sides, not below the feet (R177).
        let (min, max) = if boots {
          let top = aabb.min.y + boot_height;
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
        let ((u, v), size) = texels;
        let texels = ((u * fine, v * fine), size.map(|s| s * fine));
        // A picture over another one stands outside it on every side, the
        // ends of a boot included, so that no two faces share a plane.
        count += push_tinted_faces(
          batch,
          (key, tint, overlay),
          (min, max),
          grow + lift * TEXEL * grow_scale,
          texels,
          to_world,
          light,
        );
      }
      if piece.shimmers {
        batch.shimmer_since(start, fine);
      }
    }
  }
  count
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

/// The placement of a body that the hand on `side` holds as `pose` has it,
/// at the swing `swing`, as a function of the model point (R650). A swing
/// chops and turns it about its own middle, as `held_point` does with an
/// item about the anchor.
///
/// The left hand holds what the right one does seen in a mirror. The body is
/// turned round for it, so that arms on it are not mirrored (R652).
fn held_body(
  cam: &Camera,
  side: MainHand,
  pose: DisplayPose,
  swing: f64,
) -> impl Fn(Vec3) -> Vec3 {
  let (axes, eye, field) = (hand_axes(cam, side), cam.eye, hand_field(cam));
  let middle = pose.translation + SWING_MOVE * swing;
  let turn = DisplayPose {
    translation: Vec3::ZERO,
    ..pose
  };
  let turned = turn.placement();
  let chop = (SWING_CHOP_DEG * swing).to_radians();
  let twist = (SWING_TURN_DEG * swing).to_radians();
  let across = if side == MainHand::Left { -1.0 } else { 1.0 };
  move |p: Vec3| {
    let q = turned(Vec3::new(p.x * across, p.y, p.z));
    let q = rot_y(rot_x(q, chop), twist) + middle;
    hand_to_world(axes, eye, field, q)
  }
}

/// The brightness of a face of a body in the hand on `side`, by its normal
/// in the world (R650). It is taken in the frame of the hand, whose x and y
/// are stretched by the field on their way into the world.
fn held_shade(cam: &Camera, side: MainHand) -> impl Fn(Vec3) -> f32 {
  let ((ahead, right, up), field) = (hand_axes(cam, side), hand_field(cam));
  move |n: Vec3| {
    let (x, y) = (n.dot(right) * field, n.dot(up) * field);
    held_light(Vec3::new(x, y, -n.dot(ahead)).normalized())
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
pub(crate) fn place(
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

/// The feet point from which a model rolled by `roll` radians keeps the
/// middle of a lying body above `feet` (R559).
fn leaning_feet(feet: Vec3, yaw: f64, roll: f64) -> Vec3 {
  let middle = Vec3::new(0.0, LYING_MIDDLE, 0.0);
  let moved = place(Vec3::ZERO, yaw, roll, middle, Vec3::ZERO, 0.0);
  feet + middle - moved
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

/// Records the parts of a mob of kind `skin.0` drawn with its picture
/// `skin.1`, as the faces of each box with their texels (R437, lag stage
/// 16). `stance` is the feet, the yaw, and the roll of the mob. An
/// upright mob whose picture holds its layout takes each box from its
/// own place in the picture (`picture_regions`, R511). Otherwise the
/// picture is laid over every box at the one density of `mob_density`.
/// Each texel takes `overlay` as `draw_parts` blends a colour. With the
/// parts comes the pose of the arms of one that aims with a bow (R691).
/// Returns the number of triangles recorded.
fn draw_skinned_parts(
  batch: &mut FlatBatch,
  skin: (MobKind, &PackImage),
  stance: Stance,
  (parts, pose): (&[Part], Option<ArcherPose>),
  overlay: Overlay,
) -> u32 {
  let (kind, picture) = skin;
  let regions = picture_regions(kind, picture);
  let density = mob_density(picture, parts);
  let mut count = 0;
  for (index, &(aabb, _, pivot, pitch)) in parts.iter().enumerate() {
    let (feet, yaw, roll) =
      ArcherPose::stance_of(pose, stance, index, pivot);
    let to_world = |p: Vec3| place(feet, yaw, roll, p, pivot, pitch);
    let texels = match &regions {
      Some(list) => list[index],
      None => ((0, 0), mob_texels(aabb, density)),
    };
    count += push_faces(
      batch,
      (SkinKey::Mob(kind), overlay),
      (aabb.min, aabb.max),
      0.0,
      texels,
      to_world,
      light,
    );
  }
  count
}

/// The texels per block at which `picture` is read over the boxes `parts`
/// (APPROX, R437).
///
/// A picture `VANILLA_WIDTH` texels wide reads at `VANILLA_DENSITY`, and
/// other widths scale with it. The density drops when the widest cross net
/// of the boxes would leave the picture, so that every face lies inside
/// it. The net of a box is laid as the skin lays a box (`skin_faces`): two
/// boxes wide, `2 * (width + depth)`, and `height + depth` tall.
fn mob_density(picture: &PackImage, parts: &[Part]) -> f64 {
  let (net_w, net_h) =
    parts.iter().fold((0.0_f64, 0.0_f64), |(nw, nh), part| {
      let [w, h, d] = box_size(part.0);
      (nw.max(2.0 * (w + d)), nh.max(h + d))
    });
  let width = f64::from(picture.width());
  let height = f64::from(picture.height());
  (VANILLA_DENSITY * width / VANILLA_WIDTH)
    .min(width / net_w)
    .min(height / net_h)
}

/// The texel size `[width, height, depth]` of the box `aabb` at `density`
/// (APPROX, R437). Each side rounds down, so the net of the box stays
/// inside the picture that `mob_density` fitted.
fn mob_texels(aabb: Aabb, density: f64) -> [u32; 3] {
  box_size(aabb).map(|side| (side * density).floor() as u32)
}

/// The extent of `aabb` in blocks, as `[width, height, depth]` (R437).
fn box_size(aabb: Aabb) -> [f64; 3] {
  let size = aabb.max - aabb.min;
  [size.x, size.y, size.z]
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

/// Whether lit TNT with `fuse` ticks left shows its white flash.
pub(crate) fn tnt_flashes(fuse: i32) -> bool {
  fuse < TNT_FLASH_BELOW && (fuse / TNT_FLASH_STEP) % 2 == 1
}

/// The middle of the arrow `entity` at `partial` of the way to the next
/// tick, and the unit vector it points along.
///
/// A flying arrow points along its velocity. A stuck arrow has none, and
/// its body keeps the direction of its flight (R510). The arrow's point is
/// the middle of its box. A stuck arrow is drawn back from there, so that
/// its tip is in the block and its shaft stands out of it.
pub(crate) fn arrow_pose(entity: &Entity, partial: f32) -> (Vec3, Vec3) {
  let body = &entity.body;
  let v = body.velocity;
  let along = if v.length() > 0.0 {
    v * (1.0 / v.length())
  } else {
    let yaw = f64::from(body.yaw).to_radians();
    let pitch = f64::from(body.pitch).to_radians();
    Vec3::new(
      -yaw.sin() * pitch.cos(),
      -pitch.sin(),
      yaw.cos() * pitch.cos(),
    )
  };
  let aabb = body.aabb();
  let box_half = 0.5 * (aabb.max.y - aabb.min.y);
  let middle = body.lerp_pos(partial) + Vec3::new(0.0, box_half, 0.0);
  let stuck = match &entity.kind {
    EntityKind::Arrow(arrow) => arrow.stuck.is_some(),
    _ => false,
  };
  if stuck {
    (middle - along * ARROW_STUCK_BACK, along)
  } else {
    (middle, along)
  }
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
/// hand and the left arm for a left hand (R211). The arm is the faces of
/// its box with their texels, swung by `angle` about the shoulder (R180).
/// The view's axes turn
/// the right arm inside out, so that arm is reflected across its own box:
/// its outer side then faces the right of the screen, as the player's
/// right arm does. The left hand's axes already mirror its arm, so the
/// left arm is not reflected (own choice, R211). Returns the number of
/// triangles recorded.
fn push_hand_skin(
  batch: &mut FlatBatch,
  cam: &Camera,
  side: MainHand,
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
  let base = push_faces(
    batch,
    (SkinKey::Player, None),
    (ARM_MIN, ARM_MAX),
    0.0,
    (arm.base, arm.size),
    to_world,
    light,
  );
  let outer = push_faces(
    batch,
    (SkinKey::Player, None),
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

/// The boxes of a creature of the look `look` at `scale` of their size,
/// with its legs at `swing` (R571). Their colours are those of the kind.
///
/// # Panics
///
/// When the look has no model.
fn look_parts(look: MobLook, scale: f64, swing: f64) -> Vec<Part> {
  let (_, model) = look
    .model()
    .unwrap_or_else(|| panic!("the look {look:?} has no model"));
  let (body_rgb, _, leg_rgb) = mob_colours(look.kind);
  model
    .iter()
    .zip(pose(&model, scale, swing))
    .map(|(b, (aabb, pivot, pitch))| {
      let colour = if b.is_leg() { leg_rgb } else { body_rgb };
      (aabb, colour, pivot, pitch)
    })
    .collect()
}

/// The nets of the boxes `model`, which are measured for a sheet `units`
/// wide, in the texels of `picture`, or None when the picture does not
/// hold them (R571). A picture `units` wide holds the layout as it is,
/// and one that is a whole number of times as wide holds it that many
/// times larger, as `picture_regions` reads the sheets of R511.
fn sheet_regions(
  model: &[ModelBox],
  units: u32,
  picture: &PackImage,
) -> Option<Vec<Region>> {
  let (width, height) = (picture.width(), picture.height());
  if !width.is_multiple_of(units) {
    return None;
  }
  let scale = width / units;
  let scaled: Vec<Region> = model
    .iter()
    .map(|b| ((b.net.0 * scale, b.net.1 * scale), b.size.map(|s| s * scale)))
    .collect();
  let fits = scaled.iter().all(|&((u, v), [w, h, d])| {
    u + 2 * (w + d) <= width && v + h + d <= height
  });
  fits.then_some(scaled)
}

/// The place of each box of the look `look` in the texels of `picture`,
/// in the order of its boxes, or None when the look has no model or the
/// picture does not hold its layout (R571).
fn look_regions(look: MobLook, picture: &PackImage) -> Option<Vec<Region>> {
  let (units, model) = look.model()?;
  sheet_regions(&model, units, picture)
}

/// Records the parts of a creature of the look `skin.0` drawn with its
/// picture `skin.1`, each box with the texels of its own net (R571).
/// `stance` is the feet, the yaw, and the roll of the creature, and each
/// texel takes `overlay` as `draw_parts` blends a colour. Returns the
/// number of triangles recorded.
///
/// # Panics
///
/// When the picture does not hold the layout of the look, which
/// `EntityModel::set_look_skin` rules out.
fn draw_look_parts(
  batch: &mut FlatBatch,
  skin: (MobLook, &PackImage),
  stance: (Vec3, f64, f64),
  parts: &[Part],
  overlay: Overlay,
) -> u32 {
  let (look, picture) = skin;
  let (feet, yaw, roll) = stance;
  let regions = look_regions(look, picture)
    .expect("a kept picture of a look holds its layout");
  let mut count = 0;
  for (&(aabb, _, pivot, pitch), &texels) in parts.iter().zip(&regions) {
    let to_world = |p: Vec3| place(feet, yaw, roll, p, pivot, pitch);
    count += push_faces(
      batch,
      (SkinKey::Look(look), overlay),
      (aabb.min, aabb.max),
      0.0,
      texels,
      to_world,
      light,
    );
  }
  count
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
  use haiku_content::{ArmorTrim, TrimMaterial, TrimPattern};
  use haiku_core::{EntityId, Rng};
  use haiku_mobs::Mob;
  use haiku_player::{Body, GameMode};
  use haiku_world::World;

  use crate::texture_atlas::TextureAtlas;
  use crate::textured_batch::TexturedBatch;

  use crate::flat_triangle::FlatTriangle;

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

  /// The colours of the triangles of `tris` whose corners all lie on
  /// `plane`.
  fn colours_on(tris: &[FlatTriangle], plane: (Vec3, Vec3)) -> Vec<Rgb> {
    let (origin, normal) = plane;
    let tolerance = 1e-6 * normal.length();
    tris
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
    model.draw_player(&mut batch, &player, (None, None), 0.0, 0.0);
    let drawn = batch.expanded(&model);
    let mean_x = |red: bool| {
      let picked: Vec<f64> = drawn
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
    batch.fill(&mut frame, &preview_camera(), &model);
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
    let drawn =
      model.draw_player(&mut batch, &player, (None, None), 0.0, 0.0);
    assert!(drawn > 0, "the third-person model drew nothing");
    assert!(!batch.faces().is_empty(), "the skin recorded no face");
    // Every texel is red, so no triangle has green or blue light in it.
    for tri in batch.expanded(&model) {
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
    let drawn = batch.expanded(&model);
    let outer = colours_on(&drawn, outer_plane);
    let inner = colours_on(&drawn, inner_plane);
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
    let drawn = batch.expanded(&model);
    let outer = colours_on(&drawn, outer_plane);
    let inner = colours_on(&drawn, inner_plane);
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
    model.draw_player(&mut bare, &player, (None, None), 0.0, 0.0);
    let chest = ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    *player.inventory.slot_mut(37) = Some(ItemStack::of(chest, 1, content));
    let mut worn = FlatBatch::new();
    model.draw_player(&mut worn, &player, (None, None), 0.0, 0.0);
    let worn_tris = worn.expanded(&model);
    let grey = worn_tris
      .iter()
      .filter(|t| t.colour.r == t.colour.g && t.colour.g == t.colour.b)
      .count();
    assert!(grey > 0, "no grey iron triangles on the third-person model");
    assert!(worn_tris.len() > bare.expanded(&model).len());
    let iron = SkinKey::Armour(ArmorPiece::Chestplate, ArmorMaterial::Iron);
    assert!(
      worn.faces().iter().any(|face| face.key == iron),
      "no face reads the iron chestplate's texture"
    );
  }

  #[test]
  fn r558_wings_are_drawn_on_the_back_and_a_glider_lies_flat() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let model = EntityModel::new(content);
    let mut bare = FlatBatch::new();
    model.draw_player(&mut bare, &player, (None, None), 0.0, 0.0);
    let wings = ItemStack::of(ItemKind::Elytra, 1, content);
    *player.inventory.slot_mut(37) = Some(wings);
    let mut worn = FlatBatch::new();
    model.draw_player(&mut worn, &player, (None, None), 0.0, 0.0);
    assert_eq!(bare.faces().len(), 0);
    let faces = worn.faces();
    assert!(faces.len() >= 8, "{} faces", faces.len());
    for face in faces {
      assert_eq!(face.key, SkinKey::Wings);
      // The player looks along +z, so the back is at low z.
      assert!(face.corners.iter().all(|c| c.z < 0.0), "{face:?}");
    }
    let picture = PackImage::new(64, 32, vec![0xFF_00_80_00; 64 * 32]);
    let mut model = EntityModel::new(content);
    model.set_wings(Some(picture));
    assert_eq!(model.skin_texel(SkinKey::Wings, 40, 10), 0xFF_00_80_00);
    player.pose = Pose::Swimming;
    let mut flat = FlatBatch::new();
    model.draw_player(&mut flat, &player, (None, None), 0.0, 0.0);
    let high = flat
      .expanded(&model)
      .iter()
      .flat_map(|t| t.corners)
      .map(|c| c.y)
      .fold(f64::MIN, f64::max);
    assert!(high < 1.0, "a lying player reaches {high} up");
  }

  /// A player at the origin who looks along +z, with a shield in the off
  /// hand (R650).
  fn shield_bearer() -> Player {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    *player.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, content));
    player
  }

  /// What `model` records of `player` in the third person.
  fn third_person(model: &EntityModel, player: &Player) -> FlatBatch {
    let mut batch = FlatBatch::new();
    model.draw_player(&mut batch, player, (None, None), 0.0, 0.0);
    batch
  }

  #[test]
  fn r650_a_shield_hangs_on_the_arm_of_the_other_hand() {
    let content = Content::get();
    let mut player = shield_bearer();
    let mut model = EntityModel::new(content);
    // The body has no skin here, so the faces are those of the shield.
    let left = third_person(&model, &player);
    assert_eq!(left.faces().len(), 5 * 6);
    for face in left.faces() {
      assert_eq!((face.key, face.glint), (SkinKey::Shield, None));
      // The left of one who looks along +z is +x (R178).
      assert!(face.corners.iter().all(|c| c.x > 0.2), "{face:?}");
    }
    let mut preview = FlatBatch::new();
    model.draw_preview(&mut preview, &player, 0.0, 0.0);
    assert_eq!(preview.faces().len(), 5 * 6, "the inventory shows it too");
    // With the main hand on the left the shield is on the right arm.
    model.set_main_hand(MainHand::Left);
    let right = third_person(&model, &player);
    for face in right.faces() {
      assert!(face.corners.iter().all(|c| c.x < -0.2), "{face:?}");
    }
    let lasting = vec![(haiku_content::Enchantment::Unbreaking, 1)];
    let shield = ItemStack::of(ItemKind::Shield, 1, content);
    *player.inventory.hand_mut(Hand::Off) =
      Some(shield.with_enchants(lasting, content));
    let lit = third_person(&model, &player);
    assert!(lit.faces().iter().all(|f| f.glint == Some(1)));
  }

  #[test]
  fn r650_a_raised_shield_comes_before_the_body() {
    let content = Content::get();
    let model = EntityModel::new(content);
    let mut player = shield_bearer();
    let farthest = |batch: &FlatBatch| {
      let corners = batch.faces().iter().flat_map(|f| f.corners);
      corners.map(|c| c.z).fold(f64::MIN, f64::max)
    };
    assert!(farthest(&third_person(&model, &player)) < 0.45, "at rest");
    let mut world = World::new(0, Rng::new(1), content);
    world.insert_chunk(haiku_world::Chunk::new(
      haiku_core::ChunkPos::new(0, 0),
      haiku_core::DimensionHeights::OVERWORLD,
    ));
    let mut blocks = haiku_items::BlockEntities::new();
    let mut rng = Rng::new(2);
    let place = Vec3::new(8.0, 80.0, 8.0);
    player.body.pos = place;
    let hold = haiku_player::PlayerInput {
      use_item: true,
      use_held: true,
      ..haiku_player::PlayerInput::default()
    };
    for _ in 0..4 {
      let mut ctx = haiku_player::PlayerTickContext {
        world: &mut world,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      player.tick(&hold, &mut ctx);
    }
    assert_eq!(player.guard().share(Hand::Off, 0.0), 1.0, "it is up");
    let raised = third_person(&model, &player);
    // The six faces of the plate come first. All of it is before the arm and
    // the body, and it covers the middle of the body.
    let plate = &raised.faces()[..6];
    let corners: Vec<Vec3> =
      plate.iter().flat_map(|f| f.corners).map(|c| c - place).collect();
    assert!(corners.iter().all(|c| c.z > 0.5), "{corners:?}");
    assert!(corners.iter().any(|c| c.x < 0.0), "{corners:?}");
    assert!(corners.iter().any(|c| c.x > 0.3), "{corners:?}");
  }

  #[test]
  fn r650_a_held_shield_is_on_its_side_and_keeps_its_light() {
    let model = EntityModel::new(Content::get());
    let shield = ItemStack::of(ItemKind::Shield, 1, Content::get());
    let faces = |fov: f32, side: MainHand, share: f64| {
      let mut batch = FlatBatch::new();
      let cam = hand_camera(fov);
      let hold = (share, 0.0);
      let drawn = model
        .push_held_shield(&mut batch, &cam, side, hold, 0.0, &shield);
      assert_eq!(drawn, 2 * 5 * 6);
      batch.faces().to_vec()
    };
    let (_, right, _) = view_basis(&hand_camera(70.0));
    for share in [0.0, 0.5, 1.0] {
      let left_hand = faces(70.0, MainHand::Left, share);
      let right_hand = faces(70.0, MainHand::Right, share);
      let side = |f: &crate::skin_face::SkinFace| {
        f.corners.map(|c| c.dot(right))
      };
      assert!(left_hand.iter().flat_map(side).all(|x| x < 0.0));
      assert!(right_hand.iter().flat_map(side).all(|x| x > 0.0));
      // A wide field of view stretches the corners in the world and leaves
      // the shades as they are.
      let wide = faces(110.0, MainHand::Left, share);
      for (narrow, wide) in left_hand.iter().zip(&wide) {
        assert!((narrow.light - wide.light).abs() < 1e-5);
        assert!((0.5..=1.0).contains(&narrow.light));
      }
    }
  }

  /// Whether the texels of `face`, which looks at the viewer, run toward
  /// `right`, the right of the viewer, and not mirrored.
  fn reads(face: &crate::skin_face::SkinFace, right: Vec3) -> bool {
    let [left_end, right_end, _, _] = face.corners;
    (right_end - left_end).dot(right) > 0.0
  }

  #[test]
  fn r652_a_banner_in_either_hand_shows_its_front_unmirrored() {
    use haiku_content::DyeColor;
    let model = EntityModel::new(Content::get());
    let arms = BannerArms::plain(DyeColor::Red);
    let cam = hand_camera(70.0);
    let (ahead, right, up) = view_basis(&cam);
    for (side, sign) in [(MainHand::Right, 1.0), (MainHand::Left, -1.0)] {
      let mut batch = FlatBatch::new();
      model.push_held_banner(&mut batch, &cam, side, arms, 0.0);
      let front = batch
        .faces()
        .iter()
        .find(|f| f.key == SkinKey::Arms && f.rect.2 == 20 && f.rect.0 == 1)
        .expect("the front of the cloth");
      assert!(reads(front, right), "{side:?}");
      for face in batch.faces() {
        for corner in face.corners {
          let d = corner - cam.eye;
          assert!(d.dot(right) * sign > 0.0, "on its side");
          assert!(d.dot(ahead) > 0.1, "before the near plane");
        }
      }
      let high = |f: &crate::skin_face::SkinFace| {
        f.corners.map(|c| (c - cam.eye).dot(up))
      };
      let top = batch.faces().iter().flat_map(high).fold(-9.0, f64::max);
      assert!(top < 0.3, "it leaves the view free: {top}");
    }
  }

  #[test]
  fn r652_the_arms_on_the_shield_of_either_arm_are_not_mirrored() {
    use haiku_content::DyeColor;
    let content = Content::get();
    let mut model = EntityModel::new(content);
    let mut player = shield_bearer();
    let red = BannerArms::plain(DyeColor::Red);
    let shield = ItemStack::of(ItemKind::Shield, 1, content);
    *player.inventory.hand_mut(Hand::Off) =
      Some(shield.with_arms(red, content));
    for main in [MainHand::Right, MainHand::Left] {
      model.set_main_hand(main);
      let batch = third_person(&model, &player);
      // The front of the plate is the first of its faces. Whatever way it
      // looks, its rows run down and its columns to the right of one who
      // looks at it: the two and its normal are a left-handed three.
      let front = batch
        .faces()
        .iter()
        .find(|f| f.key == SkinKey::Arms)
        .expect("the plate has arms");
      let [tl, tr, _, bl] = front.corners;
      let middle = (tl + front.corners[2]) * 0.5;
      let back = batch
        .faces()
        .iter()
        .filter(|f| f.key == SkinKey::Arms)
        .nth(1)
        .expect("the back of the plate");
      let behind = (back.corners[0] + back.corners[2]) * 0.5;
      let out = middle - behind;
      let turn = (tr - tl).cross(bl - tl).dot(out);
      assert!(turn < 0.0, "{main:?}: the arms are mirrored");
    }
  }

  #[test]
  fn r650_the_picture_of_the_shield_can_be_changed() {
    let mut model = EntityModel::new(Content::get());
    let plain = plain_shield();
    let before = model.skin_revision();
    // A sheet twice as fine, with the same shield on it.
    let (w, h) = (plain.width() * 2, plain.height() * 2);
    let texels = (0..w * h)
      .map(|i| plain.texel(i % w / 2, i / w / 2) | 0x01)
      .collect();
    model.set_shield(Some(PackImage::new(w, h, texels)));
    assert_eq!(model.skin_revision(), before + 1);
    assert_eq!(model.skin_size(SkinKey::Shield), (w, h));
    let batch = third_person(&model, &shield_bearer());
    assert_eq!(batch.faces()[0].rect, (2, 2, 24, 44));
    model.set_shield(None);
    let size = (plain.width(), plain.height());
    assert_eq!(model.skin_size(SkinKey::Shield), size);
  }

  #[test]
  fn r590_enchanted_armour_and_wings_shimmer_and_the_body_does_not() {
    use haiku_content::Enchantment;
    let content = Content::get();
    let mut model = EntityModel::new(content);
    model.set_skin(Some(solid_skin([0xE0, 0x10, 0x10])));
    // Wings with two texels to a 16th of a block.
    let sheet = vec![0xFF_40_40_40; 128 * 64];
    model.set_wings(Some(PackImage::new(128, 64, sheet)));
    let one = |kind: ItemKind| ItemStack::of(kind, 1, content);
    let armour =
      |piece| one(ItemKind::Armor(piece, ArmorMaterial::Diamond));
    let helmet = armour(ArmorPiece::Helmet)
      .with_enchants(vec![(Enchantment::Protection, 4)], content);
    let wings = one(ItemKind::Elytra)
      .with_enchants(vec![(Enchantment::Unbreaking, 3)], content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    // Armour slots 36 to 39 hold the head, chest, legs, and feet (R161).
    *player.inventory.slot_mut(36) = Some(helmet);
    *player.inventory.slot_mut(37) = Some(wings);
    *player.inventory.slot_mut(39) = Some(armour(ArmorPiece::Boots));
    let mut world = FlatBatch::new();
    model.draw_player(&mut world, &player, (None, None), 0.0, 0.0);
    let mut preview = FlatBatch::new();
    model.draw_preview(&mut preview, &player, 0.0, 0.0);
    for batch in [world, preview] {
      let (mut worn, mut flying, mut plain) = (0, 0, 0);
      for face in batch.faces() {
        let wanted = match face.key {
          SkinKey::Armour(ArmorPiece::Helmet, _) => {
            worn += 1;
            Some(1)
          }
          SkinKey::Wings => {
            flying += 1;
            Some(2)
          }
          _ => {
            plain += 1;
            None
          }
        };
        assert_eq!(face.glint, wanted, "{:?}", face.key);
      }
      // One box of the helmet, two wings, and the skin with the boots.
      assert_eq!((worn, flying), (6, 12));
      assert!(plain > 0, "the skin and the boots");
    }
  }

  #[test]
  fn r590_the_shimmer_lies_over_every_picture_of_a_piece() {
    use haiku_content::Enchantment;
    let content = Content::get();
    let model = EntityModel::new(content);
    let kind = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather);
    let boots = ItemStack::of(kind, 1, content)
      .with_dyed(Rgb::from_hex(0x3C_44_AA), content)
      .with_enchants(vec![(Enchantment::FeatherFalling, 1)], content);
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    *player.inventory.slot_mut(39) = Some(boots);
    let mut batch = FlatBatch::new();
    model.draw_player(&mut batch, &player, (None, None), 0.0, 0.0);
    // Without a skin and a pack the leather is all that has a picture.
    assert_eq!(batch.faces().len(), 12, "two boots");
    for face in batch.faces() {
      assert_eq!(face.key, SkinKey::Leather(ArmorPiece::Boots));
      assert_eq!(face.glint, Some(1));
      assert_eq!(face.tint, Some(Rgb::from_hex(0x3C_44_AA)));
    }
  }

  #[test]
  fn r559_a_roll_to_the_left_lowers_the_left_side_about_the_middle() {
    let feet = Vec3::new(3.0, 70.0, 5.0);
    let (yaw, roll) = (0.7, -0.5);
    let stand = leaning_feet(feet, yaw, roll);
    let at = |x: f64| {
      let p = Vec3::new(x, LYING_MIDDLE, 0.0);
      place(stand, yaw, roll, p, Vec3::ZERO, 0.0)
    };
    let middle = feet + Vec3::new(0.0, LYING_MIDDLE, 0.0);
    assert!((at(0.0) - middle).length() < 1e-9, "the middle stays");
    // Model +X is the player's left (R178).
    assert!(at(1.0).y < middle.y - 0.4 && at(-1.0).y > middle.y + 0.4);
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

  /// A picture of `width` by `height` texels, all opaque of colour `rgb`.
  fn solid_image(width: u32, height: u32, rgb: u32) -> PackImage {
    let texels = vec![0xFF_00_00_00 | rgb; (width * height) as usize];
    PackImage::new(width, height, texels)
  }

  /// A mob of `kind` at the origin, standing still, with no hurt.
  fn mob_entity(kind: MobKind) -> Entity {
    let content = Content::get();
    let mut rng = Rng::new(1);
    let mob = Mob::new(kind, content, &mut rng);
    let params = Mob::body_params(content.mob(kind), mob.is_baby());
    let body = Body::new(Vec3::ZERO, params);
    Entity {
      id: EntityId(1),
      body,
      kind: EntityKind::Mob(mob),
      age: 0,
    }
  }

  /// The colour of every triangle `model` records for `entity`.
  fn drawn_colours(model: &EntityModel, entity: &Entity) -> Vec<Rgb> {
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, entity, 0.0);
    batch.expanded(model).iter().map(|t| t.colour).collect()
  }

  #[test]
  fn r437_a_pig_box_face_has_uvs_inside_its_skin() {
    let def = Content::get().mob(MobKind::Pig);
    let parts = mob_parts(MobKind::Pig, (def.height, def.height), 0.0);
    for (width, height) in [(64, 32), (128, 128)] {
      let picture = solid_image(width, height, 0);
      let density = mob_density(&picture, &parts);
      let mut batch = FlatBatch::new();
      for (aabb, _, _, _) in &parts {
        push_faces(
          &mut batch,
          (SkinKey::Mob(MobKind::Pig), None),
          (aabb.min, aabb.max),
          0.0,
          ((0, 0), mob_texels(*aabb, density)),
          |p| p,
          |_| 1.0,
        );
      }
      assert!(!batch.faces().is_empty(), "the pig reads no face");
      for face in batch.faces() {
        let (u, v, w, h) = face.rect;
        assert!(
          u + w <= width && v + h <= height,
          "the texels {:?} leave a {width} by {height} picture",
          face.rect
        );
      }
    }
  }

  #[test]
  fn r437_every_mob_box_net_fits_a_64_texel_picture() {
    let picture = solid_image(64, 32, 0);
    for kind in MobKind::ALL {
      let def = Content::get().mob(kind);
      let parts = mob_parts(kind, (def.height, def.height), 0.0);
      let density = mob_density(&picture, &parts);
      for (aabb, _, _, _) in parts {
        let [w, h, d] = mob_texels(aabb, density);
        assert!(
          2 * (w + d) <= 64 && h + d <= 32,
          "{kind:?} has a net of {w} by {h} by {d} texels"
        );
      }
    }
  }

  #[test]
  fn r437_a_mob_without_a_skin_draws_its_colour() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Pig));
    assert!(!colours.is_empty(), "the pig drew nothing");
    // The pig's pinks have equal green and blue, with red above both.
    assert!(
      colours.iter().all(|c| c.r > c.g && c.g == c.b),
      "a pig without a skin is not its pink"
    );
  }

  #[test]
  fn r444_a_llama_without_a_skin_draws_its_cream_palette() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Llama));
    assert!(!colours.is_empty(), "the llama drew nothing");
    assert!(
      colours.iter().all(|c| c.r > c.g && c.g > c.b),
      "a llama without a skin is not its cream"
    );
  }

  #[test]
  fn r445_a_camel_without_a_skin_draws_its_sand_palette() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Camel));
    assert!(!colours.is_empty(), "the camel drew nothing");
    assert!(
      colours.iter().all(|c| c.r > c.g && c.g > c.b),
      "a camel without a skin is not its sand tan"
    );
  }

  #[test]
  fn r437_a_mob_with_a_skin_draws_the_skin() {
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Pig, Some(solid_image(64, 32, 0x10_C0_30)));
    let colours = drawn_colours(&model, &mob_entity(MobKind::Pig));
    assert!(!colours.is_empty(), "the pig drew nothing");
    assert!(
      colours.iter().all(|c| c.g > c.r && c.g > c.b),
      "a pig with a skin is not the skin's green"
    );
  }

  #[test]
  fn r437_the_hurt_overlay_applies_to_a_textured_mob() {
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Pig, Some(solid_image(64, 32, 0xFF_FF_FF)));
    let mut entity = mob_entity(MobKind::Pig);
    let plain = drawn_colours(&model, &entity);
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.damage_window.hurt_flash = 5;
    }
    let hurt = drawn_colours(&model, &entity);
    assert!(!plain.is_empty(), "the pig drew nothing");
    assert!(
      plain.iter().all(|c| c.r == c.g && c.g == c.b),
      "a white skin is not grey"
    );
    assert!(
      !hurt.is_empty() && hurt.iter().all(|c| c.r > c.g && c.r > c.b),
      "the hurt pig is not red"
    );
  }

  #[test]
  fn r440_a_rabbit_has_a_fawn_no_other_kind_shares() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Rabbit));
    assert!(!colours.is_empty(), "the rabbit drew nothing");
    let fawn = mob_colours(MobKind::Rabbit).0;
    for kind in MobKind::ALL {
      if kind != MobKind::Rabbit {
        assert_ne!(mob_colours(kind).0, fawn, "{kind:?} shares the fawn");
      }
    }
  }

  #[test]
  fn r441_a_fox_has_a_rust_coat_no_other_kind_shares() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Fox));
    assert!(!colours.is_empty(), "the fox drew nothing");
    let rust = mob_colours(MobKind::Fox).0;
    for kind in MobKind::ALL {
      if kind != MobKind::Fox {
        assert_ne!(mob_colours(kind).0, rust, "{kind:?} shares the rust");
      }
    }
  }

  #[test]
  fn four_creatures_wither_skeleton_has_the_skeleton_palette() {
    // APPROX: the wither skeleton reuses the skeleton's colours, since the
    // four-creatures spec 8.1 gives no model of its own.
    let wither = mob_colours(MobKind::WitherSkeleton);
    assert_eq!(wither, mob_colours(MobKind::Skeleton));
  }

  #[test]
  fn four_creatures_wither_skeleton_is_drawn_taller_than_a_skeleton() {
    // 2.4 blocks against the skeleton's 1.99 (four-creatures spec 8.1).
    let model = EntityModel::new(Content::get());
    let wither = mob_entity(MobKind::WitherSkeleton);
    let skeleton = mob_entity(MobKind::Skeleton);
    let tall = drawn_height(&model, &wither);
    assert!(tall > drawn_height(&model, &skeleton), "{tall} is too low");
  }

  /// The number of triangles `model` records for `entity`.
  fn drawn_count(model: &EntityModel, entity: &Entity) -> usize {
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, entity, 0.0);
    batch.expanded(model).len()
  }

  /// The vertical extent, in blocks, of everything `model` records for
  /// `entity` standing still.
  fn drawn_height(model: &EntityModel, entity: &Entity) -> f64 {
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, entity, 0.0);
    let drawn = batch.expanded(model);
    let ys = drawn.iter().flat_map(|t| t.corners.map(|c| c.y));
    let (low, high) = ys.fold((f64::MAX, f64::MIN), |(lo, hi), y| {
      (lo.min(y), hi.max(y))
    });
    high - low
  }

  #[test]
  fn r448_a_baby_horse_is_drawn_at_seven_tenths() {
    let model = EntityModel::new(Content::get());
    let grown = mob_entity(MobKind::Horse);
    let mut baby = mob_entity(MobKind::Horse);
    if let EntityKind::Mob(mob) = &mut baby.kind {
      mob.growth = -24_000;
    }
    let grown_h = drawn_height(&model, &grown);
    let baby_h = drawn_height(&model, &baby);
    assert!(grown_h > 0.0, "the grown horse drew nothing");
    assert!(
      (baby_h - 0.7 * grown_h).abs() < 1e-9,
      "the baby horse is {baby_h} tall, not 0.7 of {grown_h}"
    );
  }

  #[test]
  fn r557_a_grown_horse_stands_a_head_above_its_back() {
    // The old model was the box of the roster, 1.6 blocks high in all.
    let model = EntityModel::new(Content::get());
    let def = Content::get().mob(MobKind::Horse);
    let drawn = drawn_height(&model, &mob_entity(MobKind::Horse));
    assert!(
      drawn > 1.2 * def.height && drawn < 1.5 * def.height,
      "the grown horse is {drawn} tall over a box of {}",
      def.height
    );
  }

  #[test]
  fn r448_every_baby_is_drawn_smaller_than_its_grown_form() {
    let model = EntityModel::new(Content::get());
    for kind in MobKind::ALL {
      // A zombie may roll a baby (Spec 5.1), so the grown form is set.
      let mut grown = mob_entity(kind);
      if let EntityKind::Mob(mob) = &mut grown.kind {
        mob.growth = 0;
      }
      let mut baby = mob_entity(kind);
      if let EntityKind::Mob(mob) = &mut baby.kind {
        mob.growth = -24_000;
      }
      let grown_h = drawn_height(&model, &grown);
      let baby_h = drawn_height(&model, &baby);
      assert!(
        baby_h > 0.0 && baby_h < grown_h,
        "a baby {kind:?} is {baby_h} tall, grown {grown_h}"
      );
    }
  }

  #[test]
  fn r442_an_armadillo_has_a_grey_brown_coat_no_other_kind_shares() {
    let model = EntityModel::new(Content::get());
    let colours = drawn_colours(&model, &mob_entity(MobKind::Armadillo));
    assert!(!colours.is_empty(), "the armadillo drew nothing");
    let coat = mob_colours(MobKind::Armadillo).0;
    for kind in MobKind::ALL {
      if kind != MobKind::Armadillo {
        assert_ne!(mob_colours(kind).0, coat, "{kind:?} shares the coat");
      }
    }
  }

  #[test]
  fn r448_a_mob_in_love_emits_a_heart_every_interval() {
    // Over 200 ticks of age each heart is born once, one per interval.
    let mut births: Vec<u32> = Vec::new();
    for age in 0..200 {
      for born in love_hearts(true, age) {
        if !births.contains(&born) {
          births.push(born);
        }
      }
    }
    assert_eq!(births.len(), (200 / HEART_INTERVAL) as usize);
    assert!(births.iter().all(|b| b.is_multiple_of(HEART_INTERVAL)));
    // A heart rises for the life, so this many hearts show at one age.
    let showing = love_hearts(true, 100).len();
    assert_eq!(showing, (HEART_LIFE / HEART_INTERVAL) as usize);
  }

  #[test]
  fn r448_no_heart_is_emitted_without_love() {
    for age in 0..200 {
      assert!(love_hearts(false, age).is_empty(), "age {age}");
    }
  }

  #[test]
  fn r448_hearts_are_drawn_only_for_a_mob_in_love() {
    let model = EntityModel::new(Content::get());
    let mut entity = mob_entity(MobKind::Cow);
    entity.age = 100;
    let plain = drawn_count(&model, &entity);
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.love_ticks = 600;
    }
    // A heart is a cube of 12 triangles.
    let hearts = love_hearts(true, 100).len();
    assert_eq!(drawn_count(&model, &entity), plain + 12 * hearts);
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.love_ticks = 0;
    }
    assert_eq!(drawn_count(&model, &entity), plain);
  }

  /// A camera at the origin that looks along +Z with a 70 degree field,
  /// the field the hand is fitted to, so the hand frame is not scaled.
  fn r504_camera() -> Camera {
    Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 70.0,
      near: 0.05,
      far: 100.0,
    }
  }

  #[test]
  fn r504_a_zero_shift_keeps_the_camera() {
    let model = EntityModel::new(Content::get());
    let cam = r504_camera();
    for side in [MainHand::Right, MainHand::Left] {
      assert_eq!(model.held_camera(&cam, side, Vec3::ZERO), cam);
    }
  }

  #[test]
  fn r504_a_shift_toward_the_middle_mirrors_with_the_hand() {
    // At yaw 0 the right of the screen is world -x. A negative hand x is
    // toward the middle: world +x for the right hand, -x for the left.
    let model = EntityModel::new(Content::get());
    let cam = r504_camera();
    let shift = Vec3::new(-0.4, 0.0, 0.0);
    let right = model.held_camera(&cam, MainHand::Right, shift);
    let left = model.held_camera(&cam, MainHand::Left, shift);
    assert!((right.eye.x - 0.4).abs() < 1e-9, "{:?}", right.eye);
    assert!((left.eye.x + 0.4).abs() < 1e-9, "{:?}", left.eye);
    assert!(right.eye.y.abs() < 1e-9 && right.eye.z.abs() < 1e-9);
  }

  #[test]
  fn r504_a_shift_moves_a_held_item_by_the_same_amount() {
    // The item drawn from the shifted camera is the item drawn from the
    // camera itself, moved up by the shift and toward the viewer.
    let model = EntityModel::new(Content::get());
    let cam = r504_camera();
    let shift = Vec3::new(0.0, 0.25, 0.1);
    let moved = model.held_camera(&cam, MainHand::Right, shift);
    // Up is world +y, and toward the viewer is against the look, world -z.
    assert!((moved.eye.y - 0.25).abs() < 1e-9, "{:?}", moved.eye);
    assert!((moved.eye.z + 0.1).abs() < 1e-9, "{:?}", moved.eye);
    let boxes = [Aabb::new(Vec3::ZERO, Vec3::new(1.0, 1.0, 1.0))];
    let mut rest = TexturedBatch::new();
    let hand = (MainHand::Right, 0.0);
    let light = (15.0, 15.0);
    model.push_held_boxes(&mut rest, &cam, &boxes, [0; 6], light, hand);
    let mut raised = TexturedBatch::new();
    model.push_held_boxes(&mut raised, &moved, &boxes, [0; 6], light, hand);
    assert_eq!(rest.triangles().len(), raised.triangles().len());
    for (a, b) in rest.triangles().iter().zip(raised.triangles()) {
      for (p, q) in a.corners.iter().zip(b.corners) {
        let delta = q - *p;
        assert!((delta - (moved.eye - cam.eye)).length() < 1e-9);
      }
    }
  }

  #[test]
  fn lag16b_a_new_picture_raises_the_skin_revision() {
    // The GPU rebuilds its skin sheet only when this count moves.
    let mut model = EntityModel::new(Content::get());
    let start = model.skin_revision();
    model.set_skin(Some(solid_skin([1, 2, 3])));
    let skinned = model.skin_revision();
    assert!(skinned > start, "a new player skin left the revision");
    model.set_mob_skin(MobKind::Pig, Some(solid_image(64, 32, 0x10_20_30)));
    let pictured = model.skin_revision();
    assert!(pictured > skinned, "a new mob picture left the revision");
    model.set_mob_skin(MobKind::Pig, None);
    assert!(model.skin_revision() > pictured, "a removed picture");
  }

  #[test]
  fn lag16b_the_keys_name_every_picture_the_models_hold() {
    let mut model = EntityModel::new(Content::get());
    let armour = ArmorPiece::ALL.len() * ArmorMaterial::ALL.len();
    // R558: the wings always have a picture, as the armour does. So do
    // the leather of each piece and the wings that a dye colours (R565),
    // all that belongs to the story of the dragon (R641), the shield
    // (R650), and the wood and the page of the banners (R652).
    let carried = 1 + 1 + 2 + FIGHT.len();
    let first = armour + carried + ArmorPiece::ALL.len() + 1;
    assert_eq!(model.skin_keys().len(), first, "worn things only at first");
    model.set_skin(Some(solid_skin([1, 2, 3])));
    model.set_mob_skin(MobKind::Pig, Some(solid_image(64, 32, 0)));
    let keys = model.skin_keys();
    assert_eq!(keys.len(), first + 2);
    assert_eq!(keys[0], SkinKey::Player);
    assert_eq!(keys[keys.len() - 1], SkinKey::Mob(MobKind::Pig));
    assert_eq!(model.skin_size(SkinKey::Mob(MobKind::Pig)), (64, 32));
    assert_eq!(model.skin_size(SkinKey::Player), (SKIN_SIDE, SKIN_SIDE));
    for key in keys {
      // Every key reads a texel, so the sheet can copy every picture.
      model.skin_texel(key, 0, 0);
    }
  }

  /// The lowest and the highest point of the box of `part` along y.
  fn span_y(part: &Part) -> (f64, f64) {
    (part.0.min.y, part.0.max.y)
  }

  #[test]
  fn r511_an_upright_mob_carries_its_head_on_top_of_its_body() {
    // The owner saw the old head, stuck on the front of the chest, as
    // stairs on the forehead. The head now stands on the body, centred.
    for kind in [MobKind::Zombie, MobKind::Skeleton, MobKind::WitherSkeleton]
    {
      let def = Content::get().mob(kind);
      let parts = mob_parts(kind, (def.height, def.height), 0.0);
      assert_eq!(parts.len(), 6, "{kind:?}: two legs, body, head, two arms");
      let (body, head) = (&parts[2], &parts[3]);
      assert!((span_y(head).0 - span_y(body).1).abs() < 1e-9, "{kind:?}");
      assert!((span_y(head).1 - def.height).abs() < 1e-9, "{kind:?}");
      let middle = (head.0.min + head.0.max) * 0.5;
      assert!(middle.x.abs() < 1e-9 && middle.z.abs() < 1e-9, "{kind:?}");
      // The legs carry the body: they end where it begins.
      for leg in &parts[0..2] {
        assert_eq!(span_y(leg).0, 0.0);
        assert!((span_y(leg).1 - span_y(body).0).abs() < 1e-9);
      }
    }
  }

  /// The highest point `model` records for `entity`.
  fn top_of(model: &EntityModel, entity: &Entity) -> f64 {
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, entity, 0.0);
    batch
      .expanded(model)
      .iter()
      .flat_map(|tri| tri.corners)
      .map(|corner| corner.y)
      .fold(f64::MIN, f64::max)
  }

  #[test]
  fn r530_a_creeper_swells_with_its_fuse_and_other_mobs_do_not() {
    let model = EntityModel::new(Content::get());
    let content = Content::get();
    let fuse = 30;
    let mut creeper = mob_entity(MobKind::Creeper);
    let rest = top_of(&model, &creeper);
    let mut tops = Vec::new();
    for swell in [0, fuse / 2, fuse] {
      if let EntityKind::Mob(mob) = &mut creeper.kind {
        mob.swell = swell;
      }
      tops.push(top_of(&model, &creeper));
    }
    assert!((tops[0] - rest).abs() < 1e-9, "no fuse, no swelling");
    assert!(tops[1] > tops[0] + 1e-6, "half the fuse swells it");
    assert!(tops[2] > tops[1] + 1e-6, "the full fuse swells it more");
    let ratio = tops[2] / rest;
    assert!((ratio - 1.0 - SWELL_GROWTH).abs() < 1e-6, "ratio {ratio}");
    let mut zombie = mob_entity(MobKind::Zombie);
    let calm = top_of(&model, &zombie);
    if let EntityKind::Mob(mob) = &mut zombie.kind {
      mob.swell = fuse;
      assert_eq!(mob.swell_factor(content), 0.0, "a zombie has no fuse");
    }
    assert_eq!(top_of(&model, &zombie), calm);
  }

  #[test]
  fn r511_a_skeleton_has_thinner_limbs_than_a_zombie() {
    let width = |kind: MobKind| {
      let def = Content::get().mob(kind);
      let parts = mob_parts(kind, (def.height, def.height), 0.0);
      let leg = parts[0].0;
      (leg.max.x - leg.min.x) / def.height
    };
    assert!(width(MobKind::Skeleton) < 0.6 * width(MobKind::Zombie));
  }

  #[test]
  fn r511_a_zombie_holds_its_arms_ahead_and_a_skeleton_lets_them_hang() {
    // Forward is +z in the model. The far end of a zombie's arm lies
    // well ahead of its body, and a skeleton's arm stays beside it.
    let reach = |kind: MobKind| {
      let model = EntityModel::new(Content::get());
      let mut batch = FlatBatch::new();
      let mut entity = mob_entity(kind);
      entity.body.yaw = 0.0;
      entity.body.prev_yaw = 0.0;
      model.draw_entity(&mut batch, &entity, 0.0);
      let drawn = batch.expanded(&model);
      drawn
        .iter()
        .flat_map(|t| t.corners.map(|c| c.z))
        .fold(f64::MIN, f64::max)
    };
    assert!(reach(MobKind::Zombie) > 0.6, "{}", reach(MobKind::Zombie));
    assert!(reach(MobKind::Skeleton) < 0.3, "{}", reach(MobKind::Skeleton));
  }

  #[test]
  fn r511_a_creeper_stands_on_four_legs_with_its_head_on_top() {
    let def = Content::get().mob(MobKind::Creeper);
    let parts = mob_parts(MobKind::Creeper, (def.height, def.height), 0.0);
    assert_eq!(parts.len(), 6, "four legs, body, head");
    let (body, head) = (&parts[4], &parts[5]);
    assert!((span_y(head).0 - span_y(body).1).abs() < 1e-9);
    assert!((span_y(head).1 - def.height).abs() < 1e-9);
    for leg in &parts[0..4] {
      assert_eq!(span_y(leg).0, 0.0);
      assert!((span_y(leg).1 - span_y(body).0).abs() < 1e-9);
    }
    // Two legs stand ahead of the body and two behind it.
    let ahead = parts[0..4].iter().filter(|p| p.0.min.z > 0.0).count();
    assert_eq!(ahead, 2);
  }

  #[test]
  fn r511_an_animal_keeps_its_four_legged_body() {
    let def = Content::get().mob(MobKind::Pig);
    let parts = mob_parts(MobKind::Pig, (def.height, def.height), 0.0);
    assert_eq!(parts.len(), 7, "four legs, body, head, snout (R557)");
    // The head of an animal is at the front of its body.
    assert!(parts[5].0.min.z > 0.0);
  }

  #[test]
  fn r511_each_box_of_an_upright_mob_has_its_own_place_in_the_picture() {
    // The pack's zombie picture is 128 by 128 and its skeleton and
    // creeper pictures 128 by 64: the layout of 64 texels, twice as fine.
    let cases = [
      (MobKind::Zombie, 128, 128),
      (MobKind::Skeleton, 128, 64),
      (MobKind::WitherSkeleton, 128, 64),
      (MobKind::Creeper, 128, 64),
      (MobKind::Zombie, 64, 64),
      (MobKind::Skeleton, 64, 32),
    ];
    for (kind, width, height) in cases {
      let picture = solid_image(width, height, 0);
      let regions = picture_regions(kind, &picture)
        .unwrap_or_else(|| panic!("{kind:?} at {width} by {height}"));
      let def = Content::get().mob(kind);
      let parts = mob_parts(kind, (def.height, def.height), 0.0);
      assert_eq!(regions.len(), parts.len(), "{kind:?}");
      let scale = width / 64;
      // The head's net starts at the corner, and its side is 8 units.
      // The head is the last box of a creeper, and the fourth of the
      // others.
      let head_index = if kind == MobKind::Creeper { 5 } else { 3 };
      let head = regions[head_index];
      assert_eq!(head, ((0, 0), [8 * scale; 3]), "{kind:?}");
    }
  }

  #[test]
  fn r511_a_picture_of_another_shape_is_laid_by_density_as_before() {
    // 100 is not a whole number of layouts, and a 64 by 16 picture is
    // too short for the body. Both fall back to the density rule.
    for (width, height) in [(100, 50), (64, 16)] {
      let picture = solid_image(width, height, 0);
      assert_eq!(picture_regions(MobKind::Zombie, &picture), None);
    }
    // A fox's sheet is 48 units wide, so one of 64 is no sheet of it
    // (R557).
    let picture = solid_image(64, 32, 0);
    assert_eq!(picture_regions(MobKind::Fox, &picture), None);
    let picture = solid_image(96, 64, 0);
    assert!(picture_regions(MobKind::Fox, &picture).is_some());
  }

  #[test]
  fn r511_the_faces_of_a_pictured_skeleton_stay_inside_its_picture() {
    for (kind, width, height) in [
      (MobKind::Skeleton, 128, 64),
      (MobKind::Zombie, 128, 128),
      (MobKind::Creeper, 128, 64),
      (MobKind::Skeleton, 100, 50),
    ] {
      let mut model = EntityModel::new(Content::get());
      model.set_mob_skin(kind, Some(solid_image(width, height, 0x80_80_80)));
      let mut batch = FlatBatch::new();
      model.draw_entity(&mut batch, &mob_entity(kind), 0.0);
      assert!(!batch.faces().is_empty(), "{kind:?} recorded no face");
      for face in batch.faces() {
        let (u, v, w, h) = face.rect;
        assert!(
          u + w <= width && v + h <= height,
          "{kind:?}: the texels {:?} leave the picture",
          face.rect
        );
      }
    }
  }

  #[test]
  fn r510_a_stuck_arrow_keeps_the_direction_of_its_flight() {
    // A stuck arrow has no velocity. It is drawn along the direction its
    // body kept, here straight down, and not flat along +z.
    let model = EntityModel::new(Content::get());
    let params = haiku_mobs::Arrow::body_params();
    let mut body = Body::new(Vec3::new(0.5, 64.0, 0.5), params);
    body.velocity = Vec3::ZERO;
    body.yaw = 0.0;
    body.pitch = 90.0;
    let mut arrow = haiku_mobs::Arrow::new(None, false, false, true, false);
    arrow.stuck = Some(haiku_core::BlockPos::new(0, 63, 0));
    let entity = Entity {
      id: EntityId(1),
      body,
      kind: EntityKind::Arrow(arrow),
      age: 0,
    };
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, &entity, 0.0);
    let ys: Vec<f64> = batch
      .triangles()
      .iter()
      .flat_map(|t| t.corners.map(|c| c.y))
      .collect();
    let low = ys.iter().copied().fold(f64::MAX, f64::min);
    let high = ys.iter().copied().fold(f64::MIN, f64::max);
    assert!(high - low > 0.5, "the arrow lies flat: {low} to {high}");
    let zs: Vec<f64> = batch
      .triangles()
      .iter()
      .flat_map(|t| t.corners.map(|c| c.z))
      .collect();
    let depth = zs.iter().copied().fold(f64::MIN, f64::max)
      - zs.iter().copied().fold(f64::MAX, f64::min);
    assert!(depth < 0.2, "the arrow reaches {depth} along z");
    // The tip is under the point it hit (the middle of its box), and
    // most of the shaft is above it.
    let hit = 64.0 + 0.25;
    assert!(low < hit && high > hit + 0.3, "{low} to {high}");
  }

  /// The zombie of `mob_entity`, with `slot` set to `kind` (R537).
  fn with_gear(
    mut entity: Entity,
    gear: &[(EquipmentSlot, ItemKind)],
  ) -> Entity {
    let content = Content::get();
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.clear_equipment();
      for &(slot, kind) in gear {
        mob.equip(slot, Some(ItemStack::of(kind, 1, content)), content);
      }
    }
    entity
  }

  /// The skin faces `model` records for `entity`, by key (R537).
  fn faces_of(
    model: &EntityModel,
    entity: &Entity,
    key: SkinKey,
  ) -> Vec<crate::skin_face::SkinFace> {
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, entity, 0.0);
    batch.faces().iter().filter(|f| f.key == key).copied().collect()
  }

  fn armour(piece: ArmorPiece) -> ItemKind {
    ItemKind::Armor(piece, ArmorMaterial::Iron)
  }

  #[test]
  fn r537_a_creature_with_no_gear_records_no_armour_and_holds_nothing() {
    let model = EntityModel::new(Content::get());
    let bare = with_gear(mob_entity(MobKind::Zombie), &[]);
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, &bare, 0.0);
    assert!(batch.faces().is_empty(), "no armour faces");
    let triangles = batch.triangles().len();
    assert_eq!(triangles, 6 * 12, "six boxes of twelve triangles");
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let atlas = TextureAtlas::build(Content::get());
    let world = World::new(0, Rng::new(1), Content::get());
    let held = model.push_mob_held(
      (&mut textured, &mut flat),
      &bare,
      0.0,
      (&atlas, &world),
    );
    assert_eq!(held, 0);
    assert!(textured.triangles().is_empty() && flat.triangles().is_empty());
  }

  #[test]
  fn r537_a_helmet_covers_the_head_of_a_zombie() {
    let model = EntityModel::new(Content::get());
    let head = with_gear(
      mob_entity(MobKind::Zombie),
      &[(EquipmentSlot::Head, armour(ArmorPiece::Helmet))],
    );
    let key = SkinKey::Armour(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let faces = faces_of(&model, &head, key);
    assert_eq!(faces.len(), 6, "one box of six faces");
    // The helmet stands over the head: its lowest corner is the head's
    // bottom less the growth, and its top is above the zombie's height.
    let def = Content::get().mob(MobKind::Zombie);
    let unit = def.height / BIPED_UNITS;
    let ys: Vec<f64> =
      faces.iter().flat_map(|f| f.corners.map(|c| c.y)).collect();
    let low = ys.iter().copied().fold(f64::MAX, f64::min);
    let high = ys.iter().copied().fold(f64::MIN, f64::max);
    let grow = ARMOUR_GROW * unit / TEXEL;
    assert!((low - (24.0 * unit - grow)).abs() < 1e-9, "{low}");
    assert!((high - (def.height + grow)).abs() < 1e-9, "{high}");
    // Nothing else of the zombie is covered.
    for piece in [
      ArmorPiece::Chestplate,
      ArmorPiece::Leggings,
      ArmorPiece::Boots,
    ] {
      let other = SkinKey::Armour(piece, ArmorMaterial::Iron);
      assert!(faces_of(&model, &head, other).is_empty());
    }
  }

  #[test]
  fn r537_every_piece_covers_the_boxes_the_players_does() {
    let model = EntityModel::new(Content::get());
    let slots = [
      (EquipmentSlot::Head, ArmorPiece::Helmet, 6),
      (EquipmentSlot::Chest, ArmorPiece::Chestplate, 18),
      (EquipmentSlot::Legs, ArmorPiece::Leggings, 12),
      (EquipmentSlot::Feet, ArmorPiece::Boots, 12),
    ];
    for (slot, piece, faces) in slots {
      let zombie =
        with_gear(mob_entity(MobKind::Zombie), &[(slot, armour(piece))]);
      let key = SkinKey::Armour(piece, ArmorMaterial::Iron);
      assert_eq!(faces_of(&model, &zombie, key).len(), faces, "{piece:?}");
    }
    // The boots stand no higher than four of the creature's texels.
    let boots = with_gear(
      mob_entity(MobKind::Zombie),
      &[(EquipmentSlot::Feet, armour(ArmorPiece::Boots))],
    );
    let key = SkinKey::Armour(ArmorPiece::Boots, ArmorMaterial::Iron);
    let unit = Content::get().mob(MobKind::Zombie).height / BIPED_UNITS;
    for face in faces_of(&model, &boots, key) {
      for c in face.corners {
        assert!(c.y <= 4.0 * unit + 1e-9, "a boot reaches {}", c.y);
      }
    }
  }

  #[test]
  fn r537_a_skeleton_and_a_wither_skeleton_wear_armour_too() {
    let model = EntityModel::new(Content::get());
    for kind in [MobKind::Skeleton, MobKind::WitherSkeleton] {
      let creature = with_gear(
        mob_entity(kind),
        &[(EquipmentSlot::Head, armour(ArmorPiece::Helmet))],
      );
      let key = SkinKey::Armour(ArmorPiece::Helmet, ArmorMaterial::Iron);
      assert_eq!(faces_of(&model, &creature, key).len(), 6, "{kind:?}");
    }
  }

  #[test]
  fn r537_armour_takes_the_hurt_overlay_with_the_body() {
    let model = EntityModel::new(Content::get());
    let mut zombie = with_gear(
      mob_entity(MobKind::Zombie),
      &[(EquipmentSlot::Head, armour(ArmorPiece::Helmet))],
    );
    let key = SkinKey::Armour(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let calm = faces_of(&model, &zombie, key);
    assert!(calm.iter().all(|f| f.overlay.is_none()));
    if let EntityKind::Mob(mob) = &mut zombie.kind {
      mob.damage_window.hurt_flash = 5;
    }
    let hurt = faces_of(&model, &zombie, key);
    assert!(hurt.iter().all(|f| f.overlay.is_some()));
  }

  #[test]
  fn r537_the_main_hand_is_the_right_arm_or_the_left_for_a_left_hander() {
    let model = EntityModel::new(Content::get());
    let sword = (
      EquipmentSlot::Mainhand,
      ItemKind::Tool(
        haiku_content::ToolKind::Sword,
        haiku_content::ToolMaterial::Iron,
      ),
    );
    let mut zombie = with_gear(mob_entity(MobKind::Zombie), &[sword]);
    let (right, left_flag, _) =
      model.mob_hand(&zombie, 0.0).expect("the zombie holds a sword");
    assert!(!left_flag);
    if let EntityKind::Mob(mob) = &mut zombie.kind {
      mob.set_left_handed(true);
    }
    let (left, left_flag, _) =
      model.mob_hand(&zombie, 0.0).expect("the zombie holds a sword");
    assert!(left_flag);
    // The zombie faces +Z at the origin, so its right is -X.
    assert!(right.origin().x < -0.1, "{:?}", right.origin());
    assert!(left.origin().x > 0.1, "{:?}", left.origin());
    assert!((right.origin().x + left.origin().x).abs() < 1e-9);
    assert!((right.origin().y - left.origin().y).abs() < 1e-9);
  }

  #[test]
  fn r537_a_zombie_holds_its_item_out_ahead_and_a_skeleton_at_its_side() {
    let model = EntityModel::new(Content::get());
    let sword = (
      EquipmentSlot::Mainhand,
      ItemKind::Tool(
        haiku_content::ToolKind::Sword,
        haiku_content::ToolMaterial::Iron,
      ),
    );
    let zombie = with_gear(mob_entity(MobKind::Zombie), &[sword]);
    let (hand, _, _) = model.mob_hand(&zombie, 0.0).expect("holds");
    assert!(hand.origin().z > 0.5, "ahead: {:?}", hand.origin());
    // A skeleton holds its bow with the arm hanging: the hand is low and
    // close to the body.
    let skeleton = mob_entity(MobKind::Skeleton);
    let (hand, _, stack) = model.mob_hand(&skeleton, 0.0).expect("a bow");
    assert_eq!(stack.def(Content::get()).kind, ItemKind::Bow);
    assert!(hand.origin().z.abs() < 0.2, "{:?}", hand.origin());
    assert!(hand.origin().y < 0.9, "{:?}", hand.origin());
  }

  /// A skeleton at (8.5, 100, 8.5) after `ticks` ticks in which a player
  /// stood 10 blocks east of it on its level, with its bow in the left hand
  /// when `left`. A fall between two ticks is undone.
  fn archer_after(ticks: u32, left: bool) -> Entity {
    let content = Content::get();
    let mut world = World::new(0, Rng::new(1), content);
    let feet = Vec3::new(8.5, 100.0, 8.5);
    let east = feet + Vec3::new(10.0, 0.0, 0.0);
    let mut player = Player::new(east, GameMode::Survival, content);
    let mut rng = Rng::new(691);
    let mut entity = mob_entity(MobKind::Skeleton);
    for _ in 0..ticks {
      entity.body.pos = feet;
      entity.body.velocity = Vec3::ZERO;
      let mut ctx = haiku_mobs::MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      let EntityKind::Mob(mob) = &mut entity.kind else {
        panic!("a skeleton is a mob");
      };
      mob.set_left_handed(left);
      mob.tick(entity.id, &mut entity.body, &mut ctx, None);
    }
    entity.body.pos = feet;
    entity.body.prev_pos = feet;
    entity
  }

  #[test]
  fn r691_one_that_aims_holds_the_bow_out_and_draws_with_the_other_hand() {
    let content = Content::get();
    let model = EntityModel::new(content);
    // The ticks of the draw at which the string is a little, half and all
    // the way back.
    for (ticks, left) in [(5, false), (16, false), (20, false), (20, true)] {
      let entity = archer_after(ticks, left);
      let EntityKind::Mob(mob) = &entity.kind else {
        panic!("a skeleton is a mob");
      };
      let pose = ArcherPose::of(mob, content).expect("it aims");
      let (_, _, parts) = model.mob_model(&entity, mob, 1.0);
      let yaw = f64::from(entity.body.yaw).to_radians();
      // The middle of the lower end of the arm `index`, in the world.
      let hand = |index: usize| {
        let (aabb, _, pivot, pitch) = parts[index];
        let end = Vec3::new(
          0.5 * (aabb.min.x + aabb.max.x),
          aabb.min.y,
          0.5 * (aabb.min.z + aabb.max.z),
        );
        let stance = (entity.body.pos, yaw, 0.0);
        let (feet, yaw, roll) =
          ArcherPose::stance_of(Some(pose), stance, index, pivot);
        place(feet, yaw, roll, end, pivot, pitch)
      };
      let (bow, string) = (hand(pose.bow_arm), hand(pose.string_arm));
      let (held, is_left, _) = model.mob_hand(&entity, 1.0).expect("a bow");
      assert!((held.origin() - bow).length() < 1e-9 && is_left == left);
      // The bow is out toward the player, at the height of the shoulders.
      let out = bow - entity.body.pos;
      assert!(out.x > 0.6 && (1.3..1.7).contains(&out.y), "{out:?}");
      // The hand at the string is behind the bow, on the line of the arrow.
      let line = Vec3::from_angles(entity.body.yaw, entity.body.pitch);
      let back = string - bow;
      let along = back.dot(line);
      let beside = (back - line * along).length();
      assert!((-0.6..-0.2).contains(&along), "{ticks}: {along}");
      assert!(beside < 0.12, "{ticks}: {beside} beside the arrow");
    }
  }

  #[test]
  fn r691_without_a_target_and_once_dead_its_arms_hang() {
    let content = Content::get();
    let model = EntityModel::new(content);
    let mut entity = archer_after(20, false);
    let low = |entity: &Entity| {
      let hand = model.mob_hand(entity, 1.0).expect("a bow").0.origin();
      hand.y - entity.body.pos.y < 0.9
    };
    assert!(!low(&entity), "it aims");
    let EntityKind::Mob(mob) = &mut entity.kind else {
      panic!("a skeleton is a mob");
    };
    mob.health = 0.0;
    assert!(low(&entity), "it is dead");
    assert!(low(&mob_entity(MobKind::Skeleton)), "it has no target");
  }

  #[test]
  fn r691_a_pictured_archer_draws_as_many_faces_as_one_at_rest() {
    // The pose costs no triangle: only the places differ.
    let content = Content::get();
    let mut model = EntityModel::new(content);
    let sheet = solid_image(128, 64, 0x80_80_80);
    model.set_mob_skin(MobKind::Skeleton, Some(sheet));
    let faces = |entity: &Entity| {
      let mut batch = FlatBatch::new();
      let count = model.draw_entity(&mut batch, entity, 1.0);
      (count, batch.faces().len())
    };
    let calm = faces(&mob_entity(MobKind::Skeleton));
    assert_eq!(faces(&archer_after(20, false)), calm);
  }

  #[test]
  fn r537_the_held_item_follows_the_swing_of_the_arm() {
    let model = EntityModel::new(Content::get());
    let mut skeleton = mob_entity(MobKind::Skeleton);
    skeleton.body.velocity = Vec3::new(0.0, 0.0, 0.2);
    let at = |age: u32, entity: &mut Entity| {
      entity.age = age;
      model.mob_hand(entity, 0.0).expect("holds a bow").0.origin()
    };
    let rest = at(0, &mut skeleton);
    let swung = at(3, &mut skeleton);
    assert!((swung - rest).length() > 0.02, "the hand did not move");
    // The hand swings about the shoulder: its distance to it is kept.
    let unit = Content::get().mob(MobKind::Skeleton).height / BIPED_UNITS;
    let shoulder = |hand: Vec3| {
      let width = 0.5 * UPRIGHT_BODY.0 * unit + 0.5 * 2.0 * unit;
      let pivot = Vec3::new(-width, 24.0 * unit - 0.5 * 2.0 * unit, 0.0);
      (hand - pivot).length()
    };
    assert!((shoulder(rest) - shoulder(swung)).abs() < 1e-6);
  }

  #[test]
  fn r537_a_held_item_is_recorded_beside_the_creature() {
    let model = EntityModel::new(Content::get());
    let atlas = TextureAtlas::build(Content::get());
    let world = World::new(0, Rng::new(1), Content::get());
    let skeleton = mob_entity(MobKind::Skeleton);
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let n = model.push_mob_held(
      (&mut textured, &mut flat),
      &skeleton,
      0.0,
      (&atlas, &world),
    );
    // No pack, so the bow is the plain bar of twelve triangles.
    assert_eq!(n, 12);
    let hand = model.mob_hand(&skeleton, 0.0).expect("a bow").0.origin();
    for tri in flat.triangles() {
      for p in tri.corners {
        assert!((p - hand).length() < 1.0, "{p:?} is far from the hand");
      }
    }
  }

  /// The look of a creature of `kind` at an age, in the temperate coat.
  fn temperate(kind: MobKind, baby: bool) -> MobLook {
    MobLook {
      kind,
      baby,
      coat: haiku_content::Coat::Temperate,
    }
  }

  /// The look of a grown cow in the cold coat.
  fn cold_cow() -> MobLook {
    MobLook {
      coat: haiku_content::Coat::Cold,
      ..temperate(MobKind::Cow, false)
    }
  }

  /// The width and the height in units of the sheet of the look `look`.
  fn look_sheet(look: MobLook) -> (u32, u32) {
    if look.baby {
      return crate::baby_model::baby_sheet(look.kind)
        .expect("a baby look has a baby sheet");
    }
    // The grown sheets of the kinds with coats are as high as wide, but
    // the chicken's, which is half as high.
    if look.kind == MobKind::Chicken {
      (64, 32)
    } else {
      (64, 64)
    }
  }

  /// A creature of the look `look` at the origin, standing still.
  fn look_entity(look: MobLook) -> Entity {
    let mut entity = mob_entity(look.kind);
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.growth = if look.baby { -24_000 } else { 0 };
      mob.set_coat(look.coat);
    }
    entity
  }

  #[test]
  fn r571_every_look_takes_a_sheet_of_its_layout_at_one_and_two_times() {
    for look in MobLook::all() {
      let (wide, high) = look_sheet(look);
      let mut model = EntityModel::new(Content::get());
      for times in [1, 2] {
        let (width, height) = (wide * times, high * times);
        let sheet = solid_image(width, height, 0x40_80_C0);
        assert!(model.set_look_skin(look, Some(sheet)), "{look:?}");
        // Every face of the creature reads inside its own sheet.
        let key = SkinKey::Look(look);
        let faces = faces_of(&model, &look_entity(look), key);
        assert!(!faces.is_empty(), "{look:?} recorded no face");
        for face in faces {
          let (u, v, w, h) = face.rect;
          assert!(
            u + w <= width && v + h <= height,
            "{look:?}: the texels {:?} leave the sheet",
            face.rect
          );
        }
      }
      // A sheet that is no whole number of times as wide is not kept.
      let odd = solid_image(wide + 1, high + 1, 0);
      assert!(!model.set_look_skin(look, Some(odd)), "{look:?}");
      assert!(model.look_skin(look).is_none(), "{look:?}");
    }
  }

  /// The look of a grown mooshroom in `coat` (R596).
  fn mooshroom(coat: Coat) -> MobLook {
    MobLook {
      coat,
      ..temperate(MobKind::Mooshroom, false)
    }
  }

  #[test]
  fn r596_a_brown_mooshroom_without_a_picture_is_brown_and_not_red() {
    let model = EntityModel::new(Content::get());
    let of = |coat: Coat| {
      drawn_colours(&model, &look_entity(mooshroom(coat)))
    };
    let (red, brown) = (of(Coat::Temperate), of(Coat::Brown));
    assert_eq!(red.len(), brown.len());
    // The red channel of the red one is over twice the green one.
    let is_red = |c: &Rgb| u32::from(c.r) > 2 * u32::from(c.g);
    assert!(!red.is_empty() && red.iter().all(is_red));
    assert!(brown.iter().all(|c| !is_red(c) && c.r > c.g && c.g > c.b));
  }

  #[test]
  fn r596_each_mooshroom_is_drawn_with_the_picture_of_its_colour() {
    let kind = MobKind::Mooshroom;
    let brown = mooshroom(Coat::Brown);
    let red = look_entity(mooshroom(Coat::Temperate));
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(kind, Some(solid_image(64, 64, 0xA0_20_20)));
    let sheet = solid_image(64, 64, 0x80_60_40);
    assert!(model.set_look_skin(brown, Some(sheet)));
    // The ten boxes of the cow, six faces each.
    let own = SkinKey::Look(brown);
    let faces = faces_of(&model, &look_entity(brown), own);
    assert_eq!(faces.len(), 10 * 6);
    assert_eq!(faces_of(&model, &red, SkinKey::Mob(kind)).len(), 10 * 6);
    assert!(faces_of(&model, &red, own).is_empty());
  }

  #[test]
  fn r571_a_baby_cow_records_faces_that_name_the_baby_picture() {
    let calf = temperate(MobKind::Cow, true);
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Cow, Some(solid_image(64, 64, 0x30_20_10)));
    let sheet = solid_image(64, 64, 0x60_40_20);
    assert!(model.set_look_skin(calf, Some(sheet)));
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, &look_entity(calf), 0.0);
    // The nine boxes of the calf, six faces each, from its own sheet.
    assert_eq!(batch.faces().len(), 9 * 6);
    for face in batch.faces() {
      assert_eq!(face.key, SkinKey::Look(calf));
    }
    // The grown cow still reads the picture of its kind.
    let grown = look_entity(temperate(MobKind::Cow, false));
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, &grown, 0.0);
    assert!(!batch.faces().is_empty(), "the grown cow recorded no face");
    for face in batch.faces() {
      assert_eq!(face.key, SkinKey::Mob(MobKind::Cow));
    }
  }

  #[test]
  fn r571_a_baby_with_its_own_sheet_is_as_small_as_its_boxes_are() {
    let calf = temperate(MobKind::Cow, true);
    let mut model = EntityModel::new(Content::get());
    let sheet = solid_image(64, 64, 0x60_40_20);
    assert!(model.set_look_skin(calf, Some(sheet)));
    // The calf stands on the ground and its horns end 15 units up.
    let tall = drawn_height(&model, &look_entity(calf));
    assert!((tall - 15.0 / 16.0).abs() < 1e-9, "the calf is {tall} tall");
  }

  #[test]
  fn r571_a_baby_without_its_sheet_is_the_grown_creature_made_small() {
    // With the picture of the kind alone, a calf is as before R571.
    let calf = look_entity(temperate(MobKind::Cow, true));
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Cow, Some(solid_image(64, 64, 0x30_20_10)));
    let mut batch = FlatBatch::new();
    model.draw_entity(&mut batch, &calf, 0.0);
    assert!(!batch.faces().is_empty(), "the calf recorded no face");
    for face in batch.faces() {
      assert_eq!(face.key, SkinKey::Mob(MobKind::Cow));
    }
    // With the sheet of the grown cold cow alone, a cold calf is that
    // cow at the share of a baby.
    let cold = cold_cow();
    let cold_calf = look_entity(MobLook { baby: true, ..cold });
    let sheet = solid_image(64, 64, 0x90_90_90);
    assert!(model.set_look_skin(cold, Some(sheet)));
    let grown_h = drawn_height(&model, &look_entity(cold));
    let baby_h = drawn_height(&model, &cold_calf);
    let share = MobKind::Cow.baby_scale();
    assert!(
      (baby_h - share * grown_h).abs() < 1e-9,
      "the cold calf is {baby_h} tall, grown {grown_h}"
    );
    let faces = faces_of(&model, &cold_calf, SkinKey::Look(cold));
    assert!(!faces.is_empty(), "the cold calf reads the cold sheet");
  }

  #[test]
  fn r571_a_coat_is_drawn_with_its_own_sheet_and_boxes() {
    let cold = cold_cow();
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Cow, Some(solid_image(64, 64, 0x30_20_10)));
    // Without its sheet a cold cow is drawn as the cow of its kind.
    let kind = SkinKey::Mob(MobKind::Cow);
    let plain = faces_of(&model, &look_entity(cold), kind);
    assert_eq!(plain.len(), 10 * 6);
    let sheet = solid_image(64, 64, 0x90_90_90);
    assert!(model.set_look_skin(cold, Some(sheet)));
    let key = SkinKey::Look(cold);
    // Legs, body, udder and head, then the snout, two horns and the
    // fleece: eleven boxes.
    assert_eq!(faces_of(&model, &look_entity(cold), key).len(), 11 * 6);
    assert!(faces_of(&model, &look_entity(cold), kind).is_empty());
    // A temperate cow beside it keeps the picture of its kind.
    let mild = look_entity(temperate(MobKind::Cow, false));
    assert!(faces_of(&model, &mild, key).is_empty());
    assert_eq!(faces_of(&model, &mild, kind).len(), 10 * 6);
  }

  #[test]
  fn r571_a_lamb_wears_the_wool_of_its_own_sheet() {
    let lamb = temperate(MobKind::Sheep, true);
    let entity = look_entity(lamb);
    let EntityKind::Mob(mob) = &entity.kind else {
      panic!("a sheep is a mob");
    };
    let colour = mob.wool.expect("a sheep has a wool colour");
    let key = SkinKey::BabyWool(colour);
    let mut model = EntityModel::new(Content::get());
    let sheet = solid_image(64, 32, 0x80_80_80);
    assert!(model.set_look_skin(lamb, Some(sheet)));
    // Without a picture the wool is plain boxes, and no face names it.
    assert!(faces_of(&model, &entity, key).is_empty());
    // A picture of another shape is not kept.
    assert!(!model.set_baby_wool(Some(&solid_image(48, 24, 0xFF_FF_FF))));
    assert!(faces_of(&model, &entity, key).is_empty());
    assert!(model.set_baby_wool(Some(&solid_image(128, 64, 0xFF_FF_FF))));
    // Four legs, the body and the head, six faces each.
    let wool = faces_of(&model, &entity, key);
    assert_eq!(wool.len(), 6 * 6);
    for face in wool {
      let (u, v, w, h) = face.rect;
      let inside = u + w <= 128 && v + h <= 64;
      assert!(inside, "the texels {:?} leave the wool", face.rect);
    }
    assert_eq!(model.skin_size(key), (128, 64));
    // The white wool is dyed in the colour of the lamb.
    let white = solid_image(1, 1, 0xFF_FF_FF);
    let want = dyed(&white, colour).texel(0, 0);
    assert_eq!(model.skin_texel(key, 5, 5), want);
    // A sheared lamb wears none.
    let mut sheared = entity.clone();
    if let EntityKind::Mob(mob) = &mut sheared.kind {
      mob.sheared = true;
    }
    assert!(faces_of(&model, &sheared, key).is_empty());
  }

  #[test]
  fn r571_the_keys_name_the_looks_and_the_wool_of_lambs_last() {
    let calf = temperate(MobKind::Cow, true);
    let mut model = EntityModel::new(Content::get());
    model.set_mob_skin(MobKind::Pig, Some(solid_image(64, 32, 0)));
    let before = model.skin_revision();
    assert!(model.set_look_skin(calf, Some(solid_image(128, 128, 0x11))));
    assert!(model.set_baby_wool(Some(&solid_image(64, 32, 0xFF_FF_FF))));
    assert_eq!(model.skin_revision(), before + 2);
    let keys = model.skin_keys();
    let lambs = DyeColor::ALL.len();
    let at = keys.len() - lambs - 1;
    assert_eq!(keys[at], SkinKey::Look(calf));
    assert_eq!(keys[at - 1], SkinKey::Mob(MobKind::Pig));
    for (key, colour) in keys[at + 1..].iter().zip(DyeColor::ALL) {
      assert_eq!(*key, SkinKey::BabyWool(colour));
    }
    assert_eq!(model.skin_size(SkinKey::Look(calf)), (128, 128));
    assert_eq!(model.skin_texel(SkinKey::Look(calf), 3, 4), 0xFF_00_00_11);
    // Taking the picture away takes its key away.
    assert!(model.set_look_skin(calf, None));
    assert!(!model.skin_keys().contains(&SkinKey::Look(calf)));
  }

  #[test]
  fn r564_no_mob_leaves_its_box_by_more_than_the_reach() {
    let content = Content::get();
    for kind in MobKind::ALL {
      let def = content.mob(kind);
      let half = 0.5 * def.width;
      for swing in [-SWING_MAX, 0.0, SWING_MAX] {
        let parts = mob_parts(kind, (def.height, def.height), swing);
        // The roll of a dying mob, from upright to lying on its side.
        for step in 0..=18_u32 {
          let turn = DEATH_ANGLE_DEG * f64::from(step) / 18.0;
          let roll = -turn.to_radians();
          for &(aabb, _, pivot, pitch) in &parts {
            for corner in box_corners(aabb) {
              let p = place(Vec3::ZERO, 0.0, roll, corner, pivot, pitch);
              // Past a side of the box at the worst yaw, over its top,
              // or under the feet.
              let side = p.x.hypot(p.z) - half;
              let out = side.max(p.y - def.height).max(-p.y);
              assert!(
                out <= crate::entity_range::MODEL_REACH,
                "{kind:?} leaves its box by {out} blocks"
              );
            }
          }
        }
      }
    }
  }

  #[test]
  fn r564_a_sleeping_player_keeps_its_size() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    // What `Player::tick` gives a sleeper: the pose and its low box.
    let (width, height, eye) = Pose::Sleeping.size();
    player.pose = Pose::Sleeping;
    player.body.params.width = width;
    player.body.params.height = height;
    player.body.params.eye_height = eye;
    assert!(height < 0.5, "the sleeper's box is {height} high");
    assert!((player_scale(&player) - 1.0).abs() < 1e-12);
    let model = EntityModel::new(content);
    let ends = |bed: Option<f32>| {
      let mut batch = FlatBatch::new();
      model.draw_player(&mut batch, &player, (None, bed), 0.0, 0.0);
      let all: Vec<Vec3> = batch
        .expanded(&model)
        .iter()
        .flat_map(|t| t.corners)
        .collect();
      let first = all[0];
      all.iter().fold((first, first), |(low, high), c| {
        let least =
          Vec3::new(low.x.min(c.x), low.y.min(c.y), low.z.min(c.z));
        let most =
          Vec3::new(high.x.max(c.x), high.y.max(c.y), high.z.max(c.z));
        (least, most)
      })
    };
    // One who is just waking has no bed that he lies along.
    let (_, high) = ends(None);
    assert!(high.y > 1.0, "a sleeper is drawn only {} high", high.y);
    // R672: one who sleeps lies on the mattress, from the pillow to the
    // foot, which is south of it here.
    let (low, high) = ends(Some(0.0));
    assert!(low.y > 0.0 && high.y < 0.7, "{low:?} to {high:?}");
    assert!(low.z > -0.5 && high.z > 1.0 && high.z < 1.5, "{high:?}");
  }

  #[test]
  fn r564_a_wool_sheet_of_the_sheeps_layout_is_taken() {
    let mut model = EntityModel::new(Content::get());
    let sheet = solid_image(128, 64, 0xFF_FF_FF);
    model.set_wool(Some(&sheet));
    assert_eq!(model.skin_size(SkinKey::Wool(DyeColor::White)), (128, 64));
    model.set_wool(None);
    assert!(model.wool.is_empty());
  }

  #[test]
  #[should_panic(expected = "wool of 128 by 32 texels is in no sheep")]
  fn r564_a_wool_sheet_of_no_layout_is_refused() {
    let mut model = EntityModel::new(Content::get());
    model.set_wool(Some(&solid_image(128, 32, 0xFF_FF_FF)));
  }

  /// Gives the creature of `entity` Invisibility for 100 ticks (R548).
  fn hide(entity: &mut Entity) {
    if let EntityKind::Mob(mob) = &mut entity.kind {
      mob.effects.add(haiku_player::EffectInstance::timed(
        StatusEffect::Invisibility,
        0,
        100,
      ));
    }
  }

  #[test]
  fn r548_an_invisible_creature_shows_no_body() {
    let model = EntityModel::new(Content::get());
    for kind in [MobKind::Pig, MobKind::Sheep] {
      let mut entity = mob_entity(kind);
      assert!(drawn_count(&model, &entity) > 0, "a {kind:?} is drawn");
      hide(&mut entity);
      assert_eq!(drawn_count(&model, &entity), 0, "nothing of it shows");
    }
  }

  #[test]
  fn r548_an_invisible_creature_still_shows_its_armour() {
    let model = EntityModel::new(Content::get());
    let mut zombie = with_gear(
      mob_entity(MobKind::Zombie),
      &[(EquipmentSlot::Head, armour(ArmorPiece::Helmet))],
    );
    hide(&mut zombie);
    let mut batch = FlatBatch::new();
    let n = model.draw_entity(&mut batch, &zombie, 0.0);
    assert!(batch.triangles().is_empty(), "no box of the body (L6173)");
    let key = SkinKey::Armour(ArmorPiece::Helmet, ArmorMaterial::Iron);
    assert_eq!(batch.faces().len(), 6, "the six faces of the helmet");
    assert!(batch.faces().iter().all(|f| f.key == key));
    assert_eq!(n, 12, "two triangles a face");
  }

  /// The dye colour of the R565 tests.
  const DYE: Rgb = Rgb::from_hex(0x3C_44_AA);

  /// The trim of the R566 tests.
  const TRIM: ArmorTrim = ArmorTrim {
    pattern: TrimPattern::Coast,
    material: TrimMaterial::Gold,
  };

  /// The colour of the stitches in `pack_looks`.
  const SEAM: Rgb = Rgb::from_hex(0x62_3C_20);

  /// Models with the looks of a pack: white leather under stitches of
  /// `SEAM`, and the pattern of `TRIM` in white, on every piece.
  fn pack_looks() -> EntityModel {
    let solid = |rgb: Rgb| solid_image(SKIN_SIDE, SKIN_SIDE, rgb.to_u32());
    let white = Rgb::from_hex(0xFF_FF_FF);
    let mut looks = ArmourLooks::default();
    for piece in ArmorPiece::ALL {
      looks.set(SkinKey::Leather(piece), solid(white));
      looks.set(SkinKey::Stitches(piece), solid(SEAM));
      looks.set(SkinKey::Trim(piece, TRIM.pattern), solid(white));
    }
    let mut model = EntityModel::new(Content::get());
    model.set_armour_looks(looks);
    model
  }

  /// One piece of armour of `material`.
  fn stack_of(piece: ArmorPiece, material: ArmorMaterial) -> ItemStack {
    ItemStack::of(ItemKind::Armor(piece, material), 1, Content::get())
  }

  /// The skin faces of a player without a skin who wears `stack` in the
  /// inventory slot `slot`: 36 to 39 are the head, chest, legs and feet.
  fn worn_faces(
    model: &EntityModel,
    slot: usize,
    stack: ItemStack,
  ) -> Vec<crate::skin_face::SkinFace> {
    let mut player =
      Player::new(Vec3::ZERO, GameMode::Survival, Content::get());
    *player.inventory.slot_mut(slot) = Some(stack);
    let mut batch = FlatBatch::new();
    model.draw_player(&mut batch, &player, (None, None), 0.0, 0.0);
    batch.faces().to_vec()
  }

  /// The colour that the first texel of `face` shows, before its light.
  fn first_texel(
    model: &EntityModel,
    face: &crate::skin_face::SkinFace,
  ) -> Option<Rgb> {
    let (u, v, _, _) = face.rect;
    let bright = crate::skin_face::SkinFace { light: 1.0, ..*face };
    bright.texel_colour(model.skin_texel(face.key, u, v))
  }

  #[test]
  fn r565_a_dyed_chestplate_is_its_leather_under_its_stitches() {
    let model = pack_looks();
    let piece = ArmorPiece::Chestplate;
    let leather = stack_of(piece, ArmorMaterial::Leather);
    let dyed = leather.clone().with_dyed(DYE, Content::get());
    let faces = worn_faces(&model, 37, dyed);
    // A body and two arms of six faces, once for each picture.
    assert_eq!(faces.len(), 36);
    for face in &faces[..18] {
      let want = (SkinKey::Leather(piece), Some(DYE));
      assert_eq!((face.key, face.tint), want);
      assert_eq!(first_texel(&model, face), Some(DYE), "the dye itself");
    }
    for face in &faces[18..] {
      assert_eq!((face.key, face.tint), (SkinKey::Stitches(piece), None));
      assert_eq!(first_texel(&model, face), Some(SEAM), "not dyed");
    }
    // An undyed one is the one picture it was, which has its brown.
    let faces = worn_faces(&model, 37, leather);
    let key = SkinKey::Armour(piece, ArmorMaterial::Leather);
    assert_eq!(faces.len(), 18);
    assert!(faces.iter().all(|f| f.key == key && f.tint.is_none()));
  }

  #[test]
  fn r565_leather_is_dyed_without_a_pack_too() {
    let content = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, content);
    let blue = Rgb::from_hex(0x00_00_FF);
    let chest = stack_of(ArmorPiece::Chestplate, ArmorMaterial::Leather);
    *player.inventory.slot_mut(37) = Some(chest.with_dyed(blue, content));
    let frame = preview_frame(None, &player);
    // Nothing else of the player is without red and green.
    let dyed = |c: u32| c & 0xFF_FF_00 == 0 && c & 0xFF > 0;
    let count = frame.color.iter().filter(|&&c| dyed(c)).count();
    assert!(count > 200, "only {count} blue pixels");
  }

  #[test]
  fn r565_dyed_wings_are_the_pale_picture_in_the_dye() {
    let content = Content::get();
    let mut model = EntityModel::new(content);
    // Slate wings, the lower half of them darker.
    let texels = (0..64 * 32)
      .map(|i| if i < 64 * 16 { 0xFF_7F_8F_9F } else { 0xFF_46_51_5D })
      .collect();
    model.set_wings(Some(PackImage::new(64, 32, texels)));
    let white = 0xFF_FF_FF_FF;
    assert_eq!(model.skin_texel(SkinKey::PaleWings, 30, 10), white);
    let dark = model.skin_texel(SkinKey::PaleWings, 30, 20);
    assert!(dark & 0xFF < 0xFF && dark & 0xFF > 0x40, "{dark:08x}");
    // The looks of a pack do not take the wings away again.
    model.set_armour_looks(ArmourLooks::default());
    assert_eq!(model.skin_texel(SkinKey::PaleWings, 30, 10), white);
    let wings = ItemStack::of(ItemKind::Elytra, 1, content);
    let faces = worn_faces(&model, 37, wings.clone());
    assert!(!faces.is_empty());
    let plain = |f: &crate::skin_face::SkinFace| {
      f.key == SkinKey::Wings && f.tint.is_none()
    };
    assert!(faces.iter().all(plain), "undyed wings are as before");
    let dyed = worn_faces(&model, 37, wings.with_dyed(DYE, content));
    assert_eq!(dyed.len(), faces.len());
    for face in &dyed {
      assert_eq!((face.key, face.tint), (SkinKey::PaleWings, Some(DYE)));
    }
  }

  #[test]
  fn r566_a_trimmed_helmet_has_its_trim_above_the_armour() {
    let content = Content::get();
    let model = pack_looks();
    let piece = ArmorPiece::Helmet;
    let iron = stack_of(piece, ArmorMaterial::Iron);
    let faces = worn_faces(&model, 36, iron.with_trim(TRIM, content));
    assert_eq!(faces.len(), 12);
    let (armour, trim) = faces.split_at(6);
    let iron = SkinKey::Armour(piece, ArmorMaterial::Iron);
    assert!(armour.iter().all(|f| f.key == iron && f.tint.is_none()));
    let key = SkinKey::Trim(piece, TRIM.pattern);
    let gold =
      crate::trim_look::trim_tint(TRIM.material, ArmorMaterial::Iron);
    for face in trim {
      assert_eq!((face.key, face.tint), (key, Some(gold)));
      assert_eq!(first_texel(&model, face), Some(gold));
    }
    // The box of the trim stands outside that of the armour on each side.
    let span = |faces: &[crate::skin_face::SkinFace]| {
      let corners = || faces.iter().flat_map(|f| f.corners);
      let far = |pick: fn(Vec3) -> f64| {
        let low = corners().map(pick).fold(f64::MAX, f64::min);
        let high = corners().map(pick).fold(f64::MIN, f64::max);
        (low, high)
      };
      [far(|c| c.x), far(|c| c.y), far(|c| c.z)]
    };
    for (inner, outer) in span(armour).into_iter().zip(span(trim)) {
      assert!(outer.0 < inner.0 && inner.1 < outer.1, "{inner:?}");
      assert!(outer.1 - inner.1 < 0.01, "a hair, not a gap: {outer:?}");
    }
  }

  #[test]
  fn r566_a_boot_and_its_trim_share_no_plane() {
    // The ends of the boots of R177 do not move with the growth of the
    // piece, so the trim must stand outside them by itself.
    let content = Content::get();
    let model = pack_looks();
    let boots = stack_of(ArmorPiece::Boots, ArmorMaterial::Iron);
    let faces = worn_faces(&model, 39, boots.with_trim(TRIM, content));
    assert_eq!(faces.len(), 24);
    let (armour, trim) = faces.split_at(12);
    let top = |faces: &[crate::skin_face::SkinFace]| {
      let ys = faces.iter().flat_map(|f| f.corners).map(|c| c.y);
      ys.fold(f64::MIN, f64::max)
    };
    assert!(top(trim) > top(armour) + 1e-4, "the top of the boot");
  }

  #[test]
  fn r566_without_pictures_a_trim_shows_nothing() {
    let content = Content::get();
    let model = EntityModel::new(content);
    let iron = stack_of(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let plain = worn_faces(&model, 36, iron.clone());
    assert_eq!(plain.len(), 6);
    let trimmed = iron.with_trim(TRIM, content);
    assert_eq!(worn_faces(&model, 36, trimmed), plain);
    // The wings take a trim, but there is no picture of one for them.
    let model = pack_looks();
    let wings = ItemStack::of(ItemKind::Elytra, 1, content);
    let plain = worn_faces(&model, 37, wings.clone());
    let trimmed = wings.with_trim(TRIM, content);
    assert_eq!(worn_faces(&model, 37, trimmed), plain);
  }

  #[test]
  fn r566_a_creature_wears_dyed_and_trimmed_armour_as_the_player_does() {
    let content = Content::get();
    let model = pack_looks();
    let piece = ArmorPiece::Helmet;
    let stack = stack_of(piece, ArmorMaterial::Leather)
      .with_dyed(DYE, content)
      .with_trim(TRIM, content);
    let mut zombie = with_gear(mob_entity(MobKind::Zombie), &[]);
    if let EntityKind::Mob(mob) = &mut zombie.kind {
      mob.equip(EquipmentSlot::Head, Some(stack), content);
      mob.damage_window.hurt_flash = 5;
    }
    for (key, tinted) in [
      (SkinKey::Leather(piece), true),
      (SkinKey::Stitches(piece), false),
      (SkinKey::Trim(piece, TRIM.pattern), true),
    ] {
      let faces = faces_of(&model, &zombie, key);
      assert_eq!(faces.len(), 6, "{key:?}");
      assert!(faces.iter().all(|f| f.tint.is_some() == tinted), "{key:?}");
      let hurt = faces.iter().all(|f| f.overlay.is_some());
      assert!(hurt, "{key:?} is red with the body");
    }
  }

  #[test]
  fn r566_the_skin_sheet_takes_every_look_picture() {
    let model = pack_looks();
    let bare = EntityModel::new(Content::get());
    assert!(model.skin_revision() > bare.skin_revision());
    let keys = model.skin_keys();
    // The stitches and one trim of each piece are new; the leather and the
    // pale wings are always there.
    assert_eq!(keys.len(), bare.skin_keys().len() + 8);
    for key in keys {
      let (width, height) = model.skin_size(key);
      model.skin_texel(key, width - 1, height - 1);
    }
  }

  #[test]
  fn r641_a_picture_of_her_story_is_taken_in_every_size_of_its_sheet() {
    let mut model = EntityModel::new(Content::get());
    let before = model.skin_revision();
    assert_eq!(model.skin_size(SkinKey::Crystal), (128, 64), "a plain one");
    let fine = solid_image(256, 128, 0x12_34_56);
    model.set_fight_picture(SkinKey::Crystal, Some(fine));
    assert_eq!(model.skin_revision(), before + 1);
    assert_eq!(model.skin_size(SkinKey::Crystal), (256, 128));
    let texel = model.skin_texel(SkinKey::Crystal, 255, 100);
    assert_eq!(texel, 0xFF_12_34_56);
    // Each of the three is there once, whichever is set.
    for key in FIGHT {
      let held = model.skin_keys().into_iter().filter(|k| *k == key);
      assert_eq!(held.count(), 1, "{key:?}");
    }
    model.set_fight_picture(SkinKey::Crystal, None);
    assert_eq!(model.skin_size(SkinKey::Crystal), (128, 64));
  }

  #[test]
  #[should_panic(expected = "300 by 300 texels is in no layout of Crystal")]
  fn r641_a_picture_of_her_story_of_the_wrong_size_is_refused() {
    let mut model = EntityModel::new(Content::get());
    let odd = solid_image(300, 300, 0x12_34_56);
    model.set_fight_picture(SkinKey::Crystal, Some(odd));
  }

  #[test]
  #[should_panic(expected = "is no picture of the story of the dragon")]
  fn r641_the_wings_of_the_player_are_no_picture_of_the_dragon() {
    let mut model = EntityModel::new(Content::get());
    model.set_fight_picture(SkinKey::Wings, None);
  }
}
