//! The recipe of every sound event (architecture R378).
//!
//! Row comments cite the spec in brackets. APPROX marks a value the
//! spec does not state. The spec names sound events by subtitle only
//! (L5960: no sound files, variant counts, or per-event volume and
//! pitch), so every duration, attack, decay, frequency, and gain below
//! is APPROX. The peak is APPROX too (`DEFAULT_PEAK`, our headroom
//! below full scale), except where the spec gives a volume value,
//! which is marked spec.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use crate::layer::Layer;
use crate::recipe::SoundRecipe;
use crate::sound::Sound;
use crate::wave::Wave;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Peak of a sound with no stated volume.
///
/// APPROX: the spec gives loudness only as volume multipliers (L6295,
/// L5576, L6299, L4078). 0.8 leaves headroom below full scale.
const DEFAULT_PEAK: f32 = 0.8;

// [L6271] generic hurt. APPROX: timing, voices, gains.
const HURT: SoundRecipe = SoundRecipe {
  duration_ms: 200,
  attack_ms: 2,
  decay_ms: 120,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 320.0, 180.0, 0.5),
    Layer::new(Wave::Noise, 1800.0, 600.0, 0.3),
  ],
};

// [L6271] generic death. APPROX: timing, voices, gains.
const DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 700,
  attack_ms: 5,
  decay_ms: 500,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 300.0, 60.0, 0.45),
    Layer::new(Wave::Sine, 200.0, 40.0, 0.3),
  ],
};

// [L6271] big fall. APPROX: timing, voices, gains.
const BIG_FALL: SoundRecipe = SoundRecipe {
  duration_ms: 400,
  attack_ms: 2,
  decay_ms: 300,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 140.0, 40.0, 0.8),
    Layer::new(Wave::Noise, 400.0, 150.0, 0.4),
  ],
};

// [L6271] small fall. APPROX: timing, voices, gains.
const SMALL_FALL: SoundRecipe = SoundRecipe {
  duration_ms: 200,
  attack_ms: 2,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 180.0, 90.0, 0.6),
    Layer::new(Wave::Noise, 900.0, 400.0, 0.2),
  ],
};

// [L6271, L6304] splash on entering water. APPROX: all values.
const SPLASH: SoundRecipe = SoundRecipe {
  duration_ms: 450,
  attack_ms: 5,
  decay_ms: 380,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 6000.0, 1500.0, 0.8),
    Layer::new(Wave::Sine, 600.0, 300.0, 0.1),
  ],
};

// [L6271] explosion. APPROX: all values.
const EXPLODE: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 3,
  decay_ms: 800,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 1200.0, 120.0, 1.0),
    Layer::new(Wave::Sine, 90.0, 30.0, 0.6),
  ],
};

// [L6271, L2064] fire put out by a punch or water. APPROX: all values.
const EXTINGUISH_FIRE: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 2,
  decay_ms: 200,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 3000.0, 1000.0, 0.6),
    Layer::new(Wave::Sine, 700.0, 400.0, 0.2),
  ],
};

// [L6271, L2640] eating, repeated every 4 ticks while eating (the
// repeat is the caller's). APPROX: all values.
const EAT: SoundRecipe = SoundRecipe {
  duration_ms: 180,
  attack_ms: 2,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 2500.0, 900.0, 0.5),
    Layer::new(Wave::Square, 220.0, 160.0, 0.2),
  ],
};

// [L6272, L2640] burp when eating ends. APPROX: all values.
const BURP: SoundRecipe = SoundRecipe {
  duration_ms: 500,
  attack_ms: 10,
  decay_ms: 400,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 110.0, 70.0, 0.5),
    Layer::new(Wave::Noise, 300.0, 150.0, 0.2),
  ],
};

// [L6272] item pickup. APPROX: all values.
const ITEM_PICKUP: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 1,
  decay_ms: 100,
  peak: DEFAULT_PEAK,
  layers: &[Layer::new(Wave::Sine, 880.0, 1320.0, 0.6)],
};

// [L6272] item break, "item break and pickup". APPROX: all values.
const ITEM_BREAK: SoundRecipe = SoundRecipe {
  duration_ms: 200,
  attack_ms: 1,
  decay_ms: 180,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 700.0, 300.0, 0.4),
    Layer::new(Wave::Noise, 4000.0, 2000.0, 0.3),
  ],
};

// [L6272] experience orb pickup. APPROX: all values.
const EXPERIENCE_PICKUP: SoundRecipe = SoundRecipe {
  duration_ms: 150,
  attack_ms: 1,
  decay_ms: 130,
  peak: DEFAULT_PEAK,
  layers: &[Layer::new(Wave::Sine, 1000.0, 1600.0, 0.6)],
};

// [L4076 to L4078, L6272] level up. The peak 0.75 is spec (L4078): the
// volume is 75 percent at level 30 and above; the caller scales lower
// levels. APPROX: timing, voices, gains.
const LEVEL_UP: SoundRecipe = SoundRecipe {
  duration_ms: 800,
  attack_ms: 5,
  decay_ms: 600,
  peak: 0.75,
  layers: &[
    Layer::new(Wave::Sine, 523.0, 1046.0, 0.6),
    Layer::new(Wave::Square, 659.0, 1319.0, 0.2),
  ],
};

// [L6272] player teleport. APPROX: all values.
const TELEPORT: SoundRecipe = SoundRecipe {
  duration_ms: 400,
  attack_ms: 10,
  decay_ms: 300,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 200.0, 1200.0, 0.5),
    Layer::new(Wave::Noise, 5000.0, 2000.0, 0.2),
  ],
};

// [L4708, L6272] weak swing, under 90 percent strength. APPROX: all.
const ATTACK_WEAK: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 1,
  decay_ms: 100,
  peak: DEFAULT_PEAK,
  layers: &[Layer::new(Wave::Noise, 1500.0, 500.0, 0.7)],
};

