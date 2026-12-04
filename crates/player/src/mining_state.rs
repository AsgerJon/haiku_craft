//! MiningState: progress on a block (Spec 4.1.1, 6.2.3; the block
//! breaking spec, sections 5 to 8).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::MiningSpeed;
use haiku_core::{BlockPos, Direction};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Divides progress when the held tool is correct (L1444; block breaking
/// spec, section 6).
const CORRECT_DIVISOR: f32 = 30.0;

/// Divides progress when the held tool is not correct (L1444; block
/// breaking spec, section 6).
const WRONG_DIVISOR: f32 = 100.0;

/// Speed gained per level of Haste or Conduit Power, 20 percent (block
/// breaking spec, section 5 step 3). Each level counts as one, so
/// amplifier 0 is level 1.
const HASTE_STEP: f32 = 0.2;

/// Speed factor of Mining Fatigue at levels I, II, III, and IV and above
/// (block breaking spec, section 5 step 4). The table wins over the
/// "power of 0.3" of L1446, since it is the newer text (R517).
const FATIGUE_FACTORS: [f32; 4] = [0.3, 0.09, 0.0027, 0.00081];

/// Speed factor while the eyes are under water (block breaking spec,
/// section 5 step 5: "multiply by 0.2").
const SUBMERGED_FACTOR: f32 = 0.2;

/// Speed divisor while not on the ground (block breaking spec, section 5
/// step 6: "divide by 5").
const AIRBORNE_DIVISOR: f32 = 5.0;

/// Progress per crack image: the stage is the tenths of the progress,
/// less one (block breaking spec, section 7 rule 5).
const CRACK_STAGE_COUNT: f32 = 10.0;

/// Highest crack stage (block breaking spec, section 7 rule 5).
const CRACK_STAGE_LAST: u8 = 9;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A block being mined by the player (Spec 4.1.1; block breaking spec,
/// section 7, the Breaking state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MiningState {
  /// The block being mined.
  pub pos: BlockPos,
  /// The face the player struck.
  pub face: Direction,
  /// Accumulated progress; the block breaks at 1.0. It is a 32-bit sum,
  /// one tick at a time (block breaking spec, sections 6 and 11.1).
  pub progress: f32,
  /// Ticks of progress so far. The tick that starts the break adds
  /// none.
  pub ticks: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl MiningState {
  /// A new mining of `pos` through `face`, with no progress yet.
  pub(crate) fn new(pos: BlockPos, face: Direction) -> MiningState {
    MiningState {
      pos,
      face,
      progress: 0.0,
      ticks: 0,
    }
  }

  /// The crack image to draw, 0 to 9, or `None` while no crack shows.
  ///
  /// The stage is `floor(progress * 10) - 1` (block breaking spec,
  /// section 7 rule 5): no crack below a progress of 0.1, then the ten
  /// images in turn.
  pub fn crack_stage(&self) -> Option<u8> {
    let tenths = (self.progress * CRACK_STAGE_COUNT).floor();
    if tenths < 1.0 {
      return None;
    }
    let stage = (tenths - 1.0).min(f32::from(CRACK_STAGE_LAST));
    Some(stage as u8)
  }

  /// Adds one tick of `rate` progress; true once the block breaks.
  ///
  /// The progress is a 32-bit sum, as the block breaking spec asks
  /// (sections 6 and 11.1), so a break whose exact time is a whole
  /// number of ticks can take one tick more: stone by hand takes 151
  /// ticks, not 150 (test T5 of that spec). Progress may pass 1.0 in the
  /// tick that breaks the block.
  ///
  /// # Panics
  ///
  /// When the tick count would overflow `u32`.
  pub(crate) fn advance(&mut self, rate: f32) -> bool {
    self.progress += rate;
    self.ticks = self
      .ticks
      .checked_add(1)
      .expect("a mining tick count fits in u32");
    self.progress >= 1.0
  }

  /// Whether `rate` breaks a block on the tick the break starts (block
  /// breaking spec, section 8: the damage per tick is at least 1). The
  /// test is made on the 32-bit rate, so a rate that is 1 on paper can
  /// fall just short (section 8.5).
  pub(crate) fn is_instant(rate: f32) -> bool {
    rate >= 1.0
  }

  /// The progress one tick adds to breaking a block: the damage per tick
  /// of the block breaking spec, sections 5 and 6.
  ///
  /// `speed` is the tool's mining speed from `Content::mining_speed`
  /// with Efficiency already added (section 5 steps 1 and 2). `hardness`
  /// is the block's hardness. `haste` is the higher level of Haste and
  /// Conduit Power, and `fatigue` the level of Mining Fatigue; amplifier
  /// 0 is level 1, and 0 means none. `submerged` is true only for eyes
  /// under water without Aqua Affinity; the caller applies Aqua Affinity
  /// (L4823, R462). `airborne` is true when the body is not on the
  /// ground.
  ///
  /// The steps run in the order of section 5, each rounded to 32 bits:
  /// Haste, Mining Fatigue, the water factor, the air divisor; then the
  /// speed is divided by the hardness and then by the divisor (section
  /// 6). The 32-bit arithmetic is part of the rule (section 8.5).
  ///
  /// Returns `None` for hardness below 0, which no normal means break,
  /// and infinity for hardness 0, which always breaks at once.
  pub(crate) fn tick_rate(
    speed: MiningSpeed,
    hardness: f32,
    haste: u32,
    fatigue: u32,
    submerged: bool,
    airborne: bool,
  ) -> Option<f32> {
    if hardness < 0.0 {
      return None;
    }
    if hardness == 0.0 {
      return Some(f32::INFINITY);
    }
    let mut effective = speed.speed * (1.0 + HASTE_STEP * haste as f32);
    if fatigue > 0 {
      let last = FATIGUE_FACTORS.len() - 1;
      let index = usize::try_from(fatigue - 1).map_or(last, |i| i.min(last));
      effective *= FATIGUE_FACTORS[index];
    }
    if submerged {
      effective *= SUBMERGED_FACTOR;
    }
    if airborne {
      effective /= AIRBORNE_DIVISOR;
    }
    let divisor = if speed.correct {
      CORRECT_DIVISOR
    } else {
      WRONG_DIVISOR
    };
    Some(effective / hardness / divisor)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The outcome of a break in the model of the block breaking spec.
  #[derive(Clone, Copy, Debug, PartialEq)]
  enum Outcome {
    /// The block breaks on the tick the break starts.
    Instant,
    /// The block breaks after this many ticks of progress.
    Ticks(u32),
  }

  /// One row of the vector table of the block breaking spec (11.1).
  struct Vector {
    name: &'static str,
    hardness: f32,
    /// The tool's base speed on the block.
    base: f32,
    efficiency: u8,
    haste: u32,
    fatigue: u32,
    submerged: bool,
    airborne: bool,
    correct: bool,
    want: Outcome,
  }

  /// A row with a correct tool, on the ground, with no effect.
  const fn plain(
    name: &'static str,
    hardness: f32,
    base: f32,
    want: Outcome,
  ) -> Vector {
    Vector {
      name,
      hardness,
      base,
      efficiency: 0,
      haste: 0,
      fatigue: 0,
      submerged: false,
      airborne: false,
      correct: true,
      want,
    }
  }

  fn bare_hand() -> MiningSpeed {
    MiningSpeed {
      speed: 1.0,
      correct: false,
    }
  }

  fn origin() -> BlockPos {
    BlockPos { x: 0, y: 0, z: 0 }
  }

  /// The outcome of holding the button on a block at `rate`.
  fn outcome(rate: f32) -> Outcome {
    if MiningState::is_instant(rate) {
      return Outcome::Instant;
    }
    let mut m = MiningState::new(origin(), Direction::Up);
    while !m.advance(rate) {}
    Outcome::Ticks(m.ticks)
  }

  /// The outcome of a row.
  fn run(v: &Vector) -> Outcome {
    let speed = MiningSpeed {
      speed: v.base,
      correct: v.correct,
    }
    .with_efficiency(v.efficiency);
    let rate = MiningState::tick_rate(
      speed,
      v.hardness,
      v.haste,
      v.fatigue,
      v.submerged,
      v.airborne,
    )
    .expect("the hardness is minable");
    outcome(rate)
  }

  #[test]
  fn r517_the_vectors_of_the_block_breaking_spec_hold() {
    use Outcome::{Instant, Ticks};
    // Section 11.1 of the block breaking spec, row by row.
    let eff5 = |name, hardness, base, haste, want| Vector {
      efficiency: 5,
      haste,
      ..plain(name, hardness, base, want)
    };
    let rows = [
      plain("torch, bare hand", 0.0, 1.0, Instant),
      Vector {
        correct: false,
        ..plain("stone, bare hand", 1.5, 1.0, Ticks(151))
      },
      plain("stone, wooden pickaxe", 1.5, 2.0, Ticks(23)),
      plain("stone, diamond pickaxe", 1.5, 8.0, Ticks(6)),
      Vector {
        efficiency: 1,
        ..plain("stone, wooden pickaxe, Eff I", 1.5, 2.0, Ticks(12))
      },
      eff5("stone, diamond, Eff V", 1.5, 8.0, 0, Ticks(2)),
      eff5("stone, diamond, Eff V, Haste I", 1.5, 8.0, 1, Ticks(2)),
      eff5("stone, diamond, Eff V, Haste II", 1.5, 8.0, 2, Instant),
      eff5("terracotta, diamond, Eff V", 1.25, 8.0, 0, Ticks(2)),
      eff5("terracotta, diamond, Eff V, Haste I", 1.25, 8.0, 1, Instant),
      eff5("packed mud, stone pickaxe, Eff V", 1.0, 4.0, 0, Instant),
      eff5("packed mud, wooden pickaxe, Eff V", 1.0, 2.0, 0, Ticks(2)),
      eff5("pumpkin, golden axe, Eff V", 1.0, 12.0, 0, Instant),
      plain("dirt, diamond shovel", 0.5, 8.0, Ticks(2)),
      Vector {
        efficiency: 3,
        ..plain("dirt, diamond shovel, Eff III", 0.5, 8.0, Instant)
      },
      plain("snow layer, stone shovel", 0.1, 4.0, Instant),
      plain("snow layer, wooden shovel", 0.1, 2.0, Ticks(2)),
      plain("leaves, iron hoe", 0.2, 6.0, Instant),
      plain("leaves, wooden hoe", 0.2, 2.0, Ticks(3)),
      plain("leaves, shears", 0.2, 15.0, Instant),
      plain("wool, shears", 0.8, 5.0, Ticks(5)),
      eff5("wool, shears, Eff V", 0.8, 5.0, 0, Instant),
      plain("cobweb, sword", 4.0, 15.0, Ticks(8)),
      plain("obsidian, diamond pickaxe", 50.0, 8.0, Ticks(188)),
      eff5("obsidian, diamond, Eff V, Haste II", 50.0, 8.0, 2, Ticks(32)),
      Vector {
        airborne: true,
        ..eff5("stone, Eff V, Haste II, airborne", 1.5, 8.0, 2, Ticks(5))
      },
      Vector {
        submerged: true,
        ..eff5("stone, Eff V, Haste II, submerged", 1.5, 8.0, 2, Ticks(5))
      },
      Vector {
        fatigue: 1,
        ..eff5("stone, Eff V, Haste II, Fatigue I", 1.5, 8.0, 2, Ticks(4))
      },
      Vector {
        fatigue: 3,
        ..plain("stone, diamond, Fatigue III", 1.5, 8.0, Ticks(2084))
      },
      Vector {
        fatigue: 3,
        submerged: true,
        airborne: true,
        ..plain("torch, Fatigue III, airborne, submerged", 0.0, 1.0, Instant)
      },
    ];
    for row in &rows {
      assert_eq!(run(row), row.want, "{}", row.name);
    }
  }

  #[test]
  fn r517_a_rate_of_one_on_paper_can_fall_short_in_32_bits() {
    use Outcome::{Instant, Ticks};
    // Section 8.5 of the block breaking spec: the test is made in 32
    // bits. Hardness 0.6 at speed 18 and hardness 0.3 at speed 9 give
    // 0.99999994, which is not instant; hardness 1 at speed 30 and
    // hardness 0.2 at speed 6 give exactly 1.
    let rows = [
      Vector {
        efficiency: 3,
        ..plain("gravel, diamond shovel, Eff III (T1)", 0.6, 8.0, Ticks(2))
      },
      plain("hardness 0.3 at speed 9", 0.3, 9.0, Ticks(2)),
      Vector {
        efficiency: 5,
        ..plain("hardness 1 at speed 30", 1.0, 4.0, Instant)
      },
      plain("hardness 0.2 at speed 6", 0.2, 6.0, Instant),
    ];
    for row in &rows {
      assert_eq!(run(row), row.want, "{}", row.name);
    }
  }

  #[test]
  fn r517_the_32_bit_sum_takes_one_tick_more_on_whole_tick_breaks() {
    use Outcome::Ticks;
    // Test T5 of the block breaking spec: stone by bare hand takes 151
    // ticks and a cactus (hardness 0.4, no tool needed) 13, where the
    // exact times are 150 and 12.
    let stone = Vector {
      correct: false,
      ..plain("stone by hand", 1.5, 1.0, Ticks(151))
    };
    let cactus = plain("cactus by hand", 0.4, 1.0, Ticks(13));
    assert_eq!(run(&stone), stone.want);
    assert_eq!(run(&cactus), cactus.want);
  }

  #[test]
  fn r517_no_crack_shows_below_a_tenth_then_ten_images() {
    // Section 7 rule 5: the stage is floor(progress * 10) - 1.
    let mut m = MiningState::new(origin(), Direction::Up);
    assert_eq!(m.crack_stage(), None, "no progress");
    m.progress = 0.09;
    assert_eq!(m.crack_stage(), None, "under a tenth");
    m.progress = 0.1;
    assert_eq!(m.crack_stage(), Some(0));
    m.progress = 0.55;
    assert_eq!(m.crack_stage(), Some(4));
    m.progress = 0.99;
    assert_eq!(m.crack_stage(), Some(8));
    m.progress = 1.0;
    assert_eq!(m.crack_stage(), Some(9));
    m.progress = 3.0;
    assert_eq!(m.crack_stage(), Some(9), "the last image is the limit");
  }

  #[test]
  fn hardness_minus_one_cannot_be_mined() {
    let rate = MiningState::tick_rate(bare_hand(), -1.0, 0, 0, false, false);
    assert_eq!(rate, None);
  }

  #[test]
  fn hardness_zero_is_instant_under_every_penalty() {
    // Section 8.2: no multiplier brings hardness 0 below an instant
    // break.
    let rate = MiningState::tick_rate(bare_hand(), 0.0, 0, 4, true, true);
    let rate = rate.expect("hardness 0 is minable");
    assert!(MiningState::is_instant(rate));
  }

  #[test]
  fn wrong_tool_divides_by_one_hundred() {
    let rate = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, false, false);
    let rate = rate.expect("hardness 1 is minable");
    assert!((rate - 0.01).abs() < 1e-6);
  }

  #[test]
  fn correct_tool_divides_by_thirty() {
    let speed = MiningSpeed {
      speed: 6.0,
      correct: true,
    };
    let rate = MiningState::tick_rate(speed, 3.0, 0, 0, false, false);
    let rate = rate.expect("hardness 3 is minable");
    assert!((rate - 6.0 / 3.0 / 30.0).abs() < 1e-6);
  }

  #[test]
  fn airborne_and_submerged_each_cut_the_speed_to_a_fifth() {
    let base = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, false, false);
    let both = MiningState::tick_rate(bare_hand(), 1.0, 0, 0, true, true);
    let base = base.expect("minable");
    let both = both.expect("minable");
    assert!((both - base / 25.0).abs() < 1e-6);
  }

  #[test]
  fn r517_fatigue_follows_the_table_and_stops_at_level_four() {
    // Section 5 step 4: 0.3, 0.09, 0.0027, and 0.00081 from level IV.
    let speed = MiningSpeed {
      speed: 1.0,
      correct: true,
    };
    let at = |level: u32| -> f32 {
      MiningState::tick_rate(speed, 1.0, 0, level, false, false)
        .expect("minable")
        * 30.0
    };
    assert!((at(1) - 0.3).abs() < 1e-7);
    assert!((at(2) - 0.09).abs() < 1e-7);
    assert!((at(3) - 0.0027).abs() < 1e-8);
    assert!((at(4) - 0.00081).abs() < 1e-9);
    assert_eq!(at(9), at(4), "level IV and above share one factor");
  }
}
