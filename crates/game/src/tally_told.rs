//! TallyTold: what a gate before the challenge rooms is told in a tick
//! (docs/challenge_gates_design.md, 7; R697).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The rule by which a gate goes in a tick (R697). `Session::told` asks for
/// them in this order, and the first one that holds decides.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TallyTold {
  /// A fight runs in its arena: it is shut and barred, and nothing opens it.
  Barred,
  /// A body is in the opening, his, that of a creature or a thing: it comes
  /// open and never shuts on it.
  Held,
  /// He has won its arena and has not left it since: it opens and stays so.
  Won,
  /// A fight in its arena was lost less than `TALLY_LINGER` ticks ago: it is
  /// open.
  Lost,
  /// He is near: it opens, and shuts `TALLY_LINGER` ticks after the last
  /// call.
  Called,
  /// None of these: it shuts, or stays shut.
  Quiet,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TallyTold {
  /// Whether it is told so because of a fight. Then both gates of the arena
  /// move at once, and only the nearer one is heard.
  pub(crate) fn is_of_fight(self) -> bool {
    matches!(
      self,
      TallyTold::Barred | TallyTold::Won | TallyTold::Lost
    )
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------
