//! What a trip waits for before the dimension changes, and what works for it
//! beside the game (R704, R720).
//!
//! NO TICK STOPS THE PICTURE. A change of dimension (`switch_dimension`)
//! happens in one tick, since half a world is no world: whoever saved or
//! left it in between would find nobody who knows what is missing. So that
//! tick has to be short, and all that takes long goes before it or beside
//! it:
//!
//! - BEFORE IT, while he is held and the frames go on: the save that is
//!   under way ends, the light of new land spreads, and the plans of the End
//!   are drawn (`may_leave_for`).
//! - BESIDE IT: the save thread writes the land that he has left
//!   (`write_behind`), and one more thread takes apart what nobody needs any
//!   more (`sweep`).
//!
//! WHO WAITS IS HELD (`trip_holds_him`) and sheltered: he does not move, he
//! opens nothing, nothing meets him and nothing notices him. The world goes
//! on round him, and since no trip has begun it is saved and left as ever.
//!
//! WITHOUT A CHUNK BUDGET, as in a headless run, nobody sees a frame, so
//! nothing is waited for from tick to tick: what is missing is done at once.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::thread::{self, JoinHandle};

use haiku_core::DimensionId;
use haiku_gen::EndPlans;

use super::{Session, LIGHT_STEPS_PER_TICK};
use crate::arrival::Arrival;
use crate::chunk_loader::ChunkLoader;
use crate::departure::Departure;
use crate::game_error::GameError;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// What the changes of dimension have under way (R720). Runtime only.
#[derive(Debug, Default)]
pub(super) struct LeaveWatch {
  /// The trip through a portal that waits. The way into the dream and out of
  /// it waits in `Session::dream_trip`.
  trip: Option<Departure>,
  /// Whether a landing whose place is gone waits to go on into another
  /// dimension (`may_go_on`). It counts only while an `Arrival` waits.
  detour: bool,
  /// The thread that draws the plans of the End, until it was joined.
  drawing: Option<JoinHandle<()>>,
  /// The thread that takes apart what he has left, until it was joined.
  sweeping: Option<JoinHandle<()>>,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Whether he is on a trip, or one was asked for and has not begun.
  pub(super) fn is_away(&self) -> bool {
    self.arrival.is_some()
      || self.dream_trip.is_some()
      || self.leaving.trip.is_some()
  }

  /// Whether a trip through a portal waits, for one who is alive.
  pub(super) fn waits_in_portal(&self) -> bool {
    self.leaving.trip.is_some() && !self.player.dead
  }

  /// Whether a trip waits for what `may_leave_for` asks, that of a dead one
  /// to the place where he wakes among them, and a landing that goes on into
  /// another dimension. No land is made meanwhile.
  ///
  /// The way into the dream counts from the moment in which the disk was
  /// asked. Before that it may wait behind the loading screen, which goes
  /// only when the land is there.
  pub(crate) fn is_leaving(&self) -> bool {
    if self.player.dead {
      return self.pending_respawn && self.dimension != self.wake_dimension();
    }
    let dreams = self.dream_trip.is_some() && self.trip_asked;
    dreams || self.leaving.trip.is_some() || self.goes_on()
  }

  /// Whether a landing waits to go on into another dimension. Nothing but
  /// `finish_arrival` asks for it again, so that runs while no land is made.
  pub(super) fn goes_on(&self) -> bool {
    self.leaving.detour && self.arrival.is_some() && !self.player.dead
  }

  /// Whether a landing whose place is gone can go on into the Overworld in
  /// this step. Whoever is told no sets the `Arrival` again.
  ///
  /// No land is made while it waits (`is_leaving`). The land that is made
  /// round a landing brings new light in each tick, right before this is
  /// asked. So he would wait behind the loading screen until all of it is
  /// there, 10 s and more, and none of it is for him.
  ///
  /// # Errors
  ///
  /// As `may_leave_for`.
  pub(super) fn may_go_on(&mut self) -> Result<bool, GameError> {
    let may = self.may_leave_for(DimensionId::Overworld)?;
    self.leaving.detour = !may;
    if !may {
      // As in `leave_for`. The landing also asks for all of the land round
      // it again, and a worker may have some of that.
      self.recall_land();
    }
    Ok(may)
  }

  /// Forgets that a landing waits to go on, as each landing is looked at
  /// anew (`finish_arrival`).
  pub(super) fn drop_detour(&mut self) {
    self.leaving.detour = false;
  }

