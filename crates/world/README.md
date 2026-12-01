# haiku_world

Status: done (wave W2), MUST scope. Contract: `docs/architecture.md`
section 3.3. Tests: 203 unit tests (`cargo test -p haiku_world`).

## Purpose

The loaded world: chunks of sparse sections with block and sky light,
heightmaps and biome cells, the light engine, scheduled and random
ticks, fluids, gravity blocks, fire, growth and decay, the clock and
its day timelines, weather with its effects on light, snow, ice, and
lightning, game rules, difficulty, collision sweeps, raycasts,
placement and breaking rules, and the block side of explosions.
Effects on items, entities, block entities, and trees leave as
`WorldEvent` values that `Session::tick` routes (section 5, step 13).

## Spec sections implemented

| Sections | Label | Where |
|---|---|---|
| 1.1.3 chunks, sections, random ticks | MUST | `Chunk`, `Section`, `World::tick_blocks` |
| 1.4.1 to 1.4.3, 1.4.5 clock, markers, keyframes, bright outside | MUST | `Clock`, `TimeMarker`, `World::sky_darkening`, `World::is_bright` |
| 1.5.1 to 1.5.5 weather, fades, light blend, precipitation, snow, ice, rain on fire | MUST | `Weather`, `weather_effects.rs`, `fire_spread.rs` |
| 1.5.6 thunder and lightning (world part: the roll, rods; R28) | MUST | `WorldEvent::LightningCandidate` |
| 1.6.2, 9.8.3 night skip (world part) | MUST | `World::skip_night` |
| 1.7.1 to 1.7.3 light | MUST | `light_engine.rs`, `World::brightness` |
| 1.8.2 moon phases | MUST | `MoonPhase` |
| 1.10.5, 9.12.1 to 9.12.7 game rules v1 features use | MUST | `GameRules`, `GameRuleKey` |
| 4.1.7 to 4.1.9 gravity, random ticks, waterlogging | MUST | `gravity_blocks.rs`, `random_ticks.rs`, `block_updates.rs` |
| 4.4.3, 4.4.7, 4.4.10 spread, growth, oxidation | MUST | `random_ticks.rs` |
| 4.4.6 leaf decay; sapling growth (world part, R52) | MUST | `random_ticks.rs`, `WorldEvent::SaplingGrows` |
| 5.1 world rules of the section | MUST | `GameRules` |
| 5.2.1 to 5.2.6 fluids | MUST | `fluid_flow.rs` |
| 5.4.1, 5.4.2 what falls, when | MUST | `gravity_blocks.rs` |
| 5.5.1 to 5.5.3, 5.5.5 ordinary fire | MUST | `fire_spread.rs` |
| 5.6.1; 5.6.2 steps 1, 2, 4, 5; 5.6.3 explosions | MUST | `explosion_plan.rs`, `explosion_outcome.rs`, `collision.rs` (exposure) |
| 5.13.2 ice and frosted ice | MUST | `random_ticks.rs`, `block_updates.rs` |
| 9.11 difficulty | MUST | `Difficulty` |

Placement states, neighbour shapes (fences, panes, walls, stairs
corners, chest pairs, snowy grass), survival rules, and breaking live
in `block_updates.rs`. Behaviour files hold free functions serving
`World` (R34); `explosion_plan.rs` and `explosion_outcome.rs` hold the
explosion functions beside the type each one returns.

## Decisions and APPROX deviations

- Random tickers: the content row flag, plus Lava (5.2.5 [L1907]) and
  copper below Oxidized (4.4.10), whose catalog rows lack the flag.
- Light (1.7.1): initial chunk light walks sky columns from the top,
  writes emitters, and seeds the breadth-first queue only where light
  must still spread (mixed sections, chunk borders). A Full chunk
  inserted from disk reconciles its borders with Full neighbours.
  Light work runs only in Full chunks.
- Sky darkening (1.4.5, R10): floor(15 - level), the level blended
  toward 4 by max(0.3125 x rain, 0.52734375 x thunder), thunder being
  scaled by rain (1.5.2). 0.52734375 equals two rain blends in a row.
- Day cycle test: a dimension has a day cycle when it has weather
  (true of the three standard dimensions, 1.2.1 to 1.2.3).
- Sun easing [L207]: the four numbers are read as a cubic Bezier
  applied to each half day; 0 degrees at dawn, 90 at noon.
- Horizon glow [L205]: alpha keyframes (peak 0.4) and yellow to orange
  colours are our own; the windows follow the spec.
- Temperature (1.5.5 [L250]): the lapse noise and the frozen warm
  patches (about 0.2, [L613]) sample our own `GradientNoise` seeded
  from the world seed (architecture 4.9); wavelengths 8 and 24 blocks.
- Snowfall cannot push entities up ([L254]): the world sees no
  entities. Precipitation notices ([L255]) have no v1 receiver
  (cauldrons are SHOULD).
- Lightning (1.5.6): the world keeps an index of Lightning Rods and
  emits the strike point; entity targeting and the rain recheck are
  haiku_mobs' (R28).
