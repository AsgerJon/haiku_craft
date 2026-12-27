//! Vertical: where the floor of a structure footprint sits (Spec 3.1.4).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The lowest floor of an underground structure, in blocks (R351).
///
/// APPROX: the spec gives the underground step (L1052) but no height for
/// it in 3.1, so this range is ours. The unit that builds each type
/// replaces it with the spec's height for that type.
pub(crate) const UNDERGROUND_LOW: i32 = -48;

/// The first floor above the underground range, in blocks (R351).
///
/// APPROX, as for `UNDERGROUND_LOW`. Floors are drawn below this value.
pub(crate) const UNDERGROUND_HIGH: i32 = 16;

/// The lowest floor of a Stronghold, in blocks (R355).
///
/// APPROX: the spec starts the labyrinth at Y 64 and never takes it below
/// Y 10 [L1344]. It gives no height for the stairs that step it down, so
/// the floor is drawn from this band instead, and Bury covers it.
pub(crate) const STRONGHOLD_LOW: i32 = 10;

/// The first floor above the Stronghold band, in blocks (R355).
///
/// APPROX, as for `STRONGHOLD_LOW`. Floors are drawn below this value.
pub(crate) const STRONGHOLD_HIGH: i32 = 41;

// The Stronghold band needs a positive span, or every draw panics. This is
// checked at build time, so an edit to the band fails the build instead.
const _: () = assert!(STRONGHOLD_HIGH > STRONGHOLD_LOW);

/// How far under the raw ground a buried floor sits, in blocks (R352).
///
/// APPROX: the spec says the Buried Treasure chest is buried under beach
/// sand [L1377] but gives no depth, so one block under the top of the
/// ground is ours.
pub(crate) const BURIAL_DEPTH: i32 = 1;

/// The lowest floor of a Nether structure, in blocks (R356).
///
/// The lava sea is at layer 32 [L910], so a Nether floor starts at it.
/// APPROX: the spec gives the Nether's height but no floor for the
/// fortress or the Nether portal (L1340, L1392), so the band up to
/// `NETHER_HIGH` is ours.
pub(crate) const NETHER_LOW: i32 = 32;

/// The first floor above the Nether band, in blocks (R356).
///
/// APPROX, as for `NETHER_LOW`. Floors are drawn below this value.
pub(crate) const NETHER_HIGH: i32 = 120;

/// The lowest floor of a Nether Fossil, in blocks (R356).
///
/// Spec 3.18 (L1414) draws the height from Y 32 up to 2 blocks below the
/// ceiling. The Nether height is 128 [L910], so the top draw is 126.
pub(crate) const FOSSIL_LOW: i32 = 32;

/// The first floor above the Nether Fossil band, in blocks (R356).
///
/// Exclusive: the highest floor drawn is 126, which is 2 below the ceiling
/// of height 128 (L910, L1414). A fossil reaches up to 6 blocks over its
/// floor; the writer leaves out what would lie in the bedrock of the roof
/// or above it (R572).
pub(crate) const FOSSIL_HIGH: i32 = 127;

/// The floor of every Bastion Remnant, in absolute blocks (R356).
///
/// Spec 3.10 starts a Bastion at absolute Y 33 [L1075].
pub(crate) const BASTION_FLOOR: i32 = 33;

/// The floor of every Ancient City, in absolute blocks (R358).
///
/// Spec 3.7 starts an Ancient City at absolute Y minus 27 [L1075].
pub(crate) const ANCIENT_CITY_FLOOR: i32 = -27;

/// The lowest floor of a Trial Chamber, in absolute blocks (R358).
///
/// Spec 3.8 picks the start height uniformly from Y minus 40 to Y minus 20,
/// inclusive [L1075].
pub(crate) const TRIAL_LOW: i32 = -40;

/// The floor above the highest Trial Chamber floor, exclusive (R358).
///
/// The highest floor is -20, so the exclusive bound is -19 (L1075).
pub(crate) const TRIAL_HIGH: i32 = -19;

