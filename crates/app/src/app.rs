//! App: the winit application handler and frame loop.
//!
//! Contract: docs/architecture.md section 3.11. `Game::frame` runs the
//! simulation ticks that are due, at 20 per second, so this file keeps no
//! tick accumulator of its own.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fmt::Display;
use std::num::NonZeroU32;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use haiku_content::Content;
use haiku_core::{BlockPos, Rgb};
use haiku_game::{
  Game, InputEvent, Key, Session, UiFrame, WorldCounts,
};
use haiku_render::{
  write_png, HudState, RenderParts, RenderSettings, Renderer, Scene, Shown,
  Skin,
};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::error::ExternalError;
use winit::event::{
  DeviceEvent, DeviceId, ElementState, KeyEvent, MouseButton,
  MouseScrollDelta, WindowEvent,
};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::{CursorGrabMode, Window, WindowId};

use crate::app_error::AppError;
use crate::frame_clock::FrameClock;
use crate::frame_pace::FramePace;
use crate::frame_pacer::FramePacer;
use crate::headless::scene_of;
use crate::hud_bridge::hud_state;
use crate::island_pictures::IslandPictures;
use crate::key_map::{key_of_button, key_of_physical};
use crate::picture_clock::PictureClock;
use crate::skin_fetch::load_skin;
use crate::texture_setup::{
  apply_armour, apply_fight, apply_mob_looks, apply_mob_skins,
  apply_totems, load_textures,
};
use crate::ui_bridge::paint_frame;
use crate::world_pictures::WorldPictures;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The window title. Own text, R129.
const TITLE: &str = "Haiku Craft";

/// The window width at the start, in pixels. Own value, R129.
const START_WIDTH: u32 = 854;

/// The window height at the start, in pixels. Own value, R129.
const START_HEIGHT: u32 = 480;

/// The smallest canvas the game lays out, in units (L5409).
const MIN_CANVAS_WIDTH: u32 = 320;

/// The smallest canvas height the game lays out, in units (L5409).
const MIN_CANVAS_HEIGHT: u32 = 240;

/// The fade-in time of a loaded chunk, in seconds (L5973).
const CHUNK_FADE_SECONDS: f32 = 0.75;

/// The chunks round the player that must be drawn before his eyes open after
/// a trip into the dream or home from it (docs/aether_design.md, 8.4;
/// APPROX, R618). At a render distance of 32 the whole land takes some
/// seconds more, and it comes in behind the colour that clears.
pub(crate) const EYES_OPEN_REACH: u32 = 12;

/// The colour behind the screens that have no world. Own value, R129.
const BACKGROUND: Rgb = Rgb::from_hex(0x000000);

/// The least time to the next redraw when no frame went to the GPU surface,
/// about 60 per second: with `--cpu-present`, and while there is nothing to
/// show a frame in or the window is known to be hidden. Own value, R129.
/// Every other frame follows the options (`FramePace`, R586).
const FRAME_INTERVAL: Duration = Duration::from_micros(16_667);

/// The longest wait for the surface that is part of the time of the world.
/// The surface of a window that nobody sees may hold a frame up for as long
/// as a second, and the ticks of a longer wait than this one would run in
/// one burst. APPROX: our own value, five ticks; a screen that is drawn 60
/// times a second holds a frame for 33 ms at most (R586).
const LONGEST_WAIT: Duration = Duration::from_millis(250);

/// The wall time that the main-thread chunk work of one tick may take in
/// the window, once each of its steps has done one item (lag stage 24).
/// APPROX: our own tunable, since the game rules give no such limit. 6 ms
/// is what a glide needs (R584): at 33 blocks a second at 45 degrees to the
/// chunk grid some 190 chunks a second come into sight at a render distance
/// of 32, in rows of 65 along two sides, and each costs this thread about
/// 0.6 ms by the owner's lag logs. With 4 ms the edge of the land would
/// come closer the longer he flies. The slow work is with the terrain
/// workers, so a tick runs past the limit by about 1 ms and not by a whole
/// decoration. The chunk step timers of the lag log are there to tune it.
pub(crate) const CHUNK_BUDGET: Duration = Duration::from_millis(6);

/// The span over which the frame rate is measured. Own value, R129.
const FPS_SPAN: Duration = Duration::from_secs(1);

/// Pixels of a pixel-based wheel delta that make one notch. Own value,
/// R129.
const PIXELS_PER_NOTCH: f64 = 40.0;

/// The folder under the game folder that holds screenshots (section 7).
const SCREENSHOT_DIR: &str = "screenshots";

