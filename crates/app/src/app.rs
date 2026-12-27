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
use haiku_game::{Game, InputEvent, Key, Settings, WorldCounts};
use haiku_render::{
  write_png, RenderParts, RenderSettings, Renderer, Scene, Shown, Skin,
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
use crate::hud_bridge::hud_state;
use crate::key_map::{key_of_button, key_of_physical};
use crate::skin_fetch::load_skin;
use crate::texture_setup::{
  apply_armour, apply_mob_looks, apply_mob_skins, load_textures,
};
use crate::ui_bridge::paint_frame;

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

/// The colour behind the screens that have no world. Own value, R129.
const BACKGROUND: Rgb = Rgb::from_hex(0x000000);

/// The time between redraws, about 60 per second. Own value, R129.
const FRAME_INTERVAL: Duration = Duration::from_micros(16_667);

/// The wall time that the main-thread chunk work of one tick may take in
/// the window, once each of its steps has done one item (lag stage 24).
/// APPROX: our own tunable, since the game rules give no such limit. 4 ms
/// is a quarter of the 16.7 ms between two redraws, so a tick that loads
/// chunks leaves most of a frame to the rest of the tick and the drawing.
/// It is a first value and not a measured one: the chunk step timers of
/// the lag log are there to tune it.
const CHUNK_BUDGET: Duration = Duration::from_millis(4);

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
  /// The next time a redraw is requested.
  next_frame: Instant,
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
      next_frame: now,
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
      render_settings(&self.game.settings),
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
    renderer.set_sky_art(textures.sky.clone());
    renderer.set_armour_looks(textures.armour_looks);
    renderer.set_skin(self.player_skin());
    if self.cpu_present {
      renderer
        .use_gpu()
        .map_err(|err| window_error("starting the GPU renderer", err))?;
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
    let (fb_w, fb_h) = renderer.frame_size();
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
  /// down when it asked to quit, and keeps the cursor state in step.
  fn settle(
    &mut self,
    event_loop: &ActiveEventLoop,
    result: Result<(), AppError>,
  ) {
    if self.stopped {
      return;
    }
    let outcome = result.and_then(|()| self.sync_cursor());
    match outcome {
      Err(err) => self.stop(event_loop, Some(err)),
      Ok(()) if self.game.wants_quit() => {
        let shut = self.game.shutdown().map_err(AppError::Game);
        self.stop(event_loop, shut.err());
      }
      Ok(()) => {}
    }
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
  /// at once. The game takes the framebuffer size.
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
    let (fb_w, fb_h) = renderer.frame_size();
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

  /// Handles the cursor, sent to the game in canvas units.
  fn cursor(
    &mut self,
    position: PhysicalPosition<f64>,
  ) -> Result<(), AppError> {
    let window = self.window.as_ref().expect(NOT_STARTED);
    let size = window.inner_size();
    if size.width == 0 || size.height == 0 {
      return Ok(());
    }
    let renderer = self.renderer.as_ref().expect(NOT_STARTED);
    let (fb_w, fb_h) = renderer.frame_size();
    let gui = f64::from(self.game.gui_scale(fb_w, fb_h));
    let x = position.x * f64::from(fb_w) / f64::from(size.width) / gui;
    let y = position.y * f64::from(fb_h) / f64::from(size.height) / gui;
    self.send(InputEvent::Cursor { x, y })
  }

  /// Keeps the renderer and the game in step before the game's frame: a
  /// new world starts with no meshes of the old one, and the game's
  /// loading screen waits for the terrain the last frame built (R139).
  fn sync_world_gate(&mut self) {
    let serial = self.game.session_serial();
    let renderer = self.renderer.as_mut().expect(NOT_STARTED);
    if serial != self.world_serial {
      self.world_serial = serial;
      renderer.begin_world();
    }
    self.game.set_terrain_built(renderer.terrain_built());
    self.game.set_terrain_progress(renderer.terrain_progress());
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
  /// frame at frame size, as before.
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
    self.game.frame(now).map_err(AppError::Game)?;
    let renderer = self.renderer.as_mut().expect(NOT_STARTED);
    for pos in self.game.drain_unloaded() {
      renderer.forget_chunk(pos);
    }
    renderer.set_settings(render_settings(&self.game.settings));
    let (fb_w, fb_h) = renderer.frame_size();
    let gui = self.game.gui_scale(fb_w, fb_h);
    let canvas_w = canvas_units(fb_w, gui);
    let canvas_h = canvas_units(fb_h, gui);
    let ui = self.game.ui_frame(canvas_w, canvas_h);
    let hud = hud_state(&self.game, self.fps);
    let render_started = Instant::now();
    // Terrain loads on worker threads, so the first frames can come before
    // the chunk under the eyes exists. The renderer requires that chunk, so
    // until it arrives only the loading screen is drawn (spec 12.2.6).
    let loaded = self.game.session().filter(|session| {
      let eye = BlockPos::containing(session.player.eye_pos());
      session.world.biome(eye).is_some()
    });
    // The world's timing is None on the loading screen, which draws no
    // world. The painting is timed from its start: the HUD and the GUI of
    // either screen, with the emptying of the overlay they are painted
    // into.
    let (world_timing, painting_started) = match loaded {
      Some(session) => {
        let scene = Scene {
          world: &session.world,
          player: &session.player,
          entities: &session.entities,
          block_entities: &session.block_entities,
          partial_tick: self.game.partial_tick(now),
          target: session.target,
          show_hitboxes: self.game.hitboxes_shown(),
          show_chunk_borders: self.game.chunk_borders_shown(),
          hide_hand: self.game.hand_hidden(),
          seconds: self.started.elapsed().as_secs_f64(),
          portal: session.portal_progress(),
        };
        let world = renderer.draw_world(&scene);
        let hud_started = Instant::now();
        renderer.draw_hud(&scene, &hud, gui);
        paint_frame(&mut renderer.gui(gui), &ui, Some(&session.player));
        (Some(world), hud_started)
      }
      None => {
        let gui_started = Instant::now();
        renderer.clear_gui_background(BACKGROUND);
        paint_frame(&mut renderer.gui(gui), &ui, None);
        (None, gui_started)
      }
    };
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
      // The loading screen records no parts, so the steps of its
      // composite stay in its HUD time: the readback when it was read
      // back, and the overlay upload of its showing.
      None => painted + upload,
    };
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

  /// Counts one drawn frame and updates the frame rate once per span.
  fn count_frame(&mut self, now: Instant) {
    self.fps_frames += 1;
    let span = now.duration_since(self.fps_since);
    if span >= FPS_SPAN {
      self.fps = self.fps_frames as f32 / span.as_secs_f32();
      self.fps_frames = 0;
      self.fps_since = now;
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
    if now >= self.next_frame {
      self.next_frame = now + FRAME_INTERVAL;
      if let Some(window) = self.window.as_ref() {
        window.request_redraw();
      }
    }
    event_loop.set_control_flow(ControlFlow::WaitUntil(self.next_frame));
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

/// The render options of the game settings, with the window's fade.
fn render_settings(settings: &Settings) -> RenderSettings {
  RenderSettings {
    fov_degrees: settings.fov_degrees,
    render_distance: settings.render_distance,
    view_bobbing: settings.view_bobbing,
    fov_effects: settings.fov_effects,
    damage_tilt: settings.damage_tilt,
    smooth_lighting: settings.smooth_lighting,
    fancy_clouds: settings.fancy_clouds,
    gamma: settings.gamma,
    render_scale: settings.render_scale,
    chunk_fade_seconds: CHUNK_FADE_SECONDS,
    main_hand: settings.main_hand,
  }
}

/// The canvas size in units for a framebuffer side and a GUI scale.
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
