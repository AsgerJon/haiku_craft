//! Riding: a player in a boat (Spec 8.10.4; R554).
//!
//! The boat is an entity and is moved by the entity store. The player
//! keeps its id, hands it the input, and is carried to its seat after it
//! has moved. Sneaking leaves it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Aabb, EntityId, Vec3};
use haiku_world::World;

use crate::player::Player;
use crate::player_input::PlayerInput;
use crate::pose::Pose;
use crate::travel_outcome::TravelOutcome;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The width of a boat, in blocks (L3828).
pub const BOAT_WIDTH: f64 = 1.375;

/// The height of a boat, in blocks (L3828).
pub const BOAT_HEIGHT: f64 = 0.5625;

/// How far under the boat's feet the rider's feet are, so that the eyes
/// sit low and the legs are in the hull. APPROX: the spec gives no seat.
pub const RIDER_DROP: f64 = 0.35;

/// How far the rider's head turns from the boat's bow, in degrees
/// (L3828).
const HEAD_LIMIT: f32 = 105.0;

/// How far from the middle of the boat the player steps out, in blocks.
/// APPROX: the spec gives no rule for leaving.
const STEP_OUT: f64 = 1.1;

/// The ways tried to step out, in turns of 45 degrees from the look: the
/// right and the left side first, then ahead, then the rest. APPROX.
const WAYS_OUT: [f64; 8] = [2.0, 6.0, 0.0, 1.0, 7.0, 3.0, 5.0, 4.0];

/// The heights tried to step out to, from the cell of the boat's feet:
/// level, one up onto a shore, and one down.
const HEIGHTS_OUT: [f64; 3] = [0.0, 1.0, -1.0];

/// How far the ground may be under the feet of a place to step out to.
const GROUND_PROBE: f64 = 0.05;

/// How much a box is shrunk before it is tested for free room, so that
/// touching faces do not count.
const ROOM_INSET: f64 = 1e-4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Player {
  /// Sits the player in the boat `id`, whose seat is `seat`.
  pub fn board(&mut self, id: EntityId, seat: Vec3) {
    self.vehicle = Some(id);
    self.carried = None;
    self.steer = (0.0, 0.0);
    self.abilities.flying = false;
    self.body.pos = seat;
    self.body.velocity = Vec3::ZERO;
    self.body.fall_distance = 0.0;
  }

  /// One tick in the boat, in place of the movement: the input goes to
  /// the oars, and sneaking leaves the boat.
  pub(crate) fn ride(
    &mut self,
    input: &PlayerInput,
    w: &World,
  ) -> TravelOutcome {
    self.body.prev_pos = self.body.pos;
    // A boat that is not ticked turns nobody in this tick (R586).
    self.carried = self.carried.map(|(bow, _)| (bow, 0.0));
    if input.sneak {
      self.leave_boat(w);
    } else {
      self.steer = (input.forward, input.strafe);
    }
    self.body.update_fluids(w);
    // The boat keeps the body out of the water, and the push of a flow
    // moves the boat, not the rider.
    self.body.in_water = false;
    self.body.velocity = Vec3::ZERO;
    self.body.fall_distance = 0.0;
    self.body.on_ground = true;
    TravelOutcome {
      landed: None,
      landed_on: None,
      moved: Vec3::ZERO,
    }
  }

  /// Carries the rider with the boat: to `seat`, and turned by `turn`
  /// degrees, with the look held within `HEAD_LIMIT` of `bow`, the yaw of
  /// the boat.
  pub fn carry(&mut self, seat: Vec3, bow: f32, turn: f32) {
    self.body.pos = seat;
    let off = (self.body.yaw + turn - bow + 180.0).rem_euclid(360.0) - 180.0;
    let held = off.clamp(-HEAD_LIMIT, HEAD_LIMIT);
    let turned = turn + held - off;
    self.body.yaw += turned;
    self.turned += turned;
    // The frames show the limit of the head at once, so the tick that
    // applies it turns the look no further. The tick that boards has no
    // frame with the limit before it (R586).
    let shown = if self.carried.is_some() { turn } else { turned };
    self.carried = Some((bow, shown));
  }

  /// The yaw that a frame shows at `partial` of the way to the next tick,
  /// for the look `yaw` of the game: that look itself on foot (R586).
  ///
  /// In a boat the look turns with it. The boat turns in ticks, and the
  /// turn of the last one is spread over the frames up to the next. The
  /// head stops at `HEAD_LIMIT` in the frame that reaches it, not in the
  /// tick after, or the view would run ahead and come back.
  pub fn seen_yaw(&self, yaw: f32, partial: f32) -> f32 {
    let Some((bow, turn)) = self.carried.filter(|_| self.vehicle.is_some())
    else {
      return yaw;
    };
    let off = (yaw - bow + 180.0).rem_euclid(360.0) - 180.0;
    let held = off.clamp(-HEAD_LIMIT, HEAD_LIMIT);
    yaw + held - off - turn * (1.0 - partial)
  }

  /// The degrees the boat has turned the player since the last call. The
  /// game takes them into its own look, which the next input carries.
  pub fn take_turned(&mut self) -> f32 {
    std::mem::take(&mut self.turned)
  }

  /// Leaves the boat for the first free place with ground beside it, or
  /// else for the top of the boat, from where the player falls into the
  /// water.
  pub fn leave_boat(&mut self, w: &World) {
    if self.vehicle.take().is_none() {
      return;
    }
    self.steer = (0.0, 0.0);
    let boat = self.body.pos + Vec3::new(0.0, RIDER_DROP, 0.0);
    self.body.pos = step_out(w, boat, self.body.yaw);
    self.body.velocity = Vec3::ZERO;
  }

  /// Where the player is saved: in a boat, on its bottom, since the boat
  /// is not ridden after a load and the seat may lie in the ground. It is
  /// also where the things fall from that a player lets go of or leaves
  /// at his death: dropped at the seat of a boat on land, they would lie
  /// inside the ground (R564).
  pub fn saved_feet(&self) -> Vec3 {
    if self.vehicle.is_some() {
      self.body.pos + Vec3::new(0.0, RIDER_DROP, 0.0)
    } else {
      self.body.pos
    }
  }
}

