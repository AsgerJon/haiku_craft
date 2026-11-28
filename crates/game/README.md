# haiku_game

Status: plan (wave W5). Contract: `docs/architecture.md` sections
3.10 and 5.

## Purpose

The game: screens and their UI models, settings and key bindings,
chat and commands, world creation and opening, and `Session`, which
owns one loaded world and runs the tick order of section 5 (chunk
loading on worker threads, event routing, autosave).

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.10.1 | MUST | seed and default world |
| 9.13.2 (v1 commands) | MUST | all at level 2 |
| 9.13.2 (setblock, fill, effect) | SHOULD | |
| 11.2.1, 11.2.2, 11.4.1 | MUST | tick, permissions |
| 11.3 (single player), 11.5.4 | SHOULD | |
| 12.1, 12.2.2 to 12.2.4, 12.2.6, 12.3.1, 12.3.2, | MUST | |
| 12.4, 12.7, 12.9 subset, 12.10, 12.11.1 | MUST | |
| 12.4.2, 12.5.12 | SHOULD | |

Integration tests for the whole game live in `tests/` (section 9).

## Public API outline

`Game`, `GameConfig`, `GameError`, `Session`, `CreateWorldOptions`,
`UiFrame`, `UiPrim`, `UiRect`, `InputEvent`, `Key`, `Settings`,
`KeyBindings`, `CommandOutput`, `CommandError`, `PermissionLevel`.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
