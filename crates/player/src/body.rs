//! Body: position, motion, and physics (Spec 5.2.7, 5.3, 9.4, 9.5, 9.6).
//!
//! Contract: docs/architecture.md section 3.6. Collisions come from
//! `World::move_aabb`; friction, speed, jump, and bounce factors come
//! from the block definitions of haiku_content.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::body_params::BodyParams;
use crate::travel_outcome::TravelOutcome;
use haiku_content::{BlockKind, BlockStateId, FluidKind, StateFlags};
use haiku_core::{Aabb, BlockPos, Vec3};
use haiku_world::World;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Horizontal velocity is multiplied by this each tick in the air, and
/// by this times the block friction on the ground (L1934).
const AIR_DRAG: f64 = 0.91;

/// Vertical velocity is multiplied by this each tick, after gravity
/// (L1933).
const VERTICAL_DRAG: f64 = 0.98;

/// Friction of ground that has no block to read, such as unloaded
/// chunks, which collide as solid cubes (L1935, R27).
const DEFAULT_FRICTION: f64 = 0.6;

/// Walking acceleration on the ground is the speed times this over the
/// cube of the block friction, so speed 0.1 on default ground adds 0.1
/// per tick. APPROX: the spec gives the walking speed and the friction
/// but not the acceleration law. 0.216 is 0.6 cubed. Our own tunable,
/// R91.
const GROUND_ACCEL: f64 = 0.216;

/// Acceleration in the air per tick, scaled by the input but not by the
/// speed. APPROX: the spec gives no air acceleration; this is the
/// Minecraft value. Our own tunable, R91.
const AIR_ACCEL: f64 = 0.02;

/// Swimming acceleration per tick (L1948).
const WATER_ACCEL: f64 = 0.02;

/// Horizontal drag in water while walking (L1947).
const WATER_DRAG_WALK: f64 = 0.8;

/// Horizontal drag in water while sprinting (L1947).
const WATER_DRAG_SPRINT: f64 = 0.9;

/// Vertical drag in water, applied each tick (L1949).
const FLUID_VERTICAL_DRAG: f64 = 0.8;

/// Gravity in water is divided by this, so a falling body sinks slowly
/// (L1949).
const WATER_SINK_DIVISOR: f64 = 16.0;

/// Acceleration in lava per tick, scaled by the input (L1958).
const LAVA_ACCEL: f64 = 0.02;

/// Drag per axis in lava that is at or below the jump threshold, x, y,
/// and z (L1959).
const LAVA_SHALLOW_DRAG: Vec3 = Vec3::new(0.5, 0.8, 0.5);

/// Drag on every axis in lava deeper than the jump threshold (L1959).
const LAVA_DEEP_DRAG: f64 = 0.5;

/// Gravity in lava is divided by this unless the body sprints (L1960).
const LAVA_SINK_DIVISOR: f64 = 4.0;

/// Lava at or below this depth counts as shallow. APPROX: the spec names
/// the fluid jump threshold (L1959) but gives no value; this is the
/// Minecraft value.
const FLUID_JUMP_THRESHOLD: f64 = 0.4;

/// Velocity added along the flow of water each tick, in blocks (L1922).
const WATER_PUSH: f64 = 0.014;

/// Velocity added along the flow of lava each tick, in blocks (L1923).
const LAVA_PUSH: f64 = 0.0023333;

/// Upward speed while climbing, and in water beside a climbable block
/// (L4052, and L1950 for water).
const CLIMB_SPEED: f64 = 0.2;

/// Upward speed of the pop onto a ledge from water or lava. APPROX: the
/// spec says only "small upward pop" (L1951); this is the Minecraft
/// value.
const POP_SPEED: f64 = 0.3;

/// Horizontal speed of a hop out of lava (L1961).
const LAVA_HOP_SPEED: f64 = 0.3;

/// Upward velocity that a held jump adds in lava each tick, after the
/// drag and the sinking. APPROX: the spec names no swim-up rate for
/// lava (L1958 to L1961), so this is the Minecraft value; the same
/// 0.04 is the upward nudge of a rideable float at L1954. Our own
/// tunable, R469.
const LAVA_SWIM_UP: f64 = 0.04;

/// Ticks of burning that lava sets: entering lava sets it here, and the
/// player's heat rule sets it again on every tick of contact (L1909;
/// clean-room spec section 4).
pub(crate) const LAVA_FIRE_TICKS: i32 = 300;

/// Upward launch speed of a jump, before the block's jump factor
/// (L3917).
const JUMP_STRENGTH: f64 = 0.42;

/// Velocity scale in powder snow: horizontal, vertical, horizontal
/// (L1940).
const POWDER_SNOW_STUCK: Vec3 = Vec3::new(0.9, 1.5, 0.9);

/// Velocity scale in a cobweb: horizontal, vertical, horizontal (L1940).
const COBWEB_STUCK: Vec3 = Vec3::new(0.25, 0.05, 0.25);

/// Velocity scale in a sweet berry bush: horizontal, vertical,
/// horizontal (L1940).
const BERRY_STUCK: Vec3 = Vec3::new(0.8, 0.75, 0.8);

/// Air supply of a breathing body, in ticks (L4029).
const MAX_AIR: i32 = 300;

/// Air lost per tick with the eyes under water (L4030).
const AIR_LOSS: i32 = 1;

/// Air regained per tick out of water (L4032).
const AIR_RECOVERY: i32 = 4;

/// Air value at which drowning damage falls due; air then resets to 0
/// (L4031).
const DROWN_FLOOR: i32 = -20;

/// Drowning damage per hit, in points (L4031).
const DROWNING_DAMAGE: f32 = 2.0;

