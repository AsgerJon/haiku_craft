# haiku_craft

Status: implemented (wave W6). Contract: `docs/architecture.md`
sections 3.11 and 9.

## Purpose

The `haiku_craft` binary: the winit 0.30 window and event loop, the
showing of each frame in the window, mapping of winit keys and buttons
to `haiku_game::Key`, the frame loop, command-line parsing, painting of
game `UiFrame`s with the render `GuiPainter`, and the headless modes
used by the gates.

A frame goes to the window's own GPU surface: `Renderer::show` runs the
composite pass (world, screen effects, HUD and screens) at the size of
the window and presents it, with no readback and no scaling on the CPU.
The old way stays behind `--cpu-present`: the frame is read back from
the GPU and scaled into a softbuffer 0.4 surface on the CPU.

## Spec sections owned

None directly; it wires the crates that own them.

## Command line

- no arguments: windowed game, with sound on the default output device.
  The device must open at start, or the run stops with an error that
  names `--no-audio` (R379).
- `--no-audio`: windowed game with no sound output. It goes with the
  window only, and it is refused with the other modes (R379).
- `--cpu-present`: windowed game that presents its frames the old way.
  Every frame is read back from the GPU and scaled into the window on
  the CPU, through softbuffer. It is slower (the readback and the
  scaling cost several milliseconds a frame) and it is there for a
  machine on which the GPU surface does not work. It is an explicit
  choice and never a fallback: when the GPU surface cannot be started,
  or fails while the game runs, the run ends with an error that names
  the failure and this flag. It goes with the window only, alone or
  with `--no-audio`, and it is refused with the other modes.
- `--help`: prints the usage text and exits 0 (own addition, R130).
- `--headless --world <dir> [--seed <s>] --ticks <n>`
- `--screenshot <out.png> [--seed <s>] [--size WxH] [--time <t>]`
- `--gen-bench <n> [--seed <s>]`
- `--frame-bench <frames> [--seed <s>] [--size WxH] [--time <t>]
  [--distance <chunks>] [--mobs <n>] [--cpu] [--gatehouse]
  [--shot <out.png>] [--resource-pack <a;b>]`: times the parts of drawn
  frames on the GPU, and with `--gatehouse` from a view point in front
  of the nearest stronghold's Gatehouse (R542),
  with `--mobs` hostile mobs in view (R500, R506). A timed frame runs
  the steps of a frame the window shows: the composite at the size of
  the window, into an offscreen target, and a wait for the GPU in the
  place of the present. Nothing is read back, except once for the
  picture of `--shot`. `--cpu` times the CPU path as before. The report
  names the steps that ran, and a step that did not run reads zero.

## Internal outline

`Cli`, `CliMode`, `App`, `AppError`, `key_map.rs`, `ui_bridge.rs`,
`hud_bridge.rs`, `headless.rs`, `frame_bench.rs` with `BenchFrame`,
`BenchReport`, and `BenchStat`.

## Smoke gates (section 9)

- `cargo run -p haiku_craft --release -- --headless --world <tmp>
  --seed 1 --ticks 2400`, run twice (create, then reopen).
- `cargo run -p haiku_craft --release -- --screenshot <tmp>/shot.png
  --seed 1`.

## Deviations and own values

- The screenshot run draws until the spawn meshes are done, up to a
  limit of draws, and writes the last frame (R129).
- Own tunables (window size, redraw rate, screenshot limits, bench
  seed) are listed under R129. Panic text is R128.
- `--help` is not in section 9 (R130). `--simulate` is not a flag of
  the contract and is not added (R130).
- Direct dependencies follow the crate graph of section 2:
  haiku_items, haiku_mobs, and haiku_save are not among them (R131).

## Tests

Unit tests in the Tests banners of `cli.rs`, `app_error.rs`,
`headless.rs`, `key_map.rs`, `app.rs`, `ui_bridge.rs`, `hud_bridge.rs`,
`main.rs`, `texture_setup.rs`, `skin_fetch.rs`, and the three bench
files. The CLI parser and the key map have the most cases.

No test opens a window. What the window's GPU surface does (its
creation and configuration, the request for a texture, the present, a
resize, an outdated or lost surface) is checked by hand on a screen:
start, resize by dragging, minimise and restore, switch workspace, F2,
a menu, quit, and the same once with `--cpu-present`.
