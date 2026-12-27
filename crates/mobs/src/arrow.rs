//! Arrow: a flying or stuck arrow (Spec 8.10.6, 10.6.1, 6.6.2).
//!
//! `tick` flies the arrow on the shared projectile body (R366, `projectile`
//! module), under `ARROW_RULES`. It returns what the arrow met this tick.
//! An entity struck is hurt by the store with `impact_damage`, and the
//! arrow is removed. A block hit sticks the arrow, and the store reports
//! the block to the world (`World::projectile_hit`). A stuck arrow stays
//! in its block and `tick` only counts it. The store removes a stuck arrow
//! once `expired` is true, and removes it when `try_pickup` returns true.
//!
//! The arrow point is the centre of its box. The player's bow gives an
//! arrow its Power (R335), its Punch, which adds to the push of a hit
//! (R546), and its Flame, which is the `burning` flag (R553). Power and
//! Punch are not saved, so a reloaded arrow has neither (APPROX).
//! Piercing does not change the arrow (R335 gap).
//! A tipped arrow carries its item as `tip`, and the store gives the
//! potion's effects to the living thing it hurts (potion spec, Forms;
//! R548). The Breeze deflection is absent, since it is not in v1 (R98).
//! Spec 6.6.2 says arrows vanish 1200 ticks after spawning, while 8.10.6
//! says 1200 ticks after landing; we follow 8.10.6 (R99).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, Content, Enchantment, ItemKind};
use haiku_core::{Aabb, BlockPos, EntityId, Rng};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams, GameMode, Player};
use haiku_world::World;

use crate::item_entity::{is_tangible, kind_at};
use crate::projectile::{fly, Ballistics, FlightStep};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Gravity per tick, in blocks per tick squared (L3838).
const GRAVITY: f64 = 0.05;

/// Drag per tick in air (L3838).
const AIR_DRAG: f64 = 0.99;

/// Drag per tick in water (L3838, L4757).
const WATER_DRAG: f64 = 0.6;

/// Ticks a stuck arrow stays after it lands (L3838).
pub const STUCK_LIFE: u32 = 1_200;

/// Ticks a stuck tipped arrow keeps its potion (L3838; R548). APPROX: the
/// line says only "lifetime 600 ticks of exposed potion decay", which is
/// read as the time the potion lasts on an arrow that lies stuck.
const TIP_LIFE: u32 = 600;

/// The flight rules of an arrow (L3838, L2211; R366). An arrow is
/// pickup-style, so a target it hits stays powered for 20 ticks (L2211).
pub(crate) const ARROW_RULES: Ballistics = Ballistics {
  gravity: GRAVITY,
  air_drag: AIR_DRAG,
  water_drag: WATER_DRAG,
  pickup_style: true,
  stuck_life: STUCK_LIFE,
};

/// Base damage per unit of speed (L2604).
pub const BASE_DAMAGE: f64 = 2.0;

/// Ticks a creature stays alight after a flaming arrow hits (L4755).
pub const FLAME_TICKS: i32 = 100;

/// Width and height of the arrow box, in blocks (R97).
pub(crate) const ARROW_SIZE: f64 = 0.5;

