//! ItemEntity: a dropped item stack (Spec 8.10.1).
//!
//! The store calls `tick` once per game tick. It returns true when the
//! item must be removed: it expired, a hazard destroyed it, or the
//! player took the whole stack. `blast` is the explosion hit. Merging is
//! driven by the store: `merge_due` picks the ticks, `can_merge` the
//! pairs, and `merge_from` moves the count.
//!
//! The free functions `step_fall`, `ground_scale`, `hazard_at`, and
//! `is_tangible` are shared by the other entity types of this crate.
//! Hazard damage, the air drag, the ground slide, the thrower hold, and
//! the stationary test are our own tunables (APPROX, R92, R93).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content};
use haiku_core::{BlockPos, EntityId, Rng, Vec3};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams, GameMode, Player};
use haiku_world::World;

use crate::entity_event::EntityEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Health of a dropped item (L3816).
pub(crate) const HEALTH: f32 = 5.0;

/// Gravity per tick, in blocks per tick squared (L3816).
pub(crate) const GRAVITY: f64 = 0.04;

/// Drag per tick while the item floats in water (L3816, R92).
pub(crate) const WATER_DRAG: f64 = 0.99;

/// Drag per tick while the item sinks in lava (L3816).
pub(crate) const LAVA_DRAG: f64 = 0.95;

/// Drag per tick in air; falling blocks use the same value (L1988).
/// Items borrow it (APPROX, R92).
pub(crate) const AIR_DRAG: f64 = 0.98;

/// Health lost per tick in fire, lava, or cactus (APPROX, R92).
pub(crate) const HAZARD_DAMAGE: f32 = 1.0;

/// Ticks after which an item without `no_expire` is removed (L3816).
pub(crate) const LIFETIME_TICKS: u32 = 6_000;

/// Pickup delay that blocks pickup for good (L3816).
pub(crate) const NEVER_PICKUP: i32 = 32_767;

/// Pickup delay of a new item, in ticks (L3816).
pub(crate) const DEFAULT_PICKUP_DELAY: i32 = 10;

/// How far past the player's box, to each side, an item still counts as
/// touching it, in blocks (own choice, R151). The spec gives no reach.
pub(crate) const PICKUP_REACH_SIDE: f64 = 1.0;

/// How far past the player's box, up and down, an item still counts as
/// touching it, in blocks (own choice, R151).
pub(crate) const PICKUP_REACH_UP: f64 = 0.5;

/// Horizontal distance within which stacks merge, in blocks (L3816), and
/// the largest difference in height (APPROX, R572: see `can_merge`).
pub(crate) const MERGE_RADIUS: f64 = 0.5;

/// Ticks between merge checks of a stationary item (L3816).
pub(crate) const MERGE_INTERVAL: u32 = 40;

/// Ticks a player keeps the thrower mark on a thrown item (R93).
pub(crate) const THROWER_HOLD_TICKS: u32 = 40;

/// Largest sideways speed of a new item, in blocks per tick (L3816).
pub(crate) const SPAWN_SIDE: f64 = 0.2;

/// Largest upward speed of a new item, in blocks per tick (L3816).
pub(crate) const SPAWN_UP: f64 = 0.2;

/// Share of the block friction kept on each ground tick (APPROX, R92).
pub(crate) const GROUND_SLIDE: f64 = 0.98;

/// Friction assumed under an item when the block below is not loaded
/// (APPROX, R92).
pub(crate) const UNLOADED_FRICTION: f32 = 0.6;

/// Squared speed under which an item counts as stationary (R92).
pub(crate) const STATIONARY_SQ: f64 = 1e-6;

/// Width and height of the item box, in blocks (R97).
const ITEM_SIZE: f64 = 0.25;

