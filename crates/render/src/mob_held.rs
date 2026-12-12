//! The item a creature holds in its hand (R537): a sword, a shovel or a
//! bow in the hand of a zombie, a skeleton or a wither skeleton.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Content, ItemKind};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_items::ItemStack;
use haiku_world::World;

use crate::display_pose::DisplayPose;
use crate::flat_batch::FlatBatch;
use crate::gui_painter::name_hue;
use crate::hand_frame::HandFrame;
use crate::light_stream::push_stream;
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::{
  block_boxes, block_face_tiles, is_box_model, light_at,
};
use crate::textured_triangle::TexturedTriangle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Sixteenths of a block per block, to read the spec's translations.
const SIXTEENTHS: f64 = 16.0;

/// The third-person right-hand display of a handheld tool: rotated (0,
/// -90, 55), translated up 4 and forward 0.5 sixteenths, scale 0.85 (spec
/// 13.2.5, R537). APPROX: every item with a sprite takes this display,
/// the bow too, since the spec gives the flat template's own display (0.55
/// scale) without the turn that stands a sprite up in the hand.
const HELD_SPRITE: DisplayPose = DisplayPose {
  rotation: [0.0, -90.0, 55.0],
  translation: Vec3::new(0.0, 4.0 / SIXTEENTHS, 0.5 / SIXTEENTHS),
  scale: 0.85,
};

/// The third-person right-hand display of a block: rotated (75, 45, 0),
/// lifted 2.5 sixteenths, scale 0.375 (spec 13.2.5, R537).
const HELD_BLOCK: DisplayPose = DisplayPose {
  rotation: [75.0, 45.0, 0.0],
  translation: Vec3::new(0.0, 2.5 / SIXTEENTHS, 0.0),
  scale: 0.375,
};

/// A whole cell as one box, in cell units, as `textured_items` takes it.
const CELL_CENTRE: Vec3 = Vec3::new(0.5, 0.5, 0.5);

/// The tint of untinted textured geometry.
const NO_TINT: [f32; 3] = [1.0; 3];

/// The half width of the plain bar that stands for an item with no
/// sprite, in blocks (own art, R537).
const BAR_HALF: f64 = 0.03;

/// How far the plain bar reaches behind the hand and ahead of it, in
/// blocks (own art, R537).
const BAR_SPAN: (f64, f64) = (-0.1, 0.6);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the item `stack` held in `hand`, left-handed when `left` (R537).
///
/// A block with box geometry is drawn as its boxes and any other item as
/// its sprite model, each placed by the spec's third-person display for
/// the right hand and mirrored for the left. An item with neither, as
/// every item is where no pack gives sprites, is a plain bar in the
/// item's colour in the flat batch. Returns the number of textured
/// triangles recorded plus the flat ones.
///
/// The item is lit by the cell of the hand.
pub(crate) fn push_mob_held(
  (textured, flat): (&mut TexturedBatch, &mut FlatBatch),
  hand: &HandFrame,
  left: bool,
  stack: &ItemStack,
  (atlas, world): (&TextureAtlas, &World),
) -> u32 {
  let content = world.content();
  let light = light_at(world, BlockPos::containing(hand.origin()));
  let before = textured.triangles().len() as u32;
  if push_textured(textured, hand, left, stack, atlas, content, light) {
    return textured.triangles().len() as u32 - before;
  }
  let name = stack.def(content).name;
  let from = hand.at(Vec3::new(0.0, 0.0, BAR_SPAN.0));
  let to = hand.at(Vec3::new(0.0, 0.0, BAR_SPAN.1));
  push_stream(flat, from, to, BAR_HALF, name_hue(name))
}

/// Records the textured geometry of `stack` in `hand`. Returns false when
/// the item has no block or sprite to show, with nothing recorded.
fn push_textured(
  batch: &mut TexturedBatch,
  hand: &HandFrame,
  left: bool,
  stack: &ItemStack,
  atlas: &TextureAtlas,
  content: &Content,
  light: (f32, f32),
) -> bool {
  let kind = stack.def(content).kind;
  if let ItemKind::Block(block_kind) = kind {
    let block = content.blocks.id(block_kind);
    if is_box_model(content.blocks.def(block).model) {
      let tiles = block_face_tiles(block);
      let place = placement(&HELD_BLOCK, hand, left);
      for cell in block_boxes(content, block) {
        let low = cell.min - CELL_CENTRE;
        let high = cell.max - CELL_CENTRE;
        let corners = box_corners(low, high).map(&place);
        let unit = Aabb::new(cell.min, cell.max);
        batch.push_cell_box(corners, unit, tiles, light, NO_TINT);
      }
      return true;
    }
  }
  let Some(model) = atlas.item_model(content.items.id(kind)) else {
    return false;
  };
  let place = placement(&HELD_SPRITE, hand, left);
  for tri in model.triangles() {
    batch.push_triangle(TexturedTriangle {
      corners: tri.corners.map(&place),
      block_light: light.0,
      sky_light: light.1,
      tint: NO_TINT,
      ..*tri
    });
  }
  true
}

