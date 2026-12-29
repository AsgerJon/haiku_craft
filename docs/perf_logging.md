# Lag log: owner's guide

The game can write a lag log. It times each part of the game: the ticks,
the steps inside them, the drawing of each frame, and the chunk mesh work.
It writes a summary every 5 seconds and a line for each slow tick, so that
a lag can be traced to the part that caused it. This guide says where the
log is, what each line means, how to find a lag in it, and what to send
back.

## 1. Where the log goes

Start the game from the game folder, the folder that holds `options.txt`
and the saves. For example:

    cargo run --release

When a world opens, the console prints `haiku_craft: lag log at` followed
by the full path of the file.

Each run writes one new file in a `logs` folder inside the game folder:

    <game folder>/logs/perf-<unix seconds>.log

The number is the unix time (seconds since 1 January 1970, UTC) when the
file was made. A run never reuses a file, so starting the game again makes
a new one.

## 2. Turning the log off

Set `HAIKU_PERF` to `off` before the game starts. Any other value, or no
value at all, keeps the log on. Case does not matter, and spaces around
`off` are ignored.

    HAIKU_PERF=off cargo run --release

On Windows PowerShell, run `$env:HAIKU_PERF = "off"` first, then start the
game. With the log off, no file is written.

## 3. What each line means

Times are in milliseconds unless a name says otherwise. `t=` is the number
of seconds since the game started, not since the log opened.

### The header

The first line is `HEADER`, and the second names the GPU:

    HEADER build=26.3 unix=1790000000 os=linux cpus=8
      render_distance=12 simulation_distance=8 difficulty=Normal
    gpu: <adapter name> (<graphics API>)

Each record is one line in the file. The examples here wrap long
records so that they fit the page.

- `build`: the game version.
- `unix`: the unix time when the header was written.
- `os`: the operating system.
- `cpus`: the number of logical CPUs, or `unknown` with the reason.
- `render_distance` and `simulation_distance`: the view and simulation
  distances, in chunks.
- `difficulty`: the difficulty of the world.
- `gpu`: the graphics card and its API. It reads `gpu: unknown` when the
  world is drawn on the CPU.

The header names no world, no player, and no path.

### SUMMARY (every 5 seconds)

    SUMMARY t=125.0 ticks=100 tick_avg_ms=... tick_max_ms=...
      frames=... fps_avg=... fps_min=... lagged=0 dropped=0
      slowest=... phases=...

- `ticks`: session ticks run in the 5 seconds. A healthy game shows about
  100, which is 20 per second.
- `tick_avg_ms` and `tick_max_ms`: the average and the longest tick. A
  tick should stay under 50 ms.
- `frames` and `fps_avg`: the frames drawn and their average frame rate.
  With VSync they cannot pass the rate of the screen, and with Max
  Framerate not the limit. The wait for that limit is in no phase, so it
  shows here alone (R586).
- `fps_min`: the lowest frame rate in the 5 seconds, from the longest gap
  between two frames.
- `lagged`: the ticks longer than 50 ms.
- `dropped`: the ticks the game skipped because it fell behind.
- `slowest`: the phase with the largest total time in the 5 seconds.
- `phases`: every phase, the largest total first, as
  `Name:avg=...,max=...`. `avg` is the mean of the phase's samples and
  `max` is its longest single sample. Tick phases get one sample per tick,
  and render phases one per drawn frame. `avg` reads `n/a` when a phase had
  no samples.

### COUNTS (after each SUMMARY)

    COUNTS t=125.0 loaded=... full=... ticking=... live=...
      entities=... mobs=... hostile=... items=... arrows=... dirty=...
      chunks_loaded=... chunks_decorated=... chunks_finished=...
      chunks_unloaded=... chunks_saved=... mobs_spawned=... mesh_builds=...

The first ten values are sizes read at the summary. The last seven are
counts over the 5 seconds.

- `loaded`: chunks in memory. `full`: those that are fully built. `loaded`
  includes one ring of chunks just beyond the loading distance. The game
  keeps that ring so that walking back and forth over a chunk border does
  not unload and reload a row of chunks each time.
