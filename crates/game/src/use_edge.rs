//! UseEdge: how the use button stood since the last `USE` line (stage
//! 13).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// How the use button changed since the last `USE` line (stage 13).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UseEdge {
  /// The button went down since the last line.
  Press,
  /// The button came up since the last line.
  Release,
  /// The button kept its state since the last line, which is the case
  /// for a line that is due while the button stays held.
  Hold,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl UseEdge {
  /// The word that the `USE` line writes for this edge.
  pub fn name(self) -> &'static str {
    match self {
      UseEdge::Press => "press",
      UseEdge::Release => "release",
      UseEdge::Hold => "hold",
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
  fn each_edge_writes_its_word() {
    assert_eq!(UseEdge::Press.name(), "press");
    assert_eq!(UseEdge::Release.name(), "release");
    assert_eq!(UseEdge::Hold.name(), "hold");
  }
}
