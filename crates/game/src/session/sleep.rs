//! The sleep of a player: aboard an End ship that sails to the harbour
//! (docs/end_ship_design.md, 4.3 and 16.3; R604), in a bed of the land, in
//! the bed of the dream, and his waking after a trip
//! (docs/aether_design.md, 8; R618).
//!
//! Here is how far he sleeps, what that leaves him of the picture and of the
//! sounds, and what holds him in a bed. The trips themselves are in
//! `dreaming.rs`. Whoever wants one writes `Session::dream_trip` and covers
//! the picture (`cover`), and the trip begins in the next tick, so that one
//! full frame of the colour is shown.
//!
//! BEHIND THE LOADING SCREEN the sleep stands still, and he is ticked all
//! the same once he has landed. So he is kept in his bed there too, but the
//! ticks of it do not count (`keep_in_bed`).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_core::{BlockPos, DimensionId, Rgb, Vec3};
use haiku_gen::{GreatShip, ShipPlan};
use haiku_items::BlockEntity;
use haiku_player::{PlayerInput, SleepState};
use haiku_save::{DreamWay, VoyageStage};

use super::Session;
use crate::arrival::Landing;
use crate::drowsiness::Drowsiness;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// Chat line as he begins to fall asleep (the End ship design, 16.3).
const EYES_ARE_HEAVY: &str = "Your eyes are heavy.";

/// Chat line for one who lies in the bed of the dream, in the dreams in
/// which he may not know yet that it leads home (docs/aether_design.md, 5.3;
/// APPROX, R618).
const SLEEP_ON: &str = "Use the bed again to sleep on, or just get up.";

/// The tick after his eyes begin to open at which `SLEEP_ON` is told: the
/// first one in which he can do so (APPROX, R618).
const TOLD_AT: u32 = 10;

/// The colour of the sleep on the way into the dream.
pub(super) const BLACK: Rgb = Rgb::from_hex(0x000000);

/// The colour of the sleep on the way home (docs/aether_design.md, 8.1;
/// APPROX, R618).
pub(super) const WHITE: Rgb = Rgb::from_hex(0xFFFFFF);

/// How much the picture clears and the sounds come back in a tick when the
/// sleep is broken off: all of it within 20 ticks (APPROX, R604).
const CLEARS: f32 = 1.0 / 20.0;

/// The ticks in which he is held in the bed after a trip of his first dream.
/// He rises by himself in the 10 after them (`Player::wake_in`), and stands
/// beside the bed after 40 (APPROX, R604, R618).
const HELD_FIRST: u32 = 30;

/// The ticks in which he is held in the bed after any later trip (APPROX,
/// R618).
const HELD_LATER: u32 = 10;