// The Nether bands need positive spans, as the Stronghold band does.
const _: () = assert!(NETHER_HIGH > NETHER_LOW);
const _: () = assert!(FOSSIL_HIGH > FOSSIL_LOW);
const _: () = assert!(TRIAL_HIGH > TRIAL_LOW);

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How a footprint's floor is placed (Spec 3.1.4, L1048 to L1054).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Vertical {
  /// The floor sits on the raw ground at the footprint's middle column.
  ///
  /// APPROX: the spec places surface structures on the surface (L1053) but
  /// gives no height rule, so the raw ground is ours (R351).
  Surface,
  /// The floor is drawn from the underground range (L1052, APPROX).
  Underground,
  /// The floor sits `BURIAL_DEPTH` blocks under the raw ground (R352).
  Buried,
  /// The floor sits `depth` blocks under the raw ground (R358). Spec 3.9
  /// starts Trail Ruins 15 blocks below the surface (L1319).
  BelowSurface(i32),
  /// The floor is drawn from the Stronghold band, `STRONGHOLD_LOW` up to
  /// `STRONGHOLD_HIGH`, exclusive (Spec 3.12, L1344, R355).
  Stronghold,
  /// The floor is the absolute height given, in blocks (R356).
  ///
  /// Spec 3.10 starts a Bastion Remnant at absolute Y 33 [L1075], so the
  /// floor ignores the raw ground.
  Absolute(i32),
  /// The floor is drawn uniformly from `low` up to `high`, exclusive
  /// (R356). The Nether and the Nether Fossil take their bands from this.
  Between(i32, i32),
  /// The floor sits on the raw ground, or is drawn from the underground
  /// range, by an even coin (R356).
  ///
  /// The spec names the two as equal shares (L1392 to L1400, "underground
  /// (half) or on land surface (half)"), so the coin is the spec's.
  SurfaceOrUnderground,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Vertical {
  /// The floor y of a footprint with `ground` under its middle column.
  ///
  /// Surface floors take `ground`. Buried floors take `ground` less
  /// `BURIAL_DEPTH`. Underground floors take one draw from `rng`, from
  /// `UNDERGROUND_LOW` up to `UNDERGROUND_HIGH`, exclusive.
  ///
  /// # Panics
  ///
  /// Never for the constants above, which give a positive span.
  pub(crate) fn floor(self, rng: &mut Rng, ground: i32) -> i32 {
    match self {
      Vertical::Surface => ground,
      Vertical::Buried => ground - BURIAL_DEPTH,
      Vertical::BelowSurface(depth) => ground - depth,
      Vertical::Underground => band(rng, UNDERGROUND_LOW, UNDERGROUND_HIGH),
      Vertical::Stronghold => band(rng, STRONGHOLD_LOW, STRONGHOLD_HIGH),
      Vertical::Absolute(y) => y,
      Vertical::Between(low, high) => band(rng, low, high),
      Vertical::SurfaceOrUnderground => {
        if rng.chance(0.5) {
          ground
        } else {
          band(rng, UNDERGROUND_LOW, UNDERGROUND_HIGH)
        }
      }
    }
  }

  /// Whether the floor reads the raw ground (R356).
  ///
  /// The start stage reads the ground only for these kinds, so a Nether
  /// structure never reaches the overworld ground.
  pub(crate) const fn needs_ground(self) -> bool {
    matches!(
      self,
      Vertical::Surface
        | Vertical::Buried
        | Vertical::BelowSurface(_)
        | Vertical::SurfaceOrUnderground
    )
  }
}