// [L4708, L6272] strong swing. APPROX: all values.
const ATTACK_STRONG: SoundRecipe = SoundRecipe {
  duration_ms: 180,
  attack_ms: 1,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 1200.0, 300.0, 0.8),
    Layer::new(Wave::Sine, 150.0, 80.0, 0.4),
  ],
};

// [L4706, L4708, L6272] critical hit. APPROX: all values.
const ATTACK_CRITICAL: SoundRecipe = SoundRecipe {
  duration_ms: 220,
  attack_ms: 1,
  decay_ms: 190,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 4000.0, 1000.0, 0.6),
    Layer::new(Wave::Square, 880.0, 1320.0, 0.3),
  ],
};

// [L4713, L6272] sweep strike on the creatures beside the target.
// APPROX: all values.
const ATTACK_SWEEP: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 5,
  decay_ms: 260,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 500.0, 250.0, 0.6),
    Layer::new(Wave::Noise, 2500.0, 800.0, 0.4),
  ],
};

// [L6272] knockback of a connected attack. APPROX: all values.
const ATTACK_KNOCKBACK: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 1,
  decay_ms: 220,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 180.0, 70.0, 0.7),
    Layer::new(Wave::Noise, 800.0, 300.0, 0.3),
  ],
};

// [L4709] attack that fails to damage. The spec names the sound at
// L4709 but not in the subtitle list. APPROX: all values.
const ATTACK_NO_DAMAGE: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 1,
  decay_ms: 100,
  peak: DEFAULT_PEAK,
  layers: &[Layer::new(Wave::Square, 260.0, 200.0, 0.3)],
};

// [L6281, L6295] generic block place. The block sound families give
// the five sounds (L6295); this is the generic one, not a per-material
// variant. APPROX: all values.
const BLOCK_PLACE: SoundRecipe = SoundRecipe {
  duration_ms: 100,
  attack_ms: 1,
  decay_ms: 80,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 1400.0, 700.0, 0.7),
    Layer::new(Wave::Sine, 240.0, 200.0, 0.3),
  ],
};

// [L6281, L6295] generic block break. APPROX: all values.
const BLOCK_BREAK: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 1,
  decay_ms: 220,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 2400.0, 500.0, 0.9),
    Layer::new(Wave::Square, 200.0, 120.0, 0.2),
  ],
};

// [L6293, L6299, L6281] generic footstep. The peak 0.15 is spec: the
// step volume is the sound type's volume (1.0 by default) times 0.15.
// APPROX: timing, voices.
const BLOCK_STEP: SoundRecipe = SoundRecipe {
  duration_ms: 90,
  attack_ms: 1,
  decay_ms: 70,
  peak: 0.15,
  layers: &[Layer::new(Wave::Noise, 800.0, 400.0, 0.6)],
};

// [L6281, L6295] generic block hit while mined. APPROX: all values.
const BLOCK_HIT: SoundRecipe = SoundRecipe {
  duration_ms: 80,
  attack_ms: 1,
  decay_ms: 60,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 1800.0, 900.0, 0.6),
    Layer::new(Wave::Sine, 300.0, 250.0, 0.2),
  ],
};

// [L6281, L6295] generic block fall. APPROX: all values.
const BLOCK_FALL: SoundRecipe = SoundRecipe {
  duration_ms: 200,
  attack_ms: 1,
  decay_ms: 170,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 700.0, 250.0, 0.9),
    Layer::new(Wave::Sine, 160.0, 90.0, 0.3),
  ],
};

// [L6276] chest open. APPROX: all values.
const CHEST_OPEN: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 3,
  decay_ms: 300,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 1000.0, 500.0, 0.4),
    Layer::new(Wave::Square, 180.0, 260.0, 0.3),
  ],
};

// [L6276] chest close. APPROX: all values.
const CHEST_CLOSE: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 2,
  decay_ms: 220,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 900.0, 400.0, 0.5),
    Layer::new(Wave::Square, 220.0, 150.0, 0.3),
  ],
};

// [L1655, L6276] door, toggled by hand (one sound for every door; the
// spec names the door family, not open and close). APPROX: all values.
const DOOR: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 2,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 260.0, 200.0, 0.3),
    Layer::new(Wave::Noise, 1500.0, 500.0, 0.4),
  ],
};

// [L6277, L2275] button, lever, or pressure plate click, and the empty
// dispenser's click (a different sound, one click here). APPROX: all.
const CLICK: SoundRecipe = SoundRecipe {
  duration_ms: 40,
  attack_ms: 1,
  decay_ms: 30,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 1200.0, 1200.0, 0.5),
    Layer::new(Wave::Noise, 4000.0, 4000.0, 0.2),
  ],
};

// [L2259, L6277] piston extend or retract. APPROX: all values.
const PISTON_MOVE: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 2,
  decay_ms: 300,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 110.0, 80.0, 0.4),
    Layer::new(Wave::Noise, 700.0, 300.0, 0.5),
  ],
};

// [L1999, L6279, L6295] anvil landing. The peak 0.3 is spec (L6295):
// the anvil sound type's volume is 0.3. APPROX: timing, voices.
const ANVIL_LAND: SoundRecipe = SoundRecipe {
  duration_ms: 400,
  attack_ms: 1,
  decay_ms: 350,
  peak: 0.3,
  layers: &[
    Layer::new(Wave::Square, 300.0, 180.0, 0.5),
    Layer::new(Wave::Noise, 3000.0, 800.0, 0.5),
  ],
};

// [L1901] conversion fizz, for example lava becoming basalt. APPROX.
const FIZZ: SoundRecipe = SoundRecipe {
  duration_ms: 500,
  attack_ms: 10,
  decay_ms: 400,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 5000.0, 2500.0, 0.7),
    Layer::new(Wave::Sine, 900.0, 1200.0, 0.2),
  ],
};

