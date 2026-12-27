//! How a villager minds a player who wants to trade (villager document,
//! 16.9; R577).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{EntityId, Vec3};
use haiku_items::Hand;
use haiku_player::Player;
use haiku_world::World;

use super::EntityStore;
use crate::item_entity::is_tangible;
use crate::seen::in_sight;
use crate::villager::Villager;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How near the player is whom a villager minds, in cells (16.9).
const NEAR: f64 = 4.0;

/// How long the line is on which he looks at it, in blocks (own value): from
/// his eyes to any part of a villager whose feet are `NEAR` cells away.
const LOOK: f64 = 6.0;

/// Ticks for which it stands still for him at the most (16.9).
const PATIENCE: u64 = 200;

/// Both hands.
const HANDS: [Hand; 2] = [Hand::Main, Hand::Off];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl EntityStore {
  /// The villager within 4 cells at which `player` looks with something in
  /// his hands (villager document, 16.9), for this tick. The store asks once
  /// a tick, and casts a ray only when a villager is that near.
  pub(super) fn villager_in_view(
    &self,
    player: &Player,
    w: &World,
  ) -> Option<EntityId> {
    let feet = player.body.pos;
    let near = |at: Vec3| (at - feet).length() <= NEAR;
    let holds = |&hand: &Hand| player.inventory.hand(hand).is_some();
    let folk = &self.census.villagers;
    if !is_tangible(player)
      || !HANDS.iter().any(holds)
      || !folk.iter().any(|seen| near(seen.feet))
    {
      return None;
    }
    let eye = player.eye_pos();
    let to = eye + player.look() * LOOK;
    let hit = self.raycast_past(eye, to, player.vehicle)?;
    let seen = folk.iter().find(|seen| seen.id == hit.id)?;
    let clear = near(seen.feet) && in_sight(w, eye, hit.point);
    clear.then_some(hit.id)
  }

  /// Whether the villager `id` stands still for the player: "When a player
  /// within 4 cells looks at a villager and holds something it wants, the
  /// villager stops and faces him for up to 200 ticks" (villager document,
  /// 16.9). Never with the switch "Smarter villagers" off.
  ///
  /// APPROX: when the time is over it goes on, and minds him again only
  /// after he has looked away or put the thing away. One that courts minds
  /// its partner.
  pub(super) fn minds_player(
    &self,
    id: EntityId,
    villager: &mut Villager,
    player: &Player,
    now: u64,
  ) -> bool {
    let wanted = self.regarded == Some(id)
      && villager.day.partner.is_none()
      && HANDS.iter().any(|&hand| wants(villager, player, hand));
    let day = &mut villager.day;
    if !wanted {
      day.regard_from = None;
      return false;
    }
    let since = *day.regard_from.get_or_insert(now);
    now.saturating_sub(since) < PATIENCE
  }
}

/// Whether an open offer of the villager asks for the item that `player`
/// holds in `hand`. APPROX: how many it asks for does not matter, and what
/// a locked offer asks for it does not want now.
fn wants(villager: &Villager, player: &Player, hand: Hand) -> bool {
  let Some(held) = player.inventory.hand(hand) else {
    return false;
  };
  let Some(list) = villager.trades() else {
    return false;
  };
  let open = list.offers().iter().filter(|offer| !offer.sold_out());
  open
    .flat_map(|offer| [Some(offer.wants()), offer.also()])
    .flatten()
    .any(|asked| asked.item == held.item)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