/// Eye height of the item, in blocks (R97).
const ITEM_EYE: f64 = 0.125;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A dropped item stack on the ground or in the air.
///
/// `pickup_delay` counts down to zero, and `NEVER_PICKUP` stops it.
/// `no_expire` keeps the item past its lifetime. `thrower` marks an item
/// a player threw, for `THROWER_HOLD_TICKS` ticks.
#[derive(Clone, Debug, PartialEq)]
pub struct ItemEntity {
  /// The stack the entity carries.
  pub stack: ItemStack,
  /// Ticks until the player may pick the item up (L3816).
  pub pickup_delay: i32,
  /// Health, lowered by hazards (L3816).
  pub health: f32,
  /// Whether the item lasts forever (L3816).
  pub no_expire: bool,
  /// The entity that threw the item, while the hold lasts.
  pub thrower: Option<EntityId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ItemEntity {
  /// A new item with the default pickup delay and full health.
  pub fn new(stack: ItemStack, thrower: Option<EntityId>) -> ItemEntity {
    ItemEntity {
      stack,
      pickup_delay: DEFAULT_PICKUP_DELAY,
      health: HEALTH,
      no_expire: false,
      thrower,
    }
  }

  /// The body parameters of a dropped item (L3816, R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: ITEM_SIZE,
      height: ITEM_SIZE,
      eye_height: ITEM_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: false,
      fire_immune: false,
    }
  }

  /// A random starting velocity for a new item (L3816).
  ///
  /// Each sideways component lies in `[-0.2, 0.2]` and the upward one in
  /// `[0, 0.2]`. The spread is uniform (APPROX, R92).
  pub fn spawn_motion(rng: &mut Rng) -> Vec3 {
    let x = (2.0 * rng.next_f64() - 1.0) * SPAWN_SIDE;
    let z = (2.0 * rng.next_f64() - 1.0) * SPAWN_SIDE;
    let y = rng.next_f64() * SPAWN_UP;
    Vec3::new(x, y, z)
  }

  /// Takes one tick of the item and returns true when it is removed.
  ///
  /// Order: pickup countdown, thrower hold, lifetime, hazards, pickup
  /// into `player` when the item touches the player's box grown by the
  /// pickup reach (R151), then motion. A pickup, whole or in part, pushes
  /// `EntityEvent::ItemPickedUp` into `events` (R380).
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    age: u32,
    w: &World,
    player: &mut Player,
    events: &mut Vec<EntityEvent>,
  ) -> bool {
    body.update_fluids(w);
    if self.pickup_delay > 0 && self.pickup_delay != NEVER_PICKUP {
      self.pickup_delay -= 1;
    }
    if age >= THROWER_HOLD_TICKS {
      self.thrower = None;
    }
    if !self.no_expire && age >= LIFETIME_TICKS {
      return true;
    }
    if hazard_at(w, body) {
      self.health -= HAZARD_DAMAGE;
      if self.health <= 0.0 {
        return true;
      }
    }
    let held = self.thrower == Some(EntityId::PLAYER);
    let reach = player.body.aabb().inflate(
      PICKUP_REACH_SIDE,
      PICKUP_REACH_UP,
      PICKUP_REACH_SIDE,
    );
    if self.pickup_delay == 0
      && !held
      && is_tangible(player)
      && body.aabb().intersects(&reach)
    {
      let before = self.stack.count;
      match player.inventory.insert(self.stack.clone(), w.content()) {
        None => {
          events.push(EntityEvent::ItemPickedUp);
          return true;
        }
        Some(rest) => {
          if rest.count < before {
            events.push(EntityEvent::ItemPickedUp);
          }
          self.stack = rest;
        }
      }
    }
    let (gravity, drag) = if body.in_water {
      (0.0, WATER_DRAG)
    } else if body.in_lava {
      (GRAVITY, LAVA_DRAG)
    } else {
      (GRAVITY, AIR_DRAG)
    };
    let ground = if body.on_ground {
      ground_scale(w, body)
    } else {
      Vec3::new(1.0, 1.0, 1.0)
    };
    step_fall(body, w, gravity, drag, ground);
    false
  }

  /// Applies an explosion hit and returns true: blasts destroy items
  /// (L3816).
  pub(crate) fn blast(&mut self) -> bool {
    self.health = 0.0;
    true
  }

  /// Whether the store should test this item for merging at `age`.
  ///
  /// True on every `MERGE_INTERVAL` tick while the item is stationary.
  pub(crate) fn merge_due(body: &Body, age: u32) -> bool {
    age.is_multiple_of(MERGE_INTERVAL)
      && body.on_ground
      && body.velocity.length_sq() < STATIONARY_SQ
  }

  /// Whether `other` may merge into this item (L3816).
  ///
  /// Both stacks must match, their centres must lie within
  /// `MERGE_RADIUS` horizontally and in height, and this stack must have
  /// room. APPROX (R572): the spec says "nearby" and gives the horizontal
  /// figure only, so the height takes the same figure. An item that lasts
  /// forever merges only with one that does too, so that neither loses or
  /// gains the mark (R536).
  pub(crate) fn can_merge(
    &self,
    other: &ItemEntity,
    mine: &Body,
    theirs: &Body,
    c: &Content,
  ) -> bool {
    if !self.stack.stacks_with(&other.stack) {
      return false;
    }
    if self.no_expire != other.no_expire {
      return false;
    }
    let dx = mine.pos.x - theirs.pos.x;
    let dz = mine.pos.z - theirs.pos.z;
    if dx * dx + dz * dz > MERGE_RADIUS * MERGE_RADIUS {
      return false;
    }
    if (mine.pos.y - theirs.pos.y).abs() > MERGE_RADIUS {
      return false;
    }
    self.stack.count < self.stack.max_stack(c)
  }

  /// Moves as many items as fit from `other` into this stack.
  ///
  /// Returns true when `other` is left empty and the store must remove
  /// it. The store marks both chunks dirty (R70).
  pub(crate) fn merge_from(
    &mut self,
    other: &mut ItemEntity,
    c: &Content,
  ) -> bool {
    let room = self.stack.max_stack(c).saturating_sub(self.stack.count);
    let moved = room.min(other.stack.count);
    self.stack.count += moved;
    other.stack.count -= moved;
    other.stack.count == 0
  }
}

