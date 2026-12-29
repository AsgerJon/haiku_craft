//! Cli: the parsed command line.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::path::PathBuf;

use haiku_game::{
  MAX_FOV, MAX_RENDER_DISTANCE, MIN_FOV, MIN_RENDER_DISTANCE,
};

use crate::app_error::AppError;
use crate::bench_weather::BenchWeather;
use crate::cli_mode::CliMode;
use crate::frame_bench_options::FrameBenchOptions;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The usage text, printed by `--help` and after a usage error.
/// Own text, R133.
pub const USAGE: &str = "\
usage: haiku_craft [--help] [--no-audio] [--cpu-present]
       haiku_craft --headless --world <dir> [--seed <s>] --ticks <n>
       haiku_craft --screenshot <out.png> [--seed <s>] [--size WxH]
                   [--time <t>] [--gpu] [--resource-pack <a;b>]
       haiku_craft --gen-bench <n> [--seed <s>]
       haiku_craft --frame-bench <frames> [--seed <s>] [--size WxH]
                   [--time <t>] [--weather <rain|showers|thunder>]
                   [--distance <chunks>] [--fov <degrees>] [--mobs <n>]
                   [--cpu] [--gatehouse | --sail <ticks> | --bench-aether
                   | --height <y>]
                   [--shot <out.png>] [--resource-pack <a;b>]
                   [--render-scale <n>]";

/// The flag that prints the usage text. Own addition, R130.
const HELP_FLAG: &str = "--help";

/// The flag that runs ticks in a world folder with no window.
/// Own flag name, R133.
const HEADLESS_FLAG: &str = "--headless";

/// The flag that names the world folder for headless runs.
/// Own flag name, R133.
const WORLD_FLAG: &str = "--world";

/// The flag that gives the seed text of a new world or the bench.
/// Own flag name, R133.
const SEED_FLAG: &str = "--seed";

/// The flag that gives the number of ticks for a headless run.
/// Own flag name, R133.
const TICKS_FLAG: &str = "--ticks";

/// The flag that names the PNG file a screenshot writes.
/// Own flag name, R133.
const SCREENSHOT_FLAG: &str = "--screenshot";

/// The flag that gives the window size of a screenshot.
/// Own flag name, R133.
const SIZE_FLAG: &str = "--size";

/// The flag that sets the world clock of a screenshot.
/// Own flag name, R133.
const TIME_FLAG: &str = "--time";

/// The switch that draws a screenshot on the GPU (R135).
/// Own flag name, R135.
const GPU_FLAG: &str = "--gpu";

/// The flag that names the resource pack folder of a screenshot (R150).
/// Own flag name, R150.
const RESOURCE_PACK_FLAG: &str = "--resource-pack";

/// The flag that times terrain generation for a number of chunks.
/// Own flag name, R133.
const GEN_BENCH_FLAG: &str = "--gen-bench";

/// The switch that runs the window with no sound output (R379).
/// Own flag name, R379.
const NO_AUDIO_FLAG: &str = "--no-audio";

/// The switch that presents the window's frames the old way: read back
/// from the GPU and scaled into the window on the CPU (lag stage 27, the
/// present to the window). Own flag name.
const CPU_PRESENT_FLAG: &str = "--cpu-present";

/// The flag that times drawn frames, with the number of frames (lag
/// stage 15). Own flag, R133.
const FRAME_BENCH_FLAG: &str = "--frame-bench";

/// The flag for the render distance of a frame bench, in chunks. Own
/// flag, R133.
const DISTANCE_FLAG: &str = "--distance";

/// The flag for the number of mobs a frame bench puts in view. Own
/// flag, R133.
const MOBS_FLAG: &str = "--mobs";

/// The flag for the PNG a frame bench writes of its last frame. Own
/// flag, R133.
const SHOT_FLAG: &str = "--shot";

/// The flag for how many pixels of the window one of the world covers on
/// each side in a frame bench, as `render_scale` of the options file (R706).
/// Own flag.
const RENDER_SCALE_FLAG: &str = "--render-scale";

/// The switch that draws the frames of a frame bench on the CPU. Own
/// flag, R133.
const CPU_FLAG: &str = "--cpu";

/// The switch that moves a frame bench in front of the nearest
/// Gatehouse (R542). Own flag.
const GATEHOUSE_FLAG: &str = "--gatehouse";

/// The flag that puts a frame bench aboard an End ship, so many ticks on
/// her way (R605). Own flag.
const SAIL_FLAG: &str = "--sail";

/// The switch that has a frame bench dream, and look at the sea of clouds
/// from the end of the pier there (R617). Own flag.
const AETHER_FLAG: &str = "--bench-aether";

/// The flag for the weather that the frames of a frame bench are in (R710).
/// Own flag.
const WEATHER_FLAG: &str = "--weather";

/// The flag for the height at which the eye of a frame bench hangs over the
/// spawn (R710). Own flag.
const HEIGHT_FLAG: &str = "--height";

/// The flag for the field of view of a frame bench in degrees (R710). Own
/// flag.
const FOV_FLAG: &str = "--fov";

/// The flags that take no value.
/// Own flag list, R133.
const SWITCH_FLAGS: [&str; 8] = [
  HELP_FLAG,
  HEADLESS_FLAG,
  GPU_FLAG,
  NO_AUDIO_FLAG,
  CPU_FLAG,
  CPU_PRESENT_FLAG,
  GATEHOUSE_FLAG,
  AETHER_FLAG,
];

