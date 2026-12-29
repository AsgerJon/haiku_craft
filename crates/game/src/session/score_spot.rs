//! ScoreSpot: where a sound of the score comes from and where its light
//! begins (docs/dragon_design.md, 10.3 and 10.6; R647).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The share of the way that a sound carries at which it is heard at the
/// farthest, so that no row of the score is lost to one who is far away
/// (APPROX, R647).
const HEARD: f64 = 0.75;

/// The clocks, the dread and the blast of a crystal are heard from below and
/// never fainter than from here, or nobody at the top is told to leave
/// (docs/dragon_design.md, 10.3; APPROX).
const FROM_THE_FLOOR: f64 = 40.0;

/// The same for the wreck, wherever he is.
const FROM_THE_WRECK: f64 = 45.0;

/// How far away her first growl is (docs/dragon_design.md, 10.6; APPROX).
const FROM_THE_NORTH: f64 = 180.0;

/// How far away the soft growl of one who waits sounds (APPROX, R647).
const SOFTLY: f64 = 150.0;

/// What belongs to a bar at the top of his picture is heard beside his ear
/// (APPROX, R647).
const BESIDE_HIM: f64 = 6.0;

/// The stone that falls beside the harbour is heard from here (APPROX,
/// R647).
const FROM_THE_VOID: f64 = 10.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// A place of the score. `Session::spot` knows where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScoreSpot {
  /// Her heart. A sound follows her head, and one that would be too faint
  /// comes from her side instead, from as far as it is heard well.
  Her,
  /// Her wings, which are not heard any more when she is too far away.
  Wings,
  /// Her side, from afar.
  Softly,
  /// Where that has happened which the act belongs to.
  There,
  /// The side of `There`, right beside him.
  Beside,
  /// The obsidian floor of the tower.
  Floor,
  /// Where the glass of the tower was.
  Crown,
  /// High up in the north.
  North,
  /// Where she blew up.
  Wreck,
  /// The ring of the wreck, where it is nearest to him.
  Rim,
  /// The ground under her.
  Plough,
  /// The bell of the harbour.
  Bell,
  /// The void beside the island of the harbour.
  Void,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ScoreSpot {
  /// The most blocks from his ear from which a sound is heard that carries
  /// `reach` blocks and comes from here. Is the place farther away, it comes
  /// from its side.
  pub(super) fn most(self, reach: f64) -> f64 {
    let heard = HEARD * reach;
    match self {
      ScoreSpot::Floor | ScoreSpot::Crown => heard.min(FROM_THE_FLOOR),
      ScoreSpot::Wreck | ScoreSpot::Rim => heard.min(FROM_THE_WRECK),
      ScoreSpot::North => heard.min(FROM_THE_NORTH),
      ScoreSpot::Softly => heard.min(SOFTLY),
      ScoreSpot::Beside => heard.min(BESIDE_HIM),
      ScoreSpot::Void => heard.min(FROM_THE_VOID),
      ScoreSpot::Her
      | ScoreSpot::Wings
      | ScoreSpot::There
      | ScoreSpot::Plough
      | ScoreSpot::Bell => heard,
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r647_a_place_is_heard_from_no_farther_than_the_design_says() {
    let from = |spot: ScoreSpot| spot.most(192.0);
    assert_eq!(from(ScoreSpot::Floor), 40.0);
    assert_eq!(from(ScoreSpot::Crown), 40.0);
    assert_eq!(from(ScoreSpot::Wreck), 45.0);
    assert_eq!(from(ScoreSpot::Her), 144.0);
    assert_eq!(ScoreSpot::North.most(256.0), 180.0);
    // A sound that does not carry that far comes nearer still.
    assert_eq!(ScoreSpot::Floor.most(16.0), 12.0);
    assert_eq!(ScoreSpot::Beside.most(16.0), 6.0);
  }
}