  /// Whether the dimension can change to `to` in a short tick:
  ///
  /// - No save is under way. Its copies may still be refused, and a second
  ///   one cannot begin before it is over. By the logs of the owner it takes
  ///   up to a second.
  /// - Hardly any light is left to spread. Land that was just made has some
  ///   for seconds, and all of it has to be done before the land is written
  ///   (R572).
  /// - The plans of the End are drawn, for a trip there.
  ///
  /// Each of them goes on by itself, so whoever is told no asks again in the
  /// next tick.
  ///
  /// # Errors
  ///
  /// As `finish_saving`, and only without a chunk budget.
  ///
  /// # Panics
  ///
  /// As `are_plans_drawn`.
  pub(super) fn may_leave_for(
    &mut self,
    to: DimensionId,
  ) -> Result<bool, GameError> {
    if self.chunk_budget.is_none() {
      self.finish_saving()?;
      return Ok(true);
    }
    // Asked first, so that the thread begins while the rest goes on.
    let drawn = self.are_plans_drawn(to);
    let lit = self.world.light_waiting() <= LIGHT_STEPS_PER_TICK;
    Ok(drawn && lit && self.saving.is_none())
  }

  /// Whether nothing of the dimension `to` has to be worked out first. Only
  /// the End has such plans, and one who is there already does not wait for
  /// them. The first call that finds them missing has a thread draw them,
  /// once in a run of the game.
  ///
  /// # Panics
  ///
  /// When the thread cannot start, or panicked.
  fn are_plans_drawn(&mut self, to: DimensionId) -> bool {
    let opens = to == DimensionId::End && self.dimension != to;
    if !opens || EndPlans::are_drawn() {
      return true;
    }
    match self.leaving.drawing.take() {
      Some(thread) if thread.is_finished() => {
        thread.join().expect("the plans of the End can be drawn");
        true
      }
      Some(thread) => {
        self.leaving.drawing = Some(thread);
        false
      }
      None => {
        let thread = thread::Builder::new()
          .name("end-plans".to_owned())
          .spawn(EndPlans::draw)
          .expect("the thread of the plans starts");
        self.leaving.drawing = Some(thread);
        false
      }
    }
  }

  /// Sends him off through a portal to `to`, where `arrival` ends the trip:
  /// in this step when nothing holds it up, and else as soon as that is over
  /// (`tick_departure`). He is held where he is until then.
  ///
  /// # Errors
  ///
  /// As `may_leave_for` and `depart`.
  pub(super) fn leave_for(
    &mut self,
    to: DimensionId,
    arrival: Arrival,
  ) -> Result<(), GameError> {
    let trip = Departure { to, arrival };
    if self.can_depart(&trip)? {
      return self.depart(trip);
    }
    self.close_menu();
    // He is not ticked any more, so the wind of a glide would go on (R564).
    self.hush();
    self.player.sheltered = true;
    // It comes home now, and the tick of the change does not wait for it.
    self.recall_land();
    self.leaving.trip = Some(trip);
    Ok(())
  }

  /// Tick step before that of the portals: the trip that waits begins once
  /// nothing holds it up any more. It is dropped when he has died, or when
  /// something else has taken him away, and when an arrow that was still in
  /// the air has ended the dragon: her gates are shut then (`gates_shut`).
  ///
  /// # Errors
  ///
  /// As `leave_for`.
  pub(super) fn tick_departure(&mut self) -> Result<(), GameError> {
    let Some(trip) = self.leaving.trip.take() else {
      return Ok(());
    };
    let stays = self.player.dead || self.is_in_shut_gate();
    if stays || self.is_away() {
      self.player.sheltered = false;
      return Ok(());
    }
    if !self.can_depart(&trip)? {
      // Again, since the eyes of one who has just woken at home may have
      // opened in this tick, and that ends the shelter of his way home.
      self.player.sheltered = true;
      self.leaving.trip = Some(trip);
      return Ok(());
    }
    self.depart(trip)
  }

  /// Whether `trip` can begin in this step. One to another place of the same
  /// dimension leaves nothing behind that would be written, so the save that
  /// was begun for it has to be through (`set_out_within`).
  ///
  /// # Errors
  ///
  /// As `may_leave_for`.
  fn can_depart(&mut self, trip: &Departure) -> Result<bool, GameError> {
    let may = self.may_leave_for(trip.to)?;
    Ok(may && (trip.to != self.dimension || !self.is_saving()))
  }

  /// Begins `trip`.
  ///
  /// Has the disk refused the save before a trip inside of the End, he stays
  /// where he is, and the chat has told him why: nothing would be written
  /// until he has landed, and a stack that he has just put into a chest
  /// could be there twice. The portal takes him again once he has stepped
  /// out of it.
  ///
  /// # Errors
  ///
  /// As `set_out`.
  fn depart(&mut self, trip: Departure) -> Result<(), GameError> {
    let Departure { to, arrival } = trip;
    if to != self.dimension {
      return self.set_out(to, arrival);
    }
    self.player.sheltered = false;
    if self.save_retry_in > 0 {
      self.portal_timer.arrived();
    } else {
      self.wait_for(arrival.landing, arrival.target);
    }
    Ok(())
  }

