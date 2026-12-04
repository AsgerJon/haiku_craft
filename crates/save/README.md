# haiku_save

Status: plan (wave W4). Contract: `docs/architecture.md` sections 3.8
and 7.

## Purpose

World folders and their files: the session lock, level data, player
records, region files with chunk, block entity, scheduled tick, and
opaque entity blob payloads, the version check, backups, and atomic
temp-then-rename writes. It never decodes entities.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 11.1 | MUST | data version 5024, version history |
| 11.5.1 to 11.5.3, 11.5.5, 11.5.6 | MUST | own format, no compression (R3) |
| 11.9 (v1 cases) | MUST | unknown names removed and reported (R13) |

## Public API outline

`SaveLayout`, `WorldSave`, `LevelData`, `VersionEntry`,
`VersionCheck`, `WorldSummary`, `ChunkRecord`, `LoadedChunk`,
`ChunkLoad`,
`RegionPos`, `FileHeader`, `SaveError`.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
