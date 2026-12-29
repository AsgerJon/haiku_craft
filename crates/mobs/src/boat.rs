//! Boat: a boat or raft (Spec 8.10.4; R554).
//!
//! `tick` floats the boat, drags it, and moves it, and turns and drives it
//! by the oars of its rider. The store seats the rider after it. A blow
//! adds to the boat's damage, which wears off, and enough of it breaks
//! the boat.
//!
//! A boat with a chest keeps its 27 slots, and has the one seat (L3828;
//! R568). A plain boat has a back seat, where a creature that touches the
//! boat rides along (R568): the store links the two, and `carry` holds
//! the creature on the seat, with its feet on the boat's bottom.
//!
//! Gaps: bubble columns, and a boat as a solid body for others.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{FluidKind, ItemKind, WoodType};
use haiku_core::{BlockPos, Vec3};
use haiku_items::Container;
use haiku_player::{Body, BodyParams, BOAT_HEIGHT, BOAT_WIDTH, RIDER_DROP};
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity per tick, in blocks per tick squared (L3828).
const GRAVITY: f64 = 0.04;

/// Horizontal drag on water, and in the air (L3828).
const FLOAT_DRAG: f64 = 0.9;

/// Horizontal drag under water (L3828).
const SUNK_DRAG: f64 = 0.45;

/// The share of the ground friction that a boat with a rider keeps
/// (L3828: "halved for a player pilot").
const PILOT_SHARE: f64 = 0.5;

/// The share of the hull that lies under water at rest. APPROX: the spec
/// says a boat floats "with buoyancy" and gives no figure.
const REST_SHARE: f64 = 0.4;

/// The share of the vertical speed a floating boat keeps each tick, so
/// that it settles and does not bob for ever. APPROX, as `REST_SHARE`.
const FLOAT_SETTLE: f64 = 0.75;

/// What forward rowing adds per tick, in blocks per tick (L3828).
const FORWARD: f64 = 0.04;

/// What rowing back, and turning on the spot, adds per tick (L3828 gives
/// it for reverse; the turn is APPROX).
const REVERSE: f64 = 0.005;

/// What steering adds to the turn per tick, in degrees. L3828 says
/// "steering turns 1 degree per tick"; it is read as added to the turn,
/// as the thrust is to the speed, since the drag holds both (APPROX).
const STEER: f32 = 1.0;

/// How far a paddle swings per tick, in radians: 0.3927 in L3828, which
/// is an eighth of a half turn.
pub const PADDLE_STEP: f32 = std::f32::consts::FRAC_PI_8;

/// Ticks under water after which the rider is put out (L3828).
const SUNK_LIMIT: u32 = 60;

/// The damage above which a boat breaks (L3828).
const BREAK_DAMAGE: f32 = 40.0;

/// What a point of a blow counts for a boat's damage. APPROX: the spec
/// gives the limit and no scale. With 10, five blows by hand break it.
const BLOW_SCALE: f32 = 10.0;

/// Cells of water looked at above the boat's feet.
const DEPTH_CELLS: i32 = 3;

/// The slots of the chest of a boat with a chest (L3828; R568).
pub const BOAT_CHEST_SLOTS: usize = 27;

/// The riders a plain boat carries (L3828; R568).
const PLAIN_SEATS: usize = 2;

/// The riders a boat with a chest carries, which leaves room for the
/// chest (L3828; R568).
const CHEST_SEATS: usize = 1;

/// How far behind the middle of the boat the back seat is, in blocks.
/// APPROX: the spec gives two riders and no seats (R568). The player
/// keeps the seat in the middle that R554 gave.
const BACK_SEAT: f64 = 0.6;

/// Ticks for which a boat takes no creature aboard after the player has
/// put one out, so that it can walk or swim off. APPROX: the spec gives
/// no way out and so no such time (R568).
pub(crate) const BOARD_WAIT: u32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of one boat. The wood is saved, and the chest of a boat
/// that has one (R568).
#[derive(Clone, Debug, PartialEq)]
pub struct Boat {
  /// The wood, which is Bamboo for a raft.
  pub wood: WoodType,
  /// The damage taken, which wears off by 1 a tick (L3830).
  pub damage: f32,
  /// The turn of the last tick, in degrees.
  pub spin: f32,
  /// Ticks the boat has been under water.
  pub sunk: u32,
  /// The swing of the left and the right paddle, in radians.
  pub paddles: [f32; 2],
  /// Whether the left and the right paddle row in this tick.
  pub rowing: [bool; 2],
  /// The 27 slots of a boat with a chest (L3828; R568), or `None` for a
  /// plain boat. Saved with the boat.
  pub chest: Option<Container>,
  /// Ticks for which the boat takes no creature aboard (R568). Runtime
  /// only: it is not saved, so a loaded boat takes one at once.
  pub board_wait: u32,
}

