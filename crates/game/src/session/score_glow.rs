//! The beams and the round lights of the score of the dragon: what hangs on
//! her, on the crystals and on her fireballs, in the well through which the
//! wave of a crystal climbs, on the place where she blew up and on the
//! lighthouse (docs/dragon_design.md, 10.4, 10.6 and 24.2; R647, R702).
//!
//! All of it follows from the story and from what the functions before the
//! score have put into the sight, so nothing of it is kept. Places are those
//! of the land, times the ticks of a clock with the share of the running
//! one.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{DragonAct, Rgb, Tower, TowerStage, Vec3};
use haiku_mobs::{
  DragonFrame, DragonPose, EndSight, Halo, LightRay, LightRing,
};

use super::score_rows::since_tick;
use super::score_time::ScoreTime;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What shines on her reaches as many times farther as she has grown
/// (docs/dragon_design.md, 24.1; R700).
const GROWN: f32 = DragonFrame::GROWN as f32;

/// The colour of the beams, and their light: at rest, and when an arrow has
/// just rung on her (docs/dragon_design.md, 10.4; all of it APPROX).
const BEAM: (Rgb, f32, f32) = (Rgb::from_hex(0xC2_2C_A0), 0.5, 1.0);

/// Half the width of a beam in blocks.
const BEAM_HALF: f32 = 0.25;

/// The speed of the pulses in a beam in blocks a tick, and the blocks from
/// one to the next.
const PULSES: (f64, f64) = (2.0, 16.0);

/// The ticks for which the light on her breast swells when a pulse arrives
/// (APPROX, R647).
const PULSE_SWELLS: f64 = 4.0;

/// The tick of her coming at which the first beam lights, the ticks from one
/// to the next, and those in which each runs to her (docs/dragon_design.md,
/// 10.6; the last is APPROX, R647).
const BEAMS_LIGHT: (f32, f32, f32) = (40.0, 10.0, 10.0);

/// The ticks in which a beam that breaks runs up to her.
const BEAM_BREAKS: f32 = 10.0;

/// The colour of her eyes and how far they shine, in blocks.
const EYE: (Rgb, f32) = (Rgb::from_hex(0xD2_43_F4), 0.6 * GROWN);

/// How bright her eyes are for one before whom she lies: hardly, or they
/// would outshine her smile (APPROX, R647).
const EYES_NEAR_HIM: f32 = 0.25;

/// The light through her breast while the plates are shut: its colour, its
/// strength and its reach.
const HEART_SHUT: (Rgb, f32, f32) =
  (Rgb::from_hex(0xE8_3C_C8), 0.15, 1.5 * GROWN);

/// The light of her open heart: its colour, the strength of the white in it,
/// its reach in blocks, and the share of the distance that it reaches at
/// least, 32 pixels on the owner's screen however far she is.
const HEART_OPEN: (Rgb, f32, f32, f32) =
  (Rgb::from_hex(0xFF_5A_D8), 0.4, 2.0 * GROWN, 0.035);

/// How much larger a beat makes the light of her heart (APPROX, R647).
const BEAT_SWELLS: f32 = 0.25;

/// The light that her heart keeps between its beats when it has stopped
/// under his hand (APPROX, R647).
const HEART_STRUCK: f32 = 0.35;

/// The ticks of the end by hand between which the light of her heart
/// trembles, and those of one tremble: 2 in a second (the last is APPROX,
/// R647).
const TREMBLES: (f32, f32, f32) = (96.0, 150.0, 10.0);

/// The ticks of the end by arrows at which her eyes go out, at which she
/// cries, at which the flare of her heart sinks, and at which her heart goes
/// out, each with the ticks that it takes.
const EYES_GO: (f32, f32) = (146.0, 4.0);

/// See `EYES_GO`.
const CRIES: (f32, f32) = (162.0, 6.0);

/// See `EYES_GO`. The ticks are our own (APPROX, R647).
const FLARE_SINKS: (f32, f32) = (182.0, 30.0);

/// See `EYES_GO`.
const GOES_OUT: (f32, f32) = (217.0, 10.0);

/// How far the heart shines at the cry, in blocks, and what is left of that
/// when the flare has sunk (the last is APPROX, R647).
const FLARE: (f32, f32) = (8.0 * GROWN, 0.3);

/// The reach and the strength of the lights of her wounds at the cry (the
/// last is APPROX, R647).
const WOUND: (f32, f32) = (1.5 * GROWN, 0.8);

/// The tick of the end by hand at which she smiles, and at which the light
/// behind her head begins to grow, with the ticks that each takes.
const SMILES: (f32, f32) = (190.0, 10.0);

/// See `SMILES`.
const GROWS: (f32, f32) = (214.0, 33.0);