/// The switches that go with the window, which no mode flag selects.
/// Own flag list.
const WINDOW_FLAGS: [&str; 2] = [NO_AUDIO_FLAG, CPU_PRESENT_FLAG];

/// The flags that take a value.
/// Own flag list, R133.
const VALUE_FLAGS: [&str; 17] = [
  WORLD_FLAG,
  SEED_FLAG,
  TICKS_FLAG,
  SCREENSHOT_FLAG,
  SIZE_FLAG,
  RENDER_SCALE_FLAG,
  TIME_FLAG,
  GEN_BENCH_FLAG,
  RESOURCE_PACK_FLAG,
  FRAME_BENCH_FLAG,
  DISTANCE_FLAG,
  MOBS_FLAG,
  SHOT_FLAG,
  SAIL_FLAG,
  WEATHER_FLAG,
  HEIGHT_FLAG,
  FOV_FLAG,
];

/// The flags that select a mode.
/// Own flag list, R133.
const MODE_FLAGS: [&str; 4] = [
  HEADLESS_FLAG,
  SCREENSHOT_FLAG,
  GEN_BENCH_FLAG,
  FRAME_BENCH_FLAG,
];

/// The size text a `--size` value must have, in words.
/// Own text, R133.
const SIZE_EXPECTED: &str = "a size like 854x480";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The parsed command line: the mode and its settings.
#[derive(Clone, Debug, PartialEq)]
pub struct Cli {
  /// The mode the command line selects.
  mode: CliMode,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl Cli {
  /// Parses the arguments that follow the program name.
  ///
  /// No arguments select the window, and so do its switches alone
  /// (`--no-audio`, `--cpu-present`). `--help` selects the usage text.
  ///
  /// # Errors
  ///
  /// The usage errors of `AppError`: an unknown, repeated, or valueless
  /// flag, a value the flag does not accept, a flag that does not belong
  /// to its mode, a mode flag missing its required flags, and two mode
  /// flags together.
  pub fn parse<I>(args: I) -> Result<Cli, AppError>
  where
    I: IntoIterator<Item = String>,
  {
    let flags = collect_flags(args)?;
    let mode = mode_of(&flags)?;
    Ok(Cli { mode })
  }

  /// The parsed mode, consuming the command line.
  pub fn into_mode(self) -> CliMode {
    self.mode
  }
}

/// Splits the arguments into flags and their values.
///
/// A switch gets an empty value. A flag that takes a value takes the
/// next argument, which must not itself start with `--`.
fn collect_flags<I>(args: I) -> Result<Vec<(String, String)>, AppError>
where
  I: IntoIterator<Item = String>,
{
  let mut flags: Vec<(String, String)> = Vec::new();
  let mut rest = args.into_iter();
  while let Some(arg) = rest.next() {
    if !arg.starts_with("--") {
      return Err(AppError::UnexpectedArgument { arg });
    }
    if !is_known(&arg) {
      return Err(AppError::UnknownFlag { flag: arg });
    }
    if has(&flags, &arg) {
      return Err(AppError::RepeatedFlag { flag: arg });
    }
    let value = if VALUE_FLAGS.contains(&arg.as_str()) {
      match rest.next() {
        Some(value) if !value.starts_with("--") => value,
        _ => return Err(AppError::MissingValue { flag: arg }),
      }
    } else {
      String::new()
    };
    flags.push((arg, value));
  }
  Ok(flags)
}

/// Whether `flag` is one the program knows.
fn is_known(flag: &str) -> bool {
  SWITCH_FLAGS.contains(&flag) || VALUE_FLAGS.contains(&flag)
}

/// Whether `flags` holds `name`.
fn has(flags: &[(String, String)], name: &str) -> bool {
  flags.iter().any(|(flag, _)| flag == name)
}

/// The value given with `name`, when `flags` holds it.
fn value_of<'a>(
  flags: &'a [(String, String)],
  name: &str,
) -> Option<&'a str> {
  flags
    .iter()
    .find(|(flag, _)| flag == name)
    .map(|(_, value)| value.as_str())
}

/// The value given with `name`, which must be present.
///
/// # Errors
///
/// `AppError::MissingFlag` when `name` is not in `flags`.
fn required<'a>(
  flags: &'a [(String, String)],
  name: &str,
  mode: &str,
) -> Result<&'a str, AppError> {
  value_of(flags, name).ok_or_else(|| AppError::MissingFlag {
    flag: name.to_string(),
    mode: mode.to_string(),
  })
}

/// Checks that every flag in `flags` is one of `allowed` for `mode`.
///
/// # Errors
///
/// `AppError::FlagNotAllowed` for the first flag that is not allowed.
fn check_allowed(
  flags: &[(String, String)],
  mode: &str,
  allowed: &[&str],
) -> Result<(), AppError> {
  for (flag, _) in flags {
    if !allowed.contains(&flag.as_str()) {
      return Err(AppError::FlagNotAllowed {
        flag: flag.clone(),
        mode: mode.to_string(),
      });
    }
  }
  Ok(())
}

