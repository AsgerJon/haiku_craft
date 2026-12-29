//! Mob: state and AI of one creature (Spec 8.1, 8.3, 8.6).
//!
//! APPROX: mobs steer straight at their goal, since the spec gives no
//! path finding, so a wall stops a mob until its goal moves (R100).
//! APPROX: a hostile mob notices and hunts the player only with a clear
//! line of sight to him (see `sees_player`). One with a bow keeps him in
//! mind for three seconds more (`mob/archery.rs`; R689).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  horse_food, BlockKind, BlockStateId, Content, DamageSource, DamageType,
  DecodeContext, DyeColor, HeadKind, ItemKind, LootCondition, LootItem,
  MobAttack, MobDef, MobKind, StatusEffect, TameRule, ToolKind, ToolMaterial,
  XpReward,
};
use haiku_content::Coat;
use haiku_core::{
  BinReader, BinWriter, BlockPos, Codec, CodecError, EntityId, Rng, Vec3,
};
use haiku_items::{ArmorStats, EquipmentSlot, ItemStack, TradeList};
use haiku_player::{
  ActiveEffects, Body, BodyParams, DamageWindow, EffectInstance, HurtOutcome,
  Player,
};
use haiku_world::{
  Difficulty, Explosion, ExplosionInteraction, FluidMode, GameRuleKey,
  GameRuleValue, World,
};

use crate::archer::Archer;
use crate::blow::Blow;
use crate::defender::Defender;
use crate::entity::{decode_index, encode_index};
use crate::entity_event::EntityEvent;
use crate::equipment::Equipment;
use crate::kill_context::KillContext;
use crate::knockback::{along, knock, SHIELD_KNOCKBACK};
use crate::mark::Mark;
use crate::mob_brain::{panics_on, MobBrain, WANDER_ARRIVE};
use crate::mob_shot::MobShot;
use crate::mob_tick_context::MobTickContext;
use crate::prey::Prey;
use crate::vex_flight::VexFlight;
use crate::villager::Villager;

mod archery;
mod doses;
mod feuding;
mod guarding;
mod hopping;
mod mooshroom;
mod striding;
mod turned;
mod villager_state;
mod wading;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Ticks for which a creature thrown back by a blow does not walk
/// (R546). APPROX: the description gives the push and no rule for the
/// victim's own walking; 10 ticks is the length of the hurt flash
/// (L4666) and about the time a thrown creature is in the air. Without
/// it a hunting creature walked most of a plain blow's push off again
/// (0.8 cells where the push alone gives about 1.8), and the owner asked
/// for a default knockback that is right for a fight.
const REEL_TICKS: u8 = 10;

/// The knockback resistance that refuses every push (spec 10.4.1, L4736).
const FULL_RESISTANCE: f64 = 1.0;

/// The share of its hunting speed at which a vex drifts when it has no
/// target (R540; APPROX: the description gives no figure).
const VEX_DRIFT_SHARE: f64 = 1.0 / 3.0;

/// The distance, centre to centre, at which a vex stops closing on its
/// target and hovers, in blocks (R540; APPROX, our own).
const VEX_HOVER: f64 = 1.1;

/// The distance, centre to centre, within which a vex strikes, in blocks
/// (R540; APPROX, our own: a little more than its hover distance).
const VEX_REACH: f64 = 1.5;

/// Gravity of a mob, in blocks per tick squared (L3313).
const MOB_GRAVITY: f64 = 0.08;

/// Step height of a mob, in blocks (L3313).
const MOB_STEP_HEIGHT: f64 = 0.6;

/// The retired R41 leader flag. `Mob::encode` writes it as false in every
/// save, so that the save layout does not change, and `Mob::decode` reads
/// the byte and ignores it.
const RETIRED_LEADER_FLAG: bool = false;

/// Chance a zombie is a baby, which is 1 in 20 (Spec 5.1).
const ZOMBIE_BABY_CHANCE: f64 = 0.05;

/// Width of a zombie baby, in blocks (Spec 5.1).
const ZOMBIE_BABY_WIDTH: f64 = 0.3;

/// Height of a zombie baby, in blocks (Spec 5.1).
const ZOMBIE_BABY_HEIGHT: f64 = 0.975;

/// Body width of the child of a villager, in blocks (villager document,
/// 4.2; R574).
const CHILD_WIDTH: f64 = 0.49;

/// Body height of the child of a villager, in blocks (villager document,
/// 4.2; R574).
const CHILD_HEIGHT: f64 = 0.98;

/// Speed factor of a zombie baby over the adult speed. APPROX: the spec
/// says only "much faster", so 1.5 times is ours (Spec 5.1).
const ZOMBIE_BABY_SPEED: f64 = 1.5;

/// Experience a zombie baby gives on a player's kill (Spec 5.1). An adult
/// gives 5, from its roster row.
const ZOMBIE_BABY_XP: u32 = 12;

/// APPROX: the chance that a zombie hit by the player on Hard calls one
/// reinforcement (Spec 5.6). The spec gives 0 to 10 percent by regional
/// difficulty, which is out of scope, so 5 percent is ours.
const REINFORCE_CHANCE: f64 = 0.05;

/// Chance per tick of exposure that a helmet worn in the sun loses one
/// point of durability in place of its wearer catching fire (spec 5.4,
/// 6.4; R527). APPROX: the spec says the helmet loses durability and
/// eventually breaks and gives no rate, so 1 point in 10 ticks on
/// average is ours.
const HELMET_WEAR_CHANCE: f64 = 0.1;

/// Chance that each carried or worn piece drops on a player's kill, 8.5
/// percent (spec 5.7, 6.5, 8.5; R527).
const EQUIPMENT_DROP_CHANCE: f64 = 0.085;

/// What each level of Looting adds to that chance, 1 point in 100 (L4848;
/// bow document, 10; R691).
const EQUIPMENT_LOOTING_STEP: f64 = 0.01;

/// Points of a blow by hand from a skeleton that has no bow (spec 6.3).
/// A weapon it carries adds its own figure, as for a zombie.
const BOWLESS_DAMAGE: f32 = 2.0;

/// Ticks a player's hit keeps the kill credited to the player
/// (architecture section 3.7).
const PLAYER_CREDIT_TICKS: i32 = 100;

/// Ticks a dead mob lies before it may be removed (architecture
/// section 8: the dying tip turns it 90 degrees over 20 ticks).
const DEATH_TICKS: u32 = 20;

/// Points of each hit on a head inside of a solid block, half a heart as
/// for the player (the playtest of 28 December 2026, 8; R661).
const WALL_DAMAGE: f32 = 1.0;

/// Burn counter set by a daylight ignition (L2056).
const BURN_TICKS: i32 = 160;

/// Spacing of the fire damage in burn counter ticks (L2057).
const BURN_PERIOD: i32 = 20;

/// Fire damage per burn period, in points (L2057).
const FIRE_DAMAGE: f32 = 1.0;

/// Fall distance that does no damage, in blocks (L1939).
const SAFE_FALL: f64 = 3.0;

/// What is taken off the fall of a villager before it can hurt, in blocks
/// (own, R574). The moves of a fall over exactly three cells add up to a
/// hair more than 3, and the damage of that rounds up to a whole point.
const LANDING_SLACK: f64 = 1e-6;

/// Landing factor when no block lies under the mob (L1939).
const DEFAULT_FALL_FACTOR: f32 = 1.0;

/// Divisor base of the armor formula (L2556).
const DIVISOR_BASE: f32 = 2.0;

/// Toughness points per unit of the divisor (L2556).
const TOUGHNESS_PER_UNIT: f32 = 4.0;

/// Lowest effective armor, as a share of the armor (L2556).
const EFFECTIVE_FLOOR: f32 = 0.2;

/// Highest effective armor (L2556).
const EFFECTIVE_CAP: f32 = 20.0;

/// Scale of the reduction per effective armor point (L2556).
const ARMOR_SCALE: f32 = 25.0;

/// Reach of a melee hit, in blocks (L2508). APPROX: the spec gives no
/// mob reach, so the minimum player reach is used.
const MELEE_REACH: f64 = 2.0;

/// Ticks between melee hits (R101).
const MELEE_COOLDOWN: i32 = 20;

/// Speed of a wither skeleton while it hunts, in blocks per tick, against
/// its roster speed of 0.25 at rest (four-creatures spec 8.1). APPROX: the
/// spec says "when attacking" and gives no separate attack state, so the
/// hunt is the attack.
const WITHER_HUNT_SPEED: f64 = 0.3125;

/// Distance inside which a mob's idle timer resets, in blocks (L3458).
const IDLE_RANGE: f64 = 32.0;

/// What a creature's speed value is multiplied by before `Body::travel`
/// takes it, on the scale where a walking player is 0.1 (Spec 9.6.1,
/// about 4.3 blocks per second).
///
/// APPROX, after the owner's report of 2026-12-03 that the creatures
/// "run much too fast" (R509). The spec gives creature speeds as
/// attribute values (zombie 0.23, skeleton 0.25) and says the value "is a
/// per-tick attribute value, not blocks per second" (Spec 8.1.3), and
/// the four-creatures spec says "only the ratios between creatures
/// matter" (3.3). Neither says how fast a value of 0.25 is. Until R509
/// the value went into `travel` as it was, on the player's scale, so a
/// skeleton walked 2.5 times as fast as a walking player. With this
/// factor the "typical zombie-like walk" of 0.25 (Spec 8.1.3) is 0.0625
/// on the player's scale: about 2.7 blocks per second, 62 percent of a
/// walking player, so a player who walks away leaves it behind and one
/// who stands still is reached. Every creature takes the same factor, so
/// the ratios between creatures are the spec's.
const CREATURE_PACE: f64 = 0.25;

/// Ticks a peaceful animal runs when hurt (R100).
const PANIC_TICKS: u32 = 100;

/// Speed factor of a running animal (R100).
const PANIC_SPEED: f64 = 1.25;

/// Distance within which a creeper's fuse starts, in blocks (Spec 7.2).
const SWELL_RANGE: f64 = 3.0;

/// Distance beyond which a lit creeper's fuse is cancelled, in blocks
/// (Spec 7.2).
const CANCEL_RANGE: f64 = 7.0;

/// Ticks a creeper's fuse gains for each block it falls (Spec 7.2).
const FALL_TICKS_PER_BLOCK: f64 = 1.5;

/// Ticks short of its full length that a fall leaves a creeper's fuse
/// (Spec 7.2).
const FALL_SHORT: i32 = 5;

/// Distance within which a cat sends a creeper fleeing, in blocks (Spec
/// 7.4).
pub(crate) const CAT_SCARE_RANGE: f64 = 6.0;

/// APPROX: the factor of a creeper's speed in flight from a cat, over its
/// speed in pursuit. Spec 7.4 says flight is faster but gives no factor,
/// so 1.5 is ours.
const FLIGHT_SPEED: f64 = 1.5;

/// Distance within which a wolf sends a skeleton or a wither skeleton
/// fleeing, in blocks (four-creatures spec 6.4, 8.4). APPROX: the spec
/// gives no range, so the figure of the creeper's flight from a cat
/// (`CAT_SCARE_RANGE`, spec 7.4) is taken. Its speed is `FLIGHT_SPEED`
/// times the creature's own speed, as the creeper's.
pub(crate) const WOLF_SCARE_RANGE: f64 = CAT_SCARE_RANGE;

/// Share of its detection range that a creature keeps against a player
/// who wears the head of its own kind (four-creatures spec 3.2, 7.2;
/// R530): half.
const OWN_HEAD_NOTICE_SHARE: f64 = 0.5;

/// Chance that a wither skeleton killed by a player drops its skull
/// (four-creatures spec 8.5; R530): 2.5 percent.
const WITHER_SKULL_CHANCE: f64 = 0.025;

/// What each Looting level adds to the chance of a wither skeleton skull
/// (four-creatures spec 8.5; R530): 1 point in 100.
const WITHER_SKULL_LOOTING_STEP: f64 = 0.01;

/// APPROX: the distance within which a sneaking player is noticed, in
/// blocks. Spec 3.2 gives 14 cells for the creeper and no figure for the
/// others, so 14 is used for all four hostile creatures.
const SNEAK_NOTICE_RANGE: f64 = 14.0;

/// Shortest chicken egg timer, in ticks (R103).
const EGG_MIN: i32 = 6000;

/// Longest chicken egg timer, in ticks (R103).
const EGG_MAX: i32 = 11999;

/// Ticks a fed animal stays in Love mode [L3611; R432].
const LOVE_TICKS: i32 = 600;

/// Ticks a parent waits after breeding before it can breed again [L3611].
const BREED_COOLDOWN: i32 = 6000;

/// Ticks a baby needs to grow up, as its negative age [L3611].
const BABY_TICKS: i32 = 24000;

/// Ticks of childhood one feeding takes off a baby. APPROX: the spec says
/// feeding shortens the time but gives no amount, so 10 percent of
/// `BABY_TICKS` is ours (R432).
const FEED_GROWTH: i32 = 2400;

/// The most temper a horse can have (Spec 8.5.2, a maximum of 100; R433).
pub(crate) const HORSE_TEMPER_MAX: i32 = 100;

/// Temper a horse gains per ride attempt. APPROX: the spec says riding
/// raises temper but gives no amount, so 5 is ours (R433).
const RIDE_TEMPER: i32 = 5;

/// Distance to the owner, in blocks, at which a tamed animal stops. APPROX:
/// the spec gives no follow rule, so this is ours (R433).
const OWNER_STOP: f64 = 2.0;

