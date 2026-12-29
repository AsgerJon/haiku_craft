//! The command `dragon`: it gives each sub-command to the module that can do
//! it (docs/dragon_design.md, 11.4; R640).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::DimensionId;

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The reply to `dragon` outside of the End. Own text (APPROX, R640).
const NOT_THE_END: &str = "There is no dragon outside the End";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// `dragon <op>`: leads to a moment of the story of the dragon, or shows a
  /// part of it (R640). `status` alone is told in every dimension.
  ///
  /// # Errors
  ///
  /// `Failed` for all but `status` outside of the End, and as the function
  /// that `op` belongs to.
  pub(crate) fn dragon_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    if op != DragonOp::Status && self.dimension != DimensionId::End {
      return Err(CommandError::Failed(NOT_THE_END.to_owned()));
    }
    match op {
      DragonOp::Status
      | DragonOp::Stage
      | DragonOp::Harbour
      | DragonOp::Reset
      | DragonOp::Come
      | DragonOp::PhaseOne
      | DragonOp::PhaseTwo
      | DragonOp::Tower(..)
      | DragonOp::Heart(_)
      | DragonOp::End { .. }
      | DragonOp::Wreck
      | DragonOp::Gone => self.story_command(op),
      DragonOp::Pose(_) => self.pose_command(op),
      DragonOp::Pass { .. } | DragonOp::Fireball | DragonOp::Shades => {
        self.fight_command(op)
      }
      DragonOp::Bar(_) | DragonOp::Mood(_) | DragonOp::Burst(_) => {
        self.light_command(op)
      }
      DragonOp::Music(_) | DragonOp::Score(..) => self.score_command(op),
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::stronghold_fixture::{open, scratch};
  use super::*;

  #[test]
  fn r640_the_status_is_told_everywhere_and_all_else_in_the_end_alone() {
    let dir = scratch("r640_command");
    let mut session = open(&dir);
    let told = session.dragon_command(DragonOp::Status);
    let told = told.expect("it is told in the Overworld").lines;
    assert!(told[0].contains("Unmet"), "{told:?}");
    let refused = Err(CommandError::Failed(NOT_THE_END.to_owned()));
    for op in [DragonOp::Come, DragonOp::Fireball, DragonOp::Pose(None)] {
      assert_eq!(session.dragon_command(op), refused, "{op:?}");
    }
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let there = session.dragon_command(DragonOp::Status);
    assert_eq!(there.expect("it is told there too").lines[0], told[0]);
    assert_ne!(session.dragon_command(DragonOp::Come), refused);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
