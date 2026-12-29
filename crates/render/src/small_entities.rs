//! The small entities drawn with the pictures of the resource pack: lit
//! TNT, falling blocks, thrown items, arrows and experience orbs (R556).
//! A thrown potion shows its liquid and a tipped arrow its head in the
//! colour of the potion, and an effect cloud is a ring of that colour
//! (R548).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, DyeColor, ItemKind, ThrownKind};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_items::ItemStack;
use haiku_mobs::{Entity, EntityKind};
use haiku_world::World;

use crate::entity_model::{arrow_pose, tnt_flashes, ARROW_HALF_LENGTH};
use crate::potion_look::{potion_look, tint_of};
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

/// Where the head of an arrow begins in its picture, as a share of its
/// length from the feathers: the last 3 of the 16 units are the head, as
/// measured in the arrow picture of the pack (R548).
const HEAD_START: f32 = 13.0 / 16.0;

/// The sides of the ring an effect cloud is drawn as (own value, R548).
const CLOUD_STEPS: u32 = 24;

/// The width of the ring of an effect cloud, in blocks, measured inward
/// from the cloud's radius (own value, R548).
const CLOUD_BAND: f64 = 0.35;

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
    EntityKind::EnderPearl(pearl) => {
      let item = if pearl.lasts {
        ItemKind::SuperEnderPearl
      } else {
        ItemKind::EnderPearl
      };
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
        ThrownKind::SplashPotion => ItemKind::SplashPotion,
        ThrownKind::LingeringPotion => ItemKind::LingeringPotion,
      };
      let place = (middle, eye);
      let drawn = push_thrown(batch, (atlas, content), item, place, light);
      // A thrown potion shows its liquid in the potion's colour (R548).
      if let (true, Some(stack)) = (drawn, &thrown.potion) {
        push_liquid(batch, (atlas, content), stack, place, light);
      }
      drawn
    }
    EntityKind::Arrow(arrow) => {
      let Some(tile) = atlas.arrow_tile() else {
        return false;
      };
      let (centre, along) = arrow_pose(entity, partial);
      let tile = tile.index() as u32;
      // The head of a tipped arrow shows the potion's colour (R548).
      match arrow.tip.as_ref().and_then(ItemStack::potion_color) {
        Some(color) => {
          let head = tint_of(color);
          push_tipped_arrow(batch, (centre, along), tile, light, head);
        }
        None => push_arrow(batch, centre, along, tile, light),
      }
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
    // An effect cloud is a ring of white wool in the potion's colour at
    // the cloud's radius, level with the middle of its height (R548).
    EntityKind::EffectCloud(cloud) => {
      let wool = content.blocks.id(BlockKind::Wool(DyeColor::White));
      let tile = block_face_tiles(wool)[0];
      let radius = 0.5 * (aabb.max.x - aabb.min.x);
      push_cloud(batch, middle, radius, tile, light, tint_of(cloud.color));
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
/// `place.1`, with the shimmer over an Experience Bottle (R590). Returns
/// false when the pack has no sprite of it.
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
  let start = batch.triangles().len();
  push_sprite(batch, model, (centre, spin, THROWN_SIZE), light);
  batch.shimmer_from(start, &ItemStack::of(item, 1, content), content);
  true
}

/// Adds the liquid of the thrown potion `stack` over its bottle at
/// `place.0`, turned toward the eye at `place.1` as `push_thrown` turns
/// the bottle, in the potion's colour (R548). Nothing is added when the
/// pack has no picture of the liquid.
fn push_liquid(
  batch: &mut TexturedBatch,
  (atlas, content): (&TextureAtlas, &Content),
  stack: &ItemStack,
  place: (Vec3, Vec3),
  light: (f32, f32),
) {
  let Some((layer, color)) = potion_look(stack, content) else {
    return;
  };
  let Some((_, model)) = atlas.liquid(layer) else {
    return;
  };
  let (centre, eye) = place;
  let spin = (eye.x - centre.x).atan2(eye.z - centre.z);
  let liquid = model.tinted(tint_of(color));
  push_sprite(batch, &liquid, (centre, spin, THROWN_SIZE), light);
}

/// Adds a tipped arrow at `pose.0` that points along the unit vector
/// `pose.1`, as `push_arrow` adds a plain one, with its head in the
/// colour `head` (R548). Each plane is drawn in two parts: the shaft with
/// the feathers as it is, and the head, the picture from `HEAD_START` on,
/// tinted.
fn push_tipped_arrow(
  batch: &mut TexturedBatch,
  pose: (Vec3, Vec3),
  tile: u32,
  light: (f32, f32),
  head: [f32; 3],
) {
  let (centre, along) = pose;
  // Any way across the shaft serves, as for the plain arrow.
  let upward = if along.y.abs() > 0.99 {
    Vec3::new(1.0, 0.0, 0.0)
  } else {
    Vec3::new(0.0, 1.0, 0.0)
  };
  let side = along.cross(upward).normalized();
  let up = side.cross(along);
  let (tail, tip) = (along * -ARROW_HALF_LENGTH, along * ARROW_HALF_LENGTH);
  let neck = tail + (tip - tail) * f64::from(HEAD_START);
  for across in [up + side, up - side] {
    let high = across * (ARROW_HALF_HEIGHT * 0.5_f64.sqrt());
    let shaft = [
      centre + tail + high,
      centre + neck + high,
      centre + neck - high,
      centre + tail - high,
    ];
    let point = [
      centre + neck + high,
      centre + tip + high,
      centre + tip - high,
      centre + neck - high,
    ];
    push_span(batch, shaft, (0.0, HEAD_START), tile, light, PLAIN);
    push_span(batch, point, (HEAD_START, 1.0), tile, light, head);
  }
}

/// Adds the ring of an effect cloud of `radius` around `middle`, flat and
/// `CLOUD_BAND` wide, with `tile` in the colour `tint` on both sides
/// (R548).
fn push_cloud(
  batch: &mut TexturedBatch,
  middle: Vec3,
  radius: f64,
  tile: u32,
  light: (f32, f32),
  tint: [f32; 3],
) {
  let inner = (radius - CLOUD_BAND).max(0.0);
  let point = |step: u32, reach: f64| {
    let turn = f64::from(step) / f64::from(CLOUD_STEPS);
    let angle = std::f64::consts::TAU * turn;
    middle + Vec3::new(reach * angle.cos(), 0.0, reach * angle.sin())
  };
  for step in 0..CLOUD_STEPS {
    let quad = [
      point(step, radius),
      point(step + 1, radius),
      point(step + 1, inner),
      point(step, inner),
    ];
    push_two_sided(batch, quad, tile, light, tint);
  }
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

/// Adds `quad`, whose corners run around it from the top left of its
/// picture, with the part of `tile` from `span.0` to `span.1` of its
/// width on both sides, as `push_two_sided` adds a whole picture (R548).
fn push_span(
  batch: &mut TexturedBatch,
  quad: [Vec3; 4],
  span: (f32, f32),
  tile: u32,
  light: (f32, f32),
  tint: [f32; 3],
) {
  let (from, to) = span;
  let uv = [[from, 0.0], [to, 0.0], [to, 1.0], [from, 1.0]];
  batch.push_quad_uv(quad, uv, tile, light, FLAT_SHADE, tint);
  let mut back = quad;
  back.reverse();
  let mut back_uv = uv;
  back_uv.reverse();
  batch.push_quad_uv(back, back_uv, tile, light, FLAT_SHADE, tint);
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
  fn r548_a_tipped_arrow_is_a_plain_shaft_and_a_tinted_head() {
    let mut batch = TexturedBatch::new();
    let head = [0.25, 0.5, 1.0];
    for along in [Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.6, 0.0, -0.8)] {
      batch.clear();
      let pose = (Vec3::ZERO, along);
      push_tipped_arrow(&mut batch, pose, 3, (15.0, 15.0), head);
      // Two planes, each a shaft and a head, each on two sides.
      assert_eq!(batch.triangles().len(), 16);
      let start = f64::from(HEAD_START);
      for tri in batch.triangles() {
        let us: Vec<f64> =
          tri.uv.iter().map(|uv| f64::from(uv[0])).collect();
        let on_head = us.iter().all(|u| *u >= start - 1e-6);
        let on_shaft = us.iter().all(|u| *u <= start + 1e-6);
        assert!(on_head != on_shaft, "a part lies on one side: {us:?}");
        let want = if on_head { head } else { PLAIN };
        assert_eq!(tri.tint, want);
        // Each corner lies along the shaft where its picture says.
        for (p, u) in tri.corners.iter().zip(&us) {
          let wanted = (u - 0.5) * 2.0 * ARROW_HALF_LENGTH;
          assert!((p.dot(along) - wanted).abs() < 1e-6, "{p:?} {u}");
        }
      }
    }
  }

  #[test]
  fn r548_a_cloud_is_a_flat_ring_at_its_radius() {
    let mut batch = TexturedBatch::new();
    let middle = Vec3::new(4.0, 64.25, -2.0);
    let tint = [1.0, 0.5, 0.25];
    push_cloud(&mut batch, middle, 3.0, 7, (15.0, 15.0), tint);
    let sides = CLOUD_STEPS as usize;
    assert_eq!(batch.triangles().len(), sides * 4, "two sides a quad");
    let mut widest: f64 = 0.0;
    for tri in batch.triangles() {
      assert_eq!(tri.tint, tint);
      assert_eq!(tri.tile, 7);
      for p in tri.corners {
        assert!((p.y - middle.y).abs() < 1e-9, "the ring is flat");
        let reach = (p - middle).horizontal_length();
        let band = (3.0 - CLOUD_BAND - 1e-9)..=(3.0 + 1e-9);
        assert!(band.contains(&reach), "{reach} is off the ring");
        widest = widest.max(reach);
      }
    }
    assert!((widest - 3.0).abs() < 1e-9, "its rim is the radius");
    // A cloud narrower than the band is a disc.
    batch.clear();
    push_cloud(&mut batch, middle, 0.2, 7, (15.0, 15.0), tint);
    let inner = batch
      .triangles()
      .iter()
      .flat_map(|tri| tri.corners)
      .map(|p| (p - middle).horizontal_length())
      .fold(f64::MAX, f64::min);
    assert!(inner < 1e-9, "the ring closes at the middle");
  }

  #[test]
  fn r590_a_thrown_experience_bottle_shimmers_and_a_potion_does_not() {
    use crate::texture_pack::TexturePack;
    use crate::texture_pack_image::encode_png;
    let content = Content::get();
    let sprite =
      encode_png(16, 16, png::ColorType::Rgba, &[0xFF; 16 * 16 * 4]);
    let files = ["experience_bottle", "splash_potion", "snowball"]
      .map(|name| (format!("{name}.png"), sprite.clone()));
    let pack = TexturePack::from_files(content, Vec::new(), files.to_vec())
      .expect("the sprites load");
    let atlas = TextureAtlas::with_pack(content, &pack);
    for (item, lit) in [
      (ItemKind::ExperienceBottle, true),
      (ItemKind::SplashPotion, false),
      (ItemKind::Snowball, false),
    ] {
      let mut batch = TexturedBatch::new();
      let place = (Vec3::ZERO, Vec3::new(0.0, 0.0, 4.0));
      let env = (&atlas, content);
      assert!(push_thrown(&mut batch, env, item, place, (15.0, 15.0)));
      assert!(!batch.triangles().is_empty());
      let shimmers = batch.triangles().iter().all(|tri| tri.shimmers == lit);
      assert!(shimmers, "{item:?}");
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
