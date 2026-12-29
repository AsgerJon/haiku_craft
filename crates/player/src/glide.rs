//! Gliding with wings, by the elytra spec of 12 December 2026: its
//! sections "Gliding state", "Flight physics", "Wear and collision
//! damage" and "Firework rocket boost" (R558).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorPiece, DamageSource, DamageType, ItemKind, ItemUse, StatusEffect,
};
use haiku_core::{Rng, Vec3};
use haiku_items::{EquipmentSlot, Hand};
use haiku_world::World;

use crate::game_mode::GameMode;
use crate::player::Player;
use crate::player_event::PlayerEvent;
use crate::player_input::PlayerInput;
use crate::pose::Pose;
use crate::sleep_state::SleepState;
use crate::travel_outcome::TravelOutcome;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of gravity that the wings cancel for a level look (step 1).
const LIFT: f64 = 0.75;

/// The share of the fall speed that a tick turns into forward speed, at a
/// level look (step 2).
const FALL_TO_SPEED: f64 = 0.1;

/// The share of the horizontal speed that a tick of looking straight up
/// takes (step 3).
const CLIMB_COST: f64 = 0.04;

/// The height a climb gives for the speed it takes (step 3).
const CLIMB_GAIN: f64 = 3.2;

/// The share of the way to the look direction that the horizontal velocity
/// turns in a tick (step 4).
const TURN: f64 = 0.1;

/// What a tick leaves of the horizontal velocity (step 5).
const SIDE_DRAG: f64 = 0.99;

/// What a tick leaves of the vertical velocity (step 5).
const DOWN_DRAG: f64 = 0.98;

/// The most that gravity pulls a glider under Slow Falling that does not
/// rise.
const SLOW_GRAVITY: f64 = 0.01;

/// A glider that falls slower than this, in blocks per tick, has its fall
/// distance cut to `SOFT_FALL`.
const SOFT_FALL_SPEED: f64 = 0.5;

/// The fall distance, in blocks, of a glider that falls slowly.
const SOFT_FALL: f64 = 1.0;

/// The ticks of gliding that cost the wings a point of durability.
const WEAR_TICKS: u32 = 20;

/// The points of a crash for each block per tick of speed lost in it.
const CRASH_POINTS: f64 = 10.0;

/// The points that every crash is spared.
const CRASH_SPARED: f64 = 3.0;

/// The speed a rocket pulls a glider to, in blocks per tick.
const ROCKET_SPEED: f64 = 1.5;

/// The velocity a rocket adds each tick along the look.
const ROCKET_PUSH: f64 = 0.1;

/// The share of what is missing to `ROCKET_SPEED` that a rocket adds each
/// tick.
const ROCKET_PULL: f64 = 0.5;

/// The ticks a rocket burns for each step of one plus its flight duration.
const ROCKET_TICKS: u32 = 10;

/// The two chance parts of a rocket's burning: 0 to 5 and 0 to 6 ticks.
/// These are the counts of outcomes.
const ROCKET_CHANCE: [u32; 2] = [6, 7];

/// How far the wings open or fold in a tick, as a share of the whole way.
/// APPROX: own art, the spec does not describe the movement.
const SPREAD_STEP: f32 = 0.12;

/// The degrees a glider banks for each degree that its path lags behind its
/// look. A steady turn of 90 degrees a second banks it by about 30 (own
/// value, R559).
const BANK_SHARE: f64 = 0.7;

/// The steepest bank, in degrees (own value, R559).
const MOST_BANK: f64 = 40.0;

/// The horizontal speed, in blocks per tick, from which a glider banks in
/// full. A slower one banks less (own value, R559).
const BANK_SPEED: f64 = 0.5;

/// The share of the way to the bank of a turn that a tick takes, so that
/// the view leans and levels smoothly (own value, R559).
const BANK_EASE: f32 = 0.2;

/// A bank below this many degrees, in level flight, is none.
const LEVEL_BANK: f32 = 0.01;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The velocity of a glider a tick after `v`, in blocks per tick, before
/// the move of that tick. `look` is the unit look vector and `pitch` its
/// angle in degrees, positive downward. The five steps are those of the
/// spec, in its order.
pub(crate) fn glide_velocity(
  v: Vec3,
  look: Vec3,
  pitch: f32,
  gravity: f64,
) -> Vec3 {
  let angle = f64::from(pitch).to_radians();
  let level = angle.cos() * angle.cos();
  let speed = v.horizontal_length();
  let flat = look.horizontal_length();
  let mut v = v;
  v.y += gravity * (LIFT * level - 1.0);
  if flat > 0.0 {
    let (dx, dz) = (look.x / flat, look.z / flat);
    if v.y < 0.0 {
      let gain = -FALL_TO_SPEED * v.y * level;
      v = v + Vec3::new(dx * gain, gain, dz * gain);
    }
    if angle < 0.0 {
      let cost = CLIMB_COST * speed * -angle.sin();
      v = v + Vec3::new(-dx * cost, CLIMB_GAIN * cost, -dz * cost);
    }
    v.x += TURN * (dx * speed - v.x);
    v.z += TURN * (dz * speed - v.z);
  }
  Vec3::new(v.x * SIDE_DRAG, v.y * DOWN_DRAG, v.z * SIDE_DRAG)
}

