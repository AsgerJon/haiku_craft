//! Settings: the options file values and their defaults (12.9).

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use haiku_audio::{SoundGroup, SoundVolumes};
use haiku_content::MobKind;
use haiku_player::MainHand;

use crate::action::Action;
use crate::debug_option::DebugOption;
use crate::debug_options::DebugOptions;
use crate::game_error::GameError;
use crate::key::Key;
use crate::key_bindings::KeyBindings;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The smallest field of view on the slider, in degrees (L5917).
pub const MIN_FOV: f32 = 30.0;

/// The largest field of view on the slider, in degrees (L5917).
pub const MAX_FOV: f32 = 110.0;

/// The field of view at the default, in degrees (L5917).
const DEFAULT_FOV: f32 = 70.0;

/// The smallest render distance, in chunks (L5774).
pub const MIN_RENDER_DISTANCE: u32 = 2;

/// The largest render distance, in chunks (L5774).
pub const MAX_RENDER_DISTANCE: u32 = 32;

/// The render distance at the default, in chunks (L5774).
const DEFAULT_RENDER_DISTANCE: u32 = 12;

/// The smallest simulation distance, in chunks. APPROX: the spec gives no
/// range for the simulation distance (issue simulation_distance).
pub const MIN_SIMULATION_DISTANCE: u32 = 2;

/// The largest simulation distance, in chunks. APPROX: the spec gives no
/// range for the simulation distance (issue simulation_distance).
pub const MAX_SIMULATION_DISTANCE: u32 = 32;

/// The simulation distance at the default, in chunks (L5969).
const DEFAULT_SIMULATION_DISTANCE: u32 = 12;

/// The smallest frame rate limit, in frames a second (L5770).
pub const MIN_FRAMERATE: u32 = 10;

/// The largest frame rate limit, which means no limit (L5770).
pub const MAX_FRAMERATE: u32 = 260;

/// The step between two frame rate limits (L5770).
pub const FRAMERATE_STEP: u32 = 10;

/// The frame rate limit at the default (L5770).
const DEFAULT_FRAMERATE: u32 = 120;

/// The GUI scale at the default, where 0 means Auto (L5772).
const DEFAULT_GUI_SCALE: u32 = 0;

/// The percentage shown for a sensitivity fraction of 1 (L5802).
pub const SENSITIVITY_PERCENT: f32 = 200.0;

/// The mouse sensitivity fraction at the default (R20, L5802).
const DEFAULT_SENSITIVITY: f32 = 0.25;

/// The smallest value of a slider fraction (L5402).
const MIN_FRACTION: f32 = 0.0;

/// The largest value of a slider fraction (L5402).
const MAX_FRACTION: f32 = 1.0;

/// The brightness fraction at the default, 50 percent (L5976).
const DEFAULT_GAMMA: f32 = 0.5;

/// The decades the FOV effects slider spans, from 1 percent to 100
/// percent, on a logarithmic scale (issue fov_effects).
///
/// APPROX: the spec gives the FOV effects scale as 0 to 1, default 1
/// (L5975) and no slider. The left end of the slider is off (0).
const FOV_EFFECTS_DECADES: f32 = 2.0;

/// The smallest slider fraction above off, so that 1 percent sits just
/// right of the off end (APPROX, issue fov_effects).
const FOV_EFFECTS_FIRST: f32 = 0.001;

/// The resource packs of the default stack, highest priority first: the
/// Faithful pack, then chill-pack for the files Faithful lacks (R195).
/// The folders sit under `textures/`, the folder the user certified clean
/// (R361). A relative folder is taken from the game folder, which is the
/// working folder at launch, so the default works from the repo root.
/// APPROX: spec 11.7 names no pack folder; the game folder is R150's rule.
pub const DEFAULT_RESOURCE_PACKS: [&str; 2] =
  ["textures/Faithful 32x - 26.3", "textures/chill-pack"];

/// The separator between the packs of a stack in the options file (R195).
const PACK_SEPARATOR: &str = ";";

/// The internal render scale at the default (R22, R134).
const DEFAULT_RENDER_SCALE: u32 = 2;

/// The largest internal render scale the file may hold (R22, own
/// tunable: the spec has no render scale).
const MAX_RENDER_SCALE: u32 = 4;

/// The slope of the look factor base (L5802, inferred).
const LOOK_SLOPE: f32 = 0.6;

/// The offset of the look factor base (L5802, inferred).
const LOOK_OFFSET: f32 = 0.2;

/// The scale of the cubed look factor (L5802, inferred).
const LOOK_SCALE: f32 = 8.0;

/// The degrees that one mouse count turns the view at a look factor of 1
/// (APPROX, R20: the documents give the factor and not the unit).
const DEGREES_PER_COUNT: f32 = 0.15;

/// What the line of a volume slider begins with, before the key of its
/// group (R609).
const SOUND_PREFIX: &str = "sound_";

/// What the line of the volume slider of a creature begins with, before the
/// name of the creature (R609).
const SOUND_MOB_PREFIX: &str = "sound_mob_";

/// The percent between two places of a volume slider. APPROX, our own
/// choice (R609): so 100 percent can be hit with the mouse on every one.
const VOLUME_STEP: f32 = 5.0;

