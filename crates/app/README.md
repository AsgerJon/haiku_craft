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
  machine on which the GPU surface does not work. In a window over Full
  HD its world has half the pixels of the window on each side, or fewer,
  whatever `render_scale` says (R160, R706). It is an explicit
  choice and never a fallback: when the GPU surface cannot be started,
  or fails while the game runs, the run ends with an error that names
  the failure and this flag. It goes with the window only, alone or
  with `--no-audio`, and it is refused with the other modes.
- `--help`: prints the usage text and exits 0 (own addition, R130).
- `--headless --world <dir> [--seed <s>] --ticks <n>`
- `--screenshot <out.png> [--seed <s>] [--size WxH] [--time <t>]`
- `--gen-bench <n> [--seed <s>]`
- `--frame-bench <frames> [--seed <s>] [--size WxH] [--time <t>]
  [--weather <rain|showers|thunder>] [--distance <chunks>] [--fov
  <degrees>] [--mobs <n>] [--cpu] [--gatehouse | --sail <ticks> |
  --bench-aether | --height <y>] [--shot <out.png>] [--resource-pack
  <a;b>] [--render-scale <n>]`:
  times the parts of
  drawn frames on the GPU, and with `--gatehouse` from a view point in
  front of the nearest stronghold's Gatehouse (R542), with `--sail` aboard
  an End ship so many ticks on her way, where a tick comes before each
  frame and has a line of its own in the report (R605; the aim with
  `--sail 2000 --distance 32` is below 25 ms a tick), with `--bench-aether`
  on the end of the pier in the dream, over the sea of clouds (R617; the aim
  is a frame below 16.6 ms, and `HAS_HEAPS` in `render/dream_look.rs` takes
  the upper layer of clouds away), with `--height` with the eye so high
  over the spawn, `--weather` in a weather that the command of the game
  brings, and `--fov` at a field of view of so many degrees (R710,
  `docs/sky_design.md`, 8.8: the frames of the evening sky and of the
  weather are measured with them; `showers` is a word of the command only
  once the rules of the world know showers),
  with `--mobs` hostile mobs in view (R500, R506). A timed frame runs
  the steps of a frame the window shows: the composite at the size of
  the window, into an offscreen target, and a wait for the GPU in the
  place of the present. Nothing is read back, except once for the
  picture of `--shot`. `--cpu` times the CPU path as before. The report
  names the steps that ran, and a step that did not run reads zero.
  `--render-scale 1` draws the world at the full resolution of the window
  and `--render-scale 2` at half of it on each side, as `render_scale` in
  `options.txt` does; without it the bench has the default, 2 (R706). To
  see what the full resolution costs at 4K, run both with
  `--size 3840x2160 --distance 32` and compare the frame times.

## The resolution of the picture

From R706. `render_scale=1` in `options.txt` gives the world every pixel of
the window. The HUD and the screens have at most about the pixels of Full HD:
in a larger window each of theirs covers a square of 2 by 2 pixels or more,
so they keep a size that can be read. The app lays out the canvas and places
the pointer by `Renderer::gui_size`. When the card is too slow for a large
window, `render_scale=2` is the first thing to turn down: the card draws a
quarter of the pixels, and in a window over Full HD the GUI does not change.
A screenshot has the pixels of the world.

## Internal outline

`Cli`, `CliMode`, `App`, `AppError`, `key_map.rs`, `ui_bridge.rs`,
`hud_bridge.rs`, `headless.rs`, `frame_bench.rs` with `BenchFrame`,
`BenchReport`, and `BenchStat`.
From R606 `WorldPictures`, the pictures of the list of worlds, with the
thread that reads and writes them (`PictureWork`, `PictureNews`), and
`PictureClock`, which says when a world without one gets its first.
From R620 `IslandPictures`, the pictures of the islands on the screen of the
bath: one is painted a frame, only of what is in view, and anew when the map
of a place has come. They are kept while he chooses where he wakes. Behind
that screen `App::draw` draws the evening sky of the dream in the place of
the world, and no HUD.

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
`island_pictures.rs`, `main.rs`, `texture_setup.rs`, `skin_fetch.rs`, and the three bench
files. The CLI parser and the key map have the most cases.

`island_shot.rs` (R619) is compiled for tests only. Its ignored test writes
the land round a place of a saved world as a PNG: as an island of the dream
over the sky, and beside it flat from above. The head of the file has the
command and the two variables.

No test opens a window. What the window's GPU surface does (its
creation and configuration, the request for a texture, the present, a
resize, an outdated or lost surface) is checked by hand on a screen:
start, resize by dragging, minimise and restore, switch workspace, F2,
a menu, quit, and the same once with `--cpu-present`.
