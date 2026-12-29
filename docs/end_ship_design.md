# The End ship that sails: the whole design

Written by the lead architect from engine_1.md, engine_2.md and level.md, after a check of their main claims
against the code. The words of the owner (REQUEST.md) are the specification. "APPROX" marks a choice of our
own that he may change. Paths are below `tree/crates/` (below `crates/` in the copy of a writer). Nothing here
was compiled or run. Line numbers are those of the copy that was read; the tree has moved on since (R587 to R595), so
look for the name and not for the line. Costs are worked out from the code and from the figures of R583 to R586. Two things were
tried by calculation: the plan of the ship (section 19) and the rules for sites and routes (sections 5.3, 7.4
and 7.5), with random islands of the same sizes and density as those of the game.

This is the last version. Three critics read the one before it. Section 20 lists what was changed after them, and
what was not followed and why.

**Who reads what.** Everybody: sections 1 to 6, and the section of his own unit in 9. Then: unit 1 sections 7.1
to 7.4, 12 to 14, 19; unit 2 sections 7.6, 14, 17.3, 18; unit 3 section 7.7; unit 4 sections 7.8, 7.9, 15, 16;
unit 5 sections 7.5, 7.10, 14, 16, 17; unit 6 sections 4, 7.11, 8, 16. The lead: 9 to 11, 20.

| | |
|---|---|
| 1 to 5 | choice, words, story, rules, budgets |
| 6 to 8 | shared files in full, contracts, order of a tick |
| 9 to 11 | the six units, how they are joined, risks and open points |
| 12 to 19 | the level: plans, way, chests, scene, journey, harbour and house, books, program |
| 20 | the findings of the critics |

---

## 1. The choice

### 1.1 What is chosen

**The ship never moves. One vector does.** The blocks of a ship are ordinary blocks in ordinary chunks of the
End, 4,194,304 blocks east of the place where she is seen, in a part of the End where no land is made: the
DOCKS. One vector, the DRIFT, says where she is seen: `land = dock + drift`. At her pier the drift is the
constant (-4194304, 0, 0). Under way it changes with time. She lies in the docks from the first day, moored
ships included. A player who steps aboard changes from the land's coordinates to the docks', and nothing on his
screen moves by it.

This is the way of engine_2.md. From engine_1.md come: slowing down by degrees when the land is late (engine_2
stopped the ship dead), and the rule that a ship is at home again as soon as nobody is near. From level.md
come the ship, the scene, the house and the books. Changed or added here: **the ship carries a gangway of her
own, so ship and land need share no floor**, the wards are simpler, a boat is the only thing one rides, the wait
in the black uses the `Arrival` that exists, the stones of the road are laid by the session, and the course is
worked out anew (7.5).

**The gangway.** The last rows of the pier, plan `z` -6 to -1, are blocks of the ship. They lie in the docks and sail
with her as a plank that sticks out. The pier of the land ends at row -4. So the three rows -6 to -4 exist
twice, in the land and in the docks, with the same blocks at the same place on the screen, and whoever changes from
one space to the other between them has a floor under him in both. Nothing else in the land can be stood on within
reach of the hull. No collision, no ray and no ground reading knows of two spaces.

### 1.2 Why, against the other serious way

engine_1.md keeps the player in the land and moves the ship's collision boxes and rays by the drift. Both
work. What decided:

| | the player goes to the docks (chosen) | the hull comes to the player (engine_1) |
|---|---|---|
| standing, walking, jumping, chests, rays, doors, items on deck under way | today's code, in whole-number cells, unchanged | every body is carried each tick, and its last place is mended after its own tick; the order must never change |
| what is saved | the player and the things on deck lie in dock chunks; no saved place depends on the drift | things on deck are moved to the docks before each save and back after it; the player's place is kept twice |
| a crash between two files | cannot cut the ship or drop the player into the void | needs a rule of its own (`rider`) |
| land that is late | the eye is in the docks, which are always loaded | the renderer panics when the eye's chunk is missing (`render/src/renderer.rs:1706`) |
| what can be forgotten | a distance between ship and land that nobody translated: a sound not heard, a wrong number | a block read at a body that nobody translated: he sinks, or his jump is wrong |
| creatures | those on the land are 4 million blocks away, so nobody aboard is seen, followed or struck (point 4) | need rules |
| price | at the border one cannot aim across, and three rows of the pier are built twice (the gangway) | none there |

Other ways, rejected by both designs and by this one: a second `World` for the ship (engine_2.md counts 799
places that take a `World`, and `BlockPos` would have two meanings); writing the ship anew one block further on, 20 times a second
(6,600 meshes a second, the renderer starts at most 3,840); a dimension of its own (a loading screen at every
step overboard); a ship that is land while moored and is copied at departure (more code, a swap that must not
be seen, and old chunks cut her).

### 1.3 What was checked in the code

- One `World` is keyed by `ChunkPos` alone (`world/src/world.rs`), and land is already kept in a second, far
  place for a waiting respawn (`game/src/session/land.rs:147` `survey`, `:534` `is_far`).
- A section is drawn at `section_origin(pos) - eye`, in `f64`, narrowed last (`render/src/gpu_sections.rs:302`).
- All bodies collide through `collisions` (`world/src/collision.rs:40`), and a box that already overlaps a block is
  not stopped by it (`core/src/aabb.rs:268` `clip_axis`). So nobody may ever change space INTO a block, and no
  floor may be missing for one tick. The gangway sees to both.
- Of two faces in one plane the first one drawn wins (`depth_compare: Greater`, `render/src/gpu_terrain.rs:119`), and
  faces are not merged, one quad a cell face. So the three rows that exist twice do not flicker.
- The End is lit by the clock of the Overworld today (`render/src/renderer.rs:591`; R394, gap 3). By day there would
  be no dark ship. Unit 4 closes that gap (7.8).
- `Player::vehicle` is only ever a boat: `EntityStore::ride` of a horse seats nobody (`mobs/src/entity_store.rs:1254`).
- Every use of a held item on a block passes `held_barred` (`player/src/interaction.rs:714`), so one line there
  wards against placing, buckets, fire and bone meal.
- `EndIsland`: radius 6 to 20, top 56 to 100, one cell of 192 blocks, chance 0.6 (constants of `gen/src/end_island.rs`).
- Nothing deals `DamageType::OutOfWorld` today. Who falls, falls for ever. The rule exists: 4 points a hit
  (cleanroom-game-description.md:4581).
- A clip is decoded on the main thread the first time it plays (`audio/src/sound_bank.rs`, `clip_of`). Clips of
  7 to 9 seconds would cost a tick in the middle of the scene, so they are decoded ahead (7.9).
- Dock x are at most 6.3 million, inside the limit of 30,000,000 (`core/src/grid_units.rs:27`). An `f64` there
  steps by 9.3e-10, a hundredth of the sweep tolerance of 1e-7 (`core/src/aabb.rs:19`).

### 1.4 What is given up

- Turning and tilting. She slides along her course with her bow in one of four directions.
- Building aboard. The hull, five blocks round her, the pier and the house are warded.
- Aiming across the border. Aboard one cannot aim at the pier, nor from the pier at the hull. As both are
  warded, only the thin outline of a block is missing. What flies (pearl, arrow, item) changes over and hits.
- Being stopped by the hull. A creature of the land would walk through her. None may appear there.
- Light across the border. A lamp aboard does not light the pier.
- Animals aboard. Creatures never change over.
- Two ships away from their piers at once.
- The End ends 2,097,152 blocks east of its middle, 17 hours of gliding.
- A ship where a player has built. Such a site gets none (4.4). Nothing of his is deleted or locked away.

---

## 2. Words and coordinates

- **Land place, dock place, drift**: `land = dock + drift`. At rest the drift is whole blocks.
- **Air** of a ship: she takes aboard a body whose feet, as a dock place, come within 4 blocks of her hull box, and
  lets one go whose feet are more than 6.3 blocks from it. Between the two he stays where he is, so nobody
  flickers at the border. 6.3 is the end of the gangway (6 rows) and the half width of a player: who still
  touches the last plank is aboard, who does not has the pier under him, or nothing.
- **Gangway**: plan `z` -6 to -1, `x` 33 to 39: blocks of the ship, outside her hull box.
- **Docks of a ship**: the chunks that hold her hull and gangway (`GreatShip::chunks`) and a ring of 3 round them.
- **Own space** of a thing: that in which its coordinates lie. `x >= 2,097,152` is the docks.
- **Mooring**: the land cell in which a walker stands above the middle of the island, where the pier begins.
  Plan cell (36, 21, -44).
- **Heading**: the way the bow points. The drawings have it EAST. **Starboard** is `heading.rotate_cw()`. The
  pier always comes from port.
- **Clock** of a voyage: sixteenths of a tick.

From a plan cell `(px, py, pz)` to the land, with `m` the mooring, `d` the offset of the heading and `s` the
offset of starboard:

```
x = m.x + d.x * (px - 36) + s.x * (pz + 44)
y = m.y + (py - 21)
z = m.z + d.z * (px - 36) + s.z * (pz + 44)          dock cell = land cell + (4194304, 0, 0)
```

---

## 3. The story, and the twelve points

### 3.1 Step by step

1. **He finds her.** One island within some 300 blocks of the main island, and further out one in some 1,000 blocks,
   has a pier, seven wide, with pairs of End Rods, and at its end a ship 160 long that fills the view.
   `locate end_city` names the next one.
2. **The gate.** A gap in the rail, as today, a lamp on each side. Nobody is aboard. No door in the castles opens. Two
   fires burn beside a hatch, and down there it is light.
3. **The way.** Down the hatch, along the hall between the cabins, through the mess, round the dark Heart,
   through the garden, up the bow stair, past the map in the floor, along the gallery, up to the bridge: 258
   steps, a minute without a stop, five with a look into every room.
4. **The bridge.** Windows on three sides. Behind him the wall is open, and in the dark store beyond, over cloth,
   crates and spare yards, hangs a pair of wings, three times the size of life, bright, nine blocks up.
5. **The loom.** He walks up to take them, cannot, and looks down. A machine; close on its left a chest full of
   Chorus Fruit, close on its right one with five Elytras, all worn out or nearly. The slot says "0 / 32".
6. **He puts the fruit in.** The arrow fills. Behind the loom a dark crystal lights, and the next, and the light
   runs down into the floor and away. Then nothing. Then a heartbeat, slow, then faster. The store lights up round
   him, two lines of light run past his feet and out to the windows of the bridge, the arch on the bow lights,
   and every lamp of the ship after it. The two gates of the castle part. The sails fall, two of them before the
   windows. The horn. He is free all the while.
7. **She moves**, 27 seconds after the first fruit. She lifts and slides from the pier, then goes ahead, faster
   and faster for half a minute, to 30 blocks a second. Islands pass the windows, and between them the lamps of
   a road that somebody laid. He takes his new Elytra out of the loom, reads the map, looks down through glass.
8. **He grows tired**, before the harbour is in sight, or after four minutes. The picture darkens, clears, darkens.
   He can still walk to a window.
9. **He wakes in a bed** by a fire. He has everything he had. There is bread, a chest of gear with rockets, a
   warm bath, and three stands: a poem, a book about the bath, and a bare one.
10. **He goes out.** The ship lies at the quay, asleep again. Round the house is empty ground: the City to come.
11. **He goes home through the bath**, to his own bed. Or he wants to steer and searches a ship for the book.
12. **The next ship** brings him here again. Now he knows why.

### 3.2 The twelve points, answered

| point | answer |
|---|---|
| 1, much larger | 160 by 33 by 75 blocks, five and a half times as long as today; 33,000 blocks; 21 rooms on 5 decks |
| 2, able to move in space | the drift. She lifts, slides, gathers speed to 30 blocks a second, and sails 100 to 260 seconds. One can fall off, fly beside her and land on her |
| 3, the entrance as it is now | as today: a level pier from the middle of the island into an open gap in the rail. New, and for him to judge: seven wide in place of three, End Rods in seven pairs along it (the pier of today has none), and a post with a rod on each side of the gap |
| 4, no enemies, no dangers but the void | no spawner, no trap; no hostile creature may appear on her island, pier or in her, and those there are removed; land creatures cannot perceive who is aboard. The void now kills (unit 3) |
| 5, progress to the bridge | one lit way, told by lamps, a carpet and sight lines; no signs |
| 6, the wings on the wall and the machine | the store lies open to the bridge. The wings are seen first, out of reach, and are no item; a click on them gives a line. Below them the Wing Loom: 32 Chorus Fruit, 400 ticks, as a potion. Fruit chest left, Elytra chest right |
| 7, broken Elytras; the ship awakens; windows show the land | damage 431, 431, 428, 431, 420 of 432. The start of the loom is tick 0 of the scene. No cut scene, no lost control. The windows show the real land, loaded as she flies |
| 8, a planned route to the End City; he awakens in bed | the course follows from the seed. Before the harbour comes in sight, or after 4,800 ticks at the latest, he sleeps and wakes in the house. Nobody aboard can arrive awake |
| 9, the house | on a flat island of its own: bed, food, gear, the poem on a lectern |
| 10, the bath | leads to his respawn point by the rules of the End's exit portal (R539), without a death. A second book says so |
| 11, the third lectern | bare. Its book lies in the master's cabin of every ship and tells how to steer. That cabin is shut until his ship has brought him to the quay, so the book cannot give the story away before it has happened. The stand takes it |
| 12, steering not built | the helm is there; it "gives a hand's breadth and comes back". A steered course can later take the place of `ShipRoute` (section 11.3) |

---

## 4. The rules

### 4.1 The life of a ship

| stage | in the save | what is so |
|---|---|---|
| moored | nothing | drift `MOORED`, look "asleep" |
| waking | `Voyage { Waking, clock }` | the same drift, and the scene runs for 540 ticks |
| sailing | `Voyage { Sailing, clock }` | drift = `MOORED + route.at(clock / 16)`, look "awake" |
| docked | `Voyage { Docked, clock }` | drift = `MOORED + route.end()`, whole blocks, look "docked": as asleep, and the master's cabin stands open |

- **At most one ship is away.** The record holds one voyage (`LevelData::end.voyage`, which is also the truth while
  the game runs). All other ships are moored and need no word.
- **What wakes her.** `tick_ship` looks at the loom of the moored ship that the player is ABOARD: `work_left > 0`. It
  looks at the state and not at an event, so a crash cannot lose the scene. The clock starts at
  `16 * (400 - work_left)`. Any other voyage ends in that tick: he is aboard this ship, so he is not aboard that one.
- **A loom that runs under way, at the quay, or with nobody aboard only makes wings.** So 64 fruit cannot send a ship
  off without him. When a loom starts on a DOCKED ship she answers, once: a `Heartbeat`, ship's voice, and the line
  "She is home. She does not stir."
- **She goes home** (the voyage is cleared) when the player leaves the End by any way, or when he is not aboard and BOTH
  places are out of the range in which ships are kept: the one where she is seen, and her own pier. So she never
  appears at a pier or vanishes from the sky before anybody's eyes. While only her pier is in range she sails on
  unseen by the clock, and docks; the pier is empty.
- **The ship that he is aboard is always near.** Whatever a distance says, she is never put away, and her docks stay
  loaded. Every distance to a ship is taken with her OWN drift, never with the fallback `MOORED` (7.11).
- **Ships may sail again and again.** Doors that opened stay open. Nothing else is remembered.

### 4.2 Letting go and docking

In the tick in which the clock of Waking reaches 540 ticks the stage becomes Sailing with clock 0. Nothing else
happens: no block, no space and no place changes. Who stands within 6.3 blocks of her hull is aboard and goes with
her, on the gangway if he stands there. Who stands further out has the pier of the land under him. Docking is the
same thing backwards: the drift is whole again and the gangway lies on the end of the quay's pier.

**The land is late.** Each tick looks at the nine chunks round the place where the player will be in 24 ticks.
If one is not `Full`, the pace falls by 1/16 a tick, else it rises by 1/16 up to 1. The clock grows by the pace.
So she slows down and comes to rest within 16 ticks and 12 blocks, without a jolt. After a load the pace starts
at 0. When nobody is aboard the pace is always 1.

**Behind the loading screen nothing sails.** That screen closes only when every column of the render distance is
`Full` and meshed (`game/src/game.rs:1762`, `render/src/renderer.rs:1553`), and at 30 blocks a second that might never
be. So `Game::tick` tells the session whether the loading screen is up (`Session::curtain`, 6.3), and while it is,
the clock of Waking and of Sailing and the count of the sleep stand still, and the pace is 0.

**She waits for the sleeper.** While a living player is aboard, the clock of Sailing stops one tick short of
`route.ticks()`, where she lies at rest at the quay to a thousandth of a block. Only the sleep docks her then (16.3).
So nobody who boards late, comes back or loads near the end arrives awake.

### 4.3 Saves

The blocks, chests, loom, lectern, items and the player himself are saved where they are: in dock chunks, or at
a dock place in the player's file. The level record gets one optional field (6.2). The files are written in the
order chunks, level, player (`save/src/world_save.rs:377`). `Session::create` builds the fleet from the level BEFORE the
first tick (7.11), so the first `update_chunks` asks for the right land.

| left, saved or crashed while | what the world is when it opens |
|---|---|
| moored | as any land |
| waking | the scene goes on at its tick; `keep_look` makes the lamps agree; if only the chunks are new, the running loom wakes her at the right tick |
| sailing, aboard | he stands on the same plank. Behind the loading screen the docks and the land there load and she stands still; then she gathers pace |
| sailing, not aboard | he is where he was; she sails on |
| falling asleep | not saved: a save begins 60 ticks before the black, and he grows tired again from the start |
| in the black | `begin_save` writes nothing while an `Arrival` waits. A save that was already under way does close (`game/src/session/saving.rs:364`), and what it writes is whole: ship docked, he at the bedside, the wings still in the loom |
| awake in the house | a save begins as he opens his eyes; ship docked, he in the house |

| new on disk after a crash in the middle of writing | what opens | lost or doubled |
|---|---|---|
| some or all chunks | she is a little further back on her way, or still moored; he is on his plank | nothing of the ship |
| chunks and level | he is where the older file says: aboard, or on the pier from which she has left | nothing |
| level says Docked, he is still aboard | he stands on her at the quay and walks to the house | nothing |
| level has no voyage, he is aboard | she is moored, he is aboard | nothing |

No mixture can cut her, double her chests or set him into the void, since no saved place depends on the drift: who
is saved on the gangway stands on blocks of the ship. **Nothing changes hands in the black**: the wings go from the
loom into his bag in the tick in which he opens his eyes, and what finds no room stays in the loom.
What stays as it is for every chest of the game today: a thing that went from a chest to the hand just before
a crash can be missing or double when the chunk was written and the player's file was not. To close that needs
a journal of the whole save and is no part of this work.

### 4.4 Old worlds

- **A large ship is never cut.** No world has dock chunks yet.
- **A site where a player has built gets no ship.** When a site comes into range for the first time, its land is
  looked through, one chunk a tick, as the chunks become `Full`: the cells of the hull box at her pier grown by 5, and
  the box of the pier grown by 1. Any block entity, or any block but air (and End Stone in the box of the pier), and the site is REFUSED: no
  ship, no pier, no ward, for ever, and `locate` passes over it. When all chunks have been looked through the site
  is OPEN, for ever. The answer is kept in the level (`EndRecord::sites`, 6.2). Until then the ship is drawn but
  has no air, no wards and no pier, and the land chunks under her hull are kept loaded whatever the load radius
  is (`kept_rects`, 7.11), so she is settled long before he reaches her. New land passes the same way.
- **The pier, the stones of the road and the harbour are land.** Into chunks that were saved before they are
  written once, chunk by chunk, only over air and End Stone, so nothing of the owner's is replaced. The pier is
  known by its first floor cell in the chunk, as the causeway of R549 is (`game/src/session/end_exit.rs:123`); it is
  warded, so nobody takes that cell away. The harbour is free ground, where a player digs, so no cell of it can be
  the mark: the chunks that are done stand in the level (`EndRecord::harbour`).
- **The small ships of today** stay where they stand, with their chests and their whole Elytra. New land gets
  none, from the moment unit 6 is joined. One that lies across the edge of explored land stays cut, as R567 says. (To
  finish it by looking for a chunk without its cells would write a mined ship anew, chest and Elytra included.)
  A large ship never takes the island of a small one, nor touches its box, and her way leads over it.
- Sites on explored islands appear there too. That is how the owner's world gets ships near home.

### 4.5 He leaves her, he dies, he types

| case | what happens |
|---|---|
| jumps off under way | 6.3 blocks in her air, then he is in the land with her speed added; the drag of the air takes it within some 17 blocks. She sails on, docks, and is at home once he is far from her and from her pier |
| falls into the void | below 64 blocks under the lowest layer 4 points a hit, so he dies. His things are lost with him, as in any void. Things and boats that fall so far are removed |
| glides after her | beyond 4 blocks he flies in the land. Coming within 4 blocks takes her speed from his, so he lands softly, and a crash counts the speed against the ship |
| throws an Ender Pearl aboard or ashore | the pearl changes over as he would, and sets him where it lands |
| lands on a stone of the road | it stays. A stone is taken away only while he is aboard and nothing else lies or lives on it (7.5) |
| dies aboard | his things lie on the deck where he fell and age only while those chunks tick. His respawn leaves the End, so she is at her own pier again, with them. The death screen and `last_death` name the place on the ship AT HER PIER, and the chat says: "Your things lie aboard the ship. She has gone back to her pier at x, z." |
| `/tp x y z` | the numbers are land places, so he is off the ship; if they lie in the hull as it is seen now, he is in it. `~ ~ ~` works on deck |
| `/setblock`, `/fill`, `/summon` | land places too; in a resting hull they mean the ship's own cell. They pass the wards, for the owner |
| `/kill`, the exit portal, the bath | he leaves the End: she is at home |
| breaks, places, pours, lights a fire | refused in the hull and 5 blocks round it, on the gangway and the pier and in the house, also in Creative. Doors, chests, stoves, the loom and lecterns are uses and work |
| fire, lava, water, pistons, falling sand, explosions from outside | no warded cell changes by them (7.7). Sand that lands in one drops as an item |
| a boat on the deck | changes over with its rider, as a thing |
| pauses | no tick runs; she stands still |

### 4.6 Several ships

Every ship has her own docks, 4,194,304 blocks east of her own pier, so two never touch. All within range are
drawn, loaded, and, once open, warded. They share one plan in four colours (APPROX: purple, magenta, light blue,
white). Every ship leads to the one house of the world.

---

## 5. Numbers

### 5.1 Time in a tick and in a frame

| what | ms | from |
|---|---|---|
| tick, a ship near | 0.1 | 60 to 90 more ticking chunks, most of them air |
| tick, changing over, drift | 0.05 | one walk over the entities, a box test for each |
| tick, a site looked through, once a ship | 0.3 for each of some 50 ticks | one chunk a tick, 16 by 16 by 85 cells at most |
| tick, under way | as an Elytra flight at 30 blocks a second: 13 to 19 in all at 32 chunks | R584. The ship adds nothing but the two rows above |
| opening a world, or a ship coming into range | 2, once | `Generator::ship_route`, kept in `NearShip` |
| waking, the lamps | up to 3 of light a tick | 25 lamps at most in a tick, 4 on the mean; `spread_light` stops at 3 ms (`game/src/session/land.rs`) and carries the rest over, so the wave may run a tick or two behind |
| waking, the meshes | up to 20 sections a frame, 45 microseconds each | R583, `render/src/renderer.rs:121` |
| coming into range, once | about 170 dock chunks, 1 ms each at most for the 45 with blocks, spread by the budget of 6 ms a tick | R584 |
| frame, a ship in view | 0.2 | 90 sections more to test and draw; 50 lookups to follow |
| frame, eye enters another chunk | 0.05 for each ship | `TerrainGrid::place` walks 4,225 cells |

This keeps to 60 frames a second at 32 chunks and to ticks below 25 ms, as far as an Elytra flight at the
same speed does today. No new work grows with the render distance. Collisions cost what they cost today.

### 5.2 Constants (all APPROX)

| name | value | file, owner |
|---|---|---|
| `DOCKS_SHIFT`, `DOCKS_FROM` | 1 << 22, 1 << 21 | `core/src/docks.rs`, unit 3 |
| air in, air out | 4.0, 6.3 blocks from the hull box | `game/src/fleet.rs`, unit 6 |
| gangway | plan rows `z` -6 to -1; the land pier ends at -4 | `gen/src/great_ship.rs`, unit 1 |
| ward round the hull | 5 blocks | unit 6 |
| ring of dock chunks kept round the hull | 3 | unit 6 |
| range of ships | load radius + 4 chunks; put away at + 6 | unit 6 |
| `WAKING_TICKS` | 540 | `save/src/voyage.rs`, unit 5 |
| `LOOM_TICKS`, `FRUIT_PER_PAIR` | 400, 32 | `items/src/wing_loom.rs`, unit 2 |
| speed, gain of speed | 1.5 a tick, 0.0025 a tick each tick | `gen/src/ship_route.rs`, unit 5 |
| falling asleep | from 1,100 ticks before the end, or from 4,540 at the latest; it takes 260 | `game/src/session/sleep.rs`, unit 5 |
| light of the End | ambient 0.05, sky factor 0.20 | `render/src/light_map.rs`, unit 4 |

### 5.3 What the trial of sites and routes gave (40 seeds, 640 groups)

A ship in 79 of 100 groups of 960 by 960 blocks (74 in a second trial), so one in some 1,100 blocks; a place for the harbour found
after 84 of 512 draws at the most; voyages of 1,995 to 5,155 ticks, 3,708 in the middle; 5 in 100 end by the
limit of four minutes; the keel never less than 8 blocks above an island below it; at most 1.50 blocks a tick
across and 0.36 up; the change of speed from tick to tick never above 0.014. Without the stones of the road the
time in which no island is within 100 blocks is 3 seconds in the middle, 11 in one of ten cases and 32 at the
worst. That is why the stones are laid. That trial knew no small ships; since then the way also rises over them (7.5,
step 4), so unit 5 measures these figures anew in its test, and the climb may be up to 0.5 a tick.

**The nearest ship.** He has no wings before the first ship, so he comes on foot over a bridge that he builds. With one
rule for all groups the nearest mooring lay 550 blocks from the origin in the middle and 731 in one of ten seeds (400
seeds). With the rule of 7.4 for the four groups round the origin it is 289 in the middle, 365 in one of ten and
511 at the worst. The nearest small ship of today lies at some 300.

---

## 6. Shared files, in full

Each file belongs to one unit, which hands it in. The other units put the same text into their copies, so
that they can work, and do not hand it in. Whoever finds an error in one tells the lead and does not change it
alone.

### 6.1 `haiku_core` (unit 3)

```rust
// core/src/docks.rs
//! The docks: the part of the End in which the End ships keep their blocks.
//!
//! No land is made there. A ship is seen where her drift puts her (`Drift`).

use crate::{Vec3, CHUNK_WIDTH};

/// How far east of the place where a moored ship is seen her blocks lie, in
/// blocks: a whole number of chunks and of region files (APPROX).
pub const DOCKS_SHIFT: i32 = 1 << 22;

/// The first x of the docks, in blocks. No land is made from here on, and no
/// ship is moored beyond the negative of it (APPROX).
pub const DOCKS_FROM: i32 = 1 << 21;

/// The first chunk column along x of the docks.
pub const DOCKS_FROM_CHUNK: i32 = DOCKS_FROM / CHUNK_WIDTH;

/// Whether the point `at` of the End lies in the docks. It means nothing in
/// the other dimensions, whose land goes on there.
pub fn in_docks(at: Vec3) -> bool {
  at.x >= f64::from(DOCKS_FROM)
}

// core/src/drift.rs
//! Drift: what is added to a dock place to get the place in the land where
//! it is seen, at the last tick and at this one.

use crate::{BlockPos, Vec3, DOCKS_SHIFT};

/// The drift of a space of the End.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drift {
  /// The drift at the last tick.
  pub prev: Vec3,
  /// The drift at this tick.
  pub now: Vec3,
}

impl Drift {
  /// The drift of the land itself.
  pub const NONE: Drift = Drift {
    prev: Vec3::ZERO,
    now: Vec3::ZERO,
  };

  /// The drift of a ship at her own pier.
  pub const MOORED: Drift = Drift {
    prev: Vec3::new(-(DOCKS_SHIFT as f64), 0.0, 0.0),
    now: Vec3::new(-(DOCKS_SHIFT as f64), 0.0, 0.0),
  };

  /// The drift of a ship that rests `away` blocks from her own pier.
  pub fn resting(away: BlockPos) -> Drift {
    let away = Vec3::new(
      f64::from(away.x),
      f64::from(away.y),
      f64::from(away.z),
    );
    let now = Drift::MOORED.now + away;
    Drift { prev: now, now }
  }

  /// This drift one tick later, when it is `now`.
  pub fn step(self, now: Vec3) -> Drift {
    Drift {
      prev: self.now,
      now,
    }
  }

  /// The drift `partial` of the way from the last tick to this one.
  pub fn at(&self, partial: f32) -> Vec3 {
    self.prev.lerp(self.now, f64::from(partial))
  }

  /// The way of the last tick, in blocks.
  pub fn speed(&self) -> Vec3 {
    self.now - self.prev
  }
}

// core/src/chunk_rect.rs
//! ChunkRect: a rectangle of chunk columns.

use crate::ChunkPos;

/// The chunks from `lo` to `hi`, both of them included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkRect {
  /// The corner with the smallest x and z.
  pub lo: ChunkPos,
  /// The corner with the largest x and z.
  pub hi: ChunkPos,
}

impl ChunkRect {
  /// The square of the chunks within `reach` of `middle`.
  pub fn around(middle: ChunkPos, reach: i32) -> ChunkRect {
    ChunkRect {
      lo: middle,
      hi: middle,
    }
    .grown(reach)
  }

  /// This rectangle with `by` more chunks on every side.
  pub fn grown(&self, by: i32) -> ChunkRect {
    ChunkRect {
      lo: ChunkPos::new(self.lo.x - by, self.lo.z - by),
      hi: ChunkPos::new(self.hi.x + by, self.hi.z + by),
    }
  }

  /// Whether `pos` lies in it.
  pub fn contains(&self, pos: ChunkPos) -> bool {
    (self.lo.x..=self.hi.x).contains(&pos.x)
      && (self.lo.z..=self.hi.z).contains(&pos.z)
  }

  /// The distance from `pos` to its nearest chunk, as
  /// `ChunkPos::chebyshev` counts, 0 inside.
  pub fn distance(&self, pos: ChunkPos) -> i32 {
    let near = ChunkPos::new(
      pos.x.clamp(self.lo.x, self.hi.x),
      pos.z.clamp(self.lo.z, self.hi.z),
    );
    near.chebyshev(pos)
  }

  /// The chunk in its middle, rounded toward `lo`.
  pub fn middle(&self) -> ChunkPos {
    ChunkPos::new(
      self.lo.x + (self.hi.x - self.lo.x) / 2,
      self.lo.z + (self.hi.z - self.lo.z) / 2,
    )
  }

  /// Its chunks, by z and then by x.
  pub fn positions(&self) -> impl Iterator<Item = ChunkPos> {
    let ChunkRect { lo, hi } = *self;
    (lo.z..=hi.z)
      .flat_map(move |z| (lo.x..=hi.x).map(move |x| ChunkPos::new(x, z)))
  }
}

// core/src/ship_sight.rs
//! ShipSight: what the renderer must know of an End ship in view.

use crate::{ChunkPos, ChunkRect, Drift};

/// One ship that a frame draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShipSight {
  /// The ship, by the id of her site.
  pub id: ChunkPos,
  /// The dock chunks that hold her blocks.
  pub chunks: ChunkRect,
  /// Where she is seen.
  pub drift: Drift,
}
```

