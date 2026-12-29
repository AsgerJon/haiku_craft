//! What opens, shuts and clicks round the player, as he hears it: doors,
//! trapdoors and switches when the world moves them, and the lids of
//! containers when a screen opens and closes (R612).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{MovingPart, VoicePlace};
use haiku_core::{mix64, Vec3};
use haiku_items::MenuKind;

use super::{block_centre, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The doors, trapdoors and switches that are heard in one tick at the most,
/// the nearest first (APPROX, our own tunable, R612). A machine of many
/// doors and plates is a clatter with four of them already, and each one
/// more costs time.
const HEARD_AT_ONCE: usize = 4;

/// The lowest pitch of what opens, shuts or clicks; the highest is 1, as the
/// clip was recorded (APPROX, our own choice, R612: the owner's table gives
/// no pitch).
const LOWEST_PITCH: f32 = 0.9;

/// The salt of that pitch, so that it does not go by the same number as the
/// clip does (own value, R612).
const PITCH_SALT: u64 = 61_200;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Plays the doors, trapdoors and switches that moved since the last call,
  /// each where it is (R612): the nearest `HEARD_AT_ONCE`, and none beyond
  /// their reach. The session asks once a tick, after the events of the
  /// world.
  pub(super) fn hear_parts(&mut self) {
    let moved = std::mem::take(&mut self.moved_parts);
    for (part, on, at) in self.nearest_parts(moved) {
      self.play_part(part, on, at);
    }
  }

  /// Those of `moved` that are heard, the nearest first. Two that are
  /// equally far keep their order.
  fn nearest_parts(
    &self,
    moved: Vec<(MovingPart, bool, Vec3)>,
  ) -> Vec<(MovingPart, bool, Vec3)> {
    let ear = self.player.eye_pos();
    let away = |at: Vec3| (self.fleet.between(at, ear, 1.0) - ear).length();
    let mut near: Vec<_> = moved
      .into_iter()
      .map(|(part, on, at)| (away(at), (part, on, at)))
      .filter(|(blocks, _)| *blocks < MovingPart::REACH)
      .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    near.truncate(HEARD_AT_ONCE);
    near.into_iter().map(|(_, moved)| moved).collect()
  }

  /// Plays the lid of the container whose screen has opened or closed since
  /// the last call, at the container (R612).
  ///
  /// `close_menu` asks, and the tick after the uses of the player. So a lid
  /// is heard once each way, by whatever way its screen ends: also when the
  /// block is gone by then, since what it was is kept from the opening on.
  /// A screen that is refused in the same tick was never open.
  pub(super) fn hear_lid(&mut self) {
    let shown = self.shown_lid();
    if shown == self.lid {
      return;
    }
    let before = std::mem::replace(&mut self.lid, shown);
    if let Some((part, at)) = before {
      self.play_part(part, false, at);
    }
    if let Some((part, at)) = shown {
      self.play_part(part, true, at);
    }
  }

  /// The lid that the open screen has lifted, with the middle of its
  /// container, which for a double chest is between its two halves. `None`
  /// for a screen without a lid, and for one whose block is not there.
  ///
  /// APPROX: the lid that was heard to open stays what it is while its
  /// screen shows, also when the copper of the chest weathers meanwhile. The
  /// chest of a boat, which is no block, has no lid here (a gap).
  fn shown_lid(&self) -> Option<(MovingPart, Vec3)> {
    let menu = self.player.menu.as_ref()?;
    let has_lid = matches!(
      menu.kind,
      MenuKind::Chest { .. }
        | MenuKind::Provisions
        | MenuKind::Barrel
        | MenuKind::ShulkerBox
    );
    if !has_lid {
      return None;
    }
    let (first, last) = (*menu.targets.first()?, *menu.targets.last()?);
    let at = (block_centre(first) + block_centre(last)) * 0.5;
    if let Some(lid) = self.lid.filter(|(_, place)| *place == at) {
      return Some(lid);
    }
    let state = self.world.block(first)?;
    let kind = self.world.content().blocks.kind_of(state);
    MovingPart::of_kind(kind).map(|part| (part, at))
  }

  /// Starts the sound of `part` at `at` (R612; see `play_sound`): of opening
  /// or coming on (`on`), or of shutting or going off.
  fn play_part(&mut self, part: MovingPart, on: bool, at: Vec3) {
    self.sound_count += 1;
    let pitch = part_pitch(self.sound_count);
    let place = VoicePlace::At(at);
    self
      .audio
      .play_part_at((part, on), self.sound_count, pitch, place);
  }
}