- `ticking`: chunks whose blocks tick. `live`: chunks inside the
  simulation distance.
- `entities`: all entities. `mobs`: mobs. `hostile`: hostile mobs.
  `items`: dropped items. `arrows`: arrows.
- `dirty`: chunks changed since they were last saved.
- `chunks_loaded`, `chunks_unloaded`, `chunks_saved`: chunks loaded,
  unloaded, and written in the 5 seconds.
- `chunks_decorated`: chunks that got their trees, ores, caves, and other
  features in the 5 seconds. Only new terrain is decorated.
- `chunks_finished`: chunks that became fully built in the 5 seconds: lit,
  with their chests filled and their animals placed. A new chunk is first
  loaded, then decorated, then finished, so after a walk into new terrain
  the three counts rise one after another.
- `mobs_spawned`: mobs placed by natural spawning.
- `mesh_builds`: chunk section meshes that the mesh workers finished.

### SLOW_TICK (each tick over 50 ms)

    SLOW_TICK t=130.2 tick=1234 total_ms=61.800 EntityTick=40.100
      MobTicks=38.900 ...

- `tick`: the number of the tick in the current world.
- `total_ms`: the whole tick, input included.
- Then each phase of that tick that took more than 0.1 ms. `MobTicks`,
  `ItemTicks`, `EntitySweep`, `Breeding`, and `VillagerRoutes` are parts of
  `EntityTick`, so
  they are a share of it and must not be added to it. `Other` is the time
  of the tick that no top-level phase covers.
- `ChunkPoll`, `ChunkDecorate`, `ChunkFinish`, `ChunkRead`, and
  `ChunkUnload` are the five steps of `ChunkLoad`, in the order they run.
  They are a share of `ChunkLoad` and must not be added to it. They show
  which kind of chunk work made a tick slow:
  - `ChunkPoll`: taking the new terrain that the background threads have
    made and putting it into the world.
  - `ChunkDecorate`: giving new chunks their trees, ores, caves, lakes,
    and structures.
  - `ChunkFinish`: the last step of a new chunk, which fills its chests,
    gives it its first light, and places its animals.
  - `ChunkRead`: reading chunks from the save for ground that was visited
    before, and asking the background threads for ground that is new.
  - `ChunkUnload`: taking the chunks that are too far away out of the
    world and handing them to the save thread, which packs them (R585).

- `Travel` is a change of dimension: through a portal, into the dream or home
  from it, or to life again in another dimension (R720). It is in no other
  phase. `TravelClose`, `TravelLand`, `TravelWrite`, and `TravelOpen` are its
  four steps, in the order they run. They are a share of `Travel` and must
  not be added to it:
  - `TravelClose`: ending what belongs to the old dimension, with the last of
    its light.
  - `TravelLand`: taking all land out of the old world.
  - `TravelWrite`: handing that land to the save thread, which writes it
    while the game goes on.
  - `TravelOpen`: the new dimension, with its workers and its ships.

  A trip waits, with the picture going on, until no save is under way, the
  light is nearly done, and the plans of the End are drawn. So a trip should
  write no `SLOW_TICK` line at all. By reckoning `Travel` is 10 ms with 1,764
  chunks loaded and 30 ms with 4,900. If a line with a large `Travel` comes,
  its largest step is what to look at. The answer of the save thread comes
  some ticks later, and what the land behind him held goes to a thread of its
  own then: `Save` stays small in that tick too.

### The chunk work limit

In the window the game limits the chunk work of one tick, so that crossing
a chunk border does not freeze a frame. `ChunkDecorate`, `ChunkFinish`,
`ChunkRead`, and `ChunkUnload` each handle one waiting chunk per tick in
any case, the nearest first, and then go on only while the chunk work of
the tick has used less than 6 ms (R584). What is left waits for the next
tick. `ChunkUnload` goes on to an eighth of what waits, and to 16 chunks at
the most. So after a border crossing these steps should each stay near the
time of one chunk, and the work shows up over more ticks instead of in one.

