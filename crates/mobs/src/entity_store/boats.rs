//! The boats of the entity store beyond one rider (Spec 8.10.4; R568):
//! the boat with a chest, and the creature in the back seat.
//!
//! A creature in the back seat stays an entity of its own. The store
//! links it to its boat in `riders`, and both the boat's step and the
//! creature's own step put its body on the seat, so the order of their
//! ids does not matter. The link is not saved, as ids are not: a creature
//! is saved as it stands on the bottom of its boat, and the touch rule
//! seats it again on the boat's first tick after a load.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{MobKind, WoodType};
use haiku_core::{Aabb, EntityId, Rng, Vec3};
use haiku_items::{Container, ItemStack};
use haiku_player::{Body, BOAT_WIDTH};
use haiku_world::World;

use super::{is_living_mob, EntityStore};
use crate::boat::{Boat, BoatStep, BOARD_WAIT, BOAT_CHEST_SLOTS};
use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The gap between a boat and a creature that was put out beside it, in
/// blocks (own, R568).
const SIDE_GAP: f64 = 0.1;

/// How much the box of a creature is shrunk when its room beside a boat
/// is tested, so that touching faces do not count.
const ROOM_INSET: f64 = 1e-4;

/// The sides tried for a creature that is put out, in degrees from the
/// bow: the left, then the right. APPROX: the spec gives no way out.
const SIDES_OUT: [f32; 2] = [-90.0, 90.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Sets a boat of `wood` with an empty chest in it, with its bottom at
  /// `feet` and its bow along `yaw`, and returns its id (L3828; R568).
  ///
  /// # Panics
  ///
  /// When the id counter would pass `u32::MAX`.
  pub fn set_chest_boat(
    &mut self,
    wood: WoodType,
    feet: Vec3,
    yaw: f32,
  ) -> EntityId {
    let mut body = Body::new(feet, Boat::body_params());
    body.yaw = yaw;
    body.prev_yaw = yaw;
    self.add(EntityKind::Boat(Boat::with_chest(wood)), body, None)
  }

  /// The chest of the boat `id`, or `None` when `id` is no boat with a
  /// chest (R568).
  pub fn boat_chest(&self, id: EntityId) -> Option<&Container> {
    match &self.entities.get(&id)?.kind {
      EntityKind::Boat(boat) => boat.chest.as_ref(),
      _ => None,
    }
  }

  /// Puts `chest` into the boat `id` in place of the slots it has, as the
  /// screen of the chest left them, and returns whether `id` is a boat
  /// with a chest (R568). A change marks the boat's chunk for the next
  /// save (R70).
  ///
  /// # Panics
  ///
  /// When `chest` does not hold 27 slots.
  pub fn set_boat_chest(&mut self, id: EntityId, chest: Container) -> bool {
    assert!(
      chest.len() == BOAT_CHEST_SLOTS,
      "the chest of a boat has {BOAT_CHEST_SLOTS} slots, not {}",
      chest.len()
    );
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let chunk = entity.chunk();
    let EntityKind::Boat(boat) = &mut entity.kind else {
      return false;
    };
    let Some(held) = &mut boat.chest else {
      return false;
    };
    if *held != chest {
      *held = chest;
      self.dirty.insert(chunk);
    }
    true
  }

  /// The creature that is linked to the back seat of the boat `boat`, if
  /// any (R568).
  pub fn passenger_of(&self, boat: EntityId) -> Option<EntityId> {
    self
      .riders
      .iter()
      .find(|(_, hull)| **hull == boat)
      .map(|(rider, _)| *rider)
  }

  /// The boat in whose back seat the creature `rider` sits, if any
  /// (R568).
  pub fn boat_of(&self, rider: EntityId) -> Option<EntityId> {
    self.riders.get(&rider).copied()
  }

  /// Puts the creature in the back seat of the boat `id` out beside it,
  /// and keeps the boat from taking a creature aboard for `BOARD_WAIT`
  /// ticks, so that it can walk or swim off. Returns whether a creature
  /// sat there (R568). APPROX: the spec gives no way to get a creature
  /// out of a boat, so this is the player's, on a sneaking use.
  pub fn put_out(&mut self, id: EntityId, w: &World) -> bool {
    let Some(rider) = self.passenger_of(id) else {
      return false;
    };
    let Some(entity) = self.entities.get_mut(&id) else {
      return false;
    };
    let EntityKind::Boat(boat) = &mut entity.kind else {
      return false;
    };
    boat.board_wait = BOARD_WAIT;
    let hull = entity.body.clone();
    self.riders.remove(&rider);
    self.move_body(rider, |body| {
      let feet = beside(&hull, body, w);
      body.pos = feet;
      body.prev_pos = feet;
      body.velocity = Vec3::ZERO;
    });
    true
  }

  /// Takes the boat `id` out of the world as it breaks (L3828; R568): the
  /// player in it steps out, the creature in its back seat is set down
  /// where it sat, the slots of its chest spill, and it drops as the item
  /// it was set from when `drops` says so.
  ///
  /// # Panics
  ///
  /// When `id` is no live boat, which the caller has checked.
  pub(super) fn break_boat(
    &mut self,
    id: EntityId,
    drops: bool,
    ctx: &mut MobTickContext<'_>,
  ) {
    let entity = self.remove(id).expect("a boat that breaks is live");
    let Entity { body, kind, .. } = entity;
    let EntityKind::Boat(mut boat) = kind else {
      panic!("only a boat breaks as a boat");
    };
    if ctx.player.vehicle == Some(id) {
      ctx.player.leave_boat(ctx.world);
    }
    self.set_down(id);
    self.spill_chest(&mut boat, body.pos, ctx.rng);
    if drops {
      let item = ItemStack::of(boat.item(), 1, self.content);
      self.drop_stacks(body.pos, vec![item], ctx.rng);
    }
  }

  /// Drops the slots of the chest of `boat` at `at` and leaves them
  /// empty, as the boat breaks or lava takes it (L4240: a boat drops its
  /// contents; R568). Does nothing for a plain boat.
  pub(super) fn spill_chest(
    &mut self,
    boat: &mut Boat,
    at: Vec3,
    rng: &mut Rng,
  ) {
    if let Some(chest) = &mut boat.chest {
      let stacks = chest.take_all();
      self.drop_stacks(at, stacks, rng);
    }
  }

  /// The back seat of the boat `id` after its step `step`, with `hull`
  /// the body of the boat as the step left it (R568). A boat that sank
  /// for 60 ticks, or that lava took, puts its creature out as it does
  /// its player (L3828). Otherwise the creature that sits there, or else
  /// the first one that touches the boat and may ride, is held on the
  /// seat.
  pub(super) fn seat_creature(
    &mut self,
    id: EntityId,
    boat: &mut Boat,
    hull: &Body,
    step: BoatStep,
  ) {
    boat.board_wait = boat.board_wait.saturating_sub(1);
    if !matches!(step, BoatStep::Moved(_)) {
      self.set_down(id);
      return;
    }
    let mut rider = self.seated(id);
    if rider.is_none() {
      rider = self.take_aboard(id, boat, hull);
    }
    let Some(rider) = rider else {
      return;
    };
    self.move_body(rider, |body| Boat::carry(hull, body));
  }

  /// Holds the body `body` of the creature `rider` on the back seat of
  /// its boat after the creature's own step, when it has a boat (R568). A
  /// creature whose boat is gone is free again.
  pub(super) fn hold_seat(&mut self, rider: EntityId, body: &mut Body) {
    let Some(&boat) = self.riders.get(&rider) else {
      return;
    };
    match self.entities.get(&boat) {
      Some(hull) if matches!(hull.kind, EntityKind::Boat(_)) => {
        Boat::carry(&hull.body, body);
      }
      _ => {
        self.riders.remove(&rider);
      }
    }
  }

  /// The living creature in the back seat of the boat `boat`, if any. The
  /// link of a creature that died or is gone is dropped (R568).
  fn seated(&mut self, boat: EntityId) -> Option<EntityId> {
    let rider = self.passenger_of(boat)?;
    if self.entities.get(&rider).is_some_and(is_living_mob) {
      return Some(rider);
    }
    self.riders.remove(&rider);
    None
  }

  /// Links the first creature that touches the boat `id` and may ride to
  /// its back seat, and returns it (R568). `hull` is the body of the
  /// boat. A boat with a chest has no back seat (L3828), and a boat that
  /// waits after a creature was put out takes none.
  fn take_aboard(
    &mut self,
    id: EntityId,
    boat: &Boat,
    hull: &Body,
  ) -> Option<EntityId> {
    if !boat.takes_creature() {
      return None;
    }
    let area = hull.aabb();
    let rider = self
      .entities
      .values()
      .find(|e| {
        rides_along(e)
          && !self.riders.contains_key(&e.id)
          && e.body.aabb().intersects(&area)
      })
      .map(|e| e.id)?;
    self.riders.insert(rider, id);
    Some(rider)
  }

  /// Sets the creature in the back seat of the boat `boat` down: it is
  /// free again, and stands where it sat, with its feet at the level of
  /// the boat's bottom (R568). Does nothing for an empty seat.
  fn set_down(&mut self, boat: EntityId) {
    if let Some(rider) = self.passenger_of(boat) {
      self.riders.remove(&rider);
    }
  }

  /// Lets `place` move the body of the entity `id`, when it is live, and
  /// records its old and its new chunk as dirty when they differ, as the
  /// tick does for an entity that moves itself (R70). A creature that its
  /// boat carries over a chunk border is saved in one chunk only by it.
  fn move_body(&mut self, id: EntityId, place: impl FnOnce(&mut Body)) {
    let Some(entity) = self.entities.get_mut(&id) else {
      return;
    };
    let before = entity.chunk();
    place(&mut entity.body);
    let after = entity.chunk();
    if after != before {
      self.dirty.insert(before);
      self.dirty.insert(after);
    }
  }
}