- Night skip clears the weather only when it rains, as 1.6.2 and 9.8.3
  say; the clock moves to the next tick 0.
- Rain on fire: 5.5.2 step 4 and 5.5.5 limit it to age 0, 1.5.5 gives
  0.2 + 0.03 x age; we apply the formula at age 0 only.
- Grass reverts under an opaque cell or one with raw light 0 (our
  reading of "lacks light"); plants read raw light max(block, sky)
  without darkening.
- Crop speed [L1690]: farmland adds 1 (3 when moist), the eight outer
  cells a quarter of that; crops in both a row and a column, or on a
  diagonal, grow at half speed.
- Our own rates where the spec gives none: sweet berries 0.2, kelp
  0.14, mushroom spread 1 in 25 with a crowd limit of 5, cactus flower
  0.1 below and 0.25 at full height, bone meal reach 3 blocks.
- Copper weathering [L1719]: base 0.0569; a less weathered block
  within Manhattan distance 4 holds it back, else the chance is
  ((more + 1) / (all + 1)) squared.
- Frosted ice: the v1 catalog has no age key, so each ageing step
  melts it with chance 1 in 4 (four ages on average).
- Fluids: waterlogged and always-water blocks spread as sources in all
  directions (no face-shape test); lava into water below makes stone,
  sideways the water turns the lava into obsidian or cobblestone.
- Explosion drop decay keeps each drop with chance 1 / R, as 5.6.2
  step 4 [L2099] says; 4.1.3 [L1465] words it the other way round.
  Explosions drop as with a correct tool; rays stop at unloaded
  chunks. Exposure uses a grid step of 1 / (2 x size + 1).
- Survival and support: unloaded neighbours count as solid (R27);
  vines need a solid block behind a covered face; mushrooms off
  mycelium and podzol need raw light below 13; wall arms are Tall
  under a solid block, and the post hides on a straight run.
- Stairs corners follow the stairs in front and behind of the same
  half. A new chest pairs with a single chest beside it facing the
  same way unless the placer sneaks.
- Neighbour updates run from a queue; a cascade beyond 1,048,576
  updates panics (C6). Scheduled ticks run at most 65,536 per tick.
- Game rule limits the spec does not state: respawn radius, sleep
  percentage, cramming, and random tick speed take 0 and up.

## DEFER and absent

- SHOULD rows, absent until their 3.12 members are added: world border
  (1.9), doors and the other 4.4.5 SHOULD blocks, bubble columns,
  sponge, cauldrons, campfires, particle cues.
- Vine spreading: the contract's `GameRules` has no vines rule, so
  vines do not spread.
- Soul fire, basalt from blue ice, increased burnout biomes, and every
  other rule of a DEFER block or dimension. Nether fast lava follows
  `DimensionType::ultrawarm` (R249).
- Nether Portals (R249): `nether_portal.rs` lights complete Obsidian
  frames, removes a portal whose frame breaks, and builds the portal a
  trip arrives in (`World::light_portal`, `portal_frame_at`,
  `create_portal`, `PortalFrame`).
- Silk touch and fortune (DEFER), so breaks use the fortune 0 drops.

## Public API outline

- `World`: chunks (`insert_chunk`, `remove_chunk`, `take_region`,
  `put_region`, `finish_chunk`), blocks and light (`block`,
  `set_block`, `block_light`, `sky_light`, `brightness`,
  `sky_darkening`, `is_bright`, `height`, `biome`, `temperature`,
  `precipitation`, `is_raining_at`, `can_see_sky`, `fluid`,
  `fluid_flow`), physics (`collisions`, `move_aabb`, `raycast`,
  `is_in_wall`), players' block use (`place_block`, `break_block`,
  `can_survive`, `apply_bone_meal`), ticking (`tick_clock`,
  `tick_weather`, `tick_blocks`, `schedule_tick`, `scheduled_in`,
  `take_scheduled`, `restore_scheduled`, `process_light`,
  `skip_night`, `drain_events`), explosions (`plan_explosion`,
  `explosion_exposure`, `apply_explosion`), `section_revision`.
- Storage: `Chunk` (`ContentCodec`), `ChunkStatus`, `ChunkRegion`,
  `Section`, `LightLayer`, `NibbleArray`, `HeightmapKind`.
- Time and weather: `Clock`, `TimeMarker`, `MoonPhase`, `Weather`,
  `WeatherKind` (`Clock` and `Weather` implement `Codec`).
- Rules: `GameRules` (`Codec`), `GameRuleKey`, `GameRuleValue`,
  `GameRuleError`, `Difficulty` (`Codec`).
- Values: `WorldEvent`, `WorldError`, `SetBlockFlags`, `BlockHit`,
  `FluidMode`, `MoveResult`, `PlaceContext`, `PlaceError`,
  `BreakContext`, `BrokenBlock`, `Explosion`, `ExplosionInteraction`,
  `ExplosionPlan`, `ExplosionOutcome`, `ScheduledTick`.

No public item beyond the contract was added.
