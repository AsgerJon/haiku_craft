//! The books of the End ship and of the house at her harbour in the
//! session: what the generated lecterns hold, and the book that is open
//! (the End ship design, 7.6, 14, 17.3 and 18; R601).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{Sound, VoicePlace};
use haiku_core::BlockPos;
use haiku_items::{BlockEntity, BookId, Lectern};
use haiku_world::{ChestLoot, ShipStock};

use super::{block_centre, Session};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

/// The lectern that generation placed with the stock `loot` (the End ship
/// design, 14): its book, and whether it is fixed there.
///
/// # Panics
///
/// When `loot` is no stock of a lectern.
pub(super) fn stand_of(loot: ChestLoot) -> Lectern {
  let (book, fixed) = match loot {
    ChestLoot::Ship(ShipStock::ShipBook) => {
      (Some(BookId::ToSteerHer), false)
    }
    ChestLoot::Ship(ShipStock::HousePoem) => {
      (Some(BookId::HarbourLight), true)
    }
    ChestLoot::Ship(ShipStock::HouseBathBook) => {
      (Some(BookId::WarmWater), true)
    }
    ChestLoot::Ship(ShipStock::HouseBare) => (None, false),
    // The compiler does not ask for this one: without it the game ends when
    // the house of the dream is made (R616).
    ChestLoot::Ship(ShipStock::AetherBook) => {
      (Some(BookId::TheAether), true)
    }
    // The town at the harbour, and the towers of the dragon (R642).
    ChestLoot::Ship(ShipStock::HarbourLog) => {
      (Some(BookId::HarbourLog), true)
    }
    ChestLoot::Ship(ShipStock::Tally) => (Some(BookId::TheTally), true),
    ChestLoot::Ship(ShipStock::HouseRule) => {
      (Some(BookId::HouseRule), true)
    }
    other => panic!("{other:?} is no stock of a lectern"),
  };
  Lectern { book, fixed }
}

impl Session {
  /// Opens `book` to be read, out of the hand or on the lectern at
  /// `lectern`. The game shows its pages while `reading` holds it.
  pub(super) fn open_book(
    &mut self,
    book: BookId,
    lectern: Option<BlockPos>,
  ) {
    self.reading = Some((book, lectern));
    self.hear_page();
  }

  /// The ship's book was laid on the lectern at `lectern`, which is heard
  /// with a chime (the End ship design, 17.3).
  pub(super) fn book_laid(&mut self, lectern: BlockPos) {
    let at = VoicePlace::At(block_centre(lectern));
    self.play_sound(Sound::BookPut, at);
    self.play_sound(Sound::Chime, at);
  }

  /// Plays the turn of a page of the open book, at its lectern or in the
  /// hands. Without an open book nothing is heard.
  pub(crate) fn hear_page(&mut self) {
    let Some((_, lectern)) = self.reading else {
      return;
    };
    let place = lectern.map_or(VoicePlace::Own(0.0), |at| {
      VoicePlace::At(block_centre(at))
    });
    self.play_sound(Sound::PageTurn, place);
  }

  /// Whether the open book lies on a lectern that lets it go.
  pub(crate) fn may_take_book(&self) -> bool {
    let Some((_, Some(at))) = self.reading else {
      return false;
    };
    match self.block_entities.get(at) {
      Some(BlockEntity::Lectern(stand)) => stand.loose_book().is_some(),
      _ => false,
    }
  }

  /// Takes the open book off its lectern into the inventory, and closes
  /// it. Returns whether it did: with no room for it the book stays where
  /// it is, and open.
  pub(crate) fn take_book(&mut self) -> bool {
    let Some((_, Some(at))) = self.reading else {
      return false;
    };
    let c = self.world.content();
    let taken = match self.block_entities.get_mut(at) {
      Some(BlockEntity::Lectern(stand)) => {
        stand.give(&mut self.player.inventory, c)
      }
      _ => false,
    };
    if taken {
      self.reading = None;
    }
    taken
  }

