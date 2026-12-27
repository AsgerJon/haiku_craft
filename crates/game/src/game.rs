//! Game: screens, settings, and the optional session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;
use std::hash::{BuildHasher, Hasher};
use std::rc::Rc;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::Content;
use haiku_core::{
  mix64, BlockPos, ChunkPos, Rgb, Rng, VersionInfo, WorldSeed, TICK_MILLIS,
};
use haiku_gen::Generator;
use haiku_items::{
  BlockEntity, ClickAction, Hand, Menu, SignSide, SlotRef, SIGN_LINES,
};
use haiku_player::{GameMode, MainHand, Perspective, Player, PlayerInput};
use haiku_save::{
  LevelData, SaveError, SaveLayout, VersionCheck, WorldSave, WorldSummary,
};
use haiku_world::{Clock, Difficulty, GameRules, Weather};

use crate::action::Action;
use crate::chat::{Chat, SCROLL_STEP};
use crate::clipboard::{Clipboard, MemoryClipboard};
use crate::command::Command;
use crate::command_error::CommandError;
use crate::command_output::CommandOutput;
use crate::container_drag::ContainerDrag;
use crate::container_input::mark_dragged;
use crate::create_world_options::CreateWorldOptions;
use crate::creative_list::CreativeList;
use crate::debug_option::DebugOption;
use crate::debug_overlay::DebugOverlay;
use crate::game_config::GameConfig;
use crate::game_error::GameError;
use crate::input_event::InputEvent;
use crate::key::Key;
use crate::key_bindings::KeyBindings;
use crate::perf_counter::Counter;
use crate::perf_counters::PerfCounters;
use crate::perf_counts::Counts;
use crate::perf_log::{PerfLog, ENV_VAR, SUMMARY_INTERVAL};
use crate::perf_phase::Phase;
use crate::permission_level::PermissionLevel;
use crate::screen::Screen;
use crate::screen_layout::{ScreenLayout, CHAT_LINE_H};
use crate::session::Session;
use crate::text_edit::{Modifiers, TextEdit, MAX_FIELD_CHARS};
use crate::settings::{
  fov_effects_from_fraction, Settings, MAX_FOV, MAX_RENDER_DISTANCE,
  MAX_SIMULATION_DISTANCE, MIN_FOV, MIN_RENDER_DISTANCE,
  MIN_SIMULATION_DISTANCE,
};
use crate::ui_frame::UiFrame;
use crate::ui_prim::UiPrim;
use crate::use_sample::UseSample;
use crate::use_trace::UseTrace;
use crate::world_counts::WorldCounts;
use crate::world_info::{detail_lines, list_lines, now_ms};

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The options file under the game folder (architecture section 7).
pub const OPTIONS_FILE: &str = "options.txt";

/// The most ticks one frame runs; the rest of a backlog is dropped
/// (architecture section 6, Spec 11.2.2).
pub const MAX_TICKS_PER_FRAME: u32 = 10;

/// The length of one tick (L5075).
const TICK_DURATION: Duration = Duration::from_millis(TICK_MILLIS);

/// The ticks per second a healthy game reports (L5075).
const TICK_RATE: f64 = 1000.0 / TICK_MILLIS as f64;

/// The double-tap window for sprint and for flight, in ticks (L5800).
const DOUBLE_TAP_TICKS: u64 = 7;

/// The ticks between two placings while the use action stays held and
/// is bound to a mouse button: 5 blocks a second (R562; the owner's
/// issue right_click, the spec gives no rate). APPROX: 5 a second is
/// taken as one placing every fourth tick of the 20 a second (L23).
const MOUSE_USE_REPEAT_TICKS: u32 = 4;

/// The ticks between two placings while the use action stays held and
/// is bound to a keyboard key: 20 blocks a second, one on every tick
/// (R562; the owner's issue right_click, the spec gives no rate).
/// APPROX: 20 a second is taken as one placing on every tick (L23).
const KEY_USE_REPEAT_TICKS: u32 = 1;

/// The window in which a second click on the same world row opens it.
///
/// APPROX: the spec gives no double-click time for the world list; the
/// issue select_world asks for a double click to load the world. Half a
/// second is our choice.
const WORLD_DOUBLE_CLICK: Duration = Duration::from_millis(500);

/// The loading status while the spawn terrain generates. Own text, R139.
const LOADING_TERRAIN: &str = "Loading terrain...";

/// The loading status while the generated terrain is meshed. Own text,
/// R139.
const BUILDING_TERRAIN: &str = "Building terrain...";

/// The highest pitch the player can look, in degrees. The spec gives no
/// look limit, so this is our own value (R126).
const PITCH_LIMIT: f32 = 90.0;

/// The ticks a selected item name stays on screen (L5567).
const HELD_NAME_TICKS: u64 = 40;

/// The width of the chat window in canvas units (L5663).
const CHAT_WIDTH: i32 = 320;

/// The chat lines shown with the chat closed: the 70 unit unfocused
/// height (L5663) over the drawn line pitch (R113).
const CHAT_CLOSED_LINES: usize = (70 / CHAT_LINE_H) as usize;

/// The chat lines shown with the chat open: the 180 unit focused height
/// (L5663) over the drawn line pitch (R113).
const CHAT_OPEN_LINES: usize = (180 / CHAT_LINE_H) as usize;

/// The smallest canvas width in units (L5409).
const MIN_CANVAS_W: u32 = 320;

/// The smallest canvas height in units (L5409).
const MIN_CANVAS_H: u32 = 240;

/// The framebuffer before the window reports its size, at GUI scale 1
/// (L5409).
const START_FRAMEBUFFER: (u32, u32) = (320, 240);

/// The command names offered as suggestions, in `Command::parse` order
/// (L4293, L4295).
const COMMAND_NAMES: [&str; 18] = [
  "seed",
  "time",
  "weather",
  "gamemode",
  "difficulty",
  "gamerule",
  "give",
  "clear",
  "kill",
  "xp",
  "tp",
  "summon",
  "say",
  "setblock",
  "fill",
  "effect",
  "locate",
  "stronghold",
];

/// The lines of the F3 shortcut list (12.10.2; R113).
const SHORTCUTS: [&str; 4] = [
  "F3 + B: hitboxes, F3 + G: chunk borders",
  "F3 + D: clear chat, F3 + H: advanced tooltips",
  "F3 + N: Spectator, F3 + P: pause on focus loss",
  "F3 + Q: this list",
];

/// The colour of a suggestion in the chat popup (R113).
const SUGGESTION_RGB: Rgb = Rgb::from_hex(0x00FF_FFFF);

/// The colour of a notice shown on a menu (R113).
const NOTICE_RGB: Rgb = Rgb::from_hex(0x00FF_5555);

/// The left edge of a notice on a menu, in canvas units (R113).
const NOTICE_X: i32 = 8;

/// The distance of a notice above the bottom edge, in canvas units
/// (R113).
const NOTICE_ABOVE_BOTTOM: i32 = 24;

/// The chat line of a player who may not change his game mode. Own text,
/// after that of the game mode switcher (L5620; R572).
const NO_MODE_PERMISSION: &str =
  "Unable to change the game mode; no permission";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The running game: settings, key bindings, chat, and the open world
