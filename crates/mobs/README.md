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
creatures that hunt creatures (`census.rs`, `prey.rs`). From R596 the
Mooshroom (save slot 22), whose colour is a coat (`coats.rs`), and what
it does with flowers and bowls (`mob/mooshroom.rs`,
`EntityStore::use_on_mooshroom`, `MooshroomUse`). The entity tags in use
are 0 to 17; 12 is a potion cloud, 13 a tipped arrow (R548), 14 a falling
block that is saved by name (R572), 16 a mooshroom that remembers a flower
(R596) and 17 the arrow of a creature (R690). From R608 `EntityEvent::Hissed` names its creeper, so that
the session can have the hiss follow it.

From R608 the creatures are heard. `EntityStore::take_cries` gives what they
were heard with since the last call, each a `MobCry`: the creature, where its
eyes are, and the `MobSound`. `take_met` gives the kinds that came within 32
blocks for the first time, so that their clips can be decoded ahead.

- What they do is asked for where they do it (`EntityStore::cry`): a hurt, a
  death, a shot, a blow, an egg, a meal, the shears, the bucket, the ingot,
  the cure, the saddle, a rider thrown off, and the answers of a villager.
- What they do of their own accord is decided in `tick_voice`
  (`entity_store/cries.rs`) and `choir.rs`: they speak now and then and take
  steps, and a wolf shakes off the water. The numbers are `VOICE_PLAN` of
  `haiku_content` (`catalog/mobs/voices.rs`), all APPROX.
- A hostile one speaks every 5 to 15 seconds; any other one every 10 to 40
  seconds. After one has spoken no other one of its side does for 2 and for
  4 seconds, so twenty zombies are heard some 24 times in a minute and twenty
  sheep 11 times. Of the steps the nearest of a tick is heard, and at most
  one in two ticks.
- One that takes the player for its target speaks within a second, or as soon
  as it is within 14 blocks, and again 42 to 60 ticks later, when it is
  nearer. If another one was just heard it keeps its first turn until the 2
  seconds are over, so those of a group are heard one after another.
- One death is one sound, and so is one blow. Fire, poison, drowning and the
  like are heard when a heart goes, and at most one creature in 8 ticks. Of a
  crowd in one blast six are heard. An iron golem cracks with each quarter of
  its health (APPROX).
- Silent by the documents: the creeper, which comes "without a sound". The
  iron golem has no voice, and the vex no step.
- Chance comes from a stream of the choir's own, so the stream of the world
  goes on as before. Nothing of it is saved or part of equality. A creature
  out of hearing costs one look at where it is.

From R626 everything falls by the share of its gravity that the dimension
leaves (`DimensionType::pull` of haiku_core), 0.8 in the End and all of it
elsewhere. The constants of the spec stay as they are. The share is taken in
`step_fall` (items, orbs, falling blocks, primed TNT), in `projectile::fly`
(arrows and all that is thrown), in `EnderPearl::tick`, in `Boat::tick`,
where the lift goes down with the weight, so that a boat floats as deep, and
for creatures and their corpses in `Body::travel` of haiku_player. A skeleton
aims by the gravity that its arrow will have. The thrown eye, the vex, the
clouds and the bolts know no gravity.

From R689 to R691 a skeleton fights by the owner's document "Cleanroom
specification: skeleton bow", which is newer than section 6.3 of the one on
the four creatures.

- `Archer` is the cycle of the shots: a draw of 20 ticks, a wait of 40, or 20
  on Hard, the holding of a shot while the target hides, and the 60 ticks after
  which it is forgotten. `mob/archery.rs` has the target, the steps and the
  shot, `bow_rules.rs` every number, and `BOW_KINDS` a row for each kind of
  creature with a bow: another one needs only its row, its bow in `Equipment`
  and its blow by hand.
- `MobShot` is one arrow as it leaves the bow. `Arrow::base` is its own damage
  number, times the speed at the hit, and also marks it as a creature's:
  bodies count as 0.3 blocks larger for it (not one that stands behind it as
  it leaves the bow, since creatures do not push each other apart), its Punch
  throws farther, water and rain put out its fire, and it is saved as a whole.
- In the End the aim is raised by less, as the gravity is less (APPROX).
- Who is hit by the arrow of a creature turns on it (`mob/feuding.rs`), and
  the blows that follow keep that up. Defenders of a stronghold do not.
- `Mob::bow_stage` says what the bow shows, for the renderer, and
  `EntityEvent::ArrowStruck` where an arrow struck, for the knock.
- An arrow of anybody falls when the block that it sticks in is gone.

Where a fall does not hurt (`DimensionType::falls_hurt`, not in the End and
not in the dream),
`Mob::land` queues no harm. The fall still adds to the fuse of a creeper, and
an anvil still hurts whom it falls on.

From R650 a raised shield of the player answers what strikes it
(`HurtOutcome::blocked`). An arrow bounces off (`Arrow::bounce`), falls with
a tenth of its speed and strikes nobody any more; until then an arrow had no
place it came from, so no shield stopped one. A creature is thrown back with
half the strength of a hurt (`Mob::strike_player`), and one with an axe puts
the shield out of use (`Equipment::disables_shield`), though none comes with
one. A blast from before him neither hurts nor pushes him, whoever set it
off. All of it but the stopping is APPROX.

From R618 a player on his way home from a dream, or not yet awake there, is
no target (`Player::sheltered`, asked in `Mob::notices`; APPROX). A creature
that hunted him lets go, the fuse of a creeper unwinds, and the items and
orbs do not meet him either (`is_tangible`).

From R677 the box of an experience orb is 1/32 of a block, on purpose and
unlike Java: it has to pass the smallest gap between two blocks, which is
1/16. Its room of half a block (`REACH_SIZE`) is what its box was before, and
the reach, the drift, fire and the height for plates and strings go by that.
No block may lie between an orb and the player who collects it
or the orb that takes it in. One that is drawn against a block climbs it, up
to 2 blocks (`climb`, APPROX). An orb that is collected goes to
`Player::collect_orb`, where Mending has the first claim (R676).

From R640 (docs/dragon_design.md, 14.4) the plain values lie here that the
picture and the fight of the dragon share: `EndSight` with its mood, its
lights and its bursts, `BossBar`, `DragonPose` with the five poses of the
design, `DragonFrame`, which is every joint of a pose in the land, and
`CrystalPose`. She is no creature of the store. An arrow tells its whole way
of the last tick, also when it has stuck at the end of it
(`EntityStore::flying_arrows`), and `turn_arrow` has one fly off that rings.

From R645 the fight with the dragon lies in the folder `dragon/`, pure: it
knows no world, no session and no sound. `DragonFight::tick` gets the record,
the player as `Foe`, the arrows of the tick and the land as two functions
(`Land`), and answers with `FightEvent`s and with the fate of each arrow that
met her. The record owns every clock and nothing of her is saved; `settle`
puts her where the record has her. `FlightLeg` is a piece of her flight, the
ways are in `dragon/ways/`, her body in `dragon.rs`, and the tests fly her
over a flat disc with four boxes (`dragon/disc.rs`). A leg near the ground is
asked for blocks along its curve (`Land::is_open`): the way in, the line, the
climb, a pass that is broken off, the tumbling and the furrow. A wall that he
puts up after the roar has her break off.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