/// The velocity `v` after one tick of a burning rocket along `look`.
pub(crate) fn rocket_velocity(v: Vec3, look: Vec3) -> Vec3 {
  v + look * ROCKET_PUSH + (look * ROCKET_SPEED - v) * ROCKET_PULL
}

/// The ticks that a rocket of flight duration `duration` burns: 20 to 31,
/// 30 to 41, or 40 to 51 for a duration of 1, 2, or 3.
pub(crate) fn rocket_ticks(duration: u8, rng: &mut Rng) -> u32 {
  let chance: u32 = ROCKET_CHANCE.map(|n| rng.below(n)).iter().sum();
  ROCKET_TICKS * (1 + u32::from(duration)) + chance
}

/// The points that a glider takes when a move against something cuts its
/// horizontal speed from `before` to `after`, or `None` for a light bump.
pub(crate) fn crash_damage(before: f64, after: f64) -> Option<f32> {
  let points = CRASH_POINTS * (before - after) - CRASH_SPARED;
  (points > 0.0).then_some(points as f32)
}

/// The bank, in degrees, of a glider with velocity `v` that looks along
/// `look`: positive in a turn to the left, which lowers the left side. It
/// grows with the angle from the path to the look, so it is there for as
/// long as the turn is. A steep look has little direction to the side, and
/// banks little (the owner, 2026-12-12; R559).
pub(crate) fn turn_bank(v: Vec3, look: Vec3) -> f64 {
  let flat = look.horizontal_length();
  let speed = v.horizontal_length();
  if flat <= 0.0 || speed <= 0.0 {
    return 0.0;
  }
  // Seen from above, a positive side is a look to the left of the path.
  let side = v.z * look.x - v.x * look.z;
  let along = v.x * look.x + v.z * look.z;
  let lag = side.atan2(along).to_degrees();
  let bank = (lag * BANK_SHARE).clamp(-MOST_BANK, MOST_BANK);
  bank * flat * (speed / BANK_SPEED).min(1.0)
}

impl Player {
  /// Whether the player glides now.
  pub fn is_gliding(&self) -> bool {
    self.gliding
  }

  /// How far the wings are open at `partial` of the way to the next tick,
  /// from 0 to 1.
  pub fn wing_spread(&self, partial: f32) -> f32 {
    let (before, now) = self.spread;
    before + (now - before) * partial
  }

  /// The bank of a glider at `partial` of the way to the next tick, in
  /// degrees: positive with the left side down, as in a turn to the left
  /// (R559). A dead player is level: his tick eases the bank no more, so
  /// the pair of the tick of his death would tilt the view until the
  /// respawn (R564).
  pub fn bank(&self, partial: f32) -> f32 {
    if self.dead {
      return 0.0;
    }
    let (before, now) = self.bank;
    before + (now - before) * partial
  }

  /// Whether a rocket is carrying the glider now.
  pub fn is_boosted(&self) -> bool {
    self.gliding && !self.rockets.is_empty()
  }

  /// Whether the player can glide: in the air, not in a vehicle, and with
  /// wings in the chest slot whose next point of wear does not break them.
  /// Wings at their last point carry no more.
  ///
  /// The spec also names Levitation, which is no effect of this game. A
  /// player in creative flight does not glide (APPROX: the spec does not
  /// name that flight). Nor does a player in bed, or a spectator, who
  /// touches no item (L4177; APPROX: the list of the spec names neither
  /// state; R564).
  fn can_glide(&self) -> bool {
    if self.body.on_ground || self.vehicle.is_some() || self.abilities.flying
    {
      return false;
    }
    if self.sleep != SleepState::Awake
      || self.game_mode == GameMode::Spectator
    {
      return false;
    }
    let Some(worn) = self.inventory.equipment(EquipmentSlot::Chest) else {
      return false;
    };
    let content = self.content();
    worn.def(content).kind == ItemKind::Elytra && !worn.is_worn_out(content)
  }