/// What a boat did in one tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BoatStep {
  /// It went on, and turned by this many degrees.
  Moved(f32),
  /// It has been under water too long, and puts its rider out.
  Ejects,
  /// Lava took it.
  Lost,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Boat {
  /// A whole boat of `wood`, at rest.
  pub fn new(wood: WoodType) -> Boat {
    Boat {
      wood,
      damage: 0.0,
      spin: 0.0,
      sunk: 0,
      paddles: [0.0; 2],
      rowing: [false; 2],
      chest: None,
      board_wait: 0,
    }
  }

  /// A whole boat of `wood` with an empty chest in it, at rest (L3828;
  /// R568).
  pub fn with_chest(wood: WoodType) -> Boat {
    Boat {
      chest: Some(Container::new(BOAT_CHEST_SLOTS)),
      ..Boat::new(wood)
    }
  }

  /// How many riders the boat carries: two, or one beside a chest
  /// (L3828; R568).
  pub fn seats(&self) -> usize {
    if self.chest.is_some() {
      CHEST_SEATS
    } else {
      PLAIN_SEATS
    }
  }

  /// Whether a creature that touches the boat takes its back seat now:
  /// the boat has one, and is not waiting after one was put out (R568).
  pub(crate) fn takes_creature(&self) -> bool {
    self.seats() > CHEST_SEATS && self.board_wait == 0
  }

  /// The item the boat is set from, and drops as when it breaks (L3828;
  /// R568).
  pub fn item(&self) -> ItemKind {
    if self.chest.is_some() {
      ItemKind::ChestBoat(self.wood)
    } else {
      ItemKind::Boat(self.wood)
    }
  }

  /// The size and physics of a boat (L3828).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: BOAT_WIDTH,
      height: BOAT_HEIGHT,
      eye_height: BOAT_HEIGHT,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: false,
    }
  }

  /// Where the feet of a rider of the boat `body` are.
  pub fn seat(body: &Body) -> Vec3 {
    body.pos - Vec3::new(0.0, RIDER_DROP, 0.0)
  }

  /// Where the feet of a creature are in the back seat of a boat whose
  /// bottom is at `feet` and whose bow points along `yaw` (R568): behind
  /// the middle, on the boat's bottom. The body is never lower than the
  /// boat, so on land it is not in the ground.
  pub fn back_seat(feet: Vec3, yaw: f32) -> Vec3 {
    feet + Vec3::from_angles(yaw, 0.0) * -BACK_SEAT
  }

  /// Holds the body `rider` of a creature on the back seat of the boat
  /// `hull` (R568): on the seat now and at the tick before, so that it is
  /// drawn moving with the boat, facing the bow, and at rest.
  pub(crate) fn carry(hull: &Body, rider: &mut Body) {
    rider.pos = Boat::back_seat(hull.pos, hull.yaw);
    rider.prev_pos = Boat::back_seat(hull.prev_pos, hull.prev_yaw);
    rider.yaw = hull.yaw;
    rider.prev_yaw = hull.prev_yaw;
    rider.velocity = Vec3::ZERO;
    rider.fall_distance = 0.0;
    rider.on_ground = true;
  }

  /// Takes a blow of `points` and returns whether the boat breaks: at
  /// more than 40 (L3828).
  pub(crate) fn hit(&mut self, points: f32) -> bool {
    self.damage += points * BLOW_SCALE;
    self.damage > BREAK_DAMAGE
  }

  /// Moves the boat by one tick. `steer` is the rider's forward and left
  /// input, each from -1 to 1, or `None` without a rider.
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
    steer: Option<(f32, f32)>,
  ) -> BoatStep {
    self.damage = (self.damage - 1.0).max(0.0);
    body.prev_pos = body.pos;
    body.prev_yaw = body.yaw;
    body.update_fluids(w);
    if body.in_lava {
      return BoatStep::Lost;
    }
    let depth = water_depth(w, body);
    let sunk = depth.is_some_and(|d| d > BOAT_HEIGHT);
    self.sunk = if sunk { self.sunk + 1 } else { 0 };
    let drag = if sunk {
      SUNK_DRAG
    } else if depth.is_none() && body.on_ground {
      let share = if steer.is_some() { PILOT_SHARE } else { 1.0 };
      ground_friction(w, body) * share
    } else {
      FLOAT_DRAG
    };
    let mut v = body.velocity;
    v.x *= drag;
    v.z *= drag;
    self.spin *= drag as f32;
    // The lift is a share of the weight, so she floats as deep where the
    // dimension leaves less of it (R626).
    let weight = w.dimension.pull(GRAVITY);
    v.y -= weight;
    if let Some(depth) = depth {
      // At `REST_SHARE` of the hull the lift equals the weight, and it
      // grows with the hull under water.
      let share = (depth / BOAT_HEIGHT).min(1.0);
      v.y = (v.y + weight * share / REST_SHARE) * FLOAT_SETTLE;
    }
    v = v + self.row(body.yaw, steer);
    body.yaw += self.spin;
    let sweep = w.move_aabb(body.aabb(), v, 0.0);
    body.pos = body.pos + sweep.motion;
    body.on_ground = sweep.on_ground;
    body.horizontal_collision = sweep.hit_x || sweep.hit_z;
    if sweep.hit_x {
      v.x = 0.0;
    }
    if sweep.hit_y {
      v.y = 0.0;
    }
    if sweep.hit_z {
      v.z = 0.0;
    }
    body.velocity = v;
    if self.sunk >= SUNK_LIMIT {
      BoatStep::Ejects
    } else {
      BoatStep::Moved(self.spin)
    }
  }

  /// Turns the boat and swings the paddles by `steer`, and returns the
  /// speed that the rowing adds at the yaw `yaw` (L3828).
  fn row(&mut self, yaw: f32, steer: Option<(f32, f32)>) -> Vec3 {
    let (forward, left) = steer.unwrap_or((0.0, 0.0));
    // Yaw 0 looks along +z with +x to the left, so a left turn lowers it.
    self.spin -= left * STEER;
    let thrust = if forward > 0.0 {
      FORWARD * f64::from(forward)
    } else if forward < 0.0 {
      REVERSE * f64::from(forward)
    } else {
      REVERSE * f64::from(left.abs())
    };
    // A turn is rowed by the paddle of the other side.
    let straight = forward != 0.0;
    self.rowing = [straight || left < 0.0, straight || left > 0.0];
    for (swing, rows) in self.paddles.iter_mut().zip(self.rowing) {
      if rows {
        *swing += PADDLE_STEP;
      }
    }
    Vec3::from_angles(yaw, 0.0) * thrust
  }
}

