//! Game: screens, settings, and the optional session.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use haiku_audio::Audio;
use haiku_content::{Content, Enchantment, StatusEffect};
use haiku_core::{
  mix64, BlockPos, ChunkPos, DimensionId, Rgb, Rng, VersionInfo, WorldSeed,
  TICK_MILLIS,
};
use haiku_gen::Generator;
use haiku_items::{
  BlockEntity, BookId, BookText, ClickAction, Hand, Menu, MenuKind,
  SignSide, SlotRef, SIGN_LINES,
};
use haiku_player::{
  GameMode, MainHand, Perspective, Player, PlayerInput, TotemLibrary,
};
use haiku_save::{
  LevelData, SaveError, SaveLayout, VersionCheck, WorldSave, WorldSummary,
};
use haiku_world::{BlockHit, Clock, Difficulty, GameRules, Weather};
use jiff::tz::TimeZone;

use crate::action::Action;
use crate::chat::{Chat, SCROLL_STEP};
use crate::chat_file::ChatFile;
use crate::chat_place::ChatPlace;
use crate::chat_row::ChatRow;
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
use crate::dragon_op::DragonOp;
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
use crate::screen_layout::{tell_stews, veil_cooling, ScreenLayout};
use crate::session::{Session, CATCH_UP_LIMIT, COPY_LIMIT};
use crate::text_edit::{Modifiers, TextEdit, MAX_FIELD_CHARS};
use crate::settings::{
  fov_effects_from_fraction, Settings, FRAMERATE_STEP, MAX_FOV,
  MAX_FRAMERATE, MAX_RENDER_DISTANCE, MAX_SIMULATION_DISTANCE, MIN_FOV,
  MIN_FRAMERATE, MIN_RENDER_DISTANCE, MIN_SIMULATION_DISTANCE,
};
use crate::ui_frame::UiFrame;
use crate::ui_prim::UiPrim;
use crate::use_sample::UseSample;
use crate::use_trace::UseTrace;
use crate::world_counts::WorldCounts;
use crate::world_info::{detail_lines, list_lines, now_ms};
use crate::world_picture::WORLD_PICTURE_FILE;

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

/// The status while the last save of a world runs (L5469, R585).
const SAVING_WORLD: &str = "Saving world";

/// The time that the copies of the last save of a world may take in one
/// frame of the screen that shows it, behind which nobody plays (R585).
/// APPROX, our own tunable.
const LEAVE_LIMIT: Duration = Duration::from_millis(8);

/// The share of the time since the last frame that the copies of a save
/// may take in a paused world, when that is more than the fixed limit: one
/// part in this many (R585). At 60 frames a second an eighth is the 2 ms of
/// `COPY_LIMIT`, and slower frames do not make the save much longer.
/// APPROX, our own tunable.
const STILL_SHARE: u32 = 8;

/// A paused world whose frames come this far apart is in a hidden window,
/// which draws about one frame a second, since the surface waits for a
/// screen that takes none. Nobody sees these frames, so the save may take
/// as long as this in each of them, and is over after a few (R585).
/// APPROX, our own tunable.
const HIDDEN_GAP: Duration = Duration::from_millis(500);

/// The highest pitch the player can look, in degrees. The spec gives no
/// look limit, so this is our own value (R126).
const PITCH_LIMIT: f32 = 90.0;

/// The ticks a selected item name stays on screen (L5567).
const HELD_NAME_TICKS: u64 = 40;

/// The smallest GUI scale of a screen (APPROX): one with slots, since the
/// owner asked for more resolution there (features/inventory_icons.md,
/// R589), and any other, since the text of the menus looked wrong (R614).
/// At scale 1 an item has 16 pixels on a side and a letter 8, half of what
/// the pictures and the font of Faithful hold; at 2 every texel is shown.
const SCREEN_SCALE: u32 = 2;

/// The smallest GUI scale of the chat, open and closed (APPROX, R592). The
/// owner asked for "greater resolution in its render" (features/chat.md).
/// At scale 1 a letter has 8 pixels in height, half of what the font of
/// Faithful holds; at 2 it shows every texel of it.
const CHAT_SCALE: u32 = 2;

/// The smallest GUI scale of the bars at the top of the picture (APPROX,
/// R640; docs/dragon_design.md, 10.1). At the scale 1 of the owner's HUD the
/// bar of the dragon would be 182 pixels wide on a screen of 2,050.
const BOSS_SCALE: u32 = 3;

/// The smallest canvas width in units (L5409).
const MIN_CANVAS_W: u32 = 320;

/// The smallest canvas height in units (L5409).
const MIN_CANVAS_H: u32 = 240;

/// The framebuffer before the window reports its size, at GUI scale 1
/// (L5409).
const START_FRAMEBUFFER: (u32, u32) = (320, 240);

/// The command names offered as suggestions, in `Command::parse` order
/// (L4293, L4295).
const COMMAND_NAMES: [&str; 23] = [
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
  "totem",
  "enchant",
  "ship",
  "dream",
  "dragon",
];

/// The most names of enchantments offered as suggestions at once (R590).
/// APPROX, our own tunable: 20 lines fit over the input line of the
/// smallest canvas, and a letter more shortens the list.
const MOST_NAMES: usize = 20;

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