// [L2548] shield break, its own sound. APPROX: all values.
const SHIELD_BREAK: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 1,
  decay_ms: 300,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 900.0, 300.0, 0.5),
    Layer::new(Wave::Noise, 2500.0, 600.0, 0.6),
  ],
};

// [L5576, L6278] bubble pop. The peak 0.5 is spec (L5576): the first
// pop starts at volume 0.5 and pitch 1.0 (the rise is the caller's).
// APPROX: timing, voice.
const BUBBLE_POP: SoundRecipe = SoundRecipe {
  duration_ms: 80,
  attack_ms: 1,
  decay_ms: 60,
  peak: 0.5,
  layers: &[Layer::new(Wave::Sine, 400.0, 1200.0, 0.8)],
};

// [L6279] portal travel. APPROX: all values.
const PORTAL_TRAVEL: SoundRecipe = SoundRecipe {
  duration_ms: 700,
  attack_ms: 50,
  decay_ms: 500,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 200.0, 800.0, 0.5),
    Layer::new(Wave::Noise, 1500.0, 3000.0, 0.2),
  ],
};

// [L6350] thunder, a far rumble after the lightning. APPROX: all.
const THUNDER: SoundRecipe = SoundRecipe {
  duration_ms: 2500,
  attack_ms: 5,
  decay_ms: 2000,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 400.0, 60.0, 1.0),
    Layer::new(Wave::Sine, 60.0, 30.0, 0.3),
  ],
};

// [L6350] lightning impact. APPROX: all values.
const LIGHTNING_IMPACT: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 1,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 6000.0, 1000.0, 1.0),
    Layer::new(Wave::Square, 120.0, 60.0, 0.3),
  ],
};

// [L91, L6341] cave mood, the spooky sound of a dark place. APPROX.
const CAVE_MOOD: SoundRecipe = SoundRecipe {
  duration_ms: 2500,
  attack_ms: 400,
  decay_ms: 1800,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 110.0, 90.0, 0.4),
    Layer::new(Wave::Noise, 300.0, 150.0, 0.2),
  ],
};

// Footstep recipes (R382). The spec gives the step volume as 0.15 of
// the sound type's volume (L6299), so each step is generated at full
// scale and `Footstep::gain` carries the 0.15. APPROX: the peak 1.0 is
// our choice of full scale, and every timing and voice below is APPROX,
// since the spec names no step sound.

// [L6293, L6299] stone footstep, variant 1. APPROX: timing, voices.
const STEP_STONE_1: SoundRecipe = SoundRecipe {
  duration_ms: 80,
  attack_ms: 1,
  decay_ms: 60,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 1600.0, 700.0, 0.7),
    Layer::new(Wave::Sine, 260.0, 200.0, 0.3),
  ],
};

// [L6293, L6299] stone footstep, variant 2. APPROX: timing, voices.
const STEP_STONE_2: SoundRecipe = SoundRecipe {
  duration_ms: 85,
  attack_ms: 1,
  decay_ms: 64,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 1400.0, 600.0, 0.7),
    Layer::new(Wave::Sine, 300.0, 230.0, 0.3),
  ],
};

// [L6293, L6299] stone footstep, variant 3. APPROX: timing, voices.
const STEP_STONE_3: SoundRecipe = SoundRecipe {
  duration_ms: 75,
  attack_ms: 1,
  decay_ms: 56,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 1800.0, 800.0, 0.6),
    Layer::new(Wave::Sine, 230.0, 170.0, 0.35),
  ],
};

// [L6293, L6299] wood footstep, variant 1. APPROX: timing, voices.
const STEP_WOOD_1: SoundRecipe = SoundRecipe {
  duration_ms: 100,
  attack_ms: 1,
  decay_ms: 70,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Square, 340.0, 250.0, 0.4),
    Layer::new(Wave::Noise, 1100.0, 500.0, 0.4),
  ],
};

// [L6293, L6299] wood footstep, variant 2. APPROX: timing, voices.
const STEP_WOOD_2: SoundRecipe = SoundRecipe {
  duration_ms: 95,
  attack_ms: 1,
  decay_ms: 68,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Square, 380.0, 280.0, 0.4),
    Layer::new(Wave::Noise, 1000.0, 450.0, 0.4),
  ],
};

// [L6293, L6299] wood footstep, variant 3. APPROX: timing, voices.
const STEP_WOOD_3: SoundRecipe = SoundRecipe {
  duration_ms: 105,
  attack_ms: 1,
  decay_ms: 74,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Square, 300.0, 220.0, 0.4),
    Layer::new(Wave::Noise, 1250.0, 550.0, 0.35),
  ],
};

// [L6293, L6299] grass and plant footstep, variant 1. APPROX.
const STEP_GRASS_1: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 2,
  decay_ms: 90,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 2200.0, 900.0, 0.6),
    Layer::new(Wave::Sine, 150.0, 120.0, 0.15),
  ],
};

// [L6293, L6299] grass and plant footstep, variant 2. APPROX.
const STEP_GRASS_2: SoundRecipe = SoundRecipe {
  duration_ms: 110,
  attack_ms: 2,
  decay_ms: 84,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 2600.0, 1000.0, 0.6),
    Layer::new(Wave::Sine, 170.0, 130.0, 0.15),
  ],
};

// [L6293, L6299] grass and plant footstep, variant 3. APPROX.
const STEP_GRASS_3: SoundRecipe = SoundRecipe {
  duration_ms: 130,
  attack_ms: 2,
  decay_ms: 98,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 1900.0, 800.0, 0.6),
    Layer::new(Wave::Sine, 130.0, 105.0, 0.2),
  ],
};

// [L6293, L6299] gravel footstep, variant 1. APPROX: timing, voices.
const STEP_GRAVEL_1: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 1,
  decay_ms: 80,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 3200.0, 1400.0, 0.8),
    Layer::new(Wave::Sine, 200.0, 160.0, 0.1),
  ],
};

