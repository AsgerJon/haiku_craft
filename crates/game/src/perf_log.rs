//! PerfLog: the lag log, which shows where a run spends its time (stages
//! 10a and 10b).
//!
//! The log is the file `logs/perf-<unix seconds>.log` under the game
//! folder. A run opens one new file, at its first world open, and never
//! reuses a file. The first line is `HEADER`, and the second names the
//! GPU as `gpu: ...`. After them come a `SUMMARY` and a `COUNTS` line
//! every five seconds, and a `SLOW_TICK` line for each lagged tick, up to
//! 500 of them, after which one `SLOW_TICK_LIMIT` line ends the slow tick
//! lines. A `USE` line goes out when the use button or the eating state
//! changes, and once every 20 ticks while the button is held, at most
//! ten a second (stage 13).
//!
//! The environment variable `HAIKU_PERF` set to `off` (in any case, with
//! spaces around it ignored) opens no file. The counters still run.
//!
//! Every line goes through a `BufWriter`, which is flushed at the end of
//! each summary and of each slow tick line.

// --------------------------------------------------------------------------
// Imports
// --------------------------------------------------------------------------

use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::perf_counter::Counter;
use crate::perf_counts::Counts;
use crate::perf_interval::Interval;
use crate::perf_phase::Phase;
use crate::use_edge::UseEdge;
use crate::use_sample::UseSample;

// --------------------------------------------------------------------------
// Constants
// --------------------------------------------------------------------------

/// The environment variable that turns the lag log off when it is `off`.
pub const ENV_VAR: &str = "HAIKU_PERF";

/// The folder of lag logs, under the game folder.
const LOG_DIR: &str = "logs";

/// The start of a lag log's file name, before the unix seconds.
const FILE_PREFIX: &str = "perf-";

/// The end of a lag log's file name.
const FILE_SUFFIX: &str = ".log";

/// The time between two `SUMMARY` lines (stage 10a).
pub const SUMMARY_INTERVAL: Duration = Duration::from_secs(5);

/// The most `SLOW_TICK` lines that one run writes (stage 10a).
pub const SLOW_TICK_LIMIT: u32 = 500;

/// The shortest time of a phase that a `SLOW_TICK` line lists (stage 10a).
const SLOW_PHASE_MIN: Duration = Duration::from_micros(100);

/// The counters that the `COUNTS` line writes after its world sizes, in
/// the order it writes them (stages 10a and 10b, and the decorated and
/// finished chunks of lag stage 24).
const COUNT_LINE_COUNTERS: [Counter; 7] = [
  Counter::ChunksLoaded,
  Counter::ChunksDecorated,
  Counter::ChunksFinished,
  Counter::ChunksUnloaded,
  Counter::ChunksSaved,
  Counter::MobsSpawned,
  Counter::MeshBuilds,
];

/// The GPU text of a header when the world is drawn on the CPU (stage
/// 10b).
const GPU_UNKNOWN: &str = "unknown";

// --------------------------------------------------------------------------
// Types
// --------------------------------------------------------------------------

/// The writer of one run's lag log (stage 10a).
#[derive(Debug)]
pub struct PerfLog {
  /// The path of the file.
  path: PathBuf,
  /// The build label that the header writes.
  build: String,
  /// The buffered file.
  writer: BufWriter<File>,
  /// The `SLOW_TICK` lines written so far.
  slow_ticks: u32,
  /// Whether the `SLOW_TICK_LIMIT` line was written.
  limit_noted: bool,
}

// --------------------------------------------------------------------------
// Implementation
// --------------------------------------------------------------------------

impl PerfLog {
  /// Whether the value of `ENV_VAR` allows a lag log: every value except
  /// `off` does, and an unset variable (`None`) does.
  pub fn env_allows(value: Option<&str>) -> bool {
    match value {
      Some(text) => !text.trim().eq_ignore_ascii_case("off"),
      None => true,
    }
  }

