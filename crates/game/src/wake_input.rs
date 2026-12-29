//! WakeInput: how the screen of the bath opens and closes, and the keys,
//! the clicks and the wheel on it (docs/aether_design.md, 11.3; R620).
//!
//! The session says when it is there (`Session::is_choosing`), and the game
//! holds what is picked and how far the field is scrolled. A click goes by
//! the cells of the field, so the larger picture of the picked island hides
//! none of its neighbours from it.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::Sound;

use crate::action::Action;
use crate::game::Game;
use crate::key::Key;
use crate::screen::Screen;
use crate::wake_card::WakeCard;
use crate::wake_field::WakeField;
use crate::wake_view::WakeView;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Game {
  /// The seconds that the sky of the dream has turned behind the screen of
  /// the bath, while that screen is on top; `None` otherwise. The window
  /// draws that sky then (`Renderer::draw_dream_sky`) and neither the world
  /// nor the HUD.
  pub fn dream_sky(&self) -> Option<f32> {
    match self.screens.last() {
      Some(Screen::Wake(view)) => Some(self.seconds() - view.opened),
      _ => None,
    }
  }

  /// Follows the session with the screen of the bath, once a tick: it opens
  /// when he begins to choose, and goes when he has left the water, has died
  /// or is taken away. When he has picked a place and the white is full, he
  /// wakes there, and the white stays until his trip has begun.
  ///
  /// It opens over no other screen. While he writes in the chat, looks into
  /// his bag, or waits behind the loading screen, the world stays white, and
  /// the screen comes in the tick in which the other one is gone.
  pub(crate) fn sync_wake(&mut self) {
    let now = self.seconds();
    let nothing_open = self.screens.is_empty();
    let wakes_at = self.wake_view().and_then(|view| view.wakes_at(now));
    let Some(session) = self.session.as_mut() else {
      return;
    };
    // Only once: a disk that refuses the trip is not asked again.
    let chosen = wakes_at.filter(|_| session.is_choosing());
    if let Some(at) = chosen {
      session.wake_at(at);
    }
    if session.is_choosing() {
      if nothing_open {
        self.open_wake(now);
      }
      return;
    }
    // He did not choose to go when the water or his life left him. The bath
    // rests then as well, and it does nothing after `wake_at`.
    session.dream_on();
    // The trip begins once the disk has taken the world (R704), and
    // `sync_travel` takes the screen away then. Until that the HUD would
    // stand on the white.
    let leaves = wakes_at.is_some() && session.sets_out();
    if !leaves {
      self.screens.retain(|s| !matches!(s, Screen::Wake(_)));
    }
  }

  /// Opens the screen of the bath at the second `now`. In the first dream
  /// nothing is picked, so that a click on an island to look at it does not
  /// end the dream. Later the first of his homes is.
  fn open_wake(&mut self, now: f32) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let first = session.is_first_dream();
    let picked = (!first).then(|| session.first_home());
    let (width, height) = self.framebuffer;
    let before = self.gui_scale(width, height);
    let view = WakeView::opened(now, first, picked);
    self.screens.push(Screen::Wake(view));
    // Only now the canvas is that of this screen. The pointer lies where the
    // last menu left it, and the window tells its place on the new canvas
    // after this tick (R589).
    let share = before as f32 / self.gui_scale(width, height) as f32;
    let there = |side: i32| (side as f32 * share).round() as i32;
    let (x, y) = self.cursor;
    if let Some(view) = self.wake_view_mut() {
      view.rests = picked.map(|_| (there(x), there(y)));
    }
    self.show_picked();
  }

  /// Brings the picked island into view without a glide, as the screen opens
  /// and when the canvas has changed. Nothing happens without the screen, or
  /// where nothing is picked.
  pub(crate) fn show_picked(&mut self) {
    if self.wake_view().is_none() {
      return;
    }
    let Some((cards, field)) = self.wake_field() else {
      return;
    };
    let Some(view) = self.wake_view_mut() else {
      return;
    };
    if let Some(index) = view.place_in(&cards) {
      view.begin_at(field.offset_showing(index, view.offset));
    }
  }

  /// Follows the pointer on the screen of the bath, wherever it goes.
  pub(crate) fn wake_pointer(&mut self) {
    let cursor = self.cursor;
    if let Some(view) = self.wake_view_mut() {
      view.follow_pointer(cursor);
    }
  }

  /// Handles a key or a button of the mouse on the screen of the bath:
  /// Escape and the inventory key let him dream on, the left button clicks,
  /// Enter and the space bar wake him at the picked place, and the arrows,
  /// Page Up, Page Down, Home and End pick another one.
  ///
  /// For a short time after the opening only Escape counts, and nothing does
  /// once he has chosen. A key that was held down before counts for nothing
  /// that ends the screen.
  pub(crate) fn wake_key(&mut self, key: Key, repeat: bool) {
    let now = self.seconds();
    let Some(view) = self.wake_view() else {
      return;
    };
    if key == Key::Escape {
      if !repeat && !view.is_leaving() {
        self.stay_in_dream();
      }
      return;
    }
    if !view.hears(now) {
      return;
    }
    let actions = self.bindings.actions_for(key);
    let closes = actions.contains(&Action::Inventory);
    match key {
      Key::MouseLeft if !repeat => self.wake_click(now),
      Key::Enter | Key::Space if !repeat => self.choose_picked(now),
      _ if closes && !repeat => self.stay_in_dream(),
      _ => self.pick_by_key(key, now),
    }
  }

  /// Handles a click at the cursor: one of the two buttons, the island that
  /// is picked, which wakes him, or another one, which is picked by it. A
  /// click on the sky does nothing.
  fn wake_click(&mut self, now: f32) {
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    let (x, y) = self.cursor;
    match frame.button_at(x, y) {
      Some(0) => return self.choose_picked(now),
      Some(_) => return self.stay_in_dream(),
      None => {}
    }
    let Some((cards, field)) = self.wake_field() else {
      return;
    };
    let Some(view) = self.wake_view() else {
      return;
    };
    let offset = view.offset_on(&field, now);
    let Some(index) = field.place_at(self.cursor, offset) else {
      return;
    };
    if view.place_in(&cards) == Some(index) {
      self.choose_picked(now);
    } else {
      self.pick_place(index, now);
    }
  }

  /// Scrolls the field by `steps` rows, up when they are positive. It stops
  /// at both ends. The pointer points then at what comes under it.
  pub(crate) fn wake_scroll(&mut self, steps: i32) {
    let now = self.seconds();
    let Some((_, field)) = self.wake_field() else {
      return;
    };
    if let Some(view) = self.wake_view_mut() {
      if view.hears(now) {
        let from = view.offset.min(field.last_offset());
        view.glide_to(field.offset_after(from, steps), now);
        view.rests = None;
      }
    }
  }

  /// Picks the place that `key` leads to from the picked one, if it is a key
  /// that does so. The pointer says nothing after it until it moves.
  fn pick_by_key(&mut self, key: Key, now: f32) {
    let Some((cards, field)) = self.wake_field() else {
      return;
    };
    let picked = self.wake_view().and_then(|view| view.place_in(&cards));
    if let Some(index) = field.place_after(picked, key) {
      self.pick_place(index, now);
      let cursor = self.cursor;
      if let Some(view) = self.wake_view_mut() {
        view.rests = Some(cursor);
      }
    }
  }

  /// Picks the place of the card `index`, which glides into view. Another
  /// one than before is heard.
  fn pick_place(&mut self, index: usize, now: f32) {
    let Some((cards, field)) = self.wake_field() else {
      return;
    };
    let Some(view) = self.wake_view_mut() else {
      return;
    };
    let other = view.pick(cards[index].at);
    view.glide_to(field.offset_showing(index, view.offset), now);
    if other {
      self.hear_choice(Sound::Chime);
    }
  }

  /// Has him wake at the picked place: the white comes back, and the tick
  /// that finds it full sends him home. Nothing happens where nothing is
  /// picked, and where nothing is left.
  fn choose_picked(&mut self, now: f32) {
    let Some((cards, _)) = self.wake_field() else {
      return;
    };
    let Some(view) = self.wake_view_mut() else {
      return;
    };
    let Some(index) = view.place_in(&cards) else {
      return;
    };
    if view.choose(&cards[index], now) {
      self.hear_choice(Sound::LightReturns);
    }
  }

  /// Closes the screen: he stands in the water of the bath and dreams on.
  fn stay_in_dream(&mut self) {
    self.hear_choice(Sound::BathSplash);
    if let Some(session) = self.session.as_mut() {
      session.dream_on();
    }
    self.sync_wake();
  }

  /// Plays `sound` for a choice on the screen of the bath.
  fn hear_choice(&mut self, sound: Sound) {
    if let Some(session) = self.session.as_mut() {
      session.hear_choice(sound);
    }
  }

  /// The cards of the screen of the bath and the field on which they lie on
  /// the canvas of now. `None` without a world.
  fn wake_field(&self) -> Option<(Vec<WakeCard>, WakeField)> {
    let cards = self.session.as_ref()?.wake_cards();
    let field = WakeField::of(self.canvas(), cards.len());
    Some((cards, field))
  }

  /// The state of the screen of the bath, wherever it is on the stack: the
  /// question whether to quit may lie over it.
  fn wake_view(&self) -> Option<&WakeView> {
    self.screens.iter().find_map(|screen| match screen {
      Screen::Wake(view) => Some(view),
      _ => None,
    })
  }

  /// The same, to change it.
  fn wake_view_mut(&mut self) -> Option<&mut WakeView> {
    self.screens.iter_mut().find_map(|screen| match screen {
      Screen::Wake(view) => Some(view),
      _ => None,
    })
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::input_event::InputEvent;
  use crate::session::wake_fixture::{
    bathe, bathe_until_open, bather, bed, heard, trip_home, wait,
  };
  use crate::ui_prim::UiPrim;
  use crate::wake_at::WakeAt;

  /// Hands `event` to the game.
  fn send(game: &mut Game, event: InputEvent) {
    game.handle_input(event).expect("the event is handled");
  }

  /// Presses and releases `key`.
  fn tap(game: &mut Game, key: Key) {
    send(game, InputEvent::KeyDown { key, repeat: false });
    send(game, InputEvent::KeyUp(key));
  }

  /// Moves the pointer to `(x, y)`, in canvas units as the window has them
  /// before the game rounds them.
  fn point(game: &mut Game, (x, y): (f64, f64)) {
    send(game, InputEvent::Cursor { x, y });
  }

  /// Clicks at `(x, y)`.
  fn click(game: &mut Game, (x, y): (i32, i32)) {
    point(game, (f64::from(x), f64::from(y)));
    tap(game, Key::MouseLeft);
  }

  /// The middle of the cell of the island `index`, as the field is scrolled
  /// now.
  fn middle(game: &Game, index: usize) -> (i32, i32) {
    let (_, field) = game.wake_field().expect("a world is open");
    let view = game.wake_view().expect("the screen is open");
    let offset = view.offset_on(&field, game.seconds());
    let cell = field.card(index, offset);
    (cell.x + cell.w / 2, cell.y + cell.h / 2)
  }

  /// A game with the screen of the bath open on the canvas of the owner, so
  /// long that everything counts, in his dream number `dreams` and with
  /// `beds` beds. The spawn of the world is one place more.
  fn chooser(tag: &str, beds: usize, dreams: u32) -> Game {
    chooser_pointing(tag, beds, dreams, (0.0, 0.0))
  }

  /// The same with the pointer at `(x, y)` of his window, in pixels, from
  /// before the opening on.
  fn chooser_pointing(
    tag: &str,
    beds: usize,
    dreams: u32,
    (x, y): (f64, f64),
  ) -> Game {
    let mut game = bather(tag, beds, dreams);
    game.settings.gui_scale = 1;
    resize(&mut game, 1920, 1080);
    // The canvas has a unit for each pixel until the screen opens, and one
    // for two of them then, of which the window tells the game.
    point(&mut game, (x, y));
    bathe_until_open(&mut game);
    assert_eq!(game.canvas(), (960, 540));
    point(&mut game, (x / 2.0, y / 2.0));
    wait(&mut game, 2.0);
    game
  }

  /// Makes the window `width` by `height` pixels large.
  fn resize(game: &mut Game, width: u32, height: u32) {
    send(game, InputEvent::Resized { width, height });
  }

  /// The top of each island, in the order in which they are drawn.
  fn tops(game: &Game) -> Vec<i32> {
    let (width, height) = game.canvas();
    let frame = game.ui_frame(width, height);
    let prims = frame.prims.iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::Island { card, .. } => Some(card.y),
        _ => None,
      })
      .collect()
  }

  /// The place that is picked.
  fn picked(game: &Game) -> Option<WakeAt> {
    game.wake_view().expect("the screen is open").picked
  }

  /// Where the field ends up once its glide is over.
  fn offset(game: &Game) -> i32 {
    game.wake_view().expect("the screen is open").offset
  }

  #[test]
  fn r620_in_the_first_dream_the_first_click_picks_and_the_second_wakes() {
    let mut game = chooser("wake_first", 3, 1);
    assert_eq!(picked(&game), None, "nothing is picked");
    // "Wake here" is pale, and Enter has nothing to choose.
    click(&mut game, (400, 530));
    tap(&mut game, Key::Enter);
    let before = heard(&game);
    let island = middle(&game, 1);
    click(&mut game, island);
    assert_eq!(picked(&game), Some(bed(1)));
    assert_eq!(heard(&game), before + 1, "a chime");
    // He looks at it for as long as he likes.
    wait(&mut game, 90.0);
    bathe(&mut game, 5);
    assert_eq!((picked(&game), trip_home(&game)), (Some(bed(1)), None));
    let island = middle(&game, 1);
    click(&mut game, island);
    assert_eq!(heard(&game), before + 2, "the light");
    wait(&mut game, 0.6);
    bathe(&mut game, 1);
    assert_eq!(trip_home(&game), Some(bed(1)));
    assert!(game.dream_sky().is_some(), "white until the trip begins");
  }

  #[test]
  fn r620_later_the_first_home_is_picked_and_every_way_leads_there() {
    let ways: [(&str, fn(&mut Game)); 4] = [
      ("wake_enter", |game| tap(game, Key::Enter)),
      ("wake_space", |game| tap(game, Key::Space)),
      ("wake_button", |game| click(game, (400, 530))),
      ("wake_island", |game| {
        let island = middle(game, 0);
        click(game, island);
      }),
    ];
    for (tag, way) in ways {
      let mut game = chooser(tag, 2, 2);
      assert_eq!(picked(&game), Some(bed(0)), "{tag}");
      way(&mut game);
      // The white comes back, and nothing stops it any more.
      tap(&mut game, Key::Escape);
      tap(&mut game, Key::Right);
      wait(&mut game, 0.6);
      bathe(&mut game, 1);
      assert_eq!(trip_home(&game), Some(bed(0)), "{tag}");
    }
  }

  #[test]
  fn r620_at_first_only_escape_counts() {
    let mut game = chooser("wake_deaf", 2, 2);
    // The pointer has been on its way before.
    point(&mut game, (20.0, 300.0));
    let view = game.wake_view_mut().expect("the screen is open");
    // It opens in a minute, so what is pressed now comes too early.
    view.opened += 60.0;
    let still = view.clone();
    let island = middle(&game, 1);
    click(&mut game, island);
    click(&mut game, (400, 530));
    click(&mut game, (500, 530));
    for key in [Key::Enter, Key::Space, Key::E, Key::Right, Key::End] {
      tap(&mut game, key);
    }
    send(&mut game, InputEvent::Wheel(-1.0));
    assert_eq!(game.wake_view(), Some(&still));
    tap(&mut game, Key::Escape);
    assert!(game.screens.is_empty());
    assert_eq!(trip_home(&game), None);
  }

  #[test]
  fn r620_three_ways_let_him_dream_on() {
    let ways: [(&str, fn(&mut Game)); 3] = [
      ("wake_escape", |game| tap(game, Key::Escape)),
      ("wake_inventory", |game| tap(game, Key::E)),
      ("wake_dream_on", |game| click(game, (500, 530))),
    ];
    for (tag, way) in ways {
      let mut game = chooser(tag, 1, 2);
      let before = heard(&game);
      way(&mut game);
      assert!(game.screens.is_empty(), "{tag}");
      assert_eq!(heard(&game), before + 1, "{tag}: the water");
      wait(&mut game, 5.0);
      bathe(&mut game, 5);
      assert!(game.screens.is_empty(), "{tag}: not again at once");
      assert_eq!(trip_home(&game), None, "{tag}");
    }
  }

  #[test]
  fn r620_a_key_that_is_held_down_ends_nothing() {
    let mut game = chooser("wake_held", 2, 2);
    for key in [Key::Escape, Key::Enter, Key::Space, Key::E, Key::MouseLeft]
    {
      send(&mut game, InputEvent::KeyDown { key, repeat: true });
    }
    wait(&mut game, 0.6);
    bathe(&mut game, 1);
    assert!(game.dream_sky().is_some(), "as Space from a leap into it");
    assert_eq!(trip_home(&game), None);
  }

  #[test]
  fn r620_a_click_beside_the_large_picked_island_picks_its_neighbour() {
    let mut game = chooser("wake_near", 11, 1);
    let island = middle(&game, 2);
    click(&mut game, island);
    assert_eq!(picked(&game), Some(bed(2)));
    // Its picture is drawn from x 303 on, over the cell of the one before.
    let frame = game.ui_frame(960, 540);
    let over = frame.prims.iter().any(|prim| {
      matches!(prim, UiPrim::Island { card, picked: true, .. }
        if card.contains(320, 200))
    });
    assert!(over, "the picture lies there");
    click(&mut game, (320, 200));
    assert_eq!(picked(&game), Some(bed(1)));
    wait(&mut game, 0.6);
    bathe(&mut game, 1);
    assert_eq!(trip_home(&game), None, "it wakes nobody");
    // A click on the sky does nothing.
    click(&mut game, (20, 300));
    assert_eq!(picked(&game), Some(bed(1)));
  }

  #[test]
  fn r620_the_wheel_and_the_keys_move_the_field_and_stop_at_its_ends() {
    let mut game = chooser("wake_wheel", 19, 1);
    for (notches, to) in
      [(1.0, 0), (-1.0, 168), (-1.0, 214), (-1.0, 214), (1.0, 168)]
    {
      send(&mut game, InputEvent::Wheel(notches));
      assert_eq!(offset(&game), to, "{notches}");
    }
    assert_eq!(picked(&game), None, "it picks nothing");
    let before = heard(&game);
    for (key, place, to) in [
      (Key::Down, bed(0), 0),
      (Key::Up, bed(0), 0),
      (Key::Right, bed(1), 0),
      (Key::Down, bed(7), 0),
      // The third row is in view as a whole only further down.
      (Key::Down, bed(13), 46),
      (Key::End, WakeAt::WorldSpawn, 214),
      (Key::Home, bed(0), 0),
    ] {
      tap(&mut game, key);
      let now = (picked(&game), offset(&game));
      assert_eq!(now, (Some(place), to), "{key:?}");
    }
    assert_eq!(heard(&game), before + 6, "Up found nothing above");
  }

  #[test]
  fn r620_a_pointer_that_lies_still_does_not_speak_against_the_keys() {
    // The islands lie at y 105, 115 and 105. The pointer is over the second
    // from the last menu on, and its place is rounded twice.
    let still = (960.6, 550.6);
    let mut game = chooser_pointing("wake_still", 2, 2, still);
    assert_eq!(picked(&game), Some(bed(0)));
    assert_eq!(tops(&game), [100, 115, 105], "Space wakes him at the first");
    tap(&mut game, Key::Right);
    tap(&mut game, Key::Right);
    assert_eq!(tops(&game), [105, 115, 100]);
    point(&mut game, (470.0, 275.0));
    assert_eq!(tops(&game), [105, 112, 100], "it points again");
    tap(&mut game, Key::Home);
    assert_eq!(tops(&game), [100, 115, 105]);
    send(&mut game, InputEvent::Wheel(-1.0));
    assert_eq!(tops(&game), [100, 112, 105], "the wheel is the mouse too");
    // In the first dream nothing is picked that it could speak against.
    let game = chooser_pointing("wake_still_first", 2, 1, still);
    assert_eq!(tops(&game), [105, 112, 105]);
  }

  #[test]
  fn r620_the_picked_island_stays_in_view_when_the_window_changes() {
    let mut game = chooser("wake_resize", 19, 1);
    for key in [Key::Home, Key::Down, Key::Down, Key::Right] {
      tap(&mut game, key);
    }
    assert_eq!((picked(&game), offset(&game)), (Some(bed(13)), 46));
    // Four columns in the place of six: it moves into the fourth row.
    resize(&mut game, 1280, 720);
    assert_eq!((game.canvas(), offset(&game)), ((640, 360), 394));
    let (_, field) = game.wake_field().expect("a world is open");
    let card = field.card(13, 394);
    assert_eq!(field.seen(&card), card.h, "the whole of it is seen");
    // He looks at others, and the window says again how large it is.
    send(&mut game, InputEvent::Wheel(1.0));
    assert_eq!(offset(&game), 336);
    resize(&mut game, 1280, 720);
    assert_eq!(offset(&game), 336, "nothing has changed");
    resize(&mut game, 1920, 1080);
    assert_eq!((picked(&game), offset(&game)), (Some(bed(13)), 214));
  }

  #[test]
  fn r620_the_question_whether_to_quit_lies_over_the_screen() {
    let mut game = chooser("wake_quit", 1, 2);
    assert!(game.dream_sky().is_some_and(|turned| turned > 1.9));
    send(&mut game, InputEvent::CloseRequested);
    assert_eq!(game.dream_sky(), None, "the world is drawn behind it");
    assert!(!game.world_in_view());
    assert!(!game.wants_quit());
    // No closes it, and the screen is there as it was.
    tap(&mut game, Key::Escape);
    assert_eq!(picked(&game), Some(bed(0)));
    assert!(game.dream_sky().is_some());
  }
}
