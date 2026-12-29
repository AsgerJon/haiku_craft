//! The commands `locate stronghold` and `stronghold ...`: the tools that
//! tests and the owner use to reach a stronghold and to set or read its
//! record (R532).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};
use haiku_gen::{PointKind, StrongholdSite};
use haiku_save::{STRONGHOLD_ARENAS, STRONGHOLD_LEVELS, STRONGHOLD_PLACES};

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::stronghold_op::StrongholdOp;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The names of the three arenas of a level, by arena number.
const ARENA_NAMES: [&str; 3] = ["first rank", "second rank", "champion"];

/// The reply to `locate` and `stronghold` in a dimension without any.
const NONE_HERE: &str = "There is no stronghold in this dimension";

/// The reply to `locate` and `stronghold` in a superflat world (R665).
const NONE_IN_FLAT: &str = "There is no stronghold in a superflat world";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// The site that `locate` and `stronghold` act on: the nearest site to
  /// the player in the Overworld, the site whose sanctuary is nearest
  /// in the Nether. The nearest site is also the one the player is
  /// inside, when inside one.
  ///
  /// # Errors
  ///
  /// `Failed` in the End and in the dream, and in a superflat world, which
  /// has no strongholds and no sanctuaries (R665).
  fn nearest_site(&self) -> Result<StrongholdSite, CommandError> {
    if !self.generator.has_strongholds() {
      return Err(CommandError::Failed(NONE_IN_FLAT.to_owned()));
    }
    let at = BlockPos::containing(self.player.body.pos);
    match self.dimension {
      DimensionId::Overworld => {
        Ok(self.generator.stronghold_site_nearest(at.x, at.z))
      }
      DimensionId::Nether => {
        Ok(self.generator.sanctuary_site_nearest(at.x, at.z))
      }
      DimensionId::End | DimensionId::Aether => {
        Err(CommandError::Failed(NONE_HERE.to_owned()))
      }
    }
  }

  /// `locate stronghold`: the door of the nearest stronghold, its
  /// distance and its site index; in the Nether the arrival of the
  /// nearest sanctuary (design 6.4, 13.3).
  pub(crate) fn locate_stronghold(
    &self,
  ) -> Result<CommandOutput, CommandError> {
    let site = self.nearest_site()?;
    let here = self.player.body.pos;
    let (kind, target) = if self.dimension == DimensionId::Nether {
      let plan = self.generator.sanctuary_plan(&site);
      let arrival = plan
        .points_of(PointKind::SanctuaryArrival)
        .next()
        .expect("every sanctuary plan names its arrival")
        .pos;
      ("sanctuary arrival", arrival)
    } else {
      ("door", site.door())
    };
    let across = (f64::from(target.x) + 0.5 - here.x)
      .hypot(f64::from(target.z) + 0.5 - here.z);
    let place = if self.dimension == DimensionId::Nether {
      "sanctuary of stronghold"
    } else {
      "stronghold"
    };
    Ok(CommandOutput::line(format!(
      "The nearest {place} is number {}: its {kind} is at {} {} {}, \
{:.0} blocks away",
      site.index, target.x, target.y, target.z, across
    )))
  }

  /// `stronghold <op>`: changes or prints the record of the nearest
  /// stronghold.
  ///
  /// # Errors
  ///
  /// `Failed` in the End, and when a level is named that the site does
  /// not build (a site has 3 to 5 levels, the upper ones left out).
  pub(crate) fn stronghold_command(
    &mut self,
    op: StrongholdOp,
  ) -> Result<CommandOutput, CommandError> {
    let site = self.nearest_site()?;
    let index = site.index;
    match op {
      StrongholdOp::Credit { level, arena } => {
        check_level(&site, level)?;
        let mut news = 0;
        for a in arenas(arena) {
          news += u32::from(self.level.strongholds.grant(index, level, a));
        }
        Ok(CommandOutput::line(format!(
          "Granted {news} new credits on level {level} of stronghold {index}"
        )))
      }
      StrongholdOp::Uncredit { level, arena } => {
        check_level(&site, level)?;
        let mut gone = 0;
        for a in arenas(arena) {
          gone += u32::from(self.level.strongholds.revoke(index, level, a));
        }
        Ok(CommandOutput::line(format!(
          "Took {gone} credits on level {level} of stronghold {index}"
        )))
      }
      // R538: the same path as the credit of the last champion.
      StrongholdOp::Reveal => {
        Ok(CommandOutput::line(self.reveal_command(index)))
      }
      StrongholdOp::Renew => {
        self.level.strongholds.renew_kits(index);
        Ok(CommandOutput::line(format!(
          "A fresh kit is due at every place of stronghold {index}"
        )))
      }
      StrongholdOp::Reset => {
        let had = self.level.strongholds.reset(index);
        let text = if had {
          format!("Cleared the record of stronghold {index}")
        } else {
          format!("Stronghold {index} had no record")
        };
        Ok(CommandOutput::line(text))
      }
      StrongholdOp::Status => Ok(CommandOutput {
        lines: self.stronghold_status(&site),
      }),
    }
  }

  /// The lines of `stronghold status` for `site`.
  fn stronghold_status(&self, site: &StrongholdSite) -> Vec<String> {
    let record = &self.level.strongholds;
    let i = site.index;
    let first = site.first_number();
    let mut lines = vec![format!(
      "Stronghold {i} at {} {}, levels {first} to {STRONGHOLD_LEVELS}, \
door at {} {} {}",
      site.axis.0,
      site.axis.1,
      site.door().x,
      site.door().y,
      site.door().z
    )];
    for level in first..=STRONGHOLD_LEVELS {
      let won: Vec<&str> = (0..STRONGHOLD_ARENAS)
        .filter(|&a| record.has_credit(i, level, a))
        .map(|a| ARENA_NAMES[usize::from(a)])
        .collect();
      let won = if won.is_empty() {
        "none".to_owned()
      } else {
        won.join(", ")
      };
      lines.push(format!("Level {level}: won {won}"));
    }
    // R669: one reward, behind the last level.
    let paid = record.paid(i, STRONGHOLD_LEVELS);
    let paid = if paid { "paid" } else { "unpaid" };
    lines.push(format!("Reward: {paid}"));
    let revealed = if record.revealed(i) { "yes" } else { "no" };
    lines.push(format!("Portal revealed: {revealed}"));
    let due: Vec<String> = (0..STRONGHOLD_PLACES)
      .filter(|&p| record.kit_due(i, p))
      .map(|p| p.to_string())
      .collect();
    lines.push(format!("Kits due at places: {}", due.join(" ")));
    lines
  }
}

