//! SoundInput: the sliders under the mouse (12.9.2; R609, R656). A slider
//! is moved by a press on it and while the button stays down, also beside
//! it. That of a volume is heard once when the button comes up.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use haiku_audio::{SoundGroup, SoundVolumes};

use crate::game::Game;
use crate::key::Key;
use crate::screen::Screen;
use crate::screen_layout::ScreenLayout;
use crate::settings::volume_from_fraction;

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
  /// Takes hold of the slider `index` of the screen on top, on which the
  /// left button went down, and moves it to the cursor (R609, R656).
  ///
  /// The screens keep the size that they have until the slider is let go:
  /// that of the GUI scale would run away from under the cursor otherwise.
  pub(crate) fn hold_slider(&mut self, index: usize) {
    self.sliding = Some(index);
    self.held_scale = Some(self.settings.gui_scale);
    self.drag_slider();
  }

  /// Lets go of a slider without a word, since its screen goes, the window
  /// changes or loses the focus. What it has set stays.
  pub(crate) fn drop_slider(&mut self) {
    self.held_scale = None;
    if self.sliding.take().is_some() {
      self.use_distances();
    }
  }

  /// Hands the render distance and the simulation distance of the settings
  /// to the open world, unless a slider is held: on its way from one end to
  /// the other it would throw the land away and load it anew (R656).
  pub(crate) fn use_distances(&mut self) {
    if self.sliding.is_some() {
      return;
    }
    if let Some(session) = self.session.as_mut() {
      session.render_distance = self.settings.render_distance;
      session.simulation_distance = self.settings.simulation_distance;
    }
  }

  /// Moves the slider that is held, if one is, so that the middle of its
  /// handle lies at the cursor.
  pub(crate) fn drag_slider(&mut self) {
    let Some(index) = self.sliding else {
      return;
    };
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    let Some(fraction) = frame.slider_along(index, self.cursor.0) else {
      return;
    };
    match self.screens.last().cloned() {
      Some(Screen::Sounds | Screen::MobSounds { .. }) => {
        self.slide_volume(index, fraction);
      }
      Some(top) => self.slide(&top, index, fraction),
      None => {}
    }
  }

  /// Lets the slider that is held go when `button` is the left one. That of
  /// a volume plays once what it sets, at the level it has now, with that of
  /// the GUI scale the screens take their new size, and the open world takes
  /// the distances.
  pub(crate) fn release_slider(&mut self, button: Key) {
    if button != Key::MouseLeft {
      return;
    }
    let Some(index) = self.sliding.take() else {
      return;
    };
    self.held_scale = None;
    self.use_distances();
    match self.screens.last() {
      Some(Screen::Sounds) => self.audio.try_group(SoundGroup::ALL[index]),
      Some(Screen::MobSounds { scroll }) => {
        let kind = self.volume_layout().mobs_in_view(*scroll)[index];
        self.audio.try_mob(kind);
      }
      _ => {}
    }
  }

  /// Sets the volume of the slider `index` of the screen on top to the place
  /// `fraction` of its way. The sound handle has it at once.
  pub(crate) fn slide_volume(&mut self, index: usize, fraction: f32) {
    match self.screens.last() {
      Some(Screen::Sounds) => {
        let level = volume_from_fraction(fraction, SoundVolumes::GROUP_MOST);
        self.settings.sounds.set_group(SoundGroup::ALL[index], level);
      }
      Some(Screen::MobSounds { scroll }) => {
        let kind = self.volume_layout().mobs_in_view(*scroll)[index];
        let level = volume_from_fraction(fraction, SoundVolumes::MOB_MOST);
        self.settings.sounds.set_mob(kind, level);
      }
      _ => return,
    }
    self.audio.set_volumes(self.settings.sounds);
  }

  /// Puts the volume of every creature back to 100 percent, for the Reset
  /// button of the Mob Sounds screen. The groups keep theirs.
  pub(crate) fn reset_mob_volumes(&mut self) {
    self.settings.sounds.reset_mobs();
    self.audio.set_volumes(self.settings.sounds);
  }

  /// Scrolls the creatures of the Mob Sounds screen by `steps` rows, up when
  /// they are positive, from the first row to the one that has the last
  /// creature in the last place. A slider that is held keeps the list where
  /// it is.
  pub(crate) fn scroll_mobs(&mut self, steps: i32) {
    if self.sliding.is_some() {
      return;
    }
    let most = self.volume_layout().mob_scroll_most();
    if let Some(Screen::MobSounds { scroll }) = self.screens.last_mut() {
      let last = i32::try_from(most).expect("few creatures exist");
      let now = i32::try_from(*scroll).expect("few creatures exist");
      let moved = now.min(last).saturating_sub(steps).clamp(0, last);
      *scroll = usize::try_from(moved).expect("clamped to 0 or more");
    }
  }

  /// The layout of the screen on top, to ask which creatures are in view.
  fn volume_layout(&self) -> ScreenLayout {
    let in_world = self.session.is_some();
    ScreenLayout::new(self.canvas(), self.cursor, in_world, 0.0)
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::create_world_options::CreateWorldOptions;
  use crate::game::OPTIONS_FILE;
  use crate::game_config::GameConfig;
  use crate::input_event::InputEvent;
  use crate::key_bindings::KeyBindings;
  use crate::settings::Settings;
  use crate::ui_prim::UiPrim;
  use crate::ui_rect::UiRect;
  use haiku_audio::Audio;
  use haiku_content::{Content, MobKind};
  use std::path::PathBuf;

  /// A new scratch folder for the test `tag`, emptied first.
  fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_volumes_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A game on its title screen, with `dir` as its folder.
  fn game_in(dir: PathBuf) -> Game {
    let config = GameConfig::in_game_dir(dir, 1);
    Game::new(config, Content::get(), Audio::silent()).expect("game starts")
  }

  /// Hands `event` to the game.
  fn send(game: &mut Game, event: InputEvent) {
    game.handle_input(event).expect("the event is handled");
  }

  /// Moves the cursor to `(x, y)`.
  fn point(game: &mut Game, x: i32, y: i32) {
    let at = InputEvent::Cursor {
      x: f64::from(x),
      y: f64::from(y),
    };
    send(game, at);
  }

  /// Presses the left mouse button, and keeps it down.
  fn press(game: &mut Game) {
    let down = InputEvent::KeyDown {
      key: Key::MouseLeft,
      repeat: false,
    };
    send(game, down);
  }

  /// Lets the left mouse button go.
  fn release(game: &mut Game) {
    send(game, InputEvent::KeyUp(Key::MouseLeft));
  }

  /// Clicks the button of the screen on top that is called `name`.
  fn click(game: &mut Game, name: &str) {
    let (w, h) = game.canvas();
    let frame = game.ui_frame(w, h);
    let found = frame.prims.iter().find_map(|prim| match prim {
      UiPrim::Button { rect, label, .. } if label == name => Some(*rect),
      _ => None,
    });
    let rect = found.expect("the screen has the button");
    point(game, rect.x + rect.w / 2, rect.y + rect.h / 2);
    press(game);
    release(game);
  }

  /// The area of the slider `index` of the screen on top.
  fn slider(game: &Game, index: usize) -> UiRect {
    let (w, h) = game.canvas();
    let frame = game.ui_frame(w, h);
    let mut sliders = frame.prims.iter().filter_map(|prim| match prim {
      UiPrim::Slider { rect, .. } => Some(*rect),
      _ => None,
    });
    sliders.nth(index).expect("the screen has the slider")
  }

  /// The labels of the sliders and buttons of the screen on top that are
  /// lit.
  fn lit(game: &Game) -> Vec<String> {
    let (w, h) = game.canvas();
    let frame = game.ui_frame(w, h);
    let prims = frame.prims.iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::Slider {
          label,
          hovered: true,
          ..
        }
        | UiPrim::Button {
          label,
          hovered: true,
          ..
        } => Some(label.clone()),
        _ => None,
      })
      .collect()
  }

  /// The volumes of the options file.
  fn written(game: &Game) -> SoundVolumes {
    let path = game.config.game_dir.join(OPTIONS_FILE);
    let read = Settings::load(&path, &mut KeyBindings::new());
    read.expect("the file loads").sounds
  }

  #[test]
  fn r609_the_screens_are_reached_from_the_options_and_written_on_leaving() {
    let mut game = game_in(scratch("screens"));
    game.screens.push(Screen::Options);
    click(&mut game, "Sounds...");
    assert_eq!(game.screens.last(), Some(&Screen::Sounds));
    click(&mut game, "Mobs...");
    let mobs = Screen::MobSounds { scroll: 0 };
    assert_eq!(game.screens.last(), Some(&mobs));
    game.slide_volume(2, 0.25);
    assert_eq!(game.settings.sounds.mob_slider(MobKind::Creeper), 0.5);
    click(&mut game, "Done");
    assert_eq!(game.screens.last(), Some(&Screen::Sounds));
    assert_eq!(written(&game), game.settings.sounds);
    game.slide_volume(SoundGroup::Blocks.index(), 0.0);
    click(&mut game, "Done");
    assert_eq!(game.screens.last(), Some(&Screen::Options));
    assert_eq!(written(&game).group_slider(SoundGroup::Blocks), 0.0);
    // The next run has them from the start.
    let next = game_in(game.config.game_dir.clone());
    assert_eq!(next.audio.volumes(), game.settings.sounds);
    assert_ne!(next.audio.volumes(), SoundVolumes::default());
  }

  #[test]
  fn r609_a_slider_follows_the_mouse_until_the_button_comes_up() {
    let mut game = game_in(scratch("drag"));
    game.screens.push(Screen::Sounds);
    let master = |game: &Game| {
      let volumes = game.audio.volumes();
      assert_eq!(volumes, game.settings.sounds, "the sounds have it");
      volumes.group_slider(SoundGroup::Master)
    };
    let at = slider(&game, 0);
    let y = at.y + at.h / 2;
    point(&mut game, at.x + at.w / 2, y);
    assert_eq!(master(&game), 1.0, "no button is down");
    press(&mut game);
    assert_eq!(master(&game), 0.5);
    point(&mut game, at.x + at.w / 5, y);
    assert_eq!(master(&game), 0.2);
    // Over the slider beside it, and out of the window at the left.
    point(&mut game, at.x + at.w + 40, y);
    assert_eq!(master(&game), 1.0);
    assert_eq!(game.audio.volumes().group(SoundGroup::Music), 1.0);
    assert_eq!(lit(&game), ["Master Volume: 100%"], "the one that is held");
    release(&mut game);
    assert_eq!(lit(&game), ["Music: 100%"], "the one under it");
    point(&mut game, at.x + at.w / 2, y);
    press(&mut game);
    point(&mut game, -50, 200);
    assert_eq!(master(&game), 0.0);
    release(&mut game);
    assert_eq!(game.sliding, None);
    point(&mut game, at.x + at.w / 2, y);
    assert_eq!(master(&game), 0.0, "it was let go");
    // Escape and the loss of the focus let it go too.
    press(&mut game);
    assert_eq!(game.sliding, Some(0));
    send(&mut game, InputEvent::FocusLost);
    assert_eq!(game.sliding, None);
    press(&mut game);
    let escape = InputEvent::KeyDown {
      key: Key::Escape,
      repeat: false,
    };
    send(&mut game, escape);
    assert_eq!(game.sliding, None);
    assert_eq!(written(&game), game.settings.sounds);
  }

  #[test]
  fn r656_every_slider_of_the_options_follows_the_mouse() {
    let mut game = game_in(scratch("options"));
    let controls = Screen::Controls {
      scroll: 0,
      listening: None,
    };
    // Each slider with its screen, and what it sets, as a number.
    type Reads = fn(&Settings) -> f32;
    let all: [(Screen, usize, Reads); 7] = [
      (Screen::Options, 0, |s| s.fov_degrees),
      (Screen::Options, 1, |s| s.fov_effects),
      (Screen::Options, 2, |s| s.render_distance as f32),
      (Screen::Options, 3, |s| s.simulation_distance as f32),
      (Screen::Options, 4, |s| s.gui_scale as f32),
      (controls, 0, |s| s.sensitivity),
      (Screen::Video, 0, |s| s.max_framerate as f32),
    ];
    send(
      &mut game,
      InputEvent::Resized {
        width: 1920,
        height: 1080,
      },
    );
    for (screen, index, reads) in all {
      let name = format!("{screen:?}, {index}");
      game.screens.push(screen);
      let at = slider(&game, index);
      let y = at.y + at.h / 2;
      point(&mut game, at.x + at.w / 2, y);
      press(&mut game);
      let middle = reads(&game.settings);
      // On the way, then far beyond both of its ends and off its height.
      point(&mut game, at.x + at.w * 3 / 4, y);
      let on = reads(&game.settings);
      point(&mut game, at.x + 4 * at.w, y + 60);
      let most = reads(&game.settings);
      point(&mut game, at.x - 4 * at.w, y - 60);
      let least = reads(&game.settings);
      assert!(least < middle && middle < on && on < most, "{name}");
      release(&mut game);
      point(&mut game, at.x + at.w / 2, y);
      assert_eq!(reads(&game.settings), least, "{name}: it was let go");
      game.screens.pop();
    }
  }

  #[test]
  fn r656_the_screens_change_their_size_when_the_gui_scale_is_let_go() {
    let mut game = game_in(scratch("scale"));
    send(
      &mut game,
      InputEvent::Resized {
        width: 1920,
        height: 1080,
      },
    );
    game.settings.gui_scale = 1;
    game.screens.push(Screen::Options);
    let before = game.canvas();
    let at = slider(&game, 4);
    point(&mut game, at.x + at.w - 1, at.y + at.h / 2);
    press(&mut game);
    assert_eq!(game.settings.gui_scale, game.max_gui_scale);
    point(&mut game, at.x + at.w / 5, at.y + at.h / 2);
    assert_eq!(game.settings.gui_scale, 1);
    assert_eq!((game.canvas(), slider(&game, 4)), (before, at));
    point(&mut game, at.x + at.w - 1, at.y + at.h / 2);
    release(&mut game);
    assert_ne!(game.canvas(), before, "now they do");
    assert_eq!(game.held_scale, None);
  }

  #[test]
  fn r609_a_press_on_the_handle_leaves_the_slider_where_it_is() {
    let mut game = game_in(scratch("handle"));
    game.screens.push(Screen::MobSounds { scroll: 0 });
    // A canvas of 320 units, and two of the narrower columns.
    for size in [(320, 240), (468, 240), (480, 270)] {
      let (width, height) = size;
      send(&mut game, InputEvent::Resized { width, height });
      let at = slider(&game, 0);
      for step in 0..=40_u8 {
        let fraction = f32::from(step) / 40.0;
        game.slide_volume(0, fraction);
        let set = game.settings.sounds;
        // The handle of 8 units, as the painter of the pack draws it.
        let gone = ((at.w - 8) as f32 * fraction).round() as i32;
        point(&mut game, at.x + gone + 4, at.y + 10);
        press(&mut game);
        release(&mut game);
        assert_eq!(game.settings.sounds, set, "{step} on {size:?}");
      }
    }
  }

  #[test]
  fn r609_the_sliders_of_the_creatures_scroll_with_the_wheel() {
    let mut game = game_in(scratch("wheel"));
    game.screens.push(Screen::MobSounds { scroll: 0 });
    send(&mut game, InputEvent::Wheel(-1.0));
    // The first row is the second creature now, the skeleton.
    let at = slider(&game, 0);
    let y = at.y + at.h / 2;
    point(&mut game, at.x + at.w / 2, y);
    press(&mut game);
    assert_eq!(game.settings.sounds.mob_slider(MobKind::Skeleton), 1.0);
    point(&mut game, at.x + at.w - 1, y);
    assert_eq!(game.settings.sounds.mob_slider(MobKind::Skeleton), 2.0);
    // The list stands still while a slider is held.
    send(&mut game, InputEvent::Wheel(-3.0));
    assert_eq!(game.screens.last(), Some(&Screen::MobSounds { scroll: 1 }));
    release(&mut game);
    assert_eq!(game.audio.volumes().mob(MobKind::Skeleton), 2.0);
    assert_eq!(game.audio.volumes().mob(MobKind::Zombie), 1.0);
    send(&mut game, InputEvent::Wheel(-99.0));
    let most = MobKind::ALL.len() - 7;
    let end = Screen::MobSounds { scroll: most };
    assert_eq!(game.screens.last(), Some(&end));
    send(&mut game, InputEvent::Wheel(99.0));
    assert_eq!(game.screens.last(), Some(&Screen::MobSounds { scroll: 0 }));
  }

  #[test]
  fn r609_reset_puts_the_creatures_back_and_leaves_the_groups() {
    let mut game = game_in(scratch("reset"));
    game.screens.push(Screen::Sounds);
    game.slide_volume(SoundGroup::Hostile.index(), 0.5);
    game.screens.push(Screen::MobSounds { scroll: 0 });
    game.slide_volume(0, 0.0);
    game.slide_volume(6, 1.0);
    assert_eq!(game.audio.volumes().mob_slider(MobKind::Zombie), 0.0);
    assert_eq!(game.audio.volumes().mob_slider(MobKind::Witch), 2.0);
    click(&mut game, "Reset");
    let volumes = game.audio.volumes();
    for kind in MobKind::ALL {
      assert_eq!(volumes.mob_slider(kind), 1.0, "{kind:?}");
    }
    assert_eq!(volumes.group_slider(SoundGroup::Hostile), 0.5);
    assert_eq!(game.settings.sounds, volumes);
  }

  #[test]
  fn r609_the_screens_hold_the_world_still_and_a_slider_works_there() {
    let mut game = game_in(scratch("world"));
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    game.screens.clear();
    let escape = InputEvent::KeyDown {
      key: Key::Escape,
      repeat: false,
    };
    send(&mut game, escape);
    click(&mut game, "Options...");
    click(&mut game, "Sounds...");
    click(&mut game, "Mobs...");
    let paused = |game: &Game| game.session().expect("a world").paused;
    assert!(paused(&game));
    let at = slider(&game, 0);
    point(&mut game, at.x, at.y);
    press(&mut game);
    release(&mut game);
    assert_eq!(game.audio.volumes().mob(MobKind::Zombie), 0.0);
    assert!(paused(&game), "a trial does not wake the world");
  }
}
