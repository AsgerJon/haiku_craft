//! TrimPattern: the 18 armour trim patterns (Spec 6.7.3; R566).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One armour trim pattern (elytra spec, Armor trims: "Patterns | 18";
/// description 6.7.3, L2623; R566). Each pattern has its own smithing
/// template item, `ItemKind::TrimTemplate`. None is a decal.
///
/// The members stand in the order of the elytra spec, which is also the
/// order of `ALL`. The place of a member in `ALL` is its disk code, so a
/// new pattern goes at the end and no member ever moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrimPattern {
  /// Bolt.
  Bolt,
  /// Coast.
  Coast,
  /// Dune.
  Dune,
  /// Eye.
  Eye,
  /// Flow.
  Flow,
  /// Host.
  Host,
  /// Raiser.
  Raiser,
  /// Rib.
  Rib,
  /// Sentry.
  Sentry,
  /// Shaper.
  Shaper,
  /// Silence.
  Silence,
  /// Snout.
  Snout,
  /// Spire.
  Spire,
  /// Tide.
  Tide,
  /// Vex.
  Vex,
  /// Ward.
  Ward,
  /// Wayfinder.
  Wayfinder,
  /// Wild.
  Wild,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl TrimPattern {
  /// Every pattern, in declaration order. The index is the disk code.
  pub const ALL: [TrimPattern; 18] = [
    TrimPattern::Bolt,
    TrimPattern::Coast,
    TrimPattern::Dune,
    TrimPattern::Eye,
    TrimPattern::Flow,
    TrimPattern::Host,
    TrimPattern::Raiser,
    TrimPattern::Rib,
    TrimPattern::Sentry,
    TrimPattern::Shaper,
    TrimPattern::Silence,
    TrimPattern::Snout,
    TrimPattern::Spire,
    TrimPattern::Tide,
    TrimPattern::Vex,
    TrimPattern::Ward,
    TrimPattern::Wayfinder,
    TrimPattern::Wild,
  ];

  /// The lower-case id of the pattern, as the file names of its pictures
  /// use it (elytra spec: `trims/entity/humanoid/<pattern>`).
  pub fn name(self) -> &'static str {
    match self {
      TrimPattern::Bolt => "bolt",
      TrimPattern::Coast => "coast",
      TrimPattern::Dune => "dune",
      TrimPattern::Eye => "eye",
      TrimPattern::Flow => "flow",
      TrimPattern::Host => "host",
      TrimPattern::Raiser => "raiser",
      TrimPattern::Rib => "rib",
      TrimPattern::Sentry => "sentry",
      TrimPattern::Shaper => "shaper",
      TrimPattern::Silence => "silence",
      TrimPattern::Snout => "snout",
      TrimPattern::Spire => "spire",
      TrimPattern::Tide => "tide",
      TrimPattern::Vex => "vex",
      TrimPattern::Ward => "ward",
      TrimPattern::Wayfinder => "wayfinder",
      TrimPattern::Wild => "wild",
    }
  }

  /// The disk code of the pattern: its index in `ALL` (R566).
  ///
  /// # Panics
  ///
  /// When `ALL` does not list the pattern, which cannot happen.
  pub fn code(self) -> u8 {
    let index = TrimPattern::ALL
      .iter()
      .position(|p| *p == self)
      .expect("every trim pattern is listed in ALL");
    u8::try_from(index).expect("18 patterns fit a u8")
  }

  /// The pattern of a disk code, or None when no pattern has the code.
  pub fn from_code(code: u8) -> Option<TrimPattern> {
    TrimPattern::ALL.get(usize::from(code)).copied()
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::HashSet;

  #[test]
  fn r566_there_are_18_patterns_with_their_own_names() {
    assert_eq!(TrimPattern::ALL.len(), 18, "elytra spec: 18 patterns");
    let names: HashSet<&str> =
      TrimPattern::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(names.len(), 18, "no two patterns share a name");
    let listed: Vec<&str> =
      TrimPattern::ALL.iter().map(|p| p.name()).collect();
    assert_eq!(
      listed,
      [
        "bolt",
        "coast",
        "dune",
        "eye",
        "flow",
        "host",
        "raiser",
        "rib",
        "sentry",
        "shaper",
        "silence",
        "snout",
        "spire",
        "tide",
        "vex",
        "ward",
        "wayfinder",
        "wild",
      ],
      "the order of the elytra spec"
    );
  }

  #[test]
  fn r566_a_pattern_code_is_its_place_and_reads_back() {
    for (i, pattern) in TrimPattern::ALL.into_iter().enumerate() {
      assert_eq!(usize::from(pattern.code()), i, "{pattern:?}");
      assert_eq!(TrimPattern::from_code(pattern.code()), Some(pattern));
    }
    assert_eq!(TrimPattern::Bolt.code(), 0);
    assert_eq!(TrimPattern::Wild.code(), 17);
    assert_eq!(TrimPattern::from_code(18), None, "no nineteenth pattern");
  }
}
