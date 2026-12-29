//! Player: all state of the single player (Spec 9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  ArmorPiece, BlockKind, Content, DamageSource, DamageType, Dose,
  Enchantment, ItemKind, ItemUse, PotionEffect, PropertyKey, StatusEffect,
  ThrownKind, ToolDef, ToolKind,
};
use haiku_core::{
  Aabb, BlockPos, DimensionId, DimensionType, Direction, EntityId, Rng,
  Vec3, TICKS_PER_SECOND,
};
use haiku_items::{
  drops_with_contents, ArmorStats, BlockEntities, BlockEntity, BookId,
  EquipmentSlot, Hand, ItemStack, Menu, PlayerInventory, RecipeBookState,
  SignSide,
};
use haiku_world::{
  BlockHit, BreakContext, Difficulty, FluidMode, HeightmapKind,
  SetBlockFlags, World,
};

use crate::abilities::Abilities;
use crate::active_effects::{ActiveEffects, ABSORPTION_PER_LEVEL};
use crate::bed_view::BedView;
use crate::bedside::Bedside;
use crate::body::{Body, LAVA_FIRE_TICKS};
use crate::body_params::BodyParams;
use crate::bow_shot::BowShot;
use crate::damage_window::DamageWindow;
use crate::effect_instance::EffectInstance;
use crate::entity_target::EntityTarget;
use crate::experience::Experience;
use crate::food_data::FoodData;
use crate::game_mode::GameMode;
use crate::guard::{Guard, SHIELD_COOLDOWN_TICKS};
use crate::home::Home;
use crate::homes::Homes;
use crate::hurt_outcome::HurtOutcome;
use crate::interaction::{consume_held, place_on_block, use_on_block};
use crate::item_use_state::ItemUseState;
use crate::melee_hit::MeleeHit;
use crate::mining_state::MiningState;
use crate::mining_tool::MiningTool;
use crate::perspective::Perspective;
use crate::player_event::PlayerEvent;
use crate::player_input::PlayerInput;
use crate::player_tick_context::PlayerTickContext;
use crate::pose::Pose;
use crate::respawn_anchor::{anchor_feet, spend_charge};
use crate::respawn_kind::RespawnKind;
use crate::respawn_outcome::RespawnOutcome;
use crate::respawn_point::RespawnPoint;
use crate::riding::{BOAT_HEIGHT, BOAT_WIDTH};
use crate::sleep_refusal::SleepRefusal;
use crate::sleep_state::SleepState;
use crate::sweep_arc::SweepArc;
use crate::travel_outcome::TravelOutcome;
use crate::view_ease::ViewEase;
use crate::withering::wither_blow;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The launch speed of a thrown ender pearl in blocks per tick (APPROX,
/// own: the spec gives no launch speed).
pub const PEARL_LAUNCH_SPEED: f64 = 1.5;

/// How much the box of a boat is shrunk when its room is tested, so that
/// the face it is set on does not count (R554).
const BOAT_INSET: f64 = 1e-4;

/// The ticks between two thrown ender pearls (L2386).
const PEARL_COOLDOWN_TICKS: u32 = 20;

/// Ticks a Wind Charge waits after a throw before the next: 10 ticks, 0.5 s
/// (L2386; R367). The cooldown is on the item kind, as the spec says.
const WIND_CHARGE_COOLDOWN_TICKS: u32 = 10;

/// Maximum health in points, 10 hearts (L3911).
const PLAYER_MAX_HEALTH: f32 = 20.0;

/// Block reach in blocks, the same in every mode (L4535).
const BLOCK_REACH: f64 = 4.5;

/// Entity reach in blocks (L4535).
const ENTITY_REACH: f64 = 3.0;

/// Extra entity reach in creative mode (L4175).
const CREATIVE_REACH_BONUS: f64 = 2.0;

/// Walking speed attribute, blocks per tick (L3912, L4048).
const WALK_SPEED: f64 = 0.1;

/// Speed factor while sprinting, +30 percent (L4049).
const SPRINT_FACTOR: f64 = 1.3;

/// Speed factor while sneaking (L3913, L4050).
const SNEAK_FACTOR: f64 = 0.3;

/// Factor on the forward and strafe input while an item is held in use:
/// a meal, a drink, a drawn bow or a raised shield. APPROX (R563): the
/// spec names the slow-down of an item in use (L4049, L2506) and gives
/// no size. The owner asked for a walk "significantly slowed"; 0.2 is
/// below the sneak factor of 0.3 (L4050), the slowest gait of the spec.
const USE_SLOW_FACTOR: f64 = 0.2;

/// Flying speed, blocks per tick (L4056).
const FLY_SPEED: f64 = 0.05;

/// Flying speed factor while sprinting, doubled (L4056).
const FLY_SPRINT_FACTOR: f64 = 2.0;

/// Air supply in ticks, drowning starts when it runs out (L1965).
const AIR_MAX: i32 = 300;

/// Lava damage per hit, in points (L1909; clean-room spec section 4).
const LAVA_DAMAGE: f32 = 4.0;

/// Fire damage per hit of contact, in points (clean-room spec section 4).
/// Soul fire is not built (R81), so only this size is used.
const FIRE_CONTACT_DAMAGE: f32 = 1.0;

/// Ticks of unbroken fire contact before the fire lights the body
/// (clean-room spec section 4, (V)).
const FIRE_CONTACT_TICKS: i32 = 20;

/// The burn timer that fire sets, in ticks: 8 seconds (clean-room spec
/// section 4, (V)).
const FIRE_BURN_TICKS: i32 = 160;

/// Ticks between burn hits: a burning body loses a point each time its
/// counter, after falling by one, is a positive multiple of this (L2057;
/// clean-room spec section 5).
const BURN_PERIOD: i32 = 20;

/// Points of each burn hit (L2057; clean-room spec section 5).
const BURN_DAMAGE: f32 = 1.0;

/// Percent cut from the burn timer per level of the best Fire Protection
/// piece worn (clean-room spec section 6, (V)).
const FIRE_PROTECTION_BURN_CUT: i32 = 15;

/// Points of each hit on a head inside of a solid block: half a heart (the
/// playtest of 28 December 2026, 8; L4024; R661).
const WALL_DAMAGE: f32 = 1.0;

/// Points of each hit of the void (L4581).
const VOID_DAMAGE: f32 = 4.0;

/// Ticks between two hits of the void. APPROX (R602): the spec gives the
/// points of a hit and no pace, and says that the void does not wait for
/// the invulnerability window (L4641).
const VOID_PERIOD: u32 = 10;

/// Radius around the world spawn searched for a safe spot (L4155).
const RESPAWN_RADIUS: i32 = 10;

/// Base attack speed in swings per second (L3915).
const ATTACK_BASE_SPEED: f32 = 4.0;

/// The ticks of one arm swing while the button is held to mine. The
/// renderer draws a swing over 6 ticks (HAND_SWING_TICKS); holding the
/// button loops it. Own value, R140.
const MINING_SWING_TICKS: u32 = 6;

/// Bare-hand attack damage (L3914).
const BARE_HAND_DAMAGE: f32 = 1.0;

/// The attack strength from which on a sword sweeps (the playtest of 28
/// December 2026, 19: "at least about 85%"; R671).
const SWEEP_STRENGTH: f32 = 0.85;

/// The points that a sweep does without an enchantment (the same).
const SWEEP_DAMAGE: f32 = 1.0;

/// Hunger spent by one landed swing (L4708).
const ATTACK_EXHAUSTION: f32 = 0.1;

/// Hunger per metre walked on the ground, not sneaking or sprinting
/// (APPROX, user ruling R360 item 4). The spec gives walking 0 [L3990],
/// but the user ruled that walking accrues slowly. The spec gives no
/// rate for it, so this is a tenth of the sprint rate [L3992].
const WALK_EXHAUSTION_PER_METRE: f32 = 0.01;

/// Hunger per metre sprinted on the ground [L3992, L2637].
const SPRINT_EXHAUSTION_PER_METRE: f32 = 0.1;

/// Hunger per jump [L3996, L2637].
const JUMP_EXHAUSTION: f32 = 0.05;

/// Hunger per jump made while sprinting [L3997, L2637].
const SPRINT_JUMP_EXHAUSTION: f32 = 0.2;

/// Hunger per block broken [L3998, L2637].
const BLOCK_BREAK_EXHAUSTION: f32 = 0.005;

/// Durability shears lose per block broken (L2446).
const SHEARS_WEAR_PER_BLOCK: u16 = 1;

/// Ticks after a break that took time during which no new break may
/// start (the block breaking spec, section 7 rule 4). A break that needs
/// `n` ticks is followed by the next one `n + 6` ticks later (its test
/// T3). Creative breaks arm the same delay (section 8.9).
pub const BREAK_DELAY_TICKS: u8 = 6;

/// Strength scale above which a swing may be a critical hit (L4706).
const CRIT_STRENGTH: f32 = 0.9;

/// Critical hit multiplier on the damage so far (L4706).
const CRIT_MULTIPLIER: f32 = 1.5;

/// Knockback bonus of a sprinting full-strength hit (L4741).
const SPRINT_KNOCKBACK: f32 = 0.5;

/// Horizontal speed kept by the attacker after a sprint hit (L4741).
const SPRINT_SLOW: f64 = 0.6;

/// Default knockback strength of a hurt (L4740).
const HURT_KNOCKBACK: f64 = 0.4;

/// Ceiling of the vertical push on the ground (L4736).
const KNOCKBACK_LIFT_CAP: f64 = 0.4;

/// Ticks a shield must be raised before it blocks (L4747).
const SHIELD_RAISE_TICKS: u32 = 5;

/// Smallest blocked hit that wears the shield, in points (L4747).
const SHIELD_WEAR_MIN: f32 = 3.0;

/// Damage factor on Hard difficulty (L4656).
const HARD_DAMAGE_FACTOR: f32 = 1.5;

/// Damage factor for helmet-striking damage with a helmet (L4659).
const HELMET_FACTOR: f32 = 0.75;

/// Health left after a Totem of Undying is used (L4692).
const TOTEM_HEALTH: f32 = 1.0;

/// Regeneration from a totem, 900 ticks (L4692).
const TOTEM_REGEN_TICKS: u32 = 900;

/// Absorption from a totem, 100 ticks (L4692).
const TOTEM_ABSORB_TICKS: u32 = 100;

/// Fire Resistance from a totem, 800 ticks (L4692).
const TOTEM_FIRE_TICKS: u32 = 800;

/// Regeneration II from a totem: amplifier 1 (L4692).
const TOTEM_REGEN_AMPLIFIER: u8 = 1;

/// Absorption II from a totem: amplifier 1 (L4692).
const TOTEM_ABSORB_AMPLIFIER: u8 = 1;

/// Speed of a dropped stack, blocks per tick. APPROX: the spec gives
/// no throw speed. Our own tunable, R91.
const THROW_SPEED: f64 = 0.3;

/// Sky darkening from which a bed may be slept in (Spec 1.6.4, L284).
const SLEEP_DARKENING: u8 = 4;

/// Ticks asleep before the sleeper counts as deeply asleep (L4121).
const DEEP_SLEEP_TICKS: u32 = 100;

/// Ticks a sleeper takes to rise after waking (L4122).
const WAKE_UP_TICKS: u32 = 10;

/// The top of a bed over the floor of its cell, in blocks (L1564).
const BED_TOP: f64 = 9.0 / 16.0;

/// How far from a bed or an anchor without a spot beside it one who wakes
/// from a dream may stand: in blocks to every side, and in layers up and
/// down (APPROX, R618).
const WAKING_REACH: (i32, i32) = (3, 2);

/// The highest hunger, which a non-edible food may not be eaten above
/// (Spec 9.3.1, L3978).
const MAX_FOOD_LEVEL: i32 = 20;

/// Fall distance, in blocks, that costs no damage (Spec 9.5, L4039).
const SAFE_FALL_DISTANCE: f64 = 3.0;

/// The player's fall damage multiplier (Spec 9.5, L4039). The spec
/// gives no other value for the player, so the default of 1 applies.
const PLAYER_FALL_MULTIPLIER: f64 = 1.0;

/// Slack added before fall points round down. The per-tick falls are
/// summed in f64, so a total that is a whole number of points can land
/// a hair under it (Spec 9.5). Our own tunable, R91.
const FALL_POINT_SLACK: f64 = 1e-9;

/// Health that Poison never takes the player below (Spec 10.9.2,
/// L4931).
const POISON_FLOOR: f32 = 1.0;

/// Ticks a potion takes to drink: 1.6 s, 32 ticks (Spec 6.8.2, L2640). Milk
/// takes as long (L2692).
const DRINK_TICKS: u32 = 32;

/// Health that Instant Health heals at amplifier 0 (Spec 10.9.2,
/// L4919).
const INSTANT_HEALTH_BASE: f32 = 4.0;

/// Magic damage that Instant Damage deals at amplifier 0 (Spec 10.9.2,
/// L4920).
const INSTANT_DAMAGE_BASE: f32 = 6.0;

/// The name put into death messages. APPROX: the single player has no
/// name in v1, so the death text uses this placeholder. Our own
/// value, R91.
const VICTIM_NAME: &str = "Player";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The single player: body, inventory, stats, and every per-player
/// rule (Spec 9, architecture 3.6).
///
/// The fields that are not listed in architecture 3.6 hold the catalog
/// and the bookkeeping of this module.
#[derive(Debug)]
pub struct Player {
  /// Position, motion, and body flags, shared with mobs.
  pub body: Body,
  /// The inventory, with the hotbar selection.
  pub inventory: PlayerInventory,
  /// The recipes unlocked so far, and the recipe book listing (R404).
  pub recipes: RecipeBookState,
  /// The open menu, if any.
  pub menu: Option<Menu>,
  /// The sign whose edit screen is open, and the side being edited
  /// (R424). Set by a use on a sign, cleared when the screen closes.
  pub sign_edit: Option<(BlockPos, SignSide)>,
  /// The current game mode.
  pub game_mode: GameMode,
  /// The mode before the current one, used by a toggle (L4164).
  pub previous_game_mode: Option<GameMode>,
  /// The permissions of the current mode (L4166).
  pub abilities: Abilities,
  /// Ticks until the next ender pearl may be thrown (L2386), a super one
  /// included (R694).
  pearl_cooldown: u32,
  /// Ticks until a Wind Charge may be thrown again (L2386; R367).
  wind_cooldown: u32,
  /// Health in points, 0 to the maximum.
  pub health: f32,
  /// Absorption points, taken before health.
  pub absorption: f32,
  /// Hunger, saturation, and exhaustion.
  pub food: FoodData,
  /// Experience points and level.
  pub experience: Experience,
  /// Status effects currently on the player.
  pub effects: ActiveEffects,
  /// The invulnerability window after a hit (Spec 10.2.2, L4666).
  pub damage_window: DamageWindow,
  /// Ticks of unbroken fire contact, zero on any tick out of fire
  /// (clean-room spec section 4).
  fire_contact: i32,
  /// Ticks of unbroken fall through the void, zero on any tick over it
  /// (R602). It is not saved.
  void_ticks: u32,
  /// The sleep state (Spec 9.8).
  pub sleep: SleepState,
  /// The bed spawn, if one was set (L4116).
  pub respawn: Option<RespawnPoint>,
  /// The beds and anchors to which a dream can lead him back (R618). A
  /// death does not ask for them.
  pub homes: Homes,
  /// Whether his place is one of the dream of the Aether (R618). It is
  /// saved with him, since the level and he are two files and a crash can
  /// leave them apart.
  pub dreaming: bool,
  /// Whether nothing hurts him because he is on his way home from a dream,
  /// or is there and his eyes are not open yet (R618). He picks up nothing
  /// either, and no creature notices him. It is not saved.
  pub sheltered: bool,
  /// Whether nothing hurts him but the kill command, and no boat takes him
  /// aboard: from the hit that ends the dragon to his landing at the harbour
  /// (docs/dragon_design.md, 8; R640). The void does not hurt him either,
  /// and a blow of his own does not end it, as it ends `sheltered`. The
  /// session sets and clears it. It is not saved.
  pub spared: bool,
  /// The body pose, which sets the body size.
  pub pose: Pose,
  /// Whether the player is sprinting this tick.
  pub sprinting: bool,
  /// Horizontal distance walked on the ground, in blocks, since the start
  /// of the world. The view bob follows it (R153).
  pub walked: f64,
  /// `walked` at the start of this tick, for drawing between ticks (R153).
  pub walked_prev: f64,
  /// Whether the player is sneaking this tick.
  pub sneaking: bool,
  /// The camera perspective.
  pub perspective: Perspective,
  /// Ticks since the last swing or item change (L4698).
  pub ticks_since_swing: u32,
  /// The hand of the last swing drawn in first person (R216).
  pub swing_hand: Hand,
  /// Ticks since the last swing drawn in first person: an attack, a
  /// mining stroke, or a use that took effect, such as placing a block,
  /// tilling, or making a path (R216). The attack cooldown keeps its own
  /// count in `ticks_since_swing`, so a use does not restart it, and an
  /// item change restarts it without swinging the hand.
  pub ticks_since_hand_swing: u32,
  /// The block being mined, if any.
  pub mining: Option<MiningState>,
  /// Ticks left of the break delay: while it is above 0 no break may
  /// start (the block breaking spec, section 7 rule 4). It is not saved.
  pub break_delay: u8,
  /// The held item the break in `mining` began with. A break loses its
  /// progress when the held item changes (the block breaking spec,
  /// section 7 rule 3). It has a meaning only while `mining` is set.
  mining_tool: MiningTool,
  /// The item being used with a hand, if any.
  pub using: Option<ItemUseState>,
  /// Whether the press that began the current hold of the use button
  /// took effect at once (a block used or placed, an item thrown), so
  /// that no meal, drink or shield use begins until the button is
  /// released (R503). It is not saved.
  pub use_spent: bool,
  /// The ticks since the press of the current hold of the use button,
  /// or since the hold last tried to place a block (R562). `None` when
  /// the hold places no more blocks: between holds, in a hold whose
  /// press never reached the player, after a press that did anything
  /// other than place a block, and once a meal, drink, shield use or
  /// draw began in the hold. It is not saved.
  use_placing: Option<u32>,
  /// The boat the player sits in, if any (R554). It is not saved, since
  /// ids are not: a loaded player stands where the boat was.
  pub vehicle: Option<EntityId>,
  /// The forward and left input for the boat, each from -1 to 1 (R554).
  pub steer: (f32, f32),
  /// The degrees the boat turned the player since `take_turned` (R554).
  pub(crate) turned: f32,
  /// The yaw of the bow and the degrees that the last tick turned the
  /// rider's look, for the frames after it (R586). None before the first
  /// tick in a boat.
  pub(crate) carried: Option<(f32, f32)>,
  /// Whether the player glides on wings (R558). The pose saves it.
  pub(crate) gliding: bool,
  /// The ticks of the glide so far, which wear the wings (R558).
  pub(crate) glide_ticks: u32,
  /// The ticks that each attached rocket still burns (R558). They are not
  /// saved.
  pub(crate) rockets: Vec<u32>,
  /// The horizontal speed of a glider before the move of this tick, in
  /// blocks per tick, which a crash is measured by (R558).
  pub(crate) flown: Option<f64>,
  /// Whether jump was held in the last tick, so that a glide starts on a
  /// new press only (R558).
  pub(crate) jump_held: bool,
  /// How far the wings were open in the last tick and are now, 0 to 1
  /// (R558).
  pub(crate) spread: (f32, f32),
  /// The bank of a glider in the last tick and now, in degrees (R559).
  pub(crate) bank: (f32, f32),
  /// What the view takes on step by step (R586). It is not saved.
  pub(crate) view: ViewEase,
  /// How he looked at his bed when he lay down, for the way of the view to
  /// his pillow (R685). It is not saved.
  pub(crate) bedside: Option<Bedside>,
  /// How far his eyes were shut when he last began to get up, from 0 to 1
  /// (R685). It is not saved.
  pub(crate) shut_at_rise: f32,
  /// The arc of the last sweep of his sword, while it is seen (R671). It is
  /// not saved.
  pub sweep_arc: Option<SweepArc>,
  /// How he holds his shield, and for how long he cannot raise one (R650).
  /// It is not saved.
  pub(crate) guard: Guard,
  /// Whether the player is dead and waiting to respawn (L4137).
  pub dead: bool,
  /// Ticks since death.
  pub death_ticks: u32,
  /// The score, which is the total experience points (L5479).
  pub score: u32,
  /// The position of the last death (L4136).
  pub last_death: Option<BlockPos>,
  /// The catalog, kept for item and effect lookups.
  content: &'static Content,
  /// Whether the death event was already emitted.
  death_reported: bool,
  /// The damage type of the last hit, for the death message.
  last_hurt: Option<DamageType>,
  /// The worn armour pieces that broke since `take_broken` (R560). It
  /// is not saved.
  pub(crate) broken: u32,
  /// The hand whose totem was spent since `take_popped`, if any (R580).
  /// It is not saved.
  popped: Option<Hand>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Player {
  /// A new player at `feet` in `mode`, with full health and an empty
  /// inventory.
  pub fn new(
    feet: Vec3,
    mode: GameMode,
    content: &'static Content,
  ) -> Player {
    Player {
      body: Body::new(feet, BodyParams::player()),
      inventory: PlayerInventory::new(),
      recipes: RecipeBookState::new(content),
      menu: None,
      sign_edit: None,
      game_mode: mode,
      previous_game_mode: None,
      abilities: mode.abilities(),
      pearl_cooldown: 0,
      wind_cooldown: 0,
      health: PLAYER_MAX_HEALTH,
      absorption: 0.0,
      food: FoodData::new(),
      experience: Experience {
        level: 0,
        progress: 0.0,
        total: 0,
      },
      effects: ActiveEffects::new(),
      damage_window: DamageWindow {
        invul_ticks: 0,
        last_hurt: 0.0,
        hurt_flash: 0,
      },
      fire_contact: 0,
      void_ticks: 0,
      sleep: SleepState::Awake,
      respawn: None,
      homes: Homes::default(),
      dreaming: false,
      sheltered: false,
      spared: false,
      pose: Pose::Standing,
      sprinting: false,
      walked: 0.0,
      walked_prev: 0.0,
      sneaking: false,
      perspective: Perspective::FirstPerson,
      ticks_since_swing: 0,
      swing_hand: Hand::Main,
      ticks_since_hand_swing: u32::MAX,
      mining: None,
      break_delay: 0,
      mining_tool: MiningTool::default(),
      using: None,
      use_spent: false,
      use_placing: None,
      vehicle: None,
      steer: (0.0, 0.0),
      turned: 0.0,
      carried: None,
      gliding: false,
      glide_ticks: 0,
      rockets: Vec::new(),
      flown: None,
      jump_held: false,
      spread: (0.0, 0.0),
      bank: (0.0, 0.0),
      view: ViewEase::default(),
      bedside: None,
      shut_at_rise: 1.0,
      sweep_arc: None,
      guard: Guard::default(),
      dead: false,
      death_ticks: 0,
      score: 0,
      last_death: None,
      content,
      death_reported: false,
      last_hurt: None,
      broken: 0,
      popped: None,
    }
  }

  /// Runs one player tick (architecture 5, step 9) and returns the
  /// events it produced, in emission order.
  ///
  /// Order: sleep, effects, food, hands, look, stance, movement, fall,
  /// air, and heat, then the swing or mining, then item use. The block use
  /// rules live in the interaction module, which this function calls.
  ///
  /// # Panics
  ///
  /// When `input.hotbar` names a slot above 8, or `input.use_repeat` is
  /// `Some(0)` on a tick that keeps the use button held after its press.
  pub fn tick(
    &mut self,
    input: &PlayerInput,
    ctx: &mut PlayerTickContext<'_>,
  ) -> Vec<PlayerEvent> {
    let eye = self.body.params.eye_height;
    let tired = self.food.exhaustion;
    let events = self.run_tick(input, ctx);
    if ctx.world.dimension.dream {
      // Nobody grows hungry in the dream: what this tick has cost him is
      // given back, and what he brought along is not (APPROX, R616).
      self.food.exhaustion = self.food.exhaustion.min(tired);
    }
    self.ease_guard();
    self.ease_view(eye);
    events
  }

  /// The rules of `tick`, which the view then follows (R586).
  fn run_tick(
    &mut self,
    input: &PlayerInput,
    ctx: &mut PlayerTickContext<'_>,
  ) -> Vec<PlayerEvent> {
    let mut events = Vec::new();
    self.pearl_cooldown = self.pearl_cooldown.saturating_sub(1);
    self.wind_cooldown = self.wind_cooldown.saturating_sub(1);
    self.guard.count_down();
    if self.dead {
      self.death_ticks = self.death_ticks.saturating_add(1);
      self.pose = Pose::Dying;
      // APPROX (R562): a death ends the placing of a held use button, so
      // a button still down at the respawn places nothing.
      self.use_placing = None;
      self.lie_still();
      self.report_death(ctx.world, &mut events);
      return events;
    }
    self.score = self.experience.total;
    // A held ingredient unlocks its recipes (L3096, L4515; R404).
    self.recipes.sync(&self.inventory);
    self.damage_window.tick();
    self.sweep_arc = self.sweep_arc.and_then(SweepArc::older);
    let lay = self.is_sleeping();
    self.advance_sleep();
    if lay && !self.is_sleeping() {
      self.step_down(ctx.world);
    }
    self.ticks_since_swing = self.ticks_since_swing.saturating_add(1);
    self.ticks_since_hand_swing =
      self.ticks_since_hand_swing.saturating_add(1);
    if let Some(using) = self.using.as_mut() {
      using.ticks = using.ticks.saturating_add(1);
    }
    self.apply_effects(ctx.world, ctx.rng);
    if !self.dead && self.game_mode != GameMode::Spectator {
      self.apply_food(ctx.world, ctx.rng);
    }
    if self.dead {
      // An immediate respawn can follow in this same session tick, and
      // then the dead branch above never runs (R562).
      self.use_placing = None;
      self.stand_still();
      self.report_death(ctx.world, &mut events);
      return events;
    }
    // A sleeper, and a player rising from bed, lies still and only looks
    // around (R572): no step, no swing, and no use, of his bed or of
    // anything else. A new press of sneak gets a sleeper up. APPROX: the
    // document's way out of a bed is the Leave Bed button of the chat
    // screen (L5654), which is not built (a gap). Without either, a sleep
    // percentage above 100 (L4123) would hold him until a blow.
    if input.sneak && !self.sneaking {
      self.wake_up(ctx.world);
    }
    let still = PlayerInput {
      yaw: input.yaw,
      pitch: input.pitch,
      sneak: input.sneak,
      ..PlayerInput::default()
    };
    let input = if self.is_sleeping() { &still } else { input };
    if input.attack || input.use_item {
      // R618: the shelter of one who has just woken is no shield in a
      // fight. One who lies in his bed still has the still input above.
      self.sheltered = false;
    }
    self.apply_hands(input, &mut events);
    self.apply_look(input);
    self.update_glide(input, ctx.world);
    self.burn_rockets();
    self.apply_stance(input, ctx.world);
    self.walked_prev = self.walked;
    let start = self.body.pos;
    let travel = self.apply_movement(input, ctx.world);
    if self.body.on_ground {
      self.walked += (self.body.pos - start).horizontal_length();
    }
    self.accrue_travel(start);
    let fell = self.apply_fall(&travel, ctx.world, ctx.rng);
    let crashed = self.finish_glide(ctx.world, ctx.rng);
    for points in fell.into_iter().chain(crashed) {
      events.push(PlayerEvent::Fell { points });
    }
    self.apply_air(ctx.world, ctx.rng);
    self.apply_wall(ctx.world, ctx.rng);
    self.apply_heat(ctx.world, ctx.rng);
    self.apply_void(ctx.world, ctx.rng);
    if self.dead {
      // As at the death by an effect or hunger above (R562).
      self.use_placing = None;
      self.report_death(ctx.world, &mut events);
      return events;
    }
    let hit = self.block_hit(ctx.world);
    self.apply_pick_block(input, hit, ctx.world, ctx.block_entities);
    // The break delay runs out by itself, whatever the buttons do (the
    // block breaking spec, section 7 rule 4).
    self.break_delay = self.break_delay.saturating_sub(1);
    if self.apply_attack(input, ctx.target, ctx.rng, &mut events) {
      self.mining = None;
    } else {
      self.apply_mining(input, hit, ctx, &mut events);
    }
    self.apply_item_use(input, hit, ctx, &mut events);
    events
  }

  /// Takes `amount` damage from `src` through the order of Spec 10.2.1.
  ///
  /// `amount` is the damage before the victim's own rules; the player
  /// applies difficulty, sleep, shield, the invulnerability window,
  /// armor, Resistance, enchantment protection, absorption, the totem,
  /// and knockback. `rng` is the stream a shield's Unbreaking draws on
  /// when the shield wears (R335). A dead player takes nothing. A hit
  /// that a raised shield stops does not move the player, it wears the
  /// shield when it is 3 points or more (L4747), and it jolts it and is
  /// heard (R650). What an axe does to the shield is in `take_blow`.
  /// A hit of a type that armour reduces first wears each worn armour
  /// piece by a quarter of its points, at least 1 (L4672; R560); the
  /// same `rng` serves their Unbreaking. While he is `sheltered` only what
  /// bypasses invulnerability reaches him, as the void and the kill
  /// command do (APPROX, R618). While he is `spared` the kill command alone
  /// does (APPROX, R640).
  ///
  /// APPROX: the knockback direction comes from `src.position`. With no
  /// position the push goes along the facing, since this path carries
  /// no random stream.
  ///
  /// # Panics
  ///
  /// When a raised shield is not in the hand that uses it, which the
  /// use state rules out.
  pub fn hurt(
    &mut self,
    src: &DamageSource,
    amount: f32,
    world: &mut World,
    rng: &mut Rng,
  ) -> HurtOutcome {
    let kind = src.kind;
    let nothing = HurtOutcome {
      dealt: 0.0,
      blocked: false,
      killed: false,
    };
    if self.dead || self.is_immune(src) || ruled_out(kind, world) {
      return nothing;
    }
    if self.sheltered && !kind.bypasses_invulnerability() {
      return nothing;
    }
    if self.spared && kind != DamageType::GenericKill {
      return nothing;
    }
    let mut scaled = difficulty_scaled(src, amount, world.difficulty);
    // APPROX (R560): the spec says the helmet "is damaged" by such a
    // hit (L4659) and gives no amount. It wears with the other pieces
    // in step A, and no more.
    if kind.hurts_helmet()
      && self.inventory.equipment(EquipmentSlot::Head).is_some()
    {
      scaled *= HELMET_FACTOR;
    }
    if scaled <= 0.0 {
      return nothing;
    }
    if self.is_sleeping() {
      self.wake_up(world);
    }
    if let Some(hand) = self.raised_shield(src) {
      self.guard.stop();
      self.wear_shield(hand, scaled, rng);
      return HurtOutcome {
        dealt: 0.0,
        blocked: true,
        killed: false,
      };
    }
    let bypass = kind.bypasses_invulnerability();
    let Some(window) = self.damage_window.admit(scaled, bypass) else {
      return nothing;
    };
    let mut dealt = window.max(0.0);
    if !kind.ignores_armor() {
      // R560 (L4672): each worn piece wears first, then the armour
      // reduces the hit. APPROX: the spec does not say whether a piece
      // that this hit breaks still counts; it has left its slot by
      // then, so it does not, nor do its enchantments in step C.
      self.wear_armor(dealt, rng);
      let armor = ArmorStats::of(&self.inventory, self.content);
      dealt = armor.reduce(dealt);
    }
    if !kind.bypasses_effects() {
      dealt *= self.effects.resistance_factor();
    }
    dealt = dealt.max(0.0);
    if !kind.bypasses_invulnerability() && !src.past_enchantments {
      // Protection is skipped for types that bypass invulnerability
      // (L4682); Sonic Boom, which ignores it, is not in the v1 catalog.
      // The blast of a crystal of the dragon says so itself (R703).
      let points =
        ArmorStats::protection(&self.inventory, kind, self.content);
      dealt = ArmorStats::protect(dealt, points);
    }
    self.last_hurt = Some(kind);
    let absorbed = dealt.min(self.absorption);
    self.absorption -= absorbed;
    self.health -= dealt - absorbed;
    let mut killed = false;
    if self.health <= 0.0 && !self.survive_lethal(kind) {
      self.health = 0.0;
      self.dead = true;
      self.pose = Pose::Dying;
      self.death_ticks = 0;
      killed = true;
    }
    if !kind.no_knockback() {
      let (dx, dz) = match src.position {
        Some(p) => (p.x - self.body.pos.x, p.z - self.body.pos.z),
        None => (0.0, 0.0),
      };
      self.knockback(HURT_KNOCKBACK, dx, dz);
    }
    HurtOutcome {
      dealt,
      blocked: false,
      killed,
    }
  }

  /// Adds `amount` health points, up to the maximum.
  ///
  /// A dead player gains nothing.
  ///
  /// # Panics
  ///
  /// When `amount` is negative or NaN.
  pub fn heal(&mut self, amount: f32) {
    assert!(
      amount >= 0.0,
      "heal takes a non-negative amount, got {amount}"
    );
    if self.dead {
      return;
    }
    self.health = (self.health + amount).min(self.max_health());
  }

  /// The maximum health in points (L3911).
  pub fn max_health(&self) -> f32 {
    PLAYER_MAX_HEALTH
  }

  /// Sets whether the death of a dead player was already reported, for
  /// a player read from a record (see player_codec.rs).
  pub(crate) fn set_death_reported(&mut self, reported: bool) {
    self.death_reported = reported;
  }

  /// The eye position: the feet plus the eye height of the pose.
  pub fn eye_pos(&self) -> Vec3 {
    let pos = self.body.pos;
    Vec3::new(pos.x, pos.y + self.body.params.eye_height, pos.z)
  }

  /// The unit view direction from the yaw and pitch.
  pub fn look(&self) -> Vec3 {
    Vec3::from_angles(self.body.yaw, self.body.pitch)
  }

  /// The block reach in blocks (L4535).
  pub fn block_reach(&self) -> f64 {
    BLOCK_REACH
  }

  /// The entity reach in blocks: 3.0, and 5.0 in creative mode
  /// (L4535, L4175).
  pub fn entity_reach(&self) -> f64 {
    if self.game_mode == GameMode::Creative {
      ENTITY_REACH + CREATIVE_REACH_BONUS
    } else {
      ENTITY_REACH
    }
  }

  /// The attack strength scale from 0 to 1 (Spec 10.3.1).
  ///
  /// It is the ticks since the last swing over the cooldown in ticks
  /// (`attack_delay`). The spec gives a credit of half a tick for the
  /// partial tick; this scales that credit by `partial` in 0 to 1
  /// (APPROX).
  pub fn attack_strength(&self, partial: f32) -> f32 {
    let credit = partial.clamp(0.0, 1.0) * 0.5;
    let rested = self.ticks_since_swing as f32 + credit;
    (rested / self.attack_delay()).clamp(0.0, 1.0)
  }

  /// The ticks that an attack takes to its full strength: 20 divided by
  /// the attack speed, with the weapon in the main hand and with Haste
  /// (L4698). The attack indicator asks for it too (R678).
  pub fn attack_delay(&self) -> f32 {
    (TICKS_PER_SECOND as f32) / self.attack_speed()
  }

  /// Pushes the player with `strength`, in the direction (`dx`, `dz`)
  /// that points from the player toward the source (Spec 10.4.1).
  ///
  /// The push is multiplied by one minus the armor's knockback
  /// resistance. The horizontal velocity is halved and then the push
  /// is subtracted. On the ground the vertical velocity becomes the
  /// smaller of 0.4 and half the vertical velocity plus the strength
  /// (L4736). A zero direction goes along the facing (APPROX: the
  /// spec asks for a random direction, and this path has no stream).
  pub fn knockback(&mut self, strength: f64, dx: f64, dz: f64) {
    let factor = (1.0 - self.knockback_resistance()).max(0.0);
    let push = strength * factor;
    if push <= 0.0 {
      return;
    }
    let len = dx.hypot(dz);
    let (ux, uz) = if len > 0.0 {
      (dx / len, dz / len)
    } else {
      let yaw = f64::from(self.body.yaw).to_radians();
      (-yaw.sin(), yaw.cos())
    };
    let v = &mut self.body.velocity;
    v.x = v.x * 0.5 - ux * push;
    v.z = v.z * 0.5 - uz * push;
    if self.body.on_ground {
      v.y = KNOCKBACK_LIFT_CAP.min(v.y * 0.5 + push);
    }
  }

  /// Pushes the player on by `strength` after a `knockback` in the same
  /// tick, with (`dx`, `dz`) as there: what the Punch of a creature's bow
  /// adds to the push of its arrow (the owner's document on the skeleton's
  /// bow, 9; R691). The velocity is not halved again and he does not rise
  /// any higher, so both together are one push of the two strengths. A zero
  /// direction adds nothing.
  pub fn thrust(&mut self, strength: f64, dx: f64, dz: f64) {
    let factor = (1.0 - self.knockback_resistance()).max(0.0);
    let len = dx.hypot(dz);
    if len > 0.0 {
      let push = strength * factor / len;
      self.body.velocity.x -= dx * push;
      self.body.velocity.z -= dz * push;
    }
  }

  /// Sets the game mode and its permissions (Spec 9.10).
  ///
  /// The old mode becomes `previous_game_mode`. A mode that may fly
  /// keeps the flight it had, and spectators start flying (L4168).
  /// Setting the mode it already has changes nothing.
  pub fn set_game_mode(&mut self, mode: GameMode) {
    if mode == self.game_mode {
      return;
    }
    self.previous_game_mode = Some(self.game_mode);
    self.game_mode = mode;
    let was_flying = self.abilities.flying;
    self.abilities = mode.abilities();
    let spectating = mode == GameMode::Spectator;
    self.abilities.flying =
      self.abilities.may_fly && (spectating || was_flying);
  }

  /// Respawns the player (Spec 9.9.2, 9.9.3) and returns where it
  /// landed.
  ///
  /// The saved bed or respawn anchor is used when it still exists and a
  /// standing spot lies next to it, and an anchor must hold a charge,
  /// of which the respawn spends one (L4152; R539). Otherwise the spawn
  /// is cleared, and the player lands on a safe spot within 10 blocks of
  /// the world spawn.
  ///
  /// # Panics
  ///
  /// When the saved point's chunk, or the spawn area within the respawn
  /// radius, is not loaded. The session loads them before respawning.
  /// Also when no safe spot lies in that radius, and when `w` is not
  /// the dimension of the saved point: the session opens that dimension
  /// first (R539).
  pub fn respawn(&mut self, w: &mut World) -> RespawnOutcome {
    self.revive(w);
    let point = self.respawn;
    if let Some(p) = point {
      assert_eq!(
        dimension_of(&*w),
        Some(p.dimension),
        "a respawn happens in the dimension of the respawn point"
      );
    }
    let spot = point.and_then(|p| point_feet(&*w, p));
    if point.is_some() && spot.is_none() {
      self.respawn = None;
    }
    let (feet, yaw) = match (spot, point) {
      (Some(feet), Some(p)) => (feet, p.angle),
      _ => (world_spawn_feet(&*w), w.spawn_angle),
    };
    let used = |kind: RespawnKind| {
      spot.is_some() && point.is_some_and(|p| p.kind == kind)
    };
    let (used_bed, used_anchor) =
      (used(RespawnKind::Bed), used(RespawnKind::Anchor));
    if let (true, Some(p)) = (used_anchor, point) {
      spend_charge(w, p.pos);
    }
    let body = &mut self.body;
    body.pos = feet;
    body.prev_pos = feet;
    body.yaw = yaw;
    body.prev_yaw = yaw;
    body.pitch = 0.0;
    body.prev_pitch = 0.0;
    RespawnOutcome {
      feet,
      used_bed,
      used_anchor,
      bed_missing: spot.is_none(),
    }
  }

  /// Brings the player back to life where he is, as a respawn does before it
  /// looks for a place: healthy, fed, at rest, awake, and without effects,
  /// and with his experience gone unless `w` keeps the inventory (R640).
  /// Neither his respawn point nor his place is read or changed. Whoever
  /// calls it sets him down.
  pub fn revive(&mut self, w: &World) {
    self.dead = false;
    self.death_ticks = 0;
    self.death_reported = false;
    self.last_hurt = None;
    self.health = PLAYER_MAX_HEALTH;
    self.absorption = 0.0;
    self.food = FoodData::new();
    // New effects, so that no icon of the old ones lingers (SS 9.3; R597).
    self.effects = ActiveEffects::new();
    self.damage_window = DamageWindow {
      invul_ticks: 0,
      last_hurt: 0.0,
      hurt_flash: 0,
    };
    self.fire_contact = 0;
    self.sheltered = false;
    self.spared = false;
    self.sleep = SleepState::Awake;
    self.using = None;
    self.mining = None;
    self.sprinting = false;
    self.sneaking = false;
    self.gliding = false;
    self.glide_ticks = 0;
    self.rockets.clear();
    self.spread = (0.0, 0.0);
    self.bank = (0.0, 0.0);
    self.view = ViewEase::default();
    self.guard = Guard::default();
    self.pose = Pose::Standing;
    self.ticks_since_swing = 0;
    if !w.rules.keep_inventory {
      self.experience.level = 0;
      self.experience.progress = 0.0;
    }
    let body = &mut self.body;
    body.velocity = Vec3::ZERO;
    body.on_ground = false;
    body.fall_distance = 0.0;
    body.air = AIR_MAX;
    body.fire_ticks = 0;
    body.frozen_ticks = 0;
  }

  /// The dimension a respawn happens in: that of the saved respawn
  /// point, and the Overworld, which holds the world spawn, when there
  /// is none (Spec 9.9.3, 1.1.3; R539).
  pub fn respawn_dimension(&self) -> DimensionId {
    self.respawn.map_or(DimensionId::Overworld, |p| p.dimension)
  }

  /// The feet position of a respawn at the saved point, or `None` when
  /// there is none or it cannot be used: the bed is gone, the anchor is
  /// gone or holds no charge, or no standing spot lies next to it (Spec
  /// 9.9.3 step 1; R539). It spends nothing, so the session can ask
  /// before it respawns, and a return from the End asks it too.
  ///
  /// # Panics
  ///
  /// When the point's chunk is not loaded, or `w` is not the dimension
  /// of the point.
  pub fn respawn_spot(&self, w: &World) -> Option<Vec3> {
    let p = self.respawn?;
    assert_eq!(
      dimension_of(w),
      Some(p.dimension),
      "the respawn point is read in its own dimension"
    );
    point_feet(w, p)
  }

  /// Makes `point` his respawn point and his newest home, with the day of
  /// the clock of `w` (docs/aether_design.md, 7; R618). A bed counts as
  /// soon as it sets the point, so also by day.
  pub fn settle(&mut self, point: RespawnPoint, w: &World) {
    let day = Some(w.clock.day());
    self.homes.note(Home { point, day });
    self.respawn = Some(point);
  }

  /// Whether he has the Super Ender Pearl, in a slot or on the cursor of an
  /// open screen (R693).
  pub fn has_super_pearl(&self) -> bool {
    let item = self.content.items.id(ItemKind::SuperEnderPearl);
    self.inventory.count(item) > 0 || self.carried_super_pearl().is_some()
  }

  /// The Super Ender Pearl on the cursor of an open screen, if it is there
  /// (R693).
  pub(crate) fn carried_super_pearl(&self) -> Option<&ItemStack> {
    let cursor = self.menu.as_ref().and_then(|menu| menu.cursor.as_ref());
    cursor.filter(|stack| stack.is_super_pearl(self.content))
  }

  /// Whether his record says something that an older version of the game
  /// did not know (docs/aether_design.md, 9.1; R618): he dreams, or his
  /// homes are not just what a file without them is read as. Only then is
  /// the tail of the dream written, so an old file keeps its bytes until he
  /// uses a bed or an anchor.
  pub fn has_dream_tail(&self) -> bool {
    self.dreaming || self.homes != Homes::of_older_file(self.respawn)
  }

  /// Starts sleep in the bed whose head half is at `bed` (Spec 9.8.2).
  ///
  /// The spawn is set to the bed first, even when sleep is then
  /// refused (L4116), in the Overworld only. The checks follow 9.8.2:
  /// the bed rule, the range, the space above the bed, the occupation,
  /// then the monsters, which the caller reports as `monsters_near`.
  /// Creative players skip the monster check. On success the bed gets
  /// its `Occupied` property and the player lies on the mattress of its
  /// head half. He lay on the floor of that cell until R672, so that his
  /// eye was inside of the bed.
  ///
  /// APPROX: the spec gives no range for the bed check, so the block
  /// reach of Spec 9.16 (L4535) is used between the eyes and the bed.
  ///
  /// # Panics
  ///
  /// When the player is dead or already asleep, which cannot be: such a
  /// player's tick uses no bed (L4109; R572). Also when `bed` is not a
  /// bed head, or when its chunk is not loaded.
  pub fn start_sleeping(
    &mut self,
    bed: BlockPos,
    monsters_near: bool,
    w: &mut World,
  ) -> Result<(), SleepRefusal> {
    assert!(
      !self.dead && !self.is_sleeping(),
      "start_sleeping needs an awake, living player"
    );
    let c = self.content;
    let state = w
      .block(bed)
      .expect("the bed's chunk is loaded when sleep starts");
    let is_bed = matches!(c.blocks.kind_of(state), BlockKind::Bed(_));
    assert!(is_bed, "start_sleeping needs the head of a bed at {bed:?}");
    let overworld = w.dimension.has_weather;
    if overworld {
      let point = RespawnPoint::bed(bed, self.body.yaw);
      self.settle(point, w);
    }
    if !overworld || w.sky_darkening() < SLEEP_DARKENING {
      return Err(SleepRefusal::NotPossibleNow);
    }
    let gap = self.eye_pos() - bed_center(bed);
    if gap.length() > self.block_reach() {
      return Err(SleepRefusal::TooFarAway);
    }
    let above = bed.offset(Direction::Up);
    if !w.collisions(cell_box(above)).is_empty() {
      return Err(SleepRefusal::Obstructed);
    }
    let occupied = c
      .blocks
      .value(state, PropertyKey::Occupied)
      .expect("a bed carries the Occupied property");
    if occupied != 0 {
      return Err(SleepRefusal::Occupied);
    }
    if monsters_near && self.game_mode != GameMode::Creative {
      return Err(SleepRefusal::NotSafe);
    }
    set_occupied(w, bed, true);
    // R685: what he sees now, before he lies there.
    let rise = Vec3::new(0.0, self.view.eye(1.0), 0.0);
    let eye = self.eye_pos() + rise;
    let look = (self.body.yaw, self.body.pitch);
    self.sleep = SleepState::Asleep { bed, ticks: 0 };
    self.body.pos = bed_center(bed) + Vec3::new(0.0, BED_TOP, 0.0);
    self.body.prev_pos = self.body.pos;
    self.body.velocity = Vec3::ZERO;
    let lies = self.body.pos;
    self.bedside = self
      .bed_yaw(w)
      .map(|along| Bedside::new(eye, look, (lies, along), w));
    Ok(())
  }

  /// The event for a refused sleep: the refusal text as a message
  /// (Spec 9.8.2).
  pub fn refuse_sleep(&mut self, why: SleepRefusal) -> PlayerEvent {
    PlayerEvent::Message(why.message().to_owned())
  }

  /// Wakes a sleeper: the bed is freed and the player rises over
  /// `WAKE_UP_TICKS` (Spec 9.8.3). A player that is not asleep is
  /// left as it is.
  ///
  /// A bed that is gone, broken or blown up under the sleeper, or that
  /// lies in a chunk that is not loaded, is not touched (R572).
  pub fn wake_up(&mut self, w: &mut World) {
    if let SleepState::Asleep { bed, ticks } = self.sleep {
      self.shut_at_rise = BedView::shut(ticks);
      let blocks = &self.content.blocks;
      let stands = w.block(bed).is_some_and(|state| {
        blocks.value(state, PropertyKey::Occupied).is_some()
      });
      if stands {
        set_occupied(w, bed, false);
      }
      self.sleep = SleepState::Waking { ticks: 0 };
    }
  }

  /// Lays the player on the bed whose head half is at `bed`, as one who is
  /// just waking (R602). Call it again in each tick to keep him there: he
  /// rises by himself, `WAKE_UP_TICKS` after the last call, and stands
  /// on the bed. He lies there without a boat, a glide, a fall or an item
  /// in use, so a drawn bow shoots nothing. The bed is not marked as
  /// occupied and is no respawn point. A dead player is left as he is.
  ///
  /// He looks around, where a sleeper sees the ceiling (`bed_yaw`).
  ///
  /// # Panics
  ///
  /// When he sleeps in a bed, which `wake_up` has to free first.
  pub fn wake_in(&mut self, bed: BlockPos) {
    if self.dead {
      return;
    }
    assert!(
      !matches!(self.sleep, SleepState::Asleep { .. }),
      "wake_in needs a player who does not sleep in another bed"
    );
    self.end_glide();
    self.using = None;
    self.vehicle = None;
    self.shut_at_rise = 1.0;
    self.sleep = SleepState::Waking { ticks: 0 };
    self.body.pos = bed_center(bed) + Vec3::new(0.0, BED_TOP, 0.0);
    self.body.prev_pos = self.body.pos;
    self.body.velocity = Vec3::ZERO;
    self.body.fall_distance = 0.0;
  }

  /// Takes the player into another space of the End, as `Body::cross` does
  /// (R602). The block he mines stays in the old one, so the break ends. A
  /// glide goes on, and so does everything else he does.
  pub fn cross(&mut self, now: Vec3, prev: Vec3) {
    self.body.cross(now, prev);
    self.mining = None;
  }

  /// Whether the player has lain in bed for `DEEP_SLEEP_TICKS` or more
  /// (Spec 9.8.3, L4121).
  pub fn is_deeply_asleep(&self) -> bool {
    match self.sleep {
      SleepState::Asleep { ticks, .. } => ticks >= DEEP_SLEEP_TICKS,
      SleepState::Awake | SleepState::Waking { .. } => false,
    }
  }

  /// Advances the sleep state by one tick: a sleeper's time in bed
  /// grows, and a riser stands up after `WAKE_UP_TICKS` (Spec 9.8.3).
  fn advance_sleep(&mut self) {
    self.sleep = match self.sleep {
      SleepState::Awake => SleepState::Awake,
      SleepState::Asleep { bed, ticks } => SleepState::Asleep {
        bed,
        ticks: ticks.saturating_add(1),
      },
      SleepState::Waking { ticks } => {
        let next = ticks.saturating_add(1);
        if next >= WAKE_UP_TICKS {
          SleepState::Awake
        } else {
          SleepState::Waking { ticks: next }
        }
      }
    };
  }

  /// The yaw from the pillow to the foot of the bed that the player sleeps
  /// in, or None when he does not sleep or his bed is gone (R672). One who
  /// sleeps lies on his back along it.
  pub fn bed_yaw(&self, w: &World) -> Option<f32> {
    let SleepState::Asleep { bed, .. } = self.sleep else {
      return None;
    };
    let state = w.block(bed)?;
    let blocks = &self.content.blocks;
    if !matches!(blocks.kind_of(state), BlockKind::Bed(_)) {
      return None;
    }
    // A bed faces from its foot to its head.
    let facing = blocks.value(state, PropertyKey::HorizontalFacing)?;
    let foot = Direction::HORIZONTAL[usize::from(facing)].opposite();
    let (dx, _, dz) = foot.offset();
    Some((-f64::from(dx)).atan2(f64::from(dz)).to_degrees() as f32)
  }

  /// Has one who has just got up stand beside the bed, when the ceiling is
  /// too low to stand on the mattress (R672). He stays where he is when no
  /// place around him is free, and crawls out.
  fn step_down(&mut self, w: &World) {
    let (width, height, _) = Pose::Standing.size();
    let stands = Aabb::of_body(self.body.pos, width, height);
    if w.collisions(stands).is_empty() {
      return;
    }
    let at = BlockPos::containing(self.body.pos);
    let corners =
      [(1, 1), (1, -1), (-1, 1), (-1, -1)].map(|(x, z)| at.add(x, 0, z));
    let beside = Direction::HORIZONTAL
      .into_iter()
      .map(|side| at.offset(side))
      .chain(corners)
      .filter_map(|cell| stand_spot(w, cell))
      .find(|feet| is_harmless(w, *feet));
    if let Some(feet) = beside {
      self.body.pos = feet;
      self.body.prev_pos = feet;
    }
  }

  /// Whether the player is asleep or waking (Spec 9.8).
  fn is_sleeping(&self) -> bool {
    matches!(
      self.sleep,
      SleepState::Asleep { .. } | SleepState::Waking { .. }
    )
  }

  /// The attack speed in swings per second: 4, plus the held weapon's
  /// modifier (L3915), and the share of that which Haste adds (R678).
  fn attack_speed(&self) -> f32 {
    let weapon = self.held_tool().map_or(0.0, |t| t.attack_speed);
    (ATTACK_BASE_SPEED + weapon) * self.effects.attack_speed_factor()
  }

  /// Takes in the `points` of an experience orb that the player collects
  /// (L3820, L4086, L4878; R676).
  ///
  /// They mend one damaged item with Mending first, and only what that
  /// leaves goes to the experience bar. The report of the owner has one
  /// item for each orb, so what is left never goes on to a second one.
  /// Only orbs mend: the documents name nothing else, so the experience
  /// command adds its points to `experience` directly.
  pub fn collect_orb(&mut self, points: u32, rng: &mut Rng) {
    let left = match self.mending_slot(rng) {
      Some(slot) => {
        let item = self.inventory.slot_mut(slot).as_mut();
        item.expect("the slot was found by its item").mend(points)
      }
      None => points,
    };
    if left > 0 {
      self.experience.add_points(left);
    }
  }

  /// The slot of the item that the next orb mends, drawn at random from
  /// those in the main hand, in the off hand and in the armour slots that
  /// have Mending and are damaged. `None`, and no draw, when there is none.
  fn mending_slot(&self, rng: &mut Rng) -> Option<usize> {
    let main = usize::from(self.inventory.selected);
    let damaged: Vec<usize> = [main, PlayerInventory::OFFHAND]
      .into_iter()
      .chain(PlayerInventory::ARMOR)
      .filter(|&slot| {
        let item = self.inventory.slot(slot);
        item.is_some_and(ItemStack::wants_mending)
      })
      .collect();
    if damaged.is_empty() {
      return None;
    }
    let count = u32::try_from(damaged.len()).expect("there are six slots");
    Some(damaged[rng.below(count) as usize])
  }

  /// The tool in the main hand, if it is one.
  fn held_tool(&self) -> Option<&'static ToolDef> {
    let stack = self.inventory.hand(Hand::Main)?;
    stack.def(self.content).tool.as_ref()
  }

  /// The summed knockback resistance of the worn armor (Spec 10.4.1).
  fn knockback_resistance(&self) -> f64 {
    let slots = [
      EquipmentSlot::Head,
      EquipmentSlot::Chest,
      EquipmentSlot::Legs,
      EquipmentSlot::Feet,
    ];
    slots
      .into_iter()
      .filter_map(|slot| self.inventory.equipment(slot))
      .filter_map(|stack| stack.def(self.content).armor)
      .map(|(_, material)| f64::from(material.def().knockback_resistance))
      .sum()
  }

  /// Whether `src` is refused before any other rule (Spec 10.2.1 step 1).
  ///
  /// The invulnerable ability of creative and spectator players refuses
  /// every type except those that bypass invulnerability: the void and
  /// the kill command (L3972, L4655). Every damage path of the player
  /// reaches this check through `hurt`, so no path skips it (R471).
  fn is_immune(&self, src: &DamageSource) -> bool {
    let kind = src.kind;
    let creative_shield =
      self.abilities.invulnerable && !kind.bypasses_invulnerability();
    let fire_resist = self.effects.get(StatusEffect::FireResistance);
    let fire_shield = kind.is_fire() && fire_resist.is_some();
    creative_shield || fire_shield
  }

  /// The hand of a shield that stops `src`, if one does (Spec 10.5).
  ///
  /// A shield blocks once raised for 5 ticks (L4747), against any type
  /// not pierced, from within 90 degrees of the facing. A hit with no
  /// source position cannot be placed in that arc, so it is not
  /// blocked. Nor does a shield that has left its hand since the last
  /// tick, by a click or a command, stop anything (R650).
  fn raised_shield(&self, src: &DamageSource) -> Option<Hand> {
    let using = self.using.as_ref()?;
    if !matches!(using.kind, ItemUse::Block) {
      return None;
    }
    if self.inventory.hand(using.hand)?.item != using.item {
      return None;
    }
    if using.ticks < SHIELD_RAISE_TICKS || src.kind.pierces_shield() {
      return None;
    }
    let p = src.position?;
    let facing = Vec3::from_angles(self.body.yaw, 0.0);
    let to_x = p.x - self.body.pos.x;
    let to_z = p.z - self.body.pos.z;
    if facing.x * to_x + facing.z * to_z >= 0.0 {
      Some(using.hand)
    } else {
      None
    }
  }

  /// Wears the raised shield after it blocks `blocked` points: 1 plus
  /// the blocked amount rounded down, for hits of 3 points or more
  /// (L4747). A shield that breaks leaves its hand, and is heard (L2548).
  fn wear_shield(&mut self, hand: Hand, blocked: f32, rng: &mut Rng) {
    if blocked < SHIELD_WEAR_MIN {
      return;
    }
    let c = self.content;
    let wear = (1.0 + blocked.floor()).min(f32::from(u16::MAX)) as u16;
    let slot = self.inventory.hand_mut(hand);
    let stack = slot.as_mut().expect("a raised shield is held in its hand");
    let broken = stack.wear(wear, c, rng);
    if broken {
      *slot = None;
      self.using = None;
      self.guard.give_way();
    }
  }

  /// The hand whose totem was spent since the last call, or `None`
  /// (R580). The game shows and sounds the pop from it. Of two totems
  /// spent in between, the last one counts, since a pop begins the
  /// animation anew.
  pub fn take_popped(&mut self) -> Option<Hand> {
    self.popped.take()
  }

  /// Spends a totem if one is held and the death is not absolute
  /// (L4692), and notes the hand for `take_popped`. Returns whether the
  /// player survives.
  fn survive_lethal(&mut self, kind: DamageType) -> bool {
    if matches!(kind, DamageType::GenericKill | DamageType::OutOfWorld) {
      return false;
    }
    let totem = self.content.items.id(ItemKind::TotemOfUndying);
    for hand in [Hand::Main, Hand::Off] {
      let slot = self.inventory.hand_mut(hand);
      if slot.as_ref().is_some_and(|s| s.item == totem) {
        *slot = None;
        self.health = TOTEM_HEALTH;
        self.effects.clear();
        self.effects.add(timed_effect(
          StatusEffect::Regeneration,
          TOTEM_REGEN_AMPLIFIER,
          TOTEM_REGEN_TICKS,
        ));
        self.effects.add(timed_effect(
          StatusEffect::Absorption,
          TOTEM_ABSORB_AMPLIFIER,
          TOTEM_ABSORB_TICKS,
        ));
        self.effects.add(timed_effect(
          StatusEffect::FireResistance,
          0,
          TOTEM_FIRE_TICKS,
        ));
        self.absorption = self.effects.absorption_limit();
        self.popped = Some(hand);
        return true;
      }
    }
    false
  }

  /// Applies the effect pulse of this tick: healing, exhaustion, the food
  /// of Saturation, and the magic damage of poison and similar effects,
  /// then the point of a withering when one falls due.
  fn apply_effects(&mut self, w: &mut World, rng: &mut Rng) {
    let pulse = self.effects.tick(false);
    self.absorption = self.absorption.min(self.effects.absorption_limit());
    self.add_exhaustion(pulse.exhaustion);
    if pulse.food > 0 {
      self.food.feed(pulse.food);
    }
    self.heal(pulse.heal);
    // Absorption takes damage first, so the health above the floor
    // plus the absorption is the most that poison may deal.
    let room = (self.health - POISON_FLOOR).max(0.0) + self.absorption;
    let amount = pulse.magic_damage.min(room);
    if amount > 0.0 {
      let src = DamageSource::new(DamageType::Magic);
      self.hurt(&src, amount, w, rng);
    }
    // A withering is not poison: its last point is taken too, so it can
    // kill (four-creatures spec 8.3; suspicious stew document, 5 (V)).
    // APPROX: it is dealt as magic, since the catalog has no damage type
    // of its own for it.
    if pulse.wither_damage > 0.0 {
      let src = DamageSource::new(DamageType::Magic);
      self.hurt(&src, pulse.wither_damage, w, rng);
    }
  }

  /// The effects whose icons the screen shows, from the right edge to the
  /// left, with those that have just run out when `lingering` is set
  /// (`ActiveEffects::shown`). A dead player has none (SS 9.3; R597).
  pub fn shown_effects(&self, lingering: bool) -> Vec<&EffectInstance> {
    if self.dead {
      return Vec::new();
    }
    self.effects.shown(lingering)
  }

  /// Withers the player for 10 seconds, as a wither skeleton's blow does
  /// (four-creatures spec 8.3). A dead player is not withered.
  pub fn wither(&mut self) {
    if !self.dead {
      self.effects.add(wither_blow());
    }
  }

  /// Whether the player has the Wither effect (four-creatures spec 8.3).
  pub fn is_withered(&self) -> bool {
    self.effects.get(StatusEffect::Wither).is_some()
  }

  /// Whether the player has the Blindness effect, which forbids a sprint
  /// (suspicious stew document, 5) and a critical hit (L4928; R596).
  fn is_blind(&self) -> bool {
    self.effects.get(StatusEffect::Blindness).is_some()
  }

  /// Whether the hunger rules apply to this player (Spec 9.3).
  ///
  /// APPROX (R471): a creative player takes no hunger, as the user
  /// ruled. The spec gives hunger to survival (L4174) and hides the
  /// hunger bar in creative (L5571), but it sets no creative rule for
  /// exhaustion or the food tick. Spectators keep their behaviour: the
  /// tick already skips the food rules for them (L4177).
  fn hunger_applies(&self) -> bool {
    self.game_mode != GameMode::Creative
  }

  /// Adds `amount` exhaustion when hunger applies (Spec 9.3.3).
  ///
  /// Every hunger source of the player calls this, so none adds
  /// exhaustion in creative mode (R471).
  fn add_exhaustion(&mut self, amount: f32) {
    if self.hunger_applies() {
      self.food.add_exhaustion(amount);
    }
  }

  /// Applies hunger: the healing and starvation of the food pulse.
  ///
  /// Skipped while hunger does not apply, so a creative player's food
  /// is neither drained nor healed, and its starvation never runs
  /// (R471).
  fn apply_food(&mut self, w: &mut World, rng: &mut Rng) {
    if !self.hunger_applies() {
      return;
    }
    let regen = w.rules.natural_regeneration;
    let pulse =
      self
        .food
        .tick(self.health, self.max_health(), w.difficulty, regen);
    self.heal(pulse.heal);
    if pulse.starve > 0.0 {
      let src = DamageSource::new(DamageType::Starve);
      self.hurt(&src, pulse.starve, w, rng);
    }
  }

  /// Applies the hotbar, hand swap, drop, and flight toggle of input.
  fn apply_hands(
    &mut self,
    input: &PlayerInput,
    events: &mut Vec<PlayerEvent>,
  ) {
    if let Some(slot) = input.hotbar {
      assert!(
        usize::from(slot) < PlayerInventory::HOTBAR.len(),
        "hotbar slot {slot} is above 8"
      );
      if slot != self.inventory.selected {
        self.inventory.selected = slot;
        self.cancel_item_change();
      }
    }
    if input.swap_hands {
      let off = self.inventory.hand_mut(Hand::Off).take();
      let main = std::mem::replace(self.inventory.hand_mut(Hand::Main), off);
      *self.inventory.hand_mut(Hand::Off) = main;
      self.using = None;
      self.cancel_item_change();
    }
    // A spectator cannot touch items (L4177; R572).
    let may_drop = self.game_mode != GameMode::Spectator;
    if let Some(all) = input.drop.filter(|_| may_drop) {
      self.drop_held(all, events);
    }
    if input.toggle_flight && self.abilities.may_fly {
      self.abilities.flying = !self.abilities.flying;
    }
  }

  /// Drops the whole main-hand stack, or one item of it. A stack that asks
  /// for Control stays without `all` (`drops_with_control_only`, R595), and
  /// the Super Ender Pearl stays in any case (R693).
  fn drop_held(&mut self, all: bool, events: &mut Vec<PlayerEvent>) {
    let count = match self.inventory.hand(Hand::Main) {
      Some(stack) if stack.is_super_pearl(self.content) => return,
      Some(stack) if !all && stack.drops_with_control_only(self.content) => {
        return;
      }
      Some(stack) => stack.count,
      None => return,
    };
    let slot = self.inventory.hand_mut(Hand::Main);
    let taken = if all || count == 1 {
      slot.take()
    } else {
      slot.as_mut().map(|stack| stack.split(1))
    };
    let Some(stack) = taken else {
      return;
    };
    let look = self.look();
    let velocity = Vec3::new(
      look.x * THROW_SPEED,
      look.y * THROW_SPEED,
      look.z * THROW_SPEED,
    );
    let pos = self.eye_pos();
    events.push(PlayerEvent::ItemDropped {
      stack,
      pos,
      velocity,
    });
  }

  /// Takes the look of this tick from the input and clamps the pitch
  /// to straight up and straight down.
  fn apply_look(&mut self, input: &PlayerInput) {
    self.body.prev_yaw = self.body.yaw;
    self.body.prev_pitch = self.body.pitch;
    self.body.yaw = input.yaw;
    self.body.pitch = input.pitch.clamp(-90.0, 90.0);
  }

  /// Sets sprint, sneak, and pose from input, and the body size from
  /// the pose (L3932 to L3934). A pose that the room around the player does
  /// not allow gives way to a lower one (L3938; R558).
  fn apply_stance(&mut self, input: &PlayerInput, w: &World) {
    self.sneaking = input.sneak;
    // APPROX (R471): hunger does not limit a creative sprint.
    self.sprinting = input.sprint
      && !self.sneaking
      && !self.is_blind()
      && self.using.is_none()
      && (self.food.can_sprint() || !self.hunger_applies());
    self.pose = if self.is_sleeping() {
      Pose::Sleeping
    } else if let Some(pose) = self.glide_pose() {
      pose
    } else if self.swimming() {
      Pose::Swimming
    } else if self.sneaking {
      Pose::Sneaking
    } else {
      Pose::Standing
    };
    self.pose = self.pose_with_room(self.pose, w);
    let (width, height, eye) = self.pose.size();
    self.body.params.width = width;
    self.body.params.height = height;
    self.body.params.eye_height = eye;
    self.body.set_movement(self.sprinting, self.sneaking);
  }

  /// `wanted`, or the tallest pose below it that the room allows. A pose no
  /// taller than the body is now always fits, and when not even the lowest
  /// does, the wanted one is kept.
  fn pose_with_room(&self, wanted: Pose, w: &World) -> Pose {
    let now = self.body.params.height;
    let fits = |pose: Pose| {
      let (width, height, _) = pose.size();
      let room = Aabb::of_body(self.body.pos, width, height);
      height <= now || w.collisions(room).is_empty()
    };
    let lower = match wanted {
      Pose::Standing => {
        &[Pose::Standing, Pose::Sneaking, Pose::Swimming][..]
      }
      Pose::Sneaking => &[Pose::Sneaking, Pose::Swimming][..],
      _ => return wanted,
    };
    let found = lower.iter().copied().find(|pose| fits(*pose));
    found.unwrap_or(wanted)
  }

  /// The catalog the player reads its items from.
  pub(crate) fn content(&self) -> &'static Content {
    self.content
  }

  /// Whether the swim pose applies: sprinting with the eyes at or
  /// under the surface (L4053).
  fn swimming(&self) -> bool {
    self.sprinting && self.body.in_water && self.body.eyes_in_water
  }

  /// The movement speed of this tick in blocks per tick (L4048 to
  /// L4056), scaled by Speed and Slowness (Spec 10.9.2).
  fn move_speed(&self, flying: bool) -> f64 {
    let base = if flying {
      if self.sprinting {
        FLY_SPEED * FLY_SPRINT_FACTOR
      } else {
        FLY_SPEED
      }
    } else if self.sprinting {
      WALK_SPEED * SPRINT_FACTOR
    } else if self.sneaking {
      WALK_SPEED * SNEAK_FACTOR
    } else {
      WALK_SPEED
    };
    base * self.effects.movement_factor()
  }

  /// The factor on the forward and strafe input of this tick: the use
  /// slow-down while an item is held in use, and 1 otherwise (L4049).
  ///
  /// It scales the input and not the speed. The body reads the speed
  /// only on the ground and in flight; in the air, in water and in lava
  /// its push is a constant times the input, so a slower speed alone
  /// would be undone by a jump. APPROX (R563): every held use slows
  /// alike, in every game mode but spectator, and in the air, in fluids
  /// and in flight as on the ground; the spec says only that using an
  /// item slows. A spectator cannot use an item (L4177), so the use
  /// state that a press still gives one does not slow it.
  ///
  /// APPROX (R563), since the spec gives no rule for any of these: the
  /// factor multiplies with the sneak factor and with Speed and
  /// Slowness, which stay in `move_speed`. The vertical input is not
  /// slowed: the jump, the swim-up and the rise and fall of flight. A
  /// boat and a glide are not slowed. The slow-down follows `using`,
  /// which `apply_item_use` sets and clears at the end of a tick, so it
  /// starts on the tick after the press and ends on the tick after the
  /// release, and a shield slows during its raise delay as well.
  fn use_slow_factor(&self) -> f64 {
    // A spectator cannot use an item (L4177): the use state that a
    // press still gives one does not slow its flight.
    let spectator = self.game_mode == GameMode::Spectator;
    if self.using.is_some() && !spectator {
      USE_SLOW_FACTOR
    } else {
      1.0
    }
  }

  /// Moves the body by the input, with a jump from the ground.
  ///
  /// APPROX: a diagonal input longer than 1 is scaled back to 1, so
  /// diagonal walking is no faster than straight walking. While an item
  /// is held in use, the forward and strafe input is then scaled by
  /// `use_slow_factor`; the jump, the swim-up and the rise and fall of
  /// flight are not (R563).
  fn apply_movement(
    &mut self,
    input: &PlayerInput,
    w: &mut World,
  ) -> TravelOutcome {
    if self.vehicle.is_some() {
      return self.ride(input, w);
    }
    if self.gliding && !self.body.in_water && !self.body.in_lava {
      return self.glide(w);
    }
    let flying = self.abilities.flying;
    let speed = self.move_speed(flying);
    let mut forward = f64::from(input.forward);
    let mut strafe = f64::from(input.strafe);
    let len = forward.hypot(strafe);
    if len > 1.0 {
      forward /= len;
      strafe /= len;
    }
    // An item held in use slows the walk in every medium (R563).
    let slow = self.use_slow_factor();
    forward *= slow;
    strafe *= slow;
    // The input stays in the body's own frame: x is strafe (left is
    // positive), z is forward. The body turns it by the yaw once, in
    // `intent`, so the walk, the fly, and the look all agree.
    let mut local = Vec3::new(strafe, 0.0, forward);
    if flying {
      local.y =
        f64::from(u8::from(input.jump)) - f64::from(u8::from(input.sneak));
    } else {
      // A held jump is the swim-up in lava and in deep water (R469,
      // R525). On ground it starts a jump, which the body refuses in
      // lava and in water deeper than the fluid jump threshold.
      // At a ladder or vine it climbs, and so does walking into the wall
      // (L4052; R572). APPROX: the spec gives the speed and no trigger;
      // the push is the one it gives in water (L1950).
      let pushes =
        self.body.horizontal_collision && self.body.on_climbable(w);
      local.y = f64::from(u8::from(input.jump || pushes));
      if input.jump && self.body.jump(w) {
        // APPROX: Jump Boost adds its power after the block's jump
        // factor, since the spec gives no order for the two.
        let boost = self.effects.jump_power_bonus();
        self.body.velocity.y += boost;
        let rate = if self.sprinting {
          SPRINT_JUMP_EXHAUSTION
        } else {
          JUMP_EXHAUSTION
        };
        self.add_exhaustion(rate);
      }
    }
    self.body.update_fluids(w);
    self.body.prev_pos = self.body.pos;
    self.body.travel(w, local, speed, flying)
  }

  /// Adds the walking or sprinting hunger of the horizontal distance
  /// the body moved since `start` [L3990, L3992].
  ///
  /// Only movement on the ground counts, and not in flight or for a
  /// spectator [L4004, L4177]. The distance is rounded to whole
  /// centimetres [L4004], so a smaller move adds nothing. Sneaking
  /// adds 0 [L3991].
  fn accrue_travel(&mut self, start: Vec3) {
    if !self.body.on_ground
      || self.abilities.flying
      || self.game_mode == GameMode::Spectator
    {
      return;
    }
    if self.sneaking && !self.sprinting {
      return;
    }
    let metres = (self.body.pos - start).horizontal_length();
    let distance = (metres * 100.0).round() / 100.0;
    if distance <= 0.0 {
      return;
    }
    let rate = if self.sprinting {
      SPRINT_EXHAUSTION_PER_METRE
    } else {
      WALK_EXHAUSTION_PER_METRE
    };
    self.add_exhaustion(rate * (distance as f32));
  }

  /// Handles the attack button: resets the cooldown, then, when the
  /// target lies in reach, emits the melee hit (Spec 10.3.2).
  ///
  /// A landed swing costs hunger and durability here, since the mob
  /// side reports no outcome; a hit that deals nothing still costs
  /// them (APPROX).
  fn apply_attack(
    &mut self,
    input: &PlayerInput,
    target: Option<EntityTarget>,
    rng: &mut Rng,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    if !input.attack {
      return false;
    }
    let strength = self.attack_strength(0.0);
    self.ticks_since_swing = 0;
    if self.game_mode == GameMode::Spectator {
      return false;
    }
    self.start_swing(Hand::Main);
    let Some(t) = target else {
      return false;
    };
    if t.distance > self.entity_reach() {
      return false;
    }
    let Some(hit) = self.melee_hit(t, strength) else {
      return true;
    };
    self.add_exhaustion(ATTACK_EXHAUSTION);
    self.wear_held_weapon(rng);
    if hit.sprint_hit {
      self.body.velocity.x *= SPRINT_SLOW;
      self.body.velocity.z *= SPRINT_SLOW;
      self.sprinting = false;
    }
    if hit.sweep.is_some() {
      self.sweep_arc = Some(SweepArc::before(&self.body));
    }
    events.push(PlayerEvent::Attacked { target: t.id, hit });
    true
  }

  /// The block the look ray hits within block reach, if any (Spec 9.16).
  ///
  /// A fluid is hit only while an empty bucket is held in the main hand,
  /// and then only a source: the ray looks through flowing and falling
  /// fluid, so the bucket scoops the source behind it (R456). A filled
  /// bucket and every other item see no fluid.
  ///
  /// APPROX: the look ray of an empty bucket is ours. The spec gives a
  /// full bucket only for a source (L1860), and the video shows the
  /// scoop through falling water; the spec names no ray rule for it.
  fn block_hit(&self, w: &World) -> Option<BlockHit> {
    let from = self.eye_pos();
    let to = from + self.look() * self.block_reach();
    let bucket = self
      .inventory
      .hand(Hand::Main)
      .is_some_and(|s| s.def(self.content).use_kind == ItemUse::FillBucket);
    let fluids = if bucket {
      FluidMode::SourcesOnly
    } else {
      FluidMode::Ignore
    };
    w.raycast(from, to, fluids)
  }

  /// Whether mining treats the body as submerged (Spec 4.1.1, L1446).
  ///
  /// The eyes must be under water and no Aqua Affinity helmet may be
  /// worn. Aqua Affinity multiplies the underwater speed by 5 (L4823),
  /// which cancels the divisor of 5 for water (L1446, L3924).
  fn mining_submerged(&self) -> bool {
    let helmet = self.inventory.equipment(EquipmentSlot::Head);
    let aqua = helmet.map_or(0, |s| s.level_of(Enchantment::AquaAffinity));
    self.body.eyes_in_water && aqua == 0
  }

  /// Mining of the block under the look ray, while the attack button is
  /// held and the mode may build (Spec 4.1.1; the block breaking spec,
  /// sections 7 and 8).
  ///
  /// A break starts on a tick with the button down, a block in view, and
  /// no break delay running. If the damage per tick is 1 or more, the
  /// block breaks on that tick: an instant break, which arms no delay,
  /// so a row of such blocks breaks one per tick (section 8.4). Otherwise
  /// the break begins with no progress, and the start tick adds none
  /// (section 7 rule 1).
  ///
  /// Every later tick with the button down, the same block in view, and
  /// the same item in the hand adds the damage per tick, computed anew
  /// from the player's state (rule 2). When the progress reaches 1 the
  /// block breaks and the break delay of `BREAK_DELAY_TICKS` begins
  /// (rule 4). A release of the button, another block or no block in
  /// view, or another held item drops the progress (rule 3).
  ///
  /// The tick that sees the press counts as a tick with the button down,
  /// even when the button is already up again, so a short tap breaks an
  /// instant block (section 7 rule 1: the break starts "when the attack
  /// input goes down").
  ///
  /// A creative player breaks every breakable block at once, whatever
  /// the tool, and each such break arms the break delay, so a held
  /// button breaks one block in six ticks (section 8.9). APPROX: a new
  /// press in Creative waits for the delay too, as in Survival; that
  /// section names the held button only.
  ///
  /// A warded block is in nobody's reach: it takes no progress, in any
  /// mode (R602).
  fn apply_mining(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    let down = input.mine || input.attack;
    let reached = |hit: &BlockHit| {
      down && self.abilities.may_build && !ctx.world.is_warded(hit.pos)
    };
    let Some(hit) = hit.filter(reached) else {
      self.mining = None;
      return;
    };
    if self.ticks_since_swing >= MINING_SWING_TICKS {
      self.ticks_since_swing = 0;
      self.start_swing(Hand::Main);
    }
    let c = self.content;
    let state = ctx
      .world
      .block(hit.pos)
      .expect("the hit cell lies in a loaded chunk");
    let held = self.inventory.hand(Hand::Main);
    // A sword cannot break blocks in Creative mode (L2429, L2485), so
    // creative mining with one never starts.
    let sword = held.is_some_and(|s| {
      matches!(s.def(c).kind, ItemKind::Tool(ToolKind::Sword, _))
    });
    if sword && self.abilities.instabuild {
      self.mining = None;
      return;
    }
    let tool = MiningTool::of(held);
    let efficiency = held.map_or(0, |s| s.level_of(Enchantment::Efficiency));
    let speed = c
      .mining_speed(held.map(|s| s.item), state)
      .with_efficiency(efficiency);
    let hardness = c.blocks.def(c.blocks.block_of(state)).hardness;
    // Conduit Power and Mining Fatigue are not in the catalog (R79), so
    // Haste counts alone and the level of fatigue is 0 (R678).
    let rate = MiningState::tick_rate(
      speed,
      hardness,
      self.effects.haste(),
      0,
      self.mining_submerged(),
      !self.body.on_ground,
    );
    let Some(rate) = rate else {
      self.mining = None;
      return;
    };
    // Creative mode breaks a block at once (L4169, L4175). An infinite
    // rate is the hardness 0 path, which is always instant.
    let rate = if self.abilities.instabuild {
      f32::INFINITY
    } else {
      rate
    };
    let same_tool = self.mining_tool.same_as(&tool);
    let breaking = self.mining.filter(|m| m.pos == hit.pos && same_tool);
    if let Some(mut mining) = breaking {
      // A tick of a break in progress.
      if mining.advance(rate) {
        self.mining = None;
        self.break_delay = BREAK_DELAY_TICKS;
        self.break_block(hit.pos, speed.correct, ctx, events);
      } else {
        self.mining = Some(mining);
      }
      return;
    }
    // A start: nothing was being broken, or the target or the held item
    // changed, which drops the old progress.
    self.mining = None;
    if self.break_delay > 0 {
      return;
    }
    if MiningState::is_instant(rate) {
      if self.abilities.instabuild {
        self.break_delay = BREAK_DELAY_TICKS;
      }
      self.break_block(hit.pos, speed.correct, ctx, events);
    } else {
      self.mining = Some(MiningState::new(hit.pos, hit.face));
      self.mining_tool = tool;
    }
  }

  /// Breaks the block at `pos` and emits its drops and experience. The
  /// contents of a block entity the break removes join the drops, and a
  /// shulker box's contents ride on its dropped item (architecture R48,
  /// Spec 4.4.12, R247).
  ///
  /// Silk Touch and Fortune count on whatever the main hand holds (R675),
  /// except on an enchanted book, which only stores them (R331).
  fn break_block(
    &mut self,
    pos: BlockPos,
    tool_correct: bool,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    let c = self.content;
    let drop_items = self.game_mode != GameMode::Creative;
    let held = self.inventory.hand(Hand::Main);
    let shears = held.is_some_and(|s| s.def(c).kind == ItemKind::Shears);
    let tool = held.and_then(|s| match s.def(c).kind {
      ItemKind::Tool(kind, _) => Some(kind),
      _ => None,
    });
    let worked = held.filter(|s| s.def(c).kind != ItemKind::EnchantedBook);
    let level = |e: Enchantment| worked.map_or(0, |s| s.level_of(e));
    let silk_touch = level(Enchantment::SilkTouch) > 0;
    let fortune = level(Enchantment::Fortune);
    // The kind is read before the break removes the block (R453).
    let state = ctx
      .world
      .block(pos)
      .expect("the broken cell lies in a loaded chunk");
    let kind = c.blocks.kind_of(state);
    // A block of hardness 0 costs the tool nothing (the block breaking
    // spec, section 7 rule 6).
    let wears = c.blocks.def(c.blocks.block_of(state)).hardness != 0.0;
    let entity = ctx.block_entities.remove(pos);
    let broken = ctx
      .world
      .break_block(
        pos,
        BreakContext {
          tool_correct,
          shears,
          tool,
          silk_touch,
          fortune,
          drop_items,
        },
      )
      .expect("the broken cell lies in a loaded chunk");
    self.add_exhaustion(BLOCK_BREAK_EXHAUSTION);
    if wears {
      self.wear_mining_tool(ctx.rng);
    }
    let mut drops: Vec<ItemStack> = broken
      .drops
      .iter()
      .map(|d| ItemStack::new(d.item, d.count, c))
      .collect();
    if let Some(entity) = entity.filter(|_| drop_items) {
      drops = drops_with_contents(drops, entity, c);
    }
    events.push(PlayerEvent::BlockBroken {
      pos,
      kind,
      drops,
      xp: broken.xp,
    });
  }

  /// Wears the main-hand item by one block break, and clears it when it
  /// breaks (R512). A pickaxe, axe, shovel or hoe loses 1 durability per
  /// block and a sword 2 (L2429, L2471); shears lose 1 (L2446). Any
  /// other item does not wear. The caller leaves out the breaks of
  /// blocks of hardness 0; an instant break of a harder block wears the
  /// tool as any other (the block breaking spec, section 7 rule 6).
  /// Unbreaking spares points through `ItemStack::wear` (L4877).
  ///
  /// APPROX: a creative player's item does not wear. The spec names no
  /// rule for it; Creative has infinite materials (L4171).
  fn wear_mining_tool(&mut self, rng: &mut Rng) {
    if self.abilities.instabuild {
      return;
    }
    let c = self.content;
    let slot = self.inventory.hand_mut(Hand::Main);
    let Some(stack) = slot.as_mut() else {
      return;
    };
    let def = stack.def(c);
    let wear = match (&def.tool, def.kind) {
      (Some(tool), _) => tool.wear_per_block,
      (None, ItemKind::Shears) => SHEARS_WEAR_PER_BLOCK,
      _ => return,
    };
    if stack.wear(wear, c, rng) {
      *slot = None;
    }
  }

  /// Item use of this tick (Spec 9.3.5, 6.6.1).
  ///
  /// `use_held` drives the uses that continue while the button stays
  /// down: an eating, drinking, shield or bow use. Releasing the button
  /// ends one at once, and looses the arrow of a drawn bow (R553). While
  /// it is held, a meal or drink is finished when its time has run, and a
  /// meal, drink, shield or draw may begin.
  ///
  /// `use_item` is the press edge. It drives the placing and throwing
  /// uses: a block placed or used on, and a pearl or thrown item. A press
  /// that makes one of them ends any use in progress, and nothing more
  /// begins until the button is released (R503).
  ///
  /// The hands take the press in turn, the main hand first (R503, APPROX:
  /// the spec gives no order). Each hand first uses its item on the block
  /// in view, then throws its item (the off hand an ender pearl only,
  /// R694), then begins the held use of its item. The off hand gets its
  /// turn only when the main hand did none of these. So food in the main
  /// hand is eaten before a block in the off hand is placed, and a block in
  /// the main hand is placed before food in the off hand is eaten.
  ///
  /// While the button stays down after its press, the hands place their
  /// block again every `PlayerInput::use_repeat` ticks (R562; the owner's
  /// issue right_click: 5 blocks a second on a mouse button, 20 on a
  /// key). Only the placing of a block repeats (`repeat_places`), and
  /// only while `use_placing` allows it.
  ///
  /// The attack button lowers a raised shield for the blow, and it stays
  /// down for `REST_TICKS` after it (`Guard::rest`). It then rises by itself
  /// while the use button is held, so that one hand can strike and the other
  /// guard (APPROX, R650).
  fn apply_item_use(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    // A spectator cannot use blocks or items (L4177; R572). A press that
    // he makes opens no hold for placing either (R562).
    if self.game_mode == GameMode::Spectator {
      self.using = None;
      self.use_spent = false;
      self.use_placing = None;
      return;
    }
    if !input.use_held {
      self.release_bow(ctx.rng, events);
      self.end_item_use();
      self.use_spent = false;
      // APPROX (R562): a hold whose press the player never saw places
      // nothing, since only a press opens a hold for placing.
      self.use_placing = None;
      return;
    }
    self.drop_stale_use();
    if input.attack || input.mine {
      self.guard.rest();
      self.lower_shield();
    }
    if input.use_item {
      self.use_spent = false;
      // APPROX (R562): a press that finds nothing to do leaves the hold
      // open, so it places once a block comes into view.
      self.use_placing = Some(0);
      for hand in [Hand::Main, Hand::Off] {
        let before = events.len();
        if self.press_takes_effect(hand, hit, ctx, events) {
          self.end_item_use();
          self.use_spent = true;
          if !placed_block(&events[before..]) {
            // APPROX (R562): a press that did anything other than place
            // a block ends the placing of this hold, so a door that was
            // opened gets no block set against it.
            self.use_placing = None;
          }
          return;
        }
        if self.startable_use(hand).is_some() {
          // This hand's item takes the held use, so the other hand is
          // not tried.
          break;
        }
      }
    } else if self.repeat_is_due(input.use_repeat)
      && self.repeat_places(hit, ctx, events)
    {
      // As after a press that placed, no meal begins on this hold
      // (R503).
      self.use_spent = true;
    }
    self.finish_meal(ctx, events);
    self.finish_drink(ctx);
    if self.using.is_none() && !self.use_spent {
      self.begin_item_use();
    }
    if self.using.is_some() {
      // APPROX (R562): a hold that eats, drinks, blocks or draws places
      // no block, also after that use has ended, as a hold that placed
      // begins no meal (R503).
      self.use_placing = None;
    }
  }

  /// The press-edge uses of `hand`: its item used on the block in view, a
  /// boat, a rocket, a piece to wear or a book, a thrown ender pearl, and
  /// for the main hand any other thrown item. Returns whether one took
  /// effect.
  fn press_takes_effect(
    &mut self,
    hand: Hand,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    if let Some(hit) = hit {
      let infinite = self.abilities.infinite_materials;
      let inter = use_on_block(
        hit,
        hand,
        &mut self.inventory,
        ctx,
        &self.body,
        infinite,
        self.abilities.may_build,
      );
      events.extend(inter.events);
      if let Some(menu) = inter.menu {
        self.menu = Some(menu);
      }
      if let Some(spot) = inter.sign {
        self.sign_edit = Some(spot);
      }
      if let Some(point) = inter.respawn {
        self.settle(point, ctx.world);
        events.push(PlayerEvent::RespawnSet { pos: point.pos });
      }
      if let Some(explosion) = inter.blast {
        events.push(PlayerEvent::BlockBlast { explosion });
      }
      if inter.applied {
        // A use that took effect swings the hand that made it (R216).
        self.start_swing(hand);
        return true;
      }
    }
    if self.try_place_boat(hand, ctx.world, events)
      || self.try_light_rocket(hand, ctx.rng, events)
      || self.try_equip(hand, events)
      || self.try_read_book(hand, events)
    {
      return true;
    }
    // A spectator uses no items (L4177), so it throws nothing (R548).
    if self.game_mode == GameMode::Spectator {
      return false;
    }
    // R694: both hands throw a pearl, so that a sword can stay in the other.
    self.try_throw_pearl(hand, events)
      || (hand == Hand::Main
        && (self.try_throw_potion(events)
          || self.try_throw_item(
            ctx.world.dimension == DimensionType::OVERWORLD,
            events,
          )))
  }

  /// Whether the hold of the use button places again on this tick
  /// (R562): `every` ticks have passed since its press or its last try.
  /// Counts the tick. `every` is `PlayerInput::use_repeat`. A hold that
  /// places no more (`use_placing` is `None`) is never due, and nor is
  /// one with an item in use.
  ///
  /// APPROX: the tries fall at a fixed pace from the press, whether or
  /// not a try placed a block. The owner gives the rates only.
  ///
  /// # Panics
  ///
  /// When `every` is `Some(0)`.
  fn repeat_is_due(&mut self, every: Option<u32>) -> bool {
    assert!(every != Some(0), "the use repeat is at least one tick");
    if self.using.is_some() {
      return false;
    }
    let (Some(ticks), Some(period)) = (self.use_placing.as_mut(), every)
    else {
      return false;
    };
    *ticks = ticks.saturating_add(1);
    if *ticks < period {
      return false;
    }
    *ticks = 0;
    true
  }

  /// Places the block item of a hand against the block in view, the
  /// main hand first (R562). Nothing else is used: the block in view
  /// takes no use, and an item that is not a block is passed over.
  /// A player who may not build places nothing (Spec 9.16, L4535).
  /// Returns whether a block was placed.
  ///
  /// APPROX: only the placing of a block repeats, and the main hand is
  /// tried before the off hand, as on a press (R168, R503). The owner
  /// asks for placed blocks only, and every other use on a press would
  /// flap a block or spend a stack.
  ///
  /// APPROX: the hand swings again only when its last swing is over, as
  /// mining loops its swing (R140), so that 20 placings a second do not
  /// hold the arm at the start of its swing.
  fn repeat_places(
    &mut self,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    let Some(hit) = hit.filter(|_| self.abilities.may_build) else {
      return false;
    };
    let infinite = self.abilities.infinite_materials;
    for hand in [Hand::Main, Hand::Off] {
      let inter = place_on_block(
        hit,
        hand,
        &mut self.inventory,
        ctx,
        &self.body,
        infinite,
      );
      events.extend(inter.events);
      if inter.applied {
        if self.ticks_since_hand_swing >= MINING_SWING_TICKS {
          self.start_swing(hand);
        }
        return true;
      }
    }
    false
  }

  /// Sets the boat in `hand` where the look meets water or a block (Spec
  /// 8.10.4; R554), facing the way the player looks. It needs free room
  /// there, and is used up unless the player is in creative. Returns
  /// whether a boat was set. A boat with a chest is set the same way, and
  /// reports itself as one (R568).
  fn try_place_boat(
    &mut self,
    hand: Hand,
    w: &World,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    let Some(held) = self.inventory.hand(hand) else {
      return false;
    };
    // R568: a boat with a chest is set as a boat is.
    let (wood, chest) = match held.def(self.content).use_kind {
      ItemUse::PlaceBoat(wood) => (wood, false),
      ItemUse::PlaceChestBoat(wood) => (wood, true),
      _ => return false,
    };
    if self.game_mode == GameMode::Spectator {
      return false;
    }
    let from = self.eye_pos();
    let to = from + self.look() * self.block_reach();
    let Some(hit) = w.raycast(from, to, FluidMode::Any) else {
      return false;
    };
    let room = Aabb::of_body(hit.point, BOAT_WIDTH, BOAT_HEIGHT)
      .inflate(-BOAT_INSET, -BOAT_INSET, -BOAT_INSET);
    if !w.collisions(room).is_empty() {
      return false;
    }
    if !self.abilities.infinite_materials {
      *self.inventory.hand_mut(hand) = None;
    }
    let (feet, yaw) = (hit.point, self.body.yaw);
    events.push(if chest {
      PlayerEvent::ChestBoatPlaced { wood, feet, yaw }
    } else {
      PlayerEvent::BoatPlaced { wood, feet, yaw }
    });
    self.start_swing(hand);
    true
  }

  /// Opens the book in `hand` to be read (the End ship design, 18; R601).
  /// It stays in the hand. Returns whether the hand holds such a book.
  fn try_read_book(
    &mut self,
    hand: Hand,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    let Some(held) = self.inventory.hand(hand) else {
      return false;
    };
    let def = held.def(self.content);
    if def.use_kind != ItemUse::ReadBook {
      return false;
    }
    let book = BookId::of_item(def.kind)
      .expect("an item with the use ReadBook is a book with pages");
    events.push(PlayerEvent::BookOpened {
      book,
      lectern: None,
    });
    self.start_swing(hand);
    true
  }

  /// Ends a use whose item is no longer in the hand that began it, such
  /// as food that was dropped or moved away during the meal (R503,
  /// APPROX: the spec gives no rule; a use needs its item).
  fn drop_stale_use(&mut self) {
    let stale = self.using.is_some_and(|using| {
      let held = self.inventory.hand(using.hand).map(|stack| stack.item);
      held != Some(using.item)
    });
    if stale {
      self.using = None;
    }
  }

  /// The velocity of what he throws along his look now: the launch speed,
  /// and on top of it the way that he has moved in this tick (the playtest
  /// of 28 December 2026, 11; R663). What he moves up or down counts only
  /// when he is off the ground. There is no upper limit.
  ///
  /// APPROX: the owner names pearls, snowballs and eggs. It holds for all
  /// that is thrown by hand but for an eye of ender, which flies by itself.
  pub(crate) fn throw_velocity(&self) -> Vec3 {
    let mut moved = self.body.pos - self.body.prev_pos;
    if self.body.on_ground {
      moved.y = 0.0;
    }
    self.look() * PEARL_LAUNCH_SPEED + moved
  }

  /// Throws the ender pearl in `hand` when the cooldown is over (L2386).
  ///
  /// The pearl starts at the eye and flies along the look direction, and
  /// one is used up unless the player is in creative. A Super Ender Pearl is
  /// never used up (the owner: "You "throw" it, but it never gets used up";
  /// R694). It flies, waits and arrives as a plain one, and the two share
  /// their cooldown. Returns whether a pearl was thrown.
  fn try_throw_pearl(
    &mut self,
    hand: Hand,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    if self.pearl_cooldown > 0 {
      return false;
    }
    let Some(held) = self.inventory.hand(hand) else {
      return false;
    };
    if !matches!(held.def(self.content).use_kind, ItemUse::ThrowPearl) {
      return false;
    }
    let lasts = held.is_super_pearl(self.content);
    events.push(PlayerEvent::PearlThrown {
      pos: self.eye_pos(),
      velocity: self.throw_velocity(),
      lasts,
    });
    self.pearl_cooldown = PEARL_COOLDOWN_TICKS;
    if !lasts && !self.abilities.infinite_materials {
      consume_held(&mut self.inventory, hand);
    }
    self.start_swing(hand);
    true
  }

  /// Throws the main-hand item when it is a thrown kind (R367): a Snowball,
  /// Egg, Fire Charge, Wind Charge, or Experience Bottle. The item starts
  /// at the eye and flies along the look direction at the pearl's launch
  /// speed (APPROX: the spec gives no launch speed for these). A Wind
  /// Charge waits out its cooldown (L2386). One is used up unless the
  /// player is in creative. Returns whether an item was thrown.
  ///
  /// An Eye of Ender is thrown in the Overworld only (`overworld`), since
  /// the Gatehouses it drifts toward stand there (design 6.5; R536,
  /// APPROX: the design says only that in another dimension the compass
  /// needle spins). Elsewhere the use does nothing. The session gives
  /// the thrown eye its own flight, so its launch velocity is unused.
  fn try_throw_item(
    &mut self,
    overworld: bool,
    events: &mut Vec<PlayerEvent>,
  ) -> bool {
    let Some(held) = self.inventory.hand(Hand::Main) else {
      return false;
    };
    let item = held.item;
    let kind = match held.def(self.content).use_kind {
      ItemUse::Throw(kind) => kind,
      _ => return false,
    };
    if kind == ThrownKind::WindCharge && self.wind_cooldown > 0 {
      return false;
    }
    if kind == ThrownKind::EyeOfEnder && !overworld {
      return false;
    }
    events.push(PlayerEvent::Thrown {
      kind,
      pos: self.eye_pos(),
      velocity: self.throw_velocity(),
    });
    if kind == ThrownKind::WindCharge {
      self.wind_cooldown = WIND_CHARGE_COOLDOWN_TICKS;
    }
    if !self.abilities.infinite_materials {
      self.inventory.remove(Some(item), 1);
    }
    self.start_swing(Hand::Main);
    true
  }

  /// Pick Block on the middle button (R217, the spec's controls table).
  ///
  /// The block under the look ray becomes the selected item: a hotbar slot
  /// that holds its item is selected, or a main slot that holds it swaps
  /// with the selected slot. In creative, when no slot holds it, a full
  /// stack is made in the selected slot, and a Super Ender Pearl that lay
  /// there moves to a free slot or to its own (R693). A block with no item
  /// form picks nothing, and spectators pick nothing.
  ///
  /// A banner is picked with its layers, so one with others does not count
  /// as the same item, and one on a wall is the item it was placed from
  /// (R652).
  fn apply_pick_block(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    w: &World,
    blocks: &BlockEntities,
  ) {
    if !input.pick_block || self.game_mode == GameMode::Spectator {
      return;
    }
    let Some(hit) = hit else {
      return;
    };
    let c = self.content;
    let state = w
      .block(hit.pos)
      .expect("the hit cell lies in a loaded chunk");
    let block = match c.blocks.kind_of(state) {
      BlockKind::WallBanner(dye) => c.blocks.id(BlockKind::Banner(dye)),
      _ => c.blocks.block_of(state),
    };
    let Some(item) = c.items.block_item(block) else {
      return;
    };
    let arms = match blocks.get(hit.pos) {
      Some(BlockEntity::Banner(arms)) => Some(*arms),
      _ => None,
    };
    let same = |s: &ItemStack| s.item == item && s.arms == arms;
    if self.inventory.hand(Hand::Main).is_some_and(same) {
      return;
    }
    if self.inventory.select_where(same) {
      self.cancel_item_change();
    } else if self.abilities.infinite_materials {
      let max = c.items.def(item).max_stack;
      let mut stack = ItemStack::new(item, max, c);
      if let Some(arms) = arms {
        stack = stack.with_arms(arms, c);
      }
      let before = self.inventory.hand_mut(Hand::Main).replace(stack);
      if let Some(pearl) = before.filter(|s| s.is_super_pearl(c)) {
        let rest = self.inventory.insert(pearl, c);
        assert!(rest.is_none(), "its own slot is free while it is held");
      }
      self.cancel_item_change();
    }
  }

  /// Starts the first-person swing of `hand` (R216). The attack cooldown
  /// is left as it is.
  pub(crate) fn start_swing(&mut self, hand: Hand) {
    self.swing_hand = hand;
    self.ticks_since_hand_swing = 0;
  }

  /// Starts an eating, drinking or blocking use of a held item, when one
  /// allows it. The main hand is asked first, then the off hand (R503),
  /// so food or a shield in the off hand is used when the main hand has
  /// no use to begin. A shield waits while it is down for a blow (R650).
  fn begin_item_use(&mut self) {
    for hand in [Hand::Main, Hand::Off] {
      if let Some(state) = self.startable_use(hand) {
        if state.kind != ItemUse::Block || !self.guard.rests() {
          self.using = Some(state);
        }
        return;
      }
    }
  }

  /// How many arrows a bow can take from the inventory: plain and tipped
  /// ones, since all arrows share the arrow tag (L2604; R548). Until R548
  /// a bow took plain arrows only.
  fn arrows(&self) -> u32 {
    let items = &self.content.items;
    self.inventory.count(items.id(ItemKind::Arrow))
      + self.inventory.count(items.id(ItemKind::TippedArrow))
  }

  /// Looses the arrow of a drawn bow when the button is let go (Spec
  /// 6.6.1; R553). A draw too short to fire only ends. The shot costs the
  /// bow one durability and takes one arrow, which Infinity and Creative
  /// save (L4857). A bow that has left the hand fires nothing.
  ///
  /// The arrow is the first one in slot order, plain or tipped
  /// (`arrow_slot`; R548). A tipped arrow leaves as `TippedArrowShot` with
  /// its potion, and Infinity does not save it, since Infinity saves
  /// ordinary arrows only (L4857, L4765).
  fn release_bow(&mut self, rng: &mut Rng, events: &mut Vec<PlayerEvent>) {
    let Some(using) = self.using else {
      return;
    };
    if using.kind != ItemUse::DrawBow {
      return;
    }
    self.using = None;
    // One who turned spectator during the draw shoots nothing (L4177;
    // R548).
    if self.game_mode == GameMode::Spectator {
      return;
    }
    let Some(power) = BowShot::power_of(using.ticks) else {
      return;
    };
    let creative = self.abilities.infinite_materials;
    let Some(bow) = self.inventory.hand(using.hand) else {
      return;
    };
    if bow.item != using.item || !(creative || self.arrows() > 0) {
      return;
    }
    let level = |e: Enchantment| bow.level_of(e);
    let tip = self.nocked_tip();
    let spends =
      !creative && (tip.is_some() || level(Enchantment::Infinity) == 0);
    let shot = BowShot {
      pos: self.eye_pos(),
      velocity: self.look() * BowShot::speed_of(power),
      critical: power >= 1.0,
      power: level(Enchantment::Power),
      punch: level(Enchantment::Punch),
      flame: level(Enchantment::Flame) > 0,
      pickup: spends,
    };
    let c = self.content;
    if !creative {
      let slot = self.inventory.hand_mut(using.hand);
      let bow = slot.as_mut().expect("the bow was just read");
      if bow.wear(1, c, rng) {
        *slot = None;
      }
    }
    if spends {
      self.spend_arrow();
    }
    events.push(match tip {
      Some(arrow) => PlayerEvent::TippedArrowShot { shot, arrow },
      None => PlayerEvent::ArrowShot { shot },
    });
  }

  /// The eating, drinking, blocking or bow use that the item in `hand` can
  /// begin now, or None: food only while hunger is below the maximum or
  /// the food is always edible (Spec 9.3.5), a shield unless an axe has put
  /// it out of use (L2546; R650), milk always, and a potion when it holds
  /// one.
  fn startable_use(&self, hand: Hand) -> Option<ItemUseState> {
    let stack = self.inventory.hand(hand)?;
    let def = stack.def(self.content);
    let startable = match def.use_kind {
      ItemUse::Eat => def.food.as_ref().is_some_and(|f| {
        f.always_edible || self.food.level < MAX_FOOD_LEVEL
      }),
      ItemUse::Block => self.guard.cooldown() == 0,
      ItemUse::DrinkPotion => stack.potion.is_some(),
      ItemUse::DrinkMilk => true,
      // A bow needs an arrow somewhere in the inventory, or Creative
      // (L2601; R553). A spectator uses no items (L4177; R548).
      ItemUse::DrawBow => {
        self.game_mode != GameMode::Spectator
          && (self.abilities.infinite_materials || self.arrows() > 0)
      }
      _ => false,
    };
    startable.then_some(ItemUseState {
      hand,
      item: stack.item,
      ticks: 0,
      kind: def.use_kind,
    })
  }

  /// Ends an eating, drinking, or blocking use; other uses are left as
  /// they are. APPROX: releasing the button cancels a drink as it does
  /// a meal, since the spec gives no rule for cancelling one.
  fn end_item_use(&mut self) {
    let ends = self.using.is_some_and(|u| {
      matches!(
        u.kind,
        ItemUse::Eat
          | ItemUse::Block
          | ItemUse::DrinkPotion
          | ItemUse::DrinkMilk
      )
    });
    if ends {
      self.using = None;
    }
  }

  /// Finishes the meal in hand once its eating time has run: hunger and
  /// saturation rise, the food's effects roll (Spec 9.3.5), and one item
  /// is used up from the hand that holds the meal (R503).
  ///
  /// A Suspicious Stew also gives every effect that it holds, at level I
  /// and for its full time (suspicious stew document, 7; R596). They start
  /// in this tick and act from the next one on, so the food of the meal
  /// comes before the first tick of Saturation (its test 4). What is
  /// active already follows `ActiveEffects::add` (7.1). A Honey Bottle
  /// removes Poison (L2693). A stew or soup leaves a Bowl, and a Honey
  /// Bottle a Glass Bottle (L2390; R572).
  fn finish_meal(
    &mut self,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    let Some(using) = self.using else {
      return;
    };
    if using.kind != ItemUse::Eat {
      return;
    }
    let c = self.content;
    let food = c
      .items
      .def(using.item)
      .food
      .as_ref()
      .expect("an eaten item carries food data");
    if using.ticks < food.eat_ticks {
      return;
    }
    self.food.eat(food.nutrition, food.saturation_modifier);
    for fx in food.effects {
      if let Some(e) = EffectInstance::from_food(fx, ctx.rng) {
        self.take_meal_effect(e);
      }
    }
    let eaten = self.inventory.hand(using.hand);
    let eaten = eaten.expect("the eaten item is in its hand");
    for (effect, ticks) in eaten.stew_effects.clone() {
      self.take_meal_effect(EffectInstance::timed(effect, 0, ticks));
    }
    if food.clears_poison {
      self.effects.remove(StatusEffect::Poison);
    }
    let slot = self.inventory.hand_mut(using.hand);
    let stack = slot.as_mut().expect("the eaten item is in its hand");
    if stack.count > 1 {
      stack.count -= 1;
    } else {
      *slot = None;
    }
    if let Some(kind) = food.remainder {
      self.leave_remainder(using.hand, kind, events);
    }
    self.using = None;
    events.push(PlayerEvent::Ate);
  }

  /// Adds an effect that a meal gives, a stew's flower included.
  ///
  /// Absorption gives its points when it starts (L4934), so no other food
  /// gives lost ones back (R572). APPROX: an apple eaten while the effect
  /// still runs starts it again.
  fn take_meal_effect(&mut self, e: EffectInstance) {
    if e.effect == StatusEffect::Absorption {
      let level = f32::from(e.amplifier) + 1.0;
      self.absorption = self.absorption.max(ABSORPTION_PER_LEVEL * level);
    }
    self.effects.add(e);
  }

  /// Puts what an eaten item leaves, one item of `kind`, into `hand` when
  /// the meal emptied it (L2390; R572). When more of the food is left
  /// there, it goes into the inventory, and what does not fit falls at the
  /// feet (APPROX: the spec says only that the item turns into it).
  fn leave_remainder(
    &mut self,
    hand: Hand,
    kind: ItemKind,
    events: &mut Vec<PlayerEvent>,
  ) {
    let c = self.content;
    let left = ItemStack::of(kind, 1, c);
    let slot = self.inventory.hand_mut(hand);
    if slot.is_none() {
      *slot = Some(left);
      return;
    }
    if let Some(rest) = self.inventory.insert(left, c) {
      events.push(PlayerEvent::ItemsSpilled {
        pos: self.body.pos,
        stacks: vec![rest],
      });
    }
  }

  /// Finishes the potion in hand once its drinking time has run (Spec
  /// 6.8.2): its effects apply, and the stack becomes a Glass Bottle
  /// (Spec 6.8.4). Potions stack to 1, so the bottle takes the slot.
  /// A use whose potion is no longer held ends with no effect.
  ///
  /// Milk takes as long. It removes every effect, a withering with them,
  /// and leaves a Bucket in its slot (L2692, L4905; R597).
  ///
  /// APPROX: every Potion item drinks, the effect-less bottles included,
  /// since Spec 6.8.2 names no exception.
  fn finish_drink(&mut self, ctx: &mut PlayerTickContext<'_>) {
    let Some(using) = self.using else {
      return;
    };
    let drinks =
      matches!(using.kind, ItemUse::DrinkPotion | ItemUse::DrinkMilk);
    if !drinks || using.ticks < DRINK_TICKS {
      return;
    }
    self.using = None;
    if using.kind == ItemUse::DrinkMilk {
      self.effects.clear();
      let bucket = ItemStack::of(ItemKind::Bucket, 1, self.content);
      *self.inventory.hand_mut(using.hand) = Some(bucket);
      return;
    }
    let Some(stack) = self.inventory.hand(using.hand) else {
      return;
    };
    if stack.potion.is_none() {
      return;
    }
    let effects = stack.potion_effects();
    self.drink_effects(&effects, ctx.world, ctx.rng);
    let bottle = ItemStack::of(ItemKind::GlassBottle, 1, self.content);
    *self.inventory.hand_mut(using.hand) = Some(bottle);
  }

  /// Applies each effect of a drunk potion: its type's effects and any
  /// custom ones (potion spec, Forms: drinking; R547). A timed effect
  /// joins the active ones by the merge rule of "Effect application", and
  /// an instant effect acts once at strength 1.
  fn drink_effects(
    &mut self,
    effects: &[PotionEffect],
    w: &mut World,
    rng: &mut Rng,
  ) {
    for fx in effects {
      self.apply_dose(Dose::drunk(fx), w, rng);
    }
  }

  /// Applies one dose of a potion effect to the player (potion spec,
  /// Forms and Effect application; R547). A timed dose joins the active
  /// effects by the merge rule (`ActiveEffects::add`). An instant dose
  /// acts once at its strength. A timed dose of an instant effect, which
  /// is how a tipped arrow delivers one, also acts once, at strength 1.
  ///
  /// The splash potion, the lingering cloud and the tipped arrow call this
  /// through the entity store with `Dose::splash`, `Dose::cloud` and
  /// `Dose::arrow` (R548).
  pub fn apply_dose(&mut self, dose: Dose, w: &mut World, rng: &mut Rng) {
    match dose {
      Dose::Timed {
        effect,
        amplifier,
        ticks,
      } => {
        if effect.is_instant() {
          self.apply_instant_at(effect, amplifier, 1.0, w, rng);
        } else {
          self.effects.add(EffectInstance::timed(effect, amplifier, ticks));
        }
      }
      Dose::Instant {
        effect,
        amplifier,
        strength,
      } => self.apply_instant_at(effect, amplifier, strength, w, rng),
    }
  }

  /// Applies an instant effect once at `strength`, from 0 to 1 (Spec
  /// 10.9.2): Instant Health heals 4 per doubling of the level and
  /// Instant Damage hurts as magic by 6 per doubling, and the points are
  /// `floor(strength x amount + 0.5)` (older description,
  /// 10.12.1; potion spec, Effect application: strength 1 drunk, the
  /// proximity for a splash, 0.5 from a cloud). A strength of 1 gives the
  /// whole amount.
  ///
  /// # Panics
  ///
  /// When `effect` is not an instant effect.
  fn apply_instant_at(
    &mut self,
    effect: StatusEffect,
    amplifier: u8,
    strength: f64,
    w: &mut World,
    rng: &mut Rng,
  ) {
    match effect {
      StatusEffect::InstantHealth => {
        let base = instant_amount(INSTANT_HEALTH_BASE, amplifier);
        self.heal(instant_share(base, strength));
      }
      StatusEffect::InstantDamage => {
        let base = instant_amount(INSTANT_DAMAGE_BASE, amplifier);
        let src = DamageSource::new(DamageType::Magic);
        self.hurt(&src, instant_share(base, strength), w, rng);
      }
      other => panic!("{other:?} is not an instant effect"),
    }
  }

  /// Fall damage on landing (Spec 9.5): the distance over the safe
  /// distance, times the landing block's factor and the player's
  /// multiplier, rounded down. Flying players, fall-immune bodies, and
  /// a landing in lava take none (APPROX: spec 5.2.6 and 9.5 name only
  /// water). Nor does a landing on ground that is not loaded, which is
  /// solid to a body (R27) but has no block to read (APPROX, R572).
  ///
  /// Returns the points of a landing that is to be heard: one that hurt,
  /// and in the End, where no fall hurts, one that would have (APPROX, our
  /// own: he comes down as hard there; R626). With the game rule of fall
  /// damage off a landing is silent there, as it is everywhere.
  fn apply_fall(
    &mut self,
    travel: &TravelOutcome,
    w: &mut World,
    rng: &mut Rng,
  ) -> Option<f32> {
    let distance = travel.landed?;
    if self.abilities.may_fly || self.body.params.fall_immune {
      return None;
    }
    // APPROX: lava stops fall damage, as the user decided. Spec 5.2.6 and
    // 9.5 name only water.
    if self.body.in_lava {
      return None;
    }
    let state = travel.landed_on?;
    let c = self.content;
    let factor = c.blocks.def(c.blocks.block_of(state)).fall_damage_factor;
    // Jump Boost raises the safe fall distance by 1 per level (Spec 9.5).
    let safe = SAFE_FALL_DISTANCE + self.effects.safe_fall_bonus();
    let points = (distance - safe)
      * f64::from(factor)
      * PLAYER_FALL_MULTIPLIER
      + FALL_POINT_SLACK;
    let points = points.floor();
    if points < 1.0 {
      return None;
    }
    let src = DamageSource::new(DamageType::Fall);
    let outcome = self.hurt(&src, points as f32, w, rng);
    let spared = w.rules.fall_damage && !w.dimension.falls_hurt;
    let heard = outcome.dealt > 0.0 || spared;
    heard.then_some(points as f32)
  }

  /// Air and drowning for this tick (Spec 9.4). Water breathing and
  /// creative invulnerability keep the air up, and so does the dream, whose
  /// water one can breathe (APPROX, R616).
  fn apply_air(&mut self, w: &mut World, rng: &mut Rng) {
    // Water Breathing is not in the v1 catalog (R79); invulnerability
    // is the only grant of his own.
    let breathes = self.abilities.invulnerable || w.dimension.dream;
    if let Some(damage) = self.body.tick_air(breathes) {
      let src = DamageSource::new(DamageType::Drown);
      self.hurt(&src, damage, w, rng);
    }
  }

  /// The harm of a head inside of a solid block for this tick (Spec 9.4;
  /// R661). It is asked for in every tick, and the ticks after a hit in
  /// which no other one of its size counts make it half a heart every half
  /// second. Whoever is invulnerable is spared by `hurt`.
  fn apply_wall(&mut self, w: &mut World, rng: &mut Rng) {
    if self.body.is_head_in_wall(w) {
      let src = DamageSource::new(DamageType::InWall);
      self.hurt(&src, WALL_DAMAGE, w, rng);
    }
  }

  /// Heat for this tick: fire, lava, and burning (clean-room spec
  /// sections 3 to 6; Spec 5.2.5, 5.5.4).
  ///
  /// The order within a tick: the fire contact count moves; the burn
  /// timer falls by one; contact sets it (lava on every tick, fire once
  /// the contact has lasted 20 ticks); water, rain, and powder snow put
  /// it out unless lava touches the body; the contact hits land, lava
  /// first; and the burning hit lands only outside fire and lava, where
  /// it adds nothing (clean-room spec section 5, (V)). Water and rain
  /// clear the burning (L2058). APPROX: fire re-sets the timer on every
  /// tick after the 20th, not only on the 20th, because H6 needs the
  /// full 8 seconds after stepping out. (V): the exact tick of each
  /// burn hit follows from this order, settled by H4 counted tick by
  /// tick. APPROX: no water cauldron is checked, as the cauldron has no
  /// water form in this build (R245).
  fn apply_heat(&mut self, w: &mut World, rng: &mut Rng) {
    self.fire_contact = if self.body.in_fire {
      self.fire_contact.saturating_add(1)
    } else {
      0
    };
    let contact = self.body.in_lava || self.body.in_fire;
    if self.body.fire_ticks > 0 {
      self.body.fire_ticks -= 1;
    }
    if self.body.in_lava {
      self.body.fire_ticks = self.burn_ticks(LAVA_FIRE_TICKS);
    } else if self.fire_contact >= FIRE_CONTACT_TICKS {
      self.body.fire_ticks = self.burn_ticks(FIRE_BURN_TICKS);
    }
    if !self.body.in_lava && self.puts_out_burning(w) {
      self.body.fire_ticks = 0;
    }
    if self.body.in_lava {
      let src = DamageSource::new(DamageType::Lava);
      self.hurt(&src, LAVA_DAMAGE, w, rng);
    }
    if self.body.in_fire {
      let src = DamageSource::new(DamageType::InFire);
      self.hurt(&src, FIRE_CONTACT_DAMAGE, w, rng);
    }
    let burn_point = self.body.fire_ticks > 0
      && self.body.fire_ticks % BURN_PERIOD == 0;
    if burn_point && !contact {
      let src = DamageSource::new(DamageType::OnFire);
      self.hurt(&src, BURN_DAMAGE, w, rng);
    }
  }

  /// The harm of the void for this tick: `VOID_DAMAGE` points as soon as
  /// the feet are in it, and again every `VOID_PERIOD` ticks (L70, L4581;
  /// R602). It passes by the invulnerable ability, so it kills in Creative
  /// and as a spectator too (L3972).
  fn apply_void(&mut self, w: &mut World, rng: &mut Rng) {
    if !w.in_void(self.body.pos) {
      self.void_ticks = 0;
      return;
    }
    if self.void_ticks.is_multiple_of(VOID_PERIOD) {
      let src = DamageSource::new(DamageType::OutOfWorld);
      self.hurt(&src, VOID_DAMAGE, w, rng);
    }
    self.void_ticks = self.void_ticks.saturating_add(1);
  }

  /// The burn timer that a contact of `base` ticks sets, shortened by
  /// 15 percent per level of the best Fire Protection piece worn
  /// (clean-room spec section 6, (V)). APPROX: the cut applies to the
  /// lava and fire timers alike, as the spec names only "the burn timer",
  /// and the result is rounded down to whole ticks.
  fn burn_ticks(&self, base: i32) -> i32 {
    let level = i32::from(self.best_fire_protection());
    base * (100 - FIRE_PROTECTION_BURN_CUT * level) / 100
  }

  /// The highest Fire Protection level on a worn armour piece, or 0 when
  /// none is worn. A piece counts only in its own slot (L2553).
  fn best_fire_protection(&self) -> u8 {
    let c = self.content;
    let mut best = 0_u8;
    for piece in ArmorPiece::ALL {
      let slot = EquipmentSlot::for_piece(piece);
      let Some(stack) = self.inventory.equipment(slot) else {
        continue;
      };
      let Some((worn, _)) = stack.def(c).armor else {
        continue;
      };
      if worn != piece {
        continue;
      }
      for &(e, level) in &stack.enchants {
        if e == Enchantment::FireProtection {
          best = best.max(level);
        }
      }
    }
    best
  }

  /// Whether water, rain, or powder snow touches the player now
  /// (clean-room spec section 5). The caller checks lava.
  fn puts_out_burning(&self, w: &World) -> bool {
    let pos = BlockPos::containing(self.body.pos);
    self.body.in_water || self.body.in_powder_snow || w.is_raining_at(pos)
  }

  /// The hit one swing at `t` makes at `strength` (Spec 10.3.2 steps
  /// 1 to 6), or `None` when the swing does nothing.
  ///
  /// Present: the Sharpness, Smite, Bane of Arthropods, Knockback and
  /// Sweeping Edge enchantments of the held weapon (R335, R671). Absent:
  /// the other weapon enchantments (R335 gaps) and the mace smash (SHOULD,
  /// R26).
  ///
  /// A sword sweeps when he stands on the ground and does not sprint, with
  /// at least `SWEEP_STRENGTH` of its recharge (the playtest of 28 December
  /// 2026, 19). The sweep does 1 point, and with Sweeping Edge the share
  /// level / (level + 1) of the damage of the sword on top. What Sharpness
  /// adds to the blow comes on top of that.
  fn melee_hit(&self, t: EntityTarget, strength: f32) -> Option<MeleeHit> {
    let tool = self.held_tool();
    // `ToolDef::attack_damage` is the damage the item adds, which already
    // holds the bonus of its material (Spec 6.3.2 to 6.3.4: an iron sword
    // adds 5, which is 3 plus the iron bonus 2). Adding the bonus again
    // counted it twice: an iron sword did 8 and not the 6 of Spec 10.3.4
    // (R530).
    let weapon = tool.map_or(0.0, |w| w.attack_damage);
    // Strength adds and Weakness takes away from the attack damage
    // attribute (Spec 10.3.1 step 1). APPROX: the attribute stops at 0.
    let attribute = BARE_HAND_DAMAGE + weapon + self.effects.attack_bonus();
    let base = attribute.max(0.0);
    let held = self.inventory.hand(Hand::Main);
    let level = |e: Enchantment| held.map_or(0, |s| s.level_of(e));
    // The Sharpness points are added after the critical multiplier, so
    // they are kept apart from the base (L4703 to L4707).
    let sharpness =
      Enchantment::sharpness_points(level(Enchantment::Sharpness));
    if base <= 0.0 && sharpness <= 0.0 {
      return None;
    }
    let scaled = base * (0.2 + 0.8 * strength * strength);
    let critical = strength > CRIT_STRENGTH
      && self.body.fall_distance > 0.0
      && !self.body.on_ground
      && !self.body.in_water
      && !self.sprinting
      && !self.is_blind()
      && t.living;
    let crit_base = if critical {
      scaled * CRIT_MULTIPLIER
    } else {
      scaled
    };
    let damage = crit_base + sharpness * strength;
    let sprint_hit = self.sprinting && strength > CRIT_STRENGTH;
    // The push is (attribute plus the level) / 2 (L4741), plus the
    // sprint bonus. APPROX: the attribute is taken as 0 (no item value).
    let push = Enchantment::knockback_push(level(Enchantment::Knockback));
    let knockback = push
      + if sprint_hit { SPRINT_KNOCKBACK } else { 0.0 };
    let disables_shield = tool.is_some_and(|t| t.kind.disables_shield());
    let sweeps = tool.is_some_and(|t| t.kind == ToolKind::Sword)
      && strength >= SWEEP_STRENGTH
      && self.body.on_ground
      && !self.sprinting;
    let edge = f32::from(level(Enchantment::SweepingEdge));
    let share = edge / (edge + 1.0);
    let sweep = SWEEP_DAMAGE + scaled * share + sharpness * strength;
    Some(MeleeHit {
      source: DamageSource::new(DamageType::PlayerAttack)
        .by(EntityId::PLAYER, true),
      damage,
      knockback,
      critical,
      sprint_hit,
      disables_shield,
      strength,
      smite: level(Enchantment::Smite),
      bane: level(Enchantment::BaneOfArthropods),
      looting: level(Enchantment::Looting),
      sweep: sweeps.then_some(sweep),
    })
  }

  /// Wears the held tool by its attack wear, and clears it when it
  /// breaks.
  fn wear_held_weapon(&mut self, rng: &mut Rng) {
    let Some(tool) = self.held_tool() else {
      return;
    };
    let c = self.content;
    let slot = self.inventory.hand_mut(Hand::Main);
    let stack = slot.as_mut().expect("a held tool is in the main hand");
    let broken = stack.wear(tool.wear_per_attack, c, rng);
    if broken {
      *slot = None;
    }
  }

  /// Ends a swing or item change: the use stops and the cooldown
  /// restarts (L4698). A shield in the off hand stays up, since what has
  /// changed is in the other hand (APPROX, R650).
  fn cancel_item_change(&mut self) {
    self.using = self
      .using
      .filter(|u| u.kind == ItemUse::Block && u.hand == Hand::Off);
    self.ticks_since_swing = 0;
  }

  /// The share of its cooldown that an item of `kind` still has to wait
  /// out, from 1 right after its use to 0 when it can be used again: the
  /// Ender Pearl, a super one too (R694), the Wind Charge, and every Shield
  /// once an axe has struck one (L2386). Any other item waits for nothing.
  /// The veil over the icons follows it (L5563; R650).
  pub fn cooldown_share(&self, kind: ItemKind) -> f32 {
    let (left, whole) = match kind {
      ItemKind::Shield => (self.guard.cooldown(), SHIELD_COOLDOWN_TICKS),
      ItemKind::EnderPearl | ItemKind::SuperEnderPearl => {
        (self.pearl_cooldown, PEARL_COOLDOWN_TICKS)
      }
      ItemKind::WindCharge => {
        (self.wind_cooldown, WIND_CHARGE_COOLDOWN_TICKS)
      }
      _ => return 0.0,
    };
    left as f32 / whole as f32
  }

  /// Emits the death event once, with the drops and experience (Spec
  /// 9.9.1). Spectators drop nothing, and a kept inventory drops
  /// nothing (L4137), except what the open screen held and the inventory
  /// has no room for (R572). The Super Ender Pearl never drops and is never
  /// destroyed, whatever the rule says (R693).
  fn report_death(&mut self, w: &World, events: &mut Vec<PlayerEvent>) {
    if self.death_reported {
      return;
    }
    self.death_reported = true;
    // The use and the break under way end with the death, or their sounds
    // would repeat for as long as the death screen is up (R572).
    self.using = None;
    self.mining = None;
    self.last_death = Some(BlockPos::containing(self.body.pos));
    let keep = w.rules.keep_inventory;
    let spectator = self.game_mode == GameMode::Spectator;
    // R572: the open screen ends with the death. What it holds (the
    // cursor stack, the grid and the station inputs) goes back into the
    // inventory and shares its fate below; `loose` is what does not fit.
    // The session then closes the emptied menu. APPROX: Spec 9.9.1 names
    // the inventory contents only, not what a screen holds.
    let loose = match self.menu.as_mut() {
      Some(menu) => menu.close(&mut self.inventory, w.content()),
      None => Vec::new(),
    };
    let (drops, xp) = if spectator || keep {
      (loose, 0)
    } else {
      // Spec 9.9.1: a stack with the Curse of Vanishing is destroyed
      // instead of dropped when the keep-inventory rule is off. So is the
      // gear of a kit of the stronghold, which bears it (R666).
      // The Super Ender Pearl stays where it lies (R693).
      let mut all = self.inventory.take_drops(w.content());
      all.extend(loose);
      all.retain(|stack| !stack.vanishes_on_death());
      (all, self.experience.death_drop())
    };
    if !keep {
      self.experience.level = 0;
      self.experience.progress = 0.0;
    }
    let message = self.death_message();
    events.push(PlayerEvent::Died { message, drops, xp });
  }

  /// The death text of the last hit, with the victim named.
  ///
  /// # Panics
  ///
  /// When no hit was recorded, which cannot happen since only a hit
  /// kills the player.
  fn death_message(&self) -> String {
    let kind = self
      .last_hurt
      .expect("a dead player was hurt before it died");
    kind.death_message().replace("{victim}", VICTIM_NAME)
  }
}

/// Whether `events` tell of a block placed from a hand (R562). Only the
/// placing of a block item emits `BlockPlaced` (`held_rule` in
/// interaction.rs), so no other use on a block or with an item counts.
fn placed_block(events: &[PlayerEvent]) -> bool {
  events
    .iter()
    .any(|event| matches!(event, PlayerEvent::BlockPlaced { .. }))
}

/// The damage after the difficulty rule of Spec 10.2.1 step 2.
fn difficulty_scaled(src: &DamageSource, amount: f32, d: Difficulty) -> f32 {
  let amount = amount.max(0.0);
  if !src.scales_with_difficulty() {
    return amount;
  }
  match d {
    Difficulty::Peaceful => 0.0,
    Difficulty::Easy => amount.min(amount / 2.0 + 1.0),
    Difficulty::Normal => amount,
    Difficulty::Hard => amount * HARD_DAMAGE_FACTOR,
  }
}

/// Whether a game rule switches the damage of `kind` off for the player:
/// drowning, falling, fire or freezing (L3972, L4655; R572). A crash on
/// wings follows no rule, since the spec names falling only.
///
/// In the dream nothing hurts but the kill command (R616).
///
/// The End switches falling off as well (R626), and with it the harm of an
/// ender pearl, which the spec counts as "fall damage on arrival" (L3843).
fn ruled_out(kind: DamageType, w: &World) -> bool {
  if w.dimension.dream {
    return kind != DamageType::GenericKill;
  }
  let rules = &w.rules;
  match kind {
    DamageType::Drown => !rules.drowning_damage,
    DamageType::Fall => !rules.fall_damage || !w.dimension.falls_hurt,
    DamageType::Freeze => !rules.freeze_damage,
    _ => kind.is_fire() && !rules.fire_damage,
  }
}

/// A visible effect that lasts a fixed number of ticks.
fn timed_effect(
  effect: StatusEffect,
  amplifier: u8,
  ticks: u32,
) -> EffectInstance {
  EffectInstance::timed(effect, amplifier, ticks)
}

/// The points an instant effect moves at an amplifier: its base, doubled
/// per amplifier (Spec 10.9.2).
fn instant_amount(base: f32, amplifier: u8) -> f32 {
  base * 2_f32.powi(i32::from(amplifier))
}

/// The points of an instant effect of `base` at `strength`:
/// `floor(strength x base + 0.5)` (R547).
fn instant_share(base: f32, strength: f64) -> f32 {
  (strength * f64::from(base) + 0.5).floor() as f32
}

/// The center of the cell at `pos`, at its floor height: the feet
/// position of a sleeper lying there (Spec 9.8.2).
fn bed_center(pos: BlockPos) -> Vec3 {
  Vec3::new(
    f64::from(pos.x) + 0.5,
    f64::from(pos.y),
    f64::from(pos.z) + 0.5,
  )
}

/// The unit box of the cell at `pos`.
fn cell_box(pos: BlockPos) -> Aabb {
  let min = Vec3::new(f64::from(pos.x), f64::from(pos.y), f64::from(pos.z));
  Aabb::new(min, min + Vec3::new(1.0, 1.0, 1.0))
}

/// Sets the `Occupied` property of the bed head at `pos` (Spec 9.8.2).
///
/// # Panics
///
/// When the chunk of `pos` is not loaded, or the block there lacks the
/// property.
fn set_occupied(w: &mut World, pos: BlockPos, occupied: bool) {
  let c = w.content();
  let state = w
    .block(pos)
    .expect("the bed's chunk is loaded while its player sleeps");
  let next =
    c.blocks
      .with_value(state, PropertyKey::Occupied, u8::from(occupied));
  w.set_block(pos, next, SetBlockFlags::DEFAULT)
    .expect("the bed's chunk is loaded while its player sleeps");
}

/// The dimension whose rules `w` has, or `None` for a world made with
/// rules of its own.
fn dimension_of(w: &World) -> Option<DimensionId> {
  DimensionId::ALL
    .into_iter()
    .find(|d| d.dimension_type() == w.dimension)
}

/// The feet position of a respawn at `point` in `w`, which is the
/// dimension of the point: beside its bed or its charged anchor.
fn point_feet(w: &World, point: RespawnPoint) -> Option<Vec3> {
  match point.kind {
    RespawnKind::Bed => bed_feet(w, point),
    RespawnKind::Anchor => anchor_feet(w, point.pos),
  }
}

/// The feet position beside the bed of `point`, or `None` when the bed
/// is gone or has no standing spot next to it (Spec 9.9.3 step 1).
///
/// # Panics
///
/// When the bed's chunk is not loaded.
fn bed_feet(w: &World, point: RespawnPoint) -> Option<Vec3> {
  let state = w
    .block(point.pos)
    .expect("the respawn bed's chunk is loaded before respawn");
  let c = w.content();
  let kind = c.blocks.def(c.blocks.block_of(state)).kind;
  if !matches!(kind, BlockKind::Bed(_)) {
    return None;
  }
  Direction::HORIZONTAL
    .iter()
    .find_map(|d| stand_spot(w, point.pos.offset(*d)))
}

/// Where the player stands when a dream has led him back to `point` in
/// `w`, or `None` when its bed or its anchor is gone
/// (docs/aether_design.md, 7; APPROX, R618).
///
/// It is the spot that a respawn has, else the nearest free standing place
/// within `WAKING_REACH`, else the top of the block. Lava and fire do not
/// collide, so `stand_spot` takes a place in them for a free one: a place
/// that hurts does not count (`is_harmless`). Only the top of the block has
/// nothing after it and counts in any case. An anchor is asked for no
/// charge and none is spent, since nobody died.
///
/// # Panics
///
/// When `w` is not the dimension of the point, or the chunk of its block is
/// not loaded.
pub fn waking_spot(w: &World, point: RespawnPoint) -> Option<Vec3> {
  assert_eq!(
    dimension_of(w),
    Some(point.dimension),
    "he wakes in the dimension of the bed that he picked"
  );
  let at = point.pos;
  let state = w
    .block(at)
    .expect("the land round a home is loaded before he wakes there");
  let kind = w.content().blocks.kind_of(state);
  let (stands, top, over) = match point.kind {
    RespawnKind::Bed => (matches!(kind, BlockKind::Bed(_)), BED_TOP, None),
    RespawnKind::Anchor => (
      kind == BlockKind::RespawnAnchor,
      1.0,
      Some(at.offset(Direction::Up)),
    ),
  };
  if !stands {
    return None;
  }
  let free = |cell: BlockPos| {
    stand_spot(w, cell).filter(|feet| is_harmless(w, *feet))
  };
  let on_top = bed_center(at) + Vec3::new(0.0, top, 0.0);
  Direction::HORIZONTAL
    .iter()
    .map(|side| at.offset(*side))
    .chain(over)
    .chain(cells_round(at))
    .find_map(free)
    .or(Some(on_top))
}

/// The cells within `WAKING_REACH` of `at`, the nearest first.
fn cells_round(at: BlockPos) -> Vec<BlockPos> {
  let (out, up) = WAKING_REACH;
  let mut offsets: Vec<(i32, i32, i32)> = (-up..=up)
    .flat_map(|dy| (-out..=out).map(move |dx| (dx, dy)))
    .flat_map(|(dx, dy)| (-out..=out).map(move |dz| (dx, dy, dz)))
    .collect();
  offsets.sort_by_key(|&(dx, dy, dz)| {
    (dx * dx + dy * dy + dz * dz, dy.abs(), dx, dy, dz)
  });
  offsets
    .into_iter()
    .map(|(dx, dy, dz)| at.add(dx, dy, dz))
    .collect()
}

/// Whether one who stands with his feet at `feet` neither touches nor
/// stands on a block that hurts (docs/aether_design.md, 7; APPROX, R618).
fn is_harmless(w: &World, feet: Vec3) -> bool {
  let kind_at = |cell: BlockPos| {
    w.block(cell).map(|state| w.content().blocks.kind_of(state))
  };
  let (width, height, _) = Pose::Standing.size();
  let body = Aabb::of_body(feet, width, height);
  let low = BlockPos::containing(body.min);
  let high = BlockPos::containing(body.max);
  let column = |y: i32| {
    (low.z..=high.z).any(|z| {
      (low.x..=high.x).any(|x| {
        matches!(
          kind_at(BlockPos::new(x, y, z)),
          Some(
            BlockKind::Lava
              | BlockKind::Fire
              | BlockKind::Campfire
              | BlockKind::SoulCampfire
              | BlockKind::Cactus
              | BlockKind::SweetBerryBush
          )
        )
      })
    })
  };
  let floor = BlockPos::containing(feet - Vec3::new(0.0, 0.1, 0.0));
  let burns = matches!(
    kind_at(floor),
    Some(
      BlockKind::MagmaBlock
        | BlockKind::Campfire
        | BlockKind::SoulCampfire
        | BlockKind::Cactus
    )
  );
  !burns && !(low.y..=high.y).any(column)
}

/// The feet position of a standing spot in `cell`, or `None`: the
/// player's box must be free and the cell below must be solid.
pub(crate) fn stand_spot(w: &World, cell: BlockPos) -> Option<Vec3> {
  let feet = Vec3::new(
    f64::from(cell.x) + 0.5,
    f64::from(cell.y),
    f64::from(cell.z) + 0.5,
  );
  let (width, height, _) = Pose::Standing.size();
  let half = width / 2.0;
  let body = Aabb::of_body(feet, width, height);
  let floor = Aabb::new(
    Vec3::new(feet.x - half, feet.y - 0.1, feet.z - half),
    Vec3::new(feet.x + half, feet.y, feet.z + half),
  );
  if w.collisions(floor).is_empty() || !w.collisions(body).is_empty() {
    return None;
  }
  Some(feet)
}

/// A standing spot near the heightmap top of column (`x`, `z`), or
/// `None`. The scan covers two blocks either side of the top, so it
/// holds for either heightmap convention.
///
/// # Panics
///
/// When the column is not loaded.
fn column_spot(w: &World, x: i32, z: i32) -> Option<Vec3> {
  let top = w
    .height(HeightmapKind::MotionBlocking, x, z)
    .expect("the spawn area is loaded before respawn");
  (top - 2..=top + 2)
    .rev()
    .find_map(|y| stand_spot(w, BlockPos::new(x, y, z)))
}

/// The nearest safe spot to the world spawn within the respawn radius,
/// nearest first, then by x and z (Spec 9.9.3 step 3).
///
/// # Panics
///
/// When no safe spot lies in the radius, or the area is not loaded.
fn world_spawn_feet(w: &World) -> Vec3 {
  world_spawn_spot(w).expect("a safe spot lies within the respawn radius")
}

/// The feet position of the nearest safe spot to the world spawn within
/// the respawn radius, nearest first, then by x and z, or `None` when no
/// safe spot lies in it (Spec 9.9.3 step 3 (L4155)). A return from the
/// End with no respawn point asks it too (R572).
///
/// # Panics
///
/// When the area within the radius is not loaded.
pub fn world_spawn_spot(w: &World) -> Option<Vec3> {
  let spawn = w.spawn;
  let r = RESPAWN_RADIUS;
  let mut offsets: Vec<(i32, i32)> = (-r..=r)
    .flat_map(|dx| (-r..=r).map(move |dz| (dx, dz)))
    .filter(|&(dx, dz)| dx * dx + dz * dz <= r * r)
    .collect();
  offsets.sort_by_key(|&(dx, dz)| (dx * dx + dz * dz, dx, dz));
  offsets
    .into_iter()
    .find_map(|(dx, dz)| column_spot(w, spawn.x + dx, spawn.z + dz))
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_items::{
    ArmorStats, BlockEntities, BlockEntity, ClickAction, Container, Hand,
    ItemStack, Menu, PlayerInventory, SlotRef,
  };

  use super::{
    instant_amount, timed_effect, Player, DRINK_TICKS, INSTANT_DAMAGE_BASE,
    INSTANT_HEALTH_BASE, PEARL_LAUNCH_SPEED, USE_SLOW_FACTOR,
    WAKE_UP_TICKS, WIND_CHARGE_COOLDOWN_TICKS,
  };
  use crate::game_mode::GameMode;
  use crate::travel_outcome::TravelOutcome;
  use crate::{
    BowShot, EntityTarget, PlayerEvent, PlayerInput, PlayerTickContext, Pose,
    SleepState,
  };
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, BlockStateId, Content,
    DamageSource, DamageType, Dose, Enchantment, ItemKind, PotionBase,
    PotionEffect, PotionTier, PotionType, PropertyKey, RockKind,
    StatusEffect, ThrownKind, ToolKind, ToolMaterial,
  };
  use haiku_core::{
    Aabb, BlockPos, ChunkPos, Direction, DimensionHeights, EntityId, Rng,
    Vec3,
  };
  use haiku_world::{BlockHit, Chunk, SetBlockFlags, World};

  fn player(mode: GameMode) -> Player {
    Player::new(Vec3::ZERO, mode, Content::get())
  }

  #[test]
  fn new_player_starts_at_full_health() {
    let p = player(GameMode::Survival);
    assert_eq!(p.health, 20.0);
    assert_eq!(p.max_health(), 20.0);
    assert!(!p.dead);
  }

  #[test]
  fn heal_stops_at_the_maximum() {
    let mut p = player(GameMode::Survival);
    p.health = 15.0;
    p.heal(10.0);
    assert_eq!(p.health, 20.0);
  }

  #[test]
  #[should_panic(expected = "non-negative")]
  fn heal_refuses_a_negative_amount() {
    let mut p = player(GameMode::Survival);
    p.heal(-1.0);
  }

  #[test]
  fn bare_hands_reach_full_strength_after_five_ticks() {
    let mut p = player(GameMode::Survival);
    p.ticks_since_swing = 4;
    assert!(p.attack_strength(0.0) < 1.0);
    p.ticks_since_swing = 5;
    assert_eq!(p.attack_strength(0.0), 1.0);
  }

  #[test]
  fn r678_haste_shortens_the_rest_between_two_attacks() {
    // L4698: a sword takes 12.5 ticks and an axe at 0.8 takes 25. L4915:
    // the attack speed grows by a tenth for each level.
    let content = Content::get();
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Stone);
    let holder = |held: Option<ItemKind>, level: u8| {
      let mut p = player(GameMode::Survival);
      *p.inventory.hand_mut(Hand::Main) =
        held.map(|kind| ItemStack::of(kind, 1, content));
      if level > 0 {
        p.effects.add(timed_effect(StatusEffect::Haste, level - 1, 200));
      }
      p
    };
    let cases: [(Option<ItemKind>, u8, f32); 7] = [
      (None, 0, 5.0),
      (None, 10, 2.5),
      (Some(sword), 0, 12.5),
      (Some(sword), 1, 12.5 / 1.1),
      (Some(sword), 2, 12.5 / 1.2),
      (Some(axe), 0, 25.0),
      (Some(axe), 5, 25.0 / 1.5),
    ];
    for (held, level, ticks) in cases {
      let got = holder(held, level).attack_delay();
      assert!((got - ticks).abs() < 1e-3, "{held:?}, Haste {level}: {got}");
    }
    // The strength of a blow goes by it.
    for (level, full) in [(0, false), (1, false), (2, true)] {
      let mut p = holder(Some(sword), level);
      p.ticks_since_swing = 11;
      assert_eq!(p.attack_strength(0.0) >= 1.0, full, "Haste {level}");
    }
  }

  /// One item of `kind` with Mending that lacks `damage` durability
  /// (R676).
  fn r676_item(kind: ItemKind, damage: u16) -> Option<ItemStack> {
    let c = Content::get();
    let mending = vec![(Enchantment::Mending, 1)];
    let mut stack = ItemStack::of(kind, 1, c).with_enchants(mending, c);
    stack.damage = damage;
    Some(stack)
  }

  /// The durability that the item in `slot` of `p` lacks (R676).
  fn r676_damage(p: &Player, slot: usize) -> u16 {
    p.inventory.slot(slot).expect("an item is in the slot").damage
  }

  #[test]
  fn r676_an_orb_mends_before_it_teaches() {
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let mut rng = Rng::new(3);
    let mut p = player(GameMode::Survival);
    *p.inventory.slot_mut(0) = r676_item(pick, 20);
    // 7 points give 14 back, then 3 of 7 give the last 6, then none.
    for (damage, total) in [(6, 0), (0, 4), (0, 11)] {
      p.collect_orb(7, &mut rng);
      assert_eq!((r676_damage(&p, 0), p.experience.total), (damage, total));
    }
    // Nothing is mended without the enchantment.
    let plain = p.inventory.slot_mut(0).as_mut().expect("the pickaxe");
    plain.enchants.clear();
    plain.damage = 20;
    p.collect_orb(7, &mut rng);
    assert_eq!((r676_damage(&p, 0), p.experience.total), (20, 18));
  }

  #[test]
  fn r676_mending_works_in_both_hands_and_in_the_armour_slots_alone() {
    let armour = PlayerInventory::ARMOR.start;
    let iron = |piece| ItemKind::Armor(piece, ArmorMaterial::Iron);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let cases = [
      (4, sword, true),
      (PlayerInventory::OFFHAND, ItemKind::Shield, true),
      (armour, iron(ArmorPiece::Helmet), true),
      (armour + 1, ItemKind::Elytra, true),
      (armour + 2, iron(ArmorPiece::Leggings), true),
      (armour + 3, iron(ArmorPiece::Boots), true),
      // The rest of the hotbar and the main slots do not count.
      (3, sword, false),
      (20, sword, false),
    ];
    let mut rng = Rng::new(3);
    for (slot, kind, mends) in cases {
      let mut p = player(GameMode::Survival);
      p.inventory.selected = 4;
      *p.inventory.slot_mut(slot) = r676_item(kind, 10);
      p.collect_orb(3, &mut rng);
      let want = if mends { (4, 0) } else { (10, 3) };
      let got = (r676_damage(&p, slot), p.experience.total);
      assert_eq!(got, want, "{kind:?} in slot {slot}");
    }
  }

  #[test]
  fn r676_each_orb_mends_one_item_at_random_and_never_a_whole_one() {
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let boots = ItemKind::Armor(ArmorPiece::Boots, ArmorMaterial::Iron);
    let (off, feet) =
      (PlayerInventory::OFFHAND, PlayerInventory::ARMOR.start + 3);
    let mut p = player(GameMode::Survival);
    *p.inventory.slot_mut(0) = r676_item(sword, 200);
    *p.inventory.slot_mut(off) = r676_item(ItemKind::Shield, 200);
    *p.inventory.slot_mut(feet) = r676_item(boots, 0);
    let mut rng = Rng::new(3);
    for _ in 0..60 {
      p.collect_orb(1, &mut rng);
    }
    let (one, other) = (r676_damage(&p, 0), r676_damage(&p, off));
    assert!(one < 200 && other < 200, "both had a turn: {one}, {other}");
    assert_eq!(one + other, 400 - 120, "2 for each of the 60 points");
    assert_eq!(p.experience.total, 0, "nothing was left over");
    // What one item leaves goes to the bar and not to the next item.
    for (slot, kind) in [(0, sword), (off, ItemKind::Shield)] {
      *p.inventory.slot_mut(slot) = r676_item(kind, 2);
    }
    p.collect_orb(5, &mut rng);
    assert_eq!(r676_damage(&p, 0) + r676_damage(&p, off), 2);
    assert_eq!(p.experience.total, 4);
    // The one that is whole now is not picked again.
    p.collect_orb(5, &mut rng);
    assert_eq!(r676_damage(&p, 0) + r676_damage(&p, off), 0);
    assert_eq!(p.experience.total, 8);
    // With nothing to mend an orb draws nothing.
    let (mut used, mut fresh) = (Rng::new(5), Rng::new(5));
    p.collect_orb(5, &mut used);
    assert_eq!(p.experience.total, 13);
    assert_eq!(used.next_u64(), fresh.next_u64());
  }

  #[test]
  fn creative_entity_reach_is_five() {
    let survival = player(GameMode::Survival);
    let creative = player(GameMode::Creative);
    assert_eq!(survival.entity_reach(), 3.0);
    assert_eq!(creative.entity_reach(), 5.0);
    assert_eq!(creative.block_reach(), 4.5);
  }

  #[test]
  fn set_game_mode_remembers_the_previous_mode() {
    let mut p = player(GameMode::Survival);
    p.set_game_mode(GameMode::Spectator);
    assert_eq!(p.previous_game_mode, Some(GameMode::Survival));
    assert!(p.abilities.flying);
    assert!(p.abilities.invulnerable);
  }

  #[test]
  fn a_held_ender_pearl_is_thrown_once_per_cooldown() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let pearl_kind = haiku_content::ItemKind::EnderPearl;
    let pearl = content.items.id(pearl_kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(pearl_kind, 2, content));
    let mut events = Vec::new();
    assert!(player.try_throw_pearl(Hand::Main, &mut events));
    assert!(
      !player.try_throw_pearl(Hand::Main, &mut events),
      "the cooldown holds"
    );
    assert_eq!(events.len(), 1);
    assert!(matches!(events[0], PlayerEvent::PearlThrown { .. }));
    assert_eq!(player.inventory.count(pearl), 1);
  }

  #[test]
  fn r367_a_held_wind_charge_is_thrown_once_per_cooldown() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let kind = haiku_content::ItemKind::WindCharge;
    let wind = content.items.id(kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 3, content));
    let mut events = Vec::new();
    assert!(player.try_throw_item(true, &mut events));
    let again = player.try_throw_item(true, &mut events);
    assert!(!again, "the cooldown holds");
    assert_eq!(player.wind_cooldown, WIND_CHARGE_COOLDOWN_TICKS);
    assert_eq!(events.len(), 1);
    let thrown = matches!(
      events[0],
      PlayerEvent::Thrown { kind: ThrownKind::WindCharge, .. }
    );
    assert!(thrown, "the event names the wind charge");
    assert_eq!(player.inventory.count(wind), 2, "one is used up");
  }

  #[test]
  fn r536_a_held_eye_is_thrown_in_the_overworld_and_used_up() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let kind = haiku_content::ItemKind::EyeOfEnder;
    let eye = content.items.id(kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 2, content));
    let mut events = Vec::new();
    assert!(player.try_throw_item(true, &mut events));
    assert!(matches!(
      events[0],
      PlayerEvent::Thrown { kind: ThrownKind::EyeOfEnder, .. }
    ));
    assert_eq!(player.inventory.count(eye), 1, "one eye leaves the hand");
  }

  #[test]
  fn r536_a_held_eye_is_not_thrown_in_another_dimension() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let kind = haiku_content::ItemKind::EyeOfEnder;
    let eye = content.items.id(kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 2, content));
    let mut events = Vec::new();
    assert!(!player.try_throw_item(false, &mut events));
    assert!(events.is_empty());
    assert_eq!(player.inventory.count(eye), 2, "both eyes stay");
  }

  #[test]
  fn r367_a_held_snowball_has_no_cooldown() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let kind = haiku_content::ItemKind::Snowball;
    let snow = content.items.id(kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 2, content));
    let mut events = Vec::new();
    assert!(player.try_throw_item(true, &mut events));
    assert!(player.try_throw_item(true, &mut events), "no cooldown");
    assert_eq!(events.len(), 2);
    assert_eq!(player.inventory.count(snow), 0, "both are used up");
  }

  #[test]
  fn r663_a_throw_takes_the_movement_of_the_thrower_along() {
    let mut p = player(GameMode::Survival);
    let still = p.look() * PEARL_LAUNCH_SPEED;
    assert_eq!(p.throw_velocity(), still);
    p.body.pos = Vec3::new(0.28, 0.42, -0.1);
    let more = p.throw_velocity() - still;
    assert!((more - Vec3::new(0.28, 0.42, -0.1)).length() < 1e-9);
    // On the ground, as on a step up, the height does not count.
    p.body.on_ground = true;
    let more = p.throw_velocity() - still;
    assert!((more - Vec3::new(0.28, 0.0, -0.1)).length() < 1e-9);
    // Each of the throws has it.
    let c = Content::get();
    let thrown = |p: &mut Player, kind: ItemKind| {
      *p.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(kind, 1, c));
      let mut events = Vec::new();
      let flew = p.try_throw_pearl(Hand::Main, &mut events)
        || p.try_throw_item(true, &mut events);
      assert!(flew, "{kind:?}");
      match events.remove(0) {
        PlayerEvent::PearlThrown { velocity, .. }
        | PlayerEvent::Thrown { velocity, .. } => velocity,
        other => panic!("{other:?} is no throw"),
      }
    };
    let want = p.throw_velocity();
    for kind in [ItemKind::EnderPearl, ItemKind::Snowball, ItemKind::Egg] {
      assert_eq!(thrown(&mut p, kind), want, "{kind:?}");
    }
  }

  #[test]
  fn r216_a_new_player_is_not_swinging() {
    let p = player(GameMode::Survival);
    assert_eq!(p.ticks_since_hand_swing, u32::MAX);
  }

  #[test]
  fn r216_a_thrown_pearl_swings_the_main_hand_but_keeps_the_cooldown() {
    let content = Content::get();
    let mut p =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let pearl = haiku_content::ItemKind::EnderPearl;
    let stack = ItemStack::of(pearl, 1, content);
    *p.inventory.hand_mut(Hand::Main) = Some(stack);
    p.ticks_since_swing = 30;
    p.swing_hand = Hand::Off;
    assert!(p.try_throw_pearl(Hand::Main, &mut Vec::new()));
    assert_eq!(p.swing_hand, Hand::Main);
    assert_eq!(p.ticks_since_hand_swing, 0);
    assert_eq!(p.ticks_since_swing, 30, "the attack cooldown is kept");
  }

  #[test]
  fn r216_an_item_change_restarts_the_cooldown_without_a_swing() {
    let mut p = player(GameMode::Survival);
    p.ticks_since_swing = 30;
    p.ticks_since_hand_swing = 40;
    p.cancel_item_change();
    assert_eq!(p.ticks_since_swing, 0);
    assert_eq!(p.ticks_since_hand_swing, 40, "the hand does not swing");
  }

  #[test]
  fn r247_a_survival_shulker_break_keeps_the_contents_on_the_item() {
    let content = Content::get();
    let mut w = World::new(0, Rng::new(0), content);
    let chunk = ChunkPos::new(0, 0);
    w.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let pos = BlockPos::new(0, 10, 0);
    let state = content.blocks.default_state(BlockKind::ShulkerBox);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the box lies in a loaded chunk");
    let mut slots = vec![None; 27];
    slots[7] = Some(ItemStack::of(ItemKind::Bone, 9, content));
    let mut blocks = BlockEntities::new();
    let chest = Container::from_slots(slots.clone());
    blocks.insert(pos, BlockEntity::Chest(chest));
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut p = player(GameMode::Survival);
    let mut events = Vec::new();
    p.break_block(pos, true, &mut ctx, &mut events);
    assert_eq!(events.len(), 1, "one break is announced");
    let PlayerEvent::BlockBroken { drops, .. } = &events[0] else {
      panic!("the break emits BlockBroken");
    };
    let shulker = content.items.id(ItemKind::Block(BlockKind::ShulkerBox));
    assert_eq!(drops.len(), 1, "the box is the only stack");
    assert_eq!(drops[0].item, shulker);
    assert_eq!(drops[0].contents, Some(slots));
    assert!(blocks.get(pos).is_none(), "the entity left with the break");
  }

  #[test]
  fn r453_the_block_broken_event_carries_its_kind() {
    let content = Content::get();
    let mut w = World::new(0, Rng::new(0), content);
    let chunk = ChunkPos::new(0, 0);
    w.insert_chunk(Chunk::new(chunk, DimensionHeights::OVERWORLD));
    let pos = BlockPos::new(0, 10, 0);
    let stone = BlockKind::Rock(RockKind::Stone);
    let state = content.blocks.default_state(stone);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the stone lies in a loaded chunk");
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut p = player(GameMode::Survival);
    let mut events = Vec::new();
    p.break_block(pos, true, &mut ctx, &mut events);
    assert_eq!(events.len(), 1, "one break is announced");
    let PlayerEvent::BlockBroken { kind, .. } = &events[0] else {
      panic!("the break emits BlockBroken");
    };
    assert_eq!(*kind, stone);
  }

  /// What breaking `block` with `held` in the main hand leaves: the drops
  /// and the experience.
  fn r675_broken(
    block: BlockKind,
    held: Option<ItemStack>,
  ) -> (Vec<(ItemKind, u8)>, u32) {
    let content = Content::get();
    let pos = BlockPos::new(0, 10, 0);
    let mut w = r363_world();
    let state = content.blocks.default_state(block);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the block lies in a loaded chunk");
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut p = player(GameMode::Survival);
    *p.inventory.hand_mut(Hand::Main) = held;
    let mut events = Vec::new();
    p.break_block(pos, true, &mut ctx, &mut events);
    let Some(PlayerEvent::BlockBroken { drops, xp, .. }) = events.first()
    else {
      panic!("the break emits BlockBroken");
    };
    let drops = drops
      .iter()
      .map(|s| (s.def(content).kind, s.count))
      .collect();
    (drops, *xp)
  }

  #[test]
  fn r675_silk_touch_on_the_held_tool_lifts_the_block_whole() {
    let c = Content::get();
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let silk = vec![(Enchantment::SilkTouch, 1)];
    let held = ItemStack::of(pick, 1, c).with_enchants(silk, c);
    let diamond = BlockKind::Ore(haiku_content::OreKind::Diamond);
    for block in [diamond, BlockKind::Bookshelf, BlockKind::Glass] {
      let whole = (vec![(ItemKind::Block(block), 1)], 0);
      assert_eq!(r675_broken(block, Some(held.clone())), whole);
    }
    let (drops, xp) =
      r675_broken(diamond, Some(ItemStack::of(pick, 1, c)));
    assert_eq!(drops, [(ItemKind::Diamond, 1)], "a plain pickaxe");
    assert!((3..=7).contains(&xp), "L1632");
  }

  #[test]
  fn r675_a_book_in_the_hand_stores_silk_touch_and_does_not_use_it() {
    let c = Content::get();
    let silk = vec![(Enchantment::SilkTouch, 1)];
    let book = ItemStack::of(ItemKind::EnchantedBook, 1, c);
    let held = Some(book.with_enchants(silk, c));
    let (drops, _) = r675_broken(BlockKind::Bookshelf, held);
    assert_eq!(drops, [(ItemKind::Book, 3)]);
  }

  #[test]
  fn r675_a_tool_cracks_a_decorated_pot_and_a_hand_does_not() {
    let c = Content::get();
    let pot = BlockKind::DecoratedPot;
    let whole = [(ItemKind::Block(pot), 1)];
    assert_eq!(r675_broken(pot, None).0, whole, "a hand (L2758)");
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    assert_eq!(r675_broken(pot, Some(stick)).0, whole, "no tool");
    let axe = ItemKind::Tool(ToolKind::Axe, ToolMaterial::Iron);
    let axe = ItemStack::of(axe, 1, c);
    let parts = [(ItemKind::Brick, 4)];
    assert_eq!(r675_broken(pot, Some(axe.clone())).0, parts, "L2758");
    let silk = vec![(Enchantment::SilkTouch, 1)];
    let silken = axe.with_enchants(silk, c);
    assert_eq!(r675_broken(pot, Some(silken)).0, whole, "L4852");
  }

  #[test]
  fn r675_fortune_on_the_held_tool_reaches_the_drops() {
    let c = Content::get();
    let shovel = ItemKind::Tool(ToolKind::Shovel, ToolMaterial::Iron);
    let three = vec![(Enchantment::Fortune, 3)];
    let held = ItemStack::of(shovel, 1, c).with_enchants(three, c);
    let (drops, _) = r675_broken(BlockKind::Gravel, Some(held));
    assert_eq!(drops, [(ItemKind::Flint, 1)], "always at level 3 (L1609)");
  }

  /// A world with one empty loaded chunk, for the hunger tests.
  fn r363_world() -> World {
    let mut w = World::new(0, Rng::new(0), Content::get());
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    w
  }

  /// Exhaustion after one `accrue_travel` over `metres` of travel.
  fn r363_travel(p: &mut Player, metres: f64) -> f32 {
    p.body.pos = Vec3::new(metres, 0.0, 0.0);
    p.accrue_travel(Vec3::ZERO);
    p.food.exhaustion
  }

  #[test]
  fn r363_walking_one_metre_accrues_less_than_sprinting_one() {
    let mut walk = player(GameMode::Survival);
    walk.body.on_ground = true;
    let walked = r363_travel(&mut walk, 1.0);
    let mut run = player(GameMode::Survival);
    run.body.on_ground = true;
    run.sprinting = true;
    let sprinted = r363_travel(&mut run, 1.0);
    assert!((walked - 0.01).abs() < 1e-4, "walking 0.01 per metre");
    assert!((sprinted - 0.1).abs() < 1e-4, "sprinting 0.1 per metre");
    assert!(walked < sprinted);
  }

  #[test]
  fn r363_air_sneak_flight_and_tiny_moves_add_no_walking_hunger() {
    let mut air = player(GameMode::Survival);
    air.body.on_ground = false;
    assert_eq!(r363_travel(&mut air, 1.0), 0.0, "airborne");
    let mut sneak = player(GameMode::Survival);
    sneak.body.on_ground = true;
    sneak.sneaking = true;
    assert_eq!(r363_travel(&mut sneak, 1.0), 0.0, "sneaking");
    let mut fly = player(GameMode::Survival);
    fly.body.on_ground = true;
    fly.abilities.flying = true;
    assert_eq!(r363_travel(&mut fly, 1.0), 0.0, "flying");
    let mut spec = player(GameMode::Spectator);
    spec.body.on_ground = true;
    assert_eq!(r363_travel(&mut spec, 1.0), 0.0, "spectator");
    let mut tiny = player(GameMode::Survival);
    tiny.body.on_ground = true;
    assert_eq!(r363_travel(&mut tiny, 0.004), 0.0, "under a centimetre");
  }

  #[test]
  fn r363_a_jump_accrues_and_a_sprint_jump_accrues_more() {
    let mut w = r363_world();
    let input = crate::player_input::PlayerInput {
      jump: true,
      ..crate::player_input::PlayerInput::default()
    };
    let mut plain = player(GameMode::Survival);
    plain.body.on_ground = true;
    plain.apply_movement(&input, &mut w);
    assert!((plain.food.exhaustion - 0.05).abs() < 1e-4, "a jump is 0.05");
    let mut sprint = player(GameMode::Survival);
    sprint.body.on_ground = true;
    sprint.sprinting = true;
    sprint.apply_movement(&input, &mut w);
    assert!((sprint.food.exhaustion - 0.2).abs() < 1e-4, "a sprint jump");
  }

  #[test]
  fn r363_a_block_break_accrues_five_thousandths() {
    let content = Content::get();
    let mut w = r363_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = content.blocks.default_state(BlockKind::ShulkerBox);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the box lies in a loaded chunk");
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut p = player(GameMode::Survival);
    let mut events = Vec::new();
    p.break_block(pos, true, &mut ctx, &mut events);
    assert_eq!(events.len(), 1, "the break is announced");
    assert!((p.food.exhaustion - 0.005).abs() < 1e-6, "0.005 per block");
  }

  #[test]
  fn r363_a_natural_heal_step_accrues_six_exhaustion() {
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    p.health = 18.0;
    p.food.level = 18;
    p.food.saturation = 0.0;
    for _ in 0..80 {
      p.apply_food(&mut w, &mut rng);
    }
    assert_eq!(p.health, 19.0, "one heal step in 80 ticks");
    assert!((p.food.exhaustion - 6.0).abs() < 1e-4, "6 per heal");
  }

  #[test]
  fn r363_taking_damage_accrues_no_hunger() {
    let mut w = r363_world();
    let mut p = player(GameMode::Survival);
    let src = DamageSource::new(DamageType::PlayerAttack);
    p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert!(p.health < 20.0, "the hit lands");
    assert_eq!(p.food.exhaustion, 0.0, "damage adds no exhaustion");
  }

  /// Puts one leather piece with `e` at `level` in each armour slot.
  fn wear_all(p: &mut Player, c: &Content, e: Enchantment, level: u8) {
    for (i, piece) in ArmorPiece::ALL.into_iter().enumerate() {
      let kind = ItemKind::Armor(piece, ArmorMaterial::Leather);
      let stack =
        ItemStack::of(kind, 1, c).with_enchants(vec![(e, level)], c);
      *p.inventory.slot_mut(PlayerInventory::ARMOR.start + i) = Some(stack);
    }
  }

  /// A reach target one block in front of a new player.
  fn target() -> EntityTarget {
    EntityTarget {
      id: EntityId(9),
      point: Vec3::ZERO,
      distance: 1.0,
      aabb: Aabb::new(Vec3::ZERO, Vec3::new(1.0, 2.0, 1.0)),
      living: true,
    }
  }

  #[test]
  fn r335_protection_takes_its_points_off_generic_damage() {
    // [L4783], [L4682]: four Protection IV pieces give 16 points. Generic
    // damage skips armor, so 10 points leave 10 times 9/25, i.e. 3.6.
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let mut p = player(GameMode::Survival);
    wear_all(&mut p, c, Enchantment::Protection, 4);
    let src = DamageSource::new(DamageType::Generic);
    let out = p.hurt(&src, 10.0, &mut w, &mut Rng::new(0));
    assert!((out.dealt - 3.6).abs() < 1e-4, "got {}", out.dealt);
  }

  #[test]
  fn r335_fire_protection_caps_at_twenty_points_after_the_armor() {
    // [L4682]: four Fire Protection IV pieces give 32 against fire, held
    // to 20, so the damage left by armor is multiplied by 1 - 20/25.
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let mut p = player(GameMode::Survival);
    wear_all(&mut p, c, Enchantment::FireProtection, 4);
    let armored = ArmorStats::of(&p.inventory, c).reduce(10.0);
    let src = DamageSource::new(DamageType::InFire);
    let out = p.hurt(&src, 10.0, &mut w, &mut Rng::new(0));
    let want = armored * 0.2;
    assert!((out.dealt - want).abs() < 1e-4, "got {}", out.dealt);
  }

  #[test]
  fn r335_a_type_that_bypasses_invulnerability_is_not_protected() {
    // [L4682]: Out of World bypasses invulnerability, so protection never
    // reduces it.
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    let mut p = player(GameMode::Survival);
    wear_all(&mut p, c, Enchantment::Protection, 4);
    let src = DamageSource::new(DamageType::OutOfWorld);
    let out = p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert_eq!(out.dealt, 4.0);
  }

  #[test]
  fn r335_sharpness_adds_its_points_after_the_strength_scale() {
    // [L4703]: a wooden sword is 4 at full strength. Sharpness V adds 3
    // (1, 1.5, 2, 2.5, 3). At half strength the base is 4 times
    // (0.2 + 0.8 / 4) = 1.6, and the bonus is 3 times 0.5 = 1.5.
    let c = Content::get();
    let mut p = player(GameMode::Survival);
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Wood);
    let blade = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Sharpness, 5)], c);
    *p.inventory.hand_mut(Hand::Main) = Some(blade);
    let full = p.melee_hit(target(), 1.0).expect("the sword hits");
    assert!((full.damage - 7.0).abs() < 1e-4, "got {}", full.damage);
    let half = p.melee_hit(target(), 0.5).expect("the sword hits");
    assert!((half.damage - 3.1).abs() < 1e-4, "got {}", half.damage);
  }

  #[test]
  fn r530_a_weapon_swing_does_the_total_of_the_spec_table() {
    // Spec 10.3.4 (L4719 ff.): the totals include the bare hand's 1 and
    // the added damage of the item, whose material bonus is already in
    // that figure. The old code added the bonus a second time, so an iron
    // sword did 5 + 2 + 1 = 8 where the document says 6.
    let c = Content::get();
    let cases = [
      (ToolKind::Sword, ToolMaterial::Wood, 4.0),
      (ToolKind::Sword, ToolMaterial::Stone, 5.0),
      (ToolKind::Sword, ToolMaterial::Iron, 6.0),
      (ToolKind::Sword, ToolMaterial::Gold, 4.0),
      (ToolKind::Sword, ToolMaterial::Diamond, 7.0),
      (ToolKind::Sword, ToolMaterial::Netherite, 8.0),
      (ToolKind::Axe, ToolMaterial::Stone, 9.0),
      (ToolKind::Axe, ToolMaterial::Netherite, 10.0),
      (ToolKind::Pickaxe, ToolMaterial::Iron, 4.0),
      (ToolKind::Pickaxe, ToolMaterial::Diamond, 5.0),
      (ToolKind::Shovel, ToolMaterial::Iron, 4.5),
    ];
    for (tool, material, total) in cases {
      let mut p = player(GameMode::Survival);
      let kind = ItemKind::Tool(tool, material);
      *p.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(kind, 1, c));
      let hit = p.melee_hit(target(), 1.0).expect("the swing hits");
      assert!(
        (hit.damage - total).abs() < 1e-4,
        "{tool:?} {material:?}: {} where the spec has {total}",
        hit.damage
      );
    }
    let bare = player(GameMode::Survival);
    let hit = bare.melee_hit(target(), 1.0).expect("a fist hits");
    assert_eq!(hit.damage, 1.0, "the bare hand adds nothing");
    assert_eq!(hit.looting, 0);
  }

  #[test]
  fn r530_the_looting_level_of_the_weapon_rides_the_hit() {
    let c = Content::get();
    let mut p = player(GameMode::Survival);
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let blade = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Looting, 3)], c);
    *p.inventory.hand_mut(Hand::Main) = Some(blade);
    let hit = p.melee_hit(target(), 1.0).expect("the sword hits");
    assert_eq!(hit.looting, 3);
  }

  /// A player on the ground with an iron `tool` in his hand, which has
  /// `enchants`.
  fn armed(tool: ToolKind, enchants: Vec<(Enchantment, u8)>) -> Player {
    let c = Content::get();
    let mut p = player(GameMode::Survival);
    p.body.on_ground = true;
    let kind = ItemKind::Tool(tool, ToolMaterial::Iron);
    let stack = ItemStack::of(kind, 1, c).with_enchants(enchants, c);
    *p.inventory.hand_mut(Hand::Main) = Some(stack);
    p
  }

  /// What the sweep of a blow of `p` at `strength` does.
  fn sweep_of(p: &Player, strength: f32) -> Option<f32> {
    p.melee_hit(target(), strength).expect("it hits").sweep
  }

  #[test]
  fn r671_only_a_sword_sweeps_from_a_firm_stand_and_recharged() {
    let mut p = armed(ToolKind::Sword, Vec::new());
    assert_eq!(sweep_of(&p, 1.0), Some(1.0));
    assert_eq!(sweep_of(&p, 0.85), Some(1.0));
    assert_eq!(sweep_of(&p, 0.8), None, "not recharged");
    p.sprinting = true;
    assert_eq!(sweep_of(&p, 1.0), None, "he sprints");
    p.sprinting = false;
    p.body.on_ground = false;
    assert_eq!(sweep_of(&p, 1.0), None, "he is in the air");
    let axe = armed(ToolKind::Axe, Vec::new());
    assert_eq!(sweep_of(&axe, 1.0), None);
  }

  #[test]
  fn r671_sweeping_edge_adds_its_share_and_sharpness_all_of_it() {
    // An iron sword does 6: half of it, two thirds and three quarters.
    for (level, points) in [(1, 4.0_f32), (2, 5.0), (3, 5.5)] {
      let edge = vec![(Enchantment::SweepingEdge, level)];
      let sweep = sweep_of(&armed(ToolKind::Sword, edge), 1.0);
      let off = sweep.expect("it sweeps") - points;
      assert!(off.abs() < 1e-5, "level {level}: {off}");
    }
    let both =
      vec![(Enchantment::SweepingEdge, 1), (Enchantment::Sharpness, 5)];
    let sweep = sweep_of(&armed(ToolKind::Sword, both), 1.0);
    let sharp = Enchantment::sharpness_points(5);
    let off = sweep.expect("it sweeps") - 4.0 - sharp;
    assert!(off.abs() < 1e-5, "{off}");
  }

  #[test]
  fn r685_the_view_goes_to_bed_from_where_he_stood_and_through_no_wall() {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let kind = BlockKind::Bed(haiku_content::DyeColor::Red);
    let foot = c.blocks.default_state(kind);
    let head = c.blocks.with_value(foot, PropertyKey::BedPart, 1);
    let bed = BlockPos::new(8, 10, 8);
    for walled in [false, true] {
      let mut w = r456_world();
      let mut put = |x: i32, y: i32, z: i32, state: BlockStateId| {
        w.set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
      };
      put(8, 10, 8, head);
      put(8, 10, 9, foot);
      if walled {
        put(7, 10, 8, stone);
        put(7, 11, 8, stone);
      }
      w.clock.set(18_000);
      let mut p = player(GameMode::Survival);
      p.body.pos = Vec3::new(6.4, 10.0, 8.5);
      p.body.yaw = -80.0;
      p.body.pitch = 35.0;
      let stood = p.eye_pos();
      p.start_sleeping(bed, false, &mut w).expect("he may sleep");
      let first = p.bed_view(&w, 0.0).expect("he lies in a bed");
      assert!((first.yaw + 80.0).abs() < 1e-3, "{first:?}");
      assert!((first.pitch - 35.0).abs() < 1e-3, "{first:?}");
      if walled {
        // The way begins on his side of the bed, free of the stone.
        assert!(first.eye.x > 8.0 && first.eye.x < 8.5, "{first:?}");
      } else {
        assert!((first.eye - stood).length() < 1e-9, "{first:?}");
      }
      for _ in 0..60 {
        p.advance_sleep();
      }
      let lying = p.bed_view(&w, 0.5).expect("he still lies there");
      assert_eq!((lying.pitch, lying.roll), (-90.0, 0.0));
      // He gets up before his eyes fell shut, so nothing goes dark.
      p.wake_up(&mut w);
      assert_eq!(p.shut_at_rise(), 0.0);
      assert_eq!(p.bed_view(&w, 0.0), None);
    }
  }

  #[test]
  fn r672_a_sleeper_lies_on_the_mattress_and_gets_up_beside_a_low_bed() {
    let c = Content::get();
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let kind = BlockKind::Bed(haiku_content::DyeColor::Red);
    // A bed faces north by default: its head is north of its foot.
    let foot = c.blocks.default_state(kind);
    let head = c.blocks.with_value(foot, PropertyKey::BedPart, 1);
    let bed = BlockPos::new(8, 10, 8);
    let mattress = Vec3::new(8.5, 10.5625, 8.5);
    // Over the floor there is room for two blocks, and for three.
    for (ceiling, stays) in [(12, false), (13, true)] {
      let mut w = r456_world();
      let mut put = |x: i32, y: i32, z: i32, state: BlockStateId| {
        w.set_block(BlockPos::new(x, y, z), state, SetBlockFlags::RAW)
          .expect("the chunk is loaded");
      };
      for x in 0..16 {
        for z in 0..16 {
          put(x, 9, z, stone);
          put(x, ceiling, z, stone);
        }
      }
      put(8, 10, 8, head);
      put(8, 10, 9, foot);
      w.clock.set(18_000);
      let mut p = player(GameMode::Survival);
      p.body.pos = Vec3::new(6.5, 10.0, 8.5);
      p.start_sleeping(bed, false, &mut w).expect("he may sleep");
      assert_eq!(p.body.pos, mattress);
      assert_eq!(p.bed_yaw(&w), Some(0.0), "his feet are in the south");
      p.wake_up(&mut w);
      assert_eq!(p.bed_yaw(&w), None);
      for _ in 0..WAKE_UP_TICKS {
        p.advance_sleep();
      }
      assert_eq!(p.sleep, SleepState::Awake);
      p.step_down(&w);
      assert_eq!(p.body.pos == mattress, stays, "{:?}", p.body.pos);
      let (width, height, _) = Pose::Standing.size();
      let stands = Aabb::of_body(p.body.pos, width, height);
      assert!(w.collisions(stands).is_empty(), "he stands free");
    }
  }

  #[test]
  fn r661_a_head_in_a_solid_block_is_hurt_every_half_second() {
    let c = Content::get();
    let stone = BlockKind::Rock(RockKind::Stone);
    // The creative player is spared, and glass lets him breathe.
    let glass = BlockKind::Glass;
    for (mode, kind, lost) in [
      (GameMode::Survival, stone, 3.0),
      (GameMode::Creative, stone, 0.0),
      (GameMode::Survival, glass, 0.0),
    ] {
      let mut w = r456_world();
      // His eyes are 1.62 over his feet, in the second cell.
      r456_put(&mut w, 11, c.blocks.default_state(kind));
      let mut p = player(mode);
      p.body.pos = Vec3::new(0.5, 10.0, 0.5);
      let mut rng = Rng::new(1);
      for _ in 0..30 {
        p.damage_window.tick();
        p.apply_wall(&mut w, &mut rng);
      }
      assert_eq!(20.0 - p.health, lost, "{mode:?} in {kind:?}");
    }
  }

  #[test]
  fn r335_knockback_adds_half_a_block_per_level() {
    // [L4741]: the attribute is 0, so the push is the level divided by 2.
    let c = Content::get();
    let mut p = player(GameMode::Survival);
    let kind = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let blade = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::Knockback, 2)], c);
    *p.inventory.hand_mut(Hand::Main) = Some(blade);
    let hit = p.melee_hit(target(), 1.0).expect("the sword hits");
    assert_eq!(hit.knockback, 1.0, "Knockback II pushes 1");
    assert_eq!((hit.smite, hit.bane), (0, 0), "no Smite or Bane");
  }

  /// A world with one loaded chunk, for the look ray tests (R456).
  fn r456_world() -> World {
    let mut w = World::new(0, Rng::new(0), Content::get());
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    w
  }

  /// The state of a water or lava block at `level` (R456).
  fn r456_fluid(kind: BlockKind, level: u8) -> BlockStateId {
    let blocks = &Content::get().blocks;
    let s = blocks.default_state(kind);
    blocks.with_value(s, PropertyKey::Level, level)
  }

  /// Sets the cell at height `y` over the origin to `s` (R456).
  fn r456_put(w: &mut World, y: i32, s: BlockStateId) {
    w.set_block(BlockPos::new(0, y, 0), s, SetBlockFlags::RAW)
      .expect("the column lies in a loaded chunk");
  }

  /// A player whose eye is at `eye_y` over the origin, looking straight
  /// down (R456).
  fn r456_looking_down(eye_y: f64) -> Player {
    let mut p = player(GameMode::Survival);
    p.body.pitch = 90.0;
    let feet = eye_y - p.body.params.eye_height;
    p.body.pos = Vec3::new(0.5, feet, 0.5);
    p
  }

  /// Holds one `kind` in the main hand of `p` (R456).
  fn r456_hold(p: &mut Player, kind: ItemKind) {
    let stack = ItemStack::of(kind, 1, Content::get());
    *p.inventory.hand_mut(Hand::Main) = Some(stack);
  }

  #[test]
  fn r456_an_empty_bucket_looks_through_flowing_water_to_a_lava_source() {
    let mut w = r456_world();
    r456_put(&mut w, 10, r456_fluid(BlockKind::Lava, 0));
    r456_put(&mut w, 11, r456_fluid(BlockKind::Water, 3));
    r456_put(&mut w, 12, r456_fluid(BlockKind::Water, 8));
    let mut p = r456_looking_down(13.5);
    r456_hold(&mut p, ItemKind::Bucket);
    let hit = p.block_hit(&w).expect("the lava source is hit");
    assert_eq!(hit.pos, BlockPos::new(0, 10, 0));
  }

  #[test]
  fn r456_an_empty_bucket_stops_at_a_water_source() {
    let mut w = r456_world();
    r456_put(&mut w, 10, r456_fluid(BlockKind::Lava, 0));
    r456_put(&mut w, 11, r456_fluid(BlockKind::Water, 3));
    r456_put(&mut w, 12, r456_fluid(BlockKind::Water, 0));
    let mut p = r456_looking_down(13.5);
    r456_hold(&mut p, ItemKind::Bucket);
    let hit = p.block_hit(&w).expect("the water source is hit");
    assert_eq!(hit.pos, BlockPos::new(0, 12, 0));
  }

  #[test]
  fn r456_an_empty_bucket_passes_flowing_water_with_no_source_behind() {
    let mut w = r456_world();
    r456_put(&mut w, 11, r456_fluid(BlockKind::Water, 3));
    r456_put(&mut w, 12, r456_fluid(BlockKind::Water, 8));
    let mut p = r456_looking_down(13.5);
    r456_hold(&mut p, ItemKind::Bucket);
    let stone = Content::get()
      .blocks
      .default_state(BlockKind::Rock(RockKind::Stone));
    r456_put(&mut w, 9, stone);
    let hit = p.block_hit(&w).expect("the stone behind is hit");
    assert_eq!(hit.pos, BlockPos::new(0, 9, 0));
    r456_put(&mut w, 9, BlockStateId::AIR);
    assert_eq!(p.block_hit(&w), None, "no solid block, no hit");
  }

  #[test]
  fn r456_a_filled_bucket_still_ignores_fluids() {
    for kind in [ItemKind::WaterBucket, ItemKind::LavaBucket] {
      let mut w = r456_world();
      let stone = Content::get()
        .blocks
        .default_state(BlockKind::Rock(RockKind::Stone));
      r456_put(&mut w, 9, stone);
      r456_put(&mut w, 10, r456_fluid(BlockKind::Lava, 0));
      r456_put(&mut w, 11, r456_fluid(BlockKind::Water, 3));
      r456_put(&mut w, 12, r456_fluid(BlockKind::Water, 0));
      let mut p = r456_looking_down(13.5);
      r456_hold(&mut p, kind);
      let hit = p.block_hit(&w).expect("the stone behind is hit");
      assert_eq!(hit.pos, BlockPos::new(0, 9, 0), "every fluid is passed");
    }
  }

  #[test]
  fn r456_an_empty_bucket_scoops_the_lava_source_through_falling_water() {
    let content = Content::get();
    let mut w = r456_world();
    r456_put(&mut w, 10, r456_fluid(BlockKind::Lava, 0));
    r456_put(&mut w, 11, r456_fluid(BlockKind::Water, 3));
    r456_put(&mut w, 12, r456_fluid(BlockKind::Water, 8));
    let mut p = r456_looking_down(13.5);
    r456_hold(&mut p, ItemKind::Bucket);
    let hit = p.block_hit(&w);
    let input = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut events = Vec::new();
    p.apply_item_use(&input, hit, &mut ctx, &mut events);
    assert!(w.fluid(BlockPos::new(0, 10, 0)).is_none(), "the source");
    let falling = w.fluid(BlockPos::new(0, 12, 0));
    assert!(falling.is_some(), "the falling water stays");
    let lava = content.items.id(ItemKind::LavaBucket);
    assert_eq!(p.inventory.count(lava), 1, "a lava bucket is held");
    let empty = content.items.id(ItemKind::Bucket);
    assert_eq!(p.inventory.count(empty), 0, "the empty bucket is used");
  }

  #[test]
  fn l4823_aqua_affinity_cancels_the_submerged_divisor() {
    let c = Content::get();
    let mut p = player(GameMode::Survival);
    p.body.eyes_in_water = true;
    assert!(p.mining_submerged(), "no helmet: the water penalty (L1446)");
    let kind = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Leather);
    let stack = ItemStack::of(kind, 1, c)
      .with_enchants(vec![(Enchantment::AquaAffinity, 1)], c);
    *p.inventory.slot_mut(PlayerInventory::ARMOR.start) = Some(stack);
    assert!(!p.mining_submerged(), "Aqua Affinity times 5 (L4823)");
    p.body.eyes_in_water = false;
    assert!(!p.mining_submerged(), "dry eyes are never submerged");
  }

  /// Sets the cell at `pos` to `s` (R469).
  fn issue_lava_set(w: &mut World, pos: BlockPos, s: BlockStateId) {
    w.set_block(pos, s, SetBlockFlags::RAW)
      .expect("the column lies in a loaded chunk");
  }

  /// A stone floor over the chunk and a lava pool two cells deep over x
  /// and z 6 to 10, with its surface at y 3. Natural regeneration is off,
  /// so every hit shows in the health (R469).
  fn issue_lava_world() -> World {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    w.insert_chunk(Chunk::new(
      ChunkPos::new(0, 0),
      DimensionHeights::OVERWORLD,
    ));
    w.rules.natural_regeneration = false;
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..16 {
        issue_lava_set(&mut w, BlockPos::new(x, 0, z), stone);
      }
    }
    let lava = r456_fluid(BlockKind::Lava, 0);
    for x in 6..=10 {
      for z in 6..=10 {
        for y in 1..=2 {
          issue_lava_set(&mut w, BlockPos::new(x, y, z), lava);
        }
      }
    }
    w
  }

  /// A player standing on the floor of the lava pool (R469).
  fn issue_lava_pool_player(mode: GameMode) -> Player {
    Player::new(Vec3::new(8.5, 1.0, 8.5), mode, Content::get())
  }

  /// Runs one player tick of `input` in `w` (R469).
  fn issue_lava_tick(p: &mut Player, w: &mut World, input: &PlayerInput) {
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

  #[test]
  fn issue_lava_survival_damage_repeats_every_ten_ticks() {
    // [L1909]: 4 damage in lava. A full hit lands when 10 ticks or fewer
    // of the 20 tick window remain (L4666), so the hits fall 10 ticks
    // apart. The burn does no damage in lava (L2056 to L2057).
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 16.0, "the entry hit lands at once");
    for _ in 0..9 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 16.0, "the window holds the next hit back");
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 12.0, "the second hit lands at tick 11");
    for _ in 0..9 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 12.0, "the window holds the third hit back");
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 8.0, "the third hit lands at tick 21");
    assert!(p.body.fire_ticks > 0, "entering lava set the body alight");
  }

  #[test]
  fn issue_lava_creative_player_takes_no_lava_damage() {
    // [L1909] and [L2057]: creative is invulnerable (Spec 9.2.4), so the
    // lava hit and the burn both fail, while the body still burns.
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Creative);
    let idle = PlayerInput::default();
    for _ in 0..30 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert!(p.body.in_lava, "the player stood in the lava");
    assert_eq!(p.health, 20.0, "creative takes no lava damage");
    assert!(p.body.fire_ticks > 0, "the body still burns");
  }

  #[test]
  fn issue_lava_jump_raises_the_player_out_of_lava() {
    // [L1958] to [L1961]: a held jump lifts the player off the floor of
    // the pool until the feet clear the surface at y 3. The swim-up rate
    // is APPROX (R469). Creative, so that no lava hit ends the climb.
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Creative);
    let jump = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    for _ in 0..200 {
      issue_lava_tick(&mut p, &mut w, &jump);
      if !p.body.in_lava {
        break;
      }
    }
    assert!(!p.body.in_lava, "the held jump never left the lava");
    assert!(p.body.pos.y >= 3.0 - 1e-6, "left at y {}", p.body.pos.y);
  }

  /// The lava world of R469 with its pool made six cells deep and
  /// filled with water: the surface is at y 7 (R525).
  fn r525_water_world() -> World {
    let mut w = issue_lava_world();
    let water = r456_fluid(BlockKind::Water, 0);
    for x in 6..=10 {
      for z in 6..=10 {
        for y in 1..=6 {
          issue_lava_set(&mut w, BlockPos::new(x, y, z), water);
        }
      }
    }
    w
  }

  #[test]
  fn r525_a_held_jump_brings_the_player_to_the_surface() {
    // The owner, 2026-12-04: "holding SPACE should bring you upwards".
    let mut w = r525_water_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let idle = PlayerInput::default();
    for _ in 0..10 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert!(p.body.eyes_in_water, "the player stands under water");
    assert!(p.body.pos.y < 1.01, "idle, the player stays on the floor");
    let jump = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    for _ in 0..100 {
      issue_lava_tick(&mut p, &mut w, &jump);
    }
    assert!(!p.body.eyes_in_water, "the head is above the water");
    assert!(p.body.in_water, "the body floats in the water");
    assert!(p.body.pos.y > 6.0, "feet at y {}", p.body.pos.y);
  }

  #[test]
  fn r525_a_swimming_player_rises_along_an_upward_look() {
    // The owner, 2026-12-04: "swimming whilst aiming upwards should
    // move you upwards". Sprint and forward with the look straight up.
    let mut w = r525_water_world();
    let mut p = issue_lava_pool_player(GameMode::Creative);
    let swim = PlayerInput {
      forward: 1.0,
      sprint: true,
      pitch: -90.0,
      ..PlayerInput::default()
    };
    issue_lava_tick(&mut p, &mut w, &swim);
    issue_lava_tick(&mut p, &mut w, &swim);
    assert_eq!(p.pose, crate::Pose::Swimming, "the swim pose is on");
    for _ in 0..40 {
      issue_lava_tick(&mut p, &mut w, &swim);
    }
    assert!(p.body.pos.y > 5.0, "feet at y {}", p.body.pos.y);
  }

  #[test]
  fn issue_lava_falling_into_lava_takes_no_fall_damage() {
    // APPROX: lava stops fall damage, so the 13 block fall (L4039) costs
    // nothing. Spec 5.2.6 and 9.5 name only water. The run is 20 ticks.
    // Tick 19 starts in the air at y 3.19 and moves the body to y 1.998,
    // under the lava top at y 3. Tick 20 starts in the lava and lands on
    // the floor at y 1, so the body is in the lava for one tick. That
    // tick is the entry hit of 4 (L1909). The next hit would come 10
    // ticks later (L4666), which the run never reaches. Health 16.
    let mut w = issue_lava_world();
    let mut p = Player::new(
      Vec3::new(8.5, 14.0, 8.5),
      GameMode::Survival,
      Content::get(),
    );
    let idle = PlayerInput::default();
    for _ in 0..100 {
      issue_lava_tick(&mut p, &mut w, &idle);
      if p.body.on_ground {
        break;
      }
    }
    assert!(p.body.on_ground, "the fall never landed");
    assert!(p.body.in_lava, "the landing is in the lava");
    assert_eq!(p.health, 16.0, "one lava hit and no fall damage");
  }

  #[test]
  fn issue_lava_fire_resistance_falling_into_lava_takes_no_damage() {
    // APPROX: lava stops fall damage (spec 5.2.6 and 9.5 name only
    // water). Fire Resistance also blocks the lava hit, which is a fire
    // type (L1909), so the landing in the lava costs nothing.
    let mut w = issue_lava_world();
    let mut p = Player::new(
      Vec3::new(8.5, 14.0, 8.5),
      GameMode::Survival,
      Content::get(),
    );
    p.effects
      .add(timed_effect(StatusEffect::FireResistance, 0, 10_000));
    let idle = PlayerInput::default();
    for _ in 0..100 {
      issue_lava_tick(&mut p, &mut w, &idle);
      if p.body.on_ground {
        break;
      }
    }
    assert!(p.body.on_ground, "the fall never landed");
    assert!(p.body.in_lava, "the landing is in the lava");
    assert_eq!(p.health, 20.0, "Fire Resistance blocks the lava hit");
  }

  #[test]
  fn issue_lava_short_drop_into_lava_takes_only_lava_damage() {
    // [L4039]: a fall of 2.5 blocks is inside the 3 block safe distance,
    // so the landing costs nothing. Every point lost is a lava hit of 4
    // (L1909). Sinking through the lava takes longer than the window, so
    // the hits repeat every 10 ticks (L4666).
    let mut w = issue_lava_world();
    let mut p = Player::new(
      Vec3::new(8.5, 3.5, 8.5),
      GameMode::Survival,
      Content::get(),
    );
    let idle = PlayerInput::default();
    let mut hits = Vec::new();
    let mut last = p.health;
    for tick in 0..100 {
      issue_lava_tick(&mut p, &mut w, &idle);
      if p.health < last {
        hits.push(tick);
      }
      last = p.health;
      if p.body.on_ground {
        break;
      }
    }
    assert!(p.body.on_ground, "the drop never landed");
    assert!(p.body.in_lava, "the landing is in the lava");
    assert!(!hits.is_empty(), "the lava entry hurts");
    assert_eq!(p.health, 20.0 - 4.0 * hits.len() as f32, "only lava hits");
    assert!(
      hits.windows(2).all(|pair| pair[1] - pair[0] == 10),
      "the hits fall 10 ticks apart: {:?}",
      hits
    );
  }

  #[test]
  fn issue_lava_burning_player_takes_fire_damage_out_of_lava() {
    // [L2057], clean-room spec section 5: the counter falls by one each
    // tick, and a point is taken where it reaches a multiple of 20. So a
    // counter of 300 first reaches 280, after 20 ticks. (The old test
    // expected a point at once, which section 7 (H4) rules out.)
    let mut w = issue_lava_world();
    let mut p = Player::new(
      Vec3::new(2.5, 1.0, 2.5),
      GameMode::Survival,
      Content::get(),
    );
    p.body.fire_ticks = 300;
    let idle = PlayerInput::default();
    for _ in 0..19 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 20.0, "no point before the counter reaches 280");
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 19.0, "the first point lands at counter 280");
    assert_eq!(p.body.fire_ticks, 280, "the counter drops by one a tick");
    for _ in 0..19 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 19.0, "no point between the multiples of 20");
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 18.0, "the next point lands at counter 260");
    assert_eq!(p.body.fire_ticks, 260);
  }

  // Hunger depletion (R470). A new player has 5 saturation [L3979], and
  // each drain step takes 4 exhaustion and removes one point of
  // saturation, or of hunger once saturation is 0 [L3984]. Sprinting
  // adds 0.1 exhaustion a metre [L3992]. Walking adds 0 [L3990], but
  // R360 item 4 (APPROX, R363) gives 0.01 a metre.

  /// A stone floor at y 0, one chunk wide and `chunks` long along +z
  /// (R470). The cells lie at x 0 to 15 and z 0 up to 16 times `chunks`.
  fn issue_hunger_floor(chunks: i32) -> World {
    let c = Content::get();
    let mut w = World::new(0, Rng::new(0), c);
    for k in 0..chunks {
      w.insert_chunk(Chunk::new(
        ChunkPos::new(0, k),
        DimensionHeights::OVERWORLD,
      ));
    }
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    for x in 0..16 {
      for z in 0..(16 * chunks) {
        issue_lava_set(&mut w, BlockPos::new(x, 0, z), stone);
      }
    }
    w
  }

  /// A survival player standing on the floor of `issue_hunger_floor`
  /// (R470).
  fn issue_hunger_player() -> Player {
    Player::new(Vec3::new(8.5, 1.0, 8.5), GameMode::Survival, Content::get())
  }

  /// Runs forward input at yaw 0, which walks along +z, through
  /// `Player::tick` until the body has moved `metres` in z (R470). A
  /// sprint is held when `sprint` is set. Returns the ticks run.
  fn issue_hunger_walk(
    p: &mut Player,
    w: &mut World,
    metres: f64,
    sprint: bool,
  ) -> u32 {
    let input = PlayerInput {
      forward: 1.0,
      sprint,
      ..PlayerInput::default()
    };
    let start = p.body.pos.z;
    let mut ticks = 0;
    while p.body.pos.z - start < metres {
      issue_lava_tick(p, w, &input);
      ticks += 1;
      assert!(
        ticks < 200_000,
        "the walk stalled at z {} after {ticks} ticks",
        p.body.pos.z
      );
    }
    ticks
  }

  #[test]
  fn issue_hunger_depletion_sprint_lowers_hunger() {
    // 300 m of sprint adds 30 exhaustion [L3992]. That is 7 drain
    // steps [L3984]: the 5 saturation empties, then 2 hunger go.
    let mut w = issue_hunger_floor(40);
    let mut p = issue_hunger_player();
    let ticks = issue_hunger_walk(&mut p, &mut w, 300.0, true);
    assert!(
      p.food.level < 20,
      "300 m of sprint left hunger at {} after {ticks} ticks",
      p.food.level
    );
  }

  #[test]
  fn issue_hunger_depletion_walk_lowers_saturation() {
    // R360 item 4 (APPROX, R363): 500 m of walking adds 5 exhaustion,
    // one drain step of 4 [L3984], so saturation falls below 5 while the
    // hunger points stay until the saturation is spent.
    let mut w = issue_hunger_floor(40);
    let mut p = issue_hunger_player();
    let ticks = issue_hunger_walk(&mut p, &mut w, 500.0, false);
    assert!(
      p.food.saturation < 5.0,
      "500 m of walk left saturation at {} after {ticks} ticks",
      p.food.saturation
    );
  }

  // Creative mode takes no damage and no hunger (R471). The invulnerable
  // ability refuses every type but the void and the kill command
  // (L3972, L4655), and creative players have it (L4170). The hunger
  // rule is APPROX (R471): the spec gives hunger to survival (L4174).

  /// A player on the dry stone floor of `issue_lava_world`, away from the
  /// pool (R471).
  fn issue_dry_player(mode: GameMode) -> Player {
    Player::new(Vec3::new(2.5, 1.0, 2.5), mode, Content::get())
  }

  /// The hunger a player of `mode` has after breaking one shulker box
  /// (R471).
  fn issue_break_exhaustion(mode: GameMode) -> f32 {
    let content = Content::get();
    let mut w = r363_world();
    let pos = BlockPos::new(0, 10, 0);
    let state = content.blocks.default_state(BlockKind::ShulkerBox);
    w.set_block(pos, state, SetBlockFlags::RAW)
      .expect("the box lies in a loaded chunk");
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(0);
    let mut ctx = PlayerTickContext {
      world: &mut w,
      block_entities: &mut blocks,
      target: None,
      entity_boxes: &[],
      rng: &mut rng,
      enchant_seed: 0,
    };
    let mut p = player(mode);
    let mut events = Vec::new();
    p.break_block(pos, true, &mut ctx, &mut events);
    assert_eq!(events.len(), 1, "the break is announced");
    p.food.exhaustion
  }

  #[test]
  fn issue_creative_takes_no_fall_damage() {
    // [L4040] and [L3972]: creative players take no fall damage, and the
    // fall type is refused by the invulnerable check. A survival player
    // landing from 20 blocks takes the fall (L4039).
    let c = Content::get();
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    let landing = TravelOutcome {
      landed: Some(20.0),
      landed_on: Some(stone),
      moved: Vec3::ZERO,
    };
    let mut p = player(GameMode::Creative);
    p.apply_fall(&landing, &mut w, &mut rng);
    assert_eq!(p.health, 20.0, "creative takes no fall damage");
    let src = DamageSource::new(DamageType::Fall);
    let out = p.hurt(&src, 10.0, &mut w, &mut rng);
    assert_eq!(out.dealt, 0.0, "the fall type is refused");
    assert_eq!(p.last_hurt, None, "no fall reached the victim");
    let mut s = player(GameMode::Survival);
    s.apply_fall(&landing, &mut w, &mut rng);
    assert!(s.health < 20.0, "survival takes the fall");
  }

  #[test]
  fn issue_creative_takes_no_lava_damage() {
    // [L1909] and [L3972]: the lava hit is refused for a creative player,
    // so no hit is ever recorded as the last hurt.
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Creative);
    let idle = PlayerInput::default();
    for _ in 0..20 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert!(p.body.in_lava, "the player stood in the lava");
    assert_eq!(p.health, 20.0, "creative takes no lava damage");
    assert_eq!(p.last_hurt, None, "no lava hit reached the victim");
  }

  #[test]
  fn issue_creative_takes_no_fire_damage() {
    // [L2057] and [L3972]: a burning body loses a point each 20 ticks,
    // and the fire types are refused for creative. The counter still runs
    // down, so the burn happens without the damage.
    let mut w = issue_lava_world();
    let idle = PlayerInput::default();
    let mut p = issue_dry_player(GameMode::Creative);
    p.body.fire_ticks = 60;
    let src = DamageSource::new(DamageType::InFire);
    let out = p.hurt(&src, 10.0, &mut w, &mut Rng::new(0));
    assert_eq!(out.dealt, 0.0, "fire is refused");
    for _ in 0..60 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 20.0, "the burn does no damage");
    assert_eq!(p.body.fire_ticks, 0, "the burn still ran down");
    let mut s = issue_dry_player(GameMode::Survival);
    s.body.fire_ticks = 60;
    for _ in 0..60 {
      issue_lava_tick(&mut s, &mut w, &idle);
    }
    assert!(s.health < 20.0, "survival burns");
  }

  #[test]
  fn issue_creative_takes_no_melee_damage() {
    // [L4655] and [L3972]: a mob's melee hit is refused before armor, the
    // hurt window and knockback, so the velocity does not change.
    let mut w = r363_world();
    let src =
      DamageSource::new(DamageType::MobAttack).by(EntityId(3), false);
    let mut p = player(GameMode::Creative);
    let before = p.body.velocity;
    let out = p.hurt(&src, 6.0, &mut w, &mut Rng::new(0));
    assert_eq!(out.dealt, 0.0, "creative takes no melee damage");
    assert_eq!(p.health, 20.0, "the health is whole");
    assert_eq!(p.body.velocity, before, "no knockback");
    assert_eq!(p.last_hurt, None, "no melee hit reached the victim");
    let mut s = player(GameMode::Survival);
    s.hurt(&src, 6.0, &mut w, &mut Rng::new(0));
    assert!(s.health < 20.0, "survival takes the melee hit");
  }

  #[test]
  fn issue_creative_takes_no_starvation_damage() {
    // [L4008]: at hunger 0 a starving player loses a point every 80
    // ticks. A creative player has no hunger, so its food is not ticked
    // and it never starves (APPROX, R471).
    let mut w = issue_hunger_floor(1);
    let idle = PlayerInput::default();
    let mut c = issue_dry_player(GameMode::Creative);
    c.food.level = 0;
    for _ in 0..200 {
      issue_lava_tick(&mut c, &mut w, &idle);
    }
    assert_eq!(c.health, 20.0, "creative never starves");
    assert_eq!(c.food.level, 0, "creative food is left as it is");
    let mut s = issue_dry_player(GameMode::Survival);
    s.food.level = 0;
    for _ in 0..200 {
      issue_lava_tick(&mut s, &mut w, &idle);
    }
    assert!(s.health < 20.0, "survival starves at hunger 0");
  }

  #[test]
  fn issue_creative_takes_no_poison_damage() {
    // [L4931] and [L3972]: Poison's magic damage is refused for creative,
    // so the creative player keeps full health through 200 ticks.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut c = player(GameMode::Creative);
    c.effects.add(timed_effect(StatusEffect::Poison, 0, 200));
    for _ in 0..200 {
      c.apply_effects(&mut w, &mut rng);
    }
    assert_eq!(c.health, 20.0, "creative takes no poison damage");
    let mut s = player(GameMode::Survival);
    s.effects.add(timed_effect(StatusEffect::Poison, 0, 200));
    for _ in 0..200 {
      s.apply_effects(&mut w, &mut rng);
    }
    assert!(s.health < 20.0, "survival is poisoned");
  }

  #[test]
  fn four_creatures_a_withering_takes_five_points_in_200_ticks() {
    // Four-creatures spec 8.3: 1 point every 2 seconds, 5 in all.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut s = player(GameMode::Survival);
    s.wither();
    assert!(s.is_withered(), "a blow withers the player");
    for _ in 0..200 {
      s.damage_window.tick();
      s.apply_effects(&mut w, &mut rng);
    }
    assert_eq!(s.health, 15.0, "five points in all");
    assert!(!s.is_withered(), "the withering ends after 10 seconds");
  }

  #[test]
  fn four_creatures_a_withering_can_kill_where_poison_stops() {
    // Four-creatures spec 8.3 (V): withering takes the last point too.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut s = player(GameMode::Survival);
    s.health = 3.0;
    s.wither();
    for _ in 0..200 {
      s.damage_window.tick();
      s.apply_effects(&mut w, &mut rng);
    }
    assert!(s.dead, "three points of withering kill a 3-point player");
    assert_eq!(s.health, 0.0);
  }

  #[test]
  fn four_creatures_a_dead_player_is_not_withered() {
    let mut s = player(GameMode::Survival);
    s.dead = true;
    s.wither();
    assert!(!s.is_withered());
  }

  #[test]
  fn issue_creative_survival_still_takes_damage() {
    // [L3972] and [L4655]: only the creative and spectator players are
    // refused. A survival player takes the fall, melee and lava types.
    // Each hit uses a fresh player, since the hurt window (L4666) would
    // hold back a second hit.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let kinds = [DamageType::Fall, DamageType::MobAttack, DamageType::Lava];
    for kind in kinds {
      let mut s = player(GameMode::Survival);
      s.hurt(&DamageSource::new(kind), 4.0, &mut w, &mut rng);
      assert!(s.health < 20.0, "survival takes every one of the types");
    }
  }

  #[test]
  fn issue_creative_never_dies_from_any_type_but_the_exceptions() {
    // [L3972] and [L4655]: a creative player takes no damage from any
    // type that does not bypass invulnerability, so at half a heart it
    // never dies. The void and the kill command bypass it (L4580 and
    // L4581), so they still hurt and kill it. Each type hits a fresh
    // player, since the hurt window (L4666) would hold back a second hit.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    for kind in DamageType::ALL {
      let mut c = player(GameMode::Creative);
      c.health = 0.5;
      let out = c.hurt(&DamageSource::new(kind), 20.0, &mut w, &mut rng);
      if kind.bypasses_invulnerability() {
        assert!(out.dealt > 0.0, "{kind:?} still hurts creative");
        assert!(c.dead, "{kind:?} still kills creative");
      } else {
        assert_eq!(out.dealt, 0.0, "creative takes no {kind:?} damage");
        assert_eq!(c.health, 0.5, "creative health after {kind:?}");
        assert!(!c.dead, "creative does not die from {kind:?}");
      }
    }
  }

  #[test]
  fn issue_creative_walk_and_sprint_add_no_hunger() {
    // [L3990] and [L3992]: walking and sprinting add exhaustion in
    // survival. A creative player adds none (APPROX, R471): 100 m of
    // walking and 100 m of sprinting leave hunger, saturation and
    // exhaustion as they were.
    let mut w = issue_hunger_floor(40);
    let mut c = issue_dry_player(GameMode::Creative);
    issue_hunger_walk(&mut c, &mut w, 100.0, false);
    issue_hunger_walk(&mut c, &mut w, 100.0, true);
    assert_eq!(c.food.level, 20, "creative hunger");
    assert_eq!(c.food.saturation, 5.0, "creative saturation");
    assert_eq!(c.food.exhaustion, 0.0, "creative exhaustion");
    let mut s = issue_dry_player(GameMode::Survival);
    issue_hunger_walk(&mut s, &mut w, 100.0, true);
    assert!(s.food.saturation < 5.0, "survival sprint costs saturation");
  }

  #[test]
  fn issue_creative_jump_adds_no_hunger() {
    // [L3996]: a jump adds 0.05 exhaustion in survival. A creative jump
    // adds none (APPROX, R471). The survival jump on the same input shows
    // that the jump ran.
    let mut w = r363_world();
    let jump = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    let mut c = player(GameMode::Creative);
    c.body.on_ground = true;
    c.apply_movement(&jump, &mut w);
    assert_eq!(c.food.exhaustion, 0.0, "a creative jump adds no hunger");
    let mut s = player(GameMode::Survival);
    s.body.on_ground = true;
    s.apply_movement(&jump, &mut w);
    assert!((s.food.exhaustion - 0.05).abs() < 1e-4, "a survival jump");
  }

  #[test]
  fn issue_creative_block_break_adds_no_hunger() {
    // [L3998]: a block break adds 0.005 exhaustion in survival. A creative
    // break adds none (APPROX, R471).
    assert_eq!(issue_break_exhaustion(GameMode::Creative), 0.0);
    let survival = issue_break_exhaustion(GameMode::Survival);
    assert!(
      (survival - 0.005).abs() < 1e-6,
      "survival breaks cost 0.005"
    );
  }

  /// One tick of mining at `pos` from its top face, with the attack
  /// button held (Spec 4.1.1). Returns the events of that tick.
  fn issue_mine_once(
    p: &mut Player,
    w: &mut World,
    pos: BlockPos,
  ) -> Vec<PlayerEvent> {
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 1.0, 0.5),
    };
    let input = PlayerInput {
      mine: true,
      ..PlayerInput::default()
    };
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
    let mut events = Vec::new();
    p.apply_mining(&input, Some(hit), &mut ctx, &mut events);
    events
  }

  /// A world holding one stone block at `pos` (Spec 4.4.1).
  fn issue_mine_world(pos: BlockPos) -> (World, BlockStateId) {
    let content = Content::get();
    let mut w = r363_world();
    let stone =
      content.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    w.set_block(pos, stone, SetBlockFlags::RAW)
      .expect("the stone lies in a loaded chunk");
    (w, stone)
  }

  /// Holds the attack button on the stone at `pos` until it breaks.
  fn r512_mine_out(p: &mut Player, w: &mut World, pos: BlockPos) {
    for _ in 0..400 {
      if !issue_mine_once(p, w, pos).is_empty() {
        return;
      }
    }
    panic!("the stone did not break within 400 ticks");
  }

  #[test]
  fn r652_a_banner_is_picked_with_its_layers() {
    use haiku_content::{
      BannerArms, BannerLayer, BannerPattern, DyeColor,
    };
    let c = Content::get();
    let red = ItemKind::Block(BlockKind::Banner(DyeColor::Red));
    let arms = BannerArms::plain(DyeColor::Red).with_layer(BannerLayer {
      pattern: BannerPattern::Fess,
      dye: DyeColor::White,
    });
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let wall = BlockKind::WallBanner(DyeColor::Red);
    w.set_block(pos, c.blocks.default_state(wall), SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    let mut blocks = BlockEntities::new();
    blocks.insert(pos, BlockEntity::Banner(arms));
    let input = PlayerInput {
      pick_block: true,
      ..PlayerInput::default()
    };
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 11.0, 0.5),
    };
    // A plain red banner in the hand is another thing.
    let mut p = player(GameMode::Creative);
    let plain = ItemStack::of(red, 1, c);
    *p.inventory.hand_mut(Hand::Main) = Some(plain.clone());
    p.apply_pick_block(&input, Some(hit), &w, &blocks);
    let held = p.inventory.hand(Hand::Main).expect("a stack was made");
    assert_eq!(held.item, plain.item, "the item of a wall banner");
    assert_eq!((held.arms, held.count), (Some(arms), 16));
    // One that lies in the hotbar is selected.
    let mut p = player(GameMode::Survival);
    *p.inventory.slot_mut(3) = Some(plain);
    *p.inventory.slot_mut(5) =
      Some(ItemStack::of(red, 1, c).with_arms(arms, c));
    p.apply_pick_block(&input, Some(hit), &w, &blocks);
    assert_eq!(p.inventory.selected, 5);
  }

  /// A survival player on the ground holding one `kind`.
  fn r512_miner(kind: ItemKind, mode: GameMode) -> Player {
    let content = Content::get();
    let mut p = player(mode);
    p.body.on_ground = true;
    *p.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::new(content.items.id(kind), 1, content));
    p
  }

  /// The durability damage of the main-hand item; None for an empty
  /// hand.
  fn r512_damage(p: &Player) -> Option<u16> {
    p.inventory.hand(Hand::Main).map(|s| s.damage)
  }

  #[test]
  fn r512_a_block_break_wears_a_tool_by_one() {
    // [L2429]: each block break costs a pickaxe, axe, shovel or hoe 1
    // durability, whether or not the tool suits the block.
    let pos = BlockPos::new(0, 10, 0);
    for kind in [ToolKind::Pickaxe, ToolKind::Axe, ToolKind::Hoe] {
      let (mut w, _) = issue_mine_world(pos);
      let tool = ItemKind::Tool(kind, ToolMaterial::Iron);
      let mut p = r512_miner(tool, GameMode::Survival);
      assert_eq!(r512_damage(&p), Some(0), "a new tool has no wear");
      r512_mine_out(&mut p, &mut w, pos);
      assert_eq!(r512_damage(&p), Some(1), "{kind:?} wears by 1");
    }
  }

  #[test]
  fn r512_a_block_break_wears_a_sword_by_two() {
    // [L2429] and [L2471]: mining costs a sword 2 durability per block.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let mut p = r512_miner(sword, GameMode::Survival);
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), Some(2));
  }

  #[test]
  fn r512_a_block_break_wears_shears_by_one() {
    // [L2446]: shears lose 1 durability per block.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let mut p = r512_miner(ItemKind::Shears, GameMode::Survival);
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), Some(1));
  }

  #[test]
  fn r512_a_tool_on_its_last_point_breaks_with_the_block() {
    // [L2403]: a wooden tool has 59 durability. On the break that
    // brings its damage to 59 it is gone, and the block still breaks.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    let mut p = r512_miner(pick, GameMode::Survival);
    p.inventory
      .hand_mut(Hand::Main)
      .as_mut()
      .expect("the pickaxe is held")
      .damage = 58;
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), None, "the worn out pickaxe is gone");
    assert_ne!(w.block(pos), Some(stone), "the stone broke");
  }

  #[test]
  fn r512_a_bare_hand_and_a_plain_item_wear_nothing() {
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let mut p = player(GameMode::Survival);
    p.body.on_ground = true;
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), None, "the hand stays empty");
    let (mut w, _) = issue_mine_world(pos);
    let mut p = r512_miner(ItemKind::Stick, GameMode::Survival);
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), Some(0), "a stick has no durability");
  }

  #[test]
  fn r517_a_tap_starts_a_break_and_breaks_only_what_is_instant() {
    // The press is seen by one tick even when the button is up again
    // before that tick runs. A creative tap breaks the block [L4175];
    // a survival tap on stone starts a break, and the start tick adds
    // no progress (the block breaking spec, section 7 rule 1).
    let pos = BlockPos::new(0, 10, 0);
    let hit = BlockHit {
      pos,
      face: Direction::Up,
      point: Vec3::new(0.5, 1.0, 0.5),
    };
    let tap = PlayerInput {
      attack: true,
      mine: false,
      ..PlayerInput::default()
    };
    for (mode, breaks) in
      [(GameMode::Creative, true), (GameMode::Survival, false)]
    {
      let (mut w, stone) = issue_mine_world(pos);
      let mut p = player(mode);
      p.body.on_ground = true;
      let mut blocks = BlockEntities::new();
      let mut rng = Rng::new(0);
      let mut ctx = PlayerTickContext {
        world: &mut w,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      let mut events = Vec::new();
      p.apply_mining(&tap, Some(hit), &mut ctx, &mut events);
      assert_eq!(!events.is_empty(), breaks, "{mode:?} tap");
      assert_eq!(w.block(pos) != Some(stone), breaks, "{mode:?} block");
      let ticks = p.mining.map(|m| m.ticks);
      let expected = if breaks { None } else { Some(0) };
      assert_eq!(ticks, expected, "{mode:?} progress");
      // The next tick, with the button up, drops the progress.
      let mut ctx = PlayerTickContext {
        world: &mut w,
        block_entities: &mut blocks,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      let idle = PlayerInput::default();
      p.apply_mining(&idle, Some(hit), &mut ctx, &mut events);
      assert!(p.mining.is_none(), "{mode:?}: a release drops progress");
    }
  }

  /// One tick of held mining at `pos`. The break delay runs down first,
  /// as `Player::tick` does it.
  fn r517_hold(
    p: &mut Player,
    w: &mut World,
    pos: BlockPos,
  ) -> Vec<PlayerEvent> {
    p.break_delay = p.break_delay.saturating_sub(1);
    issue_mine_once(p, w, pos)
  }

  /// Holds the button on `pos` for `ticks` ticks and returns the ticks
  /// (counted from 1) on which a block broke. A broken block is put
  /// back as `state` at once, so the next break has a target.
  fn r517_break_ticks(
    p: &mut Player,
    w: &mut World,
    pos: BlockPos,
    state: BlockStateId,
    ticks: u32,
  ) -> Vec<u32> {
    let mut broke = Vec::new();
    for tick in 1..=ticks {
      if !r517_hold(p, w, pos).is_empty() {
        broke.push(tick);
        w.set_block(pos, state, SetBlockFlags::RAW)
          .expect("the cell lies in a loaded chunk");
      }
    }
    broke
  }

  /// The default state of `kind`.
  fn r517_state(kind: BlockKind) -> BlockStateId {
    Content::get().blocks.default_state(kind)
  }

  #[test]
  fn r517_the_start_tick_adds_no_progress() {
    // The block breaking spec, section 7 rule 1 and vector "stone,
    // wooden pickaxe": 23 ticks of progress after the start tick.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    let mut p = r512_miner(pick, GameMode::Survival);
    assert!(r517_hold(&mut p, &mut w, pos).is_empty());
    let started = p.mining.expect("the break has started");
    assert_eq!((started.ticks, started.progress), (0, 0.0));
    let broke = r517_break_ticks(&mut p, &mut w, pos, stone, 23);
    assert_eq!(broke, vec![23], "23 ticks after the start tick");
  }

  #[test]
  fn r517_a_break_is_followed_by_six_ticks_of_delay() {
    // Test T3 of the block breaking spec: a plain diamond pickaxe on
    // stone takes 6 ticks a block plus 6 ticks between blocks. The
    // first block breaks 6 ticks after the start tick.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let mut p = r512_miner(pick, GameMode::Survival);
    let broke = r517_break_ticks(&mut p, &mut w, pos, stone, 50);
    assert_eq!(broke, vec![7, 19, 31, 43]);
  }

  #[test]
  fn r517_instant_blocks_break_one_per_tick() {
    // Section 8.4: an instant break arms no delay. Shears on leaves
    // (hardness 0.2, speed 15) are instant.
    use haiku_content::LeafType;
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let leaves = r517_state(BlockKind::Leaves(LeafType::Oak));
    w.set_block(pos, leaves, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    let mut p = r512_miner(ItemKind::Shears, GameMode::Survival);
    let broke = r517_break_ticks(&mut p, &mut w, pos, leaves, 5);
    assert_eq!(broke, vec![1, 2, 3, 4, 5]);
    assert_eq!(p.break_delay, 0, "an instant break arms no delay");
    // Section 7 rule 6: an instant break of a block harder than 0 wears
    // the tool as any other break.
    assert_eq!(r512_damage(&p), Some(5), "one point a block");
  }

  #[test]
  fn r517_an_instant_block_waits_for_a_running_delay() {
    // Section 7 rule 4 and 8.4: a delay armed by an ordinary break runs
    // out first; after it instant blocks go one per tick.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let tnt = r517_state(BlockKind::Tnt);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let mut p = r512_miner(pick, GameMode::Survival);
    // The stone breaks on tick 7 and is replaced by TNT (hardness 0).
    let broke = r517_break_ticks(&mut p, &mut w, pos, tnt, 15);
    assert_eq!(broke, vec![7, 13, 14, 15]);
    // Section 7 rule 6: the stone cost 1 durability, the TNT none.
    assert_eq!(r512_damage(&p), Some(1));
  }

  #[test]
  fn r517_a_block_of_hardness_zero_wears_no_tool() {
    // Test T4 of the block breaking spec.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let tnt = r517_state(BlockKind::Tnt);
    w.set_block(pos, tnt, SetBlockFlags::RAW)
      .expect("the cell lies in a loaded chunk");
    for kind in [
      ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron),
      ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron),
      ItemKind::Shears,
    ] {
      let mut p = r512_miner(kind, GameMode::Survival);
      let broke = r517_break_ticks(&mut p, &mut w, pos, tnt, 3);
      assert_eq!(broke, vec![1, 2, 3], "{kind:?}: hardness 0 is instant");
      assert_eq!(r512_damage(&p), Some(0), "{kind:?} does not wear");
    }
  }

  #[test]
  fn r517_a_changed_item_drops_the_progress() {
    // Section 7 rule 3: another item, or another set of enchantments,
    // starts the break over; the same kind of item keeps it.
    let pos = BlockPos::new(0, 10, 0);
    let content = Content::get();
    let wooden = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    let stack = |kind: ItemKind| {
      ItemStack::new(content.items.id(kind), 1, content)
    };
    let progress_after = |change: &dyn Fn(&mut Player)| -> u32 {
      let (mut w, _) = issue_mine_world(pos);
      let mut p = r512_miner(wooden, GameMode::Survival);
      for _ in 0..5 {
        assert!(r517_hold(&mut p, &mut w, pos).is_empty());
      }
      assert_eq!(p.mining.map(|m| m.ticks), Some(4));
      change(&mut p);
      assert!(r517_hold(&mut p, &mut w, pos).is_empty());
      p.mining.expect("a break is in progress").ticks
    };
    let stone = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Stone);
    let other = progress_after(&|p| {
      *p.inventory.hand_mut(Hand::Main) = Some(stack(stone));
    });
    assert_eq!(other, 0, "another item starts over");
    let enchanted = progress_after(&|p| {
      let mut fast = stack(wooden);
      fast.enchants.push((Enchantment::Efficiency, 1));
      *p.inventory.hand_mut(Hand::Main) = Some(fast);
    });
    assert_eq!(enchanted, 0, "another enchantment set starts over");
    let empty = progress_after(&|p| {
      *p.inventory.hand_mut(Hand::Main) = None;
    });
    assert_eq!(empty, 0, "an emptied hand starts over");
    let twin = progress_after(&|p| {
      *p.inventory.hand_mut(Hand::Main) = Some(stack(wooden));
    });
    assert_eq!(twin, 5, "the same kind of item keeps the progress");
  }

  #[test]
  fn r678_haste_speeds_up_mining_and_stacks_with_efficiency() {
    // Section 11.1 of the block breaking spec, stone with a diamond
    // pickaxe: the first block breaks its ticks of progress after the
    // start tick, and an instant one on that tick.
    let pos = BlockPos::new(0, 10, 0);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    let mine = |efficiency: u8, haste: u8| {
      let (mut w, stone) = issue_mine_world(pos);
      let mut p = r512_miner(pick, GameMode::Survival);
      if efficiency > 0 {
        let held = p.inventory.hand_mut(Hand::Main).as_mut();
        let held = held.expect("the pickaxe is in the hand");
        held.enchants.push((Enchantment::Efficiency, efficiency));
      }
      if haste > 0 {
        p.effects.add(timed_effect(StatusEffect::Haste, haste - 1, 200));
      }
      r517_break_ticks(&mut p, &mut w, pos, stone, 20)
    };
    // Haste II: 8 x 1.4 / 1.5 / 30 is 0.249 a tick. Haste V: 0.356.
    let cases =
      [(0, 0, 7), (0, 2, 6), (0, 5, 4), (5, 0, 3), (5, 1, 3), (5, 2, 1)];
    for (efficiency, haste, tick) in cases {
      let first = mine(efficiency, haste)[0];
      assert_eq!(first, tick, "Efficiency {efficiency}, Haste {haste}");
    }
    // Test T2 of that spec: a line of 20 stone in 20 ticks.
    assert_eq!(mine(5, 2), (1..=20).collect::<Vec<u32>>());
  }

  #[test]
  fn r678_haste_that_comes_during_a_break_keeps_its_progress() {
    // Test T6 of the block breaking spec: the rate rises on the next tick.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Wood);
    let mut p = r512_miner(pick, GameMode::Survival);
    for _ in 0..5 {
      assert!(r517_hold(&mut p, &mut w, pos).is_empty());
    }
    let before = p.mining.expect("a break is in progress").progress;
    p.effects.add(timed_effect(StatusEffect::Haste, 1, 200));
    assert!(r517_hold(&mut p, &mut w, pos).is_empty());
    let after = p.mining.expect("the break goes on").progress;
    // Four ticks at the old rate, and one at 1.4 times that.
    assert!((after - before * 5.4 / 4.0).abs() < 1e-5, "{before}, {after}");
  }

  #[test]
  fn r520_a_cobweb_gives_itself_to_shears_and_string_to_a_sword() {
    // The owner's rule (2026-12-03), through the player's own break:
    // shears drop the cobweb, a sword drops string, and a break with
    // anything else, or by hand, drops nothing.
    let content = Content::get();
    let pos = BlockPos::new(0, 10, 0);
    let web = r517_state(BlockKind::Cobweb);
    let sword = ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let cases: [(Option<ItemKind>, Option<ItemKind>); 4] = [
      (Some(ItemKind::Shears), Some(ItemKind::Block(BlockKind::Cobweb))),
      (Some(sword), Some(ItemKind::String)),
      (Some(pick), None),
      (None, None),
    ];
    for (held, want) in cases {
      let (mut w, _) = issue_mine_world(pos);
      w.set_block(pos, web, SetBlockFlags::RAW)
        .expect("the cell lies in a loaded chunk");
      let mut p = player(GameMode::Survival);
      p.body.on_ground = true;
      *p.inventory.hand_mut(Hand::Main) =
        held.map(|k| ItemStack::new(content.items.id(k), 1, content));
      let mut events = Vec::new();
      for _ in 0..500 {
        events = issue_mine_once(&mut p, &mut w, pos);
        if !events.is_empty() {
          break;
        }
      }
      let Some(PlayerEvent::BlockBroken { drops, .. }) = events.first()
      else {
        panic!("the cobweb did not break with {held:?}");
      };
      let got: Vec<_> = drops.iter().map(|s| (s.item, s.count)).collect();
      let want: Vec<_> = want
        .into_iter()
        .map(|k| (content.items.id(k), 1))
        .collect();
      assert_eq!(got, want, "held {held:?}");
    }
  }

  #[test]
  fn r517_creative_breaks_one_block_in_six_ticks_while_held() {
    // Section 8.9: a creative player breaks a block on the first tick,
    // and a held button breaks at most one block every 6 ticks.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let mut p = player(GameMode::Creative);
    let broke = r517_break_ticks(&mut p, &mut w, pos, stone, 14);
    assert_eq!(broke, vec![1, 7, 13]);
  }

  #[test]
  fn r512_creative_breaks_wear_nothing() {
    // APPROX: Creative has infinite materials [L4171], so its breaks
    // cost the tool nothing.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Iron);
    let mut p = r512_miner(pick, GameMode::Creative);
    r512_mine_out(&mut p, &mut w, pos);
    assert_eq!(r512_damage(&p), Some(0));
  }

  #[test]
  fn issue_creative_mining_breaks_at_once() {
    // [L4169] and [L4175]: a creative player breaks a block in one tick.
    // Creative players drop no item loot, so the break carries no drops.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, _) = issue_mine_world(pos);
    let mut p = player(GameMode::Creative);
    let events = issue_mine_once(&mut p, &mut w, pos);
    assert_eq!(events.len(), 1, "the break is announced once");
    match &events[0] {
      PlayerEvent::BlockBroken { drops, .. } => {
        assert!(drops.is_empty(), "creative breaks drop nothing");
      }
      other => panic!("expected a block break, got {other:?}"),
    }
    assert!(p.mining.is_none(), "no mining is left over");
    assert_eq!(w.block(pos), Some(BlockStateId::AIR), "the stone is gone");
  }

  #[test]
  fn issue_survival_mining_is_not_instant() {
    // The instant break is creative only: a bare-hand survival player
    // needs many ticks for stone (L4164 table, L1443).
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let mut p = player(GameMode::Survival);
    let events = issue_mine_once(&mut p, &mut w, pos);
    assert!(events.is_empty(), "one tick does not break stone by hand");
    assert!(p.mining.is_some(), "mining has started");
    assert_eq!(w.block(pos), Some(stone), "the stone stands");
  }

  #[test]
  fn issue_creative_sword_cannot_break_blocks() {
    // [L2429] and [L2485]: a sword cannot break blocks in Creative mode,
    // so the instant break does not apply to it.
    let pos = BlockPos::new(0, 10, 0);
    let (mut w, stone) = issue_mine_world(pos);
    let content = Content::get();
    let sword = content
      .items
      .id(ItemKind::Tool(ToolKind::Sword, ToolMaterial::Iron));
    let mut p = player(GameMode::Creative);
    *p.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::new(sword, 1, content));
    let events = issue_mine_once(&mut p, &mut w, pos);
    assert!(events.is_empty(), "a sword breaks nothing in creative");
    assert!(p.mining.is_none(), "no mining starts");
    assert_eq!(w.block(pos), Some(stone), "the stone stands");
  }

  #[test]
  fn issue_creative_attack_adds_no_hunger() {
    // [L4708] and [L3999]: a landed swing adds 0.1 exhaustion in survival.
    // A creative swing that lands adds none (APPROX, R471).
    let attack = PlayerInput {
      attack: true,
      ..PlayerInput::default()
    };
    let mut rng = Rng::new(0);
    let mut c = player(GameMode::Creative);
    let mut events = Vec::new();
    c.apply_attack(&attack, Some(target()), &mut rng, &mut events);
    assert_eq!(events.len(), 1, "the swing lands");
    assert_eq!(c.food.exhaustion, 0.0, "a creative swing adds no hunger");
    let mut s = player(GameMode::Survival);
    let mut events = Vec::new();
    s.apply_attack(&attack, Some(target()), &mut rng, &mut events);
    assert!((s.food.exhaustion - 0.1).abs() < 1e-4, "a survival swing");
  }

  #[test]
  fn issue_creative_effect_pulse_adds_no_hunger() {
    // [L4002]: the Hunger effect adds 0.005 exhaustion a tick a level. A
    // creative player takes none of it (APPROX, R471).
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut c = player(GameMode::Creative);
    c.effects.add(timed_effect(StatusEffect::Hunger, 0, 100));
    for _ in 0..10 {
      c.apply_effects(&mut w, &mut rng);
    }
    assert_eq!(c.food.exhaustion, 0.0, "creative takes no effect hunger");
    let mut s = player(GameMode::Survival);
    s.effects.add(timed_effect(StatusEffect::Hunger, 0, 100));
    for _ in 0..10 {
      s.apply_effects(&mut w, &mut rng);
    }
    assert!(s.food.exhaustion > 0.0, "survival takes effect hunger");
  }

  #[test]
  fn issue_creative_food_tick_neither_drains_nor_heals() {
    // [L3984] drains exhaustion, and [L2635] heals at food 20 with
    // saturation above zero. A creative player's food is left as it is
    // (APPROX, R471): 200 ticks change nothing. Survival in the same
    // state heals and drains.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut c = player(GameMode::Creative);
    c.health = 15.0;
    c.food.exhaustion = 10.0;
    for _ in 0..200 {
      c.apply_food(&mut w, &mut rng);
    }
    assert_eq!(c.health, 15.0, "creative is not healed");
    assert_eq!(c.food.exhaustion, 10.0, "creative is not drained");
    assert_eq!(c.food.level, 20, "creative hunger");
    assert_eq!(c.food.saturation, 5.0, "creative saturation");
    let mut s = player(GameMode::Survival);
    s.health = 15.0;
    s.food.exhaustion = 10.0;
    for _ in 0..200 {
      s.apply_food(&mut w, &mut rng);
    }
    assert!(s.health > 15.0, "survival heals at saturated hunger");
    assert!(s.food.exhaustion < 10.0, "survival drains exhaustion");
  }

  #[test]
  fn issue_creative_sprint_ignores_hunger() {
    // [L4012]: a sprint needs hunger above 6. A creative player may sprint
    // at any hunger (APPROX, R471); a survival player may not.
    let sprint = PlayerInput {
      sprint: true,
      ..PlayerInput::default()
    };
    let mut c = player(GameMode::Creative);
    c.food.level = 3;
    let w = r363_world();
    c.apply_stance(&sprint, &w);
    assert!(c.sprinting, "creative sprints at hunger 3");
    let mut s = player(GameMode::Survival);
    s.food.level = 3;
    s.apply_stance(&sprint, &w);
    assert!(!s.sprinting, "survival cannot sprint at hunger 3");
  }

  // Heat (clean-room spec section 7, tests H1 to H12). The player stands
  // on the dry floor of `issue_lava_world` unless a test says otherwise.

  /// Sets the cell at `pos` to the default state of `kind` (heat tests).
  fn heat_set(w: &mut World, pos: BlockPos, kind: BlockKind) {
    let s = Content::get().blocks.default_state(kind);
    issue_lava_set(w, pos, s);
  }

  /// Puts one armour piece of `material` in its slot, with `enchants`.
  fn heat_wear(
    p: &mut Player,
    c: &Content,
    piece: ArmorPiece,
    material: ArmorMaterial,
    enchants: Vec<(Enchantment, u8)>,
  ) {
    let index = ArmorPiece::ALL
      .iter()
      .position(|&a| a == piece)
      .expect("every piece lies in ALL");
    let kind = ItemKind::Armor(piece, material);
    let stack = ItemStack::of(kind, 1, c).with_enchants(enchants, c);
    let slot = PlayerInventory::ARMOR.start + index;
    *p.inventory.slot_mut(slot) = Some(stack);
  }

  /// Runs `ticks` idle ticks and returns the index of each tick on which
  /// the player lost health.
  fn heat_run(p: &mut Player, w: &mut World, ticks: u32) -> Vec<u32> {
    let idle = PlayerInput::default();
    let mut hits = Vec::new();
    let mut last = p.health;
    for t in 0..ticks {
      issue_lava_tick(p, w, &idle);
      if p.health < last {
        hits.push(t);
      }
      last = p.health;
    }
    hits
  }

  #[test]
  fn heat_h1_fire_hits_one_every_ten_ticks() {
    // H1: stand in fire for 5 seconds. Ten hits of 1 at ticks 0, 10, ...
    // 90, and 10 points remain.
    let mut w = issue_lava_world();
    heat_set(&mut w, BlockPos::new(2, 1, 2), BlockKind::Fire);
    let mut p = issue_dry_player(GameMode::Survival);
    let hits = heat_run(&mut p, &mut w, 100);
    let want: Vec<u32> = (0..10).map(|k| 10 * k).collect();
    assert_eq!(hits, want);
    assert_eq!(p.health, 10.0);
  }

  #[test]
  fn heat_h2_soul_fire_size_two_kills_on_the_tenth_hit_at_tick_90() {
    // H2: hits of 2 every 10 ticks, dead on the tenth at tick 90. Soul
    // fire is not built (R81), so the size 2 hit goes through `hurt` as
    // an InFire source.
    let mut w = issue_lava_world();
    let mut p = issue_dry_player(GameMode::Survival);
    let src = DamageSource::new(DamageType::InFire);
    let mut rng = Rng::new(0);
    let idle = PlayerInput::default();
    for t in 0..90 {
      if t % 10 == 0 {
        p.hurt(&src, 2.0, &mut w, &mut rng);
      }
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 2.0, "nine hits of 2 so far");
    p.hurt(&src, 2.0, &mut w, &mut rng);
    assert!(p.dead, "the tenth hit, at tick 90, kills");
  }

  #[test]
  fn heat_h3_lava_hits_four_and_kills_on_the_fifth_hit_at_tick_40() {
    // H3: stand in lava. Hits of 4 every 10 ticks, dead on the fifth at
    // tick 40.
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let hits = heat_run(&mut p, &mut w, 41);
    assert_eq!(hits, vec![0, 10, 20, 30, 40]);
    assert!(p.dead, "the fifth hit kills");
  }

  #[test]
  fn heat_h4_one_lava_tick_then_fourteen_burn_hits() {
    // H4: touch lava for one tick, then stand on dry ground. One hit of
    // 4, then 14 hits of 1 over just under 15 seconds, and 2 points
    // remain. The first burn hit comes when the counter reaches 280.
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.health, 16.0, "one lava hit of 4");
    p.body.pos = Vec3::new(2.5, 1.0, 2.5);
    let hits = heat_run(&mut p, &mut w, 300);
    assert_eq!(hits.len(), 14, "fourteen burn hits");
    assert_eq!(hits[0], 19, "the first at counter 280, 20 ticks on");
    assert_eq!(p.health, 2.0, "2 points remain");
    assert_eq!(p.body.fire_ticks, 0, "the burn is over");
  }

  #[test]
  fn heat_h5_brushing_fire_hurts_twice_and_does_not_burn() {
    // H5: run through one cell of fire in under a second. One or two
    // hits of 1, and no burning afterwards.
    let mut w = issue_lava_world();
    let cell = BlockPos::new(2, 1, 2);
    heat_set(&mut w, cell, BlockKind::Fire);
    let mut p = issue_dry_player(GameMode::Survival);
    let idle = PlayerInput::default();
    for _ in 0..15 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    heat_set(&mut w, cell, BlockKind::Air);
    let hits = heat_run(&mut p, &mut w, 60);
    assert!(hits.is_empty(), "no burning after the brush");
    assert_eq!(p.health, 18.0, "the hits at ticks 0 and 10");
    assert_eq!(p.body.fire_ticks, 0, "the timer never started");
  }

  #[test]
  fn heat_h6_two_seconds_of_fire_then_seven_burn_hits() {
    // H6: stand in fire for 2 seconds, then step out. Contact hits while
    // inside, then 7 hits of 1 over just under 8 seconds.
    let mut w = issue_lava_world();
    let cell = BlockPos::new(2, 1, 2);
    heat_set(&mut w, cell, BlockKind::Fire);
    let mut p = issue_dry_player(GameMode::Survival);
    let inside = heat_run(&mut p, &mut w, 40);
    assert_eq!(inside, vec![0, 10, 20, 30], "contact hits while inside");
    heat_set(&mut w, cell, BlockKind::Air);
    let burn = heat_run(&mut p, &mut w, 200);
    assert_eq!(burn.len(), 7, "seven burn hits");
    assert_eq!(p.health, 9.0, "16 less 7");
  }

  #[test]
  fn heat_h7_water_ends_burning_on_the_tick_of_contact() {
    // H7 with water, after lava. The water cauldron is not built (R245),
    // so it is not run. Rain is not set up here (see H8).
    let mut w = issue_lava_world();
    let water = r456_fluid(BlockKind::Water, 0);
    issue_lava_set(&mut w, BlockPos::new(2, 1, 2), water);
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.body.fire_ticks, 300, "the lava lit the body");
    p.body.pos = Vec3::new(2.5, 1.0, 2.5);
    issue_lava_tick(&mut p, &mut w, &idle);
    assert!(p.body.in_water, "the body touches the water");
    assert_eq!(p.body.fire_ticks, 0, "the water ends the burning");
    let hits = heat_run(&mut p, &mut w, 60);
    assert!(hits.is_empty(), "no burn hit follows");
    assert_eq!(p.health, 16.0);
  }

  #[test]
  fn heat_h7_powder_snow_ends_burning_on_the_tick_of_contact() {
    // H7 with powder snow, after lava.
    let mut w = issue_lava_world();
    heat_set(&mut w, BlockPos::new(2, 1, 2), BlockKind::PowderSnow);
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    assert_eq!(p.body.fire_ticks, 300, "the lava lit the body");
    p.body.pos = Vec3::new(2.5, 1.0, 2.5);
    issue_lava_tick(&mut p, &mut w, &idle);
    assert!(p.body.in_powder_snow, "the body is in the powder snow");
    assert_eq!(p.body.fire_ticks, 0, "the powder snow ends the burning");
    let hits = heat_run(&mut p, &mut w, 60);
    assert!(hits.is_empty(), "no burn hit follows");
  }

  #[test]
  fn heat_h8_rain_does_not_stop_lava_hits() {
    // H8: stand in lava with water falling on the player. Rain is set on
    // the world, but whether it reaches the cell depends on the biome and
    // heightmap, which this test does not set up. The lava hits do not
    // depend on rain, and lava keeps the timer at 300.
    let mut w = issue_lava_world();
    w.weather.raining = true;
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let hits = heat_run(&mut p, &mut w, 40);
    assert_eq!(hits, vec![0, 10, 20, 30], "the hits keep their rate");
    assert_eq!(p.health, 4.0);
    assert_eq!(p.body.fire_ticks, 300, "lava keeps the timer at 300");
  }

  #[test]
  fn heat_h9_fire_resistance_cancels_every_heat_hit() {
    // H9: H1, H2, H3, and H4 with Fire Resistance. No health is lost.
    let mut w = issue_lava_world();
    let cell = BlockPos::new(2, 1, 2);
    heat_set(&mut w, cell, BlockKind::Fire);
    let mut fire = issue_dry_player(GameMode::Survival);
    fire.effects
      .add(timed_effect(StatusEffect::FireResistance, 0, 10_000));
    heat_run(&mut fire, &mut w, 100);
    assert_eq!(fire.health, 20.0, "H1 with Fire Resistance");
    let src = DamageSource::new(DamageType::InFire);
    let out = fire.hurt(&src, 2.0, &mut w, &mut Rng::new(0));
    assert_eq!(out.dealt, 0.0, "H2: the size 2 hit is cancelled");
    heat_set(&mut w, cell, BlockKind::Air);
    let mut lava = issue_lava_pool_player(GameMode::Survival);
    lava.effects
      .add(timed_effect(StatusEffect::FireResistance, 0, 10_000));
    heat_run(&mut lava, &mut w, 41);
    assert_eq!(lava.health, 20.0, "H3 with Fire Resistance");
    let mut dip = issue_lava_pool_player(GameMode::Survival);
    dip.effects
      .add(timed_effect(StatusEffect::FireResistance, 0, 10_000));
    let idle = PlayerInput::default();
    issue_lava_tick(&mut dip, &mut w, &idle);
    dip.body.pos = Vec3::new(2.5, 1.0, 2.5);
    heat_run(&mut dip, &mut w, 300);
    assert_eq!(dip.health, 20.0, "H4 with Fire Resistance");
  }

  #[test]
  fn heat_h10_diamond_armour_softens_the_lava_hit_not_the_burn() {
    // H10: H4 in a full set of diamond armour. The lava hit is smaller
    // than 4, and each burning hit is still 1.
    let c = Content::get();
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    for piece in ArmorPiece::ALL {
      heat_wear(&mut p, c, piece, ArmorMaterial::Diamond, Vec::new());
    }
    let lava_hit = ArmorStats::of(&p.inventory, c).reduce(4.0);
    assert!(lava_hit < 4.0, "armour cuts the lava hit to {lava_hit}");
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    let entry = 20.0 - lava_hit;
    assert!((p.health - entry).abs() < 1e-4, "the entry hit");
    p.body.pos = Vec3::new(2.5, 1.0, 2.5);
    let hits = heat_run(&mut p, &mut w, 300);
    assert_eq!(hits.len(), 14, "fourteen burn hits");
    let want = entry - 14.0;
    assert!((p.health - want).abs() < 1e-4, "each burn hit is 1");
  }

  #[test]
  fn heat_h11_fire_protection_cuts_lava_to_a_fifth() {
    // H11: two pieces of Fire Protection IV and one of Protection IV.
    // Armour applies first, then the enchantments (clean-room spec
    // section 6), so each hit is a fifth of what armour leaves (the
    // 80 percent cap). The best Fire Protection piece shortens the
    // 300 ticks to 120.
    let c = Content::get();
    let mut w = issue_lava_world();
    let mut p = issue_lava_pool_player(GameMode::Survival);
    let fire_iv = vec![(Enchantment::FireProtection, 4)];
    let prot_iv = vec![(Enchantment::Protection, 4)];
    let leather = ArmorMaterial::Leather;
    heat_wear(&mut p, c, ArmorPiece::Helmet, leather, fire_iv.clone());
    heat_wear(&mut p, c, ArmorPiece::Chestplate, leather, fire_iv);
    heat_wear(&mut p, c, ArmorPiece::Leggings, leather, prot_iv);
    let armored = ArmorStats::of(&p.inventory, c).reduce(4.0);
    let idle = PlayerInput::default();
    issue_lava_tick(&mut p, &mut w, &idle);
    let fifth = 0.2 * armored;
    assert!((p.health - (20.0 - fifth)).abs() < 1e-4, "a fifth per hit");
    assert_eq!(p.body.fire_ticks, 120, "300 less 60 percent");
    heat_run(&mut p, &mut w, 40);
    let want = 20.0 - 5.0 * fifth;
    assert!((p.health - want).abs() < 1e-3, "five hits in 41 ticks");
  }

  #[test]
  fn heat_h12_fire_beside_lava_costs_four_per_ten_ticks() {
    // H12: a body that touches fire and the edge of lava loses 4 points
    // per 10 ticks, not 5. The fire is at x 5 and the pool begins at x 6,
    // so a body at x 6.0 reaches both cells.
    let c = Content::get();
    let mut w = issue_lava_world();
    heat_set(&mut w, BlockPos::new(5, 1, 8), BlockKind::Fire);
    let mut p = Player::new(Vec3::new(6.0, 1.0, 8.5), GameMode::Survival, c);
    let hits = heat_run(&mut p, &mut w, 40);
    assert_eq!(hits, vec![0, 10, 20, 30]);
    assert_eq!(p.health, 4.0, "4 points per 10 ticks");
  }

  #[test]
  fn heat_creative_takes_no_fire_contact_damage() {
    // Clean-room spec section 6 (V): creative takes no heat damage.
    let mut w = issue_lava_world();
    heat_set(&mut w, BlockPos::new(2, 1, 2), BlockKind::Fire);
    let mut p = issue_dry_player(GameMode::Creative);
    let hits = heat_run(&mut p, &mut w, 60);
    assert!(hits.is_empty(), "creative takes no fire hits");
    assert_eq!(p.health, 20.0);
  }

  #[test]
  fn spec_10_9_2_instant_health_heals_4_then_8_per_amplifier() {
    // [L4919]: heals 4 times 2 to the power of the amplifier, once.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    p.health = 10.0;
    let health = StatusEffect::InstantHealth;
    p.apply_instant_at(health, 0, 1.0, &mut w, &mut rng);
    assert_eq!(p.health, 14.0, "level I heals 4");
    p.apply_instant_at(health, 1, 1.0, &mut w, &mut rng);
    assert_eq!(p.health, 20.0, "level II heals 8, to the maximum");
    assert_eq!(instant_amount(INSTANT_HEALTH_BASE, 2), 16.0);
    assert!(p.effects.all().is_empty(), "an instant effect is not kept");
  }

  #[test]
  fn spec_10_9_2_instant_damage_hurts_6_then_12_per_amplifier() {
    // [L4920]: magic damage 6 times 2 to the power of the amplifier.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    let damage = StatusEffect::InstantDamage;
    p.apply_instant_at(damage, 0, 1.0, &mut w, &mut rng);
    assert_eq!(p.health, 14.0, "level I deals 6");
    assert_eq!(instant_amount(INSTANT_DAMAGE_BASE, 1), 12.0);
    assert!(p.effects.all().is_empty(), "an instant effect is not kept");
  }

  #[test]
  fn r547_an_instant_dose_acts_at_its_strength_rounded_half_up() {
    // floor(strength x amount + 0.5): a cloud's 0.5 gives 2 of 4, a
    // splash at 0.3 gives floor(1.2 + 0.5) = 1 of 4.
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    p.health = 5.0;
    let dose = |strength: f64| Dose::Instant {
      effect: StatusEffect::InstantHealth,
      amplifier: 0,
      strength,
    };
    p.apply_dose(dose(0.5), &mut w, &mut rng);
    assert_eq!(p.health, 7.0, "half of 4");
    p.apply_dose(dose(0.3), &mut w, &mut rng);
    assert_eq!(p.health, 8.0, "0.3 of 4 rounds to 1");
    p.apply_dose(dose(1.0), &mut w, &mut rng);
    assert_eq!(p.health, 12.0, "strength 1 is the whole 4");
    let harm = Dose::Instant {
      effect: StatusEffect::InstantDamage,
      amplifier: 1,
      strength: 0.5,
    };
    p.apply_dose(harm, &mut w, &mut rng);
    assert_eq!(p.health, 6.0, "half of 12 is 6");
  }

  #[test]
  fn r547_a_timed_dose_merges_and_an_arrow_dose_of_an_instant_acts_once() {
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    let timed = |amplifier: u8, ticks: u32| Dose::Timed {
      effect: StatusEffect::Strength,
      amplifier,
      ticks,
    };
    p.apply_dose(timed(0, 100), &mut w, &mut rng);
    p.apply_dose(timed(1, 40), &mut w, &mut rng);
    let top = p.effects.get(StatusEffect::Strength).expect("active");
    assert_eq!((top.amplifier, top.duration), (1, Some(40)));
    assert!(top.hidden.is_some(), "the longer weaker one waits under it");
    p.health = 4.0;
    let arrow = Dose::Timed {
      effect: StatusEffect::InstantHealth,
      amplifier: 0,
      ticks: 1,
    };
    p.apply_dose(arrow, &mut w, &mut rng);
    assert_eq!(p.health, 8.0, "it acted once at strength 1");
    assert!(p.effects.get(StatusEffect::InstantHealth).is_none());
  }

  #[test]
  fn r547_drinking_applies_every_effect_of_the_type_and_the_custom_ones() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    let turtle =
      PotionType::new(PotionBase::TurtleMaster, PotionTier::Normal);
    let custom = haiku_content::CustomPotion {
      color: None,
      effects: vec![PotionEffect {
        effect: StatusEffect::Luck,
        amplifier: 1,
        ticks: 600,
      }],
    };
    let potion = ItemStack::of(ItemKind::Potion, 1, c)
      .with_potion(turtle, c)
      .with_custom_potion(custom, c);
    *p.inventory.hand_mut(Hand::Main) = Some(potion);
    let input = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    for _ in 0..=DRINK_TICKS {
      issue_lava_tick(&mut p, &mut w, &input);
    }
    let slow = p.effects.get(StatusEffect::Slowness).expect("Slowness");
    assert_eq!((slow.amplifier, slow.duration), (3, Some(400)));
    let resist = p.effects.get(StatusEffect::Resistance).expect("resists");
    assert_eq!(resist.amplifier, 2);
    let luck = p.effects.get(StatusEffect::Luck).expect("the custom effect");
    assert_eq!((luck.amplifier, luck.duration), (1, Some(600)));
  }

  #[test]
  fn spec_10_11_drinking_a_potion_takes_its_time_and_gives_its_duration() {
    // [L2640] drink 1.6 s (32 ticks); [L2696] a Glass Bottle is left;
    // [L4980] Night Vision base lasts 3,600 ticks.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    let night = PotionType::new(PotionBase::NightVision, PotionTier::Normal);
    let potion = ItemStack::of(ItemKind::Potion, 1, c).with_potion(night, c);
    *p.inventory.hand_mut(Hand::Main) = Some(potion);
    let input = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    // The first tick starts the drink with a count of 0, so the drink
    // ends on the tick that brings the count to DRINK_TICKS.
    issue_lava_tick(&mut p, &mut w, &input);
    for _ in 1..DRINK_TICKS {
      issue_lava_tick(&mut p, &mut w, &input);
    }
    assert!(p.effects.get(StatusEffect::NightVision).is_none(), "not yet");
    issue_lava_tick(&mut p, &mut w, &input);
    let effect = p.effects.get(StatusEffect::NightVision).expect("drunk");
    assert_eq!(effect.duration, Some(3600), "3:00 at amplifier 0");
    assert_eq!(effect.amplifier, 0);
    let held = p.inventory.hand(Hand::Main).map(|s| s.item);
    assert_eq!(held, Some(c.items.id(ItemKind::GlassBottle)));
  }

  #[test]
  fn issue_hunger_eating_needs_the_use_button_held() {
    // Spec 9.3.5: a meal runs while the use button is held. A press alone
    // starts no meal, and the same press with the hold starts one.
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    let apple = ItemKind::Food(haiku_content::FoodKind::Apple);
    let stack = ItemStack::of(apple, 2, Content::get());
    *p.inventory.hand_mut(Hand::Main) = Some(stack);
    let press = PlayerInput {
      use_item: true,
      ..PlayerInput::default()
    };
    issue_lava_tick(&mut p, &mut w, &press);
    assert!(p.using.is_none(), "a press alone started a meal");
    let held = PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    };
    issue_lava_tick(&mut p, &mut w, &held);
    assert!(p.using.is_some(), "the held press started no meal");
  }

  /// A player with a bow in hand and `arrows` arrows in slot 9.
  fn r553_archer(arrows: u8) -> Player {
    let c = Content::get();
    let mut p = issue_hunger_player();
    *p.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(ItemKind::Bow, 1, c));
    if arrows > 0 {
      *p.inventory.slot_mut(9) =
        Some(ItemStack::of(ItemKind::Arrow, arrows, c));
    }
    p
  }

  /// Holds the bow drawn for `ticks` ticks of `p` in `w`, lets go, and
  /// returns the shots.
  fn r553_shoot(
    p: &mut Player,
    w: &mut World,
    ticks: usize,
  ) -> Vec<BowShot> {
    let mut entities = BlockEntities::new();
    let mut rng = Rng::new(553);
    let mut shots = Vec::new();
    // The tick of the press begins the draw at 0, so a draw of n ticks is
    // the press, n - 1 ticks held, and the tick of the release.
    for tick in 0..=ticks {
      let input = match tick {
        0 => r503_press(),
        t if t < ticks => r503_hold(),
        _ => PlayerInput::default(),
      };
      let mut ctx = PlayerTickContext {
        world: w,
        block_entities: &mut entities,
        target: None,
        entity_boxes: &[],
        rng: &mut rng,
        enchant_seed: 0,
      };
      for event in p.tick(&input, &mut ctx) {
        if let PlayerEvent::ArrowShot { shot } = event {
          shots.push(shot);
        }
      }
    }
    shots
  }

  #[test]
  fn r553_a_bow_shoots_when_the_button_is_let_go() {
    let mut w = issue_hunger_floor(1);
    let mut p = r553_archer(5);
    let arrow = Content::get().items.id(ItemKind::Arrow);
    let shots = r553_shoot(&mut p, &mut w, 20);
    assert_eq!(shots.len(), 1);
    assert!((shots[0].velocity.length() - 3.0).abs() < 1e-9);
    assert!(shots[0].critical && shots[0].pickup);
    assert_eq!(shots[0].pos, p.eye_pos());
    assert_eq!(p.inventory.count(arrow), 4);
    let bow = p.inventory.hand(Hand::Main).expect("the bow stays");
    assert_eq!(bow.damage, 1);
    // A half draw is slower and not critical.
    let half = r553_shoot(&mut p, &mut w, 10);
    assert!((half[0].velocity.length() - 1.25).abs() < 1e-9);
    assert!(!half[0].critical);
    // A tap fires nothing and costs nothing.
    assert!(r553_shoot(&mut p, &mut w, 2).is_empty());
    assert_eq!(p.inventory.count(arrow), 3);
    assert!(p.using.is_none());
  }

  #[test]
  fn r553_a_bow_without_arrows_is_not_drawn() {
    let mut w = issue_hunger_floor(1);
    let mut p = r553_archer(0);
    assert!(r553_shoot(&mut p, &mut w, 20).is_empty());
    // Creative needs none, and wears and takes nothing.
    let mut p = r553_archer(2);
    p.set_game_mode(GameMode::Creative);
    let shots = r553_shoot(&mut p, &mut w, 20);
    assert_eq!(shots.len(), 1);
    assert!(!shots[0].pickup);
    let arrow = Content::get().items.id(ItemKind::Arrow);
    assert_eq!(p.inventory.count(arrow), 2);
    assert_eq!(p.inventory.hand(Hand::Main).expect("a bow").damage, 0);
  }

  #[test]
  fn r553_the_enchantments_of_the_bow_ride_on_the_shot() {
    let mut w = issue_hunger_floor(1);
    let mut p = r553_archer(1);
    let c = Content::get();
    *p.inventory.hand_mut(Hand::Main) = Some(
      ItemStack::of(ItemKind::Bow, 1, c).with_enchants(
        vec![
          (Enchantment::Power, 3),
          (Enchantment::Punch, 2),
          (Enchantment::Flame, 1),
          (Enchantment::Infinity, 1),
        ],
        c,
      ),
    );
    let shots = r553_shoot(&mut p, &mut w, 20);
    assert_eq!((shots[0].power, shots[0].punch), (3, 2));
    assert!(shots[0].flame);
    assert!(!shots[0].pickup, "Infinity makes no arrows");
    assert_eq!(p.inventory.count(c.items.id(ItemKind::Arrow)), 1);
  }

  #[test]
  fn r553_a_bow_that_leaves_the_hand_does_not_fire() {
    let mut w = issue_hunger_floor(1);
    let mut p = r553_archer(5);
    issue_lava_tick(&mut p, &mut w, &r503_press());
    for _ in 0..20 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    assert!(p.using.is_some(), "the bow is drawn");
    let taken = p.inventory.hand_mut(Hand::Main).take();
    assert!(taken.is_some());
    issue_lava_tick(&mut p, &mut w, &PlayerInput::default());
    assert!(p.using.is_none());
    let arrow = Content::get().items.id(ItemKind::Arrow);
    assert_eq!(p.inventory.count(arrow), 5, "no arrow left");
  }

  /// The input of a tick that presses and holds the use button, with
  /// the repeat `every` (R562).
  fn r562_press(every: Option<u32>) -> PlayerInput {
    PlayerInput {
      use_repeat: every,
      ..r503_press()
    }
  }

  /// The input of a tick that keeps the use button held, with the
  /// repeat `every` (R562).
  fn r562_hold(every: Option<u32>) -> PlayerInput {
    PlayerInput {
      use_repeat: every,
      ..r503_hold()
    }
  }

  /// The hunger floor with a stone at (8, 2, 12), which is in view of
  /// `issue_hunger_player` 3.5 blocks ahead (R562). Three stones fit
  /// between it and the player, at z 11, 10 and 9.
  fn r562_wall() -> World {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let stone = c.blocks.default_state(BlockKind::Rock(RockKind::Stone));
    issue_lava_set(&mut w, BlockPos::new(8, 2, 12), stone);
    w
  }

  /// `count` stones as one stack (R562).
  fn r562_stones(count: u8) -> ItemStack {
    let stone = ItemKind::Block(BlockKind::Rock(RockKind::Stone));
    ItemStack::of(stone, count, Content::get())
  }

  /// The number of items in `hand` of `p` (R562).
  fn r562_count(p: &Player, hand: Hand) -> u8 {
    p.inventory.hand(hand).map_or(0, |s| s.count)
  }

  /// The ticks, counted from the press at 0, on which a stone left the
  /// main hand of a player who holds the use button before `r562_wall`
  /// for `ticks` ticks with the repeat `every` (R562).
  fn r562_placing_ticks(every: Option<u32>, ticks: u32) -> Vec<u32> {
    let mut w = r562_wall();
    let mut p = issue_hunger_player();
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    let mut placed = Vec::new();
    for tick in 0..ticks {
      let input = if tick == 0 {
        r562_press(every)
      } else {
        r562_hold(every)
      };
      let before = r562_count(&p, Hand::Main);
      issue_lava_tick(&mut p, &mut w, &input);
      if r562_count(&p, Hand::Main) < before {
        placed.push(tick);
      }
    }
    placed
  }

  /// Runs the item use of one tick of `input` for `p` in `w`, with the
  /// block `hit` in view (R562).
  fn r562_use(
    p: &mut Player,
    w: &mut World,
    input: &PlayerInput,
    hit: Option<BlockHit>,
  ) {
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
    let mut events = Vec::new();
    p.apply_item_use(input, hit, &mut ctx, &mut events);
  }

  /// The top face of the cell `pos`, as a block in view (R562).
  fn r562_top(pos: BlockPos) -> Option<BlockHit> {
    let point = Vec3::new(
      f64::from(pos.x) + 0.5,
      f64::from(pos.y) + 1.0,
      f64::from(pos.z) + 0.5,
    );
    Some(BlockHit {
      pos,
      face: Direction::Up,
      point,
    })
  }

  #[test]
  fn r562_a_mouse_hold_places_on_the_press_and_every_fourth_tick() {
    // The owner's issue right_click: 5 blocks a second on a mouse button,
    // which is one every fourth tick.
    assert_eq!(r562_placing_ticks(Some(4), 12), vec![0, 4, 8]);
  }

  #[test]
  fn r562_a_key_hold_places_on_every_tick() {
    // The owner's issue right_click: 20 blocks a second on a keyboard key.
    assert_eq!(r562_placing_ticks(Some(1), 3), vec![0, 1, 2]);
  }

  #[test]
  fn r562_a_hold_without_a_repeat_places_on_the_press_only() {
    assert_eq!(r562_placing_ticks(None, 12), vec![0]);
  }

  #[test]
  #[should_panic(expected = "at least one tick")]
  fn r562_a_repeat_of_zero_ticks_is_refused() {
    // The tick after the press is the first that reads the period.
    r562_placing_ticks(Some(0), 2);
  }

  #[test]
  fn r562_a_held_button_does_not_flap_a_trapdoor_or_build_on_it() {
    let c = Content::get();
    let mut w = r456_world();
    // Mid chunk, so the neighbours of the toggled cell are loaded.
    let pos = BlockPos::new(8, 11, 8);
    let oak = haiku_content::WoodType::Oak;
    let trapdoor = c.blocks.default_state(BlockKind::WoodTrapdoor(oak));
    issue_lava_set(&mut w, pos, trapdoor);
    let mut p = player(GameMode::Survival);
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    let hit = r562_top(pos);
    let open = |w: &World| {
      let state = w.block(pos).expect("the cell lies in a loaded chunk");
      c.blocks.value(state, PropertyKey::Open)
    };
    assert_eq!(open(&w), Some(0), "a new trapdoor is shut");
    r562_use(&mut p, &mut w, &r562_press(Some(1)), hit);
    assert_eq!(open(&w), Some(1), "the press opens it");
    // Every tick is looked at: two flaps would leave it open again.
    for _ in 0..12 {
      r562_use(&mut p, &mut w, &r562_hold(Some(1)), hit);
      assert_eq!(open(&w), Some(1), "the hold flapped the trapdoor");
    }
    assert_eq!(r562_count(&p, Hand::Main), 64, "the hold built on it");
  }

  #[test]
  fn r562_a_held_button_opens_a_table_once() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let pos = BlockPos::new(8, 1, 8);
    let table = c.blocks.default_state(BlockKind::CraftingTable);
    issue_lava_set(&mut w, pos, table);
    let mut p = player(GameMode::Survival);
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    let hit = r562_top(pos);
    r562_use(&mut p, &mut w, &r562_press(Some(1)), hit);
    assert!(p.menu.is_some(), "the press opens the table");
    // The screen is closed with the button still down.
    p.menu = None;
    for _ in 0..12 {
      r562_use(&mut p, &mut w, &r562_hold(Some(1)), hit);
    }
    assert!(p.menu.is_none(), "the hold opened the table again");
    assert_eq!(r562_count(&p, Hand::Main), 64, "the hold built on it");
  }

  #[test]
  fn r562_a_hold_that_began_in_the_air_places_when_a_block_comes_in_view() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = player(GameMode::Survival);
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    let floor = r562_top(BlockPos::new(8, 0, 8));
    r562_use(&mut p, &mut w, &r562_press(Some(4)), None);
    for _ in 0..3 {
      r562_use(&mut p, &mut w, &r562_hold(Some(4)), floor);
    }
    assert_eq!(r562_count(&p, Hand::Main), 64, "placed before its time");
    r562_use(&mut p, &mut w, &r562_hold(Some(4)), floor);
    assert_eq!(r562_count(&p, Hand::Main), 63, "the fourth tick places");
    let state = w
      .block(BlockPos::new(8, 1, 8))
      .expect("the cell lies in a loaded chunk");
    let stone = BlockKind::Rock(RockKind::Stone);
    assert_eq!(c.blocks.kind_of(state), stone, "the stone is on the floor");
  }

  #[test]
  fn r562_a_hold_whose_press_the_player_never_saw_places_nothing() {
    // The hold after an entity took the press, and the hold that comes
    // back when a screen closes under a button still down.
    let mut w = issue_hunger_floor(1);
    let mut p = player(GameMode::Survival);
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    let floor = r562_top(BlockPos::new(8, 0, 8));
    for _ in 0..8 {
      r562_use(&mut p, &mut w, &r562_hold(Some(1)), floor);
    }
    assert_eq!(r562_count(&p, Hand::Main), 64, "a hold without a press");
  }

  #[test]
  fn r562_a_hold_that_eats_places_no_off_hand_block_even_when_full() {
    // One apple takes 32 ticks and fills the last point of hunger, so no
    // second meal begins. The hold that ate still places nothing.
    let mut w = r562_wall();
    let mut p = issue_hunger_player();
    p.food.level = 19;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(1));
    *p.inventory.hand_mut(Hand::Off) = Some(r562_stones(64));
    issue_lava_tick(&mut p, &mut w, &r562_press(Some(1)));
    for _ in 0..59 {
      issue_lava_tick(&mut p, &mut w, &r562_hold(Some(1)));
    }
    assert_eq!(r562_count(&p, Hand::Main), 0, "the apple is eaten");
    assert_eq!(r562_count(&p, Hand::Off), 64, "a stone after the meal");
  }

  #[test]
  fn r562_a_drawn_bow_places_no_off_hand_block() {
    let mut w = r562_wall();
    let mut p = r553_archer(5);
    *p.inventory.hand_mut(Hand::Off) = Some(r562_stones(64));
    issue_lava_tick(&mut p, &mut w, &r562_press(Some(1)));
    for _ in 0..20 {
      issue_lava_tick(&mut p, &mut w, &r562_hold(Some(1)));
    }
    assert!(p.using.is_some(), "the bow is drawn");
    assert_eq!(r562_count(&p, Hand::Off), 64, "the draw placed a stone");
  }

  /// How often `p` touches a tally gate in the tick in which he presses the
  /// use button (R695).
  fn r695_touches(p: &mut Player, w: &mut World) -> usize {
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
    let events = p.tick(&r503_press(), &mut ctx);
    let touch = |e: &&PlayerEvent| {
      matches!(e, PlayerEvent::TallyTouched { .. })
    };
    events.iter().filter(touch).count()
  }

  #[test]
  fn r695_a_shield_rises_and_a_bow_is_drawn_before_a_shut_tally_gate() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let at = BlockPos::new(8, 2, 12);
    let gate = c.blocks.default_state(BlockKind::TallyGate);
    issue_lava_set(&mut w, at, gate);
    let mut p = issue_hunger_player();
    let aim = p.block_hit(&w).expect("the gate is within his reach");
    assert_eq!(aim.pos, at);
    assert_eq!(r695_touches(&mut p, &mut w), 1, "once for two hands");
    assert!(p.using.is_none());
    issue_lava_tick(&mut p, &mut w, &PlayerInput::default());
    let shield = ItemStack::of(ItemKind::Shield, 1, c);
    *p.inventory.hand_mut(Hand::Off) = Some(shield);
    assert_eq!(r695_touches(&mut p, &mut w), 0, "the shield goes first");
    let using = p.using.expect("the shield is raised");
    assert_eq!(using.kind, haiku_content::ItemUse::Block);
    let mut archer = r553_archer(5);
    assert_eq!(r695_touches(&mut archer, &mut w), 0, "the bow goes first");
    assert!(archer.using.is_some(), "the bow is drawn");
  }

  #[test]
  fn r562_a_death_ends_the_placing_of_the_hold() {
    // The inventory is kept and the button stays down through the death
    // and the respawn, which is made by hand here. The press placed, so
    // the hold would go on placing.
    let mut w = r562_wall();
    w.rules.keep_inventory = true;
    let mut p = issue_hunger_player();
    *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
    issue_lava_tick(&mut p, &mut w, &r562_press(Some(1)));
    assert_eq!(r562_count(&p, Hand::Main), 63, "the press places");
    p.dead = true;
    p.last_hurt = Some(DamageType::PlayerAttack);
    issue_lava_tick(&mut p, &mut w, &r562_hold(Some(1)));
    assert_eq!(r562_count(&p, Hand::Main), 63, "the stones are kept");
    p.dead = false;
    for _ in 0..4 {
      issue_lava_tick(&mut p, &mut w, &r562_hold(Some(1)));
    }
    assert_eq!(r562_count(&p, Hand::Main), 63, "placed after the death");
  }

  /// Keeps the use button held, without a repeat, until `p` dies inside
  /// its own tick (R562).
  fn r562_hold_until_dead(p: &mut Player, w: &mut World) {
    for _ in 0..60 {
      issue_lava_tick(p, w, &r562_hold(None));
      if p.dead {
        return;
      }
    }
    panic!("the player outlived the 60 ticks");
  }

  #[test]
  fn r562_a_death_inside_the_tick_ends_the_placing_of_the_hold() {
    // With the rule for an immediate respawn on, the session respawns
    // the player in the tick that killed him, so no tick runs while he
    // is dead. A withering kills at the first check of the tick, a burn
    // at the second. The respawn is made by hand here.
    for burns in [false, true] {
      let mut w = r562_wall();
      w.rules.keep_inventory = true;
      w.rules.natural_regeneration = false;
      let mut p = issue_hunger_player();
      *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
      issue_lava_tick(&mut p, &mut w, &r562_press(Some(1)));
      assert_eq!(r562_count(&p, Hand::Main), 63, "the press places");
      p.health = 1.0;
      if burns {
        p.body.fire_ticks = 60;
      } else {
        p.wither();
      }
      r562_hold_until_dead(&mut p, &mut w);
      assert_eq!(r562_count(&p, Hand::Main), 63, "the stones are kept");
      p.dead = false;
      p.health = 20.0;
      for _ in 0..4 {
        issue_lava_tick(&mut p, &mut w, &r562_hold(Some(1)));
      }
      let left = r562_count(&p, Hand::Main);
      assert_eq!(left, 63, "placed after the death, burns: {burns}");
    }
  }

  #[test]
  fn r586_a_death_before_the_move_draws_no_step_twice() {
    // A withering takes its point before the player moves, so the tick
    // that kills him neither moves nor turns him. He walks in a small
    // circle until then.
    let mut w = issue_hunger_floor(1);
    w.rules.natural_regeneration = false;
    let mut p = issue_hunger_player();
    p.health = 1.0;
    p.wither();
    for tick in 0..60_u8 {
      let walk = PlayerInput {
        forward: 1.0,
        yaw: 30.0 * f32::from(tick),
        ..PlayerInput::default()
      };
      issue_lava_tick(&mut p, &mut w, &walk);
      if p.dead {
        break;
      }
      assert_ne!(p.body.prev_pos, p.body.pos, "he walks in tick {tick}");
    }
    assert!(p.dead, "the withering kills");
    assert_eq!(p.body.prev_pos, p.body.pos);
    assert_eq!(p.body.prev_yaw, p.body.yaw);
    assert_eq!(p.body.prev_pitch, p.body.pitch);
    assert_eq!(p.walked_prev, p.walked);
  }

  #[test]
  fn r562_a_hold_places_nothing_in_a_mode_that_may_not_build() {
    // Spec 9.16 (L4535): Adventure and Spectator cannot build. The press
    // finds only air, so it leaves the hold open for placing.
    for mode in [GameMode::Adventure, GameMode::Spectator] {
      let mut w = issue_hunger_floor(1);
      let mut p = player(mode);
      *p.inventory.hand_mut(Hand::Main) = Some(r562_stones(64));
      let floor = r562_top(BlockPos::new(8, 0, 8));
      r562_use(&mut p, &mut w, &r562_press(Some(1)), None);
      for _ in 0..8 {
        r562_use(&mut p, &mut w, &r562_hold(Some(1)), floor);
      }
      let left = r562_count(&p, Hand::Main);
      assert_eq!(left, 64, "a hold in {mode:?} placed a stone");
    }
  }

  /// The input of a tick that presses and holds the use button.
  fn r503_press() -> PlayerInput {
    PlayerInput {
      use_item: true,
      use_held: true,
      ..PlayerInput::default()
    }
  }

  /// The input of a tick that keeps the use button held.
  fn r503_hold() -> PlayerInput {
    PlayerInput {
      use_held: true,
      ..PlayerInput::default()
    }
  }

  /// `count` apples as one stack.
  fn r503_apples(count: u8) -> ItemStack {
    let apple = ItemKind::Food(haiku_content::FoodKind::Apple);
    ItemStack::of(apple, count, Content::get())
  }

  /// Presses the use button and holds it for 60 ticks in all, which is
  /// longer than any meal or drink.
  fn r503_press_and_hold(p: &mut Player, w: &mut World) {
    issue_lava_tick(p, w, &r503_press());
    for _ in 1..60 {
      issue_lava_tick(p, w, &r503_hold());
    }
  }

  #[test]
  fn r503_food_in_the_off_hand_is_eaten_when_the_main_hand_is_empty() {
    // The owner reported that eating did not work from the off hand.
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Off) = Some(r503_apples(2));
    r503_press_and_hold(&mut p, &mut w);
    assert!(p.food.level > 10, "hunger stayed at {}", p.food.level);
    let left = p.inventory.hand(Hand::Off).map_or(0, |s| s.count);
    assert_eq!(left, 1, "one apple of the off hand is eaten");
  }

  #[test]
  fn r503_the_main_hand_meal_comes_before_the_off_hand_one() {
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(2));
    *p.inventory.hand_mut(Hand::Off) = Some(r503_apples(2));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    let using = p.using.expect("a meal began");
    assert_eq!(using.hand, Hand::Main);
    for _ in 1..40 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    let main = p.inventory.hand(Hand::Main).map_or(0, |s| s.count);
    let off = p.inventory.hand(Hand::Off).map_or(0, |s| s.count);
    assert_eq!((main, off), (1, 2), "the main hand's apple is eaten");
  }

  #[test]
  fn r503_a_meal_ends_when_its_food_leaves_the_hand() {
    // The food is taken away during the meal, as a drop does. The meal
    // ends with nothing eaten; before R503 the finish panicked.
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(1));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    for _ in 1..5 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    assert!(p.using.is_some(), "the meal runs");
    *p.inventory.hand_mut(Hand::Main) = None;
    for _ in 5..60 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    assert!(p.using.is_none(), "the meal went on without its food");
    assert_eq!(p.food.level, 10, "a meal without food fed the player");
  }

  #[test]
  fn r503_a_meal_ends_when_other_food_takes_its_place() {
    // Another item in the hand is not the meal that began, so the meal
    // ends and a new one begins with the new food, from its start.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(1));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    for _ in 1..20 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    let bread = ItemKind::Food(haiku_content::FoodKind::Bread);
    *p.inventory.hand_mut(Hand::Main) = Some(ItemStack::of(bread, 1, c));
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    let using = p.using.expect("the new food begins a meal");
    assert_eq!(using.item, c.items.id(bread));
    assert_eq!(using.ticks, 0, "the new meal kept the old meal's time");
  }

  #[test]
  fn r503_a_potion_in_the_off_hand_is_drunk_there() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    let night = PotionType::new(PotionBase::NightVision, PotionTier::Normal);
    let potion = ItemStack::of(ItemKind::Potion, 1, c).with_potion(night, c);
    *p.inventory.hand_mut(Hand::Off) = Some(potion);
    r503_press_and_hold(&mut p, &mut w);
    assert!(p.effects.get(StatusEffect::NightVision).is_some(), "not drunk");
    let held = p.inventory.hand(Hand::Off).map(|s| s.item);
    assert_eq!(held, Some(c.items.id(ItemKind::GlassBottle)));
    assert!(p.inventory.hand(Hand::Main).is_none(), "the main hand changed");
  }

  #[test]
  fn r503_a_shield_in_the_off_hand_is_raised() {
    // Spec L2542: the shield goes into the off hand. A sword in the main
    // hand has no held use, so the press raises the shield.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    *p.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, c));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    let using = p.using.expect("the shield is raised");
    assert_eq!(using.kind, haiku_content::ItemUse::Block);
    assert_eq!(using.hand, Hand::Off);
    issue_lava_tick(&mut p, &mut w, &PlayerInput::default());
    assert!(p.using.is_none(), "the release lowers the shield");
  }

  // Walking while an item is held in use (R563). The owner: "Walking
  // should be significantly slowed whilst eating." The spec names the
  // slow-down (L4049, L2506) and gives no size, so the factor is ours
  // (APPROX). The floor and the player are those of the hunger tests.

  /// The use state of a shield raised in the off hand this tick (R563).
  fn r563_shield_use() -> crate::ItemUseState {
    crate::ItemUseState {
      hand: Hand::Off,
      item: Content::get().items.id(ItemKind::Shield),
      ticks: 0,
      kind: haiku_content::ItemUse::Block,
    }
  }

  /// The distance along +z of the last of `ticks` ticks in which `p`
  /// pushes forward at yaw 0 with the use button held (R563).
  fn r563_walk(p: &mut Player, w: &mut World, ticks: usize) -> f64 {
    let input = PlayerInput {
      forward: 1.0,
      use_held: true,
      ..PlayerInput::default()
    };
    let mut step = 0.0;
    for _ in 0..ticks {
      let from = p.body.pos.z;
      issue_lava_tick(p, w, &input);
      step = p.body.pos.z - from;
    }
    step
  }

  /// The last step of a walker with empty hands on the hunger floor: one
  /// idle tick, as the tick of a press is, and then `r563_walk` (R563).
  fn r563_plain_step(w: &mut World, ticks: usize) -> f64 {
    let mut p = issue_hunger_player();
    issue_lava_tick(&mut p, w, &PlayerInput::default());
    r563_walk(&mut p, w, ticks)
  }

  #[test]
  fn r563_a_meal_slows_the_walk_by_the_use_factor() {
    let mut w = issue_hunger_floor(1);
    let plain = r563_plain_step(&mut w, 20);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(2));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    assert!(p.using.is_some(), "the press began no meal");
    let slow = r563_walk(&mut p, &mut w, 20);
    assert!(p.using.is_some(), "the meal ended during the walk");
    // The walker reaches the 0.22 blocks a tick of Spec 9.6.1.
    assert!((plain - 0.2203).abs() < 0.002, "plain step {plain}");
    assert!(
      (slow - USE_SLOW_FACTOR * plain).abs() < 1e-9,
      "the eater moved {slow} a tick and the walker {plain}"
    );
  }

  #[test]
  fn r563_a_drink_a_drawn_bow_and_a_raised_shield_slow_alike() {
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let plain = r563_plain_step(&mut w, 10);
    let night = PotionType::new(PotionBase::NightVision, PotionTier::Normal);
    let potion = ItemStack::of(ItemKind::Potion, 1, c).with_potion(night, c);
    let mut drinker = issue_hunger_player();
    *drinker.inventory.hand_mut(Hand::Main) = Some(potion);
    let mut guard = issue_hunger_player();
    *guard.inventory.hand_mut(Hand::Off) =
      Some(ItemStack::of(ItemKind::Shield, 1, c));
    let users = [
      (haiku_content::ItemUse::DrinkPotion, drinker),
      (haiku_content::ItemUse::DrawBow, r553_archer(5)),
      (haiku_content::ItemUse::Block, guard),
    ];
    for (kind, mut p) in users {
      issue_lava_tick(&mut p, &mut w, &r503_press());
      let slow = r563_walk(&mut p, &mut w, 10);
      let using = p.using.expect("the use runs through the walk");
      assert_eq!(using.kind, kind);
      assert!(
        (slow - USE_SLOW_FACTOR * plain).abs() < 1e-9,
        "{kind:?} moved {slow} a tick and the walker {plain}"
      );
    }
  }

  /// The move along +z in the first tick from rest of a player at `feet`
  /// who pushes forward, in flight when `flying` is set and with a shield
  /// raised when `using` is set (R563). The slow-down is the same in
  /// every game mode but spectator, so the player is creative, who may
  /// fly.
  fn r563_first_step(
    w: &mut World,
    feet: Vec3,
    flying: bool,
    using: bool,
  ) -> f64 {
    let mut p = Player::new(feet, GameMode::Creative, Content::get());
    p.abilities.flying = flying;
    if using {
      p.using = Some(r563_shield_use());
    }
    let forward = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    p.apply_movement(&forward, w).moved.z
  }

  /// The first steps of two such players: one with free hands, and one
  /// with the shield raised (R563).
  fn r563_pair(w: &mut World, feet: Vec3, flying: bool) -> (f64, f64) {
    let free = r563_first_step(w, feet, flying, false);
    let held = r563_first_step(w, feet, flying, true);
    (free, held)
  }

  #[test]
  fn r563_the_slow_down_holds_in_air_water_lava_and_flight() {
    // The push of the body in the air and in a fluid is a constant times
    // the input and does not read the speed (`Body::walk`), so the factor
    // is on the input. A factor on the speed alone would fail here.
    let high = Vec3::new(8.5, 100.0, 8.5);
    let pool = Vec3::new(8.5, 1.0, 8.5);
    let mut air = r363_world();
    let mut water = r525_water_world();
    let mut lava = issue_lava_world();
    let cases = [
      ("the air", r563_pair(&mut air, high, false)),
      ("flight", r563_pair(&mut air, high, true)),
      ("water", r563_pair(&mut water, pool, false)),
      ("lava", r563_pair(&mut lava, pool, false)),
    ];
    for (name, (free, held)) in cases {
      assert!(free > 0.0, "{name}: the free step is {free}");
      assert!(
        (held - USE_SLOW_FACTOR * free).abs() < 1e-12,
        "{name}: {held} with the shield up and {free} without"
      );
    }
    // The rise of flight is not slowed: 0.05 a tick, the flying speed
    // (L4056).
    let mut flyer = Player::new(high, GameMode::Creative, Content::get());
    flyer.abilities.flying = true;
    flyer.using = Some(r563_shield_use());
    let up = PlayerInput {
      jump: true,
      ..PlayerInput::default()
    };
    let rise = flyer.apply_movement(&up, &mut air).moved.y;
    assert!((rise - 0.05).abs() < 1e-12, "the rise is {rise}");
  }

  /// A survival player who stands settled on the hunger floor (R563).
  fn r563_settled(w: &mut World) -> Player {
    let mut p = issue_hunger_player();
    for _ in 0..3 {
      issue_lava_tick(&mut p, w, &PlayerInput::default());
    }
    assert!(p.body.on_ground, "the player did not settle on the floor");
    p
  }

  #[test]
  fn r563_the_use_factor_multiplies_onto_the_sneak_speed() {
    let mut w = issue_hunger_floor(1);
    let forward = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    let mut sneaker = r563_settled(&mut w);
    sneaker.sneaking = true;
    let crept = sneaker.apply_movement(&forward, &mut w).moved.z;
    let mut both = r563_settled(&mut w);
    both.sneaking = true;
    both.using = Some(r563_shield_use());
    let held = both.apply_movement(&forward, &mut w).moved.z;
    // The sneak step from rest is 0.1 times 0.3 (L4048, L4050).
    assert!((crept - 0.03).abs() < 1e-4, "the sneak step is {crept}");
    assert!(
      (held - USE_SLOW_FACTOR * crept).abs() < 1e-12,
      "{held} with the shield up and {crept} without"
    );
  }

  #[test]
  fn r563_letting_go_gives_the_walking_speed_back() {
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    p.food.level = 10;
    *p.inventory.hand_mut(Hand::Main) = Some(r503_apples(2));
    issue_lava_tick(&mut p, &mut w, &r503_press());
    let slow = r563_walk(&mut p, &mut w, 10);
    assert!(p.using.is_some(), "the meal ended during the walk");
    let walk = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    let mut fast = 0.0;
    for _ in 0..10 {
      let from = p.body.pos.z;
      issue_lava_tick(&mut p, &mut w, &walk);
      fast = p.body.pos.z - from;
    }
    assert!(p.using.is_none(), "the release did not end the meal");
    assert!(slow < 0.05, "the eater moved {slow} a tick");
    assert!(fast > 0.21, "after the release the step is {fast}");
  }

  #[test]
  fn r563_a_rider_in_a_boat_steers_at_full_strength() {
    // The slow-down is of the walk. The oars are not slowed (APPROX).
    let mut w = r363_world();
    let mut p = player(GameMode::Survival);
    p.board(EntityId(7), Vec3::new(8.5, 100.0, 8.5));
    p.using = Some(r563_shield_use());
    let forward = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    p.apply_movement(&forward, &mut w);
    assert_eq!(p.steer, (1.0, 0.0));
  }

  #[test]
  fn r563_a_spectator_is_not_slowed() {
    // A spectator cannot use an item (L4177). A press still gives one a
    // use state, which must not slow the flight.
    let mut air = r363_world();
    let high = Vec3::new(8.5, 100.0, 8.5);
    let forward = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    let mut free = Player::new(high, GameMode::Spectator, Content::get());
    let plain = free.apply_movement(&forward, &mut air).moved.z;
    let mut held = Player::new(high, GameMode::Spectator, Content::get());
    held.using = Some(r563_shield_use());
    let step = held.apply_movement(&forward, &mut air).moved.z;
    // The level flight of a spectator is 0.05 a tick from rest (L4056).
    assert!((plain - 0.05).abs() < 1e-12, "the free step is {plain}");
    assert_eq!(step, plain);
  }

  /// A survival player who wears the helmet of a kit and has its bow in the
  /// off hand, coal, and an open crafting table with sticks and a sword of
  /// the kit in the grid and its axe on the cursor (R535, R666).
  fn kit_carrier(c: &Content) -> Player {
    let mut p = player(GameMode::Survival);
    let helmet = ItemKind::Armor(ArmorPiece::Helmet, ArmorMaterial::Iron);
    let head = PlayerInventory::ARMOR.start;
    let cursed =
      |kind: ItemKind| ItemStack::of(kind, 1, c).with_vanishing(c);
    let tool = |kind: ToolKind| ItemKind::Tool(kind, ToolMaterial::Iron);
    *p.inventory.slot_mut(head) = Some(cursed(helmet));
    *p.inventory.slot_mut(PlayerInventory::OFFHAND) =
      Some(cursed(ItemKind::Bow));
    *p.inventory.slot_mut(0) = Some(ItemStack::of(ItemKind::Coal, 5, c));
    let mut table = Menu::crafting_table();
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(1);
    let stage = [
      (20, cursed(tool(ToolKind::Sword)), 1),
      (21, ItemStack::of(ItemKind::Stick, 3, c), 2),
      (22, cursed(tool(ToolKind::Axe)), 0),
    ];
    for (slot, stack, cell) in stage {
      *p.inventory.slot_mut(slot) = Some(stack);
      let lift = ClickAction::Primary(SlotRef::Player(slot));
      table.click(lift, &mut p.inventory, &mut blocks, c, &mut rng);
      if cell > 0 {
        let put = ClickAction::Primary(SlotRef::Grid(cell - 1));
        table.click(put, &mut p.inventory, &mut blocks, c, &mut rng);
      }
    }
    p.menu = Some(table);
    p
  }

  /// Kills `p` and returns the drops of its death event.
  fn die(p: &mut Player, w: &mut World) -> Vec<ItemStack> {
    // R560: the blow is of a type that ignores armour. A blow that armour
    // reduces would wear the helmet of a kit by 250 points and break it, so
    // that it could no longer vanish at the death, which these tests are
    // about.
    let src = DamageSource::new(DamageType::Generic);
    p.hurt(&src, 1000.0, w, &mut Rng::new(0));
    assert!(p.dead);
    let mut events = Vec::new();
    p.report_death(w, &mut events);
    events
      .into_iter()
      .find_map(|e| match e {
        PlayerEvent::Died { drops, .. } => Some(drops),
        _ => None,
      })
      .expect("the death is reported")
  }

  #[test]
  fn r597_l3_milk_is_drunk_in_its_time_and_takes_the_icons_at_once() {
    // [L2692] A Milk Bucket is drunk in 1.6 s (32 ticks), removes every
    // effect and leaves a Bucket. L3 drinks it 2 seconds into the 140
    // ticks of Weakness of a tulip stew. Let go a tick early, it does
    // nothing.
    let c = Content::get();
    let idle = PlayerInput::default();
    let mut w = issue_hunger_floor(1);
    let cases = [
      (Hand::Main, DRINK_TICKS),
      (Hand::Off, DRINK_TICKS),
      (Hand::Main, DRINK_TICKS - 1),
    ];
    for (hand, held) in cases {
      let mut p = issue_hunger_player();
      p.effects.add(timed_effect(StatusEffect::Weakness, 0, 140));
      for _ in 0..40 {
        issue_lava_tick(&mut p, &mut w, &idle);
      }
      p.wither();
      let milk = ItemStack::of(ItemKind::MilkBucket, 1, c);
      *p.inventory.hand_mut(hand) = Some(milk);
      issue_lava_tick(&mut p, &mut w, &r503_press());
      for tick in 0..held {
        assert!(p.using.is_some(), "no drink after {tick} ticks");
        let shown = p.shown_effects(true);
        assert!(!shown.is_empty(), "removed after {tick} ticks");
        issue_lava_tick(&mut p, &mut w, &r503_hold());
      }
      let drunk = held == DRINK_TICKS;
      assert_eq!(p.shown_effects(true).is_empty(), drunk, "and none in red");
      assert_eq!(p.is_withered(), !drunk);
      issue_lava_tick(&mut p, &mut w, &idle);
      assert!(p.using.is_none(), "the drink is over");
      let left = if drunk {
        ItemKind::Bucket
      } else {
        ItemKind::MilkBucket
      };
      let item = p.inventory.hand(hand).map(|s| s.item);
      assert_eq!(item, Some(c.items.id(left)));
    }
  }

  #[test]
  fn r597_l7_a_dead_player_shows_no_effect_and_a_totem_shows_its_own() {
    let c = Content::get();
    let mut w = r363_world();
    // One effect that runs on, and one that has just run out.
    let affected = || {
      let mut p = player(GameMode::Survival);
      p.effects.add(timed_effect(StatusEffect::Speed, 0, 200));
      p.effects.add(timed_effect(StatusEffect::Luck, 0, 1));
      p.effects.tick(false);
      p
    };
    let names = |p: &Player, lingering: bool| -> Vec<StatusEffect> {
      p.shown_effects(lingering).iter().map(|e| e.effect).collect()
    };
    let mut p = affected();
    let both = [StatusEffect::Speed, StatusEffect::Luck];
    assert_eq!(names(&p, true), both);
    assert_eq!(names(&p, false), [StatusEffect::Speed], "the switch is off");
    die(&mut p, &mut w);
    assert!(names(&p, true).is_empty());
    // A totem removes the Speed, which leaves nothing, and gives three.
    let mut p = affected();
    let totem = ItemStack::of(ItemKind::TotemOfUndying, 1, c);
    *p.inventory.hand_mut(Hand::Main) = Some(totem);
    let src = DamageSource::new(DamageType::Magic);
    p.hurt(&src, 100.0, &mut w, &mut Rng::new(0));
    let after = names(&p, false);
    assert_eq!(after.len(), 3);
    assert!(!after.contains(&StatusEffect::Speed));
    assert!(!names(&p, true).contains(&StatusEffect::Speed));
  }

  #[test]
  fn r666_the_gear_of_a_kit_vanishes_on_death_and_the_rest_drops() {
    let c = Content::get();
    let mut w = r363_world();
    let mut p = kit_carrier(c);
    let drops = die(&mut p, &mut w);
    let kinds: Vec<_> = drops.iter().map(|s| s.def(c).kind).collect();
    // R572: the screen ends with the death, so the three plain sticks of
    // the grid drop with the inventory.
    assert_eq!(
      kinds,
      vec![ItemKind::Coal, ItemKind::Stick],
      "the coal and the plain sticks drop"
    );
    assert_eq!(drops[1].count, 3, "the plain sticks of the grid");
    assert!(p.inventory.take_all().is_empty(), "nothing is left with him");
    let table = p.menu.as_ref().expect("the session closes the menu");
    assert!(table.cursor.is_none(), "the axe on the cursor is gone");
    let blocks = BlockEntities::new();
    let cell = |i: usize| {
      table.stack(SlotRef::Grid(i), &p.inventory, &blocks, c)
    };
    assert!(cell(0).is_none(), "and the sword in the grid");
    assert!(cell(1).is_none(), "the plain sticks left the grid");
  }

  #[test]
  fn r572_a_death_drops_what_the_open_screen_holds() {
    // Spec 9.9.1 (L4137): the inventory contents drop. The cursor stack
    // and the grid of the open screen are the player's too.
    let c = Content::get();
    let mut w = r363_world();
    let mut p = issue_hunger_player();
    let mut screen = Menu::inventory();
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(1);
    let stage = [
      (20, ItemStack::of(ItemKind::Diamond, 7, c), 1),
      (21, ItemStack::of(ItemKind::Stick, 4, c), 0),
    ];
    for (slot, stack, cell) in stage {
      *p.inventory.slot_mut(slot) = Some(stack);
      let lift = ClickAction::Primary(SlotRef::Player(slot));
      screen.click(lift, &mut p.inventory, &mut blocks, c, &mut rng);
      if cell > 0 {
        let put = ClickAction::Primary(SlotRef::Grid(cell - 1));
        screen.click(put, &mut p.inventory, &mut blocks, c, &mut rng);
      }
    }
    assert!(screen.cursor.is_some(), "the sticks are on the cursor");
    p.menu = Some(screen);
    let drops = die(&mut p, &mut w);
    let count = |kind: ItemKind| -> u32 {
      drops
        .iter()
        .filter(|s| s.def(c).kind == kind)
        .map(|s| u32::from(s.count))
        .sum()
    };
    assert_eq!(count(ItemKind::Diamond), 7, "the grid stack drops");
    assert_eq!(count(ItemKind::Stick), 4, "the cursor stack drops");
    let left = p.menu.as_ref().expect("the session closes the menu");
    assert!(left.cursor.is_none(), "the cursor is empty");
    let held = left.stack(SlotRef::Grid(0), &p.inventory, &blocks, c);
    assert!(held.is_none(), "the grid is empty");
    assert!(p.inventory.take_all().is_empty(), "nothing is kept");
  }

  #[test]
  fn r572_a_kept_inventory_takes_back_what_the_screen_holds() {
    let c = Content::get();
    let mut w = r363_world();
    w.rules.keep_inventory = true;
    let mut p = issue_hunger_player();
    let mut screen = Menu::inventory();
    let mut blocks = BlockEntities::new();
    let mut rng = Rng::new(1);
    *p.inventory.slot_mut(20) = Some(ItemStack::of(ItemKind::Diamond, 7, c));
    let lift = ClickAction::Primary(SlotRef::Player(20));
    screen.click(lift, &mut p.inventory, &mut blocks, c, &mut rng);
    p.menu = Some(screen);
    let drops = die(&mut p, &mut w);
    assert!(drops.is_empty(), "a kept inventory drops nothing");
    let diamond = c.items.id(ItemKind::Diamond);
    assert_eq!(p.inventory.count(diamond), 7, "the cursor stack is kept");
    let left = p.menu.as_ref().expect("the session closes the menu");
    assert!(left.cursor.is_none(), "the cursor is empty");
  }

  /// `count` items of the food `kind` as one stack (R572).
  fn r572_food(kind: haiku_content::FoodKind, count: u8) -> ItemStack {
    ItemStack::of(ItemKind::Food(kind), count, Content::get())
  }

  #[test]
  fn r572_an_eaten_stew_leaves_its_bowl_in_the_hand() {
    // [L2390] stews and soups turn into a Bowl.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let stew = r572_food(haiku_content::FoodKind::MushroomStew, 1);
    for hand in [Hand::Main, Hand::Off] {
      let mut p = issue_hunger_player();
      p.food.level = 10;
      *p.inventory.hand_mut(hand) = Some(stew.clone());
      r503_press_and_hold(&mut p, &mut w);
      assert!(p.food.level > 10, "the stew is not eaten");
      let held = p.inventory.hand(hand).map(|s| (s.item, s.count));
      assert_eq!(held, Some((c.items.id(ItemKind::Bowl), 1)));
    }
  }

  #[test]
  fn r572_a_honey_bottle_cures_poison_and_gives_its_bottle_back() {
    // [L2664][L2693] it removes Poison only; [L2390] it turns into a
    // Glass Bottle. A stack keeps its hand, so the bottle goes beside it.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    let honey = r572_food(haiku_content::FoodKind::HoneyBottle, 3);
    *p.inventory.hand_mut(Hand::Main) = Some(honey);
    for effect in [StatusEffect::Poison, StatusEffect::FireResistance] {
      p.effects.add(timed_effect(effect, 0, 5000));
    }
    r503_press_and_hold(&mut p, &mut w);
    assert!(p.effects.get(StatusEffect::Poison).is_none(), "still poisoned");
    assert!(p.effects.get(StatusEffect::FireResistance).is_some());
    let left = p.inventory.hand(Hand::Main).map(|s| s.count);
    assert_eq!(left, Some(2), "one bottle of honey is drunk");
    let glass = c.items.id(ItemKind::GlassBottle);
    assert_eq!(p.inventory.count(glass), 1, "its bottle is kept");
  }

  #[test]
  fn r572_a_suspicious_stew_gives_the_effect_of_its_flower() {
    // [L2853] Oxeye Daisy: Regeneration for 140 ticks.
    let c = Content::get();
    let mut w = issue_hunger_floor(1);
    let mut p = issue_hunger_player();
    let mut stew = r572_food(haiku_content::FoodKind::SuspiciousStew, 1);
    stew.stew_effects = vec![(StatusEffect::Regeneration, 140)];
    *p.inventory.hand_mut(Hand::Main) = Some(stew);
    r503_press_and_hold(&mut p, &mut w);
    let effect = p.effects.get(StatusEffect::Regeneration);
    assert_eq!(effect.expect("the stew has its effect").amplifier, 0);
    let held = p.inventory.hand(Hand::Main).map(|s| s.item);
    assert_eq!(held, Some(c.items.id(ItemKind::Bowl)));
  }

  /// A survival player who holds the stew of `flower`, one tick before he
  /// has eaten it, and his world, where natural healing is off (suspicious
  /// stew document, 10; R596).
  fn r596_last_bite(flower: haiku_content::SmallFlower) -> (Player, World) {
    let mut w = issue_hunger_floor(1);
    w.rules.natural_regeneration = false;
    let mut p = issue_hunger_player();
    let kind = BlockKind::Flower(flower);
    let effect = haiku_content::stew_effect_of(kind).expect("a flower");
    let mut stew = r572_food(haiku_content::FoodKind::SuspiciousStew, 1);
    stew.stew_effects = vec![effect];
    *p.inventory.hand_mut(Hand::Main) = Some(stew);
    issue_lava_tick(&mut p, &mut w, &r503_press());
    while p.using.expect("the meal runs").ticks < 31 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    (p, w)
  }

  /// Runs `ticks` ticks of `p` in which he does nothing (R596).
  fn r596_wait(p: &mut Player, w: &mut World, ticks: u32) {
    for _ in 0..ticks {
      issue_lava_tick(p, w, &PlayerInput::default());
    }
  }

  /// The level and the ticks left of `effect` on `p` (R596).
  fn r596_left(p: &Player, effect: StatusEffect) -> Option<(u8, u32)> {
    let e = p.effects.get(effect)?;
    Some((e.amplifier + 1, e.duration.expect("a timed effect")))
  }

  #[test]
  fn r596_test_3_a_stew_is_eaten_with_a_full_bar_and_leaves_a_bowl() {
    let c = Content::get();
    let (mut p, mut w) = r596_last_bite(haiku_content::SmallFlower::Allium);
    assert_eq!(p.food.level, 20, "a full food bar");
    let stew = c.items.id(ItemKind::Food(
      haiku_content::FoodKind::SuspiciousStew,
    ));
    let held = p.inventory.hand(Hand::Main).map(|s| s.item);
    assert_eq!(held, Some(stew), "after 31 ticks it is still there");
    assert!(p.effects.all().is_empty());
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    let held = p.inventory.hand(Hand::Main).map(|s| (s.item, s.count));
    assert_eq!(held, Some((c.items.id(ItemKind::Bowl), 1)));
    let fire = r596_left(&p, StatusEffect::FireResistance);
    assert_eq!(fire, Some((1, 60)), "level I and its full time");
  }

  #[test]
  fn r596_test_4_a_dandelion_stew_feeds_an_empty_player_15_and_15() {
    let flower = haiku_content::SmallFlower::Dandelion;
    let (mut p, mut w) = r596_last_bite(flower);
    p.food.level = 2;
    p.food.saturation = 0.0;
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    assert_eq!(p.food.level, 8, "the food comes first");
    assert!((p.food.saturation - 7.2).abs() < 1e-4);
    r596_wait(&mut p, &mut w, 7);
    assert_eq!((p.food.level, p.food.saturation), (15, 15.0));
    assert!(p.effects.all().is_empty(), "after 7 ticks");
    r596_wait(&mut p, &mut w, 20);
    assert_eq!((p.food.level, p.food.saturation), (15, 15.0));
  }

  #[test]
  fn r596_tests_5_and_6_a_lily_stew_takes_8_points_and_never_the_last() {
    for (before, after) in [(20.0, 12.0), (5.0, 1.0)] {
      let flower = haiku_content::SmallFlower::LilyOfTheValley;
      let (mut p, mut w) = r596_last_bite(flower);
      p.health = before;
      issue_lava_tick(&mut p, &mut w, &r503_hold());
      r596_wait(&mut p, &mut w, 220);
      assert_eq!(p.health, after, "from {before}");
      assert!(!p.dead);
      assert!(p.effects.all().is_empty(), "after 220 ticks");
    }
  }

  #[test]
  fn r596_tests_8_and_9_the_longer_time_counts_and_they_never_add_up() {
    // 3 minutes, then 2 seconds, of Night Vision left as the meal ends.
    for (left, want) in [(3_600, 3_600), (40, 100)] {
      let flower = haiku_content::SmallFlower::Poppy;
      let (mut p, mut w) = r596_last_bite(flower);
      let night = StatusEffect::NightVision;
      // The last tick of the meal takes one of them.
      p.effects.add(timed_effect(night, 0, left + 1));
      issue_lava_tick(&mut p, &mut w, &r503_hold());
      assert_eq!(r596_left(&p, night), Some((1, want)));
      assert_eq!(p.effects.all().len(), 1);
    }
  }

  #[test]
  fn r596_test_10_a_stronger_jump_boost_runs_out_before_the_stews() {
    // (V) in the document: level II for 2 seconds, then level I for 3.
    let flower = haiku_content::SmallFlower::Cornflower;
    let (mut p, mut w) = r596_last_bite(flower);
    let jump = StatusEffect::JumpBoost;
    p.effects.add(timed_effect(jump, 1, 41));
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    assert_eq!(r596_left(&p, jump), Some((2, 40)));
    for tick in 1..=100 {
      r596_wait(&mut p, &mut w, 1);
      let want = match tick {
        1..=39 => Some((2, 40 - tick)),
        40..=99 => Some((1, 100 - tick)),
        _ => None,
      };
      assert_eq!(r596_left(&p, jump), want, "after {tick} ticks");
    }
  }

  #[test]
  fn r596_a_stronger_effect_with_more_time_left_hides_the_stew_for_good() {
    let flower = haiku_content::SmallFlower::Cornflower;
    let (mut p, mut w) = r596_last_bite(flower);
    let jump = StatusEffect::JumpBoost;
    p.effects.add(timed_effect(jump, 1, 121));
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    assert_eq!(r596_left(&p, jump), Some((2, 120)));
    r596_wait(&mut p, &mut w, 120);
    assert_eq!(r596_left(&p, jump), None);
  }

  #[test]
  fn r596_a_wither_rose_stew_takes_3_points_and_can_kill() {
    // (V) in the document, section 5: 3 damage.
    for (before, after) in [(20.0, 17.0), (3.0, 0.0)] {
      let flower = haiku_content::SmallFlower::WitherRose;
      let (mut p, mut w) = r596_last_bite(flower);
      p.health = before;
      issue_lava_tick(&mut p, &mut w, &r503_hold());
      r596_wait(&mut p, &mut w, 140);
      assert_eq!(p.health, after, "from {before}");
      assert_eq!(p.dead, after == 0.0);
    }
  }

  #[test]
  fn r596_a_wither_blow_and_a_wither_rose_stew_are_one_effect() {
    let flower = haiku_content::SmallFlower::WitherRose;
    let (mut p, mut w) = r596_last_bite(flower);
    p.wither();
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    let wither = r596_left(&p, StatusEffect::Wither);
    assert_eq!(wither, Some((1, 199)), "the blow has more time left");
    assert_eq!(p.effects.all().len(), 1);
    r596_wait(&mut p, &mut w, 199);
    assert_eq!(p.health, 15.0, "the five points of the blow alone");
  }

  #[test]
  fn r596_an_oxeye_daisy_stew_heals_2_points() {
    // (V) in the document, section 5.
    let flower = haiku_content::SmallFlower::OxeyeDaisy;
    let (mut p, mut w) = r596_last_bite(flower);
    p.health = 10.0;
    issue_lava_tick(&mut p, &mut w, &r503_hold());
    r596_wait(&mut p, &mut w, 140);
    assert_eq!(p.health, 12.0);
  }

  #[test]
  fn r596_a_meal_stopped_early_uses_nothing_and_gives_nothing() {
    let flower = haiku_content::SmallFlower::Dandelion;
    let (mut p, mut w) = r596_last_bite(flower);
    p.food.level = 2;
    r596_wait(&mut p, &mut w, 40);
    let held = p.inventory.hand(Hand::Main);
    let held = held.expect("the stew is still there");
    let fed = [(StatusEffect::Saturation, 7)];
    assert_eq!(held.stew_effects, fed);
    assert_eq!(p.food.level, 2);
    assert!(p.effects.all().is_empty());
  }

  #[test]
  fn r596_a_stew_gives_every_effect_it_holds_and_none_when_it_has_none() {
    // Section 4: a stew stores a list, and one with an empty list is only
    // food.
    let both = vec![
      (StatusEffect::NightVision, 100),
      (StatusEffect::Weakness, 140),
    ];
    for effects in [Vec::new(), both] {
      let flower = haiku_content::SmallFlower::Poppy;
      let (mut p, mut w) = r596_last_bite(flower);
      p.food.level = 10;
      let slot = p.inventory.hand_mut(Hand::Main);
      let stew = slot.as_mut().expect("the stew in hand");
      stew.stew_effects = effects.clone();
      issue_lava_tick(&mut p, &mut w, &r503_hold());
      assert_eq!(p.food.level, 16);
      let got: Vec<(StatusEffect, u32)> = p
        .effects
        .all()
        .iter()
        .map(|e| (e.effect, e.duration.expect("a timed effect")))
        .collect();
      assert_eq!(got, effects);
    }
  }

  #[test]
  fn r596_blindness_forbids_the_sprint_and_the_critical_hit() {
    let w = issue_hunger_floor(1);
    let sprint = PlayerInput {
      sprint: true,
      ..PlayerInput::default()
    };
    for mode in [GameMode::Survival, GameMode::Creative] {
      let mut p =
        Player::new(Vec3::new(8.5, 1.0, 8.5), mode, Content::get());
      let falls = |p: &mut Player| {
        p.apply_stance(&sprint, &w);
        let sprints = p.sprinting;
        p.sprinting = false;
        p.body.on_ground = false;
        p.body.fall_distance = 1.0;
        let hit = p.melee_hit(target(), 1.0).expect("a full blow");
        (sprints, hit.critical)
      };
      assert_eq!(falls(&mut p), (true, true), "{mode:?}");
      p.effects.add(timed_effect(StatusEffect::Blindness, 0, 220));
      assert_eq!(falls(&mut p), (false, false), "{mode:?}");
    }
  }

  #[test]
  fn r572_a_bottle_with_no_room_falls_at_the_feet() {
    let c = Content::get();
    let mut p = issue_hunger_player();
    for slot in 0..PlayerInventory::MAIN.end {
      *p.inventory.slot_mut(slot) =
        Some(ItemStack::of(ItemKind::Stick, 64, c));
    }
    let mut events = Vec::new();
    p.leave_remainder(Hand::Main, ItemKind::GlassBottle, &mut events);
    let [PlayerEvent::ItemsSpilled { pos, stacks }] = events.as_slice()
    else {
      panic!("the bottle is not spilled: {events:?}");
    };
    assert_eq!(*pos, p.body.pos);
    assert_eq!(stacks.len(), 1);
    assert_eq!(stacks[0].item, c.items.id(ItemKind::GlassBottle));
  }

  #[test]
  fn r580_a_spent_totem_tells_its_hand_once() {
    let c = Content::get();
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let src = DamageSource::new(DamageType::Magic);
    for hand in [Hand::Main, Hand::Off] {
      let mut p = player(GameMode::Survival);
      let totem = ItemStack::of(ItemKind::TotemOfUndying, 1, c);
      *p.inventory.hand_mut(hand) = Some(totem);
      p.hurt(&src, 5.0, &mut w, &mut rng);
      assert_eq!(p.take_popped(), None, "a wound spends no totem");
      p.hurt(&src, 100.0, &mut w, &mut rng);
      assert!(!p.dead, "the totem in the {hand:?} hand saves him");
      assert!(p.inventory.hand(hand).is_none(), "and is gone");
      assert_eq!(p.take_popped(), Some(hand));
      assert_eq!(p.take_popped(), None, "it is told once");
    }
  }

  #[test]
  fn r580_a_death_that_no_totem_stops_is_no_pop() {
    let c = Content::get();
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    let mut p = player(GameMode::Survival);
    let totem = ItemStack::of(ItemKind::TotemOfUndying, 1, c);
    *p.inventory.hand_mut(Hand::Main) = Some(totem);
    let src = DamageSource::new(DamageType::GenericKill);
    p.hurt(&src, 100.0, &mut w, &mut rng);
    assert!(p.dead, "nothing stops this death");
    assert_eq!(p.take_popped(), None);
  }

  #[test]
  fn r666_a_kept_inventory_keeps_what_bears_the_curse() {
    // The rule of the curse in this game, which the kits follow now.
    let c = Content::get();
    let mut w = r363_world();
    w.rules.keep_inventory = true;
    let mut p = kit_carrier(c);
    let drops = die(&mut p, &mut w);
    assert!(drops.is_empty(), "a kept inventory drops nothing");
    let head = PlayerInventory::ARMOR.start;
    assert!(p.inventory.slot(head).is_some(), "the helmet of the kit");
    assert!(p.inventory.slot(PlayerInventory::OFFHAND).is_some());
    assert!(p.inventory.slot(0).is_some(), "the coal");
  }

  /// The ticks, counted from 1, at which the void takes health from a
  /// player of `mode` who begins at y -130, up to the one that kills him
  /// (R602).
  fn r602_void_hits(mode: GameMode) -> Vec<u32> {
    let mut w = r363_world();
    let feet = Vec3::new(8.5, -130.0, 8.5);
    let mut p = Player::new(feet, mode, Content::get());
    // Too hungry to heal, and not hungry enough to starve.
    p.food.level = 10;
    let idle = PlayerInput::default();
    let mut hits = Vec::new();
    for tick in 1..=200 {
      let before = p.health;
      issue_lava_tick(&mut p, &mut w, &idle);
      if p.health < before {
        hits.push(tick);
      }
      if p.dead {
        return hits;
      }
    }
    panic!("the void did not kill in {mode:?}");
  }

  #[test]
  fn r602_the_void_kills_in_every_mode_with_two_hits_a_second() {
    // L4581: 4 points a hit. L3972: the invulnerable ability of Creative
    // and of a spectator does not hold against it.
    for mode in [
      GameMode::Survival,
      GameMode::Creative,
      GameMode::Adventure,
      GameMode::Spectator,
    ] {
      let hits = r602_void_hits(mode);
      assert_eq!(hits, vec![1, 11, 21, 31, 41], "{mode:?}");
    }
  }

  #[test]
  fn r602_the_void_hurts_from_64_blocks_under_the_floor_on() {
    let mut w = r363_world();
    // A spectator hangs where he is put.
    let feet = Vec3::new(8.5, -127.9, 8.5);
    let mut p = Player::new(feet, GameMode::Spectator, Content::get());
    let idle = PlayerInput::default();
    for _ in 0..30 {
      issue_lava_tick(&mut p, &mut w, &idle);
    }
    assert_eq!(p.health, 20.0, "under the floor, but not in the void");
    for left in [16.0, 12.0] {
      p.body.pos.y = -128.1;
      issue_lava_tick(&mut p, &mut w, &idle);
      assert_eq!(p.health, left, "the first tick in it hurts");
      p.body.pos.y = -127.9;
      issue_lava_tick(&mut p, &mut w, &idle);
      assert_eq!(p.health, left, "out of it again");
    }
  }

  #[test]
  fn r602_a_warded_block_is_not_mined_in_any_mode() {
    let pos = BlockPos::new(0, 10, 0);
    let pick = ItemKind::Tool(ToolKind::Pickaxe, ToolMaterial::Diamond);
    for mode in [GameMode::Survival, GameMode::Creative] {
      let (mut w, stone) = issue_mine_world(pos);
      w.set_wards(vec![(pos, pos)]);
      let mut p = r512_miner(pick, mode);
      for _ in 0..100 {
        let events = r517_hold(&mut p, &mut w, pos);
        assert!(events.is_empty(), "{mode:?}: {events:?}");
        assert!(p.mining.is_none(), "{mode:?}: it takes no progress");
      }
      assert_eq!(w.block(pos), Some(stone), "{mode:?}");
      // The ward goes, and the same hand breaks it.
      w.set_wards(Vec::new());
      r512_mine_out(&mut p, &mut w, pos);
    }
  }

  #[test]
  fn r602_a_crossing_ends_the_mining_and_keeps_the_glide_and_the_fall() {
    let mut p = player(GameMode::Survival);
    p.gliding = true;
    p.glide_ticks = 7;
    p.rockets.push(20);
    p.body.velocity = Vec3::new(0.5, -0.25, 1.0);
    p.body.fall_distance = 2.5;
    let pos = BlockPos::new(0, 10, 0);
    p.mining = Some(crate::MiningState::new(pos, Direction::Up));
    let (now, prev) =
      (Vec3::new(64.0, 1.0, 0.0), Vec3::new(62.5, 1.0, 0.0));
    p.cross(now, prev);
    assert_eq!((p.body.pos, p.body.prev_pos), (now, prev));
    assert_eq!(p.body.velocity, Vec3::new(2.0, -0.25, 1.0));
    assert_eq!(p.body.fall_distance, 2.5);
    assert!(p.is_gliding() && p.is_boosted());
    assert_eq!(p.glide_ticks, 7);
    assert!(p.mining.is_none(), "the block stays in the other space");
  }

  #[test]
  fn r602_wake_in_ends_the_draw_of_a_bow_without_a_shot() {
    let mut w = issue_hunger_floor(1);
    let mut p = r553_archer(5);
    issue_lava_tick(&mut p, &mut w, &r503_press());
    for _ in 0..30 {
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    assert!(p.using.is_some(), "the bow is drawn");
    // The button stays down, but one who wakes only looks around, and
    // that tick lets go of whatever he still uses.
    for _ in 0..3 {
      p.wake_in(BlockPos::new(4, 1, 4));
      assert!(p.using.is_none(), "he lies there with a drawn bow");
      issue_lava_tick(&mut p, &mut w, &r503_hold());
    }
    let arrow = Content::get().items.id(ItemKind::Arrow);
    assert_eq!(p.inventory.count(arrow), 5, "an arrow flew");
    let bow = p.inventory.hand(Hand::Main).expect("he keeps the bow");
    assert_eq!(bow.damage, 0);
  }

  #[test]
  fn r616_nothing_hurts_in_the_dream_but_the_kill_command() {
    let mut w = r363_world();
    w.dimension.dream = true;
    let mut rng = Rng::new(0);
    for kind in DamageType::ALL {
      let mut p = player(GameMode::Survival);
      let blow = DamageSource::new(kind);
      let dealt = p.hurt(&blow, 5.0, &mut w, &mut rng).dealt;
      if kind == DamageType::GenericKill {
        assert!(dealt > 0.0 && p.health < 20.0, "{kind:?} dealt {dealt}");
        continue;
      }
      assert_eq!((dealt, p.health), (0.0, 20.0), "{kind:?}");
      assert_eq!(p.body.velocity, Vec3::ZERO, "{kind:?} pushes him");
    }
  }

  #[test]
  fn r616_twenty_minutes_of_running_in_the_dream_cost_no_food() {
    let run = PlayerInput {
      forward: 1.0,
      sprint: true,
      jump: true,
      ..PlayerInput::default()
    };
    for dream in [true, false] {
      let mut w = issue_hunger_floor(8);
      w.dimension.dream = dream;
      let mut p = issue_hunger_player();
      let fed = p.food;
      let mut way = 0.0;
      for _ in 0..24_000 {
        let from = p.body.pos.z;
        issue_lava_tick(&mut p, &mut w, &run);
        way += p.body.pos.z - from;
        if p.body.pos.z > 110.0 {
          p.body.pos.z = 8.5;
        }
      }
      assert!(way > 2_000.0, "he ran {way} blocks");
      assert_eq!(p.food == fed, dream, "{:?}", p.food);
    }
  }

  #[test]
  fn r616_one_breathes_in_the_water_of_the_dream() {
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    for dream in [true, false] {
      w.dimension.dream = dream;
      let mut p = player(GameMode::Survival);
      p.body.eyes_in_water = true;
      let air = p.body.air;
      for _ in 0..100 {
        p.apply_air(&mut w, &mut rng);
      }
      assert_eq!(p.body.air == air, dream, "{} of {air}", p.body.air);
    }
  }

  #[test]
  fn r640_nothing_hurts_the_spared_but_the_kill_command() {
    let mut w = r363_world();
    let mut rng = Rng::new(0);
    for kind in DamageType::ALL {
      let mut p = player(GameMode::Survival);
      p.spared = true;
      let blow = DamageSource::new(kind);
      let out = p.hurt(&blow, 10_000.0, &mut w, &mut rng);
      let kills = kind == DamageType::GenericKill;
      assert_eq!((out.dealt > 0.0, p.dead), (kills, kills), "{kind:?}");
      if !kills {
        assert_eq!(p.health, 20.0, "{kind:?}");
        assert_eq!(p.body.velocity, Vec3::ZERO, "{kind:?} pushes him");
      }
    }
  }

  #[test]
  fn r640_the_spared_falls_through_the_void_unhurt_while_he_strikes() {
    let strike = PlayerInput {
      attack: true,
      use_item: true,
      ..PlayerInput::default()
    };
    for spared in [true, false] {
      let mut w = r363_world();
      let mut p = player(GameMode::Survival);
      p.body.pos = Vec3::new(8.5, -140.0, 8.5);
      p.spared = spared;
      for _ in 0..40 {
        issue_lava_tick(&mut p, &mut w, &strike);
      }
      assert!(w.in_void(p.body.pos), "he falls on");
      assert_eq!(p.spared, spared, "a blow does not end it");
      assert_eq!(p.health == 20.0, spared, "{} points", p.health);
    }
  }

  #[test]
  fn r640_the_dragon_kills_at_any_difficulty_and_not_in_creative() {
    let mut w = r363_world();
    w.difficulty = haiku_world::Difficulty::Peaceful;
    let mut rng = Rng::new(0);
    let hit = DamageSource::new(DamageType::Rammed)
      .by(EntityId::DRAGON, false)
      .at(Vec3::new(0.0, 1.0, 5.0));
    let mut p = player(GameMode::Survival);
    p.effects.add(timed_effect(StatusEffect::Resistance, 3, 200));
    let out = p.hurt(&hit, 10_000.0, &mut w, &mut rng);
    assert!(out.killed && p.dead, "whatever the difficulty: {out:?}");
    assert_eq!(p.body.velocity, Vec3::ZERO, "the throw is the fight's");
    let mut p = player(GameMode::Creative);
    let out = p.hurt(&hit, 10_000.0, &mut w, &mut rng);
    assert_eq!((out.dealt, p.dead), (0.0, false));
  }

  #[test]
  fn r640_a_revival_and_a_respawn_leave_the_same_player() {
    let kill = DamageSource::new(DamageType::GenericKill);
    for keep in [false, true] {
      let mut w = issue_hunger_floor(2);
      w.spawn = BlockPos::new(8, 1, 8);
      w.rules.keep_inventory = keep;
      let mut fallen = || {
        let mut p = player(GameMode::Survival);
        p.body.pos = Vec3::new(4.5, 9.0, 20.5);
        p.body.velocity = Vec3::new(0.3, -1.0, 0.0);
        p.body.fall_distance = 12.0;
        p.body.fire_ticks = 80;
        p.body.frozen_ticks = 30;
        p.body.air = 10;
        p.food.level = 3;
        p.experience.level = 7;
        p.experience.progress = 0.5;
        p.effects.add(timed_effect(StatusEffect::Slowness, 1, 400));
        p.sprinting = true;
        p.hurt(&kill, f32::MAX, &mut w, &mut Rng::new(0));
        assert!(p.dead);
        p.spared = true;
        p
      };
      let (mut one, mut other) = (fallen(), fallen());
      let out = one.respawn(&mut w);
      assert!(out.bed_missing, "he has none");
      other.revive(&w);
      assert_eq!(other.body.pos, Vec3::new(4.5, 9.0, 20.5), "not moved");
      assert!(!other.dead && !other.spared && other.body.fire_ticks == 0);
      assert_eq!(other.experience.level, if keep { 7 } else { 0 });
      // The place alone is what a respawn adds.
      other.body.pos = one.body.pos;
      other.body.prev_pos = one.body.prev_pos;
      other.body.yaw = one.body.yaw;
      other.body.prev_yaw = one.body.prev_yaw;
      other.body.pitch = one.body.pitch;
      other.body.prev_pitch = one.body.prev_pitch;
      assert_eq!(format!("{one:?}"), format!("{other:?}"));
    }
  }
}
