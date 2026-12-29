//! ScoreLights: the lights of the score of the dragon that begin at a tick
//! and then go by their age: the flash, the shake, the bursts, the rings,
//! the blaze of a crystal, the embers that lie on the ground, and how long
//! ago her heart has beaten, the beams have flared and a crystal was struck
//! (docs/dragon_design.md, 10.4, 10.6 and 24.2; R647, R703).
//!
//! All ages count the ticks since the one in which a thing began. A frame
//! adds the share of the tick that runs.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{mix64, Rgb, Vec3};
use haiku_mobs::{Burst, BurstKind, EndSight, Halo, LightRing};

use super::score_ring::ScoreRing;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The ticks from one flash to the next at the least
/// (docs/dragon_design.md, 10.4 and 17, point 8; APPROX).
const FLASHES_APART: u32 = 20;

/// The most that a flash hides of the picture (the same).
const BRIGHTEST: f32 = 0.85;

/// How much a shake falls in a tick (the same).
const SHAKE_FALLS: f32 = 1.0 / 30.0;

/// The most bursts at once (the same). The oldest ones go first.
const MOST_BURSTS: usize = 24;

/// The ticks until the last piece of a burst is gone: rubble, dust, embers,
/// splinters and sparks (the same; the last one R703). The renderer has the
/// same figures.
const LIVES: [f32; 5] = [60.0, 80.0, 50.0, 50.0, 26.0];

/// The light of a crystal that blows up, which stands as a glow behind the
/// tower: the white in it and the light round that, each with its reach in
/// blocks, and the ticks in which it sinks (APPROX, R703).
const BLAZE: ((Rgb, f32), (Rgb, f32), f32) = (
  (Rgb::from_hex(0xFF_F0_FF), 40.0),
  (Rgb::from_hex(0xE0_70_F0), 110.0),
  30.0,
);

/// How high over the floor of the well its middle is, in blocks: where the
/// crystal lay.
const BLAZE_OVER: Vec3 = Vec3::new(0.0, 2.0, 0.0);

/// The ticks for which the embers of a fireball lie, and how far they burn,
/// in blocks (docs/dragon_design.md, 6.4 and 12; APPROX).
const EMBERS: (u32, f32) = (100, 3.0);

/// The colour of embers that lie (APPROX, R647).
const EMBER_RGB: Rgb = Rgb::from_hex(0xC0_48_D8);

/// The strength of the light over them, and of the ring that shows how far
/// they burn (APPROX, R647).
const EMBER_LIGHT: (f32, f32) = (0.35, 0.45);

/// The ticks in which her heart swells with a beat, and in which it shrinks
/// again (docs/dragon_design.md, 6.1; APPROX).
const BEAT: (f32, f32) = (3.0, 8.0);

/// The ticks for which a beat lightens the land (docs/dragon_design.md,
/// 10.5; APPROX).
const BEAT_SHINES: u32 = 3;

