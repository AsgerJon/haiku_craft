# A Clean-Room Description of the Game, Version 26.3

## Purpose and scope

This document describes, in plain human language, how the game works. It covers the world and its generation, the blocks and items, the creatures, the player's survival rules, combat, enchantments and effects, crafting and trading, multiplayer and saving, the user interface, and the rendering and audio presentation.

It is written so that a reader could re-implement the game's rules without seeing the original program or its assets. It contains no code, no artwork, and no copied text. Long text strings, credits, splash messages, and lore are summarized or omitted.

## Basis

The description was produced by examining the game's distributed content data and its program logic for version 26.3. The data format version and the network protocol identifier appear in section 11.

Three kinds of statement appear in the text:

- Statements of fact about rules, values, and content, taken directly from the content data or from clearly readable program constants.
- Statements marked "(inferred)", which follow from program logic that was read but not traced to every case.
- Items gathered in each section's Unverified subsection, which could not be confirmed from the examined material.

Where a value is given, it is the value in effect in this version under default settings, unless the text says a setting changes it.

## Conventions

- **Time.** The game runs 20 ticks per second. Durations are given in ticks, with seconds in brackets where helpful.
- **Distance.** Distances are in blocks. The world is a three-dimensional grid of blocks with height as the vertical axis.
- **Names.** Names of blocks, items, creatures, and other content are the display names the game shows to players.
- **Percentages and chances.** Chances are given as percentages or as fractions of one. A chance stated per tick or per random tick applies to each such event independently.
- **Settings.** Options that players can change are named as they appear on the options screens. Where a default is given, it is the default for a new installation.

## Contents

1. World Space, Dimensions, Time, Weather, and Light
2. Terrain Generation: Noise, Biomes, Ores, Vegetation, and Caves
3. Generated Structures and Sites
4. Blocks: Catalog, Properties, States, Shapes, and Interactions
5. Fluids, Physics, Fire, Explosions, and Signal Mechanisms
6. Items, Tools, Weapons, Armor, Food, and Decorative Items
7. Crafting, Processing, Enchanting, Trading, and Villagers
8. Creatures, Non-Creature Entities, Spawning, and Vehicles
9. The Player: Survival, Experience, Movement, Game Modes, Difficulty, Game Rules, Commands, Advancements, and Statistics
10. Combat, Damage, Armor, Enchantments, Status Effects, and Potions
11. Networking, Saving, Data Packs, Resource Packs, Server Settings, and the Hosted Service
12. User Interface, Controls, Chat, Text, and Options
13. Rendering, Models, Animation, Particles, Shaders, and Audio
14. Glossary

Each numbered section is an outline. Subsections give what a mechanic is, what triggers it, its states or variants, its exact rules and values, its outcomes step by step, and its interactions with other mechanics. Each section ends with an Unverified subsection.


# 1 World Space, Dimensions, Time, Weather, and Light

This section describes the container in which everything else happens: the coordinate grid and its limits, the three dimensions and the portals between them, the clock that drives day and night, weather, light, the sky, the world border, and the options offered when a world is created. Times are given in game ticks and seconds. The game simulation runs at 20 ticks per second (50 milliseconds per tick), so 1,200 ticks are one minute and 24,000 ticks are one in-game day (20 real minutes).

## 1.1 Coordinate system and world limits

### 1.1.1 Axes and units
- The world is a grid of unit cubes called blocks. Positions use three whole-number axes: X (east-west), Y (vertical, increasing upward), and Z (north-south). Entities have fractional positions inside this grid.
- Horizontal extent: positions are limited to 30,000,000 blocks in every horizontal direction from the origin (so the playable square is 60,000,000 blocks across). The largest world border that can be set is 59,999,968 blocks wide, and the border centre may be at most 29,999,984 blocks from the origin on either axis. Entities may be placed vertically anywhere between minus 20,000,000 and plus 20,000,000, but terrain exists only inside each dimension's own height range.
- Block coordinates are always whole numbers; a block at position (x, y, z) occupies the cube from x to x+1, and so on.

### 1.1.2 Height limits per dimension
Each dimension has a lowest buildable layer, a total height, and a separate "logical height" that limits where certain travel and placement effects may happen. All heights are multiples of 16.

| Dimension | Lowest layer | Total height | Highest layer | Logical height |
|---|---|---|---|---|
| The Overworld | -64 | 384 | 319 | 384 |
| The Nether | 0 | 256 | 255 | 128 |
| The End | 0 | 256 | 255 | 256 |

- Logical height is the vertical span, counted from the lowest layer, in which portal placement and similar teleport-related searches are allowed. In the Nether this means the usable travel layer stops at layer 127, so the region above the Nether ceiling (layers 128 to 255) is buildable but cannot be reached through portal placement.
- Below the lowest layer or above the highest layer no blocks can exist. Falling below the bottom of a dimension is lethal ("fell out of the world" damage).

### 1.1.3 Chunks, sections, and ticking
- The world is stored and simulated in chunks: columns of 16 by 16 blocks horizontally that run the full height of the dimension.
- A chunk is divided vertically into sections, each 16 by 16 by 16 blocks (4,096 blocks). The Overworld has 24 sections per chunk (heights -64 to 319), the Nether and the End have 16 (0 to 255).
- Chunks are loaded around players and around the world spawn point. A rule controls how many chunks around the Overworld spawn position stay loaded.
- Random ticks: every game tick, for every loaded section that contains any randomly-ticking block, a number of random block positions inside that section are picked and given a random tick. The default is 3 positions per section per tick (adjustable by a rule, minimum 0). This corresponds to about one random tick per block every 1,365 game ticks on average, or roughly 17.6 per block per in-game day. Crop growth, leaf decay, fire spreading, ice melting, Nether Portal pigman spawning, and many other slow processes rely on random ticks.
- The world spawn point (where new players first appear and where respawn falls back to) can only be set in the Overworld. The respawn radius rule (default 10 blocks) controls how far from the spawn point a respawning player may be placed.

## 1.2 Dimensions

The game has three standard dimensions. A fourth and fifth environment type exist as data-only variants for special generator choices (see 1.2.4). Each dimension has a dimension type (rules and sky) and a generator (terrain).

### 1.2.1 The Overworld
- Height range -64 to 319, sea level at layer 63. Has a sky, skylight, day-night cycle, and weather. No ceiling.
- Coordinate scale 1 (the reference for portal scaling).
- Ambient light baseline 0 (no free illumination in darkness).
- Sky colour pale blue (a bluish tone), fog colour a lighter blue-white tone, cloud colour white with partial transparency (about 80 percent opaque), cloud layer at height 192.33. Colours shift with time of day and weather (see 1.4, 1.5, 1.8).
- Bed rules: ordinary beds can be slept in only when it is dark outside (see 1.6.4) and always set the respawn point. The Straw Bed (a bed variant) can be slept in under the same darkness condition but never sets the respawn point, and it is destroyed when the sleeper leaves it.
- Nether Portals in the Overworld can spawn Zombified Piglins (see 1.3.5). Respawn Anchors do not function here. Raids can start here.
- Infiniburn (fire on these blocks never burns out): in the Overworld this group is Netherrack and Magma Block (the Overworld's list is the one that the Nether uses as well; the End adds the unbreakable bottom-layer block).
- Music: ambient game music plays after a random delay of 12,000 to 24,000 ticks (10 to 20 minutes); in Creative mode a separate creative music set plays on the same delays. Cave mood sounds are triggered by dark enclosed spaces (search extent 8 blocks, tick delay 6,000).
- The Overworld contains the default terrain, biomes, structures, and the spawn point.

### 1.2.2 The Nether
- Height range 0 to 255 with logical height 128. Has a ceiling (an unbreakable-block roof and floor), no skylight, no day and night, and no weather. Time is fixed (the clock concept does not affect light or monsters here).
- Coordinate scale 8: one block travelled in the Nether corresponds to eight blocks in the Overworld (see 1.3.3).
- Sea level for lava is layer 32; the default liquid is lava, the default solid block is Netherrack. Terrain is generated from a multi-noise biome map.
- Ambient light baseline 0.1 (a faint brightness floor so caves are not pitch black) and a warm, orange-brown ambient tone. Fog begins at 10 blocks and ends at 96 blocks, so the view is short and fogged. Skylight level is fixed at 4 for gameplay purposes, with a bluish sky-light tint but no sky-light factor.
- Special rules: water evaporates when placed (it cannot exist as a block); lava flows faster than in the Overworld ("fast lava"); Snow Golems melt; Piglins do not turn into zombified forms here (the zombification rule is off), whereas they do in other dimensions; raids cannot start; beds explode instead of letting the player sleep, and cannot set a spawn point; Respawn Anchors work here (and only here). Dripping dripstone produces lava particles here.
- Monster spawning light rule: block light is irrelevant (a limit of 15, never rejects) and monsters spawn when light is 7 or lower (a fixed threshold of 7).
- Infiniburn: fire on Netherrack and Magma Block never burns out (the Nether's own list contains those two blocks).
- No music set is defined for the Nether in the dimension data itself (music comes from biomes).

### 1.2.3 The End
- Height range 0 to 255 (logical height 256). No ceiling, but the "sky" is a black void with a special end-sky texture; time is fixed (no day-night cycle) and there is no weather (weather is explicitly disabled in the End even though it has skylight).
- Ambient light baseline 0.25 with a pale greenish-grey tone, fog colour a very dark purple-black, sky colour black, sky-light tint a violet with a sky-light factor of 0 (no daylight lighting contribution).
- Coordinate scale 1.
- Hosts the Ender Dragon boss fight (the only dimension where this fight is enabled).
- Terrain: default block End Stone, default liquid is none (air), no mob generation at world-generation time (creatures are placed by feature rules instead of by the generator), sea level 0. The terrain is a set of floating islands with a large central island.
- Beds explode on use; they cannot be slept in or set a spawn point. Respawn Anchors do not work.
- Monster spawn light level is 15 (so monsters spawn in any light), block light limit 0.
- Music: end music with delays of 6,000 to 24,000 ticks (5 to 20 minutes), which immediately replaces whatever else is playing.
- Infiniburn: the unbreakable bottom-layer block plus Netherrack and Magma Block.

### 1.2.4 Special environment types for generator choices
- A "Caves" environment (a variant of the Overworld rules but with a ceiling: the same height range -64 to 319, but treated as having a ceiling, so no weather) and a "Floating Islands" terrain setting (height 0 to 255, sea level -64) exist as data for the single-biome world option. The language data lists them as options named "Caves" and "Floating Islands". The way they are offered in the interface could not be confirmed (see Unverified).
- The Caves noise setting has height 192 starting at layer -64 and sea level 32, with stone as the base block and water as the liquid. Floating Islands uses stone and water with sea level -64.

### 1.2.5 Terrain generator families (summary)
- Standard noise terrain: Overworld, Large Biomes (same dimension, biomes scaled up), Amplified (exaggerated heights), Nether (multi-noise biome source), End (dedicated End biome source with island noise).
- Flat terrain: layers of blocks stacked from the bottom, with one chosen biome.
- Debug terrain: a grid showing every block state.
- All of these are described in 1.10.

## 1.3 Travel between dimensions

### 1.3.1 Ways to change dimension
- Nether Portal: links the Overworld and the Nether in both directions.
- End Portal: links the Overworld to the End (only from the Overworld into the End; the return trip happens through the exit portal in the End).
- End Gateway: teleports within the End (see 1.3.7).
- Commands and respawning can also move a player between dimensions; the general travel rule is that the entity keeps its look direction and momentum as described below.
- All three portal blocks are grouped as "portals" in the game's block classification.

### 1.3.2 Building a Nether Portal
- Frame blocks: Obsidian only. Only Obsidian counts as a valid frame block.
- The frame is a rectangle standing upright; the portal surface lies in a vertical plane that faces either east-west or north-south (two orientations). The frame may be rotated to either orientation.
- Interior size (the opening the portal fills): minimum 2 blocks wide and 3 blocks high; maximum 21 blocks wide and 21 blocks high. With frame blocks included, the smallest portal is 4 wide by 5 tall. The four corner blocks of the frame are probably not required; only the sides, top, and bottom must be Obsidian (inferred).
- The interior must be empty: allowed contents are air and fire blocks (and already-existing portal blocks). Anything else inside invalidates the frame.
- A frame is considered "complete" when the interior fully contains no non-empty blocks and every edge is Obsidian. A frame that already holds portal blocks is not eligible to be lit again.
- Frames can be built in the Overworld and the Nether only (the portal dimension check admits just those two dimensions). Lighting a frame in the End does nothing.

### 1.3.3 Activation
- The portal is activated when a fire block is placed in the interior (by Flint and Steel or Fire Charge, or by fire spreading or a similar ignition). The game checks for a valid empty frame around the fire and, if valid, replaces the entire interior with Nether Portal blocks in a single step.
- The portal blocks are aligned with the frame's orientation. When portal blocks are later damaged or the frame is broken (an adjacent edge block removed or a support missing), the whole portal surface is removed.
- Each Nether Portal block is also a source of a faint swirling sound and purple particles.
- Rule: a rule can disable entering the Nether by portal altogether ("Allow Nether"). Default on.

### 1.3.4 Using a Nether Portal
- An entity overlapping a portal block begins to accumulate "portal time". A player must stay in the portal for a delay before changing dimension: by default 80 ticks (4 seconds) for non-creative players, and 0 ticks for creative players (instant). Both delays are adjustable by rules. Mobs and other non-player entities use no delay (instant).
- If the entity leaves the portal, the accumulated portal time decays by 4 per tick until it reaches 0.
- After a dimension change the entity receives a portal cooldown during which it cannot trigger another portal change: 300 ticks (15 seconds) for ordinary entities, and 10 ticks (0.5 seconds) for players. An entity carrying a passenger takes the cooldown of that passenger if it is a player.
- Entities that carry passengers can use portals only if the corresponding rule allows ("Entities with passengers can use portals", applying to Nether Portals, End Portals, and End Gateways).

### 1.3.5 Linking and coordinate scaling
- Coordinates scale by the ratio of the two dimensions' coordinate scales: entering the Nether from the Overworld divides X and Z by 8; entering the Overworld from the Nether multiplies X and Z by 8. Y is not scaled.
- The scaled target position is clamped to lie inside the destination dimension's world border.
- At the target position the game looks for an existing Nether Portal within a search radius: 16 blocks when the destination is the Nether, and 128 blocks when the destination is the Overworld. If several are found, the closest is chosen. This search finds portals by their registered position markers.
- If none is found, a new portal is created at the target: the game searches outward in a spiral of up to 16 blocks for a suitable location where a frame of 4 wide by 5 tall can stand on solid ground with enough room (the vertical search runs from the lower of the dimension top or lowest layer plus logical height minus 1 down to the lowest layer). If no suitable site exists, a frame and a small platform are forced into place at a height clamped to a safe range (at least layer 70 and kept below the top by a margin; inferred). The created portal is the minimal one (2 by 3 interior framed with Obsidian), and surrounding blocks are cleared as needed. If the target lies outside the world border, creation fails and the entity does not travel.
- The player arrives in the portal's interior, facing out of the portal. The entry offset within the portal is preserved proportionally in width and height and the entity's momentum is rotated to match the portal orientation.
- Nether Portal pigmen: in the Overworld, random ticks on Nether Portal blocks can spawn a Zombified Piglin above the portal. Conditions: monsters are allowed to spawn, difficulty is not Peaceful, a player is close enough for spawning, and a random roll of 2,000 is lower than the numeric difficulty (Easy 1, Normal 2, Hard 3). The new piglin immediately receives a portal cooldown. This works only in dimensions where the portal-spawns-piglins rule is on (the Overworld).

### 1.3.6 The End Portal
- An End Portal is normally formed by a ring of End Portal Frame blocks each holding an Eye of Ender, as generated in Strongholds; the portal blocks fill a 3 by 3 interior (inferred from general knowledge, the frame logic was not read).
- Stepping into an End Portal block from the Overworld sends the entity to the End; arriving there places the entity at a fixed arrival point: coordinates (100, 50, 0), on a generated 5 by 5 Obsidian platform just below with clear air above it (the platform is regenerated each time; inferred height of three blocks of clearance).
- Entering an End Portal while in the End returns the entity to the world: players go to their respawn point (or the world spawn point), after the ending sequence where applicable; other entities go to the spawn location. The coordinate scale is not applied (both dimensions have scale 1).
- End Portal blocks are not solid; entities pass through them.
- The same cooldown rules as 1.3.4 apply.

### 1.3.7 The End Gateway
- End Gateway blocks appear in the End after each Ender Dragon is defeated, ringing the central island. Each is linked to an exit point on the outer islands; entering one transports the entity to that exit (landing about 10 blocks above the surface at the destination, or at the exact stored position when marked for exact teleportation).
- A gateway is "spawning" (animating) for 200 ticks (10 seconds) after it is created and cannot be used during that time. After an entity uses a gateway, it cools down for 40 ticks (2 seconds) before it can be used again. The gateway also pulses an attention beam every 2,400 ticks (2 minutes).
- If a gateway has no stored exit, the game searches for one on the outer islands and creates the exit-side gateway there.

## 1.4 The clock, day, and night

### 1.4.1 Clock model
- Time is kept by named clocks. Two clocks exist: the Overworld clock and the End clock. Every dimension type names a default clock: the Overworld types (including the Caves variant) use the Overworld clock, the End uses the End clock, and the Nether has no default clock (commands that need a clock report an error for it).
- Each clock stores a count of total ticks (starting at 0 when a world is created, inferred), a fractional partial tick, a speed rate (default 1.0 means one clock tick per game tick), and a paused flag.
- Timelines read the clock and drive environment properties and game rules. The Overworld timelines are: the day cycle, the moon phase cycle, and an early-game timeline. Villager scheduling applies in all dimensions. The End and Nether have only the universal timeline set.
- A game rule ("Advance time of day") toggles whether clocks advance; when off, the clocks stop. The time rate and the pause state of each clock can also be changed per clock with commands. The time command can: query the clock in ticks, query the game time, set a clock to an absolute tick count, advance it by a number of ticks, move it to a named marker, pause it, resume it, or change its speed (a multiple of normal speed).
- Sleeping moves the Overworld clock to the next occurrence of its wake-up marker (tick 0 of a day).

### 1.4.2 Day length and named times
The day cycle repeats every 24,000 ticks (20 minutes).

| Marker | Tick in day | Time |
|---|---|---|
| Wake up from sleep | 0 | start of the day cycle (dawn) |
| Day | 1,000 | 50 s |
| Noon | 6,000 | 5 min |
| Night | 13,000 | 10 min 50 s |
| Midnight | 18,000 | 15 min |
| Village siege roll | 18,000 | 15 min |

The commands "day", "noon", "night", and "midnight" set the Overworld clock to these ticks. The village siege marker is used by the siege event for villages (see raid and villager sections).

### 1.4.3 Phases and what changes
All values below are interpolated linearly between keyframes (except where noted).

- Sky light level (multiplies the base level of 15): full (1.0) from tick 133 to tick 11,867; falls to 0.2667 (about 4 light levels) at tick 13,670; stays there until tick 22,330; rises back to 1.0 at tick 24,133 (i.e. tick 133 of the next day). So full daylight lasts roughly ticks 133 to 11,867; dusk takes about 1,800 ticks; deep night is ticks 13,670 to 22,330; dawn takes about 1,800 ticks.
- Sky colour: white (multiplier) in the day and black at night, with the same keyframe times as the sky light level (multiplies the base sky colour).
- Fog colour: white by day, a very dark blue-grey at night, same keyframes.
- Cloud colour: white by day, dark blue-grey at night, same keyframes.
- Sky-light colour and factor (the tint and strength of the light cast by the sky): full white and 1.0 from tick 730 to 11,270; fall to a bluish tint (rgb 7a7aff) and factor 0.24 by tick 13,140; hold until tick 22,860; return to white and 1.0 by tick 24,730 (tick 730 of next day).
- Sunrise and sunset glow: a coloured band along the horizon that is orange to yellow around dusk (ticks about 11,270 to 14,192) and again around dawn (about 21,807 to 24,071); it has a keyframe list of about 35 colour steps with low opacity (strongest alpha near ticks 71 and 11,929 to 13,252).
- Stars: brightness 0 from tick 627 to 11,373; rising through 0.016 (11,732), 0.044 (11,959), 0.143 (12,399), 0.258 (12,729) to 0.5 at 13,228; held at 0.5 until 22,772; fading through 0.364 (23,032), 0.225 (23,356), 0.101 (23,758), 0.037 (tick 92 of next day) to 0 at 627. Rain and thunder force star brightness to 0.
- Sun and moon travel: the sun makes one full rotation per day with the moon opposite it. The sun is overhead at noon (tick 6,000) and the moon is overhead at midnight (tick 18,000). The motion uses a smooth easing curve rather than constant speed, with the sun and moon each spending a bit longer near the horizon (as shown by the easing parameters 0.362, 0.241, 0.638, 0.759).
- Hostile undead burning in daylight: the "monsters burn" condition is true from tick 23,460 through the day to tick 12,542, and false during night (12,542 to 23,460). Entities that burn in daylight are Skeleton, Stray, Wither Skeleton, Bogged, Zombie, Zombie Horse, Zombie Villager, Drowned, Zombie Nautilus, and Phantom. Burning in daylight still requires them to be exposed to the sky and not protected by headgear or water (inferred; see Unverified).
- Bees stay in their hive from tick 12,542 to 23,460 (and also whenever it rains or storms).
- Creaking activity, Eyeblossom flowers being open, and firefly bush night sounds: active from tick 12,600 to 23,401 (night).
- Cat morning gift chance: stepwise value 0 until tick 362 and 0.7 from tick 23,667 (the window when sleeping players wake and cats may bring gifts); the chance is expressed as a maximum with other modifiers.
- Turtle egg hatching: the hatch chance is 1.0 between ticks 21,062 and 21,905 (dawn), and 0.002 at all other times.
- Pillager patrols: cannot spawn until the Overworld clock has passed 120,000 ticks (5 in-game days, 100 minutes); after that they can.

### 1.4.4 Villager daily schedule (applies in every dimension)
- Adult villagers: idle from tick 10, work from tick 2,000, meet at the village centre from tick 9,000, idle again from 11,000, and rest (go to bed) from tick 12,000.
- Baby villagers: idle from tick 10, play from tick 3,000, idle from 6,000, play again from 10,000, rest from 12,000.

### 1.4.5 Is it day or night?
- "Bright outside" is true when the dimension has no fixed time and the current sky darkening is below 4. "Dark outside" is true when the dimension has no fixed time and it is not bright outside. The Nether and the End have fixed time, so they are never bright or dark in this sense.
- Sky darkening is 15 minus the current sky light level (rounded down), where the sky light level includes the weather adjustments in 1.5.4. At full night it is 11; in the middle of a normal day it is 0. In a thunderstorm during the day it is about 5, which counts as dark (hence sleeping during a thunderstorm is allowed).

## 1.5 Weather

### 1.5.1 Where weather exists
Weather applies only to dimensions that have skylight, have no ceiling, and are not the End. In practice that is the Overworld only. The Nether, the End, and the Caves variant never have weather. Weather is advanced only if the "Update weather" game rule is on.

### 1.5.2 States
Three states exist, tracked by two independent flags and countdowns:
- Clear: not raining.
- Rain: raining, not thundering. In cold places this is snowfall instead of rain (see 1.5.5).
- Thunderstorm: raining and thundering together. Thunder counts only while it is also raining; lightning needs both.

### 1.5.3 How weather starts and ends
- Each of rain and thunder has its own countdown that ticks down by one each game tick. When a countdown reaches zero the flag flips and a new countdown is chosen.
- Rain: when rain ends, the clear delay before the next rain is a random integer between 12,000 and 180,000 ticks (10 minutes to 2 hours 30 minutes, uniformly). When rain starts, it lasts a random 12,000 to 24,000 ticks (10 to 20 minutes).
- Thunder: the delay before the next thunder is a random 12,000 to 180,000 ticks; once started, it lasts a random 3,600 to 15,600 ticks (3 to 13 minutes). Because the two timers are independent, thunder can be "on" while no rain is falling; the sky is then clear and no lightning or darkening occurs, since both are needed.
- A "clear weather" timer exists: while it is above zero it counts down each tick and holds rain and thunder off (inferred).
- Fading: the displayed rain level and thunder level change by 0.01 per tick toward 1 (starting) or 0 (stopping), so a full fade takes 100 ticks (5 seconds). Both levels are clamped to the range 0 to 1 and are sent to players when they change. When the rain flag itself flips, all players are informed of start or stop.
- Weather commands: the weather command sets clear, rain, or thunder (the latter means rain and thunder), with an optional duration.
- Sleeping: when enough players sleep to skip the night, the clock moves to the wake-up marker and, if it is raining at that moment and the weather rule is on, the whole weather cycle is reset to clear.
- A newly loaded world restores any in-progress weather at full intensity.

### 1.5.4 Effects of weather on light, sky, and sound
- Rain: sky light level is blended toward 4 with a blend factor of 0.3125 (so at midday sky light drops from 15 to about 11.6, and the sky darkening is 3, which is still "bright outside"). Thunder: the same blending with a factor of 0.52734375 (midday sky light about 9.2, darkening 5, which is "dark outside"). The blend is scaled by the current rain or thunder level.
- Sky colour blends toward grey (by 0.6 at the strongest rain, 0.94 in thunder), fog colour is multiplied by a darker tone (rain: red 1.0, green 0.5, blue 0.5 multiplied toward 0.6; thunder: down to 0.25 and 0.3), and cloud colour blends toward grey (0.24 for rain, 0.095 for thunder). The sky-light tint is blended toward the night tint (0.3125 rain, 0.52734375 thunder) and the sky-light factor toward 0.24 on the same scale. Sunrise and sunset glow is dimmed in the same way, and stars are forced to 0 brightness.
- Bees stay in hive during rain.

### 1.5.5 Precipitation, snow, and ice
- Whether a spot receives rain, snow, or nothing depends on its biome and height: a biome may have no precipitation at all (deserts and similar); otherwise the spot is "snow" if its temperature is below 0.15 and "rain" if it is 0.15 or above. The temperature is the biome's base temperature (possibly modified by the biome's temperature modifier), and above 17 blocks over sea level it drops with height: for each block above (sea level + 17) the temperature is reduced by 0.05 divided by 40 times (a smooth noise value times 8 plus the height above that threshold), so mountain tops are colder.
- Rain and snow reach only blocks that are exposed to the sky (the highest motion-blocking block above the column decides): anything beneath a roof is not rained on.
- Every game tick, in every loaded chunk of a weather-capable dimension, there is a 1 in 48 chance that one random column of the chunk is processed for ice and snow (inferred from program logic). For that column:
  1. If the biome there is cold enough to freeze (temperature below 0.15) and the surface block is a still water source block, block light there is below 10, and the water is not surrounded on all four horizontal sides by other water (so only edges freeze), the water turns into Ice. This happens regardless of rain.
  2. If it is raining there, and the precipitation type is snow, and the snow accumulation rule allows it (a maximum number of snow layers between 0 and 8, default 1; a value of 0 disables snow accumulation): a Snow layer is placed on the surface block, or an existing Snow block gains one layer, up to the lesser of the rule value and 8. Entities standing in the spot are pushed up when the layer is added.
  3. If it is raining there with rain or snow precipitation, the block at the spot gets a precipitation notification, which lets cauldrons (Cauldron, Water Cauldron, Lava Cauldron, Powder Snow Cauldron) and similar blocks react (exact fill rates not verified).
- Rain extinguishes fire: while it is raining, a Fire or Soul Fire block adjacent (or at) a spot that is rained on has a chance on each of its ticks to be removed, equal to 0.2 plus 0.03 times the fire's age (age 0 to 15). Fire normally ticks every 30 to 39 ticks (30 plus a random 0 to 9). Fire on an infiniburn base never ages out but can still be extinguished by rain (inferred).
- Rain also moistens farmland and affects other plant blocks through their own rules (covered with the blocks), and influences mob behaviour such as bees and some villagers.

### 1.5.6 Thunder and lightning
- During a thunderstorm, each tick each loaded chunk has a 1 in 100,000 chance of a lightning strike attempt, but only when it is also raining.
- Target selection: pick a random position in the chunk and find the top block. A Lightning Rod (any of the eight variants: unoxidised, exposed, weathered, oxidised, and the four waxed ones) within 128 blocks takes priority and the bolt strikes just above it. Otherwise, living entities within 3 blocks horizontally of the position and under open sky are candidates and one is chosen randomly; the bolt lands there (raised by 2 if the entity is at the very bottom of the world). Otherwise the strike lands at the top surface position.
- The strike is only valid if it is actually raining at that position.
- Skeleton trap: just before the bolt, if mob spawning is enabled and a random double is less than 0.01 times the local effective difficulty, and the block below the target is not a Lightning Rod, a Skeleton Horse trap is spawned (a horse already set as a trap, adult age) at the point.
- The bolt itself is a Lightning Bolt entity, which burns and damages things in a short radius (damage radius 3, detection radius 15 for effects such as charged creepers and conversions). Its other effects are described in the mob sections.
- Thunder also darkens the sky (see 1.5.4) and changes the monster spawn light test (see 1.7.2).

## 1.6 Sleeping and time skipping

### 1.6.1 Who can sleep
- A player can use a bed only if the bed rule of the current dimension allows it: Overworld beds can be slept in only when it is dark outside (night, or a thunderstorm). The refusal message says you can sleep only at night or during thunderstorms.
- Other refusal messages: the bed is obstructed; the bed is too far away; and "you may not rest now; there are monsters nearby" when hostile creatures are close.
- In the Nether and the End a bed explodes when used and cannot set the respawn point.

### 1.6.2 Skipping the night
- The percentage of players who must be sleeping to skip the night is a game rule, default 100 percent. At least one sleeping player is always required (the needed count is the ceiling of the percentage times the number of active players, at least 1). Spectators are not counted.
- The night is skipped only when enough players are asleep and enough of them are "deeply" asleep (have been in bed long enough; the long-sleep count uses the same required number).
- When the condition is met and the clock-advance rule is on, the Overworld clock moves to its next wake-up marker (tick 0 of the following day) and all players are woken. If it was raining and the weather rule is on, weather is reset to clear.
- Sleeping players are announced to the others, and the sleeping player list is updated each tick.

### 1.6.3 Beds and respawn
- Ordinary beds in the Overworld set the respawn point. A Straw Bed never sets it and is destroyed when the player leaves it. In the Nether and End no bed sets the respawn point; Respawn Anchors work only in the Nether.

### 1.6.4 "Dark enough to sleep"
Sleeping requires that sky darkening is at least 4 (see 1.4.5), which covers all of normal night and thunderstorms in daytime.

## 1.7 Light

### 1.7.1 Light levels and propagation
- Light is measured in 16 levels, 0 (darkness) to 15 (brightest).
- There are two independent light layers per block position: block light (from light-emitting blocks) and sky light (from the open sky). The brightness used for gameplay at a position is the greater of the two (with sky light reduced by the current sky darkening).
- Spread: light travels block to block in the six directions. Each step reduces the level by 1, and by more if the block entered is not fully transparent. The minimum reduction per step is 1 (so a source of level N lights blocks up to N minus 1 blocks away through open air).
- Sky light: in dimensions with skylight, open sky provides level 15 straight down through transparent blocks without loss until a block that reduces light is met; it then spreads sideways with a loss of 1 per block. Dimensions without skylight (the Nether) have no sky light layer; their gameplay sky light level attribute is 4.
- Light-blocking: opaque blocks stop light entirely; some transparent blocks (for example liquids, leaves, ice) reduce it by their own opacity values (opacity values per block are listed with each block).
- Light emitted by individual blocks (Torch, Lantern, Glowstone, Lava, and so on) is listed with the blocks.

### 1.7.2 Where light matters
- Monster spawning (natural spawning): a hostile creature can spawn at a location only if:
  1. The sky light there is not greater than a random integer from 0 to 31 (a sky light of 15 passes about 53 percent of the time; this check is applied first).
  2. The block light there is not above the dimension's block-light limit: 0 in the Overworld (any block light at all prevents spawning, effectively requiring block light 0) and in the End; 15 in the Nether (no limit).
  3. The local brightness (the larger of block light and sky light after sky darkening; during a thunderstorm the sky darkening is taken as 10) must be at most a number drawn from the dimension's spawn light level: in the Overworld a uniform random integer from 0 to 7 inclusive (so the chance falls as brightness rises: brightness 0 always passes, brightness 7 passes with probability 1 in 8); in the Nether the fixed number 7; in the End the fixed number 15.
  Spawn reasons that ignore light requirements (such as spawners and events) bypass these checks.
- Plant growth: many plants require a minimum light level to grow (covered with the plants).
- Ice melting and ice formation: ice forms only where block light is below 10 and snow only where it is also dark enough (see 1.5.5).
- Undead burning in daylight requires sky exposure at the right time of day (see 1.4.3).
- Some blocks and creatures (mushrooms, bats, and so on) have their own light rules, described with them.

### 1.7.3 Darkness effects
- In the Overworld there is no ambient light baseline (0), so unlit areas are genuinely dark. The Nether has a faint baseline (0.1) and the End a stronger one (0.25).
- Darkness itself does not damage the player; its effects are enabling monster spawns, restricting plant growth, and permitting sleep.
- Ambient visual light colours per dimension: a very dark neutral grey for the Overworld, a warm dark brown for the Nether, and a greyish green for the End.

## 1.8 Sky and celestial bodies

### 1.8.1 Overworld sky
- The sun and the moon rotate once per day (see 1.4.3). The sun is visible during the day, the moon at night.
- Stars become visible at dusk and reach brightness 0.5 at night; they are invisible in daylight and in rain.
- The cloud layer floats at height 192.33 with a white colour at day and a dark blue-grey at night.
- Sunrise and sunset colour a band of the horizon.

### 1.8.2 Moon phases
- The moon has 8 phases and cycles every 192,000 ticks (8 in-game days, 2 hours 40 minutes): full moon (day 0 of the cycle), waning gibbous (day 1), third quarter (day 2), waning crescent (day 3), new moon (day 4), waxing crescent (day 5), first quarter (day 6), waxing gibbous (day 7). Each phase lasts one full day cycle (24,000 ticks), changing at the start of the day cycle.
- Gameplay effect: the chance of Slimes spawning on the surface in swamp-type conditions depends on the phase: 0.5 at full moon, 0.375 at waning gibbous and at waxing gibbous, 0.25 at third quarter and first quarter, 0.125 at waning crescent and waxing crescent, and 0.0 at new moon.

### 1.8.3 The End sky
- A fixed starry void sky box with dark purple-black fog; no sun, moon, or weather.

### 1.8.4 The Nether
- No sky is shown (a closed ceiling world); fog replaces it.

## 1.9 The world border

- The border is a square region centred on a point (default centre 0, 0). Entities and generation outside it are restricted; players that cross it take damage, and portal destinations are clamped inside it.
- Default settings: centre at 0, 0; size 59,999,968 blocks (the maximum); damage 0.2 health per block of distance outside the safe zone, per second; safe zone buffer 5 blocks; warning distance 5 blocks; warning time 300 (stored in ticks, equivalent to 15 seconds, inferred).
- Settings via the border command: set centre; set size directly or over a given number of seconds (growing or shrinking; the status is Growing, Shrinking, or Stationary); add to size; set damage per block; set damage buffer; set warning distance; set warning time. Limits: the size must be at least 1 block and at most 59,999,968; the centre must be within 29,999,984 blocks of the origin on each axis.
- Entities outside the border by more than the damage buffer take damage proportional to how far outside they are. A death from this reads as leaving the confines of the world.
- The border is checked when computing safe locations for portals and when placing structures (feature generation stops at the border, inferred).

## 1.10 World creation

### 1.10.1 Options on the creation screen
The creation screen has three tabs: Game, World, and More.
- World name (default "New World"; a unique folder is chosen automatically).
- Game mode: Survival (default), Creative, Hardcore, plus Adventure and Spectator being available after creation. Survival: gather resources, craft, gain levels, health and hunger. Creative: unlimited resources, flying, instant block breaking, cannot be hurt by monsters, and cheats are enabled by default. Hardcore: Survival locked at Hard difficulty with one life (the player cannot respawn after dying); selecting it sets difficulty to Hard and locks it. Adventure (existing-world mode): like Survival but blocks cannot be added or removed. Spectator: look but do not touch.
- Difficulty: Peaceful (no hostile mobs, only some neutral mobs, hunger does not deplete, health regenerates), Easy (hostile mobs deal less damage, hunger can reduce health only down to 5 hearts), Normal (default; standard damage, hunger can reduce health down to half a heart), Hard (more damage, hunger can drain all health). Difficulty can be changed later and can be locked; locking is permanent.
- Allow Cheats (also called Allow Commands): permits commands; default off for Survival and on for Creative.
- Game rules: the full set of rules can be edited before creation.
- Data packs: selectable packs; the built-in optional ones are Update 1.20, Update 1.21, Winter Drop (content update packs), and the experimental ones: Bundles, Locator Bar, Minecart Improvements, Redstone Experiments, and Villager Trade Rebalance. Worlds that enable experimental content show a warning, and experiments cannot be turned off after creation.
- Experiments screen with a note that experiments are potential features that may break.
- World tab: World Type, Seed, Generate Structures (villages, shipwrecks, and similar), Bonus Chest (a starting chest of items near spawn), and a Customize button for types that allow it.
- Seed: any text or number; if left blank, a random seed is chosen. The seed determines terrain, biome layout, and structure placement. A command can print the seed.

### 1.10.2 World types (presets)
| Type | Overworld terrain | Notes |
|---|---|---|
| Default (normal) | Standard noise terrain, multi-noise biomes | Nether and End also standard |
| Superflat | Flat layers (see 1.10.3), plains biome by default, no features and no lakes, structures limited to Strongholds and Villages | Nether and End remain standard terrain |
| Large Biomes | Standard terrain with biome noise scaled up | Nether and End standard |
| Amplified | Standard biomes with exaggerated height terrain (the info line notes it is "just for fun" and needs a powerful computer) | Nether and End standard |
| Single Biome | Standard terrain with a single fixed biome (plains by default), chosen via a biome picker with search; Caves and Floating Islands are listed as terrain variants in the language data | Nether and End standard |
| Debug Mode | Every block state displayed on a grid; fixed Creative mode with cheats (inferred) | Nether and End standard |
| Flat All Dimensions | Flat terrain in every dimension: Overworld is a Desert biome with 1 unbreakable bottom-layer block layer and 67 Sandstone layers; the Nether is Basalt Deltas with 1 unbreakable bottom-layer block and 3 Basalt; the End is the End biome with 1 unbreakable bottom-layer block and 3 End Stone. No features, no lakes | Appears only as a data preset |

- Flat generators list their layers bottom to top. The world-type interface allows loading presets, editing layer height and material, and removing layers.

### 1.10.3 Superflat presets
Each preset sets biome, whether features and lakes generate, a list of layers from bottom to top (block and thickness), and which structures may generate.

| Preset | Biome | Layers bottom to top | Features | Lakes | Structures |
|---|---|---|---|---|---|
| Classic Flat | Plains | unbreakable bottom-layer block 1, Dirt 2, Grass Block 1 | no | no | Villages |
| Tunnelers' Dream | Windswept Hills | unbreakable bottom-layer block 1, Stone 230, Dirt 5, Grass Block 1 | yes | no | Mineshafts, Strongholds |
| Water World | Deep Ocean | unbreakable bottom-layer block 1, Deepslate 64, Stone 5, Dirt 5, Gravel 5, Water 90 | no | no | Ocean Ruins, Shipwrecks, Ocean Monuments |
| Overworld | Plains | unbreakable bottom-layer block 1, Stone 59, Dirt 3, Grass Block 1 | yes | yes | Villages, Mineshafts, Pillager Outposts, Ruined Portals, Strongholds |
| Snowy Kingdom | Snowy Plains | unbreakable bottom-layer block 1, Stone 59, Dirt 3, Grass Block 1, Snow layer 1 | no | no | Villages, Igloos |
| Bottomless Pit | Plains | Cobblestone 2, Dirt 3, Grass Block 1 | no | no | Villages |
| Desert | Desert | unbreakable bottom-layer block 1, Stone 3, Sandstone 52, Sand 8 | yes | no | Villages, Desert Pyramids, Mineshafts, Strongholds |
| Redstone Ready | Desert | unbreakable bottom-layer block 1, Stone 3, Sandstone 116 | no | no | none |
| The Void | The Void | a single layer of air | yes | no | none |

- The default Superflat world is the Classic Flat style: unbreakable bottom-layer block 1, Dirt 2, Grass Block 1 in a Plains biome, with Strongholds and Villages enabled.
- Flat worlds place the spawn on top of the layers; the Void preset produces a world with no ground.

### 1.10.4 Dimension composition of every preset
Every preset defines three dimensions: Overworld, Nether, and End. Unless stated otherwise the Nether uses the Nether noise terrain with the Nether multi-noise biome source and the End uses the End noise terrain with the End biome source. The Overworld dimension type is the standard Overworld type in every preset.

### 1.10.5 Game rules relevant to this section
(defaults in parentheses)
- Advance time of day (on); Update weather (on); Allow Nether (on); Player's Nether Portal delay in non-creative mode (80 ticks) and in creative mode (0 ticks); Entities with passengers can use portals (see rule text); Random tick speed (3); Sleep percentage (100); Snow accumulation height (1, range 0 to 8); Respawn location radius (10); Spawn chunk radius (affects how many chunks near the Overworld spawn stay loaded); Spawn monsters (on); Spawn mobs (on); Spawn phantoms (on); Spawn pillager patrols (on); Spawn Wandering Traders (on); Spawn Wardens (on); Fire spread radius (128 blocks around a player in which fire may spread; minus one means unlimited); Tick fire away from players; Fall damage, fire damage, freeze damage, drowning damage (all on); Do raids (on); Mob griefing (on); Keep inventory (off); Immediate respawn (off); Locator bar (on).

## 1.11 Interactions summary

- A thunderstorm in the Overworld: darkens the sky to level 5 darkening, allows sleeping, makes monsters spawn at higher brightness, strikes lightning at 1 in 100,000 per chunk per tick, can spawn Skeleton Horse traps, and keeps bees home.
- Rain: extinguishes fire, fills cauldrons, moistens farmland, adds snow layers in cold biomes (if accumulation is on), and keeps bees in hive.
- Night: allows sleeping; undead stop burning; Creakings become active; Phantoms and other night mobs follow their own rules (covered elsewhere).
- Nether travel: eight-to-one horizontal compression, portal linking within 16 blocks (to the Nether) or 128 blocks (to the Overworld), creation of a new portal if none is found.
- Fixed-time dimensions (Nether, End) have no day cycle or weather, but their light rules differ (Nether threshold 7, End threshold 15).

## Unverified

- The initial clock value for a new world (assumed 0, from the clock's default state).
- How the Caves and Floating Islands terrain variants and their dimension types are offered in the creation interface; only their data and display names were confirmed.
- The exact fallback placement rules when a Nether Portal cannot find a free site (the minimum height 70 and bottom margin are from constants but their precise use is inferred), and the exact shape of the generated platform.
- The exact layout of the End arrival platform (5 by 5 Obsidian, clearance height) beyond the stated constants; the arrival coordinates (100, 50, 0) were read directly.
- The 1 in 48 per-chunk per-tick frequency of the ice and snow check, and the precise conditions inside it, are inferred from program logic.
- The exact conditions for undead daylight burning (sky exposure, helmets, water) and the rain-and-thunder overrides of the monsters-burn condition.
- The precise light opacity of each transparent block and the exact rule for sky light passing through leaves and water.
- Whether the warning time of 300 in the border defaults is in ticks (inferred) or seconds.
- Cauldron fill rates and farmland moisture effects of rain (not read).
- The effect of the gateway attention beam and the exact exit-finding algorithm for End Gateways.
- Which game rule defaults beyond those named were confirmed (only the ones listed here were read directly).


# 2 Terrain Generation: Noise, Biomes, Ores, Vegetation, and Caves

This section describes how the game builds the natural world: the shape of the ground, the biome map, the materials at each depth, ore, caves, and every natural feature placed on top. Structures (villages, temples and so on) belong to another section. The game runs at 20 ticks per second, so 1 second is 20 ticks and one day is 24000 ticks (20 minutes). Few values here are times; where a value is in ticks, seconds are given too.

Conventions used below. "Y" is the vertical coordinate. "Chunk" is a 16 by 16 column of blocks. A "weighted choice" picks one option with probability proportional to its weight. A "triangular range" is a random height that is most likely at the middle of the range and unlikely at the ends. A "uniform range" is equally likely anywhere in the range. All ranges are inclusive.

## 2.1 The overworld frame

### 2.1.1 Dimensions of the overworld
- The overworld extends from Y -64 (lowest block) up to Y 319 (highest block): 384 blocks tall, in 24 sections of 16.
- Sea level is 63. Open space below that height that the terrain leaves empty is filled with water, so the top water block is at 62 and the water surface sits at 63 (inferred).
- The default solid material is Stone and the default fluid is Water.
- Terrain density is sampled on a grid whose cells are 4 blocks wide horizontally and 8 blocks tall, and smoothly interpolated between sample points.
- The unbreakable bottom-layer block (the one the game never lets players break) fills the bottom: at Y -64 it is certain, and the probability falls off in a gradient so that none is left at Y -59 and above (a 5-block ragged layer, Y -64 to -60).
- Between Y 0 and Y 8 Stone turns into Deepslate by a vertical gradient: certain Deepslate at Y 0 and below, certain Stone at Y 8 and above, ragged in between.

### 2.1.2 World presets
The world creation screen offers these presets, all using the same three dimensions unless stated:
- Default: the full noise-based overworld described here.
- Large Biomes: same terrain rules but the climate noises are stretched (every climate noise starts 2 octaves lower, so features are 4 times wider).
- Amplified: same biome map but with a more extreme terrain height curve (taller mountains, deeper valleys); the surface density formula is the same shape with a steeper offset and factor table.
- Single Biome: the default terrain with Plains everywhere.
- Superflat: flat generation with no natural features and no lakes. Default layers from bottom: 1 unbreakable bottom-layer block, 2 Dirt, 1 Grass Block, biome Plains. Other flat presets exist: Classic Flat, Desert, Overworld (with features), Redstone Ready, Snowy Kingdom, The Void, Tunneler's Dream, Water World, Bottomless Pit.
- Debug: shows every block state on a grid.
- A Flat variant for all dimensions exists (Desert biome, 1 unbreakable bottom-layer block plus 67 Sandstone in the overworld).
- Two other noise settings exist for special use: a "caves" variant (192 tall, from Y -64, sea level 32) and a "floating islands" variant (256 tall, from Y 0, sea level -64).

## 2.2 Noise fields

Terrain and biomes are driven by smooth random noise fields ("noises"). Each is built from several octaves; the first octave has a given wavelength, and each later octave is half as wide. Every field is evaluated on world coordinates that are first warped by a small "offset" noise (a shift of up to about a block or so per axis) so that boundaries are not straight.

### 2.2.1 Climate noises
These five fields are sampled at one quarter of the horizontal block scale (so a field with first-octave size 512 spans about 2048 blocks) and are independent of height:
| Field | Octaves (first octave wavelength exponent) | Role |
|---|---|---|
| Continentalness | 9 octaves, first 2^9 (512 units) | ocean versus land; very low = ocean, high = deep inland |
| Erosion | 5 octaves, first 2^9 | flatness: low = mountainous, high = flat |
| Ridges ("weirdness") | 6 octaves, first 2^7 | creates ridge lines and valleys; also chooses biome variants |
| Temperature | 6 octaves, first 2^10 | hot versus cold |
| Vegetation (humidity) | 6 octaves, first 2^8 | dry versus wet |
- In Large Biomes, continentalness and erosion use first octaves 2^11, temperature 2^12, vegetation 2^10 (each 4 times wider).
- The "peaks and valleys" (folded ridges) value is derived from ridges: take the absolute value of ridges, subtract two thirds, take the absolute value, subtract one third, multiply by -3. It is 1 at |ridges| = 2/3 (a peak line), 0 at |ridges| = 1/3 and 1, and -2 at ridges = 0 (the bottom of a valley); the terrain curves use this folded value.
- Named bands of the folded value: valley up to 0.05, low 0.05 to 0.2667, mid 0.2667 to 0.4, high 0.4 to 0.5667, peak above 0.5667.

### 2.2.2 Other terrain noises
- Jagged noise (16 octaves, sampled 1500 times wider horizontally) adds sharp roughness to mountain tops.
- A fine 3D "base" noise (blended noise: horizontal scale 0.25 with factor 80, vertical scale 0.125 with factor 160) gives small hills, overhangs, and the ragged 3D look. It is the only 3D-varying part of the overall shape.
- Surface noises: surface depth (3 octaves, first 2^6), a secondary surface noise, a swamp noise, patch noises for Coarse Dirt, ice and packed ice, gravel, calcite, and powder snow. Their thresholds are used by surface rules (2.7).
- Cave noises (2.9) and ore-vein noises (2.8.3).

## 2.3 Shaping the terrain

### 2.3.1 Terrain height from climate
The ground height at a column comes from three lookup curves, each driven mainly by continentalness, erosion, and peaks and valleys:
1. Offset: shifts the surface up or down. The final offset is -0.50375 plus a curve value.
2. Factor: how steeply density changes with height (low factor = tall, steep features).
3. Jaggedness: extra roughness added at mountain tops.

Offset curve by continentalness (before erosion adjustments):
| Continentalness | Curve value | Meaning |
|---|---|---|
| -1.1 | 0.044 | extreme ocean edge |
| -1.02 to -0.51 | -0.2222 | deep ocean floor |
| -0.44 to -0.18 | -0.12 | shallow ocean / continental shelf |
| -0.16 to -0.1 | depends on erosion and peaks and valleys | coast |
| 0.25 | depends on erosion and peaks and valleys | inland |
| beyond | tables for far inland up to very high ground | |
- At the coast (-0.16), with high erosion (0.7) the land lies slightly below sea level (-0.03 to 0); with low erosion (-0.85) it rises from -0.09 to +0.69 along the peaks and valleys axis.
- Inland (0.25) with the lowest erosion (-0.85) the curve goes from 0.20 at valleys through 0.72 to 1.23 at peaks; with high erosion (0.2 and above) land is nearly flat (curve values near 0 to 0.1).
- The depth gradient is separate: it runs from +1.5 at Y -64 to -1.5 at Y 320 and is added to the offset, so density naturally falls with height.

Factor curve: far ocean 3.95 at continentalness -0.19; at the coast and inland most climate cells give 6.25 to 6.3 (smooth ground), dropping to about 2.67 at narrow ridge strips (erosion -0.5 and -0.1) and to 0.625 or 1.37 to 1.56 on steep high-ridge, low-erosion mountain slopes at high continentalness. Inland values taper from 6.3 to 5.47, 5.08, then 4.69 as continentalness rises from -0.1 to 0.06 (so far inland land can be steeper).

Jaggedness curve: 0 at and below continentalness -0.11 (no jagged peaks in ocean or coast). Between 0.03 and 0.65 inland it appears only where erosion is very low (-1.0 to -0.375) and peaks and valleys is high: values 0.3 to 0.63 at the ridge centre, 0.15 to 0.315 at slightly higher erosion; elsewhere 0.

### 2.3.2 The density formula
A position is solid if the final density is above zero.
1. Base shape ("sloped cheese"): (depth + offset-driven term + jaggedness times a half-scaled jagged noise) multiplied by the factor; negative values are shrunk to a quarter (inferred); then multiplied by 4; then the fine 3D base noise is added.
2. Bottom and top bias: from Y -64 to Y -40 the density is blended from a strongly solid constant (0.1171875) into the formula. From Y 240 to Y 256 it is blended into a strongly empty constant (-0.078125). Nothing is solid above about Y 256 by this bias.
3. Cave carving by density: where the shape value is below 1.5625 the terrain uses the shape or the "cave entrances" function, whichever is lower (times 5). Where the shape is above that (deep inside solid ground) caves are made by the cheese, layered, spaghetti, pillar, and noodle functions (2.9.1).
4. The result is multiplied by 0.64, squeezed to a gentle range, and combined with the noodle-cave function and with structure terrain adaptation (a feature that bends terrain near some structures).

### 2.3.3 The preliminary surface
The game finds a "preliminary surface level" per column by searching downward from a computed upper bound (clamped between Y -40 and Y 320) for the highest point where a simplified density is solid. It is used for: aquifers, deciding when surface rules run, and a few features.

## 2.4 Water, lava and aquifers
- Where no aquifer applies, empty space at or below sea level (63) is water. Below Y -54 empty space in "global" fluid is lava instead of air or water, so carved or empty areas near the bottom contain lava lakes.
- Aquifers are local pockets of fluid underground. They are arranged on a jittered grid with cell spacing 16 horizontally and 12 vertically. Each aquifer gets a fluid level: either water or lava (lava preferred deep, controlled by a lava noise), with its own height. Neighbouring aquifers are blended using their distances; separating "barrier" noise creates thin walls of stone, and the fluid level spreads and flooded fraction come from two more noises. This yields underground lakes of water and lava, and dry caves.
- An exclusion rule cancels aquifers where erosion is below -0.225 and depth above 0.9 (this is the deep dark region, kept dry).
- Caves that reach the surface below sea level fill with water.

## 2.5 Where each biome appears

### 2.5.1 Climate parameters
Every biome entry has: temperature, humidity, continentalness, erosion, depth, weirdness (ridges), and an offset penalty. The game takes the climate at a position (five noises plus depth) and picks the biome whose parameter box is closest in that seven-dimensional space (inferred). Surface biomes are registered at depth 0 and again at depth 1. Underground biomes are registered at depth 0.2 to 0.9 (caves) and the deep dark at depth 1.1, so being underground selects cave biomes.

Bands:
- Temperature (5 bands): 0 = -1 to -0.45, 1 = -0.45 to -0.15, 2 = -0.15 to 0.2, 3 = 0.2 to 0.55, 4 = 0.55 to 1.
- Humidity (5 bands): 0 = -1 to -0.35, 1 = -0.35 to -0.1, 2 = -0.1 to 0.1, 3 = 0.1 to 0.3, 4 = 0.3 to 1.
- Erosion (7 bands): 0 = -1 to -0.78, 1 = -0.78 to -0.375, 2 = -0.375 to -0.2225, 3 = -0.2225 to 0.05, 4 = 0.05 to 0.45, 5 = 0.45 to 0.55, 6 = 0.55 to 1.
- Continentalness: mushroom fields -1.2 to -1.05; deep ocean -1.05 to -0.455; ocean -0.455 to -0.19; coast -0.19 to -0.11; inland -0.11 to 0.55 (split into near inland -0.11 to 0.03, mid inland 0.03 to 0.3, far inland 0.3 to 1).
- The frozen temperature range is band 0 only; the unfrozen range is bands 1 to 4.

### 2.5.2 Ocean layer
- Mushroom Fields occupy the lowest continentalness at any other climate.
- Deep ocean continentalness: Deep Frozen Ocean (temperature band 0), Deep Cold Ocean (1), Deep Ocean (2), Deep Lukewarm Ocean (3), Warm Ocean (4; there is no deep warm ocean).
- Ocean continentalness: Frozen Ocean (0), Cold Ocean (1), Ocean (2), Lukewarm Ocean (3), Warm Ocean (4).

### 2.5.3 Land layer: slices by weirdness (ridges)
Inland, the ridges noise is cut into 13 slices, and each slice chooses a pattern (the first two and last values are symmetrical):
| Ridges range | Slice type |
|---|---|
| -1.0 to -0.9333 | mid |
| -0.9333 to -0.7667 | high |
| -0.7667 to -0.5667 | peaks |
| -0.5667 to -0.4 | high |
| -0.4 to -0.2667 | mid |
| -0.2667 to -0.05 | low |
| -0.05 to 0.05 | valleys |
| 0.05 to 0.2667 | low |
| 0.2667 to 0.4 | mid |
| 0.4 to 0.5667 | high |
| 0.5667 to 0.7667 | peaks |
| 0.7667 to 0.9333 | high |
| 0.9333 to 1.0 | mid |
A slice whose ridges range reaches 0 or above (the positive side) selects "variant" biomes where a variant exists; the negative side uses the basic biome.

Basic "middle" biome table (rows = temperature band 0 to 4, columns = humidity band 0 to 4):
- Band 0: Snowy Plains, Snowy Plains, Snowy Plains, Snowy Taiga, Taiga.
- Band 1: Plains, Plains, Forest, Taiga, Old Growth Spruce Taiga.
- Band 2: Flower Forest, Plains, Forest, Birch Forest, Dark Forest.
- Band 3: Savanna, Savanna, Forest, Jungle, Jungle.
- Band 4: Desert, Desert, Desert, Desert, Desert.
Variant middle table (used on the positive side where an entry exists):
- Band 0: Ice Spikes (humidity 0), Snowy Taiga (humidity 2).
- Band 1: Dappled Forest (humidity 0), Old Growth Pine Taiga (humidity 4).
- Band 2: Sunflower Plains (humidity 0), Old Growth Birch Forest (humidity 3).
- Band 3: Plains (humidity 2), Sparse Jungle (3), Bamboo Jungle (4).
- Band 4: none.
Plateau table (high ground, flat tops):
- Band 0: Snowy Plains, Snowy Plains, Snowy Plains, Snowy Taiga, Snowy Taiga.
- Band 1: Meadow, Meadow, Forest, Taiga, Old Growth Spruce Taiga.
- Band 2: Meadow, Meadow, Meadow, Meadow, Pale Garden.
- Band 3: Savanna Plateau, Savanna Plateau, Forest, Forest, Jungle.
- Band 4: Badlands, Badlands, Badlands, Wooded Badlands, Wooded Badlands.
Plateau variants (positive side): Band 0: Ice Spikes (humidity 0); Band 1: Cherry Grove (humidity 0), Meadow (2), Meadow (3), Old Growth Pine Taiga (4); Band 2: Cherry Grove (0), Cherry Grove (1), Forest (2), Birch Forest (3); Band 4: Eroded Badlands (humidity 0 and 1).
Shattered (windswept) table: Band 0 and 1: Windswept Gravelly Hills, Windswept Gravelly Hills, Windswept Hills, Windswept Forest, Windswept Forest; Band 2: Windswept Hills, Windswept Hills, Windswept Hills, Windswept Forest, Windswept Forest; bands 3 and 4 fall back to the middle biome.

Helper rules used by the slices:
- Middle-or-badlands: at temperature band 4 use a Badlands choice (below), otherwise the middle biome.
- Middle-or-badlands-or-slope: at temperature band 0 use a slope biome, otherwise middle-or-badlands.
- Badlands choice: humidity below 2: Badlands on the negative side of ridges, Eroded Badlands on the positive side; humidity 2 gets Badlands; humidity 3 and above gets Wooded Badlands.
- Windswept Savanna: used instead of the shattered biome when temperature band is above 1 and humidity below 4 and ridges is on the positive side; otherwise the shattered biome.
- Beach: Snowy Beach at temperature band 0, Desert (no beach) at band 4, otherwise Beach.
- Shattered coast: on the negative ridges side use the beach; on the positive side use the middle biome; then the Windswept Savanna rule applies.
- Slope: temperature band 3 or 4 uses the plateau choice; otherwise humidity 0 to 1 gives Snowy Slopes, humidity 2 or more gives Grove.
- Peak: temperature bands 0 to 2: Jagged Peaks on the negative side and Frozen Peaks on the positive side; band 3: Stony Peaks; band 4: the Badlands choice.

Placement rules (continentalness and erosion bands) for each slice type. "Standard assignment" is inferred from program structure.

Peaks slice, for each temperature and humidity:
- Erosion 0, coast to far inland: Peak.
- Erosion 1: coast to near inland, middle-or-badlands-or-slope; mid to far inland, Peak.
- Erosion 2 to 3, coast to near inland: middle; erosion 2 mid to far inland: plateau; erosion 3 mid inland: middle-or-badlands; erosion 3 far inland: plateau.
- Erosion 4, coast to far inland: middle.
- Erosion 5: coast to near inland, Windswept Savanna choice; mid to far inland, shattered.
- Erosion 6, coast to far inland: middle.

High slice:
- Erosion 0 to 1 at the coast: middle. Erosion 0 near inland: slope; mid to far inland: Peak. Erosion 1 near inland: middle-or-badlands-or-slope; mid to far inland: slope.
- Erosion 2 to 3, coast to near inland: middle; erosion 2 mid to far: plateau; erosion 3 mid: middle-or-badlands; erosion 3 far: plateau.
- Erosion 4: middle. Erosion 5: coast to near, Windswept Savanna choice; mid to far, shattered. Erosion 6: middle.

Mid slice:
- Stony Shore at the coast for erosion 0 to 2 (all climates).
- Swamp at temperature bands 1 to 2 (all humidity), and Mangrove Swamp at bands 3 to 4, near to far inland, erosion 6.
- Per climate: erosion 0 near to far inland: slope; erosion 1 near to mid inland: middle-or-badlands-or-slope; erosion 1 far inland: slope at temperature band 0, plateau otherwise; erosion 2 near: plateau; mid: middle-or-badlands; far: plateau.
- Erosion 3 coast to near: middle; mid to far: middle-or-badlands. Erosion 4: coast gets Beach on the negative side and middle otherwise; near to far gets middle. Erosion 5: coast shattered coast; near Windswept Savanna choice; mid to far shattered. Erosion 6: coast Beach on negative side, middle otherwise; near to far inland: middle at temperature band 0 only (swamps fill other bands).

Low slice:
- Stony Shore, Swamp and Mangrove Swamp placed as in the mid slice.
- Erosion 0 to 1: near inland middle-or-badlands; mid to far middle-or-badlands-or-slope. Erosion 2 to 3: near middle; mid to far middle-or-badlands. Erosion 3 to 4 at the coast: Beach. Erosion 4 near to far: middle-or-badlands. Erosion 5: coast shattered coast; near Windswept Savanna choice; mid to far middle. Erosion 6: coast Beach; near to far middle at band 0 only.

Valleys slice:
- Frozen River (temperature band 0) or River (bands 1 to 4) at the coast for erosion 0 to 1, near inland erosion 0 to 1, coast to far inland erosion 2 to 5, and the coast at erosion 6. (A Stony Shore branch for the negative ridges side exists but is unreachable because the valley range includes zero; inferred.)
- Swamp (bands 1 to 2) and Mangrove Swamp (3 to 4), and Frozen River (band 0) at inland to far inland, erosion 6.
- Mid to far inland at erosion 0 to 1: middle-or-badlands.

### 2.5.4 Underground biomes
- Dripstone Caves: continentalness 0.8 to 1.0, depth 0.2 to 0.9, any other climate.
- Lush Caves: humidity 0.7 to 1.0, depth 0.2 to 0.9.
- Sulfur Caves: continentalness -0.19 to 0.55, erosion 0.45 to 1.0, ridges -1.1 to -0.85, depth 0.2 to 0.9.
- Deep Dark: erosion -1.0 to -0.375, depth 1.1 (the lowest layer of the world), any other climate.

## 2.6 Biome catalogue

Every overworld biome follows. Temperature is the biome's base temperature number; below 0.15 precipitation falls as snow (modified by altitude, see 2.6.1), otherwise rain; some biomes have no precipitation at all (marked "dry"). "Farm set" means Sheep (weight 12), Pig (10), Chicken (10), Cow (8), each in groups of up to 4. "Standard monsters" means Spider 100, Zombie 95, Zombie Villager 5, Skeleton 100, Creeper 100, Slime 100 (all groups of up to 4 except the villager and witch, 1), Enderman 10 (groups 1 to 4), Witch 5 (group 1). Unless said, ambient spawns are Bat (weight 10, group 8) and underground water spawns are Glow Squid (weight 10, groups 4 to 6). "Common features" are listed in 2.6.3 and apply to every overworld biome unless said.

### 2.6.1 Climate rules shared by biomes
- Temperature drops with altitude above Y 80 (17 above sea level): roughly 0.05 per 40 blocks plus a small noise term (inferred). Rain versus snow: warm enough for rain if the adjusted temperature is 0.15 or higher.
- The frozen oceans and the oceans use a "frozen" temperature modifier that creates patches within the biome that are slightly warm (about 0.2) so that ice has holes (inferred).
- Water at a position freezes into ice (and snow lays on top) when the biome temperature at that position is below 0.15, there is light below 10 and the position is exposed to the sky: this is the "freeze top layer" feature, run last for every overworld biome.
- Grass, foliage and dry foliage colors are looked up from three color gradient maps indexed by temperature (0 to 1, clamped) and humidity times temperature. Hot dry biomes give olive or yellow-brown, temperate biomes give mid green, cold biomes give gray-green-blue, wet hot jungles give deep vivid green. Biomes with explicit colors override this. Water color is a fixed per-biome tint.

### 2.6.2 Biome list

**Plains group**
- Plains: temperature 0.8, humidity 0.4, rain. Water standard blue. Creatures: farm set, Horse (5, groups 2 to 6), Donkey (1, groups 1 to 3). Monsters: standard monsters but Zombie 90 and add Zombie Horse 5 (group 1). Vegetation: tall grass patches, bushes, trees (0 per chunk 95 percent of the time, 1 otherwise: oak, mostly with a one in three fancy oak; occasional fallen oak), plains flowers, grass, mushrooms, pumpkins, sugar cane, firefly bushes near water.
- Sunflower Plains: as Plains with a Sunflower patch (one chunk in three).
- Meadow: temperature 0.5, humidity 0.8, rain, deep blue water. Creatures: Donkey (1, groups 1 to 2), Rabbit (2, groups 2 to 6), Sheep (2, groups 2 to 4). Features: emerald ore, infested stone (in the mountain ore set), tall grass, grass, meadow flowers, wildflowers, rare trees (one chunk in 100: super birch with bees or fancy oak with bees, half each).
- Cherry Grove: temperature 0.5, humidity 0.8, rain; foliage and grass a light yellow-green; water a pale light blue. Creatures: Pig (1, groups 1 to 2), Rabbit (2, groups 2 to 6), Sheep (2, groups 2 to 4). Features: emerald ore, infested stone, tall grass, grass, Pink Petals patches, cherry trees (10 or 11 per chunk, 5 percent bee nest).
- Savanna and Savanna Plateau and Windswept Savanna: temperature 2.0, dry. Creatures: farm set, Horse (1, groups 2 to 6), Donkey (1), Armadillo (10, groups 2 to 3); plateau also Llama (8, groups 4) and Wolf (8, groups 4 to 8). Monsters: standard with Zombie 90 plus Zombie Horse 5. Features: tall grass, savanna grass (20 clusters), warm flowers, acacia trees (1 or 2 per chunk, 80 percent acacia versus oak). Windswept Savanna has 2 to 3 trees and plain grass.

**Forests and taiga**
- Forest: temperature 0.7, humidity 0.8, rain. Creatures: farm set and Wolf (5, groups 4). Features: forest flowers, birch and oak trees with leaf litter, bushes, flowers, grass.
- Birch Forest: temperature 0.6, humidity 0.6. Farm set only. Features: forest flowers, wildflowers, birch trees (10 or 11 per chunk, see 2.10.2).
- Old Growth Birch Forest: as Birch Forest with tall birch (up to 12 or more blocks tall).
- Dark Forest: temperature 0.7, humidity 0.8; grass is darkened; farm set. Features: dark oak and giant mushroom and birch and oak mix (16 attempts), leaf litter, flowers.
- Flower Forest: temperature 0.7, humidity 0.8. Farm set plus Rabbit (4, groups 2 to 3). Features: many flowers (the full list of 2.10.3), oak, birch and fancy oak trees.
- Dappled Forest: temperature 0.6, humidity 0.6; orange grass (DF6827) and orange foliage (E68E30), dry foliage dark orange-brown, water dark gray-teal; fog pale gray-blue. Creatures: farm set, Rabbit (4, groups 2 to 4), Fox (4, groups 2 to 4). Features: 6 attempts of poplar trees (weighted: Red Poplar 200, Orange Poplar 240, Yellow Poplar 90, Spruce 27, Fallen Poplar log 120), brown mushrooms (one in two), Red Shrub patches (8), grass (2 clusters). It uses Coarse Dirt patches on the surface.
- Pale Garden: temperature 0.7, humidity 0.8; gray-green grass (778272), foliage (878D76), dry foliage (A0A69C), gray-blue water, gray sky, near-silent music. Standard monsters only, no ambient spawns. Features: pale oak trees (16 attempts, 10 percent with a Creaking heart), Pale Moss patches, closed Eyeblossom flowers, grass, sugar cane.
- Taiga: temperature 0.25, humidity 0.8. Farm set, Wolf (8, groups 4), Rabbit (4, groups 2 to 3), Fox (8, groups 2 to 4). Features: large ferns, spruce trees (10 or 11 per chunk, one third pine), grass and ferns, mushrooms (1 in 4), Sweet Berry Bushes (common: one chunk in 32).
- Snowy Taiga: temperature -0.5, humidity 0.4; water a deeper violet-blue. Same creatures as Taiga; rare Sweet Berry Bushes (one chunk in 384).
- Old Growth Pine Taiga: temperature 0.3, humidity 0.8. Taiga creatures. Zombie weight 100, Zombie Villager 25. Features: forest rocks (mossy cobblestone boulders), large ferns, mega spruce and mega pine trees, mushrooms (3 per quarter-chunk), berries.
- Old Growth Spruce Taiga: temperature 0.25, humidity 0.8. Taiga creatures. Features similar with a third mega spruce.
- Grove: temperature -0.2, humidity 0.8. Creatures: Wolf (1), Rabbit (8, groups 2 to 3), Fox (4, groups 2 to 4). Features: emerald ore, infested stone, frozen lava springs, spruce and pine on snow.
- Windswept Hills, Windswept Gravelly Hills, Windswept Forest: temperature 0.2, humidity 0.3. Farm set and Llama (5, groups 4 to 6). Features: emerald ore, infested stone, spruce (66 percent), oak, fancy oak, bushes (2 to 3 attempts, forest variant 3 to 4).

**Jungles**
- Jungle: temperature 0.95, humidity 0.9; fire burns out fast; deep vivid green foliage. Farm set, Chicken extra (10), Parrot (40, groups 1 to 2), Panda (1, groups 1 to 2). Monsters add Ocelot (2, groups 1 to 3). Features: bamboo (light), jungle trees (50 or 51 per chunk), warm flowers, grass and ferns (25 attempts), vines, melons.
- Sparse Jungle: temperature 0.95, humidity 0.8. Farm set, Chicken extra, Wolf (8, groups 2 to 4). Few trees (2 or 3), sparse melons.
- Bamboo Jungle: temperature 0.95, humidity 0.9. Farm set, Chicken extra, Parrot (40), Panda (80, groups 1 to 2), Ocelot (2). Features: dense bamboo (noise-based count), bamboo-and-jungle tree mix, melons, vines.

**Dry biomes**
- Desert: temperature 2.0, dry, snow golems melt. Creatures: Rabbit (12, groups 2 to 3), Camel (1). Monsters: Spider 100, Zombie 19, Zombie Villager 1, Skeleton 50, Creeper 100, Slime 100, Enderman 10, Witch 5, Husk (80, groups 4), Parched (50, groups 4). Features: fossils, a desert well (one chunk in 1000), dry grass, dead bushes, cactus, sugar cane.
- Badlands, Eroded Badlands: temperature 2.0, dry, olive-brown grass and foliage (90814D and 9E814D). Creatures: farm set, Armadillo (6, groups 1 to 2). Extra gold ore (50 per chunk between Y 32 and 256). Features: grass, dry grass, dead bushes (20), cactus, sugar cane. Small chance for animals at world generation (3 percent).
- Wooded Badlands: as Badlands plus Wolf (2, groups 4 to 8), oak trees (5 or 6 per chunk), and animal chance 4 percent.

**Cold biomes**
- Snowy Plains: temperature 0.0, humidity 0.5, snow. Creatures: Rabbit (10, groups 2 to 3), Polar Bear (1, groups 1 to 2). Monsters: standard but Skeleton 20, Zombie 90, add Zombie Horse (5) and Stray (80, groups 4). Spruce trees (0 or 1 per chunk). Animals appear at world generation 7 percent of the time.
- Ice Spikes: temperature 0.0, snow. Rabbit (10), Polar Bear (1); Skeleton 20 and Stray 80. Features: ice spikes (3 per chunk), ice patches, spruce trees.
- Snowy Slopes: temperature -0.3, humidity 0.9, snow. Rabbit (4, groups 2 to 3), Goat (5, groups 1 to 3). Features: emerald ore, infested stone, frozen lava springs.
- Frozen Peaks and Jagged Peaks: temperature -0.7, humidity 0.9, snow, fire burns out fast. Goat (5, groups 1 to 3). Same ore and spring extras.
- Stony Peaks: temperature 1.0, humidity 0.3, rain. No creature spawns beyond bats and underground water. Emerald ore, infested stone.
- Snowy Beach: temperature 0.05, humidity 0.3; water a deeper blue. Standard monsters only.
- Beach: temperature 0.8, humidity 0.4. Creature: Turtle (5, groups 2 to 5). Flowers, grass.
- Stony Shore: temperature 0.2, humidity 0.3. Standard monsters only.
- Frozen River: temperature 0.0; water icy violet-blue. Monsters: standard with Drowned (1). Water creatures: Salmon (5, groups 1 to 5), Squid (2, groups 1 to 4).
- River: temperature 0.5, humidity 0.5. Monsters: standard with Drowned (100). Salmon (5), Squid (2). Features: seagrass (river), sugar cane, water trees.

**Swamps and mushroom**
- Swamp: temperature 0.8, humidity 0.9; murky dark gray-green water (617B64), olive-brown foliage (6A7039); grass uses a swamp modifier (two shades decided by a noise). Fire burns out fast. Creatures: farm set, Frog (10, groups 2 to 5). Monsters: standard with Skeleton 70, plus a second Slime (1) and Bogged (30, groups 4). Features: fossils, swamp oaks (2 or 3 per chunk with vines), blue orchids, lily pads, mushrooms, sugar cane, seagrass, fireflies.
- Mangrove Swamp: temperature 0.8, humidity 0.9; water gray-green (3A7A6A), foliage (8DB127). Creatures: Frog (10), Tropical Fish (25, groups 8). Monsters as in Swamp. Features: mangrove trees (25 attempts, 85 percent tall), grass disks of mud, seagrass.
- Mushroom Fields: temperature 0.9, humidity 1.0. Only Mooshroom (8, groups 4 to 8) as creature; no monsters at all; no raid patrols. Features: huge red and brown mushrooms (one per chunk), small mushrooms in taiga style.

**Oceans**
- Ocean: temperature 0.5. Water creatures: Squid (1, groups 1 to 4), Dolphin (1, groups 1 to 2), Nautilus (5); Cod (10, groups 3 to 6); Drowned 5. Features: kelp (cold), seagrass.
- Deep Ocean: as Ocean with deeper seagrass.
- Cold Ocean, Deep Cold Ocean: water blue-violet; Cod (15), Salmon (15, groups 1 to 5), Squid (3), Nautilus (2).
- Frozen Ocean, Deep Frozen Ocean: temperature 0.0 with frozen modifier; water indigo; Salmon (15), Squid (1), Nautilus (2), Polar Bear (1, groups 1 to 2). Features: icebergs (packed ice one in 16 chunks, blue ice one in 200), blue ice patches (Y 30 to 61).
- Lukewarm Ocean, Deep Lukewarm Ocean: water light blue; Cod, Pufferfish (5, groups 1 to 3), Tropical Fish (25, groups 8), Squid, Dolphin (2), Nautilus (5). Kelp (warm) and warm seagrass.
- Warm Ocean: water turquoise. Pufferfish (15), Tropical Fish (25), Squid (10), Dolphin (2), Nautilus (5). Features: coral reefs and sea pickles, warm seagrass.

**Underground**
- Dripstone Caves: monsters: standard and Drowned (95 weight). Features: large dripstone, dripstone clusters, pointed dripstone, large copper veins.
- Lush Caves: Axolotl (10, groups 4 to 6) in the axolotl category, Tropical Fish (25, groups 8). Features: clay ore, moss patches and ceiling moss, cave vines, spore blossoms, azalea trees, clay pools with dripleaves.
- Sulfur Caves: temperature 0.8, humidity 0.4; green-tinted fog; grass olive (ABA64F), water bright teal-green (34BF89). Monsters only: Sulfur Cube (100, groups 2 to 4), Creeper 50, Skeleton 50, Slime 25, Cave Spider 20, Zombie 50, Enderman 10, Witch 1, Zombie Villager 5. Features: sulfur springs, sulfur pools, sulfur spikes and spike clusters.
- Deep Dark: no spawns of any kind. Features: sculk veins and sculk patches with catalysts.

### 2.6.3 Features common to every overworld biome
In placement order: lava lakes (surface, one chunk in 200; underground, one chunk in 9), amethyst geodes, monster rooms (two kinds), then the standard ore set (2.8), underwater magma, sand, clay and gravel disks, glow lichen, water and lava springs, pumpkins, and the freeze-top-layer pass. Exceptions: Swamp and Mangrove Swamp omit sand and gravel disks (Swamp has clay only); Mangrove Swamp adds a grass disk on mud; Deep Dark, Dripstone Caves and Lush Caves still include most ore. Cave-heavy biomes add their own pieces.

## 2.7 Surface rules

After the stone is formed, a rule list rewrites the top layers. The rules run top to bottom for each block, from the surface down; the first matching rule decides.
- Surface depth: each column gets a depth equal to its surface noise times 2.75 plus 3.0 plus a random 0 to 0.25 (inferred), so the soil layer is usually 3 to 6 blocks thick.
- Below Y 0 to 8 the gradient converts Stone to Deepslate (2.1.1).

### 2.7.1 Default layers
- Floor block (top layer) when not underwater: Grass Block; its subsurface layer is Dirt for the rest of the surface depth.
- Underwater floors: Dirt beneath, and gravel generally (see below).
- Floors that are underwater in general ocean: Gravel; ceilings of caves are Stone.

### 2.7.2 Biome overrides
- Beach, Snowy Beach, Warm Ocean: Sand at the top, Sandstone for deeper layers; ceilings Sandstone. Lukewarm oceans: Sand floor (Sandstone ceilings). Desert: Sand and Sandstone, with Sandstone further down.
- Badlands family: Red Sand (and Red Sandstone ceilings) above an altitude, terracotta bands below; above Y 256 Orange Terracotta; bands of Terracotta, Orange, Yellow, Brown, Red, White and Light Gray follow a 192-band pattern made when the world is created (inferred); Wooded Badlands switches to Coarse Dirt patches above Y 97.
- Swamp: where a surface noise is positive, water at Y 62 forms (open patches); Mangrove Swamp the same around Y 60 to 63. Mangrove surface is Mud.
- Mushroom Fields: Mycelium.
- Old Growth Pine and Spruce Taiga: Coarse Dirt where the surface noise is above 0.21, Podzol where above -0.115.
- Windswept Hills: Stone where noise above 0.12. Windswept Gravelly Hills: Gravel (or Stone on ceilings) above 0.24, Stone above 0.12, Grass and Dirt between -0.12 and 0.12, else Gravel. Windswept Savanna: Stone above 0.21, Coarse Dirt above -0.06.
- Stony Shore: Gravel in a band of the gravel noise (-0.05 to 0.05) else Stone. Stony Peaks: Calcite in a thin band of the calcite noise (+/-0.0125), else Stone. Dripstone Caves: Stone.
- Dappled Forest: Coarse Dirt where small-patch noise is above 1.2.
- Ice Spikes: Snow Block. Frozen Peaks: Packed Ice on steep slopes and in bands, Ice in thin bands, otherwise Snow Block. Jagged Peaks: Stone on steep slopes, otherwise Snow Block. Snowy Slopes: Stone on steep slopes, Powder Snow in bands, otherwise Snow Block. Grove: Powder Snow in bands, otherwise Snow Block with Dirt beneath.
- Sulfur Caves: Sulfur or Cinnabar in bands (a 3D gradient noise: Cinnabar from -0.4 to -0.1, Sulfur from 0 to 0.4, Cinnabar above 0.4), otherwise Stone. This also applies to the underground rock of this biome.
- Frozen Ocean and Deep Frozen Ocean: iceberg and ice rules punch holes of Air or Water through ice.
- Peaks (Frozen and Jagged) use Stone as the lowest ground.
- Eroded Badlands has an extra rule growing tall pillar columns of Terracotta above the surface (noise-controlled, up to 64 tall, inferred).

## 2.8 Ores

### 2.8.1 How ore features work
Each ore is placed per chunk by: a count (or "one in N chunks"), a random position in the chunk, a height from a range (uniform or triangular), and then a blob of the stated size that replaces only the listed host material. An ore blob with "discard when exposed" does not place ore blocks that would touch air (probability given). Ore blobs replace stone-type blocks (Stone, Granite, Diorite, Andesite) and use the Deepslate variant when replacing Deepslate. Tuff counts too: ore in Tuff becomes the stone variant at Y 0 and above and the deepslate variant at Y below 0.

### 2.8.2 Ore table
Heights are absolute Y. "Triangular" heights peak at the midpoint.
| Feature | Per chunk | Height range | Blob size | Replaces | Air-exposure discard |
|---|---|---|---|---|---|
| Dirt | 7 | 0 to 160 uniform | 33 | any base rock | 0 |
| Gravel | 14 | -64 to 319 uniform | 33 | any base rock | 0 |
| Granite (upper) | 1 chunk in 6 | 64 to 128 uniform | 64 | any base rock | 0 |
| Granite (lower) | 2 | 0 to 60 uniform | 64 | any base rock | 0 |
| Diorite (upper) | 1 in 6 | 64 to 128 | 64 | any base rock | 0 |
| Diorite (lower) | 2 | 0 to 60 | 64 | any base rock | 0 |
| Andesite (upper) | 1 in 6 | 64 to 128 | 64 | any base rock | 0 |
| Andesite (lower) | 2 | 0 to 60 | 64 | any base rock | 0 |
| Tuff | 2 | -64 to 0 uniform | 64 | any base rock | 0 |
| Coal (upper) | 30 | 136 to 319 uniform | 17 | stone types | 0 |
| Coal (lower) | 20 | 0 to 192 triangular | 17 | stone types | 0.5 |
| Iron (upper) | 90 | 80 to 384 triangular | 9 | stone types | 0 |
| Iron (middle) | 10 | -24 to 56 triangular | 9 | stone types | 0 |
| Iron (small) | 10 | -64 to 72 uniform | 4 | stone types | 0 |
| Gold | 4 | -64 to 32 triangular | 9 | stone types | 0.5 |
| Gold (lower) | 0 or 1 | -64 to -48 uniform | 9 | stone types | 0.5 |
| Gold (badlands extra) | 50 | 32 to 256 uniform | 9 | stone types | 0 |
| Redstone | 4 | -64 to -49 uniform | 8 | stone types | 0 |
| Redstone (lower) | 8 | -96 to -32 triangular | 8 | stone types | 0 |
| Diamond (small) | 7 | -144 to 16 triangular | 4 | stone types | 0.5 |
| Diamond (medium) | 2 | -64 to -4 uniform | 8 | stone types | 0.5 |
| Diamond (large) | 1 chunk in 9 | -144 to 16 triangular | 12 | stone types | 0.7 |
| Diamond (buried) | 4 | -144 to 16 triangular | 8 | stone types | 1.0 (never touches air) |
| Lapis | 2 | -32 to 32 triangular | 7 | stone types | 0 |
| Lapis (buried) | 4 | -64 to 64 uniform | 7 | stone types | 1.0 |
| Copper (small) | 16 | -16 to 112 triangular | 10 | stone types | 0 |
| Copper (large, dripstone caves only) | 16 | -16 to 112 triangular | 20 | stone types | 0 |
| Emerald (mountain biomes) | 100 | -16 to 480 triangular | 3 | stone types | 0 |
| Infested Stone (mountain biomes) | 14 | -64 to 63 uniform | 9 | stone types | 0 |
| Clay (Lush Caves only) | 46 | -64 to 256 uniform | 33 | any base rock | 0 |
Notes: the "any base rock" class is Stone, Granite, Diorite, Andesite, Tuff and Deepslate. Rows with heights below -64 or above 319 are clipped by the world edge (diamond and redstone triangular ranges extend below the world). Emerald and Infested Stone occur only in Meadow, Cherry Grove, Grove, Snowy Slopes, Frozen Peaks, Jagged Peaks, Stony Peaks and the three Windswept biomes. "Chunk in N" means the feature is attempted once in a random 1 of N chunks. Standard rock replaced: Dirt, Gravel, Granite, Diorite, Andesite, Tuff and Clay veins replace any base rock.
Block families: Coal Ore, Iron Ore, Gold Ore, Redstone Ore, Diamond Ore, Lapis Lazuli Ore, Copper Ore, Emerald Ore and Infested Stone each have a Deepslate version; Dirt, Gravel, Granite, Diorite, Andesite, Tuff and Clay do not.

### 2.8.3 Large ore veins
Big irregular veins of Copper and Iron form from noise, independent of the ore features:
- Copper veins exist from Y 0 to Y 49; filler is Granite; ore is Copper Ore; 2 percent of ore positions are Raw Copper Block instead.
- Iron veins exist from Y -60 to Y -9; filler is Tuff; ore is Deepslate Iron Ore; 2 percent Raw Iron Block.
- A "veininess" noise (valid from Y -64 to 56) decides vein type: positive for copper, negative for iron, and the value must be at least 0.4 in size (and fades by 0.01 per block over the first 20 blocks from the vein's top and bottom). Two ridge noises carve the vein shape (a position is inside where 0.08 exceeds the larger of their absolute values). Richness rises from 0.1 to 0.3 as veininess goes from 0.4 to 0.6; each position becomes ore with that probability (when a gap noise is above -0.3), otherwise filler (inferred).
- Large veins override the surrounding stone before ordinary ores are added.

### 2.8.4 Other buried resources
- Underwater Magma: Magma Blocks on the ocean floor: 44 to 52 attempts per chunk, up to 2 blocks under the surface, random half placed.
- Amethyst Geodes: see 2.11.
- Sculk and Sulfur: see 2.11.

## 2.9 Caves, ravines and other carved space

### 2.9.1 Noise caves (carved by the density formula)
These are part of the terrain density, so they cut through land naturally and open to the surface wherever the density is empty at the top:
- Cheese caves: large rooms from a stretched 3D noise (9 octaves), only where the terrain shape is solid enough (shape between thresholds) and only where the vertical layer noise is high; they never reach the sky (blocked by a density clamp near the top).
- Spaghetti caves, 3D: long winding tunnels from two 3D noises combined, with a rarity noise choosing between four scales (thresholds -0.5, 0, 0.5; scale multipliers 0.75, 1, 1.5, 2) and a thickness noise.
- Spaghetti caves, 2D: horizontal sheet-like tunnels at a noisy elevation (elevation noise times 8 plus a gradient from +8 at the bottom to -40 at Y 320), with thickness modulator (-0.95 to about -1.3).
- Roughness: a small bumpy term added to spaghetti walls.
- Entrances: where a special noise (offset 0.37, extra +0.3 fading to 0 between Y -10 and Y 30) combines with spaghetti, tunnels are allowed to rise to and open at the surface.
- Pillars: a noise producing solid pillars inside large caves.
- Noodle caves: very thin tunnels between Y -60 and Y 320 made from a noodle noise (thickness -0.075 minus 0.025 times a noise, shaped by two ridge noises): the noodle term is large positive (64) where the noodle noise is below zero, meaning solid.

### 2.9.2 Classic carvers (applied after terrain)
Three carvers run in every overworld biome (the nether has a nether carver, and the End has none). Each chunk checks carvers in a radius of 8 chunks around it, so a tunnel can begin up to 8 chunks away and pass through. Caves carved below Y -54 are filled with lava, not air (inferred), and carvers cut through any stone or dirt-like block but not the unbreakable bottom-layer block or fluid-blocked areas (inferred).
- Cave: per chunk chance 0.15; up to 14 starts (strongly biased toward fewer); start height uniform between Y -56 and Y 180; tunnel horizontal radius multiplier 0.7 to 1.4, vertical radius multiplier 0.8 to 1.3, thickness triangular (0 to 3, plateau 1), floor level -1.0 to -0.4, room vertical radius multiplier 0.1 to 0.9; "odd thickness" bias on.
- Extra underground cave: same shape but chance 0.07 and start height uniform between Y -56 and Y 47.
- Canyon (ravine): chance 0.01 per chunk; start height uniform between Y 10 and Y 67; width factor 0.75 to 1.0 horizontally and in distance; thickness triangular (0 to 6, plateau 2); vertical radius scale 3; width smoothness 3; vertical rotation -0.125 to 0.125 (nearly horizontal).
- Tunnels thin out near the world surface only where the carved ellipse would break water; carvers never carve into an aquifer's fluid boundary except through its own rules (inferred).
- Caves can open on the surface wherever the tunnel's top rises above the terrain; ravines almost always cut the surface because they are tall.

## 2.10 Vegetation and natural surface features

### 2.10.1 Placement modifiers (how to read the numbers)
- "Count N": N attempts per chunk. "One in N chunks": a 1/N chance per chunk.
- "In square": a random position within the chunk.
- "Heightmap" modifiers move the attempt to the top of the terrain (the highest solid or the ocean floor, or the highest motion-blocking block).
- Patch placement: after the chunk attempt, a patch performs a number of tries (most 32, 64, 96) at random offsets up to 7 horizontally and 3 vertically from the center (6 and 2 for flowers, 4 and 3 for firefly bushes, 5 and 3 for bushes), each succeeding only if the target space is air and the block below allows it.
- "Biome filter": only if the biome at that position includes the feature.
- Noise-threshold counts: a feature count that is one number where a noise is below a threshold and another where it is above, giving larger or smaller patches by region (used for plains grass, flowers and some tall grass).

### 2.10.2 Trees: families, shapes, growth
Tree height formula (inferred standard): base height plus a random 0 to the first random value plus a random 0 to the second random value. Trees replace leaves and air, sit on soil blocks that support saplings, and place Dirt beneath the trunk. Bee nests are placed on some trees with the stated probability. The "checked" variant refuses to place if a sapling could not survive there.
| Tree | Trunk | Height | Foliage | Notes |
|---|---|---|---|---|
| Oak | Oak Log, straight | 4 + 0 to 2 | blob radius 2, height 3 | bees 5 percent in plains, 0.2 percent in forests |
| Fancy Oak | Oak Log, branching | 3 + 0 to 11 | fancy, radius 2, height 4, offset 4 | large round crown |
| Swamp Oak | Oak Log, straight | 5 + 0 to 3 | blob radius 3, height 3 | vines on leaves 25 percent; sits on mud or soil in shallow water (up to 2 deep) |
| Birch | Birch Log, straight | 5 + 0 to 2 | blob radius 2 | |
| Tall Birch ("super birch") | Birch Log | 5 + 0 to 2 + 0 to 6 | blob radius 2 | bee nest certain in meadow variant |
| Spruce | Spruce Log | 5 + 0 to 2 + 0 to 1 | spruce cone radius 2 to 3, offset 0 to 2 | |
| Pine | Spruce Log | 6 + 0 to 4 | pine: radius 1, height 3 to 4, offset 1 | slim |
| Mega Spruce | Spruce Log 2 by 2 | 13 + 0 to 2 + 0 to 14 | mega pine, crown 13 to 17 | Podzol under it |
| Mega Pine | Spruce Log 2 by 2 | 13 + 0 to 2 + 0 to 14 | mega pine, crown 3 to 7 | Podzol under it |
| Jungle Tree | Jungle Log | 4 + 0 to 8 | blob radius 2 | cocoa 20 percent, trunk vines, leaf vines 25 percent |
| Mega Jungle Tree | Jungle Log 2 by 2 | 10 + 0 to 2 + 0 to 19 | jungle, radius 2, height 2 | trunk vines, leaf vines |
| Jungle Bush | Jungle Log | 1 | bush (oak leaves) radius 2 | |
| Acacia | Acacia Log, forking | 5 + 0 to 2 + 0 to 2 | acacia radius 2 | |
| Dark Oak | Dark Oak Log 2 by 2 | 6 + 0 to 2 + 0 to 1 | dark oak crown | needs a 2 by 2 sapling area |
| Cherry | Cherry Log, branching | 7 + 0 to 1 | cherry crown radius 4, height 5, 25 percent corner holes, hanging leaves 16.7 percent | 1 to 3 branches each 2 to 4 long; bee nest 5 percent |
| Mangrove | Mangrove Log, upward branching | 2 + 0 to 1 + 0 to 4 | spread leaves radius 3 | stilt roots, propagule hanging from leaves 14 percent, vines 12.5 percent, bees 1 percent |
| Tall Mangrove | Mangrove Log | 4 + 0 to 1 + 0 to 9 | same | branch steps up to 6 |
| Pale Oak | Pale Oak Log 2 by 2 | 6 + 0 to 2 + 0 to 1 | dark-oak-style crown | Pale Moss 80 percent ground, 15 percent leaves, 40 percent trunk; creaking variant adds a Creaking Heart (certain) |
| Poplar (red, orange, yellow) | Poplar Log, with 1 to 4 branches | 7 + 0 to 4 | poplar crown, height 5 to 6, radius 5 to 8 (weighted 5,5,1,1), 15 percent side holes | shelf mushroom 40 percent; leaf color depends on variant |
| Azalea tree (underground) | Oak Log, bending | 4 + 0 to 2 | azalea or flowering azalea leaves (3 to 1) scattered | grows from a root system on Rooted Dirt on cave ceilings |
Fallen trees (logs lying down): Oak (length 4 to 7), Birch (5 to 8), Super Birch (5 to 15), Spruce (6 to 10), Jungle (4 to 11), Poplar (4 to 7). 10 percent of log blocks get a small mushroom on top (red or brown 2:1; poplar logs brown only plus shelf mushrooms 80 percent); oak and jungle stumps may carry vines. Huge Mushrooms (brown, red) have a stem and a cap with an extra 3-block cap radius for brown.

Per-biome tree counts per chunk (weighted: the first number occurs 90 percent of the time and the second 10 percent unless stated):
| Biome | Trees per chunk | Species mix |
|---|---|---|
| Plains | 0 or 1 (95/5) | oak, one third fancy oak with bees, 1.25 percent fallen oak |
| Forest | birch and oak with leaf litter, forest set 10/11 | oak default; 20 percent birch, 10 percent fancy oak, 1.25 percent fallen oak, 0.25 percent fallen birch |
| Birch Forest | 10/11 | birch (1.25 percent fallen) |
| Old Growth Birch Forest | 10/11 | tall birch 50 percent |
| Flower Forest | 6/7 | oak, 20 percent birch, 10 percent fancy oak |
| Dark Forest | 16 | dark oak 66.7 percent, oak, birch 20 percent, fancy oak 10 percent, huge red mushroom 5 percent, huge brown mushroom 2.5 percent |
| Dappled Forest | 6 | poplars as described |
| Taiga, Snowy Taiga | 10/11 (snowy: 0/1 over 9/1) | spruce, one third pine in taiga |
| Old Growth Pine Taiga | 10/11 | spruce, 30.8 percent mega pine, 2.6 percent mega spruce, 33 percent pine |
| Old Growth Spruce Taiga | 10/11 | spruce, one third mega spruce, one third pine |
| Grove | 10/11 | spruce on snow, one third pine on snow |
| Snowy Plains, Ice Spikes | 0/1 (9:1) | spruce |
| Jungle | 50/51 | jungle tree, 10 percent fancy oak, 50 percent bush, 33 percent mega jungle |
| Sparse Jungle | 2/3 | jungle tree, fancy oak 10 percent, bush 50 percent |
| Bamboo Jungle | 30/31 | grass, 70 percent mega jungle, 15 percent bush, 5 percent fancy oak |
| Savanna | 1/2 | oak, 80 percent acacia |
| Windswept Hills | 0/1 | oak, 66.6 percent spruce, 10 percent fancy oak |
| Windswept Forest | 3/4 | same |
| Swamp | 2/3 | swamp oak |
| Mangrove Swamp | 25 | mangrove, 85 percent tall |
| Cherry Grove | 10/11 | cherry |
| Meadow | one chunk in 100 | super birch with bees, half fancy oak with bees |
| Badlands (wooded) | 5/6 | oak with leaf litter |
| Oceans, rivers | 0/1 | oak, 10 percent fancy oak (only where land) |
| Pale Garden | 16 | pale oak 90 percent, creaking 10 percent |

### 2.10.3 Flowers and grasses
- Short Grass patches: Plains (noise count 10 or 5 chunks per attempt, 32 tries), forest (2 patches, 32 tries), normal (5), taiga (7, with Ferns in 4:1 ratio), jungle (25, Fern 1:3), savanna (20), meadow (16 tries), badlands (1).
- Tall Grass patches (rare): one chunk in 5 or 32 depending on biome, 96 tries; Large Fern patches in taiga biomes (one in 5).
- Dead Bush patches: swamp 4 tries, desert 2 patches, badlands 20 patches.
- Dry grass: badlands one chunk in 6 (64 tries), desert one chunk in 3; half short, half tall.
- Bush (the shrub block): one chunk in 4, 24 tries.
- Red Shrub: dappled forest, 8 tries.
- Flowers: default (Poppy 2:1 Dandelion), one chunk in 32, 64 tries; warm (same flowers), one chunk in 16 (jungle, savanna); plains (a mix), swamp (Blue Orchid), meadow (96 tries), Flower Forest (3 patches, one in 2 chunks, 96 tries of a wide mix), Cherry (Pink Petals 1 to 4 per block), Wildflowers (meadow, birch forest), Pale Garden (closed Eyeblossom, one chunk in 8 to 32). Forest Flowers add Lilac, Rose Bush, Peony, Lily of the Valley tall or small (one chunk in 7).
- Sunflower patch: Sunflower Plains, one chunk in 3, 96 tries.
- Leaf Litter patches: dark forest and similar, 2 patches, 32 tries.

### 2.10.4 Mushrooms, plants on water or sand
- Brown Mushroom: normal one chunk in 256; taiga one in 4; old growth taiga 3 attempts one in 4; swamp 2; dappled forest one in 2; each with 96 tries. Red Mushroom: normal one chunk in 512.
- Sugar Cane (reed): needs water adjacent below the placement block; heights 2 to 4 (biased low). Rates: normal one chunk in 6; swamp 1 in 3; badlands 1 in 5; desert every chunk; 20 tries within 4 blocks. Placed on the ground block next to water.
- Cactus: grows 1 to 3 tall, may bloom with a Cactus Flower (25 percent). Desert: 1 chunk in 6, 10 tries; badlands decorated 1 in 13.
- Pumpkin: one chunk in 300, 96 tries, on Grass Block. Melon: jungle one in 6, sparse jungle one in 64, 64 tries, on Grass Block.
- Sweet Berry Bush (fully grown): common one chunk in 32, rare one in 384.
- Lily Pad: Swamp, 4 patches of 10 tries on water.
- Bamboo (podzol variant 20 percent under it); firefly bush near water: 2 clusters of up to 20 tries near water; swamp variants 3.
- Vines: 127 attempts between Y 64 and Y 100 in jungles (also underground classic vines 256 tries in lush caves); vines grow down from leaves and walls.
- Underwater: Seagrass patches (short 30 percent tall at normal, 80 percent tall in deep, 60 percent in swamp, 40 percent river), counts 32 to 80; Kelp (cold 120, warm 80 attempts by noise) with stalks up to 9 and a top tip; Sea Pickle (1 in 16 chunks, 20 tries, 1 to 4 pickles); coral reefs (tree, claw, mushroom shapes) in Warm Ocean.

### 2.10.5 Disks, boulders, lakes, springs, ice
- Sand disk: 3 per chunk where water is present, radius 2 to 6, half-height 2; it replaces Dirt and Grass Block; Sandstone below air. Gravel disk radius 2 to 5. Clay disk radius 2 to 3, half-height 1, replaces Dirt and Clay. Mud grass disk: 1 attempt in mangrove.
- Forest Rock: mossy cobblestone boulders (2 per chunk) in old growth taiga.
- Lava lake: surface 1 in 200 chunks; underground 1 in 9 chunks at heights below -5 relative to the surface. Surface lakes are enclosed by Stone.
- Water spring: 25 per chunk, Y -64 to 192; lava spring: 20 per chunk, very biased toward the bottom (Y -64 to 312). Frozen-mountain lava springs sit in snow and ice.
- Iceberg: packed ice 1 in 16 chunks, blue ice 1 in 200, in frozen oceans. Ice Spike: 3 per chunk; Ice Patch disks of packed ice, radius 2 to 3. Blue Ice: 0 to 19 per chunk, Y 30 to 61.
- Desert Well: 1 in 1000 chunks in deserts, with suspicious sand holding loot.
- Pile features (hay, melon, pumpkin, snow, ice) belong to structures.

## 2.11 Underground features

- Amethyst geode: 1 in 24 chunks, Y -58 to 30; shell layers Smooth Basalt, Calcite, Amethyst Block (inner), Budding Amethyst (8.3 percent in the first layer); buds grow on inner faces; 95 percent crack; outer wall distance 4 to 6.
- Monster room: 10 per chunk at any height 0 to 319, and 4 per chunk Y -58 to -1; a small cobblestone room with a monster spawner and chests.
- Fossils: upper (Y 0 up) and lower (below Y -8), 1 in 64 chunks each, in deserts and swamps; coal or diamond overlay.
- Glow Lichen: 104 to 157 attempts per chunk on cave walls well below the surface (at least 13 blocks); also on Sulfur and Cinnabar.
- Dripstone: large dripstone 10 to 48 per chunk, column radius 3 to 19 (up to 16), height scale 0.4 to 2; clusters 48 to 96 per chunk; pointed dripstone 192 to 256 attempts with offsets; wind bending for blunt tips.
- Lush Caves: ceiling moss (125 patches radius 4 to 7), floor moss (125), cave vines (188), spore blossoms (25), azalea trees (1 to 2), clay pools (62), classic vines (256).
- Sulfur Caves: sulfur spike clusters (48 to 96) and spikes (192 to 256), rooted sulfur springs (1 to 2), sulfur pools with Potent Sulfur (256 tries).
- Deep Dark: sculk veins (204 to 250), sculk patches with catalysts (256 attempts).
- Pale Moss patches: 1 per chunk in Pale Garden.

## 2.12 Order of placement

Generation proceeds in these stages per chunk: shape (density), liquids and aquifers, surface rules, carvers (caves, ravines), then features by step. The feature step order is:
0. Raw generation (End islands).
1. Lakes (lava lakes, sulfur springs, sulfur pools).
2. Local modifications (geodes, icebergs, forest rocks, large dripstone).
3. Underground structures (monster rooms, fossils).
4. Surface structures (desert wells, blue ice, ice spikes, bush clusters).
5. Strongholds.
6. Underground ores (all ore and disk features, plus underwater magma).
7. Underground decoration (infested stone, dripstone, sculk, sulfur spikes).
8. Fluid springs.
9. Vegetal decoration (trees, flowers, grass, mushrooms, sugar cane, kelp, pumpkin and so on).
10. Top layer (freeze-top-layer).
Within each step, features run in the order they are listed for the biome; trees run before flowers so flowers can sit between.

## 2.13 Nether and End (brief)
- Nether: height 128, sea level 32, filled with Netherrack and Lava ocean. Biomes (selected by temperature and humidity noises plus an offset): Nether Wastes (0,0), Soul Sand Valley (humidity -0.5), Crimson Forest (temperature 0.4), Warped Forest (humidity 0.5, offset 0.375), Basalt Deltas (temperature -0.5, offset 0.175). Carver: nether cave (chance 0.2, up to 9, Y 0 to 126). Features: lava and fire springs, glowstone, magma, quartz ore, gold ore, ancient debris, soul fire, fungi, vines.
- End: height 128, base End Stone, no water; biomes Main End, Highlands, Midlands, Barrens, Small End Islands (with 8x4 density cells).

## Unverified
- Exact octave wavelengths in blocks and the shift noise magnitude.
- The shapes of quarter and half negative scaling in the density formula (inferred from names).
- Per-slice assignment of biomes to the helper choices (inferred standard assignment from program structure).
- Surface depth formula and the badlands band layout (inferred).
- Lava below Y -54 for carvers, replaceable materials for carvers, and exact tunnel generation steps.
- Tree geometry beyond the height formula and the foliage parameters listed.
- Frozen ocean ice-hole warm patches, aquifer fluid-level mixing, and large-vein richness mix.
- Nether and End layout beyond the parameters listed.


# 3 Generated Structures and Sites

Structures are pre-designed buildings, ruins, dungeons and complexes that the world generator places while it creates terrain. This section describes which structures exist, where and how often they appear, how composite structures are assembled, what happens to their blocks when they are placed, what they contain, which creatures live in them, and the special trial spawner and vault machinery of the Trial Chambers. Terrain shaping and ore placement are described elsewhere; terrain is mentioned here only where a structure depends on it.

Time convention: the game runs at 20 ticks per second (confirmed in the program constants). So 20 ticks is 1 second, 1,200 ticks is 1 minute, and 24,000 ticks is one game day (20 minutes).

## 3.1 Overview of generation

### 3.1.1 Structure sets and structure types

Every structure type belongs to a "structure set", which owns the rules for where candidate positions occur. A set may hold several structure types with weights; when a candidate position is chosen, one of the set's structure types whose biome rule is satisfied at that position is selected by weight. Each type then has its own biome restriction, its own generation step, optional creature-spawn overrides, and optional terrain adaptation.

The structure sets, and the structure types they contain, are:

| Set | Structure types (weight) |
|---|---|
| Abandoned Camps | 18 biome-specific camps, weight 1 each |
| Ancient Cities | Ancient City |
| Buried Treasures | Buried Treasure |
| Desert Pyramids | Desert Pyramid |
| End Cities | End City |
| Igloos | Igloo |
| Jungle Temples | Jungle Temple |
| Mineshafts | Mineshaft (1), Mesa Mineshaft (1) |
| Nether Complexes | Nether Fortress (2), Bastion Remnant (3) |
| Nether Fossils | Nether Fossil |
| Ocean Monuments | Ocean Monument |
| Ocean Ruins | Cold Ocean Ruin (1), Warm Ocean Ruin (1) |
| Pillager Outposts | Pillager Outpost |
| Ruined Portals | seven variants, weight 1 each (standard, desert, jungle, swamp, mountain, ocean, nether) |
| Shipwrecks | Shipwreck (1), Beached Shipwreck (1) |
| Strongholds | Stronghold |
| Swamp Huts | Swamp Hut |
| Trail Ruins | Trail Ruins |
| Trial Chambers | Trial Chambers |
| Villages | five villages (plains, desert, savanna, snowy, taiga), weight 1 each |
| Woodland Mansions | Woodland Mansion |

Because the weights inside a set are compared only among types whose biome rule accepts the position (inferred), a Village in a plains area is always the plains village, and so on.

### 3.1.2 Placement rules

Two placement algorithms exist.

**Random spread.** The world is divided into square regions, each "spacing" chunks wide (a chunk is 16 by 16 blocks). In each region exactly one candidate chunk is chosen using the world seed, the region coordinates and a per-set seed offset. The candidate is placed at an offset of 0 up to (spacing minus separation) chunks, exclusive, from the region's corner along each axis. The separation value is therefore the guaranteed minimum gap, in chunks, between candidates in neighbouring regions. Most sets use a uniform offset; End Cities, Ocean Monuments and Woodland Mansions use a "triangular" spread, which clusters candidates toward the middle of the allowed range (inferred from the name and the way the offset is evaluated). A candidate becomes a real structure only if the biome at the structure's reference point is allowed (see 3.1.3).

**Concentric rings.** Used only by Strongholds: 128 strongholds are laid out in rings around the world origin, with ring distance 32 and spread 3, and are biased toward the biomes in the "stronghold biased" group when choosing exact positions.

Two modifiers exist on random spread:
- A **frequency** below 1 makes each candidate succeed only with that probability. Pillager Outposts use 0.2; Buried Treasure uses 0.01; Mineshafts use 0.004. Three legacy variants decide how the per-position random roll is seeded; the effect is a deterministic per-position random check.
- An **exclusion zone** forbids a structure within a number of chunks of another set. Pillager Outposts may not generate within 10 chunks of a Village.

Placement table (spacing and separation in chunks; region size in blocks is spacing times 16):

| Set | Spacing | Separation | Notes |
|---|---|---|---|
| Abandoned Camps | 37 | 8 | |
| Ancient Cities | 24 | 8 | |
| Buried Treasures | 1 | 0 | frequency 0.01; every chunk rolls; locate point offset 9 blocks in x and z |
| Desert Pyramids | 32 | 8 | |
| End Cities | 20 | 11 | triangular |
| Igloos | 32 | 8 | |
| Jungle Temples | 32 | 8 | |
| Mineshafts | 1 | 0 | frequency 0.004; every chunk rolls |
| Nether Complexes | 27 | 4 | 40% Fortress, 60% Bastion by weight |
| Nether Fossils | 2 | 1 | very dense |
| Ocean Monuments | 32 | 5 | triangular |
| Ocean Ruins | 20 | 8 | |
| Pillager Outposts | 32 | 8 | frequency 0.2; 10 chunk exclusion around Villages |
| Ruined Portals | 40 | 15 | |
| Shipwrecks | 24 | 4 | |
| Strongholds | rings | rings | 128 total |
| Swamp Huts | 32 | 8 | |
| Trail Ruins | 34 | 8 | |
| Trial Chambers | 34 | 12 | |
| Villages | 34 | 8 | |
| Woodland Mansions | 80 | 20 | triangular |

### 3.1.3 Biome restrictions

Each structure type names a biome group it may occupy. Summary (group names such as "any ocean" refer to the standard biome families):

| Structure | Allowed biomes |
|---|---|
| Abandoned Camp (each of 18 kinds) | exactly one biome each: Bamboo Jungle, Birch Forest, Cherry Grove, Dappled Forest, Flower Forest, Forest, Meadow, Old Growth Pine Taiga, Old Growth Birch Forest, Old Growth Spruce Taiga, Pale Garden, Savanna, Snowy Taiga, Sparse Jungle, Swamp, Taiga, Windswept Forest, Wooded Badlands |
| Ancient City | Deep Dark |
| Bastion Remnant | Crimson Forest, Nether Wastes, Soul Sand Valley, Warped Forest |
| Buried Treasure | any beach |
| Desert Pyramid | Desert |
| End City | End Highlands, End Midlands |
| Igloo | Snowy Taiga, Snowy Plains, Snowy Slopes |
| Jungle Temple | Bamboo Jungle, Jungle |
| Mineshaft | any ocean, river, beach, mountain, hill, taiga, jungle, forest; plus Stony Shore, Mushroom Fields, Ice Spikes, Windswept Savanna, Desert, Savanna, Snowy Plains, Plains, Sunflower Plains, Swamp, Mangrove Swamp, Savanna Plateau, Dripstone Caves, Lush Caves, Sulfur Caves |
| Mesa Mineshaft | any badlands |
| Nether Fortress | any Nether biome |
| Nether Fossil | Soul Sand Valley |
| Ocean Monument | any deep ocean |
| Cold Ocean Ruin | Frozen Ocean, Cold Ocean, Ocean, Deep Frozen Ocean, Deep Cold Ocean, Deep Ocean |
| Warm Ocean Ruin | Lukewarm Ocean, Warm Ocean, Deep Lukewarm Ocean |
| Pillager Outpost | Desert, Plains, Savanna, Snowy Plains, Taiga, Grove, any mountain |
| Ruined Portal (standard) | any beach, river, taiga, forest; Mushroom Fields, Ice Spikes, Dripstone Caves, Lush Caves, Sulfur Caves, Savanna, Snowy Plains, Plains, Sunflower Plains |
| Ruined Portal (desert) | Desert |
| Ruined Portal (jungle) | any jungle |
| Ruined Portal (swamp) | Swamp, Mangrove Swamp |
| Ruined Portal (mountain) | any badlands, any hill, Savanna Plateau, Windswept Savanna, Stony Shore, any mountain |
| Ruined Portal (ocean) | any ocean |
| Ruined Portal (nether) | any Nether biome |
| Shipwreck | any ocean |
| Beached Shipwreck | any beach |
| Stronghold | any Overworld biome |
| Swamp Hut | Swamp |
| Trail Ruins | Taiga, Snowy Taiga, Old Growth Pine Taiga, Old Growth Spruce Taiga, Old Growth Birch Forest, Jungle |
| Trial Chambers | nearly every land and ocean biome: all oceans, rivers, beaches, plains and forest types, taigas, jungles, savannas, badlands, swamps, mountains and peaks, Mushroom Fields, Ice Spikes, Dripstone Caves, Lush Caves and Sulfur Caves. Excluded: Deep Dark and Nether and End biomes |
| Village, plains | Plains, Meadow |
| Village, desert | Desert |
| Village, savanna | Savanna |
| Village, snowy | Snowy Plains |
| Village, taiga | Taiga |
| Woodland Mansion | Dark Forest, Pale Garden |

(The Trial Chambers exclusion list is inferred from the biome list not including Deep Dark, Nether or End members.)

### 3.1.4 Generation timing and steps

Structure positions are decided early, when a chunk first reaches the "structure starts" stage of generation, before blocks exist; the structure's bounding region is then recorded in every chunk it overlaps. The blocks of each piece are written into a chunk when that chunk is decorated, so a large structure appears gradually as its chunks are generated, and any piece is only written inside the chunk currently being built (inferred from the standard generation pipeline). Structures are therefore generated purely by proximity of generating chunks, never by player action.

Decoration is split into ordered steps: raw generation, lakes, local modifications, underground structures, surface structures, strongholds, underground ores, underground decoration, fluid springs, vegetal decoration, and top layer modification. Each structure type is assigned one of three steps, which fixes the order in which structures write their blocks relative to ores, vegetation and other features:

- **Underground structures:** Buried Treasure, both Mineshafts, Trail Ruins, Trial Chambers.
- **Surface structures:** Abandoned Camps, Bastion Remnant, Desert Pyramid, End City, Igloo, Jungle Temple, Woodland Mansion, Ocean Monument, Ocean Ruins, Pillager Outpost, all Ruined Portals, Shipwrecks, Stronghold, Swamp Hut, all Villages.
- **Underground decoration:** Ancient City, Nether Fortress, Nether Fossil.

Because features run after the structure in later steps, vegetation, ore veins and the like can then grow on or near structures, subject to the protected-block rule in 3.3.

### 3.1.5 Terrain adaptation

Jigsaw structures can declare how the surrounding terrain is reshaped to fit them:
- **Thin beard** (Villages, Camps, Pillager Outposts, Nether Fossil): a thin layer of terrain is added under pieces and carved from above, so buildings sit flush with the ground without large earthworks.
- **Box beard** (Ancient City): terrain is shaped within the box around each piece (inferred).
- **Bury** (Trail Ruins, Stronghold): the structure is buried; solid terrain is built to cover it.
- **Encapsulate** (Trial Chambers): solid terrain is formed around the structure so that it is enclosed inside the ground even under oceans or open air.
- Other structures leave the terrain unchanged.

## 3.2 How composite structures are assembled (jigsaw joining)

Villages, Pillager Outposts, Ancient Cities, Bastion Remnants, Trail Ruins, Trial Chambers and Abandoned Camps are built from a library of small saved templates joined together by connector ("jigsaw") blocks.

### 3.2.1 Structure-level parameters

Each jigsaw structure declares:
- A **start pool** and, for some, a named start connector.
- A **start height**: an absolute height, or a range. Villages, Outposts and Camps start at height 0 added to the terrain surface (the starting piece is projected onto the surface height). Ancient City starts at absolute Y minus 27. Bastion Remnants at absolute Y 33. Trail Ruins starts 15 blocks below the surface (absolute minus 15 added to the surface height). Trial Chambers picks a start height uniformly between Y minus 40 and Y minus 20, inclusive.
- A **size**, which is the maximum chain depth: the number of connections allowed between the starting piece and the farthest piece. Villages: 6. Bastion: 6. Pillager Outpost: 7. Ancient City: 7. Trail Ruins: 7. Trial Chambers: 20. Abandoned Camps: 2 (a tent plus one camp piece).
- A **maximum distance from center**, the horizontal (and bounding) limit within which every piece must lie: 80 blocks for Villages, Outposts, Bastions, Trail Ruins and Camps; 116 blocks for Ancient Cities and Trial Chambers.
- An **expansion hack** flag. True for Villages, Pillager Outposts and Camps; false for the others (inferred: it enables the older village style of letting the first-generation pieces expand freely).
- Optional **dimension padding** (Trial Chambers: 10 blocks kept clear of the top and bottom of the world, inferred) and **liquid settings** (Trial Chambers ignore waterlogging, meaning pieces do not become waterlogged by surrounding water, inferred).

### 3.2.2 Template pools

A template pool is a weighted list of elements plus an optional **fallback pool** used when no element fits. Element kinds in use:
- single or legacy single template elements (the large majority);
- list elements (several templates placed together at the same location, for example the Pillager Outpost watchtower base followed by an overgrown overlay);
- feature elements (a generated plant, tree, hay pile, etc. is placed instead of a building: oak, acacia, spruce, pine, cactus, hay, melon, pumpkin, snow, ice, berry bush, taiga grass, flowers, bamboo, sculk patch);
- empty elements (nothing is placed; used to leave gaps and thin out decoration).

Each template element may carry a **processor list** (see 3.3) and a **projection**: "rigid" (placed as saved) or "terrain matching" (the piece bends to follow the ground; used only for village streets, 183 elements).

### 3.2.3 Connectors

Each template contains jigsaw blocks. Each connector has: a **name** (what it is), a **target** (the name of connector it wants to join to), a **pool** (the pool from which the neighbour is drawn), a **joint type** (rollable, meaning the neighbour may be rotated freely about the connector axis, or aligned, meaning it must keep orientation), and a **final block** (the block the connector turns into after generation, for example path, dirt, air, or a bamboo base). Joining works like this:

1. The generator places the start piece, then queues each of its connectors.
2. For a connector it draws an element from the named pool by weight, tries the element's connectors that have a name equal to the first connector's target, and rotates the candidate to fit.
3. The candidate is rejected if it overlaps pieces already placed (other than the parent) or would leave the allowed distance box or depth; the generator then tries other elements and rotations, and finally the pool's fallback.
4. When accepted, the piece is placed and its own connectors are queued, until the depth limit is reached. At the maximum depth, connectors that would extend further are still resolved only through terminator or fallback pools where those exist, otherwise are removed.
5. After placement, each connector is replaced by its final block.

(Steps 2 to 5 are the standard jigsaw behaviour; the data confirm the connector fields, the fallback pools and the depth and distance parameters.)

Pool aliases let one structure redirect named pool slots to randomly chosen targets at generation time; Trial Chambers use this (3.8).

## 3.3 Processors

A processor list is applied to every block of a template as it is placed. Processor kinds in use:
- **Block rot:** each block is kept with a given probability (the "integrity"), otherwise removed. Used to give ruins missing blocks.
- **Rule processors:** a block of a given kind (matched always, or with a probability, or by tag, or by exact state) is replaced by another state, optionally only where the existing world block at that position matches (for example only over water) or by distance along an axis.
- **Protected blocks:** blocks in the "features cannot replace" group are never overwritten. That group is: the unbreakable bottom-layer block, Spawner, Chest, End Portal Frame, Reinforced Deepslate, Trial Spawner, Vault.
- **Capped rules:** a rule that may fire at most a set number of times per template.
- **Loot appending:** a rule that attaches a loot table to a replaced block that can hold one.

### 3.3.1 Village processors

- **Street lists** (plains, savanna, snowy or taiga): where a Path block would sit over water, it becomes planks of the local wood (oak for plains, acacia for savanna, spruce for snowy and taiga; snowy and taiga also do this over Ice). Path blocks become Grass Block with probability 0.1 (plains) or 0.2 (savanna, snowy, taiga). Grass Block and Dirt over water become Water, so streets do not leave stray land in water.
- **Mossify lists:** Cobblestone becomes Mossy Cobblestone with probability 0.1, 0.2 or 0.7 depending on the list (plains houses use 0.1, plains town centers use 0.2 or 0.7 as alternates, taiga uses 0.1).
- **Farm lists:** wheat in farm templates is replaced by other crops: plains: carrots 0.3, potatoes 0.2, beetroots 0.1, remaining wheat; desert: beetroots 0.2, melon stems 0.1; savanna: melon stems 0.1; snowy: carrots 0.1, potatoes 0.8; taiga: pumpkin stems 0.3, potatoes 0.2.
- **Zombie (abandoned) village lists:** doors are removed, torches (and in snowy villages lanterns) are removed, windows of glass panes become cobweb 0.5 or brown stained glass pane, and local blocks become cobweb: plains (Cobblestone 0.07, Mossy Cobblestone 0.07, White Terracotta 0.07, Oak Log 0.05, Oak Planks 0.1, Oak Stairs 0.1, Stripped Oak Log 0.02; and Cobblestone becomes Mossy Cobblestone 0.8), desert (Smooth Sandstone 0.08 and its stairs and slab 0.08, Cut Sandstone 0.1, Terracotta 0.08), savanna (Acacia Planks 0.2, Acacia Stairs 0.2, Acacia Log 0.05, Acacia Wood 0.05, Orange, Yellow and Red Terracotta 0.05 each), snowy (Spruce Planks 0.2, Spruce Slab 0.4, Stripped Spruce Log 0.05, Stripped Spruce Wood 0.05), taiga (Cobblestone 0.08, Spruce Log 0.08; Cobblestone to Mossy 0.8; campfires are extinguished). Farm crops follow the biome mix above.

### 3.3.2 Ancient City processors

All city pieces (generic and start lists): Deepslate Bricks become Cracked Deepslate Bricks with probability 0.3, Deepslate Tiles become Cracked Deepslate Tiles with probability 0.3, Soul Lanterns vanish with probability 0.05. Generic and wall lists also apply block rot with integrity 0.95 to deepslate-type blocks (deepslate, bricks, tiles, their slabs, stairs and walls, cobbled deepslate, cracked variants and Gray Wool), and wall pieces additionally remove Deepslate Tile Slabs with probability 0.3. Protected blocks are never altered.

### 3.3.3 Bastion Remnant processors

Several lists weather the blackstone architecture. Common rules: Polished Blackstone Bricks become Cracked ones with probability 0.1 (stable), 0.3 (generic, bridge, housing, roof, treasure variants use 0.3 or 0.35) or 0.4 (rampart); Blackstone vanishes with probability 0.0001; Gold Block becomes Cracked Polished Blackstone Bricks with probability 0.3 (0.1 on side walls, 0.6 at the entrance); Gilded Blackstone becomes plain Blackstone with probability 0.5 while plain Blackstone becomes Gilded Blackstone with probability 0.01, which makes gilded blocks rare. Specific lists: bottom ramparts turn Magma Block into cracked bricks with probability 0.75; high ramparts delete blocks by a distance-weighted chance up to 0.05; high walls remove 1 percent, crack 50 percent and turn 30 percent of bricks into Blackstone; roofs crack 30 percent, delete 15 percent and darken 30 percent of bricks; entrance pieces delete half of their Chiseled Polished Blackstone; treasure rooms crack 35 percent of bricks and 10 percent of chiseled blocks.

### 3.3.4 Other processors

- **Pillager Outpost rot:** the overgrown overlay keeps only 5 percent of its blocks.
- **Trial Chambers copper bulb aging:** each Waxed Copper Bulb is replaced, lit and unpowered, by Waxed Exposed Copper Bulb with probability 0.5, Waxed Weathered with probability one third, Waxed Oxidized with probability 0.1 (evaluated in that order). Protected blocks are kept.
- **Trail Ruins archaeology:** Gravel becomes Dirt with probability 0.2, Coarse Dirt with probability 0.1; Mud Bricks become Packed Mud with probability 0.1; and Gravel becomes Suspicious Gravel with attached loot, capped per piece (see 3.9).
- **Fossil lists (used by the fossil feature):** block rot at integrity 0.9 (ordinary), or 0.1 (coal and diamond variants); in the diamond variant Coal Ore becomes Deepslate Diamond Ore.
- **Ocean ruins and shipwrecks** reduce blocks by integrity values (see their entries).

## 3.4 Villages

### 3.4.1 Overview and variants

Villages are clusters of houses, workplaces, farms, animal pens, decoration and streets around a central meeting point containing a bell, generated in five styles: plains (also in Meadow), desert, savanna, snowy and taiga. Each uses its own template set and chain depth 6 within 80 blocks of the center, starts at the ground surface, and uses thin terrain beards. The start piece is a town center; the layout grows outward as streets, then houses and decoration from per-style pools. Streets and terminators close off roads; each style has a terminator pool as the fallback for houses and streets.

### 3.4.2 Abandoned variant

Each style can generate as a ruined, zombie-infested variant with a small weight in the town center pool: plains 4 of 204 (about 2 percent), desert 5 of 250 (2 percent), savanna 9 of 459 (2 percent), taiga 2 of 100 (2 percent). The snowy start pool lists only the normal centers (306 total weight), so snowy villages never start in the abandoned form (the abandoned snowy template set exists in the data but is not reachable from the start pool, inferred). The abandoned variant uses the zombie processor lists of 3.3.1, villager pools that contain only unemployed villagers and Nitwits (here Zombie Villagers appear as part of the templates), and cobwebbed, doorless buildings.

### 3.4.3 Buildings by style

Per style, the weights shown are the pool weights (relative likelihood among the entries offered at one connector).

- **Plains houses:** small house (16 across 8 templates), medium house (4), big house (2), butcher shop (4), tool smith (2), fletcher (2), shepherd (2), armorer (2), fisher cottage (2), tannery (2), cartographer (1), library (6), mason (2), weaponsmith (2), temple (4), stable (2 plus a second 2), large farm (4), small farm (4), animal pen (7), accessory (1), meeting point (3 plus 1), and empty (10). Town centers: fountain and meeting point variants.
- **Desert houses:** small house (15), medium house (4), butcher (2), tool smith (2), fletcher (2), shepherd (2), armorer (1), fisher (2), tannery (2), cartographer (2), library (2), mason (2), weaponsmith (2), temple (4), large farm (11), farm (8), animal pen (4), empty (5). Also a camel spawn point.
- **Savanna houses:** small house (16), medium house (4), butcher (4), tool smith (2), fletcher (2), shepherd (7), armorer (1), fisher (3), tannery (2), cartographer (2), library (2), mason (2), weaponsmith (4), temple (5), large farm (10), small farm (4), animal pen (6), empty (5).
- **Snowy houses:** small house (17), medium house (6), butcher (4), tool smith (2), fletcher (2), shepherd (3), armorer (2 templates, weight 2), fisher (2), tannery (2), cartographer (2), library (2), mason (4), weaponsmith (2), temple (2), farm (6), animal pen (4), empty (6).
- **Taiga houses:** small house (20), medium house (8), butcher (2), tool smith (2), fletcher (2), shepherd (2), armorer (1 plus 1), fisher (3), tannery (2), cartographer (2), library (2), mason (2), weaponsmith (4), temple (2), large farm (12), small farm (1), animal pen (2), empty (6).
- **Streets** per style: corners, straights, crossroads, turns (and squares in desert and snowy, splits in savanna), straights being by far the most common.
- **Decoration** per style: lamps and lamp posts (taiga also has 6 decoration variants), small trees (oak, acacia, spruce, pine), hay piles, cactus patches (desert), melon piles (savanna), snow and ice piles (snowy), pumpkin piles, taiga grass and berry bushes (taiga), flowers (plains), and empty slots.

### 3.4.4 Inhabitants and animals

- **Villagers:** from a villager pool, each home or workplace connector yields an unemployed villager with weight 10, a Nitwit with weight 1, and (in normal villages) a baby villager with weight 1. Their professions are assigned later by the job-site blocks they claim (described in the villager section).
- **Iron Golem:** placed by a dedicated pool (one Iron Golem).
- **Animals** in pens: cow (7), pig (7), horse (5 variants), sheep (2 colour variants), or nothing (5). Butcher pens: cow (3), pig (3), sheep (2).
- **Cats** wander in: ten coat variants (Black, British Shorthair, Calico, Persian, Ragdoll, Red, Siamese, Tabby, White, Jellie) each weight 1, or nothing with weight 3.
- Taiga templates contain an armor stand.

### 3.4.5 Village chests and barrels

Houses and workplaces hold loot. Each table's contents are summarized (rolls are the number of picks from the weighted list; counts are per pick):

| Container | Rolls | Typical contents |
|---|---|---|
| Armorer | 1 to 5 | Iron Ingot, Bread, Iron Helmet, Emerald |
| Butcher | 1 to 5 | Emerald, Porkchop, Wheat, Beef, Mutton, Coal |
| Cartographer | 1 to 5 plus 1 chance | Map, Paper, Compass, Bread, Stick; 1 pick of Bundle or nothing (weight 2) |
| Desert house | 3 to 8 plus 1 | Clay Ball, Green Dye, Cactus, Wheat, Bread, Book, Dead Bush, Emerald; Bundle or nothing |
| Fisher | 1 to 5 | Emerald, Cod, Salmon, Water Bucket, Barrel, Wheat Seeds, Coal |
| Fletcher | 1 to 5 | Emerald, Arrow, Feather, Egg, Flint, Stick |
| Mason | 1 to 5 | Clay Ball, Flower Pot, Stone, Stone Bricks, Bread, Yellow Dye, Smooth Stone, Emerald |
| Plains house | 3 to 8 plus 1 | Gold Nugget, Dandelion, Poppy, Potato, Bread, Apple, Book, Feather, Emerald, Oak Sapling; Bundle or nothing |
| Savanna house | 3 to 8 plus 1 | Gold Nugget, Short Grass, Tall Grass, Bread, Wheat Seeds, Emerald, Acacia Sapling, Saddle, Torch, Bucket; Bundle or nothing |
| Shepherd | 1 to 5 | wool (White, Black, Gray, Brown, Light Gray), Emerald, Shears, Wheat |
| Snowy house | 3 to 8 plus 1 | Blue Ice, Snow Block, Potato, Bread, Beetroot Seeds, Beetroot Soup, Furnace, Emerald, Snowball, Coal; Bundle or nothing |
| Taiga house | 3 to 8 plus 1 | Iron Nugget, Fern, Large Fern, Potato, Sweet Berries, Bread, Pumpkin Seeds, Pumpkin Pie, Emerald, Spruce Sapling, Spruce Sign, Spruce Log; Bundle or nothing |
| Tannery | 1 to 5 plus 1 | Leather, Leather armor pieces, Bread, Saddle, Emerald; Bundle or nothing |
| Temple | 3 to 8 | Redstone, Bread, Rotten Flesh, Lapis Lazuli, Gold Ingot, Emerald |
| Toolsmith | 3 to 8 | Diamond, Iron Ingot, Gold Ingot, Bread, Iron Pickaxe, Coal, Stick, Iron Shovel |
| Weaponsmith | 3 to 8 plus 1 | Diamond, Iron Ingot, Gold Ingot, Bread, Apple, iron tools and armor, Iron and Copper Spears, Obsidian, Oak Sapling, Saddle, horse armors; Bundle or nothing |

Which templates carry which table: the shepherd, armorer and small-house tables appear only in the snowy templates listed (snowy armorer house, snowy shepherd's house, snowy small house); the plains cartographer, fisher cottage, tannery, weaponsmith and plain-house tables appear in the plains templates; the desert tool smith, weaponsmith, temple and houses in desert; savanna butcher, mason, cartographer, tannery, weaponsmith and houses in savanna; taiga fletcher, tool smith, cartographer, tannery, weaponsmith and houses in taiga.

## 3.5 Pillager Outpost

A fortified watchtower base with prisoners and loot, in Desert, Plains, Savanna, Snowy Plains, Taiga, Grove and mountain biomes, rare because only 1 in 5 candidates succeed and it never appears within 10 chunks of a village. It starts on the surface (start pool of base plates, projected to the surface; height 0; depth 7; radius 80; thin beard; expansion hack on).

Pieces: a base plate, a tower pool (a single Watchtower combined with an overgrown overlay, which keeps only 5 percent of its blocks), and a feature-plate pool whose entries (weights) are: cage (2 templates, weight 2 each), cage with Allays (1), logs (1), tent (2 templates, weight 2 each), targets (1), empty (6). Templates contain 2 chests, an Iron Golem, and 2 Allays in cages.

Creatures: natural monster spawning inside the structure's whole bounding box is overridden so that only Pillagers (count 1, weight 1) spawn there.

Chest loot: 0 to 1 Crossbow; 2 to 3 picks of Wheat (3 to 5), Potato (2 to 5), Carrot (3 to 5) by weight 7, 5, 5; 1 to 3 Dark Oak Log (2 to 3); 2 to 3 picks of Bottle o' Enchanting (weight 7), String, Arrow, Tripwire Hook, Iron Ingot, Enchanted Book; 0 to 1 Goat Horn; one roll of nothing (3) or Sentry Armor Trim template (weight 1, count 2).

## 3.6 Abandoned Camps

New small survival camps (a tent plus a camp), one variant for each of 18 biomes listed in 3.1.3, spacing 37 and separation 8. Chain depth 2, radius 80, thin beard.

- **Tents:** a pool of 10 tent templates per biome, 8 by 8 base, 8 to 13 tall, made of wool stairs, fences and a bed; each contains a barrel and two connectors (one to the camp pool, one to a tree).
- **Camps:** the camp pool for each biome contains 15 default chest camps, 15 default barrel camps, 15 default "special" camps, plus 4 biome-specific camps; total weight 49, so a biome-specific camp appears about 8 percent of the time. Camp pieces are 10 blocks square with a campfire and decorations, and carry either a chest, a barrel, or a hidden Oxidized Copper Chest with Oxidized Copper Lantern (special camps).
- **Trees:** connectors place biome-appropriate trees (bamboo, oak, fancy oak with bees, birch, birch with bees, super birch with bees, spruce, thick spruce, spruce on snow, pine, mega pine, jungle, mega jungle, acacia, cherry, cherry with bees, pale oak, and red, orange and yellow poplars for dappled forest).
- **Entities:** Cushion entities are placed in camps.

Loot:
- **Common chest:** 4 to 6 picks (equal weight) from Arrow (4), Map, Bone (2 to 4), Cobweb, Compass, Map (1 to 2), Gunpowder (2 to 4), Fishing Rod, Flint and Steel, Glass Bottle (1 to 4), Lead (1 to 3), Leather (1 to 4), Bundle, Rabbit Hide (1 to 4), Saddle, White Candle (1 to 3); then 2 picks from Bow, Bucket, Copper Axe, Copper Boots, Copper Chestplate, Copper Leggings, Copper Spear, Copper Sword, Spyglass, Shears; then 1 locator map from eight kinds that lead to other camps (Bamboo Jungle, Cherry Grove, Birch Forest, Dappled Forest, Flower Forest, Pale Garden, Swamp, Windswept Forest).
- **Secret (copper) chest:** 2 picks from Diamond and four potions (Healing, Leaping, Night Vision, Swiftness); 4 to 6 picks from Map, Copper Ingot (1 to 2), Gold Ingot (1 to 2), Iron Ingot; 0 to 1 of Iron Axe, Iron Boots, Iron Leggings, Iron Spear; and 1 treasure map from seven: Ancient City, Trial Chambers, Mineshaft, Desert Pyramid, Jungle Temple, Warm Ocean Ruins, Woodland Mansion.
- **Barrel:** 4 to 8 picks from Arrow (1 to 3), Bone, Bowl, Bread, Coal, Cobweb, Glass Bottle, Leather, Rabbit Hide, String, Wheat, White Candle, White Cushion (1 to 2), Straw Bed (2 to 4); then 1 pick of Bundle, Wooden Axe or Fishing Rod.

## 3.7 Ancient City

A huge deepslate city in the Deep Dark biome far underground (start at absolute Y minus 27; depth 7; radius 116; box beard; no expansion hack; underground decoration step). Spacing 24, separation 8.

- **Layout:** the start pool picks one of 3 city-center variants anchored by a special connector. Walls (intact horizontal, stairs, passage, bridge, L shapes, corners, intersections; ruined corners and stair walls), city entrance paths (5 variants plus a connector), and a structure pool: barracks (4), chambers (12 across 3), sauna (4), small statue (4), large ruin (1), tall ruins (6 across 4), camps (1), medium ruins (2), small ruins (2), large pillar (1), medium pillar (1), ice box (list), and empty (7). A sculk patch feature pool (6 weight sculk patches, 1 empty) spreads Sculk through the city; Sculk Shriekers and Sensors come from that feature and from templates (templates contain 10 Sculk Sensors, 165 Reinforced Deepslate blocks, 131 Soul Lanterns).
- **Processors:** see 3.3.2.
- **Creatures:** all natural spawning (every mob category, including ambient, water and underground water creatures) inside the whole bounding box is suppressed. The danger is the Warden, which is summoned by Sculk Shriekers rather than placed (described under the Warden).
- **Loot:** 14 templates carry 13 chests plus an ice box. Main chest: 5 to 10 picks by weight from the long list: Enchanted Golden Apple (1 to 2), Music Disc Otherside (weight 1), Compass, Sculk Catalyst (1 to 2), enchanted Diamond Hoe, Lead, Diamond Horse Armor, Leather, Music Disc 13, Music Disc Cat, enchanted Diamond Leggings, Enchanted Book (weights 3 and 5 variants), Sculk (4 to 10), Sculk Sensor (1 to 3), Candle (1 to 4), Amethyst Shard (1 to 15), Bottle o' Enchanting (1 to 3), Glow Berries (1 to 15), enchanted Iron Leggings, Echo Shard (1 to 3), Disc Fragment 5 (1 to 3), Strong Regeneration Potion (1 to 3), Book (3 to 10), Bone (1 to 15), Soul Torch (1 to 15), Coal (6 to 15); plus 1 roll of nothing (weight 75), Ward Armor Trim (4) or Silence Armor Trim (1). Enchanted gear is enchanted as if at enchantment level 20 to 39 (leggings) or 30 to 50 (hoe, diamond leggings), at 80 to 100 percent damage on the hoe. Ice box: 4 to 10 picks of Suspicious Stew (2 to 6), Golden Carrot (1 to 10), Baked Potato (1 to 10), Packed Ice (2 to 6, weight 2), Snowball (2 to 6, weight 4).

## 3.8 Trial Chambers

### 3.8.1 Structure

A very large underground complex of copper-lit chambers and corridors, generated in nearly every biome (3.1.3). Start pool: the chamber end piece (2 variants), depth 20, radius 116, start between Y minus 40 and minus 20, encapsulating terrain adaptation, underground structures step, spacing 34, separation 12. All natural creature spawning is suppressed within each piece's bounding box.

Pieces and pools: 191 templates in total. Atrium pool (bogged, breeze, spiral and spider reliefs, plus 3 grand staircases); corridor pool (two plates, 3 intersections, atrium connector, 3 entrances); hallway pool, with weights: chamber (600 across 4), assembly (150), eruption (150), slanted (150), pedestal (150), cache, corners, staircases, rubble chambers, connectors; and a fallback pool of rubble pieces. Chambers include chamber variants with names: assembly (columns, covers, platforms, hanging pieces, spawner pieces, staircases), eruption, pedestal, slanted (hallways, quadrants, ramps, an ominous upper arm), plus add-ons (stacked walkways, grate bridges, platforms, staircase down, a breeze-themed one). Corridor add-ons (lower, middle, middle-upper) offer staircases, walls, ladders, an arrow dispenser, bridges, walkways, chandeliers, decoration, heads and reward items. Decor pool: pots (empty, dead bush, undecorated, flow, guster, scrape), candles (4), barrel, beds (15 colours at weight 3 and pink at 1, in a separate pool), disposal. Chest pools: supply, plus reward pools.

Processors: copper bulb aging (3.3.4) on nearly everything.

Aliases decide the mob mix for the whole structure at generation time:
- **Ranged spawners and slow ranged spawners** share one random choice for the whole structure from three equally weighted options: Skeleton, Stray, or Bogged (poison-skeleton).
- **Melee spawners:** each is one of Zombie, Husk, Spider (equal weight).
- **Small melee spawners:** each is one of Slime, Cave Spider, Silverfish, Baby Zombie (equal weight).
- **Breeze spawners:** Breeze.

Templates contain 14 trial spawners (one of each of the 14 spawner configurations in 3.8.3), 2 vaults (one regular, one ominous), 12 chests, 7 dispensers and 5 decorated pots, plus 923 Waxed Copper Bulbs.

### 3.8.2 Containers and their loot

| Container | Contents |
|---|---|
| Entrance chest (7 in templates) | 2 to 3 picks: Trial Key (1), Stick (5), Wooden Axe (10), Honeycomb (10, 2 to 8), Arrow (10, 5 to 10) |
| Supply chest | 3 to 5 picks: Arrow (2), Poison and Slowness tipped arrows, Baked Potato, Glow Berries, Acacia Planks, Moss Block, Bone Meal, Tuff, Torch, two Regeneration potions, two Strength potions, Stone Pickaxe (damaged), Milk Bucket |
| Corridor chest | 1 to 3 picks: Iron Axe (enchanted), Honeycomb, Stone Axe, Stone Pickaxe, Ender Pearl (1 to 2), Bamboo Hanging Sign, Bamboo Planks, Scaffolding, Torch, Tuff |
| Intersection chest | 1 to 3 picks: Diamond Block (1), Emerald Block, Diamond Axe, Diamond Pickaxe (damaged), Diamond, Cake, Amethyst Shard (8 to 20), Iron Block |
| Intersection barrel | 1 to 3 picks: Diamond Axe, Diamond Pickaxe, Diamond, Compass, Bucket, Golden Axe, Golden Pickaxe, Bamboo Planks, Baked Potato |
| Corridor dispenser | Arrow (4 to 8) |
| Chamber dispenser | 1 pick of Water Bucket (4), Arrow (4), Snowball (6), Egg (2), Fire Charge (6), Slowness, Poison and Weakness splash potions, Slowness, Poison, Weakness and Healing lingering potions |
| Water dispenser | Water Bucket |
| Decorated pot (corridor) | Emerald (125), Arrow (100), Iron Ingot (100), Trial Key (10), Creator Music Box disc (5), Diamond (5), Emerald Block (5), Diamond Block (1) |

### 3.8.3 Trial spawners

A Trial Spawner is a block that spawns waves of creatures for players in range, then pays out rewards. There are 14 configurations, each with a normal and an ominous form. Unless stated, the defaults apply: spawn range 4 blocks; total mobs 6; simultaneous mobs 2; extra total mobs per additional player 2; extra simultaneous mobs per additional player 1; ticks between spawns 40 (2 seconds). The player scan range is 14 blocks and the cooldown 36,000 ticks (30 minutes).

For a given spawner, the number of additional players is the number of detected players minus one, never below zero. Total mobs to spawn equals the base total plus the per-player amount times additional players, rounded down; simultaneous mobs works the same way.

Configurations (all spawn at one mob every 20 ticks unless the interval is stated):

| Spawner | Mob | Simultaneous (per extra player) | Total mobs, normal | Notes |
|---|---|---|---|---|
| Melee Zombie | Zombie | 3 (0.5) | 6 (default) | ominous: same count, mobs carry melee gear |
| Melee Husk | Husk | 3 (0.5) | 6 | ominous gear |
| Melee Spider | Spider | normal 3, ominous 4 (0.5) | normal 6, ominous 12 | |
| Ranged Skeleton | Skeleton | 3 (0.5) | 6 | ominous: ranged gear |
| Ranged Stray | Stray | 3 (0.5) | 6 | ominous gear |
| Ranged Bogged | Bogged | 3 (0.5) | 6 | ominous gear |
| Slow Ranged Skeleton | Skeleton | 4 (2.0) | 6 | one every 160 ticks (8 seconds) |
| Slow Ranged Stray | Stray | 4 (2.0) | 6 | 160 ticks |
| Slow Ranged Bogged | Bogged | 4 (2.0) | 6 | 160 ticks |
| Small Melee Baby Zombie | Baby Zombie | 2 default (0.5) | 6 | ominous gear |
| Small Melee Cave Spider | Cave Spider | normal 3, ominous 4 (0.5) | normal 6, ominous 12 | |
| Small Melee Silverfish | Silverfish | normal 3, ominous 4 (0.5) | normal 6, ominous 12 | |
| Small Melee Slime | Slime size 1 (weight 3) or size 2 (weight 1) | normal 3, ominous 4 (0.5) | normal 6, ominous 12 | |
| Breeze | Breeze | normal 1 (0.5), ominous default 2 (0.5) | normal 2 (plus 1 per extra player), ominous 4 (plus 1) | |

Ominous melee and ranged spawners give their mobs equipment from dedicated gear tables whose drop chance is 0 percent: melee mobs get an iron sword (weight 4), an iron sword with Sharpness I (1), with Knockback I (1) or a diamond sword (1) and basic armor; ranged mobs get a bow (2), or a bow with Power I (1) or Punch I (1) plus basic armor. Normal spawners give no equipment.

### 3.8.4 Trial spawner state machine

1. **Inactive:** the spawner has nothing to spawn or the world difficulty or rules prevent spawning (inferred); it does nothing. It reverts to waiting once spawning is possible again.
2. **Waiting for players:** every 20 ticks it scans for players within 14 blocks. When any are found it becomes active. The first spawn is delayed at least 40 ticks (2 seconds) after first detection.
3. **Active:** each tick it checks whether the number of tracked living mobs is below the simultaneous limit and the spawn delay has elapsed; if so it spawns one mob at a random point within 4 blocks, subject to: room for the mob's body, line of sight to the spawner, standard spawn conditions, and (for special data) the data's own position rules. Mobs are marked persistent (they do not despawn). Players who arrive during the trial join the detected set, which raises the totals. Mobs farther than 47 blocks from the spawner are dropped from tracking (inferred from the constant). The spawner leaves the active state once all mobs have spawned and all tracked mobs are dead.
4. **Waiting for reward ejection:** the cooldown clock is set to now plus 36,000 ticks and the spawn counters reset. After 40 ticks the shutter opens (sound) and the spawner ejects rewards.
5. **Ejecting reward:** one item stack is thrown for each detected player, one every 30 ticks (1.5 seconds). The reward table is chosen once per cycle by weight. When no players remain to reward, the shutter closes and the spawner enters cooldown.
6. **Cooldown:** when 36,000 ticks have passed, the ominous state is cleared and the spawner returns to waiting. If a player is detected during cooldown, the spawner may restart the trial early (the code resets mob counters and returns to active when players are found while cooling down, inferred).

Rewards (normal): the reward table is chosen equally between Trial Key (one key) and a consumables table: Cooked Chicken (3), Bread (3, 1 to 3), Baked Potato (2, 1 to 3), Regeneration Potion (1), Swiftness Potion (1). Rewards (ominous): Ominous Trial Key (weight 3) or consumables (weight 7): Cooked Beef (3, 1 to 2), Baked Potato (3, 2 to 4), Golden Carrot (2, 1 to 2), Regeneration Potion (1), Strength Potion (1).

### 3.8.5 Ominous variant

A spawner becomes ominous when a player in range has the Trial Omen effect. If a player has instead the Bad Omen effect, the spawner removes it and gives the player Trial Omen lasting 18,000 ticks (15 minutes) per Bad Omen level (amplifier plus one, inferred). On becoming ominous: current mobs are discarded (dropping any held gear), counters reset, and the spawner switches to its ominous configuration with the spawn clock restarted from the ominous spawn interval. Ominous behaviours:
- larger waves for spider, cave spider, silverfish, slime (12 total) and the breeze (4 total), and 4 simultaneous mobs for those;
- better equipment (3.8.3);
- better rewards (above);
- while active, the spawner periodically drops hazard items above players or mobs every 160 ticks (8 seconds) at a position 2 plus one of 0 to 3 blocks above the target, with line-of-sight and an empty space check. The item table is: one lingering potion from Wind Charged, Oozing, Weaving, Infested, Strength, Swiftness, Slow Falling (equal weight), plus one of Arrow, Poison Arrow, Strong Slowness Arrow, Fire Charge (1 to 3), Wind Charge (1 to 3).

### 3.8.6 Vaults

A Vault is a locked chest block that opens with a key. Two exist in each chamber set: a normal Vault (needs a Trial Key, pays from the normal reward table) and an ominous Vault (needs an Ominous Trial Key, pays from the ominous reward table). Rules: a player within 4 blocks activates its display; it deactivates when no one is within 4.5 blocks. Using the key consumes one key, starts an unlocking delay of 14 ticks, then after 20 ticks begins ejecting; items come out one per 20 ticks, with another 20 ticks after the last. Each vault records which players have already received its reward (up to 128), so each player can open it only once. The vault shows a cycling display item, changing every 20 ticks.

Normal reward table: 1 roll from the rare table (weight 8) or the common table (weight 2); then 1 to 3 rolls from the common table; then 1 roll from the unique table.
- **Common:** Arrow (4, 2 to 8), Poison tipped arrow (4), Emerald (4, 2 to 4), Wind Charge (3, 1 to 3), Iron Ingot (3), Honey Bottle (3), Ominous Bottle (2, amplifier 0 to 1), Wind Charge (1, 4 to 12), Diamond (1, 1 to 2).
- **Rare:** Emerald (3), Shield (3), Bow (3, enchanted at level 5 to 15), Crossbow (2, level 5 to 20), Iron Axe (2, level 0 to 10), Iron Chestplate (2, level 0 to 10), Golden Carrot (2), Enchanted Book (2, twice), Diamond Chestplate (1, level 5 to 15), Diamond Axe (1, level 5 to 15).
- **Unique:** Golden Apple (4), Bolt Armor Trim (3), Guster Banner Pattern (2), Music Disc Precipice (2), Trident (1).

Ominous reward table: same structure with the ominous sub tables.
- **Ominous common:** Emerald (5, 4 to 10), Wind Charge (4, 8 to 12), Strong Slowness tipped arrow (3, 4 to 12), Diamond (2, 2 to 3), Ominous Bottle (1, amplifier 2 to 4).
- **Ominous rare:** Emerald Block (5), Iron Block (4), Crossbow (4, level 5 to 20), Golden Apple (3), Diamond Axe (3, level 10 to 20), Diamond Chestplate (3, level 10 to 20), two Enchanted Book entries (2 each), Enchanted Book with Wind Burst I (2), Diamond Block (1).
- **Ominous unique:** Enchanted Golden Apple (3), Flow Armor Trim (3), Flow Banner Pattern (2), Music Disc Creator (1), Heavy Core (1).

## 3.9 Trail Ruins

An archaeological site of ancient mud-brick buildings partly buried in taiga, snowy taiga, old growth taiga, old growth birch and jungle biomes. Start: 15 blocks below the surface; depth 7; radius 80; bury terrain adaptation; underground structures step; spacing 34, separation 8.

- **Pools:** towers (5 templates), tower tops (5), tower additions (halls, large halls, one-room rooms, platforms, stables, 5 each), buildings (group halls, large rooms, one-room buildings, 5 each), grouped buildings (full, lower, upper, room, 5 each), decor (7), roads (road sections 4, road ends, a long road end, spacers).
- **Archaeology:** a limited number of Gravel blocks per piece become Suspicious Gravel carrying loot: in building and tower pieces up to 6 with the common table and up to 3 with the rare table; in roads and tower tops up to 2 with the common table. Only Gravel is eligible.
- **Common table (one pick):** Emerald, Wheat, Wooden Hoe, Clay, Brick, five dyes (weights 2 each), four candles, seven stained glass panes (weight 1), hanging signs, Gold Nugget, Coal, seeds, Dead Bush, Flower Pot, String, Lead.
- **Rare table (equal weight):** Burn, Danger, Friend, Heart, Heartbreak, Howl and Sheaf pottery sherds, Wayfinder, Raiser, Shaper and Host Armor Trim templates, Music Disc Relic.

## 3.10 Bastion Remnant

A fortified piglin stronghold of blackstone in four Nether biomes (Crimson Forest, Nether Wastes, Soul Sand Valley, Warped Forest), 60 percent of Nether complexes. Start at absolute Y 33; depth 6; radius 80. Start pool of four equally weighted layouts: housing units, hoglin stable, treasure room, bridge.

- **Pieces:** 167 templates in pools for units (center pieces, edges, large ramparts, pathways, stages 0 to 3, fillers), stables (starting stairs, large and small stables, ramparts, walls, posts), treasure rooms (lava basin, brain center, corners, extensions with bridges and fire rooms, walls, roofs), and bridges (entrance, legs, ramparts, walls, connectors). Many pool entries carry weathering processors (3.3.3).
- **Mob pools:** hoglin pool (a Hoglin weight 2 versus nothing 1); piglin pool (melee piglin 1, sword piglin 4, crossbow piglin 4, nothing 1); melee piglin pool (always-melee piglin 1, melee 5, sword 1). Piglin Brutes, Piglins and Hoglins appear in templates, and a Magma Cube spawner in one.
- **Loot:** four chest tables.
  - **Other (29 chests):** 1 pick from Diamond Pickaxe, Diamond Shovel, Crossbow, Ancient Debris, Netherite Scrap, Spectral Arrow, Piglin Banner Pattern, Music Disc Pigstep, Golden Carrot, Golden Apple, Enchanted Book; 2 picks from iron and gold tools and armor, blocks of iron and gold, ingots, Crying Obsidian; 3 to 4 picks from Gilded Blackstone, Chain, Magma Cream, Bone Block, Iron Nugget, Obsidian, Gold Nugget, String, Arrow, Cooked Porkchop; plus 1 of nothing (weight 11) or Snout Armor Trim (1); and 1 of nothing (weight 9) or Netherite Upgrade Template (1).
  - **Bridge (1):** Lodestone; 1 to 2 picks from Crossbow, Spectral Arrow (10 to 28), Gilded Blackstone, Crying Obsidian, Gold Block, ingots and gold armor and Golden Axe; 2 to 4 picks from String, Leather, Arrow, Iron Nugget, Gold Nugget; trim and upgrade chances as above.
  - **Hoglin stable (2):** 1 pick of Diamond Shovel (15), Diamond Pickaxe (12), Netherite Scrap (8), Ancient Debris (12 and 5, the latter 2), Saddle (12), Gold Block (16, 2 to 4), Golden Carrot (10), Golden Apple (10); 3 to 4 picks from Golden Axe, Crying Obsidian, Glowstone, Gilded Blackstone, Soul Sand, Crimson Nylium, Gold Nugget, Leather, Arrow, String, Porkchop, Cooked Porkchop, Crimson Fungus, Crimson Roots; trim and upgrade chances.
  - **Treasure (5):** 3 picks from Netherite Ingot (15), Ancient Debris (10, and 4 for 2), Netherite Scrap (8), diamond weapons and armor (with and without enchantments, weights 5 or 6), Diamond (5, 2 to 6), Enchanted Golden Apple (2); 3 to 4 picks from Spectral Arrow, Gold Block, Iron Block, ingots, Crying Obsidian, Quartz, Gilded Blackstone, Magma Cream; 1 roll of nothing (11) or Snout Armor Trim (1); and always one Netherite Upgrade Template.

## 3.11 Nether Fortress

A brick-and-nether-wart fortress of bridges and castle halls in any Nether biome, 40 percent of Nether complexes. Built from pieces chosen by weight, each with a maximum count: bridge straight (30, unlimited), bridge crossing (10, max 4), room crossing (10, max 4), stairs room (10, max 3), monster throne (5, max 2), castle entrance (5, max 1); castle pieces: small corridor (25, unlimited), small corridor crossing (15, max 5), right turn (10, max 5), left turn (10, max 5), corridor stairs (10, max 3), corridor T balcony (7, max 2), stalk room (5, max 2). The throne room has a Blaze spawner (inferred). The fortress overrides monster spawning for each of its pieces: Blaze (weight 10, group of 2 to 3), Zombified Piglin (5, group of 4), Wither Skeleton (8, group of 5), Skeleton (2, group of 5), Magma Cube (3, group of 4). Chest loot (Nether Bridge): 2 to 4 picks from Diamond, Iron Ingot, Gold Ingot (15), Golden Sword, Golden Chestplate, Flint and Steel, Nether Wart (3 to 7), Saddle (10), horse armors, Obsidian; plus 1 roll of nothing (14) or Rib Armor Trim (1).

## 3.12 Strongholds

An underground labyrinth with an End Portal room. 128 of them, laid out in rings (3.1.2). Built by joining 11 piece kinds up to depth 50 and not below Y 10, with the starting staircase at Y 64 magic start height. Pieces and weights: straight corridor (40, unlimited), prison hall (5, max 5), left turn (20), right turn (20), room crossing (10, max 6), straight stairs down (5, max 5), stairs down (5, max 5), five-way crossing (5, max 4), chest corridor (5, max 4), library (10, max 2), portal room (20, max 1). Library and portal room only appear after a minimum depth (inferred). Stone bricks vary with cracked, mossy and infested blocks (selection chances unverified).

The Portal Room has 12 End Portal frames, each containing an Eye of Ender with probability 0.1 (inferred from the 0.9 threshold), a Silverfish spawner, and the portal fixed in place. Natural creatures are not otherwise restricted.

Chest loot: Corridor (2 to 3 picks, plus 1 of nothing 9 or Eye Armor Trim 1): Ender Pearl (10), Diamond (3), Iron Ingot (10), Gold Ingot (5), Redstone (5), Bread (15), Apple (15), iron tools and armor (5 each), Golden Apple (1), Leather, horse armors, Music Disc Otherside, Enchanted Book (enchanted at level 30). Crossing (1 to 4 picks): Iron Ingot, Gold Ingot, Redstone, Coal, Bread, Apple, Iron Pickaxe, Enchanted Book. Library (2 to 10 picks, plus one Eye Armor Trim): Book (20, 1 to 3), Paper (20, 2 to 7), Map, Compass, Enchanted Book (10, level 30).

## 3.13 Mineshafts

Abandoned mining networks. Two kinds: Mineshaft (most biomes) and Mesa Mineshaft (badlands, with darker wood and more rails). Placement: every chunk rolls a 0.4 percent chance (3.1.2). Underground structures step.

Assembly: starts with a central room, then grows corridors (about 70 percent of added pieces), crossings (about 20 percent) and stairs (about 10 percent), by a 100-sided roll (inferred ordering of thresholds 70 and 80). Growth stops beyond depth 8 or beyond 80 blocks from the start. Rooms have 4 sides with random exits.

Features:
- **Corridors:** some have rails; a rare spider corridor (roughly 1 in 23) is filled with Cobwebs and contains a Cave Spider spawner; some sections contain a Chest Minecart (about 1 in 100 per section, using the mineshaft loot table); supports and torches appear. Exact percentages are inferred from the constants and not fully verified.
- **Loot (mineshaft chest):** 1 pick of Golden Apple (20), Enchanted Golden Apple (1), Name Tag (30), Enchanted Book (10), Iron Pickaxe (5), nothing (5); 2 to 4 picks of Iron Ingot (10, 1 to 5), Gold Ingot (5), Redstone (5, 4 to 9), Lapis Lazuli (5), Diamond (3), Coal (10), Bread (15), Glow Berries (15), Melon, Pumpkin and Beetroot Seeds (10 each); 3 picks of Rail (20, 4 to 8), Powered Rail (5), Detector Rail (5), Activator Rail (5), Torch (15), Music Disc Bounce (10).

## 3.14 Desert Pyramid, Jungle Temple, Swamp Hut, Igloo

### 3.14.1 Desert Pyramid (Desert)
A sandstone pyramid about 21 blocks square with an inner chamber with four chests (one on each side of a central pillar) and a hidden pressure-plate trap of TNT beneath the floor. Chest loot: 2 to 4 picks from Diamond (5), Iron Ingot (15), Gold Ingot (15), Emerald (15), Bone (25), Spider Eye (25), Rotten Flesh (25), Leather (20), horse armors (Copper 15, Iron 15, Golden 10, Diamond 5), Enchanted Book (20), Golden Apple (20), Enchanted Golden Apple (2), nothing (15); 4 picks from Bone, Gunpowder, Rotten Flesh, String, Sand (10 each, 1 to 8); and 1 roll of nothing (6) or two Dune Armor Trim templates (1). Suspicious Sand pieces yield archaeology loot: Archer, Miner, Prize or Skull Pottery Sherd, Diamond, TNT, Gunpowder, Emerald (equal weight).

### 3.14.2 Jungle Temple (Jungle, Bamboo Jungle)
A mossy stone pyramid with a lever puzzle and tripwires. It has a main chest, a hidden chest, and two arrow dispenser traps (dispensers contain 1 to 2 picks of Arrow, 2 to 7 each). Chest loot: 2 to 6 picks from Diamond (3), Iron Ingot (10), Gold Ingot (15), Bamboo (15), Emerald (2), Bone (20), Rotten Flesh (16), Leather (3), horse armors, Enchanted Book (1, level 30); and 1 roll of nothing (2) or two Wild Armor Trim templates (1).

### 3.14.3 Swamp Hut (Swamp)
A small stilted hut about 7 by 9 with a crafting table, a Cauldron and a potted red mushroom. Creature overrides inside each piece: a single Witch (weight 1) and a single Cat (weight 1); the cat is black.

### 3.14.4 Igloo (Snowy Taiga, Snowy Plains, Snowy Slopes)
An igloo of 7 by 8 and 5 high, containing furniture. A hidden basement (7 by 9, 6 high) reached by a ladder shaft built from several middle segments exists with about 50 percent chance (inferred from the program). The basement holds a Villager and a Zombie Villager (in a cell for curing) and a chest. Igloo chest: 2 to 8 picks of Apple (15, 1 to 3), Coal (15, 1 to 4), Gold Nugget (10), Stone Axe (2), Rotten Flesh (10), Emerald (1), Wheat (10, 2 to 3); plus 1 Golden Apple.

## 3.15 Maritime structures

### 3.15.1 Buried Treasure
A chest buried under beach sand or at the ocean floor, one block position per chunk (the chest sits at offset 9 within the chunk). 1 percent per chunk. Loot: 1 Heart of the Sea; 5 to 8 picks of Iron Ingot (20), Gold Ingot (10), TNT (5); 1 to 3 picks of Emerald (5, 4 to 8), Diamond (5), Prismarine Crystals (5); 0 to 1 of Leather Chestplate, Iron Sword, Iron Spear; 2 picks of Cooked Cod or Cooked Salmon; 0 to 2 potions; and 1 roll of nothing (148), Copper Nautilus Armor (20), Iron (10), Golden (5) or Diamond (2).

### 3.15.2 Shipwreck and Beached Shipwreck
Ships on the ocean floor or on a beach. 20 templates in rightside-up, sideways, upside-down, full, front-half, back-half and with-mast forms, each with a "degraded" counterpart; 9 blocks wide, 9 to 21 tall, 16 to 28 long. Ocean shipwrecks choose among all 20; beached ones choose from 11 (without upside-down). Each ship has chest markers of three kinds: supply, map, and treasure. Supply chest: 3 to 10 picks from Paper, Potato, Moss Block, Poisonous Potato, Carrot, Wheat, Suspicious Stew, Coal, Rotten Flesh, Pumpkin, Bamboo, Gunpowder, TNT, enchanted Leather armor; 1 roll of nothing (5) or two Coast Armor Trim (1); and 1 roll of nothing (148) or nautilus armor of Copper (20), Iron (10), Golden (5), Diamond (2). Map chest: 1 Buried Treasure Map; 3 picks of Compass, Map, Clock, Paper (20), Feather (10), Book (5); same trim and nautilus rolls. Treasure chest: 3 to 6 picks of Iron Ingot (90), Gold Ingot (10), Emerald (40), Diamond (5), Bottle o' Enchanting (5); 2 to 5 picks of Iron Nugget (50), Gold Nugget (10), Lapis Lazuli (20); same trim and nautilus rolls.

### 3.15.3 Ocean Ruins
Sunken stone ruins on the ocean floor. Cold ruins use brick, cracked and mossy variants; warm ruins use sandstone variants. Small ruins are 6 by 7 by 7 (32 cold variants and 8 warm), big ruins 16 by 16 by 16 (12 cold variants and 4 warm). Chance of a big ruin: 0.3; chance of a cluster of extra small ruins around the main piece: 0.9. Ruins are eroded by integrity (values 0.8 and 0.9 occur in the program; their assignment is not fully verified). Templates contain chests and Drowned markers (51 across templates). Chest loot (small): 2 to 8 picks of Coal, Gold Nugget, Stone Axe, Stone Spear, Rotten Flesh, Emerald, Wheat; 1 pick of Leather Chestplate, Golden Helmet, Fishing Rod (enchanted), Buried Treasure Map; nautilus armor roll. Big ruin chest: similar with Golden Apple and Enchanted Book; map chance higher. Cold and warm ruins also hold archaeology sites: cold: Blade, Explorer, Mourner or Plenty Pottery Sherd, Iron Axe, Emerald, Wheat, Wooden Hoe, Coal, Gold Nugget; warm: Angler, Shelter or Snort Pottery Sherd, Sniffer Egg, Iron Axe, Emerald, Wheat, Wooden Hoe, Coal, Gold Nugget.

### 3.15.4 Ocean Monument
A large prismarine temple on the deep ocean floor, built from a grid of rooms (simple, simple top, double rooms of three orientations, wing rooms, a core room with gold blocks, an entry room, a penthouse), spacing 32, separation 5, triangular. Materials: Prismarine, Prismarine Bricks, Dark Prismarine, Sea Lanterns, Blue Ice, Gold Blocks. Elder Guardians are placed inside (count unverified). Creature override over the whole box: Guardians (groups of 2 to 4, weight 1); axolotls and underground water creatures are blocked.

## 3.16 Ruined Portals

Broken Nether portal frames with a loot chest, seven variants chosen at equal weight among those whose biome rule accepts the site. 13 templates (10 standard, 3 giant; giant ones appear with chance 0.05, inferred), each with one chest. Variants and their setup (air pocket chance is the chance of a hollow chamber around the portal, mossiness is the fraction of stone blocks mossified, "can be cold" lets cold biomes use the cold style):

| Variant | Placement | Air pocket | Mossiness | Other |
|---|---|---|---|---|
| Standard | underground (half) or on land surface (half) | 1.0 or 0.0 | 0.2 | can be cold |
| Desert | partly buried | 0 | 0 | not cold |
| Jungle | on land surface | 0 | 0.8 | overgrown, vines |
| Swamp | on ocean floor | 0 | 0.5 | vines |
| Mountain | in mountain (half) or on land surface (half) | 1.0 or 0.0 | 0.2 | can be cold |
| Ocean | on ocean floor | 0 | 0.8 | can be cold |
| Nether | in the Nether | 0 | 0 | stone replaced by Blackstone |

Weathering notes from the program: Gold Blocks are replaced by air with probability 0.3, and netherrack, magma and lava are scattered around the frame (probabilities include 0.07 and 0.2). Chest loot: 4 to 8 picks (high weight 40) of Obsidian (1 to 2), Flint (1 to 4), Iron Nugget (9 to 18), Flint and Steel, Fire Charge; (weight 15) Golden Apple, Gold Nugget (4 to 24), enchanted gold tools and armor; (weight 5) Glistering Melon Slice, Golden Horse Armor, Light Weighted Pressure Plate, Golden Carrot, Clock, Gold Ingot; (weight 1) Bell, Enchanted Golden Apple, Gold Block; plus 1 roll of nothing (1) or Lodestone (2, count 1 to 2).

## 3.17 Woodland Mansion and End City

### 3.17.1 Woodland Mansion
A huge multi-floor dark oak and cobblestone mansion in Dark Forest or Pale Garden, spacing 80, separation 20, triangular. Assembled from 73 templates on a room grid: entrance, wall segments, corridor floors, roofs and room types (1 by 1, 1 by 2, 2 by 2 rooms in many variants with stairs). Occupants (placed by markers): Vindicators (20 markers), Evokers (4), groups of Allays (4), and one Spider spawner. Chest markers appear 10 times. Chest loot: 1 to 3 picks of Lead (20), Golden Apple (15), Enchanted Golden Apple (2), Music Disc 13 and Cat (15), Chainmail Chestplate (10), Diamond Hoe (15), Diamond Chestplate (5), Enchanted Book (10); 1 to 4 picks of Iron Ingot, Gold Ingot, Bread, Wheat, Bucket, Redstone, Coal, seeds, Resin Clump (50, 2 to 4); 3 picks of Bone, Gunpowder, Rotten Flesh, String; and 1 roll of nothing or Vex Armor Trim.

### 3.17.2 End City
A tall purple and end-stone tower complex in End Highlands and End Midlands, spacing 20, separation 11, triangular. Assembled from 20 templates: base floor and roof, second and third floors (two variants each) with roofs, tower pieces (base, piece, floor, top), fat tower pieces, bridge pieces (steep stairs, gentle stairs, plain, end), and a ship (13 by 24 by 29). Shulkers (13 sentry markers) guard it, 5 chest markers are filled, and the ship holds an Elytra in a frame. Chest loot: 2 to 6 picks of Diamond (5, 2 to 7), Iron Ingot (10, 4 to 8), Gold Ingot (15), Emerald (2), Beetroot Seeds (5), Saddle (3), horse armors (1 each), enchanted diamond and iron gear (3 each; enchant level 20 to 39); and 1 roll of nothing (14) or Spire Armor Trim (1).

## 3.18 Nether Fossil

A fossil of bone blocks in Soul Sand Valley (spacing 2, separation 1, very dense). 14 variants of 1 to 7 blocks per side. Placement: x and z uniformly within the chunk (16 options each), height uniform between Y 32 and 2 blocks below the dimension ceiling; thin beard. It has no contents.

## 3.19 Unverified

- Exact distribution of the "triangular" spread and the precise region offset arithmetic (inferred).
- Which blocks, percentages and timings the mineshaft, desert pyramid, jungle temple, igloo basement, monument and stronghold code use beyond the numbers cited (inferred or partial).
- Stronghold minimum depth for libraries and portal rooms; ring sizes (first ring count) (inferred).
- Ocean ruin integrity assignment (0.8 versus 0.9), and cluster size; ruined portal giant chance of 0.05 and weathering probabilities.
- How many Elder Guardians and sponge rooms the monument builds.
- Whether the snowy abandoned village template set is truly unreachable.
- Trial spawner Inactive entry condition, early restart during cooldown, and Bad Omen to Trial Omen duration formula (amplifier plus one).
- Whether a Nether Fortress throne spawner yields only Blazes (the program names Blaze and a spawner block there).
- Villager profession assignment, Warden summoning and Piglin/Hoglin behaviours are outside this section.


# 4 Blocks: Catalog, Properties, States, Shapes, and Interactions

This section describes every placeable block in the game: its numeric properties, its states, its shape, what it drops, and how it behaves when touched, ticked, or neighboured. Fluids, fire spread, explosions, and signal or mechanism logic are covered in other sections; they appear here only where a block's own properties require it.

Conventions used below:
- "Hardness" is the number that divides mining speed. "Blast resistance" is the explosion resistance number. They are written as hardness / resistance, for example 1.5 / 6.
- A "tool" requirement means the block only yields its drops when broken with a suitable tool of sufficient tier. "Any" means no requirement.
- Times are given in game ticks and seconds. The game runs at 20 ticks per second (50 milliseconds per tick); one game day is 24,000 ticks (20 minutes); the default random tick speed is 3 random ticks per chunk section per tick, which averages about one random tick per block every 1,365 ticks (about 68 seconds).
- Dyed families come in 16 colors: White, Orange, Magenta, Light Blue, Yellow, Lime, Pink, Gray, Light Gray, Cyan, Purple, Blue, Brown, Green, Red, Black.

## 4.1 Universal block rules

### 4.1.1 Hardness and mining

- Every block has a hardness. A hardness of 0 means the block breaks instantly (in one tick, with any tool or bare hand). A hardness of -1 means the block cannot be broken by normal means (the bottom-layer block, portals, command-style blocks, and so on).
- Mining progress added per tick = (player mining speed) / (block hardness) / 30 if the held tool is correct for the block's drops, otherwise divided by 100 instead of 30. The block breaks when accumulated progress reaches 1. Blocks that do not require a specific tool are treated as "correct" with any item.
- Base mining speed is 1 (bare hand). A tool multiplies speed only when it is a suitable type for the block (see 4.6.1 for which blocks each tool type is effective on). Tool material speeds: wood 2, stone 4, copper 5, iron 6, diamond 8, netherite 9, gold 12. Durabilities: wood 59, stone 131, copper 190, iron 250, diamond 1,561, gold 32, netherite 2,031.
- Further modifiers applied to the player's speed (read from the program, details inferred): a haste effect increases speed by 20 percent per level; mining fatigue multiplies speed by a power of 0.3 per level; being submerged without suitable gear divides speed by 5; being airborne divides speed by 5.
- Shears, swords, and other special tools have per-block-group speed lists (see 4.6.1).

### 4.1.2 Tool tiers

Blocks that require a tool for drops also require a minimum tier:
- Wooden and gold tools can harvest only blocks that need no tier (they fail all of the stone, iron, and diamond tiers below).
- Stone tools and copper tools can harvest the "stone tier" but not the iron or diamond tiers.
- Iron tools can harvest stone and iron tiers but not the diamond tier.
- Diamond and netherite tools can harvest everything.

Stone tier (91 blocks): Block of Iron, Block of Raw Iron, Iron Ore and Deepslate Iron Ore, Lapis Lazuli Ore, Deepslate Lapis Lazuli Ore, Block of Lapis Lazuli, Block of Raw Copper, Copper Ore, Deepslate Copper Ore, the Crafter, and the whole copper-block family (Block of Copper, Cut Copper, Chiseled Copper, Cut Copper Stairs and Slab, Copper Bulb, Copper Trapdoor, Copper Grate, each in all four weathering stages and waxed forms, plus all Copper Chests and Lightning Rods).
Iron tier (12 blocks): Block of Diamond, Diamond Ore and Deepslate Diamond Ore, Emerald Ore and Deepslate Emerald Ore, Block of Emerald, Block of Gold, Block of Raw Gold, Gold Ore and Deepslate Gold Ore, Redstone Ore and Deepslate Redstone Ore.
Diamond tier (5 blocks): Obsidian, Crying Obsidian, Block of Netherite, Respawn Anchor, Ancient Debris.

All other stone-type blocks flagged "tool" below accept any pickaxe including wood and gold.

### 4.1.3 Drops

- A block with no special loot rule drops itself, provided it survives an explosion roll (when destroyed by an explosion, each such drop may be lost with chance 1 divided by the blast radius; explosion details are in another section). 702 blocks follow this plain rule.
- "Silk touch" (an enchantment) lets many blocks drop themselves instead of their normal drop. The rules are listed per family.
- "Fortune" (an enchantment) raises drop counts or chances for ores, crops, leaves, and some plants. The standard ore formula multiplies the drop count by a random factor (1 plus a random bonus up to the fortune level, with a minimum multiplier of 1); the bonus-count formula adds up to the fortune level extra items.
- Shears, as a "can shear" test, yield plant blocks themselves.
- Loot for a block placed by another block (a double-height plant's upper half, a door's upper half, a bed's foot) is dropped only from one half, as noted below.

### 4.1.4 Push reaction (pistons)

Each block has one of five reactions when a piston pushes it:
- Normal (push and pull allowed): the default. Applies to most solid blocks.
- Destroy ("popped"): the block breaks and drops as if mined instead of moving. Applies to plants, torches, doors, carpet, buttons, signs, banners, and most non-full blocks.
- Immovable: cannot be moved. Applies to Obsidian, Crying Obsidian, Respawn Anchor, Anvils, Grindstone, Lodestone, Reinforced Deepslate, extended Piston bases, Piston Head, Moving Piston, portals, End Gateway, the bottom-layer block, command blocks, and the other technical blocks of 4.4.16.
- Push only: can be pushed but not pulled by a sticky piston. Applies to Glazed Terracotta (all 16).
- Push and pull (explicit): Heavy Core.
- Ignore entity: defined but not assigned to any catalog block.
Blocks that hold stored data (chests, furnaces, and similar) are immovable in practice for pistons; this follows from their data rather than from the setting above (inferred).

### 4.1.5 Flammability

A block's flammability is a pair of numbers: how readily neighbouring fire ignites it (encouragement) and how readily it burns away (burn chance). Scales used: encouragement 5 hard, 15 medium, 30 easy, 60 instant; burn chance 5 hard, 20 medium, 60 easy, 100 instant. Pairs (encouragement / burn):
- 5 / 20: all planks, wooden slabs, wooden stairs, wooden fences, wooden fence gates (all 11 wood types that burn, plus Bamboo Mosaic and its slab and stairs), Mangrove Roots, Composter, Beehive.
- 5 / 5: all logs, woods, stripped logs and woods, Block of Bamboo and Stripped Block of Bamboo, Block of Coal.
- 30 / 60: all leaves (including Azalea Leaves and Flowering Azalea Leaves), Azalea, Flowering Azalea, Hanging Roots, Dried Kelp Block, Straw Bed, all Wool, Wool Stairs, Wool Slabs.
- 60 / 20: all Carpet (dyed wool carpet), Hay Bale.
- 30 / 20: Bookshelf, Lectern, Bee Nest, all wooden Shelves (not Crimson or Warped).
- 15 / 20: Target.
- 15 / 100: TNT, Vine, Glow Lichen.
- 60 / 100: short grass, Fern, Dead Bush, Bush, Red Shrub, Short and Tall Dry Grass, Tall Grass, Large Fern, Sunflower, Lilac, Rose Bush, Peony, all small flowers, Open and Closed Eyeblossom, Torchflower, Pitcher Plant, Wither Rose, Pink Petals, Wildflowers, Leaf Litter, Cactus Flower, Sweet Berry Bush, Spore Blossom, Big and Small Dripleaf, Big Dripleaf Stem, Firefly Bush.
- 5 / 100: Pale Moss Block, Pale Moss Carpet, Pale Hanging Moss.
- 60 / 60: Bamboo, Scaffolding.
- 15 / 60: Cave Vines.
Not in the list: Crimson and Warped wood, stone, metal, and everything else do not burn. Separately, some blocks are "ignited by lava" (wooden items, leaves, planks, doors, signs, carpet, wool, and similar), meaning lava can set fire to them; Netherrack and Magma Block burn forever in the Overworld (they never burn out), and other infinite-fire lists exist for the Nether and End.

### 4.1.6 Light emission

Light level is 0 to 15 and is listed per block in 4.4.11. Many blocks have a "lit" state that emits light only when lit.

### 4.1.7 Gravity

Falling blocks (they become a falling entity when the block below is empty or replaceable, checked 2 ticks after placement or after a neighbouring change): Sand, Red Sand, Gravel, all 16 Concrete Powders, Suspicious Sand, Suspicious Gravel, all three Anvils, Dragon Egg, Pointed Dripstone, and Sulfur Spike. Fire below a falling block counts as free space. A Concrete Powder turns into the matching Concrete in place when it lands in or beside water, or when placed touching water on a side other than the top.

### 4.1.8 Random ticks and tick delays

Random ticks drive growth, spread, and decay (leaves, crops, saplings, grass, ice, copper oxidation, and others). The count is 3 per chunk section per game tick by default.

### 4.1.9 Waterlogging

Many partial blocks can hold water in their space (the "waterlogged" state): slabs, stairs, fences, walls, trapdoors, signs, ladders, chains, Iron Bars, panes, leaves, candles, lanterns, coral, sea pickles, chests, scaffolding, and others. A waterlogged block is not "replaced" by fluid and flows as a source.

## 4.2 Block state properties

States are named properties with a fixed range; each block lists some subset. The full catalog:

Boolean properties: attached, berries, bloom, bottom, can summon, conditional, disarmed, drag, enabled, extended, eye (end portal frame), falling, hanging, has bottle 0 to 2 (brewing stand), has record, has book, inverted, in wall (fence gates), lit, locked, natural, occupied, open, persistent (leaves), powered, short, shrieking, signal fire, snowy, tip, triggered, unstable, waterlogged, up, down, north, east, south, west (connection flags), slot 0 to 5 occupied (chiseled bookshelf), cracked, crafting, ominous, map.

Integer properties: age (maximums 1, 2, 3, 4, 5, 7, 15, or 25 depending on the plant), bites 0 to 6 (cake), candles 1 to 4, delay 1 to 4 (repeater), distance 1 to 7 (leaves) or 0 to 7 (scaffolding), eggs 1 to 4, hatch 0 to 2, layers 1 to 8 (snow), level 1 to 3 (cauldrons), level 0 to 8 (composter), level 1 to 8 (flowing fluids), honey level 0 to 5, level 0 to 15 (light blocks, fluids), moisture 0 to 7 (farmland), note 0 to 24, pickles 1 to 4, power 0 to 15, stage 0 to 1 (saplings), charges 0 to 4 (respawn anchor), hydration 0 to 3 (dried ghast), rotation 0 to 15 (standing signs, banners, skulls), flower amount 1 to 4 (petals), segment amount 1 to 4, dusted 0 to 3 (suspicious blocks).

Enumerated properties:
- Axis (X, Y, Z for logs and pillars; X or Z for some).
- Facing (north, east, south, west, up, down; or horizontal only).
- Half (top, bottom) for trapdoors and stairs; double-block half (lower, upper) for doors and tall plants.
- Slab type: top, bottom, double.
- Stairs shape: straight, inner left, inner right, outer left, outer right.
- Door hinge: left, right.
- Attach face: floor, wall, ceiling (buttons, levers, grindstones).
- Bed part: head, foot.
- Chest type: single, left, right.
- Wall side: none, low, tall (per direction, walls).
- Redstone side: up, side, none (per direction, wire).
- Rail shape: north-south, east-west, four ascending, and four corner shapes (curves).
- Piston type: default, sticky. Comparator mode: compare, subtract.
- Bell attachment: floor, ceiling, single wall, double wall.
- Bamboo leaves: none, small, large. Tilt (big dripleaf): none, unstable, partial, full.
- Speleothem thickness: tip merge, tip, frustum, middle, base.
- Sculk sensor phase: inactive, active, cooldown.
- Side chain part: unconnected, right, center, left.
- Creaking heart state: uprooted, dormant, awake.
- Potent sulfur state: dry, wet, dormant, erupting, continuous.
- Copper golem statue pose: standing, sitting, running, star.
- Trial spawner state: inactive, waiting for players, active, waiting for reward ejection, ejecting reward, cooldown. Vault state: inactive, active, unlocking, ejecting.
- Note block instrument (a long list of sounds), structure block mode, test block mode.

Rotation, mirror, and waterlogging apply as noted per block.

## 4.3 Shapes and collision

All dimensions are in sixteenths of a block (pixels). Full blocks are 16 by 16 by 16.
- Slabs: bottom slab is 16 wide, 0 to 8 high; top slab is 8 to 16; double slab is a full block.
- Stairs: a bottom slab (0 to 8 high) plus a 8 by 8 quarter block on the upper half on the facing side; inner and outer corner shapes add or remove a quarter; the "top" half mirrors this upside down.
- Doors and trapdoors: 3 thick (the panel occupies 13 to 16 on its axis). A trapdoor lies flat on the floor or ceiling of its space when closed and swings to stand against one side when open. A door is two blocks tall; open doors turn 90 degrees toward the hinge side.
- Fence gates: 16 wide, 24 high collision (blocks entities from jumping over), 4 thick, with posts at each end and the gate leaf between them; open gates have no collision across the passage.
- Walls: a central post 8 wide (full height or low), arms 6 wide that are either low (11 high, tall variant 16 high) or absent; wall posts hide when a straight run suffices.
- Fences and panes: a 4 wide central post and 2 wide arms that connect to neighbouring solid sides, other fences, and gates. Iron Bars, Glass Pane, and stained panes connect likewise; chains are thin 3 by 3 rods along their axis.
- Carpet: 1 pixel high. Moss Carpet: 1 pixel (collision as thin).
- Snow layers: height is layers multiplied by 2 pixels; collision height is one layer lower than the visible height (a single layer has no collision), so entities can walk onto the layer.
- Farmland and Dirt Path: 15 high (one pixel lower than a full block). Soul Sand and Mud: collision 14 high (inferred from the shape table), outline full; Honey Block: collision 15 high, hitbox inset by 1 pixel on each horizontal side. Powder Snow: no solid collision unless the entity is wearing leather boots or is falling.
- Cactus: outline 14 wide and 16 high, but collision 14 wide by 15 high. Lily Pad: 14 wide by 1.5 high. Sea Pickle: 4, 10, 12, then 12 wide by 6 to 7 high for 1 to 4 pickles. Turtle Egg: one egg 3 to 12 wide by 7 high, two or more 14 wide by 7 high. Candles: 2 wide by 6 high for one, expanding up to four clustered, each about 6 high.
- Pressure plates: 14 by 14 footprint, 1 high (pressed: 0.5 high). Weighted plates share the shape.
- Chests: 14 by 14 footprint, 14 high (15 at the lid centre); double chests merge. Ender Chest and Trapped Chest share the shape.
- Hopper, Anvil, Lectern, Cauldron, Enchanting Table (12 high), Brewing Stand (base 14 wide 2 high, rod 2 wide 14 high), Cake (14 wide, 8 high at full, shrinking per bite), Bed (9 high including legs 3), Lantern (6 wide body 7 high plus 4 wide lid 2 high; hanging variant shifts down), End Rod, torches (2 wide stems), Wall Torch (hangs on the wall), Button (6 wide, 4 deep at 8 high when unpressed, 2 deep when pressed (inferred)), Lever, Ladder (3 thick against a wall) all use slim custom shapes.
- Rails, Redstone Wire, Pressure plates, saplings, flowers, and plants have no collision; their outline is a small box centered in the block (saplings 12 by 12). Plants of the "offset" kind (short grass, ferns, flowers, bamboo, Pointed Dripstone) are displaced horizontally within the block by a position-seeded random amount of up to a few pixels; tall grass and small dripleaf also shift vertically.
- Leaves, Glass, Ice, and other transparent full blocks keep a full-size collision box.

## 4.4 Catalog by family

### 4.4.1 Stone and rock

Shared rules: most blocks here need a pickaxe (any pickaxe unless stated) and use the stone-type drop (drop self, except where listed). Resistances of 6 mean the block survives all common explosions short of large TNT chains.

Stone group (hardness / resistance, all need a pickaxe):
- Stone 1.5 / 6. Drops Cobblestone; with silk touch drops Stone. Mining with silk touch yields Stone. Granite, Diorite, Andesite and their polished versions: 1.5 / 6, drop themselves. Stone Bricks, Mossy Stone Bricks, Cracked Stone Bricks, Chiseled Stone Bricks: 1.5 / 6, drop themselves.
- Cobblestone and Mossy Cobblestone: 2 / 6. Smooth Stone, Smooth Sandstone, Smooth Quartz Block, Smooth Red Sandstone: 2 / 6.
- Infested blocks (Stone, Cobblestone, Stone Bricks, Mossy Stone Bricks, Cracked Stone Bricks, Chiseled Stone Bricks, and Deepslate): hardness is half of the host block, resistance 0.75, pickaxe speeds mining but any tool works for the drop. They look like the host. Mining one without silk touch drops the plain host stone form (Stone for Infested Stone, Cobblestone for Infested Cobblestone, and so on); silk touch also drops the host form, never the infested one. Breaking one releases a silverfish (creature rules are in another section).
- Deepslate 3 / 6 (axis state; drops Cobbled Deepslate, silk touch gives Deepslate). Cobbled Deepslate, Polished Deepslate, Deepslate Tiles, Deepslate Bricks, Chiseled Deepslate, Cracked Deepslate Bricks, Cracked Deepslate Tiles: 3.5 / 6.
- Reinforced Deepslate: 55 / 1200, immovable, does not drop.
- Tuff 1.5 / 6 (Tuff, Polished Tuff, Chiseled Tuff, Tuff Bricks, Chiseled Tuff Bricks); Calcite 0.75 / 0.75; Dripstone Block 1.5 / 1.
- Blackstone, Polished Blackstone Bricks, Cracked Polished Blackstone Bricks, Chiseled Polished Blackstone, Gilded Blackstone: 1.5 / 6; Polished Blackstone: 2 / 6. Gilded Blackstone drops 2 to 5 Gold Nuggets with chance 10 percent base (fortune levels 1, 2, 3 raise the chance to about 14, 25, and 100 percent), otherwise itself with silk touch.
- Basalt, Polished Basalt, Smooth Basalt: 1.25 / 4.2. Terracotta (plain) matches these values. Netherrack 0.4 / 0.4. Crimson and Warped Nylium 0.4 (drop Netherrack, silk touch drops Nylium).
- End Stone and End Stone Bricks: 3 / 9. Purpur Block and Pillar: 1.5 / 6. Magma Block 0.5 / 0.5, emits light 3.
- Sandstone, Chiseled Sandstone, Cut Sandstone, Red Sandstone, Chiseled and Cut Red Sandstone: 0.8 / 0.8. Quartz Block, Chiseled Quartz Block, Quartz Pillar, Quartz Bricks: 0.8 / 0.8.
- Prismarine, Prismarine Bricks, Dark Prismarine: 1.5 / 6. Bricks, Nether Bricks, Red Nether Bricks, Chiseled Nether Bricks, Cracked Nether Bricks: 2 / 6. Mud Bricks: 1.5 / 3. Resin Bricks and Chiseled Resin Bricks: 1.5 / 6.
- Bone Block 2 / 2; Obsidian and Crying Obsidian 50 / 1200 (diamond tier); Dead coral blocks 1.5 / 6.
- New mineral stones: Sulfur, Polished Sulfur, Sulfur Bricks, Chiseled Sulfur, Cinnabar, Polished Cinnabar, Cinnabar Bricks, Chiseled Cinnabar all 1.5 / 6, each with slab, stairs, and wall versions of the plain, polished, and brick forms. Potent Sulfur (1.5 / 6) has a dry/wet/dormant/erupting/continuous state: it begins dry; touching water makes it wet; heat or geyser-triggering neighbours push it through dormant, erupting (a periodic jet) and continuous eruption, producing noxious gas particles and a nausea effect on nearby living things. Exact timers are not stated in the data. Sulfur Spike (1.5 / 3) is a hanging or standing spike with thickness states, like Pointed Dripstone, with a maximum growing length.
- Resin Block 0 / 0 (no tool); Resin Clump is a multi-face placeable bit, drops itself.
- Pointed Dripstone 1.5 / 3: states tip merge, tip, frustum, middle, base and a vertical direction; it falls when unsupported, and the falling spike damages entities beneath. Dripstone is replaceable by tagged ground.
- Amethyst Block and Budding Amethyst: 1.5 / 1.5. Amethyst Cluster 1.5 / 1.5 (light 5), Large Bud (light 4), Medium Bud (light 2), Small Bud (light 1); clusters drop 2 Amethyst Shards, or 4 with a pickaxe tagged for max harvest plus a fortune factor; buds drop nothing except with silk touch. Budding Amethyst grows buds on random ticks and never drops (not even with silk touch); it is not movable by pistons (destroyed).
- Heavy Core 10 / 1200, can be pushed or pulled.

Silk touch alternatives for stone-family blocks: Stone, Deepslate, Nylium, and the coral blocks drop a processed form without silk touch (Cobblestone, Cobbled Deepslate, Netherrack, and the matching dead coral block) and themselves with silk touch.

### 4.4.2 Stairs, slabs, and walls

- Stairs copy the properties of their base block: same hardness, resistance, tool requirement, sound, and flammability. Stair states: facing, half, shape (5), waterlogged. 97 stair blocks exist in total (13 wooden, 16 wool, 16 concrete, 8 cut copper forms, and the stone families).
- Slabs copy their base. States: type (top, bottom, double) and waterlogged. Two bottom (or top) slabs of the same kind merge into a double slab; a double slab drops 2 slab items. 101 blocks.
- Overrides: Stone Slab, Stone Brick Slab, Smooth Stone Slab, Purpur Slab, Quartz Slab, Red Sandstone Slab, Cut Red Sandstone Slab: hardness 2. Sandstone Slab, Cut Sandstone Slab: 2 / 6. Blackstone Slab and Polished Blackstone Brick Slab: 2 / 6. Petrified Oak Slab: 2 / 6 with a pickaxe, drops itself.
- Walls (32 blocks, copy base): Cobblestone, Mossy Cobblestone, Brick, Prismarine, Red Sandstone, Mossy Stone Brick, Granite, Stone Brick, Mud Brick, Nether Brick, Andesite, Red Nether Brick, Sandstone, End Stone Brick, Diorite, Blackstone, Polished Blackstone, Polished Blackstone Brick, Cobbled Deepslate, Polished Deepslate, Deepslate Brick, Deepslate Tile, Tuff, Polished Tuff, Tuff Brick, Resin Brick, Sulfur, Polished Sulfur, Sulfur Brick, Cinnabar, Polished Cinnabar, Cinnabar Brick. States: up (post), per-side none/low/tall, waterlogged.
- Stairs and slabs exist for: all 14 plank-like woods, Cobblestone, Mossy Cobblestone, Stone, Stone Bricks, Mossy Stone Bricks, Smooth Stone (slab only), Granite, Polished Granite, Diorite, Polished Diorite, Andesite, Polished Andesite, Sandstone, Cut Sandstone (slab), Smooth Sandstone, Red Sandstone, Cut Red Sandstone (slab), Smooth Red Sandstone, Bricks, Mud Bricks, Nether Bricks, Red Nether Bricks, Quartz, Smooth Quartz, Purpur, Prismarine, Prismarine Bricks, Dark Prismarine, End Stone Bricks, Blackstone, Polished Blackstone, Polished Blackstone Bricks, Cobbled Deepslate, Polished Deepslate, Deepslate Tiles, Deepslate Bricks, Tuff, Polished Tuff, Tuff Bricks, Resin Bricks, Sulfur, Polished Sulfur, Sulfur Bricks, Cinnabar, Polished Cinnabar, Cinnabar Bricks, Bamboo Mosaic, Crimson and Warped planks, all 16 Wool colors, all 16 Concrete colors, and cut Copper in four stages and waxed forms.

### 4.4.3 Soil, sand, gravel, snow, and ice

- Grass Block 0.6 / 0.6, shovel. Drops Dirt; silk touch drops itself. Has a "snowy" state. Random tick: if the cell above has light level 9 or more (and is not blocked), it tries to spread: it attempts four times to choose a nearby dirt block (up to 1 block horizontally and 3 below to 1 above) with enough light above it, turning it to grass; if the cell above is opaque or lacks light, it reverts to Dirt. Spreading is also blocked by a layer of snow. Bone meal on grass spreads grass and tall grass and flowers nearby (about 128 attempts, flowers appear on 10 percent of picks and grass 12.5 percent) (inferred).
- Mycelium 0.6 / 0.6 spreads the same way and drops Dirt (silk touch: itself). Podzol 0.5 / 0.5 drops itself (shovel). Dirt, Coarse Dirt 0.5 / 0.5. Rooted Dirt 0.5 / 0.5. Dirt Path 0.65 / 0.65 drops Dirt; it is 15 high.
- Farmland 0.6 / 0.6, 15 high, drops Dirt; moisture 0 to 7. Random tick: if water lies within 4 blocks horizontally (up to one above, one below), or rain falls on it, moisture goes to 7; otherwise moisture drops by 1 per random tick; at 0 with no crop above, it turns to Dirt. A creature or player landing on it with enough fall (chance rises with fall distance, scaled by the creature's size) turns it to Dirt (subject to the mob griefing rule); a block placed on top also reverts it. Crops and gates (the "maintains farmland" tag: stem crops, wheat, carrots, potatoes, beetroot, torchflower, pitcher crop, fence gates, and moving pistons) are the blocks that stay valid above farmland; their presence is tied to farmland upkeep (the exact effect is inferred).
- Mud 0.5 / 0.5 (no suffocation; collision 14 high), Packed Mud 1 / 3, Muddy Mangrove Roots 0.7 / 0.7 (shovel).
- Sand, Red Sand: 0.5 / 0.5, shovel, falling. Suspicious Sand and Suspicious Gravel: 0.25, brush target with dusted state 0 to 3, falling, no loot. Gravel 0.6 / 0.6: drops itself with silk touch, otherwise Gravel or sometimes Flint (chance 10 percent, 14 percent, 25 percent, 100 percent at fortune 0 to 3). Clay 0.6: drops 4 Clay Balls (silk touch: block).
- Soul Sand 0.5 (slows walkers to 0.4 speed factor, 14 high collision, counts as sugar or soul speed block); Soul Soil 0.5 (soul speed block). Honey Block: 0.4 speed factor, 0.5 jump factor, sticky; Slime Block: friction 0.8, bounce restitution 1, cancels fall damage.
- Snow (layers 1 to 8): 0.1 / 0.1, shovel (drops layers as Snowballs equal to the layer count when mined with a correct tool; silk touch gives the layer item); Snow Block 0.2 / 0.2 (shovel; drops 4 Snowballs, silk touch gives the block). Random tick: melts away if the block-light level is above 11. Placing onto layers 1 to 7 adds one layer. Snow cannot sit on Ice, Packed Ice, or Barrier; may sit on Honey Block, Soul Sand, Mud even though not solid. Powder Snow 0.25 (entities sink in; leather boots let one walk on it).
- Ice 0.5 / 0.5 (friction 0.98): on a random tick it melts into Water when the block light there exceeds a threshold (about 11 minus the ice's own light dampening, inferred) or in environments where water evaporates; Packed Ice 0.5 / 0.5 (friction 0.98, never melts); Blue Ice 2.8 / 2.8 (friction 0.989); Frosted Ice 0.5 / 0.5 (temporary; melts). Ice, Packed Ice, and Blue Ice need a pickaxe and drop nothing without silk touch; breaking Ice without silk touch leaves Water when a block lies below it. Frosted Ice never drops.

### 4.4.4 Ores and mineral blocks

All ores need a pickaxe of the tier shown. XP is dropped as experience orbs when mined (but not when silk touched).
| Block | Hardness / resistance | Tier | Normal drop | Experience |
|---|---|---|---|---|
| Coal Ore | 3 / 3 | wood | Coal (fortune ore formula) | 0 to 2 |
| Deepslate Coal Ore | 4.5 / 3 | wood | same | 0 to 2 |
| Copper Ore | 3 / 3 | stone | 2 to 5 Raw Copper, fortune | 0 |
| Deepslate Copper Ore | 4.5 / 3 | stone | same | 0 |
| Iron Ore | 3 / 3 | stone | Raw Iron, fortune | 0 |
| Deepslate Iron Ore | 4.5 / 3 | stone | same | 0 |
| Gold Ore | 3 / 3 | iron | Raw Gold, fortune | 0 |
| Deepslate Gold Ore | 4.5 / 3 | iron | same | 0 |
| Nether Gold Ore | 3 / 3 | wood | 2 to 6 Gold Nuggets, fortune | 0 to 1 |
| Lapis Lazuli Ore | 3 / 3 | stone | 4 to 9 Lapis, fortune | 2 to 5 |
| Deepslate Lapis Lazuli Ore | 4.5 / 3 | stone | same | 2 to 5 |
| Redstone Ore | 3 / 3 | iron | 4 to 5 Redstone Dust plus fortune bonus | 1 to 5 |
| Deepslate Redstone Ore | 4.5 / 3 | iron | same | 1 to 5 |
| Diamond Ore | 3 / 3 | iron | Diamond, fortune | 3 to 7 |
| Deepslate Diamond Ore | 4.5 / 3 | iron | same | 3 to 7 |
| Emerald Ore | 3 / 3 | iron | Emerald, fortune | 3 to 7 |
| Deepslate Emerald Ore | 4.5 / 3 | iron | same | 3 to 7 |
| Nether Quartz Ore | 3 / 3 | wood | Nether Quartz, fortune | 2 to 5 |
| Ancient Debris | 30 / 1200 | diamond | itself | none |
Silk touch makes every ore above drop itself, except Ancient Debris which always drops itself. Redstone Ore is lit (light 9) while recently touched or stepped on, and glows for a short time.

Metal and gem blocks (all need pickaxe): Block of Gold 3 / 6 (iron tier), Block of Iron 5 / 6 (stone), Block of Diamond 5 / 6 (iron), Block of Emerald 5 / 6 (iron), Block of Redstone 5 / 6 (a constant signal source), Block of Coal 5 / 6, Block of Lapis Lazuli 3 / 3 (stone), Block of Netherite 50 / 1200 (diamond), Raw Iron, Raw Copper, Raw Gold Blocks 5 / 6 (tiers stone, stone, iron). The five beacon base blocks are Netherite, Emerald, Diamond, Gold, Iron blocks.

### 4.4.5 Wood families

Ten tree woods exist: Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, and the new Poplar. Bamboo is a grass-family "wood" with Bamboo Planks and Block of Bamboo. Crimson and Warped are fungus woods (stems and hyphae) that do not burn.

Per-member list for each tree wood: Log (axis state), Stripped Log, Wood (all-bark), Stripped Wood, Planks, Stairs, Slab, Fence, Fence Gate, Door, Trapdoor, Pressure Plate, Button, Sign (standing and wall), Hanging Sign (ceiling and wall), Shelf, Leaves, Sapling (Mangrove: Propagule; Pale Oak included). Counts: logs tag 48 members; planks 13; wooden slabs 13; stairs 13; doors 13; trapdoors 13; buttons 13; pressure plates 13; fences 13; fence gates 13; signs 26 (standing 13, wall 13); hanging signs 26 (ceiling 13, wall 13); shelves 13.

Shared numbers:
- Logs and Block of Bamboo: 2 / 2 (axe speeds up; any tool still drops). Wood and Stripped Wood and Hyphae: 2 / 2. Mangrove Roots 0.7 / 0.7; Muddy Mangrove Roots 0.7 / 0.7.
- Planks, Bamboo Mosaic, Crimson Planks, Warped Planks: 2 / 3. Their slabs, stairs, fences, gates: 2 / 3; doors and trapdoors: 3 / 3; pressure plates and buttons: 0.5 / 0.5; signs and hanging signs: 1 / 1; shelves: 2 / 3.
- Logs, planks, and all derived wood blocks are flammable (see 4.1.5) except Crimson and Warped ones. Stripped forms keep the flammability. Logs prevent nearby leaf decay (leaves within 6 steps of any log, see 4.4.6).
- Peculiarities: Cherry uses a distinct wood sound; Bamboo planks use a bamboo sound; Crimson and Warped use stem and nether wood sounds. Poplar planks and logs mirror the others.
- Block of Bamboo, Bamboo Mosaic, Bamboo Planks have their own recipes (other sections).

Doors: two blocks tall, 3 thick. States: facing (4), half (lower/upper), hinge (left/right), open, powered. Using a wooden door by hand toggles it and plays a sound and event; wooden doors respond to redstone power (powered state) and to wind bursts (the wood door type lets wind charges open it). Iron Door cannot be opened by hand (only by power). Copper doors open by hand. Upper and lower halves break together; drops come from the lower half only. Placing a door needs a solid-top block below and space above. Hinge side is chosen from the adjacent blocks and where the player looks.

Trapdoors: facing, half (top/bottom), open, powered, waterlogged. Toggled by hand (all wood and copper types; not Iron) or power. Closed trapdoors lie flat; when open they stand against the facing side. Collision is 3 thick (13 to 16).

Fence Gates: facing, open, powered, in wall (lowered when beside a wall); unstable-bottom-center tag members are gates. Open by hand or power; collision 24 high when closed so creatures and players cannot jump over.

Fences: connect to neighbouring fences of the same material class (wooden to wooden, Nether Brick Fence to Nether Brick Fence), to fence gates in line, and to any solid full face. The tag "wooden fences" has 13 members; fences total 14 (with Nether Brick Fence). A lead can be tied.

Buttons: face (floor, wall, ceiling), facing, powered. Wooden buttons stay pressed 30 ticks (1.5 s); stone buttons 20 ticks (1 second) (the stone and polished blackstone set uses 20). Wooden buttons are also pressed by arrows; stone buttons are not. Output: signal 15 while pressed. Hardness 0.5.

Pressure plates: wooden (13) activated by any entity inside the box including items; stone and polished blackstone plates by living mobs and players only; plate released after 20 ticks of no pressure; weighted plates (gold: light, iron: heavy) emit power equal to the entity count scaled (fraction of 15) and release after 10 ticks. Plates are 0.5 hardness and drop themselves.

Signs: standing sign has rotation 0 to 15; wall signs have facing; hanging signs have attach states (ceiling hanging sign can be attached or chained, wall hanging sign has facing). All carry editable text with two sides; interaction opens an edit screen; dye and glow ink sacs change the color; honeycomb waxes (the sign text rules are in the interaction section). Hardness 1 / 1; no collision; fires apply.

Shelves (13 of them): a new storage-like display block with up to 3 slots (inferred); 2 / 3; states: facing, powered, waterlogged, side chain part (connects horizontally with adjacent shelves), and per-slot occupancy. The Shelf Mushroom (0 hardness, plant) is a separate fungus.

Sapling and leaf details are in 4.4.6.

### 4.4.6 Leaves, saplings, and trees

Leaves: 0.2 / 0.2 for all (hoe speeds it; shears or silk touch drop the leaf). States: distance 1 to 7, persistent, waterlogged. Leaves placed by a player are persistent. A leaf block that is not persistent and whose distance to the nearest log (counted through other leaves, max 7) is 7 decays: it breaks, rolling drops, on a random tick. A log gives distance 0; a log is any member of the logs tag. Fourteen leaf types: Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, Red Poplar, Orange Poplar, Yellow Poplar, Azalea, Flowering Azalea. All are flammable (30 / 60), non-solid for spawning except to ocelots and parrots (can spawn on leaves), and block no redstone. Cherry and Pale Oak leaves and the Poplar leaves have no tinted color and shed special particles (Poplar leaves also emit an ambient rustle sound if enough Poplar leaves are nearby; the particle chance for most leaves is 0.01 per animation tick, 0.1 for Cherry, 0.02 for Pale Oak).

Leaf drops without shears or silk touch: a sapling (chances by fortune level 0 to 3 for the standard tree: 5 percent, 6.25 percent, 8.33 percent, 10 percent; Jungle: 2.5, 2.78, 3.125, 4.17 percent), 1 to 2 Sticks with chance 2 percent (2.22, 2.5, 3.33, and 10 percent at fortune 4 or higher), and, for Oak and Dark Oak leaves only, an Apple (0.5, 0.56, 0.625, 0.83, 2.5 percent). Mangrove Leaves drop only Sticks; Azalea and Flowering Azalea Leaves drop Azalea (or Flowering Azalea) as their sapling. Poplar leaves drop Poplar Saplings. Shears or silk touch: the leaf itself.

Saplings: 0 hardness, no collision, flower-pot capable. States: stage 0 to 1. Random tick: if the light at the cell is at least 9, a 1 in 7 chance advances stage; reaching the next tick at stage 1 grows the tree. Bone meal succeeds 45 percent of the time. Tree variants: Oak (normal, or fancy; versions with bee nests appear near flowers), Spruce (single, or 2 by 2 for a mega spruce or mega pine), Birch (normal; bee variant), Jungle (single or 2 by 2 mega), Acacia, Cherry (bee variant), Dark Oak (2 by 2), Pale Oak (2 by 2, pale moss variants on bone meal), Mangrove Propagule (hangs, grows to mangrove trees), Azalea (azalea tree), Poplar (three even variants: red, orange, yellow). Saplings need dirt-type ground (the "substrate" tag: Dirt, Coarse Dirt, Rooted Dirt, Mud, moss blocks, grass-type blocks) or Farmland.

### 4.4.7 Plants, flowers, and crops

General plant rules: most plants have hardness 0 (instant break), no collision, destroy-on-push, and must stand on suitable ground. The default vegetation ground ("supports vegetation") is Dirt, Coarse Dirt, Rooted Dirt, Mud, Moss Blocks, Grass-type blocks, and Farmland; drying plants (Dead Bush, dry grass) also accept Sand, Red Sand and Terracotta; Cactus needs Sand; Sugar Cane needs the vegetation ground or Sand and an adjacent water block (or Frosted Ice); Bamboo needs sand, vegetation ground, or Gravel; Cocoa grows on jungle logs; Lily Pad needs water (or Ice); Azalea accepts vegetation ground or Clay. Replaceable plants (short grass, ferns, dead bush, bush, red shrub, dry grass, seagrass, vines, snow layers, lichen, resin, roots, leaf litter, and others) can be built over directly.

Small flowers (17): Dandelion, Golden Dandelion, Torchflower, Poppy, Blue Orchid, Allium, Azure Bluet, Red Tulip, Orange Tulip, White Tulip, Pink Tulip, Oxeye Daisy, Cornflower, Wither Rose, Lily of the Valley, Open Eyeblossom, Closed Eyeblossom. Each flower carries a stew effect (applied when made into suspicious stew): Saturation (Dandelion, Golden Dandelion, Blue Orchid), Night Vision (Torchflower, Poppy; 5 seconds each), Fire Resistance (Allium 3 s), Blindness (Azure Bluet 11 s), Weakness (the four tulips, 7 s), Regeneration (Oxeye Daisy 7 s), Jump Boost (Cornflower 5 s), Wither (Wither Rose 7 s), Poison (Lily of the Valley 11 s). Saturation effect lasts 0.35 seconds. The Wither Rose can only sit on dirt-type ground and also on Netherrack, Soul Sand, Soul Soil (supports wither rose tag) and harms creatures that touch it. Eyeblossoms switch open and closed with the time of day (random ticking; the open one is the night form; they are tied to the Creaking Heart nearby, inferred). Tall flowers (2 blocks): Sunflower, Lilac, Rose Bush, Peony (drop from the lower half only). Pink Petals and Wildflowers (1 to 4 flower amount per block; drops equal the amount) and Leaf Litter (1 to 4 segments).

Grasses and other: Short Grass and Fern (shears drop themselves; otherwise 12.5 percent chance of Wheat Seeds, plus fortune bonus), Tall Grass and Large Fern (2 tall; shears give 2 of the short form), Dead Bush (shears or sticks), Bush, Red Shrub, Short Dry Grass, Tall Dry Grass, Seagrass and Tall Seagrass (shears), Vine (shears; climbable), Glow Lichen (light 7; multiface; shears), Hanging Roots, Spore Blossom, Moss Carpet, Moss Block, Pale Moss Block and Carpet and Hanging Moss, Big Dripleaf (a tilting platform: stepping on it moves tilt none to unstable to partial to full with delays of 10, 10, and 100 ticks; resets afterward), Big Dripleaf Stem, Small Dripleaf (2 tall), Lily Pad, Frogspawn, Sweet Berry Bush (age 0 to 3, 2 or 3 berries when ripe; slows and hurts entities), Cave Vines (age; berries light 14), Weeping Vines and Twisting Vines (age up to 25), Kelp, Sugar Cane (age 0 to 15, max height 3, grows when age wraps), Cactus (age 0 to 15, max height 3, hurts touching creatures, breaks if solid block beside; at full height it may grow a Cactus Flower on top (chance inferred from the program's constants 0.1 and 0.25)), Bamboo (max height set by program), Bamboo Shoot, Cocoa (age 0 to 2; random tick advances with chance 1 in 5; drops 3 Cocoa Beans when ripe), Nether Wart (age 0 to 3; drops 2 to 4), Crimson and Warped Fungus, Roots, Sprouts, Firefly Bush (light 2), Torchflower Crop, Pitcher Crop and Pitcher Plant (age 0 to 4), Pumpkin and Melon (1 / 1, drop self; Melon drops 3 to 7 Melon Slices with fortune bonus), Mushrooms (light 1 for Brown; random spread; grow into huge mushrooms with bone meal), Huge Mushroom blocks (0.2 / 0.2; drop up to 2 mushrooms or none; silk touch gives the block), Shelf Mushroom, Chorus Plant and Chorus Flower (0.4 / 0.4; chorus plant drops 0 to 1 Chorus Fruit; flower grows up to five-stage branches and needs End Stone), Dried Ghast (dry, hydration 0 to 3, becomes a ghast when fully hydrated), Sea Pickle (1 to 4; light only when in water), Turtle Egg and Sniffer Egg (0.5 / 0.5; hatch stages), Scaffolding.

Crops: Wheat (age 0 to 7), Carrots (0 to 7, drop 1 plus fortune), Potatoes (0 to 7, 2 percent poison chance), Beetroots (age 0 to 3), Melon Stem and Pumpkin Stem (age 0 to 7, attached stems), Torchflower and Pitcher crops.
Crop growth: each random tick, if the light at the crop is at least 9, it grows by one stage with probability 1 / (floor(25 / growth speed) + 1). Growth speed starts at 1; each of the 3 by 3 farmland cells beneath adds 1 (3 more if farmland is moist, scaled: moisture 7 adds more); the crop planted adjacent to the same crop type in a row halves the speed (inferred from the program; numbers 3, 4, 2 appear). Bone meal advances 2 to 5 stages. Crops die and drop if the light falls below 8 or the farmland is lost. Stems at age 7 try to grow a fruit in a horizontal neighbour. Only wheat at age 7 drops the crop item; younger wheat drops seeds only. Carrots and potatoes always drop 1 plus fortune bonuses. A trampling creature breaks crops (with the mob-griefing rule).

Seeds: Wheat Seeds plant Wheat; Melon Seeds and Pumpkin Seeds plant stems (stem drops seeds by age with growing binomial chances); Beetroot Seeds drop from beetroot at age 3; Torchflower Seeds plant Torchflower Crop (stage 0 to 1, becomes Torchflower).

### 4.4.8 Glass

- Glass 0.3 / 0.3; Glass Pane 0.3; Tinted Glass 0.3 (copy of glass, also blocks light); the 16 Stained Glass and 16 Stained Glass Panes 0.3 / 0.3. None drops anything without silk touch (all drop themselves with silk touch). Glass does not spawn creatures on it, does not conduct redstone, and does not suffocate. Panes connect to neighbours like Iron Bars; glass and stained glass count as "impermeable" (they stop certain particles such as wind effects). Glass is made by smelting sand (Sand and Red Sand smelt to glass).

### 4.4.9 Dyed blocks

Each of these exists in 16 colors:
- Wool 0.8 / 0.8 (hoe is not required; shears speed up; flammable 30 / 60; sound-dampening, so vibrations are dampened).
- Wool stairs and slabs (this version has them): same as wool.
- Wool Carpet 0.1 / 0.1 (1 pixel).
- Concrete 1.8 / 1.8 (needs a pickaxe), Concrete Stairs and Slabs 1.8 as well.
- Concrete Powder 0.5 / 0.5, shovel, falling, solidifies when touching water.
- Terracotta (dyed) 1.25 / 4.2 pickaxe; plain Terracotta same.
- Glazed Terracotta 1.4 / 1.4 pickaxe, push only, facing state.
- Stained Glass and Panes 0.3.
- Candles 0.1 / 0.1 (plus one undyed): 1 to 4 per block, lit gives 3 light per candle; Candle Cakes (0.5 / 0.5, 17 of them: the base cake plus 16 dyed candles; drops only the candle).
- Banners 1 / 1 (standing with rotation 0 to 15 and wall); drops keep their patterns; flammable.
- Beds 0.2 / 0.2 (16 colors plus Straw Bed); 2 blocks (head and foot); drop once from the head part; bounce restitution 0.75 and fall damage reduced to 50 percent when landing on them; usable for sleep (rules elsewhere).
- Shulker Boxes 2 / 2 (plain plus 16 dyed; 17 total), copy their contents when broken (see 4.4.12).

### 4.4.10 Metal and copper-style blocks

Iron-family non-block items: Iron Bars 5 / 6 (pickaxe), Iron Chain 5 / 6, Iron Door 5 / 5 (any tool drops; opened only by power), Iron Trapdoor 5 / 5 (pickaxe required), Hopper 3 / 4.8, Anvil, Chipped Anvil, Damaged Anvil 5 / 1200 (falling, immovable; Anvil damage progression is elsewhere), Cauldron 2 / 2, Bell 5 / 5 (any tool), Lantern and Soul Lantern 3.5 / 3.5 (any tool), Enchanting Table 5 / 1200 (pickaxe), Beacon 3 / 3, Conduit 3 / 3, Lodestone 3.5 / 3.5 (pickaxe, immovable), Dispenser and Dropper and Furnace-type 3.5 (pickaxe).

Copper: The copper family weathers over time through four stages (Copper, Exposed, Weathered, Oxidized) and has a Waxed version of each stage that never weathers. Blocks that weather: Block of Copper (3 / 6, pickaxe, stone tier), Cut Copper, Chiseled Copper, Cut Copper Stairs, Cut Copper Slab, Copper Door (3 / 6, any tool), Copper Trapdoor (3 / 6, pickaxe), Copper Grate (3 / 6), Copper Bulb (3 / 6; lit light 15, 12, 8, 4 by stage), Copper Chest (3 / 6, shares chest behavior), Copper Golem Statue (3 / 6, 4 poses), Lightning Rod (3 / 6), Copper Bars (5 / 6), Copper Chain (5 / 6), Copper Lantern (3.5 / 3.5, light 15), plus Copper Torch (light 14; does not weather). Raw forms: Raw Copper Block 5 / 6.
Weathering: each random tick, a copper block has a base chance of 0.0569 (about 5.7 percent) to try to advance one stage; the real chance depends on the nearby blocks at equal or less advanced stages (the program computes a ratio of such neighbours; exact shape inferred). Waxing is done by honeycomb and removed by axe (copper interaction rules elsewhere). Using an axe also scrapes one stage.
Block of Copper, Cut Copper, Chiseled Copper, Cut Copper Stairs and Slab drop themselves.

### 4.4.11 Lighting blocks

Light level by block (0 to 15):
- 15: Glowstone, Sea Lantern, Jack o'Lantern, Shroomlight, Ochre Froglight, Verdant Froglight, Pearlescent Froglight, Lantern, Copper Lantern, Beacon, Conduit, End Portal, End Gateway, Redstone Lamp (lit), Fire, Lava, Respawn Anchor (full charge; scaled 15 times charge divided by 4: charge 1 to 4 gives 3, 7, 11, 15), Campfire (lit), Copper Bulb (lit, unweathered).
- 14: Torch, Copper Torch, End Rod, Cave Vines (with berries), Cave Vines Plant (with berries).
- 13: Furnace, Smoker, Blast Furnace (lit).
- 12: Copper Bulb (lit, exposed).
- 11: Nether Portal.
- 10: Soul Torch, Soul Lantern, Soul Fire, Soul Campfire (lit), Crying Obsidian.
- 9: Redstone Ore and Deepslate Redstone Ore (when lit); Redstone Wall Torch and Redstone Torch give 7 (lit).
- 8: Copper Bulb (lit, weathered); Trial Spawner while active, waiting for reward ejection, or ejecting.
- 7: Enchanting Table, Ender Chest, Glow Lichen.
- 6: Sculk Catalyst; Sea Pickle with one pickle (6), 9, 12, 15 for two, three, four (only when not dead).
- 5: Amethyst Cluster; 4: Large Amethyst Bud, Copper Bulb (lit, oxidized), Trial Spawner while waiting for players; 3: Magma Block, each Candle (3 per lit candle, up to 12), Candle Cake (lit); 2: Medium Amethyst Bud, Firefly Bush; 1: Small Amethyst Bud, Brown Mushroom, Dragon Egg, Brewing Stand, End Portal Frame, Sculk Sensor.
- Variable: Light block (invisible, level 0 to 15; unbreakable, can be replaced and waterlogged), Vault and Trial Spawner by state.
Redstone Lamp and furnace-type blocks and campfires turn lit/unlit with signals or fuel; lit candles can be extinguished by water or wind.

### 4.4.12 Containers

- Chest (2.5 / 2.5, axe speeds; drops with name kept; types single, left, right; connects with a neighbouring chest to form a double chest), Trapped Chest (same; emits power while open), Copper Chest family (weathering; 3 / 6 pickaxe), Ender Chest (22.5 / 600; drops 8 Obsidian, itself with silk touch; light 7), Barrel (2.5 / 2.5; facing includes up and down; opening state), Shulker Box (2 / 2, copies stored items), Hopper (3 / 4.8), Dispenser, Dropper (3.5), Furnace, Blast Furnace, Smoker (3.5), Brewing Stand (0.5), Chiseled Bookshelf (1.5 / 1.5; six slot occupancy flags), Lectern (2.5), Composter (0.6; level 0 to 8: dropping compostable items adds levels with a chance; at 7 turns to 8 after a delay and drops Bone Meal), Decorated Pot (0 / 0; drops itself with its sherds, breaks into parts when cracked), Jukebox (2 / 6 axe), Crafter (1.5 / 3.5), Vault and Trial Spawner (50 / 50; no drop), Bee Nest (0.3) and Beehive (0.6) (honey level 0 to 5; silk touch keeps bees), Cauldron types (Cauldron 2 / 2; Water, Lava, and Powder Snow Cauldrons drop an empty Cauldron; levels 1 to 3), Flower Pot (instant break; potted variants drop the pot and the plant: 41 of them), Campfire (2 / 2; drops 2 Charcoal, silk touch itself).
- Chest, barrel, shulker box, furnace, hopper, dispenser, dropper, brewing stand, and enchanting table keep any custom name when dropped.
- A container's contents spill when the block is broken (inferred).

### 4.4.13 Crafting and processing stations

Crafting Table 2.5 / 2.5 (axe); Furnace, Blast Furnace, Smoker 3.5 (lit light 13); Stonecutter 3.5 (pickaxe); Smithing Table, Cartography Table, Fletching Table, Loom 2.5 (axe); Grindstone 2 / 6 (pickaxe, immovable); Anvils; Enchanting Table (bookshelf power: only Bookshelf provides enchantment power; the transmitter is any replaceable block between); Brewing Stand; Cauldron; Composter; Lectern; Beacon; Note Block 0.8; Jukebox; Respawn Anchor; Lodestone; Chiseled Bookshelf.

### 4.4.14 Decorative, structural, and miscellaneous

- Bookshelf 1.5 / 1.5 (drops 3 Books; silk touch itself), Hay Bale 0.5, Bone Block, Dried Kelp Block 0.5 / 2.5, Sponge and Wet Sponge 0.6, Honeycomb Block 0.6, Target 0.5, Note Block 0.8, Pumpkin, Carved Pumpkin, Jack o'Lantern 1 / 1, Melon 1 / 1, Ladder 0.4, Scaffolding (0, climbable, collision only on top), Cobweb 4 / 4 (needs a sword or shears for drops; shears or silk touch give the Cobweb, otherwise it drops String; slows entities that move through it), Rails (Rail, Powered Rail, Detector Rail, Activator Rail) 0.7 / 0.7, Lever 0.5, Redstone dust, Tripwire, Tripwire Hook, Repeater, Comparator, Observer 3 / 3, Piston, Sticky Piston 1.5 / 1.5 (pushed and pulled blocks follow the push reaction above), Skulls and Heads (1 / 1; rotation 0 to 15 or wall), Creaking Heart (10 / 10; axe; states uprooted, dormant, awake; drops Resin Clump with silk touch rules), Spawner (5 / 5, pickaxe, drops nothing, releases 15 to 43 experience), Trial Spawner, Vault, Chorus blocks, Resin, Copper Golem Statue, Test Blocks.
- Moss Block 0.1 (all drops itself), Sculk (0.2; hoe), Sculk Vein 0.2, Sculk Sensor 1.5 (light 1 when active), Calibrated Sculk Sensor 1.5, Sculk Catalyst and Sculk Shrieker 3 / 3 (hoe speeds). Sculk blocks give experience when broken (rules elsewhere).
- Coral: 5 live coral blocks (Tube, Brain, Bubble, Fire, Horn) 1.5 / 6 pickaxe, each with a dead form; coral plants, coral fans, and wall fans (live: 0 hardness; dead: 0, require a pickaxe or silk touch to drop). Live coral dies when it lacks water adjacent after a short delay (rule elsewhere).
- Potted plants: 41 flower pots with a plant; instant break.
- Portal frames: Obsidian only.

### 4.4.15 Fungus and Nether wood-related blocks

Nether Wart Block, Warped Wart Block: 1 / 1 (hoe). Shroomlight 1 / 1 (light 15). Nylium 0.4. Weeping Vines, Twisting Vines (instant). Crimson and Warped Stems and Hyphae: 2 / 2, not flammable. Soul Sand and Soul Soil.

### 4.4.16 Technical and unbreakable blocks

The unbreakable bottom-layer block (hardness -1, resistance 3,600,000; mobs cannot spawn on it), Barrier and Light (-1 hardness; resistance 3,600,000.8), Command Block, Repeating Command Block, Chain Command Block, Structure Block, Jigsaw Block (-1; tool listed), End Portal, End Gateway, Test Block and Test Instance Block (-1 / 3,600,000), Nether Portal and Moving Piston (-1 / -1), Structure Void (0; invisible). Air, Cave Air, and Void Air are air; Water and Lava have resistance 100 and are liquids; Bubble Column replaces itself. These are in the wither-immune group: Barrier, the unbreakable bottom-layer block, End Portal, End Portal Frame, End Gateway, the command blocks, Structure Block, Jigsaw, Moving Piston, Light, Reinforced Deepslate, Test Block, Test Instance Block.

## 4.5 Interactive behaviours summary

- Opening and closing: doors, trapdoors, fence gates, chests, barrels, shulker boxes (open/close animation), beacons, and cauldrons respond to use; doors toggle with a delay-free state change and send block-open and block-close events.
- Powering: buttons (15 while pressed), levers, pressure plates, Redstone Block (always on), observers, target blocks, daylight detectors, detector rails, tripwire hooks, sculk sensors, lightning rods, copper bulbs (toggle on rising power).
- Growth: saplings, crops, stems, vines, sugar cane, cactus, kelp, bamboo, cocoa, nether wart, chorus flower, sweet berries, coral, dripleaf, moss spreading; budding amethyst, sculk, grass, mycelium.
- Decay: leaves (distance 7), Snow (light above 11), Ice (same), Frosted Ice, copper weathering, Farmland drying, Concrete Powder solidification, Wet Sponge drying (in hot dimensions).
- Replacement and placement: replaceable blocks (grass, snow layers, water, vines, etc.) are overwritten by placement without being broken; a block placed in the same space as a waterloggable partial block lets that block be waterlogged.

## 4.6 Block tags

Tags group blocks for shared rules. 300 block tags exist; the main ones and member counts:

### 4.6.1 Tool and mining tags

- Mineable by axe (304 members, resolved): all logs and stems, planks, wooden doors, trapdoors, fences, gates, slabs, stairs, buttons, pressure plates, signs, hanging signs, banners, bamboo blocks, mosaics, shelves, Bookshelf, Chiseled Bookshelf, Note Block, Barrel, Chest, Trapped Chest, Crafting Table, Cartography Table, Fletching Table, Smithing Table, Loom, Lectern, Jukebox, Composter, Daylight Detector, Ladder, Campfire and Soul Campfire, Bee Nest, Beehive, Vine, Glow Lichen, Cocoa, Bamboo, Melon, Pumpkin, Carved Pumpkin, Jack o'Lantern, Chorus Plant and Flower, Big Dripleaf and Stem, Huge Mushroom blocks, Mangrove Roots, Creaking Heart.
- Mineable by hoe (33): all leaves, Nether Wart Block, Warped Wart Block, Hay Bale, Dried Kelp Block, Target, Shroomlight, Sponge, Wet Sponge, Sculk Sensor, Calibrated Sculk Sensor, Moss Block and Carpet, Pale Moss Block and Carpet, Sculk, Sculk Catalyst, Sculk Vein, Sculk Shrieker, Straw Bed.
- Mineable by shovel (36): Clay, Dirt, Coarse Dirt, Podzol, Farmland, Grass Block, Gravel, Mycelium, Sand, Red Sand, Snow Block, Snow, Soul Sand, Dirt Path, Soul Soil, Rooted Dirt, Muddy Mangrove Roots, Mud, Suspicious Sand and Gravel, and all Concrete Powder.
- Mineable by pickaxe (542): everything stone-like, metal, ore, glazed and dyed terracotta, concrete, copper family, ice, amethyst, coral blocks, Piston family, Anvils, Cauldrons, Rails, Hopper, Stonecutter, and so on.
- Needs stone tool 91, needs iron tool 12, needs diamond tool 5; incorrect-for-wood and gold lists 108 blocks, incorrect-for-stone and copper 17, incorrect-for-iron 5.
- Shears: extreme speed on Leaves (14); major speed on Wool, Wool Slabs, Wool Stairs; minor speed on Glow Lichen and Vine. Sword efficient: leaves, vine, glow lichen, pumpkin, carved pumpkin, jack o'lantern, melon, cocoa, dripleaf blocks, chorus plant and flower; swords break Bamboo and Bamboo Shoot instantly.

### 4.6.2 Family tags (counts)

logs 48, logs that burn 40 (every log except Crimson and Warped stems), the individual wood-type log tags 4 each (log, stripped log, wood, stripped wood), planks 13, wooden slabs 13, wooden stairs 13, wooden fences 13, fences 14, fence gates 13, doors 22 (13 wooden, plus 8 copper, plus Iron Door), wooden doors 13, trapdoors 22, wooden trapdoors 13, buttons 15, wooden buttons 13, stone buttons 2, pressure plates 17 (13 wooden, 2 stone type, 2 weighted), signs 26, standing signs 13, wall signs 13, all signs 52, ceiling hanging signs 13, wall hanging signs 13, all hanging signs 26, wooden shelves 13, banners 32 (16 standing, 16 wall), beds 16, candles 17, candle cakes 17, shulker boxes 17, wool 16, wool carpets 16, wool stairs 16, wool slabs 16, concrete 16, concrete powders 16, concrete stairs 16, concrete slabs 16, terracotta 17, glazed terracotta 16, slabs 101, stairs 97, walls 32, leaves 14, saplings 12, flowers 31, small flowers 17, crops 8, climbable 9 (Ladder, Vine, Scaffolding, Weeping and Twisting Vines and their plants, Cave Vines and plant), rails 4, anvils 3, cauldrons 4, copper blocks 8, copper chests 8, copper golem statues 8, lightning rods 8, lanterns 10, chains 9, bars 9, skulls 7, corals 10 (5 coral plants and 5 coral fans), coral blocks 5, wall corals 5, ice 4 (Ice, Packed Ice, Blue Ice, Frosted Ice), snow 3, sand 3, dirt 3, grass blocks 3, nylium 2, wart blocks 2, moss blocks 2, flower pots 40.

### 4.6.3 Behaviour tags

- Replaceable (30): air, water, lava, short grass, fern, dead bush, bush, red shrub, dry grass, seagrasses, fire, snow, vine, glow lichen, resin clump, light, tall plants, structure void, air types, bubble column, roots, nether sprouts, leaf litter, hanging roots.
- Support tags: vegetation ground (dirt-type, mud, moss, grass blocks, plus farmland); crops (farmland only); sugar cane (vegetation ground and sand); cactus (sand); dry vegetation; azalea; bamboo; cocoa (jungle logs); lily pad (ice and frosted ice); big and small dripleaf; mangrove propagule; wither rose; stem fruit; nether wart (Soul Sand); chorus plant/flower (End Stone); fungus and roots (14 nether-type ground blocks).
- Turns into farmland (hoe): Grass Block, Dirt Path, Dirt. Turns into dirt path (shovel): Grass Block, Dirt, Podzol, Coarse Dirt, Mycelium, Rooted Dirt. (Coarse Dirt becomes Dirt when hoed; Rooted Dirt drops Hanging Roots; other tool conversions elsewhere.)
- Maintains farmland: stems and crops listed in 4.4.3 plus fence gates.
- Prevents nearby leaf decay: all logs (48).
- Enchantment power provider: Bookshelf only (1). Beacon base blocks 5.
- Wither immune 15; dragon immune 19; impermeable 19 (glass types and barrier); dampens vibrations 64 (wool types plus other soft blocks).
- Many spawn-related tags: animals spawnable on, wolves, foxes, rabbits, goats, frogs, camels, parrots (64, includes leaves and logs), polar bears, armadillos, bats, mooshrooms, axolotls.
- Fire: fire and soul fire; infiniburn tags per dimension (Overworld: Netherrack, Magma Block).
- Soul speed blocks: Soul Sand, Soul Soil.
- Fall damage resetting: climbables, Sweet Berry Bush, Cobweb.
- Portals: Nether Portal, End Portal, End Gateway; portal frame: Obsidian.
- Ancillary: geode invalid blocks, sculk replaceable, azalea root replaceable, enderman holdable (45), cat sit, villager sleep, bee attractive (29) and many others used by generation and creature rules (see those sections).

## 4.7 Unverified

- Exact weathering probability weighting by neighbours (only the base chance 0.0569 per random tick was read).
- Exact potent sulfur eruption timers, durations, and damage; Sulfur Spike maximum length and growth rate.
- Vault, Shelf, and Dried Ghast detailed rules (shelf slot count and side-chain behaviour are inferred).
- Shape details for stairs corners, walls, and a few custom shapes are described only in outline from the program's dimensions.
- Whether any Poplar sapling variant is more probable (the three variants appear to have equal weight).
- Oak "fancy" tree chance, bee-nest chances (5 percent) and Pale Oak sapling growth shape.
- The tool-requirement flag on Iron Door (none in this version) and Bell/Lantern (none) was read as stated; their real in-game effect on drops follows that.
- Falling-block conversion rules for Concrete Powder beyond water contact, and Farmland trampling probability formula.
- Which dimension's lava fire effects apply to which blocks (only the "ignited by lava" flag was read).
- Flammability for shelves is inferred to equal Bookshelf's pair for wood-type shelves.
- Mining modifiers for haste, mining fatigue, submerged, and airborne states: the constants (0.2, 0.3, 5) were read but their exact use is inferred.


# 5 Fluids, Physics, Fire, Explosions, and Signal Mechanisms

Conventions used throughout this section. The game simulates 20 ticks per second, so one tick is 0.05 seconds; every delay below is given in ticks first and seconds second. This was confirmed by the fire rules, which apply burning damage when the remaining burn counter is a multiple of 20 and convert seconds to ticks by multiplying by 20. Distances are in blocks. A "random tick" is the background update that each loaded block section receives at a rate set by the world rule for random tick speed (default 3 per section per tick). Rules marked "(inferred)" come from reading program logic rather than from a stated data value.

## 5.1 World rules that govern this section

The following adjustable world rules (with defaults) affect the mechanics below.

| Rule | Default | Effect |
|---|---|---|
| Water source conversion | on | Flowing water with two source neighbours becomes a source |
| Lava source conversion | off | Same for lava; off by default |
| Fire spread radius around player | 128 blocks (a value of minus one means unlimited) | Fire and lava fire-starting only act within this distance of a player |
| Fire damage | on | Burning hurts creatures |
| Fall damage | on | Falling hurts creatures |
| Drowning damage | on | Running out of air hurts |
| Freeze damage | on | Powder snow freezing hurts |
| TNT explodes | on | If off, TNT cannot be primed |
| Block explosion drop decay | on | Drops from blocks destroyed by block-sourced explosions may be lost |
| Mob explosion drop decay | on | Same for creature-sourced explosions |
| TNT explosion drop decay | off | TNT keeps all drops |
| Mob griefing | on | Lets creature explosions and other creature actions change blocks (inferred for explosions) |
| Maximum minecart speed | 8 (range 1 to 1000) | Blocks per second cap for minecarts using the newer movement model |
| Maximum entity cramming | 24 | Crowding limit before damage (listed here for completeness) |
| Random tick speed | 3 | Random ticks per section per tick |
| Spread vines | on | Not used here |
| Command blocks work | on | Command blocks run |
| Maximum block modifications | 32768 | Cap for bulk commands |
| Projectiles can break blocks | on | Lets arrows and similar projectiles trigger or break blocks such as target blocks and TNT interactions |

## 5.2 Fluids

### 5.2.1 The two fluids and their forms

There are two spreading fluids: Water and Lava. Each exists as a source and as a flowing form.

- A source block holds the fluid at the full amount of 8 and is a full-height fluid column.
- Flowing fluid has an amount from 1 to 7, which sets its surface height (higher amount, taller surface). A flowing block directly beneath another block of the same fluid is "falling" and displays as full height with amount 8 but is not a source.
- Fluid height for collision and swimming is amount divided by 9 of a block for non-falling flowing fluid (the program uses a one-ninth step; a falling or source block counts as full height).
- Both fluids are replaceable by being placed over and are removed by a bucket pickup (source only gives a full bucket; flowing fluid cannot be picked up).
- Both have an explosion resistance of 100.
- Both are "washed away" targets for a long list of weak blocks: any flowing fluid that tries to enter a cell holding fire, saplings, corals and coral fans, flower pots, buttons, carpets, candles, rails, skulls, torches (wall and standing), seagrass-type plants, kelp, vines, flowers, grasses, cobwebs, snow layers, scaffolding, end rods, chorus plants, and similar flimsy blocks will destroy them (dropping their items) and take their place. Blocks that block fluid flow are every block that blocks motion plus all signs.
- Water also fills the "waterlogged" state of many blocks; waterlogged blocks hold a water source in the same cell.

### 5.2.2 Spread speed and distance

Each fluid block that needs an update is scheduled; the delay before it updates is the fluid's tick delay.

| Property | Water | Lava in the Overworld and End | Lava in the Nether |
|---|---|---|---|
| Tick delay | 5 ticks (0.25 s) | 30 ticks (1.5 s) | 10 ticks (0.5 s) |
| Amount lost per block of horizontal travel | 1 | 2 | 1 |
| Resulting horizontal reach from a source | 7 blocks | 3 blocks | 7 blocks |
| Distance searched for a downhill drop | 4 blocks | 2 blocks | 4 blocks |

The Nether behaviour comes from a dimension attribute for "fast lava"; the Nether dimension sets it and the other dimensions do not.

Lava has an extra slow-down: when lava would flow into a position where an existing flowing lava block would get taller (the new height exceeds the old height), the spread delay is multiplied by 4 with a 3 in 4 chance. This makes lava that is rising to a higher level fill more slowly.

### 5.2.3 How a fluid update proceeds

When a fluid block is updated, in order:

1. It computes what it should become from its neighbours. Horizontal neighbours of the same fluid contribute their amount minus the drop-off; the block above contributes full strength (falling). If the block has at least two horizontal source neighbours of the same fluid, and the block below is solid or is a source of the same fluid, and the conversion world rule for that fluid is on, it becomes a source. Otherwise its new amount is the highest incoming value; if that is zero or less it becomes empty.
2. If the new state differs from the old one, it is applied and neighbours are scheduled.
3. Downward priority: if the cell below can hold the fluid (is empty, replaceable, or washable, and is not a different fluid that must not mix), the fluid flows down into it as a falling column. Sideways spreading then happens only when the cell below cannot take the fluid, or when the block is a source sitting over a source-count condition of three or more same-fluid sources in the cell below (the exact trigger is summarised, see Unverified).
4. If it cannot go down, it spreads sideways. A flowing block spreads to horizontal neighbours with amount minus drop-off, but only if the amount is greater than 1 after the reduction (so it stops). A source always can spread sideways.
5. Sideways spread prefers downhill: the fluid looks outward up to the slope-search distance (4 for water, 2 or 4 for lava) for a cell where it could drop one level. Only the directions with the shortest path to a drop are used; if no drop is found within range, it spreads in all four horizontal directions.
6. Fluid cannot spread through a wall: the program compares the shapes of the two neighbouring faces, and blocks that block fluid flow stop it. Replacement between fluids is restricted: water meeting lava is handled by the interaction rules in section 5.2.4, and lava refuses to replace a flowing fluid whose surface height is above about 0.44 of a block unless the incoming fluid is water (inferred).

Both fluids have a cell "hole" rule: a source or flowing fluid at the edge of a drop will fall into a hole directly below it before spreading.

### 5.2.4 Water meeting lava: block creation

When lava and water meet, a new block is created and the fluid cell is replaced. The rules check the lava block's neighbours (all sides except below, and the block above) for water, and also the case where water flows onto lava:

- Lava source touched by water: becomes Obsidian.
- Flowing lava touched by water: becomes Cobblestone.
- Falling-lava or lava flowing down into water, or lava flowing sideways into water below it: the water cell becomes Stone (the program replaces the water liquid block with Stone when lava flows downward into water).
- Lava directly above Soul Soil with Blue Ice beside it: Basalt forms (the lava is replaced by Basalt when a Blue Ice neighbour is adjacent and Soul Soil is below).
- Each conversion plays the fizz sound and puffs smoke.

Water flowing into lava is the same as lava meeting water; the result depends on whether the lava cell is a source or flowing.

### 5.2.5 Lava fire-starting and ignition

- Lava block randomly ticks. If fire may spread near a player, it picks a random count from 0 to 2 neighbour-search attempts. For each attempt it moves up to 1 block in a random horizontal direction and up 1 block. If that cell is empty and has a flammable block (one that is ignited by lava) on any side, it places Fire there. Further attempts instead sample positions around the lava and place Fire on top of a flammable block that has air above it.
- Blocks that block lava fire spread are the same set of motion-blocking blocks.
- Entering lava clears freezing, ignites the creature for 15 seconds (300 ticks), and deals 4 damage when the creature takes lava damage (the damage source is lava; creatures with fire immunity take none). The hurt is subject to the normal 10-tick invulnerability after damage, so repeated hits occur roughly every 10 ticks.
- Lava gives off a hissing sound and pops with random chance on air above it (client effect only).

### 5.2.6 Water special rules

- Water on the surface of a source can drop fall damage to zero for any entity touching it (landing in water resets fall distance).
- A water source next to a Sponge is removed (see 5.9.1).
- Water sources can be placed into dry Cauldrons and Powder Snow cauldrons per other sections.
- Water extinguishes burning creatures entering it and fire blocks adjacent to flowing water are washed away.
- Bubble columns: described in 5.3.5.

### 5.2.7 Fluid push on entities

- Entities touching water are pushed along the flow direction by 0.014 blocks per tick of added velocity scale.
- Entities touching lava are pushed by 0.0023333 per tick (0.007 in the Nether).
- Flow direction is computed from the height differences to horizontal neighbours; a block with fluid above it is treated as a full downward flow (also pushing entities down).
- Players in creative flight and entities flagged as not affected by fluids ignore the push.

## 5.3 Movement through fluids and swimming

### 5.3.1 General movement physics (air and ground)

These numbers describe a creature that is walking or falling.

- Gravity: 0.08 blocks per tick squared (an entity attribute with default 0.08). Each tick vertical velocity is reduced by gravity and then multiplied by 0.98.
- Horizontal drag in the air: the velocity is multiplied by 0.91 times the block friction of the block below when on the ground (and by 0.91 in the air).
- Default block friction is 0.6. Other friction values: Ice, Packed Ice, and Frosted Ice have friction 0.98; Blue Ice 0.989; Slime Block 0.8. All other blocks 0.6.
- Block speed factors: Soul Sand and Honey Block have a speed factor of 0.4 (walking speed multiplied by 0.4). Honey Block has a jump factor of 0.5 (jump strength halved).
- Jump: the default jump strength is 0.42 blocks per tick of upward velocity (a jump reaches about 1.25 blocks).
- Step height: 0.6 blocks (creatures walk up half-block-high steps without jumping).
- Safe fall distance: 3 blocks. Fall damage is the fall distance minus the safe distance, rounded up, scaled by the creature's fall-damage multiplier (default 1). Damage is not taken if the creature lands in water, on a climbable block, on Sweet Berry Bush, or on a Cobweb (these reset fall distance). Creatures listed as immune to fall damage: Copper Golem, Iron Golem, Snow Golem, Shulker, Allay, Bat, Bee, Blaze, Cat, Chicken, Ghast, Happy Ghast, Phantom, Magma Cube, Ocelot, Parrot, Wither, Breeze.
- Landing effects by block: Hay Bale reduces fall damage to 20 percent of normal (multiplier 0.2); Honey Block to 20 percent; Slime Block bounces and prevents damage (the bounce is suppressed by Honey Block); Beds reduce damage to 50 percent (inferred from the program); Powder Snow lets creatures fall slowly (movement slowed to 0.9 horizontally, 1.5 times vertical scale); Cobweb slows entities to 0.25 horizontal, 0.05 vertical; Sweet Berry Bush slows to 0.8 horizontal, 0.75 vertical and damages 1 per move; Farmland becomes Dirt when trampled by a falling entity with probability depending on fall size.
- Air drag attribute and friction attribute exist so that individual creatures can modify these.

### 5.3.2 Moving in water

When a creature is touching water and can be affected by fluids:

- Horizontal speed is multiplied each tick by a water slowdown factor: 0.8 normally, 0.9 while sprinting; with the Dolphin's Grace effect 0.96.
- Added swim acceleration is 0.02, and the creature's water movement efficiency attribute scales the extra acceleration toward the sprint boost. When not on the ground the efficiency is halved.
- Vertical velocity: while moving in water gravity is divided by 16 for sinking (a falling creature descends slowly), and the vertical velocity is multiplied by 0.8 (the same 0.8 factor applies to all three axes each tick).
- If the creature collides horizontally with a climbable block while in water it moves upward at 0.2.
- When a creature at the surface bumps into a block that it could step onto, the creature gets a small upward pop (to climb out of the water).
- A creature is "swimming" (and takes the swimming pose) when it sprints while standing in water that is deep enough to submerge, is not riding, and is under water; swimming ends when sprinting stops or the creature leaves water.
- Entering water resets fall distance and extinguishes fire; the splash effect plays the first time the creature enters.
- Items, boats and other entities floating in water rise at a slow rate to the surface; entities that can be ridden and float (those tagged as able to float while ridden) are nudged upward by 0.04 per tick when deeper than their fluid jump threshold.

### 5.3.3 Moving in lava

- Acceleration is 0.02 horizontal.
- If the lava is shallow (the fluid height is at or below the creature's fluid jump threshold) velocity is multiplied by (0.5, 0.8, 0.5); otherwise by 0.5 in all axes.
- Sinking uses gravity divided by 4 when not sprinting.
- A creature can hop out of lava onto a block it bumps into (the same pop as water, with horizontal speed 0.3).

### 5.3.4 Drowning and air supply

- Air supply is 300 ticks (15 seconds) for most creatures.
- While the head is under water and the creature cannot breathe underwater, air drops by 1 per tick; the oxygen bonus attribute gives a chance to skip the loss with probability (bonus divided by (bonus plus 1)).
- When air would drop below minus 20, the air resets to 0 and the creature takes 2 damage of the drowning kind, and this repeats every time the counter again reaches minus 20 (about once per second after the first 15 seconds).
- Out of water, air recovers 4 per tick up to the maximum.
- The drowning damage rule can turn off the damage.

### 5.3.5 Bubble columns

- A Bubble Column forms in water above Soul Sand (pushes up) or Magma Block (drags down); in the program those two blocks are the only ones enabling an upward and a downward column.
- Columns re-check every 5 ticks (0.25 s) after a neighbour change; the update that actually places the column is scheduled at 20 ticks.
- Entities inside an upward column are lifted; entities inside a downward column are pulled down. Boats react specially (inferred).
- A bucket can pick up water from a bubble column (leaving air).

## 5.4 Gravity-affected blocks

### 5.4.1 What falls

Blocks that fall when unsupported: Sand, Red Sand, Suspicious Sand, Gravel, Suspicious Gravel, all 16 colours of Concrete Powder, the three Anvil states (Anvil, Chipped Anvil, Damaged Anvil), and the Dragon Egg. Speleothems (the pointed dripstone and Sulfur Spike) also detach and fall as falling blocks when their support is lost, described below.

### 5.4.2 When a block falls

- When placed, and whenever a neighbour changes, the block schedules an update 2 ticks (0.1 s) later (the delay after placement used by the base falling-block rule).
- On that update, if the block below is "free" (air, fire, or a replaceable block such as a flowing fluid or snow layer) and the block is above the lowest world level, the block is removed and a falling block entity is created at that position.
- The entity falls with gravity 0.04 per tick (half normal gravity). Each tick velocity is multiplied by 0.98 (air drag).
- When the entity lands it becomes a block again if the space can be replaced and, if it is a block with its own survival rules, if it can survive there; otherwise it breaks and drops its item (subject to the block-drops world rule).
- If it lands in water, it is placed as a waterlogged block if the type allows it.
- The entity is discarded and drops its item if it has existed for more than 100 ticks (5 s) while outside the world's vertical range, or for more than 600 ticks (30 s) in any case.
- When a falling block lands on a pressure-plate-like or non-solid replaceable block it replaces it; when it lands on a piston head or a moving piston it bounces: velocity is multiplied by (0.7, minus 0.5, 0.7) and the entity keeps going (the program applies this to landing on a moving piston).
- Concrete Powder turns into the matching Concrete when it touches water: when it lands in water, when water is adjacent to its sides or top when placed, or when a neighbour update brings water adjacent (but not water below it). It also converts when a falling block lands inside water.

### 5.4.3 Damage from falling blocks

- Falling blocks harm creatures only if they are flagged as hurting entities. Only the Anvil family sets this: damage per block fallen is 2.0, capped at 40.
- Damage: take the distance fallen minus 1, rounded up; if that is zero or less nothing happens; multiply by 2.0, round down, and cap at 40. All living entities in the block's bounding box (excluding creative and spectator players) take that damage of the falling-block kind.
- For an Anvil, after damaging, there is a chance of 5 percent plus 5 percent per block of fall distance (after subtracting 1) that the anvil degrades one step (Anvil to Chipped Anvil to Damaged Anvil); a Damaged Anvil that degrades is destroyed. The sound of landing plays when the anvil lands.
- Pointed Dripstone and Sulfur Spike falling stalactites deal 2 damage per block fallen, up to a maximum of 40, using the stalagmite damage kind for creatures standing on a stalagmite tip; when a creature falls onto a stalagmite tip, fall damage is multiplied by 2.5 (inferred from the constant).

### 5.4.4 Other fall-related interactions

- Dripstone stalactites: when their support is lost they fall with the same entity.
- Scaffolding falls when unsupported over a distance of 7 blocks horizontally (its stability value is capped at 7).

## 5.5 Fire

### 5.5.1 Fire blocks

- Fire: placed by flint and steel, fire charge, lava, lightning, explosions with fire, or spread. Deals 1 damage per contact event to creatures inside it and sets them on fire (see 5.5.4).
- Soul Fire: burns on Soul Sand or Soul Soil only (the blocks tagged as soul fire base). Deals 2 damage. It never spreads and never burns other blocks. It does not need flammable blocks next to it.
- Both are replaceable, non-colliding, and light sources. Fire is destroyed by water.

### 5.5.2 Fire's life cycle (ordinary Fire)

Fire has an age from 0 to 15. Its scheduled update repeats every 30 to 39 ticks (1.5 to 1.95 s): a base of 30 plus a random 0 to 9.

At each update, in order:

1. The update is rescheduled. If fire may not spread near any player (see world rule), nothing else happens.
2. If the block cannot survive there (no solid support below and no flammable neighbour), it is removed.
3. Whether the block below is "infinite burn" is checked: in the Overworld and End, Netherrack and Magma Block; in the Nether, the same; in the End also the unbreakable bottom-layer block. Fire above such a block never burns out by itself.
4. If the fire is at age 0 and it is raining on it or on one of its four horizontal neighbours, it is extinguished with probability 0.2 plus 0.03 times the age (so 20 percent at age 0).
5. The age increases by 0 or 1 (0, 0 or 1 equally likely, so it ages by 1 with chance one third), capped at 15.
6. If the fire is not above an infinite-burn block:
   - If no neighbouring block is flammable, then if the block below is not solid on top or the age is above 3, the fire is removed; the fire survives otherwise.
   - If the age is 15 and a random 1 in 4 is hit and the block below is not flammable, the fire is removed.
7. Burning out neighbours: fire tries to burn each of its six neighbours. Horizontal neighbours use a chance denominator of 300; the neighbour above and below use 250; in biomes or dimensions with the increased burnout attribute the denominator is reduced by 50. A neighbour burns if a random integer below the denominator is below the neighbour's burn odds (section 5.5.3). When it burns: if a random integer below the fire's age plus 10 is less than 5 and it is not raining there, the neighbour is replaced by fire with age equal to the current age plus a random 0 to 4 divided by 4 (capped at 15); otherwise it is removed. A TNT block that burns is primed instead of just removed.
8. Spreading into empty cells: for every cell within 1 block horizontally and from 1 block below to 4 blocks above, other than the fire itself, if the cell is empty it takes the highest ignite odds of its six neighbours. If that is above zero, a spread value is computed as (ignite odds plus 40 plus 7 times the difficulty level, where difficulty is 0 for Peaceful, 1 Easy, 2 Normal, 3 Hard) divided by (age plus 30), halved again in the increased-burnout setting. A random integer below k (100 for cells up to 1 above, plus 100 for each additional block of height above that) must be at or below this value, and it must not be raining at the cell; then fire is placed with age equal to the current age plus a random 0 to 4 divided by 4, capped at 15.

### 5.5.3 What burns

Each flammable block has two numbers: ignite odds (how much it encourages nearby fire to spread into the space beside it) and burn odds (how likely it is to be consumed). A block that is waterlogged has zero for both. A block counts as flammable for the fire rule if its ignite odds are above zero. The values are:

| Odds (ignite / burn) | Blocks |
|---|---|
| 5 / 20 | All planks (Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Poplar, Mangrove, Bamboo) and Bamboo Mosaic; all matching slabs, stairs, fences, and fence gates of those woods; Mangrove Roots; Composter; Beehive |
| 5 / 5 | All logs, woods, stripped logs and stripped woods of every type (including Bamboo Block and stripped Bamboo Block); Block of Coal |
| 30 / 60 | All leaves (Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, the three Poplar leaf colours, Azalea Leaves, Flowering Azalea Leaves); Azalea and Flowering Azalea; Hanging Roots; all wool blocks, wool stairs and wool slabs; Dried Kelp Block; Straw Bed |
| 30 / 20 | Bookshelf; Lectern; Bee Nest; all wooden shelves (Acacia, Bamboo, Birch, Cherry, Dark Oak, Jungle, Mangrove, Poplar, Oak, Pale Oak, Spruce) |
| 15 / 100 | TNT; Vine; Glow Lichen |
| 15 / 60 | Cave Vines and Cave Vines Plant |
| 15 / 20 | Target |
| 60 / 100 | Short Grass, Tall Grass, Fern, Large Fern, Dead Bush, Bush, Short Dry Grass, Tall Dry Grass, Firefly Bush, all flowers (Dandelion, Golden Dandelion, Poppy, Blue Orchid, Allium, Azure Bluet, the four tulips, Oxeye Daisy, Cornflower, Lily of the Valley, Torchflower, Wither Rose, open and closed Eyeblossom), tall flowers (Sunflower, Lilac, Rose Bush, Peony, Pitcher Plant), Pink Petals, Wildflowers, Leaf Litter, Cactus Flower, Red Shrub, Sweet Berry Bush, Spore Blossom, Big and Small Dripleaf (and stem) |
| 60 / 60 | Bamboo; Scaffolding |
| 60 / 20 | Hay Bale; all coloured carpets |
| 5 / 100 | Pale Moss Block, Pale Moss Carpet, Pale Hanging Moss |

Blocks not listed (stone, dirt, metals, glass, and so on) do not burn. Netherrack and Magma Block are not flammable but act as eternal fuel for fire placed on them; Soul Sand and Soul Soil support Soul Fire.

Moss Carpet, Moss Block, Nether wood types (Crimson and Warped stems and planks), and similar are not in the flammable table and do not burn.

### 5.5.4 Burning creatures

- Entering a Fire block ignites a creature for 8 seconds (160 ticks), unless it is fire immune. If the creature's burn counter is below zero (a post-fire immunity window) it is increased by 1; players already burning gain an extra 1 to 2 ticks per tick spent in fire. The creature takes 1 damage (2 in Soul Fire) when it first enters, and further contact damage while it stays.
- While burning, a creature loses 1 health (fire kind) every 20 ticks (each second) when its burn counter is a multiple of 20 (except when it is in lava, where lava damage applies instead), and the counter drops by 1 per tick.
- Rain, entering water, or a fire-extinguishing block clears burning. When fire is extinguished the counter is set to a negative value (a short immunity to re-ignition).
- Fire damage can be disabled by the fire damage world rule.
- Other flame sources: Campfire damages entities standing in it by 1 per contact; Soul Campfire 2. Magma Block deals 1 damage to creatures that walk on it (not when sneaking or when protected by fire resistance or frost walking). Cactus deals 1 damage on contact. Sweet Berry Bush deals 1.

### 5.5.5 Extinguishing and spread control

- Water flowing onto Fire removes it. A player can punch out fire (sound plays).
- Rain extinguishes only low-age fire (age 0 at the start of 5.5.2).
- Fire cannot spread while no player is within the spread radius (default 128 blocks).
- Soul Fire has no spreading logic.

## 5.6 Explosions

### 5.6.1 Sources and power

| Source | Power (radius) | Fire created | Block interaction |
|---|---|---|---|
| TNT (block or primed) | 4.0 (adjustable per entity up to 128) | no | destroy (drop decay governed by the TNT rule) |
| TNT Minecart | derived from the cart's speed (the constant 1.5 appears in the code; exact formula unread) | no | destroy |
| Creeper | 3 (6 when charged) | no | creature rule (destroy only if mob griefing) |
| Ghast fireball (Large Fireball) | explosion power of the projectile, default 1 | optional | creature rule |
| Wither Skull | 1 | no | creature rule |
| Wither (on spawn) | 7 | no | creature rule |
| End Crystal | 6 | no | block interaction, destroy (crystal is destroyed when hit) |
| Bed used where beds explode (Nether, End) | 5 | yes | block rule |
| Respawn Anchor used outside the Nether | 5 | yes | block rule |
| Sulfur Cube explosion | creature-specific (see creature section) | | |
| Wind Charge | 1.2 | no | trigger only (flips buttons, levers, doors, trapdoors, gates, and the like; breaks nothing) |
| Breeze Wind Charge | 3.0 | no | trigger only |
| Enchantment explosion effect | per enchantment | | |
| Ender Dragon respawn ritual: crystals fire a visible blast of 6 with no block damage | 6 | no | none |

### 5.6.2 How an explosion works, step by step

1. Create the blast at a centre point with a radius R (the "power").
2. Determine affected blocks by casting rays from the centre: a grid of 16 by 16 by 16 directions taken from the faces of a cube (the points where at least one coordinate is at the minimum or maximum, which gives 1352 rays). Each ray starts with strength R times a random factor between 0.7 and 1.3 (0.7 plus a random 0 to 0.6), and advances in steps of 0.3 blocks. At each step it loses 0.225 strength just for moving. At each block or fluid position it enters (inside the world bounds), if the cell is not empty air, it loses (resistance plus 0.3) times 0.3 strength, where resistance is the greater of the block's explosion resistance and the fluid's explosion resistance. If strength remains above zero and the block is allowed to explode, the block is added to the destroy list.
3. Entities: every entity within 2 times R blocks of the centre that does not ignore explosions is processed. Let the distance ratio be distance divided by (2 times R). A creature's exposure is the fraction of rays from the centre to a grid of points across its bounding box that are unobstructed.
   - Damage (if the entity may be damaged and teams allow it): impact = (1 minus distance ratio) times exposure; damage = floor of ((impact squared plus impact) divided by 2, times 7, times 2 times R, plus 1). Fractional results are truncated.
   - Knockback: the entity is pushed away from the centre (toward its eye point; TNT uses its own position) with strength (1 minus distance ratio) times exposure times the damage calculator's knockback multiplier (1 by default) times (1 minus its explosion knockback resistance). This is added to its velocity.
   - A redirectable projectile hit by the blast has its owner set to the explosion's source.
   - Players that are hit and are not spectators (and not creative flying) are recorded so their client can apply the push.
4. Blocks: blocks on the destroy list are processed in random order. Each block gets a notice that it was hit by an explosion (this is how TNT chain reactions and triggered blocks work), and then, if the explosion destroys blocks, the block is replaced by air and its drops are created. When drop decay applies, each drop is kept only with probability one divided by R (so a larger blast keeps fewer drops); stacks of the same kind at one position are merged.
5. Fire: for explosions that set fires, each destroyed-block position that is now air and has a solid block below it has a 1 in 3 chance of becoming Fire.
6. A game event for the explosion is emitted (it can be heard by vibration sensors).

Block interaction modes in the program: Keep (no block change), Destroy (all drops kept), Destroy with decay (drops lost with chance 1 divided by R), and Trigger (blocks only receive the explosion hit notice). Source categories map as follows: TNT uses the TNT rule; mobs use the mob rule (creature griefing); blocks (beds, anchors, crystals) use the block rule; "trigger" is used by wind charges; "none" is used by the dragon ritual.

A small blast (radius under 2, or one that does not alter blocks) uses small particles.

### 5.6.3 Block explosion resistance

Resistance of each block and fluid comes from the block catalog. Fluids are 100. Obsidian-class blocks and the unbreakable bottom-layer block can be effectively immune. For the dragon and the Wither, blocks tagged as immune are unaffected by those creatures' own destruction (including Barrier, the unbreakable bottom-layer block, portals, command blocks, Structure Blocks, Jigsaw, Moving Piston, Reinforced Deepslate; the dragon is also stopped by Obsidian, Crying Obsidian, End Stone, Iron Bars, Respawn Anchor; the Wither is also stopped by Light blocks). A tag also lists blocks that stop wind charge explosions: Barrier and the unbreakable bottom-layer block.

### 5.6.4 TNT

- Ignition: by Flint and Steel (the item takes 1 durability), by Fire Charge, by a burning projectile or arrow that hits it, by fire next to it burning the block, by an explosion hitting it, or by a redstone signal (when powered on placement or on neighbour change). If the TNT-explodes rule is off, igniting shows a message that TNT is disabled and does nothing. A player breaking a TNT block directly may also prime it (the program has a break-triggered priming path; the exact conditions were not traced).
- Result: the block is removed and a Primed TNT entity appears. Primed TNT has a fuse of 80 ticks (4 s) by default (stored value; can be set), gravity 0.04 per tick, air drag 0.98, on-ground velocity multiplier (0.7, minus 0.5, 0.7), and starts with a small upward velocity of 0.2 and a random horizontal velocity of up to 0.02 in each horizontal axis.
- When the fuse reaches zero the entity is removed and an explosion of power 4.0 occurs 0.0625 of a block above its base (centre at about 0.0625 height). Smoke particles show while it fuses.
- Chain reaction: TNT blocks hit by an explosion become Primed TNT with a short fuse: a random value from 0 up to (fuse divided by 4 minus 1) plus fuse divided by 8, which for 80 is between 10 and 29 ticks (0.5 to 1.45 s). So a chain of TNT detonates in staggered pieces.
- A TNT Minecart explodes when it takes a hard fall, is burned, or is hit by an explosion (see the vehicles section).

## 5.7 The signal network: concepts

### 5.7.1 Signal strength and power types

- Every signal has a strength from 0 to 15.
- A block is "powered" if any of its six neighbours gives it power. Power arrives in two kinds: strong power (a source delivers it directly into a full solid block, which then carries the power to adjacent consumers and redstone dust) and weak power (delivered only to a block that the source touches directly, or to dust). Which sources give which kind is given per block below. A solid opaque block that receives strong power acts as a source of 15 for neighbours (but not for further dust through it).
- Redstone Wire (dust) attaches to adjacent wire, sources, and some consumers, and decreases the signal by 1 per block travelled (inferred from the standard behaviour; the dust's power state holds 0 to 15). A dust adjacent to a source starts at that source's strength; dust fed by dust has one less. The game uses a standard evaluator for dust by default; an alternative, experimental evaluator for faster dust updates exists and only runs when the "redstone experiments" feature is enabled in the world.
- Dust connects up and down one block when the intermediate cell does not block; sources and repeaters or comparators facing it connect as line ends.
- Update order: neighbours are updated when a block changes; "scheduled ticks" delay output (see each block). A scheduled update can carry priority (extremely high, very high, high, normal) used by diodes so that when a repeater is being locked or released, the one facing away runs first.
- The analog output of containers: comparators read containers, the faces of certain blocks, and give a 0 to 15 value.

### 5.7.2 Power sources, with strength and delay

| Source | Output | Delay and behaviour |
|---|---|---|
| Lever | 15 when on | Instant; toggles on use; strong power into its mounting block, weak to neighbours; a sound and particles play; hit by a wind charge or explosion it toggles |
| Stone Button (also Polished Blackstone Button) | 15 while pressed | Stays pressed 20 ticks (1.0 s) (the polished blackstone value inferred equal to stone); pressed by players; stone-type buttons are not triggered by arrows (inferred) |
| Wooden buttons (Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, Poplar, Bamboo, Crimson, Warped) | 15 while pressed | Stays pressed 30 ticks (1.5 s); wooden types can also be pressed by arrows and similar projectiles |
| Stone-family Pressure Plates (Stone, Polished Blackstone) | 15 while occupied | Detects living creatures only; stays active 20 ticks (1.0 s) after the last occupant leaves |
| Wooden Pressure Plates (all 13 woods) | 15 while occupied | Detects any entity including items and projectiles; 20 tick hold |
| Light Weighted Pressure Plate | 1 to 15 | Counts entities on it up to a cap of 15; signal = the count (up to 15), computed as the capped count divided by 15 times 15 rounded up; 10 tick hold (0.5 s) |
| Heavy Weighted Pressure Plate | 1 to 15 | Cap 150 entities; signal = ceil of (capped count divided by 150 times 15); 10 tick hold |
| Block of Redstone | constant 15 | Strong source on all sides; pushable |
| Redstone Torch | 15 when lit | Powers all neighbours except the block it is attached to and strongly powers the block above; inverts the power of the block it is attached to; reacts 2 ticks (0.1 s) after the input changes; burns out (see 5.8) |
| Repeater | 15 when on | Output at the front only; delay 1 to 4 steps of 2 ticks each (2, 4, 6, or 8 ticks; 0.1 to 0.4 s); regenerates a full 15; can be locked by another diode feeding its side |
| Comparator | 0 to 15 | Delay 2 ticks (0.1 s); see 5.8.2 |
| Observer | 15 for 2 ticks | See 5.8.3 |
| Daylight Detector | 0 to 15 | See 5.8.5 |
| Target | 1 to 15 | See 5.8.6 |
| Lightning Rod | 15 for 8 ticks (0.4 s) when struck | Range for attracting lightning 128 blocks |
| Tripwire Hook | 15 while powered | See 5.8.7 |
| Detector Rail | 15 while a minecart is on it | Rechecks every 20 ticks; analog value for comparators |
| Sculk Sensor | 1 to 15 | See 5.8.8 |
| Calibrated Sculk Sensor | 1 to 15 | See 5.8.8 |
| Lectern, Jukebox, Chiseled Bookshelf, Cake, Composter, Cauldron, Hopper, Barrel, Chest, Furnace, Brewing Stand, Dispenser, Dropper, Crafter, Beehive, Bee Nest, Respawn Anchor, End Portal Frame | analog value via comparator only | Provide readings, not outputs |
| Trapped Chest | up to 15 while open (inferred) | Power equals the number of viewers, capped at 15 |
| Command Block | n/a | Acts as a consumer of power |

### 5.7.3 Consumers (power-driven blocks)

| Consumer | Behaviour |
|---|---|
| Redstone Lamp | Turns on instantly when powered; turns off 4 ticks (0.2 s) after power is lost; light level 15 |
| Door, Trapdoor, Fence Gate | Open instantly when powered and close when unpowered; wooden and copper types respond to hands, iron does not (powered only); wind charges toggle types that allow it |
| Note Block | Plays its note once when it becomes powered; the pitch has 25 values (0 to 24), each step raising pitch by one semitone (a factor of two to the power of one twelfth), instrument chosen by the block beneath and by a head or other item above; volume 3 |
| Piston and Sticky Piston | See 5.9 |
| Dispenser and Dropper | See 5.10 |
| Hopper | Locked (disabled) while powered; see 5.11 |
| Powered Rail and Activator Rail | See 5.12 |
| TNT | Primes when powered |
| Copper Bulb (all oxidation levels and waxed) | Toggles its lit state each time it receives a new rising signal (not while held); comparator output 15 when lit; has a separate powered state |
| Crafter | Crafts when a rising signal arrives; delay 4 ticks (0.2 s) before crafting; the crafting animation lasts up to 6 ticks |
| Redstone Ore | Not a consumer; lights up when touched or walked over |
| Lectern | Outputs signal for the page, emits a pulse on turning |
| Bell | Rings when powered or hit |
| Command Block (normal, chain, repeating) | Run on power (impulse) or always; chain length limit enforced |
| Sculk Shrieker, Respawn Anchor, End Portal Frame | Not signal consumers in the ordinary sense |

## 5.8 Signal blocks in detail

### 5.8.1 Redstone Torch

- It is on by default. It turns off 2 ticks (0.1 s) after the block it is attached to receives power, and on again 2 ticks after that power goes away.
- Burnout: it keeps a record of recent toggles; if it would toggle more than 8 times within 60 ticks (3 s) it burns out, shows smoke, and stays off until it is updated again; it re-checks 160 ticks (8 s) later.
- Wall Redstone Torch behaves the same on the side of a block.

### 5.8.2 Comparator

- Two modes: compare and subtract. In compare mode, output equals the rear input if the rear input is greater than or equal to the greatest side input, otherwise 0. In subtract mode, output equals the rear input minus the greatest side input, not below zero.
- The rear input comes from the block behind: it reads a power value, or, if that block is a container or other block with an analog reading, the reading. It can also read through one solid block, and it reads an item frame on the far side of that block (using the frame's rotation, 0 to 8, as the signal).
- Delay 2 ticks (0.1 s). Output is delayed and, for the same position, ordered by priority.

### 5.8.3 Observer

- Faces a direction; detects any state change of the block in front of it (placement, removal, or property change, including crop growth, a door opening, a piston extending).
- When it sees a change it schedules itself 2 ticks (0.1 s) later, turns on, and outputs 15 from its back side; it then turns off 2 ticks later, producing a 2-tick (0.1 s) pulse. Placing an observer while powered also triggers it. The signal is strong through its back.

### 5.8.4 Repeater

- Delay setting 1 to 4 (adjusted by using it), each step 2 ticks, so 2, 4, 6, or 8 ticks (0.1, 0.2, 0.3, 0.4 s).
- It restores signal to 15. It can be locked: while a powered repeater or comparator feeds its side, its output holds its current state.
- It only feeds the block in front. Scheduled priority is extremely high when the repeater faces a diode that must update first, very high when it is being turned off, and high otherwise (inferred from priority constants).

### 5.8.5 Daylight Detector

- Output depends on the sun: it uses the sun's angle and the sky light, giving 0 at night and up to 15 at noon; the program takes the cosine of the sun's angle, rounds it, and clamps to 0 to 15 after scaling the sky brightness by the cosine.
- Using it toggles it to inverted mode (output 15 minus the value), which then gives high output at night.
- It updates once every 20 ticks (1 s).

### 5.8.6 Target

- Output 1 to 15 depending on how close to the centre a projectile hits: the signal is the larger of how far the hit is from the centre of the face, mapped so the exact centre gives 15 and the edge gives 1 (the program takes the distance from the centre, clamps, and rounds up).
- Stays powered 20 ticks (1 s) after an arrow or other pickup-style projectile hits it; 8 ticks (0.4 s) for other projectiles.
- It is flammable (15 ignite odds, 20 burn odds).

### 5.8.7 Tripwire and Tripwire Hook

- Tripwire strings stretch between two Tripwire Hooks; the longest allowed run is 41 string blocks, so the hooks can be at most 42 apart (distance 1 to 42 in the program's range).
- Any entity that touches the string triggers it (including items and arrows); the wire rechecks every 10 ticks (0.5 s) while powered. Breaking a wire with Shears does not trigger it (it becomes "disarmed").
- The hook outputs 15 while the line is powered, and powers the block it is on.

### 5.8.8 Sculk Sensor and Calibrated Sculk Sensor

- A Sculk Sensor listens for vibrations (game events) within 8 blocks; a Calibrated Sculk Sensor within 16 blocks.
- Stays active 30 ticks (1.5 s) after sensing (Calibrated: 10 ticks, 0.5 s), then enters a cooldown of 10 ticks (0.5 s) during which it ignores new vibrations.
- Output strength depends on distance to the source (closer gives a stronger signal, 15 minus a value proportional to distance divided by range) and on the type of event: each event type has a frequency from 1 to 15. The signal level of the Calibrated variant is filtered: it only reacts when the event's frequency equals the redstone signal fed into its back.
- Event frequencies: Step 1, Swim 1, Flap 1; Projectile Land, Hit Ground, Splash, Bounce 2; Item Use Finish, Projectile Shoot, Instrument Play 3; Entity Action, Elytra Glide, Unequip 4; Entity Dismount, Equip 5; Entity Interact, Shear, Entity Mount 6; Entity Damage 7; Drink, Eat 8; Container Close, Block Close, Block Deactivate, Block Detach 9; Container Open, Block Open, Block Activate, Block Attach, Prime Fuse, Note Block Play 10; Block Change 11; Block Destroy, Fluid Pickup 12; Block Place, Fluid Place 13; Entity Place, Lightning Strike, Teleport 14; Entity Die, Explode 15. The 15 resonance events carry frequencies 1 to 15, produced when a sensor next to an Amethyst Block resonates.
- Events ignored by sneaking creatures: landing, projectile shooting, stepping, swimming, and item-use events. Wool blocks (and wool carpets, slabs, stairs) dampen vibrations passing through them; wool occludes vibration signals.
- A Sculk Sensor placed in water works; it is waterloggable.

### 5.8.9 Lightning Rod

- Attracts lightning within 128 blocks. When struck it powers for 8 ticks (0.4 s) with strength 15, strongly into the block it is attached to. It sparks visually on a cycle of 200 ticks.
- Copper oxidation changes appearance only; waxed forms stop oxidation.

### 5.8.10 Copper Bulb

- Each time the block receives a rising signal (goes from unpowered to powered) it flips its lit state; light level follows the lit state; comparator output is 15 if lit and 0 otherwise.
- All four oxidation stages and their waxed forms work identically; brightness differs by oxidation stage (see block catalog).

### 5.8.11 Crafter

- A block with a 3 by 3 grid of slots that crafts from its contents when it receives a rising signal; slots can be individually disabled. It checks 4 ticks after the signal arrives, and the crafting animation lasts up to 6 ticks. The result is ejected from its front like a dropper. Reads as a comparator signal based on filled slots.

### 5.8.12 Potent Sulfur (geyser block)

This is a block with four states: Dry, Wet, Dormant, Erupting, and Continuous.
- It is Dry when out of water; Wet when covered by a water source; and shows geyser behaviour when water is above it and the source below it is a geyser-causing block: Lava below causes a continuous eruption; Magma Block below causes periodic eruptions (alternating between Dormant and Erupting).
- Periodic timing counts in whole seconds (the counter drops once every 20 ticks): a dormant period of 10 times (column height minus 1) plus a random 15 to 30 seconds, and an erupting period of (height minus 1) plus a random 1 to 2 seconds (inferred from the program). The random values are fixed per position from the world seed.
- While active, entities in the geyser column are launched upward: a base launch speed of 0.3 plus a force of 0.2 (the column is up to 6 blocks long through passable blocks).
- Creatures within 2.5 blocks horizontally of a source are given the Nausea effect for 80 ticks (4 s), reapplied every 10 ticks (0.5 s), with a range of 3 blocks.
- Eruption start plays a sound; geysers are heard and seen with particles. (Details of the Sulfur Cube creature belong elsewhere.)

## 5.9 Pistons

### 5.9.1 Behaviour

- A Piston extends when it receives power (including power that would reach the block above it, the usual "quasi-connected" behaviour (inferred)). A Sticky Piston additionally pulls back the block it holds when it retracts.
- A piston pushes up to 12 blocks in a line. If the line contains more than 12 movable blocks, the piston does not move.
- Extension and retraction each take 2 ticks (0.1 s) of motion (the moving block advances half a block per tick). During the move the cell contains a Moving Piston block carrying the pushed block. Entities in the way are pushed along (the push offset is 0.01 and the maximum push step per tick 0.51 of a block).
- The piston sounds play on extend and retract.
- Power change events are delivered as block events immediately; a piston that receives power during an already running move waits.
- A sticky piston retracting with a pulse shorter than the move may leave the block behind (the program checks whether the cell in front is already a Moving Piston).

### 5.9.2 What can and cannot be moved

- Immovable (never pushed or pulled): Obsidian, Crying Obsidian, Piston Head, Moving Piston, Nether Portal, End Portal, End Gateway, Anvil, Chipped Anvil, Damaged Anvil, Barrier, Grindstone, Respawn Anchor, Lodestone, Reinforced Deepslate, any block with unbreakable hardness (such as the unbreakable bottom-layer block and command-type blocks), and any block that has block data of its own (chests, furnaces, hoppers, dispensers, signs, banners and the like; blocks with a block entity cannot be pushed), and an already extended piston.
- Destroyed when pushed (the block pops and drops its items instead of moving): most flimsy blocks, including saplings, flowers, grasses, vines, torches (all types), redstone dust, redstone torches, repeaters and comparators, levers, buttons, pressure plates, doors, ladders, cobwebs, snow layers, cactus, sugar cane, crops, pumpkin and melon blocks, carved pumpkins, Jack o'Lantern, cake, skulls, heads, bells, lanterns, corals, kelp, seagrass, sea pickles, Turtle Egg, scaffolding, bamboo, sweet berry bush, fungi and roots, Amethyst Cluster, Budding Amethyst, pointed dripstone and sulfur spikes, glow lichen, moss carpets, Dragon Egg, fluids, fire, Wheat, and similar.
- Push-only blocks (can be pushed but not pulled by a Sticky Piston): none beyond the destroyed list in this version's data apart from the rules above; Heavy Core is pushable in both directions.
- Slime Block and Honey Block are sticky: they drag adjacent blocks with them. A Slime Block and a Honey Block do not stick to each other. Sticky blocks pull their neighbours along in all directions that are not the push direction, and they can bring in other blocks that are themselves sticky, up to the same limit of 12.
- The extension line stops if it meets an immovable block or if more than 12 blocks would move.

## 5.10 Dispenser and Dropper

- Both have 9 slots and face any of six directions. They are powered by the same rule as pistons (power at the block, or at the block above it).
- Power triggers a scheduled action 4 ticks (0.2 s) later (the triggered duration constant is 4); the block's triggered state turns on at the signal and is held; it acts once per rising signal.
- On action a random non-empty slot is chosen. If all slots are empty, it clicks and does nothing (a different sound).
- Dropper: ejects one item from the chosen slot into the container in front of it if there is one (it transfers into hoppers, chests, and other containers), otherwise throws the item out as an item entity.
- Dispenser: uses the item's special behaviour if it has one, else it drops it like a dropper. Verified special behaviours: shoots Arrows, Tipped Arrows, Spectral Arrows, Eggs (all three kinds), Snowballs, Bottles o' Enchanting, Splash and Lingering Potions, Firework Rockets, Fire Charges, and Wind Charges as projectiles; places Armor Stands, Chests (placed as a chest in front or on a donkey and similar mounts), every boat and raft type including chest versions, all minecart types (Minecart, Chest, Furnace, TNT, Hopper, Command Block), Shulker Boxes (all colours) as blocks; places or picks up fluids with Water, Lava, and Powder Snow buckets and the creature buckets (Salmon, Cod, Pufferfish, Tropical Fish, Axolotl, Tadpole, Sulfur Cube), and fills empty Buckets from adjacent fluid; lights Fire, TNT, Campfires, Candles with Flint and Steel; applies Bone Meal to growable blocks; places Wither Skeleton Skulls and Carved Pumpkins as spawning patterns (inferred); wears armour onto an entity in front (inferred); shears Sheep and Beehives with Shears; fills Glass Bottles from Water or Honey Beehives; places and uses Glowstone on Respawn Anchors; brushes with Brush; applies Honeycomb to wax copper; and sets potions to water cauldron or splashes (inferred). Not every registered behaviour is listed; spawn eggs and a few others also have behaviours.
- Items with no special behaviour are simply dropped out in front with a small random velocity.

## 5.11 Hopper

- A Hopper has 5 slots and a facing direction (down or to a side). It has an enabled state: it is disabled while it receives a redstone signal and enabled otherwise.
- Cooldown: after each transfer it waits 8 ticks (0.4 s) before it can move again; so at most 2.5 transfers per second, one item per transfer.
- Each cycle it first tries to push one item from its own inventory into the container it faces (it will not insert if the target is full), then tries to take one item from the container directly above it, or, if there is none, to pick up item entities in the cell above (and the hopper's own cell). Blocks tagged as not blocking hoppers (Beehives and Bee Nests) let items pass.
- A Hopper Minecart behaves similarly (see vehicles).
- It reads out for comparators by fullness.

## 5.12 Rails and minecarts

### 5.12.1 Rail blocks

| Rail | Function |
|---|---|
| Rail | Curves and slopes; turns freely |
| Powered Rail | Boosts a minecart when powered; brakes (strongly slows) when unpowered; powered by signal or by another powered rail within 8 rails in a line (the program searches 8 rails in each direction through connected powered rails) |
| Detector Rail | Outputs 15 while a minecart is on it; rechecks every 20 ticks; comparator reading equals the cart's contents fullness if it holds a container, or its command value if it is a command cart |
| Activator Rail | Powered by signal like the powered rail; activates carts passing over it (ejects riders, primes TNT carts, enables hopper carts, triggers command and spawner carts) |

Rails are in the "washed away by fluids" set and flowing fluid destroys them.

### 5.12.2 Minecart movement

- Two movement models exist. In the newer model the cap is the maximum minecart speed rule (default 8 blocks per second, which is 0.4 blocks per tick; halved in water). In the older model the cap is 0.4 blocks per tick (0.2 in water).
- Slowdown each tick when on rails: occupied carts keep 0.997 of their speed; empty carts keep 0.975 (newer model) or 0.96 (older model).
- Gravity on carts is 0.04 per tick (0.005 in water); air drag 0.95; water slowdown 0.95.
- Carts push each other; riders are carried.

## 5.13 Other mechanisms and block-level effects

### 5.13.1 Sponge and Wet Sponge

- A Sponge that is placed or that gets a neighbour update touching water absorbs water: it searches outward breadth-first through water, kelp and seagrass up to 6 blocks away, removing at most 65 cells (the program counts 65, the maximum count constant is 64 plus the sponge's own use), turning the Sponge into a Wet Sponge. A Wet Sponge that is placed in the Nether dries into a Sponge, with a steam effect.

### 5.13.2 Ice and Frosted Ice

- Ice melts into water when broken without a silk-touch-type enchantment (those that prevent ice melting), if there is a block that blocks motion above the ice (the tag for melting when destroyed above), and by random ticks when sufficient light is nearby. Packed Ice and Blue Ice do not melt.
- Frosted Ice (created by Frost Walker boots) has ages 0 to 3; it updates every 20 to 40 ticks after the first update scheduled 60 to 120 ticks after placement; it ages when light level or neighbours allow, melting faster when fewer than 4 neighbouring Frosted Ice blocks exist; it melts to water when its age passes 3 or when fewer than 2 neighbours remain.

### 5.13.3 Powder Snow

- Entities that are not allowed to walk on it sink: movement multiplied by (0.9, 1.5, 0.9); they accumulate freeze (frozen ticks). Burning removes snow; fire entering the block clears the freeze. Falling into it with more than 4 blocks of fall or if the creature is the right kind is handled through fall-onto rules; Powder Snow in a Cauldron fills in steps.

### 5.13.4 Cauldrons and campfires

See block catalog; Campfire and Soul Campfire damage 1 and 2 respectively per contact.

### 5.13.5 Magma Block and Soul Sand

- Magma Block: 1 damage when walked on (unless sneaking), forms downward Bubble Columns, and is eternal fuel for fire.
- Soul Sand: speed factor 0.4, forms upward Bubble Columns, and supports Soul Fire; Soul Soil supports Soul Fire.

### 5.13.6 Nether Portal

- Fire can light a portal frame of Obsidian when the frame is valid and the dimension allows it; stationary entities randomly spawn pigs from portal blocks (random tick chance 1 in 2000). The portal wait time before teleport is given by world rules (80 ticks by default in survival; 0 for creative).

## 5.14 Unverified and inferred items

- The exact fluid-spread conditions for the "four sides" case in 5.2.3 step 3 are summarised from reading program flow, not exhaustively traced; treat the downward-first rule and the drop-seeking sideways rule as accurate, and the finer edge cases as unverified.
- Fluid height as one-ninth steps: the program computes a height per amount but the exact per-level values were not read; one-ninth is inferred.
- Whether the older or newer minecart movement model is the default depends on a world feature setting that was not confirmed.
- Lava damage immunity interval (10 ticks) is inferred from the general damage invulnerability rule, not read from the lava code.
- Dust signal decay of 1 per block, strong versus weak power distinctions for each source, and quasi-connectivity of pistons, droppers, and dispensers are inferred from standard structure and not fully traced.
- Trapped Chest output equals the viewer count: inferred; not read.
- The list of dispenser behaviours is partial: spawn eggs, armour, saddles, carved pumpkin placement, and tag-based registrations were not enumerated.
- Polished Blackstone Button hold time (20 ticks) is inferred from its stone type; the other button times were read directly.
- Sponge absorb count of 65 versus 64 is as read (maximum depth 6, and a search limit constant of 65 where the sponge cell counts as one).
- The Sulfur Cube explosion power and the TNT Minecart radius formula were not read.
- Potent Sulfur timing formulae (dormant and erupting periods in seconds) are inferred from the counter code; the launch strength constants were read but their use as velocity is inferred.
- Beds exploding, fall-damage multiplier of 0.5 on beds, the stalagmite 2.5 factor, and the Scaffolding 7-block stability are inferred from constants without full tracing.
- Which creature-fired explosions respect the mob griefing rule was not traced for each creature.
- Weighted Pressure Plate thresholds of 15 (Light) and 150 (Heavy) were read from block registration; their mapping to gold and iron type is as read, but the names "Light" and "Heavy" were matched by value.


# 6 Items, Tools, Weapons, Armor, Food, and Decorative Items

The game simulates 20 ticks per second, so one tick is 0.05 seconds. Every duration below is given in ticks first and seconds second. Where the figure was stated in seconds in the source, the tick figure is seconds multiplied by 20.

## 6.1 Item fundamentals

### 6.1.1 What an item is
An item stack is a count of one kind of item plus a set of optional properties (called components below). Every item kind has default properties; individual stacks may override some of them (for example a custom name, enchantments, or a dye color). Block items (the form a block takes in inventory) follow the same rules as other items.

### 6.1.2 Stack sizes
- Default maximum stack size: 64.
- Any item that has durability always has a maximum stack size of 1. The rules forbid an item from having both durability and a stack size above 1.
- Stack size 16: all standing signs and hanging signs of every wood and fungus type (Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, Poplar, Bamboo, Crimson, Warped), all banners, Buckets (empty), Snowballs, Eggs (including Blue Egg and Brown Egg), Cushions (all colors), Straw Bed, Ender Pearls, Written Books, Armor Stands, and Honey Bottles.
- Stack size 1 (by explicit setting): Saddle; all Minecarts (including command block minecart); all boats and rafts; all harnesses; filled buckets of water, lava, milk, powder snow, and every mob bucket; Bundles; Spyglass; Potions, Splash Potions, Lingering Potions; Writable Book; Enchanted Book; Totem of Undying; Knowledge Book; Debug Stick; all Music Discs; Goat Horns; all banner patterns; stews and soups (Mushroom Stew, Rabbit Stew, Beetroot Soup, Suspicious Stew); Crossbow; Cake; all Beds; all Shulker Boxes (empty and dyed);
- Items with durability (tools, weapons, armor, bow, crossbow, trident, mace, shield, shears, flint and steel, fishing rod, brush, elytra, carrot on a stick, warped fungus on a stick) stack to 1 automatically.

### 6.1.3 Rarity
Rarity only changes the color of an item's name in its tooltip; it has no gameplay effect. The four ranks are Common (white), Uncommon (yellow), Rare (aqua), and Epic (light purple). Items without a stated rank are Common.

- Uncommon: Chainmail armor pieces, Experience Bottle, Dragon Breath, Totem of Undying, Recovery Compass, most Music Discs (see 6.9), Disc Fragment, Nautilus Shell, Heart of the Sea, Echo Shard, Goat Horn, Netherite Upgrade template, many armor trim templates (see 6.7), all Pottery Sherds, Ominous Bottle, Piglin (Snout) and Creeper banner patterns, Player Head, Sniffer Egg, Conduit.
- Rare: Enchanted Golden Apple, Nether Star, Enchanted Book, Trident, Beacon, Skull and Thing banner patterns, Flow and Guster banner patterns, Music Discs Creator, Lava Chicken, Otherside, and Pigstep, several trim templates.
- Epic: Elytra, Mace, Dragon Egg, Heavy Core, Command Block (and Repeating and Chain), Structure Block, Jigsaw, Structure Void, Barrier, Light, Test Block, Test Instance Block, Knowledge Book, Debug Stick, Command Block Minecart, Silence trim template.

### 6.1.4 Enchantability
Several items carry an enchantability number used by the enchanting process (higher means better or more numerous enchantments on average). Tool and armor values come from the material (6.2 and 6.5). Fixed values: Bow 1, Crossbow 1, Trident 1, Fishing Rod 1, Book 1, Mace 15. The shield, elytra, shears, and flint and steel have no enchantability value (inferred: they appear only in data lists of items that accept certain enchantments, such as durability enchantments, and are not given a value in their definitions).

### 6.1.5 Fire resistance and other protections
- Items that are immune to fire damage while dropped: Netherite Ingot, Netherite Scrap, all Netherite tools, weapons, armor, horse armor, and nautilus armor, and the Netherite Spear.
- Nether Star is immune to explosion damage.
- Enchantment glint without enchantments: Enchanted Golden Apple, Experience Bottle, Written Book, Enchanted Book, Nether Star, End Crystal, Debug Stick.

### 6.1.6 Item cooldowns
Some items trigger a cooldown on the whole item kind after use: Ender Pearl 20 ticks (1.0 s), Chorus Fruit 20 ticks (1.0 s), Wind Charge 10 ticks (0.5 s). A shield disabled by an axe also goes on cooldown (see 6.4).

### 6.1.7 Crafting leftovers and conversions
- Water Bucket, Lava Bucket, and Milk Bucket leave an empty Bucket when used in crafting. Dragon Breath and Honey Bottle leave a Glass Bottle.
- When consumed, Mushroom Stew, Rabbit Stew, Beetroot Soup, and Suspicious Stew turn into a Bowl; Honey Bottle and Potions turn into a Glass Bottle; Milk Bucket turns into an empty Bucket.

### 6.1.8 Tooltip-relevant properties
Item tooltips show the name (colored by rarity), attribute modifiers such as attack damage and attack speed in the held slot, armor and toughness for armor, durability on request, enchantments, trim, banner pattern descriptions, music disc song title, the instrument of a Goat Horn, and the potion or stew effects. Attack damage and attack speed shown on a weapon include the player's base values (damage 1, speed 4) added to the item's modifiers.

### 6.1.9 Fuel, compost, and brewing roles
Many items carry a furnace fuel duration, compost chance, or brewing-fuel role. These belong to the smelting, farming, and brewing sections; the item families affected are wooden tools and weapons, boats, signs, bows, crossbows, fishing rods, sticks, bowls, coal, charcoal, blaze rods, lava buckets, and Blaze Powder (brewing fuel). Food items listed below that are compostable: Apple, Wheat, Bread, Cookie, Melon Slice, Dried Kelp, Baked Potato, Carrot, Potato, Beetroot, Pumpkin Pie, Sweet Berries, Glow Berries (the amount of compost layers varies by item and is defined elsewhere).

## 6.2 Tool materials and tiers

### 6.2.1 Material table
Seven materials exist for tools, swords, and spears. All values were read directly.

| Material | Durability | Mining speed | Attack damage bonus | Enchantability | Repair items |
|---|---|---|---|---|---|
| Wood | 59 | 2.0 | 0 | 15 | any Planks |
| Stone | 131 | 4.0 | +1 | 5 | Cobblestone, Blackstone, Cobbled Deepslate |
| Copper | 190 | 5.0 | +1 | 13 | Copper Ingot |
| Iron | 250 | 6.0 | +2 | 14 | Iron Ingot |
| Diamond | 1561 | 8.0 | +3 | 10 | Diamond |
| Gold | 32 | 12.0 | 0 | 22 | Gold Ingot |
| Netherite | 2031 | 9.0 | +4 | 15 | Netherite Ingot |

### 6.2.2 Harvest tiers
A tool has a "too weak" list of blocks for its material; mining one of those blocks with that tool yields no drops (the block still breaks, but not as a correct-tool harvest).
- Wood and Gold: too weak for the stone, iron, and diamond tiers (so they only correctly harvest blocks with no tier requirement).
- Stone and Copper: too weak for the iron and diamond tiers (copper is therefore equal to stone in harvest tier).
- Iron: too weak for the diamond tier only.
- Diamond and Netherite: nothing is too weak.

Blocks by tier requirement:
- Diamond tier needed: Obsidian, Crying Obsidian, Block of Netherite, Respawn Anchor, Ancient Debris.
- Iron tier needed: Block of Diamond, Diamond Ore (and Deepslate), Emerald Ore (and Deepslate), Block of Emerald, Block of Gold, Raw Gold Block, Gold Ore (and Deepslate), Redstone Ore (and Deepslate).
- Stone tier needed: Block of Iron, Raw Iron Block, Iron Ore (and Deepslate), Lapis Lazuli Block and Ore (and Deepslate), Raw Copper Block, Copper Ore (and Deepslate), Crafter, all copper blocks in every oxidation and waxed state (plain, cut, chiseled, bulbs, copper chests, lightning rods, and the related variants), and other copper family blocks.
- All other pickaxe-mineable blocks need no tier.

### 6.2.3 Mining speed rules
A tool has an ordered list of rules. The first matching rule decides the mining speed; if none matches the speed is 1.0.
- Pickaxe, Axe, Shovel, Hoe: blocks of their own category (see 6.2.4) are mined at the material's mining speed, and count as correct for drops (unless the harvest-tier rule above denies it). All other blocks are mined at speed 1.0.
- Each block break costs 1 durability for these tools, 2 for swords (see 6.3). Tools (not swords) can still break blocks in Creative mode; swords, the mace, and the trident cannot.

### 6.2.4 Block categories each tool is effective on
- Pickaxe: stone and rock types (Stone, Granite, Diorite, Andesite, Cobblestone and their polished, mossy, brick, and stair/slab/wall forms), all ores and mineral blocks (coal, iron, copper, gold, redstone, lapis, diamond, emerald, quartz, nether gold), obsidian, netherrack, basalt, end stone, bricks, sandstone, terracotta, concrete, prismarine, nether bricks, furnaces and similar machines, dispensers and droppers, hoppers, anvils, cauldrons, rails, lanterns, chains, bars, stone buttons and pressure plates, walls, shulker boxes, ice, copper and its variants, amethyst, deepslate family, tuff, calcite, dripstone and speleothems, spawners, iron doors and trapdoors, brewing stands, enchanting table, ender chests, and many more (449 entries and 13 sub-groups in this list).
- Axe: all logs, wood, planks, stems, hyphae, bamboo blocks, wood-based slabs, stairs, doors, trapdoors, fences, gates, buttons, pressure plates, signs and hanging signs, shelves, bookshelves and chiseled bookshelves, chests and trapped chests, barrels, crafting table, loom, cartography table, fletching table, smithing table, lectern, jukebox, note block, composter, ladders, campfires, beehives and bee nests, banners, melons, pumpkins and jack o'lanterns, mushroom blocks and stems, big dripleaf, chorus plant and flower, cocoa, vines, glow lichen, mangrove roots, bamboo mosaic family, daylight detector, creaking heart.
- Shovel: Clay, Dirt, Coarse Dirt, Podzol, Rooted Dirt, Farmland, Grass Block, Dirt Path, Mycelium, Gravel, Sand, Red Sand, Suspicious Sand and Gravel, Snow and Snow Block, Soul Sand, Soul Soil, Mud, Muddy Mangrove Roots, all Concrete Powder.
- Hoe: all leaves, Nether Wart Block, Warped Wart Block, Hay Bale, Dried Kelp Block, Target, Shroomlight, Sponge, Wet Sponge, Moss Block and Carpet, Pale Moss Block and Carpet, Sculk, Sculk Catalyst, Sculk Vein, Sculk Shrieker, Sculk Sensor and Calibrated Sculk Sensor, Straw Bed.
- Sword: see 6.3.1.
- Shears: see 6.2.6.

### 6.2.5 Tool-specific secondary actions
- Axe: strips logs and wood (and removes wax and oxidation from copper); defined by a block-transformation property.
- Hoe: tills dirt and grass to farmland and performs related conversions.
- Shovel: makes dirt paths and puts out campfires.
- Axes break shield-blocking (see 6.4).

### 6.2.6 Shears
Durability 238; stack 1; 1 durability per block. Mining speed: Cobweb 15 (counts as correct for drops); leaves 15; wool, wool carpets, wool slabs and stairs 5; Vines and Glow Lichen 2; all other blocks 1. Using shears on a growing-plant head (such as kelp, weeping vines, twisting vines, or cave vines head) that is not yet at maximum age instantly sets it to its maximum age and costs 1 durability. Shears also shear animals and armor on certain mounts (see mob sections).

### 6.2.7 Other tool-like items
| Item | Durability / use | Notes |
|---|---|---|
| Flint and Steel | 64 | ignites blocks and creepers |
| Fishing Rod | 64 | enchantability 1; fuel as wooden item |
| Brush | 64 | use duration 200 ticks (10 s); brushing animation cycle 10 ticks (0.5 s) |
| Carrot on a Stick | 25 | controls pigs |
| Warped Fungus on a Stick | 100 | controls striders |
| Spyglass | none | use duration up to 1200 ticks (60 s); zoom field of view multiplier 0.1 |
| Goat Horn | none | see 6.9 |
| Bundle | none | use duration 200 ticks (10 s) for throwing items out; first throw after 10 ticks, then one item every 2 ticks |
| Compass, Recovery Compass, Clock, Map, Name Tag, Lead, Saddle | none | utility items |

## 6.3 Swords, axes, spears, and other melee weapons

### 6.3.1 Attack basics for the player
- The player's own base attack damage is 1.0 and base attack speed is 4.0 attacks per second.
- Held-item attributes are added to those bases. Tool damage figures below are the added amounts; the in-hand total is the added amount plus 1.
- A weapon's cooldown (full recharge time) is 20 divided by total attack speed, in ticks. Example: speed 1.6 gives 12.5 ticks.
- A weapon at less than full recharge does reduced damage by the factor 0.2 plus 0.8 times the square of the charge fraction.
- A critical hit (full-strength attack while falling and other conditions) multiplies damage by 1.5.
- A sweep attack (a full-strength attack with no crit and no sprint knockback, while on the ground and moving slowly) damages nearby targets; the exact damage ratio depends on the sweeping enchantment and a player attribute.
- Damage to the weapon per attack: swords 1, axes, pickaxes, shovels, hoes 2, mace 1, trident 1, spears 1.
- Mining damage per block: swords 2, all other tools 1.

### 6.3.2 Sword (all materials)
Damage added: 3 plus material bonus; attack speed modifier -2.4 (total 1.6 attacks per second, cooldown 12.5 ticks).
| Material | Added damage | In-hand total | Durability |
|---|---|---|---|
| Wooden Sword | 3 | 4 | 59 |
| Stone Sword | 4 | 5 | 131 |
| Copper Sword | 4 | 5 | 190 |
| Iron Sword | 5 | 6 | 250 |
| Golden Sword | 3 | 4 | 32 |
| Diamond Sword | 6 | 7 | 1561 |
| Netherite Sword | 7 | 8 | 2031 |

Sword mining rules: Cobweb 15 (drops correctly); Bamboo and Bamboo Sapling are broken instantly; leaves, Vines, Glow Lichen, Pumpkin, Carved Pumpkin, Jack o'Lantern, Melon, Cocoa, Big Dripleaf and stem, Chorus Plant and Flower are mined at speed 1.5; every other block at 1.0. The sword cannot break blocks in Creative mode.

### 6.3.3 Axes
Axes are both tools and the strongest standard melee damage. Damage added = baseline plus material bonus; attack speed modifier varies by material. An axe hit on a blocking player's shield disables the shield for 5 seconds (see 6.4).
| Material | Baseline | Added damage | Attack speed (total) | Cooldown (ticks) |
|---|---|---|---|---|
| Wooden Axe | 6 | 6 | 0.8 | 25 |
| Stone Axe | 7 | 8 | 0.8 | 25 |
| Copper Axe | 7 | 8 | 0.8 | 25 |
| Iron Axe | 6 | 8 | 0.9 | 22.2 |
| Golden Axe | 6 | 6 | 1.0 | 20 |
| Diamond Axe | 5 | 8 | 1.0 | 20 |
| Netherite Axe | 5 | 9 | 1.0 | 20 |

### 6.3.4 Pickaxes, shovels, hoes
Pickaxe: added damage 1 plus bonus (Wood 1, Stone 2, Copper 2, Iron 3, Gold 1, Diamond 4, Netherite 5); attack speed modifier -2.8 (total 1.2, cooldown about 16.7 ticks).
Shovel: added damage 1.5 plus bonus (1.5, 2.5, 2.5, 3.5, 1.5, 4.5, 5.5); attack speed modifier -3.0 (total 1.0, cooldown 20 ticks).
Hoe: baseline plus bonus is always 0 for every material, so a hoe adds no damage. Attack speed modifiers by material: Wood -3.0 (total 1.0), Stone -2.0 (2.0), Copper -2.0 (2.0), Iron -1.0 (3.0), Gold -3.0 (1.0), Diamond 0 (4.0), Netherite 0 (4.0).
Durability of every tool equals the material durability.

### 6.3.5 Spears (new weapon family)
A Spear exists in seven materials: Wooden, Stone, Copper, Iron, Golden, Diamond, Netherite. Durability, repair material, and enchantability equal the material's. The Netherite Spear is fire resistant. Added attack damage equals the material bonus alone (Wood 0, Stone 1, Copper 1, Iron 2, Gold 0, Diamond 3, Netherite 4). The attack speed is set from an attack duration: total attack speed = 1 divided by duration. Spears use a stabbing swing animation, deal 1 durability per attack, and require full attack charge (minimum charge 1.0) to attack. While held in use the user can sprint at normal speed (a use-effect lets sprinting continue) and does not suffer the usual slowdown. Spears are not among the items that break Decorated Pots (see 6.10.2).

Reach: minimum reach 2.0 blocks, maximum reach 4.5 blocks (Creative: 2.0 to 6.5); the target hitbox is enlarged by 0.125 blocks; mob users use half of the minimum reach range.

Charge behaviour (holding use): after a delay the spear stabs anything in front along its reach; the same target cannot be hit again until 10 ticks have passed. Three effects each have their own conditions, checked on the time the item has been held (after the delay) and on the speeds along the user's look direction: dismounting a rider, knockback, and damage. Each condition has a time window (ticks) and minimum speeds (blocks per second): attacker speed for dismount and knockback, relative speed to the target for damage. For players the thresholds apply fully; for mobs they are multiplied by 0.2. Damage dealt by a charged stab = the user's base attack damage plus the floor of (relative speed multiplied by the material's damage multiplier).

| Spear | Attack duration (s) | Damage multiplier | Delay (s / ticks) | Dismount window (s) and min attacker speed | Knockback window (s) and min attacker speed | Damage window (s) and min relative speed |
|---|---|---|---|---|---|---|
| Wooden | 0.65 | 0.7 | 0.75 / 15 | 5.0, 14.0 | 10.0, 5.1 | 15.0, 4.6 |
| Stone | 0.75 | 0.82 | 0.7 / 14 | 4.5, 13.0 | 9.0, 5.1 | 13.75, 4.6 |
| Copper | 0.85 | 0.82 | 0.65 / 13 | 4.0, 12.0 | 8.25, 5.1 | 12.5, 4.6 |
| Iron | 0.95 | 0.95 | 0.6 / 12 | 2.5, 11.0 | 6.75, 5.1 | 11.25, 4.6 |
| Golden | 0.95 | 0.7 | 0.7 / 14 | 3.5, 13.0 | 8.5, 5.1 | 13.75, 4.6 |
| Diamond | 1.05 | 1.075 | 0.5 / 10 | 3.0, 10.0 | 6.5, 5.1 | 10.0, 4.6 |
| Netherite | 1.15 | 1.2 | 0.4 / 8 | 2.5, 9.0 | 5.5, 5.1 | 8.75, 4.6 |

Spear attack duration values mean a Wooden Spear has total attack speed about 1.54; Netherite about 0.87. Wooden spears use different sounds from the others.

### 6.3.6 Mace
Epic rarity; durability 500; repair with Breeze Rod; enchantability 15. Added attack damage 5 (in-hand total 6), attack speed modifier -3.4 (total 0.6, cooldown about 33 ticks). It cannot mine (no mining rules; mining costs 2 durability but cannot break in Creative).

Smash attack: triggers when the attacker has fallen more than 1.5 blocks and is not gliding with an elytra. Bonus damage by fall distance d:
- d up to 3: 4 per block fallen (4d).
- d above 3 and up to 8: 12 plus 2 for each block beyond 3.
- d above 8: 22 plus 1 for each block beyond 8.
- An enchantment that modifies fall-based damage adds extra per block of fall distance.
Effects on hit: the attacker's vertical motion is reset to 0.01 and the attacker takes no fall damage from that fall; fall distance is reset; a shock wave knocks back nearby living creatures within 3.5 blocks (excluding the attacker, the target, spectators, allies, tamed pets of the attacker, armor stand markers, and flying creative players). Knockback strength = (3.5 minus distance) times 0.7, doubled if the fall exceeded 5 blocks, scaled down by the victim's knockback resistance, with a vertical push of 0.7. A heavier sound plays when the fall exceeds 5 blocks and the target is on the ground. Damage is dealt as a special mace damage type.

### 6.3.7 Trident
Rare; durability 250; enchantability 1. Melee: added damage 8 (total 9), attack speed modifier -2.9 (total 1.1, cooldown about 18 ticks). Cannot break blocks in Creative. Use: hold use at least 10 ticks (0.5 s) then release to throw (maximum use time 72000 ticks). Thrown speed power 2.5; thrown damage 8. Throwing costs 1 durability and removes the trident from hand; a trident thrown by a player with infinite materials can be picked up only by that player. A trident whose next damage would destroy it cannot be used. Riptide enchantment: instead of being thrown, the trident launches the player forward by the riptide strength, starts a 20-tick spin attack that deals 8 damage, and requires standing in water or rain and not riding. On ground the player is lifted 1.2 blocks. The loyalty enchantment returns a thrown trident (return speed acceleration 0.05 per loyalty level). Tridents break Decorated Pots.

### 6.3.8 Other melee items
Shears, Flint and Steel, and fishing rods are not weapons. Tools of all kinds can be used as weapons with the damage listed above.

## 6.4 Shield

- Durability 336; repaired with any Planks; equips only into the off-hand and cannot be swapped by quick-equip; carries banner patterns and a banner base color, which changes its name by color.
- Use: raising a shield (hold use) starts blocking after a delay of 0.25 s (5 ticks).
- What it blocks: damage arriving from within 90 degrees of the facing direction (horizontal angle), reduced by 100 percent (base 0, factor 1). It blocks nothing arriving from behind or from damage types flagged as bypassing shields (the contents of that damage-type list are not enumerated here).
- Durability cost: when a block happens, the shield takes damage only if the blocked damage is at least 3; the durability lost equals floor(1 + damage). Damage below 3 costs no durability.
- Disabling: a weapon with a block-disabling property (axes: 5 s = 100 ticks; scale 1.0) put the shield on cooldown, stops the user from blocking and plays a break-like sound. Other melee weapons do not disable it.
- Blocking plays a block sound, with pitch between 0.8 and 1.2.
- Break sound is a dedicated shield break sound.

## 6.5 Armor

### 6.5.1 Slots
Five equipment slots matter for armor: Head, Chest, Legs, Feet, and Body (for animals). The player uses the first four, plus the Offhand for shields. Armor attributes apply only while worn in the matching slot.

### 6.5.2 Armor formula (damage reduction)
Total armor (maximum attribute value 30; effective maximum used in the formula 20) and toughness (maximum 20) reduce incoming damage as follows. Compute toughness divisor = 2 plus toughness divided by 4. Effective armor = total armor minus damage divided by the divisor, but not less than 20 percent of total armor and not more than 20. Damage is multiplied by 1 minus effective armor divided by 25. Magic-armor style protection (from enchantments) uses a separate cap of 20 points with the same divisor 25.

### 6.5.3 Material table
Armor durability for a piece = unit durability times material multiplier. Unit durability: Helmet 11, Chestplate 16, Leggings 15, Boots 13, Body (animal) 16.

| Material | Multiplier | Helmet / Chest / Legs / Boots defense | Total | Toughness | Knockback resistance | Enchantability | Repair item | Equip sound |
|---|---|---|---|---|---|---|---|---|
| Leather | 5 | 1 / 3 / 2 / 1 | 7 | 0 | 0 | 15 | Leather | leather |
| Copper | 11 | 2 / 4 / 3 / 1 | 10 | 0 | 0 | 8 | Copper Ingot | copper |
| Chainmail | 15 | 2 / 5 / 4 / 1 | 12 | 0 | 0 | 12 | Iron Ingot | chain |
| Iron | 15 | 2 / 6 / 5 / 2 | 15 | 0 | 0 | 9 | Iron Ingot | iron |
| Golden | 7 | 2 / 5 / 3 / 1 | 11 | 0 | 0 | 25 | Gold Ingot | gold |
| Diamond | 33 | 3 / 8 / 6 / 3 | 20 | 2 per piece (8 total) | 0 | 10 | Diamond | diamond |
| Turtle Shell | 25 | helmet only 2 | 2 | 0 | 0 | 9 | Turtle Scute | turtle |
| Netherite | 37 | 3 / 8 / 6 / 3 | 20 | 3 per piece (12 total) | 0.1 per piece (0.4 total) | 15 | Netherite Ingot | netherite |

### 6.5.4 Durability per piece
| Material | Helmet | Chestplate | Leggings | Boots |
|---|---|---|---|---|
| Leather | 55 | 80 | 75 | 65 |
| Copper | 121 | 176 | 165 | 143 |
| Chainmail | 165 | 240 | 225 | 195 |
| Iron | 165 | 240 | 225 | 195 |
| Golden | 77 | 112 | 105 | 91 |
| Diamond | 363 | 528 | 495 | 429 |
| Turtle Shell (helmet only) | 275 | none | none | none |
| Netherite | 407 | 592 | 555 | 481 |

Armor pieces other than leather and turtle exist as Helmet, Chestplate, Leggings, Boots in each material; Leather Armor can be dyed (undyed color is a mid brown-grey). Chainmail armor is Uncommon rarity. Netherite armor is fire resistant. Items named Golden Helmet, Golden Chestplate, Golden Leggings, and Golden Boots are the "gold armor" that makes piglins neutral.

### 6.5.5 Other worn items
- Elytra: Epic; durability 432; repair with Phantom Membrane; chest slot; grants gliding; does not take damage from being hurt (only from flight); also can be enchanted for durability.
- Skulls and heads (Skeleton Skull, Wither Skeleton Skull, Player Head, Zombie Head, Creeper Head, Dragon Head, Piglin Head): wearable in the head slot.
- Carved Pumpkin: wearable; blocks vision.
- Saddle: equips on mounts (not on the player).
- Harnesses (16 colors, stack 1) and Carpets: body equipment for specific mounts (Happy Ghast and llamas respectively). A Trader Llama has its own decoration look.

### 6.5.6 Animal armor
- Wolf Armor: durability 64 (4 times unit 16), body defense 11, repaired with Armadillo Scute; equips only on Wolves; does take damage when the wolf is hurt.
- Horse Armor (Leather, Copper, Iron, Golden, Diamond, Netherite; no Chainmail): body defense Leather 3, Copper 4, Iron 5, Golden 7, Diamond 11, Netherite 19; toughness and knockback resistance follow the material (Diamond 2, Netherite 3 and 0.1); equips only on horse-like mounts that can wear horse armor; does not take damage from being hurt; can be removed with shears (toolbox shearing).
- Nautilus Armor (Iron, Golden, Diamond, Netherite, Copper): same body defense and toughness as the horse versions; equips when used on a Nautilus (equip on interaction); not damaged by being hurt; can be sheared off.

## 6.6 Bows, crossbows, and projectiles

### 6.6.1 Bow
Durability 384; enchantability 1; fuel as small wooden item. Requires at least one arrow in the inventory (or Creative). Holding use draws the bow (maximum use time 72000 ticks). Power as a function of time held t ticks: let p = t / 20; power = (p squared + 2p) / 3, capped at 1.0. Release fails if power is below 0.1 (so t below about 1.6 ticks). Arrow launch speed = power times 3.0 blocks per tick. Draw reaches full power at 20 ticks (1.0 s). At full power the arrow is a critical arrow. Example power values: 5 ticks 0.33, 10 ticks 0.67, 15 ticks 0.86, 20 ticks 1.0. Each shot uses 1 bow durability and consumes one arrow (infinity-style enchantments change ammo use). Aim uncertainty is 1.0. Mobs target within a default projectile range of 15 blocks.

### 6.6.2 Arrows
All arrows (Arrow, Tipped Arrow, Spectral Arrow) share the arrow tag. Base arrow damage 2.0; damage on hit = ceiling of (speed in blocks per tick times base damage), so a full bow shot (speed 3.0) deals 6. Arrows disappear after 1200 ticks (60 s) in the world. Spectral Arrow applies Glowing for 200 ticks (10 s). Tipped Arrow effect durations are scaled by 0.125 compared with the potion. Enchantments can raise damage, pierce level, and set fire.

### 6.6.3 Crossbow
Durability 465; stack 1; enchantability 1. Charge time 1.25 s = 25 ticks (reduced by quick charge). Charging sounds play at 20 percent, 50 percent, and 100 percent of the charge. Once charged, use again to fire; a charged crossbow stays loaded when unequipped. May be loaded with arrows (inventory) or a Firework Rocket held in the other hand. Arrow shot power 3.15; rocket shot power 1.6; mob arrow power 1.6. Each fired arrow costs 1 durability; a rocket costs 3. Multiple projectiles (multishot) are spread symmetrically around the aim by an angle set by the enchantment. Default mob projectile range 8 blocks. A full-power player arrow from a crossbow counts as critical.

### 6.6.4 Other projectile items
Snowball and Egg stack to 16; Ender Pearl stacks to 16 with 1 s cooldown; Wind Charge 0.5 s cooldown; Fire Charge; Trident (6.3.7); Experience Bottle; Splash and Lingering Potions (lingering potion effect scale 0.25).

## 6.7 Armor trims

### 6.7.1 What it is
Trims are cosmetic overlays on armor created in the smithing table from an armor piece, a trim template, and a trim material. Trims have no stat effects.
Trimmable armor: all helmets, chestplates, leggings, and boots in all materials listed in 6.5 (head, chest, legs, and feet armor tags).

### 6.7.2 Trim materials (11)
Each material supplies a color palette. Item that supplies the material, with tooltip color:
Amethyst (Amethyst Shard, purple 9A5CC6), Copper (Copper Ingot, B4684D), Diamond (Diamond, 6EECD2), Emerald (Emerald, 11A036), Gold (Gold Ingot, DEB12D), Iron (Iron Ingot, ECECEC), Lapis (Lapis Lazuli, 416E97), Netherite (Netherite Ingot, 625859), Quartz (Quartz, E3D4C4), Redstone (Redstone dust, 971607), Resin (Resin Brick, FC7812).

### 6.7.3 Trim patterns (18) and their smithing templates
Every pattern has an associated Smithing Template item. None of the patterns is a decal. Rarity of each template:
- Uncommon: Sentry, Dune, Coast, Wild, Tide, Snout, Rib, Wayfinder, Shaper, Raiser, Host, Flow, Bolt.
- Rare: Ward, Eye, Vex, Spire.
- Epic: Silence.
Also in the same family: the Netherite Upgrade Smithing Template (Uncommon), used to upgrade diamond equipment to Netherite.
When the armor piece is made of the same material as the trim material, a different palette variant is used so the trim stays visible (inferred).

## 6.8 Food and drink

### 6.8.1 Hunger system basics
- Food level maximum 20, starting 20. Saturation starts at 5 and can never exceed the current food level. Exhaustion accumulates; when it passes 4.0 it is reduced by 4.0 and saturation drops by 1 (if saturation is 0, food drops by 1, except in Peaceful).
- Eating item with nutrition n and saturation modifier m restores n food points and n times m times 2 saturation points.
- Natural regeneration (when the rule is on): at food 20 with saturation above zero, every 10 ticks (0.5 s) the player heals min(saturation, 6) divided by 6 health and gains the same value in exhaustion; at food 18 or more (below the saturated state), 1 health every 80 ticks (4 s) with 6 exhaustion; at food 0, 1 damage every 80 ticks (starvation) while health is above 10 (Easy), above 1 (Normal), or always (Hard).
- Food level of 6 or below stops sprinting.
- Exhaustion sources: jump 0.05, sprint jump 0.2, sprint 0.1 per meter, swim 0.01 per meter, attack 0.1, mining a block 0.005, regeneration 6.0 per heal; walking and crouching 0.

### 6.8.2 Eating and drinking
Default eating or drinking time is 1.6 s (32 ticks). Eating items use the eat animation; drinkables use the drink animation. Particles and sounds start after 21.875 percent of the duration and repeat every 4 ticks. A player can start eating only if food is below 20, unless the item is marked "always edible". The item is used up (one unit) when finished; a burp sound plays. Exceptions: Dried Kelp 0.8 s (16 ticks); Honey Bottle 2.0 s (40 ticks); everything else 1.6 s.

### 6.8.3 Food table
Saturation restored = nutrition times modifier times 2. "Always" means it can be eaten even at full food.
| Food | Nutrition | Saturation modifier | Saturation restored | Notes |
|---|---|---|---|---|
| Apple | 4 | 0.3 | 2.4 | |
| Baked Potato | 5 | 0.6 | 6.0 | |
| Beef (raw) | 3 | 0.3 | 1.8 | |
| Cooked Beef | 8 | 0.8 | 12.8 | |
| Beetroot | 1 | 0.6 | 1.2 | |
| Beetroot Soup | 6 | 0.6 | 7.2 | returns Bowl |
| Bread | 5 | 0.6 | 6.0 | |
| Carrot | 3 | 0.6 | 3.6 | |
| Chicken (raw) | 2 | 0.3 | 1.2 | 30 percent chance of Hunger for 600 ticks (30 s) |
| Cooked Chicken | 6 | 0.6 | 7.2 | |
| Chorus Fruit | 4 | 0.3 | 2.4 | Always; random teleport; 1 s cooldown |
| Cod (raw) | 2 | 0.1 | 0.4 | |
| Cooked Cod | 5 | 0.6 | 6.0 | |
| Cookie | 2 | 0.1 | 0.4 | |
| Dried Kelp | 1 | 0.3 | 0.6 | 0.8 s eat |
| Enchanted Golden Apple | 4 | 1.2 | 9.6 | Always; Rare; effects below |
| Golden Apple | 4 | 1.2 | 9.6 | Always; effects below |
| Golden Carrot | 6 | 1.2 | 14.4 | |
| Honey Bottle | 6 | 0.1 | 1.2 | Always; 2.0 s; removes Poison; stack 16; returns Glass Bottle |
| Melon Slice | 2 | 0.3 | 1.2 | |
| Mushroom Stew | 6 | 0.6 | 7.2 | returns Bowl; stack 1 |
| Mutton (raw) | 2 | 0.3 | 1.2 | |
| Cooked Mutton | 6 | 0.8 | 9.6 | |
| Poisonous Potato | 2 | 0.3 | 1.2 | 60 percent chance of Poison for 100 ticks (5 s) |
| Porkchop (raw) | 3 | 0.3 | 1.8 | |
| Cooked Porkchop | 8 | 0.8 | 12.8 | |
| Potato | 1 | 0.3 | 0.6 | |
| Pufferfish | 1 | 0.1 | 0.2 | effects below |
| Pumpkin Pie | 8 | 0.3 | 4.8 | |
| Rabbit (raw) | 3 | 0.3 | 1.8 | |
| Cooked Rabbit | 5 | 0.6 | 6.0 | |
| Rabbit Stew | 10 | 0.6 | 12.0 | returns Bowl; stack 1 |
| Rotten Flesh | 4 | 0.1 | 0.8 | 80 percent chance of Hunger for 600 ticks (30 s) |
| Salmon (raw) | 2 | 0.1 | 0.4 | |
| Cooked Salmon | 6 | 0.8 | 9.6 | |
| Spider Eye | 2 | 0.8 | 3.2 | Poison 100 ticks (5 s), guaranteed |
| Suspicious Stew | 6 | 0.6 | 7.2 | Always; stack 1; effect list stored on the stew (set by the flower used) |
| Sweet Berries | 2 | 0.1 | 0.4 | |
| Glow Berries | 2 | 0.1 | 0.4 | |
| Tropical Fish | 1 | 0.1 | 0.2 | |

### 6.8.4 Special food effects (exact numbers)
- Golden Apple: Regeneration II for 100 ticks (5 s) and Absorption I for 2400 ticks (2 min).
- Enchanted Golden Apple: Regeneration II for 400 ticks (20 s), Resistance I for 6000 ticks (5 min), Fire Resistance I for 6000 ticks (5 min), Absorption IV for 2400 ticks (2 min).
- Pufferfish: Poison II for 1200 ticks (60 s), Hunger III for 300 ticks (15 s), Nausea I for 300 ticks (15 s).
- Rotten Flesh: Hunger I 600 ticks, 80 percent chance. Chicken: Hunger I 600 ticks, 30 percent chance. Poisonous Potato: Poison I 100 ticks, 60 percent chance. Spider Eye: Poison I 100 ticks, always.
- Milk Bucket (drink 1.6 s): removes all status effects; returns an empty Bucket.
- Honey Bottle: removes Poison only.
- Chorus Fruit: teleports the eater randomly nearby.
- Ominous Bottle: drink 1.6 s; grants a raid or trial omen of the stored level (see omen sections); Uncommon.
- Potion: drink 1.6 s (stack 1); returns a Glass Bottle.
- Totem of Undying (not eaten): when the holder would die, it is consumed, health is restored, all effects are cleared, and Regeneration II for 900 ticks (45 s), Absorption II for 100 ticks (5 s), Fire Resistance I for 800 ticks (40 s) are applied.

### 6.8.5 Villager food values
Items villagers can share or farm with a stated value: Bread 4, Carrot 1, Potato 1, Beetroot 1 (used for trading and breeding).

## 6.9 Music discs, instruments

### 6.9.1 Music discs
All discs stack to 1. Playing one in a jukebox gives a redstone comparator signal as listed. Length in seconds; multiply by 20 for ticks. Rarity: Rare for Creator, Lava Chicken, Otherside, Pigstep; Uncommon for all others.

| Song (as shown on the disc) | Length (s) | Comparator output |
|---|---|---|
| C418 - 13 | 178 | 1 |
| C418 - cat | 185 | 2 |
| C418 - blocks | 345 | 3 |
| C418 - chirp | 185 | 4 |
| C418 - far | 174 | 5 |
| C418 - mall | 197 | 6 |
| C418 - mellohi | 96 | 7 |
| C418 - stal | 150 | 8 |
| fingerspit - Bounce | 234 | 8 |
| C418 - strad | 188 | 9 |
| Hyper Potions - Lava Chicken | 134 | 9 |
| C418 - ward | 251 | 10 |
| Amos Roddy - Tears | 175 | 10 |
| C418 - 11 | 71 | 11 |
| Lena Raine - Creator (Music Box) | 73 | 11 |
| C418 - wait | 238 | 12 |
| Lena Raine - Creator | 176 | 12 |
| Lena Raine - Pigstep | 149 | 13 |
| Aaron Cherof - Precipice | 299 | 13 |
| Lena Raine - otherside | 195 | 14 |
| Aaron Cherof - Relic | 218 | 14 |
| Samuel Åberg - 5 | 178 | 15 |

Twelve of these discs (13, cat, blocks, chirp, far, mall, mellohi, stal, strad, ward, 11, wait) are the set that a creeper may drop when killed by a skeleton. Disc 5 is assembled from Disc Fragments (Uncommon item).

### 6.9.2 Goat horn instruments
A Goat Horn plays one of eight tunes. Each lasts 7 seconds (140 ticks), is audible to 256 blocks, and is sounded by holding use (toot horn animation). The default horn item shows Ponder. Regular goat horns: Ponder, Sing, Seek, Feel. Screaming goat horns: Admire, Call, Yearn, Dream. Rarity Uncommon, stack 1.

## 6.10 Banners, pottery, paintings

### 6.10.1 Banners
Banners exist in 16 dye colors, stack to 16, and carry a list of pattern layers. A loom allows at most 6 layers on a banner. Patterns (display names) and whether an extra item is needed in the loom:
No item needed (32 patterns): Base Dexter Canton, Base Sinister Canton, Chief Dexter Canton, Chief Sinister Canton, Base, Chief, Pale Dexter, Pale Sinister, Pale, Fess, Bend, Bend Sinister, Paly, Saltire, Cross, Chevron, Inverted Chevron, Base Indented, Chief Indented, Per Bend Sinister, Per Bend Sinister Inverted, Per Bend Inverted, Per Bend, Roundel, Lozenge, Per Pale, Per Fess, Per Pale Inverted, Per Fess Inverted, Bordure, Gradient, Base Gradient.
Item required (10 patterns), each from a one-stack banner pattern item:
| Pattern | Pattern item rarity |
|---|---|
| Flower Charge | Common |
| Creeper Charge | Uncommon |
| Skull Charge | Rare |
| Thing | Rare |
| Globe | Common |
| Snout | Uncommon |
| Flow | Rare |
| Guster | Rare |
| Field Masoned | Common |
| Bordure Indented | Common |
Plus the starting field pattern (plain colored field). The shield also takes patterns.

### 6.10.2 Pottery sherds and decorated pots
23 pottery sherds exist (Uncommon, one per pattern): Angler, Archer, Arms Up, Blade, Brewer, Burn, Danger, Explorer, Flow, Friend, Guster, Heart, Heartbreak, Howl, Miner, Mourner, Plenty, Prize, Scrape, Sheaf, Shelter, Skull, Snort. A Decorated Pot is assembled from up to four faces, each either a Brick or a sherd; a face with a sherd shows that pattern. Breaking a pot with a sword, axe, pickaxe, shovel, hoe, trident, or mace cracks it so that it drops its component sherds and bricks; breaking it any other way drops the pot itself with its decorations (inferred from the drop rule). Spears are not in this list. The pot's contents, item storage, and insertion rules belong to block sections.

### 6.10.3 Paintings
The Painting item hangs a random variant that fits the wall space from 47 placeable variants (51 variants total; the extra four are Earth, Fire, Water, Wind, which are not placeable by normal means). Sizes are width by height in blocks.
- 1 x 1 (8): Albanian, de_aztec (two variants), Target Successfully Bombed, Kebab med tre pepperoni, Meditative, Paradisträd, Wasteland.
- 1 x 2 (3): Graham, Prairie Ride, Wanderer.
- 2 x 1 (5): Bonjour Monsieur Courbet, Creebet, The Pool, Seaside, sunset_dense.
- 2 x 2 (12): Baroque, Bust, Earth (not placeable), Fire (not placeable), Humble, Match, Skull and Roses, The Stage Is Set, The void, Water (not placeable), Wind (not placeable), Wither.
- 3 x 3 (9): Bouquet, Cavebird, Cotán, Dennis, Endboss, Fern, Owlemons, Sunflowers, Tides.
- 3 x 4 (2): Backyard, Pond.
- 4 x 2 (5): Changing, Fighters, Finding, Lowmist, Passage.
- 4 x 3 (2): Kong, Mortal Coil.
- 4 x 4 (5): Skull On Fire, Orb, Pigscene, Pointer, Unpacked.
Item frames and glow item frames are also hanging decoration items.

## 6.11 Other item families and their roles
- Dyes, Cushions (16 colors, stack 16), Beds (stack 1), Straw Bed (stack 16), Spawn Eggs (one per mob), Maps (empty map, filled map, and the located maps for each structure type: Ocean Monument, Woodland Mansion, Buried Trial Chambers, Jungle Pyramid, Swamp Hut, five Village types (Desert, Plains, Savanna, Snowy, Taiga), Buried Treasure, Buried Ancient City, Buried Mineshaft, Desert Pyramid, Abandoned Camp, Warm Ocean Ruins), Knowledge Book, Debug Stick, Written/Writable Book, Enchanted Book, Potions, Smithing Templates, Fireworks, Boats and Chest Boats for every wood type including Poplar plus Bamboo Rafts.
- Buckets: Water, Lava, Milk, Powder Snow, and mob buckets for Pufferfish, Salmon, Cod, Tropical Fish, Axolotl, Sulfur Cube, Tadpole.

## Unverified
- Exact starting-player data for sweep attack damage ratio and critical hit conditions beyond the 1.5 multiplier were not fully read.
- Exact crit-arrow bonus damage and the per-enchantment effects on arrows were not read here.
- Banner pattern items' recipes and exact loom rules (dye requirement) belong to crafting sections; not read here.
- Smithing template and armor trim palette selection when the material matches the armor was inferred.
- Which damage types bypass a shield was not enumerated; only the existence of the list was confirmed.
- Whether fish buckets act as food and the exact suspicious stew effect per flower were not read.
- Turtle Shell helmet water-breathing effect and exact conditions were not read.
- Axe stripping, hoe tilling, and shovel pathing behaviours were stated from item properties; exact block lists were not enumerated.
- Pickaxe-mineable list is summarized by category rather than listed in full (449 entries).


# 7 Crafting, Processing, Enchanting, Trading, and Villagers

This section covers every way the game turns items into other items or into services: the crafting grid, the stonecutter, furnace-style cooking, the smithing table, the brewing stand, the anvil, the grindstone, the enchanting table, the recipe book and recipe unlocking, and trading with villagers and the wandering trader. Enchantment and potion effect definitions themselves live in other sections; only their crafting, brewing, pricing and cost side appears here.

## 7.1 Conventions

- The game runs at 20 ticks per second. One minute is 1,200 ticks and one game day is 24,000 ticks (20 minutes). All time values below are given as ticks first, with seconds in parentheses.
- "Emerald" is the trade currency. Stack sizes matter for trade prices (a price can never exceed one full stack).
- Item groups ("any plank", "any dye", "any log") are written in plain words. Where a recipe accepts a group, any member works.
- Colour sets have 16 members: White, Orange, Magenta, Light Blue, Yellow, Lime, Pink, Gray, Light Gray, Cyan, Purple, Blue, Brown, Green, Red, Black.
- Wood sets are: Oak, Spruce, Birch, Jungle, Acacia, Cherry, Dark Oak, Pale Oak, Mangrove, Poplar, and Bamboo (the bamboo set uses blocks of bamboo and "rafts" instead of logs and boats), plus the two Nether stem woods, Crimson and Warped, which follow the same recipes using stems and hyphae.

## 7.2 Crafting

### 7.2.1 Grids and matching rules

- Two crafting grids exist: a 2x2 grid in the player inventory and a 3x3 grid in the Crafting Table. The Crafter block (an automatic crafter) uses the 3x3 rules.
- Recipe count in the data: 827 shaped, 375 shapeless, 33 transmuting, 16 banner duplication, 6 dyeing (leather armor and wolf armor), 1 imbuing, and about a dozen special recipes (shield decoration, repair, map extension, book cloning, decorated pot, three firework recipes). Another 351 stonecutting, 107 cooking recipes (73 smelting, 25 blasting, 9 smoking, 9 campfire), 18 armor trim and 12 netherite upgrade smithing recipes, and 279 brewing recipes use other stations.
- Shaped recipes carry a small grid of letters (at most 3 by 3). The pattern is trimmed to its bounding box, so it may be placed anywhere inside the grid as long as the relative layout is exact and every other cell is empty. A pattern that is not left-right symmetric may also be placed mirrored. Each letter stands for one item, a list of items, or a group.
- Shapeless recipes need exactly the listed multiset of ingredients in any cells; no extra items may be present.
- Every ingredient is consumed once per craft. Crafting-grid recipes have an output count (for example 4 planks); shift-clicking repeats the craft while ingredients last.
- Recipes belong to recipe-book categories for display. Crafting categories are Building, Redstone, Equipment, and Miscellaneous; cooking categories are Food, Blocks, and Miscellaneous. Recipes with a shared group name (for example all plank recipes) are shown together.
- When a rule in the game is "Require recipe for crafting" (a world rule), a player may only craft recipes they have unlocked; otherwise any recipe can be crafted from the grid whether or not it is unlocked.

### 7.2.2 Material tools and armor

Tool and armor shapes are identical across materials. Shapes (X = material, S = Stick):

- Pickaxe: XXX over empty, S, empty over empty, S (material across the top row, two sticks down the middle column).
- Axe: XX over XS over empty, S (may be mirrored).
- Hoe: XX over empty, S over empty, S (may be mirrored).
- Shovel: X over S over S.
- Sword: X over X over S.
- Spear: a diagonal; material at the top right, a stick in the centre, a stick at the bottom left.
- Helmet: XXX over X, empty, X. Chestplate: X, empty, X over XXX over XXX. Leggings: XXX over X, empty, X over X, empty, X. Boots: X, empty, X over X, empty, X.

Material groups: wooden tools use any plank; stone tools use Cobblestone, Blackstone, or Cobbled Deepslate; copper tools use Copper Ingot; iron tools use Iron Ingot; golden tools use Gold Ingot; diamond tools use Diamond. Armor uses Leather, Copper Ingot, Iron Ingot, Gold Ingot, or Diamond. There is no crafted chainmail armor and no crafted netherite gear (netherite comes from smithing, 7.5). Other armor-like crafts: Turtle Shell helmet (five Turtle Scutes in a helmet shape), Wolf Armor (armadillo scutes, X, empty, empty over XXX over X, empty, X), Leather Horse Armor (leather in a horse-armor shape, X, empty, X over XXX over X, empty, X). The Shield is six planks plus one Iron Ingot (W, Iron, W over WWW over empty, W). Other equipment: Bow (3 sticks and 3 string), Crossbow (sticks, iron ingot, tripwire hook, string), Fishing Rod (3 sticks, 2 string), Carrot on a Stick, Warped Fungus on a Stick, Flint and Steel (iron ingot and flint, shapeless), Shears (2 iron ingots), Spyglass (amethyst shard over 2 copper ingots), Brush (feather, copper ingot, stick), Compass (4 iron ingots around redstone), Recovery Compass (compass among 8 echo shards), Clock (4 gold ingots around redstone), Mace (heavy core over breeze rod), Spectral Arrow (arrow among 4 glowstone dust, yields 2), Arrow (flint over stick over feather, yields 4), Bundle (string over leather), Saddle (leather and iron), Lead (string, yields 2), Name Tag (paper plus any metal nugget).

### 7.2.3 Building, redstone, and other common recipes

Wood family (per wood set):

- Planks: 1 log (or stem) gives 4 planks; 1 block of bamboo gives 2 bamboo planks. Wood or hyphae block: 4 logs in a square give 3. Stripped variants likewise.
- Sticks: 2 planks vertically give 4; 2 bamboo give 1.
- Crafting Table: 4 planks in a square. Chest: 8 planks in a ring. Barrel: 6 planks and 2 wooden slabs. Bowl: 3 planks in a V, yields 4. Bookshelf: 6 planks and 3 books. Chiseled Bookshelf: 6 planks and 3 wooden slabs. Lectern: 3 wooden slabs over a bookshelf over a wooden slab. Composter: 7 wooden slabs. Jukebox: 8 planks and a diamond. Note Block: 8 planks and redstone. Loom: 2 string over 2 planks. Cartography Table: 2 paper over 4 planks. Fletching Table: 2 flint over 4 planks. Smithing Table: 2 iron ingots over 4 planks. Grindstone: 2 sticks and a stone slab over 2 planks. Stonecutter: iron ingot over 3 stone. Smoker: furnace among 4 logs. Furnace: 8 Cobblestone, Blackstone, or Cobbled Deepslate in a ring. Blast Furnace: furnace, 5 smooth stone, 3 iron ingots. Campfire and Soul Campfire: 3 sticks, any coal or any log plus the centre (coal for the Campfire, Soul Sand or Soul Soil for the soul version), 3 logs.
- Slab: 3 planks across, yields 6. Stairs: 6 planks in a stair shape, yields 4. Fence: 4 planks and 2 sticks, yields 3. Fence Gate: 2 planks and 4 sticks, yields 1. Door: 6 planks in a 2x3 block, yields 3. Trapdoor: 6 planks, yields 2. Pressure plate: 2 planks. Button: 1 plank. Sign: 6 planks and a stick, yields 3. Hanging Sign: 6 stripped logs and 2 chains, yields 6. Shelf: 6 stripped logs in two rows, yields 6. Boat: 5 planks in a U; Chest Boat: chest plus boat (shapeless). Bamboo set also has Bamboo Mosaic (2 bamboo slabs stacked), mosaic slab (6) and stairs (4), Raft and Chest Raft. Scaffolding: 6 bamboo and 1 string, yields 6.
- Beds: 3 wool over 3 planks (one per colour); Banner: 6 wool and a stick. Carpet: 2 wool, yields 3. Wool slabs (3 wool, yields 6) and wool stairs (6 wool, yields 4), Cushions (3 wool slabs in a row) and Harnesses (3 leather over glass, wool, glass... precisely: 3 leather over glass, wool, glass) exist per colour. Dye recolouring: one dye plus one item of any colour of wool, carpet, bed, wool slab, wool stairs, cushion, or harness gives that item in the dye's colour. White Wool can also be made from 4 string.
- Stained Glass: 8 glass around a dye, yields 8. Glass Pane: 6 glass, yields 16. Stained Glass Pane: 6 stained glass, yields 16, or 8 glass panes around a dye, yields 8. Terracotta of colour: 8 terracotta around a dye, yields 8. Concrete Powder: 1 dye, 4 sand, 4 gravel, yields 8. Candles: Candle (string over honeycomb) plus a dye. Glass Bottle: 3 glass in a V, yields 3.

Stone and mineral family:

- Every block with slab, stairs, and wall forms uses the same shapes: Slab 3 across yields 6; Stairs yields 4; Wall 6 in a 3x2 block yields 6. Covered blocks: Cobblestone, Mossy Cobblestone, Stone Bricks, Mossy Stone Bricks, Bricks, Mud Bricks, Sandstone, Red Sandstone, Granite, Diorite, Andesite, Cobbled Deepslate, Deepslate Bricks, Deepslate Tiles, Polished Deepslate, Blackstone, Polished Blackstone, Polished Blackstone Bricks, Nether Bricks, Red Nether Bricks, End Stone Bricks, Prismarine, Prismarine Bricks (no wall), Dark Prismarine (no wall), Tuff, Polished Tuff, Tuff Bricks, Resin Bricks, Cinnabar, Polished Cinnabar, Cinnabar Bricks, Sulfur, Polished Sulfur, Sulfur Bricks, and all 16 concrete colours (slab and stairs only). Cut Copper and its three weathering stages have slab and stairs. Quartz, Smooth Quartz, Smooth Sandstone, Smooth Red Sandstone, Purpur, and Smooth Stone have slab (and stairs, except smooth stone). Nether Brick Fence: 4 nether bricks and 2 nether brick items, yields 6.
- Polished stone: 4 of the base stone in a square gives 4 polished blocks (Andesite, Diorite, Granite, Basalt, Blackstone, Deepslate from Cobbled Deepslate, Tuff, Cinnabar, Sulfur). Bricks and tiles: 4 of the polished block gives 4 bricks (Stone Bricks from Stone, Deepslate Bricks, Deepslate Tiles from Bricks, Tuff Bricks, Polished Blackstone Bricks, Cinnabar Bricks, Sulfur Bricks, End Stone Bricks, Mud Bricks from Packed Mud). Chiseled blocks: 2 slabs of the base stacked vertically give 1 chiseled block (Stone Bricks, Deepslate, Nether Bricks, Polished Blackstone, Quartz, Sandstone, Red Sandstone, Resin Bricks, Tuff, Tuff Bricks, Sulfur, Cinnabar, Copper). Cut Sandstone and Cut Red Sandstone: 4 sandstone give 4. Cut Copper: 4 copper blocks give 4. Quartz Block: 4 quartz; Quartz Pillar: 2 quartz blocks vertically yields 2; Quartz Bricks: 4 quartz blocks yields 4. Purpur Block: 4 popped chorus fruit yields 4. Prismarine: 4 shards; Prismarine Bricks: 9 shards; Dark Prismarine: 8 shards around a black dye; Sea Lantern: 4 shards and 5 crystals. Clay: 4 clay balls. Bricks: 4 brick items. Nether Bricks: 4 nether brick items; Red Nether Bricks: 2 nether bricks and 2 nether warts diagonally. Mud: Packed Mud is mud plus wheat. Sandstone: 4 sand; Red Sandstone: 4 red sand.
- Mixed stones: Andesite is Diorite plus Cobblestone (yields 2); Diorite is 2 cobblestone and 2 quartz diagonally (yields 2); Granite is Diorite plus Quartz. Mossy blocks: base plus Vine or Moss Block. Coarse Dirt: 2 dirt and 2 gravel diagonally, yields 4. Dripstone Block: 4 pointed dripstone.
- Storage blocks: 9 ingots, gems, nuggets, dusts, or raw metals in a 3x3 become the block (Iron, Gold, Copper, Diamond, Emerald, Lapis, Redstone, Netherite blocks; Coal Block; Raw Iron, Raw Gold, Raw Copper blocks; Resin Block from 9 clumps; Slime Block from 9 slime balls; Bone Block from 9 bone meal; Hay Block, Dried Kelp Block, Nether Wart Block, Melon, Packed Ice, Blue Ice, Prismarine Bricks, Bamboo Block, Potent Sulfur from 9 sulfur, shapeless in several cases). Each reverses into 9 of the item. Nuggets: 1 ingot gives 9 nuggets; 9 nuggets give an ingot (iron, gold, copper). Snow Block: 4 snowballs; Snow: 3 snow blocks yields 6. Glowstone: 4 dust. Magma Block: 4 magma cream. Honey Block: 4 honey bottles; Honeycomb Block: 4 honeycombs; Amethyst Block: 4 shards; Tinted Glass: 4 amethyst shards around glass, yields 2. Resin Clump: from the block.

Redstone and transport:

- Torch: coal or charcoal over stick, yields 4. Soul Torch: also needs soul sand or soul soil, yields 4. Copper Torch: copper nugget over coal or charcoal over stick, yields 4. Lantern: torch among 8 iron nuggets; Soul Lantern; Copper Lantern (copper torch among 8 copper nuggets). Chain: nugget, ingot, nugget (iron and copper). Iron Bars and Copper Bars: 6 ingots, yields 16. Redstone Torch: redstone over stick. Lever: stick over cobblestone. Repeater, Comparator, Observer, Piston (3 planks, 4 cobblestone, iron, redstone), Sticky Piston (slime ball over piston), Dispenser, Dropper, Hopper, Crafter, Daylight Detector, Target, Lightning Rod (3 copper ingots), Redstone Lamp, Tripwire Hook (iron, stick, plank; yields 2), Trapped Chest (chest and tripwire hook), TNT (5 gunpowder and 4 sand or red sand), Heavy and Light Weighted Pressure Plates (2 iron or gold ingots), Stone Pressure Plate (2 stone), Stone Button, Polished Blackstone Button and Pressure Plate, Calibrated Sculk Sensor, Copper Bulb (copper block, blaze rod, redstone; yields 4), Copper Grate (4 copper blocks, yields 4), Copper Door and Trapdoor, Copper Chest.
- Rails: Rail (6 iron ingots and a stick, yields 16), Powered Rail (6 gold, stick, redstone, yields 6), Detector Rail (6 iron, stone pressure plate, redstone, yields 6), Activator Rail (6 iron, 2 sticks, redstone torch, yields 6). Minecart: 5 iron ingots. Minecart variants combine a minecart with a chest, furnace, hopper, or TNT.
- Doors, trapdoors, bars, chests, lightning rods, and similar copper items exist in four oxidation stages plus waxed versions. Waxing: an item plus honeycomb gives the waxed item (shapeless); waxed cut copper, slabs, stairs, chiseled copper also come from the unwaxed recipes with copper blocks of the same stage.

Food and other:

- Bread: 3 wheat. Cookie: 2 wheat around cocoa beans, yields 8. Cake: 3 milk buckets, 2 sugar, 1 egg, 3 wheat. Pumpkin Pie: pumpkin, sugar, egg. Golden Apple: 8 gold ingots around an apple. Golden Carrot: 8 gold nuggets around a carrot. Glistering Melon Slice: 8 gold nuggets around a melon slice. Golden Dandelion: 8 gold nuggets around a dandelion. Mushroom Stew: 2 mushrooms and a bowl. Beetroot Soup: 6 beetroot and a bowl. Rabbit Stew: baked potato, cooked rabbit, bowl, carrot, and a mushroom. Suspicious Stew: bowl, any two mushrooms (red or brown), and one flower; the flower sets the effect and its duration: Allium, fire resistance 60 ticks; Azure Bluet, blindness 220; Blue Orchid, Dandelion, Golden Dandelion, saturation 7; Closed Eyeblossom, nausea 140; Cornflower, jump boost 100; Lily of the Valley, poison 220; Open Eyeblossom, blindness 220; any of the four Tulips, weakness 140; Oxeye Daisy, regeneration 140; Poppy and Torchflower, night vision 100; Wither Rose, wither 140. Sugar: sugar cane gives 1, honey bottle gives 3. Paper: 3 sugar cane across, yields 3. Book: 3 paper and leather. Writable Book: book, ink sac, feather. Honey Bottle: honey block and 4 glass bottles yields 4. Hay: 9 wheat gives a Hay Block; hay gives 9 wheat. Straw Bed: 3 hay blocks, yields 4. Bone Meal: 1 bone gives 3; a bone block gives 9. Item Frame: 8 sticks around leather; Glow Item Frame: item frame plus glow ink sac. Painting: 8 sticks around any wool. Flower Pot: 3 bricks. Decorated Pot (simple): 4 bricks in a diamond shape. Cauldron: 7 iron ingots. Bucket: 3 iron ingots. Armor Stand: 6 sticks and a smooth stone slab. Beacon: 5 glass, nether star, 3 obsidian. Conduit: 8 nautilus shells around a heart of the sea. Enchanting Table: book, 2 diamonds, 4 obsidian. Ender Chest: 8 obsidian around an eye of ender. Ender Eye: ender pearl and blaze powder. End Rod: blaze rod over popped chorus fruit, yields 4. End Crystal. Respawn Anchor: 6 crying obsidian and 3 glowstone. Lodestone: 8 chiseled stone bricks around an iron ingot. Anvil: 3 iron blocks over a single iron ingot in the centre over 3 iron ingots. Beehive: 6 planks and 3 honeycombs. Campfire as above. Fire Charge: blaze powder, gunpowder, coal or charcoal, yields 3. Blaze Powder: 1 blaze rod yields 2. Magma Cream: blaze powder plus slime ball. Fermented Spider Eye: spider eye, a mushroom, sugar. Wind Charge: breeze rod yields 4. Brewing Stand: blaze rod over 3 cobblestone-type stones. Music Disc 5: 9 disc fragments. Banner patterns: paper plus one specific ingredient (Creeper Head, Wither Skeleton Skull, Oxeye Daisy, bricks, vine, or an Enchanted Golden Apple for the rare pattern). Map: compass among 8 paper. Smelting-related stones in 7.4.
- Dyes: Black from Ink Sac or Wither Rose; Blue from Lapis Lazuli or Cornflower; Brown from Cocoa Beans; White from Bone Meal or Lily of the Valley; Green only by smelting Cactus; Lime from Green plus White (2) or smelting Sea Pickle; Red from Beetroot, Poppy, Red Tulip, or Rose Bush (2); Yellow from Dandelion, Golden Dandelion, Wildflowers, or Sunflower (2); Orange from Red plus Yellow (2), Orange Tulip, Open Eyeblossom, or Torchflower; Magenta from Allium, Lilac (2), Purple plus Pink (2), Blue plus Red plus Pink (3), or Blue plus 2 Red plus White (4); Pink from Peony (2), Pink Tulip, Cactus Flower, Pink Petals, or Red plus White (2); Light Blue from Blue Orchid, or Blue plus White (2); Cyan from Blue plus Green (2) or Pitcher Plant (2); Purple from Blue plus Red (2); Gray from Black plus White (2) or Closed Eyeblossom; Light Gray from Azure Bluet, Oxeye Daisy, White Tulip, Gray plus White (2), or Black plus 2 White (3).
- Smithing templates: each armor trim template can be duplicated: 7 diamonds around the template and a specific block, yielding 2 templates. The required block is Copper Block (Bolt), Cobblestone (Coast, Sentry, Vex), Sandstone (Dune), End Stone (Eye), Breeze Rod (Flow), Terracotta (Host, Raiser, Shaper, Wayfinder), Netherrack (Netherite Upgrade, Rib), Cobbled Deepslate (Silence, Ward), Blackstone (Snout), Purpur Block (Spire), Prismarine (Tide), Mossy Cobblestone (Wild).
- Metal and gem conversions: Netherite Ingot is 4 netherite scraps and 4 gold ingots (shapeless); Netherite Block 9 ingots. Copper, iron, gold: ingot from nuggets or block. Lapis, Redstone, Diamond, Emerald: block to 9.
- Cooking-style crafts: Leather from 4 rabbit hide. Slime Ball from the block. Raw Copper/Iron/Gold from raw blocks.

### 7.2.4 Special and transmuting recipes

- Dyeing leather armor (helmet, chestplate, leggings, boots, horse armor) and Wolf Armor: the item plus dyes (any dye group) in any number; colours blend.
- Dyeing Shulker Boxes and Bundles: any shulker box (or bundle) plus one dye of a colour gives that colour, keeping contents.
- Banner duplication (one recipe per colour, 16 in total): a patterned banner plus a blank banner of the same colour gives a copy of the patterned banner (inferred).
- Shield decoration: a shield plus a banner applies the banner pattern to the shield.
- Tipped Arrow: 8 Arrows around a Lingering Potion give 8 Tipped Arrows with that potion.
- Book cloning: a written book plus writable books produces copies (written books can be copied, count equal to the writable books used).
- Map cloning: a filled map plus 1 to 8 empty maps gives the filled map repeated (1 plus the number of blank maps); Map extending: a filled map surrounded by paper (inferred) zooms it out one level.
- Repair (grid): two damaged items of the same kind combine; remaining durability adds plus 5 percent of the maximum durability; only the curses (and the higher levels of enchantments both share) are carried over (inferred).
- Fireworks: Rocket: 1 paper plus 1 to 3 gunpowder (flight duration level) plus up to 7 firework stars (inferred limits); a simple recipe of gunpowder and paper yields 3 rockets. Star: gunpowder, 1 or more dyes, optional shape item (Feather for Burst, Skull or Head for Creeper, Fire Charge for Large Ball, Gold Nugget for Star), optional Diamond (trail), optional Glowstone Dust (twinkle). Fade: dyes plus a star set the fade colours.
- Decorated Pot: 4 bricks or pottery sherds placed on the four sides (front, back, left, right) of a diamond layout.

## 7.3 The Stonecutter

The stonecutter takes one input item and offers every conversion for that input. Each use yields the shown count and costs one input item; it gives no experience. Counts below are outputs per single input item, and 1 unless stated.

- Stone: Stone Slab x2, Stone Stairs, Stone Bricks, Chiseled Stone Bricks, Stone Brick Slab x2, Stone Brick Stairs, Stone Brick Wall, Cobblestone, Cobblestone Slab x2, Stairs, Wall.
- Stone Bricks: Chiseled Stone Bricks, Stone Brick Slab x2, Stairs, Wall. Cobblestone: Slab x2, Stairs, Wall. Mossy Cobblestone: Slab x2, Stairs, Wall. Mossy Stone Bricks: Slab x2, Stairs, Wall.
- Granite, Diorite, Andesite: each gives its own Slab x2, Stairs, Wall, the Polished block, Polished Slab x2, and Polished Stairs. Polished Granite, Polished Diorite, Polished Andesite: Slab x2 and Stairs.
- Sandstone and Red Sandstone: Chiseled, Cut, Cut Slab x2, Slab x2, Stairs, Wall. Cut Sandstone and Cut Red Sandstone: Cut Slab x2. Smooth Sandstone and Smooth Red Sandstone: Slab x2, Stairs.
- Quartz Block: Chiseled Quartz Block, Quartz Bricks, Quartz Pillar, Quartz Slab x2, Quartz Stairs. Smooth Quartz: Slab x2, Stairs. Smooth Stone: Slab x2.
- Bricks, Mud Bricks, Red Nether Bricks, End Stone Bricks, Prismarine, and Resin Bricks: Slab x2, Stairs, Wall (Prismarine Bricks and Dark Prismarine give only Slab x2 and Stairs). Nether Bricks: also Chiseled Nether Bricks. Resin Bricks: also Chiseled Resin Bricks. End Stone: End Stone Bricks plus its slab, stairs, and wall. Purpur Block: Purpur Pillar, Slab x2, Stairs.
- Deepslate: Cobbled Deepslate, Polished Deepslate, Deepslate Bricks, Deepslate Tiles, Chiseled Deepslate, plus slab x2, stairs, and wall of each (not of Chiseled). Cobbled Deepslate offers all of those except Cobbled Deepslate itself; Polished Deepslate offers bricks, tiles, and their slabs, stairs, and walls; Deepslate Bricks offers tiles and their forms; Deepslate Tiles offers only its own slab, stairs, and wall.
- Blackstone: Polished Blackstone, Polished Blackstone Bricks, Chiseled Polished Blackstone, and slab x2, stairs, and wall of Blackstone, Polished Blackstone, and Polished Blackstone Bricks; Polished Blackstone itself offers the bricks and chiseled forms.
- Tuff: Polished Tuff, Tuff Bricks, Chiseled Tuff, Chiseled Tuff Bricks, and slab x2, stairs, wall of Tuff, Polished Tuff, and Tuff Bricks. Polished Tuff and Tuff Bricks cut only to their later forms.
- Cinnabar and Sulfur: the same pattern as Tuff (polished, bricks, chiseled, slab x2, stairs, wall at each stage), where Polished and Bricks cut only to later forms.
- Basalt: Polished Basalt.
- All 16 coloured Concrete: slab x2 and stairs.
- Copper Block (and its three oxidation stages and four waxed forms): Cut Copper x4, Chiseled Copper x4, Copper Grate x4, Cut Copper Slab x8, Cut Copper Stairs x4. Cut Copper: Chiseled Copper, Cut Copper Slab x2, Cut Copper Stairs.
- Total 351 recipes, all taking exactly one input.

## 7.4 Furnace-style processing

### 7.4.1 The stations

- Furnace (smelting), Blast Furnace (blasting: ores, raw metals, and metal gear), Smoker (smoking: food), and Campfire (campfire cooking: food only, four items at once, no fuel slot) each accept only recipes of their own kind. A Soul Campfire cooks the same recipes.
- The Furnace, Blast Furnace, and Smoker have one input slot, one fuel slot, and one output slot. The block is "lit" while fuel is burning.
- Each recipe has a base cooking time (ticks) and an experience value. Furnace and campfire base times: smelting 200 ticks (10 seconds); campfire 600 ticks (30 seconds) per item. Blasting and smoking recipes also state 200 ticks, but the Blast Furnace and the Smoker run twice as fast (fuel speed multiplier 2.0), so the effective time is 100 ticks (5 seconds). Cooking time equals the recipe time divided by the fuel's speed multiplier, rounded up.
- Fuel items carry a burn time. In a Blast Furnace or Smoker the burn time is halved (each fuel item gives half as many ticks), so the number of items cooked per fuel item is identical to a normal furnace.
- Operation: when the input has a valid recipe and room in the output, and the furnace is unlit with fuel present, one fuel item is consumed (a fuel with a container remainder, such as a bucket, leaves the remainder) and the burn timer starts. Progress advances 1 per tick while lit. When progress reaches the total, one input is consumed and one result produced and progress resets. If the block is not lit, progress decays by 2 per tick (inferred standard behavior; a decay rate of 2 is confirmed). A furnace holds an experience credit per recipe used; taking items from the output slot releases it as experience orbs, with any fractional part awarded randomly (inferred).

### 7.4.2 Fuel burn values

Burn time in ticks in a normal Furnace (halve for Blast Furnace and Smoker; items cooked per fuel item in a standard furnace in parentheses):

| Fuel | Ticks | Seconds | Items cooked |
|---|---|---|---|
| Lava Bucket | 20,000 | 1,000 | 100 |
| Block of Coal | 16,000 | 800 | 80 |
| Dried Kelp Block | 4,001 | 200.05 | 20 |
| Blaze Rod | 2,400 | 120 | 12 |
| Coal, Charcoal | 1,600 | 80 | 8 |
| Boats and Chest Boats (all woods, Bamboo Raft and Chest Raft) | 1,200 | 60 | 6 |
| Hanging Signs | 800 | 40 | 4 |
| Wooden doors, signs, tools (sword, shovel, pickaxe, axe, hoe, spear) | 200 | 10 | 1 |
| Wooden planks, logs, stripped logs and wood, bamboo block and mosaic, bookshelves, chests, crafting table, ladder, jukebox, fences, fence gates, stairs, trapdoors, pressure plates, shelves, lectern, loom, barrel, composter, note block, daylight detector, trapped chest, end crystal, cartography/fletching/smithing tables | 300 | 15 | 1.5 |
| Bow, Fishing Rod, Crossbow | 300 | 15 | 1.5 |
| Mangrove Roots | 300 | 15 | 1.5 |
| Wooden slabs, bamboo mosaic slab | 150 | 7.5 | 0.75 |
| Saplings, Mangrove Propagule, Azalea and Flowering Azalea, Stick, Dead Bush, Dry Grass, Leaf Litter | 100 | 5 | 0.5 |
| Bowl, wooden buttons | 100 | 5 | 0.5 |
| Wool blocks (all 16 colours) | 100 | 5 | 0.5 |
| Wool carpets | 67 | 3.35 | |
| Wool slabs | 50 | 2.5 | |
| Bamboo, Scaffolding | 50 | 2.5 | |

Items not listed have no burn value. Blaze Powder is not furnace fuel; it is the brewing stand fuel (7.6). Whether an item counts as fuel is a property of the item, and the same table of values applies to every furnace-style block that has a fuel slot.

### 7.4.3 Smelting recipes (73)

All use 200 ticks. Experience in parentheses.

- Ores and raw metals (also in the Blast Furnace, see 7.4.4): Iron Ore, Deepslate Iron Ore, Raw Iron give Iron Ingot (0.7); Copper Ore, Deepslate Copper Ore, Raw Copper give Copper Ingot (0.7); Gold Ore, Deepslate Gold Ore, Nether Gold Ore, Raw Gold give Gold Ingot (1.0); Coal Ore and Deepslate Coal Ore give Coal (0.1); Lapis Ore and Deepslate Lapis Ore give Lapis Lazuli (0.2); Redstone Ore and Deepslate Redstone Ore give Redstone (0.7); Diamond Ore and Deepslate Diamond Ore give Diamond (1.0); Emerald Ore and Deepslate Emerald Ore give Emerald (1.0); Nether Quartz Ore gives Quartz (0.2); Ancient Debris gives Netherite Scrap (2.0).
- Gear to nuggets: any copper tool or armor piece (pickaxe, shovel, axe, hoe, sword, spear, helmet, chestplate, leggings, boots, horse armor, nautilus armor) gives a Copper Nugget; the same gold pieces give Gold Nugget; the same iron pieces (and chainmail armor) give Iron Nugget (0.1 each).
- Food (also smoking and campfire): Potato gives Baked Potato; Beef, Chicken, Cod, Mutton, Porkchop, Rabbit, Salmon give their cooked versions (0.35 each); Kelp gives Dried Kelp (0.1).
- Stone and blocks: Cobblestone gives Stone (0.1); Stone gives Smooth Stone (0.1); Cobbled Deepslate gives Deepslate (0.1); Sandstone, Red Sandstone, Quartz Block, Basalt give their smooth versions (0.1); Stone Bricks, Deepslate Bricks, Deepslate Tiles, Nether Bricks, Polished Blackstone Bricks give their Cracked versions (0.1); any sand gives Glass (0.1); Clay gives Terracotta (0.35); each of the 16 Terracotta colours gives its Glazed Terracotta (0.1); Wet Sponge gives Sponge (0.15); any leaves give Leaf Litter (0.1).
- Items: Clay Ball gives Brick (0.3); Netherrack gives Nether Brick (0.1); Resin Clump gives Resin Brick (0.1); any burnable log gives Charcoal (0.15); Chorus Fruit gives Popped Chorus Fruit (0.1); Cactus gives Green Dye (1.0); Sea Pickle gives Lime Dye (0.1).

### 7.4.4 Blasting, smoking, campfire

- Blasting (25 recipes, 200 base ticks, 100 effective): the ores and raw metals above (Coal, Copper x3, Diamond x2, Emerald x2, Gold x4, Iron x3, Lapis x2, Quartz, Redstone x2, Ancient Debris), plus the three nugget recipes from tools and armor. Experience matches the smelting values.
- Smoking (9 recipes, 100 effective): Potato, Beef, Chicken, Cod, Mutton, Porkchop, Rabbit, Salmon, Kelp.
- Campfire cooking (9 recipes, 600 ticks each, same inputs as smoking). Each of the four slots cooks independently; the campfire has no fuel slot.

## 7.5 Smithing

- The smithing table takes a template, a base item, and an addition item. Results are applied to the base while retaining its other properties.
- Netherite upgrade (12 recipes): Netherite Upgrade Smithing Template plus a Netherite Ingot and a diamond item (sword, spear, pickaxe, axe, shovel, hoe, helmet, chestplate, leggings, boots, horse armor, nautilus armor) gives the netherite counterpart, keeping enchantments and damage.
- Armor trims (one recipe per pattern, 18 total): a trim template plus any trimmable armor (any helmet, chestplate, leggings, or boots) plus a trim material gives the armor with that pattern and material applied. If the armor already has exactly that pattern and material, no result is offered. Patterns: Bolt, Coast, Dune, Eye, Flow, Host, Raiser, Rib, Sentry, Shaper, Silence, Snout, Spire, Tide, Vex, Ward, Wayfinder, Wild. Trim materials (11): Amethyst Shard, Copper Ingot, Diamond, Emerald, Gold Ingot, Iron Ingot, Lapis Lazuli, Netherite Ingot, Quartz, Redstone, Resin Brick (material names: Amethyst, Copper, Diamond, Emerald, Gold, Iron, Lapis, Netherite, Quartz, Redstone, Resin).
- Template sources found in the world: Bolt (trial chamber unique rewards), Coast (shipwrecks), Dune (desert pyramids), Eye (strongholds), Flow (ominous trial chamber unique rewards), Host, Raiser, Shaper, Wayfinder (rare trail ruins archaeology), Netherite Upgrade and Snout (bastions), Rib (Nether fortresses), Sentry (pillager outposts), Silence and Ward (ancient cities), Spire (end cities), Tide (dropped by elder guardians), Vex (woodland mansions), Wild (jungle temples). Duplication is in 7.2.3.

## 7.6 Brewing

### 7.6.1 The stand

- Slots: three bottle slots, one ingredient slot, one fuel slot. Fuel is Blaze Powder, 20 uses per powder, one use per brew; a fuel speed multiplier of 1.0.
- Brew time is 400 ticks (20 seconds). Starting a brew needs at least one fuel use, a valid ingredient, and at least one potion matching a recipe. At completion each bottle with a valid recipe is changed and one ingredient is consumed. Changing the ingredient mid-brew cancels it.
- 279 brewing recipes, all of one shape: an input (item kind plus a specific potion type), a reagent item, and an output.

### 7.6.2 The potion chain

All steps apply to ordinary, splash, and lingering potions alike (63 modifier recipes each for the three bottle kinds). Water bottle is the start.

- Water Bottle plus: Nether Wart gives Awkward; Glowstone Dust gives Thick; Redstone, Sugar, Blaze Powder, Breeze Rod, Cobweb, Ghast Tear, Glistering Melon Slice, Magma Cream, Rabbit Foot, Slime Block, Spider Eye, Stone give Mundane; Fermented Spider Eye gives Weakness.
- Awkward Potion plus: Golden Carrot gives Night Vision; Magma Cream gives Fire Resistance; Sugar gives Swiftness; Rabbit Foot gives Leaping; Spider Eye gives Poison; Pufferfish gives Water Breathing; Glistering Melon Slice gives Healing; Ghast Tear gives Regeneration; Blaze Powder gives Strength; Phantom Membrane gives Slow Falling; Turtle Helmet gives Turtle Master; Breeze Rod gives Wind Charged; Cobweb gives Weaving; Slime Block gives Oozing; Stone gives Infested.
- Redstone extends (long version): Night Vision, Fire Resistance, Swiftness, Leaping, Poison, Water Breathing, Regeneration, Strength, Slow Falling, Weakness, Turtle Master, Invisibility, Slowness.
- Glowstone Dust strengthens (strong version, level II): Swiftness, Leaping, Poison, Healing, Harming, Regeneration, Strength, Slowness, Turtle Master.
- Fermented Spider Eye corrupts: Night Vision gives Invisibility (long Night Vision gives long Invisibility); Healing gives Harming; Strong Healing gives Strong Harming; Poison and long Poison give Harming; Strong Poison gives Strong Harming; Leaping gives Slowness (long Leaping gives long Slowness); Swiftness gives Slowness (long Swiftness gives long Slowness).
- Gunpowder converts any listed potion bottle to a splash bottle (45 potion kinds, including Mundane, Thick, Awkward). Dragon Breath converts a splash bottle to a lingering bottle (45 recipes). Splash potions of the water type can also receive the Mundane, Thick, and Awkward ingredients.
- There is no brewing recipe for the Luck potion (it exists only as an item).

### 7.6.3 Potion durations (ticks)

| Potion | Normal | Long | Strong |
|---|---|---|---|
| Night Vision, Invisibility, Fire Resistance, Swiftness, Leaping, Water Breathing, Strength, Wind Charged, Weaving, Oozing, Infested | 3,600 (3:00) | 9,600 (8:00) | Swiftness, Leaping, Strength II 1,800 (1:30) |
| Slowness, Weakness, Slow Falling | 1,800 (1:30) | 4,800 (4:00) | Slowness IV 400 (0:20) |
| Poison | 900 (0:45) | 1,800 (1:30) | Poison II 432 (0:21.6) |
| Regeneration | 900 (0:45) | 1,800 (1:30) | Regeneration II 450 (0:22.5) |
| Turtle Master (Slowness IV and Resistance III) | 400 (0:20) | 800 (0:40) | 400, Slowness VI and Resistance IV |
| Healing, Harming | instant | none | level II instant |
| Luck | 6,000 (5:00) | none | none |

Splash potion cloud range is 4 blocks horizontally and 2 vertically; lingering clouds start at radius 3.0, shrink 0.5 per use, last 600 ticks with a 10-tick start delay. Reduced effect strength by distance and lingering duration scaling belong to the effects section.

## 7.7 The Anvil

Anvil: items go in a left slot (the target), an optional right slot (the sacrifice or material), and an optional new name. Cost is paid in experience levels.

### 7.7.1 What it does

- Repair with material: each unit of the item's repair material restores one quarter of maximum durability (or the remaining damage, if less) and adds 1 to the cost. Several units can be consumed in one operation.
- Combine two items of the same kind: the result's remaining durability is the sum of both remaining durabilities plus 12 percent of the maximum durability (capped at full); adds 2 to the cost.
- Enchantment merge: for each enchantment on the right item (or enchanted book): if the target already has it at the same level, the result is one level higher (capped at the enchantment's maximum level); if levels differ, the higher level is kept. An enchantment that cannot be applied to the target item, or that conflicts with an enchantment already on the target, is skipped; each conflict adds 1 to the cost. Cost added per enchantment is its anvil cost times the final level, where the anvil cost per enchantment is listed in the table below (1, 2, 4, or 8). If the right item is an enchanted book, the per-enchantment cost is halved (rounded down, at least 1). If the target is a stack of more than one item, the enchantment cost is forced to 40 (too expensive). In creative mode, enchantments that do not normally fit the item are accepted, and enchanted books always accept any enchantment that does not conflict.
- Rename: an item name up to 50 characters. Setting a different name adds 1 to the cost; clearing the name (blank) also adds 1. Renaming alone does not raise the item's prior-work value.
- The item must be able to hold enchantments (or be an enchanted book, or be damaged/repairable). With nothing to do, no result appears.

Anvil cost, weight, and table cost range per enchantment (the table cost range is used by the enchanting table in 7.9; "per level" is added for each level above the first; weight is the draw weight):

| Enchantment | Anvil cost | Weight | Max level | Min cost | Max cost |
|---|---|---|---|---|---|
| Protection | 1 | 10 | 4 | 1 + 11/level | 12 + 11/level |
| Fire Protection | 2 | 5 | 4 | 10 + 8 | 18 + 8 |
| Feather Falling | 2 | 5 | 4 | 5 + 6 | 11 + 6 |
| Blast Protection | 4 | 2 | 4 | 5 + 8 | 13 + 8 |
| Projectile Protection | 2 | 5 | 4 | 3 + 6 | 9 + 6 |
| Respiration | 4 | 2 | 3 | 10 + 10 | 40 + 10 |
| Aqua Affinity | 4 | 2 | 1 | 1 | 41 |
| Thorns | 8 | 1 | 3 | 10 + 20 | 60 + 20 |
| Depth Strider | 4 | 2 | 3 | 10 + 10 | 25 + 10 |
| Frost Walker | 4 | 2 | 2 | 10 + 10 | 25 + 10 |
| Soul Speed | 8 | 1 | 3 | 10 + 10 | 25 + 10 |
| Swift Sneak | 8 | 1 | 3 | 25 + 25 | 75 + 25 |
| Sharpness | 1 | 10 | 5 | 1 + 11 | 21 + 11 |
| Smite | 2 | 5 | 5 | 5 + 8 | 25 + 8 |
| Bane of Arthropods | 2 | 5 | 5 | 5 + 8 | 25 + 8 |
| Knockback | 2 | 5 | 2 | 5 + 20 | 55 + 20 |
| Fire Aspect | 4 | 2 | 2 | 10 + 20 | 60 + 20 |
| Looting | 4 | 2 | 3 | 15 + 9 | 65 + 9 |
| Sweeping Edge | 4 | 2 | 3 | 5 + 9 | 20 + 9 |
| Efficiency | 1 | 10 | 5 | 1 + 10 | 51 + 10 |
| Silk Touch | 8 | 1 | 1 | 15 | 65 |
| Unbreaking | 2 | 5 | 3 | 5 + 8 | 55 + 8 |
| Fortune | 4 | 2 | 3 | 15 + 9 | 65 + 9 |
| Power | 1 | 10 | 5 | 1 + 10 | 16 + 10 |
| Punch | 4 | 2 | 2 | 12 + 20 | 37 + 20 |
| Flame | 4 | 2 | 1 | 20 | 50 |
| Infinity | 8 | 1 | 1 | 20 | 50 |
| Luck of the Sea | 4 | 2 | 3 | 15 + 9 | 65 + 9 |
| Lure | 4 | 2 | 3 | 15 + 9 | 65 + 9 |
| Loyalty | 2 | 5 | 3 | 12 + 7 | 50 |
| Impaling | 4 | 2 | 5 | 1 + 8 | 21 + 8 |
| Riptide | 4 | 2 | 3 | 17 + 7 | 50 |
| Channeling | 8 | 1 | 1 | 25 | 50 |
| Multishot | 4 | 2 | 1 | 20 | 50 |
| Quick Charge | 2 | 5 | 3 | 12 + 20 | 50 |
| Piercing | 1 | 10 | 4 | 1 + 10 | 50 |
| Density | 2 | 5 | 5 | 5 + 8 | 25 + 8 |
| Breach | 4 | 2 | 4 | 15 + 9 | 65 + 9 |
| Wind Burst | 4 | 2 | 3 | 15 + 9 | 65 + 9 |
| Lunge | 2 | 5 | 3 | 5 + 8 | 25 + 8 |
| Mending | 4 | 2 | 1 | 25 + 25 | 75 + 25 |
| Curse of Binding | 8 | 1 | 1 | 25 | 50 |
| Curse of Vanishing | 8 | 1 | 1 | 25 | 50 |

(For single-level enchantments only the base values count. "Min 15 + 9" means 15 plus 9 for every level above the first.)

### 7.7.2 Cost and prior-work penalty

1. Base cost = prior-work value of the left item + prior-work value of the right item (each 0 for a fresh item).
2. Add the repair, combine, enchantment, conflict, and rename amounts above.
3. Final cost is that sum (at least 0). If the sum is 0 there is no result.
4. Result prior-work value = the larger of the two inputs' values, then replaced by (2 x value + 1), unless the operation was a pure rename with a positive cost, in which case it is unchanged. So the penalty grows 0, 1, 3, 7, 15, 31, 63, and so on.

### 7.7.3 Failure rules

- Too Expensive: when the final cost is 40 or more and the player is not in creative mode, no result is produced. A pure rename whose cost would be 40 or more is reduced to 39 instead.
- No result also occurs when: the left slot is empty or cannot hold enchantments; the right item is not an enchanted book and is neither the same kind as the left item (damageable) nor a valid repair material; only incompatible enchantments were offered; the item had no change.
- Taking the result needs the player's level to be at least the cost (creative players exempt). It deducts that many levels, consumes the left item, and consumes the repair material units used (or the whole right item).
- Each use has a 12 percent chance to damage the anvil: Anvil becomes Chipped Anvil, then Damaged Anvil, and a Damaged Anvil that is damaged again is destroyed.

## 7.8 The Grindstone

- Two input slots and one result slot. Titled "Repair & Disenchant".
- Combining two damageable items of the same kind: remaining durability of both plus 5 percent of the largest maximum durability, capped. Enchantments on the result keep only curses.
- One enchanted item alone: all non-curse enchantments are removed (curses stay); an enchanted book with only removable enchantments becomes a plain book (inferred).
- Experience on taking: the sum of the minimum table cost of each removed (non-curse) enchantment at its level, across both inputs, call it S; the player receives ceil(S/2) plus a random 0 to ceil(S/2) minus 1.
- Items that cannot be combined (different kinds, or stacks of more than one) give no result.

## 7.9 The Enchanting Table

### 7.9.1 Bookshelf power

- Bookshelves count when they sit in the ring two blocks from the table, at the table's height or one block above, and the block between the shelf and the table is empty (replaceable). Only Bookshelves count (not chiseled ones). The count is capped at 15.

### 7.9.2 Offered levels

- The table shows three offers. Let B be the bookshelf count (at most 15) and R1 a random integer from 1 to 8, and R2 a random integer from 0 to B. Let base = R1 + floor(B/2) + R2.
- Offer 1 level = max(floor(base/3), 1). Offer 2 level = floor(base x 2/3) + 1. Offer 3 level = max(base, B x 2). Any offer whose level is below its slot number (1, 2, 3) is blank.
- The random draws are seeded from a per-player enchantment seed, so reopening the table with the same item shows the same offers until the player enchants something (the seed then changes).
- The item must be enchantable (it has an enchantability rating). Ratings by material (tools, then armor): Wood 15, Stone 5, Copper 13 (tool), Iron 14, Gold 22, Diamond 10, Netherite 15; armor: Leather 15, Copper 8, Chainmail 12, Iron 9, Gold 25, Diamond 10, Turtle 9, Netherite 15, Armadillo 10; a Book is 1.

### 7.9.3 Choosing the enchantments

When the player pays for offer slot N (1, 2, or 3):

- Cost: N lapis lazuli and N experience levels are spent; the player must also have at least the offered level (shown as "Level Requirement").
- Level modifier: with enchantability E, level L (the offer level) becomes L + 1 + random(0 to E/4) + random(0 to E/4) (integer division). A random factor is then applied: bonus = (random + random - 1) x 0.15, and L = round(L + L x bonus), at least 1.
- The candidate enchantments are those in the enchanting-table set (every non-treasure enchantment: Protection, Fire Protection, Feather Falling, Blast Protection, Projectile Protection, Respiration, Aqua Affinity, Thorns, Depth Strider, Sharpness, Smite, Bane of Arthropods, Knockback, Fire Aspect, Looting, Sweeping Edge, Efficiency, Silk Touch, Unbreaking, Fortune, Power, Punch, Flame, Infinity, Luck of the Sea, Lure, Loyalty, Impaling, Riptide, Channeling, Multishot, Quick Charge, Piercing, Density, Breach, Lunge), filtered by what the item supports. An enchantment is eligible at the highest level whose cost range (table above) includes L.
- The first enchantment is chosen by weight. Then, while a random 0 to 49 is not greater than L: the chosen enchantment's conflicting candidates are removed, another is chosen by weight and added, and L is halved (rounded down).
- A Book becomes an Enchanted Book; if a book would get more than one enchantment, one is dropped at random.
- The offer button also shows a clue (one enchantment and level of the result, hidden otherwise); the actual result matches the clue. Mending, Frost Walker, Soul Speed, Swift Sneak, Wind Burst, and the curses are treasure and never appear.

## 7.10 Recipe unlocking and the recipe book

- The recipe book lists recipes by station: Crafting, Furnace, Blast Furnace, and Smoker. A tab per category exists; there are filters for "Showing Craftable", "Showing Smeltable", "Showing Blastable", and "Showing Smokable", a search box, and paging. Selecting a recipe fills the grid from the player's inventory if ingredients are available.
- Each recipe is unlocked by an advancement (1,739 recipe advancements). The standard trigger is possessing any ingredient of the recipe (an inventory change). When triggered a toast reads that new recipes are unlocked. Variations: all boat recipes also unlock when the player enters water; the Crafting Table recipe unlocks at once (on the first tick); several recipes have the recipe-unlocked criterion that lets the command give them. A root advancement exists that can never complete.
- Recipes can also be given or taken with commands.
- Advancement recipe groups: Building Blocks (802), Decorations (387), Miscellaneous (193), Redstone (124), Combat (81), Food (56), Tools (55), Transportation (33), Brewing (8).

## 7.11 Trading with villagers

### 7.11.1 Professions and workstations

A villager without a job can claim an unclaimed workstation and takes the matching profession. A villager whose workstation disappears loses the profession only if it has zero trade experience and is still at level 1; once it has gained any experience it keeps the profession.

| Profession | Workstation |
|---|---|
| Armorer | Blast Furnace |
| Butcher | Smoker |
| Cartographer | Cartography Table |
| Cleric | Brewing Stand |
| Farmer | Composter |
| Fisherman | Barrel |
| Fletcher | Fletching Table |
| Leatherworker | Cauldron (empty, water, lava, or powder snow) |
| Librarian | Lectern |
| Mason | Stonecutter |
| Shepherd | Loom |
| Toolsmith | Smithing Table |
| Weaponsmith | Grindstone |

Nitwits have no trades and no job. Villager types (biome appearances) are Desert, Jungle, Plains, Savanna, Snow, Swamp, and Taiga; some trades appear only for certain types. Level names: 1 Novice, 2 Apprentice, 3 Journeyman, 4 Expert, 5 Master.

### 7.11.2 Levels and experience

- Each villager has a trade experience total. Each completed trade adds the trade's experience value. Leveling needs: level 1 to 2 at 10, level 2 to 3 at 70, level 3 to 4 at 150, level 4 to 5 at 250 (total experience). The check happens right after a trade; the villager levels up, gains new trades for that level, and receives Regeneration for 200 ticks (10 seconds).
- Every trade of a level is chosen when the level is reached: the profession has a trade pool per level, and a fixed number of trades is drawn from it at random without repeats (almost always 2; the Librarian level 5 draws up to 3 but has only 2). Trades whose requirement (for example a villager type) is not met are skipped and replaced. If a pool has fewer trades than the amount, all are used. So each villager has at most 10 trades.
- A trade given to a player also yields 3 to 6 experience orbs (3 + random 0 to 3) to the player.
- Trade defaults: 4 uses, 1 experience, 0 price multiplier.

### 7.11.3 Restocking, demand, and prices

- Each trade has a use counter; the trade locks at its max uses. Villagers restock at their workstation: at most 2 times per day. A restock is allowed if no restock has yet occurred in the current period, or if fewer than 2 have occurred and more than 2,400 ticks (2 minutes) passed since the last, and at least one trade has been used. The counter of restocks resets when 12,000 ticks have passed since the last restock or a new day starts. A restock sets every trade's use counter to 0 after raising demand.
- Demand: when restocking (and when catching up on missed restocks), each trade's demand changes by (uses minus (max uses minus uses)), i.e. it grows when a trade was used more than half its capacity and falls when less. 
- Price of the first payment item = base count + max(0, floor(base count x demand x multiplier)) + special adjustment, then limited to between 1 and the item's stack size. The multiplier is the trade's "reputation discount" (0.05 for ordinary trades, 0.2 for equipment, enchanted items, books, and maps).
- Special adjustment per player: with reputation R toward that player (7.11.4), every offer's price is reduced by floor(R x multiplier) (when R is not zero). A player with the Hero of the Village effect gets a further reduction of floor((0.3 + 0.0625 x amplifier) x base count), at least 1, where the amplifier is 0 for level I.
- Prices refresh when a player opens the trading screen and when a restock or gossip update occurs.

### 7.11.4 Reputation and gossip

- A villager keeps gossip about each player and entity, in five categories with these properties (weight in reputation, maximum value, daily decay, and decay when passed on): Major Negative (-5, 100, 10, 10), Minor Negative (-1, 200, 20, 20), Minor Positive (+1, 25, 1, 5), Major Positive (+5, 20, 0, 20), Trading (+1, 25, 2, 20).
- Events: trading gives Trading +2; hurting a villager gives Minor Negative +25; killing a villager gives Major Negative +25; curing a zombie villager gives Major Positive +20 and Minor Positive +25 for the curing player; killing an iron golem is an event but adds no gossip to the villager itself. Villagers also tell witnesses within range.
- Gossip is shared between villagers every 1,200 ticks (60 seconds) when they meet (up to 10 topics, 10 blocks). All gossip decays once per 24,000 ticks, and entries that fall below 2 vanish. Reputation sum = for each category, weight x value (capped at the maximum), summed; this is used above (inferred).
- Five villagers must agree for a villager golem spawn (outside this section).

### 7.11.5 Trade lists

Format: the villager gives (G) for payment (P) with uses (U) and trade experience (X) and price multiplier (M, either 0.05 or 0.2). "Pick 2" means the level offers a draw of 2 trades from that pool. Items without X listed give 1 experience. Enchanted gear is enchanted as if with 5 to 19 levels using any non-treasure enchantment (its price may rise with the levels, inferred, up to a stack).

Armorer (pools: Pick 2 each level, plus the shared "common smith" pool at levels 1 and 2).
- L1: Coal 15 for 1 Emerald (U16, X2, M0.05); Iron Helmet for 5 Emeralds, Chestplate 9, Leggings 7, Boots 4 (U12, M0.2).
- L2: Iron Ingot 4 for 1 Emerald (U12, X10); Bell for 36 Emeralds (U12, X5, M0.2); Chainmail Boots 1 Emerald, Leggings 3 Emeralds (U12, X5, M0.2).
- L3: Lava Bucket for 1 Emerald (U12, X20); Diamond for 1 Emerald (X20); Chainmail Helmet 1 Emerald, Chainmail Chestplate 4, Shield 5 (U12, X10, M0.2).
- L4: enchanted Diamond Leggings 14 Emeralds, Boots 8 Emeralds (U3, X15, M0.2).
- L5: enchanted Diamond Helmet 8 Emeralds, Chestplate 16 Emeralds (U3, X30, M0.2).

Butcher
- L1: Chicken 14, Porkchop 7, Rabbit 4 each for 1 Emerald (U16, X2); Emerald for 1 Rabbit Stew (U12).
- L2: Coal 15 for 1 Emerald (U16, X2); 1 Emerald for 5 Cooked Porkchop or 8 Cooked Chicken (U16, X5).
- L3: Mutton 7 or Beef 10 for 1 Emerald (U16, X20).
- L4: 10 Dried Kelp Blocks for 1 Emerald (U12, X30).
- L5: 10 Sweet Berries for 1 Emerald (U12, X30).

Cartographer
- L1: 24 Paper for 1 Emerald (U12, X2); 7 Emeralds for 1 Map (U12).
- L2: 11 Glass Panes for 1 Emerald (U12, X10); explorer maps for 8 Emeralds plus a Compass (U12, X5, M0.2), each only for some villager types: Taiga Village Map (swamp, snow, plains), Swamp Hut Map (taiga, snow, jungle), Snowy Village Map (taiga, swamp), Savanna Village Map (plains, jungle, desert), Plains Village Map (taiga, snow, savanna, desert), Jungle Pyramid Map (swamp, savanna, desert), Desert Village Map (savanna, jungle). Maps lead to a structure of that kind within a search radius of 100.
- L3: Compass for 1 Emerald (U12, X20); Ocean Monument Map 13 Emeralds plus Compass; Buried Trial Chambers Map 12 Emeralds plus Compass (U12, X10, M0.2).
- L4: Item Frame 7 Emeralds (U12, X15); a Banner for 2 Emeralds (U12, X15) of one of 15 colours, offered only to certain types: Black (swamp), Blue (snow, taiga), Brown (plains, jungle), Cyan (desert, snow), Gray (desert), Green (desert, savanna, jungle), Light Blue (snow, swamp), Lime (desert, taiga), Magenta (savanna), Orange (savanna, desert), Pink (taiga, plains), Purple (taiga, swamp), Red (snow, savanna), White (snow, plains), Yellow (plains, jungle).
- L5: Globe Banner Pattern 8 Emeralds (U12, X30); Woodland Mansion Map 14 Emeralds plus Compass (U12, X30, M0.2).

Cleric
- L1: 32 Rotten Flesh for 1 Emerald (U16, X2); 1 Emerald for 2 Redstone (U12).
- L2: 3 Gold Ingots for 1 Emerald (U12, X10); 1 Emerald for 1 Lapis Lazuli (U12, X5).
- L3: 2 Rabbit Feet for 1 Emerald (X20); 4 Emeralds for 1 Glowstone (X10).
- L4: 4 Turtle Scutes for 1 Emerald (X30); 9 Glass Bottles for 1 Emerald (X30); 5 Emeralds for 1 Ender Pearl (X15). Pick 2 of 3.
- L5: 22 Nether Wart for 1 Emerald (X30); 3 Emeralds for 1 Bottle o' Enchanting (X30).

Farmer
- L1: Wheat 20, Potato 26, Carrot 22, Beetroot 15 each for 1 Emerald (U16, X2); 1 Emerald for 6 Bread (U16).
- L2: 6 Pumpkins for 1 Emerald (U12, X10); 1 Emerald for 4 Pumpkin Pie (U12, X5); 1 Emerald for 4 Apples (U16, X5).
- L3: 3 Emeralds for 18 Cookies (U12, X10); 4 Melons for 1 Emerald (U12, X20).
- L4: 3 Emeralds for a Cake (U12, X15); 1 Emerald for a Suspicious Stew with a random effect from night vision 5, jump boost 8, weakness 7, blindness 6, poison 14, saturation 7 seconds (U12, X15).
- L5: 3 Emeralds for 3 Golden Carrots; 4 Emeralds for 3 Glistering Melon Slices (U12, X30).

Fisherman
- L1: 20 String for 1 Emerald; 10 Coal for 1 Emerald (U16, X2); 6 Raw Cod plus 1 Emerald for 6 Cooked Cod (U16); 3 Emeralds for a Cod Bucket (U16).
- L2: 15 Cod for 1 Emerald (U16, X10); 6 Salmon plus 1 Emerald for 6 Cooked Salmon (U16, X5); 2 Emeralds for a Campfire (U12, X5).
- L3: 13 Salmon for 1 Emerald (U16, X20); 3 Emeralds for an enchanted Fishing Rod (U3, X10, M0.2).
- L4: 6 Tropical Fish for 1 Emerald (U12, X30).
- L5: 4 Pufferfish for 1 Emerald (X30); a Boat (Oak for plains; Spruce for taiga and snow; Jungle for desert and jungle; Acacia for savanna; Dark Oak for swamp) for 1 Emerald (U12, X30). Pick 2 of 6.

Fletcher
- L1: 32 Sticks for 1 Emerald (U16, X2); 1 Emerald for 16 Arrows (U12); 10 Gravel plus 1 Emerald for 10 Flint (U12).
- L2: 26 Flint for 1 Emerald (X10); 2 Emeralds for a Bow (X5).
- L3: 14 String for 1 Emerald (U16, X20); 3 Emeralds for a Crossbow (X10).
- L4: 24 Feathers for 1 Emerald (U16, X30); 2 Emeralds for an enchanted Bow (U3, X15).
- L5: 8 Tripwire Hooks for 1 Emerald (X30); 3 Emeralds for an enchanted Crossbow (U3, X15); 2 Emeralds plus 5 Arrows for 5 Tipped Arrows of a random tradeable potion (U12, X30).

Leatherworker (leather armor is randomly dyed with one to three dyes; M0.2)
- L1: 6 Leather for 1 Emerald (U16, X2); Leather Leggings 3 Emeralds; Chestplate 7 Emeralds (U12).
- L2: 26 Flint for 1 Emerald (X10); Leather Helmet 5 Emeralds, Boots 4 Emeralds (X5).
- L3: 9 Rabbit Hide for 1 Emerald (X20); Leather Chestplate 7 Emeralds.
- L4: 4 Turtle Scutes for 1 Emerald (X30); Leather Horse Armor 6 Emeralds (X15).
- L5: Saddle 6 Emeralds (X30); Leather Helmet 5 Emeralds (X5).

Librarian
- L1: 24 Paper for 1 Emerald (U16, X2); Bookshelf 9 Emeralds; Enchanted Book for 1 Book plus the book price (below) (U12, X1, M0.2).
- L2: 4 Books for 1 Emerald (X10); Lantern 1 Emerald (X5); Enchanted Book (X5).
- L3: 5 Ink Sacs for 1 Emerald (X20); 1 Emerald for 4 Glass (X10); Enchanted Book (X10).
- L4: 2 Writable Books for 1 Emerald (X30); Clock 5 Emeralds, Compass 4 Emeralds (X15); Enchanted Book (X15).
- L5: Red Candle or Yellow Candle for 3 Emeralds (X30); both are offered.
- Enchanted Book price: one random tradeable enchantment (all non-treasure ones, plus Mending, Frost Walker, Curse of Binding, Curse of Vanishing) at a random level from 1 to its maximum; the emerald price is 2 + random(0 to 5 + 10 x level - 1) + 3 x level, doubled for treasure enchantments, capped at 64. Each time the book also needs 1 Book.

Mason
- L1: 10 Clay Balls for 1 Emerald (U16, X2); 1 Emerald for 10 Bricks (U16).
- L2: 20 Stone for 1 Emerald (X10); 1 Emerald for 4 Chiseled Stone Bricks (X5), all U16.
- L3: 16 Granite, Andesite, or Diorite for 1 Emerald (U16, X20); 1 Emerald for 4 Dripstone Block, Polished Andesite, Polished Diorite, or Polished Granite (U16, X10).
- L4: 12 Quartz for 1 Emerald (X30); 1 Emerald for 1 Terracotta or Glazed Terracotta of any one of 16 colours (U12, X15). Pick 2 of 33.
- L5: Quartz Pillar or Quartz Block for 1 Emerald (U12, X30).

Shepherd
- L1: 18 White, Brown, Gray, or Black Wool for 1 Emerald (U16, X2); Shears 2 Emeralds.
- L2: 12 dye (White, Gray, Black, Light Blue, Lime) for 1 Emerald (U16, X10); 1 Emerald for 1 Wool or 4 Carpets of any colour (U16, X5). Pick 2 of 37.
- L3: 12 dye (Yellow, Light Gray, Orange, Red, Pink) for 1 Emerald (U16, X20); 3 Emeralds for a Bed of any colour (U12, X10). Pick 2 of 21.
- L4: 12 dye (Brown, Purple, Blue, Green, Magenta, Cyan) for 1 Emerald (U16, X30); 3 Emeralds for a Banner of any colour (U12, X15). Pick 2 of 22.
- L5: 2 Emeralds for 3 Paintings (U12, X30).

Toolsmith
- L1: 15 Coal for 1 Emerald (U16, X2); Stone Axe, Shovel, Pickaxe, or Hoe for 1 Emerald (U12, M0.2).
- L2: 4 Iron Ingots for 1 Emerald (X10); Bell 36 Emeralds (X5, M0.2).
- L3: 30 Flint for 1 Emerald (X20); enchanted Iron Axe 1 Emerald, Shovel 2 Emeralds, Pickaxe 3 Emeralds (U3, X10, M0.2); Diamond Hoe 4 Emeralds (U3, X10, not enchanted).
- L4: Diamond for 1 Emerald (X30); enchanted Diamond Axe 12 Emeralds, Shovel 5 Emeralds (U3, X15).
- L5: enchanted Diamond Pickaxe 13 Emeralds (U3, X30).

Weaponsmith
- L1: 15 Coal for 1 Emerald (U16, X2); Iron Axe 3 Emeralds; enchanted Iron Sword 2 Emeralds (U12, M0.2).
- L2: 4 Iron Ingots for 1 Emerald (X10); Bell 36 Emeralds (X5).
- L3: 24 Flint for 1 Emerald (X20).
- L4: Diamond for 1 Emerald (X30); enchanted Diamond Axe 12 Emeralds (U3, X15).
- L5: enchanted Diamond Sword 8 Emeralds (U3, X30).

## 7.12 The Wandering Trader

### 7.12.1 Visiting rules

- Every 1,200 ticks (1 minute) a check runs. A spawn delay counts down from 24,000 ticks (20 minutes). When it expires it resets and the spawn chance is raised by 25 (limited to 25 through 75); a random number from 0 to 99 not exceeding that percentage triggers an attempt, and a successful spawn resets the chance to 25. The game rule for wandering trader spawning must be on.
- An attempt picks a random player, proceeds only with a 1 in 10 chance, aims near the closest bell (meeting point) within 48 blocks of that player, or else the player, looks for a free spot within 48 blocks (up to 10 tries, with room for 1 by 2 by 1), and refuses biomes in the no-trader list (only the void). On success: the trader appears with up to 2 Trader Llamas (placed within 4 blocks and leashed to the trader), a despawn delay of 48,000 ticks (40 minutes), and a home radius of 16 blocks.
- The trader may drink a potion (invisibility) to vanish and drinks milk to reappear (inferred from items and sounds); it flees from zombies, illagers, and other hostile mobs.

### 7.12.2 Offers

On spawning, the trader receives 9 offers: 2 from the buying pool, 5 from the common pool, and 2 from the uncommon pool, drawn at random without repeats. Offers default to 4 uses when no number is given; price multiplier 0.05 (0.2 for the pickaxe). Trades give 3 to 6 experience orbs like villager trades.

Buying pool (the trader pays Emeralds; 2 uses each): Water Bottle for 1 Emerald; Water Bucket for 2; Milk Bucket for 2; Fermented Spider Eye for 3; 4 Baked Potatoes for 1; Hay Block for 1.

Common pool (78 offers, price in Emeralds):
- 16 dyes, 3 dye for 1 Emerald (U12).
- Tropical Fish Bucket 3, Pufferfish Bucket 3 (U4); Sea Pickle 2 (U5); Slime Ball 4 (U5); Glowstone 2 (U5); Nautilus Shell 5 (U5).
- Fern 1 (U12); Sugar Cane 1 (U8); Pumpkin 1 (U4); Kelp 3 (U12); Cactus 3 (U8).
- Flowers 1 each (U12): Dandelion, Poppy, Allium, Azure Bluet, Red Tulip, Orange Tulip, White Tulip, Pink Tulip, Oxeye Daisy, Cornflower; Blue Orchid 1 (U8); Lily of the Valley 1 (U7); Open Eyeblossom 1 (U7).
- Seeds 1 each (U12): Wheat, Beetroot, Pumpkin, Melon.
- Saplings for 5 Emeralds (U8): Acacia, Birch, Dark Oak, Jungle, Oak, Spruce, Cherry, Pale Oak, Poplar, and Mangrove Propagule.
- Coral Blocks 3 each (U8): Brain, Bubble, Fire, Horn, Tube.
- 3 Vines, 3 Pale Hanging Moss, 3 Brown Mushrooms, 3 Red Mushrooms for 1 Emerald (U4); 5 Lily Pads for 1 (U2); 2 Small Dripleaf for 1 (U5); 8 Sand for 1 (U8); 4 Red Sand for 1 (U6); 2 Pointed Dripstone for 1 (U5); 2 Sulfur Spikes for 1 (U5); 2 Rooted Dirt for 1 (U5); 2 Moss Blocks for 1 (U5); 2 Pale Moss Blocks for 1 (U5).
- Wildflowers 1 (U12); Tall Dry Grass 1 (U12); Firefly Bush 3 (U12); Golden Dandelion 2 (U12); Name Tag 1 (U5); 3 Shelf Mushrooms for 1 (U12).

Uncommon pool (16 offers):
- Packed Ice 1 (U6); Blue Ice 6 (U6); 4 Gunpowder for 1 (U2); 3 Podzol for 3 (U6).
- 8 Logs for 1 Emerald (U4) of Acacia, Birch, Dark Oak, Jungle, Oak, Spruce, Cherry, Mangrove, Pale Oak, or Poplar.
- Enchanted Iron Pickaxe for 1 Emerald (U1, M0.2); a Potion of long Invisibility for 5 Emeralds (U1).

## 7.13 Unverified

- Exact experience orb amount released from furnaces (fractional rounding rule) was not read from the program; standard randomised rounding is assumed (inferred).
- Whether an enchanted equipment trade's price grows with the enchantment level (base count shown plus level) is inferred from the presence of an additional-cost setting; the exact sum is not confirmed.
- The enchanted-book trade price formula's first term (2 plus random) was read from constants, but the level range for the random enchantment (1 to maximum) is inferred.
- The grid repair rule for enchantments (curses carried, others dropped) is partly inferred; map extension ("surrounded by paper"), firework rocket limits (1 to 3 gunpowder, up to 7 stars), and the Grindstone book-to-book conversion are inferred.
- The villager level-up timing (immediate after trade) and the villager reputation total formula are inferred from program structure.
- The Wandering Trader's invisibility potion and milk behaviour, and its flight behaviour from monsters, are inferred from item and class references.
- Splash and lingering effect scaling is in the effects section and not confirmed here.
- The Crafter block uses the same recipes (inferred).


# 8 Creatures, Non-Creature Entities, Spawning, and Vehicles

This section describes every living creature, every non-living entity (dropped items, projectiles, vehicles, decorations), and the rules that bring them into the world and remove them again. Player-specific behaviour and combat damage math are covered elsewhere. Everything here is stated for game version 26.3.

## 8.1 Foundations

### 8.1.1 Time units

The game simulates 20 ticks per second (1,200 ticks per minute, 24,000 ticks per in-game day). Every duration below is given in ticks first, with seconds in parentheses where useful (ticks divided by 20).

### 8.1.2 Entity categories used by spawning

Every entity type belongs to one of eight spawn categories. The category decides the population cap, whether the creature is "friendly", whether it is persistent, and how far from a player it may live before being removed.

| Category | Cap per area unit | Friendly | Persistent | Remove-at-distance |
|---|---|---|---|---|
| Monsters | 70 | no | no | 128 blocks |
| Creatures (land animals, villagers, traders) | 10 | yes | yes | 128 blocks |
| Ambient (bats) | 15 | yes | no | 128 blocks |
| Axolotls | 5 | yes | no | 128 blocks |
| Underground water creatures (glow squid) | 5 | yes | no | 128 blocks |
| Water creatures (squid, dolphin, nautilus) | 5 | yes | no | 128 blocks |
| Water ambient (fish) | 20 | yes | no | 64 blocks |
| Miscellaneous (items, vehicles, projectiles, golems, and so on) | no cap | yes | yes | not spawned naturally |

For every category the "safe" distance is 32 blocks: inside it a creature is never removed for distance.

### 8.1.3 Attributes

Creature statistics are expressed through attributes. Defaults when a creature does not override them: maximum health 20, movement speed 0.7 (almost every creature overrides this), attack damage 2, follow range (the distance within which a creature notices and chases targets) 32 for the base attribute but 16 for ordinary mobs (set by the common mob template), step height 0.6, gravity 0.08, safe fall distance 3, interaction range 3. Movement speed is a per-tick attribute value, not blocks per second; 0.25 is a typical zombie-like walk. The attack damage, health, speed and follow range of every creature are listed in the roster below.

### 8.1.4 Peace and difficulty

On Peaceful difficulty every monster that is not marked as allowed in peaceful is removed during its despawn check, and several spawn rules refuse to spawn on Peaceful. Creatures not allowed in Peaceful: Blaze, Bogged, Breeze, Cave Spider, Creaking, Creeper, Drowned, Elder Guardian, Enderman, Endermite, Evoker, Ghast, Giant, Guardian, Husk, Illusioner, Magma Cube, Parched, Phantom, Piglin Brute, Pillager, Ravager, Silverfish, Skeleton, Slime, Spider, Stray, Vindicator, Witch, Wither, Wither Skeleton, Zoglin, Zombie, Zombie Villager, Zombified Piglin, Warden (the Piglin, Shulker, Vex and Ender Dragon are allowed).

## 8.2 Natural spawning

### 8.2.1 When and where spawning is attempted

Natural spawning runs once per tick for every chunk within range of a player. For each spawn category a population count is compared with a cap. The cap equals the category cap from the table above multiplied by the number of spawnable chunks (chunks near any player) and divided by 289 (17 by 17). A second, per-player cap is also enforced so that one player's surroundings cannot be filled by another's share. Monsters and aquatic creatures are attempted every tick; the Creatures category (land animals) is attempted only once every 400 ticks (20 seconds) of game time, and only when spawning of friendly creatures is permitted. Creatures also spawn when chunks are first generated (see 8.2.7).

### 8.2.2 Packs and positions

For one category in one chunk the game picks a random column and tries up to 3 packs. For each pack:

1. A starting position is chosen at the random column, at a random height inside the chunk. If the starting block is an opaque solid block (conducts redstone), the attempt is abandoned.
2. A group size is rolled up to ceil(random number from 0 to 1 times 4), that is 1 to 4 individual tries per pack. Each try moves the position by a random offset of (0 to 5) minus (0 to 5) blocks on each horizontal axis (so within 5 blocks, bell shaped).
3. The position must be within range of a player and at least 24 blocks (squared distance more than 576) away from the nearest player. It must also not be within 24 blocks of the world spawn point (when in the same dimension).
4. On the first try of a pack a spawn entry is chosen by weight from the biome's list for that category (or from a structure's list if the position is inside a structure that overrides spawning; see 8.2.6). The entry's group size (count) is rolled and limits how many are spawned.
5. The position is checked against the entity's placement rules (8.2.4). A mob is built, placed facing a random direction, and checked for collisions and for obstruction. It is finalised (random equipment, variants, baby chance and so on), added to the world, and the loop continues until the entry's own group limit or the creature's maximum cluster size (default 4 per pack; creatures may override) is reached.

### 8.2.3 Light rules

Monster light rule (used by most hostile creatures): spawning fails if the sky light at the spot is greater than a random roll from 0 to 31; then the block light is checked against the dimension's block-light limit (0 in the Overworld and its cave variant, 0 in the End, 15 in the Nether, meaning in the Nether there is no block light restriction); finally the greater of sky or block light (with sky light reduced to a maximum of 10 during a thunderstorm) must be less than or equal to a random roll against the dimension's monster light level. That level is a uniform roll from 0 to 7 in the Overworld, a fixed 7 in the Nether, and a fixed 15 in the End. Spawners and other sources that ignore light skip this check.

Animal light rule: the light at the spot (ignoring sky darkening) must be greater than 8.

### 8.2.4 Placement rules per creature

Placement type: ground-based creatures need a solid floor with free space; water creatures need water; Strider needs lava; some creatures have no floor restriction. Additional per-creature rules (from the game's spawn tables):

**Standard hostile (Zombie, Zombie Villager, Skeleton, Creeper, Spider, Cave Spider, Witch, Enderman, Husk, Zombie Horse, Hoglin wild variants and so on):** monster light rule plus normal mob obstruction rules. Zombified Piglin and Hoglin and Piglin additionally refuse a Nether Wart Block as floor. Ghast: not on Peaceful, and a 1 in 20 chance per attempt. Cave Spider, Silverfish and Endermite also refuse to spawn within 5 blocks of a player when produced by a spawner (Silverfish and Endermite ignore light; Silverfish are mainly spawned by Infested blocks). Pillager (patrol): block light must be 8 or lower, any-light rule otherwise. Stray: must see the sky from the block below, or the block above must be powder snow. Drowned: floor must be water; in a river, 1 in 15 chance; in other biomes 1 in 40 chance; also needs to be deep enough (water at least a few blocks below the sea level surface; exact depth inferred) and dark enough. Guardian: in or just below water, and a 1 in 20 chance to spawn when the sky is visible from below water. Slime: in swamp-type biomes between height 50 and 70 with chance depending on moon brightness and light of 8 or lower; elsewhere it spawns only in designated "slime chunks" (about 1 in 10 chunks) below height 40. Magma Cube: not on Peaceful, any other rule normal. Sulfur Cube uses its own rule.

**Standard animal (Pig, Cow, Sheep, Chicken, Horse, Donkey, Mule, Llama, Mooshroom special rule):** the block below must be a grass block and light above 8. Species-specific floors:

| Creature | Floor blocks allowed |
|---|---|
| Wolf | grass, snow, snow block, coarse dirt, podzol |
| Rabbit | grass, snow, snow block, sand |
| Parrot | grass, air, leaves, logs |
| Goat | grass, stone, snow, snow block, packed ice, gravel |
| Frog | grass, mud, mangrove roots, muddy mangrove roots |
| Fox | grass, snow, snow block, podzol, coarse dirt |
| Camel | any sand block |
| Axolotl | clay (in water) |
| Armadillo | grass, badlands terracotta variants, red sand, coarse dirt |
| Bat | any base stone of the Overworld (stone, andesite, granite, diorite, deepslate, tuff), and the position must be below the surface; light must be low (at or below a random roll; exact roll unverified) and a random coin flip applies when above the surface |
| Polar Bear | in most biomes the animal rule; in frozen ocean types ice is also allowed |
| Turtle | on sand at or just above sea level with enough light |
| Ocelot | jungle only, plus a height condition; has a 1 in 3 style random check (inferred) |
| Strider | in lava with air above |
| Fish and squid | water at the spot, air above water not required for squid; surface fish only between 13 blocks below sea level and sea level; Glow Squid only when at least 33 blocks below sea level and light 0 |
| Nautilus | at least 25 blocks below sea level up to sea level with water below |
| Tropical Fish | in water, surface rule, or any height in lukewarm cave biomes |
| Mooshroom | needs a mycelium floor (inferred) |

### 8.2.5 Biome spawn tables

All weights are relative within a category in a biome. "Group" is the count rolled for each pack. Where a list says "all", it means every Overworld biome except the ones noted.

**Ambient:** Bat weight 10, group 8, in every Overworld biome except the Deep Dark, and the Nether and End biomes.

**Monsters common to almost all Overworld biomes (53 biomes):** Spider weight 100 group 4; Zombie weight 95 group 4 (90 in plains, savanna, savanna plateau, windswept savanna, snowy plains, sunflower plains; 100 in old growth pine taiga; 19 in desert); Zombie Villager weight 5 group 1 (1 in desert, 25 in old growth pine taiga); Skeleton weight 100 group 4; Creeper weight 100 group 4; Slime weight 100 group 4; Enderman weight 10 group 1 to 4; Witch weight 5 group 1. Plains, savanna, savanna plateau, windswept savanna, snowy plains and sunflower plains also have Zombie Horse weight 5 group 1.

**Biome exceptions:**
- Mushroom Fields: no hostile spawns at all (only Mooshroom and ambient and underground water).
- Desert: Husk weight 80 group 4; Parched weight 50 group 4; Skeleton weight 50; Zombie weight 19; Zombie Villager weight 1; Rabbit weight 12 group 2 to 3; Camel weight 1 group 1.
- Swamp and Mangrove Swamp: Bogged weight 30 group 4; Skeleton weight 70; Slime weight 1 group 1; Frog weight 10 group 2 to 5; Cow/Pig/Sheep/Chicken in swamp.
- Snowy Plains and Ice Spikes: Stray weight 80 group 4; Skeleton weight 20; Rabbit weight 10 group 2 to 3; Polar Bear weight 1 group 1 to 2 (also in frozen ocean and deep frozen ocean).
- Dripstone Caves: Drowned weight 95 group 4.
- River: Drowned weight 100 group 1; Frozen River: Drowned weight 1 group 1. Oceans (all warm, lukewarm, cold, frozen, deep variants): Drowned weight 5 group 1.
- Sulfur Caves: Sulfur Cube weight 100 group 2 to 4; Zombie 50 group 2; Skeleton 50 group 2; Creeper 50 group 2; Cave Spider 20 group 1; Slime 25 group 1; Enderman 10 group 1; Witch 1; Zombie Villager 5.
- Nether Wastes: Ghast weight 50 group 4; Zombified Piglin weight 100 group 4; Magma Cube weight 2 group 4; Enderman weight 1 group 4; Piglin weight 15 group 4; Strider weight 60 group 1 to 2.
- Soul Sand Valley: Skeleton weight 20 group 5; Ghast weight 50 group 4; Enderman weight 1 group 4; Strider weight 60 group 1 to 2. Special spawn cost limit: Enderman, Ghast, Skeleton and Strider each have a charge of 0.7 and a energy budget of 0.15 (a crowding limit, so the biome is less dense).
- Basalt Deltas: Ghast weight 40 group 1; Magma Cube weight 100 group 2 to 5; Strider weight 60 group 1 to 2.
- Crimson Forest: Zombified Piglin weight 1 group 2 to 4; Hoglin weight 9 group 3 to 4; Piglin weight 5 group 3 to 4; Strider weight 60 group 1 to 2.
- Warped Forest: Enderman weight 1 group 4 (charge 1.0, energy budget 0.12); Strider weight 60 group 1 to 2.
- The End (all five end biomes): Enderman weight 10 group 4.

**Creature (land animal) tables:**

| Creature | Weight and group | Biomes |
|---|---|---|
| Sheep | 12, group 4 | Plains, sunflower plains, forest-type, taiga-type, savanna-type, jungle-type, swamp, badlands-type, windswept-type (25 biomes) |
| Pig | 10, group 4 | same 25 biomes |
| Chicken | 10, group 4 | same 25 biomes (also appears in bamboo jungle and jungle, sparse jungle more than once) |
| Cow | 8, group 4 | same 25 biomes |
| Sheep (cherry and meadow) | 2, group 2 to 4 | Cherry Grove, Meadow |
| Pig (cherry grove) | 1, group 1 to 2 | Cherry Grove |
| Rabbit | 2 (group 2 to 6) cherry grove and meadow; 4 (2 to 4) dappled forest; 4 (2 to 3) flower forest, taigas, snowy slopes; 8 (2 to 3) grove; 10 (2 to 3) ice spikes and snowy plains; 12 (2 to 3) desert | |
| Horse | 5, group 2 to 6 plains and sunflower plains; 1, group 2 to 6 savanna types | |
| Donkey | 1, group 1 to 3 plains and sunflower plains; 1 group 1 to 2 meadow; 1 group 1 savanna types | |
| Llama | 8 group 4 savanna plateau; 5 group 4 to 6 windswept forest, windswept hills, windswept gravelly hills | |
| Wolf | 5 group 4 forest; 1 group 1 grove; 8 group 4 in the four taiga types (taiga, snowy taiga, old growth pine and spruce); 8 group 4 to 8 savanna plateau; 8 group 2 to 4 sparse jungle; 2 group 4 to 8 wooded badlands | |
| Fox | 8 group 2 to 4 in the four taiga types; 4 group 2 to 4 dappled forest and grove | |
| Goat | 5 group 1 to 3 frozen peaks, jagged peaks, snowy slopes | |
| Mooshroom | 8 group 4 to 8 | Mushroom Fields |
| Panda | 80 group 1 to 2 bamboo jungle; 1 group 1 to 2 jungle | |
| Parrot | 40 group 1 to 2 | Jungle, Bamboo Jungle |
| Ocelot (monster category entry) | 2 group 1 (bamboo jungle) and 2 group 1 to 3 (jungle) | |
| Armadillo | 6 group 1 to 2 badlands types; 10 group 2 to 3 savanna types | |
| Turtle | 5 group 2 to 5 | Beach |
| Frog | 10 group 2 to 5 | Swamp, Mangrove Swamp |
| Camel | 1 group 1 | Desert |
| Polar Bear | 1 group 1 to 2 | Snowy Plains, Ice Spikes, Frozen Ocean, Deep Frozen Ocean |
| Strider | 60 group 1 to 2 | all five Nether biomes (Nether Wastes, Soul Sand Valley, Basalt Deltas, Crimson Forest, Warped Forest) |
| Cat | spawned by structures only (see 8.2.6 and 8.2.8) | |

**Water:**
- Squid: weight 3 group 1 to 4 (cold ocean, deep cold ocean); 1 group 1 to 4 (frozen ocean, deep frozen ocean, ocean, deep ocean); 2 group 1 to 4 (rivers); 8 group 1 to 4 (deep lukewarm); 10 group 1 to 2 (lukewarm); 10 group 4 (warm ocean).
- Dolphin: weight 2 group 1 to 2 (lukewarm, deep lukewarm, warm); 1 group 1 to 2 (ocean, deep ocean).
- Nautilus: weight 2 group 1 (cold, deep cold, frozen, deep frozen oceans); weight 5 group 1 (ocean, deep ocean, lukewarm, deep lukewarm, warm).
- Cod: weight 15 group 3 to 6 (cold ocean, deep cold ocean, lukewarm ocean); 8 (deep lukewarm); 10 (ocean, deep ocean).
- Salmon: weight 15 group 1 to 5 (cold, deep cold, frozen, deep frozen oceans); weight 5 (rivers).
- Pufferfish: weight 5 group 1 to 3 (lukewarm, deep lukewarm); 15 (warm ocean).
- Tropical Fish: weight 25 group 8 (lukewarm, deep lukewarm, warm oceans, lush caves, mangrove swamp).
- Axolotl: weight 10 group 4 to 6 in Lush Caves (axolotl category).
- Glow Squid: weight 10 group 4 to 6 in every biome except the Nether, End, and a few others (underground water category).

### 8.2.6 Structure-bound spawn lists

Some structures replace the biome's list inside their volume.
- Nether Fortress (per structure piece): Blaze weight 10 group 2 to 3; Zombified Piglin weight 5 group 4; Wither Skeleton weight 8 group 5; Skeleton weight 2 group 5; Magma Cube weight 3 group 4. Only the monster category is overridden.
- Ocean Monument (whole bounding box): Guardian weight 1 group 2 to 4; all axolotls and underground water creatures are blocked.
- Pillager Outpost (whole box): Pillager weight 1 group 1.
- Swamp Hut (piece): Cat weight 1 group 1 in the creature category; Witch weight 1 group 1 in the monster category.
- Ancient City and Trial Chambers: every category's spawn list is emptied (nothing spawns naturally there).

### 8.2.7 Spawns at world creation

When a chunk is first generated, animals appear in groups according to the biome's creature list and a per-biome "creature probability" (default 0.1 chance per chunk; Badlands and Eroded Badlands 0.03; Wooded Badlands 0.04; Snowy Plains and Ice Spikes 0.07). These creatures are created with the world-generation reason.

### 8.2.8 Special spawners

- **Phantoms:** each player in a world with sky light, standing at or above sea level and under open sky, is checked every 60 to 119 ticks (a random 60 plus a roll up to 60, plus 20). The check passes only if the sky is dark, the local difficulty is harder than a random value from 0 to 3, and the player's time since last rest, rolled up to a day length of 24,000 ticks, is 72,000 ticks (three days) or more. A group of 1 plus a random number up to the difficulty value is placed 20 to 34 blocks above the player and 10 to 20 blocks away horizontally, in empty space. Disabled by the phantom spawning rule.
- **Wandering Trader:** attempted every 1,200 ticks (a minute); a timer counts a 24,000-tick day; the chance starts at 25 percent and rises by 25 each day to a maximum of 75 percent; when the roll succeeds the trader appears within 48 blocks of a random player at a spot, after 10 attempts to find one. One llama pair (two Trader Llamas) is leashed to it. The trader disappears after 48,000 ticks (40 minutes) if not interacting. Disabled by the trader spawning rule.
- **Pillager patrols:** every 12,000 ticks (10 minutes) when spawning patrols is allowed; 24 to 48 block offset from a random player; at night or day not distinguished (inferred); leader plus members; disabled in Mushroom Fields.
- **Cats:** every 1,200 ticks the game may place a Cat in a village (within 48 blocks) if village beds and enough population exist, and in swamp huts (within 16 blocks).
- **Zombie reinforcements:** a damaged Zombie may call up to 50 attempts for a new Zombie within a ring of 7 to 40 blocks, scaled by the reinforcement attribute (zombies carry a base chance of 0; Zombified Piglin has its own). A newly created Zombie has a 5 percent chance of being a leader (more reinforcement chance and extra health).
- **Skeleton Horse trap:** a Skeleton Horse can be struck by lightning when a player approaches within range; it spawns four skeletons riding horses (inferred from the game's "skeleton trap" behaviour).
- **Mob spawners and trial spawners** are covered in the structures section.

### 8.2.9 Despawn rules

Each tick a creature may run a despawn check. If it is persistent (has a name tag, carries a picked-up item, was leashed or is flagged as such) it is never removed. Otherwise, with a player present: farther than 128 blocks it is removed immediately; between 32 and 128 blocks, if it has done nothing for more than 600 ticks (30 seconds), it has a 1 in 800 chance per tick of being removed. Within 32 blocks the idle timer resets. Land animals (the Creatures category) are "persistent" for distance purposes and normally do not despawn. Water ambient creatures use a 64 block removal distance. Drowned, Zombies carrying items and similar "pick up loot" creatures become persistent when they pick something up.

### 8.2.10 Spawn items

Almost every creature type has a Spawn Egg in the creative inventory: 88 eggs exist in this version, covering Allay, Armadillo, Axolotl, Bat, Bee, Blaze, Bogged, Breeze, Camel, Camel Husk, Cat, Cave Spider, Chicken, Cod, Copper Golem, Cow, Creaking, Creeper, Dolphin, Donkey, Drowned, Elder Guardian, Ender Dragon, Enderman, Endermite, Evoker, Fox, Frog, Ghast, Glow Squid, Goat, Guardian, Happy Ghast, Hoglin, Horse, Husk, Iron Golem, Llama, Magma Cube, Mooshroom, Mule, Nautilus, Ocelot, Panda, Parched, Parrot, Phantom, Pig, Piglin, Piglin Brute, Pillager, Polar Bear, Pufferfish, Rabbit, Ravager, Salmon, Sheep, Shulker, Silverfish, Skeleton, Skeleton Horse, Slime, Sniffer, Snow Golem, Spider, Squid, Stray, Strider, Sulfur Cube, Tadpole, Trader Llama, Tropical Fish, Turtle, Vex, Villager, Vindicator, Wandering Trader, Warden, Witch, Wither, Wither Skeleton, Wolf, Zoglin, Zombie, Zombie Horse, Zombie Nautilus, Zombie Villager, and Zombified Piglin. Eggs spawn the creature with the "spawn egg" reason, which ignores light and biome rules. Buckets of Axolotl, Tadpole, fish, Sulfur Cube capture the living creature.

### 8.2.11 Relevant game rules

Spawn mobs (master switch for natural spawning), Spawn monsters, Spawn phantoms, Spawn pillager patrols, Spawn Wandering Traders, Spawn Wardens, Enable spawner blocks, Maximum entity cramming (default 24; entities pushed in a crowd take damage above this count), Allow destructive mob actions, Minecart max speed (default 8, range 1 to 1000), Universal anger and Forgive dead players.

## 8.3 Creature roster

The tables give health (in half-heart points: 2 points is one heart), movement speed attribute, attack damage, and follow range. "Default" means the common template value (see 8.1.3). Entries marked (variable) are rolled when the creature is created.

### 8.3.1 Passive land animals

| Creature | Health | Speed | Attack | Follow | Notes |
|---|---|---|---|---|---|
| Pig | 10 | 0.25 | none | 16 | Rideable with saddle and carrot on a stick |
| Cow | 10 | 0.2 | none | 16 | milk with a bucket |
| Mooshroom | 10 | 0.2 | none | 16 | red or brown; mushroom stew with a bowl |
| Sheep | 8 | 0.23 | none | 16 | 16 colors, shearing, eats grass |
| Chicken | 4 | 0.25 | none | 16 | lays eggs; slow falls |
| Rabbit | 3 | 0.3 | 3 | 16 | jumps; flees at speed multiplier 2.2 |
| Horse | 53 base (variable, see below) | 0.225 base (variable) | none | 16 | jump strength 0.7 base; fall damage halved |
| Donkey / Mule | variable | 0.175 | none | 16 | jump 0.5; chest slot |
| Llama / Trader Llama | variable | about 0.175 | spit | 16 | strength 1 to 5 |
| Skeleton Horse / Zombie Horse | 15 / 25 | 0.2 / default | none | 16 | undead; Zombie Horse is a monster category |
| Camel | 32 | 0.09 | none | 16 | jump 0.42, step height 1.5, dash cooldown 55 ticks |
| Armadillo | 12 | 0.14 | none | 16 | scared by moving entities within 7 blocks horizontal and 2 vertical, checked every 80 ticks, then curls into a ball |
| Goat | 10 | 0.2 | 2 (1 baby) | 16 | rams; 2 percent screaming; 10 percent unihorn |
| Cat | 10 | 0.3 | 3 | 16 | scares Creepers; tamed collar |
| Ocelot | 10 | 0.3 | 3 | 16 | untamed; scared of players unless trusting |
| Wolf | 8 wild, 40 tamed | 0.3 | 4 | 16 | pack, armor via Wolf Armor |
| Fox | 10 | 0.3 | 2 | 32 | safe fall 5; sleeps by day; carries an item |
| Panda | 20 | 0.15 | 6 | 16 | genes, sneezing, rolling |
| Polar Bear | 30 | 0.25 | 6 | 20 | neutral; protects cubs |
| Parrot | 6 | 0.2 (flying 0.4) | 3 (non-lethal imitation) | 16 | flies; dances to jukebox |
| Bee | 10 | 0.3 (flying 0.6) | 2 | 16 | see 8.3.5 |
| Turtle | 30 | 0.25 | none | 16 | slow, lays eggs on the home beach |
| Frog | 10 | 1.0 (jumping) | 10 against small targets | 16 | eats small Slimes and Magma Cubes; safe fall reduced by 5 |
| Tadpole | 6 | 1.0 | none | 16 | grows into a Frog |
| Sniffer | 14 | 0.1 | none | 16 | digs seeds, baby start age 48,000 ticks (20 minutes) |
| Strider | 20 | 0.175 | none | 16 | walks on lava; cold out of lava |
| Allay | 20 | 0.1 (flying 0.1) | 2 (no combat) | 16 | collects the item it is given |
| Axolotl | 14 | 1.0 (water) | 2 | 16 | plays dead for 200 ticks |
| Happy Ghast | 20 | 0.05 (flying 0.05) | none | 16 | rideable by up to 4 |
| Nautilus / Zombie Nautilus | 15 | about 1.1 | 3 | 16 | knockback resistance 0.3 |
| Villager | 20 | 0.5 | none | 16 | trades; see 8.7 |
| Wandering Trader | 20 | default | none | 16 | despawns |
| Copper Golem | 12 | 0.2 | none | 16 | sorts items; ages into a statue |
| Iron Golem | 100 | 0.25 | 15 | 16 | knockback immune; healed 25 by an Iron Ingot |
| Snow Golem | 4 | 0.2 | none (snowballs) | 16 | trail of snow; melts in warm biomes |

Horse stat randomization: a new horse rolls its health, speed and jump strength. Breeding two horses averages the parents' values with a 15 percent cross factor (the exact ranges are not confirmed).

### 8.3.2 Aquatic and ambient

| Creature | Health | Speed | Attack | Notes |
|---|---|---|---|---|
| Cod, Salmon, Pufferfish, Tropical Fish | 3 | swimming | none | school; Pufferfish poisons on contact (puff states: small, medium, full) |
| Squid / Glow Squid | 10 | swimming | none | ink |
| Dolphin | 10 | 1.2 | 3 | air supply 4,800 ticks, moisture 2,400 |
| Bat | 6 | flying | none | hangs under a ceiling |

### 8.3.3 Hostile Overworld creatures

| Creature | Health | Speed | Attack | Follow | Armor | Notes |
|---|---|---|---|---|---|---|
| Zombie | 20 | 0.23 | 3 | 35 | 2 | burns in daylight; breaks doors 10 percent of attempts; baby variant fast |
| Husk | 20 | 0.23 | 3 | 35 | 2 | no burn, hunger effect |
| Drowned | 20 | 0.23 | 3 | 35 | 2 | trident or nautilus shell in hand 3 percent |
| Zombie Villager | 20 | 0.23 | 3 | 35 | 2 | cure 3,600 to 6,000 ticks conversion wait (about 3 to 5 minutes) |
| Skeleton | 20 | 0.25 | arrow | 16 | | shoots every 40 ticks normal, 20 ticks hard; 70/50 when "increased" |
| Stray | 20 | 0.25 | arrow (slowness) | 16 | | |
| Bogged | 16 | 0.25 | arrow (poison) | 16 | | |
| Parched | 16 | 0.25 | arrow (weakness) | 16 | | desert |
| Creeper | 20 | 0.25 | explosion | 16 | | fuse 30 ticks, explosion power 3 (doubled when charged), leaves lingering cloud when it has effects |
| Spider | 16 | 0.3 | 2 | 16 | | climbs; neutral in bright light; 10 percent effect on jockey spawn |
| Cave Spider | 12 | 0.3 | 2 | 16 | | poison bite |
| Enderman | 40 | 0.3 | 7 | 64 | | teleports (up to 32 blocks), hostile when looked at |
| Endermite | 8 | 0.25 | 2 | 16 | | lives at most 2,400 ticks |
| Silverfish | 8 | 0.25 | 1 | 16 | | hides in stone |
| Witch | 26 | 0.25 | potions | 16 | | |
| Slime | size squared | 0.2 + 0.1 times size | equals size | 16 | | see 8.9 |
| Magma Cube | size squared | 0.2 + 0.1 times size | size + 2 | 16 | | fire immune |
| Creaking | 1 | 0.4 | 3 | 32 | | attack interval 40 ticks, activation range 12 blocks |
| Phantom | 20 | flying | size based | 16 | | spawn rule 8.2.8 |
| Guardian | 30 | 0.5 | 6 | 16 | | beam charge 80 ticks |
| Elder Guardian | 80 | 0.3 | 8 | 16 | | mining fatigue curse (interval unverified) |
| Breeze | 30 | 0.63 | 3 | 24 | | wind charges |
| Shulker | 30 | stationary | bullet | 16 | | teleports up to 8 blocks |
| Vex | 14 | flying | 4 | 16 | | summoned by Evoker |
| Giant | 100 | 0.5 | 50 | 16 | | not spawned naturally |

### 8.3.4 Illagers and Nether hostile creatures

| Creature | Health | Speed | Attack | Follow |
|---|---|---|---|---|
| Pillager | 24 | 0.35 | 5 (crossbow) | 32 |
| Vindicator | 24 | 0.35 | 5 | 12 |
| Evoker | 24 | 0.5 | spells | 12 |
| Illusioner | 32 | 0.5 | spells | 18 |
| Ravager | 100 | 0.3 (0.35 attacking) | 12, knockback 1.5 | 32 |
| Piglin | 16 | 0.35 | 5 | 16 |
| Piglin Brute | 50 | 0.35 | 7 | 12 |
| Hoglin | 40 | 0.3 | 6 (0.5 baby) | 16 |
| Zoglin | 40 | 0.3 | 6 | 16 |
| Zombified Piglin | 20 | 0.23 | 5 | 35 |
| Wither Skeleton | 20 | 0.25 | 2 plus wither effect | 16 |
| Blaze | 20 | 0.23 | 6 | 48 |
| Ghast | 10 | flying 0.06 | fireball | 100 |
| Warden | 500 | 0.3 | 30, knockback 1.5 | 24 |

Hoglin infected with Overworld time converts to a Zoglin after 300 ticks (15 seconds). Hoglins and Piglin are not hostile to a player wearing at least one piece of gold armor (Piglin). Piglin dress each armor piece with 10 percent chance, 20 percent baby chance, and carry a sword or crossbow 50/50.

### 8.3.5 Behaviours worth knowing

- **Creeper:** swell begins within about 3 blocks (6 blocks triggers movement), fuse is 30 ticks; cancels if the target leaves range.
- **Enderman:** aggravated by eye contact; stops being angry after at least 600 ticks; teleports randomly or away from damage; cannot be pushed through water.
- **Skeleton family:** hold range for bow attacks, back off when close; strafing.
- **Ghast:** fires a fireball (explosion power 1) every few seconds; a fireball deflected back kills it (damage 1,000 is applied on projectile-deflect kills).
- **Blaze:** fires a three-shot burst of small fireballs, then pauses; takes damage from water and snowballs.
- **Bee:** pollinates flowers (up to 10 crops grown), carries nectar to a hive, sting kills the bee after 1,200 ticks; poison is 10 seconds normal and 18 on hard; hive search distance 20 blocks.
- **Villager:** gossip every 1,200 ticks; needs food threshold 12 to breed; 5 villagers must agree to spawn an Iron Golem within 10 blocks; golem spawn needs sleeping within 24,000 ticks.
- **Warden:** blind, hunts by vibration and smell; anger 35 by default, 10 from projectiles, 20 when hurt, max 150; sonic boom (10 damage); darkness effect on nearby players every 120 ticks within 20 blocks lasting 260 ticks; digs away after 1,200 ticks without a target.
- **Ravager:** stunned for 40 ticks when blocked by a shield; roars.
- **Shulker:** bullet speed 0.15 per tick, follows its target, levitation for 200 ticks (10 seconds).
- **Axolotl:** hunts fish and squid; grants Regeneration to players it helps, up to 2,400 ticks.
- **Camel:** dash cooldown 55 ticks; sit down 40 ticks; stand up 52 ticks.

## 8.4 Variants

- **Cat:** 11 variants: Tabby, Black, Red, Siamese, British Shorthair, Calico, Persian, Ragdoll, White, Jellie, All Black. Selection: cats spawning inside swamp huts become all black; otherwise a variant with a moon-brightness condition (full moon above 0.9) also yields all black; the rest are equal chance.
- **Wolf:** 9 variants with a biome condition: Pale (default), Spotted (savanna types), Snowy (grove), Black (old growth pine taiga), Ashen (snowy taiga), Rusty (jungle types), Woods (forest), Chestnut (old growth spruce taiga), Striped (badlands types). Wild, angry and tamed textures exist for each.
- **Frog:** Temperate (default), Cold (snowy, frozen, grove, deep dark, end biomes), Warm (desert, warm ocean, jungle, savanna, Nether, badlands, mangrove swamp). A Magma Cube killed by a Frog drops a Froglight matching the frog's variant: Ochre (temperate), Verdant (cold), Pearlescent (warm).
- **Pig, Cow, Chicken:** Temperate (default), Cold (snowy and frozen biomes, taiga types, windswept types, cold oceans, stony peaks, End), Warm (desert, jungle, savanna, badlands, Nether, mangrove swamp, warm and lukewarm oceans).
- **Zombie Nautilus:** Temperate and Warm (warm ocean only).
- **Axolotl:** Lucy (pink), Wild (brown), Gold, Cyan, Blue; Blue appears with a 1 in 1,200 chance.
- **Fox:** Red and Snow.
- **Rabbit:** Brown, White, Black, Black and White (splotched), Gold, Salt and Pepper, and the Killer Bunny (attack 8 and armor 8, hostile).
- **Parrot:** Red and Blue, Blue, Green, Yellow and Blue, Gray.
- **Horse:** 7 coats (White, Creamy, Chestnut, Brown, Black, Gray, Dark Brown) times 5 markings (None, White, White Field, White Dots, Black Dots). Llama: 4 coats.
- **Panda:** genes Normal, Lazy, Worried, Playful, Brown, Weak, Aggressive; Weak has less health.
- **Sheep:** 16 dye colors, with biome-dependent spawn odds (white most common; black, gray, light gray, brown less common; pink very rare). Exact weights unverified.
- **Mooshroom:** Red and Brown.
- **Villager:** biome type and profession (see 8.7).
- **Painting:** 50 variants (8.10.8).

## 8.5 Breeding, growth, taming, and riding

### 8.5.1 Breeding

An animal fed its breeding food while an adult and not on cooldown enters Love mode for 600 ticks (30 seconds). Two animals of the same species in Love mode close to each other produce a baby; hearts appear. Both parents then wait 6,000 ticks (5 minutes) before they can breed again. Babies start with age minus 24,000 ticks (20 minutes) and grow up as the age counter reaches zero; feeding a baby shortens the time. Sniffers have a longer childhood (48,000 ticks). Breeding yields a small experience reward (1 to 7). A baby has a base size that shrinks the creature (Fox 0.6, Camel 0.6, Armadillo 0.6, Goat 0.55, Turtle 0.3, Dolphin 0.65, Horse 0.7).

Breeding foods:

| Creature | Food |
|---|---|
| Cow, Mooshroom, Sheep, Goat | Wheat |
| Pig | Carrot, Potato, Beetroot |
| Chicken | Wheat Seeds, Melon Seeds, Pumpkin Seeds, Beetroot Seeds, Torchflower Seeds, Pitcher Pod |
| Rabbit | Carrot, Golden Carrot, Dandelion |
| Horse, Donkey, Mule | Golden Carrot, Golden Apple, Enchanted Golden Apple (breeding); wheat, sugar, hay, apple, carrot also heal or grow (see 8.5.3) |
| Llama, Trader Llama | Wheat, Hay Bale |
| Camel | Cactus |
| Cat, Ocelot | Raw Cod, Raw Salmon |
| Wolf | any meat, fish, Rabbit Stew |
| Parrot | seeds (as chicken) |
| Fox | Sweet Berries, Glow Berries |
| Panda | Bamboo |
| Bee | flowers |
| Frog | Slime Ball |
| Armadillo | Spider Eye |
| Axolotl | Bucket of Tropical Fish |
| Turtle | Seagrass |
| Strider | Warped Fungus |
| Sniffer | Torchflower Seeds |
| Nautilus | fish and buckets of fish |
| Happy Ghast | Snowball |
| Allay | duplicates (cooldown 6,000 ticks; the duplicating item is unverified) |

### 8.5.2 Taming

- **Wolf:** feeding any bone (the tame item) has a 1 in 3 chance per use; a tamed wolf has 40 health, an owner, can sit, takes a collar color from any dye, and wears Wolf Armor (repaired in units of one eighth of its durability with armadillo scutes).
- **Cat and Ocelot:** feed raw fish; an Ocelot becomes a Cat when tamed; trusting ocelots stop fleeing players.
- **Parrot:** seeds tame with a 1 in 10 chance; cookies are lethal poison.
- **Horse, Donkey, Mule, Llama:** repeated riding raises temper up to a maximum of 100 and the animal is tamed when temper passes a random number below the maximum. Feeding raises temper by 3 (wheat, sugar, hay, apple), 5 (golden carrot) or 10 (golden apple).
- **Nautilus and Zombie Nautilus:** tamed with their taming items; Zombie Nautilus converts.
- **Camel:** rideable by two players; dash cooldown 55 ticks; speeds up when sprinting by 0.1 speed.
- **Happy Ghast:** harnessed to carry up to 4 riders.

### 8.5.3 Horse feeding effects

| Item | Health restored | Growth effect (seconds) | Temper |
|---|---|---|---|
| Wheat | 2 | 20 | +3 |
| Sugar | 1 | 30 | +3 |
| Hay Bale | 20 | 180 | +3 |
| Apple | 3 | 60 | +3 |
| Red Mushroom (zombie horse style) | 3 | 0 | +3 |
| Golden Carrot | 4 | 60 | +5 |
| Golden Apple | 10 | 240 | +10 |

### 8.5.4 Mounted movement

Horses move backwards at 25 percent and sideways at 50 percent of their forward speed. Horse family inventories have 3 rows. Camels, Llamas, Donkeys and Mules can carry chests.

## 8.6 Drops and experience

### 8.6.1 General drop behaviour

Loot depends on kill type. Most entries get a bonus per level of the Looting enchantment (an additional 0 to 1 per level for most stackable drops). Entries marked "player only" drop only if the creature was killed by a player (or a tamed pet). A mob on fire when it dies drops the cooked version of food items.

### 8.6.2 Loot by creature

| Creature | Drops |
|---|---|
| Zombie | 0 to 2 Rotten Flesh; rare (2.5 percent, 3.5 percent plus 1 percent per Looting level above the first; player only) one of Iron Ingot, Carrot, Baked Potato; Red Mushroom 0 to 1 if riding a Zombie Horse; Music Disc (lava chicken) if a baby riding a chicken |
| Husk | Rotten Flesh 0 to 2; rare iron, carrot or potato; Rabbit Foot if riding a Camel Husk |
| Drowned | Rotten Flesh 0 to 2; Copper Ingot 11 percent (13 percent with Looting, plus 2 per level; player only) |
| Zombie Villager | Rotten Flesh 0 to 2; rare iron, carrot or potato |
| Zombified Piglin | Rotten Flesh 0 to 1; Gold Nugget 0 to 1; rare Gold Ingot (player only, 2.5 percent) |
| Camel Husk | Rotten Flesh 2 to 3 |
| Zombie Horse | Rotten Flesh 2 to 3 |
| Zombie Nautilus | Rotten Flesh 0 to 3 (player only) |
| Zoglin | Rotten Flesh 1 to 3 |
| Skeleton | Arrow 0 to 2, Bone 0 to 2 |
| Stray | Arrow 0 to 2, Bone 0 to 2, Tipped Arrow of Slowness 0 to 1 (player only) |
| Bogged | Arrow, Bone, Tipped Arrow of Poison (player only) |
| Parched | Arrow, Bone, Tipped Arrow of Weakness (player only) |
| Wither Skeleton | Coal minus 1 to 1, Bone 0 to 2, Wither Skeleton Skull 2.5 percent (3.5 percent plus 1 per level; player only) |
| Skeleton Horse | Bone 0 to 2 |
| Creeper | Gunpowder 0 to 2; a Music Disc if killed by a Skeleton-family attacker |
| Spider | String 0 to 2; Spider Eye minus 1 to 1 (player only) |
| Cave Spider | String 0 to 2; Spider Eye minus 1 to 1 (player only) |
| Enderman | Ender Pearl 0 to 1 |
| Blaze | Blaze Rod 0 to 1 (player only) |
| Breeze | Breeze Rod 1 to 2 (player only, extra per Looting) |
| Ghast | Ghast Tear 0 to 1, Gunpowder 0 to 2, Music Disc (tears) if killed by its own fireball deflected by a player |
| Slime | Slime Ball 0 to 2 (size 1 only; always 1 if a frog killed it) |
| Magma Cube | Magma Cream minus 2 to 1 (size 2 or larger, not by frog); Froglight if killed by a frog |
| Witch | 1 to 3 rolls of Glowstone Dust, Sugar, Spider Eye, Glass Bottle, Gunpowder, Stick (stick twice as likely) 0 to 2 each; Redstone 4 to 8 |
| Evoker | Totem of Undying; Emerald 0 to 1 (player only) |
| Vindicator | Emerald 0 to 1 (player only) |
| Pillager | Ominous Bottle if it was a raid captain (amplifier 0 to 4) |
| Ravager | Saddle |
| Piglin, Piglin Brute, Phantom (membrane, player only), Hoglin | Hoglin: Porkchop 2 to 4, Leather 0 to 1; Phantom Membrane 0 to 1 (player only); Piglin and Piglin Brute drop only equipment |
| Shulker | Shulker Shell 50 percent (56.25 percent plus 6.25 per level) |
| Guardian | Prismarine Shard 0 to 2; Cod or Prismarine Crystals; 2.5 percent fish loot (player only) |
| Elder Guardian | Prismarine Shard 0 to 2; Cod, Prismarine Crystals; Wet Sponge (player only); fish loot; Tide Armor Trim template chance 1 in 5 |
| Warden | Sculk Catalyst |
| Iron Golem | Poppy 0 to 2; Iron Ingot 3 to 5 |
| Snow Golem | Snowball 0 to 15 |
| Copper Golem | Copper Ingot 1 to 3 |
| Pig | Porkchop 1 to 3 |
| Cow, Mooshroom | Leather 0 to 2; Beef 1 to 3 |
| Sheep | Mutton 1 to 2; wool of its color if not sheared |
| Chicken | Feather 0 to 2; Chicken |
| Rabbit | Rabbit Hide 0 to 1; Rabbit 1; Rabbit Foot 10 percent (13 percent plus 3 per level; player only) |
| Horse, Donkey, Mule, Llama, Trader Llama | Leather 0 to 2 |
| Hoglin | see above |
| Polar Bear | Cod (3 in 4) or Salmon 0 to 2 |
| Panda | Bamboo 1 |
| Parrot | Feather 1 to 2 |
| Cat | String 0 to 2 |
| Cod, Salmon, Tropical Fish, Pufferfish | the fish; Bone Meal 5 percent |
| Squid | Ink Sac 1 to 3; Glow Squid: Glow Ink Sac 1 to 3 |
| Dolphin | Cod 0 to 1 |
| Turtle | Seagrass 0 to 2 (rare), Bowl when killed by lightning |
| Strider | String 2 to 5 |
| Nautilus | Nautilus Shell 5 percent (6 percent plus 1 per level; player only) |
| Allay, Armadillo (scute from shedding), Axolotl, Bat, Bee, Camel, Creaking, Endermite, Fox, Frog, Goat, Happy Ghast, Illusioner, Ocelot, Silverfish, Sniffer, Tadpole, Villager, Wandering Trader, Wolf, Vex, Giant, Piglin, Wither (a Nether Star is dropped by special rule) | no standard loot table drops |

### 8.6.3 Experience

When killed by a player (or other eligible source) a creature drops Experience Orbs equal to its reward: the monster default is 5, babies of animals reward less, animals reward 1 to 3 when not a baby (inferred). Exceptions: Blaze, Breeze, Evoker, Guardian and Elder Guardian: 10; Piglin Brute and Ravager: 20; Endermite, Vex and Magma Cube: 3; Creaking: 0; Slime: equals size; Wither: 50; Ender Dragon: 12,000 on the first defeat and 500 afterwards; Zombie baby 12 (2.5 times 5, rounded down); Chicken Jockey 10. A creature that has equipment adds a small amount per equipped item (inferred).

## 8.7 Trading

### 8.7.1 Villager trade structure

Each profession has five levels (Novice, Apprentice, Journeyman, Expert, Master). On reaching a level the villager picks 2 trades from that level's pool (3 for the Librarian's top level). Each trade has a maximum number of uses before it needs a restock; discounts come from reputation (up to 20 percent for the listed discount). Trades give the villager experience (listed as xp below) which unlocks the next level. A villager takes a job site block to become a profession member.

### 8.7.2 Profession trade pools (emerald based)

- **Armorer:** L1 Iron Helmet 5, Chestplate 9, Leggings 7, Boots 4 emeralds (12 uses); L2 Chainmail Leggings 3, Boots 1; L3 Diamond for 1 emerald, Chainmail Helmet 1, Chestplate 4, Shield 5, Lava Bucket for an emerald; L4 enchanted Diamond Leggings 14, Boots 8 (3 uses); L5 enchanted Diamond Chestplate 16, Helmet 8.
- **Butcher:** buys Chicken 14, Porkchop 7, Rabbit 4, Coal 15, Beef 10, Mutton 7, Dried Kelp Block 10, Sweet Berries 10 for 1 emerald; sells Rabbit Stew, Cooked Chicken 8, Cooked Porkchop 5.
- **Cartographer:** sells Map for 7; buys Paper 24 and Glass Pane 11 and Compass 1; sells exploration maps for 8 to 14 emeralds plus a Compass (Jungle Pyramid, Swamp Hut, six village biomes, Ocean Monument 13, Trial Chambers 12, Woodland Mansion 14); sells all 16 dye color Banners for 2, Item Frame 7, Globe banner pattern 8.
- **Cleric:** buys Rotten Flesh 32, Gold Ingot 3, Rabbit Foot 2, Glass Bottle 9, Turtle Scute 4, Nether Wart 22; sells Redstone, Lapis Lazuli, Glowstone 4, Ender Pearl 5, Bottle o' Enchanting 3.
- **Farmer:** buys Wheat 20, Potato 26, Carrot 22, Beetroot 15, Pumpkin 6, Melon 4; sells Bread 6, Apple 4, Pumpkin Pie 4, Cookies 18 for 3, Cake 3, Suspicious Stew, Glistering Melon 3 for 4, Golden Carrot 3 for 3.
- **Fisherman:** buys String 20, Coal 10, Cod 15, Salmon 13, Tropical Fish 6, Pufferfish 4, and boats (Oak, Spruce, Jungle, Acacia, Dark Oak); sells Cod Bucket, Campfire, cooked fish for raw plus 1 emerald, enchanted Fishing Rod 3.
- **Fletcher:** buys Stick 32, Flint 26, String 14, Feather 24, Tripwire Hook 8; sells Arrows 16, Flint for Gravel, Bow 2, Crossbow 3, enchanted Bow or Crossbow, Tipped Arrows.
- **Leatherworker:** buys Leather 6, Flint 26, Rabbit Hide 9, Turtle Scute 4; sells randomly dyed Leather armor (3 to 7 emeralds), Leather Horse Armor 6, Saddle 6.
- **Librarian:** sells Bookshelf 9, Lantern, Glass 4, Clock 5, Compass 4, candles 3, and random Enchanted Books (the price depends on the enchantment); buys Paper 24, Book 4, Ink Sac 5, Writable Book 2. Top-level has 3 trades.
- **Mason:** buys Clay Ball 10, Stone 20, Andesite, Diorite, Granite 16, Quartz 12; sells Brick, Chiseled Stone Bricks, Dripstone, polished stones, all terracotta and glazed terracotta colors, Quartz Block and Pillar.
- **Shepherd:** buys wool in black, brown, gray, white 18; buys dyes 12 each across levels; sells Shears, wool, carpets (4), beds for 3, Painting 3 for 2.
- **Toolsmith:** sells Stone tools, enchanted Iron tools, Diamond Hoe 4, enchanted Diamond tools 5 to 13; buys Coal 15, Flint 30, Diamond.
- **Weaponsmith:** sells enchanted Iron Sword 2, Iron Axe 3, enchanted Diamond Axe 12, enchanted Diamond Sword 8; buys Flint 24, Diamond.
- **Smith (generic):** Coal 15, Bell 36, Iron Ingot 4.

### 8.7.3 Wandering Trader

Offers come from three pools: one "buy" pool of two selling for emeralds (Water Bucket for 2, Milk Bucket for 2, Fermented Spider Eye for 3 emeralds, Baked Potato, Hay Block), a common pool (5 trades picked) and an uncommon pool (2 picked). Items: dyes (3 per emerald), saplings and propagule (5 emeralds), logs (8 per emerald), flowers, mushrooms, corals (3 emeralds), blue ice (6), packed ice, podzol, sand, red sand, moss, kelp, vines, slime ball (4), glowstone (2), name tag 1 emerald, nautilus shell 5 emeralds, sulfur spike, Potion of invisibility 5 emeralds (1 use), enchanted Iron Pickaxe (1 use), fish buckets. Max uses range from 1 to 12 (several have unlimited use).

## 8.8 Boss encounters

### 8.8.1 Wither

- Health 300, armor 4, movement speed 0.6, flying speed 0.6, follow range 40, experience 50, fire immune, drops a Nether Star.
- Creation: 220 ticks (11 seconds) of invulnerability and a growing health bar during which it hovers and cannot attack; at the end it explodes with strength 7 destroying blocks.
- Behaviour: three heads attack independently; ranged attacks launch Wither Skulls (explosive, damage 8 for dangerous ones, effect Wither for 10 seconds on normal, 40 on hard) every 40 ticks at targets within 20 blocks; when it drops to half health it becomes "powered" (a distinct state; its effects are unverified). It destroys most blocks it touches (inferred).
- A boss bar is displayed to players who can see it.

### 8.8.2 Ender Dragon

- Health 200, no armor, fire immune, camera distance 16, size 16 by 8. Rewards 12,000 experience on first kill and 500 later. Drops no loot table items; an exit portal and Dragon Egg (first kill) appear.
- Arena: the fight manages a nest of end crystals on ten tower pillars; every 100 ticks it counts surviving crystals; crystals heal the dragon. Gateway count 20 spaced 96 blocks away. Respawn ritual takes up to 1,200 ticks. The dragon spawns at height 128. The arena covers 8 chunks.
- Phases: Holding Pattern (circling), Strafe Player (fires 5 fireballs), Charge Player (rams), Landing Approach, Landing, Sitting Scanning (idle 100 ticks), Sitting Attacking (roar 40 ticks), Sitting Flaming (breath 200 ticks, 4 attacks), Takeoff, Hover, Death. When sitting it may be hurt for up to 25 percent of its health.
- Death takes 200 ticks of animation then experience pours out.

### 8.8.3 Warden and Elder Guardian

See 8.3.4 and 8.3.5. The Elder Guardian (health 80) is found in Ocean Monuments (placement is covered under structures).

## 8.9 Cube creatures

### 8.9.1 Slime and Magma Cube

Size is a whole number from 1 to 127 (natural spawns up to 4). Health equals size squared; movement speed equals 0.2 plus 0.1 times size; Slimes attack for damage equal to their size; Magma Cubes add 2. Each hop waits a random 10 to 29 ticks. When a Slime or Magma Cube of size greater than 1 dies it splits into 2 to 4 new cubes of half its size. Experience equals size for Slimes. Spawn size: 1, 2 or 4, weighted. Slimes spawn in swamps and slime chunks (8.2.4).

### 8.9.2 Sulfur Cube

A cube-shaped Sulfur Caves creature with health 8, sizes 1 (called Small) and 2, which splits into 2 when killed. It swallows a block item, which sets its archetype. It can pick up an item only after a pickup timer of 100 ticks, searches for dropped items within 8 blocks, follows players holding slime balls (its food, which also speeds growth), can be sheared to eject the block (cooldown 100 ticks), and can be scooped into a bucket. Players can push it with a speed scale of 0.3 (0.16 for vehicles), capped at 0.5.

Archetypes (per absorbed item group), listing knockback resistance change, bounciness, friction change, air drag change and special effects:

| Archetype | Items | Behaviour |
|---|---|---|
| Regular | dirt types, mud, clay, coal block, bone block, concrete powder | knockback minus 1, bounciness 0.5, friction minus 70 percent, air drag minus 90 percent, floats |
| Bouncy | planks, logs, bamboo blocks | bounciness 0.9, air drag minus 99 percent, floats |
| Slow Bouncy | stone, bricks, ores, terracotta, glazed terracotta and other hard blocks | knockback resistance plus 0.4, bounciness 0.6, vertical hit power 0.24 |
| Slow Flat | iron, gold and copper blocks | resistance plus 0.5, bounciness 0.4, friction minus 60 percent |
| Fast Flat | coral blocks, sponge, moss, hay, melon, pumpkin, froglights, resin | bounciness 0.5, friction minus 80 percent, horizontal power 0.9125 |
| Light | wool | bounciness 1.0, air drag plus 80 percent, vertical power 0.18 |
| Fast Sliding | blue ice, packed ice, snow block | resistance plus 0.5, friction minus 95 percent, horizontal power 0.6625 |
| Slow Sliding | mushroom blocks, mycelium, nether wart blocks, shroomlight | resistance plus 0.8, friction minus 95 percent |
| Sticky | honeycomb block | friction plus 100 percent, bounciness 0 |
| High Resistance | soul sand, soul soil | resistance plus 0.7, bounciness 0.2, no friction change |
| Hot | magma block | contact damage 1 to touching entities |
| Explosive | TNT | fuse 120 ticks, power 3, no fire; ignited by fire, flint and steel, fire charge or explosion damage |

Each archetype has its own hit sound, push sound and push sound cooldown (0.5 to 1.0 seconds) and a push sound impulse threshold. Explosion respects the TNT game rule. This mob also appears in a Sulfur Caves biome only.

## 8.10 Non-creature entities

### 8.10.1 Dropped items

An item on the ground has 5 health, falls with gravity 0.04, floats in water (drag 0.99) and sinks slower in lava (0.95), has a 6,000 tick (5 minute) lifetime, and merges with nearby identical stacks within about 0.5 block horizontally up to the stack limit (checked every 40 ticks when stationary). A dropped item has pickup delay 10 ticks (0.5 second) by default; items can be set to never pick up (delay 32,767) or to last forever. Thrown items by players keep the thrower for a short time. They are destroyed by fire, lava, cactus, and explosions. Items spawn with a small random motion (up to 0.2 sideways, 0.2 up).

### 8.10.2 Experience Orbs

Gravity 0.03, lifetime 6,000 ticks, merge radius 0.5 and group limit of 40 per area. Orbs are drawn toward a player within 8 blocks and are collected on touch, repairing Mending items first. The value splits into the largest of 2,477, 1,237, 617, 307, 149, 73, 37, 17, 7, 3 or 1 that fits; icon size grows with these thresholds.

### 8.10.3 Primed TNT and falling blocks

Primed TNT has a default fuse of 80 ticks (4 seconds) and explosion power 4; it is thrown up a little when lit. Falling blocks fall at gravity 0.04, optionally damage entities, and break into drops after 100 ticks outside valid spots (and 600 when aged); their default maximum fall damage is 40.

### 8.10.4 Boats and rafts

There are boats for each wood type (Oak, Spruce, Birch, Jungle, Acacia, Dark Oak, Mangrove, Cherry, Pale Oak, Poplar) and Bamboo Rafts; each has a Chest variant with 27 inventory slots. Size 1.375 by 0.5625. Capacity is 2 riders (1 in a chest variant, leaving room for the chest). Water physics: while in water the boat's horizontal motion is multiplied by 0.9 each tick, 0.45 underwater, 0.9 in air; on land it uses the ground friction (halved for a player pilot). Controls: steering turns 1 degree per tick; forward thrust adds 0.04, reverse adds 0.005 (per tick). Paddle animation 0.3927 radians per tick. A boat floats to the surface with gravity 0.04 and buoyancy. Bubble columns push boats up or drag them down. A boat can be hit; damage of more than 40 or a hit that destroys it drops the boat item. Passengers can only stay in the boat 60 ticks while being ejected on interaction timeouts. Rider's head rotation is limited to 105 degrees.

### 8.10.5 Minecarts

Seven types: Minecart (one rider), with Chest (27 slots), with Furnace (fuel 3,600 ticks per coal-type item, max 32,000), with Hopper (collects items in a 0.5 block radius above), with TNT (fuse 80, explodes when fast), with Monster Spawner, with Command Block. Size 0.7. Movement in the classic behaviour: top speed 0.4 on land and 0.2 in water; the newer behaviour uses the Minecart max speed game rule (default 8, i.e. 0.4 per tick). On powered rails a powered cart gains 0.06 speed; slopes add 0.0078 per tick scaled; off rails the cart slows by 0.5 on ground and 0.95 in the air. Unpowered rails slow the cart; at very low speeds the cart rests. Collisions push carts and entities: other carts are pushed with a factor of 0.8 and the dead zone is 0.1 and so on. Furnace Carts decelerate at 0.8 of speed while powered and move at 0.2 when fuel runs out. A hit of 40 damage (accumulated, decaying) breaks the vehicle; 10 ticks of hurt animation.

### 8.10.6 Projectiles

| Projectile | Speed / gravity / drag | Damage and effects |
|---|---|---|
| Arrow | gravity 0.05, drag 0.99 in air, 0.6 in water | base damage 2 times speed; potion tipped arrows carry effects with lifetime 600 ticks of exposed potion decay; despawns 1,200 ticks (60 seconds) after landing; pierce and critical flags |
| Spectral Arrow | as arrow | Glowing effect for 200 ticks (10 seconds) |
| Trident | gravity 0.05, drag 0.99 in water | damage 8; Loyalty returns it (when owner acceptable), Riptide, Channeling lightning; despawn 1,200 ticks |
| Snowball | gravity 0.03, drag 0.99 | no damage (3 to Blaze); thrown creature effects; Snow Golem uses |
| Egg | gravity 0.03 | 1 in 8 chance to hatch a Chicken, 1 in 32 of four Chickens (inferred from constants 8 and 32) |
| Ender Pearl | gravity 0.03 | teleports the thrower; 5 fall damage on arrival; spawns an Endermite with a small chance; stays loaded 32 ticks of chunk ticket (inferred) |
| Splash and Lingering Potion | gravity 0.05 | splash range 4 blocks (squared 16) horizontal, 2 vertical; strength fades with distance; lingering creates a cloud radius 3 lasting 600 ticks, shrinking 0.5 per tick in radius |
| Bottle o' Enchanting | gravity 0.07 | experience on impact |
| Fireball (Ghast) | accelerates at 0.1; explosion power 1 (hits entity 6) | sets fire |
| Small Fireball (Blaze) | acceleration 0.1 | 5 damage, sets target on fire |
| Wither Skull | speed slower; blue skull is dangerous | 8 damage (5 from normal), Wither effect |
| Dragon Fireball | | leaves a lingering cloud, splash 4 blocks, radius 3, lasting 600 ticks, damage 3 per tick |
| Wind Charge | gravity none | explosion radius 1.2, knockback boost 0.25 jump scale; no damage |
| Breeze Wind Charge | | explosion radius 3.0 |
| Shulker Bullet | speed 0.15 | 4 damage plus Levitation 200 ticks (10 seconds); can be shot down |
| Llama Spit | gravity 0.06 | 1 damage (inferred) |
| Evoker Fangs | | 6 damage; warm-up then bite 14 ticks, lasts 22 ticks |
| Eye of Ender | rises and flies 12 blocks toward a stronghold and drops or breaks (1 in 5 chance to shatter) after 80 ticks | |
| Firework Rocket | thrust 1.15 | explosion damage 5 per shaped star within 5 blocks; burst timing 10+ ticks |
| Fishing Bobber | gravity 0.03 | may hook entities; maximum line life 1,200 ticks |

### 8.10.7 Area effect clouds, lightning, markers, displays

An Area Effect Cloud is 6 by 0.5 blocks and applies potion effects every few ticks to entities inside, shrinking as it works. Lightning Bolt is a short-lived non-saved entity with a 16 block tracking range that sets fire and converts some creatures (Villager to Witch, Pig to Zombified Piglin, Creeper to charged). Markers, Interaction, Block Display, Item Display, Text Display and the Ominous Item Spawner are utility entities with no gameplay health. Cushion is a seat-like decoration entity.

### 8.10.8 Paintings

A Painting hangs on a wall block and has a variant that sets its size in blocks. 50 variants: 1 by 1: Alban, Aztec, Aztec 2, Bomb, Kebab, Meditative, Plant, Wasteland (8); 1 wide by 2 tall: Graham, Prairie Ride, Wanderer (3); 2 wide by 1 tall: Courbet, Creebet, Pool, Sea, Sunset (5); 2 by 2: Baroque, Bust, Earth, Fire, Humble, Match, Skull and Roses, Stage, Void, Water, Wind, Wither (12); 3 by 3: Bouquet, Cavebird, Cotan, Dennis, End Boss, Fern, Owlemons, Sunflowers, Tides (9); 3 wide by 4 tall: Backyard, Pond (2); 4 wide by 2 tall: Changing, Fighters, Finding, Lowmist, Passage (5); 4 wide by 3 tall: Donkey Kong, Skeleton (2); 4 by 4: Burning Skull, Orb, Pigscene, Pointer, Unpacked (5). The hanging entity needs a supportive wall; the placement picks a variant that fits the free space (the "placeable" subset excludes some larger special ones).

### 8.10.9 Item Frames

Item Frame and Glow Item Frame: size 0.75 by 0.75 by 0.0625; holds one item with 8 rotation steps; a map frames a map; drop chance 1 by default; can be fixed or invisible. Right-clicking rotates the item. Breaking the frame drops the frame and the item.

### 8.10.10 Armor Stands

Size 0.5 by 1.975. No health use besides being hit (breaks after a small number of hits; wobble 5 ticks). Flags: small, show arms, no base plate, marker (no hitbox). Slots can be locked from taking or putting items (offset flags 8 and 16). It does not move, has step height 0, is pushable by pistons and is invulnerable to most non-player damage.

### 8.10.11 Leashes and Name Tags

A Lead ties a leashable creature to a player or to a Fence (a Leash Knot entity at 0.375 block height). Tension: elastic starts at 6 blocks; the lead breaks at 12 blocks (the maximum allowed distance is 16); stiffness 0.11 and dampening 0.7. Leashed creatures that are over distance or whose holder disappears drop the lead as an item. Boats and some creatures support four-point leashes. A Name Tag renames a creature and makes it persistent (never despawns).

### 8.10.12 Mannequin

A player-shaped decorative entity, size 0.6 by 1.8 (approx), tracked at 32 blocks.

## 8.11 Unverified

- Exact base ranges and rolling formulas for horse, donkey, mule and llama health, speed and jump strength.
- Sheep color probability weights per climate.
- Spawn-time checks for Bat (date-based rule), Ocelot, Mooshroom, Drowned depth, and Slime moon-phase scaling.
- Egg hatch chances, Ender Pearl details, Llama spit damage, Eye of Ender shatter chance, Firework damage formula, and Splash potion proximity scaling are inferred from constants.
- Wither skull damage and effect durations by difficulty; Wither health regeneration rate and block-destruction rules; whether the powered state changes speed.
- Experience for non-baby animals (1 to 3) and extra experience from equipment.
- Exact Elder Guardian curse range and period.
- Pillager patrol timing (day versus night), patrol size and captain rules.
- Per-player mob cap computation details beyond the global formula.
- Full list of trades per level in the cartographer, librarian and mason professions is grouped by pool directory; whether a trade belongs to a different level through a tag is unconfirmed.
- Tamed Nautilus behaviour, Zombie Nautilus conversion, and Copper Golem behaviour (sorting rules, statue aging) beyond the listed constants (weathering window 504,000 to 552,000 ticks, 0.58 percent statue chance).
- Hoglin feeding item; the Allay duplication item (a duplication cooldown of 6,000 ticks exists).


# 9 The Player: Survival, Experience, Movement, Game Modes, Difficulty, Game Rules, Commands, Advancements, and Statistics

This section describes the avatar that the human controls and the systems that wrap around it: its vital statistics, how they change, how it moves, how it advances, and the administrative controls that change the rules. The simulation runs at 20 ticks per second (one tick is 0.05 seconds); this is confirmed by the statistics display, which converts tick counts to seconds by dividing by 20. All tick and second figures below follow that ratio (for example, 80 ticks is 4 seconds, and one full day of 24,000 ticks is 20 minutes).

## 9.1 Basic Player Attributes

### 9.1.1 Default attribute values

Every player starts from these base values. Items, effects, and enchantments modify them.

| Attribute | Base value | Notes |
|---|---|---|
| Maximum health | 20 points (10 hearts) | Allowed range 1 to 1024 |
| Movement speed | 0.1 | Range 0 to 1024; sprinting adds a 30 percent multiplier on top |
| Sneaking speed factor | 0.3 | Multiplier applied while sneaking; range 0 to 1 |
| Attack damage | 1 | Bare-handed |
| Attack speed | 4 attacks per second | Used for the attack cooldown |
| Luck | 0 | Range -1024 to 1024 |
| Jump strength | 0.42 | Upward launch speed in blocks per tick; range 0 to 32 |
| Gravity | 0.08 blocks per tick squared | Range -1 to 1 |
| Step height | 0.6 blocks | The height of ledge walked up without jumping; range 0 to 10 |
| Safe fall distance | 3 blocks | Range -1024 to 1024 |
| Fall damage multiplier | 1 | Range 0 to 100 |
| Block interaction range | 4.5 blocks | Range 0 to 64 |
| Entity interaction range | 3.0 blocks | Range 0 to 64; creative mode adds 2.0 |
| Underwater mining speed | 0.2 | Fraction of normal digging speed while submerged |
| Oxygen bonus | 0 | Chance-based air saving, see 9.4 |
| Water movement efficiency | 0 | Range 0 to 1 |
| Maximum absorption | 0 | Range 0 to 2048 |
| Waypoint transmit range and receive range | 60,000,000 | Used by the locator bar, see 9.12 |

### 9.1.2 Body sizes (poses)

- Standing: 0.6 wide, 1.8 tall, eye height 1.62.
- Sneaking (crouching): 0.6 wide, 1.5 tall, eye height 1.27.
- Swimming, gliding with wings, and the riptide spin attack: 0.6 wide, 0.6 tall, eye height 0.4.
- Sleeping: a small, low body (about 0.2 tall; inferred).
- Dying: 0.2 by 0.2.

The player must have room for a pose to switch into it; a player under a low ceiling stays crouched or swimming.

### 9.1.3 Hurt timing

A hit starts a 10 tick (0.5 second) hurt animation. The general invulnerability window after taking damage is 20 ticks (1 second); a second hit inside that window only counts for the amount by which it exceeds the first. Death plays out over 20 ticks (1 second) before the body is removed.

## 9.2 Health and Natural Regeneration

Health is measured in points; two points make one heart. Players spawn with 20. Absorption hearts are extra health on top of the maximum that is lost first.

### 9.2.1 Regeneration from food (standard difficulties)

Natural regeneration requires that the rule "Regenerate health" be on (default on) and that the player be hurt. There are two modes, checked in this order each tick:

1. **Saturated fast regeneration.** Conditions: saturation above 0 and hunger at the full 20. A counter increases by one each tick; when it reaches 10 (0.5 seconds), the player heals by (saturation capped at 6) divided by 6, and the same capped saturation amount is added to exhaustion. The counter resets. With saturation of 6 or more this heals 1 point every 10 ticks and costs 6 exhaustion each time.
2. **Normal slow regeneration.** Conditions: hunger at 18 or higher, the player hurt, and the saturated mode not applicable. A counter reaches 80 (4 seconds); the player heals 1 point and 6 exhaustion is added. The counter resets.
3. **Starvation.** If hunger is at 0 the counter runs to 80 and starvation damage may apply, see 9.3.4.
4. If none of the conditions hold, the counter resets to 0.

### 9.2.2 Peaceful regeneration

On the Peaceful difficulty (with the regeneration rule on) the food-based system above is replaced for healing purposes: every 20 ticks (1 second) the player heals 1 point if below maximum and gains 1 saturation (up to 20); every 10 ticks, if the player is not at full hunger, the hunger value rises by one (inferred from the logic that adds to the food value when food is needed). Hunger does not drain on Peaceful.

### 9.2.3 Damage that scales with difficulty

Damage types carry a scaling setting. Some always scale; most scale only when caused by a living non-player attacker; a few never scale (see the damage type table in 9.3.5). For scaling damage the amount is altered by difficulty:

- Peaceful: damage becomes 0 (and the hit is ignored).
- Easy: the smaller of (damage divided by 2, plus 1) and the damage itself.
- Normal: unchanged.
- Hard: damage times 1.5.

### 9.2.4 Invulnerability checks

A player cannot be hurt by: drowning when the "Deal drowning damage" rule is off; falling when "Deal fall damage" is off; fire when "Deal fire damage" is off; freezing when "Deal freeze damage" is off; or any damage in creative or spectator (the invulnerable ability) except the damage types that bypass invulnerability (the void and the kill command). Players in a dying state take no further damage.

## 9.3 Hunger, Saturation, and Exhaustion

### 9.3.1 The three values

- **Hunger (food level):** an integer from 0 to 20. A new player has 20.
- **Saturation:** a decimal from 0 up to the current hunger value (never above 20). A new player has 5.
- **Exhaustion:** a decimal accumulator that is capped at 40.

### 9.3.2 Exhaustion drains saturation, then hunger

Each tick, if exhaustion exceeds 4.0, 4.0 is subtracted from it and one point is removed: first from saturation (by 1, not below 0); if saturation is already 0, hunger drops by 1 (not below 0, and not at all on Peaceful).

### 9.3.3 Exhaustion sources

| Activity | Exhaustion added |
|---|---|
| Walking | 0 |
| Sneaking | 0 |
| Sprinting | 0.1 per metre travelled |
| Swimming | 0.01 per metre |
| Walking underwater (eyes under water) | 0.01 per metre |
| Walking on the water surface | 0.01 per metre |
| Jumping | 0.05 per jump |
| Jumping while sprinting | 0.2 per jump |
| Breaking a block | 0.005 per block |
| Attacking an entity | 0.1 per attack |
| Receiving damage | The damage type's own value (0.1 or 0, see 9.3.5) |
| Natural regeneration | 6 per heal in slow mode; up to 6 in saturated mode (see 9.2.1) |
| Hunger effect | 0.005 per tick, multiplied by (effect level) |

Distance is measured from actual movement each tick, rounded to whole centimetres, and only when the player is not riding a vehicle and has moved more than a trivial amount. Climbing, gliding, and flying add distance statistics but no exhaustion in the movement code. Some enchantments can also add exhaustion on use.

### 9.3.4 Starvation

When hunger is 0, a counter advances each tick; at 80 ticks (4 seconds) starvation damage of 1 point is dealt and the counter resets, provided any of these hold: the difficulty is Hard; or the difficulty is Normal and health is above 1; or health is above 10 (which covers Easy). Result by difficulty: Easy stops starving the player at 10 health (5 hearts); Normal stops at 1 health (half a heart); Hard can kill; Peaceful never starves.

### 9.3.5 Food-related thresholds and eating

- A player can sprint only when hunger is above 6 (that is, 7 or more). Hunger at 6 or lower blocks sprint starts and cancels active sprints.
- Eating adds the food's nutrition to hunger (cap 20) and adds saturation equal to nutrition times the food's saturation modifier times 2 to saturation (cap equal to the new hunger value).
- The standard saturation modifiers for foods are: poor 0.1, low 0.3, normal 0.6, good 0.8, maximum 1.0, supernatural 1.2.
- A player can usually eat only when hunger is below 20; foods marked as always edible bypass this.
- Hunger and saturation are lost on death and reset on respawn (hunger 20, saturation 5).

### 9.3.6 Damage type exhaustion and scaling

Each damage type has an exhaustion value that is added to the victim player's exhaustion when hit, and a difficulty scaling mode.

- Exhaustion 0.1, scales when caused by a living non-player: arrow, cactus, drying out (dehydration), falling anvil, falling block, falling stalactite, fireworks, lightning bolt, mace smash, mob attack, mob attack without aggravation, mob projectile, player attack, spear, spit, sting, thrown object, trident, wind charge, wither skull. Also with a burning effect: campfire, fireball, hot floor, standing in fire, lava, hot sulfur cube, unattributed fireball. Also sweet berry bush (poking effect) and thorns (thorns effect).
- Exhaustion 0.1, always scales with difficulty: bad respawn point (a bed or anchor exploding in the wrong dimension), explosion, player-caused explosion.
- Exhaustion 0, scales when caused by a living non-player: cramming, dragon breath, ender pearl, fall, flying into a wall, generic, generic kill, in wall, indirect magic, magic, out of world, outside the world border, stalagmite, starvation, wither effect. Drowning (drowning effect), freezing (freezing effect) and burning on fire (burning effect) also have exhaustion 0.
- Exhaustion 0, always scales: the sonic boom.

## 9.4 Air Supply and Drowning

- Every creature has a maximum air supply of 300 ticks (15 seconds).
- When the player's eyes are inside water (and not in a bubble column) and the player cannot breathe underwater (no water breathing effect, no gill-type equipment, and not invulnerable), air decreases by 1 each tick. If the oxygen bonus attribute is above 0, each tick has a chance of (bonus divided by (bonus plus 1)) of skipping the loss.
- When air reaches -20 (that is, 20 ticks after hitting 0), air is reset to 0 and the player takes 2 points of drowning damage (1 heart); this repeats every 20 ticks while still submerged.
- Out of water, or with eyes above water, air rises by 4 per tick up to the 300 maximum (full recovery in 75 ticks, about 3.75 seconds).
- A rider is dismounted from a vehicle that cannot be ridden underwater.
- Suffocation inside a solid block deals 1 point per tick of "in wall" damage when not in spectator mode.
- Outside the world border (beyond its safe zone) the player takes border damage once per tick-check: damage per block of distance past the safe zone times the border's damage rate, at least 1 point.

## 9.5 Falling

- When a creature lands, the fall distance is reduced by the safe fall distance (3) and multiplied by the landing block's damage multiplier and the creature's fall damage multiplier; the result is rounded down and applied as that many points of fall damage. So a fall of 4 blocks costs 1 point (half a heart) on ordinary ground, a fall of 23 blocks costs 20 points.
- Players with the ability to fly (creative and spectator) take no fall damage. Creatures in the fall-damage-immune group take none either.
- Falls of 2 or more blocks (landing distance) add to the "distance fallen" statistic.
- Slowing blocks and liquids multiply or cancel the distance (water cancels it; other block effects are covered with blocks).

## 9.6 Movement

### 9.6.1 Gaits

- **Walking:** base speed 0.1 (about 4.3 blocks per second).
- **Sprinting:** +30 percent speed. Requires hunger above 6, not being slowed by using an item, and sneaking off; it can be started by double-tapping forward or holding the sprint control.
- **Sneaking:** speed multiplier 0.3 (applied to the movement), height 1.5; prevents falling off block edges (the player is stopped at the edge when the drop would be larger than the step height), hides the name tag, and reduces vibration detection.
- **Jumping:** launch velocity 0.42 blocks per tick, which clears a little over 1.25 blocks; gravity pulls back at 0.08 blocks per tick squared. Jump boost and honey/slime-like blocks alter this.
- **Climbing:** on ladders, vines and similar climbable blocks the vertical speed is limited to 0.2 blocks per tick (4 blocks per second) upward; sneaking holds position.
- **Swimming:** pressing sprint while in water starts the swim pose when eyes are under or at the surface; the body shrinks to 0.6 tall.
- **Step height:** 0.6 blocks, so slabs, stairs, and carpets are walked onto without jumping.
- **Wings (gliding):** a player wearing wings who is airborne, not in water, and not levitating can begin gliding by pressing jump in the air. During flight the wing item loses durability once every 20 ticks of free flight (an event every 10 ticks, two events per point of damage; inferred). Gliding distance is the "distance by elytra" statistic.
- **Creative and spectator flight:** with the "may fly" ability, double-tapping jump toggles flying. Flying speed is 0.05 base (doubled while sprinting).

### 9.6.2 Movement checks

The server compares reported player movement with expected movement; the rules "Do player movement check" and "Do elytra movement check" (both default on) control whether suspicious movement is corrected. They exist to stop cheats.

## 9.7 Experience

### 9.7.1 Levels and points

Experience is tracked as three linked values: total points earned (capped at about 2.1 billion), the current level, and progress (a fraction from 0 to 1 toward the next level). The points needed to go from level L to L+1 are:

| Level range | Points needed to advance |
|---|---|
| 0 to 14 | 7 + 2 x L |
| 15 to 29 | 37 + 5 x (L - 15) |
| 30 and above | 112 + 9 x (L - 30) |

So reaching level 1 takes 7 points; reaching level 15 takes 315 cumulative points; reaching level 30 takes 1,395 cumulative points. Gaining points adds (points divided by the points needed for the current level) to the progress fraction; whenever progress reaches 1 the level goes up by one, and leftover progress carries over, rescaled to the new level's requirement. Removing points below zero progress steps the level down and gives the previous level's fraction. Adding or removing levels directly clamps the level at 0 (clearing progress and total points when it would go negative).

### 9.7.2 Level-up sound

When a level increase lands on a multiple of 5 and at least 5 seconds (100 ticks) have passed since the last such sound, a level-up sound plays; its volume scales with the level (level divided by 30, capped at full volume above level 30) and is then reduced to 75 percent.

### 9.7.3 Experience orbs

Experience appears in the world as orbs, each carrying a value. A quantity of experience is split into orbs by repeatedly taking the largest value from this ladder that fits: 2477, 1237, 617, 307, 149, 73, 37, 17, 7, 3, 1. Orb behaviour:
- Orbs drift toward the nearest player within 8 blocks, and merge with other orbs within 0.5 blocks (up to 40 orb groups per area are scanned each 20 ticks).
- An orb lasts 6000 ticks (5 minutes) before disappearing.
- Orbs have 5 health and can be destroyed by fire, lava, and explosions.
- When picked up, an orb also repairs items with the mending effect before adding any leftover points to the player.

### 9.7.4 Loss on death

A player who dies drops experience as orbs worth the lesser of (level x 7) and 100 points. No experience is dropped, and the level and progress are kept through respawn, when the "Keep inventory after death" rule is on, or when the player is in spectator mode. Otherwise total points, level, and progress start again at 0 on respawn. The score shown on the death screen is a separate counter (points accumulated by collecting experience), reset on death.

### 9.7.5 Experience command

The experience command (permission level 2) can add or set points or levels on selected players, or query a player's points or levels. Setting points fails if the value exceeds the maximum for the player's current level.

## 9.8 Sleeping and Beds

### 9.8.1 Bed types and their rules

Beds are governed by per-dimension bed rules.

- **Beds (16 colours: white, orange, magenta, light blue, yellow, lime, pink, gray, light gray, cyan, purple, blue, brown, green, red, black):** in the Overworld, a player may sleep only "when dark" (at night or during a thunderstorm) and may always set a respawn point. Each coloured bed is crafted from three wool of the matching colour above three planks (any plank type), or by dyeing a bed.
- **Straw Bed (a hay-based bed, crafted from three hay bales in a row, yielding four):** in the Overworld it can be slept in when dark but never sets a respawn point, and it is destroyed when the sleeper leaves it. It has its own statistic, "Times Slept in a Straw Bed".
- **Nether and The End:** both bed types can neither be slept in nor set a respawn point; using one makes it explode with power 5. The Overworld respawn anchor rule is "works" only in the Nether (see 9.9.3).

### 9.8.2 Conditions to start sleeping

The attempt fails with a message in these cases:
- The player is already asleep or dead (other problem).
- The bed rule forbids sleep at this time: "You can sleep only at night or during thunderstorms" in the Overworld in daytime.
- The bed is too far away (the player must be in range of the bed).
- The bed is obstructed (a block blocks the space above it).
- The bed is occupied.
- Monsters are nearby: any hostile creature that prevents rest inside a box 8 blocks horizontally and 5 vertically around the bed; creative players ignore this check. Message: "You may not rest now; there are monsters nearby".

When setting a spawn is allowed, using the bed sets the respawn point (message "Respawn point set") even if sleeping is refused.

### 9.8.3 Sleeping and skipping the night

- A sleeping player counts toward the sleeping tally; spectators are not counted. The number needed is the greater of 1 and the total (non-spectator) players times the "Sleep percentage" rule divided by 100, rounded up. Default percentage: 100, meaning everyone. A value of 0 or 1 means only one sleeper is needed.
- A player must be asleep for 100 ticks (5 seconds) to count as "deeply" asleep. When the needed number of sleepers is reached and enough of them are deeply asleep, the night is skipped: if the "Advance time of day" rule is on, the clock jumps to the start of the next morning (time 0 of the day cycle); and if the "Update weather" rule is on and it is raining, the weather resets to clear.
- All players are woken, taking 10 ticks (0.5 seconds) to rise.
- If the percentage rule is set above 100, sleeping can never skip the night and the message "No amount of rest can pass this night" appears.
- Chat shows "x/y players sleeping" updates and "Sleeping through this night".
- Sleeping resets the "time since last rest" statistic and, via phantom spawning, the insomnia timer (see the "Spawn phantoms" rule).
- Day length is 24,000 ticks. Marked times: day begins at 1000, noon is 6000, night begins at 13000, midnight is 18000; the wake-up time is 0.

### 9.8.4 Sleeping and spawn points

Right-clicking a coloured bed in the Overworld sets the player's spawn there (and the bed spawn is kept until the bed is missing or obstructed). See 9.9.

## 9.9 Death and Respawning

### 9.9.1 What happens at death

1. The player's death location (dimension and position) is recorded (the recorded last-death location is used by recovery-type items; inferred).
2. Unless the player is in spectator mode, all death loot drops: inventory contents (including armour and offhand) unless "Keep inventory after death" is on; items with the vanishing curse are destroyed instead of dropped (when the rule is off); experience orbs as in 9.7.4.
4. The "deaths" statistic rises by one; the "time since last death" and "time since last rest" statistics reset. Fire is extinguished.
5. A death message is broadcast when "Show death messages" is on.
6. Pearls thrown by the dead player vanish if "Thrown Ender Pearls vanish on death" is on (default on).
7. Angered neutral mobs forget the player if "Forgive dead players" is on (default on).
8. A death screen appears with "You Died!" ("Game Over!" in hardcore), with Respawn, Spectate World (hardcore), and Title Screen choices. With "Respawn immediately" on, the screen is skipped.

### 9.9.2 What is kept on respawn

A normal respawn (not the return from the End credits) gives full health, fresh hunger (20) and saturation (5), and clears status effects. Recipes unlocked, advancements, statistics, game mode, the ender chest contents, and the enchantment seed are kept. With "Keep inventory after death", inventory and experience are kept too. Returning from the End via the credits keeps everything including health, hunger, and effects.

### 9.9.3 Where the player respawns

1. The player's saved respawn point (set by a bed or a respawn anchor) is used if valid:
   - A bed must still exist, be a bed whose rule allows setting a spawn, and have a free standing spot next to it.
   - A respawn anchor must be charged (charge above 0; one charge is consumed when used for respawning unless the spawn was forced), be in a dimension where anchors work (the Nether), and have a free standing spot.
   - A forced respawn point (set by a command) is used without a block check, provided the space is open.
2. If the saved point is invalid or missing, the player receives the message "You have no home bed or charged respawn anchor, or it was obstructed" and respawns at the world spawn point.
3. The world spawn is found within the "Respawn location radius" (default 10 blocks) around the spawn point, picking a safe spot.
4. A respawn anchor holds up to 4 charges, each added by a glowstone block use; at 4 charges using more glowstone does nothing. In the Overworld or End, using an anchor makes it explode (power 5).

### 9.9.4 Hardcore

Hardcore is survival locked to Hard difficulty with one life; on death the player cannot respawn and may only spectate or leave.

## 9.10 Game Modes

There are four modes, internally numbered 0 survival, 1 creative, 2 adventure, 3 spectator. A "default game mode" applies to new players; the player's mode can be changed by command (permission level 2), after which the message "Your game mode has been updated" is shown. A world also remembers the previous mode (used by a toggle).

| Ability | Survival | Creative | Adventure | Spectator |
|---|---|---|---|---|
| May fly | No | Yes | No | Yes (starts flying) |
| Instant block breaking | No | Yes | No | No |
| Invulnerable | No | Yes | No | Yes |
| May build (place/break) | Yes | Yes | No | No |
| Infinite materials | No | Yes | No | No |

- **Survival:** "Explore a mysterious world where you build, collect, craft, and fight monsters." Health, hunger, and every rule apply.
- **Creative:** unlimited resources, free flying, instant block breaking, no damage from monsters; entity reach gets +2. Falling does no damage; creative players do not drop item loot from blocks; the nether portal waiting time is governed by its own rule (default 0 ticks, instant). Creative hotbar items can be copied freely.
- **Adventure:** same as survival, but blocks cannot be freely added or removed. Blocks can only be broken with items that explicitly list them as breakable, and placed only on blocks the item lists as placeable on.
- **Spectator:** "You can look but don't touch." The player flies through blocks, cannot be hurt, takes no hunger, cannot interact with blocks or items, can teleport to or view from the perspective of other entities, and does not count toward sleeping. Chunk generation for spectators follows the rule "Allow spectators to generate terrain" (default on).

Spectators and creative players are exempt from several mob behaviours (monsters ignore them).

## 9.11 Difficulty

Four levels, numbered 0 Peaceful, 1 Easy, 2 Normal, 3 Hard. Set by the difficulty command (level 2); the world can be locked.

| Aspect | Peaceful | Easy | Normal | Hard |
|---|---|---|---|---|
| Hostile mobs | None and only some neutral mobs spawn | Spawn, deal less damage | Spawn, standard damage | Spawn, deal more damage |
| Scaled damage multiplier | 0 | min(d/2 + 1, d) | d | 1.5 x d |
| Hunger | Does not drain | Drains; starvation stops at 5 hearts | Drains; starvation stops at half a heart | Drains; starvation kills |
| Natural healing | 1 point per second | Food-based | Food-based | Food-based |

Hunger depletion on Peaceful never reduces the hunger bar. Locking difficulty makes the world permanently the chosen level.

## 9.12 Game Rules

Game rules are world settings changeable by the game rule command (level 2) without restarting. They are either on/off or whole numbers (some with limits). Rules are grouped into categories: Chat, Drops, Miscellaneous, Mobs, Player, Spawning, and World Updates. Each rule below is given with its default.

### 9.12.1 Player category

| Rule (display name) | Default | Effect |
|---|---|---|
| Deal drowning damage | On | Whether drowning hurts |
| Do elytra movement check | On | Validates glide movement |
| Thrown Ender Pearls vanish on death | On | Pearls disappear when their thrower dies |
| Deal fall damage | On | Fall damage |
| Deal fire damage | On | Fire damage |
| Deal freeze damage | On | Freezing damage (powder snow) |
| Respawn immediately | Off | Skip the death screen |
| Keep inventory after death | Off | Keep items and experience |
| Require recipe for crafting | Off | Only unlocked recipes can be crafted |
| Enable player Locator Bar | On | Shows a bar indicating directions of other players |
| Regenerate health | On | Natural regeneration |
| Do player movement check | On | Server movement validation |
| Player's Nether Portal delay in creative mode | 0 ticks | Time standing in a portal in creative |
| Player's Nether Portal delay in non-creative mode | 80 ticks (4 seconds) | Time standing in a portal in survival |
| Sleep percentage | 100 | Percentage of players that must sleep |
| Enable pvp | On | Players may damage players |
| Respawn location radius | 10 | Size of the spawn search area |
| Allow spectators to generate terrain | On | Spectators load new chunks |

### 9.12.2 Mobs category

| Rule | Default | Effect |
|---|---|---|
| Forgive dead players | On | Angry neutral mobs calm down when the target dies nearby |
| Entity cramming threshold | 24 | Number of crowded entities that causes crush damage (0 disables; inferred) |
| Allow destructive mob actions | On | Mobs may alter blocks (griefing) |
| Do raids | On | Raids can occur |
| Universal anger | Off | Angered neutral mobs attack any nearby player |

### 9.12.3 Spawning category

All default on: Spawn mobs (master switch), Spawn Monsters, Spawn pillager patrols, Spawn phantoms, Spawn Wandering Traders, Spawn Wardens.

### 9.12.4 Drops category

| Rule | Default | Effect |
|---|---|---|
| Drop blocks | On | Blocks drop loot and experience |
| Drop entity equipment | On | Minecarts, item frames, boats, and similar drop their contents |
| Drop mob loot | On | Mob drops and experience |
| In block interaction explosions, some blocks won't drop | On | Decay of drops from block-caused blasts |
| In mob explosions, some blocks won't drop | On | Decay of drops from mob blasts |
| In TNT explosions, some blocks won't drop | Off | Decay of drops from TNT |
| Projectiles can break blocks | On | Impact projectiles destroy breakable blocks |

### 9.12.5 World Updates category

| Rule | Default | Effect |
|---|---|---|
| Advance time of day | On | The day cycle runs |
| Update weather | On | The weather cycle runs |
| Fire spread radius | 128 | Radius (in blocks) around a player in which fire can spread; minimum -1 (inferred: -1 means no limit) |
| Lava converts to source | Off | Flowing lava between two sources becomes a source |
| Water converts to source | On | Flowing water between two sources becomes a source |
| Snow accumulation height | 1 | Maximum layers of snow forming in snowfall; range 0 to 8 |
| Random tick speed | 3 | Random block ticks per chunk section per tick |
| Vines spread | On | The Vines block spreads |

### 9.12.6 Chat category

All default on: Broadcast command block output, Broadcast admin commands, Send command feedback, Show advancement messages (the rule that announces advancements), Show death messages.

### 9.12.7 Miscellaneous category

| Rule | Default | Effect |
|---|---|---|
| Allow Nether | On | Whether players can enter the Nether through portals |
| Enable Command Blocks | On | Command blocks run |
| Command modification block limit | 32,768 | Blocks changed per command (min 1) |
| Command context limit | 65,536 | Maximum contexts for fork-style commands |
| Command chain size limit | 65,536 | Maximum chained commands (command blocks and functions) |
| Global sound events | On | Boss spawn and similar sounds are heard everywhere |
| Minecart max speed | 8 | Maximum default minecart speed on land; range 1 to 1000 |
| Reduce debug info | Off | Limits the debug screen |
| Enable Spawner Blocks | On | Spawner blocks work |
| Allow TNT to be activated and to explode | On | TNT works |

The Locator bar rule lives in the Player category above. A legacy rule that kept chunks around the spawn loaded appears in the language file but not in the live rule list; its behaviour is unverified (see 9.18).

## 9.13 Commands

Commands are typed with a leading slash in chat or run by command blocks and functions. Permission levels: 0 everyone, 1 moderator (not used by any command here), 2 game master, 3 admin, 4 owner. Single-player worlds with cheats enabled give the player level 2 or higher.

### 9.13.1 Level 0 (everyone)

- **Help:** lists commands or explains one.
- **List players:** shows who is online (optionally with identifiers).
- **Private message (also aliased as tell and w):** sends a message to chosen players.
- **Team message (aliased tm):** sends a message to teammates.
- **Emote (me):** posts an action line.
- **Trigger:** lets a player change a scoreboard value of a "trigger" type objective that was enabled for them.
- **Seed and version:** show the world seed and game version; these need level 2 in some contexts and level 0 in others (inferred: level 0 in a single-player host, level 2 on dedicated servers).

### 9.13.2 Level 2 (game master)

Player and world:
- **Game mode:** sets a player's mode (survival, creative, adventure, spectator), self or targets.
- **Default game mode:** sets the mode new players get.
- **Difficulty:** reads or sets difficulty.
- **Game rule:** reads or sets a rule.
- **Experience (xp):** adds, sets, or queries points or levels.
- **Give:** gives item stacks (with a count) to players.
- **Clear:** removes matching items from inventories, optionally just counting.
- **Kill:** removes entities (kill damage bypasses protection).
- **Damage:** deals a chosen amount of a chosen damage type to an entity, optionally from a position or an attacker.
- **Effect:** gives (with duration, level, and particle visibility), gives infinite, or clears status effects.
- **Enchant:** enchants an item in the target's hand.
- **Recipe:** gives or takes recipes (or all).
- **Advancement:** grants or revokes advancements: a single one, "only" that one, everything, "from" or "until" or "through" a chain.
- **Attribute:** reads, sets, resets, or edits modifiers (add, multiply base, multiply total) on an entity attribute.
- **Spawn point:** sets a player's respawn point.
- **World spawn:** sets the world spawn.
- **Teleport (also tp):** moves entities to coordinates, to another entity, optionally facing something.
- **Spread players:** scatters players or entities randomly in an area, optionally under a height or in teams.
- **Spectate:** puts a spectator into another entity's view.
- **Ride:** mounts or dismounts entities.
- **Rotate and Swing:** change facing or make an entity swing its arm.
- **Tag:** adds, removes, or lists entity tags.
- **Team and Scoreboard:** manage teams (colour, friendly fire, nametag visibility, collision rule, death message visibility, prefix, suffix) and scoreboards (objectives, displays, number formats, scores, operations, enabling triggers).
- **Bossbar:** creates and edits boss bars (name, colour, style, value, maximum, visibility, players).
- **Waypoint:** lists and edits locator bar waypoints (colour, style, icon).
- **Title:** shows titles, subtitles, action-bar text, and sets timings; clear and reset.
- **Say and Tellraw:** broadcast a message, or send formatted text.
- **Dialog:** shows or clears dialog screens.
- **Play sound, Stop sound, Particle, Post effect:** audio and visual effects.

World editing and information:
- **Set block, Fill, Fill biome, Clone, Place:** change blocks, fill regions (modes include replace, keep, outline, hollow, destroy), replace biomes, copy regions (modes replace, masked, filtered; normal, force, move), place features, jigsaws, structures, or templates. Limited by the command modification block limit.
- **Summon:** creates an entity.
- **Locate:** finds the nearest structure, biome, or point of interest.
- **Loot:** produces loot from a table into an inventory slot, container, or the world.
- **Item:** replaces or modifies inventory slots with items or item modifiers.
- **Data:** reads, merges, modifies (set, append, prepend, insert, remove), or removes stored data on blocks, entities, or storage.
- **Time:** queries (day time, game time, day count), sets (by number or a named marker: day, noon, night, midnight), adds, pauses or resumes, or changes rate of the clock.
- **Weather:** sets clear, rain, or thunder with an optional duration.
- **World border:** sets size, center, damage amount, damage buffer, warning distance and time, with growing or shrinking over time.
- **Force load:** keeps chunks loaded (add, remove, query).
- **Function, Schedule, Reload, Return, Execute:** run, schedule, or reload scripts; execute modifies who, where, and under what condition a command runs and can store its result.
- **Random:** rolls or resets random sequences.
- **Stopwatch:** creates, queries, restarts, removes stopwatches.
- **Compute:** a number computation helper (details unverified).
- **Data pack:** lists, enables, disables (with ordering) data packs; creating a pack needs level 4.
- **Fetch profile, Server pack, Warden spawn tracker, Spawn armor trims, Debug mob spawning, Debug path:** specialised utilities for profile lookup, server resource packs, warden anger tracking, armour trim showcase, and debugging.

### 9.13.3 Level 3 (admin)

Ban, ban by network address, ban list, pardon, pardon address, kick, op, deop, whitelist (on, off, list, add, remove, reload), set idle timeout, tick control (query, set rate, step, freeze, unfreeze, sprint), transfer a player to another server, the debug tracing and debug configuration commands, and the raid command (start, stop, check, sound, spawn leader, set omen, glow).

### 9.13.4 Level 4 (owner)

Stop the server, publish and unpublish the world to a local network, save all, save off, save on, and the profiling commands for Java flight recording and performance. Creating data packs also needs level 4.

Whether certain commands exist on a single-player host or only on a dedicated server (for example ban, op, stop, and whitelist) is not confirmed (see 9.18).

## 9.14 Advancements

Advancements are goals tracked per player in five tabs, each with a root advancement that is granted automatically and is not announced. Every non-root advancement has a parent, and its criteria are checked by triggers. Requirements are lists of alternatives (one criterion from each group must be met).

Frames: **task** (plain), **goal** (rounded frame), **challenge** (ornate frame). Challenges and goals announce in chat and show a toast when "Show advancement messages" is on. Some advancements are hidden until completed. Rewards are experience only (listed) unless stated.

Totals: Story 15, Adventure 46, Husbandry 30, Nether 22, End 8 (121 advancements plus 5 roots).

### 9.14.1 Story tab (root: obtain a Crafting Table)

| Advancement | How to earn it |
|---|---|
| Stone Age | Hold a stone-tier pickaxe material (cobblestone, blackstone, or cobbled deepslate) |
| Getting an Upgrade | Obtain a Stone Pickaxe |
| Acquire Hardware | Obtain an Iron Ingot |
| Isn't It Iron Pick? | Obtain an Iron Pickaxe |
| Hot Stuff | Obtain a Lava Bucket |
| Ice Bucket Challenge | Obtain Obsidian |
| We Need to Go Deeper | Enter the Nether |
| Eye Spy | Be inside a stronghold |
| The End? | Enter the End |
| Suit Up | Obtain any piece of iron armour (any one of four) |
| Not Today, Thank You | Block a projectile with a shield |
| Diamonds! | Obtain a Diamond |
| Cover Me with Diamonds | Obtain all four diamond armour pieces |
| Enchanter | Enchant an item at an Enchanting Table |
| Zombie Doctor (goal) | Cure a Zombie Villager |

Parents: Stone Age follows the root; Getting an Upgrade follows Stone Age; Acquire Hardware follows Getting an Upgrade; Isn't It Iron Pick?, Hot Stuff, and Suit Up follow Acquire Hardware; Diamonds! follows Iron Pick; Ice Bucket follows Hot Stuff; We Need to Go Deeper follows Ice Bucket; Eye Spy and Zombie Doctor follow We Need to Go Deeper; The End? follows Eye Spy; Not Today follows Suit Up; Enchanter and Cover Me with Diamonds follow Diamonds!.

### 9.14.2 Nether tab (root: enter the Nether)

| Advancement | Frame | How |
|---|---|---|
| Oh Shiny | task | Distract a Piglin by offering gold |
| Those Were the Days | task | Enter a Bastion Remnant |
| War Pigs | task | Loot a chest in a Bastion Remnant |
| A Terrible Fortress | task | Enter a Nether Fortress |
| Into Fire | task | Obtain a Blaze Rod |
| Spooky Scary Skeleton | task | Obtain a Wither Skeleton Skull |
| Withering Heights | task | Summon the Wither |
| Bring Home the Beacon | task | Place a beacon of at least level 1 |
| Beaconator | goal | Reach a level 4 beacon |
| Local Brewery | task | Brew a potion |
| A Furious Cocktail | challenge, 100 XP | Have 17 potion effects at once (fire resistance, infested, invisibility, jump boost, night vision, oozing, poison, regeneration, resistance, slow falling, slowness, speed, strength, water breathing, weakness, weaving, wind charged) |
| How Did We Get Here? | challenge, hidden, 1000 XP | Have all 34 effects at once (absorption, bad omen, blindness, breath of the nautilus, conduit power, darkness, dolphin's grace, fire resistance, glowing, haste, hero of the village, hunger, infested, invisibility, jump boost, levitation, mining fatigue, nausea, night vision, oozing, poison, raid omen, regeneration, resistance, slow falling, slowness, speed, strength, trial omen, water breathing, weakness, weaving, wind charged, wither) |
| Hidden in the Depths | task | Obtain Ancient Debris |
| Cover Me in Debris | challenge, 100 XP | Hold a full netherite armour set |
| Who is Cutting Onions? | task | Obtain Crying Obsidian |
| Not Quite "Nine" Lives | task | Charge a Respawn Anchor to 4 charges with glowstone |
| This Boat Has Legs | task | Ride a Strider using a Warped Fungus on a Stick |
| Feels Like Home | task | Ride a Strider 50 blocks horizontally on lava in the Overworld |
| Hot Tourist Destinations | challenge, 500 XP | Visit all 5 Nether biomes: Nether Wastes, Soul Sand Valley, Crimson Forest, Warped Forest, Basalt Deltas |
| Subspace Bubble | challenge, 100 XP | Travel 7,000 blocks horizontally in the Overworld via the Nether |
| Return to Sender | challenge, 50 XP | Kill a Ghast with a fireball |
| Uneasy Alliance | challenge, 100 XP | Kill a Ghast in the Overworld |

Parents: most hang off the root (Oh Shiny, Those Were the Days, A Terrible Fortress, Hidden in the Depths, Who is Cutting Onions?, This Boat Has Legs, Subspace Bubble, Return to Sender); War Pigs follows Those Were the Days; Into Fire and Spooky Scary Skeleton follow A Terrible Fortress; Withering Heights follows the skull; the beacons follow it; Local Brewery follows Into Fire; the potion goals follow it; Cover Me in Debris follows Ancient Debris; the anchor goal follows Crying Obsidian; Feels Like Home and Hot Tourist Destinations follow This Boat Has Legs; Uneasy Alliance follows Return to Sender.

### 9.14.3 The End tab (root: enter the End)

| Advancement | Frame | How |
|---|---|---|
| Free the End | task | Kill the Ender Dragon |
| You Need a Mint | goal | Collect Dragon's Breath in a Glass Bottle |
| The Next Generation | goal | Hold the Dragon Egg |
| The End... Again... | goal | Respawn the Ender Dragon |
| Remote Getaway | task | Enter an End Gateway |
| The City at the End of the Game | task | Enter an End City |
| Sky's the Limit | goal | Obtain Elytra |
| Great View From Up Here | challenge, 50 XP | Levitate 50 blocks vertically from a Shulker attack |

Parents in the End tab: the dragon rewards (mint, egg, respawn) and Remote Getaway follow Free the End; The City at the End of the Game follows Remote Getaway; Sky's the Limit and Great View From Up Here follow the City.

### 9.14.4 Husbandry tab (root: eat or drink anything)

| Advancement | Frame | How |
|---|---|---|
| The Parrots and the Bats | task | Breed two animals |
| Two by Two | challenge, 100 XP | Breed all 26 breedable kinds: Armadillo, Axolotl, Bee, Camel, Cat, Chicken, Cow, Donkey, Fox, Frog, Goat, Hoglin, Horse, Llama, Mooshroom, Mule, Nautilus, Ocelot, Panda, Pig, Rabbit, Sheep, Sniffer, Strider, Turtle, Wolf |
| A Seedy Place | task | Plant any of: wheat, pumpkin, melon, beetroot, nether wart, torchflower, pitcher pod |
| A Balanced Diet | challenge, 100 XP | Eat all 40 edibles: apple, baked potato, beef, beetroot, beetroot soup, bread, carrot, chicken, chorus fruit, cod, cooked beef, cooked chicken, cooked cod, cooked mutton, cooked porkchop, cooked rabbit, cooked salmon, cookie, dried kelp, enchanted golden apple, glow berries, golden apple, golden carrot, honey bottle, melon slice, mushroom stew, mutton, poisonous potato, porkchop, potato, pufferfish, pumpkin pie, rabbit, rabbit stew, rotten flesh, salmon, spider eye, suspicious stew, sweet berries, tropical fish |
| Serious Dedication | challenge, 100 XP | Obtain a Netherite Hoe |
| Best Friends Forever | task | Tame an animal |
| The Whole Pack | challenge, 50 XP | Tame one of each of 9 wolf variants: Ashen, Black, Chestnut, Pale, Rusty, Snowy, Spotted, Striped, Woods |
| A Complete Catalogue | challenge, 50 XP | Tame all 11 cat variants: All Black, Black, British Shorthair, Calico, Jellie, Persian, Ragdoll, Red, Siamese, Tabby, White |
| Shear Brilliance | task | Remove wolf armour with shears |
| Good as New | task | Fully repair damaged wolf armour with armadillo scutes |
| Fishy Business | task | Catch a fish with a rod |
| Tactical Fishing | task | Fill a bucket with a fish |
| The Cutest Predator | task | Catch an Axolotl in a bucket |
| The Healing Power of Friendship! | task | Gain an effect from an axolotl after it helps kill a target |
| Bukkit Bukkit | task | Catch a Tadpole in a bucket |
| When the Squad Hops into Town | task | Put a lead on each of 3 Frog variants (cold, temperate, warm) |
| With Our Powers Combined! | challenge | Have all 3 Froglights in the inventory |
| Glow and Behold! | task | Make sign text glow |
| Bee Our Guest | task | Take honey from a hive with a bottle over a campfire without angering bees |
| Total Beelocation | task | Move a nest or hive holding 3 bees with Silk Touch |
| Wax On / Wax Off | task | Apply honeycomb to copper; scrape wax off with an axe |
| Whatever Floats Your Goat! | task | Ride a boat with a goat |
| Stay Hydrated! | task | Place a Dried Ghast in water |
| Uh Oh | task | Have a Sulfur Cube absorb a TNT block |
| Smells Interesting | task, hidden | Obtain a Sniffer Egg |
| Little Sniffs | task, hidden | Feed a baby Sniffer |
| Planting the Past | task, hidden | Plant a Sniffer seed |
| You've Got a Friend in Me | task, hidden | Have an Allay deliver items to you |
| Birthday Song | task, hidden | Have an Allay drop a cake at a Note Block |

### 9.14.5 Adventure tab (root: kill something or be killed)

| Advancement | Frame | How |
|---|---|---|
| Monster Hunter | task | Kill any of 41 hostile kinds |
| Monsters Hunted | challenge, 100 XP | Kill one of every one of those 41: Blaze, Bogged, Breeze, Camel Husk, Cave Spider, Creaking, Creeper, Drowned, Elder Guardian, Ender Dragon, Enderman, Endermite, Evoker, Ghast, Guardian, Hoglin, Husk, Magma Cube, Parched, Phantom, Piglin, Piglin Brute, Pillager, Ravager, Shulker, Silverfish, Skeleton, Slime, Spider, Stray, Vex, Vindicator, Witch, Wither, Wither Skeleton, Zoglin, Zombie, Zombie Horse, Zombie Nautilus, Zombie Villager, Zombified Piglin |
| It Spreads | challenge | Kill a mob near a Sculk Catalyst |
| Take Aim | task | Hit something with an arrow |
| Bullseye | challenge, 50 XP | Hit the centre of a Target block at 15 redstone strength from at least 30 blocks horizontally |
| Sniper Duel | challenge, 50 XP | Kill a Skeleton with a projectile from at least 50 blocks |
| A Throwaway Joke | task | Hit something with a thrown Trident |
| Very Very Frightening | task | Strike a Villager with channelled lightning |
| Postmortal | goal | Use a Totem of Undying |
| Mob Kabob | goal | Hit 5 mobs in one Spear charge |
| Ol' Betsy | task | Shoot a Crossbow |
| Who's the Pillager Now? | task | Kill a Pillager with a crossbow arrow |
| Two Birds, One Arrow | challenge, 65 XP | Kill two Phantoms with one piercing crossbow arrow |
| Arbalistic | challenge, hidden, 85 XP | Kill five different kinds with one crossbow shot |
| Sweet Dreams | task | Sleep in a bed |
| Adventuring Time | challenge, 500 XP | Visit 56 biomes (all land and ocean biomes listed in the world, including Sulfur Caves and Pale Garden) |
| Sound of Music | task | Play a music disc in a Jukebox inside a Meadow |
| Light as a Rabbit | task | Walk on powder snow in leather boots |
| Country Lode, Take Me Home | task | Use a compass on a Lodestone |
| What a Deal! | task | Trade with a Villager |
| Star Trader | task | Trade at build height (Y 319 or higher) |
| Hired Help | goal | Summon an Iron Golem |
| Voluntary Exile | task, hidden | Kill a raid captain (a raider wearing an ominous banner) |
| Hero of the Village | challenge, hidden, 100 XP | Defend a village from a raid |
| Caves & Cliffs | task | Fall from Y 319 or above to Y -59 or below and survive (fall at least 379 blocks) |
| Sticky Situation | task | Slide down a honey block |
| Sneak 100 | task | Sneak near a Sculk Sensor or Warden without being detected |
| Isn't It Scute? | task | Brush an Armadillo to get scutes |
| Respecting the Remnants | task | Brush a suspicious block for a pottery sherd (any archaeology loot table or a sherd in inventory) |
| Careful Restoration | task | Craft a Decorated Pot from 4 sherds only |
| Crafters Crafting Crafters | task | Be near a Crafter that crafts a Crafter |
| Heart Transplanter | task | Place a Creaking Heart correctly between pale oak logs |
| Surge Protector | task | Protect a Villager from lightning near a lightning rod without causing fire (within 30 blocks) |
| The Power of Books | task | Read a Chiseled Bookshelf with a comparator |
| Is It a Bird? / Is It a Balloon? / Is It a Plane? | task | Look at a Parrot, Ghast, and Ender Dragon through a Spyglass |
| Trial Chambers advancement (first of the trial set) | task | Step foot in a Trial Chamber |
| Under Lock and Key | task | Open a Vault with a Trial Key |
| Revaulting | goal | Open an Ominous Vault with an Ominous Trial Key |
| Blowback | challenge, 40 XP | Kill a Breeze with a deflected wind charge |
| Lighten Up | task | Scrape a copper bulb with an axe |
| Who Needs Rockets? | task | Use a wind charge to rise at least 7 blocks (shown as 8) |
| Over-Overkill | challenge, 50 XP | Deal 100 damage (50 hearts) in one mace smash |
| Crafting a New Look | task | Craft trimmed armour with any of 18 trim templates |
| Smithing with Style | challenge, 150 XP | Use all 8 exclusive templates: Spire, Snout, Rib, Ward, Silence, Vex, Tide, Wayfinder |

### 9.14.6 Recipe advancements

A separate, unlisted tree of 1,740 advancements unlocks recipes. Each recipe has an advancement that triggers either when the recipe is unlocked by other means or when the player first holds a relevant ingredient or item; the reward is the recipe itself, which then appears in the recipe book. These show no toast of their own and give no experience. With "Require recipe for crafting" on, only unlocked recipes can be crafted.

## 9.15 Statistics

Statistics are per-player counters shown in a three-tab screen (General, Items, Mobs). Distances are stored in centimetres and shown in metres or kilometres; time is stored in ticks and shown as days, hours, minutes and seconds (using 20 ticks per second); damage counters display in tenths of a heart-point (divide by 10, inferred).

**Item statistics (per item or block):** Times Mined, Times Crafted, Times Used, Times Broken, Picked Up, Dropped.
**Mob statistics (per creature):** "killed" and "killed by" counts.
**General statistics:**
- Movement: Distance Walked, Crouched, Sprinted, Walked on Water, Walked under Water, Fallen, Climbed, Flown, Swum, by Elytra, by Minecart, by Boat, by Pig, by Horse, by Strider, by Nautilus, by Happy Ghast.
- Time: Time Played, Time with World Open, Time Since Last Death, Time Since Last Rest, Sneak Time.
- Combat: Damage Dealt, Dealt (Absorbed), Dealt (Resisted), Damage Taken, Blocked by Shield, Absorbed, Resisted, Number of Deaths, Mob Kills, Player Kills.
- Actions: Jumps, Items Dropped, Games Quit, Animals Bred, Fish Caught, Items Enchanted, Plants Potted, Targets Hit, Bells Rung, Raids Triggered, Raids Won, Cake Slices Eaten, Cauldrons Filled, Water Taken from Cauldron, Armor Pieces Cleaned, Banners Cleaned, Shulker Boxes Cleaned, Music Discs Played, Note Blocks Played and Tuned, Talked to Villagers, Traded with Villagers, Trapped Chests Triggered.
- Containers and stations: Chests Opened, Ender Chests Opened, Shulker Boxes Opened, Barrels Opened, Dispensers/Droppers/Hoppers Searched, and Interactions with Anvil, Beacon, Blast Furnace, Brewing Stand, Campfire, Cartography Table, Crafting Table, Furnace, Grindstone, Lectern, Loom, Smithing Table, Smoker, Stonecutter.
- Rest: Times Slept in a Bed, Times Slept in a Straw Bed.

Fall distance counts only falls of 2 or more blocks; swimming, underwater, on-water, sprint, walk, and crouch distances count while on the matching surface; climbing counts only when moving upward.

## 9.16 Interaction Reach and Building Permissions

Block reach 4.5, entity reach 3.0 (5.0 in creative). Adventure and spectator cannot build. The server checks distance, build height, spawn protection on dedicated servers, and game mode before acting on a break or placement.

## 9.17 Worked Examples

- A player sprinting 100 metres adds 10 exhaustion; the threshold of 4 is crossed twice, draining 2 points of saturation (or hunger if saturation is 0), and 2 exhaustion remains.
- A player at 15 health, 18 hunger, 0 saturation heals 1 point every 4 seconds, costing 6 exhaustion each time.
- Level 10 to 11 requires 27 points; level 20 to 21 requires 62 points; level 35 to 36 requires 157 points.
- Dying at level 20 drops 100 points of orbs (20 x 7 = 140 capped at 100).

## 9.18 Unverified

- Which commands exist on single-player versus dedicated hosts, and the exact meaning of the Seed and Version commands' two permission levels.
- Exact purpose and arguments of the Compute command.
- Whether Fire spread radius of -1 means unlimited (inferred).
- Display scaling of damage statistics (divide by ten, inferred).
- The legacy spawn chunk radius rule exists in text but not in the live rule registry.
- Hunger gain per 10 ticks on Peaceful (inferred).
- Exact crafting and number of the sleeping range check distance for beds.
- Wing durability loss rate (inferred).
- The Overworld "monsters prevent resting" list of creatures.
- Whether the bed explosion in the Nether and End sets fires.


# 10 Combat, Damage, Armor, Enchantments, Status Effects, and Potions

Conventions used throughout this section. The game runs at 20 ticks per second, so 1 tick is 0.05 seconds, 20 ticks are 1 second, and 1,200 ticks are 1 minute. This rate is confirmed by several rules that convert seconds to ticks by multiplying by 20 (shield cooldowns, weapon attack delay, spear timings). Health is measured in points; 2 points are drawn as one heart, so 20 points are 10 hearts. Statements marked "(inferred)" come from reading program logic rather than from a plain data value.

## 10.1 Damage Types

### 10.1.1 What a damage type is

Every instance of harm to a creature carries a damage type. The type decides: whether armor applies, whether a raised shield can stop it, whether status effects such as Resistance and enchantments such as Protection apply, whether it pushes the victim back, whether it ignores the short invulnerability window after a hit, how much hunger exhaustion a player suffers, and whether the amount grows with world difficulty. The game defines 51 damage types.

Two per-type values exist in the data:

- Exhaustion: the hunger exhaustion added to a player who takes the damage. Types with value 0.1 add 0.1 exhaustion; types with value 0 add none.
- Difficulty scaling: one of three modes. "When caused by a living non-player" means the amount is scaled by difficulty only if the damage was caused by a living creature that is not a player (for example a zombie's melee or a skeleton's arrow). "Always" means it is always scaled. The third mode, "never", is not used by any type in the data. Scaling is applied only when the victim is a player (see 10.2.1): Peaceful turns the damage to 0, Easy limits it to the smaller of the amount and half the amount plus 1, Normal leaves it unchanged, Hard multiplies it by 1.5. Types scaled "always" are Explosion, Player Explosion, Bad Respawn Point (bed or anchor explosion in a place where it explodes), and Sonic Boom.

### 10.1.2 The full list, with causes and properties

Properties below: "ignores armor" (armor and toughness are skipped, and armor pieces do not wear), "pierces shield" (a raised shield does not stop it), "no knockback" (the victim is not pushed), "fire", "explosion", "projectile", "fall" are category memberships used by enchantments and other rules. A dash is not used; "none" means no special properties.

Environmental and self-inflicted:

- Generic: unspecified harm. Ignores armor, pierces shield, no knockback.
- Generic Kill: the kill command and similar absolute removals (amount is the largest possible value). Ignores armor, shield, the invulnerability window, Resistance, and everything else; no knockback.
- Out of World: falling into the void, below the world floor. 4 points per hit. Same bypasses as Generic Kill.
- Outside Border: standing beyond the world border. Ignores armor, pierces shield, no knockback.
- Fall: falling damage. The amount is the fall distance minus the safe fall distance (default 3 blocks, raised by 1 per level of Jump Boost), multiplied by the fall damage multiplier attribute (default 1), rounded down. Creatures immune to fall damage: Copper Golem, Iron Golem, Snow Golem, Shulker, Allay, Bat, Bee, Blaze, Cat, Chicken, Ghast, Happy Ghast, Phantom, Magma Cube, Ocelot, Parrot, Wither, Breeze. Fall damage can be turned off by a world rule. Ignores armor, pierces shield, no knockback, belongs to the fall category.
- Ender Pearl: 5 points to the thrower when a thrown pearl lands (teleports). Same properties as Fall.
- Stalagmite: landing on a pointed dripstone point; fall damage increased by the block's own rule (a factor of 2.5 appears in it, inferred). Ignores armor, pierces shield, no knockback, fall category.
- Fly Into Wall: crashing while gliding with wings (damage is derived from speed, with a base of 1). Ignores armor, pierces shield, no knockback.
- In Wall: being suffocated inside a solid block, 1 point at a time. Ignores armor, pierces shield, no knockback.
- Cramming: too many creatures in one space beyond the cramming limit rule; 6 points. Ignores armor, pierces shield, no knockback.
- Drown: running out of air; when the air supply goes below -20 the creature takes 2 points and the supply resets. Ignores armor, pierces shield, no knockback; belongs to the drowning category; has no impact animation. Can be switched off by a world rule (for players). The Wither is immune to it.
- Starve: a player with an empty hunger bar, 1 point. Ignores armor, pierces shield, and also ignores status effects (Resistance does not help). No knockback.
- Freeze: standing in powder snow too long; 1 point (5 points for Striders, Blazes, and Magma Cubes, who are extra vulnerable). Immune: Stray, Polar Bear, Snow Golem, Wither; creatures wearing leather boots, leggings, chestplate, or helmet (and leather horse armor) are also protected. Ignores armor, pierces shield, no knockback.
- Dry Out: fish and similar creatures out of water. Pierces shield, no knockback.
- Wither (type): damage from the Wither status effect; 1 point per trigger. Ignores armor, pierces shield, no knockback.
- Magic: harming potions applied directly, Instant Damage, poison ticks, and similar. Ignores armor, pierces shield, no knockback, ignored by Guardian thorn rules; makes Silverfish emerge when it hurts a block-hiding Silverfish. Witches resist it.
- Indirect Magic: magic caused by a thrown source (a splash potion's harm, a water bottle hurting a water-sensitive creature for 1 point). Ignores armor, pierces shield, does knock back. Witches resist it.
- Sonic Boom: the Warden's ranged attack. Ignores armor, shield, and enchantment protection, is always scaled by difficulty, and is not in the no-knockback group.
- Dragon Breath: lingering dragon breath clouds. Ignores armor, pierces shield, no knockback.
- Thorns: damage reflected by the Thorns enchantment (see 10.8.6). Bypasses wolf armor and does not trigger the Guardian reflection rule.
- Bad Respawn Point: a bed in the Nether or End, or an uncharged anchor; an explosion-category type; always difficulty scaled.

Fire and heat (all pierce shields; none push the victim):

- In Fire: standing in a fire block. 1 point from normal fire or 2 points from soul fire each time the contact rule triggers (limited by the invulnerability window); the victim also catches fire. Fire category.
- On Fire: burning damage, 1 point each time the burn timer passes a full second. Ignores armor. Fire category.
- Lava: 4 points each time it hurts, and sets the victim aflame. Fire category.
- Hot Floor: stepping on a Magma Block, 1 point. Fire category; frost-walker boots prevent it.
- Campfire: standing in a lit campfire (1 point; soul campfire 2 points, inferred). Fire category.
- Sulfur Cube Hot: stepping on hot blocks carried or touched by a Sulfur Cube. Fire category; wolves do not retaliate against it.
- Fireball and Unattributed Fireball: Ghast fireballs (6 points on direct hit; Blaze small fireballs 5 points, Wither skull 8 points). Fire and projectile categories.
- Lightning Bolt: 5 points (an 8 point figure also appears in the strike rule; which applies where is unverified), sets the victim aflame. Pierces shield, no knockback.

Other physical environment:

- Cactus: 1 point, pierces shield, no knockback.
- Sweet Berry Bush: 1 point while moving inside, pierces shield, no knockback.
- Falling Anvil, Falling Block, Falling Stalactite: damage from falling blocks; they strike helmets, and a worn helmet lowers the damage to 75 percent and takes durability damage. Falling Anvil and Falling Stalactite pierce shields.

Combat sources:

- Player Attack: a player's melee hit. Counts as a player attack.
- Mob Attack: a creature's melee hit.
- Mob Attack No Aggro: a melee hit that does not provoke anger (used for hits that must not start a grudge).
- Arrow: arrows from bows, crossbows, and skeletons. Projectile category.
- Mob Projectile: projectiles launched by creatures (for example Shulker bullets).
- Thrown: snowballs, eggs, and similar thrown objects. Projectile category.
- Trident: a thrown Trident. Projectile category.
- Spear: a stab with a Spear. Counts as a player attack; does not knock back normally.
- Mace Smash: a mace smash attack. Counts as a player attack.
- Wind Charge: a Wind Charge direct hit. Projectile category.
- Wither Skull: skulls shot by the Wither; the Wither effect rides along. Projectile category.
- Spit: Llama spit.
- Sting: Bee stings.
- Explosion, Player Explosion: blast damage. Explosion category, no knockback by this route (blasts push through their own rule). Fireworks also counts as an explosion, and can push.

### 10.1.3 Cross-cutting tag groups

- Ignores armor: Generic, Generic Kill, Out of World, Outside Border, Fall, Ender Pearl, Stalagmite, Fly Into Wall, In Wall, Cramming, Drown, Freeze, Starve, On Fire, Wither, Magic, Indirect Magic, Dragon Breath, Sonic Boom.
- Pierces shield: everything that ignores armor, plus Cactus, Campfire, Dry Out, Falling Anvil, Falling Stalactite, Hot Floor, Sulfur Cube Hot, In Fire, Lava, Lightning Bolt, Sweet Berry Bush.
- Ignores status effects (such as Resistance): Starve only.
- Ignores enchantment protection: Sonic Boom only.
- Ignores the invulnerability window and Resistance: Out of World and Generic Kill.
- Always hurts the Ender Dragon: explosion-category damage.
- Panic triggers: peaceful animals run when hurt by these (mob and player attacks, arrows, thrown things, explosions, fireballs, stings, Wither, fire, lightning, cactus, freezing, hot floors).
- Armor stands are destroyed outright by Arrow, Trident, Fireball, Wither Skull, Wind Charge; broken by player attacks and player explosions; burned by On Fire; ignited by In Fire and Campfire.
- Damage that strikes helmets: Falling Anvil, Falling Block, Falling Stalactite.
- Guardian thorn exemption: Magic, Thorns, and explosions do not trigger the Guardian reflection rule.
- Witches resist: Magic, Indirect Magic, Sonic Boom, Thorns.
- Wolf armor is bypassed by: everything that bypasses invulnerability, plus Cramming, Drown, Dry Out, Freeze, In Wall, Indirect Magic, Magic, Outside Border, Starve, Thorns, Wither.
- Sulfur Cubes carrying a block are immune to a long list of physical types (arrows, cactus, dry out, fall, falling blocks, freeze, mace, hot floor, melee, projectiles, spear, stalagmite, sting, berries, thrown, trident, wind charge, explosions).

## 10.2 The Damage Calculation, Step by Step

### 10.2.1 Order of operations when a creature is hurt

1. Early outs. If the victim is immune to the damage (including type immunity granted by enchantments such as Frost Walker for stepping fire), is already dying, or the amount is a fire type while Fire Resistance is active, nothing happens. Players have extra immunities: creative-mode invulnerability stops everything except damage that bypasses invulnerability, and world rules can switch off drowning, fall, fire, or freezing damage for players.
2. A player victim has the amount scaled by difficulty if the type scales (10.1.1): Peaceful 0, Easy the smaller of the amount and half of it plus 1, Hard 1.5 times. If the result is 0 the hit is ignored.
3. A sleeping victim wakes. Negative amounts become 0.
4. Shield: if the victim is raising a shield and the type is not pierced, the shield absorbs part or all of the amount (10.5). The blocked part is subtracted.
5. Special multipliers: freezing damage to creatures extra vulnerable to cold becomes 5 points; helmet-striking damage (falling blocks) is multiplied by 0.75 if a helmet is worn, and the helmet is damaged.
6. The invulnerability window (10.2.2) is checked. If active, only the amount above the last hit is dealt; otherwise a new window starts.
7. The actual damage is calculated (10.2.3), and armor pieces wear.
8. Knockback, hurt animation and sound, attacker anger memory, and death handling follow (10.3, 10.2.4).

### 10.2.2 Invulnerability window after being hurt

After a creature takes damage it becomes invulnerable for 20 ticks (1 second). During the first 10 of those ticks nothing more gets through. While the countdown is above 10 (that is, during the first half), a new hit does not apply fully: it deals only the amount by which it exceeds the previous hit, and only if it is larger; a weaker or equal hit does nothing. Once the countdown is 10 or below, hits apply in full and restart the 20-tick window. The visual hurt flash lasts 10 ticks. Damage types that ignore the window (the data lists none for the cooldown group; Generic Kill and Out of World bypass invulnerability) skip it. Players in creative mode and creatures with the invulnerable flag take no damage except from types that bypass invulnerability.

Time since the last hit by a player is remembered for 100 ticks (5 seconds), used to decide who gets credit and experience; the last damage source is remembered for 40 ticks (2 seconds).

### 10.2.3 The damage calculation proper

Armor reduction, step A (skipped for types that ignore armor): each worn armor piece takes durability damage equal to the amount divided by 4, at least 1 (conversion to whole points is inferred). Then reduction is computed:

- Let armor be the victim's armor points and toughness the armor toughness points.
- Take the amount divided by (2 plus toughness divided by 4). Subtract that from the armor value. Clamp the result between 20 percent of the armor value (the floor) and 20 (the cap). Call this the effective armor.
- The damage fraction removed is effective armor divided by 25. So at most 80 percent can be removed by armor, and at least 20 percent of the armor value over 25 is always counted.
- If the attacker's weapon has an armor-effectiveness modifier (the Breach enchantment on a mace), that fraction is first adjusted by it (Breach lowers it by 0.15 per level), then clamped between 0 and 1.
- The result is amount times (1 minus fraction).

Step B, status effect (skipped by types that ignore effects, and not applied to Out of World and Generic Kill): Resistance at amplifier N removes (N plus 1) times 5 points out of every 25 points, that is 20 percent per level: damage becomes amount times (25 minus 5 times (N+1)) divided by 25, never below 0. Resistance level 1 (amplifier 0) is 20 percent less, level 2 is 40, level 3 is 60, level 4 is 80, and level 5 (amplifier 4) or higher removes everything. The amount absorbed is counted in the statistics.

Step C, enchantment protection (skipped for types that ignore enchantments, i.e. Sonic Boom): all worn armor pieces' protection values are summed, capped at 20, and damage is multiplied by (1 minus the sum divided by 25). The per-enchantment point values are in 10.7. The cap means at most 80 percent reduction from enchantments alone. Types that bypass invulnerability are never reduced by Protection-family enchantments.

Step D, absorption: the creature's absorption amount (yellow hearts, from Absorption effect or golden apples) is subtracted first. The part of the damage the absorption covers is removed from the damage, and the absorption amount drops accordingly. Only what is left reduces health.

Step E: if remaining damage is 0 nothing else happens. Otherwise a player suffers the type's hunger exhaustion, the combat is recorded, health drops, and the damage event is announced.

Minimum damage: there is no minimum floor other than 0; with every reduction combined, damage can reach 0.

### 10.2.4 Death handling

If health reaches 0 or below, the game first checks for death protection (a Totem of Undying in a hand): when present and the damage is not Generic Kill or Out of World style absolute damage (inferred from tag grouping), the totem is consumed, health is set to 1, all status effects are cleared, and the totem grants Regeneration II for 900 ticks (45 seconds), Absorption II for 100 ticks (5 seconds), and Fire Resistance for 800 ticks (40 seconds). Otherwise the creature dies, drops loot, and its attacker is credited.

## 10.3 Melee Combat by Players

### 10.3.1 Attack strength (cooldown)

A player's attack-speed attribute (base 4 per second, modified by the held weapon and by Haste or Mining Fatigue) sets the cooldown: the full-charge delay in ticks is 20 divided by the attack speed. The strength scale is the ticks elapsed since the last swing (or since changing item) plus half a tick of partial-tick credit, divided by that delay, clamped from 0 to 1. A sword with speed 1.6 therefore takes 12.5 ticks to reach full strength; an axe at 0.8 takes 25 ticks.

### 10.3.2 Damage of one swing, in order

1. Base damage is the attack-damage attribute: 1 for bare hands, plus the item's contribution, plus Strength and minus Weakness (10.9).
2. Enchantment bonus (Sharpness, Smite, Bane of Arthropods, Impaling, and so on, depending on the target) is computed separately: the extra points the enchantments add for this target, multiplied by the strength scale.
3. Base damage is multiplied by 0.2 plus 0.8 times the strength scale squared. So a swing at 0 strength does 20 percent of base, at half strength 40 percent, at full strength 100 percent. If both base and enchant bonus are 0 or less, the swing does nothing.
4. The item's special bonus is added to the base (the mace's smash bonus in 10.3.5).
5. Critical hit: if the strength scale exceeds 0.9, and the attacker is falling (fall distance above 0), is not on the ground, not on a ladder or vine, not in water, not blinded (inferred from the mobility restriction check), not riding, is not sprinting, and the target is a living creature, the damage so far (not the enchantment bonus) is multiplied by 1.5. A crit shows the critical particles and sound.
6. Total damage is crit-adjusted base plus the enchant bonus, delivered with the damage type Player Attack (or Spear, Mace Smash). It is then processed through 10.2.
7. If it connected: knockback (10.4), sweep (10.3.3), the weapon's durability loss, post-attack enchantment effects (Fire Aspect, Thorns on the victim, and so on), the player's hunger exhaustion of 0.1, and sounds. A swing at under 90 percent strength plays the weak sound; strong or crit sounds otherwise. If the target deflects the shot (Breezes deflect projectiles) nothing is dealt.
8. If the hit fails to damage, a no-damage sound plays.

### 10.3.3 Sweeping attack

A sweep occurs when all of these hold: the strength scale exceeds 0.9, the swing was not a critical hit, the player did not get the sprinting knockback bonus, the player is on the ground, the player's horizontal movement is slow (squared horizontal speed below the square of 2.5 times the movement speed), and a sword is in the main hand. It then strikes every other living creature (not the player, not the primary target, not allies, not marker armor stands) inside the primary target's box grown by 1 block horizontally and 0.25 vertically, and within 3 blocks of the primary target. Each takes: (1 plus the sweeping damage ratio times the attack damage) with the enchantment bonus for that creature added, times the strength scale. The sweeping damage ratio is 0 unless the Sweeping Edge enchantment is present (levels give 1/2, 2/3, 3/4); so a plain sword sweep deals 1 point plus enchantments. Each swept creature is knocked back with strength 0.4. The sweep plays its own sound and particles.

### 10.3.4 Weapon damage and speed

Totals include the player's base 1. Materials add an attack bonus: Wood 0, Stone 1, Copper 1, Iron 2, Diamond 3, Gold 0, Netherite 4. Material durability: Wood 59, Stone 131, Copper 190, Iron 250, Diamond 1,561, Gold 32, Netherite 2,031.

- Sword: +3 plus material bonus; speed 1.6. Totals: Wooden 4, Golden 4, Stone 5, Copper 5, Iron 6, Diamond 7, Netherite 8. A sword loses 1 durability per hit, mines Cobweb fast and breaks some blocks in one hit.
- Axe: Wooden +6, Stone +7, Copper +7, Golden +6, Iron +6, Diamond +5, Netherite +5 base before material; speed Wooden/Stone/Copper 0.8, Iron 0.9, Gold/Diamond/Netherite 1.0. Totals: Wooden 7, Stone 9, Copper 9, Golden 7, Iron 9, Diamond 9, Netherite 10. An axe loses 2 durability per hit and, if the target is raising a shield, disables it for 5 seconds (100 ticks).
- Pickaxe: base +1, speed 1.2, totals 2, 3, 3, 2, 4, 5, 6 for Wood, Stone, Copper, Gold, Iron, Diamond, Netherite. Loses 2 durability per hit.
- Shovel: base +1.5, speed 1.0, totals 2.5, 3.5, 3.5, 2.5, 4.5, 5.5, 6.5 in the same order. Loses 2 durability per hit.
- Hoe (inferred from partly read parameters): total attack damage 1 for every material; speeds Wood 1.0, Gold 1.0, Stone 2.0, Copper 2.0, Iron 3.0, Diamond 4.0, Netherite 4.0.
- Trident: +8, speed 1.1 (total 9 damage in melee); thrown damage is 8 (10.6.3).
- Mace: +5, speed 0.6 (total 6 damage); see 10.3.5.
- Spear: attack damage is 1 plus the material's bonus (Wood 1, Stone 2, Copper 2, Iron 3, Gold 1, Diamond 4, Netherite 5), and the attack speed is one divided by a per-material swing time: Wood 0.65 seconds, Stone 0.75, Copper 0.85, Iron 0.95, Gold 0.95, Diamond 1.05, Netherite 1.15 (attack speeds about 1.54, 1.33, 1.18, 1.05, 1.05, 0.95, 0.87 per second; the remaining spear parameters are listed under Unverified). A spear's reach runs from 2 to 4.5 blocks (up to 6.5 in creative mode) with a 0.125 block hit margin; the spear requires full charge (1.0) to attack, uses a stabbing animation, and can be raised against attacks while charging. It loses 1 durability per hit. Spears carry the Lunge enchantment (10.8).

### 10.3.5 Mace smash attacks

A smash attack requires fall distance above 1.5 blocks and not gliding. The mace adds bonus damage that depends on how far the wielder fell: 4 points per block for the first 3 blocks; then 12 points plus 2 points per block beyond 3, up to 8 blocks; then 22 points plus 1 point per block beyond 8. The Density enchantment adds 0.5 points per level per fallen block on top (with a base of 0.5 for level 1). After the hit the fall distance resets. The smash damage uses the Mace Smash type. Creatures within 3.5 blocks of the target are knocked back with power 0.7, scaled down with distance; the exact weights depend on distance (inferred).

## 10.4 Knockback

### 10.4.1 Resistance and base rule

Knockback strength is multiplied by 1 minus the victim's knockback resistance attribute (clamped at 0; if the multiplier is 0 or less no push happens). The victim's current horizontal velocity is halved and the push vector (direction times strength) is subtracted from it. If the victim is on the ground, the vertical velocity becomes the smaller of 0.4 and half the current vertical velocity plus the strength. In the air vertical velocity is kept. If the horizontal direction would be zero, a small random direction is chosen.

### 10.4.2 Sources

- Hurt knockback: any hit that is not in the no-knockback group (10.1.3) pushes with the default strength 0.4, away from the source's position (or, for projectiles, along the projectile's path).
- Weapon knockback by a player: the attack-knockback attribute plus the Knockback enchantment, divided by 2 (so each Knockback level adds 0.5), plus 0.5 if the player was sprinting with full strength. The push direction is the attacker's facing. Sprinting knockback also causes the attacker to slow (horizontal speed times 0.6) and stop sprinting. Targets that are not living creatures receive only a small push (0.1 of the direction, inferred).
- Bow Punch: each Punch level adds 1 to the arrow's knockback value (likewise halved in effect).
- Wind Burst, mace, explosions: separate rules in 10.8.4 and in the explosion rules of another section.

## 10.5 The Shield

The Shield is the only item with a blocking component. Properties: it takes 5 ticks (0.25 seconds) after raising before it blocks; it blocks 100 percent of the incoming damage that comes from within 90 degrees of the direction it faces (a 180 degree arc in front horizontally); it is bypassed by damage types in the pierces-shield group (10.1.3); arrows with a pierce level above 0 pass through it. When it blocks a hit of 3 or more points of damage, it loses durability equal to 1 plus the blocked amount (rounded down); hits under 3 points cost nothing. A weapon that disables shields puts the raised shield on cooldown: the cooldown seconds equal the weapon's disable value (5 seconds for axes) times the disable scale 1.0, converted to ticks; the shield also lowers on hit and plays a break sound. Statistics count the damage blocked.

## 10.6 Projectile Weapons and Thrown Objects

### 10.6.1 Arrows

- Base damage of an arrow is 2 points per speed unit. Final damage equals the arrow's current speed (blocks per tick) times its base damage (after Power enchantments modify the base), rounded up. Power adds 1 point to the base at level 1 and 0.5 more per additional level (levels I to V add 1, 1.5, 2, 2.5, 3), so a full-power Power V arrow at speed 3 is (2 plus 3) times 3, i.e. 15.
- A critical arrow (fully drawn bow) adds a random whole number from 0 up to damage divided by 2 plus 2 (exclusive) to its damage.
- A flaming arrow (Flame, or passing through fire) sets the victim alight for 5 seconds (100 ticks) on hit. Arrows set on fire by Flame ignite for 100 ticks.
- A hit stuck arrow adds to a creature's arrow count (shown on the model); a pierce-level arrow does not.
- Arrows that miss stick in blocks and can be picked up depending on their origin. They keep 0.99 of their speed per tick in air and 0.6 in water. A Breeze deflects arrows that strike it, reversing them.
- Tipped arrows apply the potion's effects at one eighth of the normal duration (instant effects at full). Spectral Arrows give Glowing for 200 ticks (10 seconds) in addition to normal arrow damage.
- Arrows lose pierce count per creature passed; a Piercing level N arrow can pass through N plus 1 creatures.

### 10.6.2 Bow and crossbow

- Bow: a full draw takes 20 ticks (1 second). Power of a draw is the draw fraction (ticks over 20) adjusted as (fraction squared plus 2 times fraction) over 3, capped at 1 (inferred). Draws below 0.1 power do not fire. The arrow leaves at speed 3.0 times the power, so a full draw gives speed 3 and base damage 6 (plus crit). Arrow inaccuracy is 1. Range note: the default targeting range is 15 blocks.
- Crossbow: full charge takes 1.25 seconds (25 ticks), reduced by 0.25 seconds per level of Quick Charge (1.0, 0.75, 0.5 seconds). Arrows fly at speed 3.15 (6.3 damage base, 7 after rounding up from 3.15 times 2 equals 6.3), fireworks at 1.6. Mobs fire at 1.6. Default range 8.
- Multishot adds 2 extra projectiles at 10 degree spread; Piercing adds pierce levels; Infinity saves ordinary arrows.

### 10.6.3 Trident

Thrown at speed 2.5 and deals 8 points. Loyalty makes it return; Riptide launches the wielder (water or rain required); Channeling summons lightning in a thunderstorm. A trident needs a 10 tick hold before it can be thrown. Impaling adds 2.5 per level against aquatic creatures (as with melee, see 10.8). A thrown Trident keeps 0.99 of its speed per tick in water.

### 10.6.4 Other thrown objects and projectiles

- Snowball: 0 damage, knockback only. Egg: 0 damage.
- Ender Pearl: 0 hit damage; on landing the thrower takes 5 points of Ender Pearl damage after teleporting.
- Wind Charge: explosion knockback without damage to blocks beyond triggering; type Wind Charge.
- Ghast fireball 6, Blaze fireball 5, Wither skull 8 (blue skull also applies the Wither effect, details in 10.9), Dragon fireball leaves a lingering cloud; Llama spit uses Spit.
- Splash and lingering potions: see 10.12.

## 10.7 Protection-Style Enchantments (Reflection Excluded)

Protection points are summed over all worn armor pieces (each piece's enchantment contributes its listed value per level of the enchantment, accumulated), the total capped at 20, and the damage multiplied by (1 minus total over 25). All armor-slot enchantments apply from any armor slot.

- Protection (max level 4): 1 point at level I, +1 per level (1, 2, 3, 4). Applies to every damage type except those that bypass invulnerability. Rarity weight 10. Exclusive with the other three Protection types.
- Fire Protection (max 4): 2 points per level (2, 4, 6, 8) against fire-category damage; also shortens burning time by 15 percent per level (15, 30, 45, 60 percent). Weight 5.
- Blast Protection (max 4): 2 points per level against explosion-category damage; also adds explosion knockback resistance of 0.15 per level. Weight 2.
- Projectile Protection (max 4): 2 points per level against projectile-category damage. Weight 5.
- Feather Falling (max 4): 3 points per level against fall-category damage (Fall, Ender Pearl, Stalagmite). Foot armor only. Weight 5. Not exclusive with the Protection family.

Resistance as a status effect is explained in step B of 10.2.3.

## 10.8 Enchantments

### 10.8.1 Mechanics shared by all enchantments

There are 43 enchantments. Each has: a maximum level; a weight (higher weight is more likely to be chosen at the enchanting table or by loot generation); a minimum and maximum "enchantment power" that depends on level; the set of items it can be applied to; a smaller "primary" item set (used when the enchanting table picks); an exclusivity group; an anvil cost; and the equipment slot(s) it is active in.

In the tables, "Min power" and "Max power" give the range of enchanting power in which a level is offered: each is a base value plus a step times (level minus 1), written as "base +step/L"; "flat" means the maximum does not grow with level. The enchanting table offers levels whose range contains the modified enchanting level. Table prices and the table algorithm are in another section.

Tags: Enchantments listed in the "in table" group are the 36 non-treasure enchantments; "treasure" ones are Binding Curse, Vanishing Curse, Swift Sneak, Soul Speed, Frost Walker, Mending, Wind Burst (not in the table, found only in loot, trades, or other means; trade prices for treasure enchantments are doubled). Random loot may carry any non-treasure enchantment plus Binding Curse, Vanishing Curse, Frost Walker, and Mending. Villagers trade the non-treasure ones plus both curses, Frost Walker, and Mending. Mobs spawning with equipment may receive any non-treasure enchantment (see 10.8.5). Curses are exactly two: Curse of Binding and Curse of Vanishing.

Exclusivity groups (an item cannot hold two members of the same group):

- Armor protection: Protection, Blast Protection, Fire Protection, Projectile Protection.
- Boots: Frost Walker and Depth Strider.
- Bow: Infinity and Mending.
- Crossbow: Multishot and Piercing.
- Damage: Sharpness, Smite, Bane of Arthropods, Impaling, Density, Breach.
- Mining: Fortune and Silk Touch.
- Trident: Riptide cannot be combined with Loyalty or Channeling (the group lists Loyalty and Channeling; Riptide refers to it). Loyalty and Channeling can be combined with each other.

Item groups used below: "armor" means helmets, chestplates, leggings, boots (leather, chainmail, copper, golden, iron, diamond, netherite, and the Turtle Shell helmet); "melee weapon" means swords and spears; "sharp weapon" adds axes; "weapon" adds the Mace; "durability" items are all armor, Elytra, Shield, swords, axes, pickaxes, shovels, hoes, Bow, Crossbow, Trident, Flint and Steel, Shears, Brush, Fishing Rod, Carrot on a Stick, Warped Fungus on a Stick, Mace, and spears; "mining" means axes, pickaxes, shovels, hoes, and Shears; "mining loot" the same without Shears.

### 10.8.2 Armor enchantments

| Enchantment | Max | Weight | Applies to | Min power | Max power | Effect per level | Notes |
|---|---|---|---|---|---|---|---|
| Protection | 4 | 10 | Armor | 1 +11/L | 12 +11/L | see 10.7 | exclusive armor group |
| Fire Protection | 4 | 5 | Armor | 10 +8/L | 18 +8/L | see 10.7 | exclusive armor group |
| Blast Protection | 4 | 2 | Armor | 5 +8/L | 13 +8/L | see 10.7 | exclusive armor group |
| Projectile Protection | 4 | 5 | Armor | 3 +6/L | 9 +6/L | see 10.7 | exclusive armor group |
| Feather Falling | 4 | 5 | Boots | 5 +6/L | 11 +6/L | 3 per level vs falls | none |
| Respiration | 3 | 2 | Helmets | 10 +10/L | 40 +10/L | oxygen bonus +1 per level (longer breathing) | none |
| Aqua Affinity | 1 | 2 | Helmets | 1 | 41 | underwater mining speed times 5 (removes the water penalty) | none |
| Thorns | 3 | 1 | Armor (chestplates primary) | 10 +20/L | 60 +20/L | see 10.8.6 | active in any slot |
| Depth Strider | 3 | 2 | Boots | 10 +10/L | 25 +10/L | water movement efficiency +1/3 per level (full at level 3) | exclusive with Frost Walker |
| Frost Walker | 2 | 2 | Boots | 10 +10/L | 25 +10/L | see below | treasure; exclusive with Depth Strider |
| Soul Speed | 3 | 1 | Boots | 10 +10/L | 25 +10/L | see below | treasure |
| Swift Sneak | 3 | 1 | Leggings | 25 +25/L | 75 +25/L | sneaking speed attribute +0.15 per level (0.15, 0.30, 0.45 added; base value unverified) | treasure |
| Curse of Binding | 1 | 1 | Armor, Elytra, skulls, Carved Pumpkin | 25 | 50 | the item cannot be taken off once worn | treasure, curse |

(Where "+11/L" means a step added per level above the first.)

Frost Walker: while the wearer is on the ground and not riding, walking over water turns a disk of water around the feet, one block under the feet, into Frosted Ice (age 0) where the block above is air and the water has nothing blocking it. Radius is 3 blocks at level 1 and 4 blocks at level 2, clamped between 0 and 16. It also makes the wearer immune to damage from hot floors and campfires. Soul Speed: on Soul Sand or Soul Soil (or while airborne from it) the wearer gains movement speed 0.0405 at level 1, +0.0105 per extra level, and the block's movement slowdown is removed; each step on those blocks has a 4 percent chance to cost the boots 1 durability. Soul Speed does not work while flying or riding.

### 10.8.3 Weapon, tool, and bow enchantments

| Enchantment | Max | Weight | Applies to | Min power | Max power | Effect |
|---|---|---|---|---|---|---|
| Sharpness | 5 | 10 | Swords, spears, axes | 1 +11/L | 21 +11/L | +1 damage at level 1, +0.5 each level above (1, 1.5, 2, 2.5, 3) |
| Smite | 5 | 5 | Weapons | 5 +8/L | 25 +8/L | +2.5 damage per level vs undead creatures (skeletons, zombies, Wither, Phantom and their variants) |
| Bane of Arthropods | 5 | 5 | Weapons | 5 +8/L | 25 +8/L | +2.5 damage per level vs Bee, Endermite, Silverfish, Spider, Cave Spider; on a direct hit also gives Slowness IV for 1.5 seconds at level 1, up to +0.5 seconds more per level (random between the two bounds) |
| Impaling | 5 | 2 | Trident | 1 +8/L | 21 +8/L | +2.5 damage per level vs aquatic creatures (Turtle, Axolotl, Guardians, Cod, Pufferfish, Salmon, Tropical Fish, Dolphin, Squid, Glow Squid, Tadpole, Nautilus, Zombie Nautilus) |
| Density | 5 | 5 | Mace | 5 +8/L | 25 +8/L | +0.5 smash damage per fallen block per level (level 1 gives 0.5) |
| Breach | 4 | 2 | Mace | 15 +9/L | 65 +9/L | enemy armor effectiveness reduced by 0.15 per level (0.15, 0.30, 0.45, 0.60) |
| Wind Burst | 3 | 2 | Mace | 15 +9/L | 65 +9/L | treasure; on a hit while the attacker has fallen at least 1.5 blocks and is not gliding, a blast of radius 3.5 pushes the attacker upward; knockback multipliers 1.2, 1.75, 2.2 by level; blocks are not destroyed |
| Knockback | 2 | 5 | Swords, spears | 5 +20/L | 55 +20/L | +1 knockback value per level (half a block-strength unit each, see 10.4) |
| Fire Aspect | 2 | 2 | Swords, spears, Mace | 10 +20/L | 60 +20/L | sets target alight for 4 seconds at level I, 8 at level II, on direct hits; also smelts mob drops that would cook (see below) |
| Looting | 3 | 2 | Swords, spears | 15 +9/L | 65 +9/L | raises mob drop quantities and chance for rare drops; also adds 1 percent per level to the chance that a mob drops its worn equipment when killed by a player |
| Sweeping Edge | 3 | 2 | Swords | 5 +9/L | 20 +9/L | sweep damage ratio 1/2, 2/3, 3/4 of the attacker's attack damage |
| Lunge | 3 | 5 | Spears | 5 +8/L | 25 +8/L | see below |
| Efficiency | 5 | 10 | Mining tools | 1 +10/L | 51 +10/L | mining efficiency attribute +(level squared plus 1) |
| Silk Touch | 1 | 1 | Axes, pickaxes, shovels, hoes | 15 | 65 | blocks drop themselves (details in block sections); block experience set to 0; also prevents bee spawns from mined beehives, shattering of decorated pots, ice melting, and infested block spawns; exclusive with Fortune |
| Fortune | 3 | 2 | Axes, pickaxes, shovels, hoes | 15 +9/L | 65 +9/L | raises block drop counts; effect is read by loot tables; exclusive with Silk Touch |
| Power | 5 | 10 | Bow | 1 +10/L | 16 +10/L | base arrow damage +1 at level I, +0.5 per level above |
| Punch | 2 | 2 | Bow | 12 +20/L | 37 +20/L | arrow knockback +1 per level |
| Flame | 1 | 2 | Bow | 20 | 50 | arrows ignite their targets for 5 seconds (100 ticks) |
| Infinity | 1 | 1 | Bow | 20 | 50 | shooting normal arrows uses none; exclusive with Mending |
| Multishot | 1 | 2 | Crossbow | 20 | 50 | +2 projectiles, spread 10 degrees; exclusive with Piercing |
| Piercing | 4 | 10 | Crossbow | 1 +10/L | 50 flat | arrows pass through +1 creature per level; exclusive with Multishot |
| Quick Charge | 3 | 5 | Crossbow | 12 +20/L | 50 flat | reduces charge time by 0.25 seconds per level; active in either hand |
| Loyalty | 3 | 5 | Trident | 12 +7/L | 50 flat | return acceleration 1, 2, 3; cannot combine with Riptide |
| Riptide | 3 | 2 | Trident | 17 +7/L | 50 flat | launching strength 1.5, 2.25, 3.0; works only in water or rain (inferred); active in either hand |
| Channeling | 1 | 1 | Trident | 25 | 50 | lightning on a thrown or melee hit during a thunderstorm when the target (or struck lightning rod) can see the sky |

Details:

- Fire Aspect smelting: Fire Aspect belongs to the group that smelts loot, so drops from creatures killed while burning from this effect, and some block drops, come out cooked.
- Lunge (spears): after a piercing spear attack, if the user is not riding, not gliding, not in water, and (for survival players) has hunger level 7 or more, the player is propelled forward with impulse 0.458 per level, spends 4 times level in hunger exhaustion, and the spear takes 1 durability damage. A lunge sound plays.
- Fire Aspect and Sweeping Edge apply through the sword; Knockback also applies to spears.
- Efficiency adds to mining speed only when the tool already mines the block faster than bare hand.
- Looting: the number of extra items it grants is in loot tables (another section).

### 10.8.4 Utility enchantments

| Enchantment | Max | Weight | Applies to | Min power | Max power | Effect |
|---|---|---|---|---|---|---|
| Unbreaking | 3 | 5 | Anything with durability | 5 +8/L | 55 +8/L | each point of durability loss is ignored with probability: non-armor 1/2, 2/3, 3/4 at levels I to III; armor 20, 26.7, 30 percent |
| Mending | 1 | 2 | Anything with durability | 25 | 75 | treasure; experience orbs repair worn or held damaged items, each point of experience restoring 2 durability; exclusive with Infinity |
| Curse of Vanishing | 1 | 1 | Durability items, Compass, Carved Pumpkin, skulls | 25 | 50 | treasure, curse; the item is destroyed when its owner dies instead of dropping |
| Luck of the Sea | 3 | 2 | Fishing Rod | 15 +9/L | 65 +9/L | fishing luck +1 per level |
| Lure | 3 | 2 | Fishing Rod | 15 +9/L | 65 +9/L | reduces fishing wait by 5 seconds per level |

Anvil cost base values (used when combining; the combining rules are in another section). Cost 1: Protection, Sharpness, Efficiency, Power, Piercing. Cost 2: Fire Protection, Projectile Protection, Feather Falling, Smite, Bane of Arthropods, Density, Knockback, Lunge, Quick Charge, Loyalty, Unbreaking. Cost 4: Blast Protection, Respiration, Aqua Affinity, Depth Strider, Frost Walker, Impaling, Breach, Wind Burst, Fire Aspect, Looting, Sweeping Edge, Fortune, Punch, Flame, Multishot, Riptide, Lure, Luck of the Sea, Mending. Cost 8: Thorns, Soul Speed, Swift Sneak, Binding, Silk Touch, Infinity, Channeling, Vanishing.

### 10.8.5 Where enchantments come from outside the table

- Equipment on spawned creatures: each enchantable piece is enchanted as if by a table level from 5 up to 22 (minimum cost 5, span 17), picked from the non-treasure group, with the level scaled by local difficulty (inferred).
- Pillagers spawn with a crossbow carrying Piercing I. Pillagers in later raid waves get Quick Charge I after wave 3 and Quick Charge II after wave 5. Vindicators in raids get a Sharpness I axe, and Sharpness II after wave 5.
- Endermen carrying blocks drop them as if mined with Silk Touch I.
- Enchantment display order in tooltips: Binding, Vanishing, Riptide, Channeling, Wind Burst, Frost Walker, Lunge, Sharpness, Smite, Bane of Arthropods, Impaling, Power, Density, Breach, Piercing, Sweeping Edge, Multishot, Fire Aspect, Flame, Knockback, Punch, Protection, Blast Protection, Fire Protection, Projectile Protection, Feather Falling, Fortune, Looting, Silk Touch, Luck of the Sea, Efficiency, Quick Charge, Lure, Respiration, Aqua Affinity, Soul Speed, Swift Sneak, Depth Strider, Thorns, Loyalty, Unbreaking, Infinity, Mending.

### 10.8.6 Thorns and other reflection effects

Thorns triggers whenever a creature wearing a piece with the enchantment is hit (any enchanted worn piece counts, from any slot). The chance per hit is 15 percent times the level (15, 30, 45 percent). On success the attacker takes Thorns damage between 1 and 5 points (random, inferred uniform) and the enchanted armor piece loses 2 durability. The reflected damage is the Thorns type, which is reduced by armor and enchantments normally. Several Thorns pieces roll independently (inferred).

## 10.9 Status Effects

### 10.9.1 General rules

- Each effect has an amplifier (stored from 0; displayed as level amplifier plus 1) up to 255, a duration in ticks (or infinite, shown as an infinity sign), and flags: ambient (from beacons and conduits; reduced particles), visible particles, and whether the icon shows.
- Categories: beneficial, harmful, neutral.
- A target holds at most one instance per effect. When a new instance of the same effect is applied: a higher amplifier replaces the current one (and if the new one is shorter, the previous becomes a hidden effect that returns when the stronger one ends); an equal amplifier with longer duration refreshes the duration; a lower amplifier with longer duration is kept as a hidden effect underneath and resumes when the stronger one ends. Particle visibility and ambient flags follow the newer.
- Effects tick down once per tick; those with a periodic action act when the countdown meets a condition (below). Instant effects act the moment they are applied.
- Undead creatures (skeletons, zombies and variants, Wither, Phantom) ignore Regeneration and Poison, and Instant Health harms them while Instant Damage heals them (inverted). Silverfish are immune to Infested; Slimes are immune to Oozing; some creatures are immune to specific effects (Wither skeleton and the Wither to Wither, Spiders and Parched to some of their own effects, nautiluses to Poison).
- Milk and the Totem of Undying clear all effects; a consumed totem then grants its own (10.2.4).

### 10.9.2 Table of all effects

For attributes: "per level" means multiplied by the level (amplifier plus 1). Colour is not listed.

| Effect | Type | Effect at each level | Notes |
|---|---|---|---|
| Speed | Beneficial | movement speed +20 percent per level | |
| Slowness | Harmful | movement speed -15 percent per level | at level 7 and above the movement speed would reach zero or below (inferred) |
| Haste | Beneficial | attack speed +10 percent per level; block breaking speed times (1 plus 0.2 times level) | Conduit Power gives the same mining bonus (highest of the two applies) |
| Mining Fatigue | Harmful | attack speed -10 percent per level; block breaking speed times 0.3 raised to the level | |
| Strength | Beneficial | attack damage +3 per level | |
| Weakness | Harmful | attack damage -4 per level | |
| Instant Health | Beneficial | heals 4 times 2 to the power amplifier (4, 8, 16, ...) | instant; harms undead |
| Instant Damage | Harmful | magic damage 6 times 2 to the power amplifier (6, 12, 24, ...) | instant; heals undead |
| Jump Boost | Beneficial | jump power +0.1 per level; safe fall distance +1 per level | |
| Nausea | Harmful | wobbling screen | blend timing parameters 150, 20, 60 ticks |
| Regeneration | Beneficial | heals 1 point whenever the interval of (50 shifted right by the amplifier) ticks elapses, only if below full health | interval 50, 25, 12, 6, 3, 1 ticks; amplifier 6 and above every tick |
| Resistance | Beneficial | 20 percent less damage per level | see 10.2.3 |
| Fire Resistance | Beneficial | immune to fire-category damage | |
| Water Breathing | Beneficial | no drowning | |
| Invisibility | Beneficial | invisible to sight and reduced detection range | |
| Blindness | Harmful | greatly shortened sight; also blocks critical hits (see 10.3.2) | |
| Night Vision | Beneficial | see in the dark | |
| Hunger | Harmful | exhaustion 0.005 times level every tick | players only |
| Poison | Harmful | 1 magic damage whenever (25 shifted right by amplifier) ticks elapse, never lowering health below 1 | intervals 25, 12, 6, 3, 1; undead immune |
| Wither | Harmful | 1 Wither damage every (40 shifted right by amplifier) ticks | can kill; Wither itself is immune |
| Health Boost | Beneficial | maximum health +4 per level (2 hearts) | |
| Absorption | Beneficial | on start, absorption raised to at least 4 per level; maximum absorption +4 per level | |
| Saturation | Beneficial | instant; adds (level) hunger points and 1 saturation | |
| Glowing | Neutral | outline visible through walls | |
| Levitation | Harmful | upward drift: vertical speed moves toward 0.05 per level (each tick closing 20 percent of the gap) | Shulker bullets give 200 ticks |
| Luck | Beneficial | luck attribute +1 per level | |
| Bad Luck | Harmful | luck attribute -1 per level | |
| Slow Falling | Beneficial | gravity limited to 0.01 per tick squared | |
| Conduit Power | Beneficial | haste like mining speed, longer underwater visibility and breathing | from Conduit |
| Dolphin's Grace | Beneficial | water drag 0.96 (faster swimming) | |
| Bad Omen | Neutral | triggers a raid omen when the player enters a village | see 10.9.4 |
| Hero of the Village | Beneficial | lower trade prices and gifts | |
| Darkness | Harmful | screen dims in pulses | blend time 22 |
| Trial Omen | Neutral | makes Trial Spawners ominous | |
| Raid Omen | Neutral | starts a raid when it expires | see 10.9.4 |
| Wind Charged | Harmful | when the creature is killed it releases a wind burst of radius 3 | |
| Weaving | Harmful | on death, spawns 2 to 3 Cobwebs near it | only if mob griefing is allowed or the victim is a player |
| Oozing | Harmful | on death, spawns 2 Slimes (size 2), limited by the cramming rule | |
| Infested | Harmful | 10 percent chance per hurt to spawn 1 to 2 Silverfish | |
| Breath of the Nautilus | Beneficial | ride-related air boost from nautilus mounts | from nautilus mounts, applied for 60 ticks at a time (inferred) |

### 10.9.3 Sources of effects

- Potions, splash, lingering, tipped arrows: see 10.10 to 10.12.
- Beacon: range 10 blocks per pyramid level plus 10, duration (9 plus 2 times levels) seconds; primary choices Speed, Haste, Resistance, Jump Boost, Strength, with Regeneration as the secondary (or a stronger primary).
- Conduit: 260 ticks of Conduit Power to players within 16 blocks per 7 frame blocks, only while in water or rain.
- Foods and consumables: Golden Apple gives Regeneration II for 5 seconds (100 ticks) and Absorption I for 2 minutes (2,400 ticks). Enchanted Golden Apple gives Regeneration II for 20 seconds (400 ticks), Resistance I for 5 minutes (6,000), Fire Resistance for 5 minutes, and Absorption IV for 2 minutes. Pufferfish gives Poison II for 1 minute (1,200 ticks), Hunger III for 15 seconds (300), Nausea for 15 seconds. Spider Eye gives Poison for 5 seconds (100 ticks). Poisonous Potato gives Poison for 5 seconds with a 60 percent chance. Rotten Flesh gives Hunger for 30 seconds (600) with 80 percent chance; raw Chicken Hunger for 30 seconds with 30 percent chance. Honey and Milk remove effects. Ominous Bottles give Bad Omen for 120,000 ticks (100 minutes).
- Creatures: Cave Spider bite Poison for 7 seconds (Normal) or 15 seconds (Hard), none on Easy; Husk bite Hunger scaling with local difficulty (140 ticks per effective difficulty point); Wither Skeleton Wither for 200 ticks (10 s); Stray arrows Slowness 600 ticks; Bogged arrows Poison 100 ticks; Parched arrows Weakness 600 ticks; Elder Guardian curse Mining Fatigue III (amplifier 2) for 6,000 ticks; Warden Darkness for 260 ticks (13 seconds); Shulker bullet Levitation 200 ticks; Bee sting Poison (duration depends on difficulty) and Pufferfish touch Poison (60 ticks); Illusioner blindness spell 400 ticks; Ghast, Blaze and Wither skulls as in 10.6; Witch throws harming potions at others and drinks Water Breathing, Fire Resistance, Speed for itself.
- Blocks: Wither Rose gives Wither for 40 ticks (2 s); Cobweb gives Weaving (details in the blocks section). Potent sulfur blocks give Nausea for 80 ticks to nearby players. Bell ringing gives Glowing for 60 ticks to nearby creatures (inferred). Completing a villager trade can give Regeneration for 200 ticks. Parrots fed a cookie get Poison for 900 ticks.
- Raids: winning gives Hero of the Village for 48,000 ticks (40 minutes). Bad Omen is gained by killing a raid captain.
- Mob conversions: curing a Zombie Villager involves Weakness, a Golden Apple, and then Strength on the converting villager; once cured it and a converted Hoglin show Nausea for 200 ticks.
- Totem of Undying: see 10.2.4.

### 10.9.4 Bad Omen and Raid Omen

Bad Omen acts every tick: if the player is a non-spectating player in a village on a difficulty above Peaceful, and no raid at that spot has reached the maximum omen level, it is replaced by Raid Omen for 600 ticks (30 seconds), and the position is recorded. When Raid Omen has 1 tick left it creates a raid at the recorded position or raises the existing raid's omen level.

## 10.10 Potions: Overview

A potion item carries a base potion type (a list of effect instances) and may carry custom effects. Three container forms exist: drinkable potion, splash potion, lingering potion. Effects are applied at the stated duration; duration scale differs by container: drinkable potion 1.0, splash potion 1.0, lingering potion 0.25 (so effects that come from a cloud last a quarter of normal), tipped arrow 0.125.

Water Bottle: no effects. Splashed, it damages water-sensitive creatures within 4 blocks (distance squared under 16) by 1 point of indirect magic, extinguishes burning creatures, extinguishes nearby fire blocks, and rehydrates Axolotls.

## 10.11 Potion Types (Durations)

Durations are given in ticks and as minutes:seconds. "Base" means the normal form, "Long" is the extended form (made with Redstone), "Strong" the amplified form (made with Glowstone); creating them is covered by another section.

Without effects: Water Bottle, Mundane Potion, Thick Potion, Awkward Potion.

| Potion | Base | Long | Strong |
|---|---|---|---|
| Night Vision | 3,600 (3:00) | 9,600 (8:00) | none |
| Invisibility | 3,600 (3:00) | 9,600 (8:00) | none |
| Leaping (Jump Boost) | 3,600 (3:00) | 9,600 (8:00) | level II, 1,800 (1:30) |
| Fire Resistance | 3,600 (3:00) | 9,600 (8:00) | none |
| Swiftness (Speed) | 3,600 (3:00) | 9,600 (8:00) | level II, 1,800 (1:30) |
| Slowness | 1,800 (1:30) | 4,800 (4:00) | level IV, 400 (0:20) |
| Turtle Master | 400 (0:20): Slowness IV and Resistance III | 800 (0:40): same levels | 400 (0:20): Slowness VI and Resistance IV |
| Water Breathing | 3,600 (3:00) | 9,600 (8:00) | none |
| Healing | instant, heals 4 (Instant Health I) | none | Instant Health II, heals 8 |
| Harming | instant, 6 damage | none | Instant Damage II, 12 damage |
| Poison | 900 (0:45) | 1,800 (1:30) | level II, 432 (0:21.6) |
| Regeneration | 900 (0:45) | 1,800 (1:30) | level II, 450 (0:22.5) |
| Strength | 3,600 (3:00) | 9,600 (8:00) | level II, 1,800 (1:30) |
| Weakness | 1,800 (1:30) | 4,800 (4:00) | none |
| Luck | 6,000 (5:00) | none | none |
| Slow Falling | 1,800 (1:30) | 4,800 (4:00) | none |
| Wind Charged | 3,600 (3:00) | none | none |
| Weaving | 3,600 (3:00) | none | none |
| Oozing | 3,600 (3:00) | none | none |
| Infested | 3,600 (3:00) | none | none |

Strong versions with level II use amplifier 1; Slowness IV in the Turtle Master potion is amplifier 3, Resistance III amplifier 2, and the strong Turtle Master has Slowness VI (amplifier 5) and Resistance IV (amplifier 3). There is no separate Decay or Absorption potion. The following potions form the group available in trades: Wind Charged, Oozing, Infested, Weaving, Night Vision (and long), Invisibility (and long), Fire Resistance (and long), Leaping (all three), Slowness (all three), Turtle Master (all three), Swiftness (all three), Water Breathing (and long), Healing (and strong), Harming (and strong), Poison (all three), Regeneration (all three), Strength (all three), Weakness (and long), Slow Falling (and long).

## 10.12 Splash and Lingering Behaviour

### 10.12.1 Splash potion

A thrown splash potion falls with gravity 0.05 per tick squared. When it hits a block or creature it shatters. Every living creature affected by potions whose bounding box is within 4 blocks horizontally and 2 blocks vertically of the impact (and whose distance squared is under 16) is affected. Strength falls off with distance: the proportion applied equals 1 minus the distance divided by 4 (so 1 at point-blank, 0 at 4 blocks). For an instant effect, the heal or damage is (proportion times the base amount, plus 0.5) rounded down. For a timed effect, the duration is proportion times the potion's duration times the duration scale, plus 0.5, rounded; if that comes to 20 ticks or fewer, the effect is not applied. Harmful damage from a splash counts as magic caused by the thrower.

### 10.12.2 Lingering potion

A lingering potion leaves a cloud of area effect at the impact point. Its starting radius is 3 blocks, lifetime 600 ticks (30 seconds), and a delay of 10 ticks before it begins affecting creatures. The cloud shrinks: each tick its radius decreases by its starting size divided by its lifetime (inferred), and every time it affects a creature the radius drops a further 0.5; it vanishes below 0.5 radius. The cloud height is 0.5 blocks; the maximum radius a cloud can have is 32. Every 5 ticks it applies its effects to creatures standing inside the radius, but each individual creature is re-affected only after a 20 tick delay. Instant effects are applied at proportion 0.5; timed effects use the lingering scale of 0.25. Creatures that cannot be affected by potions are skipped.

## 10.13 Unverified

- Exact weights of the mace smash knockback with distance; whether the bonus applies to creatures with the Wind Charged effect.
- The remaining spear parameters (damage multipliers, charge delays, and the dismount, knockback, and damage condition thresholds); the spear's actual attack damage beyond the attribute listed.
- Hoe attack and speed totals (inferred from partly read parameters).
- The precise guarded arc and the mob direction math of shield blocking beyond the 90 degree figure and the 5-tick delay.
- Whether the Thorns damage within 1 to 5 is uniform; the Guardian reflection interaction.
- The Bow draw power curve (stated from standard forms of the constants 20, 2, 3, and 0.1 that were seen).
- The meaning of some constants for fire types: soul campfire 2 points, and Lava's contact rule (4 points per tick of contact check).
- Exact effects of Looting, Fortune, and Silk Touch on specific blocks and drops (these depend on loot tables, documented elsewhere).
- Per-difficulty scaling of Wither skull Wither duration, Bee poison duration, and Husk hunger.
- Whether Riptide requires rain or water (inferred), and the armor and toughness attribute caps (appear as 30 and 20 in attribute tables, not directly confirmed).
- Per-material armor point values and toughness (documented in the items section).
- Beacon tier-to-effect mapping beyond the formula given.


# 11 Networking, Saving, Data Packs, Resource Packs, Server Settings, and the Hosted Service

This section describes how the game is split between an authoritative simulation and presentation clients, how the two talk, how worlds and player records are stored, how content packs extend or replace game content, which settings a dedicated server exposes, who may do what on a server, and what the hosted online service offers. Numbers come from the game's own constants and data; items that could not be confirmed are listed in 11.10.

## 11.1 Version and compatibility identifiers

The build described here carries the following identifiers.

| Identifier | Value | Meaning |
|---|---|---|
| Version name and id | 26.3 | Human-readable release name |
| Series | main | Release line; worlds from a different series are treated as incompatible |
| Stable flag | true (not a snapshot) | Snapshot builds use a separate protocol numbering |
| World (data) version | 5023 | Integer stamped into every saved world, chunk, player record, statistic file and advancement file; higher means newer |
| Network protocol version | 777 | Integer both sides must agree on to play together |
| Snapshot protocol base | 338, combined with a flag in bit 30 | Snapshot builds mark their protocol number with that high bit (inferred) |
| Resource pack format | major 97, minor 1 | Version of the resource pack layout this build expects |
| Data pack format | major 121, minor 0 | Version of the data pack layout this build expects |
| Language file format | 1 | Layout version of translation files |
| Management interface version | 3.1.0 | Version of the remote administration interface (see 11.4.6) |
| Build time | 2026-09-15 | Informational |
| Runtime requirement | Java 25 | Informational |

The marker for a world's data version is stored under a field named for the data version in saved files; when a file with an older number is loaded, a chain of upgrade steps ("data fixers") rewrites it step by step to the current number. A file stamped newer than the running game is a "future" world: the game warns that loading is risky and may corrupt it, and offers a backup-and-load, load-anyway, or cancel choice. Opening a world last played in an older version offers a warning and recommends a backup; a world that needs structural upgrading prompts "create a backup before upgrading". Worlds that use experimental settings, customized (legacy) world types, or that need an older release to convert are flagged with their own warnings. Downgrading a world is explicitly unsupported.

Pack compatibility is judged by comparing a pack's declared format range with the build's format: a pack is Compatible, Too Old, Too New, or Unknown (broken or lacking the declaration). Too Old, Too New, and Unknown packs can still be selected after a confirmation dialog warning that they may not work correctly; they are shown marked "incompatible".

## 11.2 The client and server split

### 11.2.1 Roles

The game is always two cooperating halves.
- The server is authoritative: it owns the world, runs all game rules, entity behaviour, redstone, spawning, damage, loot, and persistence, and validates everything a client claims to have done.
- The client renders the world, plays sound, reads input, and predicts the local player's movement and interactions so the game feels immediate. It holds only a partial copy of the world: the chunks near the player and the entities that the server chooses to tell it about.

There are three arrangements:
1. **Dedicated server**: a headless process, started separately, configured through the settings in 11.4, with persistent lists of operators, bans, and a whitelist. Many clients connect over the network.
2. **Single-player**: the client starts a private, built-in server inside the same program and connects to it through an in-memory channel rather than a network socket (no compression, encryption, or authentication round trip). From the rules' point of view it is the same server code.
3. **Local network hosting**: from single-player, the owner can publish the built-in server to the local network, optionally choosing a port, game mode, and whether cheats (commands) are allowed. A hosted local game accepts at most 8 players. A command exists to publish and unpublish (owner permission level). If the world is already hosted, the command reports the port instead.

### 11.2.2 Tick rate

The server simulates in discrete ticks. The default rate is 20 ticks per second, one tick every 50 milliseconds (confirmed by the default tick-rate value of 20 and its conversion to 50 ms). The rate can be changed at runtime by an administrator with a tick command (permission level 3), down to a minimum of 1 tick per second; the command can also freeze time, step a number of ticks, or "sprint" (run ticks as fast as possible and report the result). When the rate changes, all clients are notified so animation and time-dependent effects follow the server's pace.

Tick-related thresholds:
- The server is declared overloaded ("cannot keep up") when it falls behind by 20 ticks worth of time, which is one second; that warning repeats at most every 10 seconds, or every 100 ticks of lag.
- The reported average tick time is smoothed with a factor of 0.8 and tick statistics are kept over spans of 100 ticks.
- The status shown to server-list pings is rebuilt when more than 5 seconds old, and lists a sample of at most 12 online players.
- A dedicated server's watchdog treats a single tick that takes longer than the configured maximum tick time (default 60,000 ms, one minute) as a hang and shuts the server down with a crash report. A value of zero or below disables the check (inferred).
- A dedicated server with no players for the configured idle-pause period (default 60 seconds, or 1,200 ticks) stops advancing the world, saves once at the moment it pauses, and continues to service network connections. A value of zero or below disables pausing. It resumes when a player joins. Sprinting prevents pausing.
- A single-player built-in server also pauses while the pause menu is open (unless hosted to others), and saves when it pauses (inferred from the "saving and pausing" behaviour).

### 11.2.3 What is synchronized

The server sends the client, and keeps updating, the following; the client never invents authoritative state:
- Chunks within the view distance (blocks, block entities, lighting data), sent in batches, then incremental block changes, section changes, and block-entity updates.
- Entities within tracking range (position, motion, rotation, equipment, visible state, and metadata such as health bars, names, and poses), spawned and removed as they enter or leave range.
- The player's own state: inventory and open container contents, health, hunger, experience, effects, abilities, game mode, recipe book, advancements, statistics, scoreboard, boss bars, titles, chat, sounds, particles, world time, weather, difficulty, world border, and the game rule values that affect the client.
- Tags and registries (see 11.2.5), and the set of enabled experimental features.

Client-to-server traffic is limited to intentions: movement, actions (break, place, use, attack), inventory clicks, chat and commands, settings, and answers to challenges. The server checks each one.

### 11.2.4 Latency handling and trust

- **Prediction and correction.** The client moves its own player immediately and reports the new position every tick. The server re-simulates, and if the claimed position disagrees by more than a small tolerance it sends the player back to the corrected position. Block changes the client predicts are tagged with a sequence number and the server acknowledges each; the client discards its guess and shows the server's real result.
- **Movement validation.** A player moving faster than the server allows is "moved too quickly" and is teleported back. The check compares squared distance travelled against a limit of 100 per tick of elapsed move packets (300 when gliding with wings), scaled by the number of packets since the last server tick; sending more than 5 move packets in one tick counts as at most 1 tick of allowance (inferred from the program logic). Positions are also rejected if outside plus or minus 30,000,000 horizontally (inferred from the constants). Moves into blocked space are rejected as "moved wrongly" and corrected. Invalid movement data in a packet disconnects the sender.
- **Flight checks.** A player who is not allowed to fly and hovers (no support, no gravity effect) for more than 80 consecutive ticks (4 seconds) is kicked for "flying is not enabled on this server", unless the server's allow-flight setting is on. The same applies to vehicles.
- **Interaction reach.** Block and entity interactions are verified against reach distance with an added tolerance of 1.0 blocks for blocks and 3.0 blocks for entities; interactions beyond it are ignored.
- **Keep-alive.** Every 15 seconds the server sends a challenge; the client must reply before the next one is due, or it is disconnected for timeout. The owner of a single-player built-in server is exempt. A connection that has been closed is given 15 seconds to finish before it is forcibly dropped.
- **Login deadline.** A connection that has not completed login within 600 ticks (30 seconds) is dropped ("took too long to log in").
- **Chunk streaming.** The server sends chunks at an adaptive rate: it starts at 9 chunks per tick per player, adjusts according to how quickly the client acknowledges batches, and clamps between 0.01 and 64 chunks per tick; at most 10 unacknowledged batches may be outstanding. The client reports when it has finished loading terrain; the server waits up to 60 ticks for this.
- **Chat integrity.** Signed chat messages carry an index and acknowledgement window; a missed, reordered, out-of-order, or too many (4,096) unacknowledged messages disconnects the player. Unsigned or badly signed chat is rejected when secure-profile enforcement is on.
- **Packet rate limiting.** If the rate-limit setting is above zero, a connection that sends more packets per second than that number is disconnected ("exceeded packet rate").
- **Latency simulation.** The server has a built-in debugging latency simulator that can delay packets artificially; it is not a gameplay feature.

### 11.2.5 Connection phases and joining

A connection moves through fixed phases, each with its own set of messages; a client's first message declares an intention:
1. **Handshake**: the client announces its protocol version, the address it used, and its intent: ask for status, log in, or arrive by transfer.
2. **Status** (server-list ping): the server replies with its message of the day, version name and protocol number, current and maximum player count, a sample of at most 12 players (hidden when the hide-online-players setting is on), an optional icon, and whether secure chat is enforced; then a ping/pong measures latency. If the status feature is disabled, the connection is dropped. A mismatched protocol shows "incompatible version" in the list.
3. **Login**: the protocol version is compared; an older client is told the client is outdated and which version to use, a newer client is told the server is outdated. In online mode, the server and client perform an encrypted-session exchange and verify the player's account name and identity with the authentication service; if the service is unreachable the player is told the servers are down; verification failure says "failed to verify username". Optional compression is enabled (see 11.2.6). The server then checks, in this order: banned by account, not on the whitelist (when it is on), banned by address, and server full. Each failure produces its own disconnect message (with ban reason and expiry date where known). A "transfer" arrival is refused unless the server accepts transfers.
4. **Configuration**: the server and client agree on which official and extra packs they both have (so unchanged packs need not be re-sent), the server sends its registries (biomes, dimensions, damage types and so on), the enabled experimental features, tags, optionally a code of conduct that the player must accept, any server resource pack offers, server links, and stored cookies. Then both sides acknowledge finishing configuration.
5. **Play**: the world is live. On entering, the server loads the player's saved record (or creates a new player at the world spawn), announces "joined the game" (with a note if the name changed), sends the world and its nearby chunks, the player list, and the entity state, and the client shows a "loading terrain" screen until chunks arrive. A second login by the same account replaces the first ("logged in from another location").

When a player leaves (quit, kick, timeout, or shutdown), the server dismounts them, saves their record, statistics, and advancements, removes them from others' lists, and announces "left the game". On a single-player built-in server, the owner leaving stops the server.

Player information (such as list latency and display data) is refreshed to all clients every 600 ticks (30 seconds).

### 11.2.6 Wire format summary

- Messages are length-prefixed frames; the length is a variable-length integer of at most 3 bytes (21 bits) and may not be zero.
- Compression applies to frames at or above the compression threshold (default 256 bytes; a negative value disables it, inferred). Compressed frames may be up to 2,097,152 bytes compressed and 8,388,608 bytes uncompressed.
- With online mode, the stream is encrypted after the key exchange.
- Messages are grouped into bundles that the receiver applies together within one tick (used to keep multi-part updates such as entity spawns atomic).
- Strings are UTF-8 with length limits per field; integers may be fixed or variable length; positions pack three coordinates into one 64-bit value.
- Receiving a message that cannot be decoded or arrives out of phase disconnects with "invalid packet".

## 11.3 Server settings

### 11.3.1 Where they live

A dedicated server reads a plain text settings file of "name = value" lines in its working folder. Missing names take the defaults below; the file is rewritten with all current values. Some values can be changed while running (marked "live"); the rest need a restart.

### 11.3.2 Complete list

Network and identity
- **Server address**: the address to bind to; empty means all. Default empty.
- **Server port**: default 25565.
- **Online mode**: verify accounts with the authentication service. Default on.
- **Prevent proxy connections**: refuse connections whose address differs from the one the authentication service sees. Default off.
- **Use native transport**: use the operating system's optimized networking where available. Default on.
- **Network compression threshold**: default 256 bytes.
- **Rate limit**: maximum packets per second per player before disconnect; 0 means no limit. Default 0.
- **Accepts transfers**: whether the server takes players sent over from another server. Default off (live).
- **Enable status**: reply to server-list pings. Default on (live).
- **Hide online players**: omit the player sample from status replies. Default off (live).
- **Message of the day**: text in the server list. Default is a generic "A ... Server" phrase.
- **Status heartbeat interval**: seconds between periodic status heartbeats; 0 disables. Default 0 (live).
- **Enable code of conduct**: require players to accept the server's code of conduct on joining. Default off.
- **Bug report link**: optional link shown when the server reports problems.
- **Enforce secure profile**: require signed chat messages from verified account keys. Default on.
- **Log addresses**: record player network addresses in logs. Default on.
- **Text filtering configuration and version**: optional external chat filtering; default empty and 0.

Players and permissions
- **Maximum players**: default 20 (live). Operators with the player-limit bypass flag may join when full.
- **Whitelist**: admit only listed players. Default on in the list-handling code, though the shipped state is typically controlled by command (live).
- **Enforce whitelist**: when the whitelist is on and the list changes, remove connected players who are no longer on it. Default off (live).
- **Operator permission level**: level given to a player made operator without an explicit level. Default 4 (owner).
- **Function permission level**: level at which function files run. Default 2.
- **Player idle timeout**: minutes of no input before kicking; 0 disables. Default 0 (live; also settable with a command at permission level 3).
- **Spawn protection**: radius in blocks around the world spawn in which non-operators cannot change blocks. Default 16 (live). See 11.5.4.
- **Pause when empty seconds**: default 60 (live).

World and rules
- **World name**: folder name of the world. Default "world".
- **World seed**: text or number; empty picks a random seed.
- **Generate structures**: default on.
- **World type** and **generator settings**: world preset (default "normal") and a data object configuring it (flat world layers and so on); default empty.
- **Game mode**: default Survival; accepts a name or number 0 to 3 (live).
- **Force game mode**: apply the default game mode to every joining player rather than their saved one. Default off.
- **Difficulty**: default Easy; accepts a name or number 0 to 3 (live).
- **Hardcore**: world is hardcore (hard difficulty, one life). Default off.
- **Allow flight**: do not kick survival players for hovering. Default off.
- **Maximum world size**: radius limit in blocks, clamped to 1 to 29,999,984. Default 29,999,984.
- **Maximum chained neighbor updates**: cap on cascading block updates in one tick; default 1,000,000 (negative disables, inferred).
- **Initial enabled packs / initial disabled packs**: comma lists of data packs enabled or disabled when the world is first created. Defaults: the built-in default pack enabled; experimental packs disabled.

Performance
- **View distance**: chunks sent around each player, default 10; clamped to 2 to 32 (live).
- **Simulation distance**: chunks around each player in which the world is actively simulated, default 10 (live).
- **Entity broadcast range percentage**: scales how far away entities are tracked; default 100, clamped to 10 to 1000 (live).
- **Maximum tick time**: default 60,000 ms.
- **Command spam threshold seconds** and **chat spam threshold seconds**: windows for spam detection, default 10 each.
- **Sync chunk writes**: write chunk files synchronously for crash safety. Default on.
- **Region file compression**: algorithm for stored chunks; deflate (default), none, or lz4. An invalid value is a startup error.
- **Enable performance monitoring**: management beans exposure. Default off.

Remote administration
- **Enable remote console**, **console port** (default 25575), **console password**: remote command console; default off, empty password. **Broadcast console output to operators** and **broadcast remote console output to operators**: default on each.
- **Enable query**, **query port** (default 25565): the status query protocol; default off.
- **Management server**: an authenticated programmatic administration interface. Defaults: disabled, host "localhost", port 0 (unset), a randomly generated secret, transport security on, keystore path and password empty, allowed origins empty.

Resource pack offered to clients
- **Resource pack address**, **identifier**, **checksum** (a 40 hexadecimal digit hash; a legacy alias exists and is ignored with a warning if both are given), **require resource pack** (default off; when on, clients that refuse are disconnected), and **resource pack prompt** (a formatted message shown to the player). If an address is given without a checksum the server warns that clients will only refresh the pack when its name changes. If no identifier is given, a default is chosen with a warning.

Legacy: an obsolete "announce achievements" setting is read for backward compatibility only.

## 11.4 Permissions, operators, whitelist, and bans

### 11.4.1 Permission levels

There are five levels, numbered 0 to 4, each including everything below it.

| Level | Name | Typical access |
|---|---|---|
| 0 | All | Ordinary play: chat, a small set of informational commands (for example seed display and version in some contexts), messaging, the trigger command, listing players, team chat, help |
| 1 | Moderators | Reserved tier between all and gamemasters; no commands in this build require exactly this level |
| 2 | Gamemasters | Gameplay and world editing: teleport, give, summon, set block, fill, effects, game mode, game rules, difficulty, time, weather, execute, functions, data packs listing and enabling (with some sub-actions at 4), scoreboard, teams, loot, recipes, experience, enchant, attribute, damage, spawn setting, world border, world spawn, forceload, locate, place, particle, sounds, titles, say, schedule, random, reload, tag, kill, waypoint, stopwatch, post effects, dialogs, server pack control |
| 3 | Admins | Player management and server control: make or remove operator, ban and pardon by name or address, ban list, kick, whitelist, set idle timeout, tick, transfer, raid control, debug and configuration debug |
| 4 | Owners | Process-level control: stop, save all, save off, save on, publish and unpublish, performance profiling, flight-recorder profiling, and some data-pack operations |

Players below level 2 cannot use command blocks' elevated effects, and a player who is not an operator cannot open the command-entry restrictions on blocks that need them (inferred). Commands that need more permission than the user has simply are not offered or fail with a permission message. Commands that act on or from entities need an entity as the source; those needing a player say so.

There is also a finer-grained permission notion beside the numeric levels: separate permissions for using entity selectors, sending chat messages, sending commands, and receiving player or system messages. Together these default to granted for ordinary players.

### 11.4.2 Operators

- The operator list stores, for each operator, their account name, identity, permission level, and a flag for bypassing the player limit.
- A player becomes an operator through the operator command (level 3 required), optionally with an explicit level and bypass flag; otherwise the server's default operator level applies (4 unless changed). Removing an operator takes them off the list. Both changes are saved immediately and take effect on the player at once (their command list is refreshed).
- An operator's level is looked up from the list; non-operators have level 0.
- In single-player, the owner has level 4 if they are an operator of that world, otherwise whatever the cheats setting grants: with cheats allowed, level 2 (gamemaster); with cheats off, level 0. In a locally hosted game, guests get command access only if cheats were enabled when publishing. The kick command cannot be used in an offline single-player game, and cannot kick the owner of a local hosted game.
- Operators are exempt from spawn protection (11.5.4) and, when whitelisting is on, are admitted even if not on the whitelist.

### 11.4.3 Whitelist

When on, only players on the list, or operators, may join; everyone else is refused with "not white-listed". Commands (level 3) add or remove a player, list entries, switch the whitelist on or off, and reload the list from disk. Changes to the list are written immediately. If the enforce-whitelist setting is on, switching on or changing the list also removes connected players who are not allowed.

### 11.4.4 Bans

- Account bans and address bans are separate lists. Each entry records who created it, when, a source, an optional expiry (default "forever"), and a reason (default "Banned by an operator.").
- The ban command can target an offline account; the address ban command may take an address or an online player's name, and reports how many players it affects. Pardon commands remove entries. An expired ban stops applying.
- Banned players are refused at login (see 11.2.5), and those online are kicked.

### 11.4.5 Chat and command safeguards

Spam thresholds (above) rate-limit commands and chat. Commands that need elevated permission, are unrecognized, or will send a chat message in the player's name show a confirmation dialog on the client before running, and chat-sending commands must be run from the chat screen.

### 11.4.6 Remote administration

The remote console accepts password-authenticated commands over a network port. The management interface (version 3.1.0) is a separate authenticated programmatic channel with a shared secret, optional transport security, and an allowed-origins list.

## 11.5 Saving and world storage

### 11.5.1 Organization of a world

A world is a folder holding:
- A **level settings record** (a binary structured file) with a backup copy of the previous save. It contains the world name, the game time, the world spawn (position, angle, and dimension), the default game mode, difficulty settings (the difficulty and its lock), whether commands are allowed, an "initialized" flag, the enabled experimental features and any removed features, the data pack selection (enabled and disabled lists), the world generation settings (seed, structure generation, bonus chest, dimension setups), game rules, world border, time and weather clocks, the identity of the single-player owner, the list of server software brands that have touched the world, a "was modded" marker, the last-played timestamp, and the **version history**: for each version that has opened the world, its name, id, series, and snapshot flag. A legacy copy of the single player's data, if present, is migrated into the player records.
- A **session lock file**: a marker held while the world is open so two processes do not write the same world; opening a locked world fails.
- An **icon image** shown in the world list.
- **Per-dimension folders**: each dimension (overworld, nether, end, and any data-defined dimension) has its own storage of chunk regions, entity records, and points of interest, plus its own saved data (scoreboards, maps, raids, command storage, random sequences, and similar small global records).
- **Player records**: one binary structured file per player identity (position, inventory, ender chest, health, hunger, experience, effects, game mode and previous game mode, spawn point, recipe book, entered-nether position, and many small flags), with a backup copy.
- **Statistics**: one file per player in a text data format, stamped with the data version.
- **Advancement progress**: one file per player in the same text format, stamped with the data version; unknown advancements in the file are ignored with a log note.
- **Data packs folder**: packs belonging to this world.
- A generated-data folder, a world-specific resource pack bundle (sent to players who join), and an allowed-links file naming symbolic links that may be followed (links not listed are refused).
- Backups are made into a sibling backups folder when the game offers to back up before upgrading.

### 11.5.2 Chunk storage

- Chunks are stored in region files, each holding a 32 by 32 square of chunks (1,024 chunks). The format uses 4,096-byte sectors; a header table gives each chunk's sector start and count, plus a last-written timestamp table. Each stored chunk begins with a 5-byte header: length and a compression type code.
- Compression type codes: gzip (1), deflate (2, the default), none (3), lz4 (4), and 127 for a custom scheme. Chunks larger than about 1 MB (256 sectors) are stored in a separate overflow file and flagged in the header.
- Each chunk is a binary structured value holding its data version, position, status (how far generation reached), block sections (palette and packed index data per 16 by 16 by 16 section), biomes, height maps, lighting, block entities, tick schedules, structure data, and other state. Entities are saved in a separate entity record per chunk, and points of interest (villager workstations, beds, bells, portals) in a separate record.
- Region writes are serialized by a background worker; at most 128 chunk writes may be in flight; up to 200 chunks are saved per tick while unloading, with an "eager" save of up to 20 per tick and a 10-second cooldown between eager saves of the same chunk. The synchronous-writes setting makes the worker wait for each write to reach disk.

### 11.5.3 Auto-save and manual saves

- The server saves automatically on a timer starting at 6,000 ticks (5 minutes at the normal rate). Afterwards the interval is recomputed as 300 times the current tick rate, in ticks, with a minimum of 100 ticks; this keeps it near 300 seconds of game time when the tick rate changes. While sprinting, it is based on the actual average tick time. It also saves once when pausing empty, and on shutdown.
- An autosave writes player records, statistics, advancements, the level settings, loaded chunks that have changed, and saved data.
- Commands (level 4): save all (optionally flushing everything to disk immediately, with a message "saving the game" and then "saved the game" or an error mentioning disk space), save off (disable automatic saving, with a message), and save on.
- Player data is written when a player leaves, at saves, and when a record is about to be replaced; failures log "failed to save" and do not stop the server.
- A server shutdown saves everything before closing, and tells clients "server closed".

### 11.5.4 Spawn protection

Within the world's spawn dimension, a non-operator player cannot break or place blocks (or use certain interaction blocks) if the larger of their horizontal distances to the world spawn in either axis is no more than the spawn protection radius. A radius of 0 disables protection. If the server has no operators at all, spawn protection does not apply. Operators are exempt. This is a rule of the dedicated server; a single-player built-in server applies it only if configured likewise.

### 11.5.5 Binary structured data format

All persistent records and many network payloads share one self-describing tree format.
- It has 13 value kinds, numbered 0 to 12: end marker (0), byte (1), short (2), int (3), long (4), float (5), double (6), byte array (7), string (8), list (9), compound (10), int array (11), long array (12).
- A compound is a set of named entries, each stored as its kind number, a name, and the value, terminated by an end marker. A list stores one element kind, a count, then the elements without repeating the kind. Strings are length-prefixed UTF-8. Numbers are big-endian. Booleans are stored as bytes 0 or 1.
- The root is a single named compound. Files are usually compressed whole (gzip for level and player files); inside region files compression is per chunk.
- Safety limits: nesting depth may not exceed 512; a read has a default memory quota of 2,097,152 bytes when read from the network and 104,857,600 bytes for trusted uncompressed bulk reading; exceeding either aborts the read.
- A human-readable text form exists (used by commands and data files), with suffix letters marking number kinds, bracketed arrays, and quoted strings. Its grammar added numeric prefix and operation features at data version 4997 onwards.

### 11.5.6 Crash safety

Files are written to a temporary file and swapped in so that an interrupted save leaves the previous copy intact; the previous copy is kept as a backup beside the new one. Failure to read a record is logged and the record skipped or defaulted rather than silently repairing structure (a player record that cannot be read produces an "invalid player data" disconnect).

## 11.6 Data packs

### 11.6.1 What they are

A data pack is a folder or archive containing game content as structured data under a "data" tree, plus a descriptor. The built-in game content is itself a data pack (the "Default" pack) that is always present and always at the bottom. Data packs define: recipes, loot tables, advancements, predicates, item modifiers, structure files, tags, enchantments and their providers, damage types, banners and patterns, paintings, jukebox songs, instruments, mob variants (cats, chickens, cows, frogs, pigs, wolves, nautiluses and sound variants), trims, trades and trade sets, dialogs, dimension types, world generation (biomes, features, structures, noise settings, density functions, world presets, flat presets), chat types, test definitions, timelines, world clocks, trial spawner configurations, and functions.

### 11.6.2 Descriptor and compatibility

The descriptor carries a description (plain text or a translatable message), a minimum and maximum supported format (this build uses 121 for both for built-in packs), optional overlay entries (extra folders that apply only for a stated format range), an optional filter section that hides matching files from packs below it, and an optional list of experimental features the pack enables or requires.

### 11.6.3 Layering and conflicts

- Selected packs form an ordered list; the Default pack is at the bottom.
- When two packs define a file at the same location, the pack higher in the list wins entirely: the lower file is shadowed, not merged. Tags are the exception: a tag file can declare that it replaces earlier ones, but by default tag contents from all packs are merged into one set. Entries within a tag file may be optional, so a tag can reference content that may not exist.
- A new pack is placed at the top by default (or bottom for packs whose own preference says so); a pack marked fixed or required cannot be moved or disabled.
- Overlays within a pack apply in the order listed, after the pack's base content.
- Selecting or ordering packs in the creation screen validates the result ("validating selected data packs"); if loading fails, the player can go back or reset to the default selection.
- A reload command (level 2) re-reads all packs while the world runs; recipes, loot, advancements, functions, and tags update immediately. Registry-backed content such as dimensions cannot change after world creation.
- Players joining a server are sent the server's tags and registries; a client that gets an incomplete tag set is disconnected with a message to contact the operator.

### 11.6.4 Where packs come from

World-specific packs live in the world's own folder; a "world" source label marks them. Built-in optional packs carry a "built-in" or "feature" label. Server-delivered resource packs carry a "server" label. Local labels cover the player's own folder. Packs are listed as "name (source)".

### 11.6.5 Built-in optional packs and experimental features

Three optional built-in data packs are bundled in this build; each requires its own experimental feature flag, which also gets stored in the world's level settings and cannot be turned off after world creation:
- **Minecart Improvements**: improved movement for minecarts. It carries no data files of its own; it switches on alternative movement behaviour in the program. The client has an option for rotating the view with a turning minecart that only works in worlds with this feature on.
- **Redstone Experiments**: experimental redstone changes; likewise no data files, only a behaviour switch (it changes the order in which redstone wire updates neighbours).
- **Villager Trade Rebalance**: updated trades for villagers. It contains 81 trade definition files organized by profession and level (including librarian trades that sell enchanted books by village biome type: desert, jungle, plains, savanna, snow, swamp, and taiga, for levels 1, 2, 3, and 5, plus an emerald-for-book trade), 17 tag files adjusting trade and enchantment groupings, and 5 replacement loot tables for chests in the pillager outpost, jungle temple, desert pyramid, ancient city, and abandoned mineshaft.

The experimental flag set also includes the always-on base set; creation screens show a warning that experiments "might break".

Older feature packs named in the language file (bundles, locator bar, Update 1.20, Update 1.21, Winter Drop) are listed in display text but have no data in this build (see 11.10).

## 11.7 Resource packs

### 11.7.1 What they are

A resource pack is a folder or archive with a "assets" tree and a descriptor, applied on the client only. It affects presentation, never rules. Format version 97.1 is current; the pack screen shows "Available" and "Selected" columns, an Open Pack Folder button, and accepts drag-and-drop (invalid files are listed as "Non-pack entries"; the drop dialog asks to add the packs).

### 11.7.2 What a pack can replace

Anything in the built-in asset set, matched by identical location:
- **Textures** for blocks, items, entities, particles, user interface, environment (sun, moon, clouds, rain, end sky), mob effects, paintings, map decorations, trims, armour layers, colour palettes, and colour maps for grass, foliage, and dry foliage.
- **Texture atlases**, which declare how textures are stitched together (blocks, items, banner patterns, shield patterns, chests, shulker boxes, decorated pots, paintings, particles, map decorations, celestial bodies, and the interface).
- **Block states and models**: which model a block uses for each state, including random variants and multipart selection, and the geometry, rotations, tints, and lighting rules of block and item models; plus the item model definitions that choose a model by item state.
- **Equipment definitions**: how worn armour, mob armour, saddles, carpets, and harnesses are drawn.
- **Sounds**: the sound event list, which files each event plays, volume and pitch ranges, and subtitles.
- **Fonts**: provider lists mapping characters to bitmap or vector glyphs (default, alternate, illager-alt, uniform), with included shared tables.
- **Language**: translation files (JSON text maps); only one is built in with a second listing deprecated keys; a pack can add languages. Pack language entries override the built-in text per key, with missing keys falling back to the default language.
- **Shaders**: core shaders (blocks, entities, particles, clouds, glints, interface, lighting, depth and transparency handling, panorama) and post-processing effects (blur, creeper, spider, entity outline, invert).
- **Particles**: particle definitions listing which textures cycle.
- **Waypoint styles**: icon sets for the locator display.
- **Texts**: credits, ending text, post-credits text, and splash lists.
- **The pack icon** shown in the list.

### 11.7.3 Layering

Selected packs are stacked; for any resource, the topmost pack that contains it supplies it, falling back downward to the built-in assets. Order is controlled by moving packs between columns and up or down. Resources can be hidden from lower packs through the filter section of the descriptor. Language and font and sound lists merge by key across packs; textures and models replace whole files.

### 11.7.4 Server-supplied resource packs

A server may offer a pack (address, identifier, checksum, optional prompt) at configuration or later; the client may accept, decline, or fail. If the server's require setting is on, declining or failure disconnects with "this server requires a custom resource pack". Otherwise a prompt asks "Would you like to download and install it?" and the player's choice can be remembered per server (Enabled, Disabled, or Prompt). A server can have several packs, each with its own identifier, and can later remove one or all. Downloads are cached by identifier and checksum; the client keeps at most 20 downloaded packs. Failure to apply shows "server resource pack couldn't be applied". The hash check protects against stale files. Server packs are placed above the player's own selection.

## 11.8 The hosted service

The program ships only a thin stub for the hosted service; most of its behaviour lives on remote servers, so only what the interface text states is known.

- **Purpose**: a subscription-based, always-online private world for friends, owned and paid for by one person, who gets a free trial period of 30 days. Up to 10 friends can be present at once.
- **Ownership**: the owner invites players by name; invited players appear as normal users or as operators. The invite list shows its count; inviting a nonexistent name or a duplicate is refused with a message.
- **Invite codes**: the owner creates codes that others enter to join. Each code can be edited, set active or inactive, and given an expiry of 30 minutes, 1 hour, 6 hours, 12 hours, 1 day, 7 days, or never. The total number of codes is capped (the screen shows "used / maximum" and states a limit the server supplies). An invalid code is rejected.
- **World slots**: three slots per world, one active; the owner can switch slots, create a new world in an empty slot (new, template, adventure, experience, inspiration, or upload), or reset.
- **Minigames**: a rotating library that temporarily replaces the active world and can be ended to restore the original.
- **Backups**: automatic backups listed by date, each recording description, game mode, difficulty, seed, template, world type, enabled packs, and server version; the owner can restore one, reset, download the latest, or upload a world. Uploads are limited by size (too-big worlds are refused and the limit is shown), hardcore worlds cannot be uploaded, and oversized downloads warn that they cannot be re-uploaded.
- **Settings the owner controls**: world name and description, default difficulty and game mode, forced game mode, PvP, spawning of animals, monsters, and non-player characters (turning one off removes existing entities of that kind), command blocks, spawn protection, and render distance and simulation distance limits. Also a preferred geographic region for the server, shown on connect.
- **Subscription**: shows start date and time left in days or months, whether it renews automatically, and extension; an expired world cannot be edited and shows "expired"; the owner can close the world temporarily without cancelling.
- **Activity**: a per-day player activity feed and online players list.
- **Compatibility**: the service is not available to snapshot builds except through a free paired snapshot world tied to the main subscription; clients too old or on unsupported snapshots get an "incompatible client" message. Joining a world last played in a different version offers upgrade or downgrade, always creating a backup first; worlds of a different series are incompatible and need a new world; if the last version cannot be verified a backup is made on any change. The owner can restore if a friend upgrades the world.
- **Errors**: numbered service errors include client outdated, terms not accepted, download limit, upload limit, world locked, world out of date, user in too many worlds, invalid name, invalid description, and "service busy".
- **Join flow**: log in, connect to the world, the server region is displayed; a required custom resource pack triggers a download prompt first.

## 11.9 Edge cases and interactions

- The same world can be opened locally, uploaded to the hosted service, or served on a dedicated server; the stored format is identical, and the version history records each opener.
- A data pack disabled after use leaves its previously generated content in the world; stored items or blocks whose definitions vanish become unknown and are skipped or removed on load.
- An experimental feature, once enabled in a world, is recorded permanently.
- A paused server still accepts logins and answers status pings.
- Operators' permission level is checked at the time of each command, not only at login.
- Auto-save does not run while saving is switched off with the save-off command.
- The idle kick uses time since the player's last input, not time since login.

## 11.10 Unverified

- Exact meaning of permission level 1 gameplay effects; no command in this build requires it exactly. Whether any non-command rule uses it is unconfirmed.
- Per-command levels were read for the commands listed in 11.4.1; commands whose level was not individually checked (such as the player-facing "help", "list", "msg", and "trigger") are stated as level 0 by inference from having no requirement.
- Snapshot protocol composition (338 with bit 30) is inferred.
- The meaning of disabling values (zero or negative) for tick limit, compression threshold, neighbor update cap, and rate limit is inferred from conventional use.
- Movement validation thresholds are read from numeric constants but the exact formula is inferred.
- The per-chunk overflow-file threshold wording ("about 1 MB") derives from 256 sectors of 4,096 bytes.
- Folder layout for per-dimension storage is inferred from the presence of the relevant names, not traced end to end.
- The whitelist default stated for the settings file reflects the program default for the list-handling setting; the shipped default for new servers may be set elsewhere.
- Hosted-service limits (maximum invite codes, upload size, number of friends beyond the "10 at once" statement) are supplied by the remote service and are not in the program; the 30-day trial is from marketing text.
- The names of the older pack entries (bundles, locator bar, 1.20 and 1.21 updates, Winter Drop) appear in display text but their data was not found; their effects are unknown.
- Pause behaviour of the built-in single-player server while hosted to others is inferred.


# 12 User Interface, Controls, Chat, Text, and Options

This section describes everything the player sees on screen and every way the player talks to the game: menus, in-world overlays, controls, chat, text styling, language handling, accessibility, camera, and the full options list. All timings use the game's fixed rate of 20 ticks per second (one tick is 0.05 seconds). Values on the options screens that are sliders are stored as fractions between 0 and 1 unless stated otherwise, and shown as percentages or named endpoints.

## 12.1 General interface conventions

### 12.1.1 Interface scale

- Every screen is drawn on a virtual canvas whose size is the window size divided by the "GUI Scale" option.
- GUI Scale is a whole number. The value 0 means "Auto". The largest allowed value is computed from the window: the scale may not be so large that the canvas drops below 320 by 240 units. Auto chooses that largest allowed scale. The slider runs from Auto up to that window-dependent maximum.
- A separate hidden "debug interface scale" option (default "Unchanged") lets the debug overlay use its own scale.

### 12.1.2 Navigation and focus

- Every screen can be driven by mouse or keyboard. Tab and shift-Tab move focus between widgets; Enter activates the focused widget; Escape closes the screen (returning to the previous one) in nearly all screens. In tabbed screens, Ctrl+Tab switches tabs. In sliders, left and right arrow keys change the value; Enter first starts the change when the slider cannot be changed by keyboard directly.
- Lists (worlds, servers, key binds, languages) report "row X of Y" to the narrator when selected.
- Widgets carry tooltips that appear on hover or keyboard focus.

### 12.1.3 Widget kinds used by the screens

Buttons (including icon-only buttons), cycle buttons (click to step to the next value, a right-click or shift-click steps backwards), sliders (percentage, pixel, tick, or named-endpoint labels), check boxes, single-line text boxes, multi-line text boxes (books, command blocks), scrolling selection lists, tab strips, scroll bars, and popups. Cycle-button narration reads "Press Enter to switch to (next value)".

### 12.1.4 Backgrounds

Menus outside a world use a rotating panorama (its scroll speed is an accessibility option, section 12.9). Menus opened while in a world blur the world behind them by an amount set by "Menu Background Blur" (0 to 10, default 5). Lists and headers use tiled dirt-like panels with separators; in-world screens use alternative, more transparent panels.

## 12.2 Out-of-world screens

### 12.2.1 First-run accessibility prompt

On the very first start (while the "onboard accessibility" flag is still set), a welcome screen offers two buttons: enable the narrator (pressing Enter on the screen also does this) or open Accessibility Settings. It appears once; afterwards the flag is cleared.

### 12.2.2 Title screen

- Buttons: Singleplayer, Multiplayer, the hosted online service button (its name is the hosted service's brand), Options..., and Quit Game. Smaller icon buttons give a language chooser and the accessibility settings. A narrow bar (a friends icon) may appear when the friends feature is available.
- A yellow splash line is shown by the logo, drawn from a text file of one-line phrases; the option "Hide Splash Texts" suppresses it. A modded-client marker is appended to the version line when the client reports modifications.
- Multiplayer and online buttons are disabled with a tooltip when the account is barred from online play: reasons shown are a banned name ("You must change your name before you can play online"), a temporary suspension, a permanent suspension, or a general "Multiplayer is disabled" when account settings forbid it.
- In demo mode the Singleplayer slot becomes "Play Demo World" and an additional "Reset Demo World" button appears (it confirms deletion with the usual world-delete warning).
- On first launch some regions show a one-time notice screen; some builds show a warning if the system is 32-bit.

### 12.2.3 World selection ("Select World")

- A searchable list of saved worlds (search box hint "Search..."). Each entry shows the world name, the last-played date and time, the folder name, the game mode, a version note, a "Cheats" tag if commands are on, and an icon.
- Bottom buttons: Play Selected World, Create New World, Edit, Delete, Re-Create, Back.
- Warnings and gates shown on entry: world needs a file upgrade ("Upgrade and Play" with a recommendation to back up first); world from a newer version ("Load Anyway" after a corruption warning); world last played in a pre-release build (back up recommendation); world uses experimental features (details list); world is incompatible or in an unsupported series (cannot be opened); world locked by another running copy of the game; low disk space warning; customized worlds are no longer supported (offer to recreate with the same seed and properties).
- Edit World screen: rename, Reset Icon, Open World Folder, Make Backup (reports the backup size in megabytes), Open Backups Folder, Optimize World (a progress screen that upgrades chunk data; it can be cancelled), Export World Generation Settings (reports "Exported" or "Export failed"), Save.
- Delete asks "Are you sure you want to delete this world?" and states the world "will be lost forever".

### 12.2.4 Create World screen

Three tabs: Game, World, More.

- Game tab: World Name (default "New World"), Game Mode (Survival, Creative, Hardcore, Adventure, Spectator are the choices; each has a one-line description: Survival is exploring, building, crafting and fighting; Creative is unlimited resources, free flight, instant block breaking and invulnerability to monsters; Hardcore is Survival locked to Hard difficulty with one life; Adventure is Survival but blocks cannot be added or removed; Spectator is look but do not touch), Difficulty (Peaceful, Easy, Normal, Hard; locked to Hard in Hardcore), and Allow Commands (disabled for Hardcore and the demo).
- World tab: World Type (Normal and the other generator presets, with a Customize button for Superflat and single-biome worlds), seed entry ("Seed for the world generator", blank means random), Generate Structures toggle ("Villages, Shipwrecks, etc."), and Bonus Chest toggle.
- More tab: buttons for Game Rules (a searchable list), Experiments (toggles for experimental feature packs; they cannot be turned off after creation), and Data Packs. The screen shows the save folder that will be used.
- Superflat customization: a layer list (top to bottom) where each layer has a material and a height, with Remove Layer, a Presets button (a list of premade layouts, a "use preset" button, and a box for sharing a preset string). Single-biome customization offers a searchable biome list.
- Creating a world with experimental or deprecated settings shows a confirmation warning first.

### 12.2.5 Multiplayer server list ("Play Multiplayer")

- A list of saved servers with name, address (or "(Hidden)" when hiding addresses is turned on), the server's message of the day, player count shown as current/maximum, ping in milliseconds, a connection-strength icon, a version label and a hover list of some online players ("... and N more ..."). Status states: Pinging..., Can't connect to server, Can't resolve hostname, Incompatible version, (no connection), Old.
- Buttons: Join Server, Direct Connection (address entry), Add Server, Edit, Delete, Refresh, Back. LAN games found on the local network appear in the list ("New server found").
- Delete asks for confirmation. Edit/Add has a server name, an address, and a resource-pack mode (Enabled, Disabled, Prompt).
- When joining, a connecting screen cycles status text: Connecting to the server..., Logging in..., Negotiating..., Encrypting..., Joining world..., Transferring to new server..., Reconfiguring.... Failures show a Disconnected screen with the reason and a button back to the list. A "Waiting for Server" screen with a countdown on its Back button appears while the server is slow to answer a dialog.
- First-time multiplayer shows a safety warning screen; servers may require the player to accept a code of conduct (with a "do not notify again" check box) before joining. A resource pack prompt screen appears when a server recommends or requires a pack ("Rejecting this custom resource pack will disconnect you" for required packs).
- Opening a world to others is done from the pause menu ("Open to LAN"; the LAN options screen has a Multiplayer scope of Off, LAN or Online, and settings for other players: command access and Force Game Mode).

### 12.2.6 Loading and transitional screens

Loading overlay with the studio logo while resources load (the "Monochrome Logo" accessibility option makes its background black); "Loading terrain...", "Preparing spawn area: N%", "Saving world", "Saving chunks", "Retrieving statistics...", "Working...". A progress screen with a bar is used for conversions. An out-of-memory error screen and a data-pack failure screen (offering to continue in safe mode) exist for failure cases.

## 12.3 In-world screens opened by the player

### 12.3.1 Pause menu ("Game Menu" / "Game Paused")

Opened with Escape. In singleplayer the world's simulation pauses while it is open; in multiplayer it does not. Buttons: Back to Game, Advancements, Statistics, Give Feedback, Report Bugs, Options..., World Options... (shown in singleplayer or when the player has the necessary permission; it opens in-world difficulty, game mode, and game-rule settings with tooltips explaining why entries are disabled: hardcore, locked, or not an operator), Player Reporting (multiplayer; disabled with a tooltip when there are no players to report), a button for Open to LAN (singleplayer), a Server Links button (when the server provided links), a "Custom Options..." button (listing extra dialogs added by servers or content; its tooltip warns that custom options come from third parties), and Save and Quit to Title (in multiplayer the label is Disconnect). Icon buttons on the pause screen open Social Interactions and the player report draft. When the music toast option allows it, the song now playing is shown on the pause screen. Holding F3 and pressing Escape pauses without showing this menu.

### 12.3.2 Death screen

Appears when the player dies. Title "You Died!" (or "Game Over!" in Hardcore) and "Score: N" (the experience-points total). Buttons: Respawn (not in Hardcore); Spectate World (Hardcore only, switching to spectator); Title Screen (asks "Are you sure you want to quit?" for confirmation). Buttons are inactive for a short delay after dying so a stray click does not respawn the player immediately (inferred from program behaviour). The text of the death message is shown beneath the title and is hoverable.

### 12.3.3 Advancements screen

Opened with L (rebindable). Shows tabs along the top for each advancement tree (the root advancements: Story ("the heart and story of the game"), Nether, The End, Adventure, Husbandry, in the order given by the data), a scrollable canvas of icons joined by lines, and a counter of progress "completed/total" per tab. Each advancement frame is one of three types: task (square frame), goal (rounded frame), challenge (spiked frame). Colors on the icon show state: locked (dim), completed. Hovering shows title, description and, for partially completed multi-criteria advancements, a progress fraction. Dragging with the mouse scrolls; Escape or L closes. An empty tab says there is nothing there and displays a sad face.

### 12.3.4 Statistics screen

Opened from the pause menu. Three tab buttons: General, Items, Mobs.

- General: a sortable two-column list of the counters (examples of the entries: Jumps, Mob Kills, Player Kills, Number of Deaths, Time Played, Time with World Open, Time Since Last Death, Time Since Last Rest, Sneak Time, the many Distance entries by foot, sprinting, crouching, swimming, climbing, falling, flying, elytra, boat, minecart, horse, pig, strider, nautilus and happy ghast; Damage Dealt, Damage Taken, Damage Blocked by Shield, Damage Absorbed, Damage Resisted; Fish Caught, Animals Bred, Items Enchanted, Raids Triggered and Won, Bells Rung, Targets Hit, Traded with Villagers, Talked to Villagers, container opening counts for chests, ender chests, barrels and shulker boxes, "interactions with" counts for each workstation, and a few others). Distances are stored in centimeters and shown in the larger unit.
- Items: a grid with columns for Times Broken, Times Crafted, Times Mined (blocks), Times Used, Picked Up and Dropped; click a column header to sort (ascending, then descending). Rows are item icons.
- Mobs: for every creature, a row reading "You killed N (mob)" and "(mob) killed you N time(s)" with "never" variants when zero.
- While statistics are being fetched the screen shows "Retrieving statistics...". A value with no data shows a dash.

### 12.3.5 Social Interactions screen

Opened with P in multiplayer (message "only available in Multiplayer worlds" otherwise). Tabs: All, Hidden, Blocked; a search box; a row per player with face, name, online/offline status and buttons Hide in Chat / Show in Chat and Report. Reporting is disabled with a tooltip if the service is unavailable, chat is blocked, or the player has no verifiable messages. Blocking is managed through the player's account outside the game.

### 12.3.6 Friends screen

Opened with O when the friends feature is available. Tabs: Friends and Requests (received, sent); enter a profile name to send a request; accept, decline, cancel, remove; each friend shows presence (Offline, Online, Online in a world, LAN, server, or hosted realm). Toasts announce requests, acceptances, invitations to join a world, join requests and expirations. The presence visibility option (Full, Limited, Hidden) controls what friends see.

### 12.3.7 Reporting screens

Report Player offers three report types: Chat Messages, Player Name, Player Skin. A chat report opens a selection screen listing recent messages (the player selects which to report; surrounding messages are added for context; a count shows "N Chat Message(s) Selected"), then a category screen with the following reasons: Drugs or alcohol, Child sexual exploitation or abuse, Defamation, False Reporting, Harassment or bullying, Hate speech, Threat of harm to others, Non-consensual intimate imagery, Self-harm or suicide, Sexually inappropriate, Terrorism or violent extremism, and a generic "I want to report them". A comments box (length limited) and an attestation check box ("you confirm the information is accurate") are required before Send Report. Reports can be saved as a draft; quitting to the title with a draft present asks whether to keep it. Result screens report success or one of several error messages (service unreachable, malformed response, and so on).

### 12.3.8 Ban and restriction notices

Account bans (permanent or temporary, with remaining time), a banned-name notice and a banned-skin notice each have a dedicated screen with a reason, a code, and a link to a review page.

### 12.3.9 Dialog screens (server and content driven)

The game has a generic dialog system. Dialog kinds: notice (one button), confirmation (yes and no), multi-action (a grid of buttons, with a chosen column count), dialog list (a menu of other dialogs), and server links (a list of named links). Dialogs hold a title, an optional external title for the button that opens them, body elements (plain message text, or an item display), input controls (text input, true/false check box, number slider with a range, single-option cycling choice), and action buttons whose actions are fixed commands or templated commands filled from the inputs. Three dialogs ship with the game: Custom Options (a list drawn from a tag of dialogs; empty by default), Quick Actions (opened with G; also a list drawn from a tag; empty by default), and Server Links. Each has button width 310 and one column, with a Back button of width 200. A screen that was opened by a server warns that it is a custom screen and offers to reject it and disconnect.

## 12.4 Container screens

All container screens show the player's inventory (27 slots in three rows of nine plus the nine hotbar slots below) beneath the block's own slots. Shift-click moves a stack to the other side, double-click gathers matching items, dragging with the left button spreads a stack evenly, dragging with the right button deposits one item per slot, the number keys swap with the matching hotbar slot, the swap-offhand key swaps with the off-hand slot, and the drop key drops the hovered item (with Ctrl, the whole stack). Escape or the inventory key closes any container. Titles come from the block name unless noted.

- Inventory (player): 4 armor slots, off-hand slot, a 2 by 2 crafting grid with output, a live model of the player that turns to face the cursor, and the recipe book toggle. Active status effects are listed beside it (see 12.5.9). Opened with E.
- Crafting table ("Crafting"): 3 by 3 grid and result, recipe book.
- Furnace, Blast Furnace, Smoker: input slot, fuel slot, output slot, an arrow filling as cooking progresses and a flame shrinking as fuel burns; each has its own recipe book filter ("Showing Smeltable", "Showing Blastable", "Showing Smokable", "Showing Craftable", "Showing All").
- Chest / Large Chest / Ender Chest / Barrel / Shulker Box: 27 slots (54 for the large chest). A shulker box tooltip lists contents ("and N more...", "???????" if unknown). A locked container shows "(name) is locked!".
- Dispenser / Dropper: 3 by 3 slots. Hopper ("Item Hopper"): one row of 5 slots.
- Crafter: 3 by 3 grid whose slots can be individually disabled ("Click to disable slot"), with a result slot and a redstone-powered indicator.
- Brewing Stand: bottle slots, ingredient slot, fuel slot, a bubble animation and a fuel gauge.
- Enchanting table ("Enchant"): item slot and Lapis Lazuli slot, three enchantment option buttons; each shows the level requirement, a clue ("(name) . . . ?") written in an unreadable alphabet (a separate font, see 12.8.4) and a cost in levels and Lapis ("1 Enchantment Level", "N Lapis Lazuli"); a book on the table opens and shuffles as options update.
- Anvil ("Repair & Name"): two inputs, a name box limited to 50 characters, a result slot, and a cost line "Enchantment Cost: N" in green when affordable, red when not; "Too Expensive!" appears when the cost is 40 or more levels (in a non-creative game).
- Grindstone ("Repair & Disenchant"): two inputs and an output.
- Smithing Table ("Upgrade Gear"): template, base and addition slots with ghost icons showing what is expected; error tooltips "Item can't be upgraded this way" and "Add Smithing Template".
- Loom: banner, dye, banner pattern item slots; a scrollable grid of pattern previews with a scroll bar.
- Cartography Table: map, paper/other item and output slots with a preview.
- Stonecutter: input slot and a scrollable grid of result recipes.
- Beacon: pyramid-level-driven power choice buttons, a payment slot (accepts the five payment items), confirm and cancel icon buttons.
- Lectern: opens the book viewer (12.6.1) with page buttons and, for operators, a take-book button.
- Horse, donkey, mule, llama, camel, nautilus and similar rideable mobs: saddle slot, armor slot (or carpet / decor for llamas), and a chest grid of up to 5 columns by 3 rows when carrying a chest; a model of the creature turns with the cursor.
- Merchant (trading): described in 12.4.1.
- Creative inventory: described in 12.4.2.
- Command block, minecart command block, structure block, jigsaw block, test block and test instance block each open a configuration screen (12.6.3).

### 12.4.1 Trading screen

The screen is 512 by 256 texture units wide. The title reads "(profession) - (level name)" where the level names are Novice, Apprentice, Journeyman, Expert, Master (levels 1 to 5). A list of up to 7 trade buttons (88 by 20 units each) with a scroll bar (scroller 6 by 27 units inside a 139-unit track) lists the villager's offers; each button shows the price items, an arrow and the sold item. A crossed-out arrow marks a sold-out offer. Selecting a trade fills the two buy slots from the inventory if possible. A progress bar for the villager's level appears on the right when the villager can still level up, filling with experience. Hovering over an offer shows discounts or price changes. A note about restocking exists for villagers (legacy text: "Villagers restock up to two times per day").

### 12.4.2 Creative inventory

- Shown instead of the standard inventory when the player is in Creative mode. Title "Item Selection" for the item panel.
- Item area: 5 rows by 9 columns of slots with a scroll bar (scroller 12 by 15 units; greyed when everything fits). Below it the player's hotbar row.
- Tabs: laid out in a top row and a bottom row of up to 7 tabs each (tab size 26 by 32 units). The names available are: Building Blocks, Colored Blocks, Natural Blocks, Functional Blocks, Redstone Blocks, Tools & Utilities, Combat, Food & Drinks, Ingredients, Spawn Eggs, Consumables, Crafting, Operator Utilities (hidden unless the player has permission and the "Operator Items Tab" option is on), Search Items, Saved Hotbars, and Survival Inventory (a normal-looking inventory view with armor slots and a model). Which of these appear as tabs is not fully confirmed (see Unverified).
- Search Items: a text box filters by name; entering a hash sign followed by text searches item tags.
- Saved Hotbars: 9 saved rows of 9 items. Holding C (default "Save Hotbar Activator") and pressing a number key 1 to 9 saves the current hotbar into that row; holding X ("Load Hotbar Activator") and pressing a number loads it. A tooltip shows "Save hotbar with (keys)" and, after saving, "Item hotbar saved (restore with (keys))".
- A "Destroy Item" slot (trash) removes any stack dropped on it. Clicking an item takes a full stack; shift-click takes it into the hotbar; middle-click takes a full stack too.
- In Survival mode the Operator Utilities tab and other creative abilities do not appear.

### 12.4.3 Recipe book

Opened from the toggle button beside the inventory, crafting table and furnace-type screens. Tabs on the left group recipes by category; a search box ("Search...") filters; a toggle button shows only craftable recipes ("Showing Craftable" versus "Showing All", and the furnace variants). Recipes are paged (page indicator "N/M", Next Page and Previous Page buttons). Left-clicking a recipe auto-fills the grid from the inventory (a ghost image shows missing items); right-click shows alternatives ("Right Click for More"). New recipes are marked with a bouncing dot until viewed. Unlocking a recipe shows a toast (12.5.10).

## 12.5 Heads-up display

The HUD is drawn over the world whenever no screen is open (some elements remain behind open screens). The Toggle GUI key (F1) hides the whole HUD (hand and chat as well); it does not affect screens.

### 12.5.1 Hotbar

A 182 by 22 unit bar centered at the bottom with 9 slots, each 20 units wide. The selected slot has a 24 by 24 highlight frame. Select a slot with number keys 1 to 9, the mouse wheel (scrolling wraps around), or in Spectator the spectator menu. An off-hand slot appears to the left of the bar (right if the main hand is set to left) when the off-hand holds an item. The hotbar shows item stacks with counts, durability bars and cooldown overlays (a pale wipe).

### 12.5.2 Selected item name

When the selected item changes (different item or a different display name), its name appears above the hotbar and fades out. It stays for 40 ticks multiplied by the "Notification Time" option (default 1.0, so 40 ticks, 2 seconds). Empty hand or Spectator shows nothing.

### 12.5.3 Health hearts, armor, hunger, air

These sit above the hotbar (left side health and armor, right side hunger and air); they are hidden in Creative and Spectator modes (inferred from game-mode rules).

- Hearts: rows of 10 hearts, each heart 9 units wide with 8 unit spacing; each heart stands for 2 health points (half hearts for odd values). Maximum-health rows stack upward; row spacing shrinks when there are more than 2 rows (down to a minimum of 3 units, inferred). Absorption hearts appear as an extra gold set above. Heart styles: normal (red), poisoned (green), withered (black), frozen (icy), absorbing (golden); in Hardcore worlds the hearts use a distinct hardcore design. When the player takes damage, the lost portion blinks white for a short time (a few ticks); with Regeneration, one heart at a time bobs upward in a wave. At 4 or fewer hearts' worth of health or less (low health) the rows shake slightly (inferred).
- Armor: shown directly above the hearts as up to 10 armor icons (half and full), representing armor value points (each icon is 2 points); not drawn when the armor value is zero.
- Hunger: 10 food icons on the right, each full for 2 food points and half for 1; the icons are shaken at random when saturation is zero and food is low, and use a "hunger" (green-tinged) style while the Hunger effect is active.
- Air bubbles: 10 bubbles shown when the player's eyes are in water or air supply is below maximum; each bubble is 9 units; as air depletes, bubbles pop one at a time with a pop animation lasting 2 ticks, and an empty-bubble delay of 1 tick; pop sounds start at volume 0.5, pitch 1.0 and increase by 0.1 for every pop after the first 3 (volume) and after the first 5 (pitch). When the air is fully gone, the last bubbles shake.
- Mount health: while riding a creature with health, the hunger row is replaced by hearts for the mount (vehicle hearts, up to rows of 10), with air bubbles drawn above them.

### 12.5.4 Contextual bar (experience, locator, jump)

A bar above the hotbar that shows one of three things, chosen each tick:
- Jump bar: when riding a jumpable mount that is charging a jump (or whose jump strength is non-zero), a green-ish bar fills while the jump key is held; a cooldown variant shows while it recharges.
- Experience bar: a bar showing progress to the next level, with the level number above it in green, shown when the game mode awards experience. When there is a waypoint locator available, the experience bar only takes priority for 100 ticks (5 seconds) after experience changes; otherwise the locator is shown.
- Locator bar: a strip showing waypoints (other players, markers) as colored dots with arrows pointing up or down when they are above or below, relative to the view; shown when the player has any waypoints.
- Nothing is shown in modes without experience when no mount or waypoint applies.

### 12.5.5 Crosshair and attack indicator

- The crosshair (15 by 15 units) is drawn at the screen center in first person (and, for Spectator, only when targeting something interactable); it is not drawn in third person. A debug option adds a three-dimensional axes crosshair instead.
- Attack Indicator option (Off, Crosshair, Hotbar; default Crosshair): in Crosshair mode a small bar (16 by 4 units) fills under the crosshair as the attack cooldown recharges while the attack strength is below full; when it is fully charged and a living target is in range and the held item's attack cooldown delay exceeds 5 ticks, a full sword-like icon (16 by 16 units) appears under the crosshair. In Hotbar mode the progress bar appears beside the hotbar on the side of the main hand.

### 12.5.6 Boss bars

Each active boss bar (from a dragon, a wither, or command-created) is drawn at the top center. Bar width is 182 units, height 5. It shows the boss name above the bar. Colors: pink, blue, red, green, yellow, purple, white. Styles: solid (progress), or notched into 6, 10, 12 or 20 segments. Multiple bars stack downward, as many as fit in the upper part of the screen. Bars interpolate smoothly. A boss bar can also darken the sky, create fog, or play boss music when its flags say so.

### 12.5.7 Titles, subtitles, and action text

- Title: large text (4 times normal size) centered on screen with a smaller subtitle (2 times) beneath it. Default timings: 10 ticks (0.5 s) fade-in, 70 ticks (3.5 s) stay, 20 ticks (1 s) fade-out. A new title restarts the timer. Times can be changed by commands. Clearing removes both. Both are drawn with a dark backdrop.
- Action text (overlay message above the hotbar): shown for 60 ticks (3 s); when marked as animated (record-playing messages) its color cycles through the rainbow. Text fades during the last part of its time.
- Now-playing messages for music discs use the action text.

### 12.5.8 Chat on the HUD

Described in 12.7. Subtitles (closed captions) draw at the lower right (12.9.2). The sidebar scoreboard draws at the right edge, centered vertically, with up to 15 entries ordered by score then name (inferred), the objective name as header, and scores in red unless a custom number format is set. Player list overlay (Tab): see 12.5.11. The Spectator menu (12.5.12) draws at the bottom.

### 12.5.9 Status effect icons

Active effects with a visible icon appear at the top right as 24 by 24 unit squares placed 25 units apart. Beneficial effects run along the top row; harmful ones are placed on a second row below; further effects wrap into more rows. Ambient effects (from beacons or conduits) use a different frame. When an effect has 200 ticks (10 seconds) or less remaining it blinks, pulsing faster in the last 100 ticks (approximate; the blink rate steps with the remaining time). Permanent (infinite) effects do not blink. Effects are not shown on the HUD while a screen that lists them (the inventory) is open; the inventory lists them on the left with names, levels and remaining time, and in a compact icon-only mode when space is tight.

### 12.5.10 Toasts

Small slide-in cards at the top right, up to 5 on screen at once; more queue. Types: Advancement (task, goal, challenge, with title "Advancement Made!", "Goal Reached!", or "Challenge Complete!" and the icon; displays 5 seconds), Recipe unlock ("New Recipe(s) Unlocked!"; 5 seconds, cycling through icons when several), Tutorial (title, description, and a progress bar of width 154 by 1 units; used by the hints in 12.10.2), System toasts (one or two text lines wrapped at 200 units: used for packs, world saving problems, chat verification warnings, the unsecured server notice, narrator on/off, and reports), Now Playing (song title when the music toast option allows), and Friend toasts. Notification display time is not changed by the "Notification Time" option for advancement and recipe toasts (the option documentation says it "affects all notifications"; the exact scaling of toasts is unverified).

### 12.5.11 Player list (Tab)

Held key (default Tab). Shows connected players in columns of at most 20 rows each, with face, name (colored by team), and ping bars (a bar icon with five strengths; a question mark when unknown), optionally health as "Nhp" in some servers. Spectators are italic. A header and footer text can be set by the server. Sorted by team then name (inferred).

### 12.5.12 Spectator menu and game mode switcher

In Spectator mode, scrolling the wheel (or pressing the middle button, the "Select On Hotbar" key) opens a radial-like bar at the bottom with commands: Teleport to Player, Teleport to Team Member, plus Close Menu and page arrows; selecting a player shows a list of faces. The Game Mode Switcher (F3+F4) shows a row of four game-mode icons (Creative, Survival, Adventure, Spectator) with the current one marked; F4 steps to the next while F3 is held, and releasing F3 applies it; requires permission ("Unable to open game mode switcher; no permission").

### 12.5.13 Other HUD overlays

- Vignette: dark edge shading (toggled by "Show Vignette"; also used as a world border warning).
- Nether portal swirl overlay (alpha at least 0.2, scaled by the "Distortion Effects" option), nausea wobble overlay, pumpkin-head overlay, powder-snow freezing overlay, and the spyglass scope overlay with a black surround that scales in.
- Sleep darkening overlay when in bed.
- Autosave indicator (spinning icon at bottom right, 5 units padding) in singleplayer while a save runs; toggled by "Autosave Indicator".
- Demo overlay: "Demo time's up!" and remaining time text in demo worlds.
- Debug overlay (12.11).

## 12.6 Text-entry screens

### 12.6.1 Book and quill and written book

- Writable book edit screen: a page of up to 1024 characters; up to 100 pages (page indicator "Page N of M"), page turn buttons (next page on the right, previous on the left; turning past the last page adds one). Buttons: Sign (opens the sign screen), Done. The sign screen asks for a title of at most 15 characters, warns that signing is final ("it will no longer be editable"), and shows "Sign and Close". Signed books are Original, Copy of original, Copy of a copy or Tattered (generation labels). A written book shows "by (author)" and the generation. Right-clicking a lectern or a signed book opens the read-only view.
- Text editing supports cursor movement, selection, copy, cut, paste, select-all and word jumps with Ctrl.

### 12.6.2 Signs and hanging signs

Edit screen with 4 lines; each line is limited to 90 units of rendered width, line height 10; Enter or arrow keys move between lines; a "Done" button. The sign appears with its real texture and, in front, a flashing cursor. Hanging signs use their own background.

### 12.6.3 Command and structure related blocks

- Command block screen: a long command box (with command-suggestion popup), a mode button (Sequence, Auto, Redstone), a conditional/unconditional toggle, an Always Active/Needs Redstone toggle, a "Previous Output" display, and Done and Cancel.
- Minecart command block screen: command box and output.
- Structure block screen: mode (Save, Load, Corner, Data), name, position and size offsets, integrity, seed, mirror, rotation, detect size and show-boundingbox toggles, Save, Load, and so on.
- Jigsaw block screen: target pool, name, target name, final state, joint type, placement priority and selection priority numbers.
- Test block and test instance block screens for the in-development testing feature.

## 12.7 Chat and command entry

### 12.7.1 Opening the chat

- Press T (Open Chat) to open the chat screen with an empty line; press / (Open Command) to open it with a slash already typed. In bed the chat screen shows a "Leave Bed" button.
- The edit box accepts at most 256 characters. Pressing Enter sends. Normal text becomes a chat message; text starting with a slash is a command (the slash is stripped before sending).
- Escape closes without sending (unsent text is kept as a draft only if "Save Unsent Chats" is on; default off).
- Up and Down arrows recall earlier sent lines; the history keeps the last 50 command lines between sessions (stored in a file) and the session's messages in memory. Page Up and Page Down scroll the chat window, and the mouse wheel scrolls it by a fixed step (the program's scroll speed constant is 7). Clicking a name inserts it for messages; clicking a link prompts to open it (see 12.7.5).
- Command suggestions: while typing a slash command, a popup lists valid continuations; Tab cycles through them and accepts one; Up/Down move the highlight; the popup is colored by argument type. Controlled by "Command Suggestions" (default on). A command that is unrecognized, needs elevated permissions, or will send messages under the player's name, prompts "Confirm Command Execution" with buttons Run Command and Copy to Chat Screen.
- Line breaks and control characters pasted into the box are converted to visible escape sequences; the first line in a multi-line paste stays; characters not permitted in chat are stripped (inferred); the section-sign format marker may not be typed in normal chat.

### 12.7.2 Chat window

- The window stores up to 100 lines of history (older lines are dropped); each line breaks to fit the window width. Width ranges from 40 to 320 units (option "Width", default 100%, i.e., 320); height when the chat is open ranges from 20 to 180 units ("Focused Height", default 100%); when the chat is closed, only the last few lines show within the "Unfocused Height" (default 70 units, inferred from the slider default), and lines fade a few seconds after arrival (the fade time is not stated in the data I read; it is about 10 seconds in normal play, unverified).
- "Chat Text Size" scales text (default 100%), "Chat Text Opacity" (default 100%), "Line Spacing" (default 0%), "Text Background Opacity" (default 50%), "Chat Delay" delays new lines by 0 to 6 seconds in 0.1 steps (default none).
- A queued-message note "[+N pending line(s)]" appears when delay is on; clicking it shows the next message immediately.
- Chat visibility: Shown, Commands Only (shows system and command feedback but hides player messages), Hidden. When hidden, sending is disallowed ("Chat disabled in client options.").
- Messages are tagged with small icons: a gray bar on the left marks a "system" message; a red/yellow bar and a tooltip mark an unverified or modified message ("Unverified message. Cannot be reported", "Message modified by the server. Original:", "Filtered by the server."). A deleted message shows "This chat message has been deleted by the server."

### 12.7.3 Message types and formats

Every chat message has a type that sets its template. The types shipped in the data:
- Chat: "<name> message".
- Emote (me command): "* name action".
- Say command: "[name] message" (an announcement).
- Private message incoming and outgoing: gray, italic; the incoming form reads "(sender) whispers to you: message"; the outgoing "You whisper to (target): message" (the wording lives in the command text).
- Team message incoming and outgoing: "(team) <name> message" and "-> (team) <name> message"; the team label has a hover "Message Team".
- Narration form for each type: "(name) says (message)".
Other message sources: system messages (command feedback, join and leave notices "(name) joined the game", "(name) left the game", "(name) (formerly known as (old)) joined the game"), advancement announcements ("(name) has made the advancement [(title)]", "...reached the goal...", "...completed the challenge..."), death messages (see the damage section of the rules), and admin command feedback in brackets "[name: text]" in gray italics.

### 12.7.4 Secure chat and filtering

- Player chat is cryptographically signed; an account without a valid signing key, an out-of-order chain, an expired key, or an account setting that forbids chat results in messages such as "Chat disabled due to missing profile public key", "...expired profile public key", "...broken chain", "Chat received out-of-order. Did your system time change?" and the connection may be dropped for repeated violations (too many unacknowledged chat messages).
- "Only Show Secure Chat" (default off) hides all messages that cannot be verified as sent by that player and unmodified.
- "Hide Matched Names" (default on): hidden players are also matched by the sender name found in non-standard server messages.
- Players can be hidden or blocked individually in Social Interactions. A message from a hidden player is not shown at all.
- Servers can filter text; filtered messages show "Filtered by the server." or ("The server has hidden your message for some players.").
- Servers that do not sign chat trigger a one-time "Chat messages can't be verified" toast.

### 12.7.5 Links and clicks

Text components may have click actions: open URL, copy to clipboard, run a command, suggest a command (fills the chat box), change page in a book, and show a dialog; hover actions show text, item, or entity tooltips. With "Web Links" off, URLs are plain text. With "Prompt on Links" on (default), opening a link first shows a confirmation ("Are you sure you want to open the following website?", with Open in Browser, Copy to Clipboard, Back, and the warning "Never open links from people that you don't trust!"). Coordinates in messages show "x, y, z" with a tooltip "Click to teleport".

## 12.8 Text, formatting, and fonts

### 12.8.1 Formatting codes

Text can carry a legacy formatting marker, the section sign followed by one character (letters are case-insensitive). The codes:

| Code | Effect | Color value (hex) |
|---|---|---|
| 0 | Black | 000000 |
| 1 | Dark Blue | 0000AA |
| 2 | Dark Green | 00AA00 |
| 3 | Dark Aqua | 00AAAA |
| 4 | Dark Red | AA0000 |
| 5 | Dark Purple | AA00AA |
| 6 | Gold | FFAA00 |
| 7 | Gray | AAAAAA |
| 8 | Dark Gray | 555555 |
| 9 | Blue | 5555FF |
| a | Green | 55FF55 |
| b | Aqua | 55FFFF |
| c | Red | FF5555 |
| d | Light Purple | FF55FF |
| e | Yellow | FFFF55 |
| f | White | FFFFFF |
| k | Obfuscated (characters randomly change) | none |
| l | Bold | none |
| m | Strikethrough | none |
| n | Underline | none |
| o | Italic | none |
| r | Reset all styling | none |

A color code replaces the current color and clears the other styles; style codes stack until reset. Modern structured text components additionally allow any 24-bit color, shadow, the font to be chosen, translated text with arguments, scoreboard values, entity selectors, key bindings, NBT lookups, and the click and hover actions listed above. The "Colors" chat option (default on) can disable color in chat. Stripping formatting removes any marker followed by 0 to 9, A to F, K to O, or R.

### 12.8.2 Text rendering features

Drop shadow under most text; text with a "backdrop" box (titles, the sign preview); right-to-left languages are reordered by a bidirectional pass when the language flags it. The Text Background option chooses whether the dark strip behind text applies to chat only or everywhere. Dyed signs and glowing signs change text color or add outline.

### 12.8.3 Fonts

- Default font: a pixel bitmap font covering ASCII and Latin characters, with a large fallback Unicode bitmap font for everything else and a space-width provider.
- "Force Unicode Font" (default off) replaces the pixel font entirely with the fallback font. "Japanese Glyph Variants" (default depends on the chosen language: on for Japanese) swaps shared Han characters for Japanese forms.
- Special fonts: an enchanting-table alphabet (used for enchantment clues) and an illager-style alphabet (used in some in-world texts); both reuse the space provider and are chosen per text component.

### 12.8.4 Splash and other text files

Texts for the title splash lines, the credits roll (shown after finishing the game and available from Options > Credits & Attribution), and the end poem and the post-credits text are read from text files and shown as scrolling text.

## 12.9 Options screens

Options are saved in a plain text file in the game directory when you leave the screens, and a copy is broadcast to the server (language, view distance, chat settings, skin parts, main hand, text filtering preference, particle level). Settings screens open from Options... (title "Options"), which shows: a slider for FOV (default 70), a Difficulty cycle button (Peaceful, Easy, Normal, Hard, plus a lock button; in multiplayer it shows "Server Difficulty"; world-only), Online... (when available), then buttons for Skin Customization..., Music & Sounds..., Video Settings..., Controls..., Language..., Chat Settings..., Resource Packs..., Accessibility Settings..., Telemetry Data... (disabled with the note "Telemetry is disabled" when unavailable), Credits & Attribution..., and Done. Difficulty descriptions: Peaceful: no hostile mobs and only some neutral mobs spawn, hunger does not deplete and health replenishes; Easy: hostile mobs spawn but deal less damage, hunger drains health down to 5 hearts; Normal: standard damage, hunger drains health down to half a heart; Hard: mobs deal more damage, hunger drains all health.

### 12.9.1 Skin Customization

Seven toggles for visible skin layers: Cape, Jacket, Left Sleeve, Right Sleeve, Left Pant Leg, Right Pant Leg, Hat (all on by default; inferred); and Main Hand (Left or Right; default Right).

### 12.9.2 Music and Sounds

- A Master Volume slider and one slider per sound category: Music, Jukebox/Note Blocks, Weather, Blocks, Hostile Mobs, Friendly Mobs, Players, Ambient/Environment, Narrator/Voice, UI. All are 0 to 100%, default 100%.
- Device: a cycle button listing audio output devices (default "System Default").
- Closed Captions (default off): shows a caption for sounds at the lower right; each caption lasts 3 seconds; a looping sound stays at full brightness for 500 ms before dimming; arrows show the direction of the sound.
- Directional Audio (default off): uses head-related transfer function 3D audio instead of plain stereo.
- Music Frequency: Default, Frequent, Constant (default Default; "changes how frequently music plays while in a game world").
- Music Toast: Never, Pause Menu, Pause Menu and Toast (default Never).

### 12.9.3 Video Settings

The screen has a preset slider at the top and three headed groups: Display, Quality & Performance, Preferences. Every option with range and default:

| Option | Range or choices | Default |
|---|---|---|
| Preset | Fast, Fancy, Fabulous!, Custom | Fancy |
| Graphics API | Default, Prefer OpenGL, Prefer Vulkan (Experimental); needs restart | Default |
| Fullscreen | on/off | off |
| Exclusive Fullscreen | on/off | off |
| Fullscreen Resolution | list of display modes, or Current | Current |
| Menu/Dock Visibility (macOS only) | on/off | off |
| VSync | on/off | on |
| Max Framerate | 10 to 260 in steps of 10 (260 means Unlimited) | 120 |
| Reduce fps when | Minimized, AFK | AFK |
| GUI Scale | Auto, 1 up to window max | Auto |
| Brightness | 0 to 100% (labels Moody, Default at 50, Bright) | 50% |
| Render Distance | 2 to 32 chunks | 12 |
| Simulation Distance | 5 to 32 chunks | 12 |
| Chunk Builder | Threaded, Semi Blocking, Fully Blocking | Threaded |
| Chunk Fade Time | 0 to 2 seconds in 0.05 steps | 0.75 seconds |
| Smooth Lighting | on/off | on |
| Biome Blend | 1x1 (Off) to 15x15 in odd steps (Off, 3x3, 5x5, 7x7, 9x9, 11x11, 13x13, 15x15) | 5x5 |
| Clouds | Off, Fast, Fancy | Fancy |
| Cloud Distance | 2 to 128 | 128 |
| Weather Effect Radius | 3 to 10 | 10 |
| Particles | All, Decreased, Minimal | All |
| Entity Distance | 50% to 500% in 25% steps | 100% |
| Entity Shadows | on/off | on |
| See-Through Leaves | on/off | on |
| Show Vignette | on/off | on |
| Improved Transparency | on/off (experimental) | off |
| Mipmap Levels | 0 to 4 | 4 |
| Texture Filtering | None, RGSS, Anisotropic | None |
| Anisotropic Filtering | 2x, 4x, 8x (only with Anisotropic) | 4x |
| Menu Background Blur | 0 to 10 | 5 |
| Autosave Indicator | on/off | on |
| Attack Indicator | Off, Crosshair, Hotbar | Crosshair |

Preset behavior: Fast reduces visible rain and snow and disables transparency effects such as see-through leaves; Fancy "balances performance and quality"; Fabulous! uses screen shaders to draw weather, clouds and particles behind translucent blocks and water and may hurt performance. Changing any quality option individually moves the preset to Custom. Selecting Fabulous! on a graphics device on the game's unsupported list shows a "Graphics Device Unsupported" confirmation that displays the detected renderer, vendor and driver version and offers "Continue Without Support" or "Take Me Back". Changes that need a restart show "Some of your changes require a game restart to be applied."

### 12.9.4 Controls screen and Mouse Settings

Controls screen buttons: Mouse Settings..., Key Binds... and, in a list: Auto-Jump (default off), Sneak and Sprint and Attack/Destroy and Use Item/Place Block each as Toggle or Hold (all default Hold), Sprint Window (0 to 10 ticks, default 7; "time window in ticks where double-tapping the forward key activates sprint"), Quit Shortcuts (default on; when off, Alt+F4 or Cmd+Q no longer quit), Right Click Emulation (default off; macOS: Control plus left click acts as a right click), Operator Items Tab (default off).

Mouse Settings: Sensitivity (0 to 200%, default 50%; endpoints "*yawn*" and "HYPERSPEED!!!"), Scroll Sensitivity (0.01x to 10x on a logarithmic scale, default 1.0x), Discrete Scrolling (default off), Invert Mouse X (off), Invert Mouse Y (off), Allow Cursor Changes (default on; lets the cursor change shape over UI elements). Look speed formula (inferred): the slider fraction s gives an effective factor (0.6 times s plus 0.2) cubed, times 8 in normal mode.

Key Binds screen: a scrolling list grouped by category in this order: Movement, Gameplay, Inventory, Multiplayer, Miscellaneous, Creative Mode, Spectator, Debug. Each row shows the action name and the bound key. Click a key button then press a key or mouse button to rebind; Escape unbinds it (the key then reads unbound); a key already used by another action turns red and the tooltip names the conflicts ("This key is also used for:"). Each row has a Reset button; Reset Keys at the bottom restores all defaults. Key bindings are stored by physical key position (scancode-like codes), so they follow the physical layout. Everything on the list can be rebound except fixed keys (12.10).

### 12.9.5 Chat Settings

Options in this order: Chat (Shown, Commands Only, Hidden; default Shown), Colors (on), Web Links (on), Prompt on Links (on), Chat Text Opacity (100%), Text Background Opacity (50%), Chat Text Size (100%), Line Spacing (0%), Chat Delay (None; 0 to 6 seconds), Width (100%), Focused Height (100%), Unfocused Height (about 31%, i.e. 70 units), Narrator (Off, Narrates All, Narrates Chat, Narrates System; default Off), Command Suggestions (on), Hide Matched Names (on), Reduced Debug Info (off), Only Show Secure Chat (off), Save Unsent Chats (off).

### 12.9.6 Accessibility Settings

Narrator, Closed Captions, High Contrast (on adds a built-in high contrast resource pack if available; otherwise disabled with the tooltip "High Contrast resource pack is not available"), High Contrast Block Outlines (off), Menu Background Blur (5), Text Background Opacity (50%), Text Background (Chat or Everywhere; default Chat), Chat Text Opacity (100%), Line Spacing (0%), Chat Delay (none), Notification Time (0.5x to 10x, default 1.0x; "affects the length of time that all notifications stay visible"), View Bobbing (on), Distortion Effects (0 to 100%, default 100%; strength of Nausea and Nether portal distortion; at lower values nausea turns into a green overlay), FOV Effects (0 to 100%, default 100%; how much gameplay effects can change the field of view), Darkness Pulsing (0 to 100%, default 100%; how much the Darkness effect pulses), Damage Tilt (0 to 100%, default 100%; camera shake when hurt), Glint Speed (0 to 100%, default 50%), Glint Strength (0 to 100%, default 75%), Hide Sky Flashes (off; stops lightning from flashing the sky), Monochrome Logo (off), Panorama Scroll Speed (0 to 100%, default 100%), Hide Splash Texts (off), Narrator Hotkey (default on; Ctrl+B or Cmd+B toggles the narrator), Rotate with Minecarts (default off; only offered in worlds using the minecart improvements experiment), and a link button to an Accessibility Guide.

### 12.9.7 Language, Font, Online, Resource Packs, and others

- Language screen: a searchable list of languages with a Font Settings... button (Force Unicode Font, Japanese Glyph Variants) and a footer warning that translations may not be 100% accurate; Done applies and reloads.
- Online options: Servers (Allow Server Listings, default on; lets servers list the player's name in public status), the hosted online service (News & Invites, default on), Friends (Visibility: Full, Limited, Hidden; default Full; Allow Requests; In-Game Notification, default off; a friends list opener and an external account settings link).
- Resource Packs: two lists, Available and Selected, with drag and drop of pack files, an "Open Pack Folder" button, compatibility labels ("Incompatible", made for newer or older version, with a confirmation), and source labels (built-in, feature, local, server, world).
- Telemetry: the opt-in extra data toggle "Data Collection" (default off; "minimal" means only required data), with a viewer of sample data.
- Credits & Attribution screen.

### 12.9.8 Other stored settings (not on screens)

Advanced tooltips (F3+H, default off), pause on lost focus (default on), the last multiplayer address, hide server address (off), tutorial step (starts at Movement), joined-first-server flag, glDebug verbosity, native transport (on), skip multiplayer warning, field "started cleanly", and the full debug-screen layout.

## 12.10 Default controls

Key codes are physical positions. "Rebindable" is yes for all listed except where noted.

### 12.10.1 Bindings

| Category | Action | Default |
|---|---|---|
| Movement | Walk Forward | W |
| Movement | Strafe Left | A |
| Movement | Walk Backward | S |
| Movement | Strafe Right | D |
| Movement | Jump | Space |
| Movement | Sneak | Left Shift (hold or toggle) |
| Movement | Sprint | Left Ctrl (hold or toggle; double-tap forward also sprints) |
| Gameplay | Attack/Destroy | Left mouse button |
| Gameplay | Use Item/Place Block | Right mouse button |
| Gameplay | Pick Block | Middle mouse button |
| Inventory | Open/Close Inventory | E |
| Inventory | Swap Item With Off Hand | F |
| Inventory | Drop Selected Item | Q |
| Inventory | Hotbar Slot 1 to 9 | 1 to 9 |
| Multiplayer | Open Chat | T |
| Multiplayer | Open Command | / |
| Multiplayer | List Players | Tab |
| Multiplayer | Friends Screen | O |
| Multiplayer | Social Interactions Screen | P |
| Miscellaneous | Take Screenshot | F2 |
| Miscellaneous | Toggle Perspective | F5 |
| Miscellaneous | Toggle Cinematic Camera | unbound |
| Miscellaneous | Toggle Fullscreen | F11 |
| Miscellaneous | Advancements | L |
| Miscellaneous | Quick Actions | G |
| Miscellaneous | Toggle GUI | F1 |
| Miscellaneous | Toggle Spectator Shader Effects | F4 |
| Creative Mode | Save Hotbar Activator | C |
| Creative Mode | Load Hotbar Activator | X |
| Spectator | Highlight Players | unbound |
| Spectator | Select On Hotbar | Middle mouse button |
| Debug | Toggle Overlay / Debug Modifier | F3 |
| Debug | Debug Options | F3 + F6 |

Fixed, non-rebindable keys: Escape (close the screen or open the pause menu), Enter (send), arrow keys and Tab in text and menus, number keys in menus, Ctrl+B (narrator), F3 combinations whose key is listed below (the letter keys are rebindable as debug actions).

The mouse wheel scrolls the hotbar (one slot per notch, wrapping); in Spectator it scrolls the speed of flight and the spectator menu. Dragging in containers uses the three buttons as described in 12.4.

### 12.10.2 Debug key combinations (hold F3, press)

| Key | Action |
|---|---|
| A | Reload chunks |
| B | Show hitboxes toggle |
| C | Copy location as a teleport command; holding for 10 seconds crashes the game on purpose (a warning counts down "Crashing in N...") |
| D | Clear chat |
| G | Show chunk boundaries toggle |
| H | Advanced tooltips toggle |
| I | Copy data of the looked-at entity or block (client or server side) |
| L | Start or stop a performance profile (runs for a fixed time) |
| N | Cycle between the previous game mode and Spectator |
| P | Pause on lost focus toggle |
| Q | Print the list of these shortcuts to chat |
| S | Save dynamic textures to disk |
| T | Reload resource packs |
| V | Print client version info |
| X | Toggle improved transparency |
| 1, 2, 3, 4 | Profiling chart, FPS charts, network charts, lightmap texture |
| F4 | Game mode switcher |
| F6 | Debug options screen |
| Esc | Pause without the pause menu |

### 12.10.3 Tutorial hints

On a new world the tutorial shows toast hints in this order: Move with the movement keys and jump, Look around with the mouse, Find a tree and punch it ("Hold down (attack key)"), Destroy the tree, Craft wooden planks (recipe book help), Open your inventory, and later Social Interactions and a bundle-use hint. Each toast has a progress bar. The tutorial can be skipped by completing steps; it is recorded in the options.

## 12.11 Debug screens

### 12.11.1 Debug overlay (F3)

A text overlay on the left and right sides. Each line is a "debug entry" that can be set per entry to: Always, In F3 (visible only while the F3 overlay is on), In Overlay, or Never. Two preset profiles exist: Default and Performance. The entries are: game version, FPS, ticks per second, memory, detailed memory, system specs, looked-at block state and tags, looked-at fluid state and tags, looked-at entity and its tags, chunk render stats, chunk generation stats, entity render stats, particle render stats, chunk source stats, player position, section position, player speed, light levels, heightmap, biome, local difficulty, day count, entity spawn counts, sound mood, sound cache, post effects, GPU use, simple performance impactors; and the renderers entity hitboxes, chunk borders, 3D crosshair, chunk section paths, chunk section octree, chunk section visibility, water levels, heightmap visualization, collision boxes, entity supporting blocks, block light levels, sky light levels, solid faces, chunks on server, sky light sections. The "Reduced Debug Info" option (off by default) hides coordinates and other revealing lines, and some entries cannot be turned on while it is active.

### 12.11.2 Debug Options screen

Opened with F3+F6: a searchable list with two categories, "Debug Screen Text" and "Debug Renderers", a profile selector, a warning ("for testing purposes only"), and for each entry a cycle button with the four visibility states. Entries disabled by reduced debug info show "Not visible when debug info is reduced."

### 12.11.3 Game mode switcher

See 12.5.12.

## 12.12 Camera, field of view, and smoothing

- Perspectives (Toggle Perspective, F5): cycles First Person, Third Person Back (camera behind the player), Third Person Front (camera in front looking back), then back to First Person. Third person distance is 4 blocks behind or in front, shortened if blocks are in the way. In third person the crosshair is hidden.
- Field of view: slider from 30 to 110 degrees, default 70 ("Normal" at 70 is the label of the minimum in menu text; "Quake Pro" at 110). The held item and hand are drawn at a fixed 70 degree field. Effects that widen the field (sprinting, speed effects, bow draw, spyglass zoom, flying) scale with "FOV Effects".
- Cinematic camera (Toggle Cinematic Camera, unbound by default): smooths mouse movement by averaging with a smoothing filter of factor 0.5 (inferred) and gives smoother, slower look turns; when on, the mouse wheel does not change the hotbar in some versions (unverified). The near clipping distance is 0.05 blocks.
- Camera shake from damage is scaled by Damage Tilt; bobbing by View Bobbing.
- Look rotation uses the formula given in 12.9.4.
- Invert Mouse X and Y flip the respective axes.

## 12.13 Localization system

- Every visible string is looked up by a translation key in a language file. The English (United States) file is built in and always loaded first as the base; if the selected language differs, its entries are loaded on top, so a missing entry falls back to English; a missing English entry shows the key itself (inferred).
- The selected language is stored in the options as a code (default "en_us"). A language comes from a pack's metadata, giving a region, a name, and whether it reads right to left (bidirectional). The Language screen lists every language in loaded packs, and "Done" reloads resources. If the chosen language's file is empty or missing, a message says "Translation file for (language) was empty or missing. Restart your game and launcher, then try again."
- Resource packs may add or override entries; later packs in the stack win.
- A list of deprecated translation keys ships with the data to flag removed keys.
- Strings use positional arguments (percent-s, or numbered like 1$) and may use a percent sign doubled to show one.
- Plural-like wording is handled by always including "(s)" in the English text.
- Placeholders in key hints (for example, "Press (key) to dismount") insert the player's current binding name.
- Regional compliance: a data file defines timed play-time reminders for specific regions (a notice after a delay and then each period, saying how many hours have been played and a note that excessive gaming may interfere with daily life).

## 12.14 Narrator and accessibility summary

- Narrator modes: Off, Narrates All, Narrates Chat, Narrates System (default Off). Hotkey Ctrl+B. Narrates focused buttons, sliders, lists, tab positions, screen titles, chat (chat narration style: "(name) says (text)"), and "Selected: (item)". A toast reports "Narrator Enabled" or "Narrator Disabled". If the system lacks a narrator, the option shows "Not Available".
- Other accessibility features: Closed Captions, Directional Audio, High Contrast, High Contrast Block Outlines, view bobbing, distortion, FOV effects, darkness pulsing, damage tilt, glint speed and strength, sky flash hiding, text background controls, menu blur, panorama speed, notification time, narrator hotkey, toggle versus hold for sneak, sprint, attack, and use, and sprint window.
- All widgets expose narration text and usage hints.

## Unverified

- The fade and lifetime of chat lines on screen when chat is closed (assumed about 10 seconds) was not found in the data read.
- Exact default visibility state of each debug entry in the Default and Performance profiles.
- Exact heart-shake rules, heart row spacing for large health, and low-health behavior; text of these items is inferred.
- Exact scaling of toast display time by the Notification Time option.
- Exact behavior of the mouse wheel in cinematic mode and the smoothing coefficient of the cinematic camera (0.5 in the program is inferred to be the smoothing factor).
- The unfocused chat height default of 70 units is inferred from a slider conversion.
- Default state of skin part toggles (assumed all on).
- Maximum number of players in the player list and the sort order.
- Exact fade of action text, subtitle placement details, and dismissal delay on the death screen buttons.
- Which chat characters are stripped, and details of the shift-click wheel behavior in chat.
- Which entries of the Statistics General list are shown for items with zero value (the screen appears to list only nonzero counters).
- Creative tab count and exact layout (the tab names are from the language file; a hidden Operator tab depends on permission).


# 13 Rendering, Models, Animation, Particles, Shaders, and Audio

This section describes how the game turns its world state into pictures and sound. The simulation itself runs at 20 ticks per second (one tick is 0.05 seconds); the picture is redrawn as fast as the chosen frame limit allows, independently of the tick rate. The in-world day is 24000 ticks (20 minutes). All tick values below can be converted with 20 ticks = 1 second.

Important note on sources: the game's data package defines which sound events exist only through their display names (subtitles) and through code; the actual sound files and the table that maps each event to its files are not part of the data examined. Therefore sound events are described by purpose and subtitle name, and the per-event file lists, variant counts, and per-event volume and pitch ranges are not specified here (see Unverified).

## 13.1 World drawing overview

### 13.1.1 Distances and what they control

Two separate player settings control how far the world reaches.

- Render distance: how many chunks (square columns of the world) around the camera are loaded and drawn. Selectable range 2 to 32 chunks; default 12 (the range and default are read from the option definition; the exact upper limit may differ on small-memory machines, inferred).
- Simulation distance: how far from the player the game ticks things (mob movement, crop growth, block updates, redstone). Selectable range 5 to 32 chunks; default 12. The hosted service describes it as the range around players where the game loads and applies changes. Chunks beyond simulation distance but inside render distance are still drawn, but nothing in them changes.
- Entity distance scaling: a multiplier from 0.5 to 5.0 (default 1.0) on how far away creatures and other entities are drawn.
- Weather effect radius: 3 to 10 blocks (default 10); the area around the camera in which rain and snow streaks are drawn.
- Biome blend: choices of 1 (off), 3, 5, 7, 9, 11, 13, or 15 blocks square (stored as 0 to 7, default 5x5). Block tints (13.4.4) are averaged over a square of this width.
- Chunk fade time: 0 to 2 seconds (default 0.75). Newly drawn chunks fade in from the fog colour over this time; 0 means they appear instantly.
- Frame rate limit: 10 to 260 in steps (260 means unlimited); default 120. Vertical sync is a separate on/off option.
- Field of view: 30 to 110 degrees, default 70 (labelled "Normal" at the low end and "Quake Pro" at the high end). A separate "FOV effects" scale (0 to 1, default 1) controls how much speed and potion effects change the field of view.
- Brightness (gamma): 0 to 1, default 0.5 (labelled "Moody" at 0, "Default" at 50 percent, "Bright" at 100 percent).
- Mipmap levels: 0 to 4, default 4. Texture filtering: none, anisotropic (with a level setting from 1 to 3 steps), or rotated-grid supersampling for sharper textures at angles.
- Screen distortion scale (0 to 1, default 1) controls the strength of the Nausea and portal wobble; at low values Nausea is replaced by a plain green overlay. Darkness pulsing scale (0 to 1, default 1) controls pulsing from the Darkness effect. Damage tilt (0 to 1, default 1) controls camera shake when hurt. Glint speed (default 0.5) and glint strength (default 0.75) control the enchantment shimmer.
- Particles setting: All, Decreased, Minimal.
- Cloud style: Fast or Fancy. See-through leaves option: when enabled, gaps in leaf textures are transparent; when off, leaves are drawn solid (a performance option).
- Graphics preset: Fast, Fancy, or Fabulous (or Custom).
  - Fast reduces the amount of visible rain and snow and disables transparency effects for blocks such as leaves.
  - Fancy balances quality; weather, clouds, and particles may not appear behind translucent blocks or water.
  - Fabulous uses extra screen passes so weather, clouds, and particles are correctly layered behind translucent blocks and water; it can seriously slow weaker devices.
- Improved transparency: an experimental option that uses full-screen passes (an order-independent method that accumulates all translucent layers and then composites them) so that looking through several layers of glass or water has no sorting glitches.

### 13.1.2 Chunk building and redrawing

The world is divided into chunk sections of 16 by 16 by 16 blocks (inferred from the 384-block overworld height, which is 24 sections, and the 256-block heights of the Nether and End). Each section is turned into a mesh (a batch of textured faces) in the background and re-built when any block, light level, or tint inside it (or on its border) changes. A "prioritize chunk updates" option chooses whether changes caused by the player are rebuilt first (the tooltip names settings of none, by player, and nearby). A section whose faces are completely hidden by neighbours is not drawn. Within a section faces are sorted into groups drawn in this order: solid blocks, cut-out blocks (pixels are either fully opaque or fully removed), then translucent blocks (see 13.1.6).

Face culling: a block model face can name the neighbouring side it faces (cull face). If the neighbouring block fully covers that side, the face is not drawn. Faces with no cull face (inner faces of slabs, stairs, and similar shapes) are always drawn.

Levels of detail: the game has no separate distant-terrain simplification; the only distance-dependent reductions are fog (13.1.5), mipmaps (textures shrink with distance), entity distance scaling, and the fast-graphics reductions above.

### 13.1.3 Lighting model

Each block position stores two light levels from 0 to 15: block light (from light-emitting blocks) and sky light (daylight reaching it). The final colour of every drawn surface is looked up in a small 16 by 16 table (the light map) indexed by those two levels. The table is rebuilt whenever the environment changes. For each cell:

1. Block level and sky level are each converted to a brightness with the curve level divided by (4 minus 3 times level), using level as a 0 to 1 fraction (steps of 1/15). This makes the low levels dim and the high levels bright.
2. Start with the ambient colour (the maximum of the dimension's ambient light colour and, if active, the Night Vision colour scaled by its strength).
3. Add the sky light colour times the sky brightness times a sky factor (the sky factor fades with time of day, thunder, and the dimension).
4. Add block light brightness times a tint colour. The tint (warm orange by default) is blended toward white by 90 percent times a parabolic factor of the block level, so the lowest and highest levels look whiter and middle levels look warmer.
5. If a boss bar is darkening the world, multiply by a reddish factor (0.7, 0.6, 0.6) in proportion to the darkening strength.
6. Subtract the Darkness effect scale (so that pulsing Darkness darkens everything), then clamp to 0 to 1.
7. Blend toward a brightened curve (one that lifts mid-tones using one minus the fourth power of one minus the strongest colour channel) by the brightness (gamma) setting.

Values per dimension (from the environment settings in the data):
- Overworld ambient light colour is a very dark grey (about 4 percent); the dimension ambient light value is 0.
- The Nether has ambient light value 0.1 and a warm brown ambient colour; sky light colour is bluish and its sky light factor 0, meaning no daylight contribution.
- The End has ambient light value 0.25 with a greenish grey ambient colour, and a purple sky light colour with sky light factor 0.

Day and night sky light is driven by a timeline of the overworld clock (period 24000 ticks). The sky light multiplier is 1.0 from tick 133 to tick 11867, falls to about 0.267 by tick 13670, stays there until tick 22330, and rises back to 1.0 by tick 24133 (that is, 133 of the next day). The sky light colour is white by day and a blue-violet (a muted blue tone) at night, transitioning ticks 11270 to 13140 and 22860 to 730. The sky light factor falls from 1.0 to 0.24 over ticks 11270 to 13140 and recovers between 22860 and 730.

Directional face shading: every face of a block is darkened by its orientation, independent of light level. In ordinary dimensions the multipliers are: top 1.0, bottom 0.5, north and south faces 0.8, west and east faces 0.6. In the Nether the multipliers are top 0.9, bottom 0.9, north and south 0.8, west and east 0.6 (flatter, because there is no sun). Models can switch shading off per element (used by flat cross-shaped plants and similar) or override the shading direction (used by flat decorations so all their faces light the same).

Entity and item lighting uses two fixed light directions: shading is the ambient factor 0.4 plus 0.6 times the sum of the two directional dot products (each clamped to 0 or more), capped at 1.

Emissive faces: a few model elements have a light emission value; the entity layer for glowing eyes and similar details is drawn without light map darkening (full brightness).

### 13.1.4 Smooth lighting and ambient occlusion

The "Smooth Lighting" option has settings Off, Minimum, and Maximum. When on, the brightness of each corner of a face is the average of the light at the face and its neighbouring blocks around that corner, and a corner touching solid blocks is darkened (ambient occlusion). This produces soft gradients at corners and edges. When off, a whole face takes a single flat light value. A block model can declare that it opts out of ambient occlusion (157 block models do so, mostly thin or non-cubic shapes such as plants and lanterns).

### 13.1.5 Sky, celestial bodies, clouds, fog

Sky and celestial bodies (overworld): the sky colour and fog colour are multiplied by day/night timelines. Sky colour multiplier is white from tick 133 to 11867, black from tick 13670 to 22330, with linear transitions. The fog colour multiplier goes the same way to a very dark blue-grey. Cloud colour multiplier goes to a dark blue-grey at night. The base overworld sky colour is a light blue; each biome overrides it slightly (for example deserts, badlands, and savannas use a more saturated blue, frozen and snowy biomes a paler cold blue, and the Pale Garden a flat grey). Base overworld fog colour is a pale blue. The sun and moon travel on a smooth curved path: the angle track goes from 540 to 180 degrees (moon) and 360 to 0 degrees (sun and stars), eased with a bezier ease, with the key at tick 6000. Star brightness is 0 in full daylight, begins to rise near tick 11732 (about 0.016), reaches 0.5 by tick 13228, stays at 0.5 until tick 22772, and falls to nearly 0 by tick 23758 (maximum of the keyed values). A sunrise and sunset glow is drawn as a coloured band at the horizon, with a ramp of warm colours (orange, then yellow-orange, then green-tinged at the ends) and low opacity, active mostly between ticks 11270 to 14192 and 21807 to 730.

Moon phases cycle over 8 days (192000 ticks): full moon at day 0, then waning gibbous, third quarter, waning crescent, new moon (day 4), waxing crescent, first quarter, waxing gibbous. The moon is drawn from one picture per phase (8 pictures). The sun and the End's flash have their own pictures in a separate atlas for celestial bodies.

Dimension skyboxes: the Overworld uses the normal sky (sun, moon, stars, clouds); the Nether has no sky at all and uses only fog; the End uses a fixed star-field sky texture. The End's sky colour is black, its fog colour near-black with a purple tint. A lightning flash in the End region is a sky flash with its own texture (End flash).

Clouds: a flat layer at height about 192.33 blocks in the overworld, tinted by the cloud colour (off-white with some transparency at about 80 percent alpha by day). Cloud style Fast draws flat clouds; Fancy gives them thickness.

Fog: every opaque and translucent surface is blended toward the fog colour by a value between 0 and 1. The final fog value is the larger of two linear ramps: an environmental one (based on straight-line distance from the camera; used for special conditions such as lava, water, or darkness) and a render-distance one (based on the larger of horizontal distance and vertical distance, so it forms a cylinder; this hides the edge of loaded terrain). Fog also has separate end distances for the sky and for clouds. Known fog settings:
- The Nether: fog starts at 10 blocks and ends at 96 blocks from the camera; fog colour depends on the biome (for example a dark red in Nether Wastes, near black red in the Crimson Forest, dark purple in the Warped Forest, dark teal in the Soul Sand Valley, and a grey-violet in Basalt Deltas).
- Swamp and Mangrove Swamp: underwater fog distance is multiplied by 0.85 (thicker water haze); the water fog colour is dark (swamp very dark olive).
- Lava: heavy short-range orange-brown fog (starts around negative 8, ends around 5 blocks when seeing normally, inferred); Powder Snow: pale blue-grey fog ending about 2 blocks; Blindness: dense fog ending about 5 blocks (inferred, with the fog fading as the effect ends); Darkness effect: black fog scaled by the effect strength (constants 15 and 0.75, inferred).
- Water: fog end distance scales with the biome's water fog distance and the viewer's recent time submerged (a 0.25 factor is applied for fast fade in; inferred).
- Overworld above the surface: render-distance fog begins near 90 to 100 percent of the render distance (inferred).

The world border is drawn as a translucent force-field wall using its own texture that scrolls, visible only near it.

### 13.1.6 Transparency ordering

Layers draw in this order: opaque terrain, cut-out terrain (leaves, plants, glass panes with alpha thresholds, discarding pixels whose alpha is below a cutoff), translucent terrain (water, stained glass, ice, slime) sorted back to front by section distance and within a section by face distance, then entities, particles, weather, and clouds. With Fancy graphics, particles, weather, and clouds are drawn before translucent terrain so they may be hidden behind glass or water; with Fabulous graphics or Improved Transparency, these are rendered to separate buffers and merged so they show through translucent blocks correctly. A texture can specify an alpha cutoff bias (cactus sides and tops, tripwire use a small bias of 0.1) and a mipmap strategy for how its transparent pixels are averaged at distance (leaves use a darkening cutout strategy; flowers, mushrooms, and amethyst buds use a strict cutout strategy; glass and redstone dust use mean averaging).

### 13.1.7 Biome-tinted colours

Some textures are drawn in greyscale and multiplied by a colour that depends on the biome, which gives the world smooth colour variation. A model face opts in through a tint index. Tinted blocks:
- Grass block top and overlay, tall grass, ferns and similar grass plants: grass colour. Taken from a 2D colour gradient picture indexed by the biome's temperature and downfall (cold-dry at one corner, hot-wet at another), unless the biome overrides it with a fixed colour. Fixed grass colours: Badlands family a dull tan-olive, Cherry Grove light green-yellow, Dappled Forest orange, Pale Garden grey-green, Sulfur Caves olive-yellow. The Dark Forest applies a darkening modifier, and the Swamp and Mangrove Swamp apply a swamp modifier (a grey-green noise-like tone that varies across the swamp).
- Leaves (all trees except those with fixed colours), vines, lily pads (fixed tone), bamboo leaves: foliage colour from a second gradient picture (same indexing), with overrides: Badlands family tan, Cherry Grove light green, Dappled Forest orange, Pale Garden grey-green, Swamp olive, Mangrove Swamp green. A third gradient picture gives a dry foliage colour (used for dry foliage blocks and leaf litter); overrides exist for Dark Forest, Dappled Forest, Pale Garden, Swamp, Mangrove Swamp.
- Some leaves have fixed item and block tints instead: birch and spruce leaves use constant tints; azalea leaves and cherry leaves are not tinted.
- Water: every biome has a water colour. Default is a medium blue; cold ocean and snowy/frozen water is a deeper blue-violet; frozen ocean is darker still; lukewarm and warm oceans a lighter cyan; Meadow a deep blue; Swamp a muddy grey-green; Mangrove Swamp teal; Cherry Grove light blue; Dappled Forest dark teal; Pale Garden blue-grey; Sulfur Caves green. Biomes also have a water fog colour (underwater haze colour; for example warm oceans use a very dark blue-green, deep lukewarm a dark navy).
- Redstone dust wires are tinted by power level (dark red at 0 through bright red at 15), stem fruits (pumpkin and melon stems) by growth stage, cauldrons filled with water by the biome water colour, flower beds (pink petals and wildflowers) and leaf litter by the foliage tint, and the stonecutter shows its saw in a tinted face.
- Item models can also tint: leather armor and other dyeable items use the item's dye colour (default for undyed leather is a brown, grey-brown), potions use the potion colour, fireworks use the star colours, and some items use a constant tint or the grass tint sampled for the item.
- Biome blending averages the tint over a square (13.1.1); at "Off" no blending is done and colour changes can appear as hard borders at biome edges.

Ambient biome particles and sounds use the same biome data and are covered in 13.5 and 13.7.

## 13.2 Model system

### 13.2.1 Block models

Every block model is a small file that may name a parent model and add to or override it. Parenting chains give inherited elements, display transforms, and texture names. Key parts:
- Textures: a map from names to texture pictures. A name beginning with the hash sign refers to another entry in the map (so a model can say "use the same texture for all sides"). A special "particle" entry names the picture used for break and landing particles.
- Elements: a list of boxes. Each box has a from corner and a to corner in sixteenths of a block (0 to 16, can extend slightly outside), per-face data, and optional rotation, shade, and light emission fields.
- Faces: up to six (down, up, north, south, west, east), each with an optional uv rectangle (default derived from the box), a texture reference, an optional cull face, an optional rotation of the picture by 0, 90, 180 or 270 degrees, and an optional tint index.
- Element rotation: rotates the box around an axis through an origin by an angle. Only multiples of 22.5 degrees up to plus or minus 45 are used in practice; the data uses 45 and negative 45 about the vertical axis (crossed planes for plants, fences, and similar), plus 22.5 and 45 steps about x or z for leaning shapes (such as bamboo, candles, and flower stems). Angles of 67.5 and 90 appear in a few special blocks. An optional rescale flag stretches the rotated box so it keeps its width.
- Ambient occlusion flag: per-model switch (see 13.1.4).
- Shade direction override: forces how an element is lit.
- Light emission: an element-level brightness (0 to 15) used by a few elements to render at fixed brightness regardless of surroundings.
- Display transforms: see 13.2.5.
- GUI light mode: models choose whether they are lit as a front-facing flat picture or from the side in inventory views (flat items use front lighting; cube-like items use side lighting).

Common parent templates: cube with all faces the same; cube with a different top, bottom, and side; cube with columns (log-like, up and sides, with horizontal variant); slabs (bottom and top), stairs (straight, inner corner, outer corner), cross (two crossed planes), crop (four planes in a hash shape), carpets, doors (eight parts: top and bottom, left and right hinge, closed and open), fence posts and sides, wall posts and sides (low and tall), glass pane sides, candle groups (one to four candles), flower pots, and the generic and handheld item templates.

### 13.2.2 Mapping block states to models

A block state file for each block maps property values to one or more models. Two styles:
- Variants: a list keyed by a full combination of property values (such as direction, half, and shape for a stair). Each entry names a model plus optional rotation about the x axis and the y axis in multiples of 90 degrees, and an optional texture-lock flag that keeps textures upright when the model is rotated (used for stairs, fences, walls, logs on their side, and similar). An entry may be a list of weighted models; the game then picks one at random, deterministically from the block position (used for natural blocks such as stone, dirt, grass, sand, and many plants).
- Multipart: the block is assembled from several models, each applied when a condition on properties holds (conditions can be a property equals value, several allowed values, or and/or groups of conditions). Used by fences, walls, glass panes, iron bars, fire, vines, redstone wire (and its side connections), chorus plant, multifaces, and many others with a post plus connected sides, or where each of several flags independently adds a part (for example candle count, sculk vein faces, bookshelf filled slots, brewing stand bottles, cake candles, hanging roots).

Properties seen driving model choice: facing direction and the four horizontal connections (north, east, south, west) and up/down, half, shape, powered, open, level, age, number of flowers or segments in a bed, which shelf slots are occupied, which brewing stand bottles are present, whether a leaf block is persistent, and whether a side chain is connected.

### 13.2.3 Item models

Each item has an item definition that chooses its model dynamically. Types of nodes:
- Plain model (most common, over 2200 uses).
- Condition: chooses between two sub-models using a yes/no property.
- Select: chooses a sub-model by value (for example trim material, which display context, block state, or what is loaded).
- Range dispatch: chooses by a numeric value with thresholds (compass angle, clock time, bow draw time, crossbow charge, fishing).
- Composite: stacks several models (for example layers of tinted parts).
- Special: draws a model produced by code instead of a flat picture, used for shulker boxes (17 colours), banners (16 colours), chests, copper golem statues (24 variants), decorated pots, heads and player heads, the conduit, shields, tridents, and the bundle.
- Empty/constant: fixed model or fixed numeric value.

Properties used: using item, use duration, use cycle, held or lodestone compass target, local time and world time (clock), fishing rod cast state, broken (elytra), crossbow charge type (arrow or rocket) and pull progress, dimension context, bundle selected item, block state of a placed block, and trim material (29 trim-variant uses).

Specific dynamic items:
- Compass: 32 angle frames chosen from the angle to the target (spawn, lodestone, or recovery spot), with a separate set when tracking a lodestone; a spinning variant if no valid target (in Nether and End).
- Clock: 64 frames chosen from the time of day; the Nether and the End show a spinning clock.
- Bow: three pulling frames, switching at 0.65 and 0.9 of a pull measured in 0.05-second units (the scale is 0.05 per tick, so a full draw is 20 ticks for the fully drawn picture).
- Crossbow: pulling frames at 0.58 and 1.0 of pull progress, plus loaded-with-arrow and loaded-with-rocket pictures.
- Shield and trident: use a code-drawn model that is flipped (scale 1, negative 1, negative 1) when in hand; the trident uses a flat picture in the inventory, on the ground, in frames, and on shelves, and a different held picture while throwing.
- Armor trims: each trimmable armor piece has one model per trim material (a model per material, 11 for leather pieces) layered on the armor.
- Buckets, potions, and spawn eggs: flat pictures tinted by colour.

### 13.2.4 Atlases

Pictures are packed into shared large sheets (atlases) so that one draw call can use many textures:
- Blocks atlas: all block pictures, plus conduit textures, the bell body, and the enchanting table book.
- Items atlas: all item pictures, plus armor trim pictures generated by recolouring a base trim picture with each material palette (including "darker" variants used when the armor's own material equals the trim material).
- Particles atlas: all particle pictures.
- GUI atlas: interface sprites and status-effect icons.
- Separate atlases for celestial bodies, chests, decorated pots, shulker boxes, banner patterns, shield patterns, map decorations, and paintings.
- Fonts have their own bitmaps (see 13.4.6).

### 13.2.5 Display positions

Every item model can define separate placements (rotation in degrees about x, y, z; translation in sixteenths of a block; and scale) for these contexts: held in the right hand in first person, held in the left hand in first person, right hand in third person, left hand in third person, worn on the head, on the ground (dropped), in an item frame ("fixed"), in the inventory (GUI), and sitting on a shelf. Parent templates define the defaults:
- Flat items (generated template): ground scale 0.5, lifted 2; head rotated 180 degrees about y, translated up 13 and forward 7; third-person right hand scale 0.55; first person right hand rotated (0, negative 90, 25), translated (1.13, 3.2, 1.13), scale 0.68; fixed (in frame) rotated 180 about y at scale 1.
- Handheld tools: third-person hand rotated (0, negative 90, 55) for the right (mirrored for left) and translated up 4 and forward 0.5, scale 0.85; first person as flat items.
- Block-like items (the block template): inventory view rotated (30, 225, 0) at scale 0.625; ground scale 0.25 lifted 3; fixed scale 0.5; shelf rotated 180 about y at scale 1; third-person right hand rotated (75, 45, 0), lifted 2.5, scale 0.375; first person right hand rotated (0, 45, 0) at scale 0.4; first person left hand rotated (0, 225, 0) at scale 0.4.
Only 70 block-side models override these; the rest inherit them. A model can omit contexts, which then fall back to the parent.

## 13.3 Animated textures

A texture picture with several stacked frames animates when it has an animation description: either a plain frame time in ticks (default 1 tick per frame) or an explicit ordered frame list; optionally interpolating (cross-fading between frames). Texture options also include blur, clamp, alpha cutoff bias, and a mipmap strategy. Animated block, particle, and effect pictures in the data:

- 1 tick per frame (default): flowing water, stonecutter saw, soul fire (second layer), fire (second layer), nether portal, respawn anchor top, sculk catalyst bloom (top and side), sculk sensor active tendrils, vibration signal.
- 2 ticks per frame: still water, tall seagrass (top and bottom), seagrass, kelp and kelp plant, campfire fire, soul campfire fire, sculk sensor inactive tendrils, still lava (explicit frame order).
- 3 ticks per frame: flowing lava, firefly bush glow layer, conduit wind (both).
- 4 ticks per frame: lit smoker front.
- 5 ticks per frame: sea lantern.
- 8 ticks per frame: all six lanterns (plain, soul, copper, exposed, weathered, oxidized copper); the magma block (cross-fading, explicit frame order).
- 10 ticks per frame, cross-fading: crimson stem, warped stem, lit blast furnace front, all command block faces (back, front, side, conditional) for the normal, chain, and repeating command blocks.
- 20 ticks per frame, cross-fading: sculk, sculk vein, lit campfire logs (and soul variant).
- 3 ticks, cross-fading: sculk shrieker top when it can summon; 6 ticks cross-fading: ordinary sculk shrieker top.
- 300 ticks per frame, cross-fading with explicit frame order (15 seconds per step): prismarine.
- Fire layers: the first fire layer cycles all 32 frames in an order offset by half (starting at the 17th frame); the second layer plays at default speed.
- Lava still plays a ping-pong sequence (frame 0 up to 19, back down to 1) at 2 ticks per frame.
- Interface sprites animate too (hotbar-style widgets, toast backgrounds, recipe book highlights, advancement frames, tooltips, social screen backgrounds), as do the enchanted glint pictures (they scroll), pumpkin blur, nausea overlay, vignette, villager profession overlay textures (several professions have shimmering badges), and armor trim pictures (all humanoid and legging trims have animation descriptions).
- Particle sprites: each particle type has an ordered list of pictures (13.5), and the particle animates through them over its lifetime rather than by a fixed tick rate.

Animated entity textures: the end portal and end gateway use a shader (13.6), not an animated picture.

## 13.4 Entity rendering

### 13.4.1 General pipeline

Creatures and entities are drawn from model definitions in code made of box parts arranged in a skeleton (each part has a pivot, rotation, and child parts) with one picture per variant. Each frame, every entity is placed at the interpolated position between its previous and current tick positions (partial tick blending) so motion is smooth regardless of frame rate. Body rotation, head rotation, and limb swing are set from the entity's state (walk speed, age in ticks, hurt, attacking, sitting, and so on) by animation code and, for some creatures, by keyframe animations (warden, breeze, sniffer, armadillo, frog, camel, allay, creaking, copper golem, and others).

### 13.4.2 Layers

Each entity is drawn as a stack of layers on the same skeleton:
- Base picture (colour or pattern variant, for example sheep wool, cat and wolf variants, horse markings, tropical fish pattern layers).
- Equipment layers: armor drawn over the body. Every equipment set has a data description listing pictures per body type. Types (layer categories): humanoid, humanoid baby, humanoid leggings (armor on players, zombies, skeletons, piglins, armor stands, and similar); horse body, wolf body (wolf armor and armadillo scute armor), llama body (carpets, 16 colours plus trader llama decor), nautilus body, happy ghast body (16 harness colours), saddles for camel, camel husk, donkey, horse, mule, nautilus, pig, skeleton horse, strider, and zombie horse, and wings (the elytra, which can also use the player's own cape picture). Sets: leather, chainmail, iron, gold, diamond, netherite, copper, turtle scute, armadillo scute, saddle, elytra, trader llama (adult and baby), 16 carpets, and 16 harnesses.
- Dyeing: leather and a few others mark a layer as dyeable; the item's dye colour tints it. Undyed leather uses a grey-brown default. A second non-tinted overlay layer (for example the leather overlay or armadillo scute overlay) is drawn on top.
- Trim overlays: drawn from recoloured trim pictures per pattern and material; metal armor sets pair the trim material to a darker palette when the trim material is the same as the armor material (for example iron, copper, gold, diamond, netherite).
- Item held in hand, item on head, and blocks carried (enderman) are drawn with the display transforms of 13.2.5.
- Glowing layers: spider and enderman eyes, phantom eyes, and similar are fully bright eye layers (drawn emissive, ignoring the light map).
- Charge/swirl layers: creeper and wither armor energy swirl scrolling with time (drawn with a scrolling texture offset).
- Capes and elytra for players; held banners, shields, and tridents (code-drawn).
- Sheared, baby, and sleeping variants swap models or scale parts (babies use a larger head to body ratio and a scaled-down body).
- Shadow: a round dark blob picture under the entity, sized by the entity width and faded by distance to the ground and light level. It is not drawn for invisible entities.
- Name tags: floating text above entities (see fonts 13.4.6); drawn through walls only at reduced opacity for sneaking players.

### 13.4.3 Damage flash and overlays

When a creature is hurt, or dying, its whole mesh is blended with a translucent red (70 percent alpha) overlay for the hurt duration. Creepers about to explode flash white in steps. A 16 by 16 overlay picture (red hurt strip and a white flash gradient with 16 steps) is sampled per vertex through the shader, so only the mesh surface is tinted, not the background. Dying creatures also fall sideways over about a second (20 ticks) with the red tint. Entities charged by lightning show a bright blue-white sheen layer. An item enchanted glint overlays a scrolling shimmer: the glint colour is added to the pixel colour in proportion to the square of the glint colour, and the picture scrolls slowly (speed set by the glint setting).

### 13.4.4 Glow and outline effects

Entities with the glowing effect (and spectated entities) are drawn into a separate screen buffer in their team colour (white if no team), then processed by an edge-detection pass followed by a blur of radius 2 horizontally then vertically, and composited on top of the scene so that a coloured halo outlines the entity, visible through other blocks. Block selection boxes and the target outline use thin lines drawn with their own line shader. Invisible entities do not draw, but their held and worn items and particles do.

### 13.4.5 Entity-specific rendering notes

Special models include the ender dragon (code-driven wing and neck segments), item frames and glow item frames (frame model plus the item with the "fixed" display transform, a map as a flat sheet, and 8 rotations in 45 degree steps), paintings (each painting variant is a rectangle of picture from the paintings atlas with a frame border), end crystals (rotating and bobbing, with a beam to the dragon), leashes (a drawn rope with a segment-based sag), fishing lines, beacon beams (scrolling beam texture drawn with additive-like brightness and fading with fog), lightning bolts (random jagged beams drawn in a flat colour scaled by the inverse fog), minecarts (box and contents), boats and rafts (boat model plus water mask that hides the water inside the boat), armor stands, banners, signs (text drawn on both faces), hanging signs, chests (chest atlas, lid animation), shulker boxes (lid animation), bells, conduits (eye and wind cage), decorated pots, and the enchanting table book.

### 13.4.6 Text and fonts

Text is drawn with a font defined by providers: spacing glyphs, bitmap tables of characters (a regular font, with a uniform-width fallback covering large Unicode ranges), and two decorative fonts: the "standard galactic" style alt font used by the enchanting table and for obfuscated text, and the illager-style rune font. The default font uses a bitmap set for Latin text and a fallback unicode font if the player's "force Unicode font" option is on. Waypoint markers (the locator bar) have two styles, default (four sprites chosen by distance) and a bowtie style that switches sprites when closer than 64 blocks.

## 13.5 Particles

### 13.5.1 Particle system basics

A particle is a small camera-facing textured square (or a special shape) with position, velocity, gravity, friction, colour, size, and a lifetime in ticks, after which it disappears. Each particle type draws from an ordered list of pictures, advancing through them as it ages. The Particles option limits how many are produced: All spawns every particle, Decreased spawns a fraction, Minimal only keeps essential ones (such as block-break effects and critical ones; exact fractions unverified). Particles are subject to a simulation limit of a few thousand per type (unverified). They are drawn after terrain, with their own atlas, lit by the light map at their position unless they are emissive (flame, end rod glints, glow-type particles, portal, enchant, and others ignore darkness).

Particle sprite counts (frames) and drawing: types with 1 frame are fixed pictures that only scale, fade, or move; types with 8 to 26 frames cycle through their pictures over their lifetime.

### 13.5.2 Particle types and what they do

The list below names every type in the game. "Produced when" descriptions that are marked (inferred) come from the particle's name and the language file rather than from data. Where data states the trigger it is stated directly.

Combat and damage
- Critical hit: a small star burst when a creature takes a critical hit (a jumping or falling attack); Enchanted hit: the same with a magical colour when a weapon with a damage enchantment hits; Damage indicator: small hearts rising near the target with the amount of damage dealt (1 frame); Sweep attack: a wide arc sprite (8 frames) on a sword sweep; Sonic boom (16 frames): the warden's sonic attack; Shriek: expanding ring from a sculk shrieker; Spit (8 frames): llama spit and similar; Sneeze (8 frames): panda sneeze; Angry villager: storm cloud mark when villagers are angered; Infested: appears when a block infested with silverfish is struck; Gust, small gust (12 and 7 frames) and the large and small gust emitters: wind burst effects from the wind charge and the breeze; Totem of undying (8 frames): a burst of green and yellow sparks when a totem saves a life; Elder guardian: a large ghostly face that fills the screen briefly when an elder guardian curses a player.

Magic and effects
- Effect, instant effect, entity effect, ambient entity effect (8 frames each): swirl motes released by creatures under a potion effect, coloured by the effect; the ambient variant (from beacons and conduits) is fainter. Witch (8 frames): purple motes around witches; Enchant (26 frames): glyphs flying from bookshelves to the enchanting table; Glow and glow squid ink: bright motes and ink from glow squids; Flash: a bright screen-wide flash for firework bursts; Firework (8 frames): spark trails; End rod: a slow upward glittering particle from end rods and ender dragon effects; Dragon breath (3 frames): purple cloud from the dragon's breath attack and its lingering cloud; Raid omen, Trial omen, Ominous spawning: swirling particles around omen effect holders and around ominous trial spawner spawns; Trial spawner detection (5 frames, normal and ominous), Vault connection: lines from spawners and vaults to detected players; Happy villager: green star sparkle when something goes well (feeding, bone meal, trading); Heart: hearts when animals are bred or tamed or pets healed; Note (1 frame, hue chosen by pitch): from note blocks; Sculk soul (11 frames), Sculk charge (7 frames), Sculk charge pop (4 frames): sculk spreading and catalyst effects; Soul (11 frames): drifting soul wisps, produced by Soul Speed boots running on soul sand and soul soil (stated in the enchantment data); Pause mob growth and Reset mob growth: indicator clouds; Egg crack: eggs of the sniffer and turtle (inferred); Trail: small floating trail of motes (used for particles that travel to a target such as dragon trails); Vibration: a small signal that travels toward its target.

Fire, smoke, and heat
- Flame, small flame, soul fire flame, copper fire flame: torches, furnaces, fires, spawners, and candles (small flame); soul fire flame from soul torches and campfires, copper fire flame from copper torches (all one frame, emissive). Smoke, large smoke, white smoke (8 frames each): smoke from fire, furnaces, torches, and explosions; Campfire cosy smoke and Campfire signal smoke (12 frames each): tall rising columns from campfires, the signal version taller (when a hay bale is under it); Lava (1 frame): popping lava embers above lava; Dripping/Falling/Landing lava, water, honey, obsidian tear (crying obsidian), and dripstone lava and dripstone water: hanging drip, falling drop, and splash-on-landing sets; the Nether's default dripstone drip is lava (stated in the data); Falling nectar and Falling spore blossom: from bee nests and spore blossoms; Explosion (16 frames) and Explosion emitter: the explosion cloud, with emitter spawning many; Poof (8 frames): soft puff when creatures die; Cloud (8 frames): puffs from jumping on blocks like cobwebs, lingering effects, and wind; Dust, dust colour transition, dust plume, falling dust: coloured dust (redstone dust powered, in the colour given, scaled) and falling gravel/sand; Mycelium: speckles above mycelium; Ash, White ash: ambient flecks in Soul Sand Valley and Basalt Deltas (stated in the data); Crimson spore, Warped spore: ambient flecks in their forests (stated in the data).

Water and weather
- Bubble, bubble pop (5 frames), Bubble column up, Current down: underwater bubbles from breathing, bubble columns (with Current down for whirlpool columns), and fish; Splash (4 frames), Dolphin, Fishing (4 frames), Underwater: water droplets and swimming effects; Nautilus (1 frame): trails behind nautiluses; Rain (4 frames): splash where rain hits the ground; Squid ink (8 frames) and Glow squid ink: ink clouds; Snowflake: falling flakes around powder snow and when frozen.

Block and item-based
- Block: shards using the broken block's picture (when mining or breaking); Block marker: a marker for invisible blocks (barriers, light blocks); Block crumble: dust while mining; Item, Item slime, Item cobweb, Item snowball: item-shaped bits when eating, breaking items, throwing snowballs and slime-related items; Composter: green bits when composting; Wax on and wax off (1 frame each): sparkle when applying or scraping wax; Scrape: when scraping oxidation; Electric spark: copper rod strikes; Spore blossom air: drifting spores around spore blossoms; Falling leaves family: Cherry leaves (12 frames), Pale oak leaves (12), Tinted leaves (12), Orange, Red, and Yellow poplar leaves (4 frames each): leaves drifting off canopy of the matching tree; Firefly: small blinking motes around firefly bushes at night (the data enables this only from tick 12600 to 23401 of each day); Sulfur bubbles, Noxious gas (8 frames), Geyser base, plume, poof (8 frames each), Sulfur cube goo: effects of sulfur blocks, geysers, and sulfur cubes; Dust pillar: raised dust pillars from blocks.

Ambient and portal
- Portal (8 frames): purple particles around nether portals and endermen; Reverse portal (8 frames): from respawn anchors; Glow: from glow lichen and similar; Underwater: small drifting specks that appear underwater around the camera.
Ambient biome particles stated in the data: Basalt Deltas white ash (probability 0.118 per spawn attempt), Soul Sand Valley ash (0.00625), Crimson Forest crimson spore (0.025), Warped Forest warped spore (0.01428). Each attempt picks a random position in a box around the camera, and the particle drifts slowly. The "append" setting means a biome's ambient particle list is added to the dimension's.

## 13.6 Shaders and post-processing

### 13.6.1 Core shaders (what each draws)

- Terrain shader: samples the block atlas (nearest-neighbour or rotated-grid supersampling when selected), multiplies by vertex colour (which already contains light, tint, and ambient occlusion), mixes toward fog colour by chunk fade visibility, discards pixels below the cut-out alpha, and applies fog.
- Block shader and item shader: draw block and item models in the interface, with item shading and glint.
- Entity shader: samples the picture, optionally discards below alpha, supports per-face lighting (front and back faces lit differently for the two-sided models), a dissolve mask (fading by a noise mask, used by the end dragon's death), the hurt overlay mix, the light map, the enchantment glint add (glint colour squared, alpha at least the glint alpha), and fog.
- Glint shader: the scrolling shimmer, fading with fog.
- Lightning shader and beacon beam shader: flat colour (scaled by one minus fog) and a scrolling beam.
- Sky, stars, clouds shaders: sky colour gradient, stars scaled by star brightness, and clouds lit by cloud colour with distance fade.
- Particle shader: textured billboard with light map and fog.
- End portal shader: a fixed layered starfield and tunnel effect (many layers of a picture at different scales and speeds, tinted with fixed colours) seen through the portal surface.
- World border shader: scrolling translucent wall.
- Leash, crumbling (mining crack overlay), shadow, water mask, lines, outline, text, GUI, panorama (title screen scene), position/colour helpers.
- Lightmap shader: builds the 16 by 16 light table (13.1.3).
- Animate sprite shaders: composite animated texture frames (blit and interpolate) onto the atlas, performing the cross-fade interpolation described in 13.3.
- Blit and depth shaders: copy screen buffers, integrate and cull depth for order-independent transparency.

### 13.6.2 Post-processing effects (full-screen passes)

Five effect chains are defined:
1. Blur: a two-pass box blur (horizontal then vertical, repeated for two rounds in the file) with radius set at run time; used behind menus when the menu background blur setting is on.
2. Creeper view: first converts the picture to a green-weighted greyscale (red and blue channels zero, green is 0.3 red + 0.59 green + 0.11 blue), then pixelates it with a mosaic of size 4 at resolution 16 (a chunky low-colour look). Used when the player views through a creeper in spectator mode.
3. Spider view: large (radius 15) and small box blurs of the picture combined with a clipping pass and a rotate-and-scale pass to produce a blurred multi-eye view with distortion. Used when spectating through a spider.
4. Invert: inverts the picture by 80 percent amount then copies it back. Used when spectating through an enderman.
5. Entity outline: the glow outline chain described in 13.4.4 (edge-detect, blur radius 2 horizontal then vertical).

Other screen effects drawn without post chains: the vignette (darkening at edges, intensity scales with the world border proximity and brightness), the pumpkin blur overlay (when wearing a carved pumpkin), the powder snow outline (frozen edge when inside powder snow), the underwater overlay, the spyglass scope, the Nausea wobble, portal wobble, and fire overlay on the screen when burning.

## 13.7 Audio

### 13.7.1 Sound categories and volume

The Music & Sound options provide a master volume plus one slider for each of ten categories:
1. Master Volume: scales everything.
2. Music: background music.
3. Jukebox/Note Blocks: music discs and note block notes.
4. Weather: rain and thunder.
5. Blocks: block sounds (place, break, step by non-player entities mostly, doors, chests, and so on).
6. Hostile Mobs.
7. Friendly Mobs (neutral and passive creatures).
8. Players: player-made sounds.
9. Ambient/Environment: cave sounds, biome loops, and similar.
10. Narrator/Voice: spoken narration.
11. UI: menu and interface sounds.
Each slider is 0 to 1. A sound's final volume is its own volume (clamped 0 to 1) times its category's volume times the master volume (inferred). Playback pitch is clamped to 0.5 to 2.0. A sound whose final volume is zero is skipped. Other options: a directional audio toggle (off is classic stereo, on uses head-related transfer function audio for headphones) and an audio output device selection (default is the system default; the game reacts if the device disappears or the default changes). The music frequency setting is described in 13.7.5. A subtitle option shows a caption with the sound's name and direction arrows for nearby sounds.

### 13.7.2 Positioning and attenuation

Each sound is positioned at the source (block centre, creature, or an exact point). Sounds are either world-positioned (louder and panned by distance and direction to the listener, with linear fall-off to zero at the audible range) or non-attenuating (always full volume and centred, used for music, UI, and some ambient loops). The audible range is driven by the sound's volume value (sounds with volume above 1 carry farther; inferred). Entity-bound sounds follow their entity as it moves (bee buzzing, minecart rolling, elytra flying, guardian beam charging, sniffer, riding sounds). The sound engine allows only a limited number of simultaneous sounds and drops the least important ones (unverified count).

### 13.7.3 Sound events grouped by purpose

Every sound event has a display subtitle. The groups below list the full set of subtitled sound sources.

Creatures (all with ambient, hurt, and death sounds unless stated otherwise; extras in parentheses)
- Passive and farm: allay (ambient with or without item, item given, taken, thrown), armadillo (brush, eat, land, peek, roll, scute drop, unroll), axolotl (attack, idle in air and in water, splash, swim), bat (takeoff), bee (loop, aggressive loop, pollinate, sting), camel and camel husk (dash, dash ready, eat, saddle, sit, stand, step, step on sand), cat and baby cat (beg for food, eat, hiss, purr), chicken and baby chicken (egg), cow (milk), donkey (angry, chest, eat, jump), fox (aggro, bite, eat, screech, sleep, sniff, spit, teleport), frog (eat, lay spawn, long jump), goat (eat, horn break, long jump, milk, prepare ram, ram impact, screaming ambient, step), horse and baby horse (angry, armor, breathe, eat, gallop, jump, land, saddle), llama (angry, chest, eat, spit, step, decor), mooshroom (convert, eat, milk, suspicious milk), mule, panda (aggressive and worried ambient, bite, cannot breed, eat, pre-sneeze, sneeze, step), parrot (eats, fly, and imitations of 41 other creatures: blaze, bogged, breeze, camel husk, creaking, creeper, drowned, elder guardian, ender dragon, endermite, evoker, ghast, guardian, hoglin, husk, illusioner, magma cube, parched, phantom, piglin, piglin brute, pillager, ravager, shulker, silverfish, skeleton, slime, spider, stray, vex, vindicator, warden, witch, wither, wither skeleton, zoglin, zombie, zombie horse, zombie nautilus, zombie villager), pig and baby pig (eat, saddle), polar bear (baby ambient, warning), rabbit (attack, jump), sheep, sniffer (digging, digging stop, drop seed, eat, egg crack and hatch, happy, idle, scenting, searching, sniffing, step), snow golem, squid and glow squid (squirt), strider (eat, happy, idle, retreat), tadpole (flop, grow up), turtle and baby turtle (egg break, crack, hatch, lay egg, shamble, swim), wolf and baby wolf (bark, growl, pant, shake, whine), wandering trader (disappeared, drink milk, drink potion, no, reappeared, trade, yes), villager (celebrate, no, trade, yes, and one work sound per profession: armorer, butcher, cartographer, cleric, farmer, fisherman, fletcher, leatherworker, librarian, mason, shepherd, toolsmith, weaponsmith), iron golem (attack, damage, repair), copper golem and its weathered and oxidized forms (item drop, no item, spawn, spin, become statue), dolphin (attack, eat, jump, play, splash, swim), nautilus family (ambient, dash, dash ready, eat, riding, swim; land variants), happy ghast (equip, goggles up and down, riding, unequip), fish (cod, salmon, tropical fish and pufferfish: flop, blow up, blow out, sting).
- Hostile: blaze (burn, shoot), bogged, breeze (charge, deflect, idle in air and on ground, inhale, jump, land, shoot, slide, whirl, wind burst), creaking (activate, attack, deactivate, freeze, spawn, sway, twitch, unfreeze), creeper (primed), drowned (ambient in water, shoot, step, swim), elder guardian (curse, flop), ender dragon (flap, growl, shoot), enderman (scream, stare, teleport), endermite, evoker (cast spell, celebrate, prepare attack, summon, wololo), evoker fangs, ghast and ghastling (shoot, spawn), guardian (attack, flop), hoglin and zoglin (angry, attack, retreat, step, converted to zombified), husk (converted to zombie), illusioner (mirror move, prepare blindness, prepare mirror), magma cube (squish), parched, phantom (bite, flap, swoop), piglin and piglin brute (admiring item, angry, celebrate, jealous, retreat, step, converted), pillager, ravager (attack, celebrate, roar, step, stunned), shulker (open, close, shoot, teleport) and its bullet, silverfish, skeleton (shoot, converted to stray), stray, skeleton horse (swim, jump in water), slime (attack, squish), spider, sulfur cube and small sulfur cube (absorb, bounce, eject, hit, jump, push, squish), vex (charge), vindicator, warden (agitated, attack impact, dig, emerge, heartbeat, listening, nearby close, closer, closest, roar, sniff, sonic boom, sonic charge, step, tendril clicks), witch (drink, throw), wither (shoot, spawn), wither skeleton, zombie (attack and break wooden door, destroy egg, infect, converted to drowned), zombie villager (converted, cure), zombie horse, zombie nautilus, zombified piglin.
- Generic creature and player sounds: burn, death, drink, eat, explode, extinguish fire, hurt, big fall, small fall, splash, swim, wind burst; player attack (critical, knockback, strong, sweep, weak), burp, death, freeze hurt, hurt in water (drowning), hurt on fire, level up, teleport; experience orb pickup; item break and pickup.
- Entities as objects: arrow (hit, hit player, shoot), egg and snowball and ender pearl throws, ender eye (launch, death), firework rocket (blast, launch, twinkle), fishing bobber (retrieve, splash, throw), item frame and glow item frame (add, remove, rotate item, break, place), painting (break, place), leash knot, lightning bolt (impact, thunder), minecart (inside, inside underwater, riding), boat (paddle on land and water), tnt (primed), cushion (break, get up, place, sit), armor stand (fall), potion (splash, throw), wind charge (throw, burst).

Blocks (each family has place, break, hit, step, and fall sounds from the block's sound type; special sounds listed here)
- Doors and openables: door, trapdoor (plus iron and copper variants), fence gate, barrel, chest (open, close, locked), copper chest, shulker box, dispenser (dispense, fail), crafter (craft, fail), vault (activate, deactivate, ambient, shutter open and close, insert item, insert fail, eject item, reject), trial spawner (ambient, charged ambient, ominous ambient, charge activate, about to spawn item, detect player, eject item, shutter open and close, spawn item, spawn mob, ominous activate), decorated pot (insert, insert fail, shatter), shelf (activate, deactivate, place and take item, single and multi swap), chiseled bookshelf (insert, insert enchanted, take, take enchanted), bell (use, resonate).
- Redstone: button click, lever click, pressure plate click, comparator click, tripwire (attach, detach, click), piston move, redstone torch burnout, copper bulb on and off, note block note.
- Fluids and fire: lava (ambient, extinguish), water ambient, fire (ambient, extinguish), bubble column (upward ambient and inside, whirlpool ambient and inside, bubble pop), campfire crackle, candle (crackle, extinguish), furnace and blast furnace and smoker (fire crackle, smoke), sponge (absorb, wet sponge dries).
- Machines and workstations: anvil (use, land, destroy), brewing stand (brew), enchantment table (use), grindstone (use), smithing table (use), conduit (activate, ambient, attack target, deactivate), beacon (activate, ambient, deactivate, power select), composter (fill, empty, ready), end portal (spawn), end portal frame (fill), respawn anchor (ambient, charge, deplete, set spawn), nether and end portals (ambient, travel, trigger).
- Nature and plants: amethyst block (chime, resonate), chorus flower (grow, death), growing crop, sweet berry bush pick, big dripleaf tilt up and down, pointed dripstone (drip water, drip lava, drip into cauldron, land), dry grass and dead bush ambient, eyeblossom (open, close, idle), firefly bush idle, pale hanging moss idle, poplar leaves ambient, sand (idle, wind), shelf mushroom bounce, sculk (charge, spread), sculk sensor (clicking, stop), sculk shrieker shriek, sculk catalyst bloom, creaking heart (idle, hurt, spawn), beehive (drip, enter, exit, shear, work), frogspawn hatch, sniffer egg (plop, crack, hatch), dried ghast (ambient, ambient in water, place in water, transition), honey block slide, potent sulfur (geyser eruption, noxious gas), straw bed break, pumpkin carve, hanging and normal sign waxed interaction fail.
- Generic block: break, fall, footsteps, hit, place.

Items
- Armor equip sounds per material (generic, chain, copper, diamond, elytra, gold, iron, leather, nautilus armor, netherite, turtle, wolf armor) and unequip (horse armor, llama carpet, saddle, nautilus armor, wolf armor); wolf armor break, crack, damage, repair.
- Tools: axe (scrape, strip, wax off), hoe till, shovel flatten, shears (shear, snip), brush (generic, gravel, sand, with completion variants), flint and steel, fire charge, bone meal, dye, ink sac, glow ink sac, bucket (fill, empty, plus fish, axolotl, tadpole, sulfur cube), bottle (fill, empty), honey bottle drink, ominous bottle dispose, honeycomb wax on, crop plant, nether wart plant, book (page turn, put), bundle (insert, insert fail, remove one, drop contents), spyglass (use, stop), lodestone compass lock, lead (tied, untied, break), golden dandelion (use, unuse), totem use, chorus fruit teleport, goat horn play, elytra flying, shield block, saddles (nautilus and underwater variants), mace (smash air, smash ground), trident (throw, hit, hit ground, return, riptide, thunder), spear and wooden spear (use, attack, hit, lunge), crossbow (charge, load, shoot, hit), thorns hit enchant sound.
- Events: bad omen, raid omen, trial omen effect sounds, raid horn.

Interface and ambient
- UI: cartography table, loom, and stonecutter take-result sounds, hud bubble pop; button and menu click sounds (UI category, volume option scaled 0.25 for subtle clicks and 4 for louder ones, as set by the interface code).
- Weather: rain, and the End flash.
- Ambient: generic cave sound (a mood sound) and the underwater loop and its additions at three rarity levels (see 13.7.6).

### 13.7.4 Footsteps and block material sounds

Each block has a sound type that gives five sounds: break, step, place, hit (mining), and fall, and two numbers: a volume multiplier (default 1.0) and a pitch multiplier (default 1.0). Sound types defined (131 total): empty (silent), wood, gravel, grass, lily pad, stone, metal, glass, wool, sand, snow, powder snow, ladder, anvil, slime, honey, wet grass, coral, bamboo, bamboo sapling, scaffolding, sweet berry bush, crop, hard crop, vine, nether wart, lantern, stem, nylium, fungus, roots, shroomlight, weeping vines, twisting vines, soul sand, soul soil, basalt, wart block, netherrack, nether bricks, nether sprouts, nether ore, bone block, netherite, ancient debris, lodestone, chain, nether gold ore, gilded blackstone, candle, amethyst, amethyst cluster, small, medium, and large amethyst buds, tuff, tuff bricks, polished tuff, calcite, dripstone, pointed dripstone, copper, copper bulb, copper grate, copper golem statue, cave vines, spore blossom, cactus flower, azalea, flowering azalea, moss carpet, pink petals, leaf litter, moss, big and small dripleaf, rooted dirt, hanging roots, azalea leaves, sculk sensor, sculk catalyst, sculk, sculk vein, sculk shrieker, glow lichen, deepslate, deepslate bricks, deepslate tiles, polished deepslate, froglight, frogspawn, mangrove roots, muddy mangrove roots, mud, mud bricks, packed mud, hanging sign, nether wood hanging sign, bamboo wood hanging sign, bamboo wood, nether wood, cherry wood, cherry sapling, cherry leaves, cherry wood hanging sign, chiseled bookshelf, shelf, suspicious sand, suspicious gravel, decorated pot, cracked decorated pot, trial spawner, sponge, wet sponge, vault, creaking heart, heavy core, cobweb, spawner, resin, resin bricks, iron, dried ghast, sulfur, potent sulfur, sulfur spike, cinnabar, shelf mushroom, poplar leaves, straw bed, and red shrub. Non-default numbers: metal has pitch 1.5; anvil has volume 0.3; twisting vines has pitch 0.5; every other type is 1.0 and 1.0.

Footstep rules (from the walking code):
- A footstep sound is played each time the entity's accumulated walked distance passes the next step threshold, then the threshold advances (inferred as one whole block of travel; unverified exact distance). Walking, but not sneaking, produces steps; flying and creative flight do not; vibration events (which sculk sensors hear) are tied to the same steps.
- Step volume is the sound type's volume times 0.15, at the sound type's pitch. Place and break sounds are louder (volume and pitch derived from the type; unverified).
- Muffled steps: when the step block is covered, the entity plays the step sound of the block it stands on at volume times 0.05 and pitch times 0.8.
- Combination steps: when walking on thin covers (all carpets, moss carpet, pale moss carpet, snow layers, nether sprouts, warped and crimson roots, resin clumps), the game plays the cover's own step sound at 0.15 volume and also the step sound of the block beneath at muffled volume.
- Inside-block steps: when the feet are inside certain soft blocks (powder snow, sculk veins, glow lichen, lily pads, small amethyst buds, pink petals, wildflowers, leaf litter), the sound of the block the entity is inside is used.
- Crystal steps: walking on amethyst blocks or budding amethyst plays an additional chime whose pitch rises with a random factor of 0.5 and base 1.0 (with 0.07 added; the volume scales as 1.2 times; the chime plays at most about once per 20 ticks).
- Swimming: moving through water makes swimming sounds whose volume scales with speed (a factor of 0.35 for the player in swimming pose, 0.4 otherwise) and a splash on entry (high-speed splash for fast entry).
- Camels step with a separate sand sound on sand and concrete powder.
- Climbing: while on a climbable block (ladders, vines) the step interval uses a different distance (inferred) so steps sound faster.

### 13.7.5 Background music scheduling

Music is chosen by a situational selector in this order:
1. In the End dimension with a boss bar that requests music: the dragon-fight music.
2. Otherwise the music defined by the environment at the camera: each biome and dimension can define up to three tracks: a default track, a creative-mode track (used when the player is in creative mode or may fly), and an underwater track. The selector returns the underwater track if the player is underwater and one exists, else the creative track if creative applies and one exists, else the default.
3. Without a world (title screen) the menu music plays.
4. The credits and the End boss each have their own music.

Defined delays between tracks (all in ticks; 20 ticks = 1 second):
- Normal biome and dimension music: a random delay between 12000 and 24000 ticks (10 to 20 minutes) between tracks.
- The End dimension music: between 6000 and 24000 ticks (5 to 20 minutes) and it replaces the current music when it becomes the active selection.
- Creative music: 12000 to 24000 ticks.
- Menu music: 20 to 600 ticks (1 to 30 seconds) and replaces current music.
- Credits and dragon-fight music: delay 0, replace current music.
- Pale Garden: no music (empty definition) and music volume 0.
- Biome-specific tracks (default slot): Overworld forest family (Forest, Birch Forest, Old Growth Birch Forest, Dark Forest, Dappled Forest use the forest track), Flower Forest, Meadow, Cherry Grove, Grove, Snowy Slopes, Jagged Peaks, Frozen Peaks, Stony Peaks, Badlands family (Badlands, Eroded Badlands, Wooded Badlands), Desert, Swamp and Mangrove Swamp (swamp track), Old Growth Pine and Spruce Taiga (taiga track), Jungle, Sparse Jungle, Bamboo Jungle, Lush Caves, Dripstone Caves, Deep Dark, Sulfur Caves; Nether Wastes, Crimson Forest, Warped Forest, Soul Sand Valley, and Basalt Deltas each have their own Nether track; oceans, rivers, and frozen rivers define default (general game music), creative, and underwater tracks. Plains, savanna, beach, taiga (non-old-growth), snowy biomes, mushroom fields, and windswept hills define no track of their own and use the dimension's (the overworld default pool and its creative variant).
- All biome music in the data uses a 12000 to 24000 tick delay window.

Scheduler behaviour (from the music manager):
- At game start the countdown to the first track is 100 ticks (5 seconds).
- Each tick the countdown runs down; when it reaches zero and no track is playing, the selected situation's track is started and a "now playing" toast appears. A started track that is silent or fails to start sets the delay to a large value to avoid retrying.
- If a track is playing and the current situation changes to a music definition that has "replace current" set and a different track, the current music is stopped and the countdown is set to a random value between 0 and that definition's minimum delay.
- When a track ends the next delay is a random value between the definition's minimum and maximum delays, each capped by the music frequency option; then the countdown is also never more than the definition's maximum.
- Music frequency option: Default caps delays at 20 minutes (24000 ticks), Frequent caps them at 10 minutes (12000 ticks), Constant plays another track after a short fixed delay of 100 ticks (inferred). 
- While a screen is open the music continues; while paused it continues (music keeps ticking even when the game is paused).
- Music fades: the music's gain is adjusted smoothly when the volume slider or the situation changes (smoothing constants 0.97 and 0.03 per tick and a quiet-floor between 0.0005 and 0.005; inferred meaning: it eases toward the target level and stops when nearly silent).
- A biome can define a music volume value that scales its music (0 in the Pale Garden).

### 13.7.6 Ambient sounds by biome and location

Environment data supports three kinds of ambient sound per biome or dimension:
- Loop: a continuous looping ambience while inside the biome, played in the Ambient category, fading in and out over 40 ticks (2 seconds) when entering or leaving. Defined in the five Nether biomes.
- Additions: a random sound with a chance per tick of 0.0111 (about once every 90 ticks, 4.5 seconds on average); defined in the five Nether biomes.
- Mood: a spooky sound for dark places. Defined for the Overworld and all dimensions that use it (generic cave sound) and the five Nether biomes (each with its own mood sound). Rule: every tick, a mood counter increases when the player is in darkness (light low enough) and decreases otherwise; when it passes the tick delay of 6000 (5 minutes) the game picks a random position within the block search extent of 8 blocks horizontally and vertically, offset 2.0, checks the light there, and plays the mood sound near the player (louder and nearer the more it has built up; unverified details).
- Underwater ambient: while the player's head is underwater the water loop plays, with a chance-per-tick addition sound at three rarities: common (1 in 100), rare (1 in 1000), ultra rare (1 in 10000), using the thresholds 0.01, 0.001 and 0.0001 (read as per-tick random chances; this makes the common addition about once every 5 seconds).
- Bubble columns: underwater player in a bubble column gets upward or whirlpool inside and ambient sounds.
- Block-triggered ambient sounds: sand and red sand (and terracotta for dry vegetation) in desert biomes trigger desert wind and dry grass ambience (the sets named by the data are: sand and red sand trigger the desert sand sounds; terracotta, sand and red sand trigger the dry vegetation sounds); soul sand and soul soil trigger the dried ghast's ambient sounds; firefly bushes make sounds only during the night window of ticks 12600 to 23401 per day (from the data).
- Other ambient environmental sounds: lava and water bubbling, fire crackle, portals, beacons, conduits, sculk sensors, trial spawners, and vaults are block-driven (the block plays its sound near it).
- Nighttime gameplay track data (from the day timeline, relevant because they gate sound and look): creaking active and eyeblossom open from tick 12600 to 23401, bees stay in hive from 12542 to 23460, monsters burn from 23460 until 12542.

### 13.7.7 Weather and thunder

Rain uses a looping rain sound (Weather category) while it rains, with an outdoor and indoor distinction; thunder plays a delayed, far-away thunder sound after lightning. Lightning bolts play an impact sound and a thunder sound with large volume and a random pitch. Strikes in the End use the End flash sound and picture.

### 13.7.8 Music discs and instruments

Discs are placed in jukeboxes (Jukebox/Note Blocks category) and played as a positional sound with note particles above the jukebox; note blocks and goat horns use sounds defined in the instrument data; the note block sound is chosen by the block below it and the pitch by the note value (0 to 24, pitch doubling every octave).

## Unverified

- No sound files or per-event sound definitions are present, so the number of variants per event, their volume and pitch ranges, whether each is streamed or in memory, and their exact attenuation distances are not known. The audible range formula and the maximum number of simultaneous sounds were not confirmed.
- Exact particle lifetimes, gravity, friction, colours, and spawn counts, and which fraction of particles survive in Decreased and Minimal particle settings, were not read; "produced when" statements for particles not named in data are inferred from names.
- The exact distance between footsteps and the volume of place, break, and hit sounds were not confirmed; the 0.15, 0.05, and 0.8 factors for steps are from program constants.
- Render distance maximum (32 chosen from constants including a second constant of 16 whose purpose is unclear) and the chunk-section size and rebuild policies are inferred, not stated in data.
- Fog distances for lava, powder snow, blindness, darkness, and ordinary render-distance fog are inferred from constants without the code's surrounding logic.
- The mood sound details (light test and position selection), the music fade constants, the "constant" music frequency delay, the underwater ambient chances, and the volume and pitch formulas for amethyst steps are partly inferred from constants.
- Exact weights of the light and dark parts of the Creeper, Spider, and Invert views as visible during spectating were not independently confirmed (they are taken from the effect descriptions).
- Which individual textures in the interface and entity folders animate (villager profession and trim pictures were confirmed only to have animation descriptions) was not enumerated beyond the block, particle, effect, and conduit pictures listed.
- Entity rendering details in 13.4 (death tilt duration, shadow sizing, name tag behaviour, creeper flash steps, per-entity layer lists, which spectator views apply the post chains) and the sky details (sunrise glow shape, cloud thickness, exact horizon behaviour), jukebox and note block behaviour in 13.7.8, and thunder and rain sound details in 13.7.7 are written from general program structure and the data seen, and were not individually confirmed from constants.


# 14 Glossary

- **Advancement.** A named goal with a trigger condition and, usually, a reward. Advancements are arranged in tabs.
- **Amplifier.** The level of a status effect or of an enchantment. A higher level means a stronger effect.
- **Biome.** A region type that sets the climate, surface materials, colour tints, and the creatures and features that appear in it.
- **Block.** The basic cubic unit of the world. Every position in the world holds one block.
- **Block state.** The set of properties a block has, such as facing direction or open state. The state changes the block's appearance and behaviour.
- **Blast resistance.** How well a block withstands explosions.
- **Chunk.** A vertical column of blocks. Chunks are the unit in which the world is loaded, saved, and updated.
- **Enchantment.** A modifier attached to an item that changes its behaviour. Each enchantment has a level.
- **Hardness.** The base effort needed to break a block, which sets how long it takes to mine by hand or with a tool.
- **Loot table.** A definition of which items a source yields, such as a container, a creature, or a block, and with what chances and quantities.
- **Noise.** A smooth, repeatable pseudo-random function. The game uses noise to shape terrain and to choose biomes.
- **Recipe.** A rule that turns ingredients into a result at a crafting or processing station.
- **Spawn cap.** The maximum number of creatures of one category that may exist in an area at the same time.
- **Stack.** A group of identical items held in one inventory slot. The stack size is the largest number of items a slot can hold for that item.
- **Status effect.** A timed condition on a player or a creature. It has a level (its amplifier) and a duration.
- **Tag.** A named group of blocks, items, or other entries that other rules refer to as a set.
- **Tick.** One of the 20 updates the game performs each second. Timed rules are counted in ticks.
- **Unbreakable bottom-layer block.** The block that forms the lowest layer of the worlds that use it. Normal play cannot break it.


