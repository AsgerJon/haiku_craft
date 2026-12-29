//! Banners where they are seen in the world: standing, on a wall, and as
//! dropped things, with the shields that bear arms (6.10.1, L1710, L6093;
//! R652).
//!
//! A placed banner is no part of the land's mesh. The mesh of its section
//! names the cells of its banners, as it does the pedestals', and they are
//! drawn here in every frame. A plain one tells its colour by its block, one
//! with layers has them in its block entity.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BannerArms, BlockKind, Content, ItemKind, PropertyKey};
use haiku_core::{BlockPos, Direction, Vec3};
use haiku_items::{BlockEntity, ItemStack};
use haiku_world::World;

use crate::banner_model::{
  banner_light, push_banner, sway, BANNER_HIGH, BANNER_UNIT, STILL,
};
use crate::entity_model::EntityModel;
use crate::flat_batch::FlatBatch;
use crate::overhead::Overhead;
use crate::scene::Scene;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The distance from the eye, in blocks, beyond which a cloth hangs still
/// and is one box (APPROX, R652).
const SWAY_RANGE: f64 = 48.0;

/// The wind in a place that no light of the sky reaches, as a share of the
/// light air outside (APPROX, R652).
const INDOORS: f64 = 0.25;

/// How far a banner reaches out of its cell at the most, rounded up, in
/// blocks along each axis: a standing one into the cell above, one on a
/// wall into the cell below. The view tests the section with a box so much
/// larger (`TerrainGrid::add_visible`).
#[cfg(test)]
const BANNER_REACH: f64 = 1.0;

/// The height of the upper edge of a banner on a wall over the floor of its
/// cell, in blocks (APPROX, R652).
const WALL_TOP: f64 = 15.0 / 16.0;

/// How far the bar stands off its wall, in blocks, so that the two do not
/// share a plane.
const WALL_GAP: f64 = 0.002;

/// The height of a dropped banner and of a dropped shield, in blocks, and of
/// the shield's model in its units (APPROX, R652).
const DROPPED: (f64, f64, f64) = (0.55, 0.42, 22.0);

/// How far the middle of either stands over the place of a dropped sprite,
/// in blocks.
const DROPPED_LIFT: f64 = 0.16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the banner that stands or hangs in the cell `pos`, as the eye at
/// `eye` sees it, in the wind under the clouds `over` (R710). The light of
/// its cell is not in it yet: the caller darkens what is recorded here.
/// Records nothing where no banner is any more, since the mesh that names
/// the place may be older than the world. Returns the number of triangles
/// recorded.
///
/// # Panics
///
/// When a banner has no rotation or no facing, which the catalog rules out.
pub(crate) fn push_placed_banner(
  batch: &mut FlatBatch,
  models: &EntityModel,
  scene: &Scene<'_>,
  pos: BlockPos,
  eye: Vec3,
  over: &Overhead<'_>,
) -> u32 {
  let blocks = &scene.world.content().blocks;
  let Some(state) = scene.world.block(pos) else {
    return 0;
  };
  let middle = Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y),
    f64::from(pos.z) + 0.5,
  );
  let value = |key| blocks.value(state, key).expect("a banner declares it");
  let (field, front, standing) = match blocks.kind_of(state) {
    BlockKind::Banner(field) => {
      (field, front_of(value(PropertyKey::Rotation)), true)
    }
    BlockKind::WallBanner(field) => {
      let facing = usize::from(value(PropertyKey::HorizontalFacing));
      let (dx, _, dz) = Direction::HORIZONTAL[facing].offset();
      let front = Vec3::new(f64::from(dx), 0.0, f64::from(dz));
      (field, front, false)
    }
    _ => return 0,
  };
  let arms = match scene.block_entities.get(pos) {
    Some(BlockEntity::Banner(arms)) if arms.field == field => *arms,
    _ => BannerArms::plain(field),
  };
  let foot = if standing {
    middle
  } else {
    // The back of the bar, a unit behind the middle of it, is on the wall.
    let out = BANNER_UNIT + WALL_GAP - 0.5;
    let up = WALL_TOP - BANNER_HIGH * BANNER_UNIT;
    middle + front * out + Vec3::new(0.0, up, 0.0)
  };
  let to_world = |p: Vec3| {
    // The right of one who looks at the front.
    let across = Vec3::new(front.z, 0.0, -front.x);
    let p = p * BANNER_UNIT;
    foot + across * p.x + front * p.z + Vec3::new(0.0, p.y, 0.0)
  };
  let far = (middle - eye).length_sq() > SWAY_RANGE * SWAY_RANGE;
  if far {
    let how = (&STILL[..], standing);
    return push_banner(batch, models, arms, how, to_world, banner_light);
  }
  let partial = scene.partial_tick;
  let time = scene.world.game_time as f64 + f64::from(partial);
  let swell = over.swell_over(middle - eye);
  let leans = sway(time, pos, wind_at(scene.world, pos, partial, swell));
  let how = (&leans[..], standing);
  push_banner(batch, models, arms, how, to_world, banner_light)
}

