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

use crate::display_pose::GROUND_FLAT;
use crate::item_model::ItemModel;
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
/// then drawn as the flat cube (R156).
pub(crate) fn push_dropped_item(
  batch: &mut TexturedBatch,
  entity: &Entity,
  stack: &ItemStack,
  partial: f32,
  atlas: &TextureAtlas,
  world: &World,
) -> bool {
  let c = world.content();
  let kind = stack.def(c).kind;
  let feet = entity.body.lerp_pos(partial);
  let age = f64::from(entity.age);
  let bob =
    DROP_BOB_SHARE * DROP_CUBE + DROP_BOB_AMPLITUDE * (age * 0.1).sin();
  let centre = feet + Vec3::new(0.0, bob, 0.0);
  let spin = age * DROP_SPIN_PER_TICK;
  let light = light_at(world, BlockPos::containing(centre));
  if let ItemKind::Block(block_kind) = kind {
    let block = c.blocks.id(block_kind);
    if is_box_model(c.blocks.def(block).model) {
      let tiles = block_face_tiles(block);
      let boxes = block_boxes(c, block);
      push_dropped_boxes(batch, boxes, tiles, centre, spin, light);
      return true;
    }
  }
  let Some(model) = atlas.item_model(c.items.id(kind)) else {
    return false;
  };
  push_dropped_model(batch, model, centre, spin, light);
  true
}

/// Adds the destroy overlay of stage `stage` on the block at `pos` to
/// `batch`: a box around the block with the stage's tile on every face
/// (R155).
pub(crate) fn push_crack(
  batch: &mut TexturedBatch,
  pos: BlockPos,
  stage: u8,
  atlas: &TextureAtlas,
  world: &World,
) {
  let tile = atlas.destroy_tile(stage).index() as u32;
  let min = Vec3::new(
    f64::from(pos.x) - CRACK_GROW,
    f64::from(pos.y) - CRACK_GROW,
    f64::from(pos.z) - CRACK_GROW,
  );
  let max = min
    + Vec3::new(
      1.0 + 2.0 * CRACK_GROW,
      1.0 + 2.0 * CRACK_GROW,
      1.0 + 2.0 * CRACK_GROW,
    );
  let light = light_at(world, pos);
  batch.push_cube(min, max, [tile; 6], light, NO_TINT);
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
/// is scaled to the dropped cube of edge `DROP_CUBE` centred on `centre`,
/// and turned by `spin` about the vertical axis (R156, R183).
fn push_dropped_boxes(
  batch: &mut TexturedBatch,
  boxes: &[Aabb],
  tiles: [u32; 6],
  centre: Vec3,
  spin: f64,
  light: (f32, f32),
) {
  for cell in boxes {
    let low = centre + (cell.min - CELL_CENTRE) * DROP_CUBE;
    let high = centre + (cell.max - CELL_CENTRE) * DROP_CUBE;
    let corners = box_corners(low, high).map(|p| turn_y(p, centre, spin));
    batch.push_cell_box(corners, *cell, tiles, light, NO_TINT);
  }
}

/// Adds the sprite model of a dropped item to `batch`: each triangle of
/// `model`, placed by `dropped_placement` for `spin` and `centre`, with
/// the light `light` as (block, sky) (R156, R161). The placement is made
/// once for the item and used for every corner (lag stage 27).
fn push_dropped_model(
  batch: &mut TexturedBatch,
  model: &ItemModel,
  centre: Vec3,
  spin: f64,
  light: (f32, f32),
) {
  let place = dropped_placement(spin, centre);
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
/// R161). The sines and cosines of the display and of the spin are taken
/// once, here, so each corner of the item costs only products and sums
/// (lag stage 27).
fn dropped_placement(spin: f64, centre: Vec3) -> impl Fn(Vec3) -> Vec3 {
  let pose = GROUND_FLAT.placement();
  let turn = spin.sin_cos();
  move |p| turned_y(pose(p), turn) + centre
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

/// Whether a block model is drawn as boxes with its face tiles: a full
/// cube, a column, a fluid, a slab, stairs, or a shulker box. Other models,
/// such as torches, are drawn as their item sprite (R167, R183). A shulker
/// box is a code-made model, not a flat picture (L6093), so its item is a
/// cube (R248).
pub(crate) fn is_box_model(model: BlockModel) -> bool {
  matches!(
    model,
    BlockModel::Cube
      | BlockModel::Column
      | BlockModel::Fluid
      | BlockModel::Slab
      | BlockModel::Stairs
      | BlockModel::ShulkerBox
  )
}

/// The boxes a block is drawn with, in cell units. Slabs and stairs use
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
  match def.model {
    BlockModel::Slab | BlockModel::Stairs => {
      let info = content.blocks.info(def.default_state);
      content.blocks.shape(info.outline)
    }
    _ => std::slice::from_ref(&UNIT_BOX),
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
  use haiku_core::Rng;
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
    push_dropped_boxes(&mut batch, boxes, tiles, Vec3::ZERO, 0.0, light);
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
      &world,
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
      push_dropped_model(&mut batch, &model, centre, spin, light);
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
      &world,
    );
    assert!(drawn, "the stick fell back to the flat cube");
    // Two triangles each for the front and the back, and two for each
    // of the 64 texel edges of the border. A quad per texel gave 1,152.
    assert_eq!(batch.triangles().len(), 132);
    // The item lies within its ground display of half a block around
    // where it was thrown.
    for tri in batch.triangles() {
      for p in tri.corners {
        assert!((p - pos).length() < 1.0, "{p:?} is far from the item");
      }
    }
  }
}
