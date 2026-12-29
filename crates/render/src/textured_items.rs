//! TexturedItems: dropped items and the destroy overlay as textured
//! geometry (R156, R155).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockId, BlockModel, Content, ItemKind};
use haiku_core::{Aabb, BlockPos, Direction, Vec3};
use haiku_items::ItemStack;
use haiku_mobs::Entity;
use haiku_world::World;

use crate::compass_needle::{NeedleView, GLOW_FRAME};
use crate::display_pose::GROUND_FLAT;
use crate::item_layer::look_layers;
use crate::item_model::ItemModel;
use crate::potion_look::{potion_look, tint_of};
use crate::texture_atlas::TextureAtlas;
use crate::texture_id::{Front, TextureId};
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_triangle::TexturedTriangle;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Edge of a dropped block, in blocks, as the flat item cube (R156).
const DROP_CUBE: f64 = 0.25;

/// Bob of a dropped item, as a share of its size and its amplitude in
/// blocks, as the flat item cube bobs (R156).
const DROP_BOB_SHARE: f64 = 0.5;

/// Bob amplitude of a dropped item, in blocks (R156).
const DROP_BOB_AMPLITUDE: f64 = 0.04;

/// Ticks per radian of spin of a dropped item, as the flat item (R156).
const DROP_SPIN_PER_TICK: f64 = 0.05;

/// How far the destroy overlay grows past the block on each side, in
/// blocks, so it wins the depth test against the block's faces (R155).
const CRACK_GROW: f64 = 0.002;

/// The light of a compass whose needle glows: full, whatever the cell it
/// floats in (R537).
const GLOW_LIGHT: (f32, f32) = (15.0, 15.0);

/// The light of a cell that is not loaded: no light (R156).
const UNLOADED_LIGHT: f32 = 0.0;

/// The tint of untinted textured geometry (R156).
const NO_TINT: [f32; 3] = [1.0; 3];

/// A whole cell as one box, in cell units (structural, R123).
const UNIT_BOX: Aabb = Aabb {
  min: Vec3::ZERO,
  max: Vec3::new(1.0, 1.0, 1.0),
};

/// The centre of a cell, in cell units (structural, R123).
const CELL_CENTRE: Vec3 = Vec3::new(0.5, 0.5, 0.5);

