# haiku_gen

Status: plan (wave W3). Contract: `docs/architecture.md` section 3.4.

## Purpose

Overworld generation: our own noise (APPROX), climate and biome
selection for the 14 v1 biomes with the S02a fold map, terrain
density, aquifers, surface rules, ores and large veins, noise caves,
vegetation and trees, and the feature order of Spec 2.12.

Nether generation (Spec 2.13, R249): `Generator::for_dimension` with
`DimensionId::Nether` uses `nether_terrain.rs` (Netherrack caverns from
3D noise, bedrock floor and roof, the lava sea below 32, the five
biomes by temperature, humidity, and offset, and their floor blocks)
and `nether_features.rs` (glowstone, gold ore, ancient debris, magma,
fire, huge fungi, and roots). Its numbers are our own (APPROX).

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 2.1.1, 2.4, 2.5, 2.6.3, 2.7, 2.8, 2.12 | MUST | |
| 2.2, 2.3, 2.9.1 | MUST (APPROX) | own noise and splines |
| 2.10.1 to 2.10.4 | MUST (APPROX allowed) | |
| 2.9.2 (cave, extra cave, ravine) | SHOULD (APPROX), built R368 | `carver.rs`, `tunnel.rs`, `carver_kind.rs`, `ellipsoid.rs` |
| 2.10.5, 2.11 | SHOULD | |
| 2.13 (End, R391) | APPROX | own island shapes (`end_island.rs`) |

Omitted (R29): bee nests, fossils. Monster rooms were omitted at R29 and
are built at R352 (`monster_room.rs`). Infested Stone was omitted at R29
and is built at R370 (`ore_feature.rs`, `OreHost::infested_block`).

Carvers (Spec 2.9.2, R368): the first feature step (`FeatureStep::Carving`)
cuts caves and ravines out of the centre chunk. Carved space takes the
aquifer fluid of its position. Not built: the noise caves of 2.9.1 inside
the density, and the Nether carver of 2.13.

## Public API outline

`Generator` (`new`, `generate_terrain`, `decorate`, `biome_at`,
`climate_at`, `find_spawn`, `grow_tree`) and `ClimateSample`. Everything
else is `pub(crate)`. Generation must be independent of order and thread.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