/// The way that the front of a standing banner of the rotation `rotation`
/// looks, 0 to 15 from the south over the west, as the front of a sign does
/// by quarters (R439).
fn front_of(rotation: u8) -> Vec3 {
  let turn = f64::from(rotation) * std::f64::consts::TAU / 16.0;
  Vec3::new(-turn.sin(), 0.0, turn.cos())
}

/// The wind at the cell `pos`: a light air of 1 under the open sky, up to
/// twice that in rain and thunder, a quarter where no light of the sky
/// comes, and none in the Nether, which has no sky (APPROX, R652).
///
/// `swell` is how far the clouds over it have gathered, from 0 to 1, or None
/// while none has, and then the rain level of the world decides (R710).
fn wind_at(
  world: &World,
  pos: BlockPos,
  partial: f32,
  swell: Option<f64>,
) -> f64 {
  if !world.dimension.has_skylight {
    return 0.0;
  }
  if world.sky_light(pos).is_none_or(|level| level == 0) {
    return INDOORS;
  }
  if !world.dimension.has_weather {
    return 1.0;
  }
  let rain = f64::from(world.weather.rain(partial).clamp(0.0, 1.0));
  1.0 + swell.unwrap_or(rain)
}

/// Whether the item of `stack` is drawn as a body of its own that shows
/// arms: a banner, or a shield that bears some.
pub(crate) fn is_arms_item(stack: &ItemStack, c: &Content) -> bool {
  stack.shown_arms(c).is_some()
}