// [L6293, L6299] gravel footstep, variant 2. APPROX: timing, voices.
const STEP_GRAVEL_2: SoundRecipe = SoundRecipe {
  duration_ms: 110,
  attack_ms: 1,
  decay_ms: 76,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 2800.0, 1200.0, 0.8),
    Layer::new(Wave::Sine, 220.0, 170.0, 0.1),
  ],
};

// [L6293, L6299] gravel footstep, variant 3. APPROX: timing, voices.
const STEP_GRAVEL_3: SoundRecipe = SoundRecipe {
  duration_ms: 130,
  attack_ms: 1,
  decay_ms: 86,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 3600.0, 1600.0, 0.7),
    Layer::new(Wave::Sine, 180.0, 150.0, 0.12),
  ],
};

// [L6293, L6299] sand footstep, variant 1. APPROX: timing, voices.
const STEP_SAND_1: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 3,
  decay_ms: 90,
  peak: 1.0,
  layers: &[Layer::new(Wave::Noise, 1800.0, 700.0, 0.7)],
};

// [L6293, L6299] sand footstep, variant 2. APPROX: timing, voices.
const STEP_SAND_2: SoundRecipe = SoundRecipe {
  duration_ms: 110,
  attack_ms: 3,
  decay_ms: 84,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 2000.0, 800.0, 0.7),
    Layer::new(Wave::Sine, 190.0, 160.0, 0.08),
  ],
};

// [L6293, L6299] sand footstep, variant 3. APPROX: timing, voices.
const STEP_SAND_3: SoundRecipe = SoundRecipe {
  duration_ms: 135,
  attack_ms: 3,
  decay_ms: 100,
  peak: 1.0,
  layers: &[Layer::new(Wave::Noise, 1600.0, 650.0, 0.7)],
};

// [L6293, L6299] snow footstep, variant 1. APPROX: timing, voices.
const STEP_SNOW_1: SoundRecipe = SoundRecipe {
  duration_ms: 100,
  attack_ms: 1,
  decay_ms: 70,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 4200.0, 1600.0, 0.7),
    Layer::new(Wave::Sine, 900.0, 700.0, 0.08),
  ],
};

// [L6293, L6299] snow footstep, variant 2. APPROX: timing, voices.
const STEP_SNOW_2: SoundRecipe = SoundRecipe {
  duration_ms: 115,
  attack_ms: 1,
  decay_ms: 82,
  peak: 1.0,
  layers: &[Layer::new(Wave::Noise, 3800.0, 1400.0, 0.7)],
};

// [L6293, L6299] snow footstep, variant 3. APPROX: timing, voices.
const STEP_SNOW_3: SoundRecipe = SoundRecipe {
  duration_ms: 95,
  attack_ms: 1,
  decay_ms: 66,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Noise, 4600.0, 1800.0, 0.6),
    Layer::new(Wave::Sine, 1000.0, 800.0, 0.06),
  ],
};

// [L6293, L6299] metal footstep, variant 1. APPROX: timing, voices.
// The metal pitch 1.5 (L6295) is `Footstep::pitch`, not the buffer.
const STEP_METAL_1: SoundRecipe = SoundRecipe {
  duration_ms: 140,
  attack_ms: 1,
  decay_ms: 110,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 900.0, 700.0, 0.35),
    Layer::new(Wave::Square, 1800.0, 1300.0, 0.1),
  ],
};

// [L6293, L6299] metal footstep, variant 2. APPROX: timing, voices.
const STEP_METAL_2: SoundRecipe = SoundRecipe {
  duration_ms: 130,
  attack_ms: 1,
  decay_ms: 100,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 1000.0, 760.0, 0.35),
    Layer::new(Wave::Square, 1700.0, 1200.0, 0.1),
  ],
};

// [L6293, L6299] metal footstep, variant 3. APPROX: timing, voices.
const STEP_METAL_3: SoundRecipe = SoundRecipe {
  duration_ms: 150,
  attack_ms: 1,
  decay_ms: 118,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 820.0, 640.0, 0.35),
    Layer::new(Wave::Square, 1900.0, 1400.0, 0.08),
  ],
};

// [L6293, L6299] glass and crystal footstep, variant 1. APPROX.
const STEP_GLASS_1: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 1,
  decay_ms: 90,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 2400.0, 1800.0, 0.5),
    Layer::new(Wave::Noise, 5000.0, 2500.0, 0.15),
  ],
};

// [L6293, L6299] glass and crystal footstep, variant 2. APPROX.
const STEP_GLASS_2: SoundRecipe = SoundRecipe {
  duration_ms: 110,
  attack_ms: 1,
  decay_ms: 84,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 2700.0, 2000.0, 0.5),
    Layer::new(Wave::Noise, 4600.0, 2200.0, 0.15),
  ],
};

// [L6293, L6299] glass and crystal footstep, variant 3. APPROX.
const STEP_GLASS_3: SoundRecipe = SoundRecipe {
  duration_ms: 130,
  attack_ms: 1,
  decay_ms: 98,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 2200.0, 1700.0, 0.5),
    Layer::new(Wave::Noise, 5400.0, 2700.0, 0.12),
  ],
};

// [L6293, L6299] soft block footstep, variant 1. APPROX: timing, voices.
const STEP_SOFT_1: SoundRecipe = SoundRecipe {
  duration_ms: 110,
  attack_ms: 2,
  decay_ms: 80,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 130.0, 95.0, 0.6),
    Layer::new(Wave::Noise, 500.0, 250.0, 0.2),
  ],
};

// [L6293, L6299] soft block footstep, variant 2. APPROX: timing, voices.
const STEP_SOFT_2: SoundRecipe = SoundRecipe {
  duration_ms: 100,
  attack_ms: 2,
  decay_ms: 74,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 150.0, 110.0, 0.6),
    Layer::new(Wave::Noise, 600.0, 300.0, 0.2),
  ],
};