/// How far the light behind her head reaches when she smiles, and at the
/// end, in blocks, with its strength at both.
const NIMBUS: ((f32, f32), (f32, f32)) =
  ((5.0 * GROWN, 0.6), (9.0 * GROWN, 1.0));

/// The middle of her head from its joint, and how far behind it, as she
/// lies before him, that light is, in units of her body: her face stays dark
/// before it. She smiles with her head laid aside, so it is not behind her
/// head as the head looks but behind it for him (APPROX, R647, R649).
const BEHIND_HER_HEAD: (Vec3, f64) = (Vec3::new(0.0, 2.0, 17.0), 37.0);

/// The light of a crystal that floats: its colour, its strength, its reach
/// and its least reach as a share of the distance.
const CRYSTAL: (Rgb, f32, f32, f32) =
  (Rgb::from_hex(0xD0_7C_FF), 0.6, 3.0, 0.03);

/// The colour that it comes to as its time runs down.
const ALARM_RGB: Rgb = Rgb::from_hex(0xFF_30_20);

/// Its reach at the beginning of its clock and at the end.
const CLOCK_REACH: (f32, f32) = (2.0, 6.0);

/// The ticks for which it swells with each tick of the clock, and by how
/// much (APPROX, R647).
const TICK_SWELLS: (f32, f32) = (6.0, 0.4);

/// The tick after its glass at which its light shrinks to a point, and the
/// ticks that this takes: those of its charge.
const SHRINKS: (f32, f32) = (Tower::BLAST as f32 - 33.0, 33.0);

/// The ticks in which its wave climbs the well, and those in which the
/// column of light behind it goes out again (APPROX, R702).
const WAVE: (f32, f32) = (20.0, 12.0);

/// The layers that it climbs, from the top of the obsidian floor to the rim
/// of the glass, and how it does: the faster the higher (APPROX, R702).
const CLIMBS: (f64, f64) = (112.0, 1.5);

/// Its column: its colour, half its width in blocks, its strength as it sets
/// out and as it arrives (APPROX, R702).
const COLUMN: (Rgb, f32, f32, f32) =
  (Rgb::from_hex(0xC0_50_F0), 1.6, 0.25, 0.6);

/// How high the column shoots out of the well as it goes out, in blocks, and
/// by how much it widens (APPROX, R702).
const SHOOTS: (f64, f32) = (40.0, 1.5);

/// The light at its head: its colour, its reach in the well and over the
/// crown, and its strength (APPROX, R702).
const WAVE_HEAD: (Rgb, f32, f32, f32) =
  (Rgb::from_hex(0xE8_A0_FF), 6.0, 26.0, 0.9);

/// The glow that comes up out of the well before it, on the gallery: how
/// many layers over the obsidian floor it is, its reach and its strength at
/// the last (APPROX, R702).
const FOREGLOW: (f64, f32, f32) = (97.0, 14.0, 0.8);

/// The blocks from the middle of a crystal that floats down to the top of
/// the obsidian floor (docs/dragon_design.md, 5).
const OVER_THE_FLOOR: f64 = 114.0;

/// The ticks for which a crystal that was struck shines twice as far, and
/// then for as many the glass under it.
const STRUCK: f32 = 5.0;

/// The light of a pane that rings: its colour, its strength and its reach
/// (APPROX, R647).
const PANE: (Rgb, f32, f32) = (Rgb::from_hex(0xE0_A0_FF), 0.5, 0.7);

/// The layers from the middle of the glass up to the middle of the crystal
/// that floats over it (docs/dragon_design.md, 5).
const OVER_THE_GLASS: f64 = 2.5;

/// How near to its place a crystal is, counted level, in blocks: it falls
/// straight down.
const AT_ITS_PLACE: f64 = 4.0;

/// The light of a fireball: its colour, its strength and its reach.
const BALL: (Rgb, f32, f32) = (Rgb::from_hex(0xB0_50_E0), 0.9, 1.2);

/// The smaller lights behind it, and the blocks from one to the next (the
/// last is APPROX, R647).
const SPARKS: (u8, f64) = (8, 0.55);

/// The light of the great explosion: its colour at the beginning and at the
/// end, its reach, and its ticks (the second colour is APPROX, R647).
const WRECK: (Rgb, Rgb, f32, f32) =
  (Rgb::from_hex(0xFF_F4_FF), Rgb::from_hex(0xFF_80_40), 60.0, 200.0);

/// The beam of the lighthouse: its colour with its light in it, half of its
/// width, how far it reaches in blocks, and the ticks in which it goes round
/// once (all but the last is APPROX, R647).
const LIGHTHOUSE: (Rgb, f32, f64, f64) =
  (Rgb::from_hex(0x6A_5C_40), 0.9, 80.0, 120.0);

/// White.
const WHITE_RGB: Rgb = Rgb::from_hex(0xFF_FF_FF);