In `core/src/lib.rs`: `pub use docks::{in_docks, DOCKS_FROM, DOCKS_FROM_CHUNK, DOCKS_SHIFT};` and
`ChunkRect`, `Drift`, `ShipSight`. The section banners of the house style are left out above and belong in.

### 6.2 `haiku_save` (unit 5)

```rust
// save/src/voyage.rs
//! Voyage: the End ship that is away from her pier, or about to leave.

use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, CodecError};

/// The ticks from the start of the loom to the moment the mooring lets go
/// (APPROX).
pub const WAKING_TICKS: u32 = 540;

/// The parts of one tick that `Voyage::clock` counts.
pub const CLOCK_PER_TICK: u32 = 16;

/// The stage of a voyage. The codes are append-only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoyageStage {
  /// At her pier; the lamps come on.
  Waking,
  /// Under way.
  Sailing,
  /// At the quay of the harbour.
  Docked,
}

/// The one ship that is not simply moored.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Voyage {
  /// The id of her site.
  pub ship: ChunkPos,
  /// What she does.
  pub stage: VoyageStage,
  /// How long she has done it, in sixteenths of a tick.
  pub clock: u32,
}

impl Voyage {
  /// The whole ticks of the stage that are over.
  pub fn ticks(&self) -> u32 {
    self.clock / CLOCK_PER_TICK
  }
}

impl Codec for Voyage {
  fn encode(&self, w: &mut BinWriter) {
    w.i32(self.ship.x);
    w.i32(self.ship.z);
    w.u8(match self.stage {
      VoyageStage::Waking => 0,
      VoyageStage::Sailing => 1,
      VoyageStage::Docked => 2,
    });
    w.u32(self.clock);
  }

  fn decode(r: &mut BinReader<'_>) -> Result<Voyage, CodecError> {
    let ship = ChunkPos::new(r.i32()?, r.i32()?);
    let stage = match r.u8()? {
      0 => VoyageStage::Waking,
      1 => VoyageStage::Sailing,
      2 => VoyageStage::Docked,
      other => {
        return Err(CodecError::InvalidValue {
          what: "voyage stage",
          value: u64::from(other),
        })
      }
    };
    Ok(Voyage {
      ship,
      stage,
      clock: r.u32()?,
    })
  }
}
```

```rust
// save/src/end_record.rs
//! EndRecord: what the world remembers of its End ships and their harbour.

use haiku_core::{BinReader, BinWriter, ChunkPos, Codec, CodecError};

use crate::voyage::Voyage;

/// What the level keeps of the End ships. A world without any keeps the
/// default, which is not written.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EndRecord {
  /// The ship that is away from her pier, or about to leave.
  pub voyage: Option<Voyage>,
  /// The sites whose land has been looked through, by id: true for a ship
  /// that lies there, false for a site where a player has built.
  pub sites: Vec<(ChunkPos, bool)>,
  /// The chunks of the harbour whose part has been written.
  pub harbour: Vec<ChunkPos>,
}

impl EndRecord {
  /// Whether a ship lies at the site `id`; `None` while nobody has looked.
  pub fn site(&self, id: ChunkPos) -> Option<bool> {
    self.sites.iter().find(|(at, _)| *at == id).map(|(_, open)| *open)
  }

  /// Whether there is nothing to write.
  pub fn is_empty(&self) -> bool {
    *self == EndRecord::default()
  }
}

impl Codec for EndRecord {
  fn encode(&self, w: &mut BinWriter) {
    w.bool(self.voyage.is_some());
    if let Some(voyage) = &self.voyage {
      Codec::encode(voyage, w);
    }
    w.u32(count_of(self.sites.len()));
    for (id, open) in &self.sites {
      w.i32(id.x);
      w.i32(id.z);
      w.bool(*open);
    }
    w.u32(count_of(self.harbour.len()));
    for chunk in &self.harbour {
      w.i32(chunk.x);
      w.i32(chunk.z);
    }
  }

  fn decode(r: &mut BinReader<'_>) -> Result<EndRecord, CodecError> {
    let voyage = if r.bool()? {
      Some(<Voyage as Codec>::decode(r)?)
    } else {
      None
    };
    let mut sites = Vec::new();
    for _ in 0..r.u32()? {
      sites.push((ChunkPos::new(r.i32()?, r.i32()?), r.bool()?));
    }
    let mut harbour = Vec::new();
    for _ in 0..r.u32()? {
      harbour.push(ChunkPos::new(r.i32()?, r.i32()?));
    }
    Ok(EndRecord {
      voyage,
      sites,
      harbour,
    })
  }
}

/// A count as the `u32` the record stores.
///
/// # Panics
///
/// When `n` does not fit in a `u32`.
fn count_of(n: usize) -> u32 {
  u32::try_from(n).expect("the End record holds fewer than 2^32 entries")
}
```

`LevelData` gets `pub end: EndRecord`. On disk: the byte `END_TAG = 0xC9` and the record, written only when it is not
empty, AFTER the added rules (tag 0xC8) and BEFORE the stronghold record, which must stay the last field
(`save/src/level_data.rs:149`). So a level without ships keeps its bytes, and one without the tag reads as the
default. The test `r550_the_tag_is_no_first_byte_of_a_stronghold_record` (`level_data.rs:413`) gets the new tag.
`CodecError::InvalidValue` is used as in `level_data.rs:166`. The literals of `LevelData` outside the crate that get
`end: EndRecord::default()`: `game/src/session.rs:2899`, `game/src/game.rs:1194`, `game/src/session/`
`stronghold.rs:158`, `provisions.rs:199`, `readout.rs:122`, `pedestals.rs:132`, `stronghold_fixture.rs:65`,
`boat_chest.rs:164`, `reward_tests.rs:75`, `menu_tests.rs:94`, and `save/tests/spec_checks.rs:93`,
`save/src/world_save.rs:819`.

### 6.3 The view of the ship from the rest of the session (unit 4 hands in this first form)

```rust
// game/src/session/ship_view.rs
//! What the rest of the game asks the session about the End ships.
//!
//! This first form knows of no ship. The harbour and the voyage put the
//! answers in.

use haiku_core::{BlockPos, ChunkPos, Drift, Rgb, ShipSight, Vec3};

use super::Session;

impl Session {
  /// Where the player is in the land: his own place, or for one aboard the
  /// place where he is seen.
  pub fn place(&self) -> Vec3 {
    self.player.body.pos
  }

  /// The ship the player is aboard, by the id of her site.
  pub fn aboard(&self) -> Option<ChunkPos> {
    None
  }

  /// The drift of the space that the player's coordinates lie in.
  pub fn eye_drift(&self) -> Drift {
    Drift::NONE
  }

  /// The ships that a frame draws.
  pub fn ship_sights(&self) -> Vec<ShipSight> {
    Vec::new()
  }

  /// The whole ticks that the ship under the player has sailed, and those
  /// of her whole way; `None` for one who is not aboard a ship that sails.
  pub(super) fn voyage_ticks(&self) -> Option<(u32, u32)> {
    None
  }

  /// Hears of a loom that has just started. A ship at the quay answers.
  pub(super) fn loom_started(&mut self, _at: BlockPos) {}

  /// The colour that lies over the picture and how much of it, from 0 to 1:
  /// black as the player falls asleep, white in the bath.
  pub fn veil(&self, _partial: f32) -> Option<(Rgb, f32)> {
    None
  }

  /// The boxes of cells that nobody breaks or builds in, low and high
  /// corner, both included.
  pub(super) fn ward_boxes(&self) -> Vec<(BlockPos, BlockPos)> {
    Vec::new()
  }
}
```

Unit 5 fills `veil` and `ward_boxes` (the
house). Unit 6 fills the others and adds to `ward_boxes`. Unit 2 calls `loom_started`.

Unit 4 also adds the field `pub(crate) curtain: bool` to `Session` (false in `create`), and in `Game::tick`
(`game/src/game.rs:633`), beside `session.chunk_budget = chunk_budget;`, the line `session.curtain = curtain;` with
`curtain` worked out as `session_chunk_budget` (`:1382`) finds `Screen::Loading` on the stack. Units 5 and 6 read it.

---

## 7. The contracts between the crates

### 7.1 `haiku_content` (unit 1)

`BlockKind` gets five variants at its end: `ShipLamp`, `WingLoom`, `WingMount`, `Helm`, `WingGate` (R632). Their rows stand in a
new table `GREAT_SHIP` (`content/src/catalog/blocks/great_ship.rs`), after `STRONGHOLD` in `content.rs:133`; the
count of rows in `content.rs:803` becomes 1193. All five are unbreakable, drop nothing and have no item, as
the row `WARDED` of `stronghold.rs`.

| kind | name | properties | light | look |
|---|---|---|---|---|
| `ShipLamp` | ship_lamp | `Lit`, off | 15 while lit | full cube; `amethyst_block`, lit `pearlescent_froglight_side` |
| `WingLoom` | wing_loom | `HorizontalFacing`, `Lit` | 0 | full cube; front `loom_front`, sides `purpur_pillar_side`, top `amethyst_block`, lit top as the lamp |
| `WingMount` | wing_mount | `HorizontalFacing` | 0 | a hook on the wall behind it, no collision, but an outline of the hook that a use or a hit can find; the wings are drawn apart (7.8) |
| `Helm` | helm | `HorizontalFacing` | 0 | foot, post, ring of four bars with four spokes, 14 pixels across; collision of the post |
| `WingGate` | wing_gate | `HorizontalAxis`, `GateCell` 0 to 8, `Open`, `Lit` | 0 | a cell of a gate, 3 by 3 cells; shut a pane 4 of 16 thick, open nothing; the gate is drawn apart, as one piece (R632) |

`HorizontalFacing` is the side toward the room. The dark lamp shows `amethyst_block`, so the vein in the floor of the
store and the bridge is seen from the first visit as two lines of violet stone. `ItemKind::ShipBook` ("ship_book", "To Steer Her", stack 1) with
the new `ItemUse::ReadBook`; the matches on `ItemUse` that must be complete get an arm that does nothing, and
unit 2 fills it.

### 7.2 `haiku_world`: the stock of a chest (unit 1)

```rust
// world/src/ship_stock.rs
/// What a chest, a barrel or a lectern of an End ship or of the house holds
/// at first. The contents stand in section 14 of the design.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShipStock {
  Fruit, WornWings, Master, Chart, SailLocker, Letters, Cook, GalleyBread, GalleyCarrot, Stores,
  HoldPearls, HoldDiamonds, GardenFull, GardenHalf, ShipBook,
  HouseFood, HouseGear, HousePoem, HouseBathBook, HouseBare,
}
// world/src/chest_loot.rs: one more variant, `ChestLoot::Ship(ShipStock)`.
```

Generation records it with `ChunkRegion::push_pending_chest(pos, ChestLoot::Ship(stock))`, for lecterns too. The
session fills it in the same step (`game/src/session.rs:1323` `fill_pending_chests`).
`game/src/fixed_stock.rs`: `pub(crate) fn fixed_stock(stock: ShipStock, c: &Content) -> Vec<(usize, ItemStack)>`
gives slot and stack; `fill_container` (`session.rs:2749`) asks it first. `Chart` rolls the picks of today's
`END_CITY_POOLS` without the Elytra, from a table of its own; `END_SHIP_CHEST` and its tests stay for the
small ships. **A stock is recorded only for a cell that holds its chest, barrel or lectern by then**, and given to a
cell only where no block entity stands: `BlockEntities::insert` panics on a second one (`items/src/block_entities.rs:86`),
and an outer chunk that was saved as `Terrain` before this work is decorated later over cells that hold air.

### 7.3 `haiku_gen`: plan, site, harbour site (unit 1)

```rust
// gen/src/ship_role.rs        one variant for each role of the program in section 19
pub(crate) enum ShipRole { /* 48 */ }

// gen/src/ship_change.rs
/// One cell that differs between the ship asleep and awake.
pub struct ShipChange { pub cell: [i32; 3], pub tick: u32, pub kind: ShipChangeKind }
pub enum ShipChangeKind { Lamp, Door, Sail, Gate }

// gen/src/great_ship_plan.rs
pub struct ShipPlan { /* 160 * 75 * 39 roles, the changes, the stocks */ }
impl ShipPlan {
  pub const LOW: [i32; 3] = [0, 0, -6];             // rows -6 to -1 hold nothing but the gangway
  pub const SIZE: [i32; 3] = [160, 75, 39];
  pub const HULL: [i32; 3] = [159, 74, 32];         // the hull box runs from (0, 0, 0) to this cell
  pub const LOOM: [i32; 3] = [105, 34, 16];
  pub const HEART: [i32; 3] = [112, 14, 16];
  pub const GATE: [i32; 3] = [36, 21, 0];
  pub const DECK_START: [i32; 3] = [36, 21, 4];     // where `ship board` sets a player down
  /// The plan. It is built once, on the first call.
  pub fn get() -> &'static ShipPlan;
  /// The changes of the awakening in the order of their ticks: 550 lamps, 756 sail cells, 7 gate
  /// cells.
  pub fn changes(&self) -> &[ShipChange];
  /// The two halves of the door of the master's cabin, which opens at the quay and is in no `changes`.
  pub const CABIN_DOOR: [[i32; 3]; 2] = [[22, 21, 16], [22, 22, 16]];
}

// gen/src/harbour.rs          a pure function of the seed; the blocks are unit 5's
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Harbour { centre: BlockPos }                 // the middle column, at the top layer
impl Harbour {
  pub const TOP: i32 = 72;
  pub const HALF: i32 = 64;                             // the island is 129 by 129
  pub(crate) fn of(seed: i64) -> Harbour;
  pub fn centre(&self) -> BlockPos;
  /// The mooring cell of a ship with this heading: centre + starboard * 64, one above the top.
  pub fn quay(&self, heading: Direction) -> BlockPos;
}

// gen/src/great_ship.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GreatShip { id: ChunkPos, mooring: BlockPos, heading: Direction, colour: DyeColor }
impl GreatShip {
  pub fn id(&self) -> ChunkPos;                         // the group: (floor(x / 960), floor(z / 960))
  pub fn mooring(&self) -> BlockPos;                    // land
  pub fn heading(&self) -> Direction;
  pub fn land_cell(&self, plan: [i32; 3]) -> BlockPos;  // section 2
  pub fn dock_cell(&self, plan: [i32; 3]) -> BlockPos;
  pub fn plan_cell(&self, dock: BlockPos) -> Option<[i32; 3]>;      // None outside the box from LOW, SIZE wide
  pub fn hull(&self) -> CellBox;                        // DOCK cells, plan (0, 0, 0) to (159, 74, 32)
  pub fn hull_at_pier(&self) -> CellBox;                // the same box in the LAND
  pub fn gangway(&self) -> CellBox;                     // DOCK cells, plan (33, 20, -6) to (39, 23, -1)
  pub fn pier(&self) -> CellBox;                        // LAND cells, plan (33, 20, -44) to (39, 23, -4)
  pub fn chunks(&self) -> ChunkRect;                    // the DOCK chunks of `hull` and `gangway`
  /// The state that `change` gives its cell in a ship asleep or awake, turned to her heading.
  pub fn change_state(&self, change: &ShipChange, awake: bool, c: &Content) -> BlockStateId;
  /// Every cell of the ship asleep that lies in the dock chunk `chunk`, air included, with its stock.
  pub fn cells_in(&self, chunk: ChunkPos, c: &Content) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)>;
  /// The cells of her box in the dock chunk `chunk` that `cells_in` leaves out: `ship rebuild` empties them (R630).
  pub fn cells_beside(&self, chunk: ChunkPos) -> Vec<BlockPos>;
  pub(crate) fn decorate(region: &mut ChunkRegion, seed: i64, harbour: &Harbour);
}
/// The cells of the pier of a ship with this heading at `mooring`, rows -44 to -4, air included. The harbour uses
/// it for its four piers.
pub fn pier_cells(heading: Direction, mooring: BlockPos, c: &Content) -> Vec<(BlockPos, BlockStateId)>;

// gen/src/generator.rs        all of them empty or None when the generator does not fill the End
impl Generator {
  pub fn harbour(&self) -> Harbour;                     // kept in a OnceLock
  pub fn great_ship(&self, id: ChunkPos) -> Option<GreatShip>;
  /// The ships whose hull or pier, as seen at the pier, lies within `reach` chunks of `land`, by id.
  pub fn great_ships_near(&self, land: ChunkPos, reach: i32) -> Vec<GreatShip>;
  /// The nearest within 6 groups each way that `skip` does not name.
  pub fn great_ship_nearest(&self, x: i32, z: i32, skip: &[ChunkPos]) -> Option<GreatShip>;
}
```

`EndTerrain::generate` (`gen/src/end_terrain.rs:89`) returns the empty chunk at once when
`pos.x >= DOCKS_FROM_CHUNK`. The End branch of `Generator::decorate` (`gen/src/generator.rs:254`) calls
`GreatShip::decorate` for such a chunk, and `EndShip::decorate` for any other, until unit 6 takes that line out.

### 7.4 Where a ship lies (unit 1, `GreatShip::in_group`)

A group is 5 by 5 cells of `EndIsland` (960 blocks, 60 chunks). Its inner 3 by 3 cells are tried in an order drawn
with `Rng::for_block(seed, GREAT_SHIP_SALT, BlockPos::new(gx, 0, gz))`. The first island wins that has

1. a radius of at least 10 and a top of at least 64 (`MIN_RADIUS`, `MIN_TOP` of `gen/src/end_ship.rs:43`, `:48`);
2. as heading the axis along which the middle of the harbour lies further from it (`x` at a tie), and
   `harbour.quay(heading)` at least 1,000 blocks ahead of the mooring along that axis;
3. no other island (radius + 5, for the wobble of 4.5) within 8 blocks of the box from 36 blocks behind the mooring
   to 251 ahead, and from 44 to 86 to starboard: the hull, the first slide of 9, and the first 128 blocks of the way;
4. no other island within 2 blocks of the pier;
5. hull and pier outside the 160 blocks round the origin, as `EndShip::clear_of_centre`;
6. no box of a small ship (`EndShip::in_region` of the regions that can reach) within 2 blocks of hull or pier, and
   none within 8 blocks of the first 128 blocks of her way (added at the joining of unit 5);
7. hull, gangway and pier inside the group (this holds by itself for the inner cells).

No other heading is tried: the bow must point along the course. Some 21 to 26 of 100 groups stay without a ship. The
hull never leaves its group, so a dock chunk belongs to one group, and each chunk writes its own columns in any
order. The colour is drawn last from the same stream.

**The first ship is near.** The four groups that touch the origin (`gx` and `gz` each -1 or 0) try ALL 25 of their cells in
the order of the distance of the island's middle from the origin (then by `x`, then by `z`), and for them any radius and any
top will do in place of rule 1. Rules 2 to 7 hold. So the nearest mooring lies some 290 blocks from the origin (5.3).

**The harbour.** 512 draws from `Rng::for_block(seed, HARBOUR_SALT, n)`: an angle, and a distance of 3,600 to
4,400 blocks from the origin. `n` is `BlockPos::new(k, 0, 0)` for `k` from 0. The first centre with no island (radius
+ 5) in the square of 176 blocks to each side of it wins; `expect` with a message for the case that cannot be. APPROX:
far enough that a first voyage lasts two to four minutes.

### 7.5 The road (unit 5, `gen/src/ship_route.rs`, `gen/src/road_stone.rs`)

```rust
pub struct ShipRoute { /* tables, no cell depends on when it is asked */ }
impl ShipRoute {
  pub fn ticks(&self) -> u32;
  /// The way from the mooring at `time` in ticks: exactly zero at 0 and before, exactly `end` at `ticks` and after.
  pub fn at(&self, time: f64) -> Vec3;
  pub fn end(&self) -> BlockPos;                        // quay - mooring, whole blocks
  pub fn stones(&self) -> &[RoadStone];                 // in the order in which she passes them
}
pub struct RoadStone { pub lamp: BlockPos, pub passed: u32 }   // land cell of its End Rod; the tick at which it is 120
impl RoadStone {                                                // blocks behind the stern
  pub fn cells(&self, c: &Content) -> Vec<(BlockPos, BlockStateId)>;       // 13 + 5 End Stone, and the lit rod
}
impl Generator { pub fn ship_route(&self, ship: &GreatShip) -> ShipRoute; }     // about 2 ms; call once and keep
```

Let `A` be the blocks ahead and `B` those to starboard from mooring to quay, `D0` and `D1` the layers of the two
piers, `S(u) = u*u*(3 - 2u)` held to 0 to 1.

1. **Across**, over the way ahead `u`: `across(u) = B * S((u - 150) / (A - 450))`. So the first 150 blocks and the
   last 300 run straight, clear of both islands.
2. **Length** `L` of the curve `(u, across(u))`: a table every 16 blocks by Simpson, and Newton steps (four) from
   the table back to `u`. Straight lines between table entries would show as jerks.
3. **Speed** along the curve: from tick 100 on, 600 ticks of even gain, then even speed, then 600 ticks of even
   loss, then 100 ticks of rest. The top speed is taken a hair below 1.5 so that the length comes out exactly.
   `ticks = ceil(1200 + (L - 900) / 1.5) + 200`.
4. **Height** of the deck: base `D0` to `D1` by the same `S`, plus 6. For every 16 blocks of `u` the least height is
   the base, or 28 above the top of each thing under the hull there: islands (radius + 13), the hulls of other
   moored ships with the layer of their mast top, and the boxes of the small ships (`EndShip::in_region`, grown by 8) with
   their top layer, 16 above that of their island. The hull reaches from `u - 36` to `u + 123` and from
   `across + 43` to `across + 86`, taken over the samples before and after. Then the largest value within 15
   samples on each side, then a mean with the weights of a triangle of half width 13, then a quadratic B-spline
   through these. That is smooth and never below what is needed.
5. **Leaving and arriving**: the height is mixed from `D0` with `S(t / 400)` and to `D1` with `S((T - t) / 400)`. She
   slides `9 * S(t / 160)` to starboard, and `9 * S((t - T + 160) / 160)` back.

**The stones.** One every 48 blocks from 160 to 450 ahead of the mooring, then one every 96 up to `A - 400`; port,
starboard, port and so on. The lamp stands 25 blocks beside the hull. Counted to starboard from the mooring that is
`least + 19` for a stone to port and `most + 101` for one to starboard, where `least` and `most` are those of
`across(u)` for `u` from the stone less 130 to the stone plus 40. So she never touches one however she slides. Its
layer is that of the window of the bridge as she passes (deck + 14 at `u` = stone - 96). A stone inside an island (radius
+ 6) or in the box of a small ship is left out. Under the lamp a disc of radius 2, under it a plus.

**A stone that he may need stays.** They are the only ground between the islands, and somebody may stand on one. The
session lays a stone only where all its cells are air. It takes one away, from the tick `passed` on, only while the
player is ABOARD her, when no entity is within 8 blocks of the lamp, and when the box round its cells (5 by 5, 4
high) holds nothing but its own cells and air. In every other case it stays for good. The stones less than 450 ahead of
a mooring are laid again when the ship is near and moored, since they are what one sees from her bridge.

### 7.6 `haiku_items`, `haiku_player`: loom and books (unit 2)

```rust
// items/src/wing_loom.rs                               disk tag 10 in block_entity.rs: two slots, u32
pub const LOOM_TICKS: u32 = 400;
pub const FRUIT_PER_PAIR: u8 = 32;
pub struct WingLoom { pub fruit: Option<ItemStack>, pub wings: Option<ItemStack>, pub work_left: u32 }
pub enum LoomStep { Idle, Started, Working, Finished }
impl WingLoom {
  pub fn new() -> WingLoom;
  /// Starts by itself with 32 or more fruit, no wings in the other slot and no work running. The fruit is
  /// taken at the START, so nothing can be broken off or lost.
  pub fn tick(&mut self, c: &Content) -> LoomStep;
  pub fn progress_ticks(&self) -> u32;
}
// items/src/book_id.rs, items/src/lectern.rs            disk tag 11: u8 (0 none, else id + 1), bool fixed
pub enum BookId { HarbourLight = 0, WarmWater = 1, ToSteerHer = 2 }       // append-only
pub struct Lectern { pub book: Option<BookId>, pub fixed: bool }
// BlockEntity::WingLoom(Box<WingLoom>), BlockEntity::Lectern(Lectern)
// MenuKind::WingLoom; SlotRef::LoomFruit, SlotRef::LoomWings; Menu::wing_loom(pos)

// player/src/player_event.rs
PlayerEvent::BookOpened { book: BookId, lectern: Option<BlockPos> }
PlayerEvent::BookLaid { lectern: BlockPos }
```

Only a lectern with a block entity takes a use; one that a player or a villager set down behaves as today. The
session makes the entity when it fills the stocks `ShipBook`, `HousePoem`, `HouseBathBook`, `HouseBare`. The loom's
entity is made at the first use, as `brewing_screen` does. In the step `Started` the session calls
`self.loom_started(at)` (6.3). Unit 6 needs only `BlockEntity::WingLoom` and
`work_left`, unit 5 only `wings`.

### 7.7 `haiku_world`, `haiku_player`, `haiku_mobs`: the space (unit 3)

```rust
// world/src/world.rs
impl World {
  /// The boxes of cells that no player and no process of the world changes, corners included.
  pub fn set_wards(&mut self, boxes: Vec<(BlockPos, BlockPos)>);
  pub fn is_warded(&self, pos: BlockPos) -> bool;
}
// player/src/body.rs, player/src/player.rs
impl Body {
  /// Takes the body into another space: `now` is added to its place, `prev` to the last one, and
  /// `now - prev` to its velocity. The fall distance stays.
  pub fn cross(&mut self, now: Vec3, prev: Vec3);
}
impl Player {
  pub fn cross(&mut self, now: Vec3, prev: Vec3);                 // the body; ends mining; keeps a glide
  /// Lays the player on the bed whose head half is at `bed`, as one who is just waking: `SleepState::Waking`,
  /// the head's middle as his place, no `Occupied`, no respawn point. Call it again in each tick to keep him there.
  pub fn wake_in(&mut self, bed: BlockPos);
}
// mobs/src/entity_store.rs
impl EntityStore {
  pub fn cross(&mut self, id: EntityId, now: Vec3, prev: Vec3);   // marks the chunks of both places dirty
  pub fn things(&self) -> Vec<(EntityId, Vec3)>;                  // id and feet of all that is no creature and no bolt
  pub fn forget_pearls(&mut self);                                // removes the Ender Pearls in flight, for the sleep
  /// Where the player is in the land, for the despawning by distance; `None`: his own place.
  pub fn set_viewer(&mut self, at: Option<Vec3>);
}
```

**No collision changes.** `collisions`, `raycast`, `exposure` and `ground_state` stay as they are: every body is in one space
and sees the blocks of that space only. An unloaded dock chunk is solid, as all land is (R27).

**Wards, against hands.** `Player::apply_mining` (`player/src/player.rs:1711`) drops a hit in a warded cell.
`use_on_block` and `place_on_block` (`player/src/interaction.rs:123`, `:193`) set `held_barred` when the hit cell or
the cell before its face is warded; on warded ground the spawn egg is barred too. `block_updates::place` and
`break_block` refuse as well (`PlaceError::Warded`, `WorldError::Unbreakable`), for callers to come.
`World::set_block` asks nothing: it is the hand of the game and of commands. **A bed on warded ground**
(`interaction.rs:324`) never explodes and never sets a point: it gives
`PlayerEvent::Message("You are not tired. You slept the whole way.")`.

**Wards, against the world.** The ground round the house is free, so what is done beside it must stop at its walls. These
write through `World::put`, which asks nothing, so each asks `is_warded` itself:

| what | where | a warded cell |
|---|---|---|
| explosion | `explosion_plan::cast` | is never added to `hit` |
| fire | `place_fire` (`world/src/fire_spread.rs:131`), `try_burn` (`:217`) | is not set alight and does not burn away. That covers spreading, lava, a charge and a blast, which all light through `place_fire` |
| water and lava | `accepts` (`world/src/fluid_flow.rs:504`) | takes no fluid. The bath is a source in a basin of full blocks and flows nowhere |
| piston | `classify` (`world/src/piston.rs:111`), before any other answer but `Own` | is `Cell::Stop`, also when it holds air |
| falling block | `FallingBlock::tick` (`mobs/src/falling_block.rs:141`) | takes no block: it drops as an item, as on a torch |

**The void.** In `Player::run_tick`, beside `apply_heat`: feet below `heights.min_y - 64` take 4 points of
`DamageType::OutOfWorld` through `hurt`, whose window makes that two hits a second (APPROX). `EntityStore::tick`
removes every entity below that layer. The docks have the same layers, so no translation is needed.

### 7.8 `haiku_render` (unit 4; the mount is unit 1's)

