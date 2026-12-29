//! The way into the dream and out of it (docs/aether_design.md, 8 and 9;
//! R618). A sleep in a bed of the land, the sleep aboard an End ship and a
//! command lead into the house of the dream. The bath, the bed of the house,
//! a fall off the island and a command lead home.
//!
//! ONE PLACE SETS OUT, `tick_dream_trip`, and in one order: his hands are
//! emptied, the disk is asked, the ship gives him what is his, the level
//! says that he dreams, the dimension changes. So wherever the game ends,
//! the files hold one of these moments whole, and none of them loses what
//! he carries. A disk that refuses is found out before anything has changed
//! hands, and he stays where he is.
//!
//! THE DISK TAKES ITS TIME (R704). It is asked in the first tick of the full
//! colour, and it answers some ticks later, half a second as a rule. The
//! picture goes on meanwhile, and he is held and sheltered. All the rest
//! happens in the one tick after that, and is written behind him.
//!
//! NOBODY IS LOST ON THE WAY. The level says that he dreams from the first
//! write on, and a world that is left in the black opens in the house. Home
//! he goes by a list that ends with the spawn of the world, and until he has
//! landed the files have him in the dream.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_content::{BedPart, BlockKind, ItemKind, PropertyKey};
use haiku_core::{BlockPos, DimensionId, Direction, Rgb};
use haiku_gen::AetherPlan;
use haiku_items::{BlockEntity, ItemStack};
use haiku_player::{
  waking_spot, world_spawn_spot, RespawnKind, RespawnPoint,
};
use haiku_save::{DreamWay, VoyageStage};

use super::ship_cmd::yaw_to;
use super::sleep::{BLACK, WHITE};
use super::travel::block_feet;
use super::{Session, MAX_SKIPPABLE_PERCENT};
use crate::arrival::{Arrival, Landing};
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::dream_op::DreamOp;
use crate::dream_trip::DreamTrip;
use crate::drowsiness::Drowsiness;
use crate::game_error::GameError;
use crate::wake_at::WakeAt;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The line of the first dream for one who sailed into it
/// (docs/aether_design.md, 5.3, as all the lines here; APPROX, R618).
const SLEPT_THE_WAY: &str =
  "You slept the whole way. This is not the harbour.";

/// The line of the first dream for anybody else (APPROX, R618).
const YOU_SLEEP: &str = "You sleep, and you know that you sleep.";

/// The lines of the second dream to the tenth (APPROX, R618).
const DREAMS: [&str; 9] = [
  "The same house. Somebody has kept the fire.",
  "There is a third flower by the path.",
  "The clouds have moved on. The house has not.",
  "Far out, a horn is blown.",
  "The bath is warm.",
  "Somebody has swept the doorstep.",
  "The moon has not risen any further.",
  "You dreamed of a bell, or it rang.",
  "Ten dreams, and ten flowers by the path.",
];

/// The lines of all later dreams, in turn (APPROX, R618).
const LATER_DREAMS: [&str; 6] = [
  "The clouds have moved on. The house has not.",
  "The bath is warm.",
  "Somebody has swept the doorstep.",
  "The moon has not risen any further.",
  "You are back.",
  "The cake is still whole.",
];

/// He wakes, and the night is over (APPROX, R618).
const GOOD_MORNING: &str = "Good morning.";

/// He wakes, and there was no night to end (APPROX, R618).
const YOU_ARE_AWAKE: &str = "You are awake.";

/// He wakes in the Nether (APPROX, R618).
const AWAKE_IN_THE_NETHER: &str =
  "You are awake. Here it is always the same hour.";

/// He wakes at the spawn of the world (APPROX, R618).
const AWAKE_AT_THE_SPAWN: &str = "You are awake, where it all began.";

/// He fell off the island, and it led him home (APPROX, R618).
const FELL_AND_WOKE: &str = "You fell, and woke up.";

/// He fell off the island in his first dream (APPROX, R618).
const FELL_AND_STAYS: &str = "You fell, and the house was there again.";

/// The bed or the anchor that he picked is not there any more (APPROX,
/// R618).
const PLACE_IS_GONE: &str = "That place is gone. You wake in another.";

/// He uses a bed in his first dream (APPROX, R618).
const ONLY_THE_BATH: &str = "You are asleep already. The bath wakes you.";

/// The answer to `dream` in the dream (APPROX, R618).
const ASLEEP_ALREADY: &str = "You are asleep already.";

/// The chest of gear has the wings that his bag had no room for (APPROX,
/// R618).
const WINGS_IN_THE_CHEST: &str =
  "Your new wings lie in the chest by the bed.";

/// The wings found no room there either (APPROX, R618).
const WINGS_OUTSIDE: &str = "Something lies on the doorstep.";

/// The disk refuses to write as he falls asleep (APPROX, R618).
const NO_DREAM: &str = "You slept without a dream.";

/// The disk refuses to write as he wakes (APPROX, R618).
const CANNOT_WAKE: &str =
  "You cannot wake yet: the disk refuses to write.";

/// The answer to a command that would begin a trip while one waits, or for
/// a dead player (APPROX, R618).
const NOT_NOW: &str = "You cannot do that now.";

/// The sky darkening from which on one can fall asleep, as
/// `Player::start_sleeping` has it (L4109): who wakes when it is so dark
/// wakes in the morning.
const DARK_ENOUGH: u8 = 4;

/// The blocks of a fall in which the picture turns white (APPROX, R618).
const FADE_BLOCKS: f64 = 10.0;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The line that is told in the dream of the number `dreams`, which began
/// aboard an End ship when `by_ship` says so.
fn line_of(dreams: u32, by_ship: bool) -> &'static str {
  let nth = usize::try_from(dreams).expect("a u32 fits a usize");
  match nth {
    0 | 1 if by_ship => SLEPT_THE_WAY,
    0 | 1 => YOU_SLEEP,
    2..=10 => DREAMS[nth - 2],
    _ => LATER_DREAMS[(nth - 11) % LATER_DREAMS.len()],
  }
}

/// The dimension in which the place `at` lies.
fn dimension_of(at: WakeAt) -> DimensionId {
  match at {
    WakeAt::Home(dimension, _) => dimension,
    WakeAt::WorldSpawn => DimensionId::Overworld,
  }
}

impl Session {
  /// Tick step after that of the bath: the trip that waits, once one full
  /// frame of its colour was shown (docs/aether_design.md, 8.1). First it
  /// asks the disk, and when that has taken the world and nothing else holds
  /// a change of dimension up, it begins (8.5; R704). A dead one makes no
  /// trip: his own tick tells his death and drops it.
  ///
  /// Without a chunk budget all of it happens in one tick, as
  /// `may_leave_for` has it.
  ///
  /// # Errors
  ///
  /// `GameError::Save` as `begin_dream_trip`, and as `may_leave_for`.
  pub(super) fn tick_dream_trip(&mut self) -> Result<(), GameError> {
    let Some(trip) = self.dream_trip else {
      return Ok(());
    };
    let covered =
      matches!(self.slumber.stage, Drowsiness::Black(tick) if tick > 0);
    if !covered || self.player.dead {
      return Ok(());
    }
    if !self.trip_asked {
      self.ask_the_disk();
    }
    let to = match trip {
      DreamTrip::Into(_) => DimensionId::Aether,
      DreamTrip::Home(at) => dimension_of(at),
    };
    if !self.may_leave_for(to)? || self.is_saving() {
      return Ok(());
    }
    self.begin_dream_trip(trip)
  }

  /// The first two steps of a trip (docs/aether_design.md, 8.5): his hands
  /// are emptied, so that nothing is held in a screen when it is saved, and
  /// a save begins, which tells whether the disk takes anything.
  ///
  /// From here on he is sheltered. He is not ticked, and a creature beside
  /// his bed could strike him otherwise while the save goes on. What still
  /// changes in the land after its copy is in the closing step of that save,
  /// and what changes after that goes with the land behind him. Of his own
  /// nothing changes any more.
  fn ask_the_disk(&mut self) {
    self.trip_asked = true;
    self.empty_hands();
    self.player.sheltered = true;
    self.save_retry_in = 0;
    self.begin_save();
  }

  /// Sets out on `trip`, now that the save of `ask_the_disk` is over, all in
  /// this tick (docs/aether_design.md, 8.5; R618, R704). When it was refused
  /// he stays, and nothing has changed yet. The steps that follow are those
  /// of `set_out_into_the_dream` and `set_out_home`.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a save fails for another reason than the disk.
  fn begin_dream_trip(&mut self, trip: DreamTrip) -> Result<(), GameError> {
    if self.save_retry_in > 0 {
      self.stay_here(trip);
      return Ok(());
    }
    match trip {
      DreamTrip::Into(way) => self.set_out_into_the_dream(way),
      DreamTrip::Home(at) => self.set_out_home(at),
    }
  }

  /// Puts down whatever he holds or does. What lies in a screen goes back
  /// into his bag, a sleeper leaves his bed, which is free then before its
  /// chunk is written, and a rider his boat. An Ender Pearl in flight is
  /// taken away, or it would fetch him back. He is not ticked until he has
  /// landed, so the wind of a glide would go on (R564), and the horn of a
  /// ship would sound in the black.
  pub(super) fn empty_hands(&mut self) {
    self.close_menu();
    self.player.sign_edit = None;
    self.reading = None;
    self.player.wake_up(&mut self.world);
    self.player.leave_boat(&self.world);
    self.player.mining = None;
    self.entities.forget_pearls();
    self.hush();
    self.audio.end_clips();
  }

