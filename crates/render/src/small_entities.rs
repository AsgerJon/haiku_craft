//! The small entities drawn with the pictures of the resource pack: lit
//! TNT, falling blocks, thrown items, arrows and experience orbs (R556).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, ItemKind, ThrownKind};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_mobs::{Entity, EntityKind};
use haiku_world::World;

use crate::entity_model::{arrow_pose, tnt_flashes, ARROW_HALF_LENGTH};
use crate::texture_atlas::TextureAtlas;
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::{
  block_boxes, block_face_tiles, is_box_model, light_at, push_sprite,
};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// No tint.
const PLAIN: [f32; 3] = [1.0; 3];

/// Half the height of an arrow's picture, which is 16 units long and 5 high,
/// in blocks.
const ARROW_HALF_HEIGHT: f64 = 0.14;

/// The shade of the arrow's planes and of the pictures that face the eye.
const FLAT_SHADE: f32 = 1.0;

/// The size of a thrown item, as a share of a dropped one (own value).
const THROWN_SIZE: f64 = 0.8;

/// Half the side of an experience orb, in blocks (own value).
const ORB_HALF: f64 = 0.15;

/// The colours between which an experience orb pulses, red, green and blue
/// from 0 to 1 (own values: yellow and green).
const ORB_TINTS: [[f32; 3]; 2] = [[0.85, 1.0, 0.2], [0.25, 1.0, 0.2]];

/// How fast an experience orb pulses, in radians per tick (own value).
const ORB_PULSE: f64 = 0.3;

