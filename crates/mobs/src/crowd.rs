//! Crowd: who is in the way of whom (villager document, 16.6; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashMap;

use haiku_content::MobKind;
use haiku_core::{BlockPos, EntityId, Vec3};

use crate::entity::Entity;
use crate::entity_kind::EntityKind;
use crate::stand::feet_cell;
use crate::walk_state::WalkState;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far the box of a boat is widened to find the cells in whose middle a
/// villager would touch it, in blocks: half the width of a villager.
const HALF_BODY: f64 = 0.3;

/// How far around it a villager minds the others that are in the way of a
/// stroll or of a step to the side, in cells (APPROX).
const NEAR: i64 = 16;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Where the creatures are at the start of a tick, and where the villagers
/// among them are going (villager document, 16.6). The store takes it once a
/// tick, so that a walking villager looks up a cell and no list. It is empty
/// without a villager, and with the switch "Smarter villagers" off. Not
/// saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Crowd {
  /// The creature in each cell, and a second one when there is one.
  within: HashMap<BlockPos, (EntityId, Option<EntityId>)>,
  /// The villager that comes into each cell next, the one with the lowest id
  /// if there are several.
  coming: HashMap<BlockPos, EntityId>,
  /// The cell in which each villager stands or where its way ends.
  ends: Vec<(EntityId, BlockPos)>,
  /// The cell of each villager, and whether it stands or sleeps there.
  spots: Vec<(EntityId, BlockPos, bool)>,
  /// Those that make way for another one.
  yielding: Vec<EntityId>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Crowd {
  /// Forgets everybody.
  pub(crate) fn clear(&mut self) {
    self.within.clear();
    self.coming.clear();
    self.ends.clear();
    self.spots.clear();
    self.yielding.clear();
  }

  /// Looks where the creatures among `entities` are, which come in the order
  /// of their ids, and the player with his feet at `user`.
  ///
  /// APPROX: a creature is in the cell of its feet, however large it is. A
  /// boat is in every cell in which a villager would touch it, since it
  /// takes the villager aboard then (R568).
  pub(crate) fn take<'a>(
    &mut self,
    entities: impl Iterator<Item = &'a Entity>,
    user: Option<Vec3>,
  ) {
    self.clear();
    if let Some(feet) = user {
      self.enter(feet_cell(feet), EntityId::PLAYER);
    }
    for entity in entities {
      let id = entity.id;
      let cell = feet_cell(entity.body.pos);
      let mob = match &entity.kind {
        EntityKind::Mob(mob) => mob,
        EntityKind::Boat(_) => {
          self.moor(entity);
          continue;
        }
        _ => continue,
      };
      if mob.health <= 0.0 || mob.kind == MobKind::Vex {
        continue;
      }
      self.enter(cell, id);
      let villager = mob.villager().filter(|_| {
        // A zombie villager has such a state and is none (R576).
        mob.kind == MobKind::Villager
      });
      let Some(villager) = villager else {
        continue;
      };
      let walk = &villager.day.walk;
      if let Some(next) = walk.next_cell() {
        self.coming.entry(next).or_insert(id);
      }
      let stands = walk.state() != WalkState::Walking;
      self.ends.push((id, walk.destination(cell)));
      self.spots.push((id, cell, stands));
      if villager.day.yields.is_some() {
        self.yielding.push(id);
      }
    }
  }

  /// The creature that keeps the villager `id` out of the cell `next`: one
  /// that is in it, or a villager with a lower id that comes into it.
  pub(crate) fn in_the_way(
    &self,
    id: EntityId,
    next: BlockPos,
  ) -> Option<EntityId> {
    let inside = self.within.get(&next).and_then(|&(one, two)| {
      if one == id {
        two
      } else {
        Some(one)
      }
    });
    inside.or_else(|| {
      let first = self.coming.get(&next).copied();
      first.filter(|&other| other < id)
    })
  }

  /// Notes that the way of the villager `id` ends in the cell `cell` from
  /// now on.
  pub(crate) fn book(&mut self, id: EntityId, cell: BlockPos) {
    self.ends.retain(|&(one, _)| one != id);
    self.ends.push((id, cell));
  }

  /// The cells in which the villagers but `id` stand, or to which they are
  /// on their way (villager document, 16.6: "Two villagers never have the
  /// same destination cell").
  pub(crate) fn taken_from(&self, id: EntityId) -> Vec<BlockPos> {
    let others = self.ends.iter().filter(|&&(one, _)| one != id);
    others.map(|&(_, cell)| cell).collect()
  }

  /// The cells of the villagers but `id` within 16 cells of `from`: of all
  /// of them, or only of those that stand or sleep when `still`.
  pub(crate) fn villagers_near(
    &self,
    id: EntityId,
    from: BlockPos,
    still: bool,
  ) -> Vec<BlockPos> {
    let near = |&&(one, cell, stands): &&(EntityId, BlockPos, bool)| {
      let counts = one != id && (stands || !still);
      counts && cell.distance_sq(from) <= NEAR * NEAR
    };
    let others = self.spots.iter().filter(near);
    others.map(|&(_, cell, _)| cell).collect()
  }

  /// Whether the villager `id` is about to make way for another one.
  pub(crate) fn makes_way(&self, id: EntityId) -> bool {
    self.yielding.contains(&id)
  }

  /// Notes that the creature `id` is in the cell `cell`.
  fn enter(&mut self, cell: BlockPos, id: EntityId) {
    self
      .within
      .entry(cell)
      .and_modify(|pair| {
        pair.1.get_or_insert(id);
      })
      .or_insert((id, None));
  }

  /// Notes the cells that a boat keeps villagers out of.
  fn moor(&mut self, boat: &Entity) {
    let hull = boat.body.aabb().inflate(HALF_BODY, 0.0, HALF_BODY);
    let level = feet_cell(boat.body.pos).y;
    let (low, high) =
      (BlockPos::containing(hull.min), BlockPos::containing(hull.max));
    for x in low.x..=high.x {
      for z in low.z..=high.z {
        self.enter(BlockPos::new(x, level, z), boat.id);
      }
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::boat::Boat;
  use crate::mob::Mob;
  use crate::stand::tests::villager_body;
  use haiku_content::{Content, WoodType};
  use haiku_core::Rng;
  use haiku_player::Body;

  /// The entity `id` of `kind` with the body `body`.
  fn entity(id: u32, kind: EntityKind, body: Body) -> Entity {
    Entity {
      id: EntityId(id),
      body,
      kind,
      age: 0,
    }
  }

  /// A creature of `kind` with its feet at (`x`, 64, 3.5). It has the size
  /// of a villager, which nobody asks for here.
  fn mob(id: u32, kind: MobKind, x: f64) -> Entity {
    let state = Mob::new(kind, Content::get(), &mut Rng::new(3));
    let body = villager_body(Vec3::new(x, 64.0, 3.5));
    entity(id, EntityKind::Mob(state), body)
  }

  /// The cell (`x`, 64, 3).
  fn cell(x: i32) -> BlockPos {
    BlockPos::new(x, 64, 3)
  }

  #[test]
  fn r577_a_cell_with_a_creature_in_it_is_not_free() {
    // Villager document 16.6.
    let folk = [
      mob(1, MobKind::Villager, 2.5),
      mob(2, MobKind::Cow, 3.5),
      mob(3, MobKind::Vex, 5.5),
      mob(4, MobKind::Villager, 3.4),
    ];
    let mut crowd = Crowd::default();
    let user = Some(Vec3::new(7.5, 64.0, 3.5));
    crowd.take(folk.iter(), user);
    let one = EntityId(1);
    let by = |id: u32, x: i32| crowd.in_the_way(EntityId(id), cell(x));
    assert_eq!(by(1, 3), Some(EntityId(2)));
    assert_eq!(by(2, 3), Some(EntityId(4)), "another one is there too");
    assert_eq!(by(1, 2), None, "it is there itself");
    assert_eq!(by(1, 5), None, "a vex is no obstacle");
    assert_eq!(by(1, 7), Some(EntityId::PLAYER));
    // Only villagers take a cell, each its own.
    assert_eq!(crowd.taken_from(one), vec![cell(3)]);
    assert_eq!(crowd.taken_from(EntityId(2)), vec![cell(2), cell(3)]);
    crowd.book(EntityId(4), cell(9));
    assert_eq!(crowd.taken_from(one), vec![cell(9)]);
    let other = EntityId(9);
    for still in [true, false] {
      let near = |id: EntityId, x: i32| {
        crowd.villagers_near(id, cell(x), still)
      };
      assert_eq!(near(other, 3), [cell(2), cell(3)]);
      assert_eq!(near(one, 3), [cell(3)]);
      assert!(near(one, 20).is_empty(), "far away");
    }
    assert!(!crowd.makes_way(one));
    crowd.clear();
    assert_eq!(crowd.in_the_way(one, cell(3)), None);
  }

  #[test]
  fn r577_a_villager_keeps_out_of_reach_of_a_boat() {
    // R568: a creature that touches a boat sits down in it.
    let at = Vec3::new(8.5, 64.0, 3.5);
    let body = Body::new(at, Boat::body_params());
    let kind = EntityKind::Boat(Boat::new(WoodType::Oak));
    let boat = entity(9, kind, body);
    let mut crowd = Crowd::default();
    crowd.take([boat].iter(), None);
    let half = Boat::body_params().width / 2.0 + HALF_BODY;
    for x in 5..=11 {
      let gap = (f64::from(x) + 0.5 - 8.5).abs();
      let blocks = crowd.in_the_way(EntityId(1), cell(x)).is_some();
      assert!(blocks || gap > half, "{gap} blocks away");
      assert_eq!(blocks, (7..=9).contains(&x), "x {x}");
    }
  }
}