  /// The disk has refused, so he does not go on `trip` (8.5, step 2). The
  /// error of a change of dimension would end the game instead, each time
  /// that he tries.
  ///
  /// From a bed the night is over as it always was. Aboard, the ship lies
  /// one tick short of the end, and he grows tired anew. In the dream the
  /// bath rests, and who fell stands on the doorstep and does not fall on.
  fn stay_here(&mut self, trip: DreamTrip) {
    self.dream_trip = None;
    self.trip_asked = false;
    let fell = self.slumber.fell;
    self.uncover();
    match trip {
      DreamTrip::Into(DreamWay::Bed) => {
        self.end_the_night();
        self.chat.push(NO_DREAM.to_owned());
      }
      DreamTrip::Into(DreamWay::Command) => {
        self.chat.push(NO_DREAM.to_owned());
      }
      DreamTrip::Into(DreamWay::Ship) => {}
      DreamTrip::Home(_) => {
        self.chat.push(CANNOT_WAKE.to_owned());
        self.rest_bath();
        if fell || self.player.body.pos.y < AetherPlan::FADES_UNDER {
          self.set_on_doorstep();
        }
      }
    }
  }

  /// Steps 3 to 6 of the way into the dream (8.5): what belongs to the ship,
  /// the word in the level that he dreams, the change of dimension, and the
  /// black, which that has taken away.
  ///
  /// When the ship has given him something, level and player are written
  /// before the land (`WorldSave::lead_with`; R704). The loom on the disk is
  /// that of the save that has just ended, so a crash behind any of the
  /// files finds the wings in his bag, or owed to him, or still in the loom,
  /// at worst twice and never gone.
  ///
  /// # Errors
  ///
  /// As `set_out`.
  fn set_out_into_the_dream(
    &mut self,
    way: DreamWay,
  ) -> Result<(), GameError> {
    let given = self.leave_the_ship();
    self.level.dream.now = Some(way);
    if given {
      self.sync_level();
      self.save.lead_with(&self.level, &self.player);
    }
    self.set_out(DimensionId::Aether, Arrival::into_the_dream())?;
    self.cover(BLACK, 2);
    Ok(())
  }

  /// What the ship of the voyage does as he leaves her in his sleep (8.3).
  /// One that sails lies at the quay from then on. The master's cabin opens,
  /// and the new wings change hands. Returns whether that was so.
  ///
  /// It asks the voyage and not the way of the trip: `dream` may be typed
  /// anywhere. On foot, in another dimension, and aboard a ship that is
  /// still waking, nothing happens to any ship.
  pub(super) fn leave_the_ship(&mut self) -> bool {
    let Some(voyage) = self.level.end.voyage else {
      return false;
    };
    if self.aboard() != Some(voyage.ship) {
      return false;
    }
    match voyage.stage {
      VoyageStage::Waking => return false,
      VoyageStage::Sailing => self.dock_ship(),
      VoyageStage::Docked => {}
    }
    let ship = self
      .generator
      .great_ship(voyage.ship)
      .expect("the ship of the voyage is one of this world");
    self.open_cabin(&ship);
    self.take_new_wings(&ship);
    true
  }

  /// Steps 4 to 6 of the way home (8.5): the homes go that are gone for
  /// sure, the dimension changes to that of `at`, and it is white again.
  ///
  /// He is sheltered from here on. The creatures round his bed are ticked
  /// as soon as their chunks are there, and he waits among them unseen for
  /// the rest of the land. Nor does he pick up what lies there: the place
  /// may be gone, and its chunk is then written long before he is.
  ///
  /// # Errors
  ///
  /// As `set_out`.
  fn set_out_home(&mut self, at: WakeAt) -> Result<(), GameError> {
    self.forget_gone_homes();
    // Both are gone after the change of dimension.
    let by_ship = self.level.dream.now == Some(DreamWay::Ship);
    let fell = self.slumber.fell;
    let way = Arrival::home(at, self.world.spawn, by_ship);
    self.set_out(dimension_of(at), way)?;
    self.cover(WHITE, 2);
    self.slumber.fell = fell;
    self.player.sheltered = true;
    Ok(())
  }

  /// Ends the way into the dream: he lies in the bed of the house, and his
  /// eyes open. The land round it is `Full` by now
  /// (docs/aether_design.md, 8.2).
  ///
  /// The dream counts from here on, and with its number come its flower, the
  /// food and the wings that he is owed. A save begins, so all of it is
  /// there once. One who has just died does not land: his own tick tells his
  /// death and drops the trip.
  pub(super) fn land_in_dream(&mut self) {
    if self.player.dead {
      self.arrival = Some(Arrival::into_the_dream());
      return;
    }
    let dream = &mut self.level.dream;
    dream.dreams = dream.dreams.saturating_add(1);
    self.plant_dream_flower(self.level.dream.dreams);
    if self.level.dream.now == Some(DreamWay::Ship) {
      self.refill_food();
    } else {
      // A bed each night is no source of food.
      self.lay_breakfast();
    }
    self.give_owed_wings();
    let beside = block_feet(AetherPlan.bedside());
    self.begin_waking(Some((AetherPlan.bed(), beside)));
    // He lies with his head in the east and looks into the room.
    self.turn(yaw_to(Direction::West));
    self.begin_save();
  }

  /// Lays the wings that his bag had no room for into the chest of gear, or
  /// on the doorstep when that is full (8.3).
  fn give_owed_wings(&mut self) {
    let owed = std::mem::take(&mut self.level.dream.wings);
    if owed == 0 {
      return;
    }
    let c = self.world.content();
    let mut outside = Vec::new();
    for _ in 0..owed {
      let wings = ItemStack::of(ItemKind::Elytra, 1, c);
      let chest = self.block_entities.get_mut(AetherPlan.gear_chest());
      let left = match chest {
        Some(BlockEntity::Chest(chest)) => chest.insert(wings, c),
        // Somebody took the chest away with a command.
        _ => Some(wings),
      };
      outside.extend(left);
    }
    let line = if outside.is_empty() {
      WINGS_IN_THE_CHEST
    } else {
      WINGS_OUTSIDE
    };
    self.chat.push(line.to_owned());
    let step = block_feet(AetherPlan.doorstep());
    self.entities.drop_stacks(step, outside, &mut self.rng);
  }

  /// Tells him the line of this dream, once his eyes are open (5.3).
  pub(super) fn tell_of_the_dream(&mut self) {
    let dream = self.level.dream;
    let by_ship = dream.now == Some(DreamWay::Ship);
    self.chat.push(line_of(dream.dreams, by_ship).to_owned());
  }

  /// Ends the way home: he wakes at `at`, whose land is `Full` by now. The
  /// dream began aboard an End ship when `by_ship` says so
  /// (docs/aether_design.md, 8.4).
  ///
  /// The bed or the anchor is his respawn point from here on, and the night
  /// is over. A fresh kit is due at a stronghold only after a voyage, as
  /// after the return from the End: two beds in one stronghold would give
  /// one each night. When the place is gone he goes on to the next one.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a change of dimension cannot save.
  ///
  /// # Panics
  ///
  /// When this is not the dimension of the place, which `set_out_home` rules
  /// out.
  pub(super) fn land_awake(
    &mut self,
    at: WakeAt,
    by_ship: bool,
  ) -> Result<(), GameError> {
    if self.player.dead {
      let way = Arrival::home(at, self.world.spawn, by_ship);
      self.arrival = Some(way);
      return Ok(());
    }
    assert_eq!(
      dimension_of(at),
      self.dimension,
      "the way home opens the dimension of the place"
    );
    let fell = self.slumber.fell;
    match at {
      WakeAt::WorldSpawn => {
        self.player.respawn = None;
        let feet = world_spawn_spot(&self.world)
          .unwrap_or_else(|| block_feet(self.world.spawn));
        self.place_player(feet);
        self.begin_waking(None);
        self.turn(self.world.spawn_angle);
      }
      WakeAt::Home(dimension, pos) => {
        let point = self.home_at(dimension, pos);
        let spot = point.and_then(|point| {
          waking_spot(&self.world, point).map(|feet| (point, feet))
        });
        let Some((point, feet)) = spot else {
          return self.wake_elsewhere(dimension, pos, by_ship);
        };
        if point.kind == RespawnKind::Bed {
          // Also of its mark, which a crash may have left on it.
          self.entities.free_bed(pos, &mut self.world);
          self.begin_waking(Some((pos, feet)));
        } else {
          self.place_player(feet);
          self.begin_waking(None);
        }
        self.player.settle(point, &self.world);
        self.turn(point.angle);
        if by_ship {
          self.renew_kits_at_bed(pos);
        }
      }
    }
    let morning = self.end_the_night();
    self.player.sheltered = true;
    let line = match at {
      _ if fell => FELL_AND_WOKE,
      WakeAt::WorldSpawn => AWAKE_AT_THE_SPAWN,
      WakeAt::Home(DimensionId::Nether, _) => AWAKE_IN_THE_NETHER,
      WakeAt::Home(..) if morning => GOOD_MORNING,
      WakeAt::Home(..) => YOU_ARE_AWAKE,
    };
    self.chat.push(line.to_owned());
    self.begin_save();
    Ok(())
  }

  /// The bed or the anchor at the cell `pos` of `dimension`, if it is his
  /// respawn point or one of his homes.
  fn home_at(
    &self,
    dimension: DimensionId,
    pos: BlockPos,
  ) -> Option<RespawnPoint> {
    let is_here = |point: &RespawnPoint| {
      point.dimension == dimension && point.pos == pos
    };
    self.player.respawn.filter(is_here).or_else(|| {
      let home = self.player.homes.at(dimension, pos);
      home.map(|home| home.point)
    })
  }