  /// Starts or ends the glide of this tick, before the pose is set.
  ///
  /// It starts when jump goes down while the player can glide, is not at a
  /// ladder or vine, and is not in water or lava. It ends in the first tick
  /// the player cannot glide, or at a ladder or vine. Water and lava do not
  /// end it: there the rules of the fluid move the body, and the glide goes
  /// on in the air (APPROX: the spec ends a glide for its named reasons
  /// only, and gives no movement for a glider in a fluid).
  ///
  /// APPROX: only a new press counts, not a key held since the ground. The
  /// spec leaves this open ("Gaps").
  pub(crate) fn update_glide(&mut self, input: &PlayerInput, w: &World) {
    let pressed = input.jump && !self.jump_held;
    self.jump_held = input.jump;
    let wet = self.body.in_water || self.body.in_lava;
    let starts = pressed && !wet;
    self.gliding = (self.gliding || starts)
      && self.can_glide()
      && !self.body.on_climbable(w);
    if !self.gliding {
      self.glide_ticks = 0;
    }
    let (_, open) = self.spread;
    let next = if self.gliding {
      (open + SPREAD_STEP).min(1.0)
    } else {
      (open - SPREAD_STEP).max(0.0)
    };
    self.spread = (open, next);
    self.ease_bank();
  }

  /// Leans a glider toward the bank of its turn, and anyone else back to
  /// level (R559).
  fn ease_bank(&mut self) {
    let wet = self.body.in_water || self.body.in_lava;
    let wanted = if self.gliding && !wet {
      turn_bank(self.body.velocity, self.look()) as f32
    } else {
      0.0
    };
    let (_, now) = self.bank;
    let next = now + (wanted - now) * BANK_EASE;
    let level = wanted == 0.0 && next.abs() < LEVEL_BANK;
    self.bank = (now, if level { 0.0 } else { next });
  }

  /// Burns the attached rockets for a tick. Each pulls a glider along, and
  /// burns on without a pull when the glide has ended.
  ///
  /// APPROX: the pull comes before the flight rules of the same tick; the
  /// spec says only that both apply in every tick.
  pub(crate) fn burn_rockets(&mut self) {
    let look = self.look();
    for left in &mut self.rockets {
      *left -= 1;
      if self.gliding {
        self.body.velocity = rocket_velocity(self.body.velocity, look);
      }
    }
    self.rockets.retain(|left| *left > 0);
  }

  /// Moves a glider by one tick.
  ///
  /// A fast glider can reach the edge of the loaded land. It then hangs
  /// where it is, with its speed, until the land ahead is there: an
  /// unloaded chunk is solid to a body, and would be a crash (our rule).
  ///
  /// The share of gravity is that of the dimension (R626). Slow Falling
  /// sets a limit to the pull, so it is the same limit everywhere.
  pub(crate) fn glide(&mut self, w: &World) -> TravelOutcome {
    if !self.body.has_land_ahead(w) {
      return self.body.hang();
    }
    self.body.update_fluids(w);
    let mut gravity = w.dimension.pull(self.body.params.gravity);
    let slow = self.effects.get(StatusEffect::SlowFalling).is_some();
    if slow && self.body.velocity.y <= 0.0 {
      gravity = gravity.min(SLOW_GRAVITY);
    }
    let (look, pitch) = (self.look(), self.body.pitch);
    let v = glide_velocity(self.body.velocity, look, pitch, gravity);
    if v.y > -SOFT_FALL_SPEED && self.body.fall_distance > SOFT_FALL {
      self.body.fall_distance = SOFT_FALL;
    }
    self.flown = Some(v.horizontal_length());
    self.body.glide(w, v)
  }

  /// The wear and the crash of a glide, after its move. Returns the points
  /// of a crash that hurt the player.
  pub(crate) fn finish_glide(
    &mut self,
    w: &mut World,
    rng: &mut Rng,
  ) -> Option<f32> {
    let flown = self.flown.take();
    if !self.gliding {
      return None;
    }
    self.glide_ticks += 1;
    let due = self.glide_ticks.is_multiple_of(WEAR_TICKS);
    if due && !self.abilities.infinite_materials {
      let content = self.content();
      let slot = self.inventory.worn_mut(ArmorPiece::Chestplate);
      let wings = slot.as_mut().expect("a glider wears wings");
      wings.wear(1, content, rng);
    }
    let before = flown.filter(|_| self.body.horizontal_collision)?;
    let after = self.body.velocity.horizontal_length();
    let points = crash_damage(before, after)?;
    let src = DamageSource::new(DamageType::FlyIntoWall);
    let outcome = self.hurt(&src, points, w, rng);
    (outcome.dealt > 0.0).then_some(points)
  }

