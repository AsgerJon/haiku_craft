# haiku_mobs

Status: plan (wave W4). Contract: `docs/architecture.md` section 3.7.

## Purpose

Every non-player entity: the store, mob AI for the eight v1 mobs,
natural spawning and despawning, world-generation animals, drops and
experience, item entities, experience orbs, primed TNT, falling
blocks, arrows, lightning bolts, and the per-chunk entity blob codec.

## Spec sections owned

| Sections | Label | Notes |
|---|---|---|
| 5.4.3, 5.4.4, 5.6.2 (entities), 5.6.4 | MUST | |
| 8.1, 8.2 (v1 mobs), 8.3 subset | MUST | spawn eggs MUST (R9) |
| 8.4 defaults, 8.6 | MUST | |
| 8.10.1 to 8.10.3, 8.10.6, 8.10.7 | MUST | |
| 10.6.1 | MUST | arrow damage |
| slime, squid, rabbit, bat, cave spider; 8.10.4 boats | SHOULD | |

## Public API outline

`EntityStore`, `MobTickContext`, `Entity`, `EntityKind`, `Mob`,
`MobBrain`, `ItemEntity`, `ExperienceOrb`, `PrimedTnt`,
`FallingBlock`, `Arrow`, `LightningBolt`, `NaturalSpawner`,
`SpawnReason`, `EntityEvent`, `SummonError` (`KillContext` is
`pub(crate)`, R64), and from R534 `Defender`, `DefenderSpec` and the
defender methods of `EntityStore` (`summon_defender`, `defenders`,
`living_defenders`, `remove_defenders_except`, `remove_hostiles_in`).
From R540 the vex: `MobKind::Vex` (save slot 18), its flight
`VexFlight` (no collision, held to the world's height and to the loaded
chunks), `SpawnReason::Spawner` and `EntityStore::count_living_in`. A
new creature kind costs: a `MobKind` variant, its `ALL`, `SAVE_SLOTS`,
`name` and `baby_scale` entries; a roster row and a spawn egg row in
`haiku_content` and their pinned counts; arms in `Mob::hunt` (and its own
step in `Mob::tick` when it moves unlike a walker); the model, region and
colour arms of `entity_model.rs` and a line of `MOB_SKINS`.
From R574 the villagers: `Villager` (the saved state, entity tag 15),
the claims of beds and job sites, the way finding (`route_search.rs`,
`walk.rs`) and the day (`entity_store/village_*.rs`). From R576 the Iron
Golem, the Zombie Villager and the Witch (save slots 19 to 21), and
creatures that hunt creatures (`census.rs`, `prey.rs`). The entity tags
in use are 0 to 15; 12 is a potion cloud, 13 a tipped arrow (R548) and
14 a falling block that is saved by name (R572).

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
