//! Potions and tipped arrows in the player's hands (potion spec, Forms;
//! R548): throwing a splash or lingering potion, and the arrow that a bow
//! takes from the inventory.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{ItemKind, ItemUse};
use haiku_items::{Hand, ItemStack, PlayerInventory};

use crate::player::{Player, PEARL_LAUNCH_SPEED};
use crate::player_event::PlayerEvent;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Player {
  /// Throws the main-hand item when it is a splash or lingering potion
  /// (potion spec, Forms; R548). The bottle starts at the eye and flies
  /// along the look direction at the pearl's launch speed (APPROX: the
  /// potion spec does not cover the throw speed, so the figure of the
  /// other thrown items is used). The event carries the potion as a stack
  /// of one. The bottle is used up from the hand that held it unless the
  /// player is in creative. Returns whether a potion was thrown.
  ///
  /// The bottle is taken out of the hand itself and not by its item,
  /// since two potions of one item may hold different potion types.
  pub(crate) fn try_throw_potion(
    &mut self,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    let Some(held) = self.inventory.hand(Hand::Main) else {
      return false;
    };
    let ItemUse::Throw(kind) = held.def(self.content()).use_kind else {
      return false;
    };
    if kind.potion_form().is_none() {
      return false;
    }
    let stack = ItemStack {
      count: 1,
      ..held.clone()
    };
    events.push(PlayerEvent::PotionThrown {
      kind,
      stack,
      pos: self.eye_pos(),
      velocity: self.look() * PEARL_LAUNCH_SPEED,
    });
    if !self.abilities.infinite_materials {
      take_one(self.inventory.hand_mut(Hand::Main));
    }
    self.start_swing(Hand::Main);
    true
  }

  /// The slot of the arrow that a bow takes next: the lowest slot that
  /// holds Arrows or Tipped Arrows, or None when the inventory holds
  /// neither (R548). All arrows share the arrow tag (L2604), and the
  /// slots are searched in their order, hotbar first, as the plain arrow
  /// of R553 was taken (APPROX: the description gives no order).
  pub(crate) fn arrow_slot(&self) -> Option<usize> {
    let c = self.content();
    (0..=PlayerInventory::OFFHAND).find(|&slot| {
      self.inventory.slot(slot).is_some_and(|stack| {
        matches!(stack.def(c).kind, ItemKind::Arrow | ItemKind::TippedArrow)
      })
    })
  }

  /// The tipped arrow that a bow would shoot now, as a stack of one, or
  /// None when the next arrow is a plain one or there is no arrow (R548).
  pub(crate) fn nocked_tip(&self) -> Option<ItemStack> {
    let stack = self.inventory.slot(self.arrow_slot()?)?;
    let tipped = stack.def(self.content()).kind == ItemKind::TippedArrow;
    tipped.then(|| ItemStack {
      count: 1,
      ..stack.clone()
    })
  }

  /// Takes the arrow that the bow shot out of its slot (R548).
  ///
  /// # Panics
  ///
  /// When the inventory holds no arrow, which the bow checked before it
  /// shot.
  pub(crate) fn spend_arrow(&mut self) {
    let slot = self
      .arrow_slot()
      .expect("a bow that spends an arrow has found one");
    take_one(self.inventory.slot_mut(slot));
  }
}