// [L6293, L6299] soft block footstep, variant 3. APPROX: timing, voices.
const STEP_SOFT_3: SoundRecipe = SoundRecipe {
  duration_ms: 120,
  attack_ms: 2,
  decay_ms: 88,
  peak: 1.0,
  layers: &[
    Layer::new(Wave::Sine, 115.0, 85.0, 0.6),
    Layer::new(Wave::Noise, 450.0, 220.0, 0.22),
  ],
};

// R383: the mob voices. L6269 gives each creature an ambient, a hurt,
// and a death sound, but no file, pitch, or timbre (L5960). So the
// pitch (the layer frequencies), the wave mix, and the timing of every
// voice below are APPROX, our own per creature. The spec's category
// volumes (L6247 to L6254) are not applied: every voice has
// DEFAULT_PEAK, since no mixer by category is built (a gap).

// [L6269, L6270] pig ambient: a short oink (R383). APPROX: all values.
const PIG_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 450,
  attack_ms: 10,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 240.0, 170.0, 0.35),
    Layer::new(Wave::Sine, 480.0, 340.0, 0.2),
  ],
};

// [L6269, L6270] pig hurt: a high squeal (R383). APPROX: all values.
const PIG_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 3,
  decay_ms: 180,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 520.0, 360.0, 0.4),
    Layer::new(Wave::Noise, 2500.0, 1200.0, 0.15),
  ],
};

// [L6269, L6270] pig death: a long falling squeal (R383). APPROX.
const PIG_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 800,
  attack_ms: 5,
  decay_ms: 550,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 440.0, 150.0, 0.4),
    Layer::new(Wave::Sine, 220.0, 90.0, 0.3),
  ],
};

// [L6269, L6270] cow ambient: a low moo (R383). APPROX: all values.
const COW_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 1200,
  attack_ms: 150,
  decay_ms: 700,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 170.0, 120.0, 0.5),
    Layer::new(Wave::Sine, 340.0, 250.0, 0.15),
  ],
};

// [L6269, L6270] cow hurt: a short low bellow (R383). APPROX.
const COW_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 400,
  attack_ms: 5,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 240.0, 190.0, 0.5),
    Layer::new(Wave::Noise, 900.0, 400.0, 0.2),
  ],
};

// [L6269, L6270] cow death: a long low moan (R383). APPROX: all values.
const COW_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 1000,
  attack_ms: 5,
  decay_ms: 700,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 180.0, 60.0, 0.5),
    Layer::new(Wave::Square, 120.0, 50.0, 0.2),
  ],
};

// [L6269, L6270] sheep ambient: a bleat, with a wavering tone (R383).
// APPROX: all values.
const SHEEP_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 60,
  decay_ms: 350,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 330.0, 290.0, 0.4),
    Layer::new(Wave::Square, 330.0, 290.0, 0.3),
  ],
};

// [L6269, L6270] sheep hurt: a short bleat (R383). APPROX: all values.
const SHEEP_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 3,
  decay_ms: 200,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 400.0, 300.0, 0.35),
    Layer::new(Wave::Noise, 1500.0, 800.0, 0.15),
  ],
};

// [L6269, L6270] sheep death: a long falling bleat (R383). APPROX.
const SHEEP_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 5,
  decay_ms: 600,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 320.0, 140.0, 0.35),
    Layer::new(Wave::Sine, 260.0, 120.0, 0.3),
  ],
};

// [L6269, L6270] chicken ambient: a high cluck (R383). APPROX.
const CHICKEN_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 3,
  decay_ms: 180,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 900.0, 1300.0, 0.3),
    Layer::new(Wave::Noise, 2500.0, 1500.0, 0.1),
  ],
};

// [L6269, L6270] chicken hurt: a squawk (R383). APPROX: all values.
const CHICKEN_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 2,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 1100.0, 700.0, 0.35),
    Layer::new(Wave::Noise, 3000.0, 1500.0, 0.2),
  ],
};

// [L6269, L6270] chicken death: a falling squawk (R383). APPROX.
const CHICKEN_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 500,
  attack_ms: 3,
  decay_ms: 350,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 1000.0, 400.0, 0.35),
    Layer::new(Wave::Noise, 2000.0, 800.0, 0.15),
  ],
};

// [L6269, L6271] zombie ambient: a low groan (R383). APPROX.
const ZOMBIE_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 1400,
  attack_ms: 300,
  decay_ms: 900,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 95.0, 70.0, 0.5),
    Layer::new(Wave::Noise, 400.0, 150.0, 0.25),
    Layer::new(Wave::Square, 60.0, 50.0, 0.15),
  ],
};

// [L6269, L6271] zombie hurt: a rasping grunt (R383). APPROX.
const ZOMBIE_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 2,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 160.0, 110.0, 0.4),
    Layer::new(Wave::Noise, 700.0, 300.0, 0.3),
  ],
};

// [L6269, L6271] zombie death: a long low moan (R383). APPROX.
const ZOMBIE_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 1100,
  attack_ms: 4,
  decay_ms: 800,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 110.0, 40.0, 0.5),
    Layer::new(Wave::Noise, 500.0, 120.0, 0.3),
  ],
};

// [L6269, L6271] skeleton ambient: a bony rattle (R383). APPROX.
const SKELETON_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 600,
  attack_ms: 5,
  decay_ms: 350,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 4000.0, 2500.0, 0.5),
    Layer::new(Wave::Square, 600.0, 500.0, 0.1),
  ],
};

// [L6269, L6271] skeleton hurt: a sharp clatter (R383). APPROX.
const SKELETON_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 2,
  decay_ms: 160,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 3500.0, 1500.0, 0.5),
    Layer::new(Wave::Square, 800.0, 600.0, 0.15),
  ],
};