Since R584 the terrain workers decorate all land but that beside the
player, and decode the saved chunks. Their time is not in the log, so
`ChunkDecorate` should be near zero in flight. `ChunkPoll` takes in new and
saved chunks, and `loaded` and `live` count chunks that are with a worker.

The limit is 20 ms in three cases, where the chunks are needed soon:
while the loading screen is up, while a respawn or a portal trip waits for
its chunks, and while the chunk the player stands in or one of the eight
around it is not fully built. A slow `ChunkLoad` in those moments is
expected. The headless modes run without the limit.

### SLOW_TICK_LIMIT

After 500 `SLOW_TICK` lines, the log writes one `SLOW_TICK_LIMIT` line and
no more slow tick lines. The `SUMMARY` and `COUNTS` lines go on.

## 4. Phase glossary

Every phase the log can write, in the order of the summary's list:

- `Input`: the player's input for the tick. Large: slow input code, rare.
- `PlayerTick`: the player's own tick. Large: heavy effects or motion.
- `BlockTicks`: block ticks of the ticking chunks. Large: many ticking
  blocks.
- `BlockEntities`: furnaces, stands, chests, and hoppers. Large: many of
  them in ticking chunks.
- `EntityTick`: the tick of every entity. Large: many entities. Read its
  five parts below to see which kind.
- `MobTicks`: the steps of mobs, inside `EntityTick`. Large: many mobs in
  ticking chunks.
- `ItemTicks`: item drops and experience orbs, inside `EntityTick`. Large:
  many drops or orbs.
- `EntitySweep`: removal checks of frozen and distant mobs, inside
  `EntityTick`. Large: many mobs outside the ticking chunks.
- `Breeding`: breeding of animals, inside `EntityTick`. Large: many
  animals in one place.
- `VillagerRoutes`: the searches of the villagers for a way, inside
  `EntityTick` (R577). Large: many villagers that look for a way at once,
  or places that no way leads to.
- `EntityRoute`: entity events and explosions. Large: many explosions in
  one tick.
- `Spawner`: natural mob spawning. Large: many mobs around the player.
- `ChunkLoad`: loading and unloading chunks. Large: many chunks arriving
  at once. Read its five steps below to see which kind of work.
- `ChunkPoll`: taking finished terrain from the background threads, inside
  `ChunkLoad`. Large: many new chunks arrived in one tick.
- `ChunkDecorate`: trees, ores, caves, lakes, and structures of new chunks,
  inside `ChunkLoad`. Large: decorating one chunk is slow.
- `ChunkFinish`: chests, first light, and animals of new chunks, inside
  `ChunkLoad`. Large: lighting one chunk is slow.
- `ChunkRead`: reading chunks from the save and asking for new terrain,
  inside `ChunkLoad`. Large: a slow disk or a big save.
- `ChunkUnload`: taking far chunks out of the world for the save, inside
  `ChunkLoad`. Large: many chunks left at once.
- `Save`: the main thread's share of the saves, which is copying changed
  chunks for about 2 ms a tick (R585). The save thread, which packs and
  writes, is not in the log. While a save runs behind a menu there is one
  sample a frame. Large: much changed between two saves.
- `Redstone`: pressure plates and tripwires. Large: many entities on
  plates.
- `Travel`: a change of dimension. Large: much land was loaded. Read its
  four steps below to see which part.
- `TravelClose`: ending what belongs to the old dimension, inside `Travel`.
  Large: much light was left, or a worker was slow to give its land back.
- `TravelLand`: taking all land out of the old world, inside `Travel`. Large:
  many chunks, entities, or waiting block ticks.
- `TravelWrite`: handing the land to the save thread, inside `Travel`. Large:
  many chunks. The writing itself is not in the log.
- `TravelOpen`: opening the new dimension, inside `Travel`. Large: something
  of the new dimension is worked out at its first use.
- `Other`: clock, weather, light, portals, and events. Large: much light
  or weather work.
- `TickTotal`: the whole tick, input included. Large: over 50 ms lags.
- `FrameRender`: the whole drawing of one frame. Large: drawing is the
  cost.