/// (architecture 3.10).
///
/// The input fields are written by `handle_input` and read by `tick`:
/// `held` holds the actions whose keys are down, `pressed` the actions
/// that went down since the last tick, and the mouse counts are summed
/// until the next tick. `screens` is the stack of menus on top of the
/// world; an empty stack means the player is in the world.
#[derive(Debug)]
pub struct Game {
  /// The options (12.9), read from and written to `options.txt`.
  pub settings: Settings,
  /// The folders and thread count.
  pub(crate) config: GameConfig,
  /// The catalog every world reads.
  pub(crate) content: &'static Content,
  /// The sound handle, given to each session (R385). It is the one the
  /// app opened, so the device stays open for the whole run.
  pub(crate) audio: Rc<Audio>,
  /// The key bindings (12.10.1).
  pub(crate) bindings: KeyBindings,
  /// The chat history and the input line (12.7).
  pub(crate) chat: Chat,
  /// The open world, if any.
  pub(crate) session: Option<Session>,
  /// Counts the worlds opened and the dimension changes, so the app can
  /// tell a new world (R139, R249).
  session_serial: u64,
  /// The session's dimension change count last seen (R249).
  seen_travels: u64,
  /// Whether the renderer has built every section in range, which the
  /// loading screen waits for (R139).
  terrain_built: bool,
  /// The share of the terrain meshed, shown by the loading bar (R143).
  terrain_progress: f32,
  /// The wall time that the main-thread chunk work of one tick may take
  /// during play, or `None` for no limit (lag stage 24). `tick` hands it
  /// to the session, except while the loading screen is up.
  chunk_budget: Option<Duration>,
  /// The menus open on top of the game, first to last.
  pub(crate) screens: Vec<Screen>,
  /// The saved worlds, as read when Select World last refreshed.
  pub(crate) worlds: Vec<WorldSummary>,
  /// The error a menu shows under its buttons, if any.
  pub(crate) notice: Option<String>,
  /// Actions whose keys are down now.
  pub(crate) held: HashSet<Action>,
  /// Actions whose keys went down since the last tick.
  pub(crate) pressed: HashSet<Action>,
  /// Horizontal mouse motion since the last tick, in mouse counts.
  pub(crate) mouse_dx: f64,
  /// Vertical mouse motion since the last tick, in mouse counts.
  pub(crate) mouse_dy: f64,
  /// The yaw the player looks along, in degrees.
  pub(crate) yaw: f32,
  /// The pitch the player looks along, in degrees.
  pub(crate) pitch: f32,
  /// The time of the last frame.
  pub(crate) last_frame: Option<Instant>,
  /// Time not yet turned into ticks.
  pub(crate) tick_accum: Duration,
  /// The tick of the last forward press, for the sprint double tap.
  pub(crate) last_forward_tap: Option<u64>,
  /// The tick of the last jump press, for the flight double tap.
  pub(crate) last_jump_tap: Option<u64>,
  /// Whether a forward double tap holds the sprint on.
  pub(crate) sprint_latch: bool,
  /// The world row of the last click on Select World, and when it came,
  /// for the double click that opens the world (issue select_world).
  pub(crate) last_world_click: Option<(usize, Instant)>,
  /// The clipboard that copy, cut and paste use (issue cua).
  pub(crate) clipboard: Box<dyn Clipboard>,
  /// The cursor position in canvas units.
  pub(crate) cursor: (i32, i32),
  /// The framebuffer size in pixels, from the last resize. The canvas is
  /// this over the GUI scale, which the settings change at any time (R165).
  pub(crate) framebuffer: (u32, u32),
  /// The mouse drag in an open container, if one is held (R174).
  pub(crate) drag: Option<ContainerDrag>,
  /// Whether a Shift key is held, for shift clicks (R174).
  pub(crate) shift_down: bool,
  /// Whether a Control key is held, for the whole-stack drop (R174).
  pub(crate) control_down: bool,
  /// The slot picked up last by a left press, and the tick, for double
  /// clicks (R174).
  pub(crate) last_pickup: Option<(u64, usize)>,
  /// The largest GUI scale the window fits, from the last resize.
  pub(crate) max_gui_scale: u32,
  /// Whether F2 asked for a screenshot.
  pub(crate) screenshot: bool,
  /// Whether F1 hid the HUD.
  pub(crate) hud_hidden: bool,
  /// Whether F3 went down in the world and no chord used it since, so
  /// that its release opens the Debug window (R545).
  pub(crate) debug_armed: bool,
  /// Whether F3 with B shows the entity hitboxes.
  pub(crate) hitboxes: bool,
  /// Whether F3 with G shows the chunk borders.
  pub(crate) chunk_borders: bool,
  /// Whether the window asked to quit and the app should exit.
  pub(crate) quit: bool,
  /// The item name and display name of the main hand, when it holds
  /// one.
  pub(crate) held_key: Option<(&'static str, &'static str)>,
  /// The game tick the main hand last changed item on.
  pub(crate) held_since: u64,
  /// Whether the next typed character is the one that opened the chat,
  /// which the window sends right after the key went down.
  pub(crate) skip_text: bool,
  /// The time the game started, for the panorama.
  pub(crate) started: Instant,
  /// The timers and counters of the frame loop, for the lag log (stage
  /// 10a). The open session keeps the timers of its own ticks.
  perf: PerfCounters,
  /// The lag log, while it is open (stage 10a).
  perf_log: Option<PerfLog>,
  /// Whether the lag log was tried, which happens once, at the first
  /// world open of the run (stage 10a).
  perf_started: bool,
  /// When the last lag log summary was due (stage 10a).
  perf_summary_at: Instant,
  /// The GPU that the lag log header names, as the app reports it once the
  /// renderer starts, or `None` for a CPU or headless run (stage 10b).
  gpu_label: Option<String>,
  /// The trace that decides when a `USE` line is due (stage 13).
  use_trace: UseTrace,
  /// The chunk section meshes held when the last drawn world was drawn,
  /// which the lag log header takes (stage 13).
  meshes_held: u32,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Game {
  /// A game with the options of `config.game_dir` (missing file: the
  /// defaults). The title screen is open. `audio` is the sound handle
  /// every session plays its footsteps through (R385); a headless run
  /// gives `Audio::silent()`.
  ///
  /// # Errors
  ///
  /// `GameError::InvalidOptions` for a bad thread count, and the
  /// `Io` and `Settings` errors of reading `options.txt`.
  pub fn new(
    config: GameConfig,
    content: &'static Content,
    audio: Audio,
  ) -> Result<Game, GameError> {
    config.validate()?;
    let mut bindings = KeyBindings::new();
    let path = config.game_dir.join(OPTIONS_FILE);
    let settings = Settings::load(&path, &mut bindings)?;
    Ok(Game {
      settings,
      config,
      content,
      audio: Rc::new(audio),
      bindings,
      chat: Chat::new(),
      session: None,
      session_serial: 0,
      seen_travels: 0,
      terrain_built: true,
      terrain_progress: 0.0,
      chunk_budget: None,
      screens: vec![Screen::Title {
        splash: String::new(),
      }],
      worlds: Vec::new(),
      notice: None,
      held: HashSet::new(),
      pressed: HashSet::new(),
      mouse_dx: 0.0,
      mouse_dy: 0.0,
      yaw: 0.0,
      pitch: 0.0,
      last_frame: None,
      tick_accum: Duration::ZERO,
      last_forward_tap: None,
      last_jump_tap: None,
      sprint_latch: false,
      last_world_click: None,
      clipboard: Box::new(MemoryClipboard::default()),
      cursor: (0, 0),
      framebuffer: START_FRAMEBUFFER,
      drag: None,
      shift_down: false,
      control_down: false,
      last_pickup: None,
      max_gui_scale: 1,
      screenshot: false,
      hud_hidden: false,
      debug_armed: false,
      hitboxes: false,
      chunk_borders: false,
      quit: false,
      held_key: None,
      held_since: 0,
      skip_text: false,
      started: Instant::now(),
      perf: PerfCounters::new(),
      perf_log: None,
      perf_started: false,
      perf_summary_at: Instant::now(),
      gpu_label: None,
      use_trace: UseTrace::new(),
      meshes_held: 0,
    })
  }

  /// Runs the ticks that are due at `now`, at most `MAX_TICKS_PER_FRAME`.
  ///
  /// Nothing runs without a session or while the session is paused, and
  /// the time of those frames is not banked. Returns the ticks run.
  ///
  /// # Errors
  ///
  /// Whatever a tick returns.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks during a tick (see `Session::tick`).
  pub fn frame(&mut self, now: Instant) -> Result<u32, GameError> {
    let elapsed = match self.last_frame {
      Some(prev) => now.saturating_duration_since(prev),
      None => Duration::ZERO,
    };
    self.last_frame = Some(now);
    self.perf.add(Counter::Frames, 1);
    self.perf.note_frame_gap(elapsed);
    let run = self.run_due_ticks(elapsed)?;
    self.write_perf_summary(now);
    Ok(run)
  }

  /// Runs the ticks that `elapsed` makes due, at most
  /// `MAX_TICKS_PER_FRAME`, and notes the lag the frame leaves. Returns
  /// the ticks run, and counts them and the dropped ones (stage 10a).
  ///
  /// # Errors
  ///
  /// Whatever a tick returns.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks during a tick (see `Session::tick`).
  fn run_due_ticks(&mut self, elapsed: Duration) -> Result<u32, GameError> {
    let running = self.session.as_ref().is_some_and(|s| !s.paused);
    if !running {
      self.tick_accum = Duration::ZERO;
      return Ok(0);
    }
    self.tick_accum += elapsed;
    let per_tick = TICK_DURATION.as_nanos();
    let due = self.tick_accum.as_nanos() / per_tick;
    let run = due.min(u128::from(MAX_TICKS_PER_FRAME));
    let dropped = due - run;
    for _ in 0..run {
      self.tick()?;
    }
    let ran = u32::try_from(run).expect("run is at most 10");
    self.tick_accum = if dropped > 0 {
      Duration::ZERO
    } else {
      self.tick_accum - TICK_DURATION * ran
    };
    let dropped = u32::try_from(dropped.min(u128::from(u32::MAX)))
      .expect("clamped to u32");
    self.perf.add(Counter::Ticks, u64::from(ran));
    self.perf.add(Counter::DroppedTicks, u64::from(dropped));
    let warning = match self.session.as_mut() {
      Some(session) => {
        let stats = session.stats_mut();
        stats.note_frame(dropped);
        if stats.take_warning() {
          Some(stats.lag())
        } else {
          None
        }
      }
      None => None,
    };
    if let Some(lag) = warning {
      self.system_message(format!("Cannot keep up: {lag} ticks behind"));
    }
    Ok(ran)
  }

  /// Runs one tick: builds the input from the key states and mouse
  /// counts since the last tick, then ticks the session.
  ///
  /// A paused session returns `Ok` without ticking (R71). The session
  /// ticks under the chunk budget of `set_chunk_budget`, or under none
  /// while the loading screen is up (lag stage 24). After the tick the
  /// chat ages, the held item is tracked, and the loading and death
  /// screens follow the player.
  ///
  /// # Errors
  ///
  /// `GameError::NoSession` when no world is open, and whatever
  /// `Session::tick` returns.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks during the tick.
  pub fn tick(&mut self) -> Result<(), GameError> {
    let now = match self.session.as_ref() {
      None => return Err(GameError::NoSession),
      Some(session) if session.paused => return Ok(()),
      Some(session) => session.world.game_time,
    };
    // R538, R572: a portal or a respawn that set the player down facing a
    // way, in the last tick or since, turns the look this input carries.
    // A respawn gives the pitch too.
    let facing = self.session.as_mut().and_then(Session::take_facing);
    if let Some((yaw, pitch)) = facing {
      self.yaw = yaw;
      if let Some(pitch) = pitch {
        self.pitch = pitch;
      }
    }
    let input_started = Instant::now();
    let input = self.player_input(now);
    let input_time = input_started.elapsed();
    let chunk_budget = self.session_chunk_budget();
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    session.chunk_budget = chunk_budget;
    let lines = session.tick_with_input_time(&input, input_time)?;
    // R554: a boat turns its rider's look with it.
    self.yaw += session.player.take_turned();
    self.note_slow_tick();
    self.note_use(&input);
    for line in lines {
      self.chat.push_line(line, true);
    }
    self.chat.tick();
    self.pressed.clear();
    self.track_held_item();
    self.sync_screens()
  }

  /// Records the render time and the whole frame time of a frame that the
  /// app has drawn (stage 10a). The app calls it once per frame, after
  /// `frame`, so the figures in a summary are those of the frames before
  /// it.
  pub fn record_frame_times(&mut self, render: Duration, frame: Duration) {
    self.perf.record(Phase::FrameRender, render);
    self.perf.record(Phase::FrameTotal, frame);
  }

  /// Records the parts of a frame that drew a world (stage 10b): the
  /// world, the entities, the main thread's mesh build, and the number of
  /// chunk section meshes the workers finished. The app calls it only for
  /// a frame that drew the world, so the loading screen adds no zeros.
  ///
  /// `counts` are the draw, section, and mesh counts of the same frame
  /// (stage 13). The draws, sections, and culled sections add to the span,
  /// and the meshes held are kept as the last value seen.
  pub fn record_world_times(
    &mut self,
    world: Duration,
    entities: Duration,
    mesh_build: Duration,
    meshes_built: u64,
    counts: WorldCounts,
  ) {
    self.perf.record(Phase::RenderWorld, world);
    self.perf.record(Phase::RenderEntities, entities);
    self.perf.record(Phase::MeshBuild, mesh_build);
    self.perf.add(Counter::MeshBuilds, meshes_built);
    self.perf.add(Counter::RenderDraws, u64::from(counts.draws));
    self.perf.add(Counter::SectionsDrawn, u64::from(counts.sections));
    self.perf.add(Counter::SectionsCulled, u64::from(counts.culled));
    self.meshes_held = counts.meshes_held;
  }

  /// Records the steps inside the world's drawing of a frame (lag stage
  /// 17): the upload of the batches, the submit of the render pass, the
  /// readback of the colour, and the first-person hand. The app calls it
  /// with `record_world_times`, for a frame that drew the world.
  pub fn record_world_parts(
    &mut self,
    upload: Duration,
    submit: Duration,
    readback: Duration,
    hand: Duration,
  ) {
    self.perf.record(Phase::RenderUpload, upload);
    self.perf.record(Phase::RenderSubmit, submit);
    self.perf.record(Phase::RenderReadback, readback);
    self.perf.record(Phase::RenderHand, hand);
  }

  /// Records the scaling of a frame into the window and its present (lag
  /// stage 17), which the loading screen also does.
  pub fn record_present_time(&mut self, present: Duration) {
    self.perf.record(Phase::Present, present);
  }

  /// Records the HUD and GUI painting of a frame (stage 10b), which the
  /// loading screen also does.
  pub fn record_hud_time(&mut self, hud: Duration) {
    self.perf.record(Phase::RenderHud, hud);
  }

  /// Sets the GPU that the lag log header names (stage 10b). The app
  /// calls it once the renderer starts; `None` means the CPU draws.
  pub fn set_gpu_label(&mut self, label: Option<String>) {
    self.gpu_label = label;
  }

  /// The fraction of the next tick that has passed at `now`, in 0 to 1.
  ///
  /// Zero without a running session.
  pub fn partial_tick(&self, now: Instant) -> f32 {
    let running = self.session.as_ref().is_some_and(|s| !s.paused);
    let Some(prev) = self.last_frame else {
      return 0.0;
    };
    if !running {
      return 0.0;
    }
    let pending = self.tick_accum + now.saturating_duration_since(prev);
    let fraction = pending.as_secs_f64() / TICK_DURATION.as_secs_f64();
    fraction.clamp(0.0, 1.0) as f32
  }

  /// Applies one input event from the window (architecture 3.10).
  ///
  /// With no menu open, keys act on the world through the bindings. With
  /// a menu open, keys and clicks act on that menu, and the world is
  /// still. Errors a menu can show, such as a locked world, appear on the
  /// menu and do not return.
  ///
  /// # Errors
  ///
  /// The errors a menu cannot show, such as an I/O failure while saving.
  ///
  /// # Panics
  ///
  /// When a container's slots disagree with the slots it draws.
  pub fn handle_input(
    &mut self,
    event: InputEvent,
  ) -> Result<(), GameError> {
    match event {
      InputEvent::KeyDown { key, repeat } => {
        self.track_modifier(key, true);
        self.key_down(key, repeat)
      }
      InputEvent::KeyUp(key) => {
        self.track_modifier(key, false);
        self.key_up(key);
        self.debug_release(key)?;
        self.container_release(key)
      }
      InputEvent::Text(c) => {
        self.text(c);
        Ok(())
      }
      InputEvent::MouseMove { dx, dy } => {
        if self.mouse_grabbed() {
          self.mouse_dx += dx;
          self.mouse_dy += dy;
        }
        Ok(())
      }
      InputEvent::Cursor { x, y } => {
        self.cursor = (x.round() as i32, y.round() as i32);
        self.container_drag_moved()
      }
      InputEvent::Wheel(notches) => self.wheel(notches),
      InputEvent::FocusLost => self.focus_lost(),
      InputEvent::Resized { width, height } => {
        self.resized(width, height);
        Ok(())
      }
      InputEvent::CloseRequested => self.close_requested(),
    }
  }

  /// The drawing of the menu on top, or an empty frame in the world.
  ///
  /// A canvas smaller than 320 by 240 units, as of a window that is
  /// tiled very small or minimised, gives the drawing for one of 320 by
  /// 240, whose right and bottom parts lie outside the window (R572).
  pub fn ui_frame(&self, canvas_w: i32, canvas_h: i32) -> UiFrame {
    let Some(top) = self.screens.last() else {
      return UiFrame::new();
    };
    let (canvas_w, canvas_h) = layout_canvas(canvas_w, canvas_h);
    let layout = ScreenLayout::new(
      (canvas_w, canvas_h),
      self.cursor,
      self.session.is_some(),
      self.started.elapsed().as_secs_f32(),
    );
    let mut frame = match top {
      Screen::Title { splash } => layout.title(splash, &version_text()),
      Screen::SelectWorld {
        search,
        selected,
        scroll,
      } => {
        let rows: Vec<Vec<String>> = self
          .filtered_worlds(search.text())
          .iter()
          .map(list_lines)
          .collect();
        layout.select_world(search, *selected, *scroll, &rows)
      }
      Screen::CreateWorld {
        options,
        tab,
        name,
        seed,
      } => layout.create_world(options, *tab, name, seed),
      Screen::EditWorld { folder, name } => {
        let details = self
          .worlds
          .iter()
          .find(|world| world.folder == *folder)
          .map_or_else(Vec::new, detail_lines);
        layout.edit_world(name, &details)
      }
      Screen::ConfirmDelete { folder } => layout.confirm_delete(folder),
      Screen::Loading { status, progress } => {
        layout.loading(status, *progress)
      }
      Screen::Pause => layout.pause(),
      Screen::WorldOptions => {
        let session = self
          .session
          .as_ref()
          .expect("the world options open only in a world");
        layout.world_options(
          session.world.difficulty,
          session.player.game_mode,
          self.may_change_mode(),
        )
      }
      Screen::Options => layout.options(
        &self.settings,
        self.session.as_ref().map(|s| s.world.difficulty),
        self.max_gui_scale,
      ),
      Screen::Skin => layout.skin(&self.settings),
      Screen::Debug => layout.debug(&self.settings.debug),
      Screen::Controls { scroll, listening } => {
        layout.controls(&self.settings, &self.bindings, *scroll, *listening)
      }
      Screen::Death {
        score,
        ticks_dead,
        message,
      } => layout.death(*score, *ticks_dead, message),
      Screen::Chat => {
        let history: Vec<String> = self
          .chat_rows(CHAT_OPEN_LINES, true)
          .into_iter()
          .map(|(text, _, _)| text)
          .collect();
        let suggestions = self.chat_suggestions();
        layout.chat(
          &self.chat.input(),
          self.chat.cursor(),
          self.chat.selection(),
          &history,
          &suggestions,
          self.chat.highlight_in(suggestions.len()),
        )
      }
      Screen::Container => {
        let session = self
          .session
          .as_ref()
          .expect("the container screen opens only in a world");
        let menu = session
          .player
          .menu
          .as_ref()
          .expect("the container screen shows an open menu");
        let inv = &session.player.inventory;
        let entities = &session.block_entities;
        // R561: the inventory of a Creative player is the Survival
        // Inventory tab, with the two tabs above the window.
        if self.on_survival_tab() {
          layout.survival_tab(menu, inv, entities, self.content)
        } else {
          layout.container(menu, inv, entities, self.content)
        }
      }
      Screen::SignEdit { pos, side, line } => {
        let lines = self.sign_lines(*pos, *side);
        layout.sign_edit(&lines, *line)
      }
      Screen::ConfirmQuit => layout.confirm_quit(),
      Screen::NewerWorld { folder } => layout.newer_world(folder),
      Screen::CreativeInventory {
        search,
        scroll,
        typing,
      } => {
        let session = self
          .session
          .as_ref()
          .expect("the Item Selection screen opens only in a world");
        let menu = session
          .player
          .menu
          .as_ref()
          .expect("the Item Selection screen shows an open menu");
        let list = CreativeList::new(self.content, search.text(), *scroll);
        let inv = &session.player.inventory;
        layout.creative(menu, inv, self.content, &list, search, *typing)
      }
    };
    // R561: the hotbar row of the Item Selection screen takes the drags
    // of a container.
    let slotted = matches!(
      top,
      Screen::Container | Screen::CreativeInventory { .. }
    );
    if let (true, Some(drag)) = (slotted, self.drag.as_ref()) {
      mark_dragged(&mut frame, drag.slots());
      self.show_drag(&mut frame, drag);
    }
    let shown = self.notice.as_ref();
    let notice = shown.filter(|_| !matches!(top, Screen::Chat));
    if let Some(notice) = notice {
      frame.push(UiPrim::Label {
        x: NOTICE_X,
        y: canvas_h - NOTICE_ABOVE_BOTTOM,
        text: notice.clone(),
        color: NOTICE_RGB,
        shadow: true,
        scale: 1,
      });
    }
    frame
  }

  /// The GUI scale for a framebuffer of the given size (12.1.1).
  ///
  /// Auto (0 in the settings) takes the largest scale whose canvas is at
  /// least 320 by 240 units (L5409). A chosen scale is capped at that
  /// largest scale, and is at least 1.
  pub fn gui_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32 {
    let largest = largest_gui_scale(framebuffer_w, framebuffer_h);
    match self.settings.gui_scale {
      0 => largest,
      wanted => wanted.min(largest),
    }
  }

  /// The open session, if any.
  pub fn session(&self) -> Option<&Session> {
    self.session.as_ref()
  }

  /// The open session, mutably, if any.
  pub fn session_mut(&mut self) -> Option<&mut Session> {
    self.session.as_mut()
  }

  /// Sets the direction the player looks along, in degrees (R542). The
  /// next tick hands it to the player as the mouse would. The pitch is
  /// held within 90 degrees up and down.
  pub fn set_look(&mut self, yaw: f32, pitch: f32) {
    self.yaw = yaw;
    self.pitch = pitch.clamp(-90.0, 90.0);
  }

  /// The chat lines to draw in the world, oldest first, as text, alpha,
  /// and whether the line is a system line.
  ///
  /// A line fades as it ages (L5663). With the chat open there are none:
  /// the chat screen draws the lines itself, opaque and more of them.
  /// Drawn here too, they lay over the screen's own at another height and
  /// neither could be read (R552).
  pub fn chat_lines(&self) -> Vec<(String, f32, bool)> {
    if self.chat_open() {
      return Vec::new();
    }
    self.chat_rows(CHAT_CLOSED_LINES, false)
  }

  /// The newest `count` rows of the chat, oldest first, as text, alpha,
  /// and system flag. Each line breaks to the chat width (L5663). For
  /// the open chat (`open`) a line is opaque and the rows end where the
  /// wheel scrolled to. Otherwise a line fades with its age and the rows
  /// are the newest, whatever the scroll is: the offset outlives the
  /// open chat, and it hid every new line from the HUD (L5663; R564).
  fn chat_rows(&self, count: usize, open: bool) -> Vec<(String, f32, bool)> {
    let lines = if open {
      self.chat.window(count)
    } else {
      self.chat.newest(count)
    };
    let mut rows = Vec::new();
    for line in lines {
      let alpha = if open { 1.0 } else { line.alpha() };
      for row in line.wrap(CHAT_WIDTH) {
        rows.push((row, alpha, line.is_system()));
      }
    }
    let skip = rows.len().saturating_sub(count);
    rows.split_off(skip)
  }

  /// Adds a system line to the chat.
  pub fn system_message(&mut self, text: String) {
    self.chat.push_line(text, true);
  }

  /// The name of the item in the main hand and its alpha, while the name
  /// shows after a change of item (12.5.2).
  ///
  /// The name stays for 40 ticks (L5567) and fades out over them. Empty
  /// hands and spectators show nothing.
  pub fn held_item_name(&self) -> Option<(String, f32)> {
    let session = self.session.as_ref()?;
    // R533: an Ender Compass in the main hand shows its reading in place
    // of its name, at full strength, until the needle is drawn.
    if let Some(reading) = session.held_compass_reading(Hand::Main) {
      return Some((reading.describe(), 1.0));
    }
    let (_, display) = self.held_key?;
    let age = session.world.game_time.saturating_sub(self.held_since);
    if age >= HELD_NAME_TICKS {
      return None;
    }
    let alpha = 1.0 - age as f32 / HELD_NAME_TICKS as f32;
    Some((display.to_string(), alpha))
  }

  /// The classic F3 overlay's left and right text columns (12.11.1).
  ///
  /// Both columns are empty while "Classic overlay" of the Debug window
  /// is off (R545). `fps` comes from the frame
  /// loop; the TPS comes from the tick timing of the session.
  pub fn debug_lines(&self, fps: f32) -> (Vec<String>, Vec<String>) {
    if !self.settings.debug.get(DebugOption::ClassicOverlay) {
      return (Vec::new(), Vec::new());
    }
    let session = self.session.as_ref();
    let tps = match session {
      Some(open) => tps_of(open.stats().average_ms()),
      None => 0.0,
    };
    DebugOverlay::new(self.settings.reduced_debug_info)
      .lines(fps, tps, session)
  }

  /// The lines of the target readout for the top centre of the screen
  /// (R545): the block or creature in the crosshair, as far as the Debug
  /// window ticks it. Empty when no world is open, "Target readout" is
  /// off, or nothing is in reach. The HUD hides it with the rest.
  pub fn target_lines(&self) -> Vec<String> {
    match self.session.as_ref() {
      Some(session) => session.target_lines(&self.settings.debug),
      None => Vec::new(),
    }
  }

  /// Whether F1 hides the HUD (12.5).
  pub fn hud_hidden(&self) -> bool {
    self.hud_hidden
  }

  /// Whether the held item's hand is hidden: with the HUD hidden, or in a
  /// third-person view (12.5).
  pub fn hand_hidden(&self) -> bool {
    self.hud_hidden
      || self
        .session
        .as_ref()
        .is_some_and(|s| s.player.perspective != Perspective::FirstPerson)
  }

  /// Whether the entity hitboxes show (F3 with B, 12.11.2).
  pub fn hitboxes_shown(&self) -> bool {
    self.hitboxes
  }

  /// Whether the chunk borders show (F3 with G, 12.11.2).
  pub fn chunk_borders_shown(&self) -> bool {
    self.chunk_borders
  }

  /// Creates a world from `options`, saves it, and opens it.
  ///
  /// A blank seed draws a random one (1.10.1). An open world is saved
  /// and closed first, and the loading screen shows until the spawn
  /// terrain is ready.
  ///
  /// # Errors
  ///
  /// `GameError::InvalidOptions` for bad options, and `GameError::Save`
  /// when the folder exists or cannot be written.
  ///
  /// # Panics
  ///
  /// When no dry land lies near the origin to take the spawn point.
  pub fn create_world(
    &mut self,
    options: CreateWorldOptions,
  ) -> Result<(), GameError> {
    options.validate()?;
    let WorldSeed(seed) = options.resolve_seed(random_seed());
    let c = self.content;
    let spawn = Generator::new(seed, c).find_spawn();
    let weather = Weather::new(&mut Rng::new(mix64(seed as u64)));
    let now = now_ms();
    let level = LevelData {
      world_name: options.name.clone(),
      seed,
      game_time: 0,
      clock: Clock::new(),
      weather,
      spawn,
      spawn_angle: 0.0,
      default_game_mode: options.game_mode,
      difficulty: options.difficulty,
      difficulty_locked: false,
      commands_allowed: options.commands_allowed,
      rules: GameRules::new(),
      last_played_ms: now,
      created_ms: Some(now),
      version_history: Vec::new(),
      dimension: haiku_core::DimensionId::Overworld,
      portals: Vec::new(),
      strongholds: haiku_save::StrongholdRecord::new(),
    };
    let layout = self.save_layout();
    let folder = match &options.folder {
      Some(folder) => folder.clone(),
      None => layout.unique_folder(&options.name),
    };
    let save = WorldSave::create(&layout, &folder, &level, c)
      .map_err(GameError::Save)?;
    self.open_session(save, level)
  }

  /// Opens the world in `folder` (Spec 12.2.3).
  ///
  /// A world saved by a newer build opens the Newer World screen, which
  /// offers a backup and the load; this call returns `Ok` then.
  ///
  /// # Errors
  ///
  /// `GameError::Save` for a missing, locked, or corrupt world, and
  /// `GameError::InvalidOptions` for a world saved by another release
  /// series.
  ///
  /// # Panics
  ///
  /// When a terrain worker thread cannot start.
  pub fn open_world(&mut self, folder: &str) -> Result<(), GameError> {
    let layout = self.save_layout();
    let (save, level, check) =
      WorldSave::open(&layout, folder, self.content)
        .map_err(GameError::Save)?;
    match check {
      VersionCheck::Current | VersionCheck::Older { .. } => {
        self.open_session(save, level)
      }
      VersionCheck::Newer { .. } => {
        save.close().map_err(GameError::Save)?;
        self.push(Screen::NewerWorld {
          folder: folder.to_string(),
        })
      }
      VersionCheck::Incompatible { series } => {
        save.close().map_err(GameError::Save)?;
        Err(GameError::InvalidOptions(format!(
          "the world was saved by release series {series}"
        )))
      }
    }
  }

  /// Saves and closes the open world, if any (Spec 11.5.3). The title
  /// screen opens afterwards.
  ///
  /// # Errors
  ///
  /// `GameError::NoSession` when no world is open, and `GameError::Save`
  /// when the final save fails.
  ///
  /// # Panics
  ///
  /// When a terrain worker thread panicked.
  pub fn save_and_quit(&mut self) -> Result<(), GameError> {
    let session = self.session.take().ok_or(GameError::NoSession)?;
    self.held_key = None;
    self.screens.clear();
    self.screens.push(Screen::Title {
      splash: String::new(),
    });
    session.close()
  }

  /// Runs one command line in the open world and returns its feedback
  /// (Spec 9.13).
  ///
  /// The line has no leading slash.
  ///
  /// # Errors
  ///
  /// `CommandError::NoWorld` when no world is open, and the errors of
  /// parsing and running the command.
  ///
  /// # Panics
  ///
  /// When the world breaks an invariant a command relies on.
  pub fn run_command(
    &mut self,
    line: &str,
  ) -> Result<CommandOutput, CommandError> {
    let command = Command::parse(line, self.content)?;
    let session = self.session.as_mut().ok_or(CommandError::NoWorld)?;
    command.execute(session)
  }

  /// Whether F2 asked for a screenshot since the last call. Clears the
  /// request.
  pub fn take_screenshot_request(&mut self) -> bool {
    std::mem::take(&mut self.screenshot)
  }

  /// The chunks unloaded since the last call, for the renderer.
  pub fn drain_unloaded(&mut self) -> Vec<ChunkPos> {
    match self.session.as_mut() {
      Some(session) => session.take_unloaded(),
      None => Vec::new(),
    }
  }

  /// How many worlds have been opened, so the app can tell a new one.
  pub fn session_serial(&self) -> u64 {
    self.session_serial
  }

  /// Tells the game how much of the terrain the renderer has meshed, for
  /// the loading bar (R143).
  pub fn set_terrain_progress(&mut self, fraction: f32) {
    self.terrain_progress = fraction.clamp(0.0, 1.0);
  }

  /// Tells the game whether the renderer has built every section in range.
  /// The loading screen of a new world waits for it (R139).
  pub fn set_terrain_built(&mut self, built: bool) {
    self.terrain_built = built;
  }

  /// Sets the wall time that the main-thread chunk work of one tick may
  /// take during play, or `None` for no limit (lag stage 24).
  ///
  /// `None` is the default, with which every tick does all the chunk work
  /// that is ready, as the headless modes need. The window sets a limit,
  /// so that the chunks of a border crossing are spread over several
  /// ticks. The loading screen always runs without a limit.
  pub fn set_chunk_budget(&mut self, budget: Option<Duration>) {
    self.chunk_budget = budget;
  }

  /// The chunk budget that the session's next tick runs under (lag stage
  /// 24): none while the loading screen is anywhere on the screen stack,
  /// since the player waits for the terrain then, and the budget of
  /// `set_chunk_budget` otherwise.
  fn session_chunk_budget(&self) -> Option<Duration> {
    let loading = self
      .screens
      .iter()
      .any(|screen| matches!(screen, Screen::Loading { .. }));
    if loading {
      None
    } else {
      self.chunk_budget
    }
  }

  /// Whether the cursor is captured for looking around: a world is open
  /// and no menu is.
  pub fn mouse_grabbed(&self) -> bool {
    self.session.is_some() && self.screens.is_empty()
  }

  /// Whether the window asked to close, so the app should shut down.
  pub fn wants_quit(&self) -> bool {
    self.quit
  }

  /// Saves the options and the open world before the process exits
  /// (Spec 11.5.3). A failure of one does not keep the other from being
  /// saved; when both fail, the error is that of the world (R572).
  ///
  /// # Errors
  ///
  /// `GameError::Save` or `GameError::Io` when a save fails.
  ///
  /// # Panics
  ///
  /// When a terrain worker thread panicked.
  pub fn shutdown(&mut self) -> Result<(), GameError> {
    let path = self.options_path();
    let saved = self.settings.save(&path, &self.bindings);
    if let Some(session) = self.session.take() {
      session.close()?;
    }
    saved
  }

  /// The options file path.
  fn options_path(&self) -> std::path::PathBuf {
    self.config.game_dir.join(OPTIONS_FILE)
  }

  /// Writes the options file after a tick of the Debug window (R545).
  /// A write that fails does not end the game: the chat says so, and
  /// the choice stays in memory, where the next write takes it, at the
  /// next tick of a row or when the game shuts down (R549).
  ///
  /// APPROX: no document says when the options file is written or what
  /// a failed write does. The write stays on the click (R545), each
  /// failed click gives one system line in words of our own, and no
  /// timer tries again.
  fn keep_debug_options(&mut self) {
    let path = self.options_path();
    if let Err(error) = self.settings.save(&path, &self.bindings) {
      let line = format!("The debug options were not saved: {error}");
      self.chat.push_line(line, true);
    }
  }

  /// The save layout of the configured folders.
  fn save_layout(&self) -> SaveLayout {
    SaveLayout::new(
      self.config.saves_dir.clone(),
      self.config.backups_dir.clone(),
    )
  }

  /// Makes `save` the open world and shows the loading screen, closing
  /// any open world first and dropping every menu.
  fn open_session(
    &mut self,
    save: WorldSave,
    level: LevelData,
  ) -> Result<(), GameError> {
    if let Some(old) = self.session.take() {
      old.close()?;
    }
    let threads = self.config.gen_threads;
    let audio = Rc::clone(&self.audio);
    let mut session =
      Session::create(save, level, self.content, threads, audio)?;
    session.render_distance = self.settings.render_distance;
    session.simulation_distance = self.settings.simulation_distance;
    // The game owns the look, so it takes the one the player was saved
    // with. The mouse counts belong to the world before (R572).
    let (yaw, pitch) = (session.player.body.yaw, session.player.body.pitch);
    self.set_look(yaw, pitch);
    self.mouse_dx = 0.0;
    self.mouse_dy = 0.0;
    self.start_perf_log(&session);
    self.session = Some(session);
    self.session_serial += 1;
    self.seen_travels = 0;
    self.held_key = None;
    self.screens.clear();
    self.screens.push(Screen::Loading {
      status: LOADING_TERRAIN.to_string(),
      progress: 0.0,
    });
    self.sync_pause()
  }

  /// Opens the lag log at the first world open of the run, and writes its
  /// header from the settings of that world (stage 10a).
  ///
  /// `HAIKU_PERF=off` opens no file. A failure is reported once, and the
  /// run goes on without the log.
  fn start_perf_log(&mut self, session: &Session) {
    if self.perf_started {
      return;
    }
    self.perf_started = true;
    let value = std::env::var(ENV_VAR).ok();
    if !PerfLog::env_allows(value.as_deref()) {
      return;
    }
    let difficulty = format!("{:?}", session.world.difficulty);
    let build = VersionInfo::CURRENT.name;
    let opened = PerfLog::open(&self.config.game_dir, build);
    let gpu = self.gpu_label.as_deref();
    let meshes_held = self.meshes_held;
    let opened = opened.and_then(|mut log| {
      log.write_header(
        session.render_distance,
        session.simulation_distance,
        &difficulty,
        gpu,
        meshes_held,
      )?;
      Ok(log)
    });
    match opened {
      Ok(log) => {
        eprintln!("haiku_craft: lag log at {}", log.path().display());
        self.perf_log = Some(log);
        self.perf_summary_at = Instant::now();
        // The frames drawn before the log opened belong to no summary.
        self.perf.take_interval();
      }
      Err(source) => self.perf_failed(source),
    }
  }

  /// Writes a `SUMMARY` and a `COUNTS` line when one is due, and takes the
  /// span that they cover (stage 10a). Nothing happens without a log.
  fn write_perf_summary(&mut self, now: Instant) {
    let due = now.saturating_duration_since(self.perf_summary_at);
    if self.perf_log.is_none() || due < SUMMARY_INTERVAL {
      return;
    }
    self.perf_summary_at = now;
    let mut interval = self.perf.take_interval();
    let counts = match self.session.as_mut() {
      Some(session) => {
        interval.absorb(&session.take_perf_interval());
        session.count_snapshot()
      }
      None => Counts::default(),
    };
    let at_secs = now.saturating_duration_since(self.started).as_secs_f64();
    let Some(log) = self.perf_log.as_mut() else {
      return;
    };
    let result = log.write_summary(at_secs, &interval, &counts);
    if let Err(source) = result {
      self.perf_failed(source);
    }
  }

  /// Writes a `SLOW_TICK` line when the last tick of the open session was
  /// lagged (stage 10a). Nothing happens without a log.
  fn note_slow_tick(&mut self) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let perf = session.perf();
    if !perf.last_lagged() || self.perf_log.is_none() {
      return;
    }
    let breakdown = perf.last_breakdown();
    let total_ms = perf.last_total().as_secs_f64() * 1000.0;
    let tick = session.stats().ticks();
    let at_secs = self.started.elapsed().as_secs_f64();
    let Some(log) = self.perf_log.as_mut() else {
      return;
    };
    let result = log.write_slow_tick(at_secs, tick, total_ms, &breakdown);
    if let Err(source) = result {
      self.perf_failed(source);
    }
  }

