//! ScoreRing: the rings of light of the score, and how each runs
//! (docs/dragon_design.md, 10.6 and 24.2; R647, R702, R703).
//!
//! THE RING OF A BLAST is three on each other: a thin white one, a wide
//! light round it, and a mist that it drags behind. All three lie in one
//! plane that leans a little, start on the floor of the well and run over
//! the whole stage. `BURST_SPEED` is the speed of the harm too, so that the
//! one reaches him with the other.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{Rgb, Vec3};
use haiku_mobs::LightRing;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The blocks at which the ring of a tick dies: beyond them the blast does
/// nothing (docs/dragon_design.md, 7.2).
const DIES_AT: f32 = 40.0;

/// The ticks in which it gets there, and in which the other one climbs the
/// well (docs/dragon_design.md, 10.6; the first is APPROX, R647).
const RUNS_FOR: f32 = 20.0;

/// How fast the ring of a blast runs, in blocks a tick, and the harm with it
/// (APPROX, R703).
pub(super) const BURST_SPEED: f32 = 7.0;

/// The blocks at which nothing is left of it: beyond the farthest edge of
/// the island (APPROX, R703).
const BURST_DIES: f32 = 240.0;

/// How high over the floor of the well its plane begins, and how much higher
/// the whole ring lies for each block that it has run: so it passes over the
/// head of whoever stands near, and little of it goes into the ground
/// (APPROX, R703).
const BURST_RISES: (f32, f32) = (3.0, 0.06);

/// How that plane leans: how much higher it is for each block to the east
/// and to the south (APPROX, R703). The same for all four towers, so he sees
/// it from another side at each.
const BURST_LEANS: (f32, f32) = (-0.08, 0.08);

/// Of the wide light round it: how far behind the ring its middle is and how
/// wide it is, in blocks, and its strength beside that of the ring (APPROX,
/// R703).
const SHINE: (f32, f32, f32) = (0.6, 7.0, 0.5);

/// Of the mist behind it: where its middle is and how wide it is, both as a
/// share of the radius of the ring, and its strength beside it (APPROX,
/// R703).
const DRAG: (f32, f32, f32) = (0.86, 0.28, 0.16);

/// Of the ring in which the wave spills over the crown: the blocks from the
/// middle of the well from which it starts and those that it runs in a tick,
/// and the ticks until it is gone (APPROX, R702).
const SPILLS: (f32, f32, f32) = (2.2, 2.4, 10.0);

/// The layers from the top of the obsidian floor to the crown, by which the
/// ring climbs (docs/dragon_design.md, 5).
const WELL: f32 = 112.0;

/// The blocks from the middle of the well to the ring that climbs it: just
/// within its rails, which stand round 5 by 5 cells (APPROX, R647).
const WELL_HALF: f32 = 2.2;

/// The layers from the ground up to the top of the obsidian floor, and the
/// blocks from the middle of a tower between which a ring comes down by
/// them, where the stair before its door is (APPROX, R647).
const STAIR: (f32, f32, f32) = (4.0, 9.0, 14.0);

/// How far over what it runs on a ring lies, in blocks, so that the ground
/// does not hide it (APPROX, R647).
const OVER: f64 = 0.25;

/// The slope of a ring that lies level.
const LEVEL: (f32, f32) = (0.0, 0.0);

/// The speed of the ring of the wreck in blocks a tick
/// (docs/dragon_design.md, 8.3).
const WRECK_SPEED: f32 = 2.4;

