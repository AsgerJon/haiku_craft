//! The lights of the story of the dragon as triangles: beams, round lights,
//! rings and the motes in the air (docs/dragon_design.md, 10.4 and 24.1;
//! R646, R700). What bursts is in `burst_draw.rs`.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::f64::consts::TAU;

use haiku_core::{hash_block, BlockPos, Rgb, Vec3};
use haiku_mobs::{DragonFrame, EndSight, Halo, LightRay, LightRing};

use crate::dragon_look::nearer_by;
use crate::fog::Fog;
use crate::glow_batch::{light_left, GlowBatch};
use crate::renderer::SIGHT_NEAR;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// No light: the outer corner of everything with a soft edge.
pub(crate) const DARK: [f32; 3] = [0.0; 3];

/// The cosine of 30 degrees.
const HIGH: f64 = 0.866_025_403_784_438_6;

/// The rim of a disc: twelve points of a circle, as cosine and sine. Every
/// second one of them makes a disc of six triangles.
const RIM: [(f64, f64); 12] = [
  (1.0, 0.0),
  (HIGH, 0.5),
  (0.5, HIGH),
  (0.0, 1.0),
  (-0.5, HIGH),
  (-HIGH, 0.5),
  (-1.0, 0.0),
  (-HIGH, -0.5),
  (-0.5, -HIGH),
  (0.0, -1.0),
  (0.5, -HIGH),
  (HIGH, -0.5),
];

/// A round light is two discs on each other, or it would look like a cone:
/// the share of the strength and of the reach that the inner one has
/// (APPROX, R646).
const HEART: (f32, f64) = (0.6, 0.45);

/// The share of its reach by which a round light is drawn before its place,
/// and the most blocks. So it does not cut into the thing that glows, whose
/// surface lies before its middle (APPROX, R646). For what glows on the
/// dragon the most are as many blocks of her model (R700).
const BEFORE: (f64, f64) = (0.5, 1.0);

/// The share of its reach at which a round light begins to fade before an
/// eye that comes near, so that none fills the picture (APPROX, R646).
const FADES_WITHIN: f64 = 0.5;

/// The blocks from the heart of the dragon within which a round light
/// belongs to her: her eyes, her wounds and the light behind her head. She
/// is drawn nearer as a whole, by the distance of her heart, and these with
/// her. No wound lies further out than 25 blocks (APPROX, R646, R700).
const ON_HER: f64 = 16.0 * DragonFrame::GROWN;

/// The least half width of a beam as a share of the distance from the eye
/// (APPROX, docs/dragon_design.md, 10.4).
const LEAST_BEAM: f64 = 0.004;

/// The longest piece of a beam in blocks, since the fog is worked out at its
/// corners (APPROX, R646).
const BEAM_PIECE: f64 = 16.0;

/// The colour inside of a beam (docs/dragon_design.md, 10.4).
const CORE_RGB: Rgb = Rgb::from_hex(0xFF_E0_F8);

/// The share of the width of a beam that its inside has (APPROX, R646).
const CORE_WIDTH: f64 = 0.35;

/// The brightest channel of a beam at which its inside has its whole colour:
/// that of C22CA0 at a half (APPROX, R646). In a weaker beam it is weaker.
const CORE_FULL: f32 = 97.0 / 255.0;

/// The blocks from one pulse of a beam to the next (docs/dragon_design.md,
/// 10.4).
const PULSE_APART: f64 = 16.0;

/// The blocks from a pulse back to the end of its tail and on to its tip,
/// how wide it is beside the beam, and its light beside that of the inside
/// (APPROX, R646).
const PULSE: (f64, f64, f64, f32) = (3.0, 0.8, 1.6, 0.7);

/// The sides of a ring for each block of its radius, with the least and the
/// most (APPROX, R646).
const RING_SIDES: (f32, f32, f32) = (2.0, 24.0, 96.0);

/// The light of the part of a ring that stands up from the ground, beside
/// that of the level one. From the ground a level ring is as thin as a hair
/// (APPROX, R646).
const RING_STANDS: f32 = 0.5;