  /// Writes a `USE` line when the use button, the eating state, or the
  /// screens changed, or every 20 ticks while the button is held (stage
  /// 13). The values are read from the open session after the tick ran,
  /// and `held_use` and `pressed_use` are those of the tick's input.
  /// Nothing happens without a log.
  fn note_use(&mut self, input: &PlayerInput) {
    if self.perf_log.is_none() {
      return;
    }
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let open = self.screens.len();
    let sample = UseSample::read(session, self.content, input, open);
    let Some(edge) = self.use_trace.observe(&sample, Instant::now()) else {
      return;
    };
    let at_secs = self.started.elapsed().as_secs_f64();
    let Some(log) = self.perf_log.as_mut() else {
      return;
    };
    let result = log.write_use(at_secs, edge, &sample);
    if let Err(source) = result {
      self.perf_failed(source);
    }
  }

  /// Reports a lag log failure on stderr and once in chat, then drops the
  /// log, so that the run goes on without it (stage 10a).
  fn perf_failed(&mut self, source: std::io::Error) {
    self.perf_log = None;
    let text = format!("lag log failed: {source}; the game runs without it");
    eprintln!("haiku_craft: {text}");
    self.system_message(text);
  }

  /// Pushes a screen on top of the stack.
  fn push(&mut self, screen: Screen) -> Result<(), GameError> {
    self.screens.push(screen);
    self.sync_pause()
  }

