//! BoatModel: how a boat or raft is drawn (R554).
//!
//! A boat is a floor, two sides, a bow and a stern, and two paddles that
//! swing while they row. A raft is a flat deck with the same paddles. The
//! boxes take the planks of the boat's wood. APPROX: the spec gives the
//! size and the paddles' swing, and no model, so the shape is our own.
//!
//! A boat with a chest carries a chest behind the rider (R568): a body
//! and a lid that take the tiles of the Chest block, which the pack's
//! chest sheet gives, in the way the hull takes the planks. APPROX: the
//! spec gives the chest and no place for it. The `chest_boat` sheets of
//! the packs are not read: the hull is not drawn from a sheet either, the
//! two packs lay that sheet out differently, and the chest on it is the
//! chest of the chest sheet at 12 texels.
//!
//! A creature in the back seat is drawn seated by `seated_creature`
//! (R568): with the lower part of its legs under the floor of the hull.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::borrow::Cow;

use haiku_content::{BlockKind, Content, WoodType};
use haiku_core::{Aabb, BlockPos, Direction, Vec3};
use haiku_mobs::{Boat, Entity, EntityKind, EntityStore, PADDLE_STEP};
use haiku_player::RIDER_DROP;
use haiku_world::World;

use crate::camera::lerp_angle;
use crate::texture_id::TextureId;
use crate::textured_batch::{box_corners, TexturedBatch};
use crate::textured_items::{block_face_tiles, light_at};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// A box as its low and its high corner, in blocks from the middle of the
/// boat's bottom, with +z toward the bow and +x to the left.
type Corners = [[f64; 3]; 2];

/// The boxes of a boat's hull. The long ones are cut in two, so that no
/// face is longer than the planks picture it shows.
const HULL: [Corners; 8] = [
  [[-0.5, 0.0, -0.8], [0.5, 0.19, 0.0]],
  [[-0.5, 0.0, 0.0], [0.5, 0.19, 0.8]],
  [[0.5, 0.0, -0.8], [0.62, 0.56, 0.0]],
  [[0.5, 0.0, 0.0], [0.62, 0.56, 0.8]],
  [[-0.62, 0.0, -0.8], [-0.5, 0.56, 0.0]],
  [[-0.62, 0.0, 0.0], [-0.5, 0.56, 0.8]],
  [[-0.5, 0.0, 0.8], [0.5, 0.56, 0.92]],
  [[-0.5, 0.0, -0.92], [0.5, 0.56, -0.8]],
];

/// The boxes of a raft's deck.
const DECK: [Corners; 4] = [
  [[-0.62, 0.06, -0.9], [0.0, 0.3, 0.0]],
  [[-0.62, 0.06, 0.0], [0.0, 0.3, 0.9]],
  [[0.0, 0.06, -0.9], [0.62, 0.3, 0.0]],
  [[0.0, 0.06, 0.0], [0.62, 0.3, 0.9]],
];

/// The shaft and the blade of a paddle, from its pin outward along +x.
const PADDLE: [Corners; 2] = [
  [[-0.3, -0.035, -0.035], [0.65, 0.035, 0.035]],
  [[0.65, -0.12, -0.03], [1.0, 0.12, 0.03]],
];

/// Where the left paddle is pinned; the right one is across from it.
const PIN: Vec3 = Vec3::new(0.56, 0.6, 0.0);

/// How far lower the paddles of a raft are pinned, on its flat deck.
const RAFT_PIN_DROP: f64 = 0.24;

/// How far a paddle dips at the middle of its swing, in radians.
const DIP: f64 = 0.5;

/// How far the dip changes over a stroke, in radians.
const DIP_SWING: f64 = 0.2;

/// How far a paddle sweeps ahead and back, in radians.
const SWEEP: f64 = 0.5;

/// No tint.
const PLAIN: [f32; 3] = [1.0; 3];