/// The share of the follow range that an invisible player keeps when a
/// mob notices it. APPROX: Spec 10.9.2 says Invisibility reduces the
/// detection range and gives no amount, so half is ours (R91).
const INVISIBLE_NOTICE_SHARE: f64 = 0.5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One creature: its health, AI state, and drop and kill data (Spec 8.1).
///
/// The body lives in the owning entity and is lent to `tick`. Damage
/// comes in through `hurt`, and the caller applies the drops of a kill.
#[derive(Clone, Debug, PartialEq)]
pub struct Mob {
  /// Which creature this is.
  pub kind: MobKind,
  /// Health in points, 0 once dead.
  pub health: f32,
  /// Status effects on the mob (Spec 10.9.1).
  pub effects: ActiveEffects,
  /// The invulnerability window (Spec 10.2.2).
  pub damage_window: DamageWindow,
  /// The goal the mob pursues.
  pub brain: MobBrain,
  /// Whether despawn never removes it (Spec 8.2.9; four-creatures spec
  /// 3.1). A persistent mob is never removed for distance, for leaving
  /// the simulation square (`EntityStore::sweep_frozen`), or by the
  /// random idle rule. It still dies, and is removed once its death
  /// ticks have run, as any dead mob is. The spec's sources of the flag
  /// are a name tag, a picked-up item, and a leash (Spec 8.2.9). v1 has
  /// none of them, so no spawn, summon, reinforcement, or chunk load
  /// sets it. A defender of a stronghold fight has it (R534), and so has
  /// the zombie villager or the witch that a villager became, and a zombie
  /// villager whose cure has begun (R576). `despawns` checks it first, so
  /// Peaceful removal skips it too. It is saved as one bool.
  pub persistent: bool,
  /// Ticks since a player was last within 32 blocks (L3458).
  pub idle_ticks: u32,
  /// Ticks for which the creature still reels from a blow that threw it
  /// back and does not walk (R546). Runtime only: it is not saved, and a
  /// loaded creature reels no more.
  pub reeling: u8,
  /// The wool colour of a sheep (Spec 8.4).
  pub wool: Option<DyeColor>,
  /// Whether a sheep has been sheared.
  pub sheared: bool,
  /// Creeper fuse progress, from 0 up to the fuse (Spec 7.2).
  pub swell: i32,
  /// Whether a creeper was struck by lightning, which gives it power 6
  /// (Spec 7.5).
  pub charged: bool,
  /// Whether a flint and steel or a fire charge lit the creeper, so that
  /// its fuse runs whatever its target does (Spec 7.2). Runtime only: it
  /// is not saved, so a reloaded creeper is not forced.
  pub forced: bool,
  /// Whether the creeper's fuse is lit, so that it holds while the player
  /// stands between `SWELL_RANGE` and `CANCEL_RANGE` (Spec 7.2). Runtime
  /// only: it is not saved.
  lit: bool,
  /// Ticks until the next melee hit, or until the next draw of one with a
  /// bow may start (bow document, 4).
  pub attack_cooldown: i32,
  /// Ticks until a chicken lays its next egg.
  pub egg_timer: i32,
  /// Ticks left of the player's credit for the last hit. While it runs a
  /// hostile creature also keeps the player as its target (`notices`,
  /// R572).
  pub last_player_hit: i32,
  /// Ticks spent dead.
  pub death_ticks: u32,
  /// Health of a full mob, from its roster row (Spec 4).
  max_health: f32,
  /// Where the last attacker stood, for a panicking animal.
  threat: Option<Vec3>,
  /// Self-inflicted damage waiting for `take_harm`.
  harm: Vec<(DamageType, f32)>,
  /// The arrow shot this tick (bow document, 6), waiting for `take_arrow`.
  /// Boxed, since it is seldom there.
  shot: Option<Box<MobShot>>,
  /// Whether an egg was laid this tick, waiting for `take_egg`.
  egg: bool,
  /// Whether this zombie was hurt, by any cause, so that it may call a
  /// reinforcement (Spec 5.6; R530), waiting for `take_reinforcement`.
  /// Runtime only: it is not saved, so a loaded zombie starts with none.
  reinforce_call: bool,
  /// The way in which one with a bow circles its target, true for its left.
  strafe_left: bool,
  /// What one with a bow knows of its target, and how far its shot is (bow
  /// document, 4; R689). Runtime only: it is not saved, so a loaded skeleton
  /// draws from the beginning (`encode` and `decode` do not touch it).
  archer: Archer,
  /// Ticks left of Love mode, `LOVE_TICKS` after a breeding food, and 0
  /// when the animal is not in love [L3611]. A villager counts the ticks
  /// of its courtship with it (R575). Saved from R447.
  pub love_ticks: i32,
  /// Ticks left before this animal can breed again, 0 when it is ready
  /// [L3611]. Saved from R447.
  pub breed_cooldown: i32,
  /// The age of a baby, from `-BABY_TICKS` up to 0 when it grows up
  /// [L3611]. 0 for an adult. Saved from R447.
  pub growth: i32,
  /// Whether a player has tamed this animal, so it follows the player
  /// (Spec 8.5.2; R433). The one player is the owner. Saved from R447.
  pub tamed: bool,
  /// The temper of a horse, 0 to `HORSE_TEMPER_MAX` (Spec 8.5.2; R433).
  /// 0 for other mobs. Saved from R447.
  pub temper: i32,
  /// Whether a horse wears a saddle (Spec 8.5.4; R433). Saved from R447.
  pub saddled: bool,
  /// What the creature carries and wears (R527). Empty for a mob that
  /// carries nothing. Saved from R527 in `TAG_MOB_GEAR` records.
  equipment: Equipment,
  /// The stronghold fight the creature belongs to, and the box it is held
  /// to (R534). A defender is persistent, drops nothing, gives no
  /// experience and calls no reinforcement. Saved from R534 in
  /// `TAG_MOB_DEFENDER` records.
  defender: Option<Box<Defender>>,
  /// Whether the death of a defender was reported to the store (R534).
  /// Runtime only: a creature that died before a save is removed with its
  /// chunk's fight anyway.
  death_reported: bool,
  /// The coat of a pig, a cow or a chicken, by the climate of the place
  /// where it came into being (L3594; R571), and the colour of a mooshroom
  /// (L3603; R596). Temperate for every other kind. Saved from R571 in the
  /// tail of the chunk's entity blob (`coats.rs`), which an older blob
  /// lacks.
  coat: Coat,
  /// What only a villager has: its biome type, trades and places, and what
  /// it remembers (villager document, section 4; R574). A zombie villager
  /// keeps it (13.4; R576). `None` for every other kind. Saved from R574 in
  /// `TAG_MOB_VILLAGER` records.
  pub(crate) villager: Option<Box<Villager>>,
  /// Whom it goes for besides the player, as the store found it for this
  /// tick (R576). Runtime only.
  prey: Option<Prey>,
  /// The strike it made at another creature this tick, waiting for
  /// `take_blow` (R576). Runtime only.
  blow: Option<Blow>,
  /// The creature that has struck it with an arrow or a blow, and the ticks
  /// left for which it goes for that one (bow document, 8.1; R690). Runtime
  /// only.
  grudge: Option<(EntityId, u32)>,
  /// That creature, as the store found it for this tick (R690). Runtime
  /// only, and boxed, since it is seldom there.
  foe: Option<Box<Mark>>,
  /// The effect of the flower that a brown mooshroom ate, with its ticks,
  /// until a bowl takes it (stew document, 6.2; R596). `None` for every
  /// other creature. Saved from R596 in `TAG_MOB_FLOWER` records.
  flower: Option<(StatusEffect, u32)>,
  /// Ticks left for which it smokes, since it refused a flower (stew
  /// document, 6.2; R596). Runtime only.
  smoke: u8,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Mob {
  /// A new creature of `kind` at full health (Spec 8.1.3, 8.3).
  ///
  /// A zombie rolls to be a baby (Spec 5.1), a sheep a wool colour, and a
  /// chicken its first egg timer. APPROX: the colour is uniform over the
  /// 16 dye colours, since the spec's biome odds are unverified (L3602).
  pub fn new(kind: MobKind, content: &Content, rng: &mut Rng) -> Mob {
    let def = content.mob(kind);
    let baby = kind == MobKind::Zombie && rng.chance(ZOMBIE_BABY_CHANCE);
    let growth = if baby { -BABY_TICKS } else { 0 };
    let max_health = def.max_health;
    let wool = if kind == MobKind::Sheep {
      let n = DyeColor::ALL.len() as u32;
      Some(DyeColor::ALL[rng.below(n) as usize])
    } else {
      None
    };
    let egg_timer = if kind == MobKind::Chicken {
      rng.range_i32(EGG_MIN, EGG_MAX)
    } else {
      0
    };
    let mut mob = Mob {
      kind,
      health: max_health,
      effects: ActiveEffects::new(),
      damage_window: DamageWindow::default(),
      brain: MobBrain::idle(rng),
      persistent: false,
      idle_ticks: 0,
      reeling: 0,
      wool,
      sheared: false,
      swell: 0,
      charged: false,
      forced: false,
      lit: false,
      attack_cooldown: 0,
      egg_timer,
      last_player_hit: 0,
      death_ticks: 0,
      max_health,
      threat: None,
      harm: Vec::new(),
      shot: None,
      egg: false,
      reinforce_call: false,
      strafe_left: false,
      archer: Archer::default(),
      love_ticks: 0,
      breed_cooldown: 0,
      growth,
      tamed: false,
      temper: 0,
      saddled: false,
      equipment: Equipment::empty(),
      defender: None,
      death_reported: false,
      coat: Coat::Temperate,
      villager: Mob::fresh_villager(kind),
      prey: None,
      blow: None,
      grudge: None,
      foe: None,
      flower: None,
      smoke: 0,
    };
    // The gear is rolled last, so that every roll above keeps its place
    // in the seeded sequence (R527).
    mob.equipment = Equipment::fixed_for(kind, content, rng);
    mob
  }

  /// Rolls the gear that depends on the difficulty, at the creation of a
  /// creature (four-creatures spec 5.2; R527). A zombie gets its weapon
  /// and armour, replacing what it carried, and the bow of a skeleton may be
  /// enchanted (bow document, 9; R691). Every other kind keeps the gear
  /// `Mob::new` gave it, since the wither skeleton's sword does not depend
  /// on the difficulty (spec 8.1).
  ///
  /// `EntityStore::summon` calls it with the difficulty of that moment,
  /// so natural spawns, spawn eggs and commands all roll. A summoner that
  /// wants fixed gear sets it with `equip` afterwards.
  pub fn roll_gear(
    &mut self,
    difficulty: Difficulty,
    content: &Content,
    rng: &mut Rng,
  ) {
    match self.kind {
      MobKind::Zombie => {
        self.equipment = Equipment::rolled_zombie(difficulty, content, rng);
      }
      MobKind::Skeleton => {
        self.equipment.roll_bow(difficulty, content, rng);
      }
      _ => {}
    }
  }

  /// What the creature carries and wears, for a renderer or a test
  /// (R527).
  pub fn equipment(&self) -> &Equipment {
    &self.equipment
  }

  /// The item in `slot`, if any (R527).
  ///
  /// # Panics
  ///
  /// For the off-hand, which a creature does not have.
  pub fn equipped(&self, slot: EquipmentSlot) -> Option<&ItemStack> {
    self.equipment.get(slot)
  }

  /// Puts `stack` into `slot`, or empties it with `None`, and returns
  /// what was there (R527). Worn pieces never wear out, except a helmet
  /// in the sun (spec 5.2, 5.4).
  ///
  /// # Panics
  ///
  /// When the creature carries nothing (`Equipment::can_carry`), for the
  /// off-hand, for an item that does not fit the slot, and for a stack of
  /// more than one.
  pub fn equip(
    &mut self,
    slot: EquipmentSlot,
    stack: Option<ItemStack>,
    content: &Content,
  ) -> Option<ItemStack> {
    assert!(
      Equipment::can_carry(self.kind),
      "{:?} carries and wears nothing",
      self.kind
    );
    self.equipment.set(slot, stack, content)
  }

  /// Takes off and puts down everything carried or worn and clears the
  /// left-hand flag, so that a summoner can set an exact kit after the
  /// random gear of `EntityStore::summon` (R527).
  ///
  /// # Panics
  ///
  /// When the creature carries nothing (`Equipment::can_carry`).
  pub fn clear_equipment(&mut self) {
    assert!(
      Equipment::can_carry(self.kind),
      "{:?} carries and wears nothing",
      self.kind
    );
    self.equipment = Equipment::empty();
  }

  /// Sets whether the main hand is the left one (R527).
  pub fn set_left_handed(&mut self, left: bool) {
    self.equipment.set_left_handed(left);
  }

  /// The health of a full mob.
  pub fn max_health(&self) -> f32 {
    self.max_health
  }

  /// Gives the creature its own health figure and fills it (R534). The
  /// roster's figure is the default; a fight's captain has more.
  ///
  /// # Panics
  ///
  /// When `max` is not a positive finite number.
  pub fn set_max_health(&mut self, max: f32) {
    assert!(
      max.is_finite() && max > 0.0,
      "a health figure is positive, got {max}"
    );
    self.max_health = max;
    self.health = max;
  }

  /// Makes the creature a defender of the fight `tag` names (R534): an
  /// adult, persistent, and held to the tag's home box.
  ///
  /// # Panics
  ///
  /// For a villager, since a record holds either mark and not both (R574).
  pub fn make_defender(&mut self, tag: Defender) {
    assert!(self.villager.is_none(), "a villager defends no arena");
    self.persistent = true;
    self.growth = 0;
    self.defender = Some(Box::new(tag));
  }

  /// The mark of the fight the creature defends, if it is a defender
  /// (R534).
  pub fn defender(&self) -> Option<Defender> {
    self.defender.as_deref().copied()
  }

  /// Whether the creature belongs to a stronghold fight (R534).
  pub fn is_defender(&self) -> bool {
    self.defender.is_some()
  }

  /// The mark of a defender that is dead and whose death was not yet
  /// reported, once (R534). The store turns it into an event.
  pub(crate) fn take_death_report(&mut self) -> Option<Defender> {
    let tag = self.defender()?;
    if self.health > 0.0 || self.death_reported {
      return None;
    }
    self.death_reported = true;
    Some(tag)
  }

  /// How far a creeper's fuse has run, from 0 (not lit) to 1 (about to
  /// explode), for the renderer to swell the model by (four-creatures
  /// spec 7.2; R530). It is 0 for a creature without a fuse.
  pub fn swell_factor(&self, content: &Content) -> f32 {
    match content.mob(self.kind).attack {
      MobAttack::Explode { fuse, .. } => {
        (self.swell as f32 / fuse as f32).clamp(0.0, 1.0)
      }
      _ => 0.0,
    }
  }

  /// Whether a dead mob has lain long enough to be removed.
  pub fn is_removable(&self) -> bool {
    self.health <= 0.0 && self.death_ticks >= DEATH_TICKS
  }

  /// The body parameters of a mob of kind `def` (L3313), with `baby` set
  /// for a baby.
  ///
  /// A zombie baby has a size of its own, 0.3 by 0.975 (Spec 5.1), and so
  /// has the child of a villager, 0.49 by 0.98 (villager document, 4.2;
  /// R574), also as a zombie villager (APPROX; R576). Other babies keep the
  /// adult size, as in v1. APPROX: the eye
  /// height of both is scaled with their height, since neither spec gives
  /// one. Only the wither skeleton is fire immune (four-creatures spec
  /// 8.4).
  pub fn body_params(def: &MobDef, baby: bool) -> BodyParams {
    let small = match def.kind {
      MobKind::Zombie => Some((ZOMBIE_BABY_WIDTH, ZOMBIE_BABY_HEIGHT)),
      MobKind::Villager | MobKind::ZombieVillager => {
        Some((CHILD_WIDTH, CHILD_HEIGHT))
      }
      _ => None,
    };
    let (width, height, eye_height) = match small {
      Some((width, height)) if baby => {
        (width, height, def.eye_height * (height / def.height))
      }
      _ => (def.width, def.height, def.eye_height),
    };
    BodyParams {
      width,
      height,
      eye_height,
      gravity: MOB_GRAVITY,
      step_height: MOB_STEP_HEIGHT,
      fall_immune: def.fall_immune,
      fire_immune: is_fire_immune(def.kind),
    }
  }

  /// Lights a creeper's fuse, as flint and steel or a fire charge does
  /// (Spec 7.2).
  ///
  /// The fuse then runs its full length whatever the target does, so
  /// `forced` is set and no cancel rule applies. Returns false for a mob
  /// with no explosion, which is then unaffected.
  pub(crate) fn ignite(&mut self, def: &MobDef) -> bool {
    match def.attack {
      MobAttack::Explode { .. } => {
        self.forced = true;
        true
      }
      _ => false,
    }
  }

  /// Writes the mob's saved state into a chunk blob (architecture 7).
  ///
  /// The harm, arrow, and egg queues are empty at save time, since the
  /// store takes them after every tick, so they are not written. The
  /// state of R447 is not here: `encode_state` writes it after these.
  ///
  /// The retired R41 leader flag is written as false (see
  /// `RETIRED_LEADER_FLAG`), so that the save layout does not change.
  pub(crate) fn encode(&self, w: &mut BinWriter) {
    w.u8(encode_index(&MobKind::SAVE_SLOTS, &Some(self.kind)));
    w.f32(self.health);
    w.f32(self.max_health);
    encode_effects(&self.effects, w);
    w.i32(self.damage_window.invul_ticks);
    w.f32(self.damage_window.last_hurt);
    w.i32(self.damage_window.hurt_flash);
    self.brain.encode(w);
    w.bool(self.persistent);
    w.u32(self.idle_ticks);
    match self.wool {
      Some(colour) => {
        w.bool(true);
        w.u8(encode_index(&DyeColor::ALL, &colour));
      }
      None => w.bool(false),
    }
    w.bool(self.sheared);
    w.i32(self.swell);
    w.bool(self.charged);
    w.i32(self.attack_cooldown);
    w.i32(self.egg_timer);
    w.i32(self.last_player_hit);
    w.u32(self.death_ticks);
    // The retired R41 leader flag, kept so the save layout does not change.
    w.bool(RETIRED_LEADER_FLAG);
    match self.threat {
      Some(point) => {
        w.bool(true);
        Codec::encode(&point, w);
      }
      None => w.bool(false),
    }
    w.bool(self.strafe_left);
  }

  /// Reads a mob's saved state from a chunk blob.
  ///
  /// A record whose slot is retired (see `MobKind::SAVE_SLOTS`) is read
  /// in full, so the blob stays aligned, and `Ok(None)` is returned.
  /// That mob is dropped when its chunk loads. The Spider held such a
  /// slot until it was removed (Cleanroom spec four hostile creatures,
  /// section 1).
  ///
  /// The retired R41 leader byte is read and ignored, so an older save
  /// still loads. The saved max health is read as written, so a zombie
  /// saved with the old leader roll keeps the 30 points it was saved with.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an unknown family index, or a
  /// value out of its domain.
  pub(crate) fn decode(
    r: &mut BinReader<'_>,
  ) -> Result<Option<Mob>, CodecError> {
    let slot = decode_index(&MobKind::SAVE_SLOTS, r.u8()?)?;
    let health = r.f32()?;
    let max_health = r.f32()?;
    let effects = decode_effects(r)?;
    let damage_window = DamageWindow {
      invul_ticks: r.i32()?,
      last_hurt: r.f32()?,
      hurt_flash: r.i32()?,
    };
    let brain = MobBrain::decode(r)?;
    let persistent = r.bool()?;
    let idle_ticks = r.u32()?;
    let wool = if r.bool()? {
      Some(decode_index(&DyeColor::ALL, r.u8()?)?)
    } else {
      None
    };
    let sheared = r.bool()?;
    let swell = r.i32()?;
    let charged = r.bool()?;
    let attack_cooldown = r.i32()?;
    let egg_timer = r.i32()?;
    let last_player_hit = r.i32()?;
    let death_ticks = r.u32()?;
    // The retired R41 leader flag: read to keep the layout, then ignored.
    let _retired_leader = r.bool()?;
    let threat = if r.bool()? {
      Some(Vec3::decode(r)?)
    } else {
      None
    };
    let strafe_left = r.bool()?;
    let Some(kind) = slot else {
      return Ok(None);
    };
    Ok(Some(Mob {
      kind,
      health,
      effects,
      damage_window,
      brain,
      persistent,
      idle_ticks,
      reeling: 0,
      wool,
      sheared,
      swell,
      charged,
      forced: false,
      lit: false,
      attack_cooldown,
      egg_timer,
      last_player_hit,
      death_ticks,
      max_health,
      threat,
      harm: Vec::new(),
      shot: None,
      egg: false,
      reinforce_call: false,
      strafe_left,
      archer: Archer::default(),
      love_ticks: 0,
      breed_cooldown: 0,
      growth: 0,
      tamed: false,
      temper: 0,
      saddled: false,
      equipment: Equipment::empty(),
      defender: None,
      death_reported: false,
      coat: Coat::Temperate,
      villager: Mob::fresh_villager(kind),
      prey: None,
      blow: None,
      grudge: None,
      foe: None,
      flower: None,
      smoke: 0,
    }))
  }

  /// Writes the gear of R527. It follows `encode_state` in a
  /// `TAG_MOB_GEAR` record.
  ///
  /// # Panics
  ///
  /// When a carried item is not registered.
  pub(crate) fn encode_gear(&self, w: &mut BinWriter, c: &Content) {
    self.equipment.encode(w, c);
  }

  /// Whether the creature's record holds the gear of R527, which is so
  /// for every kind that can carry things (`Equipment::can_carry`), also
  /// when its hands are empty: a bow-less skeleton must not get its bow
  /// back on loading. Other kinds are written in the `TAG_MOB_STATE`
  /// form.
  pub(crate) fn has_gear(&self) -> bool {
    Equipment::can_carry(self.kind)
  }

  /// Gives a creature loaded from a record without gear (R527) the gear
  /// it always had: a skeleton its bow and a wither skeleton its stone
  /// sword, in the right hand. A zombie stays bare. The spec of R527
  /// reads an old record as a bare creature, but a skeleton without its
  /// bow would turn a saved world's archers into brawlers, so this is
  /// ours (APPROX).
  pub(crate) fn restore_legacy_gear(&mut self, content: &Content) {
    self.equipment = Equipment::fixed_right_handed(self.kind, content);
  }

  /// Reads the gear that `encode_gear` wrote, onto this mob (R527).
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, an item that does not fit its slot,
  /// or gear on a creature that carries nothing.
  pub(crate) fn decode_gear(
    &mut self,
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<(), CodecError> {
    self.equipment = Equipment::decode(r, ctx, Some(self.kind))?;
    Ok(())
  }

  /// Reads and drops the gear of a retired mob (see `decode`).
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data or a bad slot.
  pub(crate) fn skip_gear(
    r: &mut BinReader<'_>,
    ctx: &mut DecodeContext,
  ) -> Result<(), CodecError> {
    Equipment::decode(r, ctx, None)?;
    Ok(())
  }

  /// Writes the breeding, taming, and saddle state (R447). It follows
  /// `encode` in a `TAG_MOB_STATE` record, and `decode` alone leaves it
  /// at the defaults, which is how the older `TAG_MOB` record reads.
  pub(crate) fn encode_state(&self, w: &mut BinWriter) {
    w.i32(self.love_ticks);
    w.i32(self.breed_cooldown);
    w.i32(self.growth);
    w.bool(self.tamed);
    w.i32(self.temper);
    w.bool(self.saddled);
  }

  /// Reads the state that `encode_state` wrote, onto this mob (R447).
  ///
  /// Nothing is changed when an error is returned.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data, a value outside its range (Love
  /// mode and cooldown run from 0 to their ticks, a baby's age from
  /// `-BABY_TICKS` to 0, and temper from 0 to `HORSE_TEMPER_MAX`), or a
  /// temper or saddle on a mob that is not a horse.
  pub(crate) fn decode_state(
    &mut self,
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    let (love_ticks, breed_cooldown, growth, tamed, temper, saddled) =
      read_state_fields(r)?;
    if self.kind != MobKind::Horse {
      if temper != 0 {
        return Err(CodecError::InvalidValue {
          what: "temper of a mob that is not a horse",
          value: u64::from(temper as u32),
        });
      }
      if saddled {
        return Err(CodecError::InvalidValue {
          what: "saddle on a mob that is not a horse",
          value: u64::from(saddled),
        });
      }
    }
    self.love_ticks = love_ticks;
    self.breed_cooldown = breed_cooldown;
    self.growth = growth;
    self.tamed = tamed;
    self.temper = temper;
    self.saddled = saddled;
    Ok(())
  }

  /// Reads and drops the state of a retired mob (see `decode`).
  ///
  /// The horse-only checks of `decode_state` are not made, since the
  /// mob is not kept. The range of each field is still checked.
  ///
  /// # Errors
  ///
  /// `CodecError` for truncated data or a value out of its range.
  pub(crate) fn skip_state(
    r: &mut BinReader<'_>,
  ) -> Result<(), CodecError> {
    read_state_fields(r)?;
    Ok(())
  }

  /// Gives the villager the trades `list`: those of a new Novice, or its own
  /// as the trading screen left them (R431).
  ///
  /// # Panics
  ///
  /// For a creature that is no villager, for a nitwit, and for a list of
  /// another profession than the villager's (`Villager::set_trades`).
  pub fn set_trades(&mut self, list: TradeList) {
    self
      .villager
      .as_deref_mut()
      .expect("only a villager has trades")
      .set_trades(list);
  }

  /// Gives a villager whose career level has risen by one its Regeneration
  /// I for 200 ticks (villager document, 6.3; L3126; R574).
  pub(crate) fn cheer(&mut self) {
    self.effects.add(villager_regeneration());
  }

  /// Whether the mob is a baby, which has not grown up yet [L3611].
  pub fn is_baby(&self) -> bool {
    self.growth < 0
  }

  /// The coat the creature wears (L3594; R571): temperate for every kind
  /// but the pig, the cow, the chicken and the brown mooshroom (R596).
  pub fn coat(&self) -> Coat {
    self.coat
  }

  /// Gives the creature the coat `coat` (L3594; R571).
  ///
  /// # Panics
  ///
  /// When its kind cannot wear the coat (`Coat::fits`).
  pub fn set_coat(&mut self, coat: Coat) {
    assert!(
      coat.fits(self.kind),
      "a {:?} has no {coat:?} coat",
      self.kind
    );
    self.coat = coat;
  }

  /// Whether the mob is a zombie baby (Spec 5.1).
  fn is_zombie_baby(&self) -> bool {
    self.kind == MobKind::Zombie && self.is_baby()
  }

  /// Whether a baby of this kind grows up (Spec 5.1). A zombie baby never
  /// does, so its age stays at `-BABY_TICKS`. Nor does the child of a
  /// villager while it is a zombie villager: it keeps being a child
  /// (villager document, 13.4), and goes on growing once it is cured
  /// (APPROX; R576).
  fn grows_up(&self) -> bool {
    !matches!(self.kind, MobKind::Zombie | MobKind::ZombieVillager)
  }

  /// The walking speed of the mob: its roster speed, times the factor of
  /// a zombie baby (Spec 5.1). APPROX: the factor is ours, see
  /// `ZOMBIE_BABY_SPEED`. A wither skeleton walks at `WITHER_HUNT_SPEED`
  /// while it hunts the player (four-creatures spec 8.1).
  fn speed(&self, def: &MobDef) -> f64 {
    if self.is_zombie_baby() {
      def.movement_speed * ZOMBIE_BABY_SPEED
    } else if self.kind == MobKind::WitherSkeleton
      && matches!(self.brain, MobBrain::Hunt { .. })
    {
      WITHER_HUNT_SPEED
    } else {
      def.movement_speed
    }
  }

  /// Whether the mob is in Love mode [L3611].
  pub fn in_love(&self) -> bool {
    self.love_ticks > 0
  }

  /// Feeds the mob `food`, which it takes only when `foods` lists it
  /// [L3611; R432]. A baby takes `FEED_GROWTH` ticks off its childhood,
  /// except a horse, whose baby grows by its own table in `feed_horse`
  /// (L3654 to L3660; R434). An adult that is not on cooldown enters Love
  /// mode for `LOVE_TICKS`. Returns false, and the food is kept, when
  /// nothing happens.
  ///
  /// APPROX: an animal already in love keeps its timer, and the food is
  /// kept, since the spec gives no rule for a second feeding. A baby takes
  /// the same foods as its parents, since the spec gives one list per kind.
  /// A baby of the horse family takes no breeding food, such as Enchanted
  /// Golden Apple, that its table lacks, since the spec gives it no growth
  /// (R434).
  pub(crate) fn feed(&mut self, food: ItemKind, foods: &[ItemKind]) -> bool {
    if !foods.contains(&food) {
      return false;
    }
    if self.is_baby() {
      if self.kind.is_horse_family() {
        return false;
      }
      self.growth = (self.growth + FEED_GROWTH).min(0);
      return true;
    }
    if self.in_love() || self.breed_cooldown > 0 {
      return false;
    }
    self.love_ticks = LOVE_TICKS;
    true
  }

  /// Makes this mob a newborn baby with the full childhood [L3611].
  pub(crate) fn make_baby(&mut self) {
    self.growth = -BABY_TICKS;
  }

  /// Ends Love mode and starts the cooldown of a parent once a baby is
  /// born [L3611; R432].
  pub(crate) fn mate(&mut self) {
    self.love_ticks = 0;
    self.breed_cooldown = BREED_COOLDOWN;
  }

  /// Runs the breeding timers for one tick: Love mode, the cooldown, and
  /// a baby's growth up to adulthood [L3611; R432]. A zombie baby does
  /// not grow (Spec 5.1).
  fn tick_breeding(&mut self) {
    self.love_ticks = (self.love_ticks - 1).max(0);
    self.breed_cooldown = (self.breed_cooldown - 1).max(0);
    if self.growth < 0 && self.grows_up() {
      self.growth += 1;
    }
  }

  /// Tames the mob when the taming roll is 0, which is one use in
  /// `rule.one_in` (Spec 8.5.2; R433). The store draws `roll` from
  /// `0..one_in` and uses the item whatever the roll. A tamed mob has the
  /// rule's health, and a mob that is already tamed is left as it is.
  /// Returns whether the mob is tamed now.
  ///
  /// APPROX: the health is set to the full tamed value, since the spec
  /// gives only the maximum.
  pub(crate) fn try_tame(&mut self, rule: &TameRule, roll: u32) -> bool {
    if roll != 0 {
      return self.tamed;
    }
    self.tamed = true;
    self.max_health = rule.tamed_health;
    self.health = rule.tamed_health;
    true
  }

  /// One attempt to ride an untamed horse (Spec 8.5.2; R433). The temper
  /// rises by `RIDE_TEMPER`, and the horse is tamed when the temper passes
  /// `roll`, a random number below `HORSE_TEMPER_MAX`. Returns false, and
  /// changes nothing, for another mob or a tamed one.
  ///
  /// APPROX: the rise per attempt is ours, and the spec's riding seat and
  /// movement are a gap (Spec 8.5.4).
  pub(crate) fn ride_attempt(&mut self, roll: u32) -> bool {
    if !self.kind.is_horse_family() || self.tamed {
      return false;
    }
    self.temper = (self.temper + RIDE_TEMPER).min(HORSE_TEMPER_MAX);
    if self.temper > roll as i32 {
      self.tamed = true;
    }
    true
  }

  /// Puts a saddle on a horse that has none (Spec 8.5.4; R433). Returns
  /// false for another mob or a saddled one.
  ///
  /// APPROX: the spec gives no taming requirement for a saddle, so any
  /// horse takes one.
  pub(crate) fn saddle(&mut self) -> bool {
    if !self.kind.is_horse_family() || self.saddled {
      return false;
    }
    self.saddled = true;
    true
  }

  /// Feeds a horse `food` from the horse table (Spec 8.5.3; R433): it
  /// restores health and adds temper, up to the maximum,
  /// and a baby's childhood is cut by the table's growth (R434). Returns
  /// false, and changes nothing, for another mob or a food the table
  /// lacks.
  pub(crate) fn feed_horse(&mut self, food: ItemKind) -> bool {
    if !self.kind.is_horse_family() {
      return false;
    }
    let Some(effect) = horse_food(food) else {
      return false;
    };
    self.health = (self.health + effect.heal).min(self.max_health);
    self.temper = (self.temper + effect.temper).min(HORSE_TEMPER_MAX);
    if self.is_baby() {
      self.growth = (self.growth + effect.growth).min(0);
    }
    true
  }

  /// The arrow that the creature loosed this tick (bow document, 6).
  ///
  /// The store shoots it with `EntityStore::shoot_mob_arrow`, owned by the
  /// mob. Call this once after each `tick`.
  pub fn take_arrow(&mut self) -> Option<MobShot> {
    self.shot.take().map(|shot| *shot)
  }

  /// Whether a chicken laid an egg this tick.
  ///
  /// The store drops the egg item where the chicken stands.
  pub fn take_egg(&mut self) -> bool {
    let laid = self.egg;
    self.egg = false;
    laid
  }

  /// The damage the mob took on its own this tick.
  ///
  /// Covers fall damage, burning, and magic. The store passes each entry
  /// to `hurt`, so a death from it is treated as any other kill.
  pub fn take_harm(&mut self) -> Vec<(DamageType, f32)> {
    std::mem::take(&mut self.harm)
  }

  /// Whether a hit from the player calls a reinforcement, and clears the
  /// call (Spec 5.6).
  ///
  /// Only Hard calls, and a call is made with `REINFORCE_CHANCE`, so Easy
  /// and Normal draw nothing. The store spawns the newcomer (Spec 5.6).
  pub(crate) fn take_reinforcement(
    &mut self,
    difficulty: Difficulty,
    rng: &mut Rng,
  ) -> bool {
    let called = std::mem::take(&mut self.reinforce_call);
    if self.defender.is_some() {
      return false;
    }
    called && difficulty == Difficulty::Hard && rng.chance(REINFORCE_CHANCE)
  }

  /// Runs one tick of the mob's timers, AI, physics, and self harm.
  ///
  /// `id` is the mob's entity id and `body` its physics body, and `scare`
  /// is the feet of the nearest creature that this kind flees from, if
  /// the store found one: a living cat for a creeper (Spec 7.4), a living
  /// wolf for a skeleton or a wither skeleton (four-creatures spec 6.4,
  /// 8.4; R530). The result holds the events for the store to route, which
  /// is one `Exploded` when a creeper detonates, and one `Hissed` when its
  /// fuse starts. A detonated creeper dies
  /// without a loot roll, since only a `hurt` kill rolls loot, and the
  /// spec says it drops nothing (Spec 7.3, 7.6).
  ///
  /// # Panics
  ///
  /// When the mob's position lies in an unloaded chunk, which the
  /// ticking set rules out (R57), or a roster row breaks its kind's
  /// attack rule.
  pub fn tick(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    scare: Option<Vec3>,
  ) -> Vec<EntityEvent> {
    let content = ctx.world.content();
    let def = content.mob(self.kind);
    if self.health <= 0.0 {
      self.death_ticks = self.death_ticks.saturating_add(1);
      // The body of a dying creature still carries what the last blow
      // gave it, so that the blow throws it back (R546). A vex has no
      // gravity and no collision, so its corpse keeps its own flight
      // step with no wish: the knock drags out and nothing else moves
      // it. Every other kind falls and collides through `travel`.
      if self.kind == MobKind::Vex {
        VexFlight::step(body, ctx.world, Vec3::ZERO);
      } else {
        body.travel(ctx.world, Vec3::ZERO, 0.0, false);
      }
      if let Some(tag) = self.defender.as_deref() {
        tag.leash(body);
      }
      return Vec::new();
    }
    self.damage_window.tick();
    self.last_player_hit = (self.last_player_hit - 1).max(0);
    self.attack_cooldown = (self.attack_cooldown - 1).max(0);
    self.cool_down();
    self.tick_effects(def.undead);
    self.tick_fire(body, ctx.world, def.burns_in_daylight, ctx.rng);
    let lies = self.villager().is_some_and(|v| v.is_asleep());
    let solid = self.kind != MobKind::Vex && !lies;
    if solid && body.is_head_in_wall(ctx.world) {
      // R661: as for the player, half a heart every half second. A villager
      // that lies in bed has its head on the pillow and not at the height
      // of its eyes.
      self.harm.push((DamageType::InWall, WALL_DAMAGE));
    }
    if gap(body, ctx).length() <= IDLE_RANGE {
      self.idle_ticks = 0;
    } else {
      self.idle_ticks = self.idle_ticks.saturating_add(1);
    }
    self.tick_breeding();
    self.smoke = self.smoke.saturating_sub(1);
    if self.kind == MobKind::Chicken {
      self.egg_timer -= 1;
      if self.egg_timer <= 0 {
        self.egg = true;
        self.egg_timer = ctx.rng.range_i32(EGG_MIN, EGG_MAX);
      }
    }
    let mut events = Vec::new();
    // A vex flies through blocks and has a body step of its own (R540).
    if self.kind == MobKind::Vex {
      self.vex_step(id, body, ctx, def);
      return events;
    }
    let gait = self.gait(def);
    let (input, speed) = if let Some(stride) = self.stride() {
      // R574: the day of a villager decides where it goes.
      self.take_stride(stride, body, ctx.world, gait)
    } else if self.kind == MobKind::IronGolem {
      // R576: it fights the hostile creatures around it.
      self.guard(body, ctx.rng, def, content)
    } else if def.category.is_friendly() {
      if self.tamed {
        self.follow(body, ctx, gait)
      } else {
        self.roam(body, ctx.rng, gait)
      }
    } else {
      self.hostile(id, body, ctx, def, scare, &mut events)
    };
    if self.health <= 0.0 {
      return events;
    }
    // R651: in water and in lava it comes out over the rim.
    let (input, speed) = self.wade(body, ctx.world, (input, speed), gait);
    // A creature thrown back by a blow does not walk while it reels, so
    // the blow carries it as far as its push says and is not walked off
    // in the same tick (R546).
    let input = if self.reeling > 0 {
      self.reeling -= 1;
      Vec3::ZERO
    } else {
      input
    };
    // R667: over a block in its way it jumps.
    self.hop(body, ctx.world, input);
    let pace = self.travel_speed(speed);
    let outcome = body.travel(ctx.world, input, pace, false);
    if let Some(distance) = outcome.landed {
      if !def.fall_immune {
        let hurts = ctx.world.dimension.falls_hurt;
        self.land(distance, outcome.landed_on, hurts, content);
      }
    }
    // A defender never leaves its arena, whatever it chases (R534).
    if let Some(tag) = self.defender.as_deref() {
      tag.leash(body);
    }
    events
  }

  /// Starts the reeling of a creature that a blow has just thrown back:
  /// for `REEL_TICKS` ticks it gives its body no walking input (R546). No
  /// blow throws an iron golem back (L3509), so it does not reel (R576).
  pub fn reel(&mut self) {
    if self.kind != MobKind::IronGolem {
      self.reeling = REEL_TICKS;
    }
  }

  /// The knockback resistance of the creature, 0 to 1 (spec 10.4.1;
  /// R546): the sum of its worn pieces. Only the iron golem has one of its
  /// own in the description: it is "knockback immune" (L3509; R576).
  pub fn knockback_resistance(&self, content: &Content) -> f64 {
    if self.kind == MobKind::IronGolem {
      return FULL_RESISTANCE;
    }
    self.equipment.knockback_resistance(content)
  }

  /// Applies a hit of `amount` from `src` and reports the outcome.
  ///
  /// The window, natural and worn armor (L2556), Resistance and the
  /// Protection of worn armour (R670) apply first. A
  /// hit that lands on a passive animal makes it run when the damage
  /// kind is one of those in L4643, every hit makes a villager run (R576),
  /// and a hit by the player makes a hostile mob hunt that player. A zombie
  /// hurt by any cause may then
  /// call a reinforcement (Spec 5.6; R530), which the store rolls later.
  /// When the outcome says `killed`, the caller builds a `KillContext`
  /// and asks for the loot and experience. A dead mob takes nothing and
  /// returns None. A fire-immune mob takes no fire or lava damage, and
  /// returns None for it (four-creatures spec 8.4).
  ///
  /// # Panics
  ///
  /// When `amount` is NaN, through `DamageWindow::admit`.
  pub fn hurt(
    &mut self,
    src: &DamageSource,
    amount: f32,
    content: &Content,
  ) -> Option<HurtOutcome> {
    if self.health <= 0.0 {
      return None;
    }
    let fire = src.kind.is_fire() || src.kind == DamageType::Lava;
    if is_fire_immune(self.kind) && fire {
      return None;
    }
    // Fire Resistance refuses the damage of the fire category, as it
    // does for the player (Spec 10.9.2; R548).
    if src.kind.is_fire() && self.resists_fire() {
      return None;
    }
    let def = content.mob(self.kind);
    let bypass = src.kind.bypasses_invulnerability();
    let admitted = self.damage_window.admit(amount, bypass)?;
    let mut dealt = if src.kind.ignores_armor() {
      admitted
    } else {
      // Worn pieces add to the natural armour (R527).
      let (worn, toughness) = self.equipment.armor_totals(content);
      armored(admitted, def.armor + worn, toughness)
    };
    if !src.kind.bypasses_effects() {
      dealt *= self.effects.resistance_factor();
    }
    dealt = dealt.max(0.0);
    // R670: the enchantments of worn armour protect a creature as they do
    // the player (L4682).
    if !src.kind.bypasses_invulnerability() {
      let points = self.equipment.protection(src.kind);
      dealt = ArmorStats::protect(dealt, points);
    }
    self.health -= dealt;
    if dealt > 0.0 {
      // R574: every harm wakes a villager.
      if let Some(villager) = &mut self.villager {
        villager.day.struck = true;
      }
      self.react(src, def);
      if src.attacker_is_player {
        self.last_player_hit = PLAYER_CREDIT_TICKS;
        // R690: the last one who struck it is the one that it goes for.
        self.grudge = None;
      }
      // A zombie hurt by any cause may call one (spec 5.6: "a zombie
      // that is hurt"; R530). Until R530 only a hit by the player did.
      if self.kind == MobKind::Zombie {
        self.reinforce_call = true;
      }
    }
    let killed = self.health <= 0.0;
    if killed {
      self.health = 0.0;
    }
    Some(HurtOutcome {
      dealt,
      blocked: false,
      killed,
    })
  }

  /// The loot of a kill, rolled per entry (Spec 8.6.1, 8.6.2).
  ///
  /// An entry marked player-only needs `kill.by_player`. A burning mob
  /// drops the cooked form of an entry that is flagged for it. Counts
  /// below 1 drop nothing (R73). Each Looting level of the killer's
  /// weapon raises the largest count of each ordinary drop by 1 (spec
  /// 3.6; R530). APPROX: an ordinary drop is an entry that does not need
  /// a player's kill, and the wool of a sheep is not raised. A wither
  /// skeleton killed by a player drops its skull with chance 2.5 percent
  /// plus 1 point in 100 per level of Looting (spec 8.5), unless a
  /// charged creeper's blast killed it, since the head rule of the blast
  /// decides then (spec 7.5).
  ///
  /// # Panics
  ///
  /// When a sheep's wool entry runs on a mob without a wool colour, or
  /// a flagged food has no cooked form (L3670).
  pub(crate) fn loot(
    &self,
    kill: KillContext,
    content: &Content,
    rng: &mut Rng,
  ) -> Vec<ItemStack> {
    // A defender drops nothing: nothing can be farmed (design 11, R534).
    if self.defender.is_some() {
      return Vec::new();
    }
    let def = content.mob(self.kind);
    let mut stacks = Vec::new();
    for entry in def.loot {
      if entry.player_kill_only && !kill.by_player {
        continue;
      }
      if entry.condition == LootCondition::NotSheared && self.sheared {
        continue;
      }
      if !rng.chance(f64::from(entry.chance)) {
        continue;
      }
      let raised = entry.player_kill_only
        || matches!(entry.item, LootItem::OwnWoolColor);
      let more = if raised { 0 } else { i32::from(kill.looting) };
      let count =
        rng.range_i32(i32::from(entry.min), i32::from(entry.max) + more);
      if count < 1 {
        continue;
      }
      let kind = match entry.item {
        LootItem::Item(kind) => kind,
        LootItem::OwnWoolColor => {
          let colour = self.wool.expect("a sheep has a wool colour");
          ItemKind::Block(BlockKind::Wool(colour))
        }
      };
      let count = count as u8;
      let stack = if entry.cooks_when_burning && kill.on_fire {
        let raw = content.items.id(kind);
        let cooked = content
          .cooked(raw)
          .expect("a burning drop has a cooked form (L3670)");
        ItemStack::new(cooked, count, content)
      } else {
        ItemStack::of(kind, count, content)
      };
      stacks.push(stack);
    }
    if self.kind == MobKind::WitherSkeleton
      && kill.by_player
      && !kill.charged_blast
    {
      let chance = WITHER_SKULL_CHANCE
        + WITHER_SKULL_LOOTING_STEP * f64::from(kill.looting);
      if rng.chance(chance) {
        let skull = ItemKind::Head(HeadKind::WitherSkeleton);
        stacks.push(ItemStack::of(skull, 1, content));
      }
    }
    // Each carried or worn piece drops with chance 8.5 percent, and a point
    // in 100 more for each level of Looting (L4848; bow document, 10;
    // R691), to a player's kill only, with the durability it has left (spec
    // 5.7, 6.5, 8.5, 3.6; R527). APPROX: the spec does not say what
    // durability the piece has. A bow is worn by a random amount (bow
    // document, 10). One with the Curse of Vanishing never drops (R670).
    if kill.by_player {
      let chance = EQUIPMENT_DROP_CHANCE
        + EQUIPMENT_LOOTING_STEP * f64::from(kill.looting);
      for piece in self.equipment.pieces() {
        if piece.vanishes_on_death() {
          continue;
        }
        if rng.chance(chance) {
          stacks.push(Equipment::as_dropped(piece, content, rng));
        }
      }
    }
    stacks
  }

  /// The experience a kill drops (Spec 8.6.3).
  ///
  /// Only a kill credited to a player drops experience (L3734). A
  /// `Between` reward is rolled inclusively. A zombie baby gives 12 where
  /// an adult gives 5 (Spec 5.1).
  ///
  /// # Panics
  ///
  /// When a reward value does not fit in an `i32`.
  pub(crate) fn experience(
    &self,
    kill: KillContext,
    content: &Content,
    rng: &mut Rng,
  ) -> u32 {
    if !kill.by_player || self.defender.is_some() {
      return 0;
    }
    if self.is_zombie_baby() {
      return ZOMBIE_BABY_XP;
    }
    match content.mob(self.kind).xp {
      XpReward::None => 0,
      XpReward::Fixed(points) => points,
      XpReward::Between(low, high) => {
        let lo = i32::try_from(low).expect("xp reward fits i32");
        let hi = i32::try_from(high).expect("xp reward fits i32");
        rng.range_i32(lo, hi) as u32
      }
    }
  }

  /// Ticks the mob's status effects and queues their damage.
  ///
  /// Poison never takes a creature below `POISON_FLOOR`, as it never
  /// takes the player below it (Spec 10.9.2, L4931; R548). Until R548 the
  /// last point of a poisoned creature was taken too.
  fn tick_effects(&mut self, undead: bool) {
    let pulse = self.effects.tick(undead);
    self.health = (self.health + pulse.heal).min(self.max_health);
    let room = (self.health - doses::POISON_FLOOR).max(0.0);
    let poison = pulse.magic_damage.min(room);
    if poison > 0.0 {
      self.harm.push((DamageType::Magic, poison));
    }
  }

  /// Sets or clears the burn counter and queues the burning damage.
  ///
  /// Rain and water clear burning. A burning-daylight mob ignites under
  /// open sky while the monsters-burn condition holds (L208, L2056). A
  /// fire-immune mob never burns, so lava and fire set no counter for it
  /// (four-creatures spec 8.4).
  ///
  /// A creature that wears a helmet does not catch fire in the sun: the
  /// helmet loses durability in its place, with chance
  /// `HELMET_WEAR_CHANCE` each tick, and breaks at the end. The creature
  /// then burns as before (spec 5.4, 6.4; R527).
  fn tick_fire(
    &mut self,
    body: &mut Body,
    world: &World,
    burns: bool,
    rng: &mut Rng,
  ) {
    if is_fire_immune(self.kind) {
      body.fire_ticks = 0;
      return;
    }
    let pos = BlockPos::containing(body.pos);
    if body.in_water || world.is_raining_at(pos) {
      body.fire_ticks = 0;
    } else if body.fire_ticks <= 0
      && burns
      && world.clock.monsters_burn()
      && world.can_see_sky(pos)
    {
      if self.equipped(EquipmentSlot::Head).is_some() {
        self.wear_helmet(world.content(), rng);
      } else {
        body.fire_ticks = BURN_TICKS;
      }
    }
    if body.fire_ticks > 0 {
      if body.fire_ticks % BURN_PERIOD == 0 {
        self.harm.push((DamageType::OnFire, FIRE_DAMAGE));
      }
      body.fire_ticks -= 1;
    }
  }

  /// Wears the helmet by one point with chance `HELMET_WEAR_CHANCE`, and
  /// removes it when it breaks (spec 5.4; R527).
  fn wear_helmet(&mut self, content: &Content, rng: &mut Rng) {
    if !rng.chance(HELMET_WEAR_CHANCE) {
      return;
    }
    let mut helmet = self
      .equipment
      .set(EquipmentSlot::Head, None, content)
      .expect("the caller checked for a helmet");
    if !helmet.wear(1, content, rng) {
      self.equipment.set(EquipmentSlot::Head, Some(helmet), content);
    }
  }

  /// Queues the fall damage of a landing (L1939), where a fall `hurts`,
  /// which it does not in the End (R626), and adds the fall to a creeper's
  /// fuse (Spec 7.2).
  ///
  /// The caller skips fall-immune kinds (L4583).
  fn land(
    &mut self,
    distance: f64,
    on: Option<BlockStateId>,
    hurts: bool,
    content: &Content,
  ) {
    let factor = match on {
      Some(state) => {
        let block = content.blocks.block_of(state);
        content.blocks.def(block).fall_damage_factor
      }
      None => DEFAULT_FALL_FACTOR,
    };
    // Jump Boost raises the safe fall distance by 1 a level, as it does
    // for the player (Spec 10.9.2, L4583; R548).
    let raised = self.effects.safe_fall_bonus();
    // R574: a drop of three cells is a step on the way of a villager.
    let slack = if self.kind == MobKind::Villager {
      LANDING_SLACK
    } else {
      0.0
    };
    let points = fall_points(distance - raised - slack, factor);
    if hurts && points > 0.0 {
      self.harm.push((DamageType::Fall, points));
    }
    if let MobAttack::Explode { fuse, .. } = content.mob(self.kind).attack {
      self.swell = fall_swell(self.swell, distance, fuse);
    }
  }

  /// Makes a hit change the mob's goal (Spec 4.643, 8.3.3).
  ///
  /// An iron golem goes on with what it does: it runs from nothing, and
  /// nothing but the villagers' opinion makes the player its target
  /// (villager document, 9.3; APPROX: no document says what it does to a
  /// player who hits it; R576). A villager panics from every harm, not only
  /// from those that an animal runs from (villager document, 13.1: "when it
  /// is hurt"; R576), and its own tick lets it run (`EntityStore::flee`).
  fn react(&mut self, src: &DamageSource, def: &MobDef) {
    if self.kind == MobKind::IronGolem {
      return;
    }
    if self.kind == MobKind::Villager {
      let state = self.villager.as_deref_mut();
      let villager = state.expect("a villager has its state");
      villager.day.alarm.hurt(src.position);
      return;
    }
    if def.category.is_friendly() {
      if panics_on(src.kind) {
        self.brain = MobBrain::Panic { ticks: PANIC_TICKS };
        self.threat = src.position;
      }
    } else if src.attacker_is_player {
      self.brain = MobBrain::Hunt {
        target: EntityId::PLAYER,
      };
    }
  }

  /// The goal step of a creature that is not hunting (Spec 8.3.1).
  ///
  /// Idles, wanders, or runs. Returns the input and speed of the walk.
  fn roam(
    &mut self,
    body: &mut Body,
    rng: &mut Rng,
    speed: f64,
  ) -> (Vec3, f64) {
    match self.brain {
      MobBrain::Idle { cooldown } if cooldown > 0 => {
        self.brain = MobBrain::Idle {
          cooldown: cooldown - 1,
        };
        stand()
      }
      MobBrain::Idle { .. } => {
        self.brain = MobBrain::wander(body.pos, rng);
        stand()
      }
      MobBrain::Wander { goal, ticks } => {
        let dx = goal.x - body.pos.x;
        let dz = goal.z - body.pos.z;
        if ticks == 0 || Vec3::new(dx, 0.0, dz).length() < WANDER_ARRIVE {
          self.brain = MobBrain::idle(rng);
          stand()
        } else {
          self.brain = MobBrain::Wander {
            goal,
            ticks: ticks - 1,
          };
          walk(body, dx, dz, speed)
        }
      }
      MobBrain::Panic { ticks } => {
        if ticks == 0 {
          self.brain = MobBrain::idle(rng);
          return stand();
        }
        self.brain = MobBrain::Panic { ticks: ticks - 1 };
        let (dx, dz) = match self.threat {
          Some(from) => (body.pos.x - from.x, body.pos.z - from.z),
          None => (rng.next_f64() * 2.0 - 1.0, rng.next_f64() * 2.0 - 1.0),
        };
        walk(body, dx, dz, speed * PANIC_SPEED)
      }
      MobBrain::Hunt { .. } | MobBrain::Retreat { .. } => {
        unreachable!("combat goals are resolved before roaming")
      }
    }
  }

  /// The goal step of a tamed animal: it walks toward the player, its
  /// owner, and stands once within `OWNER_STOP` blocks (R433).
  fn follow(
    &self,
    body: &mut Body,
    ctx: &MobTickContext<'_>,
    speed: f64,
  ) -> (Vec3, f64) {
    let to = gap(body, ctx);
    if Vec3::new(to.x, 0.0, to.z).length() <= OWNER_STOP {
      return stand();
    }
    walk(body, to.x, to.z, speed)
  }

  /// The goal step of a hostile mob, which may hunt the player, and its
  /// prey when the store has found one (R576). A creeper has its own step,
  /// for its fuse and its flight (Spec 7.2).
  fn hostile(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    scare: Option<Vec3>,
    events: &mut Vec<EntityEvent>,
  ) -> (Vec3, f64) {
    if let MobAttack::Explode { .. } = def.attack {
      return self.creeper_step(id, body, ctx, def, scare, events);
    }
    let content = ctx.world.content();
    // A skeleton and a wither skeleton run from a wolf (four-creatures
    // spec 6.4, 8.4; R530), as a creeper runs from a cat, and do not
    // draw or strike while they run.
    if let Some(feet) =
      scare.filter(|feet| (*feet - body.pos).length() <= WOLF_SCARE_RANGE)
    {
      self.lower_bow(body);
      let away = body.pos - feet;
      return walk(body, away.x, away.z, def.movement_speed * FLIGHT_SPEED);
    }
    // One with a bow has its own way of fighting (R689).
    if let Some(kind) = self.bow_kind(content) {
      return self.shoot_it_out(body, ctx, def, kind);
    }
    self.lower_bow(body);
    // A creature that another one has struck goes for that one (R690).
    if let Some(foe) = self.foe_as_prey() {
      return self.chase(foe, body, def, content);
    }
    let dist = gap(body, ctx).length();
    // A witch has no attack yet, so nobody is its target (R576).
    let noticed = def.attack != MobAttack::None
      && self.notices(body, ctx, def, dist);
    if let Some(prey) = self.prey {
      // APPROX (R576): of the player and the prey it fights the nearer one,
      // but a player who has just hit it comes first (four-creatures spec
      // 3.2; R572).
      let nearer = (prey.feet - body.pos).length() < dist
        && self.last_player_hit == 0;
      if nearer || !noticed {
        return self.chase(prey, body, def, content);
      }
    }
    if !noticed {
      if matches!(
        self.brain,
        MobBrain::Hunt { .. } | MobBrain::Retreat { .. }
      ) {
        self.brain = MobBrain::idle(ctx.rng);
      }
      let speed = self.speed(def);
      return self.roam(body, ctx.rng, speed);
    }
    self.brain = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    self.hunt(id, body, ctx, def)
  }

  /// Whether the player is a target this tick (L343, L3536).
  ///
  /// Nothing is a target on Peaceful (Spec 2). A creative or spectator
  /// player, or a dead one, is never a target. A sneaking player is
  /// noticed at a shorter distance (Spec 3.2). APPROX: a mob also needs a
  /// clear line of sight to the player (see `sees_player`).
  ///
  /// A creature hurt by the player takes him as target (Spec 3.2, R572):
  /// while the credit of that hit runs, neither sneaking, invisibility nor
  /// a worn head cuts its range. APPROX: the spec gives no time, so the
  /// credit's own 100 ticks are taken. The full range still binds, since
  /// it is "the distance within which a creature can take a target" (Spec
  /// 2), and so does the line of sight.
  ///
  /// A player on his way home from a dream, or there with his eyes not yet
  /// open, is no target either, not even of one that he has hit
  /// (`Player::sheltered`; APPROX, R618). Nothing hurts him, and a creeper
  /// would blow up the bed that he wakes in.
  fn notices(
    &self,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
    dist: f64,
  ) -> bool {
    self.heeds(ctx, def, dist) && self.sees_player(body, ctx, def)
  }

  /// Whether the player, `dist` blocks away, is one whom the creature would
  /// go for if it saw him: all of `notices` but the line of sight. One with
  /// a bow asks this of a player who has gone behind cover (R689).
  fn heeds(
    &self,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
    dist: f64,
  ) -> bool {
    if ctx.world.difficulty == Difficulty::Peaceful {
      return false;
    }
    let player = &*ctx.player;
    let spared = player.abilities.invulnerable || player.sheltered;
    if player.dead || spared {
      return false;
    }
    let invisible = player.effects.get(StatusEffect::Invisibility).is_some();
    let range = notice_range(def.follow_range, invisible, player.sneaking);
    // A player who wears the head of the creature's own kind is noticed
    // at half the range (spec 3.2, 7.2; R530). APPROX: the half is taken
    // of the range after the sneaking and invisibility cuts, as they
    // compose.
    let range = if self.wears_own_head(player, ctx.world.content()) {
      range * OWN_HEAD_NOTICE_SHARE
    } else {
      range
    };
    let range = if self.last_player_hit > 0 {
      def.follow_range
    } else {
      range
    };
    dist <= range
  }

  /// Whether `player` wears the head of this creature's own kind (spec
  /// 3.2; R530).
  fn wears_own_head(&self, player: &Player, content: &Content) -> bool {
    player
      .inventory
      .equipment(EquipmentSlot::Head)
      .is_some_and(|worn| match worn.def(content).kind {
        ItemKind::Head(head) => head.mob() == self.kind,
        _ => false,
      })
  }

  /// Whether a clear line of sight joins the mob's eye and the player's.
  ///
  /// APPROX: the spec gives no line-of-sight rule; the user asked for no
  /// wall hacks. The ray ignores fluids, so any block outline on it hides
  /// the player.
  fn sees_player(
    &self,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
  ) -> bool {
    // APPROX (R540): a vex passes through walls and hunts the player
    // within its follow range whatever stands between, since the
    // description names no sight rule for it.
    if self.kind == MobKind::Vex {
      return true;
    }
    let eye = body.pos + Vec3::new(0.0, def.eye_height, 0.0);
    let target = ctx.player.eye_pos();
    ctx.world.raycast(eye, target, FluidMode::Ignore).is_none()
  }

  /// One tick of the hunt, by kind (Spec 8.3.3, 8.3.5).
  fn hunt(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
  ) -> (Vec3, f64) {
    let to = gap(body, ctx);
    match self.kind {
      // A skeleton without a bow walks up and hits by hand (spec 6.3; bow
      // document, 3). One with a bow never reaches `hunt` (R689).
      MobKind::Zombie
      | MobKind::Skeleton
      | MobKind::WitherSkeleton
      | MobKind::ZombieVillager => self.melee(id, body, ctx, def, to),
      // A creeper never reaches `hunt`, since `hostile` hands it to
      // `creeper_step` first, so this arm stands. A vex has its own step
      // (`vex_step`) and never reaches it either (R540).
      MobKind::Creeper | MobKind::Vex => stand(),
      // Friendly mobs roam or follow in `tick` and never reach `hunt`, so
      // these arms stand. A Villager (R430), the Wolf, Cat, and Horse
      // (R433), the Rabbit (R440), the Fox (R441), the Armadillo (R442),
      // the Llama (R444), and the Camel (R445) are friendly Creatures. The
      // Iron Golem is one too, and the Witch has no attack, so `hostile`
      // never sends it here (R576). The Mooshroom is friendly (R596).
      MobKind::Pig
      | MobKind::Cow
      | MobKind::Sheep
      | MobKind::Chicken
      | MobKind::Villager
      | MobKind::Wolf
      | MobKind::Cat
      | MobKind::Horse
      | MobKind::Rabbit
      | MobKind::Fox
      | MobKind::Armadillo
      | MobKind::Llama
      | MobKind::Camel
      | MobKind::IronGolem
      | MobKind::Witch
      | MobKind::Mooshroom => stand(),
    }
  }

  /// One tick of a vex (R540; game description 8.3.3: health 14, flying,
  /// attack 4, follow 16).
  ///
  /// With the player in its notice range it flies at the player, through
  /// whatever stands between, to `VEX_HOVER` blocks from the player's
  /// middle, and strikes when within `VEX_REACH` blocks, once every
  /// `MELEE_COOLDOWN` ticks, with the blow of the roster row. Without a
  /// target it drifts on level ground at a third of that speed, by the
  /// idle and wander goals of the others. The move is `VexFlight::step`:
  /// no collision, held inside the loaded world and its height.
  fn vex_step(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
  ) {
    // Speed and Slowness change its flight too (Spec 10.9.2; R548).
    let pace = def.movement_speed * self.effects.movement_factor();
    let dist = gap(body, ctx).length();
    if !self.notices(body, ctx, def, dist) {
      if matches!(self.brain, MobBrain::Hunt { .. }) {
        self.brain = MobBrain::idle(ctx.rng);
      }
      let drift = pace * VEX_DRIFT_SHARE;
      let (input, _) = self.roam(body, ctx.rng, drift);
      let wish = if input.z > 0.0 {
        let yaw = f64::from(body.yaw).to_radians();
        Vec3::new(-yaw.sin() * drift, 0.0, yaw.cos() * drift)
      } else {
        Vec3::ZERO
      };
      VexFlight::step(body, ctx.world, wish);
      return;
    }
    self.brain = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    let middle = Vec3::new(0.0, 0.5 * body.params.height, 0.0);
    let player = &ctx.player.body;
    let aim = player.pos + Vec3::new(0.0, 0.5 * player.params.height, 0.0);
    let to = aim - (body.pos + middle);
    face(body, to.x, to.z);
    let reach = to.length();
    let wish = if reach > VEX_HOVER {
      VexFlight::toward(
        Vec3::ZERO,
        to * ((reach - VEX_HOVER) / reach),
        pace,
      )
    } else {
      Vec3::ZERO
    };
    VexFlight::step(body, ctx.world, wish);
    if reach <= VEX_REACH && self.attack_cooldown == 0 {
      let damage = self.blow_damage(def, ctx.world.content());
      self.strike_player(id, body, ctx, damage);
      self.attack_cooldown = MELEE_COOLDOWN;
    }
  }

  /// Walks at the player and strikes when within reach (Spec 8.3.3).
  fn melee(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    to: Vec3,
  ) -> (Vec3, f64) {
    let damage = self.blow_damage(def, ctx.world.content());
    let in_reach = to.length() <= MELEE_REACH;
    let motion = if in_reach {
      face(body, to.x, to.z);
      stand()
    } else {
      walk(body, to.x, to.z, self.speed(def))
    };
    if in_reach && self.attack_cooldown == 0 {
      let outcome = self.strike_player(id, body, ctx, damage);
      // A blow that lands withers the player (four-creatures spec 8.3).
      if outcome.dealt > 0.0 && self.kind == MobKind::WitherSkeleton {
        ctx.player.wither();
      }
      self.attack_cooldown = MELEE_COOLDOWN;
    }
    motion
  }

  /// Strikes the player for `damage` points from where the creature stands,
  /// and says what the blow did.
  ///
  /// A blow that his shield stops throws the creature back a little, along
  /// the way it came, with `SHIELD_KNOCKBACK` (APPROX, R650), and one with
  /// an axe puts his shield out of use (L2546, by
  /// `Equipment::disables_shield`).
  fn strike_player(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    damage: f32,
  ) -> HurtOutcome {
    let content = ctx.world.content();
    let src = DamageSource::new(DamageType::MobAttack)
      .by(id, false)
      .at(body.pos);
    let axe = self.equipment.disables_shield(content);
    let outcome =
      ctx.player.take_blow(&src, damage, axe, ctx.world, ctx.rng);
    if outcome.blocked {
      let back = body.pos - ctx.player.body.pos;
      let push = along(back.x, back.z, SHIELD_KNOCKBACK, ctx.rng);
      let resistance = self.knockback_resistance(content);
      knock(body, push, SHIELD_KNOCKBACK, resistance);
      self.reel();
    }
    outcome
  }

  /// The points of one blow by hand on Normal, before the difficulty rule
  /// (spec 3.4, 5.3, 6.3, 8.3; R527).
  ///
  /// The blow is the hand figure plus the figure of the weapon in the
  /// main hand (`Equipment::weapon_figure`, the item's added damage,
  /// which already contains the bonus of its material). The
  /// hand figure is the roster's melee damage, 3 for a zombie, and 2 for
  /// a skeleton that has no bow. APPROX: the spec marks the weapon's
  /// addition (V) and gives no formula, so the sum is ours.
  ///
  /// The roster's 8 of a wither skeleton is the figure with its stone
  /// sword (spec 8.3), so its hand figure is 8 less the stone sword's 4,
  /// which is 4. A wither skeleton with its stone sword thus deals 8 as
  /// before, with another weapon the sum, and with an empty hand 4.
  ///
  /// # Panics
  ///
  /// When the roster row has no melee attack and the kind is not a
  /// skeleton.
  fn blow_damage(&self, def: &MobDef, content: &Content) -> f32 {
    let hand = match (def.attack, self.kind) {
      (MobAttack::Melee { damage }, MobKind::WitherSkeleton) => {
        let stone = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone);
        damage - Equipment::figure_of_kind(stone, content)
      }
      (MobAttack::Melee { damage }, _) => damage,
      (MobAttack::Bow, MobKind::Skeleton) => BOWLESS_DAMAGE,
      _ => panic!("{:?} has no melee attack in the roster", self.kind),
    };
    // Strength adds 3 a level and Weakness takes 4 a level, and a blow
    // never falls below 0 (Spec 10.9.2; R548).
    let blow = hand + self.equipment.weapon_figure(content);
    (blow + self.effects.attack_bonus()).max(0.0)
  }

  /// One tick of a creeper: its fuse, its flight from a cat, and its walk
  /// (Spec 7.2, 7.4).
  ///
  /// The fuse runs while it is forced, or while the player is noticed
  /// within `SWELL_RANGE`, or while a lit fuse is held within
  /// `CANCEL_RANGE`. Otherwise the fuse is cancelled and unwinds by one
  /// tick each tick, and it can start again (Spec 7.2). A cat within
  /// `CAT_SCARE_RANGE` sends the creeper fleeing, and its fuse does not
  /// run that tick (APPROX, see `CAT_SCARE_RANGE`).
  ///
  /// # Panics
  ///
  /// When the roster row of the creeper has no explosion.
  fn creeper_step(
    &mut self,
    id: EntityId,
    body: &mut Body,
    ctx: &mut MobTickContext<'_>,
    def: &MobDef,
    cat: Option<Vec3>,
    events: &mut Vec<EntityEvent>,
  ) -> (Vec3, f64) {
    let MobAttack::Explode { fuse, .. } = def.attack else {
      panic!("{:?} has no explosion in the roster", self.kind);
    };
    let to = gap(body, ctx);
    let dist = to.length();
    let noticed = self.notices(body, ctx, def, dist);
    if noticed {
      self.brain = MobBrain::Hunt {
        target: EntityId::PLAYER,
      };
    } else if matches!(
      self.brain,
      MobBrain::Hunt { .. } | MobBrain::Retreat { .. }
    ) {
      self.brain = MobBrain::idle(ctx.rng);
    }
    let scare = cat.filter(|feet| {
      (*feet - body.pos).length() <= CAT_SCARE_RANGE
    });
    let holds = noticed
      && (dist <= SWELL_RANGE || (self.lit && dist <= CANCEL_RANGE));
    let running = self.forced || (scare.is_none() && holds);
    // The creeper hisses when the fuse starts (spec 7.2; R530): on the
    // tick the fuse runs where it did not run before. A fuse that was
    // cancelled and starts again hisses again.
    if running && !self.lit {
      events.push(EntityEvent::Hissed { id, at: body.pos });
    }
    self.lit = running;
    if running {
      self.swell = self.swell.saturating_add(1);
      if self.swell >= fuse {
        if noticed {
          face(body, to.x, to.z);
        }
        self.detonate(id, body, ctx, def, events);
        return stand();
      }
    } else {
      self.swell = (self.swell - 1).max(0);
    }
    if let Some(feet) = scare {
      let away = body.pos - feet;
      return walk(body, away.x, away.z, def.movement_speed * FLIGHT_SPEED);
    }
    if !noticed {
      if self.forced {
        return stand();
      }
      let speed = self.speed(def);
      return self.roam(body, ctx.rng, speed);
    }
    if dist <= SWELL_RANGE {
      face(body, to.x, to.z);
      return stand();
    }
    walk(body, to.x, to.z, def.movement_speed)
  }

  /// Emits the blast of a detonating creeper and ends the creeper.
  ///
  /// A charged creeper has power 6, twice the power 3 of an ordinary one
  /// (Spec 7.3, 7.5). Blocks break only when `mob_griefing` is on, which
  /// is the world setting of Spec 7.3, and decay when
  /// `mob_explosion_decay` is on.
  fn detonate(
    &mut self,
    id: EntityId,
    body: &Body,
    ctx: &MobTickContext<'_>,
    def: &MobDef,
    events: &mut Vec<EntityEvent>,
  ) {
    let MobAttack::Explode { power, .. } = def.attack else {
      panic!("{:?} has no explosion in the roster", self.kind);
    };
    let radius = if self.charged { power * 2.0 } else { power };
    let center = body.pos + Vec3::new(0.0, def.height * 0.5, 0.0);
    let rules = &ctx.world.rules;
    let griefing = matches!(
      rules.get(GameRuleKey::MobGriefing),
      GameRuleValue::Bool(true)
    );
    let decay = matches!(
      rules.get(GameRuleKey::MobExplosionDecay),
      GameRuleValue::Bool(true)
    );
    let interaction = match (griefing, decay) {
      (false, _) => ExplosionInteraction::Keep,
      (true, false) => ExplosionInteraction::Destroy,
      (true, true) => ExplosionInteraction::DestroyWithDecay,
    };
    let source = DamageSource::new(DamageType::Explosion)
      .by(id, false)
      .at(center);
    events.push(EntityEvent::Exploded(Explosion {
      center,
      radius,
      fire: false,
      interaction,
      source,
    }));
    self.health = 0.0;
    self.death_ticks = DEATH_TICKS;
  }
}

/// Whether fire and lava never hurt a mob of `kind` (four-creatures spec
/// 8.4). Only the wither skeleton is immune in v1. The roster row has no
/// field for it, since the spec names no other fire-immune creature.
fn is_fire_immune(kind: MobKind) -> bool {
  kind == MobKind::WitherSkeleton
}

/// Stands still: no walk, no input.
fn stand() -> (Vec3, f64) {
  (Vec3::ZERO, 0.0)
}

/// Turns to face (`dx`, `dz`) and walks forward at `speed`.
fn walk(body: &mut Body, dx: f64, dz: f64, speed: f64) -> (Vec3, f64) {
  face(body, dx, dz);
  (Vec3::new(0.0, 0.0, 1.0), speed)
}

/// Turns the body to face (`dx`, `dz`), keeping the yaw when that
/// direction is empty. Yaw 0 faces +Z (architecture 4.4).
pub(crate) fn face(body: &mut Body, dx: f64, dz: f64) {
  if dx * dx + dz * dz > 0.0 {
    body.prev_yaw = body.yaw;
    body.yaw = (-dx).atan2(dz).to_degrees() as f32;
  }
}

/// The vector from the mob to the player's feet.
fn gap(body: &Body, ctx: &MobTickContext<'_>) -> Vec3 {
  ctx.player.body.pos - body.pos
}

/// The distance at which a mob notices the player: the follow range, cut
/// to `SNEAK_NOTICE_RANGE` while the player sneaks (Spec 3.2), and then
/// to `INVISIBLE_NOTICE_SHARE` of that while the player is invisible
/// (Spec 10.9.2).
fn notice_range(follow_range: f64, invisible: bool, sneaking: bool) -> f64 {
  let range = if sneaking {
    follow_range.min(SNEAK_NOTICE_RANGE)
  } else {
    follow_range
  };
  if invisible {
    range * INVISIBLE_NOTICE_SHARE
  } else {
    range
  }
}

/// The fuse of a creeper after a fall of `distance` blocks (Spec 7.2).
///
/// The fall adds `FALL_TICKS_PER_BLOCK` ticks for each block, but the fuse
/// stops `FALL_SHORT` ticks short of its full length, `fuse`. A fuse
/// already at or past that point keeps its value. APPROX: the spec gives
/// the rate and no rounding, so a part of a tick is dropped.
fn fall_swell(swell: i32, distance: f64, fuse: i32) -> i32 {
  let cap = fuse - FALL_SHORT;
  if swell >= cap {
    return swell;
  }
  let added = (FALL_TICKS_PER_BLOCK * distance).floor() as i32;
  swell.saturating_add(added).min(cap)
}

/// A direction drawn uniformly inside the cone of half-angle `half_deg`
/// degrees around the unit vector `axis`, for the player's bow (R553). A
/// creature's shot strays by the rule of its own document (R690).
///
/// APPROX: the spec says the aim scatters but gives no distribution, so
/// the cosine of the angle from the axis is uniform over the cone.
pub(crate) fn scatter(axis: Vec3, half_deg: f64, rng: &mut Rng) -> Vec3 {
  let cos_min = half_deg.to_radians().cos();
  let cos_t = 1.0 - rng.next_f64() * (1.0 - cos_min);
  let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
  let turn = rng.next_f64() * std::f64::consts::TAU;
  let helper = if axis.x.abs() < 0.9 {
    Vec3::new(1.0, 0.0, 0.0)
  } else {
    Vec3::new(0.0, 1.0, 0.0)
  };
  let u = axis.cross(helper).normalized();
  let v = axis.cross(u);
  axis * cos_t + (u * turn.cos() + v * turn.sin()) * sin_t
}

/// Damage left after armour (L2556): the natural armour and the worn
/// pieces, with the toughness of the worn pieces (R527).
fn armored(amount: f32, armor: f32, toughness: f32) -> f32 {
  let divisor = DIVISOR_BASE + toughness / TOUGHNESS_PER_UNIT;
  let effective = (armor - amount / divisor)
    .max(armor * EFFECTIVE_FLOOR)
    .min(EFFECTIVE_CAP);
  amount * (1.0 - effective / ARMOR_SCALE)
}

/// Fall damage of a landing: the excess over the safe distance, rounded
/// up, scaled by the landing factor (L1939).
fn fall_points(distance: f64, factor: f32) -> f32 {
  let excess = distance - SAFE_FALL;
  if excess <= 0.0 {
    0.0
  } else {
    excess.ceil() as f32 * factor
  }
}

/// Reads the R447 fields of a state record, each within its range.
///
/// # Errors
///
/// `CodecError` for truncated data or a value out of its range.
fn read_state_fields(
  r: &mut BinReader<'_>,
) -> Result<(i32, i32, i32, bool, i32, bool), CodecError> {
  let love_ticks = in_range(r.i32()?, "love ticks", 0, LOVE_TICKS)?;
  let breed_cooldown =
    in_range(r.i32()?, "breed cooldown", 0, BREED_COOLDOWN)?;
  let growth = in_range(r.i32()?, "baby growth", -BABY_TICKS, 0)?;
  let tamed = r.bool()?;
  let temper = in_range(r.i32()?, "temper", 0, HORSE_TEMPER_MAX)?;
  let saddled = r.bool()?;
  Ok((love_ticks, breed_cooldown, growth, tamed, temper, saddled))
}

/// Checks a value read from a save against its range (R447).
///
/// # Errors
///
/// `CodecError::InvalidValue` when `value` lies outside `min..=max`.
fn in_range(
  value: i32,
  what: &'static str,
  min: i32,
  max: i32,
) -> Result<i32, CodecError> {
  if (min..=max).contains(&value) {
    Ok(value)
  } else {
    Err(CodecError::InvalidValue {
      what,
      value: u64::from(value as u32),
    })
  }
}

/// Writes the active effects of a mob, one instance at a time.
fn encode_effects(effects: &ActiveEffects, w: &mut BinWriter) {
  let all = effects.all();
  let count = u32::try_from(all.len()).expect("effect count fits u32");
  w.u32(count);
  for instance in all {
    encode_effect(instance, w);
  }
}

/// Writes one effect instance, including a hidden one behind it.
fn encode_effect(instance: &EffectInstance, w: &mut BinWriter) {
  w.u8(encode_index(&StatusEffect::ALL, &instance.effect));
  w.u8(instance.amplifier);
  match instance.duration {
    Some(ticks) => {
      w.bool(true);
      w.u32(ticks);
    }
    None => w.bool(false),
  }
  w.bool(instance.ambient);
  w.bool(instance.show_particles);
  w.bool(instance.show_icon);
  match &instance.hidden {
    Some(hidden) => {
      w.bool(true);
      encode_effect(hidden, w);
    }
    None => w.bool(false),
  }
  w.u32(instance.elapsed);
}

/// Reads a mob's active effects.
///
/// # Errors
///
/// `CodecError` for truncated data, an unknown effect, or an effect that
/// does not start on its own (two instances of one effect).
fn decode_effects(
  r: &mut BinReader<'_>,
) -> Result<ActiveEffects, CodecError> {
  let mut effects = ActiveEffects::new();
  let count = r.u32()?;
  for _ in 0..count {
    let instance = decode_effect(r)?;
    if !effects.add(instance) {
      return Err(CodecError::InvalidValue {
        what: "active effect",
        value: u64::from(count),
      });
    }
  }
  Ok(effects)
}

/// Reads one effect instance, including a hidden one behind it.
/// The Regeneration a villager gets when it levels up: 200 ticks, which is
/// 10 seconds (L3126).
fn villager_regeneration() -> EffectInstance {
  EffectInstance {
    effect: StatusEffect::Regeneration,
    amplifier: 0,
    duration: Some(200),
    ambient: false,
    show_particles: true,
    show_icon: true,
    hidden: None,
    elapsed: 0,
  }
}

fn decode_effect(
  r: &mut BinReader<'_>,
) -> Result<EffectInstance, CodecError> {
  let effect = decode_index(&StatusEffect::ALL, r.u8()?)?;
  let amplifier = r.u8()?;
  let duration = if r.bool()? { Some(r.u32()?) } else { None };
  let ambient = r.bool()?;
  let show_particles = r.bool()?;
  let show_icon = r.bool()?;
  let hidden = if r.bool()? {
    Some(Box::new(decode_effect(r)?))
  } else {
    None
  };
  let elapsed = r.u32()?;
  Ok(EffectInstance {
    effect,
    amplifier,
    duration,
    ambient,
    show_particles,
    show_icon,
    hidden,
    elapsed,
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_content::FoodKind;
  use haiku_content::{
    Profession, StatusEffect as Effect, TradeSwitches, VillagerType,
  };
  use haiku_items::{PlayerInventory, TradeList};
  use haiku_player::{BodyParams, GameMode, Player};
  use haiku_content::RockKind;
  use haiku_core::{ChunkPos, DimensionHeights, CHUNK_WIDTH};
  use haiku_world::{Chunk, SetBlockFlags};
  use haiku_content::Biome;
  use crate::arrow::{Arrow, ARROW_SIZE, SHOT_RULES};
  use crate::bow_rules::SHOT_SPEED;
  use crate::natural_spawner::tests::{floor_world, sealed_world};
  use crate::projectile::{fly, FlightStep};

  /// A function that sets one field of a mob in a test case.
  type Setter = fn(&mut Mob);

  fn sample(kind: MobKind, seed: u64) -> Mob {
    let mut rng = Rng::new(seed);
    Mob::new(kind, Content::get(), &mut rng)
  }

  fn kill(by_player: bool, on_fire: bool) -> KillContext {
    KillContext {
      by_player,
      on_fire,
      looting: 0,
      charged_blast: false,
    }
  }

  /// An adult zombie from `seed`: the baby roll is undone, so that the
  /// test sees the adult rules (Spec 5.1).
  fn adult_zombie(seed: u64) -> Mob {
    let mut zombie = sample(MobKind::Zombie, seed);
    zombie.growth = 0;
    zombie
  }

  /// The first zombie baby in 500 seeds, since 1 in 20 is one (Spec 5.1).
  fn baby_zombie() -> Mob {
    (0..500)
      .map(|seed| sample(MobKind::Zombie, seed))
      .find(Mob::is_baby)
      .expect("a baby in 500 zombies (Spec 5.1)")
  }

  /// An effect of `effect` for 200 ticks, at amplifier 0.
  fn timed(effect: Effect) -> EffectInstance {
    EffectInstance {
      effect,
      amplifier: 0,
      duration: Some(200),
      ambient: false,
      show_particles: true,
      show_icon: true,
      hidden: None,
      elapsed: 0,
    }
  }

  #[test]
  fn armor_follows_the_spec_formula() {
    assert_eq!(armored(4.0, 0.0, 0.0), 4.0);
    assert!((armored(4.0, 20.0, 0.0) - 1.12).abs() < 1e-5);
    assert!((armored(4.0, 2.0, 0.0) - 3.936).abs() < 1e-5);
  }

  #[test]
  fn falls_are_free_within_the_safe_distance() {
    assert_eq!(fall_points(3.0, 1.0), 0.0);
    assert_eq!(fall_points(3.5, 1.0), 1.0);
    assert!((fall_points(5.5, 0.2) - 0.6).abs() < 1e-6);
  }

  #[test]
  fn a_fresh_zombie_has_20_health_in_500_seeds() {
    for seed in 0..500 {
      let zombie = sample(MobKind::Zombie, seed);
      assert_eq!(zombie.max_health(), 20.0, "seed {seed} (Spec 5.1)");
      assert_eq!(zombie.health, 20.0, "seed {seed} (Spec 5.1)");
    }
  }

  #[test]
  fn a_retired_leader_byte_decodes_to_a_zombie_with_20_health() {
    let zombie = sample(MobKind::Zombie, 9);
    let mut w = BinWriter::new();
    zombie.encode(&mut w);
    let mut bytes = w.into_bytes();
    // The record ends with the leader flag, the threat flag and the
    // strafe flag. A fresh zombie has no threat, so its flag is false.
    let leader_at = bytes.len() - 3;
    assert_eq!(bytes[leader_at], 0, "encode writes the retired flag false");
    assert_eq!(bytes[leader_at + 1], 0, "a fresh zombie has no threat");
    bytes[leader_at] = 1;
    let mut r = BinReader::new(&bytes);
    let mob = Mob::decode(&mut r).expect("decodes").expect("a live kind");
    r.finish().expect("the record is read in full");
    assert_eq!(mob.kind, MobKind::Zombie);
    assert_eq!(mob.max_health(), 20.0);
  }

  #[test]
  fn s9_persistent_flag_round_trips_through_encode_and_decode() {
    assert!(!sample(MobKind::Zombie, 12).persistent, "Mob::new sets it");
    let mut zombie = adult_zombie(12);
    zombie.persistent = true;
    let mut w = BinWriter::new();
    zombie.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let loaded = Mob::decode(&mut r).expect("decodes").expect("a live kind");
    r.finish().expect("the record is read in full");
    assert_eq!(loaded.kind, MobKind::Zombie);
    assert!(loaded.persistent, "the saved flag was lost");
  }

  #[test]
  fn sheep_roll_a_wool_colour_and_others_do_not() {
    assert!(sample(MobKind::Sheep, 1).wool.is_some());
    assert!(sample(MobKind::Pig, 1).wool.is_none());
  }

  #[test]
  fn experience_needs_a_player_kill() {
    let mut rng = Rng::new(9);
    let zombie = adult_zombie(9);
    let content = Content::get();
    assert_eq!(zombie.experience(kill(true, false), content, &mut rng), 5);
    assert_eq!(zombie.experience(kill(false, false), content, &mut rng), 0);
  }

  #[test]
  fn animal_experience_stays_between_one_and_three() {
    let mut rng = Rng::new(4);
    let pig = sample(MobKind::Pig, 4);
    for _ in 0..100 {
      let xp = pig.experience(kill(true, false), Content::get(), &mut rng);
      assert!((1..=3).contains(&xp));
    }
  }

  #[test]
  fn spec_1_a_villager_is_saved_in_slot_eight() {
    let villager = sample(MobKind::Villager, 3);
    let mut w = BinWriter::new();
    villager.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes[0], 8, "the Villager keeps its old save slot");
  }

  #[test]
  fn spec_1_a_mob_in_the_retired_slot_decodes_to_none() {
    let creeper = sample(MobKind::Creeper, 3);
    let mut w = BinWriter::new();
    creeper.encode(&mut w);
    let mut bytes = w.into_bytes();
    assert_eq!(bytes[0], 6, "the Creeper keeps its old save slot");
    bytes[0] = 7;
    let mut r = BinReader::new(&bytes);
    assert!(Mob::decode(&mut r).expect("decodes").is_none());
    r.finish().expect("the retired record is read in full");
  }

  #[test]
  fn a_burning_pig_drops_cooked_pork() {
    let content = Content::get();
    let raw = content.items.id(ItemKind::Food(FoodKind::Porkchop));
    let cooked = content.cooked(raw).expect("porkchop cooks (L3670)");
    let pig = sample(MobKind::Pig, 5);
    let mut rng = Rng::new(5);
    let loot = pig.loot(kill(false, true), content, &mut rng);
    assert_eq!(loot.len(), 1);
    assert_eq!(loot[0].item, cooked);
    assert!((1..=3).contains(&loot[0].count));
  }

  #[test]
  fn a_fatal_hit_reports_the_kill_and_clamps_health() {
    let content = Content::get();
    let mut zombie = sample(MobKind::Zombie, 6);
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let out = zombie
      .hurt(&src, 1000.0, content)
      .expect("a full hit is admitted");
    assert!(out.killed);
    assert_eq!(zombie.health, 0.0);
    assert!(zombie.hurt(&src, 1.0, content).is_none());
  }

  #[test]
  fn an_animal_runs_when_struck() {
    let content = Content::get();
    let mut pig = sample(MobKind::Pig, 7);
    let src =
      DamageSource::new(DamageType::MobAttack).by(EntityId(3), false);
    pig.hurt(&src, 1.0, content);
    assert!(matches!(pig.brain, MobBrain::Panic { .. }));
  }

  /// A physics body for `kind` at `feet`, with the roster sizes and
  /// the spec step height 0.6 and gravity 0.08 (L3313).
  fn body_of(kind: MobKind, feet: Vec3, content: &Content) -> Body {
    let def = content.mob(kind);
    let params = BodyParams {
      width: def.width,
      height: def.height,
      eye_height: def.eye_height,
      gravity: 0.08,
      step_height: 0.6,
      fall_immune: def.fall_immune,
      fire_immune: is_fire_immune(kind),
    };
    Body::new(feet, params)
  }

  #[test]
  fn a_creeper_detonates_on_the_thirtieth_tick_in_range() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(2.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(2);
    let mut creeper = sample(MobKind::Creeper, 2);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(MobKind::Creeper, feet, content);
    let mut ticks = 0;
    let mut blasts = 0;
    while blasts == 0 && ticks < 60 {
      ticks += 1;
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      for event in creeper.tick(EntityId(1), &mut body, &mut ctx, None) {
        if matches!(event, EntityEvent::Exploded(_)) {
          blasts += 1;
        }
      }
    }
    assert_eq!(blasts, 1);
    assert_eq!(ticks, 30);
    assert!(creeper.is_removable());
    assert!(creeper.take_harm().is_empty());
  }

  /// One tick of `creeper` with its feet at `feet`, the player's feet at
  /// `player_feet` and the nearest cat at `cat`, all in `world`. Returns
  /// the events of the tick and the creeper's body after it (Spec 7.2,
  /// 7.4). The creeper starts in the air, see `creeper_tick_at`.
  fn creeper_tick(
    creeper: &mut Mob,
    world: &mut World,
    feet: Vec3,
    player_feet: Vec3,
    cat: Option<Vec3>,
  ) -> (Vec<EntityEvent>, Body) {
    creeper_tick_at(creeper, world, feet, player_feet, cat, false)
  }

  /// As `creeper_tick`, but the creeper starts `grounded` or in the air.
  ///
  /// A body built by `Body::new` starts in the air, where the walk
  /// accelerates at a fixed rate and ignores the speed (Spec 5.3.1). A
  /// speed comparison is therefore only made from the ground.
  fn creeper_tick_at(
    creeper: &mut Mob,
    world: &mut World,
    feet: Vec3,
    player_feet: Vec3,
    cat: Option<Vec3>,
    grounded: bool,
  ) -> (Vec<EntityEvent>, Body) {
    let content = Content::get();
    let mut player = Player::new(player_feet, GameMode::Survival, content);
    let mut rng = Rng::new(21);
    let mut body = body_of(MobKind::Creeper, feet, content);
    body.on_ground = grounded;
    let mut ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let events = creeper.tick(EntityId(1), &mut body, &mut ctx, cat);
    (events, body)
  }

  /// How many blasts `events` hold (Spec 7.3).
  fn blasts_in(events: &[EntityEvent]) -> usize {
    events
      .iter()
      .filter(|event| matches!(event, EntityEvent::Exploded(_)))
      .count()
  }

  #[test]
  fn spec_7_2_a_lit_fuse_holds_at_6_5_and_is_cancelled_at_7_5() {
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 22);
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let near = Vec3::new(2.5, 63.0, 0.5);
    for _ in 0..3 {
      creeper_tick(&mut creeper, &mut world, feet, near, None);
    }
    assert_eq!(creeper.swell, 3, "three ticks within 3 blocks");
    let held = Vec3::new(7.0, 63.0, 0.5);
    creeper_tick(&mut creeper, &mut world, feet, held, None);
    assert_eq!(creeper.swell, 4, "a lit fuse holds at 6.5 blocks");
    let gone = Vec3::new(8.0, 63.0, 0.5);
    creeper_tick(&mut creeper, &mut world, feet, gone, None);
    assert_eq!(creeper.swell, 3, "a fuse cancelled at 7.5 unwinds");
  }

  #[test]
  fn spec_7_2_a_wall_that_breaks_sight_cancels_the_fuse() {
    let mut world = room(true);
    let mut creeper = sample(MobKind::Creeper, 23);
    let feet = Vec3::new(3.5, 63.0, 0.5);
    let near = Vec3::new(4.5, 63.0, 0.5);
    for _ in 0..5 {
      creeper_tick(&mut creeper, &mut world, feet, near, None);
    }
    assert_eq!(creeper.swell, 5, "five ticks in sight");
    let hidden = Vec3::new(6.5, 63.0, 0.5);
    creeper_tick(&mut creeper, &mut world, feet, hidden, None);
    assert_eq!(creeper.swell, 4, "the lost sight cancels the fuse");
  }

  #[test]
  fn spec_7_2_an_unwinding_fuse_counts_down_and_can_restart() {
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 24);
    creeper.swell = 10;
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let far = Vec3::new(10.5, 63.0, 0.5);
    for want in (0..10).rev() {
      creeper_tick(&mut creeper, &mut world, feet, far, None);
      assert_eq!(creeper.swell, want, "one step down per tick");
    }
    creeper_tick(&mut creeper, &mut world, feet, far, None);
    assert_eq!(creeper.swell, 0, "the fuse stops at 0");
    creeper.swell = 5;
    let near = Vec3::new(2.5, 63.0, 0.5);
    creeper_tick(&mut creeper, &mut world, feet, near, None);
    assert_eq!(creeper.swell, 6, "a cancelled fuse can start again");
  }