/// One draw of a floor from `low` up to `high`, exclusive (R355).
///
/// # Panics
///
/// When `high` is not above `low`.
fn band(rng: &mut Rng, low: i32, high: i32) -> i32 {
  let span =
    u32::try_from(high - low).expect("a floor band has a positive span");
  let draw = i32::try_from(rng.below(span))
    .expect("a draw below the span fits in i32");
  low + draw
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{
    Vertical, BASTION_FLOOR, BURIAL_DEPTH, FOSSIL_HIGH, FOSSIL_LOW,
    NETHER_HIGH, NETHER_LOW, STRONGHOLD_HIGH, STRONGHOLD_LOW,
    UNDERGROUND_HIGH, UNDERGROUND_LOW,
  };
  use haiku_core::Rng;

  #[test]
  fn r351_a_surface_floor_takes_the_ground() {
    let mut rng = Rng::new(1);
    assert_eq!(Vertical::Surface.floor(&mut rng, 70), 70);
  }

  #[test]
  fn r352_a_buried_floor_sits_one_block_under_the_ground() {
    let mut rng = Rng::new(1);
    assert_eq!(Vertical::Buried.floor(&mut rng, 70), 70 - BURIAL_DEPTH);
    assert_eq!(BURIAL_DEPTH, 1);
  }

  #[test]
  fn r351_an_underground_floor_stays_in_its_range() {
    let mut rng = Rng::new(1);
    for _ in 0..2_000 {
      let y = Vertical::Underground.floor(&mut rng, 70);
      assert!((UNDERGROUND_LOW..UNDERGROUND_HIGH).contains(&y), "y {y}");
    }
  }

  #[test]
  fn r355_a_stronghold_floor_stays_in_its_band() {
    let mut rng = Rng::new(5);
    let mut seen_low = false;
    let mut seen_high = false;
    for _ in 0..4_000 {
      let y = Vertical::Stronghold.floor(&mut rng, 70);
      assert!((STRONGHOLD_LOW..STRONGHOLD_HIGH).contains(&y), "y {y}");
      seen_low |= y < STRONGHOLD_LOW + 3;
      seen_high |= y >= STRONGHOLD_HIGH - 3;
    }
    assert!(seen_low && seen_high, "the draws do not spread the band");
  }

  #[test]
  fn r355_a_stronghold_floor_is_not_below_y_ten() {
    assert_eq!(STRONGHOLD_LOW, 10, "L1344 keeps the labyrinth at Y 10");
  }

  #[test]
  fn r356_an_absolute_floor_is_the_given_height() {
    let mut rng = Rng::new(1);
    assert_eq!(Vertical::Absolute(BASTION_FLOOR).floor(&mut rng, 70), 33);
    assert_eq!(Vertical::Absolute(BASTION_FLOOR).floor(&mut rng, -5), 33);
  }

  #[test]
  fn r356_a_nether_floor_stays_in_its_band() {
    let mut rng = Rng::new(3);
    let band = Vertical::Between(NETHER_LOW, NETHER_HIGH);
    for _ in 0..2_000 {
      let y = band.floor(&mut rng, 70);
      assert!((NETHER_LOW..NETHER_HIGH).contains(&y), "y {y}");
    }
  }

  #[test]
  fn r356_a_fossil_floor_tops_out_two_below_the_ceiling() {
    let mut rng = Rng::new(4);
    let band = Vertical::Between(FOSSIL_LOW, FOSSIL_HIGH);
    let mut top = i32::MIN;
    for _ in 0..8_000 {
      top = top.max(band.floor(&mut rng, 70));
    }
    assert_eq!(FOSSIL_HIGH - 1, 126, "the ceiling 128 less 2 (L910, L1414)");
    assert!((120..=126).contains(&top), "top draw {top}");
  }

  #[test]
  fn r356_a_coin_floor_takes_the_ground_or_the_underground() {
    let mut rng = Rng::new(5);
    let mut on_ground = false;
    let mut under = false;
    for _ in 0..400 {
      let y = Vertical::SurfaceOrUnderground.floor(&mut rng, 70);
      if y == 70 {
        on_ground = true;
      } else {
        assert!((UNDERGROUND_LOW..UNDERGROUND_HIGH).contains(&y), "y {y}");
        under = true;
      }
    }
    assert!(on_ground && under, "both shares must appear");
  }

  #[test]
  fn r358_a_below_surface_floor_sits_its_depth_under_the_ground() {
    let mut rng = Rng::new(1);
    assert_eq!(Vertical::BelowSurface(15).floor(&mut rng, 70), 55);
    assert!(Vertical::BelowSurface(15).needs_ground());
  }

  #[test]
  fn r356_only_the_ground_rules_read_the_ground() {
    assert!(Vertical::Surface.needs_ground());
    assert!(Vertical::Buried.needs_ground());
    assert!(Vertical::SurfaceOrUnderground.needs_ground());
    assert!(!Vertical::Absolute(BASTION_FLOOR).needs_ground());
    assert!(!Vertical::Between(NETHER_LOW, NETHER_HIGH).needs_ground());
    assert!(!Vertical::Underground.needs_ground());
  }
}