/// The body of the chest of a boat with a chest, on the floor of the
/// hull behind the rider (R568): 12 by 8 by 12 sixteenths, the size of
/// the chest on the pack's chest boat sheet. APPROX: its place.
const CHEST_BODY: Corners = [[-0.375, 0.19, -0.8], [0.375, 0.69, -0.05]];

/// The lid of that chest, 4 sixteenths thick, shut on its body (R568).
const CHEST_LID: Corners = [[-0.375, 0.69, -0.8], [0.375, 0.94, -0.05]];

/// The top of the floor of a hull over the boat's bottom (R568).
const HULL_FLOOR: f64 = 0.19;

/// How far higher the chest and the creature of a raft are, on its flat
/// deck, whose top is that much over the floor of a hull (R568).
const RAFT_LIFT: f64 = 0.11;

/// The share of its height by which a creature in the back seat is drawn
/// below the floor, at most `RIDER_DROP` under the boat's bottom as the
/// player is, so that it looks seated. APPROX: the spec gives no seat and
/// no picture of a rider (R568).
const LEG_SHARE: f64 = 0.25;

/// The faces of a box in the order `push_box` takes their tiles (R156).
const FACE_ORDER: [Direction; 6] = [
  Direction::Up,
  Direction::Down,
  Direction::North,
  Direction::South,
  Direction::West,
  Direction::East,
];

/// The place of the north face in `FACE_ORDER`, where a block's tiles
/// have its front.
const NORTH_FACE: usize = 2;

/// The place of the south face in `FACE_ORDER`, which looks to the bow.
const SOUTH_FACE: usize = 3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Adds the boat `boat` of `entity` to `batch`, at `partial` of the way to
/// the next tick.
pub(crate) fn push_boat(
  batch: &mut TexturedBatch,
  entity: &Entity,
  boat: &Boat,
  partial: f32,
  world: &World,
) {
  let body = &entity.body;
  let feet = body.lerp_pos(partial);
  let yaw = f64::from(lerp_angle(body.prev_yaw, body.yaw, partial));
  let planks = world.content().blocks.id(BlockKind::Planks(boat.wood));
  let tiles = block_face_tiles(planks);
  let cell = BlockPos::containing(feet + Vec3::new(0.0, 0.5, 0.0));
  let light = light_at(world, cell);
  let turn = yaw.to_radians().sin_cos();
  let mut push = |shape: &Corners, pose: &dyn Fn(Vec3) -> Vec3| {
    let [low, high] = shape.map(|[x, y, z]| Vec3::new(x, y, z));
    let corners =
      box_corners(low, high).map(|p| feet + about_y(pose(p), turn));
    // The planks picture is laid from one corner of each box.
    let size = Aabb::new(Vec3::ZERO, high - low);
    batch.push_cell_box(corners, size, tiles, light, PLAIN);
  };
  let raft = boat.wood == WoodType::Bamboo;
  if raft {
    DECK.iter().for_each(|shape| push(shape, &|p| p));
  } else {
    HULL.iter().for_each(|shape| push(shape, &|p| p));
  }
  let drop = if raft { RAFT_PIN_DROP } else { 0.0 };
  for (side, rows) in boat.rowing.into_iter().enumerate() {
    // The stored swing is that of the tick just done.
    let ahead = if rows { partial - 1.0 } else { 0.0 };
    let swing = f64::from(boat.paddles[side] + ahead * PADDLE_STEP);
    let pose = |p: Vec3| {
      paddle_point(p, side == 1, swing) - Vec3::new(0.0, drop, 0.0)
    };
    PADDLE.iter().for_each(|shape| push(shape, &pose));
  }
  // R568: the chest comes last, after the hull and the paddles.
  if boat.chest.is_some() {
    let lift = if raft { RAFT_LIFT } else { 0.0 };
    push_chest(batch, (feet, turn), lift, light, world);
  }
}