/// The faces of a block, in the order the batch takes them (R156).
const FACES: [Direction; 6] = [
  Direction::Up,
  Direction::Down,
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds a dropped item to `batch` as textured geometry, when it has a
/// block or a sprite to show. Returns false for any other item, which is
/// then drawn as the flat cube (R156). An Ender Compass shows the needle
/// that `needle` reads for it (R537).
pub(crate) fn push_dropped_item(
  batch: &mut TexturedBatch,
  entity: &Entity,
  stack: &ItemStack,
  partial: f32,
  atlas: &TextureAtlas,
  (world, needle): (&World, &NeedleView),
) -> bool {
  let place = dropped_place(entity, partial);
  let light = light_at(world, BlockPos::containing(place.0));
  let view = (world.content(), needle);
  push_floating_stack(batch, stack, place, light, atlas, view)
}

/// Where the dropped item `entity` is drawn at `partial` of the way to the
/// next tick: its middle, which bobs, its turn in radians, and its size,
/// which is 1 for a dropped item (R156).
pub(crate) fn dropped_place(
  entity: &Entity,
  partial: f32,
) -> (Vec3, f64, f64) {
  let feet = entity.body.lerp_pos(partial);
  let age = f64::from(entity.age);
  let bob =
    DROP_BOB_SHARE * DROP_CUBE + DROP_BOB_AMPLITUDE * (age * 0.1).sin();
  let centre = feet + Vec3::new(0.0, bob, 0.0);
  (centre, age * DROP_SPIN_PER_TICK, 1.0)
}

/// Adds the item of `stack` to `batch` as textured geometry, floating at
/// `place.0`, turned `place.1` radians about the vertical axis and drawn
/// `place.2` times the size of a dropped item (R156, R537). A block with
/// box geometry is drawn as its boxes, an Ender Compass as the picture of
/// its needle (and fully lit when it glows), and any other item as its
/// sprite model. Returns false for an item with no block or sprite to
/// show, which the caller then draws as a flat cube.
///
/// A dropped item and the item on a pedestal are both drawn with this. The
/// shimmer lies over an enchanted one (R590).
pub(crate) fn push_floating_stack(
  batch: &mut TexturedBatch,
  stack: &ItemStack,
  place: (Vec3, f64, f64),
  light: (f32, f32),
  atlas: &TextureAtlas,
  view: (&Content, &NeedleView),
) -> bool {
  let start = batch.triangles().len();
  let drawn = push_floating_shape(batch, stack, place, light, atlas, view);
  batch.shimmer_from(start, stack, view.0);
  drawn
}

/// Adds what `push_floating_stack` adds, without the shimmer.
fn push_floating_shape(
  batch: &mut TexturedBatch,
  stack: &ItemStack,
  place: (Vec3, f64, f64),
  light: (f32, f32),
  atlas: &TextureAtlas,
  (c, needle): (&Content, &NeedleView),
) -> bool {
  let (centre, spin, size) = place;
  let kind = stack.def(c).kind;
  if let ItemKind::Block(block_kind) = kind {
    let block = c.blocks.id(block_kind);
    if is_box_model(c.blocks.def(block).model) {
      let tiles = block_face_tiles(block);
      let boxes = block_boxes(c, block);
      push_dropped_boxes(batch, boxes, tiles, (centre, spin, size), light);
      return true;
    }
  }
  if let Some(frame) = needle.frame(stack, c) {
    let light = if frame == GLOW_FRAME { GLOW_LIGHT } else { light };
    let model = atlas.compass_model(frame);
    push_sprite(batch, model, (centre, spin, size), light);
    return true;
  }
  // A dyed or a trimmed item is its own pictures, each in its colour
  // (R565, R566).
  let layers = look_layers(stack, c, atlas);
  if !layers.is_empty() {
    for layer in layers {
      let tinted = layer.model.tinted(tint_of(layer.tint));
      push_sprite(batch, &tinted, (centre, spin, size), light);
    }
    return true;
  }
  let Some(model) = atlas.item_model(c.items.id(kind)) else {
    return false;
  };
  push_sprite(batch, model, (centre, spin, size), light);
  // A potion bottle or a tipped arrow shows its coloured layer in the
  // colour of the potion, as a dropped item and on a pedestal (R547).
  if let Some((layer, color)) = potion_look(stack, c) {
    if let Some((_, layer_model)) = atlas.liquid(layer) {
      let tinted = layer_model.tinted(tint_of(color));
      push_sprite(batch, &tinted, (centre, spin, size), light);
    }
  }
  true
}

/// Adds the destroy overlay of stage `stage` on the block at `pos` to
/// `batch`: the stage's tile on every face of the shape that the aim meets
/// and the outline shows (R155, R631). Nothing is added where the block is
/// not loaded.
///
/// The owner (28 December 2026), who dug a layer of snow: "the breaking
/// graphic is showing the full block, but should be using the hitbox"
/// (R708).
pub(crate) fn push_crack(
  batch: &mut TexturedBatch,
  pos: BlockPos,
  stage: u8,
  atlas: &TextureAtlas,
  world: &World,
) {
  let Some(state) = world.block(pos) else {
    return;
  };
  let tile = atlas.destroy_tile(stage).index() as u32;
  let blocks = &world.content().blocks;
  let shape = blocks.shape(blocks.info(state).outline);
  let light = light_at(world, pos);
  push_crack_boxes(batch, pos, shape, tile, light);
}

/// Adds the tile `tile` on every face of the boxes `shape`, in cell units,
/// of the block at `pos`, a little before the faces of the block itself.
/// Each face shows the part of the tile that lies on it in the cell, so the
/// cracks are as large on a slab as on a cube (R708).
fn push_crack_boxes(
  batch: &mut TexturedBatch,
  pos: BlockPos,
  shape: &[Aabb],
  tile: u32,
  light: (f32, f32),
) {
  let corner =
    Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  let grow = Vec3::new(CRACK_GROW, CRACK_GROW, CRACK_GROW);
  for cell in shape {
    let low = corner + cell.min - grow;
    let high = corner + cell.max + grow;
    let corners = box_corners(low, high);
    batch.push_cell_box(corners, *cell, [tile; 6], light, NO_TINT);
  }
}

/// The atlas tiles of the six faces of `block`, in the order the batch
/// takes them: Up, Down, North, South, West, East (R156).
pub(crate) fn block_face_tiles(block: BlockId) -> [u32; 6] {
  FACES.map(|f| {
    let front = Front {
      direction: Direction::North,
      lit: false,
    };
    TextureId::for_oriented(block, f, None, Some(front)).index() as u32
  })
}

/// The block and sky light of cell `pos`, from 0 to 15. A cell that is
/// not loaded is dark, as the mesher reads it (R156).
pub(crate) fn light_at(world: &World, pos: BlockPos) -> (f32, f32) {
  let block = match world.block_light(pos) {
    Some(level) => f32::from(level),
    None => UNLOADED_LIGHT,
  };
  let sky = match world.sky_light(pos) {
    Some(level) => f32::from(level),
    None => UNLOADED_LIGHT,
  };
  (block, sky)
}

/// Adds the boxes of a dropped block to `batch`: each box, in cell units,
/// is scaled to the dropped cube of edge `DROP_CUBE` times `size`,
/// centred on `centre`, and turned by `spin` about the vertical axis
/// (R156, R183, R537). `place` is `(centre, spin, size)`.
fn push_dropped_boxes(
  batch: &mut TexturedBatch,
  boxes: &[Aabb],
  tiles: [u32; 6],
  place: (Vec3, f64, f64),
  light: (f32, f32),
) {
  let (centre, spin, size) = place;
  let edge = DROP_CUBE * size;
  for cell in boxes {
    let low = centre + (cell.min - CELL_CENTRE) * edge;
    let high = centre + (cell.max - CELL_CENTRE) * edge;
    let corners = box_corners(low, high).map(|p| turn_y(p, centre, spin));
    batch.push_cell_box(corners, *cell, tiles, light, NO_TINT);
  }
}

/// Adds the sprite model of a dropped item to `batch`: each triangle of
/// `model`, placed by `dropped_placement` for `place`, which is
/// `(centre, spin, size)`, with the light `light` as (block, sky) (R156,
/// R161, R537). The placement is made once for the item and used for
/// every corner (lag stage 27).
pub(crate) fn push_sprite(
  batch: &mut TexturedBatch,
  model: &ItemModel,
  place: (Vec3, f64, f64),
  light: (f32, f32),
) {
  let (centre, spin, size) = place;
  let place = dropped_placement(spin, centre, size);
  for tri in model.triangles() {
    batch.push_triangle(TexturedTriangle {
      corners: tri.corners.map(&place),
      block_light: light.0,
      sky_light: light.1,
      ..*tri
    });
  }
}

/// The placement of a dropped sprite item as a function of the model
/// point: the ground display of a flat item, then a turn by `spin` about
/// the vertical axis through the origin, then a move to `centre` (R156,
/// R161). The display is made `size` times as large, `size` being 1 for a
/// dropped item (R537). The sines and cosines of the display and of the
/// spin are taken once, here, so each corner of the item costs only
/// products and sums (lag stage 27).
fn dropped_placement(
  spin: f64,
  centre: Vec3,
  size: f64,
) -> impl Fn(Vec3) -> Vec3 {
  let pose = GROUND_FLAT.placement();
  let turn = spin.sin_cos();
  move |p| turned_y(pose(p) * size, turn) + centre
}

/// `p` turned about the vertical axis through `centre` by `angle`.
fn turn_y(p: Vec3, centre: Vec3, angle: f64) -> Vec3 {
  centre + turned_y(p - centre, angle.sin_cos())
}

/// `d` turned about the vertical axis through the origin by the angle of
/// sine `s` and cosine `c`.
fn turned_y(d: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(d.x * c + d.z * s, d.y, -d.x * s + d.z * c)
}

/// Whether the item of a block of `model` is drawn as boxes with the
/// block's face tiles: the whole cell or the block's own shape. Other
/// models, such as torches, are drawn as their item sprite (R167, R183). A
/// shulker box is a code-made model, not a flat picture (L6093), so its
/// item is a cube (R248).
pub(crate) fn is_box_model(model: BlockModel) -> bool {
  is_whole_cell(model) || is_shaped(model)
}

/// Whether the item of a block of `model` is drawn as the whole cell.
fn is_whole_cell(model: BlockModel) -> bool {
  matches!(
    model,
    BlockModel::Cube
      | BlockModel::Column
      | BlockModel::Fluid
      | BlockModel::ShulkerBox
  )
}

/// Whether the item of a block of `model` is drawn as the boxes of the
/// block: the slabs and stairs (R183), and the shaped blocks that a pack
/// has no flat picture of (R556).
fn is_shaped(model: BlockModel) -> bool {
  matches!(
    model,
    BlockModel::Slab
      | BlockModel::Stairs
      | BlockModel::Fence
      | BlockModel::FenceGate
      | BlockModel::Wall
      | BlockModel::Button
      | BlockModel::PressurePlate
      | BlockModel::WeightedPressurePlate
      | BlockModel::Carpet
      | BlockModel::SnowLayer
      | BlockModel::Farmland
      | BlockModel::Trapdoor
      | BlockModel::Bed
      | BlockModel::Chest
      | BlockModel::Anvil
      | BlockModel::EnchantingTable
      | BlockModel::EndPortalFrame
      | BlockModel::Composter
      | BlockModel::Pedestal
      | BlockModel::StandingBanner
  )
}

/// The boxes a block is drawn with, in cell units. The shaped models use
/// the boxes of their default state (L1552, L1553). The other box models
/// are the whole cell, as the mesher draws them (R183).
///
/// # Panics
///
/// When `block` is not a box model.
pub(crate) fn block_boxes(content: &Content, block: BlockId) -> &[Aabb] {
  let def = content.blocks.def(block);
  assert!(
    is_box_model(def.model),
    "{} is not drawn as boxes",
    def.name
  );
  if is_shaped(def.model) {
    let info = content.blocks.info(def.default_state);
    content.blocks.shape(info.drawn)
  } else {
    std::slice::from_ref(&UNIT_BOX)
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
  use haiku_content::{BlockKind, WoodType};
  use haiku_core::{DimensionId, Rng};
  use haiku_mobs::{EntityKind, EntityStore};

  /// The placement of one corner of a dropped sprite item as it was
  /// before lag stage 27, kept as the reference of the placement test:
  /// the display and the turn take their sines and cosines again for
  /// every corner.
  fn placed_per_corner(p: Vec3, spin: f64, centre: Vec3) -> Vec3 {
    let placed = GROUND_FLAT.apply(p);
    turn_y(placed, Vec3::ZERO, spin) + centre
  }

  #[test]
  fn r708_the_cracks_lie_on_the_shape_of_the_block() {
    // A layer of snow, and a stair of two boxes.
    let snow = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.125, 1.0));
    let step = Aabb::new(Vec3::new(0.5, 0.5, 0.0), Vec3::new(1.0, 1.0, 1.0));
    let slab = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.5, 1.0));
    let pos = BlockPos::new(-3, 70, 12);
    let corner = Vec3::new(-3.0, 70.0, 12.0);
    for shape in [vec![snow], vec![slab, step], Vec::new()] {
      let mut batch = TexturedBatch::new();
      push_crack_boxes(&mut batch, pos, &shape, 7, (15.0, 15.0));
      let faces = batch.triangles();
      assert_eq!(faces.len(), 12 * shape.len());
      for (own, cell) in faces.chunks(12).zip(&shape) {
        for at in own.iter().flat_map(|tri| tri.corners) {
          let low = at - corner - cell.min;
          let high = cell.max - (at - corner);
          for off in [low.x, low.y, low.z, high.x, high.y, high.z] {
            assert!(off >= -CRACK_GROW - 1e-9, "{at:?} of {cell:?}");
          }
        }
      }
    }
  }

  #[test]
  fn r708_cracks_are_as_large_on_a_thin_block_as_on_a_cube() {
    // The side of a layer of two sixteenths shows two sixteenths of the
    // tile, and its top all of it.
    let snow = Aabb::new(Vec3::ZERO, Vec3::new(1.0, 0.125, 1.0));
    let mut batch = TexturedBatch::new();
    let pos = BlockPos::new(0, 0, 0);
    push_crack_boxes(&mut batch, pos, &[snow], 7, (15.0, 15.0));
    let spread = |face: usize, lane: usize| {
      let own = &batch.triangles()[2 * face..2 * face + 2];
      let all = || own.iter().flat_map(|t| t.uv).map(|uv| uv[lane]);
      let most = all().fold(f32::MIN, f32::max);
      most - all().fold(f32::MAX, f32::min)
    };
    assert!((spread(0, 0) - 1.0).abs() < 1e-6);
    assert!((spread(0, 1) - 1.0).abs() < 1e-6);
    for side in 2..6 {
      assert!((spread(side, 0) - 1.0).abs() < 1e-6, "side {side}");
      assert!((spread(side, 1) - 0.125).abs() < 1e-6, "side {side}");
    }
  }

  /// A viewer in the Overworld at the origin, facing +Z, at time 0.
  fn view() -> NeedleView {
    NeedleView::new(Vec3::ZERO, 0.0, Some(DimensionId::Overworld), 0.0)
  }

  #[test]
  fn the_face_order_is_the_batch_order() {
    assert_eq!(FACES[0], Direction::Up);
    assert_eq!(FACES[5], Direction::East);
  }

  #[test]
  fn a_turned_point_keeps_its_height_and_distance() {
    let centre = Vec3::new(4.0, 2.0, 4.0);
    let p = Vec3::new(5.0, 3.0, 4.0);
    let turned = turn_y(p, centre, 1.0);
    assert!((turned.y - p.y).abs() < 1e-12);
    let before = (p - centre).horizontal_length();
    let after = (turned - centre).horizontal_length();
    assert!((before - after).abs() < 1e-12);
  }

  #[test]
  fn a_stairs_block_is_drawn_as_boxes_and_a_torch_is_not() {
    let content = Content::get();
    let stairs = content.blocks.id(BlockKind::WoodStairs(WoodType::Oak));
    let torch = content.blocks.id(BlockKind::Torch);
    assert!(is_box_model(content.blocks.def(stairs).model));
    assert!(!is_box_model(content.blocks.def(torch).model));
    assert!(block_boxes(content, stairs).len() > 1);
  }

  #[test]
  fn r248_a_shulker_box_is_drawn_as_one_cube() {
    let content = Content::get();
    let shulker = content.blocks.id(BlockKind::ShulkerBox);
    assert!(is_box_model(content.blocks.def(shulker).model));
    assert_eq!(block_boxes(content, shulker), &[UNIT_BOX]);
  }

  #[test]
  fn a_dropped_stairs_block_has_six_textured_faces_per_box() {
    let content = Content::get();
    let stairs = content.blocks.id(BlockKind::WoodStairs(WoodType::Oak));
    let boxes = block_boxes(content, stairs);
    let tiles = block_face_tiles(stairs);
    let mut batch = TexturedBatch::new();
    let light = (15.0, 15.0);
    let place = (Vec3::ZERO, 0.0, 1.0);
    push_dropped_boxes(&mut batch, boxes, tiles, place, light);
    // A face is two triangles; each box gives its six faces in order.
    assert_eq!(batch.triangles().len(), 12 * boxes.len());
    for (i, face) in batch.triangles().chunks(2).enumerate() {
      let tile = tiles[i % 6];
      assert!(face.iter().all(|t| t.tile == tile), "face {i} has tile");
    }
  }

  #[test]
  fn a_dropped_stairs_item_is_drawn_as_textured_boxes() {
    let content = Content::get();
    let kind = BlockKind::WoodStairs(WoodType::Oak);
    let stairs = content.blocks.id(kind);
    let world = World::new(0, Rng::new(1), content);
    let atlas = TextureAtlas::build(content);
    let mut store = EntityStore::new(content);
    let stack = ItemStack::of(ItemKind::Block(kind), 1, content);
    let pos = Vec3::new(0.5, 70.0, 0.5);
    let id = store.throw_item(stack, pos, Vec3::ZERO, None);
    let entity = store.get(id).expect("the item was thrown");
    let EntityKind::Item(item) = &entity.kind else {
      panic!("the thrown stack is not an item entity");
    };
    let mut batch = TexturedBatch::new();
    let drawn = push_dropped_item(
      &mut batch,
      entity,
      &item.stack,
      0.0,
      &atlas,
      (&world, &view()),
    );
    assert!(drawn, "stairs fell back to the flat sprite path");
    let boxes = block_boxes(content, stairs);
    assert_eq!(batch.triangles().len(), 12 * boxes.len());
  }

  #[test]
  fn a_sprite_placed_once_lands_where_each_corner_was_placed() {
    // A sprite of scattered texels, so the model has many corners.
    let texels: Vec<u32> = (0..TILE_SIDE * TILE_SIDE)
      .map(|i| {
        if i.is_multiple_of(3) {
          0xFF_00_00_00
        } else {
          0
        }
      })
      .collect();
    let model = ItemModel::from_texels(&texels, 7);
    let centre = Vec3::new(-203.25, 71.5, 1034.75);
    let light = (3.0, 12.0);
    for age in [0.0, 1.0, 37.0, 1234.0, 6000.0] {
      let spin = age * DROP_SPIN_PER_TICK;
      let mut batch = TexturedBatch::new();
      let place = (centre, spin, 1.0);
      push_sprite(&mut batch, &model, place, light);
      assert_eq!(batch.triangles().len(), model.triangles().len());
      for (placed, tri) in batch.triangles().iter().zip(model.triangles()) {
        for (new, &p) in placed.corners.iter().zip(&tri.corners) {
          let old = placed_per_corner(p, spin, centre);
          assert!(
            (*new - old).length() < 1e-9,
            "age {age}: {new:?} is not {old:?}"
          );
        }
        // Only the corners and the light of a triangle change.
        assert_eq!((placed.block_light, placed.sky_light), light);
        assert_eq!((placed.uv, placed.tile), (tri.uv, tri.tile));
        assert_eq!((placed.shade, placed.tint), (tri.shade, tri.tint));
      }
    }
  }

  #[test]
  fn a_dropped_sprite_item_is_drawn_as_its_model() {
    let content = Content::get();
    // A pack whose stick is a full tile of one opaque colour.
    let data = vec![0xFF_u8; (TILE_SIDE * TILE_SIDE * 4) as usize];
    let png = encode_png(TILE_SIDE, TILE_SIDE, png::ColorType::Rgba, &data);
    let files = vec![("stick.png".to_string(), png)];
    let pack = TexturePack::from_files(content, Vec::new(), files)
      .expect("the sprite loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let world = World::new(0, Rng::new(1), content);
    let mut store = EntityStore::new(content);
    let stack = ItemStack::of(ItemKind::Stick, 1, content);
    let pos = Vec3::new(0.5, 70.0, 0.5);
    let id = store.throw_item(stack, pos, Vec3::ZERO, None);
    let entity = store.get(id).expect("the item was thrown");
    let EntityKind::Item(item) = &entity.kind else {
      panic!("the thrown stack is not an item entity");
    };
    let mut batch = TexturedBatch::new();
    let drawn = push_dropped_item(
      &mut batch,
      entity,
      &item.stack,
      0.0,
      &atlas,
      (&world, &view()),
    );
    assert!(drawn, "the stick fell back to the flat cube");
    // Two triangles each for the front and the back, and two for each
    // of the 128 texel edges of the border. A quad per texel gave 4,352.
    assert_eq!(batch.triangles().len(), 260);
    // The item lies within its ground display of half a block around
    // where it was thrown.
    for tri in batch.triangles() {
      for p in tri.corners {
        assert!((p - pos).length() < 1.0, "{p:?} is far from the item");
      }
    }
  }

  #[test]
  fn r537_a_floating_stack_scales_about_its_centre() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stack = ItemStack::of(
      ItemKind::Block(BlockKind::WoodStairs(WoodType::Oak)),
      1,
      content,
    );
    let centre = Vec3::new(3.5, 71.0, 3.5);
    let light = (15.0, 15.0);
    let mut one = TexturedBatch::new();
    let mut big = TexturedBatch::new();
    let v = view();
    assert!(push_floating_stack(
      &mut one,
      &stack,
      (centre, 0.0, 1.0),
      light,
      &atlas,
      (content, &v)
    ));
    assert!(push_floating_stack(
      &mut big,
      &stack,
      (centre, 0.0, 2.0),
      light,
      &atlas,
      (content, &v)
    ));
    assert_eq!(one.triangles().len(), big.triangles().len());
    for (a, b) in one.triangles().iter().zip(big.triangles()) {
      for (p, q) in a.corners.iter().zip(&b.corners) {
        let want = centre + (*p - centre) * 2.0;
        assert!((*q - want).length() < 1e-9, "{q:?} is not {want:?}");
      }
    }
  }

  #[test]
  fn r537_a_floating_sprite_scales_with_its_size() {
    let content = Content::get();
    let data = vec![0xFF_u8; (TILE_SIDE * TILE_SIDE * 4) as usize];
    let png = encode_png(TILE_SIDE, TILE_SIDE, png::ColorType::Rgba, &data);
    let files = vec![("stick.png".to_string(), png)];
    let pack = TexturePack::from_files(content, Vec::new(), files)
      .expect("the sprite loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let stack = ItemStack::of(ItemKind::Stick, 1, content);
    let v = view();
    let at = |size: f64| {
      let mut batch = TexturedBatch::new();
      let place = (Vec3::ZERO, 0.3, size);
      assert!(push_floating_stack(
        &mut batch,
        &stack,
        place,
        (0.0, 0.0),
        &atlas,
        (content, &v)
      ));
      batch
    };
    let (small, large) = (at(1.0), at(1.5));
    assert_eq!(small.triangles().len(), large.triangles().len());
    for (a, b) in small.triangles().iter().zip(large.triangles()) {
      for (p, q) in a.corners.iter().zip(&b.corners) {
        assert!((*q - *p * 1.5).length() < 1e-9);
      }
    }
  }

  #[test]
  fn r537_a_floating_compass_shows_its_needle_picture() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let stack = ItemStack::of(ItemKind::EnderCompass, 1, content);
    // An unbound compass spins: at time 5 it shows picture 5.
    let spinning =
      NeedleView::new(Vec3::ZERO, 0.0, Some(DimensionId::Overworld), 5.0);
    let mut batch = TexturedBatch::new();
    assert!(push_floating_stack(
      &mut batch,
      &stack,
      (Vec3::ZERO, 0.0, 1.0),
      (3.0, 4.0),
      &atlas,
      (content, &spinning)
    ));
    let tile = atlas.compass_tile(5).index() as u32;
    assert!(!batch.triangles().is_empty());
    for tri in batch.triangles() {
      assert_eq!(tri.tile, tile);
      assert_eq!((tri.block_light, tri.sky_light), (3.0, 4.0));
    }
  }

  #[test]
  fn r537_a_compass_that_has_arrived_shines_at_full_light() {
    let content = Content::get();
    let atlas = TextureAtlas::build(content);
    let door = haiku_core::BlockPos::new(2, 70, 2);
    let target = haiku_items::CompassTarget {
      door,
      dimension: DimensionId::Overworld,
    };
    let stack = ItemStack::of(ItemKind::EnderCompass, 1, content)
      .with_compass(target, content);
    let mut batch = TexturedBatch::new();
    assert!(push_floating_stack(
      &mut batch,
      &stack,
      (Vec3::ZERO, 0.0, 1.0),
      (0.0, 0.0),
      &atlas,
      (content, &view())
    ));
    let glow = atlas.compass_tile(GLOW_FRAME).index() as u32;
    for tri in batch.triangles() {
      assert_eq!(tri.tile, glow);
      assert_eq!((tri.block_light, tri.sky_light), (15.0, 15.0));
    }
  }

  #[test]
  fn r590_the_shimmer_lies_over_a_floating_item_that_is_enchanted() {
    use haiku_content::Enchantment;
    let content = Content::get();
    let files = vec![("stick.png".to_string(), flat_png([0x20; 3]))];
    let pack =
      TexturePack::from_files(content, Vec::new(), files).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let drawn = |stack: &ItemStack| {
      let mut batch = TexturedBatch::new();
      // What is in the batch already keeps its look.
      batch.push_quad([Vec3::ZERO; 4], 0, (0.0, 0.0), 1.0, NO_TINT);
      assert!(push_floating_stack(
        &mut batch,
        stack,
        (Vec3::ZERO, 0.0, 1.0),
        (0.0, 0.0),
        &atlas,
        (content, &view())
      ));
      batch
    };
    // A sprite, and a block that is drawn as its boxes.
    let planks = ItemKind::Block(BlockKind::Planks(WoodType::Oak));
    for kind in [ItemKind::Stick, planks] {
      let plain = ItemStack::of(kind, 1, content);
      let mut cursed = plain.clone();
      cursed.enchants.push((Enchantment::CurseOfVanishing, 1));
      let (still, lit) = (drawn(&plain), drawn(&cursed));
      assert!(still.triangles().iter().all(|tri| !tri.shimmers));
      let (before, item) = lit.triangles().split_at(2);
      assert!(before.iter().all(|tri| !tri.shimmers), "{kind:?}");
      assert!(!item.is_empty() && item.iter().all(|tri| tri.shimmers));
      assert_eq!(lit.triangles().len(), still.triangles().len());
    }
  }

  /// The PNG of a 16 by 16 sprite of one opaque `colour`.
  fn flat_png(colour: [u8; 3]) -> Vec<u8> {
    let data: Vec<u8> = (0..256)
      .flat_map(|_| [colour[0], colour[1], colour[2], 0xFF])
      .collect();
    encode_png(16, 16, png::ColorType::Rgba, &data)
  }

  #[test]
  fn r547_a_dropped_potion_draws_its_liquid_in_the_colour_of_the_potion() {
    let content = Content::get();
    let files = vec![
      ("potion.png".to_string(), flat_png([0x20, 0x20, 0x20])),
      ("potion_overlay.png".to_string(), flat_png([0xFF, 0xFF, 0xFF])),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), files).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let healing = haiku_content::PotionType::new(
      haiku_content::PotionBase::Healing,
      haiku_content::PotionTier::Normal,
    );
    let stack = ItemStack::of(ItemKind::Potion, 1, content)
      .with_potion(healing, content);
    let mut batch = TexturedBatch::new();
    assert!(push_floating_stack(
      &mut batch,
      &stack,
      (Vec3::ZERO, 0.0, 1.0),
      (0.0, 0.0),
      &atlas,
      (content, &view())
    ));
    let (liquid_tile, _) = atlas.liquid(0).expect("the liquid layer");
    let liquid = liquid_tile.index() as u32;
    let layer: Vec<_> =
      batch.triangles().iter().filter(|t| t.tile == liquid).collect();
    assert_eq!(layer.len(), 4, "a front and a back");
    let color = healing.color(None);
    for tri in &layer {
      assert_eq!(tri.tint, crate::potion_look::tint_of(color));
    }
    let bottle = batch.triangles().iter().filter(|t| t.tile != liquid);
    for tri in bottle {
      assert_eq!(tri.tint, NO_TINT, "the glass is not tinted");
    }
  }

  #[test]
  fn r566_a_dropped_dyed_piece_draws_its_three_pictures_in_their_colours() {
    use haiku_content::{
      ArmorMaterial, ArmorPiece, ArmorTrim, TrimMaterial, TrimPattern,
    };
    let content = Content::get();
    let white = || flat_png([0xFF, 0xFF, 0xFF]);
    // The stitches are the right half, so the leather shows on the left.
    let half: Vec<u8> = (0..256)
      .flat_map(|i| [0xFF, 0xFF, 0xFF, if i % 16 < 8 { 0 } else { 0xFF }])
      .collect();
    let half = encode_png(16, 16, png::ColorType::Rgba, &half);
    let files = vec![
      ("leather_boots.png".to_string(), white()),
      ("leather_boots_overlay.png".to_string(), half),
      ("boots_trim.png".to_string(), white()),
    ];
    let pack =
      TexturePack::from_files(content, Vec::new(), files).expect("loads");
    let atlas = TextureAtlas::with_pack(content, &pack);
    let dye = haiku_core::Rgb::from_hex(0xFE_D8_3D);
    let trim = ArmorTrim {
      pattern: TrimPattern::Tide,
      material: TrimMaterial::Emerald,
    };
    let kind = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Leather);
    let stack = ItemStack::of(kind, 1, content)
      .with_dyed(dye, content)
      .with_trim(trim, content);
    let layers = look_layers(&stack, content, &atlas);
    assert_eq!(layers.len(), 3, "the leather, the stitches and the trim");
    let mut batch = TexturedBatch::new();
    assert!(push_floating_stack(
      &mut batch,
      &stack,
      (Vec3::ZERO, 0.0, 1.0),
      (0.0, 0.0),
      &atlas,
      (content, &view())
    ));
    let mut seen = 0;
    for layer in &layers {
      let tile = layer.tile.index() as u32;
      let drawn = batch.triangles().iter().filter(|t| t.tile == tile);
      let tints: Vec<[f32; 3]> = drawn.map(|t| t.tint).collect();
      assert_eq!(tints.len(), layer.model.triangles().len());
      assert!(!tints.is_empty(), "each picture is drawn");
      let want = tint_of(layer.tint);
      assert!(tints.iter().all(|&tint| tint == want), "{want:?}");
      seen += tints.len();
    }
    assert_eq!(seen, batch.triangles().len(), "nothing else is drawn");
    assert_eq!(layers[0].tint, dye);
    assert_eq!(tint_of(layers[1].tint), NO_TINT, "the stitches");
  }
}