/// Chooses the mode from the flags.
///
/// No flags, or only the switches of the window (`--no-audio`,
/// `--cpu-present`), select the window. `--help` selects the usage text.
///
/// # Errors
///
/// The usage errors of the mode flags, `ConflictingModes` for two mode
/// flags, and the errors of `window_mode` for flags that belong to no
/// mode.
fn mode_of(flags: &[(String, String)]) -> Result<CliMode, AppError> {
  if has(flags, HELP_FLAG) {
    return Ok(CliMode::Help);
  }
  let modes: Vec<&str> = MODE_FLAGS
    .iter()
    .copied()
    .filter(|mode| has(flags, mode))
    .collect();
  match modes.as_slice() {
    [one, two, ..] => Err(AppError::ConflictingModes {
      first: one.to_string(),
      second: two.to_string(),
    }),
    [HEADLESS_FLAG] => headless_mode(flags),
    [SCREENSHOT_FLAG] => screenshot_mode(flags),
    [GEN_BENCH_FLAG] => gen_bench_mode(flags),
    [FRAME_BENCH_FLAG] => frame_bench_mode(flags),
    _ => window_mode(flags),
  }
}

/// The window mode from its flags: none, or any of `WINDOW_FLAGS`, which
/// are `--no-audio` (R379) and `--cpu-present`.
///
/// # Errors
///
/// `NeedsMode` for the first flag that belongs to no mode, such as
/// `--world` given without a mode flag.
fn window_mode(flags: &[(String, String)]) -> Result<CliMode, AppError> {
  let stray = flags
    .iter()
    .find(|(flag, _)| !WINDOW_FLAGS.contains(&flag.as_str()));
  match stray {
    Some((flag, _)) => Err(AppError::NeedsMode { flag: flag.clone() }),
    None => Ok(CliMode::Window {
      no_audio: has(flags, NO_AUDIO_FLAG),
      cpu_present: has(flags, CPU_PRESENT_FLAG),
    }),
  }
}

/// The headless mode from its flags.
///
/// # Errors
///
/// `MissingFlag` without `--world` or `--ticks`, and the value errors of
/// those flags.
fn headless_mode(flags: &[(String, String)]) -> Result<CliMode, AppError> {
  check_allowed(
    flags,
    HEADLESS_FLAG,
    &[HEADLESS_FLAG, WORLD_FLAG, SEED_FLAG, TICKS_FLAG],
  )?;
  let world = required(flags, WORLD_FLAG, HEADLESS_FLAG)?;
  let ticks = required(flags, TICKS_FLAG, HEADLESS_FLAG)?;
  Ok(CliMode::Headless {
    world: path_of(WORLD_FLAG, world)?,
    seed: seed_of(flags)?,
    ticks: parse_count(TICKS_FLAG, ticks)?,
  })
}

/// The screenshot mode from its flags.
///
/// # Errors
///
/// The value errors of `--screenshot`, `--size`, `--time`, and
/// `--resource-pack`.
fn screenshot_mode(flags: &[(String, String)]) -> Result<CliMode, AppError> {
  check_allowed(
    flags,
    SCREENSHOT_FLAG,
    &[
      SCREENSHOT_FLAG,
      SEED_FLAG,
      SIZE_FLAG,
      TIME_FLAG,
      GPU_FLAG,
      RESOURCE_PACK_FLAG,
    ],
  )?;
  let path = required(flags, SCREENSHOT_FLAG, SCREENSHOT_FLAG)?;
  let size = value_of(flags, SIZE_FLAG).map(parse_size).transpose()?;
  let time = value_of(flags, TIME_FLAG)
    .map(|value| parse_count(TIME_FLAG, value))
    .transpose()?;
  let resource_packs = value_of(flags, RESOURCE_PACK_FLAG).map(packs_of);
  Ok(CliMode::Screenshot {
    path: path_of(SCREENSHOT_FLAG, path)?,
    seed: seed_of(flags)?,
    size,
    time,
    gpu: has(flags, GPU_FLAG),
    resource_packs,
  })
}

/// The resource packs of a `--resource-pack` value: folder names separated
/// by semicolons, highest priority first. An empty value is no packs, which
/// is the built-in textures (R195).
fn packs_of(value: &str) -> Vec<PathBuf> {
  value
    .split(';')
    .map(str::trim)
    .filter(|name| !name.is_empty())
    .map(PathBuf::from)
    .collect()
}

/// The bench mode from its flags.
///
/// # Errors
///
/// The value errors of `--gen-bench` and `--seed`.
fn gen_bench_mode(flags: &[(String, String)]) -> Result<CliMode, AppError> {
  check_allowed(flags, GEN_BENCH_FLAG, &[GEN_BENCH_FLAG, SEED_FLAG])?;
  let chunks = required(flags, GEN_BENCH_FLAG, GEN_BENCH_FLAG)?;
  Ok(CliMode::GenBench {
    chunks: parse_chunks(chunks)?,
    seed: seed_of(flags)?,
  })
}