/// Whether the things of the world meet the player's body: the player is
/// alive, and is no spectator, who "cannot interact with blocks or items"
/// (L4177; R572).
pub(crate) fn is_tangible(player: &Player) -> bool {
  !player.dead && player.game_mode != GameMode::Spectator
}

/// The block kind at `pos`, or `None` when its chunk is not loaded.
pub(crate) fn kind_at(w: &World, pos: BlockPos) -> Option<BlockKind> {
  let state = w.block(pos)?;
  Some(w.content().blocks.kind_of(state))
}

/// Whether the body touches fire, cactus, or lava (L3816).
///
/// Lava is read from the body flags; fire and cactus from the cell at
/// the body's centre.
pub(crate) fn hazard_at(w: &World, body: &Body) -> bool {
  if body.in_lava {
    return true;
  }
  let cell = BlockPos::containing(body.aabb().center());
  matches!(kind_at(w, cell), Some(BlockKind::Fire | BlockKind::Cactus))
}

/// The friction multiplier applied to horizontal speed on the ground.
///
/// It is the friction of the block under the body times `GROUND_SLIDE`
/// (APPROX, R92). The vertical factor is 1.
pub(crate) fn ground_scale(w: &World, body: &Body) -> Vec3 {
  let c = w.content();
  let below = BlockPos::containing(body.pos).add(0, -1, 0);
  let friction = match w.block(below) {
    Some(state) => c.blocks.def(c.blocks.block_of(state)).friction,
    None => UNLOADED_FRICTION,
  };
  let f = f64::from(friction) * GROUND_SLIDE;
  Vec3::new(f, 1.0, f)
}