// [L6269, L6271] skeleton death: a falling clatter (R383). APPROX.
const SKELETON_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 700,
  attack_ms: 3,
  decay_ms: 500,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 2500.0, 600.0, 0.5),
    Layer::new(Wave::Square, 500.0, 200.0, 0.2),
  ],
};

// [L6269, L6271] creeper ambient: a hiss (R383). APPROX: all values.
const CREEPER_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 1200,
  attack_ms: 200,
  decay_ms: 700,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 5000.0, 2500.0, 0.5),
    Layer::new(Wave::Sine, 300.0, 260.0, 0.1),
  ],
};

// [L6269, L6271] creeper hurt: a short hiss (R383). APPROX.
const CREEPER_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 2,
  decay_ms: 200,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 4500.0, 2000.0, 0.5),
    Layer::new(Wave::Sine, 350.0, 250.0, 0.2),
  ],
};

// [L6269, L6271] creeper death: a hiss that falls to a rumble (R383).
// APPROX.
const CREEPER_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 3,
  decay_ms: 650,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Noise, 4000.0, 400.0, 0.6),
    Layer::new(Wave::Sine, 250.0, 60.0, 0.25),
  ],
};

// [L6269, L6271] spider ambient: a chittering click (R383). APPROX.
const SPIDER_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 700,
  attack_ms: 10,
  decay_ms: 350,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 700.0, 900.0, 0.25),
    Layer::new(Wave::Noise, 3000.0, 1200.0, 0.2),
  ],
};

// [L6269, L6271] spider hurt: a sharp chitter (R383). APPROX.
const SPIDER_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 2,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 800.0, 450.0, 0.35),
    Layer::new(Wave::Noise, 2500.0, 1200.0, 0.15),
  ],
};

// [L6269, L6271] spider death: a falling chitter (R383). APPROX.
const SPIDER_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 600,
  attack_ms: 3,
  decay_ms: 400,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 600.0, 120.0, 0.35),
    Layer::new(Wave::Noise, 1500.0, 400.0, 0.2),
  ],
};

// [L6269] villager ambient: a low hum with a warm second voice
// (R383). APPROX: all values.
const VILLAGER_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 1000,
  attack_ms: 120,
  decay_ms: 600,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 210.0, 160.0, 0.5),
    Layer::new(Wave::Sine, 420.0, 330.0, 0.12),
  ],
};

// [L6269] villager hurt: a short nasal grunt (R383). APPROX.
const VILLAGER_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 350,
  attack_ms: 4,
  decay_ms: 220,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 270.0, 210.0, 0.35),
    Layer::new(Wave::Noise, 1200.0, 500.0, 0.15),
  ],
};

// [L6269] villager death: a falling hum (R383). APPROX: all values.
const VILLAGER_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 5,
  decay_ms: 650,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 190.0, 90.0, 0.45),
    Layer::new(Wave::Square, 130.0, 70.0, 0.15),
  ],
};

// [L6269] wolf ambient: a thin whine (R383). APPROX: all values.
const WOLF_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 1200,
  attack_ms: 200,
  decay_ms: 600,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 520.0, 430.0, 0.4),
    Layer::new(Wave::Sine, 1040.0, 860.0, 0.08),
  ],
};

// [L6269] wolf hurt: a sharp yelp (R383). APPROX.
const WOLF_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 250,
  attack_ms: 3,
  decay_ms: 150,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 350.0, 290.0, 0.4),
    Layer::new(Wave::Noise, 1500.0, 700.0, 0.25),
  ],
};

// [L6269] wolf death: a low falling howl (R383). APPROX: all values.
const WOLF_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 800,
  attack_ms: 5,
  decay_ms: 600,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 220.0, 90.0, 0.35),
    Layer::new(Wave::Sine, 160.0, 60.0, 0.25),
  ],
};

// [L6269] cat ambient: a meow, rising then settling (R383).
// APPROX: all values.
const CAT_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 800,
  attack_ms: 60,
  decay_ms: 400,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 560.0, 760.0, 0.4),
    Layer::new(Wave::Sine, 1120.0, 1520.0, 0.06),
  ],
};

// [L6269] cat hurt: a hiss (R383). APPROX: all values.
const CAT_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 300,
  attack_ms: 3,
  decay_ms: 200,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 1400.0, 900.0, 0.4),
    Layer::new(Wave::Noise, 2000.0, 900.0, 0.12),
  ],
};

// [L6269] cat death: a long falling wail (R383). APPROX.
const CAT_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 700,
  attack_ms: 5,
  decay_ms: 500,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 480.0, 220.0, 0.4),
    Layer::new(Wave::Sine, 240.0, 110.0, 0.15),
  ],
};

// [L6269] horse ambient: a whinny (R383). APPROX: all values.
const HORSE_AMBIENT: SoundRecipe = SoundRecipe {
  duration_ms: 900,
  attack_ms: 80,
  decay_ms: 500,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 720.0, 980.0, 0.35),
    Layer::new(Wave::Noise, 1400.0, 800.0, 0.1),
  ],
};

// [L6269] horse hurt: a snort (R383). APPROX: all values.
const HORSE_HURT: SoundRecipe = SoundRecipe {
  duration_ms: 400,
  attack_ms: 4,
  decay_ms: 250,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Square, 190.0, 140.0, 0.4),
    Layer::new(Wave::Noise, 1000.0, 600.0, 0.2),
  ],
};

