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
`ChunkLoad`, `ChunkRead`, `StoredChunk`,
`RegionPos`, `FileHeader`, `SaveError`, `EndRecord` with `Voyage` and
`VoyageStage` (R604), `DreamRecord` with `DreamWay` (R618, R616),
`LandReader`, which reads saved chunks beside the open world and changes no
file (R619).

`LevelData` holds one optional field for the End ships (R604): the byte
0xC9 and the `EndRecord`, after the added rules (0xC8) and before the
stronghold record, which stays the last field. An empty record is not
written, so a level without End ships keeps its bytes.

Between the two stands, since R618, the byte 0xCA and the `DreamRecord`:
how many dreams there were, how the one began that goes on, and the wings
that are owed to him. It is written in the same way, only when it has
something to say.

After that, since R665, stands the byte 0xCB and the `WorldType` of
haiku_world, one byte. A normal world does not write it and keeps its bytes,
so every older world is a normal one.

After that one stands, since R640, the byte 0xCC and the `DragonRecord` of
haiku_core, where the story of the dragon stands, in the same way. An older
build refuses a level that has it. `WorldSave` writes the first one twice, so
that `level.dat_old` has it too, or that build would fall back to that file
and play on without the dragon. `WorldSave::holds_chunk` says whether a chunk
is in the save, and takes nothing out of it.

The player's record has a tail of its own since R618
(`Player::has_dream_tail` of haiku_player). `WorldSave` writes the first
record with it twice, so that `player.dat_old` has it too: an older build
refuses the world then, and does not open it with the bag of the save
before. So it is with the first record that has the tail of the Super Ender
Pearl (`Player::has_super_pearl`, R694), whether or not the other is there.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
