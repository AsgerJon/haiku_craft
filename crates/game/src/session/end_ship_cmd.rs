//! The command `locate end_city`: the tool that tests and the owner use
//! to reach the ship of an End City, which holds the Elytra (Spec 3.17.2
//! (L1410), R567).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId};

use super::Session;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The reply to `locate end_city` in a dimension that has no End City.
const NOT_THE_END: &str = "There is no End City outside the End";

/// The reply to `locate end_city` when the search finds no ship. The
/// search covers 16 regions of 320 blocks on each side, and a ship lies
/// at most 168 blocks from the candidate of its region, so every ship
/// within 4,900 blocks is found (R567).
const NONE_NEAR: &str = "There is no End City within 4900 blocks";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// `locate end_city`: the place where the pier of the nearest End ship
  /// begins on its island, and the distance across to it (R567). Of an
  /// End City only its ship is built, so the ship is what is found.
  ///
  /// # Errors
  ///
  /// `Failed` outside the End, which alone has End Cities, and when no
  /// ship lies within the reach of the search.
  pub(crate) fn locate_end_city(
    &self,
  ) -> Result<CommandOutput, CommandError> {
    if self.dimension != DimensionId::End {
      return Err(CommandError::Failed(NOT_THE_END.to_owned()));
    }
    let here = self.player.body.pos;
    let at = BlockPos::containing(here);
    let Some(ship) = self.generator.end_ship_nearest(at.x, at.z) else {
      return Err(CommandError::Failed(NONE_NEAR.to_owned()));
    };
    let target = ship.mooring();
    let across = (f64::from(target.x) + 0.5 - here.x)
      .hypot(f64::from(target.z) + 0.5 - here.z);
    Ok(CommandOutput::line(format!(
      "The ship of the nearest End City is moored at {} {} {}, \
{:.0} blocks away",
      target.x, target.y, target.z, across
    )))
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{BlockKind, Content, ItemKind};
  use haiku_core::Vec3;
  use haiku_items::BlockEntity;
  use haiku_save::ChunkLoad;
  use haiku_world::{ChestLoot, ChunkStatus};

  use super::super::fill_chest;
  use super::super::stronghold_fixture::{
    go, is_kind, open, reopen, scratch, wait_ring,
  };
  use super::*;
  use crate::command::Command;

  /// Runs the command line in `session`.
  fn command(
    session: &mut Session,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
  }

  /// The place on the deck over the chest at `chest`. The deck lies four
  /// cells above the floor of the hold.
  fn deck_over(chest: BlockPos) -> Vec3 {
    Vec3::new(
      f64::from(chest.x) + 0.5,
      f64::from(chest.y + 4),
      f64::from(chest.z) + 0.5,
    )
  }

  /// The number of Elytra in the chest at `chest`.
  ///
  /// # Panics
  ///
  /// When the chest has no contents, not even empty slots.
  fn wings_in(session: &Session, chest: BlockPos) -> usize {
    let c = session.world.content();
    let Some(BlockEntity::Chest(held)) = session.block_entities.get(chest)
    else {
      panic!("the chest of the hold was not filled");
    };
    let stacks = (0..held.len()).filter_map(|i| held.slot(i));
    stacks.filter(|s| s.def(c).kind == ItemKind::Elytra).count()
  }

  #[test]
  fn r567_locate_takes_the_name_of_the_end_city() {
    let c = Content::get();
    let city = Ok(Command::LocateEndCity);
    assert_eq!(Command::parse("locate end_city", c), city);
    assert_eq!(Command::parse("Locate End_City", c), city);
    let stronghold = Ok(Command::LocateStronghold);
    assert_eq!(Command::parse("locate stronghold", c), stronghold);
    for bad in [
      "locate",
      "locate end city",
      "locate end_ship",
      "locate end_city now",
    ] {
      assert!(Command::parse(bad, c).is_err(), "{bad} parsed");
    }
  }

  #[test]
  fn r567_the_loot_of_the_ship_fills_a_chest_with_one_elytra() {
    let c = Content::get();
    let at = BlockPos::new(-212, 93, 53);
    for seed in 0..64 {
      let chest = fill_chest(ChestLoot::EndShip, seed, at, c);
      let stacks = (0..chest.len()).filter_map(|i| chest.slot(i));
      let wings = stacks.filter(|s| s.def(c).kind == ItemKind::Elytra);
      assert_eq!(wings.count(), 1, "seed {seed}");
    }
  }

  #[test]
  fn r567_locate_end_city_is_refused_outside_the_end() {
    let dir = scratch("end_city_overworld");
    let mut session = open(&dir);
    let got = command(&mut session, "locate end_city");
    assert_eq!(got, Err(CommandError::Failed(NOT_THE_END.to_owned())));
    session.close().expect("closes");
  }

  #[test]
  fn r567_locate_end_city_names_the_mooring_and_the_distance() {
    let dir = scratch("end_city_locate");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let here = session.player.body.pos;
    let at = BlockPos::containing(here);
    let ship = session
      .generator
      .end_ship_nearest(at.x, at.z)
      .expect("a ship within reach");
    let m = ship.mooring();
    let lines = command(&mut session, "locate end_city")
      .expect("the command runs")
      .lines;
    assert_eq!(lines.len(), 1);
    let line = &lines[0];
    let place = format!("moored at {} {} {},", m.x, m.y, m.z);
    assert!(line.contains(&place), "{line}");
    let across = (f64::from(m.x) + 0.5 - here.x)
      .hypot(f64::from(m.z) + 0.5 - here.z);
    assert!(line.contains(&format!(" {across:.0} blocks away")), "{line}");
    session.close().expect("closes");
  }

  #[test]
  fn r567_the_ship_in_the_world_holds_one_elytra_in_its_hold() {
    let dir = scratch("end_city_chest");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .end_ship_nearest(0, 0)
      .expect("a ship within reach");
    let chest = ship.chest();
    go(&mut session, deck_over(chest));
    assert!(is_kind(&session, chest, BlockKind::Chest), "the chest");
    assert_eq!(wings_in(&session, chest), 1, "exactly one Elytra");
    session.close().expect("closes");
  }

  #[test]
  fn r567_a_ship_chest_of_an_unfinished_chunk_keeps_its_loot() {
    let dir = scratch("end_city_reload");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .end_ship_nearest(0, 0)
      .expect("a ship within reach");
    let chest = ship.chest();
    let home = chest.chunk();
    let deck = deck_over(chest);
    // Three chunks to the east: two rings of chunks round the player are
    // finished, and the third, where the chest is, is decorated only.
    let aside = Vec3::new(deck.x + 48.0, deck.y, deck.z);
    wait_ring(&mut session, aside);
    assert_eq!(wings_in(&session, chest), 1, "filled by the decoration");
    session.close().expect("closes");
    // The save holds the chest with its loot (R572).
    let mut again = reopen(&dir);
    assert_eq!(again.dimension, DimensionId::End);
    let time = again.world.game_time;
    let Ok(ChunkLoad::Loaded(kept)) = again.save.load_chunk(home, time)
    else {
      panic!("the chunk of the chest was not saved");
    };
    assert_eq!(kept.chunk.status, ChunkStatus::Decorated);
    assert!(!kept.block_entities.is_empty(), "the contents were saved");
    go(&mut again, deck);
    assert!(is_kind(&again, chest, BlockKind::Chest), "the chest");
    assert_eq!(wings_in(&again, chest), 1, "exactly one Elytra");
    again.close().expect("closes");
  }
}
