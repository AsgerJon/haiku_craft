//! The part of the command `dragon` that belongs to the story: it leads to
//! every moment of it, raises the stage anew, and tells where the story
//! stands (docs/dragon_design.md, 11.4; R644). It is how the owner and the
//! tests see the towers fall without a fight.
//!
//! A command only sets the record. What an act brings is done by the next
//! tick of the story, as if a clock had led there (`tick_story`), and the
//! stones follow the record. Every text is our own (APPROX, R644).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{
  BlockPos, DragonAct, DragonRecord, StonePatch, Tower, TowerStage,
};

use super::Session;
use crate::arrival::Landing;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dragon_op::DragonOp;
use crate::game_error::GameError;
use crate::tower_deed::TowerDeed;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The names of the four towers, in the order of the record (section 5 of
/// the design).
const TOWERS: [&str; 4] = ["Archive", "Fork", "Garden", "Stack"];

/// The ticks before the blast to which `dragon tower <n> blast` leads: three
/// seconds.
const BEFORE_THE_BLAST: u32 = 60;

/// The ticks before the wave to which `dragon tower <n> push` leads: three
/// seconds too (R702).
const BEFORE_THE_WAVE: u32 = 60;

/// The reply to what needs the stage when it is gone.
const NO_STAGE: &str =
  "The stage is gone. dragon reset raises it anew, with all of the story";

/// The reply to phase one when no tower is left for it.
const ALL_DOWN: &str =
  "All four towers are down: dragon reset raises them for phase one";

/// The reply to a trip of one who is dead.
const NOT_WHILE_DEAD: &str = "The dead go nowhere: wake up first";

/// The reply to a trip while another one waits for its land.
const ON_HIS_WAY: &str = "The land of another trip is still loading";

/// The reply to a sub-command that is none of the story.
const NOT_THE_STORY: &str = "That is no part of the story";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// A refusal with the text `why`.
fn refused(why: &str) -> CommandError {
  CommandError::Failed(why.to_owned())
}

/// The refusal for a trip whose save did not come off.
fn not_saved(error: &GameError) -> CommandError {
  CommandError::Failed(format!("The world could not be saved: {error}"))
}

impl Session {
  /// The part of the command `dragon` that belongs to the story
  /// (`dragon_command`).
  ///
  /// # Errors
  ///
  /// `Failed` when the stage that `op` needs is gone, when a tower has gone
  /// further than `op` leads, for a trip of one who is dead or on his way,
  /// and when the save before a trip fails. `OutOfRange` for a tower or a
  /// number of arrows that there is not.
  pub(super) fn story_command(
    &mut self,
    op: DragonOp,
  ) -> Result<CommandOutput, CommandError> {
    let told = match op {
      DragonOp::Status => return Ok(self.story_status()),
      DragonOp::Harbour => {
        let cloth = self.generator.harbour_town().cloth();
        self.travel_by_command(Landing::Quay, cloth)?;
        "You are on your way to the cloth at the harbour".to_owned()
      }
      DragonOp::Reset => self.reset_story()?,
      DragonOp::Gone => self.end_story()?,
      _ if !self.level.dragon.stage_stands() => {
        return Err(refused(NO_STAGE));
      }
      DragonOp::Stage => {
        let arrival = self.generator.stage_plan().arrival();
        self.travel_by_command(Landing::Stage, arrival)?;
        "You are on your way to the stage".to_owned()
      }
      DragonOp::Tower(number, deed) => self.fell_tower(number, deed)?,
      _ => self.jump_to(op)?,
    };
    // Whatever fight goes on follows the record from here.
    self.resume_fight();
    Ok(CommandOutput::line(told))
  }

  /// Sets the record to the moment that `op` names. The stage stands.
  ///
  /// # Errors
  ///
  /// `OutOfRange` for a number of arrows after which she is dead, and
  /// `Failed` for phase one without a tower and for a sub-command that is no
  /// moment of the story.
  fn jump_to(&mut self, op: DragonOp) -> Result<String, CommandError> {
    let record = &mut self.level.dragon;
    let down = |tower: &Tower| tower.stage == TowerStage::Down;
    if op == DragonOp::PhaseOne && record.towers.iter().all(down) {
      return Err(refused(ALL_DOWN));
    }
    let all = DragonRecord::HEARTS;
    let (act, hearts, told) = match op {
      DragonOp::Come => (DragonAct::Coming, all, "She comes"),
      DragonOp::PhaseOne => (DragonAct::Circling, all, "She circles"),
      DragonOp::PhaseTwo => {
        (DragonAct::LockBreaks, all, "All towers are down: the lock breaks")
      }
      DragonOp::Heart(arrows) if arrows < all => {
        (DragonAct::Angry, all - arrows, "She is angry")
      }
      DragonOp::Heart(arrows) => {
        return Err(CommandError::OutOfRange {
          what: "arrows",
          value: i64::from(arrows),
        });
      }
      DragonOp::End { .. } => (DragonAct::Angry, 1, "That was the last hit"),
      DragonOp::Wreck => (DragonAct::Falling, 0, "She blows up"),
      _ => return Err(refused(NOT_THE_STORY)),
    };
    if act > DragonAct::Circling {
      record.towers = [Tower::DOWN; 4];
    }
    record.act = act;
    record.clock = 0;
    record.hearts = hearts;
    if let DragonOp::End { by_hand } = op {
      record.strike_heart(by_hand);
    }
    Ok(told.to_owned())
  }

  /// `dragon tower <1-4> <deed>`: takes one tower so far. Its clock runs on
  /// from there.
  ///
  /// # Errors
  ///
  /// `OutOfRange` for a tower that there is not, and `Failed` for one that
  /// has gone further already.
  fn fell_tower(
    &mut self,
    number: u8,
    deed: TowerDeed,
  ) -> Result<String, CommandError> {
    let record = &mut self.level.dragon;
    let place = usize::from(number).wrapping_sub(1);
    let Some(&name) = TOWERS.get(place) else {
      return Err(CommandError::OutOfRange {
        what: "tower",
        value: i64::from(number),
      });
    };
    let clock = match deed {
      TowerDeed::Glass => 0,
      // The tick that comes next tells of the strike and of the blast.
      TowerDeed::Land => Tower::LANDS - 1,
      TowerDeed::Push => Tower::SURGES - BEFORE_THE_WAVE,
      TowerDeed::Blast => Tower::BLAST - BEFORE_THE_BLAST,
      TowerDeed::Down => Tower::BLAST,
    };
    let tower = &mut record.towers[place];
    let stands = match tower.stage {
      TowerStage::Whole => true,
      TowerStage::Broken => tower.clock <= clock,
      TowerStage::Torn => deed == TowerDeed::Down,
      TowerStage::Down => false,
    };
    if !stands {
      let why = format!("The {name} has gone further than that already");
      return Err(CommandError::Failed(why));
    }
    if deed == TowerDeed::Down {
      *tower = Tower::DOWN;
      return Ok(format!("The {name} is down"));
    }
    *tower = Tower {
      stage: TowerStage::Broken,
      clock,
      struck: 0,
    };
    Ok(match deed {
      TowerDeed::Land => format!("The crystal of the {name} strikes"),
      TowerDeed::Push => {
        format!("The wave comes out of the {name} in 3 seconds")
      }
      TowerDeed::Blast => format!("The {name} blows up in 3 seconds"),
      TowerDeed::Glass | TowerDeed::Down => {
        format!("The glass of the {name} breaks")
      }
    })
  }

  /// `dragon gone`: the end of it all without the show. Who is up there or
  /// falls comes to stand on the cloth, and all that lies on the stage comes
  /// down there too.
  ///
  /// # Errors
  ///
  /// As `travel_by_command`, for one who is up there or falls.
  fn end_story(&mut self) -> Result<String, CommandError> {
    let plan = self.generator.stage_plan();
    let up_there = plan.holds(self.player.body.pos)
      || self.level.dragon.act == DragonAct::Falling;
    if up_there {
      self.may_travel()?;
    }
    let before = self.level.dragon.clone();
    let record = &mut self.level.dragon;
    record.act = DragonAct::Gone;
    record.clock = 0;
    record.hearts = 0;
    record.towers = [Tower::DOWN; 4];
    if up_there {
      let cloth = self.generator.harbour_town().cloth();
      if let Err(why) = self.travel_by_command(Landing::Quay, cloth) {
        // Without the trip the island would go from under his feet, and
        // nothing would lead him to the cloth.
        self.level.dragon = before;
        return Err(why);
      }
    }
    // After the save of the trip, or it would fall where he was. It comes
    // down when he does.
    self.take_up(None);
    Ok("She is gone, and so is the stage".to_owned())
  }

  /// `dragon reset`: the story from the beginning, and the stage raised anew
  /// as the plan has it now. The old way, the town and the gift stay.
  ///
  /// Every chunk that the stage was written into gets the mark that it is to
  /// be razed and then raised, and all chunks of the stage are unloaded and
  /// read again, so that `agree_loaded` does it. Without that the rubble of
  /// the ruins would pass for his work, and hang in the sky after the next
  /// wreck. He waits at the arrival, and what lay in the chests of the stage
  /// comes to him there.
  ///
  /// # Errors
  ///
  /// As `travel_by_command`.
  fn reset_story(&mut self) -> Result<String, CommandError> {
    self.may_travel()?;
    // The chunks that a terrain worker has are read again too (R584).
    self.recall_land();
    self.player.leave_boat(&self.world);
    // One who was falling falls no more: he waits at the arrival. Else every
    // jump on the new stage would be led to the cloth.
    self.leave_fall();
    let record = &mut self.level.dragon;
    record.act = DragonAct::Unmet;
    record.clock = 0;
    record.hearts = DragonRecord::HEARTS;
    record.towers = [Tower::default(); 4];
    for (_, patch) in &mut record.stones {
      patch.0 |= StonePatch::ANEW;
    }
    // Nothing follows from this act, so the next tick has none to notice.
    self.story.act = DragonAct::Unmet;
    let plan = self.generator.stage_plan();
    let mut captures = Vec::new();
    let mut count = 0;
    for pos in plan.chunks() {
      if self.world.chunk(pos).is_some() {
        captures.extend(self.unload_chunk(pos));
        count += 1;
      }
    }
    self.save.queue_unloaded(captures);
    self.travel_by_command(Landing::Stage, plan.arrival())?;
    Ok(format!(
      "The story begins again: {count} chunks of the stage are raised anew"
    ))
  }

  /// Checks that a command can take him anywhere.
  ///
  /// # Errors
  ///
  /// `Failed` for one who is dead, and while a trip is under way.
  fn may_travel(&self) -> Result<(), CommandError> {
    if self.player.dead {
      return Err(refused(NOT_WHILE_DEAD));
    }
    if self.is_away() {
      return Err(refused(ON_HIS_WAY));
    }
    Ok(())
  }

  /// Takes him to the cell `target` of the End, behind the loading screen. A
  /// sleeper leaves his bed first, as at a teleport (R572).
  ///
  /// # Errors
  ///
  /// As `may_travel`, and `Failed` when the save before the trip fails.
  fn travel_by_command(
    &mut self,
    landing: Landing,
    target: BlockPos,
  ) -> Result<(), CommandError> {
    self.may_travel()?;
    self.player.wake_up(&mut self.world);
    self
      .set_out_within(landing, target)
      .map_err(|error| not_saved(&error))
  }

  /// `dragon status`: what the record holds, and where the stage is.
  fn story_status(&self) -> CommandOutput {
    let record = &self.level.dragon;
    let mut lines = vec![format!(
      "The dragon: {:?}, tick {}, {} parts of her heart are left",
      record.act, record.clock, record.hearts
    )];
    lines.extend(TOWERS.iter().zip(&record.towers).map(|(name, tower)| {
      let struck = tower.struck.count_ones();
      format!(
        "The {name}: {:?}, tick {}, {struck} of 6 blows",
        tower.stage, tower.clock
      )
    }));
    let way = match record.old_way {
      None => "not asked yet",
      Some(true) => "open",
      Some(false) => "none",
    };
    let house = if record.knew_house { "yes" } else { "no" };
    lines.push(format!("The old way: {way}; he knew the house: {house}"));
    let count = |bit: u16| {
      record.stones.iter().filter(|(_, patch)| patch.has(bit)).count()
    };
    lines.push(format!(
      "Chunks of the stage: {} raised, {} razed, {} mixed",
      count(StonePatch::RAISED),
      count(StonePatch::RAZED),
      count(StonePatch::MIXED)
    ));
    let BlockPos { x, y, z } = self.generator.stage_plan().middle();
    lines.push(format!("The middle of the stage: {x} {y} {z}"));
    CommandOutput { lines }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{BlockKind, Content, ItemKind};
  use haiku_core::{ChunkRect, Vec3};
  use haiku_gen::StagePlan;
  use haiku_items::ItemStack;

  use super::super::menu_tests::dropped;
  use super::super::stage_fixture::{
    chest_with, in_the_end, kind, kinds, load, put, read,
  };
  use super::super::stronghold_fixture::{scratch, stand};
  use super::super::travel::block_feet;
  use super::*;

  /// A session on the ground of the stage, whose chunk is loaded, and the
  /// cell in which he stands.
  fn on_stage(dir: &Path) -> (Session, StagePlan, BlockPos) {
    let (mut session, plan) = in_the_end(dir);
    let feet = plan.middle().add(5, 0, 5);
    load(&mut session, [feet.chunk()]);
    stand(&mut session, block_feet(feet));
    (session, plan, feet)
  }

  /// Runs `op` and gives the first line of its answer.
  fn say(session: &mut Session, op: DragonOp) -> String {
    let told = session.dragon_command(op);
    told.unwrap_or_else(|e| panic!("{op:?}: {e}")).lines.remove(0)
  }

  #[test]
  fn r644_a_command_leads_to_every_moment_of_the_story() {
    let dir = scratch("r644_moments");
    let (mut session, _, feet) = on_stage(&dir);
    let whole = [Tower::default(); 4];
    let down = [Tower::DOWN; 4];
    for (op, act, hearts, towers) in [
      (DragonOp::Come, DragonAct::Coming, 6, whole),
      (DragonOp::PhaseOne, DragonAct::Circling, 6, whole),
      (DragonOp::PhaseTwo, DragonAct::LockBreaks, 6, down),
      (DragonOp::Heart(0), DragonAct::Angry, 6, down),
      (DragonOp::Heart(5), DragonAct::Angry, 1, down),
      (DragonOp::End { by_hand: false }, DragonAct::ByArrows, 0, down),
      (DragonOp::End { by_hand: true }, DragonAct::ByHand, 0, down),
      (DragonOp::Wreck, DragonAct::Falling, 0, down),
    ] {
      stand(&mut session, block_feet(feet));
      say(&mut session, op);
      let record = &session.level.dragon;
      assert_eq!((record.act, record.clock), (act, 0), "{op:?}");
      assert_eq!(record.hearts, hearts, "{op:?}");
      assert_eq!(record.towers, towers, "{op:?}");
      assert!(!session.arriving(), "he stays where he is");
      // The next tick does what the act brings, as if a clock had led there.
      session.tick_story();
      assert_eq!(session.story.act, act);
      let ends = act >= DragonAct::ByArrows;
      assert_eq!(session.player.spared, ends, "{op:?}");
    }
    assert!(session.player.body.velocity.y > 3.0, "she threw him up");
    // The stage is gone now, and nothing that needs it can be done.
    let refusal = Err(refused(NO_STAGE));
    for op in [
      DragonOp::Come,
      DragonOp::Stage,
      DragonOp::Tower(1, TowerDeed::Glass),
      DragonOp::Wreck,
    ] {
      assert_eq!(session.dragon_command(op), refusal, "{op:?}");
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_phase_one_is_refused_when_no_tower_is_left_for_it() {
    let dir = scratch("r644_no_tower");
    let (mut session, _, feet) = on_stage(&dir);
    stand(&mut session, block_feet(feet));
    say(&mut session, DragonOp::PhaseTwo);
    let refusal = Err(refused(ALL_DOWN));
    assert_eq!(session.dragon_command(DragonOp::PhaseOne), refusal);
    assert_eq!(session.level.dragon.act, DragonAct::LockBreaks);
    session.level.dragon.towers[2] = Tower::default();
    say(&mut session, DragonOp::PhaseOne);
    assert_eq!(session.level.dragon.act, DragonAct::Circling);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_a_command_takes_a_tower_as_far_as_it_says() {
    let dir = scratch("r644_deeds");
    let (mut session, _, _) = on_stage(&dir);
    session.level.dragon.act = DragonAct::Circling;
    let deed = |session: &mut Session, number: u8, deed: TowerDeed| {
      let told = session.dragon_command(DragonOp::Tower(number, deed));
      let at = usize::from(number) - 1;
      let tower = session.level.dragon.towers[at];
      (told.is_ok(), tower.stage, tower.clock)
    };
    let broken = TowerStage::Broken;
    let glass = deed(&mut session, 1, TowerDeed::Glass);
    assert_eq!(glass, (true, broken, 0));
    let land = deed(&mut session, 1, TowerDeed::Land);
    assert_eq!(land, (true, broken, 75));
    session.tick_story();
    assert_eq!(session.level.dragon.towers[0].left(), Some(224));
    let push = deed(&mut session, 1, TowerDeed::Push);
    assert_eq!(push, (true, broken, 140));
    let blast = deed(&mut session, 1, TowerDeed::Blast);
    assert_eq!(blast, (true, broken, 240));
    for back in [TowerDeed::Glass, TowerDeed::Land, TowerDeed::Push] {
      let held = deed(&mut session, 1, back);
      assert_eq!(held, (false, broken, 240), "no crystal rises again");
    }
    for _ in 0..60 {
      session.tick_story();
    }
    assert_eq!(session.level.dragon.towers[0].stage, TowerStage::Torn);
    let down = deed(&mut session, 1, TowerDeed::Down);
    assert_eq!(down, (true, TowerStage::Down, 0));
    let again = deed(&mut session, 1, TowerDeed::Down);
    assert_eq!(again, (false, TowerStage::Down, 0));
    // The others stand, and when all four are down the lock breaks.
    for number in 2..=4 {
      let whole = session.level.dragon.towers[usize::from(number) - 1];
      assert_eq!(whole, Tower::default());
      assert!(deed(&mut session, number, TowerDeed::Down).0);
    }
    session.tick_story();
    assert_eq!(session.level.dragon.act, DragonAct::LockBreaks);
    let none = session.dragon_command(DragonOp::Tower(5, TowerDeed::Down));
    assert!(matches!(none, Err(CommandError::OutOfRange { .. })));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_status_tells_where_the_stage_is() {
    let dir = scratch("r644_status");
    let (session, plan, _) = on_stage(&dir);
    let lines = session.story_status().lines;
    let BlockPos { x, y, z } = plan.middle();
    assert!(lines[0].contains("Unmet"), "{lines:?}");
    let raised = "Chunks of the stage: 1 raised, 0 razed, 0 mixed";
    assert!(lines.iter().any(|line| line == raised), "{lines:?}");
    let middle = format!("The middle of the stage: {x} {y} {z}");
    assert_eq!(lines.last(), Some(&middle));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_the_trips_by_command_wait_for_their_land() {
    let dir = scratch("r644_trips");
    let (mut session, plan, _) = on_stage(&dir);
    let cloth = session.generator.harbour_town().cloth();
    for (op, landing, target) in [
      (DragonOp::Stage, Landing::Stage, plan.arrival()),
      (DragonOp::Harbour, Landing::Quay, cloth),
    ] {
      let before = session.level.dragon.clone();
      say(&mut session, op);
      let there = refused(ON_HIS_WAY);
      assert_eq!(session.dragon_command(op), Err(there), "one at a time");
      let trip = session.arrival.take().expect("the land is waited for");
      assert_eq!((trip.landing, trip.target), (landing, target));
      assert_eq!(session.level.dragon, before, "it changes nothing");
    }
    session.player.dead = true;
    let dead = session.dragon_command(DragonOp::Harbour);
    assert_eq!(dead, Err(refused(NOT_WHILE_DEAD)));
    assert!(!session.arriving());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_reset_begins_the_story_again_on_a_stage_without_rubble() {
    let dir = scratch("r644_reset");
    let (mut session, plan, feet) = on_stage(&dir);
    let tower = plan.tower(0).chunks()[3];
    load(&mut session, [tower]);
    // His chest and a stone of his stand on the island, and one tower is
    // down.
    let chest = feet.add(2, 0, 0);
    put(&mut session, chest, BlockKind::Chest);
    let gem = chest_with(ItemKind::Diamond);
    session.block_entities.insert(chest, gem);
    put(&mut session, feet.add(3, 0, 0), BlockKind::Dirt);
    session.level.dragon.act = DragonAct::Angry;
    session.level.dragon.hearts = 2;
    session.level.dragon.towers = [Tower::DOWN; 4];
    session.level.dragon.old_way = Some(true);
    session.level.dragon.town.gates = [2, 1];
    say(&mut session, DragonOp::Reset);
    let record = &session.level.dragon;
    assert_eq!((record.act, record.clock), (DragonAct::Unmet, 0));
    assert_eq!(record.hearts, 6);
    assert_eq!(record.towers, [Tower::default(); 4]);
    assert_eq!(record.old_way, Some(true), "that he was there stays");
    assert_eq!(record.town.gates, [2, 1], "and so does the town");
    for pos in [feet.chunk(), tower] {
      assert!(session.world.chunk(pos).is_none(), "it is read again");
      assert!(session.level.dragon.patch(pos).has(StonePatch::ANEW));
    }
    let trip = session.arrival.clone().expect("he waits at the arrival");
    assert_eq!(trip.landing, Landing::Stage);
    // The land comes back as the plan has it, and he lands.
    for pos in [feet.chunk(), tower] {
      read(&mut session, pos);
      let patch = session.level.dragon.patch(pos);
      assert_eq!(patch, StonePatch(StonePatch::RAISED));
    }
    assert_eq!(kind(&session, chest), BlockKind::Air);
    assert_eq!(kind(&session, feet.add(3, 0, 0)), BlockKind::Air);
    assert!(session.block_entities.get(chest).is_none());
    let near = ChunkRect::around(plan.arrival().chunk(), 2);
    load(&mut session, near.positions());
    session.finish_arrival().expect("nothing is read");
    assert!(!session.arriving());
    assert_eq!(session.player.body.pos, block_feet(plan.arrival()));
    let lie = kinds(&dropped(&session));
    assert_eq!(lie, [ItemKind::Diamond], "his diamond comes to him");
    let feet = session.entities.things()[0].1;
    let away = (feet - block_feet(plan.arrival())).length();
    assert!(away < 1.0, "{away}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_reset_ends_the_fall_of_one_who_is_still_in_the_air() {
    let dir = scratch("r644_reset_in_the_air");
    let (mut session, plan, _) = on_stage(&dir);
    say(&mut session, DragonOp::Wreck);
    session.tick_story();
    assert!(session.is_falling(), "she threw him up");
    say(&mut session, DragonOp::Reset);
    assert!(!session.is_falling());
    let near = ChunkRect::around(plan.arrival().chunk(), 2);
    load(&mut session, near.positions());
    session.finish_arrival().expect("nothing is read");
    assert!(!session.arriving());
    // He jumps on the new stage, and nobody leads him anywhere.
    let body = &mut session.player.body;
    body.on_ground = false;
    body.velocity = Vec3::new(0.0, 0.4, 0.0);
    session.guide_fall();
    assert_eq!(session.player.body.velocity, Vec3::new(0.0, 0.4, 0.0));
    assert!(!session.hangs(), "the land of the cloth is not there");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r644_gone_ends_it_without_the_show_and_he_stands_on_the_cloth() {
    let dir = scratch("r644_gone");
    let (mut session, _, feet) = on_stage(&dir);
    let stick = ItemStack::of(ItemKind::Stick, 1, Content::get());
    let beside = block_feet(feet.add(2, 0, 0));
    session.entities.throw_item(stick, beside, Vec3::ZERO, None);
    say(&mut session, DragonOp::Gone);
    let record = &session.level.dragon;
    assert_eq!((record.act, record.hearts), (DragonAct::Gone, 0));
    let cloth = session.generator.harbour_town().cloth();
    let trip = session.arrival.clone().expect("he cannot stay up there");
    assert_eq!((trip.landing, trip.target), (Landing::Quay, cloth));
    let near = ChunkRect::around(cloth.chunk(), 2);
    load(&mut session, near.positions());
    session.finish_arrival().expect("nothing is read");
    let pos = session.player.body.pos;
    assert_eq!(pos, block_feet(cloth), "on the cloth");
    let lie = kinds(&dropped(&session));
    assert_eq!(lie, [ItemKind::Stick]);
    let (_, at) = session.entities.things()[0];
    assert!((at - pos).length() < 8.0, "it came down round the cloth");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