  #[test]
  fn spec_7_2_a_fall_of_10_blocks_adds_15_ticks() {
    assert_eq!(fall_swell(0, 10.0, 30), 15);
    assert_eq!(fall_swell(4, 10.0, 30), 19, "the fall adds to the fuse");
  }

  #[test]
  fn spec_7_2_a_fall_of_20_blocks_sets_the_fuse_to_25() {
    assert_eq!(fall_swell(0, 20.0, 30), 25);
    assert_eq!(fall_swell(27, 1.0, 30), 27, "a longer fuse is kept");
  }

  #[test]
  fn spec_7_2_a_creeper_that_falls_20_blocks_blasts_5_ticks_later() {
    let content = Content::get();
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 25);
    creeper.land(20.0, None, true, content);
    assert_eq!(creeper.swell, 25, "a 20 block fall reaches fuse minus 5");
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let near = Vec3::new(2.5, 63.0, 0.5);
    let mut ticks = 0;
    let mut blasts = 0;
    while blasts == 0 && ticks < 60 {
      ticks += 1;
      let (events, _) =
        creeper_tick(&mut creeper, &mut world, feet, near, None);
      blasts += blasts_in(&events);
    }
    assert_eq!(ticks, 5, "the blast comes 5 ticks after landing");
    assert_eq!(blasts, 1);
  }

  #[test]
  fn r626_a_fall_that_does_not_hurt_still_adds_to_the_fuse() {
    let content = Content::get();
    for hurts in [true, false] {
      let mut creeper = sample(MobKind::Creeper, 25);
      creeper.land(20.0, None, hurts, content);
      assert_eq!(creeper.swell, 25, "falls hurt: {hurts}");
      assert_eq!(creeper.take_harm().is_empty(), !hurts);
    }
  }

  #[test]
  fn spec_7_5_a_charged_creeper_blasts_with_power_6_and_no_kill() {
    let content = Content::get();
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 26);
    creeper.charged = true;
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let near = Vec3::new(2.5, 63.0, 0.5);
    let mut radius = None;
    for _ in 0..30 {
      let (events, _) =
        creeper_tick(&mut creeper, &mut world, feet, near, None);
      for event in events {
        if let EntityEvent::Exploded(blast) = event {
          radius = Some(blast.radius);
        }
      }
    }
    assert_eq!(radius, Some(6.0), "a charged creeper has power 6");
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    assert!(
      creeper.hurt(&src, 5.0, content).is_none(),
      "a detonated creeper is no kill, so it drops nothing"
    );
  }

  #[test]
  fn spec_7_4_a_creeper_flees_a_near_cat_faster_than_it_chases() {
    // The cat stands west of the creeper, so the flight and the chase
    // both go east. A creeper at x 0.5 would flee into the chunk edge.
    // Both stand on the floor, where the walk speed applies (Spec 5.3.1).
    let mut world = room(false);
    let feet = Vec3::new(6.5, 63.0, 0.5);
    let player = Vec3::new(10.5, 63.0, 0.5);
    let cat = Vec3::new(4.5, 63.0, 0.5);
    let mut chaser = sample(MobKind::Creeper, 27);
    let (_, chased) =
      creeper_tick_at(&mut chaser, &mut world, feet, player, None, true);
    let mut runner = sample(MobKind::Creeper, 27);
    let (_, fled) = creeper_tick_at(
      &mut runner,
      &mut world,
      feet,
      player,
      Some(cat),
      true,
    );
    let chase = chased.pos.x - feet.x;
    let flight = fled.pos.x - feet.x;
    assert!(chase > 0.0, "the chase goes toward the player");
    assert!(flight > 0.0, "the flight goes away from the cat");
    assert!(flight > chase, "a flight is faster than a chase");
  }

  #[test]
  fn spec_7_4_a_cat_at_6_5_blocks_does_not_scare_a_creeper() {
    let mut world = room(false);
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let player = Vec3::new(10.5, 63.0, 0.5);
    let cat = Vec3::new(7.0, 63.0, 0.5);
    let mut creeper = sample(MobKind::Creeper, 27);
    let (_, moved) =
      creeper_tick(&mut creeper, &mut world, feet, player, Some(cat));
    assert!(moved.pos.x > feet.x, "the creeper still chases");
  }

  #[test]
  fn spec_7_2_a_forced_creeper_blasts_whatever_its_target_does() {
    let content = Content::get();
    let mut world = room(true);
    let mut creeper = sample(MobKind::Creeper, 28);
    assert!(creeper.ignite(content.mob(MobKind::Creeper)));
    let feet = Vec3::new(1.5, 63.0, 8.5);
    let hidden = Vec3::new(10.5, 63.0, 8.5);
    let mut ticks = 0;
    let mut blasts = 0;
    while blasts == 0 && ticks < 60 {
      ticks += 1;
      let (events, _) =
        creeper_tick(&mut creeper, &mut world, feet, hidden, None);
      blasts += blasts_in(&events);
    }
    assert_eq!(ticks, 30, "the forced fuse runs its full length");
    assert_eq!(blasts, 1);
  }

  #[test]
  fn spec_7_2_an_unforced_creeper_out_of_sight_never_blasts() {
    let mut world = room(true);
    let mut creeper = sample(MobKind::Creeper, 29);
    let feet = Vec3::new(1.5, 63.0, 8.5);
    let hidden = Vec3::new(10.5, 63.0, 8.5);
    let mut blasts = 0;
    for _ in 0..60 {
      let (events, _) =
        creeper_tick(&mut creeper, &mut world, feet, hidden, None);
      blasts += blasts_in(&events);
    }
    assert_eq!(blasts, 0);
    assert_eq!(creeper.swell, 0, "nothing lights its fuse");
  }

  #[test]
  fn a_zombie_in_reach_strikes_the_player() {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let before = player.health;
    let mut rng = Rng::new(3);
    let mut zombie = sample(MobKind::Zombie, 3);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(MobKind::Zombie, feet, content);
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    zombie.tick(EntityId(1), &mut body, &mut ctx, None);
    assert!(player.health < before);
  }

  #[test]
  fn a_hostile_mob_hunts_the_player_who_hits_it() {
    let content = Content::get();
    let mut zombie = sample(MobKind::Zombie, 8);
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    zombie.hurt(&src, 1.0, content);
    assert_eq!(
      zombie.brain,
      MobBrain::Hunt {
        target: EntityId::PLAYER
      }
    );
  }

  #[test]
  fn r431_a_new_villager_has_no_trades_yet() {
    let mob = sample(MobKind::Villager, 4);
    let villager = mob.villager().expect("a villager keeps its state");
    assert_eq!(villager.trades(), None);
  }

  /// The trades of a new villager of `profession` in the plains (R573).
  fn plains_trades(profession: Profession) -> TradeList {
    TradeList::new(
      profession,
      VillagerType::Plains,
      TradeSwitches::default(),
      Content::get(),
      &mut Rng::new(2),
    )
  }

  #[test]
  fn r431_writing_trades_back_keeps_them_on_the_villager() {
    let mut villager = sample(MobKind::Villager, 4);
    let list = plains_trades(Profession::Armorer);
    villager.set_trades(list.clone());
    assert_eq!(villager.villager().and_then(Villager::trades), Some(&list));
    assert!(villager.effects.get(Effect::Regeneration).is_none());
  }

  #[test]
  fn r431_a_level_gained_gives_regeneration_for_200_ticks() {
    // [L3126], villager document 6.3. The level rises in the villager's own
    // tick since R574, 40 ticks after the screen closes (tests of
    // `entity_store/villagers.rs`), so writing the trades back gives none.
    let mut villager = sample(MobKind::Villager, 4);
    villager.set_trades(plains_trades(Profession::Cleric));
    assert!(villager.effects.get(Effect::Regeneration).is_none());
    villager.cheer();
    let regen = villager.effects.get(Effect::Regeneration);
    assert_eq!(regen.and_then(|e| e.duration), Some(200));
    assert_eq!(regen.map(|e| e.amplifier), Some(0));
  }

  #[test]
  fn r432_the_right_food_puts_a_cow_in_love() {
    // [L3611] An adult cow fed wheat enters Love mode for 600 ticks.
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 1);
    assert!(cow.feed(ItemKind::Wheat, foods));
    assert!(cow.in_love());
    assert_eq!(cow.love_ticks, 600);
  }

  #[test]
  fn r432_the_wrong_food_does_nothing() {
    // [L3618] A pig takes carrot, potato, and beetroot, not wheat.
    let foods = Content::get().mob(MobKind::Pig).breed_foods;
    let mut pig = sample(MobKind::Pig, 2);
    assert!(!pig.feed(ItemKind::Wheat, foods));
    assert!(!pig.in_love());
    assert_eq!(pig.love_ticks, 0);
    let carrot = ItemKind::Food(FoodKind::Carrot);
    assert!(pig.feed(carrot, foods));
    assert!(pig.in_love());
  }

  #[test]
  fn r432_an_animal_in_love_or_on_cooldown_keeps_its_food() {
    // APPROX: a second feeding in love is refused (the spec gives no rule).
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 3);
    assert!(cow.feed(ItemKind::Wheat, foods));
    assert!(!cow.feed(ItemKind::Wheat, foods), "already in love");
    assert_eq!(cow.love_ticks, 600);
    cow.mate();
    assert!(!cow.feed(ItemKind::Wheat, foods), "on cooldown");
    assert!(!cow.in_love());
  }

  #[test]
  fn r432_love_lasts_600_ticks() {
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut cow = sample(MobKind::Cow, 4);
    assert!(cow.feed(ItemKind::Wheat, foods));
    for _ in 0..599 {
      cow.tick_breeding();
    }
    assert!(cow.in_love(), "599 ticks in");
    cow.tick_breeding();
    assert!(!cow.in_love(), "600 ticks in");
  }

  #[test]
  fn r432_a_parent_waits_6000_ticks_after_breeding() {
    // [L3611] Both parents wait 6,000 ticks before they breed again.
    let mut cow = sample(MobKind::Cow, 5);
    cow.mate();
    assert_eq!(cow.breed_cooldown, 6000);
    for _ in 0..5999 {
      cow.tick_breeding();
    }
    assert_eq!(cow.breed_cooldown, 1);
    cow.tick_breeding();
    assert_eq!(cow.breed_cooldown, 0);
  }

  #[test]
  fn r432_a_baby_grows_up_after_24000_ticks() {
    // [L3611] A baby starts at minus 24,000 ticks and grows up at 0.
    let mut baby = sample(MobKind::Cow, 6);
    baby.make_baby();
    assert!(baby.is_baby());
    for _ in 0..23_999 {
      baby.tick_breeding();
    }
    assert!(baby.is_baby(), "one tick short of adulthood");
    baby.tick_breeding();
    assert!(!baby.is_baby());
    assert_eq!(baby.growth, 0);
  }

  #[test]
  fn r432_feeding_a_baby_shortens_its_childhood() {
    // APPROX: a feeding takes 2,400 ticks off the childhood.
    let foods = Content::get().mob(MobKind::Cow).breed_foods;
    let mut baby = sample(MobKind::Cow, 7);
    baby.make_baby();
    assert!(baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, -21_600);
    assert!(!baby.in_love(), "a baby does not enter love");
    baby.growth = -100;
    assert!(baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, 0, "a feeding never passes adulthood");
    assert!(!baby.is_baby());
  }

  #[test]
  fn r432_the_wrong_food_does_not_feed_a_baby() {
    let foods = Content::get().mob(MobKind::Pig).breed_foods;
    let mut baby = sample(MobKind::Pig, 8);
    baby.make_baby();
    assert!(!baby.feed(ItemKind::Wheat, foods));
    assert_eq!(baby.growth, -24_000);
  }

  #[test]
  fn r433_a_wolf_tamed_on_a_zero_roll_has_forty_health() {
    // [L3642] A bone tames a wolf on a roll of 0, one use in three, and a
    // tamed wolf has 40 health.
    let rule = Content::get().mob(MobKind::Wolf).tame.expect("a rule");
    let mut wolf = sample(MobKind::Wolf, 1);
    assert!(wolf.try_tame(&rule, 0));
    assert!(wolf.tamed);
    assert_eq!(wolf.max_health(), 40.0);
    assert_eq!(wolf.health, 40.0);
  }

  #[test]
  fn r433_a_wolf_stays_wild_on_the_other_rolls() {
    // [L3642] Rolls 1 and 2 of the three fail, so the wolf stays wild.
    let rule = Content::get().mob(MobKind::Wolf).tame.expect("a rule");
    assert_eq!(rule.one_in, 3, "one use in three");
    let mut wolf = sample(MobKind::Wolf, 1);
    assert!(!wolf.try_tame(&rule, 1));
    assert!(!wolf.try_tame(&rule, 2));
    assert!(!wolf.tamed);
    assert_eq!(wolf.max_health(), 8.0, "the wild wolf (L3491)");
  }

  #[test]
  fn r433_a_cat_is_tamed_by_its_first_raw_fish() {
    // [L3643] Raw fish tames a cat. No chance is given, so a roll of 0 of
    // one in one tames it (APPROX).
    let rule = Content::get().mob(MobKind::Cat).tame.expect("a rule");
    assert_eq!(rule.one_in, 1);
    let mut cat = sample(MobKind::Cat, 2);
    assert!(cat.try_tame(&rule, 0));
    assert!(cat.tamed);
    assert_eq!(cat.max_health(), 10.0);
  }

  #[test]
  fn r433_a_horse_is_tamed_when_its_temper_passes_the_roll() {
    // [L3645] Each ride raises temper, and the horse is tamed when the
    // temper passes a random number below 100. APPROX: 5 per ride.
    let mut horse = sample(MobKind::Horse, 3);
    assert!(horse.ride_attempt(99), "the attempt is made");
    assert_eq!(horse.temper, 5);
    assert!(!horse.tamed, "5 does not pass 99");
    assert!(horse.ride_attempt(4), "the second attempt is made");
    assert_eq!(horse.temper, 10);
    assert!(horse.tamed, "10 passes 4");
    assert!(!horse.ride_attempt(0), "a tamed horse takes no ride");
    assert_eq!(horse.temper, 10);
  }

  #[test]
  fn r433_a_ride_is_not_made_on_another_mob() {
    let mut cow = sample(MobKind::Cow, 4);
    assert!(!cow.ride_attempt(0));
    assert_eq!(cow.temper, 0);
    assert!(!cow.tamed);
  }

  #[test]
  fn r433_temper_stops_at_the_maximum() {
    // [L3645] The maximum temper is 100.
    let mut horse = sample(MobKind::Horse, 5);
    horse.temper = 98;
    assert!(horse.ride_attempt(99), "the attempt is made");
    assert_eq!(horse.temper, HORSE_TEMPER_MAX);
    assert!(horse.tamed, "100 passes 99");
  }

  #[test]
  fn r433_a_saddle_goes_on_a_horse_once() {
    // [L2590] A saddle equips a mount, and a saddled horse takes no
    // second one.
    let mut horse = sample(MobKind::Horse, 6);
    assert!(horse.saddle());
    assert!(horse.saddled);
    assert!(!horse.saddle(), "a saddled horse takes no second saddle");
    let mut cow = sample(MobKind::Cow, 6);
    assert!(!cow.saddle(), "a cow takes no saddle");
  }

  #[test]
  fn r433_horse_food_restores_health_and_adds_temper() {
    // [L3654] Wheat restores 2 health and adds 3 temper.
    let mut horse = sample(MobKind::Horse, 7);
    horse.health = 20.0;
    assert!(horse.feed_horse(ItemKind::Wheat));
    assert_eq!(horse.health, 22.0);
    assert_eq!(horse.temper, 3);
    assert!(
      !horse.feed_horse(ItemKind::Bone),
      "bone is not in the table"
    );
    assert_eq!(horse.temper, 3);
    let mut cow = sample(MobKind::Cow, 7);
    assert!(!cow.feed_horse(ItemKind::Wheat), "only a horse takes it");
  }

  #[test]
  fn r433_a_golden_apple_is_capped_at_full_health() {
    // [L3660] A golden apple restores 10 and adds 10 temper, and the
    // health does not pass the maximum.
    let mut horse = sample(MobKind::Horse, 8);
    horse.health = 50.0;
    assert!(horse.feed_horse(ItemKind::Food(FoodKind::GoldenApple)));
    assert_eq!(horse.health, 53.0);
    assert_eq!(horse.temper, 10);
  }

  #[test]
  fn r433_a_tamed_wolf_walks_toward_its_owner() {
    // [L3642] A tamed wolf has an owner and follows it. APPROX: it walks
    // whenever it is more than 2 blocks from the player.
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(10.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(5);
    let mut wolf = sample(MobKind::Wolf, 5);
    wolf.tamed = true;
    let mut body = body_of(MobKind::Wolf, Vec3::new(0.5, 0.0, 0.5), content);
    let ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let (_, speed) = wolf.follow(&mut body, &ctx, 0.3);
    assert_eq!(speed, 0.3, "ten blocks away, so it walks");
  }

  #[test]
  fn r433_a_tamed_wolf_stands_beside_its_owner() {
    // APPROX: within 2 blocks of the owner, the wolf stands.
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(5);
    let mut wolf = sample(MobKind::Wolf, 5);
    wolf.tamed = true;
    let mut body = body_of(MobKind::Wolf, Vec3::new(0.5, 0.0, 0.5), content);
    let ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let (_, speed) = wolf.follow(&mut body, &ctx, 0.3);
    assert_eq!(speed, 0.0, "one block away, so it stands");
  }

  #[test]
  fn r434_the_right_food_puts_a_wolf_in_love() {
    // [L3625] Raw beef, cooked cod, and Rabbit Stew each take a wolf into
    // Love mode for 600 ticks.
    let foods = Content::get().mob(MobKind::Wolf).breed_foods;
    let beef = ItemKind::Food(FoodKind::Beef);
    let fish = ItemKind::Food(FoodKind::CookedCod);
    let stew = ItemKind::Food(FoodKind::RabbitStew);
    for (seed, food) in [(20, beef), (21, fish), (22, stew)] {
      let mut wolf = sample(MobKind::Wolf, seed);
      assert!(wolf.feed(food, foods), "a wolf takes {food:?}");
      assert!(wolf.in_love());
      assert_eq!(wolf.love_ticks, 600);
    }
  }

  #[test]
  fn r434_the_right_food_puts_a_cat_in_love() {
    // [L3624] Raw cod puts a cat into Love mode for 600 ticks.
    let foods = Content::get().mob(MobKind::Cat).breed_foods;
    let mut cat = sample(MobKind::Cat, 23);
    assert!(cat.feed(ItemKind::Food(FoodKind::Cod), foods));
    assert!(cat.in_love());
    assert_eq!(cat.love_ticks, 600);
  }

  #[test]
  fn r434_a_golden_carrot_puts_a_horse_in_love_and_heals_it() {
    // [L3621; L3659] A golden carrot puts an adult horse in Love mode, and
    // it also heals the horse by 4 and adds 5 temper (the feeding table).
    let foods = Content::get().mob(MobKind::Horse).breed_foods;
    let carrot = ItemKind::Food(FoodKind::GoldenCarrot);
    let mut horse = sample(MobKind::Horse, 24);
    horse.health = 20.0;
    assert!(horse.feed_horse(carrot));
    assert!(horse.feed(carrot, foods));
    assert!(horse.in_love());
    assert_eq!(horse.love_ticks, 600);
    assert_eq!(horse.health, 24.0);
    assert_eq!(horse.temper, 5);
  }

  #[test]
  fn r434_the_wrong_food_does_nothing_for_a_wolf_cat_or_horse() {
    // [L3621; L3624; L3625] Wheat breeds none of them, and a bone is no
    // horse food.
    let wolf_foods = Content::get().mob(MobKind::Wolf).breed_foods;
    let mut wolf = sample(MobKind::Wolf, 25);
    assert!(!wolf.feed(ItemKind::Wheat, wolf_foods));
    assert!(!wolf.in_love());
    let cat_foods = Content::get().mob(MobKind::Cat).breed_foods;
    let mut cat = sample(MobKind::Cat, 26);
    assert!(!cat.feed(ItemKind::Wheat, cat_foods));
    assert!(!cat.in_love());
    let horse_foods = Content::get().mob(MobKind::Horse).breed_foods;
    let mut horse = sample(MobKind::Horse, 27);
    let wheat = ItemKind::Wheat;
    assert!(!horse.feed(wheat, horse_foods), "wheat breeds no horse");
    assert!(!horse.in_love());
    assert!(!horse.feed(ItemKind::Bone, horse_foods));
    assert!(
      !horse.feed_horse(ItemKind::Bone),
      "bone is not in the table"
    );
  }

  #[test]
  fn r434_a_baby_horse_grows_by_its_own_table() {
    // [L3654; L3660] Wheat cuts 400 ticks off a baby horse's childhood
    // (20 seconds) and a golden apple cuts 4,800 (240 seconds). The
    // breeding food adds no growth on top.
    let foods = Content::get().mob(MobKind::Horse).breed_foods;
    let mut horse = sample(MobKind::Horse, 28);
    horse.make_baby();
    assert!(horse.feed_horse(ItemKind::Wheat));
    assert_eq!(horse.growth, -23600);
    let apple = ItemKind::Food(FoodKind::GoldenApple);
    assert!(horse.feed_horse(apple));
    assert_eq!(horse.growth, -18800);
    assert!(
      !horse.feed(apple, foods),
      "the breeding food adds no growth"
    );
    assert_eq!(horse.growth, -18800);
  }

  #[test]
  fn r444_a_llama_breeds_on_wheat_and_hay_bale_only() {
    // [L3622] Wheat and Hay Bale put a llama in Love mode for 600 ticks.
    // A golden carrot is no llama food.
    let foods = Content::get().mob(MobKind::Llama).breed_foods;
    let mut llama = sample(MobKind::Llama, 45);
    assert!(llama.feed(ItemKind::Wheat, foods));
    assert!(llama.in_love());
    assert_eq!(llama.love_ticks, 600);
    let mut by_hay = sample(MobKind::Llama, 46);
    let hay = ItemKind::Block(BlockKind::HayBale);
    assert!(by_hay.feed(hay, foods), "hay bale is a llama food");
    assert!(by_hay.in_love());
    let mut other = sample(MobKind::Llama, 47);
    let carrot = ItemKind::Food(FoodKind::GoldenCarrot);
    assert!(!other.feed(carrot, foods), "a golden carrot is not");
    assert!(!other.in_love());
  }

  #[test]
  fn r445_a_camel_breeds_on_cactus_and_no_other_food() {
    // [L3623] Cactus puts a camel in Love mode for 600 ticks. Wheat is
    // no camel food.
    let foods = Content::get().mob(MobKind::Camel).breed_foods;
    let cactus = ItemKind::Block(BlockKind::Cactus);
    let mut camel = sample(MobKind::Camel, 48);
    assert!(camel.feed(cactus, foods), "cactus is a camel food");
    assert!(camel.in_love());
    assert_eq!(camel.love_ticks, 600);
    let mut other = sample(MobKind::Camel, 49);
    assert!(
      !other.feed(ItemKind::Wheat, foods),
      "wheat is no camel food"
    );
    assert!(!other.in_love());
  }

  #[test]
  fn r434_a_baby_wolf_or_cat_grows_by_the_flat_feeding() {
    // APPROX: a feeding takes 2,400 ticks off the childhood of a baby
    // wolf or cat, since the spec gives no amount for them.
    let wolf_foods = Content::get().mob(MobKind::Wolf).breed_foods;
    let mut wolf = sample(MobKind::Wolf, 29);
    wolf.make_baby();
    assert!(wolf.feed(ItemKind::Food(FoodKind::Beef), wolf_foods));
    assert_eq!(wolf.growth, -21600);
    let cat_foods = Content::get().mob(MobKind::Cat).breed_foods;
    let mut cat = sample(MobKind::Cat, 30);
    cat.make_baby();
    assert!(cat.feed(ItemKind::Food(FoodKind::Cod), cat_foods));
    assert_eq!(cat.growth, -21600);
  }

  #[test]
  fn r440_each_rabbit_food_puts_a_rabbit_in_love() {
    // [L3620] Carrot, Golden Carrot, and Dandelion each take an adult
    // rabbit into Love mode for 600 ticks.
    use haiku_content::{BlockKind, SmallFlower};
    let foods = Content::get().mob(MobKind::Rabbit).breed_foods;
    let flower = BlockKind::Flower(SmallFlower::Dandelion);
    let dandelion = ItemKind::Block(flower);
    let cases = [
      (31, ItemKind::Food(FoodKind::Carrot)),
      (32, ItemKind::Food(FoodKind::GoldenCarrot)),
      (33, dandelion),
    ];
    for (seed, food) in cases {
      let mut rabbit = sample(MobKind::Rabbit, seed);
      assert!(rabbit.feed(food, foods), "a rabbit takes {food:?}");
      assert!(rabbit.in_love());
      assert_eq!(rabbit.love_ticks, 600);
    }
  }

  #[test]
  fn r440_wheat_and_seeds_do_not_feed_a_rabbit() {
    // [L3620] Wheat is the cow's food, and no seed is a rabbit's food.
    let foods = Content::get().mob(MobKind::Rabbit).breed_foods;
    let mut rabbit = sample(MobKind::Rabbit, 34);
    assert!(
      !rabbit.feed(ItemKind::Wheat, foods),
      "wheat is no rabbit food"
    );
    assert!(!rabbit.in_love());
    let seeds = ItemKind::Seeds(haiku_content::SeedKind::Wheat);
    assert!(!rabbit.feed(seeds, foods), "a seed is no rabbit food");
    assert!(!rabbit.in_love());
  }

  #[test]
  fn r441_sweet_berries_put_an_adult_fox_in_love() {
    // [L3627] Sweet Berries take an adult fox into Love mode for 600
    // ticks (R441), and Glow Berries do the same (R572).
    let foods = Content::get().mob(MobKind::Fox).breed_foods;
    let berries = ItemKind::Food(FoodKind::SweetBerries);
    let mut fox = sample(MobKind::Fox, 35);
    assert!(fox.feed(berries, foods), "a fox takes sweet berries");
    assert!(fox.in_love());
    assert_eq!(fox.love_ticks, 600);
  }

  #[test]
  fn r441_a_fox_does_not_take_wheat() {
    // [L3627] Wheat is the cow's food, not a fox's.
    let foods = Content::get().mob(MobKind::Fox).breed_foods;
    let mut fox = sample(MobKind::Fox, 36);
    assert!(!fox.feed(ItemKind::Wheat, foods), "wheat is no fox food");
    assert!(!fox.in_love());
  }

  #[test]
  fn r442_a_spider_eye_puts_an_adult_armadillo_in_love() {
    // [L3631] A Spider Eye takes an adult armadillo into Love mode for
    // 600 ticks (R442).
    let foods = Content::get().mob(MobKind::Armadillo).breed_foods;
    let eye = ItemKind::Food(FoodKind::SpiderEye);
    let mut armadillo = sample(MobKind::Armadillo, 42);
    assert!(
      armadillo.feed(eye, foods),
      "an armadillo takes a spider eye"
    );
    assert!(armadillo.in_love());
    assert_eq!(armadillo.love_ticks, 600);
  }

  #[test]
  fn r442_an_armadillo_does_not_take_wheat() {
    // [L3631] The spider eye is the armadillo's food, not wheat.
    let foods = Content::get().mob(MobKind::Armadillo).breed_foods;
    let mut armadillo = sample(MobKind::Armadillo, 43);
    assert!(!armadillo.feed(ItemKind::Wheat, foods), "wheat is no food");
    assert!(!armadillo.in_love());
  }

  /// The six fields that R447 saves, in the order of the struct.
  fn saved(mob: &Mob) -> (i32, i32, i32, bool, i32, bool) {
    (
      mob.love_ticks,
      mob.breed_cooldown,
      mob.growth,
      mob.tamed,
      mob.temper,
      mob.saddled,
    )
  }

  /// The bytes of `mob` as a `TAG_MOB_STATE` record holds them (R447).
  fn state_bytes(mob: &Mob) -> Vec<u8> {
    let mut w = BinWriter::new();
    mob.encode(&mut w);
    mob.encode_state(&mut w);
    w.into_bytes()
  }

  /// Reads the bytes of `state_bytes` back into a mob (R447).
  fn read_state(bytes: &[u8]) -> Result<Mob, CodecError> {
    let mut r = BinReader::new(bytes);
    let mut mob = Mob::decode(&mut r)?.expect("a live kind");
    mob.decode_state(&mut r)?;
    r.finish()?;
    Ok(mob)
  }

  #[test]
  fn r447_the_state_round_trips_through_the_record() {
    let mut horse = sample(MobKind::Horse, 40);
    horse.love_ticks = 437;
    horse.breed_cooldown = 4000;
    horse.growth = -12_000;
    horse.tamed = true;
    horse.temper = 45;
    horse.saddled = true;
    let loaded = read_state(&state_bytes(&horse)).expect("decodes");
    assert_eq!(saved(&loaded), saved(&horse));
    assert_eq!(loaded.kind, MobKind::Horse);
    assert_eq!(loaded.health, horse.health, "the base is unchanged");
  }

  #[test]
  fn r447_each_field_round_trips_alone() {
    let cases: [(MobKind, Setter); 6] = [
      (MobKind::Cow, |m: &mut Mob| m.love_ticks = 600),
      (MobKind::Cow, |m: &mut Mob| m.breed_cooldown = 6000),
      (MobKind::Pig, |m: &mut Mob| m.growth = -24_000),
      (MobKind::Wolf, |m: &mut Mob| m.tamed = true),
      (MobKind::Horse, |m: &mut Mob| m.temper = 100),
      (MobKind::Horse, |m: &mut Mob| m.saddled = true),
    ];
    for (index, (kind, set)) in cases.iter().enumerate() {
      let mut mob = sample(*kind, 41 + index as u64);
      let before = saved(&mob);
      set(&mut mob);
      assert_ne!(saved(&mob), before, "case {index} sets a field");
      let loaded = read_state(&state_bytes(&mob)).expect("decodes");
      assert_eq!(saved(&loaded), saved(&mob), "case {index}");
    }
  }

  #[test]
  fn r447_the_limits_of_the_fields_are_accepted() {
    let mut horse = sample(MobKind::Horse, 47);
    horse.love_ticks = LOVE_TICKS;
    horse.breed_cooldown = BREED_COOLDOWN;
    horse.growth = -BABY_TICKS;
    horse.tamed = true;
    horse.temper = HORSE_TEMPER_MAX;
    horse.saddled = true;
    let loaded = read_state(&state_bytes(&horse)).expect("decodes");
    assert_eq!(saved(&loaded), saved(&horse));
    let mut grown = sample(MobKind::Horse, 48);
    grown.growth = 0;
    let loaded = read_state(&state_bytes(&grown)).expect("decodes");
    assert_eq!(saved(&loaded), saved(&grown));
  }

  #[test]
  fn r447_a_value_outside_its_range_is_refused() {
    // Each case is one field out of range, or a horse field on a cow.
    let cases: [(&str, MobKind, Setter); 8] = [
      ("love past 600", MobKind::Horse, |m: &mut Mob| {
        m.love_ticks = LOVE_TICKS + 1
      }),
      ("love below 0", MobKind::Horse, |m: &mut Mob| {
        m.love_ticks = -1
      }),
      ("cooldown past 6000", MobKind::Horse, |m: &mut Mob| {
        m.breed_cooldown = BREED_COOLDOWN + 1
      }),
      ("growth above 0", MobKind::Horse, |m: &mut Mob| m.growth = 1),
      ("growth below -24000", MobKind::Horse, |m: &mut Mob| {
        m.growth = -BABY_TICKS - 1
      }),
      ("temper past 100", MobKind::Horse, |m: &mut Mob| {
        m.temper = HORSE_TEMPER_MAX + 1
      }),
      ("temper on a cow", MobKind::Cow, |m: &mut Mob| m.temper = 5),
      ("saddle on a cow", MobKind::Cow, |m: &mut Mob| {
        m.saddled = true
      }),
    ];
    for (label, kind, set) in cases {
      let mut mob = sample(kind, 49);
      set(&mut mob);
      assert!(
        read_state(&state_bytes(&mob)).is_err(),
        "{label} is refused"
      );
    }
  }

  #[test]
  fn r447_a_refused_state_changes_nothing() {
    let mut source = sample(MobKind::Horse, 55);
    source.love_ticks = 10;
    source.temper = HORSE_TEMPER_MAX + 1;
    let mut w = BinWriter::new();
    source.encode_state(&mut w);
    let bytes = w.into_bytes();
    let mut target = sample(MobKind::Horse, 56);
    let before = saved(&target);
    let mut r = BinReader::new(&bytes);
    assert!(target.decode_state(&mut r).is_err());
    assert_eq!(saved(&target), before);
  }

  #[test]
  fn r447_a_record_without_the_state_reads_the_defaults() {
    // The `TAG_MOB` layout is `encode` alone, so every field is default.
    let mut horse = sample(MobKind::Horse, 57);
    horse.love_ticks = 300;
    horse.breed_cooldown = 300;
    horse.growth = -300;
    horse.tamed = true;
    horse.temper = 30;
    horse.saddled = true;
    let mut w = BinWriter::new();
    horse.encode(&mut w);
    let bytes = w.into_bytes();
    let mut r = BinReader::new(&bytes);
    let loaded = Mob::decode(&mut r)
      .expect("decodes")
      .expect("a live kind");
    r.finish().expect("nothing follows the base");
    assert_eq!(loaded.kind, MobKind::Horse);
    assert_eq!(saved(&loaded), (0, 0, 0, false, 0, false));
  }

  #[test]
  fn spec_10_9_2_invisibility_cuts_the_notice_range() {
    // [L4927]: reduced detection range. APPROX: half of the follow range.
    assert_eq!(notice_range(16.0, false, false), 16.0, "visible");
    assert_eq!(notice_range(16.0, true, false), 8.0, "invisible");
  }

  #[test]
  fn spec_3_2_a_sneaking_player_is_noticed_at_14_blocks() {
    // The creeper's page gives 14 (Spec 3.2). APPROX: all four use 14.
    assert_eq!(notice_range(16.0, false, true), 14.0, "sneaking");
    assert_eq!(notice_range(35.0, false, true), 14.0, "a zombie");
    assert_eq!(notice_range(16.0, true, true), 7.0, "both");
    assert_eq!(notice_range(10.0, false, true), 10.0, "a short range");
  }

  /// Writes stone at `pos` of a loaded test world.
  fn put(world: &mut World, pos: (i32, i32, i32), s: BlockStateId) {
    let (x, y, z) = pos;
    world
      .set_block(BlockPos::new(x, y, z), s, SetBlockFlags::DEFAULT)
      .expect("a loaded block takes stone");
  }

  /// A loaded chunk at the origin with a stone floor at y 62. When
  /// `wall` is set, stone also fills x 5 from y 63 to y 65 across the
  /// chunk (APPROX: the line-of-sight test world, R102).
  fn room(wall: bool) -> World {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    let chunk =
      Chunk::new(ChunkPos::new(0, 0), DimensionHeights::OVERWORLD);
    world.insert_chunk(chunk);
    let rock = BlockKind::Rock(RockKind::Stone);
    let stone = content.blocks.default_state(rock);
    for z in 0..CHUNK_WIDTH {
      for x in 0..CHUNK_WIDTH {
        put(&mut world, (x, 62, z), stone);
      }
    }
    if wall {
      for z in 0..CHUNK_WIDTH {
        for y in 63..66 {
          put(&mut world, (5, y, z), stone);
        }
      }
    }
    world.finish_chunk(ChunkPos::new(0, 0));
    world
  }

  /// Whether a `kind` mob at x 1.5 notices the player at x 10.5 in
  /// `world`, 9 blocks off (APPROX: the wall of `room` may stand between).
  fn notices_across(kind: MobKind, world: &mut World) -> bool {
    let content = Content::get();
    let mut player = Player::new(
      Vec3::new(10.5, 63.0, 8.5),
      GameMode::Survival,
      content,
    );
    let mut rng = Rng::new(12);
    let mob = sample(kind, 12);
    let body = body_of(kind, Vec3::new(1.5, 63.0, 8.5), content);
    let ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let dist = gap(&body, &ctx).length();
    mob.notices(&body, &ctx, content.mob(kind), dist)
  }

  /// Arrows a skeleton shoots over a shot cycle and a draw, 80 ticks, with
  /// the player at x 10.5 and the skeleton at x 1.5 (APPROX: R102). The
  /// first arrow comes on tick 21 (bow document, 4). The skeleton stands
  /// still while it roams, so it stays in the chunk.
  fn skeleton_shots(world: &mut World) -> u32 {
    let content = Content::get();
    let mut player = Player::new(
      Vec3::new(10.5, 63.0, 8.5),
      GameMode::Survival,
      content,
    );
    let mut rng = Rng::new(13);
    let mut body = body_of(
      MobKind::Skeleton,
      Vec3::new(1.5, 63.0, 8.5),
      content,
    );
    let mut skeleton = sample(MobKind::Skeleton, 13);
    skeleton.brain = MobBrain::Idle { cooldown: 1000 };
    let mut shots = 0;
    for _ in 0..80 {
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      skeleton.tick(EntityId(1), &mut body, &mut ctx, None);
      if skeleton.take_arrow().is_some() {
        shots += 1;
      }
    }
    shots
  }

  /// The brain of a zombie that hunts the player after one tick in
  /// `world`, with the player at x 10.5 and the zombie at x 1.5 (APPROX:
  /// R102).
  fn hunt_brain_after_a_tick(world: &mut World) -> MobBrain {
    let content = Content::get();
    let mut player = Player::new(
      Vec3::new(10.5, 63.0, 8.5),
      GameMode::Survival,
      content,
    );
    let mut rng = Rng::new(14);
    let mut body = body_of(
      MobKind::Zombie,
      Vec3::new(1.5, 63.0, 8.5),
      content,
    );
    let mut zombie = sample(MobKind::Zombie, 14);
    zombie.brain = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    let mut ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    zombie.tick(EntityId(1), &mut body, &mut ctx, None);
    zombie.brain
  }

  #[test]
  fn issue_mob_does_not_notice_through_a_wall() {
    // APPROX: the user asked for no wall hacks (R102).
    assert!(notices_across(MobKind::Zombie, &mut room(false)));
    assert!(!notices_across(MobKind::Zombie, &mut room(true)));
    assert!(!notices_across(MobKind::Skeleton, &mut room(true)));
  }

  #[test]
  fn issue_skeleton_does_not_shoot_through_a_wall() {
    // APPROX: the user asked for no wall hacks (R102).
    assert!(skeleton_shots(&mut room(false)) >= 1);
    assert_eq!(skeleton_shots(&mut room(true)), 0);
  }

  #[test]
  fn issue_mob_loses_the_player_behind_a_wall() {
    // APPROX: a hunting mob that loses sight roams again (R102).
    let open = hunt_brain_after_a_tick(&mut room(false));
    assert_eq!(
      open,
      MobBrain::Hunt {
        target: EntityId::PLAYER
      }
    );
    let walled = hunt_brain_after_a_tick(&mut room(true));
    assert!(!matches!(walled, MobBrain::Hunt { .. }));
  }

  /// The skeleton's feet in the test room, and the player's 9 blocks east.
  const SKELETON_AT: Vec3 = Vec3::new(1.5, 63.0, 8.5);
  const PLAYER_AT: Vec3 = Vec3::new(10.5, 63.0, 8.5);

  /// The arrows a skeleton shoots over `ticks` ticks in `world`, each with
  /// its tick. Tick 1 is the first tick of hunting. The player's feet are
  /// at `player_at(tick)`. APPROX: both bodies are put back
  /// between ticks, so the distance holds and a strafing skeleton stays in
  /// the test chunk.
  fn shots_over(
    world: &mut World,
    feet: Vec3,
    player_at: &dyn Fn(u32) -> Vec3,
    ticks: u32,
  ) -> Vec<(u32, MobShot)> {
    let skeleton = sample(MobKind::Skeleton, 21);
    shots_by(skeleton, world, feet, player_at, ticks)
  }

  /// As `shots_over`, for the given `skeleton` (R527).
  fn shots_by(
    mut skeleton: Mob,
    world: &mut World,
    feet: Vec3,
    player_at: &dyn Fn(u32) -> Vec3,
    ticks: u32,
  ) -> Vec<(u32, MobShot)> {
    let content = Content::get();
    let mut player = Player::new(player_at(1), GameMode::Survival, content);
    let mut rng = Rng::new(21);
    let mut body = body_of(MobKind::Skeleton, feet, content);
    skeleton.brain = MobBrain::Idle { cooldown: 1000 };
    let mut shots = Vec::new();
    for tick in 1..=ticks {
      player.body.pos = player_at(tick);
      body.pos = feet;
      body.velocity = Vec3::ZERO;
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      skeleton.tick(EntityId(1), &mut body, &mut ctx, None);
      if let Some(shot) = skeleton.take_arrow() {
        shots.push((tick, shot));
      }
    }
    shots
  }

  #[test]
  fn spec_6_3_no_arrow_in_the_first_19_ticks_after_noticing() {
    let mut world = room(false);
    let shots = shots_over(&mut world, SKELETON_AT, &|_| PLAYER_AT, 40);
    // Noticed on tick 1, the draw ends on tick 21: 20 ticks after it.
    assert_eq!(shots.first().map(|shot| shot.0), Some(21));
  }

  #[test]
  fn r689_the_arrows_are_60_ticks_apart_and_40_on_hard() {
    // Bow document, 4. It wins over section 6.3 of the older document, which
    // had 40 and 20, and over R687, which had 35 on Hard.
    for (difficulty, every) in [
      (Difficulty::Easy, 60),
      (Difficulty::Normal, 60),
      (Difficulty::Hard, 40),
    ] {
      let mut world = room(false);
      world.difficulty = difficulty;
      let shots = shots_over(&mut world, SKELETON_AT, &|_| PLAYER_AT, 200);
      let ticks: Vec<u32> = shots.iter().map(|(tick, _)| *tick).collect();
      let want: Vec<u32> = (0..10)
        .map(|n| 21 + n * every)
        .filter(|tick| *tick <= 200)
        .collect();
      assert_eq!(ticks, want, "{difficulty:?}");
    }
  }

  #[test]
  fn r689_the_first_shot_at_a_new_target_has_no_wait() {
    // Bow document, 4.1, step 1: whatever is left of the wait after a shot
    // at another one.
    let mut world = room(false);
    let mut skeleton = sample(MobKind::Skeleton, 21);
    skeleton.attack_cooldown = 40;
    let at = |_: u32| PLAYER_AT;
    let shots = shots_by(skeleton, &mut world, SKELETON_AT, &at, 100);
    let ticks: Vec<u32> = shots.iter().map(|(tick, _)| *tick).collect();
    assert_eq!(ticks, [21, 81]);
  }

  #[test]
  fn r689_from_15_5_blocks_it_walks_to_him_and_shoots_all_the_same() {
    // Bow document, 4.2: the cycle runs whether it walks, circles or stands.
    // The older one had no shot from beyond 15 blocks. The diagonal keeps
    // both feet in the one test chunk (APPROX). The skeleton is put back at
    // its feet each tick, so the target stays at 15.5 blocks, and the walk
    // shows in the position that the tick leaves.
    let mut world = room(false);
    let content = Content::get();
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let offset = 15.5 / 2f64.sqrt();
    let far = Vec3::new(0.5 + offset, 63.0, 0.5 + offset);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut body = body_of(MobKind::Skeleton, feet, content);
    let mut skeleton = sample(MobKind::Skeleton, 22);
    skeleton.brain = MobBrain::Idle { cooldown: 1000 };
    let mut rng = Rng::new(22);
    for tick in 1..=40 {
      body.pos = feet;
      body.velocity = Vec3::ZERO;
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      skeleton.tick(EntityId(1), &mut body, &mut ctx, None);
      assert_eq!(skeleton.take_arrow().is_some(), tick == 21, "{tick}");
      assert!(body.pos.x > feet.x, "it walks toward the player");
    }
    assert_eq!(
      skeleton.brain,
      MobBrain::Hunt {
        target: EntityId::PLAYER
      },
      "it still hunts"
    );
  }

  #[test]
  fn r689_one_who_leaves_its_range_is_drawn_at_from_the_beginning() {
    // Drawn for 10 ticks at 9 blocks, then 1 tick at 16.5, where it notices
    // nobody, then at 9 again. The draw begins anew on tick 12, and the
    // arrow comes 20 ticks later. Up to 16 blocks it goes on drawing (bow
    // document, 4.1).
    let mut world = room(false);
    let feet = Vec3::new(0.5, 63.0, 0.5);
    let near = Vec3::new(9.5, 63.0, 0.5);
    for (away, first) in [(16.5, 32), (15.5, 21)] {
      let offset = away / 2f64.sqrt();
      let far = Vec3::new(0.5 + offset, 63.0, 0.5 + offset);
      let plan = |tick: u32| if tick == 11 { far } else { near };
      let shots = shots_over(&mut world, feet, &plan, 60);
      assert_eq!(shots.first().map(|shot| shot.0), Some(first), "{away}");
    }
  }

  #[test]
  fn r690_the_aimed_arrow_rises_at_10_blocks() {
    // Hard has the narrowest spread, so the rise holds on every shot. The
    // error is not scaled back to length 1 (bow document, 6.2), so the speed
    // is only about 1.6.
    let mut world = room(false);
    world.difficulty = Difficulty::Hard;
    let player = Vec3::new(11.5, 63.0, 8.5);
    let shots = shots_over(&mut world, SKELETON_AT, &|_| player, 200);
    assert_eq!(shots.len(), 5);
    for (_, shot) in &shots {
      let start = SKELETON_AT + Vec3::new(0.0, 1.64, 0.0);
      assert!((shot.from - start).length() < 1e-9, "{shot:?}");
      assert!(shot.velocity.y > 0.0, "the arrow rises: {shot:?}");
      let speed = shot.velocity.length();
      assert!((speed / SHOT_SPEED - 1.0).abs() < 0.06, "{speed}");
    }
  }

  /// How far over the feet of a player 10 blocks away the middle of each
  /// arrow of a skeleton passes, where a dimension leaves `share` of the
  /// gravity (R626).
  fn r626_heights(share: f64) -> Vec<f64> {
    let mut world = room(false);
    world.difficulty = Difficulty::Hard;
    world.dimension.gravity_share = share;
    let player = Vec3::new(11.5, 63.0, 8.5);
    let shots = shots_over(&mut world, SKELETON_AT, &|_| player, 200);
    let middle = Vec3::new(0.0, 0.5 * ARROW_SIZE, 0.0);
    let height = |shot: &MobShot| {
      let mut arrow = Body::new(shot.from - middle, Arrow::body_params());
      arrow.velocity = shot.velocity;
      while arrow.pos.x < player.x {
        let step = fly(&mut arrow, &world, &SHOT_RULES, None, &[]);
        assert_eq!(step, FlightStep::Flying);
      }
      let (was, now) = (arrow.prev_pos, arrow.pos);
      let part = (player.x - was.x) / (now.x - was.x);
      (was.lerp(now, part) + middle).y - player.y
    };
    shots.iter().map(|(_, shot)| height(shot)).collect()
  }

  #[test]
  fn r626_a_skeleton_aims_by_the_gravity_that_its_arrow_has() {
    // The same skeleton with the same luck. The bow document knows one
    // gravity only (R690). At 10 blocks its shot passes 1.73 blocks over the
    // feet, and with the lift that the End leaves 1.51 there. With the whole
    // lift it would be 1.90, over the head of a player.
    let home = r626_heights(1.0);
    let end = r626_heights(haiku_core::DimensionType::END.gravity_share);
    assert_eq!((home.len(), end.len()), (5, 5));
    for (home, end) in home.into_iter().zip(end) {
      // His body counts as 0.3 blocks larger.
      assert!((0.0..2.1).contains(&home), "{home} at home");
      assert!((0.0..2.1).contains(&end), "{end} in the End");
      assert!((home - end - 0.22).abs() < 0.05, "{end}, not {home}");
    }
  }

  #[test]
  fn spec_6_3_the_scatter_stays_inside_its_cone() {
    let mut rng = Rng::new(31);
    let axis = Vec3::new(0.0, 0.0, 1.0);
    let limit = 4.0f64.to_radians().cos();
    let mut spread = false;
    for _ in 0..2000 {
      let dir = scatter(axis, 4.0, &mut rng);
      assert!((dir.length() - 1.0).abs() < 1e-9, "a unit direction");
      let cos = dir.dot(axis);
      assert!(cos >= limit - 1e-12, "inside the cone: {cos}");
      spread |= cos < 1.0 - 1e-6;
    }
    assert!(spread, "the scatter moves the aim");
  }

  #[test]
  fn r690_a_shot_carries_the_number_and_the_enchantments_of_its_bow() {
    // Bow document, 8 and 9. The points come at the hit, by the speed.
    let content = Content::get();
    let mut world = room(false);
    let plain = shots_over(&mut world, SKELETON_AT, &|_| PLAYER_AT, 1_000);
    assert!(plain.len() > 10);
    for (_, shot) in &plain {
      assert!((shot.base - 2.22).abs() <= 0.57425, "{shot:?}");
      assert_eq!((shot.power, shot.punch, shot.flame), (0, 0, false));
      assert_eq!(shot.tip, None, "a skeleton shoots plain arrows");
    }
    let mut skeleton = sample(MobKind::Skeleton, 21);
    let enchants = vec![
      (haiku_content::Enchantment::Power, 2),
      (haiku_content::Enchantment::Punch, 1),
      (haiku_content::Enchantment::Flame, 1),
    ];
    let bow = piece(ItemKind::Bow).with_enchants(enchants, content);
    skeleton.equip(EquipmentSlot::Mainhand, Some(bow), content);
    let at = |_: u32| PLAYER_AT;
    let shots = shots_by(skeleton, &mut world, SKELETON_AT, &at, 60);
    let (_, shot) = shots.first().expect("it shoots");
    assert_eq!((shot.power, shot.punch, shot.flame), (2, 1, true));
    // Rolled as for a plain bow: the arrow adds what Power gives.
    assert!((shot.base - 2.22).abs() <= 0.57425, "{shot:?}");
  }

  /// Whether a `kind` mob at x 1.5 notices a player `dist` blocks east of
  /// it in `world`, the player sneaking when `sneaking` is set (APPROX: no
  /// wall stands between them).
  fn notices_at(
    world: &mut World,
    kind: MobKind,
    dist: f64,
    sneaking: bool,
  ) -> bool {
    let content = Content::get();
    let feet = Vec3::new(1.5, 63.0, 8.5);
    let at = Vec3::new(1.5 + dist, 63.0, 8.5);
    let mut player = Player::new(at, GameMode::Survival, content);
    player.sneaking = sneaking;
    let mut rng = Rng::new(15);
    let mob = sample(kind, 15);
    let body = body_of(kind, feet, content);
    let ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let dist = gap(&body, &ctx).length();
    mob.notices(&body, &ctx, content.mob(kind), dist)
  }

  #[test]
  fn spec_3_2_a_sneaking_player_is_noticed_at_13_9_and_not_at_14_1() {
    let mut world = room(false);
    for kind in [MobKind::Zombie, MobKind::Skeleton, MobKind::Creeper] {
      assert!(notices_at(&mut world, kind, 13.9, true), "{kind:?}");
      assert!(!notices_at(&mut world, kind, 14.1, true), "{kind:?}");
      assert!(notices_at(&mut world, kind, 14.1, false), "{kind:?}");
    }
  }

  #[test]
  fn spec_2_on_peaceful_no_mob_takes_a_target() {
    let mut world = room(false);
    assert!(notices_at(&mut world, MobKind::Zombie, 5.0, false));
    world.difficulty = Difficulty::Peaceful;
    for kind in [MobKind::Zombie, MobKind::Skeleton, MobKind::Creeper] {
      assert!(!notices_at(&mut world, kind, 5.0, false), "{kind:?}");
    }
  }

  #[test]
  fn spec_6_3_a_draw_is_not_saved() {
    let mut drawn = sample(MobKind::Skeleton, 50);
    for _ in 0..7 {
      drawn.archer.watch(EntityId::PLAYER, true);
      drawn.archer.work(true);
    }
    assert_ne!(drawn.archer, Archer::default());
    let fresh = sample(MobKind::Skeleton, 50);
    assert_eq!(state_bytes(&drawn), state_bytes(&fresh), "no draw bytes");
    let loaded = read_state(&state_bytes(&drawn)).expect("decodes");
    let new = Archer::default();
    assert_eq!(loaded.archer, new, "a loaded skeleton draws from zero");
  }

  #[test]
  fn spec_5_1_one_zombie_in_twenty_is_a_baby() {
    let babies = (0..2_000)
      .filter(|&seed| sample(MobKind::Zombie, seed).is_baby())
      .count();
    assert!((60..=140).contains(&babies), "{babies} babies in 2000");
  }

  #[test]
  fn spec_5_1_only_a_zombie_rolls_a_baby() {
    for seed in 0..200 {
      assert!(!sample(MobKind::Pig, seed).is_baby());
      assert!(!sample(MobKind::Skeleton, seed).is_baby());
    }
  }

  #[test]
  fn spec_5_1_a_baby_zombie_is_0_3_by_0_975_and_an_adult_0_6_by_1_95() {
    let def = Content::get().mob(MobKind::Zombie);
    let baby = Mob::body_params(def, true);
    assert!((baby.width - 0.3).abs() < 1e-9);
    assert!((baby.height - 0.975).abs() < 1e-9);
    assert!((baby.eye_height - 0.875).abs() < 1e-9);
    let adult = Mob::body_params(def, false);
    assert!((adult.width - 0.6).abs() < 1e-9);
    assert!((adult.height - 1.95).abs() < 1e-9);
  }

  #[test]
  fn r574_a_drop_of_three_cells_does_not_hurt_a_villager() {
    // The moves of such a fall add up to a hair more than 3 blocks.
    let c = Content::get();
    let hurt = |kind: MobKind, fall: f64| {
      let mut mob = sample(kind, 4);
      mob.land(fall, None, true, c);
      !mob.take_harm().is_empty()
    };
    let three = 3.000_000_000_000_001;
    assert!(!hurt(MobKind::Villager, three));
    assert!(hurt(MobKind::Villager, 3.1));
    assert!(hurt(MobKind::Cow, three), "as before for the others");
  }

  #[test]
  fn r574_the_child_of_a_villager_is_0_49_by_0_98_and_has_20_health() {
    // Villager document 4.2.
    let def = Content::get().mob(MobKind::Villager);
    let child = Mob::body_params(def, true);
    assert_eq!((child.width, child.height), (0.49, 0.98));
    assert!(child.eye_height < child.height, "the eyes are inside");
    let adult = Mob::body_params(def, false);
    assert_eq!((adult.width, adult.height), (0.6, 1.95));
    assert_eq!(adult.eye_height, def.eye_height);
    let mut villager = sample(MobKind::Villager, 4);
    villager.make_baby();
    assert_eq!((villager.health, villager.max_health()), (20.0, 20.0));
    // The other animals keep the adult size (R448).
    let cow = Content::get().mob(MobKind::Cow);
    let same = Mob::body_params(cow, true) == Mob::body_params(cow, false);
    assert!(same, "a calf has the body of a cow");
  }

  #[test]
  fn spec_5_1_a_baby_zombie_keeps_20_health() {
    let baby = baby_zombie();
    assert_eq!(baby.max_health(), 20.0);
  }

  #[test]
  fn spec_5_1_a_zombie_baby_gives_12_experience_and_an_adult_5() {
    let content = Content::get();
    let mut rng = Rng::new(12);
    let baby = baby_zombie();
    let adult = adult_zombie(12);
    assert_eq!(baby.experience(kill(true, false), content, &mut rng), 12);
    assert_eq!(adult.experience(kill(true, false), content, &mut rng), 5);
    assert_eq!(baby.experience(kill(false, false), content, &mut rng), 0);
  }

  #[test]
  fn spec_5_1_a_zombie_baby_never_grows_up() {
    let mut baby = baby_zombie();
    let age = baby.growth;
    for _ in 0..(2 * BABY_TICKS) {
      baby.tick_breeding();
    }
    assert_eq!(baby.growth, age);
    assert!(baby.is_baby());
  }

  #[test]
  fn spec_5_1_a_zombie_baby_walks_faster_than_an_adult() {
    let def = Content::get().mob(MobKind::Zombie);
    let baby = baby_zombie();
    let adult = adult_zombie(3);
    let fast = def.movement_speed * ZOMBIE_BABY_SPEED;
    assert!((baby.speed(def) - fast).abs() < 1e-9);
    assert!((adult.speed(def) - def.movement_speed).abs() < 1e-9);
  }

  /// The health that a zombie's hit of 3 takes off a player on
  /// `difficulty`, through the player's hurt path (Spec 3.4, 5.3).
  fn zombie_hit_on(difficulty: Difficulty) -> f32 {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    world.difficulty = difficulty;
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(3);
    let mut zombie = adult_zombie(3);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(MobKind::Zombie, feet, content);
    let before = player.health;
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    zombie.tick(EntityId(1), &mut body, &mut ctx, None);
    before - player.health
  }

  #[test]
  fn spec_3_4_a_zombie_hit_of_3_reads_2_5_on_easy_and_4_5_on_hard() {
    assert!((zombie_hit_on(Difficulty::Easy) - 2.5).abs() < 1e-6);
    assert!((zombie_hit_on(Difficulty::Normal) - 3.0).abs() < 1e-6);
    assert!((zombie_hit_on(Difficulty::Hard) - 4.5).abs() < 1e-6);
  }

  #[test]
  fn spec_3_5_a_zombie_takes_no_poison_and_no_regeneration() {
    let mut zombie = adult_zombie(6);
    zombie.health = 10.0;
    zombie.effects.add(timed(Effect::Poison));
    zombie.effects.add(timed(Effect::Regeneration));
    for _ in 0..200 {
      zombie.tick_effects(true);
    }
    assert!(zombie.take_harm().is_empty(), "no poison on the undead");
    assert_eq!(zombie.health, 10.0, "no regeneration on the undead");
  }

  #[test]
  fn spec_3_5_a_living_pig_takes_poison_and_regeneration() {
    let mut pig = sample(MobKind::Pig, 6);
    pig.health = 5.0;
    pig.effects.add(timed(Effect::Poison));
    pig.effects.add(timed(Effect::Regeneration));
    for _ in 0..200 {
      pig.tick_effects(false);
    }
    assert!(!pig.take_harm().is_empty(), "poison hurts the living");
    assert!(pig.health > 5.0, "regeneration heals the living");
  }

  #[test]
  fn spec_5_7_a_player_kill_can_drop_an_iron_ingot_carrot_or_potato() {
    let content = Content::get();
    let zombie = adult_zombie(57);
    let mut rng = Rng::new(57);
    let iron = content.items.id(ItemKind::IronIngot);
    let carrot = content.items.id(ItemKind::Food(FoodKind::Carrot));
    let potato = content.items.id(ItemKind::Food(FoodKind::Potato));
    let (mut iron_n, mut carrot_n, mut potato_n) = (0, 0, 0);
    for _ in 0..20_000 {
      for stack in zombie.loot(kill(true, false), content, &mut rng) {
        if stack.item == iron {
          iron_n += 1;
        } else if stack.item == carrot {
          carrot_n += 1;
        } else if stack.item == potato {
          potato_n += 1;
        }
      }
    }
    let counts = [
      ("iron", iron_n),
      ("carrot", carrot_n),
      ("potato", potato_n),
    ];
    for (name, n) in counts {
      assert!((100..=240).contains(&n), "{name} dropped {n} in 20000");
    }
  }

  #[test]
  fn spec_3_6_without_a_player_only_rotten_flesh_drops() {
    let content = Content::get();
    let zombie = adult_zombie(36);
    let mut rng = Rng::new(36);
    let rotten = content.items.id(ItemKind::Food(FoodKind::RottenFlesh));
    let mut drops = 0;
    for _ in 0..5_000 {
      for stack in zombie.loot(kill(false, false), content, &mut rng) {
        assert_eq!(stack.item, rotten, "only rotten flesh without a player");
        assert!(stack.count <= 2, "rotten flesh is 0 to 2");
        drops += 1;
      }
    }
    assert!(drops > 0, "rotten flesh falls to any killer");
  }

  /// The number of reinforcement calls in `trials` hits by the player on
  /// fresh adult zombies, under `difficulty` (Spec 5.6).
  fn calls_in(trials: u64, difficulty: Difficulty) -> u32 {
    let content = Content::get();
    let src =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let mut rng = Rng::new(56);
    let mut calls = 0;
    for seed in 0..trials {
      let mut zombie = adult_zombie(seed);
      zombie.hurt(&src, 1.0, content);
      if zombie.take_reinforcement(difficulty, &mut rng) {
        calls += 1;
      }
    }
    calls
  }

  #[test]
  fn spec_5_6_on_hard_about_one_hit_in_twenty_calls_a_reinforcement() {
    let calls = calls_in(4_000, Difficulty::Hard);
    assert!((120..=280).contains(&calls), "{calls} calls in 4000 hits");
  }

  #[test]
  fn spec_5_6_easy_and_normal_never_call_a_reinforcement() {
    assert_eq!(calls_in(1_000, Difficulty::Normal), 0);
    assert_eq!(calls_in(1_000, Difficulty::Easy), 0);
  }

  #[test]
  fn spec_5_6_only_a_zombie_calls_whatever_hurt_it_and_once() {
    // R530: a zombie hurt by any cause may call, not only one hurt by the
    // player. Before R530 a burning zombie never called.
    let content = Content::get();
    let mut rng = Rng::new(57);
    let player_hit =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let fire = DamageSource::new(DamageType::OnFire);
    let mut pig = sample(MobKind::Pig, 57);
    pig.hurt(&player_hit, 1.0, content);
    assert!(!pig.take_reinforcement(Difficulty::Hard, &mut rng));
    let mut zombie = adult_zombie(58);
    zombie.hurt(&player_hit, 1.0, content);
    zombie.take_reinforcement(Difficulty::Hard, &mut rng);
    assert!(!zombie.take_reinforcement(Difficulty::Hard, &mut rng));
    // The calls of a burning zombie, over many hurts, on Hard and Normal.
    let mut calls = |difficulty: Difficulty| {
      let mut calls = 0;
      for seed in 0..2_000 {
        let mut burnt = adult_zombie(seed);
        burnt.hurt(&fire, 1.0, content);
        if burnt.take_reinforcement(difficulty, &mut rng) {
          calls += 1;
        }
      }
      calls
    };
    let hard = calls(Difficulty::Hard);
    assert!((40..=180).contains(&hard), "{hard} calls in 2000 on Hard");
    assert_eq!(calls(Difficulty::Normal), 0, "Normal never calls");
    // A hurt that did no harm (a dead zombie takes nothing) calls nobody.
    let mut dead = adult_zombie(59);
    dead.health = 0.0;
    assert!(dead.hurt(&fire, 1.0, content).is_none());
    assert!(!dead.take_reinforcement(Difficulty::Hard, &mut rng));
  }

  /// Ticks `zombie` once at (8.5, 64, 8.5) of `world`, with the player far
  /// off, and returns the burn counter that it leaves (Spec 5.4).
  fn burn_after_a_tick(
    zombie: &mut Mob,
    world: &mut World,
    in_water: bool,
  ) -> i32 {
    let content = Content::get();
    let far = Vec3::new(200.5, 64.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut rng = Rng::new(54);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut body = body_of(zombie.kind, feet, content);
    body.in_water = in_water;
    let mut ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    zombie.tick(EntityId(1), &mut body, &mut ctx, None);
    body.fire_ticks
  }

  #[test]
  fn spec_5_4_a_zombie_burns_in_daylight_under_open_sky() {
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(6_000);
    let mut zombie = adult_zombie(54);
    assert!(burn_after_a_tick(&mut zombie, &mut world, false) > 0);
  }

  #[test]
  fn spec_5_4_a_zombie_baby_burns_like_an_adult() {
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(6_000);
    let mut baby = baby_zombie();
    assert!(burn_after_a_tick(&mut baby, &mut world, false) > 0);
  }

  #[test]
  fn spec_5_4_a_zombie_does_not_burn_at_night() {
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(18_000);
    let mut zombie = adult_zombie(54);
    assert_eq!(burn_after_a_tick(&mut zombie, &mut world, false), 0);
  }

  #[test]
  fn spec_5_4_a_zombie_under_a_roof_does_not_burn() {
    let mut world = sealed_world(BlockKind::GrassBlock);
    world.clock.set(6_000);
    let mut zombie = adult_zombie(54);
    assert_eq!(burn_after_a_tick(&mut zombie, &mut world, false), 0);
  }

  #[test]
  fn spec_5_4_a_zombie_in_water_does_not_burn() {
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(6_000);
    let mut zombie = adult_zombie(54);
    assert_eq!(burn_after_a_tick(&mut zombie, &mut world, true), 0);
  }

  /// One blow of `kind` at a survival player on `difficulty`, as the points
  /// it took and whether the player is withered (four-creatures spec 3.4,
  /// 8.3). The player stands in reach, with no armour.
  fn blow_of(kind: MobKind, difficulty: Difficulty) -> (f32, bool) {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    world.difficulty = difficulty;
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(3);
    let mut mob = sample(kind, 3);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(kind, feet, content);
    let before = player.health;
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    mob.tick(EntityId(1), &mut body, &mut ctx, None);
    (before - player.health, player.is_withered())
  }

  #[test]
  fn four_creatures_a_wither_blow_is_8_on_normal_5_easy_12_hard() {
    let hit = |difficulty: Difficulty| {
      blow_of(MobKind::WitherSkeleton, difficulty).0
    };
    assert!((hit(Difficulty::Normal) - 8.0).abs() < 1e-6);
    assert!((hit(Difficulty::Easy) - 5.0).abs() < 1e-6);
    assert!((hit(Difficulty::Hard) - 12.0).abs() < 1e-6);
  }

  #[test]
  fn four_creatures_a_wither_blow_withers_and_a_zombie_blow_does_not() {
    let (_, wither) = blow_of(MobKind::WitherSkeleton, Difficulty::Normal);
    let (_, zombie) = blow_of(MobKind::Zombie, Difficulty::Normal);
    assert!(wither, "a blow withers the player (section 8.3)");
    assert!(!zombie, "a zombie blow does not wither");
  }

  #[test]
  fn four_creatures_a_wither_skeleton_walks_faster_only_while_hunting() {
    let content = Content::get();
    let def = content.mob(MobKind::WitherSkeleton);
    let mut wither = sample(MobKind::WitherSkeleton, 4);
    assert_eq!(wither.speed(def), 0.25, "at rest (section 8.1)");
    wither.brain = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    assert_eq!(wither.speed(def), 0.3125, "while it hunts (section 8.1)");
  }

  #[test]
  fn four_creatures_a_wither_skeleton_does_not_burn_in_daylight() {
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(6_000);
    let mut zombie = adult_zombie(54);
    assert!(burn_after_a_tick(&mut zombie, &mut world, false) > 0);
    let mut wither = sample(MobKind::WitherSkeleton, 54);
    assert_eq!(burn_after_a_tick(&mut wither, &mut world, false), 0);
  }

  /// One tick of a mob of `kind` that lava has just set alight, with the
  /// player far off. Returns the burn counter it leaves and the harm it
  /// takes (four-creatures spec 8.4).
  fn lava_tick(kind: MobKind) -> (i32, Vec<(DamageType, f32)>) {
    let content = Content::get();
    // A floor, so that the body lands and takes no fall damage.
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    let far = Vec3::new(200.5, 64.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut rng = Rng::new(5);
    let mut mob = sample(kind, 5);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut body = body_of(kind, feet, content);
    body.in_lava = true;
    // The burn that lava sets on entry (L1909).
    body.fire_ticks = 300;
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    mob.tick(EntityId(1), &mut body, &mut ctx, None);
    (body.fire_ticks, mob.take_harm())
  }

  #[test]
  fn four_creatures_lava_sets_no_burn_on_a_wither_skeleton() {
    let (burn, harm) = lava_tick(MobKind::WitherSkeleton);
    assert_eq!(burn, 0, "no burn counter runs");
    assert!(harm.is_empty(), "no burning harm");
    let (_, zombie_harm) = lava_tick(MobKind::Zombie);
    assert!(!zombie_harm.is_empty(), "lava burns a zombie");
  }

  #[test]
  fn four_creatures_a_fire_or_lava_hit_does_not_hurt_a_wither_skeleton() {
    let content = Content::get();
    let mut wither = sample(MobKind::WitherSkeleton, 6);
    for kind in [DamageType::Lava, DamageType::InFire, DamageType::OnFire] {
      let src = DamageSource::new(kind);
      assert!(wither.hurt(&src, 4.0, content).is_none(), "{kind:?}");
    }
    assert_eq!(wither.health, 20.0, "fire and lava do nothing to it");
    let mut zombie = sample(MobKind::Zombie, 6);
    let lava = DamageSource::new(DamageType::Lava);
    assert!(zombie.hurt(&lava, 4.0, content).is_some(), "a zombie burns");
  }

  #[test]
  fn four_creatures_the_wither_skeleton_is_undead() {
    let content = Content::get();
    assert!(content.mob(MobKind::WitherSkeleton).undead, "section 3.5");
    let mut wither = sample(MobKind::WitherSkeleton, 7);
    wither.health = 10.0;
    wither.effects.add(timed(Effect::Poison));
    wither.effects.add(timed(Effect::Regeneration));
    for _ in 0..200 {
      wither.tick_effects(true);
    }
    assert!(wither.take_harm().is_empty(), "no poison on the undead");
    assert_eq!(wither.health, 10.0, "no regeneration on the undead");
  }

  #[test]
  fn four_creatures_a_wither_skeleton_drops_coal_a_third_of_the_time() {
    // Section 8.5: coal 0 or 1 on average 1 time in 3; bone 0 to 2.
    let content = Content::get();
    let coal = content.items.id(ItemKind::Coal);
    let bone = content.items.id(ItemKind::Bone);
    let mut coal_total = 0_u32;
    let mut bone_total = 0_u32;
    for seed in 0..600 {
      let wither = sample(MobKind::WitherSkeleton, seed);
      let mut rng = Rng::new(seed);
      for stack in wither.loot(kill(false, false), content, &mut rng) {
        if stack.item == coal {
          assert!(stack.count <= 1, "coal is 0 or 1");
          coal_total += u32::from(stack.count);
        } else if stack.item == bone {
          assert!(stack.count <= 2, "bone is 0 to 2");
          bone_total += u32::from(stack.count);
        }
      }
    }
    assert!((160..=240).contains(&coal_total), "{coal_total} in 600");
    assert!(bone_total > 0, "bone falls");
  }

  /// A single item of `kind`.
  fn piece(kind: ItemKind) -> ItemStack {
    ItemStack::of(kind, 1, Content::get())
  }

  fn iron_sword() -> ItemKind {
    ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron)
  }

  fn helmet_of(material: haiku_content::ArmorMaterial) -> ItemKind {
    ItemKind::Armor(haiku_content::ArmorPiece::Helmet, material)
  }

  /// The points that one blow of `mob` takes off a survival player in
  /// reach on `difficulty`, through the player's hurt path.
  fn blow_by(mut mob: Mob, difficulty: Difficulty) -> f32 {
    let content = Content::get();
    let mut world = World::new(1, Rng::new(1), content);
    world.difficulty = difficulty;
    let mut player =
      Player::new(Vec3::new(1.5, 0.0, 0.5), GameMode::Survival, content);
    let mut rng = Rng::new(3);
    let feet = Vec3::new(0.5, 0.0, 0.5);
    let mut body = body_of(mob.kind, feet, content);
    let before = player.health;
    let mut ctx = MobTickContext {
      world: &mut world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    mob.tick(EntityId(1), &mut body, &mut ctx, None);
    before - player.health
  }

  #[test]
  fn r527_a_zombie_with_an_iron_sword_hits_harder_by_its_figure() {
    // The iron sword adds 5 (its added damage, material included), so
    // the blow is 3 and 5: 8 on Normal. The difficulty rule of spec 3.4
    // then gives 5 on Easy and 12 on Hard.
    let content = Content::get();
    let armed = || {
      let mut zombie = adult_zombie(3);
      zombie.equip(
        EquipmentSlot::Mainhand,
        Some(piece(iron_sword())),
        content,
      );
      zombie
    };
    for (difficulty, bare, with_sword) in [
      (Difficulty::Easy, 2.5, 5.0),
      (Difficulty::Normal, 3.0, 8.0),
      (Difficulty::Hard, 4.5, 12.0),
    ] {
      let got = blow_by(adult_zombie(3), difficulty);
      assert!((got - bare).abs() < 1e-5, "{difficulty:?} bare: {got}");
      let got = blow_by(armed(), difficulty);
      assert!((got - with_sword).abs() < 1e-5, "{difficulty:?}: {got}");
    }
  }

  #[test]
  fn r527_an_iron_shovel_adds_its_own_figure() {
    let content = Content::get();
    let mut zombie = adult_zombie(3);
    let shovel = ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron);
    zombie.equip(EquipmentSlot::Mainhand, Some(piece(shovel)), content);
    // 3 by hand and the shovel's added 3.5.
    let got = blow_by(zombie, Difficulty::Normal);
    assert!((got - 6.5).abs() < 1e-5, "{got}");
  }

  #[test]
  fn r527_the_wither_skeleton_keeps_8_5_and_12_with_its_stone_sword() {
    // The roster's 8 is the figure with the stone sword (spec 8.3): the
    // hand figure is 8 less the sword's 4, so the sword puts it back.
    let wither = || sample(MobKind::WitherSkeleton, 3);
    assert!((blow_by(wither(), Difficulty::Normal) - 8.0).abs() < 1e-5);
    assert!((blow_by(wither(), Difficulty::Easy) - 5.0).abs() < 1e-5);
    assert!((blow_by(wither(), Difficulty::Hard) - 12.0).abs() < 1e-5);
  }

  #[test]
  fn r527_a_wither_skeleton_with_another_weapon_or_none_differs() {
    let content = Content::get();
    let mut iron = sample(MobKind::WitherSkeleton, 3);
    iron.equip(EquipmentSlot::Mainhand, Some(piece(iron_sword())), content);
    // The hand figure 4 and the iron sword's 5.
    assert!((blow_by(iron, Difficulty::Normal) - 9.0).abs() < 1e-5);
    let mut bare = sample(MobKind::WitherSkeleton, 3);
    bare.equip(EquipmentSlot::Mainhand, None, content);
    assert!((blow_by(bare, Difficulty::Normal) - 4.0).abs() < 1e-5);
  }

  #[test]
  fn r527_clear_equipment_empties_every_slot_and_the_hand_flag() {
    let content = Content::get();
    let mut zombie = adult_zombie(3);
    zombie.equip(
      EquipmentSlot::Mainhand,
      Some(piece(iron_sword())),
      content,
    );
    zombie.set_left_handed(true);
    zombie.clear_equipment();
    assert!(zombie.equipment().is_empty());
    assert!(!zombie.equipment().left_handed());
  }

  /// A skeleton from `seed` with an empty hand.
  fn bowless_skeleton(seed: u64) -> Mob {
    let mut skeleton = sample(MobKind::Skeleton, seed);
    skeleton.equip(EquipmentSlot::Mainhand, None, Content::get());
    skeleton
  }

  #[test]
  fn r527_a_skeleton_without_a_bow_strikes_for_2_by_hand() {
    // Spec 6.3: 2 points, and the difficulty rule gives 2 on Easy
    // (half and 1) and 3 on Hard.
    for (difficulty, want) in [
      (Difficulty::Easy, 2.0),
      (Difficulty::Normal, 2.0),
      (Difficulty::Hard, 3.0),
    ] {
      let got = blow_by(bowless_skeleton(3), difficulty);
      assert!((got - want).abs() < 1e-5, "{difficulty:?}: {got}");
    }
  }

  #[test]
  fn r527_a_skeleton_without_a_bow_never_shoots() {
    let mut world = room(false);
    let player_at = |_: u32| PLAYER_AT;
    let armed = shots_over(&mut world, SKELETON_AT, &player_at, 300);
    assert!(!armed.is_empty(), "the control skeleton shoots");
    let bowless = bowless_skeleton(21);
    let shots =
      shots_by(bowless, &mut world, SKELETON_AT, &player_at, 300);
    assert!(shots.is_empty(), "no bow, no arrow: {shots:?}");
  }

  #[test]
  fn r527_a_skeleton_that_loses_its_bow_mid_draw_stops_drawing() {
    let content = Content::get();
    let mut world = room(false);
    let mut player = Player::new(PLAYER_AT, GameMode::Survival, content);
    let mut rng = Rng::new(21);
    let mut body = body_of(MobKind::Skeleton, SKELETON_AT, content);
    let mut skeleton = sample(MobKind::Skeleton, 21);
    let mut shot = false;
    for tick in 1..=200 {
      if tick == 10 {
        skeleton.equip(EquipmentSlot::Mainhand, None, content);
      }
      body.pos = SKELETON_AT;
      body.velocity = Vec3::ZERO;
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      skeleton.tick(EntityId(1), &mut body, &mut ctx, None);
      shot |= skeleton.take_arrow().is_some();
    }
    assert!(!shot, "the draw of tick 1 to 9 never finishes");
  }

  /// What `mob` shows in the sun over `ticks` ticks at noon on open
  /// ground, as (burn counter, helmet damage or None once it is gone)
  /// after each tick. The player is far off, and the body is put back
  /// between ticks. Stops at the first tick that the mob burns.
  fn sun_run(mob: &mut Mob, ticks: u32) -> Vec<(i32, Option<u16>)> {
    let content = Content::get();
    let mut world = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    world.clock.set(6_000);
    sun_run_in(mob, &mut world, ticks, content)
  }

  fn sun_run_in(
    mob: &mut Mob,
    world: &mut World,
    ticks: u32,
    content: &'static Content,
  ) -> Vec<(i32, Option<u16>)> {
    let far = Vec3::new(200.5, 64.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut rng = Rng::new(527);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let mut body = body_of(mob.kind, feet, content);
    mob.brain = MobBrain::Idle { cooldown: 100_000 };
    let mut seen = Vec::new();
    for _ in 0..ticks {
      body.pos = feet;
      body.velocity = Vec3::ZERO;
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      mob.tick(EntityId(1), &mut body, &mut ctx, None);
      let worn = mob.equipped(EquipmentSlot::Head).map(|h| h.damage);
      seen.push((body.fire_ticks, worn));
      if body.fire_ticks > 0 {
        break;
      }
    }
    seen
  }

  /// The M3 helmet case for `mob`: no fire while the helmet is on, the
  /// helmet wears, breaks, and then the creature burns (spec 5.4, 6.4).
  fn assert_helmet_stops_the_sun(mut mob: Mob) {
    let content = Content::get();
    let leather = helmet_of(haiku_content::ArmorMaterial::Leather);
    mob.equip(EquipmentSlot::Head, Some(piece(leather)), content);
    let run = sun_run(&mut mob, 20_000);
    let broke = run
      .iter()
      .position(|(_, worn)| worn.is_none())
      .expect("the helmet breaks");
    for (tick, (fire, worn)) in run[..broke].iter().enumerate() {
      assert_eq!(*fire, 0, "tick {tick}: no fire under a helmet");
      assert!(worn.is_some(), "tick {tick}: the helmet is on");
    }
    let worn: Vec<u16> = run[..broke].iter().filter_map(|r| r.1).collect();
    assert!(worn.windows(2).all(|w| w[0] <= w[1]), "wear never mends");
    assert!(worn.iter().any(|d| *d > 0), "the helmet wears");
    assert!(
      worn.last().is_some_and(|d| *d < 55),
      "it breaks at 55, so the last worn value is below that"
    );
    let last = run.last().expect("a run");
    assert!(last.0 > 0, "after the break the creature burns");
    assert_eq!(run[broke].0, 0, "the tick the helmet breaks is not a burn");
    assert_eq!(run.len(), broke + 2, "it burns on the next tick");
  }

  #[test]
  fn r527_a_helmeted_zombie_does_not_burn_until_the_helmet_breaks() {
    assert_helmet_stops_the_sun(adult_zombie(54));
  }

  #[test]
  fn r527_a_helmeted_baby_zombie_is_protected_too() {
    assert_helmet_stops_the_sun(baby_zombie());
  }

  #[test]
  fn r527_a_helmeted_skeleton_does_not_burn_until_the_helmet_breaks() {
    assert_helmet_stops_the_sun(sample(MobKind::Skeleton, 54));
  }

  #[test]
  fn r527_a_bare_skeleton_and_zombie_burn_at_once_at_noon() {
    for mob in [sample(MobKind::Skeleton, 54), adult_zombie(54)] {
      let mut mob = mob;
      let run = sun_run(&mut mob, 5);
      assert_eq!(run.len(), 1, "burning on the first tick");
      assert!(run[0].0 > 0);
    }
  }

  #[test]
  fn r527_a_helmet_does_not_wear_under_a_roof_or_at_night() {
    let content = Content::get();
    let iron = helmet_of(haiku_content::ArmorMaterial::Iron);
    let mut roofed = sealed_world(BlockKind::GrassBlock);
    roofed.clock.set(6_000);
    let mut night = floor_world(Biome::Plains, BlockKind::GrassBlock, false);
    night.clock.set(18_000);
    for world in [&mut roofed, &mut night] {
      let mut zombie = adult_zombie(54);
      zombie.equip(EquipmentSlot::Head, Some(piece(iron)), content);
      let run = sun_run_in(&mut zombie, world, 500, content);
      assert_eq!(run.len(), 500);
      assert!(run.iter().all(|r| *r == (0, Some(0))), "no wear, no fire");
    }
  }

  #[test]
  fn r527_worn_armour_protects_and_does_not_wear_out() {
    let content = Content::get();
    let hit = DamageSource::new(DamageType::MobAttack);
    let mut bare = adult_zombie(4);
    bare.hurt(&hit, 4.0, content).expect("a hit");
    let natural = 20.0 - bare.health;
    assert!((natural - armored(4.0, 2.0, 0.0)).abs() < 1e-5);
    let mut capped = adult_zombie(4);
    let iron = helmet_of(haiku_content::ArmorMaterial::Iron);
    capped.equip(EquipmentSlot::Head, Some(piece(iron)), content);
    capped.hurt(&hit, 4.0, content).expect("a hit");
    let worn = 20.0 - capped.health;
    // The natural 2 points and the iron helmet's 2.
    assert!((worn - armored(4.0, 4.0, 0.0)).abs() < 1e-5, "{worn}");
    assert!(worn < natural, "the helmet protects");
    for _ in 0..20 {
      capped.damage_window = DamageWindow::default();
      capped.hurt(&hit, 1.0, content);
    }
    let helmet = capped.equipped(EquipmentSlot::Head).expect("still on");
    assert_eq!(helmet.damage, 0, "armour does not wear out");
  }

  #[test]
  fn r527_toughness_of_worn_armour_counts() {
    // A diamond helmet gives 3 points and 2 toughness: the divisor of the
    // effective armour is 2.5 and not 2.
    let plain = armored(4.0, 5.0, 0.0);
    let tough = armored(4.0, 5.0, 2.0);
    assert!(tough < plain, "{tough} against {plain}");
  }

  #[test]
  fn r527_each_piece_drops_at_8_5_percent_on_a_player_kill_only() {
    let content = Content::get();
    let n = 40_000_u32;
    let mut zombie = adult_zombie(8);
    let mut sword = piece(iron_sword());
    sword.damage = 9;
    zombie.equip(EquipmentSlot::Mainhand, Some(sword.clone()), content);
    let mut helmet = piece(helmet_of(haiku_content::ArmorMaterial::Iron));
    helmet.damage = 3;
    zombie.equip(EquipmentSlot::Head, Some(helmet.clone()), content);
    let mut rng = Rng::new(85);
    let (mut swords, mut helmets, mut other) = (0_u32, 0_u32, 0_u32);
    for _ in 0..n {
      for stack in zombie.loot(kill(true, false), content, &mut rng) {
        if stack.item == sword.item {
          assert_eq!(stack, sword, "with the durability it has left");
          swords += 1;
        } else if stack.item == helmet.item {
          assert_eq!(stack, helmet, "with the durability it has left");
          helmets += 1;
        } else {
          other += 1;
        }
      }
    }
    // 8.5 percent of 40,000 is 3,400, with a deviation of 56.
    for got in [swords, helmets] {
      assert!((3_180..=3_620).contains(&got), "{got} of {n}");
    }
    assert!(other > 0, "the ordinary drops are unchanged");
    for _ in 0..n {
      let drops = zombie.loot(kill(false, false), content, &mut rng);
      let none = drops
        .iter()
        .all(|s| s.item != sword.item && s.item != helmet.item);
      assert!(none, "no rare drop without a player kill");
    }
  }

  #[test]
  fn r670_a_piece_with_the_curse_of_vanishing_never_drops() {
    let content = Content::get();
    let mut zombie = adult_zombie(4);
    let iron = helmet_of(haiku_content::ArmorMaterial::Iron);
    let cursed = piece(iron).with_vanishing(content);
    let helmet = cursed.item;
    zombie.equip(EquipmentSlot::Head, Some(cursed), content);
    let mut rng = Rng::new(670);
    for _ in 0..2_000 {
      let drops = zombie.loot(kill(true, false), content, &mut rng);
      assert!(drops.iter().all(|stack| stack.item != helmet));
    }
  }

  #[test]
  fn r670_protection_on_worn_armour_counts_for_a_creature() {
    let content = Content::get();
    let hit = DamageSource::new(DamageType::MobAttack);
    let taken = |level: Option<u8>| {
      let mut mob = adult_zombie(4);
      let iron = helmet_of(haiku_content::ArmorMaterial::Iron);
      let enchants = level
        .map(|n| (haiku_content::Enchantment::Protection, n))
        .into_iter()
        .collect();
      let helmet = piece(iron).with_enchants(enchants, content);
      mob.equip(EquipmentSlot::Head, Some(helmet), content);
      mob.hurt(&hit, 4.0, content).expect("a hit").dealt
    };
    // [L4682]: each point takes a twenty-fifth.
    let (bare, guarded) = (taken(None), taken(Some(4)));
    assert!((guarded - bare * 21.0 / 25.0).abs() < 1e-5, "{guarded}");
  }

  #[test]
  fn r527_a_skeleton_drops_its_bow_and_a_wither_its_sword() {
    let content = Content::get();
    let cases = [
      (MobKind::Skeleton, ItemKind::Bow),
      (
        MobKind::WitherSkeleton,
        ItemKind::Tool(ToolKind::Sword, ToolMaterial::Stone),
      ),
    ];
    for (kind, item) in cases {
      let id = content.items.id(item);
      let mob = sample(kind, 9);
      let mut rng = Rng::new(86);
      let n = 20_000_u32;
      let mut player_kills = 0;
      let mut other_kills = 0;
      for _ in 0..n {
        player_kills += mob
          .loot(kill(true, false), content, &mut rng)
          .iter()
          .filter(|s| s.item == id)
          .count();
        other_kills += mob
          .loot(kill(false, false), content, &mut rng)
          .iter()
          .filter(|s| s.item == id)
          .count();
      }
      // 8.5 percent of 20,000 is 1,700, with a deviation of 40.
      assert!((1_550..=1_850).contains(&player_kills), "{kind:?}");
      assert_eq!(other_kills, 0, "{kind:?}: not on another death");
    }
  }

  #[test]
  fn r691_looting_raises_the_chance_of_the_bow_by_a_point_a_level() {
    // Bow document, 10: 8.5 percent, and 11.5 with Looting III (L4848).
    let content = Content::get();
    let bow = content.items.id(ItemKind::Bow);
    let mob = sample(MobKind::Skeleton, 9);
    let mut rng = Rng::new(87);
    let looter = kill(true, false).with_looting(3);
    let mut found = 0_u32;
    for _ in 0..20_000 {
      let drops = mob.loot(looter, content, &mut rng);
      found += drops.iter().filter(|s| s.item == bow).count() as u32;
    }
    // 11.5 percent of 20,000 is 2,300, with a deviation of 45.
    assert!((2_120..=2_480).contains(&found), "{found} bows");
  }

  #[test]
  #[should_panic(expected = "carries and wears nothing")]
  fn r527_a_creeper_cannot_be_given_gear() {
    let content = Content::get();
    let mut creeper = sample(MobKind::Creeper, 1);
    let sword = Some(piece(iron_sword()));
    creeper.equip(EquipmentSlot::Mainhand, sword, content);
  }

  #[test]
  fn r527_equip_returns_the_item_that_was_there() {
    let content = Content::get();
    let mut skeleton = sample(MobKind::Skeleton, 2);
    let old = skeleton.equip(EquipmentSlot::Mainhand, None, content);
    assert_eq!(old, Some(piece(ItemKind::Bow)));
    assert!(skeleton.equipped(EquipmentSlot::Mainhand).is_none());
    assert!(skeleton.equipment().is_empty());
  }

  #[test]
  fn r527_creatures_without_a_hand_roll_start_bare() {
    for kind in [MobKind::Creeper, MobKind::Pig, MobKind::Villager] {
      assert!(sample(kind, 5).equipment().is_empty(), "{kind:?}");
    }
    assert!(sample(MobKind::Zombie, 5).equipment().is_empty());
  }

  // ------------------------------------------------------------------
  // R530: the smaller creature rules.
  // ------------------------------------------------------------------

  /// Whether a `kind` mob at (`from`.0, 63, `from`.1) notices a survival
  /// player at (`to`.0, 63, `to`.1) in `world`, the player wearing `head`
  /// in the head slot and sneaking when `sneaking` is set (spec 3.2).
  fn notices_wearing(
    world: &mut World,
    kind: MobKind,
    from: (f64, f64),
    to: (f64, f64),
    worn: (Option<HeadKind>, bool),
  ) -> bool {
    let content = Content::get();
    let (head, sneaking) = worn;
    let mut player = Player::new(
      Vec3::new(to.0, 63.0, to.1),
      GameMode::Survival,
      content,
    );
    player.sneaking = sneaking;
    if let Some(head) = head {
      let slot = PlayerInventory::ARMOR.start;
      let stack = ItemStack::of(ItemKind::Head(head), 1, content);
      *player.inventory.slot_mut(slot) = Some(stack);
    }
    let mut rng = Rng::new(15);
    let mob = sample(kind, 15);
    let body = body_of(kind, Vec3::new(from.0, 63.0, from.1), content);
    let ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    let dist = gap(&body, &ctx).length();
    mob.notices(&body, &ctx, content.mob(kind), dist)
  }

  #[test]
  fn r530_a_head_of_its_own_kind_halves_the_notice_range() {
    let mut world = room(false);
    // Range 16, so 8 with the head: a player 7.5 blocks off is noticed
    // either way, one 8.5 blocks off only without it.
    let cases = [
      (MobKind::Skeleton, HeadKind::Skeleton),
      (MobKind::Creeper, HeadKind::Creeper),
      (MobKind::WitherSkeleton, HeadKind::WitherSkeleton),
    ];
    for (kind, head) in cases {
      let mut at = |dist: f64, head: Option<HeadKind>| {
        let to = (1.5 + dist, 8.5);
        notices_wearing(&mut world, kind, (1.5, 8.5), to, (head, false))
      };
      assert!(at(7.5, None), "{kind:?} sees a bare player at 7.5");
      assert!(at(7.5, Some(head)), "{kind:?} sees the head at 7.5");
      assert!(at(8.5, None), "{kind:?} sees a bare player at 8.5");
      assert!(!at(8.5, Some(head)), "{kind:?} loses the head at 8.5");
    }
    // The zombie's range of 35 halves to 17.5: 12.7 blocks diagonally is
    // inside, 21.2 blocks (the far corner of the chunk) is outside.
    let mut zombie = |to: f64, head: Option<HeadKind>| {
      let worn = (head, false);
      let at = (0.5, 0.5);
      notices_wearing(&mut world, MobKind::Zombie, at, (to, to), worn)
    };
    assert!(zombie(15.5, None), "a bare player at 21.2 is seen");
    assert!(!zombie(15.5, Some(HeadKind::Zombie)), "17.5 is the limit");
    assert!(zombie(9.5, Some(HeadKind::Zombie)), "12.7 is inside");
  }

  #[test]
  fn r530_only_the_head_of_its_own_kind_halves_the_range() {
    let mut world = room(false);
    let far = (1.5 + 8.5, 8.5);
    let at = |world: &mut World, head: Option<HeadKind>| {
      let worn = (head, false);
      notices_wearing(world, MobKind::Skeleton, (1.5, 8.5), far, worn)
    };
    assert!(at(&mut world, Some(HeadKind::Zombie)), "a zombie head");
    assert!(at(&mut world, Some(HeadKind::Creeper)), "a creeper head");
    assert!(
      at(&mut world, Some(HeadKind::WitherSkeleton)),
      "a wither skull does not fool a skeleton"
    );
    assert!(!at(&mut world, Some(HeadKind::Skeleton)), "its own skull");
  }

  #[test]
  fn r530_the_head_range_composes_with_sneaking() {
    // Sneaking cuts 16 to 14 (spec 3.2), the head halves that to 7.
    let mut world = room(false);
    let at = |world: &mut World, dist: f64| {
      let worn = (Some(HeadKind::Creeper), true);
      let to = (1.5 + dist, 8.5);
      notices_wearing(world, MobKind::Creeper, (1.5, 8.5), to, worn)
    };
    assert!(at(&mut world, 6.9));
    assert!(!at(&mut world, 7.1));
  }

  /// The loot of `kills` kills of a `kind` mob, as the counts of each item.
  fn loot_totals(
    kind: MobKind,
    kills: u64,
    kill: KillContext,
  ) -> std::collections::BTreeMap<String, (u32, u8)> {
    let content = Content::get();
    let mut rng = Rng::new(530);
    let mut totals = std::collections::BTreeMap::new();
    for seed in 0..kills {
      let mob = sample(kind, seed);
      for stack in mob.loot(kill, content, &mut rng) {
        let name = stack.def(content).name.to_string();
        let entry = totals.entry(name).or_insert((0_u32, 0_u8));
        entry.0 += u32::from(stack.count);
        entry.1 = entry.1.max(stack.count);
      }
    }
    totals
  }

  #[test]
  fn r530_each_looting_level_raises_the_largest_ordinary_count_by_one() {
    // Rotten flesh is 0 to 2, so Looting II reaches 4 and no more.
    for level in 0..=3_u8 {
      let kill = kill(true, false).with_looting(level);
      let totals = loot_totals(MobKind::Zombie, 3_000, kill);
      let (_, most) = totals["rotten_flesh"];
      assert_eq!(most, 2 + level, "Looting {level}: the largest count");
    }
    // The average of 0 to 2 is 1, and of 0 to 4 is 2.
    let plain = loot_totals(MobKind::Zombie, 3_000, kill(true, false));
    let two = loot_totals(
      MobKind::Zombie,
      3_000,
      kill(true, false).with_looting(2),
    );
    let (plain, raised) = (plain["rotten_flesh"].0, two["rotten_flesh"].0);
    assert!(raised > plain * 3 / 2, "{raised} against {plain}");
  }

  #[test]
  fn r530_looting_does_not_raise_the_rare_drops_or_a_creepers_other_loot() {
    // The zombie's iron ingot is one at a time whatever the level.
    let kill = kill(true, false).with_looting(3);
    let totals = loot_totals(MobKind::Zombie, 30_000, kill);
    let (count, most) = totals["iron_ingot"];
    assert!(count > 0, "the iron ingot drops now and then");
    assert_eq!(most, 1, "a rare drop is not raised");
    // Gunpowder 0 to 2 becomes 0 to 5 at Looting III.
    let powder = loot_totals(MobKind::Creeper, 3_000, kill)["gunpowder"];
    assert_eq!(powder.1, 5);
  }

  #[test]
  fn r530_a_wither_skull_comes_one_kill_in_forty_by_a_player() {
    // Spec 8.5: 2.5 percent, plus 1 point in 100 per level of Looting,
    // and only when a player makes the kill.
    let kills = 40_000;
    let skulls = |kill: KillContext| {
      loot_totals(MobKind::WitherSkeleton, kills, kill)
        .get("wither_skeleton_skull")
        .map_or(0, |entry| entry.0)
    };
    let expect = |level: u8| {
      f64::from(kills as u32) * (0.025 + 0.01 * f64::from(level))
    };
    for level in 0..=3_u8 {
      let got = f64::from(skulls(kill(true, false).with_looting(level)));
      let want = expect(level);
      assert!(
        (got - want).abs() < 0.15 * want,
        "Looting {level}: {got} skulls where about {want}"
      );
    }
    assert_eq!(skulls(kill(false, false)), 0, "no player, no skull");
    // A charged blast leaves the skull to the blast's own head rule.
    let blast = kill(true, false).with_charged_blast();
    assert_eq!(skulls(blast), 0, "the blast decides");
  }

  /// The events of ticking `creeper` once with its feet at `feet` and the
  /// player at `player`, in `world`.
  fn tick_events(
    creeper: &mut Mob,
    world: &mut World,
    player: Vec3,
  ) -> Vec<EntityEvent> {
    let feet = Vec3::new(0.5, 63.0, 0.5);
    creeper_tick(creeper, world, feet, player, None).0
  }

  fn hisses_in(events: &[EntityEvent]) -> usize {
    events
      .iter()
      .filter(|event| matches!(event, EntityEvent::Hissed { .. }))
      .count()
  }

  #[test]
  fn r530_a_creeper_hisses_once_when_the_fuse_starts() {
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 22);
    let near = Vec3::new(2.5, 63.0, 0.5);
    let far = Vec3::new(12.5, 63.0, 0.5);
    let mut hisses = 0;
    // Out of range nothing runs, so nothing hisses.
    hisses += hisses_in(&tick_events(&mut creeper, &mut world, far));
    assert_eq!(hisses, 0, "no fuse, no hiss");
    // Within 3 blocks the fuse starts on the first tick: one hiss, and
    // the ticks that follow do not hiss again.
    let first = tick_events(&mut creeper, &mut world, near);
    assert_eq!(hisses_in(&first), 1, "the hiss comes with the fuse");
    for _ in 0..10 {
      let more = tick_events(&mut creeper, &mut world, near);
      assert_eq!(hisses_in(&more), 0, "one hiss for one fuse");
    }
    // The fuse is cancelled past 7 blocks and runs down; when it starts
    // again it hisses again.
    for _ in 0..3 {
      assert_eq!(hisses_in(&tick_events(&mut creeper, &mut world, far)), 0);
    }
    assert_eq!(creeper.swell, 8, "the fuse unwinds");
    let again = tick_events(&mut creeper, &mut world, near);
    assert_eq!(hisses_in(&again), 1, "a restarted fuse hisses again");
    let at = again.iter().find_map(|event| match event {
      EntityEvent::Hissed { at, .. } => Some(*at),
      _ => None,
    });
    assert_eq!(at.map(|p| (p.x, p.z)), Some((0.5, 0.5)), "at the creeper");
  }

  #[test]
  fn r530_a_forced_creeper_hisses_when_lit() {
    let mut world = room(false);
    let mut creeper = sample(MobKind::Creeper, 22);
    creeper.forced = true;
    let far = Vec3::new(12.5, 63.0, 0.5);
    let first = tick_events(&mut creeper, &mut world, far);
    assert_eq!(hisses_in(&first), 1);
    assert_eq!(hisses_in(&tick_events(&mut creeper, &mut world, far)), 0);
  }

  #[test]
  fn r530_the_swell_factor_runs_from_0_to_1_with_the_fuse() {
    let content = Content::get();
    let mut creeper = sample(MobKind::Creeper, 1);
    assert_eq!(creeper.swell_factor(content), 0.0);
    creeper.swell = 15;
    assert_eq!(creeper.swell_factor(content), 0.5);
    creeper.swell = 30;
    assert_eq!(creeper.swell_factor(content), 1.0);
    creeper.swell = 400;
    assert_eq!(creeper.swell_factor(content), 1.0, "held at 1");
    let mut zombie = sample(MobKind::Zombie, 1);
    zombie.swell = 15;
    assert_eq!(zombie.swell_factor(content), 0.0, "no fuse, no swell");
  }

  /// The x a `kind` mob at x 8.5 has after `ticks` ticks on the floor of
  /// `room`, a wolf at `wolf` when given, the player far away (spec 6.4).
  fn x_after_wolf(kind: MobKind, wolf: Option<Vec3>, ticks: u32) -> f64 {
    let content = Content::get();
    let mut world = room(false);
    let far = Vec3::new(200.5, 63.0, 200.5);
    let mut player = Player::new(far, GameMode::Survival, content);
    let mut rng = Rng::new(60);
    let mut mob = sample(kind, 60);
    mob.brain = MobBrain::Idle { cooldown: 10_000 };
    let mut body = body_of(kind, Vec3::new(8.5, 63.0, 8.5), content);
    body.on_ground = true;
    for _ in 0..ticks {
      let mut ctx = MobTickContext {
        world: &mut world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      mob.tick(EntityId(1), &mut body, &mut ctx, wolf);
    }
    body.pos.x
  }

  #[test]
  fn r530_a_skeleton_and_a_wither_skeleton_run_from_a_near_wolf() {
    // The wolf stands 3 blocks west, so the flight goes east.
    let wolf = Some(Vec3::new(5.5, 63.0, 8.5));
    for kind in [MobKind::Skeleton, MobKind::WitherSkeleton] {
      let rest = x_after_wolf(kind, None, 10);
      assert!((rest - 8.5).abs() < 1e-9, "{kind:?} idles with no wolf");
      let fled = x_after_wolf(kind, wolf, 10);
      assert!(fled > 8.5 + 0.2, "{kind:?} ran east to {fled}");
    }
  }

  #[test]
  fn r530_a_wolf_at_6_5_blocks_does_not_scare_a_skeleton() {
    let wolf = Some(Vec3::new(2.0, 63.0, 8.5));
    for kind in [MobKind::Skeleton, MobKind::WitherSkeleton] {
      let x = x_after_wolf(kind, wolf, 10);
      assert!((x - 8.5).abs() < 1e-9, "{kind:?} stays, at {x}");
    }
  }

  /// A loaded chunk with a stone floor and, when `wall` is set, a wall of
  /// stone at x 5 from y 63 up to y 120 across the chunk, which a walker
  /// can pass neither over nor round (R540).
  fn vex_room(wall: bool) -> World {
    let mut world = room(false);
    world.difficulty = haiku_world::Difficulty::Normal;
    if wall {
      let stone = Content::get()
        .blocks
        .default_state(BlockKind::Rock(RockKind::Stone));
      for z in 0..CHUNK_WIDTH {
        for y in 63..120 {
          put(&mut world, (5, y, z), stone);
        }
      }
    }
    world
  }

  /// Ticks a vex of `mob` at `feet` against a survival player at
  /// `player_feet` for `ticks` ticks, and returns its body, the player,
  /// and the number of ticks on which it struck (R540).
  fn vex_run(
    world: &mut World,
    mob: &mut Mob,
    feet: Vec3,
    player_feet: Vec3,
    ticks: u32,
  ) -> (Body, Player, u32) {
    let content = Content::get();
    let mut player = Player::new(player_feet, GameMode::Survival, content);
    let mut body = body_of(MobKind::Vex, feet, content);
    let mut rng = Rng::new(40);
    let mut strikes = 0;
    for _ in 0..ticks {
      let mut ctx = MobTickContext {
        world: &mut *world,
        player: &mut player,
        ticking: &[],
        live: &[],
        rng: &mut rng,
      };
      mob.tick(EntityId(1), &mut body, &mut ctx, None);
      if mob.attack_cooldown == MELEE_COOLDOWN {
        strikes += 1;
      }
    }
    (body, player, strikes)
  }

  #[test]
  fn r540_a_vex_has_the_figures_of_the_description() {
    // [L3550] Health 14, flying, attack 4, follow 16.
    let content = Content::get();
    let def = content.mob(MobKind::Vex);
    assert_eq!(def.max_health, 14.0);
    assert_eq!(def.attack, MobAttack::Melee { damage: 4.0 });
    assert_eq!(def.follow_range, 16.0);
    assert!(!def.undead, "the undead list does not name the vex");
    assert!(def.allowed_in_peaceful, "L3317");
    assert_eq!(def.xp, XpReward::Fixed(3), "L3734");
    assert!(def.loot.is_empty(), "L3730");
    assert!(def.fall_immune, "it flies");
    let vex = sample(MobKind::Vex, 1);
    assert_eq!(vex.health, 14.0);
    assert_eq!(vex.max_health(), 14.0);
    let mut rng = Rng::new(3);
    assert_eq!(vex.experience(kill(true, false), content, &mut rng), 3);
  }

  #[test]
  fn r540_a_vex_flies_through_a_wall_and_strikes_for_4() {
    let mut world = vex_room(true);
    let mut vex = sample(MobKind::Vex, 2);
    let feet = Vec3::new(1.5, 64.0, 8.5);
    let player_feet = Vec3::new(10.5, 63.0, 8.5);
    let (body, player, strikes) =
      vex_run(&mut world, &mut vex, feet, player_feet, 100);
    assert!(body.pos.x > 5.5, "it passed the wall, at {:?}", body.pos);
    // 9 blocks at 0.3 a tick is about 30 ticks of flight, then one
    // strike every 20 ticks (MELEE_COOLDOWN): 4 in 100 ticks, 3 to 5
    // allowing for the hover.
    assert!((3..=5).contains(&strikes), "{strikes} strikes in 100 ticks");
    // `vex_run` never ticks the player, so its damage window stays open
    // and the later equal blows are swallowed: the loss is one blow of 4
    // on Normal whatever the number of strikes counted above.
    let lost = player.max_health() - player.health;
    assert_eq!(lost, 4.0, "one blow of 4 on Normal");
  }

  #[test]
  fn r540_a_vex_hunts_and_does_not_pass_the_range_of_16() {
    // Out of its follow range it only drifts, and never reaches him.
    let mut world = vex_room(false);
    let mut vex = sample(MobKind::Vex, 3);
    let feet = Vec3::new(1.5, 64.0, 1.5);
    // 16.5 blocks on x, and a little more in 3D.
    let player_feet = Vec3::new(1.5 + 16.5, 64.0, 1.5);
    let (_, player, strikes) =
      vex_run(&mut world, &mut vex, feet, player_feet, 1);
    assert_eq!(strikes, 0);
    assert_eq!(player.health, player.max_health());
    assert!(
      !matches!(vex.brain, MobBrain::Hunt { .. }),
      "it does not hunt past 16 blocks"
    );
    let (_, _, near) = vex_run(
      &mut world,
      &mut vex,
      feet,
      Vec3::new(1.5 + 15.5, 64.0, 1.5),
      1,
    );
    assert_eq!(near, 0, "15.5 blocks off is too far to strike");
    assert!(matches!(vex.brain, MobBrain::Hunt { .. }), "but it hunts");
  }

  #[test]
  fn r540_a_vex_strikes_once_every_twenty_ticks() {
    let mut world = vex_room(false);
    let mut vex = sample(MobKind::Vex, 4);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let (_, _, strikes) = vex_run(
      &mut world,
      &mut vex,
      feet,
      Vec3::new(8.5, 64.0, 9.5),
      100,
    );
    assert_eq!(strikes, 5, "ticks 1, 21, 41, 61 and 81");
  }

  #[test]
  fn r540_a_vex_stays_inside_the_height_of_the_world() {
    // The player stands 12 blocks above the top of the Overworld, and
    // 12 below its bottom, which only a test can arrange. The vex rises
    // as far as its box fits and sinks no deeper than the lowest layer.
    let mut world = vex_room(false);
    let height = Content::get().mob(MobKind::Vex).height;
    let mut vex = sample(MobKind::Vex, 5);
    let (top, _, _) = vex_run(
      &mut world,
      &mut vex,
      Vec3::new(8.5, 318.0, 8.5),
      Vec3::new(8.5, 330.0, 8.5),
      80,
    );
    assert!(top.pos.y > 318.0, "it flew up, at {}", top.pos.y);
    assert!(top.pos.y + height <= 320.0 + 1e-9, "{}", top.pos.y);
    let mut vex = sample(MobKind::Vex, 6);
    let (bottom, _, _) = vex_run(
      &mut world,
      &mut vex,
      Vec3::new(8.5, -63.0, 8.5),
      Vec3::new(8.5, -75.0, 8.5),
      80,
    );
    assert!(bottom.pos.y < -63.0, "it flew down, at {}", bottom.pos.y);
    assert!(bottom.pos.y >= -64.0, "{}", bottom.pos.y);
  }

  #[test]
  fn r540_a_vex_does_not_enter_a_chunk_that_is_not_loaded() {
    // Only chunk (0, 0) is loaded. The player stands in the next one.
    let mut world = vex_room(false);
    let mut vex = sample(MobKind::Vex, 7);
    let (body, _, _) = vex_run(
      &mut world,
      &mut vex,
      Vec3::new(10.5, 64.0, 8.5),
      Vec3::new(20.5, 64.0, 8.5),
      80,
    );
    assert!(body.pos.x < 16.0, "it stayed in the loaded chunk");
    assert!(body.pos.x > 12.0, "and went as far as it could");
  }

  #[test]
  fn r540_a_vex_does_not_hunt_on_peaceful() {
    let mut world = vex_room(false);
    world.difficulty = haiku_world::Difficulty::Peaceful;
    let mut vex = sample(MobKind::Vex, 8);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    let (_, player, strikes) = vex_run(
      &mut world,
      &mut vex,
      feet,
      Vec3::new(8.5, 64.0, 9.5),
      30,
    );
    assert_eq!(strikes, 0);
    assert_eq!(player.health, player.max_health());
  }

  #[test]
  fn r540_a_vex_without_a_target_drifts_level_and_slowly() {
    let mut world = vex_room(false);
    let mut vex = sample(MobKind::Vex, 9);
    let feet = Vec3::new(8.5, 64.0, 8.5);
    // Far from the player, out of range.
    let (body, _, _) = vex_run(
      &mut world,
      &mut vex,
      feet,
      Vec3::new(8.5 + 100.0, 64.0, 8.5),
      400,
    );
    assert_eq!(body.pos.y, 64.0, "a drift stays on its level");
    let drift = Content::get().mob(MobKind::Vex).movement_speed
      * VEX_DRIFT_SHARE;
    assert!(
      (body.pos - feet).length() <= 400.0 * drift + 1e-9,
      "no faster than its drift"
    );
  }

  #[test]
  fn r540_a_vex_is_saved_in_slot_eighteen_and_loads_as_a_vex() {
    let mut vex = sample(MobKind::Vex, 10);
    vex.health = 9.0;
    let mut w = BinWriter::new();
    vex.encode(&mut w);
    let bytes = w.into_bytes();
    assert_eq!(bytes[0], 18, "the last slot");
    let mut r = BinReader::new(&bytes);
    let loaded = Mob::decode(&mut r).expect("decodes").expect("a live kind");
    r.finish().expect("read whole");
    assert_eq!(loaded.kind, MobKind::Vex);
    assert_eq!(loaded.health, 9.0);
  }

  #[test]
  fn r540_a_vex_in_lava_or_fire_is_not_made_fire_immune() {
    // Only the wither skeleton is fire immune (four-creatures spec 8.4).
    assert!(!is_fire_immune(MobKind::Vex));
  }

  // ------------------------------------------------------------------
  // R572: retaliation against the player.
  // ------------------------------------------------------------------

  /// The brain of a skeleton at x 1.5 in `world` after one tick, with a
  /// sneaking player `dist` blocks east of it who has just hit it when
  /// `struck` is set (four-creatures spec 3.2).
  fn brain_against_a_sneaker(
    world: &mut World,
    dist: f64,
    struck: bool,
  ) -> MobBrain {
    let content = Content::get();
    let feet = Vec3::new(1.5, 63.0, 8.5);
    let at = feet + Vec3::new(dist, 0.0, 0.0);
    let mut player = Player::new(at, GameMode::Survival, content);
    player.sneaking = true;
    let mut rng = Rng::new(572);
    let mut body = body_of(MobKind::Skeleton, feet, content);
    let mut skeleton = sample(MobKind::Skeleton, 572);
    if struck {
      let src = DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true);
      skeleton.hurt(&src, 1.0, content).expect("the hit lands");
    }
    let mut ctx = MobTickContext {
      world,
      player: &mut player,
      ticking: &[],
      live: &[],
      rng: &mut rng,
    };
    skeleton.tick(EntityId(1), &mut body, &mut ctx, None);
    skeleton.brain
  }

  #[test]
  fn r572_a_creature_keeps_hunting_the_sneaking_player_who_hit_it() {
    let hunt = MobBrain::Hunt {
      target: EntityId::PLAYER,
    };
    // Sneaking cuts the notice range from 16 to 14 (Spec 3.2).
    let mut open = room(false);
    assert_eq!(brain_against_a_sneaker(&mut open, 14.25, true), hunt);
    let calm = brain_against_a_sneaker(&mut open, 14.25, false);
    assert!(!matches!(calm, MobBrain::Hunt { .. }), "{calm:?}");
    // The detection range and the line of sight still bind (Spec 2).
    let far = brain_against_a_sneaker(&mut open, 16.5, true);
    assert!(!matches!(far, MobBrain::Hunt { .. }), "{far:?}");
    let mut walled = room(true);
    let hidden = brain_against_a_sneaker(&mut walled, 14.25, true);
    assert!(!matches!(hidden, MobBrain::Hunt { .. }), "{hidden:?}");
  }

  // ------------------------------------------------------------------
  // R618: one who is on his way home from a dream, or still waking there.
  // ------------------------------------------------------------------

  #[test]
  fn r618_no_creature_notices_one_who_is_sheltered() {
    let content = Content::get();
    let mut world = room(false);
    let feet = Vec3::new(8.5, 63.0, 8.5);
    let near = feet + Vec3::new(2.0, 0.0, 0.0);
    let mut player = Player::new(near, GameMode::Survival, content);
    let mut rng = Rng::new(618);
    for kind in [
      MobKind::Zombie,
      MobKind::Skeleton,
      MobKind::WitherSkeleton,
      MobKind::Creeper,
      MobKind::Vex,
      MobKind::IronGolem,
    ] {
      let body = body_of(kind, feet, content);
      let mut mob = sample(kind, 618);
      // Not even one that he has just hit.
      mob.last_player_hit = PLAYER_CREDIT_TICKS;
      for sheltered in [true, false] {
        player.sheltered = sheltered;
        let ctx = MobTickContext {
          world: &mut world,
          player: &mut player,
          ticking: &[],
          live: &[],
          rng: &mut rng,
        };
        let noticed = mob.notices_player(&body, &ctx);
        assert_eq!(noticed, !sheltered, "{kind:?}");
      }
    }
  }

  #[test]
  fn r618_a_creeper_spares_the_bed_of_one_who_is_still_waking() {
    // It stands 2 blocks from him, and its fuse runs already.
    let content = Content::get();
    let mut world = room(false);
    let feet = Vec3::new(8.5, 63.0, 8.5);
    let near = feet + Vec3::new(2.0, 0.0, 0.0);
    let mut player = Player::new(near, GameMode::Survival, content);
    let mut rng = Rng::new(618);
    let mut creeper = sample(MobKind::Creeper, 618);
    creeper.swell = 20;
    creeper.lit = true;
    let mut blasts_over = |sheltered: bool, ticks: u32| {
      player.sheltered = sheltered;
      let mut blasts = 0;
      for _ in 0..ticks {
        let mut body = body_of(MobKind::Creeper, feet, content);
        let mut ctx = MobTickContext {
          world: &mut world,
          player: &mut player,
          ticking: &[],
          live: &[],
          rng: &mut rng,
        };
        let events = creeper.tick(EntityId(1), &mut body, &mut ctx, None);
        blasts += blasts_in(&events);
      }
      blasts
    };
    assert_eq!(blasts_over(true, 100), 0, "his eyes are not open yet");
    assert_eq!(blasts_over(false, 29), 0, "a whole fuse from then on");
    assert_eq!(blasts_over(false, 1), 1, "he sees, and it is a creeper");
  }

  #[test]
  fn r548_slowness_slows_the_flight_of_a_vex() {
    // The player stands 12 blocks away, inside the notice range of 16, so
    // the vex flies at him in a straight line for all 10 ticks.
    let flown = |slow: bool| {
      let mut world = vex_room(false);
      let mut vex = sample(MobKind::Vex, 11);
      if slow {
        vex.effects.add(EffectInstance::timed(Effect::Slowness, 3, 400));
      }
      let feet = Vec3::new(2.5, 64.0, 8.5);
      let there = Vec3::new(14.5, 64.0, 8.5);
      let (body, _, _) = vex_run(&mut world, &mut vex, feet, there, 10);
      (body.pos - feet).length()
    };
    let free = flown(false);
    let speed = Content::get().mob(MobKind::Vex).movement_speed;
    assert!((free - 10.0 * speed).abs() < 1e-9, "{free} blocks");
    // Slowness IV takes 60 percent.
    let slowed = flown(true);
    assert!((slowed - 0.4 * free).abs() < 1e-9, "{slowed} blocks");
  }

  #[test]
  fn r576_no_blow_moves_or_stops_an_iron_golem() {
    // L3509: "knockback immune".
    let content = Content::get();
    let mut golem = sample(MobKind::IronGolem, 3);
    assert_eq!(golem.knockback_resistance(content), 1.0);
    golem.reel();
    assert_eq!(golem.reeling, 0);
    let mut zombie = adult_zombie(3);
    assert_eq!(zombie.knockback_resistance(content), 0.0);
    zombie.reel();
    assert_eq!(zombie.reeling, REEL_TICKS);
  }

  #[test]
  fn r576_an_iron_golem_that_is_hit_goes_on_as_before() {
    let mut golem = sample(MobKind::IronGolem, 3);
    let brain = golem.brain;
    let hit =
      DamageSource::new(DamageType::PlayerAttack).by(EntityId::PLAYER, true);
    let outcome = golem.hurt(&hit, 6.0, Content::get());
    assert_eq!(outcome.map(|o| o.dealt), Some(6.0));
    assert_eq!(golem.brain, brain, "it neither runs nor hunts him");
  }

  #[test]
  fn r576_a_villager_is_frightened_by_every_harm() {
    // Villager document 13.1: "when it is hurt". An animal does not run
    // from a fall (L4643).
    let harms = [DamageType::MobAttack, DamageType::Fall, DamageType::Magic];
    let frightened =
      |mob: &Mob| mob.villager().expect("a villager").is_panicking();
    for kind in harms {
      let mut villager = sample(MobKind::Villager, 3);
      assert!(!frightened(&villager));
      let harm = DamageSource::new(kind);
      let outcome = villager.hurt(&harm, 1.0, Content::get());
      assert!(outcome.is_some() && frightened(&villager), "{kind:?}");
      assert!(matches!(villager.brain, MobBrain::Idle { .. }));
    }
  }

  #[test]
  fn r576_the_child_of_a_zombie_villager_is_small_and_stays_a_child() {
    // Villager document 13.4 and 4.2.
    let def = Content::get().mob(MobKind::ZombieVillager);
    let params = Mob::body_params(def, true);
    assert_eq!((params.width, params.height), (0.49, 0.98));
    let mut child = sample(MobKind::ZombieVillager, 3);
    child.growth = -5;
    for _ in 0..10 {
      child.tick_breeding();
    }
    assert_eq!(child.growth, -5, "it grows on after its cure");
    assert!(child.villager().is_some(), "it keeps what a villager has");
  }
}
