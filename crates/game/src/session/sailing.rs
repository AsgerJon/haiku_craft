//! The voyage of an End ship in the session: what wakes her, her clock, the
//! road that is laid before her and taken up behind her, and how she comes
//! home (docs/end_ship_design.md, 4.1, 4.2, 4.5, 7.5 and 16; R605).
//!
//! THE RECORD IS THE TRUTH. `level.end.voyage` names the one ship that is
//! away, what she does and how long she has done it. All else follows from
//! it: her drift (`NearShip::follow`), her look, what is heard. So a load
//! goes on where the level ends, and nothing here keeps a stage of its own.
//!
//! WHO HOLDS HER. Behind the loading screen her clock stands still. While
//! he is aboard she slows down when the land ahead of her is late, and she
//! waits one tick before the end of her way for the sleep that brings him
//! ashore: nobody aboard arrives awake.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_content::{BlockKind, BlockStateId};
use haiku_core::{Aabb, BlockPos, ChunkPos, Drift};
use haiku_gen::{CellBox, GreatShip, ShipPlan};
use haiku_items::{BlockEntity, LOOM_TICKS};
use haiku_save::{Voyage, VoyageStage, CLOCK_PER_TICK, WAKING_TICKS};
use haiku_world::SetBlockFlags;

use super::ship_scene::VOICE_REACH;
use super::voyage::FULL_RINGS;
use super::{block_centre, block_feet, Session};
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::fleet::RANGE_OUT;
use crate::near_ship::NearShip;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// How far ahead of the player the land has to be there while he sails, in
/// ticks (APPROX, R605): 36 blocks at top speed, of which she needs 12 to
/// come to rest.
const AHEAD_TICKS: f64 = 24.0;

/// How near to the lamp of a stone nobody may be when it is taken away, in
/// blocks (APPROX, R605).
const STONE_ROOM: f64 = 8.0;

/// What a loom that starts on a ship at the quay is answered with (section
/// 16.4 of the design).
const SHE_IS_HOME: &str = "She is home. She does not stir.";

/// The reply to `ship wake` and `ship sail` for a ship that cannot leave
/// her pier yet.
const NOT_READY: &str = "The End ship is not in range, or the land round \
her was not looked through yet: stand at her pier and try again";

/// The reply to `ship home` when every ship lies at her pier.
const NONE_AWAY: &str = "No End ship is away from her pier";