  /// Pops the top screen. The options are saved on leaving one of their
  /// screens (L5742, R572).
  fn pop(&mut self) -> Result<(), GameError> {
    let left = self.screens.pop();
    if matches!(
      left,
      Some(Screen::Options | Screen::Skin | Screen::Controls { .. })
    ) {
      self.keep_options();
    }
    self.sync_pause()
  }

  /// Writes the options and the key bindings to the options file while the
  /// game runs (L5742, R572). A write that fails does not end the game:
  /// the chat says so, and so does the menu on top, if one is open. The
  /// options stay in memory, where the next write takes them.
  fn keep_options(&mut self) {
    let path = self.options_path();
    if let Err(error) = self.settings.save(&path, &self.bindings) {
      let line = format!("The options were not saved: {error}");
      if !self.screens.is_empty() {
        self.notice = Some(line.clone());
      }
      self.system_message(line);
    }
  }

  /// Holds the simulation while a pause-type screen is open, and saves
  /// once when it starts to hold (L5083).
  fn sync_pause(&mut self) -> Result<(), GameError> {
    let wanted = self.screens.iter().any(pauses_world);
    if let Some(session) = self.session.as_mut() {
      if session.paused != wanted {
        if wanted {
          session.hush();
          session.save_or_wait()?;
        }
        session.paused = wanted;
      }
    }
    Ok(())
  }

  /// Whether the chat is the top screen.
  fn chat_open(&self) -> bool {
    matches!(self.screens.last(), Some(Screen::Chat))
  }