/// The sides of a pair in the order of `DragonFrame`: the right one first.
const SIDES: [f64; 2] = [-1.0, 1.0];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// How far something has come at `clock` that begins and takes as long as
/// `when` says, 0 to 1.
fn ramp(clock: f32, when: (f32, f32)) -> f32 {
  ((clock - when.0) / when.1).clamp(0.0, 1.0)
}

/// The value at the share `share` of the way through `range`.
fn within(range: (f32, f32), share: f32) -> f32 {
  range.0 + (range.1 - range.0) * share
}

/// A round light of the reach `reach` round `at` that is no larger from
/// afar.
fn halo(at: Vec3, rgb: Rgb, strength: f32, reach: f32) -> Halo {
  Halo {
    at,
    reach,
    least: 0.0,
    rgb,
    strength,
  }
}

/// Puts the beams into `sight` that run from the crystals to her breast, and
/// returns how far a pulse that has just arrived swells the light there, 0
/// to 1. `seats` are the middles of the crystals as they float, `flare` how
/// much of a flare is left, and `now` the game time.
///
/// Only the first of the beams swells her light: all four together would
/// pulse faster than an eye may be asked to bear.
pub(super) fn light_beams(
  sight: &mut EndSight,
  time: &ScoreTime,
  seats: &[Vec3; 4],
  flare: f32,
  now: f64,
  partial: f32,
) -> f32 {
  let Some(heart) = sight.dragon.as_ref().map(|pose| pose.heart) else {
    return 0.0;
  };
  let coming = time.act == DragonAct::Coming;
  if !coming && time.act != DragonAct::Circling {
    return 0.0;
  }
  let (rgb, rests, flares) = BEAM;
  let rgb = rgb.scale(within((rests, flares), flare));
  let (speed, apart) = PULSES;
  let run = now * speed;
  let mut swell: Option<f32> = None;
  for (number, tower) in time.towers.iter().enumerate() {
    let seat = seats[number];
    let (from, to) = match tower.stage {
      TowerStage::Whole => {
        let (first, next, ticks) = BEAMS_LIGHT;
        let lit = if coming {
          let begins = first + next * number as f32;
          ramp(time.clock as f32 + partial, (begins, ticks))
        } else {
          1.0
        };
        if lit <= 0.0 {
          continue;
        }
        if lit >= 1.0 && swell.is_none() {
          let past = run - (heart - seat).length();
          let ticks = past.rem_euclid(apart) / speed;
          swell = Some((1.0 - ticks / PULSE_SWELLS).max(0.0) as f32);
        }
        (seat, seat.lerp(heart, f64::from(lit)))
      }
      TowerStage::Broken => {
        let clock = tower.clock as f32 + partial;
        if clock >= BEAM_BREAKS {
          continue;
        }
        (seat.lerp(heart, f64::from(clock / BEAM_BREAKS)), heart)
      }
      TowerStage::Torn | TowerStage::Down => continue,
    };
    sight.rays.push(LightRay {
      from,
      to,
      half: BEAM_HALF,
      rgb,
      flow: Some(run.rem_euclid(apart) as f32),
    });
  }
  swell.unwrap_or(0.0)
}

/// Puts the light of her into `sight`: her eyes, her heart, her wounds at
/// the cry, and the light behind her head as she smiles. Without her there
/// is none.
///
/// `beat` is how far the last beat that was heard has swollen her heart, so
/// that the ear and the eye have the same one, and `swell` what
/// `light_beams` returns. At the cry her wounds glow.
pub(super) fn light_her(
  sight: &mut EndSight,
  time: &ScoreTime,
  beat: Option<f32>,
  swell: f32,
  partial: f32,
) {
  let Some(pose) = &mut sight.dragon else {
    return;
  };
  let clock = time.clock as f32 + partial;
  let beats = matches!(
    time.act,
    DragonAct::LockBreaks
      | DragonAct::Angry
      | DragonAct::ByArrows
      | DragonAct::ByHand
  );
  if let Some(beat) = beat.filter(|_| beats) {
    pose.beat = f64::from(beat);
  }
  if time.act == DragonAct::ByArrows {
    let cries = ramp(clock, CRIES) * (1.0 - ramp(clock, GOES_OUT));
    pose.glow = pose.glow.max(f64::from(cries));
  }
  let frame = DragonFrame::of(pose);
  let mut halos = heart_light(pose, time.act, clock, swell);
  let bright = eye_light(time.act, clock);
  if bright > 0.0 {
    let (rgb, reach) = EYE;
    let eyes = frame.eyes().map(|at| halo(at, rgb, bright, reach));
    halos.extend(eyes);
  }
  if pose.glow > 0.0 {
    let (reach, strength) = WOUND;
    let strength = strength * pose.glow.min(1.0) as f32;
    let wounds = wounds_of(&frame).into_iter();
    halos.extend(wounds.map(|at| halo(at, HEART_SHUT.0, strength, reach)));
  }
  if time.act == DragonAct::ByHand && clock >= SMILES.0 {
    let ((small, dim), (large, full)) = NIMBUS;
    let grown = ramp(clock, GROWS);
    let strength = within((dim, full), grown) * ramp(clock, SMILES);
    let (middle, behind) = BEHIND_HER_HEAD;
    let at = frame.skull.at(middle) - frame.body.ahead * behind;
    let reach = within((small, large), grown);
    halos.push(halo(at, HEART_SHUT.0, strength, reach));
  }
  sight.halos.append(&mut halos);
}

