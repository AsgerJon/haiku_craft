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
use haiku_core::{Aabb, BlockPos, ChunkPos, Vec3};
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

/// How far past the wall that stopped it a body in a fluid looks for a
/// ledge to climb onto, in blocks. APPROX, our own (R594).
const LEDGE_REACH: f64 = 0.1;

/// Horizontal speed of a hop out of lava (L1961).
const LAVA_HOP_SPEED: f64 = 0.3;

/// Upward velocity that a held jump adds in lava each tick, after the
/// drag and the sinking. APPROX: the spec names no swim-up rate for
/// lava (L1958 to L1961), so this is the Minecraft value; the same
/// 0.04 is the upward nudge of a rideable float at L1954. Our own
/// tunable, R469.
const LAVA_SWIM_UP: f64 = 0.04;

/// Upward velocity that a held jump adds in water each tick, after the
/// drag and the sinking, while the water stands deeper on the body than
/// the fluid jump threshold. APPROX: the spec names no swim-up rate
/// for a swimmer (L1945 to L1954); 0.04 is the upward nudge of a
/// rideable float at L1954 and the lava swim-up of R469. Our own
/// tunable, R525.
const WATER_SWIM_UP: f64 = 0.04;

/// Cells of a water column that `water_depth` follows upward from the
/// feet. Two cells measure every depth up to one block exactly. Our own
/// value, R525.
const DEPTH_SCAN_CELLS: usize = 2;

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