  /// Records the item the main hand holds, and the tick it changed on.
  fn track_held_item(&mut self) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let key = held_key(session, self.content);
    if key != self.held_key {
      self.held_key = key;
      self.held_since = session.world.game_time;
    }
  }

  /// Follows the player with the loading and death screens: the loading
  /// screen closes once the spawn terrain is ready, and the death screen
  /// opens and closes with the death.
  fn sync_screens(&mut self) -> Result<(), GameError> {
    self.sync_travel();
    self.sync_sign();
    let Some(session) = self.session.as_ref() else {
      return Ok(());
    };
    let spawned = session.spawn_ready();
    let dead = session.player.dead;
    let menu_open = session.player.menu.is_some();
    let sign_open = session.player.sign_edit;
    let death = Screen::Death {
      score: session.player.score,
      ticks_dead: session.player.death_ticks,
      message: match session.player.last_death {
        Some(p) => format!("Died at {}, {}, {}", p.x, p.y, p.z),
        None => String::new(),
      },
    };
    // The loading screen closes once the spawn terrain is generated and
    // every section in range is meshed (R139). Until then its status says
    // which part is still going.
    let ready = spawned && self.terrain_built;
    let text = if spawned {
      BUILDING_TERRAIN
    } else {
      LOADING_TERRAIN
    };
    let progress = if spawned { self.terrain_progress } else { 0.0 };
    if let Some(Screen::Loading {
      status,
      progress: shown,
    }) = self.screens.last_mut()
    {
      if !ready && status != text {
        *status = text.to_string();
      }
      *shown = progress;
    }
    if ready && matches!(self.screens.last(), Some(Screen::Loading { .. })) {
      self.screens.pop();
    }
    match self.screens.last() {
      Some(Screen::Death { .. }) if dead => {
        if let Some(top) = self.screens.last_mut() {
          *top = death;
        }
      }
      Some(Screen::Death { .. }) => {
        self.screens.pop();
      }
      _ if dead => self.screens.push(death),
      _ => {}
    }
    // R561: the Item Selection screen shows an open menu too.
    let showing = self.screens.iter().any(|s| {
      matches!(s, Screen::Container | Screen::CreativeInventory { .. })
    });
    if menu_open && !showing {
      self.screens.push(Screen::Container);
    }
    if !menu_open {
      // R572: also below another screen. A death closes the menu, and the
      // Respawn button would bring the container screen back without one.
      self.screens.retain(|s| {
        !matches!(s, Screen::Container | Screen::CreativeInventory { .. })
      });
    }
    match sign_open {
      Some((pos, side)) => {
        let sign_showing = self
          .screens
          .iter()
          .any(|s| matches!(s, Screen::SignEdit { .. }));
        if !sign_showing {
          self.screens.push(Screen::SignEdit {
            pos,
            side,
            line: 0,
          });
        }
      }
      None => {
        if matches!(self.screens.last(), Some(Screen::SignEdit { .. })) {
          self.screens.pop();
        }
      }
    }
    self.sync_pause()
  }

  /// Shows the loading screen when the player changed dimension, and
  /// counts the change as a new world for the renderer, whose meshes
  /// belong to the old dimension (R249).
  fn sync_travel(&mut self) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let travels = session.travels();
    if travels == self.seen_travels {
      return;
    }
    self.seen_travels = travels;
    self.session_serial += 1;
    self.screens.retain(|s| {
      !matches!(
        s,
        Screen::Container
          | Screen::SignEdit { .. }
          | Screen::CreativeInventory { .. }
      )
    });
    let loading =
      matches!(self.screens.last(), Some(Screen::Loading { .. }));
    if !loading {
      self.screens.push(Screen::Loading {
        status: LOADING_TERRAIN.to_string(),
        progress: 0.0,
      });
    }
  }

  /// Builds the input of one tick. Consumes the mouse counts, applies
  /// them to the look direction, and detects the double taps. While a
  /// menu is open the player takes no movement or action input. The use
  /// repeat is that of the key the use action is bound to (R562).
  fn player_input(&mut self, now: u64) -> PlayerInput {
    let factor = self.settings.look_factor();
    let sign_x = if self.settings.invert_x { -1.0 } else { 1.0 };
    let sign_y = if self.settings.invert_y { -1.0 } else { 1.0 };
    self.yaw += self.mouse_dx as f32 * factor * sign_x;
    self.pitch = (self.pitch + self.mouse_dy as f32 * factor * sign_y)
      .clamp(-PITCH_LIMIT, PITCH_LIMIT);
    self.mouse_dx = 0.0;
    self.mouse_dy = 0.0;
    let open = !self.screens.is_empty();
    let forward_down = self.held.contains(&Action::WalkForward);
    let forward_tap = self.pressed.contains(&Action::WalkForward)
      && double_tap(&mut self.last_forward_tap, now);
    if forward_tap {
      self.sprint_latch = true;
    }
    if !forward_down {
      self.sprint_latch = false;
    }
    let jump_tap = self.pressed.contains(&Action::Jump)
      && double_tap(&mut self.last_jump_tap, now);
    let held = |a: Action| !open && self.held.contains(&a);
    let pressed = |a: Action| !open && self.pressed.contains(&a);
    let axis = |plus: Action, minus: Action| {
      f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)))
    };
    PlayerInput {
      forward: axis(Action::WalkForward, Action::WalkBackward),
      strafe: axis(Action::StrafeLeft, Action::StrafeRight),
      // A tap shorter than a tick counts too, as it starts a glide (R558).
      jump: held(Action::Jump) || pressed(Action::Jump),
      sneak: held(Action::Sneak),
      sprint: held(Action::Sprint) || (self.sprint_latch && !open),
      yaw: self.yaw,
      pitch: self.pitch,
      attack: pressed(Action::Attack),
      mine: held(Action::Attack),
      use_item: pressed(Action::UseItem),
      use_held: held(Action::UseItem),
      use_repeat: self.bindings.key(Action::UseItem).map(use_repeat_ticks),
      pick_block: pressed(Action::PickBlock),
      hotbar: self.pressed.iter().find_map(|a| a.hotbar_slot()),
      drop: pressed(Action::DropItem).then_some(false),
      swap_hands: pressed(Action::SwapOffHand),
      toggle_flight: jump_tap && !open,
    }
  }

  /// Handles a key going down, with a menu open or not.
  fn key_down(&mut self, key: Key, repeat: bool) -> Result<(), GameError> {
    if self.screens.is_empty() {
      return self.world_key(key, repeat);
    }
    self.screen_key(key, repeat)
  }

  /// Handles a key going down in the world: the bound actions, and the
  /// Escape key that opens the pause menu.
  fn world_key(&mut self, key: Key, repeat: bool) -> Result<(), GameError> {
    if key == Key::Escape {
      if repeat || self.session.is_none() {
        return Ok(());
      }
      return self.push(Screen::Pause);
    }
    for action in self.bindings.actions_for(key) {
      self.held.insert(action);
      if !repeat {
        self.pressed.insert(action);
        self.press(action)?;
      }
    }
    Ok(())
  }

  /// Runs the immediate effect of an action pressed in the world. Movement
  /// actions act on the next tick instead.
  fn press(&mut self, action: Action) -> Result<(), GameError> {
    match action {
      Action::Inventory => self.open_inventory(),
      Action::OpenChat => {
        self.skip_text = true;
        self.open_chat("")
      }
      Action::OpenCommand => {
        self.skip_text = true;
        self.open_chat("/")
      }
      Action::TakeScreenshot => {
        self.screenshot = true;
        Ok(())
      }
      Action::TogglePerspective => {
        self.cycle_perspective();
        Ok(())
      }
      Action::ToggleGui => {
        self.hud_hidden = !self.hud_hidden;
        Ok(())
      }
      // R545: F3 opens the Debug window when it is let go with no chord
      // used, so that F3 with B and the other chords still work.
      Action::DebugOverlay => {
        self.debug_armed = true;
        Ok(())
      }
      Action::DebugHitboxes
      | Action::DebugCopyLocation
      | Action::DebugClearChat
      | Action::DebugChunkBorders
      | Action::DebugAdvancedTooltips
      | Action::DebugCycleGameMode
      | Action::DebugPauseOnFocusLoss
      | Action::DebugShortcutList => {
        if self.held.contains(&Action::DebugOverlay) {
          self.debug_armed = false;
          self.chord(action)
        } else {
          Ok(())
        }
      }
      _ => Ok(()),
    }
  }

  /// Runs a debug chord, which needs F3 held (12.10.2).
  fn chord(&mut self, action: Action) -> Result<(), GameError> {
    match action {
      Action::DebugHitboxes => self.hitboxes = !self.hitboxes,
      Action::DebugCopyLocation => {
        let text = self.session.as_ref().map(|session| {
          let p = session.player.body.pos;
          format!("Location: {:.2}, {:.2}, {:.2}", p.x, p.y, p.z)
        });
        if let Some(text) = text {
          self.system_message(text);
        }
      }
      Action::DebugClearChat => self.chat.clear_lines(),
      Action::DebugChunkBorders => {
        self.chunk_borders = !self.chunk_borders;
      }
      Action::DebugAdvancedTooltips => {
        self.settings.advanced_tooltips = !self.settings.advanced_tooltips;
        self.keep_options();
      }
      Action::DebugCycleGameMode => self.change_game_mode(spectator_toggle),
      Action::DebugPauseOnFocusLoss => {
        self.settings.pause_on_lost_focus =
          !self.settings.pause_on_lost_focus;
        self.keep_options();
      }
      Action::DebugShortcutList => {
        for line in SHORTCUTS {
          self.system_message(line.to_string());
        }
      }
      _ => {}
    }
    Ok(())
  }

  /// Opens the inventory as a container with the player's own menu. In
  /// Creative mode the Item Selection screen opens in its place (12.4.2,
  /// L5545; R561).
  fn open_inventory(&mut self) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    if session.player.game_mode == GameMode::Creative {
      session.player.menu = Some(Menu::creative());
      return self.push(Screen::creative_inventory());
    }
    session.player.menu = Some(Menu::inventory());
    self.push(Screen::Container)
  }

  /// Opens the chat with `prefill` in its input line.
  fn open_chat(&mut self, prefill: &str) -> Result<(), GameError> {
    self.chat.open(prefill);
    self.push(Screen::Chat)
  }

  /// Moves the view to the next perspective (F5).
  fn cycle_perspective(&mut self) {
    if let Some(session) = self.session.as_mut() {
      session.player.perspective = match session.player.perspective {
        Perspective::FirstPerson => Perspective::ThirdPersonBack,
        Perspective::ThirdPersonBack => Perspective::ThirdPersonFront,
        Perspective::ThirdPersonFront => Perspective::FirstPerson,
      };
    }
  }

  /// Whether the player of the open world may change his game mode, which
  /// needs permission level 2 as the command does (L4164, L5224; R15,
  /// R572). False without a world.
  fn may_change_mode(&self) -> bool {
    self.session.as_ref().is_some_and(|session| {
      PermissionLevel::granted(session.level.commands_allowed)
        >= PermissionLevel::GameMaster
    })
  }

  /// Gives the player the game mode that `pick` chooses for him, or tells
  /// him in the chat that he has no permission for it (L4164, R572).
  fn change_game_mode(&mut self, pick: impl FnOnce(&Player) -> GameMode) {
    if !self.may_change_mode() {
      self.system_message(NO_MODE_PERMISSION.to_string());
      return;
    }
    if let Some(session) = self.session.as_mut() {
      let next = pick(&session.player);
      session.player.set_game_mode(next);
    }
  }

  /// Keeps the Shift and Control state for the container's clicks (R174).
  fn track_modifier(&mut self, key: Key, down: bool) {
    match key {
      Key::LeftShift | Key::RightShift => self.shift_down = down,
      Key::LeftControl | Key::RightControl => self.control_down = down,
      _ => {}
    }
  }

  /// Handles a key going up.
  fn key_up(&mut self, key: Key) {
    self.skip_text = false;
    for action in self.bindings.actions_for(key) {
      self.held.remove(&action);
    }
  }

  /// Opens the Debug window when F3 comes up and no chord used it (R545).
  ///
  /// F3 with B, G and the other chords never open the window. It opens
  /// in the world only, with no menu open.
  fn debug_release(&mut self, key: Key) -> Result<(), GameError> {
    if !self.bindings.actions_for(key).contains(&Action::DebugOverlay) {
      return Ok(());
    }
    let armed = std::mem::take(&mut self.debug_armed);
    if armed && self.screens.is_empty() && self.session.is_some() {
      return self.push(Screen::Debug);
    }
    Ok(())
  }

  /// Handles a key going down while a menu is open.
  fn screen_key(&mut self, key: Key, repeat: bool) -> Result<(), GameError> {
    let Some(top) = self.screens.last().cloned() else {
      return Ok(());
    };
    // R545: the key that opens the Debug window closes it too.
    let opens_debug =
      self.bindings.actions_for(key).contains(&Action::DebugOverlay);
    if top == Screen::Debug && opens_debug {
      if repeat {
        return Ok(());
      }
      return self.pop();
    }
    if let Screen::Controls {
      listening: Some(action),
      ..
    } = top
    {
      if key != Key::Escape {
        self.bindings.set(action, Some(key));
      }
      self.set_listening(None);
      return Ok(());
    }
    match top {
      Screen::Chat => return self.chat_key(key),
      Screen::Container => return self.container_key(key),
      Screen::SignEdit { .. } => return self.sign_key(key),
      Screen::CreativeInventory { .. } => return self.creative_key(key),
      _ => {}
    }
    if self.top_text().is_some() && self.menu_text_key(key) {
      return Ok(());
    }
    if key == Key::Escape {
      return self.escape();
    }
    if key == Key::MouseLeft && !repeat {
      return self.click();
    }
    Ok(())
  }

  /// Sets the key the Controls screen waits on.
  fn set_listening(&mut self, action: Option<Action>) {
    if let Some(Screen::Controls { listening, .. }) = self.screens.last_mut()
    {
      *listening = action;
    }
  }

  /// Closes the top menu for Escape. The title screen and the loading
  /// and death screens stay.
  fn escape(&mut self) -> Result<(), GameError> {
    match self.screens.last() {
      None | Some(Screen::Title { .. }) => Ok(()),
      Some(Screen::Death { .. }) | Some(Screen::Loading { .. }) => Ok(()),
      Some(Screen::Container) => self.close_container(),
      Some(Screen::Chat) => self.close_chat(),
      Some(Screen::SignEdit { .. }) => self.close_sign(),
      // R561: Item Selection closes as a container does, so the stack
      // it carries goes back to the inventory.
      Some(Screen::CreativeInventory { .. }) => self.close_container(),
      Some(_) => self.pop(),
    }
  }

  /// Handles a key in the chat: Enter sends, Escape closes, and the rest
  /// edits the line.
  fn chat_key(&mut self, key: Key) -> Result<(), GameError> {
    match key {
      Key::Enter => self.submit_chat(),
      Key::Escape => self.close_chat(),
      Key::C | Key::X | Key::V if self.control_down => {
        self.clipboard_key(key);
        Ok(())
      }
      _ => {
        let texts: Vec<String> = self
          .chat_suggestions()
          .into_iter()
          .map(|(text, _)| text)
          .collect();
        let mods = self.modifiers();
        self.chat.key_with(key, mods, &texts);
        Ok(())
      }
    }
  }

  /// The modifier keys held now, for the edit boxes (issue cua).
  fn modifiers(&self) -> Modifiers {
    Modifiers::new(self.shift_down, self.control_down)
  }

  /// The edit box of the menu on top, for the three menus that type text:
  /// the world search, the world name, and the Create World name or seed
  /// (the tab shown picks one). The search box of the Item Selection
  /// screen is a fourth box (R561). `None` for any other screen.
  fn top_text(&self) -> Option<&TextEdit> {
    match self.screens.last()? {
      Screen::SelectWorld { search, .. } => Some(search),
      Screen::EditWorld { name, .. } => Some(name),
      Screen::CreateWorld {
        name, seed, tab, ..
      } => Some(if *tab == 0 { name } else { seed }),
      Screen::CreativeInventory { search, .. } => Some(search),
      _ => None,
    }
  }

  /// The edit box of the menu on top, mutably. See `top_text`.
  fn top_text_mut(&mut self) -> Option<&mut TextEdit> {
    match self.screens.last_mut()? {
      Screen::SelectWorld { search, .. } => Some(search),
      Screen::EditWorld { name, .. } => Some(name),
      Screen::CreateWorld {
        name, seed, tab, ..
      } => Some(if *tab == 0 { name } else { seed }),
      Screen::CreativeInventory { search, .. } => Some(search),
      _ => None,
    }
  }

  /// Applies a key to the edit box of the menu on top, with the CUA keys
  /// (issue cua). Copy, cut and paste go to the clipboard. Returns false
  /// when the key is not one of the box's keys.
  pub(crate) fn menu_text_key(&mut self, key: Key) -> bool {
    let mods = self.modifiers();
    if mods.control && matches!(key, Key::C | Key::X | Key::V) {
      self.clipboard_key(key);
      return true;
    }
    let Some(edit) = self.top_text_mut() else {
      return false;
    };
    let before = edit.text().to_string();
    if !edit.key(key, mods) {
      return false;
    }
    if edit.text() != before {
      self.clear_selection();
    }
    true
  }

  /// Copy, cut or paste on the text box of the chat or of the menu on top,
  /// through the game's clipboard (issue cua). A clipboard that fails
  /// shows its reason as a notice, and the text box keeps its text.
  fn clipboard_key(&mut self, key: Key) {
    let chat = matches!(self.screens.last(), Some(Screen::Chat));
    match key {
      Key::C => {
        let text = if chat {
          self.chat.copy()
        } else {
          self.top_text().and_then(TextEdit::copy)
        };
        if let Some(text) = text {
          self.write_clipboard(&text);
        }
      }
      Key::X => {
        let text = if chat {
          self.chat.cut()
        } else {
          self.top_text_mut().and_then(TextEdit::cut)
        };
        if let Some(text) = text {
          self.write_clipboard(&text);
        }
        if !chat {
          self.clear_selection();
        }
      }
      Key::V => match self.clipboard.read() {
        Ok(text) => {
          if chat {
            self.chat.paste(&text);
          } else {
            if let Some(edit) = self.top_text_mut() {
              edit.paste(&text);
            }
            self.clear_selection();
          }
        }
        Err(reason) => self.notice = Some(format!("clipboard: {reason}")),
      },
      _ => {}
    }
  }

  /// Puts `text` on the game's clipboard, or shows why it could not.
  fn write_clipboard(&mut self, text: &str) {
    if let Err(reason) = self.clipboard.write(text) {
      self.notice = Some(format!("clipboard: {reason}"));
    }
  }

  /// Replaces the game's clipboard with `clipboard`, for the app to give
  /// the system clipboard (issue cua). A game without one keeps the memory
  /// clipboard.
  pub fn set_clipboard(&mut self, clipboard: Box<dyn Clipboard>) {
    self.clipboard = clipboard;
  }

  /// Sends the chat line: a command runs, a message is added to the
  /// chat, and the chat closes.
  fn submit_chat(&mut self) -> Result<(), GameError> {
    if let Some(command) = self.chat.submit_command() {
      match self.run_command(&command) {
        Ok(output) => {
          for line in output.lines {
            self.chat.push_line(line, true);
          }
        }
        Err(error) => self.chat.push_line(error.to_string(), true),
      }
    } else if let Some(message) = self.chat.submit_message() {
      self.chat.push_line(message, false);
    }
    self.close_chat()
  }

  /// Closes the chat and drops the unsent line.
  fn close_chat(&mut self) -> Result<(), GameError> {
    self.chat.close();
    self.pop()
  }

  /// Clears the sign being edited once its text is gone or the player is
  /// dead, so that no sign screen outlives its sign (R424).
  fn sync_sign(&mut self) {
    let Some(session) = self.session.as_mut() else {
      return;
    };
    let Some((pos, _)) = session.player.sign_edit else {
      return;
    };
    let kept =
      matches!(session.block_entities.get(pos), Some(BlockEntity::Sign(_)));
    if !kept || session.player.dead {
      session.player.sign_edit = None;
    }
  }

  /// The four lines of `side` of the sign at `pos`, from the top down.
  ///
  /// # Panics
  ///
  /// When no world runs, or the sign at `pos` holds no sign text, which
  /// `sync_sign` keeps from happening while the screen is open (R424).
  fn sign_lines(&self, pos: BlockPos, side: SignSide) -> Vec<String> {
    let session = self
      .session
      .as_ref()
      .expect("the sign screen opens only in a world");
    match session.block_entities.get(pos) {
      Some(BlockEntity::Sign(text)) => text.lines(side).to_vec(),
      other => panic!("the sign screen at {pos:?} found {other:?}"),
    }
  }

  /// Handles a key in the sign screen (12.6.2; R424): Enter and Down move
  /// to the next line, Up to the one above, both stopping at the ends
  /// (APPROX: the spec gives no wrap). Backspace erases a character, and
  /// Escape closes the screen, keeping the text.
  fn sign_key(&mut self, key: Key) -> Result<(), GameError> {
    match key {
      Key::Escape => return self.close_sign(),
      Key::Enter | Key::Down => self.move_sign_line(1),
      Key::Up => self.move_sign_line(-1),
      Key::Backspace => self.sign_erase(),
      _ => {}
    }
    Ok(())
  }

  /// Moves the caret of the sign screen by `step` lines, clamped to the
  /// four lines of the sign.
  fn move_sign_line(&mut self, step: i32) {
    if let Some(Screen::SignEdit { line, .. }) = self.screens.last_mut() {
      let next = i64::try_from(*line).expect("a line index is small")
        + i64::from(step);
      *line = next.clamp(0, (SIGN_LINES - 1) as i64) as usize;
    }
  }

  /// Types `c` on the caret line of the sign screen. The character is
  /// refused when the line would pass 90 units (L5639; R424).
  fn sign_type(&mut self, c: char) {
    let Some(Screen::SignEdit { pos, side, line }) =
      self.screens.last().cloned()
    else {
      return;
    };
    let Some(session) = self.session.as_mut() else {
      return;
    };
    let entity = session.block_entities.get_mut(pos);
    if let Some(BlockEntity::Sign(text)) = entity {
      text.push_char(side, line, c);
    }
  }

  /// Erases the last character of the caret line of the sign screen.
  fn sign_erase(&mut self) {
    let Some(Screen::SignEdit { pos, side, line }) =
      self.screens.last().cloned()
    else {
      return;
    };
    let Some(session) = self.session.as_mut() else {
      return;
    };
    let entity = session.block_entities.get_mut(pos);
    if let Some(BlockEntity::Sign(text)) = entity {
      text.pop_char(side, line);
    }
  }

  /// Closes the sign screen. The text is already in the sign, so closing
  /// keeps it (R424).
  fn close_sign(&mut self) -> Result<(), GameError> {
    if let Some(session) = self.session.as_mut() {
      session.player.sign_edit = None;
    }
    self.pop()
  }

  /// Closes the open container and returns its loose items to the world
  /// at the player's feet.
  pub(crate) fn close_container(&mut self) -> Result<(), GameError> {
    if let Some(session) = self.session.as_mut() {
      session.close_menu();
    }
    self.pop()
  }

  /// Handles a key in an open container: Escape or the inventory key
  /// closes it, the mouse buttons click the slot under the cursor, and
  /// the number keys and Q, F work on the hovered slot.
  pub(crate) fn container_key(
    &mut self,
    key: Key,
  ) -> Result<(), GameError> {
    if key == Key::Escape {
      return self.close_container();
    }
    let actions = self.bindings.actions_for(key);
    if actions.contains(&Action::Inventory) {
      return self.close_container();
    }
    if key == Key::MouseLeft || key == Key::MouseRight {
      return self.container_press(key);
    }
    if let Some(hotbar) = actions.iter().find_map(|a| a.hotbar_slot()) {
      return self
        .container_gesture(|slot| ClickAction::HotbarSwap { slot, hotbar });
    }
    if actions.contains(&Action::DropItem) {
      return self.container_drop_key();
    }
    if actions.contains(&Action::SwapOffHand) {
      return self.container_gesture(ClickAction::OffhandSwap);
    }
    Ok(())
  }

  /// Applies one container gesture to the slot under the cursor, then
  /// drops what the gesture spilled and releases any experience.
  fn container_gesture(
    &mut self,
    build: impl FnOnce(SlotRef) -> ClickAction,
  ) -> Result<(), GameError> {
    match self.hovered_index() {
      None => Ok(()),
      Some(index) => self.apply_index(index, build),
    }
  }

  /// Handles a left click on the menu on top: a button, a row of the
  /// world list, a slider, or a key bind row.
  fn click(&mut self) -> Result<(), GameError> {
    let Some(top) = self.screens.last().cloned() else {
      return Ok(());
    };
    let (x, y) = self.cursor;
    let (canvas_w, canvas_h) = self.canvas();
    let frame = self.ui_frame(canvas_w, canvas_h);
    if let Some(index) = frame.button_at(x, y) {
      self.notice = None;
      let result = self.press_button(top, index);
      return self.attempt(result);
    }
    if let Some(index) = frame.row_at(x, y) {
      // A second click on the same row inside the window opens the world,
      // as the Play button does (issue select_world).
      let now = Instant::now();
      let double = double_click(self.last_world_click, index, now);
      self.last_world_click = Some((index, now));
      self.pick_world(index)?;
      if double {
        self.last_world_click = None;
        if let Some(top @ Screen::SelectWorld { .. }) =
          self.screens.last().cloned()
        {
          let result = self.press_button(top, 0);
          return self.attempt(result);
        }
      }
      return Ok(());
    }
    if let Some((index, fraction)) = frame.slider_at(x, y) {
      return self.slide(&top, index, fraction);
    }
    if let Screen::Controls { scroll, .. } = top {
      let layout = ScreenLayout::new(
        self.canvas(),
        self.cursor,
        self.session.is_some(),
        0.0,
      );
      if let Some(row) = layout.key_row_at(y) {
        let picked = self
          .bindings
          .iter()
          .nth(scroll + row)
          .map(|(action, _)| action);
        if let Some(action) = picked {
          self.set_listening(Some(action));
        }
      }
    }
    Ok(())
  }

  /// Runs the action of button `index` on the menu `top`.
  fn press_button(
    &mut self,
    top: Screen,
    index: usize,
  ) -> Result<(), GameError> {
    match top {
      Screen::Title { .. } => match index {
        0 => self.open_select_world(),
        1 => self.push(Screen::Options),
        _ => {
          self.quit = true;
          Ok(())
        }
      },
      Screen::SelectWorld {
        search, selected, ..
      } => {
        let chosen = selected.and_then(|row| {
          self.filtered_worlds(search.text()).get(row).cloned()
        });
        let chosen = chosen.map(|world| (world.folder, world.name));
        match (index, chosen) {
          (0, Some((folder, _))) => self.open_world(&folder),
          (1, _) => {
            self.push(create_world_screen(CreateWorldOptions::defaults()))
          }
          (2, Some((folder, name))) => self.push(Screen::EditWorld {
            folder,
            name: TextEdit::new(&name, MAX_FIELD_CHARS),
          }),
          (3, Some((folder, _))) => {
            self.push(Screen::ConfirmDelete { folder })
          }
          (4, _) => self.pop(),
          _ => Ok(()),
        }
      }
      Screen::CreateWorld {
        mut options,
        tab,
        name,
        seed,
      } => {
        // The boxes hold the text typed; the options take it for creation.
        options.name = name.text().to_string();
        options.seed_text = seed.text().to_string();
        self.press_create(options, tab, index)
      }
      Screen::EditWorld { folder, name } => match index {
        0 => {
          let result = self.rename_world(&folder, name.text());
          self.attempt(result)?;
          self.pop()
        }
        _ => self.pop(),
      },
      Screen::ConfirmDelete { folder } => match index {
        0 => {
          self
            .save_layout()
            .delete_world(&folder)
            .map_err(GameError::Save)?;
          self.refresh_worlds()?;
          self.pop()?;
          self.clear_selection();
          Ok(())
        }
        _ => self.pop(),
      },
      Screen::NewerWorld { folder } => match index {
        0 => {
          let result = self.load_newer(&folder, true);
          self.attempt(result)
        }
        1 => {
          let result = self.load_newer(&folder, false);
          self.attempt(result)
        }
        _ => self.pop(),
      },
      Screen::ConfirmQuit => match index {
        0 => {
          self.quit = true;
          Ok(())
        }
        _ => self.pop(),
      },
      Screen::Pause => match index {
        0 => self.pop(),
        1 => self.push(Screen::Options),
        2 => self.push(Screen::WorldOptions),
        _ => self.save_and_quit(),
      },
      Screen::WorldOptions => match index {
        0 => self.cycle_difficulty(),
        1 => {
          self.change_game_mode(|player| next_mode(player.game_mode));
          Ok(())
        }
        _ => self.pop(),
      },
      Screen::Options => {
        let difficulty_row = self.session.is_some();
        if difficulty_row && index == 0 {
          return self.cycle_difficulty();
        }
        let index = if difficulty_row { index - 1 } else { index };
        match index {
          0 => self.push(Screen::Controls {
            scroll: 0,
            listening: None,
          }),
          1 => self.push(Screen::Skin),
          _ => self.pop(),
        }
      }
      Screen::Controls { .. } => match index {
        0 => {
          self.settings.invert_x = !self.settings.invert_x;
          Ok(())
        }
        1 => {
          self.settings.invert_y = !self.settings.invert_y;
          Ok(())
        }
        2 => {
          self.bindings.reset();
          Ok(())
        }
        _ => self.pop(),
      },
      // Index 0 flips the main hand between Right and Left (R211, own).
      Screen::Skin => match index {
        0 => {
          self.settings.main_hand = match self.settings.main_hand {
            MainHand::Right => MainHand::Left,
            MainHand::Left => MainHand::Right,
          };
          Ok(())
        }
        _ => self.pop(),
      },
      Screen::Death { .. } => match index {
        0 => {
          if let Some(session) = self.session.as_mut() {
            session.respawn();
          }
          self.pop()
        }
        _ => self.save_and_quit(),
      },
      Screen::SignEdit { .. } => match index {
        0 => self.close_sign(),
        _ => Ok(()),
      },
      // R545: a row ticks or unticks its option at once and the choice
      // is written to the options file; the last button is Done.
      // R549: a write that fails is told in the chat and ends nothing.
      Screen::Debug => match DebugOption::ALL.get(index) {
        Some(option) => {
          self.settings.debug.toggle(*option);
          self.keep_debug_options();
          Ok(())
        }
        None => self.pop(),
      },
      Screen::Chat | Screen::Container | Screen::Loading { .. } => Ok(()),
      // R561: the buttons of Item Selection are pressed by
      // `creative_press`, never through `click`.
      Screen::CreativeInventory { .. } => Ok(()),
    }
  }

  /// The buttons of the Create World screen, in draw order.
  fn press_create(
    &mut self,
    options: CreateWorldOptions,
    tab: usize,
    index: usize,
  ) -> Result<(), GameError> {
    let game_tab = tab == 0;
    match index {
      0 => self.set_tab(0),
      1 => self.set_tab(1),
      2 if game_tab => self.edit_options(|o| {
        let next = next_mode(o.game_mode);
        o.choose_mode(next);
      }),
      3 if game_tab => self.edit_options(|o| {
        o.difficulty = next_difficulty(o.difficulty);
      }),
      4 if game_tab => {
        self.edit_options(CreateWorldOptions::toggle_commands)
      }
      5 if game_tab => {
        let result = self.create_world(options);
        self.attempt(result)
      }
      6 if game_tab => self.pop(),
      2 => {
        let result = self.create_world(options);
        self.attempt(result)
      }
      _ => self.pop(),
    }
  }

  /// Runs the slider `index` of `top` at `fraction` of its width.
  fn slide(
    &mut self,
    top: &Screen,
    index: usize,
    fraction: f32,
  ) -> Result<(), GameError> {
    match top {
      Screen::Options => match index {
        0 => {
          self.settings.fov_degrees =
            MIN_FOV + fraction * (MAX_FOV - MIN_FOV);
        }
        1 => {
          self.settings.fov_effects = fov_effects_from_fraction(fraction);
        }
        2 => {
          let span = (MAX_RENDER_DISTANCE - MIN_RENDER_DISTANCE) as f32;
          let distance =
            MIN_RENDER_DISTANCE + (fraction * span).round() as u32;
          self.settings.render_distance = distance;
          if let Some(session) = self.session.as_mut() {
            session.render_distance = distance;
          }
        }
        3 => {
          let span =
            (MAX_SIMULATION_DISTANCE - MIN_SIMULATION_DISTANCE) as f32;
          let distance =
            MIN_SIMULATION_DISTANCE + (fraction * span).round() as u32;
          self.settings.simulation_distance = distance;
          if let Some(session) = self.session.as_mut() {
            session.simulation_distance = distance;
          }
        }
        _ => {
          let scale = fraction * self.max_gui_scale as f32;
          self.settings.gui_scale = scale.round() as u32;
        }
      },
      Screen::Controls { .. } => {
        self.settings.sensitivity = fraction;
      }
      _ => {}
    }
    Ok(())
  }

  /// Handles the mouse wheel: it scrolls the chat, the world list, or
  /// the item area of the Item Selection screen (R561), or moves the
  /// hotbar in the world.
  fn wheel(&mut self, notches: f32) -> Result<(), GameError> {
    let steps = notches.round() as i32;
    if steps == 0 {
      return Ok(());
    }
    match self.screens.last() {
      Some(Screen::Chat) => self.chat.scroll_by(steps * SCROLL_STEP),
      Some(Screen::SelectWorld { .. }) => self.scroll_worlds(steps),
      Some(Screen::CreativeInventory { .. }) => self.creative_scroll(steps),
      None => {
        if let Some(session) = self.session.as_mut() {
          let inv = &mut session.player.inventory;
          let next = (i32::from(inv.selected) - steps).rem_euclid(9);
          inv.selected = u8::try_from(next)
            .expect("the hotbar wraps within slots 0 to 8");
        }
      }
      Some(_) => {}
    }
    Ok(())
  }

  /// Handles the window losing focus: held keys are released, and the
  /// pause menu opens when the settings ask for it.
  fn focus_lost(&mut self) -> Result<(), GameError> {
    self.held.clear();
    self.pressed.clear();
    self.debug_armed = false;
    if self.settings.pause_on_lost_focus
      && self.session.is_some()
      && self.screens.is_empty()
    {
      return self.push(Screen::Pause);
    }
    Ok(())
  }

  /// The canvas in units: the framebuffer over the GUI scale the settings
  /// give now (R165), and at least 320 by 240 units (R572). The screens
  /// are laid out and hit-tested on it, the same canvas the frame is drawn
  /// on.
  pub(crate) fn canvas(&self) -> (i32, i32) {
    let (width, height) = self.framebuffer;
    let gui = self.gui_scale(width, height);
    layout_canvas(canvas_side(width, gui), canvas_side(height, gui))
  }

  /// Handles a resize: the framebuffer size is kept, and the canvas follows.
  fn resized(&mut self, width: u32, height: u32) {
    self.framebuffer = (width, height);
    self.max_gui_scale = largest_gui_scale(width, height);
  }

  /// Handles the window's close button: in the world it asks first.
  fn close_requested(&mut self) -> Result<(), GameError> {
    let asking = matches!(self.screens.last(), Some(Screen::ConfirmQuit));
    if self.session.is_some() && !asking {
      return self.push(Screen::ConfirmQuit);
    }
    self.quit = true;
    Ok(())
  }

  /// Types one character into the menu on top, where it takes text.
  fn text(&mut self, c: char) {
    if c.is_control() || self.skip_text {
      return;
    }
    match self.screens.last() {
      Some(Screen::Chat) => {
        self.chat.insert_char(c);
      }
      Some(Screen::SignEdit { .. }) => self.sign_type(c),
      Some(Screen::SelectWorld { .. })
      | Some(Screen::EditWorld { .. })
      | Some(Screen::CreateWorld { .. })
      | Some(Screen::CreativeInventory { typing: true, .. }) => {
        if let Some(edit) = self.top_text_mut() {
          edit.type_char(c);
        }
        self.clear_selection();
      }
      _ => {}
    }
  }

  /// The chat suggestions for the input line: the command names that
  /// complete a line that starts with a slash, each as the full line.
  ///
  /// A line that Up or Down recalled has none until it is edited: Up and
  /// Down move through suggestions when there are some, so a recalled
  /// command without arguments stopped the browsing (R552).
  fn chat_suggestions(&self) -> Vec<(String, Rgb)> {
    if self.chat.browsing() {
      return Vec::new();
    }
    let input = self.chat.input();
    let Some(rest) = input.strip_prefix('/') else {
      return Vec::new();
    };
    if rest.contains(' ') {
      return Vec::new();
    }
    // Case-insensitive, as the parser is (issue case_insensitive_commands).
    let typed = rest.to_ascii_lowercase();
    COMMAND_NAMES
      .iter()
      .filter(|name| name.starts_with(typed.as_str()))
      .map(|name| (format!("/{name} "), SUGGESTION_RGB))
      .collect()
  }

  /// Reads the saved worlds into the cache and opens Select World.
  fn open_select_world(&mut self) -> Result<(), GameError> {
    self.refresh_worlds()?;
    self.push(Screen::SelectWorld {
      search: TextEdit::new("", MAX_FIELD_CHARS),
      selected: None,
      scroll: 0,
    })
  }

  /// Reads the saved worlds into the cache. A world that cannot be read
  /// shows as a notice and the others still list.
  fn refresh_worlds(&mut self) -> Result<(), GameError> {
    let entries =
      self.save_layout().list_worlds().map_err(GameError::Save)?;
    let mut worlds = Vec::new();
    for entry in entries {
      match entry {
        Ok(world) => worlds.push(world),
        Err(error) => self.notice = Some(error.to_string()),
      }
    }
    self.worlds = worlds;
    Ok(())
  }

  /// The cached worlds whose names contain `search`, ignoring case.
  fn filtered_worlds(&self, search: &str) -> Vec<WorldSummary> {
    let needle = search.to_lowercase();
    self
      .worlds
      .iter()
      .filter(|world| world.name.to_lowercase().contains(&needle))
      .cloned()
      .collect()
  }

  /// Selects row `index` of the visible world list.
  fn pick_world(&mut self, index: usize) -> Result<(), GameError> {
    let scroll = match self.screens.last() {
      Some(Screen::SelectWorld { scroll, .. }) => *scroll,
      _ => return Ok(()),
    };
    if let Some(Screen::SelectWorld { selected, .. }) =
      self.screens.last_mut()
    {
      *selected = Some(scroll + index);
    }
    Ok(())
  }

  /// Scrolls the world list by `steps` rows, keeping the last row in view.
  fn scroll_worlds(&mut self, steps: i32) {
    let visible = ScreenLayout::new(
      self.canvas(),
      self.cursor,
      self.session.is_some(),
      0.0,
    )
    .world_rows_visible();
    let total = self.worlds.len();
    if let Some(Screen::SelectWorld { scroll, .. }) = self.screens.last_mut()
    {
      let last = total.saturating_sub(visible);
      let moved = (i64::try_from(*scroll).expect("a scroll fits i64")
        - i64::from(steps))
      .clamp(0, i64::try_from(last).expect("a count fits i64"));
      *scroll = usize::try_from(moved).expect("clamped to 0 or more");
    }
  }

  /// Forgets the selected world row, after the list changed. For the
  /// Item Selection screen it puts the list back at its top (R561).
  fn clear_selection(&mut self) {
    match self.screens.last_mut() {
      Some(Screen::SelectWorld { selected, .. }) => *selected = None,
      Some(Screen::CreativeInventory { scroll, .. }) => *scroll = 0,
      _ => {}
    }
  }

  /// Renames the world in `folder` to `name` (Spec 12.2.3).
  fn rename_world(
    &mut self,
    folder: &str,
    name: &str,
  ) -> Result<(), GameError> {
    let layout = self.save_layout();
    let (mut save, mut level, check) =
      WorldSave::open(&layout, folder, self.content)
        .map_err(GameError::Save)?;
    match check {
      VersionCheck::Current | VersionCheck::Older { .. } => {}
      _ => {
        save.close().map_err(GameError::Save)?;
        return Err(GameError::InvalidOptions(
          "a world saved by another build cannot be renamed".to_string(),
        ));
      }
    }
    level.world_name = name.to_string();
    save.save_level(&level).map_err(GameError::Save)?;
    save.close().map_err(GameError::Save)?;
    self.refresh_worlds()
  }

  /// Loads a world saved by a newer build, after a backup when `backup`
  /// is set.
  fn load_newer(
    &mut self,
    folder: &str,
    backup: bool,
  ) -> Result<(), GameError> {
    if backup {
      self
        .save_layout()
        .backup_world(folder)
        .map_err(GameError::Save)?;
    }
    let layout = self.save_layout();
    let (save, level, _) = WorldSave::open(&layout, folder, self.content)
      .map_err(GameError::Save)?;
    self.open_session(save, level)
  }

  /// Turns the next difficulty on the world, unless it is locked.
  fn cycle_difficulty(&mut self) -> Result<(), GameError> {
    if let Some(session) = self.session.as_mut() {
      if !session.world.difficulty_locked {
        session.world.difficulty = next_difficulty(session.world.difficulty);
      }
    }
    Ok(())
  }

  /// Changes the options of the Create World screen on top.
  fn edit_options(
    &mut self,
    edit: impl FnOnce(&mut CreateWorldOptions),
  ) -> Result<(), GameError> {
    if let Some(Screen::CreateWorld { options, .. }) =
      self.screens.last_mut()
    {
      edit(options);
    }
    Ok(())
  }

  /// Sets the tab of the Create World screen on top.
  fn set_tab(&mut self, tab: usize) -> Result<(), GameError> {
    if let Some(Screen::CreateWorld { tab: shown, .. }) =
      self.screens.last_mut()
    {
      *shown = tab;
    }
    Ok(())
  }

  /// Shows an error a menu can show as its notice. The other errors come
  /// back to the caller.
  fn attempt(
    &mut self,
    result: Result<(), GameError>,
  ) -> Result<(), GameError> {
    match result {
      Ok(()) => Ok(()),
      Err(
        error @ (GameError::Io { .. }
        | GameError::Settings { .. }
        | GameError::NoSession
        | GameError::Save(SaveError::Io { .. })),
      ) => Err(error),
      Err(error) => {
        self.notice = Some(error.to_string());
        Ok(())
      }
    }
  }
}

