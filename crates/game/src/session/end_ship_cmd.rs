//! The command `locate end_city`: the tool that tests and the owner use
//! to reach the ship of an End City, where the Elytra is found (Spec 3.17.2
//! (L1410), R567). Since R605 it names the great End ships, which have taken
//! the place of the small ones in new land.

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
/// search covers 6 groups of 960 blocks to each side of the asker's own, so
/// every ship within 5,760 blocks is found (R605).
const NONE_NEAR: &str = "There is no End City within 5760 blocks";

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
  /// Aboard an End ship the search starts where the player is seen in the
  /// land. A site where a player has built has no ship and is passed over
  /// (R605). The small ships of older worlds are not named any more.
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
    let here = self.place();
    let at = BlockPos::containing(here);
    let refused = self.refused_sites();
    let ship = self
      .generator
      .great_ship_nearest(at.x, at.z, &refused)
      .ok_or_else(|| CommandError::Failed(NONE_NEAR.to_owned()))?;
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
  use haiku_core::{in_docks, ChunkRect, Vec3, DOCKS_SHIFT};
  use haiku_gen::ShipPlan;
  use haiku_items::BlockEntity;
  use haiku_save::ChunkLoad;
  use haiku_world::{ChestLoot, ChunkStatus};

  use super::super::stronghold_fixture::{
    go, is_kind, open, reopen, scratch,
  };
  use super::super::{block_feet, fill_chest};
  use super::*;
  use crate::chunk_budget::ChunkBudget;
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

  /// The number of Elytra in the chest at `chest`.
  ///
  /// # Panics
  ///
  /// When the chest has no contents, not even empty slots.
  fn wings_in(session: &Session, chest: BlockPos) -> usize {
    let c = session.world.content();
    let Some(BlockEntity::Chest(held)) = session.block_entities.get(chest)
    else {
      panic!("the chest beside the loom was not filled");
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
      .great_ship_nearest(at.x, at.z, &[])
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
    // A site where a player has built has no ship: the next one is named.
    session.level.end.sites.push((ship.id(), false));
    let next = session
      .generator
      .great_ship_nearest(at.x, at.z, &[ship.id()])
      .expect("a ship within reach");
    let lines = command(&mut session, "locate end_city")
      .expect("the command runs")
      .lines;
    let m = next.mooring();
    let place = format!("moored at {} {} {},", m.x, m.y, m.z);
    assert!(lines[0].contains(&place), "{lines:?}");
    session.close().expect("closes");
  }

  #[test]
  fn r600_locate_end_city_from_a_great_ship_names_a_ship_in_the_land() {
    let dir = scratch("end_city_docks");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    command(&mut session, "ship board").expect("the command runs");
    let aboard = session.player.body.pos;
    assert!(in_docks(aboard), "at {aboard:?}");
    let from_deck = command(&mut session, "locate end_city");
    // The answer is that for one who stands in the land below her.
    let x = aboard.x - f64::from(DOCKS_SHIFT);
    session.player.body.pos = Vec3::new(x, aboard.y, aboard.z);
    let from_land = command(&mut session, "locate end_city");
    assert!(from_land.is_ok(), "{from_land:?}");
    assert_eq!(from_deck, from_land);
    session.close().expect("closes");
  }

  #[test]
  fn r605_a_chest_of_a_dock_chunk_that_is_not_full_keeps_its_contents() {
    let dir = scratch("end_city_reload");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    // The chest with the worn wings, beside the loom.
    let [x, y, z] = ShipPlan::LOOM;
    let chest = ship.dock_cell([x, y, z - 2]);
    let home = chest.chunk();
    // Its chunk is decorated and nothing round it is, so it is not `Full`.
    for pos in ChunkRect::around(home, 1).positions() {
      let bare = session.generator.generate_terrain(pos);
      session.world.insert_terrain(bare);
    }
    session.decorate_ready(home, &mut ChunkBudget::unlimited());
    assert_eq!(wings_in(&session, chest), 5, "filled by the decoration");
    session.close().expect("closes");
    // The save holds the chest with its contents (R572).
    let mut again = reopen(&dir);
    assert_eq!(again.dimension, DimensionId::End);
    let time = again.world.game_time;
    let Ok(ChunkLoad::Loaded(kept)) = again.save.load_chunk(home, time)
    else {
      panic!("the chunk of the chest was not saved");
    };
    assert_eq!(kept.chunk.status, ChunkStatus::Decorated);
    assert!(!kept.block_entities.is_empty(), "the contents were saved");
    go(&mut again, block_feet(ship.dock_cell([x + 1, y, z])));
    assert!(is_kind(&again, chest, BlockKind::Chest), "the chest");
    assert_eq!(wings_in(&again, chest), 5, "and once only");
    again.close().expect("closes");
  }
}
