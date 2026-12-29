//! Fight: the running state of one stronghold encounter (stronghold
//! design 11.1, R534).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::Rng;
use haiku_gen::CellBox;

use crate::fight_table::{FightTable, Waves};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// One encounter that is running (design 11.1; R534): which arena, its
/// waves, how far it has come, and the stream that places its creatures.
///
/// The session holds at most one: the game has one player, and a fight
/// runs only while he is in its arena. It is runtime state: a save and a
/// reload in the middle of a fight is a loss on load (APPROX), so
/// nothing of it is written.
#[derive(Clone, Debug)]
pub struct Fight {
  /// The stronghold site index, 0 to 127.
  pub site: u32,
  /// The level number, 1 to 5.
  pub level: u8,
  /// The arena: 0 first rank, 1 second rank, 2 champion.
  pub arena: u8,
  /// The inside of the arena, which the defenders are held to.
  pub home: CellBox,
  /// The cell row the defenders stand on: the feet level of the arena.
  pub floor: i32,
  /// The waves that this arena holds (R670).
  pub waves: Waves,
  /// The index of the wave that was summoned last, from 0.
  pub wave: usize,
  /// The defenders that have fallen so far, as reported by events.
  pub fallen: u32,
  /// The defenders summoned so far, all waves.
  pub summoned: u32,
  /// The stream that picks the places of the creatures.
  pub rng: Rng,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Fight {
  /// A fight of `(site, level, arena)` in the arena box `home`, standing
  /// on `floor`, with the waves that `FightTable` has for it, whose first
  /// has not been summoned yet (`wave` is 0 and `summoned` 0); `rng` places
  /// the creatures.
  ///
  /// # Panics
  ///
  /// When the table has no such level or arena.
  pub fn new(
    (site, level, arena): (u32, u8, u8),
    home: CellBox,
    floor: i32,
    rng: Rng,
  ) -> Fight {
    Fight {
      site,
      level,
      arena,
      home,
      floor,
      waves: FightTable::waves(level, arena),
      wave: 0,
      fallen: 0,
      summoned: 0,
      rng,
    }
  }

  /// The key of the fight: site, level and arena, as a defender's mark
  /// carries it.
  pub fn key(&self) -> (u32, u8, u8) {
    (self.site, self.level, self.arena)
  }

  /// Whether the present wave is the last of this arena.
  pub fn is_last_wave(&self) -> bool {
    self.wave + 1 >= self.waves.len()
  }

  /// What the chat calls the present wave (R670).
  pub fn title(&self) -> String {
    FightTable::title(self.level, self.arena, self.wave)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn r534_a_fight_knows_its_key_and_its_last_wave() {
    let home = CellBox::new([0, 0, 0], [14, 8, 20]);
    for (arena, title) in [
      (0, "Level 2, wave 1 of 3"),
      (1, "Level 2, wave 2 of 3"),
      (2, "Level 2, wave 3 of 3"),
    ] {
      let fight = Fight::new((4, 2, arena), home, 0, Rng::new(1));
      assert_eq!(fight.key(), (4, 2, arena));
      assert_eq!(fight.waves, FightTable::waves(2, arena));
      assert!(fight.is_last_wave(), "an arena holds one wave (R670)");
      assert_eq!(fight.title(), title);
    }
  }
}