/// The arena numbers a command names: one, or all three.
fn arenas(arena: Option<u8>) -> Vec<u8> {
  match arena {
    Some(a) => vec![a],
    None => (0..STRONGHOLD_ARENAS).collect(),
  }
}

/// Refuses a level that `site` does not build.
fn check_level(
  site: &StrongholdSite,
  level: u8,
) -> Result<(), CommandError> {
  if level < site.first_number() {
    return Err(CommandError::Failed(format!(
      "Stronghold {} builds levels {} to {STRONGHOLD_LEVELS}, not level \
{level}",
      site.index,
      site.first_number()
    )));
  }
  Ok(())
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_gen::StrongholdSite;

  use super::{arenas, check_level};

  #[test]
  fn r532_a_site_with_fewer_levels_refuses_the_upper_ones() {
    let shallow = StrongholdSite::new(1, 4, (0, 0), 30);
    assert!(shallow.levels < 5, "the made site builds {}", shallow.levels);
    let first = shallow.first_number();
    assert!(check_level(&shallow, first - 1).is_err());
    assert!(check_level(&shallow, 1).is_err());
    assert!(check_level(&shallow, first).is_ok());
    assert!(check_level(&shallow, 5).is_ok());
    let deep = StrongholdSite::new(1, 4, (0, 0), 70);
    assert!(check_level(&deep, 1).is_ok());
  }

  #[test]
  fn r532_an_arena_word_names_one_arena_or_all_three() {
    assert_eq!(arenas(Some(1)), vec![1]);
    assert_eq!(arenas(None), vec![0, 1, 2]);
  }
}