/// Half the light levels an experience orb glows with.
const ORB_LIGHT: (f32, f32) = (12.0, 15.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds `entity` to `batch` at `partial` of the way to the next tick, when
/// it is one of the small entities and `atlas` has its picture. `eye` is
/// the viewer's eye, which the flat pictures face. Returns false for any
/// other entity, which is then drawn as before.
pub(crate) fn push_small_entity(
  batch: &mut TexturedBatch,
  entity: &Entity,
  partial: f32,
  eye: Vec3,
  (atlas, world): (&TextureAtlas, &World),
) -> bool {
  let content = world.content();
  let feet = entity.body.lerp_pos(partial);
  let aabb = entity.body.aabb();
  let half = 0.5 * (aabb.max.y - aabb.min.y);
  let middle = feet + Vec3::new(0.0, half, 0.0);
  let light = light_at(world, BlockPos::containing(middle));
  match &entity.kind {
    // The white flash of a short fuse stays the plain cube.
    EntityKind::PrimedTnt(tnt) if !tnt_flashes(tnt.fuse) => {
      push_block(batch, content, BlockKind::Tnt, feet, light)
    }
    EntityKind::FallingBlock(falling) => {
      let kind = content.blocks.kind_of(falling.state);
      push_block(batch, content, kind, feet, light)
    }
    EntityKind::EnderPearl(_) => {
      let item = ItemKind::EnderPearl;
      push_thrown(batch, (atlas, content), item, (middle, eye), light)
    }
    EntityKind::Thrown(thrown) => {
      let item = match thrown.kind {
        ThrownKind::Snowball => ItemKind::Snowball,
        ThrownKind::Egg => ItemKind::Egg,
        ThrownKind::FireCharge => ItemKind::FireCharge,
        ThrownKind::WindCharge => ItemKind::WindCharge,
        ThrownKind::ExperienceBottle => ItemKind::ExperienceBottle,
        ThrownKind::EyeOfEnder => ItemKind::EyeOfEnder,
      };
      push_thrown(batch, (atlas, content), item, (middle, eye), light)
    }
    EntityKind::Arrow(_) => {
      let Some(tile) = atlas.arrow_tile() else {
        return false;
      };
      let (centre, along) = arrow_pose(entity, partial);
      push_arrow(batch, centre, along, tile.index() as u32, light);
      true
    }
    EntityKind::ExperienceOrb(_) => {
      let Some(tile) = atlas.orb_tile() else {
        return false;
      };
      let age = f64::from(entity.age) + f64::from(partial);
      let centre = feet + Vec3::new(0.0, ORB_HALF, 0.0);
      push_orb(batch, centre, eye, age, tile.index() as u32);
      true
    }
    _ => false,
  }
}

/// Adds a block of `kind` standing on `feet`, as its boxes. Returns false
/// for a block that is not drawn as boxes.
fn push_block(
  batch: &mut TexturedBatch,
  content: &Content,
  kind: BlockKind,
  feet: Vec3,
  light: (f32, f32),
) -> bool {
  let block = content.blocks.id(kind);
  if !is_box_model(content.blocks.def(block).model) {
    return false;
  }
  let corner = feet - Vec3::new(0.5, 0.0, 0.5);
  let tiles = block_face_tiles(block);
  for cell in block_boxes(content, block) {
    let cell: Aabb = *cell;
    let corners = box_corners(corner + cell.min, corner + cell.max);
    batch.push_cell_box(corners, cell, tiles, light, PLAIN);
  }
  true
}

/// Adds the sprite of `item` at `place.0`, turned toward the eye at
/// `place.1`. Returns false when the pack has no sprite of it.
fn push_thrown(
  batch: &mut TexturedBatch,
  (atlas, content): (&TextureAtlas, &Content),
  item: ItemKind,
  place: (Vec3, Vec3),
  light: (f32, f32),
) -> bool {
  let Some(model) = atlas.item_model(content.items.id(item)) else {
    return false;
  };
  let (centre, eye) = place;
  let spin = (eye.x - centre.x).atan2(eye.z - centre.z);
  push_sprite(batch, model, (centre, spin, THROWN_SIZE), light);
  true
}

/// Adds an arrow at `centre` that points along the unit vector `along`: two
/// planes crossed along its shaft, with the feathers behind.
fn push_arrow(
  batch: &mut TexturedBatch,
  centre: Vec3,
  along: Vec3,
  tile: u32,
  light: (f32, f32),
) {
  // Any way across the shaft serves; one that points straight up has none
  // of its own.
  let upward = if along.y.abs() > 0.99 {
    Vec3::new(1.0, 0.0, 0.0)
  } else {
    Vec3::new(0.0, 1.0, 0.0)
  };
  let side = along.cross(upward).normalized();
  let up = side.cross(along);
  let (tail, tip) = (along * -ARROW_HALF_LENGTH, along * ARROW_HALF_LENGTH);
  for across in [up + side, up - side] {
    let high = across * (ARROW_HALF_HEIGHT * 0.5_f64.sqrt());
    let quad = [
      centre + tail + high,
      centre + tip + high,
      centre + tip - high,
      centre + tail - high,
    ];
    push_two_sided(batch, quad, tile, light, PLAIN);
  }
}

/// Adds an experience orb at `centre` that faces `eye`.
fn push_orb(
  batch: &mut TexturedBatch,
  centre: Vec3,
  eye: Vec3,
  age: f64,
  tile: u32,
) {
  let to_eye = eye - centre;
  if to_eye.length() < 1e-6 {
    return;
  }
  let side = Vec3::new(to_eye.z, 0.0, -to_eye.x);
  let side = if side.length() < 1e-6 {
    Vec3::new(1.0, 0.0, 0.0)
  } else {
    side.normalized()
  };
  let up = to_eye.normalized().cross(side);
  let (right, high) = (side * ORB_HALF, up * ORB_HALF);
  let quad = [
    centre - right + high,
    centre + right + high,
    centre + right - high,
    centre - right - high,
  ];
  let t = (0.5 + 0.5 * (age * ORB_PULSE).sin()) as f32;
  let [a, b] = ORB_TINTS;
  let tint = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
  push_two_sided(batch, quad, tile, ORB_LIGHT, tint);
}

/// Adds `quad`, whose corners run around it from the top left of its
/// picture, with `tile` on both sides.
fn push_two_sided(
  batch: &mut TexturedBatch,
  quad: [Vec3; 4],
  tile: u32,
  light: (f32, f32),
  tint: [f32; 3],
) {
  const UV: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
  batch.push_quad_uv(quad, UV, tile, light, FLAT_SHADE, tint);
  let mut back = quad;
  back.reverse();
  let mut uv = UV;
  uv.reverse();
  batch.push_quad_uv(back, uv, tile, light, FLAT_SHADE, tint);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r556_an_arrow_spans_its_length_along_its_flight() {
    let mut batch = TexturedBatch::new();
    for along in [
      Vec3::new(0.0, 0.0, 1.0),
      Vec3::new(0.0, 1.0, 0.0),
      Vec3::new(0.6, 0.0, -0.8),
    ] {
      batch.clear();
      push_arrow(&mut batch, Vec3::ZERO, along, 3, (15.0, 15.0));
      assert_eq!(batch.triangles().len(), 8, "two planes, two sides each");
      for tri in batch.triangles() {
        for (p, uv) in tri.corners.iter().zip(tri.uv) {
          let wanted = (f64::from(uv[0]) - 0.5) * 2.0 * ARROW_HALF_LENGTH;
          assert!((p.dot(along) - wanted).abs() < 1e-6, "{p:?} {uv:?}");
        }
      }
    }
  }

  #[test]
  fn r556_an_orb_faces_the_eye() {
    let mut batch = TexturedBatch::new();
    let eye = Vec3::new(3.0, 2.0, -1.0);
    push_orb(&mut batch, Vec3::ZERO, eye, 0.0, 1);
    for tri in batch.triangles() {
      for p in tri.corners {
        assert!(p.dot(eye).abs() < 1e-9, "{p:?} is off the facing plane");
      }
    }
  }
}