// [L6269] horse death: a long falling cry (R383). APPROX.
const HORSE_DEATH: SoundRecipe = SoundRecipe {
  duration_ms: 1200,
  attack_ms: 10,
  decay_ms: 900,
  peak: DEFAULT_PEAK,
  layers: &[
    Layer::new(Wave::Sine, 400.0, 150.0, 0.4),
    Layer::new(Wave::Square, 200.0, 90.0, 0.15),
  ],
};

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The recipe of `sound`, from the table above.
pub(crate) fn recipe(sound: Sound) -> &'static SoundRecipe {
  match sound {
    Sound::Hurt => &HURT,
    Sound::Death => &DEATH,
    Sound::BigFall => &BIG_FALL,
    Sound::SmallFall => &SMALL_FALL,
    Sound::Splash => &SPLASH,
    Sound::Explode => &EXPLODE,
    Sound::ExtinguishFire => &EXTINGUISH_FIRE,
    Sound::Eat => &EAT,
    Sound::Burp => &BURP,
    Sound::ItemPickup => &ITEM_PICKUP,
    Sound::ItemBreak => &ITEM_BREAK,
    Sound::ExperiencePickup => &EXPERIENCE_PICKUP,
    Sound::LevelUp => &LEVEL_UP,
    Sound::Teleport => &TELEPORT,
    Sound::AttackWeak => &ATTACK_WEAK,
    Sound::AttackStrong => &ATTACK_STRONG,
    Sound::AttackCritical => &ATTACK_CRITICAL,
    Sound::AttackSweep => &ATTACK_SWEEP,
    Sound::AttackKnockback => &ATTACK_KNOCKBACK,
    Sound::AttackNoDamage => &ATTACK_NO_DAMAGE,
    Sound::BlockPlace => &BLOCK_PLACE,
    Sound::BlockBreak => &BLOCK_BREAK,
    Sound::BlockStep => &BLOCK_STEP,
    Sound::BlockHit => &BLOCK_HIT,
    Sound::BlockFall => &BLOCK_FALL,
    Sound::ChestOpen => &CHEST_OPEN,
    Sound::ChestClose => &CHEST_CLOSE,
    Sound::Door => &DOOR,
    Sound::Click => &CLICK,
    Sound::PistonMove => &PISTON_MOVE,
    Sound::AnvilLand => &ANVIL_LAND,
    Sound::Fizz => &FIZZ,
    Sound::ShieldBreak => &SHIELD_BREAK,
    Sound::BubblePop => &BUBBLE_POP,
    Sound::PortalTravel => &PORTAL_TRAVEL,
    Sound::Thunder => &THUNDER,
    Sound::LightningImpact => &LIGHTNING_IMPACT,
    Sound::CaveMood => &CAVE_MOOD,
    Sound::StepStone1 => &STEP_STONE_1,
    Sound::StepStone2 => &STEP_STONE_2,
    Sound::StepStone3 => &STEP_STONE_3,
    Sound::StepWood1 => &STEP_WOOD_1,
    Sound::StepWood2 => &STEP_WOOD_2,
    Sound::StepWood3 => &STEP_WOOD_3,
    Sound::StepGrass1 => &STEP_GRASS_1,
    Sound::StepGrass2 => &STEP_GRASS_2,
    Sound::StepGrass3 => &STEP_GRASS_3,
    Sound::StepGravel1 => &STEP_GRAVEL_1,
    Sound::StepGravel2 => &STEP_GRAVEL_2,
    Sound::StepGravel3 => &STEP_GRAVEL_3,
    Sound::StepSand1 => &STEP_SAND_1,
    Sound::StepSand2 => &STEP_SAND_2,
    Sound::StepSand3 => &STEP_SAND_3,
    Sound::StepSnow1 => &STEP_SNOW_1,
    Sound::StepSnow2 => &STEP_SNOW_2,
    Sound::StepSnow3 => &STEP_SNOW_3,
    Sound::StepMetal1 => &STEP_METAL_1,
    Sound::StepMetal2 => &STEP_METAL_2,
    Sound::StepMetal3 => &STEP_METAL_3,
    Sound::StepGlass1 => &STEP_GLASS_1,
    Sound::StepGlass2 => &STEP_GLASS_2,
    Sound::StepGlass3 => &STEP_GLASS_3,
    Sound::StepSoft1 => &STEP_SOFT_1,
    Sound::StepSoft2 => &STEP_SOFT_2,
    Sound::StepSoft3 => &STEP_SOFT_3,
    Sound::PigAmbient => &PIG_AMBIENT,
    Sound::PigHurt => &PIG_HURT,
    Sound::PigDeath => &PIG_DEATH,
    Sound::CowAmbient => &COW_AMBIENT,
    Sound::CowHurt => &COW_HURT,
    Sound::CowDeath => &COW_DEATH,
    Sound::SheepAmbient => &SHEEP_AMBIENT,
    Sound::SheepHurt => &SHEEP_HURT,
    Sound::SheepDeath => &SHEEP_DEATH,
    Sound::ChickenAmbient => &CHICKEN_AMBIENT,
    Sound::ChickenHurt => &CHICKEN_HURT,
    Sound::ChickenDeath => &CHICKEN_DEATH,
    Sound::ZombieAmbient => &ZOMBIE_AMBIENT,
    Sound::ZombieHurt => &ZOMBIE_HURT,
    Sound::ZombieDeath => &ZOMBIE_DEATH,
    Sound::SkeletonAmbient => &SKELETON_AMBIENT,
    Sound::SkeletonHurt => &SKELETON_HURT,
    Sound::SkeletonDeath => &SKELETON_DEATH,
    Sound::CreeperAmbient => &CREEPER_AMBIENT,
    Sound::CreeperHurt => &CREEPER_HURT,
    Sound::CreeperDeath => &CREEPER_DEATH,
    Sound::SpiderAmbient => &SPIDER_AMBIENT,
    Sound::SpiderHurt => &SPIDER_HURT,
    Sound::SpiderDeath => &SPIDER_DEATH,
    Sound::VillagerAmbient => &VILLAGER_AMBIENT,
    Sound::VillagerHurt => &VILLAGER_HURT,
    Sound::VillagerDeath => &VILLAGER_DEATH,
    Sound::WolfAmbient => &WOLF_AMBIENT,
    Sound::WolfHurt => &WOLF_HURT,
    Sound::WolfDeath => &WOLF_DEATH,
    Sound::CatAmbient => &CAT_AMBIENT,
    Sound::CatHurt => &CAT_HURT,
    Sound::CatDeath => &CAT_DEATH,
    Sound::HorseAmbient => &HORSE_AMBIENT,
    Sound::HorseHurt => &HORSE_HURT,
    Sound::HorseDeath => &HORSE_DEATH,
    Sound::RainLoop | Sound::WindLoop | Sound::CaveDrone => {
      loop_has_no_one_shot_recipe(sound)
    }
  }
}

