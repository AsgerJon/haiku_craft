//! ArenaTheme: the materials of the five arena themes (design 9.2,
//! 14.1; R541).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BlockKind, RockKind, WoodType};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The number of themes: one for each level (design 9.2).
pub(crate) const THEMES: u8 = 5;

/// The number of tones of a theme: structure, variation and vault.
pub(crate) const TONES: u8 = 3;

/// The materials, one row for each theme and three tones in a row: 0
/// structure (cover, kerbs), 1 variation (ledges, islands), 2 vault
/// (the stepped ceiling and the tall accents).
///
/// APPROX: the design names a look for each level ("a walled courtyard
/// under a dark vault", "a cave of pillars and ledges", "a hall with
/// barricades", "a flooded arena with islands", "a hot hall crossed by
/// channels of lava") and no material. These are the choices, in one
/// table, all blocks the game has: cobblestone and a black vault for the
/// Night, deepslate, tuff and dripstone for the Depths, spruce and dark
/// oak planks for the Raid, prismarine for the Deep, nether bricks and
/// blackstone for the Fire.
const MATERIALS: [[BlockKind; 3]; 5] = [
  [
    BlockKind::Rock(RockKind::Cobblestone),
    BlockKind::Rock(RockKind::MossyCobblestone),
    BlockKind::Rock(RockKind::PolishedBlackstone),
  ],
  [
    BlockKind::Rock(RockKind::CobbledDeepslate),
    BlockKind::Rock(RockKind::Tuff),
    BlockKind::Rock(RockKind::DripstoneBlock),
  ],
  [
    BlockKind::Planks(WoodType::Spruce),
    BlockKind::Planks(WoodType::DarkOak),
    BlockKind::Planks(WoodType::DarkOak),
  ],
  [
    BlockKind::Rock(RockKind::PrismarineBricks),
    BlockKind::Rock(RockKind::Prismarine),
    BlockKind::Rock(RockKind::DarkPrismarine),
  ],
  [
    BlockKind::Rock(RockKind::NetherBricks),
    BlockKind::Rock(RockKind::RedNetherBricks),
    BlockKind::Rock(RockKind::PolishedBlackstoneBricks),
  ],
];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The table of the arena themes (R541). It holds no state.
pub(crate) struct ArenaTheme;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl ArenaTheme {
  /// The block of `tone` in the theme `theme`, 1 to 5 (the level
  /// number).
  ///
  /// # Panics
  ///
  /// When the theme or the tone is out of range.
  pub(crate) fn kind(theme: u8, tone: u8) -> BlockKind {
    assert!(
      (1..=THEMES).contains(&theme) && tone < TONES,
      "no material for theme {theme} tone {tone}"
    );
    MATERIALS[usize::from(theme - 1)][usize::from(tone)]
  }

  /// Every block the themes use, for the writer's table.
  pub(crate) fn all() -> impl Iterator<Item = (u8, u8, BlockKind)> {
    (1..=THEMES).flat_map(|theme| {
      (0..TONES)
        .map(move |tone| (theme, tone, ArenaTheme::kind(theme, tone)))
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::{ArenaTheme, THEMES, TONES};

  #[test]
  fn r541_every_theme_has_three_tones_and_no_theme_repeats_a_block() {
    let all: Vec<_> = ArenaTheme::all().collect();
    assert_eq!(all.len(), usize::from(THEMES) * usize::from(TONES));
    for (i, a) in all.iter().enumerate() {
      for b in &all[i + 1..] {
        if a.0 != b.0 {
          assert_ne!(a.2, b.2, "themes {} and {} share a block", a.0, b.0);
        }
      }
    }
  }

  #[test]
  #[should_panic(expected = "no material")]
  fn r541_a_theme_out_of_range_is_refused() {
    ArenaTheme::kind(6, 0);
  }
}