  /// Lights the rocket in `hand`, which attaches it to a glider. It does
  /// nothing for a player who does not glide. One is used up unless the
  /// player is in creative. Returns whether a rocket was lit.
  ///
  /// The use comes after the move of its tick. A player who has just
  /// landed, or whose wings have just given their last point, glides no
  /// more by the spec, though `gliding` falls only in the next tick: no
  /// rocket is lit then (R564).
  ///
  /// The spec also breaks the leads the player holds, and counts the use
  /// in the statistics; the game has neither leads nor that statistic.
  pub(crate) fn try_light_rocket(
    &mut self,
    hand: Hand,
    rng: &mut Rng,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    if !self.gliding || !self.can_glide() {
      return false;
    }
    let Some(held) = self.inventory.hand(hand) else {
      return false;
    };
    let ItemUse::Rocket(duration) = held.def(self.content()).use_kind else {
      return false;
    };
    self.rockets.push(rocket_ticks(duration, rng));
    events.push(PlayerEvent::RocketLit { pos: self.body.pos });
    if !self.abilities.infinite_materials {
      let slot = self.inventory.hand_mut(hand);
      let stack = slot.as_mut().expect("the rocket is in the hand");
      stack.count -= 1;
      if stack.count == 0 {
        *slot = None;
      }
    }
    self.start_swing(hand);
    true
  }

  /// Puts on the armour, head or wings in `hand`, and takes what was worn
  /// there into the hand. A stack is not put on, since its place in the
  /// hand is taken (APPROX: only a head stacks, and no document says what
  /// a stack of heads does), and nor is anything over a piece under the
  /// Curse of Binding. A spectator puts nothing on (L4177). Returns
  /// whether something was put on.
  ///
  /// What is worn is what has a place to be worn in, whatever its use
  /// is: the rows of the heads name no use (R564).
  pub(crate) fn try_equip(
    &mut self,
    hand: Hand,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    if self.game_mode == GameMode::Spectator {
      return false;
    }
    let Some(held) = self.inventory.hand(hand) else {
      return false;
    };
    let def = held.def(self.content());
    let Some(piece) = def.worn_piece() else {
      return false;
    };
    if held.count != 1 || self.inventory.is_bound(piece) {
      return false;
    }
    let held = self.inventory.hand_mut(hand).take();
    let worn = std::mem::replace(self.inventory.worn_mut(piece), held);
    *self.inventory.hand_mut(hand) = worn;
    events.push(PlayerEvent::Equipped { kind: def.kind });
    self.start_swing(hand);
    true
  }

  /// The pose a glider takes, when the player glides.
  pub(crate) fn glide_pose(&self) -> Option<Pose> {
    self.gliding.then_some(Pose::Gliding)
  }