`Scene` (`render/src/scene.rs:28`) gets three fields; its ten literals are unit 4's to mend:

```rust
  /// The End ships in view.
  pub ships: &'a [ShipSight],
  /// The drift of the space that the player's coordinates lie in.
  pub eye_drift: Drift,
  /// The colour over the picture and how much of it (the sleep aboard, the bath).
  pub veil: Option<(Rgb, f32)>,
```

- **Layers.** Layer 0 is the land with today's `TerrainGrid`; each `ShipSight` has one more grid, kept by `id` in a
  `ShipLayer { id, chunks, grid }` (`render/src/ship_layer.rs`) for as long as the sight is there. With `D` the drift
  of a layer (zero for the land) and `E` the drift of the eye, both `at(partial)`: `shift = D - E`; a thing of
  the layer is drawn at its own place plus `shift`; the eye in the layer's own coordinates is `cam.eye - shift`.
- `refresh_meshes` (`render/src/renderer.rs:1504`): for each layer `fit`, `place` with the chunk of the eye in it,
  `follow`, `order_stale`. `TerrainGrid::follow(&mut self, world: &World, chunks: impl Iterator<Item = &'w Chunk>,
  now: f64) -> usize` gets the chunks to look at: all loaded ones for the land, those of the rectangle for a
  ship. A finished mesh goes to the layer whose `chunks` hold its position, else to the land. Jobs of ships are
  taken first within the same `SUBMIT_BUDGET`. `terrain_idle` waits for all layers.
- `begin_world` (`render/src/renderer.rs:1451`) drops all ship layers: a layer is kept by the id of a group, which every world
  has, so a second world would get the meshes of the first, and its count of flying jobs would never reach 0.
  `forget_chunk` (`:1478`) goes to the layers as well.
- `find_visible` becomes `add_visible(&self, view, shift, layer: u8, now, fade_seconds, out)`; the caller clears `out`
  once and sorts once. `VisibleSection` gets `corner: Vec3` (`section_origin(pos) + shift`) and `layer: u8`. So the
  glass of the bridge is blended after the land behind it. `write_instances` takes `section.corner - eye`. The
  sort of `VisibleTerrain` takes `corner`, and at the same distance the lower `layer`, so that of the three rows of the
  pier that exist twice the same ones win in every frame. Shaders, pages and packing stay.
- `FlatBatch::shift_since(mark, by)`, `TexturedBatch::mark()` and `shift_since(mark, by)`. The loop over entities runs
  once for each layer with the camera of that layer, then moves what it pushed. `draw_list`
  (`render/src/entity_range.rs:140`) leaves out the land by distance, but not the docks of a second ship, which lie as
  far from these as her pier does: so a ship's loop passes over every entity whose chunk is not in
  `sight.chunks.grown(1)`, or the things on the deck of one ship would fly along with another as ghosts. Light and
  blocks are read at the right cells by this. The loop over the extras is, with the `mounts` that unit 1 adds:

```rust
for &place in &self.visible.extras {
  let section = self.visible.sections[place];                               // it is Copy
  let marks = (self.textured.mark(), self.world_batch.mark());
  let mesh = mesh_of(&self.terrain, &self.ships, &section);                 // the grid of `section.layer`
  // chests, signs and pedestals as today, then:
  for &mount in mesh.mounts() {
    push_wing_mount(&mut self.world_batch, &self.models, scene, mount);     // render/src/wing_mount.rs, unit 1
  }
  let by = section.corner - section_origin(section.pos);
  self.textured.shift_since(marks.0, by);
  self.world_batch.shift_since(marks.1, by);
}
```

- `NeedleView::of` (`render/src/compass_needle.rs:81`) adds `eye_drift.at(partial)` to its place.
- `ScreenEffects::of` (`render/src/screen_effects.rs:123`) lays `scene.veil` as the last tint, and leaves its own sleep tint
  out while `scene.veil` is `Some`, also at 0.0: `wake_in` keeps the player in `SleepState::Waking`, which would lay 0.8
  black over his first look into the house. While the chunk of the eye is not loaded the app draws no world at all, on a
  background that is black already (`app/src/app.rs:70`), so the wait in the black needs nothing.
- **The light of the End.** Where `dimension.end_sky` is set, `draw_world` (`renderer.rs:591` to `:611`) builds the light map
  from constants and not from the clock: `END_AMBIENT` 0.05 on each channel, a sky factor of 0.20 and a sky colour of
  0xC8D2C4, a pale greenish grey (`light_map.rs`, APPROX). The description gives the End an ambient light of 0.25 and a sky
  factor of 0 (L106, L6010). In the open the two make the same 0.25. Under a roof ours leaves it dark, or no lamp
  would mean anything aboard. Day and night of the Overworld no longer show in the End, which closes gap (3) of
  R394. Every island of the End is then as bright as the Overworld at night, and no longer as bright as by day.
- **The mount** (unit 1): `SectionMesh` gets `mounts` beside `pedestals` (`render/src/section_mesh.rs:62`), and
  `EntityModel::push_wing_mount(&self, batch: &mut FlatBatch, hook: Vec3, yaw: f64, scale: f64)` draws the pair of
  `wing_model.rs` at full spread with the faces of `push_wings` (`entity_model.rs:1362`), scale 3.0: some 7 blocks
  wide. It is drawn at full brightness whatever the light at the hook is, so it is the first thing seen in the dark
  store. Unit 1 judges the size from plan (126, 33, 16), where he first sees the opening.

### 7.9 `haiku_audio` (unit 4)

`Sound` gets these at its end, first the left column and then the right one, with volume 1.0; `COUNT` becomes 36, and the test of the event names
allows "ui.":

| variant | event | | variant | event |
|---|---|---|---|---|
| `LoomTakes` | block.respawn_anchor.charge | | `ShipLeaves` | block.portal.travel |
| `Shuttle` | ui.loom.take_result | | `Hum` | block.beacon.ambient |
| `VeinClick` | block.copper_bulb.turn_on | | `FireCrackle` | block.campfire.crackle |
| `Heartbeat` | entity.warden.heartbeat | | `BathSplash` | entity.generic.splash |
| `LightReturns` | block.beacon.activate | | `BathLight` | block.beacon.power_select |
| `IronDoor` | block.iron_door.open | | `PageTurn` | item.book.page_turn |
| `SailFalls` | entity.ender_dragon.flap | | `BookPut` | item.book.put |
| `Chime` | block.amethyst_block.chime | | `MooringParts` | block.chain.break |
| `Horn` | item.goat_horn.sound.4 | | | |

All 17 events are in `sound_volumes.json`. Three new functions of `Audio`, each silent on the silent handle:

```rust
pub fn set_hum(&self, level: f32);        // a second loop beside the wind, clip of Sound::Hum; 0 holds it
pub fn set_share(&self, share: f32);      // 0 to 1, over every clip that starts from now on and over both loops
pub fn ready(&self, sound: Sound);        // decodes the clips of `sound` now, so that its first play costs no tick
```

### 7.10 `haiku_game`: harbour, house, sleep (unit 5)

```rust
// gen/src/harbour_plan.rs, gen/src/house_plan.rs
pub struct HarbourPlan { /* the Harbour */ }
impl HarbourPlan {
  pub(crate) fn write(&self, chunk: &mut Chunk, c: &Content);          // new land, from EndTerrain::generate
  /// The cells in `chunk`, for land that was saved before: island, paths, piers, house, with stocks.
  pub fn cells_in(&self, chunk: ChunkPos, c: &Content) -> Vec<(BlockPos, BlockStateId, Option<ShipStock>)>;
  /// The chunks that hold a part of it.
  pub fn chunks(&self) -> ChunkRect;
  pub fn area(&self) -> CellBox;  pub fn house(&self) -> CellBox;      // the warded box: house and porch
  pub fn bed(&self) -> BlockPos;  pub fn bedside(&self) -> BlockPos;  pub fn bath(&self) -> CellBox;
  pub fn food_chest(&self) -> BlockPos;  pub fn bare_lectern(&self) -> BlockPos;
}
impl Generator { pub fn harbour_plan(&self) -> HarbourPlan; }

// game/src/session/harbour.rs
impl Session {
  pub(super) fn tick_harbour(&mut self);                               // the part of each chunk, once; wards
  pub(super) fn tick_bath(&mut self) -> Result<(), GameError>;
}
// game/src/session/sleep.rs, game/src/drowsiness.rs
impl Session {
  pub(super) fn tick_sleep(&mut self);
  pub(super) fn wake_in_house(&mut self);                              // the black part at once; `ship house`
}
// game/src/arrival.rs: Landing::House
```

New land gets the harbour's blocks in `generate` and its stocks in `decorate`, by the rule of 7.2: only for cells that hold
their chest or lectern already.

**`tick_harbour`** goes over the loaded `Full` chunks of `HarbourPlan::chunks` that are not in `level.end.harbour`, one a
tick. It writes the cells of `cells_in` over air and End Stone, passes over those that are right already, gives a stock
only where no block entity stands, and puts the chunk on the list. In new land that changes nothing but the list. A chunk
on the list is never written again, so what he digs or builds there stays, and no End Stone comes for free. The House
landing (16.3) waits until the chunks of the house are on the list.

### 7.11 `haiku_game`: fleet and scene

```rust
// game/src/ship_look.rs, game/src/session/ship_scene.rs (unit 4)
pub(crate) enum ShipLook { Asleep, Waking(u32), Awake, Docked }
impl Session {
  /// Plays what the awakening sounds like at `tick`, and changes the cells that are due.
  pub(super) fn tick_awakening(&mut self, ship: &GreatShip, tick: u32);
  /// Makes up to 64 cells of the ship agree with `look`, going round the list of `ShipPlan::changes`. A door that
  /// is open stays open. `Docked` is `Asleep` and opens the door of the master's cabin too. Cells in chunks that are
  /// not `Full` are passed over, and so is a cell of the gate in which a body stands, until it is free.
  pub(super) fn keep_look(&mut self, ship: &GreatShip, look: ShipLook);
  /// Hum, wind over the deck, heartbeat by the Heart, the horn at half way. `speed` in blocks a tick; `None`
  /// when no ship is under way.
  pub(super) fn tick_ship_sounds(&mut self, sailing: Option<(&GreatShip, u32, u32, f64)>);   // tick, ticks, speed
}

// game/src/fleet.rs, game/src/session/voyage.rs (unit 6)
pub(crate) struct Fleet { pub(crate) in_end: bool, pub(crate) near: Vec<NearShip>, pub(crate) pace: u32, /* cache */ }
pub(crate) struct NearShip {
  pub ship: GreatShip, pub route: ShipRoute, pub drift: Drift,
  pub open: bool,                                                       // looked through and free (4.4): only then
                                                                        // she has air and wards
  pub shown: bool,                                                      // in range: drawn, and her docks are kept
}
impl Fleet {                                                            // no World in it, so it is tested alone
  /// The fleet of a level, before its first tick and at each entry into the End: the ship of `end.voyage`, with her
  /// route and with the drift of its clock as both `prev` and `now`.
  pub(crate) fn opened(generator: &Generator, dimension: DimensionId, end: &EndRecord) -> Fleet;
  /// NONE in the land. In the docks of a ship in `near`, that is her `chunks()` grown by 3: HER drift. MOORED is only
  /// for a dock place in the docks of none of them.
  pub(crate) fn drift_of(&self, at: Vec3) -> Drift;
  pub(crate) fn to_land(&self, at: Vec3) -> Vec3;
  pub(crate) fn own_space(&self, land: Vec3) -> Vec3;                   // a land place in the air of a ship: her dock place
  pub(crate) fn between(&self, at: Vec3, ear: Vec3) -> Vec3;            // `at` as somebody at `ear` has it
  pub(crate) fn crossing(&self, at: Vec3) -> Option<(Vec3, Vec3)>;      // (now, prev) to add when `at` changes over
}
impl Session {
  pub(super) fn land_chunk(&self) -> ChunkPos;                          // the chunk of `place()`
  pub(super) fn kept_rects(&self) -> Vec<ChunkRect>;                    // homes of a respawn; docks of the shown ships;
                                                                        // land under the hull of one not looked through
  pub(super) fn tick_ship(&mut self);
  pub(super) fn cross_airs(&mut self);
  pub(super) fn leave_ships(&mut self);                                 // from switch_dimension
}
```

**The change over.** For a body in the land at `p` with last place `q`, and an open ship with drift `D0`, `D1`: when
`p - D1` lies within 4 blocks of her hull box, `cross(-D1, -D0)`. For one in the docks of a ship and more than 6.3 blocks from
her hull box: `cross(D1, D0)` with HER drift, which `drift_of` still gives there, since her docks reach 48 blocks out.
A frame at the part `a` shows the land eye at `lerp(q, p, a)` and the dock eye at `lerp(q, p, a) - lerp(D0, D1, a)`,
and she is drawn with exactly that drift, so nothing on the screen moves. Creatures never change over.

**There is a floor on both sides.** A walker from the land goes aboard in the tick in which his feet pass plan `z` -4.
Until then he was on the land's row -5 or -4, from then on he is on the ship's. One who walks back changes over beyond
-6.3. The sweep of a tick goes down before it goes sideways (`world/src/collision.rs` `sweep`), so in that tick he was still
held up by the ship's row -6, and in the next one the pier holds him. While she sails the plank ends at -6, and beyond
-6.3 nothing touches it any more. No border lies on a face of the hull, and no change of space ever happens at a moment
that the ship chooses. With a closing speed under 4 blocks a tick nobody changes over into a block of hers; an Elytra with
a rocket against her full speed makes 3.2.

**Who is near.** `Fleet::near` holds, in this order: the ship of the voyage, always; the ship in whose docks the player is,
always; and those of `great_ships_near` within load radius + 4 chunks that `level.end` does not refuse. `shown` is true when he
is aboard her, or while the distance of `land_chunk()` from her chunks AS THEY ARE SEEN NOW is at most load radius + 4, and
false beyond + 6; in between it stays as it was. The first two rules come before every distance. `kept_rects` always holds the
chunks within 3 of the player's own when he is in the docks, also in the first tick of a session, before `near` is filled.

**Only in the End.** In the other dimensions `x` above 2,097,152 is ordinary land. There the fleet is empty, says so
(`Fleet::in_end`), and every function above gives back what it was given and `Drift::NONE`. Nobody else asks `in_docks`
but the generator of the End.

---

## 8. The order of a tick

In `Session::tick_with_input_time` (`game/src/session.rs:629`). New lines with their unit:

```
(Session::create, switch_dimension: self.fleet = Fleet::opened(..) [6], before the first update_chunks)
update_chunks                                        6: centre = land_chunk(), rectangles of the docks
tick_stronghold, tick_reveal, tick_end_exit
tick_harbour                                   [5]   the part of each harbour chunk, once; wards (until unit 6)
tick_ship                                      [6]   ships near, sites looked through, voyage, clock, drift, wards,
                                                     no-spawn zones, pier and stones; calls keep_look,
                                                     tick_awakening, tick_ship_sounds [4]
tick_stronghold_blocks, clock, night_skip, weather, block ticks, spawner
furnaces, brewing stands, tick_looms           [2]   calls loom_started
pedestals, containers, hoppers, spawners
player, his events, entities, their events, explosions, fights, plates, wires, world events
cross_airs                                     [6]   after ALL that moves a body, in the same tick as tick_ship
watch_trade, tick_totem
tick_sleep                                     [5]
spread_light, tick_bath?                       [5], tick_portal, save_schedule
```

`tick_ship` and `cross_airs` must each run once in every tick, in this order. When an `Arrival` waits, `cross_airs`
leaves the player alone. When `tick_sleep` writes the stage Docked, the drift follows in the `tick_ship` of the next tick;
the picture is black then.

---

## 9. The six units

All six are written at the same time, in separate copies of the tree. Numbers for the record: R600 to R605 for units 1 to
6 (R591 and R593 to R595 are taken in docs/architecture.md since this was begun); tests are named after them. A unit adds nothing to
docs/architecture.md but hands its row in as text. Who needs a function of another unit writes, in his own copy
only, a stub with the signature of section 7 and the simplest body, marked `// STUB of unit N`, and never hands it
in. Lines are estimates without tests. The same units stand in units.json, with the prompts of their writers.

### Unit 1, the ship herself (1,700 lines and 550 of tests). Joined first

**Work.** The four blocks and the book item (7.1). The stocks (7.2, 14). The plan: a port of the first half of the
program in section 19 into `ShipPlan::get`, with states by section 12.4. Sites, harbour site, empty docks,
decoration (7.3, 7.4). The great wings on the wall (7.8). The command `ship`:

```rust
// game/src/ship_op.rs
pub enum ShipOp { Board, Rebuild, Status, Wake, Sail(u32), Home, House }
// Command::Ship(ShipOp); usage "ship <board|rebuild|status|wake|sail <ticks>|home|house>"; level 2; only in the End
// game/src/session/ship_cmd.rs: pub(crate) fn ship_command(&mut self, op: ShipOp) -> Result<CommandOutput, CommandError>
```

`board` sets the player on the deck of the nearest great ship, behind the gate, looking in (`DECK_START`, by
`place_player` and `face`); `rebuild` writes the plan into her loaded dock chunks anew, takes away what only an older
plan had there (`GreatShip::cells_beside`, R630) and fills containers that have no entry; `status` names her id, mooring, heading and stage. The other four answer
`Failed("not built yet")` until units 5 (`House`) and 6 (`Wake`, `Sail`, `Home`) fill them.

**What can be played after it:** `ship board` in the End. The whole ship with her way, rooms, chests, the worn
Elytras and the wings on the wall, dark at midnight (by day too from unit 4 on), without her pier. Nothing in the land has changed, so the
owner's world is safe. What he changes in the plan reaches a ship he has seen by `ship rebuild`.

**Files.** content: `block_kind.rs`, `block_model.rs`, `block_shapes.rs`, `catalog/blocks/great_ship.rs`, `content.rs`,
`item_kind.rs`, `item_use.rs`, `catalog/items/utility.rs`. gen: `ship_role.rs`, `ship_change.rs`,
`great_ship_plan.rs`, `great_ship.rs`, `harbour.rs`, `end_terrain.rs`, `generator.rs`, `end_ship.rs` (two constants
`pub(crate)`), `lib.rs`. world: `ship_stock.rs`, `chest_loot.rs`, `lib.rs`. items: `end_city_loot_tables.rs`. game:
`fixed_stock.rs`, `ship_op.rs`, `session/ship_cmd.rs`, `command.rs`, `session.rs` (`fill_container`, `chest_table`).
render: `texture_atlas.rs`, `texture_pack.rs`, `mesh_builder.rs`, `section_mesh.rs`, `wing_mount.rs`,
`entity_model.rs`, `renderer.rs` (the loop of 7.8). audio: `block_sound_map.rs`.

**Tests.** The number of cells of each role and the hash of section 12.5. A walk through the finished cells of
all four headings, turned: from the gate every room of section 13 is reached, asleep only through the hatch, and the
master's cabin not at all until its door is open. A turned ship is the same ship: `plan_cell(dock_cell(p)) == p`, stairs,
doors and chests turned with her. The awakening is seen: by the rays of the program at least 100 of the changes from
the loom and 140 from the helm, and the mean block light on the floors of the store and of the bridge at least 11 awake.
Every site of 200 seeds keeps the seven rules of 7.4; a site is a pure function of the seed; the nearest mooring lies at
most 420 blocks from the origin in nine of ten seeds. Every chunk writes its own columns: whole in any order. The pier
of the land and the gangway hold the same blocks in rows -6 to -4. No lamp touches a chorus tree. Every stock fits its
container and is recorded only where its container stands; the worn wings survive saving (431, never 432:
`items/src/item_stack.rs:947`); no whole Elytra aboard. The dock chunks hold no End Stone but the plan's. The mount is
drawn on both paths. `ship board` stands him on solid deck.

**Assumes** nothing of the others but `core/src/docks.rs` and `chunk_rect.rs` (6.1).

### Unit 2, the loom and the books (1,100 and 350)