/// Adds the chest of a boat with a chest to `batch` (R568): its body and
/// its shut lid, with the latch toward the bow. `place` is the middle of
/// the boat's bottom and the sine and cosine of its yaw, and `lift` is
/// how far over the floor of a hull the chest stands.
fn push_chest(
  batch: &mut TexturedBatch,
  place: (Vec3, (f64, f64)),
  lift: f64,
  light: (f32, f32),
  world: &World,
) {
  let (feet, turn) = place;
  let chest = world.content().blocks.id(BlockKind::Chest);
  // A block's tiles have its front on the north face; here the bow is
  // south, so the two change places.
  let mut body = block_face_tiles(chest);
  body.swap(NORTH_FACE, SOUTH_FACE);
  let lid = FACE_ORDER.map(|face| {
    TextureId::for_chest_lid(chest, face, Direction::South).index() as u32
  });
  for (shape, tiles) in [(CHEST_BODY, body), (CHEST_LID, lid)] {
    let [low, high] = shape.map(|[x, y, z]| Vec3::new(x, y + lift, z));
    let corners = box_corners(low, high).map(|p| feet + about_y(p, turn));
    batch.push_box(corners, tiles, light, PLAIN);
  }
}

/// The creature `entity` as it is drawn while it sits in the back seat of
/// a boat of `store` (R568): a copy whose feet are `LEG_SHARE` of its
/// drawn height below the floor of the hull. An entity in no boat is
/// drawn as it is. The body itself stays on the bottom of the boat, so
/// that on land it is not in the ground.
///
/// # Panics
///
/// When what is linked is no creature or no boat, a broken invariant of
/// the store.
pub(crate) fn seated_creature<'a>(
  store: &EntityStore,
  entity: &'a Entity,
  c: &Content,
) -> Cow<'a, Entity> {
  let hull = store.boat_of(entity.id).and_then(|boat| store.get(boat));
  let Some(hull) = hull else {
    return Cow::Borrowed(entity);
  };
  let (EntityKind::Mob(mob), EntityKind::Boat(boat)) =
    (&entity.kind, &hull.kind)
  else {
    panic!("only a creature sits in a boat, not {:?}", entity.kind);
  };
  // A baby is drawn at its share of the grown size (R448).
  let scale = if mob.is_baby() { mob.kind.baby_scale() } else { 1.0 };
  let legs = c.mob(mob.kind).height * scale * LEG_SHARE;
  let raft = boat.wood == WoodType::Bamboo;
  let floor = HULL_FLOOR + if raft { RAFT_LIFT } else { 0.0 };
  let rise = Vec3::new(0.0, (floor - legs).max(-RIDER_DROP), 0.0);
  let mut shown = entity.clone();
  shown.body.pos = shown.body.pos + rise;
  shown.body.prev_pos = shown.body.prev_pos + rise;
  Cow::Owned(shown)
}