/// How far below the feet the probe looks for the block underfoot.
/// APPROX (own value, R91): it must lie inside the block, not on its
/// top.
const SUPPORT_PROBE: f64 = 0.001;

/// How far the body box shrinks before the cells it touches are listed.
/// APPROX (own value, the Minecraft inset, R91).
const TOUCH_INSET: f64 = 0.001;

/// Tolerance when listing the cells a box covers, so that a face lying
/// on a cell edge does not reach into the next cell. APPROX (own value,
/// as in haiku_world, R91).
const CELL_EPS: f64 = 1e-7;

/// Squared input length below which an input counts as no input.
/// APPROX (own value, a rounding guard, R91).
const ZERO_INTENT_SQ: f64 = 1e-7;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A body in the world: where it is, how it moves, and what it is in.
///
/// Players and mobs both move with a `Body`. The owner sets the look,
/// the pose size in `params`, and the sprint and sneak state, then calls
/// `update_fluids` and `travel` once per tick.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
  /// Feet position: the centre of the bottom face.
  pub pos: Vec3,
  /// Feet position at the start of the last `travel`.
  pub prev_pos: Vec3,
  /// Velocity in blocks per tick.
  pub velocity: Vec3,
  /// Heading in degrees. Zero faces +Z (architecture 4.4).
  pub yaw: f32,
  /// Pitch in degrees.
  pub pitch: f32,
  /// Heading at the start of the tick, for drawing.
  pub prev_yaw: f32,
  /// Pitch at the start of the tick, for drawing.
  pub prev_pitch: f32,
  /// Whether the body rests on something after its last move.
  pub on_ground: bool,
  /// Whether the last move was cut short on X or Z.
  pub horizontal_collision: bool,
  /// Blocks fallen since the last landing or water entry (Spec 9.5).
  pub fall_distance: f64,
  /// Whether water touches the body (Spec 5.3.2).
  pub in_water: bool,
  /// Whether lava touches the body (Spec 5.3.3).
  pub in_lava: bool,
  /// Whether the eyes are under water (Spec 9.4).
  pub eyes_in_water: bool,
  /// Whether powder snow fills a cell the body touches (Spec 5.3.1).
  pub in_powder_snow: bool,
  /// Whether a fire cell touches the body (clean-room spec section 4).
  pub in_fire: bool,
  /// Ticks left on fire. Water puts the fire out (Spec 5.3.2).
  pub fire_ticks: i32,
  /// Ticks of freezing, kept by the owner.
  pub frozen_ticks: i32,
  /// Air supply in ticks, at most 300 and below 0 while drowning
  /// (Spec 9.4).
  pub air: i32,
  /// Size and attributes of the body.
  pub params: BodyParams,
  /// Whether the body sprints, set by `set_movement`.
  sprinting: bool,
  /// Whether the body sneaks, set by `set_movement`.
  sneaking: bool,
  /// Whether the last `travel` flew, which skips the fluid push.
  flying: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Body {
  /// A body with its feet at `feet`, at rest, with a full air supply.
  ///
  /// # Panics
  ///
  /// When the width or height is not positive and finite, or the eye
  /// height, step height, or gravity is negative or not finite.
  pub fn new(feet: Vec3, params: BodyParams) -> Body {
    assert!(
      params.width.is_finite() && params.width > 0.0,
      "body width {} is not positive",
      params.width
    );
    assert!(
      params.height.is_finite() && params.height > 0.0,
      "body height {} is not positive",
      params.height
    );
    assert!(
      params.eye_height.is_finite() && params.eye_height >= 0.0,
      "body eye height {} is negative",
      params.eye_height
    );
    assert!(
      params.step_height.is_finite() && params.step_height >= 0.0,
      "body step height {} is negative",
      params.step_height
    );
    assert!(
      params.gravity.is_finite() && params.gravity >= 0.0,
      "body gravity {} is negative",
      params.gravity
    );
    Body {
      pos: feet,
      prev_pos: feet,
      velocity: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      prev_yaw: 0.0,
      prev_pitch: 0.0,
      on_ground: false,
      horizontal_collision: false,
      fall_distance: 0.0,
      in_water: false,
      in_lava: false,
      eyes_in_water: false,
      in_powder_snow: false,
      in_fire: false,
      fire_ticks: 0,
      frozen_ticks: 0,
      air: MAX_AIR,
      params,
      sprinting: false,
      sneaking: false,
      flying: false,
    }
  }

  /// The box the body fills at its position and size.
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub fn aabb(&self) -> Aabb {
    Aabb::of_body(self.pos, self.params.width, self.params.height)
  }

  /// Sets the sprint and sneak state that `travel` reads (Spec 9.6.1).
  ///
  /// The owner calls this each tick before `travel`. Flight is passed to
  /// `travel` itself.
  pub(crate) fn set_movement(&mut self, sprinting: bool, sneaking: bool) {
    self.sprinting = sprinting;
    self.sneaking = sneaking;
  }

  /// The feet position `partial` of the way from the last tick to this
  /// one, for drawing. `partial` runs from 0 to 1.
  pub fn lerp_pos(&self, partial: f32) -> Vec3 {
    self.prev_pos.lerp(self.pos, f64::from(partial))
  }

  /// The kind of the block under the feet, read the way the support is
  /// read (R385), or `None` in an unloaded chunk.
  pub fn ground_kind(&self, w: &World) -> Option<BlockKind> {
    ground_state(w, self.pos).map(|s| w.content().blocks.kind_of(s))
  }

  /// Starts a jump and returns whether one started (Spec 9.6.1).
  ///
  /// A jump needs ground underfoot and no water or lava around the body.
  /// The launch is the jump strength times the jump factor of the block
  /// underfoot (Spec 5.3.1).
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub(crate) fn jump(&mut self, w: &World) -> bool {
    if !self.on_ground || self.in_water || self.in_lava {
      return false;
    }
    let (_, _, jump) = ground_factors(w, self.pos);
    self.velocity.y = JUMP_STRENGTH * jump;
    self.on_ground = false;
    true
  }

  /// Advances the air supply by one tick and returns the drowning damage
  /// that falls due (Spec 9.4).
  ///
  /// `breathes_water` is true when the owner grants water breathing: a
  /// water breathing effect or invulnerability. With the eyes under water
  /// and no grant, air drops by one, and at -20 it resets to 0 and 2
  /// points of drowning damage fall due. Otherwise air rises by 4, up to
  /// 300. Recovery also runs for a grant under water (APPROX). The oxygen
  /// bonus is absent: it is 0 for every v1 body, since enchanting is out
  /// (section 1), so its chance is 0.
  pub(crate) fn tick_air(&mut self, breathes_water: bool) -> Option<f32> {
    if !self.eyes_in_water || breathes_water {
      self.air = (self.air + AIR_RECOVERY).min(MAX_AIR);
      return None;
    }
    self.air -= AIR_LOSS;
    if self.air <= DROWN_FLOOR {
      self.air = 0;
      return Some(DROWNING_DAMAGE);
    }
    None
  }

  /// Updates the fluid, powder snow, and fire flags, applies the fluid
  /// push, and clears the fall distance in water or lava (APPROX: spec
  /// 5.2.6 and 9.5 name only water). In water the fire goes out, unless
  /// lava touches the body. Entering lava clears freezing and sets the
  /// body alight (Spec 5.2.5, 5.2.7, 5.3.2, 9.5; clean-room spec section
  /// 5).
  ///
  /// The owner calls this once per tick, before `travel`. The push is
  /// skipped while the last `travel` flew (Spec 5.2.7).
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub fn update_fluids(&mut self, w: &World) {
    let body = self
      .aabb()
      .inflate(-TOUCH_INSET, -TOUCH_INSET, -TOUCH_INSET);
    let mut water = false;
    let mut lava = false;
    let mut powder = false;
    let mut fire = false;
    let mut water_flow = Vec3::ZERO;
    let mut lava_flow = Vec3::ZERO;
    for p in covered(body) {
      let Some(s) = w.block(p) else {
        continue;
      };
      let kind = w.content().blocks.kind_of(s);
      if kind == BlockKind::PowderSnow {
        powder = true;
      }
      if kind == BlockKind::Fire {
        fire = true;
      }
      let Some(f) = w.fluid(p) else {
        continue;
      };
      if f64::from(p.y) + f64::from(f.height()) <= body.min.y {
        continue;
      }
      match f.kind {
        FluidKind::Water => {
          water = true;
          water_flow = water_flow + w.fluid_flow(p);
        }
        FluidKind::Lava => {
          lava = true;
          lava_flow = lava_flow + w.fluid_flow(p);
        }
      }
    }
    if !self.flying {
      self.velocity = self.velocity
        + push(water_flow, WATER_PUSH)
        + push(lava_flow, LAVA_PUSH);
    }
    let entered_lava = lava && !self.in_lava;
    self.in_water = water;
    self.in_lava = lava;
    self.in_powder_snow = powder;
    self.in_fire = fire;
    let eye =
      Vec3::new(self.pos.x, self.pos.y + self.params.eye_height, self.pos.z);
    let eye_cell = BlockPos::containing(eye);
    self.eyes_in_water = w.fluid(eye_cell).is_some_and(|f| {
      f.kind == FluidKind::Water
        && f64::from(eye_cell.y) + f64::from(f.height()) > eye.y
    });
    // APPROX: lava, like water, clears the fall distance. Spec 5.2.6 and
    // 9.5 name only water; the user decided that lava stops fall damage.
    if water || lava {
      self.fall_distance = 0.0;
    }
    // Water puts the fire out, but lava keeps it lit (clean-room spec
    // section 5, V: "Lava wins").
    if water && !lava {
      self.fire_ticks = 0;
    }
    if entered_lava {
      // Entering lava clears freezing and sets the body alight (L1909).
      self.frozen_ticks = 0;
      self.fire_ticks = LAVA_FIRE_TICKS;
    }
  }

  /// Moves the body one tick under `input` and reports what happened.
  ///
  /// `input` holds the intent: `z` forward, `x` to the left (positive is
  /// left), and `y` up, which flight reads and lava reads as a swim-up
  /// (R469). Each part runs from -1 to 1, and an input longer than 1 is
  /// scaled to length 1. `speed` is the walking speed, 0.1 for a player
  /// times the sprint and sneak factors of Spec 9.6.1, or the flying
  /// speed in flight. Fluids ignore `speed` (Spec 5.3.2, 5.3.3).
  ///
  /// The move resolves collisions with `World::move_aabb`, climbs ledges
  /// up to the step height on the ground, and updates velocity, fall
  /// distance, and landing (Spec 5.3.1 to 5.3.3, 9.5, 9.6.1). Flight
  /// uses no gravity. The owner applies landing damage.
  ///
  /// # Panics
  ///
  /// When `speed` is negative or not finite, a component of `input` is
  /// not finite, or the feet position is not finite.
  pub fn travel(
    &mut self,
    w: &World,
    input: Vec3,
    speed: f64,
    flying: bool,
  ) -> TravelOutcome {
    assert!(
      speed.is_finite() && speed >= 0.0,
      "travel speed {speed} is not a finite non-negative number"
    );
    assert!(
      input.x.is_finite() && input.y.is_finite() && input.z.is_finite(),
      "travel input {input:?} is not finite"
    );
    self.prev_pos = self.pos;
    self.flying = flying;
    if flying {
      return self.fly(w, input, speed);
    }
    self.walk(w, input, speed)
  }

  /// One tick on foot, or swimming, or in the air (Spec 5.3.1 to 5.3.3).
  fn walk(&mut self, w: &World, input: Vec3, speed: f64) -> TravelOutcome {
    let fluid = self.in_water || self.in_lava;
    let climbing = climbable_at(w, BlockPos::containing(self.pos));
    let (friction, speed_factor, _) = ground_factors(w, self.pos);
    let drag = if self.on_ground {
      friction * AIR_DRAG
    } else {
      AIR_DRAG
    };
    let gravity = self.params.gravity;
    let mut vel = self.velocity;
    if self.in_water {
      vel = vel + intent(input, self.yaw, WATER_ACCEL, false);
    } else if self.in_lava {
      vel = vel + intent(input, self.yaw, LAVA_ACCEL, false);
    } else {
      let accel = if self.on_ground {
        let cube = friction * friction * friction;
        speed * speed_factor * GROUND_ACCEL / cube
      } else {
        AIR_ACCEL
      };
      vel = vel + intent(input, self.yaw, accel, false);
    }
    if climbing && !fluid {
      vel.y = if self.sneaking {
        0.0
      } else {
        vel.y.min(CLIMB_SPEED)
      };
    }
    let mut motion = vel;
    if let Some(k) = stuck_factor(w, self.aabb()) {
      motion = Vec3::new(vel.x * k.x, vel.y * k.y, vel.z * k.z);
      vel = Vec3::ZERO;
    }
    if self.sneaking && self.on_ground && !fluid {
      let kept = self.edge_limit(w, motion);
      if kept.x != motion.x {
        vel.x = 0.0;
      }
      if kept.z != motion.z {
        vel.z = 0.0;
      }
      motion = kept;
    }
    let step = if fluid { 0.0 } else { self.params.step_height };
    let was_on_ground = self.on_ground;
    let sweep = w.move_aabb(self.aabb(), motion, step);
    self.pos = self.pos + sweep.motion;
    self.on_ground = sweep.on_ground;
    self.horizontal_collision = sweep.hit_x || sweep.hit_z;
    if sweep.hit_x {
      vel.x = 0.0;
    }
    if sweep.hit_y {
      vel.y = 0.0;
    }
    if sweep.hit_z {
      vel.z = 0.0;
    }
    if sweep.motion.y < 0.0 && !self.in_water {
      self.fall_distance += -sweep.motion.y;
    }
    let mut landed = None;
    let mut landed_on = None;
    if self.on_ground && !was_on_ground {
      let below = ground_state(w, self.pos);
      let cancelled =
        self.in_water || below.is_some_and(|s| cancels_fall(w, s));
      if !cancelled && self.fall_distance > 0.0 {
        landed = Some(self.fall_distance);
      }
      self.fall_distance = 0.0;
      let bounce = below.map_or(0.0, |s| bounce_of(w, s));
      if bounce > 0.0 && motion.y < 0.0 {
        vel.y = -motion.y * bounce;
      }
      landed_on = below;
    }
    if self.in_water {
      let f1 = if self.sprinting {
        WATER_DRAG_SPRINT
      } else {
        WATER_DRAG_WALK
      };
      vel.x *= f1;
      vel.z *= f1;
      vel.y = vel.y * FLUID_VERTICAL_DRAG - gravity / WATER_SINK_DIVISOR;
      if self.horizontal_collision {
        if climbing {
          vel.y = CLIMB_SPEED;
        } else if self.step_out_free(w) {
          vel.y = POP_SPEED;
        }
      }
    } else if self.in_lava {
      let shallow = lava_depth(w, self.pos) <= FLUID_JUMP_THRESHOLD;
      let scale = if shallow {
        LAVA_SHALLOW_DRAG
      } else {
        Vec3::new(LAVA_DEEP_DRAG, LAVA_DEEP_DRAG, LAVA_DEEP_DRAG)
      };
      vel = Vec3::new(vel.x * scale.x, vel.y * scale.y, vel.z * scale.z);
      if !self.sprinting {
        vel.y -= gravity / LAVA_SINK_DIVISOR;
      }
      // A held jump lifts the body out of lava (APPROX, R469).
      vel.y += LAVA_SWIM_UP * input.y.max(0.0);
      if self.horizontal_collision && self.step_out_free(w) {
        vel.y = POP_SPEED;
        let heading = Vec3::new(motion.x, 0.0, motion.z);
        if heading.length_sq() > 0.0 {
          let hop = heading.normalized() * LAVA_HOP_SPEED;
          vel.x = hop.x;
          vel.z = hop.z;
        }
      }
    } else {
      vel.x *= drag;
      vel.z *= drag;
      vel.y = (vel.y - gravity) * VERTICAL_DRAG;
    }
    self.velocity = vel;
    TravelOutcome {
      landed,
      landed_on,
      moved: sweep.motion,
    }
  }

  /// One tick of flight: the input adds velocity on all three axes, the
  /// move collides, and the drag is applied (Spec 9.6.1).
  fn fly(&mut self, w: &World, input: Vec3, speed: f64) -> TravelOutcome {
    let mut vel = self.velocity + intent(input, self.yaw, speed, true);
    let sweep = w.move_aabb(self.aabb(), vel, 0.0);
    self.pos = self.pos + sweep.motion;
    self.on_ground = sweep.on_ground;
    self.horizontal_collision = sweep.hit_x || sweep.hit_z;
    if sweep.hit_x {
      vel.x = 0.0;
    }
    if sweep.hit_y {
      vel.y = 0.0;
    }
    if sweep.hit_z {
      vel.z = 0.0;
    }
    self.velocity = vel * AIR_DRAG;
    self.fall_distance = 0.0;
    TravelOutcome {
      landed: None,
      landed_on: None,
      moved: sweep.motion,
    }
  }

  /// Whether the body, raised by one step, has room to climb onto the
  /// ledge it bumps (Spec 5.3.2). APPROX: the test uses the box raised
  /// in place, not the box at the bump.
  fn step_out_free(&self, w: &World) -> bool {
    let raised =
      self
        .aabb()
        .offset(Vec3::new(0.0, self.params.step_height, 0.0));
    w.collisions(raised).is_empty()
  }

  /// The motion a sneaking body keeps so that it does not walk off a
  /// ledge taller than its step height (Spec 9.6.1).
  ///
  /// APPROX: each horizontal axis is cut when that move alone has no
  /// support below it. When the two together still have none, both are
  /// cut.
  fn edge_limit(&self, w: &World, motion: Vec3) -> Vec3 {
    let step = self.params.step_height;
    let feet = self.aabb();
    let supported_at = |dx: f64, dz: f64| {
      supported(w, feet.offset(Vec3::new(dx, 0.0, dz)), step)
    };
    if supported_at(motion.x, motion.z) {
      return motion;
    }
    let x = if supported_at(motion.x, 0.0) {
      motion.x
    } else {
      0.0
    };
    let z = if supported_at(0.0, motion.z) {
      motion.z
    } else {
      0.0
    };
    if supported_at(x, z) {
      Vec3::new(x, motion.y, z)
    } else {
      Vec3::new(0.0, motion.y, 0.0)
    }
  }
}

