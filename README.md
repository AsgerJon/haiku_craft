# haiku_craft

Haiku Craft is a clean-room Rust re-implementation of a single-player
survival voxel game, built only from the description in
`cleanroom-game-description.md` (game version 26.3). v1 covers the
Overworld survival loop: generated terrain, mining, crafting,
smelting, food, combat, day and night, weather, sleep, and saving.
All visuals are procedural. The only sounds are the footsteps, Ogg clips
from `textures/sounds` (`crates/audio`), which play on the default output
device, or not at all with `--no-audio`. Block breaking, block placing,
item pickup, and the other sound events are silent for now
(`docs/coverage.md`, section 13.7).

## Layout

- `crates/`: eleven crates, from `haiku_core` up to the `haiku_craft`
  binary. See `docs/architecture.md` section 2.
- `docs/architecture.md`: the contract every implementer builds
  against (crate graph, signatures, data model, tick order, save
  format, rendering, tests, conventions, waves, risks).
- `docs/coverage.md`: every scope item with its label, crate, wave,
  and status.
- `scripts/check-style.sh`: the mechanical style gate.

## Build and check

```sh
cargo run --release                 # the game (default member)
cargo test -p <crate>               # per-crate gate
cargo clippy -p <crate> --all-targets -- -D warnings
cargo fmt -p <crate> --check
scripts/check-style.sh
```

Toolchain: stable Rust 1.89 or newer, edition 2021, no unsafe code.