/// The value of a key bind line that leaves the action unbound (R113).
const UNBOUND: &str = "unbound";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The values of the options file (12.9, 12.9.8).
///
/// The options screens show the subset of 12.9: field of view, render
/// distance, GUI scale, mouse sensitivity, and the key binds. The other
/// fields are read by haiku_render and by the game, and have no screen
/// of their own (R63).
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
  /// Field of view in degrees, from `MIN_FOV` to `MAX_FOV` (L5917).
  pub fov_degrees: f32,
  /// Render distance in chunks (L5774). It only decides what is drawn.
  pub render_distance: u32,
  /// Simulation distance in chunks (L5969). The chunks within it are live,
  /// and their blocks and entities tick. It is not capped by the render
  /// distance (issue simulation_distance).
  pub simulation_distance: u32,
  /// Whether the frames wait for the screen (L5769).
  pub vsync: bool,
  /// The most frames a second, a multiple of `FRAMERATE_STEP` from
  /// `MIN_FRAMERATE` to `MAX_FRAMERATE`, which means no limit (L5770).
  pub max_framerate: u32,
  /// GUI scale, where 0 is Auto and larger values are whole numbers
  /// (L5772, 12.1.1). The game clamps it to the window's maximum.
  pub gui_scale: u32,
  /// Mouse sensitivity as a fraction; it is shown as this times
  /// `SENSITIVITY_PERCENT` percent (L5802, R20).
  pub sensitivity: f32,
  /// Whether the horizontal mouse axis is inverted (L5802).
  pub invert_x: bool,
  /// Whether the vertical mouse axis is inverted (L5802).
  pub invert_y: bool,
  /// Whether the view bobs while walking (L5812).
  pub view_bobbing: bool,
  /// How much effects change the field of view, 0 to 1 (L5812).
  pub fov_effects: f32,
  /// How much the camera shakes when hurt, 0 to 1 (L5812).
  pub damage_tilt: f32,
  /// Whether the debug overlay shows less text (L5808).
  pub reduced_debug_info: bool,
  /// Whether the game pauses when the window loses focus (L5824).
  pub pause_on_lost_focus: bool,
  /// Whether F3 and H show advanced tooltips (L5824, R65).
  pub advanced_tooltips: bool,
  /// Brightness as a fraction from 0 to 1 (L5976). The field keeps the
  /// name of the contract; the options screens call it brightness.
  pub gamma: f32,
  /// Whether smooth lighting is on (L5778).
  pub smooth_lighting: bool,
  /// Whether clouds are drawn fancy (L5780).
  pub fancy_clouds: bool,
  /// The internal render scale, from 1 to `MAX_RENDER_SCALE`: how many
  /// pixels of the window one pixel of the world covers on each side. 1 is
  /// a sharp world, and 2 has the card draw a quarter of the pixels. In a
  /// window over Full HD the GUI looks the same with both (R706). Only the
  /// options file holds it (R22).
  pub render_scale: u32,
  /// The resource packs, highest priority first. A file is taken from the
  /// first pack that has it, so the default stack is Faithful with
  /// chill-pack under it (spec 11.7.3, R195). Empty for the built-in
  /// textures. A relative path is taken from the game folder (R150). The
  /// options file separates the names with ';', so a name cannot hold one,
  /// and the spaces at each end of a name are dropped on load (R195).
  pub resource_packs: Vec<String>,
  /// The Minecraft user name whose skin the player model wears, or empty
  /// for the plain colours. The skin is fetched from Mojang's servers
  /// once and kept in the skins folder of the game folder (R162).
  pub skin_user: String,
  /// The side of the main hand, where the first-person arm and the held
  /// item are drawn (R211).
  pub main_hand: MainHand,
  /// The lingering effect indicator: whether the icon of an effect that has
  /// run out stays for 5 seconds in red (SS 2, SS 9; R597).
  pub lingering_effects: bool,
  /// The places of the volume sliders (L5750, R609). The file holds one
  /// `sound_<key>` line for each sound group, and a `sound_mob_<name>` line
  /// for each creature whose slider is not at 1.
  pub sounds: SoundVolumes,
  /// The ticks of the Debug window: the target readout and the classic
  /// overlay (R545). The file holds one `debug_<key>` line each.
  pub debug: DebugOptions,
  /// The name of the totem animation whose turn is next, or empty for the
  /// first one (R580). The game writes it, so that the turns go on after
  /// a restart. The spaces at its ends are dropped on load.
  pub totem_next: String,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Settings {
  /// The defaults of Spec 12.9 and of the decision rows.
  pub fn defaults() -> Settings {
    Settings {
      fov_degrees: DEFAULT_FOV,
      render_distance: DEFAULT_RENDER_DISTANCE,
      simulation_distance: DEFAULT_SIMULATION_DISTANCE,
      vsync: true,
      max_framerate: DEFAULT_FRAMERATE,
      gui_scale: DEFAULT_GUI_SCALE,
      sensitivity: DEFAULT_SENSITIVITY,
      invert_x: false,
      invert_y: false,
      view_bobbing: true,
      fov_effects: 1.0,
      damage_tilt: 1.0,
      reduced_debug_info: false,
      pause_on_lost_focus: true,
      advanced_tooltips: false,
      gamma: DEFAULT_GAMMA,
      smooth_lighting: true,
      fancy_clouds: true,
      render_scale: DEFAULT_RENDER_SCALE,
      resource_packs: default_resource_packs(),
      skin_user: String::new(),
      main_hand: MainHand::Right,
      lingering_effects: true,
      sounds: SoundVolumes::default(),
      debug: DebugOptions::default(),
      totem_next: String::new(),
    }
  }

  /// The most frames a second, or None for Unlimited (L5770).
  pub fn frame_limit(&self) -> Option<u32> {
    (self.max_framerate < MAX_FRAMERATE).then_some(self.max_framerate)
  }

  /// The mouse look factor, `(0.6 s + 0.2)^3 * 8` for the sensitivity
  /// fraction `s` (L5802, inferred).
  ///
  /// `degrees_per_count` has it in degrees.
  pub fn look_factor(&self) -> f32 {
    let base = LOOK_SLOPE * self.sensitivity + LOOK_OFFSET;
    base * base * base * LOOK_SCALE
  }

  /// How far one mouse count turns the view, in degrees (R20, R607).
  pub fn degrees_per_count(&self) -> f32 {
    self.look_factor() * DEGREES_PER_COUNT
  }

  /// Reads the options file at `path`, and the key binds it holds into
  /// `b`.
  ///
  /// A missing file gives the defaults and the default bindings. A key
  /// the file does not name keeps its default. A line without `=`, an
  /// unknown name, a repeated name, a value out of range, or a key name
  /// that is not a key is an error that names the line. Only a volume out
  /// of the range of its slider is held to it instead (R609).
  ///
  /// # Errors
  ///
  /// `GameError::Io` when the file exists but cannot be read, and
  /// `GameError::Settings` for the first bad line.
  pub fn load(
    path: &Path,
    b: &mut KeyBindings,
  ) -> Result<Settings, GameError> {
    let text = match fs::read_to_string(path) {
      Ok(text) => text,
      Err(source) if source.kind() == ErrorKind::NotFound => {
        *b = KeyBindings::new();
        return Ok(Settings::defaults());
      }
      Err(source) => {
        return Err(GameError::Io {
          path: path.to_path_buf(),
          source,
        });
      }
    };
    let (settings, bindings) = parse(&text)?;
    *b = bindings;
    Ok(settings)
  }

  /// Writes the options and the bindings `b` to the file at `path`.
  ///
  /// # Errors
  ///
  /// `GameError::Io` when the file cannot be written.
  pub fn save(&self, path: &Path, b: &KeyBindings) -> Result<(), GameError> {
    fs::write(path, self.render(b)).map_err(|source| GameError::Io {
      path: path.to_path_buf(),
      source,
    })
  }

  /// The file text: one `name=value` line per setting, then one
  /// `key_<action>=<key>` line per action. A creature whose volume slider
  /// was not moved has no line (R609).
  fn render(&self, b: &KeyBindings) -> String {
    let mut lines = vec![
      format!("fov={}", self.fov_degrees),
      format!("render_distance={}", self.render_distance),
      format!("simulation_distance={}", self.simulation_distance),
      format!("vsync={}", self.vsync),
      format!("max_framerate={}", self.max_framerate),
      format!("gui_scale={}", self.gui_scale),
      format!("mouse_sensitivity={}", self.sensitivity),
      format!("invert_x={}", self.invert_x),
      format!("invert_y={}", self.invert_y),
      format!("view_bobbing={}", self.view_bobbing),
      format!("main_hand={}", self.main_hand.name()),
      format!("lingering_effects={}", self.lingering_effects),
      format!("fov_effects={}", self.fov_effects),
      format!("damage_tilt={}", self.damage_tilt),
      format!("reduced_debug_info={}", self.reduced_debug_info),
      format!("pause_on_lost_focus={}", self.pause_on_lost_focus),
      format!("advanced_tooltips={}", self.advanced_tooltips),
      format!("gamma={}", self.gamma),
      format!("smooth_lighting={}", self.smooth_lighting),
      format!("fancy_clouds={}", self.fancy_clouds),
      format!("render_scale={}", self.render_scale),
      format!(
        "resource_packs={}",
        self.resource_packs.join(PACK_SEPARATOR)
      ),
      format!("skin_user={}", self.skin_user),
      format!("totem_next={}", self.totem_next),
    ];
    lines.extend(DebugOption::ALL.iter().map(|option| {
      format!("debug_{}={}", option.key(), self.debug.get(*option))
    }));
    lines.extend(SoundGroup::ALL.iter().map(|group| {
      let level = self.sounds.group_slider(*group);
      format!("{SOUND_PREFIX}{}={level}", group.key())
    }));
    let untouched = SoundVolumes::default();
    for kind in MobKind::ALL {
      let level = self.sounds.mob_slider(kind);
      if level != untouched.mob_slider(kind) {
        lines.push(format!("{SOUND_MOB_PREFIX}{}={level}", kind.name()));
      }
    }
    lines.extend(b.iter().map(|(action, key)| {
      let key_name = key.map_or(UNBOUND, Key::name);
      format!("key_{}={key_name}", action.name())
    }));
    let mut text = lines.join("\n");
    text.push('\n');
    text
  }
}

