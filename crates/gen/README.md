# haiku_gen

Status: plan (wave W3). Contract: `docs/architecture.md` section 3.4.

## Purpose

Overworld generation: our own noise (APPROX), climate and biome
selection for the 14 v1 biomes with the S02a fold map, terrain
density, aquifers, surface rules, ores and large veins, noise caves,
vegetation and trees, and the feature order of Spec 2.12.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 2.1.1, 2.4, 2.5, 2.6.3, 2.7, 2.8, 2.12 | MUST | |
| 2.2, 2.3, 2.9.1 | MUST (APPROX) | own noise and splines |
| 2.10.1 to 2.10.4 | MUST (APPROX allowed) | |
| 2.9.2, 2.10.5, 2.11 | SHOULD | |

Omitted (R29): Infested Stone, bee nests, monster rooms, fossils.

## Public API outline

`Generator` (`new`, `generate_terrain`, `decorate`, `biome_at`,
`climate_at`, `find_spawn`, `grow_tree`) and `ClimateSample`. Everything
else is `pub(crate)`. Generation must be independent of order and thread.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
