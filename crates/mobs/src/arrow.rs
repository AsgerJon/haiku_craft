//! Arrow: a flying or stuck arrow (Spec 8.10.6, 10.6.1, 6.6.2).
//!
//! `tick` flies the arrow on the shared projectile body (R366, `projectile`
//! module), under `ARROW_RULES`. It returns what the arrow met this tick.
//! An entity struck is hurt by the store with `impact_damage`, and the
//! arrow is removed, unless a raised shield stops it, off which it bounces
//! (R650). A block hit sticks the arrow, and the store reports
//! the block to the world (`World::projectile_hit`). A stuck arrow stays
//! in its block and `tick` only counts it. The store removes a stuck arrow
//! once `expired` is true, and removes it when `try_pickup` returns true.
//! When the block is gone the arrow falls, and hurts nobody on the way
//! (bow document, 10; R690).
//!
//! The arrow of a creature (`Arrow::base`, R690) goes by the owner's
//! document on the skeleton's bow: it has the damage number that was rolled
//! at its shot, bodies count as 0.3 blocks larger for it, its Punch throws
//! farther, rain and water put out its fire, and it is saved as a whole
//! (`TAG_MOB_ARROW` of entity.rs). None of that is so for the player's,
//! whose bow is not in that document.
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

use haiku_content::{BlockKind, Content, Enchantment, ItemKind, ShapeId};
use haiku_core::{Aabb, BlockPos, EntityId, Rng, Vec3};
use haiku_items::ItemStack;
use haiku_player::{Body, BodyParams, GameMode, Player};
use haiku_world::World;

use crate::item_entity::{is_tangible, kind_at};
use crate::knockback::PUNCH_PER_LEVEL;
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
  margin: 0.0,
};

/// How much larger a body counts on every side for the arrow of a creature,
/// in blocks (bow document, 7).
const SHOT_MARGIN: f64 = 0.3;

/// The flight rules of an arrow that a creature shot (bow document, 7;
/// R690).
pub(crate) const SHOT_RULES: Ballistics = Ballistics {
  margin: SHOT_MARGIN,
  ..ARROW_RULES
};

/// What each level of Punch adds to the push of a creature's arrow, in
/// blocks per tick.
///
/// APPROX, fitted by the steps of `Body::travel`: on level stone it carries
/// a player who stands still 3.4 blocks farther a level. The bow document
/// has about 3.5 for the first and 3.3 for the next one (9). The player's
/// own Punch stays at `PUNCH_PER_LEVEL`, which is 2.6 blocks.
const SHOT_PUNCH_PER_LEVEL: f64 = 0.66;

/// Base damage per unit of speed (L2604).
pub const BASE_DAMAGE: f64 = 2.0;

/// Ticks a creature stays alight after a flaming arrow hits (L4755).
pub const FLAME_TICKS: i32 = 100;

