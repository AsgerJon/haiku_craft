//! Player: all state of the single player (Spec 9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{
  BlockKind, Content, DamageSource, DamageType, Enchantment, ItemKind,
  ItemUse, PropertyKey, StatusEffect, ThrownKind, ToolDef, ToolKind,
};
use haiku_core::{
  Aabb, BlockPos, Direction, EntityId, Rng, Vec3, TICKS_PER_SECOND,
};
use haiku_items::{
  drops_with_contents, ArmorStats, EquipmentSlot, Hand, ItemStack, Menu,
  PlayerInventory, RecipeBookState,
};
use haiku_world::{
  BlockHit, BreakContext, Difficulty, FluidMode, HeightmapKind,
  SetBlockFlags, World,
};

use crate::abilities::Abilities;
use crate::active_effects::ActiveEffects;
use crate::body::Body;
use crate::body_params::BodyParams;
use crate::damage_window::DamageWindow;
use crate::effect_instance::EffectInstance;
use crate::entity_target::EntityTarget;
use crate::experience::Experience;
use crate::food_data::FoodData;
use crate::game_mode::GameMode;
use crate::hurt_outcome::HurtOutcome;
use crate::interaction::use_on_block;
use crate::item_use_state::ItemUseState;
use crate::melee_hit::MeleeHit;
use crate::mining_state::MiningState;
use crate::perspective::Perspective;
use crate::player_event::PlayerEvent;
use crate::player_input::PlayerInput;
use crate::player_tick_context::PlayerTickContext;
use crate::pose::Pose;
use crate::respawn_outcome::RespawnOutcome;
use crate::respawn_point::RespawnPoint;
use crate::sleep_refusal::SleepRefusal;
use crate::sleep_state::SleepState;
use crate::travel_outcome::TravelOutcome;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The launch speed of a thrown ender pearl in blocks per tick (APPROX,
/// own: the spec gives no launch speed).
pub const PEARL_LAUNCH_SPEED: f64 = 1.5;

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

/// Flying speed, blocks per tick (L4056).
const FLY_SPEED: f64 = 0.05;

/// Flying speed factor while sprinting, doubled (L4056).
const FLY_SPRINT_FACTOR: f64 = 2.0;

/// Air supply in ticks, drowning starts when it runs out (L1965).
const AIR_MAX: i32 = 300;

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
  /// The current game mode.
  pub game_mode: GameMode,
  /// The mode before the current one, used by a toggle (L4164).
  pub previous_game_mode: Option<GameMode>,
  /// The permissions of the current mode (L4166).
  pub abilities: Abilities,
  /// Ticks until the next ender pearl may be thrown (L2386).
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
  /// The sleep state (Spec 9.8).
  pub sleep: SleepState,
  /// The bed spawn, if one was set (L4116).
  pub respawn: Option<RespawnPoint>,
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
  /// The item being used with a hand, if any.
  pub using: Option<ItemUseState>,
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
  /// Whether a hit passed the invulnerability window since the session
  /// last took the flag (`take_landed_hit`, R380).
  landed_hit: bool,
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
      sleep: SleepState::Awake,
      respawn: None,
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
      using: None,
      dead: false,
      death_ticks: 0,
      score: 0,
      last_death: None,
      content,
      death_reported: false,
      last_hurt: None,
      landed_hit: false,
    }
  }

  /// Runs one player tick (architecture 5, step 9) and returns the
  /// events it produced, in emission order.
  ///
  /// Order: sleep, effects, food, hands, look, stance, movement, fall
  /// and air, then the swing or mining, then item use. The block use
  /// rules live in the interaction module, which this function calls.
  ///
  /// # Panics
  ///
  /// When `input.hotbar` names a slot above 8.
  pub fn tick(
    &mut self,
    input: &PlayerInput,
    ctx: &mut PlayerTickContext<'_>,
  ) -> Vec<PlayerEvent> {
    let mut events = Vec::new();
    self.pearl_cooldown = self.pearl_cooldown.saturating_sub(1);
    self.wind_cooldown = self.wind_cooldown.saturating_sub(1);
    if self.dead {
      self.death_ticks = self.death_ticks.saturating_add(1);
      self.pose = Pose::Dying;
      self.report_death(ctx.world, &mut events);
      return events;
    }
    self.score = self.experience.total;
    // A held ingredient unlocks its recipes (L3096, L4515; R404).
    self.recipes.sync(&self.inventory);
    self.damage_window.tick();
    self.advance_sleep();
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
      self.report_death(ctx.world, &mut events);
      return events;
    }
    self.apply_hands(input, &mut events);
    self.apply_look(input);
    self.apply_stance(input);
    self.walked_prev = self.walked;
    let start = self.body.pos;
    let travel = self.apply_movement(input, ctx.world);
    if self.body.on_ground {
      self.walked += (self.body.pos - start).horizontal_length();
    }
    self.accrue_travel(start);
    self.apply_fall(&travel, ctx.world, ctx.rng);
    self.apply_air(ctx.world, ctx.rng);
    if self.dead {
      self.report_death(ctx.world, &mut events);
      return events;
    }
    let hit = self.block_hit(ctx.world);
    self.apply_pick_block(input, hit, ctx.world);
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
  /// that a raised shield stops does not move the player, and it wears
  /// the shield when it is 3 points or more (L4747).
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
    if self.dead || self.is_immune(src) {
      return nothing;
    }
    let mut scaled = difficulty_scaled(src, amount, world.difficulty);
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
      let armor = ArmorStats::of(&self.inventory, self.content);
      dealt = armor.reduce(dealt);
    }
    if !kind.bypasses_effects() {
      dealt *= self.effects.resistance_factor();
    }
    dealt = dealt.max(0.0);
    if !kind.bypasses_invulnerability() {
      // Protection is skipped for types that bypass invulnerability
      // (L4682); Sonic Boom, which ignores it, is not in the v1 catalog.
      let points =
        ArmorStats::protection(&self.inventory, kind, self.content);
      dealt = ArmorStats::protect(dealt, points);
    }
    self.last_hurt = Some(kind);
    self.landed_hit = true;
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

  /// Returns whether a hit passed the invulnerability window since the
  /// last call, and clears the flag (R380).
  ///
  /// The session calls it once per tick, so a tick plays the hurt sound
  /// at most once, whatever the number of hits. A hit that a shield
  /// blocks does not count, since the shield's sound plays instead.
  pub fn take_landed_hit(&mut self) -> bool {
    std::mem::take(&mut self.landed_hit)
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
  /// It is the ticks since the last swing over the cooldown in ticks,
  /// which is 20 divided by the attack speed. The spec gives a credit
  /// of half a tick for the partial tick; this scales that credit by
  /// `partial` in 0 to 1 (APPROX).
  pub fn attack_strength(&self, partial: f32) -> f32 {
    let delay = (TICKS_PER_SECOND as f32) / self.attack_speed();
    let credit = partial.clamp(0.0, 1.0) * 0.5;
    ((self.ticks_since_swing as f32 + credit) / delay).clamp(0.0, 1.0)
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
  /// The saved bed is used when it still exists and a standing spot
  /// lies next to it; otherwise the spawn is cleared, and the player
  /// lands on a safe spot within 10 blocks of the world spawn.
  ///
  /// # Panics
  ///
  /// When the saved bed's chunk, or the spawn area within the respawn
  /// radius, is not loaded. The session loads them before respawning.
  /// Also when no safe spot lies in that radius.
  pub fn respawn(&mut self, w: &mut World) -> RespawnOutcome {
    let keep = w.rules.keep_inventory;
    self.dead = false;
    self.death_ticks = 0;
    self.death_reported = false;
    self.last_hurt = None;
    self.health = PLAYER_MAX_HEALTH;
    self.absorption = 0.0;
    self.food = FoodData::new();
    self.effects.clear();
    self.damage_window = DamageWindow {
      invul_ticks: 0,
      last_hurt: 0.0,
      hurt_flash: 0,
    };
    self.sleep = SleepState::Awake;
    self.using = None;
    self.mining = None;
    self.sprinting = false;
    self.sneaking = false;
    self.pose = Pose::Standing;
    self.ticks_since_swing = 0;
    if !keep {
      self.experience.level = 0;
      self.experience.progress = 0.0;
    }
    let point = self.respawn;
    let bed = point.and_then(|p| bed_feet(&*w, p));
    if point.is_some() && bed.is_none() {
      self.respawn = None;
    }
    let (feet, yaw) = match (bed, point) {
      (Some(feet), Some(p)) => (feet, p.angle),
      _ => (world_spawn_feet(&*w), w.spawn_angle),
    };
    let body = &mut self.body;
    body.pos = feet;
    body.prev_pos = feet;
    body.velocity = Vec3::ZERO;
    body.yaw = yaw;
    body.prev_yaw = yaw;
    body.pitch = 0.0;
    body.prev_pitch = 0.0;
    body.on_ground = false;
    body.fall_distance = 0.0;
    body.air = AIR_MAX;
    body.fire_ticks = 0;
    body.frozen_ticks = 0;
    RespawnOutcome {
      feet,
      used_bed: bed.is_some(),
      bed_missing: bed.is_none(),
    }
  }

  /// Starts sleep in the bed whose head half is at `bed` (Spec 9.8.2).
  ///
  /// The spawn is set to the bed first, even when sleep is then
  /// refused (L4116), in the Overworld only. The checks follow 9.8.2:
  /// the bed rule, the range, the space above the bed, the occupation,
  /// then the monsters, which the caller reports as `monsters_near`.
  /// Creative players skip the monster check. On success the bed gets
  /// its `Occupied` property and the player lies at its center.
  ///
  /// APPROX: the spec gives no range for the bed check, so the block
  /// reach of Spec 9.16 (L4535) is used between the eyes and the bed.
  ///
  /// # Panics
  ///
  /// When the player is dead or already asleep, which the caller
  /// checks before the bed rules, or when `bed` is not a bed head, or
  /// when its chunk is not loaded.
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
      self.respawn = Some(RespawnPoint {
        pos: bed,
        angle: self.body.yaw,
      });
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
    self.sleep = SleepState::Asleep { bed, ticks: 0 };
    self.body.pos = bed_center(bed);
    self.body.prev_pos = self.body.pos;
    self.body.velocity = Vec3::ZERO;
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
  /// # Panics
  ///
  /// When the bed's chunk is not loaded while the player sleeps.
  pub fn wake_up(&mut self, w: &mut World) {
    if let SleepState::Asleep { bed, .. } = self.sleep {
      set_occupied(w, bed, false);
      self.sleep = SleepState::Waking { ticks: 0 };
    }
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

  /// Whether the player is asleep or waking (Spec 9.8).
  fn is_sleeping(&self) -> bool {
    matches!(
      self.sleep,
      SleepState::Asleep { .. } | SleepState::Waking { .. }
    )
  }

  /// The attack speed in swings per second: 4, plus the held weapon's
  /// modifier (L3915).
  fn attack_speed(&self) -> f32 {
    ATTACK_BASE_SPEED + self.held_tool().map_or(0.0, |t| t.attack_speed)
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
  /// blocked.
  fn raised_shield(&self, src: &DamageSource) -> Option<Hand> {
    let using = self.using.as_ref()?;
    if !matches!(using.kind, ItemUse::Block) {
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
  /// (L4747). A shield that breaks leaves its hand.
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
    }
  }

  /// Spends a totem if one is held and the death is not absolute
  /// (L4692). Returns whether the player survives.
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
        return true;
      }
    }
    false
  }

  /// Applies the effect pulse of this tick: healing, exhaustion, and
  /// the magic damage of poison and similar effects.
  fn apply_effects(&mut self, w: &mut World, rng: &mut Rng) {
    let pulse = self.effects.tick(false);
    self.absorption = self.absorption.min(self.effects.absorption_limit());
    self.food.add_exhaustion(pulse.exhaustion);
    self.heal(pulse.heal);
    // Absorption takes damage first, so the health above the floor
    // plus the absorption is the most that poison may deal.
    let room = (self.health - POISON_FLOOR).max(0.0) + self.absorption;
    let amount = pulse.magic_damage.min(room);
    if amount > 0.0 {
      let src = DamageSource::new(DamageType::Magic);
      self.hurt(&src, amount, w, rng);
    }
  }

  /// Applies hunger: the healing and starvation of the food pulse.
  fn apply_food(&mut self, w: &mut World, rng: &mut Rng) {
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
      self.cancel_item_change();
    }
    if let Some(all) = input.drop {
      self.drop_held(all, events);
    }
    if input.toggle_flight && self.abilities.may_fly {
      self.abilities.flying = !self.abilities.flying;
    }
  }

  /// Drops the whole main-hand stack, or one item of it.
  fn drop_held(&mut self, all: bool, events: &mut Vec<PlayerEvent>) {
    let count = match self.inventory.hand(Hand::Main) {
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
  /// the pose (L3932 to L3934).
  fn apply_stance(&mut self, input: &PlayerInput) {
    self.sneaking = input.sneak;
    self.sprinting = input.sprint
      && !self.sneaking
      && self.using.is_none()
      && self.food.can_sprint();
    self.pose = if self.is_sleeping() {
      Pose::Sleeping
    } else if self.swimming() {
      Pose::Swimming
    } else if self.sneaking {
      Pose::Sneaking
    } else {
      Pose::Standing
    };
    let (width, height, eye) = self.pose.size();
    self.body.params.width = width;
    self.body.params.height = height;
    self.body.params.eye_height = eye;
    self.body.set_movement(self.sprinting, self.sneaking);
  }

  /// Whether the swim pose applies: sprinting with the eyes at or
  /// under the surface (L4053).
  fn swimming(&self) -> bool {
    self.sprinting && self.body.in_water && self.body.eyes_in_water
  }

  /// The movement speed of this tick in blocks per tick (L4048 to
  /// L4056).
  fn move_speed(&self, flying: bool) -> f64 {
    if flying {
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
    }
  }

  /// Moves the body by the input, with a jump from the ground.
  ///
  /// APPROX: a diagonal input longer than 1 is scaled back to 1, so
  /// diagonal walking is no faster than straight walking.
  fn apply_movement(
    &mut self,
    input: &PlayerInput,
    w: &mut World,
  ) -> TravelOutcome {
    let flying = self.abilities.flying;
    let speed = self.move_speed(flying);
    let mut forward = f64::from(input.forward);
    let mut strafe = f64::from(input.strafe);
    let len = forward.hypot(strafe);
    if len > 1.0 {
      forward /= len;
      strafe /= len;
    }
    // The input stays in the body's own frame: x is strafe (left is
    // positive), z is forward. The body turns it by the yaw once, in
    // `intent`, so the walk, the fly, and the look all agree.
    let mut local = Vec3::new(strafe, 0.0, forward);
    if flying {
      local.y =
        f64::from(u8::from(input.jump)) - f64::from(u8::from(input.sneak));
    } else if input.jump && self.body.jump(w) {
      let rate = if self.sprinting {
        SPRINT_JUMP_EXHAUSTION
      } else {
        JUMP_EXHAUSTION
      };
      self.food.add_exhaustion(rate);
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
    self.food.add_exhaustion(rate * (distance as f32));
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
    self.food.add_exhaustion(ATTACK_EXHAUSTION);
    self.wear_held_weapon(rng);
    if hit.sprint_hit {
      self.body.velocity.x *= SPRINT_SLOW;
      self.body.velocity.z *= SPRINT_SLOW;
      self.sprinting = false;
    }
    events.push(PlayerEvent::Attacked { target: t.id, hit });
    true
  }

  /// The block the look ray hits within block reach, if any (Spec 9.16).
  ///
  /// Fluids are hit only while a bucket is held in the main hand, which
  /// is the only use that targets them.
  fn block_hit(&self, w: &World) -> Option<BlockHit> {
    let from = self.eye_pos();
    let to = from + self.look() * self.block_reach();
    let bucket = self
      .inventory
      .hand(Hand::Main)
      .is_some_and(|s| s.def(self.content).use_kind == ItemUse::FillBucket);
    let fluids = if bucket {
      FluidMode::Any
    } else {
      FluidMode::Ignore
    };
    w.raycast(from, to, fluids)
  }

  /// Mining of the block under the look ray, while the attack button is
  /// held and the mode may build (Spec 4.1.1). A block breaks when its
  /// progress reaches 1; a change of target starts over.
  fn apply_mining(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    let Some(hit) = hit.filter(|_| input.mine && self.abilities.may_build)
    else {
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
    let efficiency = held.map_or(0, |s| s.level_of(Enchantment::Efficiency));
    let speed = c
      .mining_speed(held.map(|s| s.item), state)
      .with_efficiency(efficiency);
    let hardness = c.blocks.def(c.blocks.block_of(state)).hardness;
    // Haste and Mining Fatigue are not in the v1 catalog (R79), so the
    // effect levels are 0.
    let rate = MiningState::tick_rate(
      speed,
      hardness,
      0,
      0,
      self.body.eyes_in_water,
      !self.body.on_ground,
    );
    let Some(rate) = rate else {
      self.mining = None;
      return;
    };
    let mut mining = match self.mining {
      Some(m) if m.pos == hit.pos => m,
      _ => MiningState::new(hit.pos, hit.face),
    };
    if mining.advance(rate) {
      self.mining = None;
      self.break_block(hit.pos, speed.correct, ctx, events);
    } else {
      self.mining = Some(mining);
    }
  }

  /// Breaks the block at `pos` and emits its drops and experience. The
  /// contents of a block entity the break removes join the drops, and a
  /// shulker box's contents ride on its dropped item (architecture R48,
  /// Spec 4.4.12, R247).
  fn break_block(
    &mut self,
    pos: BlockPos,
    tool_correct: bool,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    let c = self.content;
    let drop_items = self.game_mode != GameMode::Creative;
    let shears = self
      .inventory
      .hand(Hand::Main)
      .is_some_and(|s| s.def(c).kind == ItemKind::Shears);
    let entity = ctx.block_entities.remove(pos);
    let broken = ctx
      .world
      .break_block(
        pos,
        BreakContext {
          tool_correct,
          shears,
          drop_items,
        },
      )
      .expect("the broken cell lies in a loaded chunk");
    self.food.add_exhaustion(BLOCK_BREAK_EXHAUSTION);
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
      drops,
      xp: broken.xp,
    });
  }

  /// Item use of this tick (Spec 9.3.5, 6.6.1). A block use comes first
  /// and ends the use. Otherwise a meal is finished when its time has
  /// run, and a use of an edible or blockable item begins. Releasing
  /// the button ends an eating or blocking use.
  fn apply_item_use(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    ctx: &mut PlayerTickContext<'_>,
    events: &mut Vec<PlayerEvent>,
  ) {
    if !input.use_item {
      self.end_item_use();
      return;
    }
    if let Some(hit) = hit {
      let infinite = self.abilities.infinite_materials;
      // The main hand is tried first, then the off hand when the main hand
      // does not apply, so a block held in the off hand places (R168).
      for hand in [Hand::Main, Hand::Off] {
        let inter = use_on_block(
          hit,
          hand,
          &mut self.inventory,
          ctx,
          &self.body,
          infinite,
        );
        events.extend(inter.events);
        if let Some(menu) = inter.menu {
          self.menu = Some(menu);
        }
        if inter.applied {
          // A use that took effect swings the hand that made it (R216).
          self.start_swing(hand);
          self.end_item_use();
          return;
        }
      }
    }
    if self.try_throw_pearl(events) || self.try_throw_item(events) {
      self.end_item_use();
      return;
    }
    self.finish_meal(ctx);
    if self.using.is_none() {
      self.begin_item_use();
    }
  }

  /// Throws the main-hand ender pearl when the cooldown is over (L2386).
  ///
  /// The pearl starts at the eye and flies along the look direction, and
  /// one is used up unless the player is in creative. Returns whether a
  /// pearl was thrown.
  fn try_throw_pearl(&mut self, events: &mut Vec<PlayerEvent>) -> bool {
    if self.pearl_cooldown > 0 {
      return false;
    }
    let Some(held) = self.inventory.hand(Hand::Main) else {
      return false;
    };
    let item = held.item;
    if !matches!(held.def(self.content).use_kind, ItemUse::ThrowPearl) {
      return false;
    }
    events.push(PlayerEvent::PearlThrown {
      pos: self.eye_pos(),
      velocity: self.look() * PEARL_LAUNCH_SPEED,
    });
    self.pearl_cooldown = PEARL_COOLDOWN_TICKS;
    if !self.abilities.infinite_materials {
      self.inventory.remove(Some(item), 1);
    }
    self.start_swing(Hand::Main);
    true
  }

  /// Throws the main-hand item when it is a thrown kind (R367): a Snowball,
  /// Egg, Fire Charge, Wind Charge, or Experience Bottle. The item starts
  /// at the eye and flies along the look direction at the pearl's launch
  /// speed (APPROX: the spec gives no launch speed for these). A Wind
  /// Charge waits out its cooldown (L2386). One is used up unless the
  /// player is in creative. Returns whether an item was thrown.
  fn try_throw_item(&mut self, events: &mut Vec<PlayerEvent>) -> bool {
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
    events.push(PlayerEvent::Thrown {
      kind,
      pos: self.eye_pos(),
      velocity: self.look() * PEARL_LAUNCH_SPEED,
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
  /// stack is made in the selected slot. A block with no item form picks
  /// nothing, and spectators pick nothing.
  fn apply_pick_block(
    &mut self,
    input: &PlayerInput,
    hit: Option<BlockHit>,
    w: &World,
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
    let Some(item) = c.items.block_item(c.blocks.block_of(state)) else {
      return;
    };
    let held = self.inventory.hand(Hand::Main).map(|s| s.item);
    if held == Some(item) {
      return;
    }
    let picked = self.inventory.select_item(item);
    if picked {
      self.cancel_item_change();
    } else if self.abilities.infinite_materials {
      let max = c.items.def(item).max_stack;
      *self.inventory.hand_mut(Hand::Main) =
        Some(ItemStack::new(item, max, c));
      self.cancel_item_change();
    }
  }

  /// Starts the first-person swing of `hand` (R216). The attack cooldown
  /// is left as it is.
  fn start_swing(&mut self, hand: Hand) {
    self.swing_hand = hand;
    self.ticks_since_hand_swing = 0;
  }

  /// Starts an eating or blocking use of the main-hand item, when the
  /// item allows it: food only while hunger is below the maximum or
  /// the food is always edible (Spec 9.3.5).
  fn begin_item_use(&mut self) {
    let c = self.content;
    let Some(stack) = self.inventory.hand(Hand::Main) else {
      return;
    };
    let def = stack.def(c);
    let startable = match def.use_kind {
      ItemUse::Eat => def.food.as_ref().is_some_and(|f| {
        f.always_edible || self.food.level < MAX_FOOD_LEVEL
      }),
      ItemUse::Block => true,
      _ => false,
    };
    if startable {
      self.using = Some(ItemUseState {
        hand: Hand::Main,
        item: stack.item,
        ticks: 0,
        kind: def.use_kind,
      });
    }
  }

  /// Ends an eating or blocking use; other uses are left as they are.
  fn end_item_use(&mut self) {
    let ends = self
      .using
      .is_some_and(|u| matches!(u.kind, ItemUse::Eat | ItemUse::Block));
    if ends {
      self.using = None;
    }
  }

  /// Finishes the meal in hand once its eating time has run: hunger and
  /// saturation rise, the food's effects roll (Spec 9.3.5), and one item
  /// is used up.
  fn finish_meal(&mut self, ctx: &mut PlayerTickContext<'_>) {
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
        self.effects.add(e);
      }
    }
    self.absorption = self.absorption.max(self.effects.absorption_limit());
    let slot = self.inventory.hand_mut(Hand::Main);
    let stack = slot.as_mut().expect("the eaten item is in the main hand");
    if stack.count > 1 {
      stack.count -= 1;
    } else {
      *slot = None;
    }
    self.using = None;
  }

  /// Fall damage on landing (Spec 9.5): the distance over the safe
  /// distance, times the landing block's factor and the player's
  /// multiplier, rounded down. Flying players and fall-immune bodies
  /// take none.
  ///
  /// # Panics
  ///
  /// When the landing names no block below, which the body rules out.
  fn apply_fall(
    &mut self,
    travel: &TravelOutcome,
    w: &mut World,
    rng: &mut Rng,
  ) {
    let Some(distance) = travel.landed else {
      return;
    };
    if self.abilities.may_fly || self.body.params.fall_immune {
      return;
    }
    let state = travel
      .landed_on
      .expect("a landing has a block below the feet");
    let c = self.content;
    let factor = c.blocks.def(c.blocks.block_of(state)).fall_damage_factor;
    let points = (distance - SAFE_FALL_DISTANCE)
      * f64::from(factor)
      * PLAYER_FALL_MULTIPLIER
      + FALL_POINT_SLACK;
    let points = points.floor();
    if points >= 1.0 {
      let src = DamageSource::new(DamageType::Fall);
      self.hurt(&src, points as f32, w, rng);
    }
  }

  /// Air and drowning for this tick (Spec 9.4). Water breathing and
  /// creative invulnerability keep the air up.
  fn apply_air(&mut self, w: &mut World, rng: &mut Rng) {
    // Water Breathing is not in the v1 catalog (R79); invulnerability
    // is the only grant.
    let breathes = self.abilities.invulnerable;
    if let Some(damage) = self.body.tick_air(breathes) {
      let src = DamageSource::new(DamageType::Drown);
      self.hurt(&src, damage, w, rng);
    }
  }

  /// The hit one swing at `t` makes at `strength` (Spec 10.3.2 steps
  /// 1 to 6), or `None` when the swing does nothing.
  ///
  /// Present: the Sharpness, Smite, Bane of Arthropods, and Knockback
  /// enchantments of the held weapon (R335). Absent: the other weapon
  /// enchantments (R335 gaps), the mace smash (SHOULD, R26), Strength
  /// and Weakness (no variant in the v1 catalog, R79), and the sweep
  /// (SHOULD, 10.3.3): a sweep needs damage routes to other creatures
  /// that `PlayerEvent` does not carry.
  fn melee_hit(&self, t: EntityTarget, strength: f32) -> Option<MeleeHit> {
    let tool = self.held_tool();
    let weapon =
      tool.map_or(0.0, |w| w.attack_damage + w.material.attack_bonus());
    let base = BARE_HAND_DAMAGE + weapon;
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
    let disables_shield = tool.is_some_and(|t| t.kind == ToolKind::Axe);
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
  /// restarts (L4698).
  fn cancel_item_change(&mut self) {
    self.using = None;
    self.ticks_since_swing = 0;
  }

  /// Emits the death event once, with the drops and experience (Spec
  /// 9.9.1). Spectators drop nothing, and a kept inventory drops
  /// nothing (L4137).
  fn report_death(&mut self, w: &World, events: &mut Vec<PlayerEvent>) {
    if self.death_reported {
      return;
    }
    self.death_reported = true;
    self.last_death = Some(BlockPos::containing(self.body.pos));
    let keep = w.rules.keep_inventory;
    let spectator = self.game_mode == GameMode::Spectator;
    let (drops, xp) = if spectator || keep {
      (Vec::new(), 0)
    } else {
      (self.inventory.take_all(), self.experience.death_drop())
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

/// A visible effect that lasts a fixed number of ticks.
fn timed_effect(
  effect: StatusEffect,
  amplifier: u8,
  ticks: u32,
) -> EffectInstance {
  EffectInstance {
    effect,
    amplifier,
    duration: Some(ticks),
    ambient: false,
    show_particles: true,
    show_icon: true,
    hidden: None,
    elapsed: 0,
  }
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

/// The feet position of a standing spot in `cell`, or `None`: the
/// player's box must be free and the cell below must be solid.
fn stand_spot(w: &World, cell: BlockPos) -> Option<Vec3> {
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
    .expect("a safe spot lies within the respawn radius")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_items::{
    ArmorStats, BlockEntities, BlockEntity, Container, Hand, ItemStack,
    PlayerInventory,
  };

  use super::{Player, WIND_CHARGE_COOLDOWN_TICKS};
  use crate::game_mode::GameMode;
  use crate::{EntityTarget, PlayerEvent, PlayerTickContext};
  use haiku_content::{
    ArmorMaterial, ArmorPiece, BlockKind, Content, DamageSource, DamageType,
    Enchantment, ItemKind, ThrownKind, ToolKind, ToolMaterial,
  };
  use haiku_core::{
    Aabb, BlockPos, ChunkPos, DimensionHeights, EntityId, Rng, Vec3,
  };
  use haiku_world::{Chunk, SetBlockFlags, World};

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
    assert!(player.try_throw_pearl(&mut events));
    assert!(!player.try_throw_pearl(&mut events), "the cooldown holds");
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
    assert!(player.try_throw_item(&mut events));
    assert!(!player.try_throw_item(&mut events), "the cooldown holds");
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
  fn r367_a_held_snowball_has_no_cooldown() {
    let content = Content::get();
    let mut player =
      Player::new(Vec3::new(0.0, 64.0, 0.0), GameMode::Survival, content);
    let kind = haiku_content::ItemKind::Snowball;
    let snow = content.items.id(kind);
    *player.inventory.hand_mut(Hand::Main) =
      Some(ItemStack::of(kind, 2, content));
    let mut events = Vec::new();
    assert!(player.try_throw_item(&mut events));
    assert!(player.try_throw_item(&mut events), "no cooldown");
    assert_eq!(events.len(), 2);
    assert_eq!(player.inventory.count(snow), 0, "both are used up");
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
    assert!(p.try_throw_pearl(&mut Vec::new()));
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

  #[test]
  fn r380_a_landed_hit_sets_the_flag_until_it_is_taken() {
    let mut w = r363_world();
    let mut p = player(GameMode::Survival);
    let src = DamageSource::new(DamageType::PlayerAttack);
    assert!(!p.take_landed_hit(), "no hit yet");
    p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert!(p.take_landed_hit(), "the hit landed");
    assert!(!p.take_landed_hit(), "the flag is taken once");
  }

  #[test]
  fn r380_a_hit_the_window_refuses_sets_no_flag() {
    let mut w = r363_world();
    let mut p = player(GameMode::Survival);
    let src = DamageSource::new(DamageType::PlayerAttack);
    p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert!(p.take_landed_hit());
    p.hurt(&src, 4.0, &mut w, &mut Rng::new(0));
    assert!(!p.take_landed_hit(), "an equal hit inside the window");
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
}
