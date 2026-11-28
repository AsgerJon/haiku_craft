# haiku_player

Status: plan (wave W3). Contract: `docs/architecture.md` section 3.6.

## Purpose

The single player: shared `Body` physics (also used by mobs), poses,
movement and flight, survival stats, air and drowning, falls,
experience, game modes, sleeping, death and respawn, damage intake and
invulnerability, melee, bow and shield, eating, and block interaction.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 1.6, 4.1.1 | MUST | sleeping, mining progress |
| 5.2.7, 5.3.1 to 5.3.4, 5.5.4, 5.13.3, 5.13.5 | MUST | |
| 6.2.5 to 6.2.7, 6.4, 6.6.1, 6.6.2, 6.8.1, 6.8.2, 6.8.4 | MUST | |
| 9.1 to 9.10, 9.16 | MUST | 9.6.2 and 9.7.2 not built (R19) |
| 10.2, 10.3.1, 10.3.2, 10.3.4, 10.4, 10.5, 10.6.2, 10.9 (v1) | MUST | |
| 10.3.3, 10.3.5, 10.9 (other effects) | SHOULD | |

Required tests: the worked examples of Spec 9.17.

## Public API outline

`Player`, `PlayerInput`, `PlayerTickContext`, `PlayerEvent`, `Body`,
`BodyParams`, `TravelOutcome`, `Pose`, `GameMode`, `Abilities`,
`FoodData`, `FoodPulse`, `Experience`, `ExperienceError`,
`SleepState`, `SleepRefusal`,
`RespawnPoint`, `RespawnOutcome`, `ActiveEffects`, `EffectInstance`,
`EffectPulse`, `DamageWindow`, `HurtOutcome`, `MeleeHit`,
`MiningState`, `ItemUseState`, `EntityTarget`, `Perspective`.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
