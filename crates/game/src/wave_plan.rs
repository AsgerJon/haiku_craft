//! WavePlan: the rosters of one arena's waves, drawn within its budget
//! from the seed (stronghold design 9.1, 11.1, 11.2, 14.4; R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::Content;
use haiku_core::Rng;

use crate::defender_unit::DefenderUnit;
use crate::fight_strength::FightStrength;
use crate::fight_table::{FightTable, MAX_WAVE_UNITS, WAVES, WAVE_SHARE};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Salt of the roster draw (R534).
const ROSTER_SALT: u64 = 0x4657_5F52_4F53_5452;

/// The golden-ratio increment of the mixer.
const GOLDEN: u64 = 0x9E37_79B9_7F4A_7C15;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The waves of one fight: each wave is a list of defenders to summon
/// together, and the next wave comes when the last of the present one has
/// fallen (design 11.1).
///
/// The draw is a pure function of the world seed, the site, the level and
/// the arena, so the same world always gives the same waves (design
/// 14.4). First rank: 2 waves of the level's pool within 1 base; second
/// rank: 3 waves within 1.5 bases; champion arena: the champion of the
/// level as the first wave, then one escort wave of the pool within what
/// is left of 2.5 bases (design 9.1, 11.2). A wave takes creatures of the
/// pool at random while one still fits in its share, at most
/// `MAX_WAVE_UNITS`; what a wave leaves unspent passes to the next, and
/// the last wave takes what is left.
#[derive(Clone, Debug, PartialEq)]
pub struct WavePlan {
  /// The creatures of each wave, in the order they are summoned.
  pub waves: Vec<Vec<DefenderUnit>>,
  /// The budget of the arena.
  pub budget: f32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WavePlan {
  /// Draws the waves of the arena `arena` (0 first rank, 1 second rank, 2
  /// champion) of `level` at the site `site` of the world `seed`.
  ///
  /// Roster growth for further players (design 11.1) does not apply: the
  /// game has one player.
  ///
  /// # Panics
  ///
  /// When `level` is not 1 to 5, `arena` is not 0 to 2, or a champion
  /// leaves no room for an escort in its budget.
  pub fn draw(
    seed: i64,
    site: u32,
    level: u8,
    arena: u8,
    content: &Content,
  ) -> WavePlan {
    let budget = FightTable::budget(level, arena);
    let mut rng = Rng::new(mix(seed, site, level, arena));
    let pool = FightTable::pool(level);
    let cost = |u: &DefenderUnit| FightStrength::of(u, content);
    let mut waves = Vec::new();
    let mut spent = 0.0_f32;
    if arena == 2 {
      let champion = FightTable::champion(level).to_vec();
      spent += FightStrength::of_all(&champion, content);
      assert!(
        spent < budget,
        "the champion of level {level} costs {spent} of {budget}"
      );
      waves.push(champion);
      let (escort, _) = fill(pool, budget - spent, &cost, &mut rng);
      assert!(
        !escort.is_empty(),
        "no escort of level {level} fits in {} left of {budget}",
        budget - spent
      );
      waves.push(escort);
    } else {
      let shares = WAVE_SHARE[usize::from(arena)];
      debug_assert_eq!(shares.len(), WAVES[usize::from(arena)]);
      let mut allowed = 0.0_f32;
      for (i, share) in shares.iter().enumerate() {
        allowed += share * budget;
        let last = i + 1 == shares.len();
        let room = if last { budget - spent } else { allowed - spent };
        let (wave, cost_of) = fill(pool, room, &cost, &mut rng);
        assert!(
          !wave.is_empty(),
          "no creature of level {level} fits in wave {i} of arena {arena}"
        );
        spent += cost_of;
        waves.push(wave);
      }
    }
    WavePlan { waves, budget }
  }

  /// The strength of the whole roster.
  pub fn strength(&self, content: &Content) -> f32 {
    self
      .waves
      .iter()
      .map(|w| FightStrength::of_all(w, content))
      .sum()
  }

  /// The number of creatures in all waves.
  pub fn creatures(&self) -> usize {
    self.waves.iter().map(Vec::len).sum()
  }
}

/// One wave of the pool within `room`: creatures drawn at random while
/// one still fits, at most `MAX_WAVE_UNITS`. Returns the wave and what it
/// cost.
fn fill(
  pool: &[DefenderUnit],
  room: f32,
  cost: &dyn Fn(&DefenderUnit) -> f32,
  rng: &mut Rng,
) -> (Vec<DefenderUnit>, f32) {
  let mut wave = Vec::new();
  let mut left = room;
  while wave.len() < MAX_WAVE_UNITS {
    let fits: Vec<&DefenderUnit> =
      pool.iter().filter(|u| cost(u) <= left).collect();
    if fits.is_empty() {
      break;
    }
    let pick = *fits[rng.below(fits.len() as u32) as usize];
    left -= cost(&pick);
    wave.push(pick);
  }
  (wave, room - left)
}

/// The seed of a draw: a hash of the world seed, the site, the level and
/// the arena.
fn mix(seed: i64, site: u32, level: u8, arena: u8) -> u64 {
  let mut h = split(seed as u64 ^ ROSTER_SALT);
  for part in [u64::from(site), u64::from(level), u64::from(arena)] {
    h = split(h ^ part.wrapping_add(GOLDEN));
  }
  h
}

/// One round of the splitmix64 finaliser.
fn split(x: u64) -> u64 {
  let mut z = x.wrapping_add(GOLDEN);
  z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
  z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
  z ^ (z >> 31)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::MobKind;

  use super::*;

  /// How many of the draws below fell short of the budget by more than
  /// the smallest creature of the level.
  const SEEDS: i64 = 40;

  #[test]
  fn r534_every_roster_stays_within_its_budget_and_nearly_fills_it() {
    let c = Content::get();
    for level in 1..=5_u8 {
      let smallest = FightTable::pool(level)
        .iter()
        .map(|u| FightStrength::of(u, c))
        .fold(f32::MAX, f32::min);
      for arena in 0..3_u8 {
        for seed in 0..SEEDS {
          let plan = WavePlan::draw(seed, 7, level, arena, c);
          let spent = plan.strength(c);
          let budget = FightTable::budget(level, arena);
          assert_eq!(plan.budget, budget);
          assert!(
            spent <= budget + 1e-3,
            "L{level} A{arena} seed {seed}: {spent} over {budget}"
          );
          assert!(
            plan
              .waves
              .iter()
              .all(|w| !w.is_empty() && w.len() <= MAX_WAVE_UNITS),
            "L{level} A{arena} seed {seed}"
          );
          // The wave cap can leave more unspent than one creature.
          let capped = plan.waves.iter().any(|w| w.len() == MAX_WAVE_UNITS);
          assert!(
            capped || budget - spent < smallest + 1e-3,
            "L{level} A{arena} seed {seed}: {spent} of {budget}, \
smallest {smallest}"
          );
        }
      }
    }
  }

  #[test]
  fn r534_the_waves_follow_table_9_1_and_the_champion_comes_first() {
    let c = Content::get();
    for level in 1..=5_u8 {
      for seed in 0..SEEDS {
        assert_eq!(WavePlan::draw(seed, 3, level, 0, c).waves.len(), 2);
        assert_eq!(WavePlan::draw(seed, 3, level, 1, c).waves.len(), 3);
        let champion = WavePlan::draw(seed, 3, level, 2, c);
        assert_eq!(champion.waves.len(), 2);
        assert_eq!(champion.waves[0], FightTable::champion(level));
      }
    }
    // Level 5's champion is a pack of wither skeletons, level 1's a zombie.
    let five = WavePlan::draw(1, 1, 5, 2, c);
    assert!(five.waves[0]
      .iter()
      .all(|u| u.kind == MobKind::WitherSkeleton));
    assert!(five.waves[0].len() >= 2);
  }

  #[test]
  fn r534_the_same_world_gives_the_same_waves_and_others_differ() {
    let c = Content::get();
    let a = WavePlan::draw(11, 5, 3, 1, c);
    assert_eq!(a, WavePlan::draw(11, 5, 3, 1, c));
    let mut differ = 0;
    for seed in 0..SEEDS {
      if WavePlan::draw(seed, 5, 3, 1, c) != a {
        differ += 1;
      }
    }
    assert!(differ > 20, "other seeds gave {differ} other rosters");
    assert_ne!(WavePlan::draw(11, 6, 3, 1, c), a, "another site");
  }

  #[test]
  fn r534_deeper_levels_field_more_creatures_and_more_strength() {
    let c = Content::get();
    let mean = |level: u8, arena: u8| -> (f32, f32) {
      let mut n = 0.0;
      let mut s = 0.0;
      for seed in 0..SEEDS {
        let plan = WavePlan::draw(seed, 2, level, arena, c);
        n += plan.creatures() as f32;
        s += plan.strength(c);
      }
      (n / SEEDS as f32, s / SEEDS as f32)
    };
    for arena in 0..3_u8 {
      let (n1, s1) = mean(1, arena);
      let (n5, s5) = mean(5, arena);
      println!(
        "r534 arena {arena}: level 1 {n1:.1} of {s1:.1}; \
level 5 {n5:.1} of {s5:.1}"
      );
      assert!(s5 > 5.0 * s1, "arena {arena}: {s5} vs {s1}");
      assert!(n5 > n1, "arena {arena}: {n5} vs {n1}");
    }
  }
}