/// The ticks for which the beams flare when an arrow rings on her
/// (docs/dragon_design.md, 6.4; APPROX).
const FLARES: f32 = 5.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// See the head of this file. Runtime only.
#[derive(Clone, Debug, Default)]
pub(super) struct ScoreLights {
  /// The last flash: its colour, its strength, the ticks that it lasts, and
  /// its age. It is kept for `FLASHES_APART` ticks at the least.
  flash: Option<(Rgb, f32, u32, u32)>,
  /// How hard the picture shakes, 0 to 1.
  shake: f32,
  /// The bursts, the oldest first. Their ages are whole ticks.
  bursts: Vec<Burst>,
  /// The number of bursts so far, from which each has its chance.
  made: u64,
  /// The rings, each with its colour, its place and its age.
  rings: Vec<(ScoreRing, Rgb, Vec3, u32)>,
  /// Where a crystal has blown up, and the ticks since then.
  blazes: Vec<(Vec3, u32)>,
  /// Where embers lie, and for how long they have.
  embers: Vec<(Vec3, u32)>,
  /// The ticks since her heart has beaten.
  beat: Option<u32>,
  /// The ticks since the beams have flared.
  flare: Option<u32>,
  /// The ticks since each crystal was struck.
  struck: [Option<u32>; 4],
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The ticks until the last piece of a burst of `kind` is gone.
fn life_of(kind: BurstKind) -> f32 {
  let [rubble, dust, embers, shards, sparks] = LIVES;
  match kind {
    BurstKind::Rubble(_) => rubble,
    BurstKind::Dust => dust,
    BurstKind::Embers => embers,
    BurstKind::Shards => shards,
    BurstKind::Sparks => sparks,
  }
}

/// How much is left of the light of a blast `age` ticks after it, 0 to 1. It
/// comes up in one tick, as a flash does.
fn blazing(age: f32) -> f32 {
  let left = (1.0 - age / BLAZE.2).max(0.0);
  left * left * age.min(1.0)
}

impl ScoreLights {
  /// Begins a tick: everything is one tick older, and what is over goes.
  pub(super) fn step(&mut self) {
    let older = |age: &mut Option<u32>| {
      *age = age.map(|ticks| ticks.saturating_add(1));
    };
    older(&mut self.beat);
    older(&mut self.flare);
    self.struck.iter_mut().for_each(older);
    self.shake = (self.shake - SHAKE_FALLS).max(0.0);
    self.flash = self
      .flash
      .map(|(rgb, strength, ticks, age)| (rgb, strength, ticks, age + 1))
      .filter(|(_, _, ticks, age)| *age < (*ticks).max(FLASHES_APART));
    for burst in &mut self.bursts {
      burst.age += 1.0;
    }
    self.bursts.retain(|burst| burst.age < life_of(burst.kind));
    for (_, _, _, age) in &mut self.rings {
      *age += 1;
    }
    self.rings.retain(|(ring, rgb, at, age)| {
      ring.light(*at, *rgb, *age as f32).is_some()
    });
    for (_, age) in &mut self.blazes {
      *age += 1;
    }
    self.blazes.retain(|(_, age)| (*age as f32) < BLAZE.2);
    for (_, age) in &mut self.embers {
      *age += 1;
    }
    self.embers.retain(|(_, age)| *age < EMBERS.0);
  }

  /// Lets the picture flash in `rgb` at `strength` for `ticks` ticks, 2 at
  /// least. It is left out when the last flash began less than
  /// `FLASHES_APART` ticks ago, whatever asked for it: that is the promise
  /// to eyes that cannot bear more.
  pub(super) fn flash(&mut self, rgb: Rgb, strength: f32, ticks: u32) {
    let rests = self.flash.is_some_and(|flash| flash.3 < FLASHES_APART);
    if !rests && strength > 0.0 {
      let strength = strength.min(BRIGHTEST);
      self.flash = Some((rgb, strength, ticks.max(2), 0));
    }
  }

  /// Shakes the picture by `force`, 0 to 1, unless it shakes harder.
  pub(super) fn shake_by(&mut self, force: f32) {
    self.shake = self.shake.max(force.min(1.0));
  }

  /// Begins a burst of `kind` at `at`.
  pub(super) fn burst(&mut self, at: Vec3, kind: BurstKind) {
    if self.bursts.len() == MOST_BURSTS {
      self.bursts.remove(0);
    }
    self.made += 1;
    self.bursts.push(Burst {
      at,
      kind,
      age: 0.0,
      seed: mix64(self.made),
    });
  }

  /// Begins the ring `ring` in the colour `rgb` round `at`.
  pub(super) fn ring(&mut self, at: Vec3, ring: ScoreRing, rgb: Rgb) {
    self.rings.push((ring, rgb, at, 0));
  }

  /// From which place the ring of a blast has come that passes one in this
  /// tick whose feet are at `feet`: the middle of the floor of its tower.
  /// `None` when none passes him (R703).
  pub(super) fn passes(&self, feet: Vec3) -> Option<Vec3> {
    let met = self.rings.iter().find(|(ring, _, at, age)| {
      ring.passes(*age, (feet - *at).horizontal_length() as f32)
    });
    met.map(|(_, _, at, _)| *at)
  }