/// The tick of the wreck at which its ring begins to show, and the one at
/// which it is over the edge of the island (docs/dragon_design.md, 10.6).
const WRECK_TICKS: (f32, f32) = (4.0, 60.0);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A ring of light, which runs by itself once it has begun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScoreRing {
  /// With each tick of a crystal: from the floor of the tower out along the
  /// ground.
  Runs,
  /// The one that goes with it up the well, since height is no shelter.
  Climbs,
  /// The wave as it comes out of the well and runs over the crown (R702).
  Spills,
  /// That of the blast of a crystal, thin and white.
  Bursts,
  /// The light round that one (R703).
  Shines,
  /// The mist that it drags behind (R703).
  Drags,
  /// The one behind which the island breaks.
  Breaks,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreRing {
  /// The ring `age` ticks after it began, in the colour `rgb`, or `None`
  /// when it is over. `at` is the middle of the top of the obsidian floor,
  /// for that of the wreck the middle of the ground, and for one on the
  /// crown the middle of what it runs over.
  pub(super) fn light(
    self,
    at: Vec3,
    rgb: Rgb,
    age: f32,
  ) -> Option<LightRing> {
    let ticks = match self {
      ScoreRing::Runs | ScoreRing::Climbs => RUNS_FOR,
      ScoreRing::Spills => SPILLS.2,
      ScoreRing::Bursts | ScoreRing::Shines | ScoreRing::Drags => {
        BURST_DIES / BURST_SPEED
      }
      ScoreRing::Breaks => WRECK_TICKS.1 - WRECK_TICKS.0,
    };
    let over = age / ticks;
    if !(0.0..1.0).contains(&over) {
      return None;
    }
    let left = 1.0 - over;
    // The ring of a blast keeps its light for long and goes out at its end.
    let (burst, bright) = (BURST_SPEED * age, 1.0 - over.powi(3));
    let (radius, width, strength) = match self {
      ScoreRing::Runs => (DIES_AT * over, 1.2, 0.9 * left),
      ScoreRing::Climbs => (WELL_HALF, 0.8, 0.5 + 0.4 * left),
      ScoreRing::Spills => {
        let (from, speed, _) = SPILLS;
        (from + speed * age, 3.0, left)
      }
      ScoreRing::Bursts => (burst, 1.8, bright),
      ScoreRing::Shines => {
        let (behind, wide, share) = SHINE;
        ((burst - behind).max(0.0), wide, share * bright)
      }
      ScoreRing::Drags => {
        let (at, wide, share) = DRAG;
        (burst * at, burst * wide, share * bright)
      }
      ScoreRing::Breaks => {
        let radius = ScoreRing::wreck_radius(WRECK_TICKS.0 + age);
        (radius, 5.0, 0.3 + 0.7 * left)
      }
    };
    let (up, slope) = match self {
      ScoreRing::Runs => (-steps_down(radius), LEVEL),
      ScoreRing::Climbs => (WELL * over, LEVEL),
      ScoreRing::Spills | ScoreRing::Breaks => (0.0, LEVEL),
      // By the radius of the ring itself, so that all three lie together.
      ScoreRing::Bursts | ScoreRing::Shines | ScoreRing::Drags => {
        let (low, more) = BURST_RISES;
        (low + more * burst, BURST_LEANS)
      }
    };
    Some(LightRing {
      at: at + Vec3::new(0.0, OVER + f64::from(up), 0.0),
      radius,
      width,
      slope,
      rgb,
      strength,
    })
  }

  /// How far the ring of the wreck has come `clock` ticks after she blew up,
  /// in blocks. Behind it the stones go.
  pub(super) fn wreck_radius(clock: f32) -> f32 {
    WRECK_SPEED * clock
  }

  /// Whether this ring, the white one of a blast, passes one in its tick
  /// `age` who is `away` blocks from its middle, counted level (R703).
  pub(super) fn passes(self, age: u32, away: f32) -> bool {
    let speed = BURST_SPEED;
    let now = speed * age as f32;
    self == ScoreRing::Bursts
      && away < BURST_DIES
      && (now - speed..now).contains(&(away - speed * 0.5))
  }
}

/// How far below the obsidian floor the ground lies `radius` blocks from the
/// middle of a tower: nothing in its hall, and four layers before its door.
fn steps_down(radius: f32) -> f32 {
  let (layers, first, last) = STAIR;
  layers * ((radius - first) / (last - first)).clamp(0.0, 1.0)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The middle of the top of an obsidian floor.
  const FLOOR: Vec3 = Vec3::new(-63.5, 204.0, -63.5);

  /// A colour for all of them.
  const RED: Rgb = Rgb::from_hex(0xFF_30_20);

  /// The ring `ring` after `age` ticks.
  fn after(ring: ScoreRing, age: f32) -> Option<LightRing> {
    ring.light(FLOOR, RED, age)
  }

  #[test]
  fn r647_the_ring_of_a_tick_dies_at_40_blocks_on_the_ground() {
    let first = after(ScoreRing::Runs, 0.0).expect("it begins");
    assert_eq!((first.radius, first.at.y), (0.0, 204.25));
    let mut before = first;
    for tick in 1..20 {
      let ring = after(ScoreRing::Runs, tick as f32).expect("it runs");
      assert!(ring.radius > before.radius && ring.radius < 40.0);
      assert!(ring.strength < before.strength, "it dies");
      assert!(ring.at.y <= before.at.y);
      before = ring;
    }
    assert!((before.at.y - 200.25).abs() < 1e-6, "{before:?}");
    assert_eq!(after(ScoreRing::Runs, 20.0), None);
  }

  #[test]
  fn r647_the_other_ring_climbs_the_well_to_the_crown_in_20_ticks() {
    let half = after(ScoreRing::Climbs, 10.0).expect("it climbs");
    assert!((half.at.y - (204.25 + 56.0)).abs() < 1e-6, "{half:?}");
    let last = after(ScoreRing::Climbs, 19.9).expect("it climbs");
    assert!(last.at.y > 315.0 && last.radius < 2.5, "{last:?}");
    assert!(last.strength >= 0.5, "he sees it up there");
    assert_eq!(after(ScoreRing::Climbs, 20.0), None);
  }

  #[test]
  fn r647_the_ring_of_the_wreck_runs_with_the_stones() {
    let first = after(ScoreRing::Breaks, 0.0).expect("it begins at 4");
    assert!((first.radius - 9.6).abs() < 1e-5, "{first:?}");
    let last = after(ScoreRing::Breaks, 55.9).expect("until 60");
    assert!((143.0..144.0).contains(&last.radius), "{last:?}");
    assert_eq!(after(ScoreRing::Breaks, 56.0), None);
  }

  #[test]
  fn r702_the_wave_spills_over_the_crown_up_to_the_ends_of_the_planks() {
    let first = after(ScoreRing::Spills, 0.0).expect("it comes out");
    assert_eq!((first.radius, first.at.y), (2.2, 204.25));
    let last = after(ScoreRing::Spills, 9.9).expect("it runs");
    assert!(last.radius > 14.0 && last.strength < 0.02, "{last:?}");
    assert_eq!(after(ScoreRing::Spills, 10.0), None);
  }

  #[test]
  fn r703_the_ring_of_a_blast_runs_over_the_whole_stage_in_one_plane() {
    let mut before = 1.1;
    for tick in 1..=34_u8 {
      let age = f32::from(tick);
      let ring = after(ScoreRing::Bursts, age).expect("it runs");
      assert!((ring.radius - 7.0 * age).abs() < 1e-3, "{ring:?}");
      assert!(ring.strength < before && ring.width < 2.0, "{ring:?}");
      before = ring.strength;
      let shines = after(ScoreRing::Shines, age).expect("with it");
      let drags = after(ScoreRing::Drags, age).expect("behind it");
      for other in [shines, drags] {
        assert_eq!((other.at, other.slope), (ring.at, ring.slope));
        assert!(other.radius < ring.radius && other.width > ring.width);
        let rim = other.radius + other.width * 0.5;
        assert!(rim <= ring.radius + 3.0, "{other:?}");
      }
    }
    // The farthest corner of the island is 226 blocks from a tower.
    let last = after(ScoreRing::Bursts, 32.3).expect("it is there");
    assert!(last.radius > 226.0 && last.strength > 0.1, "{last:?}");
    assert_eq!(after(ScoreRing::Bursts, 34.3), None);
  }

  #[test]
  fn r703_the_ring_of_a_blast_passes_over_whoever_the_wave_has_thrown() {
    // 27 blocks from the tower on all sides, as `surge.rs` throws him.
    let there = 27.0 / BURST_SPEED;
    let ring = after(ScoreRing::Bursts, there).expect("it runs");
    assert!((ring.radius - 27.0).abs() < 1e-4);
    let (east, south) = ring.slope;
    for turn in 0..24_u8 {
      let angle = f32::from(turn) * std::f32::consts::TAU / 24.0;
      let lean = 27.0 * (angle.cos() * east + angle.sin() * south);
      let over = ring.at.y - 200.0 + f64::from(lean);
      assert!((3.0..13.0).contains(&over), "{over} over his feet");
    }
  }

  #[test]
  fn r703_the_ring_passes_everybody_once() {
    for away in [0.0_f32, 3.4, 3.5, 5.0, 28.0, 39.0, 120.0, 226.0] {
      let ages: Vec<u32> = (0..=40)
        .filter(|&age| ScoreRing::Bursts.passes(age, away))
        .collect();
      let [age] = ages[..] else {
        panic!("{ages:?} for {away} blocks");
      };
      let off = away - BURST_SPEED * age as f32;
      assert!(off.abs() <= 3.6, "{away} blocks: at {age}");
      assert!(!ScoreRing::Shines.passes(age, away), "one is enough");
    }
    assert!(!(0..99).any(|age| ScoreRing::Bursts.passes(age, 241.0)));
  }
}