/// The text the title screen shows under its buttons.
fn version_text() -> String {
  format!(
    "{} {}",
    VersionInfo::CURRENT.name,
    VersionInfo::CURRENT.series
  )
}

/// Whether `screen` holds the simulation still (L5083).
fn pauses_world(screen: &Screen) -> bool {
  matches!(
    screen,
    Screen::Pause
      | Screen::WorldOptions
      | Screen::Options
      | Screen::Controls { .. }
      | Screen::Skin
      | Screen::ConfirmQuit
  )
}

/// One side of the canvas: a framebuffer side over the GUI scale (R165).
fn canvas_side(side: u32, gui: u32) -> i32 {
  i32::try_from(side / gui).expect("a canvas side fits an i32")
}

/// The canvas that the screens are laid out on for one of `width` by
/// `height` units: each side is at least that of 320 by 240 (L5409).
///
/// The GUI scale is at least 1, so a window below that size has a smaller
/// canvas. Its size is the choice of the window system, which may ignore
/// the least size the app asks for. APPROX: the documents say nothing of
/// such a window; the menu keeps its layout and is cut off at the right
/// and at the bottom (R572).
fn layout_canvas(width: i32, height: i32) -> (i32, i32) {
  (
    width.max(MIN_CANVAS_W as i32),
    height.max(MIN_CANVAS_H as i32),
  )
}