  /// A crystal blows up on the floor whose middle is `at` (R703).
  pub(super) fn blaze(&mut self, at: Vec3) {
    self.blazes.push((at + BLAZE_OVER, 0));
  }

  /// How bright the brightest blaze is in this tick, 0 to 1: it lights the
  /// land (R703).
  pub(super) fn blazes(&self) -> f32 {
    let bright = self.blazes.iter().map(|(_, age)| blazing(*age as f32));
    bright.fold(0.0, f32::max)
  }

  /// Lets embers lie at `at` from now on.
  pub(super) fn lie(&mut self, at: Vec3) {
    self.embers.push((at, 0));
  }

  /// The embers that lie are out: they burn nobody any more, so nothing
  /// shows how far they would.
  pub(super) fn put_out(&mut self) {
    self.embers.clear();
  }

  /// Her heart beats.
  pub(super) fn beat(&mut self) {
    self.beat = Some(0);
  }

  /// The beams flare.
  pub(super) fn flare(&mut self) {
    self.flare = Some(0);
  }

  /// The crystal of the tower `tower`, 0 to 3, is struck.
  pub(super) fn strike(&mut self, tower: usize) {
    self.struck[tower] = Some(0);
  }

  /// How far the last beat has swollen her heart, 0 to 1, `partial` of a
  /// tick on, or `None` when the score has not let it beat yet.
  pub(super) fn swollen(&self, partial: f32) -> Option<f32> {
    let age = self.beat? as f32 + partial;
    let (up, down) = BEAT;
    Some(if age < up {
      age / up
    } else {
      (1.0 - (age - up) / down).max(0.0)
    })
  }

  /// Whether a beat lightens the land in this tick.
  pub(super) fn beat_shines(&self) -> bool {
    self.beat.is_some_and(|age| age < BEAT_SHINES)
  }

  /// How much of the flare of the beams is left, 0 to 1.
  pub(super) fn flared(&self, partial: f32) -> f32 {
    let left = |age: u32| 1.0 - (age as f32 + partial) / FLARES;
    self.flare.map_or(0.0, |age| left(age).max(0.0))
  }

  /// The ticks since each crystal was struck, `partial` of a tick on.
  pub(super) fn struck_since(&self, partial: f32) -> [Option<f32>; 4] {
    self.struck.map(|age| age.map(|ticks| ticks as f32 + partial))
  }

  /// The flash as it lies over the picture `partial` of a tick on, and how
  /// much it hides: it rises in one tick and falls evenly.
  pub(super) fn veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    let (rgb, strength, ticks, age) = self.flash?;
    let age = age as f32 + partial;
    let share = if age < 1.0 {
      age
    } else {
      1.0 - (age - 1.0) / (ticks as f32 - 1.0)
    };
    (share > 0.0).then_some((rgb, strength * share))
  }