/// The light of her heart in `pose` at the tick `clock` of the act `act`.
fn heart_light(
  pose: &DragonPose,
  act: DragonAct,
  clock: f32,
  swell: f32,
) -> Vec<Halo> {
  let at = pose.heart;
  let beat = pose.beat.clamp(0.0, 1.0) as f32;
  let (rgb, white, wide, least) = HEART_OPEN;
  let wide = wide * (1.0 + BEAT_SWELLS * beat);
  let burning = |strength: f32, white: f32, reach: f32| {
    let light = |rgb: Rgb, strength: f32| Halo {
      least,
      ..halo(at, rgb, strength, reach)
    };
    vec![light(rgb, strength), light(WHITE_RGB, strength * white)]
  };
  match act {
    // A lamp that one follows upward, until it goes out.
    DragonAct::ByArrows => {
      let burns = 1.0 - ramp(clock, GOES_OUT);
      if burns <= 0.0 {
        return Vec::new();
      }
      let (most, rest) = FLARE;
      let sunk = within((1.0, rest), ramp(clock, FLARE_SINKS));
      let flare = ramp(clock, CRIES) * sunk;
      // The last arrow has made it white for a moment.
      let white = within((1.0, white), ramp(clock, (0.0, 8.0)));
      burning(burns, white, wide + (most - wide) * flare)
    }
    DragonAct::ByHand => {
      let (from, to, ticks) = TREMBLES;
      let trembles = if (from..to).contains(&clock) {
        let turn = f64::from((clock - from) / ticks) * TAU;
        0.25 - 0.25 * turn.cos() as f32
      } else {
        0.0
      };
      let light = within((HEART_STRUCK, 1.0), beat.max(trembles));
      burning(light, white, wide * (1.0 + 0.2 * trembles))
    }
    _ => {
      let doors = pose.doors / DragonPose::DIVE.doors;
      let open = doors.clamp(0.0, 1.0) as f32;
      let mut out = Vec::new();
      if open > 0.0 {
        out = burning(open, white, wide);
      }
      if open < 1.0 {
        let (rgb, strength, reach) = HEART_SHUT;
        let strength = strength * (1.0 + swell) * (1.0 - open);
        out.push(halo(at, rgb, strength, reach * (1.0 + 0.5 * swell)));
      }
      out
    }
  }
}

/// How bright her eyes are at the tick `clock` of the act `act`.
fn eye_light(act: DragonAct, clock: f32) -> f32 {
  match act {
    DragonAct::ByArrows => {
      let shut = ramp(clock, EYES_GO) * (1.0 - ramp(clock, CRIES));
      (1.0 - shut) * (1.0 - ramp(clock, GOES_OUT))
    }
    DragonAct::ByHand => {
      within((1.0, EYES_NEAR_HIM), ramp(clock, (44.0, 26.0)))
    }
    _ => 1.0,
  }
}

/// Where her wounds are: along the two seams of her breast, and on the webs
/// of her wings.
fn wounds_of(frame: &DragonFrame) -> Vec<Vec3> {
  let mut out = Vec::new();
  for (side, sign) in SIDES.into_iter().enumerate() {
    for up in [-5.0, 5.0] {
      out.push(frame.body.at(Vec3::new(12.0 * sign, up, 3.0)));
    }
    let web = Vec3::new(28.0 * sign, 0.0, -14.0);
    out.push(frame.arms[side].at(web));
    out.push(frame.hands[side].at(web));
  }
  out
}

