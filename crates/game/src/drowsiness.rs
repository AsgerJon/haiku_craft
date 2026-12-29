//! Drowsiness: how far a player has fallen asleep or is awake again, and
//! what the sleep leaves him of the picture and of the sounds
//! (docs/end_ship_design.md, 16.3; R604; docs/aether_design.md, 8.1; R618).
//!
//! The owner asked that who sails to the harbour "will awaken" in a bed, and
//! that each sleep in a bed leads into the dream. So nobody arrives awake:
//! his eyes fall shut aboard or in his bed, and open in the house of the
//! dream. The way home goes through the white in the same manner. Every
//! figure is a function of the ticks alone, and all of them are our own
//! (APPROX, R604, R618).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_gen::ShipRoute;
use haiku_player::BedView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The tick of a voyage at which he falls asleep at the latest, however
/// long her way is: with the 260 ticks that it takes these are four minutes
/// (APPROX, R604).
const LATEST: u32 = 4_540;

/// The ticks in which his eyes open after a trip of his first dream, the
/// way home from it included (APPROX, R604, R618).
const OPENS_FIRST: u32 = 100;

/// The ticks in which his eyes open after any later trip, so that a night
/// does not cost him more time than it needs (APPROX, R618).
const OPENS_LATER: u32 = 40;

/// The ticks in a bed of the land after which he sleeps deeply and the
/// picture is black: those of `Player::is_deeply_asleep` (L4121).
const DOZES: u32 = 100;