/// The pitch of the `count`-th sound when it is a part that moves, from
/// `LOWEST_PITCH` to 1 (R612). It goes by the count alone, as the clip does,
/// so nothing is drawn from the random numbers of the world.
fn part_pitch(count: u64) -> f32 {
  let drawn = (mix64(count ^ PITCH_SALT) >> 40) as f32;
  let share = drawn / (1_u32 << 24) as f32;
  LOWEST_PITCH + (1.0 - LOWEST_PITCH) * share
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::menu_tests::{
    put, route_events, scratch, session_in, AT,
  };
  use super::*;
  use haiku_content::{BlockKind, CopperStage, RockKind, WoodType};
  use haiku_core::{BlockPos, Direction, EntityId};
  use haiku_items::{Container, Menu};
  use haiku_world::WorldEvent;

  /// The cell beside `AT`.
  const BESIDE: BlockPos = BlockPos::new(5, 64, 4);

  /// Shows `menu` as a use of the player does, and has the lid heard as the
  /// tick does.
  fn show(session: &mut Session, menu: Menu) {
    session.player.menu = Some(menu);
    session.hear_lid();
  }

  #[test]
  fn r612_a_chest_is_heard_once_when_it_opens_and_once_when_it_shuts() {
    let mut session = session_in(&scratch("lid"));
    put(&mut session, AT, BlockKind::Chest);
    show(&mut session, Menu::chest(vec![AT]));
    let lid = (MovingPart::Chest, block_centre(AT));
    assert_eq!(session.lid, Some(lid), "at the chest, not at the player");
    assert_eq!(session.sound_count, 1, "it opens");
    session.hear_lid();
    assert_eq!(session.sound_count, 1, "it stays open");
    session.close_menu();
    assert_eq!(session.lid, None);
    assert_eq!(session.sound_count, 2, "it shuts");
    session.close_menu();
    session.hear_lid();
    assert_eq!(session.sound_count, 2, "and is shut");
  }

  #[test]
  fn r612_a_double_chest_is_one_sound_between_its_halves() {
    let mut session = session_in(&scratch("lids"));
    let kind = BlockKind::CopperChest(CopperStage::Oxidized);
    put(&mut session, AT, kind);
    put(&mut session, BESIDE, kind);
    show(&mut session, Menu::chest(vec![AT, BESIDE]));
    let middle = Vec3::new(5.0, 64.5, 4.5);
    let lid = (MovingPart::OxidizedCopperChest, middle);
    assert_eq!(session.lid, Some(lid));
    assert_eq!(session.sound_count, 1);
  }

  #[test]
  fn r612_a_container_that_goes_is_heard_to_shut() {
    let mut session = session_in(&scratch("lid_gone"));
    put(&mut session, AT, BlockKind::ShulkerBox);
    show(&mut session, Menu::shulker_box(AT));
    assert_eq!(session.sound_count, 1);
    put(&mut session, AT, BlockKind::Air);
    route_events(&mut session);
    assert!(session.player.menu.is_none(), "the screen closes");
    assert_eq!(session.sound_count, 2, "the lid of the box that was there");
  }

  #[test]
  fn r612_one_container_after_the_other_shuts_and_opens() {
    let mut session = session_in(&scratch("lid_next"));
    put(&mut session, AT, BlockKind::Chest);
    put(&mut session, BESIDE, BlockKind::Barrel);
    show(&mut session, Menu::chest(vec![AT]));
    show(&mut session, Menu::barrel(BESIDE));
    let lid = (MovingPart::Barrel, block_centre(BESIDE));
    assert_eq!(session.lid, Some(lid));
    assert_eq!(session.sound_count, 3, "opened, shut, and opened");
  }

  #[test]
  fn r612_a_screen_without_a_lid_is_silent() {
    let mut session = session_in(&scratch("no_lid"));
    put(&mut session, AT, BlockKind::Hopper);
    let boat = Menu::boat_chest(EntityId(9), Container::new(27));
    for menu in [
      Menu::inventory(),
      Menu::creative(),
      Menu::crafting_table(),
      Menu::hopper(AT),
      boat,
    ] {
      show(&mut session, menu);
      session.close_menu();
    }
    assert_eq!(session.sound_count, 0);
    // A chest whose screen was refused in the tick of the use did not open.
    put(&mut session, AT, BlockKind::ProvisionChest);
    session.player.menu = Some(Menu::provisions(AT));
    session.player.menu = None;
    session.hear_lid();
    assert_eq!(session.sound_count, 0);
  }

  #[test]
  fn r612_what_the_world_moves_is_heard_at_the_end_of_the_tick() {
    let mut session = session_in(&scratch("parts"));
    let floor = AT.offset(Direction::Down);
    put(&mut session, floor, BlockKind::Rock(RockKind::Stone));
    put(&mut session, AT, BlockKind::Lever);
    put(&mut session, BESIDE, BlockKind::WoodTrapdoor(WoodType::Cherry));
    assert!(session.world.use_switch(AT), "the lever takes the use");
    route_events(&mut session);
    let told = [
      (MovingPart::Lever, true, block_centre(AT)),
      (MovingPart::CherryTrapdoor, true, block_centre(BESIDE)),
    ];
    assert_eq!(session.moved_parts, told, "the lever opens the trapdoor");
    session.hear_parts();
    assert_eq!(session.sound_count, 2);
    session.hear_parts();
    assert_eq!(session.sound_count, 2, "each is heard once");
  }

  #[test]
  fn r612_of_a_machine_the_nearest_are_heard_and_none_out_of_reach() {
    let mut session = session_in(&scratch("machine"));
    let random = session.rng.clone();
    let ear = session.player.eye_pos();
    let at = |blocks: f64| ear + Vec3::new(blocks, 0.0, 0.0);
    let tell = |session: &mut Session, blocks: f64| {
      let (at, kind) = (at(blocks), BlockKind::StonePressurePlate);
      let event = WorldEvent::PartMoved { at, kind, on: true };
      session.route_world_event(event, &[]);
    };
    for blocks in [9.0, 3.0, 16.0, 5.0, 40.0, 1.0, 7.0, 2.0] {
      tell(&mut session, blocks);
    }
    let heard = session.nearest_parts(session.moved_parts.clone());
    let places: Vec<Vec3> = heard.iter().map(|(_, _, at)| *at).collect();
    assert_eq!(places, [1.0, 2.0, 3.0, 5.0].map(at));
    session.hear_parts();
    assert_eq!(session.sound_count, 4);
    // The far ones alone are not heard, and nothing is kept for later.
    tell(&mut session, 16.0);
    tell(&mut session, 40.0);
    session.hear_parts();
    assert_eq!(session.sound_count, 4);
    assert!(session.moved_parts.is_empty());
    assert_eq!(session.rng, random, "no random number was drawn");
  }

  #[test]
  fn r612_the_pitch_varies_a_little_from_sound_to_sound() {
    let pitches: Vec<f32> = (1..=200).map(part_pitch).collect();
    assert!(pitches.iter().all(|p| (LOWEST_PITCH..=1.0).contains(p)));
    assert!(pitches.iter().any(|p| *p < 0.91), "some are low");
    assert!(pitches.iter().any(|p| *p > 0.99), "some are as recorded");
  }
}