/// The message of the invariant that the window exists after `resumed`.
/// Own text, R128.
const NOT_STARTED: &str = "the window exists once resumed has run";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The running window: owns the game and the renderer, and turns winit
/// events into game input.
///
/// A frame is shown in the window's own GPU surface, which the renderer
/// holds (lag stage 27, the present to the window). With `--cpu-present`
/// the app presents the old way instead: it owns a softbuffer surface,
/// has the renderer read every frame back, and scales it into the window
/// on the CPU. The choice is made at start and never changes: a failure
/// of the GPU surface ends the run with an error that names the switch.
///
/// The first error of the run is kept in `error`. Once an error or a
/// clean quit stops the loop, the handler ignores later events.
pub struct App {
  /// The game, with its session, screens, and settings.
  game: Game,
  /// The last world the renderer was told about (R139).
  world_serial: u64,
  /// The catalog every renderer and world reads.
  content: &'static Content,
  /// The game folder, under which screenshots are written.
  game_dir: PathBuf,
  /// The start of the run, for the seconds the panorama and fades use.
  started: Instant,
  /// The window, once `resumed` has created it.
  window: Option<Arc<Window>>,
  /// Whether the window has pixels to show a frame in, as of its last
  /// size: false while a side is zero, as when it is minimised. It
  /// follows the resize events, so that no frame has to ask the window
  /// system for the size.
  window_has_area: bool,
  /// Whether the frames are presented the old way (`--cpu-present`).
  cpu_present: bool,
  /// The softbuffer context, kept alive for the surface. None unless
  /// `cpu_present`.
  context: Option<Context<Arc<Window>>>,
  /// The softbuffer surface the framebuffer is presented to. None unless
  /// `cpu_present`: otherwise the renderer shows the frame in the
  /// window's GPU surface, and a window carries one of the two.
  surface: Option<Surface<Arc<Window>, Arc<Window>>>,
  /// The renderer that draws the frame.
  renderer: Option<Renderer>,
  /// Whether the cursor is currently captured for looking around.
  grabbed: bool,
  /// Whether the window system says that nobody sees the window.
  hidden: bool,
  /// When the next redraw is requested (R586).
  pacer: FramePacer,
  /// The moment of the world that the frames show (R586).
  clock: FrameClock,
  /// The time between two refreshes of the screen that the window is on,
  /// or None when the window system does not tell it. It is read again
  /// with the frame rate, since the window may move to another screen.
  refresh: Option<Duration>,
  /// The primitives of the screens in the last frame, which are painted
  /// again only when they change (R586).
  shown_ui: Option<UiFrame>,
  /// The pictures of the worlds for the list of worlds (R606).
  pictures: WorldPictures,
  /// The pictures of the islands, while the screen of the bath is open
  /// (R620).
  islands: IslandPictures,
  /// When the open world gets its first picture (R606).
  picture_clock: PictureClock,
  /// Whether the last frame showed the pop of a totem, which the frame
  /// after it has to paint away (R580, R586).
  pop_shown: bool,
  /// Where the pointer was last seen, in pixels of the window (R589).
  pointer: Option<PhysicalPosition<f64>>,
  /// The GUI scale of the last frame, 0 before the first (R589).
  shown_scale: u32,
  /// Frames drawn since the frame rate was last measured.
  fps_frames: u32,
  /// The start of the current frame rate measurement.
  fps_since: Instant,
  /// The frame rate of the last full measurement.
  fps: f32,
  /// The first error of the run, which stops the loop.
  error: Option<AppError>,
  /// Whether the loop has been stopped and events are ignored.
  stopped: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl App {
  /// Runs `game` in a window until the window closes or an error stops
  /// the run.
  ///
  /// A clean quit shuts the game down first. On an error the game is not
  /// shut down, and the error is returned for the caller to print.
  ///
  /// `cpu_present` selects the old way of presenting (see `App`).
  ///
  /// # Errors
  ///
  /// The first `AppError` of the run, or a failure to start the event
  /// loop.
  pub fn run(
    game: Game,
    content: &'static Content,
    game_dir: PathBuf,
    cpu_present: bool,
  ) -> Result<(), AppError> {
    let event_loop = EventLoop::new()
      .map_err(|err| window_error("starting the event loop", err))?;
    let mut app = App::new(game, content, game_dir, cpu_present);
    event_loop
      .run_app(&mut app)
      .map_err(|err| window_error("running the event loop", err))?;
    match app.error.take() {
      Some(err) => Err(err),
      None => Ok(()),
    }
  }

  /// An app around `game` that opens its window when the loop resumes.
  /// The game runs under `CHUNK_BUDGET` from here on, since each of its
  /// ticks is part of a frame of the window (lag stage 24).
  /// `cpu_present` selects the old way of presenting (see `App`).
  pub fn new(
    mut game: Game,
    content: &'static Content,
    game_dir: PathBuf,
    cpu_present: bool,
  ) -> App {
    game.set_chunk_budget(Some(CHUNK_BUDGET));
    let now = Instant::now();
    App {
      game,
      content,
      game_dir,
      started: now,
      window: None,
      window_has_area: false,
      cpu_present,
      context: None,
      surface: None,
      renderer: None,
      world_serial: 0,
      grabbed: false,
      hidden: false,
      pacer: FramePacer::new(now),
      clock: FrameClock::new(now),
      refresh: None,
      shown_ui: None,
      pictures: WorldPictures::start(),
      islands: IslandPictures::default(),
      picture_clock: PictureClock::default(),
      pop_shown: false,
      pointer: None,
      shown_scale: 0,
      fps_frames: 0,
      fps_since: now,
      fps: 0.0,
      error: None,
      stopped: false,
    }
  }

  /// The resource packs from the options, highest priority first. Empty
  /// for the built-in textures. A relative folder is taken from the game
  /// folder (R150, R195).
  fn pack_layers(&self) -> Vec<PathBuf> {
    self
      .game
      .settings
      .resource_packs
      .iter()
      .map(|name| self.game_dir.join(name))
      .collect()
  }

  /// The player's skin from the options, or None for the plain colours
  /// (R162). A skin that cannot be fetched is reported on the error
  /// output, and the plain colours are used instead.
  fn player_skin(&self) -> Option<Skin> {
    let name = &self.game.settings.skin_user;
    if name.is_empty() {
      return None;
    }
    match load_skin(name, &self.game_dir) {
      Ok(skin) => Some(skin),
      Err(err) => {
        eprintln!("haiku_craft: {err}; the player keeps the plain colours");
        None
      }
    }
  }

  /// Creates the window and the renderer, once, and the surface that
  /// shows the frames: the window's GPU surface inside the renderer, or
  /// the softbuffer surface with `--cpu-present`.
  ///
  /// # Errors
  ///
  /// `AppError::Surface` when the GPU surface cannot be started, which
  /// names `--cpu-present`, and `AppError::Window` or the texture errors
  /// for every other step. Nothing falls back to the other way of
  /// presenting.
  fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<(), AppError> {
    if self.window.is_some() {
      return Ok(());
    }
    let scale = self.game.settings.render_scale;
    let min =
      PhysicalSize::new(MIN_CANVAS_WIDTH * scale, MIN_CANVAS_HEIGHT * scale);
    let attributes = Window::default_attributes()
      .with_title(TITLE)
      .with_inner_size(PhysicalSize::new(START_WIDTH, START_HEIGHT))
      .with_min_inner_size(min);
    let window = event_loop
      .create_window(attributes)
      .map(Arc::new)
      .map_err(|err| window_error("creating the window", err))?;
    let size = window.inner_size();
    if self.cpu_present {
      let context = Context::new(Arc::clone(&window))
        .map_err(|err| window_error("opening the graphics context", err))?;
      let surface = Surface::new(&context, Arc::clone(&window))
        .map_err(|err| window_error("creating the surface", err))?;
      self.context = Some(context);
      self.surface = Some(surface);
    }
    let textures = load_textures(self.content, &self.pack_layers())?;
    let mut renderer = Renderer::with_atlas(
      self.content,
      render_settings(&self.game),
      size.width,
      size.height,
      textures.sheet,
    );
    apply_mob_skins(&mut renderer, &textures.mob_skins);
    apply_mob_looks(
      &mut renderer,
      &textures.mob_looks,
      textures.baby_wool.as_ref(),
    );
    apply_armour(&mut renderer, &textures.armour);
    renderer.set_wool(textures.wool.as_ref());
    renderer.set_wings(textures.wings.clone());
    renderer.set_shield(textures.shield.clone());
    apply_fight(&mut renderer, &textures.fight);
    renderer.set_sky_art(textures.sky.clone());
    renderer.set_glint(textures.glint.clone());
    renderer.set_armour_looks(textures.armour_looks);
    renderer.set_arms_looks(textures.arms_looks);
    apply_totems(&mut self.game, &mut renderer, textures.totems);
    self.game.set_book_texts(textures.books.texts);
    renderer.set_skin(self.player_skin());
    if self.cpu_present {
      renderer
        .use_gpu()
        .map_err(|err| window_error("starting the GPU renderer", err))?;
      // Every frame is read back and scaled on the CPU, so the world keeps
      // to the pixels that this way was made for (R160, R706).
      renderer.limit_world();
    } else {
      // The display goes to the GPU instance and the window to its
      // surface, so the two always name the same display.
      let display = Box::new(event_loop.owned_display_handle());
      renderer
        .use_window(display, Arc::clone(&window))
        .map_err(AppError::Surface)?;
    }
    let gpu = renderer
      .gpu_adapter()
      .map(|adapter| format!("{} ({})", adapter.name, adapter.backend));
    self.game.set_gpu_label(gpu);
    let (fb_w, fb_h) = renderer.gui_size();
    self.refresh = refresh_time(&window);
    self.window = Some(window);
    self.window_has_area = has_area(size);
    self.renderer = Some(renderer);
    self.send(InputEvent::Resized {
      width: fb_w,
      height: fb_h,
    })
  }

  /// Stops the loop, keeping `err` if it is the first error.
  fn stop(&mut self, event_loop: &ActiveEventLoop, err: Option<AppError>) {
    if self.error.is_none() {
      self.error = err;
    }
    self.stopped = true;
    event_loop.exit();
  }

  /// Applies the outcome of one event: stops on an error, shuts the game
  /// down when it asked to quit, and keeps the cursor state in step. A
  /// world that the event left, for the title screen or with the game, has
  /// its picture taken while it is still open (R606).
  fn settle(
    &mut self,
    event_loop: &ActiveEventLoop,
    result: Result<(), AppError>,
  ) {
    if self.stopped {
      return;
    }
    let outcome = result.and_then(|()| self.sync_cursor());
    if let Some(file) = self.game.take_last_picture() {
      self.picture_world(file);
    }
    match outcome {
      Err(err) => self.stop(event_loop, Some(err)),
      Ok(()) if self.game.wants_quit() => {
        if let Some(file) = self.game.open_world_picture() {
          self.picture_world(file);
        }
        if let Some(renderer) = self.renderer.as_mut() {
          self.pictures.fetch_world(renderer, true);
        }
        let shut = self.game.shutdown().map_err(AppError::Game);
        // The thread writes the picture while the world is saved.
        self.pictures.finish();
        self.stop(event_loop, shut.err());
      }
      Ok(()) => {}
    }
  }

  /// Draws the open world once more as the player sees it now, without his
  /// hand and the outline of a block, and has it kept as the picture
  /// `file` of that world (R606). The window goes on showing the last
  /// frame. Nothing waits for the GPU here, so by estimate it costs what
  /// the drawing of a frame costs this thread, 2 to 5 ms. While the land
  /// at the eyes of the player is not there it does nothing.
  fn picture_world(&mut self, file: PathBuf) {
    let (Some(session), Some(renderer)) =
      (self.game.session(), self.renderer.as_mut())
    else {
      return;
    };
    if !land_at_eyes(session) {
      return;
    }
    let partial_tick = self.game.partial_tick(Instant::now());
    let ships = session.ship_sights();
    let sight = session.end_sight(partial_tick);
    let gates = session.gate_sights();
    let tallies = session.tally_sights();
    let seconds = self.started.elapsed().as_secs_f64();
    let scene = Scene {
      partial_tick,
      look: Some(self.game.view_look(partial_tick)),
      target: None,
      hide_hand: true,
      ..scene_of(
        session,
        &ships,
        sight.as_ref(),
        &gates,
        &tallies,
        seconds,
      )
    };
    renderer.keep_world();
    renderer.draw_world(&scene);
    self.pictures.expect_world(file);
  }

  /// Sends one input event to the game.
  fn send(&mut self, input: InputEvent) -> Result<(), AppError> {
    self.game.handle_input(input).map_err(AppError::Game)
  }

  /// Captures the cursor while the game is grabbing the mouse, and
  /// releases it otherwise.
  fn sync_cursor(&mut self) -> Result<(), AppError> {
    let grab = self.game.mouse_grabbed();
    if grab == self.grabbed {
      return Ok(());
    }
    let window = self.window.as_ref().expect(NOT_STARTED);
    if grab {
      match window.set_cursor_grab(CursorGrabMode::Locked) {
        Ok(()) => {}
        Err(ExternalError::NotSupported(_)) => {
          window
            .set_cursor_grab(CursorGrabMode::Confined)
            .map_err(|err| window_error("grabbing the cursor", err))?;
        }
        Err(ExternalError::Ignored) => {
          // The window ignored the request, as it does when unfocused.
          // The next event asks again.
          return Ok(());
        }
        Err(err) => return Err(window_error("grabbing the cursor", err)),
      }
      window.set_cursor_visible(false);
    } else {
      window
        .set_cursor_grab(CursorGrabMode::None)
        .map_err(|err| window_error("releasing the cursor", err))?;
      window.set_cursor_visible(true);
    }
    self.grabbed = grab;
    Ok(())
  }

  /// Follows a window resize: the renderer takes the window size, and
  /// with it the GPU surface, which is configured once when the next
  /// frame is shown. The softbuffer surface of `--cpu-present` is resized
  /// at once. The game takes the size of the overlay, into which its
  /// screens are painted (`Renderer::gui_size`, R706).
  ///
  /// A size with a zero side, as of a minimised window, changes nothing
  /// but `window_has_area`: the renderer keeps its last size, and no
  /// frame is shown in the GPU surface until the window has an area
  /// again.
  fn resize(&mut self, size: PhysicalSize<u32>) -> Result<(), AppError> {
    self.window_has_area = has_area(size);
    if !self.window_has_area {
      // A minimised window reports no size and has nothing to draw.
      return Ok(());
    }
    if let Some(surface) = self.surface.as_mut() {
      let width = NonZeroU32::new(size.width).expect("checked above");
      let height = NonZeroU32::new(size.height).expect("checked above");
      surface
        .resize(width, height)
        .map_err(|err| window_error("resizing the surface", err))?;
    }
    let renderer = self.renderer.as_mut().expect(NOT_STARTED);
    renderer.resize(size.width, size.height);
    let (fb_w, fb_h) = renderer.gui_size();
    self.send(InputEvent::Resized {
      width: fb_w,
      height: fb_h,
    })
  }

  /// Handles a window key event: the key, then its typed character.
  ///
  /// The character follows the key press, which is how the game skips the
  /// character that opened the chat.
  fn keyboard(&mut self, event: &KeyEvent) -> Result<(), AppError> {
    let pressed = event.state == ElementState::Pressed;
    if let Some(key) = key_of_physical(event.physical_key) {
      self.send(key_input(event.state, key, event.repeat))?;
    }
    if pressed {
      if let Some(text) = &event.text {
        for c in text.chars() {
          self.send(InputEvent::Text(c))?;
        }
      }
    }
    Ok(())
  }

  /// Handles a mouse button, as the game key bound to it.
  fn button(
    &mut self,
    state: ElementState,
    button: MouseButton,
  ) -> Result<(), AppError> {
    match key_of_button(button) {
      Some(key) => self.send(key_input(state, key, false)),
      None => Ok(()),
    }
  }

  /// Handles the mouse wheel, one notch per line or per
  /// `PIXELS_PER_NOTCH` pixels.
  fn wheel(&mut self, delta: MouseScrollDelta) -> Result<(), AppError> {
    let notches = match delta {
      MouseScrollDelta::LineDelta(_, y) => y,
      MouseScrollDelta::PixelDelta(pos) => (pos.y / PIXELS_PER_NOTCH) as f32,
    };
    self.send(InputEvent::Wheel(notches))
  }

  /// Handles the cursor, sent to the game in canvas units: those of the
  /// overlay, which the window shows from edge to edge (R706).
  fn cursor(
    &mut self,
    position: PhysicalPosition<f64>,
  ) -> Result<(), AppError> {
    self.pointer = Some(position);
    let window = self.window.as_ref().expect(NOT_STARTED);
    let size = window.inner_size();
    if size.width == 0 || size.height == 0 {
      return Ok(());
    }
    let renderer = self.renderer.as_ref().expect(NOT_STARTED);
    let (fb_w, fb_h) = renderer.gui_size();
    let gui = f64::from(self.game.gui_scale(fb_w, fb_h));
    let x = position.x * f64::from(fb_w) / f64::from(size.width) / gui;
    let y = position.y * f64::from(fb_h) / f64::from(size.height) / gui;
    self.send(InputEvent::Cursor { x, y })
  }

  /// Tells the game anew where the pointer is when the GUI scale is another
  /// one than in the last frame, as when an inventory opens: the game keeps
  /// the place in canvas units (R589).
  ///
  /// # Errors
  ///
  /// The errors of the game for an event.
  fn follow_scale(&mut self) -> Result<(), AppError> {
    let renderer = self.renderer.as_ref().expect(NOT_STARTED);
    let (fb_w, fb_h) = renderer.gui_size();
    let scale = self.game.gui_scale(fb_w, fb_h);
    if scale == self.shown_scale {
      return Ok(());
    }
    self.shown_scale = scale;
    match self.pointer {
      Some(position) => self.cursor(position),
      None => Ok(()),
    }
  }

  /// Keeps the renderer and the game in step before the game's frame: a
  /// new world starts with no meshes of the old one, and the game's
  /// loading screen waits for the terrain the last frame built (R139), or
  /// for the part of it near the player (R618).
  fn sync_world_gate(&mut self) {
    let serial = self.game.session_serial();
    let renderer = self.renderer.as_mut().expect(NOT_STARTED);
    if serial != self.world_serial {
      self.world_serial = serial;
      renderer.begin_world();
      // The clouds of the world are made beside the loading of its land, and
      // not in the first frame that shows them (R710). After a trip to
      // another dimension they are there already.
      if let Some(session) = self.game.session() {
        renderer.begin_sky(session.world.seed);
      }
    }
    self.game.set_terrain_built(renderer.terrain_built());
    self.game.set_near_built(renderer.near_built(EYES_OPEN_REACH));
    self.game.set_terrain_progress(renderer.terrain_progress());
  }

  /// The pace of the frames from the options and the screen. The old way
  /// of presenting waits for no screen, so VSync says nothing there.
  fn pace(&self) -> FramePace {
    let settings = &self.game.settings;
    let vsync = settings.vsync && !self.cpu_present;
    FramePace::of(vsync, settings.frame_limit(), self.refresh)
  }

  /// Runs the frame: the due ticks, the world and HUD, the menus, the
  /// screenshot if one was asked for, and the showing in the window.
  ///
  /// The frame goes to the window in one of two ways, fixed at start.
  /// By default the renderer shows it in the window's GPU surface: the
  /// composite pass lays the HUD and the menus over the world at the size
  /// of the window, and nothing is read back. With `--cpu-present` the
  /// frame is composed and read back, then scaled into the softbuffer
  /// surface on the CPU, as before lag stage 27.
  ///
  /// A frame is read back in the default way too when a screenshot was
  /// asked for, on that frame only: the picture is that of the composed
  /// frame at frame size, with every pixel of the world (R706).
  ///
  /// The ticks run up to the moment of the frame clock, and the view shows
  /// that moment, with the mouse of this very frame (R586). The HUD and
  /// the screens are painted only when they show something new.
  ///
  /// While the window has a zero side, as when it is minimised, the
  /// frame is drawn and not shown, and the game runs on. When the
  /// renderer reports the surface as outdated, the size of the window is
  /// read again and the renderer is resized, so the next frame fits.
  ///
  /// The lag log gets: as `Present`, the showing without its upload (the
  /// wait for the surface's texture, the composite pass with its submit,
  /// and the present; or the CPU scaling and the softbuffer present); as
  /// part of `RenderUpload`, the overlay upload; and as `RenderReadback`,
  /// the readback of a frame that was read back, which is zero for every
  /// other frame.
  ///
  /// # Errors
  ///
  /// The errors of the game's frame and of the screenshot, and
  /// `AppError::Surface` when the GPU surface fails, which names
  /// `--cpu-present`. Nothing falls back to the old way of presenting.
  fn draw(&mut self, now: Instant) -> Result<(), AppError> {
    let frame_started = Instant::now();
    self.sync_world_gate();
    let pace = self.pace();
    let moment = self.clock.begin(now, pace.period);
    self.game.frame_at(now, moment).map_err(AppError::Game)?;
    self.follow_scale()?;
    // A world without a picture gets one some seconds after it is in view,
    // so that it has one after a crash too (R606). Without the land at the
    // eyes, as after a far teleport, no world is drawn below, and the time
    // starts again.
    let serial = self.game.session_serial();
    let in_view = self.game.world_in_view()
      && self.game.session().is_some_and(land_at_eyes);
    let first_picture = if self.picture_clock.is_due(serial, in_view, now) {
      let file = self.game.open_world_picture();
      file.filter(|file| !file.exists())
    } else {
      None
    };
    let renderer = self.renderer.as_mut().expect(NOT_STARTED);
    self.pictures.fetch_world(renderer, false);
    for pos in self.game.drain_unloaded() {
      renderer.forget_chunk(pos);
    }
    renderer.set_settings(render_settings(&self.game));
    renderer.set_vsync(self.game.settings.vsync);
    let (fb_w, fb_h) = renderer.gui_size();
    let gui = self.game.gui_scale(fb_w, fb_h);
    let hud_gui = self.game.hud_scale(fb_w, fb_h);
    let canvas_w = canvas_units(fb_w, gui);
    let canvas_h = canvas_units(fb_h, gui);
    let mut ui = self.game.ui_frame(canvas_w, canvas_h);
    // The sky behind the menus lies under the overlay and turns there, so
    // it does not have the menu painted anew (R592).
    let menu_sky = ui.take_panorama();
    // A row of the list of worlds is painted anew when the picture of its
    // world has come (R606).
    let new_pictures = self
      .pictures
      .follow(&ui, |folder| self.game.world_picture(folder));
    // The same goes for an island of the screen of the bath. Each frame
    // paints one picture at the most, and the pictures are kept while he
    // chooses where he wakes (R620).
    let bather = self.game.session().filter(|open| open.is_choosing());
    let new_island = match bather {
      Some(open) => self.islands.follow(
        &ui,
        |at| open.land_map(at),
        |map, light| renderer.island(map, light),
      ),
      None => {
        self.islands.clear();
        false
      }
    };
    let new_ui = new_pictures
      || new_island
      || self.shown_ui.as_ref() != Some(&ui);
    let pop_was_shown = std::mem::take(&mut self.pop_shown);
    // The evening sky of the dream turns behind that screen, in the place of
    // the world, and there is no HUD: a line of the chat that fades does not
    // have the islands painted anew (R620).
    let dream_sky = self.game.dream_sky();
    let hud = match dream_sky {
      Some(_) => HudState::default(),
      None => hud_state(&self.game, self.fps, (fb_w, fb_h)),
    };
    let render_started = Instant::now();
    // Terrain loads on worker threads, so the first frames can come before
    // the chunk under the eyes exists. The renderer requires that chunk, so
    // until it arrives only the loading screen is drawn (spec 12.2.6).
    let loaded = self
      .game
      .session()
      .filter(|open| dream_sky.is_none() && land_at_eyes(open));
    // The world's timing is None on the loading screen and on the screen of
    // the bath, which draw no world. The painting is timed from its start:
    // the HUD and the GUI of either screen, with the emptying of the overlay
    // they are painted into.
    let (world_timing, painting_started) = match loaded {
      Some(session) => {
        // Where the screen does not keep the pace of the frames, the view
        // shows the moment after the ticks of this frame, since a frame
        // with a tick in it is shown that much later (R582, R586).
        let shown_at = self.clock.shown_at(Instant::now());
        let partial_tick = self.game.partial_tick(shown_at);
        let look = self.game.view_look(partial_tick);
        let ships = session.ship_sights();
        let sight = session.end_sight(partial_tick);
        let gates = session.gate_sights();
        let tallies = session.tally_sights();
        let scene = Scene {
          world: &session.world,
          player: &session.player,
          entities: &session.entities,
          block_entities: &session.block_entities,
          partial_tick,
          look: Some(look),
          target: self.game.view_target(look),
          show_hitboxes: self.game.hitboxes_shown(),
          show_chunk_borders: self.game.chunk_borders_shown(),
          hide_hand: self.game.hand_hidden(),
          seconds: self.started.elapsed().as_secs_f64(),
          portal: session.portal_progress(),
          ships: &ships,
          gates: &gates,
          tallies: &tallies,
          eye_drift: session.eye_drift(),
          veil: session.veil(partial_tick),
          sight: sight.as_ref(),
        };
        if let Some(file) = first_picture {
          renderer.keep_world();
          self.pictures.expect_world(file);
        }
        let world = renderer.draw_world(&scene);
        let hud_started = Instant::now();
        // The pop of a totem lies over the HUD and under a screen (R580).
        // It moves in every frame, and the frame after it paints it away.
        let pop = session.totem_views(partial_tick);
        let new_paint = new_ui || pop_was_shown || !pop.is_empty();
        self.pop_shown = !pop.is_empty();
        if renderer.paint_needed(Some(&scene), &hud, gui, new_paint) {
          renderer.draw_hud(&scene, &hud, hud_gui);
          renderer.draw_totem(&pop);
          let mut painter = renderer.gui(gui);
          let player = Some(&session.player);
          let (worlds, islands) = (&self.pictures, &self.islands);
          paint_frame(&mut painter, &ui, player, worlds, islands);
        }
        (Some(world), hud_started)
      }
      None => {
        let gui_started = Instant::now();
        match (dream_sky, menu_sky) {
          (Some(seconds), _) => renderer.draw_dream_sky(seconds),
          (None, Some(seconds)) => renderer.draw_panorama(seconds),
          (None, None) => renderer.clear_gui_background(BACKGROUND),
        }
        let new_paint = new_ui || pop_was_shown;
        if renderer.paint_needed(None, &hud, gui, new_paint) {
          // Until the land round the player is there the inventory can
          // open already, after a teleport for one, and it shows him.
          let player = self.game.session().map(|open| &open.player);
          let mut painter = renderer.gui(gui);
          let (worlds, islands) = (&self.pictures, &self.islands);
          paint_frame(&mut painter, &ui, player, worlds, islands);
        }
        (None, gui_started)
      }
    };
    self.shown_ui = Some(ui);
    // The frame is composed and read back only when its picture is wanted
    // on the CPU: for the old way of presenting, and for a screenshot.
    let screenshot = self.game.take_screenshot_request();
    let composed = if self.cpu_present || screenshot {
      renderer.compose()
    } else {
      RenderParts::default()
    };
    let painted = painting_started.elapsed();
    if screenshot {
      let dir = self.game_dir.join(SCREENSHOT_DIR);
      std::fs::create_dir_all(&dir).map_err(|source| AppError::Io {
        path: dir.clone(),
        source,
      })?;
      let path = dir.join(format!("{}.png", stamp(SystemTime::now())));
      write_png(renderer.framebuffer(), &path)
        .map_err(AppError::Screenshot)?;
      self
        .game
        .system_message(format!("Saved screenshot as {}", path.display()));
    }
    let present_started = Instant::now();
    let shown = if self.cpu_present {
      let surface = self.surface.as_mut().expect(NOT_STARTED);
      present_on_cpu(renderer, surface)?;
      // The old way uploads nothing while it presents.
      Shown::Presented {
        upload: Duration::ZERO,
      }
    } else if self.window_has_area {
      renderer.show().map_err(AppError::Surface)?
    } else {
      // A window with a zero side, as when it is minimised, has nothing
      // to show the frame in. The surface is left alone, the frame
      // counts as skipped, and the game runs on.
      Shown::Skipped
    };
    // The upload inside the showing counts as an upload, and the rest of
    // the call is the present.
    let upload = shown.upload();
    let present_time = present_started.elapsed().saturating_sub(upload);
    let render = render_started.elapsed();
    self.count_frame(now);
    let hud_time = match world_timing {
      Some(world) => {
        let counts = WorldCounts {
          draws: world.counts.draws,
          sections: world.counts.sections_drawn,
          culled: world.counts.sections_culled,
          meshes_held: world.counts.meshes_held,
        };
        self.game.record_world_times(
          world.world,
          world.entities,
          world.mesh_build,
          world.meshes_built,
          counts,
        );
        // The overlay upload counts as an upload and the composite pass
        // of a frame that was read back as a submit; the readback is that
        // of the composed frame (R518). The composite pass of a frame
        // that was shown is inside the present. The steps of the
        // composite are not HUD painting, so they leave the HUD time.
        let parts = world.parts.plus(composed);
        self.game.record_world_parts(
          parts.upload + parts.overlay + upload,
          parts.submit + parts.composite,
          parts.readback,
          parts.hand,
        );
        painted.saturating_sub(composed.covered())
      }
      // The loading screen and that of the bath record no parts, so the
      // steps of their composite stay in their HUD time: the readback when
      // the frame was read back, and the overlay upload of its showing.
      None => painted + upload,
    };
    if present_time > LONGEST_WAIT {
      self.game.leave_out(present_time);
    }
    if matches!(shown, Shown::Presented { .. }) {
      // Neither the old way of presenting nor a window that nobody sees
      // waits for the screen.
      let least = if self.cpu_present || self.hidden {
        FRAME_INTERVAL
      } else {
        Duration::ZERO
      };
      self.pacer.shown(Instant::now(), pace.interval.max(least));
    }
    self.game.record_present_time(present_time);
    self.game.record_hud_time(hud_time);
    self
      .game
      .record_frame_times(render, frame_started.elapsed());
    if shown == Shown::Outdated {
      // The surface no longer fits the window. The renderer has marked
      // it stale. The size is read again here, since the resize event of
      // the window may not have come yet, and the next frame is shown in
      // a surface of that size.
      let size = self.window.as_ref().expect(NOT_STARTED).inner_size();
      self.resize(size)?;
    }
    Ok(())
  }

  /// Counts one drawn frame and updates the frame rate once per span, and
  /// with it the refresh of the screen that the window is on.
  fn count_frame(&mut self, now: Instant) {
    self.fps_frames += 1;
    let span = now.duration_since(self.fps_since);
    if span >= FPS_SPAN {
      self.fps = self.fps_frames as f32 / span.as_secs_f32();
      self.fps_frames = 0;
      self.fps_since = now;
      self.refresh = self.window.as_deref().and_then(refresh_time);
    }
  }
}

impl ApplicationHandler for App {
  fn resumed(&mut self, event_loop: &ActiveEventLoop) {
    if self.stopped {
      return;
    }
    let result = self.start(event_loop);
    self.settle(event_loop, result);
  }