/// How dark the picture is and which share of the sounds is left as he
/// falls asleep, by the tick; straight lines lie between the rows (APPROX,
/// R604). The picture darkens, clears, and darkens again.
const TABLE: [(u32, f32, f32); 6] = [
  (0, 0.0, 1.0),
  (60, 0.4, 0.7),
  (100, 0.1, 0.7),
  (160, 0.7, 0.4),
  (190, 0.4, 0.4),
  (Drowsiness::FALLS, 1.0, 0.0),
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How far the sleep of a player is, with the ticks of each part that are
/// over (R604, R618). A save does not keep it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Drowsiness {
  /// He is awake.
  #[default]
  Awake,
  /// He lies in a bed of the land and knows the dream. These are his ticks
  /// in the bed (R618).
  Dozing(u32),
  /// His eyes fall shut aboard an End ship. He can still walk to a window.
  Falling(u32),
  /// He is on a trip into the dream or out of it, or about to set out, and
  /// sees nothing but the colour of the sleep.
  Black(u32),
  /// He sleeps on in the bed of the house in the dream, and the picture
  /// turns white (R618).
  Parting(u32),
  /// He has arrived, and his eyes open. The second number is the ticks that
  /// it takes them (`Drowsiness::opens`).
  Waking(u32, u32),
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Drowsiness {
  /// The ticks from the first heavy eyelid to the black.
  pub(crate) const FALLS: u32 = 260;

  /// The tick of the falling asleep at which a save begins.
  pub(crate) const SAVES_AT: u32 = 200;

  /// The ticks in which the picture turns white for one who sleeps on in
  /// the bed of the dream (APPROX, R618).
  pub(crate) const PARTS: u32 = 20;

  /// The tick of a voyage of `ticks` ticks from which on a player aboard
  /// falls asleep. On a way shorter than the sleep needs he is tired from
  /// the start.
  pub(crate) fn begins_at(ticks: u32) -> u32 {
    ticks.saturating_sub(ShipRoute::SLEEP_BEFORE_END).min(LATEST)
  }

  /// The ticks in which his eyes open after a trip that belongs to his
  /// `first` dream or to a later one (R618).
  pub(crate) fn opens(first: bool) -> u32 {
    if first {
      OPENS_FIRST
    } else {
      OPENS_LATER
    }
  }

  /// How much of the colour of the sleep lies over the picture, from 0,
  /// which is clear, to 1, which is nothing but that colour.
  pub(crate) fn dark(self) -> f32 {
    match self {
      Drowsiness::Awake => 0.0,
      // Until he lies on his back and has seen what is over him his eyes
      // are open (R685).
      Drowsiness::Dozing(tick) => BedView::shut(tick),
      Drowsiness::Falling(tick) => falling(tick).0,
      Drowsiness::Black(_) => 1.0,
      Drowsiness::Parting(tick) => part_of(tick, Drowsiness::PARTS),
      Drowsiness::Waking(tick, opens) => 1.0 - part_of(tick, opens),
    }
  }

  /// The share of its loudness that every sound has, from 0 to 1. Where he
  /// arrives it is whole at once, so that he hears the fire before he sees
  /// it.
  pub(crate) fn share(self) -> f32 {
    match self {
      Drowsiness::Awake | Drowsiness::Waking(..) => 1.0,
      Drowsiness::Dozing(tick) => 1.0 - part_of(tick, DOZES),
      Drowsiness::Falling(tick) => falling(tick).1,
      Drowsiness::Black(_) => 0.0,
      Drowsiness::Parting(tick) => 1.0 - part_of(tick, Drowsiness::PARTS),
    }
  }
}

/// The part of `ticks` ticks that is over at `tick`, from 0 to 1.
fn part_of(tick: u32, ticks: u32) -> f32 {
  (tick as f32 / ticks as f32).min(1.0)
}

/// How dark the picture is and which share of the sounds is left at `tick`
/// of the falling asleep: `TABLE`.
fn falling(tick: u32) -> (f32, f32) {
  // The first row is that of tick 0, so there is always one before.
  let after = TABLE.partition_point(|row| row.0 <= tick);
  let (from, dark, share) = TABLE[after - 1];
  let Some(&(to, next_dark, next_share)) = TABLE.get(after) else {
    return (dark, share);
  };
  let part = (tick - from) as f32 / (to - from) as f32;
  (
    dark + (next_dark - dark) * part,
    share + (next_share - share) * part,
  )
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Whether two shares are the same but for rounding.
  fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
  }

  #[test]
  fn r604_the_picture_darkens_clears_and_goes_black() {
    // The table of section 16.3 of the design, and places between its rows.
    for (tick, dark, share) in [
      (0, 0.0, 1.0),
      (30, 0.2, 0.85),
      (60, 0.4, 0.7),
      (80, 0.25, 0.7),
      (100, 0.1, 0.7),
      (130, 0.4, 0.55),
      (160, 0.7, 0.4),
      (190, 0.4, 0.4),
      (225, 0.7, 0.2),
      (260, 1.0, 0.0),
    ] {
      let now = Drowsiness::Falling(tick);
      assert!(near(now.dark(), dark), "dark at {tick}: {}", now.dark());
      assert!(near(now.share(), share), "share at {tick}: {}", now.share());
    }
    // No tick jumps, and nothing leaves 0 to 1.
    for tick in 1..=Drowsiness::FALLS {
      let was = Drowsiness::Falling(tick - 1);
      let now = Drowsiness::Falling(tick);
      assert!((now.dark() - was.dark()).abs() < 0.0101, "tick {tick}");
      assert!((now.share() - was.share()).abs() < 0.0101, "tick {tick}");
      assert!((0.0..=1.0).contains(&now.dark()), "tick {tick}");
      assert!((0.0..=1.0).contains(&now.share()), "tick {tick}");
    }
  }

  #[test]
  fn r604_the_black_is_silent_and_the_house_is_heard_before_it_is_seen() {
    let black = Drowsiness::Black(17);
    assert_eq!((black.dark(), black.share()), (1.0, 0.0));
    // Slowly after the first dream, and soon after any other.
    for (first, opens) in [(true, 100), (false, 40)] {
      assert_eq!(Drowsiness::opens(first), opens);
      let at = |tick: u32| Drowsiness::Waking(tick, opens);
      assert_eq!((at(0).dark(), at(0).share()), (1.0, 1.0));
      assert!(near(at(opens / 2).dark(), 0.5));
      assert_eq!(at(opens).dark(), 0.0);
    }
    let awake = Drowsiness::default();
    assert_eq!((awake.dark(), awake.share()), (0.0, 1.0));
  }

  #[test]
  fn r618_in_a_bed_it_is_dark_after_100_ticks_and_white_after_20() {
    // R685: he sees until he lies on his back and has looked up.
    for (tick, dark, share) in [
      (0, 0.0, 1.0),
      (20, 0.0, 0.8),
      (64, 0.0, 0.36),
      (100, 1.0, 0.0),
      (900, 1.0, 0.0),
    ] {
      let now = Drowsiness::Dozing(tick);
      assert!(near(now.dark(), dark), "dark at {tick}: {}", now.dark());
      assert!(near(now.share(), share), "share at {tick}: {}", now.share());
    }
    for (tick, white) in [(0, 0.0), (10, 0.5), (20, 1.0), (21, 1.0)] {
      let now = Drowsiness::Parting(tick);
      assert!(near(now.dark(), white), "white at {tick}: {}", now.dark());
      assert!(near(now.share(), 1.0 - white), "share at {tick}");
    }
  }

  #[test]
  fn r604_he_falls_asleep_before_the_harbour_is_in_sight() {
    // The usual way, the longest of the trial, a longer one, the shortest
    // of the trial, and one that no ship has.
    for (ticks, begins) in [
      (3_589, 2_339),
      (5_599, 4_349),
      (6_000, 4_540),
      (1_482, 232),
      (900, 0),
    ] {
      assert_eq!(Drowsiness::begins_at(ticks), begins, "{ticks}");
    }
  }
}