/// The frame bench mode from its flags (lag stage 15).
///
/// # Errors
///
/// The value errors of `--frame-bench`, `--seed`, `--size`,
/// `--render-scale`, `--time`, `--weather`, `--distance`, `--fov`,
/// `--mobs`, `--sail`, `--height`, and `--shot`. `--cpu` takes no value.
/// `AppError::ConflictingModes` for two of `--gatehouse`, `--sail`,
/// `--bench-aether` and `--height`, which lead to different places.
fn frame_bench_mode(
  flags: &[(String, String)],
) -> Result<CliMode, AppError> {
  check_allowed(
    flags,
    FRAME_BENCH_FLAG,
    &[
      FRAME_BENCH_FLAG,
      SEED_FLAG,
      SIZE_FLAG,
      RENDER_SCALE_FLAG,
      TIME_FLAG,
      DISTANCE_FLAG,
      MOBS_FLAG,
      CPU_FLAG,
      GATEHOUSE_FLAG,
      SAIL_FLAG,
      AETHER_FLAG,
      WEATHER_FLAG,
      HEIGHT_FLAG,
      FOV_FLAG,
      SHOT_FLAG,
      RESOURCE_PACK_FLAG,
    ],
  )?;
  let frames = required(flags, FRAME_BENCH_FLAG, FRAME_BENCH_FLAG)?;
  let size = value_of(flags, SIZE_FLAG).map(parse_size).transpose()?;
  let render_scale = value_of(flags, RENDER_SCALE_FLAG)
    .map(|value| parse_positive(RENDER_SCALE_FLAG, value, "pixels"))
    .transpose()?;
  let time = value_of(flags, TIME_FLAG)
    .map(|value| parse_count(TIME_FLAG, value))
    .transpose()?;
  let distance = value_of(flags, DISTANCE_FLAG)
    .map(parse_distance)
    .transpose()?;
  let mobs = match value_of(flags, MOBS_FLAG) {
    Some(value) => parse_amount(MOBS_FLAG, value, "mobs")?,
    None => 0,
  };
  let gatehouse = has(flags, GATEHOUSE_FLAG);
  let sail = value_of(flags, SAIL_FLAG)
    .map(|value| parse_amount(SAIL_FLAG, value, "ticks"))
    .transpose()?;
  let weather =
    value_of(flags, WEATHER_FLAG).map(parse_weather).transpose()?;
  let height = value_of(flags, HEIGHT_FLAG).map(parse_height).transpose()?;
  let fov = value_of(flags, FOV_FLAG).map(parse_fov).transpose()?;
  let places: Vec<&str> =
    [GATEHOUSE_FLAG, SAIL_FLAG, AETHER_FLAG, HEIGHT_FLAG]
      .into_iter()
      .filter(|place| has(flags, place))
      .collect();
  if let [first, second, ..] = places.as_slice() {
    return Err(AppError::ConflictingModes {
      first: first.to_string(),
      second: second.to_string(),
    });
  }
  let shot = value_of(flags, SHOT_FLAG)
    .map(|value| path_of(SHOT_FLAG, value))
    .transpose()?;
  Ok(CliMode::FrameBench(FrameBenchOptions {
    frames: u64::from(parse_positive(FRAME_BENCH_FLAG, frames, "frames")?),
    seed: seed_of(flags)?,
    size,
    render_scale,
    time,
    distance,
    mobs,
    cpu: has(flags, CPU_FLAG),
    gatehouse,
    sail,
    aether: has(flags, AETHER_FLAG),
    weather,
    height,
    fov,
    shot,
    resource_packs: value_of(flags, RESOURCE_PACK_FLAG).map(packs_of),
  }))
}

/// Builds the error for a value that `flag` does not accept.
fn bad_value(flag: &str, value: &str, expected: &str) -> AppError {
  AppError::BadValue {
    flag: flag.to_string(),
    value: value.to_string(),
    expected: expected.to_string(),
  }
}

/// A path from a flag value, which must not be blank.
///
/// # Errors
///
/// `AppError::BadValue` for a blank value.
fn path_of(flag: &str, value: &str) -> Result<PathBuf, AppError> {
  if value.trim().is_empty() {
    return Err(bad_value(flag, value, "a path that is not blank"));
  }
  Ok(PathBuf::from(value))
}

/// The seed text from `--seed`, when given. It must not be blank.
///
/// # Errors
///
/// `AppError::BadValue` for a blank seed.
fn seed_of(flags: &[(String, String)]) -> Result<Option<String>, AppError> {
  match value_of(flags, SEED_FLAG) {
    None => Ok(None),
    Some(text) if text.trim().is_empty() => {
      Err(bad_value(SEED_FLAG, text, "a seed that is not blank"))
    }
    Some(text) => Ok(Some(text.to_string())),
  }
}

/// A count of ticks or clock ticks, as a whole number from zero up.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not a whole number.
fn parse_count(flag: &str, value: &str) -> Result<u64, AppError> {
  value
    .parse::<u64>()
    .map_err(|_| bad_value(flag, value, "a whole number of ticks"))
}

/// A window size from `WxH`, with both sides at least 1.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not two positive numbers.
fn parse_size(value: &str) -> Result<(u32, u32), AppError> {
  let size_error = || bad_value(SIZE_FLAG, value, SIZE_EXPECTED);
  let (w, h) = value.split_once('x').ok_or_else(size_error)?;
  let width = w.parse::<u32>().map_err(|_| size_error())?;
  let height = h.parse::<u32>().map_err(|_| size_error())?;
  if width == 0 || height == 0 {
    return Err(size_error());
  }
  Ok((width, height))
}

/// A whole number of `things` from zero up, as a `u32`.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not such a number.
fn parse_amount(
  flag: &str,
  value: &str,
  things: &str,
) -> Result<u32, AppError> {
  value.parse::<u32>().map_err(|_| {
    bad_value(flag, value, &format!("a whole number of {things}"))
  })
}

/// A whole number of `things` of 1 or more, as a `u32`.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not such a number.
fn parse_positive(
  flag: &str,
  value: &str,
  things: &str,
) -> Result<u32, AppError> {
  value.parse::<u32>().ok().filter(|n| *n > 0).ok_or_else(|| {
    bad_value(flag, value, &format!("a whole number of {things}, 1 up"))
  })
}

