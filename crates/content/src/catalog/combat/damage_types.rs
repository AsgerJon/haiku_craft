//! Spec 10.1, 9.3.6 (L4562-L4649)(L4022-L4025): expected rows 23.
//!
//! One `DamageTypeDef` per `DamageType` (R37 for exhaustion).
//!
//! Row format and naming: crates/content/README.md.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::{DamageScaling, DamageType, DamageTypeDef};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// One row per damage type (Spec 10.1.2, 9.3.6).
pub(crate) const DAMAGE_TYPES: &[DamageTypeDef] = &[
  // [L4579][L4024] Generic: unspecified harm.
  DamageTypeDef {
    kind: DamageType::Generic,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} died",
  },
  // [L4580][L4024][L4641] Generic Kill: the amount is the largest value.
  DamageTypeDef {
    kind: DamageType::GenericKill,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(f32::MAX),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: true,
    bypasses_effects: true,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was removed",
  },
  // [L4581][L4024][L4641] Out of World: 4 points, same bypasses.
  DamageTypeDef {
    kind: DamageType::OutOfWorld,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(4.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: true,
    bypasses_effects: true,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} fell out of the world",
  },
  // [L4583][L4024] Fall: fall distance minus the safe distance.
  DamageTypeDef {
    kind: DamageType::Fall,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: true,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} hit the ground too hard",
  },
  // [L4587][L4024] In Wall: 1 point at a time.
  DamageTypeDef {
    kind: DamageType::InWall,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} suffocated in a wall",
  },
  // [L4588][L4024] Cramming: 6 points.
  DamageTypeDef {
    kind: DamageType::Cramming,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(6.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was squashed by a crowd",
  },
  // [L4589][L4024] Drown: 2 points when the air is below -20.
  DamageTypeDef {
    kind: DamageType::Drown,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(2.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} drowned",
  },
  // [L4590][L4024] Starve: 1 point, ignores status effects.
  DamageTypeDef {
    kind: DamageType::Starve,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: true,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} starved to death",
  },
  // [L4591][L4024] Freeze: 1 point (the spec's 5 for some mobs is not
  // representable here).
  DamageTypeDef {
    kind: DamageType::Freeze,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} froze to death",
  },
  // [L4594][L4024] Magic: harming potions, Instant Damage, poison.
  DamageTypeDef {
    kind: DamageType::Magic,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was killed by magic",
  },
  // [L4603][L4022][L4638] In Fire: 1 point (normal fire), fire category.
  DamageTypeDef {
    kind: DamageType::InFire,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: true,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} walked into fire",
  },
  // [L4604][L4024][L4638] On Fire: 1 point per burn second, fire.
  DamageTypeDef {
    kind: DamageType::OnFire,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: true,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} burned to death",
  },
  // [L4605][L4022][L4638] Lava: 4 points, fire category.
  DamageTypeDef {
    kind: DamageType::Lava,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(4.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: true,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} tried to swim in lava",
  },
  // [L4606][L4022][L4638] Hot Floor: 1 point, fire category.
  DamageTypeDef {
    kind: DamageType::HotFloor,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: true,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} stepped on a hot floor",
  },
  // [L4610][L4022][L4638] Lightning Bolt: 5 points, pierces shield.
  DamageTypeDef {
    kind: DamageType::LightningBolt,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(5.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was struck by lightning",
  },
  // [L4614][L4022][L4638] Cactus: 1 point, pierces shield.
  DamageTypeDef {
    kind: DamageType::Cactus,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was pricked to death",
  },
  // [L4615][L4022][L4638] Sweet Berry Bush: 1 point while moving inside,
  // pierces shield, no knockback; exhaustion 0.1.
  DamageTypeDef {
    kind: DamageType::SweetBerryBush,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: Some(1.0),
    ignores_armor: false,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was poked to death by a sweet berry bush",
  },
  // [L4616][L4022][L4645] Falling Block: fall damage, strikes helmets.
  DamageTypeDef {
    kind: DamageType::FallingBlock,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: false,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: true,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was squashed by a falling block",
  },
  // [L4620][L4022] Player Attack: a player's melee hit.
  DamageTypeDef {
    kind: DamageType::PlayerAttack,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: false,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: true,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was slain",
  },
  // [L4621][L4022] Mob Attack: a creature's melee hit.
  DamageTypeDef {
    kind: DamageType::MobAttack,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: false,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was slain by a mob",
  },
  // [L4623][L4022] Arrow: arrows from bows, crossbows, skeletons.
  DamageTypeDef {
    kind: DamageType::Arrow,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: false,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: true,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was shot",
  },
  // [L4625][L4022] Thrown: snowballs, eggs, and similar thrown objects
  // (R367). Exhaustion 0.1 and scaling as the arrow (L4022). Only the
  // Blaze's 3 damage (L3841) would use it, and no Blaze is built.
  DamageTypeDef {
    kind: DamageType::Thrown,
    exhaustion: 0.1,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: false,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: true,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was hit by a thrown item",
  },
  // [L4633][L4023] Explosion: blast, always scaled.
  DamageTypeDef {
    kind: DamageType::Explosion,
    exhaustion: 0.1,
    scaling: DamageScaling::Always,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: true,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} blew up",
  },
  // [L4633][L4023] Player Explosion: blast by a player, always scaled.
  DamageTypeDef {
    kind: DamageType::PlayerExplosion,
    exhaustion: 0.1,
    scaling: DamageScaling::Always,
    fixed_amount: None,
    ignores_armor: false,
    pierces_shield: false,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: true,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} was blown up by a player",
  },
  // [L4586][L4637] Fly Into Wall: crashing while gliding. It ignores armor,
  // pierces shields and does not push (R558).
  DamageTypeDef {
    kind: DamageType::FlyIntoWall,
    exhaustion: 0.0,
    scaling: DamageScaling::WhenCausedByLivingNonPlayer,
    fixed_amount: None,
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: false,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    // APPROX: the spec gives no death message text.
    death_message: "{victim} flew into a wall too fast",
  },
  // Rammed: she hits him straight on (docs/dragon_design.md, 6.5; R640).
  // APPROX, a type of our own and every value of it: armour, shield,
  // effects and the difficulty do not count. A player in Creative and a
  // totem survive it, since it does not bypass invulnerability.
  DamageTypeDef {
    kind: DamageType::Rammed,
    exhaustion: 0.1,
    scaling: DamageScaling::Never,
    fixed_amount: None,
    ignores_armor: true,
    pierces_shield: true,
    no_knockback: true,
    bypasses_invulnerability: false,
    bypasses_effects: true,
    is_fire: false,
    is_explosion: false,
    is_projectile: false,
    is_fall: false,
    hurts_helmet: false,
    is_player_attack: false,
    death_message: "{victim} stood in the way of the dragon",
  },
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