/// The largest GUI scale a framebuffer fits, at least 1 (L5409).
fn largest_gui_scale(framebuffer_w: u32, framebuffer_h: u32) -> u32 {
  (framebuffer_w / MIN_CANVAS_W)
    .min(framebuffer_h / MIN_CANVAS_H)
    .max(1)
}

/// The ticks per second a session reports for its average tick time.
fn tps_of(average_ms: f64) -> f32 {
  if average_ms <= 0.0 {
    return TICK_RATE as f32;
  }
  (1000.0 / average_ms).min(TICK_RATE) as f32
}

/// The item name and display name the main hand holds, or `None` for an
/// empty hand or a spectator (12.5.2).
fn held_key(
  session: &Session,
  c: &'static Content,
) -> Option<(&'static str, &'static str)> {
  if session.player.game_mode == GameMode::Spectator {
    return None;
  }
  let stack = session.player.inventory.hand(Hand::Main)?;
  let def = stack.def(c);
  Some((def.name, def.display_name))
}

/// The game mode after `mode` in the cycle of the Game Mode buttons of
/// Create World and World Options.
fn next_mode(mode: GameMode) -> GameMode {
  match mode {
    GameMode::Survival => GameMode::Creative,
    GameMode::Creative => GameMode::Adventure,
    GameMode::Adventure => GameMode::Spectator,
    GameMode::Spectator => GameMode::Survival,
  }
}

/// The game mode that F3 with N gives `player`: Spectator, and from
/// Spectator the mode he had before it (L5884, R572).
///
/// APPROX: a player who has been a spectator from the start has no mode
/// before it, and the documents name none, so he becomes a survival
/// player, the mode a world has unless another is chosen (L343).
fn spectator_toggle(player: &Player) -> GameMode {
  match (player.game_mode, player.previous_game_mode) {
    (GameMode::Spectator, Some(previous)) => previous,
    (GameMode::Spectator, None) => GameMode::Survival,
    _ => GameMode::Spectator,
  }
}

/// The difficulty after `difficulty` in the cycle of the options.
fn next_difficulty(difficulty: Difficulty) -> Difficulty {
  match difficulty {
    Difficulty::Peaceful => Difficulty::Easy,
    Difficulty::Easy => Difficulty::Normal,
    Difficulty::Normal => Difficulty::Hard,
    Difficulty::Hard => Difficulty::Peaceful,
  }
}

/// A random seed for a blank seed text (1.10.1). Each call draws from a
/// fresh hash state, which the standard library seeds from the OS.
fn random_seed() -> i64 {
  let state = std::collections::hash_map::RandomState::new();
  let mut hasher = state.build_hasher();
  hasher.write_u64(0);
  hasher.finish() as i64
}

/// Notes a press at `now` and reports whether it completes a double tap
/// within `DOUBLE_TAP_TICKS` of the previous press. A completed double
/// tap clears the record, so a third press starts again.
fn double_tap(last: &mut Option<u64>, now: u64) -> bool {
  match *last {
    Some(prev) if now.saturating_sub(prev) <= DOUBLE_TAP_TICKS => {
      *last = None;
      true
    }
    _ => {
      *last = Some(now);
      false
    }
  }
}

/// The ticks between two placings while the use action stays held on
/// `key` (R562): a mouse button places 5 blocks a second, and a keyboard
/// key 20.
fn use_repeat_ticks(key: Key) -> u32 {
  if key.is_mouse() {
    MOUSE_USE_REPEAT_TICKS
  } else {
    KEY_USE_REPEAT_TICKS
  }
}

/// The Create World screen for `options`, on the Game tab, with its two
/// boxes holding the name and the seed (issue cua).
fn create_world_screen(options: CreateWorldOptions) -> Screen {
  Screen::CreateWorld {
    name: TextEdit::new(&options.name, MAX_FIELD_CHARS),
    seed: TextEdit::new(&options.seed_text, MAX_FIELD_CHARS),
    options,
    tab: 0,
  }
}