/// The velocity an input adds, scaled to `scale`, turned by `yaw` as
/// Minecraft turns it: yaw 0 faces +Z and positive X is to the left.
///
/// The vertical part counts only when `vertical` is set (flight).
fn intent(input: Vec3, yaw: f32, scale: f64, vertical: bool) -> Vec3 {
  let up = if vertical { input.y } else { 0.0 };
  let len_sq = input.x * input.x + up * up + input.z * input.z;
  if len_sq < ZERO_INTENT_SQ {
    return Vec3::ZERO;
  }
  let k = if len_sq > 1.0 {
    len_sq.sqrt().recip()
  } else {
    1.0
  };
  let (x, y, z) = (input.x * k, up * k, input.z * k);
  let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
  Vec3::new(
    (x * cos - z * sin) * scale,
    y * scale,
    (z * cos + x * sin) * scale,
  )
}

/// The push a flow adds: a unit flow scaled to `scale`, or nothing when
/// the flow is zero.
fn push(flow: Vec3, scale: f64) -> Vec3 {
  if flow.length_sq() > 0.0 {
    flow.normalized() * scale
  } else {
    Vec3::ZERO
  }
}

/// The cells a box covers, from its low corner to its high corner.
fn covered(b: Aabb) -> Vec<BlockPos> {
  let eps = Vec3::new(CELL_EPS, CELL_EPS, CELL_EPS);
  let lo = BlockPos::containing(b.min + eps);
  let hi = BlockPos::containing(b.max - eps);
  let mut out = Vec::new();
  for x in lo.x..=hi.x {
    for y in lo.y..=hi.y {
      for z in lo.z..=hi.z {
        out.push(BlockPos::new(x, y, z));
      }
    }
  }
  out
}