/// Takes one item off the stack in `slot`, and empties the slot when that
/// was the last one.
///
/// # Panics
///
/// When the slot is empty.
fn take_one(slot: &mut Option<ItemStack>) {
  let stack = slot.as_mut().expect("the slot holds the item to take");
  stack.count -= 1;
  if stack.count == 0 {
    *slot = None;
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    BlockKind, Content, Enchantment, ItemTag, PotionBase, PotionTier,
    PotionType, RockKind, ThrownKind,
  };
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Rng, Vec3};
  use haiku_items::BlockEntities;
  use haiku_world::{Chunk, SetBlockFlags, World};

  use super::*;
  use crate::game_mode::GameMode;
  use crate::{PlayerInput, PlayerTickContext};

  /// A potion type of the spec's table.
  fn potion(base: PotionBase, tier: PotionTier) -> PotionType {
    PotionType::new(base, tier)
  }

  /// A world of one chunk with a stone floor at y 0.
  fn floor_world() -> World {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..16 {
        w.set_block(BlockPos::new(x, 0, z), stone, SetBlockFlags::RAW)
          .expect("the column lies in a loaded chunk");
      }
    }
    w
  }

  /// A survival player standing on the floor of `floor_world`.
  fn archer() -> Player {
    let c = Content::get();
    let feet = Vec3::new(8.5, 1.0, 8.5);
    let mut p = Player::new(feet, GameMode::Survival, c);
    *p.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Bow, 1, c));
    p
  }

  /// `count` tipped arrows of `potion`.
  fn tipped(count: u8, potion: PotionType) -> ItemStack {
    let c = Content::get();
    ItemStack::of(ItemKind::TippedArrow, count, c).with_potion(potion, c)
  }

  /// Draws the bow of `p` for 20 ticks, lets go, and returns the events
  /// of the release tick and of the ticks before it.
  fn full_draw(p: &mut Player, w: &mut World) -> Vec<PlayerEvent> {
    let mut entities = BlockEntities::new();
    let mut rng = Rng::new(548);
    let mut all = Vec::new();
    for tick in 0..=20 {
      let input = match tick {
        0 => PlayerInput {
          use_item: true,
          use_held: true,
          ..PlayerInput::default()
        },
        1..=19 => PlayerInput {
          use_held: true,
          ..PlayerInput::default()
        },
        _ => PlayerInput::default(),
      };
      let mut ctx = PlayerTickContext {
        world: &mut *w,
        block_entities: &mut entities,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      all.extend(p.tick(&input, &mut ctx));
    }
    all
  }

  /// The shots among `events`: for each, whether it can be picked up and
  /// the tipped arrow it carries, if any.
  fn shots(events: &[PlayerEvent]) -> Vec<(bool, Option<ItemStack>)> {
    events
      .iter()
      .filter_map(|event| match event {
        PlayerEvent::ArrowShot { shot } => Some((shot.pickup, None)),
        PlayerEvent::TippedArrowShot { shot, arrow } => {
          Some((shot.pickup, Some(arrow.clone())))
        }
        _ => None,
      })
      .collect()
  }

  #[test]
  fn r548_a_splash_potion_is_thrown_with_its_potion_and_used_up() {
    let c = Content::get();
    let harming = potion(PotionBase::Harming, PotionTier::Strong);
    let healing = potion(PotionBase::Healing, PotionTier::Normal);
    let splash = |p: PotionType| {
      ItemStack::of(ItemKind::SplashPotion, 1, c).with_potion(p, c)
    };
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, c);
    // Another splash potion lies in an earlier slot: the one in the hand
    // is thrown, not the first of its item.
    *player.inventory.slot_mut(0) = Some(splash(healing));
    player.inventory.selected = 3;
    *player.inventory.hand_mut(Hand::Main) = Some(splash(harming));
    let mut events = Vec::new();
    assert!(player.try_throw_potion(&mut events));
    assert_eq!(events.len(), 1);
    match &events[0] {
      PlayerEvent::PotionThrown {
        kind,
        stack,
        pos,
        velocity,
      } => {
        assert_eq!(*kind, ThrownKind::SplashPotion);
        assert_eq!(stack.potion, Some(harming));
        assert_eq!(stack.count, 1);
        assert_eq!(*pos, player.eye_pos());
        assert!((velocity.length() - PEARL_LAUNCH_SPEED).abs() < 1e-9);
      }
      other => panic!("a potion throw is expected, not {other:?}"),
    }
    assert!(player.inventory.hand(Hand::Main).is_none(), "used up");
    let kept = player.inventory.slot(0).expect("the other bottle stays");
    assert_eq!(kept.potion, Some(healing));
    // The hand is empty now, so nothing more is thrown.
    assert!(!player.try_throw_potion(&mut events));
  }

  #[test]
  fn r548_a_lingering_potion_is_thrown_and_creative_keeps_the_bottle() {
    let c = Content::get();
    let slow = potion(PotionBase::Slowness, PotionTier::Long);
    let bottle =
      ItemStack::of(ItemKind::LingeringPotion, 1, c).with_potion(slow, c);
    let mut player = Player::new(Vec3::ZERO, GameMode::Creative, c);
    *player.inventory.hand_mut(Hand::Main) = Some(bottle.clone());
    let mut events = Vec::new();
    assert!(player.try_throw_potion(&mut events));
    let thrown = matches!(
      &events[0],
      PlayerEvent::PotionThrown {
        kind: ThrownKind::LingeringPotion,
        stack,
        ..
      } if *stack == bottle
    );
    assert!(thrown, "the lingering potion leaves with its type");
    assert_eq!(player.inventory.hand(Hand::Main), Some(&bottle));
  }

  #[test]
  fn r548_a_drinkable_potion_and_a_snowball_are_not_thrown_here() {
    let c = Content::get();
    let mut player = Player::new(Vec3::ZERO, GameMode::Survival, c);
    let mut events = Vec::new();
    for kind in [ItemKind::Potion, ItemKind::Snowball, ItemKind::Stick] {
      *player.inventory.hand_mut(Hand::Main) =
        Some(ItemStack::of(kind, 1, c));
      assert!(!player.try_throw_potion(&mut events), "{kind:?}");
    }
    assert!(events.is_empty());
  }

  #[test]
  fn r548_a_bow_takes_the_first_arrow_in_slot_order_plain_or_tipped() {
    let c = Content::get();
    let mut w = floor_world();
    let mut p = archer();
    let poison = potion(PotionBase::Poison, PotionTier::Normal);
    // The selected slot 0 holds the bow, so slot 4 is the first arrow.
    *p.inventory.slot_mut(4) = Some(tipped(2, poison));
    *p.inventory.slot_mut(9) = Some(ItemStack::of(ItemKind::Arrow, 1, c));
    assert_eq!(p.arrow_slot(), Some(4));
    let first = shots(&full_draw(&mut p, &mut w));
    assert_eq!(first.len(), 1);
    let (pickup, arrow) = &first[0];
    assert!(*pickup, "a spent arrow can be picked up");
    let arrow = arrow.as_ref().expect("the tipped arrow is shot");
    assert_eq!(arrow, &tipped(1, poison), "one arrow with its potion");
    let tagged = c.tags.item_has(ItemTag::Arrows, arrow.item);
    assert!(tagged, "all arrows share the arrow tag (L2604)");
    assert_eq!(p.inventory.slot(4).map(|s| s.count), Some(1));
    // The second shot empties the tipped stack, the third is plain.
    let second = shots(&full_draw(&mut p, &mut w));
    assert!(second[0].1.is_some());
    assert!(p.inventory.slot(4).is_none(), "the tipped stack is spent");
    let third = shots(&full_draw(&mut p, &mut w));
    assert_eq!(third, vec![(true, None)], "a plain arrow follows");
    assert!(p.inventory.slot(9).is_none());
    // With no arrow left the bow is not drawn.
    assert!(shots(&full_draw(&mut p, &mut w)).is_empty());
  }

  #[test]
  fn r548_a_spectator_throws_no_potion_and_shoots_no_arrow() {
    let c = Content::get();
    let harming = potion(PotionBase::Harming, PotionTier::Normal);
    let bottle =
      ItemStack::of(ItemKind::SplashPotion, 1, c).with_potion(harming, c);
    let bow = ItemStack::of(ItemKind::Bow, 1, c);
    // The events of a press, a held button and its release with `held` in
    // the hand of a player in `mode`, and what the hand holds after them.
    let used = |held: &ItemStack, mode: GameMode| {
      let mut w = floor_world();
      let mut p = archer();
      p.set_game_mode(mode);
      *p.inventory.hand_mut(Hand::Main) = Some(held.clone());
      *p.inventory.slot_mut(4) = Some(tipped(2, harming));
      let events = full_draw(&mut p, &mut w);
      let thrown = events
        .iter()
        .any(|event| matches!(event, PlayerEvent::PotionThrown { .. }));
      let left = p.inventory.hand(Hand::Main).map(|stack| stack.item);
      (thrown, shots(&events).len(), left)
    };
    assert_eq!(used(&bottle, GameMode::Survival), (true, 0, None));
    let kept = (false, 0, Some(bottle.item));
    assert_eq!(used(&bottle, GameMode::Spectator), kept);
    let shot = (false, 1, Some(bow.item));
    assert_eq!(used(&bow, GameMode::Survival), shot);
    let kept = (false, 0, Some(bow.item));
    assert_eq!(used(&bow, GameMode::Spectator), kept);
  }

  #[test]
  fn r548_infinity_saves_plain_arrows_and_not_tipped_ones() {
    let c = Content::get();
    let mut w = floor_world();
    let mut p = archer();
    *p.inventory.hand_mut(Hand::Main) = Some(
      ItemStack::of(ItemKind::Bow, 1, c)
        .with_enchants(vec![(Enchantment::Infinity, 1)], c),
    );
    let weak = potion(PotionBase::Weakness, PotionTier::Normal);
    *p.inventory.slot_mut(5) = Some(tipped(1, weak));
    *p.inventory.slot_mut(6) = Some(ItemStack::of(ItemKind::Arrow, 1, c));
    let first = shots(&full_draw(&mut p, &mut w));
    assert_eq!(first, vec![(true, Some(tipped(1, weak)))]);
    assert!(p.inventory.slot(5).is_none(), "the tipped arrow is spent");
    let second = shots(&full_draw(&mut p, &mut w));
    assert_eq!(second, vec![(false, None)], "a free arrow of Infinity");
    assert_eq!(p.inventory.slot(6).map(|s| s.count), Some(1));
  }

  #[test]
  fn r548_creative_shoots_a_tipped_arrow_and_keeps_it() {
    let mut w = floor_world();
    let mut p = archer();
    p.set_game_mode(GameMode::Creative);
    let slow = potion(PotionBase::Slowness, PotionTier::Normal);
    *p.inventory.slot_mut(2) = Some(tipped(3, slow));
    let got = shots(&full_draw(&mut p, &mut w));
    assert_eq!(got, vec![(false, Some(tipped(1, slow)))]);
    assert_eq!(p.inventory.slot(2).map(|s| s.count), Some(3));
  }
}