/// Whether a click on world row `index` at `now` completes a double
/// click: the last click was on the same row, no more than
/// WORLD_DOUBLE_CLICK before. A click on another row, or the first
/// click, does not.
fn double_click(
  last: Option<(usize, Instant)>,
  index: usize,
  now: Instant,
) -> bool {
  match last {
    Some((row, at)) => {
      row == index && now.saturating_duration_since(at) <= WORLD_DOUBLE_CLICK
    }
    None => false,
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn issue_select_world_a_second_click_on_the_same_row_is_a_double_click() {
    let first = Instant::now();
    let soon = first + Duration::from_millis(300);
    assert!(double_click(Some((2, first)), 2, soon));
    assert!(!double_click(Some((2, first)), 3, soon), "another row");
    assert!(!double_click(None, 2, soon), "the first click");
    let late = first + Duration::from_millis(900);
    assert!(!double_click(Some((2, first)), 2, late), "too slow");
  }

  #[test]
  fn two_presses_inside_the_window_are_a_double_tap() {
    let mut last = None;
    assert!(!double_tap(&mut last, 10));
    assert!(double_tap(&mut last, 17));
  }

  #[test]
  fn a_press_after_the_window_starts_again() {
    let mut last = None;
    assert!(!double_tap(&mut last, 10));
    assert!(!double_tap(&mut last, 18));
    assert!(double_tap(&mut last, 20));
  }

  #[test]
  fn a_completed_double_tap_does_not_chain_into_a_third() {
    let mut last = None;
    assert!(!double_tap(&mut last, 0));
    assert!(double_tap(&mut last, 1));
    assert!(!double_tap(&mut last, 2));
  }

  #[test]
  fn random_seeds_differ_between_draws() {
    assert_ne!(random_seed(), random_seed());
  }

  #[test]
  fn the_mode_cycle_visits_all_four_modes() {
    let start = GameMode::Survival;
    let back = next_mode(next_mode(next_mode(next_mode(start))));
    assert_eq!(back, start);
    assert_eq!(next_mode(GameMode::Creative), GameMode::Adventure);
  }

  #[test]
  fn the_difficulty_cycle_wraps_to_peaceful() {
    assert_eq!(next_difficulty(Difficulty::Hard), Difficulty::Peaceful);
    assert_eq!(next_difficulty(Difficulty::Peaceful), Difficulty::Easy);
  }

  #[test]
  fn auto_gui_scale_is_the_largest_that_fits() {
    assert_eq!(largest_gui_scale(960, 720), 3);
    assert_eq!(largest_gui_scale(100, 100), 1);
  }

  #[test]
  fn tps_caps_at_the_tick_rate() {
    assert_eq!(tps_of(0.0), 20.0);
    assert_eq!(tps_of(100.0), 10.0);
    assert_eq!(tps_of(10.0), 20.0);
  }

  /// A new scratch folder for the slider test, emptied first.
  fn slider_scratch() -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_slider_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A new scratch folder for a chunk budget test, emptied first.
  fn budget_scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_game_budget_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A loading screen, as `open_session` pushes it.
  fn loading_screen() -> Screen {
    Screen::Loading {
      status: LOADING_TERRAIN.to_string(),
      progress: 0.0,
    }
  }

  #[test]
  fn stage_24_the_chunk_budget_is_none_by_default_and_while_loading() {
    let config = GameConfig::in_game_dir(budget_scratch("rule"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    assert_eq!(game.session_chunk_budget(), None, "no budget is set");
    let budget = Some(Duration::from_millis(4));
    game.set_chunk_budget(budget);
    assert_eq!(game.session_chunk_budget(), budget, "the title screen");
    game.screens.clear();
    assert_eq!(game.session_chunk_budget(), budget, "in the world");
    game.screens.push(loading_screen());
    assert_eq!(game.session_chunk_budget(), None, "the loading screen");
    // A death screen can lie on top of the loading screen.
    game.screens.push(Screen::Death {
      score: 0,
      ticks_dead: 0,
      message: String::new(),
    });
    assert_eq!(game.session_chunk_budget(), None, "still loading below");
    game.screens.clear();
    game.set_chunk_budget(None);
    assert_eq!(game.session_chunk_budget(), None, "the budget is cleared");
  }

  /// The text of the newest chat row that the HUD draws.
  fn newest_hud_row(game: &Game) -> Option<String> {
    let rows = game.chat_lines();
    rows.last().map(|(text, _, _)| text.clone())
  }

  #[test]
  fn r564_the_hud_shows_the_newest_chat_lines_whatever_the_scroll() {
    let config = GameConfig::in_game_dir(budget_scratch("r564"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    for i in 0..10 {
      game.system_message(format!("old {i}"));
    }
    // The chat is opened, scrolled one notch back and closed. The line
    // that comes next is the newest one of the HUD.
    game.open_chat("").expect("the chat opens");
    game.wheel(1.0).expect("the wheel scrolls the chat");
    assert!(game.chat_lines().is_empty(), "open, the HUD draws none");
    game.close_chat().expect("the chat closes");
    game.system_message("late".to_string());
    assert_eq!(newest_hud_row(&game).as_deref(), Some("late"));
    // The same with a screen over the open chat, as the death screen
    // comes up: the chat is not closed, and its scroll is still set.
    game.open_chat("").expect("the chat opens");
    game.wheel(1.0).expect("the wheel scrolls the chat");
    game.screens.push(Screen::Death {
      score: 0,
      ticks_dead: 0,
      message: String::new(),
    });
    game.system_message("later".to_string());
    assert_eq!(newest_hud_row(&game).as_deref(), Some("later"));
  }

  #[test]
  fn stage_24_a_tick_hands_the_session_its_chunk_budget() {
    let config = GameConfig::in_game_dir(budget_scratch("tick"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.settings.render_distance = MIN_RENDER_DISTANCE;
    game.settings.simulation_distance = MIN_SIMULATION_DISTANCE;
    let budget = Some(Duration::from_millis(4));
    game.set_chunk_budget(budget);
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    let top = game.screens.last();
    let loading = matches!(top, Some(Screen::Loading { .. }));
    assert!(loading, "a new world opens behind the loading screen");
    game.tick().expect("the game ticks");
    let session = game.session().expect("a world is open");
    assert_eq!(session.chunk_budget, None, "no limit while loading");
    // The terrain cannot be ready after one tick, so the loading screen
    // is taken down by hand to see a tick of play.
    game.screens.clear();
    game.tick().expect("the game ticks");
    let session = game.session().expect("a world is open");
    assert_eq!(session.chunk_budget, budget, "the limit of play");
  }

  #[test]
  fn issue_simulation_distance_slider_sets_settings_and_session() {
    let config = GameConfig::in_game_dir(slider_scratch(), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    game.slide(&Screen::Options, 3, 0.5).expect("the slider runs");
    // Halfway from 2 to 32 is 2 + 15 = 17 chunks.
    assert_eq!(game.settings.simulation_distance, 17);
    let session = game.session().expect("a world is open");
    assert_eq!(session.simulation_distance, 17);
  }

  /// A new scratch folder for a Debug window test, emptied first.
  fn debug_scratch(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_debug_{tag}_{}", std::process::id()));
    if dir.exists() {
      std::fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A game with an open world, no menu, the nine chunks round the origin
  /// loaded, and a stone block in the crosshair at (0, 65, 3) (R545).
  fn readout_game(tag: &str) -> Game {
    let config = GameConfig::in_game_dir(debug_scratch(tag), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.settings.render_distance = MIN_RENDER_DISTANCE;
    game.settings.simulation_distance = MIN_SIMULATION_DISTANCE;
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    game.screens.clear();
    let session = game.session.as_mut().expect("a world is open");
    for dz in -1..=1 {
      for dx in -1..=1 {
        let mut chunk = haiku_world::Chunk::new(
          haiku_core::ChunkPos::new(dx, dz),
          haiku_core::DimensionHeights::OVERWORLD,
        );
        chunk.status = haiku_world::ChunkStatus::Decorated;
        session.world.insert_chunk(chunk);
      }
    }
    let stone = Content::get().blocks.default_state(
      haiku_content::BlockKind::Rock(haiku_content::RockKind::Stone),
    );
    session
      .world
      .set_block(
        haiku_core::BlockPos::new(0, 65, 3),
        stone,
        haiku_world::SetBlockFlags::DEFAULT,
      )
      .expect("the cell is loaded");
    session.player.body.pos = haiku_core::Vec3::new(0.5, 64.0, 0.5);
    session.player.body.yaw = 0.0;
    session.player.body.pitch = 0.0;
    game
  }

  /// Presses and releases `key`.
  fn tap(game: &mut Game, key: Key) {
    game
      .handle_input(InputEvent::KeyDown { key, repeat: false })
      .expect("the key goes down");
    game.handle_input(InputEvent::KeyUp(key)).expect("the key goes up");
  }

  /// Clicks the button `index` of the menu on top.
  fn click_button(game: &mut Game, index: usize) {
    let (w, h) = game.canvas();
    let frame = game.ui_frame(w, h);
    let rect = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Button { rect, .. } => Some(*rect),
        _ => None,
      })
      .nth(index)
      .expect("the menu has that button");
    let (x, y) = (rect.x + rect.w / 2, rect.y + rect.h / 2);
    let at = InputEvent::Cursor {
      x: f64::from(x),
      y: f64::from(y),
    };
    game.handle_input(at).expect("the cursor moves");
    tap(game, Key::MouseLeft);
  }

  /// A game on its title screen, with an empty game folder.
  fn title_game(tag: &str) -> Game {
    let config = GameConfig::in_game_dir(debug_scratch(tag), 1);
    Game::new(config, Content::get(), Audio::silent()).expect("game starts")
  }

  /// A game with a world open in the folder `tag`, with no menu and no
  /// chunk loaded. The world is Survival and commands are off.
  fn world_game(tag: &str) -> Game {
    let mut game = title_game(tag);
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    options.folder = Some(tag.to_string());
    game.create_world(options).expect("world created");
    game.screens.clear();
    game
  }

  /// Presses and releases `key` while F3 is held.
  fn press_with_f3(game: &mut Game, key: Key) {
    let f3 = InputEvent::KeyDown {
      key: Key::F3,
      repeat: false,
    };
    game.handle_input(f3).expect("F3 goes down");
    tap(game, key);
    game.handle_input(InputEvent::KeyUp(Key::F3)).expect("F3 goes up");
  }

  /// The game mode of the player in the open world.
  fn mode_of(game: &Game) -> GameMode {
    game.session().expect("a world is open").player.game_mode
  }

  /// The system lines of the chat, with no break between their rows.
  fn told(game: &Game) -> String {
    game
      .chat_lines()
      .into_iter()
      .filter(|(_, _, system)| *system)
      .map(|(row, _, _)| row)
      .collect()
  }

  /// The options and the key bindings that the options file holds.
  fn written_options(game: &Game) -> (Settings, KeyBindings) {
    let mut bindings = KeyBindings::new();
    let settings = Settings::load(&game.options_path(), &mut bindings)
      .expect("the file loads");
    (settings, bindings)
  }

  #[test]
  fn r572_a_window_below_the_least_canvas_draws_and_takes_clicks() {
    for (width, height) in [(300_u32, 200_u32), (1, 1), (0, 0)] {
      let mut game = title_game(&format!("small_{width}"));
      game
        .handle_input(InputEvent::Resized { width, height })
        .expect("the resize is handled");
      assert_eq!(game.canvas(), (320, 240), "{width} by {height}");
      // The app hands over the canvas of its own framebuffer.
      let drawn = game.ui_frame(width as i32, height as i32);
      let button = |p: &UiPrim| matches!(p, UiPrim::Button { .. });
      assert!(drawn.prims.iter().any(button), "the title has its buttons");
      click_button(&mut game, 0);
      let top = game.screens.last();
      assert!(matches!(top, Some(Screen::SelectWorld { .. })), "{top:?}");
      game.handle_input(InputEvent::Wheel(-1.0)).expect("the wheel turns");
    }
  }

  #[test]
  fn r572_a_world_opens_with_the_look_it_was_saved_with() {
    let mut game = world_game("look");
    let session = game.session_mut().expect("a world is open");
    session.player.body.yaw = 123.0;
    session.player.body.pitch = -20.0;
    game.save_and_quit().expect("the world is saved");
    // He looked another way since, in another world of the same run.
    game.set_look(-60.0, 40.0);
    game.mouse_dx = 500.0;
    game.mouse_dy = 500.0;
    game.open_world("look").expect("the world opens");
    let input = game.player_input(0);
    assert_eq!((input.yaw, input.pitch), (123.0, -20.0));
  }

  #[test]
  fn r572_the_game_mode_changes_only_with_permission() {
    let mut game = world_game("mode");
    press_with_f3(&mut game, Key::N);
    assert_eq!(mode_of(&game), GameMode::Survival, "commands are off");
    assert!(told(&game).contains("no permission"), "{}", told(&game));
    game.push(Screen::WorldOptions).expect("the screen opens");
    click_button(&mut game, 1);
    assert_eq!(mode_of(&game), GameMode::Survival, "the button is off");
    // With commands on the button goes through the four modes.
    let session = game.session_mut().expect("a world is open");
    session.level.commands_allowed = true;
    click_button(&mut game, 1);
    assert_eq!(mode_of(&game), GameMode::Creative);
    tap(&mut game, Key::Escape);
    // F3 with N goes to Spectator and back to the mode before (L5884).
    press_with_f3(&mut game, Key::N);
    assert_eq!(mode_of(&game), GameMode::Spectator);
    press_with_f3(&mut game, Key::N);
    assert_eq!(mode_of(&game), GameMode::Creative, "not Adventure");
    // A spectator from the start has no mode before (APPROX).
    let session = game.session_mut().expect("a world is open");
    session.player.game_mode = GameMode::Spectator;
    session.player.previous_game_mode = None;
    press_with_f3(&mut game, Key::N);
    assert_eq!(mode_of(&game), GameMode::Survival);
  }

  #[test]
  fn r572_the_mode_button_of_create_world_turns_commands_with_it() {
    let mut game = title_game("create");
    game
      .push(create_world_screen(CreateWorldOptions::defaults()))
      .expect("the screen opens");
    let shown = |game: &Game| match game.screens.last() {
      Some(Screen::CreateWorld { options, .. }) => {
        (options.game_mode, options.commands_allowed)
      }
      other => panic!("the Create World screen stays, not {other:?}"),
    };
    click_button(&mut game, 2);
    assert_eq!(shown(&game), (GameMode::Creative, true), "L345");
    click_button(&mut game, 2);
    assert_eq!(shown(&game), (GameMode::Adventure, false));
    click_button(&mut game, 4);
    click_button(&mut game, 2);
    assert_eq!(shown(&game), (GameMode::Spectator, true), "his choice");
  }

  #[test]
  fn r572_the_options_are_written_on_leaving_their_screens() {
    let mut game = world_game("written");
    game.push(Screen::Pause).expect("the screen opens");
    game.push(Screen::Options).expect("the screen opens");
    game.slide(&Screen::Options, 0, 1.0).expect("the slider runs");
    assert!(!game.options_path().exists(), "the screen is still open");
    tap(&mut game, Key::Escape);
    assert_eq!(written_options(&game).0.fov_degrees, MAX_FOV);
    let controls = Screen::Controls {
      scroll: 0,
      listening: Some(Action::Jump),
    };
    game.push(controls).expect("the screen opens");
    tap(&mut game, Key::J);
    tap(&mut game, Key::Escape);
    let key = written_options(&game).1.key(Action::Jump);
    assert_eq!(key, Some(Key::J));
    // The toggles of F3 have no screen to leave.
    tap(&mut game, Key::Escape);
    assert!(game.screens.is_empty(), "back in the world");
    let before = game.settings.advanced_tooltips;
    press_with_f3(&mut game, Key::H);
    let after = written_options(&game).0.advanced_tooltips;
    assert_eq!(after, !before);
  }

  #[test]
  fn r572_a_failed_write_of_the_options_does_not_end_the_game() {
    let mut game = world_game("no_write");
    // A folder stands where the options file goes: no write succeeds.
    std::fs::create_dir(game.options_path()).expect("a folder in the way");
    press_with_f3(&mut game, Key::P);
    assert!(told(&game).contains("were not saved"), "{}", told(&game));
    assert_eq!(game.notice, None, "no menu is open to show it");
    game.push(Screen::Pause).expect("the screen opens");
    game.push(Screen::Options).expect("the screen opens");
    tap(&mut game, Key::Escape);
    assert_eq!(game.screens, vec![Screen::Pause], "the screen closes");
    assert!(game.notice.is_some(), "the menu on top says it");
    // The exit reports it, and the world is saved and closed all the same.
    assert!(game.shutdown().is_err());
    assert!(game.session().is_none());
    game.open_world("no_write").expect("the world is free to open");
  }

  #[test]
  fn r545_f3_opens_the_window_when_let_go_and_closes_it_on_press() {
    let mut game = readout_game("keys");
    let down = InputEvent::KeyDown {
      key: Key::F3,
      repeat: false,
    };
    game.handle_input(down).expect("F3 goes down");
    assert!(game.screens.is_empty(), "the window waits for the release");
    game.handle_input(InputEvent::KeyUp(Key::F3)).expect("F3 goes up");
    assert_eq!(game.screens, vec![Screen::Debug]);
    // The window does not hold the world still: the readout is live.
    let paused = game.session().expect("a world").paused;
    assert!(!paused, "the Debug window does not pause the world");
    game.handle_input(down).expect("F3 goes down");
    assert!(game.screens.is_empty(), "F3 closes the window on press");
    game.handle_input(InputEvent::KeyUp(Key::F3)).expect("F3 goes up");
    assert!(game.screens.is_empty(), "the release opens nothing");
  }

  #[test]
  fn r545_the_f3_chords_work_and_open_no_window() {
    let mut game = readout_game("chords");
    assert!(!game.hitboxes_shown());
    game
      .handle_input(InputEvent::KeyDown {
        key: Key::F3,
        repeat: false,
      })
      .expect("F3 goes down");
    tap(&mut game, Key::B);
    game.handle_input(InputEvent::KeyUp(Key::F3)).expect("F3 goes up");
    assert!(game.hitboxes_shown(), "F3 with B shows the hitboxes");
    assert!(game.screens.is_empty(), "a chord opens no window");
  }

  #[test]
  fn r545_escape_and_done_close_the_window() {
    let mut game = readout_game("close");
    tap(&mut game, Key::F3);
    assert_eq!(game.screens, vec![Screen::Debug]);
    tap(&mut game, Key::Escape);
    assert!(game.screens.is_empty(), "Escape closes the window");
    tap(&mut game, Key::F3);
    click_button(&mut game, DebugOption::ALL.len());
    assert!(game.screens.is_empty(), "Done closes the window");
  }

  #[test]
  fn r545_a_click_ticks_a_row_and_the_readout_follows_at_once() {
    let mut game = readout_game("click");
    assert!(game.target_lines().is_empty(), "everything starts off");
    tap(&mut game, Key::F3);
    click_button(&mut game, DebugOption::TargetReadout.index());
    assert_eq!(game.target_lines(), ["Stone"]);
    click_button(&mut game, DebugOption::Coordinates.index());
    assert_eq!(game.target_lines(), ["Stone", "0 65 3"]);
    click_button(&mut game, DebugOption::Coordinates.index());
    assert_eq!(game.target_lines(), ["Stone"]);
    click_button(&mut game, DebugOption::TargetReadout.index());
    assert!(game.target_lines().is_empty());
    assert_eq!(game.screens, vec![Screen::Debug], "the window stays");
  }

  #[test]
  fn r545_a_tick_is_kept_in_the_options_file() {
    let mut game = readout_game("kept");
    tap(&mut game, Key::F3);
    click_button(&mut game, DebugOption::Coordinates.index());
    let path = game.config.game_dir.join(OPTIONS_FILE);
    let mut bindings = KeyBindings::new();
    let loaded =
      Settings::load(&path, &mut bindings).expect("the file loads");
    assert!(loaded.debug.get(DebugOption::Coordinates));
    assert!(!loaded.debug.get(DebugOption::TargetReadout));
  }

  #[test]
  fn r549_a_failed_write_of_a_tick_is_told_in_chat_and_ends_nothing() {
    let mut game = readout_game("unwritable");
    // A folder stands where the options file goes: no write succeeds.
    let path = game.config.game_dir.join(OPTIONS_FILE);
    if path.exists() {
      std::fs::remove_file(&path).expect("the old file goes");
    }
    std::fs::create_dir(&path).expect("a folder in the way");
    tap(&mut game, Key::F3);
    // `click_button` fails the test when the click returns an error.
    click_button(&mut game, DebugOption::Coordinates.index());
    let ticked = game.settings.debug.get(DebugOption::Coordinates);
    assert!(ticked, "the choice is kept in memory");
    assert_eq!(game.screens, vec![Screen::Debug], "the window stays");
    let said: String = game
      .chat_lines()
      .into_iter()
      .filter(|(_, _, system)| *system)
      .map(|(row, _, _)| row)
      .collect();
    assert!(said.contains("were not saved"), "{said}");
    // The next click works as well, and unticks the row.
    click_button(&mut game, DebugOption::Coordinates.index());
    assert!(!game.settings.debug.get(DebugOption::Coordinates));
  }

  #[test]
  fn r545_the_classic_overlay_is_a_row_of_the_window() {
    let mut game = readout_game("classic");
    let (left, right) = game.debug_lines(60.0);
    assert!(left.is_empty() && right.is_empty(), "off by default");
    tap(&mut game, Key::F3);
    click_button(&mut game, DebugOption::ClassicOverlay.index());
    let (left, _) = game.debug_lines(60.0);
    assert!(left.iter().any(|l| l.ends_with("FPS")), "{left:?}");
    click_button(&mut game, DebugOption::ClassicOverlay.index());
    assert!(game.debug_lines(60.0).0.is_empty());
  }

  #[test]
  fn r562_a_mouse_button_repeats_every_fourth_tick_and_a_key_every_tick() {
    // The owner's issue right_click: 5 blocks a second on a mouse button
    // and 20 on a keyboard key, at 20 ticks a second.
    assert_eq!(use_repeat_ticks(Key::MouseRight), 4);
    assert_eq!(use_repeat_ticks(Key::MouseLeft), 4);
    assert_eq!(use_repeat_ticks(Key::MouseMiddle), 4);
    assert_eq!(use_repeat_ticks(Key::R), 1);
    assert_eq!(use_repeat_ticks(Key::Space), 1);
  }

  #[test]
  fn r562_the_input_carries_the_repeat_of_the_bound_key() {
    // No world is needed: the input is built from the keys alone.
    let config = GameConfig::in_game_dir(budget_scratch("r562"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    let mouse = game.player_input(0).use_repeat;
    assert_eq!(mouse, Some(4), "the right button is the default");
    game.bindings.set(Action::UseItem, Some(Key::R));
    let key = game.player_input(0).use_repeat;
    assert_eq!(key, Some(1), "a keyboard key");
    game.bindings.set(Action::UseItem, None);
    let unbound = game.player_input(0).use_repeat;
    assert_eq!(unbound, None, "an unbound use action repeats nothing");
  }
}