/// Whether a collision box lies under `b`, within `step` below its feet.
fn supported(w: &World, b: Aabb, step: f64) -> bool {
  let area = Aabb::new(
    Vec3::new(b.min.x, b.min.y - step, b.min.z),
    Vec3::new(b.max.x, b.min.y, b.max.z),
  );
  !w.collisions(area).is_empty()
}

/// The velocity scale of the first slowing block the box fills, the
/// strongest one when several are met, or `None` (Spec 5.3.1).
fn stuck_factor(w: &World, b: Aabb) -> Option<Vec3> {
  let mut found: Option<Vec3> = None;
  for p in covered(b) {
    let factor = match kind_at(w, p) {
      Some(BlockKind::PowderSnow) => POWDER_SNOW_STUCK,
      Some(BlockKind::Cobweb) => COBWEB_STUCK,
      Some(BlockKind::SweetBerryBush) => BERRY_STUCK,
      _ => continue,
    };
    found = match found {
      Some(old) if old.x <= factor.x => Some(old),
      _ => Some(factor),
    };
  }
  found
}

/// Whether the cell at `p` is climbable. An unloaded cell is not.
fn climbable_at(w: &World, p: BlockPos) -> bool {
  w.block(p).is_some_and(|s| {
    w.content()
      .blocks
      .info(s)
      .flags
      .contains(StateFlags::CLIMBABLE)
  })
}

