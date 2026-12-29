//! The gift of the End: one who comes there without a Super Ender Pearl gets
//! one (the owner, 28 December 2026; R693).
//!
//! The owner: "Upon entering the end, we grant the user a new special ender
//! pearl that replaces all ender pearls in the player's hotbar." Every way
//! into the End counts: a portal, a command, a waking on the stage, and a
//! world that opens there. What the pearl is good for he finds out by
//! himself: neither the line nor anything else tells of the towers.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};

use super::Session;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// What he is told when he gets it (APPROX, our own words, R693).
const PEARL_GIVEN: &str =
  "You have a Super Ender Pearl now. It never runs out, and it stays with \
   you.";

/// What he is told when there is no room for it in the hotbar (APPROX, our
/// own words, R725).
const NO_ROOM: &str =
  "Your bag is full, so your Super Ender Pearl lies in its own slot, beside \
   the off hand. You can only throw it from a hand.";

/// What is heard when he gets it: an Eye of Ender that goes into its frame,
/// and the chime over it (APPROX, our own choice, R693).
const PEARL_SOUNDS: [Sound; 2] = [Sound::EyeSet, Sound::Chime];

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Tick step after that of the stones of the stage: gives the Super Ender
  /// Pearl to one who has come into the End without it, once for each time
  /// that he comes (R693), and lays the pearl of one who has it into the
  /// hotbar when it is in none of his hands (the owner: "it must be placed
  /// in the hotbar"; R725).
  ///
  /// It waits until he sees where he is: while the trip waits for its land,
  /// behind the loading screen, and while he is dead. After `/clear` has
  /// taken the pearl he gets a new one when he next comes into the End.
  pub(super) fn give_super_pearl(&mut self) {
    let waits = self.curtain || self.arrival.is_some() || self.player.dead;
    if !self.pearl_due || waits {
      return;
    }
    self.pearl_due = false;
    let c = self.world.content();
    if !self.player.has_super_pearl() {
      self.player.inventory.receive_super_pearl(c);
      self.chat.push(PEARL_GIVEN.to_owned());
      for sound in PEARL_SOUNDS {
        self.play_sound(sound, VoicePlace::Own(0.0));
      }
    }
    let at_hand = self.player.inventory.ready_super_pearl(c);
    // One that hangs on the cursor of an open screen is his to lay down.
    if !at_hand && self.player.menu.is_none() {
      self.chat.push(NO_ROOM.to_owned());
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use haiku_content::{Content, ItemKind};
  use haiku_core::{DimensionId, DragonAct};
  use haiku_items::{ItemStack, PlayerInventory};

  use super::super::menu_tests::dropped;
  use super::super::stronghold_fixture::{
    open, reopen, run, run_until, scratch, told_in,
  };
  use super::*;
  use crate::arrival::Arrival;
  use crate::command::Command;
  use crate::command_error::CommandError;

  /// The Super Ender Pearl.
  fn super_pearl() -> ItemStack {
    ItemStack::of(ItemKind::SuperEnderPearl, 1, Content::get())
  }

  /// The slots of the player in which something of `kind` lies.
  fn places(session: &Session, kind: ItemKind) -> Vec<usize> {
    let c = Content::get();
    let holds = |slot: &usize| {
      let stack = session.player.inventory.slot(*slot);
      stack.is_some_and(|stack| stack.def(c).kind == kind)
    };
    (0..=PlayerInventory::PEARL).filter(holds).collect()
  }

  /// Puts `count` of `kind` into `slot`.
  fn put(session: &mut Session, slot: usize, kind: ItemKind, count: u8) {
    let stack = ItemStack::of(kind, count, Content::get());
    *session.player.inventory.slot_mut(slot) = Some(stack);
  }

  /// Changes to the dimension `to`, and gives him what is due there. Returns
  /// how many sounds the gift made.
  fn come_to(session: &mut Session, to: DimensionId) -> u64 {
    session.switch_dimension(to).expect("it opens");
    let before = session.sound_count;
    session.give_super_pearl();
    session.sound_count - before
  }

  /// Runs the command `line`.
  fn command(session: &mut Session, line: &str) -> Result<(), CommandError> {
    let read = Command::parse(line, Content::get()).expect("it reads");
    read.execute(session).map(|_| ())
  }

  /// How often he has been told of the gift since the last tick.
  fn told(session: &Session) -> usize {
    session.chat.iter().filter(|l| *l == PEARL_GIVEN).count()
  }

  #[test]
  fn r693_the_end_gives_it_in_the_place_of_the_pearls_and_only_once() {
    let dir = scratch("r693_gift");
    let mut session = open(&dir);
    put(&mut session, 3, ItemKind::EnderPearl, 16);
    put(&mut session, 6, ItemKind::EnderPearl, 2);
    put(&mut session, 12, ItemKind::EnderPearl, 5);
    session.give_super_pearl();
    assert_eq!(told(&session), 0, "the Overworld gives nothing");
    assert_eq!(come_to(&mut session, DimensionId::Nether), 0);
    assert_eq!(told(&session), 0, "nor does the Nether");
    assert_eq!(come_to(&mut session, DimensionId::End), 2, "it is heard");
    assert_eq!(told(&session), 1);
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [3]);
    assert_eq!(places(&session, ItemKind::EnderPearl), [12]);
    // The second time he has it, and his new pearls are left alone.
    come_to(&mut session, DimensionId::Overworld);
    put(&mut session, 0, ItemKind::EnderPearl, 4);
    assert_eq!(come_to(&mut session, DimensionId::End), 0);
    assert_eq!(told(&session), 1);
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [3]);
    assert_eq!(places(&session, ItemKind::EnderPearl), [0, 12]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r693_the_tick_gives_it_when_he_sees_where_he_is() {
    let dir = scratch("r693_waits");
    let mut session = open(&dir);
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    // The dragon is gone, so that no tick asks for the land of her stage.
    session.level.dragon.act = DragonAct::Gone;
    session.story.act = DragonAct::Gone;
    let none = Vec::<usize>::new();
    // A trip that waits, the loading screen, and a death.
    session.arrival = Some(Arrival::into_the_dream());
    session.give_super_pearl();
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), none);
    session.arrival = None;
    session.curtain = true;
    session.give_super_pearl();
    session.curtain = false;
    session.player.dead = true;
    session.give_super_pearl();
    session.player.dead = false;
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), none);
    let lines = told_in(&mut session, 1);
    assert!(lines.iter().any(|line| line == PEARL_GIVEN), "{lines:?}");
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    let lines = told_in(&mut session, 2);
    assert!(!lines.iter().any(|line| line == PEARL_GIVEN), "{lines:?}");
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r693_a_world_that_opens_in_the_end_gives_it_and_keeps_it() {
    let dir = scratch("r693_opens");
    let mut session = open(&dir);
    // A world that an older version left in the End: he has none.
    session
      .switch_dimension(DimensionId::End)
      .expect("the End opens");
    session.close().expect("closes");
    let mut session = reopen(&dir);
    assert_eq!(session.dimension(), DimensionId::End);
    session.give_super_pearl();
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    // He puts it into its own slot, and the file has it there.
    let own = PlayerInventory::PEARL;
    let pearl = session.player.inventory.slot_mut(0).take();
    *session.player.inventory.slot_mut(own) = pearl;
    session.close().expect("closes");
    let mut session = reopen(&dir);
    session.give_super_pearl();
    assert_eq!(told(&session), 0, "he has it");
    // It is laid into the hotbar again, without a word (R725).
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    // `/clear` takes it, and nothing gives it back until he comes again.
    command(&mut session, "clear").expect("it clears");
    session.give_super_pearl();
    assert!(!session.player.has_super_pearl());
    come_to(&mut session, DimensionId::Overworld);
    assert!(!session.player.has_super_pearl());
    come_to(&mut session, DimensionId::End);
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r693_he_has_it_after_a_death_and_the_respawn() {
    let dir = scratch("r693_death");
    let mut session = open(&dir);
    session.world.rules.keep_inventory = false;
    let feet = session.player.body.pos;
    run_until(&mut session, "the spawn", Some(feet), Session::spawn_ready);
    *session.player.inventory.slot_mut(4) = Some(super_pearl());
    put(&mut session, 5, ItemKind::Diamond, 3);
    command(&mut session, "kill").expect("it kills");
    run(&mut session, 1);
    assert!(session.player.dead);
    let diamonds = ItemStack::of(ItemKind::Diamond, 3, Content::get());
    let lying = dropped(&session);
    assert!(lying.contains(&diamonds), "{lying:?}");
    assert!(!lying.contains(&super_pearl()), "{lying:?}");
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [4]);
    session.respawn();
    run_until(&mut session, "his new life", None, |s| !s.player.dead);
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [4]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }

  #[test]
  fn r693_a_command_gives_one_to_him_who_has_none() {
    let dir = scratch("r693_give");
    let mut session = open(&dir);
    let refused = |answer: Result<(), CommandError>| {
      matches!(answer, Err(CommandError::Failed(_)))
    };
    let two = command(&mut session, "give super_ender_pearl 2");
    assert!(refused(two), "there is one for a player");
    assert!(!session.player.has_super_pearl());
    command(&mut session, "give super_ender_pearl").expect("it gives one");
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    let again = command(&mut session, "give super_ender_pearl");
    assert!(refused(again), "he has it");
    assert_eq!(places(&session, ItemKind::SuperEnderPearl), [0]);
    // It is counted in its own slot too.
    let pearl = session.player.inventory.slot_mut(0).take();
    *session.player.inventory.slot_mut(PlayerInventory::PEARL) = pearl;
    let read = Command::parse("clear super_ender_pearl 0", Content::get());
    let found = read.expect("it reads").execute(&mut session);
    let found = found.expect("it counts").lines;
    assert_eq!(found, ["Found 1 matching items"]);
    session.close().expect("closes");
    std::fs::remove_dir_all(&dir).expect("scratch dir removed");
  }
}