/// Half the side of the box at the eyes that `is_head_in_wall` looks at, in
/// blocks: next to nothing, so that a ceiling right over the head does not
/// count (own tunable, R661).
const EYE_HALF: f64 = 0.01;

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

  /// Whether the body sneaks, as `set_movement` last set it (R533: a
  /// sneaking player places a held block against a pedestal).
  pub(crate) fn is_sneaking(&self) -> bool {
    self.sneaking
  }

  /// The feet position `partial` of the way from the last tick to this
  /// one, for drawing. `partial` runs from 0 to 1.
  pub fn lerp_pos(&self, partial: f32) -> Vec3 {
    self.prev_pos.lerp(self.pos, f64::from(partial))
  }

  /// Takes the body into another space of the End, whose places differ by
  /// a drift (R602): `now` is added to its place, `prev` to that of the
  /// last tick, and `now - prev` to its velocity, so that it stands, or
  /// moves, in the new space as it did in the old one, and every frame
  /// between the two ticks shows it where it was. The fall distance stays.
  pub fn cross(&mut self, now: Vec3, prev: Vec3) {
    self.pos = self.pos + now;
    self.prev_pos = self.prev_pos + prev;
    self.velocity = self.velocity + (now - prev);
  }

  /// The kind of the block under the feet, read the way the support is
  /// read (R385), or `None` in an unloaded chunk.
  pub fn ground_kind(&self, w: &World) -> Option<BlockKind> {
    ground_state(w, self.pos).map(|s| w.content().blocks.kind_of(s))
  }

  /// Starts a jump and returns whether one started (Spec 9.6.1).
  ///
  /// A jump needs ground underfoot, no lava around the body, and no
  /// water deeper on the body than the fluid jump threshold: in deeper
  /// water a held jump is the swim-up of `travel` instead (APPROX,
  /// R525). The launch is the jump strength times the jump factor of
  /// the block underfoot (Spec 5.3.1).
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub fn jump(&mut self, w: &World) -> bool {
    if !self.on_ground || self.in_lava || self.deep_in_water(w) {
      return false;
    }
    let (_, _, jump) = ground_factors(w, self.pos);
    self.velocity.y = JUMP_STRENGTH * jump;
    self.on_ground = false;
    true
  }

  /// Whether the head is inside of a solid block: a full cube that lets no
  /// light through lies at the eyes (Spec 9.4; the playtest of 28 December
  /// 2026, 8; R661). Glass and leaves are none.
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub fn is_head_in_wall(&self, w: &World) -> bool {
    let eyes = self.pos + Vec3::new(0.0, self.params.eye_height, 0.0);
    let half = Vec3::new(EYE_HALF, EYE_HALF, EYE_HALF);
    w.is_in_wall(Aabb::new(eyes - half, eyes + half))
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
  /// left), and `y` up, which flight reads, which lava and deep water
  /// read as a swim-up (R469, R525), and which climbs at a ladder, vine
  /// or other climbable block (R572). Each part runs from -1 to 1,
  /// and an input longer than 1 is scaled to length 1. `speed` is the
  /// walking speed, 0.1 for a player times the sprint and sneak factors
  /// of Spec 9.6.1, or the flying speed in flight. Fluids ignore `speed`
  /// (Spec 5.3.2, 5.3.3).
  ///
  /// The move resolves collisions with `World::move_aabb`, climbs ledges
  /// up to the step height on the ground, and updates velocity, fall
  /// distance, and landing (Spec 5.3.1 to 5.3.3, 9.5, 9.6.1). Gravity
  /// is the share of it that the dimension of `w` leaves (R626), in the
  /// air as in water and lava. Flight uses none. The owner applies landing
  /// damage.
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

  /// How the next `travel` on foot answers a level input: the share of the
  /// velocity that is left after it, and the velocity that an input of
  /// length 1 adds, with `speed` as `travel` takes it. A walker that knows
  /// both comes to rest where it wants to (R574).
  ///
  /// # Panics
  ///
  /// When the feet position is not finite.
  pub fn walk_response(&self, w: &World, speed: f64) -> (f64, f64) {
    if self.in_water {
      return (WATER_DRAG_WALK, WATER_ACCEL);
    }
    if self.in_lava {
      return (LAVA_DEEP_DRAG, LAVA_ACCEL);
    }
    if !self.on_ground {
      return (AIR_DRAG, AIR_ACCEL);
    }
    let (friction, factor, _) = ground_factors(w, self.pos);
    let cube = friction * friction * friction;
    (friction * AIR_DRAG, speed * factor * GROUND_ACCEL / cube)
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
    let gravity = w.dimension.pull(self.params.gravity);
    let mut vel = self.velocity;
    let swimming = self.swims() && input.z > 0.0;
    if self.in_water {
      vel = vel + self.water_intent(input, swimming);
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
    // A short step on the axes that a block stopped.
    let past = |hit: bool, way: f64| {
      if hit { way.signum() * LEDGE_REACH } else { 0.0 }
    };
    let blocked = Vec3::new(
      past(sweep.hit_x, motion.x),
      0.0,
      past(sweep.hit_z, motion.z),
    );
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
    // These blocks have no top to land on, so the body is inside them
    // and the block below it is the floor. The fall ends here (L1939,
    // L1802; R572).
    if self.fall_distance > 0.0 && breaks_fall(w, self.aabb(), self.pos) {
      self.fall_distance = 0.0;
    }
    let (landed, landed_on) = if self.on_ground && !was_on_ground {
      self.land(w, motion, &mut vel)
    } else {
      (None, None)
    };
    if self.in_water {
      let f1 = if self.sprinting {
        WATER_DRAG_SPRINT
      } else {
        WATER_DRAG_WALK
      };
      vel.x *= f1;
      vel.z *= f1;
      if swimming {
        // A swimmer keeps the depth the look gives: the one drag on
        // every axis and no sinking (APPROX, R525).
        vel.y *= f1;
      } else {
        vel.y = vel.y * FLUID_VERTICAL_DRAG - gravity / WATER_SINK_DIVISOR;
      }
      // A held jump lifts the body to the surface (APPROX, R525).
      if self.deep_in_water(w) {
        vel.y += WATER_SWIM_UP * input.y.max(0.0);
      }
      if self.horizontal_collision {
        // Only at the surface (L1951): water that falls down a shaft
        // would lift the body up its walls (R594).
        if climbing {
          vel.y = CLIMB_SPEED;
        } else if self.at_surface(w) && self.ledge_ahead(w, blocked) {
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
      if self.horizontal_collision && self.ledge_ahead(w, blocked) {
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
      // An upward input climbs, and sneaking holds the place (L4052;
      // R572). Only the player gives one, so no creature climbs.
      if climbing && input.y > 0.0 && !self.sneaking {
        vel.y = CLIMB_SPEED;
      }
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

  /// One tick of a glide at `velocity`: the move collides, and the parts of
  /// the velocity that met a block are lost. The fall counts as in the air
  /// (the elytra spec, "Flight physics"; R558).
  pub(crate) fn glide(
    &mut self,
    w: &World,
    velocity: Vec3,
  ) -> TravelOutcome {
    self.prev_pos = self.pos;
    self.flying = false;
    let (mut vel, mut motion) = (velocity, velocity);
    if let Some(k) = stuck_factor(w, self.aabb()) {
      motion = Vec3::new(vel.x * k.x, vel.y * k.y, vel.z * k.z);
      vel = Vec3::ZERO;
    }
    let sweep = w.move_aabb(self.aabb(), motion, 0.0);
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
    self.fall_distance += (-sweep.motion.y).max(0.0);
    let (landed, landed_on) = if self.on_ground {
      self.land(w, motion, &mut vel)
    } else {
      (None, None)
    };
    self.velocity = vel;
    TravelOutcome {
      landed,
      landed_on,
      moved: sweep.motion,
    }
  }

  /// Whether every chunk that the body is in, or comes to in the next two
  /// ticks at its speed, is loaded (R558).
  pub(crate) fn has_land_ahead(&self, w: &World) -> bool {
    let to = self.pos + self.velocity * 2.0;
    let half = 0.5 * self.params.width;
    let chunks = |a: f64, b: f64| {
      let low = (a.min(b) - half).floor() as i32;
      let high = (a.max(b) + half).floor() as i32;
      (low >> 4)..=(high >> 4)
    };
    chunks(self.pos.x, to.x).all(|x| {
      chunks(self.pos.z, to.z)
        .all(|z| w.chunk(ChunkPos::new(x, z)).is_some())
    })
  }

  /// A tick in which the body stays where it is and keeps its velocity
  /// (R558).
  pub(crate) fn hang(&mut self) -> TravelOutcome {
    self.prev_pos = self.pos;
    self.horizontal_collision = false;
    TravelOutcome {
      landed: None,
      landed_on: None,
      moved: Vec3::ZERO,
    }
  }

  /// Ends a fall on the ground: returns the fall distance that counts, if
  /// any, and the block below. A block that bounces throws the body back
  /// with a share of `motion`, into `vel` (Spec 9.5).
  fn land(
    &mut self,
    w: &World,
    motion: Vec3,
    vel: &mut Vec3,
  ) -> (Option<f64>, Option<BlockStateId>) {
    let below = ground_state(w, self.pos);
    let cancelled =
      self.in_water || below.is_some_and(|s| cancels_fall(w, s));
    let counts = !cancelled && self.fall_distance > 0.0;
    let landed = counts.then_some(self.fall_distance);
    self.fall_distance = 0.0;
    let bounce = below.map_or(0.0, |s| bounce_of(w, s));
    if bounce > 0.0 && motion.y < 0.0 {
      vel.y = -motion.y * bounce;
    }
    (landed, below)
  }

  /// Whether the feet are at a ladder, vine or other climbable block.
  pub(crate) fn on_climbable(&self, w: &World) -> bool {
    climbable_at(w, BlockPos::containing(self.pos))
  }

  /// Whether the body swims: it sprints in water with the eyes under
  /// the surface, which is the swim pose of the player (L1952, L4053).
  fn swims(&self) -> bool {
    self.sprinting && self.in_water && self.eyes_in_water
  }

  /// Whether water stands deeper on the body than the fluid jump
  /// threshold, measured from the feet to the surface (L1954).
  fn deep_in_water(&self, w: &World) -> bool {
    self.in_water && water_depth(w, self.pos) > FLUID_JUMP_THRESHOLD
  }

  /// The velocity the input adds in water (L1948).
  ///
  /// A `swimming` body moves forward along its look, so a look upward
  /// swims upward and a look downward dives (the owner, 2026-12-04;
  /// APPROX: the spec gives the swim pose at L1952 but no direction
  /// rule). The strafe part, and the whole input of a body that does
  /// not swim, stay level.
  fn water_intent(&self, input: Vec3, swimming: bool) -> Vec3 {
    if !swimming {
      return intent(input, self.yaw, WATER_ACCEL, false);
    }
    let strafe = Vec3::new(input.x, 0.0, 0.0);
    let look = Vec3::from_angles(self.yaw, self.pitch);
    intent(strafe, self.yaw, WATER_ACCEL, false)
      + look * (input.z.min(1.0) * WATER_ACCEL)
  }

  /// Whether the body is at the surface of the water that it is in: the eyes
  /// are out of it, or, for one so low that they never are, the surface is
  /// no more than a step over the feet (R651).
  fn at_surface(&self, w: &World) -> bool {
    let step = self.params.step_height;
    !self.eyes_in_water || water_depth(w, self.pos) <= step
  }

  /// Whether the body could step onto the block that stopped it on the
  /// way `blocked` (L1951): raised by one step it has room where it is,
  /// and a little further along that way too.
  ///
  /// A wall that goes on above the step gives no room there, so a body
  /// in shallow water beside one stays down (the owner's
  /// features/shallow_water.md, R594).
  fn ledge_ahead(&self, w: &World, blocked: Vec3) -> bool {
    let up = Vec3::new(0.0, self.params.step_height, 0.0);
    let raised = self.aabb().offset(up);
    w.collisions(raised).is_empty()
      && w.collisions(raised.offset(blocked)).is_empty()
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

/// Whether a body of the box `b` with its feet at `feet` is inside a
/// block that resets the fall distance: a climbable block at the feet, or
/// a cobweb or sweet berry bush in any cell the box fills, as
/// `stuck_factor` reads them (L1939, L1802; R572).
fn breaks_fall(w: &World, b: Aabb, feet: Vec3) -> bool {
  climbable_at(w, BlockPos::containing(feet))
    || covered(b).into_iter().any(|p| {
      matches!(
        kind_at(w, p),
        Some(BlockKind::Cobweb | BlockKind::SweetBerryBush)
      )
    })
}

/// Whether landing on `s` cancels the fall: a climbable block, a
/// cobweb, or a sweet berry bush (Spec 5.3.1). Of these only scaffolding
/// has a top to land on; `breaks_fall` covers the others (R572).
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

/// The depth of water over `feet`: the height from the feet to the top
/// of the water column they stand in, 0 when the feet are not in water.
///
/// The column is followed up through `DEPTH_SCAN_CELLS` cells, so a
/// deeper column reads as at least one block, which is all the fluid
/// jump threshold asks.
fn water_depth(w: &World, feet: Vec3) -> f64 {
  let mut cell = BlockPos::containing(feet);
  let mut top = None;
  for _ in 0..DEPTH_SCAN_CELLS {
    let Some(f) = w.fluid(cell).filter(|f| f.kind == FluidKind::Water)
    else {
      break;
    };
    let height = f64::from(f.height());
    top = Some(f64::from(cell.y) + height);
    if height < 1.0 {
      break;
    }
    cell = cell.add(0, 1, 0);
  }
  top.map_or(0.0, |surface| (surface - feet.y).max(0.0))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::{Content, RockKind};
  use haiku_core::{DimensionHeights, Rng};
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
  fn r574_an_input_from_the_walk_response_stops_a_body_on_its_mark() {
    // The velocity that carries the body on to the mark is the distance
    // times the share that is lost in each tick. 0.0625 is the walk of a
    // villager.
    let w = stone_world();
    let speed = 0.0625;
    let mark = 8.5;
    let mut b = player_at(3.5, 8.5);
    b.on_ground = true;
    let mut fastest = 0.0_f64;
    for _ in 0..80 {
      let (keep, push) = b.walk_response(&w, speed);
      let want = (mark - b.pos.x) * (1.0 - keep) - b.velocity.x;
      // Yaw 0 faces +Z, and a positive x of the input is +X.
      let input = Vec3::new((want / push).clamp(-1.0, 1.0), 0.0, 0.0);
      let before = b.pos.x;
      b.travel(&w, input, speed, false);
      fastest = fastest.max(b.pos.x - before);
      assert!(b.pos.x < mark + 1e-6, "past the mark: {}", b.pos.x);
    }
    assert!((b.pos.x - mark).abs() < 1e-6, "at {}", b.pos.x);
    assert!((0.13..0.14).contains(&fastest), "{fastest} blocks a tick");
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

  /// Runs `ticks` ticks of `input` on `b`, with the fluid update of
  /// the owner before each move (R525).
  fn r525_run(b: &mut Body, w: &World, input: Vec3, ticks: usize) {
    for _ in 0..ticks {
      b.update_fluids(w);
      b.travel(w, input, 0.1, false);
    }
  }

  /// A stone world with water over the whole chunk from y 1 to `top`
  /// (R525).
  fn r525_sea(top: i32) -> World {
    let mut w = stone_world();
    for x in 0..16 {
      for z in 0..16 {
        for y in 1..=top {
          put(&mut w, x, y, z, BlockKind::Water);
        }
      }
    }
    w
  }

  #[test]
  fn r525_a_held_jump_rises_from_the_sea_floor_to_the_surface() {
    // The owner, 2026-12-04: "holding SPACE should bring you upwards".
    // Six cells of water over the floor: the surface is at y 7.
    let w = r525_sea(6);
    let mut b = player_at(8.5, 8.5);
    r525_run(&mut b, &w, Vec3::ZERO, 5);
    assert!(b.on_ground && b.in_water, "the body rests on the sea floor");
    let up = Vec3::new(0.0, 1.0, 0.0);
    r525_run(&mut b, &w, up, 200);
    // The body floats: the feet stay near the fluid jump threshold
    // under the surface, and the eyes are in the air.
    let under = 7.0 - b.pos.y;
    assert!(under > 0.0 && under < 0.6, "feet {under} under the surface");
    assert!(b.in_water && !b.eyes_in_water);
    // Letting go sinks the body again.
    r525_run(&mut b, &w, Vec3::ZERO, 400);
    assert!(b.on_ground, "the body sank back to the floor");
  }

  #[test]
  fn r525_the_swim_up_holds_about_three_blocks_a_second() {
    // 0.8 v + 0.035 settles at 0.175 blocks per tick (APPROX, R525).
    let w = r525_sea(40);
    let mut b = player_at(8.5, 8.5);
    let up = Vec3::new(0.0, 1.0, 0.0);
    r525_run(&mut b, &w, up, 60);
    assert!((b.velocity.y - 0.175).abs() < 1e-3, "vy {}", b.velocity.y);
  }

  #[test]
  fn r525_a_swimmer_follows_the_look_up_and_down() {
    // The owner, 2026-12-04: "swimming whilst aiming upwards should
    // move you upwards". Pitch -90 looks straight up.
    let w = r525_sea(40);
    let swim = |pitch: f32| {
      let mut b = Body::new(Vec3::new(8.5, 20.0, 8.5), BodyParams::player());
      b.set_movement(true, false);
      b.pitch = pitch;
      r525_run(&mut b, &w, Vec3::new(0.0, 0.0, 1.0), 40);
      b.pos - Vec3::new(8.5, 20.0, 8.5)
    };
    let up = swim(-60.0);
    let level = swim(0.0);
    let down = swim(60.0);
    assert!(up.y > 3.0, "a look upward rose {}", up.y);
    assert!(level.y.abs() < 1e-6, "a level look kept its depth");
    assert!(down.y < -3.0, "a look downward dived {}", down.y);
    assert!(level.z > up.z && up.z > 1.0, "the swim still goes forward");
    let straight = swim(-90.0);
    assert!(straight.y > 5.0 && straight.z.abs() < 1e-6);
  }

  /// A sea of water from y 1 to `top` with a wall at x 10 and up, from the
  /// floor up to and without `wall` (R594).
  fn r594_shore(top: i32, wall: i32) -> World {
    let mut w = r525_sea(top);
    for x in 10..16 {
      for z in 0..16 {
        for y in 1..wall {
          put(&mut w, x, y, z, BlockKind::Rock(RockKind::Stone));
        }
      }
    }
    w
  }

  /// The highest place of the feet while a body walks east against the
  /// wall for three seconds, from the place `x` and the height `y`.
  fn r594_push_east(w: &World, (x, y): (f64, f64)) -> f64 {
    let mut b = Body::new(Vec3::new(x, y, 8.5), BodyParams::player());
    // At this yaw forward is east.
    b.yaw = -90.0;
    let mut top = y;
    for _ in 0..60 {
      b.update_fluids(w);
      b.travel(w, Vec3::new(0.0, 0.0, 1.0), 0.1, false);
      top = top.max(b.pos.y);
    }
    assert!(b.pos.x > 9.5, "it reached the wall: {:?}", b.pos);
    top
  }

  #[test]
  fn r594_a_tall_wall_does_not_lift_a_body_in_shallow_water() {
    // One block of water before a wall of five: he stays on the floor.
    let w = r594_shore(1, 6);
    assert_eq!(r594_push_east(&w, (9.0, 1.0)), 1.0);
    // Sinking down a flooded shaft beside a wall, he sinks on.
    let w = r594_shore(12, 40);
    assert_eq!(r594_push_east(&w, (9.0, 8.0)), 8.0);
  }

  #[test]
  fn r594_a_body_at_the_surface_still_climbs_onto_the_shore() {
    // The surface is at 6 8/9 and the shore at 7. He is right before it,
    // with the feet half a block under it, where a held jump keeps him.
    let w = r594_shore(6, 7);
    let top = r594_push_east(&w, (9.6, 6.5));
    assert!(top >= 7.0, "he is not out of the water: {top}");
  }

  #[test]
  fn r651_a_low_body_swims_up_onto_the_rim_of_a_shallow_pool() {
    // One block of water before a rim of one. Its eyes stay under the
    // surface as long as it floats.
    let w = r594_shore(1, 2);
    let params = BodyParams {
      width: 0.5,
      height: 0.3,
      eye_height: 0.13,
      ..BodyParams::player()
    };
    let mut b = Body::new(Vec3::new(9.0, 1.0, 8.5), params);
    b.yaw = -90.0;
    for _ in 0..60 {
      b.update_fluids(&w);
      b.travel(&w, Vec3::new(0.0, 1.0, 1.0), 0.1, false);
    }
    assert!(b.pos.y >= 2.0 && b.pos.x > 10.0, "in the pool: {:?}", b.pos);
  }

  #[test]
  fn r525_a_body_that_does_not_sprint_moves_level_in_water() {
    // Only the swim pose follows the look (L1952): a walker sinks at
    // the same rate whatever the pitch.
    let w = r525_sea(40);
    let walk = |pitch: f32| {
      let mut b = Body::new(Vec3::new(8.5, 20.0, 8.5), BodyParams::player());
      b.pitch = pitch;
      r525_run(&mut b, &w, Vec3::new(0.0, 0.0, 1.0), 20);
      b.pos
    };
    assert!(near(walk(-60.0), walk(0.0)));
    assert!(walk(0.0).y < 20.0, "the walker sinks");
  }

  #[test]
  fn r525_shallow_water_still_allows_a_jump() {
    // Water at or under the fluid jump threshold (0.4) does not turn a
    // jump into a swim-up: level 6 of flowing water is 2/9 deep.
    let mut w = stone_world();
    let blocks = &Content::get().blocks;
    let thin = blocks.with_value(
      blocks.default_state(BlockKind::Water),
      haiku_content::PropertyKey::Level,
      6,
    );
    w.set_block(BlockPos::new(8, 1, 8), thin, SetBlockFlags::RAW)
      .expect("the test chunk is loaded");
    let mut b = player_at(8.5, 8.5);
    r525_run(&mut b, &w, Vec3::ZERO, 5);
    assert!(b.on_ground && b.in_water, "the body stands in the trickle");
    assert!(b.jump(&w), "a jump starts in shallow water");
    // A full cell of water refuses the jump: the held jump swims.
    let mut deep = stone_world();
    fill_pool(&mut deep, BlockKind::Water);
    let mut b = player_at(8.5, 8.5);
    r525_run(&mut b, &deep, Vec3::ZERO, 5);
    assert!(b.on_ground && b.in_water);
    assert!(!b.jump(&deep), "deep water has no ground jump");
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
  fn r572_only_an_upward_input_climbs() {
    // A creature gives none, so it does not go up a ladder it bumps into.
    let mut w = stone_world();
    for y in 1..=3 {
      put(&mut w, 8, y, 9, BlockKind::Ladder);
    }
    let rise = |up: f64| {
      let mut b = player_at(8.5, 9.4);
      for _ in 0..10 {
        b.travel(&w, Vec3::new(0.0, up, 1.0), 0.1, false);
      }
      b.pos.y - 1.0
    };
    assert_eq!(rise(0.0), 0.0);
    // The first tick starts the climb, and nine rise by 0.2 (L4052).
    assert!((rise(1.0) - 1.8).abs() < EPS, "rose {}", rise(1.0));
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