  fn window_event(
    &mut self,
    event_loop: &ActiveEventLoop,
    _window: WindowId,
    event: WindowEvent,
  ) {
    if self.stopped {
      return;
    }
    let result = match event {
      WindowEvent::CloseRequested => self.send(InputEvent::CloseRequested),
      WindowEvent::Resized(size) => self.resize(size),
      WindowEvent::Focused(false) => self.send(InputEvent::FocusLost),
      WindowEvent::Occluded(hidden) => {
        self.hidden = hidden;
        Ok(())
      }
      WindowEvent::KeyboardInput { event, .. } => self.keyboard(&event),
      WindowEvent::MouseInput { state, button, .. } => {
        self.button(state, button)
      }
      WindowEvent::MouseWheel { delta, .. } => self.wheel(delta),
      WindowEvent::CursorMoved { position, .. } => self.cursor(position),
      WindowEvent::RedrawRequested => self.draw(Instant::now()),
      _ => Ok(()),
    };
    self.settle(event_loop, result);
  }

  fn device_event(
    &mut self,
    event_loop: &ActiveEventLoop,
    _device: DeviceId,
    event: DeviceEvent,
  ) {
    if self.stopped {
      return;
    }
    let result = match event {
      DeviceEvent::MouseMotion { delta: (dx, dy) } => {
        self.send(InputEvent::MouseMove { dx, dy })
      }
      _ => Ok(()),
    };
    self.settle(event_loop, result);
  }

  fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
    if self.stopped {
      return;
    }
    let now = Instant::now();
    if self.pacer.is_due(now) {
      self.pacer.begin(now, FRAME_INTERVAL);
      if let Some(window) = self.window.as_ref() {
        window.request_redraw();
      }
    }
    let next = self.pacer.next_due();
    event_loop.set_control_flow(ControlFlow::WaitUntil(next));
  }
}

/// The window-system error of a failed step, with the step named.
fn window_error(step: &str, err: impl Display) -> AppError {
  AppError::Window {
    reason: format!("{step} failed: {err}"),
  }
}

/// Whether a window of `size` has pixels to show a frame in: no side is
/// zero. A minimised window has none.
fn has_area(size: PhysicalSize<u32>) -> bool {
  size.width > 0 && size.height > 0
}

/// Whether the chunk at the eyes of the player of `session` is loaded. The
/// renderer draws no world without it. For one aboard an End ship it is a
/// chunk of the docks, where he is, and not the land that he sees (R603).
fn land_at_eyes(session: &Session) -> bool {
  let eye = BlockPos::containing(session.player.eye_pos());
  session.world.biome(eye).is_some()
}

/// The time between two refreshes of the screen that `window` is on, or
/// None when the window system does not tell it.
fn refresh_time(window: &Window) -> Option<Duration> {
  let rate = window.current_monitor()?.refresh_rate_millihertz()?;
  (rate > 0).then(|| Duration::from_secs_f64(1_000.0 / f64::from(rate)))
}

