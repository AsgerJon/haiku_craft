//! How a player feeds a flower to a mooshroom and fills a bowl at it (stew
//! document, 6.2; R596).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::ItemKind;
use haiku_core::EntityId;
use haiku_items::Hand;

use super::{eat_one, EntityStore};
use crate::entity_kind::EntityKind;
use crate::mob_tick_context::MobTickContext;
use crate::mooshroom_use::MooshroomUse;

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
  /// Uses the item in `hand` on the mooshroom `id` (stew document, 6.2;
  /// game description, L3478; R596).
  ///
  /// A flower of the stew table goes into a grown brown one that remembers
  /// none. It is used up, and the mooshroom remembers its effect. One that
  /// remembers a flower refuses the new one, which is kept. APPROX (V): the
  /// document confirms neither the using up nor the refusal (11.1). An
  /// empty bowl comes back as one stew: of the remembered flower, which is
  /// then forgotten, or of mushrooms. The stew takes the place of the last
  /// bowl in the hand. Beside a stack of bowls it goes into the inventory,
  /// as a filled bucket does, and to the feet of the player when that is
  /// full (APPROX). A player with infinite materials keeps the flower and
  /// the bowl (L4172).
  ///
  /// Returns what happened, or `None` when nothing did, and the item may
  /// then be used for something else.
  ///
  /// # Panics
  ///
  /// When the held item is not registered.
  pub fn use_on_mooshroom(
    &mut self,
    id: EntityId,
    hand: Hand,
    ctx: &mut MobTickContext<'_>,
  ) -> Option<MooshroomUse> {
    let content = self.content;
    let item = ctx.player.inventory.hand(hand)?.def(content).kind;
    let entity = self.entities.get_mut(&id)?;
    let chunk = entity.chunk();
    let EntityKind::Mob(mob) = &mut entity.kind else {
      return None;
    };
    if mob.health <= 0.0 {
      return None;
    }
    let (done, stew) = match item {
      ItemKind::Block(block) => (mob.offer_flower(block)?, None),
      ItemKind::Bowl => {
        let done = if mob.remembered_flower().is_some() {
          MooshroomUse::GaveSuspiciousStew
        } else {
          MooshroomUse::GaveMushroomStew
        };
        (done, Some(mob.fill_bowl(content)?))
      }
      _ => return None,
    };
    let keeps = ctx.player.abilities.infinite_materials;
    if done != MooshroomUse::RefusedFlower && !keeps {
      eat_one(ctx.player.inventory.hand_mut(hand));
    }
    if let Some(stew) = stew {
      let slot = ctx.player.inventory.hand_mut(hand);
      if slot.is_none() {
        *slot = Some(stew);
      } else {
        let left = ctx.player.inventory.insert(stew, content);
        let feet = ctx.player.saved_feet();
        self.drop_stacks(feet, left.into_iter().collect(), ctx.rng);
      }
    }
    self.dirty.insert(chunk);
    Some(done)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::alarms::tests::{beast, within, NIGHT};
  use crate::entity_store::village_day::tests::{live, mob, scene};
  use haiku_content::{
    BlockKind, Coat, Content, DecodeContext, FoodKind, MobKind, SmallFlower,
    StatusEffect,
  };
  use haiku_core::{ChunkPos, Rng};
  use haiku_items::ItemStack;
  use haiku_player::Player;
  use haiku_world::World;

  /// The chunk in which everything happens.
  const HOME: ChunkPos = ChunkPos::new(0, 0);

  /// The effect of an Allium (stew document, section 5).
  const ALLIUM: (StatusEffect, u32) = (StatusEffect::FireResistance, 60);

  /// The field with one grown mooshroom in the coat `coat`.
  fn pasture(coat: Coat) -> (World, Player, EntityStore, EntityId) {
    let (world, player, mut store) = scene(NIGHT);
    let id = beast(&mut store, &world, MobKind::Mooshroom, 8.5, 8.5);
    mob(&mut store, id).set_coat(coat);
    store.take_dirty_chunks();
    (world, player, store, id)
  }

  /// The item of the small flower `flower`.
  fn flower(flower: SmallFlower) -> ItemKind {
    ItemKind::Block(BlockKind::Flower(flower))
  }

  /// Puts `count` of `kind` in the main hand of `player`.
  fn hold(player: &mut Player, kind: ItemKind, count: u8) {
    let stack = ItemStack::of(kind, count, Content::get());
    *player.inventory.hand_mut(Hand::Main) = Some(stack);
  }

  /// Uses the main-hand item on `id`.
  fn tend(
    store: &mut EntityStore,
    world: &mut World,
    player: &mut Player,
    id: EntityId,
  ) -> Option<MooshroomUse> {
    within(world, player, &mut Rng::new(5), |ctx| {
      store.use_on_mooshroom(id, Hand::Main, ctx)
    })
  }

  /// The kind, the count and the effects of the stack in slot `slot`.
  fn slot(
    player: &Player,
    slot: usize,
  ) -> Option<(ItemKind, u8, Vec<(StatusEffect, u32)>)> {
    let stack = player.inventory.slot(slot)?;
    let kind = stack.def(Content::get()).kind;
    Some((kind, stack.count, stack.stew_effects.clone()))
  }

  #[test]
  fn r596_test_7_the_first_bowl_holds_the_flower_and_the_second_mushrooms() {
    // Stew document 10.1, test 7: an allium, then two bowls.
    let (mut world, mut player, mut store, id) = pasture(Coat::Brown);
    hold(&mut player, flower(SmallFlower::Allium), 1);
    let ate = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(ate, Some(MooshroomUse::AteFlower));
    assert_eq!(slot(&player, 0), None, "the flower is used up");
    assert_eq!(store.mob_ref(id).remembered_flower(), Some(ALLIUM));
    assert_eq!(store.take_dirty_chunks(), vec![HOME], "it is saved");
    hold(&mut player, ItemKind::Bowl, 1);
    let first = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(first, Some(MooshroomUse::GaveSuspiciousStew));
    let stew = ItemKind::Food(FoodKind::SuspiciousStew);
    assert_eq!(slot(&player, 0), Some((stew, 1, vec![ALLIUM])));
    assert_eq!(store.mob_ref(id).remembered_flower(), None);
    hold(&mut player, ItemKind::Bowl, 1);
    let second = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(second, Some(MooshroomUse::GaveMushroomStew));
    let plain = ItemKind::Food(FoodKind::MushroomStew);
    assert_eq!(slot(&player, 0), Some((plain, 1, vec![])));
    // Fed again, it makes such a stew again.
    hold(&mut player, flower(SmallFlower::Allium), 1);
    let again = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(again, Some(MooshroomUse::AteFlower));
  }

  #[test]
  fn r596_a_second_flower_is_refused_and_kept_and_it_smokes() {
    // Stew document 6.2 (V).
    let (mut world, mut player, mut store, id) = pasture(Coat::Brown);
    hold(&mut player, flower(SmallFlower::Allium), 1);
    tend(&mut store, &mut world, &mut player, id);
    let poppy = flower(SmallFlower::Poppy);
    hold(&mut player, poppy, 3);
    let refused = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(refused, Some(MooshroomUse::RefusedFlower));
    assert_eq!(slot(&player, 0), Some((poppy, 3, vec![])), "it is kept");
    assert_eq!(store.mob_ref(id).remembered_flower(), Some(ALLIUM));
    // The smoke stops by itself, and the memory stays.
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 19);
    assert!(store.mob_ref(id).is_smoking());
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    assert!(!store.mob_ref(id).is_smoking());
    assert_eq!(store.mob_ref(id).remembered_flower(), Some(ALLIUM));
  }

  #[test]
  fn r596_a_red_one_ignores_the_flower_and_still_fills_a_bowl() {
    // Stew document 6.2, and L3478 for the bowl.
    let (mut world, mut player, mut store, id) = pasture(Coat::Temperate);
    let allium = flower(SmallFlower::Allium);
    hold(&mut player, allium, 1);
    assert_eq!(tend(&mut store, &mut world, &mut player, id), None);
    assert_eq!(slot(&player, 0), Some((allium, 1, vec![])));
    assert!(store.take_dirty_chunks().is_empty(), "nothing changed");
    hold(&mut player, ItemKind::Bowl, 1);
    let bowl = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(bowl, Some(MooshroomUse::GaveMushroomStew));
  }

  #[test]
  fn r596_a_stack_of_bowls_gives_one_and_a_full_inventory_drops_the_stew() {
    let (mut world, mut player, mut store, id) = pasture(Coat::Temperate);
    let plain = ItemKind::Food(FoodKind::MushroomStew);
    hold(&mut player, ItemKind::Bowl, 3);
    tend(&mut store, &mut world, &mut player, id);
    assert_eq!(slot(&player, 0), Some((ItemKind::Bowl, 2, vec![])));
    assert_eq!(slot(&player, 1), Some((plain, 1, vec![])));
    assert_eq!(store.len(), 1, "nothing fell");
    for index in 1..36 {
      let saddle = ItemStack::of(ItemKind::Saddle, 1, Content::get());
      *player.inventory.slot_mut(index) = Some(saddle);
    }
    tend(&mut store, &mut world, &mut player, id);
    assert_eq!(slot(&player, 0), Some((ItemKind::Bowl, 1, vec![])));
    assert_eq!(store.len(), 2, "the stew lies at his feet");
    let feet = player.body.pos;
    let fell = store.ids().into_iter().any(|id| {
      let entity = store.get(id).expect("a listed id is live");
      match &entity.kind {
        EntityKind::Item(item) => {
          let kind = item.stack.def(Content::get()).kind;
          kind == plain && entity.body.pos == feet
        }
        _ => false,
      }
    });
    assert!(fell);
  }

  #[test]
  fn r596_the_last_bowl_becomes_the_stew_in_the_hand_that_held_it() {
    let (mut world, mut player, mut store, id) = pasture(Coat::Temperate);
    player.inventory.selected = 4;
    hold(&mut player, ItemKind::Bowl, 1);
    tend(&mut store, &mut world, &mut player, id);
    let plain = ItemKind::Food(FoodKind::MushroomStew);
    assert_eq!(slot(&player, 4), Some((plain, 1, vec![])));
    assert_eq!(slot(&player, 0), None);
  }

  #[test]
  fn r596_infinite_materials_keep_the_flower_and_the_bowl() {
    // L4172.
    let (mut world, mut player, mut store, id) = pasture(Coat::Brown);
    player.abilities.infinite_materials = true;
    let allium = flower(SmallFlower::Allium);
    hold(&mut player, allium, 1);
    let ate = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(ate, Some(MooshroomUse::AteFlower));
    assert_eq!(slot(&player, 0), Some((allium, 1, vec![])));
    hold(&mut player, ItemKind::Bowl, 1);
    let bowl = tend(&mut store, &mut world, &mut player, id);
    assert_eq!(bowl, Some(MooshroomUse::GaveSuspiciousStew));
    assert_eq!(slot(&player, 0), Some((ItemKind::Bowl, 1, vec![])));
    let stew = ItemKind::Food(FoodKind::SuspiciousStew);
    assert_eq!(slot(&player, 1), Some((stew, 1, vec![ALLIUM])));
  }

  #[test]
  fn r596_the_memory_is_saved_with_the_mooshroom() {
    // Stew document 6.2, through the blob of the whole chunk, which holds
    // the colour too.
    let (mut world, mut player, mut store, id) = pasture(Coat::Brown);
    hold(&mut player, flower(SmallFlower::Allium), 1);
    tend(&mut store, &mut world, &mut player, id);
    let blob = store.take_chunk(HOME);
    let mut read = DecodeContext::new(Content::get());
    store.load_chunk(&blob, &mut read).expect("the blob decodes");
    let back = store.ids()[0];
    let state = store.mob_ref(back);
    assert_eq!(state.kind, MobKind::Mooshroom);
    assert_eq!(state.coat(), Coat::Brown);
    assert_eq!(state.remembered_flower(), Some(ALLIUM));
    hold(&mut player, ItemKind::Bowl, 1);
    let bowl = tend(&mut store, &mut world, &mut player, back);
    assert_eq!(bowl, Some(MooshroomUse::GaveSuspiciousStew));
  }

  #[test]
  fn r596_other_items_a_calf_and_a_dead_one_do_nothing() {
    let (mut world, mut player, mut store, id) = pasture(Coat::Brown);
    let mut used = |store: &mut EntityStore, item: Option<ItemKind>| {
      *player.inventory.hand_mut(Hand::Main) = None;
      if let Some(item) = item {
        hold(&mut player, item, 1);
      }
      tend(store, &mut world, &mut player, id)
    };
    for item in [None, Some(ItemKind::Bucket), Some(ItemKind::Wheat)] {
      assert_eq!(used(&mut store, item), None, "{item:?}");
    }
    let allium = Some(flower(SmallFlower::Allium));
    mob(&mut store, id).growth = -1_000;
    for item in [allium, Some(ItemKind::Bowl)] {
      assert_eq!(used(&mut store, item), None, "a calf and {item:?}");
    }
    let state = mob(&mut store, id);
    state.growth = 0;
    state.health = 0.0;
    for item in [allium, Some(ItemKind::Bowl)] {
      assert_eq!(used(&mut store, item), None, "a dead one and {item:?}");
    }
  }
}