/// How far a streak goes on before its bright end, and how wide its dark
/// ends are, both beside half of its width (APPROX, R703).
const STREAK_TIP: f64 = 3.0;

/// See `STREAK_TIP`.
const STREAK_END: f64 = 0.1;

/// The side of a cell of the air in blocks, each of which has one mote
/// (docs/dragon_design.md, 10.4).
const MOTE_CELL: f64 = 6.0;

/// How far from the eye motes are seen in blocks (docs/dragon_design.md,
/// 10.4). From two thirds of it on they fade.
const MOTE_REACH: f64 = 18.0;

/// The blocks from the eye at which a mote begins to show, and at which it
/// is all there (APPROX, R646).
const MOTE_NEAR: (f64, f64) = (0.8, 2.0);

/// The share of the way of the eye in a tick that a mote is long, and the
/// most blocks (docs/dragon_design.md, 10.4; the most is APPROX, R646).
const MOTE_STREAK: (f64, f64) = (0.5, 2.0);

/// Half the width of a mote in blocks, and as a share of its distance, so
/// that it is two pixels wide at least (APPROX, R646).
const MOTE_HALF: (f64, f64) = (0.015, 0.002);

/// The colour of a mote (APPROX, R646).
const MOTE_RGB: Rgb = Rgb::from_hex(0xC8_B8_E0);

/// What mixes the places of the motes (own choice, R646).
const MOTE_SALT: u64 = 0x4D4F_5445_0000_0646;

/// Less than this, in blocks, is no way and no distance.
const HAIR: f64 = 1e-3;

/// Straight up.
const UP: Vec3 = Vec3::new(0.0, 1.0, 0.0);