  /// Creates the folder `logs` under `game_dir` and a new file in it,
  /// named `perf-<unix seconds>.log`. When that name is taken, the next
  /// second is tried, so a file is never reused.
  ///
  /// # Errors
  ///
  /// `io::Error` when the folder or the file cannot be created, or when
  /// the clock is before 1970.
  pub fn open(game_dir: &Path, build: &str) -> io::Result<PerfLog> {
    let dir = game_dir.join(LOG_DIR);
    fs::create_dir_all(&dir)?;
    let mut secs = unix_secs()?;
    loop {
      let name = format!("{FILE_PREFIX}{secs}{FILE_SUFFIX}");
      let path = dir.join(name);
      let opened =
        OpenOptions::new().write(true).create_new(true).open(&path);
      match opened {
        Ok(file) => {
          return Ok(PerfLog {
            path,
            build: build.to_owned(),
            writer: BufWriter::new(file),
            slow_ticks: 0,
            limit_noted: false,
          });
        }
        Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
          secs += 1;
        }
        Err(err) => return Err(err),
      }
    }
  }

  /// The path of the file this log writes.
  pub fn path(&self) -> &Path {
    &self.path
  }

  /// Writes the header: the `HEADER` line with the build, the unix time,
  /// the operating system, the logical CPU count, the distances, the
  /// difficulty, and the chunk section meshes held (stage 13), then the
  /// `gpu:` line (stage 10b).
  ///
  /// `gpu` is the adapter name and backend, or `None` when no GPU is in
  /// use, which the line reads as `unknown`. The header names no world,
  /// no player, and no path.
  ///
  /// The CPU count reads `unknown` with the reason when the system does
  /// not report it.
  ///
  /// # Errors
  ///
  /// `io::Error` when the write or the flush fails, or the clock is before
  /// 1970.
  pub fn write_header(
    &mut self,
    render_distance: u32,
    simulation_distance: u32,
    difficulty: &str,
    gpu: Option<&str>,
    meshes_held: u32,
  ) -> io::Result<()> {
    let unix = unix_secs()?;
    let text = header_text(
      &self.build,
      unix,
      &cpu_count(),
      (render_distance, simulation_distance),
      difficulty,
      gpu,
      meshes_held,
    );
    writeln!(self.writer, "{text}")?;
    self.writer.flush()
  }

  /// Writes one `SUMMARY` line and one `COUNTS` line for the span
  /// `interval`, at `at_secs` seconds into the run.
  ///
  /// The `SUMMARY` line holds the ticks, the tick average and maximum,
  /// the frames and their frame rates, the lagged and dropped ticks, the
  /// draw calls, the sections drawn and culled (totals over the span,
  /// stage 13), the slowest phase, and every phase by total time with its
  /// average and maximum, all in milliseconds. A value with no samples
  /// reads `n/a`.
  ///
  /// # Errors
  ///
  /// `io::Error` when a write or the flush fails.
  pub fn write_summary(
    &mut self,
    at_secs: f64,
    interval: &Interval,
    counts: &Counts,
  ) -> io::Result<()> {
    let ticks = interval.counter(Counter::Ticks);
    let frames = interval.counter(Counter::Frames);
    let tick_avg = average_ms(
      interval.total(Phase::TickTotal),
      interval.count(Phase::TickTotal),
    );
    let tick_max = ms(interval.longest(Phase::TickTotal));
    let gap_secs = interval.frame_gap_total().as_secs_f64();
    let fps_avg = if frames > 0 && gap_secs > 0.0 {
      Some(frames as f64 / gap_secs)
    } else {
      None
    };
    let gap_max_secs = interval.frame_gap_max().as_secs_f64();
    let fps_min = if gap_max_secs > 0.0 {
      Some(1.0 / gap_max_secs)
    } else {
      None
    };
    let slowest = Phase::ALL
      .iter()
      .copied()
      .filter(|p| is_leaf(*p))
      .max_by_key(|p| interval.total(*p))
      .filter(|p| !interval.total(*p).is_zero())
      .map_or("none", |p| p.name());
    let mut order = Phase::ALL.to_vec();
    order.sort_by_key(|p| std::cmp::Reverse(interval.total(*p)));
    let mut phases = Vec::with_capacity(order.len());
    for phase in order {
      let avg = average_ms(interval.total(phase), interval.count(phase));
      phases.push(format!(
        "{}:avg={},max={}",
        phase.name(),
        number(avg, 3),
        number(Some(ms(interval.longest(phase))), 3),
      ));
    }
    writeln!(
      self.writer,
      "SUMMARY t={at_secs:.1} ticks={ticks} \
       tick_avg_ms={} tick_max_ms={} \
       frames={frames} fps_avg={} fps_min={} \
       lagged={} dropped={} draws={} sections={} culled={} \
       slowest={slowest} phases={}",
      number(tick_avg, 3),
      number(Some(tick_max), 3),
      number(fps_avg, 1),
      number(fps_min, 1),
      interval.counter(Counter::LaggedTicks),
      interval.counter(Counter::DroppedTicks),
      interval.counter(Counter::RenderDraws),
      interval.counter(Counter::SectionsDrawn),
      interval.counter(Counter::SectionsCulled),
      phases.join(" "),
    )?;
    let counters: Vec<String> = COUNT_LINE_COUNTERS
      .iter()
      .map(|c| format!("{}={}", c.name(), interval.counter(*c)))
      .collect();
    writeln!(
      self.writer,
      "COUNTS t={at_secs:.1} loaded={} full={} ticking={} \
       live={} entities={} mobs={} hostile={} items={} \
       arrows={} dirty={} {}",
      counts.loaded,
      counts.full,
      counts.ticking,
      counts.live,
      counts.entities,
      counts.mobs,
      counts.hostile,
      counts.items,
      counts.arrows,
      counts.dirty,
      counters.join(" "),
    )?;
    self.writer.flush()
  }

  /// Writes one `USE` line for the use button and the eating state, at
  /// `at_secs` seconds into the run, with the `edge` that made it due
  /// (stage 13).
  ///
  /// # Errors
  ///
  /// `io::Error` when a write or the flush fails.
  pub fn write_use(
    &mut self,
    at_secs: f64,
    edge: UseEdge,
    sample: &UseSample,
  ) -> io::Result<()> {
    writeln!(self.writer, "{}", use_text(at_secs, edge, sample))?;
    self.writer.flush()
  }

  /// Writes one `SLOW_TICK` line for a lagged tick: its number, its
  /// whole time in milliseconds, and each phase longer than 0.1 ms.
  ///
  /// After `SLOW_TICK_LIMIT` such lines, the next call writes one
  /// `SLOW_TICK_LIMIT` line, and later calls write nothing.
  ///
  /// # Errors
  ///
  /// `io::Error` when a write or the flush fails.
  pub fn write_slow_tick(
    &mut self,
    at_secs: f64,
    tick: u64,
    total_ms: f64,
    breakdown: &[(Phase, Duration)],
  ) -> io::Result<()> {
    if self.slow_ticks < SLOW_TICK_LIMIT {
      self.slow_ticks += 1;
      let mut parts = vec![format!(
        "SLOW_TICK t={at_secs:.1} tick={tick} total_ms={total_ms:.3}"
      )];
      for (phase, elapsed) in breakdown.iter() {
        if *elapsed > SLOW_PHASE_MIN {
          parts.push(format!("{}={:.3}", phase.name(), ms(*elapsed)));
        }
      }
      writeln!(self.writer, "{}", parts.join(" "))?;
    } else if !self.limit_noted {
      self.limit_noted = true;
      writeln!(
        self.writer,
        "SLOW_TICK_LIMIT t={at_secs:.1} limit={SLOW_TICK_LIMIT} \
         no more SLOW_TICK lines follow"
      )?;
    }
    self.writer.flush()
  }
}