/// The reply to `ship home` to one who stands beside a loom at work, which
/// would wake her again in the next tick.
const LOOM_WORKS: &str = "Her loom is at work and would wake her again: \
wait until the wings are ready, or go ashore";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The cells of a stone of the road, with their blocks.
type StoneCells = Vec<(BlockPos, BlockStateId)>;

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Brings the voyage up to this tick (section 4.1 of the design; R605):
  /// it ends when nobody sees the ship any more, its clock goes on, and a
  /// loom at work wakes the ship that the player is aboard. The ships are
  /// here still where the record had them before (`Fleet::settle`).
  pub(super) fn tick_voyage(&mut self) {
    self.end_unseen_voyage();
    self.run_clock();
    self.watch_loom();
  }

  /// Sends the ship of the voyage home when the player is not aboard and
  /// both of her places are out of the range in which ships are kept: the
  /// one where she is seen, and her own pier. So she never appears at a
  /// pier or vanishes from the sky before his eyes.
  fn end_unseen_voyage(&mut self) {
    let Some(voyage) = self.level.end.voyage else {
      return;
    };
    let near = self.fleet.sailing(&voyage);
    let land = self.land_chunk();
    let rim = self.load_radius() + RANGE_OUT;
    let away = near.seen_chunks().distance(land) > rim
      && NearShip::home_distance(&near.ship, land) > rim;
    if away && self.aboard() != Some(voyage.ship) {
      self.leave_ships();
    }
  }

  /// Ends the voyage: the ship lies at her own pier again. A change of
  /// dimension calls it before the End is saved, by whatever way the player
  /// leaves (section 4.1 of the design; R605).
  pub(super) fn leave_ships(&mut self) {
    self.level.end.voyage = None;
  }

  /// Lets the clock of the voyage go on by one tick, or by the part of one
  /// that the land allows (section 4.2 of the design). Behind the loading
  /// screen it stands still.
  ///
  /// In the tick in which the awakening is over she lets go of her pier:
  /// the stage becomes `Sailing` with the clock at 0. No block and no body
  /// changes its place by it.
  fn run_clock(&mut self) {
    let Some(voyage) = self.level.end.voyage else {
      return;
    };
    if self.curtain {
      self.fleet.pace = 0;
      return;
    }
    let next = match voyage.stage {
      VoyageStage::Waking => {
        // He sees the land round her pier, so she can leave at full pace.
        self.fleet.pace = CLOCK_PER_TICK;
        let clock = voyage.clock + CLOCK_PER_TICK;
        if clock < WAKING_TICKS * CLOCK_PER_TICK {
          Voyage { clock, ..voyage }
        } else {
          Voyage {
            stage: VoyageStage::Sailing,
            clock: 0,
            ..voyage
          }
        }
      }
      VoyageStage::Sailing => self.sail_on(voyage),
      VoyageStage::Docked => return,
    };
    self.level.end.voyage = Some(next);
  }

  /// The voyage `voyage` under way, one tick later.
  ///
  /// With nobody aboard she goes by the clock alone. Else her pace falls by
  /// a sixteenth a tick while the land ahead is late, and rises by as much
  /// when it is there. A living player aboard keeps her one tick short of
  /// the end, where she lies still at the quay: only the sleep docks her
  /// then (section 16.3). One who came aboard within that last tick keeps
  /// her where she is.
  ///
  /// The harbour has a ship of its own at its south quay. So one that comes
  /// in there with nobody aboard, or with a dead man, waits in the air far
  /// before the end, and goes home from there when nobody sees her
  /// (docs/dragon_design.md, 9.3; R642).
  fn sail_on(&mut self, voyage: Voyage) -> Voyage {
    let aboard = self.aboard() == Some(voyage.ship);
    let pace = self.fleet.pace;
    self.fleet.pace = if !aboard {
      CLOCK_PER_TICK
    } else if self.land_lies_ahead(&voyage) {
      (pace + 1).min(CLOCK_PER_TICK)
    } else {
      pace.saturating_sub(1)
    };
    let near = self.fleet.sailing(&voyage);
    let end = near.route.ticks() * CLOCK_PER_TICK;
    let last = if aboard && !self.player.dead {
      end - CLOCK_PER_TICK
    } else if near.waits_for_the_quay() {
      near.waiting_clock()
    } else {
      end
    };
    let next = voyage.clock + self.fleet.pace;
    let clock = next.min(voyage.clock.max(last));
    if clock < end {
      Voyage { clock, ..voyage }
    } else {
      Voyage {
        stage: VoyageStage::Docked,
        clock: 0,
        ..voyage
      }
    }
  }

  /// Whether the nine chunks round the place where the player will be seen
  /// in `AHEAD_TICKS` at full pace are `Full`.
  ///
  /// With a very small render distance no chunk so far out is ever `Full`,
  /// and she would lie still for ever. The place is then taken as far ahead
  /// as the load radius lets a chunk become `Full` (APPROX, R605).
  fn land_lies_ahead(&self, voyage: &Voyage) -> bool {
    let route = &self.fleet.sailing(voyage).route;
    let now = f64::from(voyage.clock) / f64::from(CLOCK_PER_TICK);
    let way = route.at(now + AHEAD_TICKS) - route.at(now);
    let there = BlockPos::containing(self.place() + way).chunk();
    let land = self.land_chunk();
    let most = (self.load_radius() - FULL_RINGS - 1).max(0);
    let held = ChunkPos::new(
      there.x.clamp(land.x - most, land.x + most),
      there.z.clamp(land.z - most, land.z + most),
    );
    self.ring_full(held, 1)
  }

  /// Wakes the ship that the player is aboard when her loom is at work, and
  /// ends any other voyage by it (section 4.1 of the design).
  ///
  /// It looks at the state of the loom and at no event, so a crash that
  /// lost the level but kept the chunks loses no scene: the clock begins at
  /// the tick of the work. A ship whose site is not free has no air and
  /// does not wake, and one that is away already only makes wings.
  fn watch_loom(&mut self) {
    let Some(near) = self.fleet.aboard(self.player.body.pos) else {
      return;
    };
    if !near.open || near.voyage(&self.level.end).is_some() {
      return;
    }
    let work_left = self.loom_work(&near.ship);
    if work_left > 0 {
      let clock = (LOOM_TICKS - work_left) * CLOCK_PER_TICK;
      self.level.end.voyage = Some(Voyage {
        ship: near.id(),
        stage: VoyageStage::Waking,
        clock,
      });
    }
  }

  /// The ticks of work that the loom of `ship` has left, 0 when it rests or
  /// is not loaded.
  fn loom_work(&self, ship: &GreatShip) -> u32 {
    match self.block_entities.get(ship.dock_cell(ShipPlan::LOOM)) {
      Some(BlockEntity::WingLoom(loom)) => loom.work_left,
      _ => 0,
    }
  }

  /// Hears of a loom that has just started, in the cell `at`. A ship at the
  /// quay answers one who is aboard, once: her Heart beats, and a line says
  /// that she does not stir (section 4.1 of the design; R605).
  pub(super) fn loom_started(&mut self, at: BlockPos) {
    let docked = |v: &Voyage| v.stage == VoyageStage::Docked;
    let Some(voyage) = self.level.end.voyage.filter(docked) else {
      return;
    };
    let ship = self.fleet.sailing(&voyage).ship;
    // Not for one who lies in the house: the loom goes on by itself with the
    // fruit that is left when the sleep takes the wings out of it.
    let aboard = self.aboard() == Some(voyage.ship);
    if aboard && ship.dock_cell(ShipPlan::LOOM) == at {
      // He stands at the loom, 21 blocks from the Heart, which carries 16.
      let heart = block_centre(ship.dock_cell(ShipPlan::HEART));
      let place = VoicePlace::Toward(heart, VOICE_REACH);
      self.play_sound(Sound::Heartbeat, place);
      self.chat.push(SHE_IS_HOME.to_owned());
    }
  }

  /// Lays the stones of the road that the ship under way has not passed
  /// yet, as their chunks become `Full`, and takes those away that lie
  /// behind her, while the player is aboard her (section 7.5 of the design;
  /// R605).
  ///
  /// The stones are the only ground between the islands, so one that
  /// somebody may need stays for good (`take_stone`).
  pub(super) fn keep_road(&mut self) {
    let sails = |v: &Voyage| v.stage == VoyageStage::Sailing;
    let Some(voyage) = self.level.end.voyage.filter(sails) else {
      return;
    };
    let c = self.world.content();
    let rod = |state: BlockStateId| {
      c.blocks.kind_of(state) == BlockKind::EndRod
    };
    let aboard = self.aboard() == Some(voyage.ship);
    let mut ahead: Vec<StoneCells> = Vec::new();
    let mut passed: Vec<(BlockPos, StoneCells)> = Vec::new();
    for stone in self.fleet.sailing(&voyage).route.stones() {
      let Some(lamp) = self.world.block(stone.lamp) else {
        continue;
      };
      if voyage.ticks() < stone.passed {
        if lamp == BlockStateId::AIR && self.is_full(stone.lamp.chunk()) {
          ahead.push(stone.cells(c));
        }
      } else if aboard && rod(lamp) {
        passed.push((stone.lamp, stone.cells(c)));
      }
    }
    for cells in ahead {
      self.lay_stone(&cells);
    }
    for (lamp, cells) in passed {
      self.take_stone(lamp, &cells);
    }
  }

  /// Takes the stone with these cells and with its lamp at `lamp` away.
  ///
  /// It stays when an entity is within `STONE_ROOM` blocks of the lamp, or
  /// when the box round its cells, 5 by 5 and 4 high, holds anything but
  /// its own cells and air: somebody built on it.
  fn take_stone(
    &mut self,
    lamp: BlockPos,
    cells: &[(BlockPos, BlockStateId)],
  ) {
    let round = CellBox::new(
      [lamp.x - 2, lamp.y - 2, lamp.z - 2],
      [lamp.x + 2, lamp.y + 1, lamp.z + 2],
    );
    let is_bare = |at: BlockPos| {
      self.is_full(at.chunk())
        && self.world.block(at).is_some_and(|now| {
          now == BlockStateId::AIR || cells.contains(&(at, now))
        })
    };
    let room = Aabb::of_body(block_feet(lamp), 1.0, 1.0).inflate(
      STONE_ROOM, STONE_ROOM, STONE_ROOM,
    );
    if !round.cells().all(is_bare) || self.entities.occupied(room) {
      return;
    }
    // The lamp is the last of the cells, and goes before what it stands on.
    for &(at, _) in cells.iter().rev() {
      self
        .world
        .set_block(at, BlockStateId::AIR, SetBlockFlags::DEFAULT)
        .unwrap_or_else(|e| panic!("a cell of a stone {at:?}: {e:?}"));
    }
  }

  /// Plays the voyage: the awakening at its tick, and what is heard aboard
  /// a ship under way (sections 15 and 16.2 of the design; R605). In the
  /// other dimensions and with every ship at rest the hum dies away.
  pub(super) fn play_voyage(&mut self) {
    let away = self.level.end.voyage.filter(|_| self.fleet.in_end);
    let Some(voyage) = away else {
      self.tick_ship_sounds(None);
      return;
    };
    let near = self.fleet.sailing(&voyage);
    let (ship, ticks) = (near.ship, near.route.ticks());
    let speed = near.drift.speed().length();
    match voyage.stage {
      VoyageStage::Waking => {
        self.tick_awakening(&ship, voyage.ticks());
        self.tick_ship_sounds(None);
      }
      VoyageStage::Sailing => {
        let sailing = (&ship, voyage.ticks(), ticks, speed);
        self.tick_ship_sounds(Some(sailing));
      }
      VoyageStage::Docked => self.tick_ship_sounds(None),
    }
  }

  /// Marks the place of a death aboard an End ship where it will be found:
  /// at her pier, to which she goes back as he leaves the End (section 4.5
  /// of the design; R605). When `lost` says that he dropped anything, the
  /// chat tells where it lies.
  pub(super) fn mark_death_aboard(&mut self, lost: bool) {
    let own = self.player.body.pos;
    if !self.fleet.holds(own) {
      return;
    }
    let at_pier = BlockPos::containing(own + Drift::MOORED.now);
    self.player.last_death = Some(at_pier);
    let Some(near) = self.fleet.aboard(own).filter(|_| lost) else {
      return;
    };
    let BlockPos { x, z, .. } = near.ship.mooring();
    self.chat.push(format!(
      "Your things lie aboard the ship. She has gone back to her pier at \
{x}, {z}."
    ));
  }

  /// `ship wake`: starts the awakening of `ship` at its first tick, without
  /// her loom (R605).
  ///
  /// # Errors
  ///
  /// `Failed` when she cannot leave her pier (`ready_ship`).
  pub(super) fn wake_ship(
    &mut self,
    ship: &GreatShip,
  ) -> Result<CommandOutput, CommandError> {
    self.ready_ship(ship)?;
    self.send_ship(ship, VoyageStage::Waking, 0);
    Ok(CommandOutput::line(format!(
      "The End ship wakes. She lets go of her pier in {WAKING_TICKS} ticks"
    )))
  }

  /// `ship sail <ticks>`: puts `ship` so many ticks into her way (R605). She
  /// gathers pace from rest, once the land is there.
  ///
  /// # Errors
  ///
  /// `Failed` when she cannot leave her pier (`ready_ship`), and when her
  /// way is over before that tick.
  pub(super) fn sail_ship(
    &mut self,
    ship: &GreatShip,
    ticks: u32,
  ) -> Result<CommandOutput, CommandError> {
    let whole = self.ready_ship(ship)?.route.ticks();
    if ticks >= whole {
      return Err(CommandError::Failed(format!(
        "Her way to the harbour is over after {whole} ticks"
      )));
    }
    let clock = ticks * CLOCK_PER_TICK;
    self.send_ship(ship, VoyageStage::Sailing, clock);
    Ok(CommandOutput::line(format!(
      "The End ship is {ticks} of {whole} ticks on her way to the harbour"
    )))
  }

  /// `ship home`: ends the voyage, so that the ship that is away lies at her
  /// pier again, with whoever is aboard (R605).
  ///
  /// # Errors
  ///
  /// `Failed` when none is away, and when the player is aboard and her loom
  /// is at work, which would wake her in the next tick.
  pub(super) fn send_home(&mut self) -> Result<CommandOutput, CommandError> {
    let Some(voyage) = self.level.end.voyage else {
      return Err(CommandError::Failed(NONE_AWAY.to_owned()));
    };
    let ship = self.fleet.sailing(&voyage).ship;
    if self.aboard() == Some(voyage.ship) && self.loom_work(&ship) > 0 {
      return Err(CommandError::Failed(LOOM_WORKS.to_owned()));
    }
    self.leave_ships();
    self.fleet.settle(&self.level.end);
    let at = ship.mooring();
    Ok(CommandOutput::line(format!(
      "The End ship lies at her pier again, at {} {} {}",
      at.x, at.y, at.z
    )))
  }

  /// `ship` as she lies in range, with a site that is free. Without the
  /// answer of her site she has no air, and one who falls off her could not
  /// come back aboard.
  ///
  /// # Errors
  ///
  /// `Failed` when she is out of range or her site has no answer yet.
  fn ready_ship(&self, ship: &GreatShip) -> Result<&NearShip, CommandError> {
    let near = self.fleet.ship(ship.id());
    near
      .filter(|near| near.shown && near.open)
      .ok_or_else(|| CommandError::Failed(NOT_READY.to_owned()))
  }

  /// Makes the voyage that of `ship` at this clock of `stage`, by a command.
  /// She stands there at once, and a ship that was away is home.
  fn send_ship(&mut self, ship: &GreatShip, stage: VoyageStage, clock: u32) {
    self.level.end.voyage = Some(Voyage {
      ship: ship.id(),
      stage,
      clock,
    });
    self.fleet.pace = 0;
    self.fleet.settle(&self.level.end);
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{Content, ItemKind, RockKind};
  use haiku_core::{ChunkRect, DimensionId, Direction, Vec3};
  use haiku_gen::{ShipRoute, HARBOUR_SHIP};
  use haiku_items::{ItemStack, WingLoom};
  use haiku_world::{Chunk, ChunkStatus};

  use super::super::stronghold_fixture::{open, scratch, stand};
  use super::*;
  use crate::command::Command;

  /// A session in the End in which no tick has run and no land is loaded,
  /// and the two ships nearest to the origin, whose sites are free. The
  /// player stands on the deck of the first one.
  fn on_deck(tag: &str) -> (Session, [GreatShip; 2]) {
    let mut session = open(&scratch(tag));
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship_but = |skip: &[ChunkPos]| {
      let ship = session.generator.great_ship_nearest(0, 0, skip);
      ship.expect("ships lie within reach")
    };
    let one = ship_but(&[]);
    let two = ship_but(&[one.id()]);
    for ship in [one, two] {
      session.level.end.sites.push((ship.id(), true));
    }
    board(&mut session, &one);
    (session, [one, two])
  }

  /// Sets the player down at `feet`, and has the fleet look who is near.
  fn place(session: &mut Session, feet: Vec3) {
    stand(session, feet);
    let reach = session.load_radius();
    let end = &session.level.end;
    session.fleet.gather(&session.generator, end, feet, reach);
  }

  /// Sets the player on the deck of `ship`.
  fn board(session: &mut Session, ship: &GreatShip) {
    place(session, block_feet(ship.dock_cell(ShipPlan::DECK_START)));
  }

  /// Gives `ship` a loom with so many ticks of work left.
  fn put_loom(session: &mut Session, ship: &GreatShip, work_left: u32) {
    let at = ship.dock_cell(ShipPlan::LOOM);
    session.block_entities.remove(at);
    let loom = WingLoom {
      work_left,
      ..WingLoom::new()
    };
    let entity = BlockEntity::WingLoom(Box::new(loom));
    session.block_entities.insert(at, entity);
  }

  /// Makes the voyage that of `ship` at `clock` of `stage`.
  fn set_voyage(
    session: &mut Session,
    ship: &GreatShip,
    stage: VoyageStage,
    clock: u32,
  ) {
    session.send_ship(ship, stage, clock);
  }

  /// The stage and the clock of the voyage, if any.
  fn state(session: &Session) -> Option<(VoyageStage, u32)> {
    session.level.end.voyage.map(|v| (v.stage, v.clock))
  }

  /// The ticks of the whole way of `ship`.
  fn whole_way(session: &Session, ship: &GreatShip) -> u32 {
    let near = session.fleet.ship(ship.id()).expect("she is in range");
    near.route.ticks()
  }

  /// Runs the command `line`.
  fn command(
    session: &mut Session,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
  }

  #[test]
  fn r605_a_loom_at_work_wakes_the_ship_he_is_aboard_at_its_tick() {
    let (mut session, [ship, _]) = on_deck("r605_watch");
    session.tick_voyage();
    assert_eq!(state(&session), None, "nobody has used her loom");
    put_loom(&mut session, &ship, 0);
    session.tick_voyage();
    assert_eq!(state(&session), None, "her loom rests");
    // With nobody aboard a loom only makes wings.
    put_loom(&mut session, &ship, 250);
    place(&mut session, block_feet(ship.mooring()));
    session.tick_voyage();
    assert_eq!(state(&session), None);
    // So it does on a ship whose site has no answer yet.
    session.level.end.sites.clear();
    board(&mut session, &ship);
    session.tick_voyage();
    assert_eq!(state(&session), None);
    session.level.end.sites.push((ship.id(), true));
    board(&mut session, &ship);
    session.tick_voyage();
    let woken = |tick: u32| Some((VoyageStage::Waking, tick * 16));
    assert_eq!(state(&session), woken(150), "150 of its 400 ticks are over");
    // From there on the clock goes by itself, whatever the loom does.
    session.tick_voyage();
    assert_eq!(state(&session), woken(151));
    put_loom(&mut session, &ship, 400);
    session.tick_voyage();
    assert_eq!(state(&session), woken(152));
  }

  #[test]
  fn r605_a_second_ship_wakes_while_the_first_lies_at_the_quay() {
    let (mut session, [one, two]) = on_deck("r605_second");
    let docked = VoyageStage::Docked;
    set_voyage(&mut session, &one, docked, 0);
    let drift_of = |session: &Session, ship: &GreatShip| {
      session.fleet.ship(ship.id()).expect("she is in range").drift
    };
    assert_ne!(drift_of(&session, &one), Drift::MOORED);
    // Her own loom only makes wings now.
    put_loom(&mut session, &one, 400);
    session.watch_loom();
    assert_eq!(state(&session), Some((docked, 0)));
    // That of the next ship wakes her, and the first is home at once.
    board(&mut session, &two);
    put_loom(&mut session, &two, 400);
    session.watch_loom();
    let voyage = session.level.end.voyage.expect("the second one wakes");
    assert_eq!(voyage.ship, two.id());
    assert_eq!((voyage.stage, voyage.clock), (VoyageStage::Waking, 0));
    session.fleet.follow(&session.level.end);
    assert_eq!(drift_of(&session, &one), Drift::MOORED);
    assert_eq!(drift_of(&session, &two), Drift::MOORED);
  }

  #[test]
  fn r605_a_loom_that_starts_at_the_quay_is_answered_with_a_line() {
    let (mut session, [ship, other]) = on_deck("r605_answer");
    let loom = ship.dock_cell(ShipPlan::LOOM);
    let heard = |session: &mut Session, at: BlockPos| {
      let before = session.sound_count;
      session.loom_started(at);
      let lines = std::mem::take(&mut session.chat);
      (session.sound_count - before, lines)
    };
    session.chat.clear();
    let nothing = (0, Vec::new());
    assert_eq!(heard(&mut session, loom), nothing, "at her pier");
    set_voyage(&mut session, &ship, VoyageStage::Sailing, 160);
    assert_eq!(heard(&mut session, loom), nothing, "under way");
    set_voyage(&mut session, &ship, VoyageStage::Docked, 0);
    let answer = (1, vec![SHE_IS_HOME.to_owned()]);
    assert_eq!(heard(&mut session, loom), answer);
    let hers = other.dock_cell(ShipPlan::LOOM);
    assert_eq!(heard(&mut session, hers), nothing, "that of another ship");
    // One who is ashore, as he who wakes in the house, hears nothing of it.
    let ashore = session.generator.harbour_plan().bedside();
    stand(&mut session, block_feet(ashore));
    assert_eq!(heard(&mut session, loom), nothing, "nobody is aboard");
  }

  #[test]
  fn r605_the_clock_goes_by_the_land_the_curtain_and_who_is_aboard() {
    let (mut session, [ship, _]) = on_deck("r605_clock");
    let sails = VoyageStage::Sailing;
    let end = whole_way(&session, &ship) * CLOCK_PER_TICK;
    // No land is there, so her pace falls by a sixteenth a tick to nothing.
    set_voyage(&mut session, &ship, sails, 8_000);
    session.fleet.pace = CLOCK_PER_TICK;
    let mut clock = 8_000;
    for tick in 1..=20_u32 {
      session.run_clock();
      let pace = CLOCK_PER_TICK.saturating_sub(tick);
      clock += pace;
      assert_eq!(session.fleet.pace, pace, "tick {tick}");
      assert_eq!(state(&session), Some((sails, clock)), "tick {tick}");
    }
    assert_eq!(clock, 8_120, "7 ticks and a half to come to rest");
    // Behind the loading screen nothing goes on, whatever she does.
    session.curtain = true;
    for (stage, clock) in [(VoyageStage::Waking, 800), (sails, 8_000)] {
      set_voyage(&mut session, &ship, stage, clock);
      session.fleet.pace = 5;
      session.run_clock();
      assert_eq!(session.fleet.pace, 0);
      assert_eq!(state(&session), Some((stage, clock)));
    }
    session.curtain = false;
    // He who is aboard keeps her one tick short of the end, or where she
    // was when he came.
    for (from, to) in [(20, 16), (16, 16), (7, 7)] {
      set_voyage(&mut session, &ship, sails, end - from);
      session.fleet.pace = CLOCK_PER_TICK;
      session.run_clock();
      assert_eq!(state(&session), Some((sails, end - to)), "{from}");
    }
    // With nobody aboard she goes by the clock alone, land or no land.
    place(&mut session, block_feet(ship.mooring()));
    set_voyage(&mut session, &ship, sails, end - 20);
    session.run_clock();
    assert_eq!(session.fleet.pace, CLOCK_PER_TICK);
    assert_eq!(state(&session), Some((sails, end - 4)));
    for _ in 0..3 {
      session.run_clock();
      assert_eq!(state(&session), Some((VoyageStage::Docked, 0)));
    }
  }

  #[test]
  fn r605_a_voyage_ends_when_both_of_her_places_are_out_of_range() {
    let (mut session, [ship, _]) = on_deck("r605_range");
    let clock = whole_way(&session, &ship) / 2 * CLOCK_PER_TICK;
    let sails = VoyageStage::Sailing;
    let deck = block_feet(ship.dock_cell(ShipPlan::DECK_START));
    set_voyage(&mut session, &ship, sails, clock);
    let seen = deck + session.eye_drift().now + Vec3::new(0.0, 90.0, 0.0);
    let far = Vec3::new(0.5, 90.0, 200_000.5);
    for (feet, ends) in [
      (deck, false),
      (block_feet(ship.mooring()), false),
      (seen, false),
      (far, true),
    ] {
      set_voyage(&mut session, &ship, sails, clock);
      place(&mut session, feet);
      session.end_unseen_voyage();
      assert_eq!(session.level.end.voyage.is_none(), ends, "{feet:?}");
    }
  }

  #[test]
  fn r605_stones_are_laid_ahead_and_taken_away_behind_her() {
    let c = Content::get();
    let (mut session, [ship, _]) = on_deck("r605_road");
    let route = session.generator.ship_route(&ship);
    let stone = &route.stones()[route.stones().len() / 2];
    let (lamp, cells) = (stone.lamp, stone.cells(c));
    let heights = session.world.dimension.heights;
    for pos in ChunkRect::around(lamp.chunk(), 1).positions() {
      let mut chunk = Chunk::new(pos, heights);
      chunk.status = ChunkStatus::Full;
      session.world.insert_chunk(chunk);
    }
    // How many of its cells are as the stone has them.
    let lies = |session: &Session| {
      let there = cells.iter();
      there
        .filter(|(at, want)| session.world.block(*at) == Some(*want))
        .count()
    };
    let before = (stone.passed - 1) * CLOCK_PER_TICK;
    let after = stone.passed * CLOCK_PER_TICK;
    let sails = VoyageStage::Sailing;
    set_voyage(&mut session, &ship, sails, before);
    session.keep_road();
    assert_eq!(lies(&session), cells.len(), "it lies before her");
    session.keep_road();
    assert_eq!(lies(&session), cells.len(), "and stays");
    // She has passed it, and somebody may need it.
    set_voyage(&mut session, &ship, sails, after);
    place(&mut session, block_feet(ship.mooring()));
    session.keep_road();
    assert_eq!(lies(&session), cells.len(), "he is not aboard");
    board(&mut session, &ship);
    let stick = ItemStack::of(ItemKind::Stick, 1, c);
    let beside = block_feet(lamp.add(-7, 0, 0));
    let id = session.entities.throw_item(stick, beside, Vec3::ZERO, None);
    session.keep_road();
    assert_eq!(lies(&session), cells.len(), "a thing is near it");
    session.entities.remove(id).expect("it was thrown");
    let built =
      c.blocks.default_state(BlockKind::Rock(RockKind::Cobblestone));
    for at in [lamp.add(1, 0, 1), lamp.add(2, 1, -2), lamp.add(-2, -2, 2)] {
      let set = |session: &mut Session, state: BlockStateId| {
        let flags = SetBlockFlags::DEFAULT;
        session.world.set_block(at, state, flags).expect("it is loaded");
      };
      set(&mut session, built);
      session.keep_road();
      assert_eq!(lies(&session), cells.len(), "somebody built at {at:?}");
      set(&mut session, BlockStateId::AIR);
    }
    session.keep_road();
    for (at, _) in &cells {
      let now = session.world.block(*at);
      assert_eq!(now, Some(BlockStateId::AIR), "{at:?} is left");
    }
    // Behind her none is laid again.
    session.keep_road();
    assert_eq!(session.world.block(lamp), Some(BlockStateId::AIR));
  }

  #[test]
  fn r605_ship_wake_sail_and_home_set_the_voyage_or_say_why_not() {
    let (mut session, [ship, _]) = on_deck("r605_ship_ops");
    let failed = |text: &str| -> Result<CommandOutput, CommandError> {
      Err(CommandError::Failed(text.to_owned()))
    };
    assert_eq!(command(&mut session, "ship home"), failed(NONE_AWAY));
    command(&mut session, "ship wake").expect("she wakes");
    assert_eq!(state(&session), Some((VoyageStage::Waking, 0)));
    assert_eq!(session.eye_drift(), Drift::MOORED);
    // She stands there at once and is at rest: nobody gets a speed by it.
    session.fleet.pace = 9;
    command(&mut session, "ship sail 900").expect("she sails");
    let clock = 900 * CLOCK_PER_TICK;
    assert_eq!(state(&session), Some((VoyageStage::Sailing, clock)));
    let route = session.generator.ship_route(&ship);
    let now = Drift::MOORED.now + route.at(900.0);
    assert_eq!(session.eye_drift(), Drift { prev: now, now });
    assert_eq!(session.fleet.pace, 0);
    let line = format!("ship sail {}", route.ticks());
    let refused = command(&mut session, &line);
    assert!(refused.is_err(), "her way is over by then: {refused:?}");
    assert_eq!(state(&session), Some((VoyageStage::Sailing, clock)));
    // A loom at work would wake her again in the next tick.
    put_loom(&mut session, &ship, 100);
    assert_eq!(command(&mut session, "ship home"), failed(LOOM_WORKS));
    put_loom(&mut session, &ship, 0);
    command(&mut session, "ship home").expect("she comes home");
    assert_eq!(state(&session), None);
    assert_eq!(session.eye_drift(), Drift::MOORED);
    // Without the answer of her site she cannot leave.
    session.level.end.sites.clear();
    board(&mut session, &ship);
    for line in ["ship wake", "ship sail 0"] {
      assert_eq!(command(&mut session, line), failed(NOT_READY), "{line}");
    }
  }

  #[test]
  fn r642_a_ship_that_comes_in_to_the_east_waits_for_the_quay() {
    let (mut session, _) = on_deck("r642_east");
    let harbour = session.generator.harbour().centre();
    let (x, z) = (harbour.x - 3_000, harbour.z);
    let ship = session.generator.great_ship_nearest(x, z, &[]);
    let ship = ship.expect("a ship in the west of the harbour");
    assert_eq!(ship.heading(), Direction::East);
    session.level.end.sites.push((ship.id(), true));
    let ashore = block_feet(ship.mooring());
    place(&mut session, ashore);
    let sails = VoyageStage::Sailing;
    let whole = whole_way(&session, &ship);
    let end = whole * CLOCK_PER_TICK;
    let wait =
      (whole - ShipRoute::SLEEP_BEFORE_END) * CLOCK_PER_TICK;
    // With nobody aboard she comes so far and no farther.
    set_voyage(&mut session, &ship, sails, wait - 20);
    session.run_clock();
    assert_eq!(state(&session), Some((sails, wait - 4)));
    for _ in 0..5 {
      session.run_clock();
      assert_eq!(state(&session), Some((sails, wait)));
    }
    // So she does with a dead man, and one who dies nearer to the quay keeps
    // her where she is.
    board(&mut session, &ship);
    session.player.dead = true;
    for (from, to) in [(wait - 4, wait), (wait + 160, wait + 160)] {
      set_voyage(&mut session, &ship, sails, from);
      session.fleet.pace = CLOCK_PER_TICK;
      session.run_clock();
      assert_eq!(state(&session), Some((sails, to)), "from {from}");
    }
    // Who is alive is asleep by then, and nothing holds her but the end.
    session.player.dead = false;
    set_voyage(&mut session, &ship, sails, end - 20);
    session.fleet.pace = CLOCK_PER_TICK;
    session.run_clock();
    assert_eq!(state(&session), Some((sails, end - CLOCK_PER_TICK)));
  }

  #[test]
  fn r642_the_harbours_own_ship_ends_her_way_out_with_nobody_aboard() {
    let (mut session, _) = on_deck("r642_out");
    let ship = session.generator.great_ship(HARBOUR_SHIP);
    let ship = ship.expect("the harbour has a ship");
    session.level.end.sites.push((ship.id(), true));
    place(&mut session, block_feet(ship.mooring()));
    let end = whole_way(&session, &ship) * CLOCK_PER_TICK;
    assert_eq!(end, 2_400 * CLOCK_PER_TICK);
    set_voyage(&mut session, &ship, VoyageStage::Sailing, end - 20);
    session.run_clock();
    session.run_clock();
    assert_eq!(state(&session), Some((VoyageStage::Docked, 0)));
  }
}