/// Puts the light of the crystals of `sight` into it: violet as they float,
/// and redder and larger as their time runs down, larger still with each
/// tick, and at last shrunk to a point. `seats` are their middles as they
/// float, and `struck` the ticks since each was struck, which the crystal
/// answers and then the glass under it.
pub(super) fn light_crystals(
  sight: &mut EndSight,
  time: &ScoreTime,
  seats: &[Vec3; 4],
  struck: &[Option<f32>; 4],
  partial: f32,
) {
  let mut halos = Vec::new();
  for pose in &sight.crystals {
    let number = seats
      .iter()
      .position(|at| (pose.at - *at).horizontal_length() < AT_ITS_PLACE);
    let tower = number.map(|number| time.towers[number]);
    let clock = tower
      .filter(|tower| tower.stage == TowerStage::Broken)
      .map(|tower| tower.clock as f32 + partial);
    let (rgb, strength, reach, least) = CRYSTAL;
    let red = pose.glow.clamp(0.0, 1.0) as f32;
    let rgb = rgb.lerp(ALARM_RGB, red);
    let ticked = clock.and_then(|clock| Some((clock, since_tick(clock)?)));
    let light = if let Some((clock, since)) = ticked {
      let (ticks, more) = TICK_SWELLS;
      let swell = (1.0 - since / ticks).max(0.0);
      let shrunk = 1.0 - ramp(clock, SHRINKS);
      let reach = within(CLOCK_REACH, red) * (1.0 + more * swell);
      Halo {
        at: pose.at,
        reach: reach * shrunk,
        least: least * shrunk,
        rgb,
        strength: strength + (1.0 - strength) * swell,
      }
    } else {
      let since = number.and_then(|number| struck[number]);
      let rings = since.is_some_and(|since| since < STRUCK);
      let more = if rings { 2.0 } else { 1.0 };
      Halo {
        at: pose.at,
        reach: reach * more,
        least: least * more,
        rgb,
        strength,
      }
    };
    halos.push(light);
  }
  for (number, since) in struck.iter().enumerate() {
    let shivers =
      since.is_some_and(|since| (STRUCK..2.0 * STRUCK).contains(&since));
    if shivers && time.towers[number].stage == TowerStage::Whole {
      let middle = seats[number] - Vec3::new(0.0, OVER_THE_GLASS, 0.0);
      let (rgb, strength, reach) = PANE;
      for pane in 0..25 {
        let (x, z) = (f64::from(pane % 5), f64::from(pane / 5));
        let at = middle + Vec3::new(x - 2.0, 0.0, z - 2.0);
        halos.push(halo(at, rgb, strength, reach));
      }
    }
  }
  sight.halos.append(&mut halos);
}

/// Puts the wave of each crystal into `sight` that is on its way: for a
/// second it climbs the well, a ring at the head of a column of light, with
/// a glow before it that is seen on the gallery. Then it stands over the
/// crown for a moment and goes out (R702). `seats` are the middles of the
/// crystals as they float.
pub(super) fn light_surges(
  sight: &mut EndSight,
  time: &ScoreTime,
  seats: &[Vec3; 4],
  partial: f32,
) {
  let (comes, goes) = WAVE;
  let (well, faster) = CLIMBS;
  let (column, half, first, last) = COLUMN;
  let (rgb, narrow, wide, bright) = WAVE_HEAD;
  let level = |up: f64| Vec3::new(0.0, up, 0.0);
  for (tower, seat) in time.towers.iter().zip(seats) {
    if tower.stage != TowerStage::Broken {
      continue;
    }
    let clock = tower.clock as f32 + partial - Tower::SURGES as f32;
    if clock <= -comes || clock >= goes {
      continue;
    }
    let floor = *seat - level(OVER_THE_FLOOR);
    let share = ramp(clock, (-comes, comes));
    let left = 1.0 - ramp(clock, (0.0, goes));
    let climbed = well * f64::from(share).powf(faster);
    let (shoots, widens) = SHOOTS;
    let gone = 1.0 - left;
    let head = floor + level(climbed + shoots * f64::from(gone));
    sight.rays.push(LightRay {
      from: floor,
      to: head,
      half: half + widens * gone,
      rgb: column.scale(within((first, last), share) * left),
      flow: None,
    });
    let reach = if clock < 0.0 { narrow } else { wide };
    let top = floor + level(climbed);
    sight.halos.push(halo(top, rgb, bright * left, reach));
    if clock < 0.0 {
      sight.rings.push(LightRing {
        at: top,
        radius: 2.2,
        width: 3.0,
        slope: (0.0, 0.0),
        rgb,
        strength: 1.0,
      });
      let (up, far, strength) = FOREGLOW;
      let glow = strength * share * share;
      sight.halos.push(halo(floor + level(up), rgb, glow, far));
    }
  }
}

/// Puts the light of her fireballs into `sight`, each with eight smaller
/// ones behind it.
pub(super) fn light_balls(sight: &mut EndSight) {
  let (rgb, strength, reach) = BALL;
  let (count, apart) = SPARKS;
  for ball in &sight.balls {
    sight.halos.push(halo(ball.at, rgb, strength, reach));
    if ball.velocity.length() <= 0.0 {
      continue;
    }
    let back = -ball.velocity.normalized();
    for number in 1..=count {
      let at = ball.at + back * (apart * f64::from(number));
      let left = 1.0 - f32::from(number) / f32::from(count + 1);
      let spark = halo(at, rgb, strength * left, reach * left);
      sight.halos.push(spark);
    }
  }
}