/// The notice on the reading screen when the inventory has no room for the
/// book on the lectern. Own text (APPROX, R601).
const NO_ROOM_FOR_BOOK: &str = "There is no room for the book";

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
  /// The animations of a totem's pop, given to each session (R580): the
  /// game's own only, until the app has read the resource packs.
  totem_library: Rc<TotemLibrary>,
  /// The text of each book of an End ship (R601): none until the app has
  /// given them (`set_book_texts`).
  book_texts: HashMap<BookId, BookText>,
  /// The key bindings (12.10.1).
  pub(crate) bindings: KeyBindings,
  /// The chat history and the input line (12.7).
  pub(crate) chat: Chat,
  /// The file that keeps what the player sends in the chat, or None in a
  /// run that keeps nothing: until `start_chat`, or when the file could
  /// not be read (R592).
  chat_file: Option<ChatFile>,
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
  /// Whether the renderer has built the land near the player, which the
  /// loading screen of a trip into the dream or home from it waits for.
  /// `None` in a run that draws nothing, where there is nothing to wait for
  /// (R618).
  near_built: Option<bool>,
  /// The share of the terrain meshed, shown by the loading bar (R143).
  terrain_progress: f32,
  /// The wall time that the main-thread chunk work of one tick may take
  /// during play, or `None` for no limit (lag stage 24). `tick` hands it
  /// to the session, and a larger one while the loading screen is up.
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
  /// The look of the first press of a button that aims since the last
  /// tick, or None. The next tick aims along it (R586).
  aimed: Option<(f32, f32)>,
  /// Whether Control was held when the drop key went down in the world, so
  /// that the whole stack is dropped (R595).
  drop_whole: bool,
  /// The moment that the last frame showed, which the ticks follow.
  pub(crate) last_frame: Option<Instant>,
  /// The wall time of the last frame, for the lag log (R586).
  last_drawn: Option<Instant>,
  /// Time not yet turned into ticks.
  pub(crate) tick_accum: Duration,
  /// Whether a frame was drawn since the world was paused, so that the
  /// view stands still between the two ticks it stopped at (R586).
  stopped: bool,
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
  /// The slider of the screen on top that the mouse has hold of, by its
  /// place among the sliders, or None (R609, R656).
  pub(crate) sliding: Option<usize>,
  /// The GUI scale of the settings as it was when that slider was taken
  /// hold of, by which everything is drawn until it is let go (R656).
  pub(crate) held_scale: Option<u32>,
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
  /// Whether the open world is left for the title screen, which comes once
  /// the world is saved (R585).
  leaving: bool,
  /// The file for the picture of the world that the player has just left,
  /// until the window takes it (R606).
  last_picture: Option<PathBuf>,
  /// The item name and display name of the main hand, when it holds
  /// one.
  pub(crate) held_key: Option<(&'static str, String)>,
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
  /// every session plays its footsteps through (R385), and it is given the
  /// volumes of the options (R609); a headless run gives `Audio::silent()`.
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
    audio.set_volumes(settings.sounds);
    Ok(Game {
      settings,
      config,
      content,
      audio: Rc::new(audio),
      totem_library: Rc::new(TotemLibrary::default()),
      book_texts: HashMap::new(),
      bindings,
      chat: Chat::new(),
      chat_file: None,
      session: None,
      session_serial: 0,
      seen_travels: 0,
      terrain_built: true,
      near_built: None,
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
      aimed: None,
      drop_whole: false,
      last_frame: None,
      last_drawn: None,
      tick_accum: Duration::ZERO,
      stopped: false,
      last_forward_tap: None,
      last_jump_tap: None,
      sprint_latch: false,
      last_world_click: None,
      clipboard: Box::new(MemoryClipboard::default()),
      cursor: (0, 0),
      framebuffer: START_FRAMEBUFFER,
      drag: None,
      sliding: None,
      held_scale: None,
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
      leaving: false,
      last_picture: None,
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

  /// Runs a frame that shows the world as it is at `now` (`frame_at`).
  ///
  /// # Errors
  ///
  /// Whatever a tick returns.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks during a tick (see `Session::tick`).
  pub fn frame(&mut self, now: Instant) -> Result<u32, GameError> {
    self.frame_at(now, now)
  }

  /// Runs the ticks that are due at `moment`, at most
  /// `MAX_TICKS_PER_FRAME`, for a frame that begins at `now`.
  ///
  /// The two differ in a window, where `moment` goes on at the even pace
  /// of the screen while a frame begins as late as the work of the one
  /// before it made it (R586). The lag log follows `now`.
  ///
  /// No tick runs without a session or while the session is paused, and
  /// the time of those frames is not banked. A save that is under way goes
  /// on in a paused world too (R585). Returns the ticks run.
  ///
  /// # Errors
  ///
  /// Whatever a tick returns, and `GameError::Save` when the last save of
  /// a world that is left fails.
  ///
  /// # Panics
  ///
  /// When a world invariant breaks during a tick (see `Session::tick`).
  pub fn frame_at(
    &mut self,
    now: Instant,
    moment: Instant,
  ) -> Result<u32, GameError> {
    let since = |last: Option<Instant>, at: Instant| match last {
      Some(prev) => at.saturating_duration_since(prev),
      None => Duration::ZERO,
    };
    let elapsed = since(self.last_frame, moment);
    let gap = since(self.last_drawn, now);
    self.last_frame = Some(moment);
    self.last_drawn = Some(now);
    self.perf.add(Counter::Frames, 1);
    self.perf.note_frame_gap(gap);
    let run = self.run_due_ticks(elapsed)?;
    // The time that really went by, also what `leave_out` keeps from the
    // world: a hidden window has long frames to save in (R585).
    self.save_while_still(gap)?;
    // The view of this very frame looks the way that a trip or a respawn
    // turned the player, not the frames after the next tick alone (R586).
    self.face_as_set();
    self.hear(moment);
    self.write_perf_summary(now);
    Ok(run)
  }

  /// Lets the sounds of the open world be heard as the view of the frame at
  /// `moment` has it, with the mouse of this very frame (R608; see
  /// `Session::hear`).
  fn hear(&self, moment: Instant) {
    let partial = self.partial_tick(moment);
    let (yaw, _) = self.view_look(partial);
    if let Some(session) = self.session.as_ref() {
      session.hear(yaw, partial);
    }
  }

  /// Goes on with the save of a paused world, as that of the pause menu
  /// (L5083, R585), in a frame that comes `elapsed` after the last one. A
  /// world that is left shows how far its last save is, and closes when
  /// that is done.
  ///
  /// # Errors
  ///
  /// `GameError::Save` when a save fails for another reason than the disk,
  /// or when the disk refuses the last save twice.
  fn save_while_still(
    &mut self,
    elapsed: Duration,
  ) -> Result<(), GameError> {
    let Some(session) = self.session.as_mut() else {
      return Ok(());
    };
    if !session.paused {
      return Ok(());
    }
    session.save_while_still(still_limit(self.leaving, elapsed))?;
    if !self.leaving {
      return Ok(());
    }
    if !session.is_saving() {
      return self.save_and_quit();
    }
    let share = session.save_share();
    for screen in &mut self.screens {
      if let Screen::Loading { progress, .. } = screen {
        *progress = share;
      }
    }
    Ok(())
  }

  /// Leaves `held` out of the time of the world: the window system held
  /// the last frame up for so long, as it may with a window that nobody
  /// sees (R586). The ticks of that time do not pile up; the world stood
  /// still.
  pub fn leave_out(&mut self, held: Duration) {
    self.last_frame = self.last_frame.map(|at| at + held);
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
    match self.session.as_ref() {
      None => {
        self.tick_accum = Duration::ZERO;
        return Ok(0);
      }
      Some(session) if session.paused => {
        // The view stops where the pause found it, at most a tick on, and
        // goes on from there. Put back to the tick before, it jumped by
        // up to a tick of flight (R586).
        if !self.stopped {
          self.tick_accum = (self.tick_accum + elapsed).min(TICK_DURATION);
          self.stopped = true;
        }
        return Ok(0);
      }
      Some(_) => self.stopped = false,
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
  /// ticks under the chunk budget of `set_chunk_budget`, or a larger one
  /// while the loading screen is up (lag stage 24, R584), and is told
  /// whether that screen is up (`Session::curtain`, R603). After the tick
  /// the chat ages, the held item is tracked, and the loading and death
  /// screens follow the player.
  ///
  /// A tick with a change of dimension saves the old one, and the world
  /// stands still in it. Its time is left out (`leave_out`), or every trip
  /// would be followed by ticks that pile up and by a line about lag (R618).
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
    self.face_as_set();
    let input_started = Instant::now();
    let input = self.player_input(now);
    let input_time = input_started.elapsed();
    let chunk_budget = self.session_chunk_budget();
    let curtain = self.curtain_is_up();
    let started = Instant::now();
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    session.chunk_budget = chunk_budget;
    session.curtain = curtain;
    let travels = session.travels();
    let lines = session.tick_with_input_time(&input, input_time)?;
    let travelled = session.travels() != travels;
    // R554: a boat turns its rider's look with it.
    self.yaw += session.player.take_turned();
    if travelled {
      self.leave_out(started.elapsed());
    }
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

  /// Takes the look that a portal or a respawn set the player down with,
  /// in the last tick or since, for the next input and for the view (R538,
  /// R572, R586). A respawn gives the pitch too. A press before it aimed
  /// at the place he left, so its look is forgotten.
  fn face_as_set(&mut self) {
    let facing = self.session.as_mut().and_then(Session::take_facing);
    if let Some((yaw, pitch)) = facing {
      self.aimed = None;
      self.yaw = yaw;
      if let Some(pitch) = pitch {
        self.pitch = pitch;
      }
    }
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
  /// Zero without a session. A paused world keeps the fraction that it
  /// stopped at (R586).
  pub fn partial_tick(&self, now: Instant) -> f32 {
    let (Some(session), Some(prev)) =
      (self.session.as_ref(), self.last_frame)
    else {
      return 0.0;
    };
    let pending = if session.paused {
      self.tick_accum
    } else {
      self.tick_accum + now.saturating_duration_since(prev)
    };
    let fraction = pending.as_secs_f64() / TICK_DURATION.as_secs_f64();
    fraction.clamp(0.0, 1.0) as f32
  }

  /// The yaw and the pitch of the frame at `partial` of the way to the
  /// next tick, in degrees (R586): the look of the game with the mouse
  /// motion that has reached no tick yet.
  ///
  /// The next tick takes that motion in the same way (`take_motion`), so
  /// the view does not move when it runs. The rules and the aim keep the
  /// look of the tick, which is that of the click in a tick with one
  /// (`player_input`); the ear turns with the view (`hear`, R608). In a
  /// boat the view turns with the boat between two ticks
  /// (`Player::seen_yaw`).
  pub fn view_look(&self, partial: f32) -> (f32, f32) {
    let (yaw, pitch) = self.look_with_mouse();
    match self.session.as_ref() {
      Some(session) => (session.player.seen_yaw(yaw, partial), pitch),
      None => (yaw, pitch),
    }
  }

  /// The block under the crosshair of a frame that looks along `look`, a
  /// yaw and a pitch, or None when none is in reach (R586).
  pub fn view_target(&self, look: (f32, f32)) -> Option<BlockHit> {
    self.session.as_ref()?.block_along(look)
  }

  /// The look with the mouse counts since the last tick applied: their
  /// yaw and pitch in degrees (12.9.4).
  fn look_with_mouse(&self) -> (f32, f32) {
    let turn = self.settings.degrees_per_count();
    let sign_x = if self.settings.invert_x { -1.0 } else { 1.0 };
    let sign_y = if self.settings.invert_y { -1.0 } else { 1.0 };
    let yaw = self.yaw + self.mouse_dx as f32 * turn * sign_x;
    let pitch = self.pitch + self.mouse_dy as f32 * turn * sign_y;
    (yaw, pitch.clamp(-PITCH_LIMIT, PITCH_LIMIT))
  }

  /// Takes the mouse counts since the last tick into the look. The view
  /// shows them already, so it does not move by this (R586).
  fn take_motion(&mut self) {
    (self.yaw, self.pitch) = self.look_with_mouse();
    self.mouse_dx = 0.0;
    self.mouse_dy = 0.0;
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
        self.release_slider(key);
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
        self.wake_pointer();
        self.drag_slider();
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

  /// The seconds since the game started, by which all that moves on a menu
  /// goes.
  pub(crate) fn seconds(&self) -> f32 {
    self.started.elapsed().as_secs_f32()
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
    let window = (canvas_w, canvas_h);
    let (canvas_w, canvas_h) = layout_canvas(canvas_w, canvas_h);
    let layout = ScreenLayout::new(
      (canvas_w, canvas_h),
      self.cursor,
      self.session.is_some(),
      self.seconds(),
    );
    let mut frame = match top {
      Screen::Title { splash } => layout.title(splash, &version_text()),
      Screen::SelectWorld {
        search,
        selected,
        scroll,
      } => {
        let rows: Vec<(String, Vec<String>)> = self
          .filtered_worlds(search.text())
          .iter()
          .map(|world| (world.folder.clone(), list_lines(world)))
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
      Screen::Loading {
        status,
        progress,
        over,
      } => layout.loading(status, *progress, *over),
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
      Screen::Video => layout.video(&self.settings),
      Screen::Sounds => layout.sounds(&self.settings.sounds),
      Screen::MobSounds { scroll } => {
        layout.mob_sounds(&self.settings.sounds, *scroll, self.content)
      }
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
        let place = self.chat_place(window, self.framebuffer);
        let rows = place.rows(&self.chat, true);
        let text = self.chat.input();
        let input =
          (text.as_str(), self.chat.cursor(), self.chat.selection());
        let suggestions = self.chat_suggestions();
        let highlight = self.chat.highlight_in(suggestions.len());
        layout.chat(&place, rows, input, &suggestions, highlight)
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
      Screen::Book { book, page, .. } => {
        let session = self.session.as_ref();
        let loose = session.is_some_and(Session::may_take_book);
        layout.book(self.book_text(*book), *page, loose)
      }
      Screen::Wake(view) => {
        let session = self
          .session
          .as_ref()
          .expect("the screen of the bath opens only in a world");
        let older = session.misses_old_beds();
        layout.wake(view, &session.wake_cards(), older)
      }
    };
    // The slider that is held stays lit, also with the cursor over
    // another control (R609).
    if let Some(held) = self.sliding {
      frame.show_held(held);
    }
    // The description of a suspicious stew names its effects in Creative
    // mode only (suspicious stew document, 4; R596).
    let player = self.session.as_ref().map(|session| &session.player);
    if player.is_some_and(|p| p.game_mode == GameMode::Creative) {
      tell_stews(&mut frame);
    }
    // What cannot be used yet shows it in every window, as it does in the
    // hotbar (L5563; R650).
    if let Some(player) = player {
      let content = self.content;
      veil_cooling(&mut frame, |stack| {
        player.cooldown_share(stack.def(content).kind)
      });
    }
    // R561: the hotbar row of the Item Selection screen takes the drags
    // of a container.
    let slotted = matches!(
      top,
      Screen::Container | Screen::CreativeInventory { .. }
    );
    if self.effects_listed() {
      let session = self.session.as_ref();
      let player = &session.expect("the inventory needs a world").player;
      let menu = player.menu.as_ref();
      let menu = menu.expect("the inventory shows an open menu");
      let effects = player.shown_effects(self.settings.lingering_effects);
      layout.effect_list(&mut frame, menu, &effects);
    }
    if let (true, Some(drag)) = (slotted, self.drag.as_ref()) {
      mark_dragged(&mut frame, drag.slots());
      self.show_drag(&mut frame, drag);
    }
    let shown = self.notice.as_ref();
    // R620: nothing lies over the white of the bath.
    let bare = matches!(top, Screen::Chat | Screen::Wake(_));
    let notice = shown.filter(|_| !bare);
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

  /// The GUI scale of the screen on top for a framebuffer of the given size
  /// (12.1.1): that of the HUD, and `SCREEN_SCALE` at least, as far as the
  /// window has room (R589, R614). The chat has its own (R592). Without a
  /// screen it is that of the HUD.
  pub fn gui_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32 {
    let scale = self.hud_scale(framebuffer_w, framebuffer_h);
    match self.screens.last() {
      None => scale,
      Some(Screen::Chat) => self.chat_scale(framebuffer_w, framebuffer_h),
      Some(_) => {
        let largest = largest_gui_scale(framebuffer_w, framebuffer_h);
        scale.max(SCREEN_SCALE.min(largest))
      }
    }
  }

  /// The GUI scale of the chat, open and closed, for a framebuffer of the
  /// given size: that of the HUD, and `CHAT_SCALE` at least, as far as the
  /// window has room (R592).
  pub fn chat_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32 {
    let largest = largest_gui_scale(framebuffer_w, framebuffer_h);
    let scale = self.hud_scale(framebuffer_w, framebuffer_h);
    scale.max(CHAT_SCALE.min(largest))
  }

  /// The GUI scale of the bars at the top of the picture for a framebuffer
  /// of the given size: that of the HUD, and `BOSS_SCALE` at least, as far
  /// as the window has room (R640).
  pub fn boss_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32 {
    let largest = largest_gui_scale(framebuffer_w, framebuffer_h);
    let scale = self.hud_scale(framebuffer_w, framebuffer_h);
    scale.max(BOSS_SCALE.min(largest))
  }

  /// The GUI scale of the settings for a framebuffer of the given size
  /// (12.1.1), at which the HUD is drawn.
  ///
  /// Auto (0 in the settings) takes the largest scale whose canvas is at
  /// least 320 by 240 units (L5409). A chosen scale is capped at that
  /// largest scale, and is at least 1. While a slider is held it is the
  /// scale from before (R656).
  pub fn hud_scale(&self, framebuffer_w: u32, framebuffer_h: u32) -> u32 {
    let largest = largest_gui_scale(framebuffer_w, framebuffer_h);
    match self.held_scale.unwrap_or(self.settings.gui_scale) {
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
    self.aimed = None;
    self.yaw = yaw;
    self.pitch = pitch.clamp(-90.0, 90.0);
  }

  /// The rows of the chat that the HUD draws at `chat_scale` in a
  /// framebuffer of `framebuffer` pixels (width, height), oldest first.
  ///
  /// A line fades as it ages (L5663). With the chat open there are none:
  /// the chat screen draws the lines itself, opaque and more of them, at
  /// the same place (R552, R592).
  pub fn chat_lines(&self, framebuffer: (u32, u32)) -> Vec<ChatRow> {
    if self.chat_open() {
      return Vec::new();
    }
    self.chat_place_in(framebuffer).rows(&self.chat, false)
  }

  /// The place of the chat in a framebuffer of `framebuffer` pixels.
  fn chat_place_in(&self, framebuffer: (u32, u32)) -> ChatPlace {
    let (width, height) = framebuffer;
    let scale = self.chat_scale(width, height);
    let canvas = (canvas_side(width, scale), canvas_side(height, scale));
    self.chat_place(canvas, framebuffer)
  }

  /// The place of the chat on its canvas of `canvas` units, in a
  /// framebuffer of `framebuffer` pixels, for the open and the closed chat
  /// alike (R592).
  fn chat_place(
    &self,
    canvas: (i32, i32),
    framebuffer: (u32, u32),
  ) -> ChatPlace {
    let (width, height) = framebuffer;
    let hud = self.hud_scale(width, height);
    ChatPlace::new(canvas, hud, self.chat_scale(width, height))
  }

  /// Gives the chat what it has from this computer and its owner: the time
  /// zone, and what the player sent in earlier sessions, for Up and Down.
  /// What he sends from here on is kept (R592).
  ///
  /// The window calls this once. A headless run and a test do not, so that
  /// they neither read the file of the owner nor write it, and they tell
  /// the time in UTC.
  ///
  /// Without a zone the times are in UTC, which standard error says. A file
  /// that cannot be read is told on the title screen and in the chat, and
  /// is left as it is, so nothing of this session is kept then.
  pub fn start_chat(&mut self) {
    match TimeZone::try_system() {
      Ok(zone) => self.chat.set_zone(zone),
      Err(reason) => eprintln!(
        "haiku_craft: no time zone ({reason}); the chat tells the time in \
         UTC"
      ),
    }
    let file = ChatFile::new(&self.config.game_dir);
    match file.read() {
      Ok(sent) => {
        self.chat.remember(sent);
        self.chat_file = Some(file);
      }
      Err(reason) => {
        let line = format!(
          "The chat history was not read and is not kept: {reason}"
        );
        // The line of the chat fades behind the first loading screen, so
        // the title screen says it too.
        self.notice = Some(line.clone());
        self.system_message(line);
      }
    }
  }

  /// Adds the line that the player has just sent to the file of the chat,
  /// if there is one, so that a crash loses nothing. A write that fails is
  /// told in the chat, once, and ends nothing (R592).
  fn keep_sent(&mut self) {
    let Some(file) = self.chat_file.as_mut() else {
      return;
    };
    let sent = self.chat.sent().back().expect("a line was just sent");
    if let Some(reason) = file.add(sent) {
      self.system_message(reason);
    }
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
    let (_, display) = self.held_key.as_ref()?;
    let age = session.world.game_time.saturating_sub(self.held_since);
    if age >= HELD_NAME_TICKS {
      return None;
    }
    let alpha = 1.0 - age as f32 / HELD_NAME_TICKS as f32;
    Some((display.clone(), alpha))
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

  /// Whether F1 hides the HUD (12.5), or the colour of a sleep does, whose
  /// trip begins as soon as the disk has taken the world: the loading screen
  /// that follows is that colour and nothing else (R704).
  pub fn hud_hidden(&self) -> bool {
    self.hud_hidden || self.session.as_ref().is_some_and(Session::sets_out)
  }

  /// Whether the screen on top lists the status effects: the inventory, on
  /// both tabs of Creative mode too. The HUD leaves their icons out then
  /// (L5608; R597).
  pub fn effects_listed(&self) -> bool {
    match self.screens.last() {
      Some(Screen::Container) => {
        let menu =
          self.session.as_ref().and_then(|s| s.player.menu.as_ref());
        menu.is_some_and(|menu| menu.kind == MenuKind::Inventory)
      }
      Some(Screen::CreativeInventory { .. }) => true,
      _ => false,
    }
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
    let overworld = DimensionId::Overworld;
    let land = Generator::for_world(options.world_type, overworld, seed, c);
    let spawn = land.find_spawn();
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
      dimension: overworld,
      portals: Vec::new(),
      strongholds: haiku_save::StrongholdRecord::new(),
      end: haiku_save::EndRecord::default(),
      dream: haiku_save::DreamRecord::default(),
      world_type: options.world_type,
      dragon: haiku_core::DragonRecord::default(),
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
    self.keep_totem_turn();
    let session = self.session.take().ok_or(GameError::NoSession)?;
    self.leaving = false;
    self.held_key = None;
    self.screens.clear();
    self.screens.push(Screen::Title {
      splash: String::new(),
    });
    session.close()
  }

  /// Leaves the open world for the title screen as `save_and_quit` does,
  /// behind a screen that says so (12.2.6, R585). The frames that follow
  /// save the world and then open the title screen.
  ///
  /// # Errors
  ///
  /// `GameError::NoSession` when no world is open.
  fn leave_world(&mut self) -> Result<(), GameError> {
    self.last_picture = self.open_world_picture();
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    session.hush();
    session.begin_last_save();
    session.paused = true;
    self.leaving = true;
    self.held_key = None;
    self.screens.clear();
    self.screens.push(Screen::Loading {
      status: SAVING_WORLD.to_string(),
      progress: 0.0,
      over: None,
    });
    Ok(())
  }

  /// The file that holds the picture of the world in `folder` for the list
  /// of worlds, which need not be there (R606).
  pub fn world_picture(&self, folder: &str) -> PathBuf {
    self.save_layout().world_dir(folder).join(WORLD_PICTURE_FILE)
  }

  /// Whether a frame of the open world shows what it could be known by in
  /// the list of worlds (R606): no loading screen is before it, nor that of
  /// the bath, behind which the world is not drawn (R620), and the player is
  /// neither dead nor blind. Whether the land at his eyes is
  /// loaded is for the window to see, which draws no world without it.
  pub fn world_in_view(&self) -> bool {
    let Some(session) = self.session.as_ref() else {
      return false;
    };
    let covered = self.screens.iter().any(|screen| {
      matches!(
        screen,
        Screen::Loading { .. } | Screen::Death { .. } | Screen::Wake(_)
      )
    });
    let effects = &session.player.effects;
    let blind = effects.get(StatusEffect::Blindness).is_some();
    !covered && !session.player.dead && !blind
  }

  /// The file for a picture of the open world, or None when there is no
  /// world or a frame of it makes no good one (`world_in_view`, R606).
  pub fn open_world_picture(&self) -> Option<PathBuf> {
    let session = self.session.as_ref()?;
    self
      .world_in_view()
      .then(|| session.save.dir().join(WORLD_PICTURE_FILE))
  }

  /// The file for the last picture of a world that the player has left for
  /// the title screen since the last call, or None when he left none in
  /// view (R606). The world is still open and stands as he saw it last, if
  /// the call comes before the next frame.
  pub fn take_last_picture(&mut self) -> Option<PathBuf> {
    self.last_picture.take()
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

  /// The distance in chunks up to which the land is to be drawn: the render
  /// distance of the options, and in the dream less when that is far
  /// (`Session::drawn_distance`; R616). Whoever draws asks here and not the
  /// options: the loading screen waits for what the renderer asks for, and
  /// the session makes no more land than this.
  pub fn drawn_distance(&self) -> u32 {
    let chosen = self.settings.render_distance;
    self
      .session
      .as_ref()
      .map_or(chosen, Session::drawn_distance)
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

  /// Tells the game whether the renderer has built the land near the player.
  /// The loading screen of a trip into the dream or home from it waits for
  /// no more than that: the rest of the land comes in behind the colour of
  /// the sleep, which clears slowly (docs/aether_design.md, 8.4; R618).
  pub fn set_near_built(&mut self, built: bool) {
    self.near_built = Some(built);
  }

  /// Sets the wall time that the main-thread chunk work of one tick may
  /// take during play, or `None` for no limit (lag stage 24).
  ///
  /// `None` is the default, with which every tick does all the chunk work
  /// that is ready, as the headless modes need. The window sets a limit,
  /// so that the chunks of a border crossing are spread over several
  /// ticks and the terrain workers do the slow part. The loading screen
  /// then runs under `CATCH_UP_LIMIT` (R584).
  pub fn set_chunk_budget(&mut self, budget: Option<Duration>) {
    self.chunk_budget = budget;
  }

  /// The chunk budget that the session's next tick runs under (lag stage
  /// 24): that of `set_chunk_budget`, and at least `CATCH_UP_LIMIT` while
  /// the loading screen is anywhere on the screen stack, since the player
  /// waits for the terrain then.
  ///
  /// With no limit the slow part of making land, its decoration, stayed on
  /// this thread, and the loading screen stood still for up to half a
  /// second at a time. With one the workers do it, on several cores at
  /// once, so the world is ready sooner though each tick does less (R584).
  /// `None` when no budget is set, as in the headless modes.
  fn session_chunk_budget(&self) -> Option<Duration> {
    if self.curtain_is_up() {
      self.chunk_budget.map(|limit| limit.max(CATCH_UP_LIMIT))
    } else {
      self.chunk_budget
    }
  }

  /// Whether the loading screen is anywhere on the screen stack, so that
  /// the player does not see the world yet (R603).
  fn curtain_is_up(&self) -> bool {
    self
      .screens
      .iter()
      .any(|screen| matches!(screen, Screen::Loading { .. }))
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
    self.keep_totem_turn();
    let path = self.options_path();
    let saved = self.settings.save(&path, &self.bindings);
    if let Some(session) = self.session.take() {
      session.close()?;
    }
    saved
  }

  /// Takes the totem animations of the resource packs, for the open world
  /// and for every one after it (R580). The app calls it once it has read
  /// the packs, and again when it reads them anew.
  ///
  /// The clips of the animations are decoded here, so that no pop waits
  /// for one. A clip that does not load is taken out, and the reason goes
  /// to standard error and to `totem info`. The silent sound handle of
  /// `--no-audio` decodes none and keeps them all.
  pub fn set_totem_library(&mut self, mut library: TotemLibrary) {
    self.keep_totem_turn();
    let known = library.faults().len();
    let audio = &self.audio;
    library.check_tracks(|file| {
      audio.ready_track(file).map_err(|error| error.to_string())
    });
    for fault in &library.faults()[known..] {
      let (name, reason) = (&fault.name, &fault.reason);
      eprintln!("haiku_craft: totem animation {name}: {reason}");
    }
    self.totem_library = Rc::new(library);
    if let Some(session) = self.session.as_mut() {
      let library = Rc::clone(&self.totem_library);
      session.set_totem_library(library, &self.settings.totem_next);
    }
  }

  /// Takes the texts of the books of an End ship, those of the resource
  /// packs before the built-in ones (R601). The app calls it once it has
  /// read the packs, before the player can open a book.
  ///
  /// # Panics
  ///
  /// When a book has no text.
  pub fn set_book_texts(&mut self, texts: HashMap<BookId, BookText>) {
    for book in BookId::ALL {
      assert!(texts.contains_key(&book), "{book:?} has no text");
    }
    self.book_texts = texts;
  }

  /// The text of `book`.
  ///
  /// # Panics
  ///
  /// When the app has not given the texts (`set_book_texts`).
  fn book_text(&self, book: BookId) -> &BookText {
    self
      .book_texts
      .get(&book)
      .expect("the app gives the texts of the books at the start")
  }

  /// Keeps in the options which totem animation is next, so that the pops
  /// take their turns on in the next world and after a restart (R580). The
  /// file is written when the options are next saved, at the latest when
  /// the game shuts down. Without an animation of a pack the turn stays
  /// what it was.
  fn keep_totem_turn(&mut self) {
    let next = self.session.as_ref().and_then(Session::next_totem);
    if let Some(name) = next {
      self.settings.totem_next = name.to_string();
    }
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
    self.keep_totem_turn();
    if let Some(old) = self.session.take() {
      self.leaving = false;
      old.close()?;
    }
    let threads = self.config.gen_threads;
    let audio = Rc::clone(&self.audio);
    let mut session =
      Session::create(save, level, self.content, threads, audio)?;
    session.render_distance = self.settings.render_distance;
    session.simulation_distance = self.settings.simulation_distance;
    let library = Rc::clone(&self.totem_library);
    session.set_totem_library(library, &self.settings.totem_next);
    // The game owns the look, so it takes the one the player was saved
    // with. The mouse counts belong to the world before (R572).
    let (yaw, pitch) = (session.player.body.yaw, session.player.body.pitch);
    self.set_look(yaw, pitch);
    self.mouse_dx = 0.0;
    self.mouse_dy = 0.0;
    self.start_perf_log(&session);
    // R618: a world that was left on the way into the dream opens on it.
    let over = session.trip_colour();
    self.session = Some(session);
    self.session_serial += 1;
    self.seen_travels = 0;
    self.held_key = None;
    self.screens.clear();
    self.screens.push(Screen::Loading {
      status: LOADING_TERRAIN.to_string(),
      progress: 0.0,
      over,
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
    self.drop_slider();
    self.screens.push(screen);
    self.sync_pause()
  }

  /// Pops the top screen. The options are saved on leaving one of their
  /// screens (L5742, R572).
  fn pop(&mut self) -> Result<(), GameError> {
    self.drop_slider();
    let left = self.screens.pop();
    if matches!(
      left,
      Some(
        Screen::Options
          | Screen::Skin
          | Screen::Video
          | Screen::Sounds
          | Screen::MobSounds { .. }
          | Screen::Controls { .. }
      )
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

  /// Holds the simulation while a pause-type screen is open, and begins a
  /// save when it starts to hold (L5083), which goes on behind the screen
  /// (R585). A world that is left stands still until it is closed.
  fn sync_pause(&mut self) -> Result<(), GameError> {
    let wanted = self.leaving || self.screens.iter().any(pauses_world);
    if wanted {
      // The motion so far was made with the options of now. Left as
      // counts, it would turn the still view with a slider of the
      // Controls screen (R586).
      self.take_motion();
    }
    if let Some(session) = self.session.as_mut() {
      if session.paused != wanted {
        if wanted {
          session.hush();
          session.begin_save();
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
    self.sync_book();
    self.sync_travel();
    self.sync_sign();
    let Some(session) = self.session.as_ref() else {
      return Ok(());
    };
    let spawned = session.spawn_ready();
    let dead = session.player.dead;
    let menu_open = session.player.menu.is_some();
    let sign_open = session.player.sign_edit;
    let reading = session.reading;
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
    // which part is still going. R618: under the colour of a sleep the land
    // near him is enough.
    let covered = matches!(
      self.screens.last(),
      Some(Screen::Loading { over: Some(_), .. })
    );
    let built = if covered {
      self.near_built != Some(false)
    } else {
      self.terrain_built
    };
    let ready = spawned && built;
    let text = if spawned {
      BUILDING_TERRAIN
    } else {
      LOADING_TERRAIN
    };
    let progress = if spawned { self.terrain_progress } else { 0.0 };
    if let Some(Screen::Loading {
      status,
      progress: shown,
      ..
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
    // R601: the reading screen follows the open book. `sync_book` has
    // taken away the screen of one that is closed.
    if let Some((book, lectern)) = reading {
      let showing = |s: &Screen| matches!(s, Screen::Book { .. });
      if !self.screens.iter().any(showing) {
        self.screens.push(Screen::Book {
          book,
          page: 0,
          lectern,
        });
      }
    }
    self.sync_wake();
    self.sync_pause()
  }

  /// Takes the reading screen away, also below another screen, once the
  /// session has closed its book: after a death, a trip, or the loss of the
  /// lectern or its book. The notice of the reading screen goes with it, so
  /// that no other screen shows it (R601).
  fn sync_book(&mut self) {
    let closed = self.session.as_ref().is_some_and(|s| s.reading.is_none());
    let is_book = |s: &Screen| matches!(s, Screen::Book { .. });
    if closed && self.screens.iter().any(is_book) {
      self.screens.retain(|s| !is_book(s));
      self.notice = None;
    }
  }

  /// Shows the loading screen when the player changed dimension, and
  /// counts the change as a new world for the renderer, whose meshes
  /// belong to the old dimension (R249). On a trip into the dream or home
  /// from it that screen is the colour of the sleep and nothing else (R618).
  fn sync_travel(&mut self) {
    let Some(session) = self.session.as_ref() else {
      return;
    };
    let travels = session.travels();
    let colour = session.trip_colour();
    if travels == self.seen_travels {
      return;
    }
    self.seen_travels = travels;
    self.session_serial += 1;
    // R618: what the renderer has built is land of the old dimension. More
    // ticks may run in this frame, and he may land in one of them.
    self.near_built = self.near_built.map(|_| false);
    self.screens.retain(|s| {
      !matches!(
        s,
        Screen::Container
          | Screen::SignEdit { .. }
          | Screen::CreativeInventory { .. }
          | Screen::Wake(_)
      )
    });
    let loading =
      matches!(self.screens.last(), Some(Screen::Loading { .. }));
    if !loading {
      self.screens.push(Screen::Loading {
        status: LOADING_TERRAIN.to_string(),
        progress: 0.0,
        over: colour,
      });
    }
  }

  /// Builds the input of one tick. Consumes the mouse counts, applies
  /// them to the look direction, and detects the double taps. While a
  /// menu is open the player takes no movement or action input. The use
  /// repeat is that of the key the use action is bound to (R562).
  ///
  /// APPROX (R586): the input of a tick with a click looks where the
  /// player looked when the button went down, not where the mouse has
  /// moved since, so that the tick hits the block that was under the
  /// cross. The look of the game goes on with the mouse all the same, and
  /// the next input has it. The documents do not say which look a click
  /// has.
  fn player_input(&mut self, now: u64) -> PlayerInput {
    self.take_motion();
    let look = (self.yaw, self.pitch);
    let (yaw, pitch) = self.aimed.take().unwrap_or(look);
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
      yaw,
      pitch,
      attack: pressed(Action::Attack),
      mine: held(Action::Attack),
      use_item: pressed(Action::UseItem),
      use_held: held(Action::UseItem),
      use_repeat: self.bindings.key(Action::UseItem).map(use_repeat_ticks),
      pick_block: pressed(Action::PickBlock),
      hotbar: self.pressed.iter().find_map(|a| a.hotbar_slot()),
      drop: pressed(Action::DropItem).then_some(self.drop_whole),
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
        if action == Action::DropItem {
          // As it is now: Control may be up again before the tick.
          self.drop_whole = self.control_down;
        }
        if aims(action) && self.aimed.is_none() {
          // The whole turn of a boat is in this look, and the head stops
          // at its limit, as the view shows it.
          self.aimed = Some(self.view_look(1.0));
        }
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
          let p = session.place();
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
  /// L5545; R561). It stays shut for one whose trip waits: he is held, and
  /// what he threw out of his bag now could be there twice (R720).
  fn open_inventory(&mut self) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    if session.is_leaving() {
      return Ok(());
    }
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
      Screen::SignEdit { .. } => return self.sign_key(key, repeat),
      Screen::CreativeInventory { .. } => return self.creative_key(key),
      Screen::Book { .. } => return self.book_key(key, repeat),
      Screen::Wake(_) => {
        self.wake_key(key, repeat);
        return Ok(());
      }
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
      Some(Screen::Book { .. }) => self.close_book(),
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
        // A name that Tab took begins the list of what may follow it, in
        // which nothing is highlighted yet (R590).
        let still = |(text, _): &(String, Rgb)| texts.contains(text);
        if key == Key::Tab && !self.chat_suggestions().iter().all(still) {
          self.chat.forget_highlight();
        }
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
      self.keep_sent();
      match self.run_command(&command) {
        Ok(output) => {
          for line in output.lines {
            self.chat.push_line(line, true);
          }
        }
        Err(error) => self.chat.push_line(error.to_string(), true),
      }
    } else if let Some(message) = self.chat.submit_message() {
      self.keep_sent();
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
  /// Escape closes the screen, keeping the text. The left button presses
  /// Done, which it never did before R686: no click came here.
  fn sign_key(&mut self, key: Key, repeat: bool) -> Result<(), GameError> {
    match key {
      Key::MouseLeft if !repeat => return self.click(),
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

  /// Handles a key in the reading screen (R601): Escape and the inventory
  /// key close it, Page Up and Page Down or the two arrow keys turn the
  /// page, and the left button presses the buttons.
  fn book_key(&mut self, key: Key, repeat: bool) -> Result<(), GameError> {
    let actions = self.bindings.actions_for(key);
    if key == Key::Escape || actions.contains(&Action::Inventory) {
      return self.close_book();
    }
    match key {
      Key::PageUp | Key::Left => self.turn_page(false),
      Key::PageDown | Key::Right => self.turn_page(true),
      Key::MouseLeft if !repeat => return self.click(),
      _ => {}
    }
    Ok(())
  }

  /// Turns the open book to its next page, or to the one before, which is
  /// heard. At its ends it stays where it is (APPROX, R601).
  fn turn_page(&mut self, forward: bool) {
    let Some(&Screen::Book { book, page, .. }) = self.screens.last() else {
      return;
    };
    let count = self.book_text(book).pages().len();
    let next = if forward {
      (page + 1).min(count - 1)
    } else {
      page.saturating_sub(1)
    };
    if next == page {
      return;
    }
    if let Some(Screen::Book { page, .. }) = self.screens.last_mut() {
      *page = next;
    }
    if let Some(session) = self.session.as_mut() {
      session.hear_page();
    }
  }

  /// Takes the open book off its lectern and closes the screen. Without
  /// room in the inventory it stays, and a notice says so.
  fn take_book(&mut self) -> Result<(), GameError> {
    let session = self.session.as_mut().ok_or(GameError::NoSession)?;
    if session.take_book() {
      return self.close_book();
    }
    self.notice = Some(NO_ROOM_FOR_BOOK.to_string());
    Ok(())
  }

  /// Closes the reading screen with its notice.
  fn close_book(&mut self) -> Result<(), GameError> {
    if let Some(session) = self.session.as_mut() {
      session.reading = None;
    }
    self.notice = None;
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
    if let Some((index, _)) = frame.slider_at(x, y) {
      self.hold_slider(index);
      return Ok(());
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
          if let Some(Screen::SelectWorld { selected, .. }) =
            self.screens.last_mut()
          {
            *selected = None;
          }
          // The list stays where it is, with no empty place at its end.
          self.scroll_worlds(0);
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
        _ => self.leave_world(),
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
          2 => self.push(Screen::Video),
          3 => self.push(Screen::Sounds),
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
      // Index 0 turns VSync on or off, and index 1 the lingering effect
      // indicator (SS 2, R597). The next frame follows both (R586).
      Screen::Video => match index {
        0 => {
          self.settings.vsync = !self.settings.vsync;
          Ok(())
        }
        1 => {
          let on = self.settings.lingering_effects;
          self.settings.lingering_effects = !on;
          Ok(())
        }
        _ => self.pop(),
      },
      Screen::Sounds => match index {
        0 => self.push(Screen::MobSounds { scroll: 0 }),
        _ => self.pop(),
      },
      Screen::MobSounds { .. } => match index {
        0 => {
          self.reset_mob_volumes();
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
        _ => self.leave_world(),
      },
      Screen::SignEdit { .. } => match index {
        0 => self.close_sign(),
        _ => Ok(()),
      },
      // R601: the buttons of `ScreenLayout::book` in their order.
      Screen::Book { .. } => match index {
        0 | 1 => {
          self.turn_page(index == 1);
          Ok(())
        }
        2 => self.close_book(),
        _ => self.take_book(),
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
      // `creative_press`, never through `click`. R620: those of the screen
      // of the bath by `wake_key`.
      Screen::CreativeInventory { .. } | Screen::Wake(_) => Ok(()),
    }
  }

  /// The buttons of the Create World screen, in draw order.
  fn press_create(
    &mut self,
    options: CreateWorldOptions,
    tab: usize,
    index: usize,
  ) -> Result<(), GameError> {
    // The two tabs, the buttons of the one that is shown, Create New World
    // and Cancel. The preset has its button in a superflat world only.
    let flat = options.world_type.flat().is_some();
    let create = match tab {
      0 => 5,
      _ if flat => 4,
      _ => 3,
    };
    match (tab, index) {
      (_, 0) => self.set_tab(0),
      (_, 1) => self.set_tab(1),
      (0, 2) => self.edit_options(|o| {
        let next = next_mode(o.game_mode);
        o.choose_mode(next);
      }),
      (0, 3) => self.edit_options(|o| {
        o.difficulty = next_difficulty(o.difficulty);
      }),
      (0, 4) => self.edit_options(CreateWorldOptions::toggle_commands),
      (1, 2) => self.edit_options(CreateWorldOptions::toggle_flat),
      (1, 3) if flat => self.edit_options(CreateWorldOptions::next_preset),
      (_, i) if i == create => {
        let result = self.create_world(options);
        self.attempt(result)
      }
      _ => self.pop(),
    }
  }

  /// Sets what the slider `index` of `top` sets to the place `fraction` of
  /// its way, for `drag_slider`. Those of the volumes have `slide_volume`
  /// (R609).
  pub(crate) fn slide(&mut self, top: &Screen, index: usize, fraction: f32) {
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
          self.use_distances();
        }
        3 => {
          let span =
            (MAX_SIMULATION_DISTANCE - MIN_SIMULATION_DISTANCE) as f32;
          let distance =
            MIN_SIMULATION_DISTANCE + (fraction * span).round() as u32;
          self.settings.simulation_distance = distance;
          self.use_distances();
        }
        _ => {
          let scale = fraction * self.max_gui_scale as f32;
          self.settings.gui_scale = scale.round() as u32;
        }
      },
      Screen::Controls { .. } => {
        self.settings.sensitivity = fraction;
      }
      Screen::Video => {
        let steps = (MAX_FRAMERATE - MIN_FRAMERATE) / FRAMERATE_STEP;
        let step = (fraction * steps as f32).round() as u32;
        self.settings.max_framerate = MIN_FRAMERATE + step * FRAMERATE_STEP;
      }
      _ => {}
    }
  }

  /// Handles the mouse wheel: it scrolls the chat, the world list, the
  /// item area of the Item Selection screen (R561), the creatures of the
  /// Mob Sounds screen (R609), the islands of the screen of the bath
  /// (R620), or the patterns of a Loom (R652), or moves the hotbar in the
  /// world.
  fn wheel(&mut self, notches: f32) -> Result<(), GameError> {
    let steps = notches.round() as i32;
    if steps == 0 {
      return Ok(());
    }
    match self.screens.last() {
      Some(Screen::Chat) => {
        let drawn = self.chat_place_in(self.framebuffer).count(&self.chat);
        self.chat.scroll_by(steps * SCROLL_STEP, drawn);
      }
      Some(Screen::SelectWorld { .. }) => self.scroll_worlds(steps),
      Some(Screen::CreativeInventory { .. }) => self.creative_scroll(steps),
      Some(Screen::Container) => self.weave_scroll(steps),
      Some(Screen::MobSounds { .. }) => self.scroll_mobs(steps),
      Some(Screen::Wake(_)) => self.wake_scroll(steps),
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
    self.aimed = None;
    self.debug_armed = false;
    self.drop_slider();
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
  /// A slider that is held is let go, since the sliders move (R609).
  /// The picked island of the screen of the bath stays in view (R620).
  fn resized(&mut self, width: u32, height: u32) {
    self.drop_slider();
    let before = self.canvas();
    self.framebuffer = (width, height);
    self.max_gui_scale = largest_gui_scale(width, height);
    if self.canvas() != before {
      self.show_picked();
    }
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
  /// complete a line that starts with a slash, each as the full line. After
  /// `enchant` they are the names of the enchantments (R590), and after
  /// `dragon` the words that it takes, one after the other (R640).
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
    // Case-insensitive, as the parser is (issue case_insensitive_commands).
    let typed = rest.to_ascii_lowercase();
    if let Some(word) = typed.strip_prefix("enchant ") {
      let lines = enchant_lines(word).into_iter();
      return lines.map(|line| (line, SUGGESTION_RGB)).collect();
    }
    if let Some(words) = typed.strip_prefix("dragon ") {
      let lines = DragonOp::lines(words).into_iter();
      return lines.map(|line| (line, SUGGESTION_RGB)).collect();
    }
    if rest.contains(' ') {
      return Vec::new();
    }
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

  /// Reads the saved worlds into the cache, the one that was played last
  /// first (the owner; R688), and of worlds with the same time the one whose
  /// folder comes first by name. A world that cannot be read shows as a
  /// notice and the others still list.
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
    // The sort is stable, and the worlds come here by their folders.
    worlds.sort_by_key(|world| Reverse(world.last_played_ms));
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

  /// Scrolls the world list by `steps` rows, up when they are positive. It
  /// stops at the first row and where the last world that matches the search
  /// is in the last place, also with 0 steps (R606).
  fn scroll_worlds(&mut self, steps: i32) {
    let Some(Screen::SelectWorld { search, .. }) = self.screens.last() else {
      return;
    };
    let total = self.filtered_worlds(search.text()).len();
    let visible = ScreenLayout::new(
      self.canvas(),
      self.cursor,
      self.session.is_some(),
      0.0,
    )
    .world_rows_visible();
    if let Some(Screen::SelectWorld { scroll, .. }) = self.screens.last_mut()
    {
      let last = total.saturating_sub(visible);
      let moved = (i64::try_from(*scroll).expect("a scroll fits i64")
        - i64::from(steps))
      .clamp(0, i64::try_from(last).expect("a count fits i64"));
      *scroll = usize::try_from(moved).expect("clamped to 0 or more");
    }
  }

  /// Forgets the selected world row, after the search changed the list, and
  /// puts the list back at its top, so that the worlds that match are in
  /// view (R606). The list of the Item Selection screen goes back to its top
  /// too (R561).
  fn clear_selection(&mut self) {
    match self.screens.last_mut() {
      Some(Screen::SelectWorld {
        selected, scroll, ..
      }) => {
        *selected = None;
        *scroll = 0;
      }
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

/// The lines that complete `word`, the lowercase start of what follows
/// `enchant`, in the order of the alphabet, `MOST_NAMES` at the most
/// (R590). A word with a colon in it takes names with their namespace. A
/// line that is typed in full is not offered again: after a name comes the
/// level, which has no list, and Up and Down recall the sent lines.
fn enchant_lines(word: &str) -> Vec<String> {
  let space = if word.contains(':') { "minecraft:" } else { "" };
  let mut lines: Vec<String> = Enchantment::ALL
    .iter()
    .map(|e| format!("{space}{} ", e.command_name()))
    .chain(["clear".to_string()])
    .filter(|name| name.starts_with(word) && name != word)
    .map(|name| format!("/enchant {name}"))
    .collect();
  lines.sort();
  lines.truncate(MOST_NAMES);
  lines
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
      | Screen::Video
      | Screen::Sounds
      | Screen::MobSounds { .. }
      | Screen::ConfirmQuit
  )
}

/// The time that the save of a world that stands still may take in a frame
/// that comes `elapsed` after the last one (R585). `leaving` says whether
/// the world is left for the title screen.
fn still_limit(leaving: bool, elapsed: Duration) -> Duration {
  if elapsed >= HIDDEN_GAP {
    return HIDDEN_GAP;
  }
  let least = if leaving { LEAVE_LIMIT } else { COPY_LIMIT };
  least.max(elapsed / STILL_SHARE)
}

/// Whether a press of `action` is aimed at what is under the crosshair
/// (R586).
fn aims(action: Action) -> bool {
  matches!(action, Action::Attack | Action::UseItem | Action::PickBlock)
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
) -> Option<(&'static str, String)> {
  if session.player.game_mode == GameMode::Spectator {
    return None;
  }
  let stack = session.player.inventory.hand(Hand::Main)?;
  Some((stack.def(c).name, stack.shown_name(c)))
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
  use crate::dream_op::DreamOp;
  use haiku_content::BlockStateId;
  use haiku_player::EffectInstance;
  use haiku_world::{FlatPreset, WorldType};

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
      over: None,
    }
  }

  #[test]
  fn stage_24_the_chunk_budget_is_none_by_default_and_larger_loading() {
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
    let waiting = Some(CATCH_UP_LIMIT);
    assert_eq!(game.session_chunk_budget(), waiting, "the loading screen");
    // A death screen can lie on top of the loading screen.
    game.screens.push(Screen::Death {
      score: 0,
      ticks_dead: 0,
      message: String::new(),
    });
    assert_eq!(game.session_chunk_budget(), waiting, "loading below");
    game.set_chunk_budget(None);
    assert_eq!(game.session_chunk_budget(), None, "a headless run loads");
    game.screens.clear();
    assert_eq!(game.session_chunk_budget(), None, "the budget is cleared");
  }

  /// The text of the newest chat row that the HUD draws.
  fn newest_hud_row(game: &Game) -> Option<String> {
    let rows = game.chat_lines(START_FRAMEBUFFER);
    rows.last().map(|row| row.text.clone())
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
    let drawn = game.chat_lines(START_FRAMEBUFFER);
    assert!(drawn.is_empty(), "open, the HUD draws none");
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
    let waiting = Some(CATCH_UP_LIMIT);
    assert_eq!(session.chunk_budget, waiting, "the limit while loading");
    // The terrain cannot be ready after one tick, so the loading screen
    // is taken down by hand to see a tick of play.
    game.screens.clear();
    game.tick().expect("the game ticks");
    let session = game.session().expect("a world is open");
    assert_eq!(session.chunk_budget, budget, "the limit of play");
  }

  #[test]
  fn r603_a_tick_tells_the_session_whether_the_curtain_is_up() {
    let config = GameConfig::in_game_dir(budget_scratch("curtain"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.settings.render_distance = MIN_RENDER_DISTANCE;
    game.settings.simulation_distance = MIN_SIMULATION_DISTANCE;
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    let curtain =
      |game: &Game| game.session().expect("a world is open").curtain;
    assert!(!curtain(&game), "no tick has told it yet");
    game.tick().expect("the game ticks");
    assert!(curtain(&game), "a new world opens behind the loading screen");
    // The screen need not be the top one.
    game.screens.push(Screen::Death {
      score: 0,
      ticks_dead: 0,
      message: String::new(),
    });
    game.tick().expect("the game ticks");
    assert!(curtain(&game), "a death screen lies over it");
    game.screens.clear();
    game.tick().expect("the game ticks");
    assert!(!curtain(&game), "he sees the world");
  }

  #[test]
  fn issue_simulation_distance_slider_sets_settings_and_session() {
    let config = GameConfig::in_game_dir(slider_scratch(), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    game.slide(&Screen::Options, 3, 0.5);
    // Halfway from 2 to 32 is 2 + 15 = 17 chunks.
    assert_eq!(game.settings.simulation_distance, 17);
    let session = game.session().expect("a world is open");
    assert_eq!(session.simulation_distance, 17);
    // R656: the world does not follow a slider that is still held.
    let was = session.render_distance;
    game.sliding = Some(2);
    game.slide(&Screen::Options, 2, 1.0);
    assert_eq!(game.settings.render_distance, MAX_RENDER_DISTANCE);
    let session = game.session().expect("a world is open");
    assert_eq!(session.render_distance, was);
    game.release_slider(Key::MouseLeft);
    let session = game.session().expect("a world is open");
    assert_eq!(session.render_distance, MAX_RENDER_DISTANCE);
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

  #[test]
  fn r686_a_click_on_done_closes_the_sign_and_keeps_its_text() {
    let mut game = readout_game("sign_done");
    let pos = haiku_core::BlockPos::new(0, 65, 2);
    let sign = haiku_content::BlockKind::WoodSign(
      haiku_content::WoodType::Oak,
    );
    let state = Content::get().blocks.default_state(sign);
    let session = game.session.as_mut().expect("a world is open");
    session
      .world
      .set_block(pos, state, haiku_world::SetBlockFlags::RAW)
      .expect("the cell is loaded");
    let entity = BlockEntity::Sign(Box::default());
    session.block_entities.insert(pos, entity);
    session.player.sign_edit = Some((pos, SignSide::Front));
    game.sync_screens().expect("the screen opens");
    game.sign_type('a');
    // A click beside the button does nothing.
    game
      .handle_input(InputEvent::Cursor { x: 1.0, y: 1.0 })
      .expect("the cursor moves");
    tap(&mut game, Key::MouseLeft);
    assert!(matches!(game.screens.last(), Some(Screen::SignEdit { .. })));
    click_button(&mut game, 0);
    assert!(game.screens.is_empty(), "{:?}", game.screens);
    game.sync_screens().expect("it stays closed");
    assert!(game.screens.is_empty(), "{:?}", game.screens);
    let session = game.session.as_ref().expect("a world is open");
    assert_eq!(session.player.sign_edit, None);
    let Some(BlockEntity::Sign(text)) = session.block_entities.get(pos)
    else {
      panic!("the sign keeps its text");
    };
    assert_eq!(text.line(SignSide::Front, 0), "a");
  }

  #[test]
  fn r616_the_chat_offers_the_dream_and_no_name_that_is_unknown() {
    let mut game = title_game("dream_name");
    game.chat.open("/dre");
    let offered = game.chat_suggestions();
    assert_eq!(offered, [("/dream ".to_string(), SUGGESTION_RGB)]);
    for name in COMMAND_NAMES {
      let read = Command::parse(name, Content::get());
      let known = !matches!(read, Err(CommandError::Unknown(_)));
      assert!(known, "{name}");
    }
  }

  #[test]
  fn r640_the_chat_completes_the_words_of_the_dragon() {
    let mut game = title_game("dragon_words");
    let listed = |game: &Game| -> Vec<String> {
      let lines = game.chat_suggestions().into_iter();
      lines.map(|(line, _)| line).collect()
    };
    game.chat.open("/dr");
    assert_eq!(listed(&game), ["/dream ", "/dragon "]);
    game.chat.open("/Dragon ");
    assert_eq!(listed(&game).len(), MOST_NAMES, "all of them have room");
    game.chat.open("/dragon tow");
    game.chat_key(Key::Tab).expect("the key is taken");
    assert_eq!(game.chat.input(), "/dragon tower ");
    assert_eq!(listed(&game).len(), 4);
    game.chat.open("/dragon tower 2 l");
    assert_eq!(listed(&game), ["/dragon tower 2 land"]);
    game.chat.open("/dragon tower 2 land");
    assert!(listed(&game).is_empty(), "nothing is left to complete");
  }

  #[test]
  fn r640_the_bars_are_drawn_at_three_times_the_size_at_least() {
    let mut game = title_game("boss_scale");
    game.settings.gui_scale = 1;
    assert_eq!(game.boss_scale(1280, 720), 3);
    assert_eq!(game.hud_scale(1280, 720), 1, "the HUD stays as it is");
    assert_eq!(game.boss_scale(700, 500), 2, "there is room for no more");
    assert_eq!(game.boss_scale(500, 400), 1);
    game.settings.gui_scale = 0;
    let largest = game.hud_scale(2560, 1440);
    assert!(largest > 3);
    assert_eq!(game.boss_scale(2560, 1440), largest);
  }

  #[test]
  fn r616_the_land_is_drawn_up_to_12_chunks_in_the_dream() {
    let config = GameConfig::in_game_dir(budget_scratch("drawn"), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.settings.render_distance = 32;
    assert_eq!(game.drawn_distance(), 32, "no world is open");
    let mut options = CreateWorldOptions::defaults();
    options.seed_text = "haiku".to_string();
    game.create_world(options).expect("world created");
    assert_eq!(game.drawn_distance(), 32);
    let session = game.session_mut().expect("a world is open");
    let dream = haiku_core::DimensionId::Aether;
    session.world.dimension = dream.dimension_type();
    assert_eq!(game.drawn_distance(), 12);
    let session = game.session_mut().expect("a world is open");
    session.render_distance = 5;
    assert_eq!(game.drawn_distance(), 5, "it is a limit and no setting");
  }

  #[test]
  fn r590_the_chat_completes_the_names_of_the_enchantments() {
    let mut game = title_game("enchant_names");
    let listed = |game: &Game| -> Vec<String> {
      let lines = game.chat_suggestions().into_iter();
      lines.map(|(line, _)| line).collect()
    };
    game.chat.open("/ench");
    assert_eq!(listed(&game), ["/enchant "]);
    // Tab takes the command, and the next one the first of the names.
    game.chat_key(Key::Tab).expect("the key is taken");
    assert_eq!(game.chat.input(), "/enchant ");
    let names = listed(&game);
    assert_eq!(names.len(), MOST_NAMES);
    assert_eq!(names[0], "/enchant aqua_affinity ");
    assert_eq!(names[1], "/enchant bane_of_arthropods ");
    assert_eq!(game.chat.highlight_in(names.len()), None);
    game.chat_key(Key::Tab).expect("the key is taken");
    assert_eq!(game.chat.input(), "/enchant aqua_affinity ");
    assert!(listed(&game).is_empty(), "a level has no list");
    game.chat.open("/Enchant Sm");
    assert_eq!(listed(&game), ["/enchant smite "]);
    game.chat.open("/enchant minecraft:sm");
    assert_eq!(listed(&game), ["/enchant minecraft:smite "]);
    game.chat.open("/enchant cl");
    assert_eq!(listed(&game), ["/enchant clear"]);
    game.chat.open("/enchant clear");
    assert!(listed(&game).is_empty(), "nothing is left to complete");
    game.chat.open("/enchant sharp x");
    assert!(listed(&game).is_empty());
    game.chat.open("/give en");
    assert!(listed(&game).is_empty(), "no other command has a list");
  }

  #[test]
  fn r614_every_screen_is_drawn_at_twice_the_size_at_least() {
    let mut game = title_game("screen_scale");
    for screen in [Screen::Pause, Screen::Options, Screen::Container] {
      game.screens.clear();
      game.settings.gui_scale = 1;
      assert_eq!(game.gui_scale(1280, 720), 1, "no screen is open");
      game.screens.push(screen);
      assert_eq!(game.gui_scale(1280, 720), 2);
      assert_eq!(game.hud_scale(1280, 720), 1, "the HUD stays as it is");
      assert_eq!(game.gui_scale(500, 400), 1, "there is no room for it");
      game.settings.gui_scale = 3;
      assert_eq!(game.gui_scale(1280, 720), 3);
    }
  }

  #[test]
  fn r592_the_chat_is_drawn_at_twice_the_size_at_least() {
    let mut game = title_game("chat_scale");
    game.settings.gui_scale = 1;
    assert_eq!(game.chat_scale(1280, 720), 2, "closed");
    game.open_chat("").expect("the chat opens");
    assert_eq!(game.gui_scale(1280, 720), 2, "open");
    assert_eq!(game.hud_scale(1280, 720), 1, "the HUD stays as it is");
    assert_eq!(game.gui_scale(500, 400), 1, "there is no room for it");
    game.settings.gui_scale = 3;
    assert_eq!(game.gui_scale(1280, 720), 3);
    assert_eq!(game.chat_scale(1280, 720), 3);
  }

  #[test]
  fn r592_the_open_chat_shows_the_rows_of_the_closed_one_in_their_place() {
    let mut game = title_game("chat_rows");
    game.settings.gui_scale = 1;
    let size = (1280, 720);
    let (width, height) = size;
    game
      .handle_input(InputEvent::Resized { width, height })
      .expect("the resize is handled");
    for i in 0..9 {
      game.system_message(format!("{i} {}", "long ".repeat(12)));
    }
    let closed = game.chat_lines(size);
    assert_eq!(closed.len(), 7);
    game.open_chat("").expect("the chat opens");
    assert!(game.chat_lines(size).is_empty(), "the HUD draws none");
    let (w, h) = game.canvas();
    assert_eq!((w, h), (640, 360), "the canvas of the clicks is its own");
    let frame = game.ui_frame(w, h);
    let mut open = Vec::new();
    let mut input = None;
    for prim in frame.prims {
      match prim {
        UiPrim::ChatRow(row) => open.push(row),
        UiPrim::TextField { rect, .. } => input = Some(rect),
        _ => {}
      }
    }
    assert_eq!(open.len(), 18);
    assert_eq!(open[11..], closed[..]);
    let input = input.expect("the chat has an input line");
    let lowest = closed[6].rect;
    assert_eq!(lowest.y + lowest.h, input.y, "the rows end at the input");
  }

  /// A game in the folder `dir` that keeps what is sent in its chat.
  fn chat_game(dir: &std::path::Path) -> Game {
    let config = GameConfig::in_game_dir(dir.to_path_buf(), 1);
    let mut game = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    game.start_chat();
    game
  }

  /// Opens the chat, types `text` and sends it.
  fn send(game: &mut Game, text: &str) {
    game.open_chat(text).expect("the chat opens");
    game.submit_chat().expect("the line is sent");
  }

  #[test]
  fn r592_up_reaches_what_was_sent_before_the_game_was_closed() {
    let dir = debug_scratch("chat_kept");
    let path = dir.join("chat_history.txt");
    let kept = || std::fs::read_to_string(&path).expect("the file is there");
    let mut first = chat_game(&dir);
    assert!(!path.exists(), "nothing was sent yet");
    send(&mut first, "/seed");
    assert_eq!(kept(), "/seed\n", "it is written at once");
    send(&mut first, "hello");
    send(&mut first, "/seed");
    assert_eq!(kept(), "hello\n/seed\n", "each line once");
    // The game ends here without a word, as in a crash.
    drop(first);
    let mut second = chat_game(&dir);
    second.open_chat("").expect("the chat opens");
    let mut recalled = Vec::new();
    for _ in 0..2 {
      second.chat_key(Key::Up).expect("the key is handled");
      recalled.push(second.chat.input());
    }
    assert_eq!(recalled, ["/seed", "hello"]);
    // A run that was not told to keep anything leaves the file alone.
    let config = GameConfig::in_game_dir(dir.clone(), 1);
    let mut bare = Game::new(config, Content::get(), Audio::silent())
      .expect("game starts");
    send(&mut bare, "of a test");
    assert!(bare.chat.sent().iter().all(|line| line == "of a test"));
    assert_eq!(kept(), "hello\n/seed\n");
  }

  #[test]
  fn r592_a_chat_file_in_trouble_is_told_and_ends_nothing() {
    let dir = debug_scratch("chat_trouble");
    let path = dir.join("chat_history.txt");
    let mut game = chat_game(&dir);
    std::fs::create_dir(&path).expect("a folder in the way");
    send(&mut game, "a");
    send(&mut game, "b");
    let said = told(&game);
    assert_eq!(said.matches("was not saved").count(), 1, "{said}");
    assert_eq!(game.chat.sent().len(), 2, "the session goes on");
    assert_eq!(game.notice, None, "the chat has said it");
    // The next session cannot read it, says so, and leaves it alone.
    let mut next = chat_game(&dir);
    assert!(told(&next).contains("was not read"), "{}", told(&next));
    let shown = next.notice.clone().expect("the title screen says it too");
    assert!(shown.contains("was not read"), "{shown}");
    std::fs::remove_dir(&path).expect("the folder goes");
    send(&mut next, "c");
    assert!(!path.exists(), "nothing is written over what was not read");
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
      .chat_lines(START_FRAMEBUFFER)
      .into_iter()
      .filter(|row| row.system)
      .map(|row| row.text)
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
  fn r586_the_view_shows_the_mouse_before_the_tick_and_the_tick_keeps_it() {
    let mut game = world_game("mouse");
    game.screens.clear();
    game.set_look(10.0, 5.0);
    let look = game.view_look(0.3);
    assert_eq!(look, (10.0, 5.0));
    let moved = InputEvent::MouseMove { dx: 40.0, dy: 25.0 };
    game.handle_input(moved).expect("the mouse moves");
    let turn = game.settings.degrees_per_count();
    let look = game.view_look(0.3);
    assert_eq!(look, (10.0 + 40.0 * turn, 5.0 + 25.0 * turn));
    // The input of the next tick carries that very look, so the tick does
    // not move the view.
    let input = game.player_input(1);
    assert_eq!((input.yaw, input.pitch), look);
    assert_eq!(game.view_look(0.0), look);
    // The view stops at straight down, as the tick does.
    let down = InputEvent::MouseMove { dx: 0.0, dy: 1e6 };
    game.handle_input(down).expect("the mouse moves");
    assert_eq!(game.view_look(0.0).1, 90.0);
  }

  #[test]
  fn r586_a_click_is_aimed_along_the_look_of_its_moment() {
    let mut game = world_game("aimed");
    game.set_look(10.0, 5.0);
    let turn = |game: &mut Game, dx: f64| {
      let moved = InputEvent::MouseMove { dx, dy: 0.0 };
      game.handle_input(moved).expect("the mouse moves");
    };
    turn(&mut game, 40.0);
    let seen = game.view_look(0.3);
    tap(&mut game, Key::MouseLeft);
    turn(&mut game, 100.0);
    // A second click in the same tick changes nothing.
    tap(&mut game, Key::MouseRight);
    let look = game.view_look(0.3);
    assert_ne!(look, seen);
    let input = game.player_input(1);
    assert!(input.attack && input.use_item);
    assert_eq!((input.yaw, input.pitch), seen, "where he clicked");
    // The view keeps the whole turn, and the next tick has it too.
    assert_eq!(game.view_look(0.0), look);
    let input = game.player_input(2);
    assert_eq!((input.yaw, input.pitch), look);
    // A trip between the click and the tick leaves the old aim behind.
    tap(&mut game, Key::MouseLeft);
    let session = game.session_mut().expect("a world is open");
    session.facing = Some((-90.0, Some(0.0)));
    game.face_as_set();
    let input = game.player_input(3);
    assert_eq!((input.yaw, input.pitch), (-90.0, 0.0));
  }

  #[test]
  fn r586_an_option_does_not_turn_the_view_of_a_paused_world() {
    let mut game = world_game("pending");
    game.set_look(10.0, 5.0);
    let moved = InputEvent::MouseMove { dx: 40.0, dy: 25.0 };
    game.handle_input(moved).expect("the mouse moves");
    let look = game.view_look(0.0);
    game.push(Screen::Pause).expect("the world pauses");
    assert_eq!(game.view_look(0.0), look, "the pause does not move it");
    game.settings.invert_x = true;
    game.settings.sensitivity = 1.0;
    assert_eq!(game.view_look(0.0), look, "nor do the options");
    game.pop().expect("the world goes on");
    let input = game.player_input(1);
    assert_eq!((input.yaw, input.pitch), look);
  }

  #[test]
  fn r586_the_view_turns_with_a_respawn_in_the_frame_of_it() {
    let mut game = world_game("turned");
    game.set_look(77.0, 60.0);
    let start = Instant::now();
    game.frame(start).expect("the frame runs");
    let session = game.session_mut().expect("a world is open");
    session.facing = Some((-90.0, Some(0.0)));
    // No tick is due in this frame.
    let soon = start + Duration::from_millis(1);
    assert_eq!(game.frame(soon).expect("the frame runs"), 0);
    assert_eq!(game.view_look(0.0), (-90.0, 0.0));
  }

  #[test]
  fn r586_a_pause_stops_the_view_where_it_is() {
    let mut game = world_game("pause");
    game.screens.clear();
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    game.frame(at(0)).expect("the frame runs");
    game.frame(at(20)).expect("the frame runs");
    let near = |partial: f32, want: f32| (partial - want).abs() < 1e-6;
    assert!(near(game.partial_tick(at(20)), 0.4));
    game.push(Screen::Pause).expect("the world pauses");
    game.frame(at(30)).expect("the frame runs");
    assert!(near(game.partial_tick(at(30)), 0.6), "not back to 0");
    game.frame(at(5_000)).expect("the frame runs");
    assert!(near(game.partial_tick(at(5_010)), 0.6), "it stands");
    game.pop().expect("the world goes on");
    let run = game.frame(at(5_010)).expect("the frame runs");
    assert_eq!(run, 0, "the pause is no time of the world");
    assert!(near(game.partial_tick(at(5_010)), 0.8));
  }

  #[test]
  fn r586_the_time_a_window_holds_a_frame_runs_no_ticks() {
    let mut game = world_game("held");
    game.screens.clear();
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    game.frame(at(0)).expect("the frame runs");
    game.leave_out(Duration::from_millis(1_000));
    let run = game.frame(at(1_010)).expect("the frame runs");
    assert_eq!(run, 0, "ten milliseconds are no tick");
    // Without it the ticks pile up, as after any slow frame (11.2.2).
    let run = game.frame(at(2_010)).expect("the frame runs");
    assert_eq!(run, MAX_TICKS_PER_FRAME);
  }

  /// The colour of the loading screen on top, `None` when another screen or
  /// none is on top.
  fn cover_of(game: &Game) -> Option<Option<Rgb>> {
    match game.screens.last() {
      Some(Screen::Loading { over, .. }) => Some(*over),
      _ => None,
    }
  }

  #[test]
  fn r618_the_cover_of_a_sleep_waits_for_the_land_near_him_alone() {
    let mut game = world_game("near_him");
    // His own chunk is there, which is what the game itself asks for.
    let session = game.session_mut().expect("a world is open");
    let here = BlockPos::containing(session.player.body.pos).chunk();
    let heights = haiku_core::DimensionHeights::OVERWORLD;
    let mut chunk = haiku_world::Chunk::new(here, heights);
    chunk.status = haiku_world::ChunkStatus::Full;
    session.world.insert_chunk(chunk);
    assert!(session.spawn_ready());
    let black = Rgb::from_hex(0x000000);
    for (over, whole, near, stays) in [
      (Some(black), false, false, true),
      (Some(black), true, false, true),
      (Some(black), false, true, false),
      (None, false, true, true),
      (None, true, false, false),
    ] {
      game.screens = vec![Screen::Loading {
        status: String::new(),
        progress: 0.0,
        over,
      }];
      game.set_terrain_built(whole);
      game.set_near_built(near);
      game.sync_screens().expect("the screens follow");
      let what = format!("{over:?}, {whole}, {near}");
      assert_eq!(cover_of(&game).is_some(), stays, "{what}");
    }
  }

  #[test]
  fn r618_a_trip_is_covered_by_its_colour_and_makes_no_lag() {
    let mut game = world_game("slow_trip");
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    game.set_near_built(true);
    game.frame(at(0)).expect("the frame runs");
    let session = game.session_mut().expect("a world is open");
    session
      .dream_command(DreamOp::Enter)
      .expect("the command runs");
    let run = game.frame(at(50)).expect("the frame runs");
    assert_eq!(run, 1, "the tick of the trip");
    let session = game.session().expect("a world is open");
    assert_eq!(session.dimension(), haiku_core::DimensionId::Aether);
    assert_eq!(cover_of(&game), Some(Some(Rgb::from_hex(0x000000))));
    assert_eq!(game.near_built, Some(false), "that was the old land");
    // The world stood still in that tick, however long it took.
    let from = game.last_frame.expect("a frame was drawn");
    assert!(from > at(50), "its time is left out");
    let next = from + Duration::from_millis(10);
    let run = game.frame(next).expect("the frame runs");
    assert_eq!(run, 0, "no tick has piled up");
    assert!(!told(&game).contains("Cannot keep up"));
  }

  #[test]
  fn r586_the_ticks_follow_the_moment_of_the_frame_and_not_its_start() {
    let mut game = world_game("moment");
    game.screens.clear();
    let start = Instant::now();
    let at = |ms: u64| start + Duration::from_millis(ms);
    game.frame_at(at(0), at(0)).expect("the frame runs");
    let run = game.frame_at(at(60), at(45)).expect("the frame runs");
    assert_eq!(run, 0, "the frame began late, and shows an earlier moment");
    let run = game.frame_at(at(61), at(62)).expect("the frame runs");
    assert_eq!(run, 1);
  }

  #[test]
  fn r586_the_block_under_the_cross_is_that_of_the_look_of_the_frame() {
    let game = readout_game("cross");
    let ahead = game.view_target((0.0, 0.0)).map(|hit| hit.pos);
    assert_eq!(ahead, Some(BlockPos::new(0, 65, 3)));
    assert_eq!(game.view_target((180.0, 0.0)), None, "behind is air");
  }

  #[test]
  fn r586_the_video_settings_change_at_once_and_are_written() {
    let mut game = world_game("video");
    game.push(Screen::Pause).expect("the screen opens");
    game.push(Screen::Options).expect("the screen opens");
    // The buttons are the difficulty, Controls, Skin, Video, Sounds
    // (R609) and Done.
    click_button(&mut game, 3);
    assert_eq!(game.screens.last(), Some(&Screen::Video));
    let paused = game.session().expect("a world").paused;
    assert!(paused, "the options hold the world still");
    click_button(&mut game, 0);
    assert!(!game.settings.vsync);
    for (at, limit) in [(0.0, 10), (0.2, 60), (0.45, 120), (1.0, 260)] {
      game.slide(&Screen::Video, 0, at);
      assert_eq!(game.settings.max_framerate, limit, "at {at}");
    }
    game.slide(&Screen::Video, 0, 0.2);
    click_button(&mut game, 1);
    assert!(!game.settings.lingering_effects, "its switch (R597)");
    click_button(&mut game, 2);
    assert_eq!(game.screens.last(), Some(&Screen::Options), "Done");
    let written = written_options(&game).0;
    assert_eq!((written.vsync, written.max_framerate), (false, 60));
    assert!(!written.lingering_effects);
  }

  /// The names of the effects in the list of the screen on top, with their
  /// colours, on a canvas that has room for them (R597).
  fn listed_effects(game: &Game) -> Vec<(String, Rgb)> {
    let frame = game.ui_frame(480, 270);
    let texts: Vec<(String, Rgb)> = frame
      .prims
      .iter()
      .filter_map(|prim| match prim {
        UiPrim::Label { text, color, .. } => Some((text.clone(), *color)),
        _ => None,
      })
      .collect();
    let of = |name: &str| texts.iter().find(|(text, _)| text == name);
    ["Speed", "Jump Boost", "0:00"]
      .into_iter()
      .filter_map(of)
      .cloned()
      .collect()
  }

  #[test]
  fn r597_l9_the_inventory_lists_a_red_effect_for_as_long_as_its_icon() {
    let mut game = world_game("effect_list");
    let effects = |game: &mut Game, ticks: u32| {
      let session = game.session.as_mut().expect("a world is open");
      for _ in 0..ticks {
        session.player.effects.tick(false);
      }
    };
    let session = game.session.as_mut().expect("a world is open");
    for (effect, ticks) in
      [(StatusEffect::JumpBoost, 7), (StatusEffect::Speed, 5000)]
    {
      let timed = EffectInstance::timed(effect, 0, ticks);
      session.player.effects.add(timed);
    }
    session.player.menu = Some(Menu::inventory());
    assert!(!game.effects_listed(), "the corner has the icons");
    game.screens.push(Screen::Container);
    assert!(game.effects_listed(), "the inventory is open");
    let line = |text: &str, rgb: u32| (text.to_string(), Rgb::from_hex(rgb));
    let speed = line("Speed", 0xFF_FF_FF);
    let jump = line("Jump Boost", 0xFF_FF_FF);
    assert_eq!(listed_effects(&game), [speed.clone(), jump]);
    effects(&mut game, 7);
    let red = line("Jump Boost", 0xFF_55_55);
    let ended = [speed.clone(), red, line("0:00", 0xAA_AA_AA)];
    assert_eq!(listed_effects(&game), ended);
    // The switch works at once, both ways.
    game.settings.lingering_effects = false;
    assert_eq!(listed_effects(&game), [speed.clone()]);
    game.settings.lingering_effects = true;
    effects(&mut game, 99);
    assert_eq!(listed_effects(&game), ended);
    effects(&mut game, 1);
    assert_eq!(listed_effects(&game), [speed.clone()]);
    // So does the Item Selection screen, and no other window with slots.
    let session = game.session.as_mut().expect("a world is open");
    session.player.menu = Some(Menu::creative());
    game.screens.pop();
    game.screens.push(Screen::creative_inventory());
    assert_eq!(listed_effects(&game), [speed]);
    let session = game.session.as_mut().expect("a world is open");
    session.player.menu = Some(Menu::crafting_table());
    game.screens.pop();
    game.screens.push(Screen::Container);
    assert!(!game.effects_listed());
    assert!(listed_effects(&game).is_empty());
  }

  #[test]
  fn r597_l8_a_red_icon_waits_while_the_world_is_paused() {
    let mut game = world_game("effect_pause");
    let speed = EffectInstance::timed(StatusEffect::Speed, 0, 1);
    let session = game.session.as_mut().expect("a world is open");
    session.player.effects.add(speed);
    session.player.effects.tick(false);
    game.push(Screen::Pause).expect("the menu opens");
    for _ in 0..200 {
      game.tick().expect("the game ticks");
    }
    let session = game.session.as_mut().expect("a world is open");
    for left in (0..100).rev() {
      let red = session.player.shown_effects(true);
      assert_eq!(red.len(), 1, "{left} more ticks after this one");
      session.player.effects.tick(false);
    }
    assert!(session.player.shown_effects(true).is_empty());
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
  fn r665_the_world_tab_offers_superflat_and_its_presets() {
    let mut game = title_game("create_flat");
    game
      .push(create_world_screen(CreateWorldOptions::defaults()))
      .expect("the screen opens");
    let chosen = |game: &Game| match game.screens.last() {
      Some(Screen::CreateWorld { options, .. }) => options.world_type,
      other => panic!("the Create World screen stays, not {other:?}"),
    };
    // The World tab, and there the type.
    click_button(&mut game, 1);
    assert_eq!(chosen(&game), WorldType::Normal);
    click_button(&mut game, 2);
    let classic = WorldType::Flat(FlatPreset::CLASSIC);
    assert_eq!(chosen(&game), classic, "Classic Flat is chosen first");
    click_button(&mut game, 3);
    let redstone = WorldType::Flat(FlatPreset::REDSTONE_READY);
    assert_eq!(chosen(&game), redstone);
    click_button(&mut game, 3);
    assert_eq!(chosen(&game), classic, "and round again");
    click_button(&mut game, 2);
    assert_eq!(chosen(&game), WorldType::Normal);
    // With no preset to choose the fourth button creates the world, and the
    // last one leaves the screen.
    click_button(&mut game, 4);
    assert!(
      !matches!(game.screens.last(), Some(Screen::CreateWorld { .. })),
      "Cancel leaves the screen"
    );
  }

  #[test]
  fn r665_the_world_that_is_made_has_the_type_that_was_chosen() {
    for (preset, y) in
      [(FlatPreset::CLASSIC, -60), (FlatPreset::REDSTONE_READY, 56)]
    {
      let mut game = title_game("flat_world");
      let mut options = CreateWorldOptions::defaults();
      options.world_type = WorldType::Flat(preset);
      options.folder = Some("flat".to_string());
      game.create_world(options).expect("world created");
      let level = &game.session().expect("a world is open").level;
      assert_eq!(level.world_type, WorldType::Flat(preset));
      assert_eq!(level.spawn, BlockPos::new(0, y, 0), "{}", preset.name);
      game.save_and_quit().expect("the world closes");
      // Read back from the file.
      game.open_world("flat").expect("the world opens again");
      let session = game.session().expect("a world is open");
      assert_eq!(session.level.world_type, WorldType::Flat(preset));
      assert!(!session.generator.has_strongholds());
      let ground = session.generator.generate_terrain(ChunkPos::new(4, 4));
      assert_ne!(ground.block(0, y - 1, 0), BlockStateId::AIR);
      assert_eq!(ground.block(0, y, 0), BlockStateId::AIR);
    }
  }

  #[test]
  fn r572_the_options_are_written_on_leaving_their_screens() {
    let mut game = world_game("written");
    game.push(Screen::Pause).expect("the screen opens");
    game.push(Screen::Options).expect("the screen opens");
    game.slide(&Screen::Options, 0, 1.0);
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

  /// Loads one changed chunk at the origin into the open world.
  fn load_changed_chunk(game: &mut Game) {
    let mut chunk = haiku_world::Chunk::new(
      ChunkPos::new(0, 0),
      haiku_core::DimensionHeights::OVERWORLD,
    );
    chunk.status = haiku_world::ChunkStatus::Decorated;
    chunk.dirty = true;
    let session = game.session_mut().expect("a world is open");
    session.world.insert_chunk(chunk);
  }

  /// Runs frames until `done` holds, or fails after a minute.
  fn frames_until(game: &mut Game, done: impl Fn(&Game) -> bool) {
    let started = Instant::now();
    while !done(game) {
      assert!(started.elapsed() < Duration::from_secs(60), "gave up");
      let ran = game.frame(Instant::now()).expect("the frame runs");
      assert_eq!(ran, 0, "the world stands still");
      std::thread::sleep(Duration::from_millis(1));
    }
  }

  #[test]
  fn r585_a_hidden_window_gives_the_save_more_time_in_a_frame() {
    let ms = Duration::from_millis;
    assert_eq!(still_limit(false, ms(16)), ms(2), "nobody notices it");
    assert_eq!(still_limit(false, ms(40)), ms(5));
    assert_eq!(still_limit(true, ms(16)), ms(8), "only the bar is shown");
    assert_eq!(still_limit(false, ms(1_016)), HIDDEN_GAP);
    // The computer slept. The save does not take a share of that time.
    let slept = Duration::from_secs(3_600);
    assert_eq!(still_limit(true, slept), HIDDEN_GAP);
  }

  #[test]
  fn r585_the_save_of_a_pause_goes_on_behind_the_menu() {
    let mut game = world_game("pause_save");
    load_changed_chunk(&mut game);
    game.push(Screen::Pause).expect("the menu opens");
    let saving = |game: &Game| game.session.as_ref().map(Session::is_saving);
    assert_eq!(saving(&game), Some(true), "it has only begun");
    frames_until(&mut game, |game| saving(game) == Some(false));
    assert_eq!(game.screens, vec![Screen::Pause], "the menu stays");
    let chunk = game.session().expect("a world is open");
    let chunk = chunk.world.chunk(ChunkPos::new(0, 0)).expect("loaded");
    assert!(!chunk.dirty, "it is saved");
    let folder = game.config.saves_dir.join("pause_save");
    assert!(folder.join("overworld/region/r.0.0.hcr").exists());
  }

  #[test]
  fn r585_a_world_that_is_left_shows_its_last_save_and_closes() {
    let mut game = world_game("left_save");
    load_changed_chunk(&mut game);
    game.push(Screen::Pause).expect("the menu opens");
    click_button(&mut game, 3);
    let shown = |game: &Game| match game.screens.first() {
      Some(Screen::Loading { status, .. }) => status.clone(),
      other => panic!("the saving screen shows, not {other:?}"),
    };
    assert_eq!(shown(&game), SAVING_WORLD);
    // The window is asked to close, and he thinks better of it. The world
    // does not go on for that.
    game.handle_input(InputEvent::CloseRequested).expect("it asks");
    tap(&mut game, Key::Escape);
    assert_eq!(shown(&game), SAVING_WORLD);
    assert!(game.session().expect("a world is open").paused);
    frames_until(&mut game, |game| game.session().is_none());
    assert!(matches!(game.screens.last(), Some(Screen::Title { .. })));
    let folder = game.config.saves_dir.join("left_save");
    assert!(folder.join("overworld/region/r.0.0.hcr").exists());
    // The world is free to open, and plays on.
    game.open_world("left_save").expect("the world opens");
    assert!(!game.leaving);
    assert!(!game.session().expect("a world is open").paused);
  }

  /// The folders of the worlds whose rows are in view in the list.
  fn listed_worlds(game: &Game) -> Vec<String> {
    let (wide, high) = game.canvas();
    let prims = game.ui_frame(wide, high).prims.into_iter();
    prims
      .filter_map(|prim| match prim {
        UiPrim::ListRow { folder, .. } => Some(folder),
        _ => None,
      })
      .collect()
  }

  #[test]
  fn r606_a_world_has_its_picture_when_it_can_be_seen() {
    let mut game = world_game("picture");
    let folder = game.config.saves_dir.join("picture");
    let file = folder.join("thumbnail.png");
    assert_eq!(game.world_picture("picture"), file);
    assert_eq!(game.open_world_picture(), Some(file.clone()));
    // The loading screen hides the world, wherever it is on the stack.
    game.screens = vec![loading_screen(), Screen::ConfirmQuit];
    assert_eq!(game.open_world_picture(), None);
    game.screens = vec![Screen::Pause];
    assert_eq!(game.open_world_picture(), Some(file.clone()));
    let player = &mut game.session_mut().expect("a world is open").player;
    let blind = EffectInstance::timed(StatusEffect::Blindness, 0, 100);
    player.effects.add(blind);
    assert_eq!(game.open_world_picture(), None, "all is black");
    let player = &mut game.session_mut().expect("a world is open").player;
    player.effects.clear();
    player.dead = true;
    assert_eq!(game.open_world_picture(), None, "he is dead");
    let player = &mut game.session_mut().expect("a world is open").player;
    player.dead = false;
    assert_eq!(game.take_last_picture(), None, "he has not left");
    click_button(&mut game, 3);
    assert!(game.leaving);
    assert_eq!(game.take_last_picture(), Some(file.clone()));
    assert_eq!(game.take_last_picture(), None, "it is asked for once");
    assert_eq!(game.open_world_picture(), None, "the world is saved now");
    frames_until(&mut game, |game| game.session().is_none());
    assert_eq!(game.open_world_picture(), None);
    assert!(!file.exists(), "the game itself writes no picture");
  }

  #[test]
  fn r606_the_list_shows_each_world_with_its_folder() {
    let mut game = world_game("listed");
    game.save_and_quit().expect("the world is saved");
    click_button(&mut game, 0);
    assert_eq!(listed_worlds(&game), ["listed"]);
  }

  #[test]
  fn r688_the_world_that_was_played_last_is_the_first_of_the_list() {
    let mut game = world_game("world_0");
    game.save_and_quit().expect("the world is saved");
    let layout = game.save_layout();
    let (save, mut level, _) =
      WorldSave::open(&layout, "world_0", game.content)
        .expect("the world opens");
    save.close().expect("the world is free again");
    let now = level.last_played_ms;
    assert!(now > 2_000, "it was played today");
    // One from yesterday, one from the day after, and one never played.
    for (n, played) in [(1, now - 2_000), (2, now + 2_000), (3, 0)] {
      level.last_played_ms = played;
      let folder = format!("world_{n}");
      WorldSave::create(&layout, &folder, &level, game.content)
        .and_then(WorldSave::close)
        .expect("the world is made");
    }
    click_button(&mut game, 0);
    let order: Vec<&str> =
      game.worlds.iter().map(|world| world.folder.as_str()).collect();
    assert_eq!(order, ["world_2", "world_0", "world_1", "world_3"]);
    assert_eq!(listed_worlds(&game), ["world_2", "world_0", "world_1"]);
  }

  #[test]
  fn r606_a_search_and_a_deletion_leave_the_worlds_in_view() {
    let mut game = world_game("world_0");
    game.save_and_quit().expect("the world is saved");
    let layout = game.save_layout();
    let (save, mut level, _) =
      WorldSave::open(&layout, "world_0", game.content)
        .expect("the world opens");
    save.close().expect("the world is free again");
    for n in 1..6 {
      level.world_name = format!("Number {n}");
      let folder = format!("world_{n}");
      WorldSave::create(&layout, &folder, &level, game.content)
        .and_then(WorldSave::close)
        .expect("the world is made");
    }
    click_button(&mut game, 0);
    let (first, last) =
      (["world_0", "world_1", "world_2"], ["world_3", "world_4", "world_5"]);
    let turn = |game: &mut Game, notches: f32| {
      game.handle_input(InputEvent::Wheel(notches)).expect("it turns");
    };
    assert_eq!(listed_worlds(&game), first, "three places at 320 by 240");
    turn(&mut game, -9.0);
    assert_eq!(listed_worlds(&game), last);
    // The one world that the search finds is in view, and stays there.
    game.handle_input(InputEvent::Text('4')).expect("he types");
    assert_eq!(listed_worlds(&game), ["world_4"]);
    turn(&mut game, -1.0);
    assert_eq!(listed_worlds(&game), ["world_4"]);
    tap(&mut game, Key::Backspace);
    assert_eq!(listed_worlds(&game), first, "from the top again");
    // The last world goes, and the one above the list comes into view.
    turn(&mut game, -9.0);
    game.pick_world(2).expect("a world is selected");
    click_button(&mut game, 3);
    click_button(&mut game, 0);
    assert_eq!(listed_worlds(&game), ["world_2", "world_3", "world_4"]);
    let top = game.screens.last();
    let free =
      matches!(top, Some(Screen::SelectWorld { selected: None, .. }));
    assert!(free, "no world is selected: {top:?}");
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
    let said = told(&game);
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