/// A render distance in chunks, within the range of the game's setting.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not a whole number in the range.
fn parse_distance(value: &str) -> Result<u32, AppError> {
  let range = MIN_RENDER_DISTANCE..=MAX_RENDER_DISTANCE;
  value
    .parse::<u32>()
    .ok()
    .filter(|chunks| range.contains(chunks))
    .ok_or_else(|| {
      let expected = format!(
        "a whole number of chunks from {MIN_RENDER_DISTANCE} to \
         {MAX_RENDER_DISTANCE}"
      );
      bad_value(DISTANCE_FLAG, value, &expected)
    })
}

/// The weather of a frame bench, by its name (R710).
///
/// # Errors
///
/// `AppError::BadValue` when `value` is no name of one.
fn parse_weather(value: &str) -> Result<BenchWeather, AppError> {
  BenchWeather::from_name(value).ok_or_else(|| {
    let names = BenchWeather::ALL.map(BenchWeather::name).join(", ");
    bad_value(WEATHER_FLAG, value, &format!("one of {names}"))
  })
}

/// The height of an eye in the world, in blocks (R710).
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not a finite number.
fn parse_height(value: &str) -> Result<f64, AppError> {
  value
    .parse::<f64>()
    .ok()
    .filter(|y| y.is_finite())
    .ok_or_else(|| bad_value(HEIGHT_FLAG, value, "a height in blocks"))
}

/// A field of view in degrees, within the range of the game's setting
/// (R710).
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not a number in the range.
fn parse_fov(value: &str) -> Result<f32, AppError> {
  value
    .parse::<f32>()
    .ok()
    .filter(|degrees| (MIN_FOV..=MAX_FOV).contains(degrees))
    .ok_or_else(|| {
      let expected = format!("degrees from {MIN_FOV} to {MAX_FOV}");
      bad_value(FOV_FLAG, value, &expected)
    })
}