/// Presents the composed frame of `renderer` the old way
/// (`--cpu-present`): scaled on the CPU into the buffer of the softbuffer
/// `surface`, which then presents it.
///
/// # Errors
///
/// `AppError::Window` when the buffer cannot be opened or presented.
///
/// # Panics
///
/// When the frame was not composed (see `Renderer::present`).
fn present_on_cpu(
  renderer: &Renderer,
  surface: &mut Surface<Arc<Window>, Arc<Window>>,
) -> Result<(), AppError> {
  let mut buffer = surface
    .buffer_mut()
    .map_err(|err| window_error("opening the frame buffer", err))?;
  let (w, h) = (buffer.width().get(), buffer.height().get());
  renderer.present(&mut buffer, w, h);
  buffer
    .present()
    .map_err(|err| window_error("presenting the frame", err))
}

/// The game input for a key or button going down or up.
fn key_input(state: ElementState, key: Key, repeat: bool) -> InputEvent {
  match state {
    ElementState::Pressed => InputEvent::KeyDown { key, repeat },
    ElementState::Released => InputEvent::KeyUp(key),
  }
}

/// The render options of the settings of `game`, with the window's fade. The
/// render distance is the one that its session makes land for (R616).
fn render_settings(game: &Game) -> RenderSettings {
  let settings = &game.settings;
  RenderSettings {
    fov_degrees: settings.fov_degrees,
    render_distance: game.drawn_distance(),
    view_bobbing: settings.view_bobbing,
    fov_effects: settings.fov_effects,
    damage_tilt: settings.damage_tilt,
    smooth_lighting: settings.smooth_lighting,
    fancy_clouds: settings.fancy_clouds,
    gamma: settings.gamma,
    render_scale: settings.render_scale,
    chunk_fade_seconds: CHUNK_FADE_SECONDS,
    main_hand: settings.main_hand,
    lingering_effects: settings.lingering_effects,
  }
}