/// `p` turned about the vertical axis by the yaw of sine `s` and cosine
/// `c`: +z goes to the way that yaw looks.
fn about_y(p: Vec3, (s, c): (f64, f64)) -> Vec3 {
  Vec3::new(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
}

/// The point `p` of a paddle, in the boat's frame, at the swing `swing`.
/// The right paddle is the left one turned half about the boat's middle,
/// with its sweep the other way, so that both go ahead together.
fn paddle_point(p: Vec3, right: bool, swing: f64) -> Vec3 {
  let (ds, dc) = (DIP + DIP_SWING * swing.sin()).sin_cos();
  let dipped = Vec3::new(p.x * dc + p.y * ds, p.y * dc - p.x * ds, p.z);
  let sweep = SWEEP * swing.cos();
  if right {
    let at = PIN + about_y(dipped, (-sweep).sin_cos());
    Vec3::new(-at.x, at.y, -at.z)
  } else {
    PIN + about_y(dipped, sweep.sin_cos())
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::MobKind;
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_mobs::{MobTickContext, SpawnReason};
  use haiku_player::{GameMode, Player};
  use haiku_world::Chunk;

  /// The triangles of a boat of `wood` at (4, 70, 4) with the bow at
  /// `yaw`, as its corners.
  fn drawn(wood: WoodType, yaw: f32) -> Vec<Vec3> {
    let c = Content::get();
    let world = World::new(1, Rng::new(1), c);
    let mut store = EntityStore::new(c);
    let id = store.set_boat(wood, Vec3::new(4.0, 70.0, 4.0), yaw);
    let entity = store.get(id).expect("the boat");
    let EntityKind::Boat(boat) = &entity.kind else {
      panic!("no boat");
    };
    let mut batch = TexturedBatch::new();
    push_boat(&mut batch, entity, boat, 0.5, &world);
    let corners = batch.triangles().iter().flat_map(|t| t.corners);
    corners.map(|p| p - Vec3::new(4.0, 70.0, 4.0)).collect()
  }

  /// The largest and the smallest of `pick` over `points`.
  fn span(points: &[Vec3], pick: fn(&Vec3) -> f64) -> (f64, f64) {
    points.iter().map(pick).fold((f64::MAX, f64::MIN), |(lo, hi), v| {
      (lo.min(v), hi.max(v))
    })
  }

  #[test]
  fn r554_a_boat_has_its_hull_and_two_paddles() {
    let boat = drawn(WoodType::Oak, 0.0);
    // Eight boxes of hull and two of each paddle, 12 triangles a box.
    assert_eq!(boat.len(), (8 + 4) * 12 * 3);
    let raft = drawn(WoodType::Bamboo, 0.0);
    assert_eq!(raft.len(), (4 + 4) * 12 * 3);
    let (left, right) = (span(&boat, |p| p.x).1, span(&boat, |p| p.x).0);
    assert!(left > 1.2 && (left + right).abs() < 1e-9, "{left} {right}");
    let (back, bow) = span(&boat, |p| p.z);
    assert!((bow - 0.92).abs() < 1e-9 && (back + 0.92).abs() < 1e-9);
  }

  /// The corners of the chest of a boat of `wood` with a chest, drawn at
  /// (4, 70, 4) with the bow along +z, from the middle of its bottom.
  fn drawn_chest(wood: WoodType) -> Vec<Vec3> {
    let c = Content::get();
    let world = World::new(1, Rng::new(1), c);
    let mut store = EntityStore::new(c);
    let at = Vec3::new(4.0, 70.0, 4.0);
    let id = store.set_chest_boat(wood, at, 0.0);
    let entity = store.get(id).expect("the boat");
    let EntityKind::Boat(boat) = &entity.kind else {
      panic!("no boat");
    };
    let mut batch = TexturedBatch::new();
    push_boat(&mut batch, entity, boat, 0.5, &world);
    let corners: Vec<Vec3> = batch
      .triangles()
      .iter()
      .flat_map(|t| t.corners)
      .map(|p| p - at)
      .collect();
    // The hull or the deck and the paddles come first, then the chest.
    let before = corners.len() - 2 * 12 * 3;
    corners[before..].to_vec()
  }

  #[test]
  fn r568_a_boat_with_a_chest_shows_a_chest_behind_the_rider() {
    let plain = drawn(WoodType::Oak, 0.0).len();
    let chest = drawn_chest(WoodType::Oak);
    assert_eq!(plain, (8 + 4) * 12 * 3, "a plain boat has no chest");
    // A body and a lid, 12 triangles a box.
    assert_eq!(chest.len(), 2 * 12 * 3);
    let (stern, bow) = span(&chest, |p| p.z);
    assert!((stern + 0.8).abs() < 1e-9 && (bow + 0.05).abs() < 1e-9);
    let (low, top) = span(&chest, |p| p.y);
    assert!((low - 0.19).abs() < 1e-9, "on the floor of the hull: {low}");
    assert!((top - 0.94).abs() < 1e-9, "the lid is shut: {top}");
    let (right, left) = span(&chest, |p| p.x);
    assert!((left - 0.375).abs() < 1e-9 && (right + 0.375).abs() < 1e-9);
    // On a raft it stands on the deck.
    let raft = drawn_chest(WoodType::Bamboo);
    let (low, _) = span(&raft, |p| p.y);
    assert!((low - 0.3).abs() < 1e-9, "on the deck: {low}");
  }

  /// How far over its feet a creature of `kind` in the back seat of a
  /// boat of `wood` is drawn, now and at the tick before.
  fn seated_rise(wood: WoodType, kind: MobKind) -> (f64, f64) {
    let c = Content::get();
    let mut world = World::new(1, Rng::new(1), c);
    let home = ChunkPos::new(0, 0);
    world.insert_chunk(Chunk::new(home, DimensionHeights::OVERWORLD));
    let mut rng = Rng::new(568);
    let mut store = EntityStore::new(c);
    let at = Vec3::new(8.0, 70.0, 8.0);
    let hull = store.set_boat(wood, at, 0.0);
    let id = store
      .summon(kind, at, SpawnReason::Command, &world, &mut rng)
      .expect("the spot is free");
    let free = store.get(id).expect("the creature");
    assert!(
      matches!(seated_creature(&store, free, c), Cow::Borrowed(_)),
      "in no boat yet"
    );
    // One tick of the entities: it touches the boat and is seated.
    let feet = Vec3::new(2.0, 70.0, 2.0);
    let mut player = Player::new(feet, GameMode::Survival, c);
    let ticking = [home];
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &ticking,
      live: &ticking,
      rng: &mut rng,
    };
    store.tick(&mut ctx);
    assert_eq!(store.boat_of(id), Some(hull));
    let boat = store.get(hull).expect("the boat");
    assert!(
      matches!(seated_creature(&store, boat, c), Cow::Borrowed(_)),
      "not the boat"
    );
    let sits = store.get(id).expect("the creature");
    let shown = seated_creature(&store, sits, c);
    assert!(matches!(shown, Cow::Owned(_)), "it is seated");
    assert_eq!(shown.id, id);
    let (now, before) = (
      shown.body.pos - sits.body.pos,
      shown.body.prev_pos - sits.body.prev_pos,
    );
    assert_eq!((now.x, now.z), (0.0, 0.0), "it moves up or down alone");
    (now.y, before.y)
  }

  #[test]
  fn r568_a_creature_in_a_boat_is_drawn_with_its_legs_in_the_floor() {
    // A quarter of a pig of 0.9 is under the floor at 0.19, which is
    // 0.035 under the bottom of the boat.
    let (now, before) = seated_rise(WoodType::Oak, MobKind::Pig);
    assert!((now + 0.035).abs() < 1e-9, "{now}");
    assert!((before + 0.035).abs() < 1e-9, "{before}");
    // On the deck of a raft at 0.3 a chicken of 0.7 is over the bottom.
    let (now, _) = seated_rise(WoodType::Bamboo, MobKind::Chicken);
    assert!((now - 0.125).abs() < 1e-9, "{now}");
  }

  #[test]
  fn r554_the_bow_points_along_the_yaw() {
    // At yaw 90 the player looks along -x, so the length lies along x.
    let boat = drawn(WoodType::Oak, 90.0);
    let hull: Vec<Vec3> = boat[..8 * 36].to_vec();
    let (low, high) = span(&hull, |p| p.x);
    assert!((high - low - 1.84).abs() < 1e-9);
    let (low, high) = span(&hull, |p| p.z);
    assert!((high - low - 1.24).abs() < 1e-9);
    let turn = 90_f64.to_radians().sin_cos();
    let bow = about_y(Vec3::new(0.0, 0.0, 1.0), turn);
    assert!((bow - Vec3::from_angles(90.0, 0.0)).length() < 1e-9);
  }

  #[test]
  fn r554_both_paddles_sweep_ahead_together() {
    let tip = Vec3::new(1.0, 0.0, 0.0);
    for swing in [0.0, 1.0, 2.0, 3.0] {
      let left = paddle_point(tip, false, swing);
      let right = paddle_point(tip, true, swing);
      assert!((left.x + right.x).abs() < 1e-9, "across from each other");
      assert!((left.z - right.z).abs() < 1e-9, "as far ahead");
      assert!((left.y - right.y).abs() < 1e-9 && left.y < 0.4, "dipped");
    }
  }
}