  /// The home at the cell `pos` of `dimension` is gone, so it is forgotten
  /// and he goes on to the first of those that are left. His respawn point
  /// goes only when it is this one.
  ///
  /// Each try takes one home away and the spawn of the world is always
  /// there, so it ends. The new `Arrival` is set before the dimension
  /// changes: while it waits, the save writes neither the level nor the
  /// player, and the files keep him in the dream (as R572 has it for the way
  /// out of the End).
  ///
  /// While the dream that he has left is still on its way to the disk, he
  /// waits here first, and is asked again in the next tick (`may_go_on`;
  /// R720).
  ///
  /// # Errors
  ///
  /// `GameError::Save` when the change of dimension cannot save.
  fn wake_elsewhere(
    &mut self,
    dimension: DimensionId,
    pos: BlockPos,
    by_ship: bool,
  ) -> Result<(), GameError> {
    // The spawn of the world is always one of the places that are left, and
    // none of them lies in the End.
    let here = self.dimension;
    let spawn_is_far = here != DimensionId::Overworld;
    let homes = &self.player.homes;
    let elsewhere = spawn_is_far
      || homes.latest_first().any(|home| home.point.dimension != here);
    if elsewhere && !self.may_go_on()? {
      let at = WakeAt::Home(dimension, pos);
      let way = Arrival::home(at, self.world.spawn, by_ship);
      self.arrival = Some(way);
      return Ok(());
    }
    self.player.homes.forget(dimension, pos);
    let his = self.player.respawn;
    self.player.respawn =
      his.filter(|p| p.dimension != dimension || p.pos != pos);
    self.chat.push(PLACE_IS_GONE.to_owned());
    let next = self.first_home();
    let way = Arrival::home(next, self.world.spawn, by_ship);
    self.arrival = Some(way);
    if dimension_of(next) != self.dimension {
      self.switch_dimension(dimension_of(next))?;
    }
    self.cover(WHITE, 2);
    // A change of dimension has ended his shelter, as in `set_out_home`.
    self.player.sheltered = true;
    // He has been told what happened.
    self.slumber.fell = false;
    self.wait_at_focus();
    Ok(())
  }

  /// Ends the night when it is so dark that one can fall asleep, and the
  /// rule lets a sleep end it (8.4, step 3). Returns whether it is light
  /// now. Who wakes by day changes nothing.
  fn end_the_night(&mut self) -> bool {
    let may = self.world.rules.sleep_percentage <= MAX_SKIPPABLE_PERCENT;
    if !may || self.world.sky_darkening() < DARK_ENOUGH {
      return false;
    }
    self.world.skip_night();
    self.world.sky_darkening() < DARK_ENOUGH
  }

  /// Turns him to `yaw` with a level look, and the view with him.
  fn turn(&mut self, yaw: f32) {
    self.face(yaw);
    self.player.body.pitch = 0.0;
    self.player.body.prev_pitch = 0.0;
    self.facing = Some((yaw, Some(0.0)));
  }

  /// Lets him fall into the dream by `way`: it is black at once, and the
  /// trip begins in the next step (8.1).
  pub(super) fn begin_dream(&mut self, way: DreamWay) {
    self.drop_departure();
    self.dream_trip = Some(DreamTrip::Into(way));
    self.trip_asked = false;
    self.cover(BLACK, 0);
  }

  /// Leads him home to `at`, out of the full white of the bath or of a fall.
  /// The trip begins in the next step. Nothing happens to one who does not
  /// dream, who is dead, or who is on his way already.
  pub fn wake_at(&mut self, at: WakeAt) {
    let dreams = self.dimension == DimensionId::Aether;
    if self.is_away() || !dreams || self.player.dead {
      return;
    }
    self.stop_choosing();
    self.dream_trip = Some(DreamTrip::Home(at));
    self.trip_asked = false;
    self.cover(WHITE, 0);
  }

  /// The colour that covers the picture for a trip into the dream or home
  /// from it, `None` when there is none: that of the loading screen.
  pub(crate) fn trip_colour(&self) -> Option<Rgb> {
    let lands = self.arrival.as_ref().is_some_and(|arrival| {
      matches!(arrival.landing, Landing::Dream | Landing::Wake(..))
    });
    let covered = matches!(self.slumber.stage, Drowsiness::Black(_));
    let away = lands || self.dream_trip.is_some();
    (away && covered).then_some(self.slumber.colour)
  }

  /// Catches one who has fallen off the island (8.4). In his first dream he
  /// stands on the doorstep, since only the bath leads home from it. From
  /// the second one on he wakes. Who flies does not fall.
  ///
  /// It asks for his height alone (APPROX): no ground of the island lies so
  /// deep, and a rider's own feet touch nothing.
  pub(super) fn catch_faller(&mut self) {
    let dreams = self.dimension == DimensionId::Aether;
    let falls = !self.player.dead && !self.player.abilities.flying;
    if self.is_away() || !dreams || !falls {
      return;
    }
    if self.player.body.pos.y >= AetherPlan::FALLS_UNDER {
      return;
    }
    if self.is_first_dream() {
      self.player.leave_boat(&self.world);
      self.set_on_doorstep();
      self.chat.push(FELL_AND_STAYS.to_owned());
    } else {
      self.wake_at(self.first_home());
      self.slumber.fell = true;
    }
  }

  /// How white the picture is for one who falls off the island, from 0 to 1
  /// (8.4). Who stands sees clearly however deep it is, as in a cave that he
  /// has dug. The seat of a boat is no ground.
  pub(super) fn white_of_a_fall(&self) -> f32 {
    let player = &self.player;
    let stands = player.body.on_ground && player.vehicle.is_none();
    let falls = self.dimension == DimensionId::Aether
      && self.arrival.is_none()
      && !player.dead
      && !player.abilities.flying
      && !stands;
    if !falls {
      return 0.0;
    }
    let sunk = AetherPlan::FADES_UNDER - player.body.pos.y;
    (sunk / FADE_BLOCKS).clamp(0.0, 1.0) as f32
  }

  /// He uses a bed of the dream, that of the house or one that he has put
  /// there. In his first dream it only tells him of the bath. From the
  /// second one on he lies down and sleeps on, out of the dream (8.4).
  pub(super) fn bed_in_dream(&mut self) {
    if self.is_first_dream() {
      self.chat.push(ONLY_THE_BATH.to_owned());
      return;
    }
    let turned = matches!(self.slumber.stage, Drowsiness::Parting(_));
    if !self.is_away() && !turned && !self.player.dead {
      self.sleep_on_in(self.bed_in_view());
    }
  }

  /// The head of the bed under the crosshair, which is the one that he has
  /// just used. Without one he falls asleep on his feet.
  fn bed_in_view(&self) -> Option<BlockPos> {
    let at = self.target?.pos;
    let state = self.world.block(at)?;
    let blocks = &self.world.content().blocks;
    if !matches!(blocks.kind_of(state), BlockKind::Bed(_)) {
      return None;
    }
    let part = blocks.value(state, PropertyKey::BedPart)?;
    if BedPart::from_index(part) == BedPart::Head {
      return Some(at);
    }
    let side = blocks.value(state, PropertyKey::HorizontalFacing)?;
    Some(at.offset(Direction::HORIZONTAL[usize::from(side)]))
  }

  /// Runs a `dream` command (docs/aether_design.md, 9.5). `ship house` is
  /// the first of them.
  ///
  /// # Errors
  ///
  /// `CommandError::Failed` for `wake` outside the dream, for a way into the
  /// dream or out of it while one waits or for a dead player, and as
  /// `rebuild_aether`.
  pub(crate) fn dream_command(
    &mut self,
    op: DreamOp,
  ) -> Result<CommandOutput, CommandError> {
    let fails = |text: &str| Err(CommandError::Failed(text.to_owned()));
    let dreams = self.dimension == DimensionId::Aether;
    let away = self.is_away();
    match op {
      DreamOp::Status => Ok(self.dream_status()),
      DreamOp::Rebuild => self.rebuild_aether(),
      DreamOp::Enter | DreamOp::Wake if away || self.player.dead => {
        fails(NOT_NOW)
      }
      DreamOp::Enter if dreams => {
        Ok(CommandOutput::line(ASLEEP_ALREADY.to_owned()))
      }
      DreamOp::Enter => {
        self.begin_dream(DreamWay::Command);
        Ok(CommandOutput::default())
      }
      DreamOp::Wake if !dreams => fails(YOU_ARE_AWAKE),
      DreamOp::Wake => {
        self.wake_at(self.first_home());
        Ok(CommandOutput::default())
      }
    }
  }