/// The kind of the block at `p`, or `None` in an unloaded chunk.
fn kind_at(w: &World, p: BlockPos) -> Option<BlockKind> {
  w.block(p).map(|s| w.content().blocks.kind_of(s))
}

/// The state under the feet, read a hair below them so that a body
/// standing on a block reads that block. `None` in an unloaded chunk.
fn ground_state(w: &World, feet: Vec3) -> Option<BlockStateId> {
  let probe = Vec3::new(feet.x, feet.y - SUPPORT_PROBE, feet.z);
  w.block(BlockPos::containing(probe))
}

/// The friction, speed factor, and jump factor of the block underfoot.
/// Unloaded ground has the default values (R27).
fn ground_factors(w: &World, feet: Vec3) -> (f64, f64, f64) {
  let Some(s) = ground_state(w, feet) else {
    return (DEFAULT_FRICTION, 1.0, 1.0);
  };
  let blocks = &w.content().blocks;
  let def = blocks.def(blocks.block_of(s));
  (
    f64::from(def.friction),
    f64::from(def.speed_factor),
    f64::from(def.jump_factor),
  )
}

/// The bounce of the block `s`, 0 for a block that does not bounce.
fn bounce_of(w: &World, s: BlockStateId) -> f64 {
  let blocks = &w.content().blocks;
  f64::from(blocks.def(blocks.block_of(s)).bounce)
}