/// Parses the text of an options file into settings and bindings.
///
/// Settings the text does not name keep their defaults. A blank line
/// is skipped.
fn parse(text: &str) -> Result<(Settings, KeyBindings), GameError> {
  let mut settings = Settings::defaults();
  let mut bindings = KeyBindings::new();
  let mut seen: HashSet<&str> = HashSet::new();
  for (index, raw) in text.lines().enumerate() {
    let line = index + 1;
    if raw.trim().is_empty() {
      continue;
    }
    let Some((name, value)) = raw.split_once('=') else {
      return Err(settings_error(line, "expected name=value"));
    };
    let (name, value) = (name.trim(), value.trim());
    if !seen.insert(name) {
      return Err(settings_error(line, &format!("{name} repeats")));
    }
    if let Err(reason) = apply(&mut settings, &mut bindings, name, value) {
      return Err(settings_error(line, &reason));
    }
  }
  Ok((settings, bindings))
}

/// Applies one `name=value` line to the settings or the bindings.
///
/// # Errors
///
/// The reason the line is rejected: an unknown name, or a value that is
/// malformed or out of range.
fn apply(
  settings: &mut Settings,
  bindings: &mut KeyBindings,
  name: &str,
  value: &str,
) -> Result<(), String> {
  if let Some(action_name) = name.strip_prefix("key_") {
    let action = Action::from_name(action_name)
      .ok_or_else(|| format!("unknown action {action_name}"))?;
    let key = if value == UNBOUND {
      None
    } else {
      Some(
        Key::from_name(value)
          .ok_or_else(|| format!("unknown key {value}"))?,
      )
    };
    bindings.set(action, key);
    return Ok(());
  }
  if let Some(key) = name.strip_prefix("debug_") {
    let option = DebugOption::from_key(key)
      .ok_or_else(|| format!("unknown setting {name}"))?;
    settings.debug.set(option, parse_bool(value)?);
    return Ok(());
  }
  // R609: the longer prefix first, which begins with the other one.
  if let Some(mob) = name.strip_prefix(SOUND_MOB_PREFIX) {
    let kind = MobKind::ALL
      .into_iter()
      .find(|kind| kind.name() == mob)
      .ok_or_else(|| format!("unknown setting {name}"))?;
    settings.sounds.set_mob(kind, parse_volume(value)?);
    return Ok(());
  }
  if let Some(key) = name.strip_prefix(SOUND_PREFIX) {
    let group = SoundGroup::from_key(key)
      .ok_or_else(|| format!("unknown setting {name}"))?;
    settings.sounds.set_group(group, parse_volume(value)?);
    return Ok(());
  }
  match name {
    "fov" => {
      settings.fov_degrees = parse_f32_in(value, MIN_FOV, MAX_FOV)?;
    }
    "render_distance" => {
      settings.render_distance =
        parse_u32_in(value, MIN_RENDER_DISTANCE, MAX_RENDER_DISTANCE)?;
    }
    "simulation_distance" => {
      settings.simulation_distance = parse_u32_in(
        value,
        MIN_SIMULATION_DISTANCE,
        MAX_SIMULATION_DISTANCE,
      )?;
    }
    "vsync" => settings.vsync = parse_bool(value)?,
    "max_framerate" => settings.max_framerate = parse_framerate(value)?,
    "gui_scale" => {
      settings.gui_scale = parse_u32_in(value, 0, u32::MAX)?;
    }
    "mouse_sensitivity" => {
      settings.sensitivity =
        parse_f32_in(value, MIN_FRACTION, MAX_FRACTION)?;
    }
    // The name of the setting before R607.
    "sensitivity" => {
      let old = parse_f32_in(value, MIN_FRACTION, MAX_FRACTION)?;
      settings.sensitivity = sensitivity_since_r607(old);
    }
    "invert_x" => settings.invert_x = parse_bool(value)?,
    "invert_y" => settings.invert_y = parse_bool(value)?,
    "view_bobbing" => settings.view_bobbing = parse_bool(value)?,
    "fov_effects" => {
      settings.fov_effects =
        parse_f32_in(value, MIN_FRACTION, MAX_FRACTION)?;
    }
    "damage_tilt" => {
      settings.damage_tilt =
        parse_f32_in(value, MIN_FRACTION, MAX_FRACTION)?;
    }
    "reduced_debug_info" => {
      settings.reduced_debug_info = parse_bool(value)?;
    }
    "pause_on_lost_focus" => {
      settings.pause_on_lost_focus = parse_bool(value)?;
    }
    "advanced_tooltips" => {
      settings.advanced_tooltips = parse_bool(value)?;
    }
    "gamma" => {
      settings.gamma = parse_f32_in(value, MIN_FRACTION, MAX_FRACTION)?;
    }
    "smooth_lighting" => settings.smooth_lighting = parse_bool(value)?,
    "fancy_clouds" => settings.fancy_clouds = parse_bool(value)?,
    "render_scale" => {
      settings.render_scale = parse_u32_in(value, 1, MAX_RENDER_SCALE)?;
    }
    "resource_packs" | "resource_pack" => {
      settings.resource_packs = split_packs(value);
    }
    "skin_user" => settings.skin_user = value.to_string(),
    "totem_next" => settings.totem_next = value.to_string(),
    "main_hand" => settings.main_hand = parse_main_hand(value)?,
    "lingering_effects" => {
      settings.lingering_effects = parse_bool(value)?;
    }
    _ => return Err(format!("unknown setting {name}")),
  }
  Ok(())
}

