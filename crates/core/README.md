# haiku_core

Status: done (wave W1). Contract: `docs/architecture.md` section 3.1.

## Purpose

Value types and services every other crate shares: grid and entity
math, directions, dimension data, deterministic randomness and noise,
tick units, the binary codec, text metrics, and version identifiers.
No game rules and no dependencies.

## Spec sections implemented

Owned rows (`docs/coverage.md`):

| Sections | Label | What is here |
|---|---|---|
| 1.1.1 | MUST | `HORIZONTAL_LIMIT` (30,000,000), `BlockPos` cubes [x, x+1) |
| 1.1.2 | MUST | `DimensionHeights::OVERWORLD`, `NETHER`, and `END` (the End's height 256 is the R390 ruling) |
| 1.2.1 | MUST | `DimensionType::OVERWORLD` (sea 63, sky, weather, clouds 192.33) |
| 1.2.2 | MUST (R249) | `DimensionType::NETHER` (0 to 255, logical 128, sea 32, scale 8, ceiling, ultrawarm) |
| 1.2.3 | MUST (R390) | `DimensionType::END` (0 to 255, skylight, no weather, fixed time, ambient 0.25, sea 0, scale 1; monster top 0 by R362, APPROX) and `DimensionId::End` (code 2 and folder `the_end` APPROX); terrain, portal travel, and sky are gaps |

Supporting data for rows other crates own (labels from coverage):

| Sections | Label | What is here | Row owner |
|---|---|---|---|
| 1.1.3 | MUST | `CHUNK_WIDTH`, `SECTION_SIZE`, `SECTION_VOLUME`, section counts | haiku_world |
| 1.4.2 | MUST | `TICKS_PER_DAY` (24,000) | haiku_world |
| 1.7.2 | MUST (Overworld and End draw top 0 by the R362 ruling, APPROX) | monster light limits of `DimensionType::OVERWORLD` and `END` | haiku_world |
| 1.10.1 | MUST | `WorldSeed::from_text` | haiku_game |
| 2.2 | MUST (APPROX) | `GradientNoise`, `OctaveNoise` | haiku_gen |
| 2.8.1 | MUST | `Rng::triangular` (inclusive, peaks at the midpoint) | haiku_gen |
| 11.1 | MUST | `VersionInfo::CURRENT` (26.3, main, stable, 5024) | haiku_save, haiku_game |
| 11.2.2 | MUST | `TICKS_PER_SECOND`, `TICK_MILLIS`, `TICKS_PER_MINUTE` | haiku_game |
| 12.8.3 | MUST | `GLYPH_ADVANCE`, `text_width` | haiku_render |

## APPROX deviations

- Noise (Spec 2.2): our own gradient noise, not the spec's machinery
  (the APPROX rule of architecture section 1). Unit gradients on a
  256-cell shuffled lattice, quintic fade, a random origin offset, and
  values divided by the largest raw value (sqrt(2)/2 in 2D, sqrt(3)/2
  in 3D) so every sample lies in [-1, 1]. `OctaveNoise` octave k has
  wavelength first / 2^k and the given amplitude.
- Text seeds (Spec 1.10.1): text that is not an `i64` is hashed with
  FNV-1a 64 over its UTF-8 bytes. The spec names no hash; this one is
  ours. Surrounding whitespace is ignored.
- Glyph advance (Spec 12.8.3): the spec names a pixel bitmap font
  but no metrics; 6 units per character (5 by 7 glyphs plus one
  column) is our own value (architecture section 8). Every character
  counts once, since unknown glyphs draw as a box.
- Randomness (architecture 4.9): xoshiro256** seeded by splitmix64;
  `hash_block` and `Rng::for_chunk` fold seed, salt, and coordinates
  through the splitmix finalizer with separate domain tags. The
  spec's own random source is not reproduced.
- Sweeps: `Aabb::clip_x/y/z` treat overlaps under 1e-7 blocks as
  touching, so a box stopped at a face by rounding still walks freely
  along the other axes (own tolerance).

## DEFER and absent items

- The End is DEFER: only its height numbers exist, as data
  (`DimensionHeights::END`). The Nether is built (R249):
  `DimensionType::NETHER` and `DimensionId`.
- Not in this crate, since 3.1 has no member for them: the world
  border numbers of 1.1.1 (59,999,968 and 29,999,984; the border is
  SHOULD 1.9 in other crates), the vertical entity range of plus or
  minus 20,000,000, the coordinate scale and colours of 1.2.1, and
  random ticks of 1.1.3 (haiku_world).

## Derive classes (architecture 3.0)

- `Clone, Copy, Debug, PartialEq, Eq, Hash`: `BlockPos`, `ChunkPos`,
  `SectionPos`, `Direction`, `Axis`, `DimensionHeights`, `Rgb`,
  `WorldSeed`, `CodecError` (all fields `Copy`, at most 32 bytes;
  `CodecError` is pinned by a size test); `EntityId` adds
  `PartialOrd, Ord`.
- `Clone, Copy, Debug, PartialEq`: `Vec3`, `Aabb` (R55 exception).
- `Clone, Debug, PartialEq, Eq`: `Rng`, never `Copy` (R55).
- `Clone, Debug, PartialEq`: `DimensionType` (40 bytes),
  `VersionInfo` (over 32 bytes; `&'static str` fields are treated as
  owned static data, not borrows), `GradientNoise` (512-byte table),
  `OctaveNoise`, `BinWriter` (heap).
- `Debug` only: `BinReader` (borrows its input).

## Public API outline

All items are re-exported from the crate root.

- Units: `TICKS_PER_SECOND`, `TICK_MILLIS`, `TICKS_PER_MINUTE`,
  `TICKS_PER_DAY`, `CHUNK_WIDTH`, `SECTION_SIZE`, `SECTION_VOLUME`,
  `HORIZONTAL_LIMIT`.
- Grid: `BlockPos` (offset, add, chunk, section, local_index, center,
  containing, distance_sq), `ChunkPos` (min_block_x/z, block,
  chebyshev), `SectionPos` (chunk, min_block, offset).
- Geometry: `Vec3` (Add, Sub, Neg, Mul<f64>, dot, cross, lengths,
  lerp, normalized, from_angles), `Aabb` (of_body, offset,
  expand_towards, inflate, intersects, contains, center, clip_x/y/z,
  ray), `Direction` (ALL, HORIZONTAL, offset, opposite, axis, index,
  from_index, from_yaw, rotate_cw), `Axis` (index, from_index).
- Dimensions: `DimensionHeights` (OVERWORLD, NETHER, END, max_y,
  section_count, min_section, contains_y), `DimensionType::OVERWORLD`
  and `NETHER` (R249), `DimensionId` (Overworld, Nether; code, folder,
  portal target; R249).
- Randomness: `Rng` (new, fork, for_chunk, for_block, next_u64/u32,
  next_f64/f32, below, range_i32, triangular, chance), `mix64`,
  `hash_block`, `GradientNoise`, `OctaveNoise`, `WorldSeed`.
- Misc: `Rgb` (from_hex, to_u32, lerp, scale), `GLYPH_ADVANCE`,
  `text_width`, `EntityId::PLAYER`, `VersionInfo::CURRENT`.
- Codec: `Codec` (implemented by `BlockPos`, `ChunkPos`, `Vec3`,
  `Rgb`), `BinWriter`, `BinReader`, `CodecError` (Display, Error).
  Big-endian, `u32` length prefixes; `Vec3` decoding rejects
  non-finite components.

Named constants (C7, R74): every game-rule value and every algorithm
tunable (noise lattice, gradients, and fade coefficients; RNG mixing
constants, state size, and float widths) is a named constant whose
doc cites the spec line or section, or the architecture section,
that gives its value. Structural literals stay unnamed: array
indices, halving or midpoint arithmetic (`/ 2.0`, `* 0.5`, `+ 0.5`),
bit shifts in hashing, and length or size literals the code makes
self-evident.

Fail-fast rules: invalid input to a constructor or helper (NaN,
out-of-range index, `min > max`, `below(0)`, `chance` outside [0, 1],
`Rgb::lerp` outside [0, 1], coordinate overflow) panics with a
message documented under `# Panics`; decoding returns `CodecError`.

## Tests

147 unit tests (`cargo test -p haiku_core`), in the Tests banner of
each file. Spec rules are named after their section, for example
`spec_1_1_2_overworld_height_limits`. Reference vectors pin
xoshiro256**, splitmix64, and FNV-1a; every `Codec` type has a
round-trip test.