/// Puts the light of the great explosion into `sight`, `clock` ticks after
/// it, round the place `at` where she blew up.
pub(super) fn light_wreck(sight: &mut EndSight, at: Vec3, clock: f32) {
  let (white, ember, reach, ticks) = WRECK;
  let over = clock / ticks;
  if !(0.0..1.0).contains(&over) {
    return;
  }
  let left = 1.0 - over;
  let rises = clock.min(2.0) / 2.0;
  let rgb = white.lerp(ember, over);
  sight
    .halos
    .push(halo(at, rgb, left * left * rises, reach * (0.5 + 0.5 * rises)));
}

/// Puts the beam of the lighthouse into `sight`, whose lamp is at `at`: it
/// turns once in 6 seconds, by the game time `now`.
pub(super) fn light_house(sight: &mut EndSight, at: Vec3, now: f64) {
  let (rgb, half, reach, ticks) = LIGHTHOUSE;
  let turn = (now / ticks).fract() * TAU;
  let out = Vec3::new(turn.cos(), 0.0, turn.sin());
  sight.rays.push(LightRay {
    from: at,
    to: at + out * reach,
    half,
    rgb,
    flow: None,
  });
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use haiku_core::DragonRecord;
  use haiku_mobs::{BallPose, CrystalPose};

  /// The middles of the four crystals, as over a stage at the origin.
  const SEATS: [Vec3; 4] = [
    Vec3::new(-63.5, 318.0, -63.5),
    Vec3::new(64.5, 318.0, -63.5),
    Vec3::new(64.5, 318.0, 64.5),
    Vec3::new(-63.5, 318.0, 64.5),
  ];

  /// The place of her heart.
  const HEART: Vec3 = Vec3::new(10.0, 270.0, 40.0);

  /// The tick `clock` of the act `act`.
  fn at(act: DragonAct, clock: u32) -> ScoreTime {
    ScoreTime::of(&DragonRecord {
      act,
      clock,
      ..DragonRecord::default()
    })
  }

  /// A sight with her in the pose `pose`.
  fn with_her(pose: DragonPose) -> EndSight {
    EndSight {
      dragon: Some(DragonPose {
        heart: HEART,
        ..pose
      }),
      ..EndSight::default()
    }
  }

  /// The lights round her heart at the tick `clock` of `act`, the first of
  /// them the one in its own colour: their strengths and their reaches.
  fn heart(act: DragonAct, clock: u32, pose: DragonPose) -> Vec<(f32, f32)> {
    let mut sight = with_her(pose);
    light_her(&mut sight, &at(act, clock), None, 0.0, 0.0);
    let round = sight.halos.iter().filter(|halo| halo.at == HEART);
    round.map(|halo| (halo.strength, halo.reach)).collect()
  }

  #[test]
  fn r647_the_four_beams_light_one_after_the_other() {
    let beams = |clock: u32| {
      let mut sight = with_her(DragonPose::GLIDE);
      let time = at(DragonAct::Coming, clock);
      light_beams(&mut sight, &time, &SEATS, 0.0, 7.0, 0.5);
      sight.rays
    };
    let counts = [39, 40, 49, 50, 60, 70, 280].map(|t| beams(t).len());
    assert_eq!(counts, [0, 1, 1, 2, 3, 4, 4]);
    for (ray, seat) in beams(100).iter().zip(SEATS) {
      assert_eq!((ray.from, ray.to), (seat, HEART));
      assert_eq!(ray.half, 0.25);
      let flow = ray.flow.expect("it has pulses");
      assert!((0.0..16.0).contains(&flow), "{flow}");
    }
    // In phase two and without her there is none.
    let mut sight = with_her(DragonPose::DIVE);
    let angry = at(DragonAct::Angry, 0);
    light_beams(&mut sight, &angry, &SEATS, 0.0, 7.0, 0.5);
    let mut empty = EndSight::default();
    let circles = at(DragonAct::Circling, 0);
    light_beams(&mut empty, &circles, &SEATS, 0.0, 7.0, 0.5);
    assert!(sight.rays.is_empty() && empty.rays.is_empty());
  }

  #[test]
  fn r647_a_beam_that_breaks_runs_up_to_her_in_10_ticks() {
    let mut time = at(DragonAct::Circling, 0);
    time.towers[0].stage = TowerStage::Broken;
    time.towers[1] = Tower::DOWN;
    let mut far = f64::MAX;
    for clock in 0..12 {
      time.towers[0].clock = clock;
      let mut sight = with_her(DragonPose::GLIDE);
      light_beams(&mut sight, &time, &SEATS, 1.0, 7.0, 0.0);
      let wanted = if clock < 10 { 3 } else { 2 };
      assert_eq!(sight.rays.len(), wanted, "{clock}");
      if clock < 10 {
        let long = (sight.rays[0].from - HEART).length();
        assert!(long < far, "{clock}: {long}");
        far = long;
      }
      // An arrow has just rung on her.
      assert_eq!(sight.rays[1].rgb, BEAM.0);
    }
  }

  #[test]
  fn r647_the_light_of_a_pulse_swells_no_faster_than_the_eye_may_bear() {
    let time = at(DragonAct::Circling, 0);
    let mut last: Option<u32> = None;
    for tick in 0..200_u32 {
      let mut sight = with_her(DragonPose::GLIDE);
      let now = f64::from(tick);
      let swell = light_beams(&mut sight, &time, &SEATS, 0.0, now, 0.0);
      if swell > 0.75 {
        let far = last.is_none_or(|before| tick - before >= 8);
        assert!(far, "{tick}");
        last = Some(tick);
      }
    }
    assert!(last.is_some_and(|tick| tick > 180), "it goes on: {last:?}");
  }

  #[test]
  fn r647_her_heart_is_a_lamp_that_flares_at_the_cry_and_goes_out() {
    let light = |clock: u32| {
      heart(DragonAct::ByArrows, clock, DragonPose::GLIDE)
    };
    let (_, before) = light(161)[0];
    let (_, flared) = light(168)[0];
    assert!((before - 5.0).abs() < 1e-5 && (flared - 20.0).abs() < 1e-5);
    assert!(light(100)[0].0 == 1.0 && light(216)[0].1 < 10.0);
    assert!(light(222)[0].0 < 0.6);
    assert!(light(227).is_empty(), "it is out");
    // White for a moment under the last arrow.
    assert_eq!(light(0)[1].0, 1.0);
    assert!((light(8)[1].0 - 0.4).abs() < 1e-6);
  }

  #[test]
  fn r647_at_the_cry_her_wounds_glow_and_her_eyes_were_out_before() {
    let seen = |clock: u32| {
      let mut sight = with_her(DragonPose::GLIDE);
      let time = at(DragonAct::ByArrows, clock);
      light_her(&mut sight, &time, None, 0.0, 0.0);
      let glow = sight.dragon.expect("she is there").glow;
      (glow, sight.halos.len())
    };
    // Two lights of the heart, two eyes, and eight wounds.
    assert_eq!(seen(100), (0.0, 4));
    assert_eq!(seen(155), (0.0, 2), "the heart alone still burns");
    assert_eq!(seen(170), (1.0, 12));
    assert_eq!(seen(240), (0.0, 0), "she falls dark");
  }

  #[test]
  fn r647_an_open_heart_is_seen_from_afar_and_a_shut_one_hardly() {
    let open = heart(DragonAct::Angry, 0, DragonPose::DIVE);
    assert_eq!(open.len(), 2);
    assert!((open[0].0 - 1.0).abs() < 1e-6 && open[0].1 >= 5.0);
    let shut = heart(DragonAct::Circling, 0, DragonPose::GLIDE);
    assert_eq!(shut.len(), 1);
    assert!((shut[0].0 - 0.15).abs() < 1e-6);
    let mut sight = with_her(DragonPose::DIVE);
    let angry = at(DragonAct::Angry, 0);
    light_her(&mut sight, &angry, Some(0.5), 0.0, 0.0);
    assert_eq!(sight.halos[0].least, 0.035);
    let pose = sight.dragon.expect("she is there");
    assert_eq!(pose.beat, 0.5, "the beat that is heard is the one seen");
  }

  #[test]
  fn r647_the_light_behind_her_head_comes_with_the_smile_and_grows() {
    let nimbus = |clock: u32| {
      let mut sight = with_her(DragonPose::LIE);
      let time = at(DragonAct::ByHand, clock);
      light_her(&mut sight, &time, None, 0.0, 0.0);
      let last = sight.halos.last().copied().expect("her eyes at least");
      (last.reach > 6.0).then_some(last)
    };
    assert_eq!(nimbus(189), None);
    let small = nimbus(200).expect("she smiles");
    assert!((small.reach - 12.5).abs() < 1e-5);
    let large = nimbus(246).expect("it grows");
    assert!(large.reach > 21.0 && large.strength > small.strength);
    // It lies behind her head for one who looks her in the face.
    let pose = DragonPose {
      heart: HEART,
      ..DragonPose::LIE
    };
    let frame = DragonFrame::of(&pose);
    let face = frame.snout() + frame.skull.ahead * 20.0;
    let behind = (small.at - face).length();
    assert!(behind > (frame.skull.origin - face).length() + 1.0);
  }

  #[test]
  fn r647_a_crystal_reddens_swells_with_its_ticks_and_shrinks_to_a_point() {
    let light = |clock: u32| {
      let mut time = at(DragonAct::Circling, 0);
      time.towers[2] = Tower {
        stage: TowerStage::Broken,
        clock,
        struck: 0,
      };
      let pit = SEATS[2] - Vec3::new(0.0, 114.0, 0.0);
      let pose = CrystalPose::of(SEATS[2], pit, &time.towers[2], 0.0);
      let mut sight = EndSight {
        crystals: pose.into_iter().collect(),
        ..EndSight::default()
      };
      light_crystals(&mut sight, &time, &SEATS, &[None; 4], 0.0);
      sight.halos.last().copied().expect("it shines")
    };
    assert_eq!((light(40).rgb, light(40).reach), (CRYSTAL.0, 3.0));
    let (tick, later) = (light(118), light(130));
    assert!(tick.reach > later.reach && tick.strength > later.strength);
    assert!(light(266).reach > 5.0 && light(266).rgb.r > 0xF0);
    assert!(light(299).reach < 0.4 && light(299).least < 0.002);
  }

  #[test]
  fn r702_the_wave_climbs_the_well_in_a_second_and_goes_out() {
    let wave = |clock: u32| {
      let mut time = at(DragonAct::Circling, 0);
      time.towers[1] = Tower {
        stage: TowerStage::Broken,
        clock,
        struck: 0,
      };
      let mut sight = EndSight::default();
      light_surges(&mut sight, &time, &SEATS, 0.0);
      sight
    };
    assert_eq!(wave(180), EndSight::default());
    let mut before = 0.0;
    for clock in 181..200 {
      let sight = wave(clock);
      let ([ray], [ring]) = (&sight.rays[..], &sight.rings[..]) else {
        panic!("a column and a ring at {clock}: {sight:?}");
      };
      assert_eq!((ray.from.x, ray.from.y), (SEATS[1].x, 204.0));
      assert_eq!(ray.to, ring.at, "the ring is its head");
      let climbs = ring.at.y - 204.0;
      assert!(climbs > before && climbs < 112.0, "{climbs} at {clock}");
      before = climbs;
      // The glow on the gallery, 300, tells of it before it is there.
      assert_eq!(sight.halos[1].at.y, 301.0);
    }
    assert!(wave(199).halos[1].strength > wave(185).halos[1].strength);
    let comes = wave(200);
    assert!((comes.rays[0].to.y - 316.0).abs() < 1e-9);
    assert_eq!((comes.halos.len(), comes.rings.len()), (1, 0));
    assert!(wave(208).rays[0].rgb.r < comes.rays[0].rgb.r, "it goes out");
    assert_eq!(wave(212), EndSight::default());
  }

  #[test]
  fn r647_a_crystal_that_is_struck_answers_and_then_its_glass() {
    let time = at(DragonAct::Circling, 0);
    let seen = |since: f32| {
      let pose = CrystalPose::of(
        SEATS[1],
        SEATS[1] - Vec3::new(0.0, 114.0, 0.0),
        &Tower::default(),
        0.0,
      );
      let mut sight = EndSight {
        crystals: pose.into_iter().collect(),
        ..EndSight::default()
      };
      let struck = [None, Some(since), None, None];
      light_crystals(&mut sight, &time, &SEATS, &struck, 0.0);
      (sight.halos.len(), sight.halos[0].reach, sight.halos)
    };
    let (count, reach, _) = seen(2.0);
    assert_eq!((count, reach), (1, 6.0));
    let (count, reach, halos) = seen(7.0);
    assert_eq!((count, reach), (26, 3.0));
    let glass = SEATS[1].y - 2.5;
    assert!(halos[1..].iter().all(|pane| pane.at.y == glass));
    assert_eq!(seen(10.0).0, 1);
  }

  #[test]
  fn r647_a_fireball_has_eight_lights_behind_it() {
    let mut sight = EndSight::default();
    sight.balls.push(BallPose {
      at: HEART,
      velocity: Vec3::new(0.0, -1.4, 0.0),
      seed: 3,
    });
    light_balls(&mut sight);
    assert_eq!(sight.halos.len(), 9);
    for two in sight.halos.windows(2) {
      assert!(two[1].at.y > two[0].at.y && two[1].reach < two[0].reach);
    }
  }

  #[test]
  fn r647_the_light_of_the_wreck_and_the_beam_of_the_lighthouse() {
    let wreck = |clock: f32| {
      let mut sight = EndSight::default();
      light_wreck(&mut sight, HEART, clock);
      sight.halos.first().map(|halo| (halo.strength, halo.reach))
    };
    assert_eq!(wreck(0.0).map(|light| light.0), Some(0.0));
    assert_eq!(wreck(2.0).map(|light| light.1), Some(60.0));
    assert!(wreck(150.0) < wreck(20.0));
    assert_eq!(wreck(200.0), None);
    let beam = |now: f64| {
      let mut sight = EndSight::default();
      light_house(&mut sight, HEART, now);
      sight.rays[0].to - HEART
    };
    // Once round in 6 seconds.
    assert!((beam(0.0) + beam(60.0)).length() < 1e-6);
    assert!((beam(30.0) - beam(150.0)).length() < 1e-6);
  }
}