/// The text of the header: the `HEADER` line and the `gpu:` line, with no
/// newline after the last line (stage 10b). The operating system is the
/// compile target, and every other value is an argument, so the text can
/// be checked without a file. `distances` is the render distance and the
/// simulation distance, in that order.
fn header_text(
  build: &str,
  unix: u64,
  cpus: &str,
  distances: (u32, u32),
  difficulty: &str,
  gpu: Option<&str>,
  meshes_held: u32,
) -> String {
  let label = gpu.unwrap_or(GPU_UNKNOWN);
  let (render_distance, simulation_distance) = distances;
  format!(
    "HEADER build={build} unix={unix} os={} cpus={cpus} \
     render_distance={render_distance} \
     simulation_distance={simulation_distance} \
     difficulty={difficulty} meshes_held={meshes_held}\ngpu: {label}",
    std::env::consts::OS,
  )
}

/// The text of a `USE` line: the time, the edge, the use button, the
/// open screens, the item use, the main hand, the hunger, and the meal
/// (stage 13). `using` reads `none`, or the kind of the item use and its
/// ticks, as in `Eat:12`.
fn use_text(at_secs: f64, edge: UseEdge, sample: &UseSample) -> String {
  let using = match sample.using {
    Some(kind) => format!("{kind:?}:{}", sample.using_ticks),
    None => "none".to_owned(),
  };
  format!(
    "USE t={at_secs:.1} edge={} held_use={} pressed_use={} \
     open_screens={} using={using} hand={} food_level={} \
     eat_able={} eat_ticks={}",
    edge.name(),
    sample.held_use,
    sample.pressed_use,
    sample.open_screens,
    sample.hand,
    sample.food_level,
    sample.eat_able,
    sample.eat_ticks,
  )
}