/// The default stack of resource packs, as owned names (R195).
fn default_resource_packs() -> Vec<String> {
  DEFAULT_RESOURCE_PACKS
    .iter()
    .map(|pack| pack.to_string())
    .collect()
}

/// The packs of a stack from its options text: the names between the
/// separators, without the empty ones. An empty text gives no packs, which
/// is the built-in textures (R195).
fn split_packs(value: &str) -> Vec<String> {
  value
    .split(PACK_SEPARATOR)
    .map(str::trim)
    .filter(|pack| !pack.is_empty())
    .map(str::to_string)
    .collect()
}

/// Reads a finite number from `value` that lies in `min` to `max`.
fn parse_f32_in(value: &str, min: f32, max: f32) -> Result<f32, String> {
  let parsed: f32 = value
    .parse()
    .map_err(|_| format!("{value} is not a number"))?;
  if !parsed.is_finite() || parsed < min || parsed > max {
    return Err(format!("{value} is outside {min} to {max}"));
  }
  Ok(parsed)
}

/// Reads the place of a volume slider from `value`, a finite number, which
/// `SoundVolumes` holds to the range of the slider (R609).
fn parse_volume(value: &str) -> Result<f32, String> {
  match value.parse::<f32>() {
    Ok(level) if level.is_finite() => Ok(level),
    _ => Err(format!("{value} is not a number")),
  }
}

/// Reads a whole number from `value` that lies in `min` to `max`.
fn parse_u32_in(value: &str, min: u32, max: u32) -> Result<u32, String> {
  let parsed: u32 = value
    .parse()
    .map_err(|_| format!("{value} is not a whole number"))?;
  if parsed < min || parsed > max {
    return Err(format!("{value} is outside {min} to {max}"));
  }
  Ok(parsed)
}