  /// Ends the glide and puts out the lit rockets, for a player who is set
  /// down at rest in another place, as after a change of dimension. The
  /// wings fold and the bank levels by themselves in the ticks after
  /// (R564).
  pub fn end_glide(&mut self) {
    self.gliding = false;
    self.glide_ticks = 0;
    self.rockets.clear();
    // A load reads a glide back from the saved pose (R558), and a save
    // may come before the next tick sets the pose.
    if self.pose == Pose::Gliding {
      self.pose = Pose::Standing;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The pull of gravity on a player.
  const G: f64 = 0.08;

  /// The flight from `v` toward +z with the look at `pitch` degrees (down
  /// is positive) for `ticks`: the velocity at the end, and how far it went
  /// along and down.
  fn fly(v: Vec3, pitch: f32, ticks: u32) -> (Vec3, f64, f64) {
    let look = Vec3::from_angles(0.0, pitch);
    let (mut v, mut at) = (v, Vec3::ZERO);
    for _ in 0..ticks {
      v = glide_velocity(v, look, pitch, G);
      at = at + v;
    }
    (v, at.z, -at.y)
  }

  /// Asserts that two velocities agree to `1e-9`.
  fn close(a: Vec3, b: Vec3) {
    assert!((a - b).length() < 1e-9, "{a:?} is not {b:?}");
  }

  #[test]
  fn r558_a_level_tick_follows_the_five_steps() {
    // Worked by hand from v = (0, 0, 1): y = -0.02, then 0.002 of it goes
    // forward and up, then the turn takes a tenth of the 0.002 back.
    let look = Vec3::from_angles(0.0, 0.0);
    let v = glide_velocity(Vec3::new(0.0, 0.0, 1.0), look, 0.0, G);
    close(v, Vec3::new(0.0, -0.018 * 0.98, 1.0018 * 0.99));
  }

  #[test]
  fn r558_a_climbing_tick_trades_speed_for_height() {
    // At 30 degrees up: c = 0.75 and e = 0.02. y = -0.08 * 0.4375, then
    // d = 0.0026250, then e, then the turn.
    let look = Vec3::from_angles(0.0, -30.0);
    let v = glide_velocity(Vec3::new(0.0, 0.0, 1.0), look, -30.0, G);
    let (d, e) = (0.1 * 0.035 * 0.75, 0.02);
    let y = -0.035 + d + 3.2 * e;
    let z = 1.0 + d - e;
    let turned = z + 0.1 * (1.0 - z);
    close(v, Vec3::new(0.0, y * 0.98, turned * 0.99));
    assert!(v.y > 0.0, "does not climb");
  }

  #[test]
  fn r558_a_look_straight_down_has_no_lift_and_no_side() {
    // The look has no direction to the side worth the name, and the wings
    // cancel no gravity.
    let look = Vec3::from_angles(0.0, 90.0);
    let v = glide_velocity(Vec3::ZERO, look, 90.0, G);
    assert!((v.y + 0.08 * 0.98).abs() < 1e-9, "{v:?}");
    assert!(v.horizontal_length() < 1e-9, "{v:?}");
  }

  #[test]
  fn r558_a_level_look_glides_ten_blocks_for_each_block_down() {
    let (v, far, down) = fly(Vec3::new(0.0, 0.0, 1.0), 0.0, 2000);
    // At the steady state of the five steps: y settles where gravity, the
    // trade, and the drag balance.
    let y = -0.02 * 0.9 * 0.98 / (1.0 - 0.9 * 0.98);
    assert!((v.y - y).abs() < 1e-6, "falls {} a tick", v.y);
    let ratio = far / down;
    assert!((9.5..10.6).contains(&ratio), "{far} along for {down} down");
  }

  #[test]
  fn r558_the_flight_turns_toward_the_look() {
    let look = Vec3::from_angles(90.0, 0.0);
    let mut v = Vec3::new(0.0, 0.0, 1.0);
    for _ in 0..60 {
      v = glide_velocity(v, look, 0.0, G);
    }
    let side = Vec3::new(v.x, 0.0, v.z).normalized();
    assert!(side.dot(look) > 0.99, "flies along {side:?}");
  }

  #[test]
  fn r558_a_rocket_settles_near_its_speed() {
    let look = Vec3::from_angles(0.0, 0.0);
    let mut v = Vec3::ZERO;
    for _ in 0..40 {
      v = rocket_velocity(v, look);
    }
    // The pull of the rule alone rests at 1.5 + 0.1 / 0.5.
    assert!((v.z - 1.7).abs() < 1e-6, "{v:?}");
  }

  #[test]
  fn r558_a_rocket_burns_the_ticks_of_its_duration() {
    let mut rng = Rng::new(558);
    for (duration, low, high) in [(1, 20, 31), (2, 30, 41), (3, 40, 51)] {
      let all: Vec<u32> = (0..4000)
        .map(|_| rocket_ticks(duration, &mut rng))
        .collect();
      assert_eq!(all.iter().min(), Some(&low));
      assert_eq!(all.iter().max(), Some(&high));
    }
  }

  #[test]
  fn r559_a_turn_banks_toward_its_side_and_straight_flight_does_not() {
    // Yaw 0 looks along +z, and a growing yaw turns to the right.
    let v = Vec3::new(0.0, -0.1, 1.0);
    let bank =
      |yaw: f32, pitch: f32| turn_bank(v, Vec3::from_angles(yaw, pitch));
    assert!(bank(0.0, 0.0).abs() < 1e-9);
    assert!((bank(-20.0, 0.0) - 14.0).abs() < 1e-4, "left");
    assert!((bank(20.0, 0.0) + 14.0).abs() < 1e-4, "right");
    assert!((bank(-120.0, 0.0) - MOST_BANK).abs() < 1e-4, "the most");
    assert!(bank(-90.0, 89.0) < 1.0, "a dive has no side");
    assert_eq!(turn_bank(Vec3::ZERO, Vec3::from_angles(0.0, 0.0)), 0.0);
  }

  #[test]
  fn r558_a_crash_hurts_by_the_speed_lost() {
    assert_eq!(crash_damage(0.3, 0.0), None);
    assert_eq!(crash_damage(1.5, 1.3), None);
    let points = crash_damage(1.5, 0.0).expect("hurts");
    assert!((points - 12.0).abs() < 1e-5, "{points}");
  }
}