/// A bench chunk count, which must be at least 1.
///
/// # Errors
///
/// `AppError::BadValue` when `value` is not a whole number of 1 or more.
fn parse_chunks(value: &str) -> Result<i32, AppError> {
  value.parse::<i32>().ok().filter(|n| *n > 0).ok_or_else(|| {
    bad_value(GEN_BENCH_FLAG, value, "a whole number of chunks, 1 up")
  })
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;

  /// Parses `args` as if they followed the program name.
  fn mode_of_args(args: &[&str]) -> Result<CliMode, AppError> {
    let owned: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    Cli::parse(owned).map(Cli::into_mode)
  }

  /// The window mode with the switches `no_audio` and `cpu_present`.
  fn window(no_audio: bool, cpu_present: bool) -> CliMode {
    CliMode::Window {
      no_audio,
      cpu_present,
    }
  }

  #[test]
  fn no_arguments_open_the_window() {
    let mode = mode_of_args(&[]).expect("no arguments parse");
    assert_eq!(mode, window(false, false));
  }

  #[test]
  fn help_flag_selects_the_usage_text() {
    let mode = mode_of_args(&["--help"]).expect("help parses");
    assert_eq!(mode, CliMode::Help);
  }

  #[test]
  fn headless_takes_world_seed_and_ticks() {
    let mode = mode_of_args(&[
      "--headless",
      "--world",
      "saves/w1",
      "--seed",
      "7",
      "--ticks",
      "2400",
    ])
    .expect("headless parses");
    assert_eq!(
      mode,
      CliMode::Headless {
        world: PathBuf::from("saves/w1"),
        seed: Some("7".to_string()),
        ticks: 2400,
      }
    );
  }

  #[test]
  fn headless_without_ticks_is_a_missing_flag() {
    let result = mode_of_args(&["--headless", "--world", "w"]);
    assert!(matches!(result, Err(AppError::MissingFlag { .. })));
  }

  #[test]
  fn screenshot_takes_size_and_time() {
    let mode = mode_of_args(&[
      "--screenshot",
      "shot.png",
      "--size",
      "640x360",
      "--time",
      "6000",
    ])
    .expect("screenshot parses");
    assert_eq!(
      mode,
      CliMode::Screenshot {
        path: PathBuf::from("shot.png"),
        seed: None,
        size: Some((640, 360)),
        time: Some(6000),
        gpu: false,
        resource_packs: None,
      }
    );
  }

  #[test]
  fn zero_size_side_is_a_bad_value() {
    let result = mode_of_args(&["--screenshot", "a.png", "--size", "0x3"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn world_flag_without_a_mode_is_an_error() {
    let result = mode_of_args(&["--world", "w"]);
    assert!(matches!(result, Err(AppError::NeedsMode { .. })));
  }

  #[test]
  fn size_does_not_belong_to_headless() {
    let result = mode_of_args(&[
      "--headless",
      "--world",
      "w",
      "--ticks",
      "1",
      "--size",
      "2x2",
    ]);
    assert!(matches!(result, Err(AppError::FlagNotAllowed { .. })));
  }

  #[test]
  fn frame_bench_takes_its_flags() {
    let mode = mode_of_args(&[
      "--frame-bench",
      "120",
      "--size",
      "1280x720",
      "--distance",
      "6",
      "--mobs",
      "80",
      "--shot",
      "last.png",
    ])
    .expect("the frame bench parses");
    let expected = FrameBenchOptions {
      frames: 120,
      seed: None,
      size: Some((1280, 720)),
      render_scale: None,
      time: None,
      distance: Some(6),
      mobs: 80,
      cpu: false,
      gatehouse: false,
      sail: None,
      aether: false,
      weather: None,
      height: None,
      fov: None,
      shot: Some(PathBuf::from("last.png")),
      resource_packs: None,
    };
    assert_eq!(mode, CliMode::FrameBench(expected));
  }

  #[test]
  fn r542_frame_bench_goes_to_the_gatehouse_when_asked() {
    let mode = mode_of_args(&["--frame-bench", "1", "--gatehouse"])
      .expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => assert!(options.gatehouse),
      other => panic!("not a frame bench: {other:?}"),
    }
    let plain = mode_of_args(&["--frame-bench", "1"]).expect("parses");
    match plain {
      CliMode::FrameBench(options) => assert!(!options.gatehouse),
      other => panic!("not a frame bench: {other:?}"),
    }
  }

  #[test]
  fn r605_frame_bench_goes_aboard_a_ship_so_many_ticks_on_her_way() {
    let mode = mode_of_args(&["--frame-bench", "1", "--sail", "2000"])
      .expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => {
        assert_eq!(options.sail, Some(2_000));
        assert!(!options.gatehouse);
      }
      other => panic!("not a frame bench: {other:?}"),
    }
    let bad = mode_of_args(&["--frame-bench", "1", "--sail", "far"]);
    assert!(matches!(bad, Err(AppError::BadValue { .. })));
    let both = ["--frame-bench", "1", "--sail", "0", "--gatehouse"];
    let both = mode_of_args(&both);
    assert!(matches!(both, Err(AppError::ConflictingModes { .. })));
  }

  #[test]
  fn r617_frame_bench_goes_to_the_pier_of_the_dream_when_asked() {
    let mode = mode_of_args(&["--frame-bench", "300", "--bench-aether"])
      .expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => {
        assert!(options.aether);
        assert!(!options.gatehouse && options.sail.is_none());
      }
      other => panic!("not a frame bench: {other:?}"),
    }
    // A run has one place, so no other one goes with it.
    let others: [&[&str]; 2] = [&["--gatehouse"], &["--sail", "0"]];
    for other in others {
      let mut args = vec!["--frame-bench", "1", "--bench-aether"];
      args.extend_from_slice(other);
      let both = mode_of_args(&args);
      assert!(matches!(both, Err(AppError::ConflictingModes { .. })));
    }
    // It is a switch of the frame bench and no mode.
    let alone = mode_of_args(&["--bench-aether"]);
    assert!(matches!(alone, Err(AppError::NeedsMode { .. })));
    assert!(USAGE.contains("--bench-aether"));
  }

  #[test]
  fn r710_frame_bench_takes_a_weather_a_height_and_a_field_of_view() {
    let mode = mode_of_args(&[
      "--frame-bench",
      "300",
      "--time",
      "12300",
      "--weather",
      "showers",
      "--height",
      "240",
      "--fov",
      "109.6",
    ])
    .expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => {
        assert_eq!(options.weather, Some(BenchWeather::Showers));
        assert_eq!(options.height, Some(240.0));
        assert_eq!(options.fov, Some(109.6));
        assert_eq!(options.time, Some(12_300));
      }
      other => panic!("not a frame bench: {other:?}"),
    }
    for (flag, value) in [
      ("--weather", "clear"),
      ("--height", "high"),
      ("--height", "inf"),
      ("--fov", "120"),
      ("--fov", "wide"),
    ] {
      let bad = mode_of_args(&["--frame-bench", "1", flag, value]);
      let refused = matches!(bad, Err(AppError::BadValue { .. }));
      assert!(refused, "{flag} {value} was accepted");
    }
    // The eye hangs over the spawn, so no other place goes with it.
    let both = ["--frame-bench", "1", "--height", "75", "--gatehouse"];
    let both = mode_of_args(&both);
    assert!(matches!(both, Err(AppError::ConflictingModes { .. })));
    for flag in ["--weather", "--height", "--fov"] {
      assert!(USAGE.contains(flag), "the usage text names {flag}");
    }
  }

  #[test]
  fn frame_bench_draws_on_the_cpu_when_asked() {
    let mode = mode_of_args(&["--frame-bench", "1", "--cpu"])
      .expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => assert!(options.cpu),
      other => panic!("not a frame bench: {other:?}"),
    }
  }

  #[test]
  fn frame_bench_keeps_the_distance_inside_the_range_of_the_game() {
    for bad in ["0", "1", "33", "100", "six"] {
      let result =
        mode_of_args(&["--frame-bench", "3", "--distance", bad]);
      assert!(
        matches!(result, Err(AppError::BadValue { .. })),
        "--distance {bad} was accepted"
      );
    }
    for good in ["2", "6", "32"] {
      mode_of_args(&["--frame-bench", "3", "--distance", good])
        .expect("a distance of the game's range parses");
    }
  }

  #[test]
  fn frame_bench_needs_at_least_one_frame() {
    let result = mode_of_args(&["--frame-bench", "0"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn frame_bench_has_no_mobs_unless_asked() {
    let mode =
      mode_of_args(&["--frame-bench", "3"]).expect("the bench parses");
    match mode {
      CliMode::FrameBench(options) => assert_eq!(options.mobs, 0),
      other => panic!("not a frame bench: {other:?}"),
    }
  }

  #[test]
  fn r706_frame_bench_draws_the_world_at_the_render_scale_asked_for() {
    let sharp = [
      "--frame-bench",
      "300",
      "--size",
      "3840x2160",
      "--render-scale",
      "1",
    ];
    match mode_of_args(&sharp).expect("the bench parses") {
      CliMode::FrameBench(options) => {
        assert_eq!(options.render_scale, Some(1));
        assert_eq!(options.size, Some((3840, 2160)));
      }
      other => panic!("not a frame bench: {other:?}"),
    }
    for bad in ["0", "half", "-1"] {
      let result =
        mode_of_args(&["--frame-bench", "3", "--render-scale", bad]);
      assert!(
        matches!(result, Err(AppError::BadValue { .. })),
        "--render-scale {bad} was accepted"
      );
    }
    let other = ["--screenshot", "a.png", "--render-scale", "1"];
    let other = mode_of_args(&other);
    assert!(matches!(other, Err(AppError::FlagNotAllowed { .. })));
    assert!(USAGE.contains("[--render-scale <n>]"));
  }

  #[test]
  fn mobs_do_not_belong_to_a_screenshot() {
    let result =
      mode_of_args(&["--screenshot", "a.png", "--mobs", "3"]);
    assert!(matches!(result, Err(AppError::FlagNotAllowed { .. })));
  }

  #[test]
  fn unknown_flag_is_named() {
    let result = mode_of_args(&["--nope"]);
    match result {
      Err(AppError::UnknownFlag { flag }) => assert_eq!(flag, "--nope"),
      other => panic!("expected UnknownFlag, got {other:?}"),
    }
  }

  #[test]
  fn value_flag_followed_by_a_flag_has_no_value() {
    let result = mode_of_args(&["--seed", "--ticks"]);
    assert!(matches!(result, Err(AppError::MissingValue { .. })));
  }

  #[test]
  fn repeated_flag_is_an_error() {
    let result = mode_of_args(&["--gen-bench", "2", "--gen-bench", "3"]);
    assert!(matches!(result, Err(AppError::RepeatedFlag { .. })));
  }

  #[test]
  fn two_mode_flags_conflict() {
    let result = mode_of_args(&["--gen-bench", "4", "--headless"]);
    assert!(matches!(result, Err(AppError::ConflictingModes { .. })));
  }

  #[test]
  fn zero_bench_chunks_is_a_bad_value() {
    let result = mode_of_args(&["--gen-bench", "0"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn negative_seed_is_passed_through() {
    let mode = mode_of_args(&["--gen-bench", "2", "--seed", "-5"])
      .expect("bench parses");
    assert_eq!(
      mode,
      CliMode::GenBench {
        chunks: 2,
        seed: Some("-5".to_string()),
      }
    );
  }

  #[test]
  fn stray_word_is_an_unexpected_argument() {
    let result = mode_of_args(&["stray"]);
    assert!(matches!(result, Err(AppError::UnexpectedArgument { .. })));
  }

  #[test]
  fn value_flag_at_the_end_has_no_value() {
    let result = mode_of_args(&["--gen-bench"]);
    assert!(matches!(result, Err(AppError::MissingValue { .. })));
  }

  #[test]
  fn blank_seed_is_a_bad_value() {
    let result = mode_of_args(&["--gen-bench", "2", "--seed", " "]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn blank_world_path_is_a_bad_value() {
    let result =
      mode_of_args(&["--headless", "--world", " ", "--ticks", "1"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn ticks_that_are_not_a_number_are_a_bad_value() {
    let result =
      mode_of_args(&["--headless", "--world", "w", "--ticks", "x"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn size_without_a_separator_is_a_bad_value() {
    let result = mode_of_args(&["--screenshot", "a.png", "--size", "640"]);
    assert!(matches!(result, Err(AppError::BadValue { .. })));
  }

  #[test]
  fn screenshot_without_options_leaves_them_unset() {
    let mode = mode_of_args(&["--screenshot", "a.png"])
      .expect("bare screenshot parses");
    assert_eq!(
      mode,
      CliMode::Screenshot {
        path: PathBuf::from("a.png"),
        seed: None,
        size: None,
        time: None,
        gpu: false,
        resource_packs: None,
      }
    );
  }

  #[test]
  fn resource_packs_name_a_stack_for_a_screenshot() {
    let mode = mode_of_args(&[
      "--screenshot",
      "a.png",
      "--resource-pack",
      "tmp/Faithful 32x - 26.3;tmp/chill-pack",
    ])
    .expect("the pack flag parses");
    assert_eq!(
      mode,
      CliMode::Screenshot {
        path: PathBuf::from("a.png"),
        seed: None,
        size: None,
        time: None,
        gpu: false,
        resource_packs: Some(vec![
          PathBuf::from("tmp/Faithful 32x - 26.3"),
          PathBuf::from("tmp/chill-pack"),
        ]),
      }
    );
  }

  #[test]
  fn an_empty_resource_pack_value_is_no_packs() {
    let mode =
      mode_of_args(&["--screenshot", "a.png", "--resource-pack", ""])
        .expect("an empty pack flag parses");
    match mode {
      CliMode::Screenshot {
        resource_packs: Some(packs),
        ..
      } => assert!(packs.is_empty()),
      other => panic!("expected a screenshot with no packs: {other:?}"),
    }
  }

  #[test]
  fn resource_pack_is_not_allowed_in_headless_mode() {
    let result = mode_of_args(&[
      "--headless",
      "--world",
      "w",
      "--ticks",
      "1",
      "--resource-pack",
      "p",
    ]);
    assert!(matches!(result, Err(AppError::FlagNotAllowed { .. })));
  }

  #[test]
  fn r379_no_audio_alone_selects_the_silent_window() {
    let mode = mode_of_args(&["--no-audio"]).expect("the switch parses");
    assert_eq!(mode, window(true, false));
  }

  #[test]
  fn r379_the_window_has_sound_without_the_switch() {
    let mode = mode_of_args(&[]).expect("no arguments parse");
    assert_eq!(mode, window(false, false));
  }

  #[test]
  fn r379_no_audio_takes_no_value() {
    let result = mode_of_args(&["--no-audio", "on"]);
    assert!(matches!(result, Err(AppError::UnexpectedArgument { .. })));
  }

  #[test]
  fn r379_no_audio_given_twice_is_a_repeated_flag() {
    let result = mode_of_args(&["--no-audio", "--no-audio"]);
    assert!(matches!(result, Err(AppError::RepeatedFlag { .. })));
  }

  #[test]
  fn r379_no_audio_with_help_prints_the_usage() {
    let mode = mode_of_args(&["--no-audio", "--help"]).expect("help parses");
    assert_eq!(mode, CliMode::Help);
  }

  #[test]
  fn r379_no_audio_is_not_allowed_in_headless_mode() {
    let result = mode_of_args(&[
      "--headless",
      "--world",
      "w",
      "--ticks",
      "1",
      "--no-audio",
    ]);
    match result {
      Err(AppError::FlagNotAllowed { flag, mode }) => {
        assert_eq!(flag, "--no-audio");
        assert_eq!(mode, "--headless");
      }
      other => panic!("expected FlagNotAllowed, got {other:?}"),
    }
  }

  #[test]
  fn r379_no_audio_is_not_allowed_with_a_screenshot() {
    let result = mode_of_args(&["--screenshot", "a.png", "--no-audio"]);
    assert!(matches!(result, Err(AppError::FlagNotAllowed { .. })));
  }

  #[test]
  fn r379_no_audio_is_not_allowed_with_the_bench() {
    let result = mode_of_args(&["--gen-bench", "2", "--no-audio"]);
    assert!(matches!(result, Err(AppError::FlagNotAllowed { .. })));
  }

  #[test]
  fn r379_a_world_flag_beside_no_audio_is_named() {
    let result = mode_of_args(&["--no-audio", "--world", "w"]);
    match result {
      Err(AppError::NeedsMode { flag }) => assert_eq!(flag, "--world"),
      other => panic!("expected NeedsMode, got {other:?}"),
    }
  }

  #[test]
  fn r379_the_usage_text_names_no_audio() {
    assert!(USAGE.contains("[--no-audio]"));
  }

  #[test]
  fn stage21_the_window_shows_in_its_surface_without_the_switch() {
    let cases: [&[&str]; 2] = [&[], &["--no-audio"]];
    for args in cases {
      match mode_of_args(args).expect("the window parses") {
        CliMode::Window { cpu_present, .. } => assert!(!cpu_present),
        other => panic!("not the window: {other:?}"),
      }
    }
  }

  #[test]
  fn stage21_cpu_present_alone_selects_the_old_way_of_presenting() {
    let mode = mode_of_args(&["--cpu-present"]).expect("the switch parses");
    assert_eq!(mode, window(false, true));
  }

  #[test]
  fn stage21_cpu_present_goes_with_no_audio_in_either_order() {
    let mode = mode_of_args(&["--cpu-present", "--no-audio"])
      .expect("the switches parse");
    assert_eq!(mode, window(true, true));
    let mode = mode_of_args(&["--no-audio", "--cpu-present"])
      .expect("the switches parse");
    assert_eq!(mode, window(true, true));
  }

  #[test]
  fn stage21_cpu_present_takes_no_value() {
    let result = mode_of_args(&["--cpu-present", "on"]);
    assert!(matches!(result, Err(AppError::UnexpectedArgument { .. })));
  }

  #[test]
  fn stage21_cpu_present_given_twice_is_a_repeated_flag() {
    let result = mode_of_args(&["--cpu-present", "--cpu-present"]);
    assert!(matches!(result, Err(AppError::RepeatedFlag { .. })));
  }

  #[test]
  fn stage21_cpu_present_with_help_prints_the_usage() {
    let mode =
      mode_of_args(&["--cpu-present", "--help"]).expect("help parses");
    assert_eq!(mode, CliMode::Help);
  }

  #[test]
  fn stage21_cpu_present_belongs_to_the_window_alone() {
    let modes: [&[&str]; 4] = [
      &["--headless", "--world", "w", "--ticks", "1"],
      &["--screenshot", "a.png"],
      &["--gen-bench", "2"],
      &["--frame-bench", "3"],
    ];
    for mode in modes {
      let mut args = mode.to_vec();
      args.push("--cpu-present");
      match mode_of_args(&args) {
        Err(AppError::FlagNotAllowed { flag, mode: named }) => {
          assert_eq!(flag, "--cpu-present");
          assert_eq!(named, mode[0]);
        }
        other => panic!("expected FlagNotAllowed, got {other:?}"),
      }
    }
  }

  #[test]
  fn stage21_a_mode_flag_value_beside_cpu_present_is_named() {
    let result = mode_of_args(&["--cpu-present", "--size", "2x2"]);
    match result {
      Err(AppError::NeedsMode { flag }) => assert_eq!(flag, "--size"),
      other => panic!("expected NeedsMode, got {other:?}"),
    }
  }

  #[test]
  fn stage21_the_usage_text_names_cpu_present() {
    assert!(USAGE.contains("[--cpu-present]"));
  }
}