/// Reads a frame rate limit from `value`: a step of the slider (L5770).
fn parse_framerate(value: &str) -> Result<u32, String> {
  let limit = parse_u32_in(value, MIN_FRAMERATE, MAX_FRAMERATE)?;
  if !limit.is_multiple_of(FRAMERATE_STEP) {
    return Err(format!("{value} is not a multiple of {FRAMERATE_STEP}"));
  }
  Ok(limit)
}

/// Reads `true` or `false` from `value`.
fn parse_bool(value: &str) -> Result<bool, String> {
  match value {
    "true" => Ok(true),
    "false" => Ok(false),
    _ => Err(format!("{value} is not true or false")),
  }
}

/// Reads `right` or `left` from `value`, the main hand (R211). The
/// error wording is an own choice (R211), in the style of `parse_bool`.
fn parse_main_hand(value: &str) -> Result<MainHand, String> {
  MainHand::parse(value)
    .ok_or_else(|| format!("{value} is not right or left"))
}

/// The error for a bad line `line`, with its reason.
fn settings_error(line: usize, reason: &str) -> GameError {
  GameError::Settings {
    line,
    reason: reason.to_string(),
  }
}

/// The slider fraction that shows the FOV effects value `value`, from 0
/// (off) to 1 (100 percent). Values from 1 percent up sit on a
/// logarithm, so 10 percent sits halfway (issue fov_effects).
pub fn fov_effects_fraction(value: f32) -> f32 {
  if value <= 0.0 {
    return 0.0;
  }
  let log = value.log10() / FOV_EFFECTS_DECADES;
  (1.0 + log).clamp(FOV_EFFECTS_FIRST, MAX_FRACTION)
}

/// The FOV effects value at slider fraction `fraction`: 0 at the off end,
/// otherwise 1 percent at the first step rising logarithmically to 100
/// percent at the right end (issue fov_effects).
pub fn fov_effects_from_fraction(fraction: f32) -> f32 {
  if fraction <= 0.0 {
    return 0.0;
  }
  let exponent = FOV_EFFECTS_DECADES * (fraction.min(MAX_FRACTION) - 1.0);
  10.0_f32.powf(exponent)
}

/// The volume at `fraction` of the way of a slider that runs from 0 to
/// `most`, on the nearest step of `VOLUME_STEP` percent (R609).
pub fn volume_from_fraction(fraction: f32, most: f32) -> f32 {
  let steps = (fraction * most * 100.0 / VOLUME_STEP).round();
  steps * VOLUME_STEP / 100.0
}