/// Whether landing on `s` cancels the fall: a climbable block, a
/// cobweb, or a sweet berry bush (Spec 5.3.1).
fn cancels_fall(w: &World, s: BlockStateId) -> bool {
  let blocks = &w.content().blocks;
  let climbable = blocks.info(s).flags.contains(StateFlags::CLIMBABLE);
  let snare = matches!(
    blocks.kind_of(s),
    BlockKind::Cobweb | BlockKind::SweetBerryBush
  );
  climbable || snare
}

/// The depth of lava in the cell at `feet`, 0 when there is none.
fn lava_depth(w: &World, feet: Vec3) -> f64 {
  w.fluid(BlockPos::containing(feet))
    .filter(|f| f.kind == FluidKind::Lava)
    .map_or(0.0, |f| f64::from(f.height()))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, RockKind};
  use haiku_core::{ChunkPos, DimensionHeights, Rng};
  use haiku_world::{Chunk, SetBlockFlags};

  /// Tolerance for comparisons of simulated values. Our own value,
  /// R91.
  const EPS: f64 = 1e-9;

  /// A world with one loaded chunk. Its floor is `floor` at height 0
  /// (top at 1) for every x below `edge`, and air beyond.
  fn floor_world(floor: BlockKind, edge: u8) -> World {
    let c = Content::get();
    let mut w = World::new(1, Rng::new(1), c);
    let state = c.blocks.default_state(floor);
    let mut chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    for lx in 0..edge {
      for lz in 0..16_u8 {
        chunk.set_raw(lx, 0, lz, state, c);
      }
    }
    w.insert_chunk(chunk);
    w
  }

  /// Stone floor across the whole chunk.
  fn stone_world() -> World {
    floor_world(BlockKind::Rock(RockKind::Stone), 16)
  }

  /// Sets `kind` in the cell at (x, y, z).
  fn put(w: &mut World, x: i32, y: i32, z: i32, kind: BlockKind) {
    let s = w.content().blocks.default_state(kind);
    w.set_block(BlockPos::new(x, y, z), s, SetBlockFlags::RAW)
      .expect("the test chunk is loaded");
  }

  /// Fills the 5 by 5 pool over the stone floor, two cells deep.
  fn fill_pool(w: &mut World, kind: BlockKind) {
    for x in 6..=10 {
      for z in 6..=10 {
        put(w, x, 1, z, kind);
        put(w, x, 2, z, kind);
      }
    }
  }

  /// Whether two vectors agree within `EPS`.
  fn near(a: Vec3, b: Vec3) -> bool {
    (a.x - b.x).abs() < EPS
      && (a.y - b.y).abs() < EPS
      && (a.z - b.z).abs() < EPS
  }

  /// A player standing on the floor at (x, 1, z).
  fn player_at(x: f64, z: f64) -> Body {
    Body::new(Vec3::new(x, 1.0, z), BodyParams::player())
  }

  #[test]
  fn new_body_starts_at_rest_with_full_air() {
    let b = player_at(8.5, 8.5);
    assert_eq!(b.air, 300);
    assert!(!b.on_ground);
    assert_eq!(b.velocity, Vec3::ZERO);
    assert_eq!(b.pos, b.prev_pos);
  }

  #[test]
  #[should_panic(expected = "is not positive")]
  fn new_rejects_zero_width() {
    let mut params = BodyParams::player();
    params.width = 0.0;
    Body::new(Vec3::ZERO, params);
  }

  #[test]
  fn r385_ground_kind_reads_the_block_under_the_feet() {
    let w = stone_world();
    let standing =
      Body::new(Vec3::new(8.5, 1.0, 8.5), BodyParams::player());
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(standing.ground_kind(&w), Some(stone));
    let falling =
      Body::new(Vec3::new(8.5, 5.0, 8.5), BodyParams::player());
    assert_eq!(falling.ground_kind(&w), Some(BlockKind::Air));
  }

  #[test]
  fn r385_ground_kind_is_none_in_an_unloaded_chunk() {
    let w = stone_world();
    let far = Body::new(Vec3::new(400.5, 1.0, 400.5), BodyParams::player());
    assert_eq!(far.ground_kind(&w), None);
  }

  #[test]
  fn falling_onto_the_floor_reports_the_fall() {
    let w = stone_world();
    let mut b = Body::new(Vec3::new(8.5, 5.0, 8.5), BodyParams::player());
    let mut landed = None;
    let mut landed_on = None;
    for _ in 0..200 {
      let out = b.travel(&w, Vec3::ZERO, 0.1, false);
      if out.landed.is_some() {
        landed = out.landed;
      }
      if out.landed_on.is_some() {
        landed_on = out.landed_on;
      }
      if b.on_ground {
        break;
      }
    }
    let stone = w
      .content()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    assert!(b.on_ground);
    assert!((b.pos.y - 1.0).abs() < EPS);
    assert!((landed.expect("a landing") - 4.0).abs() < EPS);
    assert_eq!(landed_on, Some(stone));
    assert_eq!(b.fall_distance, 0.0);
  }

  #[test]
  fn walking_reaches_the_walking_speed() {
    let w = stone_world();
    let mut b = player_at(8.5, 2.0);
    let mut last = Vec3::ZERO;
    for _ in 0..20 {
      last = b.travel(&w, Vec3::new(0.0, 0.0, 1.0), 0.1, false).moved;
    }
    // Steady displacement is 0.1 plus the drag-limited speed, about 0.22
    // blocks per tick, which is the 4.3 blocks per second of Spec 9.6.1.
    assert!((last.z - 0.2203).abs() < 0.002, "moved {}", last.z);
  }

  #[test]
  fn ice_keeps_momentum_longer_than_stone() {
    let stop = |floor: BlockKind| {
      let w = floor_world(floor, 16);
      let mut b = player_at(8.5, 2.0);
      for _ in 0..20 {
        b.travel(&w, Vec3::new(0.0, 0.0, 1.0), 0.1, false);
      }
      let from = b.pos.z;
      for _ in 0..200 {
        b.travel(&w, Vec3::ZERO, 0.1, false);
      }
      b.pos.z - from
    };
    let on_stone = stop(BlockKind::Rock(RockKind::Stone));
    let on_ice = stop(BlockKind::Ice);
    assert!(on_ice > 2.5 * on_stone, "ice {on_ice}, stone {on_stone}");
  }

  #[test]
  fn jump_peaks_near_one_and_a_quarter_blocks() {
    let w = stone_world();
    let mut b = player_at(8.5, 8.5);
    for _ in 0..5 {
      b.travel(&w, Vec3::ZERO, 0.1, false);
    }
    assert!(b.on_ground);
    assert!(b.jump(&w));
    let mut peak = b.pos.y;
    for _ in 0..40 {
      b.travel(&w, Vec3::ZERO, 0.1, false);
      peak = peak.max(b.pos.y);
    }
    let height = peak - 1.0;
    assert!(height > 1.24 && height < 1.26, "jump height {height}");
  }

  #[test]
  fn water_scales_horizontal_speed_by_the_drag() {
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Water);
    let mut b = player_at(8.5, 8.5);
    b.update_fluids(&w);
    assert!(b.in_water);
    assert!(b.eyes_in_water);
    b.velocity = Vec3::new(0.5, 0.0, 0.0);
    b.travel(&w, Vec3::ZERO, 0.1, false);
    assert!((b.velocity.x - 0.4).abs() < EPS, "vx {}", b.velocity.x);
  }

  #[test]
  fn lava_halves_velocity_when_deep() {
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Lava);
    let mut b = player_at(8.5, 8.5);
    b.update_fluids(&w);
    assert!(b.in_lava);
    b.velocity = Vec3::new(0.5, 0.0, 0.0);
    b.travel(&w, Vec3::ZERO, 0.1, false);
    assert!((b.velocity.x - 0.25).abs() < EPS, "vx {}", b.velocity.x);
    assert!((b.velocity.y + 0.02).abs() < EPS, "vy {}", b.velocity.y);
  }

  #[test]
  fn falling_into_water_cancels_the_fall() {
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Water);
    let mut b = Body::new(Vec3::new(8.5, 6.0, 8.5), BodyParams::player());
    let mut touched_down = false;
    for _ in 0..2000 {
      b.update_fluids(&w);
      let out = b.travel(&w, Vec3::ZERO, 0.1, false);
      assert!(out.landed.is_none(), "a water landing hurt");
      if out.landed_on.is_some() {
        touched_down = true;
      }
      if b.on_ground {
        break;
      }
    }
    assert!(touched_down, "the body never reached the floor");
  }

  #[test]
  fn water_clears_fire_and_flags_the_eyes() {
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Water);
    let mut b = player_at(8.5, 8.5);
    b.fire_ticks = 80;
    b.fall_distance = 3.0;
    b.update_fluids(&w);
    assert_eq!(b.fire_ticks, 0);
    assert_eq!(b.fall_distance, 0.0);
    assert!(b.in_water && b.eyes_in_water);
    assert!(!b.in_powder_snow && !b.in_lava);
  }

  #[test]
  fn sneaking_stops_at_a_ledge() {
    let w = floor_world(BlockKind::Rock(RockKind::Stone), 8);
    let mut b = player_at(6.5, 8.5);
    b.yaw = -90.0;
    b.set_movement(false, true);
    for _ in 0..200 {
      b.travel(&w, Vec3::new(0.0, 0.0, 1.0), 0.03, false);
    }
    assert!(b.on_ground, "the sneaking body fell off");
    assert!(b.pos.x <= 8.3 + EPS, "walked to {}", b.pos.x);
    assert!(b.pos.x > 7.5, "stopped too early at {}", b.pos.x);
  }

  #[test]
  fn issue_collision_walks_from_farmland_onto_a_full_block() {
    // Farmland (15 high, Spec 4.3 L1560) at x 5 on the floor, a full
    // block at x 6 with two blocks of air above it, and a ceiling at
    // height 4. The body walks up the 0.6 step (Spec 9.6.1 L4054).
    let mut w = stone_world();
    put(&mut w, 5, 1, 8, BlockKind::Farmland);
    put(&mut w, 6, 1, 8, BlockKind::Rock(RockKind::Stone));
    put(&mut w, 6, 4, 8, BlockKind::Rock(RockKind::Stone));
    let feet = Vec3::new(5.5, 1.0 + 15.0 / 16.0, 8.5);
    let mut b = Body::new(feet, BodyParams::player());
    b.yaw = -90.0;
    for _ in 0..200 {
      if b.pos.x > 6.5 {
        break;
      }
      b.travel(&w, Vec3::new(0.0, 0.0, 1.0), 0.1, false);
    }
    assert!(b.pos.x > 6.5, "stopped at {}", b.pos.x);
    assert!((b.pos.y - 2.0).abs() < EPS, "feet at {}", b.pos.y);
  }

  #[test]
  fn drowning_repeats_every_twenty_ticks_after_300() {
    let mut b = player_at(8.5, 8.5);
    b.eyes_in_water = true;
    for _ in 0..319 {
      assert_eq!(b.tick_air(false), None);
    }
    assert_eq!(b.tick_air(false), Some(2.0));
    assert_eq!(b.air, 0);
    for _ in 0..19 {
      assert_eq!(b.tick_air(false), None);
    }
    assert_eq!(b.tick_air(false), Some(2.0));
  }

  #[test]
  fn air_recovers_in_75_ticks_out_of_water() {
    let mut b = player_at(8.5, 8.5);
    b.air = 0;
    for _ in 0..75 {
      assert_eq!(b.tick_air(false), None);
    }
    assert_eq!(b.air, 300);
  }

  #[test]
  fn water_breathing_prevents_drowning() {
    let mut b = player_at(8.5, 8.5);
    b.eyes_in_water = true;
    for _ in 0..400 {
      assert_eq!(b.tick_air(true), None);
    }
    assert_eq!(b.air, 300);
  }

  #[test]
  fn slowing_blocks_read_the_cell_at_the_feet() {
    let mut w = stone_world();
    let b = player_at(8.5, 8.5);
    assert_eq!(stuck_factor(&w, b.aabb()), None);
    put(&mut w, 8, 1, 8, BlockKind::Cobweb);
    assert_eq!(stuck_factor(&w, b.aabb()), Some(COBWEB_STUCK));
    put(&mut w, 8, 1, 8, BlockKind::PowderSnow);
    let mut b = player_at(8.5, 8.5);
    b.update_fluids(&w);
    assert!(b.in_powder_snow);
    assert_eq!(stuck_factor(&w, b.aabb()), Some(POWDER_SNOW_STUCK));
  }

  #[test]
  fn intent_turns_with_the_yaw() {
    let forward_at_west = intent(Vec3::new(0.0, 0.0, 1.0), 90.0, 1.0, false);
    assert!(near(forward_at_west, Vec3::new(-1.0, 0.0, 0.0)));
    let left_at_south = intent(Vec3::new(1.0, 0.0, 0.0), 0.0, 1.0, false);
    assert!(near(left_at_south, Vec3::new(1.0, 0.0, 0.0)));
    let long = intent(Vec3::new(0.0, 0.0, 3.0), 0.0, 2.0, false);
    assert!(near(long, Vec3::new(0.0, 0.0, 2.0)));
    let idle = intent(Vec3::ZERO, 0.0, 1.0, true);
    assert_eq!(idle, Vec3::ZERO);
  }

  #[test]
  fn lerp_blends_the_last_tick() {
    let mut b = player_at(0.0, 0.0);
    b.prev_pos = Vec3::new(0.0, 1.0, 0.0);
    b.pos = Vec3::new(2.0, 1.0, 0.0);
    assert!(near(b.lerp_pos(0.5), Vec3::new(1.0, 1.0, 0.0)));
  }

  #[test]
  fn issue_lava_entering_lava_sets_the_body_alight() {
    // [L1909]: entering lava ignites for 300 ticks and clears freezing.
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Lava);
    let mut b = player_at(8.5, 8.5);
    b.frozen_ticks = 7;
    b.update_fluids(&w);
    assert!(b.in_lava);
    assert_eq!(b.fire_ticks, LAVA_FIRE_TICKS);
    assert_eq!(b.frozen_ticks, 0);
  }

  #[test]
  fn issue_lava_held_jump_lifts_the_body_out_of_lava() {
    // [L1958] to [L1961]: the swim-up rate is APPROX (R469). The body
    // starts on the floor of the pool and rises until it clears the
    // surface, which lies at y 3.
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Lava);
    let mut b = player_at(8.5, 8.5);
    let up = Vec3::new(0.0, 1.0, 0.0);
    for _ in 0..200 {
      b.update_fluids(&w);
      if !b.in_lava {
        break;
      }
      b.travel(&w, up, 0.1, false);
    }
    assert!(!b.in_lava, "the held jump never left the lava");
    assert!(b.pos.y >= 3.0 - EPS, "left the lava at y {}", b.pos.y);
  }

  #[test]
  fn issue_lava_without_a_jump_the_body_stays_on_the_floor() {
    // [L1960]: the body sinks at gravity divided by 4 and no lift acts
    // without a held jump (R469).
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Lava);
    let mut b = player_at(8.5, 8.5);
    for _ in 0..200 {
      b.update_fluids(&w);
      b.travel(&w, Vec3::ZERO, 0.1, false);
    }
    assert!(b.in_lava);
    assert!((b.pos.y - 1.0).abs() < 1e-6, "the body is at y {}", b.pos.y);
  }

  #[test]
  fn heat_fire_cell_touching_the_body_sets_in_fire() {
    // Clean-room spec section 2 (Contact): a fire cell the body overlaps.
    let mut w = stone_world();
    put(&mut w, 8, 1, 8, BlockKind::Fire);
    let mut b = player_at(8.5, 8.5);
    b.update_fluids(&w);
    assert!(b.in_fire, "the body touches the fire");
    assert!(!b.in_lava && !b.in_water, "no fluid is involved");
  }

  #[test]
  fn heat_water_does_not_clear_fire_while_lava_touches_the_body() {
    // Clean-room spec section 5 ("Lava wins"): water beside lava in the
    // same body leaves the fire alone. The lava pool is at x 6 to 10, so
    // a body at x 6.0 reaches the cell at x 5 (water) and x 6 (lava).
    let mut w = stone_world();
    fill_pool(&mut w, BlockKind::Lava);
    let mut b = Body::new(Vec3::new(6.0, 1.0, 8.5), BodyParams::player());
    b.update_fluids(&w);
    assert!(b.in_lava && !b.in_water, "lava alone touches the body");
    put(&mut w, 5, 1, 8, BlockKind::Water);
    b.update_fluids(&w);
    assert!(b.in_water && b.in_lava, "water joins the lava");
    assert_eq!(b.fire_ticks, LAVA_FIRE_TICKS, "the lava keeps the fire");
  }
}
