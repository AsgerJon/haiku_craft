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
| none (great End ship, R600) | APPROX | `docs/end_ship_design.md`; plan in `ship_form.rs`, `ship_decks.rs`, `ship_cells.rs`, blocks in `ship_paint.rs`, site in `great_ship.rs` |
| none (the ends of the flights of a stronghold, R629) | APPROX | the rule in `builder_flights.rs`, the rooms in `builder_level.rs`, the hall in `builder_deep.rs`, the sanctuary in `builder_sanctuary.rs`; land from before in `hall_mend.rs`, `old_floors.rs` |
| none (the walls round the gates of the arenas, R698) | APPROX | `docs/challenge_gates_design.md` 2; `builder_gate.rs`; land from before by `hall_mend.rs` and `crown_cells` |
| none (harbour, house and road, R604) | APPROX | `docs/end_ship_design.md` 7.5 and 17; `harbour_plan.rs`, `house_plan.rs`, `ship_route.rs`, `road_stone.rs` |
| none (the dream, R616) | APPROX | `docs/aether_design.md` 3 and 6.3; `aether_plan.rs`, `aether_ground.rs`, and the second drawing of `house_plan.rs` |
| none (tower of the Gatehouse, R627) | APPROX | `Design specification a better stronghold.md` 7.1 and 14; `gatehouse_tower.rs` (all figures to turn, and drawings), `tower_stair.rs`, `tower_crown.rs`, and `old_tower.rs` for the towers of before in saved land |
| none (ship of the dream, R617) | APPROX | `docs/aether_design.md` 3.6; `GreatShip::dreamt`, written awake into the docks of the dream |
| none (stage of the dragon, R643) | APPROX | `docs/dragon_design.md` 4.2, 5, 7.3 and 19; the drawing in `stage_cells.rs`, `stage_island.rs` and the four `tower_*.rs` of the towers, blocks in `stage_paint.rs`, all of it worked out once in `stage_book.rs` |

Omitted (R29): bee nests, fossils. Monster rooms were omitted at R29 and
are built at R352 (`monster_room.rs`). Infested Stone was omitted at R29
and is built at R370 (`ore_feature.rs`, `OreHost::infested_block`).

Carvers (Spec 2.9.2, R368): the first feature step (`FeatureStep::Carving`)
cuts caves and ravines out of the centre chunk. Carved space takes the
aquifer fluid of its position. Not built: the noise caves of 2.9.1 inside
the density, and the Nether carver of 2.13.

Surface lava lakes (Spec 2.10.5, R369, R505, R657): `lake.rs` and
`lake_cut.rs`. The lava is level with the lowest ground of basin, rim and
the columns beside the rim, and higher ground is cut away in a bank. That
ground is `TerrainShaper::land_surface`, the real top of a column. The
preliminary surface leaves the fine noise out and lies up to ten blocks off,
so nothing that has to be level with the land may go by it. The generator
draws the lakes once for a chunk (`lakes_near`), for the step that writes
them and for the columns that trees and plants of the chunks beside keep out
of.

Superflat worlds (R665): `Generator::for_world` takes a `WorldType` of
haiku_world. In a flat one the Overworld is `flat_land.rs`: the layers of the
`FlatPreset` in every column, with no step of the decoration. Such a world
has no strongholds and no sanctuaries: `has_strongholds` is false, the
queries for a chunk or a reach find nothing, and the ones for the nearest
site panic, so ask first. The Nether, the End and the dream are else as in a
normal world.

## Public API outline

`Generator` (`new`, `for_dimension`, `for_world`, `generate_terrain`,
`decorate`, `biome_at`, `climate_at`, `find_spawn`, `grow_tree`,
`has_strongholds`) and `ClimateSample`. Everything
else is `pub(crate)`, but for the strongholds (R529), the small End ships
(R567) and the great ones: `GreatShip`, `ShipPlan`, `ShipChange`,
`ShipChangeKind`, `Harbour`, `pier_cells` and the queries
`great_ship`, `great_ships_near`, `great_ship_nearest` and `harbour` of
the generator (R600), and the harbour they sail to: `HarbourPlan`,
`ShipRoute`, `RoadStone` and the queries `harbour_plan` and `ship_route`
(R604). `AetherPlan` is the island of the dream, the same in every world
(R616); its `wards` have to stand in the world before any land of the dream
is asked for, or its pool runs out. `GreatShip::dreamt` is the ship of the
dream, which none of the queries finds (R617). `HallMend` brings the rooms of
a stronghold in older land to the plan of today (R629), and `crown_cells`
names the cells over the gates of its arenas, from which the session takes the
corbels of older land (R698). `is_yard` names the
chunks far east in the End in which the pieces of the stage of the dragon lie
that fall, and which are never saved (R640). `HarbourTown` is the town round
the harbour, block by block, with its lots, its gates and what waits for the
death of the dragon (`Generator::harbour_town`; R642). Its plan
(`town_plan.rs`, `town_sketch.rs`, `town_rooms.rs`, `town_light.rs`,
`town_quays.rs`) is the program of docs/dragon_design.md, 19, with wider
stairs and with chains from the roofs to what hangs under them; the hash in
`town_proof.rs` says that no cell has moved. `HARBOUR_SHIP` is the id of the
ship that lies at the harbour from the start, whose way leads out.
`StagePlan` is that stage, with `TowerSite` for each of its towers: what the
sections 9 to 19 of a chunk hold in every look, what changes from look to
look, and what the plan owns (R643). No land is made with it: the session
puts it into the chunks. The first question works all of it out. `StagePiece`
is a place of the yard: four are empty, room for the tops of the towers, and
`Generator::decorate` writes the eight outer pieces of the island, in ruins,
into the others (R643). `GatehouseTower` is the tower of a stronghold, from
the plaza to the top layer of the world, a pure function of the cell and the
site: `StrongholdPlan::tower` gives it, and `StrongholdPlan::role_at` asks it
for the rows over the table of the plan. `has_old_tower` says whether a chunk
that was read from the save holds a tower of 24 rows, and `raised_tower`
which cells of it change (R627). Generation must be independent of order and
thread.

## When done

Update this file: implemented sections, APPROX deviations, DEFER
items, test count.