/// How deep the feet of the boat `body` lie under the water's surface, the
/// highest one under its box, or `None` when no water reaches it.
fn water_depth(w: &World, body: &Body) -> Option<f64> {
  let area = body.aabb();
  let low = BlockPos::containing(area.min);
  let high = BlockPos::containing(area.max);
  let mut surface: Option<f64> = None;
  for x in low.x..=high.x {
    for z in low.z..=high.z {
      for up in 0..DEPTH_CELLS {
        let cell = BlockPos::new(x, low.y + up, z);
        let Some(f) =
          w.fluid(cell).filter(|f| f.kind == FluidKind::Water)
        else {
          break;
        };
        let height = f64::from(f.height());
        let top = f64::from(cell.y) + height;
        surface = Some(surface.map_or(top, |s| s.max(top)));
        if height < 1.0 {
          break;
        }
      }
    }
  }
  surface.map(|s| s - body.pos.y).filter(|d| *d > 0.0)
}

/// The friction of the block under the boat `body`.
fn ground_friction(w: &World, body: &Body) -> f64 {
  let blocks = &w.content().blocks;
  match body.ground_kind(w) {
    Some(kind) => f64::from(blocks.def(blocks.id(kind)).friction),
    None => FLOAT_DRAG,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, SetBlockFlags};

  /// A chunk square with a stone bed at y 60 and `water` cells of water
  /// over it, or a dry stone floor with its top at y 64.
  fn sea(water: i32) -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    for (x, z) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
      w.insert_chunk(Chunk::new(
        ChunkPos::new(x, z),
        DimensionHeights::OVERWORLD,
      ));
    }
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let wet = c.blocks.default_state(BlockKind::Water);
    for x in 0..32 {
      for z in 0..32 {
        let mut put = |y: i32, s| {
          w.set_block(BlockPos::new(x, y, z), s, SetBlockFlags::RAW)
            .expect("the chunk is loaded");
        };
        if water == 0 {
          put(63, stone);
          continue;
        }
        put(63 - water, stone);
        for y in 64 - water..64 {
          put(y, wet);
        }
      }
    }
    w
  }

  fn boat_at(x: f64, y: f64, z: f64) -> (Boat, Body) {
    let body = Body::new(Vec3::new(x, y, z), Boat::body_params());
    (Boat::new(WoodType::Oak), body)
  }

  fn run(
    b: &mut Boat,
    body: &mut Body,
    w: &World,
    steer: Option<(f32, f32)>,
    ticks: usize,
  ) -> Vec<BoatStep> {
    (0..ticks).map(|_| b.tick(body, w, steer)).collect()
  }

  #[test]
  fn r554_a_boat_comes_to_rest_on_the_surface() {
    // The surface is at y 64. It is dropped from above, and let go below.
    let w = sea(4);
    for start in [66.0, 61.2] {
      let (mut b, mut body) = boat_at(16.0, start, 16.0);
      run(&mut b, &mut body, &w, None, 300);
      let want = 64.0 - REST_SHARE * BOAT_HEIGHT;
      assert!((body.pos.y - want).abs() < 0.01, "rests at {}", body.pos.y);
      assert!(body.velocity.length() < 0.001, "{:?}", body.velocity);
    }
  }

  #[test]
  fn r554_rowing_reaches_eight_blocks_a_second() {
    // The thrust 0.04 against the drag 0.9 settles at 0.4 a tick (L3828).
    let w = sea(2);
    let (mut b, mut body) = boat_at(16.0, 63.8, 4.0);
    run(&mut b, &mut body, &w, Some((1.0, 0.0)), 50);
    assert!((body.velocity.z - 0.4).abs() < 0.01, "{:?}", body.velocity);
    assert!(body.velocity.x.abs() < 1e-6, "straight ahead");
    let (mut b, mut body) = boat_at(16.0, 63.8, 16.0);
    run(&mut b, &mut body, &w, Some((-1.0, 0.0)), 80);
    assert!(body.velocity.z < 0.0 && body.velocity.z > -0.06, "slow back");
  }

  #[test]
  fn r554_steering_left_turns_left() {
    let w = sea(2);
    let (mut b, mut body) = boat_at(16.0, 63.8, 16.0);
    let steps = run(&mut b, &mut body, &w, Some((1.0, 1.0)), 5);
    assert!(body.yaw < 0.0, "yaw {}", body.yaw);
    assert!(matches!(steps[0], BoatStep::Moved(t) if t == -1.0));
    assert!(body.pos.x > 16.0, "+x is the left of +z");
    assert_eq!(b.rowing, [true, true]);
    b.tick(&mut body, &w, Some((0.0, 1.0)));
    assert_eq!(b.rowing, [false, true], "the right paddle turns it left");
  }

  #[test]
  fn r554_a_boat_is_slow_on_land_and_stops_at_a_shore() {
    let w = sea(0);
    let (mut b, mut body) = boat_at(16.0, 64.0, 8.0);
    run(&mut b, &mut body, &w, Some((1.0, 0.0)), 40);
    assert!(body.on_ground);
    assert!(body.velocity.z > 0.0 && body.velocity.z < 0.1);
    let mut w = sea(2);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..32 {
      w.set_block(BlockPos::new(x, 63, 24), stone, SetBlockFlags::RAW)
        .expect("loaded");
      w.set_block(BlockPos::new(x, 64, 24), stone, SetBlockFlags::RAW)
        .expect("loaded");
    }
    let (mut b, mut body) = boat_at(16.0, 63.8, 16.0);
    run(&mut b, &mut body, &w, Some((1.0, 0.0)), 80);
    assert!((body.pos.z - (24.0 - BOAT_WIDTH / 2.0)).abs() < 1e-6);
    assert!(body.horizontal_collision);
  }

  #[test]
  fn r554_five_quick_blows_by_hand_break_a_boat_and_damage_wears_off() {
    let w = sea(2);
    let (mut b, mut body) = boat_at(16.0, 63.8, 16.0);
    let broke: Vec<bool> = (0..5).map(|_| b.hit(1.0)).collect();
    assert_eq!(broke, [false, false, false, false, true]);
    let mut b = Boat::new(WoodType::Oak);
    b.hit(4.0);
    run(&mut b, &mut body, &w, None, 40);
    assert_eq!(b.damage, 0.0);
  }

  #[test]
  fn r554_a_boat_held_under_water_puts_its_rider_out_after_60_ticks() {
    let w = sea(20);
    let (mut b, mut body) = boat_at(16.0, 45.0, 16.0);
    let mut steps = Vec::new();
    for _ in 0..60 {
      body.pos.y = 45.0;
      body.velocity.y = 0.0;
      steps.push(b.tick(&mut body, &w, Some((0.0, 0.0))));
    }
    assert!(!steps[..59].contains(&BoatStep::Ejects));
    assert_eq!(steps[59], BoatStep::Ejects);
  }

  /// The body of a creature `height` blocks tall, at the origin.
  fn creature(height: f64) -> Body {
    let params = BodyParams {
      width: 0.9,
      height,
      eye_height: height * 0.8,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: false,
      fire_immune: false,
    };
    Body::new(Vec3::ZERO, params)
  }

  #[test]
  fn r568_a_boat_with_a_chest_has_27_slots_one_seat_and_its_own_item() {
    let plain = Boat::new(WoodType::Cherry);
    assert!(plain.chest.is_none());
    assert_eq!(plain.seats(), 2, "two riders (L3828)");
    assert_eq!(plain.item(), ItemKind::Boat(WoodType::Cherry));
    assert!(plain.takes_creature());
    let chest = Boat::with_chest(WoodType::Cherry);
    let slots = chest.chest.as_ref().expect("a chest").len();
    assert_eq!(slots, 27, "L3828");
    assert_eq!(chest.seats(), 1, "one beside the chest (L3828)");
    assert_eq!(chest.item(), ItemKind::ChestBoat(WoodType::Cherry));
    assert!(!chest.takes_creature(), "the chest has the back seat");
    let mut waiting = Boat::new(WoodType::Oak);
    waiting.board_wait = 1;
    assert!(!waiting.takes_creature(), "it waits after one was put out");
  }

  #[test]
  fn r568_the_back_seat_is_behind_the_middle_on_the_bottom() {
    let feet = Vec3::new(8.0, 64.0, 8.0);
    // A bow along +z: the seat is 0.6 back, level with the bottom.
    let seat = Boat::back_seat(feet, 0.0);
    let want = Vec3::new(8.0, 64.0, 8.0 - BACK_SEAT);
    assert!((seat - want).length() < 1e-9, "{seat:?}");
    // A bow along -x: the stern is toward +x.
    let seat = Boat::back_seat(feet, 90.0);
    let want = Vec3::new(8.0 + BACK_SEAT, 64.0, 8.0);
    assert!((seat - want).length() < 1e-9, "{seat:?}");
  }

  #[test]
  fn r568_carry_holds_a_creature_on_the_seat_at_rest() {
    let (_, mut hull) = boat_at(8.0, 64.0, 8.0);
    hull.prev_pos = Vec3::new(8.0, 64.0, 7.5);
    hull.yaw = 30.0;
    hull.prev_yaw = 20.0;
    let mut rider = creature(0.9);
    rider.velocity = Vec3::new(0.3, -0.5, 0.1);
    rider.fall_distance = 4.0;
    Boat::carry(&hull, &mut rider);
    assert_eq!(rider.pos, Boat::back_seat(hull.pos, 30.0));
    assert_eq!(rider.prev_pos, Boat::back_seat(hull.prev_pos, 20.0));
    assert_eq!(rider.pos.y, hull.pos.y, "on the boat's bottom");
    assert_eq!((rider.yaw, rider.prev_yaw), (30.0, 20.0));
    assert_eq!(rider.velocity, Vec3::ZERO);
    assert_eq!(rider.fall_distance, 0.0);
    assert!(rider.on_ground);
  }
}
