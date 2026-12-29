//! TallyMarks: what a part of a gate shows of the count, and where the
//! strokes stand (docs/challenge_gates_design.md, 3 and 5; R696).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// Which marks a part of a gate has on it. While the gate counts itself they
/// take light before all the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TallyMarks {
  /// None of them.
  Nothing,
  /// Upright strokes, or at least one.
  Strokes,
  /// The fifth stroke, which is the cut of gate 5.
  Cut,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyMarks {
  /// The marks on the part that the art calls `name`. The swords of gate 3
  /// are in its leaves and its bolt.
  pub(crate) fn on(name: &str) -> TallyMarks {
    match name {
      "stroke" | "leaf" | "bolt" => TallyMarks::Strokes,
      "slash" => TallyMarks::Cut,
      _ => TallyMarks::Nothing,
    }
  }
}

/// The middles of the upright strokes of gate `level`, from the left, in
/// texels from the left side of the opening. They are 18 apart. The cut of
/// gate 5 is not among them.
///
/// # Panics
///
/// When there is no gate `level`.
pub(crate) fn tally_strokes(level: u8) -> &'static [f64] {
  match level {
    1 => &[48.0],
    2 => &[39.0, 57.0],
    3 => &[30.0, 48.0, 66.0],
    4 | 5 => &[21.0, 39.0, 57.0, 75.0],
    _ => panic!("there is no gate with {level} marks"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r696_the_strokes_stand_18_texels_apart_round_the_middle() {
    for level in 1..=5 {
      let strokes = tally_strokes(level);
      let count = usize::from(level.min(4));
      assert_eq!(strokes.len(), count, "gate {level}");
      assert!(strokes.windows(2).all(|two| two[1] - two[0] == 18.0));
      let sum: f64 = strokes.iter().sum();
      assert_eq!(sum / count as f64, 48.0, "gate {level}");
    }
  }
}
