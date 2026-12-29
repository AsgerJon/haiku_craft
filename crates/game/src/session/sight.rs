//! What a frame shows of the story of the dragon beside the blocks and the
//! entities (docs/dragon_design.md, 14.7; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::DimensionId;
use haiku_mobs::EndSight;

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// What the End shows in the frame `partial` of the way to the next tick,
  /// or `None` outside of it.
  ///
  /// The order counts. The score hangs its beams and its lights on the
  /// dragon and on the crystals, so it comes after them, and what a command
  /// shows comes over all of it.
  pub fn end_sight(&self, partial: f32) -> Option<EndSight> {
    if self.dimension != DimensionId::End {
      return None;
    }
    let mut sight = EndSight::default();
    self.show_crystals(&mut sight, partial);
    self.show_fight(&mut sight, partial);
    self.show_pose(&mut sight, partial);
    self.show_score(&mut sight, partial);
    self.show_trial(&mut sight, partial);
    Some(sight)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_mobs::EndMood;

  use super::super::stronghold_fixture::{open, scratch};
  use super::*;

  #[test]
  fn r640_the_end_alone_has_a_sight_and_it_is_the_end_as_it_was() {
    let dir = scratch("r640_sight");
    let mut session = open(&dir);
    assert_eq!(session.end_sight(0.5), None, "the Overworld");
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let sight = session.end_sight(0.5).expect("it is the End");
    assert_eq!(sight.mood, EndMood::STILL);
    assert_eq!((sight.shake, sight.motes), (0.0, 0.0));
    assert!(sight.dragon.is_none() && sight.bursts.is_empty());
    assert!(session.boss_bars().is_empty());
    assert_eq!(session.arm_rest(), None);
    assert_eq!(session.veil(1.0), None);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