/// Whether `phase` is a part that takes time of its own, which is every
/// phase but the two totals.
fn is_leaf(phase: Phase) -> bool {
  !matches!(phase, Phase::TickTotal | Phase::FrameTotal)
}

/// `elapsed` in milliseconds.
fn ms(elapsed: Duration) -> f64 {
  elapsed.as_secs_f64() * 1000.0
}

/// The mean of `total` over `count` times, in milliseconds, or `None`
/// when nothing was recorded.
fn average_ms(total: Duration, count: u64) -> Option<f64> {
  if count == 0 {
    return None;
  }
  Some(ms(total) / count as f64)
}

/// `value` with `decimals` places, or `n/a` when it is not defined.
fn number(value: Option<f64>, decimals: usize) -> String {
  match value {
    Some(v) => format!("{v:.decimals$}"),
    None => "n/a".to_owned(),
  }
}

/// The unix time in whole seconds.
///
/// # Errors
///
/// `io::Error` when the clock is before 1970.
fn unix_secs() -> io::Result<u64> {
  let since = SystemTime::now().duration_since(UNIX_EPOCH);
  let since = since.map_err(|err| {
    io::Error::other(format!("the clock is before 1970: {err}"))
  })?;
  Ok(since.as_secs())
}

/// The logical CPU count, or `unknown` with the reason it is not known.
fn cpu_count() -> String {
  match std::thread::available_parallelism() {
    Ok(n) => n.get().to_string(),
    Err(err) => format!("unknown ({err})"),
  }
}

// --------------------------------------------------------------------------
// Tests
// --------------------------------------------------------------------------

#[cfg(test)]
mod tests {
  use super::*;
  use crate::perf_counters::PerfCounters;
  use haiku_content::ItemUse;