  /// `dream status`: the record, the homes, and the stage of the sleep.
  fn dream_status(&self) -> CommandOutput {
    let record = self.level.dream;
    let points = self.every_point();
    let shown = self.wake_points().len();
    let known = if self.knows_the_dream() { "yes" } else { "no" };
    let mut lines = vec![
      format!(
        "{} dreams, the one that goes on by {:?}, {} wings owed",
        record.dreams, record.now, record.wings
      ),
      format!("A bed leads into the dream: {known}"),
      format!("The sleep: {:?}", self.slumber.stage),
      format!("{} places to wake, {shown} of them shown", points.len()),
    ];
    lines.extend(points.iter().map(|point| {
      let BlockPos { x, y, z } = point.pos;
      let kind = point.kind.map_or_else(
        || "the spawn of the world".to_owned(),
        |kind| format!("{kind:?}").to_lowercase(),
      );
      let yours = if point.yours { ", yours" } else { "" };
      format!("{kind} at {x} {y} {z} in {:?}{yours}", point.dimension)
    }));
    CommandOutput { lines }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::{Path, PathBuf};
  use std::time::Duration;

  use haiku_content::{
    Content, DamageSource, DamageType, DyeColor, RockKind,
  };
  use haiku_core::{ChunkPos, DimensionHeights, Vec3};
  use haiku_player::{Home, PlayerInput, SleepState};
  use haiku_world::{BlockHit, Chunk, ChunkStatus, SetBlockFlags};

  use super::super::menu_tests::{carried, stack};
  use super::super::provisions::KITS_RENEWED_MESSAGE;
  use super::super::stronghold_fixture::{
    open, reopen, run, run_until, scratch, stand, told_in, told_until,
  };
  use super::super::voyage_tests::{after_crash, copy_folder};
  use super::super::SLEEP_THROUGH_MESSAGE;
  use super::*;
  use crate::command::Command;
  use crate::land_order::square;

  /// The head of the bed that he sleeps in at home.
  const BED: BlockPos = BlockPos::new(5, 64, 5);

  /// The chunk of the bed and of the spawn of the world.
  const ORIGIN: ChunkPos = ChunkPos::new(0, 0);

  /// Midnight of the fourth day.
  const MIDNIGHT: u64 = 3 * 24_000 + 18_000;

  /// The ticks from the click on the bed to the trip: a hundred until he
  /// sleeps deeply, and the one that sets out.
  const TO_THE_TRIP: u32 = 101;

  /// Loads empty land as far as the session loads any, with a floor of stone
  /// under the nine chunks in the middle. So no worker makes any land, and
  /// after a trip all of it comes from the files.
  fn lay_land(session: &mut Session) {
    let c = Content::get();
    let stone = BlockKind::Rock(RockKind::Stone);
    let stone = c.blocks.default_state(stone);
    for pos in square(ORIGIN, session.load_radius()) {
      let mut chunk = Chunk::new(pos, DimensionHeights::OVERWORLD);
      if pos.chebyshev(ORIGIN) <= 1 {
        for place in 0..=255_u8 {
          chunk.set_raw(place % 16, 63, place / 16, stone, c);
        }
      }
      chunk.status = ChunkStatus::Full;
      session.world.insert_chunk(chunk);
    }
  }

  /// Puts a bed with its head at `head`, which looks to the east.
  fn put_bed(session: &mut Session, head: BlockPos) {
    let blocks = &Content::get().blocks;
    let east = Direction::HORIZONTAL
      .iter()
      .position(|side| *side == Direction::East)
      .expect("east is a side");
    let bed = blocks.default_state(BlockKind::Bed(DyeColor::Red));
    let key = PropertyKey::HorizontalFacing;
    let bed = blocks.with_value(bed, key, east as u8);
    let foot = head.offset(Direction::West);
    for (at, part) in [(foot, BedPart::Foot), (head, BedPart::Head)] {
      let half = blocks.with_value(bed, PropertyKey::BedPart, part.index());
      session
        .world
        .set_block(at, half, SetBlockFlags::RAW)
        .expect("the chunk is loaded");
    }
  }

  /// A session at midnight on a new world, in which he stands beside a bed
  /// with five diamonds in his bag and has had `dreams` dreams.
  fn bedroom(dir: &Path, dreams: u32) -> Session {
    let mut session = open(dir);
    session.world.rules.spawn_mobs = false;
    session.world.rules.random_tick_speed = 0;
    lay_land(&mut session);
    put_bed(&mut session, BED);
    stand(&mut session, block_feet(BED.add(0, 0, 1)));
    session.world.clock.set(MIDNIGHT);
    session.level.dream.dreams = dreams;
    *session.player.inventory.slot_mut(0) =
      Some(stack(ItemKind::Diamond, 5));
    session
  }

  /// Has him lie down in his bed.
  fn lie_down(session: &mut Session) {
    session.sleep_in(BED);
    assert!(session.player.sleep == asleep_for(0), "he lies down");
  }

  /// The state of one who has lain in his bed for `ticks` ticks.
  fn asleep_for(ticks: u32) -> SleepState {
    SleepState::Asleep { bed: BED, ticks }
  }

  /// Ticks until he has landed in the bed of the dream.
  fn into_the_house(session: &mut Session) {
    run_until(session, "the house", None, |s| {
      s.dimension() == DimensionId::Aether && !s.arriving()
    });
  }

  /// Ticks until he has landed at home.
  fn back_home(session: &mut Session) {
    run_until(session, "home", None, |s| {
      s.dimension() != DimensionId::Aether && !s.arriving()
    });
  }

  /// A session in which he has just woken in the dream after `dreams` other
  /// ones, by the bed at home.
  fn in_the_house(dir: &Path, dreams: u32) -> Session {
    let mut session = bedroom(dir, dreams);
    lie_down(&mut session);
    into_the_house(&mut session);
    session
  }

  /// Leads him to the first of his homes, and ticks until he has landed.
  fn wake_up(session: &mut Session) {
    let at = session.first_home();
    session.wake_at(at);
    back_home(session);
  }

  /// The feet of one who stands in the bath of the dream.
  fn in_the_water() -> Vec3 {
    let [x, y, z] = AetherPlan.bath().lo;
    block_feet(BlockPos::new(x, y, z))
  }

  /// One tick in the water of the bath, in which he takes the first of his
  /// homes as soon as he can.
  fn bathe(session: &mut Session) {
    if session.dream_trip.is_none() {
      stand(session, in_the_water());
    }
    if session.is_choosing() {
      let at = session.first_home();
      session.wake_at(at);
    }
    run(session, 1);
  }

  /// The diamonds in his bag.
  fn diamonds(session: &Session) -> u32 {
    carried(&session.player.inventory, ItemKind::Diamond)
  }

  /// Whether the clock of the land says that it is night. The sky of the
  /// dream has no night.
  fn is_night(session: &Session) -> bool {
    session.world.clock.day_time() > 13_000
  }

  /// Whether his body is in the cell `at`.
  fn is_at(session: &Session, at: BlockPos) -> bool {
    BlockPos::containing(session.player.body.pos) == at
  }

  /// Checks that he is at home and whole, on the morning after `MIDNIGHT`,
  /// in a bed that nobody else lies in.
  fn assert_home(session: &Session, what: &str) {
    assert_eq!(session.dimension(), DimensionId::Overworld, "{what}");
    assert!(!session.player.dreaming, "{what}");
    assert_eq!(session.level.dream.now, None, "{what}");
    assert_eq!(diamonds(session), 5, "{what}");
    assert_eq!(session.world.clock.day(), 4, "{what}: one night is over");
    assert!(!is_night(session), "{what}");
    let his = session.player.respawn.map(|point| point.pos);
    assert_eq!(his, Some(BED), "{what}");
    let state = session.world.block(BED).expect("it is loaded");
    let blocks = &Content::get().blocks;
    let taken = blocks.value(state, PropertyKey::Occupied);
    assert_eq!(taken, Some(0), "{what}: the bed is free");
  }

  /// Runs the command `line` and returns what it says.
  fn command(
    session: &mut Session,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
  }

  /// Makes the disk refuse the level, and so each save, and returns the
  /// folder that has to go before it writes again.
  fn refuse_writes(session: &mut Session) -> PathBuf {
    session.finish_saving().expect("the disk writes until now");
    let in_the_way = session.save.dir().join("level.dat.tmp");
    std::fs::create_dir(&in_the_way).expect("the folder is made");
    in_the_way
  }

  /// Whether `lines` has `line`.
  fn has(lines: &[String], line: &str) -> bool {
    lines.iter().any(|said| said == line)
  }

  /// Ends a test.
  fn done(session: Session, dir: &Path) {
    drop(session);
    std::fs::remove_dir_all(dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_every_dream_has_its_line() {
    assert_eq!(line_of(1, true), SLEPT_THE_WAY);
    assert_eq!(line_of(1, false), YOU_SLEEP);
    for (dreams, line) in [
      (2, "The same house. Somebody has kept the fire."),
      (3, "There is a third flower by the path."),
      (10, "Ten dreams, and ten flowers by the path."),
    ] {
      assert_eq!(line_of(dreams, true), line);
      assert_eq!(line_of(dreams, false), line);
    }
    assert_eq!(line_of(11, true), line_of(4, true));
    assert_eq!(line_of(15, false), "You are back.");
    assert_eq!(line_of(16, false), "The cake is still whole.");
    assert_eq!(line_of(17, false), line_of(11, false), "in turn");
    assert!(!line_of(u32::MAX, true).is_empty());
  }

  #[test]
  fn r618_a_bed_ends_the_night_until_he_knows_the_dream() {
    for knows in [false, true] {
      let dir = scratch("r618_who_knows");
      let mut session = bedroom(&dir, 0);
      if knows {
        // He has slept in the house at the harbour, in his present world.
        let house = session.generator.harbour_plan();
        session.level.end.harbour = house.chunks().positions().collect();
      }
      lie_down(&mut session);
      assert_eq!(session.is_saving(), knows, "it keeps the trip short");
      let told = told_in(&mut session, TO_THE_TRIP);
      assert_eq!(has(&told, SLEEP_THROUGH_MESSAGE), !knows, "{told:?}");
      assert_eq!(session.arriving(), knows);
      assert_eq!(is_night(&session), knows, "the night waits for him");
      let there = if knows {
        DimensionId::Aether
      } else {
        DimensionId::Overworld
      };
      assert_eq!(session.dimension(), there);
      assert_eq!(session.player.homes.latest_first().count(), 1);
      done(session, &dir);
    }
  }

  #[test]
  fn r618_a_night_leads_into_the_house_and_home_in_the_morning() {
    let dir = scratch("r618_night");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    run(&mut session, 40);
    let (colour, dark) = session.veil(1.0).expect("his eyes fall shut");
    assert_eq!(colour, BLACK);
    assert!((dark - 0.8).abs() < 1e-5, "{dark}");
    run(&mut session, TO_THE_TRIP - 40);
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert_eq!(session.trip_colour(), Some(BLACK));
    assert_eq!(session.level.dream.now, Some(DreamWay::Bed));
    into_the_house(&mut session);
    assert_eq!(session.level.dream.dreams, 2);
    assert!(is_at(&session, AetherPlan.bed()));
    assert_eq!(session.trip_colour(), None);
    // He sees 40 ticks later, and lies until he moves.
    let told = told_in(&mut session, 39);
    let hint = "Use the bed again to sleep on, or just get up.";
    assert!(has(&told, hint) && has(&told, line_of(2, false)), "{told:?}");
    run(&mut session, 30);
    assert!(is_at(&session, AetherPlan.bed()));
    assert_eq!(session.veil(1.0), Some((BLACK, 0.0)), "no tint of waking");
    let step = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    for _ in 0..10 {
      session.tick(&step).expect("ticks");
    }
    let beside = block_feet(AetherPlan.bedside());
    assert_eq!(session.player.body.pos, beside);
    // The bath, and out of its white home.
    while session.dimension() == DimensionId::Aether {
      bathe(&mut session);
    }
    assert_eq!(session.veil(1.0), Some((WHITE, 1.0)));
    assert_eq!(session.trip_colour(), Some(WHITE));
    let told = told_until(&mut session, "home", |s| !s.arriving());
    assert!(has(&told, GOOD_MORNING), "{told:?}");
    assert_home(&session, "in the morning");
    assert!(is_at(&session, BED) && session.player.sheltered);
    assert_eq!(session.slumber.colour, WHITE);
    // Ten ticks and ten more, and he stands beside his bed.
    let his = session.player.respawn.expect("his bed");
    let spot = waking_spot(&session.world, his).expect("it stands");
    run(&mut session, 18);
    assert!(is_at(&session, BED));
    run(&mut session, 1);
    assert_eq!(session.player.body.pos, spot);
    run(&mut session, 21);
    assert_eq!(session.veil(1.0), None, "all is clear");
    assert!(!session.player.sheltered);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  /// The ticks that `session` runs with `input` until `ends` holds.
  fn count(
    session: &mut Session,
    input: &PlayerInput,
    ends: impl Fn(&Session) -> bool,
  ) -> u32 {
    let mut ticks = 0;
    while !ends(session) {
      session.tick(input).expect("ticks");
      ticks += 1;
      assert!(ticks < 300, "it does not end");
    }
    ticks
  }

  #[test]
  fn r618_our_own_staging_of_a_night_takes_80_or_110_ticks_at_most() {
    let still = PlayerInput::default();
    let opened =
      |s: &Session| s.slumber.stage == Drowsiness::Awake && !s.arriving();
    // He turns over as soon as he can. The tick of each landing counts.
    let dir = scratch("r618_turns_over");
    let mut session = in_the_house(&dir, 1);
    let turns = PlayerInput {
      use_item: true,
      ..PlayerInput::default()
    };
    let there = 1 + count(&mut session, &turns, |s| s.arriving());
    back_home(&mut session);
    let here = 1 + count(&mut session, &still, opened);
    assert_eq!((there, here), (32, 40));
    assert!(there + here <= 80, "{there} and {here}");
    assert_home(&session, "he slept on");
    done(session, &dir);
    // By the bath. The screen turns white in 10 ticks, and takes no click in
    // its first 6 (docs/aether_design.md, 11.3).
    let screen = 16;
    let dir = scratch("r618_bathes");
    let mut session = in_the_house(&dir, 1);
    let steps = PlayerInput {
      forward: 1.0,
      ..PlayerInput::default()
    };
    let beside = block_feet(AetherPlan.bedside());
    let rises =
      1 + count(&mut session, &steps, |s| s.player.body.pos == beside);
    let mut bath = 0;
    while session.dimension() == DimensionId::Aether {
      bathe(&mut session);
      bath += 1;
      assert!(bath < 100, "the bath leads home");
    }
    back_home(&mut session);
    let here = 1 + count(&mut session, &still, opened);
    assert_eq!((rises, bath, here), (20, 31, 40));
    assert!(rises + bath + screen + here <= 110);
    done(session, &dir);
  }

  #[test]
  fn r618_a_world_left_at_each_tick_from_the_click_to_the_house_opens() {
    for quit in 0..=TO_THE_TRIP + 3 {
      let what = format!("left after {quit} ticks");
      let dir = scratch("r618_left_asleep");
      let mut session = bedroom(&dir, 1);
      lie_down(&mut session);
      run(&mut session, quit);
      let landed = session.level.dream.dreams == 2;
      session.close().expect("the world is saved");
      let mut again = reopen(&dir);
      assert_eq!(diamonds(&again), 5, "{what}");
      if quit < TO_THE_TRIP {
        assert_eq!(again.dimension(), DimensionId::Overworld, "{what}");
        assert_eq!(again.player.sleep, asleep_for(quit), "{what}");
        let stage = Drowsiness::Dozing(quit);
        assert_eq!(again.slumber.stage, stage, "{what}: he sleeps on");
      } else {
        assert_eq!(again.dimension(), DimensionId::Aether, "{what}");
        assert!(again.player.dreaming, "{what}");
        assert_eq!(again.arriving(), !landed, "{what}");
      }
      let dreams = 1 + u32::from(landed);
      assert_eq!(again.level.dream.dreams, dreams, "{what}");
      // Some of them go on until he is home again.
      if quit.is_multiple_of(20) || quit + 3 > TO_THE_TRIP {
        into_the_house(&mut again);
        assert_eq!(again.level.dream.dreams, 2, "{what}: it counts once");
        assert_eq!(again.level.dream.now, Some(DreamWay::Bed), "{what}");
        assert_eq!(diamonds(&again), 5, "{what}");
        wake_up(&mut again);
        assert_home(&again, &what);
      }
      done(again, &dir);
    }
    // And after he has landed, while his eyes open and he rises.
    for ticks in [0, 1, 2, 9, 10, 25, 60, 115] {
      let what = format!("left {ticks} ticks after the landing");
      let dir = scratch("r618_left_awake");
      let mut session = in_the_house(&dir, 1);
      run(&mut session, ticks);
      session.close().expect("the world is saved");
      let mut again = reopen(&dir);
      assert_eq!(again.dimension(), DimensionId::Aether, "{what}");
      assert!(again.player.dreaming && !again.arriving(), "{what}");
      assert_eq!(again.level.dream.dreams, 2, "{what}: it counts once");
      let here = is_at(&again, AetherPlan.bed())
        || is_at(&again, AetherPlan.bedside());
      assert!(here, "{what}: he keeps his place");
      wake_up(&mut again);
      assert_home(&again, &what);
      done(again, &dir);
    }
  }

  /// Leaves the world of `session`, opens it again and checks it, where he
  /// has left the bath and is home when `home` says so. Then he goes home,
  /// if he is not there yet.
  fn leave_the_bath(session: Session, dir: &Path, home: bool, what: &str) {
    session.close().expect("the world is saved");
    let mut again = reopen(dir);
    assert_eq!(diamonds(&again), 5, "{what}");
    if !home {
      assert_eq!(again.dimension(), DimensionId::Aether, "{what}");
      assert!(again.player.dreaming && !again.arriving(), "{what}");
      assert_eq!(again.level.dream.dreams, 2, "{what}");
      let gap = again.player.body.pos - in_the_water();
      assert!(gap.length() < 0.6, "{what}: he is in the bath");
      assert_eq!(again.world.clock.day(), 3, "{what}: the night waits");
      run_until(&mut again, "the house", None, |s| {
        s.ring_full(s.player_chunk(), 1)
      });
      wake_up(&mut again);
    } else {
      // The land comes from the files.
      run(&mut again, 1);
    }
    assert_home(&again, what);
    done(again, dir);
  }

  #[test]
  fn r618_a_world_left_at_each_tick_from_the_bath_to_the_bed_opens() {
    let base = scratch("r618_bath_base");
    let mut session = in_the_house(&base, 1);
    run(&mut session, 5);
    session.close().expect("the world is saved");
    // From his first tick in the water to some ticks behind the trip.
    for quit in 1..=34 {
      let what = format!("left after {quit} ticks in the water");
      let dir = scratch("r618_left_bath");
      copy_folder(&base, &dir);
      let mut session = reopen(&dir);
      let beside = block_feet(AetherPlan.bedside());
      run_until(&mut session, "the house", Some(beside), |s| {
        s.ring_full(s.player_chunk(), 2)
      });
      for _ in 0..quit {
        if session.dimension() == DimensionId::Aether {
          bathe(&mut session);
        } else {
          run(&mut session, 1);
        }
      }
      let gone = session.dimension() == DimensionId::Overworld;
      assert_eq!(gone, quit > 30, "{what}");
      let home = gone && !session.arriving();
      leave_the_bath(session, &dir, home, &what);
    }
    // And after he has landed in his bed.
    for ticks in [0, 1, 2, 9, 10, 19, 20, 39, 40, 60] {
      let what = format!("left {ticks} ticks after he woke");
      let dir = scratch("r618_left_bed");
      copy_folder(&base, &dir);
      let mut session = reopen(&dir);
      into_the_house(&mut session);
      wake_up(&mut session);
      run(&mut session, ticks);
      leave_the_bath(session, &dir, true, &what);
    }
    std::fs::remove_dir_all(&base).expect("scratch dir removed");
  }

  #[test]
  fn r618_each_mixture_that_a_crash_leaves_opens_and_leads_home() {
    let dir = scratch("r618_mixtures");
    let shots: Vec<PathBuf> =
      (0..5).map(|n| scratch(&format!("r618_mix_{n}"))).collect();
    let shoot = |session: &mut Session, n: usize| {
      session.finish_saving().expect("saves");
      copy_folder(&dir, &shots[n]);
    };
    // 0: he lies down. 1: on the way into the dream. 2: he has landed. 3: on
    // the way home, out of the water. 4: he has landed at home.
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    shoot(&mut session, 0);
    run(&mut session, TO_THE_TRIP);
    assert!(session.arriving());
    shoot(&mut session, 1);
    into_the_house(&mut session);
    shoot(&mut session, 2);
    run(&mut session, 3);
    while session.dimension() == DimensionId::Aether {
      bathe(&mut session);
    }
    assert!(session.arriving());
    shoot(&mut session, 3);
    back_home(&mut session);
    shoot(&mut session, 4);
    drop(session);
    let (land, dream) = (DimensionId::Overworld, DimensionId::Aether);
    // Which moment the chunks, the level and the player are of, where the
    // world opens, whether he has yet to land, and his dreams by then.
    for (files, opens, lands, dreams) in [
      ([1, 0, 0], land, false, 1),
      ([1, 1, 0], dream, true, 1),
      ([1, 1, 1], dream, true, 1),
      ([2, 1, 1], dream, true, 1),
      ([2, 2, 1], dream, true, 2),
      ([3, 2, 2], dream, false, 2),
      ([3, 3, 2], dream, false, 2),
      ([4, 3, 3], dream, false, 2),
      ([4, 4, 3], dream, false, 2),
      ([4, 4, 4], land, false, 2),
    ] {
      let what = format!("the files of {files:?}");
      let [chunks, level, player] = files.map(|n: usize| &shots[n]);
      let mut again = after_crash("r618_mixed", chunks, level, player);
      assert_eq!(again.dimension(), opens, "{what}");
      assert_eq!(again.arriving(), lands, "{what}");
      assert_eq!(again.level.dream.dreams, dreams, "{what}");
      assert_eq!(diamonds(&again), 5, "{what}");
      if opens == land && files[2] == 0 {
        assert_eq!(again.player.sleep, asleep_for(0), "{what}");
      }
      if files[2] == 3 {
        let gap = again.player.body.pos - in_the_water();
        assert!(gap.length() < 0.6, "{what}: he is in the bath");
      }
      // From wherever he is he comes home, on the one morning.
      if files != [4, 4, 4] {
        into_the_house(&mut again);
        run(&mut again, 2);
        wake_up(&mut again);
      } else {
        run(&mut again, 1);
      }
      assert_home(&again, &what);
      drop(again);
    }
    for path in shots.iter().chain([&dir, &scratch("r618_mixed")]) {
      std::fs::remove_dir_all(path).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_a_trip_that_waits_behind_the_loading_screen_ends_no_night() {
    let dir = scratch("r618_waits_behind");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    // As in a world that was left while he dozed: it opens behind that
    // screen, and he falls into the deep sleep there.
    run(&mut session, 90);
    session.curtain = true;
    let told = told_in(&mut session, 60);
    assert!(!has(&told, SLEEP_THROUGH_MESSAGE), "{told:?}");
    assert!(is_night(&session), "the night waits for him");
    let trip = Some(DreamTrip::Into(DreamWay::Bed));
    assert_eq!(session.dream_trip, trip);
    assert_eq!(session.dimension(), DimensionId::Overworld);
    session.curtain = false;
    into_the_house(&mut session);
    let at = session.first_home();
    session.wake_at(at);
    let told = told_until(&mut session, "home", |s| {
      s.dimension() == DimensionId::Overworld && !s.arriving()
    });
    assert!(has(&told, GOOD_MORNING), "{told:?}");
    assert_home(&session, "behind the screen");
    done(session, &dir);
  }

  #[test]
  fn r618_no_landing_waits_for_the_loading_screen_nor_it_for_a_landing() {
    let dir = scratch("r618_behind");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    run(&mut session, TO_THE_TRIP);
    // The screen is up from the trip on, and is over by the game's rule when
    // `spawn_ready` holds.
    session.curtain = true;
    run_until(&mut session, "the house", None, Session::spawn_ready);
    run(&mut session, 60);
    let opens = |tick: u32| Drowsiness::Waking(tick, 40);
    assert_eq!(session.slumber.stage, opens(0), "his eyes wait for it");
    assert!(is_at(&session, AetherPlan.bed()), "he has not risen");
    assert_eq!(session.veil(1.0), Some((BLACK, 1.0)));
    session.curtain = false;
    run(&mut session, 1);
    assert_eq!(session.slumber.stage, opens(1));
    let at = session.first_home();
    session.wake_at(at);
    run(&mut session, 1);
    session.curtain = true;
    run_until(&mut session, "home", None, Session::spawn_ready);
    run(&mut session, 60);
    assert_eq!(session.slumber.stage, opens(0));
    assert!(is_at(&session, BED) && session.player.sheltered);
    assert_eq!(session.veil(1.0), Some((WHITE, 1.0)));
    session.curtain = false;
    run(&mut session, 39);
    assert!(session.player.sheltered);
    run(&mut session, 1);
    assert!(!session.player.sheltered, "his eyes are open");
    done(session, &dir);
  }

  /// Where nothing is under him in the dream, beside the island, `y` high.
  fn beside_the_island(y: f64) -> Vec3 {
    Vec3::new(40.5, y, 8.5)
  }

  #[test]
  fn r618_who_falls_wakes_and_in_the_first_dream_stands_on_the_doorstep() {
    let dir = scratch("r618_falls");
    let mut session = in_the_house(&dir, 1);
    run(&mut session, 60);
    stand(&mut session, beside_the_island(199.0));
    run(&mut session, 1);
    let (colour, white) = session.veil(1.0).expect("he sinks into it");
    assert_eq!(colour, WHITE);
    assert!((0.45..0.65).contains(&white), "{white}");
    stand(&mut session, beside_the_island(192.5));
    let told = told_until(&mut session, "home", |s| {
      s.dimension() == DimensionId::Overworld && !s.arriving()
    });
    assert!(has(&told, FELL_AND_WOKE) && !has(&told, GOOD_MORNING));
    assert_home(&session, "he fell");
    done(session, &dir);
    // The first dream is not left by a fall.
    let dir = scratch("r618_falls_first");
    let mut session = bedroom(&dir, 1);
    session.level.dream.dreams = 0;
    session.begin_dream(DreamWay::Command);
    into_the_house(&mut session);
    assert_eq!(session.level.dream.dreams, 1);
    run(&mut session, 110);
    stand(&mut session, beside_the_island(193.1));
    let told = told_in(&mut session, 6);
    assert!(has(&told, FELL_AND_STAYS), "{told:?}");
    assert_eq!(session.dream_trip, None);
    let step = block_feet(AetherPlan.doorstep());
    let gap = session.player.body.pos - step;
    assert!(gap.length() < 0.1, "he is at {:?}", session.player.body.pos);
    let (_, white) = session.veil(1.0).expect("he stands in the white");
    assert!(white > 0.5, "{white}");
    run(&mut session, 11);
    assert_eq!(session.veil(1.0), None, "it clears within 10 ticks");
    // Who flies does not fall, and who stands sees clearly.
    session.player.abilities.flying = true;
    stand(&mut session, beside_the_island(192.5));
    session.catch_faller();
    assert_eq!(session.player.body.pos, beside_the_island(192.5));
    assert_eq!(session.white_of_a_fall(), 0.0);
    session.player.abilities.flying = false;
    stand(&mut session, beside_the_island(199.0));
    session.player.body.on_ground = false;
    assert_eq!(session.white_of_a_fall(), 0.5);
    session.player.body.on_ground = true;
    assert_eq!(session.white_of_a_fall(), 0.0);
    done(session, &dir);
  }

  /// A home of his in the cell `pos` of `dimension`, which need not have a
  /// block.
  fn home(dimension: DimensionId, pos: BlockPos) -> Home {
    let point = if dimension == DimensionId::Nether {
      RespawnPoint::anchor(pos, 0.0)
    } else {
      RespawnPoint::bed(pos, 0.0)
    };
    Home {
      point,
      day: Some(1),
    }
  }

  #[test]
  fn r618_a_picked_bed_that_is_gone_leads_to_the_one_that_was_his() {
    let dir = scratch("r618_gone");
    let mut session = in_the_house(&dir, 1);
    let gone = home(DimensionId::Overworld, BlockPos::new(12, 64, 12));
    session.player.homes.note(gone);
    session.wake_at(WakeAt::Home(gone.point.dimension, gone.point.pos));
    let told = told_until(&mut session, "home", |s| {
      s.dimension() == DimensionId::Overworld && !s.arriving()
    });
    assert!(has(&told, PLACE_IS_GONE), "{told:?}");
    assert_home(&session, "in the other bed, which stays his");
    assert!(is_at(&session, BED));
    let homes = &session.player.homes;
    assert_eq!(homes.latest_first().count(), 1, "the one is forgotten");
    // His own is gone as well, and there is no other.
    for at in [BED, BED.offset(Direction::West)] {
      let air = haiku_content::BlockStateId::AIR;
      session
        .world
        .set_block(at, air, SetBlockFlags::RAW)
        .expect("it is loaded");
    }
    run(&mut session, 45);
    session.player.homes.note(Home {
      point: RespawnPoint::bed(BED, 0.0),
      day: Some(4),
    });
    let at = WakeAt::Home(DimensionId::Overworld, BED);
    session.land_awake(at, false).expect("no dimension changes");
    assert!(session.arriving(), "he goes on to the spawn");
    let told = told_until(&mut session, "the spawn", |s| !s.arriving());
    assert!(has(&told, AWAKE_AT_THE_SPAWN), "{told:?}");
    assert_eq!(session.player.respawn, None);
    assert!(session.player.sheltered);
    let spot = world_spawn_spot(&session.world).expect("a safe spot");
    let feet = session.player.body.pos;
    assert!((feet - spot).length() < 0.1, "he stands at {feet:?}");
    done(session, &dir);
  }

  #[test]
  fn r618_a_place_that_is_gone_leads_on_into_another_dimension() {
    let dir = scratch("r618_gone_on");
    let mut session = in_the_house(&dir, 1);
    stand(&mut session, in_the_water());
    let pos = BlockPos::new(8, 100, 8);
    session.player.homes.note(home(DimensionId::Nether, pos));
    session.wake_at(WakeAt::Home(DimensionId::Nether, pos));
    session.tick_sleep(&PlayerInput::default());
    session.tick_dream_trip().expect("the dream is saved");
    assert_eq!(session.dimension(), DimensionId::Nether);
    // The land round the anchor, in which there is none.
    let heights = session.world.dimension.heights;
    for at in square(ORIGIN, 2) {
      let mut chunk = Chunk::new(at, heights);
      chunk.status = ChunkStatus::Full;
      session.world.insert_chunk(chunk);
    }
    session.finish_arrival().expect("he goes on");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    let bed = WakeAt::Home(DimensionId::Overworld, BED);
    let landing = session.arrival.as_ref().map(|way| way.landing);
    assert_eq!(landing, Some(Landing::Wake(bed, false)), "it is kept");
    assert_eq!(session.trip_colour(), Some(WHITE));
    assert!(session.player.sheltered, "on this part of the way too");
    // Until he has landed the files have him in the dream.
    session.close().expect("closes");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert!(again.player.dreaming && !again.arriving());
    run(&mut again, 2);
    again.wake_at(bed);
    back_home(&mut again);
    assert_home(&again, "after a load");
    done(again, &dir);
  }

  #[test]
  fn r618_two_beds_in_one_stronghold_give_no_kit_in_ten_nights() {
    let dir = scratch("r618_kits");
    let mut session = open(&dir);
    let site = session.generator.stronghold_site_nearest(0, 0);
    let area = session.generator.stronghold_plan(&site).bounds();
    let middle = |axis: usize| (area.lo[axis] + area.hi[axis]) / 2;
    // Both halves of each bed in one chunk.
    let x = middle(0).div_euclid(16) * 16 + 5;
    let z = middle(2).div_euclid(16) * 16 + 5;
    let beds = [0, 4].map(|dz| BlockPos::new(x, middle(1), z + dz));
    let chunk = beds[0].chunk();
    let mut land = Chunk::new(chunk, DimensionHeights::OVERWORLD);
    land.status = ChunkStatus::Full;
    session.world.insert_chunk(land);
    for bed in beds {
      assert!(area.contains(bed));
      put_bed(&mut session, bed);
      let his = home(DimensionId::Overworld, bed);
      session.player.homes.note(his);
    }
    for night in 0..10 {
      session.world.clock.set(MIDNIGHT);
      let bed = beds[night % 2];
      let at = WakeAt::Home(DimensionId::Overworld, bed);
      session.land_awake(at, false).expect("he wakes");
      assert!(has(&session.chat, GOOD_MORNING), "night {night}");
      let given = has(&session.chat, KITS_RENEWED_MESSAGE);
      assert!(!given, "a kit in night {night}");
      session.chat.clear();
    }
    // A voyage gives one, as the return from the End does.
    let at = WakeAt::Home(DimensionId::Overworld, beds[0]);
    session.land_awake(at, true).expect("he wakes");
    assert!(has(&session.chat, KITS_RENEWED_MESSAGE));
    done(session, &dir);
  }

  /// Strikes him for two points and returns what reaches him.
  fn strike(session: &mut Session) -> f32 {
    let blow = DamageSource::new(DamageType::PlayerAttack);
    session
      .player
      .hurt(&blow, 2.0, &mut session.world, &mut session.rng)
      .dealt
  }

  #[test]
  fn r618_nothing_reaches_him_before_his_eyes_are_open_or_he_strikes() {
    for fights in [false, true] {
      let dir = scratch("r618_shelter");
      let mut session = in_the_house(&dir, 1);
      wake_up(&mut session);
      for tick in 0..20 {
        assert_eq!(strike(&mut session), 0.0, "tick {tick}");
        run(&mut session, 1);
      }
      if fights {
        let input = PlayerInput {
          attack: true,
          ..PlayerInput::default()
        };
        session.tick(&input).expect("ticks");
        assert!(session.veil(1.0).is_some(), "he does not see yet");
      } else {
        run(&mut session, 18);
        assert_eq!(strike(&mut session), 0.0);
        run(&mut session, 2);
      }
      assert!(strike(&mut session) > 0.0, "fights: {fights}");
      done(session, &dir);
    }
  }

  #[test]
  fn r618_on_the_way_home_nothing_reaches_him_and_he_takes_nothing() {
    let dir = scratch("r618_on_the_way_home");
    let mut session = in_the_house(&dir, 1);
    let at = session.first_home();
    session.wake_at(at);
    run(&mut session, 1);
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert!(session.arriving(), "his land loads");
    // The chunk of his bed is the first that is there.
    let mut chunk = Chunk::new(ORIGIN, DimensionHeights::OVERWORLD);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
    assert_eq!(strike(&mut session), 0.0);
    let feet = session.player.body.pos;
    session.entities.drop_xp(feet, 3);
    session.tick_entities(&[ORIGIN]);
    assert_eq!(session.player.experience.total, 0, "it stays there");
    // It is the shelter that keeps both away from him.
    session.player.sheltered = false;
    session.tick_entities(&[ORIGIN]);
    assert_eq!(session.player.experience.total, 3);
    assert!(strike(&mut session) > 0.0);
    done(session, &dir);
  }

  #[test]
  fn r618_a_kill_in_the_dream_ends_it() {
    let dir = scratch("r618_killed");
    let mut session = in_the_house(&dir, 1);
    run(&mut session, 5);
    command(&mut session, "kill").expect("the command runs");
    let refused = command(&mut session, "dream wake");
    assert_eq!(refused, Err(CommandError::Failed(NOT_NOW.to_owned())));
    run(&mut session, 1);
    assert!(session.player.dead && session.player.dreaming);
    session.respawn();
    run_until(&mut session, "his new life", None, |s| !s.player.dead);
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert!(!session.player.dreaming);
    assert_eq!(session.level.dream.now, None);
    let his = session.player.respawn.map(|point| point.pos);
    assert_eq!(his, Some(BED), "by his point, as anywhere");
    done(session, &dir);
  }

  #[test]
  fn r618_a_disk_that_refuses_ends_neither_the_game_nor_the_dream() {
    // On the way in: the night is over, and he has not dreamed.
    let dir = scratch("r618_refused_in");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    let in_the_way = refuse_writes(&mut session);
    let told = told_in(&mut session, TO_THE_TRIP);
    assert!(has(&told, NO_DREAM), "{told:?}");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert_eq!((session.dream_trip, session.arriving()), (None, false));
    assert_eq!(session.level.dream.now, None);
    assert_home(&session, "a night without a dream");
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    // It writes again, and the next night he dreams.
    run(&mut session, 25);
    session.world.clock.set(MIDNIGHT);
    lie_down(&mut session);
    into_the_house(&mut session);
    assert_eq!(diamonds(&session), 5);
    // On the way home, out of a fall. He does not fall for ever.
    let in_the_way = refuse_writes(&mut session);
    stand(&mut session, beside_the_island(192.5));
    let told = told_in(&mut session, 3);
    assert!(has(&told, CANNOT_WAKE), "{told:?}");
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert_eq!((session.dream_trip, session.arriving()), (None, false));
    let step = block_feet(AetherPlan.doorstep());
    let gap = session.player.body.pos - step;
    assert!(gap.length() < 0.1, "he is at {:?}", session.player.body.pos);
    // And out of the bath, which rests then.
    let mut told = Vec::new();
    for _ in 0..80 {
      stand(&mut session, in_the_water());
      if session.is_choosing() {
        let at = session.first_home();
        session.wake_at(at);
      }
      told.extend(told_in(&mut session, 1));
    }
    let tries = told.iter().filter(|line| *line == CANNOT_WAKE).count();
    assert_eq!(tries, 1, "he is not asked again at once");
    assert_eq!(session.dimension(), DimensionId::Aether);
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    wake_up(&mut session);
    assert_home(&session, "it writes again");
    // He has just woken, wants to go back and cannot. His eyes will not
    // open any more, and the shelter does not stay with him for that.
    assert!(session.player.sheltered);
    let in_the_way = refuse_writes(&mut session);
    command(&mut session, "dream").expect("the command runs");
    let told = told_in(&mut session, 2);
    assert!(has(&told, NO_DREAM), "{told:?}");
    assert_eq!(session.dimension(), DimensionId::Overworld);
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    assert!(!session.player.sheltered);
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    done(session, &dir);
  }

  /// Gives `session` a chunk budget, as the window has one: its trips wait.
  fn in_play(session: &mut Session) {
    session.chunk_budget = Some(Duration::from_millis(6));
  }

  #[test]
  fn r704_the_picture_goes_on_while_the_disk_takes_the_world() {
    let dir = scratch("r704_night");
    let mut session = bedroom(&dir, 1);
    in_play(&mut session);
    lie_down(&mut session);
    run(&mut session, TO_THE_TRIP);
    // The disk was asked in this tick. He is out of his bed and nobody can
    // do anything to him, nor he to anybody.
    let asked = |s: &Session| {
      s.dream_trip.is_some()
        && s.is_leaving()
        && s.is_saving()
        && s.dimension() == DimensionId::Overworld
        && s.veil(1.0) == Some((BLACK, 1.0))
    };
    assert!(asked(&session));
    assert!(session.player.sheltered && session.trip_holds_him());
    assert_eq!(strike(&mut session), 0.0);
    assert_eq!(session.level.dream.now, None, "the disk may still refuse");
    let feet = session.player.body.pos;
    session.entities.drop_xp(feet, 3);
    let mut ticks = 0;
    while session.dimension() == DimensionId::Overworld {
      assert_eq!(session.player.body.pos, feet, "he is held");
      assert_eq!(session.player.experience.total, 0, "he takes nothing");
      session.tick(&PlayerInput::default()).expect("ticks");
      std::thread::sleep(Duration::from_millis(1));
      ticks += 1;
      assert!(ticks < 60_000, "the trip never begins");
    }
    assert!(session.arriving(), "the dream loads");
    assert_eq!(session.level.dream.now, Some(DreamWay::Bed));
    assert_eq!(session.trip_colour(), Some(BLACK));
    // The maps come once the land behind him is written.
    run_until(&mut session, "the maps", None, |s| s.lands.is_some());
    assert!(!session.save.holds_other_land());
    into_the_house(&mut session);
    assert_eq!(session.level.dream.dreams, 2);
    wake_up(&mut session);
    assert_home(&session, "in play");
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r704_a_refusal_in_the_wait_leaves_him_where_he_is() {
    let dir = scratch("r704_refused");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    let in_the_way = refuse_writes(&mut session);
    in_play(&mut session);
    run(&mut session, TO_THE_TRIP);
    assert!(session.dream_trip.is_some(), "it has not answered yet");
    let told =
      told_until(&mut session, "the answer", |s| s.dream_trip.is_none());
    assert!(has(&told, NO_DREAM), "{told:?}");
    assert!(!session.is_leaving() && !session.player.sheltered);
    assert_eq!(session.level.dream.now, None);
    assert_home(&session, "a night without a dream");
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    done(session, &dir);
  }

  #[test]
  fn r704_a_world_left_while_the_disk_is_asked_opens_beside_his_bed() {
    let dir = scratch("r704_left");
    let mut session = bedroom(&dir, 1);
    in_play(&mut session);
    lie_down(&mut session);
    run(&mut session, TO_THE_TRIP);
    assert!(session.is_leaving());
    session.close().expect("the world is saved");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Overworld);
    assert!(!again.player.dreaming && !again.arriving());
    assert_eq!(again.level.dream.dreams, 1, "he has not dreamed");
    assert_eq!(diamonds(&again), 5);
    assert!(is_night(&again), "the night waits for him");
    run(&mut again, 25);
    lie_down(&mut again);
    into_the_house(&mut again);
    wake_up(&mut again);
    assert_home(&again, "the next time");
    done(again, &dir);
  }

  #[test]
  fn r704_what_the_disk_refuses_behind_him_is_written_with_the_dream() {
    let dir = scratch("r704_behind");
    let mut session = bedroom(&dir, 1);
    lie_down(&mut session);
    run(&mut session, TO_THE_TRIP - 1);
    session.ask_the_disk();
    let in_the_way = refuse_writes(&mut session);
    session
      .set_out_into_the_dream(DreamWay::Bed)
      .expect("he is asleep already");
    session.finish_saving().expect("play goes on");
    assert!(session.save.owes_parting());
    assert!(session.arriving(), "and so does the trip");
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    // The world is left in the black.
    session.close().expect("there is room again");
    let mut again = reopen(&dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert!(again.arriving(), "he has yet to land");
    assert_eq!(diamonds(&again), 5);
    into_the_house(&mut again);
    wake_up(&mut again);
    assert_home(&again, "after a refusal");
    done(again, &dir);
  }

  #[test]
  fn r618_dream_commands_do_nothing_where_they_have_nothing_to_do() {
    let dir = scratch("r618_commands");
    let mut session = bedroom(&dir, 0);
    let refused = command(&mut session, "dream wake");
    let want = Err(CommandError::Failed(YOU_ARE_AWAKE.to_owned()));
    assert_eq!(refused, want);
    assert!(command(&mut session, "dream rebuild").is_err());
    let lines = command(&mut session, "dream status").expect("runs").lines;
    assert!(lines[0].starts_with("0 dreams"), "{lines:?}");
    assert!(lines.last().is_some_and(|line| line.contains("0 64 0")));
    // By day and without a bed, from anywhere.
    session.world.clock.set(6_000);
    command(&mut session, "ship house").expect("it begins anywhere");
    assert_eq!(session.trip_colour(), Some(BLACK));
    for line in ["dream", "dream wake", "ship house"] {
      let refused = command(&mut session, line);
      let want = Err(CommandError::Failed(NOT_NOW.to_owned()));
      assert_eq!(refused, want, "{line} while a trip waits");
    }
    into_the_house(&mut session);
    let dream = session.level.dream;
    let expected = (1, Some(DreamWay::Command));
    assert_eq!((dream.dreams, dream.now), expected);
    let place = session.player.body.pos;
    let said = command(&mut session, "dream").expect("it answers");
    assert_eq!(said.lines, [ASLEEP_ALREADY]);
    assert_eq!(session.player.body.pos, place, "nothing else happens");
    assert_eq!(session.dream_trip, None);
    // Home, by day and without a home: where the world began.
    command(&mut session, "dream wake").expect("it leads home");
    let told = told_until(&mut session, "home", |s| {
      s.dimension() == DimensionId::Overworld && !s.arriving()
    });
    assert!(has(&told, AWAKE_AT_THE_SPAWN), "{told:?}");
    assert_eq!(session.world.clock.day(), 0, "who wakes by day");
    done(session, &dir);
  }

  #[test]
  fn r618_where_no_sleep_ends_the_night_he_dreams_all_the_same() {
    let dir = scratch("r618_no_rest");
    let mut session = bedroom(&dir, 1);
    session.world.rules.sleep_percentage = MAX_SKIPPABLE_PERCENT + 1;
    lie_down(&mut session);
    into_the_house(&mut session);
    let at = session.first_home();
    session.wake_at(at);
    let told = told_until(&mut session, "home", |s| {
      s.dimension() == DimensionId::Overworld && !s.arriving()
    });
    assert!(has(&told, YOU_ARE_AWAKE), "{told:?}");
    assert!(is_night(&session), "it is the same night");
    assert_eq!(session.world.clock.day(), 3);
    done(session, &dir);
  }

  #[test]
  fn r618_sneaking_and_a_blow_wake_one_who_dozes() {
    for blow in [false, true] {
      let dir = scratch("r618_dozes");
      let mut session = bedroom(&dir, 1);
      lie_down(&mut session);
      run(&mut session, 60);
      if blow {
        assert!(strike(&mut session) > 0.0);
        run(&mut session, 1);
      } else {
        let sneaks = PlayerInput {
          sneak: true,
          ..PlayerInput::default()
        };
        session.tick(&sneaks).expect("ticks");
      }
      assert_eq!(session.slumber.stage, Drowsiness::Awake);
      let (_, dark) = session.veil(1.0).expect("it does not jump");
      assert!(dark > 0.7, "{dark}");
      run(&mut session, 21);
      assert_eq!(session.veil(1.0), None);
      run(&mut session, 100);
      assert_eq!(session.dimension(), DimensionId::Overworld);
      assert!(is_night(&session), "blow: {blow}");
      done(session, &dir);
    }
  }

  #[test]
  fn r618_a_bed_of_the_dream_tells_of_the_bath_and_later_leads_home() {
    let dir = scratch("r618_bed_there");
    let mut session = in_the_house(&dir, 1);
    // He is up, and uses the foot of the bed again.
    run(&mut session, 115);
    assert!(is_at(&session, AetherPlan.bedside()), "he has risen");
    let foot = AetherPlan.bed().offset(Direction::West);
    let hit = BlockHit {
      pos: foot,
      face: Direction::Up,
      point: foot.center(),
    };
    session.target = Some(hit);
    session.level.dream.dreams = 1;
    session.chat.clear();
    session.sleep_in(foot);
    assert_eq!(session.chat, [ONLY_THE_BATH], "in the first dream");
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    session.level.dream.dreams = 2;
    session.sleep_in(foot);
    assert_eq!(session.slumber.stage, Drowsiness::Parting(0));
    assert!(is_at(&session, AetherPlan.bed()), "he lies in it");
    run(&mut session, 10);
    let (colour, white) = session.veil(1.0).expect("it turns white");
    assert_eq!(colour, WHITE);
    assert!((white - 0.5).abs() < 1e-5, "{white}");
    run(&mut session, 11);
    assert_eq!(session.dimension(), DimensionId::Overworld);
    back_home(&mut session);
    assert_home(&session, "he slept on");
    done(session, &dir);
  }
}