/// To the east.
const EAST: Vec3 = Vec3::new(1.0, 0.0, 0.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A cut across a band of light: its middle, the way from there to its edge,
/// and the light in the middle.
type Cut = (Vec3, Vec3, [f32; 3]);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// Records the beams, the round lights, the rings and the motes of `sight`,
/// all in the coordinates of the land. `eye` is the place of the eye there
/// and its way in one tick, by which the motes are drawn long. `fog` is the
/// fog of the frame with its render distance in blocks.
pub(crate) fn push_lights(
  glow: &mut GlowBatch,
  sight: &EndSight,
  eye: (Vec3, Vec3),
  fog: (&Fog, f64),
) {
  for ray in &sight.rays {
    push_ray(glow, ray, eye.0);
  }
  let heart = sight.dragon.as_ref().map(|her| her.heart);
  for halo in &sight.halos {
    let on_her = |heart: &Vec3| (halo.at - *heart).length() <= ON_HER;
    push_halo(glow, halo, (eye.0, heart.filter(on_her)), fog);
  }
  for ring in &sight.rings {
    push_ring(glow, ring);
  }
  push_motes(glow, sight.motes, eye);
}

/// The light of the colour `rgb` at the strength `strength`.
pub(crate) fn light_of(rgb: Rgb, strength: f32) -> [f32; 3] {
  [rgb.r, rgb.g, rgb.b].map(|part| f32::from(part) / 255.0 * strength)
}

/// Two ways across the look along `offset`, which has a length, both 1 long:
/// what lies in them faces the eye.
pub(crate) fn across(offset: Vec3) -> (Vec3, Vec3) {
  let ahead = offset.normalized();
  let pole = if ahead.y.abs() < 0.99 { UP } else { EAST };
  let side = ahead.cross(pole).normalized();
  (side, side.cross(ahead))
}

/// Records a disc round `at` with the light `light` in its middle and none
/// at its rim. `axes` are two ways across it, as long as it reaches. It has
/// twelve triangles, or six when it is not `fine`.
pub(crate) fn push_disc(
  glow: &mut GlowBatch,
  at: Vec3,
  axes: (Vec3, Vec3),
  light: [f32; 3],
  fine: bool,
) {
  let step = if fine { 1 } else { 2 };
  let rim = |k: usize| {
    let (cos, sin) = RIM[k % RIM.len()];
    at + axes.0 * cos + axes.1 * sin
  };
  for k in (0..RIM.len()).step_by(step) {
    glow.push([at, rim(k), rim(k + step)], [light, DARK, DARK]);
  }
}

/// Records a band of light through `cuts`, bright in its middle and dark at
/// its edges: four triangles from each cut to the next.
fn push_band(glow: &mut GlowBatch, cuts: &[Cut]) {
  for two in cuts.windows(2) {
    let ((a, wide_a, light_a), (b, wide_b, light_b)) = (two[0], two[1]);
    for side in [1.0, -1.0] {
      let (far_a, far_b) = (a + wide_a * side, b + wide_b * side);
      glow.push([a, b, far_b], [light_a, light_b, DARK]);
      glow.push([a, far_b, far_a], [light_a, DARK, DARK]);
    }
  }
}

/// Records a streak of light, for what flies faster than the eye follows:
/// from the first place of `way`, where it is dark, to the second, where it
/// has the light `light` and is `half` wide to each side. There is none for
/// an eye that looks along it.
pub(crate) fn push_streak(
  glow: &mut GlowBatch,
  way: (Vec3, Vec3),
  half: f64,
  light: [f32; 3],
  eye: Vec3,
) {
  let (tail, head) = way;
  let along = head - tail;
  let side = along.cross(head - eye);
  if side.length() < HAIR {
    return;
  }
  let side = side.normalized() * half;
  let tip = head + along.normalized() * (STREAK_TIP * half);
  let cuts = [
    (tail, side * STREAK_END, DARK),
    (head, side, light),
    (tip, side * STREAK_END, DARK),
  ];
  push_band(glow, &cuts);
}

/// Records one beam: a wide band in its colour, a narrow one in white inside
/// of it, and its pulses. All of them face the eye, and far away they are as
/// wide as a few pixels.
fn push_ray(glow: &mut GlowBatch, ray: &LightRay, eye: Vec3) {
  let way = ray.to - ray.from;
  let long = way.length();
  if long < HAIR {
    return;
  }
  let ahead = way * (1.0 / long);
  let side = ahead.cross(ray.from - eye);
  if side.length() < HAIR {
    // The eye lies in the beam or looks along it: there is nothing across.
    return;
  }
  let side = side.normalized();
  let cut = |along: f64, wide: f64, light: [f32; 3]| -> Cut {
    let middle = ray.from + ahead * along;
    let least = LEAST_BEAM * (middle - eye).length();
    (middle, side * (wide * f64::from(ray.half).max(least)), light)
  };
  let outer = light_of(ray.rgb, 1.0);
  let brightest = outer[0].max(outer[1]).max(outer[2]);
  let inside = (brightest / CORE_FULL).min(1.0);
  let pieces = (long / BEAM_PIECE).ceil().max(1.0) as u32;
  let core = light_of(CORE_RGB, inside);
  for (wide, light) in [(1.0, outer), (CORE_WIDTH, core)] {
    let cuts: Vec<Cut> = (0..=pieces)
      .map(|k| cut(long * f64::from(k) / f64::from(pieces), wide, light))
      .collect();
    push_band(glow, &cuts);
  }
  let Some(flow) = ray.flow else {
    return;
  };
  let (tail, tip, wide, share) = PULSE;
  let light = light_of(CORE_RGB, inside * share);
  let mut along = f64::from(flow).rem_euclid(PULSE_APART);
  while along < long {
    let cuts = [
      cut((along - tail).max(0.0), wide * 0.25, DARK),
      cut(along, wide, light),
      cut((along + tip).min(long), wide * 0.25, DARK),
    ];
    push_band(glow, &cuts);
    along += PULSE_APART;
  }
}

/// Records one round light, which faces the eye (`HEART`, `BEFORE`,
/// `SIGHT_NEAR`). `view` is the place of the eye, and that of the heart of
/// the dragon when the light is on her: it is drawn nearer by the same share
/// as she is, or it would lie before a tower that hides her.
fn push_halo(
  glow: &mut GlowBatch,
  halo: &Halo,
  view: (Vec3, Option<Vec3>),
  fog: (&Fog, f64),
) {
  let (eye, her) = view;
  let offset = halo.at - eye;
  let away = offset.length();
  if away < HAIR {
    return;
  }
  let own = f64::from(halo.reach);
  let reach = own.max(f64::from(halo.least) * away);
  let within = SIGHT_NEAR * fog.1;
  let (nearer, most) = match her {
    Some(heart) => {
      let far = (heart - eye).length();
      (nearer_by(far, within), BEFORE.1 * DragonFrame::GROWN)
    }
    None => ((within / away).min(1.0), BEFORE.1),
  };
  let near = away - (BEFORE.0 * own).min(most).min(away * 0.5);
  let shown = near * nearer;
  let mut strength = halo.strength;
  if reach > HAIR {
    strength *= (away / (FADES_WITHIN * reach)).min(1.0) as f32;
  }
  if nearer < 1.0 {
    // What the fog takes at its true place, since at this one it takes none.
    strength *= light_left(offset, fog);
  }
  let share = shown / away;
  let at = eye + offset * share;
  let (side, up) = across(offset);
  let disc = |reach: f64| (side * reach, up * reach);
  let reach = reach * share;
  let outer = light_of(halo.rgb, strength * (1.0 - HEART.0));
  let inner = light_of(halo.rgb, strength * HEART.0);
  push_disc(glow, at, disc(reach), outer, true);
  push_disc(glow, at, disc(reach * HEART.1), inner, true);
}

/// Records one ring: a band in its plane, and a weaker one that stands on
/// its line, by which it is seen from the ground.
fn push_ring(glow: &mut GlowBatch, ring: &LightRing) {
  let (each, least, most) = RING_SIDES;
  let sides = (ring.radius * each).clamp(least, most) as u32;
  let light = light_of(ring.rgb, ring.strength);
  let half = f64::from(ring.width) * 0.5;
  let circle = |stands: bool| -> Vec<Cut> {
    (0..=sides)
      .map(|k| {
        let angle = TAU * f64::from(k % sides) / f64::from(sides);
        let (east, south) = (angle.cos(), angle.sin());
        let up = east * f64::from(ring.slope.0)
          + south * f64::from(ring.slope.1);
        let out = Vec3::new(east, up, south);
        let middle = ring.at + out * f64::from(ring.radius);
        if stands {
          (middle, UP * half, light.map(|part| part * RING_STANDS))
        } else {
          (middle, out * half, light)
        }
      })
      .collect()
  };
  push_band(glow, &circle(false));
  push_band(glow, &circle(true));
}

/// Records the motes round the eye in the light `light`, 0 for none. Each
/// cell of the air has one, at a place that follows from the cell alone, so
/// they stand still and it is the eye that goes past them. `eye` is its
/// place and its way in one tick.
fn push_motes(glow: &mut GlowBatch, light: f32, eye: (Vec3, Vec3)) {
  if light <= 0.0 {
    return;
  }
  let (eye, way) = eye;
  let long = way.length();
  let (ahead, streak) = if long < HAIR {
    (UP, 0.0)
  } else {
    let (share, most) = MOTE_STREAK;
    (way * (1.0 / long), (long * share).min(most))
  };
  let middle = BlockPos::containing(eye * (1.0 / MOTE_CELL));
  let cells = (MOTE_REACH / MOTE_CELL) as i32;
  for dx in -cells..=cells {
    for dy in -cells..=cells {
      for dz in -cells..=cells {
        let cell = middle.add(dx, dy, dz);
        let (at, gleam) = mote_in(cell);
        push_mote(glow, at, light * gleam, (eye, ahead, streak));
      }
    }
  }
}

/// The place of the mote of the cell `cell` of the air, and how bright it is
/// beside the others, a half to 1.
fn mote_in(cell: BlockPos) -> (Vec3, f32) {
  let hash = hash_block(0, MOTE_SALT, cell);
  let part = |shift: u32| ((hash >> shift) & 0xFFFF) as f64 / 65_536.0;
  let at = Vec3::new(
    (f64::from(cell.x) + part(0)) * MOTE_CELL,
    (f64::from(cell.y) + part(16)) * MOTE_CELL,
    (f64::from(cell.z) + part(32)) * MOTE_CELL,
  );
  (at, 0.5 + 0.5 * part(48) as f32)
}

/// Records the mote at `at` in the light `light`: a streak along the way of
/// the eye. `view` is the place of the eye, the direction of its way, and
/// how long the streak is.
fn push_mote(
  glow: &mut GlowBatch,
  at: Vec3,
  light: f32,
  view: (Vec3, Vec3, f64),
) {
  let (eye, ahead, streak) = view;
  let offset = at - eye;
  let away = offset.length();
  let (begins, there) = MOTE_NEAR;
  if away <= begins || away >= MOTE_REACH {
    return;
  }
  let fades = (MOTE_REACH - away) / (MOTE_REACH / 3.0);
  let comes = (away - begins) / (there - begins);
  let shown = fades.min(comes).min(1.0) as f32;
  let half = MOTE_HALF.0.max(MOTE_HALF.1 * away);
  let side = ahead.cross(offset);
  if side.length() < HAIR {
    return;
  }
  let side = side.normalized() * half;
  let light = light_of(MOTE_RGB, light * shown);
  let reach = ahead * (streak * 0.5 + half);
  let end = |at: Vec3| (at, Vec3::ZERO, DARK);
  push_band(glow, &[end(at - reach), (at, side, light), end(at + reach)]);
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  use haiku_content::{Biome, Content};
  use haiku_core::Rng;
  use haiku_mobs::DragonPose;
  use haiku_world::World;

  use crate::camera::Camera;
  use crate::framebuffer::Framebuffer;

  /// The side of the frames of these tests in pixels: odd, so that there is
  /// a pixel in the middle.
  const SIDE: u32 = 65;

  /// The render distance of these tests in blocks.
  const BLOCKS: f64 = 256.0;

  /// The fog of the open End.
  fn open_fog() -> Fog {
    let content = Content::get();
    let world = World::new(1, Rng::new(1), content);
    let biome = content.biome(Biome::Plains);
    Fog::for_view(&world, Vec3::ZERO, biome, Rgb::from_hex(0x0C_0614))
  }

  /// The red of a black frame in which `batch` is seen from the origin along
  /// +z, 90 degrees high: row by row.
  fn seen(batch: &GlowBatch) -> Vec<u32> {
    let mut fb = Framebuffer::new(SIDE, SIDE);
    let cam = Camera {
      eye: Vec3::ZERO,
      yaw: 0.0,
      pitch: 0.0,
      roll: 0.0,
      fov_y_degrees: 90.0,
      near: 0.05,
      far: 512.0,
    };
    batch.fill(&mut fb, &cam, (&open_fog(), BLOCKS));
    fb.color.iter().map(|px| px >> 16).collect()
  }

  /// The lights of `sight` seen from the origin at rest.
  fn lights(sight: &EndSight) -> GlowBatch {
    let mut glow = GlowBatch::new();
    let still = (Vec3::ZERO, Vec3::ZERO);
    push_lights(&mut glow, sight, still, (&open_fog(), BLOCKS));
    glow
  }

  /// A white round light `away` blocks before the eye.
  fn halo(away: f64, reach: f32, least: f32) -> Halo {
    Halo {
      at: Vec3::new(0.0, 0.0, away),
      reach,
      least,
      rgb: Rgb::from_hex(0xFF_FFFF),
      strength: 1.0,
    }
  }

  /// How many pixels the light of `one` has from the middle of the frame to
  /// one side, the middle one with them, and how bright that is.
  fn round(one: Halo) -> (usize, u32) {
    let sight = EndSight {
      halos: vec![one],
      ..EndSight::default()
    };
    let red = seen(&lights(&sight));
    let middle = (SIDE / 2) as usize;
    let row = &red[middle * SIDE as usize..(middle + 1) * SIDE as usize];
    let lit = row[middle..].iter().take_while(|&&px| px > 0).count();
    let other = row[..=middle].iter().rev().take_while(|&&px| px > 0);
    assert_eq!(lit, other.count(), "it is round");
    (lit, row[middle])
  }

  #[test]
  fn r646_a_round_light_faces_the_eye_and_fades_to_its_rim() {
    // 2 blocks at 9 blocks, which is drawn a block nearer and smaller: a
    // ninth of the 32.5 pixels for each block, 7.2 pixels.
    let (reach, bright) = round(halo(9.0, 2.0, 0.0));
    assert_eq!(reach, 1 + 7);
    // The middle of the pixel is that of the light.
    assert_eq!(bright, 255);
    // Twice as far it is half as large, but never under its least.
    assert_eq!(round(halo(18.0, 2.0, 0.0)).0, 1 + 3);
    assert_eq!(round(halo(18.0, 2.0, 0.25)).0, 1 + 8);
    assert_eq!(round(halo(60.0, 2.0, 0.25)).0, 1 + 8);
    // An eye that comes into it is not blinded.
    let within = round(halo(0.4, 4.0, 0.0)).1;
    assert!((40..=60).contains(&within), "{within}");
    // At the eye itself there is nothing.
    let sight = EndSight {
      halos: vec![halo(0.0, 4.0, 0.0)],
      ..EndSight::default()
    };
    assert!(lights(&sight).is_empty());
  }

  #[test]
  fn r646_a_far_light_is_drawn_nearer_in_the_fog_of_its_place() {
    // From 0.85 of 256 blocks on it lies nearer by as much as a crystal in
    // its place would, and a block before that, as ever.
    let sight = |away: f64| EndSight {
      halos: vec![halo(away, 7.0, 0.0)],
      ..EndSight::default()
    };
    let far = |away: f64| -> (f64, f32) {
      let glow = lights(&sight(away));
      let first = glow.triangles()[0];
      (first.corners[0].z, first.light[0][0])
    };
    assert!((far(150.0).0 - 149.0).abs() < 1e-9);
    assert!((far(217.0).0 - 216.0).abs() < 1e-9);
    let (place, light) = far(300.0);
    assert!((place - 299.0 * 217.6 / 300.0).abs() < 1e-9);
    assert!((light - 0.4).abs() < 1e-6, "300 blocks are 200 of the land");
    // At 364.8 blocks half of a light is left, and at 384 nothing.
    let (place, light) = far(364.8);
    assert!((place - 363.8 * 217.6 / 364.8).abs() < 1e-9);
    assert!((light - 0.2).abs() < 1e-4, "{light}");
    let red = seen(&lights(&sight(390.0)));
    assert!(red.iter().all(|&px| px == 0));
  }

  #[test]
  fn r646_a_light_goes_with_what_it_belongs_to() {
    // Where the light lies that is `light` blocks away, with her heart at
    // `heart` blocks. It reaches 0.5, so it is drawn 0.25 before its place.
    let place = |light: f64, heart: f64| -> f64 {
      let sight = EndSight {
        halos: vec![halo(light, 0.5, 0.0)],
        dragon: Some(DragonPose {
          heart: Vec3::new(0.0, 0.0, heart),
          ..DragonPose::GLIDE
        }),
        ..EndSight::default()
      };
      lights(&sight).triangles()[0].corners[0].z
    };
    // Her eyes 6 blocks before and behind her heart: all of her is drawn
    // nearer by one share, and so are they.
    let by = nearer_by(300.0, 217.6);
    assert!(by < 0.7);
    assert!((place(294.0, 300.0) - 293.75 * by).abs() < 1e-9);
    assert!((place(306.0, 300.0) - 305.75 * by).abs() < 1e-9);
    // She is in her true place, and so is an eye that is farther than that.
    assert!((place(195.0, 185.0) - 194.75).abs() < 1e-9);
    // That of a crystal 50 blocks from her goes by its own distance.
    assert!((place(250.0, 300.0) - 249.75 * 217.6 / 250.0).abs() < 1e-9);
    // From where he arrives a far crystal is 221.4 blocks away, and the wall
    // of its tower 14 blocks nearer: its light stays behind that.
    let sight = EndSight {
      halos: vec![halo(221.4, 3.0, 0.03)],
      ..EndSight::default()
    };
    let glow = lights(&sight);
    assert!(glow.triangles()[0].corners[0].z > 221.4 - 14.0);
  }

  #[test]
  fn r646_a_beam_is_there_from_end_to_end_with_its_pulses() {
    let ray = |flow: Option<f32>| LightRay {
      from: Vec3::new(20.0, 0.0, 30.0),
      to: Vec3::new(-20.0, 0.0, 30.0),
      half: 0.25,
      rgb: Rgb::from_hex(0x61_16_50),
      flow,
    };
    let row = |ray: LightRay| -> Vec<u32> {
      let sight = EndSight {
        rays: vec![ray],
        ..EndSight::default()
      };
      let red = seen(&lights(&sight));
      let from = (SIDE / 2) as usize * SIDE as usize;
      red[from..from + SIDE as usize].to_vec()
    };
    let plain = row(ray(None));
    // 20 blocks at 30: 21.7 pixels to each side. +x is on the left.
    let lit: Vec<usize> =
      (0..SIDE as usize).filter(|&x| plain[x] > 0).collect();
    assert_eq!((lit[0], lit[lit.len() - 1]), (11, 53));
    assert_eq!(lit.len(), 43, "no gap where two pieces meet");
    let inner = plain[32];
    assert!(inner == 255, "white inside: {inner}");
    // A pulse lies on a weaker beam.
    let weak = |flow: Option<f32>| {
      let rgb = Rgb::from_hex(0x18_06_14);
      row(LightRay { rgb, ..ray(flow) })
    };
    let (still, runs) = (weak(None), weak(Some(20.0)));
    // It is 4 blocks on its way, and the next ones follow 16 apart.
    let far = 30.0 / 32.5;
    let bright: Vec<f64> = (1..64_usize)
      .filter(|&x| {
        let more = |x: usize| runs[x] - still[x];
        more(x) > more(x - 1) && more(x) >= more(x + 1)
      })
      .map(|x| 20.0 + (x as f64 - 32.0) * far)
      .collect();
    assert_eq!(bright.len(), 3, "{bright:?}");
    for (at, want) in bright.iter().zip([4.0, 20.0, 36.0]) {
      assert!((at - want).abs() <= 1.0, "{at} for {want}");
    }
    // Who looks along one sees nothing, and nothing breaks.
    let along = LightRay {
      from: Vec3::new(0.0, 0.0, 5.0),
      to: Vec3::new(0.0, 0.0, 50.0),
      ..ray(Some(3.0))
    };
    assert!(row(along).iter().all(|&px| px == 0));
  }

  #[test]
  fn r646_a_ring_is_closed_and_as_far_out_as_it_says() {
    for (radius, sides) in [(3.0_f32, 24), (20.0, 40), (144.0, 96)] {
      let sight = EndSight {
        rings: vec![LightRing {
          at: Vec3::new(5.0, 200.0, -7.0),
          radius,
          width: 1.0,
          slope: (0.0, 0.0),
          rgb: Rgb::from_hex(0xFF_FFFF),
          strength: 0.5,
        }],
        ..EndSight::default()
      };
      let glow = lights(&sight);
      assert_eq!(glow.triangles().len(), 2 * 4 * sides, "{radius}");
      for triangle in glow.triangles() {
        for corner in triangle.corners {
          let out = corner - Vec3::new(5.0, 200.0, -7.0);
          let off = out.horizontal_length() - f64::from(radius);
          assert!(off.abs() <= 0.5 + 1e-9 && out.y.abs() <= 0.5, "{out:?}");
        }
      }
      let triangles = glow.triangles();
      let last = triangles[4 * sides - 4].corners[1];
      assert_eq!(triangles[0].corners[0], last, "it closes");
    }
  }

  #[test]
  fn r703_a_ring_that_leans_lies_in_one_plane() {
    let at = Vec3::new(-63.5, 207.0, -63.5);
    let sight = EndSight {
      rings: vec![LightRing {
        at,
        radius: 100.0,
        width: 2.0,
        slope: (-0.08, 0.08),
        rgb: Rgb::from_hex(0xFF_FFFF),
        strength: 1.0,
      }],
      ..EndSight::default()
    };
    let glow = lights(&sight);
    let (mut low, mut high) = (0.0_f64, 0.0_f64);
    // The band in the plane comes first, then the one that stands.
    let (lies, stands) = glow.triangles().split_at(4 * 96);
    for corner in lies.iter().flat_map(|triangle| triangle.corners) {
      let out = corner - at;
      let plane = -0.08 * out.x + 0.08 * out.z;
      assert!((out.y - plane).abs() < 1e-5, "{out:?}");
      low = low.min(out.y);
      high = high.max(out.y);
    }
    assert!((high - 11.4).abs() < 0.1 && (low + 11.4).abs() < 0.1);
    for corner in stands.iter().flat_map(|triangle| triangle.corners) {
      let out = corner - at;
      let plane = -0.08 * out.x + 0.08 * out.z;
      assert!((out.y - plane).abs() < 1.0 + 1e-5, "{out:?}");
      assert!((out.horizontal_length() - 100.0).abs() < 1e-4);
    }
  }

  #[test]
  fn r703_a_streak_is_dark_at_its_ends_and_faces_the_eye() {
    let eye = Vec3::new(0.0, 1.6, 0.0);
    let way = (Vec3::new(20.0, 5.0, 0.0), Vec3::new(20.0, 5.0, 6.0));
    let mut glow = GlowBatch::new();
    push_streak(&mut glow, way, 0.5, [1.0; 3], eye);
    assert_eq!(glow.triangles().len(), 8);
    for triangle in glow.triangles() {
      for (corner, light) in triangle.corners.iter().zip(triangle.light) {
        let shines = light[0] > 0.0;
        assert_eq!(shines, *corner == way.1, "{corner:?}");
        assert!((-0.1..7.6).contains(&corner.z), "{corner:?}");
      }
    }
    // One that comes straight at him is a point, and nothing breaks.
    let mut glow = GlowBatch::new();
    let toward = (eye + Vec3::new(9.0, 0.0, 0.0), eye);
    push_streak(&mut glow, toward, 0.5, [1.0; 3], eye);
    assert!(glow.triangles().is_empty());
  }

  #[test]
  fn r646_the_motes_stand_still_and_are_long_by_the_way_of_the_eye() {
    let motes = |eye: Vec3, way: Vec3| -> GlowBatch {
      let mut glow = GlowBatch::new();
      push_motes(&mut glow, 1.0, (eye, way));
      glow
    };
    // Every middle of a mote lies in reach, and one in each cell of 216
    // blocks makes 113 in a ball of 18.
    let eye = Vec3::new(100.3, 180.0, -40.7);
    let fall = Vec3::new(0.0, -0.8, 0.0);
    let glow = motes(eye, fall);
    let count = glow.triangles().len() / 8;
    assert!((80..=140).contains(&count), "{count} motes");
    for triangle in glow.triangles() {
      for corner in triangle.corners {
        assert!((corner - eye).length() < 18.5, "{corner:?}");
      }
    }
    // The middle of each is where it was when the eye has moved on.
    let places = |glow: &GlowBatch| -> Vec<Vec3> {
      let every = glow.triangles().iter().step_by(8);
      every.map(|triangle| triangle.corners[1]).collect()
    };
    let (before, after) = (places(&glow), places(&motes(eye + fall, fall)));
    let stay = before.iter().filter(|&at| after.contains(at)).count();
    assert!(stay * 10 > before.len() * 8, "{stay} of {}", before.len());
    // Half of the way of a tick, and a little at rest.
    let long = |glow: &GlowBatch| {
      let first = glow.triangles()[0].corners;
      (first[1] - first[0]).length() * 2.0
    };
    let (falls, rests) = (long(&glow), long(&motes(eye, Vec3::ZERO)));
    assert!((falls - rests - 0.4).abs() < 1e-9, "{falls} and {rests}");
    let dark = {
      let mut glow = GlowBatch::new();
      push_motes(&mut glow, 0.0, (eye, fall));
      glow
    };
    assert!(dark.is_empty());
  }
}