/// Whether the creature `entity` rides along when it touches a boat with
/// a free back seat (R568). APPROX: the spec gives two riders and an
/// advancement for a goat in a boat (L3828, L4455), and no list. Every
/// living creature rides that is narrower than the boat, so a horse and
/// a camel do not; a vex, which flies through blocks, does not; and a
/// defender of a stronghold fight, which is held to its arena, does not.
fn rides_along(entity: &Entity) -> bool {
  let EntityKind::Mob(mob) = &entity.kind else {
    return false;
  };
  is_living_mob(entity)
    && mob.kind != MobKind::Vex
    && !mob.is_defender()
    && entity.body.params.width < BOAT_WIDTH
}

/// Where a creature with the body `rider` stands after the player has put
/// it out of the boat `hull`: beside the boat, on the first side with
/// free room, or else where it sat.
fn beside(hull: &Body, rider: &Body, w: &World) -> Vec3 {
  let (width, height) = (rider.params.width, rider.params.height);
  let reach = (BOAT_WIDTH + width) / 2.0 + SIDE_GAP;
  for turn in SIDES_OUT {
    let feet = hull.pos + Vec3::from_angles(hull.yaw + turn, 0.0) * reach;
    let room = Aabb::of_body(feet, width, height)
      .inflate(-ROOM_INSET, -ROOM_INSET, -ROOM_INSET);
    if w.collisions(room).is_empty() {
      return feet;
    }
  }
  rider.pos
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