/// Stops a loop from being read as a one-shot (R384).
///
/// A loop renders from `loop_table`, so `generate` never asks for its
/// one-shot recipe. Reaching this is a bug in a caller.
///
/// # Panics
///
/// Always.
fn loop_has_no_one_shot_recipe(sound: Sound) -> ! {
  panic!("{sound:?} is a loop; its recipe is in loop_table.rs")
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::step_set::StepSet;

  /// Every one-shot in bank order. The loops have no one-shot recipe
  /// (R384), so the table rules of R378 range over these only.
  fn one_shots() -> impl Iterator<Item = Sound> {
    Sound::ALL.into_iter().filter(|s| !s.is_loop())
  }

  #[test]
  fn r378_every_recipe_has_a_decay_and_a_peak() {
    for sound in one_shots() {
      let spec = recipe(sound);
      assert!(spec.decay_ms > 0, "{sound:?}");
      assert!(spec.peak > 0.0 && spec.peak <= 1.0, "{sound:?}");
    }
  }

  #[test]
  fn r378_every_attack_is_shorter_than_its_sound() {
    for sound in one_shots() {
      let spec = recipe(sound);
      assert!(spec.attack_ms > 0, "{sound:?}");
      assert!(spec.attack_ms < spec.duration_ms, "{sound:?}");
    }
  }

  #[test]
  fn r378_every_recipe_has_voices_with_positive_gain() {
    for sound in one_shots() {
      let layers = recipe(sound).layers;
      assert!(!layers.is_empty(), "{sound:?}");
      for layer in layers {
        assert!(layer.gain > 0.0, "{sound:?}");
        assert!(layer.start_hz > 0.0 && layer.end_hz > 0.0, "{sound:?}");
      }
    }
  }

  #[test]
  fn r378_the_table_uses_sine_square_and_noise() {
    let mut sine = false;
    let mut square = false;
    let mut noise = false;
    for sound in one_shots() {
      for layer in recipe(sound).layers {
        match layer.wave {
          Wave::Sine => sine = true,
          Wave::Square => square = true,
          Wave::Noise => noise = true,
        }
      }
    }
    assert!(sine && square && noise);
  }

  #[test]
  fn r378_the_spec_peaks_are_the_stated_volumes() {
    assert_eq!(recipe(Sound::BlockStep).peak, 0.15);
    assert_eq!(recipe(Sound::AnvilLand).peak, 0.3);
    assert_eq!(recipe(Sound::BubblePop).peak, 0.5);
    assert_eq!(recipe(Sound::LevelUp).peak, 0.75);
  }

  #[test]
  fn r382_every_footstep_is_generated_at_full_scale() {
    for set in StepSet::ALL {
      for variant in 0..StepSet::VARIANTS {
        let sound = set.sound(variant);
        assert_eq!(recipe(sound).peak, 1.0, "{sound:?}");
      }
    }
  }

  #[test]
  fn r383_each_mob_hurt_sound_has_its_own_first_pitch() {
    // The first layer's start frequency (or noise cutoff) per mob.
    let pitches = [
      recipe(Sound::PigHurt).layers[0].start_hz,
      recipe(Sound::CowHurt).layers[0].start_hz,
      recipe(Sound::SheepHurt).layers[0].start_hz,
      recipe(Sound::ChickenHurt).layers[0].start_hz,
      recipe(Sound::ZombieHurt).layers[0].start_hz,
      recipe(Sound::SkeletonHurt).layers[0].start_hz,
      recipe(Sound::CreeperHurt).layers[0].start_hz,
      recipe(Sound::SpiderHurt).layers[0].start_hz,
      recipe(Sound::VillagerHurt).layers[0].start_hz,
      recipe(Sound::WolfHurt).layers[0].start_hz,
      recipe(Sound::CatHurt).layers[0].start_hz,
      recipe(Sound::HorseHurt).layers[0].start_hz,
    ];
    for (i, a) in pitches.iter().enumerate() {
      for b in &pitches[i + 1..] {
        assert_ne!(a, b);
      }
    }
  }

  #[test]
  fn r383_the_chicken_squawks_higher_than_the_zombie_groans() {
    let chicken = recipe(Sound::ChickenAmbient).layers[0].start_hz;
    let zombie = recipe(Sound::ZombieAmbient).layers[0].start_hz;
    assert!(chicken > 4.0 * zombie, "{chicken} vs {zombie}");
  }

  #[test]
  fn r383_the_mob_voice_recipes_are_at_most_1_5_seconds() {
    for sound in Sound::ALL[Sound::COUNT - 36..].iter() {
      let spec = recipe(*sound);
      assert!(spec.duration_ms <= 1_500, "{sound:?}");
      assert!(spec.attack_ms < spec.duration_ms, "{sound:?}");
    }
  }

  #[test]
  fn r384_the_loops_are_the_three_ambient_sounds() {
    let loops: Vec<Sound> =
      Sound::ALL.into_iter().filter(|s| s.is_loop()).collect();
    assert_eq!(loops.len(), 3);
    assert_eq!(Sound::ALL.len() - one_shots().count(), 3);
  }

  #[test]
  #[should_panic(expected = "is a loop")]
  fn r384_a_loop_has_no_one_shot_recipe() {
    recipe(Sound::RainLoop);
  }
}
