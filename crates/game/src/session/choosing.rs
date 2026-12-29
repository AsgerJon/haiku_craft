//! The choice in the bath of the dream: where he wakes
//! (docs/aether_design.md, 8.4 and 11; R620).
//!
//! `tick_bath` begins it in the full white. The game shows its screen while
//! `is_choosing` says so, and ends it with `wake_at` or `dream_on`. The
//! world goes on meanwhile, and he is held where he stands in the water.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;
use haiku_content::BlockKind;
use haiku_core::{BlockPos, Direction};

use super::Session;
use crate::wake_card::WakeCard;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The dreams in which one whose file comes from an older version is told
/// why his other beds are missing (APPROX, R620).
const TOLD_OF_OLD_BEDS: u32 = 5;

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Session {
  /// Lets him choose where he wakes. The picture is white by now, and the
  /// screen opens out of it.
  pub(super) fn begin_choosing(&mut self) {
    self.choosing = true;
  }

  /// Ends the choice, for one who has chosen or who leaves the dream in
  /// another way.
  pub(super) fn stop_choosing(&mut self) {
    self.choosing = false;
  }

  /// Whether he chooses now where he wakes: he has not chosen yet, is alive
  /// and stands in the water, and no trip has begun.
  pub fn is_choosing(&self) -> bool {
    let stays = !self.is_away() && !self.player.dead;
    self.choosing && stays && self.is_over_water()
  }

  /// Whether his trip into the dream or home begins in the next tick, or as
  /// soon as the disk has taken the world (R704). The screen of the bath
  /// stays in its full white for it, and no HUD lies on the colour. One who
  /// is dead by then makes none.
  pub(crate) fn sets_out(&self) -> bool {
    self.dream_trip.is_some() && !self.player.dead
  }

  /// He does not wake yet: the choice ends, and the bath rests until he has
  /// left the water or has stood in it for a while. Nothing happens to one
  /// who does not choose.
  pub fn dream_on(&mut self) {
    if self.choosing {
      self.stop_choosing();
      self.rest_bath();
    }
  }

  /// What the screen shows of each place where he can wake, in the order of
  /// `wake_points`. No two say the same, and there is always one.
  pub(crate) fn wake_cards(&self) -> Vec<WakeCard> {
    let c = self.world.content();
    let (spawn, today) = (self.world.spawn, self.world.clock.day());
    let points = self.wake_points();
    let mut cards: Vec<WakeCard> = points
      .iter()
      .map(|point| {
        let map = self.land_map(point.at);
        let state = self.point_state(point);
        WakeCard::of(point, map, state, spawn, today, c)
      })
      .collect();
    WakeCard::set_apart(&mut cards, &points, spawn, today);
    cards
  }

  /// Whether he is told that beds which he slept in long ago are not shown:
  /// his file comes from a version that knew the last one only, and he has
  /// not dreamt often yet.
  pub(crate) fn misses_old_beds(&self) -> bool {
    self.player.homes.older && self.level.dream.dreams <= TOLD_OF_OLD_BEDS
  }

  /// Plays `sound` for what he does on the screen. It is heard as his own.
  pub(crate) fn hear_choice(&mut self, sound: Sound) {
    self.play_sound(sound, self.at_his_feet());
  }

  /// Whether his feet are in water or right over it. He is held where he is
  /// from the tick after the opening on, so a hop in between closes nothing.
  fn is_over_water(&self) -> bool {
    let blocks = &self.world.content().blocks;
    let feet = BlockPos::containing(self.player.body.pos);
    [feet, feet.offset(Direction::Down)].into_iter().any(|at| {
      let state = self.world.block(at);
      state.is_some_and(|s| blocks.kind_of(s) == BlockKind::Water)
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::menu_tests::{game_in, kill, put, world_of};
  use super::super::wake_fixture::{
    bathe, bathe_until_open, bather, bed, from_older_file, step_out,
    trip_home, wait,
  };
  use super::*;
  use crate::game::Game;
  use crate::input_event::InputEvent;
  use crate::key::Key;
  use crate::screen::Screen;
  use crate::ui_prim::UiPrim;
  use crate::ui_rect::UiRect;
  use crate::wake_at::WakeAt;
  use haiku_content::RockKind;
  use haiku_core::{DimensionId, Vec3};
  use std::collections::HashSet;

  /// A game whose player stands in water one block wide, for whole ticks. It
  /// lies in the Overworld, since no land of the dream is made for a test.
  fn in_a_basin(tag: &str) -> Game {
    let mut game = game_in(tag);
    let session = world_of(&mut game);
    let stone = BlockKind::Rock(RockKind::Stone);
    put(session, BlockPos::new(8, 63, 8), stone);
    put(session, BlockPos::new(8, 64, 8), BlockKind::Water);
    game
  }

  #[test]
  fn r620_the_screen_opens_in_the_full_white_and_not_again_at_once() {
    let mut game = bather("wake_again", 1, 1);
    assert_eq!(bathe_until_open(&mut game), 60, "the first dream is slow");
    // The world goes on, and it stays open.
    bathe(&mut game, 200);
    assert!(game.dream_sky().is_some());
    world_of(&mut game).dream_on();
    for tick in 1..=100 {
      bathe(&mut game, 1);
      assert!(game.screens.is_empty(), "tick {tick}");
    }
    let opens = bathe_until_open(&mut game);
    assert!(opens > 20, "it begins anew: {opens}");
    // One who has stepped out need not wait for that.
    world_of(&mut game).dream_on();
    step_out(&mut game);
    let opens = bathe_until_open(&mut game);
    assert!((20..=60).contains(&opens), "{opens}");
    assert_eq!(trip_home(&game), None, "nobody was woken");
  }

  #[test]
  fn r620_out_of_the_water_dead_or_away_he_does_not_choose() {
    let ends: [(&str, fn(&mut Session)); 3] = [
      // Nothing but a command kills in the dream.
      ("wake_dead", |s| s.player.dead = true),
      ("wake_away", |s| {
        s.switch_dimension(DimensionId::Overworld)
          .expect("the land opens");
      }),
      ("wake_chosen", |s| s.wake_at(WakeAt::WorldSpawn)),
    ];
    for (tag, end) in ends {
      let mut game = bather(tag, 1, 1);
      bathe_until_open(&mut game);
      end(world_of(&mut game));
      assert!(!world_of(&mut game).is_choosing(), "{tag}");
      game.sync_wake();
      assert!(game.screens.is_empty(), "{tag}: {:?}", game.screens);
    }
    let mut game = bather("wake_out", 1, 1);
    bathe_until_open(&mut game);
    step_out(&mut game);
    assert!(game.screens.is_empty(), "he has left the water");
    // Back in it the white has to come first.
    bathe(&mut game, 1);
    assert!(game.screens.is_empty());
    assert_eq!(trip_home(&game), None);
  }

  #[test]
  fn r620_a_hop_does_not_close_the_screen() {
    let mut game = bather("wake_hop", 1, 1);
    bathe_until_open(&mut game);
    let session = world_of(&mut game);
    session.player.body.pos.y += 1.0;
    assert!(session.is_choosing(), "the water is under his feet");
    session.player.body.pos.y += 1.0;
    assert!(!session.is_choosing());
  }

  #[test]
  fn r620_a_whole_tick_shows_the_screen_and_a_death_takes_it_away() {
    let mut game = in_a_basin("wake_tick");
    game.tick().expect("the game ticks");
    assert!(game.screens.is_empty() && game.world_in_view());
    world_of(&mut game).begin_choosing();
    game.tick().expect("the game ticks");
    let open = matches!(game.screens.as_slice(), [Screen::Wake(_)]);
    assert!(open, "{:?}", game.screens);
    assert!(!game.world_in_view(), "no picture of a world is taken of it");
    let paused = world_of(&mut game).paused;
    assert!(!paused && !game.mouse_grabbed(), "the world goes on");
    kill(world_of(&mut game));
    game.tick().expect("the game ticks");
    let only_death =
      matches!(game.screens.as_slice(), [Screen::Death { .. }]);
    assert!(only_death, "{:?}", game.screens);
  }

  #[test]
  fn r620_the_screen_opens_over_no_other_one() {
    let loading = Screen::Loading {
      status: String::new(),
      progress: 0.0,
      over: None,
    };
    for (tag, other) in
      [("wake_types", Screen::Chat), ("wake_loads", loading)]
    {
      let mut game = in_a_basin(tag);
      // The loading screen is there until the land is drawn.
      game.set_terrain_built(false);
      let types = other == Screen::Chat;
      game.screens.push(other);
      world_of(&mut game).begin_choosing();
      for _ in 0..3 {
        game.tick().expect("the game ticks");
      }
      let covered = matches!(
        game.screens.as_slice(),
        [Screen::Chat | Screen::Loading { .. }]
      );
      assert!(covered, "{tag}: {:?}", game.screens);
      assert!(world_of(&mut game).is_choosing(), "{tag}: it waits");
      // He closes the chat. The loading screen goes by itself.
      if types {
        game.screens.clear();
      }
      game.set_terrain_built(true);
      game.tick().expect("the game ticks");
      let open = matches!(game.screens.as_slice(), [Screen::Wake(_)]);
      assert!(open, "{tag}: {:?}", game.screens);
    }
  }

  #[test]
  fn r620_the_water_does_not_carry_him_off_while_he_chooses() {
    let mut game = in_a_basin("wake_pool");
    game.tick().expect("the game ticks");
    let session = world_of(&mut game);
    session.begin_choosing();
    let stood = session.player.body.pos;
    // As the pool does, which runs over one of its sides.
    session.player.body.velocity = Vec3::new(-0.2, 0.0, 0.0);
    for _ in 0..3 {
      game.tick().expect("the game ticks");
    }
    assert_eq!(world_of(&mut game).player.body.pos, stood);
    assert!(game.dream_sky().is_some());
    world_of(&mut game).dream_on();
    game.tick().expect("the game ticks");
    let now = world_of(&mut game).player.body.pos;
    assert!(now.x < stood.x - 0.1, "he is let go: {now:?}");
  }

  #[test]
  fn r620_the_white_stays_until_the_trip_begins_or_is_refused() {
    let mut game = bather("wake_white", 1, 2);
    bathe_until_open(&mut game);
    wait(&mut game, 2.0);
    let enter = InputEvent::KeyDown {
      key: Key::Enter,
      repeat: false,
    };
    game.handle_input(enter).expect("the event is handled");
    wait(&mut game, 0.6);
    bathe(&mut game, 1);
    assert_eq!(trip_home(&game), Some(bed(0)));
    let (width, height) = game.canvas();
    let white = UiPrim::Fill {
      rect: UiRect::new(0, 0, width, height),
      argb: 0xFFFF_FFFF,
    };
    let frame = game.ui_frame(width, height);
    assert_eq!(frame.prims.last(), Some(&white), "and no HUD on it");
    // The disk refuses, and the trip is dropped (the design, 8.5, 2).
    world_of(&mut game).dream_trip = None;
    bathe(&mut game, 1);
    assert!(game.screens.is_empty(), "he stands in the water");
    assert_eq!(trip_home(&game), None, "it is not asked for again");
  }

  #[test]
  fn r620_every_place_has_its_card_and_each_says_something_else() {
    let mut game = bather("wake_cards", 5, 2);
    let session = world_of(&mut game);
    let cards = session.wake_cards();
    let places: Vec<WakeAt> = cards.iter().map(|card| card.at).collect();
    let mut want: Vec<WakeAt> = (0..5).map(bed).collect();
    want.push(WakeAt::WorldSpawn);
    assert_eq!(places, want);
    assert_eq!(cards[0].line, "your bed");
    assert_eq!(cards[5].name, "Where you began");
    let said: HashSet<(&str, &str)> = cards
      .iter()
      .map(|card| (card.name.as_str(), card.line.as_str()))
      .collect();
    assert_eq!(said.len(), 6);
    assert!(cards.iter().all(|card| card.open), "none is known to be gone");
  }

  #[test]
  fn r620_he_is_told_of_his_old_beds_in_the_first_five_dreams() {
    for (dreams, told) in [(1, true), (5, true), (6, false)] {
      let mut game = bather(&format!("wake_old_{dreams}"), 1, dreams);
      assert!(!world_of(&mut game).misses_old_beds(), "a new file");
      from_older_file(&mut game);
      assert_eq!(world_of(&mut game).misses_old_beds(), told, "{dreams}");
    }
  }
}
