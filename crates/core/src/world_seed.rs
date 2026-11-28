//! WorldSeed: the world seed and text parsing (1.10.1).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// FNV-1a 64 offset basis, the start of the text seed hash.
///
/// Spec 1.10.1 accepts any text as a seed but names no hash, so the
/// hash is our own (the APPROX rule, architecture section 1): FNV-1a
/// 64, the hash architecture section 7 uses for checksums.
const FNV_OFFSET: u64 = 0xCBF2_9CE4_8422_2325;

/// FNV-1a 64 prime, multiplied in after each byte.
///
/// The value is the FNV-1a 64 prime; the hash is our own choice (the
/// APPROX rule, architecture section 1), the FNV-1a 64 of section 7.
const FNV_PRIME: u64 = 0x0000_0100_0000_01B3;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The seed that determines terrain and biome layout (Spec 1.10.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldSeed(pub i64);

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl WorldSeed {
  /// The seed typed on the creation screen, or None when it is blank.
  ///
  /// Spec 1.10.1: the seed is any text or number, and a blank seed
  /// means a random one, which the caller chooses. Surrounding
  /// whitespace is ignored. Text that reads as an `i64` (an optional
  /// sign and digits) is that number; any other text is hashed
  /// with FNV-1a 64 over its UTF-8 bytes (our own hash, APPROX).
  pub fn from_text(text: &str) -> Option<WorldSeed> {
    let text = text.trim();
    if text.is_empty() {
      return None;
    }
    match text.parse::<i64>() {
      Ok(number) => Some(WorldSeed(number)),
      Err(_) => Some(WorldSeed(fnv1a(text.as_bytes()) as i64)),
    }
  }
}

/// The FNV-1a 64 hash of `bytes`.
fn fnv1a(bytes: &[u8]) -> u64 {
  bytes.iter().fold(FNV_OFFSET, |h, &b| {
    (h ^ u64::from(b)).wrapping_mul(FNV_PRIME)
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn spec_1_10_1_blank_seed_means_random() {
    assert_eq!(WorldSeed::from_text(""), None);
    assert_eq!(WorldSeed::from_text("   \t"), None);
  }

  #[test]
  fn spec_1_10_1_number_text_is_the_seed() {
    assert_eq!(WorldSeed::from_text("12345"), Some(WorldSeed(12_345)));
    assert_eq!(WorldSeed::from_text("-7"), Some(WorldSeed(-7)));
    assert_eq!(WorldSeed::from_text(" 42 "), Some(WorldSeed(42)));
    assert_eq!(
      WorldSeed::from_text("9223372036854775807"),
      Some(WorldSeed(i64::MAX))
    );
    assert_eq!(
      WorldSeed::from_text("-9223372036854775808"),
      Some(WorldSeed(i64::MIN))
    );
  }

  #[test]
  fn spec_1_10_1_any_text_gives_a_stable_seed() {
    let a = WorldSeed::from_text("Haiku").expect("text is not blank");
    assert_eq!(WorldSeed::from_text("Haiku"), Some(a));
    assert_ne!(WorldSeed::from_text("haiku"), Some(a));
    assert_eq!(WorldSeed::from_text("  Haiku "), Some(a));
    let too_big = WorldSeed::from_text("9223372036854775808");
    assert_eq!(
      too_big,
      Some(WorldSeed(fnv1a(b"9223372036854775808") as i64))
    );
  }

  #[test]
  fn fnv1a_matches_the_reference_vector() {
    assert_eq!(fnv1a(b""), FNV_OFFSET);
    assert_eq!(fnv1a(b"a"), 0xAF63_DC4C_8601_EC8C);
  }
}