/// Where a player who looks along `yaw` stands after leaving the boat whose
/// feet are at `boat`.
fn step_out(w: &World, boat: Vec3, yaw: f32) -> Vec3 {
  let (width, height, _) = Pose::Standing.size();
  let room = |feet: Vec3| {
    let body = Aabb::of_body(feet, width, height);
    let inner = body.inflate(-ROOM_INSET, -ROOM_INSET, -ROOM_INSET);
    let below = body.offset(Vec3::new(0.0, -GROUND_PROBE, 0.0));
    w.collisions(inner).is_empty() && !w.collisions(below).is_empty()
  };
  for up in HEIGHTS_OUT {
    for way in WAYS_OUT {
      let along = Vec3::from_angles(yaw + 45.0 * way as f32, 0.0) * STEP_OUT;
      let mut feet = boat + along;
      feet.y = boat.y.floor() + up;
      if room(feet) {
        return feet;
      }
    }
  }
  boat + Vec3::new(0.0, BOAT_HEIGHT, 0.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::game_mode::GameMode;
  use haiku_content::{BlockKind, Content, RockKind};
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, SetBlockFlags};

  /// One chunk with a stone floor whose top is at y 64, for z up to 7.
  fn shore() -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..8 {
        w.set_block(BlockPos::new(x, 63, z), stone, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
      }
    }
    w
  }

  fn rider(boat: Vec3) -> Player {
    let mut p =
      Player::new(Vec3::ZERO, GameMode::Survival, Content::get());
    p.board(EntityId(7), boat - Vec3::new(0.0, RIDER_DROP, 0.0));
    p
  }

  #[test]
  fn r554_the_rider_steers_and_stays_in_the_seat() {
    let w = shore();
    let mut p = rider(Vec3::new(8.5, 63.8, 12.5));
    let seat = p.body.pos;
    let input = PlayerInput {
      forward: 1.0,
      strafe: -1.0,
      ..PlayerInput::default()
    };
    p.ride(&input, &w);
    assert_eq!(p.steer, (1.0, -1.0));
    assert_eq!(p.body.pos, seat);
    assert_eq!(p.vehicle, Some(EntityId(7)));
  }

  #[test]
  fn r554_sneaking_steps_out_onto_the_shore() {
    // The boat floats at z 8.8, against a shore that ends at z 8 and
    // whose top is one cell over the water the boat lies in.
    let w = shore();
    let mut p = rider(Vec3::new(8.5, 63.7, 8.8));
    let sneak = PlayerInput {
      sneak: true,
      ..PlayerInput::default()
    };
    p.ride(&sneak, &w);
    assert_eq!(p.vehicle, None);
    assert_eq!(p.body.pos.y, 64.0, "on the shore: {:?}", p.body.pos);
    assert!(p.body.pos.z < 8.3);
    // Far from any ground the player stands up in the boat.
    let mut p = rider(Vec3::new(8.5, 63.7, 13.0));
    p.ride(&sneak, &w);
    let top = Vec3::new(8.5, 63.7 + BOAT_HEIGHT, 13.0);
    assert!((p.body.pos - top).length() < 1e-9, "{:?}", p.body.pos);
  }

  #[test]
  fn r554_the_boat_turns_the_look_and_holds_the_head() {
    let mut p = rider(Vec3::new(8.5, 63.8, 12.5));
    p.body.yaw = 30.0;
    p.carry(p.body.pos, -10.0, -10.0);
    assert_eq!(p.body.yaw, 20.0, "turned with the boat");
    assert_eq!(p.take_turned(), -10.0);
    assert_eq!(p.take_turned(), 0.0);
    // Looking back over the shoulder stops at 105 degrees from the bow.
    p.body.yaw = 170.0;
    p.carry(p.body.pos, 0.0, 0.0);
    assert_eq!(p.body.yaw, 105.0);
    p.body.yaw = -170.0 + 720.0;
    p.carry(p.body.pos, 0.0, 0.0);
    assert_eq!(p.body.yaw, 720.0 - 105.0);
  }

  #[test]
  fn r586_the_view_of_a_rider_turns_with_the_boat_between_the_ticks() {
    let w = shore();
    let mut p = rider(Vec3::new(8.5, 63.8, 12.5));
    assert_eq!(p.seen_yaw(30.0, 0.0), 30.0, "no tick in the boat yet");
    p.body.yaw = 30.0;
    p.carry(p.body.pos, -10.0, -10.0);
    // The game has 20 degrees now. The frame after the tick still shows
    // the 30 of the frame before it, and the last frame shows the 20.
    assert_eq!(p.seen_yaw(20.0, 0.0), 30.0);
    assert_eq!(p.seen_yaw(20.0, 0.5), 25.0);
    assert_eq!(p.seen_yaw(20.0, 1.0), 20.0);
    // The mouse shows at once on top of it.
    assert_eq!(p.seen_yaw(27.0, 0.5), 32.0);
    // A boat that is not ticked does not turn the view again.
    p.ride(&PlayerInput::default(), &w);
    assert_eq!(p.seen_yaw(20.0, 0.0), 20.0);
    p.vehicle = None;
    assert_eq!(p.seen_yaw(300.0, 0.0), 300.0, "free on foot");
  }

  #[test]
  fn r586_the_head_of_a_rider_stops_in_the_frame_that_reaches_the_limit() {
    let mut p = rider(Vec3::new(8.5, 63.8, 12.5));
    p.carry(p.body.pos, 0.0, 0.0);
    // The mouse asks for 170 degrees between two ticks.
    assert_eq!(p.seen_yaw(170.0, 0.9), 105.0);
    // The next tick turns the boat by 8 degrees and holds the head: the
    // view goes on from the 105 degrees and does not come back.
    p.body.yaw = 170.0;
    p.carry(p.body.pos, 8.0, 8.0);
    let yaw = p.body.yaw;
    assert_eq!(yaw, 113.0);
    assert_eq!(p.seen_yaw(yaw, 0.0), 105.0);
    assert_eq!(p.seen_yaw(yaw, 1.0), 113.0);
    // A player who boards with his back to the bow is turned round over
    // the tick, not in one frame.
    let mut p = rider(Vec3::new(8.5, 63.8, 12.5));
    p.body.yaw = 170.0;
    p.carry(p.body.pos, 0.0, 0.0);
    assert_eq!(p.seen_yaw(105.0, 0.0), 170.0);
    assert_eq!(p.seen_yaw(105.0, 1.0), 105.0);
  }
}
