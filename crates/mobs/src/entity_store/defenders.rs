//! The defenders of stronghold fights in the entity store (stronghold
//! design 11.1, R534): summoning, counting, removing and reporting.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{Enchantment, SpawnCategory};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_items::ItemStack;
use haiku_player::Body;
use haiku_world::World;

use super::{EntityStore, FULL_TURN_DEGREES};
use crate::defender::Defender;
use crate::defender_spec::DefenderSpec;
use crate::entity_event::EntityEvent;
use crate::entity_kind::EntityKind;
use crate::equipment::Equipment;
use crate::mob::Mob;
use crate::no_spawn_zones::NoSpawnZones;
use crate::spawn_reason::SpawnReason;
use crate::summon_error::SummonError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Summons the defender `spec` describes with its feet at `feet`.
  ///
  /// The creature is persistent and an adult, wears exactly the listed
  /// gear, has the health figure of the spec, and carries the fight's
  /// mark. All of its gear has the Curse of Vanishing, and its armour the
  /// Protection of the spec (R670). Like a command summon it skips the
  /// light, biome, cap, no-spawn and difficulty rules; it refuses only a
  /// position outside the world height, in an unloaded chunk, or inside a
  /// solid block.
  ///
  /// # Errors
  ///
  /// `SummonError::OutOfWorld`, `SummonError::ChunkNotLoaded` and
  /// `SummonError::Obstructed`, as `summon`.
  ///
  /// # Panics
  ///
  /// When the spec lists gear for a kind that carries nothing, or an item
  /// that does not fit its slot, or a health figure that is not positive, or
  /// a level that Protection has not.
  pub fn summon_defender(
    &mut self,
    spec: &DefenderSpec,
    feet: Vec3,
    w: &World,
    rng: &mut Rng,
  ) -> Result<EntityId, SummonError> {
    let content = self.content;
    let def = content.mob(spec.kind);
    let at = BlockPos::containing(feet);
    if !w.dimension.heights.contains_y(at.y) {
      return Err(SummonError::OutOfWorld);
    }
    if w.chunk(at.chunk()).is_none() {
      return Err(SummonError::ChunkNotLoaded);
    }
    let yaw = rng.next_f32() * FULL_TURN_DEGREES;
    let mut state = Mob::new(spec.kind, content, rng);
    state.make_defender(spec.tag);
    if Equipment::can_carry(spec.kind) {
      state.clear_equipment();
      for &(slot, item) in &spec.gear {
        let mut stack = ItemStack::of(item, 1, content);
        if spec.protection > 0 && stack.def(content).armor.is_some() {
          let level = vec![(Enchantment::Protection, spec.protection)];
          stack = stack.with_enchants(level, content);
        }
        let stack = stack.with_vanishing(content);
        state.equip(slot, Some(stack), content);
      }
    } else {
      assert!(
        spec.gear.is_empty(),
        "{:?} carries and wears nothing",
        spec.kind
      );
    }
    if let Some(health) = spec.max_health {
      state.set_max_health(health);
    }
    let params = Mob::body_params(def, state.is_baby());
    let area = Aabb::of_body(feet, params.width, params.height);
    if !w.collisions(area).is_empty() {
      return Err(SummonError::Obstructed);
    }
    let mut body = Body::new(feet, params);
    body.yaw = yaw;
    body.prev_yaw = yaw;
    Ok(self.spawn(EntityKind::Mob(state), body, SpawnReason::Command))
  }

  /// Every defender in the store: its id, its mark and whether it is
  /// alive, in id order.
  pub fn defenders(&self) -> Vec<(EntityId, Defender, bool)> {
    self
      .entities
      .values()
      .filter_map(|e| match &e.kind {
        EntityKind::Mob(mob) => {
          mob.defender().map(|tag| (e.id, tag, mob.health > 0.0))
        }
        _ => None,
      })
      .collect()
  }

  /// The number of living defenders of the fight `key`, which is
  /// `(site, level, arena)`.
  pub fn living_defenders(&self, key: (u32, u8, u8)) -> u32 {
    let n = self
      .defenders()
      .iter()
      .filter(|(_, tag, alive)| *alive && tag.key() == key)
      .count();
    u32::try_from(n).expect("defender count fits u32")
  }

  /// Removes every living defender that does not belong to the fight
  /// `keep`, and every living defender at all when `keep` is `None`. The
  /// dead lie out their death ticks as any dead creature does. Returns
  /// how many it removed. This is the reset of a lost fight, and the
  /// clean-up of the defenders that a loaded chunk brings back after a
  /// save in the middle of one (R534).
  pub fn remove_defenders_except(
    &mut self,
    keep: Option<(u32, u8, u8)>,
  ) -> u32 {
    let doomed: Vec<EntityId> = self
      .defenders()
      .into_iter()
      .filter(|(_, tag, alive)| *alive && Some(tag.key()) != keep)
      .map(|(id, _, _)| id)
      .collect();
    let n = u32::try_from(doomed.len()).expect("count fits u32");
    for id in doomed {
      self.remove(id);
    }
    n
  }

  /// Removes every hostile creature that is not a defender and whose
  /// feet lie in `zones`, living or dead. Returns how many it removed.
  /// This is the stronghold's rule that a safe room holds nothing
  /// hostile (stronghold design 10.1, 11.4; R534).
  pub fn remove_hostiles_in(&mut self, zones: &NoSpawnZones) -> u32 {
    let doomed: Vec<EntityId> = self
      .entities
      .values()
      .filter(|e| match &e.kind {
        EntityKind::Mob(mob) => {
          !mob.is_defender()
            && self.category_of(e) == Some(SpawnCategory::Monster)
            && zones.refuses(BlockPos::containing(e.body.pos))
        }
        _ => false,
      })
      .map(|e| e.id)
      .collect();
    let n = u32::try_from(doomed.len()).expect("count fits u32");
    for id in doomed {
      self.remove(id);
    }
    n
  }

  /// The event of a defender that has just been found dead, once.
  pub(super) fn take_defender_death(
    &mut self,
    id: EntityId,
  ) -> Option<EntityEvent> {
    let entity = self.entities.get_mut(&id)?;
    let pos = entity.body.pos;
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return None;
    };
    let kind = mob.kind;
    let tag = mob.take_death_report()?;
    Some(EntityEvent::DefenderDied { tag, kind, pos })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, Content, DamageSource, DamageType,
    DecodeContext, ItemKind, MobKind, RockKind, ToolKind, ToolMaterial,
  };
  use haiku_core::{ChunkPos, EntityId, Rng, Vec3};
  use haiku_items::EquipmentSlot;
  use haiku_player::{GameMode, Player};
  use haiku_world::Difficulty;

  use super::*;
  use crate::mob_tick_context::MobTickContext;
  use crate::natural_spawner::tests::sealed_world;

  fn tag(arena: u8) -> Defender {
    Defender::new((9, 2, arena), [0, 64, 0], [15, 68, 15])
  }

  fn spec(kind: MobKind, arena: u8) -> DefenderSpec {
    DefenderSpec {
      kind,
      tag: tag(arena),
      max_health: None,
      gear: Vec::new(),
      protection: 0,
    }
  }

  fn mob_of(store: &EntityStore, id: EntityId) -> Mob {
    match &store.get(id).expect("alive").kind {
      EntityKind::Mob(mob) => mob.clone(),
      _ => panic!("not a mob"),
    }
  }

  #[test]
  fn r534_a_defender_is_a_persistent_adult_with_its_own_gear_and_health() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(3);
    let mut captain = spec(MobKind::Zombie, 2);
    captain.max_health = Some(40.0);
    captain.gear = vec![
      (
        EquipmentSlot::Head,
        ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
      ),
      (
        EquipmentSlot::Mainhand,
        ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      ),
    ];
    for i in 0..60 {
      let feet = Vec3::new(2.5 + f64::from(i % 10), 64.0, 4.5);
      let id = store
        .summon_defender(&captain, feet, &world, &mut rng)
        .expect("the spot is free");
      let mob = mob_of(&store, id);
      assert!(mob.persistent && !mob.is_baby(), "{i}: adult, persistent");
      assert_eq!((mob.health, mob.max_health()), (40.0, 40.0));
      assert_eq!(mob.defender(), Some(tag(2)));
      let pieces = mob.equipment().pieces().count();
      assert_eq!(pieces, 2, "exactly the listed gear, nothing rolled");
    }
    // A skeleton without its bow in the list has none.
    let bare = spec(MobKind::Skeleton, 0);
    let id = store
      .summon_defender(&bare, Vec3::new(8.5, 64.0, 8.5), &world, &mut rng)
      .expect("free");
    assert!(mob_of(&store, id).equipment().is_empty());
    // A creeper takes no gear and keeps the roster's health.
    let id = store
      .summon_defender(
        &spec(MobKind::Creeper, 1),
        Vec3::new(9.5, 64.0, 9.5),
        &world,
        &mut rng,
      )
      .expect("free");
    assert_eq!(mob_of(&store, id).max_health(), 20.0);
    // The command rules apply: a solid cell refuses it.
    let got = store.summon_defender(
      &captain,
      Vec3::new(2.5, 62.0, 4.5),
      &world,
      &mut rng,
    );
    assert_eq!(got, Err(SummonError::Obstructed));
  }

  #[test]
  fn r670_all_that_a_defender_has_bears_the_curse_and_armour_protection() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(9);
    let mut zombie = spec(MobKind::Zombie, 0);
    zombie.protection = 1;
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Netherite);
    zombie.gear = vec![
      (EquipmentSlot::Mainhand, axe),
      (
        EquipmentSlot::Chest,
        ItemKind::Armor(ArmorPiece::Chestplate, ArmorMaterial::Netherite),
      ),
    ];
    let feet = Vec3::new(2.5, 64.0, 4.5);
    let id = store
      .summon_defender(&zombie, feet, &world, &mut rng)
      .expect("the spot is free");
    let mob = mob_of(&store, id);
    let curse = (Enchantment::CurseOfVanishing, 1_u8);
    let held = mob.equipped(EquipmentSlot::Mainhand).expect("an axe");
    assert_eq!(held.enchants, [curse]);
    let worn = mob.equipped(EquipmentSlot::Chest).expect("a chestplate");
    assert_eq!(worn.enchants, [(Enchantment::Protection, 1), curse]);
    assert!(mob.equipment().disables_shield(content));
    // A skeleton of the second level: its bow bears the curse too.
    let mut skeleton = spec(MobKind::Skeleton, 0);
    skeleton.gear = vec![(EquipmentSlot::Mainhand, ItemKind::Bow)];
    let feet = Vec3::new(6.5, 64.0, 4.5);
    let id = store
      .summon_defender(&skeleton, feet, &world, &mut rng)
      .expect("the spot is free");
    let mob = mob_of(&store, id);
    assert!(mob.equipment().pieces().all(ItemStack::vanishes_on_death));
  }

  #[test]
  fn r534_a_defender_survives_a_save_and_its_old_neighbours_still_load() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(4);
    let mut z = spec(MobKind::Zombie, 1);
    z.max_health = Some(33.0);
    z.gear = vec![(
      EquipmentSlot::Mainhand,
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
    )];
    let a = store
      .summon_defender(&z, Vec3::new(2.5, 64.0, 2.5), &world, &mut rng)
      .expect("free");
    let b = store
      .summon_defender(
        &spec(MobKind::Creeper, 0),
        Vec3::new(5.5, 64.0, 5.5),
        &world,
        &mut rng,
      )
      .expect("free");
    // An ordinary zombie and a pig are written as before.
    let plain = store
      .summon(
        MobKind::Zombie,
        Vec3::new(7.5, 64.0, 7.5),
        SpawnReason::Command,
        &world,
        &mut rng,
      )
      .expect("free");
    let before: Vec<Mob> = [a, b, plain]
      .iter()
      .map(|id| mob_of(&store, *id))
      .collect();
    let blob = store.encode_chunk(ChunkPos::new(0, 0));
    let mut loaded = EntityStore::new(content);
    let mut ctx = DecodeContext::new(content);
    loaded.load_chunk(&blob, &mut ctx).expect("decodes");
    let after: Vec<Mob> = loaded
      .ids()
      .iter()
      .map(|id| mob_of(&loaded, *id))
      .collect();
    assert_eq!(after.len(), 3);
    for (was, now) in before.iter().zip(&after) {
      assert_eq!(was.defender(), now.defender());
      assert_eq!(was.persistent, now.persistent);
      assert_eq!(was.max_health(), now.max_health());
      assert_eq!(was.equipment(), now.equipment());
    }
    assert_eq!(loaded.defenders().len(), 2);
    assert_eq!(loaded.living_defenders((9, 2, 1)), 1);
    assert_eq!(loaded.living_defenders((9, 2, 0)), 1);
  }

  #[test]
  fn r534_the_record_of_a_plain_mob_is_unchanged_by_the_defender_tag() {
    // A mob with no mark is written with the tag it always had: the
    // gear tag for a zombie, the state tag for a creeper. The tag byte
    // is the first of the record.
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(5);
    let at = Vec3::new(2.5, 64.0, 2.5);
    for (kind, tag_byte) in [(MobKind::Zombie, 9), (MobKind::Creeper, 8)] {
      store
        .summon(kind, at, SpawnReason::Command, &world, &mut rng)
        .expect("free");
      let blob = store.encode_chunk(ChunkPos::new(0, 0));
      // The blob is a count of 4 bytes, then the first record.
      assert_eq!(blob[4], tag_byte, "{kind:?}");
      for id in store.ids() {
        store.remove(id);
      }
    }
    store
      .summon_defender(
        &spec(MobKind::Zombie, 0),
        at,
        &world,
        &mut rng,
      )
      .expect("free");
    assert_eq!(store.encode_chunk(ChunkPos::new(0, 0))[4], 10);
  }

  /// One tick of `store` with the player far away.
  fn tick(
    store: &mut EntityStore,
    world: &mut haiku_world::World,
    player: &mut Player,
    rng: &mut Rng,
  ) -> Vec<EntityEvent> {
    let ticking = [ChunkPos::new(0, 0)];
    let mut ctx = MobTickContext {
      world,
      player,
      ticking: &ticking[..],
      live: &ticking[..],
      rng,
    };
    store.tick(&mut ctx)
  }

  #[test]
  fn r534_a_killed_defender_drops_nothing_and_is_reported_once() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    world.difficulty = Difficulty::Hard;
    let far = Vec3::new(200.5, 64.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(6);
    let mut z = spec(MobKind::Zombie, 0);
    z.gear = vec![(
      EquipmentSlot::Head,
      ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron),
    )];
    let mut ids = Vec::new();
    for i in 0..12 {
      let feet = Vec3::new(1.5 + f64::from(i), 64.0, 3.5);
      ids.push(
        store
          .summon_defender(&z, feet, &world, &mut rng)
          .expect("free"),
      );
    }
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut dead = 0;
    for &id in &ids {
      let ticking = [ChunkPos::new(0, 0)];
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &ticking[..],
        live: &ticking[..],
        rng: &mut rng,
      };
      let out = store.hurt(id, &src, 500.0, &mut ctx).expect("hurt");
      assert!(out.killed);
      dead += 1;
    }
    assert_eq!(dead, 12);
    // Nothing but the 12 corpses is in the store: no item, no orb, no
    // reinforcement called by the zombies that were hurt.
    assert_eq!(store.len(), 12, "no drops, no experience");
    assert_eq!(store.living_defenders((9, 2, 0)), 0);
    let first = tick(&mut store, &mut world, &mut player, &mut rng);
    let died: Vec<_> = first
      .iter()
      .filter(|e| matches!(e, EntityEvent::DefenderDied { .. }))
      .collect();
    assert_eq!(died.len(), 12, "each fall is reported");
    let second = tick(&mut store, &mut world, &mut player, &mut rng);
    assert!(
      !second
        .iter()
        .any(|e| matches!(e, EntityEvent::DefenderDied { .. })),
      "only once"
    );
    assert_eq!(store.len(), 12, "still no drops");
  }

  #[test]
  fn r534_a_defender_chasing_the_player_never_leaves_its_home_box() {
    let content = Content::get();
    let mut world = sealed_world(BlockKind::Rock(RockKind::Stone));
    world.difficulty = Difficulty::Normal;
    // The player stands 5 cells east of the home box, in the same chunk.
    let mut player =
      Player::new(Vec3::new(14.5, 64.0, 8.5), GameMode::Survival, content);
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(7);
    let mut home = spec(MobKind::Zombie, 0);
    home.tag = Defender::new((1, 1, 0), [0, 64, 0], [9, 68, 15]);
    let id = store
      .summon_defender(&home, Vec3::new(4.5, 64.0, 8.5), &world, &mut rng)
      .expect("free");
    for _ in 0..200 {
      tick(&mut store, &mut world, &mut player, &mut rng);
    }
    let at = store.get(id).expect("alive").body.pos;
    assert!(at.x > 8.5, "it ran at the player: {at:?}");
    assert!(at.x <= 10.0 - 0.3 + 1e-9, "but stopped at the edge: {at:?}");
  }

  #[test]
  fn r534_stale_defenders_and_safe_room_hostiles_are_removed() {
    let content = Content::get();
    let world = sealed_world(BlockKind::Rock(RockKind::Stone));
    let mut store = EntityStore::new(content);
    let mut rng = Rng::new(8);
    for arena in 0..3 {
      store
        .summon_defender(
          &spec(MobKind::Zombie, arena),
          Vec3::new(2.5 + f64::from(arena) * 2.0, 64.0, 2.5),
          &world,
          &mut rng,
        )
        .expect("free");
    }
    assert_eq!(store.remove_defenders_except(Some((9, 2, 1))), 2);
    assert_eq!(store.defenders().len(), 1);
    assert_eq!(store.remove_defenders_except(None), 1);
    assert_eq!(store.defenders().len(), 0);
    // The safe room rule spares a defender and a pig, takes a zombie.
    let zone = NoSpawnZones::from_boxes(vec![([0, 60, 0], [15, 70, 15])]);
    let d = store
      .summon_defender(
        &spec(MobKind::Zombie, 0),
        Vec3::new(2.5, 64.0, 2.5),
        &world,
        &mut rng,
      )
      .expect("free");
    let z = store
      .summon(
        MobKind::Zombie,
        Vec3::new(4.5, 64.0, 4.5),
        SpawnReason::Command,
        &world,
        &mut rng,
      )
      .expect("free");
    let pig = store
      .summon(
        MobKind::Pig,
        Vec3::new(6.5, 64.0, 6.5),
        SpawnReason::Command,
        &world,
        &mut rng,
      )
      .expect("free");
    assert_eq!(store.remove_hostiles_in(&zone), 1);
    assert!(store.get(d).is_some() && store.get(pig).is_some());
    assert!(store.get(z).is_none());
  }
}
