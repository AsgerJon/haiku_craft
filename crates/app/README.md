# haiku_craft

Status: implemented (wave W6). Contract: `docs/architecture.md`
sections 3.11 and 9.

## Purpose

The `haiku_craft` binary: the winit 0.30 window and event loop,
softbuffer 0.4 presentation, mapping of winit keys and buttons to
`haiku_game::Key`, the frame loop, command-line parsing, painting of
game `UiFrame`s with the render `GuiPainter`, and the headless modes
used by the gates.

## Spec sections owned

None directly; it wires the crates that own them.

## Command line

- no arguments: windowed game, with sound on the default output device.
  The device must open at start, or the run stops with an error that
  names `--no-audio` (R379).
- `--no-audio`: windowed game with no sound output. It is the only flag
  that goes with the window, and it is refused with the other modes
  (R379).
- `--help`: prints the usage text and exits 0 (own addition, R130).
- `--headless --world <dir> [--seed <s>] --ticks <n>`
- `--screenshot <out.png> [--seed <s>] [--size WxH] [--time <t>]`
- `--gen-bench <n> [--seed <s>]`

## Internal outline

`Cli`, `CliMode`, `App`, `AppError`, `key_map.rs`, `ui_bridge.rs`,
`hud_bridge.rs`, `headless.rs`.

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

45 unit tests, in the Tests banners of `cli.rs`, `app_error.rs`,
`headless.rs`, `key_map.rs`, `app.rs`, `ui_bridge.rs`, and
`hud_bridge.rs`. The CLI parser and the key map have the most cases.