/// The canvas size in units for a side of the overlay and a GUI scale.
///
/// # Panics
///
/// When the size does not fit an `i32`, which no window reaches.
fn canvas_units(side: u32, gui: u32) -> i32 {
  i32::try_from(side / gui).expect("a canvas size fits an i32")
}

/// A file-name stamp of `now` in UTC: `YYYY-MM-DD_HH.MM.SS`.
///
/// # Panics
///
/// When the clock is before 1970.
fn stamp(now: SystemTime) -> String {
  let secs = now
    .duration_since(UNIX_EPOCH)
    .expect("the clock is past 1970")
    .as_secs();
  let secs = i64::try_from(secs).expect("the clock fits an i64");
  let (year, month, day) = civil_from_days(secs.div_euclid(86_400));
  let rest = secs.rem_euclid(86_400);
  format!(
    "{year:04}-{month:02}-{day:02}_{:02}.{:02}.{:02}",
    rest / 3_600,
    rest / 60 % 60,
    rest % 60,
  )
}

/// The proleptic Gregorian date of a day count since 1970-01-01, as
/// year, month, and day.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
  let z = days + 719_468;
  let era = z.div_euclid(146_097);
  let doe = z - era * 146_097;
  let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
  let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
  let mp = (5 * doy + 2) / 153;
  let day = doy - (153 * mp + 2) / 5 + 1;
  let month = if mp < 10 { mp + 3 } else { mp - 9 };
  let year = yoe + era * 400 + i64::from(month <= 2);
  (year, month, day)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::headless::new_world_options;
  use haiku_audio::Audio;
  use haiku_core::DimensionHeights;
  use haiku_game::GameConfig;
  use haiku_world::Chunk;

  #[test]
  fn r606_the_land_at_the_eyes_is_missing_after_a_far_teleport() {
    let name = format!("haiku_land_at_eyes_{}", std::process::id());
    let root = std::env::temp_dir().join(name);
    let config = GameConfig::in_game_dir(root.clone(), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("the game starts");
    game
      .create_world(new_world_options("land", Some("42")))
      .expect("the world is made");
    let session = game.session_mut().expect("a world is open");
    assert!(!land_at_eyes(session), "no chunk is loaded yet");
    let eye = BlockPos::containing(session.player.eye_pos());
    let land = Chunk::new(eye.chunk(), DimensionHeights::OVERWORLD);
    session.world.insert_terrain(land);
    assert!(land_at_eyes(session));
    session.player.body.pos.x += 10_000.0;
    assert!(!land_at_eyes(session), "he is far away now");
    drop(game);
    std::fs::remove_dir_all(&root).expect("the test folder goes");
  }

  #[test]
  fn civil_date_of_the_epoch_and_of_2024() {
    assert_eq!(civil_from_days(0), (1970, 1, 1));
    assert_eq!(civil_from_days(19_723), (2024, 1, 1));
  }

  #[test]
  fn stamp_formats_the_utc_time() {
    let at = UNIX_EPOCH + Duration::from_secs(19_723 * 86_400 + 3_723);
    assert_eq!(stamp(at), "2024-01-01_01.02.03");
  }

  #[test]
  fn canvas_units_divide_the_framebuffer() {
    assert_eq!(canvas_units(854, 2), 427);
    assert_eq!(canvas_units(320, 1), 320);
  }

  #[test]
  fn stage21_a_window_with_a_zero_side_has_nothing_to_show_in() {
    assert!(has_area(PhysicalSize::new(854, 480)));
    assert!(has_area(PhysicalSize::new(1, 1)));
    assert!(!has_area(PhysicalSize::new(0, 480)));
    assert!(!has_area(PhysicalSize::new(854, 0)));
    assert!(!has_area(PhysicalSize::new(0, 0)));
  }
}
