//! Guard: the shield of the player while he uses it: how far it is raised,
//! the jolt of a hit that it stopped, the ticks for which it stays down,
//! and what is heard of it (Spec 6.4, 10.5; R650).
//!
//! The rules read two counts of it: the cooldown that an axe puts on every
//! shield, and the rest of a shield whose holder strikes. How far it is
//! raised is for the picture alone: a shield stops hits from the fifth tick
//! of its use on (L4747), and is seen up from the third.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{DamageSource, ItemUse};
use haiku_core::Rng;
use haiku_items::Hand;
use haiku_world::World;

use crate::guard_cue::GuardCue;
use crate::hurt_outcome::HurtOutcome;
use crate::player::Player;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks for which no shield can be raised after an axe has struck one:
/// 5 seconds (L2546, L4747).
pub(crate) const SHIELD_COOLDOWN_TICKS: u32 = 100;

/// The ticks in which the picture of a shield rises, and in which it sinks
/// (APPROX, R650).
const RAISE_TICKS: u32 = 3;

/// The ticks for which a shield stays down after the attack button was last
/// down. It has sunk by then, and rises by itself while the use button is
/// held (APPROX, R650).
const REST_TICKS: u32 = 3;

/// The ticks of the jolt of a hit that a shield stops: one in which it
/// gives way, and the others in which it comes back (APPROX, R650).
const JOLT_TICKS: u32 = 4;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The state of the player's shield beyond its use (`Player::using`).
/// Nothing of it is saved: a shield that an axe has struck can be raised
/// again after a load (R650).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Guard {
  /// The hand of the shield that is up, or that was up last.
  hand: Option<Hand>,
  /// How many of the `RAISE_TICKS` steps the shield was up in the last tick,
  /// and is now.
  raised: (u32, u32),
  /// The ticks since the hit that jolts the shield, while it does.
  jolt: Option<u32>,
  /// The ticks for which the shield still stays down for a blow.
  rest: u32,
  /// The ticks for which no shield can be raised.
  cooldown: u32,
  /// What is to be heard of the shield since the game last asked.
  cue: Option<GuardCue>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Guard {
  /// How far the shield in `hand` is raised at `partial` of the way to the
  /// next tick: 0 at rest and 1 before the body. It moves evenly.
  pub fn share(&self, hand: Hand, partial: f32) -> f64 {
    if self.hand != Some(hand) {
      return 0.0;
    }
    let (before, now) = self.raised;
    let (before, now) = (f64::from(before), f64::from(now));
    (before + (now - before) * f64::from(partial)) / f64::from(RAISE_TICKS)
  }

  /// How far a hit that the shield in `hand` stopped throws it back at
  /// `partial` of the way to the next tick, from 0 to 1.
  pub fn jolt(&self, hand: Hand, partial: f32) -> f64 {
    let Some(ticks) = self.jolt.filter(|_| self.hand == Some(hand)) else {
      return 0.0;
    };
    let gone = f64::from(ticks) + f64::from(partial);
    if gone < 1.0 {
      return gone;
    }
    let whole = f64::from(JOLT_TICKS);
    ((whole - gone) / (whole - 1.0)).max(0.0)
  }

  /// The ticks for which no shield can be raised (L2546).
  pub(crate) fn cooldown(&self) -> u32 {
    self.cooldown
  }

  /// Whether the shield stays down for the blow of its holder.
  pub(crate) fn rests(&self) -> bool {
    self.rest > 0
  }

  /// Has the shield stay down for `REST_TICKS` ticks, this one included.
  pub(crate) fn rest(&mut self) {
    self.rest = REST_TICKS;
  }

  /// Runs the counts of the rules by one tick.
  pub(crate) fn count_down(&mut self) {
    self.rest = self.rest.saturating_sub(1);
    self.cooldown = self.cooldown.saturating_sub(1);
  }

  /// Notes that the shield has stopped a hit: it jolts and is heard.
  pub(crate) fn stop(&mut self) {
    self.jolt = Some(0);
    self.note(GuardCue::Stopped);
  }

  /// Notes that the shield broke or was put out of use, which is heard in
  /// place of the hit that did it (APPROX, R650).
  pub(crate) fn give_way(&mut self) {
    self.note(GuardCue::Broke);
  }

  /// Keeps `cue` to be heard, unless a louder one is there.
  fn note(&mut self, cue: GuardCue) {
    self.cue = self.cue.max(Some(cue));
  }

  /// Moves the picture by one tick: up when the shield in the hand `up` is
  /// raised, and down for `None`. The shield of the other hand rises from
  /// below.
  fn ease(&mut self, up: Option<Hand>) {
    if up.is_some() && up != self.hand {
      self.hand = up;
      self.raised = (0, 0);
      self.jolt = None;
    }
    let now = self.raised.1;
    let next = if up.is_some() {
      (now + 1).min(RAISE_TICKS)
    } else {
      now.saturating_sub(1)
    };
    self.raised = (now, next);
    self.jolt = self.jolt.map(|t| t + 1).filter(|t| *t < JOLT_TICKS);
  }
}