- `RenderWorld`: sky, fog, terrain, and player, inside `FrameRender`.
  Large: a busy scene.
- `MeshBuild`: the main thread's share of chunk meshes, inside
  `FrameRender`. Large: many new meshes at once.
- `RenderEntities`: entity models and shown hitboxes, inside
  `FrameRender`. Large: many entities in view.
- `RenderHud`: the HUD and GUI painting, inside `FrameRender`. Large: a busy
  screen or a long chat.
- `RenderUpload`: turning the frame's entities, lines, and items into vertex
  data and sending it to the GPU, and sending the changed rows of the HUD
  layer to the GPU. In the window the HUD rows are sent while the frame is
  shown; that time is counted here and taken out of `Present`. Large: much
  per-frame geometry, such as many mobs in view.
- `RenderSubmit`: recording the draw commands of the world and handing them
  to the GPU. On a frame that is read back (a screenshot, or every frame with
  `--cpu-present`) it also holds the pass that lays the HUD layer over the
  world for the readback. Large: very many chunk sections in view.
- `RenderReadback`: waiting for the GPU and copying the finished picture
  back. The window reads a frame back only for a screenshot, so the figure is
  0 on every other frame: `avg` is the mean over all world frames and `max`
  is the screenshot frame. With `--cpu-present` every frame has it. Large: a
  big frame or a slow GPU.
- `RenderHand`: the first-person hand, inside `RenderWorld`.
- `Present`: showing the frame in the window, inside `FrameRender`: the wait
  for the surface's next texture, the pass that lays the HUD over the world
  at window size with its submit, and the present. After a resize it also
  holds the one configuration of the surface, which waits for the GPU. With
  `--cpu-present` it is the CPU scaling and the softbuffer present. Large: a
  slow GPU, a resize, or a hidden window whose surface gives no texture (up
  to 1000 ms a frame).
- `RenderWorld` holds the world's own upload and submit, so `RenderUpload`
  can be larger than its share of `RenderWorld`. On a loading or menu screen
  the three parts above are not recorded: the HUD upload is in `RenderHud`
  and the composite in `Present`.
- `FrameTotal`: the whole frame, ticks included. Large: the frame loop is
  slow as a whole.

Three points about the phases:

- Nested phases are parts of the phase they sit in. Never add them to it.
  `EntityTick` minus its five parts is the time of projectiles, primed
  TNT, falling blocks, and lightning bolts. `ChunkLoad` minus its five
  steps is the time of completing a respawn or a portal trip once its
  chunks are ready. `Travel` minus its four steps is next to nothing.
- `MeshBuild` is only the main thread's share. The mesh workers build the
  meshes on their own threads, and that build time is not in the log.
- The render phases come from drawn frames, not from ticks.

## 5. How to read a lag

1. Find the `SUMMARY` lines where `fps_avg` or `fps_min` drops, or where
   `tick_max_ms` goes over 50. Note their `t=` values.
2. In those lines, read `slowest` and the `phases` list. The phase with the
   largest `max` is a spike, and the phase with the largest `avg` is a
   steady cost. If the frame rate fell while the ticks stayed fast, look at
   the render phases. If `lagged` is above 0, look at the tick phases.
3. Read the `SLOW_TICK` lines of the same time. Their breakdown shows which
   part of each slow tick took the time.
4. Read the `COUNTS` line of the same time. Many entities, many loaded or
   ticking chunks, or many `mesh_builds` often explain a slow phase.

## 6. What to send back

Send:

- the whole log file of the run in which the lag happened, from the `logs`
  folder. Do not cut it down, since the header and the summaries are needed;
- the time the lag happened, as the `t=` value if you know it, or as your
  own clock time;
- what you were doing: where you were, what you did, and what looked slow,
  such as the frame rate, stutters, or freezes.

The log holds no personal data. It does not write the player's name, the
player's position, or the world's name. Its lines hold only timings, counts,
the game version, the operating system, the CPU count, the view distances,
the difficulty, and the GPU name.