/// The share of its speed that an arrow keeps when it bounces off a shield
/// (APPROX, R650).
const BOUNCE_SHARE: f64 = 0.1;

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
#[derive(Clone, Debug, PartialEq)]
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
  /// Saved for the arrow of a creature only (R690), so a reloaded one of
  /// the player pushes with the plain hurt (APPROX).
  pub punch: u8,
  /// The damage number that a creature rolled for this arrow at its shot
  /// (bow document, 8; R690), or `None` for an arrow of anybody else, whose
  /// number is `BASE_DAMAGE`. It also marks the arrow as that of a creature.
  pub base: Option<f64>,
  /// The Tipped Arrow this arrow was shot as, a stack of one that holds
  /// its potion, or None for a plain arrow (potion spec, Forms; R548).
  /// It is what the arrow gives to what it hurts and what a player picks
  /// up again. It is gone once the arrow has been stuck for `TIP_LIFE`
  /// ticks. Saved from R548, in a record of its own tag.
  pub tip: Option<ItemStack>,
  /// Whether a shield has stopped the arrow, or the block that held it is
  /// gone: it then falls and hurts nobody any more (R650, R690). Only the
  /// record of a creature's arrow holds it, and an arrow falls for less than
  /// a second.
  pub spent: bool,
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
      base: None,
      tip: None,
      spent: false,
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

  /// The arrow as that of a creature, whose own damage number is `base`
  /// (bow document, 8; R690).
  ///
  /// # Panics
  ///
  /// When `base` is negative or not finite.
  pub fn with_base(mut self, base: f64) -> Arrow {
    assert!(
      base.is_finite() && base >= 0.0,
      "the damage number of an arrow is 0 or more, not {base}"
    );
    self.base = Some(base);
    self
  }

  /// The flight rules of this arrow: those of a creature's or of any other.
  pub(crate) fn rules(&self) -> &'static Ballistics {
    if self.base.is_some() {
      &SHOT_RULES
    } else {
      &ARROW_RULES
    }
  }

  /// What the Punch of this arrow adds to the push of its hit, in blocks per
  /// tick (L4742; bow document, 9).
  pub(crate) fn punch_strength(&self) -> f64 {
    let level = if self.base.is_some() {
      SHOT_PUNCH_PER_LEVEL
    } else {
      PUNCH_PER_LEVEL
    };
    level * f64::from(self.punch)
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
  /// (L4754). A creature's arrow has the number of its shot in place of the
  /// 2 (bow document, 8). What the difficulty makes of it comes after that,
  /// where it hits a player (`Player::hurt`).
  pub fn impact_damage(&self, body: &Body, rng: &mut Rng) -> f32 {
    let own = self.base.unwrap_or(BASE_DAMAGE);
    let base_points =
      own + f64::from(Enchantment::power_points(self.power));
    let base = (body.velocity.length() * base_points).ceil();
    let total = if self.critical {
      let spread = ((base / 2.0) + 2.0).ceil() as u32;
      base + f64::from(rng.below(spread))
    } else {
      base
    };
    total as f32
  }

  /// Has the arrow bounce off the shield of the one in `target`, whose box
  /// its flight of this tick has met (Spec 10.5; R650).
  ///
  /// It lies at the box then and flies back the way it came, with
  /// `BOUNCE_SHARE` of its speed, so it falls to the ground before him. It
  /// strikes nobody any more (`spent`), and once it sticks it is picked up
  /// or not as any arrow of its origin (`pickup`). APPROX: L4747 says that
  /// a shield stops an arrow, and nothing of what becomes of it.
  pub(crate) fn bounce(&mut self, body: &mut Body, target: &Aabb) {
    let (from, way) = (body.aabb().center(), body.velocity);
    let met = self.rules().meets(target, from, from + way);
    // One whose box has changed with the hit is not on its way any more.
    let met = met.unwrap_or(0.0);
    body.prev_pos = body.pos;
    body.pos = body.pos + way * met;
    body.velocity = way * -BOUNCE_SHARE;
    self.spent = true;
  }

  /// Whether a stuck arrow has outlived its life and must be removed
  /// (L3838; the life is `ARROW_RULES.stuck_life`, R366).
  pub fn expired(&self) -> bool {
    self.stuck.is_some() && self.stuck_ticks > ARROW_RULES.stuck_life
  }

  /// Frees the arrow when the block that it sticks in is gone, so that it
  /// falls from where it is (bow document, 10; R690). A cell without an
  /// outline holds nothing: air, a fluid. One whose chunk is not loaded
  /// keeps it. APPROX: it hurts nobody as it falls (`spent`), and its 60
  /// seconds begin anew where it sticks next.
  fn come_loose(&mut self, body: &mut Body, w: &World) {
    let held = self.stuck.and_then(|cell| w.block(cell));
    let Some(state) = held else {
      return;
    };
    if w.content().blocks.info(state).outline != ShapeId::EMPTY {
      return;
    }
    self.stuck = None;
    self.stuck_ticks = 0;
    self.spent = true;
    let pull = w.dimension.pull(ARROW_RULES.gravity);
    body.velocity = Vec3::new(0.0, -pull, 0.0);
  }

  /// Puts out the fire of a creature's arrow in the water and in the rain
  /// (bow document, 9; R690).
  fn cool(&mut self, body: &Body, cell: BlockPos, w: &World) {
    let burns = self.burning && self.base.is_some();
    if burns && (body.in_water || w.is_raining_at(cell)) {
      self.burning = false;
    }
  }

  /// Flies the arrow by one tick and reports what it met (R366).
  ///
  /// `targets` lists the boxes of entities that can be hit, with their
  /// ids. The owner is never hit. A struck entity returns `Struck`, and
  /// the arrow must then be removed by the store after the hit, or bounce
  /// (R650). A block
  /// hit sticks the arrow at the hit point and returns `Blocked`, and the
  /// store then reports the block to the world. A stuck arrow only counts
  /// its time, loses its potion after `TIP_LIFE` ticks (R548), and
  /// returns `Flying`, until its block is gone (`come_loose`). Otherwise the
  /// arrow moves, drags (L3838, L4757), and falls (L3838).
  pub(crate) fn tick(
    &mut self,
    body: &mut Body,
    w: &World,
    targets: &[(EntityId, Aabb)],
  ) -> FlightStep {
    self.come_loose(body, w);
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
    self.cool(body, cell, w);
    let step = fly(body, w, self.rules(), self.owner, targets);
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
    BlockKind, BlockStateId, Content, CustomPotion, ItemKind, PotionBase,
    PotionEffect, PotionTier, PotionType, StatusEffect,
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
  fn r690_the_number_of_a_shot_is_multiplied_by_the_speed_at_the_hit() {
    // Bow document, 8 and 9. Until R690 the points were rolled at the shot,
    // and the speed did not matter.
    let arrow = Arrow::new(None, false, false, false, false).with_base(2.5);
    let mut rng = Rng::new(4);
    assert_eq!(arrow.impact_damage(&moving(1.5), &mut rng), 4.0, "3.75");
    assert_eq!(arrow.impact_damage(&moving(1.1), &mut rng), 3.0, "2.75");
    // Power I adds 1 to it and Power III adds 2: 5.25 and 6.75.
    let strong = arrow.clone().with_power(1);
    assert_eq!(strong.impact_damage(&moving(1.5), &mut rng), 6.0);
    let stronger = arrow.with_power(3);
    assert_eq!(stronger.impact_damage(&moving(1.5), &mut rng), 7.0);
  }

  #[test]
  fn r690_only_a_creatures_arrow_has_the_margin_and_the_wide_punch() {
    let own = Arrow::new(Some(EntityId::PLAYER), true, false, true, false)
      .with_punch(2);
    assert_eq!(own.rules(), &ARROW_RULES);
    assert_eq!(own.rules().margin, 0.0);
    assert_eq!(own.punch_strength(), 1.0);
    let theirs = Arrow::new(Some(EntityId(4)), false, false, false, false)
      .with_base(2.2)
      .with_punch(2);
    assert_eq!(theirs.rules().margin, 0.3);
    assert_eq!(theirs.rules().gravity, ARROW_RULES.gravity);
    assert!((theirs.punch_strength() - 1.32).abs() < 1e-9);
  }

  #[test]
  fn r690_an_arrow_falls_when_its_block_is_gone() {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let home = haiku_core::ChunkPos::new(0, 0);
    let heights = haiku_core::DimensionHeights::OVERWORLD;
    w.insert_chunk(haiku_world::Chunk::new(home, heights));
    let stone = c
      .blocks
      .default_state(BlockKind::Rock(haiku_content::RockKind::Stone));
    let flags = haiku_world::SetBlockFlags::DEFAULT;
    let (wall, floor) = (BlockPos::new(5, 70, 5), BlockPos::new(4, 60, 5));
    for cell in [wall, floor] {
      w.set_block(cell, stone, flags).expect("loaded");
    }
    // It sticks in the west side of the wall.
    let mut body =
      Body::new(Vec3::new(4.9, 70.25, 5.5), Arrow::body_params());
    let mut arrow = Arrow::new(None, false, false, false, false);
    arrow.stuck = Some(wall);
    for _ in 0..50 {
      arrow.tick(&mut body, &w, &[]);
    }
    assert_eq!((arrow.stuck, arrow.stuck_ticks), (Some(wall), 50));
    w.set_block(wall, BlockStateId::AIR, flags).expect("loaded");
    arrow.tick(&mut body, &w, &[]);
    assert!(arrow.stuck.is_none() && arrow.spent, "{arrow:?}");
    for _ in 0..60 {
      arrow.tick(&mut body, &w, &[]);
    }
    assert_eq!(arrow.stuck, Some(floor), "it lies on what is below");
    assert!((body.aabb().center().y - 61.0).abs() < 1e-9);
  }

  #[test]
  fn r690_water_puts_out_the_fire_of_a_creatures_arrow() {
    let w = World::new(0, Rng::new(0), Content::get());
    let cell = BlockPos::new(0, 64, 0);
    let mut body = moving(1.0);
    let mut arrow =
      Arrow::new(None, false, false, false, true).with_base(2.2);
    arrow.cool(&body, cell, &w);
    assert!(arrow.burning, "it is dry");
    body.in_water = true;
    arrow.cool(&body, cell, &w);
    assert!(!arrow.burning);
    // The player's is as it was.
    let mut own =
      Arrow::new(Some(EntityId::PLAYER), true, false, true, true);
    own.cool(&body, cell, &w);
    assert!(own.burning);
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