/// Advances `body` by one tick of falling motion.
///
/// The vertical velocity loses `gravity`, the body sweeps through the
/// world, and the velocity components blocked by a collision are zeroed.
/// On the ground the velocity is scaled by `ground`; in the air it is
/// scaled by `drag`. The fall distance grows with each downward move.
pub(crate) fn step_fall(
  body: &mut Body,
  w: &World,
  gravity: f64,
  drag: f64,
  ground: Vec3,
) {
  body.prev_pos = body.pos;
  let pulled =
    Vec3::new(body.velocity.x, body.velocity.y - gravity, body.velocity.z);
  let r = w.move_aabb(body.aabb(), pulled, 0.0);
  body.pos = body.pos + r.motion;
  let mut v = pulled;
  if r.hit_x {
    v.x = 0.0;
  }
  if r.hit_y {
    v.y = 0.0;
  }
  if r.hit_z {
    v.z = 0.0;
  }
  body.on_ground = r.on_ground;
  body.horizontal_collision = r.hit_x || r.hit_z;
  if r.motion.y < 0.0 {
    body.fall_distance += -r.motion.y;
  }
  body.velocity = if body.on_ground {
    Vec3::new(v.x * ground.x, v.y * ground.y, v.z * ground.z)
  } else {
    v * drag
  };
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::ItemKind;

  /// One tick of a stick lying `gap` blocks past the player's side: the
  /// removal flag and the events the tick pushed. The player stands on the
  /// origin, and the item lies on the ground at the same height and depth.
  fn tick_across(gap: f64) -> (bool, Vec<EntityEvent>) {
    tick_beside(gap, GameMode::Survival)
  }

  /// As `tick_across`, with the player in `mode` (R572).
  fn tick_beside(gap: f64, mode: GameMode) -> (bool, Vec<EntityEvent>) {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let mut player = Player::new(Vec3::new(0.0, 0.0, 0.0), mode, content);
    let edge = player.body.aabb().max.x;
    let half = ItemEntity::body_params().width / 2.0;
    let stack = ItemStack::of(ItemKind::Stick, 1, content);
    let mut item = ItemEntity::new(stack, None);
    item.pickup_delay = 0;
    let at = Vec3::new(edge + gap + half, 0.0, 0.0);
    let mut body = Body::new(at, ItemEntity::body_params());
    let mut events = Vec::new();
    let removed = item.tick(&mut body, 0, &world, &mut player, &mut events);
    (removed, events)
  }

  /// Whether one tick of a stick lying `gap` blocks past the player's
  /// side picks it up.
  fn picked_up_across(gap: f64) -> bool {
    tick_across(gap).0
  }

  #[test]
  fn r380_a_whole_stack_pickup_reports_the_item_pickup() {
    let (removed, events) = tick_across(0.8);
    assert!(removed);
    assert_eq!(events, vec![EntityEvent::ItemPickedUp]);
  }

  #[test]
  fn r380_a_missed_item_reports_no_pickup() {
    let (removed, events) = tick_across(1.5);
    assert!(!removed);
    assert!(events.is_empty());
  }

  #[test]
  fn a_stick_a_block_away_is_picked_up() {
    assert!(picked_up_across(0.8));
  }

  #[test]
  fn a_stick_past_the_reach_is_left_on_the_ground() {
    assert!(!picked_up_across(1.5));
  }

  #[test]
  fn r572_a_spectator_picks_up_no_item() {
    // L4177: a spectator "cannot interact with blocks or items".
    let (removed, events) = tick_beside(0.8, GameMode::Spectator);
    assert!(!removed, "the stick stays on the ground");
    assert!(events.is_empty());
    assert!(tick_beside(0.8, GameMode::Creative).0, "the others do");
    assert!(tick_beside(0.8, GameMode::Adventure).0, "the others do");
  }

  /// Whether a stick takes in another one that lies `off` away from it,
  /// the other lasting forever when `eternal` is set (R572).
  fn merges_at(off: Vec3, eternal: bool) -> bool {
    let content = Content::get();
    let stick = ItemStack::of(ItemKind::Stick, 1, content);
    let mine = ItemEntity::new(stick.clone(), None);
    let mut theirs = ItemEntity::new(stick, None);
    theirs.no_expire = eternal;
    let at = Vec3::new(0.5, 64.0, 0.5);
    let here = Body::new(at, ItemEntity::body_params());
    let there = Body::new(at + off, ItemEntity::body_params());
    mine.can_merge(&theirs, &here, &there, content)
  }

  #[test]
  fn r572_stacks_on_two_floors_of_one_column_stay_apart() {
    assert!(merges_at(Vec3::new(0.25, 0.0, 0.25), false), "side by side");
    assert!(merges_at(Vec3::new(0.0, 0.25, 0.0), false), "on a carpet");
    assert!(!merges_at(Vec3::new(0.0, 3.0, 0.0), false), "a floor above");
    assert!(!merges_at(Vec3::new(0.0, -40.0, 0.0), false), "down a shaft");
  }

  #[test]
  fn r572_an_item_that_lasts_forever_keeps_out_of_one_that_does_not() {
    // R536: a landed eye of ender is never lost, so an ordinary dropped
    // eye beside it must not take it in and expire with it.
    let beside = Vec3::new(0.25, 0.0, 0.0);
    assert!(merges_at(beside, false));
    assert!(!merges_at(beside, true));
  }
}