  /// A new folder for a test log, emptied first.
  fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir()
      .join(format!("haiku_perf_{tag}_{}", std::process::id()));
    if dir.exists() {
      fs::remove_dir_all(&dir).expect("the old scratch dir goes");
    }
    fs::create_dir_all(&dir).expect("scratch dir");
    dir
  }

  /// A span with one tick of 12 ms, 4 ms of it in the entity tick, and
  /// 3 frames.
  fn sample_interval() -> Interval {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::EntityTick, Duration::from_millis(4));
    perf.end_tick(Duration::from_millis(12));
    perf.add(Counter::Frames, 3);
    perf.add(Counter::Ticks, 1);
    perf.note_frame_gap(Duration::from_millis(16));
    perf.take_interval()
  }

  /// The lines of the log at `path`.
  fn lines_of(path: &Path) -> Vec<String> {
    let text = fs::read_to_string(path).expect("the log reads");
    text.lines().map(str::to_owned).collect()
  }

  #[test]
  fn open_creates_the_logs_folder_and_a_numbered_file() {
    let dir = scratch("open");
    let log = PerfLog::open(&dir, "test-build").expect("the log opens");
    assert_eq!(log.path().parent(), Some(dir.join("logs").as_path()));
    let name = log
      .path()
      .file_name()
      .and_then(|n| n.to_str())
      .expect("the file has a name");
    let digits = name
      .strip_prefix("perf-")
      .and_then(|rest| rest.strip_suffix(".log"))
      .expect("the name is perf-<digits>.log");
    assert!(!digits.is_empty());
    assert!(digits.bytes().all(|b| b.is_ascii_digit()), "{name}");
  }

  #[test]
  fn a_summary_line_is_followed_by_a_counts_line() {
    let dir = scratch("summary");
    let mut log = PerfLog::open(&dir, "test-build").expect("opens");
    log
      .write_header(12, 12, "Normal", None, 0)
      .expect("header writes");
    let counts = Counts::default();
    log
      .write_summary(5.0, &sample_interval(), &counts)
      .expect("summary writes");
    let lines = lines_of(log.path());
    assert!(lines[0].starts_with("HEADER "), "{}", lines[0]);
    let at = lines
      .iter()
      .position(|l| l.starts_with("SUMMARY "))
      .expect("a SUMMARY line");
    let summary = &lines[at];
    assert!(summary.contains(" t=5.0 "), "{summary}");
    assert!(summary.contains(" ticks=1 "), "{summary}");
    // The 8 ms of the tick that no phase covers is `Other`, which is more
    // than the 4 ms entity tick, so `Other` is the slowest phase.
    assert!(summary.contains(" slowest=Other "), "{summary}");
    assert!(summary.contains(" Other:avg=8.000,max=8.000"), "{summary}");
    assert!(summary.contains(" EntityTick:avg=4.000,max=4.000"));
    assert!(lines[at + 1].starts_with("COUNTS "), "{}", lines[at + 1]);
    assert!(lines[at + 1].ends_with(" mesh_builds=0"), "{}", lines[at + 1]);
  }

  #[test]
  fn the_counts_line_writes_the_decorated_and_finished_chunks() {
    let mut perf = PerfCounters::new();
    perf.add(Counter::ChunksLoaded, 9);
    perf.add(Counter::ChunksDecorated, 2);
    perf.add(Counter::ChunksFinished, 1);
    perf.add(Counter::ChunksUnloaded, 4);
    let interval = perf.take_interval();
    let dir = scratch("chunk_counts");
    let mut log = PerfLog::open(&dir, "test-build").expect("opens");
    log
      .write_summary(5.0, &interval, &Counts::default())
      .expect("summary writes");
    let lines = lines_of(log.path());
    let counts = lines
      .iter()
      .find(|l| l.starts_with("COUNTS "))
      .expect("a COUNTS line");
    let want = " chunks_loaded=9 chunks_decorated=2 chunks_finished=1 \
                chunks_unloaded=4 chunks_saved=0 ";
    assert!(counts.contains(want), "{counts}");
  }

  #[test]
  fn a_slow_tick_line_lists_the_chunk_steps_beside_chunk_load() {
    let mut perf = PerfCounters::new();
    perf.begin_tick();
    perf.record(Phase::ChunkLoad, Duration::from_millis(70));
    perf.record(Phase::ChunkDecorate, Duration::from_millis(40));
    perf.record(Phase::ChunkFinish, Duration::from_millis(25));
    perf.end_tick(Duration::from_millis(80));
    let dir = scratch("chunk_steps");
    let mut log = PerfLog::open(&dir, "test-build").expect("opens");
    log
      .write_slow_tick(1.0, 7, 80.0, &perf.last_breakdown())
      .expect("slow tick writes");
    let lines = lines_of(log.path());
    let slow = lines
      .iter()
      .find(|l| l.starts_with("SLOW_TICK "))
      .expect("a SLOW_TICK line");
    assert!(slow.contains(" ChunkLoad=70.000 "), "{slow}");
    assert!(slow.contains(" ChunkDecorate=40.000 "), "{slow}");
    assert!(slow.contains(" ChunkFinish=25.000 "), "{slow}");
    // The steps are inside `ChunkLoad`, so `Other` is 80 less 70.
    assert!(slow.ends_with(" Other=10.000"), "{slow}");
    assert!(!slow.contains("ChunkPoll"), "{slow}");
  }

  #[test]
  fn the_header_names_no_world_and_no_path() {
    let text = header_text(
      "26.3",
      1_700_000_000,
      "8",
      (12, 8),
      "Normal",
      Some("Test GPU (Vulkan)"),
      0,
    );
    assert!(!text.contains("world"), "{text}");
    assert!(!text.contains('/'), "{text}");
    assert!(!text.contains('\\'), "{text}");
    assert_eq!(text.lines().count(), 2, "{text}");
  }

  #[test]
  fn the_header_has_the_build_clock_distances_and_meshes() {
    let text = header_text("26.3", 42, "8", (12, 8), "Hard", None, 5);
    let first = text.lines().next().expect("a HEADER line");
    assert!(first.starts_with("HEADER build=26.3 unix=42 os="), "{first}");
    assert!(first.contains(" cpus=8 render_distance=12 "), "{first}");
    assert!(first.contains(" simulation_distance=8 "), "{first}");
    assert!(first.ends_with(" difficulty=Hard meshes_held=5"), "{first}");
  }

  #[test]
  fn the_gpu_line_names_the_adapter_or_says_unknown() {
    let known = header_text(
      "26.3",
      1,
      "8",
      (12, 8),
      "Easy",
      Some("GPU A (X)"),
      0,
    );
    assert_eq!(known.lines().last(), Some("gpu: GPU A (X)"));
    let unknown = header_text("26.3", 1, "8", (12, 8), "Easy", None, 0);
    assert_eq!(unknown.lines().last(), Some("gpu: unknown"));
  }

  #[test]
  fn the_summary_writes_the_render_counts() {
    let mut perf = PerfCounters::new();
    perf.add(Counter::RenderDraws, 40);
    perf.add(Counter::SectionsDrawn, 7);
    perf.add(Counter::SectionsCulled, 5);
    let interval = perf.take_interval();
    let dir = scratch("render_counts");
    let mut log = PerfLog::open(&dir, "test-build").expect("opens");
    log
      .write_summary(5.0, &interval, &Counts::default())
      .expect("summary writes");
    let lines = lines_of(log.path());
    let summary = lines
      .iter()
      .find(|l| l.starts_with("SUMMARY "))
      .expect("a SUMMARY line");
    assert!(summary.contains(" draws=40 sections=7 culled=5 "), "{summary}");
  }

  /// A sample of a held food in hand, at hunger `level`, with no meal
  /// under way.
  fn meal_sample(level: i32) -> UseSample {
    UseSample {
      held_use: true,
      pressed_use: false,
      open_screens: 0,
      using: None,
      using_ticks: 0,
      hand: "bread",
      food_level: level,
      eat_able: UseSample::can_start_meal(true, ItemUse::Eat, false, level),
      eat_ticks: 32,
    }
  }

  #[test]
  fn a_held_meal_line_says_the_food_can_be_eaten_below_full_hunger() {
    let line = use_text(3.0, UseEdge::Hold, &meal_sample(19));
    assert!(line.starts_with("USE t=3.0 edge=hold "), "{line}");
    assert!(line.contains(" held_use=true "), "{line}");
    assert!(line.contains(" using=none "), "{line}");
    assert!(line.contains(" hand=bread "), "{line}");
    assert!(line.contains(" eat_able=true "), "{line}");
    assert!(line.ends_with(" eat_ticks=32"), "{line}");
  }

  #[test]
  fn a_full_hunger_line_says_the_food_cannot_be_eaten() {
    let line = use_text(3.0, UseEdge::Hold, &meal_sample(20));
    assert!(line.contains(" food_level=20 eat_able=false "), "{line}");
  }

  #[test]
  fn a_meal_under_way_names_its_kind_and_ticks() {
    let mut meal = meal_sample(19);
    meal.using = Some(ItemUse::Eat);
    meal.using_ticks = 12;
    let line = use_text(1.5, UseEdge::Press, &meal);
    assert!(line.starts_with("USE t=1.5 edge=press "), "{line}");
    assert!(line.contains(" using=Eat:12 "), "{line}");
  }

  #[test]
  fn an_empty_hand_reads_an_empty_name_and_minus_one() {
    let mut empty = meal_sample(19);
    empty.hand = "";
    empty.eat_able = false;
    empty.eat_ticks = -1;
    let line = use_text(0.0, UseEdge::Release, &empty);
    assert!(line.contains(" hand= "), "{line}");
    assert!(line.ends_with(" eat_able=false eat_ticks=-1"), "{line}");
  }

  #[test]
  fn the_501st_slow_tick_is_replaced_by_the_limit_line() {
    let dir = scratch("slow");
    let mut log = PerfLog::open(&dir, "test-build").expect("opens");
    let breakdown = [(Phase::EntityTick, Duration::from_millis(40))];
    for tick in 1..=502 {
      log
        .write_slow_tick(1.0, tick, 61.0, &breakdown)
        .expect("slow tick writes");
    }
    let lines = lines_of(log.path());
    let slow = lines.iter().filter(|l| l.starts_with("SLOW_TICK ")).count();
    assert_eq!(slow, 500);
    let limit = lines
      .iter()
      .filter(|l| l.starts_with("SLOW_TICK_LIMIT "))
      .count();
    assert_eq!(limit, 1);
    assert!(!lines.iter().any(|l| l.contains("tick=501 ")));
    assert!(lines.iter().any(|l| l.contains("EntityTick=40.000")));
  }

  #[test]
  fn only_the_value_off_turns_the_log_off() {
    assert!(!PerfLog::env_allows(Some("off")));
    assert!(!PerfLog::env_allows(Some(" OFF ")));
    assert!(PerfLog::env_allows(Some("on")));
    assert!(PerfLog::env_allows(Some("")));
    assert!(PerfLog::env_allows(None));
  }
}