/// Eye height of the arrow, in blocks (R97).
const ARROW_EYE: f64 = 0.25;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// An arrow shot by a player or a creature.
///
/// `pickup` is true when a player may collect the arrow after it lands.
/// `burning` is set by a flaming shot or by passing through fire.
///
/// It is no longer `Copy` since R548, as a tipped arrow carries its item.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Arrow {
  /// The entity that shot the arrow, if it still counts.
  pub owner: Option<EntityId>,
  /// Whether the owner is the player.
  pub owner_is_player: bool,
  /// Whether the arrow is a critical hit (L4754).
  pub critical: bool,
  /// The block the arrow is stuck in, once it lands (L3838).
  pub stuck: Option<BlockPos>,
  /// Ticks since the arrow stuck (L3838).
  pub stuck_ticks: u32,
  /// Whether a player may pick the arrow up after it lands.
  pub pickup: bool,
  /// Whether the arrow sets its victim alight (L4755).
  pub burning: bool,
  /// The Power level the shot carries, 0 for none (L4854, R335).
  pub power: u8,
  /// The Punch level the shot carries, 0 for none (L4742, L4855; R546).
  /// Runtime only, like `rolled_damage`: the save does not hold it, so a
  /// reloaded arrow pushes with the plain hurt (APPROX).
  pub punch: u8,
  /// The damage a skeleton rolled for this arrow at its shot, in whole
  /// points (Spec 6.3), or None for the speed rule. Runtime only: the
  /// save does not hold it, so a reloaded arrow takes the speed rule.
  pub rolled_damage: Option<u8>,
  /// The Tipped Arrow this arrow was shot as, a stack of one that holds
  /// its potion, or None for a plain arrow (potion spec, Forms; R548).
  /// It is what the arrow gives to what it hurts and what a player picks
  /// up again. It is gone once the arrow has been stuck for `TIP_LIFE`
  /// ticks. Saved from R548, in a record of its own tag.
  pub tip: Option<ItemStack>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Arrow {
  /// A flying arrow with the given origin and flags.
  pub fn new(
    owner: Option<EntityId>,
    owner_is_player: bool,
    critical: bool,
    pickup: bool,
    burning: bool,
  ) -> Arrow {
    Arrow {
      owner,
      owner_is_player,
      critical,
      stuck: None,
      stuck_ticks: 0,
      pickup,
      burning,
      power: 0,
      punch: 0,
      rolled_damage: None,
      tip: None,
    }
  }

  /// The arrow as the Tipped Arrow `stack`, of which it carries one
  /// (potion spec, Forms; R548). What it hurts takes the effects of the
  /// stack's potion at one eighth of their time (`Dose::arrow`).
  ///
  /// # Panics
  ///
  /// When `stack` holds no potion type, which no tipped arrow lacks.
  pub fn with_tip(mut self, stack: ItemStack) -> Arrow {
    self.set_tip(stack);
    self
  }

  /// Makes this arrow the Tipped Arrow `stack`, as `with_tip` does, in
  /// place (R548).
  ///
  /// # Panics
  ///
  /// When `stack` holds no potion type, which no tipped arrow lacks.
  pub fn set_tip(&mut self, stack: ItemStack) {
    assert!(
      stack.potion.is_some(),
      "a tipped arrow carries a stack with a potion type (R548)"
    );
    self.tip = Some(ItemStack { count: 1, ..stack });
  }

  /// The arrow with the Punch level `level` (L4742, L4855; R546). Each
  /// level adds half a block per tick to the push of a hit.
  ///
  /// # Panics
  ///
  /// When `level` is above the maximum of Punch, 2 (L4855).
  pub fn with_punch(mut self, level: u8) -> Arrow {
    let max = Enchantment::Punch.max_level();
    assert!(level <= max, "Punch has levels 1 to {max}, not {level}");
    self.punch = level;
    self
  }

  /// The arrow with the Power level `level` (L4854, R335). A bow passes
  /// its Power on the shot; level 0 is no Power.
  ///
  /// # Panics
  ///
  /// When `level` is above the maximum of Power, 5 (L4854).
  pub fn with_power(mut self, level: u8) -> Arrow {
    let max = Enchantment::Power.max_level();
    assert!(level <= max, "Power has levels 1 to {max}, not {level}");
    self.power = level;
    self
  }

  /// The arrow whose hit deals `points`, rolled at the shot (Spec 6.3).
  pub fn with_rolled_damage(mut self, points: u8) -> Arrow {
    self.rolled_damage = Some(points);
    self
  }

  /// The body parameters of an arrow (L3838, R97).
  pub fn body_params() -> BodyParams {
    BodyParams {
      width: ARROW_SIZE,
      height: ARROW_SIZE,
      eye_height: ARROW_EYE,
      gravity: GRAVITY,
      step_height: 0.0,
      fall_immune: true,
      fire_immune: false,
    }
  }

  /// The damage of a hit at the arrow's current speed (L2604, L4753).
  ///
  /// It is the speed in blocks per tick times the base damage, 2 plus
  /// the Power points (L4753, L4854), rounded up. A critical arrow adds
  /// a whole number from 0 up to, but not including, `damage / 2 + 2`
  /// (L4754). An arrow with a rolled damage deals exactly that, whatever
  /// its speed (Spec 6.3).
  pub fn impact_damage(&self, body: &Body, rng: &mut Rng) -> f32 {
    if let Some(points) = self.rolled_damage {
      return f32::from(points);
    }
    let base_points = BASE_DAMAGE
      + f64::from(Enchantment::power_points(self.power));
    let base = (body.velocity.length() * base_points).ceil();
    let total = if self.critical {
      let spread = ((base / 2.0) + 2.0).ceil() as u32;
      base + f64::from(rng.below(spread))
    } else {
      base
    };
    total as f32
  }

  /// Whether a stuck arrow has outlived its life and must be removed
  /// (L3838; the life is `ARROW_RULES.stuck_life`, R366).
  pub fn expired(&self) -> bool {
    self.stuck.is_some() && self.stuck_ticks > ARROW_RULES.stuck_life
  }

  /// Flies the arrow by one tick and reports what it met (R366).
  ///
  /// `targets` lists the boxes of entities that can be hit, with their
  /// ids. The owner is never hit. A struck entity returns `Struck`, and
  /// the arrow must then be removed by the store after the hit. A block
  /// hit sticks the arrow at the hit point and returns `Blocked`, and the
  /// store then reports the block to the world. A stuck arrow only counts
  /// its time, loses its potion after `TIP_LIFE` ticks (R548), and
  /// returns `Flying`. Otherwise the arrow moves, drags
  /// (L3838, L4757), and falls (L3838).
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
    targets: &[(EntityId, Aabb)],
  ) -> FlightStep {
    if self.stuck.is_some() {
      self.stuck_ticks += 1;
      if self.stuck_ticks >= TIP_LIFE {
        // The potion has decayed, and a plain arrow is left (L3838).
        self.tip = None;
      }
      // A stuck arrow rests where it hit. Without this the place it was
      // drawn at kept sliding from its last place in the air to the hit
      // point on every tick, so stuck arrows seemed to float (R510).
      body.prev_pos = body.pos;
      return FlightStep::Flying;
    }
    body.update_fluids(w);
    let cell = BlockPos::containing(body.aabb().center());
    if matches!(kind_at(w, cell), Some(BlockKind::Fire)) {
      self.burning = true;
    }
    let step = fly(body, w, &ARROW_RULES, self.owner, targets);
    if let FlightStep::Blocked(hit) = step {
      self.stuck = Some(hit.pos);
      self.stuck_ticks = 0;
    }
    step
  }

  /// Gives the arrow to a player who touches it, and returns true when
  /// the arrow is then removed.
  ///
  /// Only a stuck arrow with `pickup` set can be taken, and not by a
  /// spectator (L4177; R572). A creative
  /// player takes it without gaining an arrow. Otherwise the arrow item
  /// goes to the inventory, and the arrow stays when none fits. A tipped
  /// arrow comes back as the Tipped Arrow it was shot as, as long as its
  /// potion has not decayed (R548).
  pub(crate) fn try_pickup(
    &self,
    body: &Body,
    player: &mut Player,
    c: &Content,
  ) -> bool {
    if !self.pickup || self.stuck.is_none() || !is_tangible(player) {
      return false;
    }
    if !body.aabb().intersects(&player.body.aabb()) {
      return false;
    }
    if matches!(player.game_mode, GameMode::Creative) {
      return true;
    }
    let stack = match &self.tip {
      Some(tip) => tip.clone(),
      None => ItemStack::of(ItemKind::Arrow, 1, c),
    };
    player.inventory.insert(stack, c).is_none()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{
    Content, CustomPotion, ItemKind, PotionBase, PotionEffect, PotionTier,
    PotionType, StatusEffect,
  };
  use haiku_core::{BlockPos, EntityId, Rng, Vec3};
  use haiku_items::ItemStack;
  use haiku_player::{Body, GameMode, Player};
  use haiku_world::World;

  use super::{Arrow, ARROW_RULES, TIP_LIFE};

  #[test]
  fn r366_an_arrow_flies_on_the_spec_rules() {
    // [L3838]: gravity 0.05, drag 0.99 in air and 0.6 in water.
    assert_eq!(ARROW_RULES.gravity, 0.05);
    assert_eq!(ARROW_RULES.air_drag, 0.99);
    assert_eq!(ARROW_RULES.water_drag, 0.6);
    assert_eq!(ARROW_RULES.stuck_life, 1_200);
    // [L2211]: an arrow holds a target for the pickup-style 20 ticks.
    // The flag is a compile-time constant, so it is checked at compile
    // time; a false flag stops the build rather than the test.
    const { assert!(ARROW_RULES.pickup_style, "an arrow is pickup-style") };
  }

  fn moving(speed: f64) -> Body {
    let mut body = Body::new(Vec3::ZERO, Arrow::body_params());
    body.velocity = Vec3::new(speed, 0.0, 0.0);
    body
  }

  #[test]
  fn plain_hit_is_speed_times_two_rounded_up() {
    let arrow = Arrow::new(None, false, false, false, false);
    let mut rng = Rng::new(3);
    let dmg = arrow.impact_damage(&moving(3.0), &mut rng);
    assert_eq!(dmg, 6.0);
  }

  #[test]
  fn r335_power_adds_to_the_base_before_the_speed_multiplies_it() {
    // [L4753]: Power V at speed 3 is (2 + 3) times 3, i.e. 15.
    let arrow = Arrow::new(None, false, false, false, false).with_power(5);
    let mut rng = Rng::new(3);
    assert_eq!(arrow.impact_damage(&moving(3.0), &mut rng), 15.0);
    // Power I adds 1: (2 + 1) times 3 is 9.
    let one = Arrow::new(None, false, false, false, false).with_power(1);
    assert_eq!(one.impact_damage(&moving(3.0), &mut rng), 9.0);
  }

  #[test]
  #[should_panic(expected = "Power has levels 1 to 5, not 6")]
  fn r335_a_power_above_five_is_refused() {
    Arrow::new(None, false, false, false, false).with_power(6);
  }

  #[test]
  fn spec_6_3_a_rolled_damage_is_the_hit_whatever_the_speed() {
    let arrow =
      Arrow::new(None, false, false, false, false).with_rolled_damage(5);
    let mut rng = Rng::new(4);
    assert_eq!(arrow.impact_damage(&moving(0.1), &mut rng), 5.0);
    assert_eq!(arrow.impact_damage(&moving(3.0), &mut rng), 5.0);
    assert_eq!(arrow.rolled_damage, Some(5));
  }

  #[test]
  fn critical_hit_adds_less_than_the_spread() {
    let arrow = Arrow::new(None, false, true, false, false);
    let mut rng = Rng::new(9);
    for _ in 0..200 {
      let dmg = arrow.impact_damage(&moving(3.0), &mut rng);
      assert!((6.0..11.0).contains(&dmg));
    }
  }

  #[test]
  fn r572_a_spectator_takes_no_stuck_arrow() {
    // L4177: a spectator "cannot interact with blocks or items".
    let c = haiku_content::Content::get();
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let mut arrow = Arrow::new(None, true, false, true, false);
    arrow.stuck = Some(haiku_core::BlockPos::new(0, 63, 0));
    let body = Body::new(feet, Arrow::body_params());
    let taken_in = |mode: haiku_player::GameMode| {
      let mut player = haiku_player::Player::new(feet, mode, c);
      arrow.try_pickup(&body, &mut player, c)
    };
    assert!(!taken_in(haiku_player::GameMode::Spectator));
    assert!(taken_in(haiku_player::GameMode::Survival));
    assert!(taken_in(haiku_player::GameMode::Creative));
  }

  #[test]
  fn stuck_arrow_expires_after_its_life() {
    let mut arrow = Arrow::new(None, false, false, false, false);
    arrow.stuck = Some(haiku_core::BlockPos::new(0, 0, 0));
    arrow.stuck_ticks = 1_201;
    assert!(arrow.expired());
    arrow.stuck_ticks = 1_200;
    assert!(!arrow.expired());
  }

  /// `count` Tipped Arrows of Poison.
  fn poison_arrows(count: u8) -> ItemStack {
    let c = Content::get();
    let poison = PotionType::new(PotionBase::Poison, PotionTier::Normal);
    ItemStack::of(ItemKind::TippedArrow, count, c).with_potion(poison, c)
  }

  /// An arrow of the player's that sticks in the floor at the origin
  /// column, with its body, and a survival player who stands on it.
  fn stuck_under_a_player(arrow: Arrow) -> (Arrow, Body, Player) {
    let feet = Vec3::new(0.5, 64.0, 0.5);
    let mut arrow = arrow;
    arrow.stuck = Some(BlockPos::new(0, 63, 0));
    let body = Body::new(feet, Arrow::body_params());
    let player = Player::new(feet, GameMode::Survival, Content::get());
    (arrow, body, player)
  }

  #[test]
  fn r548_a_tipped_arrow_carries_one_arrow_of_its_stack() {
    let plain = Arrow::new(None, false, false, true, false);
    assert_eq!(plain.tip, None);
    let tipped = plain.with_tip(poison_arrows(5));
    assert_eq!(tipped.tip, Some(poison_arrows(1)));
  }

  #[test]
  fn r548_a_stuck_tipped_arrow_is_picked_up_as_the_same_tipped_arrow() {
    let c = Content::get();
    // A named arrow with an extra effect: all of it comes back.
    let extra = CustomPotion {
      color: None,
      effects: vec![PotionEffect {
        effect: StatusEffect::Slowness,
        amplifier: 0,
        ticks: 200,
      }],
    };
    let mut item = poison_arrows(1).with_custom_potion(extra, c);
    item.name = Some("Sting".to_string());
    let owner = Some(EntityId::PLAYER);
    let shot =
      Arrow::new(owner, true, false, true, false).with_tip(item.clone());
    let (arrow, body, mut player) = stuck_under_a_player(shot);
    assert!(arrow.try_pickup(&body, &mut player, c), "it is taken");
    assert_eq!(player.inventory.slot(0), Some(&item));
    let plain = c.items.id(ItemKind::Arrow);
    assert_eq!(player.inventory.count(plain), 0, "no plain arrow");
  }

  #[test]
  fn r548_a_stuck_tipped_arrow_loses_its_potion_after_600_ticks() {
    let c = Content::get();
    let world = World::new(0, Rng::new(0), c);
    assert_eq!(TIP_LIFE, 600, "L3838");
    let owner = Some(EntityId::PLAYER);
    let shot =
      Arrow::new(owner, true, false, true, false).with_tip(poison_arrows(1));
    let (mut arrow, mut body, mut player) = stuck_under_a_player(shot);
    for _ in 0..599 {
      arrow.tick(&mut body, &world, &[]);
    }
    assert_eq!(arrow.tip, Some(poison_arrows(1)), "kept for 599 ticks");
    arrow.tick(&mut body, &world, &[]);
    assert_eq!(arrow.tip, None, "the potion has decayed");
    // A plain arrow is left, which the player picks up as one.
    assert!(arrow.try_pickup(&body, &mut player, c));
    assert_eq!(player.inventory.count(c.items.id(ItemKind::Arrow)), 1);
  }

  #[test]
  fn r548_a_plain_arrow_is_still_picked_up_as_an_arrow() {
    let c = Content::get();
    let owner = Some(EntityId::PLAYER);
    let shot = Arrow::new(owner, true, false, true, false);
    let (arrow, body, mut player) = stuck_under_a_player(shot);
    assert!(arrow.try_pickup(&body, &mut player, c));
    assert_eq!(player.inventory.count(c.items.id(ItemKind::Arrow)), 1);
    // A flying tipped arrow is not taken.
    let flying =
      Arrow::new(owner, true, false, true, false).with_tip(poison_arrows(1));
    assert!(!flying.try_pickup(&body, &mut player, c));
  }
}