  /// Closes the open book when the player is dead, or when the book no
  /// longer lies on its lectern, which may be gone. The session asks once a
  /// tick. `player_died` closes it too, for a player who is alive again by
  /// then.
  pub(super) fn watch_book(&mut self) {
    let Some((book, lectern)) = self.reading else {
      return;
    };
    let lies = lectern.is_none_or(|at| match self.block_entities.get(at) {
      Some(BlockEntity::Lectern(stand)) => stand.book == Some(book),
      _ => false,
    });
    if !lies || self.player.dead {
      self.reading = None;
    }
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::super::filled_entity;
  use super::super::menu_tests::{
    carried, dropped, game_in, kill, put, scratch, session_in, stack,
    tick_player, world_of, AT, CENTRE,
  };
  use super::*;
  use crate::game::Game;
  use crate::input_event::InputEvent;
  use crate::key::Key;
  use crate::screen::Screen;
  use crate::ui_prim::UiPrim;
  use haiku_content::{BlockKind, Content, ItemKind, RockKind};
  use haiku_core::DimensionId;
  use haiku_items::{BookText, Hand, PlayerInventory};
  use haiku_world::ChunkStatus;

  /// The cell under the feet of the player of `game_in`.
  const UNDER: BlockPos = BlockPos::new(8, 63, 8);

  /// The stand with the ship's book, as in the master's cabin.
  const CABIN: Lectern = Lectern {
    book: Some(BookId::ToSteerHer),
    fixed: false,
  };

  /// Puts a lectern block at `at` that holds `stand`.
  fn put_stand(session: &mut Session, at: BlockPos, stand: Lectern) {
    put(session, at, BlockKind::Lectern);
    let entity = BlockEntity::Lectern(stand);
    session.block_entities.insert(at, entity);
  }

  /// What the lectern at `at` holds, or `None` without an entity.
  fn stand_at(session: &Session, at: BlockPos) -> Option<Lectern> {
    match session.block_entities.get(at) {
      Some(BlockEntity::Lectern(stand)) => Some(*stand),
      _ => None,
    }
  }

  /// A game as of `game_in` whose books all have the same three pages, and
  /// whose player looks straight down.
  fn reader(tag: &str) -> Game {
    let mut game = game_in(tag);
    let text = "A Book\n---\none\n---\ntwo\n---\nthree\n";
    let text = BookText::parse(text).expect("the text fits");
    let books = BookId::ALL.map(|book| (book, text.clone()));
    game.set_book_texts(books.into());
    game.set_look(0.0, 90.0);
    game
  }

  /// A game whose player reads the book of the stand under him with a full
  /// bag, and has just asked for the book in vain.
  fn refused(tag: &str) -> Game {
    let mut game = reader(tag);
    let session = world_of(&mut game);
    put_stand(session, UNDER, CABIN);
    for slot in 0..PlayerInventory::MAIN.end {
      *session.player.inventory.slot_mut(slot) =
        Some(stack(ItemKind::Bone, 64));
    }
    use_once(&mut game);
    click_button(&mut game, "Take the book");
    assert!(game.notice.is_some(), "it tells why");
    game
  }

  /// Presses and releases `key`.
  fn tap(game: &mut Game, key: Key) {
    let down = InputEvent::KeyDown { key, repeat: false };
    game.handle_input(down).expect("the key goes down");
    game.handle_input(InputEvent::KeyUp(key)).expect("it goes up");
  }

  /// Holds the use button for one tick.
  fn use_once(game: &mut Game) {
    let key = Key::MouseRight;
    let down = InputEvent::KeyDown { key, repeat: false };
    game.handle_input(down).expect("the button goes down");
    game.tick().expect("the game ticks");
    game.handle_input(InputEvent::KeyUp(key)).expect("it goes up");
  }

  /// The labels of the buttons of the screen on top, and where to click
  /// each.
  fn buttons(game: &Game) -> Vec<(String, (i32, i32))> {
    let (w, h) = game.canvas();
    let prims = game.ui_frame(w, h).prims;
    let button = |prim: UiPrim| match prim {
      UiPrim::Button { rect, label, .. } => {
        Some((label, (rect.x + rect.w / 2, rect.y + rect.h / 2)))
      }
      _ => None,
    };
    prims.into_iter().filter_map(button).collect()
  }

  /// Whether the screen on top has a button `wanted`.
  fn has_button(game: &Game, wanted: &str) -> bool {
    buttons(game).iter().any(|(label, _)| label == wanted)
  }

  /// Clicks the button `wanted` of the screen on top.
  fn click_button(game: &mut Game, wanted: &str) {
    let (_, (x, y)) = buttons(game)
      .into_iter()
      .find(|(label, _)| label == wanted)
      .expect("the screen has that button");
    let at = InputEvent::Cursor {
      x: f64::from(x),
      y: f64::from(y),
    };
    game.handle_input(at).expect("the cursor moves");
    tap(game, Key::MouseLeft);
  }

  /// The reading screen of the ship's book at `page`.
  fn shown(page: usize, lectern: Option<BlockPos>) -> Vec<Screen> {
    let book = BookId::ToSteerHer;
    vec![Screen::Book {
      book,
      page,
      lectern,
    }]
  }

  #[test]
  fn r601_the_four_stocks_of_a_lectern_are_its_book() {
    let c = Content::get();
    let stand = |book, fixed| Lectern { book, fixed };
    for (stock, wanted) in [
      (ShipStock::ShipBook, stand(Some(BookId::ToSteerHer), false)),
      (ShipStock::HousePoem, stand(Some(BookId::HarbourLight), true)),
      (ShipStock::HouseBathBook, stand(Some(BookId::WarmWater), true)),
      (ShipStock::HouseBare, stand(None, false)),
      // R616: and the fifth, in the house of the dream.
      (ShipStock::AetherBook, stand(Some(BookId::TheAether), true)),
      // R642: and those of the harbour town and of the towers.
      (ShipStock::HarbourLog, stand(Some(BookId::HarbourLog), true)),
      (ShipStock::Tally, stand(Some(BookId::TheTally), true)),
      (ShipStock::HouseRule, stand(Some(BookId::HouseRule), true)),
    ] {
      let loot = ChestLoot::Ship(stock);
      let kind = BlockKind::Lectern;
      let made = filled_entity(loot, 7, AT, kind, c, true);
      assert_eq!(made, BlockEntity::Lectern(wanted), "{stock:?}");
    }
  }

  #[test]
  #[should_panic(expected = "is no stock of a lectern")]
  fn r601_a_lectern_with_the_stock_of_a_chest_stops_the_game() {
    stand_of(ChestLoot::Ship(ShipStock::HouseFood));
  }

  #[test]
  fn r601_a_lectern_that_generation_placed_has_its_book() {
    let mut session = session_in(&scratch("stand_stock"));
    put(&mut session, AT, BlockKind::Lectern);
    let mut region = session
      .world
      .take_region(CENTRE)
      .expect("the nine chunks are loaded");
    region.push_pending_chest(AT, ChestLoot::Ship(ShipStock::ShipBook));
    session.keep_decorated(region);
    assert_eq!(stand_at(&session, AT), Some(CABIN));
  }

  #[test]
  fn r601_the_book_in_the_hand_opens_its_screen_and_two_keys_close_it() {
    let mut game = reader("read_hand");
    let book = Some(stack(ItemKind::ShipBook, 1));
    *world_of(&mut game).player.inventory.hand_mut(Hand::Main) =
      book.clone();
    for key in [Key::Escape, Key::E] {
      use_once(&mut game);
      assert_eq!(game.screens, shown(0, None), "the first page");
      assert!(!has_button(&game, "Take the book"));
      game.tick().expect("the game ticks");
      assert_eq!(game.screens, shown(0, None), "it stays open");
      tap(&mut game, key);
      assert!(game.screens.is_empty(), "{key:?} closes it");
      game.tick().expect("the game ticks");
      assert!(game.screens.is_empty(), "and it stays closed");
    }
    let held = world_of(&mut game).player.inventory.hand(Hand::Main);
    assert_eq!(held, book.as_ref());
  }

  #[test]
  fn r601_the_pages_turn_by_keys_and_by_buttons_and_are_heard() {
    let mut game = reader("read_pages");
    *world_of(&mut game).player.inventory.hand_mut(Hand::Main) =
      Some(stack(ItemKind::ShipBook, 1));
    use_once(&mut game);
    let mut heard = world_of(&mut game).sound_count;
    for (key, page) in [
      (Key::PageUp, 0),
      (Key::PageDown, 1),
      (Key::Right, 2),
      (Key::PageDown, 2),
      (Key::Left, 1),
      (Key::PageUp, 0),
    ] {
      let before = game.screens.clone();
      tap(&mut game, key);
      assert_eq!(game.screens, shown(page, None), "{key:?}");
      heard += u64::from(game.screens != before);
      let count = world_of(&mut game).sound_count;
      assert_eq!(count, heard, "a page that turns is heard: {key:?}");
    }
    click_button(&mut game, ">");
    assert_eq!(game.screens, shown(1, None));
    click_button(&mut game, "<");
    assert_eq!(game.screens, shown(0, None));
    click_button(&mut game, "Done");
    assert!(game.screens.is_empty());
    assert_eq!(world_of(&mut game).reading, None);
  }

  #[test]
  fn r601_a_book_is_taken_off_its_stand_and_laid_back() {
    let mut game = reader("read_stand");
    put_stand(world_of(&mut game), UNDER, CABIN);
    use_once(&mut game);
    assert_eq!(game.screens, shown(0, Some(UNDER)));
    click_button(&mut game, "Take the book");
    assert!(game.screens.is_empty(), "the screen closes");
    let session = world_of(&mut game);
    assert_eq!(stand_at(session, UNDER), Some(Lectern::default()));
    let bag = &session.player.inventory;
    assert_eq!(carried(bag, ItemKind::ShipBook), 1);
    // It lies in the hand now, and the bare stand takes it.
    let before = session.sound_count;
    use_once(&mut game);
    assert!(game.screens.is_empty(), "laying it opens nothing");
    let session = world_of(&mut game);
    assert_eq!(session.sound_count, before + 2, "BookPut and Chime");
    assert_eq!(stand_at(session, UNDER), Some(CABIN));
    let bag = &session.player.inventory;
    assert_eq!(carried(bag, ItemKind::ShipBook), 0);
  }

  #[test]
  fn r601_a_book_without_room_stays_on_its_stand_and_the_screen_says_so() {
    let mut game = refused("read_full");
    assert_eq!(game.screens, shown(0, Some(UNDER)), "it stays open");
    let session = world_of(&mut game);
    assert_eq!(stand_at(session, UNDER), Some(CABIN));
    assert!(dropped(session).is_empty());
    tap(&mut game, Key::Escape);
    assert_eq!(game.notice, None, "no other screen shows it");
  }

  #[test]
  fn r601_the_notice_of_the_reading_screen_goes_however_it_closes() {
    // The player dies, his stand goes, or a portal takes him away.
    let ends: [(&str, fn(&mut Session)); 3] = [
      ("read_full_dead", kill),
      ("read_full_gone", |s| put(s, UNDER, BlockKind::Air)),
      ("read_full_trip", |s| {
        put(s, BlockPos::new(8, 64, 8), BlockKind::EndPortal);
      }),
    ];
    for (tag, end) in ends {
      let mut game = refused(tag);
      end(world_of(&mut game));
      game.tick().expect("the game ticks");
      let open = game
        .screens
        .iter()
        .any(|s| matches!(s, Screen::Book { .. }));
      assert!(!open, "{tag}: {:?}", game.screens);
      assert_eq!(game.notice, None, "{tag}: no other screen shows it");
      let away = world_of(&mut game).travels() > 0;
      assert_eq!(away, tag == "read_full_trip", "{tag}");
    }
  }

  #[test]
  fn r601_a_fixed_book_is_read_and_not_taken() {
    let mut game = reader("read_fixed");
    let poem = Lectern {
      book: Some(BookId::HarbourLight),
      fixed: true,
    };
    put_stand(world_of(&mut game), UNDER, poem);
    use_once(&mut game);
    let open = Screen::Book {
      book: BookId::HarbourLight,
      page: 0,
      lectern: Some(UNDER),
    };
    assert_eq!(game.screens, [open]);
    assert!(!has_button(&game, "Take the book"));
    let session = world_of(&mut game);
    assert!(!session.take_book());
    assert_eq!(stand_at(session, UNDER), Some(poem));
  }

  #[test]
  fn r601_a_stand_that_goes_or_a_death_closes_the_book() {
    let mut game = reader("read_gone");
    put_stand(world_of(&mut game), UNDER, CABIN);
    use_once(&mut game);
    put(world_of(&mut game), UNDER, BlockKind::Air);
    game.tick().expect("the game ticks");
    assert!(game.screens.is_empty(), "{:?}", game.screens);
    let session = world_of(&mut game);
    assert_eq!(stand_at(session, UNDER), None);
    session.open_book(BookId::ToSteerHer, None);
    game.tick().expect("the game ticks");
    assert_eq!(game.screens, shown(0, None));
    kill(world_of(&mut game));
    game.tick().expect("the game ticks");
    let only_death =
      matches!(game.screens.as_slice(), [Screen::Death { .. }]);
    assert!(only_death, "{:?}", game.screens);
  }

  #[test]
  fn r601_a_death_with_an_immediate_respawn_closes_the_book() {
    // The respawn reads the nine chunks round the world spawn, (0, 64, 0),
    // and needs a floor there.
    let mut session = session_in(&scratch("read_respawn"));
    let floor = BlockPos::new(0, 63, 0);
    put(&mut session, floor, BlockKind::Rock(RockKind::Stone));
    for pos in session.world.chunk_positions() {
      let chunk = session.world.chunk_mut(pos).expect("a listed chunk");
      chunk.status = ChunkStatus::Full;
    }
    session.world.rules.immediate_respawn = true;
    session.open_book(BookId::ToSteerHer, None);
    kill(&mut session);
    tick_player(&mut session);
    assert!(!session.player.dead, "he lives again in the same tick");
    session.watch_book();
    assert_eq!(session.reading, None, "the book closed with the death");
  }

  #[test]
  fn r601_a_change_of_dimension_closes_the_book_in_the_hand() {
    let mut session = session_in(&scratch("read_travel"));
    session.open_book(BookId::ToSteerHer, None);
    session.watch_book();
    assert!(session.reading.is_some(), "nothing closes it");
    session
      .switch_dimension(DimensionId::Nether)
      .expect("the dimension changes");
    assert_eq!(session.reading, None);
  }
}