/// The ticks after which he rises from the bed of the dream though he has
/// not moved (APPROX, R618).
const LIES_AT_MOST: u32 = 100;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The sleep of a player, as the session keeps it from tick to tick (R604,
/// R618). Runtime only: who is loaded aboard grows tired anew, and for one
/// who is loaded in a bed or in the dream the level and the player know
/// enough.
#[derive(Debug)]
pub(super) struct SleepAboard {
  /// How far it is.
  pub(super) stage: Drowsiness,
  /// What lies over the picture: black on the way into the dream, white on
  /// the way home.
  pub(super) colour: Rgb,
  /// How much of that colour there was a tick ago, and how much there is
  /// now.
  dark: (f32, f32),
  /// The share of its loudness that every sound has now.
  share: f32,
  /// The bed that holds him or from which he is rising, and where he stands
  /// after that.
  in_bed: Option<(BlockPos, Vec3)>,
  /// The ticks that he has been held in it, those behind the loading screen
  /// left out.
  held: u32,
  /// Whether he is let go of the bed and rises.
  rises: bool,
  /// Whether it is a fall off the island that leads him home, of which he is
  /// told when he wakes.
  pub(super) fell: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The amount between `was` and `now` at the part `partial` of a tick, held
/// to 0 to 1, as a tint of the picture must be.
pub(super) fn tint_at((was, now): (f32, f32), partial: f32) -> f32 {
  (was + (now - was) * partial).clamp(0.0, 1.0)
}

/// Whether the player means to get up with `input`: he steps, jumps or
/// sneaks.
fn gets_up(input: &PlayerInput) -> bool {
  let steps = input.forward != 0.0 || input.strafe != 0.0;
  steps || input.jump || input.sneak
}

impl SleepAboard {
  /// The state of one who is awake.
  pub(super) fn new() -> SleepAboard {
    SleepAboard {
      stage: Drowsiness::Awake,
      colour: BLACK,
      dark: (0.0, 0.0),
      share: 1.0,
      in_bed: None,
      held: 0,
      rises: false,
      fell: false,
    }
  }

  /// The state of one whose world opens on the way into the dream: he has
  /// set out long ago, and waits in the black for the house (R618).
  pub(super) fn in_the_black() -> SleepAboard {
    SleepAboard {
      stage: Drowsiness::Black(2),
      dark: (1.0, 1.0),
      share: 0.0,
      ..SleepAboard::new()
    }
  }

  /// The share of its loudness that every sound has now.
  pub(super) fn loudness(&self) -> f32 {
    self.share
  }

  /// The colour over the picture at the part `partial` of a tick; `None`
  /// while he is awake and sees clearly. In the bed it is there also where
  /// it is clear, since it takes the place of the tint of waking (R603).
  pub(super) fn veil(&self, partial: f32) -> Option<(Rgb, f32)> {
    let clear = self.stage == Drowsiness::Awake
      && self.dark == (0.0, 0.0)
      && self.in_bed.is_none();
    (!clear).then(|| (self.colour, tint_at(self.dark, partial)))
  }
}

impl Session {
  /// Tick step, after all that may have hurt him: the sleep of the player
  /// and his waking (R604, R618). `input` is that of this tick. A sleeper's
  /// own tick does not see its presses, and here they get him up or let him
  /// sleep on.
  ///
  /// Its ticks stand still behind the loading screen. When he leaves the
  /// ship before the black, or his bed, or dies, the picture clears again,
  /// and the count begins anew when he is aboard or in a bed.
  pub(super) fn tick_sleep(&mut self, input: &PlayerInput) {
    let sailed = self.voyage_ticks();
    self.sleep_on(sailed, input);
  }

  /// `tick_sleep` for a player whose ship has sailed `sailed`: the ticks
  /// that are over and those of her whole way, as `voyage_ticks` has them.
  fn sleep_on(&mut self, sailed: Option<(u32, u32)>, input: &PlayerInput) {
    if matches!(self.slumber.stage, Drowsiness::Black(_)) {
      // Whatever has moved him, a command for one, he wakes where the trip
      // leads. That land would never be loaded with him elsewhere.
      self.wait_at_focus();
    }
    if self.turns_over(input) {
      self.slumber.stage = Drowsiness::Parting(0);
    } else if !self.curtain {
      self.go_on_sleeping(sailed);
    }
    self.keep_in_bed(input);
    let stage = self.slumber.stage;
    let was = self.slumber.dark.1;
    if let Drowsiness::Parting(tick) = stage {
      // What is left of the black of his waking goes over into the white,
      // so that nothing flashes. Where he sees clearly it is white at once.
      let left = Drowsiness::PARTS.saturating_sub(tick) + 1;
      self.slumber.colour = if was == 0.0 {
        WHITE
      } else {
        self.slumber.colour.lerp(WHITE, 1.0 / left as f32)
      };
    }
    self.slumber.dark = (was, stage.dark().max(was - CLEARS));
    self.share_sounds(stage.share().min(self.slumber.share + CLEARS));
  }

  /// One tick of the sleep itself.
  fn go_on_sleeping(&mut self, sailed: Option<(u32, u32)>) {
    let sailed = sailed.filter(|_| !self.player.dead);
    match self.slumber.stage {
      Drowsiness::Awake => {
        let tired = sailed.is_some_and(|(tick, ticks)| {
          tick >= Drowsiness::begins_at(ticks)
        });
        if tired {
          self.slumber.stage = Drowsiness::Falling(0);
          self.slumber.colour = BLACK;
          self.chat.push(EYES_ARE_HEAVY.to_owned());
        }
      }
      Drowsiness::Dozing(_) => {
        self.slumber.stage = match self.player.sleep {
          SleepState::Asleep { ticks, .. } => Drowsiness::Dozing(ticks),
          // He got up, a blow woke him, or his bed is gone.
          SleepState::Awake | SleepState::Waking { .. } => Drowsiness::Awake,
        };
      }
      Drowsiness::Falling(_) if sailed.is_none() => {
        self.slumber.stage = Drowsiness::Awake;
      }
      Drowsiness::Falling(tick) => self.fall_asleep(tick + 1),
      Drowsiness::Black(tick) => {
        self.slumber.stage = Drowsiness::Black(tick.saturating_add(1));
      }
      Drowsiness::Parting(tick) => self.part(tick + 1),
      Drowsiness::Waking(tick, opens) => self.open_eyes(tick, opens),
    }
  }

  /// He has been falling asleep aboard for `tick` ticks. A save begins
  /// before the black, and out of the black he goes into the dream. What
  /// belongs to the ship is done by the trip (`set_out_into_the_dream`).
  fn fall_asleep(&mut self, tick: u32) {
    self.slumber.stage = Drowsiness::Falling(tick);
    if tick == Drowsiness::SAVES_AT {
      self.begin_save();
    }
    if tick == Drowsiness::FALLS {
      self.begin_dream(DreamWay::Ship);
    }
  }

  /// Looks at one who may lie in a bed of the land. When he does and knows
  /// the dream, his sleep leads into it, and the picture darkens from here
  /// on. Returns whether that is so. For anybody else the bed is what it
  /// always was.
  ///
  /// `knows_the_dream` works out where the harbour lies, so it is asked here
  /// and not in each tick: `Dozing` remembers its answer.
  pub(super) fn doze(&mut self) -> bool {
    let SleepState::Asleep { ticks, .. } = self.player.sleep else {
      return false;
    };
    if !self.knows_the_dream() {
      return false;
    }
    self.slumber.stage = Drowsiness::Dozing(ticks);
    self.slumber.colour = BLACK;
    self.slumber.in_bed = None;
    true
  }

  /// Whether his sleep in a bed of the land is deep now and leads into the
  /// dream (docs/aether_design.md, 8.2; R618).
  pub(super) fn sleeps_into_the_dream(&self) -> bool {
    matches!(self.slumber.stage, Drowsiness::Dozing(_))
      && self.player.is_deeply_asleep()
      && !self.player.dead
  }

  /// Whether he turns over with `input` to sleep on: he lies in the bed of
  /// the dream, sees, and presses the use button. The first dream has only
  /// the bath, and in the first ticks the button may still be down from the
  /// evening.
  fn turns_over(&self, input: &PlayerInput) -> bool {
    let sees = matches!(
      self.slumber.stage,
      Drowsiness::Awake | Drowsiness::Waking(..)
    );
    let lies =
      self.slumber.in_bed.is_some() && self.slumber.held >= HELD_LATER;
    input.use_item
      && !self.curtain
      && sees
      && lies
      && self.dimension == DimensionId::Aether
      && !self.is_first_dream()
  }

  /// He has been sleeping on in the dream for `tick` ticks. Out of the full
  /// white he wakes at the first of his homes.
  fn part(&mut self, tick: u32) {
    self.slumber.stage = Drowsiness::Parting(tick);
    if tick >= Drowsiness::PARTS {
      self.wake_at(self.first_home());
    }
  }

  /// Lets him sleep on in the dream, in the bed `bed` if he uses one there.
  /// The place where he stands now is where he would get up again.
  pub(super) fn sleep_on_in(&mut self, bed: Option<BlockPos>) {
    if let Some(bed) = bed {
      self.slumber.in_bed = Some((bed, self.player.body.pos));
      self.slumber.held = 0;
      self.slumber.rises = false;
      self.player.wake_in(bed);
    }
    self.slumber.stage = Drowsiness::Parting(0);
  }

  /// Covers the picture with `colour` at once and silences the sounds, for
  /// a trip that begins in the next tick (`tick` is 0) or that has begun
  /// (docs/aether_design.md, 8.1; R618).
  pub(super) fn cover(&mut self, colour: Rgb, tick: u32) {
    self.slumber.stage = Drowsiness::Black(tick);
    self.slumber.colour = colour;
    self.slumber.dark = (1.0, 1.0);
    self.share_sounds(0.0);
  }

  /// Takes the cover away again from one who does not go, since the disk
  /// refuses to write: the picture clears as when a sleep is broken off.
  /// The shelter of one who had just woken at home ends with it: his eyes
  /// were still opening, and nothing else would end it any more.
  pub(super) fn uncover(&mut self) {
    self.slumber.stage = Drowsiness::Awake;
    self.slumber.fell = false;
    self.player.sheltered = false;
  }

  /// He has arrived, and his eyes begin to open out of the colour that
  /// covers the picture. With `bed` he lies in it, and stands at the place
  /// beside it when he has risen.
  pub(super) fn begin_waking(&mut self, bed: Option<(BlockPos, Vec3)>) {
    let opens = Drowsiness::opens(self.is_first_dream());
    self.slumber.stage = Drowsiness::Waking(0, opens);
    self.slumber.dark = (1.0, 1.0);
    self.slumber.in_bed = bed;
    self.slumber.held = 0;
    self.slumber.rises = false;
    self.slumber.fell = false;
    self.share_sounds(1.0);
    if let Some((bed, _)) = bed {
      self.player.wake_in(bed);
    }
  }

  /// His eyes have been opening for `tick` ticks before this one, of the
  /// `opens` that it takes. Behind the loading screen they wait, so in the
  /// tick with a `tick` of 0 he sees for the first time.
  fn open_eyes(&mut self, tick: u32, opens: u32) {
    if self.player.dead {
      self.end_sleep();
      return;
    }
    let dreams = self.dimension == DimensionId::Aether;
    if dreams && tick == 0 {
      self.dream_begins(self.is_first_dream());
    }
    let may_not_know = (2..=4).contains(&self.level.dream.dreams);
    let lies = self.slumber.in_bed.is_some();
    if dreams && tick == TOLD_AT && may_not_know && lies {
      self.chat.push(SLEEP_ON.to_owned());
    }
    let next = tick + 1;
    if next < opens {
      self.slumber.stage = Drowsiness::Waking(next, opens);
      return;
    }
    self.slumber.stage = Drowsiness::Awake;
    // R618: he sees and hears what is round him, so he can look after
    // himself from here on.
    self.player.sheltered = false;
    if dreams {
      self.tell_of_the_dream();
    }
  }

  /// Holds him in the bed while it is time for that, and sets him beside it
  /// once he has risen, or he would stand on it. One who is elsewhere by
  /// now, as after `/tp`, is left there.
  ///
  /// This runs behind the loading screen as well: he is ticked there and
  /// would rise. Those ticks do not count.
  fn keep_in_bed(&mut self, input: &PlayerInput) {
    let Some((bed, beside)) = self.slumber.in_bed else {
      return;
    };
    let here = BlockPos::containing(self.player.body.pos) == bed;
    if self.player.dead || !here {
      self.slumber.in_bed = None;
    } else if self.lies_still(input) {
      self.player.wake_in(bed);
      if !self.curtain {
        self.slumber.held = self.slumber.held.saturating_add(1);
      }
    } else if self.player.sleep == SleepState::Awake {
      self.place_player(beside);
      self.slumber.in_bed = None;
    }
  }

  /// Whether the bed still holds him. In the dream he lies after the first
  /// ticks until he means to get up with `input`, or he would have no time
  /// to choose between getting up and sleeping on. In his first dream, and
  /// at home, he is let go by himself.
  fn lies_still(&mut self, input: &PlayerInput) -> bool {
    let first = self.is_first_dream();
    let may_lie = self.dimension == DimensionId::Aether && !first;
    let least = if first { HELD_FIRST } else { HELD_LATER };
    let slumber = &mut self.slumber;
    let sleeps_on =
      matches!(slumber.stage, Drowsiness::Parting(_) | Drowsiness::Black(_));
    if sleeps_on {
      return true;
    }
    let done = !may_lie || gets_up(input) || slumber.held >= LIES_AT_MOST;
    slumber.rises = slumber.rises || (slumber.held >= least && done);
    !slumber.rises
  }

  /// Whether the land of a trip that is not there yet holds the player
  /// still (R249), or a trip that begins in this tick, so that nobody steps
  /// off a deck in it (docs/aether_design.md, 8.1; R618). Not a dead one on
  /// the way into the dream or out of it: his own tick has to report his
  /// death, and `player_died` drops the trip (R604, R618).
  ///
  /// The same holds for one whose trip through a portal waits for a save
  /// that is under way (`leave_for`; R720).
  pub(super) fn trip_holds_him(&self) -> bool {
    let waits = self.arrival.as_ref().is_some_and(|arrival| {
      let wakes =
        matches!(arrival.landing, Landing::Dream | Landing::Wake(..));
      !wakes || !self.player.dead
    });
    waits || self.waits_in_portal() || self.sets_out()
  }

  /// The ship on which he sleeps lies at the quay from now on. No place of
  /// the save hangs on it, since her blocks and all that is aboard lie in
  /// her docks.
  ///
  /// # Panics
  ///
  /// When no ship of the level sails. The trip asks first whether he is
  /// aboard one that does (`leave_the_ship`).
  pub(super) fn dock_ship(&mut self) {
    let voyage = &mut self.level.end.voyage;
    let voyage = voyage.as_mut().expect("he sleeps aboard the voyage");
    assert_eq!(
      voyage.stage,
      VoyageStage::Sailing,
      "nobody falls asleep aboard a ship that lies still"
    );
    voyage.stage = VoyageStage::Docked;
    voyage.clock = 0;
  }

  /// Puts the wings that the loom of `ship` has finished into his bag. With
  /// no room for them they leave the loom all the same, and the level counts
  /// them: loom and docks are not loaded when his eyes open, so the chest of
  /// gear in the dream has them for him (docs/aether_design.md, 8.3; R618).
  /// A loom that he never used has nothing, and one whose docks are not
  /// loaded keeps what it has.
  pub(super) fn take_new_wings(&mut self, ship: &GreatShip) {
    let at = ship.dock_cell(ShipPlan::LOOM);
    let c = self.world.content();
    let Some(BlockEntity::WingLoom(loom)) = self.block_entities.get_mut(at)
    else {
      return;
    };
    let Some(wings) = loom.wings.take() else {
      return;
    };
    if let Some(left) = self.player.inventory.insert(wings, c) {
      let owed = &mut self.level.dream.wings;
      *owed = owed.saturating_add(left.count);
    }
  }

  /// Ends the sleep of one who has died: the picture clears, and a trip into
  /// the dream or home from it is dropped, begun or not. It would wait for
  /// ever for a bed that nobody wakes in, and nothing would be saved. His
  /// respawn leads him out.
  pub(super) fn end_sleep(&mut self) {
    self.drop_landing(|landing| {
      matches!(landing, Landing::Dream | Landing::Wake(..))
    });
    // R720: where a rule lets him live again at once, he would be sent off
    // from his bed by the portal in which he died.
    self.drop_departure();
    self.break_off_sleep();
  }

  /// Ends the sleep where it is, for a change of dimension. The bed of the
  /// dream is not reached from another dimension, so the way to it is
  /// dropped. The way home is kept: it is there only when a landing whose
  /// place is gone goes on in another dimension (`land_awake`; R618).
  pub(super) fn break_off_sleep(&mut self) {
    self.drop_landing(|landing| landing == Landing::Dream);
    self.dream_trip = None;
    self.trip_asked = false;
    self.slumber.stage = Drowsiness::Awake;
    self.slumber.in_bed = None;
    self.slumber.fell = false;
    self.player.sheltered = false;
  }

  /// Drops the `Arrival` that waits when `ends` picks its landing.
  fn drop_landing(&mut self, ends: impl Fn(Landing) -> bool) {
    let waits = self.arrival.as_ref().map(|arrival| arrival.landing);
    if waits.is_some_and(ends) {
      self.arrival = None;
    }
  }

  /// Gives every sound the share `share` of its loudness.
  fn share_sounds(&mut self, share: f32) {
    if share != self.slumber.share {
      self.slumber.share = share;
      self.audio.set_share(share);
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use std::path::Path;

  use haiku_content::{BlockKind, Content, ItemKind, StatusEffect};
  use haiku_core::DimensionHeights;
  use haiku_items::{ItemStack, Menu, PlayerInventory, WingLoom};
  use haiku_mobs::EntityKind;
  use haiku_player::EffectInstance;
  use haiku_save::{Voyage, CLOCK_PER_TICK};
  use haiku_world::{Chunk, ChunkStatus, SetBlockFlags};

  use super::super::menu_tests::{
    carried, dropped, kill, stack, tick_player,
  };
  use super::super::stronghold_fixture::{
    open, reopen, run, run_until, scratch, stand, told_in, told_until,
  };
  use super::super::travel::block_feet;
  use super::super::voyage_tests::{after_crash, copy_folder};
  use super::*;
  use crate::chunk_budget::ChunkBudget;
  use crate::command::Command;
  use crate::dream_trip::DreamTrip;
  use crate::fleet::Fleet;
  use haiku_gen::AetherPlan;

  /// The ticks of the way of the ship in the tests.
  const WAY: u32 = 4_000;

  /// A ship so late on her way that who is aboard is tired.
  const TIRED: Option<(u32, u32)> = Some((WAY - 100, WAY));

  /// The line of a first dream that began aboard.
  const NOT_THE_HARBOUR: &str =
    "You slept the whole way. This is not the harbour.";

  /// A session in the End, in which the player stands on the loom of the
  /// ship nearest to the origin, which sails and has a new pair of wings in
  /// that loom, and the cell of the loom. Nothing but its chunk is loaded.
  fn aboard(dir: &Path) -> (Session, BlockPos) {
    let mut session = open(dir);
    session.world.rules.spawn_mobs = false;
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    let ship = session
      .generator
      .great_ship_nearest(0, 0, &[])
      .expect("a ship within reach");
    session.level.end.voyage = Some(Voyage {
      ship: ship.id(),
      stage: VoyageStage::Sailing,
      clock: (WAY - 100) * CLOCK_PER_TICK,
    });
    let loom = ship.dock_cell(ShipPlan::LOOM);
    let mut chunk = Chunk::new(loom.chunk(), DimensionHeights::END);
    chunk.status = ChunkStatus::Full;
    session.world.insert_chunk(chunk);
    let blocks = &Content::get().blocks;
    let state = blocks.default_state(BlockKind::WingLoom);
    session
      .world
      .set_block(loom, state, SetBlockFlags::RAW)
      .expect("the chunk is loaded");
    let done = WingLoom {
      wings: Some(stack(ItemKind::Elytra, 1)),
      ..WingLoom::new()
    };
    let entity = BlockEntity::WingLoom(Box::new(done));
    session.block_entities.insert(loom, entity);
    stand(&mut session, block_feet(loom.add(0, 1, 0)));
    see_the_voyage(&mut session);
    assert!(session.aboard().is_some(), "he is aboard her");
    session.chat.clear();
    (session, loom)
  }

  /// Has the fleet know the voyage of the level, as each tick does.
  fn see_the_voyage(session: &mut Session) {
    let end = &session.level.end;
    session.fleet = Fleet::opened(&session.generator, DimensionId::End, end);
  }

  /// As `aboard`, for a player who has been falling asleep for `tick` ticks.
  fn asleep_for(dir: &Path, tick: u32) -> (Session, BlockPos) {
    let (mut session, loom) = aboard(dir);
    session.slumber.stage = Drowsiness::Falling(tick);
    (session, loom)
  }

  /// The parts of a tick that the sleep hangs on, in their order, for a
  /// player whose ship has sailed `sailed`. He is held still as in
  /// `tick_with_input_time`. No land comes or goes by them: the voyage keeps
  /// the docks of a ship loaded, and it is not part of these tests.
  fn beat(session: &mut Session, sailed: Option<(u32, u32)>) {
    session.finish_arrival().expect("no dimension changes");
    let waits = session.trip_holds_him()
      || session.awaits_deck()
      || session.awaits_house();
    if !waits {
      tick_player(session);
    }
    session.sleep_on(sailed, &PlayerInput::default());
    session.tick_dream_trip().expect("the disk takes it");
    session.save_schedule().expect("the disk takes it");
  }

  /// Goes on from the last tick of the falling asleep until he is on his
  /// way: the black, and in the tick after it the trip.
  fn set_out(session: &mut Session) {
    beat(session, TIRED);
    assert_eq!(session.slumber.stage, Drowsiness::Black(0));
    beat(session, TIRED);
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert!(session.arriving(), "the house loads");
  }

  /// Ticks the whole session until he has landed in the bed.
  fn land(session: &mut Session) {
    run_until(session, "the house", None, |s| !s.arriving());
  }

  /// The pairs of wings in the loom at `at`, whose chunk is loaded.
  fn in_loom(session: &Session, at: BlockPos) -> u32 {
    match session.block_entities.get(at) {
      Some(BlockEntity::WingLoom(loom)) => {
        loom.wings.as_ref().map_or(0, |wings| u32::from(wings.count))
      }
      other => panic!("no loom, but {other:?}"),
    }
  }

  /// The pairs of wings in the bag of the player.
  fn in_bag(session: &Session) -> u32 {
    carried(&session.player.inventory, ItemKind::Elytra)
  }

  /// The pairs of wings in the chest of gear in the dream.
  fn in_chest(session: &Session) -> usize {
    let at = AetherPlan.gear_chest();
    let Some(BlockEntity::Chest(chest)) = session.block_entities.get(at)
    else {
      panic!("the house has its chest");
    };
    let c = Content::get();
    (0..chest.len())
      .filter_map(|slot| chest.slot(slot))
      .filter(|stack| stack.def(c).kind == ItemKind::Elytra)
      .count()
  }

  /// Leaves the world of `session` and opens it again.
  fn left_and_opened(session: Session, dir: &Path) -> Session {
    session.close().expect("the world is saved");
    reopen(dir)
  }

  /// The pairs of wings that the files have in the loom at `loom`.
  fn left_in_loom(session: &mut Session, loom: BlockPos) -> u32 {
    if session.dimension() != DimensionId::End {
      session
        .switch_dimension(DimensionId::End)
        .expect("the End opens");
    }
    session
      .fill_missing(loom.chunk(), 0, &mut ChunkBudget::unlimited())
      .expect("the chunk of the loom reads");
    in_loom(session, loom)
  }

  /// The stacks that lie about, also in the docks, which are far from the
  /// land.
  fn things_of(session: &Session) -> Vec<ItemStack> {
    let ids = session.entities.ids().into_iter();
    ids
      .filter_map(|id| match &session.entities.get(id)?.kind {
        EntityKind::Item(item) => Some(item.stack.clone()),
        _ => None,
      })
      .collect()
  }

  /// The stage of the voyage in the level.
  fn stage(session: &Session) -> VoyageStage {
    session.level.end.voyage.expect("a ship is away").stage
  }

  /// Whether he lies in the bed of the house.
  fn lies_in_bed(session: &Session) -> bool {
    BlockPos::containing(session.player.body.pos) == AetherPlan.bed()
      && matches!(session.player.sleep, SleepState::Waking { .. })
  }

  /// The feet of one who stands beside the bed of the house.
  fn bedside() -> Vec3 {
    block_feet(AetherPlan.bedside())
  }

  /// Runs the command `line`, and says whether it was done.
  fn command(session: &mut Session, line: &str) -> bool {
    Command::parse(line, Content::get())
      .unwrap_or_else(|e| panic!("{line}: {e}"))
      .execute(session)
      .is_ok()
  }

  #[test]
  fn r604_he_falls_asleep_aboard_and_wakes_in_the_bed() {
    let dir = scratch("r604_story");
    let (mut session, loom) = aboard(&dir);
    let begins = Drowsiness::begins_at(WAY);
    beat(&mut session, Some((begins - 1, WAY)));
    assert_eq!(session.slumber.stage, Drowsiness::Awake, "too early");
    assert_eq!(session.veil(1.0), None);
    beat(&mut session, Some((begins, WAY)));
    assert_eq!(session.chat, [EYES_ARE_HEAVY]);
    for tick in 1..Drowsiness::FALLS {
      beat(&mut session, TIRED);
      let now = Drowsiness::Falling(tick);
      assert_eq!(session.slumber.stage, now);
      let (_, dark) = session.veil(1.0).expect("the picture darkens");
      assert!((dark - now.dark()).abs() < 1e-5, "{dark} at {tick}");
      let share = session.slumber.share;
      assert!((share - now.share()).abs() < 1e-5, "{share} at {tick}");
      let above = loom.add(0, 1, 0);
      let feet = BlockPos::containing(session.player.body.pos);
      assert_eq!(feet, above, "he keeps his feet");
    }
    session.player.menu = Some(Menu::wing_loom(loom));
    beat(&mut session, TIRED);
    // One full frame of black, in which nothing changes hands and nobody
    // steps off the deck.
    assert_eq!(session.veil(0.0), Some((BLACK, 1.0)));
    assert_eq!(session.trip_colour(), Some(BLACK));
    assert_eq!(session.slumber.share, 0.0);
    assert!(session.trip_holds_him());
    assert_eq!(stage(&session), VoyageStage::Sailing);
    assert_eq!((in_loom(&session, loom), in_bag(&session)), (1, 0));
    beat(&mut session, TIRED);
    // The trip, all of it in one tick.
    assert_eq!(session.dimension(), DimensionId::Aether);
    assert!(session.arriving() && session.player.dreaming);
    assert!(session.player.menu.is_none(), "the screen closes");
    assert_eq!(in_bag(&session), 1);
    assert_eq!(session.level.end.voyage, None, "she is at her pier");
    let dream = session.level.dream;
    assert_eq!((dream.dreams, dream.now), (0, Some(DreamWay::Ship)));
    assert_eq!(session.veil(0.0), Some((BLACK, 1.0)));
    assert_eq!(session.slumber.share, 0.0);
    land(&mut session);
    // All in the one tick in which his eyes open.
    assert_eq!(session.level.dream.dreams, 1);
    assert!(session.is_saving(), "a save begins");
    assert!(lies_in_bed(&session));
    assert_eq!(session.take_facing(), Some((90.0, Some(0.0))), "west");
    assert_eq!(session.slumber.share, 1.0);
    assert_eq!(session.player.respawn, None, "no respawn point");
    // The first dream is slow: he is held for 30 ticks, and rises in 10.
    for tick in 1..39 {
      run(&mut session, 1);
      assert!(lies_in_bed(&session), "tick {tick}");
    }
    run(&mut session, 1);
    assert_eq!(session.player.sleep, SleepState::Awake);
    assert_eq!(session.player.body.pos, bedside());
    let told = told_in(&mut session, 59);
    assert!(!told.iter().any(|line| line == NOT_THE_HARBOUR), "not yet");
    let told = told_in(&mut session, 1);
    assert!(told.iter().any(|line| line == NOT_THE_HARBOUR), "{told:?}");
    run(&mut session, 1);
    assert_eq!(session.veil(0.5), None, "he sees clearly");
    session.close().expect("closes");
  }

  #[test]
  fn r604_a_world_left_at_each_tick_of_the_sleep_holds_one_pair_of_wings() {
    let first = Drowsiness::SAVES_AT;
    // The black, the trip, and a tick of the wait for the house.
    for quit in first..=Drowsiness::FALLS + 2 {
      let dir = scratch("r604_quit");
      let (mut session, loom) = asleep_for(&dir, first - 1);
      for _ in first..=quit {
        beat(&mut session, TIRED);
      }
      let gone = quit > Drowsiness::FALLS;
      assert_eq!(session.arriving(), gone, "tick {quit}");
      let mut again = left_and_opened(session, &dir);
      // What was written is whole: he is aboard as she sails, or on his way
      // into the house, and she lies at her pier.
      if gone {
        assert_eq!(again.dimension(), DimensionId::Aether);
        assert_eq!(again.level.end.voyage, None, "tick {quit}");
        assert!(again.arriving(), "tick {quit}");
        assert_eq!(again.veil(1.0), Some((BLACK, 1.0)), "tick {quit}");
        assert_eq!(again.trip_colour(), Some(BLACK));
        assert_eq!(again.level.dream.dreams, 0, "he has not landed");
      } else {
        assert_eq!(again.dimension(), DimensionId::End);
        assert_eq!(stage(&again), VoyageStage::Sailing, "tick {quit}");
        let deck = block_feet(loom.add(0, 1, 0));
        assert_eq!(again.player.body.pos, deck, "tick {quit}");
        assert!(!again.arriving(), "tick {quit}");
        assert_eq!(again.veil(1.0), None, "the sleep is not saved");
      }
      let bag = in_bag(&again);
      let held = (left_in_loom(&mut again, loom), bag);
      let wanted = if gone { (0, 1) } else { (1, 0) };
      assert_eq!(held, wanted, "tick {quit}");
      drop(again);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_a_crash_behind_each_file_of_the_trip_never_costs_the_wings() {
    for full in [false, true] {
      let dir = scratch("r618_step_4");
      let shots: Vec<_> =
        (0..3).map(|n| scratch(&format!("r618_shot_{n}"))).collect();
      let (mut session, loom) = asleep_for(&dir, 250);
      if full {
        fill_bag(&mut session);
      }
      // The steps of the trip, one by one: the save of the second one, then
      // the level of the fourth one, then its player.
      session.empty_hands();
      session.begin_save();
      session.finish_saving().expect("saves");
      copy_folder(&dir, &shots[0]);
      assert!(session.leave_the_ship());
      session.level.dream.now = Some(DreamWay::Ship);
      session.save.save_level(&session.level).expect("saves");
      copy_folder(&dir, &shots[1]);
      session.save.save_player(&session.player).expect("saves");
      copy_folder(&dir, &shots[2]);
      drop(session);
      for (n, opens) in [
        (0, DimensionId::End),
        (1, DimensionId::Aether),
        (2, DimensionId::Aether),
      ] {
        let what = format!("behind file {n}, full: {full}");
        let shot = &shots[n];
        let mut again = after_crash("r618_after", shot, shot, shot);
        assert_eq!(again.dimension(), opens, "{what}");
        let (bag, owed) = (in_bag(&again), again.level.dream.wings);
        let loom = left_in_loom(&mut again, loom);
        let all = loom + bag + u32::from(owed);
        assert!((1..=2).contains(&all), "{what}: {all} pairs");
        assert_eq!(n == 0 || (n == 1 && !full), all == 1, "{what}");
        drop(again);
      }
      for path in shots.iter().chain([&dir]) {
        std::fs::remove_dir_all(path).expect("scratch dir removed");
      }
    }
  }

  /// Fills every slot of the bag, so that nothing more goes in.
  fn fill_bag(session: &mut Session) {
    for slot in 0..PlayerInventory::MAIN.end {
      *session.player.inventory.slot_mut(slot) =
        Some(stack(ItemKind::Bone, 64));
    }
  }

  #[test]
  fn r618_a_full_bag_finds_the_new_wings_in_the_chest_by_the_bed() {
    let dir = scratch("r604_full_bag");
    let (mut session, loom) = asleep_for(&dir, Drowsiness::FALLS - 1);
    fill_bag(&mut session);
    let bag = session.player.inventory.clone();
    set_out(&mut session);
    assert_eq!(session.level.dream.wings, 1, "they are owed to him");
    // The world is left in the black, and nothing is lost by that.
    let mut again = left_and_opened(session, &dir);
    assert_eq!(again.level.dream.wings, 1);
    let told = told_until(&mut again, "the house", |s| !s.arriving());
    let line = "Your new wings lie in the chest by the bed.";
    assert!(told.iter().any(|said| said == line), "{told:?}");
    assert_eq!((in_chest(&again), again.level.dream.wings), (1, 0));
    assert_eq!(again.player.inventory, bag);
    assert!(dropped(&again).is_empty(), "nothing falls to the floor");
    assert_eq!(left_in_loom(&mut again, loom), 0);
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_he_keeps_all_that_he_has_and_is() {
    let dir = scratch("r604_keeps");
    let (mut session, _) = asleep_for(&dir, Drowsiness::FALLS - 1);
    let speed = StatusEffect::Speed;
    let effect = EffectInstance::timed(speed, 1, 9_000);
    let player = &mut session.player;
    player.health = 13.0;
    player.food.level = 11;
    player.experience.level = 7;
    player.effects.add(effect);
    *player.inventory.slot_mut(3) = Some(stack(ItemKind::Diamond, 5));
    beat(&mut session, TIRED);
    let before = (
      session.player.health,
      session.player.food,
      session.player.experience,
    );
    let mut bag = session.player.inventory.clone();
    beat(&mut session, TIRED);
    land(&mut session);
    let player = &session.player;
    let after = (player.health, player.food, player.experience);
    assert_eq!(after, before);
    let left = player.effects.get(speed).and_then(|e| e.duration);
    assert!(left.is_some_and(|ticks| ticks > 8_990), "{left:?}");
    let c = Content::get();
    assert_eq!(bag.insert(stack(ItemKind::Elytra, 1), c), None);
    assert_eq!(player.inventory, bag, "the new wings and nothing else");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_overboard_at_the_last_tick_he_sees_clearly_again() {
    let dir = scratch("r604_overboard");
    let last = Drowsiness::FALLS - 1;
    let (mut session, _) = asleep_for(&dir, last - 1);
    beat(&mut session, TIRED);
    assert_eq!(session.slumber.stage, Drowsiness::Falling(last));
    beat(&mut session, None);
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    let (_, dark) = session.veil(1.0).expect("it is still dark");
    assert!(dark > 0.9, "the picture does not jump");
    for _ in 0..21 {
      beat(&mut session, None);
    }
    assert_eq!(session.veil(1.0), None);
    assert_eq!(session.slumber.share, 1.0);
    assert_eq!(stage(&session), VoyageStage::Sailing);
    assert!(!session.arriving());
    // Aboard again he needs all the 260 ticks anew.
    beat(&mut session, TIRED);
    for tick in 1..Drowsiness::FALLS {
      beat(&mut session, TIRED);
      assert_eq!(session.slumber.stage, Drowsiness::Falling(tick));
    }
    beat(&mut session, TIRED);
    assert_eq!(session.slumber.stage, Drowsiness::Black(0));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_a_death_aboard_clears_the_picture() {
    let dir = scratch("r604_dies");
    let (mut session, _) = asleep_for(&dir, 220);
    beat(&mut session, TIRED);
    kill(&mut session);
    for _ in 0..22 {
      beat(&mut session, TIRED);
    }
    assert_eq!(session.slumber.stage, Drowsiness::Awake, "the dead wake");
    assert_eq!(session.veil(1.0), None);
    assert_eq!(stage(&session), VoyageStage::Sailing);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_he_who_comes_back_at_the_end_sleeps_all_the_same() {
    for left in [259, 100, 1] {
      let dir = scratch("r604_late");
      let (mut session, _) = aboard(&dir);
      // The voyage holds her clock one tick short of the end for him.
      let sailed =
        |ticks: u32| Some(((WAY - left + ticks).min(WAY - 1), WAY));
      for ticks in 0..=Drowsiness::FALLS {
        assert_eq!(session.dream_trip, None, "{left} left, tick {ticks}");
        beat(&mut session, sailed(ticks));
      }
      assert_eq!(session.slumber.stage, Drowsiness::Black(0), "{left} left");
      beat(&mut session, sailed(Drowsiness::FALLS + 1));
      assert_eq!(session.dimension(), DimensionId::Aether, "{left} left");
      assert_eq!(in_bag(&session), 1, "{left} left");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r604_a_kill_in_the_black_leaves_a_session_that_goes_on_and_saves() {
    let dir = scratch("r604_kill");
    let (mut session, loom) = asleep_for(&dir, Drowsiness::FALLS - 1);
    let diamonds = stack(ItemKind::Diamond, 5);
    *session.player.inventory.slot_mut(0) = Some(diamonds.clone());
    beat(&mut session, TIRED);
    assert!(session.dream_trip.is_some());
    assert!(command(&mut session, "kill"));
    // His death is told at once, and nobody goes anywhere.
    beat(&mut session, None);
    assert_eq!(session.dream_trip, None);
    assert_eq!(session.dimension(), DimensionId::End);
    assert_eq!(things_of(&session), [diamonds]);
    assert_eq!(in_loom(&session, loom), 1);
    for _ in 0..21 {
      beat(&mut session, None);
    }
    assert_eq!(session.veil(1.0), None);
    session.save_all().expect("saves");
    session.begin_save();
    assert!(session.is_saving(), "nothing holds the save back");
    let mut again = left_and_opened(session, &dir);
    assert!(again.player.dead, "the save has his death");
    assert_eq!((left_in_loom(&mut again, loom), in_bag(&again)), (1, 0));
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_a_kill_on_the_way_into_the_dream_is_told_and_drops_the_way() {
    let dir = scratch("r618_kill_on_the_way");
    let (mut session, _) = asleep_for(&dir, Drowsiness::FALLS - 1);
    set_out(&mut session);
    assert!(command(&mut session, "kill"));
    assert!(session.player.dead && session.arriving());
    run(&mut session, 1);
    assert!(!session.arriving(), "nobody waits for the house any more");
    assert_eq!(dropped(&session), [stack(ItemKind::Elytra, 1)]);
    let clears = session.veil(1.0).is_some_and(|(_, dark)| dark < 1.0);
    assert!(clears, "the picture clears");
    // He is dead in the dream, also after a load, and does not land there.
    assert!(session.player.dreaming);
    let again = left_and_opened(session, &dir);
    assert_eq!(again.dimension(), DimensionId::Aether);
    assert!(again.player.dead && !again.arriving());
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_a_change_of_dimension_drops_the_way_to_the_house() {
    let dir = scratch("r604_away");
    let (mut session, _) = asleep_for(&dir, Drowsiness::FALLS - 1);
    set_out(&mut session);
    session
      .switch_dimension(DimensionId::Overworld)
      .expect("the Overworld opens");
    assert!(!session.arriving());
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    // By whatever way he leaves, the dream is over.
    assert!(!session.player.dreaming);
    assert_eq!(session.level.dream.now, None);
    let again = left_and_opened(session, &dir);
    assert_eq!(again.dimension(), DimensionId::Overworld, "it was saved");
    drop(again);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_no_pearl_and_no_command_fetches_him_out_of_the_black() {
    let dir = scratch("r604_pearl");
    let (mut session, _) = asleep_for(&dir, Drowsiness::FALLS - 1);
    let over = session.player.eye_pos();
    session.entities.shoot_pearl(over, Vec3::new(0.0, 1.0, 0.0));
    set_out(&mut session);
    assert!(session.entities.is_empty(), "the pearl is gone");
    assert!(command(&mut session, "tp 100 80 100"));
    run(&mut session, 1);
    if session.arriving() {
      assert_eq!(session.player.body.pos, bedside(), "he waits there");
    }
    land(&mut session);
    assert!(lies_in_bed(&session));
    // Once he is awake a command takes him where it says.
    assert!(command(&mut session, "tp 0 213 8"));
    run(&mut session, 45);
    let feet = session.player.body.pos;
    assert!((feet.x, feet.z) == (0.0, 8.0), "he is at {feet:?}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r604_the_sleep_stands_still_behind_the_loading_screen() {
    let dir = scratch("r604_curtain");
    let (mut session, _) = asleep_for(&dir, 50);
    beat(&mut session, TIRED);
    let seen = session.veil(1.0);
    session.curtain = true;
    for _ in 0..10 {
      beat(&mut session, TIRED);
      assert_eq!(session.slumber.stage, Drowsiness::Falling(51));
      assert_eq!(session.veil(1.0), seen);
    }
    session.curtain = false;
    beat(&mut session, TIRED);
    assert_eq!(session.slumber.stage, Drowsiness::Falling(52));
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_dream_from_any_ship_and_on_foot_docks_none_that_does_not_sail() {
    for (stage, on_foot, gives) in [
      (None, false, false),
      (Some(VoyageStage::Waking), false, false),
      (Some(VoyageStage::Sailing), false, true),
      (Some(VoyageStage::Docked), false, true),
      (Some(VoyageStage::Sailing), true, false),
    ] {
      let what = format!("{stage:?}, on foot: {on_foot}");
      let dir = scratch("r618_dream_from");
      let (mut session, loom) = aboard(&dir);
      let sails = session.level.end.voyage.expect("she sails");
      session.level.end.voyage =
        stage.map(|stage| Voyage { stage, ..sails });
      see_the_voyage(&mut session);
      if on_foot {
        stand(&mut session, Vec3::new(0.5, 100.0, 0.5));
      }
      assert!(command(&mut session, "dream"), "{what}");
      assert!(!command(&mut session, "dream"), "{what}: he is on his way");
      let trip = Some(DreamTrip::Into(DreamWay::Command));
      assert_eq!(session.dream_trip, trip);
      beat(&mut session, None);
      assert_eq!(session.dimension(), DimensionId::Aether, "{what}");
      let bag = in_bag(&session);
      assert_eq!(bag, u32::from(gives), "{what}");
      let now = session.level.dream.now;
      assert_eq!(now, Some(DreamWay::Command), "{what}");
      assert!(!command(&mut session, "ship house"), "{what}: he waits");
      assert_eq!(left_in_loom(&mut session, loom) + bag, 1, "{what}");
      drop(session);
      std::fs::remove_dir_all(&dir).expect("scratch dir removed");
    }
  }

  #[test]
  fn r618_aboard_a_disk_that_refuses_lets_him_grow_tired_anew() {
    let dir = scratch("r618_refused_aboard");
    let (mut session, loom) = asleep_for(&dir, Drowsiness::FALLS - 1);
    // The place of the file that the level is written to first.
    let in_the_way = session.save.dir().join("level.dat.tmp");
    session.finish_saving().expect("nothing is under way");
    std::fs::create_dir(&in_the_way).expect("the folder is made");
    beat(&mut session, TIRED);
    beat(&mut session, TIRED);
    assert_eq!(session.dimension(), DimensionId::End, "he stays");
    assert_eq!(session.dream_trip, None);
    assert_eq!(session.slumber.stage, Drowsiness::Awake);
    assert_eq!(stage(&session), VoyageStage::Sailing);
    assert_eq!((in_loom(&session, loom), in_bag(&session)), (1, 0));
    std::fs::remove_dir(&in_the_way).expect("the folder goes");
    for _ in 0..=Drowsiness::FALLS + 1 {
      beat(&mut session, TIRED);
    }
    assert_eq!(session.dimension(), DimensionId::Aether, "now he goes");
    assert_eq!(in_bag(&session), 1);
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r618_the_black_of_his_waking_goes_over_into_the_white() {
    let dir = scratch("r618_colours");
    let mut session = open(&dir);
    let still = PlayerInput::default();
    // Half awake, he turns over.
    session.slumber.dark = (0.5, 0.5);
    let mut last = 0.5;
    let mut grey = 0;
    for tick in 1..Drowsiness::PARTS {
      session.slumber.stage = Drowsiness::Parting(tick - 1);
      session.sleep_on(None, &still);
      assert_eq!(session.slumber.stage, Drowsiness::Parting(tick));
      let (colour, amount) = session.veil(1.0).expect("it is covered");
      assert!((amount - last).abs() < 0.051, "it does not jump at {tick}");
      assert!(colour.r >= grey && colour.r - grey < 40, "at {tick}");
      (last, grey) = (amount, colour.r);
    }
    assert!(last > 0.94 && grey > 200, "{last} of {grey}");
    // One who sees clearly has white from the start.
    session.slumber = SleepAboard::new();
    session.slumber.stage = Drowsiness::Parting(0);
    session.sleep_on(None, &still);
    let (colour, amount) = session.veil(1.0).expect("it begins");
    assert_eq!(colour, WHITE);
    assert!((amount - 0.05).abs() < 1e-6, "{amount}");
    drop(session);
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
