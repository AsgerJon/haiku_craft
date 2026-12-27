//! How the villagers of the store thank the Hero of the Village (villager
//! document, 9.4; R575).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::StatusEffect;
use haiku_core::{EntityId, Rng};

use super::village_opinions::eyes_meet;
use super::village_talk::looks_round;
use super::EntityStore;
use crate::hero_gift::hero_gift;
use crate::item_entity::is_tangible;
use crate::mob_tick_context::MobTickContext;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The fewest and the most ticks between two gifts of one villager
/// (villager document, 9.4).
const GIFT_PAUSE: (i32, i32) = (600, 6_600);

/// How near the player is when a villager throws him its gift, in cells
/// (villager document, 9.4, marked (V) there).
const GIFT_RANGE: f64 = 5.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// Lets the living villagers `folk` give to the player while he is the
  /// Hero of the Village (villager document, 9.4). Without the effect
  /// nothing happens and no random number is drawn.
  ///
  /// APPROX: the first wait of a villager begins when it first sees him in
  /// a tick with the effect. When its wait is over it looks every 40 ticks
  /// whether he is near and in sight, and an empty hand of a fletcher counts
  /// as a gift.
  pub(super) fn villagers_thank_hero(
    &mut self,
    folk: &[EntityId],
    ctx: &mut MobTickContext<'_>,
  ) {
    let effects = &ctx.player.effects;
    let hero = effects.get(StatusEffect::HeroOfTheVillage).is_some();
    if !hero || !is_tangible(ctx.player) {
      return;
    }
    let now = ctx.world.game_time;
    for &id in folk {
      let Some(from) = self.villager(id).day.gift_from else {
        let first = Some(now + gift_pause(ctx.rng));
        self.villager_mut(id).day.gift_from = first;
        continue;
      };
      if now < from || !looks_round(id, now) || !self.greets(id, ctx) {
        continue;
      }
      let child = self.mob_ref(id).is_baby();
      let job = self.villager(id).job().profession();
      let gift = hero_gift(job, child, ctx.rng, self.content);
      let next = Some(now + gift_pause(ctx.rng));
      self.villager_mut(id).day.gift_from = next;
      if let Some(gift) = gift {
        self.toss(id, gift, ctx.player.body.pos);
      }
    }
  }

  /// Whether the villager `id` can throw something to the player now: it is
  /// at ease, he is within 5 cells, and nothing stands between them.
  fn greets(&self, id: EntityId, ctx: &MobTickContext<'_>) -> bool {
    let body = &self.entities[&id].body;
    let player = &ctx.player.body;
    (player.pos - body.pos).length() <= GIFT_RANGE
      && self.is_at_ease(id, ctx.player)
      && eyes_meet(ctx.world, body, player)
  }
}

/// A random wait between two gifts, in ticks.
fn gift_pause(rng: &mut Rng) -> u64 {
  let ticks = rng.range_i32(GIFT_PAUSE.0, GIFT_PAUSE.1);
  u64::from(ticks.unsigned_abs())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::entity_store::village_day::tests::{live, scene, state};
  use crate::entity_store::village_talk::tests::{own, stander};
  use haiku_content::{Content, ItemKind};
  use haiku_core::Vec3;
  use haiku_player::{EffectInstance, Player};
  use haiku_world::World;

  /// A villager of no profession that stands at (8.5, 64, 8.5), and the
  /// player on the same floor `away` blocks to the east of it, as the Hero
  /// of the Village or not.
  fn visit(
    away: f64,
    hero: bool,
  ) -> (World, Player, EntityStore, EntityId) {
    let (world, mut player, mut store) = scene(100);
    let id = stander(&mut store, &world, 8.5);
    player.body.pos = Vec3::new(8.5 + away, 64.0, 8.5);
    if hero {
      let effect = StatusEffect::HeroOfTheVillage;
      player.effects.add(EffectInstance::timed(effect, 0, 100_000));
    }
    (world, player, store, id)
  }

  /// The wheat seeds that the player holds, or that lie on the ground.
  fn seeds(store: &EntityStore, player: &Player) -> u32 {
    let c = Content::get();
    let kind = ItemKind::Seeds(haiku_content::SeedKind::Wheat);
    let held = player.inventory.count(c.items.id(kind));
    let villagers = 1;
    held + u32::try_from(store.len() - villagers).expect("a few items")
  }

  #[test]
  fn r575_a_villager_thanks_the_hero_every_600_to_6600_ticks() {
    // Villager document 9.4. The unemployed give wheat seeds.
    let (mut world, mut player, mut store, id) = visit(4.0, true);
    let mut rng = Rng::new(5);
    live(&mut store, &mut world, &mut player, &mut rng, 1);
    let first = state(&store, id).day.gift_from.expect("it saw him");
    assert!((601..=6_601).contains(&first), "at {first}");
    // The wait is cut short, so that the test ends within one morning.
    own(&mut store, id).day.gift_from = Some(100);
    live(&mut store, &mut world, &mut player, &mut rng, 98);
    assert_eq!(seeds(&store, &player), 0, "not before its time");
    live(&mut store, &mut world, &mut player, &mut rng, 41);
    assert_eq!(seeds(&store, &player), 1);
    let next = state(&store, id).day.gift_from.expect("it waits again");
    assert!((700..=6_740).contains(&next), "at {next}");
    live(&mut store, &mut world, &mut player, &mut rng, 400);
    assert_eq!(seeds(&store, &player), 1, "one gift for each wait");
  }

  #[test]
  fn r575_nobody_gives_from_6_cells_away_or_to_another_player() {
    // Villager document 9.4: "when the player is within 5 cells".
    for (away, hero) in [(6.0, true), (4.0, false)] {
      let (mut world, mut player, mut store, id) = visit(away, hero);
      own(&mut store, id).day.gift_from = Some(10);
      let mut rng = Rng::new(5);
      live(&mut store, &mut world, &mut player, &mut rng, 100);
      assert_eq!(seeds(&store, &player), 0, "{away} away, hero {hero}");
    }
  }
}