/// The sensitivity fraction that turns the view as fast as `old` did before
/// R607, when `DEGREES_PER_COUNT` was missing and a mouse count turned it
/// by more than six times as much. What is faster than the greatest one
/// becomes that.
fn sensitivity_since_r607(old: f32) -> f32 {
  let base = (LOOK_SLOPE * old + LOOK_OFFSET) / DEGREES_PER_COUNT.cbrt();
  let fraction = (base - LOOK_OFFSET) / LOOK_SLOPE;
  fraction.clamp(MIN_FRACTION, MAX_FRACTION)
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// The line a bad options text is rejected at.
  fn rejected_line(text: &str) -> usize {
    match parse(text) {
      Err(GameError::Settings { line, .. }) => line,
      Err(_) => panic!("expected a Settings error"),
      Ok(_) => panic!("expected the text to be rejected"),
    }
  }

  #[test]
  fn spec_12_9_defaults_match_the_options_screens() {
    let s = Settings::defaults();
    assert_eq!(s.fov_degrees, 70.0);
    assert_eq!(s.render_distance, 12);
    assert_eq!(s.gui_scale, 0);
    assert_eq!(s.sensitivity, 0.25);
    assert!(!s.invert_x && !s.invert_y);
    assert!(s.view_bobbing && s.smooth_lighting && s.fancy_clouds);
    assert_eq!(s.gamma, 0.5);
    assert!(s.pause_on_lost_focus);
    assert!(!s.advanced_tooltips);
  }

  #[test]
  fn spec_12_9_4_look_factor_at_the_default_sensitivity() {
    // (0.6 * 0.25 + 0.2)^3 * 8 = 0.35^3 * 8
    let expected = 0.35_f32 * 0.35 * 0.35 * 8.0;
    assert!((Settings::defaults().look_factor() - expected).abs() < 1e-6);
  }

  #[test]
  fn r607_a_mouse_count_turns_by_a_twentieth_of_a_degree_at_the_default() {
    // 0.343 times 0.15 degrees: 7,000 counts for a full turn.
    let turn = Settings::defaults().degrees_per_count();
    assert!((turn - 0.05145).abs() < 1e-6, "{turn}");
  }

  #[test]
  fn r607_an_older_options_file_keeps_the_speed_of_the_mouse() {
    let read = |text: &str| match parse(text) {
      Ok((settings, _)) => settings,
      Err(_) => panic!("{text} must load"),
    };
    for old in [0.0, 0.15, 0.2, 0.25] {
      // Until then the look factor alone was taken for degrees.
      let before = Settings {
        sensitivity: old,
        ..Settings::defaults()
      };
      let now = read(&format!("sensitivity={old}\n"));
      let (was, is) = (before.look_factor(), now.degrees_per_count());
      assert!((was - is).abs() < 1e-4, "{old}: {was} and {is}");
    }
    assert_eq!(read("sensitivity=1\n").sensitivity, 1.0, "the most");
    // The new name is taken as it stands, and it is the one written.
    assert_eq!(read("mouse_sensitivity=0.15\n").sensitivity, 0.15);
    let text = Settings::defaults().render(&KeyBindings::new());
    assert!(text.contains("\nmouse_sensitivity=0.25\n"), "{text}");
    assert!(!text.contains("\nsensitivity="), "{text}");
  }

  #[test]
  fn spec_12_9_round_trip_keeps_every_value() {
    let mut s = Settings::defaults();
    s.fov_degrees = 90.5;
    s.render_distance = 20;
    s.gui_scale = 3;
    s.sensitivity = 0.4;
    s.invert_y = true;
    s.render_scale = 2;
    s.resource_packs = vec!["tmp/Faithful 32x - 26.3".to_string()];
    s.skin_user = "AsgerJon".to_string();
    let mut b = KeyBindings::new();
    b.set(Action::Jump, None);
    b.set(Action::Attack, Some(Key::X));
    let text = s.render(&b);
    let (back, bindings) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back, s);
    assert_eq!(bindings, b);
  }

  #[test]
  fn spec_12_9_missing_names_keep_their_defaults() {
    let (s, b) = match parse("fov=90\n") {
      Ok(pair) => pair,
      Err(_) => panic!("a partial file must load"),
    };
    assert_eq!(s.fov_degrees, 90.0);
    assert_eq!(s.render_distance, DEFAULT_RENDER_DISTANCE);
    assert_eq!(b, KeyBindings::new());
  }

  #[test]
  fn spec_12_9_blank_lines_are_skipped() {
    let (s, _) = match parse("\n  \nfov=80\n\n") {
      Ok(pair) => pair,
      Err(_) => panic!("blank lines must be skipped"),
    };
    assert_eq!(s.fov_degrees, 80.0);
  }

  #[test]
  fn spec_12_9_out_of_range_values_name_their_line() {
    assert_eq!(rejected_line("fov=200\n"), 1);
    assert_eq!(rejected_line("fov=80\nrender_distance=1\n"), 2);
    assert_eq!(rejected_line("sensitivity=1.5\n"), 1);
    assert_eq!(rejected_line("fov=NaN\n"), 1);
  }

  #[test]
  fn spec_12_9_malformed_and_unknown_lines_are_errors() {
    assert_eq!(rejected_line("fov 70\n"), 1);
    assert_eq!(rejected_line("bogus=1\n"), 1);
    assert_eq!(rejected_line("invert_x=yes\n"), 1);
    assert_eq!(rejected_line("key_no_such_action=W\n"), 1);
    assert_eq!(rejected_line("key_jump=NoSuchKey\n"), 1);
  }

  #[test]
  fn spec_12_9_repeated_names_are_errors() {
    assert_eq!(rejected_line("fov=70\nfov=80\n"), 2);
  }

  #[test]
  fn spec_12_9_unbound_keys_round_trip_as_unbound() {
    let (_, b) = match parse("key_jump=unbound\n") {
      Ok(pair) => pair,
      Err(_) => panic!("unbound is a valid binding"),
    };
    assert_eq!(b.key(Action::Jump), None);
  }

  #[test]
  fn the_default_stack_is_faithful_with_chill_pack_under_it() {
    let packs = Settings::defaults().resource_packs;
    assert_eq!(
      packs,
      vec![
        "textures/Faithful 32x - 26.3".to_string(),
        "textures/chill-pack".to_string(),
      ]
    );
  }

  /// R361: the default packs come from `textures/`, never from `tmp/`,
  /// which is an archive folder the defaults must not read.
  #[test]
  fn r361_default_packs_name_no_tmp_path() {
    for pack in DEFAULT_RESOURCE_PACKS {
      assert!(!pack.contains("tmp"), "{pack} names tmp/");
      assert!(pack.starts_with("textures/"), "{pack} is not in textures/");
    }
    let packs = Settings::defaults().resource_packs;
    assert!(packs.iter().all(|pack| !pack.contains("tmp")));
  }

  /// R361: each default pack is a folder under the repo root, which is
  /// two levels above this crate's manifest folder.
  #[test]
  fn r361_default_packs_are_folders_under_the_repo_root() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    for pack in DEFAULT_RESOURCE_PACKS {
      let folder = root.join(pack);
      assert!(folder.is_dir(), "{} is not a folder", folder.display());
    }
  }

  #[test]
  fn an_empty_packs_line_gives_the_built_in_textures() {
    let (s, _) = match parse("resource_packs=\n") {
      Ok(pair) => pair,
      Err(_) => panic!("an empty stack is valid"),
    };
    assert!(s.resource_packs.is_empty());
  }

  #[test]
  fn packs_are_split_on_semicolons_and_trimmed() {
    let (s, _) = match parse("resource_packs= a ; b;;\n") {
      Ok(pair) => pair,
      Err(_) => panic!("a stack of names is valid"),
    };
    assert_eq!(s.resource_packs, vec!["a".to_string(), "b".to_string()]);
  }

  #[test]
  fn the_old_single_pack_key_still_loads() {
    let (s, _) = match parse("resource_pack=tmp/one\n") {
      Ok(pair) => pair,
      Err(_) => panic!("the old key is still read"),
    };
    assert_eq!(s.resource_packs, vec!["tmp/one".to_string()]);
  }

  /// Own choice (R211): a left main hand is written as `main_hand=left`
  /// and read back from the file.
  #[test]
  fn main_hand_left_survives_save_and_load() {
    let path = std::env::temp_dir().join(format!(
      "haiku_settings_main_hand_{}.txt",
      std::process::id()
    ));
    let mut s = Settings::defaults();
    s.main_hand = MainHand::Left;
    s.save(&path, &KeyBindings::new())
      .expect("the options file is written");
    let text = fs::read_to_string(&path).expect("the file is read");
    assert!(text.lines().any(|line| line == "main_hand=left"));
    let mut b = KeyBindings::new();
    let back = Settings::load(&path, &mut b)
      .expect("the options file is loaded");
    fs::remove_file(&path).expect("the test file goes");
    assert_eq!(back.main_hand, MainHand::Left);
  }

  /// Own choice (R211): only `right` and `left` are main hands, so any
  /// other value, including a capitalised name, is a line error.
  #[test]
  fn main_hand_unknown_value_is_an_error() {
    assert_eq!(rejected_line("main_hand=middle\n"), 1);
    assert_eq!(rejected_line("fov=70\nmain_hand=Left\n"), 2);
  }

  #[test]
  fn issue_fov_effects_full_is_the_right_end_and_off_the_left() {
    assert_eq!(fov_effects_fraction(1.0), 1.0, "100 percent at the end");
    assert_eq!(fov_effects_from_fraction(1.0), 1.0);
    assert_eq!(fov_effects_fraction(0.0), 0.0, "off at the left end");
    assert_eq!(fov_effects_from_fraction(0.0), 0.0);
  }

  #[test]
  fn issue_fov_effects_slider_is_logarithmic() {
    // 10 percent is halfway between 1 and 100 percent on a log scale.
    assert!((fov_effects_fraction(0.1) - 0.5).abs() < 1e-6);
    assert!((fov_effects_from_fraction(0.5) - 0.1).abs() < 1e-6);
    // 1 percent sits just right of off, not on it.
    assert!(fov_effects_fraction(0.01) > 0.0);
    assert!(fov_effects_from_fraction(0.0005) > 0.0099);
  }

  #[test]
  fn issue_fov_effects_round_trips_through_the_slider() {
    for value in [0.01_f32, 0.25, 0.5, 0.9, 1.0] {
      let back = fov_effects_from_fraction(fov_effects_fraction(value));
      let ratio = back / value;
      assert!((ratio - 1.0).abs() < 0.01, "{value} came back as {back}");
    }
  }

  #[test]
  fn issue_simulation_distance_defaults_to_12() {
    assert_eq!(Settings::defaults().simulation_distance, 12);
  }

  #[test]
  fn issue_simulation_distance_round_trips_as_text() {
    let mut s = Settings::defaults();
    s.simulation_distance = 20;
    let text = s.render(&KeyBindings::new());
    assert!(text.lines().any(|line| line == "simulation_distance=20"));
    let (back, _) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back.simulation_distance, 20);
    assert_eq!(back, s);
  }

  #[test]
  fn issue_simulation_distance_is_not_capped_by_render_distance() {
    let text = "render_distance=4\nsimulation_distance=12\n";
    let (s, _) = match parse(text) {
      Ok(pair) => pair,
      Err(_) => panic!("both distances load"),
    };
    assert_eq!(s.render_distance, 4);
    assert_eq!(s.simulation_distance, 12);
  }

  #[test]
  fn issue_simulation_distance_missing_key_keeps_the_default() {
    let (s, _) = match parse("fov=80\n") {
      Ok(pair) => pair,
      Err(_) => panic!("a partial file must load"),
    };
    assert_eq!(s.simulation_distance, DEFAULT_SIMULATION_DISTANCE);
  }

  #[test]
  fn issue_simulation_distance_range_is_enforced() {
    assert_eq!(rejected_line("simulation_distance=1\n"), 1);
    assert_eq!(rejected_line("fov=70\nsimulation_distance=33\n"), 2);
    for value in [MIN_SIMULATION_DISTANCE, MAX_SIMULATION_DISTANCE] {
      let text = format!("simulation_distance={value}\n");
      let (s, _) = match parse(&text) {
        Ok(pair) => pair,
        Err(_) => panic!("{value} is in range"),
      };
      assert_eq!(s.simulation_distance, value);
    }
  }

  #[test]
  fn r580_the_next_totem_animation_survives_save_and_load() {
    let mut s = Settings::defaults();
    assert_eq!(s.totem_next, "");
    s.totem_next = "my dance=2".to_string();
    let text = s.render(&KeyBindings::new());
    let (back, _) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back.totem_next, "my dance=2");
    assert_eq!(back, s);
  }

  #[test]
  fn r586_vsync_is_on_and_the_limit_is_120_by_default() {
    let s = Settings::defaults();
    assert!(s.vsync, "L5769");
    assert_eq!(s.max_framerate, 120, "L5770");
    assert_eq!(s.frame_limit(), Some(120));
    let most = Settings {
      max_framerate: MAX_FRAMERATE,
      ..Settings::defaults()
    };
    assert_eq!(most.frame_limit(), None, "260 is Unlimited");
  }

  #[test]
  fn r586_the_frame_options_survive_save_and_load() {
    let mut s = Settings::defaults();
    s.vsync = false;
    s.max_framerate = 60;
    let text = s.render(&KeyBindings::new());
    assert!(text.contains("vsync=false\nmax_framerate=60\n"), "{text}");
    let (back, _) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back, s);
    // A file from before them has the defaults.
    let (old, _) = match parse("fov=80\n") {
      Ok(pair) => pair,
      Err(_) => panic!("an old file must load"),
    };
    assert_eq!((old.vsync, old.max_framerate), (true, 120));
  }

  #[test]
  fn r586_a_limit_that_is_no_step_of_the_slider_names_its_line() {
    assert_eq!(rejected_line("max_framerate=0\n"), 1);
    assert_eq!(rejected_line("fov=70\nmax_framerate=270\n"), 2);
    assert_eq!(rejected_line("max_framerate=125\n"), 1);
    assert_eq!(rejected_line("vsync=on\n"), 1);
  }

  #[test]
  fn r597_the_lingering_indicator_is_on_and_its_switch_is_written() {
    let mut s = Settings::defaults();
    assert!(s.lingering_effects, "SS 2");
    s.lingering_effects = false;
    let text = s.render(&KeyBindings::new());
    assert!(text.lines().any(|line| line == "lingering_effects=false"));
    let (back, _) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back, s);
    // A file from before the switch has it on.
    let (old, _) = match parse("fov=80\n") {
      Ok(pair) => pair,
      Err(_) => panic!("an old file must load"),
    };
    assert!(old.lingering_effects);
    assert_eq!(rejected_line("lingering_effects=on\n"), 1);
  }

  /// The settings that `text` holds.
  fn read(text: &str) -> Settings {
    match parse(text) {
      Ok((settings, _)) => settings,
      Err(_) => panic!("{text} must load"),
    }
  }

  /// The lines about volumes in the file that `settings` are written to.
  fn sound_lines(settings: &Settings) -> Vec<String> {
    let text = settings.render(&KeyBindings::new());
    let lines = text.lines().filter(|line| line.starts_with("sound_"));
    lines.map(str::to_string).collect()
  }

  #[test]
  fn r609_the_file_has_a_line_for_each_group_and_each_moved_creature() {
    let mut s = Settings::defaults();
    let groups = [
      "sound_master=1",
      "sound_music=1",
      "sound_hostile=1",
      "sound_friendly=1",
      "sound_blocks=1",
      "sound_players=1",
      "sound_ambient=1",
    ];
    assert_eq!(sound_lines(&s), groups, "no creature was moved");
    s.sounds.set_group(SoundGroup::Master, 0.35);
    s.sounds.set_mob(MobKind::Zombie, 0.5);
    s.sounds.set_mob(MobKind::WitherSkeleton, 0.0);
    let lines = sound_lines(&s);
    assert_eq!(lines[0], "sound_master=0.35");
    let mobs = ["sound_mob_zombie=0.5", "sound_mob_wither_skeleton=0"];
    assert_eq!(lines[7..], mobs);
    let back = read(&s.render(&KeyBindings::new()));
    assert_eq!(back, s, "it is read back");
    // All of them moved: 7 lines and one for each creature.
    for kind in MobKind::ALL {
      s.sounds.set_mob(kind, 1.95);
    }
    assert_eq!(sound_lines(&s).len(), 7 + MobKind::ALL.len());
    assert_eq!(read(&s.render(&KeyBindings::new())), s);
  }

  #[test]
  fn r609_a_volume_without_a_line_is_1_and_one_out_of_range_is_held() {
    assert_eq!(read("fov=80\n").sounds, SoundVolumes::default());
    let s = read("sound_hostile=9\nsound_mob_fox=9\nsound_mob_cow=-1\n");
    assert_eq!(s.sounds.group_slider(SoundGroup::Hostile), 1.0);
    assert_eq!(s.sounds.mob_slider(MobKind::Fox), 2.0);
    assert_eq!(s.sounds.mob_slider(MobKind::Cow), 0.0);
    assert_eq!(s.sounds.mob_slider(MobKind::Pig), 1.0);
  }

  #[test]
  fn r609_a_volume_of_nothing_known_or_no_number_names_its_line() {
    assert_eq!(rejected_line("fov=70\nsound_weather=1\n"), 2);
    assert_eq!(rejected_line("sound_mob_spider=1\n"), 1);
    assert_eq!(rejected_line("sound_master=loud\n"), 1);
    assert_eq!(rejected_line("sound_mob_pig=NaN\n"), 1);
    assert_eq!(rejected_line("sound_mob_pig=inf\n"), 1);
  }

  #[test]
  fn r609_a_volume_slider_goes_in_steps_of_5_percent() {
    assert_eq!(volume_from_fraction(0.0, 1.0), 0.0);
    assert_eq!(volume_from_fraction(0.33, 1.0), 0.35);
    assert_eq!(volume_from_fraction(0.5, 2.0), 1.0);
    assert_eq!(volume_from_fraction(1.0, 2.0), 2.0);
    // One unit off the ends of the narrowest slider: its handle of 8 units
    // has a way of 98.
    assert_eq!(volume_from_fraction(97.0 / 98.0, 2.0), 2.0);
    assert_eq!(volume_from_fraction(1.0 / 98.0, 2.0), 0.0);
  }

  #[test]
  fn r545_the_debug_ticks_default_to_off() {
    let s = Settings::defaults();
    for option in DebugOption::ALL {
      assert!(!s.debug.get(option), "{option:?} starts off");
    }
  }

  #[test]
  fn r545_the_debug_ticks_survive_save_and_load() {
    let mut s = Settings::defaults();
    s.debug.set(DebugOption::TargetReadout, true);
    s.debug.set(DebugOption::Coordinates, true);
    s.debug.set(DebugOption::ClassicOverlay, true);
    let text = s.render(&KeyBindings::new());
    assert!(text.contains("debug_target_readout=true\n"));
    assert!(text.contains("debug_state_information=false\n"));
    let (back, _) = match parse(&text) {
      Ok(pair) => pair,
      Err(_) => panic!("saved text must load"),
    };
    assert_eq!(back, s);
    assert!(back.debug.get(DebugOption::Coordinates));
    assert!(!back.debug.get(DebugOption::CreatureHealth));
  }

  #[test]
  fn r545_an_old_file_without_the_debug_keys_loads_with_them_off() {
    let old = "fov=80\nview_bobbing=false\nskin_user=steve\n";
    let (s, _) = match parse(old) {
      Ok(pair) => pair,
      Err(_) => panic!("an old file must load"),
    };
    assert_eq!(s.fov_degrees, 80.0);
    assert_eq!(s.debug, DebugOptions::default());
  }

  #[test]
  fn r545_a_bad_debug_line_names_its_line() {
    assert_eq!(rejected_line("fov=70\ndebug_nonsense=true\n"), 2);
    assert_eq!(rejected_line("debug_coordinates=maybe\n"), 1);
    let twice = "debug_coordinates=true\ndebug_coordinates=false\n";
    assert_eq!(rejected_line(twice), 2);
  }
}