impl Player {
  /// How the player holds his shield, for the pictures of it (R650).
  pub fn guard(&self) -> &Guard {
    &self.guard
  }

  /// What is to be heard of the shield since the last call, or `None`
  /// (R650).
  pub fn take_guard_cue(&mut self) -> Option<GuardCue> {
    self.guard.cue.take()
  }

  /// Takes the blow `src` of `amount` points, as `hurt` does. When a raised
  /// shield stops it and the weapon `disables` shields, as an axe does
  /// (`ToolKind::disables_shield`), the shield sinks, and none can be raised
  /// for 100 ticks (L2546, L4747; R650).
  ///
  /// A creature's blow comes here, and the swing of a player would, with
  /// the source, the damage and `MeleeHit::disables_shield` of his hit.
  ///
  /// # Panics
  ///
  /// As for `hurt`.
  pub fn take_blow(
    &mut self,
    src: &DamageSource,
    amount: f32,
    disables: bool,
    world: &mut World,
    rng: &mut Rng,
  ) -> HurtOutcome {
    let outcome = self.hurt(src, amount, world, rng);
    if outcome.blocked && disables {
      self.guard.cooldown = SHIELD_COOLDOWN_TICKS;
      self.guard.give_way();
      self.lower_shield();
    }
    outcome
  }

  /// Ends the use of a raised shield, and no other use.
  pub(crate) fn lower_shield(&mut self) {
    self.using = self.using.filter(|u| u.kind != ItemUse::Block);
  }

  /// Lets the picture of the shield follow the tick that has just run.
  pub(crate) fn ease_guard(&mut self) {
    let up = self.using.filter(|u| u.kind == ItemUse::Block);
    self.guard.ease(up.map(|u| u.hand));
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    BlockKind, Content, DamageType, FoodKind, ItemKind, RockKind, ToolKind,
    ToolMaterial,
  };
  use haiku_core::{BlockPos, ChunkPos, DimensionHeights, Vec3};
  use haiku_items::{BlockEntities, ItemStack};
  use haiku_world::{Chunk, SetBlockFlags};

  use super::*;
  use crate::game_mode::GameMode;
  use crate::player_input::PlayerInput;
  use crate::player_tick_context::PlayerTickContext;