**Work.** `WingLoom` with its menu, clicks, screen and ticks; `Lectern`, `BookId`, reading screen, texts, laying and
taking the book; the lines of the helm and of the wings on the wall (7.6, 17.3, 18). `Session::tick_looms(&mut self,
ticking: &[ChunkPos])` in `game/src/session/looms.rs` follows `tick_brewing_stands` (`game/src/session.rs:1527`), sets the
state `Lit` while it works, plays `LoomTakes` at the start, `Shuttle` every 20 ticks and `EquipWings` at the end, and calls
`loom_started` at the start. Screen by the example
of the stand (`game/src/screen_layout.rs:1322`): 176 by 166, title "Wing Loom", fruit at (47, 35), wings at (119, 35),
between them `UiPrim::FurnaceArrow` at (79, 34), under the fruit "12 / 32" while less than 32 lie there. A shift click
sends fruit in; the wings slot only gives. `Screen::Book { book, page, lectern }`: 12 lines of 22 characters, "Page 2 of
5", Page Up and Down or the two arrows, "Take the book" where the lectern is not fixed. `BookTexts::load(stack:
&ResourcePackStack)` in render as `TotemPacks::load`; built in by `include_str!`, a pack's
`assets/haiku_craft/books/<name>.txt` goes before it; a file that does not fit is left out with a line in the log.

**Files.** items: `wing_loom.rs`, `lectern.rs`, `book_id.rs`, `block_entity.rs`, `menu.rs`, `menu_kind.rs`,
`menu_click.rs`, `slot_ref.rs`, `break_drops.rs`, `lib.rs`. player: `interaction.rs` (`open_block`), `player.rs`
(`ReadBook`), `player_event.rs`. game: `session/looms.rs`, `session/books.rs`, `session.rs` (one call, one arm of
`route_player_event`, one arm of `filled_entity`), `screen.rs`, `screen_layout.rs`, `game.rs`. render: `book_texts.rs`,
`window_art.rs`. app: `texture_setup.rs`. New: `crates/render/books/*.txt`.

**Tests.** 31 fruit do nothing, 32 give one new Elytra after exactly 400 ticks; a stack of 64 gives two; a full wings slot
stops the next start; the loom survives saving at every state; a hopper and a shift click behave. Texts: title at most
15 characters, pages at most 12 lines of 22. The bare stand takes only the ship's book and keeps it; the fixed ones
give nothing; a lectern without an entry behaves as today.

**Assumes** of unit 1 the kinds, `ItemKind::ShipBook`, `ItemUse::ReadBook`, `ShipStock`; of unit 4 the `Sound` names and
`loom_started`.

### Unit 3, the space (500 and 400)

**Work.** The shared core files (6.1), the wards against hands and against the world, the change of space of a body,
waking in a bed, the viewer of the entity store, the pearls, the void (7.7).

**Files.** core: the four files, `lib.rs`. world: `world.rs`, `block_updates.rs`, `place_error.rs`, `explosion_plan.rs`,
`fire_spread.rs`, `fluid_flow.rs`, `piston.rs`. player: `body.rs`, `player.rs`, `interaction.rs` (`use_on_block`,
`place_on_block`, the bed). mobs: `entity_store.rs`, `falling_block.rs`.

**Tests.** Two rafts, one in the docks and one in the land, that overlap in three rows as gangway and pier do: a walker with
the forward key alone goes from one to the other and back by `Body::cross` at 4 and at 6.3 blocks, at every speed up to a
sprint, with no fall, no hitch and never a box inside a block; one who sneaks at the end of the plank stays. A crossing
keeps every corner of land and ship at the same place from the eye within 1e-7, for random drifts, speeds and parts of a
tick. Nothing is broken, placed, poured, lit or blown up in a ward, in Survival and Creative; `set_block` still works.
A wooden house in a ward stands after 20,000 ticks beside a fire, beside lava, under a stream of water, before a piston
with Slime Blocks and under falling sand. A bed there gives a line. The void kills in Survival and removes an item. The
Endermen of an island stay when the viewer is there and the player is not.

**Assumes** nothing.

### Unit 4, picture, sound and scene (950 and 400)

**Work.** Layers, shifts, veil, the light of the End (7.8); the sounds and the three functions (7.9); `ship_view.rs` and the
curtain (6.3); the awakening, the looks and the sounds of the journey (7.11, 15, 16.2). While the player is aboard a moored
ship it readies one clip of the scene every 20 ticks. `play_wind` (`game/src/session.rs:1806`) takes the louder of the
glide and the ship's wind; `hush` holds the hum too.

**Files.** render: `scene.rs`, `renderer.rs`, `ship_layer.rs`, `terrain_grid.rs`, `visible_section.rs`,
`visible_terrain.rs`, `gpu_sections.rs`, `flat_batch.rs`, `textured_batch.rs`, `screen_effects.rs`, `light_map.rs`,
`compass_needle.rs`, and the tests that build a `Scene` (`hud.rs`, `camera.rs`, `pedestal_draw.rs`). audio: `sound.rs`,
`audio.rs`, `device_output.rs`, `sound_bank.rs`. app: `app.rs`, `headless.rs`. game: `session/ship_view.rs`,
`ship_look.rs`, `session/ship_scene.rs`, `session.rs` (fields, `play_wind`, `hush`), `game.rs` (the curtain).

**Tests.** With no ship every picture is what it was, on both paths, but in the End, whose picture is the same at noon and at
midnight, dark under a roof without a lamp and not dark under the open sky. A raft with a drift gives the picture of the
same raft as land, with the eye in the land and with the eye aboard, also between two ticks. A new drift starts no mesh
job and uploads no face. Glass of the raft before land is blended in the right order. Where a raft and land hold the same
blocks at the same place, 60 frames with a moving eye show no pixel that changes sides. Lids, items and creatures on the
raft are drawn at the shifted place and lit by their own cells, and of two rafts each shows only its own. A second world
opened after a first has no mesh of the first one's ship, and its terrain gets built. A veil of 0.0 hides the tint of
waking. The awakening makes each of the 1,313 changes once and never more than 76 in a tick; `keep_look` ends in the right
look from any mixture; doors stay open; the cabin opens in `Docked` alone.

**Assumes** of unit 1 `GreatShip`, `ShipPlan::changes`, `mounts`; of unit 3 the core files.

### Unit 5, harbour, road and house (1,150 and 500)

**Work.** The record (6.2). The road (7.5). The harbour, the house, the bath, the food filled again (7.10, 17). Falling
asleep and waking (16.3). `leave_end(&mut self) -> Result<(), GameError>` in `session/travel.rs`, taken out of `travel`,
which the bath uses too: `exit_dimension`, `exit_target`, `switch_dimension`, `hush`, `Arrival` with `Landing::Spawn`.
`ship house`.

**Files.** gen: `ship_route.rs`, `road_stone.rs`, `harbour_plan.rs`, `house_plan.rs`, `end_terrain.rs`, `generator.rs`,
`lib.rs`. save: `voyage.rs`, `end_record.rs`, `level_data.rs`, `lib.rs`, and the literals of 6.2. game: `arrival.rs`,
`drowsiness.rs`, `session/harbour.rs`, `session/sleep.rs`, `session/travel.rs`, `session/ship_view.rs` (`veil`,
`ward_boxes`), `session/ship_cmd.rs` (`House`), `session.rs` (fields, three calls, `player_died`).

**What can be played after it:** `ship house`, the poem, the bath.

**Tests.** The road over 200 seeds, tick by tick, box against box: 8 blocks from every island and small ship, zero at the
start, whole at the end, at most 1.5 across and 0.5 up, and no change of speed above 0.02 in a tick; no stone in the way of
the hull; at least 480 blocks from the bridge to the edge of the harbour when the sleeper goes black. Harbour: free of islands in
1,000 seeds, whole in any order of chunks; written once and never twice, also after a pit was dug through any cell of a
chunk; a player's block stays; house chunks that an old version saved as `Terrain`, as `Decorated` and as `Full` all get their
chests, once, without a panic. House: every place reached from the bed, the three stands seen from the pillow, the lecterns
hold their books, the bed gives a line. The bath lands him as the exit portal does, with a bed, an anchor, without a
point, and costs no charge. Sleep: he keeps health, hunger, effects and every item; with a full bag the wings stay in the
loom, and with a quit at each tick from 200 to waking the Elytras are counted; stepping overboard at tick 259 clears the
picture; he who comes back 259, 100 or 1 ticks before the end, or loads there, wakes in the bed all the same; `/kill` and a
pearl thrown just before the black leave a session that goes on and saves. The level reads back with and without a record,
an empty record writes no byte, and an old level reads.

**Assumes** of unit 1 `GreatShip`, `Harbour`, `pier_cells`, `ShipStock`; of unit 2 `WingLoom::wings` and the lecterns; of
unit 3 `wake_in`, `set_wards`, `forget_pearls`; of unit 4 `set_share`, the sounds, `curtain`; of unit 6 `aboard` and
`voyage_ticks` (their first forms say `None`).

### Unit 6, the voyage (1,250 and 600). Joined last

**Work, in this order.**

1. *Land.* `Fleet::opened` in `Session::create` and `switch_dimension`, before anything asks for land. `LandView` becomes
   `(ChunkPos, i32, Vec<ChunkRect>)`; `survey`, `is_far`, `take_land`, `land_order`, `within`
   and `full_within` go by `land_chunk()` and `kept_rects()`. `ticking_chunks` and `live_chunks` add each shown ship's
   chunks grown by 1. `land_order` gets the middle of each near dock and the player's dock chunk as places, and his
   speed plus the ship's as heading. `take_decorated` recalls land round his dock chunk too. `spawn_ready` and
   `catching_up` ask for the ring round both chunks. The other calls of `player_chunk()`: `session.rs:656, 996, 1003,
   1076, 1103, 1137`, `saving.rs:401`. `spawnable_chunks` is empty aboard. `players` for the block ticks holds both
   places.
2. *At rest.* `near`, `open` and `shown` as in 7.11; the look through a site, one chunk a tick, and its answer in
   `level.end.sites` (4.4). `ship_view.rs`, wards of the open ships (hull in the docks grown by 5, gangway, the hull box at rest
   in the land grown by 5, pier; the house), no-spawn zones over island, pier, hull and harbour with `remove_hostiles_in`
   every 20 ticks, the pier and the first stones written into loaded chunks (keystone: the first floor cell of the pier in
   the chunk), `cross_airs`, `set_viewer`. The line of `EndShip::decorate` goes; `locate end_city` names great ships and
   passes over the refused ones.
3. *Under way.* Loom watch, clock with curtain, pace and the stop for the sleeper, drift, letting go, docking, going home
   (4.1); stones ahead laid, and those behind taken away by the rule of 7.5. `loom_started` on a docked ship.
4. *Translations.* Sounds: `play_sound` and `play_block` (`session.rs:1832`, `:1841`) take `between(at, eye)`. Places on the
   screen: `debug_overlay.rs:78`, `game.rs:2004`, `held_compass_reading` (`pedestals.rs:73`), `locate`. `last_death` in
   `player_died` (`session.rs:2144`): for one aboard his place plus `Drift::MOORED`, with the line of 4.5. Commands: `base` is
   `place()`, and the answer goes through `own_space` (`command.rs:1167, 1196, 1231, 1253`).
5. `ship wake` (stage Waking at 0), `ship sail <ticks>` (Sailing at that tick), `ship home`.

**Files.** game: `fleet.rs`, `session/voyage.rs`, `session/land.rs`, `land_work.rs`, `session.rs`, `session/saving.rs`,
`session/ship_view.rs`, `session/ship_cmd.rs`, `session/end_ship_cmd.rs`, `session/pedestals.rs`,
`session/travel.rs` (two calls), `command.rs`, `debug_overlay.rs`, `game.rs`. gen: `generator.rs` (one line).

**Tests.** With the forward key alone from the island to the gate and back, no fall. The forward key held against the closed
gate from tick 500 to 600, at each of 16 starts within a block: he sails on the gangway and never falls. One who stands 6.5
blocks from the hull when she lets go stays on the pier; one who stands at 6 sails. No chunk and no mesh job changes in that
tick. A boat, an item and the player on plan row -2; unload; load the dock chunk 20 ticks before the land: all three are
there. A chest, a door, the loom and a lectern work at full speed. He falls off with her speed and over loaded land; a
glider lands on deck unhurt; a pearl comes aboard and goes ashore, thrown at every angle at the last ten rows of the pier.
**Load a save** aboard at tick 2,000, on her deck at the quay, and in the waking, and run 3 ticks: stage, clock and land
place are unchanged. With the curtain up the clock stands. An item on deck through a save, an unloading and a voyage is
there once. Every mixture of old and new chunks, level and player of section 4.3 opens, and blocks and items are counted.
The clock and the drift are the same after a load. Land that is late slows her and never drops him. Death, portal, bath
and `/tp` out of range send her home; wake her, step ashore and wait 2,000 ticks at the pier: the hull does not come
back. Feed the loom, leave with 200 ticks of work, come back: she lies there. A jump to a stone, then 400 ticks: he still
stands on it. A site with a chest under the hull is refused, is not located, wards nothing, and the chest opens. A second
ship wakes while the first lies at the quay. No creature sees who is aboard. The sound of the loom is not heard
on the island after she has left. A dock point 5.5 and one 9 blocks from the hull of a ship in mid voyage have her drift.
A player far east in the Overworld (`x` above 2,097,152) is in no docks. A tick aboard at 32 chunks stays below 25 ms (the
frame bench with `ship sail 2000`).

**Assumes** everything of the others as in section 7.

### Overlap

| file | units | why it is harmless |
|---|---|---|
| `game/src/session.rs` | 1, 2, 4, 5, 6 | single lines in different functions; section 8 gives the order of the calls. `player_died` has two: unit 5 drops the waiting arrival, unit 6 sets `last_death`. Unit 6 owns the rest |
| `player/src/interaction.rs` | 2, 3 | `open_block` arms; the two entry functions and the bed |
| `render/src/renderer.rs` | 1, 4 | the loop is printed in 7.8 |
| `gen/src/generator.rs`, `end_terrain.rs`, `lib.rs` | 1, 5, 6 | own blocks of functions; one line |
| `game/src/session/ship_view.rs`, `ship_cmd.rs` | 1, 4, 5, 6 | one function or arm each |
| `game/src/command.rs`, `session/travel.rs`, `game.rs` | 1, 2, 4, 5, 6 | different functions |

---

## 10. How they are joined

1. **Unit 1.** Play: `ship board`. Look at the hull from outside, the bow, the light, the size of the wings and the store,
   before anything else. Until unit 4 the End is still lit by the day of the Overworld, so look at her at midnight.
2. **Unit 2.** Play: the loom makes wings, the book can be read. She does not wake yet.
3. **Unit 3.** Nothing new to see but the void. All old tests must pass unchanged.
4. **Unit 4.** The End is dark at noon now: show the owner one island before and after. Take the frame bench before and after:
   no more than 0.05 ms without a ship.
5. **Unit 5.** Play: `ship house`, the poem, the bath.
6. **Unit 6.** Play: the pier, the walk aboard, and the whole story. First `ship sail 0` on the owner's own machine: does
   standing on her feel right? Then a voyage at 32 chunks with the lag log.

Until 6 the land is as before, so the owner can play his world between the steps. Only from 6 on new land has no small
ships, and piers appear.

If time is short, leave out in this order: the falling sails (leave them furled); the lights of the map; the sign of
wings; the boats and hatches on the deck; the order of the lamps (all at tick 200). What must stay: the line from the
loom to the Heart, the silence, the light in the two rooms and out to the bow, one deep sound, the windows, the lamps of
the road.

---

## 11. Risks and open points

### 11.1 Risks

1. **A distance between ship and land that nobody translated.** Unit 6, step 4 lists what a search of all reads of the
   player's place found. A forgotten one shows at once and loses nothing.
2. **The order in the tick** (section 8). A step that moves a body after `cross_airs` would show as a jump at the rail.
3. **The fleet must know the ship he is aboard before any land is asked for**, at a load and in every tick (7.11). If it does
   not, she is taken for a moored one, and the voyage ends. Unit 6 tests it first.
4. **The view from the bridge may be too empty.** Low flight and the stones are the answer; only playing tells.
5. **The look.** Nobody has seen the ship but as letters (12.3). Two thirds of her side are still plain Purpur Block. The
   bow, 550 lamps and the wings must be seen after unit 1.
6. **The End gets darker**, everywhere. If the owner does not like it, `END_AMBIENT` is the one number to raise, and the ship
   loses some of her dark with it.
7. **Sounds.** Nobody has listened to them. The horn is the fourth of eight calls; the deepest should be taken.
8. **The disk.** A voyage of 5,000 blocks at 32 chunks makes and saves some 21,000 chunks, as any flight does.
9. **A plan that changes after a ship was seen.** Her dock chunks are saved. `ship rebuild` is the way out; until then the
   vein of the new plan lights in her old rooms.
10. **A refused site stays refused**, also when the owner clears his building away. `ship status` names the state; a way to ask
    again is not built.

### 11.2 What the owner should decide (the default is what is built)

| question | default |
|---|---|
| The entrance | level pier into an open gap, as today; seven wide; rods in seven pairs; a post with a rod on each side of the gap. A beam with lamps over the gap was drawn first and left out |
| Size (3.2), form (12.3) | 160 by 33 by 75, ribs, bands, a stern gallery, folded wings and a bowsprit at the bow |
| Price of the wings (7.6) | 32 Chorus Fruit |
| Size of the wings on the wall (7.8) | three times life, always bright |
| Light in the End (7.8) | no day any more; 0.25 in the open as the description says, 0.05 under a roof |
| Building aboard, on the pier, in the house (4.5, 17.1) | not possible, also in Creative; commands may |
| A site where he has built (4.4) | gets no ship |
| The void (7.7) | kills |
| The small ships (4.4) | those that stand stay, new land gets none |
| Distance to the first ship (5.3) | some 290 blocks, a bridge over the void |
| The master's cabin and the third book (13) | shut until the ship lies at the quay |
| How long, how fast (5.2, 7.5) | 30 blocks a second, 100 to 260 seconds; he falls asleep before he sees the harbour |
| Leaving on foot (15) | the gate closes one block high; he can jump it |
| Where she is afterwards (4.1) | at the quay until he goes, then at her own pier |
| The stones of the road (7.5), the house (17), the texts (18) | as described |

### 11.3 For later

Steering: a second kind of course whose place is saved instead of its clock. `Fleet` asks only `at`, `end` and `ticks`.
The End City: the harbour island is bare but for the house. Animals aboard, two ships at once, light across the
border: not prepared.

---

## 12. The plan of the ship

She is a ferry. Those who reached the end of the world went aboard, lay down in the sleepers' room, and woke in a
house at the harbour. Her crew flew ahead on wings that they wove from Chorus Fruit. One night they flew and did
not come back. The table is still laid, the bunks are made, the baggage was never fetched. The player is told none
of this. He walks through her rooms, wants the wings on the wall, and does the natural thing.

| | small ship (R567) | this ship |
|---|---|---|
| length, width, height | 29, 13, 24 | 160, 33, 75 |
| pier | 26 by 3 | 44 by 7, the last 6 rows of it hers |
| blocks, air left out | | 33,644 with the pier |
| rooms | 1 | 21, on 5 decks |

`x` runs from the stern (0) to the bow (159), `y` up from the keel (0), `z` from port (0) to starboard (32); the middle
line is `z` 16. The pier lies at `z` -44 to -1, `x` 33 to 39: rows -44 to -4 are land, rows -6 to -1 the gangway of the ship. With north up the drawings show a ship that heads EAST.
Other headings are turned by quarters, never mirrored. The open deck is layer 20, level with the top of the island. Each
storey is 5 cells high under its ceiling. Floors: deck 1 at 8 (hold, foot of the Heart), deck 2 at 14 (berths, mess,
gallery of the Heart, garden), deck 3 at 20 (open deck, master's cabin, chart hall), deck 4 at 26 (quarterdeck, gallery,
sleepers' room), deck 5 at 32 (bridge, store; the program calls the store the wing room).

Three ideas: the goal is seen first (a high row of dark windows with a small light, from the pier); she is dark and the
way is lit (End Rods, two fires, a carpet, a candle here and there); one line of dark crystals runs through the
ceilings from the loom to the Heart, and nobody looks at it until it lights up. When it does, the answer comes to where
he stands: a second branch runs from the loom past his feet to the windows of the bridge.

### 12.1 The signs of the drawings

One sign stands for the whole column of one storey: the floor block at
layer F and the cells F+1 to F+5. "Air" means that air is written, so that
the ship is open where an island reaches in. The program's `column` is the
exact rule.

| sign | floor (F) | cells above | block (`BlockKind`) |
|---|---|---|---|
| space | none | none | outside the ship |
| `.` | bricks | air | `Rock(EndStoneBricks)` |
| `~` | bricks | runner at F+1 | `Carpet(Purple)` |
| `:` | beam | air | `Rock(PurpurPillar)` lying along x |
| `#` | purpur | purpur, 5 high | `Rock(PurpurBlock)` |
| `l` | purpur | as `#`, lamp at F+3 | `ShipLamp`, new |
| `I` | purpur | pillar, 5 high | `Rock(PurpurPillar)` upright |
| `W` | purpur | purpur, 3 glass, purpur | `Glass` |
| `V` | purpur | 5 glass | `Glass` |
| `G` | glass | air | `Glass` as a floor |
| `D` | purpur | 3 air, 2 purpur | open doorway, on the way |
| `O` | purpur | 5 air | open wall, full height |
| `d` | purpur | door 2 high, 3 purpur | `WoodDoor(Cherry)`, shut, off the way |
| `X` | purpur | iron door 2 high, 3 purpur | `IronDoor`, the master's cabin |
| `H` | purpur | wing gate 3 high, 2 purpur | `WingGate`, three columns to a gate |
| `o` | air | air | opening in the floor |
| `S` | step 6 of the deck below | air | top of a flight |
| `1` to `6` | bricks | stair at F+n, purpur under it | `RockStairs(PurpurBlock)` |
| `/` `\` | bricks | one stair at F+1 | as above, up to the stern, up to the bow |
| `r` | bricks | wall at F+1 | `RockWall(EndStoneBricks)`, 1.5 high |
| `R` | purpur | purpur at F+1 | the bulwark, as the rail of today |
| `Q` | purpur | none | roof |
| `a` | bricks | 1 high | `Rock(EndStoneBricks)`, a dais |
| `*` | bricks | End Rod at F+1, upright | `EndRod`, light 14 |
| `f` | bricks | lit brazier | `Brazier`, `Lit` 1, light 15 |
| `T` | bricks | table | `RockSlab(PurpurBlock)`, `SlabType::Top` |
| `t` | bricks | table with 3 lit candles | `Candle`, `Candles` 3, `Lit` 1 |
| `h` | bricks | chair | `RockStairs(PurpurBlock)`, back away from the table |
| `u` `U` | bricks | blanket, pillow | `WoolSlab(Purple)`, `WoolSlab(White)` |
| `B` | bricks | shelf, 3 high | `Bookshelf`; in the galley and the mess `Planks(Cherry)` |
| `c` `b` | bricks | chest, barrel | `Chest`, `Barrel` |
| `e` | bricks | lectern | `Lectern` |
| `p` | bricks | pot | `DecoratedPot` |
| `q` | bricks | crate, 2 high where (x+z) mod 3 is 0 | `StrippedLog(Cherry)` |
| `J` | bricks | the side of a boat on its chocks, 1 high | `StrippedLog(Cherry)` |
| `F` | bricks | folded cloth on a shelf: wool, planks, wool | `Wool(LightGray)`, `Planks(Cherry)` |
| `w` | bricks | bale, on deck a coil of rope | `Wool(LightGray)` |
| `v` | bricks | stove | `Smoker` |
| `Z` | bricks | rug | `Carpet(LightBlue)` |
| `C` | End Stone | chorus tree: 3 stem, 1 flower | `ChorusPlant`, `ChorusFlower` |
| `E` | End Stone | young flower | `ChorusFlower` |
| `M` | purpur | mast | `Rock(PurpurPillar)` |
| `K` `k` | black, End Stone | air | `Concrete(Black)`, `Rock(EndStone)`: the floor map |
| `n` `N` | lamp, gold | air | `ShipLamp`, `MineralBlock(Gold)`: lane and city |

No sign shows the lamps that lie in a floor: two rows in the store and on the bridge (`BRANCH`), four on the open deck.
Nor does one show that the hatch stair is open under its two upper steps, so that four cells lie before the door of the
stores and one walks round the back of the stair.

Stairs rise on their facing side (block_shapes.rs:1156), so the facing of a
flight is the way up: flights on decks 2 (bow) and 4 face the bow; the two
on deck 1, those on deck 3 and the hatch face the stern. A flight is drawn
as R544 asks: its top stair is level with the upper floor.

The rule of the ends of a flight (`ends()` measures it; the owner, 27
December 2026: "you gotta have space at the end of the stairs", and then
"There are still a few sus staircases"; the numbers APPROX, R613, R630):

* five free cells or more before its foot and behind its head, in each row;
* one can walk past each end: beside it, three rows far or up to the wall,
  three cells lie free along the way of the flight, and where the end lies
  in a doorway they are counted from the doorway on;
* nothing stands in that space, neither lamp nor crate, pot, chair or rail;
* a way along the rail round the opening above it is two cells wide or
  more. Where there is less room there is none at all: the hull comes up to
  the rail, or stores fill the gap;
* the foot looks into the room and not at the nearest wall;
* four free cells lie over every step.

The two single steps on deck 5 lead up to the loom and to the helm. Five
cells lie free before them, and three on top, up to the thing itself.

There are no `Bed` blocks aboard on purpose: a bed used in the End blasts
with power 5 (player/src/interaction.rs:324 to 331). The bunks are wool.

### 12.2 The decks

### Deck 5: the bridge and the store, or wing room (floor 32)

<!-- DECK5 -->
```text
      1         1         1         1         1
      0         1         2         3         4
      01234567890123456789012345678901234567890123456
z  0  QQQQQQQQQQQ                  IVVVVVI
z  1  QQQQQQQQQQQQQQQQQ            VGGGGGV
z  2  QQQQQQQQQQQQQQQQQQQQQQ       IGGGGGI
z  3  QQQQQQQQQQQQQQQQQ########VVVV*.....I
z  4  QQQQQQQQQQQQQQQQQ#oooooSD...........V
z  5  QQQQQQQQQQQQQQQQQ#oooooSD~~~.........VVV
z  6  QQQQQQQQQQQQQQQQQ#oooooSD.~~............VIV
z  7  QQQQQQQQQQQQQQQQQ########.~~...............VVV
z  8  QQQ######################.~~..................I
z  9  QQQ#I....IFFFIqqqIFFFIww#.~~.........tT.......V
z 10  QQQ#aaaaa/.....q.......w#.~B.........h.....h..V
z 11  QQQ#aaaaa/..............#.~B..................V
z 12  QQQ#aaaaa/..............#.~~.............*....I
z 13  QQQ#aaaaa/..............O.~~..................V
z 14  QQQ#aaaaa/..............O.~~.........\aaaa....V
z 15  QQQ#aaaaa/~~~~~~~~~~~~~~O~~~~~~~~~~~~\aaaa....V
z 16  QQQ#aaaaa/~~~~~~~~~~~~~~O~~~~~~~~~~~~\aaaa....V
z 17  QQQ#aaaaa/~~~~~~~~~~~~~~O~~~~~~~~~~~~\aaaa....V
z 18  QQQ#aaaaa/..............O.~~.........\aaaa....V
z 19  QQQ#aaaaa/..............O.~~..................V
z 20  QQQ#aaaaa/..............#.~~.............*....I
z 21  QQQ#aaaaa/..............#.~B..................V
z 22  QQQ#aaaaa/.........h....#.~B.........h.....h..V
z 23  QQQ#I....IqqpIFFFITTTIqq#.~~.........TT.......V
z 24  QQQ######################.~~..................I
z 25  QQQQQQQQQQQQQQQQQ########.~~...............VVV
z 26  QQQQQQQQQQQQQQQQQ#oooooSD.~~............VIV
z 27  QQQQQQQQQQQQQQQQQ#oooooSD~~~.........VVV
z 28  QQQQQQQQQQQQQQQQQ#oooooSD...........V
z 29  QQQQQQQQQQQQQQQQQ########VVVV*.....I
z 30  QQQQQQQQQQQQQQQQQQQQQQ       IGGGGGI
z 31  QQQQQQQQQQQQQQQQQ            VGGGGGV
z 32  QQQQQQQQQQQ                  IVVVVVI
```
<!-- /DECK5 -->

The store (x 104 to 123) is 13 cells high, up to layer 45. Along its walls stand crates, cloth on shelves, bales and a
work bench, between pillars that carry a lamp at eye height, and two spare yards lie on the walls above them. The
bridge is 5 high. The helm stands on its dais at (141, 34, 16). The two wings of
the bridge reach 4 to 6 cells beyond the hull, and their floor is glass.

### Deck 4: quarterdeck, gallery, sleepers' room (floor 26)

The quarterdeck, on the roof of the master's cabin:

<!-- DECK4A -->
```text
      0         1         2
      01234567890123456789012345678
z  0                RRRRRRRRR
z  1              RR.........Sooooo
z  2            RR...........Sooooo
z  3          RR.............Sooooo
z  4        RR..............R
z  5      RR................R
z  6    RR..................R
z  7  RR....................R
z  8  R.....................R
z  9  R*....................R
z 10  R.....................R
z 11  R.....................R
z 12  R.....................R
z 13  R.....h...............R
z 14  R.....h...............R
z 15  R.....h...............R
z 16  R*....h...............R
z 17  R.....h...............R
z 18  R.....h...............R
z 19  R.....h...............R
z 20  R.....................R
z 21  R.....................R
z 22  R.....................R
z 23  R*....................R
z 24  R.....................R
z 25  RR....................R
z 26    RR..................R
z 27      RR................R
z 28        RR..............R
z 29          RR.............Sooooo
z 30            RR...........Sooooo
z 31              RR.........Sooooo
z 32                RRRRRRRRR
```
<!-- /DECK4A -->

The gallery round the chart hall, and the sleepers' room under the bridge:

<!-- DECK4F -->
```text
      1         1         1         1         1
      0         1         2         3         4
      01234567890123456789012345678901234567890123456
z  0  ###l##W##l#
z  1  #.....rrrrr#W####
z  2  #.....Sooooor*...####l
z  3  #..~~~Sooooor.....#########
z  4  #..~..Sooooor.....123456...l##
z  5  #B.~..rrrrrrr...~~123456.....##l#W
z  6  #B.~............~~123456.....#....#l#
z  7  #B.~~~~~~~~~~~~~~~..####.....#.U.U.U.W#l
z  8  #B.~.........................#.u.u.u....#W#
z  9  #B....*......*...............#.............l##
z 10  #B....rrrrrrrrrrrrrrrrrrrrr..#................#
z 11  #B....rooooooooooooooooooor..#.U.U.U.U.U.U.U.U#
z 12  #B....rooooooooooooooooooor..#.u.u.u.u.u.u.u.u#
z 13  #B....rooooooooooooooooooor..#...............t#
z 14  #.....rooooooooooooooooooor..#................W
z 15  #...t.rooooooooooooooooooor..#................W
z 16  #..hT.rooooooooooooooooooor..d................W
z 17  #...t.rooooooooooooooooooor..#................W
z 18  #.....rooooooooooooooooooor..#................W
z 19  #B....rooooooooooooooooooor..#...............t#
z 20  #B....rooooooooooooooooooor..#.u.u.u.u.u.u.u.u#
z 21  #B....rooooooooooooooooooor..#.U.U.U.U.U.U.U.U#
z 22  #B....rrrrrrrrrrrrrrrrrrrrr..#................#
z 23  #B....*......*...............#.............l##
z 24  #B.~.........................#.u.u.u....#W#
z 25  #B.~~~~~~~~~~~~~~~..####.....#.U.U.U.W#l
z 26  #B.~............~~123456.....#....#l#
z 27  #B.~..rrrrrrr...~~123456.....##l#W
z 28  #..~..Sooooor.....123456...l##
z 29  #..~~~Sooooor.....#########
z 30  #.....Sooooor*...####l
z 31  #.....rrrrr#W####
z 32  ###l##W##l#
```
<!-- /DECK4F -->

### Deck 3: the open deck (floor 20)

Aft half. The gate is the gap in the rail at x 33 to 39:

<!-- DECK3A -->
```text
      0         1         2         3         4         5         6         7         8
      01234567890123456789012345678901234567890123456789012345678901234567890123456789012345
z  0                WW#############RRRI.......IRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRR
z  1              #W........#654321.....:::::...............................................
z  2            ##....BBBBB.#654321.....:::::...............................................
z  3          ##............#654321.....:::::...............................................
z  4        WW..............#####.......:::::........q........................JJJJJJJ.......
z  5      #W................#...........:::::........qq......................J.T..T..J......
z  6    ##..................#...........:::::................................J.T..T..J......
z  7  ##...Uu.e.............#...........:::::.................................JJJJJJJ.......
z  8  #....Uu...............#...........:::::...............................................
z  9  #....Uu...............#...w.......:::::...............................................
z 10  W.....................#...........:::::..............................rrrrrrrr...rrrrrr
z 11  W.....................#...........:::::...w...........................................
z 12  W.....................W...........:::::.*.......*.....frrrrrrrrrr.....................
z 13  #.....................W...........:::::...............Sooooooooor...........w.........
z 14  #.T.......ZZZZZ.......#...aaaaa...::::::::::::::::::::Sooooooooor...............aaaaaa
z 15  W.T.......ZZZZZ.......#...aaaaa...::::::::::::::::::::Sooooooooor...............aaaaaa
z 16  W.Th......ZZZZZ.......X...aaaaa...::::::::::M:::::::::Sooooooooor.........M.....aaaaaa
z 17  W.t.......ZZZZZ.......#...aaaaa...::::::::::::::::::::Sooooooooor...............aaaaaa
z 18  #.T.......ZZZZZ.......#...aaaaa...::::::::::::::::::::Sooooooooor...............aaaaaa
z 19  #.....................W...............................Sooooooooor.....................
z 20  W.....................W.................*.......*.....frrrrrrrrrr.....................
z 21  W.....................#...............................................................
z 22  W.....................#..............................................rrrrrrrr...rrrrrr
z 23  #.....................#...w...........................................................
z 24  #.....................#...............................................................
z 25  ##....c.p.............#..............q......JJJJJJJ.....................JJJJJJJ.......
z 26    ##..................#.............qq.....J.T..T..J...................J.T..T..J......
z 27      #W................#....................J.T..T..J...................J.T..T..J......
z 28        WW..............#####.................JJJJJJJ.....................JJJJJJJ.......
z 29          ##............#654321.........................................................
z 30            ##....BBBBB.#654321.........................................................
z 31              #W........#654321.........................................................
z 32                WW#############RRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRRR
```
<!-- /DECK3A -->

Forward half. The chart hall is two storeys high over the map:

<!-- DECK3F -->
```text
                    1         1         1         1         1         1
          9         0         1         2         3         4         5
      67890123456789012345678901234567890123456789012345678901234567890123456789
z  0  RRRRRRRRRRRRRR##lWWl#####
z  1  ..............#.....#######l###
z  2  ..............#.....654321.....##l##
z  3  ..............#.....654321~~...BBBBB###l#
z  4  ..............#.....654321.~........BBBBB###
z  5  ..........ww..W.....####...~.............BBB#l##
z  6  ..............W........*...~................B...###
z  7  ..............W............~....................Tt.l#W
z  8  ..............#............~~~~~~~~~~~~~~~~~~~~.h.....W#W
z  9  ..............#...c..........................~*..........W#l
z 10  rr...rrrrrrr..W......KKKKKKKKKKKKKKKKkKKKKKKK~~............*#R
z 11  ..............W......KKKKKKkKKKKKKKKkkkKKKKKK~~~~~~~~~~~~~~~#.RRR
z 12  ..............#......KKKKKkkkKKKKKKkkkkkKKKKK~~.....*..~~~~~#....RR
z 13  ..............#......KKKKKKkKKKKKKKKkkkKKKKKK~~.rrrrrrr~~~~~W......RRR
z 14  a.............#......KKKKKKKKKKKKKKKKkKKKKKKK~~.roooooS~~~~~#.........RR
z 15  a.............H......KnnnnnnnnnnnnnnKKKKKKKKK~~.roooooS~~~~~H...........RR
z 16  a.....M.......H......KnKKKKKKKKKKKKnnnnnnnnNK~~.roooooS~~~~~H............R
z 17  a.............H......KnKKKKKKKKKkKKKKKKKKKKKK~~.roooooS~~~~~H...........RR
z 18  a.............#......KnKKKKKKKKkkkKKKKKKKKKKK~~.roooooS~~~~~#.........RR
z 19  ....w.........#......KKkKKKKKKkkkkkKKKKKKkKKK~~.rrrrrrr~~~~~W......RRR
z 20  ..............#......KkkkKKKKKKkkkKKKKKKkkkKK~~.....*..~~~~~#....RR
z 21  ..............W......KKkKKKKKKKKkKKKKKKKKkKKK~~~~~~~~~~~~~~~#.RRR
z 22  rr...rrrrrrr..W......KKKKKKKKKKKKKKKKKKKKKKKK~~............*#R
z 23  ..............#..............................~*..........W#l
z 24  ..............#............~~~~~~~~~~~~~~~~~~~~.h.....W#W
z 25  .........q....W............~....................Tt.l#W
z 26  ........qq....W........*...~................B...###
z 27  ..............W.....####...~.............BBB#l##
z 28  ..............#.....654321.~........BBBBB###
z 29  ..............#.....654321~~...BBBBB###l#
z 30  ..............#.....654321.....##l##
z 31  ..............#.....#######l###
z 32  RRRRRRRRRRRRRR##lWWl#####
```
<!-- /DECK3F -->

### Deck 2: where they lived (floor 14)

<!-- DECK2A -->
```text
              1         2         3         4         5         6         7         8
      234567890123456789012345678901234567890123456789012345678901234567890123456789012345
z  1              #W#l##W#######W#l##W#l#######W#l##W##################W#l##W#l##W#l##W###
z  2            l#.........#...............#...........#...*........#......#......#......#
z  3          W#...........#..BBBBBBBBBBB..#...........#.....qqq....#.U..U.#.U..U.#.U..U.#
z  4        ##.............#.............p.#...........#.p..........#.u..u.#.u..u.#.u..u.#
z  5      ##...............#...............#.qq..qq..qq#............#......#......#......#
z  6      #..ww.ww.ww.ww...#...............#.qq..qq..qq#............#p.....#......#......#
z  7      #..ww.ww.ww.ww...#...............#.qq..qq..qq#............#......#.www..#.....h#
z  8      #..ww.ww.ww.ww...#...............#...........#............#......#.www..#......#
z  9      #................#...............#...........#............#B....t#B....p#B....c#
z 10      #................#....TTTtTTT....#...........#............#......#......#......#
z 11      #.*..............#...............#.p.........#.....*......#......#......#......#
z 12      #................#...............#.......b...#..####......###D######D######D####
z 13      #..p.............#...............#...........#..654321....O.*...*..*...*..*...*O
z 14      #................#...............#...........#..654321....O....................O
z 15      #................#...............#...........#..654321~~~~O~~~~~~~~~~~~~~~~~~~~O
z 16      #.c..............d...............d...........d..654321~~~~O~~~~~~~~~~~~~~~~~~~~O
z 17      #................#...............#...........#..654321~~~~O~~~~~~~~~~~~~~~~~~~~O
z 18      #................#...............#...........#..654321....O....................O
z 19      #..p.............#...............#...........#..654321....O.*...*..*...*..*...*O
z 20      #................#...............#...........#..####......###D######D######d####
z 21      #................#...............#.p....*....#.....*......#......#......#......#
z 22      #................#....TTtTTTT....#...........#............#......#......#......#
z 23      #................#...............#...........#............#B....T#B....c#......#
z 24      #..ww.ww.ww.ww...#...............#...........#............#.ZZZZ.#......#......#
z 25      #..ww.ww.ww.ww...#...............#.....rrrrrr#............#......#......#......#
z 26      #..ww.ww.ww.ww...#...............#.....Sooooo#............#.....p#B.....#......#
z 27      ##...............#...............#.....Sooooo#............#......#......#...h..#
z 28        ##.............#.b...........b.#.....Sooooo#.p..........#.u..u.#.u..u.#...t..#
z 29          W#...........#...vvvvvvvvv...#.....rrrrrr#.....qqq....#.U..U.#.U..U.#......#
z 30            l#.........#...............#.....qqqqqq#...*........#......#......#......#
z 31              #W#l##W#######W#l##W#l#######W#l##W##################W#l##W#l##W#l##W###
```
<!-- /DECK2A -->

<!-- DECK2F -->
```text
                    1         1         1         1         1         1
          9         0         1         2         3         4         5
      67890123456789012345678901234567890123456789012345678901234567890
z  1  ###W#l##W#l#######W#l##W#
z  2  ..............#..........l##W#l
z  3  ..............#..........##....##W#l
z  4  .BB.........p.#.....rrrrrrr.........####W
z  5  ..............#.....Sooooor...........#..WWW
z  6  ..............#.....Sooooor...........#.....WWWW
z  7  ..............#.....rrrrrrr...........#.E..C....WW#
z  8  ...hhhhhhhh...#.......................#......b.....###
z  9  ...TtTTtTTt...#....~~~~~~~~~~~~~~~....#.C..E..C.*E....###
z 10  ...TTTTTTTT...#....~rrrrrrrrrrrrr~....#..................###
z 11  ...hhhhhhh....#....~rooooooooooor~....#...................D.#W
z 12  ..............#....~rooooooooooor~....#.E..C.........*....D...WW#
z 13  ...........h..#*...~rooooooooooor~...*#............####...#......
z 14  ..............#....~rooooooooooor~....#...*......123456...#.t...W
z 15  ~~~~~~~~~~~~~~D~~~~~rooooooooooor~~~~~D~~~~~~~~~~123456...#.....W
z 16  ~~~~~~~~~~~~~~D~~~~~rooooooooooor~~~~~D~~~~~~~~~~123456...#p.h..W
z 17  ~~~~~~~~~~~~~~D~~~~~rooooooooooor~~~~~D~~~~~~~~~~123456...#.....W
z 18  ..............#....~rooooooooooor~....#...*......123456...#.....W
z 19  ..............#*...~rooooooooooor~...*#............####...#......
z 20  ..............#....~rooooooooooor~....#.E..C.........*....D...WW#
z 21  ...hhhhhhhh...#....~rooooooooooor~....#...................D.#W
z 22  ...tTTtTTtT...#....~rrrrrrrrrrrrr~....#..................###
z 23  ...TTTTTTTT...#....~~~~~~~~~~~~~~~....#.C..E..C.*E....###
z 24  ...hhhhhhhh...#.......................#......b.....###
z 25  ..............#.......................#.E..C....WW#
z 26  ..............#.......................#.....WWWW
z 27  ..............#.......................#..WWW
z 28  .BB.........p.#.....................####W
z 29  ..............#................##W#l
z 30  ..............#..........l##W#l
z 31  ###W#l##W#l#######W#l##W#
```
<!-- /DECK2F -->

### Deck 1: the hold and the foot of the Heart (floor 8)

<!-- DECK1 -->
```text
                                                               1         1         1
             5         6         7         8         9         0         1         2
      3456789012345678901234567890123456789012345678901234567890123456789012345678901234
z  3  ####l########l########l########l########l########l########l########l
z  4  .........................................................#.....###########
z  5  ....................b....................................#.....654321.....##l##
z  6  .......qqq...qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.....654321..........###
z  7  .......qqq...qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.....####..............#
z  8  .......qqq...qpq...qqq...qqq...qqq...qpq...qqq...qqq.....#....................p..#
z  9  .......qqq...qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.......................#
z 10  .........................................................#.......................#
z 11  ........q.....q.....q.....q.....q.....q.....q.....q......#.......................#
z 12  .................*.......................................#.......aaaaaaaaa.......#
z 13  .........................................................#.......aaaaaaaaa.......#
z 14  .........................................................#.......aaaaaaaaa.......#
z 15  .........................................................D.......aaaaaaaaa.....*.#
z 16  .......................................................*.D.......aaaaaaaaa.......#
z 17  .........................................................D.......aaaaaaaaa.....*.#
z 18  .........................................................#.......aaaaaaaaa.......#
z 19  .........................................................#.......aaaaaaaaa.......#
z 20  ...................................*.....................#.......aaaaaaaaa.......#
z 21  ..............q.....q.....q.....q.....q.....q.....q......#.......................#
z 22  .........................................................#.......................#
z 23  .............qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.......................#
z 24  .....*.......qqq...qqq...qpq...qqq...qqq...qqq...qpq.....#....................p..#
z 25  ..####.......qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.......................#
z 26  ..654321.....qqq...qqq...qqq...qqq...qqq...qqq...qqq.....#.....................###
z 27  ..654321....................................b............#................##l##
z 28  q.654321.................................................#..........######
z 29  ####l########l########l########l########l########l########l########l
```
<!-- /DECK1 -->

### 12.3 The cuts and the outside

From port, as one sees her from the pier and the island, sails furled. The signs are those of the cuts below; `f` is
white wool, `I` a pillar:

<!-- PORT -->
```text
                                                                                                          1         1         1         1         1         1
      0         1         2         3         4         5         6         7         8         9         0         1         2         3         4         5
      0123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789012345678901234567890123456789
y 74                                                                            *
y 73                                                                            I
y 72                                                                            I
y 71                                                                            I
y 70                                                                            I
y 69                                                                            I
y 68                                                                            I
y 67                                                                            I
y 66                                                                            I
y 65                                                                            I
y 64                                                                            =                 *
y 63                                                                            w                 I
y 62                                                                            I                 I
y 61                                                                            I                 I
y 60                                                                            I                 I
y 59                                                                            I                 I
y 58                                              *                             I                 I
y 57                                              I                             I                 I
y 56                                              I                             I                 =
y 55                                              I                             I                 w
y 54                                              I                             I                 I
y 53                                              I                             I                 I
y 52                                              I                             I                 I
y 51                                              I                             I                 I
y 50                                              =                             I                 I                *        *
y 49                                              w                             I                 I                ##########
y 48                                              I                             I                 I              ==============
y 47                                              I                             I                 I            ##################                         *
y 46                                              I                             I                 I          ======================                       =
y 45                                              I                             I                 I          I####I####I####I#####I                       w
y 44                                              I                             I                 I         LI####I#gg#I#gg#I#gg##I                       I
y 43                                              I                             I                 I         LI####I#gg#I#gg#I#gg##I                       I
y 42                                              I                             I                 I         LI####I#gg#I#gg#I#gg##I                       I
y 41                                              I                             I                 I         LI####I####I####I#####I                       I
y 40                                              I                             I                 I         LI####I####I####I#####I                       I
y 39                                              I                             I                 I         LI####I####I####I#####I                       I
y 38                                              I                             I                 I          ############################################ I
y 37                                              I                             I                 I          ######################ggggIgggggIgggggIggggI I
y 36                                              I                             I                 I          ######################ggggIgggggIgggggIggggI I
y 35                                              I                             I                 I          ######################ggggLgggggLgggggLggggI I
y 34                                              I                             I                 I          ######################ggggLgggggLgggggLggggI I
y 33                                              I                             I                 I          ######################ggggIgggggIgggggIggggI I
y 32                                              I                             I                 I       ===========================#################### I
y 31                                              I                             I                 I       ########I#######I#######I#######I#######I###### I
y 30                                              I                             I                 I       ######g#I###g###I#######I#######Ig###g##Ig##### I
y 29                                              I                             I                 I       ###L##g#IL##g###I####L##I##L###LIg#L#g#LIg#L### I
y 28                                              I                             I                 I       ######g#I###g###I#######I#######Ig###g##Ig##### I
y 27  #############################               I                             I                 I       ########I#######I#######I#######I#######I###### I
y 26  #############################               I                             I                 I       =============================================== I
y 25  #############################   I       I   I                             I                 I       ########I#######I#######I#######I#######I###### I          *
y 24  #####ggg#####ggg#############   *       *   I                             I                 I       ###gg###I#######I#######I#######I######gg#gg### I         ==
y 23  #####ggg#####ggg#############   I       I   I                             I               ############LggL##I####L##I##L####IL#####LI####L#gg#gg#L##############
y 22  #####ggg#####ggg#############   I    q  I   I  q                          I   #########################gg###I#######I#######I#######I######gg#gg################
y 21  ################################I###qq##I###################################################################I#######I#######I#######I#######I#######I###########
y 20  ================================================================================================================================================================
y 19    ######I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I#####ffffffIN
y 18    ######I#g####g####g##I####g##I#g#####I###g####g##I############I##g####g##I#g####g##I###g####g#####I###g####g##I#g####g####I#ggggggggggI#######I##gggffffffIf
y 17    ######I#g#L##g#L##g##I####g#LI#g#L###I###g#L##g##I############I##g#L##g#LI#g#L##g##I###g#L##g#L###I###g#L##g#LI#g#L##g#L##I#ggggggggggI#######I##gggffffffIf
y 16    ######I#g####g####g##I####g##I#g#####I###g####g##I############I##g####g##I#g####g##I###g####g#####I###g####g##I#g####g####I#ggggggggggI#######I##gggffffffIf
y 15    ######I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I#####fffff#If
y 14    ======I==============I=======I=======I===========I============I==========I=========I==============I===========I===========I===========I=======I=====ffff==I
y 13      ####I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I#####ff    I
y 12      ####I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I#####ff    I
y 11      ####I###g#####g####I####g##I###g###I#######g###I####g#######Ig########gI#######g#I######g#######Ig########g#I######g####I###########I#######I#######
y 10        ##I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I###
y  9        ##I##############I#######I#######I###########I############I##########I#########I##############I###########I###########I###########I#######I###
y  8        OOIOOOOOOOOOOOOOOIOOOOOOOIOOOOOOOIOOOOOOOOOOOIOOOOOOOOOOOOIOOOOOOOOOOIOOOOOOOOOIOOOOOOOOOOOOOOIOOOOOOOOOOOIOOOOOOOOOOOIOOOOOOOOOOOIOOOOOOOIOOO
y  7          #########################################################################################################################################
y  6           #####################################################################################################################################
y  5            #################################################################################################################################
y  4             #############################################################################################################################
y  3              #########################################################################################################################
y  2               #####################################################################################################################
y  1                OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO
y  0                 OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO
```
<!-- /PORT -->

From ahead:

<!-- BOW -->
```text
      0         1         2         3
      012345678901234567890123456789012
y 74                  *
y 73                  I
y 72                  I
y 71                  I
y 70                  I
y 69                  I
y 68                  I
y 67                  I
y 66                  I
y 65                  I
y 64      ============*============
y 63      wwwwwwwwwwwwIwwwwwwwwwwww
y 62                  I
y 61                  I
y 60                  I
y 59                  I
y 58                  I
y 57                  I
y 56        ==========I==========
y 55        wwwwwwwwwwIwwwwwwwwww
y 54                  I
y 53                  I
y 52                  I
y 51                  I
y 50          ========*========
y 49          wwwwww#####wwwwww
y 48              =========
y 47            #*#########*#
y 46      =========================
y 45      wwwwwwwILLLLLLLLLIwwwwwww
y 44          I##II#######II##I
y 43          I##II#######II##I
y 42          I##II#######II##I
y 41          I##II#######II##I
y 40          I##II#######II##I
y 39          I##II#######II##I
y 38  ###########I#########I###########
y 37  IgIIggggIggILgggggggLIggIggggIIgI
y 36  IgIIggggIggILgggggggLIggIggggIIgI
y 35  LgLLggggIggILgggggggLIggIggggLLgL
y 34  LgLLggggIggILgggggggLIggIggggLLgL
y 33  IgIIggggIggILgggggggLIggIggggIIgI
y 32  ##########=I=========I=##########
y 31  #I#########I#########I#########I#
y 30  #I###g#####I##ggggg##I#####g###I#
y 29  #IL##g#L###I##ggggg##I###L#g##LI#
y 28  #I###g#####I##ggggg##I#####g###I#
y 27  #I#########I#########I#########I#
y 26  ===========I=========I===========
y 25  #I#########I####*####I#########I#
y 24  #I#####gg##I#g##=##g#I##gg#####I#
y 23  #I#####ggL#############Lgg#####I#
y 22  #I#####gg###############gg#####I#
y 21  #I#############################I#
y 20  =================================
y 19  II#I##I##I#fff##N##fff#I##I##I#II
y 18  II#IggI##I#fff##f##fff#I##IggI#II
y 17  IILIggI##I#fff##f##fff#I##IggILII
y 16  II#IggI##I#fff##f##fff#I##IggI#II
y 15  II#I##I##I#fff##f##fff#I##I##I#II
y 14  II=I==I==I=fff==I==fff=I==I==I=II
y 13   II#I##I##I#ff##I##ff#I##I##I#II
y 12   II#I##I##I#ff##I##ff#I##I##I#II
y 11   II#I##I##I###########I##I##I#II
y 10    II#I##I##I#########I##I##I#II
y  9    II#I##I##I#########I##I##I#II
y  8    IIOIOOIOOIOOOOOOOOOIOOIOOIOII
y  7      #########################
y  6       #######################
y  5        #####################
y  4         ###################
y  3          #################
y  2           ###############
y  1            OOOOOOOOOOOOO
y  0             OOOOOOOOOOO
```
<!-- /BOW -->

Along the middle line (`z` 16), aft half and forward half. In the cuts `=`
is End Stone Brick or a lying pillar, `g` glass, `L` a lamp, `A` amethyst,
`v` violet glass, `F` the light in the Heart, `O` obsidian, `m` the loom,
`E` the great wings, `Y` the helm, `.` air inside. Blank is outside. The
hull under deck 1 is hollow and closed.

<!-- CUTA -->
```text
      0         1         2         3         4         5         6         7         8
      01234567890123456789012345678901234567890123456789012345678901234567890123456789012345
y 74                                                                            *
y 73                                                                            I
y 72                                                                            I
y 71                                                                            I
y 70                                                                            I
y 69                                                                            I
y 68                                                                            I
y 67                                                                            I
y 66                                                                            I
y 65                                                                            I
y 64                                                                            I
y 63                                                                            I
y 62                                                                            I
y 61                                                                            I
y 60                                                                            I
y 59                                                                            I
y 58                                              *                             I
y 57                                              I                             I
y 56                                              I                             I
y 55                                              I                             I
y 54                                              I                             I
y 53                                              I                             I
y 52                                              I                             I
y 51                                              I                             I
y 50                                              I                             I
y 49                                              I                             I
y 48                                              I                             I
y 47                                              I                             I
y 46                                              I                             I
y 45                                              I                             I
y 44                                              I                             I
y 43                                              I                             I
y 42                                              I                             I
y 41                                              I                             I
y 40                                              I                             I
y 39                                              I                             I
y 38                                              I                             I
y 37                                              I                             I
y 36                                              I                             I
y 35                                              I                             I
y 34                                              I                             I
y 33                                              I                             I
y 32                                              I                             I
y 31  .......................                     I                             I
y 30  .......................                     I                             I
y 29  .......................                     I                             I
y 28  .......................                     I                             I
y 27  #*....h...............#                     I                             I
y 26  #=====================#                     I                             I
y 25  #.....................#.....................I.............................I...........
y 24  g.....................#.....................I.............................I...........
y 23  g.....................#.....................I.............................I...........
y 22  g.....................X.....................I.............................I...........
y 21  #.Th......zzzzz.......X...aaaaa.............I...................r.........I.....aaaaaa
y 20  ======================#===============================/.........======================
y 19    #...#................#...............#...........#..#/............L......L......L...
y 18    I...#................#...............#...........#...#/.............................
y 17    I...#................#...............#...........#....#/............................
y 16    I...#................d...............d...........d....##/...........................
y 15    I...#.c..............d...............d...........d....###/~~~~.~~~~~~~~~~~~~~~~~~~~.
y 14    ====#================#===============#===========#============#====================#
y 13      #..................................#..............................................
y 12      #..................................#..............................................
y 11      ##.................................#..............................................
y 10        #................................#..............................................
y  9        #................................#..............................................
y  8        O#################################==============================================
y  7          #.............................................................................
y  6           #............................................................................
y  5            #...........................................................................
y  4             #..........................................................................
y  3              #.........................................................................
y  2               #........................................................................
y  1                O.......................................................................
y  0                 OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO
```
<!-- /CUTA -->

<!-- CUTF -->
```text
                    1         1         1         1         1         1
          9         0         1         2         3         4         5
      67890123456789012345678901234567890123456789012345678901234567890123456789
y 64        *
y 63        I
y 62        I
y 61        I
y 60        I
y 59        I
y 58        I
y 57        I
y 56        I
y 55        I
y 54        I
y 53        I
y 52        I
y 51        I
y 50        I                *        *
y 49        I                ##########
y 48        I              ==============
y 47        I            ##################
y 46        I          =####################=                       =
y 45        I          #....................#                       L
y 44        I          #....................#
y 43        I          #....................#
y 42        I          #E...................#
y 41        I          #....................#
y 40        I          #....................#
y 39        I          #....................#
y 38        I          #....................#####################L#
y 37        I          #LL........................................g
y 36        I          #Ln........................................g
y 35        I          #Ln........................................g
y 34        I          #Lm...................................Y....g
y 33        I          #Laaaa/~~~~~~~~~~~~~~.~~~~~~~~~~~~\aaaa....g
y 32        I       =###L===================#======================
y 31        I       #...LLLLLLLLLLLLLLLLLLLLLLLLLLLLLLL...........#
y 30        I       #............................#....L...........g
y 29        I       #............................#....L...........g
y 28        I       #............................d....L...........g
y 27        I       #..hT.r...................r..d....L...........#
y 26        I       =======...................===#====L============
y 25  ......I.......#.................................L...........#............*
y 24  ......I.......#.................................L...........#...........==
y 23  ......I.......H.................................L...........H.........==.#
y 22  ......I.......H.................................L...........H.......==...#
y 21  a.....I.......H..............................~~.L......~~~~~H.....==.....#
y 20  ==============#======KLKKKKKKKKKKKKLLLLLLLLNK===L...../=====#=============
y 19  ......L.......#..........LALLLLLLLLLLLLLLLLLLLLLL..../#...#..L..#....#IN
y 18  ..............#.........LAAAL.........#............./##...#.....g....#If
y 17  .......................LAAAAAL...................../###...#.....g....#If
y 16  .......................AAAAAAA..................../####...#.....g....#If
y 15  ~~~~~~~~~~~~~~.~~~~~r..vvvFvvv..r~~~~~.~~~~~~~~~~/#####...#p.h..#....#If
y 14  ==============#======..vvvFvvv..======#===================#=====#=====I
y 13  ..............#........vvvFvvv........#..........................#    I
y 12  ..............#........AAAAAAA........#..........................#    I
y 11  ........................AAAAA.........#.......................####
y 10  .......................OOOOOOO........#......................#
y  9  ............*.........aOOOOOOOa.......#......................#
y  8  ==============#=======================#######################O
y  7  ........................................................###
y  6  .....................................................###
y  5  ..................................................###
y  4  ...............................................###
y  3  ............................................###
y  2  .........................................###
y  1  ......................................OOO
y  0  OOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOOO
```
<!-- /CUTF -->

Across at x 112, through the Heart, the map and the wing room:

<!-- ACROSS112 -->
```text
      0         1         2         3
      012345678901234567890123456789012
y 46          =###############=
y 45          #...............#
y 44          #...............#
y 43          #...............#
y 42          #...............#
y 41          #...............#
y 40          #...............#
y 39          #=.............=#
y 38          #...............#
y 37          #...............#
y 36          #...............#
y 35          #w..............#
y 34          #B..............#
y 33          #w.....~~~.....p#
y 32   =#######=====L===L=====#######=
y 31   #..............L..............#
y 30   g.............................g
y 29   g.............................g
y 28   g.............................g
y 27   #rrrr.~..r...........r..~.rrrr#
y 26   ==========...........==========
y 25   #.............................#
y 24   #.............................#
y 23   #.............................#
y 22   #.............................#
y 21   #.~.........................~.#
y 20   =========KKkKKLKKKKKKK=========
y 19   I##...........LAL............#I
y 18   I##..........LAAAL...........#I
y 17   I##.........LAAAAAL..........#I
y 16   I##.........AAAAAAA..........#I
y 15   I##rrrr.~r..vvvFvvv..r~......#I
y 14   I=#=======..vvvFvvv..=========I
y 13    I##........vvvFvvv........##I
y 12    I##........AAAAAAA........##I
y 11    I##.........AAAAA.........##I
y 10     I#........OOOOOOO........#I
y  9     I#.......aOOOOOOOa.......#I
y  8     IO=======================OI
y  7       #.....................#
y  6        #...................#
y  5         #.................#
y  4          #...............#
y  3           #.............#
y  2            #...........#
y  1             O.........O
y  0              OOOOOOOOO
```
<!-- /ACROSS112 -->

Across at x 132, through the garden and the wings of the bridge:

<!-- ACROSS132 -->
```text
      0         1         2         3
      012345678901234567890123456789012
y 38  #################################
y 37  g..L.........................L..g
y 36  g...............................g
y 35  g...............................g
y 34  g...............................g
y 33  g..............~~~..............g
y 32  #gg===========L===L===========gg#
y 31       I......L...L...L......I
y 30       I.....................I
y 29       I.....................I
y 28       I.....................I
y 27       I.....................I
y 26       =======================
y 25       I.....................I
y 24       I.....................I
y 23       I.....................I
y 22       I.....................I
y 21       I..~*~~~~~~~~~~~~~*~..I
y 20       =======================
y 19        #.........L.........#
y 18        g..C.............C..g
y 17        g..C.............C..g
y 16        g..C.............C..g
y 15        #..C.....~~~.....C..#
y 14        ===k=============k===
y 13         #.................#
y 12         #.................#
y 11         #.................#
y 10          #...............#
y  9          #...............#
y  8          O###############O
y  7           #.............#
y  6            #...........#
y  5             #.........#
y  4              #.......#
y  3               #######
```
<!-- /ACROSS132 -->

The wall of the loom, cut at x 105. Port is on the left of the drawing, so
it is mirrored for one who faces the loom: the fruit at `z` 18 is on his
LEFT, the worn wings at `z` 14 on his right, as the owner asks. Both stand
right beside the pillars of the loom, so one look holds all three:

<!-- WINGROOM -->
```text
      0         1         2         3
      012345678901234567890123456789012
y 46          =###############=
y 45          #...............#
y 44          #...............#
y 43          #...............#
y 42          #...............#
y 41          #...............#
y 40          #...............#
y 39          #...............#
y 38          #......*.*......#
y 37          #......#L#......#
y 36          #......InI......#
y 35          #......InI......#
y 34          #.....cImIc.....#
y 33          #.aaaaaaaaaaaaa.#
y 32  =########===============########=
y 31  #...............L...............#
```
<!-- /WINGROOM -->

Parts that no plan shows; the program has their cells:

* **The way aboard.** A gap in the rail, `x` 33 to 39, as today, with a post
  3 high and an End Rod on it at each side (`x` 32 and 40). The pier has a
  pair of End Rods on low posts every 6 blocks: seven pairs that lead to
  the gap. The pier of today is 3 wide and has no rods; both are new.
* **The hull.** Ribs of Purpur Pillar one block proud at thirteen columns;
  a belt of obsidian at layer 8 and bands of End Stone Brick at 14, 20, 26
  and 32; portholes in layer 11 with a lamp behind each; at the stern a
  gallery of glass with eight lamps in it; the rail one block higher from
  `x` 78 and two from `x` 90. On the bow a bowsprit, and under it a
  figurehead with folded wings of white wool. The loft over the store has
  pillars, high windows and a stepped roof.
* **The arch on the bow** at `x` 148: two posts at `z` 11 and 21, a yard over
  them at layer 46, nine lamps under it and a sail at each end. From the
  loom, the helm and the front window the middle stays free.
* **The deck.** Three boats on chocks, two cargo hatches, coils of rope,
  low rails between the masts, and a row of lamps in the floor on each side.
* **The masts** at x 44, 74 and 92, tops at 58, 74 and 64, each with one
  yard. Asleep, a sail is a roll one cell thick under its yard (74 cells
  with those of the arch).
* **The Heart** in the well at x 107 to 117: a crystal 9 wide and 11 high
  on an obsidian foot, with a small light inside violet glass
  (`PearlescentFroglight` in `StainedGlass(Purple)`). It is the only lamp
  aboard that never went out.
* **The vein**, 70 lamps in one line: behind the loom down through the
  floor, along the ceiling of the chart hall over the map, down a pillar
  before the bow stair, along the ceiling of the garden, into the Heart.
* **Its second branch**, 97 lamps in 45 steps (`BRANCH`): from the dais of
  the loom in two lines beside the runner through the store and the bridge,
  round the helm, up two posts of the front window and along the ceiling
  over it. While she sleeps it is a pattern of violet stone in the floor.
* **The ceiling lamps** at the places of the table `CEIL`, one cell under
  the ceiling.
* **The sign**: a pair of wings in 42 lamps on the aft wall of the loft
  (x 102, layers 39 to 44). It faces the open deck and the island. Asleep
  it is a dark relief, seen from the pier and from the gate.

<!-- SIGN -->
```text
      .XX.......XX.
      XXXX.....XXXX
      XXXXX...XXXXX
      .XXXXX.XXXXX.
      ...XXX.XXX...
      .....X.X.....
```
<!-- /SIGN -->

A sail, set (main mast, seen from aft). The sails have the outline of
wings:

<!-- SAIL -->
```text
      0         1         2         3
      012345678901234567890123456789012
y 66                  I
y 65                  I
y 64      ============I============
y 63      wwwwwwwwwwwwIwwwwwwwwwwww
y 62      wwwwwwwwwwwwIwwwwwwwwwwww
y 61      wwwwwwwwwwwwIwwwwwwwwwwww
y 60      wwwwwwwwwwwwIwwwwwwwwwwww
y 59      wwwwwwwwwwwwIwwwwwwwwwwww
y 58      wwwwwwwwwwwwIwwwwwwwwwwww
y 57      wwwwwwwwwww I wwwwwwwwwww
y 56      wwwwwwwwwww I wwwwwwwwwww
y 55      wwwwwwwwwww I wwwwwwwwwww
y 54      wwwwwwwwww  I  wwwwwwwwww
y 53       wwwwwwwww  I  wwwwwwwww
y 52       wwwwwwww   I   wwwwwwww
y 51       wwwwwwww   I   wwwwwwww
y 50       wwwwwww    I    wwwwwww
y 49        wwwwww    I    wwwwww
y 48        wwwww     I     wwwww
y 47        wwww      I      wwww
y 46         ww       I       ww
y 45                  I
y 44                  I
y 43                  I
y 42                  I
y 41                  I
y 40                  I
```
<!-- /SAIL -->

Cloth is `Wool(LightGray)`, every fourth column from the mast
`Wool(Purple)`.

### 12.4 How a role becomes a state

All directions are those of the drawing, bow EAST. They are turned together with the cells by the quarter turns from
EAST to the heading; the axis of a lying pillar changes between x and z at an odd number of turns.

| role of the program | block and state |
|---|---|
| `purpur`, `bricks`, `obsidian`, `end_stone`, `black`, `gold`, `glass`, `crate`, `bale`, `shelf`, `smoker`, `dais` | as in 12.1; `obsidian` is `Obsidian`; a `shelf` of the galley and the mess (deck 2, `x` 26 to 36, 87, 88) is `Planks(Cherry)`, any other `Bookshelf`; smokers face NORTH |
| `beam_x`, `beam_z`, `pillar` | `Rock(PurpurPillar)`, `Axis` x, z, y |
| `lamp` | `ShipLamp`, `Lit` 0 |
| `amethyst`, `violet_glass`, `froglight` | `AmethystBlock`, `StainedGlass(Purple)`, `PearlescentFroglight` |
| `stair` | `RockStairs(PurpurBlock)`, half bottom. It rises EAST where the numbers of its flight grow toward the bow, else WEST. EAST: deck 2 `x` 135 to 140, deck 4 `x` 118 to 123. WEST: deck 1 `x` 50 to 45 and `x` 111 to 106, the hatch (deck 2 `x` 59 to 54), deck 3 `x` 28 to 23 and `x` 111 to 106 |
| `stair_w`, `stair_e` | the same block, rising WEST, EAST |
| `plank`, `feather` | `Planks(Cherry)`, `Wool(White)` |
| `chair` | the same block, its back away from the table beside it. Without a table: (6, 27, 13 to 19) back EAST; (84, 15, 7) NORTH; (97, 15, 13), (143, 33, 10), (143, 33, 22), (147, 15, 16) WEST. The one at the bench of the store, (119, 33, 22), NORTH |
| `table` | `RockSlab(PurpurBlock)`, top |
| `candle_on` | `Candle`, `Candles` 3, `Lit` 1 |
| `rail` | `RockWall(EndStoneBricks)`, `Up` 1; toward each side where the next cell of the same layer is a rail or a full block, that side is low (1) |
| `bars` | `IronBars`, joined to north and south |
| `door` | `WoodDoor(Cherry)`, shut, hinge left; those at (23, 15, 16), (39, 15, 16), (51, 15, 16) and (129, 27, 16) face EAST, (81, 15, 20) NORTH |
| `iron_door` | `IronDoor`, shut, facing EAST, hinge left. The two halves at `x` 22, the master's cabin (`CABIN_DOOR`) |
| `wing_gate` | `WingGate`, `Open` 0, `Lit` 0, along the axis across the ship. The number of a cell goes by the coordinates of the world (`haiku_core::gate_cells`), so it is worked out on each heading and not turned |
| `chest`, `barrel`, `lectern` | the two chests of the wing room face EAST; any other faces the first free cell of EAST, SOUTH, WEST, NORTH; barrels as their default |
| `loom`, `wing_mount` | facing EAST; the helm WEST, toward who steers |
| `end_rod`, `pot`, `brazier_on` | upright; `DecoratedPot`; `Brazier`, `Lit` 1 |
| `runner`, `rug`, `blanket`, `pillow` | `Carpet` in the ship's colour, `Carpet(LightBlue)`, `WoolSlab` in the ship's colour, `WoolSlab(White)`, both bottom |
| `sail` | `Wool(LightGray)`; every fourth column from the mast in the ship's colour |
| `chorus`, `chorus_flower` | `ChorusPlant`, `ChorusFlower`, their default states. They stand on End Stone only (`world/src/block_updates.rs:574`), so a tree lasts as long as no neighbour changes; no lamp and no sail touches one, and nothing is built aboard |

### 12.5 The check of the port

The table of the ship asleep, the gangway with it and the pier of the land left out (`z` of -6 and more), must hold exactly:

```text
air 80501  amethyst 130  bale 82  barrel 7  bars 2  beam_x 193  beam_z 85  black 245  blanket 35  brazier_on 2
bricks 11999  candle_on 19  chair 51  chest 7  chorus 24  chorus_flower 16  crate 389  dais 182  door 10
end_rod 77  end_stone 57  feather 78  froglight 3  glass 782  gold 2  helm 1  iron_door 2  lamp 550  lectern 1
loom 1  obsidian 1775  pillar 813  pillow 35  plank 9  pot 21  purpur 14132  rail 261  rug 29  runner 543
sail 74  shelf 243  smoker 9  stair 210  stair_e 5  stair_w 13  table 83  violet_glass 48  wing_gate 18
wing_mount 1
```

And FNV-1a (64 bit) over all 160 by 75 by 39 cells, `y` outermost, then `z` from -6 to 32, then `x`, one byte a cell, a blank
for a cell the plan does not write, else the letter of the role (the roles in the order of the list above: `A` to `Z`,
then `a` on), must be `b41ef6a4ab28c09c`. `port_hash()` of the program gives it. One wrong cell shows.

Order of the changes (`ShipPlan::changes`; `changes()` of the program gives the list): the vein (`CONDUIT`), 70 lamps, one a
tick from tick 40; its second branch (`BRANCH`), one row of 2 or 9 lamps a tick from 200; the lane of the map, 25 lamps, one
every 3 ticks from 320; the lamps at `x` 102 (the sign and two in the walls), four a tick from 410; every other lamp at tick
`200 + |x - 112|`; a sail cell `r` rows below its yard at `300 + 6 r`, for `r` of 1 and more; the 7
cells of the gate (`x` 33 to 39, `y` 21, `z` 0) become purpur at 520. Within a tick: gate, lamps, sails, then by cell. The two wing gates (`ShipPlan::WING_GATES`) are in no list:
they move by themselves (15).

---

## 13. The way through her

| steps | where | what he sees, and why he goes on |
|---|---|---|
| 0 | head of the pier | The hull fills everything from 40 degrees left to 70 degrees right. Lamps in pairs lead to a gap in the rail. Far right and high: dark windows, a light behind them |
| 44 | the gate | Behind him the island. Left, over the deck, two fires beside a hatch. Beyond them the wall of the castle with a dark pair of wings on it. Round him a deck that was left in the middle of work: boats, ropes, crates |
| 49 | open deck | Forward a gate of dark metal, three wide and three high, with a pair of folded wings on it and no handle; aft an iron door. Neither opens. A strip in the deck leads to the fires |
| 75 | the hatch | Seven wide, stairs down toward the bow. Down there it is light |
| 81 | stair hall | The first sight of the long hall: carpet, lamps in pairs, open doors on both sides. He now knows that people lived here |
| 86 to 107 | berths | Six cabins of two to look into |
| 107 to 123 | mess | Darker. Candles on two tables laid for 32 |
| 124 to 158 | the Heart | The passage opens into the dark. The runner parts round a well, and something large hangs in it with a glimmer inside. The hall goes down another deck. The lowest light of the ship before the best |
| 160 to 169 | garden | Violet trees, windows on both sides, the void behind them. The first moment of rest |
| 170 | bow stair | Six steps up, to the second gate, with two windows: the bow, the stars, no way out |
| 176 to 216 | chart hall | He must turn round to go on, and there it lies: a hall 11 high, walls of books, and the whole floor a map of the islands |
| 222 to 237 | gallery | The stair at the far end turns him back over the map. From above it can be read: a line leaves one island and ends at a golden point. The one door here is shut; two rods light the floor before the last stair |
| 258 | the bridge | Up the last stair, and there are the windows, 17 wide ahead and more to each side, and before them the dark, and in it a row of small lights that leads away from the bow |
| to 274 | the store | He looks round for what there is to do. Behind him the wall is open, and in a dark store, over crates and folded cloth, hangs a bright pair of wings, three times the size of life. Two lines of violet stone in the floor lead to it |

The runner lies from the hatch to the loom without a gap that matters, and
splits only where both ways meet again. Doorways on the way have no leaves
and are 3 to 7 wide; the doors aft of the stair hall and the one of the
sleepers' room are one wide and shut.

**The moment of the wings.** They are drawn on the wall about 9 cells above
the floor. From the bridge they are seen on the whole middle line, x 124 to
137 (checked), because the opening is 7 wide and 5 high. They hang there
as an ornament: they are not an item and have no use. The eye of a player
on the dais is about 7 blocks from the hook, and block reach is 4.5
(player/src/player.rs:86). He walks up to take them, cannot, looks down,
and stands before the loom. Left of it a chest, right of it a chest. One
who gets up to the lamp over the loom with a pearl can reach the hook. A
use of it gives a line and nothing else: "They are carved. They were never
meant to fly."

**The master's cabin is shut.** Its book tells what the loom does, where she
goes and that nobody arrives awake, so before the first voyage it would
tell the story before it happens. It has an iron door, the only one
aboard. That door opens when the ship lies at the quay (`ShipLook::Docked`)
and stays open. So he wakes, finds a bare stand, reads where the book is,
and finds the cabin open. Every other ship opens hers after a voyage of her
own.

### What the rooms say

| room | what stands there | what it says |
|---|---|---|
| master's cabin (deck 3, aft) | a wide bunk, a desk under the stern window with a candle, a shelf, a chest, a lectern beside the pillow with a book | he read in bed. This is the third book. Shut until she lies at the quay; through the panes beside the door one sees the bunk and the lectern |
| quarterdeck | a bench that looks back at the island | they liked to watch land go |
| stores | crates, a barrel, a stair down | the only way on foot into the hold from aft |
| galley | nine stoves in a row, two tables, a pot | they cooked for many |
| sail locker | bales of grey wool, a chest | wings and sails are of one cloth |
| cabin, first port | two bunks, a shelf, one candle still lit | two who shared a light |
| cabin, second port | bales between the bunks, a pot of dye | the wing maker took his work to bed |
| cabin, third port | a chair at a chest with paper and ink | one who wrote and had nobody to send it to |
| cabin, first starboard | a rug in the middle, a pot small enough for a child | there was a child aboard |
| cabin, second starboard | a shelf by the bunk, a chest of food | the cook hid food |
| cabin, third starboard | the only shut door. No bunks. A chair, a candle, a wall to look at | nobody would sleep here again |
| mess | 32 places, 31 chairs in line. One is missing from the row and stands by the door, turned to the way out | somebody got up in the middle of supper |
| the hold | eight rows of crates to port and seven to starboard, all alike, with pots between, and the last ones behind the stair | the baggage of all who crossed and never sent for it |
| foot of the Heart | a dais, two pots, two lamps | they brought it flowers |
| garden | chorus trees in beds, two barrels of fruit | the fruit for the loom grew aboard |
| bow post | one chair before three windows, a candle | somebody always looked ahead |
| chart hall | the map: five islands, one line, one golden point; a chest beside it, the first good one on the way | she has one course |
| store | crates, folded cloth, bales, spare yards, a bench | the wings were made here, and the sails mended |
| sleepers' room | 22 bunks in rows, all made, two candles at the far window | on this ship the passengers sleep. Nobody reads it so on the first visit |

---

## 14. What lies in the chests

Counts in brackets. The only whole wings aboard come out of the loom.

| `ShipStock` | plan cell | contents |
|---|---|---|
| `Fruit` | (105, 34, 18) | Chorus Fruit (64) in each of the 27 slots |
| `WornWings` | (105, 34, 14) | slots 11 to 15: Elytra with damage 431, 431, 428, 431, 420 |
| `Chart` | (104, 21, 9) | the picks of an End City chest without the Elytra |
| `Master` | (6, 21, 25) | Firework Rocket of duration 1 (16), Candle (4), Golden Carrot (3) |
| `SailLocker` | (8, 15, 16) | light grey Wool (16), String (12), Leather (6) |
| `Letters` | (84, 15, 9) | Paper (12), Feather (4), Ink Sac (3) |
| `Cook` | (77, 15, 23) | Cookie (8), Apple (5), Bread (3) |
| `GalleyBread`, `GalleyCarrot` | (25, 15, 28), (37, 15, 28) | Bread (12), Baked Potato (8); Golden Carrot (6) |
| `Stores` | (47, 15, 12) | End Rod (12), Candle (8) |
| `HoldPearls` | (63, 9, 5) | Ender Pearl (4), Gold Ingot (7) |
| `HoldDiamonds` | (87, 9, 27) | Diamond (3), Iron Ingot (11), Saddle (1) |
| `GardenFull`, `GardenHalf` | (131, 15, 8), (131, 15, 24) | Chorus Fruit (40); Chorus Fruit (23), Chorus Flower (3) |
| `ShipBook` | (8, 21, 7) | lectern: To Steer Her, may be taken |
| `HouseFood` | house (5, 1, 12) | Bread (16), Cooked Beef (12), Baked Potato (8), Golden Carrot (6), Apple (4) |
| `HouseGear` | house (13, 1, 8) | Iron Pickaxe, Iron Axe, Iron Shovel, Shield, Bow, Arrow (32), Firework Rocket of duration 1 (16), Ender Pearl (4) |
| `HousePoem`, `HouseBathBook`, `HouseBare` | house (14, 1, 12), (12, 1, 12), (10, 1, 12) | lecterns: Harbour Light, fixed; The Warm Water, fixed; nothing, not fixed |

Slots are filled from 0 on where none is named. An Elytra has 432 points; at 431 it is worn out and carries nobody
(`items/src/item_stack.rs:641`). A glide wears one point a second, so the pair at 428 flies for 3 seconds and the one at
420 for 11. They show their bars, they can be put on, and they let him down. No Phantom Membrane lies aboard, since an
anvil mends wings with it.

---

## 15. The awakening, by ticks

Tick 0 is the tick in which the loom takes the fruit of a sleeping ship at her pier. The player is free all the time: he
may stand in the loom's screen, run, or jump off. "Ship's voice": a sound that belongs to the whole ship is played at a
point 6 blocks from the player's eye toward the Heart (`ShipPlan::HEART`), so it is heard everywhere aboard and comes
from the right side. For one who is not aboard it is played at the Heart.

| tick | seen | heard |
|---|---|---|
| 0 | the loom takes the fruit, its top glows | `LoomTakes`, at the loom |
| 0 to 400, every 20 | the arrow fills | `Shuttle`, at the loom |
| 40 to 109 | the vein lights, one lamp a tick, down into the floor and away toward the Heart | `VeinClick` at each fourth lamp, running away |
| 110 to 180 | nothing | nothing but the shuttle. The call has gone out |
| 180, 220, 250, 275, 295, 310, 325, 340 | | `Heartbeat`, ship's voice. Slow, then faster |
| 200 to 212 | the store lights up round him: the lamps in its pillars, at the ceiling and in the dais | `LightReturns` at 200, ship's voice |
| 200 to 244 | the second branch: two lines of light run from the loom past his feet, through the opening, over the bridge, round the helm, up two posts of the front window and along the ceiling over it, a step a tick | `VeinClick` at each eighth step, running away from him |
| 201 to 312 | every other lamp in a wave from `x` 112 outward: the posts of the bridge at 217 to 229, the arch and the lamps in the bow deck from 235 to 240, the rows on the open deck from 214 back to 286, the stern gallery at 308 | |
| 216 to 240 | over both gates of the castle the light runs along the lines of the wings, from the heart on the seam outward, and up the frame | |
| 240 | the gates part, a wing to each side: the deck and the bow are free. They shut some 2 seconds later, and from now on open for him when he comes within 4 blocks, under way and at the quay (R632). A ship written before R632 has iron doors there until `ship rebuild`, and they stand open now | the stone and the bell of each gate, as from 6 blocks at the most; else `IronDoor` at both walls |
| 260 | | `Reveal`, ship's voice, 7 seconds |
| 300 to 402 | the sails fall, a row every 6 ticks, on all three masts and at both ends of the arch before the front window | `SailFalls` at each mast every 18 ticks, one mast after the other, and at the arch |
| 320 to 392 | in the floor map the line lights up, from the island to the golden point | `Chime` at 392 |
| 400 | the wings lie in the loom, new | `EquipWings`, at the loom |
| 410 to 420 | the sign of the wings lights on the loft | |
| 440 | | `Horn`, ship's voice, 7.5 seconds |
| 520 | the bulwark closes the gate, one block high; he can still jump it. A cell in which somebody stands closes when it is free | `MooringParts` four times, 5 ticks apart, at the gate |
| 540 | the stage becomes Sailing. The gangway lifts off the pier: she rises by 6 blocks and slides 9 away; from tick 100 of the journey on she goes ahead | `ShipLeaves`, ship's voice, 9.5 seconds; the hum begins |

A question (the light runs away), a silence, an answer (the heart, then the light). The wings are finished in the middle
of it, when he has forgotten them. 1,313 cells change, at most 76 in one tick, and the two gates. **He sees it where he stands**, by rays
through the plan to every changed cell: 116 of the changes from the loom, 140 from the middle of the store, 147 from the
helm, 98 from the front window (before the second branch, the lamps of the pillars and the arch it was 15 from
the loom and 13 from the helm). The mean block light on the floor goes from 1.3 to 12.3 in the store and from 7.0 to 11.3 on
the bridge. From the loom to the pier it is 159 steps, some 37 seconds: he cannot leave on foot once he has
understood. He can jump, and he may now have wings.

---

## 16. The journey

### 16.1 What the windows show

The bridge flies some 18 blocks above the deck's own island and passes the others at their height or a little above;
where one lies in the way she rises over it, and it goes by close under the glass floors. Between them stand the lamps of
the road, one every 48 blocks while she gathers speed, then one every 96: at full speed one every 3 seconds. They show the
speed and its growth better than any island. They are seen from the bridge while she still sleeps, a row of small lights
that leads away into the dark. And they say that somebody laid a road here. Measured by rays through the plan: from the
helm the view is free from 19 degrees up to 19 down ahead, and in 75 of 100 looks up to 50 degrees to each side; in the
wings of the bridge from 40 up to straight down, and aft, where the masts and the island left behind are seen.

The arch on the bow stands at the edges of that view: its posts some 30 degrees to each side of the helm, its sails beyond them,
its yard high above. What there is to do: take the wings, read the map, which is lit now and shows where this goes,
stand at the bow under the sails, watch the island sink away from the wings of the bridge, look down.

### 16.2 What is heard

The hum (`set_hum`): 0 at the pier; from the moment she leaves it grows with the speed `v` to `0.25 + 0.55 * v / 1.5`
aboard; outside it falls to 0 at 64 blocks from the hull. The wind: `0.5 * v / 1.5` on the open deck (sky light 15 at the
eye, or the plan's open layers), `0.2 * v / 1.5` inside; the louder of it and of the glide. A `Heartbeat` every 60 ticks
within 16 blocks of the Heart, at the Heart. The `Horn` once more at half way. All of it takes the share of `set_share`.

### 16.3 Falling asleep

It begins when a living player is aboard a ship that sails and her clock is at `min(ticks - 1100, 4540)` or later, with
`ticks` from `voyage_ticks` (6.3). 1,100 ticks before the end she still runs at full speed. In the last clear look the
harbour is some 760 blocks from the bridge, and at the black 490, which is the edge of the view at 32 chunks. So
nobody has seen the harbour come near, as the poem says. The shortest way (1,995 ticks) leaves him 45 seconds, the usual one
more than two minutes. The sleep has its own ticks, which stand still behind the loading screen (`curtain`):

| tick | |
|---|---|
| 0 | line in the chat: "Your eyes are heavy." |
| 0 to 60 | the picture darkens to 0.4, the sound sinks to 0.7 |
| 60 to 100 | it clears again to 0.1 |
| 100 to 160 | 0.7, sound 0.4 |
| 160 to 190 | 0.4 |
| 190 to 260 | 1.0, sound 0. At 200 `begin_save` |
| 260 | black. The menu closes; Ender Pearls in flight are taken away (`forget_pearls`), or one would fetch him back; the stage becomes Docked; `Arrival` with `Landing::House` at the bedside, `wait_at_focus` |
| to 320 at least | black and silent, until the chunks of the house are `Full` and on the list of 7.10. Then, in one tick: finished wings go from the loom into his bag, and if it is full they stay there, with the line "Your new wings lie in the loom. She is at the quay."; the food chest is filled again if it is empty; a save begins |
| then 0 to 100 | the picture opens. For the first 40 he lies in the bed (`wake_in`) and looks west into the room; then he stands beside it. `FireCrackle` at the fire, and again every 80 ticks while he is in the house |
| 100 | line in the chat: "You slept the whole way. Everyone does." |

He keeps his feet and his view until 260, so he can still walk to a window. Nothing about him changes: health, hunger,
effects, experience and items stay. No death, no respawn point.

**Nobody aboard arrives awake.** If he leaves her before 260, or dies, the picture clears within 20 ticks and the count
begins anew when he is aboard again. It needs 260 ticks whenever it begins, and `tick_ship` holds the clock one tick
short of the end as long as a living player is aboard (4.2). So he who comes back at the last moment, or loads a save
there, finds her lying still at the quay, grows tired, and wakes in the bed. If he is not aboard she docks at the end of the
clock, and lies at the quay all the same.

**The black can end otherwise.** A waiting `Landing::House` is dropped when he dies (`player_died`) and when the dimension
changes (`switch_dimension`), or the session would wait for ever for a bedside in another world, and save nothing.

### 16.4 The second journey, and what else he may meet

| he comes to | he finds |
|---|---|
| another ship, asleep | the same plan in another colour, her own full chests, and behind her own shut door her own copy of the third book |
| her loom | the same awakening. He knows the light now, and can watch it from the gallery run over the map |
| the journey | he wants to stay awake and cannot. That is how he learns the rule of point 11 |
| the house | the bed again, the food filled again if he had eaten it, the new ship at the quay. The third stand is still bare, and the second book tells him where to look: twelve steps from the door |
| the loom of the ship at the quay | he wants to sail at once, and she is the nearest. The loom makes wings. A heartbeat, and the line "She is home. She does not stir." He needs another ship |
| a ship, without the wish to sail | he walks through her and goes. Nothing wakes her but the loom |
| the ship he woke before, home again | asleep as at first, her doors open, the master's too, so the short way to the bridge is his. What he took is gone, what he left is there |
| her island while she is away | the pier, its rods, and nothing at the end of it, for as long as he stays near. When he comes back another day she lies there |

---

## 17. The harbour and the house

### 17.1 The harbour

A flat island of End Stone, 129 by 129, its top at layer 72, its middle at `Harbour::centre`. Under the cell at the
distance `e` from the edge it is `min(24, 3 + e / 2)` layers thick. The outermost ring, a paved square round the house (12
west to 14 east, 11 north to 13 south of the middle) and four paths three wide from it along the axes to the quays are
`Rock(EndStoneBricks)`; beside each path stand two End Rods on posts of purpur, 28 and 48 blocks from the middle. All else
is bare: that is the room for the City. Each of the four quays has a pier (`pier_cells(heading, quay(heading))`): a ship
that heads east lies along the south quay, west the north one, north the east one, south the west one. So the ship that
brought him lies there when he goes out, asleep, her gate open and her way lit, the door of the master's cabin open. No hostile creature may appear on
the island.

**Wards.** The house with its porch is warded as a box: plan cells (-1, -1, -1) to (19, 9, 17). The ground round it is
free: he may dig and build there, and stand a chest beside the door. Fire, lava, water, pistons and falling sand that he
brings there stop at the box (7.7), since the house is written once and never again. The piers are warded.

### 17.2 The house

Plan cell (0, 0, 0) is the middle of the island less 8 in `x` and 7 in `z`, in the top layer, so the door lies on the middle
line and opens on the south path. `y` 0 is the floor, he stands at `y` 1. It is never turned; north is up.

<!-- HOUSE -->
```text
      0123456789012345678
z  0  ###WWWWWWWW##WWWWW#
z  1  #BB..p....BB#....p#
z  2  #...........#.www.#
z  3  #...~~~~~...#.www.#
z  4  f...~~~~~...D.www.#
z  5  #.h.~~~~~...#.www.#
z  6  #.h.~~~~~...#.....#
z  7  #...........#######
z  8  #..h.h.......g...p#
z  9  #..TCT............#
z 10  #..h.h..........uUW
z 11  #................n#
z 12  #kKk.c....e.e.e..l#
z 13  ####WW##d##WW######
```
<!-- /HOUSE -->

| sign | block |
|---|---|
| `#` | `Planks(Spruce)`, corners `StrippedLog(DarkOak)`; walls 4 high |
| `W` | window: sill, 2 `Glass`, lintel |
| `.` | floor `Planks(Oak)` |
| `~` | `Carpet(Red)` before the fire |
| `f` | fireplace: lit `Brazier` in a niche of `Rock(Bricks)`, chimney above. Not a campfire: nothing here may hurt |
| `h` `T` `C` | chairs `WoodStairs(Spruce)`, table `WoodSlab(Spruce)` top, `Cake` on its middle |
| `e` | the three lecterns, the nearest to the bed first: the poem at `x` 14, the bath at 12, the bare one at 10 |
| `B` | `Bookshelf`, 2 high |
| `k` `K` | `Furnace`, `CraftingTable` |
| `c` `g` | food chest, gear chest |
| `u` `U` | `Bed(Red)`, foot and head |
| `n` `l` `p` | nightstand with `Lantern`, `Lantern` on a post, `DecoratedPot` |
| `D` `d` | open doorway to the bath, `WoodDoor(Spruce)` to the outside |
| `w` | `Water`, a source in the floor layer: a bath one deep, 3 by 4, tiled with `Rock(SmoothQuartz)` |

The roof is `Planks(DarkOak)` with stairs at the eaves, from layer 5 at the
walls to 8 at the ridge; over the bath (x 13 to 17, z 1 to 6) `Glass` at
layer 5, so that he bathes under the stars. Light: the fire 15, three
lanterns, and a lantern on a post at each corner of the porch.

The chests are at (5, 1, 12) for the food and (13, 1, 8) for the gear, the bed's foot at (16, 1, 10) and its head at
(17, 1, 10), the bedside at (16, 1, 9), the bath's water at `x` 14 to 16, `z` 2 to 5, `y` 0. The bed faces EAST, the stairs
of the chairs as in 12.4, the lecterns NORTH, the chests toward the room. Before the door lies a porch of End Stone
Bricks, 5 by 3 (`x` 6 to 10, `z` 14 to 16), with a lantern on a spruce fence at (6, 1, 16) and at (10, 1, 16). From the bed it is 3
steps to the gear, 4, 6 and 8 to the lecterns, 13 to the food, 12 to the bath and 12 to the door. The first look
from the bed falls on the laid table and the fire, and on the left on three stands, two with a book and one bare: checked by
rays, all three are seen from the pillow and from the bedside. The door to the bath is not; the second book names it.

After an hour of purple stone it is the first wood. Nothing in it can hurt: the fire is a brazier, not a campfire, and the
bed is an ordinary one that gives a line of text on warded ground (7.7). The rockets in the chest are the point of the
gear: he has wings now.

### 17.3 The bath and the bare stand

**The bath.** Feet in the water of the bath: `BathSplash`. After 20 ticks `BathLight`, and the picture turns white over 40
ticks (`veil`). Stepping out before the end stops it and clears the picture in 10 ticks. At the end `leave_end`: the trip
that the exit portal makes. It lands beside his bed or anchor, takes no charge, and without a point leads to the
world's spawn. If the point cannot be used he hears of it, as at a respawn (`game/src/session/respawn.rs:61`).

**The bare stand** takes only the third book. A use with the book in the hand lays it there for good: `BookPut`, and
`Chime` at the stand. It can be read there from then on, and taken again.

---

## 18. The books

Three text files, which a resource pack can replace:
`assets/haiku_craft/books/harbour_light.txt`, `warm_water.txt`,
`to_steer_her.txt`. First line the title (at most 15 characters, L5635),
then the pages, parted by a line `---`. A page holds at most 12 lines of
22 characters. Only `to_steer_her` is an item as well
(`ItemKind::ShipBook`, stack 1); the other two belong to their lecterns and
are read there. A use of the lectern or of the book in hand opens it. Page
sound `item.book.page_turn`.

### Harbour Light, on the first lectern

```book
Harbour Light
---
You came a long way
to lie down
in a small bed.
---
The dragon is quiet.
The stairs you cut
in the dark
are still there,
each one as wide
as your two feet.
---
Somebody counted
your torches.
There were more
than you think.
Each one said
to the dark:
I am coming back
this way.
---
You thought the end
would be a wall.
It was a pier
with a lamp on it,
and a ship
that had kept
a place for you.
---
You slept on the way.
Everyone does.
Nobody has seen
the harbour
come near.
We close our eyes
on the dark
and open them
on plain boards.
---
So this is not
the end.
It is the morning
after it.
There is bread.
The bath is warm.
Your boots stand
by the door
with the mud
of three worlds
on them.
---
Go when you like.
What you built
is standing.
What you lost
has stopped
being heavy.
And this door
has no lock
on either side.
---
Good morning.
```

### The Warm Water, on the second lectern

```book
The Warm Water
---
This is the house at
the end of the
crossing. It is yours.
Eat what is in the one
chest and take what is
in the other. Nobody
will come for it.
---
You did not die. You
fell asleep, as all do
who cross. Look into
your bag. Everything
is there.
---
When you want to go
home, go through the
door across from the
fire and step into the
water. Stand still
until it is bright.
---
It takes you to the
bed you last made your
own. If you have none,
it takes you to the
place where your world
began.
---
You lose nothing by
it. If you change your
mind, step out before
the light is full.
---
The house stays, and
the bed stays. Every
ship you wake knows
the way here, and
only here.
---
The third stand is
bare. The master never
brought his book
ashore. He read in
bed. Look where he
slept, aft on the open
deck. Here at the quay
his door is open.
```

### To Steer Her, on the lectern in the master's cabin

```book
To Steer Her
---
For whoever has her
after me. I write this
in my bunk, so forgive
the hand.
---
At a pier she is not
dead. She is asleep.
The loom and the heart
drink from one vein.
Whoever feeds the loom
wakes her. We never
learned to have the
one without the other.
At the harbour she
sleeps, whatever you
feed her.
---
Woken, she goes home.
She does not ask. She
takes the road that is
laid in the chart room
floor, and nobody
aboard is awake when
she arrives. I tried
cold water. I tried
songs.
---
To steer her, stand at
the wheel. It is on
the bridge, on the
step before the great
window.
---
Turn it, and she
swings her head by
quarters, never less:
north, east, south,
west. Push, and she
climbs. Pull, and she
settles. Let go, and
she takes the road
home again.
---
So it was. Now the
wheel is stiff. It
gives a hand's breadth
and comes back. She
has not forgotten how
to be steered. I think
she waits until there
is a city to steer to.
---
Until then leave the
wheel be, and look out
of the window. It is
the best place in the
world, and few have
stood there awake.
---
If you go home, take
this book along. There
are three stands in
the house, and it is a
pity about the third.
```

The Helm, on use: with the book in the bag "It gives a hand's breadth and
comes back. Not yet."; without it "The wheel does not know you."

The wings on the wall, on use: "They are carved. They were never meant to fly."

---

## 19. The program of the plan

It holds the plan (first half) and the checks (second half). Unit 1 ports the first half as it is, up to `# ---- the
checks`; the drawings of section 12 were drawn by it and lose against it where the two differ. To run it: cut the block
out of this file, `exec` it with python3 in a namespace of its own and call `check()`, `port_hash()` or `check_house()`
(this one last, since it empties the table of the ship). `outside()` draws her from port and from ahead.

What `check()` found: every room is reached from the pier by walking, without a jump, with 2 cells of head room, but
the master's cabin, which is reached once its door is open; asleep, the only way forward from the open deck is the hatch;
no fall of more than 3 blocks inside; light on the way 8.4 on the mean, under 4 only by the map, on the last stair and
before the wings, on purpose; every end of a flight keeps its space (`ends()`, 12.1); awake, both gates of the
castle lead somewhere; the wings are seen from the whole middle line of the bridge, `x` 124 to 137; the figures of section
15. `light()` counts lamps only: sky light in the End is 0.20 at most by 7.8 and does not reach the rooms.
`check_house()`: every place is reached from the bed, and the three stands are seen from the pillow.

<!-- PROGRAM -->
```python
import math, sys
from collections import deque
LEN, MID, PIER = 160, 16, 44
FL = {1: 8, 2: 14, 3: 20, 4: 26, 5: 32}

# ---- the form of the hull ------------------------------------------------
def hw(x):                       # half width of the main deck
  if x < 0 or x > 159: return -1
  if x < 14: return 9 + x // 2
  if x <= 104: return 16
  return round(16 * (1 - ((x - 104) / 57) ** 1.6))
def half(x, y):                  # half width of the hull at layer y
  if y == 20: return hw(x)
  if 14 <= y < 20: return hw(x) - 1 if 2 <= x <= 155 else -1
  if 11 <= y < 14: return hw(x) - 2 if 4 <= x <= 151 else -1
  if 8 <= y < 11: return hw(x) - 3 if 6 <= x <= 147 else -1
  k = 7 - y
  return hw(x) - 4 - k if 8 + k <= x <= 144 - 3 * k else -1
def top5(x):                     # half width of the bridge
  if 129 <= x <= 135: return 16
  return min(13, hw(x) + 2) if 124 <= x <= 146 else -1
def inside(h, x, z): return h(x) >= 0 and abs(z - MID) <= h(x)
def rim(h, x, z):
  return inside(h, x, z) and not all(inside(h, a, b) for a, b in
    ((x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)))
H1 = lambda x: half(x, 8)
H2 = lambda x: half(x, 14)
H4 = lambda x: hw(x) if 100 <= x <= 146 else -1
HS = lambda x: hw(x) if 0 <= x <= 22 else -1

# ---- the five plans ------------------------------------------------------
P = {d: [[' '] * LEN for _ in range(33)] for d in FL}
def put(d, x, z, c): P[d][z][x] = c
def box(d, x0, x1, z0, z1, c, both=False):
  for x in range(x0, x1 + 1):
    for z in range(z0, z1 + 1):
      put(d, x, z, c)
      if both: put(d, x, 32 - z, c)
def two(d, x, z, c): put(d, x, z, c); put(d, x, 32 - z, c)
def room(d, h, x0, x1, wall='#'):
  for x in range(x0, x1 + 1):
    for z in range(33):
      if inside(h, x, z): put(d, x, z, wall if rim(h, x, z) else '.')
def across(d, h, x, c='#'):
  for z in range(33):
    if inside(h, x, z): put(d, x, z, c)
def side(d, h, xs, c):           # both hull walls at the columns xs
  for x in xs:
    two(d, x, MID - h(x), c)
def flight(d, xs, z0, z1, both=False):   # xs: from step 1 to step 6
  for n, x in enumerate(xs, 1):
    if n >= 3:                    # side walls where a fall would hurt
      for z in (z0 - 1, z1 + 1):
        if P[d][z][x] in '.r': box(d, x, x, z, z, '#', both)
    box(d, x, x, z0, z1, str(n), both)
    box(d + 1, x, x, z0, z1, 'S' if n == 6 else 'o', both)

# deck 1, the hold and the foot of the Heart
room(1, H1, 39, 124); across(1, H1, 39); across(1, H1, 100)
across(1, H1, 124)
box(1, 100, 100, 15, 17, 'D')
for x in range(50, 98, 6):        # not where the stair to the stores ends
  box(1, x, x + 2, 6, 9, 'q', x > 50)
  put(1, x + 1, 11, 'q')
  if x > 50: put(1, x + 1, 21, 'q')
box(1, 40, 42, 25, 28, 'q'); put(1, 43, 28, 'q')      # but behind it
for x, z in ((57, 8), (81, 8), (69, 24), (93, 24)): put(1, x, z, 'p')
put(1, 63, 5, 'b'); put(1, 87, 27, 'b'); put(1, 98, 16, '*')
put(1, 60, 12, '*'); put(1, 78, 20, '*')
side(1, H1, range(47, 122, 9), 'l')
box(1, 108, 116, 12, 20, 'a')
two(1, 121, 8, 'p'); two(1, 122, 15, '*'); put(1, 48, 24, '*')

# deck 2, where they lived
room(2, H2, 6, 150)
for x in (6, 23, 39, 51, 64, 71, 78, 85, 100, 124, 144): across(2, H2, x)
for x in (23, 39, 51): put(2, x, 16, 'd')
# sail locker
for x in range(9, 21, 3):
  box(2, x, x + 1, 6, 8, 'w', True)
put(2, 8, 16, 'c'); two(2, 9, 13, 'p'); put(2, 8, 11, '*')
# galley
box(2, 26, 36, 3, 3, 'B'); box(2, 27, 35, 29, 29, 'v')
box(2, 28, 34, 10, 10, 'T'); put(2, 31, 10, 't')
box(2, 28, 34, 22, 22, 'T'); put(2, 30, 22, 't')
put(2, 25, 28, 'b'); put(2, 37, 28, 'b'); put(2, 37, 4, 'p')
# stores
for x in (41, 45, 49): box(2, x, x + 1, 5, 7, 'q')
put(2, 47, 12, 'b'); put(2, 46, 21, '*'); put(2, 41, 11, 'p'); put(2, 41, 21, 'p')
flight(1, range(50, 44, -1), 26, 28)
box(2, 45, 50, 25, 25, 'r'); box(2, 45, 50, 29, 29, 'r')
box(2, 45, 50, 30, 30, 'q')                          # no blind alley beside the rail
# stair hall and the hatch
box(2, 64, 64, 13, 19, 'O')
two(2, 55, 2, '*'); two(2, 57, 11, '*')
two(2, 53, 4, 'p'); box(2, 57, 59, 3, 3, 'q', True)
# berths
box(2, 65, 84, 12, 12, '#', True); box(2, 65, 84, 13, 19, '.')
box(2, 71, 71, 13, 19, '.'); box(2, 78, 78, 13, 19, '.')
box(2, 85, 85, 13, 19, 'O')
for x in (67, 74, 81): two(2, x, 12, 'D')
put(2, 81, 20, 'd')
for x in (65, 72, 79):
  two(2, x + 1, 3, 'U'); two(2, x + 1, 4, 'u')
  two(2, x + 4, 3, 'U'); two(2, x + 4, 4, 'u')
  two(2, x + 5, 9, 'T'); two(2, x, 9, 'B')
put(2, 70, 9, 't'); put(2, 65, 6, 'p')                # the two sisters
put(2, 77, 9, 'p'); box(2, 73, 75, 7, 8, 'w')         # the wing maker
put(2, 84, 9, 'c'); put(2, 84, 7, 'h')                # the letter writer
box(2, 66, 69, 24, 24, 'Z'); put(2, 70, 26, 'p')      # the child
put(2, 77, 23, 'c'); put(2, 72, 26, 'B')              # the cook
box(2, 79, 84, 27, 29, '.'); put(2, 82, 28, 't'); put(2, 82, 27, 'h')      # the empty room
put(2, 84, 23, '.'); put(2, 79, 23, '.')
for x in (66, 70, 73, 77, 80, 84): two(2, x, 13, '*')
# mess
box(2, 89, 96, 9, 10, 'T', True)
for x in range(89, 97): two(2, x, 8, 'h'); two(2, x, 11, 'h')
put(2, 96, 11, '.'); put(2, 97, 13, 'h')
for x in (90, 93, 96): put(2, x, 9, 't'); put(2, x - 1, 22, 't')
two(2, 87, 4, 'B'); two(2, 88, 4, 'B'); two(2, 98, 4, 'p')
box(2, 100, 100, 15, 17, 'D')
# the gallery of the Heart
box(2, 107, 117, 11, 21, 'o')
box(2, 106, 118, 10, 10, 'r', True); box(2, 106, 106, 10, 22, 'r')
box(2, 118, 118, 10, 22, 'r')
flight(1, range(111, 105, -1), 5, 6); put(1, 110, 4, '#')
box(2, 106, 111, 7, 7, 'r'); box(2, 106, 111, 4, 4, 'r')
box(2, 112, 112, 4, 7, 'r'); box(2, 111, 112, 3, 3, '#')   # no gap to the hull
two(2, 101, 13, '*'); two(2, 123, 13, '*')
box(2, 124, 124, 15, 17, 'D')
# the garden
for x in (126, 129, 132, 135):
  for z in (9, 12) if x < 130 else (9,):    # none before the stair
    box(2, x, x, z, z, 'C' if (x + z) % 2 else 'E', True)
two(2, 129, 7, 'C'); two(2, 126, 7, 'E'); two(2, 134, 9, '*')
two(2, 128, 14, '*'); put(2, 131, 8, 'b'); put(2, 131, 24, 'b')
side(2, H2, range(126, 136), 'W')
# the stair in the bow, which stands free, and the little post before it
two(2, 139, 12, '*')
box(2, 144, 144, 11, 12, 'D', True)
put(2, 147, 16, 'h'); put(2, 146, 14, 't'); put(2, 145, 16, 'p')
side(2, H2, (147, 148, 149), 'W'); box(2, 150, 150, 14, 18, 'W')
for x0, x1 in ((8, 21), (26, 37), (41, 50), (65, 84), (87, 98), (102, 122)):
  side(2, H2, range(x0 + 2, x1, 5), 'W')
  side(2, H2, range(x0 + 4, x1, 5), 'l')
# the runner
def run(d, x0, x1, z0, z1):
  for x in range(x0, x1 + 1):
    for z in range(z0, z1 + 1):
      if P[d][z][x] == '.': put(d, x, z, '~')
run(2, 60, 105, 15, 17); run(2, 105, 105, 9, 23); run(2, 105, 119, 9, 9)
run(2, 105, 119, 23, 23); run(2, 119, 119, 9, 23); run(2, 119, 134, 15, 17)

# deck 3, the open deck, the master's cabin and the chart hall
room(3, hw, 0, 160, 'R')
room(3, HS, 0, 22)
put(3, 22, 16, 'X')                                # opens at the quay only
for z in (12, 13, 19, 20): put(3, 22, z, 'W')
for z in (10, 11, 12, 15, 16, 17, 20, 21, 22): put(3, 0, z, 'W')
side(3, HS, (5, 6, 7, 13, 14, 15), 'W')
box(3, 2, 2, 14, 18, 'T'); put(3, 2, 17, 't'); put(3, 3, 16, 'h')
box(3, 6, 6, 7, 9, 'u'); box(3, 5, 5, 7, 9, 'U'); put(3, 8, 7, 'e')
box(3, 16, 20, 2, 2, 'B', True); put(3, 6, 25, 'c'); put(3, 8, 25, 'p')
box(3, 10, 14, 14, 18, 'Z')
flight(3, range(28, 22, -1), 1, 3, True)
box(3, 23, 28, 0, 0, '#', True)
box(3, 33, 39, 0, 0, '.'); put(3, 32, 0, 'I'); put(3, 40, 0, 'I')
flight(2, range(59, 53, -1), 13, 19)
for x in range(60, 64): box(3, x, x, 13, 19, 'o')
box(3, 55, 64, 12, 12, 'r', True); box(3, 64, 64, 12, 20, 'r')
two(3, 54, 12, 'f'); two(3, 40, 12, '*'); two(3, 48, 12, '*')
box(3, 34, 38, 1, 14, ':'); box(3, 34, 53, 14, 15, ':', True)
box(3, 45, 53, 16, 16, ':'); box(3, 34, 43, 16, 16, ':')
for x in (44, 74, 92): put(3, x, 16, 'M')
for x, z in ((47, 5), (48, 5), (47, 4), (94, 26), (95, 26), (95, 25),
             (36, 26), (37, 26), (37, 25)): put(3, x, z, 'q')
for x, z in ((42, 11), (76, 13), (90, 19), (96, 5), (97, 5), (26, 9),
             (26, 23)): put(3, x, z, 'w')         # ropes, coiled
for x0, z0 in ((71, 4), (71, 25), (43, 25)):       # three boats on their chocks
  box(3, x0 + 1, x0 + 7, z0, z0, 'J'); box(3, x0 + 1, x0 + 7, z0 + 3, z0 + 3, 'J')
  for x in (x0, x0 + 8): box(3, x, x, z0 + 1, z0 + 2, 'J')
  for x in (x0 + 2, x0 + 5): box(3, x, x, z0 + 1, z0 + 2, 'T')
box(3, 80, 86, 14, 18, 'a'); box(3, 26, 30, 14, 18, 'a')    # two cargo hatches
for x0, x1 in ((69, 76), (80, 87), (91, 97)): box(3, x0, x1, 10, 10, 'r', True)
room(3, H4, 100, 146)
box(3, 100, 100, 15, 17, 'H'); box(3, 146, 146, 15, 17, 'H')
for z in (5, 6, 7, 10, 11): two(3, 100, z, 'W')
two(3, 146, 13, 'W')
box(3, 107, 130, 10, 22, 'K')
ISLES = ((109, 20, 1), (113, 12, 1), (118, 19, 2), (123, 12, 2),
         (127, 20, 1))
for cx, cz, r in ISLES:
  for x in range(cx - r, cx + r + 1):
    for z in range(cz - r, cz + r + 1):
      if abs(x - cx) + abs(z - cz) <= r: put(3, x, z, 'k')
LANE = ([(108, z) for z in range(18, 14, -1)] +
        [(x, 15) for x in range(109, 122)] + [(121, 16)] +
        [(x, 16) for x in range(122, 129)])
for x, z in LANE: put(3, x, z, 'n')
put(3, 129, 16, 'N')
flight(3, range(111, 105, -1), 2, 4, True); two(3, 110, 1, '#')
for x in range(117, 131): two(3, x, MID - hw(x) + 1, 'B')
two(3, 134, 7, 'T'); two(3, 135, 7, 't'); two(3, 134, 8, 'h')
side(3, H4, (139, 140, 142, 143), 'W')
side(3, H4, (102, 105, 113, 119, 125, 131, 137, 145), 'l')
two(3, 109, 6, '*'); two(3, 138, 12, '*'); two(3, 145, 10, '*')
two(3, 132, 9, '*')
put(3, 104, 9, 'c'); side(3, H4, (103, 104), 'W')
flight(2, range(135, 141), 14, 18)
box(3, 134, 140, 13, 13, 'r', True); box(3, 134, 134, 13, 19, 'r')
for z in (11, 21): run(3, 133, 144, z, z)
run(3, 141, 145, 11, 21); run(3, 131, 132, 8, 24)
for z in (8, 24): run(3, 114, 131, z, z)
run(3, 113, 113, 3, 8); run(3, 113, 113, 24, 29); run(3, 112, 112, 3, 3)
run(3, 112, 112, 29, 29)

# deck 4, the quarterdeck, the gallery and the sleepers' room
room(4, HS, 0, 22, 'R'); box(4, 22, 22, 4, 28, 'R')
box(4, 22, 22, 1, 3, '.', True)
two(4, 1, 9, '*'); put(4, 1, 16, '*'); box(4, 6, 6, 13, 19, 'h')
flight(3, range(28, 22, -1), 1, 3, True)
room(4, H4, 100, 146)
box(4, 107, 125, 11, 21, 'o'); box(4, 106, 126, 10, 10, 'r', True)
box(4, 106, 106, 10, 22, 'r'); box(4, 126, 126, 10, 22, 'r')
flight(3, range(111, 105, -1), 2, 4, True)
box(4, 106, 112, 5, 5, 'r', True); box(4, 112, 112, 2, 5, 'r', True)
box(4, 106, 110, 1, 1, 'r', True)
across(4, H4, 129); put(4, 129, 16, 'd')
for x in range(131, 146, 2):
  two(4, x, 11, 'U'); two(4, x, 12, 'u')
  if hw(x) >= 10: two(4, x, 7, 'U'); two(4, x, 8, 'u')
side(4, H4, (106, 112, 133, 137, 141), 'W'); box(4, 146, 146, 14, 18, 'W')
side(4, H4, (103, 109, 121, 127, 131, 135, 139, 143), 'l')
box(4, 101, 101, 5, 13, 'B', True)
for x in range(118, 125):
  for z in range(MID - hw(x) + 1, 4): two(4, x, z, '#')
two(4, 106, 9, '*'); two(4, 113, 9, '*')
two(4, 113, 2, '*')                                 # the foot of the last stair
two(4, 145, 13, 't'); put(4, 104, 16, 'T'); put(4, 103, 16, 'h'); two(4, 104, 17, 't')
flight(4, range(118, 124), 4, 6, True)
run(4, 103, 106, 3, 3); run(4, 103, 106, 29, 29)
run(4, 103, 103, 3, 8); run(4, 103, 103, 24, 29)
run(4, 103, 116, 7, 7); run(4, 103, 116, 25, 25)
run(4, 116, 117, 5, 7); run(4, 116, 117, 25, 27)

# deck 5, the bridge and the wing room
for x in range(100, 147):
  for z in range(33):
    if inside(H4, x, z): put(5, x, z, 'Q')
room(5, top5, 124, 146, 'V')
for x in range(125, 147):
  for z in range(33):
    if P[5][z][x] == 'V' and (x in (129, 135, 141) or
       (x == 146 and z in (8, 12, 20, 24))): put(5, x, z, 'I')
for x in (129, 135): two(5, x, 1, 'V')
box(5, 130, 134, 1, 2, 'G', True)
box(5, 103, 124, 8, 24, '#'); box(5, 104, 123, 9, 23, '.')
box(5, 124, 124, 3, 29, '#'); box(5, 124, 124, 13, 19, 'O')
box(5, 117, 124, 3, 8, '#', True); box(5, 118, 123, 4, 6, '.', True)
flight(4, range(118, 124), 4, 6, True)
box(5, 124, 124, 4, 6, 'D', True)
box(5, 138, 141, 14, 18, 'a'); box(5, 137, 137, 14, 18, '\\'); box(5, 137, 138, 9, 9, 'T', True)
put(5, 137, 9, 't'); two(5, 137, 10, 'h')
two(5, 127, 10, 'B'); two(5, 127, 11, 'B')
two(5, 143, 10, 'h'); two(5, 129, 3, '*'); two(5, 141, 12, '*')
box(5, 104, 108, 10, 22, 'a'); box(5, 109, 109, 10, 22, '/')
for x in (104, 109, 113, 117, 121): two(5, x, 9, 'I')
for x in (110, 111, 112, 118, 119, 120): put(5, x, 9, 'F')   # port: folded cloth
for x in (114, 115, 116): put(5, x, 9, 'q'); put(5, x, 23, 'F')
put(5, 115, 10, 'q'); put(5, 122, 9, 'w'); put(5, 123, 9, 'w'); put(5, 123, 10, 'w')
for x in (110, 111, 122, 123): put(5, x, 23, 'q')            # starboard: crates
put(5, 112, 23, 'p'); box(5, 118, 120, 23, 23, 'T'); put(5, 119, 22, 'h')
run(5, 125, 126, 5, 5); run(5, 125, 126, 27, 27); run(5, 126, 127, 5, 27)
run(5, 110, 136, 15, 17)

# ---- from the plans to the blocks ----------------------------------------
B = {}
AIR = 'air'
def at(p): return B.get(p)
def setb(x, y, z, b): B[(x, y, z)] = b
for y in range(0, 21):
  for x in range(0, 161):
    h = half(x, y)
    for dz in range(-h, h + 1) if h >= 0 else ():
      z = MID + dz
      edge = any(abs(b - MID) > half(a, y) for a, b in
                 ((x - 1, z), (x + 1, z), (x, z - 1), (x, z + 1)))
      low = y == 0 or abs(dz) > half(x, y - 1)
      s = 'obsidian' if y <= 1 else 'purpur'
      if y == 14: s = 'bricks'
      if y == 20: s = 'beam_x'
      setb(x, y, z, s if edge or low or y in (8, 14, 20) else AIR)
SOLID1 = {'q': 'crate', 'w': 'bale', 'b': 'barrel', 'c': 'chest',
          'v': 'smoker', 'p': 'pot', 'e': 'lectern', 'h': 'chair',
          'f': 'brazier_on', '*': 'end_rod', 'Y': 'helm',
          'u': 'blanket', 'U': 'pillow', 'T': 'table', 't': 'table',
          'J': 'crate'}
def column(d, x, z, c):
  F = FL[d]
  if c in ' ': return
  for y in range(F + 1, F + 6): setb(x, y, z, AIR)
  floor = 'bricks'
  if c in '#IWVXHdDOl': floor = 'purpur'
  if c in 'RQ': floor = 'purpur'
  if c in 'CE': floor = 'end_stone'
  if c == 'K': floor = 'black'
  if c == 'k': floor = 'end_stone'
  if c == 'n': floor = 'lamp'
  if c == 'N': floor = 'gold'
  if c == 'G': floor = 'glass'
  if c in ':': floor = 'beam_x'
  if c not in 'oS': setb(x, F, z, floor)
  if c == 'o': setb(x, F, z, AIR)
  if c == 'Q':
    for y in range(F + 1, F + 6): B.pop((x, y, z), None)
  w = {'#': 'ppppp', 'l': 'ppLpp', 'I': 'iiiii', 'W': 'pgggp',
       'V': 'ggggg', 'D': '...pp', 'd': 'dDppp', 'X': 'xxppp', 'H': 'GGGpp',
       'r': 'r....', 'R': 'p....', 'B': 'sss..', '~': 'c....',
       'Z': 'z....', 'C': 'vvvy.', 'E': 'y....', 'a': 'O....', 'F': 'wmw..',
       'M': 'iiiii', '/': '/....', '\\': '\\....'}.get(c)
  N = {'p': 'purpur', 'L': 'lamp', 'i': 'pillar', 'g': 'glass',
       'd': 'door', 'D': 'door', 'x': 'iron_door', 'r': 'rail',
       's': 'shelf', 'c': 'runner', 'z': 'rug', 'v': 'chorus', 'w': 'bale',
       'm': 'plank', 'G': 'wing_gate',
       'y': 'chorus_flower', 'O': 'dais', '/': 'stair_w', '\\': 'stair_e'}
  if w:
    for i, k in enumerate(w):
      if k != '.': setb(x, F + 1 + i, z, N[k])
  if c in SOLID1: setb(x, F + 1, z, SOLID1[c])
  if c == 'q' and (x + z) % 3 == 0: setb(x, F + 2, z, 'crate')
  if c == 't': setb(x, F + 2, z, 'candle_on')
  if c in '123456':
    n = int(c)
    for y in range(F + 1, F + n): setb(x, y, z, 'purpur')
    setb(x, F + n, z, 'stair')
for d in FL:
  for z in range(33):
    for x in range(LEN): column(d, x, z, P[d][z][x])
for x, top in ((54, 19), (55, 18)):   # the hatch stair is open under its two upper
  for z in range(12, 21):             # steps, so 4 cells lie before the door to the stores
    for y in range(15, top): setb(x, y, z, AIR)
# the open sky over the decks, the roofs
for x in range(LEN):
  for z in range(33):
    c3, c4, c5 = P[3][z][x], P[4][z][x], P[5][z][x]
    if c5 not in ' Q':
      setb(x, 38, z, 'purpur')
      if 103 <= x <= 124 and 8 <= z <= 24:
        for y in range(38, 46):
          e = x in (103, 124) or z in (8, 24)
          setb(x, y, z, 'purpur' if e else AIR)
        setb(x, 46, z, 'purpur')
# the well of the Heart: open from the hold to the ceiling
CORE = []
def heart():
  for x in range(109, 116):
    for z in range(13, 20):
      for y in range(9, 20):
        r = abs(x - 112) + abs(z - 16)
        w = {9: 4, 10: 3, 11: 2, 12: 3, 13: 4, 14: 4, 15: 4, 16: 4, 17: 3,
             18: 2, 19: 1}[y]
        if r > w: continue
        b = 'obsidian' if y <= 10 else 'amethyst'
        if y >= 12 and r == w and (x + y + z) % 2 == 0: b = 'lamp'
        if y in (13, 14, 15) and r == 1: b = 'violet_glass'
        if y in (13, 14, 15) and r == 2: b = 'violet_glass'
        if y in (13, 14, 15) and r == 3 and (x == 112 or z == 16):
          b = 'violet_glass'
        if y in (13, 14, 15) and r == 4 and (x == 112 or z == 16):
          b = 'violet_glass'
        if r == 0 and y in (13, 14, 15): b = 'froglight'
        setb(x, y, z, b); CORE.append((x, y, z))
heart()
# the conduit from the loom to the Heart, in the order it lights
CONDUIT = ([(104, y, 16) for y in range(37, 31, -1)] +
  [(x, 31, 16) for x in range(104, 135)] +
  [(134, y, 16) for y in range(30, 18, -1)] +
  [(x, 19, 16) for x in range(133, 112, -1)])
for p in CONDUIT: setb(*p, 'lamp')
# the loom, its chests and the great wings
LOOM, FRUIT, WINGS, MOUNT = (105, 34, 16), (105, 34, 18), (105, 34, 14), \
  (104, 42, 16)
setb(141, 34, 16, 'helm'); setb(*LOOM, 'loom'); setb(*FRUIT, 'chest'); setb(*WINGS, 'chest')
setb(*MOUNT, 'wing_mount')
for z in (15, 17):
  for y in (34, 35, 36): setb(105, y, z, 'pillar')
  setb(105, 37, z, 'purpur'); setb(105, 38, z, 'end_rod')
setb(105, 37, 16, 'lamp'); setb(105, 36, 16, 'bars'); setb(105, 35, 16, 'bars')
for z in (11, 21): setb(104, 41, z, 'end_rod')
for z in (12, 20): setb(104, 34, z, 'end_rod')
for z in (9, 23):                 # spare yards on the walls, lamps in the pillars
  for x in range(110, 121): setb(x, 39, z, 'beam_x')
  for x in (109, 113, 117, 121): setb(x, 35, z, 'lamp')
# the second branch of the vein: along the runner to the front window
BRANCH = [[(x, 33, z) for z in (14, 18)] for x in (106, 107, 108)]
BRANCH += [[(x, 32, z) for z in (14, 18)] for x in range(110, 137)]
BRANCH += [[(x, 32, z) for z in (13, 19)] for x in range(137, 146)]
BRANCH += [[(146, y, z) for z in (12, 20)] for y in range(33, 38)]
BRANCH += [[(145, 38, z) for z in range(12, 21)]]
for row in BRANCH:
  for p in row: setb(*p, 'lamp')
for x in (129, 135, 141):         # and lamps in the posts of the bridge
  for z in range(33):
    for y in (34, 35):
      if at((x, y, z)) == 'pillar': setb(x, y, z, 'lamp')
SIGN = ['.XX.......XX.', 'XXXX.....XXXX', 'XXXXX...XXXXX',
        '.XXXXX.XXXXX.', '...XXX.XXX...', '.....X.X.....']
for i, row in enumerate(SIGN):
  for j, c in enumerate(row):
    if c == 'X': setb(102, 44 - i, 10 + j, 'lamp')
# masts, yards and sails: (x, top, yard, depths from the mast outward)
SAILS = ((44, 58, 50, (3, 5, 8, 10, 11, 12, 12, 10, 7)),
  (74, 74, 64, (3, 6, 9, 11, 13, 15, 16, 17, 18, 18, 17, 14, 10)),
  (92, 64, 56, (3, 6, 8, 10, 12, 13, 14, 14, 13, 11, 8)))
SAILCELLS = {}
for x, top, yard, deep in SAILS:
  for y in range(21, top): setb(x, y, 16, 'pillar')
  setb(x, top, 16, 'end_rod')
  n = len(deep) - 1
  for dz in range(-n, n + 1):
    if dz: setb(x, yard, 16 + dz, 'beam_z')
    for r in range(deep[abs(dz)]):
      if dz: SAILCELLS[(x, yard - 1 - r, 16 + dz)] = r
for z in (11, 21):                # the arch before the front window
  for y in range(21, 46): setb(148, y, z, 'pillar')
  setb(148, 47, z, 'end_rod')
for z in range(4, 29): setb(148, 46, z, 'beam_z')
for z in range(12, 21): setb(148, 45, z, 'lamp')
for dz, deep in zip(range(6, 13), (6, 9, 11, 12, 12, 10, 7)):
  for r in range(deep):
    for z in (16 - dz, 16 + dz): SAILCELLS[(148, 45 - r, z)] = r
for (x, y, z), r in SAILCELLS.items():
  if r == 0: setb(x, y, z, 'sail')
for x in range(147, 153): setb(x, 20, 14, 'lamp'); setb(x, 20, 18, 'lamp')
for x in range(26, 99, 6): setb(x, 20, 8, 'lamp'); setb(x, 20, 24, 'lamp')
# the ceiling lamps: (deck, layers above its floor, columns, rows of a side)
CEIL = ((1, 5, (50, 62, 74, 86, 104, 120), (8,)),
  (2, 5, (10, 18, 28, 35, 43, 49, 55, 88, 94, 103, 121, 127, 134), (10,)),
  (2, 5, (68, 75, 82), (7, 16)), (2, 5, (92, 147), (16,)),
  (3, 5, (6, 14), (11,)), (3, 5, (104, 116, 128, 140), (8,)),
  (3, 11, (110, 118, 126), (13,)), (4, 5, (132, 137, 142), (12,)), (4, 5, (117,), (5,)),
  (5, 5, (127, 133, 139, 144), (8, 11)), (5, 5, (132,), (3,)),
  (5, 13, (109, 115, 121), (12,)))
for d, up, xs, zs in CEIL:
  for x in xs:
    for z in zs:
      for w in {z, 32 - z}:
        if at((x, FL[d] + up, w)) == AIR: setb(x, FL[d] + up, w, 'lamp')
# the parapets of the stern stairs
for x in range(23, 29):
  for z in (0, 32, 4, 28):
    if at((x, 25, z)) == 'purpur':
      setb(x, 26, z, 'purpur'); setb(x, 27, z, 'purpur')
# the dress of the hull: ribs, bands, stern gallery, sheer, bowsprit, roof
def skin(x, y): return MID - half(x, y), MID + half(x, y)
def swap(p, old, new):
  if at(p) in old: setb(*p, new)
for x in (8, 23, 31, 39, 51, 64, 75, 85, 100, 112, 124, 136, 144):
  for y in range(8, 20):
    if half(x, y) >= 0:
      for z in (skin(x, y)[0] - 1, skin(x, y)[1] + 1): setb(x, y, z, 'pillar')
for x in range(LEN):
  for z in range(33):
    for h, y, b in ((lambda a: half(a, 8), 8, 'obsidian'), (lambda a: half(a, 14), 14, 'bricks'),
                    (hw, 20, 'bricks'), (H4, 26, 'bricks'), (H4, 32, 'bricks')):
      if rim(h, x, z): swap((x, y, z), ('purpur',), b)
    if rim(H4, x, z) and x in (108, 116, 124, 132, 140):
      for y in range(21, 32): swap((x, y, z), ('purpur',), 'pillar')
    if P[3][z][x] == 'R':          # the deck line rises to the bow
      for y in range(22, 22 + (x >= 78) + (x >= 90)): setb(x, y, z, 'purpur')
for z in range(8, 25):             # the stern gallery, and lamps behind it
  for y in range(15, 19): setb(2, y, z, 'pillar' if z % 4 == 0 else 'glass')
for z in (10, 14, 18, 22): setb(4, 16, z, 'lamp'); setb(4, 17, z, 'lamp')
for x in (12, 18, 28, 35, *range(47, 122, 9)):       # portholes with a lamp behind
  for z, s in ((skin(x, 11)[0], 1), (skin(x, 11)[1], -1)):
    setb(x, 11, z, 'glass'); setb(x, 11, z + s, 'lamp')
for x in range(103, 125):          # the loft: pillars, high windows, a stepped roof
  for z in range(8, 25):
    if z in (8, 24) and x in (103, 108, 113, 118, 124) or x in (103, 124) and z in (12, 20):
      for y in range(39, 46): swap((x, y, z), ('purpur',), 'pillar')
    elif z in (8, 24) and x % 5 in (0, 1) and 109 < x < 123:
      for y in (42, 43, 44): setb(x, y, z, 'glass')
    if x in (103, 124) or z in (8, 24): setb(x, 46, z, 'bricks')
for i, b in ((2, 'purpur'), (4, 'bricks'), (6, 'purpur')):
  for x in range(103 + i, 125 - i):
    for z in range(8 + i, 25 - i): setb(x, 46 + i // 2, z, b)
for x in (109, 118): setb(x, 50, 16, 'end_rod')
for k in range(8): setb(152 + k, 21 + k // 2, 16, 'beam_x')     # the bowsprit
setb(159, 25, 16, 'end_rod')
for y in range(12, 20): setb(156, y, 16, 'pillar')            # the figurehead
for y in range(15, 19): setb(157, y, 16, 'feather')
setb(157, 19, 16, 'gold')
for i, low in enumerate((16, 15, 14, 13, 12, 12)):            # and her folded wings
  for y in range(low, 20):
    for z in (skin(155 - i, y)[0] - 1, skin(155 - i, y)[1] + 1):
      if half(155 - i, y) >= 0: setb(155 - i, y, z, 'feather')
# the way aboard and the pier: rows -44 to -4 are land, -6 to -1 the gangway
for x in (32, 40):
  for y in range(21, 24): setb(x, y, 0, 'pillar')
  setb(x, 24, 0, 'end_rod')
for z in range(-PIER, 0):
  for x in range(33, 40):
    setb(x, 20, z, 'purpur' if x in (33, 39) else 'bricks')
    for y in (21, 22, 23): setb(x, y, z, AIR)
  if z % 6 == 0:
    for x in (33, 39): setb(x, 21, z, 'purpur'); setb(x, 22, z, 'end_rod')
CODES = {r: chr(65 + i) if i < 26 else chr(71 + i)
         for i, r in enumerate(sorted(set(B.values())))}
def port_hash():                 # FNV-1a over y, then z, then x
  h = 0xcbf29ce484222325
  for y in range(75):
    for z in range(-6, 33):        # from the end of the gangway to starboard
      for x in range(160):
        c = CODES[B[(x, y, z)]] if (x, y, z) in B else ' '
        h = ((h ^ ord(c)) * 0x100000001b3) & 0xffffffffffffffff
  return '%016x' % h
# ---- the checks ----------------------------------------------------------
FULL = set('purpur bricks obsidian beam_x beam_z pillar lamp black gold '
  'end_stone crate bale barrel smoker shelf dais amethyst violet_glass '
  'glass sail table helm loom chest lectern pot froglight bars feather plank'.split())
FREE = {None, AIR, 'runner', 'rug', 'candle_on', 'wing_mount', 'door'}
STEP = {'stair', 'stair_w', 'stair_e'}
def stands(x, y, z, open_doors=False):
  free = FREE | ({'iron_door', 'wing_gate'} if open_doors else set())
  under = at((x, y - 1, z))
  return (under in FULL or under in STEP) and at((x, y, z)) in free \
    and at((x, y + 1, z)) in free
def walk(start, open_doors=False):
  free = FREE | ({'iron_door', 'wing_gate'} if open_doors else set())
  seen, line, far = {start: None}, deque([start]), []
  while line:
    x, y, z = p = line.popleft()
    for a, b in ((x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)):
      if at((a, y, b)) in STEP and at((x, y + 2, z)) in free \
          and stands(a, y + 1, b, open_doors):
        q = (a, y + 1, b)
      elif at((a, y, b)) in free and at((a, y + 1, b)) in free:
        k = 0
        while k <= 60 and at((a, y - 1 - k, b)) in free: k += 1
        if k > 1: far.append((p, k)); continue
        q = (a, y - k, b)
        if not stands(*q, open_doors): continue
      else: continue
      if q not in seen: seen[q] = p; line.append(q)
  return seen, far
START = (36, 21, -PIER)
ROOMS = {'open deck': (36, 21, 5), 'quarterdeck': (12, 27, 16),
  "master's cabin": (18, 21, 16), 'stair hall': (63, 15, 16),
  'cabin P1': (67, 15, 7), 'cabin P2': (75, 15, 10),
  'cabin P3': (81, 15, 6), 'cabin S1': (67, 15, 22),
  'cabin S2': (74, 15, 22), 'cabin S3': (81, 15, 23),
  'mess': (92, 15, 16), 'gallery': (102, 15, 16),
  'foot of the Heart': (105, 9, 16), 'hold': (72, 9, 16),
  'stores': (47, 15, 16), 'galley': (31, 15, 16),
  'sail locker': (15, 15, 16), 'garden': (131, 15, 16),
  'bow post': (148, 15, 16), 'chart hall': (120, 21, 9),
  'aft gallery': (103, 27, 14), "sleepers' room": (140, 27, 16),
  'bridge': (128, 33, 16), 'helm': (140, 34, 16),
  'front window': (145, 33, 16), 'port wing': (132, 33, 1),
  'wing room': (115, 33, 16), 'loom': (106, 34, 16),
  'fruit chest': (106, 34, 20), 'wings chest': (106, 34, 12)}
# The rule of the ends of a flight (R630): so many free cells lie before its foot and behind its
# head in each row, so many in each row that one can walk along past the end, and so many on top
# of a single step before the thing that it leads to.
AHEAD, ACROSS, STAGE = 5, 3, 3
WALLS = set('purpur bricks obsidian pillar lamp glass'.split())
def flights():                   # (deck, column of step 1, way it rises, first row, last row)
  out = []
  for d in range(1, 5):
    for x in range(1, LEN - 1):
      zs = [z for z in range(33) if P[d][z][x] == '1']
      for z0 in [z for z in zs if z - 1 not in zs]:
        z1 = next(z for z in range(z0, 33) if z + 1 not in zs)
        out.append((d, x, 1 if P[d][z0][x + 1] == '2' else -1, z0, z1))
  return out
def run_free(x, y, z, k):        # the free cells from (x, z) on, 40 at most
  return next(n for n in range(41) if n == 40 or not stands(x + k * n, y, z, True))
def aside(x, y, z, k):           # the row z beside an end whose first cell is x
  lane = [(x + k * n, y, z) for n in range(2 * ACROSS)]
  free = [stands(*p, True) for p in lane]
  first = next((n for n in range(ACROSS) if free[n]), None)
  if any(at(p) not in WALLS | {None} for p in lane[:ACROSS if first is None else first]):
    return 'something stands there'
  if first is None: return 'wall'
  return 'open' if all(free[first:first + ACROSS]) else 'narrow'
def ends():                      # each end of each flight: its name, the free cells before it by
  out = []                       # row, and what is wrong with it
  for d, x, k, z0, z1 in flights():
    rows, F = range(z0, z1 + 1), FL[d]
    for name, a, y, e in (('foot', x - k, F + 1, -k), ('head', x + 6 * k, F + 7, k)):
      cells = [run_free(a, y, z, e) for z in rows]
      wrong = [f'row {z}: {n} ahead' for z, n in zip(rows, cells) if n < AHEAD]
      for s, z in ((-1, z0 - 1), (1, z1 + 1)):
        for m in range(ACROSS):
          what = aside(a, y, z + s * m, e)
          if what == 'wall': break
          if what != 'open': wrong.append(f'row {z + s * m}: {what}')
      if name == 'foot' and sum(min(n, 12) for n in cells) <= sum(
          min(run_free(x + 6 * k, y, z, k), 12) for z in rows):
        wrong.append('it looks away from the room')
      out.append((f'deck {d}, step 1 at x {x}, rows {z0} to {z1}, {name}', cells, wrong))
    low = [(n, z) for n in range(6) for z in rows for m in range(2, 6)
           if at((x + n * k, F + n + m, z)) not in FREE]
    if low: out.append((f'deck {d}, step 1 at x {x}', low, ['no room over the steps']))
    last = x + 5 * k             # the ways along the rail round the opening above it
    tight = [(a + p, b + q) for a in range(min(x, last) - AHEAD, max(x, last) + AHEAD + 1)
             for b in range(z0 - 1, z1 + 2) if at((a, F + 7, b)) == 'rail'
             for p, q in ((1, 0), (-1, 0), (0, 1), (0, -1))
             if stands(a + p, F + 7, b + q, True) and not stands(a + 2 * p, F + 7, b + 2 * q, True)]
    if tight: out.append((f'deck {d + 1}, over step 1 at x {x}', tight, ['one cell wide beside a rail']))
  rows = range(11, 22)           # behind the hatch stair, before the door to the stores
  cells = [run_free(52, FL[2] + 1, z, 1) for z in rows]
  out.append(('deck 2, behind the step at x 54', cells,
              [f'row {z}: {n}' for z, n in zip(rows, cells) if n < ACROSS + 1]))
  for d in FL:                   # the single steps
    for x in range(1, LEN - 1):
      zs = [z for z in range(33) if P[d][z][x] in '/\\' ]
      if not zs: continue
      k = 1 if P[d][zs[0]][x] == '\\' else -1
      for name, a, y, e, need in (('foot', x - k, FL[d] + 1, -k, AHEAD),
                                  ('head', x + k, FL[d] + 2, k, STAGE)):
        cells = [run_free(a, y, z, e) for z in zs]
        out.append((f'deck {d}, the step at x {x}, {name}', cells,
                    [f'row {z}: {n}' for z, n in zip(zs, cells) if n < need]))
  return out
def path(seen, goal):
  out = []
  while goal is not None: out.append(goal); goal = seen[goal]
  return out[::-1]
def light(awake):
  lamp = {'end_rod': 14, 'brazier_on': 15, 'candle_on': 9, 'froglight': 15}
  if awake: lamp['lamp'] = 15
  got, line = {}, deque()
  for p, b in B.items():
    if b in lamp: got[p] = lamp[b]
  byl = {n: [p for p in got if got[p] == n] for n in range(16)}
  for n in range(15, 1, -1):
    for x, y, z in byl[n]:
      if got[(x, y, z)] != n: continue
      for q in ((x + 1, y, z), (x - 1, y, z), (x, y + 1, z), (x, y - 1, z),
                (x, y, z + 1), (x, y, z - 1)):
        b = at(q)
        if q not in B or (b in FULL and b not in ('glass', 'violet_glass',
            'bars', 'table', 'helm', 'lectern', 'pot', 'chest')): continue
        if got.get(q, 0) < n - 1: got[q] = n - 1; byl[n - 1].append(q)
  return got
def look(eye, yaw, pitch):       # yaw 0 is the bow, positive to starboard
  dx = math.cos(math.radians(yaw)) * math.cos(math.radians(pitch))
  dz = math.sin(math.radians(yaw)) * math.cos(math.radians(pitch))
  dy = math.sin(math.radians(pitch))
  t = 0.0
  while t < 190:
    t += 0.1
    p = (math.floor(eye[0] + dx * t), math.floor(eye[1] + dy * t),
         math.floor(eye[2] + dz * t))
    if at(p) not in (None, AIR, 'glass', 'wing_mount', 'runner'):
      return p
  return None
def share(eye, yaws, pitches):
  n = [look(eye, a, b) is None for a in yaws for b in pitches]
  return round(100 * sum(n) / len(n))
def changes():                   # (tick, kind, cell) of the awakening, in order
  out = [(40 + i, 'lamp', p) for i, p in enumerate(CONDUIT)]
  branch = [(200 + i, 'lamp', p) for i, row in enumerate(BRANCH) for p in row]
  lane = [(320 + 3 * i, 'lamp', (x, 20, z)) for i, (x, z) in enumerate(LANE)]
  done = {p for _, _, p in out + branch + lane}
  rest = sorted(p for p, b in B.items() if b == 'lamp' and p not in done)
  sign = [p for p in rest if p[0] == 102]
  out += branch + lane + [(410 + i // 4, 'lamp', p) for i, p in enumerate(sign)]
  out += [(200 + abs(p[0] - 112), 'lamp', p) for p in rest if p[0] != 102]
  out += [(300 + 6 * r, 'sail', p) for p, r in SAILCELLS.items() if r]
  out += [(520, 'gate', (x, 21, 0)) for x in range(33, 40)]
  return sorted(out)
def sees(eye, goal, last=None):  # last: the cell that the ray may end in
  n = 6 + int(4 * max(abs(a - b) for a, b in zip(eye, goal)))
  last = last or tuple(math.floor(v) for v in goal)
  for i in range(1, n + 1):
    p = tuple(math.floor(a + (b - a) * i / n) for a, b in zip(eye, goal))
    if p == last: return True
    if at(p) not in (None, AIR, 'glass', 'wing_mount', 'runner', 'rug', 'bed'): return False
  return True
def in_sight(eye):               # how many of the changes are seen from `eye`
  n = 0
  for _, _, (x, y, z) in changes():
    faces = [(x + .5 + .51 * a, y + .5 + .51 * b, z + .5 + .51 * c) for a, b, c in
             ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))
             if (eye[0] - x - .5) * a + (eye[1] - y - .5) * b + (eye[2] - z - .5) * c > .5]
    n += any(sees(eye, f, (x, y, z)) for f in faces)
  return n
# ---- the house -----------------------------------------------------------
HOUSE = ['###WWWWWWWW##WWWWW#',
         '#BB..p....BB#....p#',
         '#...........#.www.#',
         '#...~~~~~...#.www.#',
         'f...~~~~~...D.www.#',
         '#.h.~~~~~...#.www.#',
         '#.h.~~~~~...#.....#',
         '#...........#######',
         '#..h.h.......g...p#',
         '#..TCT............#',
         '#..h.h..........uUW',
         '#................n#',
         '#kKk.c....e.e.e..l#',
         '####WW##d##WW######']
def house():
  B.clear()
  for z, row in enumerate(HOUSE):
    assert len(row) == 19, row
    for x, c in enumerate(row):
      bath = 13 <= x <= 17 and 1 <= z <= 6
      top = 5 if bath else 5 + min(z, 13 - z) // 2
      setb(x, 0, z, 'tiles' if bath or c == '#' else 'boards')
      setb(x, -1, z, 'tiles')
      for y in range(1, top): setb(x, y, z, AIR)
      setb(x, top, z, 'glass' if bath else 'roof')
      w = {'#': 'pppp', 'f': 'bnpp', 'W': 'pggp', 'D': '..pp', 'd': 'dDpp',
           'B': 'ss', 'h': 'h', 'T': 't', 'C': 't', 'e': 'e', 'k': 'k',
           'K': 'k', 'c': 'c', 'g': 'c', 'u': 'u', 'U': 'u', 'n': 'tl',
           'l': 's', 'p': 'o', '~': 'r'}.get(c, '')
      N = {'p': 'wall', 'b': 'fire', 'n': 'wall', 'g': 'glass', 'd': 'door',
           'D': 'door', 's': 'shelf', 'h': 'chair', 't': 'table',
           'e': 'lectern', 'k': 'stove', 'c': 'chest', 'u': 'bed',
           'l': 'lantern', 'o': 'pot', 'r': 'rug'}
      for i, k in enumerate(w):
        if k != '.': setb(x, 1 + i, z, N[k])
      if c in '#WfD' or c == 'd':
        for y in range(5, top): setb(x, y, z, 'wall')
      if c == 'w': setb(x, 0, z, 'water')
def check_house():
  house()
  FULL.update({'tiles', 'boards', 'wall', 'fire', 'stove', 'bed', 'lantern',
               'roof', 'tiles'})
  FREE.add('water')
  seen, _ = walk((16, 1, 9))
  for name, p in {'poem': (14, 1, 11), 'bath book': (12, 1, 11),
      'empty lectern': (10, 1, 11), 'food': (5, 1, 11), 'gear': (13, 1, 9),
      'fire': (1, 1, 4), 'rim of the bath': (13, 1, 4),
      'in the bath': (15, 0, 3), 'outside': (8, 1, 14)}.items():
    if name == 'outside': p = (8, 1, 13)
    print(f'  {name:16}', f'{len(path(seen, p)) - 1} steps from the bed'
          if p in seen else 'NOT REACHED')
  for name, eye in (('pillow', (17.5, 1.9, 10.5)), ('bedside', (16.5, 2.62, 9.5))):
    for x in (14, 12, 10):        # the stands; at (12, 4) the door to the bath
      seen_of = sum(sees(eye, (x + a, 1 + b, 12 + c), (x, 1, 12)) for a in (.1, .5, .9)
                    for b in (.1, .5, .9) for c in (.02, .5))
      print(f'  from the {name}: stand at x {x}: {seen_of} of 18 points seen')
    print(f'  from the {name}: door to the bath', sees(eye, (12.02, 2.0, 4.5), (12, 2, 4)))
# ---- the drawings --------------------------------------------------------
CUT = {'purpur': '#', 'bricks': '=', 'beam_x': '=', 'beam_z': '=',
  'pillar': 'I', 'glass': 'g', 'lamp': 'L', 'dais': 'a', 'stair': '/',
  'stair_w': '/', 'stair_e': '\\', 'rail': 'r', 'shelf': 'B',
  'end_rod': '*', 'obsidian': 'O', 'amethyst': 'A', 'violet_glass': 'v',
  'froglight': 'F', 'sail': 'w', 'crate': 'q', 'black': 'K', 'table': 'T',
  'chair': 'h', 'iron_door': 'X', 'wing_gate': 'H', 'door': 'd', 'chest': 'c', 'loom': 'm',
  'helm': 'Y', 'wing_mount': 'E', 'bars': 'n', 'gold': 'N', 'bale': 'w',
  'end_stone': 'k', 'lectern': 'e', 'pot': 'p', 'barrel': 'b',
  'candle_on': 't', 'runner': '~', 'rug': 'z', 'chorus': 'C',
  'chorus_flower': 'C', 'brazier_on': 'f', 'blanket': 'u', 'pillow': 'U',
  'smoker': 'v', 'feather': 'f', 'plank': 'B', AIR: '.', None: ' '}
def ruler(x0, x1):
  tens = ''.join(str(x // 10 % 10) if x % 10 == 0 else ' '
                 for x in range(x0, x1 + 1))
  ones = ''.join(str(x % 10) for x in range(x0, x1 + 1))
  return ['      ' + ''.join(str(x // 100) if x % 10 == 0 and x > 99 else ' '
          for x in range(x0, x1 + 1)), '      ' + tens, '      ' + ones]
def trim(rows): return [r.rstrip() for r in rows if r.strip()]
def plan(d, x0, x1):
  out = trim(ruler(x0, x1))
  for z in range(33):
    row = ''.join(P[d][z][x0:x1 + 1]).rstrip()
    if row: out.append(f'z {z:2}  ' + row)
  return out
def cut_long(x0, x1):
  out = trim(ruler(x0, x1))
  for y in range(74, -1, -1):
    row = ''.join(CUT[at((x, y, 16))] for x in range(x0, x1 + 1)).rstrip()
    if row: out.append(f'y {y:2}  ' + row)
  return out
def cut_across(x, y0, y1, extra=None):
  out = trim(['      ' + ''.join(str(z // 10) if z % 10 == 0 else ' '
         for z in range(33)), '      ' + ''.join(str(z % 10)
         for z in range(33))])
  for y in range(y1, y0 - 1, -1):
    row = ''.join('w' if extra and (x, y, z) in extra else
                  CUT[at((x, y, z))] for z in range(33)).rstrip()
    if row: out.append(f'y {y:2}  ' + row)
  return out
def seen_from(cells):            # the first block along each line of sight
  return ''.join(next((CUT[at(p)] for p in line if at(p) not in (None, AIR)), ' ')
                 for line in cells).rstrip()
def outside():                   # the ship asleep from port, and from ahead
  port = trim(ruler(0, 159)) + [f'y {y:2}  ' + seen_from([(x, y, z) for z in range(33)]
          for x in range(160)) for y in range(74, -1, -1)]
  bow = trim(['      ' + ''.join(str(z // 10) if z % 10 == 0 else ' ' for z in range(33)),
              '      ' + ''.join(str(z % 10) for z in range(33))])
  return port, bow + [f'y {y:2}  ' + seen_from([(x, y, z) for x in range(159, -1, -1)]
          for z in range(33)) for y in range(74, -1, -1)]
def drawings():
  D = {}
  for d, (x0, x1) in {1: (43, 124), 2: (2, 150), 3: (0, 159), 4: (0, 146),
                      5: (100, 146)}.items():
    if d in (1, 5): D[f'DECK{d}'] = plan(d, x0, x1)
    elif d == 4: D['DECK4A'] = plan(4, 0, 28); D['DECK4F'] = plan(4, 100, 146)
    else: D[f'DECK{d}A'] = plan(d, x0, 85); D[f'DECK{d}F'] = plan(d, 86, x1)
  D['CUTA'] = cut_long(0, 85); D['CUTF'] = cut_long(86, 159)
  D['ACROSS112'] = cut_across(112, 0, 46); D['ACROSS132'] = cut_across(132, 0, 38)
  D['WINGROOM'] = cut_across(105, 31, 46)
  D['SAIL'] = cut_across(74, 40, 66, SAILCELLS)
  D['SIGN'] = ['      ' + r for r in SIGN]; D['PORT'], D['BOW'] = outside()
  D['HOUSE'] = ['      0123456789012345678'] + [f'z {z:2}  ' + r
                for z, r in enumerate(HOUSE)]
  return D
def check():
  for name, cells, wrong in ends():
    print(f'  {name}: free {min(cells)} to {max(cells)}', wrong or 'as the rule asks')
  seen, far = walk(START)
  for name, p in ROOMS.items():
    print(f'  {name:20}', 'reached, %d steps' % (len(path(seen, p)) - 1)
          if p in seen else 'NOT REACHED')
  way = path(seen, ROOMS['bridge'])
  print('the way to the bridge:', len(way) - 1, 'steps; to the loom:',
        len(path(seen, ROOMS['loom'])) - 1)
  inner = [f for f in far if not (f[0][1] == 21 and (f[0][2] in (0, 32)
           or f[0][2] < 0))]
  print('edges with a fall of more than 1 inside:', len(inner), inner[:12])
  print('asleep, the only way forward is through the hatch:',
        any(p[1] == 15 for p in path(seen, (101, 21, 16))))
  aw, _ = walk(START, True)
  print("the master's cabin with its door open:", ROOMS["master's cabin"] in aw)
  print('awake: loom to pier', len(path(walk(ROOMS['loom'], True)[0],
        (36, 21, -1))) - 1, 'steps; foredeck reached',
        (150, 21, 16) in aw)
  low, high = light(False), light(True)
  dark = [low.get(p, 0) for p in way if p[1] != 21 or p[0] > 99]
  print('light on the way inside, asleep: least', min(dark), 'mean',
        round(sum(dark) / len(dark), 1))
  for name, p in ROOMS.items():
    print(f'  {name:20} light asleep {low.get(p, 0):2} awake '
          f'{high.get(p, 0):2}')
  helm, bow, port = ((140.2, 35.62, 16.5), (145.6, 34.62, 16.5),
                     (132.5, 34.62, 1.5))
  print('view from the helm, 50 degrees to each side, level to 15 down:',
        share(helm, range(-50, 51, 2), range(-15, 1, 3)), '% free')
  print('view to port from (132, 5):', share((132.5, 34.62, 5.5),
        range(-120, -59, 2), range(-15, 1, 3)), '% free')
  for name, eye, yaw in (('helm ahead', helm, 0), ('front window', bow, 0),
      ('port wing outward', port, -90), ('port wing aft', port, -180)):
    lows = [p for p in range(40, -91, -1) if look(eye, yaw, p) is None]
    print(f'  {name}: free from {min(lows)} to {max(lows)} degrees')
  print('  port wing, straight down:', look(port, 0, -90) or 'free')
  wings = (104.5, 42.5, 16.5)
  print('the great wings are seen on the axis from x', min(x for x in
    range(108, 145) if sees((x + .5, 34.62, 16.5), wings)), 'to', max(x for
    x in range(108, 138) if sees((x + .5, 34.62, 16.5), wings)))
  print('the loom from the bridge (128, 16):',
        sees((128.5, 34.62, 16.5), (105.99, 34.6, 16.5)))
  quay = (36.5, 22.62, -43.5)
  print('from the head of the pier: port wing window',
        sees(quay, (132.5, 35.0, 0.5)), 'sign', sees(quay, (102.0, 42.0,
        11.5)), 'hatch brazier', sees(quay, (54.5, 21.8, 12.5)))
  gate = (36.5, 22.62, 6.5)
  print('from the gate: hatch brazier', sees(gate, (54.5, 21.8, 12.5)),
        'sign', sees(gate, (102.0, 42.0, 11.5)))
  c = {}
  for b in B.values(): c[b] = c.get(b, 0) + 1
  solid = sum(n for b, n in c.items() if b != AIR)
  secs = {(x // 16, y // 16, (z + 64) // 16) for (x, y, z), b in B.items()
          if b != AIR}
  print('blocks', solid, 'and', len(SAILCELLS), 'sail cells; lamps',
        c['lamp'], 'conduit', len(CONDUIT), 'sections', len(secs))
  every, busy = changes(), {}
  for t, k, _ in every: busy[t] = busy.get(t, 0) + 1
  top = max(busy, key=busy.get)
  print('changes', len(every), {k: sum(e[1] == k for e in every) for k in
        ('lamp', 'sail', 'gate')}, 'most in a tick', busy[top], 'at', top)
  for name, eye in (('loom', (107.0, 35.62, 16.5)), ('middle of the store', (116.5, 34.62, 16.5)),
      ('helm', helm), ('front window', bow)):
    print('  changes in sight from the', name, in_sight(eye))
  for name, xs in (('store', range(109, 124)), ('bridge', range(125, 146))):
    fl = [(x, 33, z) for x in xs for z in range(33) if P[5][z][x] not in ' Q'
          and (x > 124 or 8 < z < 24) and stands(x, 33, z)]
    print('  mean light on the floor of the', name, *(round(sum(
      g.get(p, 0) for p in fl) / len(fl), 1) for g in (low, high)))
  print('containers', c['chest'], 'chests', c['barrel'], 'barrels')
  xs, ys, zs = zip(*[p for p, b in B.items() if b != AIR])
  print('box', min(xs), max(xs), min(ys), max(ys), min(zs), max(zs))
```
<!-- END PROGRAM -->

---

## 20. What the critics found, and what became of it

Three critics read the version before this one: one the machine, one the owner's twelve points, one the player who does
what nobody planned. Every finding was checked against the code or by calculation. These led to changes:

| finding | where it is answered |
|---|---|
| a load aboard ended the voyage (two critics) | `Fleet::opened`, near and shown before any distance, `drift_of` by the docks of a ship: 4.1, 4.3, 7.11 |
| floor of the pier missing while its land is not loaded; he sinks through the sill as she leaves; pearls and arrows pass through the pier; things on the pier's end | the gangway in place of the seam: 1.1, 7.3, 7.7, 7.11 |
| she sails on behind the loading screen | `curtain`: 4.2, 6.3 |
| the reach of the docks was not defined | 2, 7.11 |
| a save that closes in the black; wings without room; a death in the black | nothing changes hands in the black, the arrival is dropped at a death: 4.3, 16.3 |
| the tint of waking over the first look | 7.8 |
| ghosts of a second ship, meshes of a second world | 7.8 |
| unit 5 could not know the length of the way | `voyage_ticks`: 6.3 |
| the awakening could not be seen from where he stands | second branch, lamps at eye height, the arch on the bow, a test: 12.3, 15, 19 |
| the third book gave the story away | the cabin is shut until the quay, its first chest moved to the chart hall: 13, 14 |
| she came back before the eyes of one who stood at her pier | both places must be out of range: 4.1 |
| the End is lit by the day of the Overworld | 7.8 |
| from outside a violet box | the dress of the hull: 12.3. Plain Purpur Block on her side fell from 86 to 67 of 100 |
| he could arrive awake (two critics) | she waits for the sleeper, who sleeps earlier: 4.2, 16.3 |
| the wing room was no store, the wings small and dim | 12.2, 12.3, 7.8 |
| the first ship 550 blocks away | 5.3, 7.4 |
| the stands not seen from the bed | 17.2 |
| a click on the wings did nothing | 13, 18 |
| wide doors off the way | 12.2, 13 |
| the pier of today has no rods and no gate | 3.2, 11.2, 12.3 |
| a loom at the quay did nothing and said nothing | 4.1, 16.4, 18 |
| stones taken from under his feet | 7.5 |
| fire, water, pistons, sand against the house and the deck | 7.7 |
| a breakable keystone in free ground | the list `EndRecord::harbour`: 4.4, 7.10 |
| a second block entity stops the game at the house | 7.2, 7.10 |
| his own building locked away under a ship | refused sites: 4.4, 6.2 |
| a small ship made whole over and over | left out: 4.4 |
| his things after a death aboard | 4.5 |
| a ship that wakes without him | only the loom of the ship he is aboard wakes her: 4.1 |
| she sails through the small ships | 7.5 |

Not followed, or only in part:

- **A curved plan, narrower from `x` 14 to 34 and from 85 on, and larger windows** (the look). The gate, the stairs at the
  stern, the berths and the stairs of the chart hall use the full width there, so every deck would have to be drawn and
  walked anew. Ribs, bands, the rising rail, the stern gallery and the bow break the long wall instead. If the owner still
  finds her a box, that is the next thing to change, before unit 1 is joined.
- **Boats, hatches and rails do not fill the open deck.** It keeps more than 1,800 bare cells. The way to the hatch, and the
  short way from the castle doors to the pier after the awakening, shall stay open, and an empty deck is part of the story.
- **An ambient light of 0.06 to 0.10 with a sky factor of 0.** With that the islands that pass the windows would be black
  too, against point 7. A small fixed sky factor keeps them as bright as the description asks and leaves the rooms dark.
- **The nearest ship within 350 blocks in nine of ten seeds.** Calculation gives 365 with every island allowed. Nearer
  ones would need islands inside the 160 blocks that the game keeps clear.
- **`tick_harbour` mends the house on each arrival.** With the wards of 7.7 nothing but a command can harm it, and a command
  is the owner's will.
- **`save_all` before the arrival** (the save in the black). Not needed once nothing changes hands there, and it would hold a
  tick for seconds at 32 chunks.
- **A pane of glass before the wings.** The line on a click does it, and the wings stay free to look at.
- **The pier never counts as air, he changes over at plan `z` 0.** The other two critics show that a border on the face of the
  hull is what lets him fall. The gangway gives what this asked for: no saved place on it depends on where she is.