/// Records the item of `stack` floating at `place`, its middle, its turn
/// about the vertical in radians and its size in dropped items, when it
/// shows arms (`is_arms_item`): a small banner, or a small shield. The light
/// of the place is not in it yet. Returns whether it was recorded.
pub(crate) fn push_arms_item(
  batch: &mut FlatBatch,
  models: &EntityModel,
  stack: &ItemStack,
  (centre, spin, size): (Vec3, f64, f64),
  c: &Content,
) -> bool {
  let Some(arms) = stack.shown_arms(c) else {
    return false;
  };
  let (banner, shield, units) = DROPPED;
  let (s, co) = spin.sin_cos();
  let middle = centre + Vec3::new(0.0, DROPPED_LIFT * size, 0.0);
  let turned = |p: Vec3| {
    middle + Vec3::new(p.x * co + p.z * s, p.y, p.z * co - p.x * s)
  };
  if stack.def(c).kind == ItemKind::Shield {
    let unit = shield * size / units;
    let to_world = |p: Vec3| turned((p - Vec3::new(0.0, 0.0, 3.0)) * unit);
    models.push_shield_of(batch, stack, to_world, banner_light);
  } else {
    let unit = banner * size / BANNER_HIGH;
    let half = Vec3::new(0.0, BANNER_HIGH / 2.0, 0.0);
    let to_world = |p: Vec3| turned((p - half) * unit);
    let how = (&STILL[..], true);
    push_banner(batch, models, arms, how, to_world, banner_light);
  }
  true
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BannerLayer, BannerPattern, DyeColor};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_items::BlockEntities;
  use haiku_mobs::EntityStore;
  use haiku_player::{GameMode, Player};
  use haiku_world::{Chunk, SetBlockFlags};

  use crate::skin_key::SkinKey;
  use crate::sky_mood::SkyMood;

  /// The cell of the banner of the tests.
  const AT: BlockPos = BlockPos::new(8, 70, 8);

  /// The shared catalog.
  fn content() -> &'static Content {
    Content::get()
  }

  /// A world with `kind` at `AT`, whose property `key` is `value`.
  fn world(kind: BlockKind, key: PropertyKey, value: u8) -> World {
    let c = content();
    let mut world = World::new(0, Rng::new(1), c);
    world.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    let state = c.blocks.default_state(kind);
    let state = c.blocks.with_value(state, key, value);
    world
      .set_block(AT, state, SetBlockFlags::RAW)
      .expect("the cell lies in the loaded chunk");
    world
  }

  /// What the banner of `world` records for an eye at `eye`, with the block
  /// entities `blocks` and `models`.
  fn drawn(
    world: &World,
    blocks: &BlockEntities,
    models: &EntityModel,
    eye: Vec3,
  ) -> FlatBatch {
    let player = Player::new(Vec3::ZERO, GameMode::Survival, content());
    let entities = EntityStore::new(content());
    let scene = Scene {
      world,
      player: &player,
      entities: &entities,
      block_entities: blocks,
      partial_tick: 0.0,
      look: None,
      target: None,
      show_hitboxes: false,
      show_chunk_borders: false,
      hide_hand: true,
      seconds: 0.0,
      portal: 0.0,
      ships: &[],
      gates: &[],
      tallies: &[],
      eye_drift: haiku_core::Drift::NONE,
      veil: None,
      sight: None,
    };
    let mut batch = FlatBatch::new();
    let calm = Overhead::new(None, eye, &SkyMood::PLAIN);
    push_placed_banner(&mut batch, models, &scene, AT, eye, &calm);
    batch
  }

  /// The same with no layers and with models of its own, seen from near.
  fn near(world: &World) -> FlatBatch {
    let models = EntityModel::new(content());
    let eye = Vec3::new(8.5, 71.0, 12.5);
    drawn(world, &BlockEntities::new(), &models, eye)
  }

  /// The lowest and the highest value of `of` over the corners of `batch`.
  fn span(batch: &FlatBatch, of: impl Fn(Vec3) -> f64) -> (f64, f64) {
    let corners = batch.faces().iter().flat_map(|face| face.corners);
    corners.map(of).fold(
      (f64::INFINITY, f64::NEG_INFINITY),
      |(low, high), v| (low.min(v), high.max(v)),
    )
  }

  #[test]
  fn r652_a_standing_banner_is_just_under_two_blocks_high() {
    let kind = BlockKind::Banner(DyeColor::Red);
    let batch = near(&world(kind, PropertyKey::Rotation, 0));
    let (low, high) = span(&batch, |p| p.y);
    assert!((low - 70.0).abs() < 1e-9, "its pole stands on the ground");
    assert!((71.9..72.0).contains(&high), "{high}");
    assert!(high - 71.0 < BANNER_REACH);
    let (left, right) = span(&batch, |p| p.x);
    assert!(left > 8.0 && right < 9.0, "it is no wider than its cell");
  }

  #[test]
  fn r652_the_front_turns_with_the_rotation_from_south_over_west() {
    let near_to = |a: Vec3, b: Vec3| (a - b).length() < 1e-9;
    assert!(near_to(front_of(0), Vec3::new(0.0, 0.0, 1.0)), "south");
    assert!(near_to(front_of(4), Vec3::new(-1.0, 0.0, 0.0)), "west");
    assert!(near_to(front_of(8), Vec3::new(0.0, 0.0, -1.0)), "north");
    assert!(near_to(front_of(12), Vec3::new(1.0, 0.0, 0.0)), "east");
    // The cloth lies on the side that it faces.
    let kind = BlockKind::Banner(DyeColor::Red);
    for (rotation, sign) in [(0, 1.0), (8, -1.0)] {
      let batch = near(&world(kind, PropertyKey::Rotation, rotation));
      let cloth = batch.faces().iter().filter(|f| f.key == SkinKey::Arms);
      let mut corners = cloth.flat_map(|f| f.corners);
      assert!(corners.all(|p| (p.z - 8.5) * sign > 0.0), "{rotation}");
    }
  }

  #[test]
  fn r652_a_wall_banner_hangs_before_its_wall_on_every_side() {
    for (at, side) in Direction::HORIZONTAL.into_iter().enumerate() {
      let kind = BlockKind::WallBanner(DyeColor::Blue);
      let key = PropertyKey::HorizontalFacing;
      let batch = near(&world(kind, key, at as u8));
      let (dx, _, dz) = side.offset();
      let (dx, dz) = (f64::from(dx), f64::from(dz));
      let out = |p: Vec3| (p.x - 8.5) * dx + (p.z - 8.5) * dz + 0.5;
      let (back, front) = span(&batch, out);
      assert!(back > 0.0 && back < 0.01, "{side:?}: {back} off its wall");
      assert!(front < 0.5, "{side:?}: {front} into the room");
      let (low, high) = span(&batch, |p| p.y);
      assert!((high - 70.0 - WALL_TOP).abs() < 1e-9);
      assert!(70.0 - low < BANNER_REACH, "into the cell below");
      // Each face of the cloth reads to the right of one who looks at it.
      let face = batch
        .faces()
        .iter()
        .find(|f| f.key == SkinKey::Arms && f.rect == (1, 1, 20, 10))
        .expect("the front of the upper strip");
      let right = Vec3::new(dz, 0.0, -dx);
      let along = (face.corners[1] - face.corners[0]).dot(right);
      assert!(along > 0.0, "{side:?}: mirrored");
    }
  }

  #[test]
  fn r652_the_layers_of_the_block_entity_are_shown() {
    let kind = BlockKind::Banner(DyeColor::Red);
    let world = world(kind, PropertyKey::Rotation, 0);
    let models = EntityModel::new(content());
    let eye = Vec3::new(8.5, 71.0, 12.5);
    let arms = BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Cross,
      dye: DyeColor::White,
    });
    let mut blocks = BlockEntities::new();
    let plain = drawn(&world, &blocks, &models, eye);
    blocks.insert(AT, BlockEntity::Banner(arms));
    let shown = drawn(&world, &blocks, &models, eye);
    let picture = |batch: &FlatBatch| {
      let cloth = batch.faces().iter().find(|f| f.key == SkinKey::Arms);
      cloth.expect("a cloth").rect
    };
    assert_ne!(picture(&plain), picture(&shown), "a picture of its own");
    assert_eq!(models.take_fresh_arms().len(), 2, "two were composed");
    drawn(&world, &blocks, &models, eye);
    assert!(models.take_fresh_arms().is_empty(), "and never again");
  }

  #[test]
  fn r652_far_away_the_cloth_is_one_still_box() {
    let kind = BlockKind::Banner(DyeColor::Red);
    let world = world(kind, PropertyKey::Rotation, 0);
    let models = EntityModel::new(content());
    let at = |z: f64| {
      let eye = Vec3::new(8.5, 71.0, z);
      let blocks = BlockEntities::new();
      drawn(&world, &blocks, &models, eye).faces().len()
    };
    assert_eq!(at(8.5 + 47.0), 6 + 6 + 4 * 4 + 2);
    assert_eq!(at(8.5 + 49.0), 6 + 6 + 6);
  }

  #[test]
  fn r652_the_wind_is_that_of_the_place() {
    let kind = BlockKind::Banner(DyeColor::Red);
    let mut world = world(kind, PropertyKey::Rotation, 0);
    // The fixture has no light, as a closed room.
    assert_eq!(world.sky_light(AT).unwrap_or(0), 0);
    assert_eq!(wind_at(&world, AT, 0.0, None), INDOORS);
    assert_eq!(wind_at(&world, AT, 0.0, Some(1.0)), INDOORS);
    world.dimension = haiku_core::DimensionType::NETHER;
    let below = wind_at(&world, AT, 0.0, None);
    assert_eq!(below, 0.0, "still in the Nether");
  }

  #[test]
  fn r710_the_wind_rises_under_the_clouds_that_gather_over_a_banner() {
    let kind = BlockKind::Banner(DyeColor::Red);
    let mut world = world(kind, PropertyKey::Rotation, 0);
    world.finish_chunk(ChunkPos::new(0, 0));
    assert_eq!(world.sky_light(AT), Some(15), "it stands in the open");
    assert_eq!(wind_at(&world, AT, 0.0, None), 1.0);
    world.weather.rain_level = 0.5;
    world.weather.prev_rain_level = 0.5;
    assert_eq!(wind_at(&world, AT, 0.0, None), 1.5, "it rains everywhere");
    // Once showers have gathered it goes by the clouds over the banner: in
    // the sun beside one there is the light air of a clear day.
    assert_eq!(wind_at(&world, AT, 0.0, Some(0.0)), 1.0);
    assert_eq!(wind_at(&world, AT, 0.0, Some(0.75)), 1.75);
  }

  #[test]
  fn r652_a_block_that_is_gone_shows_no_banner() {
    let stone = haiku_content::RockKind::Stone;
    let mut world = World::new(0, Rng::new(1), content());
    world.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    assert!(near(&world).faces().is_empty(), "air");
    let state = content().blocks.default_state(BlockKind::Rock(stone));
    world
      .set_block(AT, state, SetBlockFlags::RAW)
      .expect("the cell lies in the loaded chunk");
    assert!(near(&world).faces().is_empty(), "stone");
  }

  #[test]
  fn r652_a_dropped_banner_and_a_shield_with_arms_show_them() {
    let c = content();
    let models = EntityModel::new(c);
    let red = BannerArms::plain(DyeColor::Red);
    let kind = ItemKind::Block(BlockKind::Banner(DyeColor::Red));
    let banner = ItemStack::of(kind, 1, c);
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    let place = (Vec3::new(0.0, 1.0, 0.0), 0.7, 1.0);
    let record = |stack: &ItemStack| {
      let mut batch = FlatBatch::new();
      let shown = push_arms_item(&mut batch, &models, stack, place, c);
      assert_eq!(shown, is_arms_item(stack, c));
      batch
    };
    assert!(record(&shield).faces().is_empty(), "a plain one is a sprite");
    for stack in [banner, shield.with_arms(red, c)] {
      let batch = record(&stack);
      let (low, high) = span(&batch, |p| p.y);
      assert!((0.35..0.6).contains(&(high - low)), "{}", high - low);
      let middle = (low + high) / 2.0;
      assert!((middle - 1.0 - DROPPED_LIFT).abs() < 0.02, "{middle}");
      let shows = |f: &crate::skin_face::SkinFace| f.key == SkinKey::Arms;
      assert!(batch.faces().iter().any(shows));
    }
  }
}