  /// A loaded chunk with a stone floor whose top is at y 1.
  fn floor() -> World {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let chunk = Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    w.insert_chunk(chunk);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..16 {
        w.set_block(BlockPos::new(x, 0, z), stone, SetBlockFlags::RAW)
          .expect("the cell lies in the loaded chunk");
      }
    }
    w
  }

  /// A survival player on the floor who looks along +z, with an iron sword
  /// in the main hand and a shield in the off hand.
  fn guard() -> Player {
    let c = Content::get();
    let feet = Vec3::new(8.5, 1.0, 8.5);
    let mut p = Player::new(feet, GameMode::Survival, c);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    *p.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(sword, 1, c));
    *p.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, c));
    p
  }

  /// Runs one tick of `p` with `input`.
  fn tick(p: &mut Player, w: &mut World, input: &PlayerInput) {
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    p.tick(input, &mut ctx);
  }

  /// The input of the tick that presses the use button.
  fn press() -> PlayerInput {
    PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    }
  }

  /// The input of a tick in which it stays down.
  fn hold() -> PlayerInput {
    PlayerInput {
      use_held: true,
      ..PlayerInput::default()
    }
  }

  /// Raises the shield of `p` for `ticks` ticks after the press.
  fn raise(p: &mut Player, w: &mut World, ticks: usize) {
    tick(p, w, &press());
    for _ in 0..ticks {
      tick(p, w, &hold());
    }
  }

  /// A creature's blow of 4 points from a block before `p`, or from a block
  /// behind it, with an axe when `axe` is set.
  fn blow(p: &mut Player, w: &mut World, ahead: bool, axe: bool) -> bool {
    let to = Vec3::from_angles(p.body.yaw, 0.0);
    let side = if ahead { 1.0 } else { -1.0 };
    let from = p.body.pos + to * side;
    let src = DamageSource::new(DamageType::MobAttack).at(from);
    p.take_blow(&src, 4.0, axe, w, &mut Rng::new(0)).blocked
  }

  #[test]
  fn r650_a_shield_rises_and_sinks_evenly_in_three_ticks() {
    let mut w = floor();
    let mut p = guard();
    let mut seen = Vec::new();
    let mut run = |p: &mut Player, input: &PlayerInput| {
      tick(p, &mut w, input);
      let share = |partial: f32| p.guard().share(Hand::Off, partial);
      seen.push((share(0.0), share(1.0)));
      assert_eq!(p.guard().share(Hand::Main, 1.0), 0.0, "the other hand");
    };
    run(&mut p, &press());
    for _ in 0..3 {
      run(&mut p, &hold());
    }
    for _ in 0..4 {
      run(&mut p, &PlayerInput::default());
    }
    let steps = [0.0, 1.0, 2.0, 3.0, 3.0, 2.0, 1.0, 0.0, 0.0];
    for (at, (before, now)) in seen.into_iter().enumerate() {
      assert!((before - steps[at] / 3.0).abs() < 1e-12, "tick {at}");
      assert!((now - steps[at + 1] / 3.0).abs() < 1e-12, "tick {at}");
    }
  }

  #[test]
  fn r650_it_stops_a_blow_from_the_fifth_tick_and_from_before_him_only() {
    // [L4747]: 5 ticks after the raising, within 90 degrees of the look.
    let mut w = floor();
    let mut early = guard();
    raise(&mut early, &mut w, 4);
    assert!(!blow(&mut early, &mut w, true, false), "too early");
    let mut p = guard();
    raise(&mut p, &mut w, 5);
    assert!(blow(&mut p, &mut w, true, false));
    assert_eq!(p.health, 20.0);
    assert_eq!(p.body.velocity.z, 0.0, "he is not pushed");
    assert_eq!(p.take_guard_cue(), Some(GuardCue::Stopped));
    assert_eq!(p.take_guard_cue(), None, "it is told once");
    assert!(!blow(&mut p, &mut w, false, false), "from behind");
    assert!(p.health < 20.0);
    assert_eq!(p.take_guard_cue(), None);
  }

  #[test]
  fn r650_the_jolt_of_a_stopped_hit_comes_and_goes_in_four_ticks() {
    let mut g = Guard::default();
    g.ease(Some(Hand::Off));
    g.stop();
    assert_eq!(g.jolt(Hand::Off, 0.0), 0.0);
    assert_eq!(g.jolt(Hand::Off, 0.5), 0.5);
    assert_eq!(g.jolt(Hand::Main, 0.5), 0.0, "the other hand is still");
    let mut last = 1.0;
    for _ in 0..3 {
      g.ease(Some(Hand::Off));
      assert!((g.jolt(Hand::Off, 0.0) - last).abs() < 1e-12);
      last -= 1.0 / 3.0;
    }
    g.ease(Some(Hand::Off));
    assert_eq!(g.jolt(Hand::Off, 0.0), 0.0, "it is over");
  }

  #[test]
  fn r650_an_axe_lowers_the_shield_for_a_hundred_ticks() {
    // [L2546], [L4747]: 5 seconds, and the sound of a break.
    let mut w = floor();
    let mut p = guard();
    raise(&mut p, &mut w, 5);
    assert!(!blow(&mut p, &mut w, false, true), "from behind");
    assert_eq!(p.cooldown_share(ItemKind::Shield), 0.0, "it struck him");
    assert!(blow(&mut p, &mut w, true, true), "the shield stops the axe");
    assert!(p.using.is_none(), "it sinks");
    assert_eq!(p.take_guard_cue(), Some(GuardCue::Broke));
    assert_eq!(p.cooldown_share(ItemKind::Shield), 1.0);
    assert!(p.inventory.hand(Hand::Off).is_some(), "he still has it");
    for _ in 0..50 {
      tick(&mut p, &mut w, &hold());
    }
    assert_eq!(p.cooldown_share(ItemKind::Shield), 0.5);
    assert_eq!(p.cooldown_share(ItemKind::Bow), 0.0, "shields alone");
    for _ in 50..99 {
      tick(&mut p, &mut w, &hold());
      assert!(p.using.is_none(), "it cannot be raised");
    }
    tick(&mut p, &mut w, &hold());
    assert!(p.using.is_some(), "the held button raises it again");
  }

  #[test]
  fn r650_a_blow_of_his_own_lowers_the_shield_and_it_rises_again() {
    let mut w = floor();
    let mut p = guard();
    raise(&mut p, &mut w, 5);
    let strike = PlayerInput {
      attack: true,
      mine: true,
      ..hold()
    };
    tick(&mut p, &mut w, &strike);
    assert!(p.using.is_none(), "it sinks for the blow");
    assert!(!blow(&mut p, &mut w, true, false), "and stops nothing");
    for _ in 0..2 {
      tick(&mut p, &mut w, &hold());
      assert!(p.using.is_none());
    }
    assert_eq!(p.guard().share(Hand::Off, 1.0), 0.0, "it is down");
    tick(&mut p, &mut w, &hold());
    let using = p.using.expect("it rises by itself");
    assert_eq!((using.hand, using.ticks), (Hand::Off, 0));
  }

  #[test]
  fn r650_another_item_in_the_main_hand_leaves_the_shield_up() {
    let mut w = floor();
    let mut p = guard();
    raise(&mut p, &mut w, 5);
    let next = PlayerInput {
      hotbar: Some(3),
      ..hold()
    };
    tick(&mut p, &mut w, &next);
    assert_eq!(p.using.map(|u| u.ticks), Some(6), "it never sank");
    // Swapping the hands takes the shield into the main hand, where the
    // held button raises it anew.
    let swap = PlayerInput {
      swap_hands: true,
      ..hold()
    };
    tick(&mut p, &mut w, &swap);
    let using = p.using.map(|u| (u.hand, u.ticks));
    assert_eq!(using, Some((Hand::Main, 0)));
  }

  #[test]
  fn r650_a_meal_comes_before_the_shield_and_sneaking_raises_none() {
    let c = Content::get();
    let mut w = floor();
    let mut p = guard();
    p.food.level = 10;
    let bread = ItemKind::Food(FoodKind::Bread);
    *p.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(bread, 2, c));
    tick(&mut p, &mut w, &press());
    assert_eq!(p.using.map(|u| u.kind), Some(ItemUse::Eat));
    let mut full = guard();
    *full.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(bread, 2, c));
    tick(&mut full, &mut w, &press());
    let kind = full.using.map(|u| u.kind);
    assert_eq!(kind, Some(ItemUse::Block), "he cannot eat");
    let mut low = guard();
    let sneak = PlayerInput {
      sneak: true,
      ..PlayerInput::default()
    };
    tick(&mut low, &mut w, &sneak);
    assert!(low.using.is_none());
  }

  #[test]
  fn r650_a_shield_that_breaks_is_heard_and_gone() {
    let c = Content::get();
    let mut w = floor();
    let mut p = guard();
    let mut worn = ItemStack::of(ItemKind::Shield, 1, c);
    worn.damage = 334;
    *p.inventory.hand_mut(Hand::Off) = Some(worn);
    raise(&mut p, &mut w, 5);
    // [L4747]: 4 points cost 5 of the 2 that are left of 336.
    assert!(blow(&mut p, &mut w, true, false), "its last hit is stopped");
    assert!(p.inventory.hand(Hand::Off).is_none());
    assert_eq!(p.take_guard_cue(), Some(GuardCue::Broke));
  }

  #[test]
  fn r650_a_shield_taken_out_of_the_hand_stops_nothing() {
    let mut w = floor();
    let mut p = guard();
    raise(&mut p, &mut w, 5);
    *p.inventory.hand_mut(Hand::Off) = None;
    assert!(!blow(&mut p, &mut w, true, false));
    assert!(p.health < 20.0);
  }
}