  /// Puts the shake, the bursts, the rings, the blazes and the embers into
  /// `sight` as they are `partial` of a tick on.
  pub(super) fn show(&self, sight: &mut EndSight, partial: f32) {
    let shake = (self.shake - partial * SHAKE_FALLS).max(0.0);
    sight.shake = sight.shake.max(shake);
    let bursts = self.bursts.iter().map(|burst| Burst {
      age: burst.age + partial,
      ..*burst
    });
    sight.bursts.extend(bursts);
    let rings = self.rings.iter().filter_map(|(ring, rgb, at, age)| {
      ring.light(*at, *rgb, *age as f32 + partial)
    });
    sight.rings.extend(rings);
    let (white, round, _) = BLAZE;
    for (at, age) in &self.blazes {
      let strength = blazing(*age as f32 + partial);
      let light = |(rgb, reach): (Rgb, f32)| Halo {
        at: *at,
        reach,
        least: 0.0,
        rgb,
        strength,
      };
      sight.halos.extend([light(white), light(round)]);
    }
    let (ticks, reach) = EMBERS;
    let (glow, edge) = EMBER_LIGHT;
    for (at, age) in &self.embers {
      let left = 1.0 - (*age as f32 + partial) / ticks as f32;
      sight.halos.push(Halo {
        at: *at,
        reach,
        least: 0.0,
        rgb: EMBER_RGB,
        strength: glow * left,
      });
      sight.rings.push(LightRing {
        at: *at,
        radius: reach,
        width: 0.8,
        slope: (0.0, 0.0),
        rgb: EMBER_RGB,
        strength: edge * left,
      });
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// A place for all of them.
  const HERE: Vec3 = Vec3::new(4.0, 204.0, -9.0);

  /// A colour for all of them.
  const PINK: Rgb = Rgb::from_hex(0xFF_5A_D8);

  #[test]
  fn r647_a_flash_rises_in_a_tick_and_falls_evenly() {
    let mut lights = ScoreLights::default();
    assert_eq!(lights.veil(0.5), None);
    lights.flash(PINK, 0.35, 8);
    let much = |lights: &ScoreLights, partial: f32| {
      lights.veil(partial).map_or(0.0, |veil| veil.1)
    };
    assert_eq!(much(&lights, 0.0), 0.0);
    assert!((much(&lights, 0.5) - 0.175).abs() < 1e-6);
    assert!((much(&lights, 1.0) - 0.35).abs() < 1e-6);
    let mut before = 0.35;
    for _ in 0..7 {
      lights.step();
      for partial in [0.0, 0.5] {
        let now = much(&lights, partial);
        assert!(now <= before && before - now < 0.06, "{now}");
        before = now;
      }
    }
    lights.step();
    assert_eq!(lights.veil(0.0), None);
    // The great one is held to what a picture may lose.
    let mut lights = ScoreLights::default();
    lights.flash(PINK, 7.0, 24);
    assert!((much(&lights, 1.0) - 0.85).abs() < 1e-6);
  }

  #[test]
  fn r647_no_two_flashes_come_within_20_ticks_whoever_asks() {
    let mut lights = ScoreLights::default();
    let mut begun: Vec<u32> = Vec::new();
    for tick in 0..400_u32 {
      lights.step();
      // Something asks in nearly every tick, as four crystals and an end
      // would that come together.
      if tick % 7 != 0 {
        lights.flash(PINK, 0.6, 12);
      }
      if lights.flash.is_some_and(|flash| flash.3 == 0) {
        begun.push(tick);
      }
    }
    assert!(begun.len() > 15, "{begun:?}");
    assert!(begun.windows(2).all(|two| two[1] - two[0] >= 20), "{begun:?}");
  }

  #[test]
  fn r647_a_shake_is_over_in_30_ticks_and_a_harder_one_stays() {
    let mut lights = ScoreLights::default();
    let shake = |lights: &ScoreLights, partial: f32| {
      let mut sight = EndSight::default();
      lights.show(&mut sight, partial);
      sight.shake
    };
    lights.shake_by(3.0);
    lights.shake_by(0.3);
    assert_eq!(shake(&lights, 0.0), 1.0);
    let half = shake(&lights, 0.5);
    lights.step();
    let next = shake(&lights, 0.0);
    assert!(next < half && half < 1.0, "it goes on between two ticks");
    for _ in 0..30 {
      lights.step();
    }
    assert_eq!(shake(&lights, 0.0), 0.0);
  }

  #[test]
  fn r647_at_most_24_bursts_fly_and_each_is_another_one() {
    let mut lights = ScoreLights::default();
    for _ in 0..30 {
      lights.burst(HERE, BurstKind::Dust);
    }
    lights.burst(HERE, BurstKind::Embers);
    let mut sight = EndSight::default();
    lights.show(&mut sight, 0.25);
    assert_eq!(sight.bursts.len(), 24);
    assert!(sight.bursts.iter().all(|burst| burst.age == 0.25));
    let mut seeds: Vec<u64> =
      sight.bursts.iter().map(|burst| burst.seed).collect();
    seeds.sort_unstable();
    seeds.dedup();
    assert_eq!(seeds.len(), 24);
    // Embers go after 50 ticks, dust after 80.
    for (ticks, left) in [(49, 24), (1, 23), (29, 23), (1, 0)] {
      for _ in 0..ticks {
        lights.step();
      }
      assert_eq!(lights.bursts.len(), left);
    }
  }

  #[test]
  fn r647_embers_lie_for_100_ticks_and_show_how_far_they_burn() {
    let mut lights = ScoreLights::default();
    lights.lie(HERE);
    lights.ring(HERE, ScoreRing::Runs, PINK);
    let seen = |lights: &ScoreLights| {
      let mut sight = EndSight::default();
      lights.show(&mut sight, 0.0);
      (sight.halos.len(), sight.rings.len())
    };
    assert_eq!(seen(&lights), (1, 2));
    for _ in 0..20 {
      lights.step();
    }
    assert_eq!(seen(&lights), (1, 1), "the ring of the tick has died");
    let mut sight = EndSight::default();
    lights.show(&mut sight, 0.0);
    assert_eq!((sight.rings[0].at, sight.rings[0].radius), (HERE, 3.0));
    for _ in 0..80 {
      lights.step();
    }
    assert_eq!(seen(&lights), (0, 0));
  }

  #[test]
  fn r703_the_blaze_of_a_blast_comes_at_once_and_sinks_in_30_ticks() {
    let mut lights = ScoreLights::default();
    assert_eq!(lights.blazes(), 0.0);
    lights.blaze(HERE);
    let seen = |lights: &ScoreLights, partial: f32| {
      let mut sight = EndSight::default();
      lights.show(&mut sight, partial);
      sight.halos
    };
    assert_eq!(seen(&lights, 0.0)[0].strength, 0.0);
    let mut before = 1.0;
    for tick in 1..30 {
      lights.step();
      let halos = seen(&lights, 0.0);
      assert_eq!(halos.len(), 2, "{tick}");
      assert_eq!(halos[0].at, HERE + BLAZE_OVER);
      assert!(halos[1].reach > halos[0].reach);
      let now = lights.blazes();
      assert_eq!(halos[0].strength, now, "the land goes with it");
      assert!(now < before && now > 0.0, "{now} at {tick}");
      before = now;
    }
    lights.step();
    assert!(seen(&lights, 0.0).is_empty() && lights.blazes() == 0.0);
  }

  #[test]
  fn r703_the_ring_of_a_blast_is_told_once_to_one_whom_it_passes() {
    let mut lights = ScoreLights::default();
    lights.ring(HERE, ScoreRing::Runs, PINK);
    lights.ring(HERE, ScoreRing::Bursts, PINK);
    // He stands 28 blocks away, 4 layers under the floor of the well.
    let feet = HERE + Vec3::new(28.0, -4.0, 0.0);
    let mut told = Vec::new();
    for tick in 0..40_u32 {
      if let Some(from) = lights.passes(feet) {
        assert_eq!(from, HERE);
        told.push(tick);
      }
      lights.step();
    }
    assert_eq!(told, [4]);
  }

  #[test]
  fn r647_a_beat_swells_her_heart_for_11_ticks() {
    let mut lights = ScoreLights::default();
    assert_eq!(lights.swollen(0.5), None);
    lights.beat();
    assert_eq!(lights.swollen(0.0), Some(0.0));
    assert!(lights.beat_shines());
    for _ in 0..3 {
      lights.step();
    }
    assert_eq!(lights.swollen(0.0), Some(1.0));
    assert!(!lights.beat_shines());
    for _ in 0..8 {
      lights.step();
    }
    assert_eq!(lights.swollen(0.0), Some(0.0));
    lights.flare();
    lights.strike(2);
    assert_eq!(lights.flared(0.0), 1.0);
    assert_eq!(lights.struck_since(0.5), [None, None, Some(0.5), None]);
    for _ in 0..5 {
      lights.step();
    }
    assert_eq!(lights.flared(0.0), 0.0);
  }
}