  /// Forgets the trip that waits in a portal, for one who falls asleep or
  /// has died.
  pub(super) fn drop_departure(&mut self) {
    self.leaving.trip = None;
  }

  /// Has a thread take apart what is left of the dimension that he has just
  /// left: its workers, who may still be at their last chunk, and `rest`,
  /// the land that needs no writing and the plans of the old generator. To
  /// give back thousands of chunks takes as long as to load a few.
  ///
  /// # Panics
  ///
  /// When the thread cannot start, and as `end_sweeping`.
  pub(super) fn sweep<T: Send + 'static>(
    &mut self,
    loader: ChunkLoader,
    rest: T,
  ) {
    self.end_sweeping();
    let thread = thread::Builder::new()
      .name("sweep".to_owned())
      .spawn(move || {
        loader.shutdown();
        drop(rest);
      })
      .expect("the thread that sweeps starts");
    self.leaving.sweeping = Some(thread);
  }

  /// Waits until what he left last was taken apart. Between two trips there
  /// are seconds, so it is over long before that.
  ///
  /// # Panics
  ///
  /// When a terrain worker of that dimension had panicked.
  pub(super) fn end_sweeping(&mut self) {
    if let Some(thread) = self.leaving.sweeping.take() {
      thread.join().expect("no terrain worker of the old land panicked");
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;
  use std::time::{Duration, Instant};

  use haiku_content::{BlockKind, Content, DamageSource, DamageType};
  use haiku_core::{Axis, BlockPos, ChunkPos, DimensionHeights, Vec3};
  use haiku_player::RespawnPoint;
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::super::stronghold_fixture::{open, reopen, scratch, stand};
  use super::*;
  use crate::arrival::Landing;

  /// The longest that a test waits for a thread.
  const WAIT: Duration = Duration::from_secs(120);

  /// Where he stands in the tests.
  const FEET: Vec3 = Vec3::new(8.5, 64.0, 8.5);

  /// A session on a new world with a chunk budget, as the window has one, in
  /// which one changed chunk is loaded under him.
  fn in_play(dir: &Path) -> Session {
    let mut session = open(dir);
    session.chunk_budget = Some(Duration::from_millis(6));
    let here = ChunkPos::new(0, 0);
    let mut chunk = Chunk::new(here, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
    session.mark_changed(here);
    stand(&mut session, FEET);
    session
  }

  /// A trip that lands in the cell (100, 50, 0).
  fn somewhere() -> Arrival {
    Arrival {
      target: BlockPos::new(100, 50, 0),
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::EndPlatform,
    }
  }

  /// What a blow of two points takes from him.
  fn strike(session: &mut Session) -> f32 {
    let blow = DamageSource::new(DamageType::PlayerAttack);
    session
      .player
      .hurt(&blow, 2.0, &mut session.world, &mut session.rng)
      .dealt
  }

  #[test]
  fn r720_a_trip_waits_for_a_save_and_he_is_held_and_sheltered() {
    let dir = scratch("r720_waits");
    let mut session = in_play(&dir);
    session.begin_save();
    session
      .leave_for(DimensionId::Nether, somewhere())
      .expect("it waits");
    let waits = |s: &Session| {
      s.dimension() == DimensionId::Overworld
        && !s.arriving()
        && s.is_away()
        && s.is_leaving()
        && s.trip_holds_him()
    };
    assert!(waits(&session));
    assert_eq!(strike(&mut session), 0.0, "nothing hurts him");
    // His eyes open from his last sleep, which ends the shelter of that.
    session.player.sheltered = false;
    session.tick_departure().expect("it waits on");
    assert!(waits(&session), "the save is still under way");
    assert_eq!(strike(&mut session), 0.0, "nothing hurts him now either");
    // No land is asked for meanwhile, though all round him is missing.
    session.update_chunks().expect("nothing is read");
    assert!(session.pending.is_empty());
    session.finish_saving().expect("saves");
    session.tick_departure().expect("it begins");
    assert_eq!(session.dimension(), DimensionId::Nether);
    assert!(session.arriving() && !session.is_leaving());
    assert!(!session.player.sheltered);
    session.end_sweeping();
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_with_nothing_in_the_way_a_trip_begins_in_its_own_step() {
    let dir = scratch("r720_at_once");
    let mut session = in_play(&dir);
    session
      .leave_for(DimensionId::Nether, somewhere())
      .expect("it begins");
    assert_eq!(session.dimension(), DimensionId::Nether);
    // What he left is on its way, and the way back waits for that.
    assert!(session.is_saving());
    session.arrival = None;
    let begun = Instant::now();
    session
      .leave_for(DimensionId::Overworld, somewhere())
      .expect("it waits or begins");
    while session.dimension() == DimensionId::Nether {
      assert!(begun.elapsed() < WAIT, "it never begins");
      session.save_schedule().expect("saves");
      session.tick_departure().expect("no error");
      thread::sleep(Duration::from_millis(1));
    }
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_the_way_into_the_end_waits_until_its_plans_are_drawn() {
    let dir = scratch("r720_plans");
    let mut session = in_play(&dir);
    let begun = Instant::now();
    session
      .leave_for(DimensionId::End, somewhere())
      .expect("it waits or begins");
    while session.dimension() != DimensionId::End {
      assert!(begun.elapsed() < WAIT, "it never begins");
      session.tick_departure().expect("no error");
      thread::sleep(Duration::from_millis(1));
    }
    assert!(EndPlans::are_drawn());
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_a_landing_that_goes_on_elsewhere_has_no_land_made_meanwhile() {
    let dir = scratch("r720_detour");
    let mut session = in_play(&dir);
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the Nether opens");
    assert!(session.saving.is_some(), "nobody has asked the disk yet");
    // The land round his anchor is there, and the anchor is gone.
    let anchor = BlockPos::new(8, 100, 8);
    session.player.respawn = Some(RespawnPoint::anchor(anchor, 0.0));
    let heights = session.world.dimension.heights;
    for x in -2..=2 {
      for z in -2..=2 {
        let mut chunk = Chunk::new(ChunkPos::new(x, z), heights);
        chunk.status = ChunkStatus::Full;
        session.world.insert_chunk(chunk);
      }
    }
    session.arrival = Some(Arrival {
      target: anchor,
      axis: Axis::X,
      candidates: Vec::new(),
      landing: Landing::Spawn,
    });
    session.wait_at_focus();
    session.finish_arrival().expect("it waits");
    let waits = |s: &Session| {
      s.dimension() == DimensionId::Nether && s.arriving() && s.is_leaving()
    };
    assert!(waits(&session), "the land behind him is on its way");
    session.update_chunks().expect("nothing is read");
    assert!(waits(&session) && session.pending.is_empty());
    session.finish_saving().expect("saves");
    session.update_chunks().expect("he goes on");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert!(session.arriving() && !session.is_leaving());
    assert_eq!(session.player.respawn, None);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_an_autosave_that_is_due_in_the_wait_does_not_hold_the_trip_up() {
    let dir = scratch("r720_autosave");
    let mut session = in_play(&dir);
    session.begin_save();
    session
      .leave_for(DimensionId::Nether, somewhere())
      .expect("it waits");
    session.autosave_in = 1;
    session.save_schedule().expect("saves");
    session.finish_saving().expect("saves");
    session.save_schedule().expect("nothing is under way");
    assert!(!session.is_saving(), "no other save has begun");
    session.tick_departure().expect("it begins");
    assert_eq!(session.dimension(), DimensionId::Nether);
    // It comes with the landing.
    assert_eq!(session.autosave_in, 0);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_a_death_and_another_trip_drop_the_one_that_waits() {
    for dies in [true, false] {
      let dir = scratch("r720_dropped");
      let mut session = in_play(&dir);
      session.begin_save();
      session
        .leave_for(DimensionId::Nether, somewhere())
        .expect("it waits");
      if dies {
        session.player.dead = true;
        assert!(!session.trip_holds_him(), "his own tick tells his death");
      } else {
        session.arrival = Some(somewhere());
      }
      session.finish_saving().expect("saves");
      session.tick_departure().expect("nothing begins");
      assert_eq!(session.dimension(), DimensionId::Overworld);
      assert!(!session.waits_in_portal() && !session.player.sheltered);
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r720_one_who_lives_again_at_once_is_not_sent_off() {
    let dir = scratch("r720_lives");
    let mut session = in_play(&dir);
    session.world.rules.immediate_respawn = true;
    session.begin_save();
    session
      .leave_for(DimensionId::Nether, somewhere())
      .expect("it waits");
    session.player_died(String::new(), Vec::new(), 0);
    assert!(!session.is_away() && !session.player.sheltered);
    session.finish_saving().expect("saves");
    session.tick_departure().expect("nothing begins");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r720_a_world_left_while_a_trip_waits_opens_where_he_stood() {
    let dir = scratch("r720_left");
    let mut session = in_play(&dir);
    let lamp = Content::get().blocks.default_state(BlockKind::Glowstone);
    let at = BlockPos::new(3, 70, 3);
    session.begin_save();
    session
      .leave_for(DimensionId::Nether, somewhere())
      .expect("it waits");
    session
      .world
      .set_block(at, lamp, SetBlockFlags::RAW)
      .expect("the cell is loaded");
    session.close().expect("the world is saved");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Overworld);
    assert_eq!(again.player.body.pos, FEET);
    assert!(!again.arriving() && !again.is_away());
    let there = again.save.holds_chunk(at.chunk()).expect("the file reads");
    assert!(there, "what changed in the wait is saved with the rest");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