/// The world place of a point of an item model held in `hand`: the model
/// is placed by `pose`, mirrored across its x axis for the left hand, and
/// then laid in the arm's frame. The model's up becomes the arm's
/// forward and the model's front becomes the arm's down, so that a tool
/// held with the display of a tool points ahead and a little up from the
/// hand (R537, APPROX: the spec gives the displays, and the frame they
/// are in is ours).
fn placement(
  pose: &DisplayPose,
  hand: &HandFrame,
  left: bool,
) -> impl Fn(Vec3) -> Vec3 {
  let shown = pose.placement();
  let hand = *hand;
  let mirror = if left { -1.0 } else { 1.0 };
  move |p| {
    let q = shown(p);
    hand.at(Vec3::new(mirror * q.x, -q.z, q.y))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::texture_atlas::TILE_SIDE;
  use crate::texture_pack::TexturePack;
  use crate::texture_pack_image::encode_png;
  use haiku_content::{BlockKind, ToolKind, ToolMaterial, WoodType};
  use haiku_core::Rng;

  /// A hand at (10, 70, 10) whose arm points ahead (+Z): model x is the
  /// world's -x for a creature that faces +Z, y up, z ahead.
  fn hand() -> HandFrame {
    HandFrame::new(
      Vec3::new(10.0, 70.0, 10.0),
      [
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
      ],
    )
  }

  fn atlas_with_sprites() -> TextureAtlas {
    let content = Content::get();
    let data = vec![0xFF_u8; (TILE_SIDE * TILE_SIDE * 4) as usize];
    let png = encode_png(TILE_SIDE, TILE_SIDE, png::ColorType::Rgba, &data);
    let files = vec![
      ("iron_sword.png".to_string(), png.clone()),
      ("bow.png".to_string(), png),
    ];
    let pack = TexturePack::from_files(content, Vec::new(), files)
      .expect("the sprites load");
    TextureAtlas::with_pack(content, &pack)
  }

  fn sword() -> ItemStack {
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    ItemStack::of(kind, 1, Content::get())
  }

  #[test]
  fn r537_a_sword_in_the_hand_is_its_sprite_model_at_the_hand() {
    let content = Content::get();
    let atlas = atlas_with_sprites();
    let world = World::new(0, Rng::new(1), content);
    let model_len = atlas
      .item_model(content.items.id(sword().def(content).kind))
      .expect("the sword has a sprite")
      .triangles()
      .len();
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let n = push_mob_held(
      (&mut textured, &mut flat),
      &hand(),
      false,
      &sword(),
      (&atlas, &world),
    );
    assert_eq!(n as usize, model_len);
    assert_eq!(textured.triangles().len(), model_len);
    assert!(flat.triangles().is_empty(), "no bar beside a sprite");
    // The sprite stands within a block of the hand and reaches ahead of
    // it: its tip is at least 0.4 ahead (+Z) of the hand.
    let hand_at = hand().origin();
    let mut ahead: f64 = 0.0;
    for tri in textured.triangles() {
      for p in tri.corners {
        assert!((p - hand_at).length() < 1.0, "{p:?} is far from the hand");
        ahead = ahead.max(p.z - hand_at.z);
      }
    }
    assert!(ahead > 0.4, "the tool reaches only {ahead} ahead");
  }

  #[test]
  fn r537_a_left_hand_mirrors_the_item_across_the_arm() {
    let content = Content::get();
    let atlas = atlas_with_sprites();
    let world = World::new(0, Rng::new(1), content);
    let at = |left: bool| {
      let mut textured = TexturedBatch::new();
      let mut flat = FlatBatch::new();
      push_mob_held(
        (&mut textured, &mut flat),
        &hand(),
        left,
        &sword(),
        (&atlas, &world),
      );
      textured
    };
    let (right, left) = (at(false), at(true));
    assert_eq!(right.triangles().len(), left.triangles().len());
    let origin = hand().origin();
    for (r, l) in right.triangles().iter().zip(left.triangles()) {
      for (p, q) in r.corners.iter().zip(&l.corners) {
        // Mirrored across the plane x = origin.x: same y and z.
        assert!((p.y - q.y).abs() < 1e-9 && (p.z - q.z).abs() < 1e-9);
        assert!(((p.x - origin.x) + (q.x - origin.x)).abs() < 1e-9);
      }
    }
  }

  #[test]
  fn r537_the_item_follows_the_arm() {
    // The same arm turned a quarter about the vertical: the item turns
    // with it, so a point that was ahead is now to the side.
    let content = Content::get();
    let atlas = atlas_with_sprites();
    let world = World::new(0, Rng::new(1), content);
    let turned = HandFrame::new(
      hand().origin(),
      [
        Vec3::new(0.0, 0.0, -1.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
      ],
    );
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    push_mob_held(
      (&mut textured, &mut flat),
      &turned,
      false,
      &sword(),
      (&atlas, &world),
    );
    let side = textured
      .triangles()
      .iter()
      .flat_map(|t| t.corners)
      .map(|p| hand().origin().x - p.x)
      .fold(0.0_f64, f64::max);
    assert!(side > 0.4, "the item did not turn with the arm: {side}");
  }

  #[test]
  fn r537_an_item_without_a_sprite_is_a_plain_bar() {
    let content = Content::get();
    // No pack: no item has a sprite.
    let atlas = TextureAtlas::build(content);
    let world = World::new(0, Rng::new(1), content);
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let n = push_mob_held(
      (&mut textured, &mut flat),
      &hand(),
      false,
      &sword(),
      (&atlas, &world),
    );
    assert_eq!(n, 12);
    assert!(textured.triangles().is_empty());
    assert_eq!(flat.triangles().len(), 12);
  }

  #[test]
  fn r537_a_held_block_is_drawn_as_its_boxes() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let world = World::new(0, Rng::new(1), content);
    let planks = BlockKind::Planks(WoodType::Oak);
    let stack = ItemStack::of(ItemKind::Block(planks), 1, content);
    let mut textured = TexturedBatch::new();
    let mut flat = FlatBatch::new();
    let n = push_mob_held(
      (&mut textured, &mut flat),
      &hand(),
      false,
      &stack,
      (&atlas, &world),
    );
    assert_eq!(n, 12, "a cube has six faces of two triangles");
    assert!(flat.triangles().is_empty());
  }
}
